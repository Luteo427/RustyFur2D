# Записи 664001–665000

[По модулям](README.md) · [Предыдущий том](symbols-0664.md) · [Следующий том](symbols-0666.md)

<a id="sym-664001"></a>

## UMassSceneComponentLocationToActorTranslator::UMassSceneComponentLocationToActorTranslator

Plugins/Runtime/MassGameplay/Source/MassActors/Public/Translators/MassSceneComponentLocationTranslator.h, строка 54 · prototype

```
UE_API UMassSceneComponentLocationToActorTranslator::UMassSceneComponentLocationToActorTranslator()
```

[Разбор связанной реализации](symbols-0664.md#sym-663818)

<a id="sym-664002"></a>

## UMassSceneComponentLocationToActorTranslator::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassActors/Public/Translators/MassSceneComponentLocationTranslator.h, строка 57 · prototype

```
UE_API void UMassSceneComponentLocationToActorTranslator::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0664.md#sym-663819)

<a id="sym-664003"></a>

## UMassSceneComponentLocationToActorTranslator::Execute

Plugins/Runtime/MassGameplay/Source/MassActors/Public/Translators/MassSceneComponentLocationTranslator.h, строка 58 · prototype

```
UE_API void UMassSceneComponentLocationToActorTranslator::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0664.md#sym-663820)

<a id="sym-664004"></a>

## UMassSceneComponentVelocityToMassTranslator::UMassSceneComponentVelocityToMassTranslator

Plugins/Runtime/MassGameplay/Source/MassActors/Public/Translators/MassSceneComponentVelocityTranslator.h, строка 23 · prototype

```
UE_API UMassSceneComponentVelocityToMassTranslator::UMassSceneComponentVelocityToMassTranslator()
```

[Разбор связанной реализации](symbols-0664.md#sym-663822)

<a id="sym-664005"></a>

## UMassSceneComponentVelocityToMassTranslator::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassActors/Public/Translators/MassSceneComponentVelocityTranslator.h, строка 26 · prototype

```
UE_API void UMassSceneComponentVelocityToMassTranslator::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0664.md#sym-663823)

<a id="sym-664006"></a>

## UMassSceneComponentVelocityToMassTranslator::Execute

Plugins/Runtime/MassGameplay/Source/MassActors/Public/Translators/MassSceneComponentVelocityTranslator.h, строка 27 · prototype

```
UE_API void UMassSceneComponentVelocityToMassTranslator::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0664.md#sym-663824)

<a id="sym-664007"></a>

## UMassTranslator_BehaviorTree::UMassTranslator_BehaviorTree

Plugins/Runtime/MassGameplay/Source/MassActors/Public/Translators/MassTranslators_BehaviorTree.h, строка 28 · prototype

```
UE_API UMassTranslator_BehaviorTree::UMassTranslator_BehaviorTree()
```

[Разбор связанной реализации](symbols-0664.md#sym-663826)

<a id="sym-664008"></a>

## UMassTranslator_BehaviorTree::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassActors/Public/Translators/MassTranslators_BehaviorTree.h, строка 31 · prototype

```
UE_API void UMassTranslator_BehaviorTree::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0664.md#sym-663827)

<a id="sym-664009"></a>

## UMassTranslator_BehaviorTree::Execute

Plugins/Runtime/MassGameplay/Source/MassActors/Public/Translators/MassTranslators_BehaviorTree.h, строка 32 · function

```
void UMassTranslator_BehaviorTree::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-664010"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/MassGameplay/Source/MassCharacterTrajectory/Private/MassCharacterTrajectoryDebugProcessor.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogTrajectorySamples,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-664011"></a>

## UCharacterTrajectoryDebugProcessor::UCharacterTrajectoryDebugProcessor

Plugins/Runtime/MassGameplay/Source/MassCharacterTrajectory/Private/MassCharacterTrajectoryDebugProcessor.cpp, строка 28 · function

```
UCharacterTrajectoryDebugProcessor::UCharacterTrajectoryDebugProcessor()
```

AST · строки 28–41

```
29 Инициализирует — : EntityQuery(*this)
32 Ветка препроцессора — #if ENABLE_POSE_TRAJECTORY_DEBUG_DRAW
33   Записывает в ExecutionFlags значение (int32)EProcessorExecutionFlags::All & ~((int32)EProcessorExecutionFlags::Server)
34   Ветка препроцессора — #else
35     Записывает в ExecutionFlags значение (int32)EProcessorExecutionFlags::None
38 Записывает в ExecutionOrder.ExecuteInGroup значение UE::Mass::ProcessorGroupNames::CharacterTrajectoryDebug
39 Вызывает ExecutionOrder.ExecuteAfter.Add(UE::Mass::ProcessorGroupNames::CharacterTrajectoryCollision)
40 Записывает в bRequiresGameThreadExecution значение true
```

<a id="sym-664012"></a>

## UCharacterTrajectoryDebugProcessor::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassCharacterTrajectory/Private/MassCharacterTrajectoryDebugProcessor.cpp, строка 43 · function

```
void UCharacterTrajectoryDebugProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 43–49

```
45 Вызывает EntityQuery.AddRequirement<FCharacterTrajectoryFragment>(EMassFragmentAccess::ReadOnly)
46 Ветка препроцессора — #if ENABLE_POSE_TRAJECTORY_DEBUG_DRAW
47   Вызывает EntityQuery.AddRequirement<FMassDebugLogFragment>(EMassFragmentAccess::ReadOnly)
```

<a id="sym-664013"></a>

## UCharacterTrajectoryDebugProcessor::Execute

Plugins/Runtime/MassGameplay/Source/MassCharacterTrajectory/Private/MassCharacterTrajectoryDebugProcessor.cpp, строка 51 · function

```
void UCharacterTrajectoryDebugProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 51–86

```
53 Ветка препроцессора — #if ENABLE_POSE_TRAJECTORY_DEBUG_DRAW
54   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UMassSteeringToTrajectoryProcessorDebug)
56   Если (UE::MassPose::Trajectory::CVars::GDebugDrawSamples == false && UE::MassPose::Trajectory::CVars::GDebugDrawVelocity == false)
59     Завершает вызов без значения
62   Объявляет — const UWorld* World = Context.GetWorld();
64   Вызывает QUICK_SCOPE_CYCLE_COUNTER(UMassSteeringToTrajectoryProcessor)
66   Вызывает EntityQuery.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { const int32 NumEntities = Context.GetNumEntities(); const TConstArrayView<FCharacterTrajectoryFragment> TrajectoryList = Context.GetFragmentView<FCharacterTrajectoryFragment>(); const TConstArrayView<FMassDebugLogFragment> DebugLogOwnerList = Context.GetFragmentView<FMassDebugLogFragment>(); const float ZOffset = -80.0f; for (int32 EntityIndex = 0; EntityIndex < NumEntities; ++EntityIndex) { const FCharacterTrajectoryFragment& TrajectoryFrag = TrajectoryList[EntityIndex]; const FMassDebugLogFragment& DebugLogOwner = DebugLogOwnerList[EntityIndex]; if (UE::MassPose::Trajectory::CVars::GDebugDrawSamples) { UTransformTrajectoryBlueprintLibrary::DebugDrawTrajectory(TrajectoryFrag.Trajectory, DebugLogOwner.LogOwner.Get(), LogTrajectorySamples, ELogVerbosity::Display, 0.0f, 0.0f, UE::MassPose::Trajectory::CVars::GDebugDrawVelocity); } } })
```

<a id="sym-664014"></a>

## UCharacterTrajectoryDebugProcessor::Execute::__anon7511f43d0102

Plugins/Runtime/MassGameplay/Source/MassCharacterTrajectory/Private/MassCharacterTrajectoryDebugProcessor.cpp, строка 67 · function

```
UCharacterTrajectoryDebugProcessor::Execute::__anon7511f43d0102(FMassExecutionContext& Context)
```

Лямбда AST · строки 67–84

```
66 Захват лямбды — [this]
68 Объявляет — const int32 NumEntities = Context.GetNumEntities();
69 Объявляет — const TConstArrayView<FCharacterTrajectoryFragment> TrajectoryList = Context.GetFragmentView<FCharacterTrajectoryFragment>();
70 Объявляет — const TConstArrayView<FMassDebugLogFragment> DebugLogOwnerList = Context.GetFragmentView<FMassDebugLogFragment>();
71 Объявляет — const float ZOffset = -80.0f;
73 Цикл — for (int32 EntityIndex = 0; EntityIndex < NumEntities; ++EntityIndex)
75   Объявляет — const FCharacterTrajectoryFragment& TrajectoryFrag = TrajectoryList[EntityIndex];
76   Объявляет — const FMassDebugLogFragment& DebugLogOwner = DebugLogOwnerList[EntityIndex];
77   Если (UE::MassPose::Trajectory::CVars::GDebugDrawSamples)
79     Вызывает UTransformTrajectoryBlueprintLibrary::DebugDrawTrajectory(TrajectoryFrag.Trajectory, DebugLogOwner.LogOwner.Get(), LogTrajectorySamples, ELogVerbosity::Display, 0.0f, 0.0f, UE::MassPose::Trajectory::CVars::GDebugDrawVelocity)
```

<a id="sym-664015"></a>

## USpringMovementToCharacterTrajectoryProcessor::USpringMovementToCharacterTrajectoryProcessor

Plugins/Runtime/MassGameplay/Source/MassCharacterTrajectory/Private/MassCharacterTrajectoryGenerationProcessors.cpp, строка 20 · function

```
USpringMovementToCharacterTrajectoryProcessor::USpringMovementToCharacterTrajectoryProcessor()
```

AST · строки 20–27

```
21 Инициализирует — : CalculateTrajectoryEntityQuery(*this)
23 Записывает в ExecutionFlags значение (int32)EProcessorExecutionFlags::AllNetModes
24 Записывает в ExecutionOrder.ExecuteInGroup значение UE::Mass::ProcessorGroupNames::CharacterTrajectoryGeneration
25 Вызывает ExecutionOrder.ExecuteAfter.Add(UE::Mass::ProcessorGroupNames::SpringMovement)
26 Вызывает ExecutionOrder.ExecuteBefore.Add(UE::Mass::ProcessorGroupNames::Movement)
```

<a id="sym-664016"></a>

## USpringMovementToCharacterTrajectoryProcessor::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassCharacterTrajectory/Private/MassCharacterTrajectoryGenerationProcessors.cpp, строка 29 · function

```
void USpringMovementToCharacterTrajectoryProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 29–37

```
31 Вызывает CalculateTrajectoryEntityQuery.AddRequirement<FCharacterTrajectoryFragment>(EMassFragmentAccess::ReadWrite)
32 Вызывает CalculateTrajectoryEntityQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadOnly)
33 Вызывает CalculateTrajectoryEntityQuery.AddRequirement<FMassDesiredMovementFragment>(EMassFragmentAccess::ReadOnly)
34 Вызывает CalculateTrajectoryEntityQuery.AddRequirement<FSpringMovementRuntime>(EMassFragmentAccess::ReadOnly)
35 Вызывает CalculateTrajectoryEntityQuery.AddConstSharedRequirement<FCharacterTrajectoryParameters>(EMassFragmentPresence::All)
36 Вызывает CalculateTrajectoryEntityQuery.AddConstSharedRequirement<FSpringMovementSettings>(EMassFragmentPresence::All)
```

<a id="sym-664017"></a>

## USpringMovementToCharacterTrajectoryProcessor::Execute

Plugins/Runtime/MassGameplay/Source/MassCharacterTrajectory/Private/MassCharacterTrajectoryGenerationProcessors.cpp, строка 39 · function

```
void USpringMovementToCharacterTrajectoryProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 39–158

```
41 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(USpringMovementToCharacterTrajectoryProcessor)
43 Объявляет — const float DeltaTime = Context.GetDeltaTimeSeconds();
45 Вызывает QUICK_SCOPE_CYCLE_COUNTER(USpringMovementToCharacterTrajectoryProcessor)
47 Вызывает CalculateTrajectoryEntityQuery.ParallelForEachEntityChunk(Context, [this, DeltaTime](FMassExecutionContext& Context) { const int32 NumEntities = Context.GetNumEntities(); const FCharacterTrajectoryParameters& TrajectoryParams = Context.GetConstSharedFragment<FCharacterTrajectoryParameters>(); const FSpringMovementSettings& SpringSettings = Context.GetConstSharedFragment<FSpringMovementSettings>(); const TConstArrayView<FTransformFragment> TransformList = Context.GetFragmentView<FTransformFragment>(); const TArrayView<FCharacterTrajectoryFragment> TrajectoryList = Context.GetMutableFragmentView<FCharacterTrajectoryFragment>(); const TConstArrayView<FMassDesiredMovementFragment> SteeringInputList = Context.GetFragmentView<FMassDesiredMovementFragment>(); const TConstArrayView<FSpringMovementRuntime> SteeringRuntimeList = Context.GetFragmentView<FSpringMovementRuntime>(); using PredictorAllocator = TInlineAllocator<32>; TArray<FVector, PredictorAllocator> PredictedPositions; TArray<FVector, PredictorAllocator> PredictedVelocities; TArray<FVector, PredictorAllocator> PredictedAccels; TArray<FQuat, PredictorAllocator> PredictedFacing; TArray<FVector, PredictorAllocator> PredictedAngularVelocities; for (int32 EntityIndex = 0; EntityIndex < NumEntities; ++EntityIndex) { TRACE_CPUPROFILER_EVENT_SCOPE(USpringMovementToCharacterTrajectoryProcessor_SingleEntity); const FMassDesiredMovementFragment& SteeringInput = SteeringInputList[EntityIndex]; const FSpringMovementRuntime& SteeringRuntime = SteeringRuntimeList[EntityIndex]; FCharacterTrajectoryFragment& Trajectory = TrajectoryList[EntityIndex]; FTransform CurrentTransform = TransformList[EntityIndex].GetTransform(); FPoseSearchTrajectoryData::FSampling TrajectoryDataSampling; TrajectoryDataSampling.NumHistorySamples = TrajectoryParams.NumHistorySamples; TrajectoryDataSampling.SecondsPerHistorySample = -1.0f; TrajectoryDataSampling.NumPredictionSamples = TrajectoryParams.NumPredictionSamples; TrajectoryDataSampling.SecondsPerPredictionSample = TrajectoryParams.PredictionSamplingInterval; // Note the mass transform is synchronized to the primary actor world transform (or entity transform) // but trajectory will be recorded in the space of the mesh component const FTransform MeshRelativeTransform = TrajectoryParams.Offset * Trajectory.MeshRelativeTransform; // Handle mesh to world offset CurrentTransform = MeshRelativeTransform * CurrentTransform; const FVector CurrentPosition = CurrentTransform.GetLocation(); FQuat CurrentRotation = CurrentTransform.GetRotation(); UPoseSearchTrajectoryLibrary::InitTrajectorySamples(Trajectory.Trajectory, CurrentPosition, CurrentRotation, TrajectoryDataSampling, DeltaTime); // Shift history UPoseSearchTrajectoryLibrary::UpdateHistory_WorldSpace(Trajectory.Trajectory, TrajectoryDataSampling, DeltaTime); // Write the current position from spring state CurrentTransform = FTransform(SteeringRuntime.CurrentFacing, SteeringRuntime.CurrentPosition); CurrentTransform = MeshRelativeTransform * CurrentTransform; { FTransformTrajectorySample & Sample = Trajectory.Trajectory.Samples[TrajectoryParams.NumHistorySamples]; Sample.TimeInSeconds = DeltaTime; Sample.Position = CurrentTransform.GetTranslation(); Sample.Facing = CurrentTransform.GetRotation(); } FQuat DesiredFacing = SteeringInput.DesiredFacing; // Transform current and desired facing into mesh space DesiredFacing = DesiredFacing * MeshRelativeTransform.GetRotation(); // Predict spring PredictedPositions.SetNumUninitialized(TrajectoryParams.NumPredictionSamples, EAllowShrinking::No); PredictedVelocities.SetNumUninitialized(TrajectoryParams.NumPredictionSamples, EAllowShrinking::No); PredictedAccels.SetNumUninitialized(TrajectoryParams.NumPredictionSamples, EAllowShrinking::No); PredictedFacing.SetNumUninitialized(TrajectoryParams.NumPredictionSamples, EAllowShrinking::No); PredictedAngularVelocities.SetNumUninitialized(TrajectoryParams.NumPredictionSamples, EAllowShrinking::No); // Output is in world space, but we want the mesh transform rather than the entity transform, so apply MeshRelativeTransform SpringMath::SpringCharacterPredict( TArrayView<FVector>(PredictedPositions), TArrayView<FVector>(PredictedVelocities), TArrayView<FVector>(PredictedAccels), CurrentTransform.GetTranslation(), SteeringRuntime.CurrentVelocity, SteeringRuntime.CurrentAccel, SteeringInput.DesiredVelocity, SpringSettings.VelocitySmoothingTime, TrajectoryParams.PredictionSamplingInterval, SpringSettings.VelocityDeadzoneThreshold); SpringMath::CriticalSpringDamperQuatPredict( TArrayView<FQuat>(PredictedFacing), TArrayView<FVector>(PredictedAngularVelocities), TrajectoryParams.NumPredictionSamples, CurrentTransform.GetRotation(), SteeringRuntime.CurrentAngularVelocity, DesiredFacing, SpringSettings.FacingSmoothingTime, TrajectoryParams.PredictionSamplingInterval); for (int i = 0; i < TrajectoryParams.NumPredictionSamples; i++) { int32 SampleIndex = TrajectoryParams.NumHistorySamples + i + 1; float PredictTime = DeltaTime + ((i + 1) * TrajectoryParams.PredictionSamplingInterval); Trajectory.Trajectory.Samples[SampleIndex].TimeInSeconds = PredictTime; Trajectory.Trajectory.Samples[SampleIndex].Position = PredictedPositions[i]; Trajectory.Trajectory.Samples[SampleIndex].Facing = PredictedFacing[i]; } // Write out the steering parameters // Use the current frame as the target Trajectory.SteeringTarget = Trajectory.Trajectory.GetSampleAtTime(DeltaTime).Facing; } })
```

<a id="sym-664018"></a>

## USpringMovementToCharacterTrajectoryProcessor::Execute::__anon89050af50102

Plugins/Runtime/MassGameplay/Source/MassCharacterTrajectory/Private/MassCharacterTrajectoryGenerationProcessors.cpp, строка 48 · function

```
USpringMovementToCharacterTrajectoryProcessor::Execute::__anon89050af50102(FMassExecutionContext& Context)
```

Лямбда AST · строки 48–157

```
47 Захват лямбды — [this, DeltaTime]
49 Объявляет — const int32 NumEntities = Context.GetNumEntities();
50 Объявляет — const FCharacterTrajectoryParameters& TrajectoryParams = Context.GetConstSharedFragment<FCharacterTrajectoryParameters>();
51 Объявляет — const FSpringMovementSettings& SpringSettings = Context.GetConstSharedFragment<FSpringMovementSettings>();
53 Объявляет — const TConstArrayView<FTransformFragment> TransformList = Context.GetFragmentView<FTransformFragment>();
54 Объявляет — const TArrayView<FCharacterTrajectoryFragment> TrajectoryList = Context.GetMutableFragmentView<FCharacterTrajectoryFragment>();
55 Объявляет — const TConstArrayView<FMassDesiredMovementFragment> SteeringInputList = Context.GetFragmentView<FMassDesiredMovementFragment>();
56 Объявляет — const TConstArrayView<FSpringMovementRuntime> SteeringRuntimeList = Context.GetFragmentView<FSpringMovementRuntime>();
58 Операция — using PredictorAllocator = TInlineAllocator<32>;
59 Объявляет — TArray<FVector, PredictorAllocator> PredictedPositions;
60 Объявляет — TArray<FVector, PredictorAllocator> PredictedVelocities;
61 Объявляет — TArray<FVector, PredictorAllocator> PredictedAccels;
62 Объявляет — TArray<FQuat, PredictorAllocator> PredictedFacing;
63 Объявляет — TArray<FVector, PredictorAllocator> PredictedAngularVelocities;
65 Цикл — for (int32 EntityIndex = 0; EntityIndex < NumEntities; ++EntityIndex)
67   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(USpringMovementToCharacterTrajectoryProcessor_SingleEntity)
69   Объявляет — const FMassDesiredMovementFragment& SteeringInput = SteeringInputList[EntityIndex];
70   Объявляет — const FSpringMovementRuntime& SteeringRuntime = SteeringRuntimeList[EntityIndex];
71   Объявляет — FCharacterTrajectoryFragment& Trajectory = TrajectoryList[EntityIndex];
73   Объявляет — FTransform CurrentTransform = TransformList[EntityIndex].GetTransform();
75   Объявляет — FPoseSearchTrajectoryData::FSampling TrajectoryDataSampling;
76   Записывает в TrajectoryDataSampling.NumHistorySamples значение TrajectoryParams.NumHistorySamples
77   Записывает в TrajectoryDataSampling.SecondsPerHistorySample значение -1.0f
78   Записывает в TrajectoryDataSampling.NumPredictionSamples значение TrajectoryParams.NumPredictionSamples
79   Записывает в TrajectoryDataSampling.SecondsPerPredictionSample значение TrajectoryParams.PredictionSamplingInterval
84   Объявляет — const FTransform MeshRelativeTransform = TrajectoryParams.Offset * Trajectory.MeshRelativeTransform;
86   Записывает в CurrentTransform значение MeshRelativeTransform * CurrentTransform
88   Объявляет — const FVector CurrentPosition = CurrentTransform.GetLocation();
89   Объявляет — FQuat CurrentRotation = CurrentTransform.GetRotation();
91   Вызывает UPoseSearchTrajectoryLibrary::InitTrajectorySamples(Trajectory.Trajectory, CurrentPosition, CurrentRotation, TrajectoryDataSampling, DeltaTime)
95   Вызывает UPoseSearchTrajectoryLibrary::UpdateHistory_WorldSpace(Trajectory.Trajectory, TrajectoryDataSampling, DeltaTime)
98   Записывает в CurrentTransform значение FTransform(SteeringRuntime.CurrentFacing, SteeringRuntime.CurrentPosition)
99   Записывает в CurrentTransform значение MeshRelativeTransform * CurrentTransform
102   Объявляет — FTransformTrajectorySample & Sample = Trajectory.Trajectory.Samples[TrajectoryParams.NumHistorySamples];
103   Записывает в Sample.TimeInSeconds значение DeltaTime
104   Записывает в Sample.Position значение CurrentTransform.GetTranslation()
105   Записывает в Sample.Facing значение CurrentTransform.GetRotation()
108   Объявляет — FQuat DesiredFacing = SteeringInput.DesiredFacing;
111   Записывает в DesiredFacing значение DesiredFacing * MeshRelativeTransform.GetRotation()
114   Вызывает PredictedPositions.SetNumUninitialized(TrajectoryParams.NumPredictionSamples, EAllowShrinking::No)
115   Вызывает PredictedVelocities.SetNumUninitialized(TrajectoryParams.NumPredictionSamples, EAllowShrinking::No)
116   Вызывает PredictedAccels.SetNumUninitialized(TrajectoryParams.NumPredictionSamples, EAllowShrinking::No)
117   Вызывает PredictedFacing.SetNumUninitialized(TrajectoryParams.NumPredictionSamples, EAllowShrinking::No)
118   Вызывает PredictedAngularVelocities.SetNumUninitialized(TrajectoryParams.NumPredictionSamples, EAllowShrinking::No)
121   Вызывает SpringMath::SpringCharacterPredict( TArrayView<FVector>(PredictedPositions), TArrayView<FVector>(PredictedVelocities), TArrayView<FVector>(PredictedAccels), CurrentTransform.GetTranslation(), SteeringRuntime.CurrentVelocity, SteeringRuntime.CurrentAccel, SteeringInput.DesiredVelocity, SpringSettings.VelocitySmoothingTime, TrajectoryParams.PredictionSamplingInterval, SpringSettings.VelocityDeadzoneThreshold)
133   Вызывает SpringMath::CriticalSpringDamperQuatPredict( TArrayView<FQuat>(PredictedFacing), TArrayView<FVector>(PredictedAngularVelocities), TrajectoryParams.NumPredictionSamples, CurrentTransform.GetRotation(), SteeringRuntime.CurrentAngularVelocity, DesiredFacing, SpringSettings.FacingSmoothingTime, TrajectoryParams.PredictionSamplingInterval)
143   Цикл — for (int i = 0; i < TrajectoryParams.NumPredictionSamples; i++)
145     Объявляет — int32 SampleIndex = TrajectoryParams.NumHistorySamples + i + 1;
146     Объявляет — float PredictTime = DeltaTime + ((i + 1) * TrajectoryParams.PredictionSamplingInterval);
148     Записывает в Trajectory.Trajectory.Samples[SampleIndex].TimeInSeconds значение PredictTime
149     Записывает в Trajectory.Trajectory.Samples[SampleIndex].Position значение PredictedPositions[i]
150     Записывает в Trajectory.Trajectory.Samples[SampleIndex].Facing значение PredictedFacing[i]
155   Записывает в Trajectory.SteeringTarget значение Trajectory.Trajectory.GetSampleAtTime(DeltaTime).Facing
```

<a id="sym-664019"></a>

## UMovementToCharacterTrajectoryProcessor::UMovementToCharacterTrajectoryProcessor

Plugins/Runtime/MassGameplay/Source/MassCharacterTrajectory/Private/MassCharacterTrajectoryGenerationProcessors.cpp, строка 165 · function

```
UMovementToCharacterTrajectoryProcessor::UMovementToCharacterTrajectoryProcessor()
```

AST · строки 165–172

```
166 Инициализирует — : CalculateTrajectoryEntityQuery(*this)
168 Записывает в ExecutionFlags значение (int32)EProcessorExecutionFlags::AllNetModes
169 Записывает в ExecutionOrder.ExecuteInGroup значение UE::Mass::ProcessorGroupNames::CharacterTrajectoryGeneration
170 Вызывает ExecutionOrder.ExecuteAfter.Add(UE::Mass::ProcessorGroupNames::ApplyForces)
171 Вызывает ExecutionOrder.ExecuteBefore.Add(UE::Mass::ProcessorGroupNames::Movement)
```

<a id="sym-664020"></a>

## UMovementToCharacterTrajectoryProcessor::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassCharacterTrajectory/Private/MassCharacterTrajectoryGenerationProcessors.cpp, строка 174 · function

```
void UMovementToCharacterTrajectoryProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 174–183

```
176 Вызывает CalculateTrajectoryEntityQuery.AddRequirement<FCharacterTrajectoryFragment>(EMassFragmentAccess::ReadWrite)
177 Вызывает CalculateTrajectoryEntityQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadOnly)
178 Вызывает CalculateTrajectoryEntityQuery.AddRequirement<FMassDesiredMovementFragment>(EMassFragmentAccess::ReadOnly)
179 Вызывает CalculateTrajectoryEntityQuery.AddConstSharedRequirement<FCharacterTrajectoryParameters>(EMassFragmentPresence::All)
182 Вызывает CalculateTrajectoryEntityQuery.AddRequirement<FSpringMovementRuntime>(EMassFragmentAccess::None, EMassFragmentPresence::None)
```

<a id="sym-664021"></a>

## UMovementToCharacterTrajectoryProcessor::Execute

Plugins/Runtime/MassGameplay/Source/MassCharacterTrajectory/Private/MassCharacterTrajectoryGenerationProcessors.cpp, строка 185 · function

```
void UMovementToCharacterTrajectoryProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 185–252

```
187 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UMovementToCharacterTrajectoryProcessor)
189 Объявляет — const float DeltaTime = Context.GetDeltaTimeSeconds();
191 Вызывает CalculateTrajectoryEntityQuery.ParallelForEachEntityChunk(Context, [this, DeltaTime](FMassExecutionContext& Context) { const int32 NumEntities = Context.GetNumEntities(); const FCharacterTrajectoryParameters& TrajectoryParams = Context.GetConstSharedFragment<FCharacterTrajectoryParameters>(); const TConstArrayView<FTransformFragment> TransformList = Context.GetFragmentView<FTransformFragment>(); const TArrayView<FCharacterTrajectoryFragment> TrajectoryList = Context.GetMutableFragmentView<FCharacterTrajectoryFragment>(); const TConstArrayView<FMassDesiredMovementFragment> DesiredMovementList = Context.GetFragmentView<FMassDesiredMovementFragment>(); for (int32 EntityIndex = 0; EntityIndex < NumEntities; ++EntityIndex) { const FMassDesiredMovementFragment& DesiredMovement = DesiredMovementList[EntityIndex]; FCharacterTrajectoryFragment& Trajectory = TrajectoryList[EntityIndex]; FTransform CurrentTransform = TransformList[EntityIndex].GetTransform(); FPoseSearchTrajectoryData::FSampling TrajectoryDataSampling; TrajectoryDataSampling.NumHistorySamples = TrajectoryParams.NumHistorySamples; TrajectoryDataSampling.SecondsPerHistorySample = -1.0f; TrajectoryDataSampling.NumPredictionSamples = TrajectoryParams.NumPredictionSamples; TrajectoryDataSampling.SecondsPerPredictionSample = TrajectoryParams.PredictionSamplingInterval; const FTransform MeshRelativeTransform = TrajectoryParams.Offset * Trajectory.MeshRelativeTransform; CurrentTransform = MeshRelativeTransform * CurrentTransform; const FVector CurrentPosition = CurrentTransform.GetLocation(); const FQuat CurrentRotation = CurrentTransform.GetRotation(); UPoseSearchTrajectoryLibrary::InitTrajectorySamples(Trajectory.Trajectory, CurrentPosition, CurrentRotation, TrajectoryDataSampling, DeltaTime); // Shift history UPoseSearchTrajectoryLibrary::UpdateHistory_WorldSpace(Trajectory.Trajectory, TrajectoryDataSampling, DeltaTime); // Write the current sample using desired velocity directly // (Velocity.Value may be stale/zero if a custom movement processor like CharacterTrajectoryMovement // disables the default movement processors) const FQuat DesiredFacing = DesiredMovement.DesiredFacing * MeshRelativeTransform.GetRotation(); { FTransformTrajectorySample& Sample = Trajectory.Trajectory.Samples[TrajectoryParams.NumHistorySamples]; Sample.TimeInSeconds = DeltaTime; Sample.Position = CurrentPosition + DesiredMovement.DesiredVelocity * DeltaTime; Sample.Facing = DesiredFacing; } // Predict future samples using constant desired velocity extrapolation (no smoothing) const FVector BasePosition = CurrentPosition + DesiredMovement.DesiredVelocity * DeltaTime; for (int32 i = 0; i < TrajectoryParams.NumPredictionSamples; i++) { const int32 SampleIndex = TrajectoryParams.NumHistorySamples + i + 1; const float PredictTime = DeltaTime + ((i + 1) * TrajectoryParams.PredictionSamplingInterval); const float FutureTime = (i + 1) * TrajectoryParams.PredictionSamplingInterval; Trajectory.Trajectory.Samples[SampleIndex].TimeInSeconds = PredictTime; Trajectory.Trajectory.Samples[SampleIndex].Position = BasePosition + DesiredMovement.DesiredVelocity * FutureTime; Trajectory.Trajectory.Samples[SampleIndex].Facing = DesiredFacing; } Trajectory.SteeringTarget = Trajectory.Trajectory.GetSampleAtTime(DeltaTime).Facing; } })
```

<a id="sym-664022"></a>

## UMovementToCharacterTrajectoryProcessor::Execute::__anon89050af50202

Plugins/Runtime/MassGameplay/Source/MassCharacterTrajectory/Private/MassCharacterTrajectoryGenerationProcessors.cpp, строка 192 · function

```
UMovementToCharacterTrajectoryProcessor::Execute::__anon89050af50202(FMassExecutionContext& Context)
```

Лямбда AST · строки 192–251

```
191 Захват лямбды — [this, DeltaTime]
193 Объявляет — const int32 NumEntities = Context.GetNumEntities();
194 Объявляет — const FCharacterTrajectoryParameters& TrajectoryParams = Context.GetConstSharedFragment<FCharacterTrajectoryParameters>();
196 Объявляет — const TConstArrayView<FTransformFragment> TransformList = Context.GetFragmentView<FTransformFragment>();
197 Объявляет — const TArrayView<FCharacterTrajectoryFragment> TrajectoryList = Context.GetMutableFragmentView<FCharacterTrajectoryFragment>();
198 Объявляет — const TConstArrayView<FMassDesiredMovementFragment> DesiredMovementList = Context.GetFragmentView<FMassDesiredMovementFragment>();
200 Цикл — for (int32 EntityIndex = 0; EntityIndex < NumEntities; ++EntityIndex)
202   Объявляет — const FMassDesiredMovementFragment& DesiredMovement = DesiredMovementList[EntityIndex];
203   Объявляет — FCharacterTrajectoryFragment& Trajectory = TrajectoryList[EntityIndex];
205   Объявляет — FTransform CurrentTransform = TransformList[EntityIndex].GetTransform();
207   Объявляет — FPoseSearchTrajectoryData::FSampling TrajectoryDataSampling;
208   Записывает в TrajectoryDataSampling.NumHistorySamples значение TrajectoryParams.NumHistorySamples
209   Записывает в TrajectoryDataSampling.SecondsPerHistorySample значение -1.0f
210   Записывает в TrajectoryDataSampling.NumPredictionSamples значение TrajectoryParams.NumPredictionSamples
211   Записывает в TrajectoryDataSampling.SecondsPerPredictionSample значение TrajectoryParams.PredictionSamplingInterval
213   Объявляет — const FTransform MeshRelativeTransform = TrajectoryParams.Offset * Trajectory.MeshRelativeTransform;
214   Записывает в CurrentTransform значение MeshRelativeTransform * CurrentTransform
216   Объявляет — const FVector CurrentPosition = CurrentTransform.GetLocation();
217   Объявляет — const FQuat CurrentRotation = CurrentTransform.GetRotation();
219   Вызывает UPoseSearchTrajectoryLibrary::InitTrajectorySamples(Trajectory.Trajectory, CurrentPosition, CurrentRotation, TrajectoryDataSampling, DeltaTime)
222   Вызывает UPoseSearchTrajectoryLibrary::UpdateHistory_WorldSpace(Trajectory.Trajectory, TrajectoryDataSampling, DeltaTime)
227   Объявляет — const FQuat DesiredFacing = DesiredMovement.DesiredFacing * MeshRelativeTransform.GetRotation();
229   Объявляет — FTransformTrajectorySample& Sample = Trajectory.Trajectory.Samples[TrajectoryParams.NumHistorySamples];
230   Записывает в Sample.TimeInSeconds значение DeltaTime
231   Записывает в Sample.Position значение CurrentPosition + DesiredMovement.DesiredVelocity * DeltaTime
232   Записывает в Sample.Facing значение DesiredFacing
236   Объявляет — const FVector BasePosition = CurrentPosition + DesiredMovement.DesiredVelocity * DeltaTime;
238   Цикл — for (int32 i = 0; i < TrajectoryParams.NumPredictionSamples; i++)
240     Объявляет — const int32 SampleIndex = TrajectoryParams.NumHistorySamples + i + 1;
241     Объявляет — const float PredictTime = DeltaTime + ((i + 1) * TrajectoryParams.PredictionSamplingInterval);
242     Объявляет — const float FutureTime = (i + 1) * TrajectoryParams.PredictionSamplingInterval;
244     Записывает в Trajectory.Trajectory.Samples[SampleIndex].TimeInSeconds значение PredictTime
245     Записывает в Trajectory.Trajectory.Samples[SampleIndex].Position значение BasePosition + DesiredMovement.DesiredVelocity * FutureTime
246     Записывает в Trajectory.Trajectory.Samples[SampleIndex].Facing значение DesiredFacing
249   Записывает в Trajectory.SteeringTarget значение Trajectory.Trajectory.GetSampleAtTime(DeltaTime).Facing
```

<a id="sym-664023"></a>

## FMassCharacterTrajectoryModule::StartupModule

Plugins/Runtime/MassGameplay/Source/MassCharacterTrajectory/Private/MassCharacterTrajectoryModule.cpp, строка 10 · prototype

```
void FMassCharacterTrajectoryModule::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-664024"></a>

## FMassCharacterTrajectoryModule::ShutdownModule

Plugins/Runtime/MassGameplay/Source/MassCharacterTrajectory/Private/MassCharacterTrajectoryModule.cpp, строка 11 · prototype

```
void FMassCharacterTrajectoryModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0665.md#sym-664026)

<a id="sym-664025"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/MassGameplay/Source/MassCharacterTrajectory/Private/MassCharacterTrajectoryModule.cpp, строка 14 · function

```
IMPLEMENT_MODULE(FMassCharacterTrajectoryModule,MassCharacterTrajectory)
```

Границы Ctags · строки 14–19

```
18 Пустое тело функции.
```

<a id="sym-664026"></a>

## FMassCharacterTrajectoryModule::ShutdownModule

Plugins/Runtime/MassGameplay/Source/MassCharacterTrajectory/Private/MassCharacterTrajectoryModule.cpp, строка 22 · function

```
void FMassCharacterTrajectoryModule::ShutdownModule()
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-664027"></a>

## UCharacterTrajectoryToMovementProcessor::UCharacterTrajectoryToMovementProcessor

Plugins/Runtime/MassGameplay/Source/MassCharacterTrajectory/Private/MassCharacterTrajectoryMovementProcessor.cpp, строка 16 · function

```
UCharacterTrajectoryToMovementProcessor::UCharacterTrajectoryToMovementProcessor()
```

AST · строки 16–24

```
17 Инициализирует — : EntityQuery(*this)
19 Записывает в ExecutionFlags значение (int32)EProcessorExecutionFlags::AllNetModes
20 Вызывает ExecutionOrder.ExecuteAfter.Add(UE::Mass::ProcessorGroupNames::CharacterTrajectoryGeneration)
21 Вызывает ExecutionOrder.ExecuteAfter.Add(UE::Mass::ProcessorGroupNames::CharacterTrajectoryCollision)
22 Вызывает ExecutionOrder.ExecuteBefore.Add(UE::Mass::ProcessorGroupNames::UpdateWorldFromMass)
23 Записывает в ExecutionOrder.ExecuteInGroup значение UE::Mass::ProcessorGroupNames::CharacterTrajectoryMovement
```

<a id="sym-664028"></a>

## UCharacterTrajectoryToMovementProcessor::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassCharacterTrajectory/Private/MassCharacterTrajectoryMovementProcessor.cpp, строка 26 · function

```
void UCharacterTrajectoryToMovementProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 26–38

```
28 Вызывает EntityQuery.AddConstSharedRequirement<FCharacterTrajectoryParameters>(EMassFragmentPresence::All)
30 Вызывает EntityQuery.AddTagRequirement<FCharacterTrajectoryMovementTag>(EMassFragmentPresence::All)
33 Вызывает EntityQuery.AddRequirement<FCharacterTrajectoryFragment>(EMassFragmentAccess::ReadOnly)
36 Вызывает EntityQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadWrite)
37 Вызывает EntityQuery.AddRequirement<FMassVelocityFragment>(EMassFragmentAccess::ReadWrite)
```

<a id="sym-664029"></a>

## UCharacterTrajectoryToMovementProcessor::Execute

Plugins/Runtime/MassGameplay/Source/MassCharacterTrajectory/Private/MassCharacterTrajectoryMovementProcessor.cpp, строка 40 · function

```
void UCharacterTrajectoryToMovementProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 40–86

```
42 Объявляет — const float DeltaTime = Context.GetDeltaTimeSeconds();
44 Вызывает EntityQuery.ParallelForEachEntityChunk(Context, [this, DeltaTime](FMassExecutionContext& Context) { const int32 NumEntities = Context.GetNumEntities(); const TConstArrayView<FCharacterTrajectoryFragment> TrajectoryList = Context.GetFragmentView<FCharacterTrajectoryFragment>(); const FCharacterTrajectoryParameters& TrajectoryParams = Context.GetConstSharedFragment<FCharacterTrajectoryParameters>(); const TArrayView<FTransformFragment> TransformList = Context.GetMutableFragmentView<FTransformFragment>(); const TArrayView<FMassVelocityFragment> VelocityList = Context.GetMutableFragmentView<FMassVelocityFragment>(); for (int32 EntityIndex = 0; EntityIndex < NumEntities; ++EntityIndex) { FTransformFragment& TransformFragment = TransformList[EntityIndex]; const FCharacterTrajectoryFragment& TrajectoryFragment = TrajectoryList[EntityIndex]; FMassVelocityFragment& VelocityFragment = VelocityList[EntityIndex]; if(TrajectoryFragment.Trajectory.Samples.Num() <= 1) { // Not enough samples to move continue; } FVector PrevPos = TransformFragment.GetTransform().GetLocation(); // Overwrite position based on trajectory FTransformTrajectorySample Sample = TrajectoryFragment.Trajectory.GetSampleAtTime(DeltaTime); FTransform SampleTransform(Sample.Facing, Sample.Position); // Transform from mesh to actor space const FTransform MeshRelativeTransform = TrajectoryParams.Offset * TrajectoryFragment.MeshRelativeTransform; SampleTransform = MeshRelativeTransform.Inverse() * SampleTransform; // Apply results TransformFragment.GetMutableTransform().SetRotation(SampleTransform.GetRotation()); TransformFragment.GetMutableTransform().SetLocation(SampleTransform.GetTranslation()); // For mover sync to work, we need to sync our desired position according to Euler integration, NOT the actual current spring velocity FVector EffectiveVel = DeltaTime > 0.0f ? (SampleTransform.GetTranslation() - PrevPos) / DeltaTime : FVector::ZeroVector; VelocityFragment.Value = EffectiveVel; } })
```

<a id="sym-664030"></a>

## UCharacterTrajectoryToMovementProcessor::Execute::__anon79adb9c10102

Plugins/Runtime/MassGameplay/Source/MassCharacterTrajectory/Private/MassCharacterTrajectoryMovementProcessor.cpp, строка 45 · function

```
UCharacterTrajectoryToMovementProcessor::Execute::__anon79adb9c10102(FMassExecutionContext& Context)
```

Лямбда AST · строки 45–85

```
44 Захват лямбды — [this, DeltaTime]
46 Объявляет — const int32 NumEntities = Context.GetNumEntities();
48 Объявляет — const TConstArrayView<FCharacterTrajectoryFragment> TrajectoryList = Context.GetFragmentView<FCharacterTrajectoryFragment>();
49 Объявляет — const FCharacterTrajectoryParameters& TrajectoryParams = Context.GetConstSharedFragment<FCharacterTrajectoryParameters>();
51 Объявляет — const TArrayView<FTransformFragment> TransformList = Context.GetMutableFragmentView<FTransformFragment>();
52 Объявляет — const TArrayView<FMassVelocityFragment> VelocityList = Context.GetMutableFragmentView<FMassVelocityFragment>();
54 Цикл — for (int32 EntityIndex = 0; EntityIndex < NumEntities; ++EntityIndex)
56   Объявляет — FTransformFragment& TransformFragment = TransformList[EntityIndex];
57   Объявляет — const FCharacterTrajectoryFragment& TrajectoryFragment = TrajectoryList[EntityIndex];
58   Объявляет — FMassVelocityFragment& VelocityFragment = VelocityList[EntityIndex];
60   Если (TrajectoryFragment.Trajectory.Samples.Num() <= 1)
63     Переходит к следующей итерации — continue;
66   Объявляет — FVector PrevPos = TransformFragment.GetTransform().GetLocation();
69   Объявляет — FTransformTrajectorySample Sample = TrajectoryFragment.Trajectory.GetSampleAtTime(DeltaTime);
71   Объявляет — FTransform SampleTransform(Sample.Facing, Sample.Position);
74   Объявляет — const FTransform MeshRelativeTransform = TrajectoryParams.Offset * TrajectoryFragment.MeshRelativeTransform;
75   Записывает в SampleTransform значение MeshRelativeTransform.Inverse() * SampleTransform
78   Вызывает TransformFragment.GetMutableTransform().SetRotation(SampleTransform.GetRotation())
79   Вызывает TransformFragment.GetMutableTransform().SetLocation(SampleTransform.GetTranslation())
82   Объявляет — FVector EffectiveVel = DeltaTime > 0.0f ? (SampleTransform.GetTranslation() - PrevPos) / DeltaTime : FVector::ZeroVector;
83   Записывает в VelocityFragment.Value значение EffectiveVel
```

<a id="sym-664031"></a>

## UCharacterTrajectoryTrait::BuildTemplate

Plugins/Runtime/MassGameplay/Source/MassCharacterTrajectory/Private/MassCharacterTrajectoryTrait.cpp, строка 16 · function

```
void UCharacterTrajectoryTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

AST · строки 16–50

```
18 Вызывает BuildContext.AddFragment<FCharacterTrajectoryFragment>()
19 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
20   Вызывает BuildContext.AddFragment<FMassDebugLogFragment>()
23 Объявляет — FMassEntityManager& EntityManager = UE::Mass::Utils::GetEntityManagerChecked(World);
24 Объявляет — const FConstSharedStruct PoseTrajectoryParamsSharedFragment = EntityManager.GetOrCreateConstSharedFragment(PoseTrajectoryParameters);
25 Вызывает BuildContext.AddConstSharedFragment(PoseTrajectoryParamsSharedFragment)
27 Вызывает BuildContext.GetMutableObjectFragmentInitializers().Add([=](UObject& Owner, const FMassEntityView& EntityView, const EMassTranslationDirection CurrentDirection) { // actor is the authority - initialize MeshRelativeTransform from SkeletalMeshComponent if (CurrentDirection != EMassTranslationDirection::MassToActor) { const AActor* AsActor = Cast<AActor>(&Owner); USkeletalMeshComponent* MeshComponent = AsActor ? AsActor->FindComponentByClass<USkeletalMeshComponent>() : Cast<USkeletalMeshComponent>(&Owner); if (MeshComponent != nullptr) { FCharacterTrajectoryFragment& TrajectoryFragment = EntityView.GetFragmentData<FCharacterTrajectoryFragment>(); TrajectoryFragment.MeshRelativeTransform = MeshComponent->GetRelativeTransform(); } } #if WITH_MASSENTITY_DEBUG const AActor* AsActor = Cast<AActor>(&Owner); FMassDebugLogFragment& DebugLogFragment = EntityView.GetFragmentData<FMassDebugLogFragment>(); DebugLogFragment.LogOwner = AsActor; #endif // WITH_MASSENTITY_DEBUG })
```

<a id="sym-664032"></a>

## UCharacterTrajectoryTrait::BuildTemplate::__anonc4f3679a0102

Plugins/Runtime/MassGameplay/Source/MassCharacterTrajectory/Private/MassCharacterTrajectoryTrait.cpp, строка 28 · function

```
UCharacterTrajectoryTrait::BuildTemplate::__anonc4f3679a0102(UObject& Owner, const FMassEntityView& EntityView, const EMassTranslationDirection CurrentDirection)
```

Лямбда AST · строки 28–49

```
27 Захват лямбды — [=]
30 Если (CurrentDirection != EMassTranslationDirection::MassToActor)
32   Объявляет — const AActor* AsActor = Cast<AActor>(&Owner);
33   Объявляет — USkeletalMeshComponent* MeshComponent = AsActor ? AsActor->FindComponentByClass<USkeletalMeshComponent>() : Cast<USkeletalMeshComponent>(&Owner);
37   Если (MeshComponent != nullptr)
39     Объявляет — FCharacterTrajectoryFragment& TrajectoryFragment = EntityView.GetFragmentData<FCharacterTrajectoryFragment>();
40     Записывает в TrajectoryFragment.MeshRelativeTransform значение MeshComponent->GetRelativeTransform()
44 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
45   Объявляет — const AActor* AsActor = Cast<AActor>(&Owner);
46   Объявляет — FMassDebugLogFragment& DebugLogFragment = EntityView.GetFragmentData<FMassDebugLogFragment>();
47   Записывает в DebugLogFragment.LogOwner значение AsActor
```

<a id="sym-664033"></a>

## UCharacterTrajectoryMovementTrait::BuildTemplate

Plugins/Runtime/MassGameplay/Source/MassCharacterTrajectory/Private/MassCharacterTrajectoryTrait.cpp, строка 55 · function

```
void UCharacterTrajectoryMovementTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

AST · строки 55–63

```
57 Вызывает Super::BuildTemplate(BuildContext, World)
59 Вызывает BuildContext.AddTag<FCharacterTrajectoryMovementTag>()
60 Вызывает BuildContext.AddTag<FMassCustomMovementTag>()
62 Вызывает BuildContext.RequireFragment<FCharacterTrajectoryFragment>()
```

<a id="sym-664034"></a>

## UCharacterTrajectoryMovementTrait::ValidateTemplate

Plugins/Runtime/MassGameplay/Source/MassCharacterTrajectory/Private/MassCharacterTrajectoryTrait.cpp, строка 65 · function

```
bool UCharacterTrajectoryMovementTrait::ValidateTemplate(const FMassEntityTemplateBuildContext & BuildContext,const UWorld & World,FAdditionalTraitRequirements & OutTraitRequirements) const
```

AST · строки 65–74

```
67 Если (!BuildContext.HasFragment<FCharacterTrajectoryFragment>())
69   Вызывает UE_LOG(LogMass, Error, TEXT("%s: CharacterTrajectoryMovement requires a Trajectory Generation trait (FCharacterTrajectoryFragment missing)"), *GetName())
70   Возвращает false
73 Возвращает Super::ValidateTemplate(BuildContext, World, OutTraitRequirements)
```

<a id="sym-664035"></a>

## IMassCharacterTrajectoryModule::Get

Plugins/Runtime/MassGameplay/Source/MassCharacterTrajectory/Public/IMassCharacterTrajectoryModule.h, строка 25 · function

```
IMassCharacterTrajectoryModule & IMassCharacterTrajectoryModule::Get()
```

Границы Ctags · строки 25–28

```
27 Возвращает FModuleManager::LoadModuleChecked<IMassCharacterTrajectoryModule>( "MassCharacterTrajectory" )
```

<a id="sym-664036"></a>

## IMassCharacterTrajectoryModule::IsAvailable

Plugins/Runtime/MassGameplay/Source/MassCharacterTrajectory/Public/IMassCharacterTrajectoryModule.h, строка 35 · function

```
bool IMassCharacterTrajectoryModule::IsAvailable()
```

AST · строки 35–38

```
37 Возвращает FModuleManager::Get().IsModuleLoaded( "MassCharacterTrajectory" )
```

<a id="sym-664037"></a>

## UCharacterTrajectoryDebugProcessor::UCharacterTrajectoryDebugProcessor

Plugins/Runtime/MassGameplay/Source/MassCharacterTrajectory/Public/MassCharacterTrajectoryDebugProcessor.h, строка 20 · prototype

```
UCharacterTrajectoryDebugProcessor::UCharacterTrajectoryDebugProcessor()
```

[Разбор связанной реализации](symbols-0665.md#sym-664011)

<a id="sym-664038"></a>

## UCharacterTrajectoryDebugProcessor::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassCharacterTrajectory/Public/MassCharacterTrajectoryDebugProcessor.h, строка 23 · prototype

```
void UCharacterTrajectoryDebugProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0665.md#sym-664012)

<a id="sym-664039"></a>

## UCharacterTrajectoryDebugProcessor::Execute

Plugins/Runtime/MassGameplay/Source/MassCharacterTrajectory/Public/MassCharacterTrajectoryDebugProcessor.h, строка 24 · prototype

```
void UCharacterTrajectoryDebugProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0665.md#sym-664013)

<a id="sym-664040"></a>

## USpringMovementToCharacterTrajectoryProcessor::USpringMovementToCharacterTrajectoryProcessor

Plugins/Runtime/MassGameplay/Source/MassCharacterTrajectory/Public/MassCharacterTrajectoryGenerationProcessors.h, строка 18 · prototype

```
USpringMovementToCharacterTrajectoryProcessor::USpringMovementToCharacterTrajectoryProcessor()
```

[Разбор связанной реализации](symbols-0665.md#sym-664015)

<a id="sym-664041"></a>

## USpringMovementToCharacterTrajectoryProcessor::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassCharacterTrajectory/Public/MassCharacterTrajectoryGenerationProcessors.h, строка 21 · prototype

```
void USpringMovementToCharacterTrajectoryProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0665.md#sym-664016)

<a id="sym-664042"></a>

## USpringMovementToCharacterTrajectoryProcessor::Execute

Plugins/Runtime/MassGameplay/Source/MassCharacterTrajectory/Public/MassCharacterTrajectoryGenerationProcessors.h, строка 22 · prototype

```
void USpringMovementToCharacterTrajectoryProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0665.md#sym-664017)

<a id="sym-664043"></a>

## UMovementToCharacterTrajectoryProcessor::UMovementToCharacterTrajectoryProcessor

Plugins/Runtime/MassGameplay/Source/MassCharacterTrajectory/Public/MassCharacterTrajectoryGenerationProcessors.h, строка 39 · prototype

```
UMovementToCharacterTrajectoryProcessor::UMovementToCharacterTrajectoryProcessor()
```

[Разбор связанной реализации](symbols-0665.md#sym-664019)

<a id="sym-664044"></a>

## UMovementToCharacterTrajectoryProcessor::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassCharacterTrajectory/Public/MassCharacterTrajectoryGenerationProcessors.h, строка 42 · prototype

```
void UMovementToCharacterTrajectoryProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0665.md#sym-664020)

<a id="sym-664045"></a>

## UMovementToCharacterTrajectoryProcessor::Execute

Plugins/Runtime/MassGameplay/Source/MassCharacterTrajectory/Public/MassCharacterTrajectoryGenerationProcessors.h, строка 43 · prototype

```
void UMovementToCharacterTrajectoryProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0665.md#sym-664021)

<a id="sym-664046"></a>

## UCharacterTrajectoryToMovementProcessor::UCharacterTrajectoryToMovementProcessor

Plugins/Runtime/MassGameplay/Source/MassCharacterTrajectory/Public/MassCharacterTrajectoryMovementProcessor.h, строка 18 · prototype

```
UCharacterTrajectoryToMovementProcessor::UCharacterTrajectoryToMovementProcessor()
```

[Разбор связанной реализации](symbols-0665.md#sym-664027)

<a id="sym-664047"></a>

## UCharacterTrajectoryToMovementProcessor::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassCharacterTrajectory/Public/MassCharacterTrajectoryMovementProcessor.h, строка 21 · prototype

```
void UCharacterTrajectoryToMovementProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0665.md#sym-664028)

<a id="sym-664048"></a>

## UCharacterTrajectoryToMovementProcessor::Execute

Plugins/Runtime/MassGameplay/Source/MassCharacterTrajectory/Public/MassCharacterTrajectoryMovementProcessor.h, строка 22 · prototype

```
void UCharacterTrajectoryToMovementProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0665.md#sym-664029)

<a id="sym-664049"></a>

## UCharacterTrajectoryTrait::BuildTemplate

Plugins/Runtime/MassGameplay/Source/MassCharacterTrajectory/Public/MassCharacterTrajectoryTrait.h, строка 36 · prototype

```
void UCharacterTrajectoryTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

[Разбор связанной реализации](symbols-0665.md#sym-664031)

<a id="sym-664050"></a>

## UCharacterTrajectoryMovementTrait::BuildTemplate

Plugins/Runtime/MassGameplay/Source/MassCharacterTrajectory/Public/MassCharacterTrajectoryTrait.h, строка 62 · prototype

```
void UCharacterTrajectoryMovementTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

[Разбор связанной реализации](symbols-0665.md#sym-664033)

<a id="sym-664051"></a>

## UCharacterTrajectoryMovementTrait::ValidateTemplate

Plugins/Runtime/MassGameplay/Source/MassCharacterTrajectory/Public/MassCharacterTrajectoryTrait.h, строка 63 · prototype

```
bool UCharacterTrajectoryMovementTrait::ValidateTemplate(const FMassEntityTemplateBuildContext & BuildContext,const UWorld & World,FAdditionalTraitRequirements & OutTraitRequirements) const
```

[Разбор связанной реализации](symbols-0665.md#sym-664034)

<a id="sym-664052"></a>

## FMassCommonModule::StartupModule

Plugins/Runtime/MassGameplay/Source/MassCommon/Private/MassCommonModule.cpp, строка 11 · prototype

```
void FMassCommonModule::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-664053"></a>

## FMassCommonModule::ShutdownModule

Plugins/Runtime/MassGameplay/Source/MassCommon/Private/MassCommonModule.cpp, строка 12 · prototype

```
void FMassCommonModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0665.md#sym-664055)

<a id="sym-664054"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/MassGameplay/Source/MassCommon/Private/MassCommonModule.cpp, строка 15 · function

```
IMPLEMENT_MODULE(FMassCommonModule,MassCommon)
```

Границы Ctags · строки 15–22

```
20 Пустое тело функции.
```

<a id="sym-664055"></a>

## FMassCommonModule::ShutdownModule

Plugins/Runtime/MassGameplay/Source/MassCommon/Private/MassCommonModule.cpp, строка 25 · function

```
void FMassCommonModule::ShutdownModule()
```

AST · строки 25–29

```
26 Пустое тело функции.
```

<a id="sym-664056"></a>

## UE::Mass::Utils::EntityQueueToArray

Plugins/Runtime/MassGameplay/Source/MassCommon/Private/MassCommonUtils.cpp, строка 19 · function

```
TArray<FMassEntityHandle> UE::Mass::Utils::EntityQueueToArray(TQueue<FMassEntityHandle,EQueueMode::Mpsc> & EntitiesQueue,const int32 EntitiesCount)
```

AST · строки 19–34

```
21 Вызывает check(EntitiesCount > 0)
22 Объявляет — TArray<FMassEntityHandle> EntitiesArray;
23 Вызывает EntitiesArray.AddUninitialized(EntitiesCount)
25 Объявляет — FMassEntityHandle TempEntity;
26 Объявляет — uint32 CurrentIndex = 0;
27 Цикл с условием — while (EntitiesQueue.Dequeue(TempEntity))
29   Записывает в EntitiesArray[CurrentIndex++] значение TempEntity
31 Вызывает ensure(CurrentIndex == EntitiesCount)
33 Возвращает MoveTemp(EntitiesArray)
```

<a id="sym-664057"></a>

## UE::Mass::Utils::IsDeterministic

Plugins/Runtime/MassGameplay/Source/MassCommon/Private/MassCommonUtils.cpp, строка 38 · function

```
bool UE::Mass::Utils::IsDeterministic()
```

AST · строки 38–41

```
40 Возвращает FApp::bUseFixedSeed
```

<a id="sym-664058"></a>

## UE::Mass::Utils::OverrideRandomSeedForTesting

Plugins/Runtime/MassGameplay/Source/MassCommon/Private/MassCommonUtils.cpp, строка 43 · function

```
int32 UE::Mass::Utils::OverrideRandomSeedForTesting(int32 InSeed)
```

AST · строки 43–50

```
45 Если (IsDeterministic())
47   Возвращает UE::Mass::Private::RandomSeedOverride
49 Возвращает InSeed
```

<a id="sym-664059"></a>

## UE::Mass::Utils::GenerateRandomSeed

Plugins/Runtime/MassGameplay/Source/MassCommon/Private/MassCommonUtils.cpp, строка 52 · function

```
int32 UE::Mass::Utils::GenerateRandomSeed()
```

AST · строки 52–59

```
54 Если (IsDeterministic())
56   Возвращает UE::Mass::Private::RandomSeedOverride
58 Возвращает FMath::Rand()
```

<a id="sym-664060"></a>

## IMassCommonModule::Get

Plugins/Runtime/MassGameplay/Source/MassCommon/Public/IMassCommonModule.h, строка 25 · function

```
IMassCommonModule & IMassCommonModule::Get()
```

Границы Ctags · строки 25–28

```
27 Возвращает FModuleManager::LoadModuleChecked<IMassCommonModule>( "MassCommon" )
```

<a id="sym-664061"></a>

## IMassCommonModule::IsAvailable

Plugins/Runtime/MassGameplay/Source/MassCommon/Public/IMassCommonModule.h, строка 35 · function

```
bool IMassCommonModule::IsAvailable()
```

AST · строки 35–38

```
37 Возвращает FModuleManager::Get().IsModuleLoaded( "MassCommon" )
```

<a id="sym-664062"></a>

## FMassNetworkID::FMassNetworkID

Plugins/Runtime/MassGameplay/Source/MassCommon/Public/MassCommonTypes.h, строка 34 · prototype

```
FMassNetworkID::FMassNetworkID()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-664063"></a>

## FMassNetworkID::FMassNetworkID

Plugins/Runtime/MassGameplay/Source/MassCommon/Public/MassCommonTypes.h, строка 35 · function

```
FMassNetworkID::FMassNetworkID(uint32 InID)
```

AST · строки 35–35

```
35 Инициализирует — : FSequentialIDBase(InID)
35 Пустое тело функции.
```

<a id="sym-664064"></a>

## FMassInt16Real::FMassInt16Real

Plugins/Runtime/MassGameplay/Source/MassCommon/Public/MassCommonTypes.h, строка 44 · prototype

```
FMassInt16Real::FMassInt16Real()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-664065"></a>

## FMassInt16Real::FMassInt16Real

Plugins/Runtime/MassGameplay/Source/MassCommon/Public/MassCommonTypes.h, строка 46 · function

```
FMassInt16Real::FMassInt16Real(const float InValue)
```

Передаёт управление Set с аргументами InValue. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает Set(InValue)
```

<a id="sym-664066"></a>

## FMassInt16Real::Set

Plugins/Runtime/MassGameplay/Source/MassCommon/Public/MassCommonTypes.h, строка 51 · function

```
void FMassInt16Real::Set(const float InValue)
```

AST · строки 51–54

```
53 Записывает в Value значение (int16)FMath::Clamp(FMath::RoundToInt32(InValue), -(int32)MAX_int16, (int32)MAX_int16)
```

<a id="sym-664067"></a>

## FMassInt16Real::Get

Plugins/Runtime/MassGameplay/Source/MassCommon/Public/MassCommonTypes.h, строка 56 · function

```
float FMassInt16Real::Get() const
```

AST · строки 56–59

```
58 Возвращает (float)Value
```

<a id="sym-664068"></a>

## FMassInt16Real::operator <

Plugins/Runtime/MassGameplay/Source/MassCommon/Public/MassCommonTypes.h, строка 61 · function

```
bool FMassInt16Real::operator <(const FMassInt16Real RHS) const
```

Результат определяет оператор < для левого операнда Value и правого операнда RHS.Value.

AST · строки 61–61

```
61 Возвращает Value < RHS.Value
```

<a id="sym-664069"></a>

## FMassInt16Real::operator <=

Plugins/Runtime/MassGameplay/Source/MassCommon/Public/MassCommonTypes.h, строка 62 · function

```
bool FMassInt16Real::operator <=(const FMassInt16Real RHS) const
```

Результат определяет оператор <= для левого операнда Value и правого операнда RHS.Value.

AST · строки 62–62

```
62 Возвращает Value <= RHS.Value
```

<a id="sym-664070"></a>

## FMassInt16Real::operator >

Plugins/Runtime/MassGameplay/Source/MassCommon/Public/MassCommonTypes.h, строка 63 · function

```
bool FMassInt16Real::operator >(const FMassInt16Real RHS) const
```

Результат определяет оператор > для левого операнда Value и правого операнда RHS.Value.

AST · строки 63–63

```
63 Возвращает Value > RHS.Value
```

<a id="sym-664071"></a>

## FMassInt16Real::operator >=

Plugins/Runtime/MassGameplay/Source/MassCommon/Public/MassCommonTypes.h, строка 64 · function

```
bool FMassInt16Real::operator >=(const FMassInt16Real RHS) const
```

Результат определяет оператор >= для левого операнда Value и правого операнда RHS.Value.

AST · строки 64–64

```
64 Возвращает Value >= RHS.Value
```

<a id="sym-664072"></a>

## FMassInt16Real::operator ==

Plugins/Runtime/MassGameplay/Source/MassCommon/Public/MassCommonTypes.h, строка 65 · function

```
bool FMassInt16Real::operator ==(const FMassInt16Real RHS) const
```

Результат определяет оператор == для левого операнда Value и правого операнда RHS.Value.

AST · строки 65–65

```
65 Возвращает Value == RHS.Value
```

<a id="sym-664073"></a>

## FMassInt16Real::operator !=

Plugins/Runtime/MassGameplay/Source/MassCommon/Public/MassCommonTypes.h, строка 66 · function

```
bool FMassInt16Real::operator !=(const FMassInt16Real RHS) const
```

Результат определяет оператор != для левого операнда Value и правого операнда RHS.Value.

AST · строки 66–66

```
66 Возвращает Value != RHS.Value
```

<a id="sym-664074"></a>

## FMassInt16Real10::FMassInt16Real10

Plugins/Runtime/MassGameplay/Source/MassCommon/Public/MassCommonTypes.h, строка 81 · prototype

```
FMassInt16Real10::FMassInt16Real10()
```

Явное объявление · строки 81–81

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-664075"></a>

## FMassInt16Real10::FMassInt16Real10

Plugins/Runtime/MassGameplay/Source/MassCommon/Public/MassCommonTypes.h, строка 83 · function

```
FMassInt16Real10::FMassInt16Real10(const float InValue)
```

Передаёт управление Set с аргументами InValue. Сам вызов записан как отдельная инструкция.

AST · строки 83–86

```
85 Вызывает Set(InValue)
```

<a id="sym-664076"></a>

## FMassInt16Real10::Set

Plugins/Runtime/MassGameplay/Source/MassCommon/Public/MassCommonTypes.h, строка 88 · function

```
void FMassInt16Real10::Set(const float InValue)
```

AST · строки 88–91

```
90 Записывает в Value значение (int16)FMath::Clamp(FMath::RoundToInt32(InValue * Scale), -(int32)MAX_int16, (int32)MAX_int16)
```

<a id="sym-664077"></a>

## FMassInt16Real10::Get

Plugins/Runtime/MassGameplay/Source/MassCommon/Public/MassCommonTypes.h, строка 93 · function

```
float FMassInt16Real10::Get() const
```

AST · строки 93–96

```
95 Возвращает (float)Value / Scale
```

<a id="sym-664078"></a>

## FMassInt16Real10::operator <

Plugins/Runtime/MassGameplay/Source/MassCommon/Public/MassCommonTypes.h, строка 98 · function

```
bool FMassInt16Real10::operator <(const FMassInt16Real10 RHS) const
```

Результат определяет оператор < для левого операнда Value и правого операнда RHS.Value.

AST · строки 98–98

```
98 Возвращает Value < RHS.Value
```

<a id="sym-664079"></a>

## FMassInt16Real10::operator <=

Plugins/Runtime/MassGameplay/Source/MassCommon/Public/MassCommonTypes.h, строка 99 · function

```
bool FMassInt16Real10::operator <=(const FMassInt16Real10 RHS) const
```

Результат определяет оператор <= для левого операнда Value и правого операнда RHS.Value.

AST · строки 99–99

```
99 Возвращает Value <= RHS.Value
```

<a id="sym-664080"></a>

## FMassInt16Real10::operator >

Plugins/Runtime/MassGameplay/Source/MassCommon/Public/MassCommonTypes.h, строка 100 · function

```
bool FMassInt16Real10::operator >(const FMassInt16Real10 RHS) const
```

Результат определяет оператор > для левого операнда Value и правого операнда RHS.Value.

AST · строки 100–100

```
100 Возвращает Value > RHS.Value
```

<a id="sym-664081"></a>

## FMassInt16Real10::operator >=

Plugins/Runtime/MassGameplay/Source/MassCommon/Public/MassCommonTypes.h, строка 101 · function

```
bool FMassInt16Real10::operator >=(const FMassInt16Real10 RHS) const
```

Результат определяет оператор >= для левого операнда Value и правого операнда RHS.Value.

AST · строки 101–101

```
101 Возвращает Value >= RHS.Value
```

<a id="sym-664082"></a>

## FMassInt16Real10::operator ==

Plugins/Runtime/MassGameplay/Source/MassCommon/Public/MassCommonTypes.h, строка 102 · function

```
bool FMassInt16Real10::operator ==(const FMassInt16Real10 RHS) const
```

Результат определяет оператор == для левого операнда Value и правого операнда RHS.Value.

AST · строки 102–102

```
102 Возвращает Value == RHS.Value
```

<a id="sym-664083"></a>

## FMassInt16Real10::operator !=

Plugins/Runtime/MassGameplay/Source/MassCommon/Public/MassCommonTypes.h, строка 103 · function

```
bool FMassInt16Real10::operator !=(const FMassInt16Real10 RHS) const
```

Результат определяет оператор != для левого операнда Value и правого операнда RHS.Value.

AST · строки 103–103

```
103 Возвращает Value != RHS.Value
```

<a id="sym-664084"></a>

## FMassSnorm8Vector::FMassSnorm8Vector

Plugins/Runtime/MassGameplay/Source/MassCommon/Public/MassCommonTypes.h, строка 118 · prototype

```
FMassSnorm8Vector::FMassSnorm8Vector()
```

Явное объявление · строки 118–118

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-664085"></a>

## FMassSnorm8Vector::FMassSnorm8Vector

Plugins/Runtime/MassGameplay/Source/MassCommon/Public/MassCommonTypes.h, строка 120 · function

```
FMassSnorm8Vector::FMassSnorm8Vector(const FVector & InVector)
```

Передаёт управление Set с аргументами InVector. Сам вызов записан как отдельная инструкция.

AST · строки 120–123

```
122 Вызывает Set(InVector)
```

<a id="sym-664086"></a>

## FMassSnorm8Vector::Set

Plugins/Runtime/MassGameplay/Source/MassCommon/Public/MassCommonTypes.h, строка 125 · function

```
void FMassSnorm8Vector::Set(const FVector & InVector)
```

AST · строки 125–130

```
127 Записывает в X значение (int8)FMath::Clamp(FMath::RoundToInt32(InVector.X * Scale), -(int32)MAX_int8, (int32)MAX_int8)
128 Записывает в Y значение (int8)FMath::Clamp(FMath::RoundToInt32(InVector.Y * Scale), -(int32)MAX_int8, (int32)MAX_int8)
129 Записывает в Z значение (int8)FMath::Clamp(FMath::RoundToInt32(InVector.Z * Scale), -(int32)MAX_int8, (int32)MAX_int8)
```

<a id="sym-664087"></a>

## FMassSnorm8Vector::Get

Plugins/Runtime/MassGameplay/Source/MassCommon/Public/MassCommonTypes.h, строка 132 · function

```
FVector FMassSnorm8Vector::Get() const
```

Возвращает результат FVector с аргументами X / Scale, Y / Scale, Z / Scale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает FVector(X / Scale, Y / Scale, Z / Scale)
```

<a id="sym-664088"></a>

## FMassSnorm8Vector2D::FMassSnorm8Vector2D

Plugins/Runtime/MassGameplay/Source/MassCommon/Public/MassCommonTypes.h, строка 156 · prototype

```
FMassSnorm8Vector2D::FMassSnorm8Vector2D()
```

Явное объявление · строки 156–156

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-664089"></a>

## FMassSnorm8Vector2D::FMassSnorm8Vector2D

Plugins/Runtime/MassGameplay/Source/MassCommon/Public/MassCommonTypes.h, строка 158 · function

```
FMassSnorm8Vector2D::FMassSnorm8Vector2D(const FVector2D & InVector)
```

Передаёт управление Set с аргументами InVector. Сам вызов записан как отдельная инструкция.

AST · строки 158–161

```
160 Вызывает Set(InVector)
```

<a id="sym-664090"></a>

## FMassSnorm8Vector2D::FMassSnorm8Vector2D

Plugins/Runtime/MassGameplay/Source/MassCommon/Public/MassCommonTypes.h, строка 163 · function

```
FMassSnorm8Vector2D::FMassSnorm8Vector2D(const FVector & InVector)
```

AST · строки 163–166

```
165 Вызывает Set(FVector2D(InVector))
```

<a id="sym-664091"></a>

## FMassSnorm8Vector2D::Set

Plugins/Runtime/MassGameplay/Source/MassCommon/Public/MassCommonTypes.h, строка 168 · function

```
void FMassSnorm8Vector2D::Set(const FVector2D & InVector)
```

AST · строки 168–172

```
170 Записывает в X значение (int8)FMath::Clamp(FMath::RoundToInt32(InVector.X * Scale), -(int32)MAX_int8, (int32)MAX_int8)
171 Записывает в Y значение (int8)FMath::Clamp(FMath::RoundToInt32(InVector.Y * Scale), -(int32)MAX_int8, (int32)MAX_int8)
```

<a id="sym-664092"></a>

## FMassSnorm8Vector2D::Get

Plugins/Runtime/MassGameplay/Source/MassCommon/Public/MassCommonTypes.h, строка 174 · function

```
FVector2D FMassSnorm8Vector2D::Get() const
```

Возвращает результат FVector2D с аргументами X / Scale, Y / Scale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–177

```
176 Возвращает FVector2D(X / Scale, Y / Scale)
```

<a id="sym-664093"></a>

## FMassSnorm8Vector2D::GetVector

Plugins/Runtime/MassGameplay/Source/MassCommon/Public/MassCommonTypes.h, строка 179 · function

```
FVector FMassSnorm8Vector2D::GetVector(const float InZ=0.0f) const
```

Возвращает результат FVector с аргументами X / Scale, Y / Scale, InZ. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–182

```
181 Возвращает FVector(X / Scale, Y / Scale, InZ)
```

<a id="sym-664094"></a>

## FMassUnorm8Real::FMassUnorm8Real

Plugins/Runtime/MassGameplay/Source/MassCommon/Public/MassCommonTypes.h, строка 200 · prototype

```
FMassUnorm8Real::FMassUnorm8Real()
```

Явное объявление · строки 200–200

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-664095"></a>

## FMassUnorm8Real::FMassUnorm8Real

Plugins/Runtime/MassGameplay/Source/MassCommon/Public/MassCommonTypes.h, строка 202 · function

```
FMassUnorm8Real::FMassUnorm8Real(const float InValue)
```

Передаёт управление Set с аргументами InValue. Сам вызов записан как отдельная инструкция.

AST · строки 202–205

```
204 Вызывает Set(InValue)
```

<a id="sym-664096"></a>

## FMassUnorm8Real::Set

Plugins/Runtime/MassGameplay/Source/MassCommon/Public/MassCommonTypes.h, строка 207 · function

```
void FMassUnorm8Real::Set(const float InValue)
```

AST · строки 207–210

```
209 Записывает в Value значение (int8)FMath::Clamp(FMath::RoundToInt32(InValue * Scale), 0, (int32)MAX_uint8)
```

<a id="sym-664097"></a>

## FMassUnorm8Real::Get

Plugins/Runtime/MassGameplay/Source/MassCommon/Public/MassCommonTypes.h, строка 212 · function

```
float FMassUnorm8Real::Get() const
```

AST · строки 212–215

```
214 Возвращает (Value / Scale)
```

<a id="sym-664098"></a>

## FMassInt16Vector::FMassInt16Vector

Plugins/Runtime/MassGameplay/Source/MassCommon/Public/MassCommonTypes.h, строка 228 · prototype

```
FMassInt16Vector::FMassInt16Vector()
```

Явное объявление · строки 228–228

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-664099"></a>

## FMassInt16Vector::FMassInt16Vector

Plugins/Runtime/MassGameplay/Source/MassCommon/Public/MassCommonTypes.h, строка 229 · function

```
FMassInt16Vector::FMassInt16Vector(const FVector & InVector)
```

Передаёт управление Set с аргументами InVector. Сам вызов записан как отдельная инструкция.

AST · строки 229–232

```
231 Вызывает Set(InVector)
```

<a id="sym-664100"></a>

## FMassInt16Vector::Set

Plugins/Runtime/MassGameplay/Source/MassCommon/Public/MassCommonTypes.h, строка 234 · function

```
void FMassInt16Vector::Set(const FVector & InVector)
```

AST · строки 234–239

```
236 Записывает в X значение (int16)FMath::Clamp(FMath::RoundToInt32(InVector.X), -(int32)MAX_int16, (int32)MAX_int16)
237 Записывает в Y значение (int16)FMath::Clamp(FMath::RoundToInt32(InVector.Y), -(int32)MAX_int16, (int32)MAX_int16)
238 Записывает в Z значение (int16)FMath::Clamp(FMath::RoundToInt32(InVector.Z), -(int32)MAX_int16, (int32)MAX_int16)
```

<a id="sym-664101"></a>

## FMassInt16Vector::Get

Plugins/Runtime/MassGameplay/Source/MassCommon/Public/MassCommonTypes.h, строка 241 · function

```
FVector FMassInt16Vector::Get() const
```

Возвращает результат FVector с аргументами X, Y, Z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 241–244

```
243 Возвращает FVector(X, Y, Z)
```

<a id="sym-664102"></a>

## FMassInt16Vector2D::FMassInt16Vector2D

Plugins/Runtime/MassGameplay/Source/MassCommon/Public/MassCommonTypes.h, строка 263 · prototype

```
FMassInt16Vector2D::FMassInt16Vector2D()
```

Явное объявление · строки 263–263

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-664103"></a>

## FMassInt16Vector2D::FMassInt16Vector2D

Plugins/Runtime/MassGameplay/Source/MassCommon/Public/MassCommonTypes.h, строка 264 · function

```
FMassInt16Vector2D::FMassInt16Vector2D(const FVector2D & InVector)
```

Передаёт управление Set с аргументами InVector. Сам вызов записан как отдельная инструкция.

AST · строки 264–267

```
266 Вызывает Set(InVector)
```

<a id="sym-664104"></a>

## FMassInt16Vector2D::FMassInt16Vector2D

Plugins/Runtime/MassGameplay/Source/MassCommon/Public/MassCommonTypes.h, строка 268 · function

```
FMassInt16Vector2D::FMassInt16Vector2D(const FVector & InVector)
```

AST · строки 268–271

```
270 Вызывает Set(FVector2D(InVector))
```

<a id="sym-664105"></a>

## FMassInt16Vector2D::Set

Plugins/Runtime/MassGameplay/Source/MassCommon/Public/MassCommonTypes.h, строка 273 · function

```
void FMassInt16Vector2D::Set(const FVector2D & InVector)
```

AST · строки 273–277

```
275 Записывает в X значение (int16)FMath::Clamp(FMath::RoundToInt32(InVector.X), -(int32)MAX_int16, (int32)MAX_int16)
276 Записывает в Y значение (int16)FMath::Clamp(FMath::RoundToInt32(InVector.Y), -(int32)MAX_int16, (int32)MAX_int16)
```

<a id="sym-664106"></a>

## FMassInt16Vector2D::Get

Plugins/Runtime/MassGameplay/Source/MassCommon/Public/MassCommonTypes.h, строка 279 · function

```
FVector2D FMassInt16Vector2D::Get() const
```

Возвращает результат FVector2D с аргументами X, Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 279–282

```
281 Возвращает FVector2D(X, Y)
```

<a id="sym-664107"></a>

## FMassInt16Vector2D::GetVector

Plugins/Runtime/MassGameplay/Source/MassCommon/Public/MassCommonTypes.h, строка 284 · function

```
FVector FMassInt16Vector2D::GetVector(const float InZ=0.0f) const
```

Возвращает результат FVector с аргументами X, Y, InZ. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 284–287

```
286 Возвращает FVector(X, Y, InZ)
```

<a id="sym-664108"></a>

## UE::Mass::Utils::EntityQueueToArray

Plugins/Runtime/MassGameplay/Source/MassCommon/Public/MassCommonUtils.h, строка 21 · prototype

```
TArray<FMassEntityHandle> UE::Mass::Utils::EntityQueueToArray(TQueue<FMassEntityHandle,EQueueMode::Mpsc> & EntitiesQueue,const int32 EntitiesCount)
```

[Разбор связанной реализации](symbols-0665.md#sym-664056)

Комментарий исходника

```
Creates a TArray of entities based on the given EntitiesQueue. Note that it's the caller's responsibility to 
ensure EntitiesCount > 0, otherwise the function will fail a check (with explosive results).
```

<a id="sym-664109"></a>

## UE::Mass::Utils::IsDeterministic

Plugins/Runtime/MassGameplay/Source/MassCommon/Public/MassCommonUtils.h, строка 29 · prototype

```
bool UE::Mass::Utils::IsDeterministic()
```

[Разбор связанной реализации](symbols-0665.md#sym-664057)

Комментарий исходника

```
If this is true, then the mass systems should strive to be as deterministic as possible, this will also enable the fixed random seed
Currently maps to FApp::bUseFixedSeed
```

<a id="sym-664110"></a>

## UE::Mass::Utils::OverrideRandomSeedForTesting

Plugins/Runtime/MassGameplay/Source/MassCommon/Public/MassCommonUtils.h, строка 34 · prototype

```
int32 UE::Mass::Utils::OverrideRandomSeedForTesting(int32 InSeed)
```

[Разбор связанной реализации](symbols-0665.md#sym-664058)

Комментарий исходника

```
If IsDeterministic() returns true, then this function will return the value of ai.massrepresentation.OverrideRandomSeed in place of InSeed
```

<a id="sym-664111"></a>

## UE::Mass::Utils::GenerateRandomSeed

Plugins/Runtime/MassGameplay/Source/MassCommon/Public/MassCommonUtils.h, строка 39 · prototype

```
int32 UE::Mass::Utils::GenerateRandomSeed()
```

[Разбор связанной реализации](symbols-0665.md#sym-664059)

Комментарий исходника

```
If IsDeterministic() returns true, then this function will return the value of ai.massrepresentation.OverrideRandomSeed in place of FMath::Rand()
```

<a id="sym-664112"></a>

## UE::Mass::Utils::IsDeterministic

Plugins/Runtime/MassGameplay/Source/MassCommon/Public/MassCommonUtils.h, строка 43 · function

```
bool UE::Mass::Utils::IsDeterministic()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 43–43

```
43 Возвращает false
```

<a id="sym-664113"></a>

## UE::Mass::Utils::OverrideRandomSeedForTesting

Plugins/Runtime/MassGameplay/Source/MassCommon/Public/MassCommonUtils.h, строка 45 · function

```
int32 UE::Mass::Utils::OverrideRandomSeedForTesting(int32 InSeed)
```

AST · строки 45–45

```
45 Возвращает InSeed
```

<a id="sym-664114"></a>

## UE::Mass::Utils::GenerateRandomSeed

Plugins/Runtime/MassGameplay/Source/MassCommon/Public/MassCommonUtils.h, строка 47 · function

```
int32 UE::Mass::Utils::GenerateRandomSeed()
```

Возвращает результат FMath::Rand без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает FMath::Rand()
```

<a id="sym-664115"></a>

## UE::RandomSequence::FibonacciHash

Plugins/Runtime/MassGameplay/Source/MassCommon/Public/RandomSequence.h, строка 31 · function

```
uint32 UE::RandomSequence::FibonacciHash(const int32 SeqIndex)
```

AST · строки 31–36

```
33 Объявляет — constexpr uint32 K = 2654435769u;
35 Возвращает (uint32)(SeqIndex + 1) * K
```

<a id="sym-664116"></a>

## UE::RandomSequence::FRand

Plugins/Runtime/MassGameplay/Source/MassCommon/Public/RandomSequence.h, строка 42 · function

```
float UE::RandomSequence::FRand(const int32 SeqIndex)
```

AST · строки 42–47

```
44 Объявляет — float Result;
45 Записывает в *(uint32*)&Result значение 0x3F800000U | (FibonacciHash(SeqIndex) >> 9)
46 Возвращает Result - 1.0f
```

<a id="sym-664117"></a>

## UE::RandomSequence::RandHelper

Plugins/Runtime/MassGameplay/Source/MassCommon/Public/RandomSequence.h, строка 53 · function

```
int32 UE::RandomSequence::RandHelper(const int32 SeqIndex,const int32 A)
```

AST · строки 53–56

```
55 Возвращает (int32)(((int64)FibonacciHash(SeqIndex) * (int64)A) >> 32)
```

<a id="sym-664118"></a>

## UE::RandomSequence::RandRange

Plugins/Runtime/MassGameplay/Source/MassCommon/Public/RandomSequence.h, строка 62 · function

```
int32 UE::RandomSequence::RandRange(const int32 SeqIndex,const int32 InMin,const int32 InMax)
```

AST · строки 62–66

```
64 Объявляет — const int32 Range = (InMax - InMin) + 1;
65 Возвращает InMin + RandHelper(SeqIndex, Range)
```

<a id="sym-664119"></a>

## UE::RandomSequence::FRandRange

Plugins/Runtime/MassGameplay/Source/MassCommon/Public/RandomSequence.h, строка 72 · function

```
float UE::RandomSequence::FRandRange(const int32 SeqIndex,const float InMin,const float InMax)
```

AST · строки 72–75

```
74 Возвращает InMin + (InMax - InMin) * FRand(SeqIndex)
```

<a id="sym-664120"></a>

## UE::RandomSequence::RandRange

Plugins/Runtime/MassGameplay/Source/MassCommon/Public/RandomSequence.h, строка 81 · function

```
float UE::RandomSequence::RandRange(const int32 SeqIndex,const float InMin,const float InMax)
```

Возвращает результат FRandRange с аргументами SeqIndex, InMin, InMax. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает FRandRange(SeqIndex, InMin, InMax)
```

<a id="sym-664121"></a>

## UE::RandomSequence::FibocciHash

Plugins/Runtime/MassGameplay/Source/MassCommon/Public/RandomSequence.h, строка 87 · function

```
uint32 UE::RandomSequence::FibocciHash(const int32 SeqIndex)
```

Возвращает результат FibonacciHash с аргументами SeqIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает FibonacciHash(SeqIndex)
```

<a id="sym-664122"></a>

## UMassEnvQueryGenerator::UMassEnvQueryGenerator

Plugins/Runtime/MassGameplay/Source/MassEQS/Private/Generators/MassEnvQueryGenerator.cpp, строка 8 · function

```
UMassEnvQueryGenerator::UMassEnvQueryGenerator(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–12

```
9 Инициализирует — : Super(ObjectInitializer)
11 Записывает в bCanRunAsync значение true
```

<a id="sym-664123"></a>

## UMassEnvQueryGenerator::GenerateItems

Plugins/Runtime/MassGameplay/Source/MassEQS/Private/Generators/MassEnvQueryGenerator.cpp, строка 14 · function

```
void UMassEnvQueryGenerator::GenerateItems(FEnvQueryInstance & QueryInstance) const
```

Передаёт управление MassEQSRequestHandler.SendOrRecieveRequest с аргументами QueryInstance, *this. Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает MassEQSRequestHandler.SendOrRecieveRequest(QueryInstance, *this)
```

<a id="sym-664124"></a>

## UMassEnvQueryGenerator_MassEntityHandles::UMassEnvQueryGenerator_MassEntityHandles

Plugins/Runtime/MassGameplay/Source/MassEQS/Private/Generators/MassEnvQueryGenerator_MassEntityHandles.cpp, строка 12 · function

```
UMassEnvQueryGenerator_MassEntityHandles::UMassEnvQueryGenerator_MassEntityHandles(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–19

```
13 Инициализирует — : Super(ObjectInitializer)
15 Записывает в ItemType значение UEnvQueryItemType_MassEntityHandle::StaticClass()
17 Записывает в SearchRadius.DefaultValue значение 500.0f
18 Записывает в SearchCenter значение UEnvQueryContext_Querier::StaticClass()
```

<a id="sym-664125"></a>

## UMassEnvQueryGenerator_MassEntityHandles::TryAcquireResults

Plugins/Runtime/MassGameplay/Source/MassEQS/Private/Generators/MassEnvQueryGenerator_MassEntityHandles.cpp, строка 21 · function

```
bool UMassEnvQueryGenerator_MassEntityHandles::TryAcquireResults(FEnvQueryInstance & QueryInstance) const
```

AST · строки 21–33

```
23 Вызывает check(MassEQSRequestHandler.MassEQSSubsystem)
25 Объявляет — TUniquePtr<FMassEQSRequestData> RawRequestData = MassEQSRequestHandler.MassEQSSubsystem->TryAcquireResults(MassEQSRequestHandler.RequestHandle);
26 Если (FMassEnvQueryResultData_MassEntityHandles* RequestData = FMassEQSUtils::TryAndEnsureCast<FMassEnvQueryResultData_MassEntityHandles>(RawRequestData))
28   Вызывает QueryInstance.AddItemData<UEnvQueryItemType_MassEntityHandle>(RequestData->GeneratedEntityInfo)
29   Возвращает true
32 Возвращает false
```

<a id="sym-664126"></a>

## UMassEnvQueryGenerator_MassEntityHandles::GetRequestData

Plugins/Runtime/MassGameplay/Source/MassEQS/Private/Generators/MassEnvQueryGenerator_MassEntityHandles.cpp, строка 35 · function

```
TUniquePtr<FMassEQSRequestData> UMassEnvQueryGenerator_MassEntityHandles::GetRequestData(FEnvQueryInstance & QueryInstance) const
```

AST · строки 35–41

```
37 Объявляет — TArray<FVector> PreparedContextPositions = {};
38 Вызывает QueryInstance.PrepareContext(SearchCenter, PreparedContextPositions)
40 Возвращает MakeUnique<FMassEQSRequestData_MassEntityHandles>(MoveTemp(PreparedContextPositions), SearchRadius.GetValue())
```

<a id="sym-664127"></a>

## UEnvQueryItemType_MassEntityHandle::UEnvQueryItemType_MassEntityHandle

Plugins/Runtime/MassGameplay/Source/MassEQS/Private/Items/EnvQueryItemType_MassEntityHandle.cpp, строка 9 · function

```
UEnvQueryItemType_MassEntityHandle::UEnvQueryItemType_MassEntityHandle()
```

AST · строки 9–12

```
11 Записывает в ValueSize значение sizeof(FMassEnvQueryEntityInfo)
```

<a id="sym-664128"></a>

## UEnvQueryItemType_MassEntityHandle::GetValue

Plugins/Runtime/MassGameplay/Source/MassEQS/Private/Items/EnvQueryItemType_MassEntityHandle.cpp, строка 14 · function

```
const FMassEnvQueryEntityInfo & UEnvQueryItemType_MassEntityHandle::GetValue(const uint8 * RawData)
```

Границы Ctags · строки 14–17

```
16 Возвращает GetValueFromMemory<FMassEnvQueryEntityInfo>(RawData)
```

<a id="sym-664129"></a>

## UEnvQueryItemType_MassEntityHandle::SetValue

Plugins/Runtime/MassGameplay/Source/MassEQS/Private/Items/EnvQueryItemType_MassEntityHandle.cpp, строка 19 · function

```
void UEnvQueryItemType_MassEntityHandle::SetValue(uint8 * RawData,const FMassEnvQueryEntityInfo & Value)
```

AST · строки 19–22

```
21 Возвращает SetValueInMemory<FMassEnvQueryEntityInfo>(RawData, Value)
```

<a id="sym-664130"></a>

## UEnvQueryItemType_MassEntityHandle::GetItemLocation

Plugins/Runtime/MassGameplay/Source/MassEQS/Private/Items/EnvQueryItemType_MassEntityHandle.cpp, строка 24 · function

```
FVector UEnvQueryItemType_MassEntityHandle::GetItemLocation(const uint8 * RawData) const
```

AST · строки 24–28

```
26 Объявляет — const FMassEnvQueryEntityInfo& EntityInfo = GetValue(RawData);
27 Возвращает EntityInfo.CachedTransform.GetLocation()
```

<a id="sym-664131"></a>

## UEnvQueryItemType_MassEntityHandle::GetItemRotation

Plugins/Runtime/MassGameplay/Source/MassEQS/Private/Items/EnvQueryItemType_MassEntityHandle.cpp, строка 30 · function

```
FRotator UEnvQueryItemType_MassEntityHandle::GetItemRotation(const uint8 * RawData) const
```

AST · строки 30–34

```
32 Объявляет — const FMassEnvQueryEntityInfo& EntityInfo = GetValue(RawData);
33 Возвращает EntityInfo.CachedTransform.GetRotation().Rotator()
```

<a id="sym-664132"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/MassGameplay/Source/MassEQS/Private/MassEQS.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogMassEQS)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-664133"></a>

## IMPLEMENT_GAME_MODULE

Plugins/Runtime/MassGameplay/Source/MassEQS/Private/MassEQS.cpp, строка 7 · prototype

```
IMPLEMENT_GAME_MODULE(FMassEQSModule,MassEQS)
```

[Одноимённые определения макроса](macros.md#macro-643)

<a id="sym-664134"></a>

## UMassEQSBlueprintLibrary::UMassEQSBlueprintLibrary

Plugins/Runtime/MassGameplay/Source/MassEQS/Private/MassEQSBlueprintLibrary.cpp, строка 15 · function

```
UMassEQSBlueprintLibrary::UMassEQSBlueprintLibrary(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–18

```
16 Инициализирует — : UBlueprintFunctionLibrary(ObjectInitializer)
17 Пустое тело функции.
```

<a id="sym-664135"></a>

## UMassEQSBlueprintLibrary::SendSignalToEntity

Plugins/Runtime/MassGameplay/Source/MassEQS/Private/MassEQSBlueprintLibrary.cpp, строка 24 · function

```
void UMassEQSBlueprintLibrary::SendSignalToEntity(const AActor * Owner,const FMassEnvQueryEntityInfoBlueprintWrapper & EntityInfo,const FName Signal)
```

AST · строки 24–49

```
26 Если (!ensureMsgf(Owner, TEXT("Must supply owner to function. Reference to self should suffice.")))
28   Завершает вызов без значения
31 Объявляет — const UWorld* World = Owner->GetWorld();
32 Вызывает check(World)
34 Объявляет — UMassEntitySubsystem* EntitySubsystem = World->GetSubsystem<UMassEntitySubsystem>();
35 Вызывает check(EntitySubsystem)
37 Объявляет — UMassSignalSubsystem* SignalSubsystem = World->GetSubsystem<UMassSignalSubsystem>();
38 Вызывает check(SignalSubsystem)
40 Объявляет — FMassEntityManager& EntityManager = EntitySubsystem->GetMutableEntityManager();
42 Объявляет — FMassEntityHandle EntityHandle = EntityInfo.GetEntityHandle();
43 Если (!EntityManager.IsEntityValid(EntityHandle))
45   Завершает вызов без значения
48 Вызывает SignalSubsystem->SignalEntity(Signal, EntityHandle)
```

<a id="sym-664136"></a>

## UMassEQSBlueprintLibrary::GetCurrentEntityPosition

Plugins/Runtime/MassGameplay/Source/MassEQS/Private/MassEQSBlueprintLibrary.cpp, строка 55 · function

```
FVector UMassEQSBlueprintLibrary::GetCurrentEntityPosition(const AActor * Owner,const FMassEnvQueryEntityInfoBlueprintWrapper & EntityInfo)
```

AST · строки 55–77

```
57 Если (!ensureMsgf(Owner, TEXT("Must supply owner to function. Reference to self should suffice.")))
59   Возвращает FVector::ZeroVector
62 Объявляет — const UWorld* World = Owner->GetWorld();
63 Вызывает check(World)
65 Объявляет — UMassEntitySubsystem* EntitySubsystem = World->GetSubsystem<UMassEntitySubsystem>();
66 Вызывает check(EntitySubsystem)
68 Объявляет — FMassEntityManager& EntityManager = EntitySubsystem->GetMutableEntityManager();
70 Объявляет — const FTransformFragment* TransformFragment = EntityManager.GetFragmentDataPtr<FTransformFragment>(EntityInfo.GetEntityHandle());
71 Если (TransformFragment)
73   Возвращает TransformFragment->GetTransform().GetLocation()
76 Возвращает FVector::ZeroVector
```

<a id="sym-664137"></a>

## UMassEQSBlueprintLibrary::ContainsEntity

Plugins/Runtime/MassGameplay/Source/MassEQS/Private/MassEQSBlueprintLibrary.cpp, строка 79 · function

```
bool UMassEQSBlueprintLibrary::ContainsEntity(const TArray<FMassEnvQueryEntityInfoBlueprintWrapper> & EntityList,const FMassEnvQueryEntityInfoBlueprintWrapper & EntityInfo)
```

AST · строки 79–90

```
81 Перебор — for (const FMassEnvQueryEntityInfoBlueprintWrapper& Entity : EntityList)
83   Если (Entity == EntityInfo)
85     Возвращает true
89 Возвращает false
```

<a id="sym-664138"></a>

## UMassEQSBlueprintLibrary::GetEnviromentQueryResultAsEntityInfo

Plugins/Runtime/MassGameplay/Source/MassEQS/Private/MassEQSBlueprintLibrary.cpp, строка 92 · function

```
TArray<FMassEnvQueryEntityInfoBlueprintWrapper> UMassEQSBlueprintLibrary::GetEnviromentQueryResultAsEntityInfo(const UEnvQueryInstanceBlueprintWrapper * QueryInstance)
```

AST · строки 92–118

```
94 Вызывает check(QueryInstance)
96 Объявляет — TArray<FMassEnvQueryEntityInfoBlueprintWrapper> ResultInfo = {};
98 Если (const FEnvQueryResult* QueryResult = QueryInstance->GetQueryResult())
100   Объявляет — const TSubclassOf<UEnvQueryItemType> ItemType = QueryResult->ItemType;
101   Объявляет — const EEnvQueryRunMode::Type RunMode = QueryInstance->GetRunMode();
103   Если ((QueryResult->GetRawStatus() == EEnvQueryStatus::Success) && ItemType && ItemType->IsChildOf(UEnvQueryItemType_MassEntityHandle::StaticClass()))
106     Если (RunMode != EEnvQueryRunMode::AllMatching)
108       Вызывает ResultInfo.Add(GetItemAsEntityInfoBPWrapper(QueryResult, 0))
110     Иначе
112       Вызывает GetAllAsEntityInfoBPWrappers(QueryResult, ResultInfo)
117 Возвращает ResultInfo
```

<a id="sym-664139"></a>

## UMassEQSBlueprintLibrary::GetItemAsEntityInfoBPWrapper

Plugins/Runtime/MassGameplay/Source/MassEQS/Private/MassEQSBlueprintLibrary.cpp, строка 120 · function

```
FMassEnvQueryEntityInfoBlueprintWrapper UMassEQSBlueprintLibrary::GetItemAsEntityInfoBPWrapper(const FEnvQueryResult * QueryResult,int32 Index)
```

AST · строки 120–128

```
122 Объявляет — UEnvQueryItemType_MassEntityHandle* DefTypeOb = QueryResult->ItemType->GetDefaultObject<UEnvQueryItemType_MassEntityHandle>();
124 Вызывает check(DefTypeOb != nullptr)
125 Объявляет — FMassEnvQueryEntityInfo EntityInfo = DefTypeOb->GetValue(QueryResult->RawData.GetData() + QueryResult->Items[Index].DataOffset);
127 Возвращает FMassEnvQueryEntityInfoBlueprintWrapper(EntityInfo)
```

<a id="sym-664140"></a>

## UMassEQSBlueprintLibrary::GetAllAsEntityInfoBPWrappers

Plugins/Runtime/MassGameplay/Source/MassEQS/Private/MassEQSBlueprintLibrary.cpp, строка 130 · function

```
void UMassEQSBlueprintLibrary::GetAllAsEntityInfoBPWrappers(const FEnvQueryResult * QueryResult,TArray<FMassEnvQueryEntityInfoBlueprintWrapper> & OutInfo)
```

AST · строки 130–142

```
132 Объявляет — UEnvQueryItemType_MassEntityHandle* DefTypeOb = QueryResult->ItemType->GetDefaultObject<UEnvQueryItemType_MassEntityHandle>();
133 Вызывает check(DefTypeOb != nullptr)
135 Вызывает OutInfo.Reserve(OutInfo.Num() + QueryResult->Items.Num())
137 Перебор — for (const FEnvQueryItem& Item : QueryResult->Items)
139   Объявляет — FMassEnvQueryEntityInfo EntityInfo = DefTypeOb->GetValue(QueryResult->RawData.GetData() + Item.DataOffset);
140   Вызывает OutInfo.Add(FMassEnvQueryEntityInfoBlueprintWrapper(EntityInfo))
```

<a id="sym-664141"></a>

## UMassEQSSubsystem::PushRequest

Plugins/Runtime/MassGameplay/Source/MassEQS/Private/MassEQSSubsystem.cpp, строка 20 · function

```
FMassEQSRequestHandle UMassEQSSubsystem::PushRequest(const FEnvQueryInstance & QueryInstance,const int32 RequestQueueIndex,TUniquePtr<FMassEQSRequestData> && Request)
```

AST · строки 20–36

```
23 Вызывает UE_MT_SCOPED_READ_ACCESS(RequestAccessDetector)
24 Вызывает check(RequestQueueIndex >= 0)
26 Объявляет — FMassEQSRequestHandle RequestHandle = HandleManager.GetNextHandle();
27 Записывает в Request.Get()->RequestHandle значение RequestHandle
31 Вызывает FMassEQSUtils::GetAllAsEntityHandles(QueryInstance, Request->EntityHandles)
33 Вызывает RequestQueues[RequestQueueIndex].Enqueue(MoveTemp(Request))
35 Возвращает RequestHandle
```

<a id="sym-664142"></a>

## UMassEQSSubsystem::PopRequest

Plugins/Runtime/MassGameplay/Source/MassEQS/Private/MassEQSSubsystem.cpp, строка 39 · function

```
TUniquePtr<FMassEQSRequestData> UMassEQSSubsystem::PopRequest(const int32 RequestQueueIndex)
```

AST · строки 39–49

```
42 Вызывает UE_MT_SCOPED_READ_ACCESS(RequestAccessDetector)
43 Вызывает check(RequestQueueIndex >= 0)
45 Объявляет — TUniquePtr<FMassEQSRequestData> OutRequest = nullptr;
46 Вызывает RequestQueues[RequestQueueIndex].Dequeue(OutRequest)
48 Возвращает OutRequest
```

<a id="sym-664143"></a>

## UMassEQSSubsystem::SubmitResults

Plugins/Runtime/MassGameplay/Source/MassEQS/Private/MassEQSSubsystem.cpp, строка 55 · function

```
void UMassEQSSubsystem::SubmitResults(FMassEQSRequestHandle RequestHandle,TUniquePtr<FMassEQSRequestData> && Result)
```

AST · строки 55–71

```
57 Вызывает UE_MT_SCOPED_WRITE_ACCESS(ResultAccessDetector)
59 Вызывает check(RequestHandle.IsValid())
61 Объявляет — int32 CancelledRequestIndex = CancelledRequests.Find(RequestHandle);
62 Если (CancelledRequestIndex >= 0)
64   Вызывает CancelledRequests.RemoveAt(CancelledRequestIndex)
65   Вызывает FinalizeRequest(RequestHandle)
66   Завершает вызов без значения
69 Записывает в Result->RequestHandle значение RequestHandle
70 Вызывает Results.Add(RequestHandle, MoveTemp(Result))
```

<a id="sym-664144"></a>

## UMassEQSSubsystem::TryAcquireResults

Plugins/Runtime/MassGameplay/Source/MassEQS/Private/MassEQSSubsystem.cpp, строка 73 · function

```
TUniquePtr<FMassEQSRequestData> UMassEQSSubsystem::TryAcquireResults(FMassEQSRequestHandle RequestHandle)
```

AST · строки 73–87

```
75 Вызывает UE_MT_SCOPED_WRITE_ACCESS(ResultAccessDetector)
78 Вызывает check(RequestHandle.IsValid())
80 Объявляет — TUniquePtr<FMassEQSRequestData> Result = nullptr;
81 Если (Results.RemoveAndCopyValue(RequestHandle, Result))
83   Вызывает FinalizeRequest(RequestHandle)
86 Возвращает Result
```

<a id="sym-664145"></a>

## UMassEQSSubsystem::FinalizeRequest

Plugins/Runtime/MassGameplay/Source/MassEQS/Private/MassEQSSubsystem.cpp, строка 93 · function

```
void UMassEQSSubsystem::FinalizeRequest(FMassEQSRequestHandle RequestHandle)
```

Передаёт управление HandleManager.RemoveHandle с аргументами RequestHandle. Сам вызов записан как отдельная инструкция.

AST · строки 93–96

```
95 Вызывает HandleManager.RemoveHandle(RequestHandle)
```

<a id="sym-664146"></a>

## UMassEQSSubsystem::Initialize

Plugins/Runtime/MassGameplay/Source/MassEQS/Private/MassEQSSubsystem.cpp, строка 98 · function

```
void UMassEQSSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 98–104

```
100 Вызывает Super::Initialize(Collection)
101 Записывает в bIsInitialized значение true
103 Вызывает OverrideSubsystemTraits<UMassEQSSubsystem>(Collection)
```

<a id="sym-664147"></a>

## UMassEQSSubsystem::Deinitialize

Plugins/Runtime/MassGameplay/Source/MassEQS/Private/MassEQSSubsystem.cpp, строка 106 · function

```
void UMassEQSSubsystem::Deinitialize()
```

AST · строки 106–118

```
108 Вызывает UE_MT_SCOPED_WRITE_ACCESS(RequestAccessDetector)
109 Вызывает UE_MT_SCOPED_WRITE_ACCESS(ResultAccessDetector)
111 Вызывает Super::Deinitialize()
113 Вызывает Results.Empty()
114 Вызывает RequestQueues.Empty()
115 Вызывает RequestQueueLookup.Reset()
117 Записывает в bIsInitialized значение false
```

<a id="sym-664148"></a>

## UMassEQSSubsystem::GetRequestQueueIndex

Plugins/Runtime/MassGameplay/Source/MassEQS/Private/MassEQSSubsystem.cpp, строка 120 · function

```
int32 UMassEQSSubsystem::GetRequestQueueIndex(TSubclassOf<UEnvQueryNode> RequestClass)
```

AST · строки 120–132

```
122 Если (int32* IndexPtr = RequestQueueLookup.Find(RequestClass))
124   Возвращает *IndexPtr
127 Вызывает UE_MT_SCOPED_WRITE_ACCESS(RequestAccessDetector)
128 Вызывает RequestQueues.Emplace()
129 Объявляет — int32 NewIndex = RequestQueues.Num() - 1;
131 Возвращает RequestQueueLookup.Add(RequestClass, NewIndex)
```

<a id="sym-664149"></a>

## UMassEQSSubsystem::CancelRequest

Plugins/Runtime/MassGameplay/Source/MassEQS/Private/MassEQSSubsystem.cpp, строка 134 · function

```
void UMassEQSSubsystem::CancelRequest(FMassEQSRequestHandle RequestHandle)
```

AST · строки 134–151

```
137 Если (!bIsInitialized)
139   Завершает вызов без значения
142 Вызывает UE_MT_SCOPED_WRITE_ACCESS(ResultAccessDetector)
144 Объявляет — int32 NumRemoved = Results.Remove(RequestHandle);
147 Если (NumRemoved == 0u)
149   Вызывает CancelledRequests.Add(RequestHandle)
```

<a id="sym-664150"></a>

## FMassEnvQueryEntityInfo::FMassEnvQueryEntityInfo

Plugins/Runtime/MassGameplay/Source/MassEQS/Private/MassEQSTypes.cpp, строка 15 · function

```
FMassEnvQueryEntityInfo::FMassEnvQueryEntityInfo(int32 Index,int32 SerialNumber,const FTransform & Transform)
```

AST · строки 15–19

```
16 Инициализирует — : EntityHandle(Index, SerialNumber) , CachedTransform(Transform)
18 Пустое тело функции.
```

<a id="sym-664151"></a>

## FMassEQSRequestHandle::ToString

Plugins/Runtime/MassGameplay/Source/MassEQS/Private/MassEQSTypes.cpp, строка 26 · function

```
FString FMassEQSRequestHandle::ToString() const
```

AST · строки 26–29

```
28 Возвращает FString::Printf(TEXT("[%d,%u]"), Index, SerialNumber)
```

<a id="sym-664152"></a>

## IMassEQSRequestInterface::FMassEQSRequestHandler::SendOrRecieveRequest

Plugins/Runtime/MassGameplay/Source/MassEQS/Private/MassEQSTypes.cpp, строка 34 · function

```
void IMassEQSRequestInterface::FMassEQSRequestHandler::SendOrRecieveRequest(FEnvQueryInstance & QueryInstance,const IMassEQSRequestInterface & MassEQSRequestInterface)
```

Границы Ctags с фрагментами · строки 34–70

```
36 Ветка препроцессора — #if WITH_EDITOR
37   Если (QueryInstance.World->IsEditorWorld() && !QueryInstance.World->IsPlayInEditor())
39     Вызывает UE_LOGF(LogEQS, Warning, "Asynchronous request type [%ls] is only available when simulating the game.", *MassEQSRequestInterface.GetRequestClass()->GetName())
40     Завершает вызов без значения
43 Если (!MassEQSSubsystem)
45   Вызывает check(QueryInstance.World)
47   Записывает в MassEQSSubsystem значение QueryInstance.World->GetSubsystem<UMassEQSSubsystem>()
48   Записывает в CachedRequestQueueIndex значение MassEQSSubsystem->GetRequestQueueIndex(MassEQSRequestInterface.GetRequestClass())
49   Вызывает check(MassEQSSubsystem)
52 Если (RequestHandle > 0u)
54   Объявляет — float CurrentTime = QueryInstance.World->GetTimeSeconds();
55   Если (CurrentTime - RequestStartTime > MaxRequestTime)
57     Вызывает CancelRequest()
58     Вызывает Reset()
60   Иначе
60     Если (MassEQSRequestInterface.TryAcquireResults(QueryInstance))
62       Вызывает Reset()
65 Иначе
67   Записывает в RequestHandle значение MassEQSSubsystem->PushRequest(QueryInstance, CachedRequestQueueIndex, MassEQSRequestInterface.GetRequestData(QueryInstance))
68   Записывает в RequestStartTime значение QueryInstance.World->GetTimeSeconds()
```

<a id="sym-664153"></a>

## IMassEQSRequestInterface::FMassEQSRequestHandler::CancelRequest

Plugins/Runtime/MassGameplay/Source/MassEQS/Private/MassEQSTypes.cpp, строка 72 · function

```
void IMassEQSRequestInterface::FMassEQSRequestHandler::CancelRequest() const
```

Границы Ctags с фрагментами · строки 72–82

```
74 Если (!IsPendingResults())
77   Завершает вызов без значения
80 Вызывает check(MassEQSSubsystem)
81 Вызывает MassEQSSubsystem->CancelRequest(RequestHandle)
```

<a id="sym-664154"></a>

## IMassEQSRequestInterface::FMassEQSRequestHandler::Reset

Plugins/Runtime/MassGameplay/Source/MassEQS/Private/MassEQSTypes.cpp, строка 84 · function

```
void IMassEQSRequestInterface::FMassEQSRequestHandler::Reset()
```

Границы Ctags · строки 84–88

```
86 Записывает в RequestHandle значение FMassEQSRequestHandle::Invalid
87 Записывает в RequestStartTime значение -1.f
```

<a id="sym-664155"></a>

## IMassEQSRequestInterface::FMassEQSRequestHandler::~FMassEQSRequestHandler

Plugins/Runtime/MassGameplay/Source/MassEQS/Private/MassEQSTypes.cpp, строка 90 · function

```
IMassEQSRequestInterface::FMassEQSRequestHandler::~FMassEQSRequestHandler()
```

Передаёт управление CancelRequest без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 90–93

```
92 Вызывает CancelRequest()
```

<a id="sym-664156"></a>

## FMassEQSUtils::GetItemAsEntityInfo

Plugins/Runtime/MassGameplay/Source/MassEQS/Private/MassEQSUtils.cpp, строка 11 · function

```
FMassEnvQueryEntityInfo FMassEQSUtils::GetItemAsEntityInfo(const FEnvQueryInstance & QueryInstance,int32 Index)
```

AST · строки 11–17

```
13 Объявляет — UEnvQueryItemType_MassEntityHandle* DefTypeOb = QueryInstance.ItemType->GetDefaultObject<UEnvQueryItemType_MassEntityHandle>();
14 Вызывает check(DefTypeOb != nullptr)
16 Возвращает DefTypeOb->GetValue(QueryInstance.RawData.GetData() + QueryInstance.Items[Index].DataOffset)
```

<a id="sym-664157"></a>

## FMassEQSUtils::GetItemAsEntityInfo

Plugins/Runtime/MassGameplay/Source/MassEQS/Private/MassEQSUtils.cpp, строка 19 · function

```
FMassEnvQueryEntityInfo FMassEQSUtils::GetItemAsEntityInfo(const FEnvQueryResult & QueryResult,int32 Index)
```

AST · строки 19–25

```
21 Объявляет — UEnvQueryItemType_MassEntityHandle* DefTypeOb = QueryResult.ItemType->GetDefaultObject<UEnvQueryItemType_MassEntityHandle>();
22 Вызывает check(DefTypeOb != nullptr)
24 Возвращает DefTypeOb->GetValue(QueryResult.RawData.GetData() + QueryResult.Items[Index].DataOffset)
```

<a id="sym-664158"></a>

## FMassEQSUtils::GetAllAsEntityInfo

Plugins/Runtime/MassGameplay/Source/MassEQS/Private/MassEQSUtils.cpp, строка 27 · function

```
void FMassEQSUtils::GetAllAsEntityInfo(const FEnvQueryInstance & QueryInstance,TArray<FMassEnvQueryEntityInfo> & OutEntityInfo)
```

AST · строки 27–37

```
29 Объявляет — UEnvQueryItemType_MassEntityHandle* DefTypeOb = QueryInstance.ItemType->GetDefaultObject<UEnvQueryItemType_MassEntityHandle>();
30 Вызывает check(DefTypeOb != nullptr)
32 Вызывает OutEntityInfo.Reserve(OutEntityInfo.Num() + QueryInstance.Items.Num())
33 Перебор — for (const FEnvQueryItem& Item : QueryInstance.Items)
35   Вызывает OutEntityInfo.Add(DefTypeOb->GetValue(QueryInstance.RawData.GetData() + Item.DataOffset))
```

<a id="sym-664159"></a>

## FMassEQSUtils::GetAllAsEntityInfo

Plugins/Runtime/MassGameplay/Source/MassEQS/Private/MassEQSUtils.cpp, строка 39 · function

```
void FMassEQSUtils::GetAllAsEntityInfo(const FEnvQueryResult & QueryResult,TArray<FMassEnvQueryEntityInfo> & OutEntityInfo)
```

AST · строки 39–49

```
41 Объявляет — UEnvQueryItemType_MassEntityHandle* DefTypeOb = QueryResult.ItemType->GetDefaultObject<UEnvQueryItemType_MassEntityHandle>();
42 Вызывает check(DefTypeOb != nullptr)
44 Вызывает OutEntityInfo.Reserve(OutEntityInfo.Num() + QueryResult.Items.Num())
45 Перебор — for (const FEnvQueryItem& Item : QueryResult.Items)
47   Вызывает OutEntityInfo.Add(DefTypeOb->GetValue(QueryResult.RawData.GetData() + Item.DataOffset))
```

<a id="sym-664160"></a>

## FMassEQSUtils::GetEntityHandles

Plugins/Runtime/MassGameplay/Source/MassEQS/Private/MassEQSUtils.cpp, строка 51 · function

```
void FMassEQSUtils::GetEntityHandles(const TArray<FMassEnvQueryEntityInfo> & EntityInfo,TArray<FMassEntityHandle> & OutHandles)
```

AST · строки 51–58

```
53 Вызывает OutHandles.Reserve(OutHandles.Num() + EntityInfo.Num())
54 Перебор — for (const FMassEnvQueryEntityInfo& Info : EntityInfo)
56   Вызывает OutHandles.Add(Info.EntityHandle)
```

<a id="sym-664161"></a>

## FMassEQSUtils::GetAllAsEntityHandles

Plugins/Runtime/MassGameplay/Source/MassEQS/Private/MassEQSUtils.cpp, строка 60 · function

```
void FMassEQSUtils::GetAllAsEntityHandles(const FEnvQueryInstance & QueryInstance,TArray<FMassEntityHandle> & OutHandles)
```

AST · строки 60–70

```
62 Объявляет — UEnvQueryItemType_MassEntityHandle* DefTypeOb = QueryInstance.ItemType->GetDefaultObject<UEnvQueryItemType_MassEntityHandle>();
63 Вызывает check(DefTypeOb != nullptr)
65 Вызывает OutHandles.Reserve(OutHandles.Num() + QueryInstance.Items.Num())
66 Перебор — for (const FEnvQueryItem& Item : QueryInstance.Items)
68   Вызывает OutHandles.Add(DefTypeOb->GetValue(QueryInstance.RawData.GetData() + Item.DataOffset).EntityHandle)
```

<a id="sym-664162"></a>

## UMassEnvQueryGeneratorProcessor_MassEntityHandles::UMassEnvQueryGeneratorProcessor_MassEntityHandles

Plugins/Runtime/MassGameplay/Source/MassEQS/Private/Processors/MassEnvQueryGeneratorProcessor_MassEntityHandles.cpp, строка 14 · function

```
UMassEnvQueryGeneratorProcessor_MassEntityHandles::UMassEnvQueryGeneratorProcessor_MassEntityHandles()
```

AST · строки 14–18

```
15 Инициализирует — : EntityQuery(*this)
17 Записывает в CorrespondingRequestClass значение UMassEnvQueryGenerator_MassEntityHandles::StaticClass()
```

<a id="sym-664163"></a>

## UMassEnvQueryGeneratorProcessor_MassEntityHandles::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassEQS/Private/Processors/MassEnvQueryGeneratorProcessor_MassEntityHandles.cpp, строка 20 · function

```
void UMassEnvQueryGeneratorProcessor_MassEntityHandles::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 20–24

```
22 Вызывает EntityQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadOnly)
23 Вызывает ProcessorRequirements.AddSubsystemRequirement<UMassEQSSubsystem>(EMassFragmentAccess::ReadWrite)
```

<a id="sym-664164"></a>

## UMassEnvQueryGeneratorProcessor_MassEntityHandles::Execute

Plugins/Runtime/MassGameplay/Source/MassEQS/Private/Processors/MassEnvQueryGeneratorProcessor_MassEntityHandles.cpp, строка 26 · function

```
void UMassEnvQueryGeneratorProcessor_MassEntityHandles::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 26–83

```
28 Объявляет — const UWorld* World = GetWorld();
29 Вызывает check(World)
31 Объявляет — UMassEQSSubsystem* MassEQSSubsystem = Context.GetMutableSubsystem<UMassEQSSubsystem>();
32 Вызывает check(MassEQSSubsystem)
35 Объявляет — TUniquePtr<FMassEQSRequestData> GeneratorDataUniquePtr = MassEQSSubsystem->PopRequest(CachedRequestQueryIndex);
36 Объявляет — FMassEQSRequestData_MassEntityHandles* GeneratorData = FMassEQSUtils::TryAndEnsureCast<FMassEQSRequestData_MassEntityHandles>(GeneratorDataUniquePtr);
37 Если (!GeneratorData)
39   Завершает вызов без значения
42 Объявляет — const float SearchRadius = GeneratorData->SearchRadius;
43 Объявляет — const TArray<FVector>& ContextPositions = GeneratorData->ContextPositions;
45 Объявляет — TArray<FMassEnvQueryEntityInfo> Items = {};
46 Если (SearchRadius <= 0)
48   Вызывает EntityQuery.ForEachEntityChunk(Context, [&GeneratorData, &Items, &SearchRadius, &ContextPositions](FMassExecutionContext& ChunkContext) { const TConstArrayView<FTransformFragment> TransformFragmentList = ChunkContext.GetFragmentView<FTransformFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = ChunkContext.CreateEntityIterator(); EntityIt; ++EntityIt) { FMassEntityHandle EntityHandle = ChunkContext.GetEntity(EntityIt); Items.Emplace(EntityHandle.Index, EntityHandle.SerialNumber, TransformFragmentList[EntityIt].GetTransform()); } })
58 Иначе
60   Объявляет — FVector::FReal SearchRadiusSqr = FMath::Square(SearchRadius);
61   Вызывает EntityQuery.ForEachEntityChunk(Context, [&GeneratorData, &Items, &SearchRadiusSqr, &ContextPositions](FMassExecutionContext& ChunkContext) { const TConstArrayView<FTransformFragment> TransformFragmentList = ChunkContext.GetFragmentView<FTransformFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = ChunkContext.CreateEntityIterator(); EntityIt; ++EntityIt) { const FTransformFragment& TransformFragment = TransformFragmentList[EntityIt]; const FVector& EntityPosition = TransformFragment.GetTransform().GetTranslation(); for (const FVector& ContextPosition : ContextPositions) { const FVector::FReal ContextDistanceToEntitySqr = FVector::DistSquared(EntityPosition, ContextPosition); if (ContextDistanceToEntitySqr <= SearchRadiusSqr) { FMassEntityHandle EntityHandle = ChunkContext.GetEntity(EntityIt); Items.Emplace(EntityHandle.Index, EntityHandle.SerialNumber, TransformFragmentList[EntityIt].GetTransform()); break; } } } })
82 Вызывает MassEQSSubsystem->SubmitResults(GeneratorData->RequestHandle, MakeUnique<FMassEnvQueryResultData_MassEntityHandles>(MoveTemp(Items)))
```

<a id="sym-664165"></a>

## UMassEnvQueryGeneratorProcessor_MassEntityHandles::Execute::__anonfe7dc9ce0102

Plugins/Runtime/MassGameplay/Source/MassEQS/Private/Processors/MassEnvQueryGeneratorProcessor_MassEntityHandles.cpp, строка 49 · function

```
UMassEnvQueryGeneratorProcessor_MassEntityHandles::Execute::__anonfe7dc9ce0102(FMassExecutionContext& ChunkContext)
```

Лямбда AST · строки 49–56

```
48 Захват лямбды — [&GeneratorData, &Items, &SearchRadius, &ContextPositions]
50 Объявляет — const TConstArrayView<FTransformFragment> TransformFragmentList = ChunkContext.GetFragmentView<FTransformFragment>();
51 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = ChunkContext.CreateEntityIterator(); EntityIt; ++EntityIt)
53   Объявляет — FMassEntityHandle EntityHandle = ChunkContext.GetEntity(EntityIt);
54   Вызывает Items.Emplace(EntityHandle.Index, EntityHandle.SerialNumber, TransformFragmentList[EntityIt].GetTransform())
```

<a id="sym-664166"></a>

## UMassEnvQueryGeneratorProcessor_MassEntityHandles::Execute::__anonfe7dc9ce0202

Plugins/Runtime/MassGameplay/Source/MassEQS/Private/Processors/MassEnvQueryGeneratorProcessor_MassEntityHandles.cpp, строка 62 · function

```
UMassEnvQueryGeneratorProcessor_MassEntityHandles::Execute::__anonfe7dc9ce0202(FMassExecutionContext& ChunkContext)
```

Лямбда AST · строки 62–80

```
61 Захват лямбды — [&GeneratorData, &Items, &SearchRadiusSqr, &ContextPositions]
63 Объявляет — const TConstArrayView<FTransformFragment> TransformFragmentList = ChunkContext.GetFragmentView<FTransformFragment>();
64 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = ChunkContext.CreateEntityIterator(); EntityIt; ++EntityIt)
66   Объявляет — const FTransformFragment& TransformFragment = TransformFragmentList[EntityIt];
67   Объявляет — const FVector& EntityPosition = TransformFragment.GetTransform().GetTranslation();
68   Перебор — for (const FVector& ContextPosition : ContextPositions)
70     Объявляет — const FVector::FReal ContextDistanceToEntitySqr = FVector::DistSquared(EntityPosition, ContextPosition);
72     Если (ContextDistanceToEntitySqr <= SearchRadiusSqr)
74       Объявляет — FMassEntityHandle EntityHandle = ChunkContext.GetEntity(EntityIt);
75       Вызывает Items.Emplace(EntityHandle.Index, EntityHandle.SerialNumber, TransformFragmentList[EntityIt].GetTransform())
76       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-664167"></a>

## UMassEnvQueryProcessorBase::InitializeInternal

Plugins/Runtime/MassGameplay/Source/MassEQS/Private/Processors/MassEnvQueryProcessorBase.cpp, строка 9 · function

```
void UMassEnvQueryProcessorBase::InitializeInternal(UObject & Owner,const TSharedRef<FMassEntityManager> & EntityManager)
```

AST с фрагментами · строки 9–22

```
11 Вызывает Super::InitializeInternal(Owner, EntityManager)
13 Если (CorrespondingRequestClass)
15   Объявляет — UWorld* World = Owner.GetWorld();
16   Вызывает check(World)
17   Объявляет — UMassEQSSubsystem* MassEQSSubsystem = World->GetSubsystem<UMassEQSSubsystem>();
18   Вызывает check(MassEQSSubsystem)
20   Записывает в CachedRequestQueryIndex значение MassEQSSubsystem->GetRequestQueueIndex(CorrespondingRequestClass)
```

<a id="sym-664168"></a>

## Mass::EQS::Utils::TestChunkForAnyTags

Plugins/Runtime/MassGameplay/Source/MassEQS/Private/Processors/MassEnvQueryTestProcessor_MassEntityTags.cpp, строка 16 · prototype

```
bool Mass::EQS::Utils::TestChunkForAnyTags(const TArray<FInstancedStruct> & Tags,const FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0665.md#sym-664176)

<a id="sym-664169"></a>

## Mass::EQS::Utils::TestChunkForAllTags

Plugins/Runtime/MassGameplay/Source/MassEQS/Private/Processors/MassEnvQueryTestProcessor_MassEntityTags.cpp, строка 17 · prototype

```
bool Mass::EQS::Utils::TestChunkForAllTags(const TArray<FInstancedStruct> & Tags,const FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0665.md#sym-664177)

<a id="sym-664170"></a>

## Mass::EQS::Utils::TestChunkForNoTags

Plugins/Runtime/MassGameplay/Source/MassEQS/Private/Processors/MassEnvQueryTestProcessor_MassEntityTags.cpp, строка 18 · prototype

```
bool Mass::EQS::Utils::TestChunkForNoTags(const TArray<FInstancedStruct> & Tags,const FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0665.md#sym-664178)

<a id="sym-664171"></a>

## UMassEnvQueryTestProcessor_MassEntityTags::UMassEnvQueryTestProcessor_MassEntityTags

Plugins/Runtime/MassGameplay/Source/MassEQS/Private/Processors/MassEnvQueryTestProcessor_MassEntityTags.cpp, строка 23 · function

```
UMassEnvQueryTestProcessor_MassEntityTags::UMassEnvQueryTestProcessor_MassEntityTags()
```

AST · строки 23–27

```
24 Инициализирует — : EntityQuery(*this)
26 Записывает в CorrespondingRequestClass значение UMassEnvQueryTest_MassEntityTags::StaticClass()
```

<a id="sym-664172"></a>

## UMassEnvQueryTestProcessor_MassEntityTags::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassEQS/Private/Processors/MassEnvQueryTestProcessor_MassEntityTags.cpp, строка 29 · function

```
void UMassEnvQueryTestProcessor_MassEntityTags::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 29–32

```
31 Вызывает ProcessorRequirements.AddSubsystemRequirement<UMassEQSSubsystem>(EMassFragmentAccess::ReadWrite)
```

<a id="sym-664173"></a>

## UMassEnvQueryTestProcessor_MassEntityTags::Execute

Plugins/Runtime/MassGameplay/Source/MassEQS/Private/Processors/MassEnvQueryTestProcessor_MassEntityTags.cpp, строка 34 · function

```
void UMassEnvQueryTestProcessor_MassEntityTags::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & ExecutionContext)
```

AST · строки 34–103

```
36 Объявляет — const UWorld* World = GetWorld();
37 Вызывает check(World)
39 Объявляет — UMassEQSSubsystem* MassEQSSubsystem = ExecutionContext.GetMutableSubsystem<UMassEQSSubsystem>();
40 Вызывает check(MassEQSSubsystem)
43 Объявляет — TUniquePtr<FMassEQSRequestData> TestDataUniquePtr = MassEQSSubsystem->PopRequest(CachedRequestQueryIndex);
44 Объявляет — FMassEQSRequestData_MassEntityTags* TestData = FMassEQSUtils::TryAndEnsureCast<FMassEQSRequestData_MassEntityTags>(TestDataUniquePtr);
45 Если (!TestData)
47   Завершает вызов без значения
49 Если (TestDataUniquePtr->EntityHandles.IsEmpty())
51   Вызывает UE_LOGF(LogMassEQS, Error, "Request: [%ls] Acquired by UMassEnvQueryTestProcessor_MassEntityTags, but had no Entities to query.", *TestDataUniquePtr->RequestHandle.ToString())
52   Завершает вызов без значения
55 Объявляет — const EMassEntityTagsTestMode TagTestMode = TestData->TagTestMode;
56 Объявляет — const TArray<FInstancedStruct> Tags = TestData->Tags;
58 Объявляет — TFunction<bool(const TArray<FInstancedStruct>&, const FMassExecutionContext&)> ScoringFunction;
59 Объявляет — TMap<FMassEntityHandle, bool> ScoreMap = {};
61 Выбор ветви — switch (TagTestMode)
63   Ветка EMassEntityTagsTestMode::Any
65     Записывает в ScoringFunction значение Mass::EQS::Utils::TestChunkForAnyTags
66     Выходит из ближайшего цикла или switch — break;
68   Ветка EMassEntityTagsTestMode::All
70     Записывает в ScoringFunction значение Mass::EQS::Utils::TestChunkForAllTags
71     Выходит из ближайшего цикла или switch — break;
73   Ветка EMassEntityTagsTestMode::None
75     Записывает в ScoringFunction значение Mass::EQS::Utils::TestChunkForNoTags
76     Выходит из ближайшего цикла или switch — break;
78   Ветка default
80     Записывает в ScoringFunction значение [](const TArray<FInstancedStruct>& Tags, const FMassExecutionContext& Context) { return false; }
81     Выходит из ближайшего цикла или switch — break;
85 Вызывает ensureMsgf(ExecutionContext.GetEntityCollection().IsEmpty(), TEXT("We don't expect any collections to be set at this point. The data is going to be overridden."))
87 Объявляет — TArray<FMassArchetypeEntityCollection> EntityCollectionsToTest;
88 Вызывает UE::Mass::Utils::CreateEntityCollections(EntityManager, TestDataUniquePtr->EntityHandles, FMassArchetypeEntityCollection::NoDuplicates, EntityCollectionsToTest)
90 Вызывает EntityQuery.ForEachEntityChunkInCollections(EntityCollectionsToTest, ExecutionContext , [&ScoreMap, &ScoringFunction, &Tags](FMassExecutionContext& Context) { bool ChunkSuccess = ScoringFunction(Tags, Context); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { const FMassEntityHandle EntityHandle = Context.GetEntity(EntityIt); ScoreMap.Add(EntityHandle, ChunkSuccess); } })
102 Вызывает MassEQSSubsystem->SubmitResults(TestData->RequestHandle, MakeUnique<FMassEnvQueryResultData_MassEntityTags>(MoveTemp(ScoreMap)))
```

<a id="sym-664174"></a>

## UMassEnvQueryTestProcessor_MassEntityTags::Execute::__anone70b1e370102

Plugins/Runtime/MassGameplay/Source/MassEQS/Private/Processors/MassEnvQueryTestProcessor_MassEntityTags.cpp, строка 80 · function

```
UMassEnvQueryTestProcessor_MassEntityTags::Execute::__anone70b1e370102(const TArray<FInstancedStruct>& Tags, const FMassExecutionContext& Context)
```

Лямбда AST · строки 80–80

```
80 Захват лямбды — []
80 Возвращает false
```

<a id="sym-664175"></a>

## UMassEnvQueryTestProcessor_MassEntityTags::Execute::__anone70b1e370202

Plugins/Runtime/MassGameplay/Source/MassEQS/Private/Processors/MassEnvQueryTestProcessor_MassEntityTags.cpp, строка 92 · function

```
UMassEnvQueryTestProcessor_MassEntityTags::Execute::__anone70b1e370202(FMassExecutionContext& Context)
```

Лямбда AST · строки 92–100

```
91 Захват лямбды — [&ScoreMap, &ScoringFunction, &Tags]
93 Объявляет — bool ChunkSuccess = ScoringFunction(Tags, Context);
95 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
97   Объявляет — const FMassEntityHandle EntityHandle = Context.GetEntity(EntityIt);
98   Вызывает ScoreMap.Add(EntityHandle, ChunkSuccess)
```

<a id="sym-664176"></a>

## Mass::EQS::Utils::TestChunkForAnyTags

Plugins/Runtime/MassGameplay/Source/MassEQS/Private/Processors/MassEnvQueryTestProcessor_MassEntityTags.cpp, строка 106 · function

```
bool Mass::EQS::Utils::TestChunkForAnyTags(const TArray<FInstancedStruct> & Tags,const FMassExecutionContext & Context)
```

Границы Ctags · строки 106–124

```
108 Перебор — for (const FInstancedStruct& Tag : Tags)
110   Объявляет — const UScriptStruct* TagScriptStruct = Tag.GetScriptStruct();
111   Ветка препроцессора — #if !UE_BUILD_SHIPPING
112     Если (!ensureMsgf(UE::Mass::IsA<FMassTag>(TagScriptStruct), TEXT("Non Tag Element Detected in Environment Query Mass-Entity-Tags-Test. Likely left empty.")))
114       Переходит к следующей итерации — continue;
117   Если (Context.DoesArchetypeHaveTag(TagScriptStruct))
119     Возвращает true
123 Возвращает false
```

<a id="sym-664177"></a>

## Mass::EQS::Utils::TestChunkForAllTags

Plugins/Runtime/MassGameplay/Source/MassEQS/Private/Processors/MassEnvQueryTestProcessor_MassEntityTags.cpp, строка 126 · function

```
bool Mass::EQS::Utils::TestChunkForAllTags(const TArray<FInstancedStruct> & Tags,const FMassExecutionContext & Context)
```

Границы Ctags · строки 126–144

```
128 Перебор — for (const FInstancedStruct& Tag : Tags)
130   Объявляет — const UScriptStruct* TagScriptStruct = Tag.GetScriptStruct();
131   Ветка препроцессора — #if !UE_BUILD_SHIPPING
132     Если (!ensureMsgf(UE::Mass::IsA<FMassTag>(TagScriptStruct), TEXT("Non Tag Element Detected in Environment Query Mass-Entity-Tags-Test. Likely left empty.")))
134       Переходит к следующей итерации — continue;
137   Если (!Context.DoesArchetypeHaveTag(TagScriptStruct))
139     Возвращает false
143 Возвращает true
```

<a id="sym-664178"></a>

## Mass::EQS::Utils::TestChunkForNoTags

Plugins/Runtime/MassGameplay/Source/MassEQS/Private/Processors/MassEnvQueryTestProcessor_MassEntityTags.cpp, строка 146 · function

```
bool Mass::EQS::Utils::TestChunkForNoTags(const TArray<FInstancedStruct> & Tags,const FMassExecutionContext & Context)
```

Границы Ctags · строки 146–164

```
148 Перебор — for (const FInstancedStruct& Tag : Tags)
150   Объявляет — const UScriptStruct* TagScriptStruct = Tag.GetScriptStruct();
151   Ветка препроцессора — #if !UE_BUILD_SHIPPING
152     Если (!ensureMsgf(UE::Mass::IsA<FMassTag>(TagScriptStruct), TEXT("Non Tag Element Detected in Environment Query Mass-Entity-Tags-Test. Likely left empty.")))
154       Переходит к следующей итерации — continue;
157   Если (Context.DoesArchetypeHaveTag(Tag.GetScriptStruct()))
159     Возвращает false
163 Возвращает true
```

<a id="sym-664179"></a>

## UMassEnvQueryTest::UMassEnvQueryTest

Plugins/Runtime/MassGameplay/Source/MassEQS/Private/Tests/MassEnvQueryTest.cpp, строка 8 · function

```
UMassEnvQueryTest::UMassEnvQueryTest(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–11

```
9 Инициализирует — : Super(ObjectInitializer)
10 Пустое тело функции.
```

<a id="sym-664180"></a>

## UMassEnvQueryTest::RunTest

Plugins/Runtime/MassGameplay/Source/MassEQS/Private/Tests/MassEnvQueryTest.cpp, строка 13 · function

```
void UMassEnvQueryTest::RunTest(FEnvQueryInstance & QueryInstance) const
```

Передаёт управление MassEQSRequestHandler.SendOrRecieveRequest с аргументами QueryInstance, *this. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает MassEQSRequestHandler.SendOrRecieveRequest(QueryInstance, *this)
```

<a id="sym-664181"></a>

## UMassEnvQueryTest_MassEntityTags::UMassEnvQueryTest_MassEntityTags

Plugins/Runtime/MassGameplay/Source/MassEQS/Private/Tests/MassEnvQueryTest_MassEntityTags.cpp, строка 11 · function

```
UMassEnvQueryTest_MassEntityTags::UMassEnvQueryTest_MassEntityTags(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–22

```
12 Инициализирует — : Super(ObjectInitializer)
14 Записывает в Cost значение EEnvTestCost::Low
15 Записывает в TestPurpose значение EEnvTestPurpose::Type::Filter
16 Записывает в FilterType значение EEnvTestFilterType::Type::Match
18 Записывает в ValidItemType значение UEnvQueryItemType_MassEntityHandle::StaticClass()
20 Вызывает SetWorkOnFloatValues(false)
```

<a id="sym-664182"></a>

## UMassEnvQueryTest_MassEntityTags::GetRequestData

Plugins/Runtime/MassGameplay/Source/MassEQS/Private/Tests/MassEnvQueryTest_MassEntityTags.cpp, строка 24 · function

```
TUniquePtr<FMassEQSRequestData> UMassEnvQueryTest_MassEntityTags::GetRequestData(FEnvQueryInstance & QueryInstance) const
```

AST · строки 24–27

```
26 Возвращает MakeUnique<FMassEQSRequestData_MassEntityTags>(TagTestMode, Tags)
```

<a id="sym-664183"></a>

## UMassEnvQueryTest_MassEntityTags::TryAcquireResults

Plugins/Runtime/MassGameplay/Source/MassEQS/Private/Tests/MassEnvQueryTest_MassEntityTags.cpp, строка 29 · function

```
bool UMassEnvQueryTest_MassEntityTags::TryAcquireResults(FEnvQueryInstance & QueryInstance) const
```

AST с фрагментами · строки 29–50

```
31 Вызывает check(MassEQSRequestHandler.MassEQSSubsystem)
32 Объявляет — TUniquePtr<FMassEQSRequestData> RawRequestData = MassEQSRequestHandler.MassEQSSubsystem->TryAcquireResults(MassEQSRequestHandler.RequestHandle);
33 Объявляет — FMassEnvQueryResultData_MassEntityTags* RequestData = FMassEQSUtils::TryAndEnsureCast<FMassEnvQueryResultData_MassEntityTags>(RawRequestData);
34 Если (!RequestData)
36   Возвращает false
39 Объявляет — FEnvQueryInstance::ItemIterator It(this, QueryInstance);
40 Цикл — for (It.IgnoreTimeLimit(); It; ++It)
42   Объявляет — const FMassEnvQueryEntityInfo& EntityInfo = FMassEQSUtils::GetItemAsEntityInfo(QueryInstance, It.GetIndex());
44   Объявляет — const bool bSuccess = RequestData->ResultMap.Contains(EntityInfo.EntityHandle) && RequestData->ResultMap[EntityInfo.EntityHandle];
46   Вызывает It.SetScore(TestPurpose, FilterType, bSuccess, true)
49 Возвращает true
```

<a id="sym-664184"></a>

## UMassEnvQueryTest_MassEntityTags::GetDescriptionTitle

Plugins/Runtime/MassGameplay/Source/MassEQS/Private/Tests/MassEnvQueryTest_MassEntityTags.cpp, строка 52 · function

```
FText UMassEnvQueryTest_MassEntityTags::GetDescriptionTitle() const
```

AST · строки 52–57

```
54 Возвращает FText::FromString(FString::Printf(TEXT("Mass Entity Tags Test : Match %s Tags"), TagTestMode == EMassEntityTagsTestMode::Any ? TEXT("Any") : TagTestMode == EMassEntityTagsTestMode::All ? TEXT("All") : TEXT("None")))
```

<a id="sym-664185"></a>

## UMassEnvQueryTest_MassEntityTags::GetDescriptionDetails

Plugins/Runtime/MassGameplay/Source/MassEQS/Private/Tests/MassEnvQueryTest_MassEntityTags.cpp, строка 59 · function

```
FText UMassEnvQueryTest_MassEntityTags::GetDescriptionDetails() const
```

Возвращает результат DescribeFloatTestParams без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает DescribeFloatTestParams()
```

<a id="sym-664186"></a>

## UMassEnvQueryGenerator::GenerateItems

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/Generators/MassEnvQueryGenerator.h, строка 19 · prototype

```
void UMassEnvQueryGenerator::GenerateItems(FEnvQueryInstance & QueryInstance) const
```

[Разбор связанной реализации](symbols-0665.md#sym-664123)

Комментарий исходника

```
This will send this Generator Request to MassEQSSubsystem the first time it is called,
and Try to complete Generation with the Result from MassEQSSubsystem on subsequent calls.
```

<a id="sym-664187"></a>

## UMassEnvQueryGenerator::IsCurrentlyRunningAsync

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/Generators/MassEnvQueryGenerator.h, строка 21 · function

```
bool UMassEnvQueryGenerator::IsCurrentlyRunningAsync() const
```

Возвращает результат MassEQSRequestHandler.IsPendingResults без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает MassEQSRequestHandler.IsPendingResults()
```

<a id="sym-664188"></a>

## UMassEnvQueryGenerator::GetRequestData

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/Generators/MassEnvQueryGenerator.h, строка 25 · prototype

```
TUniquePtr<FMassEQSRequestData> UMassEnvQueryGenerator::GetRequestData(FEnvQueryInstance & QueryInstance) const
```

Комментарий исходника

```
To be implemented by child class:
Begin IMassEQSRequestInterface
```

<a id="sym-664189"></a>

## UMassEnvQueryGenerator::GetRequestClass

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/Generators/MassEnvQueryGenerator.h, строка 26 · prototype

```
UClass * UMassEnvQueryGenerator::GetRequestClass() const
```

Реализация для этой записи пока не установлена.

<a id="sym-664190"></a>

## UMassEnvQueryGenerator::TryAcquireResults

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/Generators/MassEnvQueryGenerator.h, строка 27 · prototype

```
bool UMassEnvQueryGenerator::TryAcquireResults(FEnvQueryInstance & QueryInstance) const
```

Реализация для этой записи пока не установлена.

<a id="sym-664191"></a>

## UMassEnvQueryGenerator_MassEntityHandles::GetRequestData

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/Generators/MassEnvQueryGenerator_MassEntityHandles.h, строка 24 · prototype

```
TUniquePtr<FMassEQSRequestData> UMassEnvQueryGenerator_MassEntityHandles::GetRequestData(FEnvQueryInstance & QueryInstance) const
```

[Разбор связанной реализации](symbols-0665.md#sym-664126)

Комментарий исходника

```
Begin IMassEQSRequestInterface
```

<a id="sym-664192"></a>

## UMassEnvQueryGenerator_MassEntityHandles::GetRequestClass

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/Generators/MassEnvQueryGenerator_MassEntityHandles.h, строка 25 · function

```
UClass * UMassEnvQueryGenerator_MassEntityHandles::GetRequestClass() const
```

Возвращает результат StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает StaticClass()
```

<a id="sym-664193"></a>

## UMassEnvQueryGenerator_MassEntityHandles::TryAcquireResults

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/Generators/MassEnvQueryGenerator_MassEntityHandles.h, строка 27 · prototype

```
bool UMassEnvQueryGenerator_MassEntityHandles::TryAcquireResults(FEnvQueryInstance & QueryInstance) const
```

[Разбор связанной реализации](symbols-0665.md#sym-664125)

<a id="sym-664194"></a>

## FMassEQSRequestData_MassEntityHandles::FMassEQSRequestData_MassEntityHandles

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/Generators/MassEnvQueryGenerator_MassEntityHandles.h, строка 43 · function

```
FMassEQSRequestData_MassEntityHandles::FMassEQSRequestData_MassEntityHandles(const TArray<FVector> & InContextPositions,const float InSearchRadius)
```

AST · строки 43–47

```
44 Инициализирует — : ContextPositions(InContextPositions) , SearchRadius(InSearchRadius)
46 Пустое тело функции.
```

<a id="sym-664195"></a>

## FMassEnvQueryResultData_MassEntityHandles::FMassEnvQueryResultData_MassEntityHandles

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/Generators/MassEnvQueryGenerator_MassEntityHandles.h, строка 55 · function

```
FMassEnvQueryResultData_MassEntityHandles::FMassEnvQueryResultData_MassEntityHandles(TArray<FMassEnvQueryEntityInfo> && InGeneratedEntityInfo)
```

AST · строки 55–58

```
56 Инициализирует — : GeneratedEntityInfo(MoveTemp(InGeneratedEntityInfo))
57 Пустое тело функции.
```

<a id="sym-664196"></a>

## UEnvQueryItemType_MassEntityHandle::UEnvQueryItemType_MassEntityHandle

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/Items/EnvQueryItemType_MassEntityHandle.h, строка 21 · prototype

```
UEnvQueryItemType_MassEntityHandle::UEnvQueryItemType_MassEntityHandle()
```

[Разбор связанной реализации](symbols-0665.md#sym-664127)

<a id="sym-664197"></a>

## UEnvQueryItemType_MassEntityHandle::GetValue

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/Items/EnvQueryItemType_MassEntityHandle.h, строка 23 · prototype

```
const FMassEnvQueryEntityInfo & UEnvQueryItemType_MassEntityHandle::GetValue(const uint8 * RawData)
```

[Разбор связанной реализации](symbols-0665.md#sym-664128)

<a id="sym-664198"></a>

## UEnvQueryItemType_MassEntityHandle::SetValue

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/Items/EnvQueryItemType_MassEntityHandle.h, строка 24 · prototype

```
void UEnvQueryItemType_MassEntityHandle::SetValue(uint8 * RawData,const FMassEnvQueryEntityInfo & Value)
```

[Разбор связанной реализации](symbols-0665.md#sym-664129)

<a id="sym-664199"></a>

## UEnvQueryItemType_MassEntityHandle::GetItemLocation

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/Items/EnvQueryItemType_MassEntityHandle.h, строка 26 · prototype

```
FVector UEnvQueryItemType_MassEntityHandle::GetItemLocation(const uint8 * RawData) const
```

[Разбор связанной реализации](symbols-0665.md#sym-664130)

<a id="sym-664200"></a>

## UEnvQueryItemType_MassEntityHandle::GetItemRotation

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/Items/EnvQueryItemType_MassEntityHandle.h, строка 27 · prototype

```
FRotator UEnvQueryItemType_MassEntityHandle::GetItemRotation(const uint8 * RawData) const
```

[Разбор связанной реализации](symbols-0665.md#sym-664131)

<a id="sym-664201"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/MassEQS.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMassEQS,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-664202"></a>

## FMassEnvQueryEntityInfoBlueprintWrapper::FMassEnvQueryEntityInfoBlueprintWrapper

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/MassEQSBlueprintLibrary.h, строка 21 · prototype

```
FMassEnvQueryEntityInfoBlueprintWrapper::FMassEnvQueryEntityInfoBlueprintWrapper()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-664203"></a>

## FMassEnvQueryEntityInfoBlueprintWrapper::FMassEnvQueryEntityInfoBlueprintWrapper

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/MassEQSBlueprintLibrary.h, строка 22 · function

```
FMassEnvQueryEntityInfoBlueprintWrapper::FMassEnvQueryEntityInfoBlueprintWrapper(FMassEnvQueryEntityInfo InEntityInfo)
```

AST · строки 22–25

```
23 Инициализирует — : EntityInfo(InEntityInfo)
24 Пустое тело функции.
```

<a id="sym-664204"></a>

## FMassEnvQueryEntityInfoBlueprintWrapper::GetCachedEntityPosition

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/MassEQSBlueprintLibrary.h, строка 27 · function

```
FVector FMassEnvQueryEntityInfoBlueprintWrapper::GetCachedEntityPosition() const
```

Возвращает результат EntityInfo.CachedTransform.GetLocation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает EntityInfo.CachedTransform.GetLocation()
```

<a id="sym-664205"></a>

## FMassEnvQueryEntityInfoBlueprintWrapper::GetEntityHandle

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/MassEQSBlueprintLibrary.h, строка 28 · function

```
FMassEntityHandle FMassEnvQueryEntityInfoBlueprintWrapper::GetEntityHandle() const
```

AST · строки 28–28

```
28 Возвращает EntityInfo.EntityHandle
```

<a id="sym-664206"></a>

## FMassEnvQueryEntityInfoBlueprintWrapper::SetEntityHandle

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/MassEQSBlueprintLibrary.h, строка 29 · function

```
void FMassEnvQueryEntityInfoBlueprintWrapper::SetEntityHandle(FMassEntityHandle Handle)
```

Выполняет присваивание EntityInfo.EntityHandle из Handle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 29–29

```
29 Записывает в EntityInfo.EntityHandle значение Handle
```

<a id="sym-664207"></a>

## FMassEnvQueryEntityInfoBlueprintWrapper::GetEntityInfo

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/MassEQSBlueprintLibrary.h, строка 31 · function

```
const FMassEnvQueryEntityInfo & FMassEnvQueryEntityInfoBlueprintWrapper::GetEntityInfo() const
```

Границы Ctags · строки 31–31

```
31 Возвращает EntityInfo
```

<a id="sym-664208"></a>

## FMassEnvQueryEntityInfoBlueprintWrapper::operator ==

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/MassEQSBlueprintLibrary.h, строка 32 · function

```
bool FMassEnvQueryEntityInfoBlueprintWrapper::operator ==(const FMassEnvQueryEntityInfoBlueprintWrapper & Other) const
```

AST · строки 32–32

```
32 Возвращает GetEntityInfo() == Other.GetEntityInfo()
```

<a id="sym-664209"></a>

## UMassEQSBlueprintLibrary::SendSignalToEntity

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/MassEQSBlueprintLibrary.h, строка 53 · prototype

```
void UMassEQSBlueprintLibrary::SendSignalToEntity(const AActor * Owner,const FMassEnvQueryEntityInfoBlueprintWrapper & EntityInfo,const FName Signal)
```

[Разбор связанной реализации](symbols-0665.md#sym-664135)

Комментарий исходника

```
Sends the input Signal to the Entity defined by EntityInfo.EntityHandle using the UMassSignalSubsystem.
```

<a id="sym-664210"></a>

## UMassEQSBlueprintLibrary::EntityToString

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/MassEQSBlueprintLibrary.h, строка 60 · function

```
FString UMassEQSBlueprintLibrary::EntityToString(const FMassEnvQueryEntityInfoBlueprintWrapper & EntityInfo)
```

AST · строки 60–60

```
60 Возвращает EntityInfo.GetEntityHandle().DebugGetDescription()
```

<a id="sym-664211"></a>

## UMassEQSBlueprintLibrary::GetCachedEntityPosition

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/MassEQSBlueprintLibrary.h, строка 63 · function

```
FVector UMassEQSBlueprintLibrary::GetCachedEntityPosition(const FMassEnvQueryEntityInfoBlueprintWrapper & EntityInfo)
```

Возвращает результат EntityInfo.GetCachedEntityPosition без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–63

```
63 Возвращает EntityInfo.GetCachedEntityPosition()
```

<a id="sym-664212"></a>

## UMassEQSBlueprintLibrary::GetCurrentEntityPosition

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/MassEQSBlueprintLibrary.h, строка 66 · prototype

```
FVector UMassEQSBlueprintLibrary::GetCurrentEntityPosition(const AActor * Owner,const FMassEnvQueryEntityInfoBlueprintWrapper & EntityInfo)
```

[Разбор связанной реализации](symbols-0665.md#sym-664136)

<a id="sym-664213"></a>

## UMassEQSBlueprintLibrary::EntityComparison

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/MassEQSBlueprintLibrary.h, строка 70 · function

```
bool UMassEQSBlueprintLibrary::EntityComparison(const FMassEnvQueryEntityInfoBlueprintWrapper & A,const FMassEnvQueryEntityInfoBlueprintWrapper & B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 70–70

```
70 Возвращает A == B
```

<a id="sym-664214"></a>

## UMassEQSBlueprintLibrary::ContainsEntity

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/MassEQSBlueprintLibrary.h, строка 74 · prototype

```
bool UMassEQSBlueprintLibrary::ContainsEntity(const TArray<FMassEnvQueryEntityInfoBlueprintWrapper> & EntityList,const FMassEnvQueryEntityInfoBlueprintWrapper & EntityInfo)
```

[Разбор связанной реализации](symbols-0665.md#sym-664137)

Комментарий исходника

```
Custom array-contains function, as the Blueprint version did not seem to work.
```

<a id="sym-664215"></a>

## UMassEQSBlueprintLibrary::GetEnviromentQueryResultAsEntityInfo

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/MassEQSBlueprintLibrary.h, строка 78 · prototype

```
TArray<FMassEnvQueryEntityInfoBlueprintWrapper> UMassEQSBlueprintLibrary::GetEnviromentQueryResultAsEntityInfo(const UEnvQueryInstanceBlueprintWrapper * QueryInstance)
```

[Разбор связанной реализации](symbols-0665.md#sym-664138)

Комментарий исходника

```
Outputs an array filled with resulting EntityInfos. Note that it makes sense only if ItemType is a EnvQueryItemType_MassEntityHandle-derived type.
```

<a id="sym-664216"></a>

## UMassEQSBlueprintLibrary::GetItemAsEntityInfoBPWrapper

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/MassEQSBlueprintLibrary.h, строка 82 · prototype

```
FMassEnvQueryEntityInfoBlueprintWrapper UMassEQSBlueprintLibrary::GetItemAsEntityInfoBPWrapper(const FEnvQueryResult * QueryResult,int32 Index)
```

[Разбор связанной реализации](symbols-0665.md#sym-664139)

Комментарий исходника

```
Get result and immediately convert to EntityInfoBlueprintWrapper to skip an extra copy step
```

<a id="sym-664217"></a>

## UMassEQSBlueprintLibrary::GetAllAsEntityInfoBPWrappers

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/MassEQSBlueprintLibrary.h, строка 85 · prototype

```
void UMassEQSBlueprintLibrary::GetAllAsEntityInfoBPWrappers(const FEnvQueryResult * QueryResult,TArray<FMassEnvQueryEntityInfoBlueprintWrapper> & OutEntityInfo)
```

[Разбор связанной реализации](symbols-0665.md#sym-664140)

Комментарий исходника

```
Get result array and convert each EntityInfo to EntityInfoBlueprintWrapper along the way to skip extra copy steps
```

<a id="sym-664218"></a>

## UMassEQSSubsystem::PushRequest

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/MassEQSSubsystem.h, строка 25 · prototype

```
FMassEQSRequestHandle UMassEQSSubsystem::PushRequest(const FEnvQueryInstance & QueryInstance,const int32 RequestQueueIndex,TUniquePtr<FMassEQSRequestData> && Request)
```

[Разбор связанной реализации](symbols-0665.md#sym-664141)

Комментарий исходника

```
Push new Request into RequestQueue
```

<a id="sym-664219"></a>

## UMassEQSSubsystem::PopRequest

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/MassEQSSubsystem.h, строка 28 · prototype

```
TUniquePtr<FMassEQSRequestData> UMassEQSSubsystem::PopRequest(const int32 RequestQueueIndex)
```

[Разбор связанной реализации](symbols-0665.md#sym-664142)

Комментарий исходника

```
Dequeue next Request off the RequestQueue, removing it from the queue, and transferring ownership of UniquePtr
```

<a id="sym-664220"></a>

## UMassEQSSubsystem::SubmitResults

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/MassEQSSubsystem.h, строка 31 · prototype

```
void UMassEQSSubsystem::SubmitResults(FMassEQSRequestHandle RequestHandle,TUniquePtr<FMassEQSRequestData> && Result)
```

[Разбор связанной реализации](symbols-0665.md#sym-664143)

Комментарий исходника

```
Send results from a finished/processed request to be stored in this subsystem
```

<a id="sym-664221"></a>

## UMassEQSSubsystem::TryAcquireResults

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/MassEQSSubsystem.h, строка 33 · prototype

```
TUniquePtr<FMassEQSRequestData> UMassEQSSubsystem::TryAcquireResults(FMassEQSRequestHandle RequestHandle)
```

[Разбор связанной реализации](symbols-0665.md#sym-664144)

Комментарий исходника

```
Try to Acquire the results from a request from the QueryInstance, if it is available.
```

<a id="sym-664222"></a>

## UMassEQSSubsystem::GetRequestQueueIndex

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/MassEQSSubsystem.h, строка 36 · prototype

```
int32 UMassEQSSubsystem::GetRequestQueueIndex(TSubclassOf<UEnvQueryNode> RequestClass)
```

[Разбор связанной реализации](symbols-0665.md#sym-664148)

Комментарий исходника

```
Returns the index into RequestQueues for the input class
```

<a id="sym-664223"></a>

## UMassEQSSubsystem::CancelRequest

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/MassEQSSubsystem.h, строка 43 · prototype

```
void UMassEQSSubsystem::CancelRequest(FMassEQSRequestHandle RequestHandle)
```

[Разбор связанной реализации](symbols-0665.md#sym-664149)

Комментарий исходника

```
If Request in RequestQueue -> Remove from Queue
If Result in Results -> Remove from Results
Otherwise, Request is currently being processed -> Log this ID as Cancelled, and ignore result when submitted.
```

<a id="sym-664224"></a>

## UMassEQSSubsystem::FinalizeRequest

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/MassEQSSubsystem.h, строка 46 · prototype

```
void UMassEQSSubsystem::FinalizeRequest(FMassEQSRequestHandle RequestHandle)
```

[Разбор связанной реализации](symbols-0665.md#sym-664145)

Комментарий исходника

```
Finalization step for Handle Management
```

<a id="sym-664225"></a>

## UMassEQSSubsystem::Initialize

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/MassEQSSubsystem.h, строка 48 · prototype

```
void UMassEQSSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0665.md#sym-664146)

<a id="sym-664226"></a>

## UMassEQSSubsystem::Deinitialize

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/MassEQSSubsystem.h, строка 49 · prototype

```
void UMassEQSSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0665.md#sym-664147)

<a id="sym-664227"></a>

## UMassEQSSubsystem::UE_MT_DECLARE_RW_ACCESS_DETECTOR

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/MassEQSSubsystem.h, строка 69 · prototype

```
UMassEQSSubsystem::UE_MT_DECLARE_RW_ACCESS_DETECTOR(RequestAccessDetector)
```

[Одноимённые определения макроса](macros.md#macro-1949)

Комментарий исходника

```
The detector only guards the extension of RequestQueues array. Modifying specific elements is not guarded since 
those are a thread safe queues.
```

<a id="sym-664228"></a>

## UMassEQSSubsystem::UE_MT_DECLARE_RW_ACCESS_DETECTOR

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/MassEQSSubsystem.h, строка 73 · prototype

```
UMassEQSSubsystem::UE_MT_DECLARE_RW_ACCESS_DETECTOR(ResultAccessDetector)
```

[Одноимённые определения макроса](macros.md#macro-1949)

<a id="sym-664229"></a>

## FMassEnvQueryEntityInfo::FMassEnvQueryEntityInfo

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/MassEQSTypes.h, строка 25 · prototype

```
FMassEnvQueryEntityInfo::FMassEnvQueryEntityInfo()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-664230"></a>

## FMassEnvQueryEntityInfo::FMassEnvQueryEntityInfo

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/MassEQSTypes.h, строка 26 · prototype

```
FMassEnvQueryEntityInfo::FMassEnvQueryEntityInfo(int32 Index,int32 SerialNumber,const FTransform & Transform)
```

[Разбор связанной реализации](symbols-0665.md#sym-664150)

<a id="sym-664231"></a>

## FMassEnvQueryEntityInfo::operator ==

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/MassEQSTypes.h, строка 32 · function

```
bool FMassEnvQueryEntityInfo::operator ==(const FMassEnvQueryEntityInfo & Other) const
```

Результат определяет оператор == для левого операнда EntityHandle и правого операнда Other.EntityHandle.

AST · строки 32–32

```
32 Возвращает EntityHandle == Other.EntityHandle
```

<a id="sym-664232"></a>

## FMassEQSRequestHandle::FMassEQSRequestHandle

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/MassEQSTypes.h, строка 42 · prototype

```
FMassEQSRequestHandle::FMassEQSRequestHandle()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-664233"></a>

## FMassEQSRequestHandle::FMassEQSRequestHandle

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/MassEQSTypes.h, строка 43 · function

```
FMassEQSRequestHandle::FMassEQSRequestHandle(int32 InIndex,uint32 InSerialNumber)
```

AST · строки 43–45

```
43 Инициализирует — : FIndexedHandleBase(InIndex, InSerialNumber)
44 Пустое тело функции.
```

<a id="sym-664234"></a>

## FMassEQSRequestHandle::ToString

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/MassEQSTypes.h, строка 47 · prototype

```
FString FMassEQSRequestHandle::ToString() const
```

[Разбор связанной реализации](symbols-0665.md#sym-664151)

<a id="sym-664235"></a>

## FMassEQSRequestData::FMassEQSRequestData

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/MassEQSTypes.h, строка 55 · prototype

```
FMassEQSRequestData::FMassEQSRequestData()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-664236"></a>

## FMassEQSRequestData::FMassEQSRequestData

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/MassEQSTypes.h, строка 56 · function

```
FMassEQSRequestData::FMassEQSRequestData(FMassEQSRequestHandle Handle)
```

AST · строки 56–59

```
57 Инициализирует — : RequestHandle(Handle)
58 Пустое тело функции.
```

<a id="sym-664237"></a>

## IMassEQSRequestInterface::FMassEQSRequestHandler::SendOrRecieveRequest

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/MassEQSTypes.h, строка 96 · prototype

```
void IMassEQSRequestInterface::FMassEQSRequestHandler::SendOrRecieveRequest(FEnvQueryInstance & QueryInstance,const IMassEQSRequestInterface & MassEQSRequestInterface)
```

[Разбор связанной реализации](symbols-0665.md#sym-664152)

Комментарий исходника

```
Called when an EnvQueryInstance is trying to run a Generator or Test who implements this.
If this Request has not yet been sent (IE. RequestID == 0u) then we will send this request
Otherwise, if this Request was already sent (IE. RequestID > 0u) then we will call TryAcquireResults on the input MassEnvRequestInterface.
@param QueryInstance - The EnvQueryInstance sending/receiving this request
@param MassEQSRequestInterface - The Interface used to call this,
@return A unique ID that the QueryInstance can hold on to in order to later retrieve this request result.
```

<a id="sym-664238"></a>

## IMassEQSRequestInterface::FMassEQSRequestHandler::CancelRequest

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/MassEQSTypes.h, строка 99 · prototype

```
void IMassEQSRequestInterface::FMassEQSRequestHandler::CancelRequest() const
```

[Разбор связанной реализации](symbols-0665.md#sym-664153)

Комментарий исходника

```
Cancel request if currently ongoing.
```

<a id="sym-664239"></a>

## IMassEQSRequestInterface::FMassEQSRequestHandler::Reset

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/MassEQSTypes.h, строка 102 · prototype

```
void IMassEQSRequestInterface::FMassEQSRequestHandler::Reset()
```

[Разбор связанной реализации](symbols-0665.md#sym-664154)

Комментарий исходника

```
Reset RequestID to 0 and RequestStartTime to -1.f
```

<a id="sym-664240"></a>

## IMassEQSRequestInterface::FMassEQSRequestHandler::IsPendingResults

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/MassEQSTypes.h, строка 104 · function

```
bool IMassEQSRequestInterface::FMassEQSRequestHandler::IsPendingResults() const
```

Возвращает результат RequestHandle.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–104

```
104 Возвращает RequestHandle.IsValid()
```

<a id="sym-664241"></a>

## IMassEQSRequestInterface::FMassEQSRequestHandler::FMassEQSRequestHandler

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/MassEQSTypes.h, строка 117 · prototype

```
IMassEQSRequestInterface::FMassEQSRequestHandler::FMassEQSRequestHandler()
```

Явное объявление · строки 117–117

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-664242"></a>

## IMassEQSRequestInterface::FMassEQSRequestHandler::~FMassEQSRequestHandler

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/MassEQSTypes.h, строка 118 · prototype

```
IMassEQSRequestInterface::FMassEQSRequestHandler::~FMassEQSRequestHandler()
```

[Разбор связанной реализации](symbols-0665.md#sym-664155)

<a id="sym-664243"></a>

## IMassEQSRequestInterface::GetRequestData

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/MassEQSTypes.h, строка 130 · prototype

```
TUniquePtr<FMassEQSRequestData> IMassEQSRequestInterface::GetRequestData(FEnvQueryInstance & QueryInstance) const
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-664244"></a>

## IMassEQSRequestInterface::GetRequestClass

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/MassEQSTypes.h, строка 137 · prototype

```
UClass * IMassEQSRequestInterface::GetRequestClass() const
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-664245"></a>

## IMassEQSRequestInterface::TryAcquireResults

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/MassEQSTypes.h, строка 143 · prototype

```
bool IMassEQSRequestInterface::TryAcquireResults(FEnvQueryInstance & QueryInstance) const
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-664246"></a>

## FMassEQSUtils::GetItemAsEntityInfo

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/MassEQSUtils.h, строка 22 · prototype

```
UE_API FMassEnvQueryEntityInfo FMassEQSUtils::GetItemAsEntityInfo(const FEnvQueryInstance & QueryInstance,int32 Index)
```

[Разбор связанной реализации](symbols-0665.md#sym-664156)

Комментарий исходника

```
Returns the Item stored in QueryInstance/QueryResult Items[Index] as EntityInfo
```

<a id="sym-664247"></a>

## FMassEQSUtils::GetItemAsEntityInfo

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/MassEQSUtils.h, строка 23 · prototype

```
UE_API FMassEnvQueryEntityInfo FMassEQSUtils::GetItemAsEntityInfo(const FEnvQueryResult & QueryResult,int32 Index)
```

[Разбор связанной реализации](symbols-0665.md#sym-664157)

<a id="sym-664248"></a>

## FMassEQSUtils::GetAllAsEntityInfo

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/MassEQSUtils.h, строка 26 · prototype

```
UE_API void FMassEQSUtils::GetAllAsEntityInfo(const FEnvQueryInstance & QueryInstance,TArray<FMassEnvQueryEntityInfo> & OutEntityInfo)
```

[Разбор связанной реализации](symbols-0665.md#sym-664158)

Комментарий исходника

```
Returns all Items stored in QueryInstance/QueryResult as EntityInfo
```

<a id="sym-664249"></a>

## FMassEQSUtils::GetAllAsEntityInfo

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/MassEQSUtils.h, строка 27 · prototype

```
UE_API void FMassEQSUtils::GetAllAsEntityInfo(const FEnvQueryResult & QueryResult,TArray<FMassEnvQueryEntityInfo> & OutEntityInfo)
```

[Разбор связанной реализации](symbols-0665.md#sym-664159)

<a id="sym-664250"></a>

## FMassEQSUtils::GetEntityHandles

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/MassEQSUtils.h, строка 30 · prototype

```
UE_API void FMassEQSUtils::GetEntityHandles(const TArray<FMassEnvQueryEntityInfo> & EntityInfo,TArray<FMassEntityHandle> & OutHandles)
```

[Разбор связанной реализации](symbols-0665.md#sym-664160)

Комментарий исходника

```
Extracts all EntityHandles out of an array of EntityInfo
```

<a id="sym-664251"></a>

## FMassEQSUtils::GetAllAsEntityHandles

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/MassEQSUtils.h, строка 31 · prototype

```
UE_API void FMassEQSUtils::GetAllAsEntityHandles(const FEnvQueryInstance & QueryInstance,TArray<FMassEntityHandle> & OutHandles)
```

[Разбор связанной реализации](symbols-0665.md#sym-664161)

<a id="sym-664252"></a>

## FMassEQSUtils::TryAndEnsureCast

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/MassEQSUtils.h, строка 38 · function

```
RequestDataType * FMassEQSUtils::TryAndEnsureCast(TUniquePtr<FMassEQSRequestData> & InPtr)
```

AST · строки 38–49

```
40 Если (!InPtr)
42   Возвращает nullptr
45 Объявляет — RequestDataType* OutPtr = static_cast<RequestDataType*>(InPtr.Get());
46 Вызывает ensureMsgf(OutPtr, TEXT("RequestData was pushed to MassEQSSubsystem, but corresponding child RequestData was not found."))
48 Возвращает OutPtr
```

<a id="sym-664253"></a>

## UMassEnvQueryGeneratorProcessor_MassEntityHandles::UMassEnvQueryGeneratorProcessor_MassEntityHandles

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/Processors/MassEnvQueryGeneratorProcessor_MassEntityHandles.h, строка 15 · prototype

```
UMassEnvQueryGeneratorProcessor_MassEntityHandles::UMassEnvQueryGeneratorProcessor_MassEntityHandles()
```

[Разбор связанной реализации](symbols-0665.md#sym-664162)

<a id="sym-664254"></a>

## UMassEnvQueryGeneratorProcessor_MassEntityHandles::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/Processors/MassEnvQueryGeneratorProcessor_MassEntityHandles.h, строка 18 · prototype

```
void UMassEnvQueryGeneratorProcessor_MassEntityHandles::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0665.md#sym-664163)

<a id="sym-664255"></a>

## UMassEnvQueryGeneratorProcessor_MassEntityHandles::Execute

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/Processors/MassEnvQueryGeneratorProcessor_MassEntityHandles.h, строка 19 · prototype

```
void UMassEnvQueryGeneratorProcessor_MassEntityHandles::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0665.md#sym-664164)

<a id="sym-664256"></a>

## UMassEnvQueryProcessorBase::InitializeInternal

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/Processors/MassEnvQueryProcessorBase.h, строка 19 · prototype

```
UE_API void UMassEnvQueryProcessorBase::InitializeInternal(UObject & Owner,const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0665.md#sym-664167)

<a id="sym-664257"></a>

## UMassEnvQueryTestProcessor_MassEntityTags::UMassEnvQueryTestProcessor_MassEntityTags

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/Processors/MassEnvQueryTestProcessor_MassEntityTags.h, строка 15 · prototype

```
UMassEnvQueryTestProcessor_MassEntityTags::UMassEnvQueryTestProcessor_MassEntityTags()
```

[Разбор связанной реализации](symbols-0665.md#sym-664171)

<a id="sym-664258"></a>

## UMassEnvQueryTestProcessor_MassEntityTags::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/Processors/MassEnvQueryTestProcessor_MassEntityTags.h, строка 18 · prototype

```
void UMassEnvQueryTestProcessor_MassEntityTags::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0665.md#sym-664172)

<a id="sym-664259"></a>

## UMassEnvQueryTestProcessor_MassEntityTags::Execute

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/Processors/MassEnvQueryTestProcessor_MassEntityTags.h, строка 19 · prototype

```
void UMassEnvQueryTestProcessor_MassEntityTags::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0665.md#sym-664173)

<a id="sym-664260"></a>

## UMassEnvQueryTestProcessor_MassEntityTags::ShouldAllowQueryBasedPruning

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/Processors/MassEnvQueryTestProcessor_MassEntityTags.h, строка 20 · function

```
bool UMassEnvQueryTestProcessor_MassEntityTags::ShouldAllowQueryBasedPruning(const bool bRuntimeMode=true) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 20–20

```
20 Возвращает false
```

<a id="sym-664261"></a>

## UMassEnvQueryTest::RunTest

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/Tests/MassEnvQueryTest.h, строка 19 · prototype

```
void UMassEnvQueryTest::RunTest(FEnvQueryInstance & QueryInstance) const
```

[Разбор связанной реализации](symbols-0665.md#sym-664180)

Комментарий исходника

```
This will send this Test Request to MassEQSSubsystem the first time it is called,
and Try to complete Testing with the Result from MassEQSSubsystem on subsequent calls.
```

<a id="sym-664262"></a>

## UMassEnvQueryTest::IsCurrentlyRunningAsync

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/Tests/MassEnvQueryTest.h, строка 20 · function

```
bool UMassEnvQueryTest::IsCurrentlyRunningAsync() const
```

Возвращает результат MassEQSRequestHandler.IsPendingResults без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает MassEQSRequestHandler.IsPendingResults()
```

<a id="sym-664263"></a>

## UMassEnvQueryTest::GetRequestData

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/Tests/MassEnvQueryTest.h, строка 23 · prototype

```
TUniquePtr<FMassEQSRequestData> UMassEnvQueryTest::GetRequestData(FEnvQueryInstance & QueryInstance) const
```

Комментарий исходника

```
Begin IMassEQSRequestInterface
```

<a id="sym-664264"></a>

## UMassEnvQueryTest_MassEntityTags::GetRequestData

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/Tests/MassEnvQueryTest_MassEntityTags.h, строка 31 · prototype

```
TUniquePtr<FMassEQSRequestData> UMassEnvQueryTest_MassEntityTags::GetRequestData(FEnvQueryInstance & QueryInstance) const
```

[Разбор связанной реализации](symbols-0665.md#sym-664182)

Комментарий исходника

```
Begin IMassEQSRequestInterface
```

<a id="sym-664265"></a>

## UMassEnvQueryTest_MassEntityTags::GetRequestClass

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/Tests/MassEnvQueryTest_MassEntityTags.h, строка 32 · function

```
UClass * UMassEnvQueryTest_MassEntityTags::GetRequestClass() const
```

Возвращает результат StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает StaticClass()
```

<a id="sym-664266"></a>

## UMassEnvQueryTest_MassEntityTags::TryAcquireResults

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/Tests/MassEnvQueryTest_MassEntityTags.h, строка 34 · prototype

```
bool UMassEnvQueryTest_MassEntityTags::TryAcquireResults(FEnvQueryInstance & QueryInstance) const
```

[Разбор связанной реализации](symbols-0665.md#sym-664183)

<a id="sym-664267"></a>

## UMassEnvQueryTest_MassEntityTags::GetDescriptionTitle

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/Tests/MassEnvQueryTest_MassEntityTags.h, строка 38 · prototype

```
FText UMassEnvQueryTest_MassEntityTags::GetDescriptionTitle() const
```

[Разбор связанной реализации](symbols-0665.md#sym-664184)

<a id="sym-664268"></a>

## UMassEnvQueryTest_MassEntityTags::GetDescriptionDetails

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/Tests/MassEnvQueryTest_MassEntityTags.h, строка 39 · prototype

```
FText UMassEnvQueryTest_MassEntityTags::GetDescriptionDetails() const
```

[Разбор связанной реализации](symbols-0665.md#sym-664185)

<a id="sym-664269"></a>

## FMassEQSRequestData_MassEntityTags::FMassEQSRequestData_MassEntityTags

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/Tests/MassEnvQueryTest_MassEntityTags.h, строка 51 · function

```
FMassEQSRequestData_MassEntityTags::FMassEQSRequestData_MassEntityTags(EMassEntityTagsTestMode InTagTestMode,TArray<FInstancedStruct> InTags)
```

AST · строки 51–55

```
52 Инициализирует — : TagTestMode(InTagTestMode) , Tags(InTags)
54 Пустое тело функции.
```

<a id="sym-664270"></a>

## FMassEnvQueryResultData_MassEntityTags::FMassEnvQueryResultData_MassEntityTags

Plugins/Runtime/MassGameplay/Source/MassEQS/Public/Tests/MassEnvQueryTest_MassEntityTags.h, строка 63 · function

```
FMassEnvQueryResultData_MassEntityTags::FMassEnvQueryResultData_MassEntityTags(TMap<FMassEntityHandle,bool> && InResultMap)
```

AST · строки 63–66

```
64 Инициализирует — : ResultMap(MoveTemp(InResultMap))
65 Пустое тело функции.
```

<a id="sym-664271"></a>

## UAssignDebugVisProcessor::UAssignDebugVisProcessor

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Private/AssignDebugVisProcessor.cpp, строка 21 · function

```
UAssignDebugVisProcessor::UAssignDebugVisProcessor()
```

Границы Ctags · строки 21–36

```
26 Записывает в bAutoRegisterWithProcessingPhases значение false
30 Вызывает ObservedTypes.Add(FSimDebugVisFragment::StaticStruct())
31 Записывает в ObservedOperations значение EMassObservedOperationFlags::Add
33 Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
34   Записывает в bRequiresGameThreadExecution значение true
```

<a id="sym-664272"></a>

## UAssignDebugVisProcessor::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Private/AssignDebugVisProcessor.cpp, строка 39 · function

```
void UAssignDebugVisProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 39–46

```
41 Вызывает EntityQuery.AddRequirement<FSimDebugVisFragment>(EMassFragmentAccess::ReadWrite)
42 Вызывает EntityQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadOnly)
43 Вызывает EntityQuery.AddSubsystemRequirement<UMassDebuggerSubsystem>(EMassFragmentAccess::ReadWrite)
45 Вызывает ProcessorRequirements.AddSubsystemRequirement<UMassDebuggerSubsystem>(EMassFragmentAccess::ReadWrite)
```

<a id="sym-664273"></a>

## UAssignDebugVisProcessor::Execute

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Private/AssignDebugVisProcessor.cpp, строка 48 · function

```
void UAssignDebugVisProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 48–93

```
50 Вызывает QUICK_SCOPE_CYCLE_COUNTER(AssignDebugVisProcessor_Execute)
55 Объявляет — const UWorld* World = Context.GetWorld();
56 Если (World == nullptr || World->bIsTearingDown)
59   Завершает вызов без значения
64 Объявляет — UMassDebuggerSubsystem& Debugger = Context.GetMutableSubsystemChecked<UMassDebuggerSubsystem>();
65 Объявляет — UMassDebugVisualizationComponent* Visualizer = Debugger.GetVisualizationComponent();
66 Вызывает check(Visualizer)
68 Вызывает Visualizer->ConditionallyConstructVisualComponent()
70 Вызывает EntityQuery.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { UMassDebuggerSubsystem& Debugger = Context.GetMutableSubsystemChecked<UMassDebuggerSubsystem>(); UMassDebugVisualizationComponent* Visualizer = Debugger.GetVisualizationComponent(); check(Visualizer); const TArrayView<FSimDebugVisFragment> DebugVisList = Context.GetMutableFragmentView<FSimDebugVisFragment>(); const TConstArrayView<FTransformFragment> LocationsList = Context.GetFragmentView<FTransformFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { // VisualComp.VisualType needs to be assigned by now. Should be performed as part of spawning, copied from the AgentTemplate if (ensure(DebugVisList[EntityIt].VisualType != INDEX_NONE)) { DebugVisList[EntityIt].InstanceIndex = Visualizer->AddDebugVisInstance(DebugVisList[EntityIt].VisualType, LocationsList[EntityIt]); } } })
89 Если (ensure(Visualizer))
91   Вызывает Visualizer->DirtyVisuals()
```

<a id="sym-664274"></a>

## UAssignDebugVisProcessor::Execute::__anon90fe944f0102

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Private/AssignDebugVisProcessor.cpp, строка 71 · function

```
UAssignDebugVisProcessor::Execute::__anon90fe944f0102(FMassExecutionContext& Context)
```

Лямбда AST · строки 71–87

```
70 Захват лямбды — [this]
72 Объявляет — UMassDebuggerSubsystem& Debugger = Context.GetMutableSubsystemChecked<UMassDebuggerSubsystem>();
73 Объявляет — UMassDebugVisualizationComponent* Visualizer = Debugger.GetVisualizationComponent();
74 Вызывает check(Visualizer)
76 Объявляет — const TArrayView<FSimDebugVisFragment> DebugVisList = Context.GetMutableFragmentView<FSimDebugVisFragment>();
77 Объявляет — const TConstArrayView<FTransformFragment> LocationsList = Context.GetFragmentView<FTransformFragment>();
79 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
82   Если (ensure(DebugVisList[EntityIt].VisualType != INDEX_NONE))
84     Записывает в DebugVisList[EntityIt].InstanceIndex значение Visualizer->AddDebugVisInstance(DebugVisList[EntityIt].VisualType, LocationsList[EntityIt])
```

<a id="sym-664275"></a>

## UDebugVisLocationProcessor::UDebugVisLocationProcessor

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Private/DebugVisLocationProcessor.cpp, строка 36 · function

```
UDebugVisLocationProcessor::UDebugVisLocationProcessor()
```

Границы Ctags · строки 36–50

```
42 Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
43   Вызывает ExecutionOrder.ExecuteAfter.Add(UE::Mass::ProcessorGroupNames::SyncWorldToMass)
44   Записывает в bRequiresGameThreadExecution значение true
45   Записывает в QueryBasedPruning значение EMassQueryBasedPruning::Never
46   Записывает в ExecutionFlags значение static_cast<int32>(EProcessorExecutionFlags::AllWorldModes)
47   Ветка препроцессора — #else
48     Записывает в bAutoRegisterWithProcessingPhases значение false
```

<a id="sym-664276"></a>

## UDebugVisLocationProcessor::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Private/DebugVisLocationProcessor.cpp, строка 53 · function

```
void UDebugVisLocationProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 53–61

```
55 Вызывает EntityQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadOnly)
56 Вызывает EntityQuery.AddRequirement<FSimDebugVisFragment>(EMassFragmentAccess::ReadOnly)
57 Вызывает EntityQuery.AddTagRequirement<FMassDebuggableTag>(EMassFragmentPresence::All)
58 Вызывает EntityQuery.AddSubsystemRequirement<UMassDebuggerSubsystem>(EMassFragmentAccess::ReadWrite)
60 Вызывает AllLocationEntitiesQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadOnly)
```

<a id="sym-664277"></a>

## UDebugVisLocationProcessor::Execute

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Private/DebugVisLocationProcessor.cpp, строка 63 · function

```
void UDebugVisLocationProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 63–143

```
65 Ветка препроцессора — #if WITH_EDITORONLY_DATA
66   Вызывает QUICK_SCOPE_CYCLE_COUNTER(DebugVisLocationProcessor_Run)
68   Если (UE::Mass::Debug::bDebugDrawAllEntities == false)
73     Объявляет — const UWorld* World = Context.GetWorld();
74     Если (World != nullptr && !World->bIsTearingDown)
77       Вызывает EntityQuery.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { UMassDebuggerSubsystem& Debugger = Context.GetMutableSubsystemChecked<UMassDebuggerSubsystem>(); UMassDebugVisualizationComponent* Visualizer = Debugger.GetVisualizationComponent(); check(Visualizer); TArrayView<UInstancedStaticMeshComponent* const> VisualDataISMCs = Visualizer->GetVisualDataISMCs(); if (VisualDataISMCs.Num() > 0) { const int32 NumEntities = Context.GetNumEntities(); const TConstArrayView<FTransformFragment> LocationList = Context.GetFragmentView<FTransformFragment>(); const TConstArrayView<FSimDebugVisFragment> DebugVisList = Context.GetFragmentView<FSimDebugVisFragment>(); for (int32 i = 0; i < NumEntities; ++i) { const FSimDebugVisFragment& VisualComp = DebugVisList[i]; // @todo: remove this code once the asset is exported with correct alignment SM_Mannequin.uasset FTransform SMTransform = LocationList[i].GetTransform(); FQuat FromEngineToSM(FVector::UpVector, -HALF_PI); SMTransform.SetRotation(FromEngineToSM * SMTransform.GetRotation()); VisualDataISMCs[VisualComp.VisualType]->UpdateInstanceTransform(VisualComp.InstanceIndex, SMTransform, true); } } else { UE_LOGF(LogMassDebug, Log, "UDebugVisLocationProcessor: Trying to update InstanceStaticMeshes while none created. Check your debug visualization setup"); } })
107       Объявляет — UMassDebuggerSubsystem* Debugger = UWorld::GetSubsystem<UMassDebuggerSubsystem>(EntityManager.GetWorld());
108       Если (ensure(Debugger))
110         Вызывает Debugger->GetVisualizationComponent()->DirtyVisuals()
115 Если (UE::Mass::Debug::bDebugDrawAllEntities)
117   Объявляет — UWorld* World = UE::Mass::Debug::GetDebugDrawWorld(Context);
119   Если (World && World->GetLineBatcher(UWorld::ELineBatcherType::World))
121     Объявляет — UE::Mass::Debug::FLineBatcher LineBatcher = UE::Mass::Debug::FLineBatcher::MakeLineBatcher(World);
123     Вызывает AllLocationEntitiesQuery.ForEachEntityChunk(Context, [&LineBatcher](const FMassExecutionContext& Context) { const FColor ArchetypeColor = Context.DebugGetArchetypeColor(); const FVector DebugDrawBoxExtent(20.); constexpr float ArrowLength = 30.f; const TConstArrayView<FTransformFragment> LocationList = Context.GetFragmentView<FTransformFragment>(); for (const FTransformFragment& LocationFragment : LocationList) { LineBatcher.DrawSolidBox(LocationFragment.GetTransform().GetLocation(), DebugDrawBoxExtent, ArchetypeColor); if (LocationFragment.GetTransform().GetRotation().IsIdentity() == false) { LineBatcher.DrawArrow(LocationFragment.GetTransform(), ArrowLength, ArchetypeColor); } } })
```

<a id="sym-664278"></a>

## UDebugVisLocationProcessor::Execute::__anonb68369030202

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Private/DebugVisLocationProcessor.cpp, строка 78 · function

```
UDebugVisLocationProcessor::Execute::__anonb68369030202(FMassExecutionContext& Context)
```

Лямбда AST · строки 78–105

```
77 Захват лямбды — [this]
79 Объявляет — UMassDebuggerSubsystem& Debugger = Context.GetMutableSubsystemChecked<UMassDebuggerSubsystem>();
80 Объявляет — UMassDebugVisualizationComponent* Visualizer = Debugger.GetVisualizationComponent();
81 Вызывает check(Visualizer)
82 Объявляет — TArrayView<UInstancedStaticMeshComponent* const> VisualDataISMCs = Visualizer->GetVisualDataISMCs();
83 Если (VisualDataISMCs.Num() > 0)
85   Объявляет — const int32 NumEntities = Context.GetNumEntities();
86   Объявляет — const TConstArrayView<FTransformFragment> LocationList = Context.GetFragmentView<FTransformFragment>();
87   Объявляет — const TConstArrayView<FSimDebugVisFragment> DebugVisList = Context.GetFragmentView<FSimDebugVisFragment>();
89   Цикл — for (int32 i = 0; i < NumEntities; ++i)
91     Объявляет — const FSimDebugVisFragment& VisualComp = DebugVisList[i];
94     Объявляет — FTransform SMTransform = LocationList[i].GetTransform();
95     Объявляет — FQuat FromEngineToSM(FVector::UpVector, -HALF_PI);
96     Вызывает SMTransform.SetRotation(FromEngineToSM * SMTransform.GetRotation())
98     Вызывает VisualDataISMCs[VisualComp.VisualType]->UpdateInstanceTransform(VisualComp.InstanceIndex, SMTransform, true)
101 Иначе
103   Вызывает UE_LOGF(LogMassDebug, Log, "UDebugVisLocationProcessor: Trying to update InstanceStaticMeshes while none created. Check your debug visualization setup")
```

<a id="sym-664279"></a>

## UDebugVisLocationProcessor::Execute::__anonb68369030302

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Private/DebugVisLocationProcessor.cpp, строка 124 · function

```
UDebugVisLocationProcessor::Execute::__anonb68369030302(const FMassExecutionContext& Context)
```

Лямбда AST · строки 124–140

```
123 Захват лямбды — [&LineBatcher]
125 Объявляет — const FColor ArchetypeColor = Context.DebugGetArchetypeColor();
127 Объявляет — const FVector DebugDrawBoxExtent(20.);
128 Объявляет — constexpr float ArrowLength = 30.f;
130 Объявляет — const TConstArrayView<FTransformFragment> LocationList = Context.GetFragmentView<FTransformFragment>();
132 Перебор — for (const FTransformFragment& LocationFragment : LocationList)
134   Вызывает LineBatcher.DrawSolidBox(LocationFragment.GetTransform().GetLocation(), DebugDrawBoxExtent, ArchetypeColor)
135   Если (LocationFragment.GetTransform().GetRotation().IsIdentity() == false)
137     Вызывает LineBatcher.DrawArrow(LocationFragment.GetTransform(), ArrowLength, ArchetypeColor)
```

<a id="sym-664280"></a>

## UMassProcessor_UpdateDebugVis::UMassProcessor_UpdateDebugVis

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Private/DebugVisLocationProcessor.cpp, строка 149 · function

```
UMassProcessor_UpdateDebugVis::UMassProcessor_UpdateDebugVis()
```

Границы Ctags · строки 149–160

```
154 Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
155   Вызывает ExecutionOrder.ExecuteAfter.Add(UE::Mass::ProcessorGroupNames::UpdateWorldFromMass)
156   Записывает в bRequiresGameThreadExecution значение true
157   Ветка препроцессора — #else
158     Записывает в bAutoRegisterWithProcessingPhases значение false
```

<a id="sym-664281"></a>

## UMassProcessor_UpdateDebugVis::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Private/DebugVisLocationProcessor.cpp, строка 163 · function

```
void UMassProcessor_UpdateDebugVis::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 163–171

```
165 Вызывает EntityQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadOnly)
166 Вызывает EntityQuery.AddRequirement<FDataFragment_DebugVis>(EMassFragmentAccess::ReadWrite)
167 Вызывает EntityQuery.AddRequirement<FAgentRadiusFragment>(EMassFragmentAccess::ReadWrite)
168 Вызывает EntityQuery.AddTagRequirement<FMassDebuggableTag>(EMassFragmentPresence::All)
170 Вызывает ProcessorRequirements.AddSubsystemRequirement<UMassDebuggerSubsystem>(EMassFragmentAccess::ReadWrite)
```

<a id="sym-664282"></a>

## UMassProcessor_UpdateDebugVis::Execute

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Private/DebugVisLocationProcessor.cpp, строка 173 · function

```
void UMassProcessor_UpdateDebugVis::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 173–191

```
175 Вызывает QUICK_SCOPE_CYCLE_COUNTER(UMassProcessor_UpdateDebugVis_Run)
177 Объявляет — UMassDebuggerSubsystem& Debugger = Context.GetMutableSubsystemChecked<UMassDebuggerSubsystem>();
178 Вызывает Debugger.ResetDebugShapes()
180 Вызывает EntityQuery.ForEachEntityChunk(Context, [&Debugger](FMassExecutionContext& Context) { const TConstArrayView<FTransformFragment> LocationList = Context.GetFragmentView<FTransformFragment>(); const TArrayView<FDataFragment_DebugVis> DebugVisList = Context.GetMutableFragmentView<FDataFragment_DebugVis>(); const TArrayView<FAgentRadiusFragment> RadiiList = Context.GetMutableFragmentView<FAgentRadiusFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { Debugger.AddShape(DebugVisList[EntityIt].Shape, LocationList[EntityIt].GetTransform().GetLocation(), RadiiList[EntityIt].Radius); } })
```

<a id="sym-664283"></a>

## UMassProcessor_UpdateDebugVis::Execute::__anonb68369030402

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Private/DebugVisLocationProcessor.cpp, строка 181 · function

```
UMassProcessor_UpdateDebugVis::Execute::__anonb68369030402(FMassExecutionContext& Context)
```

Лямбда AST · строки 181–190

```
180 Захват лямбды — [&Debugger]
182 Объявляет — const TConstArrayView<FTransformFragment> LocationList = Context.GetFragmentView<FTransformFragment>();
183 Объявляет — const TArrayView<FDataFragment_DebugVis> DebugVisList = Context.GetMutableFragmentView<FDataFragment_DebugVis>();
184 Объявляет — const TArrayView<FAgentRadiusFragment> RadiiList = Context.GetMutableFragmentView<FAgentRadiusFragment>();
186 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
188   Вызывает Debugger.AddShape(DebugVisList[EntityIt].Shape, LocationList[EntityIt].GetTransform().GetLocation(), RadiiList[EntityIt].Radius)
```

<a id="sym-664284"></a>

## UMassDebugVisualizationComponent::PostInitProperties

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Private/MassDebugVisualizationComponent.cpp, строка 12 · function

```
void UMassDebugVisualizationComponent::PostInitProperties()
```

AST · строки 12–19

```
14 Вызывает Super::PostInitProperties()
15 Если (HasAnyFlags(RF_ClassDefaultObject) == false && GetOuter())
17   Вызывает ensureMsgf(GetOuter()->GetClass()->IsChildOf(AMassDebugVisualizer::StaticClass()), TEXT("UMassDebugVisualizationComponent should only be added to AMassDebugVisualizer-like instances"))
```

<a id="sym-664285"></a>

## UMassDebugVisualizationComponent::DirtyVisuals

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Private/MassDebugVisualizationComponent.cpp, строка 21 · function

```
void UMassDebugVisualizationComponent::DirtyVisuals()
```

AST · строки 21–30

```
23 Перебор — for (UInstancedStaticMeshComponent* ISM : VisualDataISMCs)
25   Если (ensure(ISM))
27     Вызывает ISM->MarkRenderStateDirty()
```

<a id="sym-664286"></a>

## UMassDebugVisualizationComponent::AddDebugVisInstance

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Private/MassDebugVisualizationComponent.cpp, строка 32 · function

```
int32 UMassDebugVisualizationComponent::AddDebugVisInstance(const uint16 VisualType,const FTransformFragment & Transform)
```

AST · строки 32–35

```
34 Возвращает VisualDataISMCs[VisualType]->AddInstance(Transform.GetTransform())
```

<a id="sym-664287"></a>

## UMassDebugVisualizationComponent::ConditionallyConstructVisualComponent

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Private/MassDebugVisualizationComponent.cpp, строка 37 · function

```
void UMassDebugVisualizationComponent::ConditionallyConstructVisualComponent()
```

AST · строки 37–43

```
39 Если (VisualDataISMCs.Num() == 0 || VisualDataISMCs.Num() != VisualDataTable.Num())
41   Вызывает ConstructVisualComponent()
```

<a id="sym-664288"></a>

## UMassDebugVisualizationComponent::ConstructVisualComponent

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Private/MassDebugVisualizationComponent.cpp, строка 45 · function

```
void UMassDebugVisualizationComponent::ConstructVisualComponent()
```

AST · строки 45–70

```
47 Объявляет — AActor* ActorOwner = GetOwner();
48 Вызывает check(ActorOwner)
51 Цикл — for (int NewTypeIndex = VisualDataISMCs.Num(); NewTypeIndex < VisualDataTable.Num(); ++NewTypeIndex)
53   Объявляет — const FAgentDebugVisualization& VisualData = VisualDataTable[NewTypeIndex];
54   Объявляет — UInstancedStaticMeshComponent* ISMComponent = NewObject<UInstancedStaticMeshComponent>(ActorOwner);
55   Вызывает ISMComponent->SetStaticMesh(VisualData.Mesh)
56   Если (VisualData.MaterialOverride != nullptr)
58     Вызывает ISMComponent->SetMaterial(0, VisualData.MaterialOverride)
61   Вызывает ISMComponent->SetCullDistances(VisualData.VisualNearCullDistance, VisualData.VisualFarCullDistance)
62   Вызывает ISMComponent->SetupAttachment(ActorOwner->GetRootComponent())
63   Вызывает ISMComponent->SetCanEverAffectNavigation(false)
64   Записывает в ISMComponent->bDisableCollision значение true
65   Вызывает ISMComponent->SetCastShadow(false)
66   Вызывает ISMComponent->RegisterComponent()
68   Вызывает VisualDataISMCs.Add(ISMComponent)
```

<a id="sym-664289"></a>

## UMassDebugVisualizationComponent::AddDebugVisType

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Private/MassDebugVisualizationComponent.cpp, строка 72 · function

```
uint16 UMassDebugVisualizationComponent::AddDebugVisType(const FAgentDebugVisualization & Data)
```

AST · строки 72–77

```
74 Объявляет — const int32 Index = VisualDataTable.Add(Data);
75 Вызывает check(VisualDataTable.Num() <= (int32)MAX_uint16)
76 Возвращает (uint16)Index
```

<a id="sym-664290"></a>

## UMassDebugVisualizationComponent::Clear

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Private/MassDebugVisualizationComponent.cpp, строка 79 · function

```
void UMassDebugVisualizationComponent::Clear()
```

AST · строки 79–90

```
81 Перебор — for (UInstancedStaticMeshComponent* ISM : VisualDataISMCs)
83   Если (ensure(ISM))
85     Вызывает ISM->ClearInstances()
86     Вызывает ISM->UnregisterComponent()
89 Вызывает VisualDataISMCs.Reset()
```

<a id="sym-664291"></a>

## UMassDebugVisualizationTrait::BuildTemplate

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Private/MassDebugVisualizationTrait.cpp, строка 14 · function

```
void UMassDebugVisualizationTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

AST · строки 14–51

```
16 Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
17   Ветка препроцессора — #if WITH_EDITORONLY_DATA
18     Объявляет — const UStaticMesh* const DebugMesh = DebugShape.Mesh;
19     Если (DebugMesh || BuildContext.IsInspectingData())
21       Объявляет — FSimDebugVisFragment& DebugVisFragment = BuildContext.AddFragment_GetRef<FSimDebugVisFragment>();
22       Если (!BuildContext.IsInspectingData())
24         Объявляет — UMassDebuggerSubsystem* Debugger = World.GetSubsystem<UMassDebuggerSubsystem>();
25         Если (ensure(Debugger))
27           Объявляет — UMassDebugVisualizationComponent* DebugVisComponent = Debugger->GetVisualizationComponent();
28           Если (ensure(DebugVisComponent))
30             Записывает в DebugVisFragment.VisualType значение DebugVisComponent->AddDebugVisType(DebugShape)
39   Вызывает BuildContext.AddTag<FMassDebuggableTag>()
41   Ветка препроцессора — #if WITH_EDITORONLY_DATA
42     Записывает в BuildContext.AddFragment_GetRef<FDataFragment_DebugVis>().Shape значение DebugShape.WireShape
43     Ветка препроцессора — #else
45       Вызывает BuildContext.AddFragment<FDataFragment_DebugVis>()
48   Вызывает BuildContext.AddFragment<FAgentRadiusFragment>()
49   Вызывает BuildContext.AddFragment<FTransformFragment>()
```

<a id="sym-664292"></a>

## AMassDebugVisualizer::AMassDebugVisualizer

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Private/MassDebugVisualizer.cpp, строка 11 · function

```
AMassDebugVisualizer::AMassDebugVisualizer()
```

AST · строки 11–19

```
13 Ветка препроцессора — #if WITH_EDITORONLY_DATA
14   Записывает в RootComponent значение CreateDefaultSubobject<USceneComponent>(TEXT("SceneComp"))
15   Записывает в DebugVisComponent значение CreateDefaultSubobject<UMassDebugVisualizationComponent>(TEXT("VisualizerComponent"))
16   Записывает в bEditable значение false
17   Записывает в bListedInSceneOutliner значение false
```

<a id="sym-664293"></a>

## UMassDebuggerSubsystem::Initialize

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Private/MassDebuggerSubsystem.cpp, строка 14 · function

```
void UMassDebuggerSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 14–22

```
16 Вызывает Collection.InitializeDependency(UMassSimulationSubsystem::StaticClass())
17 Вызывает Super::Initialize(Collection)
19 Записывает в OnEntitySelectedHandle значение FMassDebugger::OnEntitySelectedDelegate.AddUObject(this, &UMassDebuggerSubsystem::OnEntitySelected)
21 Вызывает OverrideSubsystemTraits<UMassDebuggerSubsystem>(Collection)
```

<a id="sym-664294"></a>

## UMassDebuggerSubsystem::Deinitialize

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Private/MassDebuggerSubsystem.cpp, строка 24 · function

```
void UMassDebuggerSubsystem::Deinitialize()
```

AST · строки 24–28

```
26 Вызывает FMassDebugger::OnEntitySelectedDelegate.Remove(OnEntitySelectedHandle)
27 Вызывает Super::Deinitialize()
```

<a id="sym-664295"></a>

## UMassDebuggerSubsystem::OnEntitySelected

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Private/MassDebuggerSubsystem.cpp, строка 30 · function

```
void UMassDebuggerSubsystem::OnEntitySelected(const FMassEntityManager & EntityManager,const FMassEntityHandle EntityHandle)
```

AST · строки 30–36

```
32 Если (EntityManager.GetWorld() == GetWorld())
34   Вызывает SetSelectedEntity(EntityHandle)
```

<a id="sym-664296"></a>

## UMassDebuggerSubsystem::ForEachShape

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Private/MassDebuggerSubsystem.cpp, строка 38 · function

```
void UMassDebuggerSubsystem::ForEachShape(EMassEntityDebugShape Shape,const TFunctionRef<void (const FShapeDesc &)> Function) const
```

AST · строки 38–46

```
40 Вызывает UE_MT_SCOPED_READ_ACCESS(MTDetector)
42 Перебор — for (const FShapeDesc& Desc : Shapes[static_cast<uint8>(Shape)])
44   Вызывает Function(Desc)
```

<a id="sym-664297"></a>

## UMassDebuggerSubsystem::ResetDebugShapes

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Private/MassDebuggerSubsystem.cpp, строка 48 · function

```
void UMassDebuggerSubsystem::ResetDebugShapes()
```

AST · строки 48–57

```
50 Вызывает UE_MT_SCOPED_WRITE_ACCESS(MTDetector)
53 Перебор — for (TArray<FShapeDesc>& Array : Shapes)
55   Вызывает Array.Reset()
```

<a id="sym-664298"></a>

## UMassDebuggerSubsystem::SetSelectedEntity

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Private/MassDebuggerSubsystem.cpp, строка 59 · function

```
void UMassDebuggerSubsystem::SetSelectedEntity(const FMassEntityHandle InSelectedEntity)
```

AST · строки 59–65

```
61 Вызывает UE_MT_SCOPED_WRITE_ACCESS(MTDetector)
63 Записывает в SelectedEntity значение InSelectedEntity
64 Вызывает SelectedEntityDetails.Empty()
```

<a id="sym-664299"></a>

## UMassDebuggerSubsystem::AppendSelectedEntityInfo

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Private/MassDebuggerSubsystem.cpp, строка 67 · function

```
void UMassDebuggerSubsystem::AppendSelectedEntityInfo(const FString & Info)
```

AST · строки 67–78

```
69 Вызывает UE_MT_SCOPED_WRITE_ACCESS(MTDetector)
71 Если (UpdateFrameNumber != GFrameNumber)
73   Вызывает SelectedEntityDetails.Empty()
74   Записывает в UpdateFrameNumber значение GFrameNumber
77 Обновляет SelectedEntityDetails операцией += с Info
```

<a id="sym-664300"></a>

## UMassDebuggerSubsystem::GetVisualizationComponent

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Private/MassDebuggerSubsystem.cpp, строка 80 · function

```
UMassDebugVisualizationComponent * UMassDebuggerSubsystem::GetVisualizationComponent()
```

AST · строки 80–103

```
82 Ветка препроцессора — #if WITH_EDITORONLY_DATA
83   Если (VisualizationComponent == nullptr)
85     Если (!ensureMsgf(DebugVisualizer == nullptr, TEXT("If we do have a DebugVisualizer but don't have VisualizationComponent then something's wrong")))
87       Записывает в VisualizationComponent значение &DebugVisualizer->GetDebugVisComponent()
89     Иначе
91       Объявляет — UWorld* World = GetWorld();
92       Если (World != nullptr && !World->bIsTearingDown)
95         Объявляет — const AMassDebugVisualizer& VisualizerActor = GetOrSpawnDebugVisualizer(*World);
96         Записывает в VisualizationComponent значение &VisualizerActor.GetDebugVisComponent()
100   Вызывает ensureMsgf(VisualizationComponent, TEXT("In editor builds we always expect to have a visualizer component available"))
102 Возвращает VisualizationComponent
```

<a id="sym-664301"></a>

## UMassDebuggerSubsystem::GetOrSpawnDebugVisualizer

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Private/MassDebuggerSubsystem.cpp, строка 106 · function

```
AMassDebugVisualizer & UMassDebuggerSubsystem::GetOrSpawnDebugVisualizer(UWorld & InWorld)
```

Границы Ctags · строки 106–129

```
108 Если (DebugVisualizer)
110   Возвращает *DebugVisualizer
114 Цикл — for (const TActorIterator<AMassDebugVisualizer> It(&InWorld); It;)
116   Записывает в DebugVisualizer значение *It
117   Возвращает *DebugVisualizer
120 Объявляет — FActorSpawnParameters SpawnInfo;
121 Записывает в SpawnInfo.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
123 Записывает в SpawnInfo.bAllowDuringConstructionScript значение true
124 Записывает в DebugVisualizer значение InWorld.SpawnActor<AMassDebugVisualizer>(SpawnInfo)
125 Вызывает check(DebugVisualizer)
126 Записывает в VisualizationComponent значение &DebugVisualizer->GetDebugVisComponent()
128 Возвращает *DebugVisualizer
```

<a id="sym-664302"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Private/MassGameplayDebugModule.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogMassDebug)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-664303"></a>

## FMassGameplayDebug::StartupModule

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Private/MassGameplayDebugModule.cpp, строка 14 · prototype

```
void FMassGameplayDebug::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-664304"></a>

## FMassGameplayDebug::ShutdownModule

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Private/MassGameplayDebugModule.cpp, строка 15 · prototype

```
void FMassGameplayDebug::ShutdownModule()
```

[Разбор связанной реализации](symbols-0665.md#sym-664306)

<a id="sym-664305"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Private/MassGameplayDebugModule.cpp, строка 18 · function

```
IMPLEMENT_MODULE(FMassGameplayDebug,MassGameplayDebug)
```

Границы Ctags · строки 18–22

```
21 Пустое тело функции.
```

<a id="sym-664306"></a>

## FMassGameplayDebug::ShutdownModule

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Private/MassGameplayDebugModule.cpp, строка 24 · function

```
void FMassGameplayDebug::ShutdownModule()
```

AST · строки 24–26

```
25 Пустое тело функции.
```

<a id="sym-664307"></a>

## UE::Mass::Debug::GetDebugEntitiesAndLocations

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Private/MassGameplayDebugTypes.cpp, строка 16 · function

```
void UE::Mass::Debug::GetDebugEntitiesAndLocations(const FMassEntityManager & EntityManager,TArray<FMassEntityHandle> & OutEntities,TArray<FVector> & OutLocations)
```

AST · строки 16–39

```
18 Объявляет — int32 DebugEntityBegin, DebugEntityEnd;
19 Если (GetDebugEntitiesRange(DebugEntityBegin, DebugEntityEnd) == false)
21   Завершает вызов без значения
24 Вызывает OutEntities.Reserve(DebugEntityEnd - DebugEntityBegin)
25 Вызывает OutLocations.Reserve(DebugEntityEnd - DebugEntityBegin)
27 Цикл — for (int32 i = DebugEntityBegin; i <= DebugEntityEnd; ++i)
29   Объявляет — const FMassEntityHandle EntityHandle = ConvertEntityIndexToHandle(EntityManager, i);
30   Если (EntityHandle.IsSet())
32     Если (const FTransformFragment* TransformFragment = EntityManager.GetFragmentDataPtr<FTransformFragment>(EntityHandle))
34       Вызывает OutEntities.Add(EntityHandle)
35       Вызывает OutLocations.Add(TransformFragment->GetTransform().GetLocation())
```

<a id="sym-664308"></a>

## UE::Mass::Debug::ConvertEntityIndexToHandle

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Private/MassGameplayDebugTypes.cpp, строка 41 · function

```
FMassEntityHandle UE::Mass::Debug::ConvertEntityIndexToHandle(const FMassEntityManager & EntityManager,const int32 EntityIndex)
```

Возвращает результат EntityManager.CreateEntityIndexHandle с аргументами EntityIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает EntityManager.CreateEntityIndexHandle(EntityIndex)
```

<a id="sym-664309"></a>

## UAssignDebugVisProcessor::UAssignDebugVisProcessor

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Public/AssignDebugVisProcessor.h, строка 24 · prototype

```
UE_API UAssignDebugVisProcessor::UAssignDebugVisProcessor()
```

[Разбор связанной реализации](symbols-0665.md#sym-664271)

<a id="sym-664310"></a>

## UAssignDebugVisProcessor::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Public/AssignDebugVisProcessor.h, строка 27 · prototype

```
UE_API void UAssignDebugVisProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0665.md#sym-664272)

<a id="sym-664311"></a>

## UAssignDebugVisProcessor::Execute

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Public/AssignDebugVisProcessor.h, строка 28 · prototype

```
UE_API void UAssignDebugVisProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0665.md#sym-664273)

<a id="sym-664312"></a>

## UDebugVisLocationProcessor::UDebugVisLocationProcessor

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Public/DebugVisLocationProcessor.h, строка 21 · prototype

```
UE_API UDebugVisLocationProcessor::UDebugVisLocationProcessor()
```

[Разбор связанной реализации](symbols-0665.md#sym-664275)

<a id="sym-664313"></a>

## UDebugVisLocationProcessor::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Public/DebugVisLocationProcessor.h, строка 25 · prototype

```
UE_API void UDebugVisLocationProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0665.md#sym-664276)

<a id="sym-664314"></a>

## UDebugVisLocationProcessor::Execute

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Public/DebugVisLocationProcessor.h, строка 26 · prototype

```
UE_API void UDebugVisLocationProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0665.md#sym-664277)

<a id="sym-664315"></a>

## UMassProcessor_UpdateDebugVis::UMassProcessor_UpdateDebugVis

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Public/DebugVisLocationProcessor.h, строка 41 · prototype

```
UE_API UMassProcessor_UpdateDebugVis::UMassProcessor_UpdateDebugVis()
```

[Разбор связанной реализации](symbols-0665.md#sym-664280)

<a id="sym-664316"></a>

## UMassProcessor_UpdateDebugVis::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Public/DebugVisLocationProcessor.h, строка 44 · prototype

```
UE_API void UMassProcessor_UpdateDebugVis::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0665.md#sym-664281)

<a id="sym-664317"></a>

## UMassProcessor_UpdateDebugVis::Execute

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Public/DebugVisLocationProcessor.h, строка 45 · prototype

```
UE_API void UMassProcessor_UpdateDebugVis::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0665.md#sym-664282)

<a id="sym-664318"></a>

## IMassGameplayDebugModule::Get

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Public/IMassGameplayDebugModule.h, строка 25 · function

```
IMassGameplayDebugModule & IMassGameplayDebugModule::Get()
```

Границы Ctags · строки 25–28

```
27 Возвращает FModuleManager::LoadModuleChecked<IMassGameplayDebugModule>( "MassGameplayDebug" )
```

<a id="sym-664319"></a>

## IMassGameplayDebugModule::IsAvailable

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Public/IMassGameplayDebugModule.h, строка 35 · function

```
bool IMassGameplayDebugModule::IsAvailable()
```

AST · строки 35–38

```
37 Возвращает FModuleManager::Get().IsModuleLoaded( "MassGameplayDebug" )
```

<a id="sym-664320"></a>

## UE::Mass::Debug::FLineBatcher::MakeLineBatcher

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Public/MassDebugDrawHelpers.h, строка 14 · function

```
FLineBatcher UE::Mass::Debug::FLineBatcher::MakeLineBatcher(const UWorld * InWorld,bool bPersistentLines=false,float LifeTime=-1.f)
```

AST · строки 14–22

```
16 Возвращает FLineBatcher(InWorld ? (( bPersistentLines || (LifeTime > 0.f)) ? InWorld->GetLineBatcher(UWorld::ELineBatcherType::WorldPersistent) : InWorld->GetLineBatcher(UWorld::ELineBatcherType::World)) : nullptr , LifeTime)
```

<a id="sym-664321"></a>

## UE::Mass::Debug::FLineBatcher::FLineBatcher

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Public/MassDebugDrawHelpers.h, строка 24 · function

```
UE::Mass::Debug::FLineBatcher::FLineBatcher(TNotNull<ULineBatchComponent * > InLineBatcherInstance,float InLifeTime=-1.f)
```

AST · строки 24–27

```
25 Инициализирует — : LineBatcherInstance(InLineBatcherInstance), LifeTime(InLifeTime)
26 Пустое тело функции.
```

<a id="sym-664322"></a>

## UE::Mass::Debug::FLineBatcher::DrawSolidBox

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Public/MassDebugDrawHelpers.h, строка 29 · function

```
void UE::Mass::Debug::FLineBatcher::DrawSolidBox(const FVector & Center,const FVector & Extent,FColor const & Color) const
```

AST · строки 29–33

```
31 Объявляет — const FBox Box = FBox::BuildAABB(Center, Extent);
32 Вызывает LineBatcherInstance->DrawSolidBox(Box, FTransform::Identity, Color, /*DepthPriority=*/0, LifeTime)
```

<a id="sym-664323"></a>

## UE::Mass::Debug::FLineBatcher::DrawWireBox

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Public/MassDebugDrawHelpers.h, строка 35 · function

```
void UE::Mass::Debug::FLineBatcher::DrawWireBox(const FVector & Center,const FVector & Extent,FColor const & Color) const
```

Передаёт управление LineBatcherInstance->DrawBox с аргументами Center, Extent, Color, LifeTime, /*DepthPriority=*/0, /*Thickness=*/0.f. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает LineBatcherInstance->DrawBox(Center, Extent, Color, LifeTime, /*DepthPriority=*/0, /*Thickness=*/0.f)
```

<a id="sym-664324"></a>

## UE::Mass::Debug::FLineBatcher::DrawSphere

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Public/MassDebugDrawHelpers.h, строка 40 · function

```
void UE::Mass::Debug::FLineBatcher::DrawSphere(const FVector & Center,const float Radius,FLinearColor const & Color) const
```

Передаёт управление LineBatcherInstance->DrawSphere с аргументами Center, Radius, /*Segments=*/8, Color, LifeTime, /*DepthPriority=*/0, /*Thickness=*/0.f. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает LineBatcherInstance->DrawSphere(Center, Radius, /*Segments=*/8, Color, LifeTime, /*DepthPriority=*/0, /*Thickness=*/0.f)
```

<a id="sym-664325"></a>

## UE::Mass::Debug::FLineBatcher::DrawArrow

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Public/MassDebugDrawHelpers.h, строка 45 · function

```
void UE::Mass::Debug::FLineBatcher::DrawArrow(const FTransform & Transform,const float Length,FColor const & Color) const
```

AST · строки 45–48

```
47 Вызывает LineBatcherInstance->DrawDirectionalArrow(Transform.ToMatrixNoScale(), Color, Length, Length/5, /*DepthPriority=*/0)
```

<a id="sym-664326"></a>

## UMassDebugVisualizationComponent::ConditionallyConstructVisualComponent

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Public/MassDebugVisualizationComponent.h, строка 23 · prototype

```
UE_API void UMassDebugVisualizationComponent::ConditionallyConstructVisualComponent()
```

[Разбор связанной реализации](symbols-0665.md#sym-664287)

Комментарий исходника

```
will create Owner's "visual components" only it they're missing or out of sync with VisualDataTable
```

<a id="sym-664327"></a>

## UMassDebugVisualizationComponent::DirtyVisuals

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Public/MassDebugVisualizationComponent.h, строка 24 · prototype

```
UE_API void UMassDebugVisualizationComponent::DirtyVisuals()
```

[Разбор связанной реализации](symbols-0665.md#sym-664285)

<a id="sym-664328"></a>

## UMassDebugVisualizationComponent::AddDebugVisInstance

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Public/MassDebugVisualizationComponent.h, строка 25 · prototype

```
UE_API int32 UMassDebugVisualizationComponent::AddDebugVisInstance(const uint16 VisualType,const FTransformFragment & Transform=FTransformFragment (FTransform::Identity))
```

[Разбор связанной реализации](symbols-0665.md#sym-664286)

<a id="sym-664329"></a>

## UMassDebugVisualizationComponent::AddDebugVisType

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Public/MassDebugVisualizationComponent.h, строка 27 · prototype

```
UE_API uint16 UMassDebugVisualizationComponent::AddDebugVisType(const FAgentDebugVisualization & Data)
```

[Разбор связанной реализации](symbols-0665.md#sym-664289)

Комментарий исходника

```
returns index to the newly created VisualDataTable entry
```

<a id="sym-664330"></a>

## UMassDebugVisualizationComponent::GetVisualDataISMCs

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Public/MassDebugVisualizationComponent.h, строка 28 · function

```
TArrayView<UInstancedStaticMeshComponent * const> UMassDebugVisualizationComponent::GetVisualDataISMCs()
```

Возвращает результат MakeArrayView с аргументами VisualDataISMCs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает MakeArrayView(VisualDataISMCs)
```

<a id="sym-664331"></a>

## UMassDebugVisualizationComponent::Clear

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Public/MassDebugVisualizationComponent.h, строка 30 · prototype

```
UE_API void UMassDebugVisualizationComponent::Clear()
```

[Разбор связанной реализации](symbols-0665.md#sym-664290)

<a id="sym-664332"></a>

## UMassDebugVisualizationComponent::PostInitProperties

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Public/MassDebugVisualizationComponent.h, строка 32 · prototype

```
UE_API void UMassDebugVisualizationComponent::PostInitProperties()
```

[Разбор связанной реализации](symbols-0665.md#sym-664284)

<a id="sym-664333"></a>

## UMassDebugVisualizationComponent::ConstructVisualComponent

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Public/MassDebugVisualizationComponent.h, строка 33 · prototype

```
UE_API void UMassDebugVisualizationComponent::ConstructVisualComponent()
```

[Разбор связанной реализации](symbols-0665.md#sym-664288)

<a id="sym-664334"></a>

## UMassDebugVisualizationTrait::BuildTemplate

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Public/MassDebugVisualizationTrait.h, строка 19 · prototype

```
UE_API void UMassDebugVisualizationTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

[Разбор связанной реализации](symbols-0665.md#sym-664291)

<a id="sym-664335"></a>

## AMassDebugVisualizer::AMassDebugVisualizer

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Public/MassDebugVisualizer.h, строка 16 · prototype

```
UE_API AMassDebugVisualizer::AMassDebugVisualizer()
```

[Разбор связанной реализации](symbols-0665.md#sym-664292)

<a id="sym-664336"></a>

## AMassDebugVisualizer::GetDebugVisComponent

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Public/MassDebugVisualizer.h, строка 20 · function

```
class:UMassDebugVisualizationComponent & AMassDebugVisualizer::GetDebugVisComponent() const
```

Границы Ctags · строки 20–20

```
20 Возвращает *DebugVisComponent
```

<a id="sym-664337"></a>

## UMassDebuggerSubsystem::FShapeDesc::FShapeDesc

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Public/MassDebuggerSubsystem.h, строка 30 · function

```
UMassDebuggerSubsystem::FShapeDesc::FShapeDesc(const FVector & InLocation,const float InSize)
```

AST · строки 30–32

```
30 Инициализирует — : Location(InLocation), Size(InSize)
31 Пустое тело функции.
```

<a id="sym-664338"></a>

## UMassDebuggerSubsystem::IsCollectingData

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Public/MassDebuggerSubsystem.h, строка 36 · function

```
bool UMassDebuggerSubsystem::IsCollectingData() const
```

AST · строки 36–39

```
38 Возвращает bCollectingData
```

<a id="sym-664339"></a>

## UMassDebuggerSubsystem::SetCollectingData

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Public/MassDebuggerSubsystem.h, строка 41 · function

```
void UMassDebuggerSubsystem::SetCollectingData()
```

Выполняет присваивание bCollectingData из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 41–44

```
43 Записывает в bCollectingData значение true
```

<a id="sym-664340"></a>

## UMassDebuggerSubsystem::DataCollected

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Public/MassDebuggerSubsystem.h, строка 46 · function

```
void UMassDebuggerSubsystem::DataCollected()
```

Выполняет присваивание bCollectingData из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 46–49

```
48 Записывает в bCollectingData значение false
```

<a id="sym-664341"></a>

## UMassDebuggerSubsystem::AddShape

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Public/MassDebuggerSubsystem.h, строка 51 · function

```
void UMassDebuggerSubsystem::AddShape(EMassEntityDebugShape Shape,const FVector & Location,const float Size)
```

AST · строки 51–55

```
53 Вызывает UE_MT_SCOPED_WRITE_ACCESS(MTDetector)
54 Вызывает Shapes[static_cast<uint8>(Shape)].Add(FShapeDesc(Location, Size))
```

<a id="sym-664342"></a>

## UMassDebuggerSubsystem::ForEachShape

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Public/MassDebuggerSubsystem.h, строка 57 · prototype

```
UE_API void UMassDebuggerSubsystem::ForEachShape(EMassEntityDebugShape Shape,const TFunctionRef<void (const FShapeDesc &)> Function) const
```

[Разбор связанной реализации](symbols-0665.md#sym-664296)

<a id="sym-664343"></a>

## UMassDebuggerSubsystem::GetShapes

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Public/MassDebuggerSubsystem.h, строка 60 · function

```
const TArray<FShapeDesc> * UMassDebuggerSubsystem::GetShapes() const
```

AST · строки 60–63

```
62 Возвращает Shapes
```

<a id="sym-664344"></a>

## UMassDebuggerSubsystem::ResetDebugShapes

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Public/MassDebuggerSubsystem.h, строка 65 · prototype

```
UE_API void UMassDebuggerSubsystem::ResetDebugShapes()
```

[Разбор связанной реализации](symbols-0665.md#sym-664297)

<a id="sym-664345"></a>

## UMassDebuggerSubsystem::SetSelectedEntity

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Public/MassDebuggerSubsystem.h, строка 67 · prototype

```
UE_API void UMassDebuggerSubsystem::SetSelectedEntity(const FMassEntityHandle InSelectedEntity)
```

[Разбор связанной реализации](symbols-0665.md#sym-664298)

<a id="sym-664346"></a>

## UMassDebuggerSubsystem::GetSelectedEntity

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Public/MassDebuggerSubsystem.h, строка 68 · function

```
FMassEntityHandle UMassDebuggerSubsystem::GetSelectedEntity() const
```

AST · строки 68–72

```
70 Вызывает UE_MT_SCOPED_READ_ACCESS(MTDetector)
71 Возвращает SelectedEntity
```

<a id="sym-664347"></a>

## UMassDebuggerSubsystem::AppendSelectedEntityInfo

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Public/MassDebuggerSubsystem.h, строка 74 · prototype

```
UE_API void UMassDebuggerSubsystem::AppendSelectedEntityInfo(const FString & Info)
```

[Разбор связанной реализации](symbols-0665.md#sym-664299)

<a id="sym-664348"></a>

## UMassDebuggerSubsystem::GetSelectedEntityInfo

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Public/MassDebuggerSubsystem.h, строка 75 · function

```
const FString & UMassDebuggerSubsystem::GetSelectedEntityInfo() const
```

Границы Ctags · строки 75–79

```
77 Вызывает UE_MT_SCOPED_READ_ACCESS(MTDetector)
78 Возвращает SelectedEntityDetails
```

<a id="sym-664349"></a>

## UMassDebuggerSubsystem::GetVisualizationComponent

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Public/MassDebuggerSubsystem.h, строка 82 · prototype

```
UE_API UMassDebugVisualizationComponent * UMassDebuggerSubsystem::GetVisualizationComponent()
```

[Разбор связанной реализации](symbols-0665.md#sym-664300)

Комментарий исходника

```
Fetches the UMassDebugVisualizationComponent owned by lazily created DebugVisualizer
```

<a id="sym-664350"></a>

## UMassDebuggerSubsystem::GetOrSpawnDebugVisualizer

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Public/MassDebuggerSubsystem.h, строка 85 · prototype

```
UE_API AMassDebugVisualizer & UMassDebuggerSubsystem::GetOrSpawnDebugVisualizer(UWorld & InWorld)
```

[Разбор связанной реализации](symbols-0665.md#sym-664301)

<a id="sym-664351"></a>

## UMassDebuggerSubsystem::Initialize

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Public/MassDebuggerSubsystem.h, строка 90 · prototype

```
UE_API void UMassDebuggerSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0665.md#sym-664293)

Комментарий исходника

```
~ USubsystem BEGIN
```

<a id="sym-664352"></a>

## UMassDebuggerSubsystem::Deinitialize

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Public/MassDebuggerSubsystem.h, строка 91 · prototype

```
UE_API void UMassDebuggerSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0665.md#sym-664294)

<a id="sym-664353"></a>

## UMassDebuggerSubsystem::OnEntitySelected

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Public/MassDebuggerSubsystem.h, строка 94 · prototype

```
UE_API void UMassDebuggerSubsystem::OnEntitySelected(const FMassEntityManager & EntityManager,const FMassEntityHandle EntityHandle)
```

[Разбор связанной реализации](symbols-0665.md#sym-664295)

<a id="sym-664354"></a>

## UMassDebuggerSubsystem::UE_MT_DECLARE_TS_RW_ACCESS_DETECTOR

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Public/MassDebuggerSubsystem.h, строка 105 · prototype

```
UMassDebuggerSubsystem::UE_MT_DECLARE_TS_RW_ACCESS_DETECTOR(MTDetector)
```

[Одноимённые определения макроса](macros.md#macro-1951)

<a id="sym-664355"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Public/MassGameplayDebugTypes.h, строка 21 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMassDebug,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-664356"></a>

## UE::Mass::Debug::GetDebugEntitiesAndLocations

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Public/MassGameplayDebugTypes.h, строка 36 · prototype

```
void UE::Mass::Debug::GetDebugEntitiesAndLocations(const FMassEntityManager & EntityManager,TArray<FMassEntityHandle> & OutEntities,TArray<FVector> & OutLocations)
```

[Разбор связанной реализации](symbols-0665.md#sym-664307)

Комментарий исходника

```
Fetches entity handles and their locations for entities indicated by index range as set by
mass.debug.SetDebugEntityRange or mass.debug.DebugEntity console commands.
```

<a id="sym-664357"></a>

## UE::Mass::Debug::ConvertEntityIndexToHandle

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/Public/MassGameplayDebugTypes.h, строка 37 · prototype

```
FMassEntityHandle UE::Mass::Debug::ConvertEntityIndexToHandle(const FMassEntityManager & EntityManager,const int32 EntityIndex)
```

[Разбор связанной реализации](symbols-0665.md#sym-664308)

<a id="sym-664358"></a>

## UMassActorEditorSubsystem::Initialize

Plugins/Runtime/MassGameplay/Source/MassGameplayEditor/Private/MassActorEditorSubsystem.cpp, строка 15 · function

```
void UMassActorEditorSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 15–23

```
17 Объявляет — UMassEntityEditorSubsystem* MassEditorEditorSubsystem = UMassEntityEditorSubsystem::Get();
18 Вызывает check(MassEditorEditorSubsystem)
19 Объявляет — TSharedRef<FMassEntityManager> MassEntityManager = MassEditorEditorSubsystem->GetMutableEntityManager();
20 Записывает в ActorManager значение MakeShareable(new FMassActorManager(MassEntityManager))
22 Вызывает Super::Initialize(Collection)
```

<a id="sym-664359"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/MassGameplay/Source/MassGameplayEditor/Private/MassGameplayEditorModule.cpp, строка 10 · function

```
IMPLEMENT_MODULE(FMassGameplayEditorModule,MassGameplayEditor)
```

Границы Ctags · строки 10–24

```
15 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
17 Вызывает RegisterSectionMappings()
19 Вызывает PropertyModule.NotifyCustomizationModuleChanged()
22 Объявляет — FModuleManager& ModuleManager = FModuleManager::Get();
23 Вызывает ModuleManager.LoadModuleChecked("MassEntityEditor")
```

<a id="sym-664360"></a>

## FMassGameplayEditorModule::ShutdownModule

Plugins/Runtime/MassGameplay/Source/MassGameplayEditor/Private/MassGameplayEditorModule.cpp, строка 26 · function

```
void FMassGameplayEditorModule::ShutdownModule()
```

AST · строки 26–28

```
27 Пустое тело функции.
```

<a id="sym-664361"></a>

## FMassGameplayEditorModule::RegisterSectionMappings

Plugins/Runtime/MassGameplay/Source/MassGameplayEditor/Private/MassGameplayEditorModule.cpp, строка 30 · function

```
void FMassGameplayEditorModule::RegisterSectionMappings()
```

AST · строки 30–45

```
32 Объявляет — static const FName PropertyEditor("PropertyEditor");
33 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>(PropertyEditor);
36 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("MassSpawner", "Mass", LOCTEXT("Mass", "Mass"));
37 Вызывает Section->AddCategory("Mass")
38 Вызывает Section->AddCategory("Debug")
42 Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection("MassAgentComponent", "Mass", LOCTEXT("Mass", "Mass"));
43 Вызывает Section->AddCategory("Mass")
```

<a id="sym-664362"></a>

## UE::Mass::Editor::GetTraitsNameAddingElements

Plugins/Runtime/MassGameplay/Source/MassGameplayEditor/Private/MassTraitRepository.cpp, строка 28 · function

```
TConstArrayView<FName> UE::Mass::Editor::GetTraitsNameAddingElements(const FName ElementName)
```

AST · строки 28–35

```
30 Если (UMassTraitRepository* TraitRepo = GEditor->GetEditorSubsystem<UMassTraitRepository>())
32   Возвращает TraitRepo->GetTraitsNameAddingElements(ElementName)
34 Возвращает TConstArrayView<FName>()
```

<a id="sym-664363"></a>

## UE::Mass::Private::AddTraitToConfigFix

Plugins/Runtime/MassGameplay/Source/MassGameplayEditor/Private/MassTraitRepository.cpp, строка 41 · function

```
FFixResult UE::Mass::Private::AddTraitToConfigFix(const TWeakObjectPtr<UMassEntityConfigAsset> & WeakConfig,const TWeakObjectPtr<UClass> & WeakTraitClass)
```

AST · строки 41–56

```
43 Если (UMassEntityConfigAsset* ConfigAsset = WeakConfig.Get())
45   Если (TSubclassOf<UMassEntityTraitBase> TraitClass = WeakTraitClass.Get())
47     Если (ConfigAsset->AddTrait(TraitClass) != nullptr)
49       Возвращает FFixResult::Success()
51     Возвращает FFixResult::Failure(LOCTEXT("FailedToCreateTrait", "Failed to create an instance of the trait."))
53   Возвращает FFixResult::Failure(LOCTEXT("TraitClassNoLongerAvailable", "Trait class no longer available."))
55 Возвращает FFixResult::Failure(LOCTEXT("ConfigAssetNoLongerAvailable", "Config asset no longer available."))
```

<a id="sym-664364"></a>

## FMassTraitInspectionContext::FMassTraitInspectionContext

Plugins/Runtime/MassGameplay/Source/MassGameplayEditor/Private/MassTraitRepository.cpp, строка 63 · function

```
FMassTraitInspectionContext::FMassTraitInspectionContext()
```

AST · строки 63–68

```
64 Инициализирует — : EntityTemplate() , BuildContext(EntityTemplate)
67 Вызывает BuildContext.EnableDataInvestigationMode()
```

<a id="sym-664365"></a>

## FMassTraitInspectionContext::FInvestigationContext::FInvestigationContext

Plugins/Runtime/MassGameplay/Source/MassGameplayEditor/Private/MassTraitRepository.cpp, строка 70 · function

```
FMassTraitInspectionContext::FInvestigationContext::FInvestigationContext(FMassEntityTemplateData & InTemplate)
```

Границы Ctags · строки 70–73

```
72 Пустое тело функции.
```

<a id="sym-664366"></a>

## FMassTraitInspectionContext::FInvestigationContext::SetTrait

Plugins/Runtime/MassGameplay/Source/MassGameplayEditor/Private/MassTraitRepository.cpp, строка 75 · function

```
void FMassTraitInspectionContext::FInvestigationContext::SetTrait(const UMassEntityTraitBase & Trait)
```

Передаёт управление SetTraitBeingProcessed с аргументами &Trait. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 75–78

```
77 Вызывает SetTraitBeingProcessed(&Trait)
```

<a id="sym-664367"></a>

## UMassTraitRepository::Initialize

Plugins/Runtime/MassGameplay/Source/MassGameplayEditor/Private/MassTraitRepository.cpp, строка 85 · function

```
void UMassTraitRepository::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 85–93

```
87 Вызывает Super::Initialize(Collection)
89 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
90   Записывает в OnNewTraitTypeHandle значение UMassEntityTraitBase::GetOnNewTraitTypeEvent().AddUObject(this, &UMassTraitRepository::OnNewTraitType)
91   Вызывает FMassDebugger::OnDebugEvent.AddUObject(this, &UMassTraitRepository::OnDebugEvent)
```

<a id="sym-664368"></a>

## UMassTraitRepository::OnDebugEvent

Plugins/Runtime/MassGameplay/Source/MassGameplayEditor/Private/MassTraitRepository.cpp, строка 99 · function

```
void UMassTraitRepository::OnDebugEvent(const FName EventName,FConstStructView Payload,EMassDebugMessageSeverity SeverityOverride)
```

AST · строки 99–269

```
101 Объявляет — static const FName MissingTraitMessageName = FMassMissingTraitMessage::StaticStruct()->GetFName();
102 Объявляет — static const FName DuplicateElementsMessageName = FMassDuplicateElementsMessage::StaticStruct()->GetFName();
104 Операция — #define OVERRIDABLE_SEVERITY(DefaultSeverity) UE::Mass::Debug::MassSeverityToMessageSeverity(DefaultSeverity, SeverityOverride)
106 Если (EventName == MissingTraitMessageName)
108   Если (const FMassMissingTraitMessage* MissingTraitMessage = Payload.GetPtr<const FMassMissingTraitMessage>())
110     Объявляет — FMessageLog MessageLog(UE::Mass::Editor::MessageLogPageName);
112     Объявляет — TArray<TSharedRef<FTokenizedMessage>> Messages;
114     Объявляет — const FName MissingElement = GetFNameSafe(MissingTraitMessage->MissingType);
115     Объявляет — const FName TraitClassName = MissingTraitMessage->RequestingTrait ? GetFNameSafe(MissingTraitMessage->RequestingTrait->GetClass()) : FName();
117     Объявляет — TSharedRef<FTokenizedMessage> IntroMessage = Messages.Add_GetRef(FTokenizedMessage::Create(OVERRIDABLE_SEVERITY(EMessageSeverity::Error))) ->AddToken(FAssetNameToken::Create(GetPathNameSafe(MissingTraitMessage->RequestingTrait) , FText::FormatOrdered(LOCTEXT("MissingElementSuggestionHeader" , "Trait {0}") , FText::FromName(TraitClassName)) ));
125     Если (MissingTraitMessage->RemovedByTrait)
127       Вызывает IntroMessage->AddText(FText::FormatOrdered(LOCTEXT("MissingElementSuggestionRemoved" , "has unsatisfied dependency of {0}. The type has been explicitly removed by {1}.") , FText::FromName(MissingElement) , FText::FromName(MissingTraitMessage->RemovedByTrait->GetFName())))
132     Иначе
134       Объявляет — UMassTraitRepository* TraitRepo = GEditor->GetEditorSubsystem<UMassTraitRepository>();
135       Объявляет — TConstArrayView<FName> SuggestedTraitNames = TraitRepo ? TraitRepo->GetTraitsNameAddingElements(MissingElement) : TConstArrayView<FName>();
139       Если (MissingTraitMessage->RequestingTrait)
141         Вызывает IntroMessage->AddText( FText::FormatOrdered(LOCTEXT("ExecutionFlags", "(ExecutionFlags: {0}) "), UEnum::GetDisplayValueAsText(MissingTraitMessage->RequestingTrait->ValidTargetConfig)) )
147       Если (SuggestedTraitNames.Num())
154         Объявляет — TSharedRef<UE::DataValidation::FMutuallyExclusiveFixSet> FixController = MakeShareable(new UE::DataValidation::FMutuallyExclusiveFixSet());
156         Вызывает IntroMessage->AddText(FText::FormatOrdered(LOCTEXT("MissingElementSuggestionOptions" , "has unsatisfied dependency of {0}. The following actions can address it:") , FText::FromName(MissingElement)))
160         Перебор — for (const FName& SuggestedTraitName : SuggestedTraitNames)
162           Объявляет — bool bFixable = false;
163           Если (MissingTraitMessage->RequestingTrait)
165             Объявляет — TWeakObjectPtr<UClass> WeakTraitClass = GetTraitClass(SuggestedTraitName);
166             Объявляет — UMassEntityConfigAsset* EntityConfigAsset = Cast<UMassEntityConfigAsset>(MissingTraitMessage->RequestingTrait->GetOuter());
168             Если (EntityConfigAsset && WeakTraitClass.IsValid())
170               Записывает в bFixable значение true
172               Объявляет — TWeakObjectPtr<UMassEntityConfigAsset> WeakConfig = EntityConfigAsset;
176               Объявляет — TFunction<FFixResult()> ApplyFix = [WeakConfig, WeakTraitClass, _ = FixController]() { return UE::Mass::Private::AddTraitToConfigFix(WeakConfig, WeakTraitClass); };
181               Объявляет — const TSharedRef<UE::DataValidation::IFixer> Fixer = UE::DataValidation::MakeFix(MoveTemp(ApplyFix));
183               Вызывает FixController->Add(FText::FormatOrdered(LOCTEXT("AddMissingTrait", "Add {0} trait to {1} entity config") , FText::FromName(SuggestedTraitName) , FText::FromName(EntityConfigAsset->GetFName())) , Fixer)
190           Если (bFixable == false)
193             Вызывает Messages.Add_GetRef(FTokenizedMessage::Create(OVERRIDABLE_SEVERITY(EMessageSeverity::Info))) ->AddText(FText::FormatOrdered(LOCTEXT("MissingElementSuggestionUnfixable", "\t{0}") , FText::FromName(SuggestedTraitName)))
201         Вызывает FixController->CreateTokens([IntroMessage](TSharedRef<FFixToken> FixToken) { IntroMessage->AddToken(FixToken); } )
207       Иначе
209         Вызывает IntroMessage->AddText(FText::FormatOrdered(LOCTEXT("MissingElementSuggestionNoOptions" , "has unsatisfied dependency of {0}. There are no registered Traits that provide the type. Try using {1}.") , FText::FromName(MissingElement) , FText::FromName(UMassAssortedFragmentsTrait::StaticClass()->GetFName())))
216     Вызывает MessageLog.AddMessages(Messages)
219 Иначе
219   Если (EventName == UE::Mass::Debug::TraitFailedValidation)
221     Если (const FMassGenericDebugEvent* GenericEvent = Payload.GetPtr<const FMassGenericDebugEvent>())
223       Объявляет — const UMassEntityTraitBase* Trait = Cast<UMassEntityTraitBase>(GenericEvent->Context);
224       Объявляет — FMessageLog MessageLog(UE::Mass::Editor::MessageLogPageName);
225       Вызывает MessageLog.AddMessage(FTokenizedMessage::Create(OVERRIDABLE_SEVERITY(EMessageSeverity::Error))) ->AddToken(FUObjectToken::Create(Trait)) ->AddToken(FTextToken::Create(LOCTEXT("TraitFailedValidation", "trait-specific validation failed")))
230   Иначе
230     Если (EventName == UE::Mass::Debug::TraitIgnored)
232       Если (const FMassGenericDebugEvent* GenericEvent = Payload.GetPtr<const FMassGenericDebugEvent>())
234         Объявляет — const UMassEntityTraitBase* Trait = Cast<UMassEntityTraitBase>(GenericEvent->Context);
235         Объявляет — FMessageLog MessageLog(UE::Mass::Editor::MessageLogPageName);
236         Вызывает MessageLog.AddMessage(FTokenizedMessage::Create(OVERRIDABLE_SEVERITY(EMessageSeverity::Warning))) ->AddToken(FUObjectToken::Create(Trait)) ->AddToken(FTextToken::Create(LOCTEXT("TraitIgnoredTrait", "trait was ignored. Check if it's not a duplicate.")))
241     Иначе
241       Если (EventName == UE::Mass::Debug::TraitOverridden)
243         Если (const FMassGenericDebugEvent* GenericEvent = Payload.GetPtr<const FMassGenericDebugEvent>())
245           Объявляет — const UMassEntityTraitBase* Trait = Cast<UMassEntityTraitBase>(GenericEvent->Context);
246           Объявляет — FMessageLog MessageLog(UE::Mass::Editor::MessageLogPageName);
247           Вызывает MessageLog.AddMessage(FTokenizedMessage::Create(OVERRIDABLE_SEVERITY(EMessageSeverity::Info))) ->AddToken(FUObjectToken::Create(Trait)) ->AddToken(FTextToken::Create(LOCTEXT("TraitOverridden", "trait was overridden by another instance. Make sure that's intended.")))
252       Иначе
252         Если (EventName == DuplicateElementsMessageName)
254           Если (const FMassDuplicateElementsMessage* DuplicateElementsMessage = Payload.GetPtr<const FMassDuplicateElementsMessage>())
256             Объявляет — FMessageLog MessageLog(UE::Mass::Editor::MessageLogPageName);
257             Вызывает MessageLog.AddMessage(FTokenizedMessage::Create(OVERRIDABLE_SEVERITY(EMessageSeverity::Warning))) ->AddToken(FUObjectToken::Create(DuplicateElementsMessage->DuplicatingTrait)) ->AddToken(FTextToken::Create(FText::FormatOrdered( LOCTEXT("TraitFragmentDuplicationWarning", "trying to add fragment of type {0} while it has already been added by") , FText::FromName(GetFNameSafe(DuplicateElementsMessage->Element)) ))) ->AddToken(FUObjectToken::Create(DuplicateElementsMessage->OriginalTrait)) ->AddToken(FTextToken::Create(LOCTEXT("TraitFragmentDuplicationWarningCheckConflicts", "Check your entity config for conflicting traits")))
268 Операция — #undef OVERRIDABLE_SEVERITY
```

<a id="sym-664369"></a>

## UMassTraitRepository::OnDebugEvent::__anon81c190c90102

Plugins/Runtime/MassGameplay/Source/MassGameplayEditor/Private/MassTraitRepository.cpp, строка 177 · function

```
UMassTraitRepository::OnDebugEvent::__anon81c190c90102()
```

Лямбда AST · строки 177–179

```
176 Захват лямбды — [WeakConfig, WeakTraitClass, _ = FixController]
178 Возвращает UE::Mass::Private::AddTraitToConfigFix(WeakConfig, WeakTraitClass)
```

<a id="sym-664370"></a>

## UMassTraitRepository::OnDebugEvent::__anon81c190c90202

Plugins/Runtime/MassGameplay/Source/MassGameplayEditor/Private/MassTraitRepository.cpp, строка 202 · function

```
UMassTraitRepository::OnDebugEvent::__anon81c190c90202(TSharedRef<FFixToken> FixToken)
```

Лямбда AST · строки 202–204

```
201 Захват лямбды — [IntroMessage]
203 Вызывает IntroMessage->AddToken(FixToken)
```

<a id="sym-664371"></a>

## UMassTraitRepository::GetTraitsNameAddingElements

Plugins/Runtime/MassGameplay/Source/MassGameplayEditor/Private/MassTraitRepository.cpp, строка 272 · function

```
TConstArrayView<FName> UMassTraitRepository::GetTraitsNameAddingElements(const FName ElementName)
```

AST · строки 272–285

```
274 Если (bIsRepositoryInitialized == false)
276   Вызывает InitRepository()
279 Если (TArray<FName>* FoundTraits = ElementTypeToTraitMap.Find(ElementName))
281   Возвращает MakeArrayView(*FoundTraits)
284 Возвращает TConstArrayView<FName>()
```

<a id="sym-664372"></a>

## UMassTraitRepository::InitRepository

Plugins/Runtime/MassGameplay/Source/MassGameplayEditor/Private/MassTraitRepository.cpp, строка 287 · function

```
void UMassTraitRepository::InitRepository()
```

AST · строки 287–331

```
289 Если (bIsRepositoryInitialized == true)
291   Завершает вызов без значения
294 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
295   Объявляет — UWorld::InitializationValues IVS;
296   Вызывает IVS.InitializeScenes(false) .AllowAudioPlayback(false) .RequiresHitProxies(false) .CreatePhysicsScene(false) .CreateNavigation(false) .CreateAISystem(false) .ShouldSimulatePhysics(false) .EnableTraceCollision(false) .SetTransactional(false) .CreateFXSystem(false)
307   Записывает в InvestigationWorld значение UWorld::CreateWorld(EWorldType::Inactive , /*bInformEngineOfWorld=*/false , /*WorldName=*/TEXT("MassTraitRepository_InvestigationWorld") , /*Package=*/nullptr , /*bAddToRoot=*/false , /*InFeatureLevel=*/ERHIFeatureLevel::Num , &IVS , /*bInSkipInitWorld=*/true)
315   Записывает в GlobalInvestigationWorld значение InvestigationWorld
316   Вызывает check(InvestigationWorld)
317   Вызывает InvestigationWorld->InitWorld(IVS)
320   Записывает в bIsRepositoryInitialized значение true
323   Цикл — for (TObjectIterator<UMassEntityTraitBase> ClassIterator(/*AdditionalExclusionFlags=*/RF_NoFlags); ClassIterator; ++ClassIterator)
325     Если (ClassIterator && ClassIterator->HasAnyFlags(RF_ClassDefaultObject))
327       Вызывает OnNewTraitType(**ClassIterator)
```

<a id="sym-664373"></a>

## UMassTraitRepository::Deinitialize

Plugins/Runtime/MassGameplay/Source/MassGameplayEditor/Private/MassTraitRepository.cpp, строка 333 · function

```
void UMassTraitRepository::Deinitialize()
```

AST · строки 333–345

```
335 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
336   Вызывает UMassEntityTraitBase::GetOnNewTraitTypeEvent().Remove(OnNewTraitTypeHandle)
338   Если (IsValid(InvestigationWorld))
340     Вызывает InvestigationWorld->DestroyWorld(/*bInformEngineOfWorld=*/false)
344 Вызывает Super::Deinitialize()
```

<a id="sym-664374"></a>

## UMassTraitRepository::OnNewTraitType

Plugins/Runtime/MassGameplay/Source/MassGameplayEditor/Private/MassTraitRepository.cpp, строка 348 · function

```
void UMassTraitRepository::OnNewTraitType(UMassEntityTraitBase & Trait)
```

AST · строки 348–398

```
350 Если (bIsRepositoryInitialized == false)
354   Завершает вызов без значения
358 Если (Trait.GetClass()->HasAnyClassFlags(CLASS_Abstract))
360   Завершает вызов без значения
363 Вызывает checkf(Trait.HasAnyFlags(RF_ClassDefaultObject), TEXT("Only CDOs are expected here."))
364 Вызывает check(InvestigationWorld)
366 Объявляет — const FName TraitName = Trait.GetClass()->GetFName();
367 Объявляет — FTraitAndElements TraitData;
370 Если (TraitClassNameToDataMap.RemoveAndCopyValue(TraitName, TraitData))
372   Перебор — for (const FName TypeName : TraitData.ElementNames)
374     Вызывает ElementTypeToTraitMap.FindChecked(TypeName).RemoveSingleSwap(TraitName, EAllowShrinking::No)
378 Записывает в TraitData.TraitClass значение Trait.GetClass()
379 Вызывает TraitData.ElementNames.Reset()
381 Объявляет — FMassTraitInspectionContext InvestigationContext;
382 Вызывает InvestigationContext.BuildContext.SetTrait(Trait)
383 Вызывает Trait.BuildTemplate(InvestigationContext.BuildContext, *InvestigationWorld)
385 Объявляет — const FMassArchetypeCompositionDescriptor& Composition = InvestigationContext.EntityTemplate.GetCompositionDescriptor();
387 Цикл — for (FMassFragmentBitSet::FIndexIterator It = Composition.GetElementsBitSet().GetIndexIterator(); It; ++It)
389   Объявляет — const FName StructName = Composition.GetElementsBitSet().DebugGetStructTypeName(*It);
390   Вызывает TraitData.ElementNames.Add(StructName)
393 Перебор — for (const FName ElementTypeName : TraitData.ElementNames)
395   Вызывает ElementTypeToTraitMap.FindOrAdd(ElementTypeName).Add(TraitName)
397 Вызывает TraitClassNameToDataMap.Add(TraitName, MoveTemp(TraitData))
```

<a id="sym-664375"></a>

## UMassTraitRepository::GetInvestigationWorld

Plugins/Runtime/MassGameplay/Source/MassGameplayEditor/Private/MassTraitRepository.cpp, строка 401 · function

```
UWorld * UMassTraitRepository::GetInvestigationWorld()
```

Возвращает результат GlobalInvestigationWorld.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 401–404

```
403 Возвращает GlobalInvestigationWorld.Get()
```

<a id="sym-664376"></a>

## UMassTraitRepository::GetTraitClass

Plugins/Runtime/MassGameplay/Source/MassGameplayEditor/Private/MassTraitRepository.cpp, строка 406 · function

```
TWeakObjectPtr<UClass> UMassTraitRepository::GetTraitClass(const FName TraitClassName) const
```

AST · строки 406–413

```
408 Если (const FTraitAndElements* Data = TraitClassNameToDataMap.Find(TraitClassName))
410   Возвращает Data->TraitClass
412 Возвращает TWeakObjectPtr<UClass>()
```

<a id="sym-664377"></a>

## UMassDebugEntitySubsystem::ShouldCreateSubsystem

Plugins/Runtime/MassGameplay/Source/MassGameplayEditor/Private/MassTraitRepository.cpp, строка 418 · function

```
bool UMassDebugEntitySubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

AST · строки 418–421

```
420 Возвращает Outer != nullptr && Outer == UMassTraitRepository::GetInvestigationWorld()
```

<a id="sym-664378"></a>

## UMassActorEditorSubsystem::GetMutableActorManager

Plugins/Runtime/MassGameplay/Source/MassGameplayEditor/Public/MassActorEditorSubsystem.h, строка 19 · function

```
FMassActorManager & UMassActorEditorSubsystem::GetMutableActorManager()
```

Границы Ctags · строки 19–19

```
19 Возвращает *ActorManager.Get()
```

<a id="sym-664379"></a>

## UMassActorEditorSubsystem::Initialize

Plugins/Runtime/MassGameplay/Source/MassGameplayEditor/Public/MassActorEditorSubsystem.h, строка 22 · prototype

```
UE_API void UMassActorEditorSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0665.md#sym-664358)

<a id="sym-664380"></a>

## FMassGameplayEditorModule::StartupModule

Plugins/Runtime/MassGameplay/Source/MassGameplayEditor/Public/MassGameplayEditorModule.h, строка 15 · prototype

```
UE_API void FMassGameplayEditorModule::StartupModule()
```

Реализация для этой записи пока не установлена.

<a id="sym-664381"></a>

## FMassGameplayEditorModule::ShutdownModule

Plugins/Runtime/MassGameplay/Source/MassGameplayEditor/Public/MassGameplayEditorModule.h, строка 16 · prototype

```
UE_API void FMassGameplayEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0665.md#sym-664360)

<a id="sym-664382"></a>

## FMassGameplayEditorModule::RegisterSectionMappings

Plugins/Runtime/MassGameplay/Source/MassGameplayEditor/Public/MassGameplayEditorModule.h, строка 19 · prototype

```
UE_API void FMassGameplayEditorModule::RegisterSectionMappings()
```

[Разбор связанной реализации](symbols-0665.md#sym-664361)

<a id="sym-664383"></a>

## UE::Mass::Editor::GetTraitsNameAddingElements

Plugins/Runtime/MassGameplay/Source/MassGameplayEditor/Public/MassTraitRepository.h, строка 19 · prototype

```
TConstArrayView<FName> UE::Mass::Editor::GetTraitsNameAddingElements(const FName ElementName)
```

[Разбор связанной реализации](symbols-0665.md#sym-664362)

<a id="sym-664384"></a>

## FMassTraitInspectionContext::FInvestigationContext::FInvestigationContext

Plugins/Runtime/MassGameplay/Source/MassGameplayEditor/Public/MassTraitRepository.h, строка 27 · prototype

```
FMassTraitInspectionContext::FInvestigationContext::FInvestigationContext(FMassEntityTemplateData & InTemplate)
```

[Разбор связанной реализации](symbols-0665.md#sym-664365)

<a id="sym-664385"></a>

## FMassTraitInspectionContext::FInvestigationContext::SetTrait

Plugins/Runtime/MassGameplay/Source/MassGameplayEditor/Public/MassTraitRepository.h, строка 28 · prototype

```
void FMassTraitInspectionContext::FInvestigationContext::SetTrait(const UMassEntityTraitBase & Trait)
```

[Разбор связанной реализации](symbols-0665.md#sym-664366)

<a id="sym-664386"></a>

## FMassTraitInspectionContext::FMassTraitInspectionContext

Plugins/Runtime/MassGameplay/Source/MassGameplayEditor/Public/MassTraitRepository.h, строка 31 · prototype

```
FMassTraitInspectionContext::FMassTraitInspectionContext()
```

[Разбор связанной реализации](symbols-0665.md#sym-664364)

<a id="sym-664387"></a>

## UMassTraitRepository::GetInvestigationWorld

Plugins/Runtime/MassGameplay/Source/MassGameplayEditor/Public/MassTraitRepository.h, строка 48 · prototype

```
UWorld * UMassTraitRepository::GetInvestigationWorld()
```

[Разбор связанной реализации](symbols-0665.md#sym-664375)

<a id="sym-664388"></a>

## UMassTraitRepository::GetTraitsNameAddingElements

Plugins/Runtime/MassGameplay/Source/MassGameplayEditor/Public/MassTraitRepository.h, строка 50 · prototype

```
TConstArrayView<FName> UMassTraitRepository::GetTraitsNameAddingElements(const FName ElementName)
```

[Разбор связанной реализации](symbols-0665.md#sym-664371)

<a id="sym-664389"></a>

## UMassTraitRepository::GetTraitClass

Plugins/Runtime/MassGameplay/Source/MassGameplayEditor/Public/MassTraitRepository.h, строка 51 · prototype

```
TWeakObjectPtr<UClass> UMassTraitRepository::GetTraitClass(const FName TraitClassName) const
```

[Разбор связанной реализации](symbols-0665.md#sym-664376)

<a id="sym-664390"></a>

## UMassTraitRepository::Initialize

Plugins/Runtime/MassGameplay/Source/MassGameplayEditor/Public/MassTraitRepository.h, строка 54 · prototype

```
void UMassTraitRepository::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0665.md#sym-664367)

<a id="sym-664391"></a>

## UMassTraitRepository::Deinitialize

Plugins/Runtime/MassGameplay/Source/MassGameplayEditor/Public/MassTraitRepository.h, строка 55 · prototype

```
void UMassTraitRepository::Deinitialize()
```

[Разбор связанной реализации](symbols-0665.md#sym-664373)

<a id="sym-664392"></a>

## UMassTraitRepository::OnNewTraitType

Plugins/Runtime/MassGameplay/Source/MassGameplayEditor/Public/MassTraitRepository.h, строка 62 · prototype

```
void UMassTraitRepository::OnNewTraitType(UMassEntityTraitBase & Trait)
```

[Разбор связанной реализации](symbols-0665.md#sym-664374)

Комментарий исходника

```
Note that the function does nothing until InitRepository is called. This is done to avoid collecting trait
data until it's actually necessary.
```

<a id="sym-664393"></a>

## UMassTraitRepository::OnDebugEvent

Plugins/Runtime/MassGameplay/Source/MassGameplayEditor/Public/MassTraitRepository.h, строка 64 · prototype

```
void UMassTraitRepository::OnDebugEvent(const FName EventName,FConstStructView Payload,EMassDebugMessageSeverity SeverityOverride)
```

[Разбор связанной реализации](symbols-0665.md#sym-664368)

<a id="sym-664394"></a>

## UMassTraitRepository::InitRepository

Plugins/Runtime/MassGameplay/Source/MassGameplayEditor/Public/MassTraitRepository.h, строка 71 · prototype

```
void UMassTraitRepository::InitRepository()
```

[Разбор связанной реализации](symbols-0665.md#sym-664372)

Комментарий исходника

```
The method gathers all existing trait classes and processed them. We don't do that on subsystem's init since
very often the data won't be needed during the given editor run. We call the function lazily the first time 
the data is needed.
```

<a id="sym-664395"></a>

## UMassDebugEntitySubsystem::ShouldCreateSubsystem

Plugins/Runtime/MassGameplay/Source/MassGameplayEditor/Public/MassTraitRepository.h, строка 99 · prototype

```
bool UMassDebugEntitySubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

[Разбор связанной реализации](symbols-0665.md#sym-664377)

<a id="sym-664396"></a>

## IMassGameplayExternalTraitsModule::Get

Plugins/Runtime/MassGameplay/Source/MassGameplayExternalTraits/Public/IMassGameplayExternalTraitsModule.h, строка 24 · function

```
IMassGameplayExternalTraitsModule & IMassGameplayExternalTraitsModule::Get()
```

Границы Ctags · строки 24–27

```
26 Возвращает FModuleManager::LoadModuleChecked<IMassGameplayExternalTraitsModule>( "MassGameplayExternalTraits" )
```

<a id="sym-664397"></a>

## IMassGameplayExternalTraitsModule::IsAvailable

Plugins/Runtime/MassGameplay/Source/MassGameplayExternalTraits/Public/IMassGameplayExternalTraitsModule.h, строка 34 · function

```
bool IMassGameplayExternalTraitsModule::IsAvailable()
```

AST · строки 34–37

```
36 Возвращает FModuleManager::Get().IsModuleLoaded( "MassGameplayExternalTraits" )
```

<a id="sym-664398"></a>

## UE::Mass::CharacterTrajectory::Tests::MakeDefaultCharacterTrajectoryParams

Plugins/Runtime/MassGameplay/Source/MassGameplayTestSuite/Private/MassCharacterTrajectoryGenerationTest.cpp, строка 28 · function

```
FCharacterTrajectoryParameters UE::Mass::CharacterTrajectory::Tests::MakeDefaultCharacterTrajectoryParams()
```

AST · строки 28–36

```
30 Объявляет — FCharacterTrajectoryParameters Params;
31 Записывает в Params.NumHistorySamples значение 3
32 Записывает в Params.NumPredictionSamples значение 5
33 Записывает в Params.PredictionSamplingInterval значение 0.1f
34 Записывает в Params.Offset значение FTransform::Identity
35 Возвращает Params
```

<a id="sym-664399"></a>

## UE::Mass::CharacterTrajectory::Tests::MakeDefaultSpringSettings

Plugins/Runtime/MassGameplay/Source/MassGameplayTestSuite/Private/MassCharacterTrajectoryGenerationTest.cpp, строка 38 · function

```
FSpringMovementSettings UE::Mass::CharacterTrajectory::Tests::MakeDefaultSpringSettings()
```

AST · строки 38–45

```
40 Объявляет — FSpringMovementSettings Settings;
41 Записывает в Settings.VelocitySmoothingTime значение 0.1f
42 Записывает в Settings.FacingSmoothingTime значение 0.1f
43 Записывает в Settings.VelocityDeadzoneThreshold значение 0.1f
44 Возвращает Settings
```

<a id="sym-664400"></a>

## UE::Mass::CharacterTrajectory::Tests::CreateCharacterTrajectoryEntity

Plugins/Runtime/MassGameplay/Source/MassGameplayTestSuite/Private/MassCharacterTrajectoryGenerationTest.cpp, строка 47 · function

```
FMassEntityHandle UE::Mass::CharacterTrajectory::Tests::CreateCharacterTrajectoryEntity(FMassEntityManager & EntityManager,const FCharacterTrajectoryParameters & TrajectoryParams,bool bWithSpring=false,const FSpringMovementSettings * SpringSettings=nullptr)
```

AST · строки 47–79

```
53 Объявляет — TArray<const UScriptStruct*> Fragments;
54 Вызывает Fragments.Add(FCharacterTrajectoryFragment::StaticStruct())
55 Вызывает Fragments.Add(FTransformFragment::StaticStruct())
56 Вызывает Fragments.Add(FMassDesiredMovementFragment::StaticStruct())
57 Вызывает Fragments.Add(FMassVelocityFragment::StaticStruct())
58 Если (bWithSpring)
60   Вызывает Fragments.Add(FSpringMovementRuntime::StaticStruct())
63 Объявляет — FMassArchetypeHandle Archetype = EntityManager.CreateArchetype(Fragments);
64 Объявляет — TArray<FMassEntityHandle> Entities;
65 Вызывает EntityManager.BatchCreateEntities(Archetype, 1, Entities)
66 Объявляет — FMassEntityHandle Entity = Entities[0];
69 Объявляет — const FConstSharedStruct TrajectoryParamsShared = EntityManager.GetOrCreateConstSharedFragment(TrajectoryParams);
70 Вызывает EntityManager.AddConstSharedFragmentToEntity(Entity, TrajectoryParamsShared)
72 Если (bWithSpring && SpringSettings)
74   Объявляет — const FConstSharedStruct SpringSettingsShared = EntityManager.GetOrCreateConstSharedFragment(*SpringSettings);
75   Вызывает EntityManager.AddConstSharedFragmentToEntity(Entity, SpringSettingsShared)
78 Возвращает Entity
```

<a id="sym-664401"></a>

## UE::Mass::CharacterTrajectory::Tests::RunProcessor

Plugins/Runtime/MassGameplay/Source/MassGameplayTestSuite/Private/MassCharacterTrajectoryGenerationTest.cpp, строка 81 · function

```
void UE::Mass::CharacterTrajectory::Tests::RunProcessor(UMassProcessor & Processor,FMassEntityManager & EntityManager,float DeltaTime)
```

AST · строки 81–85

```
83 Объявляет — FMassProcessingContext ProcessingContext(EntityManager, DeltaTime);
84 Вызывает UE::Mass::Executor::Run(Processor, ProcessingContext)
```

<a id="sym-664402"></a>

## UE::Mass::CharacterTrajectory::Tests::CreateMovementBenchmarkEntities

Plugins/Runtime/MassGameplay/Source/MassGameplayTestSuite/Private/MassCharacterTrajectoryGenerationTest.cpp, строка 87 · function

```
void UE::Mass::CharacterTrajectory::Tests::CreateMovementBenchmarkEntities(FMassEntityManager & EntityManager,int32 Count,bool bSpring,const FSpringMovementSettings & SpringSettings,TArray<FMassEntityHandle> & OutEntities)
```

AST · строки 87–144

```
94 Объявляет — TArray<const UScriptStruct*> Fragments;
95 Вызывает Fragments.Add(FTransformFragment::StaticStruct())
96 Вызывает Fragments.Add(FMassDesiredMovementFragment::StaticStruct())
97 Вызывает Fragments.Add(FMassVelocityFragment::StaticStruct())
99 Если (bSpring)
101   Вызывает Fragments.Add(FSpringMovementRuntime::StaticStruct())
103 Иначе
105   Вызывает Fragments.Add(FMassCodeDrivenMovementTag::StaticStruct())
108 Объявляет — FMassArchetypeHandle Archetype = EntityManager.CreateArchetype(Fragments);
110 Если (bSpring)
112   Объявляет — FMassArchetypeSharedFragmentValues SharedValues;
113   Объявляет — const FConstSharedStruct SpringSettingsShared = EntityManager.GetOrCreateConstSharedFragment(SpringSettings);
114   Вызывает SharedValues.Add(SpringSettingsShared)
115   Вызывает SharedValues.Sort()
116   Вызывает EntityManager.BatchCreateEntities(Archetype, SharedValues, Count, OutEntities)
118 Иначе
120   Вызывает EntityManager.BatchCreateEntities(Archetype, Count, OutEntities)
123 Цикл — for (int32 Index = 0; Index < OutEntities.Num(); ++Index)
125   Объявляет — FMassEntityHandle Entity = OutEntities[Index];
127   Объявляет — FTransformFragment& Transform = EntityManager.GetFragmentDataChecked<FTransformFragment>(Entity);
128   Вызывает Transform.GetMutableTransform().SetTranslation(FVector(Index * 10.0f, 0.0f, 0.0f))
130   Объявляет — FMassDesiredMovementFragment& DesiredMovement = EntityManager.GetFragmentDataChecked<FMassDesiredMovementFragment>(Entity);
131   Записывает в DesiredMovement.DesiredVelocity значение FVector(300.0f, 100.0f, 0.0f)
132   Записывает в DesiredMovement.DesiredFacing значение FQuat::Identity
134   Если (bSpring)
136     Объявляет — FSpringMovementRuntime& SpringRuntime = EntityManager.GetFragmentDataChecked<FSpringMovementRuntime>(Entity);
137     Записывает в SpringRuntime.CurrentPosition значение FVector(Index * 10.0f, 0.0f, 0.0f)
138     Записывает в SpringRuntime.CurrentVelocity значение FVector(200.0f, 50.0f, 0.0f)
139     Записывает в SpringRuntime.CurrentAccel значение FVector::ZeroVector
140     Записывает в SpringRuntime.CurrentFacing значение FQuat::Identity
141     Записывает в SpringRuntime.CurrentAngularVelocity значение FVector::ZeroVector
```

<a id="sym-664403"></a>

## UE::Mass::CharacterTrajectory::Tests::FCharacterTrajectoryTest_SampleLayout::InstantTest

Plugins/Runtime/MassGameplay/Source/MassGameplayTestSuite/Private/MassCharacterTrajectoryGenerationTest.cpp, строка 151 · function

```
bool UE::Mass::CharacterTrajectory::Tests::FCharacterTrajectoryTest_SampleLayout::InstantTest()
```

AST · строки 151–195

```
153 Объявляет — const float DeltaTime = 0.016f;
154 Объявляет — const FCharacterTrajectoryParameters Params = MakeDefaultCharacterTrajectoryParams();
156 Объявляет — FMassEntityHandle Entity = CreateCharacterTrajectoryEntity(*EntityManager, Params);
159 Объявляет — FTransformFragment& Transform = EntityManager->GetFragmentDataChecked<FTransformFragment>(Entity);
160 Вызывает Transform.GetMutableTransform().SetTranslation(FVector(100.0f, 200.0f, 0.0f))
162 Объявляет — FMassDesiredMovementFragment& DesiredMovement = EntityManager->GetFragmentDataChecked<FMassDesiredMovementFragment>(Entity);
163 Записывает в DesiredMovement.DesiredVelocity значение FVector(300.0f, 0.0f, 0.0f)
164 Записывает в DesiredMovement.DesiredFacing значение FQuat::Identity
167 Объявляет — UMovementToCharacterTrajectoryProcessor* Processor = NewObject<UMovementToCharacterTrajectoryProcessor>();
168 Вызывает Processor->CallInitialize(GetTransientPackage(), EntityManager.ToSharedRef())
169 Вызывает RunProcessor(*Processor, *EntityManager, DeltaTime)
172 Объявляет — const FCharacterTrajectoryFragment& Trajectory = EntityManager->GetFragmentDataChecked<FCharacterTrajectoryFragment>(Entity);
173 Объявляет — const int32 NumHistory = Params.NumHistorySamples;
174 Объявляет — const int32 ExpectedSamples = NumHistory + 1 + Params.NumPredictionSamples;
176 Вызывает AITEST_EQUAL("Total sample count", Trajectory.Trajectory.Samples.Num(), ExpectedSamples)
179 Объявляет — const FTransformTrajectorySample& CurrentSample = Trajectory.Trajectory.Samples[NumHistory];
180 Вызывает AITEST_TRUE("Current sample time equals DeltaTime", FMath::IsNearlyEqual(CurrentSample.TimeInSeconds, DeltaTime, 1e-5f))
182 Объявляет — const FVector ExpectedPosition = FVector(100.0f, 200.0f, 0.0f) + FVector(300.0f, 0.0f, 0.0f) * DeltaTime;
183 Вызывает AITEST_TRUE("Current sample position is extrapolated", CurrentSample.Position.Equals(ExpectedPosition, 1.0f))
187 Если (Params.NumPredictionSamples > 0)
189   Объявляет — const FTransformTrajectorySample& FirstPrediction = Trajectory.Trajectory.Samples[NumHistory + 1];
190   Объявляет — const float ExpectedTime = DeltaTime + Params.PredictionSamplingInterval;
191   Вызывает AITEST_TRUE("First prediction time", FMath::IsNearlyEqual(FirstPrediction.TimeInSeconds, ExpectedTime, 1e-5f))
194 Возвращает true
```

<a id="sym-664404"></a>

## UE::Mass::CharacterTrajectory::Tests::FCharacterTrajectoryTest_VariableDeltaTime::InstantTest

Plugins/Runtime/MassGameplay/Source/MassGameplayTestSuite/Private/MassCharacterTrajectoryGenerationTest.cpp, строка 204 · function

```
bool UE::Mass::CharacterTrajectory::Tests::FCharacterTrajectoryTest_VariableDeltaTime::InstantTest()
```

AST · строки 204–252

```
206 Объявляет — const FCharacterTrajectoryParameters Params = MakeDefaultCharacterTrajectoryParams();
207 Объявляет — FMassEntityHandle Entity = CreateCharacterTrajectoryEntity(*EntityManager, Params);
209 Объявляет — FTransformFragment& Transform = EntityManager->GetFragmentDataChecked<FTransformFragment>(Entity);
210 Вызывает Transform.GetMutableTransform().SetTranslation(FVector(0.0f, 0.0f, 0.0f))
212 Объявляет — FMassDesiredMovementFragment& DesiredMovement = EntityManager->GetFragmentDataChecked<FMassDesiredMovementFragment>(Entity);
213 Записывает в DesiredMovement.DesiredVelocity значение FVector(100.0f, 0.0f, 0.0f)
214 Записывает в DesiredMovement.DesiredFacing значение FQuat::Identity
216 Объявляет — UMovementToCharacterTrajectoryProcessor* Processor = NewObject<UMovementToCharacterTrajectoryProcessor>();
217 Вызывает Processor->CallInitialize(GetTransientPackage(), EntityManager.ToSharedRef())
219 Объявляет — const float DeltaTimes[] = { 0.016f, 0.033f, 0.008f, 0.050f, 0.016f };
220 Объявляет — FVector AccumulatedPosition = FVector::ZeroVector;
222 Цикл — for (int32 Frame = 0; Frame < UE_ARRAY_COUNT(DeltaTimes); ++Frame)
224   Объявляет — const float DT = DeltaTimes[Frame];
228   Если (Frame > 0)
230     Обновляет AccumulatedPosition операцией += с DesiredMovement.DesiredVelocity * DeltaTimes[Frame - 1]
231     Вызывает Transform.GetMutableTransform().SetTranslation(AccumulatedPosition)
234   Вызывает RunProcessor(*Processor, *EntityManager, DT)
236   Объявляет — const FCharacterTrajectoryFragment& Trajectory = EntityManager->GetFragmentDataChecked<FCharacterTrajectoryFragment>(Entity);
237   Объявляет — const int32 NumHistory = Params.NumHistorySamples;
240   Вызывает AITEST_TRUE(FString::Printf(TEXT("Frame %d: current sample time == DT"), Frame), FMath::IsNearlyEqual(Trajectory.Trajectory.Samples[NumHistory].TimeInSeconds, DT, 1e-5f))
244   Если (Frame > 0)
246     Вызывает AITEST_TRUE(FString::Printf(TEXT("Frame %d: most recent history at t <= 0"), Frame), Trajectory.Trajectory.Samples[NumHistory - 1].TimeInSeconds <= 1e-5f)
251 Возвращает true
```

<a id="sym-664405"></a>

## UE::Mass::CharacterTrajectory::Tests::FCharacterTrajectoryTest_FirstFrameInit::InstantTest

Plugins/Runtime/MassGameplay/Source/MassGameplayTestSuite/Private/MassCharacterTrajectoryGenerationTest.cpp, строка 261 · function

```
bool UE::Mass::CharacterTrajectory::Tests::FCharacterTrajectoryTest_FirstFrameInit::InstantTest()
```

AST · строки 261–281

```
263 Объявляет — const FCharacterTrajectoryParameters Params = MakeDefaultCharacterTrajectoryParams();
264 Объявляет — FMassEntityHandle Entity = CreateCharacterTrajectoryEntity(*EntityManager, Params);
267 Объявляет — const FCharacterTrajectoryFragment& TrajectoryBefore = EntityManager->GetFragmentDataChecked<FCharacterTrajectoryFragment>(Entity);
268 Вызывает AITEST_EQUAL("Trajectory starts with 0 samples", TrajectoryBefore.Trajectory.Samples.Num(), 0)
271 Объявляет — UMovementToCharacterTrajectoryProcessor* Processor = NewObject<UMovementToCharacterTrajectoryProcessor>();
272 Вызывает Processor->CallInitialize(GetTransientPackage(), EntityManager.ToSharedRef())
273 Вызывает RunProcessor(*Processor, *EntityManager, 0.016f)
276 Объявляет — const FCharacterTrajectoryFragment& TrajectoryAfter = EntityManager->GetFragmentDataChecked<FCharacterTrajectoryFragment>(Entity);
277 Объявляет — const int32 ExpectedSamples = Params.NumHistorySamples + 1 + Params.NumPredictionSamples;
278 Вызывает AITEST_EQUAL("Trajectory initialized with correct sample count", TrajectoryAfter.Trajectory.Samples.Num(), ExpectedSamples)
280 Возвращает true
```

<a id="sym-664406"></a>

## UE::Mass::CharacterTrajectory::Tests::FCharacterTrajectoryTest_ProcessorExclusion::InstantTest

Plugins/Runtime/MassGameplay/Source/MassGameplayTestSuite/Private/MassCharacterTrajectoryGenerationTest.cpp, строка 290 · function

```
bool UE::Mass::CharacterTrajectory::Tests::FCharacterTrajectoryTest_ProcessorExclusion::InstantTest()
```

AST · строки 290–322

```
292 Объявляет — const FCharacterTrajectoryParameters TrajectoryParams = MakeDefaultCharacterTrajectoryParams();
293 Объявляет — const FSpringMovementSettings SpringSettings = MakeDefaultSpringSettings();
296 Объявляет — FMassEntityHandle SpringEntity = CreateCharacterTrajectoryEntity(*EntityManager, TrajectoryParams, /*bWithSpring=*/true, &SpringSettings);
299 Объявляет — FMassEntityHandle NonSpringEntity = CreateCharacterTrajectoryEntity(*EntityManager, TrajectoryParams, /*bWithSpring=*/false);
302 Объявляет — UMovementToCharacterTrajectoryProcessor* NonSpringProcessor = NewObject<UMovementToCharacterTrajectoryProcessor>();
303 Вызывает NonSpringProcessor->CallInitialize(GetTransientPackage(), EntityManager.ToSharedRef())
304 Вызывает RunProcessor(*NonSpringProcessor, *EntityManager, 0.016f)
307 Объявляет — const FCharacterTrajectoryFragment& NonSpringTrajectory = EntityManager->GetFragmentDataChecked<FCharacterTrajectoryFragment>(NonSpringEntity);
308 Объявляет — const FCharacterTrajectoryFragment& SpringTrajectory = EntityManager->GetFragmentDataChecked<FCharacterTrajectoryFragment>(SpringEntity);
310 Вызывает AITEST_TRUE("Non-spring entity has trajectory samples", NonSpringTrajectory.Trajectory.Samples.Num() > 0)
311 Вызывает AITEST_EQUAL("Spring entity was not processed by non-spring processor", SpringTrajectory.Trajectory.Samples.Num(), 0)
314 Объявляет — USpringMovementToCharacterTrajectoryProcessor* SpringProcessor = NewObject<USpringMovementToCharacterTrajectoryProcessor>();
315 Вызывает SpringProcessor->CallInitialize(GetTransientPackage(), EntityManager.ToSharedRef())
316 Вызывает RunProcessor(*SpringProcessor, *EntityManager, 0.016f)
318 Объявляет — const FCharacterTrajectoryFragment& SpringTrajectoryAfter = EntityManager->GetFragmentDataChecked<FCharacterTrajectoryFragment>(SpringEntity);
319 Вызывает AITEST_TRUE("Spring entity now has trajectory samples", SpringTrajectoryAfter.Trajectory.Samples.Num() > 0)
321 Возвращает true
```

<a id="sym-664407"></a>

## UE::Mass::CharacterTrajectory::Tests::FCharacterTrajectoryTest_DesiredVelocityExtrapolation::InstantTest

Plugins/Runtime/MassGameplay/Source/MassGameplayTestSuite/Private/MassCharacterTrajectoryGenerationTest.cpp, строка 331 · function

```
bool UE::Mass::CharacterTrajectory::Tests::FCharacterTrajectoryTest_DesiredVelocityExtrapolation::InstantTest()
```

AST · строки 331–372

```
333 Объявляет — const float DeltaTime = 0.020f;
334 Объявляет — const FCharacterTrajectoryParameters Params = MakeDefaultCharacterTrajectoryParams();
336 Объявляет — FMassEntityHandle Entity = CreateCharacterTrajectoryEntity(*EntityManager, Params);
338 Объявляет — FTransformFragment& Transform = EntityManager->GetFragmentDataChecked<FTransformFragment>(Entity);
339 Вызывает Transform.GetMutableTransform().SetTranslation(FVector(500.0f, 100.0f, 0.0f))
341 Объявляет — FMassDesiredMovementFragment& DesiredMovement = EntityManager->GetFragmentDataChecked<FMassDesiredMovementFragment>(Entity);
342 Записывает в DesiredMovement.DesiredVelocity значение FVector(200.0f, -50.0f, 0.0f)
343 Записывает в DesiredMovement.DesiredFacing значение FQuat::Identity
345 Объявляет — UMovementToCharacterTrajectoryProcessor* Processor = NewObject<UMovementToCharacterTrajectoryProcessor>();
346 Вызывает Processor->CallInitialize(GetTransientPackage(), EntityManager.ToSharedRef())
347 Вызывает RunProcessor(*Processor, *EntityManager, DeltaTime)
349 Объявляет — const FCharacterTrajectoryFragment& Trajectory = EntityManager->GetFragmentDataChecked<FCharacterTrajectoryFragment>(Entity);
350 Объявляет — const int32 NumHistory = Params.NumHistorySamples;
353 Объявляет — const FVector StartPos(500.0f, 100.0f, 0.0f);
354 Объявляет — const FVector ExpectedCurrent = StartPos + DesiredMovement.DesiredVelocity * DeltaTime;
355 Вызывает AITEST_TRUE("Current sample uses DesiredVelocity", Trajectory.Trajectory.Samples[NumHistory].Position.Equals(ExpectedCurrent, 1.0f))
359 Цикл — for (int32 i = 0; i < Params.NumPredictionSamples; ++i)
361   Объявляет — const int32 SampleIndex = NumHistory + 1 + i;
362   Если (SampleIndex < Trajectory.Trajectory.Samples.Num())
364     Объявляет — const float FutureTime = (i + 1) * Params.PredictionSamplingInterval;
365     Объявляет — const FVector ExpectedPrediction = ExpectedCurrent + DesiredMovement.DesiredVelocity * FutureTime;
366     Вызывает AITEST_TRUE(FString::Printf(TEXT("Prediction %d extrapolates correctly"), i), Trajectory.Trajectory.Samples[SampleIndex].Position.Equals(ExpectedPrediction, 1.0f))
371 Возвращает true
```

<a id="sym-664408"></a>

## UE::Mass::CharacterTrajectory::Tests::FCharacterTrajectoryTest_SpringTrajectory::InstantTest

Plugins/Runtime/MassGameplay/Source/MassGameplayTestSuite/Private/MassCharacterTrajectoryGenerationTest.cpp, строка 381 · function

```
bool UE::Mass::CharacterTrajectory::Tests::FCharacterTrajectoryTest_SpringTrajectory::InstantTest()
```

AST · строки 381–420

```
383 Объявляет — const float DeltaTime = 0.016f;
384 Объявляет — const FCharacterTrajectoryParameters TrajectoryParams = MakeDefaultCharacterTrajectoryParams();
385 Объявляет — const FSpringMovementSettings SpringSettings = MakeDefaultSpringSettings();
387 Объявляет — FMassEntityHandle Entity = CreateCharacterTrajectoryEntity(*EntityManager, TrajectoryParams, /*bWithSpring=*/true, &SpringSettings);
389 Объявляет — FTransformFragment& Transform = EntityManager->GetFragmentDataChecked<FTransformFragment>(Entity);
390 Вызывает Transform.GetMutableTransform().SetTranslation(FVector(0.0f, 0.0f, 0.0f))
393 Объявляет — FSpringMovementRuntime& SpringRuntime = EntityManager->GetFragmentDataChecked<FSpringMovementRuntime>(Entity);
394 Записывает в SpringRuntime.CurrentPosition значение FVector(10.0f, 0.0f, 0.0f)
395 Записывает в SpringRuntime.CurrentVelocity значение FVector(200.0f, 0.0f, 0.0f)
396 Записывает в SpringRuntime.CurrentAccel значение FVector::ZeroVector
397 Записывает в SpringRuntime.CurrentFacing значение FQuat::Identity
398 Записывает в SpringRuntime.CurrentAngularVelocity значение FVector::ZeroVector
400 Объявляет — FMassDesiredMovementFragment& DesiredMovement = EntityManager->GetFragmentDataChecked<FMassDesiredMovementFragment>(Entity);
401 Записывает в DesiredMovement.DesiredVelocity значение FVector(200.0f, 0.0f, 0.0f)
402 Записывает в DesiredMovement.DesiredFacing значение FQuat::Identity
404 Объявляет — USpringMovementToCharacterTrajectoryProcessor* Processor = NewObject<USpringMovementToCharacterTrajectoryProcessor>();
405 Вызывает Processor->CallInitialize(GetTransientPackage(), EntityManager.ToSharedRef())
406 Вызывает RunProcessor(*Processor, *EntityManager, DeltaTime)
408 Объявляет — const FCharacterTrajectoryFragment& Trajectory = EntityManager->GetFragmentDataChecked<FCharacterTrajectoryFragment>(Entity);
409 Объявляет — const int32 NumHistory = TrajectoryParams.NumHistorySamples;
412 Вызывает AITEST_TRUE("Current sample time equals DeltaTime", FMath::IsNearlyEqual(Trajectory.Trajectory.Samples[NumHistory].TimeInSeconds, DeltaTime, 1e-5f))
416 Вызывает AITEST_TRUE("Current sample uses spring position not transform", FMath::Abs(Trajectory.Trajectory.Samples[NumHistory].Position.X - SpringRuntime.CurrentPosition.X) < 50.0f)
419 Возвращает true
```

<a id="sym-664409"></a>

## UE::Mass::CharacterTrajectory::Tests::FCharacterTrajectoryTest_ZeroDeltaTime::InstantTest

Plugins/Runtime/MassGameplay/Source/MassGameplayTestSuite/Private/MassCharacterTrajectoryGenerationTest.cpp, строка 429 · function

```
bool UE::Mass::CharacterTrajectory::Tests::FCharacterTrajectoryTest_ZeroDeltaTime::InstantTest()
```

AST · строки 429–461

```
431 Объявляет — const FCharacterTrajectoryParameters Params = MakeDefaultCharacterTrajectoryParams();
432 Объявляет — FMassEntityHandle Entity = CreateCharacterTrajectoryEntity(*EntityManager, Params);
434 Объявляет — FTransformFragment& Transform = EntityManager->GetFragmentDataChecked<FTransformFragment>(Entity);
435 Вызывает Transform.GetMutableTransform().SetTranslation(FVector(100.0f, 0.0f, 0.0f))
437 Объявляет — FMassDesiredMovementFragment& DesiredMovement = EntityManager->GetFragmentDataChecked<FMassDesiredMovementFragment>(Entity);
438 Записывает в DesiredMovement.DesiredVelocity значение FVector(300.0f, 0.0f, 0.0f)
439 Записывает в DesiredMovement.DesiredFacing значение FQuat::Identity
441 Объявляет — UMovementToCharacterTrajectoryProcessor* Processor = NewObject<UMovementToCharacterTrajectoryProcessor>();
442 Вызывает Processor->CallInitialize(GetTransientPackage(), EntityManager.ToSharedRef())
445 Вызывает RunProcessor(*Processor, *EntityManager, 0.0f)
447 Объявляет — const FCharacterTrajectoryFragment& Trajectory = EntityManager->GetFragmentDataChecked<FCharacterTrajectoryFragment>(Entity);
448 Объявляет — const int32 NumHistory = Params.NumHistorySamples;
451 Цикл — for (int32 SampleIndex = 0; SampleIndex < Trajectory.Trajectory.Samples.Num(); ++SampleIndex)
453   Объявляет — const FTransformTrajectorySample& Sample = Trajectory.Trajectory.Samples[SampleIndex];
454   Вызывает AITEST_FALSE(FString::Printf(TEXT("Sample %d position is not NaN"), SampleIndex), Sample.Position.ContainsNaN())
456   Вызывает AITEST_FALSE(FString::Printf(TEXT("Sample %d time is not NaN"), SampleIndex), FMath::IsNaN(Sample.TimeInSeconds))
460 Возвращает true
```

<a id="sym-664410"></a>

## UE::Mass::CharacterTrajectory::Tests::FCharacterTrajectoryTest_HistoryMonotonicity::InstantTest

Plugins/Runtime/MassGameplay/Source/MassGameplayTestSuite/Private/MassCharacterTrajectoryGenerationTest.cpp, строка 470 · function

```
bool UE::Mass::CharacterTrajectory::Tests::FCharacterTrajectoryTest_HistoryMonotonicity::InstantTest()
```

AST · строки 470–511

```
472 Объявляет — const FCharacterTrajectoryParameters Params = MakeDefaultCharacterTrajectoryParams();
473 Объявляет — FMassEntityHandle Entity = CreateCharacterTrajectoryEntity(*EntityManager, Params);
475 Объявляет — FTransformFragment& Transform = EntityManager->GetFragmentDataChecked<FTransformFragment>(Entity);
476 Вызывает Transform.GetMutableTransform().SetTranslation(FVector::ZeroVector)
478 Объявляет — FMassDesiredMovementFragment& DesiredMovement = EntityManager->GetFragmentDataChecked<FMassDesiredMovementFragment>(Entity);
479 Записывает в DesiredMovement.DesiredVelocity значение FVector(100.0f, 50.0f, 0.0f)
480 Записывает в DesiredMovement.DesiredFacing значение FQuat::Identity
482 Объявляет — UMovementToCharacterTrajectoryProcessor* Processor = NewObject<UMovementToCharacterTrajectoryProcessor>();
483 Вызывает Processor->CallInitialize(GetTransientPackage(), EntityManager.ToSharedRef())
486 Объявляет — const int32 NumFrames = Params.NumHistorySamples + 5;
487 Объявляет — FVector Position = FVector::ZeroVector;
489 Цикл — for (int32 Frame = 0; Frame < NumFrames; ++Frame)
491   Объявляет — const float DeltaTime = 0.016f + (Frame % 3) * 0.005f;
492   Вызывает Transform.GetMutableTransform().SetTranslation(Position)
493   Вызывает RunProcessor(*Processor, *EntityManager, DeltaTime)
494   Обновляет Position операцией += с DesiredMovement.DesiredVelocity * DeltaTime
498 Объявляет — const FCharacterTrajectoryFragment& Trajectory = EntityManager->GetFragmentDataChecked<FCharacterTrajectoryFragment>(Entity);
499 Цикл — for (int32 SampleIndex = 1; SampleIndex < Params.NumHistorySamples; ++SampleIndex)
501   Вызывает AITEST_TRUE(FString::Printf(TEXT("History sample %d time > sample %d time"), SampleIndex, SampleIndex - 1), Trajectory.Trajectory.Samples[SampleIndex].TimeInSeconds > Trajectory.Trajectory.Samples[SampleIndex - 1].TimeInSeconds)
507 Вызывает AITEST_TRUE("Current sample time is positive", Trajectory.Trajectory.Samples[Params.NumHistorySamples].TimeInSeconds > 0.0f)
510 Возвращает true
```

<a id="sym-664411"></a>

## UE::Mass::CharacterTrajectory::Tests::FCharacterTrajectoryTest_TrajectoryMovement::InstantTest

Plugins/Runtime/MassGameplay/Source/MassGameplayTestSuite/Private/MassCharacterTrajectoryGenerationTest.cpp, строка 520 · function

```
bool UE::Mass::CharacterTrajectory::Tests::FCharacterTrajectoryTest_TrajectoryMovement::InstantTest()
```

AST · строки 520–561

```
522 Объявляет — const float DeltaTime = 0.016f;
523 Объявляет — const FCharacterTrajectoryParameters Params = MakeDefaultCharacterTrajectoryParams();
525 Объявляет — FMassEntityHandle Entity = CreateCharacterTrajectoryEntity(*EntityManager, Params);
528 Вызывает EntityManager->AddTagToEntity(Entity, FCharacterTrajectoryMovementTag::StaticStruct())
530 Объявляет — FTransformFragment& Transform = EntityManager->GetFragmentDataChecked<FTransformFragment>(Entity);
531 Вызывает Transform.GetMutableTransform().SetTranslation(FVector(0.0f, 0.0f, 0.0f))
533 Объявляет — FMassDesiredMovementFragment& DesiredMovement = EntityManager->GetFragmentDataChecked<FMassDesiredMovementFragment>(Entity);
534 Записывает в DesiredMovement.DesiredVelocity значение FVector(500.0f, 0.0f, 0.0f)
535 Записывает в DesiredMovement.DesiredFacing значение FQuat::Identity
538 Объявляет — UMovementToCharacterTrajectoryProcessor* GenProcessor = NewObject<UMovementToCharacterTrajectoryProcessor>();
539 Вызывает GenProcessor->CallInitialize(GetTransientPackage(), EntityManager.ToSharedRef())
540 Вызывает RunProcessor(*GenProcessor, *EntityManager, DeltaTime)
543 Объявляет — const FVector PositionBeforeMove = Transform.GetTransform().GetLocation();
546 Объявляет — UCharacterTrajectoryToMovementProcessor* MoveProcessor = NewObject<UCharacterTrajectoryToMovementProcessor>();
547 Вызывает MoveProcessor->CallInitialize(GetTransientPackage(), EntityManager.ToSharedRef())
548 Вызывает RunProcessor(*MoveProcessor, *EntityManager, DeltaTime)
551 Объявляет — const FVector PositionAfterMove = Transform.GetTransform().GetLocation();
552 Объявляет — const float DistanceMoved = FVector::Dist(PositionBeforeMove, PositionAfterMove);
554 Вызывает AITEST_TRUE("Entity moved after trajectory movement", DistanceMoved > 1.0f)
557 Объявляет — const FMassVelocityFragment& Velocity = EntityManager->GetFragmentDataChecked<FMassVelocityFragment>(Entity);
558 Вызывает AITEST_TRUE("Velocity is non-zero after trajectory movement", Velocity.Value.SizeSquared() > 1.0f)
560 Возвращает true
```

<a id="sym-664412"></a>

## UE::Mass::CharacterTrajectory::Tests::FCharacterTrajectoryTest_MovementBenchmark::InstantTest

Plugins/Runtime/MassGameplay/Source/MassGameplayTestSuite/Private/MassCharacterTrajectoryGenerationTest.cpp, строка 570 · function

```
bool UE::Mass::CharacterTrajectory::Tests::FCharacterTrajectoryTest_MovementBenchmark::InstantTest()
```

AST · строки 570–654

```
572 Объявляет — constexpr int32 EntityCount = 500;
573 Объявляет — constexpr int32 WarmUpFrames = 10;
574 Объявляет — constexpr int32 BenchmarkFrames = 100;
575 Объявляет — constexpr float DeltaTime = 0.016f;
577 Объявляет — const FSpringMovementSettings SpringSettings = MakeDefaultSpringSettings();
580 Объявляет — TArray<FMassEntityHandle> VanillaEntities;
581 Объявляет — TArray<FMassEntityHandle> SpringEntities;
582 Вызывает CreateMovementBenchmarkEntities(*EntityManager, EntityCount, /*bSpring=*/false, SpringSettings, VanillaEntities)
583 Вызывает CreateMovementBenchmarkEntities(*EntityManager, EntityCount, /*bSpring=*/true, SpringSettings, SpringEntities)
585 Вызывает AITEST_EQUAL("Vanilla entity count", VanillaEntities.Num(), EntityCount)
586 Вызывает AITEST_EQUAL("Spring entity count", SpringEntities.Num(), EntityCount)
589 Объявляет — UMassApplyMovementProcessor* VanillaProcessor = NewObject<UMassApplyMovementProcessor>();
590 Вызывает VanillaProcessor->CallInitialize(GetTransientPackage(), EntityManager.ToSharedRef())
592 Объявляет — USpringUpdateProcessor* SpringUpdate = NewObject<USpringUpdateProcessor>();
593 Вызывает SpringUpdate->CallInitialize(GetTransientPackage(), EntityManager.ToSharedRef())
595 Объявляет — USpringApplyMovementProcessor* SpringApply = NewObject<USpringApplyMovementProcessor>();
596 Вызывает SpringApply->CallInitialize(GetTransientPackage(), EntityManager.ToSharedRef())
599 Цикл — for (int32 Frame = 0; Frame < WarmUpFrames; ++Frame)
601   Вызывает RunProcessor(*VanillaProcessor, *EntityManager, DeltaTime)
602   Вызывает RunProcessor(*SpringUpdate, *EntityManager, DeltaTime)
603   Вызывает RunProcessor(*SpringApply, *EntityManager, DeltaTime)
607 Объявляет — const double VanillaStart = FPlatformTime::Seconds();
608 Цикл — for (int32 Frame = 0; Frame < BenchmarkFrames; ++Frame)
610   Вызывает RunProcessor(*VanillaProcessor, *EntityManager, DeltaTime)
612 Объявляет — const double VanillaEnd = FPlatformTime::Seconds();
613 Объявляет — const double VanillaTotalMs = (VanillaEnd - VanillaStart) * 1000.0;
614 Объявляет — const double VanillaPerFrameMs = VanillaTotalMs / BenchmarkFrames;
617 Объявляет — const double SpringStart = FPlatformTime::Seconds();
618 Цикл — for (int32 Frame = 0; Frame < BenchmarkFrames; ++Frame)
620   Вызывает RunProcessor(*SpringUpdate, *EntityManager, DeltaTime)
621   Вызывает RunProcessor(*SpringApply, *EntityManager, DeltaTime)
623 Объявляет — const double SpringEnd = FPlatformTime::Seconds();
624 Объявляет — const double SpringTotalMs = (SpringEnd - SpringStart) * 1000.0;
625 Объявляет — const double SpringPerFrameMs = SpringTotalMs / BenchmarkFrames;
628 Объявляет — const double DeltaMs = SpringPerFrameMs - VanillaPerFrameMs;
629 Объявляет — const double Ratio = (VanillaPerFrameMs > 0.0) ? (SpringPerFrameMs / VanillaPerFrameMs) : 0.0;
632 Вызывает UE_LOG(LogTemp, Display, TEXT("=== Movement Benchmark: %d entities, %d frames ==="), EntityCount, BenchmarkFrames)
633 Вызывает UE_LOG(LogTemp, Display, TEXT("Vanilla (UMassApplyMovementProcessor):                          %.4f ms/frame (total: %.2f ms)"), VanillaPerFrameMs, VanillaTotalMs)
634 Вызывает UE_LOG(LogTemp, Display, TEXT("Spring  (USpringUpdateProcessor + USpringApplyMovementProcessor): %.4f ms/frame (total: %.2f ms)"), SpringPerFrameMs, SpringTotalMs)
635 Вызывает UE_LOG(LogTemp, Display, TEXT("Delta: %.4f ms/frame | Ratio: %.2fx"), DeltaMs, Ratio)
639 Объявляет — const FTransformFragment& Transform = EntityManager->GetFragmentDataChecked<FTransformFragment>(VanillaEntities[0]);
640 Объявляет — const FMassVelocityFragment& Velocity = EntityManager->GetFragmentDataChecked<FMassVelocityFragment>(VanillaEntities[0]);
641 Вызывает AITEST_FALSE("Vanilla entity position is not NaN", Transform.GetTransform().GetLocation().ContainsNaN())
642 Вызывает AITEST_TRUE("Vanilla entity velocity is non-zero", Velocity.Value.SizeSquared() > 1.0f)
645 Объявляет — const FTransformFragment& Transform = EntityManager->GetFragmentDataChecked<FTransformFragment>(SpringEntities[0]);
646 Объявляет — const FMassVelocityFragment& Velocity = EntityManager->GetFragmentDataChecked<FMassVelocityFragment>(SpringEntities[0]);
647 Объявляет — const FSpringMovementRuntime& SpringRuntime = EntityManager->GetFragmentDataChecked<FSpringMovementRuntime>(SpringEntities[0]);
648 Вызывает AITEST_FALSE("Spring entity position is not NaN", Transform.GetTransform().GetLocation().ContainsNaN())
649 Вызывает AITEST_TRUE("Spring entity velocity is non-zero", Velocity.Value.SizeSquared() > 1.0f)
650 Вызывает AITEST_TRUE("Spring runtime velocity is non-zero", SpringRuntime.CurrentVelocity.SizeSquared() > 1.0f)
653 Возвращает true
```

<a id="sym-664413"></a>

## UE::Mass::CharacterTrajectory::Tests::FCharacterTrajectoryTest_SpringLODHandling::InstantTest

Plugins/Runtime/MassGameplay/Source/MassGameplayTestSuite/Private/MassCharacterTrajectoryGenerationTest.cpp, строка 663 · function

```
bool UE::Mass::CharacterTrajectory::Tests::FCharacterTrajectoryTest_SpringLODHandling::InstantTest()
```

AST · строки 663–782

```
665 Объявляет — const float DeltaTime = 0.016f;
666 Объявляет — const FSpringMovementSettings SpringSettings = MakeDefaultSpringSettings();
669 Объявляет — TArray<const UScriptStruct*> Fragments;
670 Вызывает Fragments.Add(FTransformFragment::StaticStruct())
671 Вызывает Fragments.Add(FMassDesiredMovementFragment::StaticStruct())
672 Вызывает Fragments.Add(FMassVelocityFragment::StaticStruct())
673 Вызывает Fragments.Add(FSpringMovementRuntime::StaticStruct())
675 Объявляет — FMassArchetypeHandle Archetype = EntityManager->CreateArchetype(Fragments);
676 Объявляет — FMassArchetypeSharedFragmentValues SharedValues;
677 Объявляет — const FConstSharedStruct SpringSettingsShared = EntityManager->GetOrCreateConstSharedFragment(SpringSettings);
678 Вызывает SharedValues.Add(SpringSettingsShared)
679 Вызывает SharedValues.Sort()
681 Объявляет — TArray<FMassEntityHandle> Entities;
682 Вызывает EntityManager->BatchCreateEntities(Archetype, SharedValues, 1, Entities)
683 Объявляет — FMassEntityHandle Entity = Entities[0];
686 Объявляет — FTransformFragment& Transform = EntityManager->GetFragmentDataChecked<FTransformFragment>(Entity);
687 Вызывает Transform.GetMutableTransform().SetTranslation(FVector(100.0f, 200.0f, 0.0f))
688 Вызывает Transform.GetMutableTransform().SetRotation(FQuat::Identity)
690 Объявляет — FMassDesiredMovementFragment& DesiredMovement = EntityManager->GetFragmentDataChecked<FMassDesiredMovementFragment>(Entity);
691 Записывает в DesiredMovement.DesiredVelocity значение FVector(300.0f, 0.0f, 0.0f)
692 Записывает в DesiredMovement.DesiredFacing значение FQuat::Identity
694 Объявляет — FMassVelocityFragment& Velocity = EntityManager->GetFragmentDataChecked<FMassVelocityFragment>(Entity);
695 Записывает в Velocity.Value значение FVector::ZeroVector
697 Объявляет — FSpringMovementRuntime& SpringRuntime = EntityManager->GetFragmentDataChecked<FSpringMovementRuntime>(Entity);
698 Записывает в SpringRuntime.CurrentPosition значение FVector(100.0f, 200.0f, 0.0f)
699 Записывает в SpringRuntime.CurrentVelocity значение FVector::ZeroVector
700 Записывает в SpringRuntime.CurrentAccel значение FVector::ZeroVector
701 Записывает в SpringRuntime.CurrentFacing значение FQuat::Identity
702 Записывает в SpringRuntime.CurrentAngularVelocity значение FVector::ZeroVector
705 Объявляет — USpringUpdateProcessor* SpringUpdate = NewObject<USpringUpdateProcessor>();
706 Вызывает SpringUpdate->CallInitialize(GetTransientPackage(), EntityManager.ToSharedRef())
708 Объявляет — USpringApplyMovementProcessor* SpringApply = NewObject<USpringApplyMovementProcessor>();
709 Вызывает SpringApply->CallInitialize(GetTransientPackage(), EntityManager.ToSharedRef())
712 Вызывает RunProcessor(*SpringUpdate, *EntityManager, DeltaTime)
713 Вызывает RunProcessor(*SpringApply, *EntityManager, DeltaTime)
715 Объявляет — const FVector PositionAfterFirstFrame = EntityManager->GetFragmentDataChecked<FSpringMovementRuntime>(Entity).CurrentPosition;
716 Вызывает AITEST_FALSE("Spring ran: position changed from initial", PositionAfterFirstFrame.Equals(FVector(100.0f, 200.0f, 0.0f), 0.01f))
720 Вызывает EntityManager->AddTagToEntity(Entity, FMassOffLODTag::StaticStruct())
723 Объявляет — FSpringMovementRuntime& RuntimeBeforeSkip = EntityManager->GetFragmentDataChecked<FSpringMovementRuntime>(Entity);
724 Записывает в RuntimeBeforeSkip.CurrentPosition значение FVector(999.0f, 999.0f, 999.0f)
725 Записывает в RuntimeBeforeSkip.CurrentVelocity значение FVector(999.0f, 999.0f, 999.0f)
727 Вызывает RunProcessor(*SpringUpdate, *EntityManager, DeltaTime)
728 Вызывает RunProcessor(*SpringApply, *EntityManager, DeltaTime)
730 Объявляет — const FSpringMovementRuntime& RuntimeAfterSkip = EntityManager->GetFragmentDataChecked<FSpringMovementRuntime>(Entity);
731 Вызывает AITEST_TRUE("Spring skipped: position unchanged while OffLOD", RuntimeAfterSkip.CurrentPosition.Equals(FVector(999.0f, 999.0f, 999.0f), 0.01f))
733 Вызывает AITEST_TRUE("Spring skipped: velocity unchanged while OffLOD", RuntimeAfterSkip.CurrentVelocity.Equals(FVector(999.0f, 999.0f, 999.0f), 0.01f))
738 Объявляет — FTransformFragment& TransformBeforeResync = EntityManager->GetFragmentDataChecked<FTransformFragment>(Entity);
739 Вызывает TransformBeforeResync.GetMutableTransform().SetTranslation(FVector(500.0f, 600.0f, 0.0f))
740 Вызывает TransformBeforeResync.GetMutableTransform().SetRotation(FQuat(FVector::UpVector, PI / 4.0f))
742 Объявляет — FMassVelocityFragment& VelocityBeforeResync = EntityManager->GetFragmentDataChecked<FMassVelocityFragment>(Entity);
743 Записывает в VelocityBeforeResync.Value значение FVector(150.0f, 75.0f, 0.0f)
747 Объявляет — USpringMovementLODResyncObserver* Observer = NewObject<USpringMovementLODResyncObserver>();
749 Объявляет — FMassObserverManager& ObserverManager = EntityManager->GetObserverManager();
750 Вызывает ObserverManager.AddObserverInstance(Observer)
752 Вызывает EntityManager->Defer().RemoveTag<FMassOffLODTag>(Entity)
753 Вызывает EntityManager->FlushCommands()
756 Объявляет — const FSpringMovementRuntime& RuntimeAfterResync = EntityManager->GetFragmentDataChecked<FSpringMovementRuntime>(Entity);
757 Вызывает AITEST_TRUE("Resync: position matches transform", RuntimeAfterResync.CurrentPosition.Equals(FVector(500.0f, 600.0f, 0.0f), 0.01f))
759 Вызывает AITEST_TRUE("Resync: velocity matches velocity fragment", RuntimeAfterResync.CurrentVelocity.Equals(FVector(150.0f, 75.0f, 0.0f), 0.01f))
761 Вызывает AITEST_TRUE("Resync: accel zeroed", RuntimeAfterResync.CurrentAccel.Equals(FVector::ZeroVector, 0.01f))
763 Вызывает AITEST_TRUE("Resync: angular velocity zeroed", RuntimeAfterResync.CurrentAngularVelocity.Equals(FVector::ZeroVector, 0.01f))
765 Вызывает AITEST_TRUE("Resync: facing matches transform rotation", RuntimeAfterResync.CurrentFacing.Equals(FQuat(FVector::UpVector, PI / 4.0f), 0.01f))
769 Объявляет — const FVector PositionBeforeResume = RuntimeAfterResync.CurrentPosition;
771 Вызывает RunProcessor(*SpringUpdate, *EntityManager, DeltaTime)
772 Вызывает RunProcessor(*SpringApply, *EntityManager, DeltaTime)
774 Объявляет — const FSpringMovementRuntime& RuntimeAfterResume = EntityManager->GetFragmentDataChecked<FSpringMovementRuntime>(Entity);
775 Вызывает AITEST_FALSE("Spring resumed: position changed after OffLOD removed", RuntimeAfterResume.CurrentPosition.Equals(PositionBeforeResume, 0.01f))
779 Вызывает ObserverManager.RemoveObserverInstance(Observer)
781 Возвращает true
```

<a id="sym-664414"></a>

## FMassEntityTemplateTest::FEntityTemplateBase::SetUp

Plugins/Runtime/MassGameplay/Source/MassGameplayTestSuite/Private/MassEntityTemplateTest.cpp, строка 21 · function

```
bool FMassEntityTemplateTest::FEntityTemplateBase::SetUp()
```

AST · строки 21–29

```
23 Если (FExecutionTestBase::SetUp())
25   Вызывает TemplateRegistry.Initialize(EntityManager)
26   Возвращает true
28 Возвращает false
```

<a id="sym-664415"></a>

## FMassEntityTemplateTest::FEntityTemplate_Empty::InstantTest

Plugins/Runtime/MassGameplay/Source/MassGameplayTestSuite/Private/MassEntityTemplateTest.cpp, строка 35 · function

```
bool FMassEntityTemplateTest::FEntityTemplate_Empty::InstantTest()
```

AST · строки 35–53

```
37 Объявляет — const FMassEntityTemplateID InitialTemplateID = FMassEntityTemplateIDFactory::Make(FGuid::NewGuid());
38 Объявляет — FMassEntityTemplateData TemplateData;
40 Объявляет — const TSharedRef<FMassEntityTemplate> FinalizedTemplate = TemplateRegistry.FindOrAddTemplate(InitialTemplateID, MoveTemp(TemplateData));
42 Объявляет — const FMassEntityTemplateID TemplateID = FinalizedTemplate->GetTemplateID();
43 Вызывает AITEST_TRUE("Empty template is expected to be registered as a valid template", TemplateID.IsValid())
44 Вызывает AITEST_EQUAL("Empty template's ID is expected to be the same as the input template", TemplateID, InitialTemplateID)
46 Объявляет — const FMassArchetypeHandle& ArchetypeHandle = FinalizedTemplate->GetArchetype();
47 Вызывает AITEST_TRUE("Empty template is expected to produce a valid (if empty) archetype", ArchetypeHandle.IsValid())
49 Объявляет — const FMassArchetypeCompositionDescriptor& ArchetypeDescription = EntityManager->GetArchetypeComposition(ArchetypeHandle);
50 Вызывает AITEST_TRUE("Empty template is expected to produce an empty-composition archetype", ArchetypeDescription.IsEmpty())
52 Возвращает true
```

<a id="sym-664416"></a>

## FMassEntityTemplateTest::FEntityTemplate_Composition::InstantTest

Plugins/Runtime/MassGameplay/Source/MassGameplayTestSuite/Private/MassEntityTemplateTest.cpp, строка 60 · function

```
bool FMassEntityTemplateTest::FEntityTemplate_Composition::InstantTest()
```

AST · строки 60–97

```
62 Объявляет — FMassEntityTemplateData TemplateData;
64 Вызывает TemplateData.AddFragment<FTestFragment_Int>()
65 Вызывает TemplateData.AddFragment<FTestFragment_Float>()
66 Вызывает TemplateData.AddChunkFragment<FTestChunkFragment_Int>()
68 Объявляет — FSharedStruct SharedFragment = EntityManager->GetOrCreateSharedFragment<FTestSharedFragment_Int>(0);
69 Вызывает TemplateData.AddSharedFragment(SharedFragment)
72 Объявляет — FSharedStruct SharedFragment = EntityManager->GetOrCreateSharedFragment<FTestSharedFragment_Float>(1);
73 Вызывает TemplateData.AddSharedFragment(SharedFragment)
75 Вызывает TemplateData.Sort()
77 Объявляет — FMassArchetypeCompositionDescriptor ExpectedComposition;
78 Вызывает ExpectedComposition.Add<FTestFragment_Int>()
79 Вызывает ExpectedComposition.Add<FTestFragment_Float>()
80 Вызывает ExpectedComposition.Add<FTestChunkFragment_Int>()
81 Вызывает ExpectedComposition.Add<FTestSharedFragment_Int>()
82 Вызывает ExpectedComposition.Add<FTestSharedFragment_Float>()
84 Вызывает AITEST_TRUE("The composition should end up being the same regardless of whether the data is added via a template data or a composition descriptor" , ExpectedComposition.IsEquivalent(TemplateData.GetCompositionDescriptor()))
87 Объявляет — const FMassEntityTemplateID TemplateID = FMassEntityTemplateIDFactory::Make(FGuid::NewGuid());
88 Объявляет — const TSharedRef<FMassEntityTemplate> FinalizedTemplate = TemplateRegistry.FindOrAddTemplate(TemplateID, MoveTemp(TemplateData));
90 Объявляет — const FMassArchetypeHandle& ArchetypeHandle = FinalizedTemplate->GetArchetype();
91 Вызывает AITEST_TRUE("Empty template is expected to produce a valid (if empty) archetype", ArchetypeHandle.IsValid())
93 Объявляет — const FMassArchetypeCompositionDescriptor& ArchetypeDescription = EntityManager->GetArchetypeComposition(ArchetypeHandle);
94 Вызывает AITEST_TRUE("Empty template is expected to produce an empty-composition archetype", ArchetypeDescription.IsEquivalent(ExpectedComposition))
96 Возвращает true
```

<a id="sym-664417"></a>

## FMassEntityTemplateTest::FEntityTemplate_Trivial::InstantTest

Plugins/Runtime/MassGameplay/Source/MassGameplayTestSuite/Private/MassEntityTemplateTest.cpp, строка 104 · function

```
bool FMassEntityTemplateTest::FEntityTemplate_Trivial::InstantTest()
```

AST · строки 104–125

```
106 Объявляет — FMassEntityTemplateData EmptyTemplateData;
107 Объявляет — FMassEntityTemplateData TemplateDataA;
108 Объявляет — FMassEntityTemplateData TemplateDataB;
110 Вызывает TemplateDataA.AddFragment<FTestFragment_Int>()
111 Вызывает TemplateDataB.AddFragment<FTestFragment_Int>()
112 Объявляет — const FGuid NonEmptyTemplateGuid = FGuid::NewGuid();
114 Объявляет — const TSharedRef<FMassEntityTemplate> FinalizedEmptyTemplate = TemplateRegistry.FindOrAddTemplate(FMassEntityTemplateIDFactory::Make(FGuid::NewGuid()), MoveTemp(EmptyTemplateData));
115 Объявляет — const TSharedRef<FMassEntityTemplate> FinalizedTemplateA = TemplateRegistry.FindOrAddTemplate(FMassEntityTemplateIDFactory::Make(NonEmptyTemplateGuid), MoveTemp(TemplateDataA));
116 Объявляет — const TSharedRef<FMassEntityTemplate> FinalizedTemplateB = TemplateRegistry.FindOrAddTemplate(FMassEntityTemplateIDFactory::Make(NonEmptyTemplateGuid), MoveTemp(TemplateDataB));
118 Вызывает AITEST_NOT_EQUAL("Non-empty template data should result in a finalized template different from the empty one", FinalizedEmptyTemplate->GetTemplateID(), FinalizedTemplateA->GetTemplateID())
119 Вызывает AITEST_EQUAL("Non-empty template data should result in the very same finalized template", FinalizedTemplateA, FinalizedTemplateB)
121 Объявляет — const FMassArchetypeHandle& ArchetypeHandle = FinalizedTemplateA->GetArchetype();
122 Вызывает AITEST_TRUE("Non-empty template is expected to produce a valid archetype", ArchetypeHandle.IsValid())
124 Возвращает true
```

<a id="sym-664418"></a>

## FMassEntityTemplateTest::FEntityTemplate_Modified::InstantTest

Plugins/Runtime/MassGameplay/Source/MassGameplayTestSuite/Private/MassEntityTemplateTest.cpp, строка 132 · function

```
bool FMassEntityTemplateTest::FEntityTemplate_Modified::InstantTest()
```

AST · строки 132–167

```
134 Объявляет — UScriptStruct* IntFragmentType = FTestFragment_Int::StaticStruct();
135 Объявляет — FMassArchetypeHandle IntsArchetype = EntityManager->CreateArchetype(MakeArrayView(&IntFragmentType, 1));
137 Объявляет — FMassEntityTemplateData OriginalTemplateData;
138 Объявляет — FTestFragment_Int& IntFragment = OriginalTemplateData.AddFragment_GetRef<FTestFragment_Int>();
139 Записывает в IntFragment.Value значение FTestFragment_Int::TestIntValue
141 Объявляет — FMassEntityTemplateData MovedOriginalTemplateData = OriginalTemplateData;
142 Объявляет — const TSharedRef<FMassEntityTemplate> FinalizedOriginalTemplate = TemplateRegistry.FindOrAddTemplate(FMassEntityTemplateIDFactory::Make(FGuid::NewGuid()), MoveTemp(MovedOriginalTemplateData));
144 Объявляет — FMassEntityTemplateData NewTemplateData(*FinalizedOriginalTemplate);
146 Вызывает AITEST_TRUE("Template data created from a finalized template should match the composition of the original data" , NewTemplateData.GetCompositionDescriptor().IsEquivalent(OriginalTemplateData.GetCompositionDescriptor()))
151 Вызывает NewTemplateData.SetTemplateName(TEXT("ModifiedTemplate"))
152 Объявляет — FTestFragment_Int* CopiedFragment = NewTemplateData.GetMutableFragment<FTestFragment_Int>();
153 Вызывает AITEST_NOT_NULL("The fragment instance is expected to be found", CopiedFragment)
154 Вызывает AITEST_EQUAL("The fragment instance is expected to have the same value as the original one", CopiedFragment->Value, IntFragment.Value)
155 Записывает в CopiedFragment->Value значение FTestFragment_Int::TestIntValue + 1
156 Вызывает AITEST_NOT_EQUAL("Modifying the coppied instance of the fragment doesn't affect the original", CopiedFragment->Value, IntFragment.Value)
158 Объявляет — const FMassEntityTemplateID NewTemplateID = FMassEntityTemplateIDFactory::MakeFlavor(FinalizedOriginalTemplate->GetTemplateID(), 1);
159 Объявляет — const TSharedRef<FMassEntityTemplate> FinalizedModifiedTemplate = TemplateRegistry.FindOrAddTemplate(NewTemplateID, MoveTemp(NewTemplateData));
161 Вызывает AITEST_NOT_EQUAL("The original and modified templates should end up resulting in two different templates", FinalizedModifiedTemplate->GetTemplateID(), FinalizedOriginalTemplate->GetTemplateID())
162 Вызывает AITEST_EQUAL("The original and modified templates should still point at the same archetype", FinalizedModifiedTemplate->GetArchetype(), FinalizedOriginalTemplate->GetArchetype())
164 Вызывает AITEST_EQUAL("The resulting archetype should match the IntArchetypeHandle", FinalizedModifiedTemplate->GetArchetype(), IntsArchetype)
166 Возвращает true
```

<a id="sym-664419"></a>

## FMassEntityTemplateTest::FEntityTest_BatchSetMissingFragment::InstantTest

Plugins/Runtime/MassGameplay/Source/MassGameplayTestSuite/Private/MassEntityTemplateTest.cpp, строка 197 · function

```
bool FMassEntityTemplateTest::FEntityTest_BatchSetMissingFragment::InstantTest()
```

AST · строки 197–226

```
199 Вызывает CA_ASSUME(EntityManager)
201 Объявляет — constexpr int32 NumToSpawn = 3;
203 Объявляет — FMassEntityTemplateData TemplateData;
204 Вызывает TemplateData.AddFragment<FTestFragment_Int>()
205 Записывает в TemplateData.AddFragment_GetRef<FTestFragment_Float>().Value значение 3.14f
206 Вызывает TemplateData.Sort()
208 Объявляет — const FMassEntityTemplateID TemplateID = FMassEntityTemplateIDFactory::Make(FGuid::NewGuid());
209 Объявляет — const TSharedRef<FMassEntityTemplate> EntityTemplate = TemplateRegistry.FindOrAddTemplate(TemplateID, MoveTemp(TemplateData));
211 Объявляет — TArray<FMassEntityHandle> CreatedEntities;
212 Объявляет — TSharedRef<FMassEntityManager::FEntityCreationContext> CreationContext = EntityManager->BatchCreateEntities(EntityTemplate->GetArchetype(), EntityTemplate->GetSharedFragmentValues(), NumToSpawn, CreatedEntities);
216 Вызывает EntityManager->BatchChangeFragmentCompositionForEntities(CreationContext->GetEntityCollections(*EntityManager.Get()) , {}, FMassFragmentBitSet(FTestFragment_Float::StaticStruct()))
220 Вызывает MASS_SCOPED_ENSURE_TEST("Attempting to set value of fragment of type", 1)
221 Объявляет — TConstArrayView<FInstancedStruct> FragmentInstances = EntityTemplate->GetInitialFragmentValues();
222 Вызывает EntityManager->BatchSetEntityFragmentValues(CreationContext->GetEntityCollections(*EntityManager.Get()), FragmentInstances)
225 Возвращает true
```

<a id="sym-664420"></a>

## IMassGameplayTestSuiteModule::Get

Plugins/Runtime/MassGameplay/Source/MassGameplayTestSuite/Public/MassGameplayTestSuiteModule.h, строка 24 · function

```
IMassGameplayTestSuiteModule & IMassGameplayTestSuiteModule::Get()
```

Границы Ctags · строки 24–27

```
26 Возвращает FModuleManager::LoadModuleChecked<IMassGameplayTestSuiteModule>("MassGameplayTestSuite")
```

<a id="sym-664421"></a>

## IMassGameplayTestSuiteModule::IsAvailable

Plugins/Runtime/MassGameplay/Source/MassGameplayTestSuite/Public/MassGameplayTestSuiteModule.h, строка 34 · function

```
bool IMassGameplayTestSuiteModule::IsAvailable()
```

AST · строки 34–37

```
36 Возвращает FModuleManager::Get().IsModuleLoaded("MassGameplayTestSuite")
```

<a id="sym-664422"></a>

## UMassLODCollectorProcessor::UMassLODCollectorProcessor

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassLODCollectorProcessor.cpp, строка 12 · function

```
UMassLODCollectorProcessor::UMassLODCollectorProcessor()
```

AST · строки 12–20

```
14 Записывает в bAutoRegisterWithProcessingPhases значение false
16 Записывает в ExecutionFlags значение (int32)EProcessorExecutionFlags::AllNetModes
18 Записывает в ExecutionOrder.ExecuteInGroup значение UE::Mass::ProcessorGroupNames::LODCollector
19 Вызывает ExecutionOrder.ExecuteAfter.Add(UE::Mass::ProcessorGroupNames::SyncWorldToMass)
```

<a id="sym-664423"></a>

## UMassLODCollectorProcessor::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassLODCollectorProcessor.cpp, строка 22 · function

```
void UMassLODCollectorProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 22–57

```
24 Объявляет — FMassEntityQuery BaseQuery(EntityManager);
25 Вызывает BaseQuery.AddTagRequirement<FMassCollectLODViewerInfoTag>(EMassFragmentPresence::All)
26 Вызывает BaseQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadOnly)
27 Вызывает BaseQuery.AddRequirement<FMassViewerInfoFragment>(EMassFragmentAccess::ReadWrite)
28 Вызывает BaseQuery.AddChunkRequirement<FMassSimulationVariableTickChunkFragment>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::Optional)
29 Вызывает BaseQuery.AddChunkRequirement<FMassVisualizationChunkFragment>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::Optional)
30 Вызывает BaseQuery.SetChunkFilter([](const FMassExecutionContext& Context) { return FMassVisualizationChunkFragment::IsChunkHandledThisFrame(Context) || FMassSimulationVariableTickChunkFragment::IsChunkHandledThisFrame(Context); })
36 Записывает в EntityQuery_VisibleRangeAndOnLOD значение BaseQuery
37 Вызывает EntityQuery_VisibleRangeAndOnLOD.AddTagRequirement<FMassVisibilityCulledByDistanceTag>(EMassFragmentPresence::None)
38 Вызывает EntityQuery_VisibleRangeAndOnLOD.AddTagRequirement<FMassOffLODTag>(EMassFragmentPresence::None)
39 Вызывает EntityQuery_VisibleRangeAndOnLOD.RegisterWithProcessor(*this)
41 Записывает в EntityQuery_VisibleRangeOnly значение BaseQuery
42 Вызывает EntityQuery_VisibleRangeOnly.AddTagRequirement<FMassVisibilityCulledByDistanceTag>(EMassFragmentPresence::None)
43 Вызывает EntityQuery_VisibleRangeOnly.AddTagRequirement<FMassOffLODTag>(EMassFragmentPresence::All)
44 Вызывает EntityQuery_VisibleRangeOnly.RegisterWithProcessor(*this)
46 Записывает в EntityQuery_OnLODOnly значение BaseQuery
47 Вызывает EntityQuery_OnLODOnly.AddTagRequirement<FMassVisibilityCulledByDistanceTag>(EMassFragmentPresence::All)
48 Вызывает EntityQuery_OnLODOnly.AddTagRequirement<FMassOffLODTag>(EMassFragmentPresence::None)
49 Вызывает EntityQuery_OnLODOnly.RegisterWithProcessor(*this)
51 Записывает в EntityQuery_NotVisibleRangeAndOffLOD значение BaseQuery
52 Вызывает EntityQuery_NotVisibleRangeAndOffLOD.AddTagRequirement<FMassVisibilityCulledByDistanceTag>(EMassFragmentPresence::All)
53 Вызывает EntityQuery_NotVisibleRangeAndOffLOD.AddTagRequirement<FMassOffLODTag>(EMassFragmentPresence::All)
54 Вызывает EntityQuery_NotVisibleRangeAndOffLOD.RegisterWithProcessor(*this)
56 Вызывает ProcessorRequirements.AddSubsystemRequirement<UMassLODSubsystem>(EMassFragmentAccess::ReadOnly)
```

<a id="sym-664424"></a>

## UMassLODCollectorProcessor::ConfigureQueries::__anone9b198330102

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassLODCollectorProcessor.cpp, строка 31 · function

```
UMassLODCollectorProcessor::ConfigureQueries::__anone9b198330102(const FMassExecutionContext& Context)
```

Лямбда AST · строки 31–34

```
30 Захват лямбды — []
32 Возвращает FMassVisualizationChunkFragment::IsChunkHandledThisFrame(Context) || FMassSimulationVariableTickChunkFragment::IsChunkHandledThisFrame(Context)
```

<a id="sym-664425"></a>

## UMassLODCollectorProcessor::CollectLODForChunk

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassLODCollectorProcessor.cpp, строка 60 · function

```
void UMassLODCollectorProcessor::CollectLODForChunk(FMassExecutionContext & Context)
```

AST · строки 60–66

```
62 Объявляет — TConstArrayView<FTransformFragment> LocationList = Context.GetFragmentView<FTransformFragment>();
63 Объявляет — TArrayView<FMassViewerInfoFragment> ViewerInfoList = Context.GetMutableFragmentView<FMassViewerInfoFragment>();
65 Вызывает Collector.CollectLODInfo<FTransformFragment, FMassViewerInfoFragment, bLocalViewersOnly, true/*bCollectDistanceToFrustum*/>(Context, LocationList, ViewerInfoList)
```

<a id="sym-664426"></a>

## UMassLODCollectorProcessor::ExecuteInternal

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassLODCollectorProcessor.cpp, строка 69 · function

```
void UMassLODCollectorProcessor::ExecuteInternal(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 69–82

```
72 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Close)
73 Вызывает EntityQuery_VisibleRangeAndOnLOD.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { CollectLODForChunk<bLocalViewersOnly>(Context); })
74 Вызывает EntityQuery_VisibleRangeOnly.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { CollectLODForChunk<bLocalViewersOnly>(Context); })
75 Вызывает EntityQuery_OnLODOnly.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { CollectLODForChunk<bLocalViewersOnly>(Context); })
79 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Far)
80 Вызывает EntityQuery_NotVisibleRangeAndOffLOD.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { CollectLODForChunk<bLocalViewersOnly>(Context); })
```

<a id="sym-664427"></a>

## UMassLODCollectorProcessor::ExecuteInternal::__anone9b198330202

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassLODCollectorProcessor.cpp, строка 73 · function

```
UMassLODCollectorProcessor::ExecuteInternal::__anone9b198330202(FMassExecutionContext& Context)
```

Лямбда AST · строки 73–73

```
73 Захват лямбды — [this]
73 Вызывает CollectLODForChunk<bLocalViewersOnly>(Context)
```

<a id="sym-664428"></a>

## UMassLODCollectorProcessor::ExecuteInternal::__anone9b198330302

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassLODCollectorProcessor.cpp, строка 74 · function

```
UMassLODCollectorProcessor::ExecuteInternal::__anone9b198330302(FMassExecutionContext& Context)
```

Лямбда AST · строки 74–74

```
74 Захват лямбды — [this]
74 Вызывает CollectLODForChunk<bLocalViewersOnly>(Context)
```

<a id="sym-664429"></a>

## UMassLODCollectorProcessor::ExecuteInternal::__anone9b198330402

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassLODCollectorProcessor.cpp, строка 75 · function

```
UMassLODCollectorProcessor::ExecuteInternal::__anone9b198330402(FMassExecutionContext& Context)
```

Лямбда AST · строки 75–75

```
75 Захват лямбды — [this]
75 Вызывает CollectLODForChunk<bLocalViewersOnly>(Context)
```

<a id="sym-664430"></a>

## UMassLODCollectorProcessor::ExecuteInternal::__anone9b198330502

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassLODCollectorProcessor.cpp, строка 80 · function

```
UMassLODCollectorProcessor::ExecuteInternal::__anone9b198330502(FMassExecutionContext& Context)
```

Лямбда AST · строки 80–80

```
80 Захват лямбды — [this]
80 Вызывает CollectLODForChunk<bLocalViewersOnly>(Context)
```

<a id="sym-664431"></a>

## UMassLODCollectorProcessor::Execute

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassLODCollectorProcessor.cpp, строка 84 · function

```
void UMassLODCollectorProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 84–101

```
86 Объявляет — const UMassLODSubsystem& LODSubsystem = Context.GetSubsystemChecked<UMassLODSubsystem>();
87 Объявляет — const TArray<FViewerInfo>& Viewers = LODSubsystem.GetViewers();
88 Вызывает Collector.PrepareExecution(Viewers)
90 Объявляет — UWorld* World = EntityManager.GetWorld();
91 Вызывает check(World)
92 Если (World->GetNetMode() != NM_Client)
94   Вызывает ExecuteInternal<false/*bLocalViewersOnly*/>(EntityManager, Context)
96 Иначе
98   Вызывает ExecuteInternal<true/*bLocalViewersOnly*/>(EntityManager, Context)
```

<a id="sym-664432"></a>

## UMassLODDistanceCollectorProcessor::UMassLODDistanceCollectorProcessor

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassLODDistanceCollectorProcessor.cpp, строка 16 · function

```
UMassLODDistanceCollectorProcessor::UMassLODDistanceCollectorProcessor()
```

AST · строки 16–24

```
18 Записывает в bAutoRegisterWithProcessingPhases значение true
20 Записывает в ExecutionFlags значение (int32)EProcessorExecutionFlags::AllNetModes
22 Записывает в ExecutionOrder.ExecuteInGroup значение UE::Mass::ProcessorGroupNames::LODCollector
23 Вызывает ExecutionOrder.ExecuteAfter.Add(UE::Mass::ProcessorGroupNames::SyncWorldToMass)
```

<a id="sym-664433"></a>

## UMassLODDistanceCollectorProcessor::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassLODDistanceCollectorProcessor.cpp, строка 26 · function

```
void UMassLODDistanceCollectorProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 26–61

```
28 Объявляет — FMassEntityQuery BaseQuery(EntityManager);
29 Вызывает BaseQuery.AddTagRequirement<FMassCollectDistanceLODViewerInfoTag>(EMassFragmentPresence::All)
30 Вызывает BaseQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadOnly)
31 Вызывает BaseQuery.AddRequirement<FMassViewerInfoFragment>(EMassFragmentAccess::ReadWrite)
32 Вызывает BaseQuery.AddChunkRequirement<FMassSimulationVariableTickChunkFragment>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::Optional)
33 Вызывает BaseQuery.AddChunkRequirement<FMassVisualizationChunkFragment>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::Optional)
34 Вызывает BaseQuery.SetChunkFilter([](const FMassExecutionContext& Context) { return FMassVisualizationChunkFragment::IsChunkHandledThisFrame(Context) || FMassSimulationVariableTickChunkFragment::IsChunkHandledThisFrame(Context); })
40 Записывает в EntityQuery_RelevantRangeAndOnLOD значение BaseQuery
41 Вызывает EntityQuery_RelevantRangeAndOnLOD.AddTagRequirement<FMassVisibilityCulledByDistanceTag>(EMassFragmentPresence::None)
42 Вызывает EntityQuery_RelevantRangeAndOnLOD.AddTagRequirement<FMassOffLODTag>(EMassFragmentPresence::None)
43 Вызывает EntityQuery_RelevantRangeAndOnLOD.RegisterWithProcessor(*this)
45 Записывает в EntityQuery_RelevantRangeOnly значение BaseQuery
46 Вызывает EntityQuery_RelevantRangeOnly.AddTagRequirement<FMassVisibilityCulledByDistanceTag>(EMassFragmentPresence::None)
47 Вызывает EntityQuery_RelevantRangeOnly.AddTagRequirement<FMassOffLODTag>(EMassFragmentPresence::All)
48 Вызывает EntityQuery_RelevantRangeOnly.RegisterWithProcessor(*this)
50 Записывает в EntityQuery_OnLODOnly значение BaseQuery
51 Вызывает EntityQuery_OnLODOnly.AddTagRequirement<FMassVisibilityCulledByDistanceTag>(EMassFragmentPresence::All)
52 Вызывает EntityQuery_OnLODOnly.AddTagRequirement<FMassOffLODTag>(EMassFragmentPresence::None)
53 Вызывает EntityQuery_OnLODOnly.RegisterWithProcessor(*this)
55 Записывает в EntityQuery_NotRelevantRangeAndOffLOD значение BaseQuery
56 Вызывает EntityQuery_NotRelevantRangeAndOffLOD.AddTagRequirement<FMassVisibilityCulledByDistanceTag>(EMassFragmentPresence::All)
57 Вызывает EntityQuery_NotRelevantRangeAndOffLOD.AddTagRequirement<FMassOffLODTag>(EMassFragmentPresence::All)
58 Вызывает EntityQuery_NotRelevantRangeAndOffLOD.RegisterWithProcessor(*this)
60 Вызывает ProcessorRequirements.AddSubsystemRequirement<UMassLODSubsystem>(EMassFragmentAccess::ReadOnly)
```

<a id="sym-664434"></a>

## UMassLODDistanceCollectorProcessor::ConfigureQueries::__anon0ecf78fe0102

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassLODDistanceCollectorProcessor.cpp, строка 35 · function

```
UMassLODDistanceCollectorProcessor::ConfigureQueries::__anon0ecf78fe0102(const FMassExecutionContext& Context)
```

Лямбда AST · строки 35–38

```
34 Захват лямбды — []
36 Возвращает FMassVisualizationChunkFragment::IsChunkHandledThisFrame(Context) || FMassSimulationVariableTickChunkFragment::IsChunkHandledThisFrame(Context)
```

<a id="sym-664435"></a>

## UMassLODDistanceCollectorProcessor::CollectLODForChunk

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassLODDistanceCollectorProcessor.cpp, строка 64 · function

```
void UMassLODDistanceCollectorProcessor::CollectLODForChunk(FMassExecutionContext & Context)
```

AST · строки 64–70

```
66 Объявляет — TConstArrayView<FTransformFragment> LocationList = Context.GetFragmentView<FTransformFragment>();
67 Объявляет — TArrayView<FMassViewerInfoFragment> ViewerInfoList = Context.GetMutableFragmentView<FMassViewerInfoFragment>();
69 Вызывает Collector.CollectLODInfo<FTransformFragment, FMassViewerInfoFragment, bLocalViewersOnly, false/*bCollectDistanceToFrustum*/>(Context, LocationList, ViewerInfoList)
```

<a id="sym-664436"></a>

## UMassLODDistanceCollectorProcessor::ExecuteInternal

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassLODDistanceCollectorProcessor.cpp, строка 73 · function

```
void UMassLODDistanceCollectorProcessor::ExecuteInternal(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 73–95

```
76 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(LODDistanceCollector_Close)
78 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(LODDistanceCollector_Close_RelevantRangeAndOnLOD)
79 Вызывает EntityQuery_RelevantRangeAndOnLOD.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { CollectLODForChunk<bLocalViewersOnly>(Context); })
82 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(LODDistanceCollector_Close_OnLODOnly)
83 Вызывает EntityQuery_RelevantRangeOnly.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { CollectLODForChunk<bLocalViewersOnly>(Context); })
86 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(LODDistanceCollector_Close_OnLODOnly)
87 Вызывает EntityQuery_OnLODOnly.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { CollectLODForChunk<bLocalViewersOnly>(Context); })
92 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(LODDistanceCollector_Far)
93 Вызывает EntityQuery_NotRelevantRangeAndOffLOD.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { CollectLODForChunk<bLocalViewersOnly>(Context); })
```

<a id="sym-664437"></a>

## UMassLODDistanceCollectorProcessor::ExecuteInternal::__anon0ecf78fe0202

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassLODDistanceCollectorProcessor.cpp, строка 79 · function

```
UMassLODDistanceCollectorProcessor::ExecuteInternal::__anon0ecf78fe0202(FMassExecutionContext& Context)
```

Лямбда AST · строки 79–79

```
79 Захват лямбды — [this]
79 Вызывает CollectLODForChunk<bLocalViewersOnly>(Context)
```

<a id="sym-664438"></a>

## UMassLODDistanceCollectorProcessor::ExecuteInternal::__anon0ecf78fe0302

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassLODDistanceCollectorProcessor.cpp, строка 83 · function

```
UMassLODDistanceCollectorProcessor::ExecuteInternal::__anon0ecf78fe0302(FMassExecutionContext& Context)
```

Лямбда AST · строки 83–83

```
83 Захват лямбды — [this]
83 Вызывает CollectLODForChunk<bLocalViewersOnly>(Context)
```

<a id="sym-664439"></a>

## UMassLODDistanceCollectorProcessor::ExecuteInternal::__anon0ecf78fe0402

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassLODDistanceCollectorProcessor.cpp, строка 87 · function

```
UMassLODDistanceCollectorProcessor::ExecuteInternal::__anon0ecf78fe0402(FMassExecutionContext& Context)
```

Лямбда AST · строки 87–87

```
87 Захват лямбды — [this]
87 Вызывает CollectLODForChunk<bLocalViewersOnly>(Context)
```

<a id="sym-664440"></a>

## UMassLODDistanceCollectorProcessor::ExecuteInternal::__anon0ecf78fe0502

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassLODDistanceCollectorProcessor.cpp, строка 93 · function

```
UMassLODDistanceCollectorProcessor::ExecuteInternal::__anon0ecf78fe0502(FMassExecutionContext& Context)
```

Лямбда AST · строки 93–93

```
93 Захват лямбды — [this]
93 Вызывает CollectLODForChunk<bLocalViewersOnly>(Context)
```

<a id="sym-664441"></a>

## UMassLODDistanceCollectorProcessor::Execute

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassLODDistanceCollectorProcessor.cpp, строка 97 · function

```
void UMassLODDistanceCollectorProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 97–113

```
99 Объявляет — const UMassLODSubsystem& LODSubsystem = Context.GetSubsystemChecked<UMassLODSubsystem>();
100 Объявляет — const TArray<FViewerInfo>& Viewers = LODSubsystem.GetViewers();
101 Вызывает Collector.PrepareExecution(Viewers)
103 Объявляет — UWorld* World = EntityManager.GetWorld();
104 Вызывает check(World)
105 Если (World->GetNetMode() != NM_Client)
107   Вызывает ExecuteInternal<false/*bLocalViewersOnly*/>(EntityManager, Context)
109 Иначе
111   Вызывает ExecuteInternal<true/*bLocalViewersOnly*/>(EntityManager, Context)
```

<a id="sym-664442"></a>

## FMassLODBaseLogic::CacheViewerInformation

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassLODLogic.cpp, строка 7 · function

```
void FMassLODBaseLogic::CacheViewerInformation(TConstArrayView<FViewerInfo> ViewerInfos)
```

AST · строки 7–51

```
9 Если (Viewers.Num() < ViewerInfos.Num())
11   Вызывает Viewers.AddDefaulted(ViewerInfos.Num() - Viewers.Num())
15 Цикл — for (int ViewerIdx = 0; ViewerIdx < Viewers.Num(); ++ViewerIdx)
17   Объявляет — const FViewerInfo& Viewer = ViewerInfos.IsValidIndex(ViewerIdx) ? ViewerInfos[ViewerIdx] : FViewerInfo();
18   Объявляет — const FMassViewerHandle ViewerHandle = Viewer.bEnabled ? Viewer.Handle : FMassViewerHandle();
21   Объявляет — FViewerLODInfo& ViewerLOD = Viewers[ViewerIdx];
22   Записывает в ViewerLOD.bClearData значение Viewers[ViewerIdx].Handle != ViewerHandle
23   Записывает в ViewerLOD.Handle значение ViewerHandle
24   Записывает в ViewerLOD.bLocal значение Viewer.IsLocal()
26   Если (ViewerHandle.IsValid())
28     Записывает в ViewerLOD.Location значение Viewer.Location
29     Записывает в ViewerLOD.Direction значение Viewer.Rotation.Vector()
31     Если (bBuildFrustumData)
33       Объявляет — const float HalfHorizontalFOVAngle = Viewer.FOV * 0.5f;
34       Объявляет — const float HalfVerticalFOVAngle = FMath::RadiansToDegrees(FMath::Atan(FMath::Tan(FMath::DegreesToRadians(HalfHorizontalFOVAngle)) / Viewer.AspectRatio));
36       Объявляет — const FVector RightPlaneNormal = Viewer.Rotation.RotateVector(FRotator(0.0f, HalfHorizontalFOVAngle, 0.0f).RotateVector(FVector::RightVector));
37       Объявляет — const FVector LeftPlaneNormal = Viewer.Rotation.RotateVector(FRotator(0.0f, -HalfHorizontalFOVAngle, 0.0f).RotateVector(FVector::LeftVector));
38       Объявляет — const FVector TopPlaneNormal = Viewer.Rotation.RotateVector(FRotator(HalfVerticalFOVAngle, 0.0f, 0.0f).RotateVector(FVector::UpVector));
39       Объявляет — const FVector BottomPlaneNormal = Viewer.Rotation.RotateVector(FRotator(-HalfVerticalFOVAngle, 0.0f, 0.0f).RotateVector(FVector::DownVector));
41       Объявляет — TArray<FPlane, TInlineAllocator<6>> Planes;
42       Вызывает Planes.Emplace(ViewerLOD.Location, RightPlaneNormal)
43       Вызывает Planes.Emplace(ViewerLOD.Location, LeftPlaneNormal)
44       Вызывает Planes.Emplace(ViewerLOD.Location, TopPlaneNormal)
45       Вызывает Planes.Emplace(ViewerLOD.Location, BottomPlaneNormal)
47       Записывает в ViewerLOD.Frustum значение FConvexVolume(Planes)
```

<a id="sym-664443"></a>

## FMassLODModule::StartupModule

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassLODModule.cpp, строка 11 · prototype

```
void FMassLODModule::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-664444"></a>

## FMassLODModule::ShutdownModule

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassLODModule.cpp, строка 12 · prototype

```
void FMassLODModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0665.md#sym-664446)

<a id="sym-664445"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassLODModule.cpp, строка 15 · function

```
IMPLEMENT_MODULE(FMassLODModule,MassLOD)
```

Границы Ctags · строки 15–22

```
20 Пустое тело функции.
```

<a id="sym-664446"></a>

## FMassLODModule::ShutdownModule

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassLODModule.cpp, строка 25 · function

```
void FMassLODModule::ShutdownModule()
```

AST · строки 25–29

```
26 Пустое тело функции.
```

<a id="sym-664447"></a>

## UE::MassLOD::Debug::GetSubsystemAndBoolArgument

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassLODSubsystem.cpp, строка 56 · function

```
bool UE::MassLOD::Debug::GetSubsystemAndBoolArgument(const TArray<FString> & Args,UWorld * World,UMassLODSubsystem * & OutMassLODSubsystem,bool & bOutBool)
```

AST · строки 56–84

```
58 Если (!World)
60   Вызывает UE_LOGF(LogConsoleResponse, Display, "Error: invalid world")
61   Возвращает false
64 Записывает в OutMassLODSubsystem значение World->GetSubsystem<UMassLODSubsystem>()
65 Если (OutMassLODSubsystem == nullptr)
67   Вызывает UE_LOGF(LogConsoleResponse, Display, "Error: Unable to fetch MassLODSubsystem instance")
68   Возвращает false
71 Если (Args.Num() < 1)
73   Вызывает UE_LOGF(LogConsoleResponse, Display, "Error: Expecting 1 parameter")
74   Возвращает false
77 Если (!LexTryParseString<bool>(bOutBool, *Args[0]))
79   Вызывает UE_LOGF(LogConsoleResponse, Display, "Error: parameter must be an integer or a boolean")
80   Возвращает false
83 Возвращает true
```

<a id="sym-664448"></a>

## UE::MassLOD::Debug::__anon6e82521b0202

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassLODSubsystem.cpp, строка 90 · function

```
UE::MassLOD::Debug::__anon6e82521b0202(const TArray<FString>& Args, UWorld* World, FOutputDevice& Ar)
```

Лямбда AST · строки 90–98

```
89 Захват лямбды — []
91 Объявляет — UMassLODSubsystem* MassLODSubsystem = nullptr;
92 Объявляет — bool bNewValue = false;
94 Если (GetSubsystemAndBoolArgument(Args, World, MassLODSubsystem, bNewValue))
96   Вызывает MassLODSubsystem->DebugSetUsePlayerPawnLocationInsteadOfCamera(bNewValue)
```

<a id="sym-664449"></a>

## UE::MassLOD::Debug::__anon6e82521b0302

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassLODSubsystem.cpp, строка 104 · function

```
UE::MassLOD::Debug::__anon6e82521b0302(const TArray<FString>& Args, UWorld* World, FOutputDevice& Ar)
```

Лямбда AST · строки 104–112

```
103 Захват лямбды — []
105 Объявляет — UMassLODSubsystem* MassLODSubsystem = nullptr;
106 Объявляет — bool bNewValue = false;
108 Если (GetSubsystemAndBoolArgument(Args, World, MassLODSubsystem, bNewValue))
110   Вызывает MassLODSubsystem->DebugSetGatherPlayers(bNewValue)
```

<a id="sym-664450"></a>

## UMassLODSubsystem::Initialize

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassLODSubsystem.cpp, строка 120 · function

```
void UMassLODSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 120–138

```
122 Вызывает Collection.InitializeDependency(UMassSimulationSubsystem::StaticClass())
124 Вызывает Super::Initialize(Collection)
126 Если (UWorld* World = GetWorld())
128   Объявляет — UMassSimulationSubsystem* SimSystem = World->GetSubsystem<UMassSimulationSubsystem>();
129   Вызывает check(SimSystem)
130   Вызывает SimSystem->GetOnProcessingPhaseStarted(EMassProcessingPhase::PrePhysics).AddUObject(this, &UMassLODSubsystem::OnPrePhysicsPhaseStarted)
131   Ветка препроцессора — #if WITH_EDITOR
132     Записывает в bIgnorePlayerControllersDueToSimulation значение (GEditor && GEditor->IsSimulateInEditorInProgress())
133     Записывает в bUseEditorLevelViewports значение bIgnorePlayerControllersDueToSimulation || (GIsEditor && World->WorldType == EWorldType::Editor)
137 Вызывает SynchronizeViewers()
```

<a id="sym-664451"></a>

## UMassLODSubsystem::OnPrePhysicsPhaseStarted

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassLODSubsystem.cpp, строка 140 · function

```
void UMassLODSubsystem::OnPrePhysicsPhaseStarted(float DeltaTime)
```

Передаёт управление SynchronizeViewers без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 140–143

```
142 Вызывает SynchronizeViewers()
```

<a id="sym-664452"></a>

## UMassLODSubsystem::Deinitialize

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassLODSubsystem.cpp, строка 145 · function

```
void UMassLODSubsystem::Deinitialize()
```

AST · строки 145–166

```
148 Перебор — for (FViewerInfo& ViewerInfo : Viewers)
150   Если (ViewerInfo.Handle.IsValid())
153     Вызывает RemoveViewer(ViewerInfo.Handle)
157 Если (UWorld* World = GetWorld())
159   Если (UMassSimulationSubsystem* SimSystem = World->GetSubsystem<UMassSimulationSubsystem>())
161     Вызывает SimSystem->GetOnProcessingPhaseStarted(EMassProcessingPhase::PrePhysics).RemoveAll(this)
165 Вызывает Super::Deinitialize()
```

<a id="sym-664453"></a>

## UMassLODSubsystem::GetValidViewerIdx

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassLODSubsystem.cpp, строка 168 · function

```
int32 UMassLODSubsystem::GetValidViewerIdx(const FMassViewerHandle & ViewerHandle) const
```

AST · строки 168–184

```
171 Если (!ViewerHandle.IsValid())
173   Возвращает INDEX_NONE
177 Объявляет — const int32 ViewerIdx = ViewerHandle.GetIndex();
178 Если (ViewerIdx >= Viewers.Num() || ViewerHandle != Viewers[ViewerIdx].Handle)
180   Возвращает INDEX_NONE
183 Возвращает ViewerIdx
```

<a id="sym-664454"></a>

## UMassLODSubsystem::GetSynchronizedViewers

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassLODSubsystem.cpp, строка 186 · function

```
const TArray<FViewerInfo> & UMassLODSubsystem::GetSynchronizedViewers()
```

Границы Ctags · строки 186–191

```
188 Вызывает SynchronizeViewers()
190 Возвращает Viewers
```

<a id="sym-664455"></a>

## UMassLODSubsystem::GetViewerHandleFromActor

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassLODSubsystem.cpp, строка 193 · function

```
FMassViewerHandle UMassLODSubsystem::GetViewerHandleFromActor(const AActor & Actor) const
```

AST · строки 193–197

```
195 Объявляет — const FMassViewerHandle* Handle = ViewerMap.Find(GetTypeHash(Actor.GetFName()));
196 Возвращает Handle ? *Handle : FMassViewerHandle()
```

<a id="sym-664456"></a>

## UMassLODSubsystem::GetViewerHandleFromStreamingSource

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassLODSubsystem.cpp, строка 200 · function

```
FMassViewerHandle UMassLODSubsystem::GetViewerHandleFromStreamingSource(const FName StreamingSourceName) const
```

AST · строки 200–204

```
202 Объявляет — const FMassViewerHandle* Handle = ViewerMap.Find(GetTypeHash(StreamingSourceName));
203 Возвращает Handle ? *Handle : FMassViewerHandle()
```

<a id="sym-664457"></a>

## UMassLODSubsystem::GetPlayerControllerFromViewerHandle

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassLODSubsystem.cpp, строка 206 · function

```
APlayerController * UMassLODSubsystem::GetPlayerControllerFromViewerHandle(const FMassViewerHandle & ViewerHandle) const
```

AST · строки 206–210

```
208 Объявляет — const int32 ViewerIdx = GetValidViewerIdx(ViewerHandle);
209 Возвращает ViewerIdx != INDEX_NONE ? Viewers[ViewerIdx].GetPlayerController() : nullptr
```

<a id="sym-664458"></a>

## UMassLODSubsystem::SynchronizeViewers

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassLODSubsystem.cpp, строка 212 · function

```
void UMassLODSubsystem::SynchronizeViewers()
```

AST с фрагментами · строки 212–431

```
214 Если (LastSynchronizedFrame == GFrameCounter)
216   Завершает вызов без значения
218 Записывает в LastSynchronizedFrame значение GFrameCounter
220 Объявляет — bool bNeedShrinking = false;
222 Объявляет — const UWorld* World = GetWorld();
223 Объявляет — UWorldPartition* WorldPartition = World ? World->GetWorldPartition() : nullptr;
224 Объявляет — const TArray<FWorldPartitionStreamingSource>& StreamingSources = WorldPartition ? WorldPartition->GetStreamingSources() : TArray<FWorldPartitionStreamingSource>();
227 Объявляет — TMap<uint32, FMassViewerHandle> LocalViewerMap;
228 Цикл — for (int32 ViewerIdx = 0; ViewerIdx < Viewers.Num(); ++ViewerIdx)
230   Объявляет — FViewerInfo& ViewerInfo = Viewers[ViewerIdx];
231   Если (!ViewerInfo.Handle.IsValid())
233     Вызывает check(ViewerFreeIndices.Find(ViewerIdx) != INDEX_NONE)
234     Переходит к следующей итерации — continue;
237   Объявляет — APlayerController* ViewerAsPlayerController = ViewerInfo.GetPlayerController();
238   Если (ViewerAsPlayerController != nullptr #if WITH_EDITOR && bIgnorePlayerControllersDueToSimulation == false #endif // WITH_EDITOR )
244     Вызывает LocalViewerMap.Add(GetTypeHash(ViewerAsPlayerController->GetFName()), ViewerInfo.Handle)
246   Иначе
246     Если (!ViewerInfo.StreamingSourceName.IsNone() && StreamingSources.FindByPredicate([&ViewerInfo](const FWorldPartitionStreamingSource& Source){ return Source.Name == ViewerInfo.StreamingSourceName; }) != nullptr)
248       Вызывает LocalViewerMap.Add(GetTypeHash(ViewerInfo.StreamingSourceName), ViewerInfo.Handle)
250   Ветка препроцессора — #if WITH_EDITOR
251     Объявляет — else if (bUseEditorLevelViewports && ViewerInfo.EditorViewportClientIndex != INDEX_NONE && GEditor && GEditor->GetLevelViewportClients().IsValidIndex(ViewerInfo.EditorViewportClientIndex) && GEditor->GetLevelViewportClients()[ViewerInfo.EditorViewportClientIndex])
256     Объявляет — const int32 HashValue = GetTypeHash(GEditor->GetLevelViewportClients()[ViewerInfo.EditorViewportClientIndex]);
257     Вызывает LocalViewerMap.Add(HashValue, ViewerInfo.Handle)
260   Операция — else { // Safe to remove while iterating as it is a sparse array with a free list RemoveViewer(ViewerInfo.Handle)
264   Обновляет bNeedShrinking операцией |= с ViewerIdx == Viewers.Num() - 1
```

<a id="sym-664459"></a>

## UMassLODSubsystem::SynchronizeViewers::__anon6e82521b0402

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassLODSubsystem.cpp, строка 246 · function

```
UMassLODSubsystem::SynchronizeViewers::__anon6e82521b0402(const FWorldPartitionStreamingSource& Source)
```

Лямбда AST · строки 246–246

```
246 Захват лямбды — [&ViewerInfo]
246 Возвращает Source.Name == ViewerInfo.StreamingSourceName
```

<a id="sym-664460"></a>

## UMassLODSubsystem::SynchronizeViewers::__anon6e82521b0502

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassLODSubsystem.cpp, строка 421 · function

```
UMassLODSubsystem::SynchronizeViewers::__anon6e82521b0502(const FWorldPartitionStreamingSource& Source)
```

Лямбда AST · строки 421–421

```
421 Захват лямбды — [&ViewerInfo]
421 Возвращает Source.Name == ViewerInfo.StreamingSourceName
```

<a id="sym-664461"></a>

## UMassLODSubsystem::AddPlayerViewer

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassLODSubsystem.cpp, строка 433 · function

```
void UMassLODSubsystem::AddPlayerViewer(APlayerController & PlayerController)
```

AST с фрагментами · строки 433–489

```
435 Ветка препроцессора — #if WITH_EDITOR
436   Если (bIgnorePlayerControllersDueToSimulation)
438     Завершает вызов без значения
443 Если (UE::MassLOD::Tweakables::bLODSubsystemIncludeAllPlayerControllers == false && PlayerController.GetPawn() == nullptr && (bool(PlayerController.PlayerCameraManager) == false || PlayerController.PlayerCameraManager->GetLastFrameCameraCacheTime() == 0.f) )
449   Завершает вызов без значения
452 Объявляет — const int32 HashValue = GetTypeHash(PlayerController.GetFName());
454 Объявляет — FMassViewerHandle& ViewerHandle = ViewerMap.FindOrAdd(HashValue, FMassViewerHandle());
455 Если (ViewerHandle.IsValid())
458   Объявляет — const int32 ViewerHandleIdx = GetValidViewerIdx(ViewerHandle);
459   Вызывает check(ViewerHandleIdx != INDEX_NONE)
461   Объявляет — FViewerInfo& ViewerInfo = Viewers[ViewerHandleIdx];
462   Вызывает check(ViewerInfo.ActorViewer == nullptr)
463   Записывает в ViewerInfo.ActorViewer значение &PlayerController
465 Иначе
468   Ветка препроцессора — #if UE_ALLOW_DEBUG_REPLICATION_DUPLICATE_VIEWERS_PER_CONTROLLER
471     Цикл — for (int Idx = 0; Idx < UE::MassLOD::DebugNumberViewersPerController; ++Idx)
471       Операция — 
474   Объявляет — const bool bAddNew = ViewerFreeIndices.Num() == 0;
475   Объявляет — const int NewIdx = bAddNew ? Viewers.Num() : ViewerFreeIndices.Pop();
476   Объявляет — FViewerInfo& NewViewerInfo = bAddNew ? Viewers.AddDefaulted_GetRef() : Viewers[NewIdx];
477   Записывает в NewViewerInfo.ActorViewer значение &PlayerController
478   Записывает в NewViewerInfo.Handle.Index значение NewIdx
479   Записывает в NewViewerInfo.Handle.SerialNumber значение GetNextViewerSerialNumber()
480   Записывает в NewViewerInfo.HashValue значение HashValue
482   Записывает в ViewerHandle значение NewViewerInfo.Handle
484   Вызывает OnViewerAddedDelegate.Broadcast(NewViewerInfo)
488 Вызывает PlayerController.OnEndPlay.AddUniqueDynamic(this, &UMassLODSubsystem::OnPlayerControllerEndPlay)
```

<a id="sym-664462"></a>

## UMassLODSubsystem::AddStreamingSourceViewer

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassLODSubsystem.cpp, строка 491 · function

```
void UMassLODSubsystem::AddStreamingSourceViewer(const FName StreamingSourceName)
```

AST · строки 491–511

```
493 Объявляет — const int32 HashValue = GetTypeHash(StreamingSourceName);
495 Объявляет — FMassViewerHandle& ViewerHandle = ViewerMap.FindOrAdd(HashValue, FMassViewerHandle());
497 Если (ViewerHandle.IsValid() == false)
499   Объявляет — const bool bAddNew = ViewerFreeIndices.Num() == 0;
500   Объявляет — const int NewIdx = bAddNew ? Viewers.Num() : ViewerFreeIndices.Pop();
501   Объявляет — FViewerInfo& NewViewerInfo = bAddNew ? Viewers.AddDefaulted_GetRef() : Viewers[NewIdx];
502   Записывает в NewViewerInfo.StreamingSourceName значение StreamingSourceName
503   Записывает в NewViewerInfo.Handle.Index значение NewIdx
504   Записывает в NewViewerInfo.Handle.SerialNumber значение GetNextViewerSerialNumber()
505   Записывает в NewViewerInfo.HashValue значение HashValue
507   Записывает в ViewerHandle значение NewViewerInfo.Handle
509   Вызывает OnViewerAddedDelegate.Broadcast(NewViewerInfo)
```

<a id="sym-664463"></a>

## UMassLODSubsystem::AddActorViewer

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassLODSubsystem.cpp, строка 513 · function

```
void UMassLODSubsystem::AddActorViewer(AActor & ActorViewer)
```

AST · строки 513–543

```
516 Объявляет — const int32 HashValue = GetTypeHash(ActorViewer.GetFName());
518 Объявляет — FMassViewerHandle& ViewerHandle = ViewerMap.FindOrAdd(HashValue, FMassViewerHandle());
519 Если (ViewerHandle.IsValid())
522   Объявляет — const int32 ViewerHandleIdx = GetValidViewerIdx(ViewerHandle);
523   Вызывает check(ViewerHandleIdx != INDEX_NONE)
525   Объявляет — FViewerInfo& ViewerInfo = Viewers[ViewerHandleIdx];
526   Записывает в ViewerInfo.ActorViewer значение &ActorViewer
528 Иначе
531   Объявляет — const bool bAddNew = ViewerFreeIndices.Num() == 0;
532   Объявляет — const int NewIdx = bAddNew ? Viewers.Num() : ViewerFreeIndices.Pop();
534   Объявляет — FViewerInfo& NewViewerInfo = bAddNew ? Viewers.AddDefaulted_GetRef() : Viewers[NewIdx];
535   Записывает в NewViewerInfo.ActorViewer значение &ActorViewer
536   Записывает в NewViewerInfo.Handle.Index значение NewIdx
537   Записывает в NewViewerInfo.Handle.SerialNumber значение GetNextViewerSerialNumber()
538   Записывает в NewViewerInfo.HashValue значение HashValue
539   Записывает в ViewerHandle значение NewViewerInfo.Handle
541   Вызывает OnViewerAddedDelegate.Broadcast(NewViewerInfo)
```

<a id="sym-664464"></a>

## UMassLODSubsystem::AddEditorViewer

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassLODSubsystem.cpp, строка 546 · function

```
void UMassLODSubsystem::AddEditorViewer(const int32 HashValue,const int32 ClientIndex)
```

AST · строки 546–573

```
548 Операция — using ClientIndexType = decltype(FViewerInfo::EditorViewportClientIndex);
549 Если (!ensureMsgf(ClientIndex >= std::numeric_limits<ClientIndexType>::min() && ClientIndex <= std::numeric_limits<ClientIndexType>::max() , TEXT("Editor viewport client index %d does not fit in storage type (range %d..%d); skipping LOD viewer registration.") , ClientIndex, int32(std::numeric_limits<ClientIndexType>::min()), int32(std::numeric_limits<ClientIndexType>::max())))
553   Завершает вызов без значения
556 Объявляет — FMassViewerHandle& ViewerHandle = ViewerMap.FindOrAdd(HashValue, FMassViewerHandle());
558 Если (ViewerHandle.IsValid() == false)
560   Объявляет — const bool bAddNew = ViewerFreeIndices.Num() == 0;
561   Объявляет — const int NewIdx = bAddNew ? Viewers.Num() : ViewerFreeIndices.Pop();
562   Объявляет — FViewerInfo& NewViewerInfo = bAddNew ? Viewers.AddDefaulted_GetRef() : Viewers[NewIdx];
564   Записывает в NewViewerInfo.EditorViewportClientIndex значение static_cast<ClientIndexType>(ClientIndex)
565   Записывает в NewViewerInfo.Handle.Index значение NewIdx
566   Записывает в NewViewerInfo.Handle.SerialNumber значение GetNextViewerSerialNumber()
567   Записывает в NewViewerInfo.HashValue значение HashValue
569   Записывает в ViewerHandle значение NewViewerInfo.Handle
571   Вызывает OnViewerAddedDelegate.Broadcast(NewViewerInfo)
```

<a id="sym-664465"></a>

## UMassLODSubsystem::RemoveViewer

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassLODSubsystem.cpp, строка 576 · function

```
void UMassLODSubsystem::RemoveViewer(const FMassViewerHandle & ViewerHandle)
```

AST · строки 576–599

```
578 Ветка препроцессора — #if UE_ALLOW_DEBUG_REPLICATION_DUPLICATE_VIEWERS_PER_CONTROLLER
580   Объявляет — const int32 ViewerHandleIdx = GetValidViewerIdx(ViewerHandle);
581   Вызывает check(ViewerHandleIdx != INDEX_NONE)
584   Цикл — for (int32 ViewerIdx = 0; ViewerIdx < Viewers.Num(); ++ViewerIdx)
586     Объявляет — FViewerInfo& ViewerInfo = Viewers[ViewerIdx];
588     Если (ViewerInfo.PlayerController == Viewers[ViewerHandleIdx].PlayerController)
590       Вызывает RemoveViewerInternal(ViewerInfo.Handle)
594   Ветка препроцессора — #else
596     Вызывает RemoveViewerInternal(ViewerHandle)
```

<a id="sym-664466"></a>

## UMassLODSubsystem::RemoveViewerInternal

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassLODSubsystem.cpp, строка 601 · function

```
void UMassLODSubsystem::RemoveViewerInternal(const FMassViewerHandle & ViewerHandle)
```

AST · строки 601–618

```
603 Объявляет — const int32 ViewerIdx = GetValidViewerIdx(ViewerHandle);
604 Вызывает check(ViewerIdx != INDEX_NONE)
605 Объявляет — FViewerInfo& ViewerInfo = Viewers[ViewerIdx];
607 Вызывает OnViewerRemovedDelegate.Broadcast(ViewerInfo)
609 Если (APlayerController* ViewerAsPlayerController = ViewerInfo.GetPlayerController())
611   Вызывает ViewerAsPlayerController->OnEndPlay.RemoveDynamic(this, &UMassLODSubsystem::OnPlayerControllerEndPlay)
614 Вызывает ViewerMap.Remove(ViewerInfo.HashValue)
616 Вызывает ViewerInfo.Reset()
617 Вызывает ViewerFreeIndices.Push(ViewerIdx)
```

<a id="sym-664467"></a>

## UMassLODSubsystem::OnPlayerControllerEndPlay

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassLODSubsystem.cpp, строка 620 · function

```
void UMassLODSubsystem::OnPlayerControllerEndPlay(AActor * Actor,EEndPlayReason::Type EndPlayReason)
```

AST · строки 620–631

```
622 Объявляет — APlayerController* PlayerController = Cast<APlayerController>(Actor);
623 Если (ensure(PlayerController))
625   Объявляет — const FMassViewerHandle ViewerHandle = GetViewerHandleFromActor(*PlayerController);
626   Если (ensure(ViewerHandle.IsValid()))
628     Вызывает RemoveViewer(ViewerHandle)
```

<a id="sym-664468"></a>

## UMassLODSubsystem::RegisterActorViewer

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassLODSubsystem.cpp, строка 633 · function

```
void UMassLODSubsystem::RegisterActorViewer(AActor & ActorViewer)
```

Передаёт управление RegisteredActorViewers.AddUnique с аргументами &ActorViewer. Сам вызов записан как отдельная инструкция.

AST · строки 633–636

```
635 Вызывает RegisteredActorViewers.AddUnique(&ActorViewer)
```

<a id="sym-664469"></a>

## UMassLODSubsystem::UnregisterActorViewer

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassLODSubsystem.cpp, строка 638 · function

```
void UMassLODSubsystem::UnregisterActorViewer(AActor & ActorViewer)
```

AST · строки 638–648

```
640 Если (RegisteredActorViewers.RemoveSingleSwap(&ActorViewer, EAllowShrinking::No))
642   Объявляет — const FMassViewerHandle ViewerHandle = GetViewerHandleFromActor(ActorViewer);
643   Если (ensure(ViewerHandle.IsValid()))
645     Вызывает RemoveViewer(ViewerHandle)
```

<a id="sym-664470"></a>

## UMassLODSubsystem::DebugUnregisterActorViewer

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassLODSubsystem.cpp, строка 651 · function

```
void UMassLODSubsystem::DebugUnregisterActorViewer()
```

AST · строки 651–665

```
653 Перебор — for (const TObjectPtr<AActor>& RegisteredActorViewer : RegisteredActorViewers)
655   Если (const AActor* ActorViewer = RegisteredActorViewer)
657     Объявляет — const FMassViewerHandle ViewerHandle = GetViewerHandleFromActor(*ActorViewer);
658     Если (ensure(ViewerHandle.IsValid()))
660       Вызывает RemoveViewer(ViewerHandle)
664 Вызывает RegisteredActorViewers.Reset()
```

<a id="sym-664471"></a>

## FViewerInfo::Reset

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassLODSubsystem.cpp, строка 671 · function

```
void FViewerInfo::Reset()
```

AST · строки 671–679

```
673 Вызывает Handle.Invalidate()
674 Записывает в ActorViewer значение nullptr
675 Ветка препроцессора — #if WITH_EDITOR
676   Записывает в EditorViewportClientIndex значение INDEX_NONE
678 Записывает в HashValue значение 0
```

<a id="sym-664472"></a>

## FViewerInfo::IsLocal

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassLODSubsystem.cpp, строка 681 · function

```
bool FViewerInfo::IsLocal() const
```

AST с фрагментами · строки 681–689

```
683 Объявляет — APlayerController* ViewerAsPlayerController = GetPlayerController();
684 Возвращает (ViewerAsPlayerController && ViewerAsPlayerController->IsLocalController()) || !StreamingSourceName.IsNone()
685 Ветка препроцессора — #if WITH_EDITOR
688 Операция — ;
```

<a id="sym-664473"></a>

## FViewerInfo::GetPlayerController

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassLODSubsystem.cpp, строка 691 · function

```
APlayerController * FViewerInfo::GetPlayerController() const
```

AST · строки 691–694

```
693 Возвращает Cast<APlayerController>(ActorViewer.Get())
```

<a id="sym-664474"></a>

## UE::Mass::Private::ValidateRequiredProcessor

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassLODTrait.cpp, строка 16 · function

```
bool UE::Mass::Private::ValidateRequiredProcessor(const TNotNull<const UMassEntityTraitBase * > Trait,const TSubclassOf<UMassProcessor> & ProcessorClass)
```

AST · строки 16–71

```
18 Вызывает check(ProcessorClass)
20 Объявляет — bool bValidCollectorActive = false;
28 Объявляет — const UMassProcessor* LODCollectorProcessor = ProcessorClass->GetDefaultObject<UMassProcessor>();
29 Если (ensureMsgf(LODCollectorProcessor, TEXT("Failed to fetch CDO from class %s"), *ProcessorClass->GetName()))
31   Если (LODCollectorProcessor->ShouldAutoAddToGlobalList())
33     Записывает в bValidCollectorActive значение true
35   Иначе
38     Объявляет — TArray<UClass*> Results;
39     Вызывает GetDerivedClasses(ProcessorClass, Results, /*bRecursive=*/true)
40     Перебор — for (UClass* Class : Results)
42       Вызывает check(Class)
43       Объявляет — const UMassProcessor* LODCollectorSubclassProcessor = Class->GetDefaultObject<UMassProcessor>();
44       Вызывает check(LODCollectorSubclassProcessor)
45       Если (LODCollectorSubclassProcessor->ShouldAutoAddToGlobalList())
47         Записывает в bValidCollectorActive значение true
48         Выходит из ближайшего цикла или switch — break;
52     Если (bValidCollectorActive == false)
54       Объявляет — TStringBuilder<256> SubclassesStringBuilder;
55       Если (Results.Num() > 0)
57         Операция — SubclassesStringBuilder << ", nor any of its subclasses: "
58         Перебор — for (UClass* Class : Results)
60           Операция — SubclassesStringBuilder << GetNameSafe(Class) << ", "
64       Вызывает UE_LOGF(LogMassLOD, Error, "Using %ls trait while the required processor %ls%ls is not enabled by default" , *Trait->GetName(), *GetNameSafe(LODCollectorProcessor->GetClass()), SubclassesStringBuilder.ToString())
70 Возвращает bValidCollectorActive
```

<a id="sym-664475"></a>

## UMassLODCollectorTrait::BuildTemplate

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassLODTrait.cpp, строка 79 · function

```
void UMassLODCollectorTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

AST · строки 79–84

```
81 Вызывает BuildContext.AddFragment<FMassViewerInfoFragment>()
82 Вызывает BuildContext.AddTag<FMassCollectLODViewerInfoTag>()
83 Вызывает BuildContext.RequireFragment<FTransformFragment>()
```

<a id="sym-664476"></a>

## UMassLODCollectorTrait::ValidateTemplate

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassLODTrait.cpp, строка 86 · function

```
bool UMassLODCollectorTrait::ValidateTemplate(const FMassEntityTemplateBuildContext & BuildContext,const UWorld & World,FAdditionalTraitRequirements & OutTraitRequirements) const
```

AST · строки 86–95

```
89 Если (bTestCollectorProcessor && !ValidateRequiredProcessor(this, UMassLODCollectorProcessor::StaticClass()))
91   Возвращает false
94 Возвращает Super::ValidateTemplate(BuildContext, World, OutTraitRequirements)
```

<a id="sym-664477"></a>

## UMassDistanceLODCollectorTrait::BuildTemplate

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassLODTrait.cpp, строка 100 · function

```
void UMassDistanceLODCollectorTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

AST · строки 100–105

```
102 Вызывает BuildContext.AddFragment<FMassViewerInfoFragment>()
103 Вызывает BuildContext.AddTag<FMassCollectDistanceLODViewerInfoTag>()
104 Вызывает BuildContext.RequireFragment<FTransformFragment>()
```

<a id="sym-664478"></a>

## UMassDistanceLODCollectorTrait::ValidateTemplate

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassLODTrait.cpp, строка 107 · function

```
bool UMassDistanceLODCollectorTrait::ValidateTemplate(const FMassEntityTemplateBuildContext & BuildContext,const UWorld & World,FAdditionalTraitRequirements & OutTraitRequirements) const
```

AST · строки 107–116

```
110 Если (bTestCollectorProcessor && !ValidateRequiredProcessor(this, UMassLODDistanceCollectorProcessor::StaticClass()))
112   Возвращает false
115 Возвращает Super::ValidateTemplate(BuildContext, World, OutTraitRequirements)
```

<a id="sym-664479"></a>

## UMassSimulationLODTrait::BuildTemplate

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassLODTrait.cpp, строка 121 · function

```
void UMassSimulationLODTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

AST · строки 121–155

```
123 Вызывает BuildContext.RequireFragment<FMassViewerInfoFragment>()
124 Вызывает BuildContext.RequireFragment<FTransformFragment>()
126 Объявляет — FMassSimulationLODFragment& LODFragment = BuildContext.AddFragment_GetRef<FMassSimulationLODFragment>();
129 Если (Params.bSetLODTags || bEnableVariableTicking || BuildContext.IsInspectingData())
131   Записывает в LODFragment.LOD значение EMassLOD::Off
132   Вызывает BuildContext.AddTag<FMassOffLODTag>()
135 Объявляет — FMassEntityManager& EntityManager = UE::Mass::Utils::GetEntityManagerChecked(World);
137 Объявляет — FConstSharedStruct ParamsFragment = EntityManager.GetOrCreateConstSharedFragment(Params);
138 Вызывает BuildContext.AddConstSharedFragment(ParamsFragment)
140 Объявляет — FSharedStruct SharedFragment = EntityManager.GetOrCreateSharedFragment<FMassSimulationLODSharedFragment>(FConstStructView::Make(Params), Params);
141 Вызывает BuildContext.AddSharedFragment(SharedFragment)
144 Если (bEnableVariableTicking || BuildContext.IsInspectingData())
146   Вызывает BuildContext.AddFragment<FMassSimulationVariableTickFragment>()
147   Вызывает BuildContext.AddChunkFragment<FMassSimulationVariableTickChunkFragment>()
149   Объявляет — FConstSharedStruct VariableTickParamsFragment = EntityManager.GetOrCreateConstSharedFragment(VariableTickParams);
150   Вызывает BuildContext.AddConstSharedFragment(VariableTickParamsFragment)
152   Объявляет — FSharedStruct VariableTickSharedFragment = EntityManager.GetOrCreateSharedFragment<FMassSimulationVariableTickSharedFragment>(FConstStructView::Make(VariableTickParams), VariableTickParams);
153   Вызывает BuildContext.AddSharedFragment(VariableTickSharedFragment)
```

<a id="sym-664480"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassLODUtils.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogMassLOD)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-664481"></a>

## UE::MassLOD::PushSwapTagsCommand

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassLODUtils.cpp, строка 19 · function

```
void UE::MassLOD::PushSwapTagsCommand(FMassCommandBuffer & CommandBuffer,const FMassEntityHandle Entity,const EMassLOD::Type PrevLOD,const EMassLOD::Type NewLOD)
```

AST с фрагментами · строки 19–96

```
21 Операция — #define CASE_SWAP_TAGS(OldLOD, NewLOD) \ case NewLOD: \ CommandBuffer.SwapTags<TMassLODTagForLevel<OldLOD>::FTag, TMassLODTagForLevel<NewLOD>::FTag>(Entity); \ break
26 Операция — #define CASE_ADD_TAG(NewLOD) \ case NewLOD: \ CommandBuffer.AddTag<TMassLODTagForLevel<NewLOD>::FTag>(Entity); \ break
31 Операция — #define DEFAULT_REMOVE_TAG(OldLOD) \ case EMassLOD::Max: /* fall through on purpose */ \ default: \ CommandBuffer.RemoveTag<TMassLODTagForLevel<OldLOD>::FTag>(Entity); \ break
37 Вызывает check(PrevLOD != NewLOD)
39 Выбор ветви — switch (PrevLOD)
41   Ветка EMassLOD::High
42     Выбор ветви — switch (NewLOD)
44       Вызывает CASE_SWAP_TAGS(EMassLOD::High, EMassLOD::Medium)
45       Вызывает CASE_SWAP_TAGS(EMassLOD::High, EMassLOD::Low)
46       Вызывает CASE_SWAP_TAGS(EMassLOD::High, EMassLOD::Off)
47       Вызывает DEFAULT_REMOVE_TAG(EMassLOD::High)
49     Выходит из ближайшего цикла или switch — break;
50   Ветка EMassLOD::Medium
51     Выбор ветви — switch (NewLOD)
53       Вызывает CASE_SWAP_TAGS(EMassLOD::Medium, EMassLOD::High)
54       Вызывает CASE_SWAP_TAGS(EMassLOD::Medium, EMassLOD::Low)
55       Вызывает CASE_SWAP_TAGS(EMassLOD::Medium, EMassLOD::Off)
56       Вызывает DEFAULT_REMOVE_TAG(EMassLOD::Medium)
58     Выходит из ближайшего цикла или switch — break;
59   Ветка EMassLOD::Low
60     Выбор ветви — switch (NewLOD)
62       Вызывает CASE_SWAP_TAGS(EMassLOD::Low, EMassLOD::High)
63       Вызывает CASE_SWAP_TAGS(EMassLOD::Low, EMassLOD::Medium)
64       Вызывает CASE_SWAP_TAGS(EMassLOD::Low, EMassLOD::Off)
65       Вызывает DEFAULT_REMOVE_TAG(EMassLOD::Low)
67     Выходит из ближайшего цикла или switch — break;
68   Ветка EMassLOD::Off
69     Выбор ветви — switch (NewLOD)
71       Вызывает CASE_SWAP_TAGS(EMassLOD::Off, EMassLOD::High)
72       Вызывает CASE_SWAP_TAGS(EMassLOD::Off, EMassLOD::Medium)
73       Вызывает CASE_SWAP_TAGS(EMassLOD::Off, EMassLOD::Low)
74       Вызывает DEFAULT_REMOVE_TAG(EMassLOD::Off)
76     Выходит из ближайшего цикла или switch — break;
77   Ветка EMassLOD::Max
78     Выбор ветви — switch (NewLOD)
80       Вызывает CASE_ADD_TAG(EMassLOD::High)
81       Вызывает CASE_ADD_TAG(EMassLOD::Medium)
82       Вызывает CASE_ADD_TAG(EMassLOD::Low)
83       Вызывает CASE_ADD_TAG(EMassLOD::Off)
84       Ветка default
85         Вызывает checkf(false, TEXT("Unsupported LOD types!"))
86         Выходит из ближайшего цикла или switch — break;
88     Выходит из ближайшего цикла или switch — break;
89   Ветка default
90     Вызывает checkf(false, TEXT("Unsupported LOD type!"))
91     Выходит из ближайшего цикла или switch — break;
94 Операция — #undef CASE_SWAP_TAGS
95 Операция — #undef DEFAULT_REMOVE_TAG
```

<a id="sym-664482"></a>

## FMassSimulationLODParameters::FMassSimulationLODParameters

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassSimulationLOD.cpp, строка 18 · function

```
FMassSimulationLODParameters::FMassSimulationLODParameters()
```

AST · строки 18–29

```
20 Записывает в LODDistance[EMassLOD::High] значение 0.0f
21 Записывает в LODDistance[EMassLOD::Medium] значение 5000.0f
22 Записывает в LODDistance[EMassLOD::Low] значение 10000.0f
23 Записывает в LODDistance[EMassLOD::Off] значение 30000.0f
25 Записывает в LODMaxCount[EMassLOD::High] значение 100
26 Записывает в LODMaxCount[EMassLOD::Medium] значение 200
27 Записывает в LODMaxCount[EMassLOD::Low] значение 300
28 Записывает в LODMaxCount[EMassLOD::Off] значение INT_MAX
```

<a id="sym-664483"></a>

## FMassSimulationVariableTickParameters::FMassSimulationVariableTickParameters

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassSimulationLOD.cpp, строка 34 · function

```
FMassSimulationVariableTickParameters::FMassSimulationVariableTickParameters()
```

AST · строки 34–40

```
36 Записывает в TickRates[EMassLOD::High] значение 0.0f
37 Записывает в TickRates[EMassLOD::Medium] значение 0.5f
38 Записывает в TickRates[EMassLOD::Low] значение 1.0f
39 Записывает в TickRates[EMassLOD::Off] значение 1.5f
```

<a id="sym-664484"></a>

## FMassSimulationLODSharedFragment::FMassSimulationLODSharedFragment

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassSimulationLOD.cpp, строка 45 · function

```
FMassSimulationLODSharedFragment::FMassSimulationLODSharedFragment(const FMassSimulationLODParameters & LODParams)
```

Передаёт управление LODCalculator.Initialize с аргументами LODParams.LODDistance, LODParams.BufferHysteresisOnDistancePercentage / 100.0f, LODParams.LODMaxCount. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает LODCalculator.Initialize(LODParams.LODDistance, LODParams.BufferHysteresisOnDistancePercentage / 100.0f, LODParams.LODMaxCount)
```

<a id="sym-664485"></a>

## FMassSimulationVariableTickSharedFragment::FMassSimulationVariableTickSharedFragment

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassSimulationLOD.cpp, строка 53 · function

```
FMassSimulationVariableTickSharedFragment::FMassSimulationVariableTickSharedFragment(const FMassSimulationVariableTickParameters & TickRateParams)
```

Передаёт управление LODTickRateController.Initialize с аргументами TickRateParams.TickRates, TickRateParams.bSpreadFirstSimulationUpdate. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает LODTickRateController.Initialize(TickRateParams.TickRates, TickRateParams.bSpreadFirstSimulationUpdate)
```

<a id="sym-664486"></a>

## UMassSimulationLODProcessor::UMassSimulationLODProcessor

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassSimulationLOD.cpp, строка 68 · function

```
UMassSimulationLODProcessor::UMassSimulationLODProcessor()
```

AST · строки 68–78

```
69 Инициализирует — : EntityQuery(*this) , EntityQueryCalculateLOD(*this) , EntityQueryAdjustDistances(*this) , EntityQueryVariableTick(*this) , EntityQuerySetLODTag(*this)
75 Записывает в ExecutionFlags значение (int32)EProcessorExecutionFlags::AllNetModes
76 Записывает в ExecutionOrder.ExecuteInGroup значение UE::Mass::ProcessorGroupNames::LOD
77 Вызывает ExecutionOrder.ExecuteAfter.Add(UE::Mass::ProcessorGroupNames::LODCollector)
```

<a id="sym-664487"></a>

## UMassSimulationLODProcessor::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassSimulationLOD.cpp, строка 80 · function

```
void UMassSimulationLODProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 80–117

```
82 Вызывает EntityQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadOnly)
83 Вызывает EntityQuery.AddRequirement<FMassViewerInfoFragment>(EMassFragmentAccess::ReadOnly)
84 Вызывает EntityQuery.AddRequirement<FMassSimulationLODFragment>(EMassFragmentAccess::ReadWrite)
85 Вызывает EntityQuery.AddConstSharedRequirement<FMassSimulationLODParameters>()
86 Вызывает EntityQuery.AddSharedRequirement<FMassSimulationLODSharedFragment>(EMassFragmentAccess::ReadWrite)
87 Вызывает EntityQuery.AddChunkRequirement<FMassSimulationVariableTickChunkFragment>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::Optional)
88 Вызывает EntityQuery.AddSharedRequirement<FMassSimulationVariableTickSharedFragment>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::Optional)
90 Записывает в EntityQueryCalculateLOD значение EntityQuery
91 Вызывает EntityQueryCalculateLOD.SetChunkFilter(FMassSimulationVariableTickSharedFragment::ShouldCalculateLODForChunk)
93 Записывает в EntityQueryAdjustDistances значение EntityQuery
94 Вызывает EntityQueryAdjustDistances.SetChunkFilter([](const FMassExecutionContext& Context) { const FMassSimulationLODSharedFragment& LODSharedFragment = Context.GetSharedFragment<FMassSimulationLODSharedFragment>(); return LODSharedFragment.bHasAdjustedDistancesFromCount && FMassSimulationVariableTickSharedFragment::ShouldAdjustLODFromCountForChunk(Context); })
100 Вызывает EntityQueryVariableTick.AddRequirement<FMassSimulationLODFragment>(EMassFragmentAccess::ReadOnly)
101 Вызывает EntityQueryVariableTick.AddRequirement<FMassSimulationVariableTickFragment>(EMassFragmentAccess::ReadWrite)
102 Вызывает EntityQueryVariableTick.AddConstSharedRequirement<FMassSimulationVariableTickParameters>()
103 Вызывает EntityQueryVariableTick.AddChunkRequirement<FMassSimulationVariableTickChunkFragment>(EMassFragmentAccess::ReadWrite)
104 Вызывает EntityQueryVariableTick.AddSharedRequirement<FMassSimulationVariableTickSharedFragment>(EMassFragmentAccess::ReadWrite)
107 Вызывает EntityQuerySetLODTag.AddRequirement<FMassSimulationLODFragment>(EMassFragmentAccess::ReadOnly)
108 Вызывает EntityQuerySetLODTag.AddRequirement<FMassSimulationVariableTickFragment>(EMassFragmentAccess::ReadWrite, EMassFragmentPresence::None)
109 Вызывает EntityQuerySetLODTag.AddConstSharedRequirement<FMassSimulationLODParameters>()
110 Вызывает EntityQuerySetLODTag.SetChunkFilter([](const FMassExecutionContext& Context) { const FMassSimulationLODParameters& LODParams = Context.GetConstSharedFragment<FMassSimulationLODParameters>(); return LODParams.bSetLODTags; })
116 Вызывает ProcessorRequirements.AddSubsystemRequirement<UMassLODSubsystem>(EMassFragmentAccess::ReadOnly)
```

<a id="sym-664488"></a>

## UMassSimulationLODProcessor::ConfigureQueries::__anonaa1229110102

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassSimulationLOD.cpp, строка 95 · function

```
UMassSimulationLODProcessor::ConfigureQueries::__anonaa1229110102(const FMassExecutionContext& Context)
```

Лямбда AST · строки 95–98

```
94 Захват лямбды — []
96 Объявляет — const FMassSimulationLODSharedFragment& LODSharedFragment = Context.GetSharedFragment<FMassSimulationLODSharedFragment>();
97 Возвращает LODSharedFragment.bHasAdjustedDistancesFromCount && FMassSimulationVariableTickSharedFragment::ShouldAdjustLODFromCountForChunk(Context)
```

<a id="sym-664489"></a>

## UMassSimulationLODProcessor::ConfigureQueries::__anonaa1229110202

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassSimulationLOD.cpp, строка 111 · function

```
UMassSimulationLODProcessor::ConfigureQueries::__anonaa1229110202(const FMassExecutionContext& Context)
```

Лямбда AST · строки 111–114

```
110 Захват лямбды — []
112 Объявляет — const FMassSimulationLODParameters& LODParams = Context.GetConstSharedFragment<FMassSimulationLODParameters>();
113 Возвращает LODParams.bSetLODTags
```

<a id="sym-664490"></a>

## UMassSimulationLODProcessor::Execute

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassSimulationLOD.cpp, строка 119 · function

```
void UMassSimulationLODProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST с фрагментами · строки 119–214

```
121 Вложенное определение — TRACE_CPUPROFILER_EVENT_SCOPE(SimulationLOD)
136 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CalculateLOD)
137 Вызывает EntityQueryCalculateLOD.ForEachEntityChunk(Context, [](FMassExecutionContext& Context) { FMassSimulationLODSharedFragment& LODSharedFragment = Context.GetMutableSharedFragment<FMassSimulationLODSharedFragment>(); TConstArrayView<FMassViewerInfoFragment> ViewersInfoList = Context.GetFragmentView<FMassViewerInfoFragment>(); TArrayView<FMassSimulationLODFragment> SimulationLODFragments = Context.GetMutableFragmentView<FMassSimulationLODFragment>(); LODSharedFragment.LODCalculator.CalculateLOD(Context, ViewersInfoList, SimulationLODFragments); })
146 Если (bDoAdjustmentFromCount)
148   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AdjustDistancesAndLODFromCount)
149   Вызывает EntityManager.ForEachSharedFragment<FMassSimulationLODSharedFragment>([](FMassSimulationLODSharedFragment& LODSharedFragment) { LODSharedFragment.bHasAdjustedDistancesFromCount = LODSharedFragment.LODCalculator.AdjustDistancesFromCount(); })
154   Вызывает EntityQueryAdjustDistances.ForEachEntityChunk(Context, [](FMassExecutionContext& Context) { FMassSimulationLODSharedFragment& LODSharedFragment = Context.GetMutableSharedFragment<FMassSimulationLODSharedFragment>(); TConstArrayView<FMassViewerInfoFragment> ViewersInfoList = Context.GetFragmentView<FMassViewerInfoFragment>(); TArrayView<FMassSimulationLODFragment> SimulationLODFragments = Context.GetMutableFragmentView<FMassSimulationLODFragment>(); LODSharedFragment.LODCalculator.AdjustLODFromCount(Context, ViewersInfoList, SimulationLODFragments); })
163 Объявляет — UWorld* World = EntityManager.GetWorld();
165 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(VariableTickRates)
166 Вызывает check(World)
167 Объявляет — const double Time = World->GetTimeSeconds();
168 Вызывает EntityQueryVariableTick.ForEachEntityChunk(Context, [Time](FMassExecutionContext& Context) { FMassSimulationVariableTickSharedFragment& TickRateSharedFragment = Context.GetMutableSharedFragment<FMassSimulationVariableTickSharedFragment>(); TConstArrayView<FMassSimulationLODFragment> SimulationLODFragments = Context.GetFragmentView<FMassSimulationLODFragment>(); TArrayView<FMassSimulationVariableTickFragment> SimulationVariableTickFragments = Context.GetMutableFragmentView<FMassSimulationVariableTickFragment>(); TickRateSharedFragment.LODTickRateController.UpdateTickRateFromLOD(Context, SimulationLODFragments, SimulationVariableTickFragments, Time); })
179 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SetLODTags)
180 Вызывает check(World)
181 Вызывает EntityQuerySetLODTag.ForEachEntityChunk(Context, [](FMassExecutionContext& Context) { TConstArrayView<FMassSimulationLODFragment> SimulationLODFragments = Context.GetFragmentView<FMassSimulationLODFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { const FMassSimulationLODFragment& EntityLOD = SimulationLODFragments[EntityIt]; if (EntityLOD.PrevLOD != EntityLOD.LOD) { const FMassEntityHandle Entity = Context.GetEntity(EntityIt); UE::MassLOD::PushSwapTagsCommand(Context.Defer(), Entity, EntityLOD.PrevLOD, EntityLOD.LOD); } } })
197 Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
199   Если (UE::MassLOD::bDebugSimulationLOD)
201     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DebugDisplayLOD)
202     Если (UWorld* DebugDrawingWorld = UE::Mass::Debug::GetDebugDrawWorld(Context))
204       Вызывает EntityQuery.ForEachEntityChunk(Context, [DebugDrawingWorld](FMassExecutionContext& Context) { FMassSimulationLODSharedFragment& LODSharedFragment = Context.GetMutableSharedFragment<FMassSimulationLODSharedFragment>(); TConstArrayView<FTransformFragment> LocationList = Context.GetFragmentView<FTransformFragment>(); TConstArrayView<FMassSimulationLODFragment> SimulationLODList = Context.GetFragmentView<FMassSimulationLODFragment>(); LODSharedFragment.LODCalculator.DebugDisplayLOD(Context, SimulationLODList, LocationList, DebugDrawingWorld); })
```

<a id="sym-664491"></a>

## UMassSimulationLODProcessor::Execute::__anonaa1229110302

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassSimulationLOD.cpp, строка 130 · function

```
UMassSimulationLODProcessor::Execute::__anonaa1229110302(FMassSimulationLODSharedFragment& LODSharedFragment)
```

Лямбда AST · строки 130–132

```
129 Захват лямбды — [&Viewers]
131 Вызывает LODSharedFragment.LODCalculator.PrepareExecution(Viewers)
```

<a id="sym-664492"></a>

## UMassSimulationLODProcessor::Execute::__anonaa1229110402

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassSimulationLOD.cpp, строка 138 · function

```
UMassSimulationLODProcessor::Execute::__anonaa1229110402(FMassExecutionContext& Context)
```

Лямбда AST · строки 138–143

```
137 Захват лямбды — []
139 Объявляет — FMassSimulationLODSharedFragment& LODSharedFragment = Context.GetMutableSharedFragment<FMassSimulationLODSharedFragment>();
140 Объявляет — TConstArrayView<FMassViewerInfoFragment> ViewersInfoList = Context.GetFragmentView<FMassViewerInfoFragment>();
141 Объявляет — TArrayView<FMassSimulationLODFragment> SimulationLODFragments = Context.GetMutableFragmentView<FMassSimulationLODFragment>();
142 Вызывает LODSharedFragment.LODCalculator.CalculateLOD(Context, ViewersInfoList, SimulationLODFragments)
```

<a id="sym-664493"></a>

## UMassSimulationLODProcessor::Execute::__anonaa1229110502

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassSimulationLOD.cpp, строка 150 · function

```
UMassSimulationLODProcessor::Execute::__anonaa1229110502(FMassSimulationLODSharedFragment& LODSharedFragment)
```

Лямбда AST · строки 150–152

```
149 Захват лямбды — []
151 Записывает в LODSharedFragment.bHasAdjustedDistancesFromCount значение LODSharedFragment.LODCalculator.AdjustDistancesFromCount()
```

<a id="sym-664494"></a>

## UMassSimulationLODProcessor::Execute::__anonaa1229110602

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassSimulationLOD.cpp, строка 155 · function

```
UMassSimulationLODProcessor::Execute::__anonaa1229110602(FMassExecutionContext& Context)
```

Лямбда AST · строки 155–160

```
154 Захват лямбды — []
156 Объявляет — FMassSimulationLODSharedFragment& LODSharedFragment = Context.GetMutableSharedFragment<FMassSimulationLODSharedFragment>();
157 Объявляет — TConstArrayView<FMassViewerInfoFragment> ViewersInfoList = Context.GetFragmentView<FMassViewerInfoFragment>();
158 Объявляет — TArrayView<FMassSimulationLODFragment> SimulationLODFragments = Context.GetMutableFragmentView<FMassSimulationLODFragment>();
159 Вызывает LODSharedFragment.LODCalculator.AdjustLODFromCount(Context, ViewersInfoList, SimulationLODFragments)
```

<a id="sym-664495"></a>

## UMassSimulationLODProcessor::Execute::__anonaa1229110702

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassSimulationLOD.cpp, строка 169 · function

```
UMassSimulationLODProcessor::Execute::__anonaa1229110702(FMassExecutionContext& Context)
```

Лямбда AST · строки 169–175

```
168 Захват лямбды — [Time]
170 Объявляет — FMassSimulationVariableTickSharedFragment& TickRateSharedFragment = Context.GetMutableSharedFragment<FMassSimulationVariableTickSharedFragment>();
171 Объявляет — TConstArrayView<FMassSimulationLODFragment> SimulationLODFragments = Context.GetFragmentView<FMassSimulationLODFragment>();
172 Объявляет — TArrayView<FMassSimulationVariableTickFragment> SimulationVariableTickFragments = Context.GetMutableFragmentView<FMassSimulationVariableTickFragment>();
174 Вызывает TickRateSharedFragment.LODTickRateController.UpdateTickRateFromLOD(Context, SimulationLODFragments, SimulationVariableTickFragments, Time)
```

<a id="sym-664496"></a>

## UMassSimulationLODProcessor::Execute::__anonaa1229110802

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassSimulationLOD.cpp, строка 182 · function

```
UMassSimulationLODProcessor::Execute::__anonaa1229110802(FMassExecutionContext& Context)
```

Лямбда AST · строки 182–194

```
181 Захват лямбды — []
183 Объявляет — TConstArrayView<FMassSimulationLODFragment> SimulationLODFragments = Context.GetFragmentView<FMassSimulationLODFragment>();
185 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
187   Объявляет — const FMassSimulationLODFragment& EntityLOD = SimulationLODFragments[EntityIt];
188   Если (EntityLOD.PrevLOD != EntityLOD.LOD)
190     Объявляет — const FMassEntityHandle Entity = Context.GetEntity(EntityIt);
191     Вызывает UE::MassLOD::PushSwapTagsCommand(Context.Defer(), Entity, EntityLOD.PrevLOD, EntityLOD.LOD)
```

<a id="sym-664497"></a>

## UMassSimulationLODProcessor::Execute::__anonaa1229110902

Plugins/Runtime/MassGameplay/Source/MassLOD/Private/MassSimulationLOD.cpp, строка 205 · function

```
UMassSimulationLODProcessor::Execute::__anonaa1229110902(FMassExecutionContext& Context)
```

Лямбда AST · строки 205–210

```
204 Захват лямбды — [DebugDrawingWorld]
206 Объявляет — FMassSimulationLODSharedFragment& LODSharedFragment = Context.GetMutableSharedFragment<FMassSimulationLODSharedFragment>();
207 Объявляет — TConstArrayView<FTransformFragment> LocationList = Context.GetFragmentView<FTransformFragment>();
208 Объявляет — TConstArrayView<FMassSimulationLODFragment> SimulationLODList = Context.GetFragmentView<FMassSimulationLODFragment>();
209 Вызывает LODSharedFragment.LODCalculator.DebugDisplayLOD(Context, SimulationLODList, LocationList, DebugDrawingWorld)
```

<a id="sym-664498"></a>

## IMassLODModule::Get

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/IMassLODModule.h, строка 25 · function

```
IMassLODModule & IMassLODModule::Get()
```

Границы Ctags · строки 25–28

```
27 Возвращает FModuleManager::LoadModuleChecked<IMassLODModule>( "MassLOD" )
```

<a id="sym-664499"></a>

## IMassLODModule::IsAvailable

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/IMassLODModule.h, строка 35 · function

```
bool IMassLODModule::IsAvailable()
```

AST · строки 35–38

```
37 Возвращает FModuleManager::Get().IsModuleLoaded( "MassLOD" )
```

<a id="sym-664500"></a>

## TMassLODCalculator::TMassLODCalculator

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODCalculator.h, строка 18 · function

```
TMassLODCalculator::TMassLODCalculator()
```

AST · строки 18–20

```
19 Инициализирует — : FMassLODBaseLogic(/*bShouldBuildFrustumData=*/FLODLogic::bDoVisibilityLogic)
20 Пустое тело функции.
```

<a id="sym-664501"></a>

## TMassLODCalculator::Initialize

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODCalculator.h, строка 32 · prototype

```
void TMassLODCalculator::Initialize(const float InBaseLODDistance[EMassLOD::Max],const float InBufferHysteresisOnDistanceRatio,const int32 InLODMaxCount[EMassLOD::Max],const int32 InLODMaxCountPerViewer[EMassLOD::Max]=nullptr,const float InVisibleDistanceToFrustum=0.0f,const float InVisibleDistanceToFrustumHysteresis=0.0f,const float InVisibleLODDistance[EMassLOD::Max]=nullptr)
```

[Разбор связанной реализации](symbols-0665.md#sym-664519)

Комментарий исходника

```
Initializes the LOD calculator, needed to be called once at initialization time
@Param InBaseLODDistance distances used to calculate LOD
@Param InBufferHysteresisOnFOVRatio distance hysteresis used to calculate LOD
@Param InLODMaxCount the maximum count for each LOD - Supports nullptr being passed in now and will put INT_MAX everywhere by default
@Param InLODMaxCountPerViewer the maximum count for each LOD per viewer (Only when FLODLogic::bMaximizeCountPerViewer is enabled)
@Param InVisibleDistanceToFrustum is the distance from the frustum to start considering this entity is visible (Only when FLODLogic::bDoVisibilityLogic is enabled)
@Param InVisibleDistanceToFrustumHysteresis once visible, what extra distance the entity need to be before considered not visible anymore (Only when FLODLogic::bDoVisibilityLogic is enabled)
@Param InVisibleLODDistance the maximum count for each LOD per viewer (Only when FLODLogic::bDoVisibilityLogic is enabled)
```

<a id="sym-664502"></a>

## TMassLODCalculator::PrepareExecution

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODCalculator.h, строка 44 · prototype

```
void TMassLODCalculator::PrepareExecution(TConstArrayView<FViewerInfo> Viewers)
```

[Разбор связанной реализации](symbols-0665.md#sym-664521)

Комментарий исходника

```
Prepares execution for the current frame, needed to be called before every execution
@Param Viewers is the array of all the known viewers
```

<a id="sym-664503"></a>

## TMassLODCalculator::CalculateLOD

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODCalculator.h, строка 57 · function

```
void TMassLODCalculator::CalculateLOD(FMassExecutionContext & Context,TConstArrayView<TViewerInfoFragment> ViewersInfoList,TArrayView<TLODFragment> LODList)
```

AST · строки 57–69

```
61 Вызывает CalculateLOD<TViewerInfoFragment, TLODFragment, /*TPerViewerInfoFragment*/void*, bCalculateLocalViewers, bCalculateVisibility, /*bCalculateLODPerViewer*/false, /*bCalculateVisibilityPerViewer*/false, /*bMaximizeCountPerViewer*/false>(Context, ViewersInfoList, LODList, TConstArrayView<void*>())
```

<a id="sym-664504"></a>

## TMassLODCalculator::CalculateLOD

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODCalculator.h, строка 88 · prototype

```
void TMassLODCalculator::CalculateLOD(FMassExecutionContext & Context,TConstArrayView<TViewerInfoFragment> ViewersInfoList,TArrayView<TLODFragment> LODList,TConstArrayView<TPerViewerInfoFragment> PerViewerInfoList)
```

[Разбор связанной реализации](symbols-0665.md#sym-664523)

<a id="sym-664505"></a>

## TMassLODCalculator::AdjustDistancesFromCount

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODCalculator.h, строка 100 · prototype

```
bool TMassLODCalculator::AdjustDistancesFromCount()
```

[Разбор связанной реализации](symbols-0665.md#sym-664525)

<a id="sym-664506"></a>

## TMassLODCalculator::AdjustLODFromCount

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODCalculator.h, строка 113 · function

```
void TMassLODCalculator::AdjustLODFromCount(FMassExecutionContext & Context,TConstArrayView<TViewerInfoFragment> ViewersInfoList,TArrayView<TLODFragment> LODList)
```

AST · строки 113–125

```
117 Вызывает AdjustLODFromCount<TViewerInfoFragment, TLODFragment, /*TPerViewerInfoFragment*/void*, bCalculateLocalViewers, bCalculateVisibility, /*bCalculateLODPerViewer*/false, /*bCalculateVisibilityPerViewer*/false, /*bMaximizeCountPerViewer*/false>(Context, ViewersInfoList, LODList, TConstArrayView<void*>())
```

<a id="sym-664507"></a>

## TMassLODCalculator::AdjustLODFromCount

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODCalculator.h, строка 145 · prototype

```
void TMassLODCalculator::AdjustLODFromCount(FMassExecutionContext & Context,TConstArrayView<TViewerInfoFragment> ViewersInfoList,TArrayView<TLODFragment> LODList,TConstArrayView<TPerViewerInfoFragment> PerViewerInfoList)
```

[Разбор связанной реализации](symbols-0665.md#sym-664526)

<a id="sym-664508"></a>

## TMassLODCalculator::ForceOffLOD

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODCalculator.h, строка 156 · prototype

```
void TMassLODCalculator::ForceOffLOD(FMassExecutionContext & Context,TArrayView<TLODFragment> LODList)
```

[Разбор связанной реализации](symbols-0665.md#sym-664527)

Комментарий исходника

```
Turn Off all LOD, called for each entity chunks
@Param Context of the chunk execution
@Param LODList is the fragment where calculation are stored
```

<a id="sym-664509"></a>

## TMassLODCalculator::DebugDisplayLOD

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODCalculator.h, строка 167 · prototype

```
void TMassLODCalculator::DebugDisplayLOD(FMassExecutionContext & Context,TConstArrayView<TLODFragment> LODList,TConstArrayView<TTransformFragment> LocationList,UWorld * World)
```

[Разбор связанной реализации](symbols-0665.md#sym-664528)

Комментарий исходника

```
Debug draw the current state of each agent as a color coded square
@Param Context of the chunk execution
@Param LODList is the fragment where calculation are stored
@Param LocationList is the fragment transforms of the entities
@Param World where the debug display should be drawn
```

<a id="sym-664510"></a>

## TMassLODCalculator::DebugDisplaySignificantLOD

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODCalculator.h, строка 178 · prototype

```
void TMassLODCalculator::DebugDisplaySignificantLOD(FMassExecutionContext & Context,TConstArrayView<TLODFragment> LODList,TConstArrayView<TTransformFragment> LocationList,UWorld * World,float MaxLODSignificance)
```

[Разбор связанной реализации](symbols-0665.md#sym-664529)

Комментарий исходника

```
Debug draw the current state of each agent as a color coded square, within MaxLODSignificance range
@Param Context of the chunk execution
@Param LODList is the fragment where calculation are stored
@Param LocationList is the fragment transforms of the entities
@Param World where the debug display should be drawn
@Param MaxLODSignificance is the max allowed value of LODList[i].LODSignificance for an agent's state to debug draw
```

<a id="sym-664511"></a>

## TMassLODCalculator::VisLogLOD

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODCalculator.h, строка 188 · prototype

```
void TMassLODCalculator::VisLogLOD(FMassExecutionContext & Context,TConstArrayView<TLODFragment> LODList,TConstArrayView<TTransformFragment> LocationList,UObject * LogOwner)
```

[Разбор связанной реализации](symbols-0665.md#sym-664530)

Комментарий исходника

```
Add Visual Log entries for the current state of each agent as a color coded location
@Param Context of the chunk execution
@Param LODList is the fragment where calculation are stored
@Param LocationList is the fragment transforms of the entities
@Param World where the debug display should be drawn
```

<a id="sym-664512"></a>

## TMassLODCalculator::VisLogSignificantLOD

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODCalculator.h, строка 199 · prototype

```
void TMassLODCalculator::VisLogSignificantLOD(FMassExecutionContext & Context,TConstArrayView<TLODFragment> LODList,TConstArrayView<TTransformFragment> LocationList,UObject * LogOwner,float MaxLODSignificance)
```

[Разбор связанной реализации](symbols-0665.md#sym-664531)

Комментарий исходника

```
Add Visual Log entries for the current state of each agent as a color coded location, within MaxLODSignificance range
@Param Context of the chunk execution
@Param LODList is the fragment where calculation are stored
@Param LocationList is the fragment transforms of the entities
@Param World where the debug display should be drawn
@Param MaxLODSignificance is the max allowed value of LODList[i].LODSignificance for an agent's state to vislog
```

<a id="sym-664513"></a>

## TMassLODCalculator::GetMaxLODDistance

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODCalculator.h, строка 205 · function

```
float TMassLODCalculator::GetMaxLODDistance() const
```

AST · строки 205–205

```
205 Возвращает MaxLODDistance
```

<a id="sym-664514"></a>

## TMassLODCalculator::FMassLODRuntimeData::Reset

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODCalculator.h, строка 212 · function

```
void TMassLODCalculator::FMassLODRuntimeData::Reset(const TStaticArray<float,EMassLOD::Max> & InBaseLODDistance,const TStaticArray<float,EMassLOD::Max> & InVisibleLODDistance)
```

AST · строки 212–230

```
215 Цикл — for (int32 LODDistIdx = 0; LODDistIdx < EMassLOD::Max; LODDistIdx++)
217   Записывает в AdjustedBaseLODDistance[LODDistIdx] значение InBaseLODDistance[LODDistIdx]
218   Записывает в AdjustedBaseLODDistanceSq[LODDistIdx] значение FMath::Square(AdjustedBaseLODDistance[LODDistIdx])
219   Если (FLODLogic::bDoVisibilityLogic)
221     Записывает в AdjustedVisibleLODDistance[LODDistIdx] значение InVisibleLODDistance[LODDistIdx]
222     Записывает в AdjustedVisibleLODDistanceSq[LODDistIdx] значение FMath::Square(AdjustedVisibleLODDistance[LODDistIdx])
225 Вызывает FMemory::Memzero(BaseBucketCounts)
226 Если (FLODLogic::bDoVisibilityLogic)
228   Вызывает FMemory::Memzero(VisibleBucketCounts)
```

<a id="sym-664515"></a>

## TMassLODCalculator::AccumulateCountInRuntimeData

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODCalculator.h, строка 250 · prototype

```
float TMassLODCalculator::AccumulateCountInRuntimeData(const EMassLOD::Type LOD,const float ViewerDistanceSq,const bool bIsVisible,FMassLODRuntimeData & Data) const
```

[Разбор связанной реализации](symbols-0665.md#sym-664522)

<a id="sym-664516"></a>

## TMassLODCalculator::AdjustDistancesFromCountForRuntimeData

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODCalculator.h, строка 253 · prototype

```
bool TMassLODCalculator::AdjustDistancesFromCountForRuntimeData(const TStaticArray<int32,EMassLOD::Max> & MaxCount,FMassLODRuntimeData & RuntimeData) const
```

[Разбор связанной реализации](symbols-0665.md#sym-664524)

<a id="sym-664517"></a>

## TMassLODCalculator::ComputeLODFromSettings

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODCalculator.h, строка 256 · prototype

```
EMassLOD::Type TMassLODCalculator::ComputeLODFromSettings(const EMassLOD::Type PrevLOD,const float DistanceToViewerSq,const bool bIsVisible,bool * bIsInAVisibleRange,const FMassLODRuntimeData & Data) const
```

[Разбор связанной реализации](symbols-0665.md#sym-664532)

<a id="sym-664518"></a>

## TMassLODCalculator::CalculateVisibility

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODCalculator.h, строка 258 · prototype

```
bool TMassLODCalculator::CalculateVisibility(const bool bWasVisible,const float DistanceToFrustum) const
```

[Разбор связанной реализации](symbols-0665.md#sym-664520)

<a id="sym-664519"></a>

## TMassLODCalculator::Initialize

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODCalculator.h, строка 294 · function

```
void TMassLODCalculator::Initialize(const float InBaseLODDistance[EMassLOD::Max],const float InBufferHysteresisOnDistanceRatio,const int32 InLODMaxCount[EMassLOD::Max],const int32 InLODMaxCountPerViewer[EMassLOD::Max],const float InVisibleDistanceToFrustum,const float InVisibleDistanceToFrustumHysteresis,const float InVisibleLODDistance[EMassLOD::Max])
```

AST · строки 294–355

```
302 Операция — static_assert(!FLODLogic::bCalculateLODPerViewer || FLODLogic::bStoreInfoPerViewer, "Need to enable store info per viewer to be able to calculate LOD per viewer");
303 Операция — static_assert(!FLODLogic::bMaximizeCountPerViewer || FLODLogic::bCalculateLODPerViewer, "Need to enable CalculatedLODPerviewer in order to maximize count per viewer");
305 Вызывает checkf(FLODLogic::bMaximizeCountPerViewer == (InLODMaxCountPerViewer != nullptr), TEXT("Missmatched between expected parameter InLODMaxCountPerViewer and LOD logic trait bMaximizeCountPerViewer."))
306 Вызывает checkf(FLODLogic::bDoVisibilityLogic == (InVisibleLODDistance != nullptr), TEXT("Missmatched between expected parameter InVisibleLODDistance and LOD logic trait bDoVisibilityLogic."))
309 Цикл — for (int x = 0; x < EMassLOD::Max; x++)
311   Записывает в BaseLODDistance[x] значение InBaseLODDistance[x]
314   Записывает в LODMaxCount[x] значение (InLODMaxCount != nullptr) ? InLODMaxCount[x] : INT_MAX
315   Если (FLODLogic::bDoVisibilityLogic && InVisibleLODDistance)
317     Записывает в VisibleLODDistance[x] значение InVisibleLODDistance[x]
319   Если (FLODLogic::bMaximizeCountPerViewer && InLODMaxCountPerViewer)
321     Записывает в LODMaxCountPerViewer[x] значение InLODMaxCountPerViewer[x]
326 Записывает в BaseLODDistance[EMassLOD::High] значение 0.0f
327 Записывает в BaseBucketSize[EMassLOD::Off] значение FLT_MAX
328 Записывает в VisibleLODDistance[EMassLOD::High] значение 0.0f
329 Записывает в VisibleBucketSize[EMassLOD::Off] значение FLT_MAX
330 Записывает в LODMaxCount[EMassLOD::Off] значение INT_MAX
331 Записывает в LODMaxCountPerViewer[EMassLOD::Off] значение INT_MAX
332 Записывает в BufferHysteresisOnDistanceRatio значение InBufferHysteresisOnDistanceRatio
335 Объявляет — float BasePrevLODDistance = BaseLODDistance[0];
336 Объявляет — float VisiblePrevLODDistance = VisibleLODDistance[0];
337 Цикл — for (int32 LODDistIdx = 1; LODDistIdx < EMassLOD::Max; LODDistIdx++)
339   Записывает в BaseBucketSize[LODDistIdx - 1] значение (BaseLODDistance[LODDistIdx] - BasePrevLODDistance) / UE::MassLOD::MaxBucketsPerLOD
340   Записывает в BasePrevLODDistance значение BaseLODDistance[LODDistIdx]
342   Если (FLODLogic::bDoVisibilityLogic)
344     Записывает в VisibleBucketSize[LODDistIdx - 1] значение (VisibleLODDistance[LODDistIdx] - VisiblePrevLODDistance) / UE::MassLOD::MaxBucketsPerLOD
345     Записывает в VisiblePrevLODDistance значение VisibleLODDistance[LODDistIdx]
350 Записывает в MaxLODDistance значение !FLODLogic::bDoVisibilityLogic || BaseLODDistance[EMassLOD::Off] >= VisibleLODDistance[EMassLOD::Off] ? BaseLODDistance[EMassLOD::Off] : VisibleLODDistance[EMassLOD::Off]
353 Записывает в VisibleDistanceToFrustum значение InVisibleDistanceToFrustum
354 Записывает в VisibleDistanceToFrustumWithHysteresis значение InVisibleDistanceToFrustum + InVisibleDistanceToFrustumHysteresis
```

<a id="sym-664520"></a>

## TMassLODCalculator::CalculateVisibility

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODCalculator.h, строка 358 · function

```
bool TMassLODCalculator::CalculateVisibility(const bool bWasVisible,const float DistanceToFrustum) const
```

AST · строки 358–361

```
360 Возвращает DistanceToFrustum < (bWasVisible ? VisibleDistanceToFrustumWithHysteresis : VisibleDistanceToFrustum)
```

<a id="sym-664521"></a>

## TMassLODCalculator::PrepareExecution

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODCalculator.h, строка 364 · function

```
void TMassLODCalculator::PrepareExecution(TConstArrayView<FViewerInfo> ViewersInfo)
```

AST · строки 364–382

```
366 Вызывает CacheViewerInformation(ViewersInfo)
368 Если (FLODLogic::bMaximizeCountPerViewer)
370   Вызывает RuntimeDataPerViewer.SetNum(Viewers.Num())
371   Цикл — for (int ViewerIdx = 0; ViewerIdx < Viewers.Num(); ++ViewerIdx)
374     Если (Viewers[ViewerIdx].Handle.IsValid())
376       Вызывает RuntimeDataPerViewer[ViewerIdx].Reset(BaseLODDistance, VisibleLODDistance)
381 Вызывает RuntimeData.Reset(BaseLODDistance, VisibleLODDistance)
```

<a id="sym-664522"></a>

## TMassLODCalculator::AccumulateCountInRuntimeData

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODCalculator.h, строка 387 · function

```
float TMassLODCalculator::AccumulateCountInRuntimeData(const EMassLOD::Type LOD,const float ViewerDistanceSq,const bool bIsVisible,FMassLODRuntimeData & Data) const
```

AST · строки 387–420

```
389 Объявляет — TStaticArray< TStaticArray<int32, UE::MassLOD::MaxBucketsPerLOD>, EMassLOD::Max>& BucketCounts = bCalculateVisibility && bIsVisible ? Data.VisibleBucketCounts : Data.BaseBucketCounts;
392 Если (LOD == EMassLOD::Off)
395   Операция — BucketCounts[EMassLOD::Off][0]++
396   Если (bCalculateLODSignificance)
398     Возвращает float(EMassLOD::Off)
401 Иначе
403   Объявляет — const TStaticArray<float, EMassLOD::Max>& BucketSize = bCalculateVisibility && bIsVisible ? VisibleBucketSize : BaseBucketSize;
404   Объявляет — const TStaticArray<float, EMassLOD::Max>& AdjustedLODDistance = bCalculateVisibility && bIsVisible ? Data.AdjustedVisibleLODDistance : Data.AdjustedBaseLODDistance;
406   Объявляет — const int32 LODDistIdx = (int32)LOD;
409   Объявляет — const int32 BucketIdx = FMath::Clamp((int32)((FMath::Sqrt(ViewerDistanceSq) - AdjustedLODDistance[LODDistIdx]) / BucketSize[LODDistIdx]), 0, UE::MassLOD::MaxBucketsPerLOD - 1);
410   Операция — BucketCounts[LODDistIdx][BucketIdx]++
412   Если (bCalculateLODSignificance)
415     Объявляет — const float PartialLODSignificance = float(BucketIdx) / float(UE::MassLOD::MaxBucketsPerLOD);
416     Возвращает float(LODDistIdx) + PartialLODSignificance
419 Возвращает 0.0f
```

<a id="sym-664523"></a>

## TMassLODCalculator::CalculateLOD

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODCalculator.h, строка 425 · function

```
void TMassLODCalculator::CalculateLOD(FMassExecutionContext & Context,TConstArrayView<TViewerInfoFragment> ViewersInfoList,TArrayView<TLODFragment> LODList,TConstArrayView<TPerViewerInfoFragment> PerViewerInfoList)
```

AST · строки 425–530

```
430 Операция — static_assert(!bCalculateVisibility || FLODLogic::bDoVisibilityLogic, "FLODLogic must have bDoVisibilityLogic enabled to calculate visibility.");
431 Операция — static_assert(!bCalculateLODPerViewer || FLODLogic::bCalculateLODPerViewer, "FLODLogic must have bCalculateLODPerViewer enabled to calculate LOD Per viewer.");
432 Операция — static_assert(!bCalculateVisibilityPerViewer || (FLODLogic::bDoVisibilityLogic && FLODLogic::bStoreInfoPerViewer), "FLODLogic must have bDoVisibilityLogic and bStoreInfoPerViewer enabled to calculate visibility per viewer.");
433 Операция — static_assert(!bMaximizeCountPerViewer || FLODLogic::bMaximizeCountPerViewer, "FLODLogic must have bMaximizeCountPerViewer enabled to maximize count per viewer.");
435 Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
436   Если (UE::MassLOD::Debug::bLODCalculationsPaused)
438     Завершает вызов без значения
442 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
445   Объявляет — const TViewerInfoFragment& EntityViewersInfo = ViewersInfoList[EntityIt];
446   Объявляет — TLODFragment& EntityLOD = LODList[EntityIt];
447   Объявляет — const float ClosestDistanceToFrustum = GetClosestDistanceToFrustum<bCalculateVisibility>(EntityViewersInfo, FLT_MAX);
448   Объявляет — const EMassVisibility PrevVisibility = GetVisibility<bCalculateVisibility>(EntityLOD, EMassVisibility::Max);
449   Объявляет — const bool bIsVisibleByAViewer = CalculateVisibility(PrevVisibility == EMassVisibility::CanBeSeen, ClosestDistanceToFrustum);
450   Объявляет — bool bIsInAVisibleRange = false;
453   Записывает в EntityLOD.PrevLOD значение EntityLOD.LOD
454   Записывает в EntityLOD.LOD значение ComputeLODFromSettings<bCalculateVisibility>(EntityLOD.PrevLOD, EntityViewersInfo.ClosestViewerDistanceSq, bIsVisibleByAViewer, &bIsInAVisibleRange, RuntimeData)
457   Вызывает SetPrevVisibility<bCalculateVisibility>(EntityLOD, PrevVisibility)
458   Вызывает SetVisibility<bCalculateVisibility>(EntityLOD, bIsInAVisibleRange ? (bIsVisibleByAViewer ? EMassVisibility::CanBeSeen : EMassVisibility::CulledByFrustum) : EMassVisibility::CulledByDistance)
461   Объявляет — const float LODSignificance = AccumulateCountInRuntimeData<bCalculateVisibility, FLODLogic::bCalculateLODSignificance>(EntityLOD.LOD, EntityViewersInfo.ClosestViewerDistanceSq, bIsVisibleByAViewer, RuntimeData);
462   Вызывает SetLODSignificance<FLODLogic::bCalculateLODSignificance>(EntityLOD, LODSignificance)
465   Если (bCalculateLODPerViewer || bCalculateVisibilityPerViewer)
467     Объявляет — const TPerViewerInfoFragment& EntityPerViewerInfo = PerViewerInfoList[EntityIt];
469     Вызывает SetLODPerViewerNum<bCalculateLODPerViewer>(EntityLOD, Viewers.Num())
470     Вызывает SetPrevLODPerViewerNum<bCalculateLODPerViewer>(EntityLOD, Viewers.Num())
471     Вызывает SetVisibilityPerViewerNum<bCalculateVisibilityPerViewer>(EntityLOD, Viewers.Num())
472     Вызывает SetPrevVisibilityPerViewerNum<bCalculateVisibilityPerViewer>(EntityLOD, Viewers.Num())
474     Цикл — for (int ViewerIdx = 0; ViewerIdx < Viewers.Num(); ++ViewerIdx)
476       Объявляет — const FViewerLODInfo& Viewer = Viewers[ViewerIdx];
477       Если (Viewer.bClearData)
479         Вызывает SetLODPerViewer<bCalculateLODPerViewer>(EntityLOD, ViewerIdx, EMassLOD::Max)
480         Вызывает SetPrevLODPerViewer<bCalculateLODPerViewer>(EntityLOD, ViewerIdx, EMassLOD::Max)
481         Вызывает SetPrevVisibilityPerViewer<bCalculateVisibilityPerViewer>(EntityLOD, ViewerIdx, EMassVisibility::Max)
482         Вызывает SetVisibilityPerViewer<bCalculateVisibilityPerViewer>(EntityLOD, ViewerIdx, EMassVisibility::Max)
486       Если (bCalculateLocalViewers && !Viewer.bLocal)
488         Переходит к следующей итерации — continue;
491       Если (Viewer.Handle.IsValid())
493         Объявляет — const float DistanceToFrustum = GetDistanceToFrustum<bCalculateVisibilityPerViewer>(EntityPerViewerInfo, ViewerIdx, FLT_MAX);
494         Объявляет — const EMassVisibility PrevVisibilityPerViewer = GetVisibilityPerViewer<bCalculateVisibilityPerViewer>(EntityLOD, ViewerIdx, EMassVisibility::Max);
495         Объявляет — const bool bIsVisibleByViewer = CalculateVisibility(PrevVisibilityPerViewer == EMassVisibility::CanBeSeen, DistanceToFrustum);
496         Объявляет — bool bIsInVisibleRange = false;
498         Если (bCalculateLODPerViewer)
500           Объявляет — const float DistanceToViewerSq = GetDistanceToViewerSq<bCalculateLODPerViewer>(EntityPerViewerInfo, ViewerIdx, FLT_MAX);
501           Объявляет — const EMassLOD::Type PrevLODPerViewer = GetLODPerViewer<bCalculateLODPerViewer>(EntityLOD, ViewerIdx, EntityLOD.LOD);
504           Объявляет — const EMassLOD::Type LODPerViewer = ComputeLODFromSettings<bCalculateVisibilityPerViewer>(PrevLODPerViewer, DistanceToViewerSq, bIsVisibleByViewer, &bIsInVisibleRange, RuntimeData);
507           Вызывает SetPrevLODPerViewer<bCalculateLODPerViewer>(EntityLOD, ViewerIdx, PrevLODPerViewer)
508           Вызывает SetLODPerViewer<bCalculateLODPerViewer>(EntityLOD, ViewerIdx, LODPerViewer)
510           Если (bMaximizeCountPerViewer)
513             Вызывает AccumulateCountInRuntimeData<bCalculateVisibilityPerViewer, false>(LODPerViewer, DistanceToViewerSq, bIsVisibleByViewer, RuntimeDataPerViewer[ViewerIdx])
516         Иначе
516           Если (bCalculateVisibilityPerViewer)
519             Объявляет — const float DistanceToViewerSq = GetDistanceToViewerSq<bCalculateVisibilityPerViewer>(EntityPerViewerInfo, ViewerIdx, FLT_MAX);
520             Записывает в bIsInVisibleRange значение DistanceToViewerSq < RuntimeData.AdjustedVisibleLODDistanceSq[EMassLOD::Off]
524         Вызывает SetPrevVisibilityPerViewer<bCalculateVisibilityPerViewer>(EntityLOD, ViewerIdx, PrevVisibilityPerViewer)
525         Вызывает SetVisibilityPerViewer<bCalculateVisibilityPerViewer>(EntityLOD, ViewerIdx, bIsInVisibleRange ? (bIsVisibleByViewer ? EMassVisibility::CanBeSeen : EMassVisibility::CulledByFrustum) : EMassVisibility::CulledByDistance)
```

<a id="sym-664524"></a>

## TMassLODCalculator::AdjustDistancesFromCountForRuntimeData

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODCalculator.h, строка 534 · function

```
bool TMassLODCalculator::AdjustDistancesFromCountForRuntimeData(const TStaticArray<int32,EMassLOD::Max> & MaxCount,FMassLODRuntimeData & Data) const
```

AST · строки 534–642

```
536 Объявляет — int32 Count = 0;
537 Объявляет — int32 ProcessingLODIdx = EMassLOD::High;
539 Объявляет — bool bNeedAdjustments = false;
542 Цикл — for (int32 BucketLODIdx = 0; BucketLODIdx < EMassLOD::Max - 1; ++BucketLODIdx)
545   Если (ProcessingLODIdx < BucketLODIdx)
547     Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
549       Записывает в Data.LastCalculatedLODCount[ProcessingLODIdx] значение Count
553     Записывает в ProcessingLODIdx значение BucketLODIdx
556     Записывает в Count значение 0
560   Цикл — for (int32 BucketIdx = 0; BucketIdx < UE::MassLOD::MaxBucketsPerLOD; ++BucketIdx)
562     Если (bCalculateVisibility)
565       Обновляет Count операцией += с Data.VisibleBucketCounts[BucketLODIdx][BucketIdx]
567       Цикл с условием — while (Count > MaxCount[ProcessingLODIdx])
569         Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
571           Записывает в Data.LastCalculatedLODCount[ProcessingLODIdx] значение Count - Data.VisibleBucketCounts[BucketLODIdx][BucketIdx]
575         Операция — ProcessingLODIdx++
578         Записывает в Data.AdjustedBaseLODDistance[ProcessingLODIdx] значение BaseLODDistance[BucketLODIdx] + (static_cast<float>(BucketIdx) * BaseBucketSize[BucketLODIdx])
579         Записывает в Data.AdjustedBaseLODDistanceSq[ProcessingLODIdx] значение FMath::Square(Data.AdjustedBaseLODDistance[ProcessingLODIdx])
580         Записывает в Data.AdjustedVisibleLODDistance[ProcessingLODIdx] значение VisibleLODDistance[BucketLODIdx] + (static_cast<float>(BucketIdx) * VisibleBucketSize[BucketLODIdx])
581         Записывает в Data.AdjustedVisibleLODDistanceSq[ProcessingLODIdx] значение FMath::Square(Data.AdjustedVisibleLODDistance[ProcessingLODIdx])
584         Если (ProcessingLODIdx == EMassLOD::Off)
586           Возвращает true
590         Записывает в Count значение Data.VisibleBucketCounts[BucketLODIdx][BucketIdx]
592         Записывает в bNeedAdjustments значение true
597     Обновляет Count операцией += с Data.BaseBucketCounts[BucketLODIdx][BucketIdx]
600     Цикл с условием — while (Count > MaxCount[ProcessingLODIdx])
602       Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
604         Записывает в Data.LastCalculatedLODCount[ProcessingLODIdx] значение Count - Data.BaseBucketCounts[BucketLODIdx][BucketIdx]
608       Операция — ProcessingLODIdx++
611       Записывает в Data.AdjustedBaseLODDistance[ProcessingLODIdx] значение BaseLODDistance[BucketLODIdx] + (static_cast<float>(BucketIdx) * BaseBucketSize[BucketLODIdx])
612       Записывает в Data.AdjustedBaseLODDistanceSq[ProcessingLODIdx] значение FMath::Square(Data.AdjustedBaseLODDistance[ProcessingLODIdx])
613       Если (bCalculateVisibility)
615         Записывает в Data.AdjustedVisibleLODDistance[ProcessingLODIdx] значение VisibleLODDistance[BucketLODIdx] + (static_cast<float>(BucketIdx) * VisibleBucketSize[BucketLODIdx])
616         Записывает в Data.AdjustedVisibleLODDistanceSq[ProcessingLODIdx] значение FMath::Square(Data.AdjustedVisibleLODDistance[ProcessingLODIdx])
620       Если (ProcessingLODIdx == EMassLOD::Off)
622         Возвращает true
626       Записывает в Count значение Data.BaseBucketCounts[BucketLODIdx][BucketIdx]
628       Записывает в bNeedAdjustments значение true
633 Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
634   Если (ProcessingLODIdx < EMassLOD::Max - 1)
637     Записывает в Data.LastCalculatedLODCount[ProcessingLODIdx] значение Count
641 Возвращает bNeedAdjustments
```

<a id="sym-664525"></a>

## TMassLODCalculator::AdjustDistancesFromCount

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODCalculator.h, строка 647 · function

```
bool TMassLODCalculator::AdjustDistancesFromCount()
```

AST · строки 647–669

```
649 Операция — static_assert(!bCalculateVisibility || FLODLogic::bDoVisibilityLogic, "FLODLogic must have bDoVisibilityLogic enabled to calculate visibility.");
650 Операция — static_assert(!bCalculateVisibilityPerViewer || (FLODLogic::bDoVisibilityLogic && FLODLogic::bStoreInfoPerViewer), "FLODLogic must have bDoVisibilityLogic and bStoreInfoPerViewer enabled to calculate visibility per viewer.");
651 Операция — static_assert(!bMaximizeCountPerViewer || FLODLogic::bMaximizeCountPerViewer, "FLODLogic must have bMaximizeCountPerViewer enabled to maximize count per viewer.");
653 Объявляет — bool bDistanceAdjusted = false;
654 Если (bMaximizeCountPerViewer)
656   Цикл — for (int ViewerIdx = 0; ViewerIdx < Viewers.Num(); ++ViewerIdx)
658     Если (!Viewers[ViewerIdx].Handle.IsValid())
660       Переходит к следующей итерации — continue;
663     Обновляет bDistanceAdjusted операцией |= с AdjustDistancesFromCountForRuntimeData<bCalculateVisibilityPerViewer>(LODMaxCountPerViewer, RuntimeDataPerViewer[ViewerIdx])
667 Обновляет bDistanceAdjusted операцией |= с AdjustDistancesFromCountForRuntimeData<bCalculateVisibility>(LODMaxCount, RuntimeData)
668 Возвращает bDistanceAdjusted
```

<a id="sym-664526"></a>

## TMassLODCalculator::AdjustLODFromCount

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODCalculator.h, строка 674 · function

```
void TMassLODCalculator::AdjustLODFromCount(FMassExecutionContext & Context,TConstArrayView<TViewerInfoFragment> ViewersInfoList,TArrayView<TLODFragment> LODList,TConstArrayView<TPerViewerInfoFragment> PerViewerInfoList)
```

AST · строки 674–760

```
679 Операция — static_assert(!bCalculateVisibility || FLODLogic::bDoVisibilityLogic, "FLODLogic must have bDoVisibilityLogic enabled to calculate visibility.");
680 Операция — static_assert(!bCalculateLODPerViewer || FLODLogic::bCalculateLODPerViewer, "FLODLogic must have bCalculateLODPerViewer enabled to calculate LOD Per viewer.");
681 Операция — static_assert(!bCalculateVisibilityPerViewer || (FLODLogic::bDoVisibilityLogic && FLODLogic::bStoreInfoPerViewer), "FLODLogic must have bDoVisibilityLogic and bStoreInfoPerViewer enabled to calculate visibility per viewer.");
682 Операция — static_assert(!bMaximizeCountPerViewer || FLODLogic::bMaximizeCountPerViewer, "FLODLogic must have bMaximizeCountPerViewer enabled to maximize count per viewer.");
685 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
687   Объявляет — const TViewerInfoFragment& EntityViewersInfo = ViewersInfoList[EntityIt];
688   Объявляет — TLODFragment& EntityLOD = LODList[EntityIt];
689   Объявляет — EMassLOD::Type HighestViewerLOD = EMassLOD::Off;
690   Если (bMaximizeCountPerViewer)
692     Объявляет — const TPerViewerInfoFragment& EntityPerViewerInfo = PerViewerInfoList[EntityIt];
694     Цикл — for (int ViewerIdx = 0; ViewerIdx < Viewers.Num(); ++ViewerIdx)
696       Объявляет — const FViewerLODInfo& Viewer = Viewers[ViewerIdx];
697       Если (!Viewer.Handle.IsValid())
699         Переходит к следующей итерации — continue;
703       Если (bCalculateLocalViewers && !Viewer.bLocal)
705         Переходит к следующей итерации — continue;
708       Объявляет — const float DistanceToViewerSq = GetDistanceToViewerSq<bMaximizeCountPerViewer>(EntityPerViewerInfo, ViewerIdx, FLT_MAX);
710       Объявляет — const bool bIsVisibleByViewer = GetPrevVisibilityPerViewer<bCalculateVisibilityPerViewer>(EntityLOD, ViewerIdx, EMassVisibility::Max) == EMassVisibility::CanBeSeen;
711       Объявляет — EMassLOD::Type LODPerViewer = GetLODPerViewer<bCalculateLODPerViewer>(EntityLOD, ViewerIdx, EntityLOD.LOD);
713       Записывает в LODPerViewer значение ComputeLODFromSettings<bCalculateVisibilityPerViewer>(LODPerViewer, DistanceToViewerSq, bIsVisibleByViewer, nullptr, RuntimeDataPerViewer[ViewerIdx])
715       Если (LODPerViewer < HighestViewerLOD)
717         Записывает в HighestViewerLOD значение LODPerViewer
720       Вызывает SetLODPerViewer<bCalculateLODPerViewer>(EntityLOD, ViewerIdx, LODPerViewer)
725   Объявляет — const bool bIsVisibleByAViewer = GetPrevVisibility<bCalculateVisibility>(EntityLOD, EMassVisibility::Max) == EMassVisibility::CanBeSeen;
726   Объявляет — EMassLOD::Type NewLOD = ComputeLODFromSettings<bCalculateVisibility>(EntityLOD.PrevLOD, EntityViewersInfo.ClosestViewerDistanceSq, bIsVisibleByAViewer, nullptr, RuntimeData);
729   Если (bMaximizeCountPerViewer && NewLOD > HighestViewerLOD)
731     Записывает в NewLOD значение HighestViewerLOD
733   Если (EntityLOD.LOD != NewLOD)
735     Записывает в EntityLOD.LOD значение NewLOD
736     Если (FLODLogic::bCalculateLODSignificance)
738       Объявляет — float LODSignificance = 0.f;
739       Если (NewLOD == EMassLOD::Off)
741         Записывает в LODSignificance значение float(EMassLOD::Off)
743       Иначе
745         Объявляет — const TStaticArray<float, EMassLOD::Max>& AdjustedLODDistance = bCalculateVisibility && bIsVisibleByAViewer ? RuntimeData.AdjustedVisibleLODDistance : RuntimeData.AdjustedBaseLODDistance;
748         Объявляет — const float DistanceBetweenLODThresholdAndEntity = FMath::Max(FMath::Sqrt(EntityViewersInfo.ClosestViewerDistanceSq) - AdjustedLODDistance[NewLOD], 0.f);
751         Объявляет — const float AdjustedDistanceBetweenCurrentLODAndNext = AdjustedLODDistance[NewLOD + 1] - AdjustedLODDistance[NewLOD];
752         Объявляет — const float PartialLODSignificance = DistanceBetweenLODThresholdAndEntity / AdjustedDistanceBetweenCurrentLODAndNext;
753         Записывает в LODSignificance значение float(NewLOD) + PartialLODSignificance
756       Вызывает SetLODSignificance<FLODLogic::bCalculateLODSignificance>(EntityLOD, LODSignificance)
```

<a id="sym-664527"></a>

## TMassLODCalculator::ForceOffLOD

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODCalculator.h, строка 764 · function

```
void TMassLODCalculator::ForceOffLOD(FMassExecutionContext & Context,TArrayView<TLODFragment> LODList)
```

AST · строки 764–796

```
766 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
768   Объявляет — TLODFragment& EntityLOD = LODList[EntityIt];
771   Записывает в EntityLOD.PrevLOD значение EntityLOD.LOD
772   Записывает в EntityLOD.LOD значение EMassLOD::Off
775   Вызывает SetPrevVisibility<FLODLogic::bDoVisibilityLogic>(EntityLOD, EMassVisibility::Max)
776   Вызывает SetVisibility<FLODLogic::bDoVisibilityLogic>(EntityLOD, EMassVisibility::Max)
778   Если (FLODLogic::bStoreInfoPerViewer)
780     Цикл — for (int ViewerIdx = 0; ViewerIdx < Viewers.Num(); ++ViewerIdx)
782       Если (!Viewers[ViewerIdx].Handle.IsValid())
784         Переходит к следующей итерации — continue;
787       Вызывает SetLODPerViewer<FLODLogic::bCalculateLODPerViewer>(EntityLOD, ViewerIdx, EMassLOD::Off)
788       Вызывает SetPrevLODPerViewer<FLODLogic::bCalculateLODPerViewer>(EntityLOD, ViewerIdx, EMassLOD::Off)
789       Вызывает SetPrevVisibilityPerViewer<FLODLogic::bDoVisibilityLogic && FLODLogic::bStoreInfoPerViewer>(EntityLOD, ViewerIdx, EMassVisibility::Max)
790       Вызывает SetVisibilityPerViewer<FLODLogic::bDoVisibilityLogic && FLODLogic::bStoreInfoPerViewer>(EntityLOD, ViewerIdx, EMassVisibility::Max)
794   Вызывает SetLODSignificance<FLODLogic::bCalculateLODSignificance>(EntityLOD, float(EMassLOD::Off))
```

<a id="sym-664528"></a>

## TMassLODCalculator::DebugDisplayLOD

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODCalculator.h, строка 801 · function

```
void TMassLODCalculator::DebugDisplayLOD(FMassExecutionContext & Context,TConstArrayView<TLODFragment> LODList,TConstArrayView<TTransformFragment> LocationList,UWorld * World)
```

AST · строки 801–810

```
803 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
805   Объявляет — const TTransformFragment& EntityLocation = LocationList[EntityIt];
806   Объявляет — const TLODFragment& EntityLOD = LODList[EntityIt];
807   Объявляет — int32 LODIdx = (int32)EntityLOD.LOD;
808   Вызывает DrawDebugSolidBox(World, EntityLocation.GetTransform().GetLocation() + FVector(0.0f, 0.0f, 120.0f), FVector(25.0f), UE::MassLOD::LODColors[LODIdx])
```

<a id="sym-664529"></a>

## TMassLODCalculator::DebugDisplaySignificantLOD

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODCalculator.h, строка 814 · function

```
void TMassLODCalculator::DebugDisplaySignificantLOD(FMassExecutionContext & Context,TConstArrayView<TLODFragment> LODList,TConstArrayView<TTransformFragment> LocationList,UWorld * World,const float MaxLODSignificance)
```

AST · строки 814–826

```
816 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
818   Объявляет — const TLODFragment& EntityLOD = LODList[EntityIt];
819   Если (EntityLOD.LODSignificance <= MaxLODSignificance)
821     Объявляет — const TTransformFragment& EntityLocation = LocationList[EntityIt];
822     Объявляет — int32 LODIdx = (int32)EntityLOD.LOD;
823     Вызывает DrawDebugSolidBox(World, EntityLocation.GetTransform().GetLocation() + FVector(0.0f, 0.0f, 120.0f), FVector(25.0f), UE::MassLOD::LODColors[LODIdx])
```

<a id="sym-664530"></a>

## TMassLODCalculator::VisLogLOD

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODCalculator.h, строка 830 · function

```
void TMassLODCalculator::VisLogLOD(FMassExecutionContext & Context,TConstArrayView<TLODFragment> LODList,TConstArrayView<TTransformFragment> LocationList,UObject * LogOwner)
```

AST · строки 830–841

```
832 Ветка препроцессора — #if ENABLE_VISUAL_LOG
833   Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
835     Объявляет — const TTransformFragment& EntityLocation = LocationList[EntityIt];
836     Объявляет — const TLODFragment& EntityLOD = LODList[EntityIt];
837     Объявляет — int32 LODIdx = (int32)EntityLOD.LOD;
838     Вызывает UE_VLOG_LOCATION(LogOwner, LogMassLOD, Verbose, EntityLocation.GetTransform().GetLocation(), 20.0f, UE::MassLOD::LODColors[LODIdx], TEXT("%s %d"), *Context.GetEntity(EntityIt).DebugGetDescription(), LODIdx)
```

<a id="sym-664531"></a>

## TMassLODCalculator::VisLogSignificantLOD

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODCalculator.h, строка 845 · function

```
void TMassLODCalculator::VisLogSignificantLOD(FMassExecutionContext & Context,TConstArrayView<TLODFragment> LODList,TConstArrayView<TTransformFragment> LocationList,UObject * LogOwner,const float MaxLODSignificance)
```

AST · строки 845–859

```
847 Ветка препроцессора — #if ENABLE_VISUAL_LOG
848   Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
850     Объявляет — const TLODFragment& EntityLOD = LODList[EntityIt];
851     Если (EntityLOD.LODSignificance <= MaxLODSignificance)
853       Объявляет — const TTransformFragment& EntityLocation = LocationList[EntityIt];
854       Объявляет — int32 LODIdx = (int32)EntityLOD.LOD;
855       Вызывает UE_VLOG_LOCATION(LogOwner, LogMassLOD, Verbose, EntityLocation.GetTransform().GetLocation(), 20, UE::MassLOD::LODColors[LODIdx], TEXT("%s %d"), *Context.GetEntity(EntityIt).DebugGetDescription(), LODIdx)
```

<a id="sym-664532"></a>

## TMassLODCalculator::ComputeLODFromSettings

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODCalculator.h, строка 864 · function

```
EMassLOD::Type TMassLODCalculator::ComputeLODFromSettings(const EMassLOD::Type PrevLOD,const float DistanceToViewerSq,const bool bIsVisible,bool * bIsInAVisibleRange,const FMassLODRuntimeData & Data) const
```

AST · строки 864–895

```
866 Объявляет — const TStaticArray<float, EMassLOD::Max>& AdjustedLODDistanceSq = bCalculateVisibility && bIsVisible ? Data.AdjustedVisibleLODDistanceSq : Data.AdjustedBaseLODDistanceSq;
867 Объявляет — int32 LODDistIdx = EMassLOD::Max - 1;
868 Цикл — for (; LODDistIdx > 0; LODDistIdx--)
870   Если (DistanceToViewerSq >= AdjustedLODDistanceSq[LODDistIdx])
873     Если (PrevLOD != EMassLOD::Max && (PrevLOD - (EMassLOD::Type)LODDistIdx) == 1)
875       Объявляет — const TStaticArray<float, EMassLOD::Max>& AdjustedLODDistance = bCalculateVisibility && bIsVisible ? Data.AdjustedVisibleLODDistance : Data.AdjustedBaseLODDistance;
876       Объявляет — float HysteresisDistance = FMath::Lerp(AdjustedLODDistance[LODDistIdx], AdjustedLODDistance[LODDistIdx + 1], 1.f - BufferHysteresisOnDistanceRatio);
877       Если (DistanceToViewerSq >= FMath::Square(HysteresisDistance))
880         Записывает в LODDistIdx значение PrevLOD
884     Выходит из ближайшего цикла или switch — break;
888 Объявляет — EMassLOD::Type NewLOD = (EMassLOD::Type)LODDistIdx;
889 Если (bCalculateVisibility && bIsInAVisibleRange)
891   Записывает в *bIsInAVisibleRange значение bIsVisible ? (NewLOD != EMassLOD::Off) : (DistanceToViewerSq < Data.AdjustedVisibleLODDistanceSq[EMassLOD::Off])
894 Возвращает NewLOD
```

<a id="sym-664533"></a>

## TMassLODCollector::TMassLODCollector

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODCollector.h, строка 18 · function

```
TMassLODCollector::TMassLODCollector()
```

AST · строки 18–20

```
19 Инициализирует — : FMassLODBaseLogic(/*bShouldBuildFrustumData=*/FLODLogic::bDoVisibilityLogic)
20 Пустое тело функции.
```

<a id="sym-664534"></a>

## TMassLODCollector::PrepareExecution

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODCollector.h, строка 26 · prototype

```
void TMassLODCollector::PrepareExecution(TConstArrayView<FViewerInfo> Viewers)
```

[Разбор связанной реализации](symbols-0665.md#sym-664537)

Комментарий исходника

```
Prepares execution for the current frame, needed to be called before every execution
@Param Viewers is the array of all the known viewers
```

<a id="sym-664535"></a>

## TMassLODCollector::CollectLODInfo

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODCollector.h, строка 39 · function

```
void TMassLODCollector::CollectLODInfo(FMassExecutionContext & Context,TConstArrayView<TTransformFragment> TransformList,TArrayView<TViewerInfoFragment> ViewersInfoList)
```

AST · строки 39–50

```
43 Вызывает CollectLODInfo<TTransformFragment, TViewerInfoFragment, /*TPerViewerInfoFragment*/void*, bCollectLocalViewers, bCollectDistanceToFrustum, /*bCollectDistancePerViewer*/false, /*bCollectDistanceToFrustumPerViewer*/false>(Context, TransformList, ViewersInfoList, TArrayView<void*>())
```

<a id="sym-664536"></a>

## TMassLODCollector::CollectLODInfo

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODCollector.h, строка 69 · prototype

```
void TMassLODCollector::CollectLODInfo(FMassExecutionContext & Context,TConstArrayView<TTransformFragment> TransformList,TArrayView<TViewerInfoFragment> ViewersInfoList,TArrayView<TPerViewerInfoFragment> PerViewerInfoList)
```

[Разбор связанной реализации](symbols-0665.md#sym-664538)

<a id="sym-664537"></a>

## TMassLODCollector::PrepareExecution

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODCollector.h, строка 76 · function

```
void TMassLODCollector::PrepareExecution(TConstArrayView<FViewerInfo> ViewersInfo)
```

Передаёт управление CacheViewerInformation с аргументами ViewersInfo. Сам вызов записан как отдельная инструкция.

AST · строки 76–79

```
78 Вызывает CacheViewerInformation(ViewersInfo)
```

<a id="sym-664538"></a>

## TMassLODCollector::CollectLODInfo

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODCollector.h, строка 89 · function

```
void TMassLODCollector::CollectLODInfo(FMassExecutionContext & Context,TConstArrayView<TTransformFragment> TransformList,TArrayView<TViewerInfoFragment> ViewersInfoList,TArrayView<TPerViewerInfoFragment> PerViewerInfoList)
```

AST · строки 89–145

```
94 Объявляет — static TPerViewerInfoFragment DummyFragment;
95 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
97   Объявляет — float ClosestViewerDistanceSq = FLT_MAX;
98   Объявляет — float ClosestDistanceToFrustum = FLT_MAX;
99   Объявляет — const TTransformFragment& EntityTransform = TransformList[EntityIt];
100   Объявляет — TViewerInfoFragment& EntityViewerInfo = ViewersInfoList[EntityIt];
101   Объявляет — TPerViewerInfoFragment& EntityInfoPerViewer = FLODLogic::bStoreInfoPerViewer ? PerViewerInfoList[EntityIt] : DummyFragment;
103   Вызывает SetDistanceToViewerSqNum<bCollectDistancePerViewer>(EntityInfoPerViewer, Viewers.Num())
104   Вызывает SetDistanceToFrustumNum<bCollectDistanceToFrustumPerViewer>(EntityInfoPerViewer, Viewers.Num())
105   Цикл — for (int ViewerIdx = 0; ViewerIdx < Viewers.Num(); ++ViewerIdx)
107     Объявляет — const FViewerLODInfo& Viewer = Viewers[ViewerIdx];
108     Если (Viewer.bClearData)
110       Вызывает SetDistanceToViewerSq<bCollectDistancePerViewer>(EntityInfoPerViewer, ViewerIdx, FLT_MAX)
111       Вызывает SetDistanceToFrustum<bCollectDistanceToFrustumPerViewer>(EntityInfoPerViewer, ViewerIdx, FLT_MAX)
115     Если (bCollectLocalViewers && !Viewer.bLocal)
117       Переходит к следующей итерации — continue;
120     Если (Viewer.Handle.IsValid())
122       Объявляет — const FVector& EntityLocation = EntityTransform.GetTransform().GetLocation();
123       Объявляет — const FVector ViewerToEntity = EntityLocation - Viewer.Location;
124       Объявляет — const float DistanceToViewerSq = static_cast<float>(ViewerToEntity.SizeSquared());
125       Если (ClosestViewerDistanceSq > DistanceToViewerSq)
127         Записывает в ClosestViewerDistanceSq значение DistanceToViewerSq
129       Вызывает SetDistanceToViewerSq<bCollectDistancePerViewer>(EntityInfoPerViewer, ViewerIdx, DistanceToViewerSq)
131       Если (bCollectDistanceToFrustum)
133         Объявляет — const float DistanceToFrustum = Viewer.Frustum.DistanceTo(EntityLocation);
134         Вызывает SetDistanceToFrustum<bCollectDistanceToFrustumPerViewer>(EntityInfoPerViewer, ViewerIdx, DistanceToFrustum)
135         Если (ClosestDistanceToFrustum > DistanceToFrustum)
137           Записывает в ClosestDistanceToFrustum значение DistanceToFrustum
142   Записывает в EntityViewerInfo.ClosestViewerDistanceSq значение ClosestViewerDistanceSq
143   Вызывает SetClosestDistanceToFrustum<bCollectDistanceToFrustum>(EntityViewerInfo, ClosestDistanceToFrustum)
```

<a id="sym-664539"></a>

## UMassLODCollectorProcessor::UMassLODCollectorProcessor

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODCollectorProcessor.h, строка 31 · prototype

```
UMassLODCollectorProcessor::UMassLODCollectorProcessor()
```

[Разбор связанной реализации](symbols-0665.md#sym-664422)

<a id="sym-664540"></a>

## UMassLODCollectorProcessor::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODCollectorProcessor.h, строка 34 · prototype

```
void UMassLODCollectorProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0665.md#sym-664423)

<a id="sym-664541"></a>

## UMassLODCollectorProcessor::Execute

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODCollectorProcessor.h, строка 35 · prototype

```
void UMassLODCollectorProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0665.md#sym-664431)

<a id="sym-664542"></a>

## UMassLODCollectorProcessor::CollectLODForChunk

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODCollectorProcessor.h, строка 38 · prototype

```
void UMassLODCollectorProcessor::CollectLODForChunk(FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0665.md#sym-664425)

<a id="sym-664543"></a>

## UMassLODCollectorProcessor::ExecuteInternal

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODCollectorProcessor.h, строка 41 · prototype

```
void UMassLODCollectorProcessor::ExecuteInternal(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0665.md#sym-664426)

<a id="sym-664544"></a>

## UMassLODDistanceCollectorProcessor::UMassLODDistanceCollectorProcessor

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODDistanceCollectorProcessor.h, строка 25 · prototype

```
UMassLODDistanceCollectorProcessor::UMassLODDistanceCollectorProcessor()
```

[Разбор связанной реализации](symbols-0665.md#sym-664432)

<a id="sym-664545"></a>

## UMassLODDistanceCollectorProcessor::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODDistanceCollectorProcessor.h, строка 28 · prototype

```
void UMassLODDistanceCollectorProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0665.md#sym-664433)

<a id="sym-664546"></a>

## UMassLODDistanceCollectorProcessor::Execute

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODDistanceCollectorProcessor.h, строка 29 · prototype

```
void UMassLODDistanceCollectorProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0665.md#sym-664441)

<a id="sym-664547"></a>

## UMassLODDistanceCollectorProcessor::CollectLODForChunk

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODDistanceCollectorProcessor.h, строка 32 · prototype

```
void UMassLODDistanceCollectorProcessor::CollectLODForChunk(FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0665.md#sym-664435)

<a id="sym-664548"></a>

## UMassLODDistanceCollectorProcessor::ExecuteInternal

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODDistanceCollectorProcessor.h, строка 35 · prototype

```
void UMassLODDistanceCollectorProcessor::ExecuteInternal(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0665.md#sym-664436)

<a id="sym-664549"></a>

## FMassVariableTickChunkFragment::ShouldTickThisFrame

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODFragments.h, строка 55 · function

```
bool FMassVariableTickChunkFragment::ShouldTickThisFrame() const
```

AST · строки 55–58

```
57 Возвращает bShouldTickThisFrame
```

<a id="sym-664550"></a>

## FMassVariableTickChunkFragment::GetTimeUntilNextTick

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODFragments.h, строка 60 · function

```
float FMassVariableTickChunkFragment::GetTimeUntilNextTick() const
```

AST · строки 60–63

```
62 Возвращает TimeUntilNextTick
```

<a id="sym-664551"></a>

## FMassVariableTickChunkFragment::GetLastChunkSerialModificationNumber

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODFragments.h, строка 65 · function

```
int32 FMassVariableTickChunkFragment::GetLastChunkSerialModificationNumber() const
```

AST · строки 65–68

```
67 Возвращает LastChunkSerialModificationNumber
```

<a id="sym-664552"></a>

## FMassVariableTickChunkFragment::GetLOD

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODFragments.h, строка 70 · function

```
EMassLOD::Type FMassVariableTickChunkFragment::GetLOD() const
```

AST · строки 70–73

```
72 Возвращает LOD
```

<a id="sym-664553"></a>

## FMassVariableTickChunkFragment::SetLOD

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODFragments.h, строка 75 · function

```
void FMassVariableTickChunkFragment::SetLOD(EMassLOD::Type InLOD)
```

AST с фрагментами · строки 75–79

```
77 Обновляет checkf(LOD == EMassLOD::Max, TEXT("Chunk LOD should never change, it is allowed to only set it once")) операцией LOD = с InLOD
```

<a id="sym-664554"></a>

## FMassVariableTickChunkFragment::Update

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODFragments.h, строка 81 · function

```
void FMassVariableTickChunkFragment::Update(const bool bInShouldTickThisFrame,const float InTimeUntilNextTick,int32 ChunkSerialModificationNumber)
```

AST · строки 81–86

```
83 Записывает в bShouldTickThisFrame значение bInShouldTickThisFrame
84 Записывает в TimeUntilNextTick значение InTimeUntilNextTick
85 Записывает в LastChunkSerialModificationNumber значение ChunkSerialModificationNumber
```

<a id="sym-664555"></a>

## FMassVisualizationChunkFragment::AreAnyEntitiesVisibleInChunk

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODFragments.h, строка 147 · function

```
bool FMassVisualizationChunkFragment::AreAnyEntitiesVisibleInChunk(const FMassExecutionContext & Context)
```

AST · строки 147–151

```
149 Объявляет — const FMassVisualizationChunkFragment* ChunkFragment = Context.GetChunkFragmentPtr<FMassVisualizationChunkFragment>();
150 Возвращает ChunkFragment == nullptr || ChunkFragment->AreAnyEntitiesVisible()
```

<a id="sym-664556"></a>

## FMassVisualizationChunkFragment::AreAnyEntitiesVisible

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODFragments.h, строка 158 · function

```
bool FMassVisualizationChunkFragment::AreAnyEntitiesVisible() const
```

AST · строки 158–161

```
160 Возвращает (Visibility != EMassVisibility::CulledByDistance && Visibility != EMassVisibility::CulledByFrustum) || bContainsNewlyVisibleEntity
```

<a id="sym-664557"></a>

## FMassVisualizationChunkFragment::IsChunkHandledThisFrame

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODFragments.h, строка 172 · function

```
bool FMassVisualizationChunkFragment::IsChunkHandledThisFrame(const FMassExecutionContext & Context)
```

AST · строки 172–176

```
174 Объявляет — const FMassVisualizationChunkFragment* ChunkFragment = Context.GetChunkFragmentPtr<FMassVisualizationChunkFragment>();
175 Возвращает ChunkFragment != nullptr && ChunkFragment->ShouldUpdateVisualization()
```

<a id="sym-664558"></a>

## FMassVisualizationChunkFragment::ShouldUpdateVisualizationForChunk

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODFragments.h, строка 187 · function

```
bool FMassVisualizationChunkFragment::ShouldUpdateVisualizationForChunk(const FMassExecutionContext & Context)
```

AST · строки 187–191

```
189 Объявляет — const FMassVisualizationChunkFragment* ChunkFragment = Context.GetChunkFragmentPtr<FMassVisualizationChunkFragment>();
190 Возвращает ChunkFragment == nullptr || ChunkFragment->ShouldUpdateVisualization()
```

<a id="sym-664559"></a>

## FMassVisualizationChunkFragment::ShouldUpdateVisualization

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODFragments.h, строка 199 · function

```
bool FMassVisualizationChunkFragment::ShouldUpdateVisualization() const
```

AST · строки 199–202

```
201 Возвращает Visibility != EMassVisibility::CulledByDistance || DeltaTime <= 0.0f
```

<a id="sym-664560"></a>

## FMassVisualizationChunkFragment::SetContainsNewlyVisibleEntity

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODFragments.h, строка 204 · function

```
void FMassVisualizationChunkFragment::SetContainsNewlyVisibleEntity(bool bInContainsNewlyVisibleEntity)
```

AST · строки 204–211

```
206 Если (bInContainsNewlyVisibleEntity)
208   Вызывает checkfSlow(Visibility != EMassVisibility::CanBeSeen, TEXT("Something is not adding up, how can an entity be newly visible in a can be seen chunk?"))
209   Записывает в bContainsNewlyVisibleEntity значение true
```

<a id="sym-664561"></a>

## FMassVisualizationChunkFragment::SetVisibility

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODFragments.h, строка 213 · function

```
void FMassVisualizationChunkFragment::SetVisibility(const EMassVisibility InVisibility)
```

AST · строки 213–217

```
215 Вызывает checkf(Visibility == EMassVisibility::Max, TEXT("Chunk visibility should never change, it is allowed to only set it once"))
216 Записывает в Visibility значение InVisibility
```

<a id="sym-664562"></a>

## FMassVisualizationChunkFragment::GetVisibility

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODFragments.h, строка 219 · function

```
EMassVisibility FMassVisualizationChunkFragment::GetVisibility() const
```

AST · строки 219–222

```
221 Возвращает Visibility
```

<a id="sym-664563"></a>

## FMassVisualizationChunkFragment::GetDeltaTime

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODFragments.h, строка 224 · function

```
float FMassVisualizationChunkFragment::GetDeltaTime() const
```

AST · строки 224–227

```
226 Возвращает DeltaTime
```

<a id="sym-664564"></a>

## FMassVisualizationChunkFragment::Update

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODFragments.h, строка 229 · function

```
void FMassVisualizationChunkFragment::Update(float InDeltaTime)
```

AST · строки 229–233

```
231 Записывает в bContainsNewlyVisibleEntity значение false
232 Записывает в DeltaTime значение InDeltaTime
```

<a id="sym-664565"></a>

## FMassLODBaseLogic::FMassLODBaseLogic

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODLogic.h, строка 165 · function

```
FMassLODBaseLogic::FMassLODBaseLogic(bool bShouldBuildFrustumData)
```

AST · строки 165–167

```
166 Инициализирует — : bBuildFrustumData(bShouldBuildFrustumData)
167 Пустое тело функции.
```

<a id="sym-664566"></a>

## FMassLODBaseLogic::CacheViewerInformation

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODLogic.h, строка 170 · prototype

```
UE_API void FMassLODBaseLogic::CacheViewerInformation(TConstArrayView<FViewerInfo> ViewerInfos)
```

[Разбор связанной реализации](symbols-0665.md#sym-664442)

<a id="sym-664567"></a>

## FMassLODBaseLogic::DECLARE_CONDITIONAL_MEMBER_ARRAY_ACCESSORS

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODLogic.h, строка 173 · prototype

```
FMassLODBaseLogic::DECLARE_CONDITIONAL_MEMBER_ARRAY_ACCESSORS(Condition,EMassLOD::Type,LODPerViewer)
```

[Одноимённые определения макроса](macros.md#macro-246)

Комментарий исходника

```
Per viewer LOD information conditional fragment accessors
```

<a id="sym-664568"></a>

## FMassLODBaseLogic::DECLARE_CONDITIONAL_MEMBER_ARRAY_ACCESSORS

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODLogic.h, строка 174 · prototype

```
FMassLODBaseLogic::DECLARE_CONDITIONAL_MEMBER_ARRAY_ACCESSORS(Condition,EMassLOD::Type,PrevLODPerViewer)
```

[Одноимённые определения макроса](macros.md#macro-246)

<a id="sym-664569"></a>

## FMassLODBaseLogic::DECLARE_CONDITIONAL_MEMBER_ACCESSORS

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODLogic.h, строка 177 · prototype

```
FMassLODBaseLogic::DECLARE_CONDITIONAL_MEMBER_ACCESSORS(Condition,float,LODSignificance)
```

[Одноимённые определения макроса](macros.md#macro-245)

Комментарий исходника

```
LOD Significance conditional fragment accessors
```

<a id="sym-664570"></a>

## FMassLODBaseLogic::DECLARE_CONDITIONAL_MEMBER_ACCESSORS

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODLogic.h, строка 180 · prototype

```
FMassLODBaseLogic::DECLARE_CONDITIONAL_MEMBER_ACCESSORS(Condition,float,ClosestDistanceToFrustum)
```

[Одноимённые определения макроса](macros.md#macro-245)

Комментарий исходника

```
Visibility conditional fragment accessors
```

<a id="sym-664571"></a>

## FMassLODBaseLogic::DECLARE_CONDITIONAL_MEMBER_ACCESSORS

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODLogic.h, строка 181 · prototype

```
FMassLODBaseLogic::DECLARE_CONDITIONAL_MEMBER_ACCESSORS(Condition,EMassVisibility,Visibility)
```

[Одноимённые определения макроса](macros.md#macro-245)

<a id="sym-664572"></a>

## FMassLODBaseLogic::DECLARE_CONDITIONAL_MEMBER_ACCESSORS

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODLogic.h, строка 182 · prototype

```
FMassLODBaseLogic::DECLARE_CONDITIONAL_MEMBER_ACCESSORS(Condition,EMassVisibility,PrevVisibility)
```

[Одноимённые определения макроса](macros.md#macro-245)

<a id="sym-664573"></a>

## FMassLODBaseLogic::DECLARE_CONDITIONAL_MEMBER_ARRAY_ACCESSORS

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODLogic.h, строка 185 · prototype

```
FMassLODBaseLogic::DECLARE_CONDITIONAL_MEMBER_ARRAY_ACCESSORS(Condition,float,DistanceToViewerSq)
```

[Одноимённые определения макроса](macros.md#macro-246)

Комментарий исходника

```
Per viewer distance conditional fragment accessors
```

<a id="sym-664574"></a>

## FMassLODBaseLogic::DECLARE_CONDITIONAL_MEMBER_ARRAY_ACCESSORS

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODLogic.h, строка 188 · prototype

```
FMassLODBaseLogic::DECLARE_CONDITIONAL_MEMBER_ARRAY_ACCESSORS(Condition,float,DistanceToFrustum)
```

[Одноимённые определения макроса](macros.md#macro-246)

Комментарий исходника

```
Per viewer visibility conditional fragment accessors
```

<a id="sym-664575"></a>

## FMassLODBaseLogic::DECLARE_CONDITIONAL_MEMBER_ARRAY_ACCESSORS

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODLogic.h, строка 189 · prototype

```
FMassLODBaseLogic::DECLARE_CONDITIONAL_MEMBER_ARRAY_ACCESSORS(Condition,EMassVisibility,VisibilityPerViewer)
```

[Одноимённые определения макроса](macros.md#macro-246)

<a id="sym-664576"></a>

## FMassLODBaseLogic::DECLARE_CONDITIONAL_MEMBER_ARRAY_ACCESSORS

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODLogic.h, строка 190 · prototype

```
FMassLODBaseLogic::DECLARE_CONDITIONAL_MEMBER_ARRAY_ACCESSORS(Condition,EMassVisibility,PrevVisibilityPerViewer)
```

[Одноимённые определения макроса](macros.md#macro-246)

<a id="sym-664577"></a>

## FViewerInfo::FViewerInfo

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODSubsystem.h, строка 35 · prototype

```
FViewerInfo::FViewerInfo()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-664578"></a>

## FViewerInfo::FViewerInfo

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODSubsystem.h, строка 37 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FViewerInfo::FViewerInfo(const FViewerInfo & Other)
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-664579"></a>

## FViewerInfo::Reset

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODSubsystem.h, строка 63 · prototype

```
void FViewerInfo::Reset()
```

[Разбор связанной реализации](symbols-0665.md#sym-664471)

<a id="sym-664580"></a>

## FViewerInfo::IsLocal

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODSubsystem.h, строка 65 · prototype

```
bool FViewerInfo::IsLocal() const
```

[Разбор связанной реализации](symbols-0665.md#sym-664472)

<a id="sym-664581"></a>

## FViewerInfo::GetPlayerController

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODSubsystem.h, строка 67 · prototype

```
APlayerController * FViewerInfo::GetPlayerController() const
```

[Разбор связанной реализации](symbols-0665.md#sym-664473)

<a id="sym-664582"></a>

## UMassLODSubsystem::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODSubsystem.h, строка 81 · prototype

```
UMassLODSubsystem::DECLARE_MULTICAST_DELEGATE_OneParam(FOnViewerAdded,const FViewerInfo & ViewerInfo)
```

Явное объявление · строки 81–81

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnViewerAdded,const FViewerInfo & ViewerInfo). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-664583"></a>

## UMassLODSubsystem::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODSubsystem.h, строка 82 · prototype

```
UMassLODSubsystem::DECLARE_MULTICAST_DELEGATE_OneParam(FOnViewerRemoved,const FViewerInfo & ViewerInfo)
```

Явное объявление · строки 82–82

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnViewerRemoved,const FViewerInfo & ViewerInfo). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-664584"></a>

## UMassLODSubsystem::IsValidViewer

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODSubsystem.h, строка 86 · function

```
bool UMassLODSubsystem::IsValidViewer(const FMassViewerHandle & ViewerHandle) const
```

AST · строки 86–86

```
86 Возвращает GetValidViewerIdx(ViewerHandle) != INDEX_NONE
```

<a id="sym-664585"></a>

## UMassLODSubsystem::GetValidViewerIdx

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODSubsystem.h, строка 89 · prototype

```
int32 UMassLODSubsystem::GetValidViewerIdx(const FMassViewerHandle & ViewerHandle) const
```

[Разбор связанной реализации](symbols-0665.md#sym-664453)

Комментарий исходника

```
Returns the index of the viewer if valid, otherwise INDEX_NONE is return
```

<a id="sym-664586"></a>

## UMassLODSubsystem::GetViewers

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODSubsystem.h, строка 92 · function

```
const TArray<FViewerInfo> & UMassLODSubsystem::GetViewers() const
```

Границы Ctags · строки 92–92

```
92 Возвращает Viewers
```

<a id="sym-664587"></a>

## UMassLODSubsystem::GetSynchronizedViewers

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODSubsystem.h, строка 95 · prototype

```
const TArray<FViewerInfo> & UMassLODSubsystem::GetSynchronizedViewers()
```

[Разбор связанной реализации](symbols-0665.md#sym-664454)

Комментарий исходника

```
Synchronize the viewers if not done this frame and returns the updated array
```

<a id="sym-664588"></a>

## UMassLODSubsystem::GetViewerHandleFromActor

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODSubsystem.h, строка 98 · prototype

```
FMassViewerHandle UMassLODSubsystem::GetViewerHandleFromActor(const AActor & Actor) const
```

[Разбор связанной реализации](symbols-0665.md#sym-664455)

Комментарий исходника

```
Returns viewer handle from the PlayerController pointer
```

<a id="sym-664589"></a>

## UMassLODSubsystem::GetViewerHandleFromStreamingSource

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODSubsystem.h, строка 101 · prototype

```
FMassViewerHandle UMassLODSubsystem::GetViewerHandleFromStreamingSource(const FName StreamingSourceName) const
```

[Разбор связанной реализации](symbols-0665.md#sym-664456)

Комментарий исходника

```
Returns viewer handle from the streaming source name
```

<a id="sym-664590"></a>

## UMassLODSubsystem::GetPlayerControllerFromViewerHandle

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODSubsystem.h, строка 104 · prototype

```
APlayerController * UMassLODSubsystem::GetPlayerControllerFromViewerHandle(const FMassViewerHandle & ViewerHandle) const
```

[Разбор связанной реализации](symbols-0665.md#sym-664457)

Комментарий исходника

```
Returns PlayerController pointer from the viewer handle
```

<a id="sym-664591"></a>

## UMassLODSubsystem::GetOnViewerAddedDelegate

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODSubsystem.h, строка 107 · function

```
FOnViewerAdded & UMassLODSubsystem::GetOnViewerAddedDelegate()
```

Границы Ctags · строки 107–107

```
107 Возвращает OnViewerAddedDelegate
```

<a id="sym-664592"></a>

## UMassLODSubsystem::GetOnViewerRemovedDelegate

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODSubsystem.h, строка 110 · function

```
FOnViewerRemoved & UMassLODSubsystem::GetOnViewerRemovedDelegate()
```

Границы Ctags · строки 110–110

```
110 Возвращает OnViewerRemovedDelegate
```

<a id="sym-664593"></a>

## UMassLODSubsystem::RegisterActorViewer

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODSubsystem.h, строка 112 · prototype

```
void UMassLODSubsystem::RegisterActorViewer(AActor & ActorViewer)
```

[Разбор связанной реализации](symbols-0665.md#sym-664468)

<a id="sym-664594"></a>

## UMassLODSubsystem::UnregisterActorViewer

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODSubsystem.h, строка 113 · prototype

```
void UMassLODSubsystem::UnregisterActorViewer(AActor & ActorViewer)
```

[Разбор связанной реализации](symbols-0665.md#sym-664469)

<a id="sym-664595"></a>

## UMassLODSubsystem::IsUsingPlayerPawnLocationInsteadOfCamera

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODSubsystem.h, строка 115 · function

```
bool UMassLODSubsystem::IsUsingPlayerPawnLocationInsteadOfCamera() const
```

AST · строки 115–115

```
115 Возвращает bUsePlayerPawnLocationInsteadOfCamera
```

<a id="sym-664596"></a>

## UMassLODSubsystem::DebugSetGatherPlayers

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODSubsystem.h, строка 118 · function

```
void UMassLODSubsystem::DebugSetGatherPlayers(const bool bInValue)
```

Выполняет присваивание bGatherPlayerControllers из bInValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 118–118

```
118 Записывает в bGatherPlayerControllers значение bInValue
```

<a id="sym-664597"></a>

## UMassLODSubsystem::DebugSetUsePlayerPawnLocationInsteadOfCamera

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODSubsystem.h, строка 119 · function

```
void UMassLODSubsystem::DebugSetUsePlayerPawnLocationInsteadOfCamera(const bool bInValue)
```

Выполняет присваивание bUsePlayerPawnLocationInsteadOfCamera из bInValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 119–119

```
119 Записывает в bUsePlayerPawnLocationInsteadOfCamera значение bInValue
```

<a id="sym-664598"></a>

## UMassLODSubsystem::DebugUnregisterActorViewer

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODSubsystem.h, строка 120 · prototype

```
void UMassLODSubsystem::DebugUnregisterActorViewer()
```

[Разбор связанной реализации](symbols-0665.md#sym-664470)

<a id="sym-664599"></a>

## UMassLODSubsystem::Initialize

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODSubsystem.h, строка 125 · prototype

```
void UMassLODSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0665.md#sym-664450)

Комментарий исходника

```
USubsystem BEGIN
```

<a id="sym-664600"></a>

## UMassLODSubsystem::Deinitialize

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODSubsystem.h, строка 126 · prototype

```
void UMassLODSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0665.md#sym-664452)

<a id="sym-664601"></a>

## UMassLODSubsystem::OnPrePhysicsPhaseStarted

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODSubsystem.h, строка 130 · prototype

```
void UMassLODSubsystem::OnPrePhysicsPhaseStarted(float DeltaTime)
```

[Разбор связанной реализации](symbols-0665.md#sym-664451)

Комментарий исходника

```
Called at the start of the PrePhysics mass processing phase and calls SynchronizeViewers
```

<a id="sym-664602"></a>

## UMassLODSubsystem::SynchronizeViewers

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODSubsystem.h, строка 133 · prototype

```
void UMassLODSubsystem::SynchronizeViewers()
```

[Разбор связанной реализации](symbols-0665.md#sym-664458)

Комментарий исходника

```
Synchronizes the viewers from the engine PlayerController list
```

<a id="sym-664603"></a>

## UMassLODSubsystem::AddPlayerViewer

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODSubsystem.h, строка 136 · prototype

```
void UMassLODSubsystem::AddPlayerViewer(APlayerController & PlayerController)
```

[Разбор связанной реализации](symbols-0665.md#sym-664461)

Комментарий исходника

```
Adds the given player as a viewer to the list and sends notification about addition
```

<a id="sym-664604"></a>

## UMassLODSubsystem::AddStreamingSourceViewer

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODSubsystem.h, строка 139 · prototype

```
void UMassLODSubsystem::AddStreamingSourceViewer(const FName StreamingSourceName)
```

[Разбор связанной реализации](symbols-0665.md#sym-664462)

Комментарий исходника

```
Adds the given streaming source as a viewer to the list and sends notification about addition
```

<a id="sym-664605"></a>

## UMassLODSubsystem::AddActorViewer

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODSubsystem.h, строка 141 · prototype

```
void UMassLODSubsystem::AddActorViewer(AActor & ActorViewer)
```

[Разбор связанной реализации](symbols-0665.md#sym-664463)

<a id="sym-664606"></a>

## UMassLODSubsystem::AddEditorViewer

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODSubsystem.h, строка 145 · prototype

```
void UMassLODSubsystem::AddEditorViewer(const int32 HashValue,const int32 ClientIndex)
```

[Разбор связанной реализации](symbols-0665.md#sym-664464)

Комментарий исходника

```
Adds the editor viewport client (identified via an index) as a viewer to the list and sends notification about addition
```

<a id="sym-664607"></a>

## UMassLODSubsystem::RemoveViewer

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODSubsystem.h, строка 149 · prototype

```
void UMassLODSubsystem::RemoveViewer(const FMassViewerHandle & ViewerHandle)
```

[Разбор связанной реализации](symbols-0665.md#sym-664465)

Комментарий исходника

```
Removes a viewer to the list and send notification about removal
```

<a id="sym-664608"></a>

## UMassLODSubsystem::GetNextViewerSerialNumber

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODSubsystem.h, строка 152 · function

```
uint32 UMassLODSubsystem::GetNextViewerSerialNumber()
```

AST · строки 152–152

```
152 Возвращает ViewerSerialNumberCounter++
```

<a id="sym-664609"></a>

## UMassLODSubsystem::OnPlayerControllerEndPlay

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODSubsystem.h, строка 156 · prototype

```
void UMassLODSubsystem::OnPlayerControllerEndPlay(AActor * Actor,EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0665.md#sym-664467)

Комментарий исходника

```
Player controller EndPlay callback, removing viewers from the list
```

<a id="sym-664610"></a>

## UMassLODSubsystem::RemoveViewerInternal

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODSubsystem.h, строка 181 · prototype

```
void UMassLODSubsystem::RemoveViewerInternal(const FMassViewerHandle & ViewerHandle)
```

[Разбор связанной реализации](symbols-0665.md#sym-664466)

Комментарий исходника

```
Removes a viewer to the list and send notification about removal
```

<a id="sym-664611"></a>

## TMassLODTickRateController::TMassLODTickRateController

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODTickRateController.h, строка 20 · function

```
TMassLODTickRateController::TMassLODTickRateController()
```

AST · строки 20–22

```
21 Инициализирует — : FMassLODBaseLogic(/*bShouldBuildFrustumData=*/false)
22 Пустое тело функции.
```

<a id="sym-664612"></a>

## TMassLODTickRateController::Initialize

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODTickRateController.h, строка 29 · prototype

```
void TMassLODTickRateController::Initialize(const float InTickRate[EMassLOD::Max],const bool bInShouldSpreadFirstUpdate=false)
```

Комментарий исходника

```
Initializes the LOD trick rate controller, needed to be called once at initialization time (Only when FLODLogic::bDoVariableTickRate is enabled)
@Param InTickRate the rate at which entities should be ticked per 
@Param bInShouldSpreadFirstUpdate over the period specified in InTickRate parameter
```

<a id="sym-664613"></a>

## TMassLODTickRateController::ShouldCalculateLODForChunk

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODTickRateController.h, строка 36 · prototype

```
bool TMassLODTickRateController::ShouldCalculateLODForChunk(const FMassExecutionContext & Context) const
```

[Разбор связанной реализации](symbols-0665.md#sym-664618)

Комментарий исходника

```
Retrieve if it is needed to calculate the LOD for this chunk

@return if the LOD needs to be calculated
```

<a id="sym-664614"></a>

## TMassLODTickRateController::ShouldAdjustLODFromCountForChunk

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODTickRateController.h, строка 43 · prototype

```
bool TMassLODTickRateController::ShouldAdjustLODFromCountForChunk(const FMassExecutionContext & Context) const
```

[Разбор связанной реализации](symbols-0665.md#sym-664619)

Комментарий исходника

```
Retrieve if it is needed to adjust LOD from the newly calculated count for this chunk

@return if the LOD needs to be adjusted
```

<a id="sym-664615"></a>

## TMassLODTickRateController::UpdateTickRateFromLOD

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODTickRateController.h, строка 53 · prototype

```
bool TMassLODTickRateController::UpdateTickRateFromLOD(FMassExecutionContext & Context,TConstArrayView<TLODFragment> LODList,TArrayView<TVariableTickRateFragment> TickRateList,const double Time)
```

[Разбор связанной реализации](symbols-0665.md#sym-664620)

Комментарий исходника

```
Updates tick rate for this chunk and its entities
@param Context of the chunk execution 
@param LODList is the fragment where calculation are stored 
@param Time of the simulation to use for this update
@return bool return if the chunk should be tick this frame
```

<a id="sym-664616"></a>

## GetTypeHash

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODTickRateController.h, строка 55 · function

```
uint32 GetTypeHash(const TMassLODTickRateController<TVariableTickChunkFragment,FLODLogic> & SharedFragmentInstance)
```

AST · строки 55–58

```
57 Возвращает HashCombineFast(GetTypeHash(SharedFragmentInstance.TickRates), uint32(SharedFragmentInstance.bShouldSpreadFirstUpdate))
```

<a id="sym-664617"></a>

## TMassLODTickRateController::Initialize

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODTickRateController.h, строка 70 · function

```
void TMassLODTickRateController::Initialize(const float InTickRates[EMassLOD::Max],const bool bInShouldSpreadFirstUpdate)
```

AST · строки 70–81

```
72 Вызывает checkf(InTickRates, TEXT("You need to provide tick rate values to use this class."))
75 Цикл — for (int x = 0; x < EMassLOD::Max; x++)
77   Записывает в TickRates[x] значение InTickRates[x]
80 Записывает в bShouldSpreadFirstUpdate значение bInShouldSpreadFirstUpdate
```

<a id="sym-664618"></a>

## TMassLODTickRateController::ShouldCalculateLODForChunk

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODTickRateController.h, строка 84 · function

```
bool TMassLODTickRateController::ShouldCalculateLODForChunk(const FMassExecutionContext & Context) const
```

AST · строки 84–89

```
87 Объявляет — const FMassVariableTickChunkFragment& ChunkData = Context.GetChunkFragment<TVariableTickChunkFragment>();
88 Возвращает ChunkData.GetLOD() != EMassLOD::Off || ChunkData.ShouldTickThisFrame()
```

<a id="sym-664619"></a>

## TMassLODTickRateController::ShouldAdjustLODFromCountForChunk

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODTickRateController.h, строка 92 · function

```
bool TMassLODTickRateController::ShouldAdjustLODFromCountForChunk(const FMassExecutionContext & Context) const
```

AST · строки 92–97

```
95 Объявляет — const FMassVariableTickChunkFragment& ChunkData = Context.GetChunkFragment<TVariableTickChunkFragment>();
96 Возвращает ChunkData.GetLOD() != EMassLOD::Off
```

<a id="sym-664620"></a>

## TMassLODTickRateController::UpdateTickRateFromLOD

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODTickRateController.h, строка 101 · function

```
bool TMassLODTickRateController::UpdateTickRateFromLOD(FMassExecutionContext & Context,TConstArrayView<TLODFragment> LODList,TArrayView<TVariableTickRateFragment> TickRateList,const double Time)
```

AST с фрагментами · строки 101–174

```
103 Объявляет — bool bShouldTickThisFrame = true;
104 Объявляет — bool bWasChunkTicked = true;
105 Объявляет — const float DeltaTime = Context.GetDeltaTimeSeconds();
106 Объявляет — bool bFirstUpdate = false;
108 Объявляет — FMassVariableTickChunkFragment& ChunkData = Context.GetMutableChunkFragment<TVariableTickChunkFragment>();
109 Объявляет — EMassLOD::Type ChunkLOD = ChunkData.GetLOD();
110 Если (ChunkLOD == EMassLOD::Max)
113   Записывает в ChunkLOD значение UE::MassLOD::GetLODFromArchetype(Context)
114   Вызывает ChunkData.SetLOD(ChunkLOD)
115   Записывает в bFirstUpdate значение bShouldSpreadFirstUpdate
117 Иначе
119   Вызывает checkfSlow(UE::MassLOD::IsLODTagSet(Context, ChunkLOD), TEXT("Expecting the same LOD as what we saved in the chunk data, maybe external code is modifying the tags"))
122 Если (ChunkLOD != EMassLOD::Max)
124   Объявляет — float TimeUntilNextTick = ChunkData.GetTimeUntilNextTick();
125   Записывает в bWasChunkTicked значение ChunkData.ShouldTickThisFrame()
127   Объявляет — const int32 LastChunkSerialModificationNumber = ChunkData.GetLastChunkSerialModificationNumber();
128   Объявляет — const int32 ChunkSerialModificationNumber = Context.GetChunkSerialModificationNumber();
131   Объявляет — int32 NewChunkSerialModificationNumber = (LastChunkSerialModificationNumber == INDEX_NONE) ? INDEX_NONE : ChunkSerialModificationNumber;
133   Объявляет — const float TickRate = TickRates[ChunkLOD];
134   Если (bFirstUpdate)
137     Записывает в TimeUntilNextTick значение UE::Mass::Utils::IsDeterministic() ? TickRate * 0.5f : FMath::RandRange(0.0f, TickRate)
139   Иначе
139     Если (bWasChunkTicked)
143       Записывает в TimeUntilNextTick значение UE::Mass::Utils::IsDeterministic() ? TickRate : (TickRate * (1.0f + FMath::RandRange(-0.1f, 0.1f)))
144       Записывает в NewChunkSerialModificationNumber значение ChunkSerialModificationNumber
146     Иначе
149       Обновляет TimeUntilNextTick операцией -= с DeltaTime
153   Записывает в bShouldTickThisFrame значение TimeUntilNextTick <= 0.0f || LastChunkSerialModificationNumber != NewChunkSerialModificationNumber
154   Вызывает ChunkData.Update(bShouldTickThisFrame, TimeUntilNextTick, NewChunkSerialModificationNumber)
157 Если (bWasChunkTicked)
159   Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
161     Объявляет — const TLODFragment& EntityLOD = LODList[EntityIt];
162     Объявляет — TVariableTickRateFragment& TickRate = TickRateList[EntityIt];
163     Записывает в TickRate.DeltaTime значение TickRate.LastTickedTime != 0.0 ? static_cast<float>(Time - TickRate.LastTickedTime) : DeltaTime
164     Записывает в TickRate.LastTickedTime значение Time
165     Если (EntityLOD.LOD != ChunkLOD)
167       Объявляет — const FMassEntityHandle Entity = Context.GetEntity(EntityIt);
168       Вызывает UE::MassLOD::PushSwapTagsCommand(Context.Defer(), Entity, ChunkLOD, EntityLOD.LOD)
173 Возвращает bShouldTickThisFrame
```

<a id="sym-664621"></a>

## UMassLODCollectorTrait::BuildTemplate

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODTrait.h, строка 22 · prototype

```
UE_API void UMassLODCollectorTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

[Разбор связанной реализации](symbols-0665.md#sym-664475)

<a id="sym-664622"></a>

## UMassLODCollectorTrait::ValidateTemplate

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODTrait.h, строка 23 · prototype

```
UE_API bool UMassLODCollectorTrait::ValidateTemplate(const FMassEntityTemplateBuildContext & BuildContext,const UWorld & World,FAdditionalTraitRequirements & OutTraitRequirements) const
```

[Разбор связанной реализации](symbols-0665.md#sym-664476)

<a id="sym-664623"></a>

## UMassDistanceLODCollectorTrait::BuildTemplate

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODTrait.h, строка 38 · prototype

```
UE_API void UMassDistanceLODCollectorTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

[Разбор связанной реализации](symbols-0665.md#sym-664477)

<a id="sym-664624"></a>

## UMassDistanceLODCollectorTrait::ValidateTemplate

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODTrait.h, строка 39 · prototype

```
UE_API bool UMassDistanceLODCollectorTrait::ValidateTemplate(const FMassEntityTemplateBuildContext & BuildContext,const UWorld & World,FAdditionalTraitRequirements & OutTraitRequirements) const
```

[Разбор связанной реализации](symbols-0665.md#sym-664478)

<a id="sym-664625"></a>

## UMassSimulationLODTrait::BuildTemplate

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODTrait.h, строка 57 · prototype

```
UE_API void UMassSimulationLODTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

[Разбор связанной реализации](symbols-0665.md#sym-664479)

<a id="sym-664626"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODUtils.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMassLOD,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-664627"></a>

## UE::MassLOD::GetLODFromArchetype

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODUtils.h, строка 19 · function

```
EMassLOD::Type UE::MassLOD::GetLODFromArchetype(const FMassExecutionContext & Context)
```

AST · строки 19–38

```
21 Если (Context.DoesArchetypeHaveTag<FMassOffLODTag>())
23   Возвращает EMassLOD::Off
25 Если (Context.DoesArchetypeHaveTag<FMassLowLODTag>())
27   Возвращает EMassLOD::Low
29 Если (Context.DoesArchetypeHaveTag<FMassMediumLODTag>())
31   Возвращает EMassLOD::Medium
33 Если (Context.DoesArchetypeHaveTag<FMassHighLODTag>())
35   Возвращает EMassLOD::High
37 Возвращает EMassLOD::Max
```

<a id="sym-664628"></a>

## UE::MassLOD::GetLODTagFromLOD

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODUtils.h, строка 65 · function

```
const UScriptStruct * UE::MassLOD::GetLODTagFromLOD(EMassLOD::Type LOD)
```

AST · строки 65–82

```
67 Выбор ветви — switch (LOD)
69   Ветка EMassLOD::High
70     Возвращает TMassLODTagForLevel<EMassLOD::High>::FTag::StaticStruct()
71   Ветка EMassLOD::Medium
72     Возвращает TMassLODTagForLevel<EMassLOD::Medium>::FTag::StaticStruct()
73   Ветка EMassLOD::Low
74     Возвращает TMassLODTagForLevel<EMassLOD::Low>::FTag::StaticStruct()
75   Ветка EMassLOD::Off
76     Возвращает TMassLODTagForLevel<EMassLOD::Off>::FTag::StaticStruct()
77   Ветка default
78     Вызывает checkf(false, TEXT("Unsupported LOD Type"))
79   Ветка EMassLOD::Max
80     Возвращает nullptr
```

<a id="sym-664629"></a>

## UE::MassLOD::IsLODTagSet

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODUtils.h, строка 84 · function

```
bool UE::MassLOD::IsLODTagSet(const FMassExecutionContext & Context,EMassLOD::Type LOD)
```

AST · строки 84–101

```
86 Выбор ветви — switch (LOD)
88   Ветка EMassLOD::High
89     Возвращает Context.DoesArchetypeHaveTag<FMassHighLODTag>()
90   Ветка EMassLOD::Medium
91     Возвращает Context.DoesArchetypeHaveTag<FMassMediumLODTag>()
92   Ветка EMassLOD::Low
93     Возвращает Context.DoesArchetypeHaveTag<FMassLowLODTag>()
94   Ветка EMassLOD::Off
95     Возвращает Context.DoesArchetypeHaveTag<FMassOffLODTag>()
96   Ветка default
97     Вызывает checkf(false, TEXT("Unsupported LOD Type"))
98   Ветка EMassLOD::Max
99     Возвращает false
```

<a id="sym-664630"></a>

## UE::MassLOD::PushSwapTagsCommand

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassLODUtils.h, строка 103 · prototype

```
void UE::MassLOD::PushSwapTagsCommand(FMassCommandBuffer & CommandBuffer,const FMassEntityHandle Entity,const EMassLOD::Type PrevLOD,const EMassLOD::Type NewLOD)
```

[Разбор связанной реализации](symbols-0665.md#sym-664481)

<a id="sym-664631"></a>

## FMassSimulationVariableTickChunkFragment::IsChunkHandledThisFrame

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassSimulationLOD.h, строка 54 · function

```
bool FMassSimulationVariableTickChunkFragment::IsChunkHandledThisFrame(const FMassExecutionContext & Context)
```

AST · строки 54–58

```
56 Объявляет — const FMassSimulationVariableTickChunkFragment* ChunkFragment = Context.GetChunkFragmentPtr<FMassSimulationVariableTickChunkFragment>();
57 Возвращает ChunkFragment != nullptr && ChunkFragment->ShouldTickThisFrame()
```

<a id="sym-664632"></a>

## FMassSimulationVariableTickChunkFragment::ShouldTickChunkThisFrame

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassSimulationLOD.h, строка 68 · function

```
bool FMassSimulationVariableTickChunkFragment::ShouldTickChunkThisFrame(const FMassExecutionContext & Context)
```

AST · строки 68–72

```
70 Объявляет — const FMassSimulationVariableTickChunkFragment* ChunkFragment = Context.GetChunkFragmentPtr<FMassSimulationVariableTickChunkFragment>();
71 Возвращает ChunkFragment == nullptr || ChunkFragment->ShouldTickThisFrame()
```

<a id="sym-664633"></a>

## FMassSimulationVariableTickChunkFragment::GetChunkLOD

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassSimulationLOD.h, строка 74 · function

```
EMassLOD::Type FMassSimulationVariableTickChunkFragment::GetChunkLOD(const FMassExecutionContext & Context)
```

AST · строки 74–78

```
76 Объявляет — const FMassSimulationVariableTickChunkFragment* ChunkFragment = Context.GetChunkFragmentPtr<FMassSimulationVariableTickChunkFragment>();
77 Возвращает ChunkFragment ? ChunkFragment->GetLOD() : EMassLOD::High
```

<a id="sym-664634"></a>

## FMassSimulationLODParameters::FMassSimulationLODParameters

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassSimulationLOD.h, строка 87 · prototype

```
UE_API FMassSimulationLODParameters::FMassSimulationLODParameters()
```

[Разбор связанной реализации](symbols-0665.md#sym-664482)

<a id="sym-664635"></a>

## FMassSimulationVariableTickParameters::FMassSimulationVariableTickParameters

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassSimulationLOD.h, строка 111 · prototype

```
UE_API FMassSimulationVariableTickParameters::FMassSimulationVariableTickParameters()
```

[Разбор связанной реализации](symbols-0665.md#sym-664483)

<a id="sym-664636"></a>

## FMassSimulationLODSharedFragment::FMassSimulationLODSharedFragment

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassSimulationLOD.h, строка 127 · prototype

```
FMassSimulationLODSharedFragment::FMassSimulationLODSharedFragment()
```

Явное объявление · строки 127–127

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-664637"></a>

## FMassSimulationLODSharedFragment::FMassSimulationLODSharedFragment

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassSimulationLOD.h, строка 128 · prototype

```
UE_API FMassSimulationLODSharedFragment::FMassSimulationLODSharedFragment(const FMassSimulationLODParameters & LODParams)
```

[Разбор связанной реализации](symbols-0665.md#sym-664484)

<a id="sym-664638"></a>

## FMassSimulationVariableTickSharedFragment::FMassSimulationVariableTickSharedFragment

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassSimulationLOD.h, строка 140 · prototype

```
FMassSimulationVariableTickSharedFragment::FMassSimulationVariableTickSharedFragment()
```

Явное объявление · строки 140–140

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-664639"></a>

## FMassSimulationVariableTickSharedFragment::FMassSimulationVariableTickSharedFragment

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassSimulationLOD.h, строка 141 · prototype

```
UE_API FMassSimulationVariableTickSharedFragment::FMassSimulationVariableTickSharedFragment(const FMassSimulationVariableTickParameters & TickRateParams)
```

[Разбор связанной реализации](symbols-0665.md#sym-664485)

<a id="sym-664640"></a>

## FMassSimulationVariableTickSharedFragment::ShouldCalculateLODForChunk

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassSimulationLOD.h, строка 146 · function

```
bool FMassSimulationVariableTickSharedFragment::ShouldCalculateLODForChunk(const FMassExecutionContext & Context)
```

AST · строки 146–153

```
148 Если (const FMassSimulationVariableTickSharedFragment* TickRateSharedFragment = Context.GetSharedFragmentPtr<FMassSimulationVariableTickSharedFragment>())
150   Возвращает TickRateSharedFragment->LODTickRateController.ShouldCalculateLODForChunk(Context)
152 Возвращает true
```

<a id="sym-664641"></a>

## FMassSimulationVariableTickSharedFragment::ShouldAdjustLODFromCountForChunk

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassSimulationLOD.h, строка 155 · function

```
bool FMassSimulationVariableTickSharedFragment::ShouldAdjustLODFromCountForChunk(const FMassExecutionContext & Context)
```

AST · строки 155–162

```
157 Если (const FMassSimulationVariableTickSharedFragment* TickRateSharedFragment = Context.GetSharedFragmentPtr<FMassSimulationVariableTickSharedFragment>())
159   Возвращает TickRateSharedFragment->LODTickRateController.ShouldAdjustLODFromCountForChunk(Context)
161 Возвращает true
```

<a id="sym-664642"></a>

## UMassSimulationLODProcessor::UMassSimulationLODProcessor

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassSimulationLOD.h, строка 171 · prototype

```
UE_API UMassSimulationLODProcessor::UMassSimulationLODProcessor()
```

[Разбор связанной реализации](symbols-0665.md#sym-664486)

<a id="sym-664643"></a>

## UMassSimulationLODProcessor::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassSimulationLOD.h, строка 175 · prototype

```
UE_API void UMassSimulationLODProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0665.md#sym-664487)

<a id="sym-664644"></a>

## UMassSimulationLODProcessor::Execute

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassSimulationLOD.h, строка 176 · prototype

```
UE_API void UMassSimulationLODProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0665.md#sym-664490)

<a id="sym-664645"></a>

## UMassSimulationLODProcessor::CalculateLODForConfig

Plugins/Runtime/MassGameplay/Source/MassLOD/Public/MassSimulationLOD.h, строка 178 · prototype

```
UE_API void UMassSimulationLODProcessor::CalculateLODForConfig(FMassEntityManager & EntityManager,FMassExecutionContext & Context,FMassSimulationLODParameters & LODParams)
```

Реализация для этой записи пока не установлена.

<a id="sym-664646"></a>

## FMassMovementParameters::Update

Plugins/Runtime/MassGameplay/Source/MassMovement/Private/MassMovementFragments.cpp, строка 7 · function

```
void FMassMovementParameters::Update()
```

AST · строки 7–44

```
9 Перебор — for (FMassMovementStyleParameters& Style : MovementStyles)
11   Если (Style.DesiredSpeeds.IsEmpty())
13     Переходит к следующей итерации — continue;
17   Объявляет — float Total = 0.0f;
18   Перебор — for (const FMassMovementStyleSpeedParameters& Speed : Style.DesiredSpeeds)
20     Обновляет Total операцией += с Speed.Probability
23   Если (Total > KINDA_SMALL_NUMBER)
25     Объявляет — const float Scale = 1.0f / Total;
26     Объявляет — float Sum = 0.0f;
27     Перебор — for (FMassMovementStyleSpeedParameters& Speed : Style.DesiredSpeeds)
29       Обновляет Sum операцией += с Speed.Probability
30       Записывает в Speed.ProbabilityThreshold значение FMath::Min(Sum * Scale, 1.0f)
33   Иначе
35     Объявляет — const float Scale = 1.0f / static_cast<float>(Style.DesiredSpeeds.Num());
36     Объявляет — float Sum = 0.0f;
37     Перебор — for (FMassMovementStyleSpeedParameters& Speed : Style.DesiredSpeeds)
39       Обновляет Sum операцией += с 1.0f
40       Записывает в Speed.ProbabilityThreshold значение FMath::Min(Sum * Scale, 1.0f)
```

<a id="sym-664647"></a>

## FMassMovementModule::StartupModule

Plugins/Runtime/MassGameplay/Source/MassMovement/Private/MassMovementModule.cpp, строка 11 · prototype

```
void FMassMovementModule::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-664648"></a>

## FMassMovementModule::ShutdownModule

Plugins/Runtime/MassGameplay/Source/MassMovement/Private/MassMovementModule.cpp, строка 12 · prototype

```
void FMassMovementModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0665.md#sym-664650)

<a id="sym-664649"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/MassGameplay/Source/MassMovement/Private/MassMovementModule.cpp, строка 15 · function

```
IMPLEMENT_MODULE(FMassMovementModule,MassMovement)
```

Границы Ctags · строки 15–22

```
20 Пустое тело функции.
```

<a id="sym-664650"></a>

## FMassMovementModule::ShutdownModule

Plugins/Runtime/MassGameplay/Source/MassMovement/Private/MassMovementModule.cpp, строка 25 · function

```
void FMassMovementModule::ShutdownModule()
```

AST · строки 25–29

```
26 Пустое тело функции.
```

<a id="sym-664651"></a>

## UMassApplyForceProcessor::UMassApplyForceProcessor

Plugins/Runtime/MassGameplay/Source/MassMovement/Private/MassMovementProcessors.cpp, строка 21 · function

```
UMassApplyForceProcessor::UMassApplyForceProcessor()
```

AST · строки 21–27

```
22 Инициализирует — : EntityQuery(*this)
24 Записывает в ExecutionFlags значение (int32)EProcessorExecutionFlags::AllNetModes
25 Записывает в ExecutionOrder.ExecuteInGroup значение UE::Mass::ProcessorGroupNames::ApplyForces
26 Вызывает ExecutionOrder.ExecuteAfter.Add(UE::Mass::ProcessorGroupNames::Avoidance)
```

<a id="sym-664652"></a>

## UMassApplyForceProcessor::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassMovement/Private/MassMovementProcessors.cpp, строка 29 · function

```
void UMassApplyForceProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 29–36

```
31 Вызывает EntityQuery.AddRequirement<FMassDesiredMovementFragment>(EMassFragmentAccess::ReadWrite)
32 Вызывает EntityQuery.AddRequirement<FMassForceFragment>(EMassFragmentAccess::ReadWrite)
33 Вызывает EntityQuery.AddTagRequirement<FMassOffLODTag>(EMassFragmentPresence::None)
35 Вызывает EntityQuery.AddConstSharedRequirement<FMassMovementParameters>(EMassFragmentPresence::All)
```

<a id="sym-664653"></a>

## UMassApplyForceProcessor::Execute

Plugins/Runtime/MassGameplay/Source/MassMovement/Private/MassMovementProcessors.cpp, строка 38 · function

```
void UMassApplyForceProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 38–63

```
41 Объявляет — const float DeltaTime = FMath::Min(0.1f, Context.GetDeltaTimeSeconds());
43 Вызывает EntityQuery.ForEachEntityChunk(Context, [this, DeltaTime](FMassExecutionContext& Context) { const TArrayView<FMassForceFragment> ForceList = Context.GetMutableFragmentView<FMassForceFragment>(); const TArrayView<FMassDesiredMovementFragment> MovementList = Context.GetMutableFragmentView<FMassDesiredMovementFragment>(); const FMassMovementParameters& MovementParams = Context.GetConstSharedFragment<FMassMovementParameters>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { FMassForceFragment& Force = ForceList[EntityIt]; FMassDesiredMovementFragment& DesiredMovement = MovementList[EntityIt]; // Update desired velocity from steering forces. const FVector DesiredVelocity = DesiredMovement.DesiredVelocity + (Force.Value * DeltaTime); DesiredMovement.DesiredVelocity = DesiredVelocity.GetClampedToMaxSize(MovementParams.MaxSpeed); // Reset to zero after force is applied. Processors accumulate forces into the force fragment Force.Value = FVector::ZeroVector; } })
```

<a id="sym-664654"></a>

## UMassApplyForceProcessor::Execute::__anon5c513e970102

Plugins/Runtime/MassGameplay/Source/MassMovement/Private/MassMovementProcessors.cpp, строка 44 · function

```
UMassApplyForceProcessor::Execute::__anon5c513e970102(FMassExecutionContext& Context)
```

Лямбда AST · строки 44–62

```
43 Захват лямбды — [this, DeltaTime]
45 Объявляет — const TArrayView<FMassForceFragment> ForceList = Context.GetMutableFragmentView<FMassForceFragment>();
46 Объявляет — const TArrayView<FMassDesiredMovementFragment> MovementList = Context.GetMutableFragmentView<FMassDesiredMovementFragment>();
48 Объявляет — const FMassMovementParameters& MovementParams = Context.GetConstSharedFragment<FMassMovementParameters>();
50 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
52   Объявляет — FMassForceFragment& Force = ForceList[EntityIt];
53   Объявляет — FMassDesiredMovementFragment& DesiredMovement = MovementList[EntityIt];
56   Объявляет — const FVector DesiredVelocity = DesiredMovement.DesiredVelocity + (Force.Value * DeltaTime);
57   Записывает в DesiredMovement.DesiredVelocity значение DesiredVelocity.GetClampedToMaxSize(MovementParams.MaxSpeed)
60   Записывает в Force.Value значение FVector::ZeroVector
```

<a id="sym-664655"></a>

## UMassApplyMovementProcessor::UMassApplyMovementProcessor

Plugins/Runtime/MassGameplay/Source/MassMovement/Private/MassMovementProcessors.cpp, строка 69 · function

```
UMassApplyMovementProcessor::UMassApplyMovementProcessor()
```

AST · строки 69–78

```
70 Инициализирует — : EntityQuery(*this) #if WITH_MASSGAMEPLAY_DEBUG , DebugEntityQuery(*this)
75 Записывает в ExecutionFlags значение (int32)EProcessorExecutionFlags::AllNetModes
76 Записывает в ExecutionOrder.ExecuteInGroup значение UE::Mass::ProcessorGroupNames::Movement
77 Вызывает ExecutionOrder.ExecuteAfter.Add(UE::Mass::ProcessorGroupNames::ApplyForces)
```

<a id="sym-664656"></a>

## UMassApplyMovementProcessor::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassMovement/Private/MassMovementProcessors.cpp, строка 80 · function

```
void UMassApplyMovementProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 80–94

```
82 Вызывает EntityQuery.AddRequirement<FMassVelocityFragment>(EMassFragmentAccess::ReadWrite)
83 Вызывает EntityQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadWrite)
84 Вызывает EntityQuery.AddRequirement<FMassDesiredMovementFragment>(EMassFragmentAccess::ReadOnly)
85 Вызывает EntityQuery.AddConstSharedRequirement<FSpringMovementSettings>(EMassFragmentPresence::None)
86 Вызывает EntityQuery.AddTagRequirement<FMassCustomMovementTag>(EMassFragmentPresence::None)
87 Вызывает EntityQuery.AddTagRequirement<FMassOffLODTag>(EMassFragmentPresence::None)
88 Вызывает EntityQuery.AddTagRequirement<FMassCodeDrivenMovementTag>(EMassFragmentPresence::All)
90 Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
92   Вызывает DebugEntityQuery.AddRequirement<FMassVelocityFragment>(EMassFragmentAccess::ReadWrite)
```

<a id="sym-664657"></a>

## UMassApplyMovementProcessor::Execute

Plugins/Runtime/MassGameplay/Source/MassMovement/Private/MassMovementProcessors.cpp, строка 96 · function

```
void UMassApplyMovementProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 96–146

```
100 Объявляет — const float DeltaTime = FMath::Min(0.1f, Context.GetDeltaTimeSeconds());
102 Вызывает EntityQuery.ForEachEntityChunk(Context, [this, DeltaTime](FMassExecutionContext& Context) { const TArrayView<FTransformFragment> LocationList = Context.GetMutableFragmentView<FTransformFragment>(); const TArrayView<FMassVelocityFragment> VelocityList = Context.GetMutableFragmentView<FMassVelocityFragment>(); const TConstArrayView<FMassDesiredMovementFragment> MovementList = Context.GetFragmentView<FMassDesiredMovementFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { FMassVelocityFragment& Velocity = VelocityList[EntityIt]; // For code driven, we just apply desired velocity as velocity // This is basically the equivalent of the character movement component // Smoothing / acceleration could be done here if we wanted Velocity.Value = MovementList[EntityIt].DesiredVelocity; FTransform& CurrentTransform = LocationList[EntityIt].GetMutableTransform(); #if WITH_MASSGAMEPLAY_DEBUG if (UE::MassMovement::bFreezeMovement) { Velocity.Value = FVector::ZeroVector; } #endif // WITH_MASSGAMEPLAY_DEBUG FVector CurrentLocation = CurrentTransform.GetLocation(); CurrentLocation += Velocity.Value * DeltaTime; CurrentTransform.SetTranslation(CurrentLocation); } })
132 Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
133   Вызывает DebugEntityQuery.ForEachEntityChunk(Context, [this, DeltaTime](FMassExecutionContext& Context) { const TArrayView<FMassVelocityFragment> VelocityList = Context.GetMutableFragmentView<FMassVelocityFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { FMassVelocityFragment& Velocity = VelocityList[EntityIt]; // Keep as "expected value" for next frame. Velocity.DebugPreviousValue = Velocity.Value; } })
```

<a id="sym-664658"></a>

## UMassApplyMovementProcessor::Execute::__anon5c513e970202

Plugins/Runtime/MassGameplay/Source/MassMovement/Private/MassMovementProcessors.cpp, строка 103 · function

```
UMassApplyMovementProcessor::Execute::__anon5c513e970202(FMassExecutionContext& Context)
```

Лямбда AST · строки 103–130

```
102 Захват лямбды — [this, DeltaTime]
104 Объявляет — const TArrayView<FTransformFragment> LocationList = Context.GetMutableFragmentView<FTransformFragment>();
105 Объявляет — const TArrayView<FMassVelocityFragment> VelocityList = Context.GetMutableFragmentView<FMassVelocityFragment>();
106 Объявляет — const TConstArrayView<FMassDesiredMovementFragment> MovementList = Context.GetFragmentView<FMassDesiredMovementFragment>();
108 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
110   Объявляет — FMassVelocityFragment& Velocity = VelocityList[EntityIt];
115   Записывает в Velocity.Value значение MovementList[EntityIt].DesiredVelocity
117   Объявляет — FTransform& CurrentTransform = LocationList[EntityIt].GetMutableTransform();
119   Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
120     Если (UE::MassMovement::bFreezeMovement)
122       Записывает в Velocity.Value значение FVector::ZeroVector
126   Объявляет — FVector CurrentLocation = CurrentTransform.GetLocation();
127   Обновляет CurrentLocation операцией += с Velocity.Value * DeltaTime
128   Вызывает CurrentTransform.SetTranslation(CurrentLocation)
```

<a id="sym-664659"></a>

## UMassApplyMovementProcessor::Execute::__anon5c513e970302

Plugins/Runtime/MassGameplay/Source/MassMovement/Private/MassMovementProcessors.cpp, строка 134 · function

```
UMassApplyMovementProcessor::Execute::__anon5c513e970302(FMassExecutionContext& Context)
```

Лямбда AST · строки 134–144

```
133 Захват лямбды — [this, DeltaTime]
135 Объявляет — const TArrayView<FMassVelocityFragment> VelocityList = Context.GetMutableFragmentView<FMassVelocityFragment>();
137 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
139   Объявляет — FMassVelocityFragment& Velocity = VelocityList[EntityIt];
142   Записывает в Velocity.DebugPreviousValue значение Velocity.Value
```

<a id="sym-664660"></a>

## UMassMovementSettings::UMassMovementSettings

Plugins/Runtime/MassGameplay/Source/MassMovement/Private/MassMovementSettings.cpp, строка 13 · function

```
UMassMovementSettings::UMassMovementSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–20

```
14 Инициализирует — : Super(ObjectInitializer)
17 Объявляет — FMassMovementStyle& Style = MovementStyles.AddDefaulted_GetRef();
18 Записывает в Style.Name значение FName(TEXT("Default"))
19 Записывает в Style.ID значение FGuid::NewGuid()
```

<a id="sym-664661"></a>

## UMassMovementSettings::PostEditChangeChainProperty

Plugins/Runtime/MassGameplay/Source/MassMovement/Private/MassMovementSettings.cpp, строка 24 · function

```
void UMassMovementSettings::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 24–62

```
26 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
28 Объявляет — FProperty* Property = PropertyChangedEvent.Property;
29 Объявляет — FProperty* MemberProperty = nullptr;
30 Если (PropertyChangedEvent.PropertyChain.GetActiveMemberNode())
32   Записывает в MemberProperty значение PropertyChangedEvent.PropertyChain.GetActiveMemberNode()->GetValue()
35 Если (MemberProperty && Property)
37   Если (MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UMassMovementSettings, MovementStyles))
39     Объявляет — const int32 ArrayIndex = PropertyChangedEvent.GetArrayIndex(MemberProperty->GetFName().ToString());
42     Если (PropertyChangedEvent.ChangeType == EPropertyChangeType::ArrayAdd)
44       Если (MovementStyles.IsValidIndex(ArrayIndex))
46         Записывает в MovementStyles[ArrayIndex].ID значение FGuid::NewGuid()
47         Записывает в MovementStyles[ArrayIndex].Name значение FName(TEXT("Movement Style"))
50     Иначе
50       Если (PropertyChangedEvent.ChangeType == EPropertyChangeType::Duplicate)
52         Если (MovementStyles.IsValidIndex(ArrayIndex))
54           Записывает в MovementStyles[ArrayIndex].ID значение FGuid::NewGuid()
55           Записывает в MovementStyles[ArrayIndex].Name значение FName(MovementStyles[ArrayIndex].Name.ToString() + TEXT(" Duplicate"))
59     Вызывает UE::MassMovement::Delegates::OnMassMovementNamesChanged.Broadcast()
```

<a id="sym-664662"></a>

## UMassMovementSettings::GetMovementStyleByID

Plugins/Runtime/MassGameplay/Source/MassMovement/Private/MassMovementSettings.cpp, строка 65 · function

```
const FMassMovementStyle * UMassMovementSettings::GetMovementStyleByID(const FGuid ID) const
```

AST · строки 65–68

```
67 Возвращает MovementStyles.FindByPredicate([ID](const FMassMovementStyle& Style) { return Style.ID == ID; })
```

<a id="sym-664663"></a>

## UMassMovementSettings::GetMovementStyleByID::__anonfdea29750102

Plugins/Runtime/MassGameplay/Source/MassMovement/Private/MassMovementSettings.cpp, строка 67 · function

```
UMassMovementSettings::GetMovementStyleByID::__anonfdea29750102(const FMassMovementStyle& Style)
```

Лямбда AST · строки 67–67

```
67 Захват лямбды — [ID]
67 Возвращает Style.ID == ID
```

<a id="sym-664664"></a>

## UMassMovementTrait::BuildTemplate

Plugins/Runtime/MassGameplay/Source/MassMovement/Private/MassMovementTrait.cpp, строка 13 · function

```
void UMassMovementTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

AST · строки 13–32

```
15 Объявляет — FMassEntityManager& EntityManager = UE::Mass::Utils::GetEntityManagerChecked(World);
17 Вызывает BuildContext.RequireFragment<FAgentRadiusFragment>()
18 Вызывает BuildContext.RequireFragment<FTransformFragment>()
20 Вызывает BuildContext.AddFragment<FMassVelocityFragment>()
21 Вызывает BuildContext.AddFragment<FMassForceFragment>()
22 Вызывает BuildContext.AddFragment<FMassDesiredMovementFragment>()
24 Объявляет — const FMassMovementParameters MovementValidated = Movement.GetValidated();
25 Объявляет — const FConstSharedStruct MovementFragment = EntityManager.GetOrCreateConstSharedFragment(MovementValidated);
26 Вызывает BuildContext.AddConstSharedFragment(MovementFragment)
28 Если (Movement.bIsCodeDrivenMovement)
30   Вызывает BuildContext.AddTag<FMassCodeDrivenMovementTag>()
```

<a id="sym-664665"></a>

## UMassSimpleMovementTrait::BuildTemplate

Plugins/Runtime/MassGameplay/Source/MassMovement/Private/MassSimpleMovementTrait.cpp, строка 17 · function

```
void UMassSimpleMovementTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

AST · строки 17–22

```
19 Вызывает BuildContext.AddFragment<FTransformFragment>()
20 Вызывает BuildContext.AddFragment<FMassVelocityFragment>()
21 Вызывает BuildContext.AddTag<FMassSimpleMovementTag>()
```

<a id="sym-664666"></a>

## UMassSimpleMovementProcessor::UMassSimpleMovementProcessor

Plugins/Runtime/MassGameplay/Source/MassMovement/Private/MassSimpleMovementTrait.cpp, строка 27 · function

```
UMassSimpleMovementProcessor::UMassSimpleMovementProcessor()
```

AST · строки 27–33

```
28 Инициализирует — : EntityQuery(*this)
30 Записывает в bAutoRegisterWithProcessingPhases значение true
31 Записывает в ExecutionFlags значение (int32)EProcessorExecutionFlags::AllNetModes
32 Записывает в ExecutionOrder.ExecuteInGroup значение UE::Mass::ProcessorGroupNames::Avoidance
```

<a id="sym-664667"></a>

## UMassSimpleMovementProcessor::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassMovement/Private/MassSimpleMovementTrait.cpp, строка 35 · function

```
void UMassSimpleMovementProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 35–44

```
37 Вызывает EntityQuery.AddRequirement<FMassVelocityFragment>(EMassFragmentAccess::ReadOnly)
38 Вызывает EntityQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadWrite)
39 Вызывает EntityQuery.AddTagRequirement<FMassSimpleMovementTag>(EMassFragmentPresence::All)
41 Вызывает EntityQuery.AddRequirement<FMassSimulationVariableTickFragment>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::Optional)
42 Вызывает EntityQuery.AddChunkRequirement<FMassSimulationVariableTickChunkFragment>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::Optional)
43 Вызывает EntityQuery.SetChunkFilter(&FMassSimulationVariableTickChunkFragment::ShouldTickChunkThisFrame)
```

<a id="sym-664668"></a>

## UMassSimpleMovementProcessor::Execute

Plugins/Runtime/MassGameplay/Source/MassMovement/Private/MassSimpleMovementTrait.cpp, строка 46 · function

```
void UMassSimpleMovementProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & ExecutionContext)
```

AST · строки 46–64

```
48 Вызывает EntityQuery.ForEachEntityChunk(ExecutionContext, ([this](FMassExecutionContext& Context) { const TConstArrayView<FMassVelocityFragment> VelocitiesList = Context.GetFragmentView<FMassVelocityFragment>(); const TArrayView<FTransformFragment> TransformsList = Context.GetMutableFragmentView<FTransformFragment>(); const TConstArrayView<FMassSimulationVariableTickFragment> SimVariableTickList = Context.GetFragmentView<FMassSimulationVariableTickFragment>(); const bool bHasVariableTick = (SimVariableTickList.Num() > 0); const float WorldDeltaTime = Context.GetDeltaTimeSeconds(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { const FMassVelocityFragment& Velocity = VelocitiesList[EntityIt]; FTransform& Transform = TransformsList[EntityIt].GetMutableTransform(); const float DeltaTime = bHasVariableTick ? SimVariableTickList[EntityIt].DeltaTime : WorldDeltaTime; Transform.SetTranslation(Transform.GetTranslation() + Velocity.Value * DeltaTime); } }))
```

<a id="sym-664669"></a>

## UMassSimpleMovementProcessor::Execute::__anon245586720102

Plugins/Runtime/MassGameplay/Source/MassMovement/Private/MassSimpleMovementTrait.cpp, строка 49 · function

```
UMassSimpleMovementProcessor::Execute::__anon245586720102(FMassExecutionContext& Context)
```

Лямбда AST · строки 49–63

```
48 Захват лямбды — [this]
50 Объявляет — const TConstArrayView<FMassVelocityFragment> VelocitiesList = Context.GetFragmentView<FMassVelocityFragment>();
51 Объявляет — const TArrayView<FTransformFragment> TransformsList = Context.GetMutableFragmentView<FTransformFragment>();
52 Объявляет — const TConstArrayView<FMassSimulationVariableTickFragment> SimVariableTickList = Context.GetFragmentView<FMassSimulationVariableTickFragment>();
53 Объявляет — const bool bHasVariableTick = (SimVariableTickList.Num() > 0);
54 Объявляет — const float WorldDeltaTime = Context.GetDeltaTimeSeconds();
56 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
58   Объявляет — const FMassVelocityFragment& Velocity = VelocitiesList[EntityIt];
59   Объявляет — FTransform& Transform = TransformsList[EntityIt].GetMutableTransform();
60   Объявляет — const float DeltaTime = bHasVariableTick ? SimVariableTickList[EntityIt].DeltaTime : WorldDeltaTime;
61   Вызывает Transform.SetTranslation(Transform.GetTranslation() + Velocity.Value * DeltaTime)
```

<a id="sym-664670"></a>

## USpringUpdateProcessor::USpringUpdateProcessor

Plugins/Runtime/MassGameplay/Source/MassMovement/Private/MassSpringMovementProcessors.cpp, строка 18 · function

```
USpringUpdateProcessor::USpringUpdateProcessor()
```

AST · строки 18–25

```
19 Инициализирует — : EntityQuery(*this)
21 Записывает в ExecutionFlags значение (int32)EProcessorExecutionFlags::AllNetModes
22 Вызывает ExecutionOrder.ExecuteAfter.Add(UE::Mass::ProcessorGroupNames::ApplyForces)
23 Вызывает ExecutionOrder.ExecuteAfter.Add(UE::Mass::ProcessorGroupNames::Avoidance)
24 Записывает в ExecutionOrder.ExecuteInGroup значение UE::Mass::ProcessorGroupNames::SpringMovement
```

<a id="sym-664671"></a>

## USpringUpdateProcessor::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassMovement/Private/MassSpringMovementProcessors.cpp, строка 27 · function

```
void USpringUpdateProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 27–37

```
30 Вызывает EntityQuery.AddRequirement<FMassDesiredMovementFragment>(EMassFragmentAccess::ReadOnly)
31 Вызывает EntityQuery.AddConstSharedRequirement<FSpringMovementSettings>(EMassFragmentPresence::All)
32 Вызывает EntityQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadOnly)
33 Вызывает EntityQuery.AddTagRequirement<FMassOffLODTag>(EMassFragmentPresence::None)
36 Вызывает EntityQuery.AddRequirement<FSpringMovementRuntime>(EMassFragmentAccess::ReadWrite)
```

<a id="sym-664672"></a>

## USpringUpdateProcessor::Execute

Plugins/Runtime/MassGameplay/Source/MassMovement/Private/MassSpringMovementProcessors.cpp, строка 39 · function

```
void USpringUpdateProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 39–66

```
41 Объявляет — const float DeltaTime = Context.GetDeltaTimeSeconds();
43 Вызывает EntityQuery.ForEachEntityChunk(Context, [this, DeltaTime](FMassExecutionContext& Context) { const int32 NumEntities = Context.GetNumEntities(); const FSpringMovementSettings& SpringSettings = Context.GetConstSharedFragment<FSpringMovementSettings>(); const TConstArrayView<FMassDesiredMovementFragment> InputList = Context.GetFragmentView<FMassDesiredMovementFragment>(); const TConstArrayView<FTransformFragment> TransformList = Context.GetFragmentView<FTransformFragment>(); const TArrayView<FSpringMovementRuntime> RuntimeList = Context.GetMutableFragmentView<FSpringMovementRuntime>(); for (int32 EntityIndex = 0; EntityIndex < NumEntities; ++EntityIndex) { const FTransformFragment& TransformFragment = TransformList[EntityIndex]; FSpringMovementRuntime& RuntimeFragment = RuntimeList[EntityIndex]; const FMassDesiredMovementFragment& InputFragment = InputList[EntityIndex]; // Update Position + Velocity RuntimeFragment.CurrentPosition = TransformFragment.GetTransform().GetLocation(); SpringMath::SpringCharacterUpdate(RuntimeFragment.CurrentPosition, RuntimeFragment.CurrentVelocity, RuntimeFragment.CurrentAccel, InputFragment.DesiredVelocity, SpringSettings.VelocitySmoothingTime, DeltaTime, SpringSettings.VelocityDeadzoneThreshold); // Update Rotation RuntimeFragment.CurrentFacing = TransformFragment.GetTransform().GetRotation(); SpringMath::CriticalSpringDamperQuat(RuntimeFragment.CurrentFacing, RuntimeFragment.CurrentAngularVelocity, InputFragment.DesiredFacing, SpringSettings.FacingSmoothingTime, DeltaTime); } })
```

<a id="sym-664673"></a>

## USpringUpdateProcessor::Execute::__anonf94da1ea0102

Plugins/Runtime/MassGameplay/Source/MassMovement/Private/MassSpringMovementProcessors.cpp, строка 44 · function

```
USpringUpdateProcessor::Execute::__anonf94da1ea0102(FMassExecutionContext& Context)
```

Лямбда AST · строки 44–65

```
43 Захват лямбды — [this, DeltaTime]
45 Объявляет — const int32 NumEntities = Context.GetNumEntities();
46 Объявляет — const FSpringMovementSettings& SpringSettings = Context.GetConstSharedFragment<FSpringMovementSettings>();
47 Объявляет — const TConstArrayView<FMassDesiredMovementFragment> InputList = Context.GetFragmentView<FMassDesiredMovementFragment>();
48 Объявляет — const TConstArrayView<FTransformFragment> TransformList = Context.GetFragmentView<FTransformFragment>();
49 Объявляет — const TArrayView<FSpringMovementRuntime> RuntimeList = Context.GetMutableFragmentView<FSpringMovementRuntime>();
51 Цикл — for (int32 EntityIndex = 0; EntityIndex < NumEntities; ++EntityIndex)
53   Объявляет — const FTransformFragment& TransformFragment = TransformList[EntityIndex];
54   Объявляет — FSpringMovementRuntime& RuntimeFragment = RuntimeList[EntityIndex];
55   Объявляет — const FMassDesiredMovementFragment& InputFragment = InputList[EntityIndex];
58   Записывает в RuntimeFragment.CurrentPosition значение TransformFragment.GetTransform().GetLocation()
59   Вызывает SpringMath::SpringCharacterUpdate(RuntimeFragment.CurrentPosition, RuntimeFragment.CurrentVelocity, RuntimeFragment.CurrentAccel, InputFragment.DesiredVelocity, SpringSettings.VelocitySmoothingTime, DeltaTime, SpringSettings.VelocityDeadzoneThreshold)
62   Записывает в RuntimeFragment.CurrentFacing значение TransformFragment.GetTransform().GetRotation()
63   Вызывает SpringMath::CriticalSpringDamperQuat(RuntimeFragment.CurrentFacing, RuntimeFragment.CurrentAngularVelocity, InputFragment.DesiredFacing, SpringSettings.FacingSmoothingTime, DeltaTime)
```

<a id="sym-664674"></a>

## USpringApplyMovementProcessor::USpringApplyMovementProcessor

Plugins/Runtime/MassGameplay/Source/MassMovement/Private/MassSpringMovementProcessors.cpp, строка 72 · function

```
USpringApplyMovementProcessor::USpringApplyMovementProcessor()
```

AST · строки 72–78

```
73 Инициализирует — : EntityQuery(*this)
75 Записывает в ExecutionFlags значение (int32)EProcessorExecutionFlags::AllNetModes
76 Вызывает ExecutionOrder.ExecuteAfter.Add(UE::Mass::ProcessorGroupNames::Movement)
77 Вызывает ExecutionOrder.ExecuteBefore.Add(UE::Mass::ProcessorGroupNames::UpdateWorldFromMass)
```

<a id="sym-664675"></a>

## USpringApplyMovementProcessor::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassMovement/Private/MassSpringMovementProcessors.cpp, строка 80 · function

```
void USpringApplyMovementProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 80–92

```
83 Вызывает EntityQuery.AddRequirement<FSpringMovementRuntime>(EMassFragmentAccess::ReadOnly)
86 Вызывает EntityQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadWrite)
87 Вызывает EntityQuery.AddRequirement<FMassVelocityFragment>(EMassFragmentAccess::ReadWrite)
90 Вызывает EntityQuery.AddTagRequirement<FMassCustomMovementTag>(EMassFragmentPresence::None)
91 Вызывает EntityQuery.AddTagRequirement<FMassOffLODTag>(EMassFragmentPresence::None)
```

<a id="sym-664676"></a>

## USpringApplyMovementProcessor::Execute

Plugins/Runtime/MassGameplay/Source/MassMovement/Private/MassSpringMovementProcessors.cpp, строка 94 · function

```
void USpringApplyMovementProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 94–118

```
96 Вызывает EntityQuery.ForEachEntityChunk(Context, [](FMassExecutionContext& Context) { const int32 NumEntities = Context.GetNumEntities(); const TConstArrayView<FSpringMovementRuntime> RuntimeList = Context.GetFragmentView<FSpringMovementRuntime>(); const TArrayView<FTransformFragment> TransformList = Context.GetMutableFragmentView<FTransformFragment>(); const TArrayView<FMassVelocityFragment> VelocityList = Context.GetMutableFragmentView<FMassVelocityFragment>(); for (int32 EntityIndex = 0; EntityIndex < NumEntities; ++EntityIndex) { const FSpringMovementRuntime& RuntimeFragment = RuntimeList[EntityIndex]; FTransformFragment& TransformFragment = TransformList[EntityIndex]; FMassVelocityFragment& VelocityFragment = VelocityList[EntityIndex]; TransformFragment.GetMutableTransform().SetTranslation(RuntimeFragment.CurrentPosition); TransformFragment.GetMutableTransform().SetRotation(RuntimeFragment.CurrentFacing); #if WITH_MASSGAMEPLAY_DEBUG VelocityFragment.DebugPreviousValue = VelocityFragment.Value; #endif VelocityFragment.Value = RuntimeFragment.CurrentVelocity; } })
```

<a id="sym-664677"></a>

## USpringApplyMovementProcessor::Execute::__anonf94da1ea0202

Plugins/Runtime/MassGameplay/Source/MassMovement/Private/MassSpringMovementProcessors.cpp, строка 97 · function

```
USpringApplyMovementProcessor::Execute::__anonf94da1ea0202(FMassExecutionContext& Context)
```

Лямбда AST · строки 97–117

```
96 Захват лямбды — []
98 Объявляет — const int32 NumEntities = Context.GetNumEntities();
99 Объявляет — const TConstArrayView<FSpringMovementRuntime> RuntimeList = Context.GetFragmentView<FSpringMovementRuntime>();
100 Объявляет — const TArrayView<FTransformFragment> TransformList = Context.GetMutableFragmentView<FTransformFragment>();
101 Объявляет — const TArrayView<FMassVelocityFragment> VelocityList = Context.GetMutableFragmentView<FMassVelocityFragment>();
103 Цикл — for (int32 EntityIndex = 0; EntityIndex < NumEntities; ++EntityIndex)
105   Объявляет — const FSpringMovementRuntime& RuntimeFragment = RuntimeList[EntityIndex];
106   Объявляет — FTransformFragment& TransformFragment = TransformList[EntityIndex];
107   Объявляет — FMassVelocityFragment& VelocityFragment = VelocityList[EntityIndex];
109   Вызывает TransformFragment.GetMutableTransform().SetTranslation(RuntimeFragment.CurrentPosition)
110   Вызывает TransformFragment.GetMutableTransform().SetRotation(RuntimeFragment.CurrentFacing)
112   Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
113     Записывает в VelocityFragment.DebugPreviousValue значение VelocityFragment.Value
115   Записывает в VelocityFragment.Value значение RuntimeFragment.CurrentVelocity
```

<a id="sym-664678"></a>

## USpringMovementLODResyncObserver::USpringMovementLODResyncObserver

Plugins/Runtime/MassGameplay/Source/MassMovement/Private/MassSpringMovementProcessors.cpp, строка 124 · function

```
USpringMovementLODResyncObserver::USpringMovementLODResyncObserver()
```

AST · строки 124–130

```
125 Инициализирует — : EntityQuery(*this)
127 Вызывает ObservedTypes.Add(FMassOffLODTag::StaticStruct())
128 Записывает в ObservedOperations значение EMassObservedOperationFlags::RemoveElement
129 Записывает в ExecutionFlags значение (int32)EProcessorExecutionFlags::AllNetModes
```

<a id="sym-664679"></a>

## USpringMovementLODResyncObserver::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassMovement/Private/MassSpringMovementProcessors.cpp, строка 132 · function

```
void USpringMovementLODResyncObserver::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 132–137

```
134 Вызывает EntityQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadOnly)
135 Вызывает EntityQuery.AddRequirement<FMassVelocityFragment>(EMassFragmentAccess::ReadOnly)
136 Вызывает EntityQuery.AddRequirement<FSpringMovementRuntime>(EMassFragmentAccess::ReadWrite)
```

<a id="sym-664680"></a>

## USpringMovementLODResyncObserver::Execute

Plugins/Runtime/MassGameplay/Source/MassMovement/Private/MassSpringMovementProcessors.cpp, строка 139 · function

```
void USpringMovementLODResyncObserver::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 139–161

```
141 Вызывает EntityQuery.ForEachEntityChunk(Context, [](FMassExecutionContext& Context) { const int32 NumEntities = Context.GetNumEntities(); const TConstArrayView<FTransformFragment> TransformList = Context.GetFragmentView<FTransformFragment>(); const TConstArrayView<FMassVelocityFragment> VelocityList = Context.GetFragmentView<FMassVelocityFragment>(); const TArrayView<FSpringMovementRuntime> RuntimeList = Context.GetMutableFragmentView<FSpringMovementRuntime>(); for (int32 EntityIndex = 0; EntityIndex < NumEntities; ++EntityIndex) { const FTransformFragment& TransformFragment = TransformList[EntityIndex]; const FMassVelocityFragment& VelocityFragment = VelocityList[EntityIndex]; FSpringMovementRuntime& RuntimeFragment = RuntimeList[EntityIndex]; RuntimeFragment.CurrentPosition = TransformFragment.GetTransform().GetLocation(); RuntimeFragment.CurrentVelocity = VelocityFragment.Value; RuntimeFragment.CurrentAccel = FVector::ZeroVector; RuntimeFragment.CurrentFacing = TransformFragment.GetTransform().GetRotation(); RuntimeFragment.CurrentAngularVelocity = FVector::ZeroVector; } })
```

<a id="sym-664681"></a>

## USpringMovementLODResyncObserver::Execute::__anonf94da1ea0302

Plugins/Runtime/MassGameplay/Source/MassMovement/Private/MassSpringMovementProcessors.cpp, строка 142 · function

```
USpringMovementLODResyncObserver::Execute::__anonf94da1ea0302(FMassExecutionContext& Context)
```

Лямбда AST · строки 142–160

```
141 Захват лямбды — []
143 Объявляет — const int32 NumEntities = Context.GetNumEntities();
144 Объявляет — const TConstArrayView<FTransformFragment> TransformList = Context.GetFragmentView<FTransformFragment>();
145 Объявляет — const TConstArrayView<FMassVelocityFragment> VelocityList = Context.GetFragmentView<FMassVelocityFragment>();
146 Объявляет — const TArrayView<FSpringMovementRuntime> RuntimeList = Context.GetMutableFragmentView<FSpringMovementRuntime>();
148 Цикл — for (int32 EntityIndex = 0; EntityIndex < NumEntities; ++EntityIndex)
150   Объявляет — const FTransformFragment& TransformFragment = TransformList[EntityIndex];
151   Объявляет — const FMassVelocityFragment& VelocityFragment = VelocityList[EntityIndex];
152   Объявляет — FSpringMovementRuntime& RuntimeFragment = RuntimeList[EntityIndex];
154   Записывает в RuntimeFragment.CurrentPosition значение TransformFragment.GetTransform().GetLocation()
155   Записывает в RuntimeFragment.CurrentVelocity значение VelocityFragment.Value
156   Записывает в RuntimeFragment.CurrentAccel значение FVector::ZeroVector
157   Записывает в RuntimeFragment.CurrentFacing значение TransformFragment.GetTransform().GetRotation()
158   Записывает в RuntimeFragment.CurrentAngularVelocity значение FVector::ZeroVector
```

<a id="sym-664682"></a>

## USpringMovementTrait::BuildTemplate

Plugins/Runtime/MassGameplay/Source/MassMovement/Private/MassSpringMovementTrait.cpp, строка 11 · function

```
void USpringMovementTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

AST · строки 11–18

```
13 Вызывает BuildContext.AddFragment<FSpringMovementRuntime>()
15 Объявляет — FMassEntityManager& EntityManager = UE::Mass::Utils::GetEntityManagerChecked(World);
16 Объявляет — const FConstSharedStruct SpringSettingsFragment = EntityManager.GetOrCreateConstSharedFragment(SpringSettings);
17 Вызывает BuildContext.AddConstSharedFragment(SpringSettingsFragment)
```

<a id="sym-664683"></a>

## UMassVelocityRandomizerTrait::BuildTemplate

Plugins/Runtime/MassGameplay/Source/MassMovement/Private/MassVelocityRandomizerTrait.cpp, строка 15 · function

```
void UMassVelocityRandomizerTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

AST · строки 15–23

```
17 Объявляет — FMassVelocityFragment& VelocityTemplate = BuildContext.AddFragment_GetRef<FMassVelocityFragment>();
20 Записывает в VelocityTemplate.Value.X значение MinSpeed
21 Записывает в VelocityTemplate.Value.Y значение MaxSpeed
22 Записывает в VelocityTemplate.Value.Z значение bSetZComponent ? 1.f : 0.f
```

<a id="sym-664684"></a>

## UMassRandomVelocityInitializer::UMassRandomVelocityInitializer

Plugins/Runtime/MassGameplay/Source/MassMovement/Private/MassVelocityRandomizerTrait.cpp, строка 28 · function

```
UMassRandomVelocityInitializer::UMassRandomVelocityInitializer()
```

AST · строки 28–34

```
29 Инициализирует — : EntityQuery(*this)
31 Вызывает ObservedTypes.Add(FMassVelocityFragment::StaticStruct())
32 Записывает в ObservedOperations значение EMassObservedOperationFlags::Add
33 Вызывает RandomStream.Initialize(UE::Mass::Utils::GenerateRandomSeed())
```

<a id="sym-664685"></a>

## UMassRandomVelocityInitializer::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassMovement/Private/MassVelocityRandomizerTrait.cpp, строка 36 · function

```
void UMassRandomVelocityInitializer::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 36–39

```
38 Вызывает EntityQuery.AddRequirement<FMassVelocityFragment>(EMassFragmentAccess::ReadWrite)
```

<a id="sym-664686"></a>

## UMassRandomVelocityInitializer::Execute

Plugins/Runtime/MassGameplay/Source/MassMovement/Private/MassVelocityRandomizerTrait.cpp, строка 41 · function

```
void UMassRandomVelocityInitializer::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 41–58

```
44 Вызывает EntityQuery.ForEachEntityChunk(Context, ([this](FMassExecutionContext& Context) { const TArrayView<FMassVelocityFragment> VelocitiesList = Context.GetMutableFragmentView<FMassVelocityFragment>(); for (FMassVelocityFragment& VelocityFragment : VelocitiesList) { // the given VelocityFragment's value is encoding the initialization parameters, as per comment in // UMassVelocityRandomizerTrait::BuildTemplate const FVector RandomVector = VelocityFragment.Value.Z != 0.f ? FVector(RandomStream.FRandRange(-1.f, 1.f), RandomStream.FRandRange(-1.f, 1.f), RandomStream.FRandRange(-1.f, 1.f)).GetSafeNormal() : FVector(RandomStream.FRandRange(-1.f, 1.f), RandomStream.FRandRange(-1.f, 1.f), 0).GetSafeNormal(); VelocityFragment.Value = RandomVector * RandomStream.FRandRange(VelocityFragment.Value.X, VelocityFragment.Value.Y); } }))
```

<a id="sym-664687"></a>

## UMassRandomVelocityInitializer::Execute::__anon9e4421c70102

Plugins/Runtime/MassGameplay/Source/MassMovement/Private/MassVelocityRandomizerTrait.cpp, строка 45 · function

```
UMassRandomVelocityInitializer::Execute::__anon9e4421c70102(FMassExecutionContext& Context)
```

Лямбда AST · строки 45–57

```
44 Захват лямбды — [this]
46 Объявляет — const TArrayView<FMassVelocityFragment> VelocitiesList = Context.GetMutableFragmentView<FMassVelocityFragment>();
47 Перебор — for (FMassVelocityFragment& VelocityFragment : VelocitiesList)
51   Объявляет — const FVector RandomVector = VelocityFragment.Value.Z != 0.f ? FVector(RandomStream.FRandRange(-1.f, 1.f), RandomStream.FRandRange(-1.f, 1.f), RandomStream.FRandRange(-1.f, 1.f)).GetSafeNormal() : FVector(RandomStream.FRandRange(-1.f, 1.f), RandomStream.FRandRange(-1.f, 1.f), 0).GetSafeNormal();
55   Записывает в VelocityFragment.Value значение RandomVector * RandomStream.FRandRange(VelocityFragment.Value.X, VelocityFragment.Value.Y)
```

<a id="sym-664688"></a>

## UMassSimpleMovementTrait::BuildTemplate

Plugins/Runtime/MassGameplay/Source/MassMovement/Public/Example/MassSimpleMovementTrait.h, строка 27 · prototype

```
UE_API void UMassSimpleMovementTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

[Разбор связанной реализации](symbols-0665.md#sym-664665)

<a id="sym-664689"></a>

## UMassSimpleMovementProcessor::UMassSimpleMovementProcessor

Plugins/Runtime/MassGameplay/Source/MassMovement/Public/Example/MassSimpleMovementTrait.h, строка 36 · prototype

```
UE_API UMassSimpleMovementProcessor::UMassSimpleMovementProcessor()
```

[Разбор связанной реализации](symbols-0665.md#sym-664666)

<a id="sym-664690"></a>

## UMassSimpleMovementProcessor::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassMovement/Public/Example/MassSimpleMovementTrait.h, строка 39 · prototype

```
UE_API void UMassSimpleMovementProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0665.md#sym-664667)

<a id="sym-664691"></a>

## UMassSimpleMovementProcessor::Execute

Plugins/Runtime/MassGameplay/Source/MassMovement/Public/Example/MassSimpleMovementTrait.h, строка 40 · prototype

```
UE_API void UMassSimpleMovementProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0665.md#sym-664668)

<a id="sym-664692"></a>

## UMassVelocityRandomizerTrait::BuildTemplate

Plugins/Runtime/MassGameplay/Source/MassMovement/Public/Example/MassVelocityRandomizerTrait.h, строка 21 · prototype

```
UE_API void UMassVelocityRandomizerTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

[Разбор связанной реализации](symbols-0665.md#sym-664683)

<a id="sym-664693"></a>

## UMassRandomVelocityInitializer::UMassRandomVelocityInitializer

Plugins/Runtime/MassGameplay/Source/MassMovement/Public/Example/MassVelocityRandomizerTrait.h, строка 41 · prototype

```
UE_API UMassRandomVelocityInitializer::UMassRandomVelocityInitializer()
```

[Разбор связанной реализации](symbols-0665.md#sym-664684)

<a id="sym-664694"></a>

## UMassRandomVelocityInitializer::SetParameters

Plugins/Runtime/MassGameplay/Source/MassMovement/Public/Example/MassVelocityRandomizerTrait.h, строка 43 · prototype

```
UE_API void UMassRandomVelocityInitializer::SetParameters(const float InMinSpeed,const float InMaxSpeed,const bool bInSetZComponent)
```

Реализация для этой записи пока не установлена.

<a id="sym-664695"></a>

## UMassRandomVelocityInitializer::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassMovement/Public/Example/MassVelocityRandomizerTrait.h, строка 46 · prototype

```
UE_API void UMassRandomVelocityInitializer::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0665.md#sym-664685)

<a id="sym-664696"></a>

## UMassRandomVelocityInitializer::Execute

Plugins/Runtime/MassGameplay/Source/MassMovement/Public/Example/MassVelocityRandomizerTrait.h, строка 47 · prototype

```
UE_API void UMassRandomVelocityInitializer::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0665.md#sym-664686)

<a id="sym-664697"></a>

## IMassMovementModule::Get

Plugins/Runtime/MassGameplay/Source/MassMovement/Public/IMassMovementModule.h, строка 25 · function

```
IMassMovementModule & IMassMovementModule::Get()
```

Границы Ctags · строки 25–28

```
27 Возвращает FModuleManager::LoadModuleChecked<IMassMovementModule>( "MassMovement" )
```

<a id="sym-664698"></a>

## IMassMovementModule::IsAvailable

Plugins/Runtime/MassGameplay/Source/MassMovement/Public/IMassMovementModule.h, строка 35 · function

```
bool IMassMovementModule::IsAvailable()
```

AST · строки 35–38

```
37 Возвращает FModuleManager::Get().IsModuleLoaded( "MassMovement" )
```

<a id="sym-664699"></a>

## UE::MassMovement::Delegates::DECLARE_MULTICAST_DELEGATE

Plugins/Runtime/MassGameplay/Source/MassMovement/Public/MassMovementDelegates.h, строка 15 · prototype

```
UE::MassMovement::Delegates::DECLARE_MULTICAST_DELEGATE(FOnMassMovementNamesChanged)
```

Явное объявление · строки 15–15

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMassMovementNamesChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-664700"></a>

## FMassMovementParameters::GetValidated

Plugins/Runtime/MassGameplay/Source/MassMovement/Public/MassMovementFragments.h, строка 86 · function

```
FMassMovementParameters FMassMovementParameters::GetValidated() const
```

AST · строки 86–91

```
88 Объявляет — FMassMovementParameters Copy = *this;
89 Вызывает Copy.Update()
90 Возвращает Copy
```

<a id="sym-664701"></a>

## FMassMovementParameters::Update

Plugins/Runtime/MassGameplay/Source/MassMovement/Public/MassMovementFragments.h, строка 94 · prototype

```
void FMassMovementParameters::Update()
```

[Разбор связанной реализации](symbols-0665.md#sym-664646)

Комментарий исходника

```
Updates internal values for faster desired speed generation.
```

<a id="sym-664702"></a>

## FMassMovementParameters::GenerateDesiredSpeed

Plugins/Runtime/MassGameplay/Source/MassMovement/Public/MassMovementFragments.h, строка 97 · function

```
float FMassMovementParameters::GenerateDesiredSpeed(const FMassMovementStyleRef & Style,const int32 UniqueId) const
```

AST · строки 97–122

```
99 Объявляет — float DesiredSpeed = DefaultDesiredSpeed;
100 Объявляет — float DesiredSpeedVariance = DefaultDesiredSpeedVariance;
102 Объявляет — const FMassMovementStyleParameters* StyleParams = MovementStyles.FindByPredicate([&Style](const FMassMovementStyleParameters& Config) { return Config.Style.ID == Style.ID; });
107 Если (StyleParams != nullptr)
109   Объявляет — const float Prob = UE::RandomSequence::FRand(UniqueId);
110   Перебор — for (const FMassMovementStyleSpeedParameters& Speed : StyleParams->DesiredSpeeds)
112     Если (Prob < Speed.ProbabilityThreshold)
114       Записывает в DesiredSpeed значение Speed.Speed
115       Записывает в DesiredSpeedVariance значение Speed.Variance
116       Выходит из ближайшего цикла или switch — break;
121 Возвращает DesiredSpeed * UE::RandomSequence::RandRange(UniqueId, 1.0f - DesiredSpeedVariance, 1.0f + DesiredSpeedVariance)
121 Операция — ;
```

<a id="sym-664703"></a>

## FMassMovementParameters::GenerateDesiredSpeed::__anon60a6cd140102

Plugins/Runtime/MassGameplay/Source/MassMovement/Public/MassMovementFragments.h, строка 103 · function

```
FMassMovementParameters::GenerateDesiredSpeed::__anon60a6cd140102(const FMassMovementStyleParameters& Config)
```

Лямбда AST · строки 103–105

```
102 Захват лямбды — [&Style]
104 Возвращает Config.Style.ID == Style.ID
```

<a id="sym-664704"></a>

## UMassMovementSettings::UMassMovementSettings

Plugins/Runtime/MassGameplay/Source/MassMovement/Public/MassMovementSettings.h, строка 18 · prototype

```
UMassMovementSettings::UMassMovementSettings(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0665.md#sym-664660)

<a id="sym-664705"></a>

## UMassMovementSettings::Get

Plugins/Runtime/MassGameplay/Source/MassMovement/Public/MassMovementSettings.h, строка 20 · function

```
const UMassMovementSettings * UMassMovementSettings::Get()
```

AST · строки 20–23

```
22 Возвращает GetDefault<UMassMovementSettings>()
```

<a id="sym-664706"></a>

## UMassMovementSettings::GetMovementStyles

Plugins/Runtime/MassGameplay/Source/MassMovement/Public/MassMovementSettings.h, строка 25 · function

```
TConstArrayView<FMassMovementStyle> UMassMovementSettings::GetMovementStyles() const
```

AST · строки 25–25

```
25 Возвращает MovementStyles
```

<a id="sym-664707"></a>

## UMassMovementSettings::GetMovementStyleByID

Plugins/Runtime/MassGameplay/Source/MassMovement/Public/MassMovementSettings.h, строка 26 · prototype

```
const FMassMovementStyle * UMassMovementSettings::GetMovementStyleByID(const FGuid ID) const
```

[Разбор связанной реализации](symbols-0665.md#sym-664662)

<a id="sym-664708"></a>

## UMassMovementSettings::PostEditChangeChainProperty

Plugins/Runtime/MassGameplay/Source/MassMovement/Public/MassMovementSettings.h, строка 31 · prototype

```
void UMassMovementSettings::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0665.md#sym-664661)

<a id="sym-664709"></a>

## USpringUpdateProcessor::USpringUpdateProcessor

Plugins/Runtime/MassGameplay/Source/MassMovement/Public/MassSpringMovementProcessors.h, строка 22 · prototype

```
USpringUpdateProcessor::USpringUpdateProcessor()
```

[Разбор связанной реализации](symbols-0665.md#sym-664670)

<a id="sym-664710"></a>

## USpringUpdateProcessor::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassMovement/Public/MassSpringMovementProcessors.h, строка 25 · prototype

```
void USpringUpdateProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0665.md#sym-664671)

<a id="sym-664711"></a>

## USpringUpdateProcessor::Execute

Plugins/Runtime/MassGameplay/Source/MassMovement/Public/MassSpringMovementProcessors.h, строка 26 · prototype

```
void USpringUpdateProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0665.md#sym-664672)

<a id="sym-664712"></a>

## USpringApplyMovementProcessor::USpringApplyMovementProcessor

Plugins/Runtime/MassGameplay/Source/MassMovement/Public/MassSpringMovementProcessors.h, строка 40 · prototype

```
USpringApplyMovementProcessor::USpringApplyMovementProcessor()
```

[Разбор связанной реализации](symbols-0665.md#sym-664674)

<a id="sym-664713"></a>

## USpringApplyMovementProcessor::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassMovement/Public/MassSpringMovementProcessors.h, строка 43 · prototype

```
void USpringApplyMovementProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0665.md#sym-664675)

<a id="sym-664714"></a>

## USpringApplyMovementProcessor::Execute

Plugins/Runtime/MassGameplay/Source/MassMovement/Public/MassSpringMovementProcessors.h, строка 44 · prototype

```
void USpringApplyMovementProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0665.md#sym-664676)

<a id="sym-664715"></a>

## USpringMovementLODResyncObserver::USpringMovementLODResyncObserver

Plugins/Runtime/MassGameplay/Source/MassMovement/Public/MassSpringMovementProcessors.h, строка 59 · prototype

```
USpringMovementLODResyncObserver::USpringMovementLODResyncObserver()
```

[Разбор связанной реализации](symbols-0665.md#sym-664678)

<a id="sym-664716"></a>

## USpringMovementLODResyncObserver::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassMovement/Public/MassSpringMovementProcessors.h, строка 62 · prototype

```
void USpringMovementLODResyncObserver::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0665.md#sym-664679)

<a id="sym-664717"></a>

## USpringMovementLODResyncObserver::Execute

Plugins/Runtime/MassGameplay/Source/MassMovement/Public/MassSpringMovementProcessors.h, строка 63 · prototype

```
void USpringMovementLODResyncObserver::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0665.md#sym-664680)

<a id="sym-664718"></a>

## USpringMovementTrait::BuildTemplate

Plugins/Runtime/MassGameplay/Source/MassMovement/Public/MassSpringMovementTrait.h, строка 38 · prototype

```
void USpringMovementTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

[Разбор связанной реализации](symbols-0665.md#sym-664682)

<a id="sym-664719"></a>

## UMassApplyForceProcessor::UMassApplyForceProcessor

Plugins/Runtime/MassGameplay/Source/MassMovement/Public/Movement/MassMovementProcessors.h, строка 21 · prototype

```
UE_API UMassApplyForceProcessor::UMassApplyForceProcessor()
```

[Разбор связанной реализации](symbols-0665.md#sym-664651)

<a id="sym-664720"></a>

## UMassApplyForceProcessor::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassMovement/Public/Movement/MassMovementProcessors.h, строка 24 · prototype

```
UE_API void UMassApplyForceProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0665.md#sym-664652)

<a id="sym-664721"></a>

## UMassApplyForceProcessor::Execute

Plugins/Runtime/MassGameplay/Source/MassMovement/Public/Movement/MassMovementProcessors.h, строка 25 · prototype

```
UE_API void UMassApplyForceProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0665.md#sym-664653)

<a id="sym-664722"></a>

## UMassApplyMovementProcessor::UMassApplyMovementProcessor

Plugins/Runtime/MassGameplay/Source/MassMovement/Public/Movement/MassMovementProcessors.h, строка 43 · prototype

```
UE_API UMassApplyMovementProcessor::UMassApplyMovementProcessor()
```

[Разбор связанной реализации](symbols-0665.md#sym-664655)

<a id="sym-664723"></a>

## UMassApplyMovementProcessor::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassMovement/Public/Movement/MassMovementProcessors.h, строка 46 · prototype

```
UE_API void UMassApplyMovementProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0665.md#sym-664656)

<a id="sym-664724"></a>

## UMassApplyMovementProcessor::Execute

Plugins/Runtime/MassGameplay/Source/MassMovement/Public/Movement/MassMovementProcessors.h, строка 47 · prototype

```
UE_API void UMassApplyMovementProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0665.md#sym-664657)

<a id="sym-664725"></a>

## UMassMovementTrait::BuildTemplate

Plugins/Runtime/MassGameplay/Source/MassMovement/Public/Movement/MassMovementTrait.h, строка 17 · prototype

```
UE_API void UMassMovementTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

[Разбор связанной реализации](symbols-0665.md#sym-664664)

<a id="sym-664726"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/MassGameplay/Source/MassMovementEditor/Private/MassMovementEditorModule.cpp, строка 12 · function

```
IMPLEMENT_MODULE(FMassMovementEditorModule,MassMovementEditor)
```

Границы Ctags · строки 12–19

```
17 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
18 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(TEXT("MassMovementStyleRef"), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FMassMovementStyleRefDetails::MakeInstance))
```

<a id="sym-664727"></a>

## FMassMovementEditorModule::ShutdownModule

Plugins/Runtime/MassGameplay/Source/MassMovementEditor/Private/MassMovementEditorModule.cpp, строка 21 · function

```
void FMassMovementEditorModule::ShutdownModule()
```

AST · строки 21–31

```
23 Вызывает UToolMenus::UnRegisterStartupCallback(this)
24 Вызывает UToolMenus::UnregisterOwner(this)
26 Если (FModuleManager::Get().IsModuleLoaded(TEXT("PropertyEditor")))
28   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
29   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(TEXT("MassMovementStyleRef"))
```

<a id="sym-664728"></a>

## FMassMovementStyleRefDetails::MakeInstance

Plugins/Runtime/MassGameplay/Source/MassMovementEditor/Private/MassMovementStyleRefDetails.cpp, строка 19 · function

```
TSharedRef<IPropertyTypeCustomization> FMassMovementStyleRefDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FMassMovementStyleRefDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает MakeShareable(new FMassMovementStyleRefDetails)
```

<a id="sym-664729"></a>

## FMassMovementStyleRefDetails::CustomizeHeader

Plugins/Runtime/MassGameplay/Source/MassMovementEditor/Private/MassMovementStyleRefDetails.cpp, строка 24 · function

```
void FMassMovementStyleRefDetails::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 24–48

```
26 Записывает в StructProperty значение StructPropertyHandle
27 Записывает в PropUtils значение StructCustomizationUtils.GetPropertyUtilities().Get()
29 Записывает в NameProperty значение StructProperty->GetChildHandle(TEXT("Name"))
30 Записывает в IDProperty значение StructProperty->GetChildHandle(TEXT("ID"))
32 Операция — HeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SComboButton) .OnGetMenuContent(this, &FMassMovementStyleRefDetails::OnGetProfileContent) .ButtonContent() [ SNew(STextBlock) .Text(this, &FMassMovementStyleRefDetails::GetCurrentProfileDesc) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
```

<a id="sym-664730"></a>

## FMassMovementStyleRefDetails::CustomizeChildren

Plugins/Runtime/MassGameplay/Source/MassMovementEditor/Private/MassMovementStyleRefDetails.cpp, строка 50 · function

```
void FMassMovementStyleRefDetails::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 50–52

```
51 Пустое тело функции.
```

<a id="sym-664731"></a>

## FMassMovementStyleRefDetails::OnProfileComboChange

Plugins/Runtime/MassGameplay/Source/MassMovementEditor/Private/MassMovementStyleRefDetails.cpp, строка 54 · function

```
void FMassMovementStyleRefDetails::OnProfileComboChange(int32 Idx)
```

AST · строки 54–91

```
56 Если (Idx == -1)
58   Объявляет — const UMassSettings* MassSettings = GetDefault<UMassSettings>();
59   Вызывает check(MassSettings)
62   Вызывает FModuleManager::LoadModuleChecked<ISettingsModule>("Settings").ShowViewer(MassSettings->GetContainerName(), MassSettings->GetCategoryName(), MassSettings->GetSectionName())
63   Завершает вызов без значения
66 Объявляет — const UMassMovementSettings* MovementSettings = GetDefault<UMassMovementSettings>();
67 Вызывает check(MovementSettings)
69 Объявляет — TConstArrayView<FMassMovementStyle> MovementStyles = MovementSettings->GetMovementStyles();
70 Если (MovementStyles.IsValidIndex(Idx))
72   Объявляет — const FMassMovementStyle& Style = MovementStyles[Idx];
74   Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("SetPropertyValue", "Set {0}"), StructProperty->GetPropertyDisplayName()));
76   Если (NameProperty)
78     Вызывает NameProperty->SetValue(Style.Name, EPropertyValueSetFlags::NotTransactable)
81   Если (IDProperty)
83     Вызывает UE::MassMovement::PropertyUtils::SetValue<FGuid>(IDProperty, Style.ID, EPropertyValueSetFlags::NotTransactable)
86   Если (PropUtils)
88     Вызывает PropUtils->ForceRefresh()
```

<a id="sym-664732"></a>

## FMassMovementStyleRefDetails::OnGetProfileContent

Plugins/Runtime/MassGameplay/Source/MassMovementEditor/Private/MassMovementStyleRefDetails.cpp, строка 93 · function

```
TSharedRef<SWidget> FMassMovementStyleRefDetails::OnGetProfileContent() const
```

AST · строки 93–111

```
95 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
96 Объявляет — const UMassMovementSettings* Settings = GetDefault<UMassMovementSettings>();
97 Вызывает check(Settings)
99 Объявляет — FUIAction NewItemAction(FExecuteAction::CreateSP(const_cast<FMassMovementStyleRefDetails*>(this), &FMassMovementStyleRefDetails::OnProfileComboChange, -1));
100 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("CreateOrEditStyles", "Create or Edit Movement Style..."), TAttribute<FText>(), FSlateIcon(), NewItemAction)
101 Вызывает MenuBuilder.AddMenuSeparator()
103 Объявляет — TConstArrayView<FMassMovementStyle> MovementStyles = Settings->GetMovementStyles();
104 Цикл — for (int32 Index = 0; Index < MovementStyles.Num(); Index++)
106   Объявляет — const FMassMovementStyle& Style = MovementStyles[Index];
107   Объявляет — FUIAction ItemAction(FExecuteAction::CreateSP(const_cast<FMassMovementStyleRefDetails*>(this), &FMassMovementStyleRefDetails::OnProfileComboChange, Index));
108   Вызывает MenuBuilder.AddMenuEntry(FText::FromName(Style.Name), TAttribute<FText>(), FSlateIcon(), ItemAction)
110 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-664733"></a>

## FMassMovementStyleRefDetails::GetCurrentProfileDesc

Plugins/Runtime/MassGameplay/Source/MassMovementEditor/Private/MassMovementStyleRefDetails.cpp, строка 113 · function

```
FText FMassMovementStyleRefDetails::GetCurrentProfileDesc() const
```

AST · строки 113–147

```
115 Объявляет — TOptional<FGuid> IDOpt = UE::MassMovement::PropertyUtils::GetValue<FGuid>(IDProperty);
116 Если (IDOpt.IsSet())
118   Объявляет — const FGuid ID = IDOpt.GetValue();
119   Если (ID.IsValid())
121     Объявляет — const UMassMovementSettings* Settings = GetDefault<UMassMovementSettings>();
122     Вызывает check(Settings)
124     Объявляет — const FMassMovementStyle* Style = Settings->GetMovementStyleByID(ID);
125     Если (Style)
127       Возвращает FText::FromName(Style->Name)
129     Иначе
131       Объявляет — FName OldProfileName;
132       Если (NameProperty && NameProperty->GetValue(OldProfileName) == FPropertyAccess::Success)
134         Объявляет — FFormatNamedArguments Args;
135         Вызывает Args.Add(TEXT("Identifier"), FText::FromName(OldProfileName))
136         Возвращает FText::Format(LOCTEXT("InvalidStyle", "Invalid Style {Identifier}"), Args)
140   Иначе
142     Возвращает LOCTEXT("Invalid", "Invalid")
146 Возвращает FText()
```

<a id="sym-664734"></a>

## FMassMovementEditorModule::StartupModule

Plugins/Runtime/MassGameplay/Source/MassMovementEditor/Public/MassMovementEditorModule.h, строка 23 · prototype

```
void FMassMovementEditorModule::StartupModule()
```

Комментарий исходника

```
Begin IModuleInterface
```

<a id="sym-664735"></a>

## FMassMovementEditorModule::ShutdownModule

Plugins/Runtime/MassGameplay/Source/MassMovementEditor/Public/MassMovementEditorModule.h, строка 24 · prototype

```
void FMassMovementEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0665.md#sym-664727)

<a id="sym-664736"></a>

## UE::MassMovement::PropertyUtils::GetValue

Plugins/Runtime/MassGameplay/Source/MassMovementEditor/Public/MassMovementPropertyUtils.h, строка 18 · function

```
TOptional<T> UE::MassMovement::PropertyUtils::GetValue(const TSharedPtr<IPropertyHandle> & ValueProperty)
```

AST · строки 18–59

```
20 Если (!ValueProperty)
22   Возвращает TOptional<T>()
25 Объявляет — FStructProperty* StructProperty = CastFieldChecked<FStructProperty>(ValueProperty->GetProperty());
26 Если (!StructProperty)
28   Возвращает TOptional<T>()
30 Если (StructProperty->Struct != TBaseStructure<T>::Get())
32   Возвращает TOptional<T>()
35 Объявляет — T Value = T();
36 Объявляет — bool bValueSet = false;
38 Объявляет — TArray<void*> RawData;
39 Вызывает ValueProperty->AccessRawData(RawData)
40 Перебор — for (void* Data : RawData)
42   Если (Data)
44     Объявляет — T CurValue = *reinterpret_cast<T*>(Data);
45     Если (!bValueSet)
47       Записывает в bValueSet значение true
48       Записывает в Value значение CurValue
50     Иначе
50       Если (CurValue != Value)
53         Возвращает TOptional<T>()
58 Возвращает TOptional<T>(Value)
```

<a id="sym-664737"></a>

## UE::MassMovement::PropertyUtils::SetValue

Plugins/Runtime/MassGameplay/Source/MassMovementEditor/Public/MassMovementPropertyUtils.h, строка 63 · function

```
void UE::MassMovement::PropertyUtils::SetValue(TSharedPtr<IPropertyHandle> & ValueProperty,T NewValue,EPropertyValueSetFlags::Type Flags=0)
```

AST · строки 63–113

```
65 Если (!ValueProperty)
67   Завершает вызов без значения
70 Объявляет — FStructProperty* StructProperty = CastFieldChecked<FStructProperty>(ValueProperty->GetProperty());
71 Если (!StructProperty)
73   Завершает вызов без значения
75 Если (StructProperty->Struct != TBaseStructure<T>::Get())
77   Завершает вызов без значения
80 Объявляет — const bool bTransactable = (Flags & EPropertyValueSetFlags::NotTransactable) == 0;
81 Объявляет — bool bNotifiedPreChange = false;
82 Объявляет — TArray<void*> RawData;
83 Вызывает ValueProperty->AccessRawData(RawData)
84 Перебор — for (void* Data : RawData)
86   Если (Data)
88     Если (!bNotifiedPreChange)
90       Если (bTransactable && GEditor)
92         Вызывает GEditor->BeginTransaction(FText::Format(LOCTEXT("SetPropertyValue", "Set {0}"), ValueProperty->GetPropertyDisplayName()))
94       Вызывает ValueProperty->NotifyPreChange()
95       Записывает в bNotifiedPreChange значение true
98     Объявляет — T* Value = reinterpret_cast<T*>(Data);
99     Записывает в *Value значение NewValue
103 Если (bNotifiedPreChange)
105   Вызывает ValueProperty->NotifyPostChange(EPropertyChangeType::ValueSet)
106   Если (bTransactable && GEditor)
108     Вызывает GEditor->EndTransaction()
112 Вызывает ValueProperty->NotifyFinishedChangingProperties()
```

<a id="sym-664738"></a>

## FMassMovementStyleRefDetails::MakeInstance

Plugins/Runtime/MassGameplay/Source/MassMovementEditor/Public/MassMovementStyleRefDetails.h, строка 21 · prototype

```
TSharedRef<IPropertyTypeCustomization> FMassMovementStyleRefDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0665.md#sym-664728)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-664739"></a>

## FMassMovementStyleRefDetails::CustomizeHeader

Plugins/Runtime/MassGameplay/Source/MassMovementEditor/Public/MassMovementStyleRefDetails.h, строка 24 · prototype

```
void FMassMovementStyleRefDetails::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0665.md#sym-664729)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-664740"></a>

## FMassMovementStyleRefDetails::CustomizeChildren

Plugins/Runtime/MassGameplay/Source/MassMovementEditor/Public/MassMovementStyleRefDetails.h, строка 25 · prototype

```
void FMassMovementStyleRefDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0665.md#sym-664730)

<a id="sym-664741"></a>

## FMassMovementStyleRefDetails::OnProfileComboChange

Plugins/Runtime/MassGameplay/Source/MassMovementEditor/Public/MassMovementStyleRefDetails.h, строка 29 · prototype

```
void FMassMovementStyleRefDetails::OnProfileComboChange(int32 Idx)
```

[Разбор связанной реализации](symbols-0665.md#sym-664731)

<a id="sym-664742"></a>

## FMassMovementStyleRefDetails::OnGetProfileContent

Plugins/Runtime/MassGameplay/Source/MassMovementEditor/Public/MassMovementStyleRefDetails.h, строка 30 · prototype

```
TSharedRef<SWidget> FMassMovementStyleRefDetails::OnGetProfileContent() const
```

[Разбор связанной реализации](symbols-0665.md#sym-664732)

<a id="sym-664743"></a>

## FMassMovementStyleRefDetails::GetCurrentProfileDesc

Plugins/Runtime/MassGameplay/Source/MassMovementEditor/Public/MassMovementStyleRefDetails.h, строка 31 · prototype

```
FText FMassMovementStyleRefDetails::GetCurrentProfileDesc() const
```

[Разбор связанной реализации](symbols-0665.md#sym-664733)

<a id="sym-664744"></a>

## AMassClientBubbleInfoBase::AMassClientBubbleInfoBase

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassClientBubbleInfoBase.cpp, строка 9 · function

```
AMassClientBubbleInfoBase::AMassClientBubbleInfoBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–19

```
10 Инициализирует — : Super(ObjectInitializer)
12 Записывает в bReplicates значение true
13 Записывает в bOnlyRelevantToOwner значение true
14 Записывает в bNetUseOwnerRelevancy значение true
16 Записывает в PrimaryActorTick.bCanEverTick значение true
17 Записывает в PrimaryActorTick.TickGroup значение TG_LastDemotable
18 Записывает в PrimaryActorTick.bStartWithTickEnabled значение false
```

<a id="sym-664745"></a>

## AMassClientBubbleInfoBase::SetClientHandle

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassClientBubbleInfoBase.cpp, строка 21 · function

```
void AMassClientBubbleInfoBase::SetClientHandle(FMassClientHandle InClientHandle)
```

AST · строки 21–29

```
23 Перебор — for (const FMassClientBubbleSerializerBase* Serializer : Serializers)
25   Вызывает check(Serializer->GetClientHandler())
27   Вызывает Serializer->GetClientHandler()->SetClientHandle(InClientHandle)
```

<a id="sym-664746"></a>

## AMassClientBubbleInfoBase::PostInitProperties

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassClientBubbleInfoBase.cpp, строка 31 · function

```
void AMassClientBubbleInfoBase::PostInitProperties()
```

AST · строки 31–49

```
33 Вызывает Super::PostInitProperties()
35 Если (HasAnyFlags(RF_ClassDefaultObject) == false)
37   Объявляет — UWorld* World = GetWorld();
40   Если (World != nullptr && World->bIsWorldInitialized)
42     Вызывает InitializeForWorld(*World)
44   Иначе
46     Записывает в OnPostWorldInitDelegateHandle значение FWorldDelegates::OnPostWorldInitialization.AddUObject(this, &AMassClientBubbleInfoBase::OnPostWorldInit)
```

<a id="sym-664747"></a>

## AMassClientBubbleInfoBase::OnPostWorldInit

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassClientBubbleInfoBase.cpp, строка 51 · function

```
void AMassClientBubbleInfoBase::OnPostWorldInit(UWorld * World,const UWorld::InitializationValues)
```

AST · строки 51–58

```
53 Если (World == GetWorld())
55   Вызывает FWorldDelegates::OnPostWorldInitialization.Remove(OnPostWorldInitDelegateHandle)
56   Вызывает InitializeForWorld(*World)
```

<a id="sym-664748"></a>

## AMassClientBubbleInfoBase::InitializeForWorld

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassClientBubbleInfoBase.cpp, строка 60 · function

```
void AMassClientBubbleInfoBase::InitializeForWorld(UWorld & World)
```

AST · строки 60–69

```
62 Перебор — for (const FMassClientBubbleSerializerBase* Serializer : Serializers)
64   Объявляет — IClientBubbleHandlerInterface* Handler = Serializer->GetClientHandler();
66   Вызывает checkf(Handler, TEXT("Handler not set up. Call TClientBubbleHandlerBase::Initialize() before InitializeForWorld gets called"))
67   Вызывает Handler->InitializeForWorld(World)
```

<a id="sym-664749"></a>

## AMassClientBubbleInfoBase::BeginPlay

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassClientBubbleInfoBase.cpp, строка 71 · function

```
void AMassClientBubbleInfoBase::BeginPlay()
```

AST · строки 71–87

```
73 Вызывает Super::BeginPlay()
75 Объявляет — UWorld* World = GetWorld();
76 Вызывает check(World)
79 Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
80   Вызывает PrimaryActorTick.SetTickFunctionEnable(true)
81   Ветка препроцессора — #else
82     Если (World && World->GetNetMode() == NM_Client)
84       Вызывает PrimaryActorTick.SetTickFunctionEnable(true)
```

<a id="sym-664750"></a>

## AMassClientBubbleInfoBase::EndPlay

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassClientBubbleInfoBase.cpp, строка 89 · function

```
void AMassClientBubbleInfoBase::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 89–103

```
91 Перебор — for (FMassClientBubbleSerializerBase* Serializer : Serializers)
93   Если (ensure(Serializer))
95     Вызывает Serializer->ShutDown()
97     Вызывает check(Serializer->GetClientHandler())
98     Вызывает Serializer->GetClientHandler()->Reset()
102 Вызывает Super::EndPlay(EndPlayReason)
```

<a id="sym-664751"></a>

## AMassClientBubbleInfoBase::Tick

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassClientBubbleInfoBase.cpp, строка 105 · function

```
void AMassClientBubbleInfoBase::Tick(float DeltaTime)
```

AST · строки 105–115

```
107 Вызывает Super::Tick(DeltaTime)
109 Перебор — for (const FMassClientBubbleSerializerBase* Serializer : Serializers)
111   Вызывает check(Serializer->GetClientHandler())
113   Вызывает Serializer->GetClientHandler()->Tick(DeltaTime)
```

<a id="sym-664752"></a>

## FMassClientBubbleSerializerBase::ShutDown

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassClientBubbleSerializerBase.cpp, строка 10 · function

```
void FMassClientBubbleSerializerBase::ShutDown()
```

AST · строки 10–16

```
12 Записывает в EntityManager значение nullptr
13 Записывает в World значение nullptr
14 Записывает в SpawnerSubsystem значение nullptr
15 Записывает в ReplicationSubsystem значение nullptr
```

<a id="sym-664753"></a>

## FMassClientBubbleSerializerBase::InitializeForWorld

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassClientBubbleSerializerBase.cpp, строка 18 · function

```
void FMassClientBubbleSerializerBase::InitializeForWorld(UWorld & InWorld)
```

AST · строки 18–30

```
20 Записывает в World значение &InWorld
22 Записывает в SpawnerSubsystem значение InWorld.GetSubsystem<UMassSpawnerSubsystem>()
23 Вызывает check(SpawnerSubsystem)
25 Записывает в ReplicationSubsystem значение InWorld.GetSubsystem<UMassReplicationSubsystem>()
27 Записывает в EntityManager значение UE::Mass::Utils::GetEntityManagerChecked(InWorld).AsShared()
29 Вызывает checkf(ClientHandler, TEXT("ClientHandler must be setup! See SetClientHandler()"))
```

<a id="sym-664754"></a>

## FMassClientBubbleSerializerBase::PreReplicatedRemove

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassClientBubbleSerializerBase.cpp, строка 33 · function

```
void FMassClientBubbleSerializerBase::PreReplicatedRemove(const TArrayView<int32> RemovedIndices,int32 FinalSize) const
```

AST · строки 33–38

```
35 Вызывает check(ClientHandler)
37 Вызывает ClientHandler->PreReplicatedRemove(RemovedIndices, FinalSize)
```

<a id="sym-664755"></a>

## FMassClientBubbleSerializerBase::PostReplicatedAdd

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassClientBubbleSerializerBase.cpp, строка 40 · function

```
void FMassClientBubbleSerializerBase::PostReplicatedAdd(const TArrayView<int32> AddedIndices,int32 FinalSize) const
```

AST · строки 40–45

```
42 Вызывает check(ClientHandler)
44 Вызывает ClientHandler->PostReplicatedAdd(AddedIndices, FinalSize)
```

<a id="sym-664756"></a>

## FMassClientBubbleSerializerBase::PostReplicatedChange

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassClientBubbleSerializerBase.cpp, строка 47 · function

```
void FMassClientBubbleSerializerBase::PostReplicatedChange(const TArrayView<int32> ChangedIndices,int32 FinalSize) const
```

AST · строки 47–52

```
49 Вызывает check(ClientHandler)
51 Вызывает ClientHandler->PostReplicatedChange(ChangedIndices, FinalSize)
```

<a id="sym-664757"></a>

## UMassNetworkIDFragmentInitializer::UMassNetworkIDFragmentInitializer

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationFragments.cpp, строка 15 · function

```
UMassNetworkIDFragmentInitializer::UMassNetworkIDFragmentInitializer()
```

AST · строки 15–21

```
16 Инициализирует — : EntityQuery(*this)
18 Записывает в ExecutionFlags значение (int32)(EProcessorExecutionFlags::Standalone | EProcessorExecutionFlags::Server)
19 Вызывает ObservedTypes.Add(FMassNetworkIDFragment::StaticStruct())
20 Записывает в ObservedOperations значение EMassObservedOperationFlags::Add
```

<a id="sym-664758"></a>

## UMassNetworkIDFragmentInitializer::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationFragments.cpp, строка 23 · function

```
void UMassNetworkIDFragmentInitializer::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 23–27

```
25 Вызывает EntityQuery.AddRequirement<FMassNetworkIDFragment>(EMassFragmentAccess::ReadWrite)
26 Вызывает EntityQuery.AddSubsystemRequirement<UMassReplicationSubsystem>(EMassFragmentAccess::ReadWrite)
```

<a id="sym-664759"></a>

## UMassNetworkIDFragmentInitializer::Execute

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationFragments.cpp, строка 29 · function

```
void UMassNetworkIDFragmentInitializer::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 29–51

```
31 Вызывает QUICK_SCOPE_CYCLE_COUNTER(MassProcessor_InitNetworkID_Run)
33 Объявляет — const UWorld* World = EntityManager.GetWorld();
34 Объявляет — const ENetMode NetMode = World->GetNetMode();
36 Если (NetMode != NM_Client)
38   Ветка препроцессора — #if UE_REPLICATION_COMPILE_SERVER_CODE
39     Вызывает EntityQuery.ForEachEntityChunk(Context, [](FMassExecutionContext& Context) { UMassReplicationSubsystem& ReplicationSubsystem = Context.GetMutableSubsystemChecked<UMassReplicationSubsystem>(); const TArrayView<FMassNetworkIDFragment> NetworkIDList = Context.GetMutableFragmentView<FMassNetworkIDFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { NetworkIDList[EntityIt].NetID = ReplicationSubsystem.GetNextAvailableMassNetID(); } })
```

<a id="sym-664760"></a>

## UMassNetworkIDFragmentInitializer::Execute::__anon9fd1b4290102

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationFragments.cpp, строка 40 · function

```
UMassNetworkIDFragmentInitializer::Execute::__anon9fd1b4290102(FMassExecutionContext& Context)
```

Лямбда AST · строки 40–48

```
39 Захват лямбды — []
41 Объявляет — UMassReplicationSubsystem& ReplicationSubsystem = Context.GetMutableSubsystemChecked<UMassReplicationSubsystem>();
43 Объявляет — const TArrayView<FMassNetworkIDFragment> NetworkIDList = Context.GetMutableFragmentView<FMassNetworkIDFragment>();
44 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
46   Записывает в NetworkIDList[EntityIt].NetID значение ReplicationSubsystem.GetNextAvailableMassNetID()
```

<a id="sym-664761"></a>

## FMassReplicationParameters::FMassReplicationParameters

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationFragments.cpp, строка 57 · function

```
FMassReplicationParameters::FMassReplicationParameters()
```

AST · строки 57–78

```
59 Записывает в LODDistance[EMassLOD::High] значение 0.f
60 Записывает в LODDistance[EMassLOD::Medium] значение 1000.f
61 Записывает в LODDistance[EMassLOD::Low] значение 2500.f
62 Записывает в LODDistance[EMassLOD::Off] значение 5000.f
64 Записывает в LODMaxCount[EMassLOD::High] значение 1600
65 Записывает в LODMaxCount[EMassLOD::Medium] значение 3200
66 Записывает в LODMaxCount[EMassLOD::Low] значение 48000
67 Записывает в LODMaxCount[EMassLOD::Off] значение 0
69 Записывает в LODMaxCountPerViewer[EMassLOD::High] значение 100
70 Записывает в LODMaxCountPerViewer[EMassLOD::Medium] значение 200
71 Записывает в LODMaxCountPerViewer[EMassLOD::Low] значение 300
72 Записывает в LODMaxCountPerViewer[EMassLOD::Off] значение 0
74 Записывает в UpdateInterval[EMassLOD::High] значение 0.1f
75 Записывает в UpdateInterval[EMassLOD::Medium] значение 0.2f
76 Записывает в UpdateInterval[EMassLOD::Low] значение 0.3f
77 Записывает в UpdateInterval[EMassLOD::Off] значение 0.5f
```

<a id="sym-664762"></a>

## FMassReplicationSharedFragment::FMassReplicationSharedFragment

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationFragments.cpp, строка 83 · function

```
FMassReplicationSharedFragment::FMassReplicationSharedFragment(UMassReplicationSubsystem & ReplicationSubsystem,const FMassReplicationParameters & Params)
```

AST с фрагментами · строки 83–92

```
86 Вызывает LODCalculator.Initialize(Params.LODDistance, Params.BufferHysteresisOnDistancePercentage / 100.0f, Params.LODMaxCountPerViewer)
87 Записывает в BubbleInfoClassHandle значение ReplicationSubsystem.GetBubbleInfoClassHandle(Params.BubbleInfoClass)
88 Вызывает checkf(BubbleInfoClassHandle.IsValid(), TEXT("%s has not been registered as a bubble info class (yet)"), *GetNameSafe(Params.BubbleInfoClass.Get()))
90 Записывает в CachedReplicator значение Params.ReplicatorClass.GetDefaultObject()
91 Вызывает checkf(CachedReplicator, TEXT("Expecting a valid replicator class"))
```

<a id="sym-664763"></a>

## UMassReplicationGridProcessor::UMassReplicationGridProcessor

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationGridProcessor.cpp, строка 16 · function

```
UMassReplicationGridProcessor::UMassReplicationGridProcessor()
```

AST · строки 16–28

```
17 Инициализирует — : AddToGridEntityQuery(*this) , UpdateGridEntityQuery(*this) , RemoveFromGridEntityQuery(*this)
21 Ветка препроцессора — #if !UE_ALLOW_DEBUG_REPLICATION_BUBBLES_STANDALONE
22   Записывает в ExecutionFlags значение int32(EProcessorExecutionFlags::Server)
23   Ветка препроцессора — #else
24     Записывает в ExecutionFlags значение int32(EProcessorExecutionFlags::AllNetModes)
27 Записывает в ProcessingPhase значение EMassProcessingPhase::PostPhysics
```

<a id="sym-664764"></a>

## UMassReplicationGridProcessor::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationGridProcessor.cpp, строка 30 · function

```
void UMassReplicationGridProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 30–54

```
32 Вызывает AddToGridEntityQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadOnly)
33 Вызывает AddToGridEntityQuery.AddRequirement<FMassReplicationGridCellLocationFragment>(EMassFragmentAccess::ReadWrite)
34 Вызывает AddToGridEntityQuery.AddSubsystemRequirement<UMassReplicationSubsystem>(EMassFragmentAccess::ReadWrite)
38 Записывает в RemoveFromGridEntityQuery значение AddToGridEntityQuery
41 Вызывает AddToGridEntityQuery.AddRequirement<FAgentRadiusFragment>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::Optional)
43 Вызывает AddToGridEntityQuery.AddTagRequirement<FMassOffLODTag>(EMassFragmentPresence::None)
46 Записывает в UpdateGridEntityQuery значение AddToGridEntityQuery
48 Вызывает AddToGridEntityQuery.AddTagRequirement<FMassInReplicationGridTag>(EMassFragmentPresence::None)
50 Вызывает UpdateGridEntityQuery.AddTagRequirement<FMassInReplicationGridTag>(EMassFragmentPresence::All)
52 Вызывает RemoveFromGridEntityQuery.AddTagRequirement<FMassOffLODTag>(EMassFragmentPresence::All)
53 Вызывает RemoveFromGridEntityQuery.AddTagRequirement<FMassInReplicationGridTag>(EMassFragmentPresence::All)
```

<a id="sym-664765"></a>

## UMassReplicationGridProcessor::Execute

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationGridProcessor.cpp, строка 56 · function

```
void UMassReplicationGridProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 56–127

```
58 Вызывает AddToGridEntityQuery.ForEachEntityChunk(Context, [](FMassExecutionContext& Context) { UMassReplicationSubsystem& ReplicationSubsystem = Context.GetMutableSubsystemChecked<UMassReplicationSubsystem>(); FReplicationHashGrid2D& ReplicationGrid = ReplicationSubsystem.GetGridMutable(); TConstArrayView<FTransformFragment> LocationList = Context.GetFragmentView<FTransformFragment>(); TConstArrayView<FAgentRadiusFragment> RadiusList = Context.GetFragmentView<FAgentRadiusFragment>(); TArrayView<FMassReplicationGridCellLocationFragment> ReplicationCellLocationList = Context.GetMutableFragmentView<FMassReplicationGridCellLocationFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { // Add to the grid const FVector NewPos = LocationList[EntityIt].GetTransform().GetLocation(); // note that 0-radius is fine, the underlying THierarchicalHashGrid2D supports that just fine const float Radius = RadiusList.IsEmpty() ? 0.f : RadiusList[EntityIt].Radius; const FMassEntityHandle EntityHandle = Context.GetEntity(EntityIt); const FBox NewBounds(NewPos - FVector(Radius, Radius, 0.f), NewPos + FVector(Radius, Radius, 0.f)); ReplicationCellLocationList[EntityIt].CellLoc = ReplicationGrid.Add(EntityHandle, NewBounds); Context.Defer().AddTag<FMassInReplicationGridTag>(EntityHandle); } })
82 Вызывает UpdateGridEntityQuery.ForEachEntityChunk(Context, [](FMassExecutionContext& Context) { UMassReplicationSubsystem& ReplicationSubsystem = Context.GetMutableSubsystemChecked<UMassReplicationSubsystem>(); FReplicationHashGrid2D& ReplicationGrid = ReplicationSubsystem.GetGridMutable(); TConstArrayView<FTransformFragment> LocationList = Context.GetFragmentView<FTransformFragment>(); TConstArrayView<FAgentRadiusFragment> RadiusList = Context.GetFragmentView<FAgentRadiusFragment>(); TArrayView<FMassReplicationGridCellLocationFragment> ReplicationCellLocationList = Context.GetMutableFragmentView<FMassReplicationGridCellLocationFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { // Update position in grid const FVector NewPos = LocationList[EntityIt].GetTransform().GetLocation(); // note that 0-radius is fine, the underlying THierarchicalHashGrid2D supports that just fine const float Radius = RadiusList.IsEmpty() ? 0.f : RadiusList[EntityIt].Radius; const FMassEntityHandle EntityHandle = Context.GetEntity(EntityIt); const FBox NewBounds(NewPos - FVector(Radius, Radius, 0.f), NewPos + FVector(Radius, Radius, 0.f)); ReplicationCellLocationList[EntityIt].CellLoc = ReplicationGrid.Move(EntityHandle, ReplicationCellLocationList[EntityIt].CellLoc, NewBounds); #if WITH_MASSGAMEPLAY_DEBUG && 0 const FDebugContext BaseDebugContext(this, LogMassReplication, nullptr, EntityHandle); if (DebugIsSelected(EntityHandle)) { FBox Box = ReplicationGrid.CalcCellBounds(ReplicationCellLocationList[EntityIt].CellLoc); Box.Max.Z += 200.f; DebugDrawBox(BaseDebugContext, Box, FColor::Yellow); } #endif // WITH_MASSGAMEPLAY_DEBUG } })
112 Вызывает RemoveFromGridEntityQuery.ForEachEntityChunk(Context, [](FMassExecutionContext& Context) { UMassReplicationSubsystem& ReplicationSubsystem = Context.GetMutableSubsystemChecked<UMassReplicationSubsystem>(); FReplicationHashGrid2D& ReplicationGrid = ReplicationSubsystem.GetGridMutable(); TArrayView<FMassReplicationGridCellLocationFragment> ReplicationCellLocationList = Context.GetMutableFragmentView<FMassReplicationGridCellLocationFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { const FMassEntityHandle EntityHandle = Context.GetEntity(EntityIt); ReplicationGrid.Remove(EntityHandle, ReplicationCellLocationList[EntityIt].CellLoc); ReplicationCellLocationList[EntityIt].CellLoc = FReplicationHashGrid2D::FCellLocation(); Context.Defer().RemoveTag<FMassInReplicationGridTag>(EntityHandle); } })
```

<a id="sym-664766"></a>

## UMassReplicationGridProcessor::Execute::__anonb384f4a80102

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationGridProcessor.cpp, строка 59 · function

```
UMassReplicationGridProcessor::Execute::__anonb384f4a80102(FMassExecutionContext& Context)
```

Лямбда AST · строки 59–80

```
58 Захват лямбды — []
60 Объявляет — UMassReplicationSubsystem& ReplicationSubsystem = Context.GetMutableSubsystemChecked<UMassReplicationSubsystem>();
61 Объявляет — FReplicationHashGrid2D& ReplicationGrid = ReplicationSubsystem.GetGridMutable();
63 Объявляет — TConstArrayView<FTransformFragment> LocationList = Context.GetFragmentView<FTransformFragment>();
64 Объявляет — TConstArrayView<FAgentRadiusFragment> RadiusList = Context.GetFragmentView<FAgentRadiusFragment>();
65 Объявляет — TArrayView<FMassReplicationGridCellLocationFragment> ReplicationCellLocationList = Context.GetMutableFragmentView<FMassReplicationGridCellLocationFragment>();
67 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
70   Объявляет — const FVector NewPos = LocationList[EntityIt].GetTransform().GetLocation();
72   Объявляет — const float Radius = RadiusList.IsEmpty() ? 0.f : RadiusList[EntityIt].Radius;
74   Объявляет — const FMassEntityHandle EntityHandle = Context.GetEntity(EntityIt);
75   Объявляет — const FBox NewBounds(NewPos - FVector(Radius, Radius, 0.f), NewPos + FVector(Radius, Radius, 0.f));
76   Записывает в ReplicationCellLocationList[EntityIt].CellLoc значение ReplicationGrid.Add(EntityHandle, NewBounds)
78   Вызывает Context.Defer().AddTag<FMassInReplicationGridTag>(EntityHandle)
```

<a id="sym-664767"></a>

## UMassReplicationGridProcessor::Execute::__anonb384f4a80202

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationGridProcessor.cpp, строка 83 · function

```
UMassReplicationGridProcessor::Execute::__anonb384f4a80202(FMassExecutionContext& Context)
```

Лямбда AST · строки 83–110

```
82 Захват лямбды — []
84 Объявляет — UMassReplicationSubsystem& ReplicationSubsystem = Context.GetMutableSubsystemChecked<UMassReplicationSubsystem>();
85 Объявляет — FReplicationHashGrid2D& ReplicationGrid = ReplicationSubsystem.GetGridMutable();
86 Объявляет — TConstArrayView<FTransformFragment> LocationList = Context.GetFragmentView<FTransformFragment>();
87 Объявляет — TConstArrayView<FAgentRadiusFragment> RadiusList = Context.GetFragmentView<FAgentRadiusFragment>();
88 Объявляет — TArrayView<FMassReplicationGridCellLocationFragment> ReplicationCellLocationList = Context.GetMutableFragmentView<FMassReplicationGridCellLocationFragment>();
90 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
93   Объявляет — const FVector NewPos = LocationList[EntityIt].GetTransform().GetLocation();
95   Объявляет — const float Radius = RadiusList.IsEmpty() ? 0.f : RadiusList[EntityIt].Radius;
96   Объявляет — const FMassEntityHandle EntityHandle = Context.GetEntity(EntityIt);
97   Объявляет — const FBox NewBounds(NewPos - FVector(Radius, Radius, 0.f), NewPos + FVector(Radius, Radius, 0.f));
98   Записывает в ReplicationCellLocationList[EntityIt].CellLoc значение ReplicationGrid.Move(EntityHandle, ReplicationCellLocationList[EntityIt].CellLoc, NewBounds)
100   Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG && 0
101     Объявляет — const FDebugContext BaseDebugContext(this, LogMassReplication, nullptr, EntityHandle);
102     Если (DebugIsSelected(EntityHandle))
104       Объявляет — FBox Box = ReplicationGrid.CalcCellBounds(ReplicationCellLocationList[EntityIt].CellLoc);
105       Обновляет Box.Max.Z операцией += с 200.f
106       Вызывает DebugDrawBox(BaseDebugContext, Box, FColor::Yellow)
```

<a id="sym-664768"></a>

## UMassReplicationGridProcessor::Execute::__anonb384f4a80302

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationGridProcessor.cpp, строка 113 · function

```
UMassReplicationGridProcessor::Execute::__anonb384f4a80302(FMassExecutionContext& Context)
```

Лямбда AST · строки 113–126

```
112 Захват лямбды — []
114 Объявляет — UMassReplicationSubsystem& ReplicationSubsystem = Context.GetMutableSubsystemChecked<UMassReplicationSubsystem>();
115 Объявляет — FReplicationHashGrid2D& ReplicationGrid = ReplicationSubsystem.GetGridMutable();
117 Объявляет — TArrayView<FMassReplicationGridCellLocationFragment> ReplicationCellLocationList = Context.GetMutableFragmentView<FMassReplicationGridCellLocationFragment>();
118 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
120   Объявляет — const FMassEntityHandle EntityHandle = Context.GetEntity(EntityIt);
121   Вызывает ReplicationGrid.Remove(EntityHandle, ReplicationCellLocationList[EntityIt].CellLoc)
122   Записывает в ReplicationCellLocationList[EntityIt].CellLoc значение FReplicationHashGrid2D::FCellLocation()
124   Вызывает Context.Defer().RemoveTag<FMassInReplicationGridTag>(EntityHandle)
```

<a id="sym-664769"></a>

## UMassReplicationGridRemoverProcessor::UMassReplicationGridRemoverProcessor

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationGridProcessor.cpp, строка 132 · function

```
UMassReplicationGridRemoverProcessor::UMassReplicationGridRemoverProcessor()
```

AST · строки 132–138

```
133 Инициализирует — : EntityQuery(*this)
135 Вызывает ObservedTypes.Add(FMassReplicationGridCellLocationFragment::StaticStruct())
136 Записывает в ObservedOperations значение EMassObservedOperationFlags::Remove
137 Записывает в ExecutionFlags значение (int32)EProcessorExecutionFlags::AllNetModes
```

<a id="sym-664770"></a>

## UMassReplicationGridRemoverProcessor::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationGridProcessor.cpp, строка 140 · function

```
void UMassReplicationGridRemoverProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 140–144

```
142 Вызывает EntityQuery.AddRequirement<FMassReplicationGridCellLocationFragment>(EMassFragmentAccess::ReadWrite)
143 Вызывает EntityQuery.AddSubsystemRequirement<UMassReplicationSubsystem>(EMassFragmentAccess::ReadWrite)
```

<a id="sym-664771"></a>

## UMassReplicationGridRemoverProcessor::Execute

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationGridProcessor.cpp, строка 146 · function

```
void UMassReplicationGridRemoverProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 146–161

```
148 Вызывает EntityQuery.ForEachEntityChunk(Context, [](FMassExecutionContext& Context) { UMassReplicationSubsystem& ReplicationSubsystem = Context.GetMutableSubsystemChecked<UMassReplicationSubsystem>(); FReplicationHashGrid2D& ReplicationGrid = ReplicationSubsystem.GetGridMutable(); const TArrayView<FMassReplicationGridCellLocationFragment> ReplicationCellLocationList = Context.GetMutableFragmentView<FMassReplicationGridCellLocationFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { const FMassEntityHandle EntityHandle = Context.GetEntity(EntityIt); ReplicationGrid.Remove(EntityHandle, ReplicationCellLocationList[EntityIt].CellLoc); ReplicationCellLocationList[EntityIt].CellLoc = FReplicationHashGrid2D::FCellLocation(); } })
```

<a id="sym-664772"></a>

## UMassReplicationGridRemoverProcessor::Execute::__anonb384f4a80402

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationGridProcessor.cpp, строка 149 · function

```
UMassReplicationGridRemoverProcessor::Execute::__anonb384f4a80402(FMassExecutionContext& Context)
```

Лямбда AST · строки 149–160

```
148 Захват лямбды — []
150 Объявляет — UMassReplicationSubsystem& ReplicationSubsystem = Context.GetMutableSubsystemChecked<UMassReplicationSubsystem>();
151 Объявляет — FReplicationHashGrid2D& ReplicationGrid = ReplicationSubsystem.GetGridMutable();
152 Объявляет — const TArrayView<FMassReplicationGridCellLocationFragment> ReplicationCellLocationList = Context.GetMutableFragmentView<FMassReplicationGridCellLocationFragment>();
154 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
156   Объявляет — const FMassEntityHandle EntityHandle = Context.GetEntity(EntityIt);
157   Вызывает ReplicationGrid.Remove(EntityHandle, ReplicationCellLocationList[EntityIt].CellLoc)
158   Записывает в ReplicationCellLocationList[EntityIt].CellLoc значение FReplicationHashGrid2D::FCellLocation()
```

<a id="sym-664773"></a>

## FMassReplicationModule::StartupModule

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationModule.cpp, строка 10 · prototype

```
void FMassReplicationModule::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-664774"></a>

## FMassReplicationModule::ShutdownModule

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationModule.cpp, строка 11 · prototype

```
void FMassReplicationModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0665.md#sym-664776)

<a id="sym-664775"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationModule.cpp, строка 14 · function

```
IMPLEMENT_MODULE(FMassReplicationModule,MassReplication)
```

Границы Ctags · строки 14–21

```
19 Пустое тело функции.
```

<a id="sym-664776"></a>

## FMassReplicationModule::ShutdownModule

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationModule.cpp, строка 24 · function

```
void FMassReplicationModule::ShutdownModule()
```

AST · строки 24–28

```
25 Пустое тело функции.
```

<a id="sym-664777"></a>

## UMassReplicationProcessor::UMassReplicationProcessor

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationProcessor.cpp, строка 20 · function

```
UMassReplicationProcessor::UMassReplicationProcessor()
```

AST · строки 20–38

```
21 Инициализирует — : SyncClientData(*this) , CollectViewerInfoQuery(*this) , CalculateLODQuery(*this) , AdjustLODDistancesQuery(*this) , EntityQuery(*this)
27 Ветка препроцессора — #if !UE_ALLOW_DEBUG_REPLICATION_BUBBLES_STANDALONE
28   Записывает в ExecutionFlags значение int32(EProcessorExecutionFlags::Server)
29   Ветка препроцессора — #else
30     Записывает в ExecutionFlags значение int32(EProcessorExecutionFlags::AllNetModes)
33 Записывает в ProcessingPhase значение EMassProcessingPhase::PostPhysics
37 Записывает в bRequiresGameThreadExecution значение true
```

<a id="sym-664778"></a>

## UMassReplicationProcessor::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationProcessor.cpp, строка 40 · function

```
void UMassReplicationProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 40–72

```
42 Вызывает SyncClientData.AddRequirement<FMassReplicationLODFragment>(EMassFragmentAccess::ReadWrite)
43 Вызывает SyncClientData.AddRequirement<FMassReplicatedAgentFragment>(EMassFragmentAccess::ReadWrite)
45 Вызывает CollectViewerInfoQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadOnly)
46 Вызывает CollectViewerInfoQuery.AddRequirement<FMassReplicationViewerInfoFragment>(EMassFragmentAccess::ReadWrite)
47 Вызывает CollectViewerInfoQuery.AddSharedRequirement<FMassReplicationSharedFragment>(EMassFragmentAccess::ReadWrite)
49 Вызывает CalculateLODQuery.AddRequirement<FMassReplicationViewerInfoFragment>(EMassFragmentAccess::ReadOnly)
50 Вызывает CalculateLODQuery.AddRequirement<FMassReplicationLODFragment>(EMassFragmentAccess::ReadWrite)
51 Вызывает CalculateLODQuery.AddConstSharedRequirement<FMassReplicationParameters>()
52 Вызывает CalculateLODQuery.AddSharedRequirement<FMassReplicationSharedFragment>(EMassFragmentAccess::ReadWrite)
54 Вызывает AdjustLODDistancesQuery.AddRequirement<FMassReplicationViewerInfoFragment>(EMassFragmentAccess::ReadOnly)
55 Вызывает AdjustLODDistancesQuery.AddRequirement<FMassReplicationLODFragment>(EMassFragmentAccess::ReadWrite)
56 Вызывает AdjustLODDistancesQuery.AddSharedRequirement<FMassReplicationSharedFragment>(EMassFragmentAccess::ReadWrite)
57 Вызывает AdjustLODDistancesQuery.SetChunkFilter([](const FMassExecutionContext& Context) { const FMassReplicationSharedFragment& LODSharedFragment = Context.GetSharedFragment<FMassReplicationSharedFragment>(); return LODSharedFragment.bHasAdjustedDistancesFromCount; })
63 Вызывает EntityQuery.AddRequirement<FMassNetworkIDFragment>(EMassFragmentAccess::ReadOnly)
64 Вызывает EntityQuery.AddRequirement<FReplicationTemplateIDFragment>(EMassFragmentAccess::ReadOnly)
65 Вызывает EntityQuery.AddRequirement<FMassReplicationLODFragment>(EMassFragmentAccess::ReadWrite)
66 Вызывает EntityQuery.AddRequirement<FMassReplicatedAgentFragment>(EMassFragmentAccess::ReadWrite)
67 Вызывает EntityQuery.AddConstSharedRequirement<FMassReplicationParameters>()
68 Вызывает EntityQuery.AddSharedRequirement<FMassReplicationSharedFragment>(EMassFragmentAccess::ReadWrite)
70 Вызывает ProcessorRequirements.AddSubsystemRequirement<UMassLODSubsystem>(EMassFragmentAccess::ReadOnly)
71 Вызывает ProcessorRequirements.AddSubsystemRequirement<UMassReplicationSubsystem>(EMassFragmentAccess::ReadWrite)
```

<a id="sym-664779"></a>

## UMassReplicationProcessor::ConfigureQueries::__anonb14d20a20102

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationProcessor.cpp, строка 58 · function

```
UMassReplicationProcessor::ConfigureQueries::__anonb14d20a20102(const FMassExecutionContext& Context)
```

Лямбда AST · строки 58–61

```
57 Захват лямбды — []
59 Объявляет — const FMassReplicationSharedFragment& LODSharedFragment = Context.GetSharedFragment<FMassReplicationSharedFragment>();
60 Возвращает LODSharedFragment.bHasAdjustedDistancesFromCount
```

<a id="sym-664780"></a>

## UMassReplicationProcessor::InitializeInternal

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationProcessor.cpp, строка 74 · function

```
void UMassReplicationProcessor::InitializeInternal(UObject & Owner,const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 74–84

```
76 Вызывает Super::InitializeInternal(Owner, EntityManager)
78 Ветка препроцессора — #if UE_REPLICATION_COMPILE_SERVER_CODE
79   Объявляет — UWorld* World = Owner.GetWorld();
80   Записывает в ReplicationSubsystem значение UWorld::GetSubsystem<UMassReplicationSubsystem>(World)
82   Вызывает check(ReplicationSubsystem)
```

<a id="sym-664781"></a>

## UMassReplicationProcessor::PrepareExecution

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationProcessor.cpp, строка 86 · function

```
void UMassReplicationProcessor::PrepareExecution(FMassEntityManager & EntityManager)
```

AST · строки 86–167

```
88 Ветка препроцессора — #if UE_REPLICATION_COMPILE_SERVER_CODE
90   Вызывает check(ReplicationSubsystem)
93   Вызывает ReplicationSubsystem->SynchronizeClientsAndViewers()
95   Вызывает EntityManager.ForEachSharedFragment<FMassReplicationSharedFragment>([this](FMassReplicationSharedFragment& RepSharedFragment) { if (!ensureMsgf(RepSharedFragment.BubbleInfoClassHandle.IsValid() , TEXT("BubbleInfoClassHandle is not valid which means no class has been indicated or the class used has not been registered pre creation of the handle."))) { return; } if (!RepSharedFragment.bEntityQueryInitialized) { RepSharedFragment.EntityQuery = EntityQuery; RepSharedFragment.EntityQuery.SetChunkFilter([&RepSharedFragment](const FMassExecutionContext& Context) { const FMassReplicationSharedFragment& CurRepSharedFragment = Context.GetSharedFragment<FMassReplicationSharedFragment>(); return &CurRepSharedFragment == &RepSharedFragment; }); RepSharedFragment.CachedReplicator->AddRequirements(RepSharedFragment.EntityQuery); RepSharedFragment.bEntityQueryInitialized = true; } const TArray<FMassClientHandle>& CurrentClientHandles = ReplicationSubsystem->GetClientReplicationHandles(); const int32 MinNumHandles = FMath::Min(RepSharedFragment.CachedClientHandles.Num(), CurrentClientHandles.Num()); // Why is this the min not the max? //check to see if we don't have enough cached client handles if (RepSharedFragment.CachedClientHandles.Num() < CurrentClientHandles.Num()) { RepSharedFragment.CachedClientHandles.Reserve(CurrentClientHandles.Num()); RepSharedFragment.BubbleInfos.Reserve(CurrentClientHandles.Num()); for (int32 Idx = RepSharedFragment.CachedClientHandles.Num(); Idx < CurrentClientHandles.Num(); ++Idx) { const FMassClientHandle& CurrentClientHandle = CurrentClientHandles[Idx]; RepSharedFragment.CachedClientHandles.Add(CurrentClientHandle); AMassClientBubbleInfoBase* Info = CurrentClientHandle.IsValid() ? ReplicationSubsystem->GetClientBubbleChecked(RepSharedFragment.BubbleInfoClassHandle, CurrentClientHandle) : nullptr; check(Info); RepSharedFragment.BubbleInfos.Add(Info); } } //check to see if we have too many cached client handles else if (RepSharedFragment.CachedClientHandles.Num() > CurrentClientHandles.Num()) { const int32 NumRemove = RepSharedFragment.CachedClientHandles.Num() - CurrentClientHandles.Num(); RepSharedFragment.CachedClientHandles.RemoveAt(CurrentClientHandles.Num(), NumRemove, EAllowShrinking::No); RepSharedFragment.BubbleInfos.RemoveAt(CurrentClientHandles.Num(), NumRemove, EAllowShrinking::No); } //check to see if any cached client handles have changed, if they have set the BubbleInfo[] appropriately for (int32 Idx = 0; Idx < MinNumHandles; ++Idx) { const FMassClientHandle& CurrentClientHandle = CurrentClientHandles[Idx]; FMassClientHandle& CachedClientHandle = RepSharedFragment.CachedClientHandles[Idx]; const bool bChanged = (CurrentClientHandle != CachedClientHandle); if (bChanged) { AMassClientBubbleInfoBase* Info = CurrentClientHandle.IsValid() ? ReplicationSubsystem->GetClientBubbleChecked(RepSharedFragment.BubbleInfoClassHandle, CurrentClientHandle) : nullptr; RepSharedFragment.BubbleInfos[Idx] = Info; CachedClientHandle = CurrentClientHandle; } } })
```

<a id="sym-664782"></a>

## UMassReplicationProcessor::PrepareExecution::__anonb14d20a20202

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationProcessor.cpp, строка 96 · function

```
UMassReplicationProcessor::PrepareExecution::__anonb14d20a20202(FMassReplicationSharedFragment& RepSharedFragment)
```

Лямбда AST · строки 96–164

```
95 Захват лямбды — [this]
97 Если (!ensureMsgf(RepSharedFragment.BubbleInfoClassHandle.IsValid() , TEXT("BubbleInfoClassHandle is not valid which means no class has been indicated or the class used has not been registered pre creation of the handle.")))
100   Завершает вызов без значения
103 Если (!RepSharedFragment.bEntityQueryInitialized)
105   Записывает в RepSharedFragment.EntityQuery значение EntityQuery
106   Вызывает RepSharedFragment.EntityQuery.SetChunkFilter([&RepSharedFragment](const FMassExecutionContext& Context) { const FMassReplicationSharedFragment& CurRepSharedFragment = Context.GetSharedFragment<FMassReplicationSharedFragment>(); return &CurRepSharedFragment == &RepSharedFragment; })
111   Вызывает RepSharedFragment.CachedReplicator->AddRequirements(RepSharedFragment.EntityQuery)
112   Записывает в RepSharedFragment.bEntityQueryInitialized значение true
115 Объявляет — const TArray<FMassClientHandle>& CurrentClientHandles = ReplicationSubsystem->GetClientReplicationHandles();
116 Объявляет — const int32 MinNumHandles = FMath::Min(RepSharedFragment.CachedClientHandles.Num(), CurrentClientHandles.Num());
119 Если (RepSharedFragment.CachedClientHandles.Num() < CurrentClientHandles.Num())
121   Вызывает RepSharedFragment.CachedClientHandles.Reserve(CurrentClientHandles.Num())
122   Вызывает RepSharedFragment.BubbleInfos.Reserve(CurrentClientHandles.Num())
124   Цикл — for (int32 Idx = RepSharedFragment.CachedClientHandles.Num(); Idx < CurrentClientHandles.Num(); ++Idx)
126     Объявляет — const FMassClientHandle& CurrentClientHandle = CurrentClientHandles[Idx];
128     Вызывает RepSharedFragment.CachedClientHandles.Add(CurrentClientHandle)
129     Объявляет — AMassClientBubbleInfoBase* Info = CurrentClientHandle.IsValid() ? ReplicationSubsystem->GetClientBubbleChecked(RepSharedFragment.BubbleInfoClassHandle, CurrentClientHandle) : nullptr;
133     Вызывает check(Info)
135     Вызывает RepSharedFragment.BubbleInfos.Add(Info)
139 Иначе
139   Если (RepSharedFragment.CachedClientHandles.Num() > CurrentClientHandles.Num())
141     Объявляет — const int32 NumRemove = RepSharedFragment.CachedClientHandles.Num() - CurrentClientHandles.Num();
143     Вызывает RepSharedFragment.CachedClientHandles.RemoveAt(CurrentClientHandles.Num(), NumRemove, EAllowShrinking::No)
144     Вызывает RepSharedFragment.BubbleInfos.RemoveAt(CurrentClientHandles.Num(), NumRemove, EAllowShrinking::No)
148 Цикл — for (int32 Idx = 0; Idx < MinNumHandles; ++Idx)
150   Объявляет — const FMassClientHandle& CurrentClientHandle = CurrentClientHandles[Idx];
151   Объявляет — FMassClientHandle& CachedClientHandle = RepSharedFragment.CachedClientHandles[Idx];
153   Объявляет — const bool bChanged = (CurrentClientHandle != CachedClientHandle);
154   Если (bChanged)
156     Объявляет — AMassClientBubbleInfoBase* Info = CurrentClientHandle.IsValid() ? ReplicationSubsystem->GetClientBubbleChecked(RepSharedFragment.BubbleInfoClassHandle, CurrentClientHandle) : nullptr;
160     Записывает в RepSharedFragment.BubbleInfos[Idx] значение Info
161     Записывает в CachedClientHandle значение CurrentClientHandle
```

<a id="sym-664783"></a>

## UMassReplicationProcessor::PrepareExecution::__anonb14d20a20202::__anonb14d20a20302

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationProcessor.cpp, строка 107 · function

```
UMassReplicationProcessor::PrepareExecution::__anonb14d20a20202::__anonb14d20a20302(const FMassExecutionContext& Context)
```

Лямбда AST · строки 107–110

```
106 Захват лямбды — [&RepSharedFragment]
108 Объявляет — const FMassReplicationSharedFragment& CurRepSharedFragment = Context.GetSharedFragment<FMassReplicationSharedFragment>();
109 Возвращает &CurRepSharedFragment == &RepSharedFragment
```

<a id="sym-664784"></a>

## UMassReplicationProcessor::Execute

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationProcessor.cpp, строка 169 · function

```
void UMassReplicationProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 169–379

```
171 Ветка препроцессора — #if UE_REPLICATION_COMPILE_SERVER_CODE
172   Объявляет — UWorld* World = EntityManager.GetWorld();
173   Вызывает check(World)
174   Вызывает check(ReplicationSubsystem)
177   Вызывает QUICK_SCOPE_CYCLE_COUNTER(UMassReplicationProcessor_Preperation)
178   Вызывает PrepareExecution(EntityManager)
181   Объявляет — const UMassLODSubsystem& LODSubsystem = Context.GetSubsystemChecked<UMassLODSubsystem>();
182   Объявляет — const TArray<FViewerInfo>& AllViewersInfo = LODSubsystem.GetViewers();
183   Объявляет — const TArray<FMassClientHandle>& ClientHandles = ReplicationSubsystem->GetClientReplicationHandles();
184   Перебор — for (const FMassClientHandle ClientHandle : ClientHandles)
186     Если (ReplicationSubsystem->IsValidClientHandle(ClientHandle) == false)
188       Переходит к следующей итерации — continue;
191     Объявляет — FMassClientReplicationInfo& ClientReplicationInfo = ReplicationSubsystem->GetMutableClientReplicationInfoChecked(ClientHandle);
194     Объявляет — TArray<FViewerInfo> Viewers;
195     Перебор — for (const FMassViewerHandle ClientViewerHandle : ClientReplicationInfo.Handles)
197       Объявляет — const FViewerInfo* ViewerInfo = AllViewersInfo.FindByPredicate([ClientViewerHandle](const FViewerInfo& ViewerInfo) { return ClientViewerHandle == ViewerInfo.Handle; });
198       Если (ensureMsgf(ViewerInfo, TEXT("Expecting to find the client viewer handle in the all viewers info list")))
200         Вызывает Viewers.Add(*ViewerInfo)
206     Объявляет — float MaxLODDistance = 0.0f;
207     Вызывает EntityManager.ForEachSharedFragment<FMassReplicationSharedFragment>([&Viewers,&MaxLODDistance](FMassReplicationSharedFragment& RepSharedFragment) { RepSharedFragment.LODCollector.PrepareExecution(Viewers); RepSharedFragment.LODCalculator.PrepareExecution(Viewers); MaxLODDistance = FMath::Max(MaxLODDistance, RepSharedFragment.LODCalculator.GetMaxLODDistance()); })
215     Объявляет — const FVector HalfExtent(MaxLODDistance, MaxLODDistance, 0.0f);
216     Объявляет — TArray<FMassEntityHandle> EntitiesInRange;
217     Вызывает EntitiesInRange.Reset()
218     Перебор — for (const FViewerInfo& Viewer : Viewers)
220       Объявляет — FBox Bounds(Viewer.Location - HalfExtent, Viewer.Location + HalfExtent);
221       Вызывает ReplicationSubsystem->GetGrid().Query(Bounds, EntitiesInRange)
224     Вызывает EntitiesInRange.Append(ClientReplicationInfo.HandledEntities)
225     Объявляет — TArray<FMassArchetypeEntityCollection> EntitySets;
226     Вызывает UE::Mass::Utils::CreateEntityCollections(Context.GetEntityManagerChecked(), EntitiesInRange , FMassArchetypeEntityCollection::FoldDuplicates , EntitySets)
230     Объявляет — TArray<FMassEntityHandle> EntitiesHandledThisFrame;
232     Перебор — for (FMassArchetypeEntityCollection& Set : EntitySets)
234       Вызывает checkf(Set.IsEmpty() == false, TEXT("We don't expect to get empty collections from UE::Mass::Utils::CreateEntityCollections"))
236       Вызывает Context.SetEntityCollection(Set)
240       Вызывает Set.ExportEntityHandles(EntitiesHandledThisFrame)
243       Вызывает QUICK_SCOPE_CYCLE_COUNTER(UMassReplicationProcessor_SyncToMass)
244       Вызывает SyncClientData.ForEachEntityChunk(Context, [&ClientReplicationInfo](FMassExecutionContext& Context) { const TArrayView<FMassReplicationLODFragment> ViewerLODList = Context.GetMutableFragmentView<FMassReplicationLODFragment>(); TArrayView<FMassReplicatedAgentFragment> ReplicatedAgentList = Context.GetMutableFragmentView<FMassReplicatedAgentFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { FMassEntityHandle EntityHandle = Context.GetEntity(EntityIt); FMassReplicatedAgentFragment& AgentFragment = ReplicatedAgentList[EntityIt]; FMassReplicationLODFragment& LODFragment = ViewerLODList[EntityIt]; if (FMassReplicatedAgentData* AgentData = ClientReplicationInfo.AgentsData.Find(EntityHandle)) { LODFragment.LOD = AgentData->LOD; AgentFragment.AgentData = *AgentData; } else { LODFragment.LOD = EMassLOD::Off; AgentFragment.AgentData.Invalidate(); } } })
270       Вызывает QUICK_SCOPE_CYCLE_COUNTER(UMassReplicationProcessor_LODCollection)
271       Вызывает CollectViewerInfoQuery.ForEachEntityChunk(Context, [](FMassExecutionContext& Context) { const TConstArrayView<FTransformFragment> LocationList = Context.GetFragmentView<FTransformFragment>(); const TArrayView<FMassReplicationViewerInfoFragment> ViewersInfoList = Context.GetMutableFragmentView<FMassReplicationViewerInfoFragment>(); FMassReplicationSharedFragment& RepSharedFragment = Context.GetMutableSharedFragment<FMassReplicationSharedFragment>(); RepSharedFragment.LODCollector.CollectLODInfo(Context, LocationList, ViewersInfoList, ViewersInfoList); })
281       Вызывает QUICK_SCOPE_CYCLE_COUNTER(UMassReplicationProcessor_LODCaculation)
282       Вызывает CalculateLODQuery.ForEachEntityChunk(Context, [](FMassExecutionContext& Context) { const TConstArrayView<FMassReplicationViewerInfoFragment> ViewersInfoList = Context.GetFragmentView<FMassReplicationViewerInfoFragment>(); const TArrayView<FMassReplicationLODFragment> ViewerLODList = Context.GetMutableFragmentView<FMassReplicationLODFragment>(); FMassReplicationSharedFragment& RepSharedFragment = Context.GetMutableSharedFragment<FMassReplicationSharedFragment>(); RepSharedFragment.LODCalculator.CalculateLOD(Context, ViewersInfoList, ViewerLODList, ViewersInfoList); })
290       Вызывает Context.ClearEntityCollection()
294     Вызывает QUICK_SCOPE_CYCLE_COUNTER(UMassReplicationProcessor_LODAdjustDistance)
295     Вызывает EntityManager.ForEachSharedFragment<FMassReplicationSharedFragment>([](FMassReplicationSharedFragment& RepSharedFragment) { RepSharedFragment.bHasAdjustedDistancesFromCount = RepSharedFragment.LODCalculator.AdjustDistancesFromCount(); })
301     Перебор — for (FMassArchetypeEntityCollection& Set : EntitySets)
303       Вызывает Context.SetEntityCollection(Set)
306       Вызывает QUICK_SCOPE_CYCLE_COUNTER(UMassReplicationProcessor_LODAdjustLODFromCount)
307       Вызывает AdjustLODDistancesQuery.ForEachEntityChunk(Context, [](FMassExecutionContext& Context) { const TConstArrayView<FMassReplicationViewerInfoFragment> ViewersInfoList = Context.GetFragmentView<FMassReplicationViewerInfoFragment>(); const TArrayView<FMassReplicationLODFragment> ViewerLODList = Context.GetMutableFragmentView<FMassReplicationLODFragment>(); FMassReplicationSharedFragment& RepSharedFragment = Context.GetMutableSharedFragment<FMassReplicationSharedFragment>(); RepSharedFragment.LODCalculator.AdjustLODFromCount(Context, ViewersInfoList, ViewerLODList, ViewersInfoList); })
317       Вызывает QUICK_SCOPE_CYCLE_COUNTER(UMassReplicationProcessor_ProcessClientReplication)
318       Объявляет — FMassReplicationContext ReplicationContext(*World, LODSubsystem, *ReplicationSubsystem);
319       Вызывает EntityManager.ForEachSharedFragment<FMassReplicationSharedFragment>([&EntityManager, &Context, &ReplicationContext, &ClientHandle](FMassReplicationSharedFragment& RepSharedFragment) { RepSharedFragment.CurrentClientHandle = ClientHandle; RepSharedFragment.EntityQuery.ForEachEntityChunk(Context, [&ReplicationContext, &RepSharedFragment](FMassExecutionContext& Context) { RepSharedFragment.CachedReplicator->ProcessClientReplication(Context, ReplicationContext); }); })
331       Вызывает QUICK_SCOPE_CYCLE_COUNTER(UMassReplicationProcessor_SyncFromMass)
332       Вызывает SyncClientData.ForEachEntityChunk(Context, [&ClientReplicationInfo](FMassExecutionContext& Context) { TArrayView<FMassReplicatedAgentFragment> ReplicatedAgentList = Context.GetMutableFragmentView<FMassReplicatedAgentFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { FMassEntityHandle EntityHandle = Context.GetEntity(EntityIt); FMassReplicatedAgentFragment& AgentFragment = ReplicatedAgentList[EntityIt]; ClientReplicationInfo.AgentsData.Add(EntityHandle, AgentFragment.AgentData); } })
345       Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
347         Если (UE::Mass::Replication::DebugClientReplicationLOD == ClientHandle.GetIndex())
349           Вызывает EntityManager.ForEachSharedFragment<FMassReplicationSharedFragment>([World, &EntityManager, &Context](FMassReplicationSharedFragment& RepSharedFragment) { RepSharedFragment.EntityQuery.ForEachEntityChunk(Context, [World, &RepSharedFragment](FMassExecutionContext& Context) { const TConstArrayView<FTransformFragment> TransformList = Context.GetFragmentView<FTransformFragment>(); const TConstArrayView<FMassReplicationLODFragment> ViewerLODList = Context.GetFragmentView<FMassReplicationLODFragment>(); RepSharedFragment.LODCalculator.DebugDisplayLOD(Context, ViewerLODList, TransformList, World); }); })
361       Вызывает Context.ClearEntityCollection()
365     Записывает в ClientReplicationInfo.HandledEntities значение MoveTemp(EntitiesHandledThisFrame)
368     Цикл — for (FMassReplicationAgentDataMap::TIterator It = ClientReplicationInfo.AgentsData.CreateIterator(); It; ++It)
370       Объявляет — FMassReplicatedAgentData& AgentData = It.Value();
371       Если (AgentData.bPendingDestruction || AgentData.LOD == EMassLOD::Off)
373         Вызывает checkf(!AgentData.Handle.IsValid(), TEXT("This replicated agent should have been removed from this client and was not"))
374         Вызывает It.RemoveCurrent()
```

<a id="sym-664785"></a>

## UMassReplicationProcessor::Execute::__anonb14d20a20402

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationProcessor.cpp, строка 197 · function

```
UMassReplicationProcessor::Execute::__anonb14d20a20402(const FViewerInfo& ViewerInfo)
```

Лямбда AST · строки 197–197

```
197 Захват лямбды — [ClientViewerHandle]
197 Возвращает ClientViewerHandle == ViewerInfo.Handle
```

<a id="sym-664786"></a>

## UMassReplicationProcessor::Execute::__anonb14d20a20502

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationProcessor.cpp, строка 208 · function

```
UMassReplicationProcessor::Execute::__anonb14d20a20502(FMassReplicationSharedFragment& RepSharedFragment)
```

Лямбда AST · строки 208–212

```
207 Захват лямбды — [&Viewers,&MaxLODDistance]
209 Вызывает RepSharedFragment.LODCollector.PrepareExecution(Viewers)
210 Вызывает RepSharedFragment.LODCalculator.PrepareExecution(Viewers)
211 Записывает в MaxLODDistance значение FMath::Max(MaxLODDistance, RepSharedFragment.LODCalculator.GetMaxLODDistance())
```

<a id="sym-664787"></a>

## UMassReplicationProcessor::Execute::__anonb14d20a20602

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationProcessor.cpp, строка 245 · function

```
UMassReplicationProcessor::Execute::__anonb14d20a20602(FMassExecutionContext& Context)
```

Лямбда AST · строки 245–266

```
244 Захват лямбды — [&ClientReplicationInfo]
246 Объявляет — const TArrayView<FMassReplicationLODFragment> ViewerLODList = Context.GetMutableFragmentView<FMassReplicationLODFragment>();
247 Объявляет — TArrayView<FMassReplicatedAgentFragment> ReplicatedAgentList = Context.GetMutableFragmentView<FMassReplicatedAgentFragment>();
249 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
251   Объявляет — FMassEntityHandle EntityHandle = Context.GetEntity(EntityIt);
252   Объявляет — FMassReplicatedAgentFragment& AgentFragment = ReplicatedAgentList[EntityIt];
253   Объявляет — FMassReplicationLODFragment& LODFragment = ViewerLODList[EntityIt];
255   Если (FMassReplicatedAgentData* AgentData = ClientReplicationInfo.AgentsData.Find(EntityHandle))
257     Записывает в LODFragment.LOD значение AgentData->LOD
258     Записывает в AgentFragment.AgentData значение *AgentData
260   Иначе
262     Записывает в LODFragment.LOD значение EMassLOD::Off
263     Вызывает AgentFragment.AgentData.Invalidate()
```

<a id="sym-664788"></a>

## UMassReplicationProcessor::Execute::__anonb14d20a20702

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationProcessor.cpp, строка 272 · function

```
UMassReplicationProcessor::Execute::__anonb14d20a20702(FMassExecutionContext& Context)
```

Лямбда AST · строки 272–277

```
271 Захват лямбды — []
273 Объявляет — const TConstArrayView<FTransformFragment> LocationList = Context.GetFragmentView<FTransformFragment>();
274 Объявляет — const TArrayView<FMassReplicationViewerInfoFragment> ViewersInfoList = Context.GetMutableFragmentView<FMassReplicationViewerInfoFragment>();
275 Объявляет — FMassReplicationSharedFragment& RepSharedFragment = Context.GetMutableSharedFragment<FMassReplicationSharedFragment>();
276 Вызывает RepSharedFragment.LODCollector.CollectLODInfo(Context, LocationList, ViewersInfoList, ViewersInfoList)
```

<a id="sym-664789"></a>

## UMassReplicationProcessor::Execute::__anonb14d20a20802

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationProcessor.cpp, строка 283 · function

```
UMassReplicationProcessor::Execute::__anonb14d20a20802(FMassExecutionContext& Context)
```

Лямбда AST · строки 283–288

```
282 Захват лямбды — []
284 Объявляет — const TConstArrayView<FMassReplicationViewerInfoFragment> ViewersInfoList = Context.GetFragmentView<FMassReplicationViewerInfoFragment>();
285 Объявляет — const TArrayView<FMassReplicationLODFragment> ViewerLODList = Context.GetMutableFragmentView<FMassReplicationLODFragment>();
286 Объявляет — FMassReplicationSharedFragment& RepSharedFragment = Context.GetMutableSharedFragment<FMassReplicationSharedFragment>();
287 Вызывает RepSharedFragment.LODCalculator.CalculateLOD(Context, ViewersInfoList, ViewerLODList, ViewersInfoList)
```

<a id="sym-664790"></a>

## UMassReplicationProcessor::Execute::__anonb14d20a20902

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationProcessor.cpp, строка 296 · function

```
UMassReplicationProcessor::Execute::__anonb14d20a20902(FMassReplicationSharedFragment& RepSharedFragment)
```

Лямбда AST · строки 296–298

```
295 Захват лямбды — []
297 Записывает в RepSharedFragment.bHasAdjustedDistancesFromCount значение RepSharedFragment.LODCalculator.AdjustDistancesFromCount()
```

<a id="sym-664791"></a>

## UMassReplicationProcessor::Execute::__anonb14d20a20a02

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationProcessor.cpp, строка 308 · function

```
UMassReplicationProcessor::Execute::__anonb14d20a20a02(FMassExecutionContext& Context)
```

Лямбда AST · строки 308–313

```
307 Захват лямбды — []
309 Объявляет — const TConstArrayView<FMassReplicationViewerInfoFragment> ViewersInfoList = Context.GetFragmentView<FMassReplicationViewerInfoFragment>();
310 Объявляет — const TArrayView<FMassReplicationLODFragment> ViewerLODList = Context.GetMutableFragmentView<FMassReplicationLODFragment>();
311 Объявляет — FMassReplicationSharedFragment& RepSharedFragment = Context.GetMutableSharedFragment<FMassReplicationSharedFragment>();
312 Вызывает RepSharedFragment.LODCalculator.AdjustLODFromCount(Context, ViewersInfoList, ViewerLODList, ViewersInfoList)
```

<a id="sym-664792"></a>

## UMassReplicationProcessor::Execute::__anonb14d20a20b02

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationProcessor.cpp, строка 320 · function

```
UMassReplicationProcessor::Execute::__anonb14d20a20b02(FMassReplicationSharedFragment& RepSharedFragment)
```

Лямбда AST · строки 320–327

```
319 Захват лямбды — [&EntityManager, &Context, &ReplicationContext, &ClientHandle]
321 Записывает в RepSharedFragment.CurrentClientHandle значение ClientHandle
323 Вызывает RepSharedFragment.EntityQuery.ForEachEntityChunk(Context, [&ReplicationContext, &RepSharedFragment](FMassExecutionContext& Context) { RepSharedFragment.CachedReplicator->ProcessClientReplication(Context, ReplicationContext); })
```

<a id="sym-664793"></a>

## UMassReplicationProcessor::Execute::__anonb14d20a20b02::__anonb14d20a20c02

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationProcessor.cpp, строка 324 · function

```
UMassReplicationProcessor::Execute::__anonb14d20a20b02::__anonb14d20a20c02(FMassExecutionContext& Context)
```

Лямбда AST · строки 324–326

```
323 Захват лямбды — [&ReplicationContext, &RepSharedFragment]
325 Вызывает RepSharedFragment.CachedReplicator->ProcessClientReplication(Context, ReplicationContext)
```

<a id="sym-664794"></a>

## UMassReplicationProcessor::Execute::__anonb14d20a20d02

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationProcessor.cpp, строка 333 · function

```
UMassReplicationProcessor::Execute::__anonb14d20a20d02(FMassExecutionContext& Context)
```

Лямбда AST · строки 333–342

```
332 Захват лямбды — [&ClientReplicationInfo]
334 Объявляет — TArrayView<FMassReplicatedAgentFragment> ReplicatedAgentList = Context.GetMutableFragmentView<FMassReplicatedAgentFragment>();
336 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
338   Объявляет — FMassEntityHandle EntityHandle = Context.GetEntity(EntityIt);
339   Объявляет — FMassReplicatedAgentFragment& AgentFragment = ReplicatedAgentList[EntityIt];
340   Вызывает ClientReplicationInfo.AgentsData.Add(EntityHandle, AgentFragment.AgentData)
```

<a id="sym-664795"></a>

## UMassReplicationProcessor::Execute::__anonb14d20a20e02

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationProcessor.cpp, строка 350 · function

```
UMassReplicationProcessor::Execute::__anonb14d20a20e02(FMassReplicationSharedFragment& RepSharedFragment)
```

Лямбда AST · строки 350–357

```
349 Захват лямбды — [World, &EntityManager, &Context]
351 Вызывает RepSharedFragment.EntityQuery.ForEachEntityChunk(Context, [World, &RepSharedFragment](FMassExecutionContext& Context) { const TConstArrayView<FTransformFragment> TransformList = Context.GetFragmentView<FTransformFragment>(); const TConstArrayView<FMassReplicationLODFragment> ViewerLODList = Context.GetFragmentView<FMassReplicationLODFragment>(); RepSharedFragment.LODCalculator.DebugDisplayLOD(Context, ViewerLODList, TransformList, World); })
```

<a id="sym-664796"></a>

## UMassReplicationProcessor::Execute::__anonb14d20a20e02::__anonb14d20a20f02

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationProcessor.cpp, строка 352 · function

```
UMassReplicationProcessor::Execute::__anonb14d20a20e02::__anonb14d20a20f02(FMassExecutionContext& Context)
```

Лямбда AST · строки 352–356

```
351 Захват лямбды — [World, &RepSharedFragment]
353 Объявляет — const TConstArrayView<FTransformFragment> TransformList = Context.GetFragmentView<FTransformFragment>();
354 Объявляет — const TConstArrayView<FMassReplicationLODFragment> ViewerLODList = Context.GetFragmentView<FMassReplicationLODFragment>();
355 Вызывает RepSharedFragment.LODCalculator.DebugDisplayLOD(Context, ViewerLODList, TransformList, World)
```

<a id="sym-664797"></a>

## UMassReplicationEntityDestructionObserver::UMassReplicationEntityDestructionObserver

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationProcessor.cpp, строка 381 · function

```
UMassReplicationEntityDestructionObserver::UMassReplicationEntityDestructionObserver()
```

AST · строки 381–390

```
382 Инициализирует — : EntityQuery(*this)
384 Записывает в ExecutionFlags значение static_cast<uint8>(EProcessorExecutionFlags::Server)
385 Вызывает ObservedTypes.Add(FMassReplicatedAgentFragment::StaticStruct())
386 Записывает в ObservedOperations значение EMassObservedOperationFlags::DestroyEntity
389 Записывает в bRequiresGameThreadExecution значение true
```

<a id="sym-664798"></a>

## UMassReplicationEntityDestructionObserver::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationProcessor.cpp, строка 392 · function

```
void UMassReplicationEntityDestructionObserver::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 392–395

```
394 Вызывает EntityQuery.AddSubsystemRequirement<UMassReplicationSubsystem>(EMassFragmentAccess::ReadWrite)
```

<a id="sym-664799"></a>

## UMassReplicationEntityDestructionObserver::Execute

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationProcessor.cpp, строка 397 · function

```
void UMassReplicationEntityDestructionObserver::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 397–409

```
399 Ветка препроцессора — #if UE_REPLICATION_COMPILE_SERVER_CODE
400   Вызывает EntityQuery.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { UMassReplicationSubsystem& ReplicationSubsystem = Context.GetMutableSubsystemChecked<UMassReplicationSubsystem>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { ReplicationSubsystem.NotifyEntityDestroyed(Context.GetEntity(EntityIt)); } })
```

<a id="sym-664800"></a>

## UMassReplicationEntityDestructionObserver::Execute::__anonb14d20a21002

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationProcessor.cpp, строка 401 · function

```
UMassReplicationEntityDestructionObserver::Execute::__anonb14d20a21002(FMassExecutionContext& Context)
```

Лямбда AST · строки 401–407

```
400 Захват лямбды — [this]
402 Объявляет — UMassReplicationSubsystem& ReplicationSubsystem = Context.GetMutableSubsystemChecked<UMassReplicationSubsystem>();
403 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
405   Вызывает ReplicationSubsystem.NotifyEntityDestroyed(Context.GetEntity(EntityIt))
```

<a id="sym-664801"></a>

## UMassReplicationSubsystem::Initialize

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationSubsystem.cpp, строка 20 · function

```
void UMassReplicationSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 20–33

```
22 Вызывает Super::Initialize(Collection)
24 Записывает в World значение GetWorld()
25 Вызывает check(World)
27 Записывает в MassLODSubsystem значение Collection.InitializeDependency<UMassLODSubsystem>()
28 Вызывает check(MassLODSubsystem)
30 Записывает в EntityManager значение UE::Mass::Utils::GetEntityManagerChecked(*World).AsShared()
32 Вызывает OverrideSubsystemTraits<UMassReplicationSubsystem>(Collection)
```

<a id="sym-664802"></a>

## UMassReplicationSubsystem::Deinitialize

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationSubsystem.cpp, строка 35 · function

```
void UMassReplicationSubsystem::Deinitialize()
```

AST · строки 35–58

```
38 Перебор — for (const FMassClientHandle& Handle : ClientHandleManager.GetHandles())
40   Если (Handle.IsValid())
42     Вызывает RemoveClient(Handle)
47 Вызывает ClientHandleManager.Reset()
48 Вызывает BubbleInfoArray.Reset()
49 Вызывает ClientsReplicationInfo.Reset()
50 Вызывает ClientToViewerHandleArray.Reset()
51 Вызывает ViewerToClientHandleArray.Reset()
53 Записывает в World значение nullptr
54 Записывает в MassLODSubsystem значение nullptr
55 Вызывает EntityManager.Reset()
57 Вызывает Super::Deinitialize()
```

<a id="sym-664803"></a>

## UMassReplicationSubsystem::UMassReplicationSubsystem

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationSubsystem.cpp, строка 60 · function

```
UMassReplicationSubsystem::UMassReplicationSubsystem()
```

AST · строки 60–63

```
61 Инициализирует — : ReplicationGrid(GetDefault<UMassReplicationSettings>()->GetReplicationGridCellSize())
62 Пустое тело функции.
```

<a id="sym-664804"></a>

## UMassReplicationSubsystem::GetNetIDFromHandle

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationSubsystem.cpp, строка 65 · function

```
FMassNetworkID UMassReplicationSubsystem::GetNetIDFromHandle(const FMassEntityHandle Handle) const
```

AST · строки 65–70

```
67 Вызывает check(EntityManager)
68 Объявляет — const FMassNetworkIDFragment& Data = EntityManager->GetFragmentDataChecked<FMassNetworkIDFragment>(Handle);
69 Возвращает Data.NetID
```

<a id="sym-664805"></a>

## UE::Mass::Replication::GetValidParentNetConnection

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationSubsystem.cpp, строка 74 · function

```
APlayerController * UE::Mass::Replication::GetValidParentNetConnection(UChildConnection & ChildConnection)
```

AST · строки 74–77

```
76 Возвращает (ChildConnection.GetParentConnection() != nullptr) ? Cast<APlayerController>(ChildConnection.GetParentConnection()->OwningActor) : nullptr
```

<a id="sym-664806"></a>

## UE::Mass::Replication::HasParentNetConnection

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationSubsystem.cpp, строка 87 · function

```
bool UE::Mass::Replication::HasParentNetConnection(const APlayerController * Controller)
```

AST · строки 87–90

```
89 Возвращает (Controller != nullptr) && Controller->NetConnection && (Cast<UChildConnection>(Controller->NetConnection) == nullptr)
```

<a id="sym-664807"></a>

## UE::Mass::Replication::GetParentControllerFromChildNetConnection

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationSubsystem.cpp, строка 93 · function

```
APlayerController * UE::Mass::Replication::GetParentControllerFromChildNetConnection(const APlayerController * Controller)
```

AST · строки 93–99

```
96 Объявляет — UChildConnection* ChildConnection = Controller ? Cast<UChildConnection>(Controller->NetConnection) : nullptr;
98 Возвращает ChildConnection ? GetValidParentNetConnection(*ChildConnection) : nullptr
```

<a id="sym-664808"></a>

## UE::Mass::Replication::HasParentOrChildWithValidParentNetConnection

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationSubsystem.cpp, строка 102 · function

```
ENetConnectionType UE::Mass::Replication::HasParentOrChildWithValidParentNetConnection(const APlayerController * Controller)
```

AST · строки 102–122

```
104 Объявляет — ENetConnectionType ConnectionType = ENetConnectionType::None;
106 Если (Controller && Controller->NetConnection)
108   Объявляет — UChildConnection* ChildConnection = Cast<UChildConnection>(Controller->NetConnection);
111   Если (ChildConnection == nullptr)
113     Записывает в ConnectionType значение ENetConnectionType::Parent
115   Иначе
117     Записывает в ConnectionType значение (GetValidParentNetConnection(*ChildConnection) != nullptr) ? ENetConnectionType::Child : ENetConnectionType::None
121 Возвращает ConnectionType
```

<a id="sym-664809"></a>

## UMassReplicationSubsystem::SynchronizeClients

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationSubsystem.cpp, строка 125 · function

```
bool UMassReplicationSubsystem::SynchronizeClients(const TArray<FViewerInfo> & Viewers)
```

AST с фрагментами · строки 125–247

```
127 Операция — typedef TMap<FMassViewerHandle, FMassClientHandle> FControllerMap;
128 Операция — struct FClientAddData { FClientAddData(FMassViewerHandle InHandle, APlayerController* InController) : Handle(InHandle) , Controller(InController) {} FMassViewerHandle Handle; APlayerController* Controller = nullptr; }
139 Объявляет — bool bNeedShrinking = false;
142 Если (BubbleInfoArray.Num() == 0)
144   Возвращает bNeedShrinking
149 Объявляет — const FMassClientBubbleInfoData& InfoData = BubbleInfoArray[0];
151 Вызывает check(MassLODSubsystem)
153 Объявляет — FControllerMap ClientConnectionMap;
155 Объявляет — TArray<FClientAddData> ClientsToAdd;
160 Объявляет — const TArray<FMassClientHandle>& ClientHandles = ClientHandleManager.GetHandles();
162 Цикл — for (int32 Idx = 0; Idx < ClientHandles.Num(); ++Idx)
164   Объявляет — const FMassClientHandle& ClientHandle = ClientHandles[Idx];
166   Если (ClientHandle.IsValid())
168     Вызывает check(ClientToViewerHandleArray.IsValidIndex(ClientHandle.GetIndex()))
170     Объявляет — const FViewerClientPair ViewerClientPair = ClientToViewerHandleArray[ClientHandle.GetIndex()];
172     Вызывает check(ViewerClientPair.ViewerHandle.IsValid())
173     Вызывает check(ViewerClientPair.ClientHandle == ClientHandle)
174     Вызывает check(InfoData.Bubbles.IsValidIndex(ClientHandle.GetIndex()))
176     Объявляет — const AMassClientBubbleInfoBase* ClientBubble = InfoData.Bubbles[ClientHandle.GetIndex()];
177     Объявляет — const APlayerController* Controller = ClientBubble ? Cast<APlayerController>(ClientBubble->GetOwner()) : nullptr;
180     Ветка препроцессора — #if !UE_ALLOW_DEBUG_REPLICATION_BUBBLES_STANDALONE
182       Если (UE::Mass::Replication::HasParentNetConnection(Controller))
185         Вызывает ClientConnectionMap.Add(ViewerClientPair.ViewerHandle, ClientHandle)
187       Ветка препроцессора — #if !UE_ALLOW_DEBUG_REPLICATION_BUBBLES_STANDALONE
188         Операция — else { // this is safe as Clients and their handles are free list arrays RemoveClient(ClientHandle)
192         Обновляет bNeedShrinking операцией |= с Idx == ClientHandles.Num() - 1
193         Фрагмент с неоднозначным синтаксисом — }
199 Перебор — for (const FViewerInfo& Viewer : Viewers)
202   Если (Viewer.Handle.IsValid())
205     Ветка препроцессора — #if !UE_ALLOW_DEBUG_REPLICATION_BUBBLES_STANDALONE
206       Объявляет — APlayerController* ViewerAsPlayerController = Viewer.GetPlayerController();
207       Если (UE::Mass::Replication::HasParentNetConnection(ViewerAsPlayerController))
207         Операция — 
211     Если (ClientConnectionMap.Remove(Viewer.Handle) == 0)
215       Вызывает ClientsToAdd.Emplace(Viewer.Handle, ViewerAsPlayerController)
222 Цикл — for (FControllerMap::TIterator Itr = ClientConnectionMap.CreateIterator(); Itr; ++Itr)
224   Объявляет — const int32 ViewerIdx = Itr->Value.GetIndex();
226   Вызывает RemoveClient(Itr->Value)
230   Обновляет bNeedShrinking операцией |= с (ViewerIdx == (InfoData.Bubbles.Num() - 1))
235 Если (ViewerToClientHandleArray.Num() > Viewers.Num())
237   Вызывает ViewerToClientHandleArray.RemoveAt(Viewers.Num(), ViewerToClientHandleArray.Num() - Viewers.Num(), EAllowShrinking::No)
240 Перебор — for (FClientAddData& ClientAdd : ClientsToAdd)
243   Вызывает AddClient(ClientAdd.Handle, *ClientAdd.Controller)
246 Возвращает bNeedShrinking
```

<a id="sym-664810"></a>

## UMassReplicationSubsystem::SynchronizeClients::FClientAddData::FClientAddData

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationSubsystem.cpp, строка 130 · function

```
UMassReplicationSubsystem::SynchronizeClients::FClientAddData::FClientAddData(FMassViewerHandle InHandle,APlayerController * InController)
```

AST · строки 130–133

```
131 Инициализирует — : Handle(InHandle) , Controller(InController)
133 Пустое тело функции.
```

<a id="sym-664811"></a>

## UMassReplicationSubsystem::SynchronizeClientViewers

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationSubsystem.cpp, строка 250 · function

```
void UMassReplicationSubsystem::SynchronizeClientViewers(const TArray<FViewerInfo> & Viewers)
```

AST · строки 250–355

```
252 Вызывает check(MassLODSubsystem)
254 Операция — struct FMassClientViewerHandle { FMassClientViewerHandle(FMassClientHandle InClientHandle, FMassViewerHandle InViewerHandle) : ClientHandle(InClientHandle) , ViewerHandle(InViewerHandle) {} FMassClientHandle ClientHandle; FMassViewerHandle ViewerHandle; }
266 Операция — typedef TMap<APlayerController*, FMassClientViewerHandle> FViewerMap;
268 Объявляет — FViewerMap ClientViewerMap;
270 Объявляет — const TArray<FMassClientHandle> ClientHandles = ClientHandleManager.GetHandles();
272 Перебор — for (const FMassClientHandle& ClientHandle : ClientHandles)
275   Если (ClientHandle.IsValid())
277     Объявляет — FMassClientReplicationInfo& ClientReplicationInfo = ClientsReplicationInfo[ClientHandle.GetIndex()];
279     Объявляет — int32 ViewerIdx = 0;
281     Цикл с условием — while (ViewerIdx < ClientReplicationInfo.Handles.Num())
283       Объявляет — const FMassViewerHandle& ClientViewer = ClientReplicationInfo.Handles[ViewerIdx];
285       Объявляет — APlayerController* Controller = MassLODSubsystem->GetPlayerControllerFromViewerHandle(ClientViewer);
287       Объявляет — const UE::Mass::Replication::ENetConnectionType ConnectionType = UE::Mass::Replication::HasParentOrChildWithValidParentNetConnection(Controller);
289       Если (ConnectionType != UE::Mass::Replication::ENetConnectionType::None)
291         Операция — ++ViewerIdx
294         Если (ConnectionType == UE::Mass::Replication::ENetConnectionType::Child)
296           Вызывает ClientViewerMap.Add(Controller, FMassClientViewerHandle(ClientHandle, ClientViewer))
299       Иначе
301         Вызывает ClientReplicationInfo.Handles.RemoveAt(ViewerIdx, EAllowShrinking::No)
308 Перебор — for (const FViewerInfo& Viewer : Viewers)
311   Если (Viewer.Handle.IsValid())
314     Объявляет — APlayerController* ViewerAsPlayerController = Viewer.GetPlayerController();
315     Объявляет — const APlayerController* ParentController = UE::Mass::Replication::GetParentControllerFromChildNetConnection(ViewerAsPlayerController);
318     Если (ParentController && (ClientViewerMap.Find(ViewerAsPlayerController) == nullptr))
320       Объявляет — FMassViewerHandle ParentViewerHandle = MassLODSubsystem->GetViewerHandleFromActor(*ParentController);
322       Если (ensureMsgf(ParentViewerHandle.IsValid(), TEXT("MassLODSubsystem handles are out of sync with PlayerController NetConnections!")))
325         Вызывает check(ViewerToClientHandleArray.IsValidIndex(ParentViewerHandle.GetIndex()))
327         Объявляет — const FViewerClientPair& ParentViewerClientPair = ViewerToClientHandleArray[ParentViewerHandle.GetIndex()];
329         Вызывает check(MassLODSubsystem->IsValidViewer(ParentViewerClientPair.ViewerHandle))
330         Вызывает check(ClientHandleManager.IsValidHandle(ParentViewerClientPair.ClientHandle))
333         Вызывает ClientViewerMap.Remove(ViewerAsPlayerController)
335         Объявляет — FMassClientReplicationInfo& ClientReplicationInfo = ClientsReplicationInfo[ParentViewerClientPair.ClientHandle.GetIndex()];
337         Вызывает ClientReplicationInfo.Handles.Add(Viewer.Handle)
346 Цикл — for (FViewerMap::TIterator Itr = ClientViewerMap.CreateIterator(); Itr; ++Itr)
348   Объявляет — const FMassClientViewerHandle& HandleData = Itr->Value;
350   Объявляет — FMassClientReplicationInfo& ClientReplicationInfo = ClientsReplicationInfo[HandleData.ClientHandle.GetIndex()];
352   Вызывает ClientReplicationInfo.Handles.RemoveSingle(HandleData.ViewerHandle)
```

<a id="sym-664812"></a>

## UMassReplicationSubsystem::SynchronizeClientViewers::FMassClientViewerHandle::FMassClientViewerHandle

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationSubsystem.cpp, строка 256 · function

```
UMassReplicationSubsystem::SynchronizeClientViewers::FMassClientViewerHandle::FMassClientViewerHandle(FMassClientHandle InClientHandle,FMassViewerHandle InViewerHandle)
```

AST · строки 256–259

```
257 Инициализирует — : ClientHandle(InClientHandle) , ViewerHandle(InViewerHandle)
259 Пустое тело функции.
```

<a id="sym-664813"></a>

## UMassReplicationSubsystem::SynchronizeClientsAndViewers

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationSubsystem.cpp, строка 357 · function

```
void UMassReplicationSubsystem::SynchronizeClientsAndViewers()
```

AST · строки 357–394

```
360 Если (LastSynchronizedFrame == GFrameCounter)
362   Завершает вызов без значения
364 Записывает в LastSynchronizedFrame значение GFrameCounter
366 Если (MassLODSubsystem == nullptr)
368   Вызывает checkNoEntry()
369   Завершает вызов без значения
373 Объявляет — const TArray<FViewerInfo>& Viewers = MassLODSubsystem->GetSynchronizedViewers();
375 Объявляет — const bool bNeedShrinking = SynchronizeClients(Viewers);
378 Ветка препроцессора — #if !UE_ALLOW_DEBUG_REPLICATION_BUBBLES_STANDALONE
379   Вызывает SynchronizeClientViewers(Viewers)
382 Если (bNeedShrinking)
384   Объявляет — const int32 NumItems = ClientHandleManager.ShrinkHandles();
386   Вызывает ClientsReplicationInfo.RemoveAt(NumItems, ClientsReplicationInfo.Num() - NumItems, EAllowShrinking::No)
387   Вызывает ClientToViewerHandleArray.RemoveAt(NumItems, ClientToViewerHandleArray.Num() - NumItems, EAllowShrinking::No)
389   Перебор — for (FMassClientBubbleInfoData& InfoData : BubbleInfoArray)
391     Вызывает InfoData.Bubbles.RemoveAt(NumItems, InfoData.Bubbles.Num() - NumItems, EAllowShrinking::No)
```

<a id="sym-664814"></a>

## UMassReplicationSubsystem::RegisterBubbleInfoClass

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationSubsystem.cpp, строка 396 · function

```
FMassBubbleInfoClassHandle UMassReplicationSubsystem::RegisterBubbleInfoClass(const TSubclassOf<AMassClientBubbleInfoBase> & BubbleInfoClass)
```

AST · строки 396–420

```
398 Вызывает checkf(BubbleInfoClass.Get() != nullptr, TEXT("BubbleInfoClass must have been set!"))
400 Если (ClientHandleManager.GetHandles().Num() > 0)
402   Вызывает checkf(false, TEXT("RegisterBubbleInfoClass() must not be called after AddClient, BubbleInfoClass has not been registered"))
403   Возвращает FMassBubbleInfoClassHandle()
406 Объявляет — const int32 IdxFound = BubbleInfoArray.IndexOfByPredicate([BubbleInfoClass](const FMassClientBubbleInfoData& Data) { return BubbleInfoClass == Data.BubbleClass; });
411 Если (IdxFound != INDEX_NONE)
413   Вызывает UE_LOGF(LogMassReplication, Log, "UMassReplicationSubsystem: Trying to RegisterBubbleInfoClass() twice with the same BubbleInfoClass, Only one BubbleInfoClass will be registered for this type")
414   Возвращает FMassBubbleInfoClassHandle(IdxFound)
417 Объявляет — const int32 Idx = BubbleInfoArray.Emplace(BubbleInfoClass);
419 Возвращает FMassBubbleInfoClassHandle(Idx)
```

<a id="sym-664815"></a>

## UMassReplicationSubsystem::RegisterBubbleInfoClass::__anonfc3d33110102

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationSubsystem.cpp, строка 407 · function

```
UMassReplicationSubsystem::RegisterBubbleInfoClass::__anonfc3d33110102(const FMassClientBubbleInfoData& Data)
```

Лямбда AST · строки 407–409

```
406 Захват лямбды — [BubbleInfoClass]
408 Возвращает BubbleInfoClass == Data.BubbleClass
```

<a id="sym-664816"></a>

## UMassReplicationSubsystem::GetBubbleInfoClassHandle

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationSubsystem.cpp, строка 422 · function

```
FMassBubbleInfoClassHandle UMassReplicationSubsystem::GetBubbleInfoClassHandle(const TSubclassOf<AMassClientBubbleInfoBase> & BubbleInfoClass) const
```

AST · строки 422–440

```
424 Объявляет — FMassBubbleInfoClassHandle Handle;
426 Цикл — for (int32 Idx = 0; Idx < BubbleInfoArray.Num(); ++Idx)
428   Объявляет — const FMassClientBubbleInfoData& BubbleData = BubbleInfoArray[Idx];
430   Если (BubbleData.BubbleClass == BubbleInfoClass)
432     Вызывает Handle.SetIndex(Idx)
433     Выходит из ближайшего цикла или switch — break;
437 Вызывает UE_CVLOG_UELOG(Handle.IsValid() == false, this, LogMassReplication, Error, TEXT("%hs failed to find required Bubble Info class"), __FUNCTION__)
439 Возвращает Handle
```

<a id="sym-664817"></a>

## UMassReplicationSubsystem::SetEntity

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationSubsystem.cpp, строка 443 · function

```
void UMassReplicationSubsystem::SetEntity(const FMassNetworkID NetworkID,const FMassEntityHandle Entity)
```

AST · строки 443–450

```
445 Объявляет — FMassReplicationEntityInfo* EntityInfo = FindMassEntityInfoMutable(NetworkID);
446 Вызывает check(EntityInfo && !EntityInfo->Entity.IsSet())
447 Записывает в EntityInfo->Entity значение Entity
449 Вызывает OnMassAgentAdded.Broadcast(NetworkID, Entity)
```

<a id="sym-664818"></a>

## UMassReplicationSubsystem::ResetEntityIfValid

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationSubsystem.cpp, строка 454 · function

```
FMassEntityHandle UMassReplicationSubsystem::ResetEntityIfValid(const FMassNetworkID NetworkID,int32 ReplicationID)
```

AST · строки 454–477

```
456 Объявляет — FMassEntityHandle EntityReset;
458 Объявляет — FMassReplicationEntityInfo* EntityInfo = FindMassEntityInfoMutable(NetworkID);
460 Если (ensureMsgf(EntityInfo, TEXT("EntityData must have been added to EntityInfoMap!")))
462   Вызывает checkf(EntityInfo->ReplicationID >= ReplicationID, TEXT("We must not be removing an item we've never added!"))
466   Если (EntityInfo->Entity.IsSet() && (EntityInfo->ReplicationID == ReplicationID))
468     Записывает в EntityReset значение EntityInfo->Entity
469     Вызывает OnRemovingMassAgent.Broadcast(NetworkID, EntityReset)
472     Записывает в EntityInfo->Entity значение FMassEntityHandle()
476 Возвращает EntityReset
```

<a id="sym-664819"></a>

## UMassReplicationSubsystem::RemoveFromEntityInfoMap

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationSubsystem.cpp, строка 481 · function

```
void UMassReplicationSubsystem::RemoveFromEntityInfoMap(const FMassNetworkID NetworkID)
```

AST · строки 481–486

```
483 Вызывает check(NetworkID.IsValid())
484 Объявляет — FMassReplicationEntityInfo Info;
485 Вызывает ensureMsgf(EntityInfoMap.RemoveAndCopyValue(NetworkID, Info), TEXT("Removing a non-existant NetworkID(%s)!"), *NetworkID.Describe())
```

<a id="sym-664820"></a>

## UMassReplicationSubsystem::FindAndUpdateOrAddMassEntityInfo

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationSubsystem.cpp, строка 490 · function

```
UMassReplicationSubsystem::EFindOrAddMassEntityInfo UMassReplicationSubsystem::FindAndUpdateOrAddMassEntityInfo(const FMassNetworkID NetworkID,int32 ReplicationID,const FMassReplicationEntityInfo * & OutMassEntityInfo)
```

AST · строки 490–516

```
492 Объявляет — FMassReplicationEntityInfo* MassEntityInfo = FindMassEntityInfoMutable(NetworkID);
493 Объявляет — EFindOrAddMassEntityInfo FindOrAddStatus = EFindOrAddMassEntityInfo::FoundOlderReplicationID;
495 Если (MassEntityInfo)
498   Если (ensure(MassEntityInfo->ReplicationID < ReplicationID))
501     Записывает в MassEntityInfo->ReplicationID значение ReplicationID
503   Иначе
505     Записывает в FindOrAddStatus значение EFindOrAddMassEntityInfo::FoundNewerReplicationID
508 Иначе
510   Записывает в MassEntityInfo значение &EntityInfoMap.Add(NetworkID, FMassReplicationEntityInfo(FMassEntityHandle(), ReplicationID))
511   Записывает в FindOrAddStatus значение EFindOrAddMassEntityInfo::Added
514 Записывает в OutMassEntityInfo значение MassEntityInfo
515 Возвращает FindOrAddStatus
```

<a id="sym-664821"></a>

## UMassReplicationSubsystem::FindMassEntityInfo

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationSubsystem.cpp, строка 520 · function

```
const FMassReplicationEntityInfo * UMassReplicationSubsystem::FindMassEntityInfo(const FMassNetworkID NetworkID) const
```

AST · строки 520–524

```
522 Вызывает check(NetworkID.IsValid())
523 Возвращает EntityInfoMap.Find(NetworkID)
```

<a id="sym-664822"></a>

## UMassReplicationSubsystem::FindMassEntityInfoMutable

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationSubsystem.cpp, строка 528 · function

```
FMassReplicationEntityInfo * UMassReplicationSubsystem::FindMassEntityInfoMutable(const FMassNetworkID NetworkID)
```

AST · строки 528–532

```
530 Вызывает check(NetworkID.IsValid())
531 Возвращает EntityInfoMap.Find(NetworkID)
```

<a id="sym-664823"></a>

## UMassReplicationSubsystem::FindEntity

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationSubsystem.cpp, строка 536 · function

```
FMassEntityHandle UMassReplicationSubsystem::FindEntity(const FMassNetworkID NetworkID) const
```

AST · строки 536–541

```
538 Вызывает check(NetworkID.IsValid())
539 Объявляет — const FMassReplicationEntityInfo* Info = EntityInfoMap.Find(NetworkID);
540 Возвращает Info ? Info->Entity : FMassEntityHandle()
```

<a id="sym-664824"></a>

## UMassReplicationSubsystem::DebugCheckArraysAreInSync

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationSubsystem.cpp, строка 544 · function

```
void UMassReplicationSubsystem::DebugCheckArraysAreInSync()
```

AST · строки 544–589

```
546 Ветка препроцессора — #if UE_DEBUG_REPLICATION
548   Вызывает checkf((ClientToViewerHandleArray.Num() == ClientsReplicationInfo.Num()), TEXT("Client arrays out of sync with each other!"))
550   Объявляет — const int32 NumEntries = (BubbleInfoArray.Num() > 0) ? BubbleInfoArray[0].Bubbles.Num() : 0;
552   Цикл — for (int32 IdxOuter = 0; IdxOuter < BubbleInfoArray.Num(); ++IdxOuter)
554     Объявляет — FMassClientBubbleInfoData& InfoDataOuter = BubbleInfoArray[IdxOuter];
556     Вызывает checkf((InfoDataOuter.Bubbles.Num() == ClientsReplicationInfo.Num()), TEXT("BubbleInfoArray arrays out of sync with ClientsReplicationInfo!"))
557     Вызывает checkf(InfoDataOuter.Bubbles.Num() == NumEntries, TEXT("Bubbles have different numbers of items!"))
559     Цикл — for (int32 IdxInner = IdxOuter + 1; IdxInner < BubbleInfoArray.Num(); ++IdxInner)
561       Объявляет — FMassClientBubbleInfoData& InfoDataInner = BubbleInfoArray[IdxInner];
563       Цикл — for (int32 IdxBubble = 0; IdxBubble < InfoDataOuter.Bubbles.Num(); ++IdxBubble)
565         Объявляет — AMassClientBubbleInfoBase* InfoOuter = InfoDataOuter.Bubbles[IdxBubble];
566         Объявляет — AMassClientBubbleInfoBase* InfoInner = InfoDataInner.Bubbles[IdxBubble];
568         Объявляет — const TArray<FMassClientHandle>& Handles = ClientHandleManager.GetHandles();
570         Если (ClientHandleManager.IsValidHandle(Handles[IdxBubble]))
572           Вызывает check(InfoOuter && InfoInner)
574           Объявляет — APlayerController* OuterController = Cast<APlayerController>(InfoOuter->GetOwner());
575           Объявляет — APlayerController* InnerController = Cast<APlayerController>(InfoInner->GetOwner());
577           Вызывает checkf((OuterController != nullptr) && (InnerController != nullptr), TEXT("Controller owners must be valid in BubbleInfoArray"))
578           Вызывает checkf(OuterController == InnerController, TEXT("Owner controllers at the same indices in different BubbleInfoArray items must be equal!"))
580         Иначе
582           Вызывает check(!InfoOuter && !InfoInner)
```

<a id="sym-664825"></a>

## UMassReplicationSubsystem::NotifyEntityDestroyed

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationSubsystem.cpp, строка 592 · function

```
void UMassReplicationSubsystem::NotifyEntityDestroyed(FMassEntityHandle EntityHandle)
```

AST · строки 592–601

```
594 Перебор — for (FMassClientReplicationInfo& ClientReplicationInfo : ClientsReplicationInfo)
596   Если (FMassReplicatedAgentData* AgentDataPtr = ClientReplicationInfo.AgentsData.Find(EntityHandle))
598     Записывает в AgentDataPtr->bPendingDestruction значение true
```

<a id="sym-664826"></a>

## UMassReplicationSubsystem::AddClient

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationSubsystem.cpp, строка 604 · function

```
void UMassReplicationSubsystem::AddClient(FMassViewerHandle ViewerHandle,APlayerController & InController)
```

AST · строки 604–685

```
606 Вызывает check(World)
607 Вызывает check(MassLODSubsystem)
608 Вызывает checkf(MassLODSubsystem->IsValidViewer(ViewerHandle), TEXT("ViewerHandle must be valid"))
610 Ветка препроцессора — #if !UE_ALLOW_DEBUG_REPLICATION_BUBBLES_STANDALONE
611   Вызывает checkf(UE::Mass::Replication::HasParentNetConnection(&InController), TEXT("InController must have a parent net connection or replication will not occur!"))
614 Если (!ensureMsgf(BubbleInfoArray.Num() > 0, TEXT("BubbleInfoClass has not been set Client will not be added to UMassReplicationSubsystem!")))
616   Завершает вызов без значения
619 Если (ViewerHandle.GetIndex() >= ViewerToClientHandleArray.Num())
622   Вызывает ViewerToClientHandleArray.AddDefaulted(ViewerHandle.GetIndex() - ViewerToClientHandleArray.Num() + 1)
624 Иначе
626   Вызывает checkf(ViewerToClientHandleArray[ViewerHandle.GetIndex()].ViewerHandle.IsValid() == false, TEXT("Adding a Client without removing the previous with the same Index!"))
629 Объявляет — FActorSpawnParameters SpawnParams;
630 Записывает в SpawnParams.Owner значение &InController
632 Объявляет — const FMassClientHandle ClientHandle = ClientHandleManager.GetNextHandle();
634 Объявляет — const FViewerClientPair ViewerClientPair(ViewerHandle, ClientHandle);
636 Объявляет — FViewerClientPair& ViewerToClientHandleItem = ViewerToClientHandleArray[ViewerHandle.GetIndex()];
638 Вызывает checkf(ViewerToClientHandleItem.IsValid() == false, TEXT("Handles should have been reset when previous Viewer in this slot was removed"))
640 Записывает в ViewerToClientHandleItem значение ViewerClientPair
642 Вызывает checkf(ClientHandle.GetIndex() <= ClientToViewerHandleArray.Num(), TEXT("ClientHandle out of sync with ClientToViewerHandleArray"))
645 Если (ClientHandle.GetIndex() == ClientToViewerHandleArray.Num())
647   Вызывает ClientsReplicationInfo.AddDefaulted()
648   Вызывает ClientToViewerHandleArray.Emplace(ViewerHandle, ClientHandle)
650 Иначе
652   Вызывает checkf(ClientsReplicationInfo[ClientHandle.GetIndex()].IsEmpty(), TEXT("ClientsReplicationInfo being replaced must have been reset prior to being reused!"))
654   Объявляет — FViewerClientPair& ClientToViewerHandleItem = ClientToViewerHandleArray[ClientHandle.GetIndex()];
656   Вызывает checkf(ClientToViewerHandleItem.IsValid() == false, TEXT("Handles should have been reset when previous Client in this slot was removed"))
658   Записывает в ClientToViewerHandleItem значение ViewerClientPair
661 Объявляет — FMassClientReplicationInfo& ClientReplicationInfo = ClientsReplicationInfo[ClientHandle.GetIndex()];
662 Вызывает ClientReplicationInfo.Handles.Add(ViewerHandle)
664 Перебор — for (FMassClientBubbleInfoData& InfoData : BubbleInfoArray)
666   Объявляет — AMassClientBubbleInfoBase* ClientBubbleInfo = World->SpawnActor<AMassClientBubbleInfoBase>(InfoData.BubbleClass, SpawnParams);
667   Вызывает ClientBubbleInfo->SetClientHandle(ClientHandle)
669   Вызывает checkf(ClientHandle.GetIndex() <= InfoData.Bubbles.Num(), TEXT("ClientHandle out of sync with Bubbles"))
672   Если (ClientHandle.GetIndex() == InfoData.Bubbles.Num())
674     Вызывает InfoData.Bubbles.Push(ClientBubbleInfo)
676   Иначе
678     Объявляет — TObjectPtr<AMassClientBubbleInfoBase>& BubbleUpdate = InfoData.Bubbles[ClientHandle.GetIndex()];
679     Вызывает checkf(BubbleUpdate == nullptr, TEXT("ClientBubble being replaced must be nullptr it should have been removed first!"))
681     Записывает в BubbleUpdate значение ClientBubbleInfo
684 Вызывает DebugCheckArraysAreInSync()
```

<a id="sym-664827"></a>

## UMassReplicationSubsystem::RemoveClient

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationSubsystem.cpp, строка 687 · function

```
void UMassReplicationSubsystem::RemoveClient(FMassClientHandle ClientHandle)
```

AST · строки 687–731

```
689 Вызывает check(World)
691 Вызывает checkf(ClientHandleManager.IsValidHandle(ClientHandle), TEXT("ClientHandle must be a valid non stale handle"))
693 Вызывает checkf(ClientToViewerHandleArray.IsValidIndex(ClientHandle.GetIndex()), TEXT("ClientHandle is out of sync with ClientToViewerHandleArray!"))
694 Объявляет — FViewerClientPair& ClientToViewerHandleItem = ClientToViewerHandleArray[ClientHandle.GetIndex()];
696 Вызывает checkf(ClientToViewerHandleItem.ViewerHandle.IsValid(), TEXT("Invalid ViewerHandle! ClientHandle is out of sync with ClientToViewerHandleArray!"))
697 Вызывает checkf(ClientToViewerHandleItem.ClientHandle == ClientHandle, TEXT("ClientHandle is out of sync with ClientToViewerHandleArray!"))
700 Объявляет — FMassClientReplicationInfo& ClientReplicationInfo = ClientsReplicationInfo[ClientHandle.GetIndex()];
702 Вызывает checkf(ClientReplicationInfo.Handles.Num() > 0, TEXT("There should always be atleast one client viewer handle (the parent NetConnection)"))
704 Вызывает ClientReplicationInfo.Reset()
707 Вызывает checkf(ViewerToClientHandleArray.IsValidIndex(ClientToViewerHandleItem.ViewerHandle.GetIndex()), TEXT("ViewerHandle is out of sync with ViewerToClientHandleArray!"))
708 Объявляет — FViewerClientPair& ViewerToClientHandleItem = ViewerToClientHandleArray[ClientToViewerHandleItem.ViewerHandle.GetIndex()];
710 Вызывает checkf(ViewerToClientHandleItem == ClientToViewerHandleItem, TEXT("ClientToViewerHandleArray and ViewerToClientHandleArray out of sync!"))
712 Вызывает ViewerToClientHandleItem.Invalidate()
713 Вызывает ClientToViewerHandleItem.Invalidate()
715 Перебор — for (FMassClientBubbleInfoData& InfoData : BubbleInfoArray)
717   Вызывает checkf(InfoData.Bubbles.IsValidIndex(ClientHandle.GetIndex()), TEXT("ClientHandle is out of sync with Bubbles!"))
718   Объявляет — TObjectPtr<AMassClientBubbleInfoBase>& BubbleInfoItem = InfoData.Bubbles[ClientHandle.GetIndex()];
720   Если ((World != nullptr) && (BubbleInfoItem != nullptr))
722     Вызывает World->DestroyActor(BubbleInfoItem)
725   Записывает в BubbleInfoItem значение nullptr
728 Вызывает ClientHandleManager.RemoveHandle(ClientHandle)
730 Вызывает DebugCheckArraysAreInSync()
```

<a id="sym-664828"></a>

## UMassReplicationTrait::BuildTemplate

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationTrait.cpp, строка 15 · function

```
void UMassReplicationTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

AST · строки 15–55

```
17 Если (World.IsNetMode(NM_Standalone) && !BuildContext.IsInspectingData())
19   Завершает вызов без значения
22 Объявляет — FReplicationTemplateIDFragment& TemplateIDFragment = BuildContext.AddFragment_GetRef<FReplicationTemplateIDFragment>();
23 Записывает в TemplateIDFragment.ID значение BuildContext.GetTemplateID()
25 Вызывает BuildContext.AddFragment<FMassNetworkIDFragment>()
26 Вызывает BuildContext.AddFragment<FMassReplicatedAgentFragment>()
27 Вызывает BuildContext.AddFragment<FMassReplicationViewerInfoFragment>()
28 Вызывает BuildContext.AddFragment<FMassReplicationLODFragment>()
29 Вызывает BuildContext.AddFragment<FMassReplicationGridCellLocationFragment>()
31 Объявляет — FMassEntityManager& EntityManager = UE::Mass::Utils::GetEntityManagerChecked(World);
33 Объявляет — UMassReplicationSubsystem* ReplicationSubsystem = UWorld::GetSubsystem<UMassReplicationSubsystem>(&World);
35 Объявляет — FConstSharedStruct ParamsFragment = EntityManager.GetOrCreateConstSharedFragment(Params);
36 Вызывает BuildContext.AddConstSharedFragment(ParamsFragment)
38 Если (LIKELY(!BuildContext.IsInspectingData()))
40   Вызывает check(ReplicationSubsystem)
42   Объявляет — FMassReplicationSharedFragment ReplicationFragment(*ReplicationSubsystem, Params);
43   Если (ensureMsgf(ReplicationFragment.IsValid(), TEXT("Created FMassReplicationSharedFragment instance is not valid")))
45     Объявляет — FSharedStruct SharedFragment = EntityManager.GetOrCreateSharedFragment(*FMassReplicationSharedFragment::StaticStruct(), reinterpret_cast<uint8*>(&ReplicationFragment));
46     Вызывает BuildContext.AddSharedFragment(SharedFragment)
49 Иначе
52   Объявляет — FSharedStruct SharedFragment = EntityManager.GetOrCreateSharedFragment<FMassReplicationSharedFragment>();
53   Вызывает BuildContext.AddSharedFragment(SharedFragment)
```

<a id="sym-664829"></a>

## FMassReplicationProcessorTransformHandlerBase::AddRequirements

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationTransformHandlers.cpp, строка 11 · function

```
void FMassReplicationProcessorTransformHandlerBase::AddRequirements(FMassEntityQuery & InQuery)
```

AST · строки 11–14

```
13 Вызывает InQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadWrite)
```

<a id="sym-664830"></a>

## FMassReplicationProcessorTransformHandlerBase::CacheFragmentViews

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationTransformHandlers.cpp, строка 16 · function

```
void FMassReplicationProcessorTransformHandlerBase::CacheFragmentViews(FMassExecutionContext & ExecContext)
```

AST · строки 16–19

```
18 Записывает в TransformList значение ExecContext.GetMutableFragmentView<FTransformFragment>()
```

<a id="sym-664831"></a>

## FMassReplicationProcessorPositionYawHandler::AddEntity

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationTransformHandlers.cpp, строка 21 · function

```
void FMassReplicationProcessorPositionYawHandler::AddEntity(const int32 EntityIdx,FReplicatedAgentPositionYawData & InOutReplicatedPositionYawData) const
```

AST · строки 21–28

```
23 Объявляет — const FTransformFragment& TransformFragment = TransformList[EntityIdx];
24 Вызывает InOutReplicatedPositionYawData.SetPosition(TransformFragment.GetTransform().GetLocation())
26 Объявляет — const FRotator::FReal Yaw = FMath::DegreesToRadians(TransformFragment.GetTransform().Rotator().Yaw);
27 Вызывает InOutReplicatedPositionYawData.SetYaw(static_cast<float>(Yaw))
```

<a id="sym-664832"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/MassGameplay/Source/MassReplication/Private/MassReplicationTypes.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogMassReplication)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-664833"></a>

## IMassReplicationModule::Get

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/IMassReplicationModule.h, строка 25 · function

```
IMassReplicationModule & IMassReplicationModule::Get()
```

Границы Ctags · строки 25–28

```
27 Возвращает FModuleManager::LoadModuleChecked<IMassReplicationModule>( "MassReplication" )
```

<a id="sym-664834"></a>

## IMassReplicationModule::IsAvailable

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/IMassReplicationModule.h, строка 35 · function

```
bool IMassReplicationModule::IsAvailable()
```

AST · строки 35–38

```
37 Возвращает FModuleManager::Get().IsModuleLoaded( "MassReplication" )
```

<a id="sym-664835"></a>

## FMassFastArrayItemBase::FMassFastArrayItemBase

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandler.h, строка 49 · prototype

```
FMassFastArrayItemBase::FMassFastArrayItemBase()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-664836"></a>

## FMassFastArrayItemBase::FMassFastArrayItemBase

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandler.h, строка 50 · function

```
FMassFastArrayItemBase::FMassFastArrayItemBase(FMassReplicatedAgentHandle InHandle)
```

AST · строки 50–52

```
51 Инициализирует — : Handle(InHandle)
52 Пустое тело функции.
```

<a id="sym-664837"></a>

## FMassFastArrayItemBase::GetHandle

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandler.h, строка 54 · function

```
FMassReplicatedAgentHandle FMassFastArrayItemBase::GetHandle() const
```

AST · строки 54–54

```
54 Возвращает Handle
```

<a id="sym-664838"></a>

## FMassAgentLookupData::FMassAgentLookupData

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandler.h, строка 65 · function

```
FMassAgentLookupData::FMassAgentLookupData(FMassEntityHandle InEntity,FMassNetworkID InNetID,int32 InAgentsIdx)
```

AST · строки 65–69

```
66 Инициализирует — : Entity(InEntity) , NetID(InNetID) , AgentsIdx(InAgentsIdx)
69 Пустое тело функции.
```

<a id="sym-664839"></a>

## FMassAgentLookupData::Invalidate

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandler.h, строка 71 · function

```
void FMassAgentLookupData::Invalidate()
```

AST · строки 71–76

```
73 Записывает в Entity значение FMassEntityHandle()
74 Вызывает NetID.Invalidate()
75 Записывает в AgentsIdx значение INDEX_NONE
```

<a id="sym-664840"></a>

## FMassAgentLookupData::IsValid

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandler.h, строка 78 · function

```
bool FMassAgentLookupData::IsValid() const
```

AST · строки 78–81

```
80 Возвращает Entity.IsSet() && NetID.IsValid() && (AgentsIdx >= 0)
```

<a id="sym-664841"></a>

## FMassAgentRemoveData::FMassAgentRemoveData

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandler.h, строка 94 · prototype

```
FMassAgentRemoveData::FMassAgentRemoveData()
```

Явное объявление · строки 94–94

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-664842"></a>

## FMassAgentRemoveData::FMassAgentRemoveData

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandler.h, строка 95 · function

```
FMassAgentRemoveData::FMassAgentRemoveData(double InTimeLastRemoved)
```

AST · строки 95–97

```
96 Инициализирует — : TimeLastRemoved(InTimeLastRemoved)
97 Пустое тело функции.
```

<a id="sym-664843"></a>

## TClientBubbleHandlerBase::Initialize

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandler.h, строка 117 · prototype

```
void TClientBubbleHandlerBase::Initialize(TArray<AgentArrayItem> & InAgents,FMassClientBubbleSerializerBase & InSerializer)
```

[Разбор связанной реализации](symbols-0665.md#sym-664870)

Комментарий исходника

```
This must be called from outside before InitializeForWorld() is called. Its called from agent specific bubble implementations
```

<a id="sym-664844"></a>

## TClientBubbleHandlerBase::InitializeForWorld

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandler.h, строка 119 · prototype

```
void TClientBubbleHandlerBase::InitializeForWorld(UWorld & InWorld)
```

[Разбор связанной реализации](symbols-0665.md#sym-664871)

<a id="sym-664845"></a>

## TClientBubbleHandlerBase::GetWorld

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandler.h, строка 120 · prototype

```
UWorld * TClientBubbleHandlerBase::GetWorld() const
```

[Разбор связанной реализации](symbols-0665.md#sym-664872)

<a id="sym-664846"></a>

## TClientBubbleHandlerBase::AddAgent

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandler.h, строка 123 · prototype

```
FMassReplicatedAgentHandle TClientBubbleHandlerBase::AddAgent(FMassEntityHandle Entity,typename AgentArrayItem::FReplicatedAgentType & Agent)
```

[Разбор связанной реализации](symbols-0665.md#sym-664873)

<a id="sym-664847"></a>

## TClientBubbleHandlerBase::RemoveAgent

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandler.h, строка 125 · prototype

```
bool TClientBubbleHandlerBase::RemoveAgent(FMassNetworkID NetID)
```

[Разбор связанной реализации](symbols-0665.md#sym-664874)

<a id="sym-664848"></a>

## TClientBubbleHandlerBase::RemoveAgent

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandler.h, строка 126 · prototype

```
bool TClientBubbleHandlerBase::RemoveAgent(FMassReplicatedAgentHandle AgentHandle)
```

[Разбор связанной реализации](symbols-0665.md#sym-664875)

<a id="sym-664849"></a>

## TClientBubbleHandlerBase::RemoveAgentChecked

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandler.h, строка 127 · prototype

```
void TClientBubbleHandlerBase::RemoveAgentChecked(FMassReplicatedAgentHandle AgentHandle)
```

[Разбор связанной реализации](symbols-0665.md#sym-664876)

<a id="sym-664850"></a>

## TClientBubbleHandlerBase::MarkItemDirty

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandler.h, строка 128 · prototype

```
void TClientBubbleHandlerBase::MarkItemDirty(FFastArraySerializerItem & Item) const
```

[Разбор связанной реализации](symbols-0665.md#sym-664877)

<a id="sym-664851"></a>

## TClientBubbleHandlerBase::GetAgentItem

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandler.h, строка 129 · prototype

```
AgentArrayItem & TClientBubbleHandlerBase::GetAgentItem(const FMassReplicatedAgentHandle Handle) const
```

[Разбор связанной реализации](symbols-0665.md#sym-664879)

<a id="sym-664852"></a>

## TClientBubbleHandlerBase::GetAgent

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandler.h, строка 132 · prototype

```
const typename AgentArrayItem::FReplicatedAgentType * TClientBubbleHandlerBase::GetAgent(FMassReplicatedAgentHandle Handle) const
```

[Разбор связанной реализации](symbols-0665.md#sym-664880)

Комментарий исходника

```
Gets an agent safely
```

<a id="sym-664853"></a>

## TClientBubbleHandlerBase::GetAgentChecked

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandler.h, строка 135 · prototype

```
const typename AgentArrayItem::FReplicatedAgentType & TClientBubbleHandlerBase::GetAgentChecked(FMassReplicatedAgentHandle Handle) const
```

[Разбор связанной реализации](symbols-0665.md#sym-664881)

Комментарий исходника

```
Faster version to get an agent that performs check()s for debugging
```

<a id="sym-664854"></a>

## TClientBubbleHandlerBase::GetAgents

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandler.h, строка 136 · function

```
const TArray<AgentArrayItem> & TClientBubbleHandlerBase::GetAgents() const
```

Границы Ctags · строки 136–136

```
136 Возвращает *Agents
```

<a id="sym-664855"></a>

## TClientBubbleHandlerBase::SetBubbleData

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandler.h, строка 139 · function

```
void TClientBubbleHandlerBase::SetBubbleData(const FMassReplicatedAgentHandle Handle,const TReplicatedDataType & NewData)
```

AST · строки 139–153

```
141 Объявляет — AgentArrayItem& Item = GetAgentItem(Handle);
143 Вызывает checkf(Item.Agent.GetNetID().IsValid(), TEXT("Data should not be updated on Items that have an Invalid ID! First Add the Agent!"))
146 Объявляет — TReplicatedDataType& OldData = Item.Agent.template GetReplicatedData<TReplicatedDataType>();
148 Если (UE::Mass::Replication::CheckIsDirty(OldData, NewData))
150   Записывает в OldData значение NewData
151   Вызывает MarkItemDirty(Item)
```

<a id="sym-664856"></a>

## TClientBubbleHandlerBase::PreReplicatedRemove

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandler.h, строка 160 · prototype

```
void TClientBubbleHandlerBase::PreReplicatedRemove(const TArrayView<int32> RemovedIndices,int32 FinalSize)
```

[Разбор связанной реализации](symbols-0665.md#sym-664883)

<a id="sym-664857"></a>

## TClientBubbleHandlerBase::PostReplicatedAddHelper

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandler.h, строка 179 · prototype

```
void TClientBubbleHandlerBase::PostReplicatedAddHelper(const TArrayView<int32> AddedIndices,TEventHandlers & EventHandlers)
```

[Разбор связанной реализации](symbols-0665.md#sym-664884)

Комментарий исходника

```
Called from TClientBubbleHandlerBase derived classes in PostReplicatedAd()
```

<a id="sym-664858"></a>

## TClientBubbleHandlerBase::PostReplicatedAddHelper

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandler.h, строка 181 · prototype

```
void TClientBubbleHandlerBase::PostReplicatedAddHelper(const TArrayView<int32> AddedIndices,FAddRequirementsForSpawnQueryFunction AddRequirementsForSpawnQuery,FCacheFragmentViewsForSpawnQueryFunction CacheFragmentViewsForSpawnQuery,FSetSpawnedEntityDataFunction SetSpawnedEntityData,FSetModifiedEntityDataFunction SetModifiedEntityData)
```

[Разбор связанной реализации](symbols-0665.md#sym-664885)

<a id="sym-664859"></a>

## TClientBubbleHandlerBase::PostReplicatedAddEntitiesHelper

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandler.h, строка 186 · prototype

```
void TClientBubbleHandlerBase::PostReplicatedAddEntitiesHelper(const TArrayView<int32> AddedIndices,TEventHandlers & EventHandlers)
```

[Разбор связанной реализации](symbols-0665.md#sym-664886)

Комментарий исходника

```
used by PostReplicatedAddHelper
```

<a id="sym-664860"></a>

## TClientBubbleHandlerBase::PostReplicatedAddEntitiesHelper

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandler.h, строка 188 · prototype

```
void TClientBubbleHandlerBase::PostReplicatedAddEntitiesHelper(const TArrayView<int32> AddedIndices,FAddRequirementsForSpawnQueryFunction AddRequirementsForSpawnQuery,FCacheFragmentViewsForSpawnQueryFunction CacheFragmentViewsForSpawnQuery,FSetSpawnedEntityDataFunction SetSpawnedEntityData)
```

[Разбор связанной реализации](symbols-0665.md#sym-664888)

<a id="sym-664861"></a>

## TClientBubbleHandlerBase::PostReplicatedChangeHelper

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandler.h, строка 193 · prototype

```
void TClientBubbleHandlerBase::PostReplicatedChangeHelper(const TArrayView<int32> ChangedIndices,FSetModifiedEntityDataFunction SetModifiedEntityData)
```

[Разбор связанной реализации](symbols-0665.md#sym-664889)

Комментарий исходника

```
Called from TClientBubbleHandlerBase derived classes in PostReplicatedChange()
```

<a id="sym-664862"></a>

## TClientBubbleHandlerBase::PostReplicatedChangeHelper

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandler.h, строка 197 · prototype

```
requires (!UE::Mass::Replication::TIsCallable<TEventHandlers>)void TClientBubbleHandlerBase::PostReplicatedChangeHelper(const TArrayView<int32> ChangedIndices,TEventHandlers & HandlersPack)
```

[Разбор связанной реализации](symbols-0665.md#sym-664890)

<a id="sym-664863"></a>

## TClientBubbleHandlerBase::RemoveAgentImpl

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandler.h, строка 201 · prototype

```
void TClientBubbleHandlerBase::RemoveAgentImpl(FMassReplicatedAgentHandle Handle)
```

[Разбор связанной реализации](symbols-0665.md#sym-664878)

<a id="sym-664864"></a>

## TClientBubbleHandlerBase::SetClientHandle

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandler.h, строка 204 · prototype

```
void TClientBubbleHandlerBase::SetClientHandle(FMassClientHandle InClientHandle)
```

[Разбор связанной реализации](symbols-0665.md#sym-664891)

<a id="sym-664865"></a>

## TClientBubbleHandlerBase::Reset

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandler.h, строка 206 · prototype

```
void TClientBubbleHandlerBase::Reset()
```

[Разбор связанной реализации](symbols-0665.md#sym-664892)

<a id="sym-664866"></a>

## TClientBubbleHandlerBase::Tick

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandler.h, строка 207 · prototype

```
void TClientBubbleHandlerBase::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0665.md#sym-664893)

<a id="sym-664867"></a>

## TClientBubbleHandlerBase::UpdateAgentsToRemove

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandler.h, строка 209 · prototype

```
void TClientBubbleHandlerBase::UpdateAgentsToRemove()
```

[Разбор связанной реализации](symbols-0665.md#sym-664882)

<a id="sym-664868"></a>

## TClientBubbleHandlerBase::DebugValidateBubbleOnClient

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandler.h, строка 211 · prototype

```
void TClientBubbleHandlerBase::DebugValidateBubbleOnClient()
```

[Разбор связанной реализации](symbols-0665.md#sym-664894)

<a id="sym-664869"></a>

## TClientBubbleHandlerBase::DebugValidateBubbleOnServer

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandler.h, строка 212 · prototype

```
void TClientBubbleHandlerBase::DebugValidateBubbleOnServer()
```

[Разбор связанной реализации](symbols-0665.md#sym-664895)

<a id="sym-664870"></a>

## TClientBubbleHandlerBase::Initialize

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandler.h, строка 243 · function

```
void TClientBubbleHandlerBase::Initialize(TArray<AgentArrayItem> & InAgents,FMassClientBubbleSerializerBase & InSerializer)
```

AST · строки 243–248

```
245 Записывает в Agents значение &InAgents
246 Записывает в Serializer значение &InSerializer
247 Вызывает Serializer->SetClientHandler(*this)
```

<a id="sym-664871"></a>

## TClientBubbleHandlerBase::InitializeForWorld

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandler.h, строка 251 · function

```
void TClientBubbleHandlerBase::InitializeForWorld(UWorld & InWorld)
```

AST · строки 251–257

```
253 Вызывает checkf(Agents, TEXT("Agents not set up. Call Initialize() before InitializeForWorld() gets called"))
254 Вызывает checkf(Serializer, TEXT("Serializer not set up. Call Initialize() before InitializeForWorld() gets called"))
256 Вызывает Serializer->InitializeForWorld(InWorld)
```

<a id="sym-664872"></a>

## TClientBubbleHandlerBase::GetWorld

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandler.h, строка 260 · function

```
UWorld * TClientBubbleHandlerBase::GetWorld() const
```

Возвращает результат Serializer->GetWorld без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–263

```
262 Возвращает Serializer->GetWorld()
```

<a id="sym-664873"></a>

## TClientBubbleHandlerBase::AddAgent

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandler.h, строка 267 · function

```
FMassReplicatedAgentHandle TClientBubbleHandlerBase::AddAgent(FMassEntityHandle Entity,typename AgentArrayItem::FReplicatedAgentType & Agent)
```

AST · строки 267–295

```
269 Вызывает checkf(Agent.GetNetID().IsValid(), TEXT("Agent.NetID must be valid!"))
270 Вызывает checkf(NetworkIDToAgentHandleMap.Find(Agent.GetNetID()) == nullptr, TEXT("Only add agents once"))
272 Объявляет — FMassReplicatedAgentHandle AgentHandle = AgentHandleManager.GetNextHandle();
274 Вызывает checkf(AgentHandle.GetIndex() <= AgentLookupArray.Num(), TEXT("AgentHandle is out of sync with the AgentLookupArray Array!"))
276 Объявляет — const int32 Idx = AgentHandle.GetIndex();
278 Если (Idx == AgentLookupArray.Num())
280   Вызывает AgentLookupArray.Emplace(Entity, Agent.GetNetID(), (*Agents).Num())
282 Иначе
284   Вызывает checkf(AgentLookupArray[Idx].IsValid() == false, TEXT("Agent being replaced must be Invalid (should have been removed first)!"))
286   Записывает в AgentLookupArray[Idx] значение FMassAgentLookupData(Entity, Agent.GetNetID(), (*Agents).Num())
289 Объявляет — AgentArrayItem& Item = (*Agents).Emplace_GetRef(Agent, AgentHandle);
290 Вызывает Serializer->MarkItemDirty(Item)
292 Вызывает NetworkIDToAgentHandleMap.Add(Agent.GetNetID(), AgentHandle)
294 Возвращает AgentHandle
```

<a id="sym-664874"></a>

## TClientBubbleHandlerBase::RemoveAgent

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandler.h, строка 298 · function

```
bool TClientBubbleHandlerBase::RemoveAgent(FMassNetworkID NetID)
```

AST · строки 298–303

```
300 Объявляет — const FMassReplicatedAgentHandle* const AgentHandle = NetworkIDToAgentHandleMap.Find(NetID);
302 Возвращает (AgentHandle != nullptr) ? RemoveAgent(*AgentHandle) : false
```

<a id="sym-664875"></a>

## TClientBubbleHandlerBase::RemoveAgent

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandler.h, строка 306 · function

```
bool TClientBubbleHandlerBase::RemoveAgent(FMassReplicatedAgentHandle AgentHandle)
```

AST · строки 306–317

```
308 Объявляет — bool bRemoved = false;
310 Если (ensureMsgf(AgentHandleManager.IsValidHandle(AgentHandle), TEXT("FMassReplicatedAgentHandle should be Valid")))
312   Записывает в bRemoved значение true
313   Вызывает RemoveAgentImpl(AgentHandle)
316 Возвращает bRemoved
```

<a id="sym-664876"></a>

## TClientBubbleHandlerBase::RemoveAgentChecked

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandler.h, строка 320 · function

```
void TClientBubbleHandlerBase::RemoveAgentChecked(FMassReplicatedAgentHandle Handle)
```

AST · строки 320–324

```
322 Вызывает checkf(AgentHandleManager.IsValidHandle(Handle), TEXT("FMassReplicatedAgentHandle must be Valid"))
323 Вызывает RemoveAgentImpl(Handle)
```

<a id="sym-664877"></a>

## TClientBubbleHandlerBase::MarkItemDirty

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandler.h, строка 327 · function

```
void TClientBubbleHandlerBase::MarkItemDirty(FFastArraySerializerItem & Item) const
```

Передаёт управление Serializer->MarkItemDirty с аргументами Item. Сам вызов записан как отдельная инструкция.

AST · строки 327–330

```
329 Вызывает Serializer->MarkItemDirty(Item)
```

<a id="sym-664878"></a>

## TClientBubbleHandlerBase::RemoveAgentImpl

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandler.h, строка 333 · function

```
void TClientBubbleHandlerBase::RemoveAgentImpl(FMassReplicatedAgentHandle Handle)
```

AST · строки 333–358

```
335 Объявляет — FMassAgentLookupData& LookUpData = AgentLookupArray[Handle.GetIndex()];
336 Объявляет — const bool bDidSwap = LookUpData.AgentsIdx < ((*Agents).Num() - 1);
338 Вызывает (*Agents).RemoveAtSwap(LookUpData.AgentsIdx, EAllowShrinking::No)
340 Вызывает Serializer->MarkArrayDirty()
342 Вызывает verifyf(NetworkIDToAgentHandleMap.Remove(LookUpData.NetID) == 1, TEXT("Failed to find 1 matching NetID in NetworkIDToAgentHandleMap"))
344 Если (bDidSwap)
347   Объявляет — const FMassReplicatedAgentHandle HandleSwap = (*Agents)[LookUpData.AgentsIdx].GetHandle();
348   Вызывает checkf(AgentHandleManager.IsValidHandle(HandleSwap), TEXT("Handle of the Agent we RemoveAtSwap with must be valid as its in the Agents array"))
350   Объявляет — FMassAgentLookupData& LookUpDataSwap = AgentLookupArray[HandleSwap.GetIndex()];
351   Записывает в LookUpDataSwap.AgentsIdx значение LookUpData.AgentsIdx
352   Вызывает checkf(LookUpDataSwap.NetID.IsValid(), TEXT("NetID of item we are swaping with must be valid as its in the Agents array"))
355 Вызывает AgentHandleManager.RemoveHandle(Handle)
357 Вызывает LookUpData.Invalidate()
```

<a id="sym-664879"></a>

## TClientBubbleHandlerBase::GetAgentItem

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandler.h, строка 361 · function

```
AgentArrayItem & TClientBubbleHandlerBase::GetAgentItem(const FMassReplicatedAgentHandle Handle) const
```

Границы Ctags · строки 361–368

```
363 Вызывает check(AgentHandleManager.IsValidHandle(Handle))
365 Объявляет — const int32 AgentsIdx = AgentLookupArray[Handle.GetIndex()].AgentsIdx;
367 Возвращает (*Agents)[AgentsIdx]
```

<a id="sym-664880"></a>

## TClientBubbleHandlerBase::GetAgent

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandler.h, строка 371 · function

```
const typename AgentArrayItem::FReplicatedAgentType * TClientBubbleHandlerBase::GetAgent(FMassReplicatedAgentHandle Handle) const
```

AST · строки 371–380

```
373 Если (AgentHandleManager.IsValidHandle(Handle))
375   Объявляет — const FMassAgentLookupData& LookUpData = AgentLookupArray[Handle.GetIndex()];
377   Возвращает &((*Agents)[LookUpData.AgentsIdx].Agent)
379 Возвращает nullptr
```

<a id="sym-664881"></a>

## TClientBubbleHandlerBase::GetAgentChecked

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandler.h, строка 383 · function

```
const typename AgentArrayItem::FReplicatedAgentType & TClientBubbleHandlerBase::GetAgentChecked(FMassReplicatedAgentHandle Handle) const
```

Границы Ctags · строки 383–389

```
385 Вызывает check(AgentHandleManager.IsValidHandle(Handle))
387 Объявляет — const FMassAgentLookupData& LookUpData = AgentLookupArray[Handle.GetIndex()];
388 Возвращает (*Agents)[LookUpData.AgentsIdx].Agent
```

<a id="sym-664882"></a>

## TClientBubbleHandlerBase::UpdateAgentsToRemove

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandler.h, строка 393 · function

```
void TClientBubbleHandlerBase::UpdateAgentsToRemove()
```

AST · строки 393–422

```
395 Ветка препроцессора — #if UE_REPLICATION_COMPILE_CLIENT_CODE
396   Вызывает QUICK_SCOPE_CYCLE_COUNTER(MassProcessor_Replication_CalculateClientReplication)
398   Вызывает check(Serializer->GetWorld())
400   Объявляет — UMassReplicationSubsystem* ReplicationSubsystem = Serializer->GetReplicationSubsystem();
401   Вызывает check(ReplicationSubsystem)
403   Объявляет — const double TimeRemove = Serializer->GetWorld()->GetRealTimeSeconds() - UE::Mass::Replication::AgentRemoveInterval;
407   Цикл — for (TMap<FMassNetworkID, FMassAgentRemoveData>::TIterator Iter = AgentsRemoveDataMap.CreateIterator(); Iter; ++Iter)
409     Объявляет — const FMassAgentRemoveData& RemoveData = (*Iter).Value;
413     Если (RemoveData.TimeLastRemoved < TimeRemove)
415       Объявляет — const FMassNetworkID NetID = (*Iter).Key;
417       Вызывает ReplicationSubsystem->RemoveFromEntityInfoMap(NetID)
418       Вызывает Iter.RemoveCurrent()
```

<a id="sym-664883"></a>

## TClientBubbleHandlerBase::PreReplicatedRemove

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandler.h, строка 426 · function

```
void TClientBubbleHandlerBase::PreReplicatedRemove(const TArrayView<int32> RemovedIndices,int32 FinalSize)
```

AST · строки 426–457

```
428 Объявляет — TArray<FMassEntityHandle> EntitiesToDestroy;
430 Объявляет — UWorld* World = Serializer->GetWorld();
431 Вызывает check(World)
433 Объявляет — UMassSpawnerSubsystem* SpawnerSubsystem = Serializer->GetSpawnerSubsystem();
434 Вызывает check(SpawnerSubsystem)
436 Объявляет — UMassReplicationSubsystem* ReplicationSubsystem = Serializer->GetReplicationSubsystem();
437 Вызывает check(ReplicationSubsystem)
439 Перебор — for (int32 Idx : RemovedIndices)
441   Объявляет — const AgentArrayItem& RemovedItem = (*Agents)[Idx];
443   Объявляет — FMassEntityHandle Entity = ReplicationSubsystem->ResetEntityIfValid(RemovedItem.Agent.GetNetID(), RemovedItem.ReplicationID);
447   Если (Entity.IsSet())
449     Вызывает EntitiesToDestroy.Add(Entity)
451     Вызывает check(AgentsRemoveDataMap.Find(RemovedItem.Agent.GetNetID()) == nullptr)
452     Вызывает AgentsRemoveDataMap.Add(RemovedItem.Agent.GetNetID(), FMassAgentRemoveData(World->GetRealTimeSeconds()))
456 Вызывает SpawnerSubsystem->DestroyEntities(EntitiesToDestroy)
```

<a id="sym-664884"></a>

## TClientBubbleHandlerBase::PostReplicatedAddHelper

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandler.h, строка 463 · function

```
void TClientBubbleHandlerBase::PostReplicatedAddHelper(const TArrayView<int32> AddedIndices,TEventHandlers & EventHandlers)
```

AST · строки 463–533

```
465 Объявляет — FMassEntityManager& EntityManager = Serializer->GetEntityManagerChecked();
467 Объявляет — UMassReplicationSubsystem* ReplicationSubsystem = Serializer->GetReplicationSubsystem();
468 Вызывает check(ReplicationSubsystem)
470 Объявляет — TMap<FMassNetworkID, int32> AgentsToAddMap;
471 Вызывает AgentsToAddMap.Reserve(AddedIndices.Num())
473 Объявляет — TArray<int32> AgentsToAddArray;
474 Вызывает AgentsToAddArray.Reserve(AddedIndices.Num())
476 Объявляет — const FMassReplicationEntityInfo* EntityInfo;
478 Перебор — for (int32 Idx : AddedIndices)
480   Объявляет — const AgentArrayItem& AddedItem = (*Agents)[Idx];
482   Выбор ветви — switch (ReplicationSubsystem->FindAndUpdateOrAddMassEntityInfo(AddedItem.Agent.GetNetID(), AddedItem.ReplicationID, EntityInfo))
484     Ветка UMassReplicationSubsystem::EFindOrAddMassEntityInfo::FoundOlderReplicationID
486       Вызывает AgentsRemoveDataMap.Remove(AddedItem.Agent.GetNetID())
489       Если (EntityInfo->Entity.IsSet())
491         Объявляет — FMassEntityView EntityView(EntityManager, EntityInfo->Entity);
493         Вызывает EventHandlers.SetModifiedEntityData(EntityView, AddedItem.Agent)
495       Иначе
497         Объявляет — const int32* IdxInAgentsToAddArray = AgentsToAddMap.Find(AddedItem.Agent.GetNetID());
500         Если (IdxInAgentsToAddArray)
503           Записывает в AgentsToAddArray[*IdxInAgentsToAddArray] значение Idx
505         Иначе
507           Объявляет — const int32 IdxAdd = AgentsToAddArray.Add(Idx);
508           Вызывает AgentsToAddMap.Add(AddedItem.Agent.GetNetID(), IdxAdd)
512       Выходит из ближайшего цикла или switch — break;
514     Ветка UMassReplicationSubsystem::EFindOrAddMassEntityInfo::Added
516       Вызывает check(AgentsToAddMap.Find(AddedItem.Agent.GetNetID()) == nullptr)
518       Объявляет — const int32 IdxAdd = AgentsToAddArray.Add(Idx);
519       Вызывает AgentsToAddMap.Add(AddedItem.Agent.GetNetID(), IdxAdd)
521       Выходит из ближайшего цикла или switch — break;
523     Ветка UMassReplicationSubsystem::EFindOrAddMassEntityInfo::FoundNewerReplicationID
524       Выходит из ближайшего цикла или switch — break;
526     Ветка default
527       Вызывает checkf(false, TEXT("Unhandled EFindOrAddMassEntityInfo type"))
528       Выходит из ближайшего цикла или switch — break;
532 Вызывает PostReplicatedAddEntitiesHelper(AgentsToAddArray, EventHandlers)
```

<a id="sym-664885"></a>

## TClientBubbleHandlerBase::PostReplicatedAddHelper

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandler.h, строка 536 · function

```
void TClientBubbleHandlerBase::PostReplicatedAddHelper(const TArrayView<int32> AddedIndices,FAddRequirementsForSpawnQueryFunction AddRequirementsForSpawnQuery,FCacheFragmentViewsForSpawnQueryFunction CacheFragmentViewsForSpawnQuery,FSetSpawnedEntityDataFunction SetSpawnedEntityData,FSetModifiedEntityDataFunction SetModifiedEntityData)
```

AST · строки 536–556

```
539 Операция — struct FEventHandlers : UE::Mass::Replication::TCachedSpawnQuery<FEventHandlers> { using UE::Mass::Replication::TCachedSpawnQuery<FEventHandlers>::GetSpawnQuery; FAddRequirementsForSpawnQueryFunction AddRequirementsForSpawnQuery; FCacheFragmentViewsForSpawnQueryFunction CacheFragmentViewsForSpawnQuery; FSetSpawnedEntityDataFunction SetSpawnedEntityData; FSetModifiedEntityDataFunction SetModifiedEntityData; }
548 Объявляет — FEventHandlers EventHandlers = { .AddRequirementsForSpawnQuery = AddRequirementsForSpawnQuery, .CacheFragmentViewsForSpawnQuery = CacheFragmentViewsForSpawnQuery, .SetSpawnedEntityData = SetSpawnedEntityData, .SetModifiedEntityData = SetModifiedEntityData };
555 Вызывает PostReplicatedAddHelper(AddedIndices, EventHandlers)
```

<a id="sym-664886"></a>

## TClientBubbleHandlerBase::PostReplicatedAddEntitiesHelper

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandler.h, строка 560 · function

```
void TClientBubbleHandlerBase::PostReplicatedAddEntitiesHelper(const TArrayView<int32> AddedIndices,TEventHandlers & EventHandlers)
```

AST · строки 560–632

```
562 Вызывает check(Serializer)
564 Объявляет — FMassEntityManager& EntityManager = Serializer->GetEntityManagerChecked();
566 Объявляет — UMassSpawnerSubsystem* SpawnerSubsystem = Serializer->GetSpawnerSubsystem();
567 Вызывает check(SpawnerSubsystem)
569 Объявляет — UMassReplicationSubsystem* ReplicationSubsystem = Serializer->GetReplicationSubsystem();
570 Вызывает check(ReplicationSubsystem)
572 Объявляет — TMap<FMassEntityTemplateID, TArray<typename AgentArrayItem::FReplicatedAgentType*>> AgentsSpawnMap;
575 Перебор — for (int32 Idx : AddedIndices)
577   Объявляет — typename AgentArrayItem::FReplicatedAgentType& Agent = (*Agents)[Idx].Agent;
579   Объявляет — TArray<typename AgentArrayItem::FReplicatedAgentType*>& AgentsArray = AgentsSpawnMap.FindOrAdd(Agent.GetTemplateID());
580   Вызывает AgentsArray.Add(&Agent)
583 Объявляет — FMassExecutionContext ExecContext(EntityManager);
584 Объявляет — FMassEntityQuery& Query = EventHandlers.GetSpawnQuery(EntityManager.AsShared());
587 Перебор — for (const TPair<FMassEntityTemplateID, TArray<typename AgentArrayItem::FReplicatedAgentType*>>& Item : AgentsSpawnMap)
589   Объявляет — const FMassEntityTemplateID& TemplateID = Item.Key;
590   Объявляет — const TArray <typename AgentArrayItem::FReplicatedAgentType*>& AgentsSpawn = Item.Value;
592   Объявляет — TArray<FMassEntityHandle> Entities;
594   Вызывает SpawnerSubsystem->SpawnEntities(TemplateID, AgentsSpawn.Num(), FStructView(), TSubclassOf<UMassProcessor>(), Entities)
601   Объявляет — TArray<FMassArchetypeEntityCollection> EntityCollections;
602   Вызывает UE::Mass::Utils::CreateEntityCollections(EntityManager, Entities, FMassArchetypeEntityCollection::NoDuplicates, EntityCollections)
606   Объявляет — int32 AgentsSpawnIdx = 0;
608   Вызывает Query.ForEachEntityChunkInCollections(EntityCollections, ExecContext , [&AgentsSpawn, &AgentsSpawnIdx, this, ReplicationSubsystem, &ExecContext, &EventHandlers](FMassExecutionContext& Context) { EventHandlers.CacheFragmentViewsForSpawnQuery(Context); const TArrayView<FMassNetworkIDFragment> NetworkIDList = Context.GetMutableFragmentView<FMassNetworkIDFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { const typename AgentArrayItem::FReplicatedAgentType& AgentSpawn = *AgentsSpawn[AgentsSpawnIdx]; const FMassEntityHandle Entity = Context.GetEntity(EntityIt); FMassNetworkIDFragment& NetIDFragment = NetworkIDList[EntityIt]; NetIDFragment.NetID = AgentSpawn.GetNetID(); ReplicationSubsystem->SetEntity(NetIDFragment.NetID, Entity); FMassEntityView EntityView(Context.GetEntityManagerChecked(), Entity); EventHandlers.SetSpawnedEntityData(EntityView, AgentSpawn, EntityIt); ++AgentsSpawnIdx; } })
```

<a id="sym-664887"></a>

## TClientBubbleHandlerBase::PostReplicatedAddEntitiesHelper::__anona7552ffa0102

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandler.h, строка 610 · function

```
TClientBubbleHandlerBase::PostReplicatedAddEntitiesHelper::__anona7552ffa0102(FMassExecutionContext& Context)
```

Лямбда AST · строки 610–630

```
609 Захват лямбды — [&AgentsSpawn, &AgentsSpawnIdx, this, ReplicationSubsystem, &ExecContext, &EventHandlers]
611 Вызывает EventHandlers.CacheFragmentViewsForSpawnQuery(Context)
613 Объявляет — const TArrayView<FMassNetworkIDFragment> NetworkIDList = Context.GetMutableFragmentView<FMassNetworkIDFragment>();
615 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
617   Объявляет — const typename AgentArrayItem::FReplicatedAgentType& AgentSpawn = *AgentsSpawn[AgentsSpawnIdx];
618   Объявляет — const FMassEntityHandle Entity = Context.GetEntity(EntityIt);
620   Объявляет — FMassNetworkIDFragment& NetIDFragment = NetworkIDList[EntityIt];
622   Записывает в NetIDFragment.NetID значение AgentSpawn.GetNetID()
623   Вызывает ReplicationSubsystem->SetEntity(NetIDFragment.NetID, Entity)
625   Объявляет — FMassEntityView EntityView(Context.GetEntityManagerChecked(), Entity);
626   Вызывает EventHandlers.SetSpawnedEntityData(EntityView, AgentSpawn, EntityIt)
628   Операция — ++AgentsSpawnIdx
```

<a id="sym-664888"></a>

## TClientBubbleHandlerBase::PostReplicatedAddEntitiesHelper

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandler.h, строка 635 · function

```
void TClientBubbleHandlerBase::PostReplicatedAddEntitiesHelper(const TArrayView<int32> AddedIndices,FAddRequirementsForSpawnQueryFunction AddRequirementsForSpawnQuery,FCacheFragmentViewsForSpawnQueryFunction CacheFragmentViewsForSpawnQuery,FSetSpawnedEntityDataFunction SetSpawnedEntityData)
```

AST · строки 635–653

```
638 Операция — struct FEventHandlers : UE::Mass::Replication::TCachedSpawnQuery<FEventHandlers> { using UE::Mass::Replication::TCachedSpawnQuery<FEventHandlers>::GetSpawnQuery; FAddRequirementsForSpawnQueryFunction AddRequirementsForSpawnQuery; FCacheFragmentViewsForSpawnQueryFunction CacheFragmentViewsForSpawnQuery; FSetSpawnedEntityDataFunction SetSpawnedEntityData; }
646 Объявляет — FEventHandlers EventHandlers = { .AddRequirementsForSpawnQuery = AddRequirementsForSpawnQuery, .CacheFragmentViewsForSpawnQuery = CacheFragmentViewsForSpawnQuery, .SetSpawnedEntityData = SetSpawnedEntityData };
652 Вызывает PostReplicatedAddEntitiesHelper(AddedIndices, EventHandlers)
```

<a id="sym-664889"></a>

## TClientBubbleHandlerBase::PostReplicatedChangeHelper

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandler.h, строка 658 · function

```
void TClientBubbleHandlerBase::PostReplicatedChangeHelper(const TArrayView<int32> ChangedIndices,FSetModifiedEntityDataFunction SetModifiedEntityData)
```

AST · строки 658–682

```
660 Объявляет — FMassEntityManager& EntityManager = Serializer->GetEntityManagerChecked();
662 Объявляет — UMassReplicationSubsystem* ReplicationSubsystem = Serializer->GetReplicationSubsystem();
663 Вызывает check(ReplicationSubsystem)
666 Перебор — for (int32 Idx : ChangedIndices)
668   Объявляет — const AgentArrayItem& ChangedItem = (*Agents)[Idx];
670   Объявляет — const FMassReplicationEntityInfo* EntityInfo = ReplicationSubsystem->FindMassEntityInfo(ChangedItem.Agent.GetNetID());
672   Вызывает checkf(EntityInfo, TEXT("EntityInfo must be valid if the Agent has already been added (which it must have been to get PostReplicatedChange"))
673   Вызывает checkf(EntityInfo->ReplicationID >= ChangedItem.ReplicationID, TEXT("ReplicationID out of sync, this should never happen!"))
676   Если (ensure(EntityInfo->ReplicationID == ChangedItem.ReplicationID))
678     Объявляет — FMassEntityView EntityView(EntityManager, EntityInfo->Entity);
679     Вызывает SetModifiedEntityData(EntityView, ChangedItem.Agent)
```

<a id="sym-664890"></a>

## TClientBubbleHandlerBase::PostReplicatedChangeHelper

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandler.h, строка 687 · function

```
requires (!UE::Mass::Replication::TIsCallable<TEventHandlers>)void TClientBubbleHandlerBase::PostReplicatedChangeHelper(const TArrayView<int32> ChangedIndices,TEventHandlers & HandlersPack)
```

AST · строки 687–711

```
689 Объявляет — FMassEntityManager& EntityManager = Serializer->GetEntityManagerChecked();
691 Объявляет — UMassReplicationSubsystem* ReplicationSubsystem = Serializer->GetReplicationSubsystem();
692 Вызывает check(ReplicationSubsystem)
695 Перебор — for (int32 Idx : ChangedIndices)
697   Объявляет — const AgentArrayItem& ChangedItem = (*Agents)[Idx];
699   Объявляет — const FMassReplicationEntityInfo* EntityInfo = ReplicationSubsystem->FindMassEntityInfo(ChangedItem.Agent.GetNetID());
701   Вызывает checkf(EntityInfo, TEXT("EntityInfo must be valid if the Agent has already been added (which it must have been to get PostReplicatedChange"))
702   Вызывает checkf(EntityInfo->ReplicationID >= ChangedItem.ReplicationID, TEXT("ReplicationID out of sync, this should never happen!"))
705   Если (ensure(EntityInfo->ReplicationID == ChangedItem.ReplicationID))
707     Объявляет — FMassEntityView EntityView(EntityManager, EntityInfo->Entity);
708     Вызывает HandlersPack.SetModifiedEntityData(EntityView, ChangedItem.Agent)
```

<a id="sym-664891"></a>

## TClientBubbleHandlerBase::SetClientHandle

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandler.h, строка 715 · function

```
void TClientBubbleHandlerBase::SetClientHandle(FMassClientHandle InClientHandle)
```

Выполняет присваивание ClientHandle из InClientHandle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 715–718

```
717 Записывает в ClientHandle значение InClientHandle
```

<a id="sym-664892"></a>

## TClientBubbleHandlerBase::Reset

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandler.h, строка 721 · function

```
void TClientBubbleHandlerBase::Reset()
```

AST · строки 721–730

```
723 Вызывает (*Agents).Reset()
725 Ветка препроцессора — #if UE_REPLICATION_COMPILE_SERVER_CODE
726   Вызывает AgentHandleManager.Reset()
727   Вызывает NetworkIDToAgentHandleMap.Reset()
728   Вызывает AgentLookupArray.Reset()
```

<a id="sym-664893"></a>

## TClientBubbleHandlerBase::Tick

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandler.h, строка 733 · function

```
void TClientBubbleHandlerBase::Tick(float DeltaTime)
```

AST · строки 733–750

```
735 Объявляет — UWorld* World = Serializer->GetWorld();
736 Вызывает check(World)
738 Объявляет — const ENetMode NetMode = World->GetNetMode();
740 Если (NetMode != NM_Client)
742   Вызывает DebugValidateBubbleOnServer()
744 Иначе
746   Вызывает DebugValidateBubbleOnClient()
748   Вызывает UpdateAgentsToRemove()
```

<a id="sym-664894"></a>

## TClientBubbleHandlerBase::DebugValidateBubbleOnClient

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandler.h, строка 753 · function

```
void TClientBubbleHandlerBase::DebugValidateBubbleOnClient()
```

AST · строки 753–810

```
755 Ветка препроцессора — #if UE_ALLOW_DEBUG_REPLICATION
756   Объявляет — const FMassEntityManager& EntityManager = Serializer->GetEntityManagerChecked();
758   Объявляет — UMassReplicationSubsystem* ReplicationSubsystem = Serializer->GetReplicationSubsystem();
759   Вызывает check(ReplicationSubsystem)
761   Цикл — for (int32 Idx = 0; Idx < (*Agents).Num(); ++Idx)
763     Объявляет — const AgentArrayItem& Item = (*Agents)[Idx];
764     Объявляет — const typename AgentArrayItem::FReplicatedAgentType& Agent = Item.Agent;
766     Вызывает check(Agent.GetTemplateID().IsValid())
767     Вызывает check(Agent.GetNetID().IsValid())
769     Объявляет — const FMassReplicationEntityInfo* EntityInfo = ReplicationSubsystem->FindMassEntityInfo(Agent.GetNetID());
770     Вызывает checkf(EntityInfo, TEXT("There should always be an EntityInfoMap entry for Agents that are in the Agents array!"))
772     Если (EntityInfo)
774       Если (EntityInfo->ReplicationID == Item.ReplicationID)
776         Объявляет — const bool bIsEntityValid = EntityManager.IsEntityValid(EntityInfo->Entity);
777         Вызывает checkf(bIsEntityValid, TEXT("Must be valid entity if at latest ReplciationID"))
779         Если (bIsEntityValid)
781           Объявляет — const FMassNetworkIDFragment& FragmentNetID = EntityManager.GetFragmentDataChecked<FMassNetworkIDFragment>(EntityInfo->Entity);
783           Вызывает checkf(FragmentNetID.NetID == Agent.GetNetID(), TEXT("Fragment and Agent NetID do not match!"))
789   Ветка препроцессора — #if UE_ALLOW_DEBUG_SLOW_REPLICATION
790     Объявляет — const TMap<FMassNetworkID, FMassReplicationEntityInfo>& EntityInfoMap = ReplicationSubsystem->GetEntityInfoMap();
792     Цикл — for (TMap<FMassNetworkID, FMassReplicationEntityInfo>::TConstIterator Iter = EntityInfoMap.CreateConstIterator(); Iter; ++Iter)
794       Если (Iter->Value.Entity.IsSet())
796         Вызывает checkf(AgentsRemoveDataMap.Find(Iter->Key) == nullptr, TEXT("If Entity.IsSet() we should not have an entry in AgentsRemoveDataMap!"))
800     Цикл — for (TMap<FMassNetworkID, FMassAgentRemoveData>::TIterator Iter = AgentsRemoveDataMap.CreateIterator(); Iter; ++Iter)
802       Объявляет — const FMassReplicationEntityInfo* EntityInfo = EntityInfoMap.Find(Iter->Key);
803       Вызывает check(EntityInfo)
805       Вызывает checkf(EntityInfo->Entity.IsSet() == false, TEXT("AgentsRemoveDataMap NetIDs in EntityInfoMap should be !Entity.IsSet()"))
```

<a id="sym-664895"></a>

## TClientBubbleHandlerBase::DebugValidateBubbleOnServer

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandler.h, строка 813 · function

```
void TClientBubbleHandlerBase::DebugValidateBubbleOnServer()
```

AST · строки 813–854

```
815 Ветка препроцессора — #if UE_ALLOW_DEBUG_REPLICATION
816   Объявляет — using namespace UE::Mass::Replication;
818   Объявляет — const FMassEntityManager& EntityManager = Serializer->GetEntityManagerChecked();
820   Цикл — for (int32 OuterIdx = 0; OuterIdx < (*Agents).Num(); ++OuterIdx)
822     Объявляет — const AgentArrayItem& OuterItem = (*Agents)[OuterIdx];
825     Если (OuterItem.Agent.GetNetID().IsValid())
827       Цикл — for (int32 InnerIdx = OuterIdx + 1; InnerIdx < (*Agents).Num(); ++InnerIdx)
829         Объявляет — const AgentArrayItem& InnerItem = (*Agents)[InnerIdx];
831         Вызывает checkf(InnerItem.Agent.GetNetID() != OuterItem.Agent.GetNetID(), TEXT("Repeated NetIDs in the server Agents array"))
834     Вызывает checkf(OuterItem.Agent.GetTemplateID().IsValid(), TEXT("Server Agent with Invalid TemplateID"))
835     Вызывает checkf(AgentHandleManager.IsValidHandle(OuterItem.GetHandle()), TEXT("Server Agent with Invalid Handle"))
836     Вызывает checkf(OuterItem.Agent.GetNetID().IsValid(), TEXT("Server Agent with Invalid NetID"))
838     Объявляет — const FMassAgentLookupData& LookupData = AgentLookupArray[OuterItem.GetHandle().GetIndex()];
840     Вызывает checkf(LookupData.AgentsIdx == OuterIdx, TEXT("Agent index must match lookup data!"))
841     Вызывает checkf(EntityManager.IsEntityValid(LookupData.Entity), TEXT("Must be valid entity"))
843     Объявляет — const FMassNetworkIDFragment& FragmentNetID = EntityManager.GetFragmentDataChecked<FMassNetworkIDFragment>(LookupData.Entity);
845     Вызывает checkf(FragmentNetID.NetID == OuterItem.Agent.GetNetID(), TEXT("Fragment and Agent NetID do not match!"))
846     Вызывает checkf(LookupData.NetID == OuterItem.Agent.GetNetID(), TEXT("LookupData and Agent NetID do not match!"))
848     Объявляет — const FReplicationTemplateIDFragment& FragmentTemplateID = EntityManager.GetFragmentDataChecked<FReplicationTemplateIDFragment>(LookupData.Entity);
849     Вызывает checkf(FragmentTemplateID.ID == OuterItem.Agent.GetTemplateID(), TEXT("Agent TemplateID different to Fragment!"))
852   Вызывает checkf(AgentHandleManager.CalcNumUsedHandles() == (*Agents).Num(), TEXT("Num used Agent handles must be the same as the size of the agents array!"))
```

<a id="sym-664896"></a>

## IClientBubbleHandlerInterface::~IClientBubbleHandlerInterface

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandlerInterface.h, строка 19 · prototype

```
IClientBubbleHandlerInterface::~IClientBubbleHandlerInterface()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-664897"></a>

## IClientBubbleHandlerInterface::InitializeForWorld

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandlerInterface.h, строка 21 · prototype

```
void IClientBubbleHandlerInterface::InitializeForWorld(UWorld & InWorld)
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-664898"></a>

## IClientBubbleHandlerInterface::PreReplicatedRemove

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandlerInterface.h, строка 25 · prototype

```
void IClientBubbleHandlerInterface::PreReplicatedRemove(const TArrayView<int32> RemovedIndices,int32 FinalSize)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-664899"></a>

## IClientBubbleHandlerInterface::PostReplicatedAdd

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandlerInterface.h, строка 26 · prototype

```
void IClientBubbleHandlerInterface::PostReplicatedAdd(const TArrayView<int32> AddedIndices,int32 FinalSize)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-664900"></a>

## IClientBubbleHandlerInterface::PostReplicatedChange

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandlerInterface.h, строка 27 · prototype

```
void IClientBubbleHandlerInterface::PostReplicatedChange(const TArrayView<int32> ChangedIndices,int32 FinalSize)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-664901"></a>

## IClientBubbleHandlerInterface::Reset

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandlerInterface.h, строка 30 · prototype

```
void IClientBubbleHandlerInterface::Reset()
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-664902"></a>

## IClientBubbleHandlerInterface::UpdateAgentsToRemove

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandlerInterface.h, строка 31 · prototype

```
void IClientBubbleHandlerInterface::UpdateAgentsToRemove()
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-664903"></a>

## IClientBubbleHandlerInterface::Tick

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandlerInterface.h, строка 33 · prototype

```
void IClientBubbleHandlerInterface::Tick(float DeltaTime)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-664904"></a>

## IClientBubbleHandlerInterface::SetClientHandle

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandlerInterface.h, строка 34 · prototype

```
void IClientBubbleHandlerInterface::SetClientHandle(FMassClientHandle InClientHandle)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-664905"></a>

## IClientBubbleHandlerInterface::DebugValidateBubbleOnServer

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandlerInterface.h, строка 36 · prototype

```
void IClientBubbleHandlerInterface::DebugValidateBubbleOnServer()
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-664906"></a>

## IClientBubbleHandlerInterface::DebugValidateBubbleOnClient

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleHandlerInterface.h, строка 37 · prototype

```
void IClientBubbleHandlerInterface::DebugValidateBubbleOnClient()
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-664907"></a>

## AMassClientBubbleInfoBase::AMassClientBubbleInfoBase

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleInfoBase.h, строка 21 · prototype

```
UE_API AMassClientBubbleInfoBase::AMassClientBubbleInfoBase(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0665.md#sym-664744)

<a id="sym-664908"></a>

## AMassClientBubbleInfoBase::SetClientHandle

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleInfoBase.h, строка 23 · prototype

```
UE_API void AMassClientBubbleInfoBase::SetClientHandle(FMassClientHandle InClientHandle)
```

[Разбор связанной реализации](symbols-0665.md#sym-664745)

<a id="sym-664909"></a>

## AMassClientBubbleInfoBase::PostInitProperties

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleInfoBase.h, строка 26 · prototype

```
UE_API void AMassClientBubbleInfoBase::PostInitProperties()
```

[Разбор связанной реализации](symbols-0665.md#sym-664746)

<a id="sym-664910"></a>

## AMassClientBubbleInfoBase::InitializeForWorld

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleInfoBase.h, строка 29 · prototype

```
UE_API void AMassClientBubbleInfoBase::InitializeForWorld(UWorld & World)
```

[Разбор связанной реализации](symbols-0665.md#sym-664748)

Комментарий исходника

```
Called either on PostWorldInit() or PostInitProperties()
```

<a id="sym-664911"></a>

## AMassClientBubbleInfoBase::BeginPlay

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleInfoBase.h, строка 31 · prototype

```
UE_API void AMassClientBubbleInfoBase::BeginPlay()
```

[Разбор связанной реализации](symbols-0665.md#sym-664749)

<a id="sym-664912"></a>

## AMassClientBubbleInfoBase::EndPlay

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleInfoBase.h, строка 32 · prototype

```
UE_API void AMassClientBubbleInfoBase::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0665.md#sym-664750)

<a id="sym-664913"></a>

## AMassClientBubbleInfoBase::Tick

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleInfoBase.h, строка 33 · prototype

```
UE_API void AMassClientBubbleInfoBase::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0665.md#sym-664751)

<a id="sym-664914"></a>

## AMassClientBubbleInfoBase::OnPostWorldInit

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleInfoBase.h, строка 36 · prototype

```
void AMassClientBubbleInfoBase::OnPostWorldInit(UWorld * World,const UWorld::InitializationValues)
```

[Разбор связанной реализации](symbols-0665.md#sym-664747)

<a id="sym-664915"></a>

## FMassClientBubbleSerializerBase::PreReplicatedRemove

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleSerializerBase.h, строка 30 · prototype

```
UE_API void FMassClientBubbleSerializerBase::PreReplicatedRemove(const TArrayView<int32> RemovedIndices,int32 FinalSize) const
```

[Разбор связанной реализации](symbols-0665.md#sym-664754)

<a id="sym-664916"></a>

## FMassClientBubbleSerializerBase::PostReplicatedAdd

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleSerializerBase.h, строка 31 · prototype

```
UE_API void FMassClientBubbleSerializerBase::PostReplicatedAdd(const TArrayView<int32> AddedIndices,int32 FinalSize) const
```

[Разбор связанной реализации](symbols-0665.md#sym-664755)

<a id="sym-664917"></a>

## FMassClientBubbleSerializerBase::PostReplicatedChange

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleSerializerBase.h, строка 32 · prototype

```
UE_API void FMassClientBubbleSerializerBase::PostReplicatedChange(const TArrayView<int32> ChangedIndices,int32 FinalSize) const
```

[Разбор связанной реализации](symbols-0665.md#sym-664756)

<a id="sym-664918"></a>

## FMassClientBubbleSerializerBase::InitializeForWorld

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleSerializerBase.h, строка 35 · prototype

```
UE_API void FMassClientBubbleSerializerBase::InitializeForWorld(UWorld & InWorld)
```

[Разбор связанной реализации](symbols-0665.md#sym-664753)

<a id="sym-664919"></a>

## FMassClientBubbleSerializerBase::GetWorld

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleSerializerBase.h, строка 37 · function

```
UWorld * FMassClientBubbleSerializerBase::GetWorld() const
```

AST · строки 37–37

```
37 Возвращает World
```

<a id="sym-664920"></a>

## FMassClientBubbleSerializerBase::GetSpawnerSubsystem

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleSerializerBase.h, строка 38 · function

```
UMassSpawnerSubsystem * FMassClientBubbleSerializerBase::GetSpawnerSubsystem() const
```

AST · строки 38–38

```
38 Возвращает SpawnerSubsystem
```

<a id="sym-664921"></a>

## FMassClientBubbleSerializerBase::GetReplicationSubsystem

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleSerializerBase.h, строка 39 · function

```
UMassReplicationSubsystem * FMassClientBubbleSerializerBase::GetReplicationSubsystem() const
```

AST · строки 39–39

```
39 Возвращает ReplicationSubsystem
```

<a id="sym-664922"></a>

## FMassClientBubbleSerializerBase::GetEntityManagerChecked

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleSerializerBase.h, строка 40 · function

```
FMassEntityManager & FMassClientBubbleSerializerBase::GetEntityManagerChecked() const
```

Границы Ctags · строки 40–40

```
40 Вызывает check(EntityManager)
40 Возвращает *EntityManager.Get()
```

<a id="sym-664923"></a>

## FMassClientBubbleSerializerBase::SetClientHandler

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleSerializerBase.h, строка 42 · function

```
void FMassClientBubbleSerializerBase::SetClientHandler(IClientBubbleHandlerInterface & InClientHandler)
```

AST · строки 42–42

```
42 Записывает в ClientHandler значение &InClientHandler
```

<a id="sym-664924"></a>

## FMassClientBubbleSerializerBase::GetClientHandler

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleSerializerBase.h, строка 43 · function

```
IClientBubbleHandlerInterface * FMassClientBubbleSerializerBase::GetClientHandler() const
```

AST · строки 43–43

```
43 Возвращает ClientHandler
```

<a id="sym-664925"></a>

## FMassClientBubbleSerializerBase::ShutDown

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassClientBubbleSerializerBase.h, строка 45 · prototype

```
UE_API void FMassClientBubbleSerializerBase::ShutDown()
```

[Разбор связанной реализации](symbols-0665.md#sym-664752)

<a id="sym-664926"></a>

## UMassNetworkIDFragmentInitializer::UMassNetworkIDFragmentInitializer

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationFragments.h, строка 80 · prototype

```
UE_API UMassNetworkIDFragmentInitializer::UMassNetworkIDFragmentInitializer()
```

[Разбор связанной реализации](symbols-0665.md#sym-664757)

<a id="sym-664927"></a>

## UMassNetworkIDFragmentInitializer::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationFragments.h, строка 83 · prototype

```
UE_API void UMassNetworkIDFragmentInitializer::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0665.md#sym-664758)

<a id="sym-664928"></a>

## UMassNetworkIDFragmentInitializer::Execute

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationFragments.h, строка 84 · prototype

```
UE_API void UMassNetworkIDFragmentInitializer::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0665.md#sym-664759)

<a id="sym-664929"></a>

## FMassReplicationParameters::FMassReplicationParameters

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationFragments.h, строка 94 · prototype

```
FMassReplicationParameters::FMassReplicationParameters()
```

[Разбор связанной реализации](symbols-0665.md#sym-664761)

<a id="sym-664930"></a>

## FMassReplicationSharedFragment::FMassReplicationSharedFragment

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationFragments.h, строка 129 · prototype

```
FMassReplicationSharedFragment::FMassReplicationSharedFragment()
```

Явное объявление · строки 129–129

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-664931"></a>

## FMassReplicationSharedFragment::FMassReplicationSharedFragment

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationFragments.h, строка 130 · prototype

```
FMassReplicationSharedFragment::FMassReplicationSharedFragment(UMassReplicationSubsystem & ReplicationSubsystem,const FMassReplicationParameters & Params)
```

[Разбор связанной реализации](symbols-0665.md#sym-664762)

<a id="sym-664932"></a>

## FMassReplicationSharedFragment::IsValid

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationFragments.h, строка 152 · function

```
bool FMassReplicationSharedFragment::IsValid() const
```

AST · строки 152–155

```
154 Возвращает BubbleInfoClassHandle.IsValid() && CachedReplicator
```

<a id="sym-664933"></a>

## FMassReplicationSharedFragment::GetTypedClientBubbleInfoChecked

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationFragments.h, строка 158 · function

```
T & FMassReplicationSharedFragment::GetTypedClientBubbleInfoChecked(FMassClientHandle Handle)
```

Границы Ctags · строки 158–167

```
160 Вызывает checkSlow(BubbleInfos.IsValidIndex(Handle.GetIndex()))
162 Объявляет — AMassClientBubbleInfoBase* BubbleInfo = BubbleInfos[Handle.GetIndex()];
164 Вызывает checkSlow(BubbleInfo && Cast<T>(BubbleInfo) != nullptr)
166 Возвращает *static_cast<T*>(BubbleInfo)
```

<a id="sym-664934"></a>

## UMassReplicationGridProcessor::UMassReplicationGridProcessor

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationGridProcessor.h, строка 21 · prototype

```
UE_API UMassReplicationGridProcessor::UMassReplicationGridProcessor()
```

[Разбор связанной реализации](symbols-0665.md#sym-664763)

<a id="sym-664935"></a>

## UMassReplicationGridProcessor::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationGridProcessor.h, строка 24 · prototype

```
UE_API void UMassReplicationGridProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0665.md#sym-664764)

<a id="sym-664936"></a>

## UMassReplicationGridProcessor::Execute

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationGridProcessor.h, строка 25 · prototype

```
UE_API void UMassReplicationGridProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0665.md#sym-664765)

<a id="sym-664937"></a>

## UMassReplicationGridRemoverProcessor::UMassReplicationGridRemoverProcessor

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationGridProcessor.h, строка 39 · prototype

```
UMassReplicationGridRemoverProcessor::UMassReplicationGridRemoverProcessor()
```

[Разбор связанной реализации](symbols-0665.md#sym-664769)

<a id="sym-664938"></a>

## UMassReplicationGridRemoverProcessor::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationGridProcessor.h, строка 42 · prototype

```
UE_API void UMassReplicationGridRemoverProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0665.md#sym-664770)

<a id="sym-664939"></a>

## UMassReplicationGridRemoverProcessor::Execute

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationGridProcessor.h, строка 43 · prototype

```
UE_API void UMassReplicationGridRemoverProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0665.md#sym-664771)

<a id="sym-664940"></a>

## UMassReplicationProcessor::UMassReplicationProcessor

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationProcessor.h, строка 32 · prototype

```
UMassReplicationProcessor::UMassReplicationProcessor()
```

[Разбор связанной реализации](symbols-0665.md#sym-664777)

<a id="sym-664941"></a>

## UMassReplicationProcessor::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationProcessor.h, строка 35 · prototype

```
void UMassReplicationProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0665.md#sym-664778)

<a id="sym-664942"></a>

## UMassReplicationProcessor::InitializeInternal

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationProcessor.h, строка 36 · prototype

```
void UMassReplicationProcessor::InitializeInternal(UObject & Owner,const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0665.md#sym-664780)

<a id="sym-664943"></a>

## UMassReplicationProcessor::Execute

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationProcessor.h, строка 37 · prototype

```
void UMassReplicationProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0665.md#sym-664784)

<a id="sym-664944"></a>

## UMassReplicationProcessor::PrepareExecution

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationProcessor.h, строка 39 · prototype

```
void UMassReplicationProcessor::PrepareExecution(FMassEntityManager & EntityManager)
```

[Разбор связанной реализации](symbols-0665.md#sym-664781)

<a id="sym-664945"></a>

## UMassReplicationEntityDestructionObserver::UMassReplicationEntityDestructionObserver

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationProcessor.h, строка 59 · prototype

```
UMassReplicationEntityDestructionObserver::UMassReplicationEntityDestructionObserver()
```

[Разбор связанной реализации](symbols-0665.md#sym-664797)

<a id="sym-664946"></a>

## UMassReplicationEntityDestructionObserver::ConfigureQueries

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationProcessor.h, строка 62 · prototype

```
void UMassReplicationEntityDestructionObserver::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0665.md#sym-664798)

<a id="sym-664947"></a>

## UMassReplicationEntityDestructionObserver::Execute

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationProcessor.h, строка 63 · prototype

```
void UMassReplicationEntityDestructionObserver::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0665.md#sym-664799)

<a id="sym-664948"></a>

## FMassReplicationContext::FMassReplicationContext

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationProcessor.h, строка 70 · function

```
FMassReplicationContext::FMassReplicationContext(UWorld & InWorld,const UMassLODSubsystem & InLODSubsystem,UMassReplicationSubsystem & InReplicationSubsystem)
```

AST · строки 70–74

```
71 Инициализирует — : World(InWorld) , LODSubsystem(InLODSubsystem) , ReplicationSubsystem(InReplicationSubsystem)
74 Пустое тело функции.
```

<a id="sym-664949"></a>

## UMassReplicatorBase::AddRequirements

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationProcessor.h, строка 91 · prototype

```
void UMassReplicatorBase::AddRequirements(FMassEntityQuery & EntityQuery)
```

Явное объявление · строки 91–91

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-664950"></a>

## UMassReplicatorBase::ProcessClientReplication

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationProcessor.h, строка 97 · prototype

```
void UMassReplicatorBase::ProcessClientReplication(FMassExecutionContext & Context,FMassReplicationContext & ReplicationContext)
```

Явное объявление · строки 97–97

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-664951"></a>

## UMassReplicatorBase::CalculateClientReplication

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationProcessor.h, строка 105 · prototype

```
void UMassReplicatorBase::CalculateClientReplication(FMassExecutionContext & Context,FMassReplicationContext & ReplicationContext,CacheViewsCallback && CacheViews,AddEntityCallback && AddEntity,ModifyEntityCallback && ModifyEntity,RemoveEntityCallback && RemoveEntity)
```

[Разбор связанной реализации](symbols-0665.md#sym-664952)

Комментарий исходника

```
Implemented as straight template callbacks as when profiled this was faster than TFunctionRef. Its probably easier to pass Lamdas in to these
 but Functors can also be used as well as TFunctionRefs etc. Its also fairly straight forward to call member functions via some Lamda glue code
```

<a id="sym-664952"></a>

## UMassReplicatorBase::CalculateClientReplication

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationProcessor.h, строка 109 · function

```
void UMassReplicatorBase::CalculateClientReplication(FMassExecutionContext & Context,FMassReplicationContext & ReplicationContext,CacheViewsCallback && CacheViews,AddEntityCallback && AddEntity,ModifyEntityCallback && ModifyEntity,RemoveEntityCallback && RemoveEntity)
```

AST · строки 109–193

```
112 Ветка препроцессора — #if UE_REPLICATION_COMPILE_SERVER_CODE
113   Объявляет — TConstArrayView<FMassNetworkIDFragment> NetworkIDList = Context.GetFragmentView<FMassNetworkIDFragment>();
114   Объявляет — TArrayView<FMassReplicationLODFragment> ViewerLODList = Context.GetMutableFragmentView<FMassReplicationLODFragment>();
115   Объявляет — TArrayView<FMassReplicatedAgentFragment> ReplicatedAgentList = Context.GetMutableFragmentView<FMassReplicatedAgentFragment>();
116   Объявляет — TConstArrayView<FReplicationTemplateIDFragment> TemplateIDList = Context.GetFragmentView<FReplicationTemplateIDFragment>();
117   Объявляет — FMassReplicationSharedFragment& RepSharedFragment = Context.GetMutableSharedFragment<FMassReplicationSharedFragment>();
119   Вызывает CacheViews(Context)
121   Объявляет — const double Time = ReplicationContext.World.GetRealTimeSeconds();
122   Объявляет — const FMassClientHandle& ClientHandle = RepSharedFragment.CurrentClientHandle;
123   Вызывает check(ClientHandle.IsValid())
124   Вызывает checkSlow(RepSharedFragment.BubbleInfos[ClientHandle.GetIndex()] != nullptr)
126   Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
128     Объявляет — FMassReplicatedAgentFragment& AgentFragment = ReplicatedAgentList[EntityIt];
129     Объявляет — FMassReplicatedAgentData& AgentData = AgentFragment.AgentData;
131     Объявляет — const EMassLOD::Type LOD = ViewerLODList[EntityIt].LOD;
132     Если (LOD < EMassLOD::Off)
134       Записывает в AgentData.LOD значение LOD
137       Если (!AgentData.Handle.IsValid())
139         Объявляет — typename AgentArrayItem::FReplicatedAgentType ReplicatedAgent;
141         Объявляет — const FMassNetworkIDFragment& NetIDFragment = NetworkIDList[EntityIt];
142         Объявляет — const FReplicationTemplateIDFragment& TemplateIDFragment = TemplateIDList[EntityIt];
144         Вызывает ReplicatedAgent.SetNetID(NetIDFragment.NetID)
145         Вызывает ReplicatedAgent.SetTemplateID(TemplateIDFragment.ID)
147         Записывает в AgentData.Handle значение AddEntity(Context, EntityIt, ReplicatedAgent, ClientHandle)
149         Записывает в AgentData.LastUpdateTime значение Time
151       Иначе
153         Вызывает ModifyEntity(Context, EntityIt, LOD, Time, AgentData.Handle, ClientHandle)
156     Иначе
159       Если (AgentData.Handle.IsValid())
161         Если (std::is_invocable_v<RemoveEntityCallback, FMassExecutionContext&, FMassEntityHandle, FMassReplicatedAgentHandle, FMassClientHandle>)
163           Вызывает RemoveEntity(Context, Context.GetEntity(EntityIt), AgentData.Handle, ClientHandle)
165         Иначе
167           Вызывает RemoveEntity(Context, AgentData.Handle, ClientHandle)
169         Вызывает AgentData.Invalidate()
175   Объявляет — FMassClientReplicationInfo& ClientReplicationInfo = ReplicationContext.ReplicationSubsystem.GetMutableClientReplicationInfoChecked(ClientHandle);
176   Цикл — for (FMassReplicationAgentDataMap::TIterator It = ClientReplicationInfo.AgentsData.CreateIterator(); It; ++It)
178     Объявляет — FMassReplicatedAgentData& AgentData = It.Value();
179     Если (AgentData.Handle.IsValid() && AgentData.bPendingDestruction)
181       Если (std::is_invocable_v<RemoveEntityCallback, FMassExecutionContext&, FMassEntityHandle, FMassReplicatedAgentHandle, FMassClientHandle>)
183         Вызывает RemoveEntity(Context, It.Key(), AgentData.Handle, ClientHandle)
185       Иначе
187         Вызывает RemoveEntity(Context, AgentData.Handle, ClientHandle)
189       Вызывает AgentData.Invalidate()
```

<a id="sym-664953"></a>

## UMassReplicationSettings::Get

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationSettings.h, строка 14 · function

```
const UMassReplicationSettings * UMassReplicationSettings::Get()
```

AST · строки 14–17

```
16 Возвращает GetDefault<UMassReplicationSettings>()
```

<a id="sym-664954"></a>

## UMassReplicationSettings::GetReplicationGridCellSize

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationSettings.h, строка 19 · function

```
float UMassReplicationSettings::GetReplicationGridCellSize() const
```

AST · строки 19–22

```
21 Возвращает ReplicationGridCellSize
```

<a id="sym-664955"></a>

## FMassClientReplicationInfo::Reset

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationSubsystem.h, строка 22 · function

```
void FMassClientReplicationInfo::Reset()
```

AST · строки 22–27

```
24 Вызывает Handles.Reset()
25 Вызывает HandledEntities.Reset()
26 Вызывает AgentsData.Reset()
```

<a id="sym-664956"></a>

## FMassClientReplicationInfo::IsEmpty

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationSubsystem.h, строка 30 · function

```
bool FMassClientReplicationInfo::IsEmpty() const
```

AST · строки 30–33

```
32 Возвращает (Handles.Num() == 0) && (HandledEntities.Num() == 0) && (AgentsData.Num() == 0)
```

<a id="sym-664957"></a>

## FViewerClientPair::FViewerClientPair

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationSubsystem.h, строка 48 · prototype

```
FViewerClientPair::FViewerClientPair()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-664958"></a>

## FViewerClientPair::FViewerClientPair

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationSubsystem.h, строка 50 · function

```
FViewerClientPair::FViewerClientPair(FMassViewerHandle InViewerHandle,FMassClientHandle InClientHandle)
```

AST · строки 50–53

```
51 Инициализирует — : ViewerHandle(InViewerHandle) , ClientHandle(InClientHandle)
53 Пустое тело функции.
```

<a id="sym-664959"></a>

## FViewerClientPair::operator ==

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationSubsystem.h, строка 55 · function

```
bool FViewerClientPair::operator ==(FViewerClientPair Other) const
```

AST · строки 55–55

```
55 Возвращает ViewerHandle == Other.ViewerHandle && ClientHandle == Other.ClientHandle
```

<a id="sym-664960"></a>

## FViewerClientPair::IsValid

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationSubsystem.h, строка 57 · function

```
bool FViewerClientPair::IsValid() const
```

AST · строки 57–57

```
57 Возвращает ViewerHandle.IsValid() && ClientHandle.IsValid()
```

<a id="sym-664961"></a>

## FViewerClientPair::Invalidate

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationSubsystem.h, строка 58 · function

```
void FViewerClientPair::Invalidate()
```

AST · строки 58–58

```
58 Вызывает ViewerHandle.Invalidate()
58 Вызывает ClientHandle.Invalidate()
```

<a id="sym-664962"></a>

## FMassClientBubbleInfoData::FMassClientBubbleInfoData

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationSubsystem.h, строка 69 · prototype

```
FMassClientBubbleInfoData::FMassClientBubbleInfoData()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-664963"></a>

## FMassClientBubbleInfoData::FMassClientBubbleInfoData

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationSubsystem.h, строка 71 · function

```
FMassClientBubbleInfoData::FMassClientBubbleInfoData(TSubclassOf<AMassClientBubbleInfoBase> InBubbleClass)
```

AST · строки 71–73

```
72 Инициализирует — : BubbleClass(InBubbleClass)
73 Пустое тело функции.
```

<a id="sym-664964"></a>

## UE::MassReplication::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationSubsystem.h, строка 85 · prototype

```
UE::MassReplication::DECLARE_MULTICAST_DELEGATE_TwoParams(FMassAgentDelegate,FMassNetworkID,FMassEntityHandle)
```

Явное объявление · строки 85–85

```
Объявляет многоадресный делегат. Аргументы объявления — (FMassAgentDelegate,FMassNetworkID,FMassEntityHandle). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-664965"></a>

## UMassReplicationSubsystem::UMassReplicationSubsystem

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationSubsystem.h, строка 102 · prototype

```
UE_API UMassReplicationSubsystem::UMassReplicationSubsystem()
```

[Разбор связанной реализации](symbols-0665.md#sym-664803)

<a id="sym-664966"></a>

## UMassReplicationSubsystem::IsBubbleClassHandleValid

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationSubsystem.h, строка 111 · function

```
bool UMassReplicationSubsystem::IsBubbleClassHandleValid(FMassBubbleInfoClassHandle Handle) const
```

AST · строки 111–114

```
113 Возвращает BubbleInfoArray.IsValidIndex(Handle.GetIndex())
```

<a id="sym-664967"></a>

## UMassReplicationSubsystem::GetNetIDFromHandle

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationSubsystem.h, строка 117 · prototype

```
UE_API FMassNetworkID UMassReplicationSubsystem::GetNetIDFromHandle(const FMassEntityHandle Handle) const
```

[Разбор связанной реализации](symbols-0665.md#sym-664804)

Комментарий исходника

```
Retrieve network id from Mass handle.
```

<a id="sym-664968"></a>

## UMassReplicationSubsystem::GetNextAvailableMassNetID

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationSubsystem.h, строка 119 · function

```
FMassNetworkID UMassReplicationSubsystem::GetNextAvailableMassNetID()
```

Возвращает результат FMassNetworkID с аргументами ++CurrentNetMassCounter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–119

```
119 Возвращает FMassNetworkID(++CurrentNetMassCounter)
```

<a id="sym-664969"></a>

## UMassReplicationSubsystem::GetClientReplicationHandles

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationSubsystem.h, строка 121 · function

```
const TArray<FMassClientHandle> & UMassReplicationSubsystem::GetClientReplicationHandles() const
```

Возвращает результат ClientHandleManager.GetHandles без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 121–121

```
121 Возвращает ClientHandleManager.GetHandles()
```

<a id="sym-664970"></a>

## UMassReplicationSubsystem::IsValidClientHandle

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationSubsystem.h, строка 123 · function

```
bool UMassReplicationSubsystem::IsValidClientHandle(FMassClientHandle ClientHandle) const
```

Возвращает результат ClientHandleManager.IsValidHandle с аргументами ClientHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает ClientHandleManager.IsValidHandle(ClientHandle)
```

<a id="sym-664971"></a>

## UMassReplicationSubsystem::GetClientBubble

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationSubsystem.h, строка 129 · function

```
AMassClientBubbleInfoBase * UMassReplicationSubsystem::GetClientBubble(FMassBubbleInfoClassHandle BubbleClassHandle,FMassClientHandle ClientHandle) const
```

AST · строки 129–139

```
131 Объявляет — AMassClientBubbleInfoBase* ClientBubble = nullptr;
133 Если (IsBubbleClassHandleValid(BubbleClassHandle) && ClientHandleManager.IsValidHandle(ClientHandle))
135   Записывает в ClientBubble значение BubbleInfoArray[BubbleClassHandle.GetIndex()].Bubbles[ClientHandle.GetIndex()]
136   Вызывает check(ClientBubble)
138 Возвращает ClientBubble
```

<a id="sym-664972"></a>

## UMassReplicationSubsystem::GetClientBubbleChecked

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationSubsystem.h, строка 142 · function

```
AMassClientBubbleInfoBase * UMassReplicationSubsystem::GetClientBubbleChecked(FMassBubbleInfoClassHandle BubbleClassHandle,FMassClientHandle ClientHandle) const
```

AST · строки 142–150

```
144 Вызывает check(IsBubbleClassHandleValid(BubbleClassHandle))
145 Вызывает check(ClientHandleManager.IsValidHandle(ClientHandle))
146 Объявляет — AMassClientBubbleInfoBase* ClientBubble = BubbleInfoArray[BubbleClassHandle.GetIndex()].Bubbles[ClientHandle.GetIndex()];
148 Вызывает check(ClientBubble)
149 Возвращает ClientBubble
```

<a id="sym-664973"></a>

## UMassReplicationSubsystem::GetTypedClientBubble

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationSubsystem.h, строка 154 · function

```
TType * UMassReplicationSubsystem::GetTypedClientBubble(FMassBubbleInfoClassHandle BubbleClassHandle,FMassClientHandle ClientHandle) const
```

AST · строки 154–157

```
156 Возвращает Cast<TType>(GetClientBubble(BubbleClassHandle, ClientHandle))
```

<a id="sym-664974"></a>

## UMassReplicationSubsystem::GetTypedClientBubbleChecked

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationSubsystem.h, строка 161 · function

```
TType * UMassReplicationSubsystem::GetTypedClientBubbleChecked(FMassBubbleInfoClassHandle BubbleClassHandle,FMassClientHandle ClientHandle) const
```

AST · строки 161–167

```
163 Объявляет — AMassClientBubbleInfoBase* ClientBubble = GetClientBubbleChecked(BubbleClassHandle, ClientHandle);
164 Вызывает checkSlow(Cast<TType>(ClientBubble) != nullptr)
166 Возвращает static_cast<TType *>(ClientBubble)
```

<a id="sym-664975"></a>

## UMassReplicationSubsystem::GetClientReplicationInfo

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationSubsystem.h, строка 170 · function

```
const FMassClientReplicationInfo * UMassReplicationSubsystem::GetClientReplicationInfo(FMassClientHandle Handle) const
```

AST · строки 170–173

```
172 Возвращает ClientHandleManager.IsValidHandle(Handle) ? &(ClientsReplicationInfo[Handle.GetIndex()]) : nullptr
```

<a id="sym-664976"></a>

## UMassReplicationSubsystem::GetClientReplicationInfoChecked

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationSubsystem.h, строка 176 · function

```
const FMassClientReplicationInfo & UMassReplicationSubsystem::GetClientReplicationInfoChecked(FMassClientHandle Handle) const
```

Границы Ctags · строки 176–181

```
178 Вызывает check(ClientHandleManager.IsValidHandle(Handle))
180 Возвращает ClientsReplicationInfo[Handle.GetIndex()]
```

<a id="sym-664977"></a>

## UMassReplicationSubsystem::GetMutableClientReplicationInfo

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationSubsystem.h, строка 184 · function

```
FMassClientReplicationInfo * UMassReplicationSubsystem::GetMutableClientReplicationInfo(FMassClientHandle Handle)
```

AST · строки 184–187

```
186 Возвращает const_cast<FMassClientReplicationInfo*>(GetClientReplicationInfo(Handle))
```

<a id="sym-664978"></a>

## UMassReplicationSubsystem::GetMutableClientReplicationInfoChecked

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationSubsystem.h, строка 190 · function

```
FMassClientReplicationInfo & UMassReplicationSubsystem::GetMutableClientReplicationInfoChecked(FMassClientHandle Handle)
```

Границы Ctags · строки 190–193

```
192 Возвращает *const_cast<FMassClientReplicationInfo*>(&GetClientReplicationInfoChecked(Handle))
```

<a id="sym-664979"></a>

## UMassReplicationSubsystem::SynchronizeClientsAndViewers

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationSubsystem.h, строка 195 · prototype

```
UE_API void UMassReplicationSubsystem::SynchronizeClientsAndViewers()
```

[Разбор связанной реализации](symbols-0665.md#sym-664813)

<a id="sym-664980"></a>

## UMassReplicationSubsystem::RegisterBubbleInfoClass

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationSubsystem.h, строка 204 · prototype

```
UE_API FMassBubbleInfoClassHandle UMassReplicationSubsystem::RegisterBubbleInfoClass(const TSubclassOf<AMassClientBubbleInfoBase> & BubbleInfoClass)
```

[Разбор связанной реализации](symbols-0665.md#sym-664814)

Комментарий исходника

```
Registers BubbleInfoClass with the system. These are created one per client as clients join. This function can be called multiple times with
different BubbleInfoClass types (but not the same type), in that case each client will get multiple BubbleInfoClasses. This can be useful for 
replicating different Entity types in different bubbles, although its also possible to have multiple TClientBubbleHandlerBase derived class
instances per BubbleInfoClass. This must not be called after AddClient or SynchronizeClientsAndViewers is called
@return FMassBubbleInfoClassHandle Handle to the BubbleInfoClass, this will be an invalid handle if its not been created
```

<a id="sym-664981"></a>

## UMassReplicationSubsystem::GetBubbleInfoClassHandle

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationSubsystem.h, строка 207 · prototype

```
UE_API FMassBubbleInfoClassHandle UMassReplicationSubsystem::GetBubbleInfoClassHandle(const TSubclassOf<AMassClientBubbleInfoBase> & BubbleInfoClass) const
```

[Разбор связанной реализации](symbols-0665.md#sym-664816)

Комментарий исходника

```
@return FMassBubbleInfoClassHandle Handle to the BubbleInfoClass, this will be an invalid handle if BubbleInfoClass can not be found
```

<a id="sym-664982"></a>

## UMassReplicationSubsystem::GetGrid

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationSubsystem.h, строка 209 · function

```
const FReplicationHashGrid2D & UMassReplicationSubsystem::GetGrid() const
```

Границы Ctags · строки 209–209

```
209 Возвращает ReplicationGrid
```

<a id="sym-664983"></a>

## UMassReplicationSubsystem::GetGridMutable

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationSubsystem.h, строка 210 · function

```
FReplicationHashGrid2D & UMassReplicationSubsystem::GetGridMutable()
```

Границы Ctags · строки 210–210

```
210 Возвращает ReplicationGrid
```

<a id="sym-664984"></a>

## UMassReplicationSubsystem::NotifyEntityDestroyed

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationSubsystem.h, строка 213 · prototype

```
void UMassReplicationSubsystem::NotifyEntityDestroyed(FMassEntityHandle EntityHandle)
```

[Разбор связанной реализации](symbols-0665.md#sym-664825)

<a id="sym-664985"></a>

## UMassReplicationSubsystem::SetEntity

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationSubsystem.h, строка 221 · prototype

```
UE_API void UMassReplicationSubsystem::SetEntity(const FMassNetworkID NetworkID,const FMassEntityHandle Entity)
```

[Разбор связанной реализации](symbols-0665.md#sym-664817)

Комментарий исходника

```
Must be called immediately after an Entity is added to the simulation and after FindAndUpdateOrAddMassEntityInfo has been called
```

<a id="sym-664986"></a>

## UMassReplicationSubsystem::ResetEntityIfValid

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationSubsystem.h, строка 228 · prototype

```
UE_API FMassEntityHandle UMassReplicationSubsystem::ResetEntityIfValid(const FMassNetworkID NetworkID,int32 ReplicationID)
```

[Разбор связанной реализации](symbols-0665.md#sym-664818)

Комментарий исходника

```
Resets the item with NetworkID in the  EntityInfoMap if its currently Set / Valid and its the most recent ReplicationID. In this case the FMassEntityHandle that was reset is returned.
Otherwise FMassEntityHandle::IsSet() will be false on the returned FMassEntityHandle
Must be called after SetEntity and just before the Entity is removed on the client. This sets the Entity member of the AddToEntityInfoMap item to FMassEntityHandle so it will be not IsSet()
```

<a id="sym-664987"></a>

## UMassReplicationSubsystem::RemoveFromEntityInfoMap

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationSubsystem.h, строка 230 · prototype

```
UE_API void UMassReplicationSubsystem::RemoveFromEntityInfoMap(const FMassNetworkID NetworkID)
```

[Разбор связанной реализации](symbols-0665.md#sym-664819)

<a id="sym-664988"></a>

## UMassReplicationSubsystem::FindAndUpdateOrAddMassEntityInfo

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationSubsystem.h, строка 241 · prototype

```
UE_API EFindOrAddMassEntityInfo UMassReplicationSubsystem::FindAndUpdateOrAddMassEntityInfo(const FMassNetworkID NetworkID,int32 ReplicationID,const FMassReplicationEntityInfo * & OutMassEntityInfo)
```

[Разбор связанной реализации](symbols-0665.md#sym-664820)

Комментарий исходника

```
Finds or adds an FMassReplicationEntityInfo to the EntityInfoMap for an Entity with NetWorkID. This will update the ReplicationID if an older one is found but it does not change the 
FMassReplicationEntityInfo::Entity member. Returns whether we added an entry in EntityInfoMap, or if the found item has an older or newer ReplicationID than that that is passed in. 
We shouldn't actually get an equal ReplicationID, but in this case we'll treat the existing EntityInfoMap entry as newer. SetEntity() must be called soon after this if the entity handle is !IsSet()
@param NetworkID ID of the entity we are looking up OutMassEntityInfo for
@param ReplicationID this is the ReplicationID of the FastArray item
@param OutMassEntityInfo retrieved or added FMassReplicationEntityInfo
@return EFindOrAddMassEntityInfo, result of the function call
```

<a id="sym-664989"></a>

## UMassReplicationSubsystem::FindMassEntityInfo

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationSubsystem.h, строка 247 · prototype

```
UE_API const FMassReplicationEntityInfo * UMassReplicationSubsystem::FindMassEntityInfo(const FMassNetworkID NetworkID) const
```

[Разбор связанной реализации](symbols-0665.md#sym-664821)

Комментарий исходника

```
Finds the FMassReplicationEntityInfo for the Entity with NetworkID. NetworkID must be valid and nullptr is returned if we can't find it. Note FMassReplicationEntityInfo::IsSet() may be false,
in which case this Entity has been removed from the client simulation (but we are still storing the ReplicationID between Removes and Adds!
```

<a id="sym-664990"></a>

## UMassReplicationSubsystem::FindEntity

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationSubsystem.h, строка 249 · prototype

```
UE_API FMassEntityHandle UMassReplicationSubsystem::FindEntity(const FMassNetworkID NetworkID) const
```

[Разбор связанной реализации](symbols-0665.md#sym-664823)

<a id="sym-664991"></a>

## UMassReplicationSubsystem::GetEntityInfoMap

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationSubsystem.h, строка 251 · function

```
const TMap<FMassNetworkID,FMassReplicationEntityInfo> & UMassReplicationSubsystem::GetEntityInfoMap() const
```

Границы Ctags · строки 251–251

```
251 Возвращает EntityInfoMap
```

<a id="sym-664992"></a>

## UMassReplicationSubsystem::GetOnMassAgentAdded

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationSubsystem.h, строка 253 · function

```
UE::MassReplication::FMassAgentDelegate & UMassReplicationSubsystem::GetOnMassAgentAdded()
```

Границы Ctags · строки 253–256

```
255 Возвращает OnMassAgentAdded
```

<a id="sym-664993"></a>

## UMassReplicationSubsystem::GetOnRemovingMassAgent

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationSubsystem.h, строка 258 · function

```
UE::MassReplication::FMassAgentDelegate & UMassReplicationSubsystem::GetOnRemovingMassAgent()
```

Границы Ctags · строки 258–261

```
260 Возвращает OnRemovingMassAgent
```

<a id="sym-664994"></a>

## UMassReplicationSubsystem::Initialize

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationSubsystem.h, строка 267 · prototype

```
UE_API void UMassReplicationSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0665.md#sym-664801)

Комментарий исходника

```
USubsystem BEGIN
```

<a id="sym-664995"></a>

## UMassReplicationSubsystem::Deinitialize

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationSubsystem.h, строка 268 · prototype

```
UE_API void UMassReplicationSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0665.md#sym-664802)

<a id="sym-664996"></a>

## UMassReplicationSubsystem::FindMassEntityInfoMutable

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationSubsystem.h, строка 272 · prototype

```
UE_API FMassReplicationEntityInfo * UMassReplicationSubsystem::FindMassEntityInfoMutable(const FMassNetworkID NetworkID)
```

[Разбор связанной реализации](symbols-0665.md#sym-664822)

<a id="sym-664997"></a>

## UMassReplicationSubsystem::AddClient

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationSubsystem.h, строка 280 · prototype

```
UE_API void UMassReplicationSubsystem::AddClient(FMassViewerHandle ViewerHandle,APlayerController & InController)
```

[Разбор связанной реализации](symbols-0665.md#sym-664826)

Комментарий исходника

```
Adds a Client and sets up all the data relevant to the bubble. Where there are multiple viewers for
 one NetConnection only the parent net connection should be added here
 @param ViewerHandle handle to viewer to add as a client. This must be UMassLODSubsystem->IsValidViewer()
 @param InController associated with the viewer
```

<a id="sym-664998"></a>

## UMassReplicationSubsystem::RemoveClient

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationSubsystem.h, строка 285 · prototype

```
UE_API void UMassReplicationSubsystem::RemoveClient(FMassClientHandle ClientHandle)
```

[Разбор связанной реализации](symbols-0665.md#sym-664827)

Комментарий исходника

```
Removes a Client and removes up all the data relevant to the bubble
 @param ClientHandle handle to client to remove. This must be ClientHandleManager.IsValidHandle()
```

<a id="sym-664999"></a>

## UMassReplicationSubsystem::SynchronizeClients

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationSubsystem.h, строка 288 · prototype

```
UE_API bool UMassReplicationSubsystem::SynchronizeClients(const TArray<FViewerInfo> & Viewers)
```

[Разбор связанной реализации](symbols-0665.md#sym-664809)

Комментарий исходника

```
@return true if we should shrink the number of handles.
```

<a id="sym-665000"></a>

## UMassReplicationSubsystem::SynchronizeClientViewers

Plugins/Runtime/MassGameplay/Source/MassReplication/Public/MassReplicationSubsystem.h, строка 289 · prototype

```
UE_API void UMassReplicationSubsystem::SynchronizeClientViewers(const TArray<FViewerInfo> & Viewers)
```

[Разбор связанной реализации](symbols-0665.md#sym-664811)

