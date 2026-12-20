# Записи 1346001–1347000

[По модулям](README.md) · [Предыдущий том](symbols-1346.md) · [Следующий том](symbols-1348.md)

<a id="sym-1346001"></a>

## FPhysicsReplicationLODAsync::UnregisterFocalPoint_Internal

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsReplicationLOD.cpp, строка 308 · function

```
void FPhysicsReplicationLODAsync::UnregisterFocalPoint_Internal(Chaos::FConstPhysicsObjectHandle PhysicsObject)
```

Передаёт управление FocalParticles.Remove с аргументами PhysicsObject. Сам вызов записан как отдельная инструкция.

AST · строки 308–311

```
310 Вызывает FocalParticles.Remove(PhysicsObject)
```

<a id="sym-1346002"></a>

## FPhysicsReplicationLODAsync::GetLODData_Internal

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsReplicationLOD.cpp, строка 313 · function

```
FPhysicsRepLodData * FPhysicsReplicationLODAsync::GetLODData_Internal(Chaos::FConstPhysicsObjectHandle PhysicsObject,const uint32 LODFlags)
```

AST · строки 313–376

```
315 Объявляет — Chaos::FPBDRigidsSolver* RigidsSolver = static_cast<Chaos::FPBDRigidsSolver*>(GetSolver());
316 Если (RigidsSolver == nullptr)
318   Возвращает nullptr
321 Объявляет — const int32 CurrentStep = RigidsSolver->GetCurrentFrame();
324 Если (LastInputProcessStep != CurrentStep)
326   Вызывает ConsumeAsyncInput()
327   Записывает в LastInputProcessStep значение CurrentStep
330 Если (!IsEnabled())
332   Возвращает nullptr
335 Если (FocalParticles.Num() == 0)
338   Вызывает LodData.Reset()
339   Записывает в LodData.DataAssigned значение true
340   Возвращает &LodData
343 Объявляет — Chaos::FReadPhysicsObjectInterface_Internal Interface = Chaos::FPhysicsObjectInternalInterface::GetRead();
344 Объявляет — const Chaos::FGeometryParticleHandle* ParticleHandle = Interface.GetParticle(PhysicsObject);
345 Если (!ParticleHandle)
347   Возвращает nullptr
351 Если (FocalParticles.Contains(PhysicsObject))
353   Возвращает nullptr
357 Если (LastFocalCacheStep != CurrentStep)
359   Вызывает CacheParticlesInFocalIslands()
360   Записывает в LastFocalCacheStep значение CurrentStep
363 Вызывает LodData.Reset()
365 Если (PerformIslandLOD(*ParticleHandle, LODFlags))
367   Возвращает &LodData
370 Если (PerformDistanceLOD(*ParticleHandle, LODFlags))
372   Возвращает &LodData
375 Возвращает nullptr
```

<a id="sym-1346003"></a>

## FPhysicsReplicationLODAsync::PerformIslandLOD

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsReplicationLOD.cpp, строка 378 · function

```
bool FPhysicsReplicationLODAsync::PerformIslandLOD(const Chaos::FGeometryParticleHandle & ParticleHandle,const uint32 LODFlags)
```

AST · строки 378–395

```
380 Если ((LODFlags & EPhysicsReplicationLODFlags::LODFlag_IslandCheck) == 0)
382   Возвращает false
386 Если (ParticlesInFocalIslands.Contains(ParticleHandle.GetHandleIdx()))
388   Объявляет — Chaos::FPBDRigidsSolver* RigidsSolver = static_cast<Chaos::FPBDRigidsSolver*>(GetSolver());
390   Записывает в LodData.DataAssigned значение true
391   Записывает в LodData.AlignedFrame значение RigidsSolver ? RigidsSolver->GetCurrentFrame() : 0
392   Записывает в LodData.AlignedTime значение 0.0f
394 Возвращает LodData.DataAssigned
```

<a id="sym-1346004"></a>

## FPhysicsReplicationLODAsync::PerformDistanceLOD

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsReplicationLOD.cpp, строка 397 · function

```
bool FPhysicsReplicationLODAsync::PerformDistanceLOD(const Chaos::FGeometryParticleHandle & ParticleHandle,const uint32 LODFlags)
```

AST с фрагментами · строки 397–532

```
399 Если ((LODFlags & EPhysicsReplicationLODFlags::LODFlag_DistanceCheck) == 0)
401   Возвращает false
404 Объявляет — Chaos::FPBDRigidsSolver* RigidsSolver = static_cast<Chaos::FPBDRigidsSolver*>(GetSolver());
405 Если (RigidsSolver == nullptr)
407   Возвращает false
409 Объявляет — Chaos::Private::FPBDIslandManager& IslandManager = RigidsSolver->GetEvolution()->GetIslandManager();
412 Вызывает ParticleIslands.Reset()
413 Вызывает IslandManager.FindParticleIslands(&ParticleHandle, OUT ParticleIslands)
414 Перебор — for (const Chaos::Private::FPBDIsland* Island : ParticleIslands)
416   Если (FPhysicsRepLodData* CachedLodData = CachedIslandLodData.Find(Island->GetArrayIndex()))
419     Записывает в LodData значение *CachedLodData
420     Возвращает LodData.DataAssigned
425 Объявляет — auto IslandAABBHelper = [this](const Chaos::FGeometryParticleHandle* Particle) { /* NOTE: Not using Particle->WorldSpaceInflatedBounds() due to it being inflated and also variable in size between physics frames (depending on velocity and rotation?) even for uniform shapes. * Non-stable or oscillating bounds runs the risk of making replication less smooth due to the inconsistencies in the resulting LOD data. */ ParticleAABB = Particle->LocalBounds(); ParticleAABB.MoveByVector(Particle->GetX()); // TODO: Might need to use Particle->WorldSpaceInflatedBounds().Center() since X might not be the center of the LocalBounds IslandAABB.GrowToInclude(ParticleAABB); };
436 Вызывает IslandAABB.Clear()
437 Вызывает IslandAABBHelper(&ParticleHandle)
438 Вызывает IslandParticles.Reset()
439 Вызывает IslandManager.FindParticlesInIslands(ParticleIslands, OUT IslandParticles)
440 Перебор — for (const Chaos::FGeometryParticleHandle* IslandParticle : IslandParticles)
442   Если (IslandParticle->GetParticleType() == Chaos::EParticleType::Static)
444     Переходит к следующей итерации — continue;
447   Если (IslandParticle->GetHandleIdx() == ParticleHandle.GetHandleIdx())
449     Переходит к следующей итерации — continue;
452   Если (IslandParticle->GetParticleType() == Chaos::EParticleType::Kinematic || IslandParticle->ObjectState() == Chaos::EObjectStateType::Kinematic)
455     Вызывает IslandManager.FindParticleIslands(IslandParticle, OUT ParticleIslands)
458   Вызывает IslandAABBHelper(IslandParticle)
462 Объявляет — const float IslandRadius = IslandAABB.CenterRadius();
463 Объявляет — const Chaos::FVec3 IslandCenter = IslandAABB.Center();
465 Объявляет — Chaos::FReadPhysicsObjectInterface_Internal Interface = Chaos::FPhysicsObjectInternalInterface::GetRead();
468 Объявляет — const float MinimumBaseDistance = PhysicsReplicationLODCVars::MinimumBaseDistance >= 0.0f ? PhysicsReplicationLODCVars::MinimumBaseDistance : DefaultSettings.MinimumBaseDistance;
469 Объявляет — const float BaseDistanceRadiusMultiplier = PhysicsReplicationLODCVars::BaseDistanceRadiusMultiplier >= 0.0f ? PhysicsReplicationLODCVars::BaseDistanceRadiusMultiplier : DefaultSettings.BaseDistanceRadiusMultiplier;
470 Объявляет — const float BaseDistancesForFullPrediction = PhysicsReplicationLODCVars::BaseDistancesForFullPrediction >= 0.0f ? PhysicsReplicationLODCVars::BaseDistancesForFullPrediction : DefaultSettings.BaseDistancesForFullPrediction;
471 Объявляет — const float BaseDistancesForResimulationMode = PhysicsReplicationLODCVars::BaseDistancesForResimulationMode >= 0.0f ? PhysicsReplicationLODCVars::BaseDistancesForResimulationMode : DefaultSettings.BaseDistancesForResimulationMode;
472 Объявляет — const float TimeOverDistance = PhysicsReplicationLODCVars::TimeOverDistance > 0.0f ? PhysicsReplicationLODCVars::TimeOverDistance : DefaultSettings.TimeOverDistance;
474 Перебор — for (Chaos::FConstPhysicsObjectHandle FocalParticle : FocalParticles)
476   Объявляет — Chaos::FGeometryParticleHandle* FocalParticleHandle = Interface.GetParticle(FocalParticle);
477   Если (!FocalParticleHandle)
479     Переходит к следующей итерации — continue;
482   Объявляет — const float FocalParticleRadius = FocalParticleHandle->LocalBounds().CenterRadius();
483   Объявляет — const Chaos::FVec3 FocalParticleCenter = FocalParticleHandle->WorldSpaceInflatedBounds().Center();
486   Объявляет — const float BaseDistance = MinimumBaseDistance + (FocalParticleRadius * BaseDistanceRadiusMultiplier);
487   Объявляет — const float DistanceForFullPrediction = BaseDistance * BaseDistancesForFullPrediction;
488   Объявляет — const float DistanceForResimulationMode = BaseDistance * BaseDistancesForResimulationMode;
491   Объявляет — const Chaos::FVec3 PosOffset = FocalParticleCenter - IslandCenter;
492   Объявляет — const float Distance = FMath::Max(PosOffset.Size() - FocalParticleRadius - IslandRadius, 0.0f);
495   Объявляет — float TimeAlignment = FMath::Max((Distance - DistanceForFullPrediction), 0.0f) * TimeOverDistance;
496   Записывает в TimeAlignment значение (TimeAlignment * 0.001f)
497   Объявляет — const float TickAlignment = TimeAlignment / RigidsSolver->GetAsyncDeltaTime();
498   Объявляет — const int32 TickAlignmentDiscrete = FMath::Floor(TickAlignment);
501   Записывает в LodData.AlignedTime значение FMath::Max(LodData.AlignedTime, TimeAlignment)
502   Записывает в LodData.AlignedFrame значение FMath::Max(LodData.AlignedFrame, RigidsSolver->GetCurrentFrame() - TickAlignmentDiscrete)
503   Записывает в LodData.DataAssigned значение true
505   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
506     Если (PhysicsReplicationLODCVars::bDrawDebugEnabled)
508       Записывает в PhysicsReplicationLODCVars::DrawDebugWorstLatency значение FMath::Max(PhysicsReplicationLODCVars::DrawDebugWorstLatency, 1.0f)
509       Объявляет — float LodAlpha = (TimeAlignment * 1000.0f) / PhysicsReplicationLODCVars::DrawDebugWorstLatency;
510       Записывает в LodAlpha значение FMath::Min(LodAlpha, 1.0f)
512       Объявляет — FColor DebugColor = FLinearColor::MakeFromHSV8((uint8)FMath::CeilToInt32((255.0f * 0.8f) * LodAlpha), 150, 255).ToFColor(false);
513       Записывает в DebugColor.A значение 255
514       Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugDirectionalArrow(IslandCenter, FocalParticleCenter, 1.0f, DebugColor, false, -1.0f, 0, 1.0f)
515       Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugSphere(IslandCenter, IslandRadius, 8, DebugColor, false, -1.0f, 0, 1.0f)
519   Если (Distance <= DistanceForResimulationMode)
521     Выходит из ближайшего цикла или switch — break;
526 Перебор — for (const Chaos::Private::FPBDIsland* Island : ParticleIslands)
528   Вызывает CachedIslandLodData.Add(Island->GetArrayIndex(), LodData)
531 Возвращает LodData.DataAssigned
```

<a id="sym-1346005"></a>

## FPhysicsReplicationLODAsync::PerformDistanceLOD::__anon7b13491c0102

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsReplicationLOD.cpp, строка 426 · function

```
FPhysicsReplicationLODAsync::PerformDistanceLOD::__anon7b13491c0102(const Chaos::FGeometryParticleHandle* Particle)
```

Лямбда AST · строки 426–433

```
425 Захват лямбды — [this]
430 Записывает в ParticleAABB значение Particle->LocalBounds()
431 Вызывает ParticleAABB.MoveByVector(Particle->GetX())
432 Вызывает IslandAABB.GrowToInclude(ParticleAABB)
```

<a id="sym-1346006"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsReplicationQuantization.cpp, строка 59 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogPhysicsReplicationQuantization,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1346007"></a>

## VectorQuantizationToGrid

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsReplicationQuantization.cpp, строка 64 · function

```
FQuantizationAxisGrid VectorQuantizationToGrid(EVectorQuantization Q)
```

AST · строки 64–78

```
72 Выбор ветви — switch (Q)
74   Ветка EVectorQuantization::RoundTwoDecimals
74     Возвращает FQuantizationAxisGrid{ 128, 30, false }
75   Ветка EVectorQuantization::RoundOneDecimal
75     Возвращает FQuantizationAxisGrid{ 8, 27, false }
76   Ветка default
76     Возвращает FQuantizationAxisGrid{ 0, 24, false }
```

<a id="sym-1346008"></a>

## RotatorQuantizationToMode

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsReplicationQuantization.cpp, строка 80 · function

```
FQuantizationProfile::ERotationMode RotatorQuantizationToMode(ERotatorQuantization R)
```

AST · строки 80–88

```
83 Выбор ветви — switch (R)
85   Ветка ERotatorQuantization::ShortComponents
85     Возвращает FQuantizationProfile::ERotationMode::Euler16Bit
86   Ветка default
86     Возвращает FQuantizationProfile::ERotationMode::None
```

<a id="sym-1346009"></a>

## MakeAxisGrid

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsReplicationQuantization.cpp, строка 91 · function

```
FQuantizationAxisGrid MakeAxisGrid(double Precision,double MaxAbsRange)
```

AST · строки 91–114

```
93 Объявляет — FQuantizationAxisGrid Out;
94 Записывает в Out.bTruncate значение false
97 Объявляет — constexpr int32 MaxScaleCap = 1000000000;
100 Объявляет — int32 Scale = 1;
101 Объявляет — const double SafePrecision = FMath::Max(Precision, UE_DOUBLE_KINDA_SMALL_NUMBER);
102 Цикл с условием — while (1.0 / static_cast<double>(Scale) > SafePrecision && Scale < MaxScaleCap)
104   Обновляет Scale операцией *= с 10
106 Записывает в Out.Scale значение Scale
109 Объявляет — const int64 MaxInt = static_cast<int64>(FMath::CeilToDouble(FMath::Abs(MaxAbsRange) * static_cast<double>(Scale)));
110 Объявляет — const int32 BitsForMagnitude = (MaxInt > 0) ? FMath::CeilLogTwo64(static_cast<uint64>(MaxInt) + 1) : 0;
111 Записывает в Out.Bits значение FMath::Clamp(BitsForMagnitude + 1, 1, 30)
113 Возвращает Out
```

<a id="sym-1346010"></a>

## BuildProfileFromActor

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsReplicationQuantization.cpp, строка 116 · function

```
FQuantizationProfile BuildProfileFromActor(const AActor * Actor)
```

AST · строки 116–130

```
118 Объявляет — FQuantizationProfile Profile;
119 Если (!Actor)
121   Возвращает Profile
124 Объявляет — const FRepMovement& Rep = Actor->GetReplicatedMovement();
125 Записывает в Profile.Location значение VectorQuantizationToGrid(Rep.LocationQuantizationLevel)
126 Записывает в Profile.LinearVelocity значение VectorQuantizationToGrid(Rep.VelocityQuantizationLevel)
127 Записывает в Profile.AngularVelocity значение Profile.LinearVelocity
128 Записывает в Profile.RotationMode значение RotatorQuantizationToMode(Rep.RotationQuantizationLevel)
129 Возвращает Profile
```

<a id="sym-1346011"></a>

## QuantizeRotation

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsReplicationQuantization.cpp, строка 133 · function

```
FQuat QuantizeRotation(const FQuat & R,FQuantizationProfile::ERotationMode Mode)
```

AST · строки 133–167

```
135 Если (Mode == FQuantizationProfile::ERotationMode::None)
137   Возвращает R
140 Объявляет — auto SnapPass = [Mode](const FQuat& InQuat) -> FQuat { FRotator Rot = InQuat.Rotator(); if (Mode == FQuantizationProfile::ERotationMode::Euler16Bit) { const uint16 Pitch = FRotator::CompressAxisToShort(Rot.Pitch); const uint16 Yaw = FRotator::CompressAxisToShort(Rot.Yaw); const uint16 Roll = FRotator::CompressAxisToShort(Rot.Roll); Rot.Pitch = FRotator::DecompressAxisFromShort(Pitch); Rot.Yaw = FRotator::DecompressAxisFromShort(Yaw); Rot.Roll = FRotator::DecompressAxisFromShort(Roll); } else { const uint8 Pitch = FRotator::CompressAxisToByte(Rot.Pitch); const uint8 Yaw = FRotator::CompressAxisToByte(Rot.Yaw); const uint8 Roll = FRotator::CompressAxisToByte(Rot.Roll); Rot.Pitch = FRotator::DecompressAxisFromByte(Pitch); Rot.Yaw = FRotator::DecompressAxisFromByte(Yaw); Rot.Roll = FRotator::DecompressAxisFromByte(Roll); } return Rot.Quaternion(); };
165 Объявляет — FQuat Q = SnapPass(R);
166 Возвращает Q
```

<a id="sym-1346012"></a>

## QuantizeRotation::__anonae2067440102

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsReplicationQuantization.cpp, строка 141 · function

```
FQuat QuantizeRotation::__anonae2067440102(const FQuat& InQuat)
```

Лямбда AST · строки 141–162

```
140 Захват лямбды — [Mode]
142 Объявляет — FRotator Rot = InQuat.Rotator();
143 Если (Mode == FQuantizationProfile::ERotationMode::Euler16Bit)
145   Объявляет — const uint16 Pitch = FRotator::CompressAxisToShort(Rot.Pitch);
146   Объявляет — const uint16 Yaw = FRotator::CompressAxisToShort(Rot.Yaw);
147   Объявляет — const uint16 Roll = FRotator::CompressAxisToShort(Rot.Roll);
148   Записывает в Rot.Pitch значение FRotator::DecompressAxisFromShort(Pitch)
149   Записывает в Rot.Yaw значение FRotator::DecompressAxisFromShort(Yaw)
150   Записывает в Rot.Roll значение FRotator::DecompressAxisFromShort(Roll)
152 Иначе
154   Объявляет — const uint8 Pitch = FRotator::CompressAxisToByte(Rot.Pitch);
155   Объявляет — const uint8 Yaw = FRotator::CompressAxisToByte(Rot.Yaw);
156   Объявляет — const uint8 Roll = FRotator::CompressAxisToByte(Rot.Roll);
157   Записывает в Rot.Pitch значение FRotator::DecompressAxisFromByte(Pitch)
158   Записывает в Rot.Yaw значение FRotator::DecompressAxisFromByte(Yaw)
159   Записывает в Rot.Roll значение FRotator::DecompressAxisFromByte(Roll)
161 Возвращает Rot.Quaternion()
```

<a id="sym-1346013"></a>

## QuantizeVectorWithGrid

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsReplicationQuantization.cpp, строка 170 · function

```
bool QuantizeVectorWithGrid(FVector & V,const FQuantizationAxisGrid & Grid)
```

AST · строки 170–190

```
172 Если (Grid.Scale == 0)
174   Возвращает false
177 Если (Grid.bTruncate)
180   Объявляет — static bool bWarnedTruncate = false;
181   Если (!bWarnedTruncate)
183     Записывает в bWarnedTruncate значение true
184     Вызывает UE_LOGF(LogPhysicsReplicationQuantization, Warning, "FQuantizationAxisGrid::bTruncate is not implemented. Falling back to round.")
188 Записывает в V значение UE::Net::QuantizeVector(Grid.Scale, V)
189 Возвращает true
```

<a id="sym-1346014"></a>

## __anonae2067440211::ShouldQuantizeInWorld

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsReplicationQuantization.cpp, строка 197 · function

```
bool __anonae2067440211::ShouldQuantizeInWorld(UWorld * World)
```

AST · строки 197–204

```
199 Если (PhysicsReplicationQuantizationCVars::bForceEnabledInStandalone)
201   Возвращает true
203 Возвращает World && World->GetNetMode() != NM_Standalone
```

<a id="sym-1346015"></a>

## __anonae2067440211::GetIsServerFromScene

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsReplicationQuantization.cpp, строка 207 · function

```
bool __anonae2067440211::GetIsServerFromScene(FPhysScene_Chaos * Scene)
```

AST · строки 207–218

```
209 Если (!Scene)
211   Возвращает false
213 Если (UWorld* World = Scene->GetOwningWorld())
215   Возвращает World->GetNetMode() != NM_Client
217 Возвращает false
```

<a id="sym-1346016"></a>

## FPhysicsReplicationQuantization::FPhysicsReplicationQuantization

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsReplicationQuantization.cpp, строка 221 · function

```
FPhysicsReplicationQuantization::FPhysicsReplicationQuantization(FPhysScene_Chaos * InPhysicsScene)
```

AST · строки 221–236

```
222 Инициализирует — : PhysicsScene(InPhysicsScene)
224 Вызывает check(PhysicsScene)
226 Если (Chaos::FPhysicsSolver* Solver = PhysicsScene->GetSolver())
228   Записывает в AsyncCallback значение Solver->CreateAndRegisterSimCallbackObject_External<FPhysicsReplicationQuantizationAsync>()
232 Записывает в PreTickHandle значение PhysicsScene->OnPhysScenePreTick.AddRaw(this, &FPhysicsReplicationQuantization::OnPhysScenePreTick)
235 Вызывает PushPerTickStateIfChanged()
```

<a id="sym-1346017"></a>

## FPhysicsReplicationQuantization::~FPhysicsReplicationQuantization

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsReplicationQuantization.cpp, строка 238 · function

```
FPhysicsReplicationQuantization::~FPhysicsReplicationQuantization()
```

AST · строки 238–254

```
240 Если (PhysicsScene && PreTickHandle.IsValid())
242   Вызывает PhysicsScene->OnPhysScenePreTick.Remove(PreTickHandle)
243   Вызывает PreTickHandle.Reset()
246 Если (AsyncCallback && PhysicsScene)
248   Если (Chaos::FPhysicsSolver* Solver = PhysicsScene->GetSolver())
250     Вызывает Solver->UnregisterAndFreeSimCallbackObject_External(AsyncCallback)
253 Записывает в AsyncCallback значение nullptr
```

<a id="sym-1346018"></a>

## FPhysicsReplicationQuantization::OnPhysScenePreTick

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsReplicationQuantization.cpp, строка 256 · function

```
void FPhysicsReplicationQuantization::OnPhysScenePreTick(FPhysScene_Chaos *,float)
```

Передаёт управление PushPerTickStateIfChanged без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 256–259

```
258 Вызывает PushPerTickStateIfChanged()
```

<a id="sym-1346019"></a>

## FPhysicsReplicationQuantization::PushPerTickStateIfChanged

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsReplicationQuantization.cpp, строка 261 · function

```
void FPhysicsReplicationQuantization::PushPerTickStateIfChanged()
```

AST · строки 261–281

```
263 Если (!AsyncCallback)
265   Завершает вызов без значения
268 Объявляет — const bool bIsServer = GetIsServerFromScene(PhysicsScene);
270 Если (bHasPushedPerTickStateOnce && bIsServer == bLastPushedIsServer)
272   Завершает вызов без значения
275 Если (FQuantizationAsyncInput* AsyncInput = AsyncCallback->GetProducerInputData_External())
277   Записывает в AsyncInput->SetIsServer значение bIsServer
278   Записывает в bLastPushedIsServer значение bIsServer
279   Записывает в bHasPushedPerTickStateOnce значение true
```

<a id="sym-1346020"></a>

## FPhysicsReplicationQuantization::GetActorHandle

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsReplicationQuantization.cpp, строка 283 · function

```
Chaos::FConstPhysicsObjectHandle FPhysicsReplicationQuantization::GetActorHandle(AActor * Actor) const
```

AST · строки 283–295

```
285 Если (!Actor)
287   Возвращает nullptr
289 Объявляет — UPrimitiveComponent* Root = Cast<UPrimitiveComponent>(Actor->GetRootComponent());
290 Если (!Root)
292   Возвращает nullptr
294 Возвращает Root->GetPhysicsObjectByName(NAME_None)
```

<a id="sym-1346021"></a>

## FPhysicsReplicationQuantization::RegisterActor

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsReplicationQuantization.cpp, строка 297 · function

```
void FPhysicsReplicationQuantization::RegisterActor(AActor * Actor)
```

AST · строки 297–340

```
299 Если (!AsyncCallback || !Actor)
301   Завершает вызов без значения
304 Если (!ShouldQuantizeInWorld(Actor->GetWorld()))
306   Завершает вызов без значения
309 Объявляет — const FQuantizationProfile Profile = BuildProfileFromActor(Actor);
310 Если (!Profile.HasAnyAxis())
312   Если (PhysicsReplicationQuantizationCVars::bLogEnabled && PhysicsReplicationQuantizationCVars::LogVerbosity >= 1)
314     Вызывает UE_LOGF(LogPhysicsReplicationQuantization, Log, "RegisterActor %ls skipped, FRepMovement is at engine defaults (no opt up).", *Actor->GetName())
316   Завершает вызов без значения
319 Объявляет — const Chaos::FConstPhysicsObjectHandle Handle = GetActorHandle(Actor);
320 Если (!Handle)
322   Завершает вызов без значения
325 Если (FQuantizationAsyncInput* AsyncInput = AsyncCallback->GetProducerInputData_External())
327   Объявляет — FQuantizationAsyncInput::FAdd& Add = AsyncInput->Adds.AddDefaulted_GetRef();
328   Записывает в Add.Handle значение Handle
329   Записывает в Add.Profile значение Profile
330   Записывает в Add.DebugName значение Actor->GetName()
333 Вызывает ActorHandles_External.Add(Actor, Handle)
335 Если (PhysicsReplicationQuantizationCVars::bLogEnabled && PhysicsReplicationQuantizationCVars::LogVerbosity >= 1)
337   Вызывает UE_LOGF(LogPhysicsReplicationQuantization, Log, "RegisterActor %ls -> handle %p (LocScale=%d RotMode=%d VelScale=%d)", *Actor->GetName(), Handle, Profile.Location.Scale, (int32)Profile.RotationMode, Profile.LinearVelocity.Scale)
```

<a id="sym-1346022"></a>

## FPhysicsReplicationQuantization::RefreshActor

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsReplicationQuantization.cpp, строка 342 · function

```
void FPhysicsReplicationQuantization::RefreshActor(AActor * Actor)
```

Передаёт управление RegisterActor с аргументами Actor. Сам вызов записан как отдельная инструкция.

AST · строки 342–346

```
345 Вызывает RegisterActor(Actor)
```

<a id="sym-1346023"></a>

## FPhysicsReplicationQuantization::UnregisterActor

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsReplicationQuantization.cpp, строка 348 · function

```
void FPhysicsReplicationQuantization::UnregisterActor(AActor * Actor)
```

AST · строки 348–376

```
350 Если (!AsyncCallback || !Actor)
352   Завершает вызов без значения
355 Объявляет — Chaos::FConstPhysicsObjectHandle Handle = nullptr;
356 Если (Chaos::FConstPhysicsObjectHandle* Found = ActorHandles_External.Find(Actor))
358   Записывает в Handle значение *Found
359   Вызывает ActorHandles_External.Remove(Actor)
361 Иначе
364   Завершает вызов без значения
367 Если (FQuantizationAsyncInput* AsyncInput = AsyncCallback->GetProducerInputData_External())
369   Вызывает AsyncInput->Removes.Add(Handle)
372 Если (PhysicsReplicationQuantizationCVars::bLogEnabled && PhysicsReplicationQuantizationCVars::LogVerbosity >= 1)
374   Вызывает UE_LOGF(LogPhysicsReplicationQuantization, Log, "UnregisterActor %ls -> handle %p", *Actor->GetName(), Handle)
```

<a id="sym-1346024"></a>

## FPhysicsReplicationQuantization::RegisterCustomProfile

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsReplicationQuantization.cpp, строка 378 · function

```
void FPhysicsReplicationQuantization::RegisterCustomProfile(Chaos::FConstPhysicsObjectHandle Handle,const FQuantizationProfile & Profile,const FString & DebugName)
```

AST · строки 378–397

```
380 Если (!AsyncCallback || !Handle || !Profile.HasAnyAxis())
382   Завершает вызов без значения
385 Если (PhysicsScene && !ShouldQuantizeInWorld(PhysicsScene->GetOwningWorld()))
387   Завершает вызов без значения
390 Если (FQuantizationAsyncInput* AsyncInput = AsyncCallback->GetProducerInputData_External())
392   Объявляет — FQuantizationAsyncInput::FAdd& Add = AsyncInput->Adds.AddDefaulted_GetRef();
393   Записывает в Add.Handle значение Handle
394   Записывает в Add.Profile значение Profile
395   Записывает в Add.DebugName значение DebugName
```

<a id="sym-1346025"></a>

## FPhysicsReplicationQuantization::RefreshCustomProfile

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsReplicationQuantization.cpp, строка 399 · function

```
void FPhysicsReplicationQuantization::RefreshCustomProfile(Chaos::FConstPhysicsObjectHandle Handle,const FQuantizationProfile & Profile,const FString & DebugName)
```

Передаёт управление RegisterCustomProfile с аргументами Handle, Profile, DebugName. Сам вызов записан как отдельная инструкция.

AST · строки 399–402

```
401 Вызывает RegisterCustomProfile(Handle, Profile, DebugName)
```

<a id="sym-1346026"></a>

## FPhysicsReplicationQuantization::UnregisterHandle

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsReplicationQuantization.cpp, строка 404 · function

```
void FPhysicsReplicationQuantization::UnregisterHandle(Chaos::FConstPhysicsObjectHandle Handle)
```

AST · строки 404–415

```
406 Если (!AsyncCallback || !Handle)
408   Завершает вызов без значения
411 Если (FQuantizationAsyncInput* AsyncInput = AsyncCallback->GetProducerInputData_External())
413   Вызывает AsyncInput->Removes.Add(Handle)
```

<a id="sym-1346027"></a>

## UE::PhysicsReplicationQuantization::NotifyComponentPhysicsState

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsReplicationQuantization.cpp, строка 420 · function

```
void UE::PhysicsReplicationQuantization::NotifyComponentPhysicsState(UPrimitiveComponent * Self,bool bRegister)
```

Границы Ctags · строки 420–460

```
422 Если (!Self)
424   Завершает вызов без значения
426 Объявляет — AActor* Owner = Self->GetOwner();
427 Если (!Owner || Owner->GetRootComponent() != Self)
430   Завершает вызов без значения
432 Если (bRegister && !Owner->IsReplicatingMovement())
435   Завершает вызов без значения
437 Объявляет — UWorld* World = Self->GetWorld();
438 Если (!World)
440   Завершает вызов без значения
442 Объявляет — FPhysScene_Chaos* Scene = static_cast<FPhysScene_Chaos*>(World->GetPhysicsScene());
443 Если (!Scene)
445   Завершает вызов без значения
447 Объявляет — FPhysicsReplicationQuantization* PhysRepQuantization = Scene->GetPhysicsReplicationQuantization();
448 Если (!PhysRepQuantization)
450   Завершает вызов без значения
452 Если (bRegister)
454   Вызывает PhysRepQuantization->RegisterActor(Owner)
456 Иначе
458   Вызывает PhysRepQuantization->UnregisterActor(Owner)
```

<a id="sym-1346028"></a>

## UE::PhysicsReplicationQuantization::GetAsyncFromSolver

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsReplicationQuantization.cpp, строка 465 · function

```
FPhysicsReplicationQuantizationAsync * UE::PhysicsReplicationQuantization::GetAsyncFromSolver(Chaos::FPhysicsSolverBase * Solver)
```

Границы Ctags · строки 465–479

```
467 Если (!Solver)
469   Возвращает nullptr
471 Объявляет — Chaos::FPBDRigidsSolver* RigidsSolver = static_cast<Chaos::FPBDRigidsSolver*>(Solver);
472 Объявляет — FPhysScene_Chaos* Scene = static_cast<FPhysScene_Chaos*>(RigidsSolver->PhysSceneHack);
473 Если (!Scene)
475   Возвращает nullptr
477 Объявляет — FPhysicsReplicationQuantization* PhysRepQuantization = Scene->GetPhysicsReplicationQuantization();
478 Возвращает PhysRepQuantization ? PhysRepQuantization->GetAsync() : nullptr
```

<a id="sym-1346029"></a>

## UE::PhysicsReplicationQuantization::IsHandleManaged_Internal

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsReplicationQuantization.cpp, строка 481 · function

```
bool UE::PhysicsReplicationQuantization::IsHandleManaged_Internal(Chaos::FPhysicsSolverBase * Solver,Chaos::FConstPhysicsObjectHandle Handle)
```

Границы Ctags · строки 481–489

```
483 Если (!Handle)
485   Возвращает false
487 Объявляет — const FPhysicsReplicationQuantizationAsync* Async = GetAsyncFromSolver(Solver);
488 Возвращает Async && Async->IsHandleManaged_Internal(Handle)
```

<a id="sym-1346030"></a>

## UE::PhysicsReplicationQuantization::ForceSnapAllRegistered_Internal

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsReplicationQuantization.cpp, строка 491 · function

```
void UE::PhysicsReplicationQuantization::ForceSnapAllRegistered_Internal(Chaos::FPhysicsSolverBase * Solver,bool bIncludeCurrentXR)
```

Границы Ctags · строки 491–497

```
493 Если (FPhysicsReplicationQuantizationAsync* Async = GetAsyncFromSolver(Solver))
495   Вызывает Async->ForceSnapAllRegistered_Internal(bIncludeCurrentXR, /*bAllowLogging=*/false)
```

<a id="sym-1346031"></a>

## UE::PhysicsReplicationQuantization::VerifyTargetOnGrid_Internal

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsReplicationQuantization.cpp, строка 499 · function

```
bool UE::PhysicsReplicationQuantization::VerifyTargetOnGrid_Internal(Chaos::FPhysicsSolverBase * Solver,Chaos::FConstPhysicsObjectHandle Handle,int32 ServerFrame,const FVector & TargetPosition,const FQuat & TargetRotation,const FVector & TargetLinVel,const FVector & TargetAngVelDeg)
```

Границы Ctags · строки 499–514

```
508 Если (!Handle)
510   Возвращает true
512 Объявляет — FPhysicsReplicationQuantizationAsync* Async = GetAsyncFromSolver(Solver);
513 Возвращает !Async || Async->VerifyTargetOnGrid_Internal(Handle, ServerFrame, TargetPosition, TargetRotation, TargetLinVel, TargetAngVelDeg)
```

<a id="sym-1346032"></a>

## FPhysicsReplicationQuantizationAsync::IsHandleManaged_Internal

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsReplicationQuantization.cpp, строка 519 · function

```
bool FPhysicsReplicationQuantizationAsync::IsHandleManaged_Internal(Chaos::FConstPhysicsObjectHandle Handle) const
```

AST · строки 519–522

```
521 Возвращает PhysicsReplicationQuantizationCVars::bEnabled && Profiles_Internal.Contains(Handle)
```

<a id="sym-1346033"></a>

## FPhysicsReplicationQuantizationAsync::IsHandleRegistered_Internal

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsReplicationQuantization.cpp, строка 524 · function

```
bool FPhysicsReplicationQuantizationAsync::IsHandleRegistered_Internal(Chaos::FConstPhysicsObjectHandle Handle) const
```

Возвращает результат Profiles_Internal.Contains с аргументами Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 524–527

```
526 Возвращает Profiles_Internal.Contains(Handle)
```

<a id="sym-1346034"></a>

## __anonae2067440311::VerifyVectorAxis

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsReplicationQuantization.cpp, строка 537 · function

```
bool __anonae2067440311::VerifyVectorAxis(const TCHAR * NameStr,Chaos::FConstPhysicsObjectHandle Handle,const TCHAR * AxisLabel,int32 Scale,const FVector & Value,FPhysicsReplicationQuantizationAsync::EVerificationState & State,uint32 & TestsAttempted)
```

AST · строки 537–589

```
542 Операция — using EState = FPhysicsReplicationQuantizationAsync::EVerificationState;
544 Если (Scale == 0 || State != EState::Unverified)
546   Возвращает true
548 Если (Value.IsNearlyZero())
550   Возвращает true
553 Операция — TestsAttempted++
555 Объявляет — auto ScaleOf = [Scale](double V) -> double { return V * static_cast<double>(Scale); };
556 Объявляет — auto OnGrid = [&ScaleOf](double V) -> bool { const double Scaled = ScaleOf(V); const double Rounded = FMath::RoundToDouble(Scaled); return FMath::Abs(Scaled - Rounded) <= 1e-3; };
563 Если (!OnGrid(Value.X) || !OnGrid(Value.Y) || !OnGrid(Value.Z))
565   Записывает в State значение EState::MismatchReported
566   Объявляет — const double SX = ScaleOf(Value.X);
567   Объявляет — const double SY = ScaleOf(Value.Y);
568   Объявляет — const double SZ = ScaleOf(Value.Z);
569   Вызывает UE_LOGF(LogPhysicsReplicationQuantization, Error, "[PRQ] %ls wire grid drift for %ls (handle %p): target (%.10f, %.10f, %.10f) is not on the assumed 1/%d grid. Scaled values: (%.6f, %.6f, %.6f).", AxisLabel, NameStr, Handle, Value.X, Value.Y, Value.Z, Scale, SX, SY, SZ)
572   Вызывает ensureMsgf(false, TEXT("[PRQ] %s wire grid drift (Scale=%d)"), AxisLabel, Scale)
573   Возвращает false
577 Объявляет — const int64 IX = static_cast<int64>(FMath::RoundToDouble(ScaleOf(Value.X)));
578 Объявляет — const int64 IY = static_cast<int64>(FMath::RoundToDouble(ScaleOf(Value.Y)));
579 Объявляет — const int64 IZ = static_cast<int64>(FMath::RoundToDouble(ScaleOf(Value.Z)));
580 Если (((IX | IY | IZ) & int64(1)) != 0)
582   Записывает в State значение EState::Verified
583   Если (PhysicsReplicationQuantizationCVars::bLogEnabled && PhysicsReplicationQuantizationCVars::LogVerbosity >= 1)
585     Вызывает UE_LOGF(LogPhysicsReplicationQuantization, Log, "[PRQ] %ls wire grid verified for %ls (handle %p, Scale=%d)", AxisLabel, NameStr, Handle, Scale)
588 Возвращает true
```

<a id="sym-1346035"></a>

## __anonae2067440311::VerifyVectorAxis::__anonae2067440402

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsReplicationQuantization.cpp, строка 555 · function

```
double __anonae2067440311::VerifyVectorAxis::__anonae2067440402(double V)
```

Лямбда AST · строки 555–555

```
555 Захват лямбды — [Scale]
555 Возвращает V * static_cast<double>(Scale)
```

<a id="sym-1346036"></a>

## __anonae2067440311::VerifyVectorAxis::__anonae2067440502

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsReplicationQuantization.cpp, строка 557 · function

```
bool __anonae2067440311::VerifyVectorAxis::__anonae2067440502(double V)
```

Лямбда AST · строки 557–561

```
556 Захват лямбды — [&ScaleOf]
558 Объявляет — const double Scaled = ScaleOf(V);
559 Объявляет — const double Rounded = FMath::RoundToDouble(Scaled);
560 Возвращает FMath::Abs(Scaled - Rounded) <= 1e-3
```

<a id="sym-1346037"></a>

## FPhysicsReplicationQuantizationAsync::VerifyTargetOnGrid_Internal

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsReplicationQuantization.cpp, строка 592 · function

```
bool FPhysicsReplicationQuantizationAsync::VerifyTargetOnGrid_Internal(Chaos::FConstPhysicsObjectHandle Handle,int32 ServerFrame,const FVector & TargetPosition,const FQuat & TargetRotation,const FVector & TargetLinVel,const FVector & TargetAngVelDeg)
```

AST · строки 592–712

```
597 Если (!PhysicsReplicationQuantizationCVars::bEnabled)
599   Возвращает true
602 Объявляет — FProfileSlot* Slot = Profiles_Internal.Find(Handle);
603 Если (!Slot)
605   Возвращает true
608 Объявляет — const TCHAR* NameStr = Slot->DebugName.IsEmpty() ? TEXT("?") : *Slot->DebugName;
609 Объявляет — bool bAllOk = true;
613 Если (PhysicsReplicationQuantizationCVars::bLogEnabled && PhysicsReplicationQuantizationCVars::LogVerbosity >= 2)
615   Объявляет — const bool bLogP = PhysicsReplicationQuantizationCVars::bLogLocation && Slot->Profile.Location.Scale != 0;
616   Объявляет — const bool bLogQ = PhysicsReplicationQuantizationCVars::bLogRotation && Slot->Profile.RotationMode != FQuantizationProfile::ERotationMode::None;
617   Объявляет — const bool bLogV = PhysicsReplicationQuantizationCVars::bLogLinearVel && Slot->Profile.LinearVelocity.Scale != 0;
618   Объявляет — const bool bLogW = PhysicsReplicationQuantizationCVars::bLogAngularVel && Slot->Profile.AngularVelocity.Scale != 0;
619   Если (bLogP || bLogQ || bLogV || bLogW)
621     Объявляет — const int32 AlignedServerFrame = ServerFrame - 1;
622     Объявляет — const int32 LocalFrame = AlignedServerFrame - UE::NetworkPhysicsUtils::GetNetworkPhysicsTickOffset_Internal(GetSolver());
623     Объявляет — const TCHAR* RoleStr = bIsServer_Internal ? TEXT("Server") : TEXT("Client");
625     Если (bLogP)
627       Вызывает UE_LOGF(LogPhysicsReplicationQuantization, Log, "\t[PRQ] Recv LocalFrame=%d ServerFrame=%d Role=%ls Name=%ls Handle=%p P: target=(%.6f,%.6f,%.6f)", LocalFrame, AlignedServerFrame, RoleStr, NameStr, Handle, TargetPosition.X, TargetPosition.Y, TargetPosition.Z)
631     Если (bLogQ)
633       Объявляет — const FQuat QLog = CanonicalizeQuatForLog(TargetRotation);
634       Вызывает UE_LOGF(LogPhysicsReplicationQuantization, Log, "\t[PRQ] Recv LocalFrame=%d ServerFrame=%d Role=%ls Name=%ls Handle=%p Q(xyzw): target=(%.9f,%.9f,%.9f,%.9f)", LocalFrame, AlignedServerFrame, RoleStr, NameStr, Handle, QLog.X, QLog.Y, QLog.Z, QLog.W)
638     Если (bLogV)
640       Вызывает UE_LOGF(LogPhysicsReplicationQuantization, Log, "\t[PRQ] Recv LocalFrame=%d ServerFrame=%d Role=%ls Name=%ls Handle=%p V: target=(%.6f,%.6f,%.6f)", LocalFrame, AlignedServerFrame, RoleStr, NameStr, Handle, TargetLinVel.X, TargetLinVel.Y, TargetLinVel.Z)
644     Если (bLogW)
646       Вызывает UE_LOGF(LogPhysicsReplicationQuantization, Log, "\t[PRQ] Recv LocalFrame=%d ServerFrame=%d Role=%ls Name=%ls Handle=%p W(deg/s): target=(%.6f,%.6f,%.6f)", LocalFrame, AlignedServerFrame, RoleStr, NameStr, Handle, TargetAngVelDeg.X, TargetAngVelDeg.Y, TargetAngVelDeg.Z)
654 Обновляет bAllOk операцией &= с VerifyVectorAxis(NameStr, Handle, TEXT("Location"), Slot->Profile.Location.Scale, TargetPosition, Slot->LocationVerifyState, Slot->LocationTestsAttempted)
655 Обновляет bAllOk операцией &= с VerifyVectorAxis(NameStr, Handle, TEXT("LinVel"), Slot->Profile.LinearVelocity.Scale, TargetLinVel, Slot->LinVelVerifyState, Slot->LinVelTestsAttempted)
656 Обновляет bAllOk операцией &= с VerifyVectorAxis(NameStr, Handle, TEXT("AngVel"), Slot->Profile.AngularVelocity.Scale, TargetAngVelDeg, Slot->AngVelVerifyState, Slot->AngVelTestsAttempted)
659 Объявляет — const FQuantizationProfile::ERotationMode RotMode = Slot->Profile.RotationMode;
660 Если (RotMode != FQuantizationProfile::ERotationMode::None && Slot->RotationVerifyState == EVerificationState::Unverified)
663   Объявляет — const FRotator Eul = TargetRotation.Rotator();
664   Если (!FMath::IsNearlyZero(Eul.Pitch) || !FMath::IsNearlyZero(Eul.Yaw) || !FMath::IsNearlyZero(Eul.Roll))
666     Операция — Slot->RotationTestsAttempted++
669     Объявляет — const double Step = (RotMode == FQuantizationProfile::ERotationMode::Euler16Bit) ? (360.0 / 65536.0) : (360.0 / 256.0);
670     Объявляет — auto OnGrid = [Step](double Deg) -> bool { const double Scaled = Deg / Step; const double Rounded = FMath::RoundToDouble(Scaled); return FMath::Abs(Scaled - Rounded) <= 1e-2; };
677     Если (!OnGrid(Eul.Pitch) || !OnGrid(Eul.Yaw) || !OnGrid(Eul.Roll))
679       Записывает в Slot->RotationVerifyState значение EVerificationState::MismatchReported
680       Вызывает UE_LOGF(LogPhysicsReplicationQuantization, Error, "[PRQ] Rotation wire grid drift for %ls (handle %p). Target euler (%.6f, %.6f, %.6f) does not round trip through compress and decompress (mode=%d).", NameStr, Handle, Eul.Pitch, Eul.Yaw, Eul.Roll, (int32)RotMode)
683       Вызывает ensureMsgf(false, TEXT("[PRQ] Rotation wire grid drift (Mode=%d)"), (int32)RotMode)
684       Записывает в bAllOk значение false
686     Иначе
690       Объявляет — bool bDiscriminating = true;
691       Если (RotMode == FQuantizationProfile::ERotationMode::Euler16Bit)
693         Объявляет — const uint16 P = FRotator::CompressAxisToShort(Eul.Pitch);
694         Объявляет — const uint16 Y = FRotator::CompressAxisToShort(Eul.Yaw);
695         Объявляет — const uint16 R = FRotator::CompressAxisToShort(Eul.Roll);
696         Записывает в bDiscriminating значение ((P | Y | R) & uint16(0xFF)) != 0
699       Если (bDiscriminating)
701         Записывает в Slot->RotationVerifyState значение EVerificationState::Verified
702         Если (PhysicsReplicationQuantizationCVars::bLogEnabled && PhysicsReplicationQuantizationCVars::LogVerbosity >= 1)
704           Вызывает UE_LOGF(LogPhysicsReplicationQuantization, Log, "[PRQ] Rotation wire grid verified for %ls (handle %p, Mode=%d)", NameStr, Handle, (int32)RotMode)
711 Возвращает bAllOk
```

<a id="sym-1346038"></a>

## FPhysicsReplicationQuantizationAsync::VerifyTargetOnGrid_Internal::__anonae2067440602

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsReplicationQuantization.cpp, строка 671 · function

```
bool FPhysicsReplicationQuantizationAsync::VerifyTargetOnGrid_Internal::__anonae2067440602(double Deg)
```

Лямбда AST · строки 671–675

```
670 Захват лямбды — [Step]
672 Объявляет — const double Scaled = Deg / Step;
673 Объявляет — const double Rounded = FMath::RoundToDouble(Scaled);
674 Возвращает FMath::Abs(Scaled - Rounded) <= 1e-2
```

<a id="sym-1346039"></a>

## FPhysicsReplicationQuantizationAsync::NotifySlotPreRemove_Internal

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsReplicationQuantization.cpp, строка 714 · function

```
void FPhysicsReplicationQuantizationAsync::NotifySlotPreRemove_Internal(Chaos::FConstPhysicsObjectHandle Handle)
```

AST · строки 714–748

```
716 Объявляет — const FProfileSlot* Slot = Profiles_Internal.Find(Handle);
717 Если (!Slot)
719   Завершает вызов без значения
722 Объявляет — const TCHAR* NameStr = Slot->DebugName.IsEmpty() ? TEXT("?") : *Slot->DebugName;
724 Объявляет — auto ReportIfStuck = [&](EVerificationState State, uint32 Tests, const TCHAR* AxisClass, int32 ScaleOrMode) { if (State != EVerificationState::Unverified || Tests < GVerifyConcludeAfterSamples) { return; } const FString Key = FString::Printf(TEXT("%s|%s"), *Slot->DebugName, AxisClass); if (UnverifiedReportedNames_Internal.Contains(Key)) { return; } UnverifiedReportedNames_Internal.Add(Key); UE_LOGF(LogPhysicsReplicationQuantization, Error, "[PRQ] %ls wire grid never discriminated for %ls after %u non trivial targets. The network is likely using a coarser quantization than the actor's profile claims (assumed 1/%d).", AxisClass, NameStr, Tests, ScaleOrMode); ensureMsgf(false, TEXT("[PRQ] %s grid never discriminated (likely coarser wire)"), AxisClass); };
744 Вызывает ReportIfStuck(Slot->LocationVerifyState, Slot->LocationTestsAttempted, TEXT("Location"), Slot->Profile.Location.Scale)
745 Вызывает ReportIfStuck(Slot->RotationVerifyState, Slot->RotationTestsAttempted, TEXT("Rotation"), (int32)Slot->Profile.RotationMode)
746 Вызывает ReportIfStuck(Slot->LinVelVerifyState, Slot->LinVelTestsAttempted, TEXT("LinVel"), Slot->Profile.LinearVelocity.Scale)
747 Вызывает ReportIfStuck(Slot->AngVelVerifyState, Slot->AngVelTestsAttempted, TEXT("AngVel"), Slot->Profile.AngularVelocity.Scale)
```

<a id="sym-1346040"></a>

## FPhysicsReplicationQuantizationAsync::NotifySlotPreRemove_Internal::__anonae2067440702

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsReplicationQuantization.cpp, строка 725 · function

```
FPhysicsReplicationQuantizationAsync::NotifySlotPreRemove_Internal::__anonae2067440702(EVerificationState State, uint32 Tests, const TCHAR* AxisClass, int32 ScaleOrMode)
```

Лямбда AST · строки 725–742

```
724 Захват лямбды — [&]
726 Если (State != EVerificationState::Unverified || Tests < GVerifyConcludeAfterSamples)
728   Завершает вызов без значения
731 Объявляет — const FString Key = FString::Printf(TEXT("%s|%s"), *Slot->DebugName, AxisClass);
732 Если (UnverifiedReportedNames_Internal.Contains(Key))
734   Завершает вызов без значения
736 Вызывает UnverifiedReportedNames_Internal.Add(Key)
738 Вызывает UE_LOGF(LogPhysicsReplicationQuantization, Error, "[PRQ] %ls wire grid never discriminated for %ls after %u non trivial targets. The network is likely using a coarser quantization than the actor's profile claims (assumed 1/%d).", AxisClass, NameStr, Tests, ScaleOrMode)
741 Вызывает ensureMsgf(false, TEXT("[PRQ] %s grid never discriminated (likely coarser wire)"), AxisClass)
```

<a id="sym-1346041"></a>

## FPhysicsReplicationQuantizationAsync::ProcessAsyncInputs

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsReplicationQuantization.cpp, строка 750 · function

```
void FPhysicsReplicationQuantizationAsync::ProcessAsyncInputs()
```

AST · строки 750–776

```
752 Если (const FQuantizationAsyncInput* Input = GetConsumerInput_Internal())
754   Перебор — for (const FQuantizationAsyncInput::FAdd& Add : Input->Adds)
756     Если (Add.Handle)
758       Объявляет — FProfileSlot& Slot = Profiles_Internal.FindOrAdd(Add.Handle);
759       Записывает в Slot.Profile значение Add.Profile
760       Если (!Add.DebugName.IsEmpty())
762         Записывает в Slot.DebugName значение Add.DebugName
766   Перебор — for (Chaos::FConstPhysicsObjectHandle Handle : Input->Removes)
768     Вызывает NotifySlotPreRemove_Internal(Handle)
769     Вызывает Profiles_Internal.Remove(Handle)
771   Если (Input->SetIsServer.IsSet())
773     Записывает в bIsServer_Internal значение *Input->SetIsServer
```

<a id="sym-1346042"></a>

## FPhysicsReplicationQuantizationAsync::OnPreSimulate_Internal

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsReplicationQuantization.cpp, строка 778 · function

```
void FPhysicsReplicationQuantizationAsync::OnPreSimulate_Internal()
```

Передаёт управление ProcessAsyncInputs без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 778–782

```
781 Вызывает ProcessAsyncInputs()
```

<a id="sym-1346043"></a>

## FPhysicsReplicationQuantizationAsync::FirstPreResimStep_Internal

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsReplicationQuantization.cpp, строка 784 · function

```
void FPhysicsReplicationQuantizationAsync::FirstPreResimStep_Internal(int32)
```

AST · строки 784–791

```
789 Вызывает EmitCallerHeaderLog_Internal(TEXT("FirstPreResimStep"), /*FrameLabelDelta=*/-1)
790 Вызывает ForceSnapAllRegistered_Internal(/*bIncludeCurrentXR=*/true, /*bAllowLogging=*/true, /*FrameLabelDelta=*/-1)
```

<a id="sym-1346044"></a>

## FPhysicsReplicationQuantizationAsync::OnPostSolve_Internal

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsReplicationQuantization.cpp, строка 793 · function

```
void FPhysicsReplicationQuantizationAsync::OnPostSolve_Internal()
```

AST · строки 793–798

```
796 Вызывает EmitCallerHeaderLog_Internal(TEXT("PostSolve"))
797 Вызывает ForceSnapAllRegistered_Internal(/*bIncludeCurrentXR=*/false, /*bAllowLogging=*/true)
```

<a id="sym-1346045"></a>

## FPhysicsReplicationQuantizationAsync::OnPhysicsObjectUnregistered_Internal

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsReplicationQuantization.cpp, строка 800 · function

```
void FPhysicsReplicationQuantizationAsync::OnPhysicsObjectUnregistered_Internal(Chaos::FConstPhysicsObjectHandle PhysicsObject)
```

AST · строки 800–804

```
802 Вызывает NotifySlotPreRemove_Internal(PhysicsObject)
803 Вызывает Profiles_Internal.Remove(PhysicsObject)
```

<a id="sym-1346046"></a>

## FPhysicsReplicationQuantizationAsync::EmitCallerHeaderLog_Internal

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsReplicationQuantization.cpp, строка 806 · function

```
void FPhysicsReplicationQuantizationAsync::EmitCallerHeaderLog_Internal(const TCHAR * CallerName,int32 FrameLabelDelta)
```

AST · строки 806–843

```
808 Если (!PhysicsReplicationQuantizationCVars::bLogEnabled || PhysicsReplicationQuantizationCVars::LogVerbosity < 2)
810   Завершает вызов без значения
812 Если (!PhysicsReplicationQuantizationCVars::bLogLocation && !PhysicsReplicationQuantizationCVars::bLogRotation && !PhysicsReplicationQuantizationCVars::bLogLinearVel && !PhysicsReplicationQuantizationCVars::bLogAngularVel)
817   Завершает вызов без значения
820 Объявляет — int32 PhysicsFrame = INDEX_NONE;
821 Объявляет — int32 ServerFrame = INDEX_NONE;
822 Объявляет — bool bResim = false;
823 Если (Chaos::FPBDRigidsSolver* RigidsSolver = static_cast<Chaos::FPBDRigidsSolver*>(GetSolver()))
825   Записывает в PhysicsFrame значение RigidsSolver->GetCurrentFrame() + FrameLabelDelta
826   Записывает в ServerFrame значение PhysicsFrame + UE::NetworkPhysicsUtils::GetNetworkPhysicsTickOffset_Internal(RigidsSolver)
827   Если (RigidsSolver->GetEvolution())
829     Записывает в bResim значение RigidsSolver->GetEvolution()->IsResimming()
833 Объявляет — const int32 EveryN = FMath::Max(PhysicsReplicationQuantizationCVars::LogEveryNFrames, 1);
834 Если (EveryN > 1 && (PhysicsFrame % EveryN) != 0)
836   Завершает вызов без значения
839 Объявляет — const TCHAR* RoleStr = bIsServer_Internal ? TEXT("Server") : TEXT("Client");
841 Вызывает UE_LOGF(LogPhysicsReplicationQuantization, Log, "[PRQ] Caller=%ls LocalFrame=%d ServerFrame=%d Role=%ls Resim=%d", CallerName, PhysicsFrame, ServerFrame, RoleStr, bResim ? 1 : 0)
```

<a id="sym-1346047"></a>

## FPhysicsReplicationQuantizationAsync::ForceSnapAllRegistered_Internal

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsReplicationQuantization.cpp, строка 845 · function

```
void FPhysicsReplicationQuantizationAsync::ForceSnapAllRegistered_Internal(bool bIncludeCurrentXR,bool bAllowLogging,int32 FrameLabelDelta)
```

AST · строки 845–1035

```
847 Объявляет — const bool bSnapEnabled = PhysicsReplicationQuantizationCVars::bEnabled;
850 Объявляет — bool bLogP = false;
851 Объявляет — bool bLogQ = false;
852 Объявляет — bool bLogV = false;
853 Объявляет — bool bLogW = false;
854 Если (bAllowLogging && PhysicsReplicationQuantizationCVars::bLogEnabled && PhysicsReplicationQuantizationCVars::LogVerbosity >= 2)
856   Записывает в bLogP значение PhysicsReplicationQuantizationCVars::bLogLocation
857   Записывает в bLogQ значение PhysicsReplicationQuantizationCVars::bLogRotation
858   Записывает в bLogV значение PhysicsReplicationQuantizationCVars::bLogLinearVel
859   Записывает в bLogW значение PhysicsReplicationQuantizationCVars::bLogAngularVel
861 Объявляет — const bool bAnyLog = bLogP || bLogQ || bLogV || bLogW;
862 Если (!bSnapEnabled && !bAnyLog)
864   Завершает вызов без значения
867 Объявляет — const bool bCVarLoc = PhysicsReplicationQuantizationCVars::bSnapLocation;
868 Объявляет — const bool bCVarRot = PhysicsReplicationQuantizationCVars::bSnapRotation;
869 Объявляет — const bool bCVarLin = PhysicsReplicationQuantizationCVars::bSnapLinearVel;
870 Объявляет — const bool bCVarAng = PhysicsReplicationQuantizationCVars::bSnapAngularVel;
873 Объявляет — int32 PhysicsFrame = INDEX_NONE;
874 Объявляет — int32 ServerFrame = INDEX_NONE;
875 Объявляет — bool bResim = false;
876 Если (bAnyLog)
878   Если (Chaos::FPBDRigidsSolver* RigidsSolver = static_cast<Chaos::FPBDRigidsSolver*>(GetSolver()))
880     Записывает в PhysicsFrame значение RigidsSolver->GetCurrentFrame() + FrameLabelDelta
882     Записывает в ServerFrame значение PhysicsFrame + UE::NetworkPhysicsUtils::GetNetworkPhysicsTickOffset_Internal(RigidsSolver)
883     Если (RigidsSolver->GetEvolution())
885       Записывает в bResim значение RigidsSolver->GetEvolution()->IsResimming()
891 Если (bAnyLog)
893   Объявляет — const int32 EveryN = FMath::Max(PhysicsReplicationQuantizationCVars::LogEveryNFrames, 1);
894   Если (EveryN > 1 && (PhysicsFrame % EveryN) != 0)
896     Записывает в bLogP значение bLogQ = bLogV = bLogW = false
900 Если (!bSnapEnabled && !bLogP && !bLogQ && !bLogV && !bLogW)
902   Завершает вызов без значения
905 Объявляет — const int32 ResimFlag = bResim ? 1 : 0;
906 Объявляет — const TCHAR* RoleStr = bIsServer_Internal ? TEXT("Server") : TEXT("Client");
908 Объявляет — Chaos::FReadPhysicsObjectInterface_Internal Interface = Chaos::FPhysicsObjectInternalInterface::GetRead();
910 Перебор — for (const TPair<Chaos::FConstPhysicsObjectHandle, FProfileSlot>& Pair : Profiles_Internal)
912   Объявляет — Chaos::FPBDRigidParticleHandle* Rigid = Interface.GetRigidParticle(Pair.Key);
913   Если (!Rigid)
915     Переходит к следующей итерации — continue;
919   Объявляет — const Chaos::EObjectStateType State = Rigid->ObjectState();
920   Если (State != Chaos::EObjectStateType::Dynamic && State != Chaos::EObjectStateType::Sleeping)
922     Переходит к следующей итерации — continue;
925   Объявляет — const FQuantizationProfile& Profile = Pair.Value.Profile;
926   Объявляет — const TCHAR* NameStr = Pair.Value.DebugName.IsEmpty() ? TEXT("?") : *Pair.Value.DebugName;
932   Если (Profile.Location.Scale != 0)
935     Объявляет — const FVector PreP = Rigid->GetP();
936     Объявляет — FVector P = PreP;
937     Если (bSnapEnabled && bCVarLoc)
939       Если (QuantizeVectorWithGrid(P, Profile.Location))
941         Вызывает Rigid->SetP(P)
943       Если (bIncludeCurrentXR)
945         Объявляет — FVector X = Rigid->GetX();
946         Если (QuantizeVectorWithGrid(X, Profile.Location))
948           Вызывает Rigid->SetX(X)
952     Если (bLogP)
955       Объявляет — const FVector PostP = Rigid->GetP();
956       Объявляет — const FVector DiffP = PostP - PreP;
957       Вызывает UE_LOGF(LogPhysicsReplicationQuantization, Log, "\t[PRQ] LocalFrame=%d ServerFrame=%d Role=%ls Resim=%d Name=%ls Handle=%p P: pre=(%.6f,%.6f,%.6f) post=(%.6f,%.6f,%.6f) diff=(%.6f,%.6f,%.6f) |diff|=%.6f", PhysicsFrame, ServerFrame, RoleStr, ResimFlag, NameStr, Pair.Key, PreP.X, PreP.Y, PreP.Z, PostP.X, PostP.Y, PostP.Z, DiffP.X, DiffP.Y, DiffP.Z, DiffP.Size())
964   Если (Profile.RotationMode != FQuantizationProfile::ERotationMode::None)
967     Объявляет — const FQuat PreQ = Rigid->GetQ();
968     Если (bSnapEnabled && bCVarRot)
970       Объявляет — const FQuat PostQ = QuantizeRotation(PreQ, Profile.RotationMode);
971       Вызывает Rigid->SetQ(PostQ)
972       Если (bIncludeCurrentXR)
974         Вызывает Rigid->SetR(QuantizeRotation(Rigid->GetR(), Profile.RotationMode))
977     Если (bLogQ)
980       Объявляет — const FQuat PreQLog = CanonicalizeQuatForLog(PreQ);
981       Объявляет — const FQuat PostQLog = CanonicalizeQuatForLog(Rigid->GetQ());
982       Объявляет — const FQuat DiffQ(PostQLog.X - PreQLog.X, PostQLog.Y - PreQLog.Y, PostQLog.Z - PreQLog.Z, PostQLog.W - PreQLog.W);
983       Вызывает UE_LOGF(LogPhysicsReplicationQuantization, Log, "\t[PRQ] LocalFrame=%d ServerFrame=%d Role=%ls Resim=%d Name=%ls Handle=%p Q(xyzw): pre=(%.9f,%.9f,%.9f,%.9f) post=(%.9f,%.9f,%.9f,%.9f) diff=(%.9f,%.9f,%.9f,%.9f)", PhysicsFrame, ServerFrame, RoleStr, ResimFlag, NameStr, Pair.Key, PreQLog.X, PreQLog.Y, PreQLog.Z, PreQLog.W, PostQLog.X, PostQLog.Y, PostQLog.Z, PostQLog.W, DiffQ.X, DiffQ.Y, DiffQ.Z, DiffQ.W)
990   Если (Profile.LinearVelocity.Scale != 0)
992     Объявляет — const FVector PreV = Rigid->GetV();
993     Объявляет — FVector V = PreV;
994     Если (bSnapEnabled && bCVarLin)
996       Если (QuantizeVectorWithGrid(V, Profile.LinearVelocity))
998         Вызывает Rigid->SetV(V)
1001     Если (bLogV)
1003       Объявляет — const FVector PostV = Rigid->GetV();
1004       Объявляет — const FVector DiffV = PostV - PreV;
1005       Вызывает UE_LOGF(LogPhysicsReplicationQuantization, Log, "\t[PRQ] LocalFrame=%d ServerFrame=%d Role=%ls Resim=%d Name=%ls Handle=%p V: pre=(%.6f,%.6f,%.6f) post=(%.6f,%.6f,%.6f) diff=(%.6f,%.6f,%.6f) |diff|=%.6f", PhysicsFrame, ServerFrame, RoleStr, ResimFlag, NameStr, Pair.Key, PreV.X, PreV.Y, PreV.Z, PostV.X, PostV.Y, PostV.Z, DiffV.X, DiffV.Y, DiffV.Z, DiffV.Size())
1012   Если (Profile.AngularVelocity.Scale != 0)
1015     Объявляет — const FVector PreWDeg = FMath::RadiansToDegrees(Rigid->GetW());
1016     Объявляет — FVector WDeg = PreWDeg;
1017     Если (bSnapEnabled && bCVarAng)
1019       Если (QuantizeVectorWithGrid(WDeg, Profile.AngularVelocity))
1021         Вызывает Rigid->SetW(FMath::DegreesToRadians(WDeg))
1024     Если (bLogW)
1026       Объявляет — const FVector PostWDeg = FMath::RadiansToDegrees(Rigid->GetW());
1027       Объявляет — const FVector DiffWDeg = PostWDeg - PreWDeg;
1028       Вызывает UE_LOGF(LogPhysicsReplicationQuantization, Log, "\t[PRQ] LocalFrame=%d ServerFrame=%d Role=%ls Resim=%d Name=%ls Handle=%p W(deg/s): pre=(%.6f,%.6f,%.6f) post=(%.6f,%.6f,%.6f) diff=(%.6f,%.6f,%.6f) |diff|=%.6f", PhysicsFrame, ServerFrame, RoleStr, ResimFlag, NameStr, Pair.Key, PreWDeg.X, PreWDeg.Y, PreWDeg.Z, PostWDeg.X, PostWDeg.Y, PostWDeg.Z, DiffWDeg.X, DiffWDeg.Y, DiffWDeg.Z, DiffWDeg.Size())
```

<a id="sym-1346048"></a>

## UPhysicsSettings::UPhysicsSettings

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsSettings.cpp, строка 14 · function

```
UPhysicsSettings::UPhysicsSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–39

```
15 Инициализирует — : Super(ObjectInitializer) , LockedAxis_DEPRECATED(ESettingsLockedAxis::Invalid) , bSuppressFaceRemapTable(false) , bDisableActiveActors(false) , AnimPhysicsMinDeltaTime(0.f) , bSimulateAnimPhysicsAfterReset(false) , MinPhysicsDeltaTime(UE_SMALL_NUMBER) , MaxPhysicsDeltaTime(1.f / 30.f) , bSubstepping(false) , bTickPhysicsAsync(false) , AsyncFixedTimeStepSize(1.f / 30.f) , MaxSubstepDeltaTime(1.f / 60.f) , MaxSubsteps(6) , SyncSceneSmoothingFactor(0.0f) , InitialAverageFrameRate(1.f / 60.f) , PhysXTreeRebuildRate(10) , MinDeltaVelocityForHitEvents(0.f) , bPartialIslandSleep(false) , MomentumPropagation(0.3f) , PostStepWakeThreshold(20.0f) , MinimumMotionless(0.1f) , LinearWakeThresholdMultiplier(10.0f) , AngularWakeThresholdMultiplier(10.0f)
38 Пустое тело функции.
```

<a id="sym-1346049"></a>

## UPhysicsSettings::PostInitProperties

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsSettings.cpp, строка 41 · function

```
void UPhysicsSettings::PostInitProperties()
```

AST · строки 41–103

```
43 Вызывает Super::PostInitProperties()
44 Ветка препроцессора — #if WITH_EDITOR
45   Вызывает LoadSurfaceType()
47   Если (IsTemplate())
49     Вызывает ImportConsoleVariableValues()
53 Если (PhysicsPrediction.bEnablePhysicsResimulation_DEPRECATED)
55   Записывает в PhysicsPrediction.bEnablePhysicsHistoryCapture значение true
58 Если (PhysicsPrediction.ResimulationErrorThreshold_DEPRECATED > 0.0f)
60   Записывает в PhysicsPrediction.ResimulationSettings.bEnableResimulationErrorPositionThreshold значение true
61   Записывает в PhysicsPrediction.ResimulationSettings.ResimulationErrorPositionThreshold значение PhysicsPrediction.ResimulationErrorThreshold_DEPRECATED
64 Если (LockedAxis_DEPRECATED == static_cast<ESettingsLockedAxis::Type>(-1))
66   Записывает в LockedAxis_DEPRECATED значение ESettingsLockedAxis::Invalid
69 Если (LockedAxis_DEPRECATED != ESettingsLockedAxis::Invalid)
71   Если (LockedAxis_DEPRECATED == ESettingsLockedAxis::None)
73     Записывает в DefaultDegreesOfFreedom значение ESettingsDOF::Full3D
75   Иначе
75     Если (LockedAxis_DEPRECATED == ESettingsLockedAxis::X)
77       Записывает в DefaultDegreesOfFreedom значение ESettingsDOF::YZPlane
79     Иначе
79       Если (LockedAxis_DEPRECATED == ESettingsLockedAxis::Y)
81         Записывает в DefaultDegreesOfFreedom значение ESettingsDOF::XZPlane
83       Иначе
83         Если (LockedAxis_DEPRECATED == ESettingsLockedAxis::Z)
85           Записывает в DefaultDegreesOfFreedom значение ESettingsDOF::XYPlane
88   Записывает в LockedAxis_DEPRECATED значение ESettingsLockedAxis::Invalid
93 Если (ChaosSettings.DefaultThreadingModel == EChaosThreadingMode::DedicatedThread)
95   Записывает в ChaosSettings.DefaultThreadingModel значение EChaosThreadingMode::TaskGraph
99 Если (UPhysicsSettings::Get() == this)
101   Вызывает UPhysicsSettingsCore::SetDefaultSettings(this)
```

<a id="sym-1346050"></a>

## UPhysicsSettings::CanEditChange

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsSettings.cpp, строка 106 · function

```
bool UPhysicsSettings::CanEditChange(const FProperty * Property) const
```

AST · строки 106–119

```
108 Объявляет — bool bIsEditable = Super::CanEditChange(Property);
109 Если (bIsEditable && Property != NULL)
111   Объявляет — const FName Name = Property->GetFName();
112   Если (Name == TEXT("MaxPhysicsDeltaTime") || Name == TEXT("SyncSceneSmoothingFactor") || Name == TEXT("AsyncSceneSmoothingFactor") || Name == TEXT("InitialAverageFrameRate"))
114     Записывает в bIsEditable значение !bSubstepping
118 Возвращает bIsEditable
```

<a id="sym-1346051"></a>

## UPhysicsSettings::PostEditChangeProperty

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsSettings.cpp, строка 121 · function

```
void UPhysicsSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 121–159

```
123 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
125 Если (PropertyChangedEvent.Property)
127   Вызывает ExportValuesToConsoleVariables(PropertyChangedEvent.Property)
130 Объявляет — const FName PropertyName = PropertyChangedEvent.Property ? PropertyChangedEvent.Property->GetFName() : NAME_None;
131 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UPhysicsSettings, FrictionCombineMode) || PropertyName == GET_MEMBER_NAME_CHECKED(UPhysicsSettings, RestitutionCombineMode))
133   Вызывает UPhysicalMaterial::RebuildPhysicalMaterials()
135 Иначе
135   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UPhysicsSettings, DefaultDegreesOfFreedom))
137     Вызывает UMovementComponent::PhysicsLockedAxisSettingChanged()
140 Объявляет — const FName MemberName = PropertyChangedEvent.MemberProperty ? PropertyChangedEvent.MemberProperty->GetFName() : NAME_None;
141 Если (MemberName == GET_MEMBER_NAME_CHECKED(UPhysicsSettings, ChaosSettings))
143   Вызывает ChaosSettings.OnSettingsUpdated()
146 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UPhysicsSettingsCore, DefaultShapeComplexity))
148   Цикл — for(TObjectIterator<UBodySetup> It; It; ++It)
150     Объявляет — UBodySetup* Setup = *It;
151     Вызывает check(Setup)
153     Если (Setup->bCreatedPhysicsMeshes)
155       Вызывает Setup->InvalidatePhysicsData()
```

<a id="sym-1346052"></a>

## UPhysicsSettings::LoadSurfaceType

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsSettings.cpp, строка 161 · function

```
void UPhysicsSettings::LoadSurfaceType()
```

AST · строки 161–193

```
165 Объявляет — UEnum * Enum = StaticEnum<EPhysicalSurface>();
167 Вызывает check(Enum)
169 Объявляет — const FString KeyName = "DisplayName";
170 Объявляет — const FString HiddenMeta = "Hidden";
171 Объявляет — const FString UnusedDisplayName = "Unused";
174 Цикл — for(int32 EnumIndex=1; EnumIndex<Enum->NumEnums(); ++EnumIndex)
179   Если (!Enum->HasMetaData(*HiddenMeta, EnumIndex))
181     Вызывает Enum->SetMetaData(*HiddenMeta, TEXT(""), EnumIndex)
182     Вызывает Enum->SetMetaData(*KeyName, *UnusedDisplayName, EnumIndex)
186 Цикл — for(auto Iter=PhysicalSurfaces.CreateConstIterator(); Iter; ++Iter)
189   Вызывает Enum->SetMetaData(*KeyName, *Iter->Name.ToString(), Iter->Type)
191   Вызывает Enum->RemoveMetaData(*HiddenMeta, Iter->Type)
```

<a id="sym-1346053"></a>

## FChaosPhysicsSettings::FChaosPhysicsSettings

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsSettings.cpp, строка 197 · function

```
FChaosPhysicsSettings::FChaosPhysicsSettings()
```

AST · строки 197–203

```
198 Инициализирует — : DefaultThreadingModel(EChaosThreadingMode::TaskGraph) , DedicatedThreadTickMode(EChaosSolverTickMode::VariableCappedWithTarget) , DedicatedThreadBufferMode(EChaosBufferMode::Double)
201 Пустое тело функции.
```

<a id="sym-1346054"></a>

## FChaosPhysicsSettings::OnSettingsUpdated

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsSettings.cpp, строка 205 · function

```
void FChaosPhysicsSettings::OnSettingsUpdated()
```

AST · строки 205–208

```
206 Пустое тело функции.
```

<a id="sym-1346055"></a>

## UPhysicsSpringComponent::UPhysicsSpringComponent

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsSpring.cpp, строка 8 · function

```
UPhysicsSpringComponent::UPhysicsSpringComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–23

```
9 Инициализирует — : Super(ObjectInitializer)
11 Записывает в PrimaryComponentTick.bCanEverTick значение true
12 Записывает в PrimaryComponentTick.TickGroup значение TG_PostPhysics
13 Записывает в bAutoActivate значение true
15 Записывает в SpringStiffness значение 25.f
16 Записывает в SpringDamping значение 3.f
17 Записывает в SpringLengthAtRest значение 100.f
18 Записывает в SpringRadius значение 10.f
19 Записывает в SpringChannel значение ECC_WorldDynamic
20 Записывает в bIgnoreSelf значение true
22 Записывает в SpringCompression значение 0
```

<a id="sym-1346056"></a>

## UPhysicsSpringComponent::SpringPositionFromLength

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsSpring.cpp, строка 24 · function

```
FVector UPhysicsSpringComponent::SpringPositionFromLength(float Length) const
```

AST · строки 24–27

```
26 Возвращает GetComponentTransform().GetLocation() + Length * GetSpringDirection()
```

<a id="sym-1346057"></a>

## UPhysicsSpringComponent::GetSpringDirection

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsSpring.cpp, строка 29 · function

```
FVector UPhysicsSpringComponent::GetSpringDirection() const
```

AST · строки 29–32

```
31 Возвращает GetComponentTransform().TransformVectorNoScale(FVector(1.f, 0.f, 0.f))
```

<a id="sym-1346058"></a>

## UPhysicsSpringComponent::GetNormalizedCompressionScalar

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsSpring.cpp, строка 34 · function

```
float UPhysicsSpringComponent::GetNormalizedCompressionScalar() const
```

AST · строки 34–38

```
36 Объявляет — const float NormalizedComprssion = SpringCompression / SpringLengthAtRest;
37 Возвращает FMath::Clamp(NormalizedComprssion, 0.f, 1.f)
```

<a id="sym-1346059"></a>

## UPhysicsSpringComponent::GetSpringCurrentEndPoint

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsSpring.cpp, строка 40 · function

```
FVector UPhysicsSpringComponent::GetSpringCurrentEndPoint() const
```

AST · строки 40–43

```
42 Возвращает SpringCompression == 0 ? GetSpringRestingPoint() : CurrentEndPoint
```

<a id="sym-1346060"></a>

## UPhysicsSpringComponent::GetSpringRestingPoint

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsSpring.cpp, строка 45 · function

```
FVector UPhysicsSpringComponent::GetSpringRestingPoint() const
```

Возвращает результат SpringPositionFromLength с аргументами SpringLengthAtRest. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает SpringPositionFromLength(SpringLengthAtRest)
```

<a id="sym-1346061"></a>

## UPhysicsSpringComponent::GetSpringCollision

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsSpring.cpp, строка 51 · function

```
UPrimitiveComponent * UPhysicsSpringComponent::GetSpringCollision(const FVector & Start,const FVector & End,float & Time) const
```

AST · строки 51–73

```
53 Объявляет — UWorld* World = GetWorld();
54 Объявляет — AActor* IgnoreActor = bIgnoreSelf ? GetOwner() : nullptr;
56 Объявляет — FCollisionQueryParams QueryParams(SCENE_QUERY_STAT(SpringComponent), true, IgnoreActor);
57 Объявляет — FHitResult Hit;
59 Объявляет — UPrimitiveComponent* CollidedComponent = nullptr;
61 Объявляет — const FVector Delta = End - Start;
62 Объявляет — const float DeltaSizeSqr = Delta.SizeSquared();
63 Если (DeltaSizeSqr > FMath::Square(UE_SMALL_NUMBER))
65   Если (bool bBlockingHit = World->SweepSingleByChannel(Hit, Start, End, FQuat::Identity, SpringChannel, FCollisionShape::MakeSphere(SpringRadius), QueryParams))
67     Записывает в CollidedComponent значение Hit.GetComponent()
68     Записывает в Time значение CollidedComponent ? Hit.Time : 1.f
72 Возвращает CollidedComponent
```

<a id="sym-1346062"></a>

## UPhysicsSpringComponent::ComputeNewSpringCompressionAndForce

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsSpring.cpp, строка 75 · function

```
FVector UPhysicsSpringComponent::ComputeNewSpringCompressionAndForce(const FVector & End,const float DeltaTime,float & NewSpringCompression) const
```

AST · строки 75–83

```
77 Объявляет — const FVector SpringDir = GetSpringDirection();
78 Объявляет — const FVector RestPoint = SpringPositionFromLength(SpringLengthAtRest);
79 Записывает в NewSpringCompression значение (End - RestPoint).Size()
81 Объявляет — const float SpringCompressionDelta = (NewSpringCompression - SpringCompression) / DeltaTime;
82 Возвращает SpringDir * ((-SpringStiffness*NewSpringCompression) + (-SpringDamping*SpringCompressionDelta))
```

<a id="sym-1346063"></a>

## UPhysicsSpringComponent::UpdateAttachedPosition

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsSpring.cpp, строка 85 · function

```
void UPhysicsSpringComponent::UpdateAttachedPosition() const
```

AST · строки 85–92

```
87 Объявляет — const FVector EndPosition = GetSpringCurrentEndPoint();
88 Перебор — for (USceneComponent* ChildComponent : GetAttachChildren())
90   Вызывает ChildComponent->SetWorldLocation(EndPosition)
```

<a id="sym-1346064"></a>

## UPhysicsSpringComponent::TickComponent

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsSpring.cpp, строка 94 · function

```
void UPhysicsSpringComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 94–122

```
96 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
98 Если (UPrimitiveComponent* BasePrimComp = Cast<UPrimitiveComponent>(GetAttachParent()))
100   Если (IsActive())
102     Объявляет — const FVector SpringStart = GetComponentTransform().GetLocation();
103     Объявляет — const FVector SpringDesiredEnd = SpringPositionFromLength(SpringLengthAtRest);
104     Объявляет — float CollisionTime = 1.f;
106     Объявляет — UPrimitiveComponent* CollideWith = GetSpringCollision(SpringStart, SpringDesiredEnd, CollisionTime);
107     Записывает в CurrentEndPoint значение FMath::Lerp(SpringStart, SpringDesiredEnd, CollisionTime)
109     Если (CollideWith)
111       Объявляет — const float Mass = BasePrimComp->GetMass();
112       Объявляет — float NewSpringCompression;
113       Объявляет — const FVector WorldForce = ComputeNewSpringCompressionAndForce(CurrentEndPoint, DeltaTime, NewSpringCompression);
115       Вызывает BasePrimComp->AddForceAtLocation(WorldForce*Mass, SpringStart, GetAttachSocketName())
116       Записывает в SpringCompression значение NewSpringCompression
119     Вызывает UpdateAttachedPosition()
```

<a id="sym-1346065"></a>

## UPhysicsThrusterComponent::UPhysicsThrusterComponent

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsThruster.cpp, строка 15 · function

```
UPhysicsThrusterComponent::UPhysicsThrusterComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–24

```
16 Инициализирует — : Super(ObjectInitializer)
18 Записывает в PrimaryComponentTick.bCanEverTick значение true
19 Записывает в PrimaryComponentTick.TickGroup значение TG_PrePhysics
20 Записывает в ThrustStrength значение 100.0
21 Ветка препроцессора — #if WITH_EDITORONLY_DATA
22   Записывает в bVisualizeComponent значение true
```

<a id="sym-1346066"></a>

## UPhysicsThrusterComponent::OnRegister

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsThruster.cpp, строка 27 · function

```
void UPhysicsThrusterComponent::OnRegister()
```

AST · строки 27–39

```
29 Вызывает Super::OnRegister()
31 Если (SpriteComponent != nullptr)
33   Вызывает SpriteComponent->SetSprite(LoadObject<UTexture2D>(NULL, TEXT("/Engine/EditorResources/S_Thruster.S_Thruster")))
34   Вызывает SpriteComponent->SetRelativeScale3D(FVector(0.5f))
35   Записывает в SpriteComponent->SpriteInfo.Category значение TEXT("Physics")
36   Записывает в SpriteComponent->SpriteInfo.DisplayName значение NSLOCTEXT("SpriteCategory", "Physics", "Physics")
37   Записывает в SpriteComponent->bIsScreenSizeScaled значение true
```

<a id="sym-1346067"></a>

## UPhysicsThrusterComponent::TickComponent

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsThruster.cpp, строка 42 · function

```
void UPhysicsThrusterComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 42–57

```
44 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
47 Если (IsActive() && GetAttachParent())
49   Объявляет — FVector WorldForce = ThrustStrength * GetComponentTransform().TransformVectorNoScale( FVector(-1.f,0.f,0.f) );
51   Объявляет — UPrimitiveComponent* BasePrimComp = Cast<UPrimitiveComponent>(GetAttachParent());
52   Если (BasePrimComp)
54     Вызывает BasePrimComp->AddForceAtLocation(WorldForce, GetComponentLocation(), NAME_None)
```

<a id="sym-1346068"></a>

## APhysicsThruster::APhysicsThruster

Source/Runtime/Engine/Private/PhysicsEngine/PhysicsThruster.cpp, строка 61 · function

```
APhysicsThruster::APhysicsThruster(const FObjectInitializer & ObjectInitializer)
```

AST · строки 61–85

```
62 Инициализирует — : Super(ObjectInitializer)
64 Записывает в ThrusterComponent значение CreateDefaultSubobject<UPhysicsThrusterComponent>(TEXT("Thruster0"))
65 Записывает в RootComponent значение ThrusterComponent
67 Ветка препроцессора — #if WITH_EDITORONLY_DATA
68   Записывает в ArrowComponent значение CreateEditorOnlyDefaultSubobject<UArrowComponent>(TEXT("ArrowComponent0"))
70   Если (!IsRunningCommandlet())
72     Если (ArrowComponent)
74       Записывает в ArrowComponent->ArrowSize значение 1.7f
75       Записывает в ArrowComponent->ArrowColor значение FColor(255, 180, 0)
77       Записывает в ArrowComponent->bTreatAsASprite значение true
78       Записывает в ArrowComponent->SpriteInfo.Category значение TEXT("Physics")
79       Записывает в ArrowComponent->SpriteInfo.DisplayName значение NSLOCTEXT("SpriteCategory", "Physics", "Physics")
80       Вызывает ArrowComponent->SetupAttachment(ThrusterComponent)
81       Записывает в ArrowComponent->bIsScreenSizeScaled значение true
```

<a id="sym-1346069"></a>

## URadialForceComponent::URadialForceComponent

Source/Runtime/Engine/Private/PhysicsEngine/RadialForceComponent.cpp, строка 19 · function

```
URadialForceComponent::URadialForceComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19–37

```
20 Инициализирует — : Super(ObjectInitializer)
22 Записывает в PrimaryComponentTick.bCanEverTick значение true
23 Записывает в PrimaryComponentTick.TickGroup значение TG_PrePhysics
24 Записывает в Radius значение 200.0f
25 Записывает в Falloff значение RIF_Constant
26 Записывает в ImpulseStrength значение 1000.0f
27 Записывает в ForceStrength значение 10.0f
28 Записывает в bAutoActivate значение true
31 Вызывает AddCollisionChannelToAffect(ECC_Pawn)
32 Вызывает AddCollisionChannelToAffect(ECC_PhysicsBody)
33 Вызывает AddCollisionChannelToAffect(ECC_Vehicle)
34 Вызывает AddCollisionChannelToAffect(ECC_Destructible)
36 Вызывает UpdateCollisionObjectQueryParams()
```

<a id="sym-1346070"></a>

## URadialForceComponent::TickComponent

Source/Runtime/Engine/Private/PhysicsEngine/RadialForceComponent.cpp, строка 39 · function

```
void URadialForceComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 39–95

```
41 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
43 Если (IsActive())
45   Объявляет — const FVector Origin = GetComponentLocation();
48   Объявляет — TArray<FOverlapResult> Overlaps;
50   Объявляет — FCollisionQueryParams Params(SCENE_QUERY_STAT(AddForceOverlap), false);
53   Если (bIgnoreOwningActor)
55     Вызывает Params.AddIgnoredActor(GetOwner())
58   Вызывает GetWorld()->OverlapMultiByObjectType(Overlaps, Origin, FQuat::Identity, CollisionObjectQueryParams, FCollisionShape::MakeSphere(Radius), Params)
63   Объявляет — TArray<UPrimitiveComponent*, TInlineAllocator<1>> AffectedComponents;
64   Вызывает AffectedComponents.Reserve(Overlaps.Num())
66   Перебор — for(FOverlapResult& OverlapResult : Overlaps)
68     Если (UPrimitiveComponent* PrimitiveComponent = OverlapResult.Component.Get())
70       Вызывает AffectedComponents.AddUnique(PrimitiveComponent)
74   Перебор — for(UPrimitiveComponent* PrimitiveComponent : AffectedComponents)
76     Вызывает PrimitiveComponent->AddRadialForce(Origin, Radius, ForceStrength, Falloff)
79     Объявляет — AActor* ComponentOwner = PrimitiveComponent->GetOwner();
80     Если (ComponentOwner)
82       Объявляет — TInlineComponentArray<UMovementComponent*> MovementComponents;
83       Вызывает ComponentOwner->GetComponents(MovementComponents)
84       Перебор — for(const auto& MovementComponent : MovementComponents)
86         Если (MovementComponent->UpdatedComponent == PrimitiveComponent)
88           Вызывает MovementComponent->AddRadialForce(Origin, Radius, ForceStrength, Falloff)
89           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1346071"></a>

## URadialForceComponent::BeginPlay

Source/Runtime/Engine/Private/PhysicsEngine/RadialForceComponent.cpp, строка 97 · function

```
void URadialForceComponent::BeginPlay()
```

AST · строки 97–102

```
99 Вызывает Super::BeginPlay()
101 Вызывает UpdateCollisionObjectQueryParams()
```

<a id="sym-1346072"></a>

## URadialForceComponent::PostLoad

Source/Runtime/Engine/Private/PhysicsEngine/RadialForceComponent.cpp, строка 104 · function

```
void URadialForceComponent::PostLoad()
```

AST · строки 104–109

```
106 Вызывает Super::PostLoad()
108 Вызывает UpdateCollisionObjectQueryParams()
```

<a id="sym-1346073"></a>

## URadialForceComponent::FireImpulse

Source/Runtime/Engine/Private/PhysicsEngine/RadialForceComponent.cpp, строка 111 · function

```
void URadialForceComponent::FireImpulse()
```

AST · строки 111–173

```
113 Объявляет — const FVector Origin = GetComponentLocation();
116 Объявляет — TArray<FOverlapResult> Overlaps;
118 Объявляет — FCollisionQueryParams Params(SCENE_QUERY_STAT(FireImpulseOverlap), false);
121 Если (bIgnoreOwningActor)
123   Вызывает Params.AddIgnoredActor(GetOwner())
126 Вызывает GetWorld()->OverlapMultiByObjectType(Overlaps, Origin, FQuat::Identity, CollisionObjectQueryParams, FCollisionShape::MakeSphere(Radius), Params)
131 Объявляет — TArray<UPrimitiveComponent*, TInlineAllocator<1>> AffectedComponents;
132 Вызывает AffectedComponents.Reserve(Overlaps.Num())
134 Перебор — for(FOverlapResult& OverlapResult : Overlaps)
136   Если (UPrimitiveComponent* PrimitiveComponent = OverlapResult.Component.Get())
138     Вызывает AffectedComponents.AddUnique(PrimitiveComponent)
142 Перебор — for(UPrimitiveComponent* PrimitiveComponent : AffectedComponents)
144   Если (DestructibleDamage > UE_SMALL_NUMBER)
146     Если (IDestructibleInterface* DestructibleInstance = Cast<IDestructibleInterface>(PrimitiveComponent))
148       Вызывает DestructibleInstance->ApplyRadiusDamage(DestructibleDamage, Origin, Radius, ImpulseStrength, Falloff == RIF_Constant)
153   Вызывает PrimitiveComponent->AddRadialImpulse(Origin, Radius, ImpulseStrength, Falloff, bImpulseVelChange)
156   Если (PrimitiveComponent->bIgnoreRadialImpulse == false)
158     Объявляет — TInlineComponentArray<UMovementComponent*> MovementComponents;
159     Если (AActor* OwningActor = PrimitiveComponent->GetOwner())
161       Вызывает OwningActor->GetComponents(MovementComponents)
162       Перебор — for(const auto& MovementComponent : MovementComponents)
164         Если (MovementComponent->UpdatedComponent == PrimitiveComponent)
166           Вызывает MovementComponent->AddRadialImpulse(Origin, Radius, ImpulseStrength, Falloff, bImpulseVelChange)
167           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1346074"></a>

## URadialForceComponent::AddCollisionChannelToAffect

Source/Runtime/Engine/Private/PhysicsEngine/RadialForceComponent.cpp, строка 175 · function

```
void URadialForceComponent::AddCollisionChannelToAffect(enum ECollisionChannel CollisionChannel)
```

AST · строки 175–182

```
177 Объявляет — EObjectTypeQuery ObjectType = UEngineTypes::ConvertToObjectType(CollisionChannel);
178 Если (ObjectType != ObjectTypeQuery_MAX)
180   Вызывает AddObjectTypeToAffect(ObjectType)
```

<a id="sym-1346075"></a>

## URadialForceComponent::AddObjectTypeToAffect

Source/Runtime/Engine/Private/PhysicsEngine/RadialForceComponent.cpp, строка 184 · function

```
void URadialForceComponent::AddObjectTypeToAffect(TEnumAsByte<enum EObjectTypeQuery> ObjectType)
```

AST · строки 184–188

```
186 Вызывает ObjectTypesToAffect.AddUnique(ObjectType)
187 Вызывает UpdateCollisionObjectQueryParams()
```

<a id="sym-1346076"></a>

## URadialForceComponent::RemoveObjectTypeToAffect

Source/Runtime/Engine/Private/PhysicsEngine/RadialForceComponent.cpp, строка 190 · function

```
void URadialForceComponent::RemoveObjectTypeToAffect(TEnumAsByte<enum EObjectTypeQuery> ObjectType)
```

AST · строки 190–194

```
192 Вызывает ObjectTypesToAffect.Remove(ObjectType)
193 Вызывает UpdateCollisionObjectQueryParams()
```

<a id="sym-1346077"></a>

## URadialForceComponent::PostEditChangeProperty

Source/Runtime/Engine/Private/PhysicsEngine/RadialForceComponent.cpp, строка 198 · function

```
void URadialForceComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 198–207

```
201 Если (PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetFName() == TEXT("ObjectTypesToAffect"))
203   Вызывает UpdateCollisionObjectQueryParams()
206 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1346078"></a>

## URadialForceComponent::UpdateCollisionObjectQueryParams

Source/Runtime/Engine/Private/PhysicsEngine/RadialForceComponent.cpp, строка 211 · function

```
void URadialForceComponent::UpdateCollisionObjectQueryParams()
```

AST · строки 211–214

```
213 Записывает в CollisionObjectQueryParams значение FCollisionObjectQueryParams(ObjectTypesToAffect)
```

<a id="sym-1346079"></a>

## ARadialForceActor::ARadialForceActor

Source/Runtime/Engine/Private/PhysicsEngine/RadialForceComponent.cpp, строка 219 · function

```
ARadialForceActor::ARadialForceActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 219–264

```
220 Инициализирует — : Super(ObjectInitializer)
222 Записывает в ForceComponent значение CreateDefaultSubobject<URadialForceComponent>(TEXT("ForceComponent0"))
224 Ветка препроцессора — #if WITH_EDITOR
225   Записывает в SpriteComponent значение CreateEditorOnlyDefaultSubobject<UBillboardComponent>(TEXT("Sprite"))
226   Если (SpriteComponent)
229     Если (!IsRunningCommandlet())
231       Операция — struct FConstructorStatics { ConstructorHelpers::FObjectFinderOptional<UTexture2D> RadialForceTexture; FName ID_Physics; FText NAME_Physics; FConstructorStatics() : RadialForceTexture(TEXT("/Engine/EditorResources/S_RadForce.S_RadForce")) , ID_Physics(TEXT("Physics")) , NAME_Physics(NSLOCTEXT( "SpriteCategory", "Physics", "Physics" )) { } }
243       Объявляет — static FConstructorStatics ConstructorStatics;
245       Записывает в SpriteComponent->Sprite значение ConstructorStatics.RadialForceTexture.Get()
247       Ветка препроцессора — #if WITH_EDITORONLY_DATA
248         Записывает в SpriteComponent->SpriteInfo.Category значение ConstructorStatics.ID_Physics
249         Записывает в SpriteComponent->SpriteInfo.DisplayName значение ConstructorStatics.NAME_Physics
253     Вызывает SpriteComponent->SetRelativeScale3D(FVector(0.5f, 0.5f, 0.5f))
254     Вызывает SpriteComponent->SetupAttachment(ForceComponent)
255     Записывает в SpriteComponent->bIsScreenSizeScaled значение true
259 Записывает в RootComponent значение ForceComponent
260 Вызывает SetRemoteRoleForBackwardsCompat(ROLE_SimulatedProxy)
261 Записывает в bReplicates значение true
262 Записывает в bAlwaysRelevant значение true
263 Вызывает SetNetUpdateFrequency(0.1f)
```

<a id="sym-1346080"></a>

## ARadialForceActor::ARadialForceActor::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/PhysicsEngine/RadialForceComponent.cpp, строка 236 · function

```
ARadialForceActor::ARadialForceActor::FConstructorStatics::FConstructorStatics()
```

AST · строки 236–241

```
237 Инициализирует — : RadialForceTexture(TEXT("/Engine/EditorResources/S_RadForce.S_RadForce")) , ID_Physics(TEXT("Physics")) , NAME_Physics(NSLOCTEXT( "SpriteCategory", "Physics", "Physics" ))
240 Пустое тело функции.
```

<a id="sym-1346081"></a>

## ARadialForceActor::EditorApplyScale

Source/Runtime/Engine/Private/PhysicsEngine/RadialForceComponent.cpp, строка 267 · function

```
void ARadialForceActor::EditorApplyScale(const FVector & DeltaScale,const FVector * PivotLocation,bool bAltDown,bool bShiftDown,bool bCtrlDown)
```

AST · строки 267–277

```
269 Объявляет — FVector ModifiedScale = DeltaScale * ( AActor::bUsePercentageBasedScaling ? 500.0f : 5.0f );
271 Объявляет — const float Multiplier = ( ModifiedScale.X > 0.0f || ModifiedScale.Y > 0.0f || ModifiedScale.Z > 0.0f ) ? 1.0f : -1.0f;
272 Если (ForceComponent)
274   Обновляет ForceComponent->Radius операцией += с Multiplier * ModifiedScale.Size()
275   Записывает в ForceComponent->Radius значение FMath::Max( 0.f, ForceComponent->Radius )
```

<a id="sym-1346082"></a>

## ARadialForceActor::FireImpulse

Source/Runtime/Engine/Private/PhysicsEngine/RadialForceComponent.cpp, строка 280 · function

```
void ARadialForceActor::FireImpulse()
```

AST · строки 280–286

```
282 Если (ForceComponent)
284   Вызывает ForceComponent->FireImpulse()
```

<a id="sym-1346083"></a>

## ARadialForceActor::EnableForce

Source/Runtime/Engine/Private/PhysicsEngine/RadialForceComponent.cpp, строка 288 · function

```
void ARadialForceActor::EnableForce()
```

AST · строки 288–294

```
290 Если (ForceComponent)
292   Вызывает ForceComponent->Activate()
```

<a id="sym-1346084"></a>

## ARadialForceActor::DisableForce

Source/Runtime/Engine/Private/PhysicsEngine/RadialForceComponent.cpp, строка 296 · function

```
void ARadialForceActor::DisableForce()
```

AST · строки 296–302

```
298 Если (ForceComponent)
300   Вызывает ForceComponent->Deactivate()
```

<a id="sym-1346085"></a>

## ARadialForceActor::ToggleForce

Source/Runtime/Engine/Private/PhysicsEngine/RadialForceComponent.cpp, строка 304 · function

```
void ARadialForceActor::ToggleForce()
```

AST · строки 304–310

```
306 Если (ForceComponent)
308   Вызывает ForceComponent->ToggleActive()
```

<a id="sym-1346086"></a>

## FHitchDetectionInfo::FHitchDetectionInfo

Source/Runtime/Engine/Private/PhysicsEngine/ScopedSQHitchRepeater.h, строка 39 · function

```
FHitchDetectionInfo::FHitchDetectionInfo(const FVector & InStart,const FVector & InEnd,ECollisionChannel InTraceChannel,const FCollisionQueryParams & InParams)
```

AST · строки 39–46

```
40 Инициализирует — : Start(InStart) , End(InEnd) , TraceChannel(InTraceChannel) , Params(InParams) , bInTM(false)
45 Пустое тело функции.
```

<a id="sym-1346087"></a>

## FHitchDetectionInfo::FHitchDetectionInfo

Source/Runtime/Engine/Private/PhysicsEngine/ScopedSQHitchRepeater.h, строка 48 · function

```
FHitchDetectionInfo::FHitchDetectionInfo(const FTransform & InPose,ECollisionChannel InTraceChannel,const FCollisionQueryParams & InParams)
```

AST · строки 48–54

```
49 Инициализирует — : Pose(InPose) , TraceChannel(InTraceChannel) , Params(InParams) , bInTM(true)
53 Пустое тело функции.
```

<a id="sym-1346088"></a>

## FHitchDetectionInfo::ToString

Source/Runtime/Engine/Private/PhysicsEngine/ScopedSQHitchRepeater.h, строка 56 · function

```
FString FHitchDetectionInfo::ToString() const
```

AST · строки 56–66

```
58 Если (bInTM)
60   Возвращает FString::Printf(TEXT("Pose:%s TraceChannel:%d Params:%s"), *Pose.ToString(), (int32)TraceChannel, *Params.ToString())
62 Иначе
64   Возвращает FString::Printf(TEXT("Start:%s End:%s TraceChannel:%d Params:%s"), *Start.ToString(), *End.ToString(), (int32)TraceChannel, *Params.ToString())
```

<a id="sym-1346089"></a>

## FScopedSQHitchRepeater::RepeatOnHitch

Source/Runtime/Engine/Private/PhysicsEngine/ScopedSQHitchRepeater.h, строка 87 · function

```
bool FScopedSQHitchRepeater::RepeatOnHitch()
```

AST · строки 87–117

```
89 Если (FSQHitchRepeaterCVars::SQHitchDetection)
91   Если (LoopCounter == 0)
93     Вызывает HitchTimer.Stop()
96   Объявляет — const bool bLoop = (LoopCounter < FSQHitchRepeaterCVars::SQHitchDetection) && (HitchDuration * 1000.0) >= FSQHitchRepeaterCVars::SQHitchDetectionThreshold;
97   Операция — ++LoopCounter
99   Записывает в QueryCallback.bRecordHitches значение QueryCallback.bRecordHitches ? true : bLoop && FSQHitchRepeaterCVars::SQHitchDetection == 1
100   Если (bLoop)
102     Если (!RepeatBuffer)
104       Записывает в RepeatBuffer значение new BufferType(*OriginalBuffer)
106     Иначе
108       Записывает в *RepeatBuffer значение *OriginalBuffer
111   Возвращает bLoop
113 Иначе
115   Возвращает false
```

<a id="sym-1346090"></a>

## FScopedSQHitchRepeater::FScopedSQHitchRepeater

Source/Runtime/Engine/Private/PhysicsEngine/ScopedSQHitchRepeater.h, строка 119 · function

```
FScopedSQHitchRepeater::FScopedSQHitchRepeater(BufferType & OutBuffer,FCollisionQueryFilterCallback & QueryCallback,const FHitchDetectionInfo & InHitchDetectionInfo)
```

AST · строки 119–134

```
120 Инициализирует — : HitchDuration(0.0) , HitchTimer(HitchDuration) , LoopCounter(0) , UserBuffer(OutBuffer) , OriginalBuffer(nullptr) , RepeatBuffer(nullptr) , QueryCallback(QueryCallback) , HitchDetectionInfo(InHitchDetectionInfo)
129 Если (FSQHitchRepeaterCVars::SQHitchDetection)
131   Записывает в OriginalBuffer значение new BufferType(UserBuffer)
132   Вызывает HitchTimer.Start()
```

<a id="sym-1346091"></a>

## FScopedSQHitchRepeater::GetBuffer

Source/Runtime/Engine/Private/PhysicsEngine/ScopedSQHitchRepeater.h, строка 136 · function

```
BufferType & FScopedSQHitchRepeater::GetBuffer()
```

Границы Ctags · строки 136–139

```
138 Возвращает LoopCounter == 0 ? UserBuffer : *RepeatBuffer
```

<a id="sym-1346092"></a>

## FScopedSQHitchRepeater::~FScopedSQHitchRepeater

Source/Runtime/Engine/Private/PhysicsEngine/ScopedSQHitchRepeater.h, строка 141 · function

```
FScopedSQHitchRepeater::~FScopedSQHitchRepeater()
```

AST · строки 141–158

```
143 Если (QueryCallback.bRecordHitches)
145   Объявляет — const double DurationInMS = HitchDuration * 1000.0;
146   Вызывает UE_LOGF(LogCollision, Warning, "SceneQueryHitch: took %.3fms with %d calls to PreFilter", DurationInMS, QueryCallback.PreFilterHitchInfo.Num())
147   Вызывает UE_LOGF(LogCollision, Warning, "\t%ls", *HitchDetectionInfo.ToString())
148   Перебор — for (const FCollisionQueryFilterCallback::FPreFilterRecord& Record : QueryCallback.PreFilterHitchInfo)
150     Вызывает UE_LOGF(LogCollision, Warning, "\tPreFilter:%ls, result=%d", *Record.OwnerComponentReadableName, (int32)Record.Result)
152   Вызывает QueryCallback.PreFilterHitchInfo.Empty()
155 Записывает в QueryCallback.bRecordHitches значение false
156 Операция — delete RepeatBuffer
157 Операция — delete OriginalBuffer
```

<a id="sym-1346093"></a>

## FSimpleSuspension::Setup

Source/Runtime/Engine/Private/PhysicsEngine/SimpleSuspension.cpp, строка 13 · function

```
void FSimpleSuspension::Setup(const FSimpleSuspensionParams & InSuspensionParams)
```

AST · строки 13–22

```
15 Объявляет — const int32 Count = SuspensionParams.SpringParams.Num();
16 Вызывает ensure(SuspensionParams.LocalSpringOrigins.Num() == Count)
17 Вызывает SuspensionState.SpringDisplacements.SetNumZeroed(Count)
18 Вызывает SuspensionState.SpringForces.SetNumZeroed(Count)
19 Вызывает SuspensionState.SpringContacts.SetNumZeroed(Count)
20 Вызывает SuspensionState.WorldSpringOrigins.SetNumZeroed(Count)
21 Записывает в SuspensionParams значение InSuspensionParams
```

<a id="sym-1346094"></a>

## FSimpleSuspension::Setup

Source/Runtime/Engine/Private/PhysicsEngine/SimpleSuspension.cpp, строка 24 · function

```
void FSimpleSuspension::Setup(const FSimpleSuspensionParams & InSuspensionParams,const float TotalMass,const float Gravity)
```

AST · строки 24–28

```
26 Вызывает Setup(InSuspensionParams)
27 Вызывает ComputeSpringParams(TotalMass, Gravity)
```

<a id="sym-1346095"></a>

## FSimpleSuspension::ComputeSpringParams

Source/Runtime/Engine/Private/PhysicsEngine/SimpleSuspension.cpp, строка 30 · function

```
void FSimpleSuspension::ComputeSpringParams(const float TotalMass,const float Gravity)
```

Передаёт управление FSimpleSuspensionHelpers::ComputeSpringParams с аргументами SuspensionParams, TotalMass, Gravity, SuspensionParams.SpringParams. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает FSimpleSuspensionHelpers::ComputeSpringParams(SuspensionParams, TotalMass, Gravity, SuspensionParams.SpringParams)
```

<a id="sym-1346096"></a>

## FSimpleSuspension::Update

Source/Runtime/Engine/Private/PhysicsEngine/SimpleSuspension.cpp, строка 35 · function

```
void FSimpleSuspension::Update(const FTransform & LocalToWorld,const FVector & LinearVelocity,const FVector & AngularVelocityRad,const FSimpleSuspensionRaycast & RaycastFunction)
```

AST · строки 35–45

```
38 Вызывает FSimpleSuspensionHelpers::ComputeWorldSuspensionCoordinates(SuspensionParams, LocalToWorld, SuspensionState)
41 Вызывает FSimpleSuspensionHelpers::ComputeSuspensionDisplacements(SuspensionParams, RaycastFunction, SuspensionState)
44 Вызывает FSimpleSuspensionHelpers::ComputeSuspensionForces(LinearVelocity, AngularVelocityRad, SuspensionState, SuspensionParams.SpringParams, SuspensionState)
```

<a id="sym-1346097"></a>

## FSimpleSuspensionHelpers::ComputeSingleAxisLambda

Source/Runtime/Engine/Private/PhysicsEngine/SimpleSuspension.cpp, строка 47 · function

```
bool FSimpleSuspensionHelpers::ComputeSingleAxisLambda(const FVector::FReal AxisDot,const FVector::FReal SumAxis,const uint32 Count,TArray<FVector::FReal,TFixedAllocator<2>> & Lambdas,FString * ErrMsg)
```

AST · строки 47–74

```
49 Объявляет — using Chaos::FReal;
52 Объявляет — const FReal DetLL = AxisDot * Count - SumAxis * SumAxis;
53 Если (!ErrCheck(!FMath::IsNearlyZero(DetLL, SUSPENSION_SMALL_NUMBER), TEXT("Spring configuration is invalid! Please make sure no two springs are at the same location."), ErrMsg))
56   Возвращает false
59 Объявляет — const FReal LambdaB0 = Lambdas[0];
60 Объявляет — const FReal LambdaB1 = Lambdas[1];
63 Объявляет — const FReal DetLLInv = 1.f / DetLL;
64 Объявляет — const FReal InvLL00 = Count * DetLLInv;
65 Объявляет — const FReal InvLL01 = -SumAxis * DetLLInv;
66 Объявляет — const FReal InvLL10 = -SumAxis * DetLLInv;
67 Объявляет — const FReal InvLL11 = AxisDot * DetLLInv;
70 Записывает в Lambdas[0] значение InvLL00 * LambdaB0 + InvLL01 * LambdaB1
71 Записывает в Lambdas[1] значение InvLL10 * LambdaB0 + InvLL11 * LambdaB1
73 Возвращает true
```

<a id="sym-1346098"></a>

## FSimpleSuspensionHelpers::ComputeSprungMasses

Source/Runtime/Engine/Private/PhysicsEngine/SimpleSuspension.cpp, строка 76 · function

```
bool FSimpleSuspensionHelpers::ComputeSprungMasses(const TArray<FVector> & MassSpringPositions,const float TotalMass,TArray<float> & OutSprungMasses,FString * ErrMsg)
```

AST · строки 76–344

```
78 Объявляет — using Chaos::FReal;
94 Объявляет — const uint32 Count = MassSpringPositions.Num();
95 Вызывает OutSprungMasses.Reserve(Count)
98 Если (!ErrCheck(Count > 0, TEXT("Must have at least one spring to compute sprung masses."), ErrMsg))
100   Возвращает false
103 Если (!ErrCheck(TotalMass > UE_SMALL_NUMBER, TEXT("Total mass must be greater than zero to compute sprung masses."), ErrMsg))
105   Возвращает false
109 Если (Count == 1)
111   Записывает в OutSprungMasses[0] значение TotalMass
112   Возвращает true
114 Иначе
114   Если (Count == 2)
138     Объявляет — const FReal AX = MassSpringPositions[0].X;
139     Объявляет — const FReal AY = MassSpringPositions[0].Y;
140     Объявляет — const FReal DiffX = MassSpringPositions[1].X - AX;
141     Объявляет — const FReal DiffY = MassSpringPositions[1].Y - AY;
144     Объявляет — const FReal DistSquared = (DiffX * DiffX) + (DiffY * DiffY);
145     Объявляет — const FReal Dist = FMath::Sqrt(DistSquared);
146     Если (Dist <= UE_SMALL_NUMBER)
148       Записывает в OutSprungMasses[0] значение OutSprungMasses[1] = TotalMass * .5f
149       Возвращает true
153     Объявляет — const FReal DistInv = 1.f / Dist;
154     Объявляет — const FReal DirX = DiffX * DistInv;
155     Объявляет — const FReal DirY = DiffY * DistInv;
156     Объявляет — const FReal DirDotA = (DirX * AX) + (DirY * AY);
157     Записывает в OutSprungMasses[0] значение -TotalMass * DirDotA * DistInv
158     Записывает в OutSprungMasses[1] значение TotalMass - OutSprungMasses[0]
159     Если (ErrCheck(OutSprungMasses[0] >= 0.f, TEXT("Spring configuration is invalid! Please make sure the center of mass is located between the springs."), ErrMsg) && ErrCheck(OutSprungMasses[1] >= 0.f, TEXT("Spring configuration is invalid! Please make sure the center of mass is located between the springs."), ErrMsg))
162       Возвращает true
164     Возвращает false
232 Объявляет — const FReal CountN = (FReal)Count;
233 Объявляет — const FReal CountInverse = 1.f / CountN;
234 Объявляет — const FReal AverageMass = TotalMass * CountInverse;
235 Объявляет — FReal SumX = 0.f;
236 Объявляет — FReal SumY = 0.f;
237 Объявляет — FReal XDotX = 0.f;
238 Объявляет — FReal YDotY = 0.f;
239 Объявляет — FReal XDotY = 0.f;
240 Объявляет — FReal B0 = 0.f;
241 Объявляет — FReal B1 = 0.f;
242 Объявляет — FReal B2 = 0.f;
243 Объявляет — bool bAlignedX = true;
244 Объявляет — bool bAlignedY = true;
246 Цикл — for (uint32 Index = 0; Index < Count; ++Index)
248   Объявляет — const FReal X = MassSpringPositions[Index].X;
249   Объявляет — const FReal Y = MassSpringPositions[Index].Y;
250   Обновляет SumX операцией += с X
251   Обновляет SumY операцией += с Y
252   Обновляет XDotX операцией += с X * X
253   Обновляет YDotY операцией += с Y * Y
254   Обновляет XDotY операцией += с X * Y
256   Обновляет bAlignedX операцией &= с FMath::IsNearlyEqual(MassSpringPositions[Index].X, MassSpringPositions[0].X, SUSPENSION_ALIGNMENT_TOLERANCE)
257   Обновляет bAlignedY операцией &= с FMath::IsNearlyEqual(MassSpringPositions[Index].Y, MassSpringPositions[0].Y, SUSPENSION_ALIGNMENT_TOLERANCE)
261 Объявляет — FReal Lambda0 = 0.0f;
262 Объявляет — FReal Lambda1 = 0.0f;
263 Объявляет — FReal Lambda2 = 0.0f;
265 Объявляет — const FReal LambdaB0 = 2.f * AverageMass * SumX;
266 Объявляет — const FReal LambdaB1 = 2.f * AverageMass * SumY;
267 Объявляет — const FReal LambdaB2 = (2.f * AverageMass * CountN) - (2.f * TotalMass);
270 Если (bAlignedY)
272   Объявляет — TArray<Chaos::FReal, TFixedAllocator<2>> Lambdas;
273   Вызывает Lambdas.Add(LambdaB0)
274   Вызывает Lambdas.Add(LambdaB2)
276   Вызывает ComputeSingleAxisLambda(XDotX, SumX, Count, Lambdas)
278   Записывает в Lambda0 значение Lambdas[0]
279   Записывает в Lambda2 значение Lambdas[1]
282 Иначе
282   Если (bAlignedX)
284     Объявляет — TArray<Chaos::FReal, TFixedAllocator<2>> Lambdas;
285     Вызывает Lambdas.Add(LambdaB1)
286     Вызывает Lambdas.Add(LambdaB2)
288     Вызывает ComputeSingleAxisLambda(YDotY, SumY, Count, Lambdas)
290     Записывает в Lambda1 значение Lambdas[0]
291     Записывает в Lambda2 значение Lambdas[1]
295   Иначе
298     Объявляет — const FReal DetLL = (XDotX * YDotY * Count) + (2.f * XDotY * SumX * SumY) - (YDotY * SumX * SumX) - (XDotX * SumY * SumY) - (XDotY * XDotY * Count);
306     Если (!ErrCheck(!FMath::IsNearlyZero(DetLL, SUSPENSION_SMALL_NUMBER), TEXT("Spring configuration is invalid! Please make sure no two springs are at the same location."), ErrMsg))
309       Возвращает false
313     Объявляет — const FReal DetLLInv = 1.f / DetLL;
314     Объявляет — const FReal InvLL00 = ((Count * YDotY) - (SumY * SumY)) * DetLLInv;
315     Объявляет — const FReal InvLL01 = ((SumX * SumY) - (Count * XDotY)) * DetLLInv;
316     Объявляет — const FReal InvLL02 = ((SumY * XDotY) - (SumX * YDotY)) * DetLLInv;
317     Объявляет — const FReal InvLL10 = InvLL01;
318     Объявляет — const FReal InvLL11 = ((Count * XDotX) - (SumX * SumX)) * DetLLInv;
319     Объявляет — const FReal InvLL12 = ((SumX * XDotY) - (SumY * XDotX)) * DetLLInv;
320     Объявляет — const FReal InvLL20 = InvLL02;
321     Объявляет — const FReal InvLL21 = InvLL12;
322     Объявляет — const FReal InvLL22 = ((XDotX * YDotY) - (XDotY * XDotY)) * DetLLInv;
325     Записывает в Lambda0 значение (InvLL00 * LambdaB0) + (InvLL01 * LambdaB1) + (InvLL02 * LambdaB2)
326     Записывает в Lambda1 значение (InvLL10 * LambdaB0) + (InvLL11 * LambdaB1) + (InvLL12 * LambdaB2)
327     Записывает в Lambda2 значение (InvLL20 * LambdaB0) + (InvLL21 * LambdaB1) + (InvLL22 * LambdaB2)
331 Цикл — for (uint32 Index = 0; Index < Count; ++Index)
333   Объявляет — const FReal X = MassSpringPositions[Index].X;
334   Объявляет — const FReal Y = MassSpringPositions[Index].Y;
335   Объявляет — const FReal LLambda = (X * Lambda0) + (Y * Lambda1) + Lambda2;
336   Записывает в OutSprungMasses[Index] значение AverageMass - (0.5f * LLambda)
337   Если (!ErrCheck(OutSprungMasses[Index] >= 0.f, TEXT("Spring configuration is invalid! Please make sure the center of mass is located inside the area covered by the springs."), ErrMsg))
339     Возвращает false
343 Возвращает true
```

<a id="sym-1346099"></a>

## FSimpleSuspensionHelpers::ComputeSprungMasses

Source/Runtime/Engine/Private/PhysicsEngine/SimpleSuspension.cpp, строка 346 · function

```
bool FSimpleSuspensionHelpers::ComputeSprungMasses(const TArray<FVector> & LocalSpringPositions,const FVector & LocalCenterOfMass,const float TotalMass,TArray<float> & OutSprungMasses,FString * ErrMsg)
```

AST · строки 346–359

```
349 Объявляет — const int32 SpringCount = LocalSpringPositions.Num();
350 Объявляет — TArray<FVector> MassSpringPositions;
351 Вызывает MassSpringPositions.SetNum(SpringCount)
352 Цикл — for (int32 Index = 0; Index < SpringCount; ++Index)
354   Записывает в MassSpringPositions[Index] значение LocalSpringPositions[Index] - LocalCenterOfMass
358 Возвращает ComputeSprungMasses(MassSpringPositions, TotalMass, OutSprungMasses, ErrMsg)
```

<a id="sym-1346100"></a>

## FSimpleSuspensionHelpers::ComputeSpringNaturalFrequencyAndDampingRatio

Source/Runtime/Engine/Private/PhysicsEngine/SimpleSuspension.cpp, строка 361 · function

```
void FSimpleSuspensionHelpers::ComputeSpringNaturalFrequencyAndDampingRatio(const float SprungMass,const float SpringStiffness,const float SpringDamping,float & OutNaturalFrequency,float & OutDampingRatio)
```

AST · строки 361–367

```
363 Объявляет — const float NaturalFrequency = SprungMass > UE_SMALL_NUMBER ? SpringStiffness / SprungMass : 0.f;
364 Объявляет — const float CriticalDamping = ComputeSpringCriticalDamping(SprungMass, OutNaturalFrequency);
365 Записывает в OutNaturalFrequency значение NaturalFrequency
366 Записывает в OutDampingRatio значение CriticalDamping > UE_SMALL_NUMBER ? SpringDamping / CriticalDamping : 1.f
```

<a id="sym-1346101"></a>

## FSimpleSuspensionHelpers::ComputeSpringStiffness

Source/Runtime/Engine/Private/PhysicsEngine/SimpleSuspension.cpp, строка 369 · function

```
float FSimpleSuspensionHelpers::ComputeSpringStiffness(const float SprungMass,const float NaturalFrequency)
```

AST · строки 369–372

```
371 Возвращает SprungMass * NaturalFrequency * NaturalFrequency
```

<a id="sym-1346102"></a>

## FSimpleSuspensionHelpers::ComputeSpringDamping

Source/Runtime/Engine/Private/PhysicsEngine/SimpleSuspension.cpp, строка 374 · function

```
float FSimpleSuspensionHelpers::ComputeSpringDamping(const float SprungMass,const float NaturalFrequency,const float DampingRatio)
```

AST · строки 374–377

```
376 Возвращает DampingRatio * ComputeSpringCriticalDamping(SprungMass, NaturalFrequency)
```

<a id="sym-1346103"></a>

## FSimpleSuspensionHelpers::ComputeSpringCriticalDamping

Source/Runtime/Engine/Private/PhysicsEngine/SimpleSuspension.cpp, строка 379 · function

```
float FSimpleSuspensionHelpers::ComputeSpringCriticalDamping(const float SprungMass,const float NaturalFrequency)
```

AST · строки 379–382

```
381 Возвращает 2.f * NaturalFrequency * SprungMass
```

<a id="sym-1346104"></a>

## FSimpleSuspensionHelpers::ComputeSpringRestLength

Source/Runtime/Engine/Private/PhysicsEngine/SimpleSuspension.cpp, строка 384 · function

```
float FSimpleSuspensionHelpers::ComputeSpringRestLength(const float SprungMass,const float NaturalFrequency,const float SuspendedLength,const float Gravity)
```

AST · строки 384–401

```
386 Объявляет — const float SpringStiffness = ComputeSpringStiffness(SprungMass, NaturalFrequency);
387 Если (SpringStiffness > UE_SMALL_NUMBER)
391   Объявляет — const float SuspendedDisplacement = SprungMass * Gravity / SpringStiffness;
395   Возвращает SuspendedLength + SuspendedDisplacement
397 Иначе
399   Возвращает 0.f
```

<a id="sym-1346105"></a>

## FSimpleSuspensionHelpers::ComputeSpringParams

Source/Runtime/Engine/Private/PhysicsEngine/SimpleSuspension.cpp, строка 403 · function

```
void FSimpleSuspensionHelpers::ComputeSpringParams(const TArray<FVector> & LocalSuspensionOrigins,const FVector & LocalCenterOfMass,const float TotalMass,const FVector & LocalSuspensionNormal,const float LocalGroundDistance,const float NaturalFrequency,const float DampingRatio,const float Gravity,TArray<FSimpleSuspensionSpringParams> & OutSpringParams)
```

AST · строки 403–431

```
406 Объявляет — const int32 Count = LocalSuspensionOrigins.Num();
407 Вызывает OutSpringParams.SetNum(Count)
410 Объявляет — TArray<float> SprungMasses;
411 Вызывает SprungMasses.SetNum(Count)
412 Вызывает FSimpleSuspensionHelpers::ComputeSprungMasses(LocalSuspensionOrigins, LocalCenterOfMass, TotalMass, SprungMasses)
415 Объявляет — const FVector GroundPoint = -LocalSuspensionNormal * LocalGroundDistance;
416 Цикл — for (int32 Index = 0; Index < Count; ++Index)
419   Объявляет — const FVector OriginGroundDiff = LocalSuspensionOrigins[Index] - GroundPoint;
420   Объявляет — const float SuspendedLength = FVector::DotProduct(LocalSuspensionNormal, OriginGroundDiff);
421   Объявляет — const float SprungMass = SprungMasses[Index];
425   Объявляет — FSimpleSuspensionSpringParams& Params = OutSpringParams[Index];
426   Записывает в Params.Stiffness значение FSimpleSuspensionHelpers::ComputeSpringStiffness(SprungMasses[Index], NaturalFrequency)
427   Записывает в Params.Damping значение FSimpleSuspensionHelpers::ComputeSpringDamping(SprungMass, NaturalFrequency, DampingRatio)
428   Записывает в Params.Length значение FSimpleSuspensionHelpers::ComputeSpringRestLength(SprungMass, NaturalFrequency, SuspendedLength, Gravity)
429   Записывает в Params.Mass значение SprungMass
```

<a id="sym-1346106"></a>

## FSimpleSuspensionHelpers::ComputeSpringParams

Source/Runtime/Engine/Private/PhysicsEngine/SimpleSuspension.cpp, строка 433 · function

```
void FSimpleSuspensionHelpers::ComputeSpringParams(const FSimpleSuspensionParams & SuspensionParams,const float TotalMass,const float Gravity,TArray<FSimpleSuspensionSpringParams> & OutSpringParams)
```

Передаёт управление FSimpleSuspensionHelpers::ComputeSpringParams с аргументами SuspensionParams.LocalSpringOrigins, SuspensionParams.LocalCenterOfMass, TotalMass, SuspensionParams.LocalSuspensionNormal, SuspensionParams.LocalGroundDistance, SuspensionParams.NaturalFrequency, SuspensionParams.DampingRatio, Gravity, OutSpringParams. Сам вызов записан как отдельная инструкция.

AST · строки 433–436

```
435 Вызывает FSimpleSuspensionHelpers::ComputeSpringParams(SuspensionParams.LocalSpringOrigins, SuspensionParams.LocalCenterOfMass, TotalMass, SuspensionParams.LocalSuspensionNormal, SuspensionParams.LocalGroundDistance, SuspensionParams.NaturalFrequency, SuspensionParams.DampingRatio, Gravity, OutSpringParams)
```

<a id="sym-1346107"></a>

## FSimpleSuspensionHelpers::ComputeWorldSuspensionCoordinates

Source/Runtime/Engine/Private/PhysicsEngine/SimpleSuspension.cpp, строка 438 · function

```
void FSimpleSuspensionHelpers::ComputeWorldSuspensionCoordinates(const FVector & LocalCenterOfMass,const FVector & LocalSuspensionNormal,const TArray<FVector> & LocalSuspensionOrigins,const FTransform & LocalToWorld,FVector & OutWorldCenterOfMass,FVector & OutWorldSuspensionNormal,TArray<FVector> & OutWorldSuspensionOrigins)
```

AST · строки 438–448

```
440 Объявляет — const int32 Count = LocalSuspensionOrigins.Num();
441 Вызывает ensure(OutWorldSuspensionOrigins.Num() == Count)
442 Записывает в OutWorldCenterOfMass значение LocalToWorld.TransformPosition(LocalCenterOfMass)
443 Записывает в OutWorldSuspensionNormal значение LocalToWorld.TransformVector(LocalSuspensionNormal)
444 Цикл — for (int32 Index = 0; Index < Count; ++Index)
446   Записывает в OutWorldSuspensionOrigins[Index] значение LocalToWorld.TransformPosition(LocalSuspensionOrigins[Index])
```

<a id="sym-1346108"></a>

## FSimpleSuspensionHelpers::ComputeWorldSuspensionCoordinates

Source/Runtime/Engine/Private/PhysicsEngine/SimpleSuspension.cpp, строка 450 · function

```
void FSimpleSuspensionHelpers::ComputeWorldSuspensionCoordinates(const FSimpleSuspensionParams & SuspensionParams,const FTransform & LocalToWorld,FSimpleSuspensionState & OutSuspensionState)
```

Передаёт управление FSimpleSuspensionHelpers::ComputeWorldSuspensionCoordinates с аргументами SuspensionParams.LocalCenterOfMass, SuspensionParams.LocalSuspensionNormal, SuspensionParams.LocalSpringOrigins, LocalToWorld, OutSuspensionState.WorldCenterOfMass, OutSuspensionState.WorldSuspensionNormal, OutSuspensionState.WorldSpringOrigins. Сам вызов записан как отдельная инструкция.

AST · строки 450–453

```
452 Вызывает FSimpleSuspensionHelpers::ComputeWorldSuspensionCoordinates(SuspensionParams.LocalCenterOfMass, SuspensionParams.LocalSuspensionNormal, SuspensionParams.LocalSpringOrigins, LocalToWorld, OutSuspensionState.WorldCenterOfMass, OutSuspensionState.WorldSuspensionNormal, OutSuspensionState.WorldSpringOrigins)
```

<a id="sym-1346109"></a>

## FSimpleSuspensionHelpers::ComputeSuspensionDisplacements

Source/Runtime/Engine/Private/PhysicsEngine/SimpleSuspension.cpp, строка 455 · function

```
void FSimpleSuspensionHelpers::ComputeSuspensionDisplacements(const TArray<FVector> WorldSuspensionOrigins,const TArray<FSimpleSuspensionSpringParams> & SpringParams,const FVector & WorldSuspensionNormal,const FSimpleSuspensionRaycast & RaycastFunction,TArray<float> & OutSpringDisplacements)
```

AST · строки 455–480

```
457 Объявляет — const int32 Count = WorldSuspensionOrigins.Num();
458 Вызывает ensure(SpringParams.Num() == Count)
459 Вызывает ensure(OutSpringDisplacements.Num() == Count)
460 Цикл — for (int32 Index = 0; Index < Count; ++Index)
463   Объявляет — const float RestLength = SpringParams[Index].Length;
464   Объявляет — const FVector WorldBegin = WorldSuspensionOrigins[Index];
465   Объявляет — const FVector WorldEnd = WorldBegin - (RestLength * WorldSuspensionNormal);
466   Объявляет — FVector HitPoint;
467   Объявляет — FVector HitNormal;
468   Если (RaycastFunction(WorldBegin, WorldEnd, Index, HitPoint, HitNormal))
471     Объявляет — const float CompressedLength = FVector::DotProduct(WorldBegin - HitPoint, WorldSuspensionNormal);
472     Записывает в OutSpringDisplacements[Index] значение RestLength - CompressedLength
474   Иначе
477     Записывает в OutSpringDisplacements[Index] значение 0.f
```

<a id="sym-1346110"></a>

## FSimpleSuspensionHelpers::ComputeSuspensionDisplacements

Source/Runtime/Engine/Private/PhysicsEngine/SimpleSuspension.cpp, строка 482 · function

```
void FSimpleSuspensionHelpers::ComputeSuspensionDisplacements(const FSimpleSuspensionParams & SuspensionParams,const FSimpleSuspensionRaycast & RaycastFunction,FSimpleSuspensionState InOutSuspensionState)
```

Передаёт управление FSimpleSuspensionHelpers::ComputeSuspensionDisplacements с аргументами InOutSuspensionState.WorldSpringOrigins, SuspensionParams.SpringParams, InOutSuspensionState.WorldSuspensionNormal, RaycastFunction, InOutSuspensionState.SpringDisplacements. Сам вызов записан как отдельная инструкция.

AST · строки 482–485

```
484 Вызывает FSimpleSuspensionHelpers::ComputeSuspensionDisplacements(InOutSuspensionState.WorldSpringOrigins, SuspensionParams.SpringParams, InOutSuspensionState.WorldSuspensionNormal, RaycastFunction, InOutSuspensionState.SpringDisplacements)
```

<a id="sym-1346111"></a>

## FSimpleSuspensionHelpers::ComputeSpringForce

Source/Runtime/Engine/Private/PhysicsEngine/SimpleSuspension.cpp, строка 487 · function

```
float FSimpleSuspensionHelpers::ComputeSpringForce(const float SpringStiffness,const float SpringDamping,const float SpringDisplacement,const float SpringVelocity)
```

AST · строки 487–492

```
489 Объявляет — const float StiffnessForce = SpringDisplacement * SpringStiffness;
490 Объявляет — const float DampingForce = SpringDisplacement > UE_SMALL_NUMBER ? SpringVelocity * SpringDamping : 0.f;
491 Возвращает StiffnessForce + DampingForce
```

<a id="sym-1346112"></a>

## FSimpleSuspensionHelpers::ComputeSuspensionForces

Source/Runtime/Engine/Private/PhysicsEngine/SimpleSuspension.cpp, строка 494 · function

```
void FSimpleSuspensionHelpers::ComputeSuspensionForces(const FVector & LinearVelocity,const FVector & AngularVelocityRad,const FVector & WorldCenterOfMass,const FVector & WorldSuspensionNormal,const TArray<FVector> WorldSuspensionOrigins,const TArray<FSimpleSuspensionSpringParams> & SpringParams,const TArray<float> & SpringDisplacements,FVector & OutTotalForce,FVector & OutTotalTorque,TArray<float> & OutSpringForces)
```

AST · строки 494–522

```
496 Вызывает ensure(SpringParams.Num() == SpringDisplacements.Num())
498 Записывает в OutTotalForce значение FVector::ZeroVector
499 Записывает в OutTotalTorque значение FVector::ZeroVector
500 Объявляет — const int32 Count = SpringParams.Num();
501 Цикл — for (int32 Index = 0; Index < Count; ++Index)
503   Объявляет — const FSimpleSuspensionSpringParams& Params = SpringParams[Index];
504   Объявляет — const float SpringDisplacement = SpringDisplacements[Index];
505   Объявляет — const float CompressedLength = Params.Length - SpringDisplacement;
508   Объявляет — const FVector WorldOrigin = WorldSuspensionOrigins[Index];
509   Объявляет — const FVector COMOrigin = WorldOrigin - WorldCenterOfMass;
510   Объявляет — const FVector SupportLinearVelocity = LinearVelocity + FVector::CrossProduct(AngularVelocityRad, COMOrigin);
511   Объявляет — const float SpringVelocity = -FVector::DotProduct(WorldSuspensionNormal, SupportLinearVelocity);
514   Записывает в OutSpringForces[Index] значение ComputeSpringForce(Params.Stiffness, Params.Damping, SpringDisplacement, SpringVelocity)
517   Объявляет — const FVector SupportForce = WorldSuspensionNormal * OutSpringForces[Index];
518   Объявляет — const FVector SupportTorque = FVector::CrossProduct(COMOrigin, SupportForce);
519   Обновляет OutTotalForce операцией += с SupportForce
520   Обновляет OutTotalTorque операцией += с SupportTorque
```

<a id="sym-1346113"></a>

## FSimpleSuspensionHelpers::ComputeSuspensionForces

Source/Runtime/Engine/Private/PhysicsEngine/SimpleSuspension.cpp, строка 524 · function

```
void FSimpleSuspensionHelpers::ComputeSuspensionForces(const FVector & LinearVelocity,const FVector & AngularVelocityRad,const FSimpleSuspensionState & SuspensionState,const TArray<FSimpleSuspensionSpringParams> & SpringParams,FSimpleSuspensionState & OutSuspensionState)
```

Передаёт управление FSimpleSuspensionHelpers::ComputeSuspensionForces с аргументами LinearVelocity, AngularVelocityRad, SuspensionState.WorldCenterOfMass, SuspensionState.WorldSuspensionNormal, SuspensionState.WorldSpringOrigins, SpringParams, OutSuspensionState.SpringDisplacements, OutSuspensionState.TotalForce, OutSuspensionState.TotalTorqueRad, OutSuspensionState.SpringForces. Сам вызов записан как отдельная инструкция.

AST · строки 524–527

```
526 Вызывает FSimpleSuspensionHelpers::ComputeSuspensionForces(LinearVelocity, AngularVelocityRad, SuspensionState.WorldCenterOfMass, SuspensionState.WorldSuspensionNormal, SuspensionState.WorldSpringOrigins, SpringParams, OutSuspensionState.SpringDisplacements, OutSuspensionState.TotalForce, OutSuspensionState.TotalTorqueRad, OutSuspensionState.SpringForces)
```

<a id="sym-1346114"></a>

## FSimpleSuspensionHelpers::IntegrateSpring

Source/Runtime/Engine/Private/PhysicsEngine/SimpleSuspension.cpp, строка 529 · function

```
void FSimpleSuspensionHelpers::IntegrateSpring(const float DeltaTime,const float SpringDisplacement,const float SpringVelocity,const FSimpleSuspensionSpringParams & SpringParams,const float SprungMass,float & OutNewSpringDisplacement,float & OutNewSpringVelocity)
```

AST · строки 529–554

```
535 Объявляет — const float Denominator = SprungMass + (DeltaTime * (SpringParams.Damping + (SpringParams.Stiffness * DeltaTime)));
536 Если (Denominator > UE_SMALL_NUMBER)
542   Объявляет — const float DenominatorInv = 1.f / Denominator;
543   Объявляет — const float NewDisplacement = DenominatorInv * ((SpringParams.Damping * SpringDisplacement * DeltaTime) + (SprungMass * (SpringDisplacement + (DeltaTime * SpringVelocity))));
544   Объявляет — const float NewVelocity = DenominatorInv * ((SprungMass * SpringVelocity) - (DeltaTime * SpringParams.Stiffness * SpringDisplacement));
545   Записывает в OutNewSpringDisplacement значение NewDisplacement
546   Записывает в OutNewSpringVelocity значение NewVelocity
548 Иначе
551   Записывает в OutNewSpringDisplacement значение SpringDisplacement
552   Записывает в OutNewSpringVelocity значение SpringVelocity
```

<a id="sym-1346115"></a>

## FSimpleSuspensionHelpers::IntegrateSprings

Source/Runtime/Engine/Private/PhysicsEngine/SimpleSuspension.cpp, строка 556 · function

```
void FSimpleSuspensionHelpers::IntegrateSprings(const float DeltaTime,const TArray<float> & SpringDisplacements,const TArray<float> & SpringVelocities,const TArray<FSimpleSuspensionSpringParams> & SuspensionParams,const TArray<float> & SprungMasses,TArray<float> & OutNewSpringDisplacements,TArray<float> & OutNewSpringVelocities)
```

AST · строки 556–568

```
558 Объявляет — const int32 Count = SuspensionParams.Num();
559 Вызывает ensure(OutNewSpringDisplacements.Num() == Count)
560 Вызывает ensure(OutNewSpringVelocities.Num() == Count)
561 Вызывает ensure(SpringDisplacements.Num() == Count)
562 Вызывает ensure(SpringVelocities.Num() == Count)
563 Вызывает ensure(SprungMasses.Num() == Count)
564 Цикл — for (int32 Index = 0; Index < Count; ++Index)
566   Вызывает IntegrateSpring(DeltaTime, SpringDisplacements[Index], SpringVelocities[Index], SuspensionParams[Index], SprungMasses[Index], OutNewSpringDisplacements[Index], OutNewSpringVelocities[Index])
```

<a id="sym-1346116"></a>

## FSimpleSuspensionHelpers::ErrCheck

Source/Runtime/Engine/Private/PhysicsEngine/SimpleSuspension.cpp, строка 570 · function

```
bool FSimpleSuspensionHelpers::ErrCheck(const bool bCondition,const FString & Message,FString * ErrMsg)
```

AST · строки 570–574

```
572 Если (ErrMsg != nullptr && !bCondition)
572   Записывает в *ErrMsg значение Message
573 Возвращает bCondition
```

<a id="sym-1346117"></a>

## USkeletalBodySetup::PostEditChangeProperty

Source/Runtime/Engine/Private/PhysicsEngine/SkeletalBodySetup.cpp, строка 9 · function

```
void USkeletalBodySetup::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 9–25

```
11 Объявляет — UPhysicsAsset* OwningPhysAsset = Cast<UPhysicsAsset>(GetOuter());
13 Если (PropertyChangedEvent.Property == nullptr || !OwningPhysAsset)
15   Завершает вызов без значения
18 Если (FPhysicalAnimationProfile* PhysProfile = FindPhysicalAnimationProfile(OwningPhysAsset->CurrentPhysicalAnimationProfileName))
21   Записывает в PhysProfile->PhysicalAnimationData значение CurrentPhysicalAnimationProfile.PhysicalAnimationData
24 Вызывает OwningPhysAsset->RefreshPhysicsAssetChange()
```

<a id="sym-1346118"></a>

## USkeletalBodySetup::GetCurrentPhysicalAnimationProfileName

Source/Runtime/Engine/Private/PhysicsEngine/SkeletalBodySetup.cpp, строка 27 · function

```
FName USkeletalBodySetup::GetCurrentPhysicalAnimationProfileName() const
```

AST · строки 27–36

```
29 Объявляет — FName CurrentProfileName;
30 Если (UPhysicsAsset* OwningPhysAsset = Cast<UPhysicsAsset>(GetOuter()))
32   Записывает в CurrentProfileName значение OwningPhysAsset->CurrentPhysicalAnimationProfileName
35 Возвращает CurrentProfileName
```

<a id="sym-1346119"></a>

## USkeletalBodySetup::AddPhysicalAnimationProfile

Source/Runtime/Engine/Private/PhysicsEngine/SkeletalBodySetup.cpp, строка 38 · function

```
void USkeletalBodySetup::AddPhysicalAnimationProfile(FName ProfileName)
```

AST · строки 38–42

```
40 Объявляет — FPhysicalAnimationProfile* NewProfile = new (PhysicalAnimationData) FPhysicalAnimationProfile();
41 Записывает в NewProfile->ProfileName значение ProfileName
```

<a id="sym-1346120"></a>

## USkeletalBodySetup::RemovePhysicalAnimationProfile

Source/Runtime/Engine/Private/PhysicsEngine/SkeletalBodySetup.cpp, строка 44 · function

```
void USkeletalBodySetup::RemovePhysicalAnimationProfile(FName ProfileName)
```

AST · строки 44–53

```
46 Цикл — for (int32 ProfileIdx = 0; ProfileIdx < PhysicalAnimationData.Num(); ++ProfileIdx)
48   Если (PhysicalAnimationData[ProfileIdx].ProfileName == ProfileName)
50     Вызывает PhysicalAnimationData.RemoveAtSwap(ProfileIdx--)
```

<a id="sym-1346121"></a>

## USkeletalBodySetup::UpdatePhysicalAnimationProfiles

Source/Runtime/Engine/Private/PhysicsEngine/SkeletalBodySetup.cpp, строка 55 · function

```
void USkeletalBodySetup::UpdatePhysicalAnimationProfiles(const TArray<FName> & Profiles)
```

AST · строки 55–64

```
57 Цикл — for (int32 ProfileIdx = 0; ProfileIdx < PhysicalAnimationData.Num(); ++ProfileIdx)
59   Если (Profiles.Contains(PhysicalAnimationData[ProfileIdx].ProfileName) == false)
61     Вызывает PhysicalAnimationData.RemoveAtSwap(ProfileIdx--)
```

<a id="sym-1346122"></a>

## USkeletalBodySetup::DuplicatePhysicalAnimationProfile

Source/Runtime/Engine/Private/PhysicsEngine/SkeletalBodySetup.cpp, строка 66 · function

```
void USkeletalBodySetup::DuplicatePhysicalAnimationProfile(FName DuplicateFromName,FName DuplicateToName)
```

AST · строки 66–77

```
68 Перебор — for (FPhysicalAnimationProfile& ProfileHandle : PhysicalAnimationData)
70   Если (ProfileHandle.ProfileName == DuplicateFromName)
72     Объявляет — FPhysicalAnimationProfile* Duplicate = new (PhysicalAnimationData) FPhysicalAnimationProfile(ProfileHandle);
73     Записывает в Duplicate->ProfileName значение DuplicateToName
74     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1346123"></a>

## USkeletalBodySetup::RenamePhysicalAnimationProfile

Source/Runtime/Engine/Private/PhysicsEngine/SkeletalBodySetup.cpp, строка 79 · function

```
void USkeletalBodySetup::RenamePhysicalAnimationProfile(FName CurrentName,FName NewName)
```

AST · строки 79–88

```
81 Перебор — for (FPhysicalAnimationProfile& ProfileHandle : PhysicalAnimationData)
83   Если (ProfileHandle.ProfileName == CurrentName)
85     Записывает в ProfileHandle.ProfileName значение NewName
```

<a id="sym-1346124"></a>

## FPhysicsBodyInstanceTest::RunTest

Source/Runtime/Engine/Private/PhysicsEngine/Tests/PhysicsBodyInstanceTests.cpp, строка 14 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FPhysicsBodyInstanceTest,"System.Physics.Interface.BodyInstance",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FPhysicsBodyInstanceTest::RunTest(const FString & Parameters)
```

AST · строки 14–38

```
16 Объявляет — UWorld* World = FPhysicsTestHelpers::GetWorld();
17 Вызывает check(World)
19 Объявляет — AStaticMeshActor* SMA = Cast<AStaticMeshActor>(World->SpawnActor(AStaticMeshActor::StaticClass()));
20 Вызывает check(SMA)
22 Объявляет — UStaticMeshComponent* SMC = SMA->GetStaticMeshComponent();
23 Вызывает check(SMC)
25 Объявляет — UStaticMesh* Mesh = Cast<UStaticMesh>(StaticLoadObject(UStaticMesh::StaticClass(), NULL, TEXT("/Engine/EditorMeshes/EditorCube")));
26 Вызывает SMC->SetMobility(EComponentMobility::Movable)
27 Вызывает SMC->SetSimulatePhysics(true)
28 Вызывает SMC->SetStaticMesh(Mesh)
31 Объявляет — FBodyInstance& BI = SMC->BodyInstance;
32 Объявляет — FPhysicsActorHandle PH = BI.GetPhysicsActor();
34 Вызывает check(FPhysicsInterface::IsValid(PH))
35 Вызывает check(FPhysicsInterface::IsRigidBody(PH))
37 Возвращает true
```

<a id="sym-1346125"></a>

## FPhysicsInterfaceTest::RunTest

Source/Runtime/Engine/Private/PhysicsEngine/Tests/PhysicsInterfaceTests.cpp, строка 11 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FPhysicsInterfaceTest,"System.Physics.Interface.ObjectCreation",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FPhysicsInterfaceTest::RunTest(const FString & Parameters)
```

AST · строки 11–19

```
13 Объявляет — FPhysicsActorHandle ActorHandle;
14 Вызывает FPhysicsInterface::CreateActor(FActorCreationParams(), ActorHandle)
16 Вызывает FPhysicsInterface::ReleaseActor(ActorHandle)
18 Возвращает true
```

<a id="sym-1346126"></a>

## DECLARE_GPU_STAT

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 31 · prototype

```
DECLARE_GPU_STAT(PhysicsFields_ClearClipmap)
```

[Одноимённые определения макроса](macros.md#macro-318)

<a id="sym-1346127"></a>

## DECLARE_GPU_STAT

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 32 · prototype

```
DECLARE_GPU_STAT(PhysicsFields_BuildClipmap)
```

[Одноимённые определения макроса](macros.md#macro-318)

<a id="sym-1346128"></a>

## DECLARE_GPU_STAT

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 33 · prototype

```
DECLARE_GPU_STAT(PhysicsFields_UpdateBuffers)
```

[Одноимённые определения макроса](macros.md#macro-318)

<a id="sym-1346129"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 39 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogGlobalField,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

Комментарий исходника

```
Console variables
```

<a id="sym-1346130"></a>

## InitInternalBuffer

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 116 · function

```
void InitInternalBuffer(FRHICommandListBase & RHICmdList,const TCHAR * DebugName,const uint32 ElementCount,FRWBuffer & OutputBuffer)
```

AST · строки 116–144

```
118 Если (ElementCount > 0)
120   Объявляет — const uint32 BufferCount = ElementCount * ElementSize;
121   Объявляет — const uint32 BufferBytes = sizeof(BufferType) * BufferCount;
124   Вызывает LLM_SCOPE(ELLMTag::Physics)
125   Вызывает OutputBuffer.Initialize(RHICmdList, DebugName, sizeof(BufferType), BufferCount, PixelFormat, BUF_Static)
128   Если (OutputBuffer.UAV)
130     Объявляет — FRHIComputeCommandList& RHICmdListCompute = FRHIComputeCommandList::Get(RHICmdList);
132     Вызывает RHICmdListCompute.Transition(FRHITransitionInfo(OutputBuffer.UAV, ERHIAccess::Unknown, ERHIAccess::UAVCompute))
133     Если (PixelFormat == EPixelFormat::PF_R32_FLOAT || PixelFormat == EPixelFormat::PF_A32B32G32R32F)
135       Вызывает RHICmdListCompute.ClearUAVFloat(OutputBuffer.UAV, FVector4f(ForceInitToZero))
137     Иначе
139       Вызывает RHICmdListCompute.ClearUAVUint(OutputBuffer.UAV, FUintVector4(ForceInitToZero))
141     Вызывает RHICmdListCompute.Transition(FRHITransitionInfo(OutputBuffer.UAV, ERHIAccess::UAVCompute, ERHIAccess::SRVCompute))
```

<a id="sym-1346131"></a>

## UpdateInternalBuffer

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 147 · function

```
void UpdateInternalBuffer(FRHICommandListBase & RHICmdList,const TCHAR * DebugName,const uint32 ElementCount,const BufferType * InputData,FRWBuffer & OutputBuffer,const bool bInitField=false,ERHIAccess InitAccess=ERHIAccess::SRVMask)
```

AST · строки 147–165

```
149 Если (ElementCount > 0 && InputData)
151   Объявляет — const uint32 BufferCount = ElementCount * ElementSize;
152   Объявляет — const uint32 BufferBytes = sizeof(BufferType) * BufferCount;
154   Если (bInitField)
156     Вызывает LLM_SCOPE(ELLMTag::Physics)
157     Вызывает OutputBuffer.Initialize(RHICmdList, DebugName, sizeof(BufferType), BufferCount, PixelFormat, InitAccess, BUF_Static)
160   Объявляет — void* OutputData = RHICmdList.LockBuffer(OutputBuffer.Buffer, 0, BufferBytes, RLM_WriteOnly);
162   Вызывает FMemory::Memcpy(OutputData, InputData, BufferBytes)
163   Вызывает RHICmdList.UnlockBuffer(OutputBuffer.Buffer)
```

<a id="sym-1346132"></a>

## MinVector

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 167 · function

```
FVector MinVector(const FVector & VectorA,const FVector & VectorB)
```

AST · строки 167–170

```
169 Возвращает FVector(FMath::Min(VectorA.X, VectorB.X), FMath::Min(VectorA.Y, VectorB.Y), FMath::Min(VectorA.Z, VectorB.Z))
```

<a id="sym-1346133"></a>

## MaxVector

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 172 · function

```
FVector MaxVector(const FVector & VectorA,const FVector & VectorB)
```

AST · строки 172–175

```
174 Возвращает FVector(FMath::Max(VectorA.X, VectorB.X), FMath::Max(VectorA.Y, VectorB.Y), FMath::Max(VectorA.Z, VectorB.Z))
```

<a id="sym-1346134"></a>

## FBuildPhysicsFieldClipmapCS::ShouldCompilePermutation

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 189 · function

```
bool FBuildPhysicsFieldClipmapCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 189–192

```
191 Возвращает !IsMobilePlatform(Parameters.Platform) && IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5)
```

<a id="sym-1346135"></a>

## FBuildPhysicsFieldClipmapCS::ModifyCompilationEnvironment

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 194 · function

```
void FBuildPhysicsFieldClipmapCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 194–199

```
196 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
197 Вызывает OutEnvironment.SetDefine(TEXT("BUILD_FIELD_THREAD_GROUP_SIZE"), ThreadGroupSize)
198 Вызывает OutEnvironment.SetDefine(TEXT("MAX_PHYSICS_FIELD_TARGETS"), MAX_PHYSICS_FIELD_TARGETS)
```

<a id="sym-1346136"></a>

## FBuildPhysicsFieldClipmapCS::FBuildPhysicsFieldClipmapCS

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 201 · function

```
FBuildPhysicsFieldClipmapCS::FBuildPhysicsFieldClipmapCS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 201–225

```
202 Инициализирует — : FGlobalShader(Initializer)
204 Вызывает NodesParams.Bind(Initializer.ParameterMap, TEXT("NodesParams"))
205 Вызывает NodesOffsets.Bind(Initializer.ParameterMap, TEXT("NodesOffsets"))
206 Вызывает TargetsOffsets.Bind(Initializer.ParameterMap, TEXT("TargetsOffsets"))
207 Вызывает FieldClipmap.Bind(Initializer.ParameterMap, TEXT("FieldClipmap"))
209 Вызывает CellsOffsets.Bind(Initializer.ParameterMap, TEXT("CellsOffsets"))
210 Вызывает CellsMin.Bind(Initializer.ParameterMap, TEXT("CellsMin"))
211 Вызывает CellsMax.Bind(Initializer.ParameterMap, TEXT("CellsMax"))
213 Вызывает ClipmapResolution.Bind(Initializer.ParameterMap, TEXT("ClipmapResolution"))
214 Вызывает ClipmapDistance.Bind(Initializer.ParameterMap, TEXT("ClipmapDistance"))
215 Вызывает ClipmapCenter.Bind(Initializer.ParameterMap, TEXT("ClipmapCenter"))
216 Вызывает ClipmapCount.Bind(Initializer.ParameterMap, TEXT("ClipmapCount"))
217 Вызывает ClipmapExponent.Bind(Initializer.ParameterMap, TEXT("ClipmapExponent"))
219 Вызывает TargetsIndex.Bind(Initializer.ParameterMap, TEXT("TargetsIndex"))
220 Вызывает ValidTargets.Bind(Initializer.ParameterMap, TEXT("ValidTargets"))
221 Вызывает ValidCount.Bind(Initializer.ParameterMap, TEXT("ValidCount"))
222 Вызывает TimeSeconds.Bind(Initializer.ParameterMap, TEXT("TimeSeconds"))
223 Вызывает NumCells.Bind(Initializer.ParameterMap, TEXT("NumCells"))
224 Вызывает TargetCount.Bind(Initializer.ParameterMap, TEXT("TargetCount"))
```

<a id="sym-1346137"></a>

## FBuildPhysicsFieldClipmapCS::FBuildPhysicsFieldClipmapCS

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 227 · function

```
FBuildPhysicsFieldClipmapCS::FBuildPhysicsFieldClipmapCS()
```

AST · строки 227–229

```
228 Пустое тело функции.
```

<a id="sym-1346138"></a>

## FBuildPhysicsFieldClipmapCS::SetParameters

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 231 · function

```
void FBuildPhysicsFieldClipmapCS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,FPhysicsFieldResource * FieldResource,const float InTimeSeconds,const int32 InNumCells)
```

AST · строки 231–257

```
233 Если (FieldResource)
235   Вызывает SetSRVParameter(BatchedParameters, NodesParams, FieldResource->NodesParams.SRV)
236   Вызывает SetSRVParameter(BatchedParameters, NodesOffsets, FieldResource->NodesOffsets.SRV)
237   Вызывает SetSRVParameter(BatchedParameters, TargetsOffsets, FieldResource->TargetsOffsets.SRV)
238   Вызывает SetUAVParameter(BatchedParameters, FieldClipmap, FieldResource->ClipmapBuffer.UAV)
240   Вызывает SetSRVParameter(BatchedParameters, CellsOffsets, FieldResource->CellsOffsets.SRV)
241   Вызывает SetSRVParameter(BatchedParameters, CellsMin, FieldResource->CellsMin.SRV)
242   Вызывает SetSRVParameter(BatchedParameters, CellsMax, FieldResource->CellsMax.SRV)
244   Вызывает SetShaderValue(BatchedParameters, ClipmapResolution, FieldResource->FieldInfos.ClipmapResolution)
245   Вызывает SetShaderValue(BatchedParameters, ClipmapDistance, FieldResource->FieldInfos.ClipmapDistance)
246   Вызывает SetShaderValue(BatchedParameters, ClipmapCount, FieldResource->FieldInfos.ClipmapCount)
247   Вызывает SetShaderValue(BatchedParameters, ClipmapCenter, (FVector3f)FieldResource->FieldInfos.ClipmapCenter)
248   Вызывает SetShaderValue(BatchedParameters, ClipmapExponent, FieldResource->FieldInfos.ClipmapExponent)
250   Вызывает SetShaderValue(BatchedParameters, ValidTargets, FieldResource->FieldInfos.ValidTargets)
251   Вызывает SetShaderValue(BatchedParameters, ValidCount, FieldResource->FieldInfos.ValidCount)
252   Вызывает SetShaderValue(BatchedParameters, TargetsIndex, FieldResource->FieldInfos.PhysicsTargets)
253   Вызывает SetShaderValue(BatchedParameters, TimeSeconds, InTimeSeconds)
254   Вызывает SetShaderValue(BatchedParameters, NumCells, InNumCells)
255   Вызывает SetShaderValue(BatchedParameters, TargetCount, FieldResource->FieldInfos.TargetCount)
```

<a id="sym-1346139"></a>

## FBuildPhysicsFieldClipmapCS::UnsetParameters

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 259 · function

```
void FBuildPhysicsFieldClipmapCS::UnsetParameters(FRHIBatchedShaderUnbinds & BatchedUnbinds)
```

Передаёт управление UnsetUAVParameter с аргументами BatchedUnbinds, FieldClipmap. Сам вызов записан как отдельная инструкция.

AST · строки 259–262

```
261 Вызывает UnsetUAVParameter(BatchedUnbinds, FieldClipmap)
```

<a id="sym-1346140"></a>

## FBuildPhysicsFieldClipmapCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 266 · prototype

```
FBuildPhysicsFieldClipmapCS::LAYOUT_FIELD(FShaderResourceParameter,NodesParams)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1346141"></a>

## FBuildPhysicsFieldClipmapCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 267 · prototype

```
FBuildPhysicsFieldClipmapCS::LAYOUT_FIELD(FShaderResourceParameter,NodesOffsets)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1346142"></a>

## FBuildPhysicsFieldClipmapCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 268 · prototype

```
FBuildPhysicsFieldClipmapCS::LAYOUT_FIELD(FShaderResourceParameter,TargetsOffsets)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1346143"></a>

## FBuildPhysicsFieldClipmapCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 269 · prototype

```
FBuildPhysicsFieldClipmapCS::LAYOUT_FIELD(FShaderResourceParameter,FieldClipmap)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1346144"></a>

## FBuildPhysicsFieldClipmapCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 271 · prototype

```
FBuildPhysicsFieldClipmapCS::LAYOUT_FIELD(FShaderResourceParameter,CellsOffsets)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1346145"></a>

## FBuildPhysicsFieldClipmapCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 272 · prototype

```
FBuildPhysicsFieldClipmapCS::LAYOUT_FIELD(FShaderResourceParameter,CellsMin)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1346146"></a>

## FBuildPhysicsFieldClipmapCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 273 · prototype

```
FBuildPhysicsFieldClipmapCS::LAYOUT_FIELD(FShaderResourceParameter,CellsMax)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1346147"></a>

## FBuildPhysicsFieldClipmapCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 275 · prototype

```
FBuildPhysicsFieldClipmapCS::LAYOUT_FIELD(FShaderParameter,ClipmapResolution)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1346148"></a>

## FBuildPhysicsFieldClipmapCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 276 · prototype

```
FBuildPhysicsFieldClipmapCS::LAYOUT_FIELD(FShaderParameter,ClipmapDistance)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1346149"></a>

## FBuildPhysicsFieldClipmapCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 277 · prototype

```
FBuildPhysicsFieldClipmapCS::LAYOUT_FIELD(FShaderParameter,ClipmapCenter)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1346150"></a>

## FBuildPhysicsFieldClipmapCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 278 · prototype

```
FBuildPhysicsFieldClipmapCS::LAYOUT_FIELD(FShaderParameter,ClipmapCount)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1346151"></a>

## FBuildPhysicsFieldClipmapCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 279 · prototype

```
FBuildPhysicsFieldClipmapCS::LAYOUT_FIELD(FShaderParameter,ClipmapExponent)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1346152"></a>

## FBuildPhysicsFieldClipmapCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 281 · prototype

```
FBuildPhysicsFieldClipmapCS::LAYOUT_FIELD(FShaderParameter,TargetsIndex)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1346153"></a>

## FBuildPhysicsFieldClipmapCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 282 · prototype

```
FBuildPhysicsFieldClipmapCS::LAYOUT_FIELD(FShaderParameter,ValidTargets)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1346154"></a>

## FBuildPhysicsFieldClipmapCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 283 · prototype

```
FBuildPhysicsFieldClipmapCS::LAYOUT_FIELD(FShaderParameter,ValidCount)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1346155"></a>

## FBuildPhysicsFieldClipmapCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 284 · prototype

```
FBuildPhysicsFieldClipmapCS::LAYOUT_FIELD(FShaderParameter,TimeSeconds)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1346156"></a>

## FBuildPhysicsFieldClipmapCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 285 · prototype

```
FBuildPhysicsFieldClipmapCS::LAYOUT_FIELD(FShaderParameter,NumCells)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1346157"></a>

## FBuildPhysicsFieldClipmapCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 286 · prototype

```
FBuildPhysicsFieldClipmapCS::LAYOUT_FIELD(FShaderParameter,TargetCount)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1346158"></a>

## FResetPhysicsFieldClipmapCS::ShouldCompilePermutation

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 303 · function

```
bool FResetPhysicsFieldClipmapCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 303–306

```
305 Возвращает !IsMobilePlatform(Parameters.Platform) && IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5)
```

<a id="sym-1346159"></a>

## FResetPhysicsFieldClipmapCS::ModifyCompilationEnvironment

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 308 · function

```
void FResetPhysicsFieldClipmapCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 308–313

```
310 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
311 Вызывает OutEnvironment.SetDefine(TEXT("BUILD_FIELD_THREAD_GROUP_SIZE"), ThreadGroupSize)
312 Вызывает OutEnvironment.SetDefine(TEXT("MAX_PHYSICS_FIELD_TARGETS"), MAX_PHYSICS_FIELD_TARGETS)
```

<a id="sym-1346160"></a>

## FResetPhysicsFieldClipmapCS::FResetPhysicsFieldClipmapCS

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 315 · function

```
FResetPhysicsFieldClipmapCS::FResetPhysicsFieldClipmapCS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 315–332

```
316 Инициализирует — : FGlobalShader(Initializer)
318 Вызывает FieldClipmap.Bind(Initializer.ParameterMap, TEXT("FieldClipmap"))
319 Вызывает NumCells.Bind(Initializer.ParameterMap, TEXT("NumCells"))
321 Вызывает CellsOffsets.Bind(Initializer.ParameterMap, TEXT("CellsOffsets"))
322 Вызывает CellsMin.Bind(Initializer.ParameterMap, TEXT("CellsMin"))
323 Вызывает CellsMax.Bind(Initializer.ParameterMap, TEXT("CellsMax"))
325 Вызывает ClipmapResolution.Bind(Initializer.ParameterMap, TEXT("ClipmapResolution"))
326 Вызывает ClipmapCount.Bind(Initializer.ParameterMap, TEXT("ClipmapCount"))
328 Вызывает TargetsIndex.Bind(Initializer.ParameterMap, TEXT("TargetsIndex"))
329 Вызывает ValidTargets.Bind(Initializer.ParameterMap, TEXT("ValidTargets"))
330 Вызывает ValidCount.Bind(Initializer.ParameterMap, TEXT("ValidCount"))
331 Вызывает TargetCount.Bind(Initializer.ParameterMap, TEXT("TargetCount"))
```

<a id="sym-1346161"></a>

## FResetPhysicsFieldClipmapCS::FResetPhysicsFieldClipmapCS

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 334 · function

```
FResetPhysicsFieldClipmapCS::FResetPhysicsFieldClipmapCS()
```

AST · строки 334–336

```
335 Пустое тело функции.
```

<a id="sym-1346162"></a>

## FResetPhysicsFieldClipmapCS::SetParameters

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 338 · function

```
void FResetPhysicsFieldClipmapCS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,FPhysicsFieldResource * FieldResource,const float InTimeSeconds,const int32 InNumCells)
```

AST · строки 338–357

```
340 Если (FieldResource)
342   Вызывает SetUAVParameter(BatchedParameters, FieldClipmap, FieldResource->ClipmapBuffer.UAV)
343   Вызывает SetShaderValue(BatchedParameters, NumCells, InNumCells)
345   Вызывает SetSRVParameter(BatchedParameters, CellsOffsets, FieldResource->CellsOffsets.SRV)
346   Вызывает SetSRVParameter(BatchedParameters, CellsMin, FieldResource->CellsMin.SRV)
347   Вызывает SetSRVParameter(BatchedParameters, CellsMax, FieldResource->CellsMax.SRV)
349   Вызывает SetShaderValue(BatchedParameters, ClipmapResolution, FieldResource->FieldInfos.ClipmapResolution)
350   Вызывает SetShaderValue(BatchedParameters, ClipmapCount, FieldResource->FieldInfos.ClipmapCount)
352   Вызывает SetShaderValue(BatchedParameters, ValidTargets, FieldResource->FieldInfos.ValidTargets)
353   Вызывает SetShaderValue(BatchedParameters, ValidCount, FieldResource->FieldInfos.ValidCount)
354   Вызывает SetShaderValue(BatchedParameters, TargetsIndex, FieldResource->FieldInfos.PhysicsTargets)
355   Вызывает SetShaderValue(BatchedParameters, TargetCount, FieldResource->FieldInfos.TargetCount)
```

<a id="sym-1346163"></a>

## FResetPhysicsFieldClipmapCS::UnsetParameters

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 359 · function

```
void FResetPhysicsFieldClipmapCS::UnsetParameters(FRHIBatchedShaderUnbinds & BatchedUnbinds)
```

Передаёт управление UnsetUAVParameter с аргументами BatchedUnbinds, FieldClipmap. Сам вызов записан как отдельная инструкция.

AST · строки 359–362

```
361 Вызывает UnsetUAVParameter(BatchedUnbinds, FieldClipmap)
```

<a id="sym-1346164"></a>

## FResetPhysicsFieldClipmapCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 366 · prototype

```
FResetPhysicsFieldClipmapCS::LAYOUT_FIELD(FShaderResourceParameter,FieldClipmap)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1346165"></a>

## FResetPhysicsFieldClipmapCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 367 · prototype

```
FResetPhysicsFieldClipmapCS::LAYOUT_FIELD(FShaderParameter,NumCells)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1346166"></a>

## FResetPhysicsFieldClipmapCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 369 · prototype

```
FResetPhysicsFieldClipmapCS::LAYOUT_FIELD(FShaderResourceParameter,CellsOffsets)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1346167"></a>

## FResetPhysicsFieldClipmapCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 370 · prototype

```
FResetPhysicsFieldClipmapCS::LAYOUT_FIELD(FShaderResourceParameter,CellsMin)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1346168"></a>

## FResetPhysicsFieldClipmapCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 371 · prototype

```
FResetPhysicsFieldClipmapCS::LAYOUT_FIELD(FShaderResourceParameter,CellsMax)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1346169"></a>

## FResetPhysicsFieldClipmapCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 373 · prototype

```
FResetPhysicsFieldClipmapCS::LAYOUT_FIELD(FShaderParameter,ClipmapResolution)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1346170"></a>

## FResetPhysicsFieldClipmapCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 374 · prototype

```
FResetPhysicsFieldClipmapCS::LAYOUT_FIELD(FShaderParameter,ClipmapCount)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1346171"></a>

## FResetPhysicsFieldClipmapCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 376 · prototype

```
FResetPhysicsFieldClipmapCS::LAYOUT_FIELD(FShaderParameter,TargetsIndex)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1346172"></a>

## FResetPhysicsFieldClipmapCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 377 · prototype

```
FResetPhysicsFieldClipmapCS::LAYOUT_FIELD(FShaderParameter,ValidTargets)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1346173"></a>

## FResetPhysicsFieldClipmapCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 378 · prototype

```
FResetPhysicsFieldClipmapCS::LAYOUT_FIELD(FShaderParameter,ValidCount)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1346174"></a>

## FResetPhysicsFieldClipmapCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 379 · prototype

```
FResetPhysicsFieldClipmapCS::LAYOUT_FIELD(FShaderParameter,TargetCount)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1346175"></a>

## FPhysicsFieldResource::FPhysicsFieldResource

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 389 · function

```
FPhysicsFieldResource::FPhysicsFieldResource(const int32 TargetCount,const TArray<EFieldPhysicsType> & TargetTypes,const FPhysicsFieldInfos::BufferOffsets & VectorTargets,const FPhysicsFieldInfos::BufferOffsets & ScalarTargets,const FPhysicsFieldInfos::BufferOffsets & IntegerTargets,const FPhysicsFieldInfos::BufferOffsets & PhysicsTargets,const TStaticArray<UE::Core::TAlignedElement<FIntVector4,16>,MAX_PHYSICS_FIELD_TARGETS> & PhysicsBounds,const bool bBuildClipmap)
```

AST · строки 389–419

```
392 Инициализирует — : FRenderResource()
394 Записывает в FieldInfos.TargetCount значение TargetCount
395 Записывает в FieldInfos.TargetTypes значение TargetTypes
396 Записывает в FieldInfos.VectorTargets значение VectorTargets
397 Записывает в FieldInfos.ScalarTargets значение ScalarTargets
398 Записывает в FieldInfos.IntegerTargets значение IntegerTargets
399 Записывает в FieldInfos.PhysicsTargets значение PhysicsTargets
400 Записывает в FieldInfos.PhysicsBounds значение PhysicsBounds
401 Записывает в FieldInfos.bBuildClipmap значение bBuildClipmap
402 Записывает в FieldInfos.bShowFields значение false
404 Записывает в FieldInfos.ClipmapExponent значение GPhysicsFieldClipmapExponent
405 Записывает в FieldInfos.ClipmapCount значение GPhysicsFieldClipmapCount
406 Записывает в FieldInfos.ClipmapDistance значение GPhysicsFieldClipmapDistance
407 Записывает в FieldInfos.ClipmapResolution значение GPhysicsFieldClipmapResolution
409 Объявляет — const uint32 CellsCount = FieldInfos.ClipmapCount * EFieldPhysicsType::Field_PhysicsType_Max;
410 Вызывает FieldInfos.CellsOffsets.Init(0, CellsCount + 1)
411 Вызывает FieldInfos.CellsMin.Init(FIntVector4(0), CellsCount)
412 Вызывает FieldInfos.CellsMax.Init(FIntVector4(FieldInfos.ClipmapResolution), CellsCount)
414 Цикл — for (uint32 BoundIndex = 0; BoundIndex < MAX_PHYSICS_FIELD_TARGETS; ++BoundIndex)
416   Записывает в FieldInfos.BoundsOffsets[BoundIndex] значение 0
418 Записывает в FieldInfos.TimeSeconds значение 0.0
```

<a id="sym-1346176"></a>

## FPhysicsFieldResource::InitRHI

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 421 · function

```
void FPhysicsFieldResource::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 421–445

```
423 Вызывает SCOPE_CYCLE_COUNTER(STAT_PhysicsFields_UpdateResource_RT)
425 Объявляет — const int32 DatasCount = FieldInfos.ClipmapCount * FieldInfos.TargetCount;
426 Вызывает InitInternalBuffer<int32, 1, EPixelFormat::PF_R32_SINT>(RHICmdList, TEXT("PhysicsField_TargetOffsets"), EFieldPhysicsType::Field_PhysicsType_Max + 1, TargetsOffsets)
428 Вызывает InitInternalBuffer<FVector4f, 1, EPixelFormat::PF_A32B32G32R32F>(RHICmdList, TEXT("PhysicsField_BoundsMin"), 1, BoundsMin)
429 Вызывает InitInternalBuffer<FVector4f, 1, EPixelFormat::PF_A32B32G32R32F>(RHICmdList, TEXT("PhysicsField_BoundsMax"), 1, BoundsMax)
431 Вызывает InitInternalBuffer<float, 1, EPixelFormat::PF_R32_FLOAT>(RHICmdList, TEXT("PhysicsField_NodesParams"), 1, NodesParams)
432 Вызывает InitInternalBuffer<int32, 1, EPixelFormat::PF_R32_SINT>(RHICmdList, TEXT("PhysicsField_NodesOffsets"), 1, NodesOffsets)
434 Если (FieldInfos.bBuildClipmap)
436   Объявляет — const int32 CellsCount = FieldInfos.ClipmapCount * EFieldPhysicsType::Field_PhysicsType_Max;
437   Вызывает InitInternalBuffer<float, 1, EPixelFormat::PF_R32_FLOAT>(RHICmdList, TEXT("PhysicsField_ClipmapBuffer"), FieldInfos.ClipmapResolution * FieldInfos.ClipmapResolution * FieldInfos.ClipmapResolution * DatasCount, ClipmapBuffer)
438   Вызывает InitInternalBuffer<int32, 1, EPixelFormat::PF_R32_SINT>(RHICmdList, TEXT("PhysicsField_CellsOffsets"), CellsCount + 1, CellsOffsets)
439   Вызывает InitInternalBuffer<FIntVector4, 1, EPixelFormat::PF_R32G32B32A32_UINT>(RHICmdList, TEXT("PhysicsField_CellsMin"), CellsCount, CellsMin)
440   Вызывает InitInternalBuffer<FIntVector4, 1, EPixelFormat::PF_R32G32B32A32_UINT>(RHICmdList, TEXT("PhysicsField_CellsMax"), CellsCount, CellsMax )
442   Объявляет — FRHIComputeCommandList& RHICmdListCompute = FRHIComputeCommandList::Get(RHICmdList);
443   Вызывает RHICmdListCompute.Transition(FRHITransitionInfo(ClipmapBuffer.UAV, ERHIAccess::SRVCompute, ERHIAccess::SRVMask))
```

<a id="sym-1346177"></a>

## FPhysicsFieldResource::ReleaseRHI

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 447 · function

```
void FPhysicsFieldResource::ReleaseRHI()
```

AST · строки 447–462

```
449 Вызывает NodesParams.Release()
450 Вызывает NodesOffsets.Release()
451 Вызывает TargetsOffsets.Release()
452 Вызывает BoundsMin.Release()
453 Вызывает BoundsMax.Release()
455 Если (FieldInfos.bBuildClipmap)
457   Вызывает ClipmapBuffer.Release()
458   Вызывает CellsOffsets.Release()
459   Вызывает CellsMin.Release()
460   Вызывает CellsMax.Release()
```

<a id="sym-1346178"></a>

## FPhysicsFieldResource::UpdateBounds

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 464 · function

```
void FPhysicsFieldResource::UpdateBounds(const TArray<FVector> & TargetsMin,const TArray<FVector> & TargetsMax,const TStaticArray<int32,EFieldPhysicsType::Field_PhysicsType_Max+1> & TargetOffsets,const TStaticArray<int32,EFieldPhysicsType::Field_PhysicsType_Max+1> & BoundsOffsets)
```

AST · строки 464–531

```
467 Объявляет — const uint32 CellsCount = FieldInfos.ClipmapCount * EFieldPhysicsType::Field_PhysicsType_Max;
468 Вызывает FieldInfos.CellsOffsets.Init(0, CellsCount + 1)
469 Вызывает FieldInfos.CellsMin.Init(FIntVector4(0), CellsCount)
470 Вызывает FieldInfos.CellsMax.Init(FIntVector4(FieldInfos.ClipmapResolution), CellsCount)
472 Если (GPhysicsFieldEnableCulling == 1)
474   Записывает в FieldInfos.ValidCount значение 0
475   Перебор — for (auto& TargetType : FieldInfos.TargetTypes)
477     Если ((TargetOffsets[TargetType+1]- TargetOffsets[TargetType]) > 0)
479       Цикл — for (int32 ClipmapIndex = 0; ClipmapIndex < FieldInfos.ClipmapCount; ++ClipmapIndex)
481         Объявляет — const float ClipmapExtent = FieldInfos.ClipmapDistance * FMath::Pow( (float)FieldInfos.ClipmapExponent, (float)(ClipmapIndex + 1 - FieldInfos.ClipmapCount));
484         Объявляет — const float CellSize = 2.0 * ClipmapExtent / (FieldInfos.ClipmapResolution - 1.0);
486         Объявляет — const FVector GlobalMin = FieldInfos.ClipmapCenter - FVector(ClipmapExtent);
487         Объявляет — const FVector GlobalMax = FieldInfos.ClipmapCenter + FVector(ClipmapExtent);
489         Объявляет — const int32 CellIndex = FieldInfos.ValidCount * FieldInfos.ClipmapCount + ClipmapIndex;
491         Объявляет — const FVector& MinBound = TargetsMin[TargetType];
492         Объявляет — const FVector& MaxBound = TargetsMax[TargetType];
494         Записывает в FieldInfos.CellsMin[CellIndex] значение FIntVector4(0, 0, 0, 0)
495         Записывает в FieldInfos.CellsMax[CellIndex] значение FIntVector4(0, 0, 0, 0)
497         Если (MaxBound.X > MinBound.X && MaxBound.Y > MinBound.Y && MaxBound.Z > MinBound.Z)
499           Объявляет — FVector LocalMin = MaxVector(GlobalMin, MinBound) - GlobalMin;
500           Объявляет — FVector LocalMax = MinVector(GlobalMax, MaxBound) - GlobalMin;
502           Если (LocalMin.X < LocalMax.X && LocalMin.Y < LocalMax.Y && LocalMin.Z < LocalMax.Z)
504             Записывает в FieldInfos.CellsMin[CellIndex] значение FIntVector4(FMath::CeilToInt(LocalMin.X / CellSize - UE_KINDA_SMALL_NUMBER), FMath::CeilToInt(LocalMin.Y / CellSize - UE_KINDA_SMALL_NUMBER), FMath::CeilToInt(LocalMin.Z / CellSize - UE_KINDA_SMALL_NUMBER), 0)
507             Записывает в FieldInfos.CellsMax[CellIndex] значение FIntVector4(FMath::CeilToInt(LocalMax.X / CellSize + UE_KINDA_SMALL_NUMBER), FMath::CeilToInt(LocalMax.Y / CellSize + UE_KINDA_SMALL_NUMBER), FMath::CeilToInt(LocalMax.Z / CellSize + UE_KINDA_SMALL_NUMBER), 0)
511             Записывает в FieldInfos.CellsOffsets[CellIndex + 1] значение (FieldInfos.CellsMax[CellIndex].X - FieldInfos.CellsMin[CellIndex].X) * (FieldInfos.CellsMax[CellIndex].Y - FieldInfos.CellsMin[CellIndex].Y) * (FieldInfos.CellsMax[CellIndex].Z - FieldInfos.CellsMin[CellIndex].Z)
515             Объявляет — const float CellsRatio = FieldInfos.CellsOffsets[CellIndex + 1] / FMath::Pow(FieldInfos.ClipmapResolution, 3.0);
523       Записывает в FieldInfos.ValidTargets[FieldInfos.ValidCount++] значение TargetType
527 Цикл — for (uint32 CellsIndex = 1; CellsIndex < CellsCount + 1; ++CellsIndex)
529   Обновляет FieldInfos.CellsOffsets[CellsIndex] операцией += с FieldInfos.CellsOffsets[CellsIndex - 1]
```

<a id="sym-1346179"></a>

## FPhysicsFieldResource::UpdateResource

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 533 · function

```
void FPhysicsFieldResource::UpdateResource(FRHICommandList & RHICmdList,const TStaticArray<int32,EFieldPhysicsType::Field_PhysicsType_Max+1> & TargetsOffsetsDatas,const TArray<int32> & NodesOffsetsDatas,const TArray<float> & NodesParamsDatas,const TArray<FVector> & TargetsMinDatas,const TArray<FVector> & TargetsMaxDatas,const float TimeSeconds,const TArray<FVector4> & BoundsMinDatas,const TArray<FVector4> & BoundsMaxDatas,const TStaticArray<int32,EFieldPhysicsType::Field_PhysicsType_Max+1> & BoundsOffsetsDatas)
```

AST · строки 533–606

```
538 Вызывает SCOPE_CYCLE_COUNTER(STAT_PhysicsFields_UpdateResource_RT)
541 Вызывает RHI_BREADCRUMB_EVENT_STAT(RHICmdList, PhysicsFields_UpdateBuffers, "PhysicsFields_UpdateBuffers")
543 Вызывает UpdateInternalBuffer<float, 1, EPixelFormat::PF_R32_FLOAT>(RHICmdList, TEXT("PhysicsField_NodeParams"), NodesParamsDatas.Num(), NodesParamsDatas.GetData(), NodesParams, true)
544 Вызывает UpdateInternalBuffer<int32, 1, EPixelFormat::PF_R32_SINT>(RHICmdList, TEXT("PhysicsField_NodeOffset"), NodesOffsetsDatas.Num(), NodesOffsetsDatas.GetData(), NodesOffsets, true)
545 Вызывает UpdateInternalBuffer<int32, 1, EPixelFormat::PF_R32_SINT>(RHICmdList, TEXT("PhysicsField_TargetOffset"), TargetsOffsetsDatas.Num(), TargetsOffsetsDatas.GetData(), TargetsOffsets)
547 Записывает в FieldInfos.TimeSeconds значение TimeSeconds
548 Цикл — for (uint32 BoundIndex = 0; BoundIndex < EFieldPhysicsType::Field_PhysicsType_Max + 1; ++BoundIndex)
550   Записывает в FieldInfos.BoundsOffsets[BoundIndex] значение BoundsOffsetsDatas[BoundIndex]
554 Вызывает UpdateInternalBuffer<FVector4f, 1, EPixelFormat::PF_A32B32G32R32F>(RHICmdList, TEXT("PhysicsField_BoundsMin"), BoundsMinDatas.Num(), UE::LWC::ConvertArrayType<FVector4f>(BoundsMinDatas).GetData(), BoundsMin, true)
555 Вызывает UpdateInternalBuffer<FVector4f, 1, EPixelFormat::PF_A32B32G32R32F>(RHICmdList, TEXT("PhysicsField_BoundsMax"), BoundsMaxDatas.Num(), UE::LWC::ConvertArrayType<FVector4f>(BoundsMaxDatas).GetData(), BoundsMax, true)
558 Если (FieldInfos.bBuildClipmap)
560   Объявляет — const int32 CellsCount = FieldInfos.ClipmapCount * EFieldPhysicsType::Field_PhysicsType_Max;
562   Вызывает RHI_BREADCRUMB_EVENT_STAT(RHICmdList, PhysicsFields_ClearClipmap, "PhysicsFields_ClearClipmap")
564   Вызывает RHICmdList.Transition(FRHITransitionInfo(this->ClipmapBuffer.UAV, ERHIAccess::Unknown, ERHIAccess::UAVCompute))
566   Объявляет — TShaderMapRef<FResetPhysicsFieldClipmapCS> ComputeShader(GetGlobalShaderMap(GetFeatureLevel()));
567   Вызывает SetComputePipelineState(RHICmdList, ComputeShader.GetComputeShader())
569   Объявляет — const uint32 NumCells = FieldInfos.CellsOffsets[CellsCount];
570   Объявляет — const uint32 NumGroups = FMath::DivideAndRoundUp<int32>(NumCells, FResetPhysicsFieldClipmapCS::ThreadGroupSize);
572   Вызывает SetShaderParametersLegacyCS(RHICmdList, ComputeShader, this, TimeSeconds, NumCells)
573   Вызывает DispatchComputeShader(RHICmdList, ComputeShader.GetShader(), NumGroups, 1, 1)
574   Вызывает UnsetShaderParametersLegacyCS(RHICmdList, ComputeShader)
576   Вызывает RHICmdList.Transition(FRHITransitionInfo(this->ClipmapBuffer.UAV, ERHIAccess::Unknown, ERHIAccess::SRVCompute))
579   Вызывает RHI_BREADCRUMB_EVENT_STAT(RHICmdList, PhysicsFields_UpdateBuffers, "PhysicsFields_UpdateBuffers")
581   Записывает в FieldInfos.ClipmapCenter значение FieldInfos.ViewOrigin
582   Вызывает UpdateBounds(TargetsMinDatas, TargetsMaxDatas, TargetsOffsetsDatas, BoundsOffsetsDatas)
584   Вызывает UpdateInternalBuffer<int32, 1, EPixelFormat::PF_R32_SINT>(RHICmdList, TEXT("PhysicsField_CellsOffsets"), FieldInfos.CellsOffsets.Num(), FieldInfos.CellsOffsets.GetData(), CellsOffsets)
585   Вызывает UpdateInternalBuffer<FIntVector4, 1, EPixelFormat::PF_R32G32B32A32_UINT>(RHICmdList, TEXT("PhysicsField_CellsMin"), FieldInfos.CellsMin.Num(), FieldInfos.CellsMin.GetData(), CellsMin)
586   Вызывает UpdateInternalBuffer<FIntVector4, 1, EPixelFormat::PF_R32G32B32A32_UINT>(RHICmdList, TEXT("PhysicsField_CellsMax"), FieldInfos.CellsMax.Num(), FieldInfos.CellsMax.GetData(), CellsMax)
589   Вызывает RHI_BREADCRUMB_EVENT_STAT(RHICmdList, PhysicsFields_BuildClipmap, "PhysicsFields_BuildClipmap")
591   Вызывает RHICmdList.Transition(FRHITransitionInfo(this->ClipmapBuffer.UAV, ERHIAccess::Unknown, ERHIAccess::UAVCompute))
593   Объявляет — TShaderMapRef<FBuildPhysicsFieldClipmapCS> ComputeShader(GetGlobalShaderMap(GetFeatureLevel()));
594   Вызывает SetComputePipelineState(RHICmdList, ComputeShader.GetComputeShader())
596   Объявляет — const uint32 NumCells = FieldInfos.CellsOffsets[CellsCount];
597   Объявляет — const uint32 NumGroups = FMath::DivideAndRoundUp<int32>(NumCells, FBuildPhysicsFieldClipmapCS::ThreadGroupSize);
599   Вызывает SetShaderParametersLegacyCS(RHICmdList, ComputeShader, this, TimeSeconds, NumCells)
600   Вызывает DispatchComputeShader(RHICmdList, ComputeShader.GetShader(), NumGroups, 1, 1)
601   Вызывает UnsetShaderParametersLegacyCS(RHICmdList, ComputeShader)
603   Вызывает RHICmdList.Transition(FRHITransitionInfo(this->ClipmapBuffer.UAV, ERHIAccess::UAVCompute, ERHIAccess::SRVMask))
```

<a id="sym-1346180"></a>

## FPhysicsFieldInstance::InitInstance

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 612 · function

```
void FPhysicsFieldInstance::InitInstance(const TArray<EFieldPhysicsType> & TargetTypes,const bool bBuildClipmap,const bool bNeedsResource)
```

AST · строки 612–658

```
614 Объявляет — FPhysicsFieldInfos::BufferOffsets VectorTargets(InPlace, -1), ScalarTargets(InPlace, -1), IntegerTargets(InPlace, -1), PhysicsTargets(InPlace, -1);
615 Объявляет — TStaticArray<UE::Core::TAlignedElement<FIntVector4, 16>, MAX_PHYSICS_FIELD_TARGETS> PhysicsBounds(InPlace, FIntVector4(-1));
617 Объявляет — static const TArray<EFieldPhysicsType> VectorTypes = GetFieldTargetTypes(EFieldOutputType::Field_Output_Vector);
618 Объявляет — static const TArray<EFieldPhysicsType> ScalarTypes = GetFieldTargetTypes(EFieldOutputType::Field_Output_Scalar);
619 Объявляет — static const TArray<EFieldPhysicsType> IntegerTypes = GetFieldTargetTypes(EFieldOutputType::Field_Output_Integer);
621 Объявляет — int32 TargetIndex = 0;
622 Объявляет — int32 TargetCount = 0;
623 Перебор — for (auto& TargetType : TargetTypes)
625   Записывает в PhysicsTargets[TargetType] значение TargetCount
626   Объявляет — const EFieldOutputType OutputType = GetFieldTargetIndex(VectorTypes, ScalarTypes, IntegerTypes, TargetType, TargetIndex);
627   Если (OutputType == EFieldOutputType::Field_Output_Vector)
629     Записывает в VectorTargets[TargetIndex] значение TargetCount
630     Записывает в PhysicsBounds[TargetIndex].X значение TargetType
631     Обновляет TargetCount операцией += с 3
633   Иначе
633     Если (OutputType == EFieldOutputType::Field_Output_Scalar)
635       Записывает в ScalarTargets[TargetIndex] значение TargetCount
636       Записывает в PhysicsBounds[TargetIndex].Y значение TargetType
637       Обновляет TargetCount операцией += с 1
639     Иначе
639       Если (OutputType == EFieldOutputType::Field_Output_Integer)
641         Записывает в IntegerTargets[TargetIndex] значение TargetCount
642         Записывает в PhysicsBounds[TargetIndex].Z значение TargetType
643         Обновляет TargetCount операцией += с 1
647 Если (!FieldResource && bNeedsResource)
649   Записывает в FieldResource значение new FPhysicsFieldResource(TargetCount, TargetTypes, VectorTargets, ScalarTargets, IntegerTargets, PhysicsTargets, PhysicsBounds, bBuildClipmap)
651   Объявляет — FPhysicsFieldResource* LocalFieldResource = FieldResource;
652   Вызывает ENQUEUE_RENDER_COMMAND(FInitPhysicsFieldResourceCommand)( [LocalFieldResource](FRHICommandList& RHICmdList) { LocalFieldResource->InitResource(RHICmdList); })
```

<a id="sym-1346181"></a>

## FPhysicsFieldInstance::InitInstance::__anon431af3c80102

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 654 · function

```
FPhysicsFieldInstance::InitInstance::__anon431af3c80102(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 654–656

```
653 Захват лямбды — [LocalFieldResource]
655 Вызывает LocalFieldResource->InitResource(RHICmdList)
```

<a id="sym-1346182"></a>

## FPhysicsFieldInstance::ReleaseInstance

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 660 · function

```
void FPhysicsFieldInstance::ReleaseInstance()
```

AST · строки 660–680

```
662 Если (FieldResource)
664   Объявляет — FPhysicsFieldResource* LocalFieldResource = FieldResource;
665   Вызывает ENQUEUE_RENDER_COMMAND(FDestroyPhysicsFieldResourceCommand)( [LocalFieldResource] (FRHICommandListBase&) { LocalFieldResource->ReleaseResource(); delete LocalFieldResource; })
671   Записывает в FieldResource значение nullptr
674 Вызывает NodesOffsets.Empty()
675 Вызывает NodesParams.Empty()
676 Вызывает TargetsMax.Empty()
677 Вызывает TargetsMin.Empty()
678 Вызывает BoundsMin.Empty()
679 Вызывает BoundsMax.Empty()
```

<a id="sym-1346183"></a>

## FPhysicsFieldInstance::ReleaseInstance::__anon431af3c80202

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 667 · function

```
FPhysicsFieldInstance::ReleaseInstance::__anon431af3c80202(FRHICommandListBase&)
```

Лямбда AST · строки 667–670

```
666 Захват лямбды — [LocalFieldResource]
668 Вызывает LocalFieldResource->ReleaseResource()
669 Операция — delete LocalFieldResource
```

<a id="sym-1346184"></a>

## FPhysicsFieldInstance::UpdateInstance

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 682 · function

```
void FPhysicsFieldInstance::UpdateInstance(const float TimeSeconds,const bool bIsDebugBuffer)
```

AST · строки 682–803

```
684 Вызывает NodesOffsets.Reset()
685 Вызывает NodesParams.Reset()
687 Вызывает BoundsMin.Reset()
688 Вызывает BoundsMax.Reset()
690 Если (FieldResource)
692   Вызывает TargetsMin.Init(FVector(0), EFieldPhysicsType::Field_PhysicsType_Max)
693   Вызывает TargetsMax.Init(FVector(0), EFieldPhysicsType::Field_PhysicsType_Max)
695   Перебор — for (auto& TargetOffset : TargetsOffsets)
697     Записывает в TargetOffset значение 0
699   Перебор — for (auto& BoundsOffset : BoundsOffsets)
701     Записывает в BoundsOffset значение 0
703   Перебор — for (auto& TargetType : FieldResource->FieldInfos.TargetTypes)
705     Объявляет — const int32 NodeOffset = NodesOffsets.Num();
706     Объявляет — FVector TargetMin(FLT_MAX), TargetMax(-FLT_MAX);
707     Объявляет — int32 NumCommands = 0;
709     Объявляет — const EFieldOutputType OutputType = GetFieldTargetOutput(TargetType);
710     Перебор — for (auto& FieldCommand : FieldCommands)
712       Объявляет — const EFieldPhysicsType CommandType = GetFieldPhysicsType(FieldCommand.TargetAttribute);
713       Если (CommandType == TargetType)
715         Вызывает UPhysicsFieldComponent::BuildCommandBounds(FieldCommand)
718         Объявляет — FVector MinBounds = FieldCommand.BoundingBox.Min;
719         Объявляет — FVector MaxBounds = FieldCommand.BoundingBox.Max;
720         Если (bIsDebugBuffer && ((MinBounds.X <= -FLT_MAX) || (MaxBounds.X >= FLT_MAX)))
723           Записывает в MinBounds значение FieldCommand.CenterPosition - FVector(50, 50, 50)
724           Записывает в MaxBounds значение FieldCommand.CenterPosition + FVector(50, 50, 50)
726         Вызывает BoundsMin.Add(FVector4(MinBounds, 0.0))
727         Вызывает BoundsMax.Add(FVector4(MaxBounds, FieldCommand.MaxMagnitude))
729         Записывает в TargetMin значение MinVector(TargetMin, FieldCommand.BoundingBox.Min)
730         Записывает в TargetMax значение MaxVector(TargetMax, FieldCommand.BoundingBox.Max)
734         Если (NumCommands == 1)
738           Если (OutputType == EFieldOutputType::Field_Output_Integer)
740             Вызывает FConversionField<int32, float>::FillDefaultSetup(NodesOffsets, NodesParams)
744         Вызывает FieldCommand.RootNode->FillSetupDatas(NodesOffsets, NodesParams, FieldCommand.TimeCreation)
746         Если (NumCommands > 0)
749           Если (OutputType == EFieldOutputType::Field_Output_Vector)
751             Вызывает FSumVector::FillDefaultSetup(NodesOffsets, NodesParams)
754           Иначе
754             Если (OutputType == EFieldOutputType::Field_Output_Scalar)
756               Вызывает FSumScalar::FillDefaultSetup(NodesOffsets, NodesParams)
759             Иначе
759               Если (OutputType == EFieldOutputType::Field_Output_Integer)
761                 Вызывает FConversionField<int32, float>::FillDefaultSetup(NodesOffsets, NodesParams)
762                 Вызывает FSumScalar::FillDefaultSetup(NodesOffsets, NodesParams)
765         Операция — ++NumCommands
768     Записывает в BoundsOffsets[TargetType+1] значение NumCommands
769     Записывает в TargetsOffsets[TargetType+1] значение NodesOffsets.Num() - NodeOffset
771     Записывает в TargetsMin[TargetType] значение (NumCommands == 0) ? FVector(-FLT_MAX) : TargetMin
772     Записывает в TargetsMax[TargetType] значение (NumCommands == 0) ? FVector(FLT_MAX) : TargetMax
775   Цикл — for (uint32 FieldIndex = 1; FieldIndex < EFieldPhysicsType::Field_PhysicsType_Max + 1; ++FieldIndex)
777     Обновляет TargetsOffsets[FieldIndex] операцией += с TargetsOffsets[FieldIndex - 1]
778     Обновляет BoundsOffsets[FieldIndex] операцией += с BoundsOffsets[FieldIndex - 1]
781   Объявляет — TStaticArray<int32, EFieldPhysicsType::Field_PhysicsType_Max + 1> LocalTargetsOffsets = TargetsOffsets;
782   Объявляет — TArray<int32> LocalNodesOffsets = NodesOffsets;
783   Объявляет — TArray<float> LocalNodesParams = NodesParams;
785   Объявляет — TArray<FVector> LocalTargetsMin = TargetsMin;
786   Объявляет — TArray<FVector> LocalTargetsMax = TargetsMax;
788   Объявляет — TStaticArray<int32, EFieldPhysicsType::Field_PhysicsType_Max + 1> LocalBoundsOffsets = BoundsOffsets;
789   Объявляет — TArray<FVector4> LocalBoundsMin = BoundsMin;
790   Объявляет — TArray<FVector4> LocalBoundsMax = BoundsMax;
792   Объявляет — const float LocalTimeSeconds = TimeSeconds;
794   Объявляет — FPhysicsFieldResource* LocalFieldResource = FieldResource;
795   Вызывает ENQUEUE_RENDER_COMMAND(FUpdateFieldInstanceCommand)( [LocalFieldResource, LocalNodesParams, LocalNodesOffsets, LocalTargetsOffsets, LocalTargetsMin, LocalTargetsMax, LocalTimeSeconds, LocalBoundsOffsets, LocalBoundsMin, LocalBoundsMax](FRHICommandList& RHICmdList) { LocalFieldResource->UpdateResource(RHICmdList, LocalTargetsOffsets, LocalNodesOffsets, LocalNodesParams, LocalTargetsMin, LocalTargetsMax, LocalTimeSeconds, LocalBoundsMin, LocalBoundsMax, LocalBoundsOffsets); })
```

<a id="sym-1346185"></a>

## FPhysicsFieldInstance::UpdateInstance::__anon431af3c80302

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 797 · function

```
FPhysicsFieldInstance::UpdateInstance::__anon431af3c80302(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 797–800

```
796 Захват лямбды — [LocalFieldResource, LocalNodesParams, LocalNodesOffsets, LocalTargetsOffsets, LocalTargetsMin, LocalTargetsMax, LocalTimeSeconds, LocalBoundsOffsets, LocalBoundsMin, LocalBoundsMax]
798 Вызывает LocalFieldResource->UpdateResource(RHICmdList, LocalTargetsOffsets, LocalNodesOffsets, LocalNodesParams, LocalTargetsMin, LocalTargetsMax, LocalTimeSeconds, LocalBoundsMin, LocalBoundsMax, LocalBoundsOffsets)
```

<a id="sym-1346186"></a>

## UPhysicsFieldComponent::UPhysicsFieldComponent

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 810 · function

```
UPhysicsFieldComponent::UPhysicsFieldComponent()
```

AST · строки 810–814

```
812 Записывает в PrimaryComponentTick.bCanEverTick значение true
813 Записывает в PrimaryComponentTick.bStartWithTickEnabled значение true
```

<a id="sym-1346187"></a>

## UPhysicsFieldComponent::CreateRenderState_Concurrent

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 816 · function

```
void UPhysicsFieldComponent::CreateRenderState_Concurrent(FRegisterComponentContext * Context)
```

AST · строки 816–831

```
818 Вызывает SCOPE_CYCLE_COUNTER(STAT_PhysicsFields_CreateSceneProxy)
820 Вызывает Super::CreateRenderState_Concurrent(Context)
822 Если (!FieldProxy)
824   Записывает в FieldProxy значение new FPhysicsFieldSceneProxy(this)
827 Если (FieldProxy && GetWorld() && GetWorld()->Scene)
829   Вызывает GetWorld()->Scene->SetPhysicsField(FieldProxy)
```

<a id="sym-1346188"></a>

## UPhysicsFieldComponent::DestroyRenderState_Concurrent

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 833 · function

```
void UPhysicsFieldComponent::DestroyRenderState_Concurrent()
```

AST · строки 833–850

```
835 Вызывает Super::DestroyRenderState_Concurrent()
837 Если (FieldProxy && GetWorld() && GetWorld()->Scene)
839   Вызывает GetWorld()->Scene->ResetPhysicsField()
841   Объявляет — FPhysicsFieldSceneProxy* SceneProxy = FieldProxy;
842   Вызывает ENQUEUE_RENDER_COMMAND(FDestroySkyLightCommand)( [SceneProxy](FRHICommandList& RHICmdList) { delete SceneProxy; })
848   Записывает в FieldProxy значение nullptr
```

<a id="sym-1346189"></a>

## UPhysicsFieldComponent::DestroyRenderState_Concurrent::__anon431af3c80402

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 844 · function

```
UPhysicsFieldComponent::DestroyRenderState_Concurrent::__anon431af3c80402(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 844–846

```
843 Захват лямбды — [SceneProxy]
845 Операция — delete SceneProxy
```

<a id="sym-1346190"></a>

## UPhysicsFieldComponent::SendRenderDynamicData_Concurrent

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 852 · function

```
void UPhysicsFieldComponent::SendRenderDynamicData_Concurrent()
```

AST · строки 852–900

```
854 Вызывает SCOPE_CYCLE_COUNTER(STAT_PhysicsFields_SendRenderData)
856 Вызывает Super::SendRenderDynamicData_Concurrent()
858 Объявляет — static IConsoleVariable* TransientLifetimeCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.PhysicsField.Rendering.TransientLifetime"));
859 Объявляет — const float TransientLifetime = TransientLifetimeCVar ? TransientLifetimeCVar->GetFloat() : 0.0f;
861 Объявляет — TArray<uint8> FieldBuffers = { (uint8)(EFieldCommandBuffer::GPUFieldBuffer) ,(uint8)(EFieldCommandBuffer::GPUDebugBuffer) };
862 Цикл — for (uint32 FieldIndex = 0; FieldIndex < 2; ++FieldIndex)
864   Объявляет — FPhysicsFieldInstance*& LocalInstance = (FieldIndex == 0) ? FieldInstance : DebugInstance;
865   Если (LocalInstance)
867     Объявляет — const bool bPreviousUpdate = LocalInstance->FieldCommands.Num() > 0;
868     Объявляет — const bool bIsDebugBuffer = FieldIndex == 1;
870     Объявляет — const float TimeSeconds = GetWorld() ? GetWorld()->TimeSeconds : 0.0;
872     Вызывает LocalInstance->FieldCommands.Empty()
873     Вызывает LocalInstance->FieldCommands.Append(PersistentCommands[FieldBuffers[FieldIndex]])
874     Вызывает LocalInstance->FieldCommands.Append(TransientCommands[FieldBuffers[FieldIndex]])
875     Вызывает LocalInstance->FieldCommands.Append(ConstructionCommands[FieldBuffers[FieldIndex]])
877     Если (bIsDebugBuffer && TransientLifetime > 0.0f)
879       Цикл — for (int32 CommandIndex = TransientCommands[FieldBuffers[FieldIndex]].Num() - 1; CommandIndex >= 0; --CommandIndex)
881         Если (TimeSeconds - TransientCommands[FieldBuffers[FieldIndex]][CommandIndex].TimeCreation > TransientLifetime)
883           Вызывает TransientCommands[FieldBuffers[FieldIndex]].RemoveAt(CommandIndex)
887     Иначе
889       Вызывает TransientCommands[FieldBuffers[FieldIndex]].Empty()
892     Объявляет — const bool bCurrentUpdate = LocalInstance->FieldCommands.Num() > 0;
894     Если (bCurrentUpdate || bPreviousUpdate)
896       Вызывает LocalInstance->UpdateInstance(TimeSeconds, bIsDebugBuffer)
```

<a id="sym-1346191"></a>

## UPhysicsFieldComponent::OnRegister

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 902 · function

```
void UPhysicsFieldComponent::OnRegister()
```

AST · строки 902–946

```
904 Вызывает Super::OnRegister()
906 Объявляет — bool bNeedsResource = false;
907 Если (GetWorld() && GetWorld()->Scene )
909   Объявляет — const EShaderPlatform ShaderPlatfom = GetWorld()->Scene->GetShaderPlatform();
910   Записывает в bNeedsResource значение !IsMobilePlatform(ShaderPlatfom) && IsFeatureLevelSupported(ShaderPlatfom, ERHIFeatureLevel::SM5)
913 Объявляет — TArray<bool> bBuildClipmaps = { GPhysicsFieldBuildClipmap == 1, false };
914 Цикл — for (uint32 FieldIndex = 0; FieldIndex < 2; ++FieldIndex)
916   Объявляет — FPhysicsFieldInstance*& LocalInstance = (FieldIndex == 0) ? FieldInstance : DebugInstance;
917   Если (!LocalInstance)
919     Записывает в LocalInstance значение new FPhysicsFieldInstance()
921     Если (GPhysicsFieldSingleTarget == 1)
923       Объявляет — TArray<EFieldPhysicsType> TargetTypes = { EFieldPhysicsType::Field_LinearForce };
924       Вызывает LocalInstance->InitInstance(TargetTypes, bBuildClipmaps[FieldIndex], bNeedsResource)
926     Иначе
928       Объявляет — TArray<EFieldPhysicsType> TargetTypes = { EFieldPhysicsType::Field_DynamicState, EFieldPhysicsType::Field_LinearForce, EFieldPhysicsType::Field_ExternalClusterStrain, EFieldPhysicsType::Field_Kill, EFieldPhysicsType::Field_LinearVelocity, EFieldPhysicsType::Field_AngularVelociy, EFieldPhysicsType::Field_AngularTorque, EFieldPhysicsType::Field_InternalClusterStrain, EFieldPhysicsType::Field_DisableThreshold, EFieldPhysicsType::Field_SleepingThreshold, EFieldPhysicsType::Field_CollisionGroup, EFieldPhysicsType::Field_ActivateDisabled };
940       Вызывает TargetTypes.Sort()
942       Вызывает LocalInstance->InitInstance(TargetTypes, bBuildClipmaps[FieldIndex], bNeedsResource)
```

<a id="sym-1346192"></a>

## UPhysicsFieldComponent::OnUnregister

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 948 · function

```
void UPhysicsFieldComponent::OnUnregister()
```

AST · строки 948–967

```
950 Цикл — for (uint32 FieldIndex = 0; FieldIndex < 2; ++FieldIndex)
952   Объявляет — FPhysicsFieldInstance*& LocalInstance = (FieldIndex == 0) ? FieldInstance : DebugInstance;
953   Если (LocalInstance)
955     Вызывает LocalInstance->ReleaseInstance()
957     Объявляет — FPhysicsFieldInstance* LocalFieldInstance = LocalInstance;
958     Вызывает ENQUEUE_RENDER_COMMAND(FDestroyPhysicsFieldInstanceCommand)( [LocalFieldInstance](FRHICommandList& RHICmdList) { delete LocalFieldInstance; })
963     Записывает в LocalInstance значение nullptr
966 Вызывает Super::OnUnregister()
```

<a id="sym-1346193"></a>

## UPhysicsFieldComponent::OnUnregister::__anon431af3c80502

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 960 · function

```
UPhysicsFieldComponent::OnUnregister::__anon431af3c80502(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 960–962

```
959 Захват лямбды — [LocalFieldInstance]
961 Операция — delete LocalFieldInstance
```

<a id="sym-1346194"></a>

## UPhysicsFieldComponent::TickComponent

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 969 · function

```
void UPhysicsFieldComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 969–982

```
971 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
974 Записывает в PersistentCommands[(uint8)(EFieldCommandBuffer::CPUReadBuffer)] значение PersistentCommands[(uint8)(EFieldCommandBuffer::CPUWriteBuffer)]
975 Записывает в TransientCommands[(uint8)(EFieldCommandBuffer::CPUReadBuffer)] значение TransientCommands[(uint8)(EFieldCommandBuffer::CPUWriteBuffer)]
979 Вызывает TransientCommands[(uint8)(EFieldCommandBuffer::CPUWriteBuffer)].Reset()
981 Вызывает MarkRenderDynamicDataDirty()
```

<a id="sym-1346195"></a>

## UPhysicsFieldComponent::BuildCommandBounds

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 984 · function

```
void UPhysicsFieldComponent::BuildCommandBounds(FFieldSystemCommand & FieldCommand)
```

AST · строки 984–996

```
986 Записывает в FieldCommand.BoundingBox.Min значение FVector(-FLT_MAX)
987 Записывает в FieldCommand.BoundingBox.Max значение FVector(FLT_MAX)
988 Записывает в FieldCommand.MaxMagnitude значение 1.0
989 Записывает в FieldCommand.CenterPosition значение FVector::Zero()
991 Если (FieldCommand.RootNode.IsValid())
993   Записывает в FieldCommand.MaxMagnitude значение FieldCommand.RootNode->EvalMaxMagnitude()
994   Вызывает FieldCommand.RootNode->ComputeFieldBounds(FieldCommand.BoundingBox.Min, FieldCommand.BoundingBox.Max, FieldCommand.CenterPosition)
```

<a id="sym-1346196"></a>

## UPhysicsFieldComponent::AddTransientCommand

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 998 · function

```
void UPhysicsFieldComponent::AddTransientCommand(const FFieldSystemCommand & FieldCommand,const bool bIsWorldField)
```

AST · строки 998–1009

```
1000 Если (bIsWorldField)
1002   Вызывает TransientCommands[(uint8)(EFieldCommandBuffer::GPUFieldBuffer)].Add(FieldCommand)
1004 Иначе
1006   Вызывает TransientCommands[(uint8)(EFieldCommandBuffer::CPUWriteBuffer)].Add(FieldCommand)
1007   Вызывает TransientCommands[(uint8)(EFieldCommandBuffer::GPUDebugBuffer)].Add(FieldCommand)
```

<a id="sym-1346197"></a>

## UPhysicsFieldComponent::AddPersistentCommand

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 1011 · function

```
void UPhysicsFieldComponent::AddPersistentCommand(const FFieldSystemCommand & FieldCommand,const bool bIsWorldField)
```

AST · строки 1011–1022

```
1013 Если (bIsWorldField)
1015   Вызывает PersistentCommands[(uint8)(EFieldCommandBuffer::GPUFieldBuffer)].Add(FieldCommand)
1017 Иначе
1019   Вызывает PersistentCommands[(uint8)(EFieldCommandBuffer::CPUWriteBuffer)].Add(FieldCommand)
1020   Вызывает PersistentCommands[(uint8)(EFieldCommandBuffer::GPUDebugBuffer)].Add(FieldCommand)
```

<a id="sym-1346198"></a>

## UPhysicsFieldComponent::AddConstructionCommand

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 1024 · function

```
void UPhysicsFieldComponent::AddConstructionCommand(const FFieldSystemCommand & FieldCommand)
```

AST · строки 1024–1027

```
1026 Вызывает ConstructionCommands[(uint8)(EFieldCommandBuffer::GPUDebugBuffer)].Add(FieldCommand)
```

<a id="sym-1346199"></a>

## UPhysicsFieldComponent::RemoveTransientCommand

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 1029 · function

```
void UPhysicsFieldComponent::RemoveTransientCommand(const FFieldSystemCommand & FieldCommand,const bool bIsWorldField)
```

AST · строки 1029–1040

```
1031 Если (bIsWorldField)
1033   Вызывает TransientCommands[(uint8)(EFieldCommandBuffer::GPUFieldBuffer)].Remove(FieldCommand)
1035 Иначе
1037   Вызывает TransientCommands[(uint8)(EFieldCommandBuffer::CPUWriteBuffer)].Remove(FieldCommand)
1038   Вызывает TransientCommands[(uint8)(EFieldCommandBuffer::GPUDebugBuffer)].Remove(FieldCommand)
```

<a id="sym-1346200"></a>

## UPhysicsFieldComponent::RemovePersistentCommand

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 1042 · function

```
void UPhysicsFieldComponent::RemovePersistentCommand(const FFieldSystemCommand & FieldCommand,const bool bIsWorldField)
```

AST · строки 1042–1053

```
1044 Если (bIsWorldField)
1046   Вызывает PersistentCommands[(uint8)(EFieldCommandBuffer::GPUFieldBuffer)].Remove(FieldCommand)
1048 Иначе
1050   Вызывает PersistentCommands[(uint8)(EFieldCommandBuffer::CPUWriteBuffer)].Remove(FieldCommand)
1051   Вызывает PersistentCommands[(uint8)(EFieldCommandBuffer::GPUDebugBuffer)].Remove(FieldCommand)
```

<a id="sym-1346201"></a>

## FillFieldCommands

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 1055 · function

```
void FillFieldCommands(const TArray<FFieldSystemCommand> & InputCommands,const FBox & BoundingBox,const float TimeSeconds,TArray<FFieldSystemCommand> & OutputCommands)
```

AST · строки 1055–1079

```
1057 Объявляет — TArray<float> FieldTimes;
1058 Вызывает FieldTimes.Init(TimeSeconds, InputCommands.Num())
1061 Объявляет — uint32 CommandIndex = 0;
1062 Перебор — for (const FFieldSystemCommand& InputCommand : InputCommands)
1064   Объявляет — const int32 OutputIndex = OutputCommands.Find(InputCommand);
1065   Записывает в FieldTimes[CommandIndex++] значение (OutputIndex != INDEX_NONE) ? OutputCommands[OutputIndex].TimeCreation : TimeSeconds
1068 Вызывает OutputCommands.Empty()
1069 Записывает в CommandIndex значение 0
1071 Перебор — for (const FFieldSystemCommand& InputCommand : InputCommands)
1073   Если (InputCommand.BoundingBox.Intersect(BoundingBox))
1075     Записывает в OutputCommands.Add_GetRef(InputCommand).TimeCreation значение FieldTimes[CommandIndex]
1077   Операция — ++CommandIndex
```

<a id="sym-1346202"></a>

## UPhysicsFieldComponent::FillTransientCommands

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 1081 · function

```
void UPhysicsFieldComponent::FillTransientCommands(const bool bIsWorldField,const FBox & BoundingBox,const float TimeSeconds,TArray<FFieldSystemCommand> & OutputCommands) const
```

AST · строки 1081–1087

```
1083 Объявляет — const TArray<FFieldSystemCommand>& InputCommands = bIsWorldField ? TransientCommands[(uint8)(EFieldCommandBuffer::GPUFieldBuffer)] : TransientCommands[(uint8)(EFieldCommandBuffer::CPUReadBuffer)];
1086 Вызывает FillFieldCommands(InputCommands, BoundingBox, TimeSeconds, OutputCommands)
```

<a id="sym-1346203"></a>

## UPhysicsFieldComponent::FillPersistentCommands

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 1089 · function

```
void UPhysicsFieldComponent::FillPersistentCommands(const bool bIsWorldField,const FBox & BoundingBox,const float TimeSeconds,TArray<FFieldSystemCommand> & OutputCommands) const
```

AST · строки 1089–1095

```
1091 Объявляет — const TArray<FFieldSystemCommand>& InputCommands = bIsWorldField ? PersistentCommands[(uint8)(EFieldCommandBuffer::GPUFieldBuffer)] : PersistentCommands[(uint8)(EFieldCommandBuffer::CPUReadBuffer)];
1094 Вызывает FillFieldCommands(InputCommands, BoundingBox, TimeSeconds, OutputCommands)
```

<a id="sym-1346204"></a>

## GetFieldIndex

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 1097 · function

```
void GetFieldIndex(const uint32 FieldType,int32 & FieldIndex,EFieldOutputType & FieldOutput)
```

AST · строки 1097–1105

```
1099 Объявляет — const EFieldPhysicsType FieldPhysicsType = GetFieldPhysicsTypes()[FieldType];
1101 Объявляет — int32 TargetIndex = INDEX_NONE;
1102 Записывает в FieldOutput значение GetFieldTargetIndex(GetFieldTargetTypes(EFieldOutputType::Field_Output_Vector), GetFieldTargetTypes(EFieldOutputType::Field_Output_Scalar), GetFieldTargetTypes(EFieldOutputType::Field_Output_Integer), FieldPhysicsType, FieldIndex)
```

<a id="sym-1346205"></a>

## FPhysicsFieldSceneProxy::FPhysicsFieldSceneProxy

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 1111 · function

```
FPhysicsFieldSceneProxy::FPhysicsFieldSceneProxy(UPhysicsFieldComponent * PhysicsFieldComponent)
```

AST · строки 1111–1121

```
1113 Если (PhysicsFieldComponent && PhysicsFieldComponent->FieldInstance)
1115   Записывает в FieldResource значение PhysicsFieldComponent->FieldInstance->FieldResource
1117 Если (PhysicsFieldComponent && PhysicsFieldComponent->DebugInstance)
1119   Записывает в DebugResource значение PhysicsFieldComponent->DebugInstance->FieldResource
```

<a id="sym-1346206"></a>

## FPhysicsFieldSceneProxy::~FPhysicsFieldSceneProxy

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 1123 · function

```
FPhysicsFieldSceneProxy::~FPhysicsFieldSceneProxy()
```

AST · строки 1123–1124

```
1124 Пустое тело функции.
```

<a id="sym-1346207"></a>

## FVectorFieldAddOperator::BlendValues

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 1128 · function

```
void FVectorFieldAddOperator::BlendValues(const FVector & VectorValueA,const FVector & VectorValueB,FVector & VectorValueC)
```

AST · строки 1128–1131

```
1130 Записывает в VectorValueC значение VectorValueA + VectorValueB
```

<a id="sym-1346208"></a>

## FScalarFieldAddOperator::BlendValues

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 1136 · function

```
void FScalarFieldAddOperator::BlendValues(const float & VectorValueA,const float & VectorValueB,float & VectorValueC)
```

AST · строки 1136–1139

```
1138 Записывает в VectorValueC значение VectorValueA + VectorValueB
```

<a id="sym-1346209"></a>

## FIntegerFieldAddOperator::BlendValues

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 1144 · function

```
void FIntegerFieldAddOperator::BlendValues(const int32 & VectorValueA,const int32 & VectorValueB,int32 & VectorValueC)
```

AST · строки 1144–1147

```
1146 Записывает в VectorValueC значение VectorValueA + VectorValueB
```

<a id="sym-1346210"></a>

## EvaluateFieldNodes

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 1151 · function

```
void EvaluateFieldNodes(TArray<FFieldSystemCommand> & FieldCommands,const EFieldPhysicsType FieldType,FFieldContext & FieldContext,TArray<DataType> & ResultsArray,TArray<DataType> & MaxArray)
```

AST · строки 1151–1187

```
1154 Объявляет — bool HasMatchingCommand = false;
1155 Если (FieldCommands.Num() > 0 && ResultsArray.Num() == MaxArray.Num())
1157   Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraUpdateField_Object)
1158   Объявляет — TFieldArrayView<DataType> ResultsView(ResultsArray, 0, ResultsArray.Num());
1160   Объявляет — const float TimeSeconds = FieldContext.TimeSeconds;
1161   Цикл — for (int32 CommandIndex = 0; CommandIndex < FieldCommands.Num(); ++CommandIndex)
1163     Объявляет — const FName AttributeName = FieldCommands[CommandIndex].TargetAttribute;
1164     Записывает в FieldContext.TimeSeconds значение TimeSeconds - FieldCommands[CommandIndex].TimeCreation
1166     Объявляет — const EFieldPhysicsType CommandType = GetFieldPhysicsType(AttributeName);
1167     Если (CommandType == FieldType && FieldCommands[CommandIndex].RootNode.Get())
1169       Объявляет — FFieldNode<DataType>* RootNode = static_cast<FFieldNode<DataType>*>( FieldCommands[CommandIndex].RootNode.Get());
1172       Вызывает RootNode->Evaluate(FieldContext, ResultsView)
1173       Записывает в HasMatchingCommand значение true
1175       Цикл — for (int32 InstanceIdx = 0; InstanceIdx < MaxArray.Num(); ++InstanceIdx)
1178         Вызывает BlendOperator::BlendValues(MaxArray[InstanceIdx], ResultsArray[InstanceIdx], MaxArray[InstanceIdx])
1183 Если (!HasMatchingCommand)
1185   Вызывает MaxArray.Init(DataType(0), ResultsArray.Num())
```

<a id="sym-1346211"></a>

## EvaluateFieldVectorNodes

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 1189 · function

```
void EvaluateFieldVectorNodes(TArray<FFieldSystemCommand> & FieldCommands,const EFieldPhysicsType FieldType,FFieldContext & FieldContext,TArray<FVector> & ResultsArray,TArray<FVector> & MaxArray)
```

AST · строки 1189–1193

```
1192 Вызывает EvaluateFieldNodes<FVector, FVectorFieldAddOperator>(FieldCommands,FieldType,FieldContext,ResultsArray,MaxArray)
```

<a id="sym-1346212"></a>

## EvaluateFieldScalarNodes

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 1195 · function

```
void EvaluateFieldScalarNodes(TArray<FFieldSystemCommand> & FieldCommands,const EFieldPhysicsType FieldType,FFieldContext & FieldContext,TArray<float> & ResultsArray,TArray<float> & MaxArray)
```

AST · строки 1195–1199

```
1198 Вызывает EvaluateFieldNodes<float, FScalarFieldAddOperator>(FieldCommands,FieldType,FieldContext,ResultsArray,MaxArray)
```

<a id="sym-1346213"></a>

## EvaluateFieldIntegerNodes

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 1201 · function

```
void EvaluateFieldIntegerNodes(TArray<FFieldSystemCommand> & FieldCommands,const EFieldPhysicsType FieldType,FFieldContext & FieldContext,TArray<int32> & ResultsArray,TArray<int32> & MaxArray)
```

AST · строки 1201–1205

```
1204 Вызывает EvaluateFieldNodes<int32, FIntegerFieldAddOperator>(FieldCommands,FieldType,FieldContext,ResultsArray,MaxArray)
```

<a id="sym-1346214"></a>

## UPhysicsFieldStatics::UPhysicsFieldStatics

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 1207 · function

```
UPhysicsFieldStatics::UPhysicsFieldStatics(class FObjectInitializer const & ObjectInitializer)
```

AST · строки 1207–1210

```
1208 Инициализирует — : Super(ObjectInitializer)
1209 Пустое тело функции.
```

<a id="sym-1346215"></a>

## UPhysicsFieldStatics::EvalPhysicsVectorField

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 1212 · function

```
FVector UPhysicsFieldStatics::EvalPhysicsVectorField(const UObject * WorldContextObject,const FVector & WorldPosition,const EFieldVectorType TargetType)
```

AST · строки 1212–1241

```
1214 Если (UWorld* ThisWorld = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
1216   Объявляет — FFieldExecutionDatas ExecutionDatas;
1217   Вызывает ExecutionDatas.SamplePositions.Init(WorldPosition, 1)
1218   Вызывает ExecutionDatas.SampleIndices.Init(FFieldContextIndex(0,0),1)
1220   Объявляет — TArray<FVector>& SampleResults = ExecutionDatas.VectorResults[(uint8)EFieldCommandResultType::FinalResult];
1221   Вызывает SampleResults.Init(FVector::ZeroVector, 1)
1223   Объявляет — TArray<FVector> SampleMax;
1224   Вызывает SampleMax.Init(FVector::ZeroVector, 1)
1226   Объявляет — FFieldContext FieldContext{ ExecutionDatas, FFieldContext::UniquePointerMap(), ThisWorld->TimeSeconds };
1232   Объявляет — const EFieldPhysicsType PhysicsType = GetFieldTargetTypes(Field_Output_Vector)[TargetType];
1233   Объявляет — UPhysicsFieldComponent* FieldComponent = ThisWorld->PhysicsField;
1234   Если (FieldComponent && FieldComponent->FieldInstance)
1236     Вызывает EvaluateFieldVectorNodes(FieldComponent->FieldInstance->FieldCommands, PhysicsType, FieldContext, SampleResults, SampleMax)
1237     Возвращает SampleMax[0]
1240 Возвращает FVector::Zero()
```

<a id="sym-1346216"></a>

## UPhysicsFieldStatics::EvalPhysicsScalarField

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 1243 · function

```
float UPhysicsFieldStatics::EvalPhysicsScalarField(const UObject * WorldContextObject,const FVector & WorldPosition,const EFieldScalarType TargetType)
```

AST · строки 1243–1272

```
1245 Если (UWorld* ThisWorld = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
1247   Объявляет — FFieldExecutionDatas ExecutionDatas;
1248   Вызывает ExecutionDatas.SamplePositions.Init(WorldPosition, 1)
1249   Вызывает ExecutionDatas.SampleIndices.Init(FFieldContextIndex(0,0),1)
1251   Объявляет — TArray<float>& SampleResults = ExecutionDatas.ScalarResults[(uint8)EFieldCommandResultType::FinalResult];
1252   Вызывает SampleResults.Init(0.0f, 1)
1254   Объявляет — TArray<float> SampleMax;
1255   Вызывает SampleMax.Init(0.0f, 1)
1257   Объявляет — FFieldContext FieldContext{ ExecutionDatas, FFieldContext::UniquePointerMap(), ThisWorld->TimeSeconds };
1263   Объявляет — const EFieldPhysicsType PhysicsType = GetFieldTargetTypes(Field_Output_Scalar)[TargetType];
1264   Объявляет — UPhysicsFieldComponent* FieldComponent = ThisWorld->PhysicsField;
1265   Если (FieldComponent && FieldComponent->FieldInstance)
1267     Вызывает EvaluateFieldScalarNodes(FieldComponent->FieldInstance->FieldCommands, PhysicsType, FieldContext, SampleResults, SampleMax)
1268     Возвращает SampleMax[0]
1271 Возвращает 0.0
```

<a id="sym-1346217"></a>

## UPhysicsFieldStatics::EvalPhysicsIntegerField

Source/Runtime/Engine/Private/PhysicsField/PhysicsFieldComponent.cpp, строка 1274 · function

```
int32 UPhysicsFieldStatics::EvalPhysicsIntegerField(const UObject * WorldContextObject,const FVector & WorldPosition,const EFieldIntegerType TargetType)
```

AST · строки 1274–1303

```
1276 Если (UWorld* ThisWorld = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
1278   Объявляет — FFieldExecutionDatas ExecutionDatas;
1279   Вызывает ExecutionDatas.SamplePositions.Init(WorldPosition, 1)
1280   Вызывает ExecutionDatas.SampleIndices.Init(FFieldContextIndex(0,0),1)
1282   Объявляет — TArray<int32>& SampleResults = ExecutionDatas.IntegerResults[(uint8)EFieldCommandResultType::FinalResult];
1283   Вызывает SampleResults.Init(0, 1)
1285   Объявляет — TArray<int32> SampleMax;
1286   Вызывает SampleMax.Init(0, 1)
1288   Объявляет — FFieldContext FieldContext{ ExecutionDatas, FFieldContext::UniquePointerMap(), ThisWorld->TimeSeconds };
1294   Объявляет — const EFieldPhysicsType PhysicsType = GetFieldTargetTypes(Field_Output_Scalar)[TargetType];
1295   Объявляет — UPhysicsFieldComponent* FieldComponent = ThisWorld->PhysicsField;
1296   Если (FieldComponent && FieldComponent->FieldInstance)
1298     Вызывает EvaluateFieldIntegerNodes(FieldComponent->FieldInstance->FieldCommands, PhysicsType, FieldContext, SampleResults, SampleMax)
1299     Возвращает SampleMax[0]
1302 Возвращает 0
```

<a id="sym-1346218"></a>

## APhysicsVolume::APhysicsVolume

Source/Runtime/Engine/Private/PhysicsVolume.cpp, строка 10 · function

```
APhysicsVolume::APhysicsVolume(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–21

```
11 Инициализирует — : Super(ObjectInitializer)
13 Объявляет — static FName CollisionProfileName("OverlapAllDynamic");
14 Вызывает GetBrushComponent()->SetCollisionProfileName(CollisionProfileName)
16 Записывает в FluidFriction значение UPhysicsSettings::Get()->DefaultFluidFriction
17 Записывает в TerminalVelocity значение UPhysicsSettings::Get()->DefaultTerminalVelocity
18 Записывает в bAlwaysRelevant значение true
19 Вызывает SetNetUpdateFrequency(0.1f)
20 Вызывает SetReplicatingMovement(false)
```

<a id="sym-1346219"></a>

## APhysicsVolume::LoadedFromAnotherClass

Source/Runtime/Engine/Private/PhysicsVolume.cpp, строка 24 · function

```
void APhysicsVolume::LoadedFromAnotherClass(const FName & OldClassName)
```

AST · строки 24–37

```
26 Вызывает Super::LoadedFromAnotherClass(OldClassName)
28 Если (GetLinkerUEVersion() < VER_UE4_REMOVE_DYNAMIC_VOLUME_CLASSES)
30   Объявляет — static FName DynamicPhysicsVolume_NAME("DynamicPhysicsVolume");
32   Если (OldClassName == DynamicPhysicsVolume_NAME)
34     Записывает в GetBrushComponent()->Mobility значение EComponentMobility::Movable
```

<a id="sym-1346220"></a>

## APhysicsVolume::PostInitializeComponents

Source/Runtime/Engine/Private/PhysicsVolume.cpp, строка 40 · function

```
void APhysicsVolume::PostInitializeComponents()
```

AST · строки 40–44

```
42 Вызывает Super::PostInitializeComponents()
43 Вызывает GetWorld()->AddPhysicsVolume(this)
```

<a id="sym-1346221"></a>

## APhysicsVolume::Destroyed

Source/Runtime/Engine/Private/PhysicsVolume.cpp, строка 46 · function

```
void APhysicsVolume::Destroyed()
```

AST · строки 46–54

```
48 Объявляет — UWorld* MyWorld = GetWorld();
49 Если (MyWorld)
51   Вызывает MyWorld->RemovePhysicsVolume(this)
53 Вызывает Super::Destroyed()
```

<a id="sym-1346222"></a>

## APhysicsVolume::EndPlay

Source/Runtime/Engine/Private/PhysicsVolume.cpp, строка 56 · function

```
void APhysicsVolume::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 56–88

```
58 Объявляет — UWorld* MyWorld = GetWorld();
59 Если (MyWorld)
61   Вызывает MyWorld->RemovePhysicsVolume(this)
63   Если ((EndPlayReason == EEndPlayReason::RemovedFromWorld) || (EndPlayReason == EEndPlayReason::Destroyed))
66     Объявляет — UPrimitiveComponent* VolumeBrushComponent = GetBrushComponent();
67     Объявляет — const bool bSavedGenerateOverlapEvents = VolumeBrushComponent->GetGenerateOverlapEvents();
68     Вызывает VolumeBrushComponent->SetGenerateOverlapEvents(false)
73     Объявляет — const TArray<FOverlapInfo>& Overlaps = VolumeBrushComponent->GetOverlapInfos();
74     Перебор — for (const FOverlapInfo& Info : Overlaps)
76       Объявляет — UPrimitiveComponent* OtherPrim = Info.OverlapInfo.GetComponent();
77       Если (OtherPrim && OtherPrim->GetShouldUpdatePhysicsVolume())
79         Вызывает OtherPrim->UpdatePhysicsVolume(true)
84     Вызывает VolumeBrushComponent->SetGenerateOverlapEvents(bSavedGenerateOverlapEvents)
87 Вызывает Super::EndPlay(EndPlayReason)
```

<a id="sym-1346223"></a>

## APhysicsVolume::IsOverlapInVolume

Source/Runtime/Engine/Private/PhysicsVolume.cpp, строка 91 · function

```
bool APhysicsVolume::IsOverlapInVolume(const class USceneComponent & TestComponent) const
```

AST · строки 91–115

```
93 Объявляет — bool bInsideVolume = true;
94 Если (!bPhysicsOnContact)
96   Объявляет — FVector ClosestPoint(0.f);
99   Объявляет — UPrimitiveComponent* RootPrimitive = Cast<UPrimitiveComponent>(GetRootComponent());
100   Если (RootPrimitive)
102     Объявляет — float DistToCollisionSqr = -1.f;
103     Если (RootPrimitive->GetSquaredDistanceToCollision(TestComponent.GetComponentLocation(), DistToCollisionSqr, ClosestPoint))
105       Записывает в bInsideVolume значение (DistToCollisionSqr == 0.f)
107     Иначе
109       Записывает в bInsideVolume значение false
114 Возвращает bInsideVolume
```

<a id="sym-1346224"></a>

## APhysicsVolume::GetGravityZ

Source/Runtime/Engine/Private/PhysicsVolume.cpp, строка 117 · function

```
float APhysicsVolume::GetGravityZ() const
```

AST · строки 117–121

```
119 Объявляет — const UWorld* MyWorld = GetWorld();
120 Возвращает MyWorld ? MyWorld->GetGravityZ() : UPhysicsSettings::Get()->DefaultGravityZ
```

<a id="sym-1346225"></a>

## APhysicsVolume::ActorEnteredVolume

Source/Runtime/Engine/Private/PhysicsVolume.cpp, строка 123 · function

```
void APhysicsVolume::ActorEnteredVolume(AActor * Other)
```

AST · строки 123–123

```
123 Пустое тело функции.
```

<a id="sym-1346226"></a>

## APhysicsVolume::ActorLeavingVolume

Source/Runtime/Engine/Private/PhysicsVolume.cpp, строка 125 · function

```
void APhysicsVolume::ActorLeavingVolume(AActor * Other)
```

AST · строки 125–125

```
125 Пустое тело функции.
```

<a id="sym-1346227"></a>

## __anonb653bc5c0111::DefaultSoftObjectPathFixupFunction

Source/Runtime/Engine/Private/PieFixupSerializer.cpp, строка 14 · function

```
void __anonb653bc5c0111::DefaultSoftObjectPathFixupFunction(int32,FSoftObjectPath &)
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-1346228"></a>

## FPIEFixupSerializer::FPIEFixupSerializer

Source/Runtime/Engine/Private/PieFixupSerializer.cpp, строка 17 · function

```
FPIEFixupSerializer::FPIEFixupSerializer(UObject * InRoot,int32 InPIEInstanceID)
```

AST · строки 17–20

```
18 Инициализирует — : FPIEFixupSerializer(InRoot, InPIEInstanceID, DefaultSoftObjectPathFixupFunction)
19 Пустое тело функции.
```

<a id="sym-1346229"></a>

## FPIEFixupSerializer::FPIEFixupSerializer

Source/Runtime/Engine/Private/PieFixupSerializer.cpp, строка 22 · function

```
FPIEFixupSerializer::FPIEFixupSerializer(UObject * InRoot,int32 InPIEInstanceID,TFunctionRef<void (int32,FSoftObjectPath &)> InSoftObjectPathFixupFunction)
```

AST · строки 22–33

```
23 Инициализирует — : SoftObjectPathFixupFunction(InSoftObjectPathFixupFunction) , Root(InRoot) , PIEInstanceID(InPIEInstanceID)
27 Записывает в this->ArShouldSkipBulkData значение true
28 Записывает в this->ArIsObjectReferenceCollector значение true
29 Записывает в this->ArIsModifyingWeakAndStrongReferences значение true
32 Вызывает SetShouldSkipCompilingAssets(true)
```

<a id="sym-1346230"></a>

## FPIEFixupSerializer::ShouldSkipProperty

Source/Runtime/Engine/Private/PieFixupSerializer.cpp, строка 35 · function

```
bool FPIEFixupSerializer::ShouldSkipProperty(const FProperty * InProperty) const
```

AST · строки 35–38

```
37 Возвращает InProperty->IsA<FMulticastDelegateProperty>() || FArchiveUObject::ShouldSkipProperty(InProperty)
```

<a id="sym-1346231"></a>

## FPIEFixupSerializer::operator <<

Source/Runtime/Engine/Private/PieFixupSerializer.cpp, строка 40 · function

```
FArchive & FPIEFixupSerializer::operator <<(UObject * & Object)
```

Границы Ctags · строки 40–82

```
42 Если (Object && (Object == Root ||Object->IsIn(Root)) && !VisitedObjects.Contains(Object))
44   Вызывает VisitedObjects.Add(Object)
46   Ветка препроцессора — #if WITH_EDITOR
47     Если (UPackage* ExternalPackage = Object->GetExternalPackage())
49       Вызывает checkf(Object->IsPackageExternal(), TEXT("Expected an external package. Package: '%s'. Object: '%s'."), *ExternalPackage->GetFullName(), *Object->GetFullName())
50       Вызывает checkf(ExternalPackage->HasAnyPackageFlags(PKG_PlayInEditor), TEXT("Package missing the PKG_PlayInEditor flag. Package: '%s'. Object: '%s'."), *ExternalPackage->GetFullName(), *Object->GetFullName())
51       Вызывает ExternalPackage->SetPIEInstanceID(PIEInstanceID)
56   Если (!Cast<UInstancedStaticMeshComponent>(Object))
58     Если (RecursionCount > 0)
60       Вызывает DeferredSerialize.Add(Object)
62     Иначе
64       Операция — RecursionCount++
65       Вызывает Object->Serialize(*this)
66       Операция — RecursionCount--
71 Если (RecursionCount == 0)
73   Операция — RecursionCount++
74   Цикл с условием — while (DeferredSerialize.Num())
76     Вызывает DeferredSerialize.Pop(EAllowShrinking::No)->Serialize(*this)
78   Операция — RecursionCount--
81 Возвращает *this
```

<a id="sym-1346232"></a>

## FPIEFixupSerializer::operator <<

Source/Runtime/Engine/Private/PieFixupSerializer.cpp, строка 84 · function

```
FArchive & FPIEFixupSerializer::operator <<(FSoftObjectPath & Value)
```

Границы Ctags · строки 84–88

```
86 Вызывает Value.FixupForPIE(PIEInstanceID, SoftObjectPathFixupFunction)
87 Возвращает *this
```

<a id="sym-1346233"></a>

## FPIEFixupSerializer::operator <<

Source/Runtime/Engine/Private/PieFixupSerializer.cpp, строка 90 · function

```
FArchive & FPIEFixupSerializer::operator <<(FLazyObjectPtr & Value)
```

Границы Ctags · строки 90–94

```
92 Вызывает Value.FixupForPIE(PIEInstanceID)
93 Возвращает *this
```

<a id="sym-1346234"></a>

## FPIEFixupSerializer::operator <<

Source/Runtime/Engine/Private/PieFixupSerializer.cpp, строка 96 · function

```
FArchive & FPIEFixupSerializer::operator <<(FSoftObjectPtr & Value)
```

Границы Ctags · строки 96–101

```
99 Операция — *this << Value.GetUniqueID()
100 Возвращает *this
```

<a id="sym-1346235"></a>

## FPIEFixupSerializerTest::RunTest

Source/Runtime/Engine/Private/PieFixupSerializer.cpp, строка 109 · function

```
bool FPIEFixupSerializerTest::RunTest(const FString & Parameters)
```

AST · строки 109–142

```
111 Объявляет — FName PackageName = MakeUniqueObjectName(nullptr, UPackage::StaticClass(), FName("/Memory/PieFixupTest"));
112 Объявляет — UPackage* Package = NewObject<UPackage>(nullptr, UPackage::StaticClass(), PackageName);
113 Объявляет — UPieFixupTestObject* Obj = NewObject<UPieFixupTestObject>(Package);
114 Записывает в Obj->Path значение TEXT("/Game/Maps/Arena.Arena:PersistentLevel.SpawnPoint.Root")
115 Записывает в Obj->TypedPtr значение TSoftObjectPtr<AActor>(FSoftObjectPath(TEXT("/Game/Maps/Arena.Arena:PersistentLevel.Target")))
117 Записывает в Obj->Struct.Path значение Obj->Path
118 Записывает в Obj->Struct.TypedPtr значение Obj->TypedPtr
120 Объявляет — FPieFixupStructWithSoftObjectPath& InArray = Obj->Array.AddZeroed_GetRef();
121 Записывает в InArray.Path значение Obj->Path
122 Записывает в InArray.TypedPtr значение Obj->TypedPtr
124 Объявляет — int32 PieInstanceID = 3;
125 Объявляет — FPIEFixupSerializer Fixup(Package, PieInstanceID );
126 Операция — Fixup << Obj
128 Вызывает TestEqual(TEXT("Path is fixed up"), Obj->Path.ToString(), FString::Printf(TEXT("/Game/Maps/%s_%d_Arena.Arena:PersistentLevel.SpawnPoint.Root"), PLAYWORLD_PACKAGE_PREFIX, PieInstanceID))
130 Вызывает TestEqual(TEXT("Ptr is fixed up"), Obj->TypedPtr.GetUniqueID().ToString(), FString::Printf(TEXT("/Game/Maps/%s_%d_Arena.Arena:PersistentLevel.Target"), PLAYWORLD_PACKAGE_PREFIX, PieInstanceID))
132 Вызывает TestEqual(TEXT("Path in struct is fixed up"), Obj->Struct.Path.ToString(), FString::Printf(TEXT("/Game/Maps/%s_%d_Arena.Arena:PersistentLevel.SpawnPoint.Root"), PLAYWORLD_PACKAGE_PREFIX, PieInstanceID))
134 Вызывает TestEqual(TEXT("Ptr in struct is fixed up"), Obj->Struct.TypedPtr.GetUniqueID().ToString(), FString::Printf(TEXT("/Game/Maps/%s_%d_Arena.Arena:PersistentLevel.Target"), PLAYWORLD_PACKAGE_PREFIX, PieInstanceID))
136 Вызывает TestEqual(TEXT("Path in array of structs is fixed up "), InArray.Path.ToString(), FString::Printf(TEXT("/Game/Maps/%s_%d_Arena.Arena:PersistentLevel.SpawnPoint.Root"), PLAYWORLD_PACKAGE_PREFIX, PieInstanceID))
138 Вызывает TestEqual(TEXT("Ptr in array of structs is fixed up "), InArray.TypedPtr.GetUniqueID().ToString(), FString::Printf(TEXT("/Game/Maps/%s_%d_Arena.Arena:PersistentLevel.Target"), PLAYWORLD_PACKAGE_PREFIX, PieInstanceID))
141 Возвращает true
```

<a id="sym-1346236"></a>

## FPIEFixupSerializer::FPIEFixupSerializer

Source/Runtime/Engine/Private/PieFixupSerializer.h, строка 11 · prototype

```
FPIEFixupSerializer::FPIEFixupSerializer(UObject * InRoot,int32 InPIEInstanceID)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346228)

<a id="sym-1346237"></a>

## FPIEFixupSerializer::FPIEFixupSerializer

Source/Runtime/Engine/Private/PieFixupSerializer.h, строка 12 · prototype

```
FPIEFixupSerializer::FPIEFixupSerializer(UObject * InRoot,int32 InPIEInstanceID,TFunctionRef<void (int32,FSoftObjectPath &)> InSoftObjectPathFixupFunction)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346229)

<a id="sym-1346238"></a>

## FPIEFixupSerializer::ShouldSkipProperty

Source/Runtime/Engine/Private/PieFixupSerializer.h, строка 14 · prototype

```
bool FPIEFixupSerializer::ShouldSkipProperty(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346230)

<a id="sym-1346239"></a>

## FPIEFixupSerializer::operator <<

Source/Runtime/Engine/Private/PieFixupSerializer.h, строка 16 · prototype

```
FArchive & FPIEFixupSerializer::operator <<(UObject * & Object)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346231)

<a id="sym-1346240"></a>

## FPIEFixupSerializer::operator <<

Source/Runtime/Engine/Private/PieFixupSerializer.h, строка 17 · prototype

```
FArchive & FPIEFixupSerializer::operator <<(FSoftObjectPath & Value)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346232)

<a id="sym-1346241"></a>

## FPIEFixupSerializer::operator <<

Source/Runtime/Engine/Private/PieFixupSerializer.h, строка 18 · prototype

```
FArchive & FPIEFixupSerializer::operator <<(FLazyObjectPtr & LazyObjectPtr)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346233)

<a id="sym-1346242"></a>

## FPIEFixupSerializer::operator <<

Source/Runtime/Engine/Private/PieFixupSerializer.h, строка 19 · prototype

```
FArchive & FPIEFixupSerializer::operator <<(FSoftObjectPtr & Value)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346234)

<a id="sym-1346243"></a>

## FPlanarReflectionSceneProxy::FPlanarReflectionSceneProxy

Source/Runtime/Engine/Private/PlanarReflectionSceneProxy.cpp, строка 11 · function

```
FPlanarReflectionSceneProxy::FPlanarReflectionSceneProxy(UPlanarReflectionComponent * Component)
```

AST · строки 11–47

```
11 Инициализирует — : bIsStereo(false), RenderTarget(nullptr)
14 Объявляет — float ClampedFadeStart = FMath::Max(Component->DistanceFromPlaneFadeoutStart, 0.0f);
15 Объявляет — float ClampedFadeEnd = FMath::Max(Component->DistanceFromPlaneFadeoutEnd, 0.0f);
17 Записывает в DistanceFromPlaneFadeEnd значение ClampedFadeEnd
19 Объявляет — float DistanceFadeScale = 1.0f / FMath::Max(ClampedFadeEnd - ClampedFadeStart, UE_DELTA);
21 Записывает в PlanarReflectionParameters значение FVector( DistanceFadeScale, -ClampedFadeStart * DistanceFadeScale, Component->NormalDistortionStrength)
26 Объявляет — const float CosFadeStart = FMath::Cos(FMath::Clamp(Component->AngleFromPlaneFadeStart, 0.1f, 89.9f) * (float)UE_PI / 180.0f);
27 Объявляет — const float CosFadeEnd = FMath::Cos(FMath::Clamp(Component->AngleFromPlaneFadeEnd, 0.1f, 89.9f) * (float)UE_PI / 180.0f);
28 Объявляет — const float Range = 1.0f / FMath::Max(CosFadeStart - CosFadeEnd, UE_DELTA);
30 Записывает в PlanarReflectionParameters2 значение FVector2D( Range, -CosFadeEnd * Range)
34 Вызывает Component->GetProjectionWithExtraFOV(ProjectionWithExtraFOV[0], 0)
35 Вызывает Component->GetProjectionWithExtraFOV(ProjectionWithExtraFOV[1], 1)
37 Записывает в ViewRect[0] значение FIntRect(-1, -1, -1, -1)
38 Записывает в ViewRect[1] значение FIntRect(-1, -1, -1, -1)
40 Записывает в OwnerName значение Component->GetOwner() ? Component->GetOwner()->GetFName() : NAME_None
42 Вызывает UpdateTransform(Component->GetComponentTransform().ToMatrixWithScale())
44 Записывает в PlanarReflectionId значение Component->GetPlanarReflectionId()
45 Записывает в PrefilterRoughness значение Component->PrefilterRoughness
46 Записывает в PrefilterRoughnessDistance значение Component->PrefilterRoughnessDistance
```

<a id="sym-1346244"></a>

## AndroidThunkCpp_IsScreenCaptureDisabled

Source/Runtime/Engine/Private/PlatformFeatures.cpp, строка 9 · prototype

```
bool AndroidThunkCpp_IsScreenCaptureDisabled()
```

Реализация для этой записи пока не установлена.

<a id="sym-1346245"></a>

## AndroidThunkCpp_DisableScreenCapture

Source/Runtime/Engine/Private/PlatformFeatures.cpp, строка 10 · prototype

```
void AndroidThunkCpp_DisableScreenCapture(bool bDisable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1346246"></a>

## IPlatformFeaturesModule::GetSaveGameSystem

Source/Runtime/Engine/Private/PlatformFeatures.cpp, строка 13 · function

```
ISaveGameSystem * IPlatformFeaturesModule::GetSaveGameSystem()
```

AST · строки 13–17

```
15 Объявляет — static FGenericSaveGameSystem GenericSaveGame;
16 Возвращает &GenericSaveGame
```

<a id="sym-1346247"></a>

## IPlatformFeaturesModule::GetStreamingSystem

Source/Runtime/Engine/Private/PlatformFeatures.cpp, строка 20 · function

```
IDVRStreamingSystem * IPlatformFeaturesModule::GetStreamingSystem()
```

AST · строки 20–24

```
22 Объявляет — static FGenericDVRStreamingSystem GenericStreamingSystem;
23 Возвращает &GenericStreamingSystem
```

<a id="sym-1346248"></a>

## IPlatformFeaturesModule::GetUniqueAppId

Source/Runtime/Engine/Private/PlatformFeatures.cpp, строка 26 · function

```
FString IPlatformFeaturesModule::GetUniqueAppId()
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает FString()
```

<a id="sym-1346249"></a>

## IPlatformFeaturesModule::GetVideoRecordingSystem

Source/Runtime/Engine/Private/PlatformFeatures.cpp, строка 31 · function

```
IVideoRecordingSystem * IPlatformFeaturesModule::GetVideoRecordingSystem()
```

AST · строки 31–35

```
33 Объявляет — static FGenericVideoRecordingSystem GenericVideoRecordingSystem;
34 Возвращает &GenericVideoRecordingSystem
```

<a id="sym-1346250"></a>

## IPlatformFeaturesModule::SetScreenshotEnableState

Source/Runtime/Engine/Private/PlatformFeatures.cpp, строка 37 · function

```
void IPlatformFeaturesModule::SetScreenshotEnableState(bool bEnabled)
```

AST · строки 37–45

```
39 Ветка препроцессора — #if PLATFORM_ANDROID
40   Если (AndroidThunkCpp_IsScreenCaptureDisabled() != !bEnabled)
42     Вызывает AndroidThunkCpp_DisableScreenCapture(!bEnabled)
```

<a id="sym-1346251"></a>

## __anonce0927fc0102

Source/Runtime/Engine/Private/PlatformFeatures.cpp, строка 51 · function

```
__anonce0927fc0102(const TArray<FString>& Args)
```

Лямбда AST · строки 51–56

```
50 Захват лямбды — []
52 Если (Args.Num() > 0)
54   Вызывает IPlatformFeaturesModule::Get().SetScreenshotEnableState(Args[0].ToBool())
```

<a id="sym-1346252"></a>

## __anonce0927fc0202

Source/Runtime/Engine/Private/PlatformFeatures.cpp, строка 63 · function

```
__anonce0927fc0202(const TArray<FString>& Args)
```

Лямбда AST · строки 63–69

```
62 Захват лямбды — []
64 Объявляет — IVideoRecordingSystem* VideoRecordingSystem = IPlatformFeaturesModule::Get().GetVideoRecordingSystem();
65 Если (VideoRecordingSystem && (Args.Num() > 0))
67   Вызывает VideoRecordingSystem->EnableRecording(Args[0].ToBool())
```

<a id="sym-1346253"></a>

## __anonce0927fc0302

Source/Runtime/Engine/Private/PlatformFeatures.cpp, строка 76 · function

```
__anonce0927fc0302(const TArray<FString>& Args)
```

Лямбда AST · строки 76–82

```
75 Захват лямбды — []
77 Объявляет — IDVRStreamingSystem* DVRStreamingSystem = IPlatformFeaturesModule::Get().GetStreamingSystem();
78 Если (DVRStreamingSystem && (Args.Num() > 0))
80   Вызывает DVRStreamingSystem->EnableStreaming(Args[0].ToBool())
```

<a id="sym-1346254"></a>

## UPlayer::UPlayer

Source/Runtime/Engine/Private/Player.cpp, строка 27 · function

```
UPlayer::UPlayer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 27–30

```
28 Инициализирует — : Super(ObjectInitializer)
29 Пустое тело функции.
```

<a id="sym-1346255"></a>

## UPlayer::ConsoleCommand

Source/Runtime/Engine/Private/Player.cpp, строка 32 · function

```
FString UPlayer::ConsoleCommand(const FString & Cmd,bool bWriteToLog)
```

AST · строки 32–75

```
34 Объявляет — UNetConnection* NetConn = Cast<UNetConnection>(this);
35 Объявляет — bool bIsBeacon = NetConn && NetConn->OwningActor && !PlayerController;
37 Объявляет — UConsole* ViewportConsole = (GEngine->GameViewport != nullptr) ? GEngine->GameViewport->ViewportConsole : nullptr;
38 Объявляет — FConsoleOutputDevice StrOut(ViewportConsole);
39 Объявляет — FOutputDevice& EffectiveOutputDevice = (!bWriteToLog || (ViewportConsole != nullptr)) ? StrOut : (FOutputDevice&)(*GLog);
41 Объявляет — const int32 CmdLen = Cmd.Len();
42 Объявляет — TCHAR* CommandBuffer = (TCHAR*)FMemory::Malloc((CmdLen + 1)*sizeof(TCHAR));
43 Объявляет — TCHAR* Line = (TCHAR*)FMemory::Malloc((CmdLen + 1)*sizeof(TCHAR));
45 Объявляет — const TCHAR* Command = CommandBuffer;
47 Вызывает FCString::Strncpy(CommandBuffer, *Cmd.Left(CmdLen), (CmdLen + 1))
50 Цикл с условием — while (FParse::Line(&Command, Line, CmdLen + 1)) // The FParse::Line function expects the full array size, including the NULL character.
53   Если (bIsBeacon || PlayerController)
55     Если (!Exec(GetWorld(), Line, EffectiveOutputDevice))
57       Вызывает StrOut.Logf(TEXT("Command not recognized: %s"), Line)
63 Вызывает FMemory::Free(CommandBuffer)
64 Записывает в CommandBuffer значение nullptr
66 Вызывает FMemory::Free(Line)
67 Записывает в Line значение nullptr
69 Если (!bWriteToLog)
71   Возвращает MoveTemp(StrOut)
74 Возвращает TEXT("")
```

<a id="sym-1346256"></a>

## UPlayer::GetPlayerController

Source/Runtime/Engine/Private/Player.cpp, строка 77 · function

```
APlayerController * UPlayer::GetPlayerController(const UWorld * const InWorld) const
```

AST · строки 77–94

```
79 Если (InWorld == nullptr)
81   Возвращает PlayerController
84 Цикл — for (FConstPlayerControllerIterator Iterator = InWorld->GetPlayerControllerIterator(); Iterator; ++Iterator)
86   Объявляет — APlayerController* PC = Iterator->Get();
87   Если (PC && PC->GetLocalPlayer() == this)
89     Возвращает PC
93 Возвращает nullptr
```

<a id="sym-1346257"></a>

## UPlayer::Exec

Source/Runtime/Engine/Private/Player.cpp, строка 97 · function

```
bool UPlayer::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 97–159

```
100 Если (FExec::Exec(InWorld, Cmd, Ar))
102   Возвращает true
105 Объявляет — AActor* ExecActor = PlayerController;
106 Если (!ExecActor)
108   Объявляет — UNetConnection* NetConn = Cast<UNetConnection>(this);
109   Записывает в ExecActor значение (NetConn && NetConn->OwningActor) ? ToRawPtr(NetConn->OwningActor) : nullptr
112 Если (ExecActor)
116   Объявляет — UWorld* World = ExecActor->GetWorld();
117   Вызывает check(World)
118   Вызывает check(InWorld == nullptr || InWorld == World)
119   Объявляет — const bool bWorldNeedsExec = GEngine == nullptr || Cast<ULocalPlayer>(this) == nullptr || static_cast<ULocalPlayer*>(this)->ViewportClient == nullptr;
120   Объявляет — APawn* PCPawn = PlayerController ? PlayerController->GetPawnOrSpectator() : nullptr;
121   Если (bWorldNeedsExec && World->Exec(World, Cmd, Ar))
123     Возвращает true
125   Иначе
125     Если (PlayerController && PlayerController->PlayerInput && PlayerController->PlayerInput->ProcessConsoleExec(Cmd, Ar, PCPawn))
127       Возвращает true
129     Иначе
129       Если (ExecActor->ProcessConsoleExec(Cmd, Ar, PCPawn))
131         Возвращает true
133       Иначе
133         Если (PCPawn && PCPawn->ProcessConsoleExec(Cmd, Ar, PCPawn))
135           Возвращает true
137         Иначе
137           Если (PlayerController && PlayerController->MyHUD && PlayerController->MyHUD->ProcessConsoleExec(Cmd, Ar, PCPawn))
139             Возвращает true
141           Иначе
141             Если (World->GetAuthGameMode() && World->GetAuthGameMode()->ProcessConsoleExec(Cmd, Ar, PCPawn))
143               Возвращает true
145             Иначе
145               Если (PlayerController && PlayerController->CheatManager && PlayerController->CheatManager->ProcessConsoleExec(Cmd, Ar, PCPawn))
147                 Возвращает true
149               Иначе
149                 Если (World->GetGameState() && World->GetGameState()->ProcessConsoleExec(Cmd, Ar, PCPawn))
151                   Возвращает true
153                 Иначе
153                   Если (PlayerController && PlayerController->PlayerCameraManager && PlayerController->PlayerCameraManager->ProcessConsoleExec(Cmd, Ar, PCPawn))
155                     Возвращает true
158 Возвращает false
```

<a id="sym-1346258"></a>

## UPlayer::SwitchController

Source/Runtime/Engine/Private/Player.cpp, строка 162 · function

```
void UPlayer::SwitchController(class APlayerController * PC)
```

AST · строки 162–175

```
165 Если ( this->PlayerController )
167   Записывает в this->PlayerController->Player значение NULL
171 Записывает в PC->Player значение this
172 Записывает в this->PlayerController значение PC
174 Вызывает ReceivedPlayerController(PC)
```

<a id="sym-1346259"></a>

## UPlayer::ReceivedPlayerController

Source/Runtime/Engine/Private/Player.cpp, строка 177 · function

```
void UPlayer::ReceivedPlayerController(class APlayerController * NewController)
```

AST · строки 177–179

```
178 Пустое тело функции.
```

<a id="sym-1346260"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 34 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogPlayerCameraManager,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1346261"></a>

## APlayerCameraManager::APlayerCameraManager

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 43 · function

```
APlayerCameraManager::APlayerCameraManager(const FObjectInitializer & ObjectInitializer)
```

AST · строки 43–75

```
44 Инициализирует — : Super(ObjectInitializer)
46 Записывает в DefaultFOV значение 90.0f
47 Записывает в DefaultAspectRatio значение 1.33333f
48 Записывает в bDefaultConstrainAspectRatio значение false
49 Записывает в DefaultOrthoWidth значение 512.0f
50 Записывает в bAutoCalculateOrthoPlanes значение true
51 Записывает в AutoPlaneShift значение 0.0f
52 Записывает в bUpdateOrthoPlanes значение true
53 Записывает в bUseCameraHeightAsViewTarget значение true
54 Вызывает SetHidden(true)
55 Записывает в bReplicates значение false
56 Записывает в FreeCamDistance значение 256.0f
57 Записывает в bDebugClientSideCamera значение false
58 Записывает в ViewPitchMin значение -89.9f
59 Записывает в ViewPitchMax значение 89.9f
60 Записывает в ViewYawMin значение 0.f
61 Записывает в ViewYawMax значение 359.999f
62 Записывает в ViewRollMin значение -89.9f
63 Записывает в ViewRollMax значение 89.9f
64 Записывает в bUseClientSideCameraUpdates значение true
65 Записывает в CameraStyle значение NAME_Default
66 Вызывает SetCanBeDamaged(false)
67 Записывает в TimeSinceLastServerUpdateCamera значение 0.0f
70 Записывает в TransformComponent значение CreateDefaultSubobject<USceneComponent>(TEXT("TransformComponent0"))
71 Записывает в RootComponent значение TransformComponent
74 Вызывает DefaultModifiers.Add(UCameraModifier_CameraShake::StaticClass())
```

<a id="sym-1346262"></a>

## APlayerCameraManager::PhotographyCameraModify_Implementation

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 79 · function

```
void APlayerCameraManager::PhotographyCameraModify_Implementation(const FVector NewCameraLocation,const FVector PreviousCameraLocation,const FVector OriginalCameraLocation,FVector & OutCameraLocation)
```

AST · строки 79–82

```
81 Вызывает FCameraPhotographyManager::Get().DefaultConstrainCamera(NewCameraLocation, PreviousCameraLocation, OriginalCameraLocation, OutCameraLocation, this)
```

<a id="sym-1346263"></a>

## APlayerCameraManager::OnPhotographySessionStart_Implementation

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 84 · function

```
void APlayerCameraManager::OnPhotographySessionStart_Implementation()
```

AST · строки 84–86

```
85 Пустое тело функции.
```

<a id="sym-1346264"></a>

## APlayerCameraManager::OnPhotographySessionEnd_Implementation

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 88 · function

```
void APlayerCameraManager::OnPhotographySessionEnd_Implementation()
```

AST · строки 88–90

```
89 Пустое тело функции.
```

<a id="sym-1346265"></a>

## APlayerCameraManager::OnPhotographyMultiPartCaptureStart_Implementation

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 92 · function

```
void APlayerCameraManager::OnPhotographyMultiPartCaptureStart_Implementation()
```

AST · строки 92–94

```
93 Пустое тело функции.
```

<a id="sym-1346266"></a>

## APlayerCameraManager::OnPhotographyMultiPartCaptureEnd_Implementation

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 96 · function

```
void APlayerCameraManager::OnPhotographyMultiPartCaptureEnd_Implementation()
```

AST · строки 96–98

```
97 Пустое тело функции.
```

<a id="sym-1346267"></a>

## APlayerCameraManager::GetOwningPlayerController

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 103 · function

```
APlayerController * APlayerCameraManager::GetOwningPlayerController() const
```

AST · строки 103–106

```
105 Возвращает PCOwner
```

<a id="sym-1346268"></a>

## APlayerCameraManager::SwapPendingViewTargetWhenUsingClientSideCameraUpdates

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 108 · function

```
void APlayerCameraManager::SwapPendingViewTargetWhenUsingClientSideCameraUpdates()
```

AST · строки 108–117

```
110 Если (PendingViewTarget.Target)
112   Вызывает AssignViewTarget(PendingViewTarget.Target, ViewTarget)
113   Вызывает ViewTarget.CheckViewTarget(PCOwner)
115   Записывает в PendingViewTarget.Target значение NULL
```

<a id="sym-1346269"></a>

## APlayerCameraManager::SetViewTarget

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 119 · function

```
void APlayerCameraManager::SetViewTarget(class AActor * NewTarget,struct FViewTargetTransitionParams TransitionParams)
```

AST · строки 119–201

```
122 Если (NewTarget == NULL)
124   Записывает в NewTarget значение PCOwner
128 Вызывает ViewTarget.CheckViewTarget(PCOwner)
129 Если (PendingViewTarget.Target)
131   Вызывает PendingViewTarget.CheckViewTarget(PCOwner)
135 Если (PendingViewTarget.Target != NULL && NewTarget == PendingViewTarget.Target)
137   Завершает вызов без значения
140 Если (UWorld* World = GetWorld())
142   Вызывает World->GetTimerManager().ClearTimer(SwapPendingViewTargetWhenUsingClientSideCameraUpdatesTimerHandle)
146 Если ((NewTarget != ViewTarget.Target) || (PendingViewTarget.Target && BlendParams.bLockOutgoing))
149   Если (TransitionParams.BlendTime > 0)
152     Если (PendingViewTarget.Target == NULL)
154       Записывает в PendingViewTarget.Target значение ViewTarget.Target
158     Записывает в ViewTarget.POV значение GetLastFrameCameraCacheView()
159     Записывает в BlendTimeToGo значение TransitionParams.BlendTime
161     Вызывает AssignViewTarget(NewTarget, PendingViewTarget, TransitionParams)
162     Вызывает PendingViewTarget.CheckViewTarget(PCOwner)
164     Объявляет — const ENetMode CurNetMode = GetNetMode();
165     Если (bUseClientSideCameraUpdates && (CurNetMode != NM_Client && CurNetMode != NM_Standalone))
167       Если (UWorld* World = GetWorld())
169         Вызывает World->GetTimerManager().SetTimer(SwapPendingViewTargetWhenUsingClientSideCameraUpdatesTimerHandle, this, &ThisClass::SwapPendingViewTargetWhenUsingClientSideCameraUpdates, TransitionParams.BlendTime, false)
173   Иначе
176     Вызывает AssignViewTarget(NewTarget, ViewTarget)
177     Вызывает ViewTarget.CheckViewTarget(PCOwner)
179     Записывает в PendingViewTarget.Target значение NULL
182 Иначе
188   Если (PendingViewTarget.Target != NULL)
190     Если (!PCOwner->IsPendingKillPending() && !PCOwner->IsLocalPlayerController() && GetNetMode() != NM_Client)
192       Вызывает PCOwner->ClientSetViewTarget(NewTarget, TransitionParams)
195   Записывает в PendingViewTarget.Target значение NULL
200 Записывает в BlendParams значение TransitionParams
```

<a id="sym-1346270"></a>

## APlayerCameraManager::AssignViewTarget

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 204 · function

```
void APlayerCameraManager::AssignViewTarget(AActor * NewTarget,FTViewTarget & VT,struct FViewTargetTransitionParams TransitionParams)
```

AST · строки 204–242

```
206 Если (!NewTarget)
208   Завершает вызов без значения
212 Если (NewTarget == VT.Target && !(PendingViewTarget.Target && BlendParams.bLockOutgoing))
214   Завершает вызов без значения
221 Объявляет — AActor* OldViewTarget = VT.Target;
222 Записывает в VT.Target значение NewTarget
225 Записывает в VT.POV.AspectRatio значение DefaultAspectRatio
226 Записывает в VT.POV.bConstrainAspectRatio значение bDefaultConstrainAspectRatio
227 Записывает в VT.POV.FOV значение DefaultFOV
229 Если (OldViewTarget)
231   Вызывает OldViewTarget->EndViewTarget(PCOwner)
234 Вызывает VT.Target->BecomeViewTarget(PCOwner)
236 Если (!PCOwner->IsLocalPlayerController() && (GetNetMode() != NM_Client))
238   Вызывает PCOwner->ClientSetViewTarget(VT.Target, TransitionParams)
241 Вызывает FGameDelegates::Get().GetViewTargetChangedDelegate().Broadcast(PCOwner, OldViewTarget, NewTarget)
```

<a id="sym-1346271"></a>

## APlayerCameraManager::GetViewTarget

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 244 · function

```
AActor * APlayerCameraManager::GetViewTarget() const
```

AST · строки 244–261

```
247 Объявляет — APlayerCameraManager* const NonConstThis = const_cast<APlayerCameraManager*>(this);
250 Если ( PendingViewTarget.Target )
252   Вызывает NonConstThis->PendingViewTarget.CheckViewTarget(NonConstThis->PCOwner)
253   Если ( PendingViewTarget.Target )
255     Возвращает PendingViewTarget.Target
259 Вызывает NonConstThis->ViewTarget.CheckViewTarget(NonConstThis->PCOwner)
260 Возвращает ViewTarget.Target
```

<a id="sym-1346272"></a>

## APlayerCameraManager::GetViewTargetPawn

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 263 · function

```
APawn * APlayerCameraManager::GetViewTargetPawn() const
```

AST · строки 263–280

```
266 Объявляет — APlayerCameraManager* const NonConstThis = const_cast<APlayerCameraManager*>(this);
269 Если (PendingViewTarget.Target)
271   Вызывает NonConstThis->PendingViewTarget.CheckViewTarget(NonConstThis->PCOwner)
272   Если (PendingViewTarget.Target)
274     Возвращает PendingViewTarget.GetTargetPawn()
278 Вызывает NonConstThis->ViewTarget.CheckViewTarget(NonConstThis->PCOwner)
279 Возвращает ViewTarget.GetTargetPawn()
```

<a id="sym-1346273"></a>

## APlayerCameraManager::ShouldTickIfViewportsOnly

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 282 · function

```
bool APlayerCameraManager::ShouldTickIfViewportsOnly() const
```

AST · строки 282–285

```
284 Возвращает (PCOwner != NULL)
```

<a id="sym-1346274"></a>

## APlayerCameraManager::ApplyCameraModifiers

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 287 · function

```
void APlayerCameraManager::ApplyCameraModifiers(float DeltaTime,FMinimalViewInfo & InOutPOV)
```

AST · строки 287–307

```
289 Вызывает ClearCachedPPBlends()
292 Вызывает ForEachCameraModifier([DeltaTime, &InOutPOV](UCameraModifier* CameraModifier) { bool bContinue = true; // Apply camera modification and output into DesiredCameraOffset/DesiredCameraRotation if ((CameraModifier != NULL) && !CameraModifier->IsDisabled()) { // If ModifyCamera returns true, exit loop // Allows high priority things to dictate if they are // the last modifier to be applied bContinue = !CameraModifier->ModifyCamera(DeltaTime, InOutPOV); } return bContinue; })
```

<a id="sym-1346275"></a>

## APlayerCameraManager::ApplyCameraModifiers::__anonad179da90102

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 293 · function

```
APlayerCameraManager::ApplyCameraModifiers::__anonad179da90102(UCameraModifier* CameraModifier)
```

Лямбда AST · строки 293–306

```
292 Захват лямбды — [DeltaTime, &InOutPOV]
294 Объявляет — bool bContinue = true;
297 Если ((CameraModifier != NULL) && !CameraModifier->IsDisabled())
302   Записывает в bContinue значение !CameraModifier->ModifyCamera(DeltaTime, InOutPOV)
305 Возвращает bContinue
```

<a id="sym-1346276"></a>

## APlayerCameraManager::AddCachedPPBlend

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 309 · function

```
void APlayerCameraManager::AddCachedPPBlend(struct FPostProcessSettings & PPSettings,float BlendWeight,EViewTargetBlendOrder BlendOrder)
```

AST · строки 309–316

```
311 Вызывает check(PostProcessBlendCache.Num() == PostProcessBlendCacheWeights.Num())
312 Вызывает check(PostProcessBlendCache.Num() == PostProcessBlendCacheOrders.Num())
313 Вызывает PostProcessBlendCache.Add(PPSettings)
314 Вызывает PostProcessBlendCacheWeights.Add(BlendWeight)
315 Вызывает PostProcessBlendCacheOrders.Add(BlendOrder)
```

<a id="sym-1346277"></a>

## APlayerCameraManager::ClearCachedPPBlends

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 318 · function

```
void APlayerCameraManager::ClearCachedPPBlends()
```

AST · строки 318–323

```
320 Вызывает PostProcessBlendCache.Empty()
321 Вызывает PostProcessBlendCacheWeights.Empty()
322 Вызывает PostProcessBlendCacheOrders.Empty()
```

<a id="sym-1346278"></a>

## APlayerCameraManager::GetCachedPostProcessBlends

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 325 · function

```
void APlayerCameraManager::GetCachedPostProcessBlends(TArray<FPostProcessSettings> const * & OutPPSettings,TArray<float> const * & OutBlendWeights) const
```

AST · строки 325–329

```
327 Записывает в OutPPSettings значение &PostProcessBlendCache
328 Записывает в OutBlendWeights значение &PostProcessBlendCacheWeights
```

<a id="sym-1346279"></a>

## APlayerCameraManager::GetCachedPostProcessBlends

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 331 · function

```
void APlayerCameraManager::GetCachedPostProcessBlends(TArray<FPostProcessSettings> const * & OutPPSettings,TArray<float> const * & OutBlendWeights,TArray<EViewTargetBlendOrder> const * & OutBlendOrders) const
```

AST · строки 331–336

```
333 Записывает в OutPPSettings значение &PostProcessBlendCache
334 Записывает в OutBlendWeights значение &PostProcessBlendCacheWeights
335 Записывает в OutBlendOrders значение &PostProcessBlendCacheOrders
```

<a id="sym-1346280"></a>

## APlayerCameraManager::UpdateViewTargetInternal

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 338 · function

```
void APlayerCameraManager::UpdateViewTargetInternal(FTViewTarget & OutVT,float DeltaTime)
```

AST · строки 338–357

```
340 Если (OutVT.Target)
342   Объявляет — FVector OutLocation;
343   Объявляет — FRotator OutRotation;
344   Объявляет — float OutFOV;
346   Если (BlueprintUpdateCamera(OutVT.Target, OutLocation, OutRotation, OutFOV))
348     Записывает в OutVT.POV.Location значение OutLocation
349     Записывает в OutVT.POV.Rotation значение OutRotation
350     Записывает в OutVT.POV.FOV значение OutFOV
352   Иначе
354     Вызывает OutVT.Target->CalcCamera(DeltaTime, OutVT.POV)
```

<a id="sym-1346281"></a>

## APlayerCameraManager::UpdateViewTarget

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 359 · function

```
void APlayerCameraManager::UpdateViewTarget(FTViewTarget & OutVT,float DeltaTime)
```

AST · строки 359–474

```
362 Если ((PendingViewTarget.Target != NULL) && BlendParams.bLockOutgoing && OutVT.Equal(ViewTarget))
364   Завершает вызов без значения
368 Объявляет — FMinimalViewInfo OrigPOV = OutVT.POV;
371 Объявляет — static const FMinimalViewInfo DefaultViewInfo;
372 Записывает в OutVT.POV значение DefaultViewInfo
373 Записывает в OutVT.POV.FOV значение DefaultFOV
374 Записывает в OutVT.POV.OrthoWidth значение DefaultOrthoWidth
375 Записывает в OutVT.POV.AspectRatio значение DefaultAspectRatio
376 Записывает в OutVT.POV.bConstrainAspectRatio значение bDefaultConstrainAspectRatio
377 Записывает в OutVT.POV.ProjectionMode значение bIsOrthographic ? ECameraProjectionMode::Orthographic : ECameraProjectionMode::Perspective
378 Записывает в OutVT.POV.PostProcessBlendWeight значение 1.0f
379 Записывает в OutVT.POV.bAutoCalculateOrthoPlanes значение bAutoCalculateOrthoPlanes
380 Записывает в OutVT.POV.AutoPlaneShift значение AutoPlaneShift
381 Записывает в OutVT.POV.bUpdateOrthoPlanes значение bUpdateOrthoPlanes
382 Записывает в OutVT.POV.bUseCameraHeightAsViewTarget значение bUseCameraHeightAsViewTarget
384 Объявляет — bool bDoNotApplyModifiers = false;
386 Если (ACameraActor* CamActor = Cast<ACameraActor>(OutVT.Target))
389   Вызывает CamActor->GetCameraComponent()->GetCameraView(DeltaTime, OutVT.POV)
391 Иначе
394   Объявляет — static const FName NAME_Fixed = FName("Fixed");
395   Объявляет — static const FName NAME_ThirdPerson = FName("ThirdPerson");
396   Объявляет — static const FName NAME_FreeCam = FName("FreeCam");
397   Объявляет — static const FName NAME_FreeCam_Default = FName("FreeCam_Default");
398   Объявляет — static const FName NAME_FirstPerson = FName("FirstPerson");
400   Если (CameraStyle == NAME_Fixed)
404     Записывает в OutVT.POV значение OrigPOV
407     Записывает в bDoNotApplyModifiers значение true
409   Иначе
409     Если (CameraStyle == NAME_ThirdPerson || CameraStyle == NAME_FreeCam || CameraStyle == NAME_FreeCam_Default)
412       Объявляет — FVector Loc = OutVT.Target->GetActorLocation();
413       Объявляет — FRotator Rotator = OutVT.Target->GetActorRotation();
415       Если (OutVT.Target == PCOwner)
417         Записывает в Loc значение PCOwner->GetFocalLocation()
429       Если ( CameraStyle == NAME_FreeCam || CameraStyle == NAME_FreeCam_Default )
431         Записывает в Rotator значение PCOwner->GetControlRotation()
434       Объявляет — FVector Pos = Loc + ViewTargetOffset + FRotationMatrix(Rotator).TransformVector(FreeCamOffset) - Rotator.Vector() * FreeCamDistance;
435       Объявляет — FCollisionQueryParams BoxParams(SCENE_QUERY_STAT(FreeCam), false, this);
436       Вызывает BoxParams.AddIgnoredActor(OutVT.Target)
437       Объявляет — FHitResult Result;
439       Вызывает GetWorld()->SweepSingleByChannel(Result, Loc, Pos, FQuat::Identity, ECC_Camera, FCollisionShape::MakeBox(FVector(12.f)), BoxParams)
440       Записывает в OutVT.POV.Location значение !Result.bBlockingHit ? Pos : Result.Location
441       Записывает в OutVT.POV.Rotation значение Rotator
444       Записывает в bDoNotApplyModifiers значение true
446     Иначе
446       Если (CameraStyle == NAME_FirstPerson)
449         Вызывает OutVT.Target->GetActorEyesViewPoint(OutVT.POV.Location, OutVT.POV.Rotation)
452         Записывает в bDoNotApplyModifiers значение true
454       Иначе
456         Вызывает UpdateViewTargetInternal(OutVT, DeltaTime)
460 Если (!bDoNotApplyModifiers || bAlwaysApplyModifiers)
463   Вызывает ApplyCameraModifiers(DeltaTime, OutVT.POV)
467 Вызывает SetActorLocationAndRotation(OutVT.POV.Location, OutVT.POV.Rotation, false)
468 Если (bAutoCalculateOrthoPlanes && OutVT.Target)
470   Вызывает OutVT.POV.SetCameraToViewTarget(OutVT.Target->GetActorLocation())
473 Вызывает UpdateCameraLensEffects(OutVT)
```

<a id="sym-1346282"></a>

## APlayerCameraManager::UpdateCameraLensEffects

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 477 · function

```
void APlayerCameraManager::UpdateCameraLensEffects(const FTViewTarget & OutVT)
```

AST · строки 477–486

```
479 Цикл — for (int32 Idx=0; Idx<CameraLensEffects.Num(); ++Idx)
481   Если (CameraLensEffects[Idx] != NULL)
483     Вызывает CameraLensEffects[Idx]->UpdateLocation(OutVT.POV.Location, OutVT.POV.Rotation, OutVT.POV.FOV)
```

<a id="sym-1346283"></a>

## APlayerCameraManager::ApplyAudioFade

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 488 · function

```
void APlayerCameraManager::ApplyAudioFade()
```

AST · строки 488–507

```
491 Если (OnAudioFadeChangeEvent.IsBound())
493   Завершает вызов без значения
496 Если (GEngine)
498   Объявляет — UWorld* World = GetWorld();
499   Если (World)
501     Если (FAudioDevice* AudioDevice = World->GetAudioDeviceRaw())
503       Вызывает AudioDevice->SetTransientPrimaryVolume(1.0f - FadeAmount)
```

<a id="sym-1346284"></a>

## APlayerCameraManager::StopAudioFade

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 509 · function

```
void APlayerCameraManager::StopAudioFade()
```

AST · строки 509–530

```
512 Если (OnAudioFadeChangeEvent.IsBound())
514   Объявляет — const bool bFadeOut = false;
515   Вызывает OnAudioFadeChangeEvent.Broadcast(bFadeOut, 0.f)
516   Завершает вызов без значения
519 Если (GEngine)
521   Объявляет — UWorld* World = GetWorld();
522   Если (World)
524     Если (FAudioDevice* AudioDevice = World->GetAudioDeviceRaw())
526       Вызывает AudioDevice->SetTransientPrimaryVolume(1.0f)
```

<a id="sym-1346285"></a>

## APlayerCameraManager::AddNewCameraModifier

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 532 · function

```
UCameraModifier * APlayerCameraManager::AddNewCameraModifier(TSubclassOf<UCameraModifier> ModifierClass)
```

AST · строки 532–544

```
534 Объявляет — UCameraModifier* const NewMod = NewObject<UCameraModifier>(this, ModifierClass);
535 Если (NewMod)
537   Если (AddCameraModifierToList(NewMod) == true)
539     Возвращает NewMod
543 Возвращает nullptr
```

<a id="sym-1346286"></a>

## APlayerCameraManager::FindCameraModifierByClass

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 546 · function

```
UCameraModifier * APlayerCameraManager::FindCameraModifierByClass(TSubclassOf<UCameraModifier> ModifierClass)
```

AST · строки 546–557

```
548 Перебор — for (UCameraModifier* Mod : ModifierList)
550   Если (Mod->GetClass() == ModifierClass)
552     Возвращает Mod
556 Возвращает nullptr
```

<a id="sym-1346287"></a>

## APlayerCameraManager::AddCameraModifierToList

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 559 · function

```
bool APlayerCameraManager::AddCameraModifierToList(UCameraModifier * NewModifier)
```

AST · строки 559–603

```
561 Если (NewModifier)
564   Объявляет — int32 BestIdx = ModifierList.Num();
565   Цикл — for (int32 ModifierIdx = 0; ModifierIdx < ModifierList.Num(); ModifierIdx++)
567     Объявляет — UCameraModifier* const M = ModifierList[ModifierIdx];
568     Если (M)
570       Если (M == NewModifier)
573         Возвращает false
577       Если (NewModifier->Priority <= M->Priority)
580         Если (NewModifier->bExclusive && NewModifier->Priority == M->Priority)
582           Возвращает false
586         Записывает в BestIdx значение ModifierIdx
588         Выходит из ближайшего цикла или switch — break;
594   Вызывает ModifierList.InsertUninitialized(BestIdx, 1)
595   Записывает в ModifierList[BestIdx] значение NewModifier
598   Вызывает NewModifier->AddedToCamera(this)
599   Возвращает true
602 Возвращает false
```

<a id="sym-1346288"></a>

## APlayerCameraManager::CleanUpAnimCamera

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 605 · function

```
void APlayerCameraManager::CleanUpAnimCamera(const bool bDestroy)
```

AST · строки 605–617

```
608 Если (AnimCameraActor != nullptr)
610   Если (bDestroy)
612     Вызывает AnimCameraActor->Destroy()
614   Вызывает AnimCameraActor->SetOwner(nullptr)
615   Записывает в AnimCameraActor значение nullptr
```

<a id="sym-1346289"></a>

## APlayerCameraManager::RemoveCameraModifier

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 619 · function

```
bool APlayerCameraManager::RemoveCameraModifier(UCameraModifier * ModifierToRemove)
```

AST · строки 619–637

```
621 Если (ModifierToRemove)
624   Цикл — for (int32 ModifierIdx = 0; ModifierIdx < ModifierList.Num(); ModifierIdx++)
627     Если (ModifierList[ModifierIdx] == ModifierToRemove)
629       Вызывает ModifierList.RemoveAt(ModifierIdx, 1)
630       Возвращает true
636 Возвращает false
```

<a id="sym-1346290"></a>

## APlayerCameraManager::PostInitializeComponents

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 640 · function

```
void APlayerCameraManager::PostInitializeComponents()
```

AST · строки 640–674

```
642 Вызывает Super::PostInitializeComponents()
645 Объявляет — TArray<TSubclassOf<UCameraModifier>> AllDefaultModifiers(DefaultModifiers);
646 Объявляет — TArray<ICameraModularFeature*> CameraModularFeatures = IModularFeatures::Get() .GetModularFeatureImplementations<ICameraModularFeature>(ICameraModularFeature::GetModularFeatureName());
648 Перебор — for (const ICameraModularFeature* CameraModularFeature : CameraModularFeatures)
650   Если (ensure(CameraModularFeature))
652     Вызывает CameraModularFeature->GetDefaultModifiers(AllDefaultModifiers)
656 Если (AllDefaultModifiers.Num() > 0)
658   Перебор — for (auto ModifierClass : AllDefaultModifiers)
661     Если (ModifierClass)
663       Объявляет — UCameraModifier* const NewMod = AddNewCameraModifier(ModifierClass);
666       Объявляет — UCameraModifier_CameraShake* const ShakeMod = Cast<UCameraModifier_CameraShake>(NewMod);
667       Если (ShakeMod)
669         Записывает в CachedCameraShakeMod значение ShakeMod
```

<a id="sym-1346291"></a>

## APlayerCameraManager::EndPlay

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 676 · function

```
void APlayerCameraManager::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 676–681

```
678 Вызывает ModifierList.Empty()
679 Вызывает CleanUpAnimCamera(EndPlayReason == EEndPlayReason::Destroyed)
680 Вызывает Super::EndPlay(EndPlayReason)
```

<a id="sym-1346292"></a>

## APlayerCameraManager::Destroyed

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 683 · function

```
void APlayerCameraManager::Destroyed()
```

AST · строки 683–688

```
685 Вызывает CleanUpAnimCamera(true)
687 Вызывает Super::Destroyed()
```

<a id="sym-1346293"></a>

## APlayerCameraManager::GetPreferredRemoteServer

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 691 · function

```
FRemoteServerId APlayerCameraManager::GetPreferredRemoteServer() const
```

AST · строки 691–710

```
693 Если (!AutoRTFM::IsClosed() && PCOwner.GetResidence() == EResidence::Remote)
697   Объявляет — FRemoteServerId PCServerId = UE::RemoteObject::Handle::GetOwnerServerId(PCOwner.GetRemoteId());
698   Если (PCServerId.IsValid())
700     Возвращает PCServerId
703 Иначе
703   Если (APlayerController* LocalPC = PCOwner.Get())
705     Возвращает LocalPC->GetPreferredRemoteServer()
709 Возвращает UE::RemoteObject::Handle::GetOwnerServerId(this)
```

<a id="sym-1346294"></a>

## APlayerCameraManager::InitializeFor

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 713 · function

```
void APlayerCameraManager::InitializeFor(APlayerController * PC)
```

AST · строки 713–729

```
715 Объявляет — FMinimalViewInfo DefaultFOVCache = GetCameraCacheView();
716 Записывает в DefaultFOVCache.FOV значение DefaultFOV
717 Вызывает SetCameraCachePOV(DefaultFOVCache)
719 Записывает в PCOwner значение PC
721 Вызывает SetViewTarget(PC)
724 Вызывает SetDesiredColorScale(GetWorldSettings()->DefaultColorScale, 5.f)
728 Вызывает UpdateCamera(0.f)
```

<a id="sym-1346295"></a>

## APlayerCameraManager::GetFOVAngle

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 732 · function

```
float APlayerCameraManager::GetFOVAngle() const
```

AST · строки 732–735

```
734 Возвращает (LockedFOV > 0.f) ? LockedFOV : GetCameraCacheView().FOV
```

<a id="sym-1346296"></a>

## APlayerCameraManager::SetFOV

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 737 · function

```
void APlayerCameraManager::SetFOV(float NewFOV)
```

Выполняет присваивание LockedFOV из NewFOV. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 737–740

```
739 Записывает в LockedFOV значение NewFOV
```

<a id="sym-1346297"></a>

## APlayerCameraManager::UnlockFOV

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 742 · function

```
void APlayerCameraManager::UnlockFOV()
```

AST · строки 742–745

```
744 Записывает в LockedFOV значение 0.f
```

<a id="sym-1346298"></a>

## APlayerCameraManager::IsOrthographic

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 747 · function

```
bool APlayerCameraManager::IsOrthographic() const
```

AST · строки 747–750

```
749 Возвращает bIsOrthographic
```

<a id="sym-1346299"></a>

## APlayerCameraManager::GetOrthoWidth

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 752 · function

```
float APlayerCameraManager::GetOrthoWidth() const
```

AST · строки 752–755

```
754 Возвращает (LockedOrthoWidth > 0.f) ? LockedOrthoWidth : DefaultOrthoWidth
```

<a id="sym-1346300"></a>

## APlayerCameraManager::SetOrthoWidth

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 757 · function

```
void APlayerCameraManager::SetOrthoWidth(float OrthoWidth)
```

Выполняет присваивание LockedOrthoWidth из OrthoWidth. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 757–760

```
759 Записывает в LockedOrthoWidth значение OrthoWidth
```

<a id="sym-1346301"></a>

## APlayerCameraManager::UnlockOrthoWidth

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 762 · function

```
void APlayerCameraManager::UnlockOrthoWidth()
```

AST · строки 762–765

```
764 Записывает в LockedOrthoWidth значение 0.f
```

<a id="sym-1346302"></a>

## APlayerCameraManager::GetCameraViewPoint

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 767 · function

```
void APlayerCameraManager::GetCameraViewPoint(FVector & OutCamLoc,FRotator & OutCamRot) const
```

AST · строки 767–772

```
769 Объявляет — const FMinimalViewInfo& CurrentPOV = GetCameraCacheView();
770 Записывает в OutCamLoc значение CurrentPOV.Location
771 Записывает в OutCamRot значение CurrentPOV.Rotation
```

<a id="sym-1346303"></a>

## APlayerCameraManager::GetCameraRotation

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 774 · function

```
FRotator APlayerCameraManager::GetCameraRotation() const
```

AST · строки 774–777

```
776 Возвращает GetCameraCacheView().Rotation
```

<a id="sym-1346304"></a>

## APlayerCameraManager::GetCameraLocation

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 779 · function

```
FVector APlayerCameraManager::GetCameraLocation() const
```

AST · строки 779–782

```
781 Возвращает GetCameraCacheView().Location
```

<a id="sym-1346305"></a>

## APlayerCameraManager::SetDesiredColorScale

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 784 · function

```
void APlayerCameraManager::SetDesiredColorScale(FVector NewColorScale,float InterpTime)
```

AST · строки 784–809

```
787 Если (!bEnableColorScaling)
790   Записывает в bEnableColorScaling значение true
791   Записывает в ColorScale.X значение 1.f
792   Записывает в ColorScale.Y значение 1.f
793   Записывает в ColorScale.Z значение 1.f
797 Если ( NewColorScale != ColorScale )
800   Записывает в OriginalColorScale значение ColorScale
802   Записывает в DesiredColorScale значение NewColorScale
804   Записывает в ColorScaleInterpStartTime значение GetWorld()->TimeSeconds
805   Записывает в ColorScaleInterpDuration значение InterpTime
807   Записывает в bEnableColorScaleInterp значение true
```

<a id="sym-1346306"></a>

## APlayerCameraManager::UpdateCamera

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 812 · function

```
void APlayerCameraManager::UpdateCamera(float DeltaTime)
```

AST · строки 812–874

```
814 Вызывает check(PCOwner != nullptr)
816 Если ((PCOwner->Player && PCOwner->IsLocalPlayerController()) || !bUseClientSideCameraUpdates || bDebugClientSideCamera)
818   Вызывает DoUpdateCamera(DeltaTime)
820   Объявляет — const float TimeDilation = FMath::Max(GetActorTimeDilation(), UE_KINDA_SMALL_NUMBER);
822   Обновляет TimeSinceLastServerUpdateCamera операцией += с (DeltaTime / TimeDilation)
824   Если (bShouldSendClientSideCameraUpdate && IsNetMode(NM_Client))
826     Вызывает SCOPE_CYCLE_COUNTER(STAT_ServerUpdateCamera)
828     Объявляет — const AGameNetworkManager* const GameNetworkManager = GetDefault<AGameNetworkManager>();
829     Объявляет — const float ClientNetCamUpdateDeltaTime = GameNetworkManager->ClientNetCamUpdateDeltaTime;
830     Объявляет — const float ClientNetCamUpdatePositionLimit = GameNetworkManager->ClientNetCamUpdatePositionLimit;
832     Объявляет — FVector LastCachedCameraLocation;
833     Объявляет — FRotator LastCachedCameraRotation;
834     Вызывает GetLastFrameCameraCacheLocationAndRotationForServer(LastCachedCameraLocation, LastCachedCameraRotation)
835     Объявляет — FVector CachedCameraLocation;
836     Объявляет — FRotator CachedCameraRotation;
837     Вызывает GetCameraCacheLocationAndRotationForServer(CachedCameraLocation, CachedCameraRotation)
839     Объявляет — FVector ClientCameraPosition = FRepMovement::RebaseOntoZeroOrigin(CachedCameraLocation, this);
840     Объявляет — FVector PrevClientCameraPosition = FRepMovement::RebaseOntoZeroOrigin(LastCachedCameraLocation, this);
842     Объявляет — const bool bPositionThreshold = (ClientCameraPosition - PrevClientCameraPosition).SizeSquared() > (ClientNetCamUpdatePositionLimit * ClientNetCamUpdatePositionLimit);
844     Если (bPositionThreshold || (TimeSinceLastServerUpdateCamera > ClientNetCamUpdateDeltaTime))
847       Объявляет — int32 const ShortYaw = FRotator::CompressAxisToShort(CachedCameraRotation.Yaw);
848       Объявляет — int32 const ShortPitch = FRotator::CompressAxisToShort(CachedCameraRotation.Pitch);
849       Объявляет — int32 const CompressedRotation = (ShortYaw << 16) | ShortPitch;
851       Объявляет — int32 const PrevShortYaw = FRotator::CompressAxisToShort(LastCachedCameraRotation.Yaw);
852       Объявляет — int32 const PrevShortPitch = FRotator::CompressAxisToShort(LastCachedCameraRotation.Pitch);
853       Объявляет — int32 const PrevCompressedRotation = (PrevShortYaw << 16) | PrevShortPitch;
855       Если ((CompressedRotation != PrevCompressedRotation) || !ClientCameraPosition.Equals(PrevClientCameraPosition) || (TimeSinceLastServerUpdateCamera > ServerUpdateCameraTimeout))
857         Вызывает PCOwner->ServerUpdateCamera(ClientCameraPosition, CompressedRotation)
859         Записывает в TimeSinceLastServerUpdateCamera значение 0.0f
863     Записывает в bShouldSendClientSideCameraUpdate значение false
867 Ветка препроцессора — #if WITH_CHAOS_VISUAL_DEBUGGER
868   Если (FChaosVisualDebuggerTrace::IsTracing())
870     Объявляет — const FMinimalViewInfo& NewInfo = GetCameraCacheView();
871     Вызывает CVD_TRACE_CAMERA(this, GetWorld(), GetFName(), NewInfo.Location, FQuat(NewInfo.Rotation), NewInfo.FOV)
```

<a id="sym-1346307"></a>

## APlayerCameraManager::AllowPhotographyMode

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 876 · function

```
bool APlayerCameraManager::AllowPhotographyMode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 876–879

```
878 Возвращает true
```

<a id="sym-1346308"></a>

## APlayerCameraManager::DoUpdateCamera

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 881 · function

```
void APlayerCameraManager::DoUpdateCamera(float DeltaTime)
```

AST · строки 881–1008

```
883 Объявляет — FMinimalViewInfo NewPOV = ViewTarget.POV;
886 Если (bEnableColorScaleInterp)
888   Объявляет — float BlendPct = FMath::Clamp((GetWorld()->TimeSeconds - ColorScaleInterpStartTime) / ColorScaleInterpDuration, 0.f, 1.0f);
889   Записывает в ColorScale значение FMath::Lerp(OriginalColorScale, DesiredColorScale, BlendPct)
891   Если (BlendPct == 1.0f)
894     Записывает в bEnableColorScaleInterp значение false
899 Если ((PendingViewTarget.Target == NULL) || !BlendParams.bLockOutgoing)
902   Вызывает ViewTarget.CheckViewTarget(PCOwner)
903   Вызывает UpdateViewTarget(ViewTarget, DeltaTime)
907 Записывает в NewPOV значение ViewTarget.POV
910 Если (PendingViewTarget.Target != NULL)
912   Обновляет BlendTimeToGo операцией -= с DeltaTime
915   Вызывает PendingViewTarget.CheckViewTarget(PCOwner)
916   Вызывает UpdateViewTarget(PendingViewTarget, DeltaTime)
919   Если (BlendTimeToGo > 0)
921     Объявляет — float DurationPct = (BlendParams.BlendTime - BlendTimeToGo) / BlendParams.BlendTime;
923     Объявляет — float BlendPct = 0.f;
924     Выбор ветви — switch (BlendParams.BlendFunction)
926       Ветка VTBlend_Linear
927         Записывает в BlendPct значение FMath::Lerp(0.f, 1.f, DurationPct)
928         Выходит из ближайшего цикла или switch — break;
929       Ветка VTBlend_Cubic
930         Записывает в BlendPct значение FMath::CubicInterp(0.f, 0.f, 1.f, 0.f, DurationPct)
931         Выходит из ближайшего цикла или switch — break;
932       Ветка VTBlend_EaseIn
933         Записывает в BlendPct значение FMath::Lerp(0.f, 1.f, FMath::Pow(DurationPct, BlendParams.BlendExp))
934         Выходит из ближайшего цикла или switch — break;
935       Ветка VTBlend_EaseOut
936         Записывает в BlendPct значение FMath::Lerp(0.f, 1.f, FMath::Pow(DurationPct, 1.f / BlendParams.BlendExp))
937         Выходит из ближайшего цикла или switch — break;
938       Ветка VTBlend_EaseInOut
939         Записывает в BlendPct значение FMath::InterpEaseInOut(0.f, 1.f, DurationPct, BlendParams.BlendExp)
940         Выходит из ближайшего цикла или switch — break;
941       Ветка VTBlend_PreBlended
942         Записывает в BlendPct значение 1.0f
943         Выходит из ближайшего цикла или switch — break;
944       Ветка default
945         Выходит из ближайшего цикла или switch — break;
949     Записывает в NewPOV значение ViewTarget.POV
950     Вызывает NewPOV.BlendViewInfo(PendingViewTarget.POV, BlendPct)
954     Объявляет — const float PendingViewTargetPPWeight = PendingViewTarget.POV.PostProcessBlendWeight * BlendPct;
955     Если (PendingViewTargetPPWeight > 0.f)
957       Вызывает AddCachedPPBlend(PendingViewTarget.POV.PostProcessSettings, PendingViewTargetPPWeight, VTBlendOrder_Override)
960   Иначе
963     Записывает в ViewTarget значение PendingViewTarget
966     Записывает в PendingViewTarget.Target значение NULL
968     Записывает в BlendTimeToGo значение 0
971     Записывает в NewPOV значение PendingViewTarget.POV
973     Вызывает OnBlendComplete().Broadcast()
977 Если (bEnableFading)
979   Если (bAutoAnimateFade)
981     Записывает в FadeTimeRemaining значение FMath::Max(FadeTimeRemaining - DeltaTime, 0.0f)
982     Если (FadeTime > 0.0f)
984       Записывает в FadeAmount значение FadeAlpha.X + ((1.f - FadeTimeRemaining / FadeTime) * (FadeAlpha.Y - FadeAlpha.X))
987     Если ((bHoldFadeWhenFinished == false) && (FadeTimeRemaining <= 0.f))
990       Вызывает StopCameraFade()
994   Если (bFadeAudio)
996     Вызывает ApplyAudioFade()
1000 Если (AllowPhotographyMode())
1002   Объявляет — const bool bPhotographyCausedCameraCut = UpdatePhotographyCamera(NewPOV);
1003   Записывает в bGameCameraCutThisFrame значение bGameCameraCutThisFrame || bPhotographyCausedCameraCut
1007 Вызывает FillCameraCache(NewPOV)
```

<a id="sym-1346309"></a>

## APlayerCameraManager::UpdateCameraPhotographyOnly

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 1010 · function

```
void APlayerCameraManager::UpdateCameraPhotographyOnly()
```

AST · строки 1010–1019

```
1012 Объявляет — FMinimalViewInfo NewPOV = ViewTarget.POV;
1015 Записывает в bGameCameraCutThisFrame значение UpdatePhotographyCamera(NewPOV)
1018 Вызывает FillCameraCache(NewPOV)
```

<a id="sym-1346310"></a>

## APlayerCameraManager::UpdatePhotographyPostProcessing

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 1021 · function

```
void APlayerCameraManager::UpdatePhotographyPostProcessing(FPostProcessSettings & InOutPostProcessingSettings)
```

AST · строки 1021–1024

```
1023 Вызывает FCameraPhotographyManager::Get().UpdatePostProcessing(InOutPostProcessingSettings)
```

<a id="sym-1346311"></a>

## APlayerCameraManager::UpdatePhotographyCamera

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 1027 · function

```
bool APlayerCameraManager::UpdatePhotographyCamera(FMinimalViewInfo & NewPOV)
```

AST · строки 1027–1031

```
1030 Возвращает FCameraPhotographyManager::Get().UpdateCamera(NewPOV, this)
```

<a id="sym-1346312"></a>

## APlayerCameraManager::BlendViewTargets

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 1033 · function

```
FPOV APlayerCameraManager::BlendViewTargets(const FTViewTarget & A,const FTViewTarget & B,float Alpha)
```

AST · строки 1033–1043

```
1035 Объявляет — FPOV POV;
1036 Записывает в POV.Location значение FMath::Lerp(A.POV.Location, B.POV.Location, Alpha)
1037 Записывает в POV.FOV значение (A.POV.FOV + Alpha * ( B.POV.FOV - A.POV.FOV))
1039 Объявляет — FRotator DeltaAng = (B.POV.Rotation - A.POV.Rotation).GetNormalized();
1040 Записывает в POV.Rotation значение A.POV.Rotation + Alpha * DeltaAng
1042 Возвращает POV
```

<a id="sym-1346313"></a>

## APlayerCameraManager::FillCameraCache

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 1047 · function

```
void APlayerCameraManager::FillCameraCache(const FMinimalViewInfo & NewInfo)
```

AST · строки 1047–1063

```
1049 Вызывает NewInfo.Location.DiagnosticCheckNaN(TEXT("APlayerCameraManager::FillCameraCache: NewInfo.Location"))
1050 Вызывает NewInfo.Rotation.DiagnosticCheckNaN(TEXT("APlayerCameraManager::FillCameraCache: NewInfo.Rotation"))
1053 Объявляет — const float CurrentCacheTime = GetCameraCacheTime();
1054 Объявляет — const float CurrentGameTime = GetWorld()->TimeSeconds;
1055 Если (CurrentCacheTime != CurrentGameTime)
1057   Вызывает SetLastFrameCameraCachePOV(GetCameraCacheView())
1058   Вызывает SetLastFrameCameraCacheTime(CurrentCacheTime)
1061 Вызывает SetCameraCachePOV(NewInfo)
1062 Вызывает SetCameraCacheTime(CurrentGameTime)
```

<a id="sym-1346314"></a>

## APlayerCameraManager::ProcessViewRotation

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 1066 · function

```
void APlayerCameraManager::ProcessViewRotation(float DeltaTime,FRotator & OutViewRotation,FRotator & OutDeltaRot)
```

AST · строки 1066–1100

```
1068 Вызывает SCOPE_CYCLE_COUNTER(STAT_Camera_ProcessViewRotation)
1069 Цикл — for( int32 ModifierIdx = 0; ModifierIdx < ModifierList.Num(); ModifierIdx++ )
1071   Если ( ModifierList[ModifierIdx] != NULL && !ModifierList[ModifierIdx]->IsDisabled() )
1074     Если ( ModifierList[ModifierIdx]->ProcessViewRotation(ViewTarget.Target, DeltaTime, OutViewRotation, OutDeltaRot) )
1076       Выходит из ближайшего цикла или switch — break;
1082 Обновляет OutViewRotation операцией += с OutDeltaRot
1083 Записывает в OutDeltaRot значение FRotator::ZeroRotator
1085 Объявляет — const bool bIsHeadTrackingAllowed = GEngine->XRSystem.IsValid() && (GetWorld() != nullptr ? GEngine->XRSystem->IsHeadTrackingAllowedForWorld(*GetWorld()) : GEngine->XRSystem->IsHeadTrackingAllowed());
1088 Если (bIsHeadTrackingAllowed)
1091   Вызывает OutViewRotation.Normalize()
1093 Иначе
1096   Вызывает LimitViewPitch( OutViewRotation, ViewPitchMin, ViewPitchMax )
1097   Вызывает LimitViewYaw( OutViewRotation, ViewYawMin, ViewYawMax )
1098   Вызывает LimitViewRoll( OutViewRotation, ViewRollMin, ViewRollMax )
```

<a id="sym-1346315"></a>

## APlayerCameraManager::LimitViewPitch

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 1104 · function

```
void APlayerCameraManager::LimitViewPitch(FRotator & ViewRotation,float InViewPitchMin,float InViewPitchMax)
```

AST · строки 1104–1108

```
1106 Записывает в ViewRotation.Pitch значение FMath::ClampAngle(ViewRotation.Pitch, InViewPitchMin, InViewPitchMax)
1107 Записывает в ViewRotation.Pitch значение FRotator::ClampAxis(ViewRotation.Pitch)
```

<a id="sym-1346316"></a>

## APlayerCameraManager::LimitViewRoll

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 1110 · function

```
void APlayerCameraManager::LimitViewRoll(FRotator & ViewRotation,float InViewRollMin,float InViewRollMax)
```

AST · строки 1110–1114

```
1112 Записывает в ViewRotation.Roll значение FMath::ClampAngle(ViewRotation.Roll, InViewRollMin, InViewRollMax)
1113 Записывает в ViewRotation.Roll значение FRotator::ClampAxis(ViewRotation.Roll)
```

<a id="sym-1346317"></a>

## APlayerCameraManager::LimitViewYaw

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 1116 · function

```
void APlayerCameraManager::LimitViewYaw(FRotator & ViewRotation,float InViewYawMin,float InViewYawMax)
```

AST · строки 1116–1120

```
1118 Записывает в ViewRotation.Yaw значение FMath::ClampAngle(ViewRotation.Yaw, InViewYawMin, InViewYawMax)
1119 Записывает в ViewRotation.Yaw значение FRotator::ClampAxis(ViewRotation.Yaw)
```

<a id="sym-1346318"></a>

## APlayerCameraManager::DisplayDebug

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 1122 · function

```
void APlayerCameraManager::DisplayDebug(class UCanvas * Canvas,const FDebugDisplayInfo & DebugDisplay,float & YL,float & YPos)
```

AST · строки 1122–1148

```
1124 Объявляет — const FMinimalViewInfo& CurrentPOV = GetCameraCacheView();
1126 Объявляет — FDisplayDebugManager& DisplayDebugManager = Canvas->DisplayDebugManager;
1127 Вызывает DisplayDebugManager.SetDrawColor(FColor(255, 255, 255))
1128 Вызывает DisplayDebugManager.DrawString(FString::Printf(TEXT("   Camera Style:%s main ViewTarget:%s"), *CameraStyle.ToString(), *ViewTarget.Target->GetName()))
1129 Если (PendingViewTarget.Target)
1131   Вызывает DisplayDebugManager.DrawString(FString::Printf(TEXT("   PendingViewTarget:%s"), *PendingViewTarget.Target->GetName()))
1133 Вызывает DisplayDebugManager.DrawString(FString::Printf(TEXT("   CamLoc:%s CamRot:%s FOV:%f"), *CurrentPOV.Location.ToCompactString(), *CurrentPOV.Rotation.ToCompactString(), CurrentPOV.FOV))
1134 Вызывает DisplayDebugManager.DrawString(FString::Printf(TEXT("   AspectRatio: %1.3f"), CurrentPOV.AspectRatio))
1136 Объявляет — const float DurationPct = BlendParams.BlendTime == 0.f ? 0.f : (BlendParams.BlendTime - BlendTimeToGo) / BlendParams.BlendTime;
1137 Объявляет — const FString BlendStr = FString::Printf(TEXT("   ViewTarget Blend: From %s to %s, time remaining = %f, pct = %f"), *GetNameSafe(ViewTarget.Target), *GetNameSafe(PendingViewTarget.Target), BlendTimeToGo, DurationPct);
1138 Вызывает DisplayDebugManager.DrawString(BlendStr)
1140 Вызывает DisplayDebugManager.DrawString(TEXT("Modifiers:"))
1141 Объявляет — const FColor DisabledModifierColor(0xff949494);
1142 Перебор — for (UCameraModifier* Modifier : ModifierList)
1144   Вызывает DisplayDebugManager.SetDrawColor(Modifier->IsDisabled() ? DisabledModifierColor : FColor::Green)
1145   Вызывает DisplayDebugManager.DrawString(Modifier->GetName())
1146   Вызывает Modifier->DisplayDebug(Canvas, DebugDisplay, YL, YPos)
```

<a id="sym-1346319"></a>

## APlayerCameraManager::ApplyWorldOffset

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 1150 · function

```
void APlayerCameraManager::ApplyWorldOffset(const FVector & InOffset,bool bWorldShift)
```

AST · строки 1150–1169

```
1152 Вызывает Super::ApplyWorldOffset(InOffset, bWorldShift)
1154 Объявляет — FMinimalViewInfo CurrentPOV = GetCameraCacheView();
1155 Обновляет CurrentPOV.Location операцией += с InOffset
1156 Вызывает SetCameraCachePOV(CurrentPOV)
1158 Объявляет — FMinimalViewInfo LastFramePOV = GetLastFrameCameraCacheView();
1159 Обновляет LastFramePOV.Location операцией += с InOffset
1160 Вызывает SetLastFrameCameraCachePOV(LastFramePOV)
1162 Обновляет ViewTarget.POV.Location операцией += с InOffset
1163 Обновляет PendingViewTarget.POV.Location операцией += с InOffset
1165 Вызывает CurrentPOV.Location.DiagnosticCheckNaN(TEXT("APlayerCameraManager::ApplyWorldOffset: CameraCache.POV.Location"))
1166 Вызывает LastFramePOV.Location.DiagnosticCheckNaN(TEXT("APlayerCameraManager::ApplyWorldOffset: LastFrameCameraCache.POV.Location"))
1167 Вызывает ViewTarget.POV.Location.DiagnosticCheckNaN(TEXT("APlayerCameraManager::ApplyWorldOffset: ViewTarget.POV.Location"))
1168 Вызывает PendingViewTarget.POV.Location.DiagnosticCheckNaN(TEXT("APlayerCameraManager::ApplyWorldOffset: PendingViewTarget.POV.Location"))
```

<a id="sym-1346320"></a>

## APlayerCameraManager::FindGenericCameraLensEffect

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 1171 · function

```
TScriptInterface<class ICameraLensEffectInterface> APlayerCameraManager::FindGenericCameraLensEffect(TSubclassOf<AActor> LensEffectEmitterClass)
```

AST · строки 1171–1195

```
1173 Цикл — for (int32 i = 0; i < CameraLensEffects.Num(); ++i)
1175   Объявляет — const TScriptInterface<class ICameraLensEffectInterface> LensEffectInterface = CameraLensEffects[i];
1176   Объявляет — const UObject* LensEffectObject = LensEffectInterface.GetObject();
1179   Объявляет — const TScriptInterface<const class ICameraLensEffectInterface> OtherEffectDefaultInterface = GetDefault<AActor>(LensEffectEmitterClass);
1183   Если (IsValid(LensEffectObject) && ( (LensEffectObject->GetClass() == LensEffectEmitterClass) ||(LensEffectInterface->ShouldTreatEmitterAsSame(LensEffectEmitterClass)) ||(OtherEffectDefaultInterface && OtherEffectDefaultInterface->ShouldTreatEmitterAsSame(LensEffectObject->GetClass())) ))
1190     Возвращает LensEffectInterface
1194 Возвращает NULL
```

<a id="sym-1346321"></a>

## APlayerCameraManager::AddGenericCameraLensEffect

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 1198 · function

```
TScriptInterface<class ICameraLensEffectInterface> APlayerCameraManager::AddGenericCameraLensEffect(TSubclassOf<AActor> LensEffectEmitterClass)
```

AST · строки 1198–1251

```
1200 Если (LensEffectEmitterClass != NULL)
1202   Объявляет — TScriptInterface<class ICameraLensEffectInterface> SpawnedLensEffectInterface = NULL;
1204   Объявляет — const TScriptInterface<const class ICameraLensEffectInterface> DesiredLensEffect_DefaultInterface = GetDefault<AActor>(LensEffectEmitterClass);
1205   Объявляет — const AActor* DesiredLensEffect_DefaultObject = Cast<AActor>(DesiredLensEffect_DefaultInterface.GetObject());
1207   Если (DesiredLensEffect_DefaultInterface && !DesiredLensEffect_DefaultInterface->ShouldAllowMultipleInstances())
1209     Записывает в SpawnedLensEffectInterface значение FindGenericCameraLensEffect(LensEffectEmitterClass)
1211     Если (SpawnedLensEffectInterface != NULL)
1213       Вызывает SpawnedLensEffectInterface->NotifyRetriggered()
1217   Если (SpawnedLensEffectInterface == NULL)
1220     Объявляет — FActorSpawnParameters SpawnInfo;
1221     Записывает в SpawnInfo.Owner значение PCOwner->GetViewTarget()
1222     Записывает в SpawnInfo.Instigator значение GetInstigator()
1223     Записывает в SpawnInfo.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
1224     Обновляет SpawnInfo.ObjectFlags операцией |= с RF_Transient
1227     Записывает в SpawnInfo.bDeferConstruction значение true
1229     Объявляет — AActor const* const EmitterCDO = LensEffectEmitterClass->GetDefaultObject<AActor>();
1230     Объявляет — FVector CamLoc;
1231     Объявляет — FRotator CamRot;
1232     Вызывает GetCameraViewPoint(CamLoc, CamRot)
1233     Объявляет — FTransform SpawnTransform = ICameraLensEffectInterface::GetAttachedEmitterTransform(EmitterCDO, CamLoc, CamRot, GetFOVAngle());
1235     Записывает в SpawnedLensEffectInterface значение GetWorld()->SpawnActor<AActor>(LensEffectEmitterClass, SpawnTransform, SpawnInfo)
1237     Если (SpawnedLensEffectInterface != NULL)
1239       Вызывает SpawnedLensEffectInterface->RegisterCamera(this)
1240       Вызывает CameraLensEffects.Add(SpawnedLensEffectInterface)
1243       Вызывает CastChecked<AActor>(SpawnedLensEffectInterface.GetObject(), ECastCheckedType::NullChecked)->FinishSpawning(SpawnTransform, true)
1247   Возвращает SpawnedLensEffectInterface
1250 Возвращает NULL
```

<a id="sym-1346322"></a>

## APlayerCameraManager::RemoveGenericCameraLensEffect

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 1253 · function

```
void APlayerCameraManager::RemoveGenericCameraLensEffect(TScriptInterface<class ICameraLensEffectInterface> Emitter)
```

Передаёт управление CameraLensEffects.Remove с аргументами Emitter. Сам вызов записан как отдельная инструкция.

AST · строки 1253–1256

```
1255 Вызывает CameraLensEffects.Remove(Emitter)
```

<a id="sym-1346323"></a>

## APlayerCameraManager::ClearCameraLensEffects

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 1258 · function

```
void APlayerCameraManager::ClearCameraLensEffects()
```

AST · строки 1258–1271

```
1260 Цикл — for (int32 i = 0; i < CameraLensEffects.Num(); ++i)
1262   Если (AActor* ActorEffect = Cast<AActor>(CameraLensEffects[i].GetObject()))
1264     Вызывает ActorEffect->Destroy()
1270 Вызывает CameraLensEffects.Empty()
```

<a id="sym-1346324"></a>

## APlayerCameraManager::StartCameraShake

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 1277 · function

```
UCameraShakeBase * APlayerCameraManager::StartCameraShake(TSubclassOf<UCameraShakeBase> ShakeClass,float Scale,ECameraShakePlaySpace PlaySpace,FRotator UserPlaySpaceRot)
```

AST · строки 1277–1281

```
1279 Объявляет — FAddCameraShakeParams Params(Scale, PlaySpace, UserPlaySpaceRot);
1280 Возвращает StartCameraShake(ShakeClass, Params)
```

<a id="sym-1346325"></a>

## APlayerCameraManager::StartCameraShakeFromSource

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 1283 · function

```
UCameraShakeBase * APlayerCameraManager::StartCameraShakeFromSource(TSubclassOf<UCameraShakeBase> ShakeClass,UCameraShakeSourceComponent * SourceComponent,float Scale,ECameraShakePlaySpace PlaySpace,FRotator UserPlaySpaceRot)
```

AST · строки 1283–1287

```
1285 Объявляет — FAddCameraShakeParams Params(Scale, PlaySpace, UserPlaySpaceRot, SourceComponent);
1286 Возвращает StartCameraShake(ShakeClass, Params)
```

<a id="sym-1346326"></a>

## APlayerCameraManager::StartCameraShake

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 1289 · function

```
UCameraShakeBase * APlayerCameraManager::StartCameraShake(TSubclassOf<UCameraShakeBase> ShakeClass,const FAddCameraShakeParams & Params)
```

AST · строки 1289–1297

```
1291 Если (ShakeClass && CachedCameraShakeMod)
1293   Возвращает CachedCameraShakeMod->AddCameraShake(ShakeClass, Params)
1296 Возвращает nullptr
```

<a id="sym-1346327"></a>

## APlayerCameraManager::StopCameraShake

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 1299 · function

```
void APlayerCameraManager::StopCameraShake(UCameraShakeBase * ShakeInst,bool bImmediately)
```

AST · строки 1299–1305

```
1301 Если (ShakeInst && CachedCameraShakeMod)
1303   Вызывает CachedCameraShakeMod->RemoveCameraShake(ShakeInst, bImmediately)
```

<a id="sym-1346328"></a>

## APlayerCameraManager::StopAllInstancesOfCameraShake

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 1307 · function

```
void APlayerCameraManager::StopAllInstancesOfCameraShake(TSubclassOf<UCameraShakeBase> ShakeClass,bool bImmediately)
```

AST · строки 1307–1313

```
1309 Если (ShakeClass && CachedCameraShakeMod)
1311   Вызывает CachedCameraShakeMod->RemoveAllCameraShakesOfClass(ShakeClass, bImmediately)
```

<a id="sym-1346329"></a>

## APlayerCameraManager::StopAllCameraShakes

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 1315 · function

```
void APlayerCameraManager::StopAllCameraShakes(bool bImmediately)
```

AST · строки 1315–1321

```
1317 Если (CachedCameraShakeMod)
1319   Вызывает CachedCameraShakeMod->RemoveAllCameraShakes(bImmediately)
```

<a id="sym-1346330"></a>

## APlayerCameraManager::StopAllInstancesOfCameraShakeFromSource

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 1323 · function

```
void APlayerCameraManager::StopAllInstancesOfCameraShakeFromSource(TSubclassOf<UCameraShakeBase> ShakeClass,UCameraShakeSourceComponent * SourceComponent,bool bImmediately)
```

AST · строки 1323–1329

```
1325 Если (ShakeClass && SourceComponent && CachedCameraShakeMod)
1327   Вызывает CachedCameraShakeMod->RemoveAllCameraShakesOfClassFromSource(ShakeClass, SourceComponent, bImmediately)
```

<a id="sym-1346331"></a>

## APlayerCameraManager::StopAllCameraShakesFromSource

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 1331 · function

```
void APlayerCameraManager::StopAllCameraShakesFromSource(UCameraShakeSourceComponent * SourceComponent,bool bImmediately)
```

AST · строки 1331–1337

```
1333 Если (SourceComponent && CachedCameraShakeMod)
1335   Вызывает CachedCameraShakeMod->RemoveAllCameraShakesFromSource(SourceComponent, bImmediately)
```

<a id="sym-1346332"></a>

## APlayerCameraManager::CalcRadialShakeScale

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 1339 · function

```
float APlayerCameraManager::CalcRadialShakeScale(APlayerCameraManager * Camera,FVector Epicenter,float InnerRadius,float OuterRadius,float Falloff)
```

AST · строки 1339–1356

```
1343 Объявляет — FVector POVLoc = Camera->GetCameraLocation();
1345 Если (InnerRadius < OuterRadius)
1347   Объявляет — float DistPct = ((Epicenter - POVLoc).Size() - InnerRadius) / (OuterRadius - InnerRadius);
1348   Записывает в DistPct значение 1.f - FMath::Clamp(DistPct, 0.f, 1.f)
1349   Возвращает FMath::Pow(DistPct, Falloff)
1351 Иначе
1354   Возвращает ((Epicenter - POVLoc).SizeSquared() < FMath::Square(InnerRadius)) ? 1.f : 0.f
```

<a id="sym-1346333"></a>

## APlayerCameraManager::PlayWorldCameraShake

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 1359 · function

```
void APlayerCameraManager::PlayWorldCameraShake(UWorld * InWorld,TSubclassOf<class UCameraShakeBase> Shake,FVector Epicenter,float InnerRadius,float OuterRadius,float Falloff,bool bOrientShakeTowardsEpicenter)
```

AST · строки 1359–1379

```
1361 Цикл — for( FConstPlayerControllerIterator Iterator = InWorld->GetPlayerControllerIterator(); Iterator; ++Iterator )
1363   Объявляет — APlayerController* PlayerController = Iterator->Get();
1364   Если (PlayerController && PlayerController->PlayerCameraManager != NULL)
1366     Объявляет — float ShakeScale = CalcRadialShakeScale(PlayerController->PlayerCameraManager, Epicenter, InnerRadius, OuterRadius, Falloff);
1368     Если (bOrientShakeTowardsEpicenter && PlayerController->GetPawn() != NULL)
1370       Объявляет — const FVector CamLoc = PlayerController->PlayerCameraManager->GetCameraLocation();
1371       Вызывает PlayerController->ClientStartCameraShake(Shake, ShakeScale, ECameraShakePlaySpace::UserDefined, (Epicenter - CamLoc).Rotation())
1373     Иначе
1375       Вызывает PlayerController->ClientStartCameraShake(Shake, ShakeScale)
```

<a id="sym-1346334"></a>

## APlayerCameraManager::StartCameraFade

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 1386 · function

```
void APlayerCameraManager::StartCameraFade(float FromAlpha,float ToAlpha,float InFadeTime,FLinearColor InFadeColor,bool bInFadeAudio,bool bInHoldWhenFinished)
```

AST · строки 1386–1404

```
1388 Записывает в bEnableFading значение true
1390 Записывает в FadeColor значение InFadeColor
1391 Записывает в FadeAlpha значение FVector2D(FromAlpha, ToAlpha)
1392 Записывает в FadeTime значение InFadeTime
1393 Записывает в FadeTimeRemaining значение InFadeTime
1394 Записывает в bFadeAudio значение bInFadeAudio
1396 Если (bInFadeAudio && OnAudioFadeChangeEvent.IsBound())
1398   Объявляет — const bool bFadeOut = FromAlpha < ToAlpha || FMath::IsNearlyEqual(ToAlpha, 1.0f);
1399   Вызывает OnAudioFadeChangeEvent.Broadcast(bFadeOut, FadeTime)
1402 Записывает в bAutoAnimateFade значение true
1403 Записывает в bHoldFadeWhenFinished значение bInHoldWhenFinished
```

<a id="sym-1346335"></a>

## APlayerCameraManager::StopCameraFade

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 1406 · function

```
void APlayerCameraManager::StopCameraFade()
```

AST · строки 1406–1415

```
1408 Если (bEnableFading == true)
1411   Записывает в FadeAmount значение FadeAlpha.Y
1412   Записывает в bEnableFading значение false
1413   Вызывает StopAudioFade()
```

<a id="sym-1346336"></a>

## APlayerCameraManager::SetManualCameraFade

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 1417 · function

```
void APlayerCameraManager::SetManualCameraFade(float InFadeAmount,FLinearColor Color,bool bInFadeAudio)
```

AST · строки 1417–1427

```
1419 Записывает в bEnableFading значение true
1420 Записывает в FadeColor значение Color
1421 Записывает в FadeAmount значение InFadeAmount
1422 Записывает в bFadeAudio значение bInFadeAudio
1424 Записывает в bAutoAnimateFade значение false
1425 Вызывает StopAudioFade()
1426 Записывает в FadeTimeRemaining значение 0.0f
```

<a id="sym-1346337"></a>

## APlayerCameraManager::ForEachCameraModifier

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 1429 · function

```
void APlayerCameraManager::ForEachCameraModifier(TFunctionRef<bool (UCameraModifier *)> Fn)
```

AST · строки 1429–1442

```
1432 Объявляет — TArray<TObjectPtr<UCameraModifier>> LocalModifierList = ModifierList;
1435 Цикл — for (int32 ModifierIdx = 0; ModifierIdx < LocalModifierList.Num(); ++ModifierIdx)
1437   Если (!Fn(LocalModifierList[ModifierIdx]))
1439     Завершает вызов без значения
```

<a id="sym-1346338"></a>

## APlayerCameraManager::SetCameraCachePOV

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 1444 · function

```
void APlayerCameraManager::SetCameraCachePOV(const FMinimalViewInfo & InPOV)
```

Выполняет присваивание CameraCachePrivate.POV из InPOV. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1444–1447

```
1446 Записывает в CameraCachePrivate.POV значение InPOV
```

<a id="sym-1346339"></a>

## APlayerCameraManager::SetLastFrameCameraCachePOV

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 1449 · function

```
void APlayerCameraManager::SetLastFrameCameraCachePOV(const FMinimalViewInfo & InPOV)
```

Выполняет присваивание LastFrameCameraCachePrivate.POV из InPOV. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1449–1452

```
1451 Записывает в LastFrameCameraCachePrivate.POV значение InPOV
```

<a id="sym-1346340"></a>

## APlayerCameraManager::GetCameraCacheView

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 1454 · function

```
const FMinimalViewInfo & APlayerCameraManager::GetCameraCacheView() const
```

Границы Ctags · строки 1454–1457

```
1456 Возвращает CameraCachePrivate.POV
```

<a id="sym-1346341"></a>

## APlayerCameraManager::GetLastFrameCameraCacheView

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 1459 · function

```
const FMinimalViewInfo & APlayerCameraManager::GetLastFrameCameraCacheView() const
```

Границы Ctags · строки 1459–1462

```
1461 Возвращает LastFrameCameraCachePrivate.POV
```

<a id="sym-1346342"></a>

## APlayerCameraManager::GetCameraCacheLocationAndRotationForServer

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 1464 · function

```
void APlayerCameraManager::GetCameraCacheLocationAndRotationForServer(FVector & OutLocation,FRotator & OutRotation) const
```

AST · строки 1464–1469

```
1466 Объявляет — const FMinimalViewInfo& ViewInfo = GetCameraCacheView();
1467 Записывает в OutLocation значение ViewInfo.Location
1468 Записывает в OutRotation значение ViewInfo.Rotation
```

<a id="sym-1346343"></a>

## APlayerCameraManager::GetLastFrameCameraCacheLocationAndRotationForServer

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 1471 · function

```
void APlayerCameraManager::GetLastFrameCameraCacheLocationAndRotationForServer(FVector & OutLocation,FRotator & OutRotation) const
```

AST · строки 1471–1476

```
1473 Объявляет — const FMinimalViewInfo& ViewInfo = GetLastFrameCameraCacheView();
1474 Записывает в OutLocation значение ViewInfo.Location
1475 Записывает в OutRotation значение ViewInfo.Rotation
```

<a id="sym-1346344"></a>

## FTViewTarget::SetNewTarget

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 1481 · function

```
void FTViewTarget::SetNewTarget(AActor * NewTarget)
```

Выполняет присваивание Target из NewTarget. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1481–1484

```
1483 Записывает в Target значение NewTarget
```

<a id="sym-1346345"></a>

## FTViewTarget::GetTargetPawn

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 1486 · function

```
APawn * FTViewTarget::GetTargetPawn() const
```

AST · строки 1486–1500

```
1488 Если (APawn* Pawn = Cast<APawn>(Target))
1490   Возвращает Pawn
1492 Иначе
1492   Если (AController* Controller = Cast<AController>(Target))
1494     Возвращает Controller->GetPawn()
1496   Иначе
1498     Возвращает NULL
```

<a id="sym-1346346"></a>

## FTViewTarget::Equal

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 1502 · function

```
bool FTViewTarget::Equal(const FTViewTarget & OtherTarget) const
```

AST · строки 1502–1506

```
1505 Возвращает (Target == OtherTarget.Target) && (PlayerState == OtherTarget.PlayerState) && POV.Equals(OtherTarget.POV)
```

<a id="sym-1346347"></a>

## FTViewTarget::CheckViewTarget

Source/Runtime/Engine/Private/PlayerCameraManager.cpp, строка 1509 · function

```
void FTViewTarget::CheckViewTarget(APlayerController * OwningController)
```

AST · строки 1509–1585

```
1511 Вызывает check(OwningController)
1513 Если (Target == NULL)
1515   Записывает в Target значение OwningController
1519 Если (Target == OwningController)
1521   Записывает в PlayerState значение NULL
1523 Иначе
1523   Если (AController* TargetAsController = Cast<AController>(Target))
1525     Записывает в PlayerState значение TargetAsController->PlayerState
1527   Иначе
1527     Если (APawn* TargetAsPawn = Cast<APawn>(Target))
1529       Записывает в PlayerState значение TargetAsPawn->GetPlayerState()
1531     Иначе
1531       Если (APlayerState* TargetAsPlayerState = Cast<APlayerState>(Target))
1533         Записывает в PlayerState значение TargetAsPlayerState
1535       Иначе
1537         Записывает в PlayerState значение NULL
1540 Если (PlayerState && IsValidChecked(PlayerState))
1542   Если (!IsValid(Target) || !Cast<APawn>(Target) || (CastChecked<APawn>(Target)->GetPlayerState() != PlayerState) )
1544     Записывает в Target значение NULL
1548     Если (PlayerState->GetOwner() == NULL)
1550       Записывает в PlayerState значение NULL
1552     Иначе
1554       Если (AController* PlayerStateOwner = Cast<AController>(PlayerState->GetOwner()))
1556         Объявляет — AActor* PlayerStateViewTarget = PlayerStateOwner->GetPawn();
1557         Если (IsValid(OwningController) && IsValid(PlayerStateViewTarget))
1559           Вызывает OwningController->PlayerCameraManager->AssignViewTarget(PlayerStateViewTarget, *this)
1561         Иначе
1563           Записывает в Target значение PlayerState
1566       Иначе
1568         Записывает в PlayerState значение NULL
1574 Если (IsValid(OwningController) && !IsValid(Target))
1576   Если (OwningController->GetPawn() && !OwningController->GetPawn()->IsPendingKillPending() )
1578     Вызывает OwningController->PlayerCameraManager->AssignViewTarget(OwningController->GetPawn(), *this)
1580   Иначе
1582     Вызывает OwningController->PlayerCameraManager->AssignViewTarget(OwningController, *this)
```

<a id="sym-1346348"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/PlayerController.cpp, строка 85 · prototype

```
DEFINE_LOG_CATEGORY(LogPlayerController)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1346349"></a>

## FForceFeedbackEffectHistoryEntry::FForceFeedbackEffectHistoryEntry

Source/Runtime/Engine/Private/PlayerController.cpp, строка 184 · function

```
FForceFeedbackEffectHistoryEntry::FForceFeedbackEffectHistoryEntry(FActiveForceFeedbackEffect LastActiveFFE,float Time)
```

AST · строки 184–188

```
186 Записывает в LastActiveForceFeedbackEffect значение LastActiveFFE
187 Записывает в TimeShown значение Time
```

<a id="sym-1346350"></a>

## APlayerController::APlayerController

Source/Runtime/Engine/Private/PlayerController.cpp, строка 195 · function

```
APlayerController::APlayerController(const FObjectInitializer & ObjectInitializer)
```

AST · строки 195–254

```
196 Инициализирует — : Super(ObjectInitializer)
198 Записывает в NetPriority значение 3.0f
199 Записывает в CheatClass значение UCheatManager::StaticClass()
200 Записывает в ClientCap значение 0
201 Записывает в LocalPlayerCachedLODDistanceFactor значение 1.0f
202 Записывает в bIsUsingStreamingVolumes значение true
203 Записывает в PrimaryActorTick.TickGroup значение TG_PrePhysics
204 Записывает в PrimaryActorTick.bTickEvenWhenPaused значение true
205 Записывает в bAllowTickBeforeBeginPlay значение true
206 Записывает в bShouldPerformFullTickWhenPaused значение false
207 Записывает в LastRetryPlayerTime значение ForceRetryClientRestartTime
208 Записывает в DefaultMouseCursor значение EMouseCursor::Default
209 Записывает в DefaultClickTraceChannel значение ECollisionChannel::ECC_Visibility
210 Записывает в HitResultTraceDistance значение 100000.f
212 Записывает в LastMovementUpdateTime значение 0.f
213 Записывает в LastMovementHitch значение 0.f
215 Записывает в bCinemaDisableInputMove значение false
216 Записывает в bCinemaDisableInputLook значение false
218 Записывает в bInputEnabled значение true
219 Записывает в bEnableTouchEvents значение true
220 Записывает в bForceFeedbackEnabled значение true
221 Записывает в ForceFeedbackScale значение 1.f
224 Вызывает SetMotionControlsEnabled(true)
226 Записывает в bEnableStreamingSource значение true
227 Записывает в bStreamingSourceShouldActivate значение true
228 Записывает в bStreamingSourceShouldBlockOnSlowStreaming значение true
229 Записывает в StreamingSourcePriority значение EStreamingSourcePriority::Default
231 Записывает в bAutoManageActiveCameraTarget значение true
232 Записывает в bRenderPrimitiveComponents значение true
233 Записывает в SmoothTargetViewRotationSpeed значение 20.f
234 Записывает в bHidePawnInCinematicMode значение false
236 Записывает в bIsPlayerController значение true
237 Записывает в bIsLocalPlayerController значение false
238 Записывает в bDisableHaptics значение false
239 Записывает в bShouldFlushInputWhenViewportFocusChanges значение true
241 Вызывает ClickEventKeys.Add(EKeys::LeftMouseButton)
243 Записывает в TickOffsetBufferTime значение NetworkPhysicsCvars::TickOffsetBufferTime
245 Если (RootComponent)
248   Вызывает RootComponent->SetUsingAbsoluteRotation(true)
251 Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
252   Записывает в CurrentInputModeDebugString значение TEXT("Default")
```

<a id="sym-1346351"></a>

## APlayerController::GetNetPriority

Source/Runtime/Engine/Private/PlayerController.cpp, строка 256 · function

```
float APlayerController::GetNetPriority(const FVector & ViewPos,const FVector & ViewDir,AActor * Viewer,AActor * ViewTarget,UActorChannel * InChannel,float Time,bool bLowBandwidth)
```

AST · строки 256–263

```
258 Если ( Viewer == this )
260   Обновляет Time операцией *= с 4.f
262 Возвращает NetPriority * Time
```

<a id="sym-1346352"></a>

## APlayerController::GetNetOwner

Source/Runtime/Engine/Private/PlayerController.cpp, строка 265 · function

```
const AActor * APlayerController::GetNetOwner() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 265–268

```
267 Возвращает this
```

<a id="sym-1346353"></a>

## APlayerController::GetNetOwningPlayer

Source/Runtime/Engine/Private/PlayerController.cpp, строка 270 · function

```
UPlayer * APlayerController::GetNetOwningPlayer()
```

AST · строки 270–273

```
272 Возвращает Player
```

<a id="sym-1346354"></a>

## APlayerController::GetNetOwningPlayerAnyRole

Source/Runtime/Engine/Private/PlayerController.cpp, строка 275 · function

```
class:UPlayer * APlayerController::GetNetOwningPlayerAnyRole()
```

AST · строки 275–278

```
277 Возвращает Player
```

<a id="sym-1346355"></a>

## APlayerController::HasNetOwner

Source/Runtime/Engine/Private/PlayerController.cpp, строка 280 · function

```
bool APlayerController::HasNetOwner() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 280–284

```
283 Возвращает true
```

<a id="sym-1346356"></a>

## APlayerController::GetNetConnection

Source/Runtime/Engine/Private/PlayerController.cpp, строка 286 · function

```
UNetConnection * APlayerController::GetNetConnection() const
```

AST · строки 286–290

```
289 Возвращает (Player != NULL) ? NetConnection : NULL
```

<a id="sym-1346357"></a>

## APlayerController::DestroyNetworkActorHandled

Source/Runtime/Engine/Private/PlayerController.cpp, строка 292 · function

```
bool APlayerController::DestroyNetworkActorHandled()
```

AST · строки 292–302

```
294 Объявляет — UNetConnection* Connection = Cast<UNetConnection>(Player);
295 Если (Connection)
297   Вызывает Connection->GracefulClose(ENetCloseResult::ControlChannelClose)
298   Возвращает true
301 Возвращает false
```

<a id="sym-1346358"></a>

## APlayerController::IsLocalController

Source/Runtime/Engine/Private/PlayerController.cpp, строка 304 · function

```
bool APlayerController::IsLocalController() const
```

AST · строки 304–352

```
307 Если (FPlatformProperties::IsServerOnly())
309   Вызывает checkSlow(!bIsLocalPlayerController)
310   Возвращает false
314 Если (bIsLocalPlayerController)
316   Возвращает true
320 Объявляет — ENetMode NetMode = GetNetMode();
321 Если (NetMode == NM_DedicatedServer)
324   Вызывает checkSlow(!bIsLocalPlayerController)
325   Возвращает false
332 Если (GetNetDriver() == nullptr)
334   Объявляет — const bool bHasLocalPlayer = Cast<ULocalPlayer>(Player) != nullptr;
335   Если (bHasLocalPlayer)
337     Записывает в bIsLocalPlayerController значение true
338     Возвращает true
340   Возвращает false
344 Если (NetMode == NM_Client || NetMode == NM_Standalone)
347   Записывает в bIsLocalPlayerController значение true
348   Возвращает true
351 Возвращает bIsLocalPlayerController
```

<a id="sym-1346359"></a>

## APlayerController::FailedToSpawnPawn

Source/Runtime/Engine/Private/PlayerController.cpp, строка 354 · function

```
void APlayerController::FailedToSpawnPawn()
```

AST · строки 354–359

```
356 Вызывает Super::FailedToSpawnPawn()
357 Вызывает ChangeState(NAME_Inactive)
358 Вызывает ClientGotoState(NAME_Inactive)
```

<a id="sym-1346360"></a>

## APlayerController::NetworkRemapPath

Source/Runtime/Engine/Private/PlayerController.cpp, строка 361 · function

```
FName APlayerController::NetworkRemapPath(FName InPackageName,bool bReading)
```

AST · строки 361–367

```
364 Объявляет — FString PackageNameStr = InPackageName.ToString();
365 Вызывает GEngine->NetworkRemapPath(GetNetConnection(), PackageNameStr, bReading)
366 Возвращает FName(*PackageNameStr)
```

<a id="sym-1346361"></a>

## APlayerController::ClientUpdateLevelStreamingStatus_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 371 · function

```
void APlayerController::ClientUpdateLevelStreamingStatus_Implementation(FName PackageName,bool bNewShouldBeLoaded,bool bNewShouldBeVisible,bool bNewShouldBlockOnLoad,int32 LODIndex,FNetLevelVisibilityTransactionId TransactionId,bool bNewShouldBlockOnUnload)
```

AST · строки 371–419

```
373 Записывает в PackageName значение NetworkRemapPath(PackageName, true)
375 Объявляет — UWorld* World = GetWorld();
378 Если (World && World->WorldComposition)
380   Если (World->WorldComposition->IsDistanceDependentLevel(PackageName))
382     Завершает вызов без значения
387 Объявляет — ULevelStreaming* LevelStreamingObject = FLevelUtils::FindStreamingLevel(World, PackageName);
390 Если (LevelStreamingObject && !LevelStreamingObject->CanReplicateStreamingStatus())
392   Завершает вызов без значения
396 Если (GEngine->ShouldCommitPendingMapChange(World))
398   Вызывает GEngine->AddNewPendingStreamingLevel(World, PackageName, bNewShouldBeLoaded, bNewShouldBeVisible, LODIndex)
400 Иначе
400   Если (LevelStreamingObject)
403     Если (LevelStreamingObject->ShouldBeLoaded() && !bNewShouldBeLoaded)
405       Вызывает GEngine->DelayGarbageCollection()
408     Вызывает LevelStreamingObject->SetShouldBeLoaded(bNewShouldBeLoaded)
409     Вызывает LevelStreamingObject->SetShouldBeVisible(bNewShouldBeVisible)
410     Записывает в LevelStreamingObject->bShouldBlockOnLoad значение bNewShouldBlockOnLoad
411     Записывает в LevelStreamingObject->bShouldBlockOnUnload значение bNewShouldBlockOnUnload
412     Вызывает LevelStreamingObject->SetLevelLODIndex(LODIndex)
413     Вызывает LevelStreamingObject->UpdateNetVisibilityTransactionState(bNewShouldBeVisible, TransactionId)
415   Иначе
417     Вызывает UE_LOGF(LogStreaming, Log, "Unable to find streaming object %ls", *PackageName.ToString() )
```

<a id="sym-1346362"></a>

## APlayerController::ClientUpdateMultipleLevelsStreamingStatus_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 421 · function

```
void APlayerController::ClientUpdateMultipleLevelsStreamingStatus_Implementation(const TArray<FUpdateLevelStreamingLevelStatus> & LevelStatuses)
```

AST · строки 421–427

```
423 Перебор — for( const FUpdateLevelStreamingLevelStatus& LevelStatus : LevelStatuses )
425   Вызывает ClientUpdateLevelStreamingStatus_Implementation(LevelStatus.PackageName, LevelStatus.bNewShouldBeLoaded, LevelStatus.bNewShouldBeVisible, LevelStatus.bNewShouldBlockOnLoad, LevelStatus.LODIndex, FNetLevelVisibilityTransactionId(), LevelStatus.bNewShouldBlockOnUnload)
```

<a id="sym-1346363"></a>

## APlayerController::ClientAckUpdateLevelVisibility_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 429 · function

```
void APlayerController::ClientAckUpdateLevelVisibility_Implementation(FName PackageName,FNetLevelVisibilityTransactionId TransactionId,bool bClientAckCanMakeVisibleResponse)
```

AST · строки 429–441

```
431 Если (ensureAlwaysMsgf(TransactionId.IsClientTransaction(), TEXT("APlayerController::ClientAckUpdateLevelVisibility Expected TransactionId to be ClientTransaction")))
434   Записывает в PackageName значение NetworkRemapPath(PackageName, true)
436   Если (ULevelStreaming* LevelStreamingObject = FLevelUtils::FindStreamingLevel(GetWorld(), PackageName))
438     Вызывает FAckNetVisibilityTransaction::Call(LevelStreamingObject, TransactionId, bClientAckCanMakeVisibleResponse)
```

<a id="sym-1346364"></a>

## APlayerController::ClientFlushLevelStreaming_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 443 · function

```
void APlayerController::ClientFlushLevelStreaming_Implementation()
```

AST · строки 443–451

```
445 Объявляет — UWorld* World = GetWorld();
447 Вызывает World->UpdateLevelStreaming()
448 Записывает в World->bRequestedBlockOnAsyncLoading значение true
450 Вызывает GEngine->ForceGarbageCollection()
```

<a id="sym-1346365"></a>

## APlayerController::ServerUpdateLevelVisibility_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 454 · function

```
void APlayerController::ServerUpdateLevelVisibility_Implementation(const FUpdateLevelVisibilityLevelInfo & LevelVisibility)
```

AST · строки 454–476

```
456 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_ServerUpdateLevelVisibility)
458 Объявляет — UNetConnection* Connection = Cast<UNetConnection>(Player);
459 Если (Connection != NULL)
461   Объявляет — FUpdateLevelVisibilityLevelInfo LevelVisibilityCopy = LevelVisibility;
462   Записывает в LevelVisibilityCopy.PackageName значение NetworkRemapPath(LevelVisibilityCopy.PackageName, true)
464   Записывает в LevelVisibilityCopy.FileName значение NetworkRemapPath(LevelVisibilityCopy.FileName, true)
466   Вызывает Connection->UpdateLevelVisibility(LevelVisibilityCopy)
469   Если (LevelVisibilityCopy.VisibilityRequestId.IsClientTransaction())
472     Объявляет — const bool bClientAckCanMakeVisibleResponse = !FLevelUtils::SupportsMakingVisibleTransactionRequests(GetWorld()) || (LevelVisibilityCopy.bTryMakeVisible && Connection->GetClientMakingVisibleLevelNames().Contains(LevelVisibilityCopy.PackageName));
473     Вызывает ClientAckUpdateLevelVisibility(LevelVisibility.PackageName, LevelVisibilityCopy.VisibilityRequestId, bClientAckCanMakeVisibleResponse)
```

<a id="sym-1346366"></a>

## APlayerController::ServerUpdateLevelVisibility_Validate

Source/Runtime/Engine/Private/PlayerController.cpp, строка 478 · function

```
bool APlayerController::ServerUpdateLevelVisibility_Validate(const FUpdateLevelVisibilityLevelInfo & LevelVisibility)
```

AST · строки 478–493

```
480 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_ServerUpdateLevelVisibility_Validate)
482 Вызывает RPC_VALIDATE(LevelVisibility.PackageName.IsValid())
484 Объявляет — FText Reason;
486 Если (!FPackageName::IsValidLongPackageName(LevelVisibility.PackageName.ToString(), true, &Reason))
488   Вызывает UE_LOGF(LogPlayerController, Warning, "ServerUpdateLevelVisibility() Invalid package name: %ls (%ls)", *LevelVisibility.PackageName.ToString(), *Reason.ToString())
489   Возвращает false
492 Возвращает true
```

<a id="sym-1346367"></a>

## APlayerController::ServerUpdateContainerVisibility_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 495 · function

```
void APlayerController::ServerUpdateContainerVisibility_Implementation(UObject * Container,bool bVisible)
```

AST · строки 495–501

```
497 Если (UNetConnection* Connection = Cast<UNetConnection>(Player))
499   Вызывает Connection->UpdateContainerVisibility(Container, bVisible)
```

<a id="sym-1346368"></a>

## APlayerController::ServerUpdateMultipleLevelsVisibility_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 503 · function

```
void APlayerController::ServerUpdateMultipleLevelsVisibility_Implementation(const TArray<FUpdateLevelVisibilityLevelInfo> & LevelVisibilities)
```

AST · строки 503–509

```
505 Перебор — for(const FUpdateLevelVisibilityLevelInfo& LevelVisibility : LevelVisibilities)
507   Вызывает ServerUpdateLevelVisibility_Implementation(LevelVisibility)
```

<a id="sym-1346369"></a>

## APlayerController::ServerUpdateMultipleLevelsVisibility_Validate

Source/Runtime/Engine/Private/PlayerController.cpp, строка 511 · function

```
bool APlayerController::ServerUpdateMultipleLevelsVisibility_Validate(const TArray<FUpdateLevelVisibilityLevelInfo> & LevelVisibilities)
```

AST · строки 511–522

```
513 Перебор — for(const FUpdateLevelVisibilityLevelInfo& LevelVisibility : LevelVisibilities)
515   Если (!ServerUpdateLevelVisibility_Validate(LevelVisibility))
517     Возвращает false
521 Возвращает true
```

<a id="sym-1346370"></a>

## APlayerController::ClientAddTextureStreamingLoc_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 524 · function

```
void APlayerController::ClientAddTextureStreamingLoc_Implementation(FVector InLoc,float Duration,bool bOverrideLocation)
```

AST · строки 524–530

```
526 Если (!IStreamingManager::HasShutdown())
528   Вызывает IStreamingManager::Get().AddViewLocation(InLoc, 1.0f, bOverrideLocation, Duration)
```

<a id="sym-1346371"></a>

## APlayerController::SetNetSpeed

Source/Runtime/Engine/Private/PlayerController.cpp, строка 534 · function

```
void APlayerController::SetNetSpeed(int32 NewSpeed)
```

AST · строки 534–545

```
536 Объявляет — UNetDriver* Driver = GetWorld()->GetNetDriver();
537 Если (Player != NULL && Driver != NULL)
539   Записывает в Player->CurrentNetSpeed значение FMath::Clamp(NewSpeed, 1800, Driver->MaxClientRate)
540   Если (Driver->ServerConnection != NULL)
542     Записывает в Driver->ServerConnection->CurrentNetSpeed значение Player->CurrentNetSpeed
```

<a id="sym-1346372"></a>

## APlayerController::ConsoleCommand

Source/Runtime/Engine/Private/PlayerController.cpp, строка 547 · function

```
FString APlayerController::ConsoleCommand(const FString & Cmd,bool bWriteToLog)
```

AST с фрагментами · строки 547–570

```
549 Если (Player != nullptr)
551   Объявляет — FString Result;
552   Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE && UE_AUTORTFM
553     Если (!AutoRTFM::IsTransactional())
555       Объявляет — static FName TransactionalWorkName("APlayerController::ConsoleComand");
556       Вызывает UE::RemoteExecutor::ExecuteTransactional(TransactionalWorkName, [this, &Result, Cmd, bWriteToLog]() { Result = Player->ConsoleCommand(Cmd, bWriteToLog); })
561     Фрагмент с неоднозначным синтаксисом — else
564   Записывает в Result значение Player->ConsoleCommand(Cmd, bWriteToLog)
566   Возвращает Result
569 Возвращает TEXT("")
```

<a id="sym-1346373"></a>

## APlayerController::ConsoleCommand::__anona059d7090102

Source/Runtime/Engine/Private/PlayerController.cpp, строка 557 · function

```
APlayerController::ConsoleCommand::__anona059d7090102()
```

Лямбда AST · строки 557–559

```
556 Захват лямбды — [this, &Result, Cmd, bWriteToLog]
558 Записывает в Result значение Player->ConsoleCommand(Cmd, bWriteToLog)
```

<a id="sym-1346374"></a>

## APlayerController::CleanUpAudioComponents

Source/Runtime/Engine/Private/PlayerController.cpp, строка 572 · function

```
void APlayerController::CleanUpAudioComponents()
```

AST · строки 572–585

```
574 Объявляет — TInlineComponentArray<UAudioComponent*> Components;
575 Вызывает GetComponents(Components)
577 Цикл — for(int32 CompIndex = 0; CompIndex < Components.Num(); CompIndex++)
579   Объявляет — UAudioComponent* AComp = Components[CompIndex];
580   Если (AComp->Sound == NULL)
582     Вызывает AComp->DestroyComponent()
```

<a id="sym-1346375"></a>

## APlayerController::GetViewTarget

Source/Runtime/Engine/Private/PlayerController.cpp, строка 587 · function

```
AActor * APlayerController::GetViewTarget() const
```

AST · строки 587–592

```
589 Объявляет — AActor* CameraManagerViewTarget = PlayerCameraManager ? PlayerCameraManager->GetViewTarget() : NULL;
591 Возвращает CameraManagerViewTarget ? CameraManagerViewTarget : const_cast<APlayerController*>(this)
```

<a id="sym-1346376"></a>

## APlayerController::SetViewTarget

Source/Runtime/Engine/Private/PlayerController.cpp, строка 594 · function

```
void APlayerController::SetViewTarget(class AActor * NewViewTarget,struct FViewTargetTransitionParams TransitionParams)
```

AST · строки 594–600

```
596 Если (PlayerCameraManager)
598   Вызывает PlayerCameraManager->SetViewTarget(NewViewTarget, TransitionParams)
```

<a id="sym-1346377"></a>

## APlayerController::AutoManageActiveCameraTarget

Source/Runtime/Engine/Private/PlayerController.cpp, строка 603 · function

```
void APlayerController::AutoManageActiveCameraTarget(AActor * SuggestedTarget)
```

AST · строки 603–635

```
605 Если (bAutoManageActiveCameraTarget)
608   Если (GetNetMode() == NM_Client)
611     Объявляет — ACameraActor* CurrentCameraActor = Cast<ACameraActor>(GetViewTarget());
612     Если (CurrentCameraActor)
614       Объявляет — const int32 CameraAutoIndex = CurrentCameraActor->GetAutoActivatePlayerIndex();
615       Если (CameraAutoIndex != INDEX_NONE)
617         Завершает вызов без значения
621   Иначе
624     Объявляет — ACameraActor* AutoCameraTarget = GetAutoActivateCameraForPlayer();
625     Если (AutoCameraTarget)
627       Вызывает SetViewTarget(AutoCameraTarget)
628       Завершает вызов без значения
633   Вызывает SetViewTarget(SuggestedTarget)
```

<a id="sym-1346378"></a>

## APlayerController::GetAutoActivateCameraForPlayer

Source/Runtime/Engine/Private/PlayerController.cpp, строка 639 · function

```
ACameraActor * APlayerController::GetAutoActivateCameraForPlayer() const
```

AST · строки 639–687

```
641 Если (GetNetMode() == NM_Client)
644   Возвращает NULL
647 Объявляет — UWorld* CurWorld = GetWorld();
648 Если (!CurWorld)
650   Возвращает NULL
654 Объявляет — FConstCameraActorIterator CameraIterator = CurWorld->GetAutoActivateCameraIterator();
655 Если (!CameraIterator)
657   Возвращает NULL
661 Объявляет — int32 IterIndex = 0;
662 Объявляет — int32 PlayerIndex = INDEX_NONE;
663 Цикл — for( FConstPlayerControllerIterator Iterator = CurWorld->GetPlayerControllerIterator(); Iterator; ++Iterator, ++IterIndex )
665   Объявляет — const APlayerController* PlayerController = Iterator->Get();
666   Если (PlayerController == this)
668     Записывает в PlayerIndex значение IterIndex
669     Выходит из ближайшего цикла или switch — break;
673 Если (PlayerIndex != INDEX_NONE)
676   Цикл — for( /*CameraIterater initialized above*/; CameraIterator; ++CameraIterator)
678     Объявляет — ACameraActor* CameraActor = CameraIterator->Get();
679     Если (CameraActor && CameraActor->GetAutoActivatePlayerIndex() == PlayerIndex)
681       Возвращает CameraActor
686 Возвращает NULL
```

<a id="sym-1346379"></a>

## APlayerController::ServerNotifyLoadedWorld_Validate

Source/Runtime/Engine/Private/PlayerController.cpp, строка 691 · function

```
bool APlayerController::ServerNotifyLoadedWorld_Validate(FName WorldPackageName)
```

AST · строки 691–695

```
693 Вызывает RPC_VALIDATE( WorldPackageName.IsValid() )
694 Возвращает true
```

<a id="sym-1346380"></a>

## APlayerController::ServerNotifyLoadedWorld_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 697 · function

```
void APlayerController::ServerNotifyLoadedWorld_Implementation(FName WorldPackageName)
```

AST · строки 697–727

```
699 Записывает в WorldPackageName значение NetworkRemapPath(WorldPackageName, true)
701 Вызывает UE_LOGF(LogPlayerController, Verbose, "APlayerController::ServerNotifyLoadedWorld_Implementation: Client loaded %ls", *WorldPackageName.ToString())
703 Объявляет — UWorld* CurWorld = GetWorld();
707 Если (CurWorld != NULL && !CurWorld->IsNetMode(NM_Client) && SeamlessTravelCount > 0 && LastCompletedSeamlessTravelCount < SeamlessTravelCount)
710   Объявляет — UNetConnection* const Connection = Cast<UNetConnection>(Player);
712   Если (Connection != NULL)
714     Вызывает Connection->SetClientWorldPackageName(WorldPackageName)
718   Объявляет — FSeamlessTravelHandler& SeamlessTravelHandler = GEngine->SeamlessTravelHandlerForWorld(CurWorld);
719   Объявляет — AGameModeBase* CurGameMode = CurWorld->GetAuthGameMode();
721   Если (!SeamlessTravelHandler.IsInTransition() && WorldPackageName == CurWorld->GetOutermost()->GetFName() && CurGameMode != NULL)
723     Объявляет — AController* TravelPlayer = this;
724     Вызывает CurGameMode->HandleSeamlessTravelPlayer(TravelPlayer)
```

<a id="sym-1346381"></a>

## APlayerController::HasClientLoadedCurrentWorld

Source/Runtime/Engine/Private/PlayerController.cpp, строка 731 · function

```
bool APlayerController::HasClientLoadedCurrentWorld()
```

AST · строки 731–748

```
733 Объявляет — UNetConnection* Connection = Cast<UNetConnection>(Player);
734 Если (Connection == NULL && UNetConnection::GNetConnectionBeingCleanedUp != NULL && UNetConnection::GNetConnectionBeingCleanedUp->PlayerController == this)
736   Записывает в Connection значение UNetConnection::GNetConnectionBeingCleanedUp
738 Если (Connection != NULL)
741   Возвращает (Connection->GetClientWorldPackageName() == GetWorld()->GetOutermost()->GetFName())
743 Иначе
746   Возвращает true
```

<a id="sym-1346382"></a>

## APlayerController::SmoothTargetViewRotation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 750 · function

```
void APlayerController::SmoothTargetViewRotation(APawn * TargetPawn,float DeltaSeconds)
```

AST · строки 750–753

```
752 Записывает в BlendedTargetViewRotation значение FMath::RInterpTo(BlendedTargetViewRotation, TargetViewRotation, DeltaSeconds, SmoothTargetViewRotationSpeed)
```

<a id="sym-1346383"></a>

## APlayerController::InitInputSystem

Source/Runtime/Engine/Private/PlayerController.cpp, строка 756 · function

```
void APlayerController::InitInputSystem()
```

AST · строки 756–776

```
758 Если (PlayerInput == nullptr)
760   Объявляет — const UClass* OverrideClass = OverridePlayerInputClass.Get();
762   Записывает в PlayerInput значение NewObject<UPlayerInput>(this, OverrideClass ? OverrideClass : UInputSettings::GetDefaultPlayerInputClass())
765 Вызывает SetupInputComponent()
767 Записывает в CurrentMouseCursor значение DefaultMouseCursor
768 Записывает в CurrentClickTraceChannel значение DefaultClickTraceChannel
770 Объявляет — UWorld* World = GetWorld();
771 Вызывает check(World)
772 Вызывает World->PersistentLevel->PushPendingAutoReceiveInput(this)
775 Вызывает CreateTouchInterface()
```

<a id="sym-1346384"></a>

## APlayerController::SafeRetryClientRestart

Source/Runtime/Engine/Private/PlayerController.cpp, строка 778 · function

```
void APlayerController::SafeRetryClientRestart()
```

AST · строки 778–791

```
780 Если (AcknowledgedPawn != GetPawn())
782   Объявляет — UWorld* World = GetWorld();
783   Вызывает check(World)
785   Если (World->TimeSince(LastRetryPlayerTime) > RetryClientRestartThrottleTime)
787     Вызывает ClientRetryClientRestart(GetPawn())
788     Записывает в LastRetryPlayerTime значение World->TimeSeconds
```

<a id="sym-1346385"></a>

## APlayerController::ClientRetryClientRestart_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 797 · function

```
void APlayerController::ClientRetryClientRestart_Implementation(APawn * NewPawn)
```

AST · строки 797–814

```
799 Если (NewPawn == NULL)
801   Завершает вызов без значения
804 Вызывает UE_LOGF(LogPlayerController, Verbose, "ClientRetryClientRestart_Implementation %ls, AcknowledgedPawn: %ls", *GetNameSafe(NewPawn), *GetNameSafe(AcknowledgedPawn))
807 Если ( (GetPawn() != NewPawn) || (NewPawn->GetController() != this) || (NewPawn != AcknowledgedPawn) )
809   Вызывает SetPawn(NewPawn)
810   Вызывает NewPawn->SetController(this)
811   Вызывает NewPawn->OnRep_Controller()
812   Вызывает ClientRestart(GetPawn())
```

<a id="sym-1346386"></a>

## APlayerController::ClientRestart_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 816 · function

```
void APlayerController::ClientRestart_Implementation(APawn * NewPawn)
```

AST · строки 816–869

```
818 Вызывает UE_LOGF(LogPlayerController, Verbose, "ClientRestart_Implementation %ls", *GetNameSafe(NewPawn))
820 Вызывает ResetIgnoreInputFlags()
821 Записывает в AcknowledgedPawn значение NULL
823 Вызывает SetPawn(NewPawn)
824 Если ( (GetPawn() != NULL) && GetPawn()->GetTearOff() )
826   Вызывает UnPossess()
827   Вызывает SetPawn(NULL)
828   Вызывает AcknowledgePossession(GetPawn())
829   Завершает вызов без значения
832 Если ( GetPawn() == NULL )
835   Вызывает ServerCheckClientPossessionReliable()
836   Завершает вызов без значения
841 Вызывает AcknowledgePossession(GetPawn())
843 Объявляет — AController* OldController = GetPawn()->GetController();
844 Вызывает GetPawn()->SetController(this)
845 Если (OldController != this)
848   Если (UE::Gameplay::CVars::bAlwaysNotifyClientOnControllerChange)
851     Вызывает GetPawn()->OnRep_Controller()
853   Иначе
855     Вызывает GetPawn()->NotifyControllerChanged()
858 Вызывает GetPawn()->DispatchRestart(true)
860 Если (GetLocalRole() < ROLE_Authority)
862   Вызывает ChangeState( NAME_Playing )
863   Если (bAutoManageActiveCameraTarget)
865     Вызывает AutoManageActiveCameraTarget(GetPawn())
866     Вызывает ResetCameraMode()
```

<a id="sym-1346387"></a>

## APlayerController::OnPossess

Source/Runtime/Engine/Private/PlayerController.cpp, строка 873 · function

```
void APlayerController::OnPossess(APawn * PawnToPossess)
```

AST · строки 873–927

```
875 Если ( PawnToPossess != NULL && (PlayerState == NULL || !PlayerState->IsOnlyASpectator()) )
878   Объявляет — const bool bNewPawn = (GetPawn() != PawnToPossess);
880   Если (GetPawn() && bNewPawn)
882     Вызывает UnPossess()
885   Если (PawnToPossess->GetController() != NULL)
887     Вызывает PawnToPossess->GetController()->UnPossess()
890   Вызывает PawnToPossess->PossessedBy(this)
893   Вызывает SetControlRotation( PawnToPossess->GetActorRotation() )
895   Вызывает SetPawn(PawnToPossess)
896   Вызывает check(GetPawn() != NULL)
898   Если (GetPawn() && GetPawn()->PrimaryActorTick.bStartWithTickEnabled)
900     Вызывает GetPawn()->SetActorTickEnabled(true)
903   Объявляет — INetworkPredictionInterface* NetworkPredictionInterface = GetPawn() ? Cast<INetworkPredictionInterface>(GetPawn()->GetMovementComponent()) : NULL;
904   Если (NetworkPredictionInterface)
906     Вызывает NetworkPredictionInterface->ResetPredictionData_Server()
909   Записывает в AcknowledgedPawn значение NULL
913   Если (!IsLocalPlayerController())
915     Вызывает GetPawn()->DispatchRestart(false)
918   Вызывает ClientRestart(GetPawn())
920   Вызывает ChangeState( NAME_Playing )
921   Если (bAutoManageActiveCameraTarget)
923     Вызывает AutoManageActiveCameraTarget(GetPawn())
924     Вызывает ResetCameraMode()
```

<a id="sym-1346388"></a>

## APlayerController::AcknowledgePossession

Source/Runtime/Engine/Private/PlayerController.cpp, строка 929 · function

```
void APlayerController::AcknowledgePossession(APawn * P)
```

AST · строки 929–940

```
931 Если (Cast<ULocalPlayer>(Player) != NULL)
933   Записывает в AcknowledgedPawn значение P
934   Если (P != NULL)
936     Вызывает P->RecalculateBaseEyeHeight()
938   Вызывает ServerAcknowledgePossession(P)
```

<a id="sym-1346389"></a>

## APlayerController::ReceivedPlayer

Source/Runtime/Engine/Private/PlayerController.cpp, строка 942 · function

```
void APlayerController::ReceivedPlayer()
```

AST · строки 942–956

```
944 Если (IsInState(NAME_Spectating))
946   Если (GetSpectatorPawn() == NULL)
948     Вызывает BeginSpectatingState()
952 Если (Player)
954   Вызывает Player->ReceivedPlayerController(this)
```

<a id="sym-1346390"></a>

## APlayerController::GetFocalLocation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 958 · function

```
FVector APlayerController::GetFocalLocation() const
```

AST · строки 958–968

```
960 Если (GetPawnOrSpectator())
962   Возвращает GetPawnOrSpectator()->GetActorLocation()
964 Иначе
966   Возвращает GetSpawnLocation()
```

<a id="sym-1346391"></a>

## APlayerController::PostLoad

Source/Runtime/Engine/Private/PlayerController.cpp, строка 970 · function

```
void APlayerController::PostLoad()
```

AST · строки 970–978

```
972 Вызывает Super::PostLoad()
974 Если (GetLinkerUEVersion() < VER_UE4_SPLIT_TOUCH_AND_CLICK_ENABLES)
976   Записывает в bEnableTouchEvents значение bEnableClickEvents
```

<a id="sym-1346392"></a>

## APlayerController::GetActorEyesViewPoint

Source/Runtime/Engine/Private/PlayerController.cpp, строка 980 · function

```
void APlayerController::GetActorEyesViewPoint(FVector & out_Location,FRotator & out_Rotation) const
```

AST · строки 980–992

```
983 Если (GetPawnOrSpectator() != NULL)
985   Вызывает GetPawnOrSpectator()->GetActorEyesViewPoint(out_Location, out_Rotation)
987 Иначе
989   Записывает в out_Location значение PlayerCameraManager ? PlayerCameraManager->GetCameraLocation() : GetSpawnLocation()
990   Записывает в out_Rotation значение GetControlRotation()
```

<a id="sym-1346393"></a>

## APlayerController::CalcCamera

Source/Runtime/Engine/Private/PlayerController.cpp, строка 994 · function

```
void APlayerController::CalcCamera(float DeltaTime,FMinimalViewInfo & OutResult)
```

AST · строки 994–998

```
996 Записывает в OutResult.Location значение GetFocalLocation()
997 Записывает в OutResult.Rotation значение GetControlRotation()
```

<a id="sym-1346394"></a>

## APlayerController::GetPlayerViewPoint

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1001 · function

```
void APlayerController::GetPlayerViewPoint(FVector & out_Location,FRotator & out_Rotation) const
```

AST · строки 1001–1031

```
1003 Если (IsInState(NAME_Spectating) && HasAuthority() && !IsLocalController())
1006   Записывает в out_Location значение LastSpectatorSyncLocation
1007   Записывает в out_Rotation значение LastSpectatorSyncRotation
1009 Иначе
1009   Если (PlayerCameraManager != NULL && PlayerCameraManager->GetCameraCacheTime() > 0.f)
1012     Вызывает PlayerCameraManager->GetCameraViewPoint(out_Location, out_Rotation)
1014   Иначе
1016     Объявляет — AActor* TheViewTarget = GetViewTarget();
1018     Если ( TheViewTarget != NULL )
1020       Записывает в out_Location значение TheViewTarget->GetActorLocation()
1021       Записывает в out_Rotation значение TheViewTarget->GetActorRotation()
1023     Иначе
1025       Вызывает Super::GetPlayerViewPoint(out_Location,out_Rotation)
1028     Вызывает out_Location.DiagnosticCheckNaN(*FString::Printf(TEXT("APlayerController::GetPlayerViewPoint: out_Location, ViewTarget=%s"), *GetNameSafe(TheViewTarget)))
1029     Вызывает out_Rotation.DiagnosticCheckNaN(*FString::Printf(TEXT("APlayerController::GetPlayerViewPoint: out_Rotation, ViewTarget=%s"), *GetNameSafe(TheViewTarget)))
```

<a id="sym-1346395"></a>

## APlayerController::UpdateRotation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1033 · function

```
void APlayerController::UpdateRotation(float DeltaTime)
```

AST · строки 1033–1065

```
1036 Объявляет — FRotator DeltaRot(RotationInput);
1038 Объявляет — FRotator ViewRotation = GetControlRotation();
1040 Если (PlayerCameraManager)
1042   Вызывает PlayerCameraManager->ProcessViewRotation(DeltaTime, ViewRotation, DeltaRot)
1045 Объявляет — AActor* ViewTarget = GetViewTarget();
1046 Если (!PlayerCameraManager || !ViewTarget || !ViewTarget->HasActiveCameraComponent() || ViewTarget->HasActivePawnControlCameraComponent())
1048   Если (IsLocalPlayerController() && GEngine->XRSystem.IsValid() && GetWorld() != nullptr && GEngine->XRSystem->IsHeadTrackingAllowedForWorld(*GetWorld()))
1050     Объявляет — auto XRCamera = GEngine->XRSystem->GetXRCamera();
1051     Если (XRCamera.IsValid())
1053       Вызывает XRCamera->ApplyHMDRotation(this, ViewRotation)
1058 Вызывает SetControlRotation(ViewRotation)
1060 Объявляет — APawn* const P = GetPawnOrSpectator();
1061 Если (P)
1063   Вызывает P->FaceRotation(ViewRotation, DeltaTime)
```

<a id="sym-1346396"></a>

## APlayerController::FellOutOfWorld

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1067 · function

```
void APlayerController::FellOutOfWorld(const UDamageType & dmgType)
```

AST · строки 1067–1067

```
1067 Пустое тело функции.
```

<a id="sym-1346397"></a>

## APlayerController::PostInitializeComponents

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1069 · function

```
void APlayerController::PostInitializeComponents()
```

AST · строки 1069–1091

```
1071 Вызывает Super::PostInitializeComponents()
1073 Если (IsValidChecked(this) && (GetNetMode() != NM_Client) )
1076   Вызывает InitPlayerState()
1079 Вызывает SpawnPlayerCameraManager()
1080 Вызывает ResetCameraMode()
1082 Если ( GetNetMode() == NM_Client )
1084   Вызывает SpawnDefaultHUD()
1087 Вызывает AddCheats()
1089 Записывает в bPlayerIsWaiting значение true
1090 Записывает в StateName значение NAME_Spectating
```

<a id="sym-1346398"></a>

## APlayerController::ServerShortTimeout_Validate

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1095 · function

```
bool APlayerController::ServerShortTimeout_Validate()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1095–1098

```
1097 Возвращает true
```

<a id="sym-1346399"></a>

## APlayerController::ServerShortTimeout_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1100 · function

```
void APlayerController::ServerShortTimeout_Implementation()
```

AST · строки 1100–1144

```
1102 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_PC_ServerShortTimeout)
1103 Если (!bShortConnectTimeOut)
1105   Объявляет — UWorld* World = GetWorld();
1106   Вызывает check(World)
1108   Записывает в bShortConnectTimeOut значение true
1111   Если (GetWorldSettings()->GetPauserPlayerState() != NULL)
1116     Перебор — for (TSharedPtr<FNetworkObjectInfo> NetworkObjectInfo : World->GetNetDriver()->GetNetworkObjectList().GetAllObjects())
1118       Если (NetworkObjectInfo.IsValid())
1120         Объявляет — AActor* const A = NetworkObjectInfo->WeakActor.Get();
1121         Если (A)
1123           Если (!A->bOnlyRelevantToOwner)
1125             Вызывает A->ForceNetUpdate()
1131   Иначе
1133     Если (World->GetNetDriver())
1135       Объявляет — float NetUpdateTimeOffset = (World->GetAuthGameMode()->GetNumPlayers() < 8) ? 0.2f : 0.5f;
1136       Объявляет — auto ValidActorTest = [](const AActor* const Actor) { return (Actor->GetNetUpdateFrequency() < 1) && !Actor->bOnlyRelevantToOwner; };
1140       Вызывает World->GetNetDriver()->ForceAllActorsNetUpdateTime(NetUpdateTimeOffset, ValidActorTest)
```

<a id="sym-1346400"></a>

## APlayerController::ServerShortTimeout_Implementation::__anona059d7090202

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1137 · function

```
APlayerController::ServerShortTimeout_Implementation::__anona059d7090202(const AActor* const Actor)
```

Лямбда AST · строки 1137–1139

```
1136 Захват лямбды — []
1138 Возвращает (Actor->GetNetUpdateFrequency() < 1) && !Actor->bOnlyRelevantToOwner
```

<a id="sym-1346401"></a>

## APlayerController::AddCheats

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1148 · function

```
void APlayerController::AddCheats(bool bForce)
```

AST · строки 1148–1168

```
1151 Ветка препроцессора — #if UE_WITH_CHEAT_MANAGER
1152   Объявляет — UWorld* World = GetWorld();
1153   Вызывает check(World)
1156   Если (CheatManager || !CheatClass)
1158     Завершает вызов без значения
1162   Если ( (World->GetAuthGameMode() && World->GetAuthGameMode()->AllowCheats(this)) || bForce)
1164     Записывает в CheatManager значение NewObject<UCheatManager>(this, CheatClass)
1165     Вызывает CheatManager->InitCheatManager()
```

<a id="sym-1346402"></a>

## APlayerController::EnableCheats

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1170 · function

```
void APlayerController::EnableCheats()
```

AST · строки 1170–1178

```
1173 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1174   Вызывает AddCheats(true)
1175   Ветка препроцессора — #else
1176     Вызывает AddCheats()
```

<a id="sym-1346403"></a>

## APlayerController::SpawnDefaultHUD

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1180 · function

```
void APlayerController::SpawnDefaultHUD()
```

AST · строки 1180–1193

```
1182 Если ( Cast<ULocalPlayer>(Player) == NULL )
1184   Завершает вызов без значения
1187 Вызывает UE_LOGF(LogPlayerController, Verbose, "SpawnDefaultHUD")
1188 Объявляет — FActorSpawnParameters SpawnInfo;
1189 Записывает в SpawnInfo.Owner значение this
1190 Записывает в SpawnInfo.Instigator значение GetInstigator()
1191 Обновляет SpawnInfo.ObjectFlags операцией |= с RF_Transient
1192 Записывает в MyHUD значение GetWorld()->SpawnActor<AHUD>( SpawnInfo )
```

<a id="sym-1346404"></a>

## APlayerController::CreateTouchInterface

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1195 · function

```
void APlayerController::CreateTouchInterface()
```

AST · строки 1195–1231

```
1197 Объявляет — ULocalPlayer* LocalPlayer = Cast<ULocalPlayer>(Player);
1200 Если (LocalPlayer && LocalPlayer->ViewportClient && SVirtualJoystick::ShouldDisplayTouchInterface())
1203   Если (VirtualJoystick.IsValid())
1205     Вызывает Cast<ULocalPlayer>(Player)->ViewportClient->RemoveViewportWidgetContent(VirtualJoystick.ToSharedRef())
1208   Если (CurrentTouchInterface == nullptr)
1211     Объявляет — FSoftObjectPath DefaultTouchInterfaceName = GetDefault<UInputSettings>()->DefaultTouchInterface;
1213     Если (DefaultTouchInterfaceName.IsValid())
1216       Записывает в CurrentTouchInterface значение LoadObject<UTouchInterface>(NULL, *DefaultTouchInterfaceName.ToString())
1220   Если (CurrentTouchInterface)
1223     Записывает в VirtualJoystick значение CreateVirtualJoystick()
1226     Вызывает LocalPlayer->ViewportClient->AddViewportWidgetContent(VirtualJoystick.ToSharedRef())
1228     Вызывает ActivateTouchInterface(CurrentTouchInterface)
```

<a id="sym-1346405"></a>

## APlayerController::CreateVirtualJoystick

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1233 · function

```
TSharedPtr<SVirtualJoystick> APlayerController::CreateVirtualJoystick()
```

Возвращает результат SNew с аргументами SVirtualJoystick. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1233–1236

```
1235 Возвращает SNew(SVirtualJoystick)
```

<a id="sym-1346406"></a>

## APlayerController::CleanupGameViewport

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1238 · function

```
void APlayerController::CleanupGameViewport()
```

AST · строки 1238–1246

```
1240 Объявляет — ULocalPlayer* LocalPlayer = Cast<ULocalPlayer>(Player);
1242 Если (VirtualJoystick.IsValid())
1244   Вызывает ActivateTouchInterface(nullptr)
```

<a id="sym-1346407"></a>

## APlayerController::GetHUD

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1248 · function

```
AHUD * APlayerController::GetHUD() const
```

AST · строки 1248–1251

```
1250 Возвращает MyHUD
```

<a id="sym-1346408"></a>

## APlayerController::SetMouseCursorWidget

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1253 · function

```
void APlayerController::SetMouseCursorWidget(EMouseCursor::Type Cursor,class UUserWidget * CursorWidget)
```

AST · строки 1253–1260

```
1255 Объявляет — ULocalPlayer* LocalPlayer = Cast<ULocalPlayer>(Player);
1256 Если (LocalPlayer && LocalPlayer->ViewportClient)
1258   Вызывает LocalPlayer->ViewportClient->SetSoftwareCursorWidget(Cursor, CursorWidget)
```

<a id="sym-1346409"></a>

## APlayerController::GetViewportSize

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1262 · function

```
void APlayerController::GetViewportSize(int32 & SizeX,int32 & SizeY) const
```

AST · строки 1262–1276

```
1264 Записывает в SizeX значение 0
1265 Записывает в SizeY значение 0
1267 Объявляет — ULocalPlayer* LocPlayer = Cast<ULocalPlayer>(Player);
1268 Если ( LocPlayer && LocPlayer->ViewportClient )
1270   Объявляет — FVector2D ViewportSize;
1271   Вызывает LocPlayer->ViewportClient->GetViewportSize(ViewportSize)
1273   Записывает в SizeX значение ViewportSize.X
1274   Записывает в SizeY значение ViewportSize.Y
```

<a id="sym-1346410"></a>

## APlayerController::Reset

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1278 · function

```
void APlayerController::Reset()
```

AST · строки 1278–1293

```
1280 Если ( GetPawn() != NULL )
1282   Вызывает PawnPendingDestroy( GetPawn() )
1283   Вызывает UnPossess()
1286 Вызывает Super::Reset()
1288 Вызывает SetViewTarget(this)
1289 Вызывает ResetCameraMode()
1291 Записывает в bPlayerIsWaiting значение !PlayerState->IsOnlyASpectator()
1292 Вызывает ChangeState(NAME_Spectating)
```

<a id="sym-1346411"></a>

## APlayerController::ClientReset_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1297 · function

```
void APlayerController::ClientReset_Implementation()
```

AST · строки 1297–1304

```
1299 Вызывает ResetCameraMode()
1300 Вызывает SetViewTarget(this)
1302 Записывает в bPlayerIsWaiting значение (PlayerState == nullptr) || !PlayerState->IsOnlyASpectator()
1303 Вызывает ChangeState(NAME_Spectating)
```

<a id="sym-1346412"></a>

## APlayerController::ClientGotoState_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1306 · function

```
void APlayerController::ClientGotoState_Implementation(FName NewState)
```

Передаёт управление ChangeState с аргументами NewState. Сам вызов записан как отдельная инструкция.

AST · строки 1306–1309

```
1308 Вызывает ChangeState(NewState)
```

<a id="sym-1346413"></a>

## APlayerController::UnFreeze

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1314 · function

```
void APlayerController::UnFreeze()
```

AST · строки 1314–1314

```
1314 Пустое тело функции.
```

<a id="sym-1346414"></a>

## APlayerController::IsFrozen

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1316 · function

```
bool APlayerController::IsFrozen()
```

AST · строки 1316–1319

```
1318 Возвращает GetWorldTimerManager().IsTimerActive(TimerHandle_UnFreeze)
```

<a id="sym-1346415"></a>

## APlayerController::ServerAcknowledgePossession_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1323 · function

```
void APlayerController::ServerAcknowledgePossession_Implementation(APawn * P)
```

AST · строки 1323–1339

```
1325 Вызывает UE_LOGF(LogPlayerController, Verbose, "ServerAcknowledgePossession_Implementation %ls", *GetNameSafe(P))
1326 Записывает в AcknowledgedPawn значение P
1328 Если (UE::Gameplay::CVars::NetResetServerPredictionDataOnPawnAck != 0)
1330   Если (AcknowledgedPawn && AcknowledgedPawn == GetPawn())
1332     Объявляет — INetworkPredictionInterface* NetworkPredictionInterface = GetPawn() ? Cast<INetworkPredictionInterface>(GetPawn()->GetMovementComponent()) : NULL;
1333     Если (NetworkPredictionInterface)
1335       Вызывает NetworkPredictionInterface->ResetPredictionData_Server()
```

<a id="sym-1346416"></a>

## APlayerController::ServerAcknowledgePossession_Validate

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1341 · function

```
bool APlayerController::ServerAcknowledgePossession_Validate(APawn * P)
```

AST · строки 1341–1349

```
1343 Если (P)
1346   Вызывает RPC_VALIDATE( !P->HasAnyFlags(RF_ClassDefaultObject) )
1348 Возвращает true
```

<a id="sym-1346417"></a>

## APlayerController::OnUnPossess

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1353 · function

```
void APlayerController::OnUnPossess()
```

AST · строки 1353–1369

```
1355 Если (GetPawn() != NULL)
1357   Если (GetLocalRole() == ROLE_Authority)
1359     Вызывает GetPawn()->SetReplicates(true)
1361   Вызывает GetPawn()->UnPossessed()
1363   Если (GetViewTarget() == GetPawn())
1365     Вызывает SetViewTarget(this)
1368 Вызывает SetPawn(NULL)
```

<a id="sym-1346418"></a>

## APlayerController::ClientSetHUD_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1373 · function

```
void APlayerController::ClientSetHUD_Implementation(TSubclassOf<AHUD> NewHUDClass)
```

AST · строки 1373–1388

```
1375 Если ( MyHUD != NULL )
1378   Вызывает MyHUD->Destroy()
1379   Записывает в MyHUD значение NULL
1382 Объявляет — FActorSpawnParameters SpawnInfo;
1383 Записывает в SpawnInfo.Owner значение this
1384 Записывает в SpawnInfo.Instigator значение GetInstigator()
1385 Обновляет SpawnInfo.ObjectFlags операцией |= с RF_Transient
1387 Записывает в MyHUD значение GetWorld()->SpawnActor<AHUD>(NewHUDClass, SpawnInfo )
```

<a id="sym-1346419"></a>

## APlayerController::CleanupPlayerState

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1392 · function

```
void APlayerController::CleanupPlayerState()
```

AST · строки 1392–1400

```
1394 Если (PlayerState)
1397   Вызывает PlayerState->OnDeactivated()
1399 Вызывает SetPlayerState(NULL)
```

<a id="sym-1346420"></a>

## APlayerController::OnActorChannelOpen

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1402 · function

```
void APlayerController::OnActorChannelOpen(FInBunch & InBunch,UNetConnection * Connection)
```

AST · строки 1402–1452

```
1404 Вызывает SetAsLocalPlayerController()
1407 Операция — InBunch << NetPlayerIndex
1409 Если (InBunch.EngineNetVer() >= FEngineNetworkCustomVersion::ClientHandshakeId)
1411   Операция — InBunch << ClientHandshakeId
1414 Если (InBunch.EngineNetVer() >= FEngineNetworkCustomVersion::CloseChildConnection)
1416   Операция — InBunch << LocalPlayerConnectionIdentifier
1419 Если (Connection->Driver != NULL && Connection == Connection->Driver->ServerConnection)
1421   Объявляет — const bool bIsParentConnection = (NetPlayerIndex == 0) || (GetGameInstance() && GetGameInstance()->GetNumLocalPlayers() == 1);
1425   Если (bIsParentConnection)
1428     Вызывает Connection->HandleClientPlayer(this, Connection)
1431     Объявляет — FDownlinkBandwidthManager& DBManager = FDownlinkBandwidthManager::Get();
1432     Вызывает DBManager.SetGameplayBandwidthCap(Connection->Driver->MaxInternetClientRate / UE::BandwidthManager::KilobitsToBytesConversionValue)
1434   Иначе
1437     Объявляет — UChildConnection* ChildConnection = Connection->GetChildConnectionWithNetPlayerIndex(NetPlayerIndex);
1438     Если (!ChildConnection)
1440       Записывает в ChildConnection значение Connection->CreateChildWithNetPlayerIndex(NetPlayerIndex)
1443     Если (ensure(ChildConnection))
1445       Вызывает UE_LOGF(LogNet, Log, "[%ls:%ls] Binding player controller %ls to child connection %ls", *GetNameSafe(Connection->GetDriver()), *GetNameSafe(Connection), *GetName(), *GetNameSafe(ChildConnection))
1448       Вызывает ChildConnection->HandleClientPlayer(this, Connection)
```

<a id="sym-1346421"></a>

## APlayerController::UseShortConnectTimeout

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1454 · function

```
bool APlayerController::UseShortConnectTimeout() const
```

AST · строки 1454–1457

```
1456 Возвращает bShortConnectTimeOut
```

<a id="sym-1346422"></a>

## APlayerController::OnSerializeNewActor

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1459 · function

```
void APlayerController::OnSerializeNewActor(FOutBunch & OutBunch)
```

AST · строки 1459–1465

```
1462 Операция — OutBunch << NetPlayerIndex
1463 Операция — OutBunch << ClientHandshakeId
1464 Операция — OutBunch << LocalPlayerConnectionIdentifier
```

<a id="sym-1346423"></a>

## APlayerController::OnNetCleanup

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1467 · function

```
void APlayerController::OnNetCleanup(UNetConnection * Connection)
```

AST · строки 1467–1489

```
1469 Объявляет — UWorld* World = GetWorld();
1471 Если (World != NULL)
1473   Вызывает World->DestroySwappedPC(Connection)
1476 Вызывает check(UNetConnection::GNetConnectionBeingCleanedUp == NULL)
1477 Записывает в UNetConnection::GNetConnectionBeingCleanedUp значение Connection
1481 Если (Player && Player->PlayerController == this)
1483   Записывает в Player->PlayerController значение nullptr
1485 Записывает в Player значение NULL
1486 Записывает в NetConnection значение NULL
1487 Вызывает Destroy( true )
1488 Записывает в UNetConnection::GNetConnectionBeingCleanedUp значение NULL
```

<a id="sym-1346424"></a>

## APlayerController::ClientReceiveLocalizedMessage_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1493 · function

```
void APlayerController::ClientReceiveLocalizedMessage_Implementation(TSubclassOf<ULocalMessage> Message,int32 Switch,APlayerState * RelatedPlayerState_1,APlayerState * RelatedPlayerState_2,UObject * OptionalObject)
```

AST · строки 1493–1509

```
1496 Если (GetNetMode() == NM_DedicatedServer || GetWorld()->GetGameState() == nullptr || Message == nullptr)
1498   Завершает вызов без значения
1501 Объявляет — FClientReceiveData ClientData;
1502 Записывает в ClientData.LocalPC значение this
1503 Записывает в ClientData.MessageIndex значение Switch
1504 Записывает в ClientData.RelatedPlayerState_1 значение RelatedPlayerState_1
1505 Записывает в ClientData.RelatedPlayerState_2 значение RelatedPlayerState_2
1506 Записывает в ClientData.OptionalObject значение OptionalObject
1508 Вызывает Message->GetDefaultObject<ULocalMessage>()->ClientReceive( ClientData )
```

<a id="sym-1346425"></a>

## APlayerController::ClientPlaySound_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1511 · function

```
void APlayerController::ClientPlaySound_Implementation(USoundBase * Sound,float VolumeMultiplier,float PitchMultiplier)
```

AST · строки 1511–1515

```
1513 Объявляет — FVector AudioPosition = GetFocalLocation();
1514 Вызывает UGameplayStatics::PlaySoundAtLocation( this, Sound, AudioPosition, VolumeMultiplier, PitchMultiplier )
```

<a id="sym-1346426"></a>

## APlayerController::ClientPlaySoundAtLocation_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1517 · function

```
void APlayerController::ClientPlaySoundAtLocation_Implementation(USoundBase * Sound,FVector Location,float VolumeMultiplier,float PitchMultiplier)
```

Передаёт управление UGameplayStatics::PlaySoundAtLocation с аргументами  this, Sound, Location, VolumeMultiplier, PitchMultiplier . Сам вызов записан как отдельная инструкция.

AST · строки 1517–1520

```
1519 Вызывает UGameplayStatics::PlaySoundAtLocation( this, Sound, Location, VolumeMultiplier, PitchMultiplier )
```

<a id="sym-1346427"></a>

## APlayerController::ClientMessage_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1522 · function

```
void APlayerController::ClientMessage_Implementation(const FString & S,FName Type,float MsgLifeTime)
```

AST · строки 1522–1535

```
1524 Если ( GetNetMode() == NM_DedicatedServer || GetWorld()->GetGameState() == nullptr )
1526   Завершает вызов без значения
1529 Если (Type == NAME_None)
1531   Записывает в Type значение FName("Event")
1534 Вызывает ClientTeamMessage(PlayerState, S, Type, MsgLifeTime)
```

<a id="sym-1346428"></a>

## APlayerController::ClientTeamMessage_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1537 · function

```
void APlayerController::ClientTeamMessage_Implementation(APlayerState * SenderPlayerState,const FString & S,FName Type,float MsgLifeTime)
```

AST · строки 1537–1555

```
1539 Объявляет — FString SMod = S;
1540 Объявляет — static FName NAME_Say = FName("Say");
1541 Если ( (Type == NAME_Say) && ( SenderPlayerState != NULL ) )
1543   Записывает в SMod значение FString::Printf(TEXT("%s: %s"), *SenderPlayerState->GetPlayerName(), *SMod)
1547 Если (Player != NULL)
1549   Объявляет — UGameViewportClient *ViewportClient = CastChecked<ULocalPlayer>(Player)->ViewportClient;
1550   Если ( ViewportClient && ViewportClient->ViewportConsole )
1552     Вызывает CastChecked<ULocalPlayer>(Player)->ViewportClient->ViewportConsole->OutputText(SMod)
```

<a id="sym-1346429"></a>

## APlayerController::ServerToggleAILogging_Validate

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1557 · function

```
bool APlayerController::ServerToggleAILogging_Validate()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1557–1560

```
1559 Возвращает true
```

<a id="sym-1346430"></a>

## APlayerController::ServerToggleAILogging_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1562 · function

```
void APlayerController::ServerToggleAILogging_Implementation()
```

AST · строки 1562–1568

```
1564 Если (CheatManager)
1566   Вызывает CheatManager->ServerToggleAILogging()
```

<a id="sym-1346431"></a>

## APlayerController::PawnLeavingGame

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1572 · function

```
void APlayerController::PawnLeavingGame()
```

AST · строки 1572–1579

```
1574 Если (GetPawn() != NULL)
1576   Вызывает GetPawn()->Destroy()
1577   Вызывает SetPawn(NULL)
```

<a id="sym-1346432"></a>

## APlayerController::BeginPlay

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1581 · function

```
void APlayerController::BeginPlay()
```

AST · строки 1581–1602

```
1583 Вызывает Super::BeginPlay()
1587 Объявляет — ULocalPlayer* LocalPlayer = Cast<ULocalPlayer>( Player );
1589 Если ( LocalPlayer && LocalPlayer->ViewportClient )
1591   Если ( LocalPlayer->ViewportClient->ShouldAlwaysLockMouse() )
1593     Вызывает LocalPlayer->GetSlateOperations().LockMouseToWidget( LocalPlayer->ViewportClient->GetGameViewportWidget().ToSharedRef() )
1598 Если (FSlateApplication::IsInitialized() && FSlateApplication::Get().IsFakingTouchEvents())
1600   Вызывает SetShowMouseCursor(true)
```

<a id="sym-1346433"></a>

## APlayerController::EndPlay

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1604 · function

```
void APlayerController::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 1604–1631

```
1606 Объявляет — ULocalPlayer* LocalPlayer = Cast<ULocalPlayer>(Player);
1607 Если (LocalPlayer)
1609   Если (VirtualJoystick.IsValid())
1611     Вызывает ActivateTouchInterface(nullptr)
1614   Если (FSlateApplication::IsInitialized())
1616     Объявляет — IInputInterface* InputInterface = FSlateApplication::Get().GetInputInterface();
1617     Если (InputInterface)
1620       Вызывает InputInterface->SetForceFeedbackChannelValues(LocalPlayer->GetControllerId(), FForceFeedbackValues())
1625 Если (CheatManager)
1627   Вызывает CheatManager->ReceiveEndPlay()
1630 Вызывает Super::EndPlay(EndPlayReason)
```

<a id="sym-1346434"></a>

## APlayerController::Destroyed

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1633 · function

```
void APlayerController::Destroyed()
```

AST · строки 1633–1676

```
1635 Если (GetPawn() != NULL)
1638   Если (Player == NULL && GetLocalRole() == ROLE_Authority)
1640     Вызывает PawnLeavingGame()
1642   Иначе
1644     Вызывает UnPossess()
1648 Если (GetSpectatorPawn() != NULL)
1650   Вызывает DestroySpectatorPawn()
1652 Если ( MyHUD != NULL )
1654   Вызывает MyHUD->Destroy()
1655   Записывает в MyHUD значение NULL
1658 Если (PlayerCameraManager != NULL)
1660   Вызывает PlayerCameraManager->Destroy()
1661   Записывает в PlayerCameraManager значение NULL
1666 Объявляет — AGameModeBase* const GameMode = GetWorld()->GetAuthGameMode();
1667 Если (GameMode)
1669   Вызывает GameMode->ForceClearUnpauseDelegates(this)
1672 Записывает в PlayerInput значение NULL
1673 Записывает в CheatManager значение NULL
1675 Вызывает Super::Destroyed()
```

<a id="sym-1346435"></a>

## APlayerController::FOV

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1678 · function

```
void APlayerController::FOV(float F)
```

AST · строки 1678–1684

```
1680 Если (PlayerCameraManager != NULL)
1682   Вызывает PlayerCameraManager->SetFOV(F)
```

<a id="sym-1346436"></a>

## APlayerController::PreClientTravel

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1686 · function

```
void APlayerController::PreClientTravel(const FString & PendingURL,ETravelType TravelType,bool bIsSeamlessTravel)
```

AST · строки 1686–1693

```
1688 Объявляет — UGameInstance* GameInstance = GetGameInstance();
1689 Если (GameInstance)
1691   Вызывает GameInstance->NotifyPreClientTravel(PendingURL, TravelType, bIsSeamlessTravel)
```

<a id="sym-1346437"></a>

## APlayerController::Camera

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1695 · function

```
void APlayerController::Camera(FName NewMode)
```

Передаёт управление ServerCamera с аргументами NewMode. Сам вызов записан как отдельная инструкция.

AST · строки 1695–1698

```
1697 Вызывает ServerCamera(NewMode)
```

<a id="sym-1346438"></a>

## APlayerController::ServerCamera_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1702 · function

```
void APlayerController::ServerCamera_Implementation(FName NewMode)
```

Передаёт управление SetCameraMode с аргументами NewMode. Сам вызов записан как отдельная инструкция.

AST · строки 1702–1705

```
1704 Вызывает SetCameraMode(NewMode)
```

<a id="sym-1346439"></a>

## APlayerController::ServerCamera_Validate

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1707 · function

```
bool APlayerController::ServerCamera_Validate(FName NewMode)
```

AST · строки 1707–1711

```
1709 Вызывает RPC_VALIDATE( NewMode.IsValid() )
1710 Возвращает true
```

<a id="sym-1346440"></a>

## APlayerController::ClientSetCameraMode_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1713 · function

```
void APlayerController::ClientSetCameraMode_Implementation(FName NewCamMode)
```

AST · строки 1713–1719

```
1715 Если (PlayerCameraManager)
1717   Записывает в PlayerCameraManager->CameraStyle значение NewCamMode
```

<a id="sym-1346441"></a>

## APlayerController::SetCameraMode

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1723 · function

```
void APlayerController::SetCameraMode(FName NewCamMode)
```

AST · строки 1723–1734

```
1725 Если (PlayerCameraManager)
1727   Записывает в PlayerCameraManager->CameraStyle значение NewCamMode
1730 Если ( GetNetMode() == NM_DedicatedServer )
1732   Вызывает ClientSetCameraMode( NewCamMode )
```

<a id="sym-1346442"></a>

## APlayerController::ResetCameraMode

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1736 · function

```
void APlayerController::ResetCameraMode()
```

AST · строки 1736–1745

```
1738 Объявляет — FName DefaultMode = NAME_Default;
1739 Если (PlayerCameraManager)
1741   Записывает в DefaultMode значение PlayerCameraManager->CameraStyle
1744 Вызывает SetCameraMode(DefaultMode)
```

<a id="sym-1346443"></a>

## APlayerController::ClientSetCameraFade_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1749 · function

```
void APlayerController::ClientSetCameraFade_Implementation(bool bEnableFading,FColor FadeColor,FVector2D FadeAlpha,float FadeTime,bool bFadeAudio,bool bHoldWhenFinished)
```

AST · строки 1749–1764

```
1751 Если (PlayerCameraManager != nullptr)
1753   Если (bEnableFading)
1756     Объявляет — const float FadeStart = FadeAlpha.X >= 0.f ? FadeAlpha.X : PlayerCameraManager->FadeAmount;
1757     Вызывает PlayerCameraManager->StartCameraFade(FadeStart, FadeAlpha.Y, FadeTime, FadeColor.ReinterpretAsLinear(), bFadeAudio, bHoldWhenFinished)
1759   Иначе
1761     Вызывает PlayerCameraManager->StopCameraFade()
```

<a id="sym-1346444"></a>

## APlayerController::SendClientAdjustment

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1768 · function

```
void APlayerController::SendClientAdjustment()
```

AST · строки 1768–1781

```
1772 Объявляет — APawn* RemotePawn = GetPawnOrSpectator();
1773 Если (RemotePawn && (RemotePawn->GetRemoteRole() == ROLE_AutonomousProxy) && !IsNetMode(NM_Client))
1775   Объявляет — INetworkPredictionInterface* NetworkPredictionInterface = Cast<INetworkPredictionInterface>(RemotePawn->GetMovementComponent());
1776   Если (NetworkPredictionInterface)
1778     Вызывает NetworkPredictionInterface->SendClientAdjustment()
```

<a id="sym-1346445"></a>

## APlayerController::ClientCapBandwidth_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1785 · function

```
void APlayerController::ClientCapBandwidth_Implementation(int32 Cap)
```

AST · строки 1785–1792

```
1787 Записывает в ClientCap значение Cap
1788 Если ( (Player != NULL) && (Player->CurrentNetSpeed > Cap) )
1790   Вызывает SetNetSpeed(Cap)
```

<a id="sym-1346446"></a>

## APlayerController::UpdatePing

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1796 · function

```
void APlayerController::UpdatePing(float InPing)
```

AST · строки 1796–1802

```
1798 Если (PlayerState != NULL)
1800   Вызывает PlayerState->UpdatePing(InPing)
```

<a id="sym-1346447"></a>

## APlayerController::SetSpawnLocation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1805 · function

```
void APlayerController::SetSpawnLocation(const FVector & NewLocation)
```

AST · строки 1805–1816

```
1807 Записывает в LastSpectatorSyncLocation значение NewLocation
1809 Если (UE::Gameplay::CVars::bIsPlayerControllerPushBased)
1811   Вызывает COMPARE_ASSIGN_AND_MARK_PROPERTY_DIRTY(APlayerController, SpawnLocation, NewLocation, this)
1812   Завершает вызов без значения
1815 Записывает в SpawnLocation значение NewLocation
```

<a id="sym-1346448"></a>

## APlayerController::SetInitialLocationAndRotation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1819 · function

```
void APlayerController::SetInitialLocationAndRotation(const FVector & NewLocation,const FRotator & NewRotation)
```

AST · строки 1819–1827

```
1821 Вызывает Super::SetInitialLocationAndRotation(NewLocation, NewRotation)
1822 Вызывает SetSpawnLocation(NewLocation)
1823 Если (GetSpectatorPawn())
1825   Вызывает GetSpectatorPawn()->TeleportTo(NewLocation, NewRotation, false, true)
```

<a id="sym-1346449"></a>

## APlayerController::ServerUpdateCamera_Validate

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1831 · function

```
bool APlayerController::ServerUpdateCamera_Validate(FVector_NetQuantize CamLoc,int32 CamPitchAndYaw)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1831–1834

```
1833 Возвращает true
```

<a id="sym-1346450"></a>

## APlayerController::ServerUpdateCamera_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1836 · function

```
void APlayerController::ServerUpdateCamera_Implementation(FVector_NetQuantize CamLoc,int32 CamPitchAndYaw)
```

AST с фрагментами · строки 1836–1870

```
1838 Если (!PlayerCameraManager || !PlayerCameraManager->bUseClientSideCameraUpdates)
1840   Завершает вызов без значения
1843 Объявляет — FPOV NewPOV;
1844 Записывает в NewPOV.Location значение FRepMovement::RebaseOntoLocalOrigin(CamLoc, this)
1846 Записывает в NewPOV.Rotation.Yaw значение FRotator::DecompressAxisFromShort( (CamPitchAndYaw >> 16) & 65535 )
1847 Записывает в NewPOV.Rotation.Pitch значение FRotator::DecompressAxisFromShort(CamPitchAndYaw & 65535)
1849 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
1850   Если ( PlayerCameraManager->bDebugClientSideCamera )
1853     Объявляет — const FVector PlayerCameraLoc = PlayerCameraManager->GetCameraLocation();
1855     Объявляет — UWorld* World = GetWorld();
1856     Вызывает DrawDebugSphere(World, PlayerCameraLoc, 10, 10, FColor::Green )
1857     Вызывает DrawDebugSphere(World, NewPOV.Location, 10, 10, FColor::Yellow )
1858     Вызывает DrawDebugLine(World, PlayerCameraLoc, PlayerCameraLoc + 100*PlayerCameraManager->GetCameraRotation().Vector(), FColor::Green)
1859     Вызывает DrawDebugLine(World, NewPOV.Location, NewPOV.Location + 100*NewPOV.Rotation.Vector(), FColor::Yellow)
1861   Фрагмент с неоднозначным синтаксисом — else
1865 Объявляет — FMinimalViewInfo NewInfo = PlayerCameraManager->GetCameraCacheView();
1866 Записывает в NewInfo.Location значение NewPOV.Location
1867 Записывает в NewInfo.Rotation значение NewPOV.Rotation
1868 Вызывает PlayerCameraManager->FillCameraCache(NewInfo)
```

<a id="sym-1346451"></a>

## APlayerController::ServerExecRPC_Validate

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1874 · function

```
bool APlayerController::ServerExecRPC_Validate(const FString & Msg)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1874–1877

```
1876 Возвращает true
```

<a id="sym-1346452"></a>

## APlayerController::ServerExecRPC_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1879 · function

```
void APlayerController::ServerExecRPC_Implementation(const FString & Msg)
```

AST · строки 1879–1884

```
1881 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1882   Вызывает ClientMessage(ConsoleCommand(Msg))
```

<a id="sym-1346453"></a>

## APlayerController::ServerExec

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1886 · function

```
void APlayerController::ServerExec(const FString & Msg)
```

AST · строки 1886–1897

```
1888 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1890   Если (Msg.Len() > 128)
1892     Вызывает UE_LOGF(LogPlayerController, Warning, "APlayerController::ServerExec. Msg too big for network RPC. Truncating to 128 character")
1895   Вызывает ServerExecRPC(Msg.Left(128))
```

<a id="sym-1346454"></a>

## APlayerController::RestartLevel

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1899 · function

```
void APlayerController::RestartLevel()
```

AST · строки 1899–1905

```
1901 Если ( GetNetMode()==NM_Standalone )
1903   Вызывает ClientTravel( TEXT("?restart"), TRAVEL_Relative )
```

<a id="sym-1346455"></a>

## APlayerController::LocalTravel

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1907 · function

```
void APlayerController::LocalTravel(const FString & FURL)
```

AST · строки 1907–1913

```
1909 Если ( GetNetMode()==NM_Standalone )
1911   Вызывает ClientTravel( FURL, TRAVEL_Relative )
```

<a id="sym-1346456"></a>

## APlayerController::ClientReturnToMainMenuWithTextReason_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1915 · function

```
void APlayerController::ClientReturnToMainMenuWithTextReason_Implementation(const FText & ReturnReason)
```

AST · строки 1915–1926

```
1917 Если (UGameInstance* const GameInstance = GetGameInstance())
1919   Вызывает GameInstance->ReturnToMainMenu()
1921 Иначе
1923   Объявляет — UWorld* const World = GetWorld();
1924   Вызывает GEngine->HandleDisconnect(World, World->GetNetDriver())
```

<a id="sym-1346457"></a>

## APlayerController::SetPause

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1928 · function

```
bool APlayerController::SetPause(bool bPause,FCanUnpause CanUnpauseDelegate)
```

AST · строки 1928–1954

```
1930 Объявляет — bool bResult = false;
1931 Если (GetNetMode() != NM_Client)
1933   Объявляет — AGameModeBase* const GameMode = GetWorld()->GetAuthGameMode();
1934   Если (GameMode != nullptr)
1936     Объявляет — bool bCurrentPauseState = IsPaused();
1937     Если (bPause && !bCurrentPauseState)
1940       Записывает в bResult значение GameMode->SetPause(this, CanUnpauseDelegate)
1942       Если (AWorldSettings* WorldSettings = GetWorldSettings())
1944         Вызывает WorldSettings->ForceNetUpdate()
1947     Иначе
1947       Если (!bPause && bCurrentPauseState)
1949         Записывает в bResult значение GameMode->ClearPause()
1953 Возвращает bResult
```

<a id="sym-1346458"></a>

## APlayerController::IsPaused

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1956 · function

```
bool APlayerController::IsPaused() const
```

AST · строки 1956–1959

```
1958 Возвращает GetWorldSettings()->GetPauserPlayerState() != NULL
```

<a id="sym-1346459"></a>

## APlayerController::Pause

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1961 · function

```
void APlayerController::Pause()
```

Передаёт управление ServerPause без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1961–1964

```
1963 Вызывает ServerPause()
```

<a id="sym-1346460"></a>

## APlayerController::ServerPause_Validate

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1968 · function

```
bool APlayerController::ServerPause_Validate()
```

AST · строки 1968–1976

```
1970 Ветка препроцессора — #if UE_BUILD_SHIPPING
1972   Возвращает IsLocalController()
1973   Ветка препроцессора — #else
1974     Возвращает true
```

<a id="sym-1346461"></a>

## APlayerController::ServerPause_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1978 · function

```
void APlayerController::ServerPause_Implementation()
```

AST · строки 1978–1981

```
1980 Вызывает SetPause(!IsPaused())
```

<a id="sym-1346462"></a>

## APlayerController::SetName

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1985 · function

```
void APlayerController::SetName(const FString & S)
```

AST · строки 1985–1992

```
1987 Если (!S.IsEmpty())
1990   Вызывает ServerChangeName(S)
```

<a id="sym-1346463"></a>

## APlayerController::ServerChangeName_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 1996 · function

```
void APlayerController::ServerChangeName_Implementation(const FString & S)
```

AST · строки 1996–2003

```
1998 Объявляет — AGameModeBase* GameMode = GetWorld()->GetAuthGameMode();
1999 Если (!S.IsEmpty() && GameMode)
2001   Вызывает GameMode->ChangeName( this, S, true )
```

<a id="sym-1346464"></a>

## APlayerController::ServerChangeName_Validate

Source/Runtime/Engine/Private/PlayerController.cpp, строка 2005 · function

```
bool APlayerController::ServerChangeName_Validate(const FString & S)
```

AST · строки 2005–2009

```
2007 Вызывает RPC_VALIDATE( !S.IsEmpty() )
2008 Возвращает true
```

<a id="sym-1346465"></a>

## APlayerController::SwitchLevel

Source/Runtime/Engine/Private/PlayerController.cpp, строка 2013 · function

```
void APlayerController::SwitchLevel(const FString & FURL)
```

AST · строки 2013–2020

```
2015 Объявляет — const ENetMode NetMode = GetNetMode();
2016 Если (NetMode == NM_Standalone || NetMode == NM_ListenServer)
2018   Вызывает GetWorld()->ServerTravel(FURL)
```

<a id="sym-1346466"></a>

## APlayerController::NotifyLoadedWorld

Source/Runtime/Engine/Private/PlayerController.cpp, строка 2022 · function

```
void APlayerController::NotifyLoadedWorld(FName WorldPackageName,bool bFinalDest)
```

AST · строки 2022–2035

```
2025 Вызывает SetViewTarget(this)
2027 Если (TActorIterator<APlayerStart> It(GetWorld()); It)
2029   Объявляет — APlayerStart* P = *It;
2031   Объявляет — FRotator SpawnRotation(ForceInit);
2032   Записывает в SpawnRotation.Yaw значение P->GetActorRotation().Yaw
2033   Вызывает SetInitialLocationAndRotation(P->GetActorLocation(), SpawnRotation)
```

<a id="sym-1346467"></a>

## APlayerController::GameHasEnded

Source/Runtime/Engine/Private/PlayerController.cpp, строка 2037 · function

```
void APlayerController::GameHasEnded(AActor * EndGameFocus,bool bIsWinner)
```

AST · строки 2037–2042

```
2040 Вызывает SetViewTarget(EndGameFocus)
2041 Вызывает ClientGameEnded(EndGameFocus, bIsWinner)
```

<a id="sym-1346468"></a>

## APlayerController::ClientGameEnded_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 2046 · function

```
void APlayerController::ClientGameEnded_Implementation(AActor * EndGameFocus,bool bIsWinner)
```

Передаёт управление SetViewTarget с аргументами EndGameFocus. Сам вызов записан как отдельная инструкция.

AST · строки 2046–2049

```
2048 Вызывает SetViewTarget(EndGameFocus)
```

<a id="sym-1346469"></a>

## APlayerController::GetHitResultUnderCursor

Source/Runtime/Engine/Private/PlayerController.cpp, строка 2053 · function

```
bool APlayerController::GetHitResultUnderCursor(ECollisionChannel TraceChannel,bool bTraceComplex,FHitResult & HitResult) const
```

AST · строки 2053–2072

```
2055 Объявляет — ULocalPlayer* LocalPlayer = Cast<ULocalPlayer>(Player);
2056 Объявляет — bool bHit = false;
2057 Если (LocalPlayer && LocalPlayer->ViewportClient)
2059   Объявляет — FVector2D MousePosition;
2060   Если (LocalPlayer->ViewportClient->GetMousePosition(MousePosition))
2062     Записывает в bHit значение GetHitResultAtScreenPosition(MousePosition, TraceChannel, bTraceComplex, HitResult)
2066 Если (!bHit)
2068   Записывает в HitResult значение FHitResult()
2071 Возвращает bHit
```

<a id="sym-1346470"></a>

## APlayerController::GetHitResultUnderCursorByChannel

Source/Runtime/Engine/Private/PlayerController.cpp, строка 2074 · function

```
bool APlayerController::GetHitResultUnderCursorByChannel(ETraceTypeQuery TraceChannel,bool bTraceComplex,FHitResult & HitResult) const
```

AST · строки 2074–2093

```
2076 Объявляет — ULocalPlayer* LocalPlayer = Cast<ULocalPlayer>(Player);
2077 Объявляет — bool bHit = false;
2078 Если (LocalPlayer && LocalPlayer->ViewportClient)
2080   Объявляет — FVector2D MousePosition;
2081   Если (LocalPlayer->ViewportClient->GetMousePosition(MousePosition))
2083     Записывает в bHit значение GetHitResultAtScreenPosition(MousePosition, TraceChannel, bTraceComplex, HitResult)
2087 Если (!bHit)
2089   Записывает в HitResult значение FHitResult()
2092 Возвращает bHit
```

<a id="sym-1346471"></a>

## APlayerController::GetHitResultUnderCursorForObjects

Source/Runtime/Engine/Private/PlayerController.cpp, строка 2095 · function

```
bool APlayerController::GetHitResultUnderCursorForObjects(const TArray<TEnumAsByte<EObjectTypeQuery>> & ObjectTypes,bool bTraceComplex,FHitResult & HitResult) const
```

AST · строки 2095–2114

```
2097 Объявляет — ULocalPlayer* LocalPlayer = Cast<ULocalPlayer>(Player);
2098 Объявляет — bool bHit = false;
2099 Если (LocalPlayer && LocalPlayer->ViewportClient)
2101   Объявляет — FVector2D MousePosition;
2102   Если (LocalPlayer->ViewportClient->GetMousePosition(MousePosition))
2104     Записывает в bHit значение GetHitResultAtScreenPosition(MousePosition, ObjectTypes, bTraceComplex, HitResult)
2108 Если (!bHit)
2110   Записывает в HitResult значение FHitResult()
2113 Возвращает bHit
```

<a id="sym-1346472"></a>

## APlayerController::GetHitResultUnderFinger

Source/Runtime/Engine/Private/PlayerController.cpp, строка 2116 · function

```
bool APlayerController::GetHitResultUnderFinger(ETouchIndex::Type FingerIndex,ECollisionChannel TraceChannel,bool bTraceComplex,FHitResult & HitResult) const
```

AST · строки 2116–2136

```
2118 Объявляет — bool bHit = false;
2119 Если (PlayerInput)
2121   Объявляет — FVector2f TouchPosition;
2122   Объявляет — bool bIsPressed = false;
2123   Вызывает GetInputTouchState(FingerIndex, TouchPosition.X, TouchPosition.Y, bIsPressed)
2124   Если (bIsPressed)
2126     Записывает в bHit значение GetHitResultAtScreenPosition(FVector2D(TouchPosition), TraceChannel, bTraceComplex, HitResult)
2130 Если (!bHit)
2132   Записывает в HitResult значение FHitResult()
2135 Возвращает bHit
```

<a id="sym-1346473"></a>

## APlayerController::GetHitResultUnderFingerByChannel

Source/Runtime/Engine/Private/PlayerController.cpp, строка 2138 · function

```
bool APlayerController::GetHitResultUnderFingerByChannel(ETouchIndex::Type FingerIndex,ETraceTypeQuery TraceChannel,bool bTraceComplex,FHitResult & HitResult) const
```

AST · строки 2138–2158

```
2140 Объявляет — bool bHit = false;
2141 Если (PlayerInput)
2143   Объявляет — FVector2f TouchPosition;
2144   Объявляет — bool bIsPressed = false;
2145   Вызывает GetInputTouchState(FingerIndex, TouchPosition.X, TouchPosition.Y, bIsPressed)
2146   Если (bIsPressed)
2148     Записывает в bHit значение GetHitResultAtScreenPosition(FVector2D(TouchPosition), TraceChannel, bTraceComplex, HitResult)
2152 Если (!bHit)
2154   Записывает в HitResult значение FHitResult()
2157 Возвращает bHit
```

<a id="sym-1346474"></a>

## APlayerController::GetHitResultUnderFingerForObjects

Source/Runtime/Engine/Private/PlayerController.cpp, строка 2160 · function

```
bool APlayerController::GetHitResultUnderFingerForObjects(ETouchIndex::Type FingerIndex,const TArray<TEnumAsByte<EObjectTypeQuery>> & ObjectTypes,bool bTraceComplex,FHitResult & HitResult) const
```

AST · строки 2160–2180

```
2162 Объявляет — bool bHit = false;
2163 Если (PlayerInput)
2165   Объявляет — FVector2f TouchPosition;
2166   Объявляет — bool bIsPressed = false;
2167   Вызывает GetInputTouchState(FingerIndex, TouchPosition.X, TouchPosition.Y, bIsPressed)
2168   Если (bIsPressed)
2170     Записывает в bHit значение GetHitResultAtScreenPosition(FVector2D(TouchPosition), ObjectTypes, bTraceComplex, HitResult)
2174 Если (!bHit)
2176   Записывает в HitResult значение FHitResult()
2179 Возвращает bHit
```

<a id="sym-1346475"></a>

## APlayerController::DeprojectMousePositionToWorld

Source/Runtime/Engine/Private/PlayerController.cpp, строка 2182 · function

```
bool APlayerController::DeprojectMousePositionToWorld(FVector & WorldLocation,FVector & WorldDirection) const
```

AST · строки 2182–2195

```
2184 Объявляет — ULocalPlayer* const LocalPlayer = GetLocalPlayer();
2185 Если (LocalPlayer && LocalPlayer->ViewportClient)
2187   Объявляет — FVector2D ScreenPosition;
2188   Если (LocalPlayer->ViewportClient->GetMousePosition(ScreenPosition))
2190     Возвращает UGameplayStatics::DeprojectScreenToWorld(this, ScreenPosition, WorldLocation, WorldDirection)
2194 Возвращает false
```

<a id="sym-1346476"></a>

## APlayerController::DeprojectScreenPositionToWorld

Source/Runtime/Engine/Private/PlayerController.cpp, строка 2197 · function

```
bool APlayerController::DeprojectScreenPositionToWorld(float ScreenX,float ScreenY,FVector & WorldLocation,FVector & WorldDirection) const
```

AST · строки 2197–2200

```
2199 Возвращает UGameplayStatics::DeprojectScreenToWorld(this, FVector2D(ScreenX, ScreenY), WorldLocation, WorldDirection)
```

<a id="sym-1346477"></a>

## APlayerController::ProjectWorldLocationToScreen

Source/Runtime/Engine/Private/PlayerController.cpp, строка 2203 · function

```
bool APlayerController::ProjectWorldLocationToScreen(FVector WorldLocation,FVector2D & ScreenLocation,bool bPlayerViewportRelative) const
```

Возвращает результат UGameplayStatics::ProjectWorldToScreen с аргументами this, WorldLocation, ScreenLocation, bPlayerViewportRelative. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2203–2206

```
2205 Возвращает UGameplayStatics::ProjectWorldToScreen(this, WorldLocation, ScreenLocation, bPlayerViewportRelative)
```

<a id="sym-1346478"></a>

## APlayerController::ProjectWorldLocationToScreenWithDistance

Source/Runtime/Engine/Private/PlayerController.cpp, строка 2208 · function

```
bool APlayerController::ProjectWorldLocationToScreenWithDistance(FVector WorldLocation,FVector & ScreenLocation,bool bPlayerViewportRelative) const
```

AST · строки 2208–2236

```
2211 Объявляет — ULocalPlayer const* const LP = GetLocalPlayer();
2212 Если (LP && LP->ViewportClient)
2215   Объявляет — FSceneViewProjectionData ProjectionData;
2216   Если (LP->GetProjectionData(LP->ViewportClient->Viewport, /*out*/ ProjectionData))
2218     Объявляет — FVector2D ScreenPosition2D;
2219     Объявляет — FMatrix const ViewProjectionMatrix = ProjectionData.ComputeViewProjectionMatrix();
2220     Если ( FSceneView::ProjectWorldToScreen(WorldLocation, ProjectionData.GetConstrainedViewRect(), ViewProjectionMatrix, ScreenPosition2D) )
2222       Если ( bPlayerViewportRelative )
2224         Обновляет ScreenPosition2D операцией -= с FVector2D(ProjectionData.GetConstrainedViewRect().Min)
2227       Вызывает PostProcessWorldToScreen(WorldLocation, ScreenPosition2D, bPlayerViewportRelative)
2228       Записывает в ScreenLocation значение FVector(ScreenPosition2D.X, ScreenPosition2D.Y, FVector::Dist(ProjectionData.ViewOrigin, WorldLocation))
2230       Возвращает true
2235 Возвращает false
```

<a id="sym-1346479"></a>

## APlayerController::PostProcessWorldToScreen

Source/Runtime/Engine/Private/PlayerController.cpp, строка 2238 · function

```
bool APlayerController::PostProcessWorldToScreen(FVector WorldLocation,FVector2D & ScreenLocation,bool bPlayerViewportRelative) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2238–2241

```
2240 Возвращает true
```

<a id="sym-1346480"></a>

## APlayerController::GetHitResultAtScreenPosition

Source/Runtime/Engine/Private/PlayerController.cpp, строка 2243 · function

```
bool APlayerController::GetHitResultAtScreenPosition(const FVector2D ScreenPosition,const ECollisionChannel TraceChannel,const FCollisionQueryParams & CollisionQueryParams,FHitResult & HitResult) const
```

AST · строки 2243–2259

```
2246 Если (GetHUD() != NULL && GetHUD()->GetHitBoxAtCoordinates(ScreenPosition, true))
2248   Возвращает false
2251 Объявляет — FVector WorldOrigin;
2252 Объявляет — FVector WorldDirection;
2253 Если (UGameplayStatics::DeprojectScreenToWorld(this, ScreenPosition, WorldOrigin, WorldDirection) == true)
2255   Возвращает GetWorld()->LineTraceSingleByChannel(HitResult, WorldOrigin, WorldOrigin + WorldDirection * HitResultTraceDistance, TraceChannel, CollisionQueryParams)
2258 Возвращает false
```

<a id="sym-1346481"></a>

## APlayerController::GetHitResultAtScreenPosition

Source/Runtime/Engine/Private/PlayerController.cpp, строка 2261 · function

```
bool APlayerController::GetHitResultAtScreenPosition(const FVector2D ScreenPosition,const ECollisionChannel TraceChannel,bool bTraceComplex,FHitResult & HitResult) const
```

AST · строки 2261–2265

```
2263 Объявляет — FCollisionQueryParams CollisionQueryParams(SCENE_QUERY_STAT(ClickableTrace), bTraceComplex );
2264 Возвращает GetHitResultAtScreenPosition( ScreenPosition, TraceChannel, CollisionQueryParams, HitResult )
```

<a id="sym-1346482"></a>

## APlayerController::GetHitResultAtScreenPosition

Source/Runtime/Engine/Private/PlayerController.cpp, строка 2267 · function

```
bool APlayerController::GetHitResultAtScreenPosition(const FVector2D ScreenPosition,const ETraceTypeQuery TraceChannel,bool bTraceComplex,FHitResult & HitResult) const
```

AST · строки 2267–2270

```
2269 Возвращает GetHitResultAtScreenPosition( ScreenPosition, UEngineTypes::ConvertToCollisionChannel( TraceChannel ), bTraceComplex, HitResult )
```

<a id="sym-1346483"></a>

## APlayerController::GetHitResultAtScreenPosition

Source/Runtime/Engine/Private/PlayerController.cpp, строка 2272 · function

```
bool APlayerController::GetHitResultAtScreenPosition(const FVector2D ScreenPosition,const TArray<TEnumAsByte<EObjectTypeQuery>> & ObjectTypes,bool bTraceComplex,FHitResult & HitResult) const
```

AST · строки 2272–2289

```
2275 Если (GetHUD() != NULL && GetHUD()->GetHitBoxAtCoordinates(ScreenPosition, true))
2277   Возвращает false
2280 Объявляет — FVector WorldOrigin;
2281 Объявляет — FVector WorldDirection;
2282 Если (UGameplayStatics::DeprojectScreenToWorld(this, ScreenPosition, WorldOrigin, WorldDirection) == true)
2284   Объявляет — FCollisionObjectQueryParams const ObjParam(ObjectTypes);
2285   Возвращает GetWorld()->LineTraceSingleByObjectType(HitResult, WorldOrigin, WorldOrigin + WorldDirection * HitResultTraceDistance, ObjParam, FCollisionQueryParams(SCENE_QUERY_STAT(ClickableTrace), bTraceComplex))
2288 Возвращает false
```

<a id="sym-1346484"></a>

## APlayerController::SetMouseLocation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 2291 · function

```
void APlayerController::SetMouseLocation(const int X,const int Y)
```

AST · строки 2291–2306

```
2293 Объявляет — ULocalPlayer* LocalPlayer = Cast<ULocalPlayer>( Player );
2294 Если (LocalPlayer)
2296   Объявляет — UGameViewportClient* ViewportClient = LocalPlayer->ViewportClient;
2297   Если (ViewportClient)
2299     Объявляет — FViewport* Viewport = ViewportClient->Viewport;
2300     Если (Viewport)
2302       Вызывает Viewport->SetMouse( X, Y )
```

<a id="sym-1346485"></a>

## APlayerController::PlayerTick

Source/Runtime/Engine/Private/PlayerController.cpp, строка 2309 · function

```
void APlayerController::PlayerTick(float DeltaTime)
```

AST · строки 2309–2369

```
2311 Ветка препроцессора — #if WITH_CHAOS_VISUAL_DEBUGGER
2313   Если (bNetworkPhysicsTickOffsetAssigned)
2315     Вызывает CVD_TRACE_NETWORK_TICK_OFFSET(NetworkPhysicsTickOffset, CVD_TRACE_GET_SOLVER_ID_FROM_WORLD(GetWorld()))
2320 Если (!bShortConnectTimeOut)
2322   Записывает в bShortConnectTimeOut значение true
2323   Вызывает ServerShortTimeout()
2326 Вызывает TickPlayerInput(DeltaTime, DeltaTime == 0.f)
2328 Если ((Player != NULL) && (Player->PlayerController == this))
2331   Объявляет — bool bUpdateRotation = false;
2332   Если (IsInState(NAME_Playing))
2334     Если ( GetPawn() == NULL )
2336       Вызывает ChangeState(NAME_Inactive)
2338     Иначе
2338       Если (Player && GetPawn() && GetPawn() == AcknowledgedPawn)
2340         Записывает в bUpdateRotation значение true
2344   Если ( IsInState(NAME_Inactive) )
2346     Если (GetLocalRole() < ROLE_Authority)
2348       Вызывает SafeServerCheckClientPossession()
2351     Записывает в bUpdateRotation значение !IsFrozen()
2353   Иначе
2353     Если ( IsInState(NAME_Spectating) )
2355       Если (GetLocalRole() < ROLE_Authority)
2357         Вызывает SafeServerUpdateSpectatorState()
2360       Записывает в bUpdateRotation значение true
2364   Если (bUpdateRotation)
2366     Вызывает UpdateRotation(DeltaTime)
```

<a id="sym-1346486"></a>

## APlayerController::FlushPressedKeys

Source/Runtime/Engine/Private/PlayerController.cpp, строка 2371 · function

```
void APlayerController::FlushPressedKeys()
```

AST · строки 2371–2377

```
2373 Если (PlayerInput)
2375   Вызывает PlayerInput->FlushPressedKeys()
```

<a id="sym-1346487"></a>

## APlayerController::GetOverridePlayerInputClass

Source/Runtime/Engine/Private/PlayerController.cpp, строка 2379 · function

```
TSubclassOf<UPlayerInput> APlayerController::GetOverridePlayerInputClass() const
```

AST · строки 2379–2382

```
2381 Возвращает OverridePlayerInputClass
```

<a id="sym-1346488"></a>

## APlayerController::InputKey

Source/Runtime/Engine/Private/PlayerController.cpp, строка 2385 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool APlayerController::InputKey(const FInputKeyParams & Params)
```

AST · строки 2385–2404

```
2387 Если (Params.Delta.Y != 0.0 || Params.Delta.Z != 0.0)
2389   Вызывает UE_LOGF(LogPlayerInput, Warning, "Call to the deprecated version of UPlayerInput::InputKey will no longer consider the YZ components of the input delta. Use paired key axis instead.")
2392 Объявляет — FInputKeyEventArgs NewArgs( /*Viewport*/ nullptr, Params.InputDevice, Params.Key, /*Delta*/Params.Delta.X, Params.DeltaTime, Params.NumSamples, /*timestamp*/0u);
2401 Записывает в NewArgs.Event значение Params.Event
2403 Возвращает InputKey(NewArgs)
```

<a id="sym-1346489"></a>

## APlayerController::InputKey

Source/Runtime/Engine/Private/PlayerController.cpp, строка 2407 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool APlayerController::InputKey(const FInputKeyEventArgs & Params)
```

AST · строки 2407–2485

```
2409 Объявляет — bool bResult = false;
2412 Если (GetDefault<UInputSettings>()->bFilterInputByPlatformUser && IPlatformInputDeviceMapper::Get().GetUserForInputDevice(Params.InputDevice) != GetPlatformUserId())
2415   Возвращает false
2419 Если (Params.Key.IsAnalog())
2421   Если (PlayerInput)
2423     Записывает в bResult значение PlayerInput->InputKey(Params)
2426 Иначе
2428   Если (PlayerInput)
2430     Записывает в bResult значение PlayerInput->InputKey(Params)
2431     Если (bEnableClickEvents && (ClickEventKeys.Contains(Params.Key) || ClickEventKeys.Contains(EKeys::AnyKey)))
2433       Объявляет — FVector2D MousePosition;
2434       Объявляет — UGameViewportClient* ViewportClient = CastChecked<ULocalPlayer>(Player)->ViewportClient;
2435       Если (ViewportClient && ViewportClient->GetMousePosition(MousePosition))
2437         Объявляет — UPrimitiveComponent* ClickedPrimitive = nullptr;
2438         Если (bEnableMouseOverEvents)
2440           Записывает в ClickedPrimitive значение CurrentClickablePrimitive.Get()
2442         Иначе
2444           Объявляет — FHitResult HitResult;
2445           Объявляет — const bool bHit = GetHitResultAtScreenPosition(MousePosition, CurrentClickTraceChannel, true, HitResult);
2446           Если (bHit)
2448             Записывает в ClickedPrimitive значение HitResult.Component.Get()
2451         Если (GetHUD())
2453           Если (GetHUD()->UpdateAndDispatchHitBoxClickEvents(MousePosition, Params.Event))
2455             Записывает в ClickedPrimitive значение nullptr
2459         Если (ClickedPrimitive)
2461           Выбор ветви — switch(Params.Event)
2463             Ветка IE_Pressed
2464             Ветка IE_DoubleClick
2465               Вызывает ClickedPrimitive->DispatchOnClicked(Params.Key)
2466               Выходит из ближайшего цикла или switch — break;
2468             Ветка IE_Released
2469               Вызывает ClickedPrimitive->DispatchOnReleased(Params.Key)
2470               Выходит из ближайшего цикла или switch — break;
2472             Ветка IE_Axis
2473             Ветка IE_Repeat
2474               Выходит из ближайшего цикла или switch — break;
2478         Записывает в bResult значение true
2484 Возвращает bResult
```

<a id="sym-1346490"></a>

## APlayerController::InputTouch

Source/Runtime/Engine/Private/PlayerController.cpp, строка 2487 · function

```
bool APlayerController::InputTouch(const FInputDeviceId DeviceId,const uint32 Handle,const ETouchType::Type Type,const FVector2D & TouchLocation,const float Force,const uint32 TouchpadIndex,const uint64 Timestamp)
```

AST · строки 2487–2497

```
2496 Возвращает InputTouch(FTouchId(DeviceId, static_cast<ETouchIndex::Type>(Handle)), Type, TouchLocation, Force, Timestamp)
```

<a id="sym-1346491"></a>

## APlayerController::InputTouch

Source/Runtime/Engine/Private/PlayerController.cpp, строка 2499 · function

```
bool APlayerController::InputTouch(const FTouchId TouchId,const ETouchType::Type Type,const FVector2D & TouchLocation,const float Force,const uint64 Timestamp)
```

AST · строки 2499–2517

```
2502 Объявляет — bool bResult = false;
2503 Если (PlayerInput)
2505   Записывает в bResult значение PlayerInput->InputTouch(TouchId, Type, TouchLocation, Force, Timestamp)
2507   Если (bEnableTouchEvents || bEnableTouchOverEvents)
2509     Объявляет — FHitResult HitResult;
2510     Объявляет — const bool bHit = GetHitResultAtScreenPosition(TouchLocation, CurrentClickTraceChannel, true, HitResult);
2512     Вызывает ProcessTouchHitResult(TouchId, Type, TouchLocation, HitResult, bHit)
2516 Возвращает bResult
```

<a id="sym-1346492"></a>

## APlayerController::ProcessTouchHitResult

Source/Runtime/Engine/Private/PlayerController.cpp, строка 2519 · function

```
void APlayerController::ProcessTouchHitResult(const FInputDeviceId DeviceId,uint32 Handle,ETouchType::Type Type,const FVector2D & TouchLocation,const FHitResult & HitResult,bool bHit)
```

AST · строки 2519–2523

```
2522 Вызывает ProcessTouchHitResult(FTouchId(DeviceId, static_cast<ETouchIndex::Type>(Handle)), Type, TouchLocation, HitResult, bHit)
```

<a id="sym-1346493"></a>

## APlayerController::ProcessTouchHitResult

Source/Runtime/Engine/Private/PlayerController.cpp, строка 2525 · function

```
void APlayerController::ProcessTouchHitResult(const FTouchId TouchId,const ETouchType::Type Type,const FVector2D & TouchLocation,const FHitResult & HitResult,bool bHit)
```

AST · строки 2525–2552

```
2528 Если (GetHUD())
2530   Если (Type == ETouchType::Began || Type == ETouchType::Ended)
2532     Если (GetHUD()->UpdateAndDispatchHitBoxClickEvents(TouchLocation, (Type == ETouchType::Began ? EInputEvent::IE_Pressed : EInputEvent::IE_Released)))
2534       Записывает в bHit значение false
2539 Объявляет — ETouchEventFamilies EnabledFamilies = ETouchEventFamilies::None;
2540 Если (bEnableTouchEvents)
2542   Обновляет EnabledFamilies операцией |= с ETouchEventFamilies::BeginEnd
2544 Если (bEnableTouchOverEvents)
2546   Обновляет EnabledFamilies операцией |= с ETouchEventFamilies::Over
2548 Если (EnabledFamilies != ETouchEventFamilies::None)
2550   Вызывает UPrimitiveComponent::DispatchTouchHitResult(TouchId, Type, HitResult, bHit, this, EnabledFamilies, CurrentTouchablePrimitives)
```

<a id="sym-1346494"></a>

## APlayerController::InputMotion

Source/Runtime/Engine/Private/PlayerController.cpp, строка 2555 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool APlayerController::InputMotion(const FVector & Tilt,const FVector & RotationRate,const FVector & Gravity,const FVector & Acceleration)
```

AST · строки 2555–2565

```
2559 Объявляет — const FInputDeviceId DeviceId = IPlatformInputDeviceMapper::Get().GetPrimaryInputDeviceForUser(GetPlatformUserId());
2562 Объявляет — constexpr uint64 Timestamp = 0u;
2564 Возвращает InputMotion(DeviceId, Tilt, RotationRate, Gravity, Acceleration, Timestamp)
```

<a id="sym-1346495"></a>

## APlayerController::InputMotion

Source/Runtime/Engine/Private/PlayerController.cpp, строка 2568 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool APlayerController::InputMotion(const FInputDeviceId DeviceId,const FVector & Tilt,const FVector & RotationRate,const FVector & Gravity,const FVector & Acceleration,const uint64 Timestamp)
```

AST · строки 2568–2578

```
2570 Объявляет — bool bResult = false;
2572 Если (PlayerInput && bEnableMotionControls)
2574   Записывает в bResult значение PlayerInput->InputMotion(DeviceId, Tilt, RotationRate, Gravity, Acceleration, Timestamp)
2577 Возвращает bResult
```

<a id="sym-1346496"></a>

## APlayerController::InputGesture

Source/Runtime/Engine/Private/PlayerController.cpp, строка 2580 · function

```
bool APlayerController::InputGesture(const FInputDeviceId DeviceId,EGestureEvent GestureType,EGesturePhase GesturePhase,const FVector2D & GestureDelta,bool bIsDirectionInvertedFromDevice,const uint64 Timestamp)
```

AST · строки 2580–2610

```
2582 Объявляет — bool bResult = false;
2584 Если (PlayerInput)
2586   Объявляет — FKey GestureKey;
2587   Выбор ветви — switch (GestureType)
2589     Ветка EGestureEvent::Pan
2589       Записывает в GestureKey значение EKeys::Gesture_Pan
2589       Выходит из ближайшего цикла или switch — break;
2590     Ветка EGestureEvent::Magnify
2590       Записывает в GestureKey значение EKeys::Gesture_Pinch
2590       Выходит из ближайшего цикла или switch — break;
2591     Ветка EGestureEvent::Rotate
2591       Записывает в GestureKey значение EKeys::Gesture_Rotate
2591       Выходит из ближайшего цикла или switch — break;
2592     Ветка EGestureEvent::Tap
2592       Записывает в GestureKey значение EKeys::Gesture_Tap
2592       Выходит из ближайшего цикла или switch — break;
2593     Ветка EGestureEvent::LongPress
2593       Записывает в GestureKey значение EKeys::Gesture_LongPress
2593       Выходит из ближайшего цикла или switch — break;
2594     Ветка EGestureEvent::Flick
2594       Записывает в GestureKey значение EKeys::Gesture_Flick
2594       Выходит из ближайшего цикла или switch — break;
2595     Ветка default
2595       Возвращает false
2598   Объявляет — EInputEvent InputEvent;
2599   Выбор ветви — switch (GesturePhase)
2601     Ветка EGesturePhase::Started
2601       Записывает в InputEvent значение IE_Pressed
2601       Выходит из ближайшего цикла или switch — break;
2602     Ветка EGesturePhase::Update
2602       Записывает в InputEvent значение IE_Repeat
2602       Выходит из ближайшего цикла или switch — break;
2603     Ветка EGesturePhase::Ended
2603       Записывает в InputEvent значение IE_Released
2603       Выходит из ближайшего цикла или switch — break;
2604     Ветка default
2604       Возвращает false
2606   Записывает в bResult значение PlayerInput->InputGesture(FInputKeyEventArgs(DeviceId, GestureKey, InputEvent, GestureDelta, Timestamp))
2609 Возвращает bResult
```

<a id="sym-1346497"></a>

## APlayerController::SetMotionControlsEnabled

Source/Runtime/Engine/Private/PlayerController.cpp, строка 2612 · function

```
void APlayerController::SetMotionControlsEnabled(bool bEnabled)
```

AST · строки 2612–2619

```
2614 Записывает в bEnableMotionControls значение bEnabled
2615 Если (bEnableMotionControls && !GetDefault<UInputSettings>()->bEnableMotionControls)
2617   Вызывает UE_LOGF(LogPlayerController, Warning, "Player bEnableMotionControls has been set to true, but motion controls are disabled in the input settings! See UInputSettings::bEnableMotionControls")
```

<a id="sym-1346498"></a>

## APlayerController::ShouldShowMouseCursor

Source/Runtime/Engine/Private/PlayerController.cpp, строка 2621 · function

```
bool APlayerController::ShouldShowMouseCursor() const
```

AST · строки 2621–2624

```
2623 Возвращает bShowMouseCursor
```

<a id="sym-1346499"></a>

## APlayerController::SetShowMouseCursor

Source/Runtime/Engine/Private/PlayerController.cpp, строка 2626 · function

```
void APlayerController::SetShowMouseCursor(bool bShow)
```

AST · строки 2626–2637

```
2628 Если (bShowMouseCursor != bShow)
2630   Вызывает UE_LOGF(LogViewport, Display, "Player bShowMouseCursor Changed, %ls -> %ls", bShowMouseCursor ? TEXT("True") : TEXT("False"), bShow ? TEXT("True") : TEXT("False") )
2635   Записывает в bShowMouseCursor значение bShow
```

<a id="sym-1346500"></a>

## APlayerController::GetMouseCursor

Source/Runtime/Engine/Private/PlayerController.cpp, строка 2639 · function

```
EMouseCursor::Type APlayerController::GetMouseCursor() const
```

AST · строки 2639–2647

```
2641 Если (ShouldShowMouseCursor())
2643   Возвращает CurrentMouseCursor
2646 Возвращает EMouseCursor::None
```

<a id="sym-1346501"></a>

## APlayerController::SetupInputComponent

Source/Runtime/Engine/Private/PlayerController.cpp, строка 2649 · function

```
void APlayerController::SetupInputComponent()
```

AST с фрагментами · строки 2649–2665

```
2652 Если (InputComponent == NULL)
2654   Записывает в InputComponent значение NewObject<UInputComponent>(this, UInputSettings::GetDefaultInputComponentClass(), TEXT("PC_InputComponent0"))
2655   Вызывает InputComponent->RegisterComponent()
2658 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
```

<a id="sym-1346502"></a>

## APlayerController::BuildInputStack

Source/Runtime/Engine/Private/PlayerController.cpp, строка 2668 · function

```
void APlayerController::BuildInputStack(TArray<UInputComponent * > & InputStack)
```

AST · строки 2668–2740

```
2671 Объявляет — APawn* ControlledPawn = GetPawnOrSpectator();
2672 Если (ControlledPawn)
2674   Если (ControlledPawn->InputEnabled())
2677     Если (ControlledPawn->InputComponent)
2679       Вызывает InputStack.Push(ControlledPawn->InputComponent)
2683     Перебор — for (UActorComponent* ActorComponent : ControlledPawn->GetComponents())
2685       Объявляет — UInputComponent* PawnInputComponent = Cast<UInputComponent>(ActorComponent);
2690       Если (PawnInputComponent && PawnInputComponent != ControlledPawn->InputComponent && !CurrentInputStack.Contains(PawnInputComponent))
2692         Вызывает InputStack.Push(PawnInputComponent)
2699 Перебор — for (ULevel* Level : GetWorld()->GetLevels())
2701   Объявляет — ALevelScriptActor* ScriptActor = Level->GetLevelScriptActor();
2702   Если (ScriptActor)
2704     Если (ScriptActor->InputEnabled() && ScriptActor->InputComponent)
2706       Вызывает InputStack.Push(ScriptActor->InputComponent)
2711 Если (InputEnabled())
2713   Вызывает InputStack.Push(InputComponent)
2717 Цикл — for (int32 Idx=0; Idx<CurrentInputStack.Num(); ++Idx)
2719   Объявляет — UInputComponent* IC = CurrentInputStack[Idx].Get();
2720   Если (IsValid(IC))
2722     Вызывает InputStack.Push(IC)
2724   Иначе
2726     Вызывает CurrentInputStack.RemoveAt(Idx--)
2733 Если (UE::Gameplay::CVars::bSortInputStackByPriority)
2735   Вызывает Algo::StableSort(InputStack, [](const UInputComponent* A, const UInputComponent* B) { return A->Priority < B->Priority; })
```

<a id="sym-1346503"></a>

## APlayerController::BuildInputStack::__anona059d7090302

Source/Runtime/Engine/Private/PlayerController.cpp, строка 2736 · function

```
APlayerController::BuildInputStack::__anona059d7090302(const UInputComponent* A, const UInputComponent* B)
```

Лямбда AST · строки 2736–2738

```
2735 Захват лямбды — []
2737 Возвращает A->Priority < B->Priority
```

<a id="sym-1346504"></a>

## APlayerController::ProcessPlayerInput

Source/Runtime/Engine/Private/PlayerController.cpp, строка 2742 · function

```
void APlayerController::ProcessPlayerInput(const float DeltaTime,const bool bGamePaused)
```

AST · строки 2742–2775

```
2744 Объявляет — static TArray<UInputComponent*> InputStack;
2746 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
2747   Вызывает LastUsedInputStack.Reset()
2751 Вызывает check(IsInGameThread() && !InputStack.Num())
2755 Вызывает SCOPE_CYCLE_COUNTER(STAT_PC_BuildInputStack)
2756 Вызывает BuildInputStack(InputStack)
2761 Вызывает SCOPE_CYCLE_COUNTER(STAT_PC_ProcessInputStack)
2762 Вызывает PlayerInput->ProcessInputStack(InputStack, DeltaTime, bGamePaused)
2765 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
2767   Перебор — for (const UInputComponent* IC : InputStack)
2769     Вызывает LastUsedInputStack.Add(IC)
2774 Вызывает InputStack.Reset()
```

<a id="sym-1346505"></a>

## APlayerController::PreProcessInput

Source/Runtime/Engine/Private/PlayerController.cpp, строка 2777 · function

```
void APlayerController::PreProcessInput(const float DeltaTime,const bool bGamePaused)
```

AST · строки 2777–2779

```
2778 Пустое тело функции.
```

<a id="sym-1346506"></a>

## APlayerController::PostProcessInput

Source/Runtime/Engine/Private/PlayerController.cpp, строка 2781 · function

```
void APlayerController::PostProcessInput(const float DeltaTime,const bool bGamePaused)
```

AST · строки 2781–2788

```
2783 Если ( IsLookInputIgnored() )
2786   Записывает в RotationInput значение FRotator::ZeroRotator
```

<a id="sym-1346507"></a>

## APlayerController::ResetIgnoreInputFlags

Source/Runtime/Engine/Private/PlayerController.cpp, строка 2790 · function

```
void APlayerController::ResetIgnoreInputFlags()
```

AST · строки 2790–2802

```
2793 Если (!bCinemaDisableInputMove)
2795   Записывает в IgnoreMoveInput значение GetDefault<APlayerController>()->IgnoreMoveInput
2798 Если (!bCinemaDisableInputLook)
2800   Записывает в IgnoreLookInput значение GetDefault<APlayerController>()->IgnoreLookInput
```

<a id="sym-1346508"></a>

## APlayerController::SetCinematicMode

Source/Runtime/Engine/Private/PlayerController.cpp, строка 2804 · function

```
void APlayerController::SetCinematicMode(bool bInCinematicMode,bool bAffectsMovement,bool bAffectsTurning)
```

AST · строки 2804–2816

```
2806 Если ( bAffectsMovement && (bInCinematicMode != bCinemaDisableInputMove) )
2808   Вызывает SetIgnoreMoveInput(bInCinematicMode)
2809   Записывает в bCinemaDisableInputMove значение bInCinematicMode
2811 Если ( bAffectsTurning && (bInCinematicMode != bCinemaDisableInputLook) )
2813   Вызывает SetIgnoreLookInput(bInCinematicMode)
2814   Записывает в bCinemaDisableInputLook значение bInCinematicMode
```

<a id="sym-1346509"></a>

## APlayerController::SetViewTargetWithBlend

Source/Runtime/Engine/Private/PlayerController.cpp, строка 2819 · function

```
void APlayerController::SetViewTargetWithBlend(AActor * NewViewTarget,float BlendTime,EViewTargetBlendFunction BlendFunc,float BlendExp,bool bLockOutgoing)
```

AST · строки 2819–2828

```
2821 Объявляет — FViewTargetTransitionParams TransitionParams;
2822 Записывает в TransitionParams.BlendTime значение BlendTime
2823 Записывает в TransitionParams.BlendFunction значение BlendFunc
2824 Записывает в TransitionParams.BlendExp значение BlendExp
2825 Записывает в TransitionParams.bLockOutgoing значение bLockOutgoing
2827 Вызывает SetViewTarget(NewViewTarget, TransitionParams)
```

<a id="sym-1346510"></a>

## APlayerController::ClientSetViewTarget_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 2832 · function

```
void APlayerController::ClientSetViewTarget_Implementation(AActor * A,FViewTargetTransitionParams TransitionParams)
```

AST · строки 2832–2848

```
2834 Если (PlayerCameraManager && !PlayerCameraManager->bClientSimulatingViewTarget)
2836   Если ( A == NULL )
2838     Вызывает ServerVerifyViewTarget()
2839     Завершает вызов без значения
2842   Если ( IsInState(NAME_Inactive) && A == this )
2844     Завершает вызов без значения
2846   Вызывает SetViewTarget(A, TransitionParams)
```

<a id="sym-1346511"></a>

## APlayerController::ServerVerifyViewTarget_Validate

Source/Runtime/Engine/Private/PlayerController.cpp, строка 2850 · function

```
bool APlayerController::ServerVerifyViewTarget_Validate()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2850–2853

```
2852 Возвращает true
```

<a id="sym-1346512"></a>

## APlayerController::ServerVerifyViewTarget_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 2855 · function

```
void APlayerController::ServerVerifyViewTarget_Implementation()
```

AST · строки 2855–2863

```
2857 Объявляет — AActor* TheViewTarget = GetViewTarget();
2858 Если ( TheViewTarget == this )
2860   Завершает вызов без значения
2862 Вызывает ClientSetViewTarget( TheViewTarget )
```

<a id="sym-1346513"></a>

## APlayerController::SpawnPlayerCameraManager

Source/Runtime/Engine/Private/PlayerController.cpp, строка 2867 · function

```
void APlayerController::SpawnPlayerCameraManager()
```

AST · строки 2867–2892

```
2871 Объявляет — FActorSpawnParameters SpawnInfo;
2872 Записывает в SpawnInfo.Owner значение this
2873 Записывает в SpawnInfo.Instigator значение GetInstigator()
2874 Обновляет SpawnInfo.ObjectFlags операцией |= с RF_Transient
2875 Если (PlayerCameraManagerClass != NULL)
2877   Записывает в PlayerCameraManager значение GetWorld()->SpawnActor<APlayerCameraManager>(PlayerCameraManagerClass, SpawnInfo)
2879 Иначе
2881   Записывает в PlayerCameraManager значение GetWorld()->SpawnActor<APlayerCameraManager>(SpawnInfo)
2884 Если (PlayerCameraManager != NULL)
2886   Вызывает PlayerCameraManager->InitializeFor(this)
2888 Иначе
2890   Вызывает UE_LOGF(LogPlayerController, Log, "Couldn't Spawn PlayerCameraManager for Player!!" )
```

<a id="sym-1346514"></a>

## APlayerController::GetAudioListenerPosition

Source/Runtime/Engine/Private/PlayerController.cpp, строка 2894 · function

```
void APlayerController::GetAudioListenerPosition(FVector & OutLocation,FVector & OutFrontDir,FVector & OutRightDir) const
```

AST · строки 2894–2923

```
2896 Объявляет — FVector ViewLocation;
2897 Объявляет — FRotator ViewRotation;
2899 Если (bOverrideAudioListener)
2901   Объявляет — USceneComponent* ListenerComponent = AudioListenerComponent.Get();
2902   Если (ListenerComponent != nullptr)
2904     Записывает в ViewRotation значение ListenerComponent->GetComponentRotation() + AudioListenerRotationOverride
2905     Записывает в ViewLocation значение ListenerComponent->GetComponentLocation() + ViewRotation.RotateVector(AudioListenerLocationOverride)
2907   Иначе
2909     Записывает в ViewLocation значение AudioListenerLocationOverride
2910     Записывает в ViewRotation значение AudioListenerRotationOverride
2913 Иначе
2915   Вызывает GetPlayerViewPoint(ViewLocation, ViewRotation)
2918 Объявляет — const FRotationTranslationMatrix ViewRotationMatrix(ViewRotation, ViewLocation);
2920 Записывает в OutLocation значение ViewLocation
2921 Записывает в OutFrontDir значение ViewRotationMatrix.GetUnitAxis( EAxis::X )
2922 Записывает в OutRightDir значение ViewRotationMatrix.GetUnitAxis( EAxis::Y )
```

<a id="sym-1346515"></a>

## APlayerController::GetAudioListenerAttenuationOverridePosition

Source/Runtime/Engine/Private/PlayerController.cpp, строка 2925 · function

```
bool APlayerController::GetAudioListenerAttenuationOverridePosition(FVector & OutLocation) const
```

AST · строки 2925–2941

```
2927 Если (bOverrideAudioAttenuationListener)
2929   Объявляет — USceneComponent* ListenerComponent = AudioListenerAttenuationComponent.Get();
2930   Если (ListenerComponent)
2932     Записывает в OutLocation значение ListenerComponent->GetComponentLocation() + AudioListenerAttenuationOverride
2934   Иначе
2936     Записывает в OutLocation значение AudioListenerAttenuationOverride
2938   Возвращает true
2940 Возвращает false
```

<a id="sym-1346516"></a>

## APlayerController::SetAudioListenerOverride

Source/Runtime/Engine/Private/PlayerController.cpp, строка 2944 · function

```
void APlayerController::SetAudioListenerOverride(USceneComponent * AttachedComponent,FVector Location,FRotator Rotation)
```

AST · строки 2944–2950

```
2946 Записывает в bOverrideAudioListener значение true
2947 Записывает в AudioListenerComponent значение AttachedComponent
2948 Записывает в AudioListenerLocationOverride значение Location
2949 Записывает в AudioListenerRotationOverride значение Rotation
```

<a id="sym-1346517"></a>

## APlayerController::ClearAudioListenerOverride

Source/Runtime/Engine/Private/PlayerController.cpp, строка 2952 · function

```
void APlayerController::ClearAudioListenerOverride()
```

AST · строки 2952–2956

```
2954 Записывает в bOverrideAudioListener значение false
2955 Записывает в AudioListenerComponent значение nullptr
```

<a id="sym-1346518"></a>

## APlayerController::SetAudioListenerAttenuationOverride

Source/Runtime/Engine/Private/PlayerController.cpp, строка 2958 · function

```
void APlayerController::SetAudioListenerAttenuationOverride(USceneComponent * AttachToComponent,FVector AttenuationLocationOverride)
```

AST · строки 2958–2963

```
2960 Записывает в bOverrideAudioAttenuationListener значение true
2961 Записывает в AudioListenerAttenuationComponent значение AttachToComponent
2962 Записывает в AudioListenerAttenuationOverride значение AttenuationLocationOverride
```

<a id="sym-1346519"></a>

## APlayerController::ClearAudioListenerAttenuationOverride

Source/Runtime/Engine/Private/PlayerController.cpp, строка 2965 · function

```
void APlayerController::ClearAudioListenerAttenuationOverride()
```

AST · строки 2965–2969

```
2967 Записывает в bOverrideAudioAttenuationListener значение false
2968 Записывает в AudioListenerAttenuationComponent значение nullptr
```

<a id="sym-1346520"></a>

## APlayerController::ServerCheckClientPossession_Validate

Source/Runtime/Engine/Private/PlayerController.cpp, строка 2973 · function

```
bool APlayerController::ServerCheckClientPossession_Validate()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2973–2976

```
2975 Возвращает true
```

<a id="sym-1346521"></a>

## APlayerController::ServerCheckClientPossession_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 2978 · function

```
void APlayerController::ServerCheckClientPossession_Implementation()
```

AST · строки 2978–2986

```
2980 Если (AcknowledgedPawn != GetPawn())
2983   Записывает в LastRetryPlayerTime значение ForceRetryClientRestartTime
2984   Вызывает SafeRetryClientRestart()
```

<a id="sym-1346522"></a>

## APlayerController::ServerCheckClientPossessionReliable_Validate

Source/Runtime/Engine/Private/PlayerController.cpp, строка 2988 · function

```
bool APlayerController::ServerCheckClientPossessionReliable_Validate()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2988–2991

```
2990 Возвращает true
```

<a id="sym-1346523"></a>

## APlayerController::ServerCheckClientPossessionReliable_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 2993 · function

```
void APlayerController::ServerCheckClientPossessionReliable_Implementation()
```

Передаёт управление ServerCheckClientPossession_Implementation без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2993–2996

```
2995 Вызывает ServerCheckClientPossession_Implementation()
```

<a id="sym-1346524"></a>

## APlayerController::SafeServerCheckClientPossession

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3000 · function

```
void APlayerController::SafeServerCheckClientPossession()
```

AST · строки 3000–3011

```
3002 Если (GetPawn() && AcknowledgedPawn != GetPawn())
3004   Объявляет — UWorld* World = GetWorld();
3005   Если (World->TimeSince(LastRetryPlayerTime) > RetryServerAcknowledgeThrottleTime)
3007     Вызывает ServerCheckClientPossession()
3008     Записывает в LastRetryPlayerTime значение World->TimeSeconds
```

<a id="sym-1346525"></a>

## APlayerController::SafeServerUpdateSpectatorState

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3013 · function

```
void APlayerController::SafeServerUpdateSpectatorState()
```

AST · строки 3013–3024

```
3015 Если (IsInState(NAME_Spectating))
3017   Объявляет — UWorld* World = GetWorld();
3018   Если (World->TimeSince(LastSpectatorStateSynchTime) > RetryServerCheckSpectatorThrottleTime)
3020     Вызывает ServerSetSpectatorLocation(GetFocalLocation(), GetControlRotation())
3021     Записывает в LastSpectatorStateSynchTime значение World->TimeSeconds
```

<a id="sym-1346526"></a>

## APlayerController::ServerSetSpectatorLocation_Validate

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3028 · function

```
bool APlayerController::ServerSetSpectatorLocation_Validate(FVector NewLoc,FRotator NewRot)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3028–3031

```
3030 Возвращает true
```

<a id="sym-1346527"></a>

## APlayerController::ServerSetSpectatorLocation_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3033 · function

```
void APlayerController::ServerSetSpectatorLocation_Implementation(FVector NewLoc,FRotator NewRot)
```

AST · строки 3033–3061

```
3035 Объявляет — UWorld* World = GetWorld();
3036 Если ( IsInState(NAME_Spectating) )
3038   Записывает в LastSpectatorSyncLocation значение NewLoc
3039   Записывает в LastSpectatorSyncRotation значение NewRot
3040   Если ( World->TimeSeconds - LastSpectatorStateSynchTime > 2.f )
3042     Вызывает ClientGotoState(GetStateName())
3043     Записывает в LastSpectatorStateSynchTime значение World->TimeSeconds
3047 Иначе
3047   Если (World->TimeSeconds != LastSpectatorStateSynchTime)
3049     Если (AcknowledgedPawn != GetPawn())
3051       Вызывает SafeRetryClientRestart()
3053     Иначе
3055       Вызывает ClientGotoState(GetStateName())
3056       Вызывает ClientSetViewTarget(GetViewTarget())
3059     Записывает в LastSpectatorStateSynchTime значение World->TimeSeconds
```

<a id="sym-1346528"></a>

## APlayerController::ServerSetSpectatorWaiting_Validate

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3063 · function

```
bool APlayerController::ServerSetSpectatorWaiting_Validate(bool bWaiting)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3063–3066

```
3065 Возвращает true
```

<a id="sym-1346529"></a>

## APlayerController::ServerSetSpectatorWaiting_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3068 · function

```
void APlayerController::ServerSetSpectatorWaiting_Implementation(bool bWaiting)
```

AST · строки 3068–3074

```
3070 Если (IsInState(NAME_Spectating))
3072   Записывает в bPlayerIsWaiting значение true
```

<a id="sym-1346530"></a>

## APlayerController::ClientSetSpectatorWaiting_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3076 · function

```
void APlayerController::ClientSetSpectatorWaiting_Implementation(bool bWaiting)
```

AST · строки 3076–3082

```
3078 Если (IsInState(NAME_Spectating))
3080   Записывает в bPlayerIsWaiting значение true
```

<a id="sym-1346531"></a>

## APlayerController::GetDeprecatedInputYawScale

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3084 · function

```
float APlayerController::GetDeprecatedInputYawScale() const
```

AST · строки 3084–3095

```
3086 Если (GetDefault<UInputSettings>()->bEnableLegacyInputScales)
3088   Возвращает InputYawScale_DEPRECATED
3090 Иначе
3092   Вызывает UE_LOGF(LogPlayerController, Warning, "Attempting to access legacy input scales without the setting enabled! See UInputSettings::bEnableLegacyInputScales.")
3093   Возвращает 1.0f
```

<a id="sym-1346532"></a>

## APlayerController::GetDeprecatedInputPitchScale

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3097 · function

```
float APlayerController::GetDeprecatedInputPitchScale() const
```

AST · строки 3097–3108

```
3099 Если (GetDefault<UInputSettings>()->bEnableLegacyInputScales)
3101   Возвращает InputPitchScale_DEPRECATED
3103 Иначе
3105   Вызывает UE_LOGF(LogPlayerController, Warning, "Attempting to access legacy input scales without the setting enabled! See UInputSettings::bEnableLegacyInputScales.")
3106   Возвращает 1.0f
```

<a id="sym-1346533"></a>

## APlayerController::GetDeprecatedInputRollScale

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3110 · function

```
float APlayerController::GetDeprecatedInputRollScale() const
```

AST · строки 3110–3121

```
3112 Если (GetDefault<UInputSettings>()->bEnableLegacyInputScales)
3114   Возвращает InputRollScale_DEPRECATED
3116 Иначе
3118   Вызывает UE_LOGF(LogPlayerController, Warning, "Attempting to access legacy input scales without the setting enabled! See UInputSettings::bEnableLegacyInputScales.")
3119   Возвращает 1.0f
```

<a id="sym-1346534"></a>

## APlayerController::SetDeprecatedInputYawScale

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3123 · function

```
void APlayerController::SetDeprecatedInputYawScale(float NewValue)
```

AST · строки 3123–3133

```
3125 Если (GetDefault<UInputSettings>()->bEnableLegacyInputScales)
3127   Записывает в InputYawScale_DEPRECATED значение NewValue
3129 Иначе
3131   Вызывает UE_LOGF(LogPlayerController, Warning, "Attempting to access legacy input scales without the setting enabled! See UInputSettings::bEnableLegacyInputScales.")
```

<a id="sym-1346535"></a>

## APlayerController::SetDeprecatedInputPitchScale

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3135 · function

```
void APlayerController::SetDeprecatedInputPitchScale(float NewValue)
```

AST · строки 3135–3145

```
3137 Если (GetDefault<UInputSettings>()->bEnableLegacyInputScales)
3139   Записывает в InputPitchScale_DEPRECATED значение NewValue
3141 Иначе
3143   Вызывает UE_LOGF(LogPlayerController, Warning, "Attempting to access legacy input scales without the setting enabled! See UInputSettings::bEnableLegacyInputScales.")
```

<a id="sym-1346536"></a>

## APlayerController::SetDeprecatedInputRollScale

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3147 · function

```
void APlayerController::SetDeprecatedInputRollScale(float NewValue)
```

AST · строки 3147–3157

```
3149 Если (GetDefault<UInputSettings>()->bEnableLegacyInputScales)
3151   Записывает в InputRollScale_DEPRECATED значение NewValue
3153 Иначе
3155   Вызывает UE_LOGF(LogPlayerController, Warning, "Attempting to access legacy input scales without the setting enabled! See UInputSettings::bEnableLegacyInputScales.")
```

<a id="sym-1346537"></a>

## APlayerController::ServerViewNextPlayer_Validate

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3159 · function

```
bool APlayerController::ServerViewNextPlayer_Validate()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3159–3162

```
3161 Возвращает true
```

<a id="sym-1346538"></a>

## APlayerController::ServerViewNextPlayer_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3164 · function

```
void APlayerController::ServerViewNextPlayer_Implementation()
```

AST · строки 3164–3170

```
3166 Если (IsInState(NAME_Spectating))
3168   Вызывает ViewAPlayer(+1)
```

<a id="sym-1346539"></a>

## APlayerController::ServerViewPrevPlayer_Validate

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3172 · function

```
bool APlayerController::ServerViewPrevPlayer_Validate()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3172–3175

```
3174 Возвращает true
```

<a id="sym-1346540"></a>

## APlayerController::ServerViewPrevPlayer_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3177 · function

```
void APlayerController::ServerViewPrevPlayer_Implementation()
```

AST · строки 3177–3183

```
3179 Если (IsInState(NAME_Spectating))
3181   Вызывает ViewAPlayer(-1)
```

<a id="sym-1346541"></a>

## APlayerController::GetNextViewablePlayer

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3187 · function

```
APlayerState * APlayerController::GetNextViewablePlayer(int32 dir)
```

AST · строки 3187–3232

```
3189 Объявляет — UWorld* World = GetWorld();
3190 Объявляет — AGameModeBase* GameMode = World->GetAuthGameMode();
3191 Объявляет — AGameStateBase* GameState = World->GetGameState();
3194 Если (!GameState || !GameMode)
3196   Возвращает nullptr
3199 Объявляет — APlayerState* NextPlayerState = (PlayerCameraManager ? PlayerCameraManager->ViewTarget.GetPlayerState() : nullptr);
3203 Объявляет — int32 NextIndex = (NextPlayerState ? GameState->PlayerArray.Find(NextPlayerState) : GameState->PlayerArray.Find(PlayerState));
3206 Если (!GameState->PlayerArray.IsValidIndex(NextIndex))
3208   Возвращает nullptr
3212 Цикл — for (int32 i = 0; i < GameState->PlayerArray.Num(); ++i)
3214   Записывает в NextIndex значение ((NextIndex == 0) && (dir < 0)) ? (GameState->PlayerArray.Num() - 1) : ((NextIndex == (GameState->PlayerArray.Num() - 1)) && (dir > 0)) ? 0 : NextIndex += dir
3215   Записывает в NextPlayerState значение GameState->PlayerArray[NextIndex]
3218   Если (NextPlayerState != PlayerState)
3220     Объявляет — AController* NextController = Cast<AController>(NextPlayerState->GetOwner());
3223     Если (NextController && NextController->GetPawn() && GameMode->CanSpectate(this, NextPlayerState))
3225       Выходит из ближайшего цикла или switch — break;
3231 Возвращает NextPlayerState
```

<a id="sym-1346542"></a>

## APlayerController::ViewAPlayer

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3234 · function

```
void APlayerController::ViewAPlayer(int32 dir)
```

AST · строки 3234–3242

```
3236 Объявляет — APlayerState* const NextPlayerState = GetNextViewablePlayer(dir);
3238 Если ( NextPlayerState != nullptr )
3240   Вызывает SetViewTarget(NextPlayerState)
```

<a id="sym-1346543"></a>

## APlayerController::ServerViewSelf_Validate

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3246 · function

```
bool APlayerController::ServerViewSelf_Validate(FViewTargetTransitionParams TransitionParams)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3246–3249

```
3248 Возвращает true
```

<a id="sym-1346544"></a>

## APlayerController::ServerViewSelf_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3251 · function

```
void APlayerController::ServerViewSelf_Implementation(FViewTargetTransitionParams TransitionParams)
```

AST · строки 3251–3259

```
3253 Если (IsInState(NAME_Spectating))
3255   Вызывает ResetCameraMode()
3256   Вызывает SetViewTarget( this, TransitionParams )
3257   Вызывает ClientSetViewTarget( this, TransitionParams )
```

<a id="sym-1346545"></a>

## APlayerController::StartFire

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3263 · function

```
void APlayerController::StartFire(uint8 FireModeNum)
```

AST · строки 3263–3277

```
3265 Если ( ((IsInState(NAME_Spectating) && bPlayerIsWaiting) || IsInState(NAME_Inactive)) && !IsFrozen() )
3267   Вызывает ServerRestartPlayer()
3269 Иначе
3269   Если ( IsInState(NAME_Spectating) )
3271     Вызывает ServerViewNextPlayer()
3273   Иначе
3273     Если ( GetPawn() && !bCinematicMode && !GetWorld()->bPlayersOnly )
3275       Вызывает GetPawn()->PawnStartFire( FireModeNum )
```

<a id="sym-1346546"></a>

## APlayerController::NotifyServerReceivedClientData

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3279 · function

```
bool APlayerController::NotifyServerReceivedClientData(APawn * InPawn,float TimeStamp)
```

AST · строки 3279–3293

```
3281 Если (GetPawn() != InPawn || (GetNetMode() == NM_Client))
3283   Возвращает false
3286 Если (AcknowledgedPawn != GetPawn())
3288   Вызывает SafeRetryClientRestart()
3289   Возвращает false
3292 Возвращает true
```

<a id="sym-1346547"></a>

## APlayerController::ServerRestartPlayer_Validate

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3297 · function

```
bool APlayerController::ServerRestartPlayer_Validate()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3297–3300

```
3299 Возвращает true
```

<a id="sym-1346548"></a>

## APlayerController::ServerRestartPlayer_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3302 · function

```
void APlayerController::ServerRestartPlayer_Implementation()
```

AST · строки 3302–3339

```
3304 Вызывает UE_LOG(LogPlayerController, Verbose, TEXT("SERVER RESTART PLAYER"))
3305 Если ( GetNetMode() == NM_Client )
3307   Завершает вызов без значения
3310 Если ( IsInState(NAME_Inactive) || (IsInState(NAME_Spectating) && bPlayerIsWaiting) )
3312   Объявляет — AGameModeBase* const GameMode = GetWorld()->GetAuthGameMode();
3316   Если (!IsValid(GameMode))
3318     Вызывает UE_LOGF(LogPlayerController, Warning, "[APlayerController::ServerRestartPlayer_Implementation] Player Controller '%ls' requested restart but the game mode is null! Nothing will happen.", *GetNameSafe(this))
3319     Завершает вызов без значения
3322   Если ( !GameMode->PlayerCanRestart(this) )
3324     Завершает вызов без значения
3328   Если ( GetPawn() != NULL )
3330     Вызывает UnPossess()
3333   Вызывает GameMode->RestartPlayer(this)
3335 Иначе
3335   Если ( GetPawn() != NULL )
3337     Вызывает ClientRetryClientRestart(GetPawn())
```

<a id="sym-1346549"></a>

## APlayerController::CanRestartPlayer

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3343 · function

```
bool APlayerController::CanRestartPlayer()
```

AST · строки 3343–3346

```
3345 Возвращает PlayerState && !PlayerState->IsOnlyASpectator() && HasClientLoadedCurrentWorld() && PendingSwapConnection == NULL
```

<a id="sym-1346550"></a>

## APlayerController::ClientIgnoreMoveInput_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3350 · function

```
void APlayerController::ClientIgnoreMoveInput_Implementation(bool bIgnore)
```

Передаёт управление SetIgnoreMoveInput с аргументами bIgnore. Сам вызов записан как отдельная инструкция.

AST · строки 3350–3353

```
3352 Вызывает SetIgnoreMoveInput(bIgnore)
```

<a id="sym-1346551"></a>

## APlayerController::ClientIgnoreLookInput_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3355 · function

```
void APlayerController::ClientIgnoreLookInput_Implementation(bool bIgnore)
```

Передаёт управление SetIgnoreLookInput с аргументами bIgnore. Сам вызов записан как отдельная инструкция.

AST · строки 3355–3358

```
3357 Вызывает SetIgnoreLookInput(bIgnore)
```

<a id="sym-1346552"></a>

## APlayerController::DisplayDebug

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3362 · function

```
void APlayerController::DisplayDebug(class UCanvas * Canvas,const FDebugDisplayInfo & DebugDisplay,float & YL,float & YPos)
```

AST · строки 3362–3473

```
3364 Вызывает Super::DisplayDebug(Canvas, DebugDisplay, YL, YPos)
3366 Объявляет — FDisplayDebugManager& DisplayDebugManager = Canvas->DisplayDebugManager;
3367 Вызывает DisplayDebugManager.SetDrawColor(FColor(255, 255, 0))
3368 Вызывает DisplayDebugManager.DrawString(FString::Printf(TEXT("STATE %s"), *GetStateName().ToString()))
3370 Если (DebugDisplay.IsDisplayOn(NAME_Camera))
3372   Если (PlayerCameraManager != nullptr)
3374     Вызывает DisplayDebugManager.DrawString(FString("<<<< CAMERA >>>>"))
3375     Вызывает PlayerCameraManager->DisplayDebug(Canvas, DebugDisplay, YL, YPos)
3377   Иначе
3379     Вызывает DisplayDebugManager.SetDrawColor(FColor::Red)
3380     Вызывает DisplayDebugManager.DrawString(FString("<<<< NO CAMERA >>>>"))
3383 Если ( DebugDisplay.IsDisplayOn(NAME_Input) )
3385   Объявляет — TArray<UInputComponent*> InputStack;
3386   Вызывает BuildInputStack(InputStack)
3388   Вызывает DisplayDebugManager.SetDrawColor(FColor::White)
3389   Вызывает DisplayDebugManager.DrawString(FString("<<<< INPUT STACK >>>"))
3391   Цикл — for(int32 i=InputStack.Num() - 1; i >= 0; --i)
3393     Объявляет — AActor* InputComponentOwner = InputStack[i]->GetOwner();
3394     Вызывает DisplayDebugManager.SetDrawColor(FColor::White)
3395     Если (InputComponentOwner)
3397       Вызывает DisplayDebugManager.DrawString(FString::Printf(TEXT(" %s.%s"), *InputComponentOwner->GetName(), *InputStack[i]->GetName()))
3399     Иначе
3401       Вызывает DisplayDebugManager.DrawString(FString::Printf(TEXT(" %s"), *InputStack[i]->GetName()))
3405   Если (PlayerInput)
3407     Вызывает PlayerInput->DisplayDebug(Canvas, DebugDisplay, YL, YPos)
3409   Иначе
3411     Вызывает DisplayDebugManager.SetDrawColor(FColor::Red)
3412     Вызывает DisplayDebugManager.DrawString(FString("NO INPUT"))
3415 Если ( DebugDisplay.IsDisplayOn("ForceFeedback"))
3417   Вызывает DisplayDebugManager.SetDrawColor(FColor::White)
3418   Вызывает DisplayDebugManager.DrawString(FString::Printf(TEXT("Force Feedback - Enabled: %s LL: %.2f LS: %.2f RL: %.2f RS: %.2f"), (bForceFeedbackEnabled ? TEXT("true") : TEXT("false")), ForceFeedbackValues.LeftLarge, ForceFeedbackValues.LeftSmall, ForceFeedbackValues.RightLarge, ForceFeedbackValues.RightSmall))
3419   Вызывает DisplayDebugManager.DrawString(FString::Printf(TEXT("Pawn: %s"), this->AcknowledgedPawn ? *this->AcknowledgedPawn->GetFName().ToString() : TEXT("none")))
3421   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
3422     Вызывает DisplayDebugManager.DrawString(TEXT("-------------Last Played Force Feedback--------------"))
3423     Вызывает DisplayDebugManager.DrawString(TEXT("Name Tag Duration IsLooping StartTime"))
3424     Объявляет — const float CurrentTime = GetWorld()->GetTimeSeconds();
3425     Цикл — for (int32 i = ForceFeedbackEffectHistoryEntries.Num() - 1; i >= 0; --i)
3427       Если (CurrentTime > ForceFeedbackEffectHistoryEntries[i].TimeShown + 5.0f)
3429         Вызывает ForceFeedbackEffectHistoryEntries.RemoveAtSwap(i, EAllowShrinking::No)
3431       Иначе
3433         Объявляет — const FActiveForceFeedbackEffect& LastActiveEffect = ForceFeedbackEffectHistoryEntries[i].LastActiveForceFeedbackEffect;
3434         Объявляет — const FString HistoryEntry = FString::Printf(TEXT("%s %s %f %s %f"), *LastActiveEffect.ForceFeedbackEffect->GetFName().ToString(), *LastActiveEffect.Parameters.Tag.ToString(), LastActiveEffect.ForceFeedbackEffect->GetDuration(), (LastActiveEffect.Parameters.bLooping ? TEXT("true") : TEXT("false")), ForceFeedbackEffectHistoryEntries[i].TimeShown);
3440         Вызывает DisplayDebugManager.DrawString(HistoryEntry)
3443     Вызывает DisplayDebugManager.DrawString(TEXT("-----------------------------------------------------"))
3445     Вызывает DisplayDebugManager.DrawString(TEXT("----------Current Playing Force Feedback-------------"))
3446     Вызывает DisplayDebugManager.DrawString(TEXT("Name Tag/Component Distance Duration IsLooping PlayTime"))
3447     Цикл — for (int32 Index = ActiveForceFeedbackEffects.Num() - 1; Index >= 0; --Index)
3449       Объявляет — const FActiveForceFeedbackEffect& ActiveEffect = ActiveForceFeedbackEffects[Index];
3450       Объявляет — FForceFeedbackValues ActiveValues;
3451       Вызывает ActiveEffect.GetValues(ActiveValues)
3452       Если (ActiveValues.LeftLarge > 0.f || ActiveValues.LeftSmall > 0.f || ActiveValues.RightLarge > 0.f || ActiveValues.RightSmall > 0.f)
3454         Объявляет — const FString ActiveEntry = FString::Printf(TEXT("%s %s N/A %.2f %s %.2f - LL: %.2f LS: %.2f RL: %.2f RS: %.2f"), *ActiveEffect.ForceFeedbackEffect->GetFName().ToString(), *ActiveEffect.Parameters.Tag.ToString(), ActiveEffect.ForceFeedbackEffect->GetDuration(), (ActiveEffect.Parameters.bLooping ? TEXT("true") : TEXT("false")), ActiveEffect.PlayTime, ActiveValues.LeftLarge, ActiveValues.LeftSmall, ActiveValues.RightLarge, ActiveValues.RightSmall);
3461         Вызывает DisplayDebugManager.DrawString(ActiveEntry)
3464     Если (FForceFeedbackManager* FFM = FForceFeedbackManager::Get(GetWorld()))
3466       Вызывает FFM->DrawDebug(GetFocalLocation(), DisplayDebugManager, GetPlatformUserId())
3468     Вызывает DisplayDebugManager.DrawString(TEXT("-----------------------------------------------------"))
3472 Записывает в YPos значение DisplayDebugManager.GetYPos()
```

<a id="sym-1346553"></a>

## APlayerController::SetCinematicMode

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3475 · function

```
void APlayerController::SetCinematicMode(bool bInCinematicMode,bool bHidePlayer,bool bAffectsHUD,bool bAffectsMovement,bool bAffectsTurning)
```

AST · строки 3475–3500

```
3477 Записывает в bCinematicMode значение bInCinematicMode
3478 Записывает в bHidePawnInCinematicMode значение bCinematicMode && bHidePlayer
3481 Если (GetPawn() != NULL)
3484   Если (bCinematicMode && bHidePawnInCinematicMode)
3486     Вызывает GetPawn()->SetActorHiddenInGame(true)
3489   Иначе
3489     Если (!bCinematicMode)
3491       Вызывает GetPawn()->SetActorHiddenInGame(false)
3496 Вызывает SetCinematicMode(bCinematicMode, bAffectsMovement, bAffectsTurning)
3499 Вызывает ClientSetCinematicMode(bCinematicMode, bAffectsMovement, bAffectsTurning, bAffectsHUD)
```

<a id="sym-1346554"></a>

## APlayerController::ClientSetCinematicMode_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3504 · function

```
void APlayerController::ClientSetCinematicMode_Implementation(bool bInCinematicMode,bool bAffectsMovement,bool bAffectsTurning,bool bAffectsHUD)
```

AST · строки 3504–3521

```
3506 Записывает в bCinematicMode значение bInCinematicMode
3509 Если (MyHUD && bAffectsHUD)
3511   Записывает в MyHUD->bShowHUD значение !bCinematicMode
3512   Объявляет — ULocalPlayer* LocPlayer = Cast<ULocalPlayer>(Player);
3513   Если (VirtualJoystick.IsValid())
3515     Вызывает VirtualJoystick->SetJoystickVisibility(MyHUD->bShowHUD, true)
3520 Вызывает SetCinematicMode(bCinematicMode, bAffectsMovement, bAffectsTurning)
```

<a id="sym-1346555"></a>

## APlayerController::ClientForceGarbageCollection_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3523 · function

```
void APlayerController::ClientForceGarbageCollection_Implementation()
```

Передаёт управление GEngine->ForceGarbageCollection без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3523–3526

```
3525 Вызывает GEngine->ForceGarbageCollection()
```

<a id="sym-1346556"></a>

## APlayerController::LevelStreamingStatusChanged

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3530 · function

```
void APlayerController::LevelStreamingStatusChanged(ULevelStreaming * LevelObject,bool bNewShouldBeLoaded,bool bNewShouldBeVisible,bool bNewShouldBlockOnLoad,int32 LODIndex)
```

AST · строки 3530–3534

```
3532 Объявляет — const bool bNewShouldBlockOnUnload = false;
3533 Вызывает LevelStreamingStatusChanged(LevelObject, bNewShouldBeLoaded, bNewShouldBeVisible, bNewShouldBlockOnLoad, bNewShouldBlockOnUnload, LODIndex)
```

<a id="sym-1346557"></a>

## APlayerController::LevelStreamingStatusChanged

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3536 · function

```
void APlayerController::LevelStreamingStatusChanged(ULevelStreaming * LevelObject,bool bNewShouldBeLoaded,bool bNewShouldBeVisible,bool bNewShouldBlockOnLoad,bool bNewShouldBlockOnUnload,int32 LODIndex)
```

AST · строки 3536–3552

```
3538 Объявляет — FNetLevelVisibilityTransactionId TransactionId;
3539 Если (GetNetMode() == NM_Client)
3541   Вызывает TransactionId.SetIsClientInstigator(true)
3543 Иначе
3543   Если (NetConnection)
3546     Объявляет — const FName PackageName = NetworkRemapPath(LevelObject->GetWorldAssetPackageFName(), true);
3548     Записывает в TransactionId значение NetConnection->UpdateLevelStreamStatusChangedTransactionId(LevelObject, PackageName, bNewShouldBeVisible)
3551 Вызывает ClientUpdateLevelStreamingStatus(NetworkRemapPath(LevelObject->GetWorldAssetPackageFName(), false), bNewShouldBeLoaded, bNewShouldBeVisible, bNewShouldBlockOnLoad, LODIndex, TransactionId, bNewShouldBlockOnUnload)
```

<a id="sym-1346558"></a>

## APlayerController::ClientPrepareMapChange_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3556 · function

```
void APlayerController::ClientPrepareMapChange_Implementation(FName LevelName,bool bFirst,bool bLast)
```

AST · строки 3556–3580

```
3559 Если (GetGameInstance() == nullptr)
3561   Завершает вызов без значения
3564 Объявляет — APlayerController* PlayerController = GetGameInstance()->GetFirstLocalPlayerController();
3565 Если ( PlayerController != this )
3567   Завершает вызов без значения
3570 Если (bFirst)
3572   Вызывает PendingMapChangeLevelNames.Empty()
3573   Вызывает GetWorldTimerManager().ClearTimer(TimerHandle_DelayedPrepareMapChange)
3575 Вызывает PendingMapChangeLevelNames.Add(LevelName)
3576 Если (bLast)
3578   Вызывает DelayedPrepareMapChange()
```

<a id="sym-1346559"></a>

## APlayerController::DelayedPrepareMapChange

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3584 · function

```
void APlayerController::DelayedPrepareMapChange()
```

AST · строки 3584–3596

```
3586 Объявляет — UWorld* World = GetWorld();
3587 Если (World->IsPreparingMapChange())
3590   Вызывает GetWorldTimerManager().SetTimer(TimerHandle_DelayedPrepareMapChange, this, &APlayerController::DelayedPrepareMapChange, 0.01f )
3592 Иначе
3594   Вызывает World->PrepareMapChange(PendingMapChangeLevelNames)
```

<a id="sym-1346560"></a>

## APlayerController::ClientCommitMapChange_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3600 · function

```
void APlayerController::ClientCommitMapChange_Implementation()
```

AST · строки 3600–3621

```
3602 Если (GetWorldTimerManager().IsTimerActive(TimerHandle_DelayedPrepareMapChange))
3604   Вызывает GetWorldTimerManager().SetTimer(TimerHandle_ClientCommitMapChange, this, &APlayerController::ClientCommitMapChange, 0.01f)
3606 Иначе
3608   Если (bAutoManageActiveCameraTarget)
3610     Если (GetPawnOrSpectator() != NULL)
3612       Вызывает AutoManageActiveCameraTarget(GetPawnOrSpectator())
3614     Иначе
3616       Вызывает AutoManageActiveCameraTarget(this)
3619   Вызывает GetWorld()->CommitMapChange()
```

<a id="sym-1346561"></a>

## APlayerController::ClientCancelPendingMapChange_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3623 · function

```
void APlayerController::ClientCancelPendingMapChange_Implementation()
```

AST · строки 3623–3626

```
3625 Вызывает GetWorld()->CancelPendingMapChange()
```

<a id="sym-1346562"></a>

## APlayerController::ClientSetBlockOnAsyncLoading_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3628 · function

```
void APlayerController::ClientSetBlockOnAsyncLoading_Implementation()
```

AST · строки 3628–3631

```
3630 Записывает в GetWorld()->bRequestedBlockOnAsyncLoading значение true
```

<a id="sym-1346563"></a>

## APlayerController::GetSeamlessTravelActorList

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3635 · function

```
void APlayerController::GetSeamlessTravelActorList(bool bToEntry,TArray<AActor * > & ActorList)
```

AST · строки 3635–3644

```
3637 Если (MyHUD != NULL)
3639   Вызывает ActorList.Add(MyHUD)
3643 Вызывает ActorList.Add(PlayerCameraManager)
```

<a id="sym-1346564"></a>

## APlayerController::SeamlessTravelTo

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3647 · function

```
void APlayerController::SeamlessTravelTo(APlayerController * NewPC)
```

Передаёт управление CleanUpAudioComponents без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3647–3650

```
3649 Вызывает CleanUpAudioComponents()
```

<a id="sym-1346565"></a>

## APlayerController::SeamlessTravelFrom

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3652 · function

```
void APlayerController::SeamlessTravelFrom(APlayerController * OldPC)
```

AST · строки 3652–3668

```
3655 Если (OldPC->PlayerState)
3657   Вызывает OldPC->PlayerState->Reset()
3658   Вызывает OldPC->PlayerState->SeamlessTravelTo(PlayerState)
3661   Вызывает OldPC->PlayerState->Destroy()
3662   Вызывает OldPC->SetPlayerState(NULL)
3666 Записывает в SeamlessTravelCount значение OldPC->SeamlessTravelCount
3667 Записывает в LastCompletedSeamlessTravelCount значение OldPC->LastCompletedSeamlessTravelCount
```

<a id="sym-1346566"></a>

## APlayerController::PostSeamlessTravel

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3670 · function

```
void APlayerController::PostSeamlessTravel()
```

AST · строки 3670–3682

```
3673 Записывает в LastCompletedSeamlessTravelCount значение SeamlessTravelCount
3675 Вызывает CleanUpAudioComponents()
3677 Если (PlayerCameraManager == nullptr)
3679   Вызывает SpawnPlayerCameraManager()
```

<a id="sym-1346567"></a>

## APlayerController::OnAddedToPlayerControllerList

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3684 · function

```
void APlayerController::OnAddedToPlayerControllerList()
```

AST · строки 3684–3692

```
3686 Объявляет — UWorld* World = GetWorld();
3688 Если (UWorldPartitionSubsystem* WorldPartitionSubsystem = World->GetSubsystem<UWorldPartitionSubsystem>())
3690   Вызывает WorldPartitionSubsystem->RegisterStreamingSourceProvider(this)
```

<a id="sym-1346568"></a>

## APlayerController::OnRemovedFromPlayerControllerList

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3694 · function

```
void APlayerController::OnRemovedFromPlayerControllerList()
```

AST · строки 3694–3703

```
3696 Если (UWorld* World = GetWorld())
3698   Если (UWorldPartitionSubsystem* WorldPartitionSubsystem = World->GetSubsystem<UWorldPartitionSubsystem>())
3700     Вызывает verify(WorldPartitionSubsystem->UnregisterStreamingSourceProvider(this))
```

<a id="sym-1346569"></a>

## APlayerController::GetStreamingSourceLocationAndRotation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3705 · function

```
void APlayerController::GetStreamingSourceLocationAndRotation(FVector & OutLocation,FRotator & OutRotation) const
```

AST · строки 3705–3717

```
3707 Если (!UE::Gameplay::CVars::ForceUsingCameraAsStreamingSource)
3709   Если (const AActor* ViewTarget = GetViewTarget())
3711     Вызывает ViewTarget->GetActorEyesViewPoint(OutLocation, OutRotation)
3712     Завершает вызов без значения
3716 Вызывает GetPlayerViewPoint(OutLocation, OutRotation)
```

<a id="sym-1346570"></a>

## APlayerController::GetStreamingSourceShapes

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3719 · function

```
void APlayerController::GetStreamingSourceShapes(TArray<FStreamingSourceShape> & OutShapes) const
```

AST · строки 3719–3725

```
3721 Если (StreamingSourceShapes.Num())
3723   Вызывает OutShapes.Append(StreamingSourceShapes)
```

<a id="sym-1346571"></a>

## APlayerController::GetStreamingSource

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3727 · function

```
bool APlayerController::GetStreamingSource(FWorldPartitionStreamingSource & OutStreamingSource) const
```

AST · строки 3727–3731

```
3729 Вызывает checkNoEntry()
3730 Возвращает false
```

<a id="sym-1346572"></a>

## APlayerController::GetStreamingSources

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3733 · function

```
bool APlayerController::GetStreamingSources(TArray<FWorldPartitionStreamingSource> & OutStreamingSources) const
```

AST · строки 3733–3742

```
3735 Объявляет — const ENetMode NetMode = GetNetMode();
3736 Объявляет — const bool bIsServer = (NetMode == NM_DedicatedServer || NetMode == NM_ListenServer);
3737 Если (IsStreamingSourceEnabled() && (IsLocalController() || bIsServer))
3739   Возвращает GetStreamingSourcesInternal(OutStreamingSources)
3741 Возвращает false
```

<a id="sym-1346573"></a>

## APlayerController::GetStreamingSourcesInternal

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3744 · function

```
bool APlayerController::GetStreamingSourcesInternal(TArray<FWorldPartitionStreamingSource> & OutStreamingSources) const
```

AST · строки 3744–3756

```
3746 Объявляет — FWorldPartitionStreamingSource& StreamingSource = OutStreamingSources.AddDefaulted_GetRef();
3747 Вызывает GetStreamingSourceLocationAndRotation(StreamingSource.Location, StreamingSource.Rotation)
3748 Записывает в StreamingSource.Name значение GetFName()
3749 Записывает в StreamingSource.TargetState значение StreamingSourceShouldActivate() ? EStreamingSourceTargetState::Activated : EStreamingSourceTargetState::Loaded
3750 Записывает в StreamingSource.bBlockOnSlowLoading значение StreamingSourceShouldBlockOnSlowStreaming()
3751 Записывает в StreamingSource.DebugColor значение StreamingSourceDebugColor
3752 Записывает в StreamingSource.Priority значение GetStreamingSourcePriority()
3753 Записывает в StreamingSource.bRemote значение !IsLocalController()
3754 Вызывает GetStreamingSourceShapes(StreamingSource.Shapes)
3755 Возвращает true
```

<a id="sym-1346574"></a>

## APlayerController::ClientEnableNetworkVoice_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3760 · function

```
void APlayerController::ClientEnableNetworkVoice_Implementation(bool bEnable)
```

Передаёт управление ToggleSpeaking с аргументами bEnable. Сам вызов записан как отдельная инструкция.

AST · строки 3760–3763

```
3762 Вызывает ToggleSpeaking(bEnable)
```

<a id="sym-1346575"></a>

## APlayerController::StartTalking

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3767 · function

```
void APlayerController::StartTalking()
```

Передаёт управление ToggleSpeaking с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 3767–3770

```
3769 Вызывает ToggleSpeaking(true)
```

<a id="sym-1346576"></a>

## APlayerController::StopTalking

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3772 · function

```
void APlayerController::StopTalking()
```

Передаёт управление ToggleSpeaking с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 3772–3775

```
3774 Вызывает ToggleSpeaking(false)
```

<a id="sym-1346577"></a>

## APlayerController::ToggleSpeaking

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3777 · function

```
void APlayerController::ToggleSpeaking(bool bSpeaking)
```

AST · строки 3777–3792

```
3779 Объявляет — ULocalPlayer* LP = Cast<ULocalPlayer>(Player);
3780 Если (LP != NULL)
3782   Объявляет — UWorld* World = GetWorld();
3783   Если (bSpeaking)
3785     Вызывает UOnlineEngineInterface::Get()->StartNetworkedVoice(World, LP->GetControllerId())
3787   Иначе
3789     Вызывает UOnlineEngineInterface::Get()->StopNetworkedVoice(World, LP->GetControllerId())
```

<a id="sym-1346578"></a>

## APlayerController::ClientVoiceHandshakeComplete_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3796 · function

```
void APlayerController::ClientVoiceHandshakeComplete_Implementation()
```

Выполняет присваивание MuteList.bHasVoiceHandshakeCompleted из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3796–3799

```
3798 Записывает в MuteList.bHasVoiceHandshakeCompleted значение true
```

<a id="sym-1346579"></a>

## APlayerController::GameplayMutePlayer

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3803 · function

```
void APlayerController::GameplayMutePlayer(const FUniqueNetIdRepl & PlayerNetId)
```

AST · строки 3803–3809

```
3805 Если (PlayerNetId.IsValid())
3807   Вызывает MuteList.GameplayMutePlayer(this, PlayerNetId)
```

<a id="sym-1346580"></a>

## APlayerController::GameplayUnmutePlayer

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3811 · function

```
void APlayerController::GameplayUnmutePlayer(const FUniqueNetIdRepl & PlayerNetId)
```

AST · строки 3811–3817

```
3813 Если (PlayerNetId.IsValid())
3815   Вызывает MuteList.GameplayUnmutePlayer(this, PlayerNetId)
```

<a id="sym-1346581"></a>

## APlayerController::GameplayUnmuteAllPlayers

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3819 · function

```
void APlayerController::GameplayUnmuteAllPlayers()
```

Передаёт управление MuteList.GameplayUnmuteAllPlayers с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 3819–3822

```
3821 Вызывает MuteList.GameplayUnmuteAllPlayers(this)
```

<a id="sym-1346582"></a>

## APlayerController::ServerMutePlayer_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3826 · function

```
void APlayerController::ServerMutePlayer_Implementation(FUniqueNetIdRepl PlayerId)
```

Передаёт управление MuteList.ServerMutePlayer с аргументами this, PlayerId. Сам вызов записан как отдельная инструкция.

AST · строки 3826–3829

```
3828 Вызывает MuteList.ServerMutePlayer(this, PlayerId)
```

<a id="sym-1346583"></a>

## APlayerController::ServerMutePlayer_Validate

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3831 · function

```
bool APlayerController::ServerMutePlayer_Validate(FUniqueNetIdRepl PlayerId)
```

Возвращает результат PlayerId.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3831–3834

```
3833 Возвращает PlayerId.IsValid()
```

<a id="sym-1346584"></a>

## APlayerController::ServerUnmutePlayer_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3836 · function

```
void APlayerController::ServerUnmutePlayer_Implementation(FUniqueNetIdRepl PlayerId)
```

Передаёт управление MuteList.ServerUnmutePlayer с аргументами this, PlayerId. Сам вызов записан как отдельная инструкция.

AST · строки 3836–3839

```
3838 Вызывает MuteList.ServerUnmutePlayer(this, PlayerId)
```

<a id="sym-1346585"></a>

## APlayerController::ServerUnmutePlayer_Validate

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3841 · function

```
bool APlayerController::ServerUnmutePlayer_Validate(FUniqueNetIdRepl PlayerId)
```

Возвращает результат PlayerId.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3841–3844

```
3843 Возвращает PlayerId.IsValid()
```

<a id="sym-1346586"></a>

## APlayerController::ClientMutePlayer_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3846 · function

```
void APlayerController::ClientMutePlayer_Implementation(FUniqueNetIdRepl PlayerId)
```

AST · строки 3846–3862

```
3849 Объявляет — ULocalPlayer* LP = Cast<ULocalPlayer>(Player);
3850 Объявляет — UWorld* World = GetWorld();
3855 Вызывает MuteList.AddVoiceBlockReason(PlayerId.GetUniqueNetId(), EVoiceBlockReasons::Muted)
3857 Если (LP != NULL && World)
3860   Вызывает UOnlineEngineInterface::Get()->MuteRemoteTalker(World, LP->GetControllerId(), PlayerId, false)
```

<a id="sym-1346587"></a>

## APlayerController::ClientUnmutePlayer_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3864 · function

```
void APlayerController::ClientUnmutePlayer_Implementation(FUniqueNetIdRepl PlayerId)
```

AST · строки 3864–3877

```
3867 Объявляет — ULocalPlayer* LP = Cast<ULocalPlayer>(Player);
3868 Объявляет — UWorld* World = GetWorld();
3870 Вызывает MuteList.RemoveVoiceBlockReason(PlayerId.GetUniqueNetId(), EVoiceBlockReasons::Muted)
3872 Если (LP != NULL && World)
3875   Вызывает UOnlineEngineInterface::Get()->UnmuteRemoteTalker(World, LP->GetControllerId(), PlayerId, false)
```

<a id="sym-1346588"></a>

## APlayerController::ClientUnmutePlayers_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3879 · function

```
void APlayerController::ClientUnmutePlayers_Implementation(const TArray<FUniqueNetIdRepl> & PlayerIds)
```

AST · строки 3879–3896

```
3881 Объявляет — ULocalPlayer* LP = Cast<ULocalPlayer>(Player);
3882 Объявляет — UWorld* World = GetWorld();
3885 Если (LP != NULL && World)
3887   Перебор — for (const FUniqueNetIdRepl& UnmuteId : PlayerIds)
3889     Если (UnmuteId.IsValid())
3892       Вызывает UOnlineEngineInterface::Get()->UnmuteRemoteTalker(World, LP->GetControllerId(), UnmuteId, false)
```

<a id="sym-1346589"></a>

## APlayerController::ServerBlockPlayer_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3898 · function

```
void APlayerController::ServerBlockPlayer_Implementation(FUniqueNetIdRepl PlayerId)
```

Передаёт управление MuteList.ServerBlockPlayer с аргументами this, PlayerId. Сам вызов записан как отдельная инструкция.

AST · строки 3898–3901

```
3900 Вызывает MuteList.ServerBlockPlayer(this, PlayerId)
```

<a id="sym-1346590"></a>

## APlayerController::ServerBlockPlayer_Validate

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3903 · function

```
bool APlayerController::ServerBlockPlayer_Validate(FUniqueNetIdRepl PlayerId)
```

AST · строки 3903–3906

```
3905 Возвращает PlayerId.IsValid() && PlayerState->GetUniqueId().IsValid()
```

<a id="sym-1346591"></a>

## APlayerController::ServerUnblockPlayer_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3908 · function

```
void APlayerController::ServerUnblockPlayer_Implementation(FUniqueNetIdRepl PlayerId)
```

Передаёт управление MuteList.ServerUnblockPlayer с аргументами this, PlayerId. Сам вызов записан как отдельная инструкция.

AST · строки 3908–3911

```
3910 Вызывает MuteList.ServerUnblockPlayer(this, PlayerId)
```

<a id="sym-1346592"></a>

## APlayerController::ServerUnblockPlayer_Validate

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3913 · function

```
bool APlayerController::ServerUnblockPlayer_Validate(FUniqueNetIdRepl PlayerId)
```

AST · строки 3913–3916

```
3915 Возвращает PlayerId.IsValid() && PlayerState->GetUniqueId().IsValid()
```

<a id="sym-1346593"></a>

## APlayerController::GetPlayerControllerForMuting

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3920 · function

```
APlayerController * APlayerController::GetPlayerControllerForMuting(const FUniqueNetIdRepl & PlayerNetId)
```

AST · строки 3920–3923

```
3922 Возвращает GetPlayerControllerFromNetId(GetWorld(), PlayerNetId)
```

<a id="sym-1346594"></a>

## APlayerController::IsPlayerMuted

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3925 · function

```
bool APlayerController::IsPlayerMuted(const FUniqueNetId & PlayerId)
```

Возвращает результат MuteList.IsPlayerMuted с аргументами PlayerId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3925–3928

```
3927 Возвращает MuteList.IsPlayerMuted(PlayerId)
```

<a id="sym-1346595"></a>

## APlayerController::ClientWasKicked_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3932 · function

```
void APlayerController::ClientWasKicked_Implementation(const FText & KickReason)
```

AST · строки 3932–3934

```
3933 Пустое тело функции.
```

<a id="sym-1346596"></a>

## APlayerController::ClientStartOnlineSession_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3936 · function

```
void APlayerController::ClientStartOnlineSession_Implementation()
```

AST · строки 3936–3942

```
3938 Если (IsPrimaryPlayer() && PlayerState && GetGameInstance() && GetGameInstance()->GetOnlineSession())
3940   Вызывает GetGameInstance()->GetOnlineSession()->StartOnlineSession(PlayerState->SessionName)
```

<a id="sym-1346597"></a>

## APlayerController::ClientEndOnlineSession_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3944 · function

```
void APlayerController::ClientEndOnlineSession_Implementation()
```

AST · строки 3944–3950

```
3946 Если (IsPrimaryPlayer() && PlayerState && GetGameInstance() && GetGameInstance()->GetOnlineSession())
3948   Вызывает GetGameInstance()->GetOnlineSession()->EndOnlineSession(PlayerState->SessionName)
```

<a id="sym-1346598"></a>

## APlayerController::ConsoleKey

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3954 · function

```
void APlayerController::ConsoleKey(FKey Key)
```

AST · строки 3954–3965

```
3956 Ветка препроцессора — #if ALLOW_CONSOLE
3957   Если (ULocalPlayer* LocalPlayer = Cast<ULocalPlayer>(Player))
3959     Если (LocalPlayer->ViewportClient && LocalPlayer->ViewportClient->ViewportConsole)
3961       Вызывает LocalPlayer->ViewportClient->ViewportConsole->InputKey(IPlatformInputDeviceMapper::Get().GetDefaultInputDevice(), Key, IE_Pressed)
```

<a id="sym-1346599"></a>

## APlayerController::SendToConsole

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3966 · function

```
void APlayerController::SendToConsole(const FString & Command)
```

AST · строки 3966–3977

```
3968 Ветка препроцессора — #if ALLOW_CONSOLE
3969   Если (ULocalPlayer* LocalPlayer = Cast<ULocalPlayer>(Player))
3971     Если (LocalPlayer->ViewportClient && LocalPlayer->ViewportClient->ViewportConsole)
3973       Вызывает LocalPlayer->ViewportClient->ViewportConsole->ConsoleCommand(Command)
```

<a id="sym-1346600"></a>

## APlayerController::IsPrimaryPlayer

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3980 · function

```
bool APlayerController::IsPrimaryPlayer() const
```

AST · строки 3980–3984

```
3982 Объявляет — int32 SSIndex;
3983 Возвращает !IsSplitscreenPlayer(&SSIndex) || SSIndex == 0
```

<a id="sym-1346601"></a>

## APlayerController::IsSplitscreenPlayer

Source/Runtime/Engine/Private/PlayerController.cpp, строка 3986 · function

```
bool APlayerController::IsSplitscreenPlayer(int32 * OutSplitscreenPlayerIndex) const
```

AST · строки 3986–4037

```
3988 Объявляет — bool bResult = false;
3990 Если (OutSplitscreenPlayerIndex)
3992   Записывает в *OutSplitscreenPlayerIndex значение NetPlayerIndex
3995 Если (Player != NULL)
3997   Объявляет — ULocalPlayer* const LP = Cast<ULocalPlayer>(Player);
3998   Если (LP != NULL)
4000     Объявляет — const TArray<ULocalPlayer*>& GamePlayers = LP->GetOuterUEngine()->GetGamePlayers(GetWorld());
4001     Если (GamePlayers.Num() > 1)
4003       Если (OutSplitscreenPlayerIndex)
4005         Записывает в *OutSplitscreenPlayerIndex значение GamePlayers.Find(LP)
4007       Записывает в bResult значение true
4010   Иначе
4012     Объявляет — UNetConnection* RemoteConnection = Cast<UNetConnection>(Player);
4013     Если (RemoteConnection->Children.Num() > 0)
4015       Если (OutSplitscreenPlayerIndex)
4017         Записывает в *OutSplitscreenPlayerIndex значение 0
4019       Записывает в bResult значение true
4021     Иначе
4023       Объявляет — UChildConnection* const ChildRemoteConnection = Cast<UChildConnection>(RemoteConnection);
4024       Если (ChildRemoteConnection)
4026         Если (OutSplitscreenPlayerIndex && ChildRemoteConnection->Parent)
4028           Записывает в *OutSplitscreenPlayerIndex значение ChildRemoteConnection->Parent->Children.Find(ChildRemoteConnection) + 1
4030         Записывает в bResult значение true
4036 Возвращает bResult
```

<a id="sym-1346602"></a>

## APlayerController::GetSplitscreenPlayerByIndex

Source/Runtime/Engine/Private/PlayerController.cpp, строка 4040 · function

```
APlayerState * APlayerController::GetSplitscreenPlayerByIndex(int32 PlayerIndex) const
```

AST · строки 4040–4131

```
4042 Объявляет — APlayerState* Result = NULL;
4043 Если ( Player != NULL )
4045   Если ( IsSplitscreenPlayer() )
4047     Объявляет — ULocalPlayer* LP = Cast<ULocalPlayer>(Player);
4048     Объявляет — UNetConnection* RemoteConnection = Cast<UNetConnection>(Player);
4049     Если ( LP != NULL )
4051       Объявляет — const TArray<ULocalPlayer*>& GamePlayers = LP->GetOuterUEngine()->GetGamePlayers(GetWorld());
4053       Если ( PlayerIndex >= 0 && PlayerIndex < GamePlayers.Num() )
4055         Объявляет — ULocalPlayer* SplitPlayer = GamePlayers[PlayerIndex];
4056         Записывает в Result значение SplitPlayer->PlayerController->PlayerState
4058       Иначе
4060         Вызывает UE_LOGF(LogPlayerController, Warning, "(%ls) APlayerController::%ls:GetSplitscreenPlayerByIndex: requested player at invalid index! PlayerIndex:%i NumLocalPlayers:%i", *GetFName().ToString(), *GetStateName().ToString(), PlayerIndex, GamePlayers.Num())
4064     Иначе
4064       Если ( RemoteConnection != NULL )
4066         Если ( GetNetMode() == NM_Client )
4070           Вызывает UE_LOGF(LogPlayerController, Warning, "(%ls) APlayerController::%ls:GetSplitscreenPlayerByIndex: CALLED ON CLIENT WITH VALID REMOTE NETCONNECTION!", *GetFName().ToString(), *GetStateName().ToString())
4073         Иначе
4075           Объявляет — UChildConnection* ChildRemoteConnection = Cast<UChildConnection>(RemoteConnection);
4076           Если ( ChildRemoteConnection != NULL )
4079             Объявляет — UNetConnection* PrimaryConnection = ChildRemoteConnection->Parent;
4080             Если ( PlayerIndex == 0 )
4082               Записывает в Result значение PrimaryConnection->PlayerController->PlayerState
4084             Иначе
4086               Операция — PlayerIndex--
4087               Если ( PlayerIndex >= 0 && PlayerIndex < PrimaryConnection->Children.Num() )
4089                 Записывает в ChildRemoteConnection значение PrimaryConnection->Children[PlayerIndex]
4090                 Записывает в Result значение ChildRemoteConnection->PlayerController->PlayerState
4094           Иначе
4094             Если ( RemoteConnection->Children.Num() > 0 )
4097               Если ( PlayerIndex == 0 )
4100                 Записывает в Result значение PlayerState
4102               Иначе
4105                 Операция — PlayerIndex--
4106                 Если ( PlayerIndex >= 0 && PlayerIndex < RemoteConnection->Children.Num() )
4108                   Записывает в ChildRemoteConnection значение RemoteConnection->Children[PlayerIndex]
4109                   Записывает в Result значение ChildRemoteConnection->PlayerController->PlayerState
4113             Иначе
4115               Вызывает UE_LOGF(LogPlayerController, Log, "(%ls) APlayerController::%ls:GetSplitscreenPlayerByIndex: %ls IS NOT THE PRIMARY CONNECTION AND HAS NO CHILD CONNECTIONS!", *GetName(), *GetStateName().ToString(), *Player->GetName())
4119       Иначе
4121         Вызывает UE_LOGF(LogPlayerController, Log, "(%ls) APlayerController::%ls:GetSplitscreenPlayerByIndex: %ls IS NOT A ULocalPlayer* AND NOT A RemoteConnection! (No valid UPlayer* reference)", *GetName(), *GetStateName().ToString(), *Player->GetName())
4125 Иначе
4127   Вызывает UE_LOGF(LogPlayerController, Log, "(%ls) APlayerController::%ls:GetSplitscreenPlayerByIndex: %ls", *GetName(), *GetStateName().ToString(), TEXT("NULL value for Player!"))
4130 Возвращает Result
```

<a id="sym-1346603"></a>

## APlayerController::GetSplitscreenPlayerCount

Source/Runtime/Engine/Private/PlayerController.cpp, строка 4134 · function

```
int32 APlayerController::GetSplitscreenPlayerCount() const
```

AST · строки 4134–4171

```
4136 Объявляет — int32 Result = 0;
4138 Если ( IsSplitscreenPlayer() )
4140   Если ( Player != NULL )
4142     Объявляет — ULocalPlayer* const LP = Cast<ULocalPlayer>(Player);
4143     Объявляет — UNetConnection* RemoteConnection = Cast<UNetConnection>(Player);
4144     Если ( LP != NULL )
4146       Записывает в Result значение LP->GetOuterUEngine()->GetNumGamePlayers(GetWorld())
4148     Иначе
4148       Если ( RemoteConnection != NULL )
4150         Если ( Cast<UChildConnection>(RemoteConnection) != NULL )
4153           Записывает в RemoteConnection значение Cast<UChildConnection>(RemoteConnection)->Parent
4157         Записывает в Result значение RemoteConnection->Children.Num() + 1
4159       Иначе
4161         Вызывает UE_LOGF(LogPlayerController, Log, "(%ls) APlayerController::%ls:GetSplitscreenPlayerCount NOT A ULocalPlayer* AND NOT A RemoteConnection!", *GetName(), *GetStateName().ToString())
4164   Иначе
4166     Вызывает UE_LOGF(LogPlayerController, Log, "(%ls) APlayerController::%ls:GetSplitscreenPlayerCount called without a valid UPlayer* value!", *GetName(), *GetStateName().ToString())
4170 Возвращает Result
```

<a id="sym-1346604"></a>

## APlayerController::ClientSetForceMipLevelsToBeResident_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 4175 · function

```
void APlayerController::ClientSetForceMipLevelsToBeResident_Implementation(UMaterialInterface * Material,float ForceDuration,int32 CinematicTextureGroups)
```

AST · строки 4175–4181

```
4177 Если ( Material != NULL && IsPrimaryPlayer() )
4179   Вызывает Material->SetForceMipLevelsToBeResident( false, false, ForceDuration, CinematicTextureGroups )
```

<a id="sym-1346605"></a>

## APlayerController::ClientPrestreamTextures_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 4183 · function

```
void APlayerController::ClientPrestreamTextures_Implementation(AActor * ForcedActor,float ForceDuration,bool bEnableStreaming,int32 CinematicTextureGroups)
```

AST · строки 4183–4189

```
4185 Если ( ForcedActor != NULL && IsPrimaryPlayer() )
4187   Вызывает ForcedActor->PrestreamTextures( ForceDuration, bEnableStreaming, CinematicTextureGroups )
```

<a id="sym-1346606"></a>

## APlayerController::ClientPlayForceFeedback_Internal_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 4191 · function

```
void APlayerController::ClientPlayForceFeedback_Internal_Implementation(UForceFeedbackEffect * ForceFeedbackEffect,FForceFeedbackParameters Params)
```

AST · строки 4191–4214

```
4193 Если (ForceFeedbackEffect)
4195   Если (Params.Tag != NAME_None)
4197     Цикл — for (int32 Index = ActiveForceFeedbackEffects.Num() - 1; Index >= 0; --Index)
4199       Если (ActiveForceFeedbackEffects[Index].Parameters.Tag == Params.Tag)
4202         Вызывает ActiveForceFeedbackEffects[Index].ResetDeviceProperties()
4203         Вызывает ActiveForceFeedbackEffects.RemoveAtSwap(Index)
4208   Вызывает ActiveForceFeedbackEffects.Emplace(ForceFeedbackEffect, Params, GetPlatformUserId())
4210   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
4211     Вызывает ForceFeedbackEffectHistoryEntries.Emplace(ActiveForceFeedbackEffects.Last(), GetWorld()->GetTimeSeconds())
```

<a id="sym-1346607"></a>

## APlayerController::K2_ClientPlayForceFeedback

Source/Runtime/Engine/Private/PlayerController.cpp, строка 4216 · function

```
void APlayerController::K2_ClientPlayForceFeedback(class UForceFeedbackEffect * ForceFeedbackEffect,FName Tag,bool bLooping,bool bIgnoreTimeDilation,bool bPlayWhilePaused)
```

AST · строки 4216–4224

```
4218 Объявляет — FForceFeedbackParameters Params;
4219 Записывает в Params.Tag значение Tag
4220 Записывает в Params.bLooping значение bLooping
4221 Записывает в Params.bIgnoreTimeDilation значение bIgnoreTimeDilation
4222 Записывает в Params.bPlayWhilePaused значение bPlayWhilePaused
4223 Вызывает ClientPlayForceFeedback(ForceFeedbackEffect, Params)
```

<a id="sym-1346608"></a>

## APlayerController::ClientStopForceFeedback_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 4226 · function

```
void APlayerController::ClientStopForceFeedback_Implementation(UForceFeedbackEffect * ForceFeedbackEffect,FName Tag)
```

AST · строки 4226–4250

```
4228 Если (ForceFeedbackEffect == NULL && Tag == NAME_None)
4231   Перебор — for (FActiveForceFeedbackEffect& Effect : ActiveForceFeedbackEffects)
4233     Вызывает Effect.ResetDeviceProperties()
4235   Вызывает ActiveForceFeedbackEffects.Empty()
4237 Иначе
4239   Цикл — for (int32 Index = ActiveForceFeedbackEffects.Num() - 1; Index >= 0; --Index)
4241     Если ( (ForceFeedbackEffect == NULL || ActiveForceFeedbackEffects[Index].ForceFeedbackEffect == ForceFeedbackEffect) && (Tag == NAME_None || ActiveForceFeedbackEffects[Index].Parameters.Tag == Tag) )
4245       Вызывает ActiveForceFeedbackEffects[Index].ResetDeviceProperties()
4246       Вызывает ActiveForceFeedbackEffects.RemoveAtSwap(Index)
```

<a id="sym-1346609"></a>

## APlayerController::FDynamicForceFeedbackAction::Update

Source/Runtime/Engine/Private/PlayerController.cpp, строка 4256 · function

```
bool APlayerController::FDynamicForceFeedbackAction::Update(const float DeltaTime,FForceFeedbackValues & Values)
```

Границы Ctags · строки 4256–4267

```
4258 Обновляет TimeElapsed операцией += с DeltaTime
4260 Если (TotalTime >= 0.f && TimeElapsed >= TotalTime)
4262   Возвращает false
4265 Вызывает ForceFeedbackDetails.Update(Values)
4266 Возвращает true
```

<a id="sym-1346610"></a>

## FLatentDynamicForceFeedbackAction::FLatentDynamicForceFeedbackAction

Source/Runtime/Engine/Private/PlayerController.cpp, строка 4295 · function

```
FLatentDynamicForceFeedbackAction::FLatentDynamicForceFeedbackAction(APlayerController * InPlayerController,const float InDuration,const FLatentActionInfo & LatentInfo)
```

AST · строки 4295–4306

```
4296 Инициализирует — : TotalTime(InDuration) , TimeElapsed(0.f) , bRunning(true) , bAddedToPlayerController(false) , PlayerController(InPlayerController) , ExecutionFunction(LatentInfo.ExecutionFunction) , OutputLink(LatentInfo.Linkage) , LatentUUID(LatentInfo.UUID) , CallbackTarget(LatentInfo.CallbackTarget)
4305 Пустое тело функции.
```

<a id="sym-1346611"></a>

## FLatentDynamicForceFeedbackAction::~FLatentDynamicForceFeedbackAction

Source/Runtime/Engine/Private/PlayerController.cpp, строка 4308 · function

```
FLatentDynamicForceFeedbackAction::~FLatentDynamicForceFeedbackAction()
```

AST · строки 4308–4317

```
4310 Если (bAddedToPlayerController)
4312   Если (APlayerController* PC = PlayerController.Get())
4314     Вызывает PC->LatentDynamicForceFeedbacks.Remove(LatentUUID)
```

<a id="sym-1346612"></a>

## FLatentDynamicForceFeedbackAction::UpdateOperation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 4319 · function

```
void FLatentDynamicForceFeedbackAction::UpdateOperation(FLatentResponse & Response)
```

AST · строки 4319–4341

```
4322 Обновляет TimeElapsed операцией += с Response.ElapsedTime()
4324 Объявляет — const bool bComplete = (!bRunning || (TotalTime >= 0.f && TimeElapsed >= TotalTime) || !PlayerController.IsValid());
4326 Если (APlayerController* PC = PlayerController.Get())
4328   Если (bComplete)
4330     Вызывает PC->LatentDynamicForceFeedbacks.Remove(LatentUUID)
4331     Записывает в bAddedToPlayerController значение false
4333   Иначе
4335     Вызывает PC->LatentDynamicForceFeedbacks.Add(LatentUUID, &ForceFeedbackDetails)
4336     Записывает в bAddedToPlayerController значение true
4340 Вызывает Response.FinishAndTriggerIf(bComplete, ExecutionFunction, OutputLink, CallbackTarget)
```

<a id="sym-1346613"></a>

## FLatentDynamicForceFeedbackAction::NotifyObjectDestroyed

Source/Runtime/Engine/Private/PlayerController.cpp, строка 4343 · function

```
void FLatentDynamicForceFeedbackAction::NotifyObjectDestroyed()
```

AST · строки 4343–4350

```
4345 Если (APlayerController* PC = PlayerController.Get())
4347   Вызывает PC->LatentDynamicForceFeedbacks.Remove(LatentUUID)
4348   Записывает в bAddedToPlayerController значение false
```

<a id="sym-1346614"></a>

## FLatentDynamicForceFeedbackAction::NotifyActionAborted

Source/Runtime/Engine/Private/PlayerController.cpp, строка 4352 · function

```
void FLatentDynamicForceFeedbackAction::NotifyActionAborted()
```

AST · строки 4352–4359

```
4354 Если (APlayerController* PC = PlayerController.Get())
4356   Вызывает PC->LatentDynamicForceFeedbacks.Remove(LatentUUID)
4357   Записывает в bAddedToPlayerController значение false
```

<a id="sym-1346615"></a>

## APlayerController::PlayDynamicForceFeedback

Source/Runtime/Engine/Private/PlayerController.cpp, строка 4362 · function

```
void APlayerController::PlayDynamicForceFeedback(float Intensity,float Duration,bool bAffectsLeftLarge,bool bAffectsLeftSmall,bool bAffectsRightLarge,bool bAffectsRightSmall,TEnumAsByte<EDynamicForceFeedbackAction::Type> Action,FLatentActionInfo LatentInfo)
```

AST · строки 4362–4401

```
4364 Объявляет — FLatentActionManager& LatentActionManager = GetWorld()->GetLatentActionManager();
4365 Объявляет — FLatentDynamicForceFeedbackAction* LatentAction = LatentActionManager.FindExistingAction<FLatentDynamicForceFeedbackAction>(LatentInfo.CallbackTarget, LatentInfo.UUID);
4367 Если (LatentAction)
4369   Если (Action == EDynamicForceFeedbackAction::Stop)
4371     Записывает в LatentAction->bRunning значение false
4373   Иначе
4375     Если (Action == EDynamicForceFeedbackAction::Start)
4377       Записывает в LatentAction->TotalTime значение Duration
4378       Записывает в LatentAction->TimeElapsed значение 0.f
4379       Записывает в LatentAction->bRunning значение true
4382     Записывает в LatentAction->ForceFeedbackDetails.Intensity значение Intensity
4383     Записывает в LatentAction->ForceFeedbackDetails.bAffectsLeftLarge значение bAffectsLeftLarge
4384     Записывает в LatentAction->ForceFeedbackDetails.bAffectsLeftSmall значение bAffectsLeftSmall
4385     Записывает в LatentAction->ForceFeedbackDetails.bAffectsRightLarge значение bAffectsRightLarge
4386     Записывает в LatentAction->ForceFeedbackDetails.bAffectsRightSmall значение bAffectsRightSmall
4389 Иначе
4389   Если (Action == EDynamicForceFeedbackAction::Start)
4391     Записывает в LatentAction значение new FLatentDynamicForceFeedbackAction(this, Duration, LatentInfo)
4393     Записывает в LatentAction->ForceFeedbackDetails.Intensity значение Intensity
4394     Записывает в LatentAction->ForceFeedbackDetails.bAffectsLeftLarge значение bAffectsLeftLarge
4395     Записывает в LatentAction->ForceFeedbackDetails.bAffectsLeftSmall значение bAffectsLeftSmall
4396     Записывает в LatentAction->ForceFeedbackDetails.bAffectsRightLarge значение bAffectsRightLarge
4397     Записывает в LatentAction->ForceFeedbackDetails.bAffectsRightSmall значение bAffectsRightSmall
4399     Вызывает LatentActionManager.AddNewAction(LatentInfo.CallbackTarget, LatentInfo.UUID, LatentAction)
```

<a id="sym-1346616"></a>

## APlayerController::TestServerLevelVisibilityChange

Source/Runtime/Engine/Private/PlayerController.cpp, строка 4404 · function

```
void APlayerController::TestServerLevelVisibilityChange(const FName PackageName,const FName FileName)
```

AST · строки 4404–4413

```
4406 Ветка препроцессора — #if !(UE_BUILD_TEST||UE_BUILD_SHIPPING)
4407   Объявляет — FUpdateLevelVisibilityLevelInfo LevelInfo;
4408   Записывает в LevelInfo.bIsVisible значение true
4409   Записывает в LevelInfo.PackageName значение PackageName
4410   Записывает в LevelInfo.FileName значение FileName
4411   Вызывает ServerUpdateLevelVisibility(LevelInfo)
```

<a id="sym-1346617"></a>

## APlayerController::PlayDynamicForceFeedback

Source/Runtime/Engine/Private/PlayerController.cpp, строка 4416 · function

```
FDynamicForceFeedbackHandle APlayerController::PlayDynamicForceFeedback(float Intensity,float Duration,bool bAffectsLeftLarge,bool bAffectsLeftSmall,bool bAffectsRightLarge,bool bAffectsRightSmall,EDynamicForceFeedbackAction::Type Action,FDynamicForceFeedbackHandle ActionHandle)
```

AST · строки 4416–4472

```
4418 Объявляет — FDynamicForceFeedbackHandle FeedbackHandle = 0;
4420 Если (Action == EDynamicForceFeedbackAction::Stop)
4422   Если (ActionHandle > 0)
4424     Вызывает DynamicForceFeedbacks.Remove(ActionHandle)
4427 Иначе
4429   Объявляет — FDynamicForceFeedbackAction* FeedbackAction = (ActionHandle > 0 ? DynamicForceFeedbacks.Find(ActionHandle) : nullptr);
4431   Если (FeedbackAction == nullptr && Action == EDynamicForceFeedbackAction::Start)
4433     Если (ActionHandle > 0)
4435       Если (ActionHandle <= FDynamicForceFeedbackAction::HandleAllocator)
4438         Записывает в FeedbackAction значение &DynamicForceFeedbacks.Add(ActionHandle)
4439         Записывает в FeedbackAction->Handle значение ActionHandle
4441       Иначе
4443         Вызывает UE_LOGF(LogPlayerController, Error, "Specifying an ID to start a dynamic force feedback with that has not yet been assigned is unsafe. No action has been started.")
4446     Иначе
4448       Записывает в FeedbackAction значение &DynamicForceFeedbacks.Add(++FDynamicForceFeedbackAction::HandleAllocator)
4449       Записывает в FeedbackAction->Handle значение FDynamicForceFeedbackAction::HandleAllocator
4453   Если (FeedbackAction)
4455     Если (Action == EDynamicForceFeedbackAction::Start)
4457       Записывает в FeedbackAction->TotalTime значение Duration
4458       Записывает в FeedbackAction->TimeElapsed значение 0.f
4461     Записывает в FeedbackAction->ForceFeedbackDetails.Intensity значение Intensity
4462     Записывает в FeedbackAction->ForceFeedbackDetails.bAffectsLeftLarge значение bAffectsLeftLarge
4463     Записывает в FeedbackAction->ForceFeedbackDetails.bAffectsLeftSmall значение bAffectsLeftSmall
4464     Записывает в FeedbackAction->ForceFeedbackDetails.bAffectsRightLarge значение bAffectsRightLarge
4465     Записывает в FeedbackAction->ForceFeedbackDetails.bAffectsRightSmall значение bAffectsRightSmall
4467     Записывает в FeedbackHandle значение FeedbackAction->Handle
4471 Возвращает FeedbackHandle
```

<a id="sym-1346618"></a>

## APlayerController::PlayHapticEffect

Source/Runtime/Engine/Private/PlayerController.cpp, строка 4474 · function

```
void APlayerController::PlayHapticEffect(UHapticFeedbackEffect_Base * HapticEffect,EControllerHand Hand,float Scale,bool bLoop)
```

AST · строки 4474–4501

```
4476 Если (HapticEffect)
4478   Выбор ветви — switch (Hand)
4480     Ветка EControllerHand::Left
4481       Вызывает ActiveHapticEffect_Left.Reset()
4482       Записывает в ActiveHapticEffect_Left значение MakeShareable(new FActiveHapticFeedbackEffect(HapticEffect, Scale, bLoop))
4483       Выходит из ближайшего цикла или switch — break;
4484     Ветка EControllerHand::Right
4485       Вызывает ActiveHapticEffect_Right.Reset()
4486       Записывает в ActiveHapticEffect_Right значение MakeShareable(new FActiveHapticFeedbackEffect(HapticEffect, Scale, bLoop))
4487       Выходит из ближайшего цикла или switch — break;
4488     Ветка EControllerHand::Gun
4489       Вызывает ActiveHapticEffect_Gun.Reset()
4490       Записывает в ActiveHapticEffect_Gun значение MakeShareable(new FActiveHapticFeedbackEffect(HapticEffect, Scale, bLoop))
4491       Выходит из ближайшего цикла или switch — break;
4492     Ветка EControllerHand::HMD
4493       Вызывает ActiveHapticEffect_HMD.Reset()
4494       Записывает в ActiveHapticEffect_HMD значение MakeShareable(new FActiveHapticFeedbackEffect(HapticEffect, Scale, bLoop))
4495       Выходит из ближайшего цикла или switch — break;
4496     Ветка default
4497       Вызывает UE_LOGF(LogPlayerController, Warning, "Invalid hand specified (%d) for haptic feedback effect %ls", (int32)Hand, *HapticEffect->GetName())
4498       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1346619"></a>

## APlayerController::StopHapticEffect

Source/Runtime/Engine/Private/PlayerController.cpp, строка 4503 · function

```
void APlayerController::StopHapticEffect(EControllerHand Hand)
```

Передаёт управление SetHapticsByValue с аргументами 0.f, 0.f, Hand. Сам вызов записан как отдельная инструкция.

AST · строки 4503–4506

```
4505 Вызывает SetHapticsByValue(0.f, 0.f, Hand)
```

<a id="sym-1346620"></a>

## APlayerController::SetDisableHaptics

Source/Runtime/Engine/Private/PlayerController.cpp, строка 4508 · function

```
void APlayerController::SetDisableHaptics(bool bNewDisabled)
```

AST · строки 4508–4518

```
4510 Если (bNewDisabled)
4512   Вызывает StopHapticEffect(EControllerHand::Left)
4513   Вызывает StopHapticEffect(EControllerHand::Right)
4514   Вызывает StopHapticEffect(EControllerHand::Gun)
4517 Записывает в bDisableHaptics значение bNewDisabled
```

<a id="sym-1346621"></a>

## APlayerController::SetHapticsByValue

Source/Runtime/Engine/Private/PlayerController.cpp, строка 4522 · function

```
void APlayerController::SetHapticsByValue(const float Frequency,const float Amplitude,EControllerHand Hand)
```

AST · строки 4522–4565

```
4524 Объявляет — bool bAreHapticsDisabled = bDisableHaptics || (CVarDisableHaptics.GetValueOnGameThread() > 0);
4525 Если (bAreHapticsDisabled)
4527   Завершает вызов без значения
4530 Если (Hand == EControllerHand::Left)
4532   Вызывает ActiveHapticEffect_Left.Reset()
4534 Иначе
4534   Если (Hand == EControllerHand::Right)
4536     Вызывает ActiveHapticEffect_Right.Reset()
4538   Иначе
4538     Если (Hand == EControllerHand::Gun)
4540       Вызывает ActiveHapticEffect_Gun.Reset()
4542     Иначе
4542       Если (Hand == EControllerHand::HMD)
4544         Вызывает ActiveHapticEffect_HMD.Reset()
4546       Иначе
4548         Вызывает UE_LOGF(LogPlayerController, Warning, "Invalid hand specified (%d) for setting haptic feedback values (F: %f A: %f)", (int32)Hand, Frequency, Amplitude)
4549         Завершает вызов без значения
4552 Если (Player == nullptr)
4554   Завершает вызов без значения
4557 Объявляет — IInputInterface* InputInterface = FSlateApplication::Get().GetInputInterface();
4558 Если (InputInterface)
4560   Объявляет — const int32 ControllerId = CastChecked<ULocalPlayer>(Player)->GetControllerId();
4562   Объявляет — FHapticFeedbackValues Values(Frequency, Amplitude);
4563   Вызывает InputInterface->SetHapticFeedbackValues(ControllerId, (int32)Hand, Values)
```

<a id="sym-1346622"></a>

## APlayerController::SetControllerLightColor

Source/Runtime/Engine/Private/PlayerController.cpp, строка 4567 · function

```
void APlayerController::SetControllerLightColor(FColor Color)
```

AST · строки 4567–4583

```
4569 Если (Player == nullptr)
4571   Завершает вызов без значения
4574 Если (FSlateApplication::IsInitialized())
4576   Объявляет — IInputInterface* InputInterface = FSlateApplication::Get().GetInputInterface();
4577   Если (InputInterface)
4579     Объявляет — const int32 ControllerId = CastChecked<ULocalPlayer>(Player)->GetControllerId();
4580     Вызывает InputInterface->SetLightColor(ControllerId, Color)
```

<a id="sym-1346623"></a>

## APlayerController::ResetControllerLightColor

Source/Runtime/Engine/Private/PlayerController.cpp, строка 4585 · function

```
void APlayerController::ResetControllerLightColor()
```

AST · строки 4585–4601

```
4587 Если (Player == nullptr)
4589   Завершает вызов без значения
4592 Если (FSlateApplication::IsInitialized())
4594   Объявляет — IInputInterface* InputInterface = FSlateApplication::Get().GetInputInterface();
4595   Если (InputInterface)
4597     Объявляет — const int32 ControllerId = CastChecked<ULocalPlayer>(Player)->GetControllerId();
4598     Вызывает InputInterface->ResetLightColor(ControllerId)
```

<a id="sym-1346624"></a>

## APlayerController::SetControllerDeadZones

Source/Runtime/Engine/Private/PlayerController.cpp, строка 4603 · function

```
void APlayerController::SetControllerDeadZones(const float LeftDeadZone,const float RightDeadZone)
```

AST · строки 4603–4622

```
4605 Если (Player == nullptr)
4607   Завершает вызов без значения
4610 Если (FSlateApplication::IsInitialized())
4612   Объявляет — IInputInterface* InputInterface = FSlateApplication::Get().GetInputInterface();
4613   Если (InputInterface)
4615     Объявляет — const int32 ControllerId = CastChecked<ULocalPlayer>(Player)->GetControllerId();
4616     Объявляет — FInputDeviceAnalogStickDeadZoneProperty DeadZoneLeft(EInputDeviceAnalogStickMask::Left, LeftDeadZone);
4617     Вызывает InputInterface->SetDeviceProperty(ControllerId, &DeadZoneLeft)
4618     Объявляет — FInputDeviceAnalogStickDeadZoneProperty DeadZoneRight(EInputDeviceAnalogStickMask::Right, RightDeadZone);
4619     Вызывает InputInterface->SetDeviceProperty(ControllerId, &DeadZoneRight)
```

<a id="sym-1346625"></a>

## APlayerController::ResetControllerDeadZones

Source/Runtime/Engine/Private/PlayerController.cpp, строка 4624 · function

```
void APlayerController::ResetControllerDeadZones()
```

AST · строки 4624–4643

```
4626 Если (Player == nullptr)
4628   Завершает вызов без значения
4631 Если (FSlateApplication::IsInitialized())
4633   Объявляет — IInputInterface* InputInterface = FSlateApplication::Get().GetInputInterface();
4634   Если (InputInterface)
4636     Объявляет — const int32 ControllerId = CastChecked<ULocalPlayer>(Player)->GetControllerId();
4637     Объявляет — FInputDeviceAnalogStickDeadZoneProperty DeadZoneLeft(EInputDeviceAnalogStickMask::Left, 0.f);
4638     Вызывает InputInterface->SetDeviceProperty(ControllerId, &DeadZoneLeft)
4639     Объявляет — FInputDeviceAnalogStickDeadZoneProperty DeadZoneRight(EInputDeviceAnalogStickMask::Right, 0.f);
4640     Вызывает InputInterface->SetDeviceProperty(ControllerId, &DeadZoneRight)
```

<a id="sym-1346626"></a>

## APlayerController::SetControllerTriggerReleaseThresholds

Source/Runtime/Engine/Private/PlayerController.cpp, строка 4645 · function

```
void APlayerController::SetControllerTriggerReleaseThresholds(const float LeftThreshold,const float RightThreshold)
```

AST · строки 4645–4664

```
4647 Если (Player == nullptr)
4649   Завершает вызов без значения
4652 Если (FSlateApplication::IsInitialized())
4654   Объявляет — IInputInterface* InputInterface = FSlateApplication::Get().GetInputInterface();
4655   Если (InputInterface)
4657     Объявляет — const int32 ControllerId = CastChecked<ULocalPlayer>(Player)->GetControllerId();
4658     Объявляет — FInputDeviceTriggerDynamicReleaseDeadZoneProperty ReleaseThresholdLeft(EInputDeviceTriggerMask::Left, LeftThreshold);
4659     Вызывает InputInterface->SetDeviceProperty(ControllerId, &ReleaseThresholdLeft)
4660     Объявляет — FInputDeviceTriggerDynamicReleaseDeadZoneProperty ReleaseThresholdRight(EInputDeviceTriggerMask::Right, RightThreshold);
4661     Вызывает InputInterface->SetDeviceProperty(ControllerId, &ReleaseThresholdRight)
```

<a id="sym-1346627"></a>

## APlayerController::ResetControllerTriggerReleaseThresholds

Source/Runtime/Engine/Private/PlayerController.cpp, строка 4666 · function

```
void APlayerController::ResetControllerTriggerReleaseThresholds()
```

AST · строки 4666–4683

```
4668 Если (Player == nullptr)
4670   Завершает вызов без значения
4673 Если (FSlateApplication::IsInitialized())
4675   Объявляет — IInputInterface* InputInterface = FSlateApplication::Get().GetInputInterface();
4676   Если (InputInterface)
4678     Объявляет — const int32 ControllerId = CastChecked<ULocalPlayer>(Player)->GetControllerId();
4679     Объявляет — FInputDeviceTriggerDynamicReleaseDeadZoneProperty ReleaseThreshold(EInputDeviceTriggerMask::All, 1.0f);
4680     Вызывает InputInterface->SetDeviceProperty(ControllerId, &ReleaseThreshold)
```

<a id="sym-1346628"></a>

## APlayerController::SetControllerGyroAutoCalibration

Source/Runtime/Engine/Private/PlayerController.cpp, строка 4685 · function

```
void APlayerController::SetControllerGyroAutoCalibration(bool bEnabled)
```

AST · строки 4685–4702

```
4687 Если (Player == nullptr)
4689   Завершает вызов без значения
4692 Если (FSlateApplication::IsInitialized())
4694   Объявляет — IInputInterface* InputInterface = FSlateApplication::Get().GetInputInterface();
4695   Если (InputInterface)
4697     Объявляет — const int32 ControllerId = CastChecked<ULocalPlayer>(Player)->GetControllerId();
4698     Объявляет — FInputDeviceGyroAutoCalibrationProperty GyroCalibration(bEnabled);
4699     Вызывает InputInterface->SetDeviceProperty(ControllerId, &GyroCalibration)
```

<a id="sym-1346629"></a>

## APlayerController::ProcessForceFeedbackAndHaptics

Source/Runtime/Engine/Private/PlayerController.cpp, строка 4704 · function

```
void APlayerController::ProcessForceFeedbackAndHaptics(const float DeltaTime,const bool bGamePaused)
```

AST · строки 4704–4875

```
4706 Если (Player == nullptr)
4708   Завершает вызов без значения
4711 Записывает в ForceFeedbackValues.LeftLarge значение ForceFeedbackValues.LeftSmall = ForceFeedbackValues.RightLarge = ForceFeedbackValues.RightSmall = 0.f
4713 Объявляет — FHapticFeedbackValues LeftHaptics, RightHaptics, GunHaptics;
4714 Объявляет — bool bLeftHapticsNeedUpdate = false;
4715 Объявляет — bool bRightHapticsNeedUpdate = false;
4716 Объявляет — bool bGunHapticsNeedUpdate = false;
4717 Объявляет — FHapticFeedbackValues HMDHaptics;
4718 Объявляет — bool bHMDHapticsNeedUpdate = false;
4722 Объявляет — bool bProcessFeedback = true;
4723 Ветка препроцессора — #if WITH_EDITOR
4724   Если (bProcessFeedback)
4726     Объявляет — const ULocalPlayer* LocalPlayer = Cast<ULocalPlayer>(Player);
4727     Если (LocalPlayer && LocalPlayer->ViewportClient)
4729       Если (FSceneViewport* Viewport = LocalPlayer->ViewportClient->GetGameViewport())
4731         Записывает в bProcessFeedback значение !Viewport->GetPlayInEditorIsSimulate()
4737 Объявляет — UWorld* World = GetWorld();
4739 Если (bProcessFeedback)
4742   Цикл — for (int32 Index = ActiveForceFeedbackEffects.Num() - 1; Index >= 0; --Index)
4745     Если (!bGamePaused || ActiveForceFeedbackEffects[Index].Parameters.bPlayWhilePaused)
4747       Если (!ActiveForceFeedbackEffects[Index].Update(DeltaTime, ForceFeedbackValues))
4750         Вызывает ActiveForceFeedbackEffects[Index].ResetDeviceProperties()
4751         Вызывает ActiveForceFeedbackEffects.RemoveAtSwap(Index)
4756   Объявляет — const bool bProcessDynamicFeedback = !bGamePaused;
4757   Если (bProcessDynamicFeedback)
4759     Цикл — for (TSortedMap<uint64, FDynamicForceFeedbackAction>::TIterator It(DynamicForceFeedbacks.CreateIterator()); It; ++It)
4761       Если (!It.Value().Update(DeltaTime, ForceFeedbackValues))
4763         Вызывает It.RemoveCurrent()
4767     Перебор — for (const TPair<int32, FDynamicForceFeedbackDetails*>& DynamicEntry : LatentDynamicForceFeedbacks)
4769       Вызывает DynamicEntry.Value->Update(ForceFeedbackValues)
4773   Если (FForceFeedbackManager* ForceFeedbackManager = FForceFeedbackManager::Get(World))
4775     Вызывает ForceFeedbackManager->Update(GetFocalLocation(), ForceFeedbackValues, GetPlatformUserId())
4779   Записывает в ForceFeedbackValues.LeftLarge значение FMath::Clamp(ForceFeedbackValues.LeftLarge * ForceFeedbackScale, 0.f, 1.f)
4780   Записывает в ForceFeedbackValues.RightLarge значение FMath::Clamp(ForceFeedbackValues.RightLarge * ForceFeedbackScale, 0.f, 1.f)
4781   Записывает в ForceFeedbackValues.LeftSmall значение FMath::Clamp(ForceFeedbackValues.LeftSmall * ForceFeedbackScale, 0.f, 1.f)
4782   Записывает в ForceFeedbackValues.RightSmall значение FMath::Clamp(ForceFeedbackValues.RightSmall * ForceFeedbackScale, 0.f, 1.f)
4785   Если (bProcessDynamicFeedback)
4787     Если (ActiveHapticEffect_Left.IsValid())
4789       Объявляет — const bool bPlaying = ActiveHapticEffect_Left->Update(DeltaTime, LeftHaptics);
4790       Если (!bPlaying)
4792         Операция — ActiveHapticEffect_Left->bLoop ? ActiveHapticEffect_Left->Restart() : ActiveHapticEffect_Left.Reset()
4795       Записывает в bLeftHapticsNeedUpdate значение true
4798     Если (ActiveHapticEffect_Right.IsValid())
4800       Объявляет — const bool bPlaying = ActiveHapticEffect_Right->Update(DeltaTime, RightHaptics);
4801       Если (!bPlaying)
4803         Операция — ActiveHapticEffect_Right->bLoop ? ActiveHapticEffect_Right->Restart() : ActiveHapticEffect_Right.Reset()
4806       Записывает в bRightHapticsNeedUpdate значение true
4809     Если (ActiveHapticEffect_Gun.IsValid())
4811       Объявляет — const bool bPlaying = ActiveHapticEffect_Gun->Update(DeltaTime, GunHaptics);
4812       Если (!bPlaying)
4814         Операция — ActiveHapticEffect_Gun->bLoop ? ActiveHapticEffect_Gun->Restart() : ActiveHapticEffect_Gun.Reset()
4817       Записывает в bGunHapticsNeedUpdate значение true
4819     Если (ActiveHapticEffect_HMD.IsValid())
4821       Объявляет — const bool bPlaying = ActiveHapticEffect_HMD->Update(DeltaTime, HMDHaptics);
4822       Если (!bPlaying)
4824         Операция — ActiveHapticEffect_HMD->bLoop ? ActiveHapticEffect_HMD->Restart() : ActiveHapticEffect_HMD.Reset()
4827       Записывает в bHMDHapticsNeedUpdate значение true
4832 Если (FSlateApplication::IsInitialized())
4834   Объявляет — int32 ControllerId = GetInputIndex();
4836   Если (ControllerId != INVALID_CONTROLLERID)
4838     Объявляет — IInputInterface* InputInterface = FSlateApplication::Get().GetInputInterface();
4839     Если (InputInterface)
4843       Объявляет — const int32 NumLocalPlayers = World->GetGameInstance()->GetNumLocalPlayers();
4844       Если (NumLocalPlayers > 1 && GetDefault<UGameMapsSettings>()->bOffsetPlayerGamepadIds)
4846         Операция — --ControllerId
4849       Вызывает UpdateForceFeedback(InputInterface, ControllerId)
4851       Объявляет — const bool bAreHapticsDisabled = (CVarDisableHaptics.GetValueOnGameThread() > 0) || bDisableHaptics;
4852       Если (!bAreHapticsDisabled)
4855         Если (bLeftHapticsNeedUpdate)
4857           Вызывает InputInterface->SetHapticFeedbackValues(ControllerId, (int32)EControllerHand::Left, LeftHaptics)
4859         Если (bRightHapticsNeedUpdate)
4861           Вызывает InputInterface->SetHapticFeedbackValues(ControllerId, (int32)EControllerHand::Right, RightHaptics)
4863         Если (bGunHapticsNeedUpdate)
4865           Вызывает InputInterface->SetHapticFeedbackValues(ControllerId, (int32)EControllerHand::Gun, GunHaptics)
4867         Если (bHMDHapticsNeedUpdate)
4869           Вызывает InputInterface->SetHapticFeedbackValues(ControllerId, (int32)EControllerHand::HMD, HMDHaptics)
```

<a id="sym-1346630"></a>

## APlayerController::UpdateForceFeedback

Source/Runtime/Engine/Private/PlayerController.cpp, строка 4877 · function

```
void APlayerController::UpdateForceFeedback(IInputInterface * InputInterface,const int32 ControllerId)
```

AST · строки 4877–4880

```
4879 Вызывает InputInterface->SetForceFeedbackChannelValues(ControllerId, (bForceFeedbackEnabled ? ForceFeedbackValues : FForceFeedbackValues()))
```

<a id="sym-1346631"></a>

## APlayerController::ClientStartCameraShake_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 4884 · function

```
void APlayerController::ClientStartCameraShake_Implementation(TSubclassOf<class UCameraShakeBase> Shake,float Scale,ECameraShakePlaySpace PlaySpace,FRotator UserPlaySpaceRot)
```

AST · строки 4884–4890

```
4886 Если (PlayerCameraManager != NULL)
4888   Вызывает PlayerCameraManager->StartCameraShake(Shake, Scale, PlaySpace, UserPlaySpaceRot)
```

<a id="sym-1346632"></a>

## APlayerController::ClientStopCameraShake_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 4892 · function

```
void APlayerController::ClientStopCameraShake_Implementation(TSubclassOf<class UCameraShakeBase> Shake,bool bImmediately)
```

AST · строки 4892–4898

```
4894 Если (PlayerCameraManager != NULL)
4896   Вызывает PlayerCameraManager->StopAllInstancesOfCameraShake(Shake, bImmediately)
```

<a id="sym-1346633"></a>

## APlayerController::ClientStartCameraShakeFromSource

Source/Runtime/Engine/Private/PlayerController.cpp, строка 4900 · function

```
void APlayerController::ClientStartCameraShakeFromSource(TSubclassOf<class UCameraShakeBase> Shake,class UCameraShakeSourceComponent * SourceComponent)
```

AST · строки 4900–4906

```
4902 Если (PlayerCameraManager != NULL)
4904   Вызывает PlayerCameraManager->StartCameraShakeFromSource(Shake, SourceComponent)
```

<a id="sym-1346634"></a>

## APlayerController::ClientStopCameraShakesFromSource

Source/Runtime/Engine/Private/PlayerController.cpp, строка 4908 · function

```
void APlayerController::ClientStopCameraShakesFromSource(class UCameraShakeSourceComponent * SourceComponent,bool bImmediately)
```

AST · строки 4908–4914

```
4910 Если (PlayerCameraManager != NULL)
4912   Вызывает PlayerCameraManager->StopAllCameraShakesFromSource(SourceComponent, bImmediately)
```

<a id="sym-1346635"></a>

## APlayerController::ClientSpawnGenericCameraLensEffect_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 4916 · function

```
void APlayerController::ClientSpawnGenericCameraLensEffect_Implementation(TSubclassOf<class AActor> LensEffectEmitterClass)
```

AST · строки 4916–4922

```
4918 Если (PlayerCameraManager != NULL)
4920   Вызывает PlayerCameraManager->AddGenericCameraLensEffect(*LensEffectEmitterClass)
```

<a id="sym-1346636"></a>

## APlayerController::ClientSpawnCameraLensEffect_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 4924 · function

```
void APlayerController::ClientSpawnCameraLensEffect_Implementation(TSubclassOf<AEmitterCameraLensEffectBase> LensEffectEmitterClass)
```

AST · строки 4924–4930

```
4926 Если (PlayerCameraManager != NULL)
4928   Вызывает PlayerCameraManager->AddGenericCameraLensEffect(*LensEffectEmitterClass)
```

<a id="sym-1346637"></a>

## APlayerController::ClientClearCameraLensEffects_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 4932 · function

```
void APlayerController::ClientClearCameraLensEffects_Implementation()
```

AST · строки 4932–4938

```
4934 Если (PlayerCameraManager != NULL)
4936   Вызывает PlayerCameraManager->ClearCameraLensEffects()
```

<a id="sym-1346638"></a>

## APlayerController::ReceivedGameModeClass

Source/Runtime/Engine/Private/PlayerController.cpp, строка 4942 · function

```
void APlayerController::ReceivedGameModeClass(TSubclassOf<AGameModeBase> GameModeClass)
```

AST · строки 4942–4944

```
4943 Пустое тело функции.
```

<a id="sym-1346639"></a>

## APlayerController::ReceivedSpectatorClass

Source/Runtime/Engine/Private/PlayerController.cpp, строка 4946 · function

```
void APlayerController::ReceivedSpectatorClass(TSubclassOf<ASpectatorPawn> SpectatorClass)
```

AST · строки 4946–4955

```
4948 Если (IsInState(NAME_Spectating))
4950   Если (GetSpectatorPawn() == NULL)
4952     Вызывает BeginSpectatingState()
```

<a id="sym-1346640"></a>

## APlayerController::SetPawn

Source/Runtime/Engine/Private/PlayerController.cpp, строка 4957 · function

```
void APlayerController::SetPawn(APawn * InPawn)
```

AST · строки 4957–4997

```
4959 Если (GetLocalRole() == ROLE_Authority && UE::Net::FReplicationSystemUtil::GetNetHandle(this).IsValid())
4961   Если (const UReplicationSystem* ReplicationSystem = UE::Net::FReplicationSystemUtil::GetReplicationSystem(this))
4963     Если (APawn* PrevPawn = GetPawn(); PrevPawn != InPawn)
4965       Если (IsValid(PrevPawn))
4967         Вызывает UE::Net::FReplicationSystemUtil::RemoveDependentActor(this, PrevPawn)
4970       Если (IsValid(InPawn))
4972         Вызывает UE::Net::FReplicationSystemUtil::AddDependentActor(this, InPawn, UE::Net::EDependentObjectSchedulingHint::ScheduleBeforeParent)
4978 Если (InPawn == NULL)
4981   Объявляет — const FVector NewLocation = (PlayerCameraManager != NULL) ? PlayerCameraManager->GetCameraLocation() : GetSpawnLocation();
4982   Вызывает SetSpawnLocation(NewLocation)
4984   Если (bAutoManageActiveCameraTarget)
4986     Вызывает AutoManageActiveCameraTarget(this)
4990 Вызывает Super::SetPawn(InPawn)
4993 Если (GetPawn() && bCinematicMode && bHidePawnInCinematicMode)
4995   Вызывает GetPawn()->SetActorHiddenInGame(true)
```

<a id="sym-1346641"></a>

## APlayerController::GetLifetimeReplicatedProps

Source/Runtime/Engine/Private/PlayerController.cpp, строка 4999 · function

```
void APlayerController::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 4999–5013

```
5001 Вызывает Super::GetLifetimeReplicatedProps(OutLifetimeProps)
5003 Объявляет — FDoRepLifetimeParams Params;
5004 Записывает в Params.bIsPushBased значение UE::Gameplay::CVars::bIsPlayerControllerPushBased
5005 Записывает в Params.Condition значение COND_OwnerOnly
5009 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(APlayerController, TargetViewRotation, Params)
5012 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(APlayerController, SpawnLocation, Params)
```

<a id="sym-1346642"></a>

## UpdateNetConnectionControllerPosition

Source/Runtime/Engine/Private/PlayerController.cpp, строка 5016 · function

```
void UpdateNetConnectionControllerPosition(UNetConnection * NetConnection)
```

AST · строки 5016–5056

```
5018 Объявляет — AActor* ControllerActor = Cast<AActor>(NetConnection->PlayerController);
5019 Объявляет — bool bNoPawnPlayerControllerPositionSet = false;
5020 Если (ControllerActor)
5022   Если (NetConnection->ViewTarget.GetResidence() == EResidence::Remote)
5024     Вызывает UE_LOGF(LogPlayerController, Warning, "UpdateNetConnectionControllerPosition: Incoming ViewTarget is remote.")
5026   Иначе
5028     Если (APlayerController* PlayerController = Cast<APlayerController>(NetConnection->ViewTarget))
5030       Объявляет — FVector TrueViewLocation;
5031       Объявляет — FRotator ViewRotation;
5032       Вызывает PlayerController->GetPlayerViewPoint(TrueViewLocation, ViewRotation)
5033       Вызывает ControllerActor->SetActorLocation(TrueViewLocation)
5034       Вызывает UE_LOGF(LogPlayerController, Verbose, "[%ls] UpdateNetConnectionControllerPosition: Setting NoPawnPlayerController %ls position to %ls using position from PlayerController %ls", *FRemoteServerId::GetLocalServerId().ToString(), *ControllerActor->GetName(), *(TrueViewLocation.ToString()), *PlayerController->GetName())
5037       Записывает в bNoPawnPlayerControllerPositionSet значение true
5039     Иначе
5039       Если (AActor* TargetActor = Cast<AActor>(NetConnection->ViewTarget))
5041         Объявляет — FVector TrueViewLocation = TargetActor->GetActorLocation();
5042         Вызывает ControllerActor->SetActorLocation(TrueViewLocation)
5043         Вызывает UE_LOGF(LogPlayerController, Verbose, "[%ls] UpdateNetConnectionControllerPosition: Setting NoPawnPlayerController %ls position to %ls using position from PlayerCharacter %ls", *FRemoteServerId::GetLocalServerId().ToString(), *ControllerActor->GetName(), *(TrueViewLocation.ToString()), *TargetActor->GetName())
5046         Записывает в bNoPawnPlayerControllerPositionSet значение true
5050 Если (!bNoPawnPlayerControllerPositionSet)
5052   Вызывает UE_LOGF(LogPlayerController, Warning, "[%ls] UpdateNetConnectionControllerPosition: Failed to set position of NoPawnPlayerController %ls", *FRemoteServerId::GetLocalServerId().ToString(), *GetNameSafe(NetConnection->PlayerController))
```

<a id="sym-1346643"></a>

## APlayerController::PostMigrate

Source/Runtime/Engine/Private/PlayerController.cpp, строка 5058 · function

```
void APlayerController::PostMigrate(const FUObjectMigrationContext & MigrationContext)
```

AST · строки 5058–5305

```
5060 Объявляет — auto RemoveFromReplicationSystem = [](UNetDriver* NetDriver, AActor* Actor) { if (NetDriver->GetReplicationSystem()) { FStopReplicatingActorParams StopRepParams(EEndPlayReason::Destroyed); StopRepParams.StopReplicatingReason = UE::Net::EStopReplicatingReason::ProxyReuse; UE::Net::FDeferredReplicationSystemCalls::StopReplicatingActorDefer(Actor, StopRepParams); } else { NetDriver->RemoveNetworkActor(Actor); } };
5074 Объявляет — auto AddToReplicationSystem = [](UNetDriver* NetDriver, AActor* Actor) { if (NetDriver->GetReplicationSystem()) { UE::Net::FDeferredReplicationSystemCalls::StartReplicatingActorDefer(Actor); } else { NetDriver->AddNetworkActor(Actor); } };
5087 Вызывает ensure(!IsA(ANoPawnPlayerController::StaticClass()))
5091 Вызывает ensure(NetConnection == nullptr)
5094 Объявляет — UWorld* World = GetWorld();
5095 Объявляет — UNetDriver* NetDriver = World ? World->GetNetDriver() : nullptr;
5096 Если (!ensureMsgf(NetDriver, TEXT("%s::%hs: World or NetDriver not set."), *GetName(), __FUNCTION__))
5098   Завершает вызов без значения
5104 Если (MigrationContext.MigrationSide == EObjectMigrationSide::Receive)
5107   Записывает в NetConnection значение NetDriver->FindConnection(CachedConnectionPlayerId)
5109   Если (!ensureMsgf(NetConnection, TEXT("APlayerController::PostMigrate: Failed to find a NetConnection associated with player id %s"), *CachedConnectionPlayerId.ToDebugString()))
5111     Завершает вызов без значения
5115   Записывает в Player значение NetConnection
5118 Вызывает Super::PostMigrate(MigrationContext)
5120 Объявляет — const bool bHasOwnership = UE::RemoteObject::Handle::IsOwned(this);
5122 Если (MigrationContext.MigrationSide == EObjectMigrationSide::Receive)
5124   Объявляет — EObjectMigrationRecvType MigrationRecvType = MigrationContext.GetObjectMigrationRecvType(this);
5126   Вызывает UE_LOGF(LogPlayerController, Verbose, "[%ls] APlayerController::PostMigrate [%ls]: %ls bHasOwnership=%d MigrationSide=Receive RecvType=%ls PlayerId=%ls", *FRemoteServerId::GetLocalServerId().ToString(), *FRemoteObjectId(this).ToString(), *GetName(), bHasOwnership, ToString(MigrationRecvType), *CachedConnectionPlayerId.ToDebugString())
5129   Объявляет — const bool bAttachControllerToConnection = (MigrationRecvType == EObjectMigrationRecvType::AssignedOwnership);
5130   Если (bAttachControllerToConnection)
5133     Вызывает ensure(NetConnection->PlayerController)
5134     Вызывает ensure(NetConnection->PlayerController.IsA<ANoPawnPlayerController>())
5136     Объявляет — ANoPawnPlayerController* PrevNoPawnPlayerController = Cast<ANoPawnPlayerController>(NetConnection->PlayerController);
5137     Если (PrevNoPawnPlayerController)
5140       Записывает в NetConnection->PlayerController значение nullptr
5141       Записывает в NetConnection->OwningActor значение nullptr
5142       Записывает в PrevNoPawnPlayerController->NetConnection значение nullptr
5143       Записывает в PrevNoPawnPlayerController->Player значение nullptr
5149       Записывает в NetConnection->CachedNoPawnPlayerController значение PrevNoPawnPlayerController
5152       Записывает в NetConnection->PlayerController значение this
5153       Записывает в NetConnection->OwningActor значение this
5156       Записывает в NetPlayerIndex значение PrevNoPawnPlayerController->NetPlayerIndex
5157       Вызывает SetClientHandshakeId(NetConnection->GetClientHandshakeId())
5158       Записывает в LocalPlayerConnectionIdentifier значение PrevNoPawnPlayerController->LocalPlayerConnectionIdentifier
5159       Записывает в CachedConnectionPlayerId значение PrevNoPawnPlayerController->CachedConnectionPlayerId
5162       Вызывает RemoveFromReplicationSystem(NetDriver, PrevNoPawnPlayerController)
5164       Вызывает UpdateOwningNetConnection()
5166       Вызывает UE_LOGF(LogPlayerController, Verbose, "[%ls] APlayerController::PostMigrate [%ls]: Binding %ls to connection %ls", *FRemoteServerId::GetLocalServerId().ToString(), *FRemoteObjectId(this).ToString(), *GetName(), *NetConnection->GetName())
5171       Вызывает World->RemoveController(PrevNoPawnPlayerController)
5172       Вызывает World->AddController(this)
5176 Иначе
5176   Если (MigrationContext.MigrationSide == EObjectMigrationSide::Send)
5178     Объявляет — EObjectMigrationSendType MigrationSendType = MigrationContext.GetObjectMigrationSendType(this);
5180     Вызывает UE_LOGF(LogPlayerController, Verbose, "[%ls] APlayerController::PostMigrate [%ls]: %ls bHasOwnership=%d MigrationSide=Send SendType=%ls PlayerId=%ls", *FRemoteServerId::GetLocalServerId().ToString(), *FRemoteObjectId(this).ToString(), *GetName(), bHasOwnership, ToString(MigrationSendType), *CachedConnectionPlayerId.ToDebugString())
5183     Объявляет — const bool bDetachControllerToConnection = (MigrationSendType == EObjectMigrationSendType::ReassignOwnership);
5185     Если (bDetachControllerToConnection)
5188       Объявляет — UNetConnection* PrevNetConnection = NetDriver->FindConnection(CachedConnectionPlayerId);
5190       Если (!ensureMsgf(PrevNetConnection, TEXT("APlayerController::PostMigrate: Failed to find a connection associated with player id %s"), *CachedConnectionPlayerId.ToDebugString()))
5192         Завершает вызов без значения
5195       Если (!ensureMsgf(PrevNetConnection->PlayerController == this, TEXT("APlayerController::PostMigrate: Connection doesn't match player controller being migrated away.")))
5197         Завершает вызов без значения
5200       Если (ensure(PrevNetConnection->PlayerController))
5203         Вызывает ensure(!PrevNetConnection->PlayerController.IsA<ANoPawnPlayerController>())
5204         Вызывает ensure(PrevNetConnection->PlayerController != PrevNetConnection->CachedNoPawnPlayerController)
5207         Записывает в PrevNetConnection->PlayerController->NetConnection значение nullptr
5208         Записывает в PrevNetConnection->PlayerController->Player значение nullptr
5209         Записывает в PrevNetConnection->PlayerController значение nullptr
5210         Записывает в PrevNetConnection->OwningActor значение nullptr
5212         Объявляет — auto BindAndInitializeConnectionAndController = [](UNetConnection* Connection, ANoPawnPlayerController* NoPawnPlayerController, const APlayerController* OldPlayerController) { // Bind the connection with the ANoPawnPlayerController. Connection->PlayerController = NoPawnPlayerController; Connection->OwningActor = NoPawnPlayerController; NoPawnPlayerController->NetConnection = Connection; NoPawnPlayerController->Player = Connection; // Make sure that the ANoPawnPlayerController has the correct connection related state. NoPawnPlayerController->CachedConnectionPlayerId = OldPlayerController->CachedConnectionPlayerId; NoPawnPlayerController->NetPlayerIndex = OldPlayerController->NetPlayerIndex; NoPawnPlayerController->SetClientHandshakeId(Connection->GetClientHandshakeId()); NoPawnPlayerController->LocalPlayerConnectionIdentifier = OldPlayerController->LocalPlayerConnectionIdentifier; };
5229         Если (PrevNetConnection->CachedNoPawnPlayerController)
5231           Если (PrevNetConnection->CachedNoPawnPlayerController->GetWorld() != World)
5233             Вызывает UE_LOGF(LogPlayerController, Verbose, "APlayerController::PostMigrate(): Destroying cached instance ANoPawnPlayerController because it was spawned in a different world.")
5235             Вызывает PrevNetConnection->CachedNoPawnPlayerController->Destroy()
5236             Записывает в PrevNetConnection->CachedNoPawnPlayerController значение nullptr
5241         Если (PrevNetConnection->CachedNoPawnPlayerController == nullptr)
5243           Вызывает UE_LOGF(LogPlayerController, Verbose, "APlayerController::PostMigrate(): Spawning a new instance of ANoPawnPlayerController for connection %ls", *PrevNetConnection->GetName())
5245           Объявляет — FActorSpawnParameters SpawnInfo;
5246           Обновляет SpawnInfo.ObjectFlags операцией |= с RF_Transient
5247           Записывает в SpawnInfo.bDeferConstruction значение true
5248           Объявляет — ANoPawnPlayerController* NewNoPawnPlayerController = World->SpawnActor<ANoPawnPlayerController>(ANoPawnPlayerController::StaticClass(), FVector(), FRotator(), SpawnInfo);
5249           Если (ensure(NewNoPawnPlayerController))
5252             Вызывает BindAndInitializeConnectionAndController(PrevNetConnection, NewNoPawnPlayerController, this)
5255             Вызывает NewNoPawnPlayerController->SetRole(ROLE_Authority)
5256             Вызывает NewNoPawnPlayerController->SetReplicates(true)
5257             Вызывает NewNoPawnPlayerController->SetAutonomousProxy(true)
5261             Вызывает NewNoPawnPlayerController->FinishSpawning(FTransform())
5264             Записывает в PrevNetConnection->CachedNoPawnPlayerController значение NewNoPawnPlayerController
5267         Иначе
5269           Вызывает ensure(PrevNetConnection->CachedNoPawnPlayerController->IsA<ANoPawnPlayerController>())
5271           Объявляет — ANoPawnPlayerController* CachedNoPawnPlayerController = PrevNetConnection->CachedNoPawnPlayerController;
5274           Вызывает BindAndInitializeConnectionAndController(PrevNetConnection, CachedNoPawnPlayerController, this)
5277           Вызывает AddToReplicationSystem(NetDriver, CachedNoPawnPlayerController)
5290         Вызывает UpdateNetConnectionControllerPosition(PrevNetConnection)
5292         Вызывает UE_LOGF(LogPlayerController, Verbose, "[%ls] APlayerController::PostMigrate [%ls]: Replacing %ls with new player controller %ls on connection %ls", *FRemoteServerId::GetLocalServerId().ToString(), *FRemoteObjectId(this).ToString(), *GetName(), *PrevNetConnection->PlayerController->GetName(), *PrevNetConnection->GetName())
5296         Вызывает ensure(PrevNetConnection->PlayerController)
5297         Вызывает ensure(PrevNetConnection->OwningActor)
5300         Вызывает World->RemoveController(this)
5301         Вызывает World->AddController(PrevNetConnection->PlayerController)
```

<a id="sym-1346644"></a>

## APlayerController::PostMigrate::__anona059d7090402

Source/Runtime/Engine/Private/PlayerController.cpp, строка 5061 · function

```
APlayerController::PostMigrate::__anona059d7090402(UNetDriver* NetDriver, AActor* Actor)
```

Лямбда AST · строки 5061–5072

```
5060 Захват лямбды — []
5062 Если (NetDriver->GetReplicationSystem())
5064   Объявляет — FStopReplicatingActorParams StopRepParams(EEndPlayReason::Destroyed);
5065   Записывает в StopRepParams.StopReplicatingReason значение UE::Net::EStopReplicatingReason::ProxyReuse
5066   Вызывает UE::Net::FDeferredReplicationSystemCalls::StopReplicatingActorDefer(Actor, StopRepParams)
5068 Иначе
5070   Вызывает NetDriver->RemoveNetworkActor(Actor)
```

<a id="sym-1346645"></a>

## APlayerController::PostMigrate::__anona059d7090502

Source/Runtime/Engine/Private/PlayerController.cpp, строка 5075 · function

```
APlayerController::PostMigrate::__anona059d7090502(UNetDriver* NetDriver, AActor* Actor)
```

Лямбда AST · строки 5075–5084

```
5074 Захват лямбды — []
5076 Если (NetDriver->GetReplicationSystem())
5078   Вызывает UE::Net::FDeferredReplicationSystemCalls::StartReplicatingActorDefer(Actor)
5080 Иначе
5082   Вызывает NetDriver->AddNetworkActor(Actor)
```

<a id="sym-1346646"></a>

## APlayerController::PostMigrate::__anona059d7090602

Source/Runtime/Engine/Private/PlayerController.cpp, строка 5213 · function

```
APlayerController::PostMigrate::__anona059d7090602(UNetConnection* Connection, ANoPawnPlayerController* NoPawnPlayerController, const APlayerController* OldPlayerController)
```

Лямбда AST · строки 5213–5225

```
5212 Захват лямбды — []
5215 Записывает в Connection->PlayerController значение NoPawnPlayerController
5216 Записывает в Connection->OwningActor значение NoPawnPlayerController
5217 Записывает в NoPawnPlayerController->NetConnection значение Connection
5218 Записывает в NoPawnPlayerController->Player значение Connection
5221 Записывает в NoPawnPlayerController->CachedConnectionPlayerId значение OldPlayerController->CachedConnectionPlayerId
5222 Записывает в NoPawnPlayerController->NetPlayerIndex значение OldPlayerController->NetPlayerIndex
5223 Вызывает NoPawnPlayerController->SetClientHandshakeId(Connection->GetClientHandshakeId())
5224 Записывает в NoPawnPlayerController->LocalPlayerConnectionIdentifier значение OldPlayerController->LocalPlayerConnectionIdentifier
```

<a id="sym-1346647"></a>

## APlayerController::Serialize

Source/Runtime/Engine/Private/PlayerController.cpp, строка 5308 · function

```
void APlayerController::Serialize(FArchive & Ar)
```

AST · строки 5308–5333

```
5310 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
5311   Если (Ar.IsMigratingRemoteObjects())
5313     Если (Ar.IsLoading() || Ar.IsSaving())
5315       Если (NetConnection)
5317         Записывает в CachedConnectionPlayerId значение NetConnection->PlayerId
5320       Операция — Ar << CachedConnectionPlayerId
5324       Записывает в NetConnection значение nullptr
5325       Записывает в Player значение nullptr
5329   Вызывает Super::Serialize(Ar)
5330   Ветка препроцессора — #else
5331     Вызывает Super::Serialize(Ar)
```

<a id="sym-1346648"></a>

## APlayerController::SetTargetViewRotation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 5335 · function

```
void APlayerController::SetTargetViewRotation(const FRotator & InRotation)
```

AST · строки 5335–5344

```
5337 Если (UE::Gameplay::CVars::bIsPlayerControllerPushBased)
5339   Вызывает COMPARE_ASSIGN_AND_MARK_PROPERTY_DIRTY(APlayerController, TargetViewRotation, InRotation, this)
5340   Завершает вызов без значения
5343 Записывает в TargetViewRotation значение InRotation
```

<a id="sym-1346649"></a>

## APlayerController::SetPlayer

Source/Runtime/Engine/Private/PlayerController.cpp, строка 5346 · function

```
void APlayerController::SetPlayer(UPlayer * InPlayer)
```

AST · строки 5346–5401

```
5348 Объявляет — FMoviePlayerProxyBlock MoviePlayerBlock;
5349 Вызывает check(InPlayer!=NULL)
5351 Объявляет — const bool bIsSameLevel = InPlayer->PlayerController && (InPlayer->PlayerController->GetLevel() == GetLevel());
5353 Если (bIsSameLevel)
5355   Записывает в InPlayer->PlayerController->Player значение NULL
5359 Записывает в Player значение InPlayer
5360 Записывает в InPlayer->PlayerController значение this
5363 Объявляет — UNetDriver* Driver = GetWorld()->GetNetDriver();
5364 Если ( (ClientCap>=2600) && Driver && Driver->ServerConnection )
5366   Записывает в Player->CurrentNetSpeed значение Driver->ServerConnection->CurrentNetSpeed = FMath::Clamp( ClientCap, 1800, Driver->MaxClientRate )
5370 Объявляет — ULocalPlayer *LP = Cast<ULocalPlayer>(InPlayer);
5371 Если (LP != NULL)
5374   Вызывает SetAsLocalPlayerController()
5375   Вызывает LP->InitOnlineSession()
5376   Вызывает InitInputSystem()
5378 Иначе
5380   Записывает в NetConnection значение Cast<UNetConnection>(InPlayer)
5381   Если (NetConnection)
5383     Записывает в NetConnection->OwningActor значение this
5385     Вызывает UpdateOwningNetConnection()
5386     Вызывает UE::Net::FReplicationSystemUtil::UpdateSubObjectGroupMemberships(this)
5390 Вызывает UpdateStateInputComponents()
5392 Ветка препроцессора — #if ENABLE_VISUAL_LOG
5393   Если (GetLocalRole() == ROLE_Authority && FVisualLogger::Get().IsRecordingOnServer())
5395     Вызывает OnServerStartedVisualLogger(true)
5400 Вызывает ReceivedPlayer()
```

<a id="sym-1346650"></a>

## APlayerController::GetLocalPlayer

Source/Runtime/Engine/Private/PlayerController.cpp, строка 5403 · function

```
ULocalPlayer * APlayerController::GetLocalPlayer() const
```

AST · строки 5403–5406

```
5405 Возвращает Cast<ULocalPlayer>(Player)
```

<a id="sym-1346651"></a>

## APlayerController::GetPlatformUserId

Source/Runtime/Engine/Private/PlayerController.cpp, строка 5408 · function

```
FPlatformUserId APlayerController::GetPlatformUserId() const
```

AST · строки 5408–5415

```
5410 Если (const ULocalPlayer* LocalPlayer = GetLocalPlayer())
5412   Возвращает LocalPlayer->GetPlatformUserId()
5414 Возвращает PLATFORMUSERID_NONE
```

<a id="sym-1346652"></a>

## APlayerController::IsInViewportClient

Source/Runtime/Engine/Private/PlayerController.cpp, строка 5417 · function

```
bool APlayerController::IsInViewportClient(UGameViewportClient * ViewportClient) const
```

AST · строки 5417–5429

```
5419 Объявляет — const ULocalPlayer* LocalPlayer = GetLocalPlayer();
5420 Если (LocalPlayer && ViewportClient)
5422   Объявляет — TSharedPtr<const FSlateUser> SlateUser = LocalPlayer->GetSlateUser();
5423   Если (SlateUser && SlateUser->IsWidgetDirectlyUnderCursor(ViewportClient->GetGameViewportWidget()))
5425     Возвращает true
5428 Возвращает false
```

<a id="sym-1346653"></a>

## APlayerController::GetInputIndex

Source/Runtime/Engine/Private/PlayerController.cpp, строка 5431 · function

```
int32 APlayerController::GetInputIndex() const
```

AST · строки 5431–5438

```
5433 Если (ULocalPlayer* LocalPlayer = Cast<ULocalPlayer>(Player))
5435   Возвращает LocalPlayer->GetControllerId()
5437 Возвращает INVALID_CONTROLLERID
```

<a id="sym-1346654"></a>

## APlayerController::TickPlayerInput

Source/Runtime/Engine/Private/PlayerController.cpp, строка 5440 · function

```
void APlayerController::TickPlayerInput(const float DeltaSeconds,const bool bGamePaused)
```

AST · строки 5440–5496

```
5442 Вызывает SCOPE_CYCLE_COUNTER(STAT_PC_TickInput)
5444 Вызывает check(PlayerInput)
5445 Вызывает PlayerInput->Tick(DeltaSeconds)
5447 Если (ULocalPlayer* LocalPlayer = Cast<ULocalPlayer>(Player))
5449   Если (bEnableMouseOverEvents)
5451     Объявляет — FVector2D MousePosition;
5452     Объявляет — FHitResult HitResult;
5453     Объявляет — bool bHit = false;
5455     Объявляет — UGameViewportClient* ViewportClient = LocalPlayer->ViewportClient;
5458     Если ( IsInViewportClient(ViewportClient) )
5460       Если ( ViewportClient->GetMousePosition(MousePosition) )
5462         Записывает в bHit значение GetHitResultAtScreenPosition(MousePosition, CurrentClickTraceChannel, true, /*out*/ HitResult)
5466     Объявляет — UPrimitiveComponent* PreviousComponent = CurrentClickablePrimitive.Get();
5467     Объявляет — UPrimitiveComponent* CurrentComponent = (bHit ? HitResult.Component.Get() : NULL);
5469     Вызывает UPrimitiveComponent::DispatchMouseOverEvents(PreviousComponent, CurrentComponent)
5471     Записывает в CurrentClickablePrimitive значение CurrentComponent
5474   Если (bEnableTouchOverEvents)
5476     Цикл — for (int32 TouchIndexInt = 0; TouchIndexInt < EKeys::NUM_TOUCH_KEYS; ++TouchIndexInt)
5478       Объявляет — const ETouchIndex::Type FingerIndex = ETouchIndex::Type(TouchIndexInt);
5480       Объявляет — FHitResult HitResult;
5481       Объявляет — const bool bHit = GetHitResultUnderFinger(FingerIndex, CurrentClickTraceChannel, true, /*out*/ HitResult);
5483       Объявляет — UPrimitiveComponent* PreviousComponent = CurrentTouchablePrimitives[TouchIndexInt].Get();
5484       Объявляет — UPrimitiveComponent* CurrentComponent = (bHit ? HitResult.Component.Get() : NULL);
5486       Объявляет — const FTouchId TouchId(PlayerInput->GetTouchStates()[FingerIndex].DeviceId, FingerIndex);
5487       Вызывает UPrimitiveComponent::DispatchTouchOverEvents(TouchId, this, HitResult, PreviousComponent, CurrentComponent)
5489       Записывает в CurrentTouchablePrimitives[TouchIndexInt] значение CurrentComponent
5494 Вызывает ProcessPlayerInput(DeltaSeconds, bGamePaused)
5495 Вызывает ProcessForceFeedbackAndHaptics(DeltaSeconds, bGamePaused)
```

<a id="sym-1346655"></a>

## APlayerController::TickActor

Source/Runtime/Engine/Private/PlayerController.cpp, строка 5498 · function

```
void APlayerController::TickActor(float DeltaSeconds,ELevelTick TickType,FActorTickFunction & ThisTickFunction)
```

AST · строки 5498–5714

```
5500 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(PlayerControllerTick)
5501 Вызывает SCOPE_CYCLE_COUNTER(STAT_PlayerControllerTick)
5502 Вызывает SCOPE_CYCLE_COUNTER(STAT_PC_TickActor)
5504 Если (TickType == LEVELTICK_PauseTick && !ShouldPerformFullTickWhenPaused())
5506   Если (PlayerInput)
5508     Вызывает TickPlayerInput(DeltaSeconds, true)
5512   Записывает в RotationInput значение FRotator::ZeroRotator
5514   Если (IsValidChecked(this))
5516     Вызывает Tick(DeltaSeconds)
5519   Завершает вызов без значения
5524 Объявляет — const bool bIsClient = IsNetMode(NM_Client);
5525 Объявляет — const bool bIsLocallyControlled = IsLocalPlayerController();
5527 Если ((GetRemoteRole() == ROLE_AutonomousProxy) && !bIsClient && !bIsLocallyControlled)
5532   Если (IsValid(GetPawn()) && GetPawn()->GetRemoteRole() == ROLE_AutonomousProxy && GetPawn()->IsReplicatingMovement())
5534     Объявляет — UMovementComponent* PawnMovement = GetPawn()->GetMovementComponent();
5535     Объявляет — INetworkPredictionInterface* NetworkPredictionInterface = Cast<INetworkPredictionInterface>(PawnMovement);
5536     Если (NetworkPredictionInterface && IsValid(PawnMovement->UpdatedComponent))
5538       Объявляет — FNetworkPredictionData_Server* ServerData = NetworkPredictionInterface->HasPredictionData_Server() ? NetworkPredictionInterface->GetPredictionData_Server() : nullptr;
5539       Если (ServerData)
5541         Объявляет — UWorld* World = GetWorld();
5542         Если (ServerData->ServerTimeStamp != 0.f)
5544           Объявляет — const float WorldTimeStamp = World->GetTimeSeconds();
5545           Объявляет — const float TimeSinceUpdate = WorldTimeStamp - ServerData->ServerTimeStamp;
5546           Объявляет — const float PawnTimeSinceUpdate = TimeSinceUpdate * GetPawn()->CustomTimeDilation;
5548           Объявляет — const AGameNetworkManager* GameNetworkManager = (const AGameNetworkManager*)(AGameNetworkManager::StaticClass()->GetDefaultObject());
5549           Объявляет — const float ForcedUpdateInterval = GameNetworkManager->MAXCLIENTUPDATEINTERVAL;
5550           Объявляет — const float ForcedUpdateMaxDuration = FMath::Min(GameNetworkManager->MaxClientForcedUpdateDuration, 5.0f);
5553           Записывает в ServerData->bForcedUpdateDurationExceeded значение false
5554           Если (ServerData->bTriggeringForcedUpdates)
5556             Если (ServerData->ServerTimeStamp > ServerData->ServerTimeLastForcedUpdate)
5559               Вызывает UE_LOGF(LogNetPlayerMovement, Log, "Movement detected, resetting forced update state (ServerTimeStamp %.6f > ServerTimeLastForcedUpdate %.6f) Pawn: %ls", ServerData->ServerTimeStamp, ServerData->ServerTimeLastForcedUpdate, *GetNameSafe(GetPawn()))
5560               Вызывает ServerData->ResetForcedUpdateState()
5562             Иначе
5564               Объявляет — const float PawnTimeSinceForcingUpdates = (WorldTimeStamp - ServerData->ServerTimeBeginningForcedUpdates) * GetPawn()->CustomTimeDilation;
5565               Объявляет — const float PawnTimeForcedUpdateMaxDuration = ForcedUpdateMaxDuration * GetPawn()->GetActorTimeDilation();
5567               Если (PawnTimeSinceForcingUpdates > PawnTimeForcedUpdateMaxDuration)
5570                 Вызывает UE_LOGF(LogNetPlayerMovement, Log, "Setting bForcedUpdateDurationExceeded=true (PawnTimeSinceForcingUpdates %.6f > PawnTimeForcedUpdateMaxDuration %.6f) (bLastRequestNeedsForcedUpdates:%d) Pawn: %ls", PawnTimeSinceForcingUpdates, PawnTimeForcedUpdateMaxDuration, (int32)ServerData->bLastRequestNeedsForcedUpdates, *GetNameSafe(GetPawn()))
5571                 Записывает в ServerData->bForcedUpdateDurationExceeded значение true
5576           Объявляет — const float CurrentRealTime = World->GetRealTimeSeconds();
5577           Объявляет — const bool bHitch = (CurrentRealTime - LastMovementUpdateTime) > GameNetworkManager->ServerForcedUpdateHitchThreshold && (LastMovementUpdateTime != 0);
5578           Записывает в LastMovementHitch значение bHitch ? CurrentRealTime : LastMovementHitch
5579           Объявляет — const bool bRecentHitch = bHitch || (CurrentRealTime - LastMovementHitch < GameNetworkManager->ServerForcedUpdateHitchCooldown);
5580           Записывает в LastMovementUpdateTime значение CurrentRealTime
5583           Объявляет — const float PawnTimeMinForcedUpdateInterval = (DeltaSeconds + 0.06f) * GetPawn()->CustomTimeDilation;
5584           Объявляет — const float PawnTimeForcedUpdateInterval = FMath::Max<float>(PawnTimeMinForcedUpdateInterval, ForcedUpdateInterval * GetPawn()->GetActorTimeDilation());
5586           Если (!bRecentHitch && ForcedUpdateInterval > 0.f && (PawnTimeSinceUpdate > PawnTimeForcedUpdateInterval))
5589             Объявляет — const USkeletalMeshComponent* PawnMesh = GetPawn()->FindComponentByClass<USkeletalMeshComponent>();
5590             Объявляет — const bool bShouldForceUpdate = !ServerData->bForcedUpdateDurationExceeded || ServerData->bLastRequestNeedsForcedUpdates;
5591             Если (bShouldForceUpdate && (!PawnMesh || !PawnMesh->IsSimulatingPhysics()))
5593               Объявляет — const bool bDidUpdate = NetworkPredictionInterface->ForcePositionUpdate(PawnTimeSinceUpdate);
5596               Записывает в ServerData значение NetworkPredictionInterface->HasPredictionData_Server() ? NetworkPredictionInterface->GetPredictionData_Server() : nullptr
5598               Если (bDidUpdate && ServerData)
5600                 Записывает в ServerData->ServerTimeLastForcedUpdate значение WorldTimeStamp
5603                 Если (!ServerData->bTriggeringForcedUpdates)
5605                   Записывает в ServerData->ServerTimeBeginningForcedUpdates значение ServerData->ServerTimeStamp
5606                   Записывает в ServerData->bTriggeringForcedUpdates значение true
5610                 Записывает в ServerData->ServerTimeStamp значение WorldTimeStamp
5615         Иначе
5618           Записывает в ServerData->ServerTimeStamp значение World->GetTimeSeconds()
5619           Вызывает ServerData->ResetForcedUpdateState()
5626   Если (PlayerCameraManager != nullptr)
5628     Объявляет — APawn* TargetPawn = PlayerCameraManager->GetViewTargetPawn();
5630     Если ((TargetPawn != GetPawn()) && (TargetPawn != nullptr))
5632       Вызывает SetTargetViewRotation(TargetPawn->GetViewRotation())
5636 Иначе
5636   Если (GetLocalRole() > ROLE_SimulatedProxy)
5639     Если (!PlayerInput && (Player == nullptr || Cast<ULocalPlayer>( Player ) != nullptr))
5641       Вызывает InitInputSystem()
5644     Если (PlayerInput)
5646       Вызывает QUICK_SCOPE_CYCLE_COUNTER(PlayerTick)
5647       Вызывает PlayerTick(DeltaSeconds)
5650     Если (!IsValidChecked(this))
5652       Завершает вызов без значения
5656     Если (PlayerCameraManager != nullptr)
5658       Объявляет — APawn* TargetPawn = PlayerCameraManager->GetViewTargetPawn();
5659       Если ((TargetPawn != GetPawn()) && (TargetPawn != nullptr))
5661         Вызывает SmoothTargetViewRotation(TargetPawn, DeltaSeconds)
5668       Если (bIsClient && bIsLocallyControlled && GetPawn() && PlayerCameraManager->bUseClientSideCameraUpdates)
5670         Объявляет — UPawnMovementComponent* PawnMovement = GetPawn()->GetMovementComponent();
5671         Если (PawnMovement != nullptr && !PawnMovement->IsMoveInputIgnored() && (PawnMovement->GetLastInputVector() != FVector::ZeroVector || PawnMovement->Velocity != FVector::ZeroVector))
5675           Записывает в PlayerCameraManager->bShouldSendClientSideCameraUpdate значение true
5681 Если (IsValidChecked(this))
5683   Вызывает QUICK_SCOPE_CYCLE_COUNTER(Tick)
5684   Вызывает Tick(DeltaSeconds)
5688 Записывает в RotationInput значение FRotator::ZeroRotator
5690 Если (bIsClient && UPhysicsSettings::Get()->PhysicsPrediction.bEnablePhysicsPrediction && GetLocalRole() == ROLE_AutonomousProxy)
5692   Если (UWorld* World = GetWorld())
5694     Если (FPhysScene* PhysScene = World->GetPhysicsScene())
5696       Если (Chaos::FPhysicsSolver* Solver = PhysScene->GetSolver())
5698         Если (Solver->IsUsingFixedDt())
5700           Обновляет TickOffsetSyncCountdown операцией += с DeltaSeconds
5701           Вызывает UpdateServerAsyncPhysicsTickOffset()
5708 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
5709   Если (CheatManager != nullptr)
5711     Вызывает CheatManager->TickCollisionDebug()
```

<a id="sym-1346656"></a>

## APlayerController::IsNetRelevantFor

Source/Runtime/Engine/Private/PlayerController.cpp, строка 5716 · function

```
bool APlayerController::IsNetRelevantFor(const AActor * RealViewer,const AActor * ViewTarget,const FVector & SrcLocation) const
```

AST · строки 5716–5719

```
5718 Возвращает ( this==RealViewer )
```

<a id="sym-1346657"></a>

## APlayerController::ClientTravel

Source/Runtime/Engine/Private/PlayerController.cpp, строка 5721 · function

```
void APlayerController::ClientTravel(const FString & URL,ETravelType TravelType,bool bSeamless,FGuid MapPackageGuid)
```

AST · строки 5721–5731

```
5724 Если (bSeamless && TravelType == TRAVEL_Relative)
5726   Операция — SeamlessTravelCount++
5730 Вызывает ClientTravelInternal(URL, TravelType, bSeamless, MapPackageGuid)
```

<a id="sym-1346658"></a>

## APlayerController::ClientTravelInternal_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 5735 · function

```
void APlayerController::ClientTravelInternal_Implementation(const FString & URL,ETravelType TravelType,bool bSeamless,FGuid MapPackageGuid)
```

AST · строки 5735–5755

```
5737 Объявляет — UWorld* World = GetWorld();
5740 Вызывает PreClientTravel(URL, TravelType, bSeamless)
5742 Если (bSeamless && TravelType == TRAVEL_Relative)
5744   Вызывает World->SeamlessTravel(URL)
5746 Иначе
5748   Если (bSeamless)
5750     Вызывает UE_LOGF(LogPlayerController, Warning, "Unable to perform seamless travel because TravelType was %i, not TRAVEL_Relative", int32(TravelType))
5753   Вызывает GEngine->SetClientTravel(World, *URL, (ETravelType)TravelType)
```

<a id="sym-1346659"></a>

## APlayerController::GetPlayerNetworkAddress

Source/Runtime/Engine/Private/PlayerController.cpp, строка 5759 · function

```
FString APlayerController::GetPlayerNetworkAddress()
```

AST · строки 5759–5765

```
5761 Если ( Player && Player->IsA(UNetConnection::StaticClass()) )
5762   Возвращает Cast<UNetConnection>(Player)->LowLevelGetRemoteAddress()
5763 Иначе
5764   Возвращает TEXT("")
```

<a id="sym-1346660"></a>

## APlayerController::GetServerNetworkAddress

Source/Runtime/Engine/Private/PlayerController.cpp, строка 5767 · function

```
FString APlayerController::GetServerNetworkAddress()
```

AST · строки 5767–5781

```
5769 Объявляет — UNetDriver* NetDriver = NULL;
5770 Если (UWorld* World = GetWorld())
5772   Записывает в NetDriver значение World->GetNetDriver()
5775 Если ( NetDriver && NetDriver->ServerConnection )
5777   Возвращает NetDriver->ServerConnection->LowLevelGetRemoteAddress()
5780 Возвращает TEXT("")
```

<a id="sym-1346661"></a>

## APlayerController::DefaultCanUnpause

Source/Runtime/Engine/Private/PlayerController.cpp, строка 5783 · function

```
bool APlayerController::DefaultCanUnpause()
```

AST · строки 5783–5786

```
5785 Возвращает GetWorldSettings() != NULL && GetWorldSettings()->GetPauserPlayerState() == PlayerState
```

<a id="sym-1346662"></a>

## APlayerController::StartSpectatingOnly

Source/Runtime/Engine/Private/PlayerController.cpp, строка 5788 · function

```
void APlayerController::StartSpectatingOnly()
```

AST · строки 5788–5794

```
5790 Вызывает ChangeState(NAME_Spectating)
5791 Вызывает PlayerState->SetIsSpectator(true)
5792 Вызывает PlayerState->SetIsOnlyASpectator(true)
5793 Записывает в bPlayerIsWaiting значение false
```

<a id="sym-1346663"></a>

## APlayerController::EndPlayingState

Source/Runtime/Engine/Private/PlayerController.cpp, строка 5796 · function

```
void APlayerController::EndPlayingState()
```

AST · строки 5796–5802

```
5798 Если ( GetPawn() != NULL )
5800   Вызывает GetPawn()->SetRemoteViewPitch( 0.f )
```

<a id="sym-1346664"></a>

## APlayerController::BeginSpectatingState

Source/Runtime/Engine/Private/PlayerController.cpp, строка 5805 · function

```
void APlayerController::BeginSpectatingState()
```

AST · строки 5805–5814

```
5807 Если (GetPawn() != NULL && GetLocalRole() == ROLE_Authority && ShouldKeepCurrentPawnUponSpectating() == false)
5809   Вызывает UnPossess()
5812 Вызывает DestroySpectatorPawn()
5813 Вызывает SetSpectatorPawn(SpawnSpectatorPawn())
```

<a id="sym-1346665"></a>

## APlayerController::SetSpectatorPawn

Source/Runtime/Engine/Private/PlayerController.cpp, строка 5816 · function

```
void APlayerController::SetSpectatorPawn(class ASpectatorPawn * NewSpectatorPawn)
```

AST · строки 5816–5846

```
5818 Если (IsInState(NAME_Spectating))
5820   Вызывает RemovePawnTickDependency(SpectatorPawn)
5821   Записывает в SpectatorPawn значение NewSpectatorPawn
5823   Если (NewSpectatorPawn)
5826     Вызывает AttachToPawn(NewSpectatorPawn)
5827     Вызывает AddPawnTickDependency(NewSpectatorPawn)
5828     Вызывает AutoManageActiveCameraTarget(NewSpectatorPawn)
5830   Иначе
5833     Объявляет — APawn* const MyPawn = GetPawn();
5834     Вызывает AttachToPawn(MyPawn)
5835     Вызывает AddPawnTickDependency(MyPawn)
5836     Если (MyPawn)
5838       Вызывает AutoManageActiveCameraTarget(MyPawn)
5840     Иначе
5842       Вызывает AutoManageActiveCameraTarget(this)
```

<a id="sym-1346666"></a>

## APlayerController::SpawnSpectatorPawn

Source/Runtime/Engine/Private/PlayerController.cpp, строка 5848 · function

```
ASpectatorPawn * APlayerController::SpawnSpectatorPawn()
```

AST · строки 5848–5892

```
5850 Объявляет — ASpectatorPawn* SpawnedSpectator = nullptr;
5853 Если ((GetSpectatorPawn() == nullptr) && IsLocalController())
5855   Объявляет — UWorld* World = GetWorld();
5856   Если (AGameStateBase const* const GameState = World->GetGameState())
5858     Если (UClass* SpectatorClass = GameState->SpectatorClass)
5860       Объявляет — FActorSpawnParameters SpawnParams;
5861       Записывает в SpawnParams.Owner значение this
5862       Записывает в SpawnParams.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
5864       Обновляет SpawnParams.ObjectFlags операцией |= с RF_Transient
5865       Записывает в SpawnedSpectator значение World->SpawnActor<ASpectatorPawn>(SpectatorClass, GetSpawnLocation(), GetControlRotation(), SpawnParams)
5866       Если (SpawnedSpectator)
5868         Вызывает SpawnedSpectator->SetReplicates(false)
5869         Вызывает SpawnedSpectator->PossessedBy(this)
5870         Вызывает SpawnedSpectator->DispatchRestart(true)
5871         Если (SpawnedSpectator->PrimaryActorTick.bStartWithTickEnabled)
5873           Вызывает SpawnedSpectator->SetActorTickEnabled(true)
5876         Вызывает UE_LOGF(LogPlayerController, Verbose, "Spawned spectator %ls [server:%d]", *GetNameSafe(SpawnedSpectator), GetNetMode() < NM_Client)
5878       Иначе
5880         Вызывает UE_LOGF(LogPlayerController, Warning, "Failed to spawn spectator with class %ls", *GetNameSafe(SpectatorClass))
5884   Иначе
5887     Вызывает UE_LOGF(LogPlayerController, Verbose, "NULL GameState when trying to spawn spectator!")
5891 Возвращает SpawnedSpectator
```

<a id="sym-1346667"></a>

## APlayerController::DestroySpectatorPawn

Source/Runtime/Engine/Private/PlayerController.cpp, строка 5895 · function

```
void APlayerController::DestroySpectatorPawn()
```

AST · строки 5895–5907

```
5897 Если (GetSpectatorPawn())
5899   Если (GetViewTarget() == GetSpectatorPawn())
5901     Вызывает SetViewTarget(this)
5904   Вызывает GetWorld()->DestroyActor(GetSpectatorPawn())
5905   Вызывает SetSpectatorPawn(NULL)
```

<a id="sym-1346668"></a>

## APlayerController::GetPawnOrSpectator

Source/Runtime/Engine/Private/PlayerController.cpp, строка 5910 · function

```
APawn * APlayerController::GetPawnOrSpectator() const
```

AST · строки 5910–5913

```
5912 Возвращает GetPawn() ? GetPawn() : GetSpectatorPawn()
```

<a id="sym-1346669"></a>

## APlayerController::UpdateStateInputComponents

Source/Runtime/Engine/Private/PlayerController.cpp, строка 5916 · function

```
void APlayerController::UpdateStateInputComponents()
```

AST · строки 5916–5936

```
5919 Если (StateName == NAME_Inactive && IsLocalController())
5921   Если (InactiveStateInputComponent == NULL)
5923     Объявляет — static const FName InactiveStateInputComponentName("PC_InactiveStateInputComponent0");
5924     Записывает в InactiveStateInputComponent значение NewObject<UInputComponent>(this, UInputSettings::GetDefaultInputComponentClass(), InactiveStateInputComponentName)
5925     Вызывает SetupInactiveStateInputComponent(InactiveStateInputComponent)
5926     Вызывает InactiveStateInputComponent->RegisterComponent()
5927     Вызывает PushInputComponent(InactiveStateInputComponent)
5930 Иначе
5930   Если (InactiveStateInputComponent)
5932     Вызывает PopInputComponent(InactiveStateInputComponent)
5933     Вызывает InactiveStateInputComponent->DestroyComponent()
5934     Записывает в InactiveStateInputComponent значение NULL
```

<a id="sym-1346670"></a>

## APlayerController::ChangeState

Source/Runtime/Engine/Private/PlayerController.cpp, строка 5938 · function

```
void APlayerController::ChangeState(FName NewState)
```

AST · строки 5938–5966

```
5940 Если (NewState != StateName)
5943   Если (StateName == NAME_Spectating)
5945     Вызывает EndSpectatingState()
5947   Иначе
5947     Если (StateName == NAME_Playing)
5949       Вызывает EndPlayingState()
5952   Вызывает Super::ChangeState(NewState)
5955   Если (StateName == NAME_Playing)
5957     Вызывает BeginPlayingState()
5959   Иначе
5959     Если (StateName == NAME_Spectating)
5961       Вызывает BeginSpectatingState()
5964   Вызывает UpdateStateInputComponents()
```

<a id="sym-1346671"></a>

## APlayerController::BeginPlayingState

Source/Runtime/Engine/Private/PlayerController.cpp, строка 5968 · function

```
void APlayerController::BeginPlayingState()
```

AST · строки 5968–5970

```
5969 Пустое тело функции.
```

<a id="sym-1346672"></a>

## APlayerController::EndSpectatingState

Source/Runtime/Engine/Private/PlayerController.cpp, строка 5972 · function

```
void APlayerController::EndSpectatingState()
```

AST · строки 5972–5986

```
5974 Если ( PlayerState != NULL )
5976   Если ( PlayerState->IsOnlyASpectator() )
5978     Вызывает UE_LOGF(LogPlayerController, Warning, "Spectator only UPlayer* leaving spectating state")
5980   Вызывает PlayerState->SetIsSpectator(false)
5983 Записывает в bPlayerIsWaiting значение false
5985 Вызывает DestroySpectatorPawn()
```

<a id="sym-1346673"></a>

## APlayerController::BeginInactiveState

Source/Runtime/Engine/Private/PlayerController.cpp, строка 5988 · function

```
void APlayerController::BeginInactiveState()
```

AST · строки 5988–6009

```
5990 Если ( (GetPawn() != nullptr) && (GetPawn()->GetController() == this) )
5992   Вызывает GetPawn()->SetController(nullptr)
5993   Если (UE::Gameplay::CVars::bAlwaysNotifyClientOnControllerChange)
5995     Если (HasAuthority())
5998       Вызывает GetPawn()->NotifyControllerChanged()
6000     Иначе
6002       Вызывает GetPawn()->OnRep_Controller()
6006 Вызывает SetPawn(nullptr)
6008 Вызывает GetWorldTimerManager().SetTimer(TimerHandle_UnFreeze, this, &APlayerController::UnFreeze, GetMinRespawnDelay())
```

<a id="sym-1346674"></a>

## APlayerController::GetMinRespawnDelay

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6011 · function

```
float APlayerController::GetMinRespawnDelay()
```

AST · строки 6011–6020

```
6013 Объявляет — AGameStateBase const* const GameState = GetWorld()->GetGameState();
6015 Если (GameState)
6017   Возвращает GameState->GetPlayerRespawnDelay(this)
6019 Возвращает 1.0f
```

<a id="sym-1346675"></a>

## APlayerController::EndInactiveState

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6022 · function

```
void APlayerController::EndInactiveState()
```

AST · строки 6022–6024

```
6023 Пустое тело функции.
```

<a id="sym-1346676"></a>

## APlayerController::SetupInactiveStateInputComponent

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6026 · function

```
void APlayerController::SetupInactiveStateInputComponent(UInputComponent * InComponent)
```

AST · строки 6026–6032

```
6028 Вызывает check(InComponent)
6030 Вызывает InComponent->BindAxis("Spectator_Turn", this, &APlayerController::AddYawInput)
6031 Вызывает InComponent->BindAxis("Spectator_LookUp", this, &APlayerController::AddPitchInput)
```

<a id="sym-1346677"></a>

## APlayerController::PushInputComponent

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6035 · function

```
void APlayerController::PushInputComponent(UInputComponent * InInputComponent)
```

AST · строки 6035–6060

```
6037 Если (InInputComponent)
6039   Объявляет — bool bPushed = false;
6040   Вызывает CurrentInputStack.RemoveSingle(InInputComponent)
6041   Цикл — for (int32 Index = CurrentInputStack.Num() - 1; Index >= 0; --Index)
6043     Объявляет — UInputComponent* IC = CurrentInputStack[Index].Get();
6044     Если (IC == nullptr)
6046       Вызывает CurrentInputStack.RemoveAt(Index)
6048     Иначе
6048       Если (IC->Priority <= InInputComponent->Priority)
6050         Вызывает CurrentInputStack.Insert(InInputComponent, Index + 1)
6051         Записывает в bPushed значение true
6052         Выходит из ближайшего цикла или switch — break;
6055   Если (!bPushed)
6057     Вызывает CurrentInputStack.Insert(InInputComponent, 0)
```

<a id="sym-1346678"></a>

## APlayerController::PopInputComponent

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6062 · function

```
bool APlayerController::PopInputComponent(UInputComponent * InInputComponent)
```

AST · строки 6062–6073

```
6064 Если (InInputComponent)
6066   Если (CurrentInputStack.RemoveSingle(InInputComponent) > 0)
6068     Вызывает InInputComponent->ClearBindingValues()
6069     Возвращает true
6072 Возвращает false
```

<a id="sym-1346679"></a>

## APlayerController::IsInputComponentInStack

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6075 · function

```
bool APlayerController::IsInputComponentInStack(const UInputComponent * InInputComponent) const
```

AST · строки 6075–6078

```
6077 Возвращает InInputComponent && CurrentInputStack.Contains(InInputComponent)
```

<a id="sym-1346680"></a>

## APlayerController::AddPitchInput

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6080 · function

```
void APlayerController::AddPitchInput(float Val)
```

AST · строки 6080–6083

```
6082 Обновляет RotationInput.Pitch операцией += с !IsLookInputIgnored() ? Val * (GetDefault<UInputSettings>()->bEnableLegacyInputScales ? InputPitchScale_DEPRECATED : 1.0f) : 0.0f
```

<a id="sym-1346681"></a>

## APlayerController::AddYawInput

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6085 · function

```
void APlayerController::AddYawInput(float Val)
```

AST · строки 6085–6088

```
6087 Обновляет RotationInput.Yaw операцией += с !IsLookInputIgnored() ? Val * (GetDefault<UInputSettings>()->bEnableLegacyInputScales ? InputYawScale_DEPRECATED : 1.0f) : 0.0f
```

<a id="sym-1346682"></a>

## APlayerController::AddRollInput

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6090 · function

```
void APlayerController::AddRollInput(float Val)
```

AST · строки 6090–6093

```
6092 Обновляет RotationInput.Roll операцией += с !IsLookInputIgnored() ? Val * (GetDefault<UInputSettings>()->bEnableLegacyInputScales ? InputRollScale_DEPRECATED : 1.0f) : 0.0f
```

<a id="sym-1346683"></a>

## APlayerController::IsInputKeyDown

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6095 · function

```
bool APlayerController::IsInputKeyDown(const FKey Key) const
```

AST · строки 6095–6098

```
6097 Возвращает (PlayerInput ? PlayerInput->IsPressed(Key) : false)
```

<a id="sym-1346684"></a>

## APlayerController::WasInputKeyJustPressed

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6100 · function

```
bool APlayerController::WasInputKeyJustPressed(const FKey Key) const
```

AST · строки 6100–6103

```
6102 Возвращает (PlayerInput ? PlayerInput->WasJustPressed(Key) : false)
```

<a id="sym-1346685"></a>

## APlayerController::WasInputKeyJustReleased

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6105 · function

```
bool APlayerController::WasInputKeyJustReleased(const FKey Key) const
```

AST · строки 6105–6108

```
6107 Возвращает (PlayerInput ? PlayerInput->WasJustReleased(Key) : false)
```

<a id="sym-1346686"></a>

## APlayerController::GetInputAnalogKeyState

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6110 · function

```
float APlayerController::GetInputAnalogKeyState(const FKey Key) const
```

AST · строки 6110–6113

```
6112 Возвращает (PlayerInput ? PlayerInput->GetKeyValue(Key) : 0.f)
```

<a id="sym-1346687"></a>

## APlayerController::GetInputVectorKeyState

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6115 · function

```
FVector APlayerController::GetInputVectorKeyState(const FKey Key) const
```

AST · строки 6115–6118

```
6117 Возвращает (PlayerInput ? PlayerInput->GetRawVectorKeyValue(Key) : FVector())
```

<a id="sym-1346688"></a>

## APlayerController::GetInputTouchState

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6120 · function

```
void APlayerController::GetInputTouchState(ETouchIndex::Type FingerIndex,float & LocationX,float & LocationY,bool & bIsCurrentlyPressed) const
```

AST · строки 6120–6144

```
6122 Объявляет — using namespace UE;
6124 Если (PlayerInput)
6126   Если (FingerIndex < EKeys::NUM_TOUCH_KEYS)
6128     Объявляет — const FTouchState& State = PlayerInput->GetTouchStates()[FingerIndex];
6129     Записывает в LocationX значение State.ViewportRelativeLocation.X
6130     Записывает в LocationY значение State.ViewportRelativeLocation.Y
6131     Записывает в bIsCurrentlyPressed значение State.Pressure != 0
6133   Иначе
6135     Записывает в bIsCurrentlyPressed значение false
6136     Вызывает UE_LOGF(LogPlayerController, Warning, "Requesting information for invalid finger index.")
6139 Иначе
6141   Записывает в LocationX значение LocationY = 0.f
6142   Записывает в bIsCurrentlyPressed значение false
```

<a id="sym-1346689"></a>

## APlayerController::GetInputTouchState

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6145 · function

```
void APlayerController::GetInputTouchState(ETouchIndex::Type FingerIndex,double & LocationX,double & LocationY,bool & bIsCurrentlyPressed) const
```

AST · строки 6145–6151

```
6147 Объявляет — float X = (float)LocationX, Y = (float)LocationY;
6148 Вызывает GetInputTouchState(FingerIndex, X, Y, bIsCurrentlyPressed)
6149 Записывает в LocationX значение X
6150 Записывает в LocationY значение Y
```

<a id="sym-1346690"></a>

## APlayerController::GetInputMotionState

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6153 · function

```
void APlayerController::GetInputMotionState(FVector & Tilt,FVector & RotationRate,FVector & Gravity,FVector & Acceleration) const
```

AST · строки 6153–6159

```
6155 Записывает в Tilt значение GetInputVectorKeyState(EKeys::Tilt)
6156 Записывает в RotationRate значение GetInputVectorKeyState(EKeys::RotationRate)
6157 Записывает в Gravity значение GetInputVectorKeyState(EKeys::Gravity)
6158 Записывает в Acceleration значение GetInputVectorKeyState(EKeys::Acceleration)
```

<a id="sym-1346691"></a>

## APlayerController::GetInputKeyTimeDown

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6161 · function

```
float APlayerController::GetInputKeyTimeDown(const FKey Key) const
```

AST · строки 6161–6164

```
6163 Возвращает (PlayerInput ? PlayerInput->GetTimeDown(Key) : 0.f)
```

<a id="sym-1346692"></a>

## APlayerController::GetMousePosition

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6166 · function

```
bool APlayerController::GetMousePosition(float & LocationX,float & LocationY) const
```

AST · строки 6166–6185

```
6168 Объявляет — bool bGotMousePosition = false;
6169 Объявляет — ULocalPlayer* LocalPlayer = Cast<ULocalPlayer>(Player);
6171 Если (LocalPlayer && LocalPlayer->ViewportClient)
6173   Объявляет — FVector2D MousePosition;
6175   Записывает в bGotMousePosition значение LocalPlayer->ViewportClient->GetMousePosition(MousePosition)
6177   Если (bGotMousePosition)
6179     Записывает в LocationX значение MousePosition.X
6180     Записывает в LocationY значение MousePosition.Y
6184 Возвращает bGotMousePosition
```

<a id="sym-1346693"></a>

## APlayerController::GetMousePosition

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6186 · function

```
bool APlayerController::GetMousePosition(double & LocationX,double & LocationY) const
```

AST · строки 6186–6196

```
6188 Объявляет — float X, Y;
6189 Если (GetMousePosition(X, Y))
6191   Записывает в LocationX значение X
6192   Записывает в LocationY значение Y
6193   Возвращает true
6195 Возвращает false
```

<a id="sym-1346694"></a>

## APlayerController::GetInputMouseDelta

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6198 · function

```
void APlayerController::GetInputMouseDelta(float & DeltaX,float & DeltaY) const
```

AST · строки 6198–6209

```
6200 Если (PlayerInput)
6202   Записывает в DeltaX значение PlayerInput->GetKeyValue(EKeys::MouseX)
6203   Записывает в DeltaY значение PlayerInput->GetKeyValue(EKeys::MouseY)
6205 Иначе
6207   Записывает в DeltaX значение DeltaY = 0.f
```

<a id="sym-1346695"></a>

## APlayerController::GetInputMouseDelta

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6211 · function

```
void APlayerController::GetInputMouseDelta(double & DeltaX,double & DeltaY) const
```

AST · строки 6211–6217

```
6213 Объявляет — float DX, DY;
6214 Вызывает GetInputMouseDelta(DX, DY)
6215 Записывает в DeltaX значение DX
6216 Записывает в DeltaY значение DY
```

<a id="sym-1346696"></a>

## APlayerController::GetInputAnalogStickState

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6219 · function

```
void APlayerController::GetInputAnalogStickState(EControllerAnalogStick::Type WhichStick,float & StickX,float & StickY) const
```

AST · строки 6219–6244

```
6221 Если (PlayerInput)
6223   Выбор ветви — switch (WhichStick)
6225     Ветка EControllerAnalogStick::CAS_LeftStick
6226       Записывает в StickX значение PlayerInput->GetKeyValue(EKeys::Gamepad_LeftX)
6227       Записывает в StickY значение PlayerInput->GetKeyValue(EKeys::Gamepad_LeftY)
6228       Выходит из ближайшего цикла или switch — break;
6230     Ветка EControllerAnalogStick::CAS_RightStick
6231       Записывает в StickX значение PlayerInput->GetKeyValue(EKeys::Gamepad_RightX)
6232       Записывает в StickY значение PlayerInput->GetKeyValue(EKeys::Gamepad_RightY)
6233       Выходит из ближайшего цикла или switch — break;
6235     Ветка default
6236       Записывает в StickX значение 0.f
6237       Записывает в StickY значение 0.f
6240 Иначе
6242   Записывает в StickX значение StickY = 0.f
```

<a id="sym-1346697"></a>

## APlayerController::GetInputAnalogStickState

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6245 · function

```
void APlayerController::GetInputAnalogStickState(EControllerAnalogStick::Type WhichStick,double & StickX,double & StickY) const
```

AST · строки 6245–6251

```
6247 Объявляет — float DX, DY;
6248 Вызывает GetInputAnalogStickState(WhichStick, DX, DY)
6249 Записывает в StickX значение DX
6250 Записывает в StickY значение DY
```

<a id="sym-1346698"></a>

## APlayerController::EnableInput

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6253 · function

```
void APlayerController::EnableInput(class APlayerController * PlayerController)
```

AST · строки 6253–6263

```
6255 Если (PlayerController == this || PlayerController == NULL)
6257   Записывает в bInputEnabled значение true
6259 Иначе
6261   Вызывает UE_LOGF(LogPlayerController, Error, "EnableInput can only be specified on a PlayerController for itself")
```

<a id="sym-1346699"></a>

## APlayerController::DisableInput

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6265 · function

```
void APlayerController::DisableInput(class APlayerController * PlayerController)
```

AST · строки 6265–6275

```
6267 Если (PlayerController == this || PlayerController == NULL)
6269   Записывает в bInputEnabled значение false
6271 Иначе
6273   Вызывает UE_LOGF(LogPlayerController, Error, "DisableInput can only be specified on a PlayerController for itself")
```

<a id="sym-1346700"></a>

## APlayerController::ActivateTouchInterface

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6278 · function

```
void APlayerController::ActivateTouchInterface(UTouchInterface * NewTouchInterface)
```

AST · строки 6278–6303

```
6280 Записывает в CurrentTouchInterface значение NewTouchInterface
6281 Если (NewTouchInterface)
6283   Если (!VirtualJoystick.IsValid())
6285     Вызывает CreateTouchInterface()
6287   Иначе
6289     Вызывает NewTouchInterface->Activate(VirtualJoystick)
6292 Иначе
6292   Если (VirtualJoystick.IsValid())
6294     Объявляет — ULocalPlayer* LocalPlayer = Cast<ULocalPlayer>(Player);
6295     Если (LocalPlayer && LocalPlayer->ViewportClient)
6297       Вызывает LocalPlayer->ViewportClient->RemoveViewportWidgetContent(VirtualJoystick.ToSharedRef())
6300     Вызывает FlushPressedKeys()
6301     Записывает в VirtualJoystick значение NULL
```

<a id="sym-1346701"></a>

## APlayerController::SetVirtualJoystickVisibility

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6305 · function

```
void APlayerController::SetVirtualJoystickVisibility(bool bVisible)
```

AST · строки 6305–6311

```
6307 Если (VirtualJoystick.IsValid())
6309   Вызывает VirtualJoystick->SetJoystickVisibility(bVisible, false)
```

<a id="sym-1346702"></a>

## FInputModeDataBase::SetFocusAndLocking

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6313 · function

```
void FInputModeDataBase::SetFocusAndLocking(FReply & SlateOperations,TSharedPtr<SWidget> InWidgetToFocus,bool bLockMouseToViewport,TSharedRef<SViewport> InViewportWidget) const
```

AST · строки 6313–6328

```
6315 Если (InWidgetToFocus.IsValid())
6317   Вызывает SlateOperations.SetUserFocus(InWidgetToFocus.ToSharedRef())
6320 Если (bLockMouseToViewport)
6322   Вызывает SlateOperations.LockMouseToWidget(InViewportWidget)
6324 Иначе
6326   Вызывает SlateOperations.ReleaseMouseLock()
```

<a id="sym-1346703"></a>

## FInputModeDataBase::GetDebugDisplayName

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6331 · function

```
const FString & FInputModeDataBase::GetDebugDisplayName() const
```

Границы Ctags · строки 6331–6335

```
6333 Объявляет — static const FString DisplayName = "Base";
6334 Возвращает DisplayName
```

<a id="sym-1346704"></a>

## FInputModeUIOnly::~FInputModeUIOnly

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6338 · prototype

```
FInputModeUIOnly::~FInputModeUIOnly()
```

Явное объявление · строки 6338–6338

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1346705"></a>

## FInputModeUIOnly::SetWidgetToFocus

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6340 · function

```
FInputModeUIOnly & FInputModeUIOnly::SetWidgetToFocus(TSharedPtr<SWidget> InWidgetToFocus)
```

Границы Ctags · строки 6340–6350

```
6342 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
6343   Если (InWidgetToFocus.IsValid() && !InWidgetToFocus->SupportsKeyboardFocus())
6345     Вызывает UE_LOGF(LogPlayerController, Error, "InputMode:UIOnly - Attempting to focus Non-Focusable widget %ls!", *InWidgetToFocus->ToString())
6348 Записывает в WidgetToFocus значение InWidgetToFocus
6349 Возвращает *this
```

<a id="sym-1346706"></a>

## FInputModeUIOnly::FInputModeUIOnly

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6352 · function

```
FInputModeUIOnly::FInputModeUIOnly()
```

AST · строки 6352–6356

```
6353 Инициализирует — : WidgetToFocus() , MouseLockMode(EMouseLockMode::LockInFullscreen)
6355 Пустое тело функции.
```

<a id="sym-1346707"></a>

## FInputModeUIOnly::SetLockMouseToViewportBehavior

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6358 · function

```
FInputModeUIOnly & FInputModeUIOnly::SetLockMouseToViewportBehavior(EMouseLockMode InMouseLockMode)
```

Границы Ctags · строки 6358–6362

```
6360 Записывает в MouseLockMode значение InMouseLockMode
6361 Возвращает *this
```

<a id="sym-1346708"></a>

## FInputModeUIOnly::GetDebugDisplayName

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6365 · function

```
const FString & FInputModeUIOnly::GetDebugDisplayName() const
```

Границы Ctags · строки 6365–6369

```
6367 Объявляет — static const FString DebugName = "UI Only (Input will only be consumed by the UI, not the player!)";
6368 Возвращает DebugName
```

<a id="sym-1346709"></a>

## FInputModeUIOnly::ApplyInputMode

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6372 · function

```
void FInputModeUIOnly::ApplyInputMode(FReply & SlateOperations,class UGameViewportClient & GameViewportClient) const
```

AST · строки 6372–6387

```
6374 Объявляет — TSharedPtr<SViewport> ViewportWidget = GameViewportClient.GetGameViewportWidget();
6375 Если (ViewportWidget.IsValid())
6377   Объявляет — const bool bLockMouseToViewport = MouseLockMode == EMouseLockMode::LockAlways || (MouseLockMode == EMouseLockMode::LockInFullscreen && GameViewportClient.IsExclusiveFullscreenViewport());
6379   Вызывает SetFocusAndLocking(SlateOperations, WidgetToFocus, bLockMouseToViewport, ViewportWidget.ToSharedRef())
6381   Вызывает SlateOperations.ReleaseMouseCapture()
6383   Вызывает GameViewportClient.SetMouseLockMode(MouseLockMode)
6384   Вызывает GameViewportClient.SetIgnoreInput(true)
6385   Вызывает GameViewportClient.SetMouseCaptureMode(EMouseCaptureMode::NoCapture)
```

<a id="sym-1346710"></a>

## FInputModeGameAndUI::FInputModeGameAndUI

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6389 · function

```
FInputModeGameAndUI::FInputModeGameAndUI()
```

AST · строки 6389–6394

```
6390 Инициализирует — : WidgetToFocus() , MouseLockMode(EMouseLockMode::DoNotLock) , bHideCursorDuringCapture(true)
6393 Пустое тело функции.
```

<a id="sym-1346711"></a>

## FInputModeGameAndUI::~FInputModeGameAndUI

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6396 · prototype

```
FInputModeGameAndUI::~FInputModeGameAndUI()
```

Явное объявление · строки 6396–6396

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1346712"></a>

## FInputModeGameAndUI::ApplyInputMode

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6398 · function

```
void FInputModeGameAndUI::ApplyInputMode(FReply & SlateOperations,class UGameViewportClient & GameViewportClient) const
```

AST · строки 6398–6414

```
6400 Объявляет — TSharedPtr<SViewport> ViewportWidget = GameViewportClient.GetGameViewportWidget();
6401 Если (ViewportWidget.IsValid())
6403   Объявляет — const bool bLockMouseToViewport = MouseLockMode == EMouseLockMode::LockAlways || (MouseLockMode == EMouseLockMode::LockInFullscreen && GameViewportClient.IsExclusiveFullscreenViewport());
6405   Вызывает SetFocusAndLocking(SlateOperations, WidgetToFocus, bLockMouseToViewport, ViewportWidget.ToSharedRef())
6407   Вызывает SlateOperations.ReleaseMouseCapture()
6409   Вызывает GameViewportClient.SetMouseLockMode(MouseLockMode)
6410   Вызывает GameViewportClient.SetIgnoreInput(false)
6411   Вызывает GameViewportClient.SetHideCursorDuringCapture(bHideCursorDuringCapture)
6412   Вызывает GameViewportClient.SetMouseCaptureMode(EMouseCaptureMode::CaptureDuringMouseDown)
```

<a id="sym-1346713"></a>

## FInputModeGameAndUI::GetDebugDisplayName

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6417 · function

```
const FString & FInputModeGameAndUI::GetDebugDisplayName() const
```

Границы Ctags · строки 6417–6421

```
6419 Объявляет — static const FString DisplayName = "Game and UI";
6420 Возвращает DisplayName
```

<a id="sym-1346714"></a>

## FInputModeGameOnly::FInputModeGameOnly

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6424 · function

```
FInputModeGameOnly::FInputModeGameOnly()
```

AST · строки 6424–6427

```
6425 Инициализирует — : bConsumeCaptureMouseDown(true)
6426 Пустое тело функции.
```

<a id="sym-1346715"></a>

## FInputModeGameOnly::~FInputModeGameOnly

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6429 · prototype

```
FInputModeGameOnly::~FInputModeGameOnly()
```

Явное объявление · строки 6429–6429

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1346716"></a>

## FInputModeGameOnly::GetDebugDisplayName

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6432 · function

```
const FString & FInputModeGameOnly::GetDebugDisplayName() const
```

Границы Ctags · строки 6432–6436

```
6434 Объявляет — static const FString DisplayName = "Game Only (Input will only be consumed by the player, not UI)";
6435 Возвращает DisplayName
```

<a id="sym-1346717"></a>

## FInputModeGameOnly::ApplyInputMode

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6439 · function

```
void FInputModeGameOnly::ApplyInputMode(FReply & SlateOperations,class UGameViewportClient & GameViewportClient) const
```

AST · строки 6439–6452

```
6441 Объявляет — TSharedPtr<SViewport> ViewportWidget = GameViewportClient.GetGameViewportWidget();
6442 Если (ViewportWidget.IsValid())
6444   Объявляет — TSharedRef<SViewport> ViewportWidgetRef = ViewportWidget.ToSharedRef();
6445   Вызывает SlateOperations.UseHighPrecisionMouseMovement(ViewportWidgetRef)
6446   Вызывает SlateOperations.SetUserFocus(ViewportWidgetRef)
6447   Вызывает SlateOperations.LockMouseToWidget(ViewportWidgetRef)
6448   Вызывает GameViewportClient.SetMouseLockMode(EMouseLockMode::LockOnCapture)
6449   Вызывает GameViewportClient.SetIgnoreInput(false)
6450   Вызывает GameViewportClient.SetMouseCaptureMode(bConsumeCaptureMouseDown ? EMouseCaptureMode::CapturePermanently : EMouseCaptureMode::CapturePermanently_IncludingInitialMouseDown)
```

<a id="sym-1346718"></a>

## APlayerController::SetInputMode

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6454 · function

```
void APlayerController::SetInputMode(const FInputModeDataBase & InData)
```

AST · строки 6454–6468

```
6456 Объявляет — UGameViewportClient* GameViewportClient = GetWorld()->GetGameViewport();
6457 Объявляет — ULocalPlayer* LocalPlayer = Cast< ULocalPlayer >( Player );
6458 Если ( GameViewportClient && LocalPlayer )
6460   Вызывает InData.ApplyInputMode( LocalPlayer->GetSlateOperations(), *GameViewportClient )
6461   Записывает в bShouldFlushInputWhenViewportFocusChanges значение InData.ShouldFlushInputOnViewportFocus()
6464   Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
6465     Записывает в CurrentInputModeDebugString значение InData.GetDebugDisplayName()
```

<a id="sym-1346719"></a>

## APlayerController::GetCurrentInputModeDebugString

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6471 · function

```
const FString & APlayerController::GetCurrentInputModeDebugString() const
```

Границы Ctags · строки 6471–6474

```
6473 Возвращает CurrentInputModeDebugString
```

<a id="sym-1346720"></a>

## APlayerController::UpdateCameraManager

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6477 · function

```
void APlayerController::UpdateCameraManager(float DeltaSeconds)
```

AST · строки 6477–6494

```
6479 Ветка препроцессора — #if UE_SERVER && UE_AUTORTFM && UE_WITH_REMOTE_OBJECT_HANDLE
6480   Если (!AutoRTFM::IsClosed())
6482     Если (PlayerCameraManager.GetResidence() != EResidence::Local)
6484       Вызывает UE_LOGF(LogPlayerController, VeryVerbose, "%s: Skipping due to PlayerCameraManager being non-local", __FUNCTION__)
6485       Завершает вызов без значения
6490 Если (PlayerCameraManager)
6492   Вызывает PlayerCameraManager->UpdateCamera(DeltaSeconds)
```

<a id="sym-1346721"></a>

## APlayerController::BuildHiddenComponentList

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6496 · function

```
void APlayerController::BuildHiddenComponentList(const FVector & ViewLocation,TSet<FPrimitiveComponentId> & HiddenComponentsOut)
```

AST · строки 6496–6556

```
6499 Вызывает check(bRenderPrimitiveComponents)
6502 Вызывает UpdateHiddenActors(ViewLocation)
6504 Цикл — for (int32 ActorIndex = 0; ActorIndex < HiddenActors.Num(); ++ActorIndex)
6506   Объявляет — AActor* HiddenActor = HiddenActors[ActorIndex];
6507   Если (HiddenActor != NULL)
6509     Объявляет — TInlineComponentArray<UPrimitiveComponent*> Components;
6510     Вызывает HiddenActor->GetComponents(Components)
6512     Цикл — for (int32 ComponentIndex = 0; ComponentIndex < Components.Num(); ComponentIndex++)
6514       Объявляет — UPrimitiveComponent* PrimitiveComponent = Components[ComponentIndex];
6515       Если (PrimitiveComponent->IsRegistered())
6517         Вызывает HiddenComponentsOut.Add(PrimitiveComponent->GetPrimitiveSceneId())
6519         Перебор — for (USceneComponent* AttachedChild : PrimitiveComponent->GetAttachChildren())
6521           Объявляет — UPrimitiveComponent* AttachChildPC = Cast<UPrimitiveComponent>(AttachedChild);
6522           Если (AttachChildPC && AttachChildPC->IsRegistered())
6524             Вызывает HiddenComponentsOut.Add(AttachChildPC->GetPrimitiveSceneId())
6530   Иначе
6532     Вызывает HiddenActors.RemoveAt(ActorIndex)
6533     Операция — ActorIndex--
6538 Вызывает HiddenComponentsOut.Reserve(HiddenComponentsOut.Num() + HiddenPrimitiveComponents.Num())
6539 Цикл — for (int32 ComponentIndx = HiddenPrimitiveComponents.Num() - 1; ComponentIndx >= 0; --ComponentIndx)
6541   Если (UPrimitiveComponent* Component = HiddenPrimitiveComponents[ComponentIndx].Get())
6543     Если (Component->IsRegistered())
6545       Вызывает HiddenComponentsOut.Add(Component->GetPrimitiveSceneId())
6548   Иначе
6550     Вызывает HiddenPrimitiveComponents.RemoveAtSwap(ComponentIndx)
6555 Вызывает UpdateHiddenComponents(ViewLocation, HiddenComponentsOut)
```

<a id="sym-1346722"></a>

## APlayerController::ClientRepObjRef_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6560 · function

```
void APlayerController::ClientRepObjRef_Implementation(UObject * Object)
```

AST · строки 6560–6563

```
6562 Вызывает UE_LOGF(LogPlayerController, Warning, "APlayerController::ClientRepObjRef repped: %ls", Object ? *Object->GetName() : TEXT("NULL") )
```

<a id="sym-1346723"></a>

## FDynamicForceFeedbackDetails::Update

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6567 · function

```
void FDynamicForceFeedbackDetails::Update(FForceFeedbackValues & Values) const
```

AST · строки 6567–6585

```
6569 Если (bAffectsLeftLarge)
6571   Записывает в Values.LeftLarge значение FMath::Clamp(Intensity, Values.LeftLarge, 1.f)
6573 Если (bAffectsLeftSmall)
6575   Записывает в Values.LeftSmall значение FMath::Clamp(Intensity, Values.LeftSmall, 1.f)
6577 Если (bAffectsRightLarge)
6579   Записывает в Values.RightLarge значение FMath::Clamp(Intensity, Values.RightLarge, 1.f)
6581 Если (bAffectsRightSmall)
6583   Записывает в Values.RightSmall значение FMath::Clamp(Intensity, Values.RightSmall, 1.f)
```

<a id="sym-1346724"></a>

## APlayerController::OnServerStartedVisualLogger_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6589 · function

```
void APlayerController::OnServerStartedVisualLogger_Implementation(bool bIsLogging)
```

AST · строки 6589–6595

```
6591 Ветка препроцессора — #if ENABLE_VISUAL_LOG
6592   Вызывает FVisualLogger::Get().SetIsRecordingOnServer(bIsLogging)
6593   Вызывает ClientMessage(FString::Printf(TEXT("Visual Loggger is %s."), FVisualLogger::Get().IsRecordingOnServer() ? TEXT("now recording") : TEXT("disabled")))
```

<a id="sym-1346725"></a>

## APlayerController::ShouldPerformFullTickWhenPaused

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6599 · function

```
bool APlayerController::ShouldPerformFullTickWhenPaused() const
```

AST · строки 6599–6604

```
6601 Возвращает bShouldPerformFullTickWhenPaused || (/*bIsInVr =*/GEngine->StereoRenderingDevice.IsValid() && GEngine->StereoRenderingDevice->IsStereoEnabled() && GEngine->XRSystem.IsValid() && GEngine->XRSystem->GetHMDDevice() && GEngine->XRSystem->GetHMDDevice()->IsHMDConnected())
```

<a id="sym-1346726"></a>

## APlayerController::IncludeInNetConditionGroup

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6606 · function

```
void APlayerController::IncludeInNetConditionGroup(FName NetGroup)
```

AST · строки 6606–6613

```
6608 Вызывает checkf(!UE::Net::IsSpecialNetConditionGroup(NetGroup), TEXT("Cannot add a player to special netcondition group %s manually. This group membership is managed by the network engine automatically."), *NetGroup.ToString())
6609 Вызывает checkf(!NetGroup.IsNone(), TEXT("Invalid netcondition group: NONE"))
6610 Вызывает NetConditionGroups.AddUnique(NetGroup)
6612 Вызывает UE::Net::FReplicationSystemUtil::UpdateSubObjectGroupMemberships(this)
```

<a id="sym-1346727"></a>

## APlayerController::RemoveFromNetConditionGroup

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6615 · function

```
void APlayerController::RemoveFromNetConditionGroup(FName NetGroup)
```

AST · строки 6615–6619

```
6617 Вызывает NetConditionGroups.RemoveSingleSwap(NetGroup)
6618 Вызывает UE::Net::FReplicationSystemUtil::RemoveSubObjectGroupMembership(this, NetGroup)
```

<a id="sym-1346728"></a>

## APlayerController::OnReplicationStartedForIris

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6622 · function

```
void APlayerController::OnReplicationStartedForIris(const FOnReplicationStartedParams & Params)
```

AST · строки 6622–6634

```
6624 Объявляет — using namespace UE::Net;
6626 Вызывает Super::OnReplicationStartedForIris(Params)
6629 Объявляет — static constexpr float PlayerControllerStaticPriority = 100.f;
6630 Вызывает FReplicationSystemUtil::SetStaticPriority(this, PlayerControllerStaticPriority)
6633 Вызывает FReplicationSystemUtil::UpdateSubObjectGroupMemberships(this)
```

<a id="sym-1346729"></a>

## APlayerController::ExecuteAsyncPhysicsCommand

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6636 · function

```
void APlayerController::ExecuteAsyncPhysicsCommand(const FAsyncPhysicsTimestamp & AsyncPhysicsTimestamp,UObject * OwningObject,const TFunction<void ()> & Command,const bool bEnableResim)
```

AST · строки 6636–6646

```
6638 Если (UWorld* World = GetWorld())
6640   Если (FPhysScene* PhysScene = World->GetPhysicsScene())
6642     Объявляет — const int32 PhysicsStep = IsLocalController() ? AsyncPhysicsTimestamp.LocalFrame : AsyncPhysicsTimestamp.ServerFrame;
6643     Вызывает PhysScene->EnqueueAsyncPhysicsCommand(PhysicsStep, OwningObject, Command, bEnableResim)
```

<a id="sym-1346730"></a>

## APlayerController::GetPhysicsTimestamp

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6648 · function

```
FAsyncPhysicsTimestamp APlayerController::GetPhysicsTimestamp()
```

AST · строки 6648–6667

```
6650 Объявляет — using namespace Chaos;
6652 Объявляет — FAsyncPhysicsTimestamp Timestamp;
6654 Если (UWorld* World = GetWorld())
6656   Если (FPhysScene* PhysScene = World->GetPhysicsScene())
6658     Если (FPhysicsSolverBase* Solver = static_cast<FPhysicsSolverBase*>(PhysScene->GetSolver()))
6660       Записывает в Timestamp.LocalFrame значение Solver->GetMarshallingManager().GetInternalStep_External()
6661       Записывает в Timestamp.ServerFrame значение Timestamp.LocalFrame + NetworkPhysicsTickOffset
6666 Возвращает Timestamp
```

<a id="sym-1346731"></a>

## APlayerController::GetClientHandshakeId

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6669 · function

```
uint32 APlayerController::GetClientHandshakeId() const
```

AST · строки 6669–6672

```
6671 Возвращает ClientHandshakeId
```

<a id="sym-1346732"></a>

## APlayerController::SetClientHandshakeId

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6674 · function

```
void APlayerController::SetClientHandshakeId(uint32 InClientHandshakeId)
```

Выполняет присваивание ClientHandshakeId из InClientHandshakeId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 6674–6677

```
6676 Записывает в ClientHandshakeId значение InClientHandshakeId
```

<a id="sym-1346733"></a>

## APlayerController::SetTickOffsetBufferTime

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6679 · function

```
void APlayerController::SetTickOffsetBufferTime(float NewBufferTime)
```

AST · строки 6679–6682

```
6681 Записывает в TickOffsetBufferTime значение FMath::Max(0.0f, NewBufferTime)
```

<a id="sym-1346734"></a>

## APlayerController::UpdateServerAsyncPhysicsTickOffset

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6684 · function

```
void APlayerController::UpdateServerAsyncPhysicsTickOffset()
```

AST · строки 6684–6695

```
6686 Если (NetworkPhysicsCvars::TickOffsetUpdateIntervalTime <= 0 || TickOffsetSyncCountdown < (NetworkPhysicsCvars::TickOffsetUpdateIntervalTime * 0.001f))
6688   Завершает вызов без значения
6690 Записывает в TickOffsetSyncCountdown значение 0.0f
6692 Объявляет — FAsyncPhysicsTimestamp Timestamp = GetPhysicsTimestamp();
6693 Записывает в Timestamp.ServerFrame значение bNetworkPhysicsTickOffsetAssigned ? Timestamp.ServerFrame : INDEX_NONE
6694 Вызывает ServerSendLatestAsyncPhysicsTimestamp(Timestamp)
```

<a id="sym-1346735"></a>

## APlayerController::ServerSendLatestAsyncPhysicsTimestamp_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6697 · function

```
void APlayerController::ServerSendLatestAsyncPhysicsTimestamp_Implementation(FAsyncPhysicsTimestamp Timestamp)
```

AST · строки 6697–6776

```
6699 Вызывает ensure(UPhysicsSettings::Get()->PhysicsPrediction.bEnablePhysicsPrediction)
6702 Объявляет — float AsyncFixedTimeStepSize = UPhysicsSettings::Get()->AsyncFixedTimeStepSize;
6704 Если (UWorld* World = GetWorld())
6706   Если (FPhysScene* PhysScene = World->GetPhysicsScene())
6708     Если (Chaos::FPhysicsSolver* Solver = PhysScene->GetSolver())
6711       Записывает в AsyncFixedTimeStepSize значение Solver->GetAsyncDeltaTime()
6716 Если (FMath::IsNearlyZero(AsyncFixedTimeStepSize))
6718   Завершает вызов без значения
6722 Объявляет — FAsyncPhysicsTimestamp ActualTimestamp = GetPhysicsTimestamp();
6723 Объявляет — const int32 BufferTickSize = FMath::CeilToInt((TickOffsetBufferTime * 0.001f) / AsyncFixedTimeStepSize);
6724 Обновляет ActualTimestamp.ServerFrame операцией += с BufferTickSize
6727 Объявляет — const int32 PredictedServerFrame = Timestamp.ServerFrame;
6728 Обновляет bNetworkPhysicsTickOffsetAssigned операцией |= с PredictedServerFrame != INDEX_NONE
6730 Объявляет — const float CurrentTime = GetWorld()->GetTimeSeconds();
6731 Объявляет — const int32 TimestampDiff = FMath::Abs(PredictedServerFrame - ActualTimestamp.ServerFrame);
6732 Объявляет — const float TimestampTimeDiff = TimestampDiff * AsyncFixedTimeStepSize;
6733 Записывает в NetworkPhysicsTickOffsetDesyncAccumulatedTime значение (TimestampDiff == 0) ? CurrentTime : NetworkPhysicsTickOffsetDesyncAccumulatedTime
6737 Если (!bNetworkPhysicsTickOffsetAssigned || TimestampTimeDiff > (NetworkPhysicsCvars::TickOffsetCorrectionSizeTimeLimit * 0.001f) || CurrentTime - NetworkPhysicsTickOffsetDesyncAccumulatedTime > (NetworkPhysicsCvars::TickOffsetCorrectionTimeLimit * 0.001f))
6741   Записывает в Timestamp.ServerFrame значение ActualTimestamp.ServerFrame
6742   Записывает в NetworkPhysicsTickOffsetDesyncAccumulatedTime значение CurrentTime
6744   Ветка препроцессора — #if DEBUG_NETWORK_PHYSICS
6745     Вызывает UE_LOGF(LogPlayerController, Log, "APlayerController::ServerSendLatestAsyncPhysicsTimestamp_Implementation. Sync physics tick with client. ClientFrame: %d, ServerFrame: %d, BufferSize: %d, PredictedFrame: %d)" , Timestamp.LocalFrame, Timestamp.ServerFrame, BufferTickSize, PredictedServerFrame)
6749   Вызывает ClientSetupNetworkPhysicsTimestamp(Timestamp)
6757 Если (bNetworkPhysicsTickOffsetAssigned)
6761   Объявляет — int32 CurrentFrameBufferOffset = Timestamp.ServerFrame - ActualTimestamp.ServerFrame;
6763   Если (NetworkPhysicsCvars::TimeDilationEscalation == false)
6765     Записывает в CurrentFrameBufferOffset значение FMath::Clamp(CurrentFrameBufferOffset, -1, 1)
6769   Объявляет — const float TimeDilationDecay = FMath::Clamp(1.0f - (NetworkPhysicsCvars::TimeDilationEscalationDecay * FMath::Abs(CurrentFrameBufferOffset)), NetworkPhysicsCvars::TimeDilationEscalationDecayMax, 1.0f);
6770   Объявляет — float CalculatedTimeDilation = 1.0f + ((NetworkPhysicsCvars::TimeDilationAmount * -CurrentFrameBufferOffset) * TimeDilationDecay);
6771   Записывает в CalculatedTimeDilation значение FMath::Clamp(CalculatedTimeDilation, NetworkPhysicsCvars::TimeDilationMin, NetworkPhysicsCvars::TimeDilationMax)
6773   Вызывает ClientAckTimeDilation(CalculatedTimeDilation, ActualTimestamp.LocalFrame)
```

<a id="sym-1346736"></a>

## APlayerController::ClientSetupNetworkPhysicsTimestamp_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6778 · function

```
void APlayerController::ClientSetupNetworkPhysicsTimestamp_Implementation(FAsyncPhysicsTimestamp Timestamp)
```

AST · строки 6778–6790

```
6780 Вызывает ensure(UPhysicsSettings::Get()->PhysicsPrediction.bEnablePhysicsPrediction)
6783 Записывает в bNetworkPhysicsTickOffsetAssigned значение true
6784 Записывает в NetworkPhysicsTickOffset значение Timestamp.ServerFrame - Timestamp.LocalFrame
6786 Ветка препроцессора — #if DEBUG_NETWORK_PHYSICS
6787   Вызывает UE_LOGF(LogPlayerController, Log, "APlayerController::ClientSetupNetworkPhysicsTimestamp_Implementation. ClientFrame: %d, ServerFrame: %d, NetworkPhysicsTickOffset: %d)" , Timestamp.LocalFrame, Timestamp.ServerFrame, NetworkPhysicsTickOffset)
```

<a id="sym-1346737"></a>

## APlayerController::ClientAckTimeDilation_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6792 · function

```
void APlayerController::ClientAckTimeDilation_Implementation(float TimeDilation,int32 ServerStep)
```

AST · строки 6792–6798

```
6794 Если (UWorld* World = GetWorld())
6796   Вызывает World->GetPhysicsScene()->SetNetworkDeltaTimeScale(TimeDilation)
```

<a id="sym-1346738"></a>

## APlayerController::SetLocalPlayerConnectionIdentifier

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6800 · function

```
void APlayerController::SetLocalPlayerConnectionIdentifier(int32 Identifier)
```

Выполняет присваивание LocalPlayerConnectionIdentifier из Identifier. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 6800–6803

```
6802 Записывает в LocalPlayerConnectionIdentifier значение Identifier
```

<a id="sym-1346739"></a>

## APlayerController::GetLocalPlayerConnectionIdentifier

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6805 · function

```
int32 APlayerController::GetLocalPlayerConnectionIdentifier() const
```

AST · строки 6805–6808

```
6807 Возвращает LocalPlayerConnectionIdentifier
```

<a id="sym-1346740"></a>

## ANoPawnPlayerController::ANoPawnPlayerController

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6810 · function

```
ANoPawnPlayerController::ANoPawnPlayerController(const FObjectInitializer & ObjectInitializer)
```

AST · строки 6810–6825

```
6811 Инициализирует — : Super(ObjectInitializer)
6813 Записывает в bReplicates значение true
6814 Вызывает SetRole(ROLE_Authority)
6816 Записывает в PrimaryActorTick.bCanEverTick значение false
6824 Вызывает SetNetUpdateFrequency(0.1f)
```

<a id="sym-1346741"></a>

## ANoPawnPlayerController::PostInitializeComponents

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6827 · function

```
void ANoPawnPlayerController::PostInitializeComponents()
```

Передаёт управление AController::PostInitializeComponents без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 6827–6833

```
6832 Вызывает AController::PostInitializeComponents()
```

<a id="sym-1346742"></a>

## ANoPawnPlayerController::GetViewTarget

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6835 · function

```
AActor * ANoPawnPlayerController::GetViewTarget() const
```

AST · строки 6835–6838

```
6837 Возвращает const_cast<ANoPawnPlayerController*>(this)
```

<a id="sym-1346743"></a>

## ANoPawnPlayerController::GetNetConnection

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6840 · function

```
class:UNetConnection * ANoPawnPlayerController::GetNetConnection() const
```

AST · строки 6840–6843

```
6842 Возвращает NetConnection
```

<a id="sym-1346744"></a>

## ANoPawnPlayerController::ServerSetViewTargetPosition_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6845 · function

```
void ANoPawnPlayerController::ServerSetViewTargetPosition_Implementation(FVector ViewTargetPos)
```

AST · строки 6845–6849

```
6847 Объявляет — AActor* Actor = Cast<AActor>(this);
6848 Вызывает Actor->SetActorLocation(ViewTargetPos)
```

<a id="sym-1346745"></a>

## ANoPawnPlayerController::ServerEnableReplicationToConnection_Implementation

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6851 · function

```
void ANoPawnPlayerController::ServerEnableReplicationToConnection_Implementation(bool bEnable)
```

AST · строки 6851–6859

```
6853 Вызывает UE_LOGF(LogNet, Log, "%ls replication for connections using %ls (previously %ls).", bEnable ? TEXT("Enabled") : TEXT("Disabled"), *GetName(), bEnableReplicationToConnection ? TEXT("enabled") : TEXT("disabled"))
6858 Записывает в bEnableReplicationToConnection значение bEnable
```

<a id="sym-1346746"></a>

## ANoPawnPlayerController::GetPreferredRemoteServer

Source/Runtime/Engine/Private/PlayerController.cpp, строка 6862 · function

```
FRemoteServerId ANoPawnPlayerController::GetPreferredRemoteServer() const
```

Возвращает результат UE::RemoteObject::Handle::GetOwnerServerId с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6862–6866

```
6865 Возвращает UE::RemoteObject::Handle::GetOwnerServerId(this)
```

<a id="sym-1346747"></a>

## LexToString

Source/Runtime/Engine/Private/PlayerMuteList.cpp, строка 12 · function

```
FString LexToString(const EVoiceBlockReasons & Reason)
```

AST · строки 12–49

```
14 Объявляет — FString Result;
15 Перебор — for (EVoiceBlockReasons BlockFlag : TEnumRange<EVoiceBlockReasons>())
17   Если (EnumHasAnyFlags(Reason, BlockFlag))
19     Если (!Result.IsEmpty())
21       Обновляет Result операцией += с TEXT("|")
24     Выбор ветви — switch (Reason)
26       Ветка EVoiceBlockReasons::None
27         Обновляет Result операцией += с TEXT("NONE")
28         Выходит из ближайшего цикла или switch — break;
29       Ветка EVoiceBlockReasons::Muted
30         Обновляет Result операцией += с TEXT("MUTED")
31         Выходит из ближайшего цикла или switch — break;
32       Ветка EVoiceBlockReasons::Gameplay
33         Обновляет Result операцией += с TEXT("GAMEPLAY")
34         Выходит из ближайшего цикла или switch — break;
35       Ветка EVoiceBlockReasons::Blocked
36         Обновляет Result операцией += с TEXT("BLOCKED")
37         Выходит из ближайшего цикла или switch — break;
38       Ветка EVoiceBlockReasons::BlockedBy
39         Обновляет Result операцией += с TEXT("BLOCKED BY")
40         Выходит из ближайшего цикла или switch — break;
41       Ветка default
42         Вызывает ensureMsgf(false, TEXT("Invalid reason: %u"), static_cast<uint8>(Reason))
43         Обновляет Result операцией += с TEXT("invalid")
48 Возвращает Result
```

<a id="sym-1346748"></a>

## FPlayerMuteList::AddVoiceBlockReason

Source/Runtime/Engine/Private/PlayerMuteList.cpp, строка 51 · function

```
bool FPlayerMuteList::AddVoiceBlockReason(const FUniqueNetIdPtr & PlayerId,EVoiceBlockReasons VoiceBlockReason)
```

AST · строки 51–61

```
53 Вызывает check(VoiceBlockReason != EVoiceBlockReasons::None)
55 Объявляет — EVoiceBlockReasons& BlockReasons = VoicePacketFilterMap.FindOrAdd(PlayerId.ToSharedRef());
56 Объявляет — const EVoiceBlockReasons OldBlockReasons = BlockReasons;
57 Вызывает EnumAddFlags(BlockReasons, VoiceBlockReason)
59 Возвращает (OldBlockReasons & ClientVisibleVoiceFilterReasons) == EVoiceBlockReasons::None && VoiceBlockReason != EVoiceBlockReasons::BlockedBy
```

<a id="sym-1346749"></a>

## FPlayerMuteList::RemoveVoiceBlockReason

Source/Runtime/Engine/Private/PlayerMuteList.cpp, строка 63 · function

```
bool FPlayerMuteList::RemoveVoiceBlockReason(const FUniqueNetIdPtr & PlayerId,EVoiceBlockReasons VoiceBlockReason)
```

AST · строки 63–77

```
65 Вызывает check(VoiceBlockReason != EVoiceBlockReasons::None)
67 Если (EVoiceBlockReasons* BlockReasons = VoicePacketFilterMap.Find(PlayerId.ToSharedRef()))
69   Объявляет — const EVoiceBlockReasons OldBlockReasons = *BlockReasons;
70   Вызывает EnumRemoveFlags(*BlockReasons, VoiceBlockReason)
72   Возвращает (OldBlockReasons & ClientVisibleVoiceFilterReasons) != EVoiceBlockReasons::None && (*BlockReasons & ClientVisibleVoiceFilterReasons) == EVoiceBlockReasons::None
76 Возвращает false
```

<a id="sym-1346750"></a>

## FPlayerMuteList::ServerMutePlayer

Source/Runtime/Engine/Private/PlayerMuteList.cpp, строка 79 · function

```
void FPlayerMuteList::ServerMutePlayer(APlayerController * OwningPC,const FUniqueNetIdRepl & MuteId)
```

AST · строки 79–87

```
82 Если (AddVoiceBlockReason(MuteId.GetUniqueNetId(), EVoiceBlockReasons::Muted))
85   Вызывает OwningPC->ClientMutePlayer(MuteId)
```

<a id="sym-1346751"></a>

## FPlayerMuteList::ServerUnmutePlayer

Source/Runtime/Engine/Private/PlayerMuteList.cpp, строка 89 · function

```
void FPlayerMuteList::ServerUnmutePlayer(APlayerController * OwningPC,const FUniqueNetIdRepl & UnmuteId)
```

AST · строки 89–97

```
92 Если (RemoveVoiceBlockReason(UnmuteId.GetUniqueNetId(), EVoiceBlockReasons::Muted))
95   Вызывает OwningPC->ClientUnmutePlayer(UnmuteId)
```

<a id="sym-1346752"></a>

## FPlayerMuteList::GameplayMutePlayer

Source/Runtime/Engine/Private/PlayerMuteList.cpp, строка 99 · function

```
void FPlayerMuteList::GameplayMutePlayer(APlayerController * OwningPC,const FUniqueNetIdRepl & MuteId)
```

AST · строки 99–107

```
102 Если (AddVoiceBlockReason(MuteId.GetUniqueNetId(), EVoiceBlockReasons::Gameplay))
105   Вызывает OwningPC->ClientMutePlayer(MuteId)
```

<a id="sym-1346753"></a>

## FPlayerMuteList::GameplayUnmutePlayer

Source/Runtime/Engine/Private/PlayerMuteList.cpp, строка 109 · function

```
void FPlayerMuteList::GameplayUnmutePlayer(APlayerController * OwningPC,const FUniqueNetIdRepl & UnmuteId)
```

AST · строки 109–117

```
112 Если (RemoveVoiceBlockReason(UnmuteId.GetUniqueNetId(), EVoiceBlockReasons::Gameplay))
115   Вызывает OwningPC->ClientUnmutePlayer(UnmuteId)
```

<a id="sym-1346754"></a>

## FPlayerMuteList::GameplayUnmuteAllPlayers

Source/Runtime/Engine/Private/PlayerMuteList.cpp, строка 119 · function

```
void FPlayerMuteList::GameplayUnmuteAllPlayers(APlayerController * OwningPC)
```

AST · строки 119–137

```
121 Объявляет — TArray<FUniqueNetIdRepl> PlayersToUnmute;
123 Перебор — for (TTuple<FUniqueNetIdRef, EVoiceBlockReasons>& PacketFilterEntry : VoicePacketFilterMap)
125   Если (RemoveVoiceBlockReason(PacketFilterEntry.Key, EVoiceBlockReasons::Gameplay))
128     Вызывает PlayersToUnmute.Add(PacketFilterEntry.Key)
132 Если (PlayersToUnmute.Num() > 0)
135   Вызывает OwningPC->ClientUnmutePlayers(PlayersToUnmute)
```

<a id="sym-1346755"></a>

## FPlayerMuteList::ServerBlockPlayer

Source/Runtime/Engine/Private/PlayerMuteList.cpp, строка 139 · function

```
void FPlayerMuteList::ServerBlockPlayer(APlayerController * OwningPC,const FUniqueNetIdRepl & BlockId)
```

AST · строки 139–156

```
142 Если (AddVoiceBlockReason(BlockId.GetUniqueNetId(), EVoiceBlockReasons::Blocked))
145   Вызывает OwningPC->ClientMutePlayer(BlockId)
149 Объявляет — APlayerController* OtherPC = OwningPC->GetPlayerControllerForMuting(BlockId);
150 Если (OtherPC != NULL)
154   Вызывает OtherPC->MuteList.AddVoiceBlockReason(OwningPC->PlayerState->GetUniqueId().GetUniqueNetId(), EVoiceBlockReasons::BlockedBy)
```

<a id="sym-1346756"></a>

## FPlayerMuteList::ServerUnblockPlayer

Source/Runtime/Engine/Private/PlayerMuteList.cpp, строка 158 · function

```
void FPlayerMuteList::ServerUnblockPlayer(APlayerController * OwningPC,const FUniqueNetIdRepl & UnblockId)
```

AST · строки 158–174

```
161 Если (RemoveVoiceBlockReason(UnblockId.GetUniqueNetId(), EVoiceBlockReasons::Blocked))
164   Вызывает OwningPC->ClientUnmutePlayer(UnblockId)
168 Объявляет — APlayerController* OtherPC = OwningPC->GetPlayerControllerForMuting(UnblockId);
169 Если (OtherPC != NULL)
172   Вызывает OtherPC->MuteList.RemoveVoiceBlockReason(OwningPC->PlayerState->GetUniqueId().GetUniqueNetId(), EVoiceBlockReasons::BlockedBy)
```

<a id="sym-1346757"></a>

## FPlayerMuteList::IsPlayerMuted

Source/Runtime/Engine/Private/PlayerMuteList.cpp, строка 176 · function

```
bool FPlayerMuteList::IsPlayerMuted(const FUniqueNetId & PlayerId)
```

AST · строки 176–181

```
178 Объявляет — const EVoiceBlockReasons* VoiceBlockReasonsForPlayer = VoicePacketFilterMap.Find(PlayerId.AsShared());
180 Возвращает VoiceBlockReasonsForPlayer && *VoiceBlockReasonsForPlayer != EVoiceBlockReasons::None
```

<a id="sym-1346758"></a>

## DumpMutelistState

Source/Runtime/Engine/Private/PlayerMuteList.cpp, строка 183 · function

```
FString DumpMutelistState(UWorld * World)
```

AST · строки 183–212

```
185 Объявляет — FString Output = "Muting state\n";
187 Если (World)
189   Цикл — for(FConstPlayerControllerIterator Iterator = World->GetPlayerControllerIterator(); Iterator; ++Iterator)
191     Если (APlayerController* PlayerController = Iterator->Get())
193       Обновляет Output операцией += с FString::Printf(TEXT("Player: %s\n"), PlayerController->PlayerState ? *PlayerController->PlayerState->GetPlayerName() : TEXT("NONAME"))
194       Обновляет Output операцией += с FString::Printf(TEXT("VoiceChannel: %d\n"), PlayerController->MuteList.VoiceChannelIdx)
195       Обновляет Output операцией += с FString::Printf(TEXT("Handshake: %s\n"), PlayerController->MuteList.bHasVoiceHandshakeCompleted ? TEXT("true") : TEXT("false"))
197       Обновляет Output операцией += с FString("System mutes:\n")
198       Перебор — for (const TPair<FUniqueNetIdRef, EVoiceBlockReasons>& PlayerFilterEntry : PlayerController->MuteList.VoicePacketFilterMap)
200         Если (PlayerFilterEntry.Value != EVoiceBlockReasons::None)
202           Обновляет Output операцией += с FString::Printf(TEXT("%s:%s\n"), *PlayerFilterEntry.Key->ToString(), *LexToString(PlayerFilterEntry.Value))
206       Обновляет Output операцией += с TEXT("\n")
211 Возвращает Output
```

<a id="sym-1346759"></a>

## APlayerStart::APlayerStart

Source/Runtime/Engine/Private/PlayerStart.cpp, строка 13 · function

```
APlayerStart::APlayerStart(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–70

```
14 Инициализирует — : Super(ObjectInitializer)
16 Вызывает GetCapsuleComponent()->InitCapsuleSize(40.0f, 92.0f)
17 Вызывает GetCapsuleComponent()->SetShouldUpdatePhysicsVolume(false)
19 Ветка препроцессора — #if WITH_EDITORONLY_DATA
20   Записывает в ArrowComponent значение CreateEditorOnlyDefaultSubobject<UArrowComponent>(TEXT("Arrow"))
22   Если (!IsRunningCommandlet())
25     Операция — struct FConstructorStatics { ConstructorHelpers::FObjectFinderOptional<UTexture2D> PlayerStartTextureObject; FName ID_PlayerStart; FText NAME_PlayerStart; FName ID_Navigation; FText NAME_Navigation; FConstructorStatics() : PlayerStartTextureObject(TEXT("/Engine/EditorResources/S_Player")) , ID_PlayerStart(TEXT("PlayerStart")) , NAME_PlayerStart(NSLOCTEXT("SpriteCategory", "PlayerStart", "Player Start")) , ID_Navigation(TEXT("Navigation")) , NAME_Navigation(NSLOCTEXT("SpriteCategory", "Navigation", "Navigation")) { } }
41     Объявляет — static FConstructorStatics ConstructorStatics;
43     Если (GetGoodSprite())
45       Записывает в GetGoodSprite()->Sprite значение ConstructorStatics.PlayerStartTextureObject.Get()
46       Вызывает GetGoodSprite()->SetRelativeScale3D(FVector(0.5f, 0.5f, 0.5f))
47       Записывает в GetGoodSprite()->SpriteInfo.Category значение ConstructorStatics.ID_PlayerStart
48       Записывает в GetGoodSprite()->SpriteInfo.DisplayName значение ConstructorStatics.NAME_PlayerStart
50     Если (GetBadSprite())
52       Вызывает GetBadSprite()->SetVisibility(false)
55     Если (ArrowComponent)
57       Записывает в ArrowComponent->ArrowColor значение FColor(150, 200, 255)
59       Записывает в ArrowComponent->ArrowSize значение 1.0f
60       Записывает в ArrowComponent->bTreatAsASprite значение true
61       Записывает в ArrowComponent->SpriteInfo.Category значение ConstructorStatics.ID_Navigation
62       Записывает в ArrowComponent->SpriteInfo.DisplayName значение ConstructorStatics.NAME_Navigation
63       Вызывает ArrowComponent->SetupAttachment(GetCapsuleComponent())
64       Записывает в ArrowComponent->bIsScreenSizeScaled значение true
68   Записывает в bIsSpatiallyLoaded значение false
```

<a id="sym-1346760"></a>

## APlayerStart::APlayerStart::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/PlayerStart.cpp, строка 32 · function

```
APlayerStart::APlayerStart::FConstructorStatics::FConstructorStatics()
```

AST · строки 32–39

```
33 Инициализирует — : PlayerStartTextureObject(TEXT("/Engine/EditorResources/S_Player")) , ID_PlayerStart(TEXT("PlayerStart")) , NAME_PlayerStart(NSLOCTEXT("SpriteCategory", "PlayerStart", "Player Start")) , ID_Navigation(TEXT("Navigation")) , NAME_Navigation(NSLOCTEXT("SpriteCategory", "Navigation", "Navigation"))
38 Пустое тело функции.
```

<a id="sym-1346761"></a>

## APlayerStart::GetArrowComponent

Source/Runtime/Engine/Private/PlayerStart.cpp, строка 74 · function

```
UArrowComponent * APlayerStart::GetArrowComponent() const
```

AST · строки 74–74

```
74 Возвращает ArrowComponent
```

<a id="sym-1346762"></a>

## APlayerStartPIE::APlayerStartPIE

Source/Runtime/Engine/Private/PlayerStartPIE.cpp, строка 7 · function

```
APlayerStartPIE::APlayerStartPIE(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–11

```
8 Инициализирует — : Super(ObjectInitializer)
9 Пустое тело функции.
```

<a id="sym-1346763"></a>

## APlayerState::APlayerState

Source/Runtime/Engine/Private/PlayerState.cpp, строка 20 · function

```
APlayerState::APlayerState(const FObjectInitializer & ObjectInitializer)
```

AST · строки 20–41

```
21 Инициализирует — : Super(ObjectInitializer .DoNotCreateDefaultSubobject(TEXT("Sprite")) )
24 Вызывает SetRemoteRoleForBackwardsCompat(ROLE_SimulatedProxy)
25 Записывает в bReplicates значение true
26 Записывает в bAlwaysRelevant значение true
27 Вызывает SetReplicatingMovement(false)
28 Вызывает SetNetUpdateFrequency(1)
34 Записывает в bNetLoadOnClient значение false
36 Записывает в EngineMessageClass значение UEngineMessage::StaticClass()
37 Записывает в SessionName значение NAME_GameSession
39 Записывает в bShouldUpdateReplicatedPing значение true
40 Записывает в bUseCustomPlayerNames значение false
```

<a id="sym-1346764"></a>

## APlayerState::UpdatePing

Source/Runtime/Engine/Private/PlayerState.cpp, строка 43 · function

```
void APlayerState::UpdatePing(float InPing)
```

AST · строки 43–73

```
45 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_PlayerState_UpdatePing)
48 Записывает в InPing значение FMath::Min(1.1f, InPing)
50 Объявляет — float CurTime = GetWorld()->RealTimeSeconds;
52 Объявляет — float InPingInMs = InPing * 1000.f;
54 Если ((CurTime - CurPingBucketTimestamp) >= 1.f)
58   Вызывает RecalculateAvgPing()
60   Записывает в CurPingBucket значение (CurPingBucket + 1) % UE_ARRAY_COUNT(PingBucket)
61   Записывает в CurPingBucketTimestamp значение CurTime
64   Записывает в PingBucket[CurPingBucket].PingSum значение FMath::FloorToInt(InPingInMs)
65   Записывает в PingBucket[CurPingBucket].PingCount значение 1
68 Иначе
68   Если (PingBucket[CurPingBucket].PingCount < 7)
70     Обновляет PingBucket[CurPingBucket].PingSum операцией += с FMath::FloorToInt(InPingInMs)
71     Операция — PingBucket[CurPingBucket].PingCount++
```

<a id="sym-1346765"></a>

## APlayerState::RecalculateAvgPing

Source/Runtime/Engine/Private/PlayerState.cpp, строка 75 · function

```
void APlayerState::RecalculateAvgPing()
```

AST · строки 75–93

```
77 Объявляет — int32 Sum = 0;
78 Объявляет — int32 Count = 0;
80 Цикл — for (uint8 i=0; i<UE_ARRAY_COUNT(PingBucket); i++)
82   Обновляет Sum операцией += с PingBucket[i].PingSum
83   Обновляет Count операцией += с PingBucket[i].PingCount
87 Записывает в ExactPing значение (Count > 0 ? ((float)Sum / (float)Count) : 0.f)
89 Если (bShouldUpdateReplicatedPing || !HasAuthority())
91   Вызывает SetCompressedPing(FMath::Min(255, (int32)(ExactPing * 0.25f)))
```

<a id="sym-1346766"></a>

## APlayerState::DispatchOverrideWith

Source/Runtime/Engine/Private/PlayerState.cpp, строка 95 · function

```
void APlayerState::DispatchOverrideWith(APlayerState * PlayerState)
```

AST · строки 95–99

```
97 Вызывает OverrideWith(PlayerState)
98 Вызывает ReceiveOverrideWith(PlayerState)
```

<a id="sym-1346767"></a>

## APlayerState::DispatchCopyProperties

Source/Runtime/Engine/Private/PlayerState.cpp, строка 101 · function

```
void APlayerState::DispatchCopyProperties(APlayerState * PlayerState)
```

AST · строки 101–105

```
103 Вызывает CopyProperties(PlayerState)
104 Вызывает ReceiveCopyProperties(PlayerState)
```

<a id="sym-1346768"></a>

## APlayerState::OverrideWith

Source/Runtime/Engine/Private/PlayerState.cpp, строка 107 · function

```
void APlayerState::OverrideWith(APlayerState * PlayerState)
```

AST · строки 107–113

```
109 Вызывает SetIsSpectator(PlayerState->IsSpectator())
110 Вызывает SetIsOnlyASpectator(PlayerState->IsOnlyASpectator())
111 Вызывает SetUniqueId(PlayerState->GetUniqueId())
112 Вызывает SetPlayerNameInternal(PlayerState->GetPlayerName())
```

<a id="sym-1346769"></a>

## APlayerState::CopyProperties

Source/Runtime/Engine/Private/PlayerState.cpp, строка 116 · function

```
void APlayerState::CopyProperties(APlayerState * PlayerState)
```

AST · строки 116–126

```
118 Вызывает PlayerState->SetScore(GetScore())
119 Вызывает PlayerState->SetCompressedPing(GetCompressedPing())
120 Записывает в PlayerState->ExactPing значение ExactPing
121 Вызывает PlayerState->SetPlayerId(GetPlayerId())
122 Вызывает PlayerState->SetUniqueId(GetUniqueId())
123 Вызывает PlayerState->SetPlayerNameInternal(GetPlayerName())
124 Вызывает PlayerState->SetStartTime(GetStartTime())
125 Записывает в PlayerState->SavedNetworkAddress значение SavedNetworkAddress
```

<a id="sym-1346770"></a>

## APlayerState::OnDeactivated

Source/Runtime/Engine/Private/PlayerState.cpp, строка 128 · function

```
void APlayerState::OnDeactivated()
```

Передаёт управление Destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 128–132

```
131 Вызывает Destroy()
```

<a id="sym-1346771"></a>

## APlayerState::OnReactivated

Source/Runtime/Engine/Private/PlayerState.cpp, строка 134 · function

```
void APlayerState::OnReactivated()
```

AST · строки 134–137

```
135 Пустое тело функции.
```

<a id="sym-1346772"></a>

## APlayerState::PostInitializeComponents

Source/Runtime/Engine/Private/PlayerState.cpp, строка 139 · function

```
void APlayerState::PostInitializeComponents()
```

AST · строки 139–167

```
141 Вызывает Super::PostInitializeComponents()
143 Объявляет — UWorld* World = GetWorld();
144 Объявляет — AGameStateBase* GameStateBase = World->GetGameState();
147 Если (GameStateBase != nullptr )
149   Вызывает GameStateBase->AddPlayerState(this)
152 Если (GetLocalRole() < ROLE_Authority)
154   Завершает вызов без значения
157 Объявляет — AController* OwningController = GetOwningController();
158 Если (OwningController != nullptr)
160   Вызывает SetIsABot(Cast<APlayerController>(OwningController) == nullptr)
163 Если (GameStateBase)
165   Вызывает SetStartTime(GameStateBase->GetPlayerStartTime(OwningController))
```

<a id="sym-1346773"></a>

## APlayerState::GetOwningController

Source/Runtime/Engine/Private/PlayerState.cpp, строка 169 · function

```
class:AController * APlayerState::GetOwningController() const
```

AST · строки 169–172

```
171 Возвращает Cast<AController>(GetOwner())
```

<a id="sym-1346774"></a>

## APlayerState::GetPlayerController

Source/Runtime/Engine/Private/PlayerState.cpp, строка 174 · function

```
class:APlayerController * APlayerState::GetPlayerController() const
```

AST · строки 174–177

```
176 Возвращает Cast<APlayerController>(GetOwner())
```

<a id="sym-1346775"></a>

## APlayerState::ClientInitialize

Source/Runtime/Engine/Private/PlayerState.cpp, строка 179 · function

```
void APlayerState::ClientInitialize(AController * C)
```

Передаёт управление SetOwner с аргументами C. Сам вызов записан как отдельная инструкция.

AST · строки 179–182

```
181 Вызывает SetOwner(C)
```

<a id="sym-1346776"></a>

## APlayerState::OnRep_Score

Source/Runtime/Engine/Private/PlayerState.cpp, строка 184 · function

```
void APlayerState::OnRep_Score()
```

AST · строки 184–186

```
185 Пустое тело функции.
```

<a id="sym-1346777"></a>

## APlayerState::OnRep_bIsInactive

Source/Runtime/Engine/Private/PlayerState.cpp, строка 188 · function

```
void APlayerState::OnRep_bIsInactive()
```

AST · строки 188–197

```
191 Объявляет — UWorld* World = GetWorld();
192 Если (World && World->GetGameState())
194   Вызывает World->GetGameState()->RemovePlayerState(this)
195   Вызывает World->GetGameState()->AddPlayerState(this)
```

<a id="sym-1346778"></a>

## APlayerState::ShouldBroadCastWelcomeMessage

Source/Runtime/Engine/Private/PlayerState.cpp, строка 199 · function

```
bool APlayerState::ShouldBroadCastWelcomeMessage(bool bExiting)
```

AST · строки 199–202

```
201 Возвращает (!IsInactive() && GetNetMode() != NM_Standalone)
```

<a id="sym-1346779"></a>

## APlayerState::Destroyed

Source/Runtime/Engine/Private/PlayerState.cpp, строка 204 · function

```
void APlayerState::Destroyed()
```

AST · строки 204–227

```
206 Объявляет — UWorld* World = GetWorld();
207 Если (World->GetGameState() != nullptr)
209   Вызывает World->GetGameState()->RemovePlayerState(this)
212 Если ( ShouldBroadCastWelcomeMessage(true) )
214   Цикл — for (FConstPlayerControllerIterator Iterator = World->GetPlayerControllerIterator(); Iterator; ++Iterator)
216     Объявляет — APlayerController* PlayerController = Iterator->Get();
217     Если ( PlayerController )
219       Вызывает PlayerController->ClientReceiveLocalizedMessage( EngineMessageClass, 4, this)
225 Вызывает UnregisterPlayerWithSession()
226 Вызывает Super::Destroyed()
```

<a id="sym-1346780"></a>

## APlayerState::Reset

Source/Runtime/Engine/Private/PlayerState.cpp, строка 230 · function

```
void APlayerState::Reset()
```

AST · строки 230–235

```
232 Вызывает Super::Reset()
233 Вызывает SetScore(0)
234 Вызывает ForceNetUpdate()
```

<a id="sym-1346781"></a>

## APlayerState::GetPreferredRemoteServer

Source/Runtime/Engine/Private/PlayerState.cpp, строка 238 · function

```
FRemoteServerId APlayerState::GetPreferredRemoteServer() const
```

AST · строки 238–256

```
240 Если (!AutoRTFM::IsClosed() && PawnPrivate.GetResidence() == EResidence::Remote)
244   Объявляет — FRemoteServerId PawnServerId = UE::RemoteObject::Handle::GetOwnerServerId(PawnPrivate.GetRemoteId());
245   Если (PawnServerId.IsValid())
247     Возвращает PawnServerId
250 Иначе
250   Если (APawn* LocalPawn = PawnPrivate.Get())
252     Возвращает LocalPawn->GetPreferredRemoteServer()
255 Возвращает UE::RemoteObject::Handle::GetOwnerServerId(this)
```

<a id="sym-1346782"></a>

## APlayerState::GetHumanReadableName

Source/Runtime/Engine/Private/PlayerState.cpp, строка 259 · function

```
FString APlayerState::GetHumanReadableName() const
```

Возвращает результат GetPlayerName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 259–262

```
261 Возвращает GetPlayerName()
```

<a id="sym-1346783"></a>

## APlayerState::OnRep_PlayerName

Source/Runtime/Engine/Private/PlayerState.cpp, строка 264 · function

```
void APlayerState::OnRep_PlayerName()
```

AST · строки 264–268

```
266 Записывает в OldNamePrivate значение GetPlayerName()
267 Вызывает HandleWelcomeMessage()
```

<a id="sym-1346784"></a>

## APlayerState::SetPlayerNameInternal

Source/Runtime/Engine/Private/PlayerState.cpp, строка 270 · function

```
void APlayerState::SetPlayerNameInternal(const FString & S)
```

AST · строки 270–274

```
272 Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(APlayerState, PlayerNamePrivate, this)
273 Записывает в PlayerNamePrivate значение S
```

<a id="sym-1346785"></a>

## APlayerState::SetPlayerName

Source/Runtime/Engine/Private/PlayerState.cpp, строка 276 · function

```
void APlayerState::SetPlayerName(const FString & S)
```

AST · строки 276–289

```
278 Вызывает SetPlayerNameInternal(S)
281 Объявляет — ENetMode NetMode = GetNetMode();
282 Если (NetMode == NM_Standalone || NetMode == NM_ListenServer)
284   Вызывает OnRep_PlayerName()
287 Записывает в OldNamePrivate значение GetPlayerName()
288 Вызывает ForceNetUpdate()
```

<a id="sym-1346786"></a>

## APlayerState::GetPlayerName

Source/Runtime/Engine/Private/PlayerState.cpp, строка 291 · function

```
FString APlayerState::GetPlayerName() const
```

AST · строки 291–294

```
293 Возвращает bUseCustomPlayerNames ? GetPlayerNameCustom() : PlayerNamePrivate
```

<a id="sym-1346787"></a>

## APlayerState::GetPlayerNameCustom

Source/Runtime/Engine/Private/PlayerState.cpp, строка 296 · function

```
FString APlayerState::GetPlayerNameCustom() const
```

AST · строки 296–299

```
298 Возвращает PlayerNamePrivate
```

<a id="sym-1346788"></a>

## APlayerState::GetOldPlayerName

Source/Runtime/Engine/Private/PlayerState.cpp, строка 301 · function

```
FString APlayerState::GetOldPlayerName() const
```

AST · строки 301–304

```
303 Возвращает OldNamePrivate
```

<a id="sym-1346789"></a>

## APlayerState::SetOldPlayerName

Source/Runtime/Engine/Private/PlayerState.cpp, строка 306 · function

```
void APlayerState::SetOldPlayerName(const FString & S)
```

Выполняет присваивание OldNamePrivate из S. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 306–309

```
308 Записывает в OldNamePrivate значение S
```

<a id="sym-1346790"></a>

## APlayerState::HandleWelcomeMessage

Source/Runtime/Engine/Private/PlayerState.cpp, строка 311 · function

```
void APlayerState::HandleWelcomeMessage()
```

AST · строки 311–352

```
313 Объявляет — UWorld* World = GetWorld();
314 Если (World == nullptr || World->TimeSeconds < 2)
316   Записывает в bHasBeenWelcomed значение true
317   Завершает вызов без значения
321 Если (bHasBeenWelcomed)
323   Если (ShouldBroadCastWelcomeMessage())
325     Цикл — for (FConstPlayerControllerIterator Iterator = World->GetPlayerControllerIterator(); Iterator; ++Iterator)
327       Объявляет — APlayerController* PlayerController = Iterator->Get();
328       Если (PlayerController)
330         Вызывает PlayerController->ClientReceiveLocalizedMessage(EngineMessageClass, 2, this)
335 Иначе
337   Объявляет — int32 WelcomeMessageNum = IsOnlyASpectator() ? 16 : 1;
338   Записывает в bHasBeenWelcomed значение true
340   Если (ShouldBroadCastWelcomeMessage())
342     Цикл — for (FConstPlayerControllerIterator Iterator = World->GetPlayerControllerIterator(); Iterator; ++Iterator)
344       Объявляет — APlayerController* PlayerController = Iterator->Get();
345       Если (PlayerController)
347         Вызывает PlayerController->ClientReceiveLocalizedMessage(EngineMessageClass, WelcomeMessageNum, this)
```

<a id="sym-1346791"></a>

## APlayerState::OnRep_PlayerId

Source/Runtime/Engine/Private/PlayerState.cpp, строка 354 · function

```
void APlayerState::OnRep_PlayerId()
```

AST · строки 354–356

```
355 Пустое тело функции.
```

<a id="sym-1346792"></a>

## APlayerState::OnRep_UniqueId

Source/Runtime/Engine/Private/PlayerState.cpp, строка 358 · function

```
void APlayerState::OnRep_UniqueId()
```

AST · строки 358–365

```
361 Вызывает OnSetUniqueId()
364 Вызывает RegisterPlayerWithSession(false)
```

<a id="sym-1346793"></a>

## APlayerState::RegisterPlayerWithSession

Source/Runtime/Engine/Private/PlayerState.cpp, строка 367 · function

```
void APlayerState::RegisterPlayerWithSession(bool bWasFromInvite)
```

AST · строки 367–381

```
369 Если (GetNetMode() != NM_Standalone)
371   Если (GetUniqueId().IsValid())
374     Объявляет — const APlayerState* PlayerState = GetDefault<APlayerState>();
375     Если (UOnlineEngineInterface::Get()->DoesSessionExist(GetWorld(), PlayerState->SessionName))
377       Вызывает UOnlineEngineInterface::Get()->RegisterPlayer(GetWorld(), PlayerState->SessionName, GetUniqueId(), bWasFromInvite)
```

<a id="sym-1346794"></a>

## APlayerState::UnregisterPlayerWithSession

Source/Runtime/Engine/Private/PlayerState.cpp, строка 383 · function

```
void APlayerState::UnregisterPlayerWithSession()
```

AST · строки 383–396

```
385 Если (GetNetMode() == NM_Client && GetUniqueId().IsValid())
387   Объявляет — const APlayerState* PlayerState = GetDefault<APlayerState>();
388   Если (PlayerState->SessionName != NAME_None)
390     Если (UOnlineEngineInterface::Get()->DoesSessionExist(GetWorld(), PlayerState->SessionName))
392       Вызывает UOnlineEngineInterface::Get()->UnregisterPlayer(GetWorld(), PlayerState->SessionName, GetUniqueId())
```

<a id="sym-1346795"></a>

## APlayerState::Duplicate

Source/Runtime/Engine/Private/PlayerState.cpp, строка 398 · function

```
APlayerState * APlayerState::Duplicate()
```

AST · строки 398–411

```
400 Объявляет — FActorSpawnParameters SpawnInfo;
401 Записывает в SpawnInfo.Instigator значение GetInstigator()
402 Записывает в SpawnInfo.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
403 Обновляет SpawnInfo.ObjectFlags операцией |= с RF_Transient
404 Объявляет — APlayerState* NewPlayerState = GetWorld()->SpawnActor<APlayerState>(GetClass(), SpawnInfo );
406 Если (NewPlayerState)
408   Вызывает DispatchCopyProperties(NewPlayerState)
410 Возвращает NewPlayerState
```

<a id="sym-1346796"></a>

## APlayerState::SeamlessTravelTo

Source/Runtime/Engine/Private/PlayerState.cpp, строка 413 · function

```
void APlayerState::SeamlessTravelTo(APlayerState * NewPlayerState)
```

AST · строки 413–421

```
416 Если (ensure(NewPlayerState))
418   Вызывает DispatchCopyProperties(NewPlayerState)
419   Вызывает NewPlayerState->SetIsOnlyASpectator(IsOnlyASpectator())
```

<a id="sym-1346797"></a>

## APlayerState::GetLifetimeReplicatedProps

Source/Runtime/Engine/Private/PlayerState.cpp, строка 423 · function

```
void APlayerState::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 423–445

```
425 Вызывает Super::GetLifetimeReplicatedProps(OutLifetimeProps)
427 Объявляет — FDoRepLifetimeParams SharedParams;
428 Записывает в SharedParams.bIsPushBased значение true
430 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(APlayerState, Score, SharedParams)
431 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(APlayerState, bIsSpectator, SharedParams)
432 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(APlayerState, bOnlySpectator, SharedParams)
433 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(APlayerState, bFromPreviousLevel, SharedParams)
434 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(APlayerState, StartTime, SharedParams)
435 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(APlayerState, PlayerNamePrivate, SharedParams)
437 Записывает в SharedParams.Condition значение COND_SkipOwner
438 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(APlayerState, CompressedPing, SharedParams)
440 Записывает в SharedParams.Condition значение COND_InitialOnly
441 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(APlayerState, PlayerId, SharedParams)
442 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(APlayerState, bIsABot, SharedParams)
443 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(APlayerState, bIsInactive, SharedParams)
444 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(APlayerState, UniqueId, SharedParams)
```

<a id="sym-1346798"></a>

## APlayerState::SetScore

Source/Runtime/Engine/Private/PlayerState.cpp, строка 448 · function

```
void APlayerState::SetScore(const float NewScore)
```

AST · строки 448–452

```
450 Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(APlayerState, Score, this)
451 Записывает в Score значение NewScore
```

<a id="sym-1346799"></a>

## APlayerState::SetPlayerId

Source/Runtime/Engine/Private/PlayerState.cpp, строка 454 · function

```
void APlayerState::SetPlayerId(const int32 NewId)
```

AST · строки 454–458

```
456 Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(APlayerState, PlayerId, this)
457 Записывает в PlayerId значение NewId
```

<a id="sym-1346800"></a>

## APlayerState::SetCompressedPing

Source/Runtime/Engine/Private/PlayerState.cpp, строка 460 · function

```
void APlayerState::SetCompressedPing(const uint8 NewPing)
```

AST · строки 460–464

```
462 Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(APlayerState, CompressedPing, this)
463 Записывает в CompressedPing значение NewPing
```

<a id="sym-1346801"></a>

## APlayerState::GetPingInMilliseconds

Source/Runtime/Engine/Private/PlayerState.cpp, строка 466 · function

```
float APlayerState::GetPingInMilliseconds() const
```

AST · строки 466–478

```
468 Если (ExactPing > 0.0f)
471   Возвращает ExactPing
473 Иначе
476   Возвращает CompressedPing * 4.0f
```

<a id="sym-1346802"></a>

## APlayerState::SetIsSpectator

Source/Runtime/Engine/Private/PlayerState.cpp, строка 480 · function

```
void APlayerState::SetIsSpectator(const bool bNewSpectator)
```

AST · строки 480–484

```
482 Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(APlayerState, bIsSpectator, this)
483 Записывает в bIsSpectator значение bNewSpectator
```

<a id="sym-1346803"></a>

## APlayerState::SetIsOnlyASpectator

Source/Runtime/Engine/Private/PlayerState.cpp, строка 486 · function

```
void APlayerState::SetIsOnlyASpectator(const bool bNewSpectator)
```

AST · строки 486–490

```
488 Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(APlayerState, bOnlySpectator, this)
489 Записывает в bOnlySpectator значение bNewSpectator
```

<a id="sym-1346804"></a>

## APlayerState::SetIsABot

Source/Runtime/Engine/Private/PlayerState.cpp, строка 492 · function

```
void APlayerState::SetIsABot(const bool bNewIsABot)
```

AST · строки 492–496

```
494 Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(APlayerState, bIsABot, this)
495 Записывает в bIsABot значение bNewIsABot
```

<a id="sym-1346805"></a>

## APlayerState::SetIsInactive

Source/Runtime/Engine/Private/PlayerState.cpp, строка 498 · function

```
void APlayerState::SetIsInactive(const bool bNewInactive)
```

AST · строки 498–502

```
500 Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(APlayerState, bIsInactive, this)
501 Записывает в bIsInactive значение bNewInactive
```

<a id="sym-1346806"></a>

## APlayerState::SetIsFromPreviousLevel

Source/Runtime/Engine/Private/PlayerState.cpp, строка 504 · function

```
void APlayerState::SetIsFromPreviousLevel(const bool bNewFromPreviousLevel)
```

AST · строки 504–508

```
506 Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(APlayerState, bFromPreviousLevel, this)
507 Записывает в bFromPreviousLevel значение bNewFromPreviousLevel
```

<a id="sym-1346807"></a>

## APlayerState::SetStartTime

Source/Runtime/Engine/Private/PlayerState.cpp, строка 510 · function

```
void APlayerState::SetStartTime(const int32 NewStartTime)
```

AST · строки 510–514

```
512 Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(APlayerState, StartTime, this)
513 Записывает в StartTime значение NewStartTime
```

<a id="sym-1346808"></a>

## APlayerState::BP_GetUniqueId

Source/Runtime/Engine/Private/PlayerState.cpp, строка 516 · function

```
FUniqueNetIdRepl APlayerState::BP_GetUniqueId() const
```

Возвращает результат GetUniqueId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 516–519

```
518 Возвращает GetUniqueId()
```

<a id="sym-1346809"></a>

## APlayerState::SetUniqueId

Source/Runtime/Engine/Private/PlayerState.cpp, строка 521 · function

```
void APlayerState::SetUniqueId(const FUniqueNetIdRepl & NewUniqueId)
```

AST · строки 521–526

```
523 Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(APlayerState, UniqueId, this)
524 Записывает в UniqueId значение NewUniqueId
525 Вызывает OnSetUniqueId()
```

<a id="sym-1346810"></a>

## APlayerState::SetUniqueId

Source/Runtime/Engine/Private/PlayerState.cpp, строка 528 · function

```
void APlayerState::SetUniqueId(FUniqueNetIdRepl && NewUniqueId)
```

AST · строки 528–533

```
530 Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(APlayerState, UniqueId, this)
531 Записывает в UniqueId значение MoveTemp(NewUniqueId)
532 Вызывает OnSetUniqueId()
```

<a id="sym-1346811"></a>

## APlayerState::OnSetUniqueId

Source/Runtime/Engine/Private/PlayerState.cpp, строка 535 · function

```
void APlayerState::OnSetUniqueId()
```

AST · строки 535–538

```
536 Пустое тело функции.
```

<a id="sym-1346812"></a>

## APlayerState::SetPawnPrivate

Source/Runtime/Engine/Private/PlayerState.cpp, строка 540 · function

```
void APlayerState::SetPawnPrivate(APawn * InPawn)
```

AST · строки 540–554

```
542 Если (InPawn != PawnPrivate)
544   Если (PawnPrivate)
546     Вызывает PawnPrivate->OnDestroyed.RemoveDynamic(this, &APlayerState::OnPawnPrivateDestroyed)
548   Записывает в PawnPrivate значение InPawn
549   Если (PawnPrivate)
551     Вызывает PawnPrivate->OnDestroyed.AddDynamic(this, &APlayerState::OnPawnPrivateDestroyed)
```

<a id="sym-1346813"></a>

## APlayerState::OnPawnPrivateDestroyed

Source/Runtime/Engine/Private/PlayerState.cpp, строка 556 · function

```
void APlayerState::OnPawnPrivateDestroyed(AActor * InActor)
```

AST · строки 556–562

```
558 Если (InActor == PawnPrivate)
560   Записывает в PawnPrivate значение nullptr
```

<a id="sym-1346814"></a>

## UPluginBlueprintLibrary::GetAdditionalPluginSearchPaths

Source/Runtime/Engine/Private/PluginBlueprintLibrary.cpp, строка 17 · function

```
TArray<FString> UPluginBlueprintLibrary::GetAdditionalPluginSearchPaths()
```

AST · строки 17–29

```
19 Объявляет — TArray<FString> PluginSearchPaths;
21 Объявляет — const TSet<FString>& SearchPathsSet = IPluginManager::Get().GetAdditionalPluginSearchPaths();
23 Перебор — for (const FString& SearchPath : SearchPathsSet)
25   Вызывает PluginSearchPaths.Add(SearchPath)
28 Возвращает PluginSearchPaths
```

<a id="sym-1346815"></a>

## UPluginBlueprintLibrary::GetAdditionalProjectPluginSearchPaths

Source/Runtime/Engine/Private/PluginBlueprintLibrary.cpp, строка 32 · function

```
const TArray<FString> & UPluginBlueprintLibrary::GetAdditionalProjectPluginSearchPaths()
```

AST · строки 32–35

```
34 Возвращает IProjectManager::Get().GetAdditionalPluginDirectories()
```

<a id="sym-1346816"></a>

## UPluginBlueprintLibrary::GetEnabledPluginNames

Source/Runtime/Engine/Private/PluginBlueprintLibrary.cpp, строка 37 · function

```
TArray<FString> UPluginBlueprintLibrary::GetEnabledPluginNames()
```

AST · строки 37–51

```
39 Объявляет — const TArray<TSharedRef<IPlugin>> EnabledPlugins = IPluginManager::Get().GetEnabledPlugins();
42 Объявляет — TArray<FString> PluginNames;
43 Вызывает PluginNames.Reserve(EnabledPlugins.Num())
45 Перебор — for (const TSharedRef<IPlugin>& Plugin : EnabledPlugins)
47   Вызывает PluginNames.Add(Plugin->GetName())
50 Возвращает PluginNames
```

<a id="sym-1346817"></a>

## UPluginBlueprintLibrary::GetPluginNameForObjectPath

Source/Runtime/Engine/Private/PluginBlueprintLibrary.cpp, строка 53 · function

```
bool UPluginBlueprintLibrary::GetPluginNameForObjectPath(const FSoftObjectPath & ObjectPath,FString & OutPluginName)
```

AST · строки 53–68

```
57 Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPluginFromPath( ObjectPath.GetAssetPathString());
60 Если (!Plugin)
62   Возвращает false
65 Записывает в OutPluginName значение Plugin->GetName()
67 Возвращает true
```

<a id="sym-1346818"></a>

## UPluginBlueprintLibrary::GetPluginDescriptorFilePath

Source/Runtime/Engine/Private/PluginBlueprintLibrary.cpp, строка 70 · function

```
bool UPluginBlueprintLibrary::GetPluginDescriptorFilePath(const FString & PluginName,FString & OutFilePath)
```

AST · строки 70–84

```
74 Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(PluginName);
76 Если (!Plugin)
78   Возвращает false
81 Записывает в OutFilePath значение Plugin->GetDescriptorFileName()
83 Возвращает true
```

<a id="sym-1346819"></a>

## UPluginBlueprintLibrary::GetPluginBaseDir

Source/Runtime/Engine/Private/PluginBlueprintLibrary.cpp, строка 86 · function

```
bool UPluginBlueprintLibrary::GetPluginBaseDir(const FString & PluginName,FString & OutBaseDir)
```

AST · строки 86–100

```
90 Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(PluginName);
92 Если (!Plugin)
94   Возвращает false
97 Записывает в OutBaseDir значение Plugin->GetBaseDir()
99 Возвращает true
```

<a id="sym-1346820"></a>

## UPluginBlueprintLibrary::GetPluginContentDir

Source/Runtime/Engine/Private/PluginBlueprintLibrary.cpp, строка 102 · function

```
bool UPluginBlueprintLibrary::GetPluginContentDir(const FString & PluginName,FString & OutContentDir)
```

AST · строки 102–116

```
106 Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(PluginName);
108 Если (!Plugin)
110   Возвращает false
113 Записывает в OutContentDir значение Plugin->GetContentDir()
115 Возвращает true
```

<a id="sym-1346821"></a>

## UPluginBlueprintLibrary::GetPluginMountedAssetPath

Source/Runtime/Engine/Private/PluginBlueprintLibrary.cpp, строка 118 · function

```
bool UPluginBlueprintLibrary::GetPluginMountedAssetPath(const FString & PluginName,FString & OutAssetPath)
```

AST · строки 118–132

```
122 Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(PluginName);
124 Если (!Plugin)
126   Возвращает false
129 Записывает в OutAssetPath значение Plugin->GetMountedAssetPath()
131 Возвращает true
```

<a id="sym-1346822"></a>

## UPluginBlueprintLibrary::GetPluginVersion

Source/Runtime/Engine/Private/PluginBlueprintLibrary.cpp, строка 134 · function

```
bool UPluginBlueprintLibrary::GetPluginVersion(const FString & PluginName,int32 & OutVersion)
```

AST · строки 134–148

```
138 Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(PluginName);
140 Если (!Plugin)
142   Возвращает false
145 Записывает в OutVersion значение Plugin->GetDescriptor().Version
147 Возвращает true
```

<a id="sym-1346823"></a>

## UPluginBlueprintLibrary::GetPluginVersionName

Source/Runtime/Engine/Private/PluginBlueprintLibrary.cpp, строка 150 · function

```
bool UPluginBlueprintLibrary::GetPluginVersionName(const FString & PluginName,FString & OutVersionName)
```

AST · строки 150–164

```
154 Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(PluginName);
156 Если (!Plugin)
158   Возвращает false
161 Записывает в OutVersionName значение Plugin->GetDescriptor().VersionName
163 Возвращает true
```

<a id="sym-1346824"></a>

## UPluginBlueprintLibrary::GetPluginDescription

Source/Runtime/Engine/Private/PluginBlueprintLibrary.cpp, строка 166 · function

```
bool UPluginBlueprintLibrary::GetPluginDescription(const FString & PluginName,FString & OutDescription)
```

AST · строки 166–180

```
170 Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(PluginName);
172 Если (!Plugin)
174   Возвращает false
177 Записывает в OutDescription значение Plugin->GetDescriptor().Description
179 Возвращает true
```

<a id="sym-1346825"></a>

## UPluginBlueprintLibrary::GetPluginEditorCustomVirtualPath

Source/Runtime/Engine/Private/PluginBlueprintLibrary.cpp, строка 182 · function

```
bool UPluginBlueprintLibrary::GetPluginEditorCustomVirtualPath(const FString & PluginName,FString & OutVirtualPath)
```

AST · строки 182–196

```
186 Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(PluginName);
188 Если (!Plugin)
190   Возвращает false
193 Записывает в OutVirtualPath значение Plugin->GetDescriptor().EditorCustomVirtualPath
195 Возвращает true
```

<a id="sym-1346826"></a>

## UPluginBlueprintLibrary::IsPluginMounted

Source/Runtime/Engine/Private/PluginBlueprintLibrary.cpp, строка 198 · function

```
bool UPluginBlueprintLibrary::IsPluginMounted(const FString & PluginName)
```

AST · строки 198–207

```
200 Объявляет — FString PluginMountedAssetPath;
201 Если (!GetPluginMountedAssetPath(PluginName, PluginMountedAssetPath))
203   Возвращает false
206 Возвращает FPackageName::MountPointExists(PluginMountedAssetPath)
```

<a id="sym-1346827"></a>

## FPointLightSceneProxy::FPointLightSceneProxy

Source/Runtime/Engine/Private/PointLightSceneProxy.cpp, строка 18 · function

```
FPointLightSceneProxy::FPointLightSceneProxy(const UPointLightComponent * Component)
```

AST · строки 18–21

```
19 Инициализирует — : FPointLightSceneProxy(UPointLightComponent::BuildSceneProxyDesc(*Component))
20 Пустое тело функции.
```

<a id="sym-1346828"></a>

## FPointLightSceneProxy::FPointLightSceneProxy

Source/Runtime/Engine/Private/PointLightSceneProxy.cpp, строка 23 · function

```
FPointLightSceneProxy::FPointLightSceneProxy(const FPointLightSceneProxyDesc & LightDesc)
```

AST · строки 23–31

```
24 Инициализирует — : FLocalLightSceneProxy(LightDesc) , FalloffExponent(LightDesc.LightFalloffExponent) , SourceRadius(LightDesc.SourceRadius) , SoftSourceRadius(LightDesc.SoftSourceRadius) , SourceLength(LightDesc.SourceLength) , bInverseSquared(LightDesc.bUseInverseSquaredFalloff)
30 Пустое тело функции.
```

<a id="sym-1346829"></a>

## FPointLightSceneProxy::GetSourceRadius

Source/Runtime/Engine/Private/PointLightSceneProxy.cpp, строка 33 · function

```
float FPointLightSceneProxy::GetSourceRadius() const
```

AST · строки 33–36

```
35 Возвращает SourceRadius
```

<a id="sym-1346830"></a>

## FPointLightSceneProxy::IsInverseSquared

Source/Runtime/Engine/Private/PointLightSceneProxy.cpp, строка 38 · function

```
bool FPointLightSceneProxy::IsInverseSquared() const
```

AST · строки 38–41

```
40 Возвращает bInverseSquared
```

<a id="sym-1346831"></a>

## FPointLightSceneProxy::GetLightShaderParameters

Source/Runtime/Engine/Private/PointLightSceneProxy.cpp, строка 44 · function

```
void FPointLightSceneProxy::GetLightShaderParameters(FLightRenderParameters & LightParameters,uint32 Flags) const
```

AST · строки 44–74

```
46 Записывает в LightParameters.WorldPosition значение GetOrigin()
47 Записывает в LightParameters.InvRadius значение InvRadius
48 Записывает в LightParameters.Color значение GetColor()
49 Записывает в LightParameters.FalloffExponent значение bInverseSquared ? 0.0f : FalloffExponent
52 Записывает в LightParameters.Direction значение (FVector3f)-GetDirection()
53 Записывает в LightParameters.Tangent значение FVector3f(WorldToLight.M[0][2], WorldToLight.M[1][2], WorldToLight.M[2][2])
54 Записывает в LightParameters.SpotAngles значение FVector2f(-2.0f, 1.0f)
55 Записывает в LightParameters.SpecularScale значение FMath::Clamp(SpecularScale, 0.f, 1.f)
56 Записывает в LightParameters.DiffuseScale значение FMath::Clamp(DiffuseScale, 0.f, 1.f)
57 Записывает в LightParameters.SourceRadius значение SourceRadius
58 Записывает в LightParameters.SoftSourceRadius значение SoftSourceRadius
59 Записывает в LightParameters.SourceLength значение SourceLength
60 Записывает в LightParameters.RectLightBarnCosAngle значение 0.0f
61 Записывает в LightParameters.RectLightBarnLength значение -2.0f
62 Записывает в LightParameters.RectLightAtlasUVOffset значение FVector2f::ZeroVector
63 Записывает в LightParameters.RectLightAtlasUVScale значение FVector2f::ZeroVector
64 Записывает в LightParameters.RectLightAtlasMaxLevel значение FLightRenderParameters::GetRectLightAtlasInvalidMIPLevel()
65 Записывает в LightParameters.IESAtlasIndex значение INDEX_NONE
66 Записывает в LightParameters.InverseExposureBlend значение InverseExposureBlend
67 Записывает в LightParameters.LightFunctionAtlasLightIndex значение GetLightFunctionAtlasLightIndex()
68 Записывает в LightParameters.bAffectsTranslucentLighting значение AffectsTranslucentLighting() ? 1 : 0
70 Если (IESAtlasId != ~0)
72   Вызывает GetSceneInterface()->GetLightIESAtlasSlot(this, &LightParameters)
```

<a id="sym-1346832"></a>

## FPointLightSceneProxy::GetWholeSceneProjectedShadowInitializer

Source/Runtime/Engine/Private/PointLightSceneProxy.cpp, строка 80 · function

```
bool FPointLightSceneProxy::GetWholeSceneProjectedShadowInitializer(const FSceneViewFamily & ViewFamily,TArray<FWholeSceneProjectedShadowInitializer,TInlineAllocator<6>> & OutInitializers) const
```

AST · строки 80–99

```
82 Если ((ViewFamily.GetFeatureLevel() >= ERHIFeatureLevel::SM5 || DoesRuntimeSupportOnePassPointLightShadows(ViewFamily.GetShaderPlatform())) && GAllowPointLightCubemapShadows != 0)
85   Объявляет — FWholeSceneProjectedShadowInitializer& OutInitializer = *new(OutInitializers) FWholeSceneProjectedShadowInitializer;
86   Записывает в OutInitializer.PreShadowTranslation значение -GetLightToWorld().GetOrigin()
87   Записывает в OutInitializer.WorldToLight значение GetWorldToLight().RemoveTranslation()
88   Записывает в OutInitializer.Scales значение FVector2D(1, 1)
89   Записывает в OutInitializer.SubjectBounds значение FBoxSphereBounds(FVector(0, 0, 0), FVector(Radius, Radius, Radius), Radius)
90   Записывает в OutInitializer.WAxis значение FVector4(0, 0, 1, 0)
91   Записывает в OutInitializer.MinLightW значение 0.1f
92   Записывает в OutInitializer.MaxDistanceToCastInLightW значение Radius
93   Записывает в OutInitializer.bOnePassPointLightShadow значение true
94   Записывает в OutInitializer.bRayTracedDistanceField значение UseRayTracedDistanceFieldShadows() && DoesPlatformSupportDistanceFieldShadowing(ViewFamily.GetShaderPlatform())
95   Возвращает true
98 Возвращает false
```

<a id="sym-1346833"></a>

## FPointLightSceneProxy::GetPerObjectProjectedShadowProjectionPoint

Source/Runtime/Engine/Private/PointLightSceneProxy.cpp, строка 101 · function

```
FVector FPointLightSceneProxy::GetPerObjectProjectedShadowProjectionPoint(const FBoxSphereBounds & SubjectBounds) const
```

AST · строки 101–104

```
103 Возвращает FMath::ClosestPointOnSegment(SubjectBounds.Origin, GetOrigin() - GetDirection() * SourceLength * 0.5f, GetOrigin() + GetDirection() * SourceLength * 0.5f)
```

<a id="sym-1346834"></a>

## FPointLightSceneProxyDesc::Serialize

Source/Runtime/Engine/Private/PointLightSceneProxyDesc.cpp, строка 5 · function

```
void FPointLightSceneProxyDesc::Serialize(FArchive & Ar)
```

AST · строки 5–14

```
7 Вызывает Super::Serialize(Ar)
9 Операция — Ar << LightFalloffExponent
10 Операция — Ar << SourceRadius
11 Операция — Ar << SoftSourceRadius
12 Операция — Ar << SourceLength
13 Операция — Ar << bUseInverseSquaredFalloff
```

<a id="sym-1346835"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/Polygon.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogPolygon,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1346836"></a>

## operator <<

Source/Runtime/Engine/Private/Polygon.cpp, строка 23 · function

```
FArchive & operator <<(FArchive & Ar,FLightmassPrimitiveSettings & Settings)
```

Границы Ctags · строки 23–53

```
25 Объявляет — bool Temp = Settings.bUseTwoSidedLighting;
26 Операция — Ar << Temp
27 Записывает в Settings.bUseTwoSidedLighting значение Temp
29 Записывает в Temp значение Settings.bShadowIndirectOnly
30 Операция — Ar << Temp
31 Записывает в Settings.bShadowIndirectOnly значение Temp
33 Операция — Ar << Settings.FullyOccludedSamplesFraction
35 Записывает в Temp значение Settings.bUseEmissiveForStaticLighting
36 Операция — Ar << Temp
37 Записывает в Settings.bUseEmissiveForStaticLighting значение Temp
39 Если (Ar.UEVer() >= VER_UE4_NEW_LIGHTMASS_PRIMITIVE_SETTING)
41   Записывает в Temp значение Settings.bUseVertexNormalForHemisphereGather
42   Операция — Ar << Temp
43   Записывает в Settings.bUseVertexNormalForHemisphereGather значение Temp
46 Операция — Ar << Settings.EmissiveLightFalloffExponent
47 Операция — Ar << Settings.EmissiveLightExplicitInfluenceRadius
49 Операция — Ar << Settings.EmissiveBoost
50 Операция — Ar << Settings.DiffuseBoost
52 Возвращает Ar
```

<a id="sym-1346837"></a>

## FPoly::FPoly

Source/Runtime/Engine/Private/Polygon.cpp, строка 58 · function

```
FPoly::FPoly()
```

AST · строки 58–72

```
59 Инициализирует — : Base(ForceInitToZero) , Normal(ForceInitToZero) , TextureU(ForceInitToZero) , TextureV(ForceInitToZero) , PolyFlags(PF_DefaultFlags) , Actor(nullptr) , Material(nullptr) , iLink(INDEX_NONE) , iLinkSurf(INDEX_NONE) , iBrushPoly(INDEX_NONE) , SmoothingMask(0) , LightMapScale(32.0f)
71 Пустое тело функции.
```

<a id="sym-1346838"></a>

## FPoly::Init

Source/Runtime/Engine/Private/Polygon.cpp, строка 75 · function

```
void FPoly::Init()
```

AST · строки 75–94

```
77 Записывает в Base значение FVector3f::ZeroVector
78 Записывает в Normal значение FVector3f::ZeroVector
79 Записывает в TextureU значение FVector3f::ZeroVector
80 Записывает в TextureV значение FVector3f::ZeroVector
81 Вызывает Vertices.Empty()
82 Записывает в PolyFlags значение PF_DefaultFlags
83 Записывает в Actor значение NULL
84 Записывает в Material значение NULL
85 Записывает в RulesetVariation значение NAME_None
86 Записывает в ItemName значение NAME_None
87 Записывает в iLink значение INDEX_NONE
88 Записывает в iLinkSurf значение INDEX_NONE
89 Записывает в iBrushPoly значение INDEX_NONE
90 Записывает в SmoothingMask значение 0
91 Записывает в LightMapScale значение 32.0f
93 Записывает в LightmassSettings значение FLightmassPrimitiveSettings()
```

<a id="sym-1346839"></a>

## FPoly::Reverse

Source/Runtime/Engine/Private/Polygon.cpp, строка 97 · function

```
void FPoly::Reverse()
```

AST · строки 97–113

```
99 Объявляет — FVector3f Temp;
100 Объявляет — int32 i,c;
102 Обновляет Normal операцией *= с -1
104 Записывает в c значение Vertices.Num()/2
105 Цикл — for( i=0; i<c; i++ )
108   Записывает в Temp значение Vertices[i]
110   Записывает в Vertices[i] значение Vertices[(Vertices.Num()-1)-i]
111   Записывает в Vertices[(Vertices.Num()-1)-i] значение Temp
```

<a id="sym-1346840"></a>

## FPoly::Fix

Source/Runtime/Engine/Private/Polygon.cpp, строка 116 · function

```
int32 FPoly::Fix()
```

AST · строки 116–141

```
118 Объявляет — int32 i,j,prev;
120 Записывает в j значение 0
120 Записывает в prev значение Vertices.Num()-1
121 Цикл — for( i=0; i<Vertices.Num(); i++ )
123   Если ( !FVector3f::PointsAreSame( Vertices[i], Vertices[prev] ) )
125     Если ( j != i )
126       Записывает в Vertices[j] значение Vertices[i]
127     Записывает в prev значение j
128     Операция — j ++
132 Если (j < 3)
134   Вызывает Vertices.Empty()
136 Иначе
136   Если (j < Vertices.Num())
138     Вызывает Vertices.RemoveAt(j,Vertices.Num() - j)
140 Возвращает Vertices.Num()
```

<a id="sym-1346841"></a>

## FPoly::Area

Source/Runtime/Engine/Private/Polygon.cpp, строка 144 · function

```
float FPoly::Area()
```

AST · строки 144–165

```
147 Если (Vertices.Num() < 3)
149   Возвращает 0.f
152 Объявляет — FVector3f Side1,Side2;
153 Объявляет — float Area;
154 Объявляет — int32 i;
156 Записывает в Area значение 0.f
157 Записывает в Side1 значение Vertices[1] - Vertices[0]
158 Цикл — for( i=2; i<Vertices.Num(); i++ )
160   Записывает в Side2 значение Vertices[i] - Vertices[0]
161   Обновляет Area операцией += с (Side1 ^ Side2).Size() * 0.5f
162   Записывает в Side1 значение Side2
164 Возвращает Area
```

<a id="sym-1346842"></a>

## FPoly::SplitWithPlane

Source/Runtime/Engine/Private/Polygon.cpp, строка 168 · function

```
int32 FPoly::SplitWithPlane(const FVector3f & PlaneBase,const FVector3f & PlaneNormal,FPoly * FrontPoly,FPoly * BackPoly,int32 VeryPrecise) const
```

AST · строки 168–313

```
177 Объявляет — FVector Intersection;
178 Объявляет — float Dist=0,MaxDist=0,MinDist=0;
179 Объявляет — float PrevDist,Thresh;
180 Объявляет — enum {V_FRONT,V_BACK,V_EITHER} Status,PrevStatus=V_EITHER;
181 Объявляет — int32 i,j;
183 Если (VeryPrecise)
183   Записывает в Thresh значение UE_THRESH_SPLIT_POLY_PRECISELY
184 Иначе
184   Записывает в Thresh значение UE_THRESH_SPLIT_POLY_WITH_PLANE
187 Вызывает check(Vertices.Num()>=3)
193 Цикл — for( i=0; i<Vertices.Num(); i++ )
195   Записывает в Dist значение FVector3f::PointPlaneDist( Vertices[i], PlaneBase, PlaneNormal )
197   Если ( i==0 || Dist>MaxDist )
197     Записывает в MaxDist значение Dist
198   Если ( i==0 || Dist<MinDist )
198     Записывает в MinDist значение Dist
200   Если (Dist > +Thresh)
200     Записывает в PrevStatus значение V_FRONT
201   Иначе
201     Если (Dist < -Thresh)
201       Записывает в PrevStatus значение V_BACK
203 Если ( MaxDist<Thresh && MinDist>-Thresh )
205   Возвращает SP_Coplanar
207 Иначе
207   Если ( MaxDist < Thresh )
209     Возвращает SP_Back
211   Иначе
211     Если ( MinDist > -Thresh )
213       Возвращает SP_Front
215     Иначе
218       Если ( FrontPoly == nullptr || BackPoly == nullptr )
219         Возвращает SP_Split
221       Записывает в *FrontPoly значение *this
222       Обновляет FrontPoly->PolyFlags операцией |= с PF_EdCut
223       Вызывает FrontPoly->Vertices.Empty()
225       Записывает в *BackPoly значение *this
226       Обновляет BackPoly->PolyFlags операцией |= с PF_EdCut
227       Вызывает BackPoly->Vertices.Empty()
229       Записывает в j значение Vertices.Num()-1
231       Цикл — for( i=0; i<Vertices.Num(); i++ )
233         Записывает в PrevDist значение Dist
234         Записывает в Dist значение FVector3f::PointPlaneDist( Vertices[i], PlaneBase, PlaneNormal )
236         Если (Dist > +Thresh)
236           Записывает в Status значение V_FRONT
237         Иначе
237           Если (Dist < -Thresh)
237             Записывает в Status значение V_BACK
238           Иначе
238             Записывает в Status значение PrevStatus
240         Если ( Status != PrevStatus )
244           Если ( (Dist >= -Thresh) && (Dist < +Thresh) )
247             Если ( PrevStatus == V_FRONT )
249               Операция — new(FrontPoly->Vertices) FVector3f(Vertices[i])
250               Операция — new(BackPoly->Vertices) FVector3f(Vertices[i])
252             Иначе
254               Операция — new(BackPoly->Vertices) FVector3f(Vertices[i])
255               Операция — new(FrontPoly->Vertices) FVector3f(Vertices[i])
258           Иначе
258             Если ( (PrevDist >= -Thresh) && (PrevDist < +Thresh) )
261               Если (Status == V_FRONT)
263                 Операция — new(FrontPoly->Vertices) FVector3f(Vertices[j])
264                 Операция — new(FrontPoly->Vertices) FVector3f(Vertices[i])
266               Иначе
268                 Операция — new(BackPoly->Vertices) FVector3f(Vertices[j])
269                 Операция — new(BackPoly->Vertices) FVector3f(Vertices[i])
272             Иначе
275               Записывает в Intersection значение (FVector)FMath::LinePlaneIntersection(Vertices[j],Vertices[i],PlaneBase,PlaneNormal)
277               Если ( PrevStatus == V_FRONT )
279                 Операция — new(FrontPoly->Vertices) FVector3f(Intersection)
280                 Операция — new(BackPoly->Vertices) FVector3f(Intersection)
281                 Операция — new(BackPoly->Vertices) FVector3f(Vertices[i])
283               Иначе
285                 Операция — new(BackPoly->Vertices) FVector3f(Intersection)
286                 Операция — new(FrontPoly->Vertices) FVector3f(Intersection)
287                 Операция — new(FrontPoly->Vertices) FVector3f(Vertices[i])
291         Иначе
293           Если (Status==V_FRONT)
293             Операция — new(FrontPoly->Vertices)FVector3f(Vertices[i])
294           Иначе
294             Операция — new(BackPoly->Vertices)FVector3f(Vertices[i])
296         Записывает в j значение i
297         Записывает в PrevStatus значение Status
301       Если ( FrontPoly->Fix()<3 )
304         Возвращает SP_Back
306       Иначе
306         Если ( BackPoly->Fix()<3 )
309           Возвращает SP_Front
311         Иначе
311           Возвращает SP_Split
```

<a id="sym-1346843"></a>

## FPoly::SplitWithNode

Source/Runtime/Engine/Private/Polygon.cpp, строка 316 · function

```
int32 FPoly::SplitWithNode(const UModel * Model,int32 iNode,FPoly * FrontPoly,FPoly * BackPoly,int32 VeryPrecise) const
```

AST · строки 316–336

```
325 Объявляет — const FBspNode &Node = Model->Nodes[iNode ];
326 Объявляет — const FBspSurf &Surf = Model->Surfs[Node.iSurf ];
328 Возвращает SplitWithPlane ( Model->Points [Model->Verts[Node.iVertPool].pVertex], Model->Vectors[Surf.vNormal], FrontPoly, BackPoly, VeryPrecise )
```

<a id="sym-1346844"></a>

## FPoly::SplitWithPlaneFast

Source/Runtime/Engine/Private/Polygon.cpp, строка 339 · function

```
int32 FPoly::SplitWithPlaneFast(const FPlane & Plane,FPoly * FrontPoly,FPoly * BackPoly) const
```

AST · строки 339–439

```
346 Объявляет — FMemMark MemMark(FMemStack::Get());
347 Операция — enum EPlaneClassification { V_FRONT=0, V_BACK=1 }
352 Объявляет — EPlaneClassification Status,PrevStatus;
353 Объявляет — EPlaneClassification* VertStatus = new(FMemStack::Get()) EPlaneClassification[Vertices.Num()];
354 Объявляет — int32 Front=0,Back=0;
356 Объявляет — EPlaneClassification* StatusPtr = &VertStatus[0];
357 Цикл — for( int32 i=0; i<Vertices.Num(); i++ )
359   Объявляет — float Dist = Plane.PlaneDot((FVector)Vertices[i]);
360   Если ( Dist >= 0.f )
362     Записывает в *StatusPtr++ значение V_FRONT
363     Если ( Dist > +UE_THRESH_SPLIT_POLY_WITH_PLANE )
364       Записывает в Front значение 1
366   Иначе
368     Записывает в *StatusPtr++ значение V_BACK
369     Если ( Dist < -UE_THRESH_SPLIT_POLY_WITH_PLANE )
370       Записывает в Back значение 1
373 Объявляет — ESplitType Result;
374 Если ( !Front )
376   Если ( Back )
376     Записывает в Result значение SP_Back
377   Иначе
377     Записывает в Result значение SP_Coplanar
379 Иначе
379   Если ( !Back )
381     Записывает в Result значение SP_Front
383   Иначе
386     Если ( FrontPoly )
388       Объявляет — const FVector3f *V = Vertices.GetData();
389       Объявляет — const FVector3f *W = V + Vertices.Num()-1;
390       Объявляет — FVector3f *V1 = FrontPoly->Vertices.GetData();
391       Объявляет — FVector3f *V2 = BackPoly ->Vertices.GetData();
392       Записывает в StatusPtr значение &VertStatus [0]
393       Записывает в PrevStatus значение VertStatus [Vertices.Num()-1]
395       Цикл — for( int32 i=0; i<Vertices.Num(); i++ )
397         Записывает в Status значение *StatusPtr++
398         Если ( Status != PrevStatus )
401           Объявляет — const FVector3f& Intersection = FMath::LinePlaneIntersection( *W, *V, (FPlane4f)Plane );
402           Операция — new(FrontPoly->Vertices) FVector3f(Intersection)
403           Операция — new(BackPoly->Vertices) FVector3f(Intersection)
404           Если ( PrevStatus == V_FRONT )
406             Операция — new(BackPoly->Vertices) FVector3f(*V)
408           Иначе
410             Операция — new(FrontPoly->Vertices) FVector3f(*V)
413         Иначе
413           Если ( Status==V_FRONT )
415             Операция — new(FrontPoly->Vertices) FVector3f(*V)
417           Иначе
419             Операция — new(BackPoly->Vertices) FVector3f(*V)
422         Записывает в PrevStatus значение Status
423         Записывает в W значение V++
425       Записывает в FrontPoly->Base значение Base
426       Записывает в FrontPoly->Normal значение Normal
427       Записывает в FrontPoly->PolyFlags значение PolyFlags
429       Записывает в BackPoly->Base значение Base
430       Записывает в BackPoly->Normal значение Normal
431       Записывает в BackPoly->PolyFlags значение PolyFlags
433     Записывает в Result значение SP_Split
436 Вызывает MemMark.Pop()
438 Возвращает Result
```

<a id="sym-1346845"></a>

## FPoly::CalcNormal

Source/Runtime/Engine/Private/Polygon.cpp, строка 442 · function

```
int32 FPoly::CalcNormal(bool bSilent)
```

AST · строки 442–456

```
444 Записывает в Normal значение FVector3f::ZeroVector
445 Цикл — for( int32 i=2; i<Vertices.Num(); i++ )
446   Обновляет Normal операцией += с (Vertices[i-1] - Vertices[0]) ^ (Vertices[i] - Vertices[0])
448 Если ( Normal.SizeSquared() < (float)UE_THRESH_ZERO_NORM_SQUARED )
452   Возвращает 1
454 Вызывает Normal.Normalize()
455 Возвращает 0
```

<a id="sym-1346846"></a>

## FPoly::Transform

Source/Runtime/Engine/Private/Polygon.cpp, строка 459 · function

```
void FPoly::Transform(const FVector3f & PostAdd)
```

AST · строки 459–469

```
464 Объявляет — int32 i;
466 Обновляет Base операцией += с PostAdd
467 Цикл — for( i=0; i<Vertices.Num(); i++ )
468   Обновляет Vertices[i] операцией += с PostAdd
```

<a id="sym-1346847"></a>

## FPoly::Rotate

Source/Runtime/Engine/Private/Polygon.cpp, строка 472 · function

```
void FPoly::Rotate(const FRotator3f & Rotation)
```

AST · строки 472–494

```
477 Объявляет — const FRotationMatrix44f RotMatrix(Rotation);
480 Цикл — for (int32 Vertex = 0; Vertex < Vertices.Num(); Vertex++)
482   Записывает в Vertices[Vertex] значение RotMatrix.TransformVector(Vertices[Vertex])
485 Записывает в Base значение RotMatrix.TransformVector(Base)
488 Записывает в TextureU значение RotMatrix.TransformVector(TextureU)
489 Записывает в TextureV значение RotMatrix.TransformVector(TextureV)
492 Записывает в Normal значение RotMatrix.TransformVector(Normal)
493 Записывает в Normal значение Normal.GetSafeNormal()
```

<a id="sym-1346848"></a>

## FPoly::Scale

Source/Runtime/Engine/Private/Polygon.cpp, строка 497 · function

```
void FPoly::Scale(const FVector3f & Scale)
```

AST · строки 497–523

```
502 Если (Scale.X == 1.f && Scale.Y == 1.f && Scale.Z == 1.f)
506   Завершает вызов без значения
510 Цикл — for (int32 Vertex = 0; Vertex < Vertices.Num(); Vertex++)
512   Обновляет Vertices[Vertex] операцией *= с Scale
515 Обновляет Base операцией *= с Scale
518 Обновляет TextureU операцией /= с Scale
519 Обновляет TextureV операцией /= с Scale
522 Вызывает CalcNormal(true)
```

<a id="sym-1346849"></a>

## FPoly::RemoveColinears

Source/Runtime/Engine/Private/Polygon.cpp, строка 526 · function

```
int32 FPoly::RemoveColinears()
```

AST · строки 526–601

```
528 Объявляет — FMemStack& LocalMemStack = FMemStack::Get();
529 Объявляет — FMemMark MemMark(LocalMemStack);
530 Объявляет — FVector3f* SidePlaneNormal = new(LocalMemStack) FVector3f[Vertices.Num()];
531 Объявляет — FVector3f Side;
532 Объявляет — int32 i,j;
533 Объявляет — bool Result = true;
535 Цикл — for( i=0; i<Vertices.Num(); i++ )
537   Записывает в j значение (i+Vertices.Num()-1)%Vertices.Num()
540   Записывает в Side значение Vertices[i] - Vertices[j]
541   Записывает в SidePlaneNormal[i] значение Side ^ Normal
543   Если ( !SidePlaneNormal[i].Normalize() )
546     Вызывает Vertices.RemoveAt(i,1)
547     Если (Vertices.Num() < 3)
550       Вызывает Vertices.Empty()
551       Записывает в Result значение false
552       Выходит из ближайшего цикла или switch — break;
554     Операция — i--
557 Если (Result)
559   Цикл — for( i=0; i<Vertices.Num(); i++ )
561     Записывает в j значение (i+1)%Vertices.Num()
563     Если ( FVector3f::PointsAreNear(SidePlaneNormal[i],SidePlaneNormal[j], UE_FLOAT_NORMAL_THRESH) )
566       Вызывает FMemory::Memcpy (&SidePlaneNormal[i],&SidePlaneNormal[i+1],(Vertices.Num()-(i+1)) * sizeof (FVector3f))
567       Вызывает Vertices.RemoveAt(i,1)
568       Если (Vertices.Num() < 3)
571         Вызывает Vertices.Empty()
572         Записывает в Result значение false
573         Выходит из ближайшего цикла или switch — break;
575       Операция — i--
577     Иначе
579       Выбор ветви — switch( SplitWithPlane (Vertices[i],SidePlaneNormal[i],NULL,NULL,0) )
581         Ветка SP_Front
582           Записывает в Result значение false
583           Выходит из ближайшего цикла или switch — break;
584         Ветка SP_Split
585           Записывает в Result значение false
586           Выходит из ближайшего цикла или switch — break;
590       Если (!Result)
592         Выходит из ближайшего цикла или switch — break;
598 Вызывает MemMark.Pop()
600 Возвращает Result
```

<a id="sym-1346850"></a>

## FPoly::DoesLineIntersect

Source/Runtime/Engine/Private/Polygon.cpp, строка 604 · function

```
bool FPoly::DoesLineIntersect(FVector Start,FVector End,FVector * Intersect)
```

AST · строки 604–625

```
607 Объявляет — const float DistStart = FVector::PointPlaneDist( Start, (FVector)Vertices[0], (FVector)Normal );
608 Объявляет — const float DistEnd = FVector::PointPlaneDist( End, (FVector)Vertices[0], (FVector)Normal );
610 Если ( (DistStart < 0 && DistEnd < 0) || (DistStart > 0 && DistEnd > 0 ) )
612   Возвращает 0
616 Объявляет — FVector Intersection = FMath::LinePlaneIntersection(Start,End,(FVector)Vertices[0],(FVector)Normal);
617 Если ( Intersect )
617   Записывает в *Intersect значение Intersection
618 Если ( Intersection == Start || Intersection == End )
620   Возвращает 0
624 Возвращает OnPoly( Intersection )
```

<a id="sym-1346851"></a>

## FPoly::OnPoly

Source/Runtime/Engine/Private/Polygon.cpp, строка 628 · function

```
bool FPoly::OnPoly(FVector InVtx)
```

AST · строки 628–648

```
630 Объявляет — FVector SidePlaneNormal;
631 Объявляет — FVector3f Side;
633 Цикл — for( int32 x = 0 ; x < Vertices.Num() ; x++ )
636   Записывает в Side значение Vertices[x] - Vertices[(x-1 < 0 ) ? Vertices.Num()-1 : x-1 ]
637   Записывает в SidePlaneNormal значение FVector(Side ^ Normal)
638   Вызывает SidePlaneNormal.Normalize()
641   Если ( FVector::PointPlaneDist( InVtx, (FVector)Vertices[x], SidePlaneNormal ) > UE_THRESH_POINT_ON_PLANE )
643     Возвращает 0
647 Возвращает 1
```

<a id="sym-1346852"></a>

## FPoly::InsertVertex

Source/Runtime/Engine/Private/Polygon.cpp, строка 651 · function

```
void FPoly::InsertVertex(int32 InPos,FVector InVtx)
```

AST · строки 651–656

```
653 Вызывает check( InPos <= Vertices.Num() )
655 Вызывает Vertices.Insert((FVector3f)InVtx,InPos)
```

<a id="sym-1346853"></a>

## FPoly::RemoveVertex

Source/Runtime/Engine/Private/Polygon.cpp, строка 659 · function

```
void FPoly::RemoveVertex(FVector InVtx)
```

AST · строки 659–662

```
661 Вызывает Vertices.Remove((FVector3f)InVtx)
```

<a id="sym-1346854"></a>

## FPoly::IsCoplanar

Source/Runtime/Engine/Private/Polygon.cpp, строка 666 · function

```
bool FPoly::IsCoplanar()
```

AST · строки 666–689

```
670 Если ( Vertices.Num() <= 3 )
672   Возвращает 1
675 Вызывает CalcNormal(1)
678 Цикл — for (int32 x = 1; x < Vertices.Num(); ++x)
680   Если ( !OnPlane( (FVector)Vertices[x] ) )
682     Возвращает 0
688 Возвращает 1
```

<a id="sym-1346855"></a>

## FPoly::IsConvex

Source/Runtime/Engine/Private/Polygon.cpp, строка 693 · function

```
bool FPoly::IsConvex()
```

AST · строки 693–720

```
695 Объявляет — const int32 VerticesNum = Vertices.Num();
696 Если (VerticesNum > 2)
698   Объявляет — FVector3f Vertex1 = Vertices[VerticesNum - 2];
699   Объявляет — FVector3f Vertex2 = Vertices[VerticesNum - 1];
700   Объявляет — FVector3f EdgeVertex1Vertex2 = (Vertex2 - Vertex1).GetSafeNormal();
702   Цикл — for (int32 Index3 = 0; Index3 < VerticesNum; ++Index3)
704     Объявляет — const FVector3f EdgeVertex1Vertex2Normal = FVector3f::CrossProduct(EdgeVertex1Vertex2, Normal);
705     Объявляет — const FVector3f Vertex3 = Vertices[Index3];
706     Объявляет — const FVector3f EdgeVertex2Vertex3 = (Vertex3 - Vertex2).GetSafeNormal();
708     Если (UE_KINDA_SMALL_NUMBER < FVector3f::DotProduct(EdgeVertex1Vertex2Normal, EdgeVertex2Vertex3))
710       Возвращает false
713     Записывает в Vertex1 значение Vertex2
714     Записывает в Vertex2 значение Vertex3
715     Записывает в EdgeVertex1Vertex2 значение EdgeVertex2Vertex3
719 Возвращает true
```

<a id="sym-1346856"></a>

## FPoly::Triangulate

Source/Runtime/Engine/Private/Polygon.cpp, строка 724 · function

```
int32 FPoly::Triangulate(ABrush * InOwnerBrush,TArray<FPoly> & OutTriangles)
```

AST · строки 724–785

```
726 Ветка препроцессора — #if WITH_EDITOR
728   Если ( Vertices.Num() < 3 )
730     Возвращает 0
733   Объявляет — FClipSMPolygon Polygon(0);
735   Цикл — for( int32 v = 0 ; v < Vertices.Num() ; ++v )
737     Объявляет — FClipSMVertex vtx;
738     Записывает в vtx.Pos значение Vertices[v]
741     Записывает в vtx.TangentX значение FVector3f::ZeroVector
742     Записывает в vtx.TangentY значение FVector3f::ZeroVector
743     Записывает в vtx.TangentZ значение FVector3f::ZeroVector
744     Записывает в vtx.Color значение FColor(0, 0, 0)
745     Цикл — for( int32 uvIndex=0; uvIndex<UE_ARRAY_COUNT(vtx.UVs); ++uvIndex )
747       Записывает в vtx.UVs[uvIndex] значение FVector2D(0.f, 0.f)
751     Вызывает Polygon.Vertices.Add( vtx )
754   Записывает в Polygon.FaceNormal значение (FVector)Normal
757   Объявляет — TArray<FClipSMTriangle> Triangles;
758   Если ( FGeomTools::TriangulatePoly( Triangles, Polygon ) )
762     Вызывает OutTriangles.Empty()
763     Объявляет — FPoly TrianglePoly;
765     Цикл — for( int32 p = 0 ; p < Triangles.Num() ; ++p )
767       Объявляет — FClipSMTriangle* tri = &(Triangles[p]);
769       Вызывает TrianglePoly.Init()
770       Записывает в TrianglePoly.Base значение tri->Vertices[0].Pos
772       Вызывает TrianglePoly.Vertices.Add( tri->Vertices[0].Pos )
773       Вызывает TrianglePoly.Vertices.Add( tri->Vertices[1].Pos )
774       Вызывает TrianglePoly.Vertices.Add( tri->Vertices[2].Pos )
776       Если ( TrianglePoly.Finalize( InOwnerBrush, 0 ) == 0 )
778         Вызывает OutTriangles.Add( TrianglePoly )
784 Возвращает OutTriangles.Num()
```

<a id="sym-1346857"></a>

## FPoly::GetVertexIndex

Source/Runtime/Engine/Private/Polygon.cpp, строка 788 · function

```
int32 FPoly::GetVertexIndex(FVector3f & InVtx)
```

AST · строки 788–802

```
790 Объявляет — int32 idx = INDEX_NONE;
792 Цикл — for( int32 v = 0 ; v < Vertices.Num() ; ++v )
794   Если ( Vertices[v] == InVtx )
796     Записывает в idx значение v
797     Выходит из ближайшего цикла или switch — break;
801 Возвращает idx
```

<a id="sym-1346858"></a>

## FPoly::GetMidPoint

Source/Runtime/Engine/Private/Polygon.cpp, строка 806 · function

```
FVector FPoly::GetMidPoint()
```

AST · строки 806–816

```
808 Объявляет — FVector mid(0,0,0);
810 Цикл — for( int32 v = 0 ; v < Vertices.Num() ; ++v )
812   Обновляет mid операцией += с (FVector)Vertices[v]
815 Возвращает mid / Vertices.Num()
```

<a id="sym-1346859"></a>

## FPoly::BuildInfiniteFPoly

Source/Runtime/Engine/Private/Polygon.cpp, строка 819 · function

```
FPoly FPoly::BuildInfiniteFPoly(const FPlane & InPlane)
```

AST · строки 819–839

```
821 Объявляет — FVector Axis1, Axis2;
824 Вызывает InPlane.FindBestAxisVectors( Axis1, Axis2 )
827 Объявляет — FPoly EdPoly;
828 Вызывает EdPoly.Init()
829 Записывает в EdPoly.Normal.X значение InPlane.X
830 Записывает в EdPoly.Normal.Y значение InPlane.Y
831 Записывает в EdPoly.Normal.Z значение InPlane.Z
832 Записывает в EdPoly.Base значение EdPoly.Normal * InPlane.W
833 Вызывает EdPoly.Vertices.Add( EdPoly.Base + (FVector3f)Axis1*UE_OLD_HALF_WORLD_MAX + (FVector3f)Axis2*UE_OLD_HALF_WORLD_MAX )
834 Вызывает EdPoly.Vertices.Add( EdPoly.Base - (FVector3f)Axis1*UE_OLD_HALF_WORLD_MAX + (FVector3f)Axis2*UE_OLD_HALF_WORLD_MAX )
835 Вызывает EdPoly.Vertices.Add( EdPoly.Base - (FVector3f)Axis1*UE_OLD_HALF_WORLD_MAX - (FVector3f)Axis2*UE_OLD_HALF_WORLD_MAX )
836 Вызывает EdPoly.Vertices.Add( EdPoly.Base + (FVector3f)Axis1*UE_OLD_HALF_WORLD_MAX - (FVector3f)Axis2*UE_OLD_HALF_WORLD_MAX )
838 Возвращает EdPoly
```

<a id="sym-1346860"></a>

## FPoly::BuildAndCutInfiniteFPoly

Source/Runtime/Engine/Private/Polygon.cpp, строка 842 · function

```
FPoly FPoly::BuildAndCutInfiniteFPoly(const FPlane & InPlane,const TArray<FPlane> & InCutPlanes,ABrush * InOwnerBrush)
```

AST · строки 842–865

```
844 Объявляет — FPoly PolyMerged = BuildInfiniteFPoly( InPlane );
845 Вызывает PolyMerged.Finalize( InOwnerBrush, 1 )
847 Объявляет — FPoly Front, Back;
848 Объявляет — int32 result;
850 Цикл — for( int32 p = 0 ; p < InCutPlanes.Num() ; ++p )
852   Объявляет — const FPlane* Plane = &InCutPlanes[p];
854   Записывает в result значение PolyMerged.SplitWithPlane(FVector3f(Plane->GetSafeNormal() * Plane->W), (FVector3f)Plane->GetSafeNormal(), &Front, &Back, 1 )
856   Если ( result == SP_Split )
858     Записывает в PolyMerged значение Back
862 Вызывает PolyMerged.Reverse()
864 Возвращает PolyMerged
```

<a id="sym-1346861"></a>

## FPoly::OnPlane

Source/Runtime/Engine/Private/Polygon.cpp, строка 868 · function

```
bool FPoly::OnPlane(FVector InVtx)
```

AST · строки 868–871

```
870 Возвращает ( FMath::Abs( FVector::PointPlaneDist( InVtx, (FVector)Vertices[0], (FVector)Normal ) ) < UE_THRESH_POINT_ON_PLANE )
```

<a id="sym-1346862"></a>

## FPoly::Split

Source/Runtime/Engine/Private/Polygon.cpp, строка 874 · function

```
int32 FPoly::Split(const FVector3f & InNormal,const FVector3f & InBase)
```

AST · строки 874–890

```
877 Объявляет — FPoly Front, Back;
878 Вызывает Front.Init()
879 Вызывает Back.Init()
880 Выбор ветви — switch( SplitWithPlaneFast( FPlane((FVector)InBase, (FVector)InNormal), &Front, &Back ))
882   Ветка SP_Back
883     Возвращает 0
884   Ветка SP_Split
885     Записывает в *this значение Front
886     Возвращает Vertices.Num()
887   Ветка default
888     Возвращает Vertices.Num()
```

<a id="sym-1346863"></a>

## FPoly::Finalize

Source/Runtime/Engine/Private/Polygon.cpp, строка 894 · function

```
int32 FPoly::Finalize(ABrush * InOwner,int32 NoError)
```

AST · строки 894–952

```
897 Вызывает Fix()
898 Если ( Vertices.Num()<3 )
901   Вызывает check( InOwner )
902   Цикл — for( int32 p = 0 ; p < InOwner->Brush->Polys->Element.Num() ; ++p )
904     Если ( InOwner->Brush->Polys->Element[p] == *this )
906       Вызывает InOwner->Brush->Polys->Element.RemoveAt(p)
907       Выходит из ближайшего цикла или switch — break;
912   Если ( NoError )
913     Возвращает -1
914   Иначе
917     Возвращает -2
922 Если ( CalcNormal() )
925   Если ( NoError )
927     Возвращает -1
929   Иначе
931     Вызывает UE_LOGF(LogPolygon, Error, "FPoly::Finalize: Normalization failed, verts=%d, size=%f", Vertices.Num(), Normal.Size())
932     Цикл — for (int32 VertIdx = 0; VertIdx < Vertices.Num(); ++VertIdx)
934       Вызывает UE_LOGF(LogPolygon, Error, "Vertex %d: <%.6f, %.6f, %.6f>", VertIdx, Vertices[VertIdx].X, Vertices[VertIdx].Y, Vertices[VertIdx].Z)
936     Вызывает ensure(false)
941 Если ( TextureU.IsZero() && TextureV.IsZero() )
943   Цикл — for( int32 i=1; i<Vertices.Num(); i++ )
945     Записывает в TextureU значение ((Vertices[0] - Vertices[i]) ^ Normal).GetSafeNormal()
946     Записывает в TextureV значение (Normal ^ TextureU).GetSafeNormal()
947     Если ( TextureU.SizeSquared()!=0 && TextureV.SizeSquared()!=0 )
948       Выходит из ближайшего цикла или switch — break;
951 Возвращает 0
```

<a id="sym-1346864"></a>

## FPoly::OptimizeIntoConvexPolys

Source/Runtime/Engine/Private/Polygon.cpp, строка 955 · function

```
void FPoly::OptimizeIntoConvexPolys(ABrush * InOwnerBrush,ArrayType & InPolygons)
```

AST · строки 955–1123

```
961 Объявляет — bool bMightHaveMissedSomeNeighbors;
963 Тело цикла — do
965   Записывает в bMightHaveMissedSomeNeighbors значение false
972   Цикл — for (int32 PolyMainIndex = InPolygons.Num() - 1; PolyMainIndex > 0; --PolyMainIndex)
974     Объявляет — FPoly* PolyMain = &InPolygons[PolyMainIndex];
977     Цикл — for (int32 PolyNeighborIndex = PolyMainIndex - 1; PolyNeighborIndex >= 0; --PolyNeighborIndex)
979       Объявляет — const FPoly* PolyNeighbor = &InPolygons[PolyNeighborIndex];
981       Если (PolyMain->Normal.Equals(PolyNeighbor->Normal))
985         Объявляет — const int32 Poly1Num = PolyMain->Vertices.Num();
986         Объявляет — const int32 Poly2Num = PolyNeighbor->Vertices.Num();
989         Объявляет — FVector3f EdgeVtxA, EdgeVtxB;
990         Объявляет — int32 Poly1IndexA = INDEX_NONE, Poly1IndexB = INDEX_NONE;
991         Объявляет — int32 Poly2IndexA = INDEX_NONE, Poly2IndexB = INDEX_NONE;
995         Объявляет — const bool bSharedEdge = [PolyMain, PolyNeighbor, Poly1Num, Poly2Num, &EdgeVtxA, &EdgeVtxB, &Poly1IndexA, &Poly1IndexB, &Poly2IndexA, &Poly2IndexB] { if (Poly1Num > 1 && Poly2Num > 1) { for (Poly1IndexA = Poly1Num - 1, Poly1IndexB = 0; Poly1IndexB < Poly1Num; Poly1IndexA = Poly1IndexB++) { // For each edge in the first polygon ... const FVector3f& Poly1Vtx1 = PolyMain->Vertices[Poly1IndexA]; const FVector3f& Poly1Vtx2 = PolyMain->Vertices[Poly1IndexB]; for (Poly2IndexB = Poly2Num - 1, Poly2IndexA = 0; Poly2IndexA < Poly2Num; Poly2IndexB = Poly2IndexA++) { // ... and for each edge in the second polygon ... const FVector3f& Poly2Vtx1 = PolyNeighbor->Vertices[Poly2IndexB]; const FVector3f& Poly2Vtx2 = PolyNeighbor->Vertices[Poly2IndexA]; // ... check if they have the same vertices for opposite orientation, i.e. a shared edge. if (Poly1Vtx1.Equals(Poly2Vtx2) && Poly1Vtx2.Equals(Poly2Vtx1)) { EdgeVtxA = (Poly1Vtx1 + Poly2Vtx2) * 0.5f; EdgeVtxB = (Poly1Vtx2 + Poly2Vtx1) * 0.5f; return true; } } } } return false; }();
1025         Если (bSharedEdge)
1033           Объявляет — FPoly PolyMerged;
1034           Объявляет — int32 PolyMergedNum = Poly1Num + Poly2Num - 2;
1035           Вызывает PolyMerged.Vertices.SetNumUninitialized(PolyMergedNum)
1037           Объявляет — int32 PolyMergedIndex = 0;
1038           Цикл — for (int32 V = (Poly2IndexA + 1) % Poly2Num; V != Poly2IndexB; V = (V + 1) % Poly2Num)
1040             Записывает в PolyMerged.Vertices[PolyMergedIndex++] значение PolyNeighbor->Vertices[V]
1042           Записывает в PolyMerged.Vertices[PolyMergedIndex++] значение EdgeVtxB
1043           Цикл — for (int32 V = (Poly1IndexB + 1) % Poly1Num; V != Poly1IndexA; V = (V + 1) % Poly1Num)
1045             Записывает в PolyMerged.Vertices[PolyMergedIndex++] значение PolyMain->Vertices[V]
1047           Записывает в PolyMerged.Vertices[PolyMergedIndex] значение EdgeVtxA
1048           Вызывает checkSlow(++PolyMergedIndex == PolyMerged.Vertices.Num())
1052           Записывает в PolyMerged.Normal значение (PolyMain->Normal + PolyNeighbor->Normal) * 0.5f
1055           Объявляет — const bool bIsConvex = [&PolyMerged, &PolyMergedNum] { if (PolyMergedNum > 2) { FVector3f Vertex1 = PolyMerged.Vertices[PolyMergedNum - 2]; int32 Index2 = PolyMergedNum - 1; FVector3f Vertex2 = PolyMerged.Vertices[Index2]; FVector3f EdgeVertex1Vertex2 = (Vertex2 - Vertex1).GetSafeNormal(); for (int32 Index3 = 0; Index3 < PolyMergedNum; ++Index3) { const FVector3f Vertex3 = PolyMerged.Vertices[Index3]; const FVector3f EdgeVertex2Vertex3 = (Vertex3 - Vertex2).GetSafeNormal(); // Neighboring edges are collinear if they point into the same direction. const bool bIsCollinear = EdgeVertex1Vertex2.Equals(EdgeVertex2Vertex3, UE_KINDA_SMALL_NUMBER); if (bIsCollinear) { // Collapse collinear edges by removing vertex 2. PolyMerged.Vertices.RemoveAt(Index2); --PolyMergedNum; // Vertex 1 stays the same, but recompute the edge vector. EdgeVertex1Vertex2 = (Vertex3 - Vertex1).GetSafeNormal(); } else { // Check convexity for neighboring non-collinear edges. const FVector3f EdgeVertex1Vertex2Normal = FVector3f::CrossProduct(EdgeVertex1Vertex2, PolyMerged.Normal); if (UE_KINDA_SMALL_NUMBER < FVector3f::DotProduct(EdgeVertex1Vertex2Normal, EdgeVertex2Vertex3)) { return false; } // Vertex 1 moves to vertex 2, and the edge vector gets updated accordingly. Vertex1 = Vertex2; EdgeVertex1Vertex2 = EdgeVertex2Vertex3; } // Vertex 2 moves to vertex 3. Index2 = Index3; Vertex2 = Vertex3; } } return true; }();
1107           Если (bIsConvex && PolyMerged.IsCoplanar() && PolyMerged.Finalize(InOwnerBrush, 1) == 0)
1110             Обновляет bMightHaveMissedSomeNeighbors операцией |= с PolyMainIndex != InPolygons.Num() - 1 || PolyNeighborIndex != PolyMainIndex - 1
1113             Вызывает InPolygons.RemoveAt(PolyNeighborIndex)
1114             Записывает в InPolygons[--PolyMainIndex] значение PolyMerged
1115             Записывает в PolyMain значение &InPolygons[PolyMainIndex]
963 Условие продолжения — (bMightHaveMissedSomeNeighbors)
```

<a id="sym-1346865"></a>

## FPoly::OptimizeIntoConvexPolys::__anon6f1cb3600202

Source/Runtime/Engine/Private/Polygon.cpp, строка 997 · function

```
FPoly::OptimizeIntoConvexPolys::__anon6f1cb3600202
```

Лямбда AST · строки 997–1023

```
995 Захват лямбды — [PolyMain, PolyNeighbor, Poly1Num, Poly2Num, &EdgeVtxA, &EdgeVtxB, &Poly1IndexA, &Poly1IndexB, &Poly2IndexA, &Poly2IndexB]
998 Если (Poly1Num > 1 && Poly2Num > 1)
1000   Цикл — for (Poly1IndexA = Poly1Num - 1, Poly1IndexB = 0; Poly1IndexB < Poly1Num; Poly1IndexA = Poly1IndexB++)
1003     Объявляет — const FVector3f& Poly1Vtx1 = PolyMain->Vertices[Poly1IndexA];
1004     Объявляет — const FVector3f& Poly1Vtx2 = PolyMain->Vertices[Poly1IndexB];
1006     Цикл — for (Poly2IndexB = Poly2Num - 1, Poly2IndexA = 0; Poly2IndexA < Poly2Num; Poly2IndexB = Poly2IndexA++)
1009       Объявляет — const FVector3f& Poly2Vtx1 = PolyNeighbor->Vertices[Poly2IndexB];
1010       Объявляет — const FVector3f& Poly2Vtx2 = PolyNeighbor->Vertices[Poly2IndexA];
1013       Если (Poly1Vtx1.Equals(Poly2Vtx2) && Poly1Vtx2.Equals(Poly2Vtx1))
1015         Записывает в EdgeVtxA значение (Poly1Vtx1 + Poly2Vtx2) * 0.5f
1016         Записывает в EdgeVtxB значение (Poly1Vtx2 + Poly2Vtx1) * 0.5f
1017         Возвращает true
1022 Возвращает false
```

<a id="sym-1346866"></a>

## FPoly::OptimizeIntoConvexPolys::__anon6f1cb3600302

Source/Runtime/Engine/Private/Polygon.cpp, строка 1056 · function

```
FPoly::OptimizeIntoConvexPolys::__anon6f1cb3600302
```

Лямбда AST · строки 1056–1102

```
1055 Захват лямбды — [&PolyMerged, &PolyMergedNum]
1057 Если (PolyMergedNum > 2)
1059   Объявляет — FVector3f Vertex1 = PolyMerged.Vertices[PolyMergedNum - 2];
1060   Объявляет — int32 Index2 = PolyMergedNum - 1;
1061   Объявляет — FVector3f Vertex2 = PolyMerged.Vertices[Index2];
1062   Объявляет — FVector3f EdgeVertex1Vertex2 = (Vertex2 - Vertex1).GetSafeNormal();
1064   Цикл — for (int32 Index3 = 0; Index3 < PolyMergedNum; ++Index3)
1066     Объявляет — const FVector3f Vertex3 = PolyMerged.Vertices[Index3];
1067     Объявляет — const FVector3f EdgeVertex2Vertex3 = (Vertex3 - Vertex2).GetSafeNormal();
1070     Объявляет — const bool bIsCollinear = EdgeVertex1Vertex2.Equals(EdgeVertex2Vertex3, UE_KINDA_SMALL_NUMBER);
1072     Если (bIsCollinear)
1075       Вызывает PolyMerged.Vertices.RemoveAt(Index2)
1076       Операция — --PolyMergedNum
1079       Записывает в EdgeVertex1Vertex2 значение (Vertex3 - Vertex1).GetSafeNormal()
1081     Иначе
1084       Объявляет — const FVector3f EdgeVertex1Vertex2Normal = FVector3f::CrossProduct(EdgeVertex1Vertex2, PolyMerged.Normal);
1085       Если (UE_KINDA_SMALL_NUMBER < FVector3f::DotProduct(EdgeVertex1Vertex2Normal, EdgeVertex2Vertex3))
1087         Возвращает false
1091       Записывает в Vertex1 значение Vertex2
1092       Записывает в EdgeVertex1Vertex2 значение EdgeVertex2Vertex3
1096     Записывает в Index2 значение Index3
1097     Записывает в Vertex2 значение Vertex3
1101 Возвращает true
```

<a id="sym-1346867"></a>

## FPoly::Faces

Source/Runtime/Engine/Private/Polygon.cpp, строка 1130 · function

```
void FPoly::OptimizeIntoConvexPolys int32 FPoly::Faces(const FPoly & Test) const
```

AST · строки 1130–1149

```
1133 Если ( IsCoplanar( Test ) )
1134   Возвращает 0
1137 Цикл — for( int32 i=0; i<Test.Vertices.Num(); i++ )
1139   Если ( !IsBackfaced( Test.Vertices[i] ) )
1142     Цикл — for( i=0; i<Vertices.Num(); i++ )
1143       Если ( Test.IsBackfaced( Vertices[i] ) )
1144         Возвращает 1
1145     Возвращает 0
1148 Возвращает 0
```

<a id="sym-1346868"></a>

## UPolys::Modify

Source/Runtime/Engine/Private/Polygon.cpp, строка 1152 · function

```
bool UPolys::Modify(bool bAlwaysMarkDirty)
```

AST · строки 1152–1157

```
1154 Вызывает Super::Modify(bAlwaysMarkDirty)
1156 Возвращает !!GUndo
```

<a id="sym-1346869"></a>

## UPolys::AddReferencedObjects

Source/Runtime/Engine/Private/Polygon.cpp, строка 1160 · function

```
void UPolys::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 1160–1171

```
1162 Объявляет — UPolys* This = CastChecked<UPolys>(InThis);
1164 Цикл — for( TArray<FPoly>::TConstIterator ElementIt(This->Element); ElementIt; ++ElementIt )
1166   Объявляет — FPoly PolyElement = *ElementIt;
1167   Вызывает Collector.AddReferencedObject( PolyElement.Actor, This )
1168   Вызывает Collector.AddReferencedObject( PolyElement.Material, This )
1170 Вызывает Super::AddReferencedObjects(This, Collector)
```

<a id="sym-1346870"></a>

## UPolys::Serialize

Source/Runtime/Engine/Private/Polygon.cpp, строка 1173 · function

```
void UPolys::Serialize(FArchive & Ar)
```

AST · строки 1173–1207

```
1175 Вызывает Super::Serialize( Ar )
1176 Если ( Ar.IsTransacting() )
1178   Операция — Ar << Element
1180 Иначе
1182   Если ( Ar.IsLoading() && Ar.UEVer() < VER_UE4_BSP_UNDO_FIX )
1184     Вызывает Element.CountBytes(Ar)
1185     Объявляет — int32 DbNum = Element.Num(), DbMax = DbNum;
1186     Операция — Ar << DbNum << DbMax
1189     Объявляет — UObject* ElementOwner = NULL;
1190     Операция — Ar << ElementOwner
1192     Если (Ar.IsLoading())
1194       Вызывает Element.Empty(DbNum)
1195       Вызывает Element.AddZeroed(DbNum)
1197     Цикл — for (int32 i = 0; i < Element.Num(); i++)
1199       Операция — Ar << Element[i]
1202   Иначе
1204     Операция — Ar << Element
```

<a id="sym-1346871"></a>

## FPositionVertexData::FPositionVertexData

Source/Runtime/Engine/Private/PositionVertexBuffer.cpp, строка 21 · function

```
FPositionVertexData::FPositionVertexData(bool InNeedsCPUAccess=false)
```

AST · строки 21–24

```
22 Инициализирует — : TStaticMeshVertexData<FPositionVertex>(InNeedsCPUAccess)
23 Пустое тело функции.
```

<a id="sym-1346872"></a>

## FPositionVertexBuffer::FPositionVertexBuffer

Source/Runtime/Engine/Private/PositionVertexBuffer.cpp, строка 28 · function

```
FPositionVertexBuffer::FPositionVertexBuffer()
```

AST · строки 28–33

```
28 Инициализирует — : VertexData(NULL), Data(NULL), Stride(0), NumVertices(0)
33 Пустое тело функции.
```

<a id="sym-1346873"></a>

## FPositionVertexBuffer::~FPositionVertexBuffer

Source/Runtime/Engine/Private/PositionVertexBuffer.cpp, строка 35 · function

```
FPositionVertexBuffer::~FPositionVertexBuffer()
```

Передаёт управление CleanUp без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает CleanUp()
```

<a id="sym-1346874"></a>

## FPositionVertexBuffer::CleanUp

Source/Runtime/Engine/Private/PositionVertexBuffer.cpp, строка 41 · function

```
void FPositionVertexBuffer::CleanUp()
```

AST · строки 41–48

```
43 Если (VertexData)
45   Операция — delete VertexData
46   Записывает в VertexData значение nullptr
```

<a id="sym-1346875"></a>

## FPositionVertexBuffer::Init

Source/Runtime/Engine/Private/PositionVertexBuffer.cpp, строка 50 · function

```
void FPositionVertexBuffer::Init(uint32 InNumVertices,bool bInNeedsCPUAccess)
```

AST · строки 50–61

```
52 Записывает в NumVertices значение InNumVertices
53 Записывает в bNeedsCPUAccess значение bInNeedsCPUAccess
56 Вызывает AllocateData(bInNeedsCPUAccess)
59 Вызывает VertexData->ResizeBuffer(NumVertices)
60 Записывает в Data значение NumVertices ? VertexData->GetDataPointer() : nullptr
```

<a id="sym-1346876"></a>

## FPositionVertexBuffer::Init

Source/Runtime/Engine/Private/PositionVertexBuffer.cpp, строка 67 · function

```
void FPositionVertexBuffer::Init(const TArray<FStaticMeshBuildVertex> & InVertices,bool bInNeedsCPUAccess)
```

AST · строки 67–71

```
69 Объявляет — const FConstMeshBuildVertexView VertexView = MakeConstMeshBuildVertexView(InVertices);
70 Вызывает Init(VertexView, bInNeedsCPUAccess)
```

<a id="sym-1346877"></a>

## FPositionVertexBuffer::Init

Source/Runtime/Engine/Private/PositionVertexBuffer.cpp, строка 73 · function

```
void FPositionVertexBuffer::Init(const FConstMeshBuildVertexView & InVertices,bool bInNeedsCPUAccess)
```

AST · строки 73–82

```
75 Вызывает Init(InVertices.Position.Num(), bInNeedsCPUAccess)
78 Цикл — for (int32 VertexIndex = 0; VertexIndex < InVertices.Position.Num(); VertexIndex++)
80   Записывает в VertexPosition(VertexIndex) значение InVertices.Position[VertexIndex]
```

<a id="sym-1346878"></a>

## FPositionVertexBuffer::Init

Source/Runtime/Engine/Private/PositionVertexBuffer.cpp, строка 88 · function

```
void FPositionVertexBuffer::Init(const FPositionVertexBuffer & InVertexBuffer,bool bInNeedsCPUAccess)
```

AST · строки 88–100

```
90 Записывает в bNeedsCPUAccess значение bInNeedsCPUAccess
91 Если ( InVertexBuffer.GetNumVertices() )
93   Вызывает Init(InVertexBuffer.GetNumVertices(), bInNeedsCPUAccess)
95   Вызывает check( Stride == InVertexBuffer.GetStride() )
97   Объявляет — const uint8* InData = InVertexBuffer.Data;
98   Вызывает FMemory::Memcpy( Data, InData, Stride * NumVertices )
```

<a id="sym-1346879"></a>

## FPositionVertexBuffer::Init

Source/Runtime/Engine/Private/PositionVertexBuffer.cpp, строка 102 · function

```
void FPositionVertexBuffer::Init(const TArray<FVector3f> & InPositions,bool bInNeedsCPUAccess)
```

AST · строки 102–114

```
104 Записывает в NumVertices значение InPositions.Num()
105 Записывает в bNeedsCPUAccess значение bInNeedsCPUAccess
106 Если ( NumVertices )
108   Вызывает AllocateData(bInNeedsCPUAccess)
109   Вызывает check( Stride == InPositions.GetTypeSize() )
110   Вызывает VertexData->ResizeBuffer(NumVertices)
111   Записывает в Data значение VertexData->GetDataPointer()
112   Вызывает FMemory::Memcpy( Data, InPositions.GetData(), Stride * NumVertices )
```

<a id="sym-1346880"></a>

## FPositionVertexBuffer::AppendVertices

Source/Runtime/Engine/Private/PositionVertexBuffer.cpp, строка 116 · function

```
bool FPositionVertexBuffer::AppendVertices(const FStaticMeshBuildVertex * Vertices,const uint32 NumVerticesToAppend)
```

AST · строки 116–154

```
118 Объявляет — const uint64 TotalNumVertices = (uint64)NumVertices + (uint64)NumVerticesToAppend;
119 Если (!ensureMsgf(TotalNumVertices < INT32_MAX, TEXT("FPositionVertexBuffer::AppendVertices adding %u to %u vertices exceeds INT32_MAX limit"), NumVerticesToAppend, NumVertices))
121   Возвращает false
124 Если (VertexData == nullptr && NumVerticesToAppend > 0)
127   Вызывает AllocateData(bNeedsCPUAccess)
130 Если ( NumVerticesToAppend > 0 )
132   Вызывает check( VertexData != nullptr )
133   Вызывает check( Vertices != nullptr )
135   Объявляет — const uint32 FirstDestVertexIndex = NumVertices;
136   Обновляет NumVertices операцией += с NumVerticesToAppend
137   Вызывает VertexData->ResizeBuffer( NumVertices )
138   Если ( NumVertices > 0 )
140     Записывает в Data значение VertexData->GetDataPointer()
143     Цикл — for( uint32 VertexIter = 0; VertexIter < NumVerticesToAppend; ++VertexIter )
145       Объявляет — const FStaticMeshBuildVertex& SourceVertex = Vertices[ VertexIter ];
147       Объявляет — const uint32 DestVertexIndex = FirstDestVertexIndex + VertexIter;
148       Записывает в VertexPosition( DestVertexIndex ) значение SourceVertex.Position
153 Возвращает true
```

<a id="sym-1346881"></a>

## FPositionVertexBuffer::Serialize

Source/Runtime/Engine/Private/PositionVertexBuffer.cpp, строка 162 · function

```
void FPositionVertexBuffer::Serialize(FArchive & Ar,bool bInNeedsCPUAccess)
```

AST · строки 162–182

```
164 Записывает в bNeedsCPUAccess значение bInNeedsCPUAccess
166 Вызывает SerializeMetaData(Ar)
168 Если (Ar.IsLoading())
171   Вызывает AllocateData( bInNeedsCPUAccess )
174 Если (VertexData != NULL)
177   Вызывает VertexData->Serialize(Ar)
180   Записывает в Data значение NumVertices ? VertexData->GetDataPointer() : nullptr
```

<a id="sym-1346882"></a>

## FPositionVertexBuffer::SerializeMetaData

Source/Runtime/Engine/Private/PositionVertexBuffer.cpp, строка 184 · function

```
void FPositionVertexBuffer::SerializeMetaData(FArchive & Ar)
```

AST · строки 184–187

```
186 Операция — Ar << Stride << NumVertices
```

<a id="sym-1346883"></a>

## FPositionVertexBuffer::SetMetaData

Source/Runtime/Engine/Private/PositionVertexBuffer.cpp, строка 189 · function

```
void FPositionVertexBuffer::SetMetaData(uint32 InStride,uint32 InNumVertices)
```

AST · строки 189–193

```
191 Записывает в Stride значение InStride
192 Записывает в NumVertices значение InNumVertices
```

<a id="sym-1346884"></a>

## FPositionVertexBuffer::ClearMetaData

Source/Runtime/Engine/Private/PositionVertexBuffer.cpp, строка 195 · function

```
void FPositionVertexBuffer::ClearMetaData()
```

AST · строки 195–198

```
197 Записывает в Stride значение NumVertices = 0
```

<a id="sym-1346885"></a>

## FPositionVertexBuffer::GetAllowCPUAccess

Source/Runtime/Engine/Private/PositionVertexBuffer.cpp, строка 200 · function

```
bool FPositionVertexBuffer::GetAllowCPUAccess() const
```

AST · строки 200–203

```
202 Возвращает VertexData ? VertexData->GetAllowCPUAccess() : false
```

<a id="sym-1346886"></a>

## FPositionVertexBuffer::operator =

Source/Runtime/Engine/Private/PositionVertexBuffer.cpp, строка 208 · function

```
void FPositionVertexBuffer::operator =(const FPositionVertexBuffer & Other)
```

Выполняет присваивание VertexData из NULL. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 208–212

```
211 Записывает в VertexData значение NULL
```

<a id="sym-1346887"></a>

## FPositionVertexBuffer::CreateRHIBuffer

Source/Runtime/Engine/Private/PositionVertexBuffer.cpp, строка 214 · function

```
FBufferRHIRef FPositionVertexBuffer::CreateRHIBuffer(FRHICommandListBase & RHICmdList)
```

AST · строки 214–217

```
216 Возвращает FRenderResource::CreateRHIBuffer(RHICmdList, VertexData, NumVertices, BUF_Static | BUF_ShaderResource, TEXT("FPositionVertexBuffer"))
```

<a id="sym-1346888"></a>

## FPositionVertexBuffer::InitRHIForStreaming

Source/Runtime/Engine/Private/PositionVertexBuffer.cpp, строка 219 · function

```
void FPositionVertexBuffer::InitRHIForStreaming(FRHIBuffer * IntermediateBuffer,FRHIResourceReplaceBatcher & Batcher)
```

AST · строки 219–226

```
221 Вызывает check(VertexBufferRHI)
222 Если (IntermediateBuffer)
224   Вызывает Batcher.EnqueueReplace(VertexBufferRHI, IntermediateBuffer)
```

<a id="sym-1346889"></a>

## FPositionVertexBuffer::ReleaseRHIForStreaming

Source/Runtime/Engine/Private/PositionVertexBuffer.cpp, строка 228 · function

```
void FPositionVertexBuffer::ReleaseRHIForStreaming(FRHIResourceReplaceBatcher & Batcher)
```

AST · строки 228–232

```
230 Вызывает check(VertexBufferRHI)
231 Вызывает Batcher.EnqueueReplace(VertexBufferRHI, nullptr)
```

<a id="sym-1346890"></a>

## FPositionVertexBuffer::InitRHI

Source/Runtime/Engine/Private/PositionVertexBuffer.cpp, строка 234 · function

```
void FPositionVertexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 234–249

```
236 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPositionVertexBuffer::InitRHI)
238 Записывает в VertexBufferRHI значение CreateRHIBuffer(RHICmdList)
241 Если (VertexBufferRHI)
243   Записывает в PositionComponentSRV значение RHICmdList.CreateShaderResourceView( VertexBufferRHI, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R32_FLOAT))
```

<a id="sym-1346891"></a>

## FPositionVertexBuffer::ReleaseRHI

Source/Runtime/Engine/Private/PositionVertexBuffer.cpp, строка 251 · function

```
void FPositionVertexBuffer::ReleaseRHI()
```

AST · строки 251–255

```
253 Вызывает PositionComponentSRV.SafeRelease()
254 Вызывает FVertexBuffer::ReleaseRHI()
```

<a id="sym-1346892"></a>

## FPositionVertexBuffer::AllocateData

Source/Runtime/Engine/Private/PositionVertexBuffer.cpp, строка 257 · function

```
void FPositionVertexBuffer::AllocateData(bool bInNeedsCPUAccess)
```

AST · строки 257–265

```
260 Вызывает CleanUp()
262 Записывает в VertexData значение new FPositionVertexData(bInNeedsCPUAccess)
264 Записывает в Stride значение VertexData->GetStride()
```

<a id="sym-1346893"></a>

## FPositionVertexBuffer::BindPositionVertexBuffer

Source/Runtime/Engine/Private/PositionVertexBuffer.cpp, строка 267 · function

```
void FPositionVertexBuffer::BindPositionVertexBuffer(const FVertexFactory * VertexFactory,FStaticMeshDataType & StaticMeshData) const
```

AST · строки 267–276

```
269 Записывает в StaticMeshData.PositionComponent значение FVertexStreamComponent( this, STRUCT_OFFSET(FPositionVertex, Position), GetStride(), VET_Float3 )
275 Записывает в StaticMeshData.PositionComponentSRV значение PositionComponentSRV
```

<a id="sym-1346894"></a>

## FPostProcessUtils::OverridePostProcessSettings

Source/Runtime/Engine/Private/PostProcessUtils.cpp, строка 7 · function

```
bool FPostProcessUtils::OverridePostProcessSettings(FPostProcessSettings & ThisFrom,const FPostProcessSettings & OtherTo)
```

AST с фрагментами · строки 7–306

```
9 Объявляет — bool bAnyOverwritten = false;
11 Операция — #define UE_SET_PP(Name)\ if (OtherTo.bOverride_##Name)\ {\ ThisFrom.bOverride_##Name = true;\ ThisFrom.Name = OtherTo.Name;\ bAnyOverwritten = true;\ }
20 Вызывает UE_SET_PP(TemperatureType)
21 Вызывает UE_SET_PP(WhiteTemp)
22 Вызывает UE_SET_PP(WhiteTint)
24 Вызывает UE_SET_PP(ColorSaturation)
25 Вызывает UE_SET_PP(ColorContrast)
26 Вызывает UE_SET_PP(ColorGamma)
27 Вызывает UE_SET_PP(ColorGain)
28 Вызывает UE_SET_PP(ColorOffset)
30 Вызывает UE_SET_PP(ColorSaturationShadows)
31 Вызывает UE_SET_PP(ColorContrastShadows)
32 Вызывает UE_SET_PP(ColorGammaShadows)
33 Вызывает UE_SET_PP(ColorGainShadows)
34 Вызывает UE_SET_PP(ColorOffsetShadows)
36 Вызывает UE_SET_PP(ColorSaturationMidtones)
37 Вызывает UE_SET_PP(ColorContrastMidtones)
38 Вызывает UE_SET_PP(ColorGammaMidtones)
39 Вызывает UE_SET_PP(ColorGainMidtones)
40 Вызывает UE_SET_PP(ColorOffsetMidtones)
42 Вызывает UE_SET_PP(ColorSaturationHighlights)
43 Вызывает UE_SET_PP(ColorContrastHighlights)
44 Вызывает UE_SET_PP(ColorGammaHighlights)
45 Вызывает UE_SET_PP(ColorGainHighlights)
46 Вызывает UE_SET_PP(ColorOffsetHighlights)
48 Вызывает UE_SET_PP(ColorCorrectionShadowsMax)
49 Вызывает UE_SET_PP(ColorCorrectionHighlightsMin)
50 Вызывает UE_SET_PP(ColorCorrectionHighlightsMax)
52 Вызывает UE_SET_PP(BlueCorrection)
53 Вызывает UE_SET_PP(ExpandGamut)
54 Вызывает UE_SET_PP(ToneCurveAmount)
56 Вызывает UE_SET_PP(TonemappingMethod)
57 Вызывает UE_SET_PP(FilmSlope)
58 Вызывает UE_SET_PP(FilmToe)
59 Вызывает UE_SET_PP(FilmShoulder)
60 Вызывает UE_SET_PP(FilmBlackClip)
61 Вызывает UE_SET_PP(FilmWhiteClip)
63 Вызывает UE_SET_PP(SceneColorTint)
64 Вызывает UE_SET_PP(SceneFringeIntensity)
65 Вызывает UE_SET_PP(ChromaticAberrationStartOffset)
66 Вызывает UE_SET_PP(BloomIntensity)
67 Вызывает UE_SET_PP(BloomGaussianIntensity)
68 Вызывает UE_SET_PP(BloomThreshold)
69 Вызывает UE_SET_PP(Bloom1Tint)
70 Вызывает UE_SET_PP(BloomSizeScale)
71 Вызывает UE_SET_PP(Bloom1Size)
72 Вызывает UE_SET_PP(Bloom2Tint)
73 Вызывает UE_SET_PP(Bloom2Size)
74 Вызывает UE_SET_PP(Bloom3Tint)
75 Вызывает UE_SET_PP(Bloom3Size)
76 Вызывает UE_SET_PP(Bloom4Tint)
77 Вызывает UE_SET_PP(Bloom4Size)
78 Вызывает UE_SET_PP(Bloom5Tint)
79 Вызывает UE_SET_PP(Bloom5Size)
80 Вызывает UE_SET_PP(Bloom6Tint)
81 Вызывает UE_SET_PP(Bloom6Size)
82 Вызывает UE_SET_PP(BloomDirtMaskIntensity)
83 Вызывает UE_SET_PP(BloomDirtMaskTint)
84 Вызывает UE_SET_PP(BloomConvolutionIntensity)
85 Вызывает UE_SET_PP(BloomConvolutionScatterDispersion)
86 Вызывает UE_SET_PP(BloomConvolutionSize)
87 Вызывает UE_SET_PP(BloomConvolutionCenterUV)
88 Вызывает UE_SET_PP(BloomConvolutionPreFilterMin)
89 Вызывает UE_SET_PP(BloomConvolutionPreFilterMax)
90 Вызывает UE_SET_PP(BloomConvolutionPreFilterMult)
91 Вызывает UE_SET_PP(AmbientCubemapIntensity)
92 Вызывает UE_SET_PP(AmbientCubemapTint)
93 Вызывает UE_SET_PP(CameraShutterSpeed)
94 Вызывает UE_SET_PP(CameraISO)
95 Вызывает UE_SET_PP(AutoExposureLowPercent)
96 Вызывает UE_SET_PP(AutoExposureHighPercent)
97 Вызывает UE_SET_PP(AutoExposureMinBrightness)
98 Вызывает UE_SET_PP(AutoExposureMaxBrightness)
99 Вызывает UE_SET_PP(AutoExposureSpeedUp)
100 Вызывает UE_SET_PP(AutoExposureSpeedDown)
101 Вызывает UE_SET_PP(AutoExposureBias)
102 Вызывает UE_SET_PP(HistogramLogMin)
103 Вызывает UE_SET_PP(HistogramLogMax)
104 Вызывает UE_SET_PP(LocalExposureMethod)
105 Вызывает UE_SET_PP(LocalExposureContrastScale_DEPRECATED)
106 Вызывает UE_SET_PP(LocalExposureHighlightContrastScale)
107 Вызывает UE_SET_PP(LocalExposureShadowContrastScale)
108 Вызывает UE_SET_PP(LocalExposureHighlightThreshold)
109 Вызывает UE_SET_PP(LocalExposureShadowThreshold)
110 Вызывает UE_SET_PP(LocalExposureDetailStrength)
111 Вызывает UE_SET_PP(LocalExposureBlurredLuminanceBlend)
112 Вызывает UE_SET_PP(LocalExposureBlurredLuminanceKernelSizePercent)
113 Вызывает UE_SET_PP(LocalExposureHighlightThresholdStrength)
114 Вызывает UE_SET_PP(LocalExposureShadowThresholdStrength)
115 Вызывает UE_SET_PP(LocalExposureMiddleGreyBias)
116 Вызывает UE_SET_PP(LensFlareIntensity)
117 Вызывает UE_SET_PP(LensFlareTint)
118 Вызывает UE_SET_PP(LensFlareBokehSize)
119 Вызывает UE_SET_PP(LensFlareThreshold)
120 Вызывает UE_SET_PP(VignetteIntensity)
121 Вызывает UE_SET_PP(VignetteType)
122 Вызывает UE_SET_PP(VignetteCenter)
123 Вызывает UE_SET_PP(VignetteColor)
124 Вызывает UE_SET_PP(VignetteSize)
125 Вызывает UE_SET_PP(VignetteSoftness)
126 Вызывает UE_SET_PP(VignetteTexture)
127 Вызывает UE_SET_PP(Sharpen)
128 Вызывает UE_SET_PP(FilmGrainIntensity)
129 Вызывает UE_SET_PP(FilmGrainIntensityShadows)
130 Вызывает UE_SET_PP(FilmGrainIntensityMidtones)
131 Вызывает UE_SET_PP(FilmGrainIntensityHighlights)
132 Вызывает UE_SET_PP(FilmGrainShadowsMax)
133 Вызывает UE_SET_PP(FilmGrainHighlightsMin)
134 Вызывает UE_SET_PP(FilmGrainHighlightsMax)
135 Вызывает UE_SET_PP(FilmGrainScale)
136 Вызывает UE_SET_PP(AmbientOcclusionIntensity)
137 Вызывает UE_SET_PP(AmbientOcclusionStaticFraction)
138 Вызывает UE_SET_PP(AmbientOcclusionRadius)
139 Вызывает UE_SET_PP(AmbientOcclusionFadeDistance)
140 Вызывает UE_SET_PP(AmbientOcclusionFadeRadius)
141 Вызывает UE_SET_PP(AmbientOcclusionDistance_DEPRECATED)
142 Вызывает UE_SET_PP(AmbientOcclusionPower)
143 Вызывает UE_SET_PP(AmbientOcclusionBias)
144 Вызывает UE_SET_PP(AmbientOcclusionQuality)
145 Вызывает UE_SET_PP(AmbientOcclusionMipBlend)
146 Вызывает UE_SET_PP(AmbientOcclusionMipScale)
147 Вызывает UE_SET_PP(AmbientOcclusionMipThreshold)
148 Вызывает UE_SET_PP(AmbientOcclusionTemporalBlendWeight)
149 Вызывает UE_SET_PP(IndirectLightingColor)
150 Вызывает UE_SET_PP(IndirectLightingIntensity)
152 Вызывает UE_SET_PP(DepthOfFieldFocalDistance)
154 Вызывает UE_SET_PP(DepthOfFieldFstop)
155 Вызывает UE_SET_PP(DepthOfFieldMinFstop)
156 Вызывает UE_SET_PP(DepthOfFieldEnabled)
157 Вызывает UE_SET_PP(DepthOfFieldSensorWidth)
158 Вызывает UE_SET_PP(DepthOfFieldSqueezeFactor)
159 Вызывает UE_SET_PP(DepthOfFieldDepthBlurRadius)
160 Вызывает UE_SET_PP(DepthOfFieldUseHairDepth)
161 Вызывает UE_SET_PP(DepthOfFieldDepthBlurAmount)
162 Вызывает UE_SET_PP(DepthOfFieldFocalRegion)
163 Вызывает UE_SET_PP(DepthOfFieldNearTransitionRegion)
164 Вызывает UE_SET_PP(DepthOfFieldFarTransitionRegion)
165 Вызывает UE_SET_PP(DepthOfFieldScale)
166 Вызывает UE_SET_PP(DepthOfFieldNearBlurSize)
167 Вызывает UE_SET_PP(DepthOfFieldFarBlurSize)
168 Вызывает UE_SET_PP(DepthOfFieldOcclusion)
169 Вызывает UE_SET_PP(DepthOfFieldSkyFocusDistance)
170 Вызывает UE_SET_PP(DepthOfFieldVignetteSize)
171 Вызывает UE_SET_PP(DepthOfFieldAspectRatioScalar)
172 Вызывает UE_SET_PP(DepthOfFieldPetzvalBokeh)
173 Вызывает UE_SET_PP(DepthOfFieldPetzvalBokehFalloff)
174 Вызывает UE_SET_PP(DepthOfFieldPetzvalExclusionBoxExtents)
175 Вызывает UE_SET_PP(DepthOfFieldPetzvalExclusionBoxRadius)
176 Вызывает UE_SET_PP(DepthOfFieldBarrelRadius)
177 Вызывает UE_SET_PP(DepthOfFieldBarrelLength)
178 Если (OtherTo.bOverride_DepthOfFieldMatteBoxFlags)
180   Цикл — for (uint32 Index = 0; Index < UE_ARRAY_COUNT(OtherTo.DepthOfFieldMatteBoxFlags); ++Index)
182     Записывает в ThisFrom.DepthOfFieldMatteBoxFlags[Index] значение OtherTo.DepthOfFieldMatteBoxFlags[Index]
184   Записывает в bAnyOverwritten значение true
187 Вызывает UE_SET_PP(MotionBlurAmount)
188 Вызывает UE_SET_PP(MotionBlurMax)
189 Вызывает UE_SET_PP(MotionBlurPerObjectSize)
190 Вызывает UE_SET_PP(ScreenSpaceReflectionQuality)
191 Вызывает UE_SET_PP(ScreenSpaceReflectionIntensity)
192 Вызывает UE_SET_PP(ScreenSpaceReflectionMaxRoughness)
194 Вызывает UE_SET_PP(TranslucencyType)
195 Вызывает UE_SET_PP(RayTracingTranslucencyMaxRoughness)
196 Вызывает UE_SET_PP(RayTracingTranslucencyRefractionRays)
197 Вызывает UE_SET_PP(RayTracingTranslucencySamplesPerPixel)
198 Вызывает UE_SET_PP(RayTracingTranslucencyShadows)
199 Вызывает UE_SET_PP(RayTracingTranslucencyRefraction)
200 Вызывает UE_SET_PP(RayTracingTranslucencyMaxPrimaryHitEvents)
201 Вызывает UE_SET_PP(RayTracingTranslucencyMaxSecondaryHitEvents)
202 Вызывает UE_SET_PP(RayTracingTranslucencyUseRayTracedRefraction)
204 Вызывает UE_SET_PP(DynamicGlobalIlluminationMethod)
205 Вызывает UE_SET_PP(LumenSurfaceCacheResolution)
206 Вызывает UE_SET_PP(LumenSceneLightingQuality)
207 Вызывает UE_SET_PP(LumenSceneDetail)
208 Вызывает UE_SET_PP(LumenSceneViewDistance)
209 Вызывает UE_SET_PP(LumenSceneLightingUpdateSpeed)
210 Вызывает UE_SET_PP(LumenFinalGatherQuality)
211 Вызывает UE_SET_PP(LumenFinalGatherLightingUpdateSpeed)
212 Вызывает UE_SET_PP(LumenFinalGatherScreenTraces)
213 Вызывает UE_SET_PP(LumenMaxTraceDistance)
215 Вызывает UE_SET_PP(LumenDiffuseColorBoost)
216 Вызывает UE_SET_PP(LumenAmbientOcclusionIntensity)
217 Вызывает UE_SET_PP(LumenSkylightLeaking)
218 Вызывает UE_SET_PP(LumenSkylightLeakingTint)
219 Вызывает UE_SET_PP(LumenFullSkylightLeakingDistance)
221 Вызывает UE_SET_PP(LumenRayLightingMode)
222 Вызывает UE_SET_PP(LumenReflectionsScreenTraces)
223 Вызывает UE_SET_PP(LumenFrontLayerTranslucencyReflections)
224 Вызывает UE_SET_PP(LumenMaxRoughnessToTraceReflections)
225 Вызывает UE_SET_PP(LumenMaxReflectionBounces)
226 Вызывает UE_SET_PP(LumenMaxRefractionBounces)
227 Вызывает UE_SET_PP(ReflectionMethod)
228 Вызывает UE_SET_PP(LumenReflectionQuality)
229 Вызывает UE_SET_PP(RayTracingAO)
230 Вызывает UE_SET_PP(RayTracingAOSamplesPerPixel)
231 Вызывает UE_SET_PP(RayTracingAOIntensity)
232 Вызывает UE_SET_PP(RayTracingAORadius)
234 Вызывает UE_SET_PP(bMegaLights)
235 Вызывает UE_SET_PP(MegaLightsFrontLayerTranslucency)
237 Вызывает UE_SET_PP(PathTracingMaxBounces)
238 Вызывает UE_SET_PP(PathTracingSamplesPerPixel)
239 Вызывает UE_SET_PP(PathTracingMaxPathIntensity)
240 Вызывает UE_SET_PP(PathTracingEnableEmissiveMaterials)
241 Вызывает UE_SET_PP(PathTracingEnableReferenceDOF)
242 Вызывает UE_SET_PP(PathTracingEnableReferenceAtmosphere)
243 Вызывает UE_SET_PP(PathTracingEnableDenoiser)
244 Вызывает UE_SET_PP(PathTracingIncludeEmissive)
245 Вызывает UE_SET_PP(PathTracingIncludeDiffuse)
246 Вызывает UE_SET_PP(PathTracingIncludeIndirectDiffuse)
247 Вызывает UE_SET_PP(PathTracingIncludeSpecular)
248 Вызывает UE_SET_PP(PathTracingIncludeIndirectSpecular)
249 Вызывает UE_SET_PP(PathTracingIncludeVolume)
250 Вызывает UE_SET_PP(PathTracingIncludeIndirectVolume)
252 Вызывает UE_SET_PP(DepthOfFieldBladeCount)
255 Если (OtherTo.AmbientCubemap)
257   Записывает в ThisFrom.AmbientCubemap значение OtherTo.AmbientCubemap
258   Записывает в bAnyOverwritten значение true
261 Вызывает UE_SET_PP(ColorGradingIntensity)
262 Вызывает UE_SET_PP(ColorGradingLUT)
264 Вызывает UE_SET_PP(BloomDirtMask)
265 Вызывает UE_SET_PP(BloomMethod)
266 Вызывает UE_SET_PP(BloomConvolutionTexture)
267 Вызывает UE_SET_PP(FilmGrainTexture)
269 Вызывает UE_SET_PP(BloomConvolutionBufferScale)
271 Вызывает UE_SET_PP(AutoExposureBiasCurve)
272 Вызывает UE_SET_PP(AutoExposureMeterMask)
273 Вызывает UE_SET_PP(LocalExposureHighlightContrastCurve)
274 Вызывает UE_SET_PP(LocalExposureShadowContrastCurve)
275 Вызывает UE_SET_PP(LensFlareBokehShape)
277 Если (OtherTo.bOverride_LensFlareTints)
279   Цикл — for (uint32 i = 0; i < 8; ++i)
281     Записывает в ThisFrom.LensFlareTints[i] значение OtherTo.LensFlareTints[i]
283   Записывает в bAnyOverwritten значение true
286 Если (OtherTo.bOverride_MobileHQGaussian)
288   Записывает в ThisFrom.bMobileHQGaussian значение OtherTo.bMobileHQGaussian
289   Записывает в bAnyOverwritten значение true
292 Вызывает UE_SET_PP(AutoExposureMethod)
293 Вызывает UE_SET_PP(AmbientOcclusionRadiusInWS)
294 Вызывает UE_SET_PP(MotionBlurTargetFPS)
295 Вызывает UE_SET_PP(AutoExposureApplyPhysicalCameraExposure)
296 Вызывает UE_SET_PP(UserFlags)
299 Операция — #undef UE_SET_PP
302 Обновляет bAnyOverwritten операцией |= с (ThisFrom.WeightedBlendables.Array.Num() > 0 || OtherTo.WeightedBlendables.Array.Num() > 0)
303 Записывает в ThisFrom.WeightedBlendables значение OtherTo.WeightedBlendables
305 Возвращает bAnyOverwritten
```

<a id="sym-1346895"></a>

## FPostProcessUtils::BlendPostProcessSettings

Source/Runtime/Engine/Private/PostProcessUtils.cpp, строка 308 · function

```
bool FPostProcessUtils::BlendPostProcessSettings(FPostProcessSettings & ThisFrom,const FPostProcessSettings & OtherTo,float BlendFactor)
```

AST с фрагментами · строки 308–660

```
310 Если (UNLIKELY(BlendFactor <= 0.f))
312   Возвращает false
315 Записывает в BlendFactor значение FMath::Clamp(BlendFactor, 0.f, 1.f)
316 Объявляет — const bool bShouldFlip = (BlendFactor >= 0.5f);
318 Объявляет — bool bAnyOverwritten = false;
320 Операция — #define UE_SET_PP(Name)\ if ((OtherTo.bOverride_##Name || ThisFrom.bOverride_##Name) && bShouldFlip)\ {\ ThisFrom.bOverride_##Name = true;\ ThisFrom.Name = OtherTo.Name;\ bAnyOverwritten = true;\ }
328 Операция — #define UE_LERP_PP(Name)\ if (OtherTo.bOverride_##Name || ThisFrom.bOverride_##Name)\ {\ ThisFrom.bOverride_##Name = true;\ ThisFrom.Name = FMath::Lerp(ThisFrom.Name, OtherTo.Name, BlendFactor);\ bAnyOverwritten = true;\ }
337 Вызывает UE_SET_PP(TemperatureType)
338 Вызывает UE_LERP_PP(WhiteTemp)
339 Вызывает UE_LERP_PP(WhiteTint)
341 Вызывает UE_LERP_PP(ColorSaturation)
342 Вызывает UE_LERP_PP(ColorContrast)
343 Вызывает UE_LERP_PP(ColorGamma)
344 Вызывает UE_LERP_PP(ColorGain)
345 Вызывает UE_LERP_PP(ColorOffset)
347 Вызывает UE_LERP_PP(ColorSaturationShadows)
348 Вызывает UE_LERP_PP(ColorContrastShadows)
349 Вызывает UE_LERP_PP(ColorGammaShadows)
350 Вызывает UE_LERP_PP(ColorGainShadows)
351 Вызывает UE_LERP_PP(ColorOffsetShadows)
353 Вызывает UE_LERP_PP(ColorSaturationMidtones)
354 Вызывает UE_LERP_PP(ColorContrastMidtones)
355 Вызывает UE_LERP_PP(ColorGammaMidtones)
356 Вызывает UE_LERP_PP(ColorGainMidtones)
357 Вызывает UE_LERP_PP(ColorOffsetMidtones)
359 Вызывает UE_LERP_PP(ColorSaturationHighlights)
360 Вызывает UE_LERP_PP(ColorContrastHighlights)
361 Вызывает UE_LERP_PP(ColorGammaHighlights)
362 Вызывает UE_LERP_PP(ColorGainHighlights)
363 Вызывает UE_LERP_PP(ColorOffsetHighlights)
365 Вызывает UE_LERP_PP(ColorCorrectionShadowsMax)
366 Вызывает UE_LERP_PP(ColorCorrectionHighlightsMin)
367 Вызывает UE_LERP_PP(ColorCorrectionHighlightsMax)
369 Вызывает UE_LERP_PP(BlueCorrection)
370 Вызывает UE_LERP_PP(ExpandGamut)
371 Вызывает UE_LERP_PP(ToneCurveAmount)
373 Вызывает UE_SET_PP(TonemappingMethod)
374 Вызывает UE_LERP_PP(FilmSlope)
375 Вызывает UE_LERP_PP(FilmToe)
376 Вызывает UE_LERP_PP(FilmShoulder)
377 Вызывает UE_LERP_PP(FilmBlackClip)
378 Вызывает UE_LERP_PP(FilmWhiteClip)
380 Вызывает UE_LERP_PP(SceneColorTint)
381 Вызывает UE_LERP_PP(SceneFringeIntensity)
382 Вызывает UE_LERP_PP(ChromaticAberrationStartOffset)
383 Вызывает UE_LERP_PP(BloomIntensity)
384 Вызывает UE_LERP_PP(BloomGaussianIntensity)
385 Вызывает UE_LERP_PP(BloomThreshold)
386 Вызывает UE_LERP_PP(Bloom1Tint)
387 Вызывает UE_LERP_PP(BloomSizeScale)
388 Вызывает UE_LERP_PP(Bloom1Size)
389 Вызывает UE_LERP_PP(Bloom2Tint)
390 Вызывает UE_LERP_PP(Bloom2Size)
391 Вызывает UE_LERP_PP(Bloom3Tint)
392 Вызывает UE_LERP_PP(Bloom3Size)
393 Вызывает UE_LERP_PP(Bloom4Tint)
394 Вызывает UE_LERP_PP(Bloom4Size)
395 Вызывает UE_LERP_PP(Bloom5Tint)
396 Вызывает UE_LERP_PP(Bloom5Size)
397 Вызывает UE_LERP_PP(Bloom6Tint)
398 Вызывает UE_LERP_PP(Bloom6Size)
399 Вызывает UE_LERP_PP(BloomDirtMaskIntensity)
400 Вызывает UE_LERP_PP(BloomDirtMaskTint)
401 Вызывает UE_LERP_PP(BloomConvolutionIntensity)
402 Вызывает UE_LERP_PP(BloomConvolutionScatterDispersion)
403 Вызывает UE_LERP_PP(BloomConvolutionSize)
404 Вызывает UE_LERP_PP(BloomConvolutionCenterUV)
405 Вызывает UE_LERP_PP(BloomConvolutionPreFilterMin)
406 Вызывает UE_LERP_PP(BloomConvolutionPreFilterMax)
407 Вызывает UE_LERP_PP(BloomConvolutionPreFilterMult)
408 Вызывает UE_LERP_PP(AmbientCubemapIntensity)
409 Вызывает UE_LERP_PP(AmbientCubemapTint)
410 Вызывает UE_LERP_PP(CameraShutterSpeed)
411 Вызывает UE_LERP_PP(CameraISO)
412 Вызывает UE_LERP_PP(AutoExposureLowPercent)
413 Вызывает UE_LERP_PP(AutoExposureHighPercent)
414 Вызывает UE_LERP_PP(AutoExposureMinBrightness)
415 Вызывает UE_LERP_PP(AutoExposureMaxBrightness)
416 Вызывает UE_LERP_PP(AutoExposureSpeedUp)
417 Вызывает UE_LERP_PP(AutoExposureSpeedDown)
418 Вызывает UE_LERP_PP(AutoExposureBias)
419 Вызывает UE_LERP_PP(HistogramLogMin)
420 Вызывает UE_LERP_PP(HistogramLogMax)
421 Вызывает UE_SET_PP(LocalExposureMethod)
422 Вызывает UE_LERP_PP(LocalExposureContrastScale_DEPRECATED)
423 Вызывает UE_LERP_PP(LocalExposureHighlightContrastScale)
424 Вызывает UE_LERP_PP(LocalExposureShadowContrastScale)
425 Вызывает UE_LERP_PP(LocalExposureHighlightThreshold)
426 Вызывает UE_LERP_PP(LocalExposureShadowThreshold)
427 Вызывает UE_LERP_PP(LocalExposureDetailStrength)
428 Вызывает UE_LERP_PP(LocalExposureBlurredLuminanceBlend)
429 Вызывает UE_LERP_PP(LocalExposureBlurredLuminanceKernelSizePercent)
430 Вызывает UE_LERP_PP(LocalExposureHighlightThresholdStrength)
431 Вызывает UE_LERP_PP(LocalExposureShadowThresholdStrength)
432 Вызывает UE_LERP_PP(LocalExposureMiddleGreyBias)
433 Вызывает UE_LERP_PP(LensFlareIntensity)
434 Вызывает UE_LERP_PP(LensFlareTint)
435 Вызывает UE_LERP_PP(LensFlareBokehSize)
436 Вызывает UE_LERP_PP(LensFlareThreshold)
437 Вызывает UE_LERP_PP(VignetteIntensity)
438 Вызывает UE_SET_PP(VignetteType)
439 Вызывает UE_LERP_PP(VignetteCenter)
440 Вызывает UE_LERP_PP(VignetteColor)
441 Вызывает UE_LERP_PP(VignetteSize)
442 Вызывает UE_LERP_PP(VignetteSoftness)
443 Вызывает UE_SET_PP(VignetteTexture)
444 Вызывает UE_LERP_PP(Sharpen)
445 Вызывает UE_LERP_PP(FilmGrainIntensity)
446 Вызывает UE_LERP_PP(FilmGrainIntensityShadows)
447 Вызывает UE_LERP_PP(FilmGrainIntensityMidtones)
448 Вызывает UE_LERP_PP(FilmGrainIntensityHighlights)
449 Вызывает UE_LERP_PP(FilmGrainShadowsMax)
450 Вызывает UE_LERP_PP(FilmGrainHighlightsMin)
451 Вызывает UE_LERP_PP(FilmGrainHighlightsMax)
452 Вызывает UE_LERP_PP(FilmGrainScale)
453 Вызывает UE_LERP_PP(AmbientOcclusionIntensity)
454 Вызывает UE_LERP_PP(AmbientOcclusionStaticFraction)
455 Вызывает UE_LERP_PP(AmbientOcclusionRadius)
456 Вызывает UE_LERP_PP(AmbientOcclusionFadeDistance)
457 Вызывает UE_LERP_PP(AmbientOcclusionFadeRadius)
458 Вызывает UE_LERP_PP(AmbientOcclusionDistance_DEPRECATED)
459 Вызывает UE_LERP_PP(AmbientOcclusionPower)
460 Вызывает UE_LERP_PP(AmbientOcclusionBias)
461 Вызывает UE_LERP_PP(AmbientOcclusionQuality)
462 Вызывает UE_LERP_PP(AmbientOcclusionMipBlend)
463 Вызывает UE_LERP_PP(AmbientOcclusionMipScale)
464 Вызывает UE_LERP_PP(AmbientOcclusionMipThreshold)
465 Вызывает UE_LERP_PP(AmbientOcclusionTemporalBlendWeight)
466 Вызывает UE_LERP_PP(IndirectLightingColor)
467 Вызывает UE_LERP_PP(IndirectLightingIntensity)
469 Если (OtherTo.bOverride_DepthOfFieldFocalDistance)
471   Если (ThisFrom.DepthOfFieldFocalDistance == 0.0f || OtherTo.DepthOfFieldFocalDistance == 0.0f)
473     Записывает в ThisFrom.DepthOfFieldFocalDistance значение OtherTo.DepthOfFieldFocalDistance
475   Иначе
477     Записывает в ThisFrom.DepthOfFieldFocalDistance значение FMath::Lerp(ThisFrom.DepthOfFieldFocalDistance, OtherTo.DepthOfFieldFocalDistance, BlendFactor)
479   Записывает в bAnyOverwritten значение true
481 Вызывает UE_SET_PP(DepthOfFieldEnabled)
482 Вызывает UE_LERP_PP(DepthOfFieldFstop)
483 Вызывает UE_LERP_PP(DepthOfFieldMinFstop)
484 Вызывает UE_LERP_PP(DepthOfFieldSensorWidth)
485 Вызывает UE_LERP_PP(DepthOfFieldSqueezeFactor)
486 Вызывает UE_LERP_PP(DepthOfFieldDepthBlurRadius)
487 Вызывает UE_SET_PP(DepthOfFieldUseHairDepth)
488 Вызывает UE_LERP_PP(DepthOfFieldDepthBlurAmount)
489 Вызывает UE_LERP_PP(DepthOfFieldPetzvalBokeh)
490 Вызывает UE_LERP_PP(DepthOfFieldPetzvalBokehFalloff)
491 Вызывает UE_LERP_PP(DepthOfFieldPetzvalExclusionBoxExtents)
492 Вызывает UE_LERP_PP(DepthOfFieldPetzvalExclusionBoxRadius)
493 Вызывает UE_LERP_PP(DepthOfFieldBarrelRadius)
494 Вызывает UE_LERP_PP(DepthOfFieldBarrelLength)
495 Если (OtherTo.bOverride_DepthOfFieldMatteBoxFlags)
497   Цикл — for (uint32 Index = 0; Index < UE_ARRAY_COUNT(OtherTo.DepthOfFieldMatteBoxFlags); ++Index)
499     Записывает в ThisFrom.DepthOfFieldMatteBoxFlags[Index] значение OtherTo.DepthOfFieldMatteBoxFlags[Index]
501   Записывает в bAnyOverwritten значение true
503 Вызывает UE_LERP_PP(DepthOfFieldFocalRegion)
504 Вызывает UE_LERP_PP(DepthOfFieldNearTransitionRegion)
505 Вызывает UE_LERP_PP(DepthOfFieldFarTransitionRegion)
506 Вызывает UE_LERP_PP(DepthOfFieldScale)
507 Вызывает UE_LERP_PP(DepthOfFieldNearBlurSize)
508 Вызывает UE_LERP_PP(DepthOfFieldFarBlurSize)
509 Вызывает UE_LERP_PP(DepthOfFieldOcclusion)
510 Вызывает UE_LERP_PP(DepthOfFieldSkyFocusDistance)
511 Вызывает UE_LERP_PP(DepthOfFieldVignetteSize)
512 Вызывает UE_LERP_PP(DepthOfFieldAspectRatioScalar)
513 Вызывает UE_LERP_PP(MotionBlurAmount)
514 Вызывает UE_LERP_PP(MotionBlurMax)
515 Вызывает UE_LERP_PP(MotionBlurPerObjectSize)
516 Вызывает UE_LERP_PP(ScreenSpaceReflectionQuality)
517 Вызывает UE_LERP_PP(ScreenSpaceReflectionIntensity)
518 Вызывает UE_LERP_PP(ScreenSpaceReflectionMaxRoughness)
520 Вызывает UE_SET_PP(TranslucencyType)
521 Вызывает UE_SET_PP(RayTracingTranslucencyMaxRoughness)
522 Вызывает UE_SET_PP(RayTracingTranslucencyRefractionRays)
523 Вызывает UE_SET_PP(RayTracingTranslucencySamplesPerPixel)
524 Вызывает UE_SET_PP(RayTracingTranslucencyShadows)
525 Вызывает UE_SET_PP(RayTracingTranslucencyRefraction)
526 Вызывает UE_SET_PP(RayTracingTranslucencyMaxPrimaryHitEvents)
527 Вызывает UE_SET_PP(RayTracingTranslucencyMaxSecondaryHitEvents)
528 Вызывает UE_SET_PP(RayTracingTranslucencyUseRayTracedRefraction)
530 Вызывает UE_SET_PP(DynamicGlobalIlluminationMethod)
531 Вызывает UE_SET_PP(LumenSurfaceCacheResolution)
532 Вызывает UE_SET_PP(LumenSceneLightingQuality)
533 Вызывает UE_SET_PP(LumenSceneDetail)
534 Вызывает UE_SET_PP(LumenSceneViewDistance)
535 Вызывает UE_SET_PP(LumenSceneLightingUpdateSpeed)
536 Вызывает UE_SET_PP(LumenFinalGatherQuality)
537 Вызывает UE_SET_PP(LumenFinalGatherLightingUpdateSpeed)
538 Вызывает UE_SET_PP(LumenFinalGatherScreenTraces)
539 Вызывает UE_SET_PP(LumenMaxTraceDistance)
541 Вызывает UE_LERP_PP(LumenDiffuseColorBoost)
542 Вызывает UE_LERP_PP(LumenAmbientOcclusionIntensity)
543 Вызывает UE_LERP_PP(LumenSkylightLeaking)
544 Вызывает UE_LERP_PP(LumenSkylightLeakingTint)
545 Вызывает UE_LERP_PP(LumenFullSkylightLeakingDistance)
547 Вызывает UE_SET_PP(LumenRayLightingMode)
548 Вызывает UE_SET_PP(LumenReflectionsScreenTraces)
549 Вызывает UE_SET_PP(LumenFrontLayerTranslucencyReflections)
550 Вызывает UE_SET_PP(LumenMaxRoughnessToTraceReflections)
551 Вызывает UE_SET_PP(LumenMaxReflectionBounces)
552 Вызывает UE_SET_PP(LumenMaxRefractionBounces)
553 Вызывает UE_SET_PP(ReflectionMethod)
554 Вызывает UE_SET_PP(LumenReflectionQuality)
555 Вызывает UE_SET_PP(RayTracingAO)
556 Вызывает UE_SET_PP(RayTracingAOSamplesPerPixel)
557 Вызывает UE_SET_PP(RayTracingAOIntensity)
558 Вызывает UE_SET_PP(RayTracingAORadius)
560 Вызывает UE_SET_PP(bMegaLights)
561 Вызывает UE_SET_PP(MegaLightsFrontLayerTranslucency)
563 Вызывает UE_SET_PP(PathTracingMaxBounces)
564 Вызывает UE_SET_PP(PathTracingSamplesPerPixel)
565 Вызывает UE_LERP_PP(PathTracingMaxPathIntensity)
566 Вызывает UE_SET_PP(PathTracingEnableEmissiveMaterials)
567 Вызывает UE_SET_PP(PathTracingEnableReferenceDOF)
568 Вызывает UE_SET_PP(PathTracingEnableReferenceAtmosphere)
569 Вызывает UE_SET_PP(PathTracingEnableDenoiser)
570 Вызывает UE_SET_PP(PathTracingIncludeEmissive)
571 Вызывает UE_SET_PP(PathTracingIncludeDiffuse)
572 Вызывает UE_SET_PP(PathTracingIncludeIndirectDiffuse)
573 Вызывает UE_SET_PP(PathTracingIncludeSpecular)
574 Вызывает UE_SET_PP(PathTracingIncludeIndirectSpecular)
575 Вызывает UE_SET_PP(PathTracingIncludeVolume)
576 Вызывает UE_SET_PP(PathTracingIncludeIndirectVolume)
578 Вызывает UE_SET_PP(DepthOfFieldBladeCount)
581 Если (bShouldFlip)
583   Записывает в ThisFrom.AmbientCubemap значение OtherTo.AmbientCubemap
584   Записывает в bAnyOverwritten значение true
588 Вызывает UE_LERP_PP(ColorGradingIntensity)
589 Вызывает UE_SET_PP(ColorGradingLUT)
591 Вызывает UE_SET_PP(BloomDirtMask)
592 Вызывает UE_SET_PP(BloomMethod)
593 Вызывает UE_SET_PP(BloomConvolutionTexture)
594 Вызывает UE_SET_PP(FilmGrainTexture)
597 Вызывает UE_SET_PP(BloomConvolutionBufferScale)
599 Вызывает UE_SET_PP(AutoExposureBiasCurve)
600 Вызывает UE_SET_PP(AutoExposureMeterMask)
601 Вызывает UE_SET_PP(LocalExposureHighlightContrastCurve)
602 Вызывает UE_SET_PP(LocalExposureShadowContrastCurve)
603 Вызывает UE_SET_PP(LensFlareBokehShape)
605 Если (OtherTo.bOverride_LensFlareTints)
607   Цикл — for (uint32 i = 0; i < 8; ++i)
609     Записывает в ThisFrom.LensFlareTints[i] значение FMath::Lerp(ThisFrom.LensFlareTints[i], OtherTo.LensFlareTints[i], BlendFactor)
611   Записывает в bAnyOverwritten значение true
614 Если (OtherTo.bOverride_MobileHQGaussian && bShouldFlip)
616   Записывает в ThisFrom.bMobileHQGaussian значение OtherTo.bMobileHQGaussian
617   Записывает в bAnyOverwritten значение true
620 Вызывает UE_SET_PP(AutoExposureMethod)
621 Вызывает UE_SET_PP(AmbientOcclusionRadiusInWS)
622 Вызывает UE_SET_PP(MotionBlurTargetFPS)
623 Вызывает UE_SET_PP(AutoExposureApplyPhysicalCameraExposure)
624 Вызывает UE_SET_PP(UserFlags)
627 Операция — #undef UE_SET_PP
628 Операция — #undef UE_LERP_PP
633 Обновляет bAnyOverwritten операцией |= с (ThisFrom.WeightedBlendables.Array.Num() > 0 || OtherTo.WeightedBlendables.Array.Num() > 0)
634 Перебор — for (FWeightedBlendable& ThisBlendable : ThisFrom.WeightedBlendables.Array)
636   Объявляет — const bool bFoundInOther = OtherTo.WeightedBlendables.Array.ContainsByPredicate( [&ThisBlendable](const FWeightedBlendable& OtherBlendable) { return ThisBlendable.Object == OtherBlendable.Object; });
641   Если (!bFoundInOther)
643     Обновляет ThisBlendable.Weight операцией *= с (1.0f - BlendFactor)
646 Перебор — for (const FWeightedBlendable& OtherBlendable : OtherTo.WeightedBlendables.Array)
648   Объявляет — const bool bFoundInThis = ThisFrom.WeightedBlendables.Array.ContainsByPredicate( [&OtherBlendable](FWeightedBlendable& ThisBlendable) { return ThisBlendable.Object == OtherBlendable.Object; });
653   Если (!bFoundInThis)
655     Вызывает ThisFrom.WeightedBlendables.Array.Emplace(OtherBlendable.Weight * BlendFactor, OtherBlendable.Object)
659 Возвращает bAnyOverwritten
```

<a id="sym-1346896"></a>

## FPostProcessUtils::BlendPostProcessSettings::__anon85719f4e0102

Source/Runtime/Engine/Private/PostProcessUtils.cpp, строка 638 · function

```
FPostProcessUtils::BlendPostProcessSettings::__anon85719f4e0102(const FWeightedBlendable& OtherBlendable)
```

Лямбда AST · строки 638–640

```
637 Захват лямбды — [&ThisBlendable]
639 Возвращает ThisBlendable.Object == OtherBlendable.Object
```

<a id="sym-1346897"></a>

## FPostProcessUtils::BlendPostProcessSettings::__anon85719f4e0202

Source/Runtime/Engine/Private/PostProcessUtils.cpp, строка 650 · function

```
FPostProcessUtils::BlendPostProcessSettings::__anon85719f4e0202(FWeightedBlendable& ThisBlendable)
```

Лямбда AST · строки 650–652

```
649 Захват лямбды — [&OtherBlendable]
651 Возвращает ThisBlendable.Object == OtherBlendable.Object
```

<a id="sym-1346898"></a>

## APostProcessVolume::APostProcessVolume

Source/Runtime/Engine/Private/PostProcessVolume.cpp, строка 13 · function

```
APostProcessVolume::APostProcessVolume(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–24

```
14 Инициализирует — : Super(ObjectInitializer)
16 Вызывает GetBrushComponent()->SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
18 Записывает в GetBrushComponent()->bAlwaysCreatePhysicsState значение true
19 Записывает в GetBrushComponent()->Mobility значение EComponentMobility::Movable
21 Записывает в bEnabled значение true
22 Записывает в BlendRadius значение 100.0f
23 Записывает в BlendWeight значение 1.0f
```

<a id="sym-1346899"></a>

## PostProcessVolumeOnEditorActorMoved

Source/Runtime/Engine/Private/PostProcessVolume.cpp, строка 38 · function

```
void PostProcessVolumeOnEditorActorMoved(AActor * InActor)
```

AST · строки 38–53

```
40 Объявляет — APostProcessVolume* VolumeActor = Cast<APostProcessVolume>(InActor);
41 Если (VolumeActor)
43   Объявляет — UWorld* World = VolumeActor->GetWorld();
44   Если (World && World->WorldType == EWorldType::Editor)
47     Если (World->RemovePostProcessVolume(VolumeActor))
49       Вызывает World->AddPostProcessVolume(VolumeActor)
```

<a id="sym-1346900"></a>

## APostProcessVolume::PostUnregisterAllComponents

Source/Runtime/Engine/Private/PostProcessVolume.cpp, строка 56 · function

```
void APostProcessVolume::PostUnregisterAllComponents()
```

AST · строки 56–80

```
58 Ветка препроцессора — #if WITH_EDITOR
59   Если (GEngine)
61     Операция — GPostProcessVolumeDelegateCount--
62     Вызывает check(GPostProcessVolumeDelegateCount >= 0)
64     Если (GPostProcessVolumeDelegateCount == 0)
66       Вызывает GEngine->OnActorMoved().Remove(GPostProcessVolumeActorMovedDelegateHandle)
68       Вызывает GPostProcessVolumeActorMovedDelegateHandle.Reset()
74 Вызывает Super::PostUnregisterAllComponents()
76 Если (GetWorld())
78   Вызывает GetWorld()->RemovePostProcessVolume(this)
```

<a id="sym-1346901"></a>

## APostProcessVolume::PostRegisterAllComponents

Source/Runtime/Engine/Private/PostProcessVolume.cpp, строка 82 · function

```
void APostProcessVolume::PostRegisterAllComponents()
```

AST · строки 82–99

```
85 Вызывает Super::PostRegisterAllComponents()
86 Вызывает GetWorld()->AddPostProcessVolume(this)
88 Ветка препроцессора — #if WITH_EDITOR
89   Если (GEngine)
92     Если (GPostProcessVolumeDelegateCount == 0)
94       Записывает в GPostProcessVolumeActorMovedDelegateHandle значение GEngine->OnActorMoved().AddStatic(&PostProcessVolumeOnEditorActorMoved)
96     Операция — GPostProcessVolumeDelegateCount++
```

<a id="sym-1346902"></a>

## APostProcessVolume::IsPPVEnabled

Source/Runtime/Engine/Private/PostProcessVolume.cpp, строка 101 · function

```
bool APostProcessVolume::IsPPVEnabled() const
```

AST · строки 101–113

```
103 Ветка препроцессора — #if WITH_EDITOR
104   Объявляет — const bool bShowInEditor = GIsEditor ? !IsHiddenEd() : false;
105   Объявляет — const bool bInGameWorld = GetWorld() && GetWorld()->UsesGameHiddenFlags();
109   Возвращает bEnabled != 0 && (bInGameWorld || (!bInGameWorld && bShowInEditor))
110   Ветка препроцессора — #else
111     Возвращает bEnabled != 0
```

<a id="sym-1346903"></a>

## APostProcessVolume::EncompassesPoint

Source/Runtime/Engine/Private/PostProcessVolume.cpp, строка 115 · function

```
bool APostProcessVolume::EncompassesPoint(FVector Point,float SphereRadius,float * OutDistanceToPoint)
```

Возвращает результат AVolume::EncompassesPoint с аргументами Point, SphereRadius, OutDistanceToPoint. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–119

```
118 Возвращает AVolume::EncompassesPoint(Point, SphereRadius, OutDistanceToPoint)
```

<a id="sym-1346904"></a>

## APostProcessVolume::Serialize

Source/Runtime/Engine/Private/PostProcessVolume.cpp, строка 121 · function

```
void APostProcessVolume::Serialize(FArchive & Ar)
```

AST · строки 121–130

```
123 Вызывает Super::Serialize(Ar)
124 Ветка препроцессора — #if WITH_EDITOR
125   Если (Ar.IsLoading())
127     Вызывает Settings.OnAfterLoad()
```

<a id="sym-1346905"></a>

## APostProcessVolume::PostInitProperties

Source/Runtime/Engine/Private/PostProcessVolume.cpp, строка 132 · function

```
void APostProcessVolume::PostInitProperties()
```

AST · строки 132–142

```
134 Вызывает Super::PostInitProperties()
136 Ветка препроцессора — #if WITH_EDITOR
137   Если (!IsTemplate() && !VolumeGuid.IsValid())
139     Записывает в VolumeGuid значение FGuid::NewDeterministicGuid(GetPathName())
```

<a id="sym-1346906"></a>

## APostProcessVolume::PostEditChangeProperty

Source/Runtime/Engine/Private/PostProcessVolume.cpp, строка 145 · function

```
void APostProcessVolume::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 145–191

```
147 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
149 Объявляет — static const FName NAME_Blendables = FName("Blendables");
151 Объявляет — const FName ChangedPropertyName = (PropertyChangedEvent.Property != NULL) ? PropertyChangedEvent.Property->GetFName() : NAME_None;
153 Если (ChangedPropertyName == NAME_Blendables)
156   Объявляет — uint32 Count = Settings.WeightedBlendables.Array.Num();
157   Цикл — for(uint32 i = 0; i < Count; ++i)
159     Объявляет — UObject* Obj = Settings.WeightedBlendables.Array[i].Object;
161     Если (!Cast<IBlendableInterface>(Obj))
163       Записывает в Settings.WeightedBlendables.Array[i] значение FWeightedBlendable()
168 Если (ChangedPropertyName == GET_MEMBER_NAME_CHECKED(APostProcessVolume, bUnbound))
170   Если (bUnbound)
172     Записывает в bIsSpatiallyLoaded значение false
176 Если (PropertyChangedEvent.Property)
178   Операция — #define CHECK_VIRTUALTEXTURE_USAGE(property) { \ static const FName PropertyName = GET_MEMBER_NAME_STRING_CHECKED(FPostProcessSettings, property); \ if (PropertyChangedEvent.Property->GetFName() == PropertyName) \ { \ VirtualTextureUtils::CheckAndReportInvalidUsage(this, PropertyName, Settings.property); \ } \ }
186   Вызывает CHECK_VIRTUALTEXTURE_USAGE(BloomDirtMask)
187   Вызывает CHECK_VIRTUALTEXTURE_USAGE(ColorGradingLUT)
188   Вызывает CHECK_VIRTUALTEXTURE_USAGE(LensFlareBokehShape)
189   Операция — #undef CHECK_VIRTUALTEXTURE_USAGE
```

<a id="sym-1346907"></a>

## APostProcessVolume::CanEditChange

Source/Runtime/Engine/Private/PostProcessVolume.cpp, строка 193 · function

```
bool APostProcessVolume::CanEditChange(const FProperty * InProperty) const
```

AST с фрагментами · строки 193–307

```
195 Если (InProperty)
197   Объявляет — FString PropertyName = InProperty->GetName();
200   Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS { bool bIsMobile = false
204   Если (UWorld* World = GetWorld())
206     Если (FSceneInterface* Scene = World->Scene)
208       Записывает в bIsMobile значение Scene->GetShadingPath(Scene->GetFeatureLevel()) == EShadingPath::Mobile
212   Объявляет — bool bHaveCinematicDOF = !bIsMobile;
213   Объявляет — bool bHaveGaussianDOF = bIsMobile;
215   Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FPostProcessSettings, DepthOfFieldScale) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FPostProcessSettings, DepthOfFieldNearBlurSize) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FPostProcessSettings, DepthOfFieldFarBlurSize) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FPostProcessSettings, DepthOfFieldSkyFocusDistance) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FPostProcessSettings, DepthOfFieldVignetteSize) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FPostProcessSettings, DepthOfFieldNearTransitionRegion) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FPostProcessSettings, DepthOfFieldFarTransitionRegion) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FPostProcessSettings, DepthOfFieldFocalRegion))
224     Возвращает bHaveGaussianDOF
227   Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FPostProcessSettings, DepthOfFieldDepthBlurAmount) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FPostProcessSettings, DepthOfFieldDepthBlurRadius) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FPostProcessSettings, DepthOfFieldMinFstop) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FPostProcessSettings, DepthOfFieldBladeCount))
232     Возвращает bHaveCinematicDOF
235   Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FPostProcessSettings, DepthOfFieldFstop))
237     Возвращает ( bHaveCinematicDOF || Settings.AutoExposureMethod == EAutoExposureMethod::AEM_Manual )
241   Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FPostProcessSettings, CameraShutterSpeed) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FPostProcessSettings, CameraISO))
244     Возвращает Settings.AutoExposureMethod == EAutoExposureMethod::AEM_Manual
248   Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FPostProcessSettings, AutoExposureMinBrightness) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FPostProcessSettings, AutoExposureMaxBrightness) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FPostProcessSettings, AutoExposureSpeedUp) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FPostProcessSettings, AutoExposureSpeedDown))
253     Возвращает ( Settings.AutoExposureMethod == EAutoExposureMethod::AEM_Histogram || Settings.AutoExposureMethod == EAutoExposureMethod::AEM_Basic )
258   Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FPostProcessSettings, AutoExposureLowPercent) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FPostProcessSettings, AutoExposureHighPercent) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FPostProcessSettings, HistogramLogMin) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FPostProcessSettings, HistogramLogMax) )
263     Возвращает Settings.AutoExposureMethod == EAutoExposureMethod::AEM_Histogram
266   Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FPostProcessSettings, LumenRayLightingMode))
268     Объявляет — static IConsoleVariable* RayTracingCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.RayTracing"));
269     Если (RayTracingCVar->GetInt() == 0)
271       Возвращает false
275   Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FPostProcessSettings, DynamicGlobalIlluminationMethod) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FPostProcessSettings, ReflectionMethod))
278     Объявляет — static IConsoleVariable* ForwardShadingCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.ForwardShading"));
279     Если (ForwardShadingCVar->GetInt() != 0)
281       Возвращает false
285 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(APostProcessVolume, bEnabled))
289 Возвращает true
292 Если (!bEnabled)
294   Возвращает false
297 Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(APostProcessVolume, BlendRadius))
299   Если (bUnbound)
301     Возвращает false
```

<a id="sym-1346908"></a>

## TVolumeLightingSample::TVolumeLightingSample

Source/Runtime/Engine/Private/PrecomputedLightVolume.cpp, строка 18 · function

```
TVolumeLightingSample::TVolumeLightingSample(const TVolumeLightingSample<2> & Other)
```

AST · строки 18–25

```
20 Записывает в Position значение Other.Position
21 Записывает в Radius значение Other.Radius
22 Записывает в Lighting значение Other.Lighting
23 Записывает в PackedSkyBentNormal значение Other.PackedSkyBentNormal
24 Записывает в DirectionalLightShadowing значение Other.DirectionalLightShadowing
```

<a id="sym-1346909"></a>

## TVolumeLightingSample::TVolumeLightingSample

Source/Runtime/Engine/Private/PrecomputedLightVolume.cpp, строка 26 · function

```
TVolumeLightingSample::TVolumeLightingSample(const TVolumeLightingSample<2> & Other)
```

AST · строки 26–45

```
28 Записывает в Position значение Other.Position
29 Записывает в Radius значение Other.Radius
30 Записывает в PackedSkyBentNormal значение Other.PackedSkyBentNormal
31 Записывает в DirectionalLightShadowing значение Other.DirectionalLightShadowing
33 Цикл — for (int i = 0; i < 4; ++i)
35   Записывает в Lighting.R.V[i] значение Other.Lighting.R.V[i]
36   Записывает в Lighting.G.V[i] значение Other.Lighting.G.V[i]
37   Записывает в Lighting.B.V[i] значение Other.Lighting.B.V[i]
39 Цикл — for (int i = 4; i < 9; ++i)
41   Записывает в Lighting.R.V[i] значение 0.0f
42   Записывает в Lighting.G.V[i] значение 0.0f
43   Записывает в Lighting.B.V[i] значение 0.0f
```

<a id="sym-1346910"></a>

## TVolumeLightingSample::TVolumeLightingSample

Source/Runtime/Engine/Private/PrecomputedLightVolume.cpp, строка 47 · function

```
TVolumeLightingSample::TVolumeLightingSample(const TVolumeLightingSample<3> & Other)
```

AST · строки 47–60

```
49 Записывает в Position значение Other.Position
50 Записывает в Radius значение Other.Radius
51 Записывает в PackedSkyBentNormal значение Other.PackedSkyBentNormal
52 Записывает в DirectionalLightShadowing значение Other.DirectionalLightShadowing
54 Цикл — for (int i = 0; i < 4; ++i)
56   Записывает в Lighting.R.V[i] значение Other.Lighting.R.V[i]
57   Записывает в Lighting.G.V[i] значение Other.Lighting.G.V[i]
58   Записывает в Lighting.B.V[i] значение Other.Lighting.B.V[i]
```

<a id="sym-1346911"></a>

## TVolumeLightingSample::TVolumeLightingSample

Source/Runtime/Engine/Private/PrecomputedLightVolume.cpp, строка 62 · function

```
TVolumeLightingSample::TVolumeLightingSample(const TVolumeLightingSample<3> & Other)
```

AST · строки 62–69

```
64 Записывает в Position значение Other.Position
65 Записывает в Radius значение Other.Radius
66 Записывает в Lighting значение Other.Lighting
67 Записывает в PackedSkyBentNormal значение Other.PackedSkyBentNormal
68 Записывает в DirectionalLightShadowing значение Other.DirectionalLightShadowing
```

<a id="sym-1346912"></a>

## operator <<

Source/Runtime/Engine/Private/PrecomputedLightVolume.cpp, строка 72 · function

```
FArchive & operator <<(FArchive & Ar,TVolumeLightingSample<2> & Sample)
```

Границы Ctags · строки 72–89

```
74 Операция — Ar << Sample.Position
75 Операция — Ar << Sample.Radius
76 Операция — Ar << Sample.Lighting
78 Если (Ar.UEVer() >= VER_UE4_SKY_BENT_NORMAL)
80   Операция — Ar << Sample.PackedSkyBentNormal
83 Если (Ar.UEVer() >= VER_UE4_VOLUME_SAMPLE_LOW_QUALITY_SUPPORT)
85   Операция — Ar << Sample.DirectionalLightShadowing
88 Возвращает Ar
```

<a id="sym-1346913"></a>

## operator <<

Source/Runtime/Engine/Private/PrecomputedLightVolume.cpp, строка 91 · function

```
FArchive & operator <<(FArchive & Ar,TVolumeLightingSample<3> & Sample)
```

Границы Ctags · строки 91–100

```
94 Операция — Ar << Sample.Position
95 Операция — Ar << Sample.Radius
96 Операция — Ar << Sample.Lighting
97 Операция — Ar << Sample.PackedSkyBentNormal
98 Операция — Ar << Sample.DirectionalLightShadowing
99 Возвращает Ar
```

<a id="sym-1346914"></a>

## FPrecomputedLightVolumeData::FPrecomputedLightVolumeData

Source/Runtime/Engine/Private/PrecomputedLightVolume.cpp, строка 102 · function

```
FPrecomputedLightVolumeData::FPrecomputedLightVolumeData()
```

AST · строки 102–106

```
102 Инициализирует — : bInitialized(false), HighQualityLightmapOctree(FVector::ZeroVector, HALF_WORLD_MAX), LowQualityLightmapOctree(FVector::ZeroVector, HALF_WORLD_MAX)
106 Пустое тело функции.
```

<a id="sym-1346915"></a>

## FPrecomputedLightVolumeData::~FPrecomputedLightVolumeData

Source/Runtime/Engine/Private/PrecomputedLightVolume.cpp, строка 108 · function

```
FPrecomputedLightVolumeData::~FPrecomputedLightVolumeData()
```

AST · строки 108–115

```
110 Если (bInitialized)
112   Объявляет — const SIZE_T VolumeBytes = GetAllocatedBytes();
113   Вызывает DEC_DWORD_STAT_BY(STAT_PrecomputedLightVolumeBuildData, VolumeBytes)
```

<a id="sym-1346916"></a>

## LoadVolumeLightSamples

Source/Runtime/Engine/Private/PrecomputedLightVolume.cpp, строка 117 · function

```
void LoadVolumeLightSamples(FArchive & Ar,int32 ArchiveNumSHSamples,TArray<FVolumeLightingSample> & Samples)
```

AST · строки 117–145

```
120 Если (ArchiveNumSHSamples == NUM_INDIRECT_LIGHTING_SH_COEFFICIENTS)
122   Операция — Ar << Samples
124 Иначе
124   Если (ArchiveNumSHSamples == 9)
126     Объявляет — TArray< TVolumeLightingSample<3> > DummySamples;
127     Операция — Ar << DummySamples
128     Перебор — for (TVolumeLightingSample<3>& LoadedSample : DummySamples)
130       Вызывает Samples.Add(FVolumeLightingSample(LoadedSample))
133   Иначе
135     Вызывает checkf(ArchiveNumSHSamples == 4, TEXT("NumSHSamples: %i"), ArchiveNumSHSamples)
137     Объявляет — TArray< TVolumeLightingSample<2> > DummySamples;
138     Операция — Ar << DummySamples
140     Перебор — for (TVolumeLightingSample<2>& LoadedSample : DummySamples)
142       Вызывает Samples.Add(FVolumeLightingSample(LoadedSample))
```

<a id="sym-1346917"></a>

## operator <<

Source/Runtime/Engine/Private/PrecomputedLightVolume.cpp, строка 147 · function

```
FArchive & operator <<(FArchive & Ar,FPrecomputedLightVolumeData & Volume)
```

Границы Ctags · строки 147–247

```
149 Вызывает Ar.UsingCustomVersion(FRenderingObjectVersion::GUID)
151 Если (Ar.IsCountingMemory())
153   Объявляет — const int32 AllocatedBytes = Volume.GetAllocatedBytes();
154   Вызывает Ar.CountBytes(AllocatedBytes, AllocatedBytes)
156 Иначе
156   Если (Ar.IsLoading())
158     Объявляет — bool bVolumeInitialized = false;
159     Операция — Ar << bVolumeInitialized
160     Если (bVolumeInitialized)
162       Объявляет — FBox Bounds;
163       Операция — Ar << Bounds
164       Объявляет — float SampleSpacing = 0.0f;
165       Операция — Ar << SampleSpacing
166       Вызывает Volume.Initialize(Bounds)
169       Объявляет — int32 NumSHSamples = 4;
170       Если (Ar.CustomVer(FRenderingObjectVersion::GUID) >= FRenderingObjectVersion::IndirectLightingCache3BandSupport)
172         Операция — Ar << NumSHSamples
175       Объявляет — TArray<FVolumeLightingSample> HighQualitySamples;
176       Вызывает LoadVolumeLightSamples(Ar, NumSHSamples, HighQualitySamples)
179       Если (FPlatformProperties::SupportsHighQualityLightmaps() && (GIsEditor || AllowHighQualityLightmaps(GMaxRHIFeatureLevel)))
182         Цикл — for(int32 SampleIndex = 0; SampleIndex < HighQualitySamples.Num(); SampleIndex++)
184           Вызывает Volume.AddHighQualityLightingSample(HighQualitySamples[SampleIndex])
188       Объявляет — TArray<FVolumeLightingSample> LowQualitySamples;
190       Если (Ar.UEVer() >= VER_UE4_VOLUME_SAMPLE_LOW_QUALITY_SUPPORT)
192         Вызывает LoadVolumeLightSamples(Ar, NumSHSamples, LowQualitySamples)
195       Если (FPlatformProperties::SupportsLowQualityLightmaps() && (GIsEditor || !AllowHighQualityLightmaps(GMaxRHIFeatureLevel)))
198         Цикл — for(int32 SampleIndex = 0; SampleIndex < LowQualitySamples.Num(); SampleIndex++)
200           Вызывает Volume.AddLowQualityLightingSample(LowQualitySamples[SampleIndex])
204       Вызывает Volume.FinalizeSamples()
207   Иначе
207     Если (Ar.IsSaving())
209       Операция — Ar << Volume.bInitialized
210       Если (Volume.bInitialized)
212         Операция — Ar << Volume.Bounds
213         Объявляет — float SampleSpacing = 0.0f;
214         Операция — Ar << SampleSpacing
216         Объявляет — int32 NumSHSamples = NUM_INDIRECT_LIGHTING_SH_COEFFICIENTS;
217         Операция — Ar << NumSHSamples
219         Объявляет — TArray<FVolumeLightingSample> HighQualitySamples;
221         Если (!Ar.IsCooking() || Ar.CookingTarget()->SupportsFeature(ETargetPlatformFeatures::HighQualityLightmaps))
224           Вызывает Volume.HighQualityLightmapOctree.FindAllElements([&HighQualitySamples](const FVolumeLightingSample& Sample) { HighQualitySamples.Add(Sample); })
230         Операция — Ar << HighQualitySamples
232         Объявляет — TArray<FVolumeLightingSample> LowQualitySamples;
234         Если (!Ar.IsCooking() || Ar.CookingTarget()->SupportsFeature(ETargetPlatformFeatures::LowQualityLightmaps))
237           Вызывает Volume.LowQualityLightmapOctree.FindAllElements([&LowQualitySamples](const FVolumeLightingSample& Sample) { LowQualitySamples.Add(Sample); })
243         Операция — Ar << LowQualitySamples
246 Возвращает Ar
```

<a id="sym-1346918"></a>

## operator <<::__anone1e7d0b00102

Source/Runtime/Engine/Private/PrecomputedLightVolume.cpp, строка 225 · function

```
operator <<::__anone1e7d0b00102(const FVolumeLightingSample& Sample)
```

Лямбда AST · строки 225–227

```
224 Захват лямбды — [&HighQualitySamples]
226 Вызывает HighQualitySamples.Add(Sample)
```

<a id="sym-1346919"></a>

## operator <<::__anone1e7d0b00202

Source/Runtime/Engine/Private/PrecomputedLightVolume.cpp, строка 238 · function

```
operator <<::__anone1e7d0b00202(const FVolumeLightingSample& Sample)
```

Лямбда AST · строки 238–240

```
237 Захват лямбды — [&LowQualitySamples]
239 Вызывает LowQualitySamples.Add(Sample)
```

<a id="sym-1346920"></a>

## operator <<

Source/Runtime/Engine/Private/PrecomputedLightVolume.cpp, строка 249 · function

```
FArchive & operator <<(FArchive & Ar,FPrecomputedLightVolumeData * & Volume)
```

Границы Ctags · строки 249–266

```
251 Объявляет — bool bValid = Volume != NULL;
253 Операция — Ar << bValid
255 Если (bValid)
257   Если (Ar.IsLoading())
259     Записывает в Volume значение new FPrecomputedLightVolumeData()
262   Операция — Ar << (*Volume)
265 Возвращает Ar
```

<a id="sym-1346921"></a>

## FPrecomputedLightVolumeData::Initialize

Source/Runtime/Engine/Private/PrecomputedLightVolume.cpp, строка 269 · function

```
void FPrecomputedLightVolumeData::Initialize(const FBox & NewBounds)
```

AST · строки 269–277

```
271 Вызывает InvalidateLightingCache()
272 Записывает в bInitialized значение true
273 Записывает в Bounds значение NewBounds
275 Записывает в HighQualityLightmapOctree значение FLightVolumeOctree(NewBounds.GetCenter(), NewBounds.GetExtent().GetMax())
276 Записывает в LowQualityLightmapOctree значение FLightVolumeOctree(NewBounds.GetCenter(), NewBounds.GetExtent().GetMax())
```

<a id="sym-1346922"></a>

## FPrecomputedLightVolumeData::AddHighQualityLightingSample

Source/Runtime/Engine/Private/PrecomputedLightVolume.cpp, строка 280 · function

```
void FPrecomputedLightVolumeData::AddHighQualityLightingSample(const FVolumeLightingSample & NewHighQualitySample)
```

AST · строки 280–284

```
282 Вызывает check(bInitialized)
283 Вызывает HighQualityLightmapOctree.AddElement(NewHighQualitySample)
```

<a id="sym-1346923"></a>

## FPrecomputedLightVolumeData::AddLowQualityLightingSample

Source/Runtime/Engine/Private/PrecomputedLightVolume.cpp, строка 286 · function

```
void FPrecomputedLightVolumeData::AddLowQualityLightingSample(const FVolumeLightingSample & NewLowQualitySample)
```

AST · строки 286–290

```
288 Вызывает check(bInitialized)
289 Вызывает LowQualityLightmapOctree.AddElement(NewLowQualitySample)
```

<a id="sym-1346924"></a>

## FPrecomputedLightVolumeData::FinalizeSamples

Source/Runtime/Engine/Private/PrecomputedLightVolume.cpp, строка 293 · function

```
void FPrecomputedLightVolumeData::FinalizeSamples()
```

AST · строки 293–301

```
295 Вызывает check(bInitialized)
297 Вызывает HighQualityLightmapOctree.ShrinkElements()
298 Вызывает LowQualityLightmapOctree.ShrinkElements()
299 Объявляет — const SIZE_T VolumeBytes = GetAllocatedBytes();
300 Вызывает INC_DWORD_STAT_BY(STAT_PrecomputedLightVolumeBuildData, VolumeBytes)
```

<a id="sym-1346925"></a>

## FPrecomputedLightVolumeData::InvalidateLightingCache

Source/Runtime/Engine/Private/PrecomputedLightVolume.cpp, строка 304 · function

```
void FPrecomputedLightVolumeData::InvalidateLightingCache()
```

AST · строки 304–315

```
306 Если (bInitialized)
309   Объявляет — const SIZE_T VolumeBytes = GetAllocatedBytes();
310   Вызывает DEC_DWORD_STAT_BY(STAT_PrecomputedLightVolumeBuildData, VolumeBytes)
311   Вызывает HighQualityLightmapOctree.Destroy()
312   Вызывает LowQualityLightmapOctree.Destroy()
313   Записывает в bInitialized значение false
```

<a id="sym-1346926"></a>

## FPrecomputedLightVolumeData::GetAllocatedBytes

Source/Runtime/Engine/Private/PrecomputedLightVolume.cpp, строка 317 · function

```
SIZE_T FPrecomputedLightVolumeData::GetAllocatedBytes() const
```

AST · строки 317–323

```
319 Объявляет — SIZE_T NodeBytes = 0;
320 Обновляет NodeBytes операцией += с HighQualityLightmapOctree.GetSizeBytes()
321 Обновляет NodeBytes операцией += с LowQualityLightmapOctree.GetSizeBytes()
322 Возвращает NodeBytes
```

<a id="sym-1346927"></a>

## FPrecomputedLightVolume::FPrecomputedLightVolume

Source/Runtime/Engine/Private/PrecomputedLightVolume.cpp, строка 326 · function

```
FPrecomputedLightVolume::FPrecomputedLightVolume()
```

AST · строки 326–331

```
326 Инициализирует — : Data(NULL), bAddedToScene(false), OctreeForRendering(NULL), WorldOriginOffset(ForceInitToZero)
331 Пустое тело функции.
```

<a id="sym-1346928"></a>

## FPrecomputedLightVolume::~FPrecomputedLightVolume

Source/Runtime/Engine/Private/PrecomputedLightVolume.cpp, строка 333 · function

```
FPrecomputedLightVolume::~FPrecomputedLightVolume()
```

AST · строки 333–335

```
334 Пустое тело функции.
```

<a id="sym-1346929"></a>

## FPrecomputedLightVolume::AddToScene

Source/Runtime/Engine/Private/PrecomputedLightVolume.cpp, строка 337 · function

```
void FPrecomputedLightVolume::AddToScene(FSceneInterface * Scene,UMapBuildDataRegistry * Registry,FGuid LevelBuildDataId)
```

AST · строки 337–361

```
339 Вызывает check(!bAddedToScene)
341 Объявляет — const FPrecomputedLightVolumeData* NewData = NULL;
343 Если (Registry)
345   Записывает в NewData значение Registry->GetLevelPrecomputedLightVolumeBuildData(LevelBuildDataId)
348 Если (NewData && NewData->bInitialized && Scene)
350   Записывает в bAddedToScene значение true
352   Объявляет — FPrecomputedLightVolume* Volume = this;
354   Вызывает ENQUEUE_RENDER_COMMAND(SetVolumeDataCommand) ([Volume, NewData, Scene](FRHICommandListImmediate& RHICmdList) { Volume->SetData(NewData, Scene); })
359   Вызывает Scene->AddPrecomputedLightVolume(this)
```

<a id="sym-1346930"></a>

## FPrecomputedLightVolume::AddToScene::__anone1e7d0b00302

Source/Runtime/Engine/Private/PrecomputedLightVolume.cpp, строка 356 · function

```
FPrecomputedLightVolume::AddToScene::__anone1e7d0b00302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 356–358

```
355 Захват лямбды — [Volume, NewData, Scene]
357 Вызывает Volume->SetData(NewData, Scene)
```

<a id="sym-1346931"></a>

## FPrecomputedLightVolume::RemoveFromScene

Source/Runtime/Engine/Private/PrecomputedLightVolume.cpp, строка 363 · function

```
void FPrecomputedLightVolume::RemoveFromScene(FSceneInterface * Scene)
```

AST · строки 363–376

```
365 Если (bAddedToScene)
367   Записывает в bAddedToScene значение false
369   Если (Scene)
371     Вызывает Scene->RemovePrecomputedLightVolume(this)
375 Записывает в WorldOriginOffset значение FVector::ZeroVector
```

<a id="sym-1346932"></a>

## FPrecomputedLightVolume::SetData

Source/Runtime/Engine/Private/PrecomputedLightVolume.cpp, строка 378 · function

```
void FPrecomputedLightVolume::SetData(const FPrecomputedLightVolumeData * NewData,FSceneInterface * Scene)
```

AST · строки 378–382

```
380 Записывает в Data значение NewData
381 Записывает в OctreeForRendering значение AllowHighQualityLightmaps(Scene->GetFeatureLevel()) ? &Data->HighQualityLightmapOctree : &Data->LowQualityLightmapOctree
```

<a id="sym-1346933"></a>

## FPrecomputedLightVolume::InterpolateIncidentRadiancePoint

Source/Runtime/Engine/Private/PrecomputedLightVolume.cpp, строка 384 · function

```
void FPrecomputedLightVolume::InterpolateIncidentRadiancePoint(const FVector & InWorldPosition,float & AccumulatedWeight,float & AccumulatedDirectionalLightShadowing,FSHVectorRGB3 & AccumulatedIncidentRadiance,FVector & SkyBentNormal) const
```

AST · строки 384–420

```
392 Вызывает checkf(this, TEXT("FPrecomputedLightVolume::InterpolateIncidentRadiancePoint() is called on a null volume. Fix the call site."))
395 Если (Data->bInitialized)
397   Объявляет — FVector WorldPosition = InWorldPosition - WorldOriginOffset;
398   Объявляет — FBoxCenterAndExtent BoundingBox( WorldPosition, FVector::ZeroVector );
400   Вызывает OctreeForRendering->FindElementsWithBoundsTest(BoundingBox, [&AccumulatedIncidentRadiance, &SkyBentNormal, &AccumulatedDirectionalLightShadowing, &AccumulatedWeight, &WorldPosition](const FVolumeLightingSample& VolumeSample) { const float DistanceSquared = ((FVector)VolumeSample.Position - WorldPosition).SizeSquared(); const float RadiusSquared = FMath::Square(VolumeSample.Radius); if (DistanceSquared < RadiusSquared) { const float InvRadiusSquared = 1.0f / RadiusSquared; // Weight each sample with the fraction that Position is to the center of the sample, and inversely to the sample radius. // The weight goes to 0 when Position is on the bounding radius of the sample, so the interpolated result is continuous. // The sample's radius size is a factor so that smaller samples contribute more than larger, low detail ones. const float SampleWeight = (1.0f - DistanceSquared * InvRadiusSquared) * InvRadiusSquared; // Accumulate weighted results and the total weight for normalization later AccumulatedIncidentRadiance += VolumeSample.Lighting * SampleWeight; SkyBentNormal += VolumeSample.GetSkyBentNormalUnpacked() * SampleWeight; AccumulatedDirectionalLightShadowing += VolumeSample.DirectionalLightShadowing * SampleWeight; AccumulatedWeight += SampleWeight; } })
```

<a id="sym-1346934"></a>

## FPrecomputedLightVolume::InterpolateIncidentRadiancePoint::__anone1e7d0b00402

Source/Runtime/Engine/Private/PrecomputedLightVolume.cpp, строка 401 · function

```
FPrecomputedLightVolume::InterpolateIncidentRadiancePoint::__anone1e7d0b00402(const FVolumeLightingSample& VolumeSample)
```

Лямбда AST · строки 401–418

```
400 Захват лямбды — [&AccumulatedIncidentRadiance, &SkyBentNormal, &AccumulatedDirectionalLightShadowing, &AccumulatedWeight, &WorldPosition]
402 Объявляет — const float DistanceSquared = ((FVector)VolumeSample.Position - WorldPosition).SizeSquared();
403 Объявляет — const float RadiusSquared = FMath::Square(VolumeSample.Radius);
405 Если (DistanceSquared < RadiusSquared)
407   Объявляет — const float InvRadiusSquared = 1.0f / RadiusSquared;
411   Объявляет — const float SampleWeight = (1.0f - DistanceSquared * InvRadiusSquared) * InvRadiusSquared;
413   Обновляет AccumulatedIncidentRadiance операцией += с VolumeSample.Lighting * SampleWeight
414   Обновляет SkyBentNormal операцией += с VolumeSample.GetSkyBentNormalUnpacked() * SampleWeight
415   Обновляет AccumulatedDirectionalLightShadowing операцией += с VolumeSample.DirectionalLightShadowing * SampleWeight
416   Обновляет AccumulatedWeight операцией += с SampleWeight
```

<a id="sym-1346935"></a>

## FPrecomputedLightVolume::InterpolateIncidentRadianceBlock

Source/Runtime/Engine/Private/PrecomputedLightVolume.cpp, строка 423 · function

```
void FPrecomputedLightVolume::InterpolateIncidentRadianceBlock(const FBoxCenterAndExtent & InBoundingBox,const FIntVector & QueryCellDimensions,const FIntVector & DestCellDimensions,const FIntVector & DestCellPosition,TArray<float> & AccumulatedWeights,TArray<FSHVectorRGB2> & AccumulatedIncidentRadiance) const
```

AST · строки 423–499

```
432 Вызывает checkf(this, TEXT("FPrecomputedLightVolume::InterpolateIncidentRadianceBlock() is called on a null volume. Fix the call site."))
435 Если (Data->bInitialized)
437   Объявляет — FBoxCenterAndExtent BoundingBox = InBoundingBox;
438   Записывает в BoundingBox.Center значение BoundingBox.Center - FVector4(WorldOriginOffset, 0.f)
440   Объявляет — static TArray<const FVolumeLightingSample*> PotentiallyIntersectingSamples;
441   Вызывает PotentiallyIntersectingSamples.Reset(100)
444   Вызывает OctreeForRendering->FindElementsWithBoundsTest(BoundingBox, [&](const FVolumeLightingSample& VolumeSample) { PotentiallyIntersectingSamples.Add(&VolumeSample); })
449   Объявляет — const int32 LinearIndexBase = DestCellPosition.Z * DestCellDimensions.Y * DestCellDimensions.X + DestCellPosition.Y * DestCellDimensions.X + DestCellPosition.X;
453   Объявляет — const int32 CenterIndex = LinearIndexBase + (QueryCellDimensions.Z / 2 * DestCellDimensions.Y + QueryCellDimensions.Y / 2) * DestCellDimensions.X + QueryCellDimensions.X / 2;
455   Цикл — for (int32 SampleIndex = 0; SampleIndex < PotentiallyIntersectingSamples.Num(); SampleIndex++)
457     Объявляет — const FVolumeLightingSample& VolumeSample = *PotentiallyIntersectingSamples[SampleIndex];
459     Объявляет — const float RadiusSquared = FMath::Square(VolumeSample.Radius);
460     Объявляет — const float WeightBase = 1.0f / RadiusSquared;
461     Объявляет — const float WeightMultiplier = -1.0f / (RadiusSquared * RadiusSquared);
463     Объявляет — const FVector BaseTranslationFromSample = BoundingBox.Center - BoundingBox.Extent - FVector4((FVector)VolumeSample.Position);
464     Объявляет — const FVector QuerySteps = BoundingBox.Extent / FVector(QueryCellDimensions) * 2;
465     Объявляет — FVector TranslationFromSample = BaseTranslationFromSample;
467     Цикл — for (int32 Z = 0; Z < QueryCellDimensions.Z; Z++)
469       Цикл — for (int32 Y = 0; Y < QueryCellDimensions.Y; Y++)
471         Цикл — for (int32 X = 0; X < QueryCellDimensions.X; X++)
473           Объявляет — const float DistanceSquared = TranslationFromSample.SizeSquared();
475           Если (DistanceSquared < RadiusSquared)
477             Объявляет — const int32 LinearIndex = LinearIndexBase + (Z * DestCellDimensions.Y + Y) * DestCellDimensions.X + X;
481             Объявляет — const float SampleWeight = DistanceSquared * WeightMultiplier + WeightBase;
483             Обновляет AccumulatedIncidentRadiance[LinearIndex] операцией += с TSHVectorRGB<2>(VolumeSample.Lighting) * SampleWeight
484             Обновляет AccumulatedWeights[LinearIndex] операцией += с SampleWeight
487           Обновляет TranslationFromSample.X операцией += с QuerySteps.X
490         Записывает в TranslationFromSample.X значение BaseTranslationFromSample.X
491         Обновляет TranslationFromSample.Y операцией += с QuerySteps.Y
494       Записывает в TranslationFromSample.Y значение BaseTranslationFromSample.Y
495       Обновляет TranslationFromSample.Z операцией += с QuerySteps.Z
```

<a id="sym-1346936"></a>

## FPrecomputedLightVolume::InterpolateIncidentRadianceBlock::__anone1e7d0b00502

Source/Runtime/Engine/Private/PrecomputedLightVolume.cpp, строка 445 · function

```
FPrecomputedLightVolume::InterpolateIncidentRadianceBlock::__anone1e7d0b00502(const FVolumeLightingSample& VolumeSample)
```

Лямбда AST · строки 445–447

```
444 Захват лямбды — [&]
446 Вызывает PotentiallyIntersectingSamples.Add(&VolumeSample)
```

<a id="sym-1346937"></a>

## FPrecomputedLightVolume::DebugDrawSamples

Source/Runtime/Engine/Private/PrecomputedLightVolume.cpp, строка 501 · function

```
void FPrecomputedLightVolume::DebugDrawSamples(FPrimitiveDrawInterface * PDI,bool bDrawDirectionalShadowing) const
```

AST · строки 501–512

```
503 Вызывает OctreeForRendering->FindAllElements([bDrawDirectionalShadowing, PDI, this](const FVolumeLightingSample& VolumeSample) { const FLinearColor AverageColor = bDrawDirectionalShadowing ? FLinearColor(VolumeSample.DirectionalLightShadowing, VolumeSample.DirectionalLightShadowing, VolumeSample.DirectionalLightShadowing) : VolumeSample.Lighting.CalcIntegral() / (FSHVector2::ConstantBasisIntegral * UE_PI); FVector SamplePosition = (FVector)VolumeSample.Position + WorldOriginOffset; //relocate from volume to world space PDI->DrawPoint(SamplePosition, AverageColor, 10, SDPG_World); })
```

<a id="sym-1346938"></a>

## FPrecomputedLightVolume::DebugDrawSamples::__anone1e7d0b00602

Source/Runtime/Engine/Private/PrecomputedLightVolume.cpp, строка 504 · function

```
FPrecomputedLightVolume::DebugDrawSamples::__anone1e7d0b00602(const FVolumeLightingSample& VolumeSample)
```

Лямбда AST · строки 504–511

```
503 Захват лямбды — [bDrawDirectionalShadowing, PDI, this]
505 Объявляет — const FLinearColor AverageColor = bDrawDirectionalShadowing ? FLinearColor(VolumeSample.DirectionalLightShadowing, VolumeSample.DirectionalLightShadowing, VolumeSample.DirectionalLightShadowing) : VolumeSample.Lighting.CalcIntegral() / (FSHVector2::ConstantBasisIntegral * UE_PI);
509 Объявляет — FVector SamplePosition = (FVector)VolumeSample.Position + WorldOriginOffset;
510 Вызывает PDI->DrawPoint(SamplePosition, AverageColor, 10, SDPG_World)
```

<a id="sym-1346939"></a>

## FPrecomputedLightVolume::IntersectBounds

Source/Runtime/Engine/Private/PrecomputedLightVolume.cpp, строка 514 · function

```
bool FPrecomputedLightVolume::IntersectBounds(const FBoxSphereBounds & InBounds) const
```

AST · строки 514–523

```
516 Если (OctreeForRendering)
518   Объявляет — FBox VolumeBounds = OctreeForRendering->GetRootBounds().GetBox();
519   Возвращает InBounds.GetBox().Intersect(VolumeBounds)
522 Возвращает false
```

<a id="sym-1346940"></a>

## FPrecomputedLightVolume::ApplyWorldOffset

Source/Runtime/Engine/Private/PrecomputedLightVolume.cpp, строка 525 · function

```
void FPrecomputedLightVolume::ApplyWorldOffset(const FVector & InOffset)
```

AST · строки 525–528

```
527 Обновляет WorldOriginOffset операцией += с InOffset
```

<a id="sym-1346941"></a>

## APrecomputedVisibilityVolume::APrecomputedVisibilityVolume

Source/Runtime/Engine/Private/PrecomputedVisibilityVolume.cpp, строка 10 · function

```
APrecomputedVisibilityVolume::APrecomputedVisibilityVolume(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–20

```
11 Инициализирует — : Super(ObjectInitializer)
13 Вызывает GetBrushComponent()->SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
14 Записывает в bColored значение true
15 Записывает в BrushColor.R значение 25
16 Записывает в BrushColor.G значение 255
17 Записывает в BrushColor.B значение 25
18 Записывает в BrushColor.A значение 255
```

<a id="sym-1346942"></a>

## APrecomputedVisibilityOverrideVolume::APrecomputedVisibilityOverrideVolume

Source/Runtime/Engine/Private/PrecomputedVisiblityOverrideVolume.cpp, строка 9 · function

```
APrecomputedVisibilityOverrideVolume::APrecomputedVisibilityOverrideVolume(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–20

```
10 Инициализирует — : Super(ObjectInitializer)
12 Вызывает GetBrushComponent()->SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
14 Записывает в bColored значение true
15 Записывает в BrushColor.R значение 25
16 Записывает в BrushColor.G значение 120
17 Записывает в BrushColor.B значение 90
18 Записывает в BrushColor.A значение 255
```

<a id="sym-1346943"></a>

## FVolumetricLightmapDataLayer::CreateTexture

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmap.cpp, строка 27 · function

```
void FVolumetricLightmapDataLayer::CreateTexture(FRHICommandListBase & RHICmdList,FIntVector Dimensions)
```

AST · строки 27–36

```
29 Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create3D(TEXT("VolumetricLightmap"), Dimensions, Format) .SetFlags(ETextureCreateFlags::ShaderResource | ETextureCreateFlags::UAV) .SetInitActionBulkData(this) .SetClassName(VolumetricLightmapDataLayerName);
35 Записывает в Texture значение RHICmdList.CreateTexture(Desc)
```

<a id="sym-1346944"></a>

## FVolumetricLightmapDataLayer::CreateTargetTexture

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmap.cpp, строка 38 · function

```
void FVolumetricLightmapDataLayer::CreateTargetTexture(FRHICommandListBase & RHICmdList,FIntVector Dimensions)
```

AST · строки 38–46

```
40 Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create3D(TEXT("VolumetricLightmap"), Dimensions, Format) .SetFlags(ETextureCreateFlags::ShaderResource | ETextureCreateFlags::UAV) .SetClassName(VolumetricLightmapDataLayerName);
45 Записывает в Texture значение RHICmdList.CreateTexture(Desc)
```

<a id="sym-1346945"></a>

## FVolumetricLightmapDataLayer::CreateTexture

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmap.cpp, строка 48 · function

```
void FVolumetricLightmapDataLayer::CreateTexture(FIntVector Dimensions)
```

AST · строки 48–51

```
50 Вызывает CreateTexture(FRHICommandListImmediate::Get(), Dimensions)
```

<a id="sym-1346946"></a>

## FVolumetricLightmapDataLayer::CreateTargetTexture

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmap.cpp, строка 53 · function

```
void FVolumetricLightmapDataLayer::CreateTargetTexture(FIntVector Dimensions)
```

AST · строки 53–56

```
55 Вызывает CreateTargetTexture(FRHICommandListImmediate::Get(), Dimensions)
```

<a id="sym-1346947"></a>

## FVolumetricLightmapDataLayer::CreateUAV

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmap.cpp, строка 58 · function

```
void FVolumetricLightmapDataLayer::CreateUAV(FRHICommandListBase & RHICmdList)
```

AST · строки 58–63

```
60 Вызывает check(Texture)
62 Записывает в UAV значение RHICmdList.CreateUnorderedAccessView(Texture, FRHIViewDesc::CreateTextureUAV().SetDimensionFromTexture(Texture))
```

<a id="sym-1346948"></a>

## ConvertBGRA8ToRGBA8ForLayer

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmap.cpp, строка 67 · function

```
void ConvertBGRA8ToRGBA8ForLayer(FVolumetricLightmapDataLayer & Layer)
```

AST · строки 67–88

```
69 Если (Layer.Format == PF_B8G8R8A8)
71   Цикл — for (int32 PixelIndex = 0; PixelIndex < Layer.Data.Num() / GPixelFormats[PF_B8G8R8A8].BlockBytes; PixelIndex++)
73     Объявляет — FColor Color;
75     Записывает в Color.B значение Layer.Data[PixelIndex * 4 + 0]
76     Записывает в Color.G значение Layer.Data[PixelIndex * 4 + 1]
77     Записывает в Color.R значение Layer.Data[PixelIndex * 4 + 2]
78     Записывает в Color.A значение Layer.Data[PixelIndex * 4 + 3]
80     Записывает в Layer.Data[PixelIndex * 4 + 0] значение Color.R
81     Записывает в Layer.Data[PixelIndex * 4 + 1] значение Color.G
82     Записывает в Layer.Data[PixelIndex * 4 + 2] значение Color.B
83     Записывает в Layer.Data[PixelIndex * 4 + 3] значение Color.A
86   Записывает в Layer.Format значение PF_R8G8B8A8
```

<a id="sym-1346949"></a>

## operator <<

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmap.cpp, строка 90 · function

```
FArchive & operator <<(FArchive & Ar,FVolumetricLightmapDataLayer & Layer)
```

Границы Ctags · строки 90–116

```
92 Операция — Ar << Layer.Data
94 Если (Ar.IsLoading())
96   Записывает в Layer.DataSize значение Layer.Data.Num() * Layer.Data.GetTypeSize()
99 Объявляет — UEnum* PixelFormatEnum = UTexture::GetPixelFormatEnum();
101 Если (Ar.IsLoading())
103   Объявляет — FString PixelFormatString;
104   Операция — Ar << PixelFormatString
105   Записывает в Layer.Format значение (EPixelFormat)PixelFormatEnum->GetValueByName(*PixelFormatString)
107   Вызывает ConvertBGRA8ToRGBA8ForLayer(Layer)
109 Иначе
109   Если (Ar.IsSaving())
111     Объявляет — FString PixelFormatString = PixelFormatEnum->GetNameByValue(Layer.Format).GetPlainNameString();
112     Операция — Ar << PixelFormatString
115 Возвращает Ar
```

<a id="sym-1346950"></a>

## operator <<

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmap.cpp, строка 118 · function

```
FArchive & operator <<(FArchive & Ar,FPrecomputedVolumetricLightmapData & Volume)
```

Границы Ctags · строки 118–167

```
120 Вызывает Ar.UsingCustomVersion(FMobileObjectVersion::GUID)
121 Вызывает Ar.UsingCustomVersion(FRenderingObjectVersion::GUID)
122 Вызывает Ar.UsingCustomVersion(FUE5MainStreamObjectVersion::GUID)
124 Операция — Ar << Volume.Bounds
125 Операция — Ar << Volume.IndirectionTextureDimensions
126 Операция — Ar << Volume.IndirectionTexture
128 Операция — Ar << Volume.BrickSize
129 Операция — Ar << Volume.BrickDataDimensions
131 Операция — Ar << Volume.BrickData.AmbientVector
133 Цикл — for (int32 i = 0; i < UE_ARRAY_COUNT(Volume.BrickData.SHCoefficients); i++)
135   Операция — Ar << Volume.BrickData.SHCoefficients[i]
138 Операция — Ar << Volume.BrickData.SkyBentNormal
139 Операция — Ar << Volume.BrickData.DirectionalLightShadowing
141 Если (Ar.CustomVer(FMobileObjectVersion::GUID) >= FMobileObjectVersion::LQVolumetricLightmapLayers)
143   Если (Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) < FUE5MainStreamObjectVersion::MobileStationaryLocalLights && Ar.IsLoading())
146     Объявляет — FVolumetricLightmapDataLayer Dummy;
147     Операция — Ar << Dummy
148     Операция — Ar << Dummy
152 Если (Ar.CustomVer(FRenderingObjectVersion::GUID) >= FRenderingObjectVersion::VolumetricLightmapStreaming)
154   Операция — Ar << Volume.SubLevelBrickPositions
155   Операция — Ar << Volume.IndirectionTextureOriginalValues
158 Если (Ar.IsLoading())
160   Записывает в Volume.bTransient значение false
162   Объявляет — const SIZE_T VolumeBytes = Volume.GetAllocatedBytes();
163   Вызывает INC_DWORD_STAT_BY(STAT_VolumetricLightmapBuildData, VolumeBytes)
166 Возвращает Ar
```

<a id="sym-1346951"></a>

## operator <<

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmap.cpp, строка 169 · function

```
FArchive & operator <<(FArchive & Ar,FPrecomputedVolumetricLightmapData * & Volume)
```

Границы Ctags · строки 169–186

```
171 Объявляет — bool bValid = Volume != NULL;
173 Операция — Ar << bValid
175 Если (bValid)
177   Если (Ar.IsLoading())
179     Записывает в Volume значение new FPrecomputedVolumetricLightmapData()
182   Операция — Ar << (*Volume)
185 Возвращает Ar
```

<a id="sym-1346952"></a>

## FVolumetricLightmapBrickData::GetMinimumVoxelSize

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmap.cpp, строка 188 · function

```
int32 FVolumetricLightmapBrickData::GetMinimumVoxelSize() const
```

AST · строки 188–203

```
190 Вызывает check(AmbientVector.Format != PF_Unknown)
191 Объявляет — int32 VoxelSize = GPixelFormats[AmbientVector.Format].BlockBytes;
193 Цикл — for (int32 i = 0; i < UE_ARRAY_COUNT(SHCoefficients); i++)
195   Обновляет VoxelSize операцией += с GPixelFormats[SHCoefficients[i].Format].BlockBytes
200 Обновляет VoxelSize операцией += с GPixelFormats[DirectionalLightShadowing.Format].BlockBytes
202 Возвращает VoxelSize
```

<a id="sym-1346953"></a>

## FPrecomputedVolumetricLightmapData::FPrecomputedVolumetricLightmapData

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmap.cpp, строка 205 · function

```
FPrecomputedVolumetricLightmapData::FPrecomputedVolumetricLightmapData()
```

AST · строки 205–212

```
206 Инициализирует — : Bounds(EForceInit::ForceInitToZero) , bTransient(true) , IndirectionTextureDimensions(EForceInit::ForceInitToZero) , BrickSize(0) , BrickDataDimensions(EForceInit::ForceInitToZero) , BrickDataBaseOffsetInAtlas(0)
212 Пустое тело функции.
```

<a id="sym-1346954"></a>

## FPrecomputedVolumetricLightmapData::~FPrecomputedVolumetricLightmapData

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmap.cpp, строка 214 · function

```
FPrecomputedVolumetricLightmapData::~FPrecomputedVolumetricLightmapData()
```

AST · строки 214–221

```
216 Если (!bTransient)
218   Объявляет — const SIZE_T VolumeBytes = GetAllocatedBytes();
219   Вызывает DEC_DWORD_STAT_BY(STAT_VolumetricLightmapBuildData, VolumeBytes)
```

<a id="sym-1346955"></a>

## FPrecomputedVolumetricLightmapData::InitializeOnImport

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmap.cpp, строка 224 · function

```
void FPrecomputedVolumetricLightmapData::InitializeOnImport(const FBox & NewBounds,int32 InBrickSize)
```

AST · строки 224–228

```
226 Записывает в Bounds значение NewBounds
227 Записывает в BrickSize значение InBrickSize
```

<a id="sym-1346956"></a>

## FPrecomputedVolumetricLightmapData::FinalizeImport

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmap.cpp, строка 230 · function

```
void FPrecomputedVolumetricLightmapData::FinalizeImport()
```

AST · строки 230–235

```
232 Записывает в bTransient значение false
233 Объявляет — const SIZE_T VolumeBytes = GetAllocatedBytes();
234 Вызывает INC_DWORD_STAT_BY(STAT_VolumetricLightmapBuildData, VolumeBytes)
```

<a id="sym-1346957"></a>

## FPrecomputedVolumetricLightmapData::InitRHI

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmap.cpp, строка 237 · function

```
void FPrecomputedVolumetricLightmapData::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 237–268

```
239 Если (GetFeatureLevel() >= ERHIFeatureLevel::SM5)
241   Если (IndirectionTextureDimensions.GetMax() > 0)
243     Вызывает IndirectionTexture.CreateTexture(RHICmdList, IndirectionTextureDimensions)
246   Если (BrickDataDimensions.GetMax() > 0)
248     Вызывает BrickData.AmbientVector.CreateTexture(RHICmdList, BrickDataDimensions)
250     Цикл — for (int32 i = 0; i < UE_ARRAY_COUNT(BrickData.SHCoefficients); i++)
252       Вызывает BrickData.SHCoefficients[i].CreateTexture(RHICmdList, BrickDataDimensions)
255     Если (BrickData.SkyBentNormal.Data.Num() > 0)
257       Вызывает BrickData.SkyBentNormal.CreateTexture(RHICmdList, BrickDataDimensions)
260     Вызывает BrickData.DirectionalLightShadowing.CreateTexture(RHICmdList, BrickDataDimensions)
263   Вызывает GVolumetricLightmapBrickAtlas.Insert(RHICmdList.GetAsImmediate(), INT_MAX, this)
266   Вызывает BrickData.ReleaseRHI()
```

<a id="sym-1346958"></a>

## FPrecomputedVolumetricLightmapData::InitRHIForSubLevelResources

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmap.cpp, строка 270 · function

```
void FPrecomputedVolumetricLightmapData::InitRHIForSubLevelResources(FRHICommandListBase & RHICmdList)
```

AST · строки 270–307

```
272 Если (SubLevelBrickPositions.Num() > 0)
274   Вызывает SubLevelBrickPositions.SetAllowCPUAccess(true)
275   Вызывает IndirectionTextureOriginalValues.SetAllowCPUAccess(true)
278   Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex(TEXT("SubLevelBrickPositionsBuffer"), SubLevelBrickPositions.Num() * SubLevelBrickPositions.GetTypeSize()) .AddUsage(BUF_Static | BUF_ShaderResource) .SetInitActionResourceArray(&SubLevelBrickPositions) .DetermineInitialState();
284   Записывает в SubLevelBrickPositionsBuffer значение RHICmdList.CreateBuffer(CreateDesc)
285   Записывает в SubLevelBrickPositionsSRV значение RHICmdList.CreateShaderResourceView( SubLevelBrickPositionsBuffer, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R32_UINT))
293   Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex(TEXT("IndirectionTextureOriginalValuesBuffer"), IndirectionTextureOriginalValues.Num() * IndirectionTextureOriginalValues.GetTypeSize()) .AddUsage(BUF_Static | BUF_ShaderResource) .SetInitActionResourceArray(&IndirectionTextureOriginalValues) .DetermineInitialState();
299   Записывает в IndirectionTextureOriginalValuesBuffer значение RHICmdList.CreateBuffer(CreateDesc)
300   Записывает в IndirectionTextureOriginalValuesSRV значение RHICmdList.CreateShaderResourceView( IndirectionTextureOriginalValuesBuffer, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R8G8B8A8_UINT))
```

<a id="sym-1346959"></a>

## FPrecomputedVolumetricLightmapData::InitRHIForSubLevelResources

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmap.cpp, строка 309 · function

```
void FPrecomputedVolumetricLightmapData::InitRHIForSubLevelResources()
```

AST · строки 309–312

```
311 Вызывает InitRHIForSubLevelResources(FRHICommandListImmediate::Get())
```

<a id="sym-1346960"></a>

## FPrecomputedVolumetricLightmapData::ReleaseRHI

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmap.cpp, строка 314 · function

```
void FPrecomputedVolumetricLightmapData::ReleaseRHI()
```

AST · строки 314–326

```
316 Если (GetFeatureLevel() >= ERHIFeatureLevel::SM5)
318   Вызывает GVolumetricLightmapBrickAtlas.Remove(FRHICommandListImmediate::Get(), this)
321   Вызывает IndirectionTexture.Texture.SafeRelease()
322   Вызывает IndirectionTexture.UAV.SafeRelease()
323   Вызывает BrickData.ReleaseRHI()
```

<a id="sym-1346961"></a>

## FPrecomputedVolumetricLightmapData::ReleaseRHIForSubLevelResources

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmap.cpp, строка 328 · function

```
void FPrecomputedVolumetricLightmapData::ReleaseRHIForSubLevelResources()
```

AST · строки 328–337

```
331 Вызывает SubLevelBrickPositionsBuffer.SafeRelease()
332 Вызывает SubLevelBrickPositionsSRV.SafeRelease()
334 Вызывает IndirectionTextureOriginalValuesBuffer.SafeRelease()
335 Вызывает IndirectionTextureOriginalValuesSRV.SafeRelease()
```

<a id="sym-1346962"></a>

## FPrecomputedVolumetricLightmapData::HandleDataMovementInAtlas

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmap.cpp, строка 339 · function

```
void FPrecomputedVolumetricLightmapData::HandleDataMovementInAtlas(FRHIComputeCommandList & RHICmdList,int32 OldOffset,int32 NewOffset)
```

AST · строки 339–410

```
341 Записывает в BrickDataBaseOffsetInAtlas значение NewOffset
343 Если (IndirectionTextureDimensions.GetMax() > 0)
345   Объявляет — const int32 PaddedBrickSize = BrickSize + 1;
346   Объявляет — int32 NumBricks = BrickDataDimensions.X * BrickDataDimensions.Y * BrickDataDimensions.Z / (PaddedBrickSize * PaddedBrickSize * PaddedBrickSize);
348   Перебор — for (FPrecomputedVolumetricLightmapData* SceneData : SceneDataAdded)
350     Если (SceneData->IndirectionTexture.Texture.IsValid())
352       Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(GetFeatureLevel());
354       Объявляет — TShaderMapRef<FMoveWholeIndirectionTextureCS> ComputeShader(GlobalShaderMap);
356       Объявляет — FVolumetricLightmapDataLayer NewIndirectionTexture = SceneData->IndirectionTexture;
357       Вызывает NewIndirectionTexture.CreateTargetTexture(RHICmdList, IndirectionTextureDimensions)
358       Вызывает NewIndirectionTexture.CreateUAV(RHICmdList)
360       Объявляет — FMoveWholeIndirectionTextureCS::FParameters Parameters;
361       Записывает в Parameters.NumBricks значение NumBricks
362       Записывает в Parameters.StartPosInOldVolume значение OldOffset
363       Записывает в Parameters.StartPosInNewVolume значение BrickDataBaseOffsetInAtlas
364       Записывает в Parameters.OldIndirectionTexture значение SceneData->IndirectionTexture.Texture
365       Записывает в Parameters.IndirectionTexture значение NewIndirectionTexture.UAV
367       Вызывает FComputeShaderUtils::Dispatch(RHICmdList, ComputeShader, Parameters, FIntVector( FMath::DivideAndRoundUp(IndirectionTextureDimensions.X, 4), FMath::DivideAndRoundUp(IndirectionTextureDimensions.Y, 4), FMath::DivideAndRoundUp(IndirectionTextureDimensions.Z, 4)) )
374       Записывает в SceneData->IndirectionTexture значение NewIndirectionTexture
376       Объявляет — FRHIUnorderedAccessView* UAV = NewIndirectionTexture.UAV;
377       Вызывает RHICmdList.Transition(FRHITransitionInfo(UAV, ERHIAccess::Unknown, ERHIAccess::SRVMask))
381 Иначе
383   Вызывает InitRHIForSubLevelResources(RHICmdList)
385   Перебор — for (FPrecomputedVolumetricLightmapData* SceneData : SceneDataAdded)
387     Если (SceneData->IndirectionTexture.Texture.IsValid())
389       Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(GetFeatureLevel());
391       Объявляет — TShaderMapRef<FPatchIndirectionTextureCS> ComputeShader(GlobalShaderMap);
393       Объявляет — int32 NumBricks = SubLevelBrickPositions.Num();
395       Объявляет — FPatchIndirectionTextureCS::FParameters Parameters;
396       Записывает в Parameters.NumBricks значение NumBricks
397       Записывает в Parameters.StartPosInNewVolume значение BrickDataBaseOffsetInAtlas
398       Записывает в Parameters.IndirectionTexture значение SceneData->IndirectionTexture.UAV
399       Записывает в Parameters.SubLevelBrickPositions значение SubLevelBrickPositionsSRV
401       Вызывает FComputeShaderUtils::Dispatch(RHICmdList, ComputeShader, Parameters, FIntVector(FMath::DivideAndRoundUp(NumBricks, 64), 1, 1))
403       Объявляет — FRHIUnorderedAccessView* UAV = SceneData->IndirectionTexture.UAV;
404       Вызывает RHICmdList.Transition(FRHITransitionInfo(UAV, ERHIAccess::Unknown, ERHIAccess::SRVMask))
408   Вызывает ReleaseRHIForSubLevelResources()
```

<a id="sym-1346963"></a>

## ComputeBrickLayoutPosition

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmap.cpp, строка 412 · function

```
FIntVector ComputeBrickLayoutPosition(int32 BrickLayoutAllocation,FIntVector BrickLayoutDimensions)
```

AST · строки 412–420

```
414 Объявляет — const FIntVector BrickPosition( BrickLayoutAllocation % BrickLayoutDimensions.X, (BrickLayoutAllocation / BrickLayoutDimensions.X) % BrickLayoutDimensions.Y, BrickLayoutAllocation / (BrickLayoutDimensions.X * BrickLayoutDimensions.Y));
419 Возвращает BrickPosition
```

<a id="sym-1346964"></a>

## FPrecomputedVolumetricLightmapData::AddToSceneData

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmap.cpp, строка 422 · function

```
void FPrecomputedVolumetricLightmapData::AddToSceneData(FRHICommandListImmediate & RHICmdList,FPrecomputedVolumetricLightmapData * SceneData)
```

AST · строки 422–585

```
424 Если (SceneDataAdded.Find(SceneData) != INDEX_NONE)
426   Завершает вызов без значения
429 Если (IndirectionTextureDimensions.GetMax() > 0)
431   Вызывает SceneDataAdded.Add(SceneData)
434   Записывает в SceneData->Bounds значение Bounds
435   Записывает в SceneData->BrickSize значение BrickSize
436   Записывает в SceneData->BrickDataDimensions значение BrickDataDimensions
438   Записывает в SceneData->IndirectionTexture.Format значение IndirectionTexture.Format
439   Записывает в SceneData->IndirectionTextureDimensions значение IndirectionTextureDimensions
441   Если (GetFeatureLevel() >= ERHIFeatureLevel::SM5)
444     Вызывает ensureMsgf(IsInitialized(), TEXT("FPrecomputedVolumetricLightmapData is being added to a scene data without initialization"))
446     Если (!IsInitialized())
448       Вызывает InitResource(RHICmdList)
451     Если (!IndirectionTexture.Texture)
453       Вызывает ensureMsgf(IsInitialized(), TEXT("FPrecomputedVolumetricLightmapData IndirectionTexture is still invalid after manual initialization, returning"))
454       Завершает вызов без значения
459     Объявляет — const int32 PaddedBrickSize = BrickSize + 1;
460     Объявляет — int32 NumBricks = BrickDataDimensions.X * BrickDataDimensions.Y * BrickDataDimensions.Z / (PaddedBrickSize * PaddedBrickSize * PaddedBrickSize);
462     Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(GetFeatureLevel());
464     Объявляет — TShaderMapRef<FMoveWholeIndirectionTextureCS> ComputeShader(GlobalShaderMap);
466     Объявляет — FVolumetricLightmapDataLayer NewIndirectionTexture = SceneData->IndirectionTexture;
467     Вызывает NewIndirectionTexture.CreateTargetTexture(RHICmdList, IndirectionTextureDimensions)
468     Вызывает NewIndirectionTexture.CreateUAV(RHICmdList)
470     Вызывает RHICmdList.Transition(FRHITransitionInfo(NewIndirectionTexture.UAV, ERHIAccess::Unknown, ERHIAccess::UAVCompute))
472     Объявляет — FMoveWholeIndirectionTextureCS::FParameters Parameters;
473     Записывает в Parameters.NumBricks значение NumBricks
474     Записывает в Parameters.StartPosInOldVolume значение 0
475     Записывает в Parameters.StartPosInNewVolume значение BrickDataBaseOffsetInAtlas
476     Записывает в Parameters.OldIndirectionTexture значение IndirectionTexture.Texture
477     Записывает в Parameters.IndirectionTexture значение NewIndirectionTexture.UAV
479     Вызывает FComputeShaderUtils::Dispatch(RHICmdList, ComputeShader, Parameters, FIntVector( FMath::DivideAndRoundUp(IndirectionTextureDimensions.X, 4), FMath::DivideAndRoundUp(IndirectionTextureDimensions.Y, 4), FMath::DivideAndRoundUp(IndirectionTextureDimensions.Z, 4)) )
486     Вызывает RHICmdList.Transition(FRHITransitionInfo(NewIndirectionTexture.UAV, ERHIAccess::UAVCompute, ERHIAccess::SRVMask))
488     Записывает в SceneData->IndirectionTexture значение NewIndirectionTexture
490     Если (!GIsEditor)
493       Записывает в IndirectionTexture значение SceneData->IndirectionTexture
496     Вызывает RHICmdList.Transition(FRHITransitionInfo(IndirectionTexture.Texture, ERHIAccess::Unknown, ERHIAccess::SRVMask))
497     Вызывает RHICmdList.Transition(FRHITransitionInfo(NewIndirectionTexture.UAV, ERHIAccess::Unknown, ERHIAccess::SRVMask))
499   Иначе
502     Записывает в SceneData->IndirectionTexture.Data значение IndirectionTexture.Data
503     Вызывает SceneData->CPUSubLevelIndirectionTable.Empty()
504     Вызывает SceneData->CPUSubLevelIndirectionTable.AddZeroed(IndirectionTextureDimensions.X * IndirectionTextureDimensions.Y * IndirectionTextureDimensions.Z)
505     Вызывает SceneData->CPUSubLevelBrickDataList.Empty()
506     Вызывает SceneData->CPUSubLevelBrickDataList.Add(this)
509 Иначе
511   Если (GetFeatureLevel() >= ERHIFeatureLevel::SM5)
514     Если (SceneData->IndirectionTexture.Texture.IsValid())
516       Вызывает SceneDataAdded.Add(SceneData)
518       Вызывает InitRHIForSubLevelResources(RHICmdList)
520       Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(GetFeatureLevel());
522       Объявляет — TShaderMapRef<FPatchIndirectionTextureCS> ComputeShader(GlobalShaderMap);
524       Объявляет — int32 NumBricks = SubLevelBrickPositions.Num();
526       Объявляет — FPatchIndirectionTextureCS::FParameters Parameters;
527       Записывает в Parameters.NumBricks значение NumBricks
528       Записывает в Parameters.StartPosInNewVolume значение BrickDataBaseOffsetInAtlas
529       Записывает в Parameters.IndirectionTexture значение SceneData->IndirectionTexture.UAV
530       Записывает в Parameters.SubLevelBrickPositions значение SubLevelBrickPositionsSRV
532       Вызывает RHICmdList.Transition(FRHITransitionInfo(SceneData->IndirectionTexture.UAV, ERHIAccess::Unknown, ERHIAccess::UAVCompute))
534       Вызывает FComputeShaderUtils::Dispatch(RHICmdList, ComputeShader, Parameters, FIntVector(FMath::DivideAndRoundUp(NumBricks, 64), 1, 1))
536       Вызывает RHICmdList.Transition(FRHITransitionInfo(SceneData->IndirectionTexture.UAV, ERHIAccess::UAVCompute, ERHIAccess::SRVMask))
538       Вызывает ReleaseRHIForSubLevelResources()
541   Иначе
544     Если (SceneData->IndirectionTexture.Data.Num() > 0)
546       Вызывает SceneDataAdded.Add(SceneData)
548       Объявляет — int32 IndexInCPUSubLevelBrickDataList = SceneData->CPUSubLevelBrickDataList.Find(nullptr);
549       Если (IndexInCPUSubLevelBrickDataList == INDEX_NONE)
551         Записывает в IndexInCPUSubLevelBrickDataList значение SceneData->CPUSubLevelBrickDataList.Add(nullptr)
553       Вызывает check(IndexInCPUSubLevelBrickDataList < UINT8_MAX)
554       Объявляет — uint8 Value = (uint8)IndexInCPUSubLevelBrickDataList;
555       Записывает в SceneData->CPUSubLevelBrickDataList[IndexInCPUSubLevelBrickDataList] значение this
557       Объявляет — const int32 PaddedBrickSize = BrickSize + 1;
558       Объявляет — const FIntVector BrickLayoutDimensions = BrickDataDimensions / PaddedBrickSize;
560       Цикл — for (int32 BrickIndex = 0; BrickIndex < SubLevelBrickPositions.Num(); BrickIndex++)
562         Объявляет — const FIntVector BrickLayoutPosition = ComputeBrickLayoutPosition(BrickIndex, BrickLayoutDimensions);
564         Объявляет — const FIntVector IndirectionDestDataCoordinate = SubLevelBrickPositions[BrickIndex];
565         Объявляет — const int32 IndirectionDestDataIndex = ((IndirectionDestDataCoordinate.Z * SceneData->IndirectionTextureDimensions.Y) + IndirectionDestDataCoordinate.Y) * SceneData->IndirectionTextureDimensions.X + IndirectionDestDataCoordinate.X;
570         Объявляет — const int32 IndirectionTextureDataStride = GPixelFormats[SceneData->IndirectionTexture.Format].BlockBytes;
571         Объявляет — uint8* IndirectionVoxelPtr = (uint8*)&SceneData->IndirectionTexture.Data[IndirectionDestDataIndex * IndirectionTextureDataStride];
572         Записывает в *(IndirectionVoxelPtr + 0) значение BrickLayoutPosition.X
573         Записывает в *(IndirectionVoxelPtr + 1) значение BrickLayoutPosition.Y
574         Записывает в *(IndirectionVoxelPtr + 2) значение BrickLayoutPosition.Z
575         Записывает в *(IndirectionVoxelPtr + 3) значение 1
579         Записывает в SceneData->CPUSubLevelIndirectionTable[IndirectionDestDataIndex] значение Value
```

<a id="sym-1346965"></a>

## FPrecomputedVolumetricLightmapData::RemoveFromSceneData

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmap.cpp, строка 587 · function

```
void FPrecomputedVolumetricLightmapData::RemoveFromSceneData(FRHICommandListImmediate & RHICmdList,FPrecomputedVolumetricLightmapData * SceneData,int32 PersistentLevelBrickDataBaseOffset)
```

AST · строки 587–671

```
589 Если (SceneDataAdded.Find(SceneData) == INDEX_NONE)
591   Завершает вызов без значения
594 Вызывает SceneDataAdded.Remove(SceneData)
596 Если (IndirectionTextureDimensions.GetMax() > 0)
600 Иначе
602   Если (GetFeatureLevel() >= ERHIFeatureLevel::SM5)
604     Если (SceneData->IndirectionTexture.Texture.IsValid())
606       Вызывает SCOPED_DRAW_EVENT(RHICmdList, RemoveSubLevelBricksCS)
608       Вызывает InitRHIForSubLevelResources(RHICmdList)
610       Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(GetFeatureLevel());
612       Объявляет — TShaderMapRef<FRemoveSubLevelBricksCS> ComputeShader(GlobalShaderMap);
614       Объявляет — FRemoveSubLevelBricksCS::FParameters Parameters;
615       Записывает в Parameters.NumBricks значение SubLevelBrickPositions.Num()
616       Записывает в Parameters.IndirectionTexture значение SceneData->IndirectionTexture.UAV
617       Записывает в Parameters.SubLevelBrickPositions значение SubLevelBrickPositionsSRV
618       Записывает в Parameters.IndirectionTextureOriginalValues значение IndirectionTextureOriginalValuesSRV
619       Записывает в Parameters.PersistentLevelBrickDataBaseOffset значение PersistentLevelBrickDataBaseOffset
621       Вызывает RHICmdList.Transition(FRHITransitionInfo(SceneData->IndirectionTexture.UAV, ERHIAccess::Unknown, ERHIAccess::UAVCompute))
623       Вызывает FComputeShaderUtils::Dispatch(RHICmdList, ComputeShader, Parameters, FIntVector(FMath::DivideAndRoundUp(SubLevelBrickPositions.Num(), 64), 1, 1))
625       Вызывает RHICmdList.Transition(FRHITransitionInfo(SceneData->IndirectionTexture.UAV, ERHIAccess::UAVCompute, ERHIAccess::SRVMask))
627       Вызывает ReleaseRHIForSubLevelResources()
630   Иначе
633     Если (SceneData->IndirectionTexture.Data.Num() > 0)
635       Цикл — for (int32 Index = 0; Index < SceneData->CPUSubLevelBrickDataList.Num(); ++Index)
637         Если (SceneData->CPUSubLevelBrickDataList[Index] == this)
639           Записывает в SceneData->CPUSubLevelBrickDataList[Index] значение nullptr
641           Цикл — for (int32 BrickIndex = 0; BrickIndex < SubLevelBrickPositions.Num(); BrickIndex++)
643             Объявляет — const FColor OriginalValue = IndirectionTextureOriginalValues[BrickIndex];
645             Объявляет — const FIntVector IndirectionDestDataCoordinate = SubLevelBrickPositions[BrickIndex];
646             Объявляет — const int32 IndirectionDestDataIndex = ((IndirectionDestDataCoordinate.Z * SceneData->IndirectionTextureDimensions.Y) + IndirectionDestDataCoordinate.Y) * SceneData->IndirectionTextureDimensions.X + IndirectionDestDataCoordinate.X;
651             Объявляет — const int32 IndirectionTextureDataStride = GPixelFormats[SceneData->IndirectionTexture.Format].BlockBytes;
652             Объявляет — uint8* IndirectionVoxelPtr = (uint8*)&SceneData->IndirectionTexture.Data[IndirectionDestDataIndex * IndirectionTextureDataStride];
653             Записывает в *(IndirectionVoxelPtr + 0) значение OriginalValue.R
654             Записывает в *(IndirectionVoxelPtr + 1) значение OriginalValue.G
655             Записывает в *(IndirectionVoxelPtr + 2) значение OriginalValue.B
656             Записывает в *(IndirectionVoxelPtr + 3) значение OriginalValue.A
660             Записывает в SceneData->CPUSubLevelIndirectionTable[IndirectionDestDataIndex] значение 0
665           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1346966"></a>

## FPrecomputedVolumetricLightmapData::GetAllocatedBytes

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmap.cpp, строка 673 · function

```
SIZE_T FPrecomputedVolumetricLightmapData::GetAllocatedBytes() const
```

AST · строки 673–680

```
675 Возвращает IndirectionTexture.DataSize + BrickData.GetAllocatedBytes() + SubLevelBrickPositions.Num() * SubLevelBrickPositions.GetTypeSize() + IndirectionTextureOriginalValues.Num() * IndirectionTextureOriginalValues.GetTypeSize()
```

<a id="sym-1346967"></a>

## FPrecomputedVolumetricLightmap::FPrecomputedVolumetricLightmap

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmap.cpp, строка 683 · function

```
FPrecomputedVolumetricLightmap::FPrecomputedVolumetricLightmap()
```

AST · строки 683–687

```
683 Инициализирует — : Data(NULL), bAddedToScene(false), WorldOriginOffset(ForceInitToZero)
687 Пустое тело функции.
```

<a id="sym-1346968"></a>

## FPrecomputedVolumetricLightmap::~FPrecomputedVolumetricLightmap

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmap.cpp, строка 689 · function

```
FPrecomputedVolumetricLightmap::~FPrecomputedVolumetricLightmap()
```

AST · строки 689–691

```
690 Пустое тело функции.
```

<a id="sym-1346969"></a>

## FPrecomputedVolumetricLightmap::AddToScene

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmap.cpp, строка 693 · function

```
void FPrecomputedVolumetricLightmap::AddToScene(FSceneInterface * Scene,UMapBuildDataRegistry * Registry,FGuid LevelBuildDataId,bool bIsPersistentLevel)
```

AST · строки 693–711

```
695 Если (!IsStaticLightingAllowed())
697   Завершает вызов без значения
700 Объявляет — FPrecomputedVolumetricLightmapData* NewData = NULL;
702 Если (Registry)
704   Записывает в NewData значение Registry->GetLevelPrecomputedVolumetricLightmapBuildData(LevelBuildDataId)
707 Если (NewData && Scene)
709   Вызывает AddToScene(Scene, Registry, NewData, bIsPersistentLevel)
```

<a id="sym-1346970"></a>

## FPrecomputedVolumetricLightmap::AddToScene

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmap.cpp, строка 713 · function

```
void FPrecomputedVolumetricLightmap::AddToScene(FSceneInterface * Scene,UMapBuildDataRegistry * Registry,FPrecomputedVolumetricLightmapData * NewData,bool bIsPersistentLevel)
```

AST · строки 713–742

```
715 Если (!IsStaticLightingAllowed())
717   Завершает вызов без значения
721 Если (GShaderCompilingManager)
723   Вызывает GShaderCompilingManager->ProcessAsyncResults(true, true)
726 Вызывает check(!bAddedToScene)
728 Если (NewData && Scene)
730   Записывает в bAddedToScene значение true
731   Записывает в SourceRegistry значение Registry
733   Объявляет — FPrecomputedVolumetricLightmap* Volume = this;
735   Вызывает ENQUEUE_RENDER_COMMAND(SetVolumeDataCommand) ([Volume, NewData, Scene] (FRHICommandListBase& RHICmdList) { Volume->SetData(RHICmdList, NewData, Scene); })
740   Вызывает Scene->AddPrecomputedVolumetricLightmap(this, bIsPersistentLevel)
```

<a id="sym-1346971"></a>

## FPrecomputedVolumetricLightmap::AddToScene::__anon26083a400102

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmap.cpp, строка 737 · function

```
FPrecomputedVolumetricLightmap::AddToScene::__anon26083a400102(FRHICommandListBase& RHICmdList)
```

Лямбда AST · строки 737–739

```
736 Захват лямбды — [Volume, NewData, Scene]
738 Вызывает Volume->SetData(RHICmdList, NewData, Scene)
```

<a id="sym-1346972"></a>

## FPrecomputedVolumetricLightmap::RemoveFromScene

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmap.cpp, строка 744 · function

```
void FPrecomputedVolumetricLightmap::RemoveFromScene(FSceneInterface * Scene)
```

AST · строки 744–775

```
746 Если (!IsStaticLightingAllowed())
748   Завершает вызов без значения
751 Если (bAddedToScene)
753   Записывает в bAddedToScene значение false
756   Вызывает ensureMsgf( SourceRegistry.IsValid() // either SourceRegistry is valid || Scene == nullptr // or there is no scene || !Scene->GetWorld() || !IsValidChecked(Scene->GetWorld()) || Scene->GetWorld()->IsUnreachable() // or the world we're in is going away (usually during shutdown) , TEXT("UMapBuildDataRegistry is garbage collected before an FPrecomputedVolumetricLightmap is removed from the scene. Is there a missing ReleaseRenderingResources() call?"))
763   Если (SourceRegistry.IsValid())
765     Записывает в SourceRegistry значение nullptr
767     Если (Scene)
769       Вызывает Scene->RemovePrecomputedVolumetricLightmap(this)
774 Записывает в WorldOriginOffset значение FVector::ZeroVector
```

<a id="sym-1346973"></a>

## FPrecomputedVolumetricLightmap::SetData

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmap.cpp, строка 777 · function

```
void FPrecomputedVolumetricLightmap::SetData(FRHICommandListBase & RHICmdList,FPrecomputedVolumetricLightmapData * NewData,FSceneInterface * Scene)
```

AST · строки 777–792

```
779 Записывает в Data значение NewData
781 Если (Data)
783   Вызывает Data->SetFeatureLevel(Scene->GetFeatureLevel())
784   Записывает в Data->IndirectionTexture.bNeedsCPUAccess значение GIsEditor
785   Вызывает Data->BrickData.SetNeedsCPUAccess(GIsEditor)
787   Если (Scene->GetFeatureLevel() >= ERHIFeatureLevel::SM5)
789     Вызывает Data->InitResource(RHICmdList)
```

<a id="sym-1346974"></a>

## FPrecomputedVolumetricLightmap::ApplyWorldOffset

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmap.cpp, строка 794 · function

```
void FPrecomputedVolumetricLightmap::ApplyWorldOffset(const FVector & InOffset)
```

AST · строки 794–797

```
796 Обновляет WorldOriginOffset операцией += с InOffset
```

<a id="sym-1346975"></a>

## ComputeIndirectionCoordinate

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmap.cpp, строка 799 · function

```
FVector ComputeIndirectionCoordinate(FVector LookupPosition,const FBox & VolumeBounds,FIntVector IndirectionTextureDimensions)
```

AST · строки 799–811

```
801 Объявляет — const FVector InvVolumeSize = FVector(1.0f) / VolumeBounds.GetSize();
802 Объявляет — const FVector VolumeWorldToUVScale = InvVolumeSize;
803 Объявляет — const FVector VolumeWorldToUVAdd = -VolumeBounds.Min * InvVolumeSize;
805 Объявляет — FVector IndirectionDataSourceCoordinate = (LookupPosition * VolumeWorldToUVScale + VolumeWorldToUVAdd) * FVector(IndirectionTextureDimensions);
806 Записывает в IndirectionDataSourceCoordinate.X значение FMath::Clamp<float>(IndirectionDataSourceCoordinate.X, 0.0f, IndirectionTextureDimensions.X - .01f)
807 Записывает в IndirectionDataSourceCoordinate.Y значение FMath::Clamp<float>(IndirectionDataSourceCoordinate.Y, 0.0f, IndirectionTextureDimensions.Y - .01f)
808 Записывает в IndirectionDataSourceCoordinate.Z значение FMath::Clamp<float>(IndirectionDataSourceCoordinate.Z, 0.0f, IndirectionTextureDimensions.Z - .01f)
810 Возвращает IndirectionDataSourceCoordinate
```

<a id="sym-1346976"></a>

## SampleIndirectionTexture

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmap.cpp, строка 813 · function

```
void SampleIndirectionTexture(FVector IndirectionDataSourceCoordinate,FIntVector IndirectionTextureDimensions,const uint8 * IndirectionTextureData,FIntVector & OutIndirectionBrickOffset,int32 & OutIndirectionBrickSize)
```

AST · строки 813–830

```
820 Объявляет — FIntVector IndirectionDataCoordinateInt(IndirectionDataSourceCoordinate);
822 Записывает в IndirectionDataCoordinateInt.X значение FMath::Clamp<int32>(IndirectionDataCoordinateInt.X, 0, IndirectionTextureDimensions.X - 1)
823 Записывает в IndirectionDataCoordinateInt.Y значение FMath::Clamp<int32>(IndirectionDataCoordinateInt.Y, 0, IndirectionTextureDimensions.Y - 1)
824 Записывает в IndirectionDataCoordinateInt.Z значение FMath::Clamp<int32>(IndirectionDataCoordinateInt.Z, 0, IndirectionTextureDimensions.Z - 1)
826 Объявляет — const int32 IndirectionDataIndex = ((IndirectionDataCoordinateInt.Z * IndirectionTextureDimensions.Y) + IndirectionDataCoordinateInt.Y) * IndirectionTextureDimensions.X + IndirectionDataCoordinateInt.X;
827 Объявляет — const uint8* IndirectionVoxelPtr = (const uint8*)&IndirectionTextureData[IndirectionDataIndex * sizeof(uint8) * 4];
828 Записывает в OutIndirectionBrickOffset значение FIntVector(*(IndirectionVoxelPtr + 0), *(IndirectionVoxelPtr + 1), *(IndirectionVoxelPtr + 2))
829 Записывает в OutIndirectionBrickSize значение *(IndirectionVoxelPtr + 3)
```

<a id="sym-1346977"></a>

## SampleIndirectionTextureWithSubLevel

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmap.cpp, строка 832 · function

```
void SampleIndirectionTextureWithSubLevel(FVector IndirectionDataSourceCoordinate,FIntVector IndirectionTextureDimensions,const uint8 * IndirectionTextureData,const TArray<uint8> & CPUSubLevelIndirectionTable,FIntVector & OutIndirectionBrickOffset,int32 & OutIndirectionBrickSize,int32 & OutSubLevelIndex)
```

AST · строки 832–852

```
841 Вызывает SampleIndirectionTexture(IndirectionDataSourceCoordinate, IndirectionTextureDimensions, IndirectionTextureData, OutIndirectionBrickOffset, OutIndirectionBrickSize)
843 Объявляет — FIntVector IndirectionDataCoordinateInt(IndirectionDataSourceCoordinate);
845 Записывает в IndirectionDataCoordinateInt.X значение FMath::Clamp<int32>(IndirectionDataCoordinateInt.X, 0, IndirectionTextureDimensions.X - 1)
846 Записывает в IndirectionDataCoordinateInt.Y значение FMath::Clamp<int32>(IndirectionDataCoordinateInt.Y, 0, IndirectionTextureDimensions.Y - 1)
847 Записывает в IndirectionDataCoordinateInt.Z значение FMath::Clamp<int32>(IndirectionDataCoordinateInt.Z, 0, IndirectionTextureDimensions.Z - 1)
849 Объявляет — const int32 IndirectionDataIndex = ((IndirectionDataCoordinateInt.Z * IndirectionTextureDimensions.Y) + IndirectionDataCoordinateInt.Y) * IndirectionTextureDimensions.X + IndirectionDataCoordinateInt.X;
851 Записывает в OutSubLevelIndex значение CPUSubLevelIndirectionTable[IndirectionDataIndex]
```

<a id="sym-1346978"></a>

## ComputeBrickTextureCoordinate

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmap.cpp, строка 854 · function

```
FVector ComputeBrickTextureCoordinate(FVector IndirectionDataSourceCoordinate,FIntVector IndirectionBrickOffset,int32 IndirectionBrickSize,int32 BrickSize)
```

AST · строки 854–865

```
860 Объявляет — FVector IndirectionDataSourceCoordinateInBricks = IndirectionDataSourceCoordinate / IndirectionBrickSize;
861 Объявляет — FVector FractionalIndirectionDataCoordinate(FMath::Frac(IndirectionDataSourceCoordinateInBricks.X), FMath::Frac(IndirectionDataSourceCoordinateInBricks.Y), FMath::Frac(IndirectionDataSourceCoordinateInBricks.Z));
862 Объявляет — int32 PaddedBrickSize = BrickSize + 1;
863 Объявляет — FVector BrickTextureCoordinate = FVector(IndirectionBrickOffset * PaddedBrickSize) + FractionalIndirectionDataCoordinate * BrickSize;
864 Возвращает BrickTextureCoordinate
```

<a id="sym-1346979"></a>

## FRemoveSubLevelBricksCS::ShouldCompilePermutation

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmap.cpp, строка 867 · function

```
bool FRemoveSubLevelBricksCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 867–870

```
869 Возвращает IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5) && IsStaticLightingAllowed()
```

<a id="sym-1346980"></a>

## FCopyResidentBricksCS::ShouldCompilePermutation

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmap.cpp, строка 872 · function

```
bool FCopyResidentBricksCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 872–875

```
874 Возвращает IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5) && IsStaticLightingAllowed()
```

<a id="sym-1346981"></a>

## FCopyResidentBrickSHCoefficientsCS::ShouldCompilePermutation

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmap.cpp, строка 877 · function

```
bool FCopyResidentBrickSHCoefficientsCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 877–880

```
879 Возвращает IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5) && IsStaticLightingAllowed()
```

<a id="sym-1346982"></a>

## FPatchIndirectionTextureCS::ShouldCompilePermutation

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmap.cpp, строка 882 · function

```
bool FPatchIndirectionTextureCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 882–885

```
884 Возвращает IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5) && IsStaticLightingAllowed()
```

<a id="sym-1346983"></a>

## FMoveWholeIndirectionTextureCS::ShouldCompilePermutation

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmap.cpp, строка 887 · function

```
bool FMoveWholeIndirectionTextureCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 887–890

```
889 Возвращает IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5) && IsStaticLightingAllowed()
```

<a id="sym-1346984"></a>

## FVolumetricLightmapBrickAtlas::FVolumetricLightmapBrickAtlas

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmap.cpp, строка 898 · function

```
FVolumetricLightmapBrickAtlas::FVolumetricLightmapBrickAtlas()
```

AST · строки 898–902

```
899 Инициализирует — : bInitialized(false) , PaddedBrickSize(5)
901 Пустое тело функции.
```

<a id="sym-1346985"></a>

## CopyDataIntoAtlas

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmap.cpp, строка 905 · function

```
void CopyDataIntoAtlas(FRHICommandList & RHICmdList,ERHIFeatureLevel::Type FeatureLevel,int32 SrcOffset,int32 DestOffset,int32 NumBricks,const VolumetricLightmapBrickDataType & SrcData,FVolumetricLightmapBrickTextureSet DestTextureSet)
```

AST · строки 905–968

```
907 Объявляет — TArray<FRHITransitionInfo, SceneRenderingAllocator> Infos;
908 Вызывает Infos.Reserve(3 + UE_ARRAY_COUNT(SrcData.SHCoefficients))
909 Вызывает Infos.Emplace(DestTextureSet.AmbientVector.UAV, ERHIAccess::Unknown, ERHIAccess::UAVCompute)
910 Вызывает Infos.Emplace(DestTextureSet.SkyBentNormal.UAV, ERHIAccess::Unknown, ERHIAccess::UAVCompute)
911 Вызывает Infos.Emplace(DestTextureSet.DirectionalLightShadowing.UAV, ERHIAccess::Unknown, ERHIAccess::UAVCompute)
913 Цикл — for (int32 i = 0; i < UE_ARRAY_COUNT(SrcData.SHCoefficients); i++)
915   Вызывает Infos.Emplace(DestTextureSet.SHCoefficients[i].UAV, ERHIAccess::Unknown, ERHIAccess::UAVCompute)
917 Вызывает RHICmdList.Transition(Infos)
919 Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(FeatureLevel);
921 Цикл — for (int32 BatchOffset = 0; BatchOffset < NumBricks; BatchOffset += GRHIMaxDispatchThreadGroupsPerDimension.X)
924   Объявляет — FCopyResidentBricksCS::FPermutationDomain PermutationVector;
925   Вызывает PermutationVector.Set<FCopyResidentBricksCS::FHasSkyBentNormal>(SrcData.SkyBentNormal.Texture.IsValid())
927   Объявляет — TShaderMapRef<FCopyResidentBricksCS> ComputeShader(GlobalShaderMap, PermutationVector);
929   Объявляет — FCopyResidentBricksCS::FParameters Parameters;
931   Записывает в Parameters.StartPosInOldVolume значение BatchOffset + SrcOffset
932   Записывает в Parameters.StartPosInNewVolume значение BatchOffset + DestOffset
934   Записывает в Parameters.AmbientVector значение SrcData.AmbientVector.Texture
935   Записывает в Parameters.SkyBentNormal значение SrcData.SkyBentNormal.Texture
936   Записывает в Parameters.DirectionalLightShadowing значение SrcData.DirectionalLightShadowing.Texture
938   Записывает в Parameters.OutAmbientVector значение DestTextureSet.AmbientVector.UAV
939   Записывает в Parameters.OutSkyBentNormal значение DestTextureSet.SkyBentNormal.UAV
940   Записывает в Parameters.OutDirectionalLightShadowing значение DestTextureSet.DirectionalLightShadowing.UAV
942   Вызывает FComputeShaderUtils::Dispatch(RHICmdList, ComputeShader, Parameters, FIntVector(FMath::Min(NumBricks, GRHIMaxDispatchThreadGroupsPerDimension.X), 1, 1))
945   Цикл — for (int32 i = 0; i < UE_ARRAY_COUNT(SrcData.SHCoefficients); i++)
947     Объявляет — TShaderMapRef<FCopyResidentBrickSHCoefficientsCS> ComputeShader(GlobalShaderMap);
949     Объявляет — FCopyResidentBrickSHCoefficientsCS::FParameters Parameters;
951     Записывает в Parameters.StartPosInOldVolume значение BatchOffset + SrcOffset
952     Записывает в Parameters.StartPosInNewVolume значение BatchOffset + DestOffset
954     Записывает в Parameters.SHCoefficients значение SrcData.SHCoefficients[i].Texture
955     Записывает в Parameters.OutSHCoefficients значение DestTextureSet.SHCoefficients[i].UAV
957     Вызывает FComputeShaderUtils::Dispatch(RHICmdList, ComputeShader, Parameters, FIntVector(FMath::Min(NumBricks, GRHIMaxDispatchThreadGroupsPerDimension.X), 1, 1))
962 Перебор — for (FRHITransitionInfo& Info : Infos)
964   Записывает в Info.AccessBefore значение Info.AccessAfter
965   Записывает в Info.AccessAfter значение ERHIAccess::SRVMask
967 Вызывает RHICmdList.Transition(Infos)
```

<a id="sym-1346986"></a>

## FVolumetricLightmapBrickAtlas::Insert

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmap.cpp, строка 970 · function

```
void FVolumetricLightmapBrickAtlas::Insert(FRHICommandListImmediate & RHICmdList,int32 Index,FPrecomputedVolumetricLightmapData * Data)
```

AST · строки 970–1115

```
972 Вызывает check(!Allocations.FindByPredicate([Data](const Allocation& Other) { return Other.Data == Data; }))
974 Объявляет — bool bReadAfterCreate = false;
976 Если (!bInitialized)
978   Вызывает SetFeatureLevel(GMaxRHIFeatureLevel)
979   Вызывает check(Data->BrickSize > 0)
980   Записывает в PaddedBrickSize значение Data->BrickSize + 1
981   Вызывает TextureSet.Initialize(Data->BrickDataDimensions, Data->BrickData)
982   Записывает в bInitialized значение true
983   Записывает в bReadAfterCreate значение true
985 Иначе
987   Вызывает check(TextureSet.AmbientVector.Format == Data->BrickData.AmbientVector.Format)
988   Цикл — for (int32 i = 0; i < UE_ARRAY_COUNT(TextureSet.SHCoefficients); i++)
990     Вызывает check(TextureSet.SHCoefficients[i].Format == Data->BrickData.SHCoefficients[i].Format)
992   Вызывает check(TextureSet.SkyBentNormal.Format == Data->BrickData.SkyBentNormal.Format)
993   Вызывает check(TextureSet.DirectionalLightShadowing.Format == Data->BrickData.DirectionalLightShadowing.Format)
997   Если (!TextureSet.SkyBentNormal.Texture.IsValid() && Data->BrickData.SkyBentNormal.Texture.IsValid())
999     Вызывает TextureSet.SkyBentNormal.CreateTargetTexture(RHICmdList, TextureSet.BrickDataDimensions)
1000     Вызывает TextureSet.SkyBentNormal.CreateUAV(RHICmdList)
1001     Записывает в bReadAfterCreate значение true
1005 Если (bReadAfterCreate)
1007   Объявляет — FRHITransitionInfo Transitions[UE_ARRAY_COUNT(TextureSet.SHCoefficients) + 3] = { FRHITransitionInfo(TextureSet.AmbientVector.Texture, ERHIAccess::Unknown, ERHIAccess::SRVMask), FRHITransitionInfo(TextureSet.SkyBentNormal.Texture, ERHIAccess::Unknown, ERHIAccess::SRVMask), FRHITransitionInfo(TextureSet.DirectionalLightShadowing.Texture, ERHIAccess::Unknown, ERHIAccess::SRVMask) };
1013   Цикл — for (int32 i = 0; i < UE_ARRAY_COUNT(TextureSet.SHCoefficients); i++)
1015     Записывает в Transitions[i + 3] значение FRHITransitionInfo(TextureSet.SHCoefficients[i].Texture, ERHIAccess::Unknown, ERHIAccess::SRVMask)
1017   Вызывает RHICmdList.Transition(MakeArrayView(Transitions, UE_ARRAY_COUNT(Transitions)))
1020 Объявляет — int32 NumTotalBricks = 0;
1022 Перебор — for (const auto& Allocation : Allocations)
1024   Обновляет NumTotalBricks операцией += с Allocation.Size
1027 Обновляет NumTotalBricks операцией += с Data->BrickDataDimensions.X * Data->BrickDataDimensions.Y * Data->BrickDataDimensions.Z / (PaddedBrickSize * PaddedBrickSize * PaddedBrickSize)
1029 Объявляет — TArray<Allocation> NewAllocations;
1030 Объявляет — FVolumetricLightmapBrickTextureSet NewTextureSet;
1033 Объявляет — const int32 MaxBricksInLayoutOneDim = 1 << 8;
1034 Объявляет — int32 BrickTextureLinearAllocator = NumTotalBricks;
1035 Объявляет — FIntVector BrickLayoutDimensions;
1036 Записывает в BrickLayoutDimensions.X значение FMath::Min(BrickTextureLinearAllocator, MaxBricksInLayoutOneDim)
1037 Записывает в BrickTextureLinearAllocator значение FMath::DivideAndRoundUp(BrickTextureLinearAllocator, BrickLayoutDimensions.X)
1038 Записывает в BrickLayoutDimensions.Y значение FMath::Min(BrickTextureLinearAllocator, MaxBricksInLayoutOneDim)
1039 Записывает в BrickTextureLinearAllocator значение FMath::DivideAndRoundUp(BrickTextureLinearAllocator, BrickLayoutDimensions.Y)
1040 Записывает в BrickLayoutDimensions.Z значение FMath::Min(BrickTextureLinearAllocator, MaxBricksInLayoutOneDim)
1041 Объявляет — FIntVector BrickDataDimensions = BrickLayoutDimensions * PaddedBrickSize;
1043 Вызывает NewTextureSet.Initialize(BrickDataDimensions, TextureSet)
1048 Объявляет — int32 BrickStartAllocation = 0;
1051 Цикл — for (int32 AllocationIndex = 0; AllocationIndex < Index && AllocationIndex < Allocations.Num(); AllocationIndex++)
1053   Обновляет BrickStartAllocation операцией += с Allocations[AllocationIndex].Size
1058 Объявляет — int32 NumBricks = Data->BrickDataDimensions.X * Data->BrickDataDimensions.Y * Data->BrickDataDimensions.Z / (PaddedBrickSize * PaddedBrickSize * PaddedBrickSize);
1060 Обновляет BrickStartAllocation операцией += с NumBricks
1064 Цикл — for (int32 AllocationIndex = Index; AllocationIndex < Allocations.Num(); AllocationIndex++)
1066   Если (Allocations[AllocationIndex].Data->IndirectionTextureDimensions.GetMax() > 0)
1068     Вызывает Allocations[AllocationIndex].Data->HandleDataMovementInAtlas(RHICmdList, Allocations[AllocationIndex].StartOffset, BrickStartAllocation)
1070   Обновляет BrickStartAllocation операцией += с Allocations[AllocationIndex].Size
1075 Объявляет — int32 BrickStartAllocation = 0;
1078 Цикл — for (int32 AllocationIndex = 0; AllocationIndex < Index && AllocationIndex < Allocations.Num(); AllocationIndex++)
1080   Вызывает CopyDataIntoAtlas(RHICmdList, GetFeatureLevel(), Allocations[AllocationIndex].StartOffset, BrickStartAllocation, Allocations[AllocationIndex].Size, TextureSet, NewTextureSet)
1082   Вызывает NewAllocations.Add(Allocation{ Allocations[AllocationIndex].Data, Allocations[AllocationIndex].Size, BrickStartAllocation })
1083   Обновляет BrickStartAllocation операцией += с Allocations[AllocationIndex].Size
1088 Объявляет — int32 NumBricks = Data->BrickDataDimensions.X * Data->BrickDataDimensions.Y * Data->BrickDataDimensions.Z / (PaddedBrickSize * PaddedBrickSize * PaddedBrickSize);
1090 Вызывает CopyDataIntoAtlas(RHICmdList, GetFeatureLevel(), 0, BrickStartAllocation, NumBricks, Data->BrickData, NewTextureSet)
1092 Вызывает NewAllocations.Add(Allocation{ Data, NumBricks, BrickStartAllocation })
1093 Записывает в Data->BrickDataBaseOffsetInAtlas значение BrickStartAllocation
1094 Обновляет BrickStartAllocation операцией += с NumBricks
1098 Цикл — for (int32 AllocationIndex = Index; AllocationIndex < Allocations.Num(); AllocationIndex++)
1100   Вызывает CopyDataIntoAtlas(RHICmdList, GetFeatureLevel(), Allocations[AllocationIndex].StartOffset, BrickStartAllocation, Allocations[AllocationIndex].Size, TextureSet, NewTextureSet)
1102   Вызывает NewAllocations.Add(Allocation{ Allocations[AllocationIndex].Data, Allocations[AllocationIndex].Size, BrickStartAllocation })
1104   Если (Allocations[AllocationIndex].Data->IndirectionTextureDimensions.GetMax() == 0)
1106     Вызывает Allocations[AllocationIndex].Data->HandleDataMovementInAtlas(RHICmdList, Allocations[AllocationIndex].StartOffset, BrickStartAllocation)
1108   Обновляет BrickStartAllocation операцией += с Allocations[AllocationIndex].Size
1113 Записывает в Allocations значение NewAllocations
1114 Записывает в TextureSet значение NewTextureSet
```

<a id="sym-1346987"></a>

## FVolumetricLightmapBrickAtlas::Insert::__anon26083a400202

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmap.cpp, строка 972 · function

```
FVolumetricLightmapBrickAtlas::Insert::__anon26083a400202(const Allocation& Other)
```

Лямбда AST · строки 972–972

```
972 Захват лямбды — [Data]
972 Возвращает Other.Data == Data
```

<a id="sym-1346988"></a>

## FVolumetricLightmapBrickAtlas::Remove

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmap.cpp, строка 1117 · function

```
void FVolumetricLightmapBrickAtlas::Remove(FRHICommandListImmediate & RHICmdList,FPrecomputedVolumetricLightmapData * Data)
```

AST · строки 1117–1189

```
1119 Объявляет — Allocation* AllocationEntry = Allocations.FindByPredicate([Data](const Allocation& Other) { return Other.Data == Data; });
1120 Если (!AllocationEntry)
1122   Завершает вызов без значения
1125 Объявляет — int32 Index = (int32)(AllocationEntry - Allocations.GetData());
1127 Объявляет — int32 NumTotalBricks = 0;
1129 Перебор — for (const auto& Allocation : Allocations)
1131   Если (Allocation.Data != Data)
1133     Обновляет NumTotalBricks операцией += с Allocation.Size
1137 Объявляет — TArray<Allocation> NewAllocations;
1138 Объявляет — FVolumetricLightmapBrickTextureSet NewTextureSet;
1140 Если (NumTotalBricks > 0)
1143   Объявляет — const int32 MaxBricksInLayoutOneDim = 1 << 8;
1144   Объявляет — int32 BrickTextureLinearAllocator = NumTotalBricks;
1145   Объявляет — FIntVector BrickLayoutDimensions;
1146   Записывает в BrickLayoutDimensions.X значение FMath::Min(BrickTextureLinearAllocator, MaxBricksInLayoutOneDim)
1147   Записывает в BrickTextureLinearAllocator значение FMath::DivideAndRoundUp(BrickTextureLinearAllocator, BrickLayoutDimensions.X)
1148   Записывает в BrickLayoutDimensions.Y значение FMath::Min(BrickTextureLinearAllocator, MaxBricksInLayoutOneDim)
1149   Записывает в BrickTextureLinearAllocator значение FMath::DivideAndRoundUp(BrickTextureLinearAllocator, BrickLayoutDimensions.Y)
1150   Записывает в BrickLayoutDimensions.Z значение FMath::Min(BrickTextureLinearAllocator, MaxBricksInLayoutOneDim)
1151   Объявляет — FIntVector BrickDataDimensions = BrickLayoutDimensions * PaddedBrickSize;
1153   Вызывает NewTextureSet.Initialize(BrickDataDimensions, TextureSet)
1157   Объявляет — int32 BrickStartAllocation = 0;
1160   Цикл — for (int32 AllocationIndex = 0; AllocationIndex < Index && AllocationIndex < Allocations.Num(); AllocationIndex++)
1162     Вызывает CopyDataIntoAtlas(RHICmdList, GetFeatureLevel(), Allocations[AllocationIndex].StartOffset, BrickStartAllocation, Allocations[AllocationIndex].Size, TextureSet, NewTextureSet)
1164     Вызывает NewAllocations.Add(Allocation{ Allocations[AllocationIndex].Data, Allocations[AllocationIndex].Size, BrickStartAllocation })
1165     Обновляет BrickStartAllocation операцией += с Allocations[AllocationIndex].Size
1171   Цикл — for (int32 AllocationIndex = Index + 1; AllocationIndex < Allocations.Num(); AllocationIndex++)
1173     Вызывает CopyDataIntoAtlas(RHICmdList, GetFeatureLevel(), Allocations[AllocationIndex].StartOffset, BrickStartAllocation, Allocations[AllocationIndex].Size, TextureSet, NewTextureSet)
1175     Вызывает NewAllocations.Add(Allocation{ Allocations[AllocationIndex].Data, Allocations[AllocationIndex].Size, BrickStartAllocation })
1176     Вызывает Allocations[AllocationIndex].Data->HandleDataMovementInAtlas(RHICmdList, Allocations[AllocationIndex].StartOffset, BrickStartAllocation)
1177     Обновляет BrickStartAllocation операцией += с Allocations[AllocationIndex].Size
1181 Иначе
1183   Записывает в bInitialized значение false
1187 Записывает в Allocations значение NewAllocations
1188 Записывает в TextureSet значение NewTextureSet
```

<a id="sym-1346989"></a>

## FVolumetricLightmapBrickAtlas::Remove::__anon26083a400302

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmap.cpp, строка 1119 · function

```
FVolumetricLightmapBrickAtlas::Remove::__anon26083a400302(const Allocation& Other)
```

Лямбда AST · строки 1119–1119

```
1119 Захват лямбды — [Data]
1119 Возвращает Other.Data == Data
```

<a id="sym-1346990"></a>

## FVolumetricLightmapBrickAtlas::ReleaseRHI

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmap.cpp, строка 1191 · function

```
void FVolumetricLightmapBrickAtlas::ReleaseRHI()
```

AST · строки 1191–1200

```
1193 Объявляет — TArray<Allocation> AllocationList = Allocations;
1194 Перебор — for (Allocation& Alloc : AllocationList)
1196   Вызывает Remove(FRHICommandListImmediate::Get(), Alloc.Data)
1199 Вызывает TextureSet.Release()
```

<a id="sym-1346991"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmapStreaming.cpp, строка 20 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogVolumetricLightmapStreaming,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1346992"></a>

## TimedExecution

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmapStreaming.cpp, строка 30 · function

```
bool TimedExecution(ItemCollectionType & Items,float TimeLimit,const ExecuteFn & Execute)
```

AST · строки 30–68

```
32 Объявляет — double EndTime = FPlatformTime::Seconds() + TimeLimit;
33 Если (TimeLimit == 0)
35   Записывает в EndTime значение FLT_MAX
38 Объявляет — bool bContinue = true;
40 Цикл с условием — while (bContinue)
42   Записывает в bContinue значение false
44   Перебор — for (auto& It : Items)
46     Объявляет — float ThisTimeLimit = static_cast<float>(EndTime - FPlatformTime::Seconds());
48     Если (ThisTimeLimit < .001f)
50       Возвращает false
53     Объявляет — ETimedExecutionControl Control = Execute(ThisTimeLimit, It);
55     Если (Control == ETimedExecutionControl::Restart)
57       Записывает в bContinue значение true
58       Выходит из ближайшего цикла или switch — break;
60     Иначе
60       Если (Control == ETimedExecutionControl::Stop)
62         Выходит из ближайшего цикла или switch — break;
67 Возвращает true
```

<a id="sym-1346993"></a>

## FVolumetricLightmapGridStreamingManager::FVolumetricLightmapGridStreamingManager

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmapStreaming.cpp, строка 78 · function

```
FVolumetricLightmapGridStreamingManager::FVolumetricLightmapGridStreamingManager(FVolumetricLightmapGridManager * InOwner)
```

AST · строки 78–82

```
79 Инициализирует — : Owner(InOwner)
81 Вызывает IStreamingManager::Get().AddStreamingManager(this)
```

<a id="sym-1346994"></a>

## FVolumetricLightmapGridStreamingManager::~FVolumetricLightmapGridStreamingManager

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmapStreaming.cpp, строка 84 · function

```
FVolumetricLightmapGridStreamingManager::~FVolumetricLightmapGridStreamingManager()
```

AST · строки 84–87

```
86 Вызывает IStreamingManager::Get().RemoveStreamingManager(this)
```

<a id="sym-1346995"></a>

## FVolumetricLightmapGridStreamingManager::Tick

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmapStreaming.cpp, строка 89 · function

```
void FVolumetricLightmapGridStreamingManager::Tick(float DeltaTime,bool bProcessEverything=false)
```

AST · строки 89–92

```
90 Пустое тело функции.
```

<a id="sym-1346996"></a>

## FVolumetricLightmapGridStreamingManager::UpdateResourceStreaming

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmapStreaming.cpp, строка 94 · function

```
void FVolumetricLightmapGridStreamingManager::UpdateResourceStreaming(float DeltaTime,bool bProcessEverything=false)
```

AST · строки 94–125

```
96 Объявляет — int32 NbViews = IStreamingManager::Get().GetNumViews();
97 Объявляет — UWorld* ViewWorld = Owner->World;
98 Объявляет — const FStreamingViewInfo* ViewInfoForWorld = nullptr;
99 Объявляет — const FStreamingViewInfo* ViewInfoNoWorld = nullptr;
103 Цикл — for (int i = 0; i < NbViews; i++)
105   Объявляет — const FStreamingViewInfo& ViewInfo = IStreamingManager::Get().GetViewInformation(i);
107   Если (ViewInfo.World == ViewWorld && !ViewInfoForWorld)
109     Записывает в ViewInfoForWorld значение &ViewInfo
110     Выходит из ближайшего цикла или switch — break;
112   Иначе
112     Если (!ViewInfo.World.IsValid() && !ViewInfoNoWorld)
114       Записывает в ViewInfoNoWorld значение &ViewInfo
118 Если (ViewInfoForWorld || ViewInfoNoWorld)
120   Объявляет — const FStreamingViewInfo& ViewInfo = ViewInfoForWorld ? *ViewInfoForWorld : *ViewInfoNoWorld;
121   Объявляет — FBox::FReal StreamDistance = ViewWorld->GetWorldSettings()->VolumetricLightmapLoadingRange;
122   Объявляет — FBox Bounds = FBox(ViewInfo.ViewOrigin - FVector(StreamDistance, StreamDistance, StreamDistance), ViewInfo.ViewOrigin + FVector(StreamDistance, StreamDistance, StreamDistance));
123   Вызывает Owner->UpdateBounds(Bounds)
```

<a id="sym-1346997"></a>

## FVolumetricLightmapGridStreamingManager::BlockTillAllRequestsFinished

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmapStreaming.cpp, строка 127 · function

```
int32 FVolumetricLightmapGridStreamingManager::BlockTillAllRequestsFinished(float TimeLimit=0.0f,bool bLogResults=false)
```

Возвращает результат Owner->WaitForPendingRequest с аргументами TimeLimit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–130

```
129 Возвращает Owner->WaitForPendingRequest(TimeLimit)
```

<a id="sym-1346998"></a>

## FVolumetricLightmapGridStreamingManager::CancelForcedResources

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmapStreaming.cpp, строка 132 · function

```
void FVolumetricLightmapGridStreamingManager::CancelForcedResources()
```

AST · строки 132–132

```
132 Пустое тело функции.
```

<a id="sym-1346999"></a>

## FVolumetricLightmapGridStreamingManager::NotifyLevelChange

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmapStreaming.cpp, строка 133 · function

```
void FVolumetricLightmapGridStreamingManager::NotifyLevelChange()
```

AST · строки 133–133

```
133 Пустое тело функции.
```

<a id="sym-1347000"></a>

## FVolumetricLightmapGridStreamingManager::SetDisregardWorldResourcesForFrames

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmapStreaming.cpp, строка 134 · function

```
void FVolumetricLightmapGridStreamingManager::SetDisregardWorldResourcesForFrames(int32 NumFrames)
```

AST · строки 134–134

```
134 Пустое тело функции.
```

