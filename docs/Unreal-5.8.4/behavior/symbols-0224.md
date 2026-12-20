# Записи 223001–224000

[По модулям](README.md) · [Предыдущий том](symbols-0223.md) · [Следующий том](symbols-0225.md)

<a id="sym-223001"></a>

## UChaosPathedMovementControllerComponent::RequestStartPlayingPath

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementControllerComponent.cpp, строка 183 · function

```
void UChaosPathedMovementControllerComponent::RequestStartPlayingPath(EChaosPathedMovementExecutionType ExecutionType,bool bIsScheduled)
```

AST · строки 183–203

```
185 Если (!ShouldExecute(ExecutionType, GetOwner(), GetNetMode(), TEXT("UChaosPathedMovementControllerComponent::RequestStartPlayingPath")))
187   Завершает вызов без значения
190 Объявляет — Chaos::FPhysicsSolver* Solver = GetPhysicsSolver();
191 Объявляет — const UWorld* World = GetWorld();
192 Если (!ensure(Solver) || !World)
194   Завершает вызов без значения
197 Если (!PostSimState.PropertiesInEffect.bWantsToPlay || PostSimState.bHasFinished)
199   Объявляет — FChaosMutablePathedMovementProperties RequestedPathedMovementMutableProperties = PathedMovementMutableProperties;
200   Записывает в RequestedPathedMovementMutableProperties.bWantsToPlay значение true
201   Вызывает ExecuteOrScheduleChange(RequestedPathedMovementMutableProperties, bIsScheduled, /*bIsStart =*/ true)
```

<a id="sym-223002"></a>

## UChaosPathedMovementControllerComponent::RequestStopPlayingPath

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementControllerComponent.cpp, строка 205 · function

```
void UChaosPathedMovementControllerComponent::RequestStopPlayingPath(EChaosPathedMovementExecutionType ExecutionType,bool bIsScheduled)
```

AST · строки 205–215

```
207 Если (!ShouldExecute(ExecutionType, GetOwner(), GetNetMode(), TEXT("UChaosPathedMovementControllerComponent::RequestStopPlayingPath")))
209   Завершает вызов без значения
212 Объявляет — FChaosMutablePathedMovementProperties RequestedPathedMovementMutableProperties = PathedMovementMutableProperties;
213 Записывает в RequestedPathedMovementMutableProperties.bWantsToPlay значение false
214 Вызывает ExecuteOrScheduleChange(RequestedPathedMovementMutableProperties, bIsScheduled)
```

<a id="sym-223003"></a>

## UChaosPathedMovementControllerComponent::WantsPlayingPath

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementControllerComponent.cpp, строка 217 · function

```
bool UChaosPathedMovementControllerComponent::WantsPlayingPath() const
```

AST · строки 217–220

```
219 Возвращает PathedMovementMutableProperties.bWantsToPlay
```

<a id="sym-223004"></a>

## UChaosPathedMovementControllerComponent::IsPlayingPath

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementControllerComponent.cpp, строка 222 · function

```
bool UChaosPathedMovementControllerComponent::IsPlayingPath() const
```

AST · строки 222–225

```
224 Возвращает PostSimState.PropertiesInEffect.bWantsToPlay && !PostSimState.bHasFinished
```

<a id="sym-223005"></a>

## UChaosPathedMovementControllerComponent::RequestReversePlayback

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementControllerComponent.cpp, строка 227 · function

```
void UChaosPathedMovementControllerComponent::RequestReversePlayback(bool bWantsReversePlayback,EChaosPathedMovementExecutionType ExecutionType,bool bIsScheduled)
```

AST · строки 227–237

```
229 Если (!ShouldExecute(ExecutionType, GetOwner(), GetNetMode(), TEXT("UChaosPathedMovementControllerComponent::RequestReversePlayback")))
231   Завершает вызов без значения
234 Объявляет — FChaosMutablePathedMovementProperties RequestedPathedMovementMutableProperties = PathedMovementMutableProperties;
235 Записывает в RequestedPathedMovementMutableProperties.bWantsReversePlayback значение bWantsReversePlayback
236 Вызывает ExecuteOrScheduleChange(RequestedPathedMovementMutableProperties, bIsScheduled)
```

<a id="sym-223006"></a>

## UChaosPathedMovementControllerComponent::WantsReversePlayback

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementControllerComponent.cpp, строка 239 · function

```
bool UChaosPathedMovementControllerComponent::WantsReversePlayback() const
```

AST · строки 239–242

```
241 Возвращает PathedMovementMutableProperties.bWantsReversePlayback
```

<a id="sym-223007"></a>

## UChaosPathedMovementControllerComponent::IsReversePlayback

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementControllerComponent.cpp, строка 244 · function

```
bool UChaosPathedMovementControllerComponent::IsReversePlayback() const
```

AST · строки 244–247

```
246 Возвращает PostSimState.PropertiesInEffect.bWantsReversePlayback
```

<a id="sym-223008"></a>

## UChaosPathedMovementControllerComponent::RequestLoopingPlayback

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementControllerComponent.cpp, строка 249 · function

```
void UChaosPathedMovementControllerComponent::RequestLoopingPlayback(bool bWantsLoopingPlayback,EChaosPathedMovementExecutionType ExecutionType,bool bIsScheduled)
```

AST · строки 249–259

```
251 Если (!ShouldExecute(ExecutionType, GetOwner(), GetNetMode(), TEXT("UChaosPathedMovementControllerComponent::RequestLoopingPlayback")))
253   Завершает вызов без значения
256 Объявляет — FChaosMutablePathedMovementProperties RequestedPathedMovementMutableProperties = PathedMovementMutableProperties;
257 Записывает в RequestedPathedMovementMutableProperties.bWantsLoopingPlayback значение bWantsLoopingPlayback
258 Вызывает ExecuteOrScheduleChange(RequestedPathedMovementMutableProperties, bIsScheduled)
```

<a id="sym-223009"></a>

## UChaosPathedMovementControllerComponent::WantsLoopingPlayback

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementControllerComponent.cpp, строка 261 · function

```
bool UChaosPathedMovementControllerComponent::WantsLoopingPlayback() const
```

AST · строки 261–264

```
263 Возвращает PathedMovementMutableProperties.bWantsLoopingPlayback
```

<a id="sym-223010"></a>

## UChaosPathedMovementControllerComponent::IsLoopingPlayback

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementControllerComponent.cpp, строка 266 · function

```
bool UChaosPathedMovementControllerComponent::IsLoopingPlayback() const
```

AST · строки 266–269

```
268 Возвращает PostSimState.PropertiesInEffect.bWantsLoopingPlayback
```

<a id="sym-223011"></a>

## UChaosPathedMovementControllerComponent::RequestOneWayPlayback

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementControllerComponent.cpp, строка 271 · function

```
void UChaosPathedMovementControllerComponent::RequestOneWayPlayback(bool bWantsOneWayPlayback,EChaosPathedMovementExecutionType ExecutionType,bool bIsScheduled)
```

AST · строки 271–281

```
273 Если (!ShouldExecute(ExecutionType, GetOwner(), GetNetMode(), TEXT("UChaosPathedMovementControllerComponent::RequestOneWayPlayback")))
275   Завершает вызов без значения
278 Объявляет — FChaosMutablePathedMovementProperties RequestedPathedMovementMutableProperties = PathedMovementMutableProperties;
279 Записывает в RequestedPathedMovementMutableProperties.bWantsOneWayPlayback значение bWantsOneWayPlayback
280 Вызывает ExecuteOrScheduleChange(RequestedPathedMovementMutableProperties, bIsScheduled)
```

<a id="sym-223012"></a>

## UChaosPathedMovementControllerComponent::WantsOneWayPlayback

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementControllerComponent.cpp, строка 283 · function

```
bool UChaosPathedMovementControllerComponent::WantsOneWayPlayback() const
```

AST · строки 283–286

```
285 Возвращает PathedMovementMutableProperties.bWantsOneWayPlayback
```

<a id="sym-223013"></a>

## UChaosPathedMovementControllerComponent::IsOneWayPlayback

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementControllerComponent.cpp, строка 288 · function

```
bool UChaosPathedMovementControllerComponent::IsOneWayPlayback() const
```

AST · строки 288–291

```
290 Возвращает PostSimState.PropertiesInEffect.bWantsOneWayPlayback
```

<a id="sym-223014"></a>

## UChaosPathedMovementControllerComponent::GetPhysicsSolver

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementControllerComponent.cpp, строка 293 · function

```
Chaos::FPhysicsSolver * UChaosPathedMovementControllerComponent::GetPhysicsSolver() const
```

AST · строки 293–298

```
295 Объявляет — UWorld* World = GetWorld();
296 Объявляет — FPhysScene* Scene = World ? World->GetPhysicsScene() : nullptr;
297 Возвращает Scene ? Scene->GetSolver() : nullptr
```

<a id="sym-223015"></a>

## UChaosPathedMovementControllerComponent::ExecuteOrScheduleChange

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementControllerComponent.cpp, строка 300 · function

```
void UChaosPathedMovementControllerComponent::ExecuteOrScheduleChange(const FChaosMutablePathedMovementProperties & NewProperties,bool bIsScheduled,bool bIsStart)
```

AST · строки 300–352

```
302 Объявляет — Chaos::FPhysicsSolver* Solver = GetPhysicsSolver();
303 Если (!Solver)
305   Завершает вызов без значения
308 Объявляет — auto LambdaChangeMutableProperties = [&](const FChaosMutablePathedMovementProperties& InProperties, int32 ChangeFrame, bool bIsStart) { LastChangeFrame = ChangeFrame; FChaosMutablePathedMovementProperties PreviousProperties = PathedMovementMutableProperties; PathedMovementMutableProperties = InProperties; if (NewProperties.bWantsToPlay && bIsStart) { // Note that we do this even if we were already playing // This is to be able to restart a non looping path movement which had reached the end // without having to first stop it then start it again MovementStartFrame = ChangeFrame; } };
322 Если (Solver->IsUsingAsyncResults())
324   Объявляет — int32 ExecutionServerFrame = UE::NetworkPhysicsUtils::GetUpcomingServerFrame_External(GetWorld());
325   Если (bIsScheduled)
327     Объявляет — const double AsyncDeltaTime = Solver->GetAsyncDeltaTime();
328     Объявляет — const int32 DelayFrames = (AsyncDeltaTime > UE_SMALL_NUMBER) ? FMath::CeilToInt32(EventSchedulingMinDelaySeconds / AsyncDeltaTime) : 0;
329     Обновляет ExecutionServerFrame операцией += с DelayFrames
331   Вызывает LambdaChangeMutableProperties(NewProperties, ExecutionServerFrame, bIsStart)
333 Иначе
333   Если (const UWorld* World = GetWorld())
338     Объявляет — FTimerManager& TimerManager = World->GetTimerManager();
339     Если (PathedMovementDelayedStartTimerHandle.IsValid())
341       Вызывает TimerManager.ClearTimer(PathedMovementDelayedStartTimerHandle)
344     Вызывает TimerManager.SetTimer(PathedMovementDelayedStartTimerHandle, FTimerDelegate::CreateWeakLambda(this, [this, NewProperties, bIsStart, LambdaChangeMutableProperties]() { if (Chaos::FPhysicsSolver* Solver = GetPhysicsSolver()) { LambdaChangeMutableProperties(NewProperties, Solver->GetCurrentFrame(), bIsStart); } }), EventSchedulingMinDelaySeconds, false)
```

<a id="sym-223016"></a>

## UChaosPathedMovementControllerComponent::ExecuteOrScheduleChange::__anonbc026cb00102

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementControllerComponent.cpp, строка 309 · function

```
UChaosPathedMovementControllerComponent::ExecuteOrScheduleChange::__anonbc026cb00102(const FChaosMutablePathedMovementProperties& InProperties, int32 ChangeFrame, bool bIsStart)
```

Лямбда AST · строки 309–320

```
308 Захват лямбды — [&]
310 Записывает в LastChangeFrame значение ChangeFrame
311 Объявляет — FChaosMutablePathedMovementProperties PreviousProperties = PathedMovementMutableProperties;
312 Записывает в PathedMovementMutableProperties значение InProperties
313 Если (NewProperties.bWantsToPlay && bIsStart)
318   Записывает в MovementStartFrame значение ChangeFrame
```

<a id="sym-223017"></a>

## UChaosPathedMovementControllerComponent::ExecuteOrScheduleChange::__anonbc026cb00202

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementControllerComponent.cpp, строка 345 · function

```
UChaosPathedMovementControllerComponent::ExecuteOrScheduleChange::__anonbc026cb00202()
```

Лямбда AST · строки 345–350

```
344 Захват лямбды — [this, NewProperties, bIsStart, LambdaChangeMutableProperties]
346 Если (Chaos::FPhysicsSolver* Solver = GetPhysicsSolver())
348   Вызывает LambdaChangeMutableProperties(NewProperties, Solver->GetCurrentFrame(), bIsStart)
```

<a id="sym-223018"></a>

## UChaosPathedMovementControllerComponent::ShouldDisplayProgressPreviewMesh_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementControllerComponent.cpp, строка 354 · function

```
bool UChaosPathedMovementControllerComponent::ShouldDisplayProgressPreviewMesh_Implementation() const
```

AST · строки 354–357

```
356 Возвращает bDisplayProgressPreviewMesh
```

<a id="sym-223019"></a>

## UChaosPathedMovementControllerComponent::GetPreviewMeshOverallPathProgress_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementControllerComponent.cpp, строка 359 · function

```
float UChaosPathedMovementControllerComponent::GetPreviewMeshOverallPathProgress_Implementation() const
```

AST · строки 359–362

```
361 Возвращает PreviewMeshOverallPathProgress
```

<a id="sym-223020"></a>

## UChaosPathedMovementControllerComponent::GetProgressPreviewMeshMaterial_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementControllerComponent.cpp, строка 364 · function

```
UMaterialInterface * UChaosPathedMovementControllerComponent::GetProgressPreviewMeshMaterial_Implementation() const
```

AST · строки 364–367

```
366 Возвращает PreviewMeshMaterial
```

<a id="sym-223021"></a>

## FChaosPathedMovementDebugRenderSceneProxy::FChaosPathedMovementDebugRenderSceneProxy

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementDebugDrawComponent.cpp, строка 29 · function

```
FChaosPathedMovementDebugRenderSceneProxy::FChaosPathedMovementDebugRenderSceneProxy(const UPrimitiveComponent & InComponent)
```

AST · строки 29–31

```
30 Инициализирует — : FDebugRenderSceneProxy(&InComponent)
31 Пустое тело функции.
```

<a id="sym-223022"></a>

## FChaosPathedMovementDebugRenderSceneProxy::GetTypeHash

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementDebugDrawComponent.cpp, строка 33 · function

```
SIZE_T FChaosPathedMovementDebugRenderSceneProxy::GetTypeHash() const
```

AST · строки 33–37

```
35 Объявляет — static size_t UniquePointer;
36 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-223023"></a>

## FChaosPathedMovementDebugRenderSceneProxy::GetViewRelevance

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementDebugDrawComponent.cpp, строка 39 · function

```
FPrimitiveViewRelevance FChaosPathedMovementDebugRenderSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 39–50

```
41 Объявляет — UWorld* World = (View && View->Family && View->Family->Scene) ? View->Family->Scene->GetWorld() : nullptr;
42 Объявляет — bool bIsAssetViewport = World && (World->WorldType == EWorldType::EditorPreview);
43 Объявляет — FPrimitiveViewRelevance Result;
45 Записывает в Result.bDrawRelevance значение IsShown(View) && (bIsAssetViewport || IsSelected())
46 Записывает в Result.bDynamicRelevance значение true
48 Записывает в Result.bEditorPrimitiveRelevance значение true
49 Возвращает Result
```

<a id="sym-223024"></a>

## FChaosPathedMovementDebugRenderSceneProxy::GetMemoryFootprint

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementDebugDrawComponent.cpp, строка 52 · function

```
uint32 FChaosPathedMovementDebugRenderSceneProxy::GetMemoryFootprint(void) const
```

AST · строки 52–52

```
52 Возвращает sizeof(*this) + GetAllocatedSize()
```

<a id="sym-223025"></a>

## UChaosPathedMovementDebugDrawComponent::UChaosPathedMovementDebugDrawComponent

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementDebugDrawComponent.cpp, строка 55 · function

```
UChaosPathedMovementDebugDrawComponent::UChaosPathedMovementDebugDrawComponent()
```

AST · строки 55–58

```
56 Пустое тело функции.
```

<a id="sym-223026"></a>

## UChaosPathedMovementDebugDrawComponent::OnRegister

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementDebugDrawComponent.cpp, строка 60 · function

```
void UChaosPathedMovementDebugDrawComponent::OnRegister()
```

AST · строки 60–70

```
63 Вызывает UpdatePreviewMeshComp()
65 Ветка препроцессора — #if WITH_EDITOR
66   Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.AddUObject(this, &ThisClass::HandleObjectPropertyChanged)
69 Вызывает Super::OnRegister()
```

<a id="sym-223027"></a>

## UChaosPathedMovementDebugDrawComponent::OnUnregister

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementDebugDrawComponent.cpp, строка 72 · function

```
void UChaosPathedMovementDebugDrawComponent::OnUnregister()
```

AST · строки 72–84

```
74 Вызывает Super::OnUnregister()
76 Ветка препроцессора — #if WITH_EDITOR
77   Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll(this)
80 Если (ProgressPreviewMeshComp)
82   Вызывает ProgressPreviewMeshComp->UnregisterComponent()
```

<a id="sym-223028"></a>

## UChaosPathedMovementDebugDrawComponent::CalcBounds

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementDebugDrawComponent.cpp, строка 86 · function

```
FBoxSphereBounds UChaosPathedMovementDebugDrawComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 86–89

```
88 Возвращает Bounds
```

<a id="sym-223029"></a>

## UChaosPathedMovementDebugDrawComponent::CreateRenderState_Concurrent

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementDebugDrawComponent.cpp, строка 91 · function

```
void UChaosPathedMovementDebugDrawComponent::CreateRenderState_Concurrent(FRegisterComponentContext * Context)
```

AST · строки 91–230

```
94 Объявляет — FBoxSphereBounds::Builder DebugBoundsBuilder;
95 Обновляет DebugBoundsBuilder операцией += с GetOwner()->GetTransform().GetLocation()
97 Вызывает DebugLines.Reset()
98 Вызывает DebugDashedLines.Reset()
99 Вызывает DebugArrowLines.Reset()
100 Вызывает DebugSpheres.Reset()
101 Вызывает DebugStars.Reset()
103 Если (const UMoverComponent* MoverComp = GetMoverComponent())
105   Объявляет — const TArray<UActorComponent*> DebugDrawInterfaceComponents = GetOwner()->GetComponentsByInterface(UChaosPathedMovementDebugDrawInterface::StaticClass());
106   Если (!DebugDrawInterfaceComponents.IsEmpty())
108     Записывает в DebugDrawInterfaceObject значение DebugDrawInterfaceComponents[0]
111   Объявляет — const UChaosPathedMovementMode* PathedMovementMode = MoverComp->FindMode_Mutable<UChaosPathedMovementMode>(MoverComp->StartingMovementMode);
112   Если (PathedMovementMode && !PathedMovementMode->PathPatterns.IsEmpty() && (PathedMovementMode->bDebugDrawAggregatePath || PathedMovementMode->bAllowPatternDebugDrawing))
115     Объявляет — TArray<const UChaosPathedMovementPatternBase*> ValidPatterns;
116     Объявляет — int32 NumCurvesToDraw = PathedMovementMode->bDebugDrawAggregatePath ? 1 : 0;
117     Перебор — for (UChaosPathedMovementPatternBase* PathPattern : PathedMovementMode->PathPatterns)
119       Если (PathPattern)
121         Вызывает ValidPatterns.Emplace(PathPattern)
122         Если (PathPattern->DebugDrawUsingStepSamples())
124           Операция — ++NumCurvesToDraw
127         Если (PathedMovementMode->bAllowPatternDebugDrawing)
129           Вызывает PathPattern->AppendDebugDrawElements(*this, DebugBoundsBuilder)
135     Объявляет — const float NumSteps = CVarChaosPathedMovementTotalDebugDrawSteps.GetValueOnGameThread();
136     Вызывает DebugLines.Reserve(DebugLines.Num() + NumSteps * NumCurvesToDraw)
143     Объявляет — TArray<float> PathProgressSamples;
144     Если (PathedMovementMode->bDebugDrawAggregatePath)
147       Вызывает PathProgressSamples.Reserve(NumSteps)
151     Объявляет — const FTransform LocalToWorld = GetOwner()->GetTransform();
154     Объявляет — TArray<FTransform> PreviousStepPatternTransforms;
155     Вызывает PreviousStepPatternTransforms.SetNumUninitialized(ValidPatterns.Num())
156     Цикл — for (int32 PatternIdx = 0; PatternIdx < ValidPatterns.Num(); ++PatternIdx)
158       Объявляет — const UChaosPathedMovementPatternBase& Pattern = *ValidPatterns[PatternIdx];
159       Если (PathedMovementMode->bDebugDrawAggregatePath)
162         Вызывает PathProgressSamples.Add(Pattern.ConvertPatternToPathProgress(Pattern.StartAtPathProgress))
164       Объявляет — const bool bDrawSampledPattern = Pattern.DebugDrawUsingStepSamples() && PathedMovementMode->bAllowPatternDebugDrawing;
165       Если (bDrawSampledPattern)
167         Объявляет — const FTransform FirstPatternTransform = Pattern.CalcMaskedTargetTransform(0.0f, LocalToWorld);
168         Записывает в PreviousStepPatternTransforms[PatternIdx] значение FirstPatternTransform
169         Обновляет DebugBoundsBuilder операцией += с FirstPatternTransform.GetLocation()
174     Объявляет — const int32 NumStepsToDraw = CVarChaosPathedMovementDisplayedDebugDrawSteps.GetValueOnGameThread() > 0 ? CVarChaosPathedMovementDisplayedDebugDrawSteps.GetValueOnGameThread() : NumSteps;
175     Цикл — for (int32 Step = 1; Step <= NumStepsToDraw; ++Step)
177       Цикл — for (int32 PatternIdx = 0; PatternIdx < ValidPatterns.Num(); ++PatternIdx)
179         Объявляет — const UChaosPathedMovementPatternBase& Pattern = *ValidPatterns[PatternIdx];
180         Объявляет — const float PatternProgress = Step / NumSteps;
181         Если (PathedMovementMode->bDebugDrawAggregatePath)
183           Вызывает PathProgressSamples.Add(Pattern.ConvertPatternToPathProgress(PatternProgress))
185         Объявляет — const bool bDrawSampledPattern = Pattern.DebugDrawUsingStepSamples() && PathedMovementMode->bAllowPatternDebugDrawing;
186         Если (bDrawSampledPattern)
188           Объявляет — const FTransform PatternTransform = Pattern.CalcMaskedTargetTransform(PatternProgress, LocalToWorld);
189           Вызывает DebugLines.Emplace(PreviousStepPatternTransforms[PatternIdx].GetLocation(), PatternTransform.GetLocation(), Pattern.PatternDebugDrawColor, 1.f)
191           Записывает в PreviousStepPatternTransforms[PatternIdx] значение PatternTransform
192           Обновляет DebugBoundsBuilder операцией += с PatternTransform.GetLocation()
198     Если (PathedMovementMode->bDebugDrawAggregatePath)
201       Вызывает PathProgressSamples.Sort()
204       Объявляет — FVector PreviousStepAggregateLocation = PathedMovementMode->CalcTargetTransform(0.0f, LocalToWorld).GetLocation();
205       Обновляет DebugBoundsBuilder операцией += с PreviousStepAggregateLocation
206       Объявляет — float PreviousPathProgressSample = 0.0f;
209       Перебор — for (float PathProgressSample : PathProgressSamples)
211         Если (FMath::IsNearlyEqual(PathProgressSample, PreviousPathProgressSample))
213           Переходит к следующей итерации — continue;
215         Объявляет — const float OverallPathProgress = PathProgressSample;
216         Объявляет — const FVector StepLocation = PathedMovementMode->CalcTargetTransform(OverallPathProgress, LocalToWorld).GetLocation();
217         Вызывает DebugLines.Emplace(PreviousStepAggregateLocation, StepLocation, PathedMovementMode->PathDebugDrawColor, 2.f)
218         Записывает в PreviousStepAggregateLocation значение StepLocation
219         Обновляет DebugBoundsBuilder операцией += с StepLocation
220         Записывает в PreviousPathProgressSample значение PathProgressSample
226 Записывает в Bounds значение DebugBoundsBuilder
227 Записывает в Bounds значение Bounds.ExpandBy(25.)
229 Вызывает Super::CreateRenderState_Concurrent(Context)
```

<a id="sym-223030"></a>

## UChaosPathedMovementDebugDrawComponent::CreateDebugSceneProxy

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementDebugDrawComponent.cpp, строка 232 · function

```
FDebugRenderSceneProxy * UChaosPathedMovementDebugDrawComponent::CreateDebugSceneProxy()
```

AST · строки 232–265

```
234 Если (DebugLines.IsEmpty() && DebugDashedLines.IsEmpty() && DebugArrowLines.IsEmpty() && DebugSpheres.IsEmpty() && DebugStars.IsEmpty())
240   Возвращает nullptr
243 Объявляет — FChaosPathedMovementDebugRenderSceneProxy* DebugSceneProxy = new FChaosPathedMovementDebugRenderSceneProxy(*this);
244 Записывает в DebugSceneProxy->DrawType значение FDebugRenderSceneProxy::SolidAndWireMeshes
245 Записывает в DebugSceneProxy->ViewFlagName значение TEXT("Splines")
246 Записывает в DebugSceneProxy->ViewFlagIndex значение uint32(FEngineShowFlags::FindIndexByName(*DebugSceneProxy->ViewFlagName))
248 Записывает в DebugSceneProxy->Lines значение DebugLines
249 Записывает в DebugSceneProxy->DashedLines значение DebugDashedLines
250 Записывает в DebugSceneProxy->ArrowLines значение DebugArrowLines
251 Записывает в DebugSceneProxy->Spheres значение DebugSpheres
252 Записывает в DebugSceneProxy->Stars значение DebugStars
258 Вызывает DebugLines.Reset()
259 Вызывает DebugDashedLines.Reset()
260 Вызывает DebugArrowLines.Reset()
261 Вызывает DebugSpheres.Reset()
262 Вызывает DebugStars.Reset()
264 Возвращает DebugSceneProxy
```

<a id="sym-223031"></a>

## UChaosPathedMovementDebugDrawComponent::UpdatePreviewMeshComp

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementDebugDrawComponent.cpp, строка 267 · function

```
void UChaosPathedMovementDebugDrawComponent::UpdatePreviewMeshComp(bool bForce)
```

AST · строки 267–364

```
269 Объявляет — const UMoverComponent* MoverComp = GetMoverComponent();
270 Если (!MoverComp)
272   Завершает вызов без значения
275 Объявляет — UMeshComponent* MeshRoot = GetOwnerMeshRoot();
276 Если (MeshRoot && GetWorld() && !GetWorld()->IsGameWorld())
278   Объявляет — bool bDoUpdate = false;
280   Если (ProgressPreviewMeshComp)
282     Если (ProgressPreviewMeshComp->GetClass() == MeshRoot->GetClass() && bForce)
284       Записывает в bDoUpdate значение true
287       Цикл — for (TFieldIterator<FProperty> PropIter(MeshRoot->GetClass()); PropIter; ++PropIter)
289         Если (PropIter->GetFName() == TEXT("AttachChildren") || PropIter->GetFName() == TEXT("AttachParent"))
291           Переходит к следующей итерации — continue;
293         Вызывает PropIter->CopyCompleteValue_InContainer(ProgressPreviewMeshComp, MeshRoot)
296     Иначе
298       Вызывает DestroyProgressPreviewMeshComp()
302   Если (!ProgressPreviewMeshComp)
304     Записывает в ProgressPreviewMeshComp значение DuplicateObject<UMeshComponent>(MeshRoot, this, TEXT("ProgressPreviewMeshComp"))
306     Записывает в ProgressPreviewMeshComp->bAutoRegister значение false
308     Записывает в bDoUpdate значение true
311   Вызывает ensure(ProgressPreviewMeshComp->GetNumChildrenComponents() == 0)
313   Если (!ProgressPreviewMeshComp->IsRegistered())
315     Вызывает ProgressPreviewMeshComp->RegisterComponent()
318   Если (bDoUpdate)
321     Записывает в ProgressPreviewMeshComp->CreationMethod значение EComponentCreationMethod::UserConstructionScript
322     Вызывает ProgressPreviewMeshComp->SetSimulatePhysics(false)
323     Вызывает ProgressPreviewMeshComp->SetCollisionEnabled(ECollisionEnabled::NoCollision)
324     Записывает в ProgressPreviewMeshComp->bIsEditorOnly значение true
325     Вызывает ProgressPreviewMeshComp->SetHiddenInGame(true)
327     Объявляет — const TArray<UActorComponent*> DebugDrawInterfaceComponents = GetOwner()->GetComponentsByInterface(UChaosPathedMovementDebugDrawInterface::StaticClass());
328     Если (!DebugDrawInterfaceComponents.IsEmpty())
330       Записывает в DebugDrawInterfaceObject значение DebugDrawInterfaceComponents[0]
333     Объявляет — const UChaosPathedMovementMode* PathedMovementMode = MoverComp->FindMode_Mutable<UChaosPathedMovementMode>(MoverComp->StartingMovementMode);
334     Если (PathedMovementMode && DebugDrawInterfaceObject && IChaosPathedMovementDebugDrawInterface::Execute_ShouldDisplayProgressPreviewMesh(DebugDrawInterfaceObject))
336       Вызывает ProgressPreviewMeshComp->SetVisibility(true)
338       Объявляет — float OverallPathProgress = IChaosPathedMovementDebugDrawInterface::Execute_GetPreviewMeshOverallPathProgress(DebugDrawInterfaceObject);
340       Объявляет — FTransform PreviewMeshWorldTransform = PathedMovementMode->CalcTargetTransform(OverallPathProgress, FTransform(MeshRoot->GetComponentTransform().ToMatrixNoScale()));
341       Вызывает PreviewMeshWorldTransform.SetScale3D(MeshRoot->GetComponentScale())
342       Вызывает ProgressPreviewMeshComp->SetWorldTransform(PreviewMeshWorldTransform)
344       Объявляет — UMaterialInterface* ProgressPreviesMeshMaterial = IChaosPathedMovementDebugDrawInterface::Execute_GetProgressPreviewMeshMaterial(DebugDrawInterfaceObject);
345       Если (ProgressPreviesMeshMaterial)
347         Объявляет — const int32 NumMaterials = ProgressPreviewMeshComp->GetNumMaterials();
348         Цикл — for (int MaterialIdx = 0; MaterialIdx < NumMaterials; ++MaterialIdx)
350           Вызывает ProgressPreviewMeshComp->SetMaterial(MaterialIdx, ProgressPreviesMeshMaterial)
354     Иначе
356       Вызывает ProgressPreviewMeshComp->SetVisibility(false)
360 Иначе
360   Если (ProgressPreviewMeshComp)
362     Вызывает DestroyProgressPreviewMeshComp()
```

<a id="sym-223032"></a>

## UChaosPathedMovementDebugDrawComponent::DestroyProgressPreviewMeshComp

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementDebugDrawComponent.cpp, строка 366 · function

```
void UChaosPathedMovementDebugDrawComponent::DestroyProgressPreviewMeshComp()
```

AST · строки 366–373

```
368 Если (ProgressPreviewMeshComp)
370   Вызывает ProgressPreviewMeshComp->DestroyComponent()
371   Записывает в ProgressPreviewMeshComp значение nullptr
```

<a id="sym-223033"></a>

## UChaosPathedMovementDebugDrawComponent::GetOwnerMeshRoot

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementDebugDrawComponent.cpp, строка 375 · function

```
UMeshComponent * UChaosPathedMovementDebugDrawComponent::GetOwnerMeshRoot() const
```

AST · строки 375–382

```
377 Если (AActor* Owner = GetOwner())
379   Возвращает Cast<UMeshComponent>(Owner->GetRootComponent())
381 Возвращает nullptr
```

<a id="sym-223034"></a>

## UChaosPathedMovementDebugDrawComponent::GetMoverComponent

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementDebugDrawComponent.cpp, строка 384 · function

```
UMoverComponent * UChaosPathedMovementDebugDrawComponent::GetMoverComponent() const
```

AST · строки 384–388

```
386 Объявляет — AActor* OwnerActor = GetOwner();
387 Возвращает OwnerActor ? OwnerActor->FindComponentByClass<UMoverComponent>() : nullptr
```

<a id="sym-223035"></a>

## UChaosPathedMovementDebugDrawComponent::HandleObjectPropertyChanged

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementDebugDrawComponent.cpp, строка 391 · function

```
void UChaosPathedMovementDebugDrawComponent::HandleObjectPropertyChanged(UObject * Object,FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 391–398

```
393 Если (UMeshComponent* MeshComponent = Cast<UMeshComponent>(Object); MeshComponent && MeshComponent == GetOwner()->GetRootComponent())
396   Вызывает UpdatePreviewMeshComp()
```

<a id="sym-223036"></a>

## UChaosPathedMovementMode::UChaosPathedMovementMode

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementMode.cpp, строка 28 · function

```
UChaosPathedMovementMode::UChaosPathedMovementMode(const FObjectInitializer & ObjectInitializer)
```

AST · строки 28–34

```
28 Инициализирует — : Super(ObjectInitializer)
30 Записывает в bSupportsAsync значение true
33 Вызывает SetDefaultJointConstraintProperties()
```

<a id="sym-223037"></a>

## UChaosPathedMovementMode::OnRegistered

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementMode.cpp, строка 36 · function

```
void UChaosPathedMovementMode::OnRegistered(const FName ModeName,const FMoverSimContext & SimContext)
```

AST · строки 36–50

```
38 Вызывает Chaos::EnsureIsInGameThreadContext()
40 Вызывает Super::OnRegistered(ModeName, SimContext)
42 Если (const UChaosMoverSimulation* Sim = GetSimulation())
44   Записывает в bIsUsingAsyncPhysics значение Sim->IsUsingAsyncPhysics()
47 Вызывает InitializePath()
49 Вызывает ImmediatePhysics::UpdateJointSettingsFromConstraintProfile(JointConstraintProperties, JointSettings)
```

<a id="sym-223038"></a>

## UChaosPathedMovementMode::MakeChangeTime

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementMode.cpp, строка 52 · function

```
FMoverTime UChaosPathedMovementMode::MakeChangeTime(const FMoverTimeStep & TimeStep) const
```

AST · строки 52–58

```
54 Объявляет — FMoverTime T;
55 Записывает в T.FrameCount значение bIsUsingAsyncPhysics ? TimeStep.ServerFrame : INDEX_NONE
56 Записывает в T.TimeMs значение TimeStep.BaseSimTimeMs
57 Возвращает T
```

<a id="sym-223039"></a>

## UChaosPathedMovementMode::ShouldUseConstraint

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementMode.cpp, строка 60 · function

```
bool UChaosPathedMovementMode::ShouldUseConstraint() const
```

AST · строки 60–63

```
62 Возвращает bUseJointConstraint
```

<a id="sym-223040"></a>

## UChaosPathedMovementMode::GetConstraintSettings

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementMode.cpp, строка 65 · function

```
const Chaos::FPBDJointSettings & UChaosPathedMovementMode::GetConstraintSettings() const
```

Границы Ctags · строки 65–68

```
67 Возвращает JointSettings
```

<a id="sym-223041"></a>

## UChaosPathedMovementMode::GenerateMove_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementMode.cpp, строка 70 · function

```
void UChaosPathedMovementMode::GenerateMove_Implementation(const FMoverSimContext & SimContext,const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,FProposedMove & OutProposedMove) const
```

AST · строки 70–72

```
71 Пустое тело функции.
```

<a id="sym-223042"></a>

## UChaosPathedMovementMode::SimulationTick_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementMode.cpp, строка 74 · function

```
void UChaosPathedMovementMode::SimulationTick_Implementation(const FSimulationTickParams & Params,FMoverTickEndData & OutputState)
```

AST · строки 74–331

```
76 Вызывает QUICK_SCOPE_CYCLE_COUNTER(ChaosPathedMovementMode_SimulationTick)
78 Вызывает Chaos::EnsureIsInPhysicsThreadContext()
80 Если (!ensureMsgf(Simulation, TEXT("No Simulation set on ChaosPathedMovementMode")))
82   Завершает вызов без значения
86 Объявляет — const FChaosPathedMovementState* FoundPreviousMoveState = Params.StartState.SyncState.SyncStateCollection.FindDataByType<FChaosPathedMovementState>();
87 Объявляет — const FChaosPathedMovementState PreviousMoveState = FoundPreviousMoveState ? *FoundPreviousMoveState : FChaosPathedMovementState();
88 Объявляет — const FChaosMutablePathedMovementProperties& PreviousProperties = PreviousMoveState.PropertiesInEffect;
90 Объявляет — const FChaosPathedMovementInputs* PathedMovementInputs = Params.StartState.InputCmd.InputCollection.FindDataByType<FChaosPathedMovementInputs>();
91 Объявляет — const FChaosMutablePathedMovementProperties& InputProperties = PathedMovementInputs ? PathedMovementInputs->Props : PreviousProperties;
94 Объявляет — FChaosPathedMovementState& OutputPathedMovemenState = OutputState.SyncState.SyncStateCollection.FindOrAddMutableDataByType<FChaosPathedMovementState>();
96 Записывает в OutputPathedMovemenState значение PreviousMoveState
99 Объявляет — float CurrentPathProgress = PreviousMoveState.LastChangePathProgress;
100 Если (PreviousProperties.bWantsToPlay && !PreviousMoveState.bHasFinished)
102   Объявляет — const float PlaybackSpeed = (OneWayPlaybackDuration >= 0.0f) ? (1.0f / OneWayPlaybackDuration) : 0.0f;
103   Объявляет — const float PreviousDirection = PreviousMoveState.bIsPathProgressionIncreasing ? 1.0f : -1.0f;
104   Объявляет — const double FrameDt = Params.TimeStep.StepMs * 0.001;
105   Объявляет — const double Elapsed = PreviousMoveState.LastChangeTime.ElapsedSecondsTo(Params.TimeStep.ToStartTime(), FrameDt);
106   Обновляет CurrentPathProgress операцией += с (float)(Elapsed * PreviousDirection * PlaybackSpeed)
109 Объявляет — bool bReceivedNewStartRequest = false;
112 Если (PathedMovementInputs // ... and we have reached the frame at which they should enter into effect && (Params.TimeStep.ServerFrame >= PathedMovementInputs->LastChangeFrame) // ... and they are different than the ones in effect currently // or the input's MovementStartFrame is later than the output's movement start frame && ((PreviousProperties != PathedMovementInputs->Props) || (PathedMovementInputs->MovementStartFrame > OutputPathedMovemenState.LatestMovementStartFrame)))
121   Записывает в OutputPathedMovemenState.PropertiesInEffect значение PathedMovementInputs->Props
126   Записывает в OutputPathedMovemenState.LastChangePathProgress значение CurrentPathProgress
127   Записывает в OutputPathedMovemenState.LastChangeTime значение MakeChangeTime(Params.TimeStep)
129   Записывает в bReceivedNewStartRequest значение OutputPathedMovemenState.PropertiesInEffect.bWantsToPlay && (!PreviousProperties.bWantsToPlay || PathedMovementInputs->MovementStartFrame > OutputPathedMovemenState.LatestMovementStartFrame)
136 Объявляет — const FChaosMutablePathedMovementProperties& CurrentProperties = OutputPathedMovemenState.PropertiesInEffect;
139 Объявляет — bool bHasJustFinished = false;
140 Объявляет — bool bHasJustBounced = false;
141 Объявляет — bool bJustRestarted = false;
142 Объявляет — bool bWasStoppedJustRequested = PreviousProperties.bWantsToPlay && !CurrentProperties.bWantsToPlay;
145 Объявляет — bool bIsInReverseJustChanged = PreviousProperties.bWantsReversePlayback != CurrentProperties.bWantsReversePlayback;
146 Если (!OutputPathedMovemenState.bHasFinished && bIsInReverseJustChanged)
148   Записывает в OutputPathedMovemenState.bIsPathProgressionIncreasing значение !OutputPathedMovemenState.bIsPathProgressionIncreasing
152 Если (bReceivedNewStartRequest && OutputPathedMovemenState.bHasFinished)
154   Записывает в OutputPathedMovemenState.bHasFinished значение false
156   Записывает в OutputPathedMovemenState.bIsPathProgressionIncreasing значение !CurrentProperties.bWantsReversePlayback
157   Если (CurrentProperties.bWantsOneWayPlayback)
159     Если (CurrentPathProgress == (OutputPathedMovemenState.bIsPathProgressionIncreasing ? 1.0f : 0.0f))
161       Записывает в CurrentPathProgress значение 1.0f - CurrentPathProgress
166 Объявляет — bool bLoopingJustChanged = PreviousProperties.bWantsLoopingPlayback != CurrentProperties.bWantsLoopingPlayback;
167 Если (bLoopingJustChanged && CurrentProperties.bWantsToPlay && OutputPathedMovemenState.bHasFinished)
169   Записывает в OutputPathedMovemenState.bHasFinished значение false
170   Записывает в bJustRestarted значение true
173 Объявляет — float NewPathProgress = CurrentPathProgress;
174 Если (CurrentProperties.bWantsToPlay && (!PreviousMoveState.bHasFinished || bReceivedNewStartRequest))
176   Объявляет — const float PlaybackSpeed = (OneWayPlaybackDuration >= 0.0f) ? (1.0f / FMath::Max(OneWayPlaybackDuration, SMALL_NUMBER)) : 0.0f;
177   Объявляет — const float Direction = OutputPathedMovemenState.bIsPathProgressionIncreasing ? 1.0f : -1.0f;
178   Объявляет — const double FrameDt = Params.TimeStep.StepMs * 0.001;
179   Объявляет — const double Elapsed = OutputPathedMovemenState.LastChangeTime.ElapsedSecondsTo(Params.TimeStep.ToNextTime(), FrameDt);
180   Записывает в NewPathProgress значение OutputPathedMovemenState.LastChangePathProgress + (float)(Elapsed * Direction * PlaybackSpeed)
182   Если (CurrentProperties.bWantsOneWayPlayback)
185     Если (OutputPathedMovemenState.bIsPathProgressionIncreasing)
187       Если (NewPathProgress >= 1.0f)
189         Если (CurrentProperties.bWantsLoopingPlayback)
191           Записывает в NewPathProgress значение FMath::Fmod(NewPathProgress, 1.0f)
192           Записывает в bJustRestarted значение true
193           Записывает в OutputPathedMovemenState.LastChangePathProgress значение NewPathProgress
194           Записывает в OutputPathedMovemenState.LastChangeTime значение MakeChangeTime(Params.TimeStep)
196         Иначе
198           Записывает в NewPathProgress значение 1.0f
199           Записывает в bHasJustFinished значение true
200           Записывает в OutputPathedMovemenState.bHasFinished значение true
201           Записывает в OutputPathedMovemenState.LastChangePathProgress значение NewPathProgress
202           Записывает в OutputPathedMovemenState.LastChangeTime значение MakeChangeTime(Params.TimeStep)
206     Иначе
208       Если (NewPathProgress <= 0.0f)
210         Если (CurrentProperties.bWantsLoopingPlayback)
212           Записывает в NewPathProgress значение 1.0f - FMath::Fmod(-NewPathProgress, 1.0f)
213           Записывает в bJustRestarted значение true
214           Записывает в OutputPathedMovemenState.LastChangePathProgress значение NewPathProgress
215           Записывает в OutputPathedMovemenState.LastChangeTime значение MakeChangeTime(Params.TimeStep)
217         Иначе
219           Записывает в NewPathProgress значение 0.0f
220           Записывает в bHasJustFinished значение true
221           Записывает в OutputPathedMovemenState.bHasFinished значение true
222           Записывает в OutputPathedMovemenState.LastChangePathProgress значение NewPathProgress
223           Записывает в OutputPathedMovemenState.LastChangeTime значение MakeChangeTime(Params.TimeStep)
228   Иначе
231     Если (OutputPathedMovemenState.bIsPathProgressionIncreasing && NewPathProgress >= 1.0f)
233       Если (!CurrentProperties.bWantsReversePlayback || CurrentProperties.bWantsLoopingPlayback)
235         Записывает в OutputPathedMovemenState.bIsPathProgressionIncreasing значение false
236         Записывает в NewPathProgress значение 1.0f - FMath::Fmod(NewPathProgress, 1.0f)
237         Записывает в bHasJustBounced значение true
238         Записывает в OutputPathedMovemenState.LastChangePathProgress значение NewPathProgress
239         Записывает в OutputPathedMovemenState.LastChangeTime значение MakeChangeTime(Params.TimeStep)
241       Иначе
243         Записывает в NewPathProgress значение 1.0f
244         Записывает в bHasJustFinished значение true
245         Записывает в OutputPathedMovemenState.bHasFinished значение true
246         Записывает в OutputPathedMovemenState.LastChangePathProgress значение NewPathProgress
247         Записывает в OutputPathedMovemenState.LastChangeTime значение MakeChangeTime(Params.TimeStep)
250     Иначе
250       Если (!OutputPathedMovemenState.bIsPathProgressionIncreasing && NewPathProgress <= 0.0f)
252         Если (CurrentProperties.bWantsReversePlayback || CurrentProperties.bWantsLoopingPlayback)
254           Записывает в NewPathProgress значение FMath::Fmod(-NewPathProgress, 1.0f)
255           Записывает в bHasJustBounced значение true
256           Записывает в OutputPathedMovemenState.bIsPathProgressionIncreasing значение true
257           Записывает в OutputPathedMovemenState.LastChangePathProgress значение NewPathProgress
258           Записывает в OutputPathedMovemenState.LastChangeTime значение MakeChangeTime(Params.TimeStep)
260         Иначе
262           Записывает в NewPathProgress значение 0.0f
263           Записывает в bHasJustFinished значение true
264           Записывает в OutputPathedMovemenState.bHasFinished значение true
265           Записывает в OutputPathedMovemenState.LastChangePathProgress значение NewPathProgress
266           Записывает в OutputPathedMovemenState.LastChangeTime значение MakeChangeTime(Params.TimeStep)
272 Если (bIsInReverseJustChanged)
274   Вызывает OnInReverseChanging(Params.TimeStep, CurrentProperties.bWantsReversePlayback)
276 Если (bLoopingJustChanged)
278   Вызывает OnLoopingChanging(Params.TimeStep, CurrentProperties.bWantsLoopingPlayback)
280 Объявляет — bool bOneWayJustChanged = CurrentProperties.bWantsOneWayPlayback != PreviousProperties.bWantsOneWayPlayback;
281 Если (bOneWayJustChanged)
283   Вызывает OnOneWayChanging(Params.TimeStep, CurrentProperties.bWantsOneWayPlayback)
286 Если (bReceivedNewStartRequest)
288   Вызывает OnPlaybackStarting(Params.TimeStep)
289   Записывает в OutputPathedMovemenState.LatestMovementStartFrame значение Params.TimeStep.ServerFrame
292 Если ((bWasStoppedJustRequested && !OutputPathedMovemenState.bHasFinished) || bHasJustFinished)
294   Вызывает OnPlaybackStopping(Params.TimeStep, bHasJustFinished)
297 Если (bHasJustBounced)
299   Вызывает OnPlaybackBounced(Params.TimeStep)
302 Объявляет — FMoverDefaultSyncState& OutputDefaultSyncState = OutputState.SyncState.SyncStateCollection.FindOrAddMutableDataByType<FMoverDefaultSyncState>();
304 Объявляет — const FTransform TargetWorldTransform = CalcTargetTransform(NewPathProgress, Simulation->GetMovementBasisTransform());
306 Объявляет — FVector WorldTranslation(TargetWorldTransform.GetTranslation());
307 Объявляет — FRotator WorldRotation(TargetWorldTransform.GetRotation());
309 Вызывает OutputDefaultSyncState.SetTransforms_WorldSpace(WorldTranslation, WorldRotation, FVector::ZeroVector, // Fix this eventually to return the velocity tangential to the path, including due to a change in path basis since last update FVector::ZeroVector, nullptr )
314 Ветка препроцессора — #if WITH_CHAOS_VISUAL_DEBUGGER
315   Если (FChaosVisualDebuggerTrace::IsTracing())
317     Записывает в DebugData.ServerFrame значение Params.TimeStep.ServerFrame
318     Записывает в DebugData.PreSimMoveState значение PreviousMoveState
319     Записывает в DebugData.PostSimMoveState значение OutputPathedMovemenState
320     Объявляет — const FMoverDefaultSyncState* PreviousDefaultSyncState = Params.StartState.SyncState.SyncStateCollection.FindDataByType<FMoverDefaultSyncState>();
321     Записывает в DebugData.PreviousWorldTranslation значение PreviousDefaultSyncState ? PreviousDefaultSyncState->GetTransform_WorldSpace().GetLocation() : FVector::ZeroVector
322     Записывает в DebugData.PreviousWorldRotation значение PreviousDefaultSyncState ? FRotator(PreviousDefaultSyncState->GetTransform_WorldSpace().GetRotation()) : FRotator::ZeroRotator
323     Записывает в DebugData.NewWorldTranslation значение WorldTranslation
324     Записывает в DebugData.NewWorldRotation значение WorldRotation
326     Записывает в UE::ChaosMover::GetDebugSimData(Simulation).FindOrAddMutableDataByType<FChaosPathedMovementModeDebugData>() значение DebugData
328     Вызывает DebugData.Advance()
```

<a id="sym-223043"></a>

## UChaosPathedMovementMode::UsesMovementBasisTransform

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementMode.cpp, строка 333 · function

```
bool UChaosPathedMovementMode::UsesMovementBasisTransform() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 333–336

```
335 Возвращает true
```

<a id="sym-223044"></a>

## UChaosPathedMovementMode::OnPlaybackStarting

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementMode.cpp, строка 338 · function

```
void UChaosPathedMovementMode::OnPlaybackStarting(const FMoverTimeStep & SimTime)
```

AST · строки 338–352

```
341 Если (Simulation)
343   Вызывает Simulation->AddEvent(MakeShared<FPathedMovementStartedEventData>(SimTime))
345   Ветка препроцессора — #if WITH_CHAOS_VISUAL_DEBUGGER
346     Если (FChaosVisualDebuggerTrace::IsTracing())
348       Записывает в DebugData.bPlaybackStartedThisFrame значение true
```

<a id="sym-223045"></a>

## UChaosPathedMovementMode::OnPlaybackStopping

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementMode.cpp, строка 354 · function

```
void UChaosPathedMovementMode::OnPlaybackStopping(const FMoverTimeStep & SimTime,bool bReachedEndOfPlayback)
```

AST · строки 354–369

```
357 Если (Simulation)
359   Вызывает Simulation->AddEvent(MakeShared<FPathedMovementStoppedEventData>(SimTime, bReachedEndOfPlayback))
361   Ветка препроцессора — #if WITH_CHAOS_VISUAL_DEBUGGER
362     Если (FChaosVisualDebuggerTrace::IsTracing())
364       Записывает в DebugData.bPlaybackStoppedThisFrame значение true
365       Записывает в DebugData.bPlaybackReachedEndThisFrame значение bReachedEndOfPlayback
```

<a id="sym-223046"></a>

## UChaosPathedMovementMode::OnPlaybackBounced

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementMode.cpp, строка 371 · function

```
void UChaosPathedMovementMode::OnPlaybackBounced(const FMoverTimeStep & SimTime)
```

AST · строки 371–385

```
374 Если (Simulation)
376   Вызывает Simulation->AddEvent(MakeShared<FPathedMovementBouncedEventData>(SimTime))
378   Ветка препроцессора — #if WITH_CHAOS_VISUAL_DEBUGGER
379     Если (FChaosVisualDebuggerTrace::IsTracing())
381       Записывает в DebugData.bPlaybackBouncedThisFrame значение true
```

<a id="sym-223047"></a>

## UChaosPathedMovementMode::OnInReverseChanging

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementMode.cpp, строка 387 · function

```
void UChaosPathedMovementMode::OnInReverseChanging(const FMoverTimeStep & SimTime,bool bNewInReverse)
```

AST · строки 387–401

```
390 Если (Simulation)
392   Вызывает Simulation->AddEvent(MakeShared<FPathedMovementInReverseChangedEventData>(SimTime, bNewInReverse))
394   Ветка препроцессора — #if WITH_CHAOS_VISUAL_DEBUGGER
395     Если (FChaosVisualDebuggerTrace::IsTracing())
397       Записывает в DebugData.bPlaybackReverseChangedThisFrame значение true
```

<a id="sym-223048"></a>

## UChaosPathedMovementMode::OnLoopingChanging

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementMode.cpp, строка 403 · function

```
void UChaosPathedMovementMode::OnLoopingChanging(const FMoverTimeStep & SimTime,bool bNewLooping)
```

AST · строки 403–417

```
406 Если (Simulation)
408   Вызывает Simulation->AddEvent(MakeShared<FPathedMovementLoopingChangedEventData>(SimTime, bNewLooping))
410   Ветка препроцессора — #if WITH_CHAOS_VISUAL_DEBUGGER
411     Если (FChaosVisualDebuggerTrace::IsTracing())
413       Записывает в DebugData.bPlaybackLoopingChangedThisFrame значение true
```

<a id="sym-223049"></a>

## UChaosPathedMovementMode::OnOneWayChanging

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementMode.cpp, строка 419 · function

```
void UChaosPathedMovementMode::OnOneWayChanging(const FMoverTimeStep & SimTime,bool bNewOneWay)
```

AST · строки 419–433

```
422 Если (Simulation)
424   Вызывает Simulation->AddEvent(MakeShared<FPathedMovementOneWayChangedEventData>(SimTime, bNewOneWay))
426   Ветка препроцессора — #if WITH_CHAOS_VISUAL_DEBUGGER
427     Если (FChaosVisualDebuggerTrace::IsTracing())
429       Записывает в DebugData.bPlaybackOneWayChangedThisFrame значение true
```

<a id="sym-223050"></a>

## UChaosPathedMovementMode::InitializePath

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementMode.cpp, строка 435 · function

```
void UChaosPathedMovementMode::InitializePath()
```

AST · строки 435–446

```
437 Вызывает Chaos::EnsureIsInGameThreadContext()
439 Перебор — for (UChaosPathedMovementPatternBase* Pattern : PathPatterns)
441   Если (Pattern)
443     Вызывает Pattern->InitializePattern(Simulation)
```

<a id="sym-223051"></a>

## UChaosPathedMovementMode::BP_FindPattern

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementMode.cpp, строка 448 · function

```
UChaosPathedMovementPatternBase * UChaosPathedMovementMode::BP_FindPattern(TSubclassOf<UChaosPathedMovementPatternBase> PatternType) const
```

AST · строки 448–459

```
450 Перебор — for (UChaosPathedMovementPatternBase* Pattern : PathPatterns)
452   Если (Pattern && Pattern->IsA(PatternType))
454     Возвращает Pattern
458 Возвращает nullptr
```

<a id="sym-223052"></a>

## UChaosPathedMovementMode::SetOneWayTripDuration_BeginPlayOnly

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementMode.cpp, строка 461 · function

```
void UChaosPathedMovementMode::SetOneWayTripDuration_BeginPlayOnly(float NewDuration)
```

AST · строки 461–472

```
463 Вызывает Chaos::EnsureIsInGameThreadContext()
465 Если (const UMoverComponent* MoverComponent = GetMoverComponent())
467   Если (ensure(!MoverComponent->HasBegunPlay()))
469     Записывает в OneWayPlaybackDuration значение FMath::Max(NewDuration, 0.f)
```

<a id="sym-223053"></a>

## UChaosPathedMovementMode::CalcTargetTransform

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementMode.cpp, строка 474 · function

```
FTransform UChaosPathedMovementMode::CalcTargetTransform(float OverallPathProgress,const FTransform & BasisTransform) const
```

AST · строки 474–503

```
478 Объявляет — FTransform BasisTransformNoScale = BasisTransform;
479 Вызывает BasisTransformNoScale.SetScale3D(FVector(1,1,1))
481 Объявляет — const float EasedPathProgress = FAlphaBlend::AlphaToBlendOption(OverallPathProgress, Easing, CustomEasingCurve);
483 Объявляет — FTransform TargetRelativeTransform = FTransform::Identity;
484 Объявляет — FVector AccumulatedRelativeScale = FVector(1,1,1);
486 Перебор — for (UChaosPathedMovementPatternBase* PathPattern : PathPatterns)
488   Если (PathPattern)
490     Объявляет — const FTransform PatternWorldTransform = PathPattern->CalcTargetTransform(EasedPathProgress, BasisTransformNoScale);
491     Объявляет — const FTransform PatternRelativeTransform = FTransform( BasisTransformNoScale.InverseTransformRotation(PatternWorldTransform.GetRotation()), BasisTransformNoScale.InverseTransformPositionNoScale(PatternWorldTransform.GetLocation()));
494     Вызывает TargetRelativeTransform.Accumulate(PatternRelativeTransform)
495     Обновляет AccumulatedRelativeScale операцией *= с PatternWorldTransform.GetScale3D()
499 Возвращает FTransform( BasisTransformNoScale.TransformRotation(TargetRelativeTransform.GetRotation()), BasisTransformNoScale.TransformPositionNoScale(TargetRelativeTransform.GetLocation()), BasisTransform.GetScale3D() * AccumulatedRelativeScale)
```

<a id="sym-223054"></a>

## UChaosPathedMovementMode::SetDefaultJointConstraintProperties

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementMode.cpp, строка 505 · function

```
void UChaosPathedMovementMode::SetDefaultJointConstraintProperties()
```

AST · строки 505–554

```
507 Записывает в JointConstraintProperties.bLinearBreakable значение false
508 Записывает в JointConstraintProperties.bAngularBreakable значение false
509 Записывает в JointConstraintProperties.bDisableCollision значение true
512 Объявляет — static constexpr float DefaultMaxLinearDistance = 100.f;
513 Записывает в JointConstraintProperties.LinearLimit.XMotion значение LCM_Free
514 Записывает в JointConstraintProperties.LinearLimit.YMotion значение LCM_Free
515 Записывает в JointConstraintProperties.LinearLimit.ZMotion значение LCM_Free
516 Записывает в JointConstraintProperties.LinearLimit.Limit значение DefaultMaxLinearDistance
518 Объявляет — static constexpr float DefaultDriveMaxForce = 5000.f;
521 Объявляет — static constexpr float LinearDriveStiffness = 750.f;
522 Объявляет — static const float LinearDriveCriticalDamping = 2 * FMath::Sqrt(LinearDriveStiffness);
524 Объявляет — FConstraintDrive DefaultLinearDriveConstraint;
525 Записывает в DefaultLinearDriveConstraint.bEnablePositionDrive значение true
526 Записывает в DefaultLinearDriveConstraint.bEnableVelocityDrive значение true
527 Записывает в DefaultLinearDriveConstraint.Stiffness значение LinearDriveStiffness
528 Записывает в DefaultLinearDriveConstraint.Damping значение LinearDriveCriticalDamping
529 Записывает в DefaultLinearDriveConstraint.MaxForce значение DefaultDriveMaxForce
531 Записывает в JointConstraintProperties.LinearDrive.XDrive значение DefaultLinearDriveConstraint
532 Записывает в JointConstraintProperties.LinearDrive.YDrive значение DefaultLinearDriveConstraint
533 Записывает в JointConstraintProperties.LinearDrive.ZDrive значение DefaultLinearDriveConstraint
536 Объявляет — static constexpr float DefaultAngularLimitDegrees = 15.f;
537 Записывает в JointConstraintProperties.ConeLimit.Swing1Motion значение ACM_Free
538 Записывает в JointConstraintProperties.ConeLimit.Swing1LimitDegrees значение DefaultAngularLimitDegrees
539 Записывает в JointConstraintProperties.ConeLimit.Swing2Motion значение ACM_Free
540 Записывает в JointConstraintProperties.ConeLimit.Swing2LimitDegrees значение DefaultAngularLimitDegrees
541 Записывает в JointConstraintProperties.TwistLimit.TwistMotion значение ACM_Free
542 Записывает в JointConstraintProperties.TwistLimit.TwistLimitDegrees значение DefaultAngularLimitDegrees
545 Объявляет — static constexpr float AngularDriveStiffness = 1500.f;
546 Объявляет — static const float AngularDriveCriticalDamping = 2 * FMath::Sqrt(AngularDriveStiffness);
548 Записывает в JointConstraintProperties.AngularDrive.AngularDriveMode значение EAngularDriveMode::SLERP
549 Записывает в JointConstraintProperties.AngularDrive.SlerpDrive.bEnablePositionDrive значение true
550 Записывает в JointConstraintProperties.AngularDrive.SlerpDrive.bEnableVelocityDrive значение true
551 Записывает в JointConstraintProperties.AngularDrive.SlerpDrive.Stiffness значение AngularDriveStiffness
552 Записывает в JointConstraintProperties.AngularDrive.SlerpDrive.Damping значение AngularDriveCriticalDamping
553 Записывает в JointConstraintProperties.AngularDrive.SlerpDrive.MaxForce значение DefaultDriveMaxForce
```

<a id="sym-223055"></a>

## GetOwnerActorsRootComponent

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementMode.cpp, строка 558 · function

```
TComponentType * GetOwnerActorsRootComponent(const UActorComponent * ActorComponent)
```

AST · строки 558–594

```
560 Если (!ActorComponent)
562   Возвращает nullptr
565 Объявляет — const AActor* OuterActor = ActorComponent ? ActorComponent->GetTypedOuter<AActor>() : nullptr;
566 Если (OuterActor)
568   Возвращает Cast<TComponentType>(OuterActor->GetRootComponent())
570 Иначе
570   Если (UBlueprintGeneratedClass* OuterBlueprintGeneratedClass = ActorComponent->GetTypedOuter<UBlueprintGeneratedClass>())
572     Объявляет — TArray<const UBlueprintGeneratedClass*> BlueprintClasses;
573     Вызывает UBlueprintGeneratedClass::GetGeneratedClassesHierarchy(OuterBlueprintGeneratedClass, BlueprintClasses)
574     Перебор — for (const UBlueprintGeneratedClass* BPGClass : BlueprintClasses)
576       Если (BPGClass && BPGClass->SimpleConstructionScript)
578         Объявляет — const TArray<USCS_Node*>& ActorBlueprintNodes = BPGClass->SimpleConstructionScript->GetAllNodes();
579         Перебор — for (USCS_Node* Node : ActorBlueprintNodes)
581           Если (Node->IsRootNode() && Node->ComponentClass && Node->ComponentClass->IsChildOf(USceneComponent::StaticClass()))
583             Если (TComponentType* CastRootComponent = Cast<TComponentType>(Node->GetActualComponentTemplate(OuterBlueprintGeneratedClass)))
585               Возвращает CastRootComponent
593 Возвращает nullptr
```

<a id="sym-223056"></a>

## UChaosPathedMovementMode::IsDataValid

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementMode.cpp, строка 596 · function

```
EDataValidationResult UChaosPathedMovementMode::IsDataValid(FDataValidationContext & Context) const
```

AST · строки 596–638

```
598 Объявляет — EDataValidationResult Result = Super::IsDataValid(Context);
611 Объявляет — const UMoverComponent* MoverComponent = GetMoverComponent();
612 Если (!MoverComponent)
614   Возвращает Result
618 Если (const USceneComponent* RootSceneComponent = GetOwnerActorsRootComponent<USceneComponent>(MoverComponent))
621   Объявляет — const UPrimitiveComponent* RootPrimitiveComponent = Cast<UPrimitiveComponent>(RootSceneComponent);
623   Если (!RootPrimitiveComponent)
625     Вызывает Context.AddError(FText::Format(LOCTEXT("RootNotPrimitiveComponent", "The root component {0} of an actor using a {1} must be a primitive component"), FText::FromString(GetNameSafe(RootSceneComponent)), FText::FromString(GetClass()->GetName())))
627   Иначе
627     Если (!RootPrimitiveComponent->BodyInstance.bSimulatePhysics)
629       Вызывает Context.AddWarning(FText::Format(LOCTEXT("SuspiciousSimulatingPhysics", "The root component {0} of an actor using a {1} is not simulating physics, its mover component may not work correctly"), FText::FromString(GetNameSafe(RootSceneComponent)), FText::FromString(GetClass()->GetName())))
631     Иначе
631       Если (!bUseJointConstraint && !RootPrimitiveComponent->BodyInstance.bUpdateKinematicFromSimulation)
633         Вызывает Context.AddError(FText::Format(LOCTEXT("InvalidUpdateKinematicFromSimulation", "The root component {0} of an actor using a {1} will be moved kinematically, it needs to have Update Kinematic From Simulation checked in its Physics properties"), FText::FromString(GetNameSafe(RootSceneComponent)), FText::FromString(GetClass()->GetName())))
637 Возвращает Result
```

<a id="sym-223057"></a>

## UChaosPathedMovementMode::PostSimulationTick_Async

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementMode.cpp, строка 645 · function

```
void UChaosPathedMovementMode::PostSimulationTick_Async(FChaosMoverPostSimContext & Context)
```

AST · строки 645–683

```
647 Вызывает QUICK_SCOPE_CYCLE_COUNTER(ChaosPathedMovementMode_PostSimulationTick)
649 Если (!Simulation)
651   Завершает вызов без значения
654 Объявляет — Chaos::FPBDJointConstraintHandle* ActuationConstraintHandle = Simulation->GetActuationConstraintHandle();
655 Если (!ActuationConstraintHandle)
657   Завершает вызов без значения
660 Если (ShouldUseConstraint())
662   Вызывает Simulation->EnableActuationConstraint()
664   Если (!Simulation->IsControlledParticleDynamic())
666     Вызывает Simulation->SetControlledParticleDynamic()
669   Вызывает ActuationConstraintHandle->SetSettings(GetConstraintSettings())
671 Иначе
673   Если (!Simulation->IsControlledParticleKinematic())
675     Вызывает Simulation->SetControlledParticleKinematic()
679 Объявляет — const FMoverDefaultSyncState* PostSimDefaultSyncState = Context.OutputData.SyncState.SyncStateCollection.FindDataByType<FMoverDefaultSyncState>();
681 Вызывает check(PostSimDefaultSyncState)
682 Вызывает Simulation->SetActuationTargetTransform(PostSimDefaultSyncState->GetTransform_WorldSpace())
```

<a id="sym-223058"></a>

## UChaosPathedMovementPatternBase::InitializePattern

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementPatternBase.cpp, строка 12 · function

```
void UChaosPathedMovementPatternBase::InitializePattern(UChaosMoverSimulation * InSimulation)
```

Выполняет присваивание Simulation из InSimulation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 12–15

```
14 Записывает в Simulation значение InSimulation
```

<a id="sym-223059"></a>

## ApplyAxisMask

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementPatternBase.cpp, строка 18 · function

```
T ApplyAxisMask(const T & Unmasked,EChaosPatternAxisMaskFlags Flags,float MaskedValue=0.f)
```

AST · строки 18–34

```
20 Объявляет — T MaskedResult = Unmasked;
21 Если (EnumHasAnyFlags(Flags, EChaosPatternAxisMaskFlags::X))
23   Записывает в MaskedResult.X значение MaskedValue
25 Если (EnumHasAnyFlags(Flags, EChaosPatternAxisMaskFlags::Y))
27   Записывает в MaskedResult.Y значение MaskedValue
29 Если (EnumHasAnyFlags(Flags, EChaosPatternAxisMaskFlags::Z))
31   Записывает в MaskedResult.Z значение MaskedValue
33 Возвращает MaskedResult
```

<a id="sym-223060"></a>

## ApplyAxisMask

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementPatternBase.cpp, строка 37 · function

```
FRotator ApplyAxisMask(const FRotator & Unmasked,EChaosPatternAxisMaskFlags Flags,float MaskedValue)
```

AST · строки 37–53

```
39 Объявляет — FRotator MaskedResult = Unmasked;
40 Если (EnumHasAnyFlags(Flags, EChaosPatternAxisMaskFlags::X))
42   Записывает в MaskedResult.Roll значение MaskedValue
44 Если (EnumHasAnyFlags(Flags, EChaosPatternAxisMaskFlags::Y))
46   Записывает в MaskedResult.Pitch значение MaskedValue
48 Если (EnumHasAnyFlags(Flags, EChaosPatternAxisMaskFlags::Z))
50   Записывает в MaskedResult.Yaw значение MaskedValue
52 Возвращает MaskedResult
```

<a id="sym-223061"></a>

## UChaosPathedMovementPatternBase::ConvertPathToPatternProgress

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementPatternBase.cpp, строка 55 · function

```
float UChaosPathedMovementPatternBase::ConvertPathToPatternProgress(float OverallPathProgress) const
```

AST · строки 55–139

```
58 Если (NumLoopsPerPath <= 0 || StartAtPathProgress >= EndAtPathProgress || OverallPathProgress < StartAtPathProgress)
60   Возвращает -1.0f
64 Объявляет — const float PathProgressSinceStart = FMath::Min(EndAtPathProgress, OverallPathProgress) - StartAtPathProgress;
65 Объявляет — const float PathProgressPerPatternLoop = (EndAtPathProgress - StartAtPathProgress) / NumLoopsPerPath;
66 Объявляет — float CurLoopPathProgress = FMath::Fmod(PathProgressSinceStart, PathProgressPerPatternLoop);
67 Если (FMath::IsNearlyZero(CurLoopPathProgress) && PathProgressSinceStart > UE_SMALL_NUMBER)
70   Записывает в CurLoopPathProgress значение PathProgressPerPatternLoop
74 Объявляет — const float t = CurLoopPathProgress / PathProgressPerPatternLoop;
76 Если (bBounceAtEnds)
79   Если (!IsOneWay)
86     Объявляет — const float Leg1End = (1.f - LoopOffset) * 0.5f;
87     Объявляет — const float Leg2End = (2.f - LoopOffset) * 0.5f;
88     Если (t <= Leg1End)
90       Возвращает LoopOffset + 2.f * t
92     Иначе
92       Если (t <= Leg2End)
94         Возвращает 2.f - LoopOffset - 2.f * t
96       Иначе
98         Возвращает 2.f * t - 2.f + LoopOffset
101   Иначе
105     Если (t <= 0.5f)
107       Возвращает LoopOffset + 2.f * t * (1.f - LoopOffset)
109     Иначе
111       Возвращает LoopOffset + 2.f * (1.f - t) * (1.f - LoopOffset)
117 Если (!IsOneWay)
120   Обновляет CurLoopPathProgress операцией *= с 2.f
121   Объявляет — const float ReversePathProgress = CurLoopPathProgress - PathProgressPerPatternLoop;
122   Если (ReversePathProgress > 0.f)
124     Записывает в CurLoopPathProgress значение PathProgressPerPatternLoop - ReversePathProgress
129 Объявляет — const float PatternProgress = CurLoopPathProgress / PathProgressPerPatternLoop;
130 Объявляет — const float OffsettedPatternProgress = PatternProgress + LoopOffset;
131 Объявляет — float FinalPatternProgress = FMath::Fmod(OffsettedPatternProgress, 1.0f);
132 Если (FMath::IsNearlyZero(FinalPatternProgress) && OffsettedPatternProgress > UE_SMALL_NUMBER)
135   Записывает в FinalPatternProgress значение 1.0f
138 Возвращает FinalPatternProgress
```

<a id="sym-223062"></a>

## UChaosPathedMovementPatternBase::ConvertPatternToPathProgress

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementPatternBase.cpp, строка 141 · function

```
float UChaosPathedMovementPatternBase::ConvertPatternToPathProgress(float FinalPatternProgress) const
```

AST · строки 141–185

```
143 Если (NumLoopsPerPath <= 0 || StartAtPathProgress >= EndAtPathProgress)
145   Возвращает -1.0f
148 Объявляет — const float PathProgressPerPatternLoop = (EndAtPathProgress - StartAtPathProgress) / NumLoopsPerPath;
150 Если (bBounceAtEnds)
153   Объявляет — float t;
154   Если (!IsOneWay)
157     Записывает в t значение FMath::Clamp((FMath::Clamp(FinalPatternProgress, LoopOffset, 1.0f) - LoopOffset) * 0.5f, 0.f, (1.f - LoopOffset) * 0.5f)
159   Иначе
161     Объявляет — const float Denom = 2.f * (1.f - LoopOffset);
162     Записывает в t значение FMath::IsNearlyZero(Denom) ? 0.f : FMath::Clamp((FMath::Clamp(FinalPatternProgress, LoopOffset, 1.0f) - LoopOffset) / Denom, 0.f, 0.5f)
165   Возвращает FMath::Clamp(StartAtPathProgress + t * PathProgressPerPatternLoop, 0.0f, 1.0f)
169 Объявляет — const float PatternProgressOffsetRemoved = FMath::Clamp(FinalPatternProgress, 0.0f, 1.0f) - LoopOffset;
170 Объявляет — float PatternProgress = FMath::Fmod(PatternProgressOffsetRemoved, 1.0f);
171 Если (PatternProgress < 0.f)
171   Обновляет PatternProgress операцией += с 1.f
172 Если (FMath::IsNearlyZero(PatternProgress) && PatternProgressOffsetRemoved > UE_SMALL_NUMBER)
175   Записывает в PatternProgress значение 1.0f
178 Объявляет — float CurLoopPathProgress = PatternProgress * PathProgressPerPatternLoop;
179 Если (!IsOneWay)
181   Обновляет CurLoopPathProgress операцией /= с 2.f
184 Возвращает FMath::Clamp(StartAtPathProgress + CurLoopPathProgress, 0.0f, 1.0f)
```

<a id="sym-223063"></a>

## UChaosPathedMovementPatternBase::CalcTargetTransform

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementPatternBase.cpp, строка 187 · function

```
FTransform UChaosPathedMovementPatternBase::CalcTargetTransform(float OverallPathProgress,const FTransform & BasisTransform) const
```

AST · строки 187–195

```
189 Объявляет — float PatternProgress = ConvertPathToPatternProgress(OverallPathProgress);
190 Если (PatternProgress >= 0.0f)
192   Записывает в PatternProgress значение FAlphaBlend::AlphaToBlendOption(PatternProgress, Easing, CustomEasingCurve)
194 Возвращает CalcMaskedTargetTransform(PatternProgress, BasisTransform)
```

<a id="sym-223064"></a>

## UChaosPathedMovementPatternBase::CalcMaskedTargetTransform

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementPatternBase.cpp, строка 197 · function

```
FTransform UChaosPathedMovementPatternBase::CalcMaskedTargetTransform(float PatternProgress,const FTransform & BasisTransform) const
```

AST · строки 197–215

```
199 Если (PatternProgress < 0.0f)
201   Возвращает BasisTransform
204 Объявляет — const FTransform UnmaskedTarget = CalcUnmaskedTargetTransform(PatternProgress, BasisTransform);
206 Если (bOrientComponentToPath)
211 Объявляет — const FVector TargetLocation = ApplyAxisMask(UnmaskedTarget.GetLocation(), (EChaosPatternAxisMaskFlags)TranslationMasks);
212 Объявляет — const FRotator TargetRotation = ApplyAxisMask(UnmaskedTarget.GetRotation().Rotator(), (EChaosPatternAxisMaskFlags)RotationMasks);
213 Объявляет — const FVector TargetScale = ApplyAxisMask(UnmaskedTarget.GetScale3D(), (EChaosPatternAxisMaskFlags)ScaleMasks, 1.f);
214 Возвращает FTransform(TargetRotation, TargetLocation, TargetScale)
```

<a id="sym-223065"></a>

## UChaosPathedMovementPatternBase::GetMovementMode

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementPatternBase.cpp, строка 217 · function

```
UChaosPathedMovementMode & UChaosPathedMovementPatternBase::GetMovementMode() const
```

Границы Ctags · строки 217–222

```
219 Объявляет — UChaosPathedMovementMode* OuterMode = GetOuterUChaosPathedMovementMode();
220 Вызывает check(OuterMode)
221 Возвращает *OuterMode
```

<a id="sym-223066"></a>

## FChaosMutablePathedMovementProperties::NetSerialize

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementTypes.cpp, строка 7 · function

```
void FChaosMutablePathedMovementProperties::NetSerialize(FArchive & Ar)
```

AST · строки 7–13

```
9 Вызывает Ar.SerializeBits(&bWantsToPlay, 1)
10 Вызывает Ar.SerializeBits(&bWantsReversePlayback, 1)
11 Вызывает Ar.SerializeBits(&bWantsLoopingPlayback, 1)
12 Вызывает Ar.SerializeBits(&bWantsOneWayPlayback, 1)
```

<a id="sym-223067"></a>

## FChaosMutablePathedMovementProperties::ToString

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementTypes.cpp, строка 15 · function

```
void FChaosMutablePathedMovementProperties::ToString(FAnsiStringBuilderBase & Out) const
```

AST · строки 15–21

```
17 Вызывает Out.Appendf("Wants to Play Path: %hs | ", *LexToString(bWantsToPlay))
18 Вызывает Out.Appendf("Wants Reverse Playback: %hs | ", *LexToString(bWantsReversePlayback))
19 Вызывает Out.Appendf("Wants Looping Playback: %hs | ", *LexToString(bWantsLoopingPlayback))
20 Вызывает Out.Appendf("Wants One Way Playback: %hs\n", *LexToString(bWantsOneWayPlayback))
```

<a id="sym-223068"></a>

## FChaosMutablePathedMovementProperties::operator ==

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementTypes.cpp, строка 23 · function

```
bool FChaosMutablePathedMovementProperties::operator ==(const FChaosMutablePathedMovementProperties & Other) const
```

AST · строки 23–30

```
25 Возвращает bWantsToPlay == Other.bWantsToPlay && bWantsReversePlayback == Other.bWantsReversePlayback && bWantsLoopingPlayback == Other.bWantsLoopingPlayback && bWantsOneWayPlayback == Other.bWantsOneWayPlayback
```

<a id="sym-223069"></a>

## FChaosPathedMovementInputs::NetSerialize

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementTypes.cpp, строка 32 · function

```
bool FChaosPathedMovementInputs::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 32–42

```
34 Вызывает Super::NetSerialize(Ar, Map, bOutSuccess)
36 Операция — Ar << MovementStartFrame
37 Операция — Ar << LastChangeFrame
38 Вызывает Props.NetSerialize(Ar)
40 Записывает в bOutSuccess значение true
41 Возвращает true
```

<a id="sym-223070"></a>

## FChaosPathedMovementInputs::ToString

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementTypes.cpp, строка 44 · function

```
void FChaosPathedMovementInputs::ToString(FAnsiStringBuilderBase & Out) const
```

AST · строки 44–49

```
46 Вызывает Props.ToString(Out)
47 Вызывает Out.Appendf("Movement Start Frame: %d\n", MovementStartFrame)
48 Вызывает Out.Appendf("Last Change Frame: %d\n", LastChangeFrame)
```

<a id="sym-223071"></a>

## FChaosPathedMovementInputs::ShouldReconcile

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementTypes.cpp, строка 51 · function

```
bool FChaosPathedMovementInputs::ShouldReconcile(const FMoverDataStructBase & AuthorityState) const
```

AST · строки 51–55

```
53 Объявляет — const FChaosPathedMovementInputs& TypedAuthority = static_cast<const FChaosPathedMovementInputs&>(AuthorityState);
54 Возвращает Props != TypedAuthority.Props
```

<a id="sym-223072"></a>

## FChaosPathedMovementInputs::Interpolate

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementTypes.cpp, строка 57 · function

```
void FChaosPathedMovementInputs::Interpolate(const FMoverDataStructBase & From,const FMoverDataStructBase & To,float Pct)
```

AST · строки 57–67

```
59 Если (Pct < .5f)
61   Записывает в *this значение static_cast<const FChaosPathedMovementInputs&>(From)
63 Иначе
65   Записывает в *this значение static_cast<const FChaosPathedMovementInputs&>(To)
```

<a id="sym-223073"></a>

## FChaosPathedMovementInputs::Merge

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementTypes.cpp, строка 69 · function

```
void FChaosPathedMovementInputs::Merge(const FMoverDataStructBase & From)
```

AST · строки 69–73

```
71 Объявляет — const FChaosPathedMovementInputs& TypedFrom = static_cast<const FChaosPathedMovementInputs&>(From);
```

<a id="sym-223074"></a>

## FChaosPathedMovementState::NetSerialize

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementTypes.cpp, строка 75 · function

```
bool FChaosPathedMovementState::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 75–121

```
77 Вызывает Super::NetSerialize(Ar, Map, bOutSuccess)
79 Объявляет — static FChaosPathedMovementState Defaults;
81 Объявляет — bool HasLastChangePathProgress;
82 Объявляет — bool HasLatestMovementStartFrame;
83 Объявляет — bool HasLastChangeTime;
85 Если (Ar.IsSaving())
87   Записывает в HasLastChangePathProgress значение LastChangePathProgress != Defaults.LastChangePathProgress
88   Записывает в HasLatestMovementStartFrame значение LatestMovementStartFrame != Defaults.LatestMovementStartFrame
92   Записывает в HasLastChangeTime значение LastChangeTime.FrameCount != Defaults.LastChangeTime.FrameCount
94 Иначе
97   Записывает в *this значение Defaults
100 Вызывает Ar.SerializeBits(&HasLastChangePathProgress, 1)
101 Вызывает Ar.SerializeBits(&HasLatestMovementStartFrame, 1)
102 Вызывает Ar.SerializeBits(&HasLastChangeTime, 1)
103 Вызывает Ar.SerializeBits(&bIsPathProgressionIncreasing, 1)
104 Вызывает Ar.SerializeBits(&bHasFinished, 1)
105 Вызывает PropertiesInEffect.NetSerialize(Ar)
107 Если (HasLastChangePathProgress)
109   Операция — Ar << LastChangePathProgress
111 Если (HasLatestMovementStartFrame)
113   Операция — Ar << LatestMovementStartFrame
115 Если (HasLastChangeTime)
117   Операция — Ar << LastChangeTime.FrameCount
120 Возвращает true
```

<a id="sym-223075"></a>

## FChaosPathedMovementState::ToString

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementTypes.cpp, строка 123 · function

```
void FChaosPathedMovementState::ToString(FAnsiStringBuilderBase & Out) const
```

AST · строки 123–133

```
125 Вызывает FMoverDataStructBase::ToString(Out)
127 Вызывает Out.Appendf("Last Change Path Progress: %.5f | ", LastChangePathProgress)
128 Вызывает Out.Appendf("Last Change Time: %s | ", *LastChangeTime.ToString())
129 Вызывает Out.Appendf("Latest Movement Start Frame: %d | ", LatestMovementStartFrame)
130 Вызывает Out.Appendf("Is Path Progress Increasing: %s | ", bIsPathProgressionIncreasing ? TEXT("True") : TEXT("False"))
131 Вызывает Out.Appendf("Has Finished: %s | ", bHasFinished ? TEXT("True") : TEXT("False"))
132 Вызывает PropertiesInEffect.ToString(Out)
```

<a id="sym-223076"></a>

## FChaosPathedMovementState::ShouldReconcile

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementTypes.cpp, строка 135 · function

```
bool FChaosPathedMovementState::ShouldReconcile(const FMoverDataStructBase & AuthorityState) const
```

AST · строки 135–152

```
137 Объявляет — const FChaosPathedMovementState& TypedAuthority = static_cast<const FChaosPathedMovementState&>(AuthorityState);
139 Объявляет — static constexpr float PathProgressTolerance = 1e-4f;
141 Если (PropertiesInEffect != TypedAuthority.PropertiesInEffect || LatestMovementStartFrame != TypedAuthority.LatestMovementStartFrame || LastChangeTime.FrameCount != TypedAuthority.LastChangeTime.FrameCount || bIsPathProgressionIncreasing != TypedAuthority.bIsPathProgressionIncreasing || bHasFinished != TypedAuthority.bHasFinished || !FMath::IsNearlyEqual(LastChangePathProgress, TypedAuthority.LastChangePathProgress, PathProgressTolerance))
148   Возвращает true
151 Возвращает false
```

<a id="sym-223077"></a>

## FChaosPathedMovementState::Interpolate

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementTypes.cpp, строка 154 · function

```
void FChaosPathedMovementState::Interpolate(const FMoverDataStructBase & From,const FMoverDataStructBase & To,float Pct)
```

AST · строки 154–165

```
156 Объявляет — const FChaosPathedMovementState& TypedFrom = static_cast<const FChaosPathedMovementState&>(From);
157 Объявляет — const FChaosPathedMovementState& TypedTo = static_cast<const FChaosPathedMovementState&>(To);
159 Записывает в PropertiesInEffect значение (Pct < .5f) ? TypedFrom.PropertiesInEffect : TypedTo.PropertiesInEffect
160 Записывает в LatestMovementStartFrame значение (Pct < .5f) ? TypedFrom.LatestMovementStartFrame : TypedTo.LatestMovementStartFrame
161 Записывает в LastChangeTime значение (Pct < .5f) ? TypedFrom.LastChangeTime : TypedTo.LastChangeTime
162 Записывает в LastChangePathProgress значение FMath::Lerp(TypedFrom.LastChangePathProgress, TypedTo.LastChangePathProgress, Pct)
163 Записывает в bIsPathProgressionIncreasing значение (Pct < .5f) ? TypedFrom.bIsPathProgressionIncreasing : TypedTo.bIsPathProgressionIncreasing
164 Записывает в bHasFinished значение (Pct < .5f) ? TypedFrom.bHasFinished : TypedTo.bHasFinished
```

<a id="sym-223078"></a>

## FChaosPathedMovementModeDebugData::Clone

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementTypes.cpp, строка 167 · function

```
FMoverDataStructBase * FChaosPathedMovementModeDebugData::Clone() const
```

AST · строки 167–171

```
169 Объявляет — FChaosPathedMovementModeDebugData* CopyPtr = new FChaosPathedMovementModeDebugData(*this);
170 Возвращает CopyPtr
```

<a id="sym-223079"></a>

## FChaosPathedMovementModeDebugData::GetScriptStruct

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPathedMovementTypes.cpp, строка 173 · function

```
UScriptStruct * FChaosPathedMovementModeDebugData::GetScriptStruct() const
```

Возвращает результат StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–176

```
175 Возвращает StaticStruct()
```

<a id="sym-223080"></a>

## UChaosPointMovementPathPattern::InitializePattern

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPointMovementPathPattern.cpp, строка 15 · function

```
void UChaosPointMovementPathPattern::InitializePattern(UChaosMoverSimulation * InSimulation)
```

AST · строки 15–20

```
17 Вызывает Super::InitializePattern(InSimulation)
19 Вызывает RefreshAssignedPointProgress(GetPathBasisTransform())
```

<a id="sym-223081"></a>

## UChaosPointMovementPathPattern::PostEditChangeProperty

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPointMovementPathPattern.cpp, строка 23 · function

```
void UChaosPointMovementPathPattern::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 23–28

```
25 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
27 Вызывает RefreshAssignedPointProgress(GetPathBasisTransform())
```

<a id="sym-223082"></a>

## UChaosPointMovementPathPattern::GetPathBasisTransform

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPointMovementPathPattern.cpp, строка 31 · function

```
FTransform UChaosPointMovementPathPattern::GetPathBasisTransform() const
```

AST · строки 31–49

```
33 Объявляет — FTransform BasisTransform = FTransform::Identity;
34 Если (GetSimulation())
36   Записывает в BasisTransform значение GetSimulation()->GetMovementBasisTransform()
38 Иначе
38   Если (UChaosPathedMovementMode* ChaosPathedMovementMode = Cast<UChaosPathedMovementMode>(GetOuter()))
40     Если (UActorComponent* ActorComponent = ChaosPathedMovementMode->GetMoverComponent())
42       Если (ActorComponent->GetOwner())
44         Записывает в BasisTransform значение ActorComponent->GetOwner()->GetTransform()
48 Возвращает BasisTransform
```

<a id="sym-223083"></a>

## UChaosPointMovementPathPattern::AppendDebugDrawElements

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPointMovementPathPattern.cpp, строка 51 · function

```
void UChaosPointMovementPathPattern::AppendDebugDrawElements(UChaosPathedMovementDebugDrawComponent & DebugDrawComp,FBoxSphereBounds::Builder & InOutDebugBoundsBuilder)
```

AST · строки 51–73

```
53 Если (!PathPoints.IsEmpty())
55   Объявляет — const FTransform& PathBasisTransform = DebugDrawComp.GetOwner()->GetTransform();
57   Объявляет — FVector PreviousPathPointLocation = PathPoints[0].GetWorldTransform(PathBasisTransform).GetLocation();
58   Вызывает DebugDrawComp.DebugSpheres.Emplace(4.f, PreviousPathPointLocation, PatternDebugDrawColor)
59   Обновляет InOutDebugBoundsBuilder операцией += с PreviousPathPointLocation
61   Цикл — for (int PointIndex = 1; PointIndex < PathPoints.Num(); ++PointIndex)
63     Объявляет — const FChaosPointMovementPathPoint& PathPoint = PathPoints[PointIndex];
64     Объявляет — FVector PathPointLocation = PathPoint.GetWorldTransform(PathBasisTransform).GetLocation();
65     Вызывает DebugDrawComp.DebugSpheres.Emplace(4.f, PathPointLocation, PatternDebugDrawColor)
67     Вызывает DebugDrawComp.DebugLines.Emplace(PreviousPathPointLocation, PathPointLocation, PatternDebugDrawColor, 1.f)
68     Записывает в PreviousPathPointLocation значение PathPointLocation
70     Обновляет InOutDebugBoundsBuilder операцией += с PathPointLocation
```

<a id="sym-223084"></a>

## FChaosPointMovementPathPoint::GetWorldTransform

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPointMovementPathPattern.cpp, строка 75 · function

```
FTransform FChaosPointMovementPathPoint::GetWorldTransform(const FTransform & BasisTransform) const
```

AST · строки 75–82

```
77 Возвращает FTransform( (EffectiveRotationBasis == EChaosPointMovementLocationBasis::World) ? FRotator(BasedRotation) : FRotator(BasisTransform.TransformRotation(FQuat(BasedRotation))), (EffectiveBasis == EChaosPointMovementLocationBasis::World) ? BasedLocation : BasisTransform.TransformPositionNoScale(BasedLocation), BasisTransform.GetScale3D() )
```

<a id="sym-223085"></a>

## UChaosPointMovementPathPattern::CalcUnmaskedTargetTransform

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPointMovementPathPattern.cpp, строка 84 · function

```
FTransform UChaosPointMovementPathPattern::CalcUnmaskedTargetTransform(float PatternProgress,const FTransform & BasisTransform) const
```

AST · строки 84–132

```
87 Если (!PathPoints.IsEmpty())
89   Если (PatternProgress < SMALL_NUMBER)
91     Возвращает PathPoints[0].GetWorldTransform(BasisTransform)
93   Иначе
96     Объявляет — int32 DestPointIdx = 0;
97     Цикл — for (; DestPointIdx < PathPoints.Num() && PathPoints[DestPointIdx].Progress < PatternProgress; ++DestPointIdx)
99     Если (PathPoints.IsValidIndex(DestPointIdx))
101       Объявляет — const FChaosPointMovementPathPoint& NextPoint = PathPoints[DestPointIdx];
102       Объявляет — FChaosPointMovementPathPoint PrevPoint;
103       Если (DestPointIdx > 0)
105         Записывает в PrevPoint значение PathPoints[DestPointIdx - 1]
107       Иначе
109         Записывает в PrevPoint.BasedLocation значение BasisTransform.GetLocation()
110         Записывает в PrevPoint.BasedRotation значение BasisTransform.GetRotation()
111         Записывает в PrevPoint.EffectiveBasis значение EChaosPointMovementLocationBasis::World
112         Записывает в PrevPoint.EffectiveRotationBasis значение EChaosPointMovementLocationBasis::World
115       Объявляет — const float ProgressSinceLastPoint = PatternProgress - PrevPoint.Progress;
116       Объявляет — const float Alpha = (PatternProgress == PrevPoint.Progress) ? 0.0f : ProgressSinceLastPoint / (NextPoint.Progress - PrevPoint.Progress);
117       Объявляет — const FTransform PreviousWorldTransform = PrevPoint.GetWorldTransform(BasisTransform);
118       Объявляет — const FTransform NextWorldTransform = NextPoint.GetWorldTransform(BasisTransform);
119       Объявляет — const FVector TargetWorldLocation = UKismetMathLibrary::VLerp(PreviousWorldTransform.GetLocation(), NextWorldTransform.GetLocation(), Alpha);
120       Объявляет — const FQuat TargetWorldRotation = UKismetMathLibrary::Quat_Slerp(PreviousWorldTransform.GetRotation(), NextWorldTransform.GetRotation(), Alpha);
122       Возвращает FTransform(TargetWorldRotation, TargetWorldLocation, BasisTransform.GetScale3D())
124     Иначе
126       Возвращает PathPoints[PathPoints.Num() - 1].GetWorldTransform(BasisTransform)
131 Возвращает BasisTransform
```

<a id="sym-223086"></a>

## UChaosPointMovementPathPattern::RefreshAssignedPointProgress

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosPointMovementPathPattern.cpp, строка 134 · function

```
void UChaosPointMovementPathPattern::RefreshAssignedPointProgress(const FTransform & PathBasisTransform) const
```

AST · строки 134–271

```
136 Вызывает Chaos::EnsureIsInGameThreadContext()
138 Если (!bHasAssignedPointProgress || !CachedPathBasisTransform.Equals(PathBasisTransform, SMALL_NUMBER))
140   Если (PathPoints.Num() > 0)
142     Объявляет — const FChaosPointMovementPathPoint& FirstPoint = PathPoints[0];
144     Объявляет — EChaosPointMovementLocationBasis LocationBasis = (FirstPoint.Basis != EChaosPointMovementLocationBasis::PreviousPoint) ? PathPoints[0].Basis : EChaosPointMovementLocationBasis::PathOrigin;
145     Объявляет — EChaosPointMovementLocationBasis RotationBasis = (FirstPoint.RotationBasis != EChaosPointMovementLocationBasis::PreviousPoint) ? PathPoints[0].RotationBasis : EChaosPointMovementLocationBasis::PathOrigin;
146     Записывает в FirstPoint.EffectiveBasis значение LocationBasis
147     Записывает в FirstPoint.EffectiveRotationBasis значение RotationBasis
148     Записывает в FirstPoint.BasedLocation значение FirstPoint.Location
149     Записывает в FirstPoint.BasedRotation значение FQuat(FirstPoint.Rotation)
150     Записывает в FirstPoint.PathDistanceFromStart значение 0.0f
152     Объявляет — FTransform PreviousWorldPointTransform = FirstPoint.GetWorldTransform(PathBasisTransform);
154     Записывает в TotalPathDistance значение 0.f
155     Объявляет — int NumCollapsedIntervals = 0;
158     Цикл — for (int PointIndex = 1; PointIndex < PathPoints.Num(); ++PointIndex)
160       Объявляет — const FChaosPointMovementPathPoint& PathPoint = PathPoints[PointIndex];
161       Выбор ветви — switch (PathPoint.Basis)
163         Ветка EChaosPointMovementLocationBasis::PreviousPoint
166           Записывает в PathPoint.BasedLocation значение PreviousWorldPointTransform.TransformPositionNoScale(PathPoint.Location)
167           Если (LocationBasis == EChaosPointMovementLocationBasis::PathOrigin)
171             Записывает в PathPoint.BasedLocation значение PathBasisTransform.InverseTransformPositionNoScale(PathPoint.BasedLocation)
174           Записывает в PathPoint.EffectiveBasis значение LocationBasis
176           Выходит из ближайшего цикла или switch — break;
177         Ветка default
178           Записывает в PathPoint.EffectiveBasis значение PathPoint.Basis
179           Записывает в PathPoint.BasedLocation значение PathPoint.Location
181           Записывает в LocationBasis значение PathPoint.Basis
182           Выходит из ближайшего цикла или switch — break;
185       Выбор ветви — switch (PathPoint.RotationBasis)
187         Ветка EChaosPointMovementLocationBasis::PreviousPoint
188           Записывает в PathPoint.BasedRotation значение PreviousWorldPointTransform.GetRotation() * FQuat(PathPoint.Rotation)
189           Если (RotationBasis == EChaosPointMovementLocationBasis::PathOrigin)
193             Записывает в PathPoint.BasedRotation значение PathBasisTransform.InverseTransformRotation(PathPoint.BasedRotation)
195           Записывает в PathPoint.EffectiveRotationBasis значение RotationBasis
197           Выходит из ближайшего цикла или switch — break;
198         Ветка default
199           Записывает в PathPoint.EffectiveRotationBasis значение PathPoint.RotationBasis
200           Записывает в PathPoint.BasedRotation значение FQuat(PathPoint.Rotation)
202           Записывает в RotationBasis значение PathPoint.RotationBasis
203           Выходит из ближайшего цикла или switch — break;
206       Объявляет — const FTransform CurrentWorldPointTransform = PathPoint.GetWorldTransform(PathBasisTransform);
209       Объявляет — const float DistanceFromPrevious = (CurrentWorldPointTransform.GetLocation() - PreviousWorldPointTransform.GetLocation()).Size();
210       Если (DistanceFromPrevious < SMALL_NUMBER)
212         Операция — NumCollapsedIntervals++
214       Обновляет TotalPathDistance операцией += с DistanceFromPrevious
216       Записывает в PathPoint.PathDistanceFromStart значение TotalPathDistance
218       Записывает в PreviousWorldPointTransform значение CurrentWorldPointTransform
234     Записывает в PathPoints[0].Progress значение 0.0f
235     Объявляет — int NumIntervals = PathPoints.Num() - 1;
236     Если (NumIntervals > 0)
238       Объявляет — float PreviousProgress = 0.0f;
239       Объявляет — float PreviousPathDistance = 0.0f;
240       Объявляет — float TotalProgressOnCollapsedIntervals = FMath::Clamp(float(NumCollapsedIntervals) / float(NumIntervals), 0.0f, 1.0f);
241       Объявляет — float TotalProgressOnSeparatedIntervals = FMath::Clamp(1.0f - TotalProgressOnCollapsedIntervals, 0.0f, 1.0f);
242       Объявляет — float ProgressOnOneCollapsedInterval = (TotalProgressOnCollapsedIntervals > SMALL_NUMBER) ? (1.0f / float(NumIntervals)) : 0.0f;
243       Цикл — for (int PointIndex = 1; PointIndex < PathPoints.Num(); ++PointIndex)
245         Объявляет — const FChaosPointMovementPathPoint& PathPoint = PathPoints[PointIndex];
246         Объявляет — float DistanceOnPathSincePrevious = PathPoint.PathDistanceFromStart - PreviousPathDistance;
247         Если (DistanceOnPathSincePrevious < SMALL_NUMBER)
250           Записывает в PathPoint.Progress значение PreviousProgress + ProgressOnOneCollapsedInterval
252         Иначе
255           Записывает в PathPoint.Progress значение PreviousProgress + UKismetMathLibrary::SafeDivide(DistanceOnPathSincePrevious, TotalPathDistance) * TotalProgressOnSeparatedIntervals
258         Записывает в PathPoint.Progress значение FMath::Clamp(PathPoint.Progress, 0.0f, 1.0f)
259         Записывает в PreviousProgress значение PathPoint.Progress
260         Записывает в PreviousPathDistance значение PathPoint.PathDistanceFromStart
263       Записывает в PathPoints[PathPoints.Num()-1].Progress значение 1.0f
266     Записывает в bHasAssignedPointProgress значение true
270 Записывает в CachedPathBasisTransform значение PathBasisTransform
```

<a id="sym-223087"></a>

## UChaosSplineMovementPathPattern::InitializePattern

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosSplineMovementPathPattern.cpp, строка 12 · function

```
void UChaosSplineMovementPathPattern::InitializePattern(UChaosMoverSimulation * InSimulation)
```

AST · строки 12–33

```
14 Вызывает Super::InitializePattern(InSimulation)
16 Вызывает Chaos::EnsureIsInGameThreadContext()
18 Если (!SplineComp)
20   Объявляет — UChaosPathedMovementMode& MovementMode = GetMovementMode();
21   Если (UMoverComponent* MoverComponent = MovementMode.GetMoverComponent())
23     Если (AActor* OwningActor = MoverComponent->GetOwner(); ensure(OwningActor))
25       Записывает в SplineComp значение Cast<USplineComponent>(SplineComponentRef.GetComponent(OwningActor))
26       Если (!SplineComp)
28         Записывает в SplineComp значение OwningActor->FindComponentByClass<USplineComponent>()
```

<a id="sym-223088"></a>

## UChaosSplineMovementPathPattern::CalcUnmaskedTargetTransform

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/ChaosSplineMovementPathPattern.cpp, строка 35 · function

```
FTransform UChaosSplineMovementPathPattern::CalcUnmaskedTargetTransform(float PatternProgress,const FTransform & BasisTransform) const
```

AST · строки 35–60

```
37 Если (SplineComp)
39   Объявляет — const float SplineLength = SplineComp->GetSplineLength();
41   Объявляет — const bool bHasValidBounds = HasValidBounds();
42   Объявляет — const float SplineStartDist = bHasValidBounds ? SplineLength * LowerBound : 0.f;
43   Объявляет — const float SplineEndDist = bHasValidBounds ? SplineLength * UpperBound : SplineLength;
45   Объявляет — const float DistanceAlongSpline = FMath::Lerp(SplineStartDist, SplineEndDist, PatternProgress);
46   Объявляет — FTransform TargetToSpline = SplineComp->GetTransformAtDistanceAlongSpline(DistanceAlongSpline, ESplineCoordinateSpace::Local, bApplySplineScaling);
48   Если (!bOrientComponentToPath)
50     Вызывает TargetToSpline.SetRotation(FQuat::Identity)
54   Возвращает FTransform( BasisTransform.TransformRotation(TargetToSpline.GetRotation()), BasisTransform.TransformPositionNoScale(TargetToSpline.GetLocation()), TargetToSpline.GetScale3D()* BasisTransform.GetScale3D())
59 Возвращает BasisTransform
```

<a id="sym-223089"></a>

## UChaosPathedMovementReachedEndTransition::UChaosPathedMovementReachedEndTransition

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/Transitions/ChaosPathedMovementReachedEndTransition.cpp, строка 11 · function

```
UChaosPathedMovementReachedEndTransition::UChaosPathedMovementReachedEndTransition(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–17

```
12 Инициализирует — : Super(ObjectInitializer)
14 Записывает в bSupportsAsync значение true
16 Записывает в TransitionToMode значение DefaultModeNames::Falling
```

<a id="sym-223090"></a>

## UChaosPathedMovementReachedEndTransition::Evaluate_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/Transitions/ChaosPathedMovementReachedEndTransition.cpp, строка 19 · function

```
FTransitionEvalResult UChaosPathedMovementReachedEndTransition::Evaluate_Implementation(const FSimulationTickParams & Params) const
```

AST · строки 19–42

```
21 Объявляет — FTransitionEvalResult EvalResult;
23 Если (TransitionToMode.IsNone())
25   Возвращает EvalResult
28 Вызывает check(Simulation)
30 Объявляет — bool IsInPathedMovementMode = (nullptr != Cast<IChaosPathedMovementModeInterface>(Simulation->GetCurrentMovementMode()));
32 Если (IsInPathedMovementMode)
34   Объявляет — const FChaosPathedMovementState* FoundPreSimMoveState = Params.StartState.SyncState.SyncStateCollection.FindDataByType<FChaosPathedMovementState>();
35   Если (FoundPreSimMoveState && FoundPreSimMoveState->bHasFinished)
37     Записывает в EvalResult.NextMode значение TransitionToMode
41 Возвращает EvalResult
```

<a id="sym-223091"></a>

## UChaosPathedMovementReachedEndTransition::Trigger_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/PathedMovement/Transitions/ChaosPathedMovementReachedEndTransition.cpp, строка 44 · function

```
void UChaosPathedMovementReachedEndTransition::Trigger_Implementation(const FSimulationTickParams & Params)
```

AST · строки 44–46

```
45 Пустое тело функции.
```

<a id="sym-223092"></a>

## UChaosGroundMovementUtils::ComputeLocalGroundVelocity_Internal

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Utilities/ChaosGroundMovementUtils.cpp, строка 11 · function

```
FVector UChaosGroundMovementUtils::ComputeLocalGroundVelocity_Internal(const FVector & Position,const FFloorCheckResult & FloorResult)
```

AST · строки 11–22

```
13 Объявляет — Chaos::FVec3 GroundVelocity = Chaos::FVec3::ZeroVector;
14 Если (const Chaos::FPBDRigidParticleHandle* Rigid = GetRigidParticleHandleFromFloorResult_Internal(FloorResult))
16   Объявляет — const FVector GroundPosition = Rigid->IsKinematic() ? FVector(Rigid->GetX()) : Rigid->GetTransformXRCom().GetLocation();
17   Объявляет — FVector Offset = Chaos::FVec3(Position) - GroundPosition;
18   Обновляет Offset операцией -= с Offset.ProjectOnToNormal(FloorResult.HitResult.ImpactNormal)
19   Записывает в GroundVelocity значение Rigid->GetV() + Rigid->GetW().Cross(Offset)
21 Возвращает FVector(GroundVelocity)
```

<a id="sym-223093"></a>

## UChaosGroundMovementUtils::GetRigidParticleHandleFromFloorResult_Internal

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Utilities/ChaosGroundMovementUtils.cpp, строка 24 · function

```
Chaos::FPBDRigidParticleHandle * UChaosGroundMovementUtils::GetRigidParticleHandleFromFloorResult_Internal(const FFloorCheckResult & FloorResult)
```

AST · строки 24–33

```
26 Если (Chaos::FPhysicsObjectHandle PhysicsObject = FloorResult.HitResult.PhysicsObject)
28   Объявляет — Chaos::FReadPhysicsObjectInterface_Internal Interface = Chaos::FPhysicsObjectInternalInterface::GetRead();
29   Возвращает Interface.GetRigidParticle(PhysicsObject)
32 Возвращает nullptr
```

<a id="sym-223094"></a>

## UChaosGroundMovementUtils::ComputeRequestedMove

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Utilities/ChaosGroundMovementUtils.cpp, строка 35 · function

```
FProposedMove UChaosGroundMovementUtils::ComputeRequestedMove(const FRequestedMoveParams & Params)
```

AST · строки 35–103

```
37 Объявляет — FProposedMove OutProposedMove;
39 Объявляет — const FPlane MovementPlane(FVector::ZeroVector, Params.GroundNormal);
40 Объявляет — FVector NewVelocity = UMovementUtils::ConstrainToPlane(Params.PriorVelocity, MovementPlane, true);
43 Объявляет — const float RequestedSpeedSquared = Params.RequestedVelocity.SizeSquared();
44 Объявляет — float RequestedSpeed = 0.0f;
45 Объявляет — FVector RequestedMoveDir = FVector::ForwardVector;
46 Объявляет — const bool bZeroRequestedSpeed = RequestedSpeedSquared < UE_SMALL_NUMBER;
47 Если (!bZeroRequestedSpeed)
50   Записывает в RequestedSpeed значение Params.RequestedVelocity.Size()
51   Записывает в RequestedMoveDir значение UMovementUtils::ConstrainToPlane(Params.RequestedVelocity / RequestedSpeed, MovementPlane, true)
52   Записывает в RequestedSpeed значение (Params.bRequestedMoveWithMaxSpeed ? Params.MaxSpeed : FMath::Min(Params.MaxSpeed, RequestedSpeed))
54   Записывает в OutProposedMove.bHasDirIntent значение true
55   Записывает в OutProposedMove.DirectionIntent значение RequestedMoveDir
58   Объявляет — const FVector MoveVelocity = RequestedMoveDir * RequestedSpeed;
61   Если (Params.bShouldComputeAcceleration && (Params.DeltaSeconds > UE_SMALL_NUMBER))
64     Объявляет — FVector NewAcceleration = ((MoveVelocity - NewVelocity) / Params.DeltaSeconds);
65     Записывает в NewAcceleration значение NewAcceleration.GetClampedToMaxSize(Params.Acceleration)
66     Записывает в NewVelocity значение Params.PriorVelocity + NewAcceleration * Params.DeltaSeconds
68   Иначе
72     Записывает в NewVelocity значение MoveVelocity
76 Объявляет — const bool bIsExceedingMaxSpeed = !Params.bRequestedMoveWithMaxSpeed && UMovementUtils::IsExceedingMaxSpeed(NewVelocity, Params.MaxSpeed);
77 Если (bZeroRequestedSpeed || bIsExceedingMaxSpeed)
80   Объявляет — const FVector OldVelocity = NewVelocity;
81   Объявляет — const float VelSize = FMath::Max(NewVelocity.Size() - FMath::Abs(Params.Deceleration) * Params.DeltaSeconds, 0.f);
82   Записывает в NewVelocity значение NewVelocity.GetSafeNormal() * VelSize
85   Если (bIsExceedingMaxSpeed && NewVelocity.SizeSquared() < FMath::Square(Params.MaxSpeed))
87     Записывает в NewVelocity значение OldVelocity.GetSafeNormal() * Params.MaxSpeed
91 Записывает в OutProposedMove.LinearVelocity значение NewVelocity
93 Записывает в OutProposedMove.LinearVelocity значение UMovementUtils::ConstrainToPlane(NewVelocity, MovementPlane, true)
96 Если (OutProposedMove.bHasDirIntent)
98   Объявляет — FRotator OrientationIntent = OutProposedMove.DirectionIntent.Rotation();
99   Записывает в OutProposedMove.AngularVelocityDegrees значение UMovementUtils::ComputeAngularVelocityDegrees(Params.PriorOrientation, OrientationIntent, Params.DeltaSeconds, Params.TurningRate)
102 Возвращает OutProposedMove
```

<a id="sym-223095"></a>

## UE::ChaosMover::Utils::Internal::GetWaterResultFromHitResults_Internal

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Utilities/ChaosMoverQueryUtils.cpp, строка 23 · function

```
bool UE::ChaosMover::Utils::Internal::GetWaterResultFromHitResults_Internal(const TArray<FHitResult> & Hits,const FVector & Location,const float TargetHeight,FWaterCheckResult & OutWaterResult)
```

AST · строки 23–86

```
27 Цикл — for (int32 Idx = 0; Idx < Hits.Num(); ++Idx)
29   Объявляет — const FHitResult& Hit = Hits[Idx];
31   Если (Hit.Component.IsValid())
33     Если (AActor* Actor = Hit.Component->GetOwner())
35       Если (Actor->IsA(AWaterBody::StaticClass()))
37         Объявляет — AWaterBody* WaterBody = Cast<AWaterBody>(Actor);
39         Записывает в OutWaterResult.HitResult значение Hit
40         Записывает в OutWaterResult.bSwimmableVolume значение true
42         Записывает в OutWaterResult.WaterSplineData.SplineInputKey значение WaterBody->GetWaterBodyComponent()->FindInputKeyClosestToWorldLocation(Location)
44         Записывает в OutWaterResult.WaterSplineData.WaterBody значение WaterBody
46         Объявляет — TValueOrError<FWaterBodyQueryResult, EWaterBodyQueryError> QueryResult = WaterBody->GetWaterBodyComponent()->TryQueryWaterInfoClosestToWorldLocation( Location, EWaterBodyQueryFlags::ComputeLocation | EWaterBodyQueryFlags::ComputeNormal | EWaterBodyQueryFlags::ComputeImmersionDepth, OutWaterResult.WaterSplineData.SplineInputKey );
53         Если (!QueryResult.HasValue())
55           Переходит к следующей итерации — continue;
58         Объявляет — const FWaterBodyQueryResult& Query = QueryResult.GetValue();
60         Записывает в OutWaterResult.WaterSplineData.ImmersionDepth значение Query.GetImmersionDepth()
62         Записывает в OutWaterResult.WaterSplineData.WaterPlaneLocation значение Query.GetWaterPlaneLocation()
63         Записывает в OutWaterResult.WaterSplineData.WaterPlaneNormal значение Query.GetWaterPlaneNormal()
65         Объявляет — const float CapsuleBottom = Location.Z;
66         Объявляет — const float CapsuleTop = Location.Z + (TargetHeight * 2);
67         Записывает в OutWaterResult.WaterSplineData.WaterSurfaceLocation значение Query.GetWaterSurfaceLocation()
69         Записывает в OutWaterResult.WaterSplineData.WaterSurfaceOffset значение OutWaterResult.WaterSplineData.WaterSurfaceLocation - Location
71         Записывает в OutWaterResult.WaterSplineData.ImmersionPercent значение FMath::Clamp((OutWaterResult.WaterSplineData.WaterSurfaceLocation.Z - CapsuleBottom) / (CapsuleTop - CapsuleBottom), 0.f, 1.f)
73         Записывает в OutWaterResult.WaterSplineData.WaterSurfaceNormal значение Query.GetWaterSurfaceNormal()
75         Ветка препроцессора — #if CHAOSMOVER_DEBUG_DRAW
76           Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugLine(Location, Location - FVector::UpVector * OutWaterResult.WaterSplineData.ImmersionDepth, FColor::Blue, false, -1.f, 10, 1.0f)
77           Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugPoint(OutWaterResult.HitResult.Location, FColor::Blue, false, -1.f, 10, 1.0f)
79         Возвращает true
85 Возвращает false
```

<a id="sym-223096"></a>

## UE::ChaosMover::Utils::FloorSweep_Internal

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Utilities/ChaosMoverQueryUtils.cpp, строка 90 · function

```
void UE::ChaosMover::Utils::FloorSweep_Internal(const FFloorSweepParams & Params,FFloorCheckResult & OutFloorResult,FWaterCheckResult & OutWaterResult)
```

AST · строки 90–163

```
92 Вызывает QUICK_SCOPE_CYCLE_COUNTER(ChaosMoverUtils_FloorSweep)
94 Вызывает Chaos::EnsureIsInPhysicsThreadContext()
96 Объявляет — TArray<FHitResult> Hits;
98 Объявляет — const float DeltaPosVertLength = Params.DeltaPos.Dot(Params.UpDir);
99 Объявляет — const FVector DeltaPosHoriz = Params.DeltaPos - DeltaPosVertLength * Params.UpDir;
102 Объявляет — const float AdjustedQueryDistance = FMath::Max(UE_KINDA_SMALL_NUMBER - DeltaPosVertLength + Params.TargetHeight, Params.QueryDistance);
105 Объявляет — FVector Start = Params.Location + DeltaPosHoriz + (Params.QueryRadius + UE_KINDA_SMALL_NUMBER) * Params.UpDir;
106 Объявляет — FVector End = Start - AdjustedQueryDistance * Params.UpDir;
107 Объявляет — FHitResult OutHit;
108 Если (Chaos::Private::FGenericPhysicsInterface_Internal::SpherecastMulti(Params.World, Params.QueryRadius, Hits, Start, End, Params.CollisionChannel, Params.QueryParams, Params.ResponseParams))
110   Записывает в OutHit значение Hits.Last()
113 Ветка препроцессора — #if CHAOSMOVER_DEBUG_DRAW
115   Если (CVars::bDrawGroundQueries)
117     Объявляет — const FVector Center = 0.5f * (Start + End);
118     Объявляет — const float Dist = (Start - End).Size();
119     Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugCapsule(Center, 0.5f * Dist + Params.QueryRadius, Params.QueryRadius, FQuat::Identity, FColor::Silver, false, -1.f, 10, 1.0f)
123 Если (OutHit.bBlockingHit)
125   Объявляет — bool bWalkable = UFloorQueryUtils::IsHitSurfaceWalkable(OutHit, Params.UpDir, Params.MaxWalkSlopeCosine);
127   Ветка препроцессора — #if CHAOSMOVER_DEBUG_DRAW
128     Если (CVars::bDrawGroundQueries)
130       Объявляет — const FVector Center = Start - 0.5f * OutHit.Distance * Params.UpDir;
131       Объявляет — const FColor Color = bWalkable ? FColor::Green : FColor::Red;
132       Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugCapsule(Center, 0.5f * OutHit.Distance + Params.QueryRadius, Params.QueryRadius, FQuat::Identity, Color, false, -1.f, 10, 1.0f)
135   Записывает в OutFloorResult.bBlockingHit значение true
136   Записывает в OutFloorResult.bWalkableFloor значение bWalkable
137   Записывает в OutFloorResult.FloorDist значение Params.UpDir.Dot(Params.Location - OutHit.ImpactPoint)
138   Записывает в OutFloorResult.HitResult значение OutHit
142   Объявляет — const float DP = OutHit.ImpactNormal.Dot(Params.UpDir);
143   Если (DP > UE_SMALL_NUMBER)
145     Обновляет OutFloorResult.FloorDist операцией += с 2.0f * Params.QueryRadius * (1.0f - DP) / DP + FVector::VectorPlaneProject(Params.DeltaPos, OutHit.ImpactNormal).Dot(Params.UpDir)
150   Если (const Chaos::FPhysicsObjectHandle HitObject = OutHit.PhysicsObject)
152     Объявляет — Chaos::FReadPhysicsObjectInterface_Internal Interface = Chaos::FPhysicsObjectInternalInterface::GetRead();
153     Записывает в OutFloorResult.HitResult.PhysicsObject значение Interface.GetRootObject(HitObject)
156 Иначе
158   Вызывает OutFloorResult.Clear()
159   Записывает в OutFloorResult.FloorDist значение 1.0e10f
162 Вызывает Internal::GetWaterResultFromHitResults_Internal(Hits, Params.Location, Params.TargetHeight, OutWaterResult)
```

<a id="sym-223097"></a>

## UE::ChaosMover::Utils::CapsuleOverlapTest_Internal

Plugins/Experimental/ChaosMover/Source/ChaosMover/Private/Utilities/ChaosMoverQueryUtils.cpp, строка 165 · function

```
bool UE::ChaosMover::Utils::CapsuleOverlapTest_Internal(const FCapsuleOverlapTestParams & Params)
```

AST · строки 165–205

```
167 Вызывает QUICK_SCOPE_CYCLE_COUNTER(ChaosMoverUtils_CapsuleOverlapTest)
169 Вызывает Chaos::EnsureIsInPhysicsThreadContext()
171 Объявляет — TArray<FHitResult> Hits;
173 Объявляет — FVector Start = Params.Location - (Params.CapsuleHalfHeight - Params.CapsuleRadius) * Params.UpDir;
174 Объявляет — FVector End = Params.Location + (Params.CapsuleHalfHeight - Params.CapsuleRadius) * Params.UpDir;
175 Объявляет — FHitResult OutHit;
176 Если (Chaos::Private::FGenericPhysicsInterface_Internal::SpherecastMulti(Params.World, Params.CapsuleRadius, Hits, Start, End, Params.CollisionChannel, Params.QueryParams, Params.ResponseParams))
178   Записывает в OutHit значение Hits.Last()
181 Объявляет — bool bBlockingHitFound = false;
182 Если (OutHit.bBlockingHit)
184   Если (!Params.bBlockOnDynamic)
186     Объявляет — Chaos::FReadPhysicsObjectInterface_Internal Interface = Chaos::FPhysicsObjectInternalInterface::GetRead();
187     Записывает в bBlockingHitFound значение !Interface.AreAllDynamic({ OutHit.PhysicsObject })
189   Иначе
191     Записывает в bBlockingHitFound значение true
195 Ветка препроцессора — #if CHAOSMOVER_DEBUG_DRAW
196   Если (CVars::bDrawOverlapQueries)
198     Объявляет — const FVector Center = Params.Location;
199     Объявляет — const FColor Color = bBlockingHitFound ? FColor::Purple : FColor::Turquoise;
200     Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugCapsule(Center, Params.CapsuleHalfHeight, Params.CapsuleRadius, FQuat::Identity, Color, false, -1.f, 10, 1.0f)
204 Возвращает bBlockingHitFound
```

<a id="sym-223098"></a>

## UChaosMoverBackendComponent::UChaosMoverBackendComponent

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Backends/ChaosMoverBackend.h, строка 33 · prototype

```
UChaosMoverBackendComponent::UChaosMoverBackendComponent()
```

[Разбор связанной реализации](symbols-0223.md#sym-222467)

<a id="sym-223099"></a>

## UChaosMoverBackendComponent::InitializeComponent

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Backends/ChaosMoverBackend.h, строка 35 · prototype

```
void UChaosMoverBackendComponent::InitializeComponent()
```

[Разбор связанной реализации](symbols-0223.md#sym-222468)

<a id="sym-223100"></a>

## UChaosMoverBackendComponent::UninitializeComponent

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Backends/ChaosMoverBackend.h, строка 36 · prototype

```
void UChaosMoverBackendComponent::UninitializeComponent()
```

[Разбор связанной реализации](symbols-0223.md#sym-222469)

<a id="sym-223101"></a>

## UChaosMoverBackendComponent::BeginPlay

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Backends/ChaosMoverBackend.h, строка 37 · prototype

```
void UChaosMoverBackendComponent::BeginPlay()
```

[Разбор связанной реализации](symbols-0223.md#sym-222484)

<a id="sym-223102"></a>

## UChaosMoverBackendComponent::EndPlay

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Backends/ChaosMoverBackend.h, строка 38 · prototype

```
void UChaosMoverBackendComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0223.md#sym-222485)

<a id="sym-223103"></a>

## UChaosMoverBackendComponent::IsAsync

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Backends/ChaosMoverBackend.h, строка 41 · prototype

```
bool UChaosMoverBackendComponent::IsAsync() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222490)

Комментарий исходника

```
IMoverBackendLiaisonInterface
```

<a id="sym-223104"></a>

## UChaosMoverBackendComponent::IsFixedDt

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Backends/ChaosMoverBackend.h, строка 42 · prototype

```
bool UChaosMoverBackendComponent::IsFixedDt() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222491)

<a id="sym-223105"></a>

## UChaosMoverBackendComponent::ShouldResim

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Backends/ChaosMoverBackend.h, строка 43 · prototype

```
bool UChaosMoverBackendComponent::ShouldResim() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222492)

<a id="sym-223106"></a>

## UChaosMoverBackendComponent::GetEventSchedulingMinDelaySeconds

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Backends/ChaosMoverBackend.h, строка 44 · prototype

```
float UChaosMoverBackendComponent::GetEventSchedulingMinDelaySeconds() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222488)

<a id="sym-223107"></a>

## UChaosMoverBackendComponent::GetScheduledNetworkTime

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Backends/ChaosMoverBackend.h, строка 45 · prototype

```
FMoverTime UChaosMoverBackendComponent::GetScheduledNetworkTime(const FMoverTime & Time) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222489)

<a id="sym-223108"></a>

## UChaosMoverBackendComponent::GetCurrentSimTimeMs

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Backends/ChaosMoverBackend.h, строка 46 · prototype

```
double UChaosMoverBackendComponent::GetCurrentSimTimeMs()
```

[Разбор связанной реализации](symbols-0223.md#sym-222486)

<a id="sym-223109"></a>

## UChaosMoverBackendComponent::GetCurrentSimFrame

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Backends/ChaosMoverBackend.h, строка 47 · prototype

```
int32 UChaosMoverBackendComponent::GetCurrentSimFrame()
```

[Разбор связанной реализации](symbols-0223.md#sym-222487)

<a id="sym-223110"></a>

## UChaosMoverBackendComponent::ProduceInputData

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Backends/ChaosMoverBackend.h, строка 49 · prototype

```
void UChaosMoverBackendComponent::ProduceInputData(int32 PhysicsStep,int32 NumSteps,const FMoverTimeStep & TimeStep,UE::ChaosMover::FSimulationInputData & InputData)
```

[Разбор связанной реализации](symbols-0223.md#sym-222495)

<a id="sym-223111"></a>

## UChaosMoverBackendComponent::ConsumeOutputData

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Backends/ChaosMoverBackend.h, строка 50 · prototype

```
void UChaosMoverBackendComponent::ConsumeOutputData(const FMoverTimeStep & TimeStep,const UE::ChaosMover::FSimulationOutputData & OutputData)
```

[Разбор связанной реализации](symbols-0223.md#sym-222518)

<a id="sym-223112"></a>

## UChaosMoverBackendComponent::FinalizeFrame

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Backends/ChaosMoverBackend.h, строка 51 · prototype

```
void UChaosMoverBackendComponent::FinalizeFrame(double ResultsTimeInMs)
```

[Разбор связанной реализации](symbols-0223.md#sym-222520)

<a id="sym-223113"></a>

## UChaosMoverBackendComponent::OnSimulationRollback

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Backends/ChaosMoverBackend.h, строка 52 · prototype

```
void UChaosMoverBackendComponent::OnSimulationRollback(const FMoverSyncState & NewSyncState,const FMoverTimeStep & NewBaseTimeStep,const FMoverTimeStep & InPreRollbackTimeStep)
```

[Разбор связанной реализации](symbols-0223.md#sym-222519)

<a id="sym-223114"></a>

## UChaosMoverBackendComponent::GetSimulation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Backends/ChaosMoverBackend.h, строка 54 · prototype

```
UChaosMoverSimulation * UChaosMoverBackendComponent::GetSimulation()
```

[Разбор связанной реализации](symbols-0223.md#sym-222493)

<a id="sym-223115"></a>

## UChaosMoverBackendComponent::GetSimulation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Backends/ChaosMoverBackend.h, строка 55 · prototype

```
const UChaosMoverSimulation * UChaosMoverBackendComponent::GetSimulation() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222494)

<a id="sym-223116"></a>

## UChaosMoverBackendComponent::GetPreRollbackTimeStep

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Backends/ChaosMoverBackend.h, строка 57 · function

```
const FMoverTimeStep & UChaosMoverBackendComponent::GetPreRollbackTimeStep() const
```

Границы Ctags · строки 57–57

```
57 Возвращает PreRollbackTimeStep
```

<a id="sym-223117"></a>

## UChaosMoverBackendComponent::InitSimulation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Backends/ChaosMoverBackend.h, строка 60 · prototype

```
void UChaosMoverBackendComponent::InitSimulation()
```

[Разбор связанной реализации](symbols-0223.md#sym-222482)

<a id="sym-223118"></a>

## UChaosMoverBackendComponent::DeinitSimulation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Backends/ChaosMoverBackend.h, строка 61 · prototype

```
void UChaosMoverBackendComponent::DeinitSimulation()
```

[Разбор связанной реализации](symbols-0223.md#sym-222483)

<a id="sym-223119"></a>

## UChaosMoverBackendComponent::CreatePhysics

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Backends/ChaosMoverBackend.h, строка 62 · prototype

```
void UChaosMoverBackendComponent::CreatePhysics()
```

[Разбор связанной реализации](symbols-0223.md#sym-222470)

<a id="sym-223120"></a>

## UChaosMoverBackendComponent::DestroyPhysics

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Backends/ChaosMoverBackend.h, строка 63 · prototype

```
void UChaosMoverBackendComponent::DestroyPhysics()
```

[Разбор связанной реализации](symbols-0223.md#sym-222471)

<a id="sym-223121"></a>

## UChaosMoverBackendComponent::CreateCharacterGroundConstraint

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Backends/ChaosMoverBackend.h, строка 65 · prototype

```
void UChaosMoverBackendComponent::CreateCharacterGroundConstraint()
```

[Разбор связанной реализации](symbols-0223.md#sym-222472)

<a id="sym-223122"></a>

## UChaosMoverBackendComponent::DestroyCharacterGroundConstraint

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Backends/ChaosMoverBackend.h, строка 66 · prototype

```
void UChaosMoverBackendComponent::DestroyCharacterGroundConstraint()
```

[Разбор связанной реализации](symbols-0223.md#sym-222473)

<a id="sym-223123"></a>

## UChaosMoverBackendComponent::CreateActuationConstraint

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Backends/ChaosMoverBackend.h, строка 68 · prototype

```
void UChaosMoverBackendComponent::CreateActuationConstraint()
```

[Разбор связанной реализации](symbols-0223.md#sym-222474)

<a id="sym-223124"></a>

## UChaosMoverBackendComponent::DestroyActuationConstraint

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Backends/ChaosMoverBackend.h, строка 69 · prototype

```
void UChaosMoverBackendComponent::DestroyActuationConstraint()
```

[Разбор связанной реализации](symbols-0223.md#sym-222475)

<a id="sym-223125"></a>

## UChaosMoverBackendComponent::GenerateInput

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Backends/ChaosMoverBackend.h, строка 71 · prototype

```
void UChaosMoverBackendComponent::GenerateInput(const FMoverTimeStep & TimeStep,UE::ChaosMover::FSimulationInputData & InputData)
```

[Разбор связанной реализации](symbols-0223.md#sym-222496)

<a id="sym-223126"></a>

## UChaosMoverBackendComponent::GenerateServerInput

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Backends/ChaosMoverBackend.h, строка 72 · prototype

```
void UChaosMoverBackendComponent::GenerateServerInput(const FMoverTimeStep & TimeStep,UE::ChaosMover::FSimulationInputData & InputData)
```

[Разбор связанной реализации](symbols-0223.md#sym-222497)

<a id="sym-223127"></a>

## UChaosMoverBackendComponent::GetMoverComponent

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Backends/ChaosMoverBackend.h, строка 74 · prototype

```
UMoverComponent & UChaosMoverBackendComponent::GetMoverComponent() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222479)

<a id="sym-223128"></a>

## UChaosMoverBackendComponent::GetPhysicsSolver

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Backends/ChaosMoverBackend.h, строка 75 · prototype

```
Chaos::FPhysicsSolver * UChaosMoverBackendComponent::GetPhysicsSolver() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222478)

<a id="sym-223129"></a>

## UChaosMoverBackendComponent::GetPhysicsObject

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Backends/ChaosMoverBackend.h, строка 76 · prototype

```
Chaos::FPhysicsObject * UChaosMoverBackendComponent::GetPhysicsObject() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222480)

<a id="sym-223130"></a>

## UChaosMoverBackendComponent::GetControlledParticle

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Backends/ChaosMoverBackend.h, строка 77 · prototype

```
Chaos::FPBDRigidParticle * UChaosMoverBackendComponent::GetControlledParticle() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222481)

<a id="sym-223131"></a>

## UChaosMoverBackendComponent::HandleUpdatedComponentPhysicsStateChanged

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Backends/ChaosMoverBackend.h, строка 80 · prototype

```
void UChaosMoverBackendComponent::HandleUpdatedComponentPhysicsStateChanged(UPrimitiveComponent * ChangedComponent,EComponentPhysicsStateChange StateChange)
```

[Разбор связанной реализации](symbols-0223.md#sym-222477)

<a id="sym-223132"></a>

## UChaosMoverBackendComponent::HandleOwningPawnControllerChanged_Server

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Backends/ChaosMoverBackend.h, строка 83 · prototype

```
void UChaosMoverBackendComponent::HandleOwningPawnControllerChanged_Server(APawn * OwnerPawn,AController * OldController,AController * NewController)
```

[Разбор связанной реализации](symbols-0223.md#sym-222476)

<a id="sym-223133"></a>

## UChaosMoverBackendComponent::InjectInstantMovementEffectsIntoSim

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Backends/ChaosMoverBackend.h, строка 119 · prototype

```
void UChaosMoverBackendComponent::InjectInstantMovementEffectsIntoSim(UE::ChaosMover::FSimulationInputData & OutInputData)
```

[Разбор связанной реализации](symbols-0223.md#sym-222498)

Комментарий исходника

```
Transfers queued instant movement effects from the simulation to the simulation input (via networked input or local sim input).
```

<a id="sym-223134"></a>

## UChaosMoverBackendComponent::InjectInstantMovementEffectsIntoInput

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Backends/ChaosMoverBackend.h, строка 123 · prototype

```
void UChaosMoverBackendComponent::InjectInstantMovementEffectsIntoInput(UE::ChaosMover::FSimulationInputData & OutInputData,const TArray<FScheduledInstantMovementEffect> & Effects)
```

[Разбор связанной реализации](symbols-0223.md#sym-222499)

Комментарий исходника

```
Transfers the given instant movement effects to the (networked) simulation input.
This is used in the input producing case.
```

<a id="sym-223135"></a>

## UChaosMoverBackendComponent::InjectInstantMovementEffectsIntoLocalSimInput

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Backends/ChaosMoverBackend.h, строка 127 · prototype

```
void UChaosMoverBackendComponent::InjectInstantMovementEffectsIntoLocalSimInput(const TArray<FScheduledInstantMovementEffect> & Effects)
```

[Разбор связанной реализации](symbols-0223.md#sym-222500)

Комментарий исходника

```
Transfers the given instant movement effects to the simulation directly, bypassing the networked input.
This is used in the non input producing case.
```

<a id="sym-223136"></a>

## UChaosMoverBackendComponent::InjectInstantMovementEffectsAsActions

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Backends/ChaosMoverBackend.h, строка 133 · prototype

```
void UChaosMoverBackendComponent::InjectInstantMovementEffectsAsActions(const TArray<FScheduledInstantMovementEffect> & Effects)
```

[Разбор связанной реализации](symbols-0223.md#sym-222501)

Комментарий исходника

```
Routes the given instant movement effects through the UNetworkPhysicsComponent sim action system using
Proposed auth style. Called by InjectInstantMovementEffectsIntoSim when
ChaosMover.Networking.NetworkInstantMovementEffectsWithSimActions is true.
All roles independently enqueue the same action (having detected the condition from GetLastInputCmd() in PostSim).
```

<a id="sym-223137"></a>

## UChaosMoverBackendComponent::InjectLayeredMovesIntoSim

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Backends/ChaosMoverBackend.h, строка 136 · prototype

```
void UChaosMoverBackendComponent::InjectLayeredMovesIntoSim(UE::ChaosMover::FSimulationInputData & OutInputData)
```

[Разбор связанной реализации](symbols-0223.md#sym-222503)

Комментарий исходника

```
Transfers queued layered moves from the simulation to the simulation input (via networked input or local sim input).
```

<a id="sym-223138"></a>

## UChaosMoverBackendComponent::InjectLayeredMovesIntoInput

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Backends/ChaosMoverBackend.h, строка 140 · prototype

```
void UChaosMoverBackendComponent::InjectLayeredMovesIntoInput(UE::ChaosMover::FSimulationInputData & OutInputData,const TArray<FScheduledLayeredMove> & Moves)
```

[Разбор связанной реализации](symbols-0223.md#sym-222504)

Комментарий исходника

```
Transfers the given layered moves to the (networked) simulation input.
This is used in the input producing case.
```

<a id="sym-223139"></a>

## UChaosMoverBackendComponent::InjectLayeredMovesIntoLocalSimInput

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Backends/ChaosMoverBackend.h, строка 144 · prototype

```
void UChaosMoverBackendComponent::InjectLayeredMovesIntoLocalSimInput(const TArray<FScheduledLayeredMove> & Moves)
```

[Разбор связанной реализации](symbols-0223.md#sym-222505)

Комментарий исходника

```
Transfers the given layered moves to the simulation directly, bypassing the networked input.
This is used in the non input producing case.
```

<a id="sym-223140"></a>

## UChaosMoverBackendComponent::InjectLayeredMovesAsActions

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Backends/ChaosMoverBackend.h, строка 149 · prototype

```
void UChaosMoverBackendComponent::InjectLayeredMovesAsActions(const TArray<FScheduledLayeredMove> & Moves)
```

[Разбор связанной реализации](symbols-0223.md#sym-222506)

Комментарий исходника

```
Routes the given layered moves through the UNetworkPhysicsComponent sim action system using Proposed auth style.
Called by InjectLayeredMovesIntoSim when ChaosMover.Networking.NetworkMovesWithSimActions is true.
All roles independently enqueue the same action (having detected the condition from GetLastInputCmd() in PostSim).
```

<a id="sym-223141"></a>

## UChaosMoverBackendComponent::QueueLayeredMoveInstance

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Backends/ChaosMoverBackend.h, строка 152 · prototype

```
void UChaosMoverBackendComponent::QueueLayeredMoveInstance(TSharedPtr<FLayeredMoveInstance> Move)
```

[Разбор связанной реализации](symbols-0223.md#sym-222511)

Комментарий исходника

```
GT-callable: enqueue a FLayeredMoveInstance into the simulation-level queue for injection on the next tick.
```

<a id="sym-223142"></a>

## UChaosMoverBackendComponent::InjectLayeredMoveInstancesIntoSim

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Backends/ChaosMoverBackend.h, строка 155 · prototype

```
void UChaosMoverBackendComponent::InjectLayeredMoveInstancesIntoSim(UE::ChaosMover::FSimulationInputData & OutInputData)
```

[Разбор связанной реализации](symbols-0223.md#sym-222512)

Комментарий исходника

```
Transfers queued FLayeredMoveInstance moves from the simulation to the simulation input (via networked input or local sim input).
```

<a id="sym-223143"></a>

## UChaosMoverBackendComponent::InjectLayeredMoveInstancesIntoInput

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Backends/ChaosMoverBackend.h, строка 158 · prototype

```
void UChaosMoverBackendComponent::InjectLayeredMoveInstancesIntoInput(UE::ChaosMover::FSimulationInputData & OutInputData,const TArray<FChaosScheduledLayeredMoveInstance> & ScheduledInstances)
```

[Разбор связанной реализации](symbols-0223.md#sym-222513)

Комментарий исходника

```
Transfers the given scheduled FLayeredMoveInstance moves to the (networked) simulation input.
```

<a id="sym-223144"></a>

## UChaosMoverBackendComponent::InjectLayeredMoveInstancesIntoLocalSimInput

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Backends/ChaosMoverBackend.h, строка 161 · prototype

```
void UChaosMoverBackendComponent::InjectLayeredMoveInstancesIntoLocalSimInput(const TArray<FChaosScheduledLayeredMoveInstance> & ScheduledInstances)
```

[Разбор связанной реализации](symbols-0223.md#sym-222514)

Комментарий исходника

```
Transfers the given scheduled FLayeredMoveInstance moves to the simulation directly, bypassing networked input.
```

<a id="sym-223145"></a>

## UChaosMoverBackendComponent::InjectLayeredMoveInstancesAsActions

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Backends/ChaosMoverBackend.h, строка 167 · prototype

```
void UChaosMoverBackendComponent::InjectLayeredMoveInstancesAsActions(const TArray<FChaosScheduledLayeredMoveInstance> & ScheduledInstances)
```

[Разбор связанной реализации](symbols-0223.md#sym-222507)

Комментарий исходника

```
Routes the given scheduled FLayeredMoveInstance activations through the UNetworkPhysicsComponent sim action system using
Proposed auth style. Called by InjectLayeredMoveInstancesIntoSim when
ChaosMover.Networking.NetworkMovesWithSimActions is true.
All roles independently enqueue the same action (having detected the condition from GetLastInputCmd() in PostSim).
```

<a id="sym-223146"></a>

## UChaosMoverBackendComponent::ConvertToSerializable

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Backends/ChaosMoverBackend.h, строка 171 · prototype

```
void UChaosMoverBackendComponent::ConvertToSerializable(const TArray<FScheduledInstantMovementEffect> & ScheduledInstantMovementEffects,FChaosNetInstantMovementEffectsQueue & OutNetInstantMovementEffectsQueue)
```

[Разбор связанной реализации](symbols-0223.md#sym-222502)

<a id="sym-223147"></a>

## UChaosMoverBackendComponent::ConvertToSerializable

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Backends/ChaosMoverBackend.h, строка 172 · prototype

```
void UChaosMoverBackendComponent::ConvertToSerializable(const TArray<FScheduledLayeredMove> & ScheduledLayeredMoves,FChaosNetLayeredMovesQueue & OutNetLayeredMovesQueue)
```

[Разбор связанной реализации](symbols-0223.md#sym-222516)

<a id="sym-223148"></a>

## UChaosMoverBackendComponent::ConvertToSerializable

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Backends/ChaosMoverBackend.h, строка 173 · prototype

```
void UChaosMoverBackendComponent::ConvertToSerializable(const TArray<FChaosScheduledLayeredMoveInstance> & ScheduledMoveInstances,FChaosNetLayeredMoveInstancesQueue & OutNetQueue)
```

[Разбор связанной реализации](symbols-0223.md#sym-222517)

<a id="sym-223149"></a>

## UChaosMoverBackendComponent::CullPastDueLocalSimInputMoves

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Backends/ChaosMoverBackend.h, строка 177 · prototype

```
void UChaosMoverBackendComponent::CullPastDueLocalSimInputMoves()
```

[Разбор связанной реализации](symbols-0223.md#sym-222508)

Комментарий исходника

```
Removes past-due layered move entries from LocalSimInput so they are not re-marshalled to the
PT on every tick. Called once per ProduceInputData before the inject calls.
```

<a id="sym-223150"></a>

## UChaosMoverBackendComponent::GetNextUniqueSimCommandID

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Backends/ChaosMoverBackend.h, строка 180 · prototype

```
uint8 UChaosMoverBackendComponent::GetNextUniqueSimCommandID()
```

[Разбор связанной реализации](symbols-0223.md#sym-222515)

Комментарий исходника

```
Returns the next unique ID used to prevent multiple application of the same sim command
```

<a id="sym-223151"></a>

## UChaosCompositeMovementMode::UChaosCompositeMovementMode

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosCompositeMovementMode.h, строка 34 · prototype

```
UE_API UChaosCompositeMovementMode::UChaosCompositeMovementMode(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0223.md#sym-222572)

<a id="sym-223152"></a>

## UChaosCompositeMovementMode::OnRegistered

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosCompositeMovementMode.h, строка 48 · prototype

```
UE_API void UChaosCompositeMovementMode::OnRegistered(const FName ModeName,const FMoverSimContext & SimContext)
```

[Разбор связанной реализации](symbols-0223.md#sym-222573)

<a id="sym-223153"></a>

## UChaosCompositeMovementMode::OnUnregistered

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosCompositeMovementMode.h, строка 49 · prototype

```
UE_API void UChaosCompositeMovementMode::OnUnregistered(const FMoverSimContext & SimContext)
```

[Разбор связанной реализации](symbols-0223.md#sym-222574)

<a id="sym-223154"></a>

## UChaosCompositeMovementMode::Activate

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosCompositeMovementMode.h, строка 51 · prototype

```
UE_API void UChaosCompositeMovementMode::Activate(const FMoverEventContext & Context,FName PrevModeName,const FMoverSimContext & SimContext,const FMoverTickStartData & StartState,FMoverSyncState * OutSyncState,FMoverAuxStateContext * OutAuxState)
```

[Разбор связанной реализации](symbols-0223.md#sym-222575)

<a id="sym-223155"></a>

## UChaosCompositeMovementMode::Deactivate

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosCompositeMovementMode.h, строка 52 · prototype

```
UE_API void UChaosCompositeMovementMode::Deactivate(const FMoverEventContext & Context,FName InNextModeName,const FMoverSimContext & SimContext)
```

[Разбор связанной реализации](symbols-0223.md#sym-222576)

<a id="sym-223156"></a>

## UChaosCompositeMovementMode::GenerateMove_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosCompositeMovementMode.h, строка 54 · prototype

```
UE_API void UChaosCompositeMovementMode::GenerateMove_Implementation(const FMoverSimContext & SimContext,const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,FProposedMove & OutProposedMove) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222577)

<a id="sym-223157"></a>

## UChaosCompositeMovementMode::SimulationTick_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosCompositeMovementMode.h, строка 55 · prototype

```
UE_API void UChaosCompositeMovementMode::SimulationTick_Implementation(const FSimulationTickParams & Params,FMoverTickEndData & OutputState)
```

[Разбор связанной реализации](symbols-0223.md#sym-222578)

<a id="sym-223158"></a>

## UChaosCompositeMovementMode::CollectSimulationInterfaces

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosCompositeMovementMode.h, строка 57 · prototype

```
UE_API void UChaosCompositeMovementMode::CollectSimulationInterfaces(FChaosMoverSimulationInterfaceCache & OutCache)
```

[Разбор связанной реализации](symbols-0223.md#sym-222579)

<a id="sym-223159"></a>

## UChaosLayeredMoveSource::OnStart_Async

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosLayeredMoveSource.h, строка 32 · prototype

```
UE_API void UChaosLayeredMoveSource::OnStart_Async(UMoverBlackboard * SimBlackboard,const FMoverTime & SimTime)
```

[Разбор связанной реализации](symbols-0223.md#sym-222580)

<a id="sym-223160"></a>

## UChaosLayeredMoveSource::GenerateMove_Async

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosLayeredMoveSource.h, строка 33 · prototype

```
UE_API void UChaosLayeredMoveSource::GenerateMove_Async(const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,UMoverBlackboard * SimBlackboard,FProposedMove & OutProposedMove)
```

[Разбор связанной реализации](symbols-0223.md#sym-222581)

<a id="sym-223161"></a>

## UChaosLayeredMoveSource::IsFinished

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosLayeredMoveSource.h, строка 34 · prototype

```
UE_API bool UChaosLayeredMoveSource::IsFinished(double CurrentSimTimeMs) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222582)

<a id="sym-223162"></a>

## UChaosLayeredMoveSource::OnEnd_Async

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosLayeredMoveSource.h, строка 35 · prototype

```
UE_API void UChaosLayeredMoveSource::OnEnd_Async(UMoverBlackboard * SimBlackboard,double CurrentSimTimeMs)
```

[Разбор связанной реализации](symbols-0223.md#sym-222583)

<a id="sym-223163"></a>

## UChaosLayeredMoveSource::AppendMontageOutputEntry

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosLayeredMoveSource.h, строка 36 · prototype

```
UE_API void UChaosLayeredMoveSource::AppendMontageOutputEntry(TArray<FMoverSimDrivenMontageEntry> & OutEntries,const FMoverTimeStep & TimeStep) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222584)

<a id="sym-223164"></a>

## UChaosMoveExecutorBase::OnModeRegistered

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoveExecutorBase.h, строка 43 · function

```
void UChaosMoveExecutorBase::OnModeRegistered(const FName ModeName)
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-223165"></a>

## UChaosMoveExecutorBase::OnModeUnregistered

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoveExecutorBase.h, строка 49 · function

```
void UChaosMoveExecutorBase::OnModeUnregistered()
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-223166"></a>

## UChaosMoveExecutorBase::ExecuteMove_Async

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoveExecutorBase.h, строка 55 · function

```
void UChaosMoveExecutorBase::ExecuteMove_Async(const FSimulationTickParams & Params,FMoverTickEndData & OutputState)
```

AST · строки 55–57

```
57 Пустое тело функции.
```

<a id="sym-223167"></a>

## UChaosMoveExecutorBase::SetSimulation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoveExecutorBase.h, строка 64 · function

```
void UChaosMoveExecutorBase::SetSimulation(UChaosMoverSimulation * InSimulation)
```

Выполняет присваивание Simulation из InSimulation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 64–67

```
66 Записывает в Simulation значение InSimulation
```

<a id="sym-223168"></a>

## UChaosMovementMode::UChaosMovementMode

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMovementMode.h, строка 32 · prototype

```
UChaosMovementMode::UChaosMovementMode(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0223.md#sym-222585)

<a id="sym-223169"></a>

## UChaosMovementMode::GetSimulation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMovementMode.h, строка 35 · function

```
const UChaosMoverSimulation * UChaosMovementMode::GetSimulation() const
```

AST · строки 35–38

```
37 Возвращает Simulation
```

<a id="sym-223170"></a>

## UChaosMovementMode::SetSimulation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMovementMode.h, строка 40 · prototype

```
void UChaosMovementMode::SetSimulation(UChaosMoverSimulation * InSimulation)
```

[Разбор связанной реализации](symbols-0223.md#sym-222586)

<a id="sym-223171"></a>

## UChaosMovementMode::UsesMovementBasisTransform

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMovementMode.h, строка 43 · function

```
bool UChaosMovementMode::UsesMovementBasisTransform() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 43–46

```
45 Возвращает false
```

<a id="sym-223172"></a>

## UChaosMovementMode::CanTeleport

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMovementMode.h, строка 50 · function

```
bool UChaosMovementMode::CanTeleport(const FTransform & TargetTransform,const FMoverSyncState & CurrentSyncState) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 50–53

```
52 Возвращает true
```

<a id="sym-223173"></a>

## UChaosMovementMode::ModifyContacts

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMovementMode.h, строка 55 · function

```
void UChaosMovementMode::ModifyContacts(const FMoverTimeStep & TimeStep,const UE::ChaosMover::FSimulationInputData & InputData,const UE::ChaosMover::FSimulationOutputData & OutputData,Chaos::FCollisionContactModifier & Modifier) const
```

AST · строки 55–57

```
56 Пустое тело функции.
```

<a id="sym-223174"></a>

## UChaosMovementMode::CollectSimulationInterfaces

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMovementMode.h, строка 62 · prototype

```
void UChaosMovementMode::CollectSimulationInterfaces(FChaosMoverSimulationInterfaceCache & OutCache)
```

[Разбор связанной реализации](symbols-0223.md#sym-222587)

Комментарий исходника

```
Populate OutCache with simulation interface pointers (IChaosPreSimulationTickInterface,
IChaosPostSimulationTickInterface) this mode can service. The base implementation
casts 'this'; composite overrides also try the executor.
```

<a id="sym-223175"></a>

## UChaosMovementMode::IsDataValid

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMovementMode.h, строка 68 · prototype

```
EDataValidationResult UChaosMovementMode::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222588)

<a id="sym-223176"></a>

## UChaosMovementModeTransition::UChaosMovementModeTransition

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMovementModeTransition.h, строка 20 · prototype

```
UChaosMovementModeTransition::UChaosMovementModeTransition(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0223.md#sym-222589)

<a id="sym-223177"></a>

## UChaosMovementModeTransition::GetSimulation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMovementModeTransition.h, строка 23 · function

```
const UChaosMoverSimulation * UChaosMovementModeTransition::GetSimulation() const
```

AST · строки 23–26

```
25 Возвращает Simulation
```

<a id="sym-223178"></a>

## UChaosMovementModeTransition::GetSimulation_Mutable

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMovementModeTransition.h, строка 29 · function

```
UChaosMoverSimulation * UChaosMovementModeTransition::GetSimulation_Mutable()
```

AST · строки 29–32

```
31 Возвращает Simulation
```

<a id="sym-223179"></a>

## UChaosMovementModeTransition::SetSimulation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMovementModeTransition.h, строка 34 · function

```
void UChaosMovementModeTransition::SetSimulation(UChaosMoverSimulation * InSimulation)
```

Выполняет присваивание Simulation из InSimulation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 34–37

```
36 Записывает в Simulation значение InSimulation
```

<a id="sym-223180"></a>

## UChaosMovementModeTransition::IsDataValid

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMovementModeTransition.h, строка 40 · prototype

```
EDataValidationResult UChaosMovementModeTransition::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222590)

<a id="sym-223181"></a>

## FChaosMoverLayeredMoveAction::GetAuthorStyle

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverActionTypes.h, строка 22 · function

```
const EActionAuthorStyle FChaosMoverLayeredMoveAction::GetAuthorStyle() const
```

AST · строки 22–22

```
22 Возвращает AuthorStyle
```

<a id="sym-223182"></a>

## FChaosMoverLayeredMoveAction::IsNearlyEqual

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverActionTypes.h, строка 40 · function

```
bool FChaosMoverLayeredMoveAction::IsNearlyEqual(const FNetworkPhysicsActionPayload & Other) const
```

AST · строки 40–46

```
42 Объявляет — const FChaosMoverLayeredMoveAction& OtherTyped = static_cast<const FChaosMoverLayeredMoveAction&>(Other);
43 Если (!Move.IsValid() || !OtherTyped.Move.IsValid())
43   Возвращает false
44 Если (Move.GetScriptStruct() != OtherTyped.Move.GetScriptStruct())
44   Возвращает false
45 Возвращает Move.Get<FLayeredMoveBase>().IsNearlyEqualTo(OtherTyped.Move.Get<FLayeredMoveBase>())
```

<a id="sym-223183"></a>

## FChaosMoverLayeredMoveInstanceAction::GetAuthorStyle

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverActionTypes.h, строка 58 · function

```
const EActionAuthorStyle FChaosMoverLayeredMoveInstanceAction::GetAuthorStyle() const
```

AST · строки 58–58

```
58 Возвращает AuthorStyle
```

<a id="sym-223184"></a>

## FChaosMoverLayeredMoveInstanceAction::IsNearlyEqual

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverActionTypes.h, строка 81 · function

```
bool FChaosMoverLayeredMoveInstanceAction::IsNearlyEqual(const FNetworkPhysicsActionPayload & Other) const
```

AST · строки 81–88

```
83 Объявляет — const FChaosMoverLayeredMoveInstanceAction& OtherTyped = static_cast<const FChaosMoverLayeredMoveInstanceAction&>(Other);
84 Если (MoveLogicClass != OtherTyped.MoveLogicClass)
84   Возвращает false
85 Если (!InstancedData.IsValid() || !OtherTyped.InstancedData.IsValid())
85   Возвращает false
86 Если (InstancedData.GetScriptStruct() != OtherTyped.InstancedData.GetScriptStruct())
86   Возвращает false
87 Возвращает InstancedData.Get<FLayeredMoveInstancedData>().IsNearlyEqualTo(OtherTyped.InstancedData.Get<FLayeredMoveInstancedData>())
```

<a id="sym-223185"></a>

## FChaosMoverInstantMovementEffectAction::GetAuthorStyle

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverActionTypes.h, строка 109 · function

```
const EActionAuthorStyle FChaosMoverInstantMovementEffectAction::GetAuthorStyle() const
```

AST · строки 109–112

```
111 Возвращает AuthorStyle
```

<a id="sym-223186"></a>

## FChaosMoverInstantMovementEffectAction::IsNearlyEqual

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverActionTypes.h, строка 131 · function

```
bool FChaosMoverInstantMovementEffectAction::IsNearlyEqual(const FNetworkPhysicsActionPayload & Other) const
```

AST · строки 131–138

```
133 Объявляет — const FChaosMoverInstantMovementEffectAction& OtherTyped = static_cast<const FChaosMoverInstantMovementEffectAction&>(Other);
135 Если (!Effect.IsValid() || !OtherTyped.Effect.IsValid())
135   Возвращает false
136 Если (Effect.GetScriptStruct() != OtherTyped.Effect.GetScriptStruct())
136   Возвращает false
137 Возвращает Effect.Get<FInstantMovementEffect>().IsNearlyEqualTo(OtherTyped.Effect.Get<FInstantMovementEffect>())
```

<a id="sym-223187"></a>

## UChaosMoverBlueprintLibrary::IsNetworkingMovesWithSimActions

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverBlueprintLibrary.h, строка 25 · prototype

```
bool UChaosMoverBlueprintLibrary::IsNetworkingMovesWithSimActions()
```

[Разбор связанной реализации](symbols-0223.md#sym-222596)

Комментарий исходника

```
Returns true if layered moves and instanced move activations queued via QueueLayeredMove/QueueLayeredMoveInstance
are networked via the sim action system (Proposed style: all roles independently detect from
GetLastInputCmd() in PostSim; server-authoritative, cheat-resistant).
Returns false if they are embedded in the input cmd (PreSim detection; client-authoritative, co-op path).
IMPORTANT: when true, BP must detect conditions from GetLastInputCmd() in PostSim, NOT from the PreSim input.
```

<a id="sym-223188"></a>

## UChaosMoverBlueprintLibrary::IsNetworkingInstantMovementEffectsWithSimActions

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverBlueprintLibrary.h, строка 33 · prototype

```
bool UChaosMoverBlueprintLibrary::IsNetworkingInstantMovementEffectsWithSimActions()
```

[Разбор связанной реализации](symbols-0223.md#sym-222597)

Комментарий исходника

```
Returns true if instant movement effects queued via QueueInstantMovementEffect are networked via the
sim action system (Proposed style: all roles independently detect from GetLastInputCmd() in PostSim;
server-authoritative, cheat-resistant).
Returns false if they are embedded in the input cmd (PreSim detection; client-authoritative, co-op path).
IMPORTANT: when true, BP must detect conditions from GetLastInputCmd() in PostSim, NOT from the PreSim input.
```

<a id="sym-223189"></a>

## UChaosMoverBlueprintLibrary::K2_QueueLayeredMove_Authority

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverBlueprintLibrary.h, строка 45 · prototype

```
void UChaosMoverBlueprintLibrary::K2_QueueLayeredMove_Authority(UMoverComponent * MoverComponent,const int32 & MoveAsRawData)
```

Реализация для этой записи пока не установлена.

<a id="sym-223190"></a>

## UChaosMoverBlueprintLibrary::DECLARE_FUNCTION

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverBlueprintLibrary.h, строка 46 · prototype

```
UChaosMoverBlueprintLibrary::DECLARE_FUNCTION(execK2_QueueLayeredMove_Authority)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-223191"></a>

## UChaosMoverBlueprintLibrary::QueueLayeredMoveInstance_Authority

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverBlueprintLibrary.h, строка 56 · prototype

```
void UChaosMoverBlueprintLibrary::QueueLayeredMoveInstance_Authority(UMoverComponent * MoverComponent,TSubclassOf<ULayeredMoveLogic> MoveLogicClass,FLayeredMoveInstancedData & InstancedData)
```

[Разбор связанной реализации](symbols-0223.md#sym-222599)

<a id="sym-223192"></a>

## UChaosMoverBlueprintLibrary::K2_QueueInstantMovementEffect_Authority

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverBlueprintLibrary.h, строка 70 · prototype

```
void UChaosMoverBlueprintLibrary::K2_QueueInstantMovementEffect_Authority(UMoverComponent * MoverComponent,const int32 & EffectAsRawData)
```

Реализация для этой записи пока не установлена.

<a id="sym-223193"></a>

## UChaosMoverBlueprintLibrary::DECLARE_FUNCTION

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverBlueprintLibrary.h, строка 71 · prototype

```
UChaosMoverBlueprintLibrary::DECLARE_FUNCTION(execK2_QueueInstantMovementEffect_Authority)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-223194"></a>

## UChaosMoverBlueprintLibrary::K2_ScheduleLayeredMove_Authority

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverBlueprintLibrary.h, строка 86 · prototype

```
void UChaosMoverBlueprintLibrary::K2_ScheduleLayeredMove_Authority(UMoverComponent * MoverComponent,const int32 & MoveAsRawData)
```

Реализация для этой записи пока не установлена.

<a id="sym-223195"></a>

## UChaosMoverBlueprintLibrary::DECLARE_FUNCTION

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverBlueprintLibrary.h, строка 87 · prototype

```
UChaosMoverBlueprintLibrary::DECLARE_FUNCTION(execK2_ScheduleLayeredMove_Authority)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-223196"></a>

## UChaosMoverBlueprintLibrary::ScheduleLayeredMoveInstance_Authority

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverBlueprintLibrary.h, строка 98 · prototype

```
void UChaosMoverBlueprintLibrary::ScheduleLayeredMoveInstance_Authority(UMoverComponent * MoverComponent,TSubclassOf<ULayeredMoveLogic> MoveLogicClass,FLayeredMoveInstancedData & InstancedData)
```

[Разбор связанной реализации](symbols-0223.md#sym-222602)

<a id="sym-223197"></a>

## UChaosMoverBlueprintLibrary::K2_ScheduleInstantMovementEffect_Authority

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverBlueprintLibrary.h, строка 114 · prototype

```
void UChaosMoverBlueprintLibrary::K2_ScheduleInstantMovementEffect_Authority(UMoverComponent * MoverComponent,const int32 & EffectAsRawData)
```

Реализация для этой записи пока не установлена.

<a id="sym-223198"></a>

## UChaosMoverBlueprintLibrary::DECLARE_FUNCTION

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverBlueprintLibrary.h, строка 115 · prototype

```
UChaosMoverBlueprintLibrary::DECLARE_FUNCTION(execK2_ScheduleInstantMovementEffect_Authority)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-223199"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogChaosMover,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-223200"></a>

## UChaosMoverSimulation::UChaosMoverSimulation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 47 · prototype

```
UChaosMoverSimulation::UChaosMoverSimulation()
```

[Разбор связанной реализации](symbols-0223.md#sym-222608)

<a id="sym-223201"></a>

## UChaosMoverSimulation::GetLocalSimInput

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 51 · prototype

```
const FMoverDataCollection & UChaosMoverSimulation::GetLocalSimInput() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222609)

Комментарий исходника

```
Returns the local simulation input MoverDataCollection, to read local non networked data passed to the simulation by the gameplay thread
```

<a id="sym-223202"></a>

## UChaosMoverSimulation::GetLocalSimInput_Mutable

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 56 · prototype

```
FMoverDataCollection & UChaosMoverSimulation::GetLocalSimInput_Mutable()
```

[Разбор связанной реализации](symbols-0223.md#sym-222610)

Комментарий исходника

```
Returns the local simulation input MoverDataCollection, to pass local non networked data to the simulation
Only available from the gameplay thread
```

<a id="sym-223203"></a>

## UChaosMoverSimulation::GetCurrentMovementMode

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 58 · prototype

```
TWeakObjectPtr<const UBaseMovementMode> UChaosMoverSimulation::GetCurrentMovementMode() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222612)

<a id="sym-223204"></a>

## UChaosMoverSimulation::GetCurrentMovementMode_Mutable

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 59 · prototype

```
TWeakObjectPtr<UBaseMovementMode> UChaosMoverSimulation::GetCurrentMovementMode_Mutable()
```

[Разбор связанной реализации](symbols-0223.md#sym-222614)

<a id="sym-223205"></a>

## UChaosMoverSimulation::FindMovementModeByName

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 60 · prototype

```
TWeakObjectPtr<const UBaseMovementMode> UChaosMoverSimulation::FindMovementModeByName(const FName & Name) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222613)

<a id="sym-223206"></a>

## UChaosMoverSimulation::FindMovementModeByName_Mutable

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 61 · prototype

```
TWeakObjectPtr<UBaseMovementMode> UChaosMoverSimulation::FindMovementModeByName_Mutable(const FName & Name)
```

[Разбор связанной реализации](symbols-0223.md#sym-222615)

<a id="sym-223207"></a>

## UChaosMoverSimulation::HasMovementMode

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 62 · prototype

```
bool UChaosMoverSimulation::HasMovementMode(const FName & Name) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222617)

<a id="sym-223208"></a>

## UChaosMoverSimulation::QueueNextMovementMode

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 63 · prototype

```
void UChaosMoverSimulation::QueueNextMovementMode(FName ModeName)
```

[Разбор связанной реализации](symbols-0223.md#sym-222616)

<a id="sym-223209"></a>

## UChaosMoverSimulation::K2_QueueInstantMovementEffect

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 66 · prototype

```
void UChaosMoverSimulation::K2_QueueInstantMovementEffect(const int32 & EffectAsRawData)
```

[Разбор связанной реализации](symbols-0223.md#sym-222669)

<a id="sym-223210"></a>

## UChaosMoverSimulation::DECLARE_FUNCTION

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 67 · prototype

```
UChaosMoverSimulation::DECLARE_FUNCTION(execK2_QueueInstantMovementEffect)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-223211"></a>

## UChaosMoverSimulation::QueueInstantMovementEffect_Internal

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 70 · prototype

```
void UChaosMoverSimulation::QueueInstantMovementEffect_Internal(TSharedPtr<FInstantMovementEffect> InstantMovementEffect,bool bShouldRollBack=true)
```

[Разбор связанной реализации](symbols-0223.md#sym-222671)

Комментарий исходника

```
Queue an Instant Movement Effect to take place at the end of this frame or start of the next subtick - whichever happens first
```

<a id="sym-223212"></a>

## UChaosMoverSimulation::QueueInstantMovementEffect_Internal

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 72 · prototype

```
void UChaosMoverSimulation::QueueInstantMovementEffect_Internal(const FScheduledInstantMovementEffect & ScheduledInstantMovementEffect,bool bShouldRollBack=true)
```

[Разбор связанной реализации](symbols-0223.md#sym-222672)

Комментарий исходника

```
Queue a scheduled instant movement effect
```

<a id="sym-223213"></a>

## UChaosMoverSimulation::K2_QueueLayeredMove

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 75 · prototype

```
void UChaosMoverSimulation::K2_QueueLayeredMove(const int32 & LayeredMoveAsRawData)
```

[Разбор связанной реализации](symbols-0223.md#sym-222673)

<a id="sym-223214"></a>

## UChaosMoverSimulation::DECLARE_FUNCTION

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 76 · prototype

```
UChaosMoverSimulation::DECLARE_FUNCTION(execK2_QueueLayeredMove)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-223215"></a>

## UChaosMoverSimulation::QueueLayeredMove_Internal

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 79 · prototype

```
void UChaosMoverSimulation::QueueLayeredMove_Internal(TSharedPtr<FLayeredMoveBase> LayeredMove,bool bShouldRollBack=true)
```

[Разбор связанной реализации](symbols-0223.md#sym-222675)

Комментарий исходника

```
Queue a Layered Move to take place at the end of this frame or start of the next subtick - whichever happens first
```

<a id="sym-223216"></a>

## UChaosMoverSimulation::QueueLayeredMove_Internal

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 81 · prototype

```
void UChaosMoverSimulation::QueueLayeredMove_Internal(const FScheduledLayeredMove & ScheduledLayeredMove,bool bShouldRollBack=true)
```

[Разбор связанной реализации](symbols-0223.md#sym-222676)

Комментарий исходника

```
Queue a scheduled layered move
```

<a id="sym-223217"></a>

## UChaosMoverSimulation::QueueLayeredMoveInstance_Internal

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 84 · prototype

```
void UChaosMoverSimulation::QueueLayeredMoveInstance_Internal(TSubclassOf<ULayeredMoveLogic> MoveLogicClass,TSharedRef<FLayeredMoveInstancedData> Data,bool bShouldRollBack=true)
```

[Разбор связанной реализации](symbols-0223.md#sym-222677)

Комментарий исходника

```
Queue a FLayeredMoveInstance activation. Looks up the registered logic by class and constructs the instance.
```

<a id="sym-223218"></a>

## UChaosMoverSimulation::SetRegisteredMoves

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 88 · prototype

```
void UChaosMoverSimulation::SetRegisteredMoves(const TArray<TObjectPtr<ULayeredMoveLogic>> & Moves)
```

[Разбор связанной реализации](symbols-0223.md#sym-222678)

Комментарий исходника

```
Updates the cached snapshot of registered ULayeredMoveLogic objects. Call from the game thread
before each simulation tick to keep the cache current with any dynamic re-registration.
```

<a id="sym-223219"></a>

## UChaosMoverSimulation::K2_QueueMovementModifier

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 91 · prototype

```
FMovementModifierHandle UChaosMoverSimulation::K2_QueueMovementModifier(const int32 & MoveAsRawData)
```

Реализация для этой записи пока не установлена.

<a id="sym-223220"></a>

## UChaosMoverSimulation::DECLARE_FUNCTION

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 92 · prototype

```
UChaosMoverSimulation::DECLARE_FUNCTION(execK2_QueueMovementModifier)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-223221"></a>

## UChaosMoverSimulation::QueueMovementModifier

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 95 · prototype

```
FMovementModifierHandle UChaosMoverSimulation::QueueMovementModifier(TSharedPtr<FMovementModifierBase> Modifier)
```

[Разбор связанной реализации](symbols-0223.md#sym-222680)

Комментарий исходника

```
Queue a Movement Modifier to start during the next simulation frame.
```

<a id="sym-223222"></a>

## UChaosMoverSimulation::FindMovementModifierByType

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 98 · prototype

```
const FMovementModifierBase * UChaosMoverSimulation::FindMovementModifierByType(const UScriptStruct * DataStructType) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222683)

Комментарий исходника

```
Find movement modifier by type (returns the first modifier it finds). Returns nullptr if the modifier couldn't be found
```

<a id="sym-223223"></a>

## UChaosMoverSimulation::FindMovementModifierByType

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 102 · function

```
const ModifierT * UChaosMoverSimulation::FindMovementModifierByType() const
```

AST · строки 102–102

```
102 Возвращает static_cast<const ModifierT*>(FindMovementModifierByType(ModifierT::StaticStruct()))
```

<a id="sym-223224"></a>

## UChaosMoverSimulation::CancelModifierFromHandle

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 106 · prototype

```
void UChaosMoverSimulation::CancelModifierFromHandle(FMovementModifierHandle ModifierHandle)
```

[Разбор связанной реализации](symbols-0223.md#sym-222681)

<a id="sym-223225"></a>

## UChaosMoverSimulation::HasGameplayTag

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 109 · prototype

```
bool UChaosMoverSimulation::HasGameplayTag(FGameplayTag TagToFind,bool bExactMatch) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222682)

<a id="sym-223226"></a>

## UChaosMoverSimulation::GetLocalRole

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 111 · function

```
ENetRole UChaosMoverSimulation::GetLocalRole() const
```

AST · строки 111–111

```
111 Возвращает OwnerLocalRole
```

<a id="sym-223227"></a>

## UChaosMoverSimulation::IsUsingAsyncPhysics

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 112 · function

```
bool UChaosMoverSimulation::IsUsingAsyncPhysics() const
```

AST · строки 112–112

```
112 Возвращает bIsUsingAsyncPhysics
```

<a id="sym-223228"></a>

## UChaosMoverSimulation::ShouldResim

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 114 · prototype

```
bool UChaosMoverSimulation::ShouldResim() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222632)

<a id="sym-223229"></a>

## UChaosMoverSimulation::Init

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 135 · prototype

```
void UChaosMoverSimulation::Init(const FInitParams & InitParams)
```

[Разбор связанной реализации](symbols-0223.md#sym-222622)

<a id="sym-223230"></a>

## UChaosMoverSimulation::SetOwner

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 136 · prototype

```
void UChaosMoverSimulation::SetOwner(const AActor * Owner)
```

[Разбор связанной реализации](symbols-0223.md#sym-222623)

<a id="sym-223231"></a>

## UChaosMoverSimulation::Deinit

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 137 · prototype

```
void UChaosMoverSimulation::Deinit()
```

[Разбор связанной реализации](symbols-0223.md#sym-222624)

<a id="sym-223232"></a>

## UChaosMoverSimulation::ProcessInputs

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 139 · prototype

```
void UChaosMoverSimulation::ProcessInputs(int32 PhysicsStep,const FMoverTimeStep & TimeStep,const UE::ChaosMover::FSimulationInputData & InputData)
```

[Разбор связанной реализации](symbols-0223.md#sym-222630)

<a id="sym-223233"></a>

## UChaosMoverSimulation::SimulationTick

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 140 · prototype

```
void UChaosMoverSimulation::SimulationTick(const FMoverSimContext & SimContext,const FMoverTimeStep & TimeStep,const UE::ChaosMover::FSimulationInputData & InputData,UE::ChaosMover::FSimulationOutputData & OutputData)
```

[Разбор связанной реализации](symbols-0223.md#sym-222631)

<a id="sym-223234"></a>

## UChaosMoverSimulation::ModifyContacts

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 141 · prototype

```
void UChaosMoverSimulation::ModifyContacts(const FMoverTimeStep & TimeStep,const UE::ChaosMover::FSimulationInputData & InputData,const UE::ChaosMover::FSimulationOutputData & OutputData,Chaos::FCollisionContactModifier & Modifier)
```

[Разбор связанной реализации](symbols-0223.md#sym-222633)

<a id="sym-223235"></a>

## UChaosMoverSimulation::AddEvent

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 143 · prototype

```
void UChaosMoverSimulation::AddEvent(TSharedPtr<FMoverSimulationEventData> Event)
```

[Разбор связанной реализации](symbols-0223.md#sym-222651)

<a id="sym-223236"></a>

## UChaosMoverSimulation::GetEvents

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 144 · prototype

```
const TArray<TSharedPtr<FMoverSimulationEventData>> & UChaosMoverSimulation::GetEvents() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222652)

<a id="sym-223237"></a>

## UChaosMoverSimulation::ApplyAction_Internal

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 148 · prototype

```
void UChaosMoverSimulation::ApplyAction_Internal(const TInstancedStruct<FNetworkPhysicsActionPayload> & ActionInstance)
```

[Разбор связанной реализации](symbols-0223.md#sym-222685)

Комментарий исходника

```
INetworkPhysicsActionHandler_Internal: receives scheduled actions enqueued via UNetworkPhysicsComponent::EnqueueScheduledAction_External.
Dispatches to typed handlers based on the action payload type.
```

<a id="sym-223238"></a>

## UChaosMoverSimulation::ApplyNetInputData

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 150 · prototype

```
void UChaosMoverSimulation::ApplyNetInputData(const FMoverInputCmdContext & InNetInputCmd)
```

[Разбор связанной реализации](symbols-0223.md#sym-222618)

<a id="sym-223239"></a>

## UChaosMoverSimulation::BuildNetInputData

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 151 · prototype

```
void UChaosMoverSimulation::BuildNetInputData(FMoverInputCmdContext & OutNetInputCmd) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222619)

<a id="sym-223240"></a>

## UChaosMoverSimulation::ApplyNetStateData

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 152 · prototype

```
void UChaosMoverSimulation::ApplyNetStateData(const FMoverSyncState & InNetSyncState)
```

[Разбор связанной реализации](symbols-0223.md#sym-222620)

<a id="sym-223241"></a>

## UChaosMoverSimulation::BuildNetStateData

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 153 · prototype

```
void UChaosMoverSimulation::BuildNetStateData(FMoverSyncState & OutNetSyncState) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222621)

<a id="sym-223242"></a>

## UChaosMoverSimulation::GetMovementBasisTransform

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 157 · prototype

```
const FTransform & UChaosMoverSimulation::GetMovementBasisTransform() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222640)

Комментарий исходника

```
Movement modes can be relative to a basis transform, which can change at runtime
Returns the movement basis transform, for movement relative to it
```

<a id="sym-223243"></a>

## UChaosMoverSimulation::SetMovementBasisTransform

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 159 · prototype

```
void UChaosMoverSimulation::SetMovementBasisTransform(const FTransform & InMovementBasisTransform)
```

[Разбор связанной реализации](symbols-0223.md#sym-222641)

Комментарий исходника

```
Sets the movement basis transform, for movement relative to it
```

<a id="sym-223244"></a>

## UChaosMoverSimulation::GetDebugSimData

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 164 · prototype

```
FMoverDataCollection & UChaosMoverSimulation::GetDebugSimData()
```

[Разбор связанной реализации](symbols-0223.md#sym-222611)

Комментарий исходника

```
~ Debugging Util functions
Collection for holding extra debug data, that will be sent to the Chaos Visual Debugger for debugging
```

<a id="sym-223245"></a>

## UChaosMoverSimulation::OnInit

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 168 · prototype

```
void UChaosMoverSimulation::OnInit()
```

[Разбор связанной реализации](symbols-0223.md#sym-222628)

<a id="sym-223246"></a>

## UChaosMoverSimulation::OnDeinit

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 169 · prototype

```
void UChaosMoverSimulation::OnDeinit()
```

[Разбор связанной реализации](symbols-0223.md#sym-222629)

<a id="sym-223247"></a>

## UChaosMoverSimulation::OnPreSimulationTick

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 170 · prototype

```
void UChaosMoverSimulation::OnPreSimulationTick(const FMoverTimeStep & TimeStep,const UE::ChaosMover::FSimulationInputData & InputData)
```

[Разбор связанной реализации](symbols-0223.md#sym-222635)

<a id="sym-223248"></a>

## UChaosMoverSimulation::OnSimulationTick

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 171 · prototype

```
void UChaosMoverSimulation::OnSimulationTick(const FMoverSimContext & SimContext,const FMoverTimeStep & TimeStep,const UE::ChaosMover::FSimulationInputData & InputData,UE::ChaosMover::FSimulationOutputData & OutputData)
```

[Разбор связанной реализации](symbols-0223.md#sym-222636)

<a id="sym-223249"></a>

## UChaosMoverSimulation::OnPostSimulationTick

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 172 · prototype

```
void UChaosMoverSimulation::OnPostSimulationTick(const FMoverTimeStep & TimeStep,UE::ChaosMover::FSimulationOutputData & OutputData)
```

[Разбор связанной реализации](symbols-0223.md#sym-222644)

<a id="sym-223250"></a>

## UChaosMoverSimulation::OnModifyContacts

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 173 · prototype

```
void UChaosMoverSimulation::OnModifyContacts(const FMoverTimeStep & TimeStep,const UE::ChaosMover::FSimulationInputData & InputData,const UE::ChaosMover::FSimulationOutputData & OutputData,Chaos::FCollisionContactModifier & Modifier)
```

[Разбор связанной реализации](symbols-0223.md#sym-222650)

<a id="sym-223251"></a>

## UChaosMoverSimulation::OnSimulationRollback

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 174 · prototype

```
void UChaosMoverSimulation::OnSimulationRollback(const FMoverTimeStep & NewTimeStep,const FMoverSyncState & PrevSyncState)
```

[Разбор связанной реализации](symbols-0223.md#sym-222634)

<a id="sym-223252"></a>

## UChaosMoverSimulation::ProcessSimulationEvent

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 176 · prototype

```
void UChaosMoverSimulation::ProcessSimulationEvent(const FMoverSimulationEventData & ModeChangedData)
```

[Разбор связанной реализации](symbols-0223.md#sym-222653)

<a id="sym-223253"></a>

## UChaosMoverSimulation::OnMovementModeChanged

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 177 · prototype

```
void UChaosMoverSimulation::OnMovementModeChanged(const FMovementModeChangedEventData & ModeChangedData)
```

[Разбор связанной реализации](symbols-0223.md#sym-222654)

<a id="sym-223254"></a>

## UChaosMoverSimulation::BackupState

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 180 · prototype

```
void UChaosMoverSimulation::BackupState(FChaosMoverPredictionStateBackup & Out) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222625)

Комментарий исходника

```
Trajectory Prediction
```

<a id="sym-223255"></a>

## UChaosMoverSimulation::RestoreState

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 181 · prototype

```
void UChaosMoverSimulation::RestoreState(const FChaosMoverPredictionStateBackup & In)
```

[Разбор связанной реализации](symbols-0223.md#sym-222626)

<a id="sym-223256"></a>

## UChaosMoverSimulation::PredictTrajectory

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 182 · prototype

```
void UChaosMoverSimulation::PredictTrajectory(const FMoverTimeStep & TimeStep,const UE::ChaosMover::FSimulationInputData & InputData,const FChaosMoverTrajectoryPredictionInputs * PredInputs,const FMoverSyncState & StartSyncState,UE::ChaosMover::FSimulationOutputData & OutputData) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222627)

<a id="sym-223257"></a>

## UChaosMoverSimulation::AttemptTeleport

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 187 · prototype

```
void UChaosMoverSimulation::AttemptTeleport(const FMoverTimeStep & TimeStep,const FTransform & TargetTransform,bool bUseActorRotation,FMoverSyncState & OutputState)
```

[Разбор связанной реализации](symbols-0223.md#sym-222684)

Комментарий исходника

```
Attempt to teleport. This will first check CanTeleport and broadcast simulation events to indicate success or failure.
```

<a id="sym-223258"></a>

## UChaosMoverSimulation::CanTeleport

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 190 · prototype

```
bool UChaosMoverSimulation::CanTeleport(const FTransform & TargetTransform,bool bUseActorRotation,const FMoverSyncState & SyncState)
```

[Разбор связанной реализации](symbols-0223.md#sym-222642)

Комментарий исходника

```
Whether the teleport can happen (does the movement mode allow it? Do we fit at the target transform?)
```

<a id="sym-223259"></a>

## UChaosMoverSimulation::Teleport

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 192 · prototype

```
void UChaosMoverSimulation::Teleport(const FTransform & TargetTransform,const FMoverTimeStep & TimeStep,FMoverSyncState & OutputState)
```

[Разбор связанной реализации](symbols-0223.md#sym-222643)

Комментарий исходника

```
Actually perform the teleport
```

<a id="sym-223260"></a>

## UChaosMoverSimulation::TraceMoverData

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 196 · prototype

```
void UChaosMoverSimulation::TraceMoverData(const FMoverTimeStep & TimeStep,const UE::ChaosMover::FSimulationOutputData & OutputData)
```

[Разбор связанной реализации](symbols-0223.md#sym-222649)

Комментарий исходника

```
Trace mover data to Chaos Visual Debugger
```

<a id="sym-223261"></a>

## UChaosMoverSimulation::GetCurrentSyncState

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 198 · function

```
const FMoverSyncState & UChaosMoverSimulation::GetCurrentSyncState() const
```

Границы Ctags · строки 198–198

```
198 Возвращает CurrentSyncState
```

<a id="sym-223262"></a>

## UChaosMoverSimulation::GetControlledParticle

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 201 · prototype

```
Chaos::FPBDRigidParticleHandle * UChaosMoverSimulation::GetControlledParticle() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222655)

Комментарий исходника

```
Physics state accessors -- callable from IChaosPostSimulationTickInterface implementations.
```

<a id="sym-223263"></a>

## UChaosMoverSimulation::GetCharacterGroundConstraintHandle

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 202 · prototype

```
Chaos::FCharacterGroundConstraintHandle * UChaosMoverSimulation::GetCharacterGroundConstraintHandle() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222656)

<a id="sym-223264"></a>

## UChaosMoverSimulation::GetActuationConstraintHandle

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 203 · prototype

```
Chaos::FPBDJointConstraintHandle * UChaosMoverSimulation::GetActuationConstraintHandle() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222657)

<a id="sym-223265"></a>

## UChaosMoverSimulation::IsNonResimSimProxy

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 204 · prototype

```
bool UChaosMoverSimulation::IsNonResimSimProxy() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222658)

<a id="sym-223266"></a>

## UChaosMoverSimulation::SetControlledParticleDynamic

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 208 · prototype

```
void UChaosMoverSimulation::SetControlledParticleDynamic()
```

[Разбор связанной реализации](symbols-0223.md#sym-222659)

Комментарий исходника

```
Object state -- callable from IChaosPostSimulationTickInterface implementations
(e.g. executor classes that need to switch the particle between dynamic and kinematic).
```

<a id="sym-223267"></a>

## UChaosMoverSimulation::SetControlledParticleKinematic

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 209 · prototype

```
void UChaosMoverSimulation::SetControlledParticleKinematic()
```

[Разбор связанной реализации](symbols-0223.md#sym-222660)

<a id="sym-223268"></a>

## UChaosMoverSimulation::IsControlledParticleDynamic

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 210 · prototype

```
bool UChaosMoverSimulation::IsControlledParticleDynamic() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222661)

<a id="sym-223269"></a>

## UChaosMoverSimulation::IsControlledParticleKinematic

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 211 · prototype

```
bool UChaosMoverSimulation::IsControlledParticleKinematic() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222662)

<a id="sym-223270"></a>

## UChaosMoverSimulation::EnableCharacterGroundConstraint

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 215 · prototype

```
void UChaosMoverSimulation::EnableCharacterGroundConstraint()
```

[Разбор связанной реализации](symbols-0223.md#sym-222663)

Комментарий исходника

```
Constraint enable helpers -- called by IChaosPostSimulationTickInterface implementations
to re-enable the constraint after the simulation disables it upfront each tick.
```

<a id="sym-223271"></a>

## UChaosMoverSimulation::EnableActuationConstraint

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 216 · prototype

```
void UChaosMoverSimulation::EnableActuationConstraint()
```

[Разбор связанной реализации](symbols-0223.md#sym-222666)

<a id="sym-223272"></a>

## UChaosMoverSimulation::SetActuationTargetTransform

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 219 · prototype

```
void UChaosMoverSimulation::SetActuationTargetTransform(const FTransform & TargetTransform)
```

[Разбор связанной реализации](symbols-0223.md#sym-222638)

Комментарий исходника

```
Target transform for the actuation joint -- callable from pathed movement mode.
```

<a id="sym-223273"></a>

## UChaosMoverSimulation::DisableCharacterGroundConstraint

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 223 · prototype

```
void UChaosMoverSimulation::DisableCharacterGroundConstraint()
```

[Разбор связанной реализации](symbols-0223.md#sym-222664)

Комментарий исходника

```
Character ground constraint
```

<a id="sym-223274"></a>

## UChaosMoverSimulation::IsCharacterGroundConstraintEnabled

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 224 · prototype

```
bool UChaosMoverSimulation::IsCharacterGroundConstraintEnabled() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222665)

<a id="sym-223275"></a>

## UChaosMoverSimulation::DisableActuationConstraint

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 227 · prototype

```
void UChaosMoverSimulation::DisableActuationConstraint()
```

[Разбор связанной реализации](symbols-0223.md#sym-222667)

Комментарий исходника

```
General purpose actuation joint constraint
```

<a id="sym-223276"></a>

## UChaosMoverSimulation::IsActuationConstraintEnabled

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 228 · prototype

```
bool UChaosMoverSimulation::IsActuationConstraintEnabled() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222668)

<a id="sym-223277"></a>

## UChaosMoverSimulation::TeleportActuationTarget

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 229 · prototype

```
void UChaosMoverSimulation::TeleportActuationTarget(const FTransform & TargetTransform,bool AlsoTeleportControlledParticle=false)
```

[Разбор связанной реализации](symbols-0223.md#sym-222639)

<a id="sym-223278"></a>

## UChaosMoverSimulation::UpdateEvents

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 263 · prototype

```
void UChaosMoverSimulation::UpdateEvents(const FMoverTimeStep & TimeStep,UE::ChaosMover::FSimulationOutputData & OutputData)
```

[Разбор связанной реализации](symbols-0223.md#sym-222646)

<a id="sym-223279"></a>

## UChaosMoverSimulation::BuildPostSimContext

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulation.h, строка 264 · prototype

```
FChaosMoverPostSimContext UChaosMoverSimulation::BuildPostSimContext(const FMoverTimeStep & TimeStep,UE::ChaosMover::FSimulationOutputData & OutputData)
```

[Разбор связанной реализации](symbols-0223.md#sym-222637)

<a id="sym-223280"></a>

## UE::ChaosMover::FSimulationInputData::Reset

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 38 · function

```
void UE::ChaosMover::FSimulationInputData::Reset()
```

AST · строки 38–42

```
40 Вызывает InputCmd.Reset()
41 Вызывает AuxInputState.AuxStateCollection.Empty()
```

<a id="sym-223281"></a>

## UE::ChaosMover::GetDebugSimData

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 61 · prototype

```
FMoverDataCollection & UE::ChaosMover::GetDebugSimData(UChaosMoverSimulation * Simulation)
```

[Разбор связанной реализации](symbols-0223.md#sym-222689)

Комментарий исходника

```
Util function to be able to get the debug sim data collection from a UChaosMoverSimulation from another plugin,
without including ChaosMoverSimulation.h
```

<a id="sym-223282"></a>

## UE::ChaosMover::FGroundDynamicsInfo::FGroundDynamicsInfo

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 70 · prototype

```
UE::ChaosMover::FGroundDynamicsInfo::FGroundDynamicsInfo()
```

[Разбор связанной реализации](symbols-0223.md#sym-222686)

<a id="sym-223283"></a>

## UE::ChaosMover::FGroundDynamicsInfo::FGroundDynamicsInfo

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 71 · prototype

```
UE::ChaosMover::FGroundDynamicsInfo::FGroundDynamicsInfo(const FFloorCheckResult & InFloorResult)
```

[Разбор связанной реализации](symbols-0223.md#sym-222687)

<a id="sym-223284"></a>

## FChaosMoverPredictedTrajectoryData::GetScriptStruct

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 96 · function

```
UScriptStruct * FChaosMoverPredictedTrajectoryData::GetScriptStruct() const
```

Возвращает результат StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает StaticStruct()
```

<a id="sym-223285"></a>

## FChaosMoverPredictedTrajectoryData::Clone

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 101 · function

```
FMoverDataStructBase * FChaosMoverPredictedTrajectoryData::Clone() const
```

AST · строки 101–104

```
103 Возвращает new FChaosMoverPredictedTrajectoryData(*this)
```

<a id="sym-223286"></a>

## FChaosMoverPredictedTrajectoryData::ShouldReconcile

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 106 · function

```
bool FChaosMoverPredictedTrajectoryData::ShouldReconcile(const FMoverDataStructBase & AuthorityState) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 106–109

```
108 Возвращает false
```

<a id="sym-223287"></a>

## FChaosMoverPredictedTrajectoryData::Interpolate

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 111 · function

```
void FChaosMoverPredictedTrajectoryData::Interpolate(const FMoverDataStructBase & From,const FMoverDataStructBase & To,float Pct)
```

AST · строки 111–115

```
114 Записывает в *this значение static_cast<const FChaosMoverPredictedTrajectoryData&>(To)
```

<a id="sym-223288"></a>

## FChaosMoverPredictedTrajectoryData::Merge

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 117 · function

```
void FChaosMoverPredictedTrajectoryData::Merge(const FMoverDataStructBase & From)
```

AST · строки 117–117

```
117 Пустое тело функции.
```

<a id="sym-223289"></a>

## FChaosMoverTrajectoryPredictionInputs::GetScriptStruct

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 141 · function

```
UScriptStruct * FChaosMoverTrajectoryPredictionInputs::GetScriptStruct() const
```

Возвращает результат StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–144

```
143 Возвращает StaticStruct()
```

<a id="sym-223290"></a>

## FChaosMoverTrajectoryPredictionInputs::Clone

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 146 · function

```
FMoverDataStructBase * FChaosMoverTrajectoryPredictionInputs::Clone() const
```

AST · строки 146–149

```
148 Возвращает new FChaosMoverTrajectoryPredictionInputs(*this)
```

<a id="sym-223291"></a>

## FChaosMoverTrajectoryPredictionInputs::ShouldReconcile

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 151 · function

```
bool FChaosMoverTrajectoryPredictionInputs::ShouldReconcile(const FMoverDataStructBase & AuthorityState) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 151–154

```
153 Возвращает false
```

<a id="sym-223292"></a>

## FChaosMoverTrajectoryPredictionInputs::Interpolate

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 156 · function

```
void FChaosMoverTrajectoryPredictionInputs::Interpolate(const FMoverDataStructBase & From,const FMoverDataStructBase & To,float Pct)
```

AST · строки 156–159

```
158 Записывает в *this значение static_cast<const FChaosMoverTrajectoryPredictionInputs&>((Pct < 0.5f) ? From : To)
```

<a id="sym-223293"></a>

## FChaosMoverTrajectoryPredictionInputs::Merge

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 161 · function

```
void FChaosMoverTrajectoryPredictionInputs::Merge(const FMoverDataStructBase & From)
```

AST · строки 161–161

```
161 Пустое тело функции.
```

<a id="sym-223294"></a>

## FChaosMoverGroundSimState::Clone

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 180 · function

```
FMoverDataStructBase * FChaosMoverGroundSimState::Clone() const
```

AST · строки 180–183

```
182 Возвращает new FChaosMoverGroundSimState(*this)
```

<a id="sym-223295"></a>

## FChaosMoverGroundSimState::GetScriptStruct

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 186 · function

```
UScriptStruct * FChaosMoverGroundSimState::GetScriptStruct() const
```

Возвращает результат StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–189

```
188 Возвращает StaticStruct()
```

<a id="sym-223296"></a>

## FChaosMovementBasis::NetSerialize

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 202 · prototype

```
bool FChaosMovementBasis::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-0223.md#sym-222690)

Комментарий исходника

```
Implementation of FMoverDataStructBase
```

<a id="sym-223297"></a>

## FChaosMovementBasis::Clone

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 203 · prototype

```
FMoverDataStructBase * FChaosMovementBasis::Clone() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222691)

<a id="sym-223298"></a>

## FChaosMovementBasis::GetScriptStruct

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 204 · prototype

```
UScriptStruct * FChaosMovementBasis::GetScriptStruct() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222692)

<a id="sym-223299"></a>

## FChaosMovementBasis::ToString

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 205 · prototype

```
void FChaosMovementBasis::ToString(FAnsiStringBuilderBase & Out) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222693)

<a id="sym-223300"></a>

## FChaosMovementBasis::ShouldReconcile

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 206 · prototype

```
bool FChaosMovementBasis::ShouldReconcile(const FMoverDataStructBase & AuthorityState) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222694)

<a id="sym-223301"></a>

## FChaosMovementBasis::Interpolate

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 207 · prototype

```
void FChaosMovementBasis::Interpolate(const FMoverDataStructBase & From,const FMoverDataStructBase & To,float Pct)
```

[Разбор связанной реализации](symbols-0223.md#sym-222695)

<a id="sym-223302"></a>

## FChaosMovementBasis::Merge

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 208 · prototype

```
void FChaosMovementBasis::Merge(const FMoverDataStructBase & From)
```

[Разбор связанной реализации](symbols-0223.md#sym-222696)

<a id="sym-223303"></a>

## FChaosMoverSimulationDefaultInputs::FChaosMoverSimulationDefaultInputs

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 223 · function

```
FChaosMoverSimulationDefaultInputs::FChaosMoverSimulationDefaultInputs()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 223–226

```
225 Вызывает Reset()
```

<a id="sym-223304"></a>

## FChaosMoverSimulationDefaultInputs::Reset

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 228 · prototype

```
void FChaosMoverSimulationDefaultInputs::Reset()
```

[Разбор связанной реализации](symbols-0223.md#sym-222688)

<a id="sym-223305"></a>

## FChaosMoverSimulationDefaultInputs::Clone

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 231 · function

```
FMoverDataStructBase * FChaosMoverSimulationDefaultInputs::Clone() const
```

AST · строки 231–234

```
233 Возвращает new FChaosMoverSimulationDefaultInputs(*this)
```

<a id="sym-223306"></a>

## FChaosMoverSimulationDefaultInputs::GetScriptStruct

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 237 · function

```
UScriptStruct * FChaosMoverSimulationDefaultInputs::GetScriptStruct() const
```

Возвращает результат StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–240

```
239 Возвращает StaticStruct()
```

<a id="sym-223307"></a>

## FChaosMoverTimeStepDebugData::Clone

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 290 · prototype

```
FMoverDataStructBase * FChaosMoverTimeStepDebugData::Clone() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222698)

<a id="sym-223308"></a>

## FChaosMoverTimeStepDebugData::GetScriptStruct

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 291 · prototype

```
UScriptStruct * FChaosMoverTimeStepDebugData::GetScriptStruct() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222699)

<a id="sym-223309"></a>

## FChaosMoverTimeStepDebugData::SetTimeStep

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 293 · prototype

```
void FChaosMoverTimeStepDebugData::SetTimeStep(const FMoverTimeStep & InTimeStep)
```

[Разбор связанной реализации](symbols-0223.md#sym-222697)

<a id="sym-223310"></a>

## FNetworkPhysicsDebugData::Clone

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 313 · prototype

```
FMoverDataStructBase * FNetworkPhysicsDebugData::Clone() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222700)

<a id="sym-223311"></a>

## FNetworkPhysicsDebugData::GetScriptStruct

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 314 · prototype

```
UScriptStruct * FNetworkPhysicsDebugData::GetScriptStruct() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222702)

<a id="sym-223312"></a>

## FNetworkPhysicsDebugData::Set

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 316 · prototype

```
void FNetworkPhysicsDebugData::Set(const FAsyncNetworkPhysicsComponent * NetworkPhysicsComponent)
```

[Разбор связанной реализации](symbols-0223.md#sym-222701)

<a id="sym-223313"></a>

## FChaosMoverSimulationEventsDebugData::Clone

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 350 · function

```
FMoverDataStructBase * FChaosMoverSimulationEventsDebugData::Clone() const
```

AST · строки 350–353

```
352 Возвращает new FChaosMoverSimulationEventsDebugData(*this)
```

<a id="sym-223314"></a>

## FChaosMoverSimulationEventsDebugData::GetScriptStruct

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 355 · function

```
UScriptStruct * FChaosMoverSimulationEventsDebugData::GetScriptStruct() const
```

Возвращает результат StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 355–358

```
357 Возвращает StaticStruct()
```

<a id="sym-223315"></a>

## FChaosWaterResultData::FChaosWaterResultData

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 376 · prototype

```
FChaosWaterResultData::FChaosWaterResultData()
```

Явное объявление · строки 376–376

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-223316"></a>

## FChaosWaterResultData::~FChaosWaterResultData

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 377 · prototype

```
FChaosWaterResultData::~FChaosWaterResultData()
```

Явное объявление · строки 377–377

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-223317"></a>

## FChaosWaterResultData::Clone

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 379 · function

```
FMoverDataStructBase * FChaosWaterResultData::Clone() const
```

AST · строки 379–382

```
381 Возвращает new FChaosWaterResultData(*this)
```

<a id="sym-223318"></a>

## FChaosWaterResultData::GetScriptStruct

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 384 · function

```
UScriptStruct * FChaosWaterResultData::GetScriptStruct() const
```

Возвращает результат StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 384–387

```
386 Возвращает StaticStruct()
```

<a id="sym-223319"></a>

## FChaosWaterResultData::ToString

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 389 · prototype

```
void FChaosWaterResultData::ToString(FAnsiStringBuilderBase & Out) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222703)

<a id="sym-223320"></a>

## FChaosWaterResultData::ShouldReconcile

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 390 · prototype

```
bool FChaosWaterResultData::ShouldReconcile(const FMoverDataStructBase & AuthorityState) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222704)

<a id="sym-223321"></a>

## FChaosWaterResultData::Interpolate

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 391 · prototype

```
void FChaosWaterResultData::Interpolate(const FMoverDataStructBase & From,const FMoverDataStructBase & To,float Pct)
```

[Разбор связанной реализации](symbols-0223.md#sym-222705)

<a id="sym-223322"></a>

## FChaosWaterResultData::Merge

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 392 · prototype

```
void FChaosWaterResultData::Merge(const FMoverDataStructBase & From)
```

[Разбор связанной реализации](symbols-0223.md#sym-222706)

<a id="sym-223323"></a>

## FChaosWaterResultData::Decay

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 393 · prototype

```
void FChaosWaterResultData::Decay(float DecayAmount)
```

[Разбор связанной реализации](symbols-0223.md#sym-222707)

<a id="sym-223324"></a>

## IChaosCharacterMovementModeInterface::GetTargetHeight

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 408 · prototype

```
float IChaosCharacterMovementModeInterface::GetTargetHeight() const
```

Явное объявление · строки 408–408

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-223325"></a>

## IChaosCharacterMovementModeInterface::GetGroundQueryRadius

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 411 · prototype

```
float IChaosCharacterMovementModeInterface::GetGroundQueryRadius() const
```

Явное объявление · строки 411–411

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-223326"></a>

## IChaosCharacterMovementModeInterface::GetMaxWalkSlopeCosine

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 414 · prototype

```
float IChaosCharacterMovementModeInterface::GetMaxWalkSlopeCosine() const
```

Явное объявление · строки 414–414

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-223327"></a>

## IChaosCharacterMovementModeInterface::ShouldCharacterRemainUpright

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 417 · prototype

```
bool IChaosCharacterMovementModeInterface::ShouldCharacterRemainUpright() const
```

Явное объявление · строки 417–417

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-223328"></a>

## IChaosCharacterMovementModeInterface::GetMaxSpeed

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 420 · prototype

```
float IChaosCharacterMovementModeInterface::GetMaxSpeed() const
```

Явное объявление · строки 420–420

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-223329"></a>

## IChaosCharacterMovementModeInterface::OverrideMaxSpeed

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 423 · prototype

```
void IChaosCharacterMovementModeInterface::OverrideMaxSpeed(float Value)
```

Явное объявление · строки 423–423

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-223330"></a>

## IChaosCharacterMovementModeInterface::ClearMaxSpeedOverride

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 426 · prototype

```
void IChaosCharacterMovementModeInterface::ClearMaxSpeedOverride()
```

Явное объявление · строки 426–426

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-223331"></a>

## IChaosCharacterMovementModeInterface::GetAcceleration

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 429 · prototype

```
float IChaosCharacterMovementModeInterface::GetAcceleration() const
```

Явное объявление · строки 429–429

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-223332"></a>

## IChaosCharacterMovementModeInterface::OverrideAcceleration

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 432 · prototype

```
void IChaosCharacterMovementModeInterface::OverrideAcceleration(float Value)
```

Явное объявление · строки 432–432

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-223333"></a>

## IChaosCharacterMovementModeInterface::ClearAccelerationOverride

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 435 · prototype

```
void IChaosCharacterMovementModeInterface::ClearAccelerationOverride()
```

Явное объявление · строки 435–435

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-223334"></a>

## IChaosCharacterMovementModeInterface::UpdateCurrentFloor

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 438 · prototype

```
void IChaosCharacterMovementModeInterface::UpdateCurrentFloor(const FMoverTimeStep & TimeStep) const
```

Явное объявление · строки 438–438

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-223335"></a>

## IChaosCharacterConstraintMovementModeInterface::GetTargetHeight

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 453 · prototype

```
float IChaosCharacterConstraintMovementModeInterface::GetTargetHeight() const
```

Явное объявление · строки 453–453

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-223336"></a>

## IChaosCharacterConstraintMovementModeInterface::ShouldEnableConstraint

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 454 · prototype

```
bool IChaosCharacterConstraintMovementModeInterface::ShouldEnableConstraint() const
```

Явное объявление · строки 454–454

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-223337"></a>

## IChaosCharacterConstraintMovementModeInterface::UpdateConstraintSettings

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 455 · prototype

```
void IChaosCharacterConstraintMovementModeInterface::UpdateConstraintSettings(Chaos::FCharacterGroundConstraintSettings & ConstraintSettings) const
```

Явное объявление · строки 455–455

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-223338"></a>

## IChaosPreSimulationTickInterface::PreSimulationTick_Async

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 493 · prototype

```
void IChaosPreSimulationTickInterface::PreSimulationTick_Async(FChaosMoverPreSimContext & Context)
```

Явное объявление · строки 493–493

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-223339"></a>

## IChaosPostSimulationTickInterface::PostSimulationTick_Async

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 540 · prototype

```
void IChaosPostSimulationTickInterface::PostSimulationTick_Async(FChaosMoverPostSimContext & Context)
```

Явное объявление · строки 540–540

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-223340"></a>

## FStanceModifiedEventData::FStanceModifiedEventData

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 571 · function

```
FStanceModifiedEventData::FStanceModifiedEventData(const FMoverTimeStep & InEventTime,EStanceMode InOldStance,EStanceMode InNewStance,FEventProcessedCallbackPtr InEventProcessedCallback=nullptr)
```

AST · строки 571–577

```
572 Инициализирует — : FMoverSimulationEventData(InEventTime, InEventProcessedCallback) , OldStance(InOldStance) , NewStance(InNewStance)
576 Записывает в bReEmitOnResim значение true
```

<a id="sym-223341"></a>

## FStanceModifiedEventData::FStanceModifiedEventData

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 578 · function

```
FStanceModifiedEventData::FStanceModifiedEventData()
```

Выполняет присваивание bReEmitOnResim из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 578–581

```
580 Записывает в bReEmitOnResim значение true
```

<a id="sym-223342"></a>

## FStanceModifiedEventData::GetScriptStruct

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 583 · function

```
UScriptStruct * FStanceModifiedEventData::GetScriptStruct() const
```

Возвращает результат FStanceModifiedEventData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 583–586

```
585 Возвращает FStanceModifiedEventData::StaticStruct()
```

<a id="sym-223343"></a>

## FStanceModifiedEventData::IsEqual

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 588 · function

```
bool FStanceModifiedEventData::IsEqual(const FMoverSimulationEventData & Other,int32 ServerFrameDiffTolerance=0) const
```

AST · строки 588–599

```
590 Если (Super::IsEqual(Other, ServerFrameDiffTolerance))
592   Объявляет — const FStanceModifiedEventData& TypedOther = static_cast<const FStanceModifiedEventData&>(Other);
593   Возвращает (OldStance == TypedOther.OldStance) && (NewStance == TypedOther.NewStance)
595 Иначе
597   Возвращает false
```

<a id="sym-223344"></a>

## FChaosNetInstantMovementEffect::AsScheduledInstantMovementEffect

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 656 · function

```
FScheduledInstantMovementEffect FChaosNetInstantMovementEffect::AsScheduledInstantMovementEffect() const
```

AST · строки 656–661

```
658 Возвращает FScheduledInstantMovementEffect( FMoverSchedulingInfo(FMoverTime(IssuanceServerFrame, /* TimeMs = */ 0.0), FMoverTime(ExecutionServerFrame, /* TimeMs = */ 0.0), /* bIsFixedDt = */ true), TSharedPtr<FInstantMovementEffect>(ensure(Effect.IsValid()) ? Effect.Get().Clone() : nullptr))
```

<a id="sym-223345"></a>

## FChaosNetInstantMovementEffectsQueue::Add

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 675 · prototype

```
void FChaosNetInstantMovementEffectsQueue::Add(const FScheduledInstantMovementEffect & Effect,bool bShouldRollBack,uint8 UniqueID)
```

[Разбор связанной реализации](symbols-0223.md#sym-222708)

<a id="sym-223346"></a>

## FChaosNetInstantMovementEffectsQueue::operator =

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 678 · prototype

```
FChaosNetInstantMovementEffectsQueue & FChaosNetInstantMovementEffectsQueue::operator =(const TArray<FChaosScheduledInstantMovementEffect> & ScheduledInstantEffects)
```

[Разбор связанной реализации](symbols-0223.md#sym-222709)

Комментарий исходника

```
This function is used for debugging (sending to CVD)
```

<a id="sym-223347"></a>

## FChaosNetInstantMovementEffectsQueue::Clone

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 680 · prototype

```
FMoverDataStructBase * FChaosNetInstantMovementEffectsQueue::Clone() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222711)

<a id="sym-223348"></a>

## FChaosNetInstantMovementEffectsQueue::NetSerialize

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 681 · prototype

```
bool FChaosNetInstantMovementEffectsQueue::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-0223.md#sym-222710)

<a id="sym-223349"></a>

## FChaosNetInstantMovementEffectsQueue::GetScriptStruct

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 682 · prototype

```
UScriptStruct * FChaosNetInstantMovementEffectsQueue::GetScriptStruct() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222714)

<a id="sym-223350"></a>

## FChaosNetInstantMovementEffectsQueue::ToString

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 683 · prototype

```
void FChaosNetInstantMovementEffectsQueue::ToString(FAnsiStringBuilderBase & Out) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222712)

<a id="sym-223351"></a>

## FChaosNetInstantMovementEffectsQueue::ShouldReconcile

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 684 · prototype

```
bool FChaosNetInstantMovementEffectsQueue::ShouldReconcile(const FMoverDataStructBase & AuthorityState) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222715)

<a id="sym-223352"></a>

## FChaosNetInstantMovementEffectsQueue::Interpolate

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 685 · prototype

```
void FChaosNetInstantMovementEffectsQueue::Interpolate(const FMoverDataStructBase & From,const FMoverDataStructBase & To,float Pct)
```

[Разбор связанной реализации](symbols-0223.md#sym-222713)

<a id="sym-223353"></a>

## FChaosNetInstantMovementEffectsQueue::Merge

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 686 · prototype

```
void FChaosNetInstantMovementEffectsQueue::Merge(const FMoverDataStructBase & From)
```

[Разбор связанной реализации](symbols-0223.md#sym-222716)

<a id="sym-223354"></a>

## FChaosNetInstantMovementEffectsQueue::Decay

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 687 · prototype

```
void FChaosNetInstantMovementEffectsQueue::Decay(float DecayAmount)
```

[Разбор связанной реализации](symbols-0223.md#sym-222717)

<a id="sym-223355"></a>

## FChaosNetLayeredMove::AsScheduledLayeredMove

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 728 · function

```
FScheduledLayeredMove FChaosNetLayeredMove::AsScheduledLayeredMove() const
```

AST · строки 728–733

```
730 Возвращает FScheduledLayeredMove( FMoverSchedulingInfo(FMoverTime(IssuanceServerFrame, /* TimeMs = */ 0.0), FMoverTime(ExecutionServerFrame, /* TimeMs = */ 0.0), /* bIsFixedDt = */ true), TSharedPtr<FLayeredMoveBase>(ensure(Move.IsValid()) ? Move.Get().Clone() : nullptr))
```

<a id="sym-223356"></a>

## FChaosNetLayeredMovesQueue::Add

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 747 · prototype

```
void FChaosNetLayeredMovesQueue::Add(const FScheduledLayeredMove & InScheduledLayeredMove,bool bShouldRollBack,uint8 UniqueID)
```

[Разбор связанной реализации](symbols-0223.md#sym-222718)

<a id="sym-223357"></a>

## FChaosNetLayeredMovesQueue::operator =

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 750 · prototype

```
FChaosNetLayeredMovesQueue & FChaosNetLayeredMovesQueue::operator =(const TArray<FChaosScheduledLayeredMove> & LayeredMovesQueue)
```

[Разбор связанной реализации](symbols-0223.md#sym-222719)

Комментарий исходника

```
This function is used for debugging (sending to CVD)
```

<a id="sym-223358"></a>

## FChaosNetLayeredMovesQueue::Clone

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 752 · prototype

```
FMoverDataStructBase * FChaosNetLayeredMovesQueue::Clone() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222720)

<a id="sym-223359"></a>

## FChaosNetLayeredMovesQueue::NetSerialize

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 753 · prototype

```
bool FChaosNetLayeredMovesQueue::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-0223.md#sym-222721)

<a id="sym-223360"></a>

## FChaosNetLayeredMovesQueue::GetScriptStruct

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 754 · prototype

```
UScriptStruct * FChaosNetLayeredMovesQueue::GetScriptStruct() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222722)

<a id="sym-223361"></a>

## FChaosNetLayeredMovesQueue::ToString

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 755 · prototype

```
void FChaosNetLayeredMovesQueue::ToString(FAnsiStringBuilderBase & Out) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222723)

<a id="sym-223362"></a>

## FChaosNetLayeredMovesQueue::ShouldReconcile

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 756 · prototype

```
bool FChaosNetLayeredMovesQueue::ShouldReconcile(const FMoverDataStructBase & AuthorityState) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222724)

<a id="sym-223363"></a>

## FChaosNetLayeredMovesQueue::Interpolate

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 757 · prototype

```
void FChaosNetLayeredMovesQueue::Interpolate(const FMoverDataStructBase & From,const FMoverDataStructBase & To,float Pct)
```

[Разбор связанной реализации](symbols-0223.md#sym-222725)

<a id="sym-223364"></a>

## FChaosNetLayeredMovesQueue::Merge

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 758 · prototype

```
void FChaosNetLayeredMovesQueue::Merge(const FMoverDataStructBase & From)
```

[Разбор связанной реализации](symbols-0223.md#sym-222726)

<a id="sym-223365"></a>

## FChaosNetLayeredMovesQueue::Decay

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 759 · prototype

```
void FChaosNetLayeredMovesQueue::Decay(float DecayAmount)
```

[Разбор связанной реализации](symbols-0223.md#sym-222727)

<a id="sym-223366"></a>

## FChaosNetLayeredMoveInstancesQueue::Add

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 812 · prototype

```
void FChaosNetLayeredMoveInstancesQueue::Add(const FChaosScheduledLayeredMoveInstance & Scheduled,bool bShouldRollBack,uint8 UniqueID)
```

[Разбор связанной реализации](symbols-0223.md#sym-222728)

<a id="sym-223367"></a>

## FChaosNetLayeredMoveInstancesQueue::operator =

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 815 · prototype

```
FChaosNetLayeredMoveInstancesQueue & FChaosNetLayeredMoveInstancesQueue::operator =(const TArray<FChaosScheduledLayeredMoveInstance> & ScheduledMoves)
```

[Разбор связанной реализации](symbols-0223.md#sym-222729)

Комментарий исходника

```
Used for debugging (sending to CVD): converts the SM-internal scheduled queue.
```

<a id="sym-223368"></a>

## FChaosNetLayeredMoveInstancesQueue::Clone

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 817 · prototype

```
FMoverDataStructBase * FChaosNetLayeredMoveInstancesQueue::Clone() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222730)

<a id="sym-223369"></a>

## FChaosNetLayeredMoveInstancesQueue::NetSerialize

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 818 · prototype

```
bool FChaosNetLayeredMoveInstancesQueue::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-0223.md#sym-222731)

<a id="sym-223370"></a>

## FChaosNetLayeredMoveInstancesQueue::GetScriptStruct

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 819 · prototype

```
UScriptStruct * FChaosNetLayeredMoveInstancesQueue::GetScriptStruct() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222732)

<a id="sym-223371"></a>

## FChaosNetLayeredMoveInstancesQueue::ToString

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 820 · prototype

```
void FChaosNetLayeredMoveInstancesQueue::ToString(FAnsiStringBuilderBase & Out) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222733)

<a id="sym-223372"></a>

## FChaosNetLayeredMoveInstancesQueue::ShouldReconcile

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 821 · prototype

```
bool FChaosNetLayeredMoveInstancesQueue::ShouldReconcile(const FMoverDataStructBase & AuthorityState) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222734)

<a id="sym-223373"></a>

## FChaosNetLayeredMoveInstancesQueue::Interpolate

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 822 · prototype

```
void FChaosNetLayeredMoveInstancesQueue::Interpolate(const FMoverDataStructBase & From,const FMoverDataStructBase & To,float Pct)
```

[Разбор связанной реализации](symbols-0223.md#sym-222735)

<a id="sym-223374"></a>

## FChaosNetLayeredMoveInstancesQueue::Merge

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 823 · prototype

```
void FChaosNetLayeredMoveInstancesQueue::Merge(const FMoverDataStructBase & From)
```

[Разбор связанной реализации](symbols-0223.md#sym-222736)

<a id="sym-223375"></a>

## FChaosNetLayeredMoveInstancesQueue::Decay

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 824 · prototype

```
void FChaosNetLayeredMoveInstancesQueue::Decay(float DecayAmount)
```

[Разбор связанной реализации](symbols-0223.md#sym-222737)

<a id="sym-223376"></a>

## FAsyncLocalOnlyInstantMovementEffect::FAsyncLocalOnlyInstantMovementEffect

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 835 · function

```
FAsyncLocalOnlyInstantMovementEffect::FAsyncLocalOnlyInstantMovementEffect()
```

AST · строки 835–835

```
835 Пустое тело функции.
```

<a id="sym-223377"></a>

## FAsyncLocalOnlyInstantMovementEffect::~FAsyncLocalOnlyInstantMovementEffect

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 836 · prototype

```
FAsyncLocalOnlyInstantMovementEffect::~FAsyncLocalOnlyInstantMovementEffect()
```

Явное объявление · строки 836–836

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-223378"></a>

## FAsyncLocalOnlyInstantMovementEffect::ApplyMovementEffect_Async

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 842 · prototype

```
bool FAsyncLocalOnlyInstantMovementEffect::ApplyMovementEffect_Async(FApplyMovementEffectParams_Async & ApplyEffectParams,FMoverSyncState & OutputState)
```

[Разбор связанной реализации](symbols-0223.md#sym-222738)

<a id="sym-223379"></a>

## FAsyncLocalOnlyInstantMovementEffect::Clone

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 843 · prototype

```
FInstantMovementEffect * FAsyncLocalOnlyInstantMovementEffect::Clone() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222739)

<a id="sym-223380"></a>

## FAsyncLocalOnlyInstantMovementEffect::GetScriptStruct

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 845 · prototype

```
UScriptStruct * FAsyncLocalOnlyInstantMovementEffect::GetScriptStruct() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222740)

Комментарий исходника

```
No NetSerialize override, this is a local only effect
```

<a id="sym-223381"></a>

## FAsyncLocalOnlyInstantMovementEffect::ToSimpleString

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 846 · prototype

```
FString FAsyncLocalOnlyInstantMovementEffect::ToSimpleString() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222741)

<a id="sym-223382"></a>

## FDebugTeleportToInstantMovementEffect::FDebugTeleportToInstantMovementEffect

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 855 · function

```
FDebugTeleportToInstantMovementEffect::FDebugTeleportToInstantMovementEffect()
```

AST · строки 855–855

```
855 Пустое тело функции.
```

<a id="sym-223383"></a>

## FDebugTeleportToInstantMovementEffect::~FDebugTeleportToInstantMovementEffect

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 856 · function

```
FDebugTeleportToInstantMovementEffect::~FDebugTeleportToInstantMovementEffect()
```

AST · строки 856–856

```
856 Пустое тело функции.
```

<a id="sym-223384"></a>

## FDebugTeleportToInstantMovementEffect::ApplyMovementEffect_Async

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 862 · prototype

```
bool FDebugTeleportToInstantMovementEffect::ApplyMovementEffect_Async(FApplyMovementEffectParams_Async & ApplyEffectParams,FMoverSyncState & OutputState)
```

[Разбор связанной реализации](symbols-0223.md#sym-222742)

<a id="sym-223385"></a>

## FDebugTeleportToInstantMovementEffect::Clone

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 863 · prototype

```
FInstantMovementEffect * FDebugTeleportToInstantMovementEffect::Clone() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222743)

<a id="sym-223386"></a>

## FDebugTeleportToInstantMovementEffect::NetSerialize

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 864 · prototype

```
void FDebugTeleportToInstantMovementEffect::NetSerialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0223.md#sym-222744)

<a id="sym-223387"></a>

## FDebugTeleportToInstantMovementEffect::GetScriptStruct

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 865 · prototype

```
UScriptStruct * FDebugTeleportToInstantMovementEffect::GetScriptStruct() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222745)

<a id="sym-223388"></a>

## FDebugTeleportToInstantMovementEffect::ToSimpleString

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSimulationTypes.h, строка 866 · prototype

```
FString FDebugTeleportToInstantMovementEffect::ToSimpleString() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222746)

<a id="sym-223389"></a>

## UChaosMoverSourceBase::OnStart_Async

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSourceBase.h, строка 34 · function

```
UE_API void UChaosMoverSourceBase::OnStart_Async(UMoverBlackboard * SimBlackboard,const FMoverTime & SimTime)
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-223390"></a>

## UChaosMoverSourceBase::GenerateMove_Async

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSourceBase.h, строка 40 · function

```
UE_API void UChaosMoverSourceBase::GenerateMove_Async(const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,UMoverBlackboard * SimBlackboard,FProposedMove & OutProposedMove)
```

AST · строки 40–44

```
44 Пустое тело функции.
```

<a id="sym-223391"></a>

## UChaosMoverSourceBase::IsFinished

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSourceBase.h, строка 47 · function

```
UE_API bool UChaosMoverSourceBase::IsFinished(double CurrentSimTimeMs) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 47–47

```
47 Возвращает false
```

<a id="sym-223392"></a>

## UChaosMoverSourceBase::OnEnd_Async

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSourceBase.h, строка 50 · function

```
UE_API void UChaosMoverSourceBase::OnEnd_Async(UMoverBlackboard * SimBlackboard,double CurrentSimTimeMs)
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-223393"></a>

## UChaosMoverSourceBase::AppendMontageOutputEntry

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverSourceBase.h, строка 58 · function

```
UE_API void UChaosMoverSourceBase::AppendMontageOutputEntry(TArray<FMoverSimDrivenMontageEntry> & OutEntries,const FMoverTimeStep & TimeStep) const
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-223394"></a>

## UE::ChaosMover::FMoverStateMachine::FMoverStateMachine

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverStateMachine.h, строка 20 · prototype

```
UE::ChaosMover::FMoverStateMachine::FMoverStateMachine()
```

[Разбор связанной реализации](symbols-0223.md#sym-222747)

<a id="sym-223395"></a>

## UE::ChaosMover::FMoverStateMachine::~FMoverStateMachine

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverStateMachine.h, строка 21 · prototype

```
UE::ChaosMover::FMoverStateMachine::~FMoverStateMachine()
```

[Разбор связанной реализации](symbols-0223.md#sym-222748)

<a id="sym-223396"></a>

## UE::ChaosMover::FMoverStateMachine::Init

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverStateMachine.h, строка 29 · prototype

```
void UE::ChaosMover::FMoverStateMachine::Init(const FInitParams & Params)
```

[Разбор связанной реализации](symbols-0223.md#sym-222749)

<a id="sym-223397"></a>

## UE::ChaosMover::FMoverStateMachine::RegisterMovementMode

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverStateMachine.h, строка 31 · prototype

```
void UE::ChaosMover::FMoverStateMachine::RegisterMovementMode(FName ModeName,TWeakObjectPtr<UBaseMovementMode> Mode,bool bIsDefaultMode=false)
```

[Разбор связанной реализации](symbols-0223.md#sym-222751)

<a id="sym-223398"></a>

## UE::ChaosMover::FMoverStateMachine::UnregisterMovementMode

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverStateMachine.h, строка 33 · prototype

```
void UE::ChaosMover::FMoverStateMachine::UnregisterMovementMode(FName ModeName)
```

[Разбор связанной реализации](symbols-0223.md#sym-222752)

<a id="sym-223399"></a>

## UE::ChaosMover::FMoverStateMachine::ClearAllMovementModes

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverStateMachine.h, строка 34 · prototype

```
void UE::ChaosMover::FMoverStateMachine::ClearAllMovementModes()
```

[Разбор связанной реализации](symbols-0223.md#sym-222753)

<a id="sym-223400"></a>

## UE::ChaosMover::FMoverStateMachine::RegisterGlobalTransition

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverStateMachine.h, строка 36 · prototype

```
void UE::ChaosMover::FMoverStateMachine::RegisterGlobalTransition(TWeakObjectPtr<UBaseMovementModeTransition> Transition)
```

[Разбор связанной реализации](symbols-0223.md#sym-222756)

<a id="sym-223401"></a>

## UE::ChaosMover::FMoverStateMachine::UnregisterGlobalTransition

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverStateMachine.h, строка 37 · prototype

```
void UE::ChaosMover::FMoverStateMachine::UnregisterGlobalTransition(TWeakObjectPtr<UBaseMovementModeTransition> Transition)
```

[Разбор связанной реализации](symbols-0223.md#sym-222757)

<a id="sym-223402"></a>

## UE::ChaosMover::FMoverStateMachine::ClearAllGlobalTransitions

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverStateMachine.h, строка 38 · prototype

```
void UE::ChaosMover::FMoverStateMachine::ClearAllGlobalTransitions()
```

[Разбор связанной реализации](symbols-0223.md#sym-222758)

<a id="sym-223403"></a>

## UE::ChaosMover::FMoverStateMachine::GetDefaultModeName

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverStateMachine.h, строка 40 · prototype

```
FName UE::ChaosMover::FMoverStateMachine::GetDefaultModeName() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222755)

<a id="sym-223404"></a>

## UE::ChaosMover::FMoverStateMachine::SetDefaultMode

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverStateMachine.h, строка 41 · prototype

```
void UE::ChaosMover::FMoverStateMachine::SetDefaultMode(FName NewDefaultModeName)
```

[Разбор связанной реализации](symbols-0223.md#sym-222754)

<a id="sym-223405"></a>

## UE::ChaosMover::FMoverStateMachine::QueueNextMode

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverStateMachine.h, строка 43 · prototype

```
void UE::ChaosMover::FMoverStateMachine::QueueNextMode(FName DesiredNextModeName,bool bShouldReenter=false)
```

[Разбор связанной реализации](symbols-0223.md#sym-222759)

<a id="sym-223406"></a>

## UE::ChaosMover::FMoverStateMachine::SetModeImmediately

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverStateMachine.h, строка 44 · prototype

```
void UE::ChaosMover::FMoverStateMachine::SetModeImmediately(const FMoverTimeStep & TimeStep,FName DesiredModeName,bool bShouldReenter=false)
```

[Разбор связанной реализации](symbols-0223.md#sym-222761)

<a id="sym-223407"></a>

## UE::ChaosMover::FMoverStateMachine::ClearQueuedMode

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverStateMachine.h, строка 45 · prototype

```
void UE::ChaosMover::FMoverStateMachine::ClearQueuedMode()
```

[Разбор связанной реализации](symbols-0223.md#sym-222762)

<a id="sym-223408"></a>

## UE::ChaosMover::FMoverStateMachine::OnSimulationTick

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverStateMachine.h, строка 47 · prototype

```
void UE::ChaosMover::FMoverStateMachine::OnSimulationTick(const FMoverSimContext & SimContext,const FMoverTimeStep & TimeStep,const FMoverTickStartData & StartState,UMoverBlackboard * SimBlackboard,UMovementMixer * MovementMixer,FMoverTickEndData & OutputState)
```

[Разбор связанной реализации](symbols-0223.md#sym-222776)

<a id="sym-223409"></a>

## UE::ChaosMover::FMoverStateMachine::OnSimulationRollback

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverStateMachine.h, строка 48 · prototype

```
void UE::ChaosMover::FMoverStateMachine::OnSimulationRollback(const FMoverTimeStep & NewTimeStep,const FMoverSyncState & InvalidSyncState,const FMoverSyncState & NewSyncState)
```

[Разбор связанной реализации](symbols-0223.md#sym-222778)

<a id="sym-223410"></a>

## UE::ChaosMover::FMoverStateMachine::GetCurrentModeName

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverStateMachine.h, строка 50 · function

```
FName UE::ChaosMover::FMoverStateMachine::GetCurrentModeName() const
```

AST · строки 50–53

```
52 Возвращает CurrentModeName
```

<a id="sym-223411"></a>

## UE::ChaosMover::FMoverStateMachine::GetLastKnownGameplayTags

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverStateMachine.h, строка 55 · function

```
const FGameplayTagContainer & UE::ChaosMover::FMoverStateMachine::GetLastKnownGameplayTags() const
```

Границы Ctags · строки 55–58

```
57 Возвращает LastKnownGameplayTags
```

<a id="sym-223412"></a>

## UE::ChaosMover::FMoverStateMachine::GetCurrentMode

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverStateMachine.h, строка 60 · prototype

```
const TWeakObjectPtr<UBaseMovementMode> UE::ChaosMover::FMoverStateMachine::GetCurrentMode() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222783)

<a id="sym-223413"></a>

## UE::ChaosMover::FMoverStateMachine::FindMovementMode

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverStateMachine.h, строка 61 · prototype

```
const TWeakObjectPtr<UBaseMovementMode> UE::ChaosMover::FMoverStateMachine::FindMovementMode(FName ModeName) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222784)

<a id="sym-223414"></a>

## UE::ChaosMover::FMoverStateMachine::FindMovementMode_Mutable

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverStateMachine.h, строка 62 · prototype

```
TWeakObjectPtr<UBaseMovementMode> UE::ChaosMover::FMoverStateMachine::FindMovementMode_Mutable(FName ModeName)
```

[Разбор связанной реализации](symbols-0223.md#sym-222785)

<a id="sym-223415"></a>

## UE::ChaosMover::FMoverStateMachine::QueueLayeredMove

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverStateMachine.h, строка 64 · prototype

```
void UE::ChaosMover::FMoverStateMachine::QueueLayeredMove(const FChaosScheduledLayeredMove & ScheduledMove)
```

[Разбор связанной реализации](symbols-0223.md#sym-222786)

<a id="sym-223416"></a>

## UE::ChaosMover::FMoverStateMachine::QueueLayeredMoveInstance

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverStateMachine.h, строка 66 · prototype

```
void UE::ChaosMover::FMoverStateMachine::QueueLayeredMoveInstance(const FChaosScheduledLayeredMoveInstance & ScheduledMove)
```

[Разбор связанной реализации](symbols-0223.md#sym-222787)

<a id="sym-223417"></a>

## UE::ChaosMover::FMoverStateMachine::QueueInstantMovementEffect

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverStateMachine.h, строка 68 · prototype

```
void UE::ChaosMover::FMoverStateMachine::QueueInstantMovementEffect(const FChaosScheduledInstantMovementEffect & ScheduledEffect)
```

[Разбор связанной реализации](symbols-0223.md#sym-222788)

<a id="sym-223418"></a>

## UE::ChaosMover::FMoverStateMachine::SetRegisteredMoves

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverStateMachine.h, строка 72 · prototype

```
void UE::ChaosMover::FMoverStateMachine::SetRegisteredMoves(const TArray<TObjectPtr<ULayeredMoveLogic>> & Moves)
```

[Разбор связанной реализации](symbols-0223.md#sym-222750)

Комментарий исходника

```
Updates the cached snapshot of registered ULayeredMoveLogic objects. Call from the game thread
before each simulation tick to keep the cache current with any dynamic re-registration.
```

<a id="sym-223419"></a>

## UE::ChaosMover::FMoverStateMachine::GetRegisteredMoves

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverStateMachine.h, строка 76 · function

```
const TArray<TObjectPtr<ULayeredMoveLogic>> & UE::ChaosMover::FMoverStateMachine::GetRegisteredMoves() const
```

Границы Ctags · строки 76–76

```
76 Возвращает CachedRegisteredMoves
```

<a id="sym-223420"></a>

## UE::ChaosMover::FMoverStateMachine::QueueMovementModifier

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverStateMachine.h, строка 78 · prototype

```
FMovementModifierHandle UE::ChaosMover::FMoverStateMachine::QueueMovementModifier(TSharedPtr<FMovementModifierBase> Modifier)
```

[Разбор связанной реализации](symbols-0223.md#sym-222763)

<a id="sym-223421"></a>

## UE::ChaosMover::FMoverStateMachine::CancelModifierFromHandle

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverStateMachine.h, строка 79 · prototype

```
void UE::ChaosMover::FMoverStateMachine::CancelModifierFromHandle(FMovementModifierHandle ModifierHandle)
```

[Разбор связанной реализации](symbols-0223.md#sym-222764)

<a id="sym-223422"></a>

## UE::ChaosMover::FMoverStateMachine::FindQueuedModifier

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverStateMachine.h, строка 80 · prototype

```
const FMovementModifierBase * UE::ChaosMover::FMoverStateMachine::FindQueuedModifier(FMovementModifierHandle ModifierHandle) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222766)

<a id="sym-223423"></a>

## UE::ChaosMover::FMoverStateMachine::FindQueuedModifierByType

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverStateMachine.h, строка 81 · prototype

```
const FMovementModifierBase * UE::ChaosMover::FMoverStateMachine::FindQueuedModifierByType(const UScriptStruct * ModifierType) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222767)

<a id="sym-223424"></a>

## UE::ChaosMover::FMoverStateMachine::GetQueuedInstantEffects

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverStateMachine.h, строка 83 · function

```
const TArray<FChaosScheduledInstantMovementEffect> & UE::ChaosMover::FMoverStateMachine::GetQueuedInstantEffects() const
```

Границы Ctags · строки 83–86

```
85 Возвращает QueuedInstantEffects
```

<a id="sym-223425"></a>

## UE::ChaosMover::FMoverStateMachine::SetOwnerActorName

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverStateMachine.h, строка 88 · prototype

```
void UE::ChaosMover::FMoverStateMachine::SetOwnerActorName(const FString & InOwnerActorName)
```

[Разбор связанной реализации](symbols-0223.md#sym-222795)

<a id="sym-223426"></a>

## UE::ChaosMover::FMoverStateMachine::SetOwnerActorLocalNetRole

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverStateMachine.h, строка 89 · prototype

```
void UE::ChaosMover::FMoverStateMachine::SetOwnerActorLocalNetRole(ENetRole InOwnerActorLocalNetRole)
```

[Разбор связанной реализации](symbols-0223.md#sym-222796)

<a id="sym-223427"></a>

## UE::ChaosMover::FMoverStateMachine::CaptureUnprocessedSimCommandsForCVD

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverStateMachine.h, строка 93 · prototype

```
void UE::ChaosMover::FMoverStateMachine::CaptureUnprocessedSimCommandsForCVD()
```

[Разбор связанной реализации](symbols-0223.md#sym-222801)

Комментарий исходника

```
Capture any simulation commands (instant movement effects, layered moves, etc.) that have not yet been processed to be sent to CVD
```

<a id="sym-223428"></a>

## UE::ChaosMover::FMoverStateMachine::OnEndTraceMoverData

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverStateMachine.h, строка 94 · prototype

```
void UE::ChaosMover::FMoverStateMachine::OnEndTraceMoverData()
```

[Разбор связанной реализации](symbols-0223.md#sym-222805)

<a id="sym-223429"></a>

## UE::ChaosMover::FMoverStateMachine::QueueNextModeInternal

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverStateMachine.h, строка 99 · prototype

```
void UE::ChaosMover::FMoverStateMachine::QueueNextModeInternal(FName DesiredNextModeName,bool bShouldReenter=false,bool bIsFromRollback=false)
```

[Разбор связанной реализации](symbols-0223.md#sym-222760)

<a id="sym-223430"></a>

## UE::ChaosMover::FMoverStateMachine::ConstructDefaultModes

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverStateMachine.h, строка 146 · prototype

```
void UE::ChaosMover::FMoverStateMachine::ConstructDefaultModes()
```

[Разбор связанной реализации](symbols-0223.md#sym-222789)

<a id="sym-223431"></a>

## UE::ChaosMover::FMoverStateMachine::CollectGameplayTags

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverStateMachine.h, строка 149 · prototype

```
void UE::ChaosMover::FMoverStateMachine::CollectGameplayTags(const FMoverSyncState & SyncState,FGameplayTagContainer & OutTags) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222774)

Комментарий исходника

```
Collect all gameplay tags contributed by the active mode, modifiers, and layered moves in SyncState.
```

<a id="sym-223432"></a>

## UE::ChaosMover::FMoverStateMachine::DiffAndEmitGameplayTagEvents

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverStateMachine.h, строка 152 · prototype

```
void UE::ChaosMover::FMoverStateMachine::DiffAndEmitGameplayTagEvents(const FGameplayTagContainer & OldTags,const FGameplayTagContainer & NewTags,const FMoverTimeStep & TimeStep,bool bIsCausedByRollback)
```

[Разбор связанной реализации](symbols-0223.md#sym-222775)

Комментарий исходника

```
Diff OldTags vs NewTags and emit FMoverGameplayTagChangeEventData for each change (bWasAdded=true for additions, false for removals).
```

<a id="sym-223433"></a>

## UE::ChaosMover::FMoverStateMachine::AdvanceToNextMode

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverStateMachine.h, строка 153 · prototype

```
void UE::ChaosMover::FMoverStateMachine::AdvanceToNextMode(const FMoverTimeStep & TimeStep)
```

[Разбор связанной реализации](symbols-0223.md#sym-222790)

<a id="sym-223434"></a>

## UE::ChaosMover::FMoverStateMachine::FlushQueuedMovesToGroup

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverStateMachine.h, строка 154 · prototype

```
void UE::ChaosMover::FMoverStateMachine::FlushQueuedMovesToGroup(const FMoverTimeStep & TimeStep,FLayeredMoveGroup & Group)
```

[Разбор связанной реализации](symbols-0223.md#sym-222791)

<a id="sym-223435"></a>

## UE::ChaosMover::FMoverStateMachine::FlushQueuedModifiersToGroup

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverStateMachine.h, строка 155 · prototype

```
void UE::ChaosMover::FMoverStateMachine::FlushQueuedModifiersToGroup(FMovementModifierGroup & ModifierGroup)
```

[Разбор связанной реализации](symbols-0223.md#sym-222768)

<a id="sym-223436"></a>

## UE::ChaosMover::FMoverStateMachine::FlushModifierCancellationsToGroup

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverStateMachine.h, строка 156 · prototype

```
void UE::ChaosMover::FMoverStateMachine::FlushModifierCancellationsToGroup(FMovementModifierGroup & ActiveModifierGroup)
```

[Разбор связанной реализации](symbols-0223.md#sym-222769)

<a id="sym-223437"></a>

## UE::ChaosMover::FMoverStateMachine::HasAnyInstantEffectsQueued

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverStateMachine.h, строка 157 · prototype

```
bool UE::ChaosMover::FMoverStateMachine::HasAnyInstantEffectsQueued(const FMoverTimeStep & TimeStep) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222770)

<a id="sym-223438"></a>

## UE::ChaosMover::FMoverStateMachine::ApplyInstantEffects

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverStateMachine.h, строка 158 · prototype

```
bool UE::ChaosMover::FMoverStateMachine::ApplyInstantEffects(const FMoverTickStartData & SubstepStartData,const FMoverTimeStep & SubTimeStep,FMoverSyncState & OutputState)
```

[Разбор связанной реализации](symbols-0223.md#sym-222793)

<a id="sym-223439"></a>

## UE::ChaosMover::FMoverStateMachine::UpdateWorkingStateFromSyncState

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverStateMachine.h, строка 159 · prototype

```
bool UE::ChaosMover::FMoverStateMachine::UpdateWorkingStateFromSyncState(const FMoverTimeStep & TimeStep,FMoverSyncState & OutputState)
```

[Разбор связанной реализации](symbols-0223.md#sym-222794)

<a id="sym-223440"></a>

## UE::ChaosMover::FMoverStateMachine::ReceiveInstantMovementEffects

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverStateMachine.h, строка 160 · prototype

```
void UE::ChaosMover::FMoverStateMachine::ReceiveInstantMovementEffects(const FMoverTimeStep & TimeStep,const FChaosNetInstantMovementEffectsQueue * InstantMovementEffectsQueue)
```

[Разбор связанной реализации](symbols-0223.md#sym-222771)

<a id="sym-223441"></a>

## UE::ChaosMover::FMoverStateMachine::ReceiveLayeredMoves

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverStateMachine.h, строка 161 · prototype

```
void UE::ChaosMover::FMoverStateMachine::ReceiveLayeredMoves(const FMoverTimeStep & TimeStep,const FChaosNetLayeredMovesQueue * LayeredMovesQueue)
```

[Разбор связанной реализации](symbols-0223.md#sym-222772)

<a id="sym-223442"></a>

## UE::ChaosMover::FMoverStateMachine::ReceiveLayeredMoveInstances

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverStateMachine.h, строка 162 · prototype

```
void UE::ChaosMover::FMoverStateMachine::ReceiveLayeredMoveInstances(const FMoverTimeStep & TimeStep,const FChaosNetLayeredMoveInstancesQueue * Queue)
```

[Разбор связанной реализации](symbols-0223.md#sym-222773)

<a id="sym-223443"></a>

## UE::ChaosMover::FMoverStateMachine::RollBackQueuedInstantMovementEffects

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverStateMachine.h, строка 163 · prototype

```
void UE::ChaosMover::FMoverStateMachine::RollBackQueuedInstantMovementEffects(int32 NewServerFrame)
```

[Разбор связанной реализации](symbols-0223.md#sym-222779)

<a id="sym-223444"></a>

## UE::ChaosMover::FMoverStateMachine::RollBackQueuedLayeredMoves

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverStateMachine.h, строка 164 · prototype

```
void UE::ChaosMover::FMoverStateMachine::RollBackQueuedLayeredMoves(int32 NewServerFrame)
```

[Разбор связанной реализации](symbols-0223.md#sym-222780)

<a id="sym-223445"></a>

## UE::ChaosMover::FMoverStateMachine::RollBackQueuedLayeredMoveInstances

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverStateMachine.h, строка 165 · prototype

```
void UE::ChaosMover::FMoverStateMachine::RollBackQueuedLayeredMoveInstances(int32 NewServerFrame)
```

[Разбор связанной реализации](symbols-0223.md#sym-222781)

<a id="sym-223446"></a>

## UE::ChaosMover::FMoverStateMachine::FlushQueuedMoveInstancesToGroup

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverStateMachine.h, строка 166 · prototype

```
void UE::ChaosMover::FMoverStateMachine::FlushQueuedMoveInstancesToGroup(const FMoverTimeStep & TimeStep,FLayeredMoveInstanceGroup & Group)
```

[Разбор связанной реализации](symbols-0223.md#sym-222792)

<a id="sym-223447"></a>

## UE::ChaosMover::FMoverStateMachine::GetSimContext

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverStateMachine.h, строка 167 · prototype

```
FMoverSimContext UE::ChaosMover::FMoverStateMachine::GetSimContext() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222782)

<a id="sym-223448"></a>

## UE::ChaosMover::FMoverStateMachine::FIDHistory::AddID

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverStateMachine.h, строка 173 · prototype

```
void UE::ChaosMover::FMoverStateMachine::FIDHistory::AddID(int32 Frame,uint8 ID)
```

[Разбор связанной реализации](symbols-0223.md#sym-222797)

<a id="sym-223449"></a>

## UE::ChaosMover::FMoverStateMachine::FIDHistory::CullOldFrames

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverStateMachine.h, строка 174 · prototype

```
void UE::ChaosMover::FMoverStateMachine::FIDHistory::CullOldFrames(int32 CurrentFrame,int32 MaxAge=30)
```

[Разбор связанной реализации](symbols-0223.md#sym-222798)

<a id="sym-223450"></a>

## UE::ChaosMover::FMoverStateMachine::FIDHistory::Rollback

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverStateMachine.h, строка 175 · prototype

```
void UE::ChaosMover::FMoverStateMachine::FIDHistory::Rollback(int32 RollbackToFrameInclusive)
```

[Разбор связанной реализации](symbols-0223.md#sym-222799)

<a id="sym-223451"></a>

## UE::ChaosMover::FMoverStateMachine::FIDHistory::WasIDAlreadySeen

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverStateMachine.h, строка 176 · prototype

```
bool UE::ChaosMover::FMoverStateMachine::FIDHistory::WasIDAlreadySeen(uint8 ID) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222800)

<a id="sym-223452"></a>

## UE::ChaosMover::FMoverStateMachine::TraceInstantMovementEffect

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverStateMachine.h, строка 191 · prototype

```
void UE::ChaosMover::FMoverStateMachine::TraceInstantMovementEffect(const FChaosScheduledInstantMovementEffect & ScheduledEffect)
```

[Разбор связанной реализации](symbols-0223.md#sym-222802)

<a id="sym-223453"></a>

## UE::ChaosMover::FMoverStateMachine::TraceLayeredMove

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverStateMachine.h, строка 192 · prototype

```
void UE::ChaosMover::FMoverStateMachine::TraceLayeredMove(const FChaosScheduledLayeredMove & ScheduledMove)
```

[Разбор связанной реализации](symbols-0223.md#sym-222803)

<a id="sym-223454"></a>

## UE::ChaosMover::FMoverStateMachine::TraceLayeredMoveInstance

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/ChaosMoverStateMachine.h, строка 193 · prototype

```
void UE::ChaosMover::FMoverStateMachine::TraceLayeredMoveInstance(const FChaosScheduledLayeredMoveInstance & ScheduledMove)
```

[Разбор связанной реализации](symbols-0223.md#sym-222804)

<a id="sym-223455"></a>

## FChaosMoverLaunchInputs::GetScriptStruct

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/ChaosCharacterInputs.h, строка 24 · function

```
UScriptStruct * FChaosMoverLaunchInputs::GetScriptStruct() const
```

Возвращает результат StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает StaticStruct()
```

<a id="sym-223456"></a>

## FChaosMoverLaunchInputs::Clone

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/ChaosCharacterInputs.h, строка 28 · function

```
FMoverDataStructBase * FChaosMoverLaunchInputs::Clone() const
```

AST · строки 28–31

```
30 Возвращает new FChaosMoverLaunchInputs(*this)
```

<a id="sym-223457"></a>

## FChaosMoverLaunchInputs::NetSerialize

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/ChaosCharacterInputs.h, строка 32 · prototype

```
bool FChaosMoverLaunchInputs::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-0223.md#sym-222806)

<a id="sym-223458"></a>

## FChaosMoverLaunchInputs::ToString

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/ChaosCharacterInputs.h, строка 33 · prototype

```
void FChaosMoverLaunchInputs::ToString(FAnsiStringBuilderBase & Out) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222807)

<a id="sym-223459"></a>

## FChaosMoverLaunchInputs::ShouldReconcile

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/ChaosCharacterInputs.h, строка 34 · prototype

```
bool FChaosMoverLaunchInputs::ShouldReconcile(const FMoverDataStructBase & AuthorityState) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222808)

<a id="sym-223460"></a>

## FChaosMoverLaunchInputs::Interpolate

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/ChaosCharacterInputs.h, строка 35 · prototype

```
void FChaosMoverLaunchInputs::Interpolate(const FMoverDataStructBase & From,const FMoverDataStructBase & To,float Pct)
```

[Разбор связанной реализации](symbols-0223.md#sym-222809)

<a id="sym-223461"></a>

## FChaosMoverLaunchInputs::Merge

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/ChaosCharacterInputs.h, строка 36 · prototype

```
void FChaosMoverLaunchInputs::Merge(const FMoverDataStructBase & From)
```

[Разбор связанной реализации](symbols-0223.md#sym-222810)

<a id="sym-223462"></a>

## FChaosMoverCrouchInputs::GetScriptStruct

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/ChaosCharacterInputs.h, строка 60 · function

```
UScriptStruct * FChaosMoverCrouchInputs::GetScriptStruct() const
```

Возвращает результат StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает StaticStruct()
```

<a id="sym-223463"></a>

## FChaosMoverCrouchInputs::Clone

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/ChaosCharacterInputs.h, строка 64 · function

```
FMoverDataStructBase * FChaosMoverCrouchInputs::Clone() const
```

AST · строки 64–67

```
66 Возвращает new FChaosMoverCrouchInputs(*this)
```

<a id="sym-223464"></a>

## FChaosMoverCrouchInputs::NetSerialize

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/ChaosCharacterInputs.h, строка 68 · prototype

```
bool FChaosMoverCrouchInputs::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-0223.md#sym-222811)

<a id="sym-223465"></a>

## FChaosMoverCrouchInputs::ToString

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/ChaosCharacterInputs.h, строка 69 · prototype

```
void FChaosMoverCrouchInputs::ToString(FAnsiStringBuilderBase & Out) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222812)

<a id="sym-223466"></a>

## FChaosMoverCrouchInputs::ShouldReconcile

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/ChaosCharacterInputs.h, строка 70 · prototype

```
bool FChaosMoverCrouchInputs::ShouldReconcile(const FMoverDataStructBase & AuthorityState) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222813)

<a id="sym-223467"></a>

## FChaosMoverCrouchInputs::Interpolate

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/ChaosCharacterInputs.h, строка 71 · prototype

```
void FChaosMoverCrouchInputs::Interpolate(const FMoverDataStructBase & From,const FMoverDataStructBase & To,float Pct)
```

[Разбор связанной реализации](symbols-0223.md#sym-222814)

<a id="sym-223468"></a>

## FChaosMoverCrouchInputs::Merge

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/ChaosCharacterInputs.h, строка 72 · prototype

```
void FChaosMoverCrouchInputs::Merge(const FMoverDataStructBase & From)
```

[Разбор связанной реализации](symbols-0223.md#sym-222815)

<a id="sym-223469"></a>

## FChaosMovementSettingsOverrides::GetScriptStruct

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/ChaosCharacterInputs.h, строка 104 · function

```
UScriptStruct * FChaosMovementSettingsOverrides::GetScriptStruct() const
```

Возвращает результат StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–107

```
106 Возвращает StaticStruct()
```

<a id="sym-223470"></a>

## FChaosMovementSettingsOverrides::Clone

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/ChaosCharacterInputs.h, строка 108 · function

```
FMoverDataStructBase * FChaosMovementSettingsOverrides::Clone() const
```

AST · строки 108–111

```
110 Возвращает new FChaosMovementSettingsOverrides(*this)
```

<a id="sym-223471"></a>

## FChaosMovementSettingsOverrides::NetSerialize

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/ChaosCharacterInputs.h, строка 112 · prototype

```
bool FChaosMovementSettingsOverrides::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-0223.md#sym-222816)

<a id="sym-223472"></a>

## FChaosMovementSettingsOverrides::ToString

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/ChaosCharacterInputs.h, строка 113 · prototype

```
void FChaosMovementSettingsOverrides::ToString(FAnsiStringBuilderBase & Out) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222817)

<a id="sym-223473"></a>

## FChaosMovementSettingsOverrides::ShouldReconcile

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/ChaosCharacterInputs.h, строка 114 · prototype

```
bool FChaosMovementSettingsOverrides::ShouldReconcile(const FMoverDataStructBase & AuthorityState) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222818)

<a id="sym-223474"></a>

## FChaosMovementSettingsOverrides::Interpolate

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/ChaosCharacterInputs.h, строка 115 · prototype

```
void FChaosMovementSettingsOverrides::Interpolate(const FMoverDataStructBase & From,const FMoverDataStructBase & To,float Pct)
```

[Разбор связанной реализации](symbols-0223.md#sym-222819)

<a id="sym-223475"></a>

## FChaosMovementSettingsOverrides::Merge

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/ChaosCharacterInputs.h, строка 116 · prototype

```
void FChaosMovementSettingsOverrides::Merge(const FMoverDataStructBase & From)
```

[Разбор связанной реализации](symbols-0223.md#sym-222820)

<a id="sym-223476"></a>

## FChaosMovementSettingsOverridesRemover::GetScriptStruct

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/ChaosCharacterInputs.h, строка 140 · function

```
UScriptStruct * FChaosMovementSettingsOverridesRemover::GetScriptStruct() const
```

Возвращает результат StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–143

```
142 Возвращает StaticStruct()
```

<a id="sym-223477"></a>

## FChaosMovementSettingsOverridesRemover::Clone

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/ChaosCharacterInputs.h, строка 144 · function

```
FMoverDataStructBase * FChaosMovementSettingsOverridesRemover::Clone() const
```

AST · строки 144–147

```
146 Возвращает new FChaosMovementSettingsOverridesRemover(*this)
```

<a id="sym-223478"></a>

## FChaosMovementSettingsOverridesRemover::NetSerialize

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/ChaosCharacterInputs.h, строка 148 · prototype

```
bool FChaosMovementSettingsOverridesRemover::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-0223.md#sym-222821)

<a id="sym-223479"></a>

## FChaosMovementSettingsOverridesRemover::ToString

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/ChaosCharacterInputs.h, строка 149 · prototype

```
void FChaosMovementSettingsOverridesRemover::ToString(FAnsiStringBuilderBase & Out) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222822)

<a id="sym-223480"></a>

## FChaosMovementSettingsOverridesRemover::ShouldReconcile

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/ChaosCharacterInputs.h, строка 150 · prototype

```
bool FChaosMovementSettingsOverridesRemover::ShouldReconcile(const FMoverDataStructBase & AuthorityState) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222823)

<a id="sym-223481"></a>

## FChaosMovementSettingsOverridesRemover::Interpolate

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/ChaosCharacterInputs.h, строка 151 · prototype

```
void FChaosMovementSettingsOverridesRemover::Interpolate(const FMoverDataStructBase & From,const FMoverDataStructBase & To,float Pct)
```

[Разбор связанной реализации](symbols-0223.md#sym-222824)

<a id="sym-223482"></a>

## FChaosMovementSettingsOverridesRemover::Merge

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/ChaosCharacterInputs.h, строка 152 · prototype

```
void FChaosMovementSettingsOverridesRemover::Merge(const FMoverDataStructBase & From)
```

[Разбор связанной реализации](symbols-0223.md#sym-222825)

<a id="sym-223483"></a>

## FChaosMoverRequestedMoveInputs::GetScriptStruct

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/ChaosCharacterInputs.h, строка 182 · function

```
UScriptStruct * FChaosMoverRequestedMoveInputs::GetScriptStruct() const
```

Возвращает результат StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–185

```
184 Возвращает StaticStruct()
```

<a id="sym-223484"></a>

## FChaosMoverRequestedMoveInputs::Clone

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/ChaosCharacterInputs.h, строка 186 · function

```
FMoverDataStructBase * FChaosMoverRequestedMoveInputs::Clone() const
```

AST · строки 186–189

```
188 Возвращает new FChaosMoverRequestedMoveInputs(*this)
```

<a id="sym-223485"></a>

## FChaosMoverRequestedMoveInputs::NetSerialize

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/ChaosCharacterInputs.h, строка 190 · prototype

```
bool FChaosMoverRequestedMoveInputs::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-0223.md#sym-222826)

<a id="sym-223486"></a>

## FChaosMoverRequestedMoveInputs::ToString

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/ChaosCharacterInputs.h, строка 191 · prototype

```
void FChaosMoverRequestedMoveInputs::ToString(FAnsiStringBuilderBase & Out) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222827)

<a id="sym-223487"></a>

## FChaosMoverRequestedMoveInputs::ShouldReconcile

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/ChaosCharacterInputs.h, строка 192 · prototype

```
bool FChaosMoverRequestedMoveInputs::ShouldReconcile(const FMoverDataStructBase & AuthorityState) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222828)

<a id="sym-223488"></a>

## FChaosMoverRequestedMoveInputs::Interpolate

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/ChaosCharacterInputs.h, строка 193 · prototype

```
void FChaosMoverRequestedMoveInputs::Interpolate(const FMoverDataStructBase & From,const FMoverDataStructBase & To,float Pct)
```

[Разбор связанной реализации](symbols-0223.md#sym-222829)

<a id="sym-223489"></a>

## FChaosMoverRequestedMoveInputs::Merge

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/ChaosCharacterInputs.h, строка 194 · prototype

```
void FChaosMoverRequestedMoveInputs::Merge(const FMoverDataStructBase & From)
```

[Разбор связанной реализации](symbols-0223.md#sym-222830)

<a id="sym-223490"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/ChaosCharacterMoverComponent.h, строка 14 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FChaosMover_OnLanded,class UChaosCharacterMoverComponent *,ChaosMoverComponent,FLandedEventData,LandedEventData)
```

Явное объявление · строки 14–14

```
Объявляет многоадресный делегат. Аргументы объявления — (FChaosMover_OnLanded,class UChaosCharacterMoverComponent *,ChaosMoverComponent,FLandedEventData,LandedEventData). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-223491"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/ChaosCharacterMoverComponent.h, строка 17 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FChaosMover_OnJumped,float,StartingJumpHeight)
```

Явное объявление · строки 17–17

```
Объявляет многоадресный делегат. Аргументы объявления — (FChaosMover_OnJumped,float,StartingJumpHeight). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-223492"></a>

## UChaosCharacterMoverComponent::UChaosCharacterMoverComponent

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/ChaosCharacterMoverComponent.h, строка 26 · prototype

```
UChaosCharacterMoverComponent::UChaosCharacterMoverComponent()
```

[Разбор связанной реализации](symbols-0223.md#sym-222831)

<a id="sym-223493"></a>

## UChaosCharacterMoverComponent::TryGetFloorCheckHitResult

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/ChaosCharacterMoverComponent.h, строка 28 · prototype

```
bool UChaosCharacterMoverComponent::TryGetFloorCheckHitResult(FHitResult & OutHitResult) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222844)

<a id="sym-223494"></a>

## UChaosCharacterMoverComponent::TryGetLastWaterResult

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/ChaosCharacterMoverComponent.h, строка 31 · prototype

```
bool UChaosCharacterMoverComponent::TryGetLastWaterResult(FWaterCheckResult & OutWaterResult) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222843)

<a id="sym-223495"></a>

## UChaosCharacterMoverComponent::ProduceInput

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/ChaosCharacterMoverComponent.h, строка 33 · prototype

```
void UChaosCharacterMoverComponent::ProduceInput(const int32 DeltaTimeMS,FMoverInputCmdContext * Cmd)
```

[Разбор связанной реализации](symbols-0223.md#sym-222845)

<a id="sym-223496"></a>

## UChaosCharacterMoverComponent::ProduceServerInput

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/ChaosCharacterMoverComponent.h, строка 34 · prototype

```
void UChaosCharacterMoverComponent::ProduceServerInput(const int32 DeltaTimeMS,FMoverInputCmdContext * Cmd)
```

[Разбор связанной реализации](symbols-0223.md#sym-222846)

<a id="sym-223497"></a>

## UChaosCharacterMoverComponent::ProduceLocalInput

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/ChaosCharacterMoverComponent.h, строка 35 · prototype

```
void UChaosCharacterMoverComponent::ProduceLocalInput(FMoverDataCollection & OutLocalSimInput) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222835)

<a id="sym-223498"></a>

## UChaosCharacterMoverComponent::DoQueueNextMode

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/ChaosCharacterMoverComponent.h, строка 36 · prototype

```
void UChaosCharacterMoverComponent::DoQueueNextMode(FName DesiredModeName,bool bShouldReenter=false)
```

[Разбор связанной реализации](symbols-0223.md#sym-222839)

<a id="sym-223499"></a>

## UChaosCharacterMoverComponent::GetNextMovementModeName

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/ChaosCharacterMoverComponent.h, строка 37 · prototype

```
FName UChaosCharacterMoverComponent::GetNextMovementModeName() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222840)

<a id="sym-223500"></a>

## UChaosCharacterMoverComponent::Launch

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/ChaosCharacterMoverComponent.h, строка 50 · prototype

```
void UChaosCharacterMoverComponent::Launch(const FVector & VelocityOrImpulse,EChaosMoverVelocityEffectMode Mode=EChaosMoverVelocityEffectMode::AdditiveVelocity)
```

[Разбор связанной реализации](symbols-0223.md#sym-222848)

Комментарий исходника

```
Launch the character using either impulse or velocity
Note: This will only trigger a launch if a launch transition is implemented on the current movement mode
```

<a id="sym-223501"></a>

## UChaosCharacterMoverComponent::OverrideMovementSettings

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/ChaosCharacterMoverComponent.h, строка 55 · prototype

```
void UChaosCharacterMoverComponent::OverrideMovementSettings(const FChaosMovementSettingsOverrides Overrides)
```

[Разбор связанной реализации](symbols-0223.md#sym-222851)

Комментарий исходника

```
Override the movement mode settings on a mode
If the name is not set it will apply to the current mode
```

<a id="sym-223502"></a>

## UChaosCharacterMoverComponent::CancelMovementSettingsOverrides

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/ChaosCharacterMoverComponent.h, строка 60 · prototype

```
void UChaosCharacterMoverComponent::CancelMovementSettingsOverrides(FName ModeName=NAME_None)
```

[Разбор связанной реализации](symbols-0223.md#sym-222852)

Комментарий исходника

```
Cancel overrides of movement mode settings
If the name is not set it will apply to the current mode
```

<a id="sym-223503"></a>

## UChaosCharacterMoverComponent::GetCachedPredictedTrajectoryDeltas

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/ChaosCharacterMoverComponent.h, строка 64 · function

```
TConstArrayView<FTrajectorySampleInfo> UChaosCharacterMoverComponent::GetCachedPredictedTrajectoryDeltas() const
```

AST · строки 64–64

```
64 Возвращает LatestPredictedTrajectoryData.Deltas
```

<a id="sym-223504"></a>

## UChaosCharacterMoverComponent::GetPredictedTrajectory

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/ChaosCharacterMoverComponent.h, строка 69 · prototype

```
TArray<FTrajectorySampleInfo> UChaosCharacterMoverComponent::GetPredictedTrajectory(FMoverPredictTrajectoryParams PredictionParams)
```

[Разбор связанной реализации](symbols-0223.md#sym-222832)

Комментарий исходника

```
Returns predicted trajectory constructed from the cached deltas.
The first element is the starting transform at time offset 0.
Supported parameters: bUseVisualComponentRoot, NumPredictionSamples and SecondsPerSample.
```

<a id="sym-223505"></a>

## UChaosCharacterMoverComponent::SetPredictedTrajectoryParams

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/ChaosCharacterMoverComponent.h, строка 71 · prototype

```
void UChaosCharacterMoverComponent::SetPredictedTrajectoryParams(int32 InSteps,float InStepSeconds,bool bInEnableTrajectoryPrediction)
```

[Разбор связанной реализации](symbols-0223.md#sym-222833)

<a id="sym-223506"></a>

## UChaosCharacterMoverComponent::GetPredictedTrajectoryParams

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/ChaosCharacterMoverComponent.h, строка 72 · prototype

```
void UChaosCharacterMoverComponent::GetPredictedTrajectoryParams(int32 & OutSteps,float & OutStepSeconds,bool & bIsTrajectoryPredictionEnabled) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222834)

<a id="sym-223507"></a>

## UChaosCharacterMoverComponent::OnMoverPreSimulationTick

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/ChaosCharacterMoverComponent.h, строка 75 · prototype

```
void UChaosCharacterMoverComponent::OnMoverPreSimulationTick(const FMoverTimeStep & TimeStep,const FMoverInputCmdContext & InputCmd)
```

[Разбор связанной реализации](symbols-0223.md#sym-222836)

<a id="sym-223508"></a>

## UChaosCharacterMoverComponent::DispatchSimulationEvents

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/ChaosCharacterMoverComponent.h, строка 76 · prototype

```
void UChaosCharacterMoverComponent::DispatchSimulationEvents(const UE::Mover::FSimulationOutputData & OutputData)
```

[Разбор связанной реализации](symbols-0223.md#sym-222837)

<a id="sym-223509"></a>

## UChaosCharacterMoverComponent::ProcessSimulationEvent

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/ChaosCharacterMoverComponent.h, строка 77 · prototype

```
void UChaosCharacterMoverComponent::ProcessSimulationEvent(const FMoverSimulationEventData & EventData)
```

[Разбор связанной реализации](symbols-0223.md#sym-222838)

<a id="sym-223510"></a>

## UChaosCharacterMoverComponent::SetAdditionalSimulationOutput

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/ChaosCharacterMoverComponent.h, строка 78 · prototype

```
void UChaosCharacterMoverComponent::SetAdditionalSimulationOutput(const FMoverDataCollection & Data)
```

[Разбор связанной реализации](symbols-0223.md#sym-222842)

<a id="sym-223511"></a>

## UChaosCharacterMoverComponent::ClearQueuedMode

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/ChaosCharacterMoverComponent.h, строка 80 · prototype

```
void UChaosCharacterMoverComponent::ClearQueuedMode()
```

[Разбор связанной реализации](symbols-0223.md#sym-222841)

<a id="sym-223512"></a>

## UChaosCharacterMoverComponent::NotifyOnLanded

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/ChaosCharacterMoverComponent.h, строка 82 · prototype

```
void UChaosCharacterMoverComponent::NotifyOnLanded(const FLandedEventData & LandedEvent)
```

[Разбор связанной реализации](symbols-0223.md#sym-222849)

<a id="sym-223513"></a>

## UChaosCharacterMoverComponent::OnLanded

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/ChaosCharacterMoverComponent.h, строка 83 · prototype

```
void UChaosCharacterMoverComponent::OnLanded(const FLandedEventData & LandedEvent)
```

[Разбор связанной реализации](symbols-0223.md#sym-222850)

<a id="sym-223514"></a>

## UChaosCharacterMoverComponent::ProduceInputImpl

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/ChaosCharacterMoverComponent.h, строка 85 · prototype

```
void UChaosCharacterMoverComponent::ProduceInputImpl(const int32 DeltaTimeMS,FMoverInputCmdContext * Cmd)
```

[Разбор связанной реализации](symbols-0223.md#sym-222847)

<a id="sym-223515"></a>

## FChaosCharacterApplyVelocityEffect::ApplyMovementEffect_Async

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Effects/ChaosCharacterApplyVelocityEffect.h, строка 27 · prototype

```
UE_API bool FChaosCharacterApplyVelocityEffect::ApplyMovementEffect_Async(FApplyMovementEffectParams_Async & ApplyEffectParams,FMoverSyncState & OutputState)
```

[Разбор связанной реализации](symbols-0223.md#sym-222863)

<a id="sym-223516"></a>

## FChaosCharacterApplyVelocityEffect::Clone

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Effects/ChaosCharacterApplyVelocityEffect.h, строка 28 · prototype

```
UE_API FInstantMovementEffect * FChaosCharacterApplyVelocityEffect::Clone() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222864)

<a id="sym-223517"></a>

## FChaosCharacterApplyVelocityEffect::NetSerialize

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Effects/ChaosCharacterApplyVelocityEffect.h, строка 29 · prototype

```
UE_API void FChaosCharacterApplyVelocityEffect::NetSerialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0223.md#sym-222865)

<a id="sym-223518"></a>

## FChaosCharacterApplyVelocityEffect::GetScriptStruct

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Effects/ChaosCharacterApplyVelocityEffect.h, строка 30 · prototype

```
UE_API UScriptStruct * FChaosCharacterApplyVelocityEffect::GetScriptStruct() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222866)

<a id="sym-223519"></a>

## FChaosCharacterApplyVelocityEffect::ToSimpleString

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Effects/ChaosCharacterApplyVelocityEffect.h, строка 31 · prototype

```
UE_API FString FChaosCharacterApplyVelocityEffect::ToSimpleString() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222867)

<a id="sym-223520"></a>

## FChaosCharacterApplyVelocityEffect::AddReferencedObjects

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Effects/ChaosCharacterApplyVelocityEffect.h, строка 32 · prototype

```
UE_API void FChaosCharacterApplyVelocityEffect::AddReferencedObjects(class FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0223.md#sym-222868)

<a id="sym-223521"></a>

## UChaosCharacterAirExecutor::OnModeRegistered

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Executors/ChaosCharacterAirExecutor.h, строка 58 · prototype

```
UE_API void UChaosCharacterAirExecutor::OnModeRegistered(const FName ModeName)
```

[Разбор связанной реализации](symbols-0223.md#sym-222869)

Комментарий исходника

```
UChaosMoveExecutorBase overrides
```

<a id="sym-223522"></a>

## UChaosCharacterAirExecutor::OnModeUnregistered

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Executors/ChaosCharacterAirExecutor.h, строка 59 · prototype

```
UE_API void UChaosCharacterAirExecutor::OnModeUnregistered()
```

[Разбор связанной реализации](symbols-0223.md#sym-222870)

<a id="sym-223523"></a>

## UChaosCharacterAirExecutor::ExecuteMove_Async

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Executors/ChaosCharacterAirExecutor.h, строка 60 · prototype

```
UE_API void UChaosCharacterAirExecutor::ExecuteMove_Async(const FSimulationTickParams & Params,FMoverTickEndData & OutputState)
```

[Разбор связанной реализации](symbols-0223.md#sym-222871)

<a id="sym-223524"></a>

## UChaosCharacterAirExecutor::PreSimulationTick_Async

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Executors/ChaosCharacterAirExecutor.h, строка 63 · prototype

```
UE_API void UChaosCharacterAirExecutor::PreSimulationTick_Async(FChaosMoverPreSimContext & Context)
```

[Разбор связанной реализации](symbols-0223.md#sym-222881)

Комментарий исходника

```
IChaosPreSimulationTickInterface
```

<a id="sym-223525"></a>

## UChaosCharacterAirExecutor::PostSimulationTick_Async

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Executors/ChaosCharacterAirExecutor.h, строка 66 · prototype

```
UE_API void UChaosCharacterAirExecutor::PostSimulationTick_Async(FChaosMoverPostSimContext & Context)
```

[Разбор связанной реализации](symbols-0223.md#sym-222882)

Комментарий исходника

```
IChaosPostSimulationTickInterface
```

<a id="sym-223526"></a>

## UChaosCharacterAirExecutor::GetTargetHeight

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Executors/ChaosCharacterAirExecutor.h, строка 69 · function

```
float UChaosCharacterAirExecutor::GetTargetHeight() const
```

AST · строки 69–69

```
69 Возвращает TargetHeight
```

<a id="sym-223527"></a>

## UChaosCharacterAirExecutor::GetGroundQueryRadius

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Executors/ChaosCharacterAirExecutor.h, строка 70 · function

```
float UChaosCharacterAirExecutor::GetGroundQueryRadius() const
```

AST · строки 70–70

```
70 Возвращает QueryRadius
```

<a id="sym-223528"></a>

## UChaosCharacterAirExecutor::GetMaxWalkSlopeCosine

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Executors/ChaosCharacterAirExecutor.h, строка 71 · prototype

```
UE_API float UChaosCharacterAirExecutor::GetMaxWalkSlopeCosine() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222872)

<a id="sym-223529"></a>

## UChaosCharacterAirExecutor::ShouldCharacterRemainUpright

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Executors/ChaosCharacterAirExecutor.h, строка 72 · function

```
bool UChaosCharacterAirExecutor::ShouldCharacterRemainUpright() const
```

AST · строки 72–72

```
72 Возвращает bShouldCharacterRemainUpright
```

<a id="sym-223530"></a>

## UChaosCharacterAirExecutor::GetMaxSpeed

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Executors/ChaosCharacterAirExecutor.h, строка 73 · prototype

```
UE_API float UChaosCharacterAirExecutor::GetMaxSpeed() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222873)

<a id="sym-223531"></a>

## UChaosCharacterAirExecutor::OverrideMaxSpeed

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Executors/ChaosCharacterAirExecutor.h, строка 74 · prototype

```
UE_API void UChaosCharacterAirExecutor::OverrideMaxSpeed(float Value)
```

[Разбор связанной реализации](symbols-0223.md#sym-222874)

<a id="sym-223532"></a>

## UChaosCharacterAirExecutor::ClearMaxSpeedOverride

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Executors/ChaosCharacterAirExecutor.h, строка 75 · prototype

```
UE_API void UChaosCharacterAirExecutor::ClearMaxSpeedOverride()
```

[Разбор связанной реализации](symbols-0223.md#sym-222875)

<a id="sym-223533"></a>

## UChaosCharacterAirExecutor::GetAcceleration

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Executors/ChaosCharacterAirExecutor.h, строка 76 · prototype

```
UE_API float UChaosCharacterAirExecutor::GetAcceleration() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222876)

<a id="sym-223534"></a>

## UChaosCharacterAirExecutor::OverrideAcceleration

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Executors/ChaosCharacterAirExecutor.h, строка 77 · prototype

```
UE_API void UChaosCharacterAirExecutor::OverrideAcceleration(float Value)
```

[Разбор связанной реализации](symbols-0223.md#sym-222877)

<a id="sym-223535"></a>

## UChaosCharacterAirExecutor::ClearAccelerationOverride

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Executors/ChaosCharacterAirExecutor.h, строка 78 · prototype

```
UE_API void UChaosCharacterAirExecutor::ClearAccelerationOverride()
```

[Разбор связанной реализации](symbols-0223.md#sym-222878)

<a id="sym-223536"></a>

## UChaosCharacterAirExecutor::UpdateCurrentFloor

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Executors/ChaosCharacterAirExecutor.h, строка 79 · prototype

```
UE_API void UChaosCharacterAirExecutor::UpdateCurrentFloor(const FMoverTimeStep & TimeStep) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222879)

<a id="sym-223537"></a>

## UChaosCharacterAirExecutor::ShouldEnableConstraint

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Executors/ChaosCharacterAirExecutor.h, строка 82 · function

```
bool UChaosCharacterAirExecutor::ShouldEnableConstraint() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 82–82

```
82 Возвращает true
```

<a id="sym-223538"></a>

## UChaosCharacterAirExecutor::UpdateConstraintSettings

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Executors/ChaosCharacterAirExecutor.h, строка 83 · prototype

```
UE_API void UChaosCharacterAirExecutor::UpdateConstraintSettings(Chaos::FCharacterGroundConstraintSettings & ConstraintSettings) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222880)

<a id="sym-223539"></a>

## UChaosCharacterWalkingExecutor::OnModeRegistered

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Executors/ChaosCharacterWalkingExecutor.h, строка 99 · prototype

```
UE_API void UChaosCharacterWalkingExecutor::OnModeRegistered(const FName ModeName)
```

[Разбор связанной реализации](symbols-0223.md#sym-222883)

Комментарий исходника

```
UChaosMoveExecutorBase overrides
```

<a id="sym-223540"></a>

## UChaosCharacterWalkingExecutor::OnModeUnregistered

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Executors/ChaosCharacterWalkingExecutor.h, строка 100 · prototype

```
UE_API void UChaosCharacterWalkingExecutor::OnModeUnregistered()
```

[Разбор связанной реализации](symbols-0223.md#sym-222884)

<a id="sym-223541"></a>

## UChaosCharacterWalkingExecutor::ExecuteMove_Async

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Executors/ChaosCharacterWalkingExecutor.h, строка 101 · prototype

```
UE_API void UChaosCharacterWalkingExecutor::ExecuteMove_Async(const FSimulationTickParams & Params,FMoverTickEndData & OutputState)
```

[Разбор связанной реализации](symbols-0223.md#sym-222885)

<a id="sym-223542"></a>

## UChaosCharacterWalkingExecutor::PreSimulationTick_Async

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Executors/ChaosCharacterWalkingExecutor.h, строка 104 · prototype

```
UE_API void UChaosCharacterWalkingExecutor::PreSimulationTick_Async(FChaosMoverPreSimContext & Context)
```

[Разбор связанной реализации](symbols-0223.md#sym-222895)

Комментарий исходника

```
IChaosPreSimulationTickInterface
```

<a id="sym-223543"></a>

## UChaosCharacterWalkingExecutor::PostSimulationTick_Async

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Executors/ChaosCharacterWalkingExecutor.h, строка 107 · prototype

```
UE_API void UChaosCharacterWalkingExecutor::PostSimulationTick_Async(FChaosMoverPostSimContext & Context)
```

[Разбор связанной реализации](symbols-0223.md#sym-222896)

Комментарий исходника

```
IChaosPostSimulationTickInterface
```

<a id="sym-223544"></a>

## UChaosCharacterWalkingExecutor::GetTargetHeight

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Executors/ChaosCharacterWalkingExecutor.h, строка 110 · function

```
float UChaosCharacterWalkingExecutor::GetTargetHeight() const
```

AST · строки 110–110

```
110 Возвращает TargetHeight
```

<a id="sym-223545"></a>

## UChaosCharacterWalkingExecutor::GetGroundQueryRadius

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Executors/ChaosCharacterWalkingExecutor.h, строка 111 · function

```
float UChaosCharacterWalkingExecutor::GetGroundQueryRadius() const
```

AST · строки 111–111

```
111 Возвращает QueryRadius
```

<a id="sym-223546"></a>

## UChaosCharacterWalkingExecutor::GetMaxWalkSlopeCosine

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Executors/ChaosCharacterWalkingExecutor.h, строка 112 · prototype

```
UE_API float UChaosCharacterWalkingExecutor::GetMaxWalkSlopeCosine() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222886)

<a id="sym-223547"></a>

## UChaosCharacterWalkingExecutor::ShouldCharacterRemainUpright

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Executors/ChaosCharacterWalkingExecutor.h, строка 113 · function

```
bool UChaosCharacterWalkingExecutor::ShouldCharacterRemainUpright() const
```

AST · строки 113–113

```
113 Возвращает bShouldCharacterRemainUpright
```

<a id="sym-223548"></a>

## UChaosCharacterWalkingExecutor::GetMaxSpeed

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Executors/ChaosCharacterWalkingExecutor.h, строка 114 · prototype

```
UE_API float UChaosCharacterWalkingExecutor::GetMaxSpeed() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222887)

<a id="sym-223549"></a>

## UChaosCharacterWalkingExecutor::OverrideMaxSpeed

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Executors/ChaosCharacterWalkingExecutor.h, строка 115 · prototype

```
UE_API void UChaosCharacterWalkingExecutor::OverrideMaxSpeed(float Value)
```

[Разбор связанной реализации](symbols-0223.md#sym-222888)

<a id="sym-223550"></a>

## UChaosCharacterWalkingExecutor::ClearMaxSpeedOverride

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Executors/ChaosCharacterWalkingExecutor.h, строка 116 · prototype

```
UE_API void UChaosCharacterWalkingExecutor::ClearMaxSpeedOverride()
```

[Разбор связанной реализации](symbols-0223.md#sym-222889)

<a id="sym-223551"></a>

## UChaosCharacterWalkingExecutor::GetAcceleration

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Executors/ChaosCharacterWalkingExecutor.h, строка 117 · prototype

```
UE_API float UChaosCharacterWalkingExecutor::GetAcceleration() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222890)

<a id="sym-223552"></a>

## UChaosCharacterWalkingExecutor::OverrideAcceleration

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Executors/ChaosCharacterWalkingExecutor.h, строка 118 · prototype

```
UE_API void UChaosCharacterWalkingExecutor::OverrideAcceleration(float Value)
```

[Разбор связанной реализации](symbols-0223.md#sym-222891)

<a id="sym-223553"></a>

## UChaosCharacterWalkingExecutor::ClearAccelerationOverride

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Executors/ChaosCharacterWalkingExecutor.h, строка 119 · prototype

```
UE_API void UChaosCharacterWalkingExecutor::ClearAccelerationOverride()
```

[Разбор связанной реализации](symbols-0223.md#sym-222892)

<a id="sym-223554"></a>

## UChaosCharacterWalkingExecutor::UpdateCurrentFloor

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Executors/ChaosCharacterWalkingExecutor.h, строка 120 · prototype

```
UE_API void UChaosCharacterWalkingExecutor::UpdateCurrentFloor(const FMoverTimeStep & TimeStep) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222893)

<a id="sym-223555"></a>

## UChaosCharacterWalkingExecutor::ShouldEnableConstraint

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Executors/ChaosCharacterWalkingExecutor.h, строка 123 · function

```
bool UChaosCharacterWalkingExecutor::ShouldEnableConstraint() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 123–123

```
123 Возвращает true
```

<a id="sym-223556"></a>

## UChaosCharacterWalkingExecutor::UpdateConstraintSettings

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Executors/ChaosCharacterWalkingExecutor.h, строка 124 · prototype

```
UE_API void UChaosCharacterWalkingExecutor::UpdateConstraintSettings(Chaos::FCharacterGroundConstraintSettings & ConstraintSettings) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222894)

<a id="sym-223557"></a>

## UChaosCharacterMovementMode::UChaosCharacterMovementMode

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Modes/ChaosCharacterMovementMode.h, строка 36 · prototype

```
UChaosCharacterMovementMode::UChaosCharacterMovementMode(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0223.md#sym-222897)

<a id="sym-223558"></a>

## UChaosCharacterMovementMode::OnRegistered

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Modes/ChaosCharacterMovementMode.h, строка 38 · prototype

```
void UChaosCharacterMovementMode::OnRegistered(const FName ModeName,const FMoverSimContext & SimContext)
```

[Разбор связанной реализации](symbols-0223.md#sym-222898)

<a id="sym-223559"></a>

## UChaosCharacterMovementMode::PreSimulationTick_Async

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Modes/ChaosCharacterMovementMode.h, строка 41 · prototype

```
void UChaosCharacterMovementMode::PreSimulationTick_Async(FChaosMoverPreSimContext & Context)
```

[Разбор связанной реализации](symbols-0223.md#sym-222903)

Комментарий исходника

```
IChaosPreSimulationTickInterface
```

<a id="sym-223560"></a>

## UChaosCharacterMovementMode::PostSimulationTick_Async

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Modes/ChaosCharacterMovementMode.h, строка 44 · prototype

```
void UChaosCharacterMovementMode::PostSimulationTick_Async(FChaosMoverPostSimContext & Context)
```

[Разбор связанной реализации](symbols-0223.md#sym-222904)

Комментарий исходника

```
IChaosPostSimulationTickInterface
```

<a id="sym-223561"></a>

## UChaosCharacterMovementMode::ShouldEnableConstraint

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Modes/ChaosCharacterMovementMode.h, строка 47 · function

```
bool UChaosCharacterMovementMode::ShouldEnableConstraint() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 47–50

```
49 Возвращает true
```

<a id="sym-223562"></a>

## UChaosCharacterMovementMode::ModifyContacts

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Modes/ChaosCharacterMovementMode.h, строка 52 · prototype

```
void UChaosCharacterMovementMode::ModifyContacts(const FMoverTimeStep & TimeStep,const UE::ChaosMover::FSimulationInputData & InputData,const UE::ChaosMover::FSimulationOutputData & OutputData,Chaos::FCollisionContactModifier & Modifier) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222913)

<a id="sym-223563"></a>

## UChaosCharacterMovementMode::UpdateConstraintSettings

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Modes/ChaosCharacterMovementMode.h, строка 54 · prototype

```
void UChaosCharacterMovementMode::UpdateConstraintSettings(Chaos::FCharacterGroundConstraintSettings & ConstraintSettings) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222905)

<a id="sym-223564"></a>

## UChaosCharacterMovementMode::GetTargetHeight

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Modes/ChaosCharacterMovementMode.h, строка 57 · function

```
float UChaosCharacterMovementMode::GetTargetHeight() const
```

AST · строки 57–60

```
59 Возвращает TargetHeight
```

<a id="sym-223565"></a>

## UChaosCharacterMovementMode::GetGroundQueryRadius

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Modes/ChaosCharacterMovementMode.h, строка 62 · function

```
float UChaosCharacterMovementMode::GetGroundQueryRadius() const
```

AST · строки 62–65

```
64 Возвращает QueryRadius
```

<a id="sym-223566"></a>

## UChaosCharacterMovementMode::GetMaxWalkSlopeCosine

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Modes/ChaosCharacterMovementMode.h, строка 67 · prototype

```
float UChaosCharacterMovementMode::GetMaxWalkSlopeCosine() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222906)

<a id="sym-223567"></a>

## UChaosCharacterMovementMode::ShouldCharacterRemainUpright

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Modes/ChaosCharacterMovementMode.h, строка 69 · function

```
bool UChaosCharacterMovementMode::ShouldCharacterRemainUpright() const
```

AST · строки 69–72

```
71 Возвращает bShouldCharacterRemainUpright
```

<a id="sym-223568"></a>

## UChaosCharacterMovementMode::GetMaxSpeed

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Modes/ChaosCharacterMovementMode.h, строка 74 · prototype

```
float UChaosCharacterMovementMode::GetMaxSpeed() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222907)

<a id="sym-223569"></a>

## UChaosCharacterMovementMode::OverrideMaxSpeed

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Modes/ChaosCharacterMovementMode.h, строка 75 · prototype

```
void UChaosCharacterMovementMode::OverrideMaxSpeed(float Value)
```

[Разбор связанной реализации](symbols-0223.md#sym-222908)

<a id="sym-223570"></a>

## UChaosCharacterMovementMode::ClearMaxSpeedOverride

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Modes/ChaosCharacterMovementMode.h, строка 76 · prototype

```
void UChaosCharacterMovementMode::ClearMaxSpeedOverride()
```

[Разбор связанной реализации](symbols-0223.md#sym-222909)

<a id="sym-223571"></a>

## UChaosCharacterMovementMode::GetAcceleration

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Modes/ChaosCharacterMovementMode.h, строка 78 · prototype

```
float UChaosCharacterMovementMode::GetAcceleration() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222910)

<a id="sym-223572"></a>

## UChaosCharacterMovementMode::OverrideAcceleration

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Modes/ChaosCharacterMovementMode.h, строка 79 · prototype

```
void UChaosCharacterMovementMode::OverrideAcceleration(float Value)
```

[Разбор связанной реализации](symbols-0223.md#sym-222911)

<a id="sym-223573"></a>

## UChaosCharacterMovementMode::ClearAccelerationOverride

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Modes/ChaosCharacterMovementMode.h, строка 80 · prototype

```
void UChaosCharacterMovementMode::ClearAccelerationOverride()
```

[Разбор связанной реализации](symbols-0223.md#sym-222912)

<a id="sym-223574"></a>

## UChaosCharacterMovementMode::UpdateCurrentFloor

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Modes/ChaosCharacterMovementMode.h, строка 83 · prototype

```
void UChaosCharacterMovementMode::UpdateCurrentFloor(const FMoverTimeStep & TimeStep) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222914)

Комментарий исходника

```
Updates the floor result in the blackboard
```

<a id="sym-223575"></a>

## UChaosCharacterMovementMode::SetTargetHeightOverride

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Modes/ChaosCharacterMovementMode.h, строка 86 · prototype

```
void UChaosCharacterMovementMode::SetTargetHeightOverride(float InTargetHeight)
```

[Разбор связанной реализации](symbols-0223.md#sym-222899)

<a id="sym-223576"></a>

## UChaosCharacterMovementMode::ClearTargetHeightOverride

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Modes/ChaosCharacterMovementMode.h, строка 87 · prototype

```
void UChaosCharacterMovementMode::ClearTargetHeightOverride()
```

[Разбор связанной реализации](symbols-0223.md#sym-222900)

<a id="sym-223577"></a>

## UChaosCharacterMovementMode::SetQueryRadiusOverride

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Modes/ChaosCharacterMovementMode.h, строка 89 · prototype

```
void UChaosCharacterMovementMode::SetQueryRadiusOverride(float InQueryRadius)
```

[Разбор связанной реализации](symbols-0223.md#sym-222901)

<a id="sym-223578"></a>

## UChaosCharacterMovementMode::ClearQueryRadiusOverride

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Modes/ChaosCharacterMovementMode.h, строка 90 · prototype

```
void UChaosCharacterMovementMode::ClearQueryRadiusOverride()
```

[Разбор связанной реализации](symbols-0223.md#sym-222902)

<a id="sym-223579"></a>

## UChaosFallingMode::UChaosFallingMode

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Modes/ChaosFallingMode.h, строка 20 · prototype

```
UE_API UChaosFallingMode::UChaosFallingMode(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0223.md#sym-222915)

<a id="sym-223580"></a>

## UChaosFallingMode::GenerateMove_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Modes/ChaosFallingMode.h, строка 22 · prototype

```
UE_API void UChaosFallingMode::GenerateMove_Implementation(const FMoverSimContext & SimContext,const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,FProposedMove & OutProposedMove) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222916)

<a id="sym-223581"></a>

## UChaosFallingMode::SimulationTick_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Modes/ChaosFallingMode.h, строка 23 · prototype

```
UE_API void UChaosFallingMode::SimulationTick_Implementation(const FSimulationTickParams & Params,FMoverTickEndData & OutputState)
```

[Разбор связанной реализации](symbols-0223.md#sym-222917)

<a id="sym-223582"></a>

## UChaosFlyingMode::UChaosFlyingMode

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Modes/ChaosFlyingMode.h, строка 18 · prototype

```
UChaosFlyingMode::UChaosFlyingMode(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0223.md#sym-222918)

<a id="sym-223583"></a>

## UChaosFlyingMode::GenerateMove_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Modes/ChaosFlyingMode.h, строка 20 · prototype

```
void UChaosFlyingMode::GenerateMove_Implementation(const FMoverSimContext & SimContext,const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,FProposedMove & OutProposedMove) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222919)

<a id="sym-223584"></a>

## UChaosFlyingMode::SimulationTick_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Modes/ChaosFlyingMode.h, строка 21 · prototype

```
void UChaosFlyingMode::SimulationTick_Implementation(const FSimulationTickParams & Params,FMoverTickEndData & OutputState)
```

[Разбор связанной реализации](symbols-0223.md#sym-222920)

<a id="sym-223585"></a>

## UChaosFlyingMode::UpdateCurrentFloor

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Modes/ChaosFlyingMode.h, строка 23 · prototype

```
void UChaosFlyingMode::UpdateCurrentFloor(const FMoverTimeStep & TimeStep) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222921)

<a id="sym-223586"></a>

## UChaosSimpleWalkingMode::GenerateMove_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Modes/ChaosSimpleWalkingMode.h, строка 25 · prototype

```
UE_API void UChaosSimpleWalkingMode::GenerateMove_Implementation(const FMoverSimContext & SimContext,const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,FProposedMove & OutProposedMove) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222922)

<a id="sym-223587"></a>

## UChaosSimpleWalkingMode::GenerateWalkMove

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Modes/ChaosSimpleWalkingMode.h, строка 33 · prototype

```
UE_API void UChaosSimpleWalkingMode::GenerateWalkMove(FMoverTickStartData & StartState,float DeltaSeconds,const FVector & DesiredVelocity,const FQuat & DesiredFacing,const FQuat & CurrentFacing,FVector & InOutAngularVelocityDegrees,FVector & InOutVelocity)
```

Явное объявление · строки 33–33

```
33 Событие UChaosSimpleWalkingMode::GenerateWalkMove допускает переопределение в Blueprint. Нативная точка реализации — GenerateWalkMove_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0223.md#sym-222923)

<a id="sym-223588"></a>

## UChaosSimpleWalkingMode::GenerateWalkMove_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Modes/ChaosSimpleWalkingMode.h, строка 37 · prototype

```
UE_API void UChaosSimpleWalkingMode::GenerateWalkMove_Implementation(FMoverTickStartData & StartState,float DeltaSeconds,const FVector & DesiredVelocity,const FQuat & DesiredFacing,const FQuat & CurrentFacing,FVector & InOutAngularVelocityDegrees,FVector & InOutVelocity)
```

[Разбор связанной реализации](symbols-0223.md#sym-222923)

<a id="sym-223589"></a>

## UChaosSmoothWalkingMode::SimulationTick_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Modes/ChaosSmoothWalkingMode.h, строка 22 · prototype

```
UE_API void UChaosSmoothWalkingMode::SimulationTick_Implementation(const FSimulationTickParams & Params,FMoverTickEndData & OutputState)
```

[Разбор связанной реализации](symbols-0223.md#sym-222924)

<a id="sym-223590"></a>

## UChaosSmoothWalkingMode::GenerateWalkMove_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Modes/ChaosSmoothWalkingMode.h, строка 24 · prototype

```
UE_API void UChaosSmoothWalkingMode::GenerateWalkMove_Implementation(FMoverTickStartData & StartState,float DeltaSeconds,const FVector & DesiredVelocity,const FQuat & DesiredFacing,const FQuat & CurrentFacing,FVector & InOutAngularVelocityDegrees,FVector & InOutVelocity)
```

[Разбор связанной реализации](symbols-0223.md#sym-222925)

<a id="sym-223591"></a>

## UChaosSwimmingMode::UChaosSwimmingMode

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Modes/ChaosSwimmingMode.h, строка 95 · prototype

```
UE_API UChaosSwimmingMode::UChaosSwimmingMode(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0223.md#sym-222938)

<a id="sym-223592"></a>

## UChaosSwimmingMode::GenerateMove_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Modes/ChaosSwimmingMode.h, строка 104 · prototype

```
UE_API void UChaosSwimmingMode::GenerateMove_Implementation(const FMoverSimContext & SimContext,const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,FProposedMove & OutProposedMove) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222939)

<a id="sym-223593"></a>

## UChaosSwimmingMode::SimulationTick_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Modes/ChaosSwimmingMode.h, строка 105 · prototype

```
UE_API void UChaosSwimmingMode::SimulationTick_Implementation(const FSimulationTickParams & Params,FMoverTickEndData & OutputState)
```

[Разбор связанной реализации](symbols-0223.md#sym-222940)

<a id="sym-223594"></a>

## UChaosWalkingMode::UChaosWalkingMode

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Modes/ChaosWalkingMode.h, строка 23 · prototype

```
UE_API UChaosWalkingMode::UChaosWalkingMode(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0223.md#sym-222941)

<a id="sym-223595"></a>

## UChaosWalkingMode::UpdateConstraintSettings

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Modes/ChaosWalkingMode.h, строка 66 · prototype

```
UE_API void UChaosWalkingMode::UpdateConstraintSettings(Chaos::FCharacterGroundConstraintSettings & ConstraintSettings) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222942)

<a id="sym-223596"></a>

## UChaosWalkingMode::GenerateMove_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Modes/ChaosWalkingMode.h, строка 68 · prototype

```
UE_API void UChaosWalkingMode::GenerateMove_Implementation(const FMoverSimContext & SimContext,const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,FProposedMove & OutProposedMove) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222943)

<a id="sym-223597"></a>

## UChaosWalkingMode::SimulationTick_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Modes/ChaosWalkingMode.h, строка 69 · prototype

```
UE_API void UChaosWalkingMode::SimulationTick_Implementation(const FSimulationTickParams & Params,FMoverTickEndData & OutputState)
```

[Разбор связанной реализации](symbols-0223.md#sym-222944)

<a id="sym-223598"></a>

## UChaosWalkingMode::ModifyContacts

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Modes/ChaosWalkingMode.h, строка 71 · prototype

```
UE_API void UChaosWalkingMode::ModifyContacts(const FMoverTimeStep & TimeStep,const UE::ChaosMover::FSimulationInputData & InputData,const UE::ChaosMover::FSimulationOutputData & OutputData,Chaos::FCollisionContactModifier & Modifier) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222947)

<a id="sym-223599"></a>

## UChaosWalkingMode::CanStepUpOnHitSurface

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Modes/ChaosWalkingMode.h, строка 74 · prototype

```
UE_API bool UChaosWalkingMode::CanStepUpOnHitSurface(const FFloorCheckResult & FloorResult,const FVector & CharacterVelocity) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222945)

<a id="sym-223600"></a>

## UChaosWalkingMode::GetFloorAndCheckMovement

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Modes/ChaosWalkingMode.h, строка 75 · prototype

```
UE_API void UChaosWalkingMode::GetFloorAndCheckMovement(const FMoverDefaultSyncState & SyncState,const FProposedMove & ProposedMove,const FChaosMoverSimulationDefaultInputs & DefaultSimInputs,float DeltaSeconds,FFloorCheckResult & FloorResult,FWaterCheckResult & WaterResult,FVector & OutDeltaPos) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222946)

<a id="sym-223601"></a>

## FChaosStanceModifier::FChaosStanceModifier

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Modifiers/ChaosStanceModifier.h, строка 19 · prototype

```
FChaosStanceModifier::FChaosStanceModifier()
```

[Разбор связанной реализации](symbols-0223.md#sym-222948)

<a id="sym-223602"></a>

## FChaosStanceModifier::~FChaosStanceModifier

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Modifiers/ChaosStanceModifier.h, строка 20 · prototype

```
FChaosStanceModifier::~FChaosStanceModifier()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-223603"></a>

## FChaosStanceModifier::HasGameplayTag

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Modifiers/ChaosStanceModifier.h, строка 60 · prototype

```
bool FChaosStanceModifier::HasGameplayTag(FGameplayTag TagToFind,bool bExactMatch) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222949)

<a id="sym-223604"></a>

## FChaosStanceModifier::GetGameplayTags

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Modifiers/ChaosStanceModifier.h, строка 61 · prototype

```
void FChaosStanceModifier::GetGameplayTags(FGameplayTagContainer & InOutTags) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222950)

<a id="sym-223605"></a>

## FChaosStanceModifier::OnStart_Async

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Modifiers/ChaosStanceModifier.h, строка 63 · prototype

```
void FChaosStanceModifier::OnStart_Async(const FMovementModifierParams_Async & Params)
```

[Разбор связанной реализации](symbols-0223.md#sym-222954)

<a id="sym-223606"></a>

## FChaosStanceModifier::OnEnd_Async

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Modifiers/ChaosStanceModifier.h, строка 64 · prototype

```
void FChaosStanceModifier::OnEnd_Async(const FMovementModifierParams_Async & Params)
```

[Разбор связанной реализации](symbols-0223.md#sym-222955)

<a id="sym-223607"></a>

## FChaosStanceModifier::OnPostMovement_Async

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Modifiers/ChaosStanceModifier.h, строка 65 · prototype

```
void FChaosStanceModifier::OnPostMovement_Async(const FMovementModifierParams_Async & Params)
```

[Разбор связанной реализации](symbols-0223.md#sym-222957)

<a id="sym-223608"></a>

## FChaosStanceModifier::Clone

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Modifiers/ChaosStanceModifier.h, строка 67 · prototype

```
FMovementModifierBase * FChaosStanceModifier::Clone() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222958)

<a id="sym-223609"></a>

## FChaosStanceModifier::NetSerialize

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Modifiers/ChaosStanceModifier.h, строка 68 · prototype

```
void FChaosStanceModifier::NetSerialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0223.md#sym-222959)

<a id="sym-223610"></a>

## FChaosStanceModifier::GetScriptStruct

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Modifiers/ChaosStanceModifier.h, строка 69 · prototype

```
UScriptStruct * FChaosStanceModifier::GetScriptStruct() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222960)

<a id="sym-223611"></a>

## FChaosStanceModifier::ToSimpleString

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Modifiers/ChaosStanceModifier.h, строка 70 · prototype

```
FString FChaosStanceModifier::ToSimpleString() const
```

[Разбор связанной реализации](symbols-0223.md#sym-222961)

<a id="sym-223612"></a>

## FChaosStanceModifier::AddReferencedObjects

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Modifiers/ChaosStanceModifier.h, строка 71 · prototype

```
void FChaosStanceModifier::AddReferencedObjects(class FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0223.md#sym-222962)

<a id="sym-223613"></a>

## FChaosStanceModifier::UpdateStance

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Modifiers/ChaosStanceModifier.h, строка 74 · prototype

```
void FChaosStanceModifier::UpdateStance(const FMovementModifierParams_Async & AsyncParams,EStanceMode NewStance)
```

[Разбор связанной реализации](symbols-0223.md#sym-222952)

<a id="sym-223614"></a>

## FChaosStanceModifier::UpdateCapsule

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Modifiers/ChaosStanceModifier.h, строка 76 · prototype

```
void FChaosStanceModifier::UpdateCapsule(Chaos::FPBDRigidParticleHandle * ParticleHandle,float NewRadius,float NewHalfHeight,float NewGroundClearance,float TargetHeight)
```

[Разбор связанной реализации](symbols-0223.md#sym-222956)

<a id="sym-223615"></a>

## FChaosStanceModifier::GetCapsule

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Modifiers/ChaosStanceModifier.h, строка 77 · prototype

```
const Chaos::FCapsule * FChaosStanceModifier::GetCapsule(Chaos::FPBDRigidParticleHandle * ParticleHandle) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222951)

<a id="sym-223616"></a>

## USharedChaosCharacterMovementSettings::GetDisplayName

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Settings/SharedChaosCharacterMovementSettings.h, строка 17 · function

```
FString USharedChaosCharacterMovementSettings::GetDisplayName() const
```

Возвращает результат GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает GetName()
```

<a id="sym-223617"></a>

## USharedChaosCharacterMovementSettings::GetMaxWalkableSlopeCosine

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Settings/SharedChaosCharacterMovementSettings.h, строка 23 · function

```
float USharedChaosCharacterMovementSettings::GetMaxWalkableSlopeCosine() const
```

AST · строки 23–26

```
25 Возвращает FMath::Cos(FMath::DegreesToRadians(MaxWalkableSlopeAngle))
```

<a id="sym-223618"></a>

## UChaosCharacterCrouchCheck::UChaosCharacterCrouchCheck

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Transitions/ChaosCharacterCrouchCheck.h, строка 16 · prototype

```
UChaosCharacterCrouchCheck::UChaosCharacterCrouchCheck(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0223.md#sym-222963)

<a id="sym-223619"></a>

## UChaosCharacterCrouchCheck::OnRegistered

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Transitions/ChaosCharacterCrouchCheck.h, строка 18 · prototype

```
void UChaosCharacterCrouchCheck::OnRegistered()
```

[Разбор связанной реализации](symbols-0223.md#sym-222964)

<a id="sym-223620"></a>

## UChaosCharacterCrouchCheck::OnUnregistered

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Transitions/ChaosCharacterCrouchCheck.h, строка 19 · prototype

```
void UChaosCharacterCrouchCheck::OnUnregistered()
```

[Разбор связанной реализации](symbols-0223.md#sym-222965)

<a id="sym-223621"></a>

## UChaosCharacterCrouchCheck::Evaluate_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Transitions/ChaosCharacterCrouchCheck.h, строка 21 · prototype

```
FTransitionEvalResult UChaosCharacterCrouchCheck::Evaluate_Implementation(const FSimulationTickParams & Params) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222970)

<a id="sym-223622"></a>

## UChaosCharacterCrouchCheck::Trigger_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Transitions/ChaosCharacterCrouchCheck.h, строка 22 · prototype

```
void UChaosCharacterCrouchCheck::Trigger_Implementation(const FSimulationTickParams & Params)
```

[Разбор связанной реализации](symbols-0223.md#sym-222971)

<a id="sym-223623"></a>

## UChaosCharacterCrouchCheck::CanCrouch

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Transitions/ChaosCharacterCrouchCheck.h, строка 57 · prototype

```
bool UChaosCharacterCrouchCheck::CanCrouch(const FSimulationTickParams & Params) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222966)

<a id="sym-223624"></a>

## UChaosCharacterCrouchCheck::CanUncrouch

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Transitions/ChaosCharacterCrouchCheck.h, строка 58 · prototype

```
bool UChaosCharacterCrouchCheck::CanUncrouch(const FSimulationTickParams & Params) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222967)

<a id="sym-223625"></a>

## UChaosCharacterCrouchCheck::Crouch

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Transitions/ChaosCharacterCrouchCheck.h, строка 60 · prototype

```
void UChaosCharacterCrouchCheck::Crouch(const FSimulationTickParams & Params)
```

[Разбор связанной реализации](symbols-0223.md#sym-222968)

<a id="sym-223626"></a>

## UChaosCharacterCrouchCheck::Uncrouch

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Transitions/ChaosCharacterCrouchCheck.h, строка 61 · prototype

```
void UChaosCharacterCrouchCheck::Uncrouch(const FSimulationTickParams & Params)
```

[Разбор связанной реализации](symbols-0223.md#sym-222969)

<a id="sym-223627"></a>

## UChaosCharacterFallingCheck::UChaosCharacterFallingCheck

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Transitions/ChaosCharacterFallingCheck.h, строка 18 · prototype

```
UE_API UChaosCharacterFallingCheck::UChaosCharacterFallingCheck(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0223.md#sym-222972)

<a id="sym-223628"></a>

## UChaosCharacterFallingCheck::OnRegistered

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Transitions/ChaosCharacterFallingCheck.h, строка 20 · prototype

```
UE_API void UChaosCharacterFallingCheck::OnRegistered()
```

[Разбор связанной реализации](symbols-0223.md#sym-222973)

<a id="sym-223629"></a>

## UChaosCharacterFallingCheck::Evaluate_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Transitions/ChaosCharacterFallingCheck.h, строка 22 · prototype

```
UE_API FTransitionEvalResult UChaosCharacterFallingCheck::Evaluate_Implementation(const FSimulationTickParams & Params) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222974)

<a id="sym-223630"></a>

## UChaosCharacterFallingCheck::Trigger_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Transitions/ChaosCharacterFallingCheck.h, строка 23 · prototype

```
UE_API void UChaosCharacterFallingCheck::Trigger_Implementation(const FSimulationTickParams & Params)
```

[Разбор связанной реализации](symbols-0223.md#sym-222975)

<a id="sym-223631"></a>

## UChaosCharacterJumpCheck::UChaosCharacterJumpCheck

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Transitions/ChaosCharacterJumpCheck.h, строка 18 · prototype

```
UE_API UChaosCharacterJumpCheck::UChaosCharacterJumpCheck(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0223.md#sym-222977)

<a id="sym-223632"></a>

## UChaosCharacterJumpCheck::Evaluate_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Transitions/ChaosCharacterJumpCheck.h, строка 20 · prototype

```
UE_API FTransitionEvalResult UChaosCharacterJumpCheck::Evaluate_Implementation(const FSimulationTickParams & Params) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222978)

<a id="sym-223633"></a>

## UChaosCharacterJumpCheck::Trigger_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Transitions/ChaosCharacterJumpCheck.h, строка 21 · prototype

```
UE_API void UChaosCharacterJumpCheck::Trigger_Implementation(const FSimulationTickParams & Params)
```

[Разбор связанной реализации](symbols-0223.md#sym-222979)

<a id="sym-223634"></a>

## UChaosCharacterLandingCheck::UChaosCharacterLandingCheck

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Transitions/ChaosCharacterLandingCheck.h, строка 19 · prototype

```
UE_API UChaosCharacterLandingCheck::UChaosCharacterLandingCheck(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0223.md#sym-222980)

<a id="sym-223635"></a>

## UChaosCharacterLandingCheck::Evaluate_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Transitions/ChaosCharacterLandingCheck.h, строка 21 · prototype

```
UE_API FTransitionEvalResult UChaosCharacterLandingCheck::Evaluate_Implementation(const FSimulationTickParams & Params) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222981)

<a id="sym-223636"></a>

## UChaosCharacterLandingCheck::Trigger_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Transitions/ChaosCharacterLandingCheck.h, строка 22 · prototype

```
UE_API void UChaosCharacterLandingCheck::Trigger_Implementation(const FSimulationTickParams & Params)
```

[Разбор связанной реализации](symbols-0223.md#sym-222982)

<a id="sym-223637"></a>

## UChaosCharacterLandingCheck::AllocLandedEventData

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Transitions/ChaosCharacterLandingCheck.h, строка 34 · prototype

```
UE_API TSharedPtr<FLandedEventData> UChaosCharacterLandingCheck::AllocLandedEventData()
```

[Разбор связанной реализации](symbols-0223.md#sym-222983)

Комментарий исходника

```
Create the event data we will use for the landed event
```

<a id="sym-223638"></a>

## UChaosCharacterLandingCheck::PopulateLandedEventData

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Transitions/ChaosCharacterLandingCheck.h, строка 37 · prototype

```
UE_API void UChaosCharacterLandingCheck::PopulateLandedEventData(const FSimulationTickParams & Params,const FFloorCheckResult & FloorResult,FLandedEventData & OutLandedEvent)
```

[Разбор связанной реализации](symbols-0223.md#sym-222984)

Комментарий исходника

```
Used to fill the landed event data before adding the Landed Event into the simulation
```

<a id="sym-223639"></a>

## UChaosCharacterLaunchCheck::UChaosCharacterLaunchCheck

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Transitions/ChaosCharacterLaunchCheck.h, строка 18 · prototype

```
UChaosCharacterLaunchCheck::UChaosCharacterLaunchCheck(const class FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0223.md#sym-222985)

<a id="sym-223640"></a>

## UChaosCharacterLaunchCheck::Evaluate_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Transitions/ChaosCharacterLaunchCheck.h, строка 20 · prototype

```
FTransitionEvalResult UChaosCharacterLaunchCheck::Evaluate_Implementation(const FSimulationTickParams & Params) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222986)

<a id="sym-223641"></a>

## UChaosCharacterLaunchCheck::Trigger_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Transitions/ChaosCharacterLaunchCheck.h, строка 21 · prototype

```
void UChaosCharacterLaunchCheck::Trigger_Implementation(const FSimulationTickParams & Params)
```

[Разбор связанной реализации](symbols-0223.md#sym-222987)

<a id="sym-223642"></a>

## UChaosCharacterWaterCheck::UChaosCharacterWaterCheck

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Transitions/ChaosCharacterWaterCheck.h, строка 18 · prototype

```
UE_API UChaosCharacterWaterCheck::UChaosCharacterWaterCheck(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0223.md#sym-222988)

<a id="sym-223643"></a>

## UChaosCharacterWaterCheck::Evaluate_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Transitions/ChaosCharacterWaterCheck.h, строка 20 · prototype

```
UE_API FTransitionEvalResult UChaosCharacterWaterCheck::Evaluate_Implementation(const FSimulationTickParams & Params) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222989)

<a id="sym-223644"></a>

## UChaosCharacterWaterCheck::Trigger_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Character/Transitions/ChaosCharacterWaterCheck.h, строка 21 · prototype

```
UE_API void UChaosCharacterWaterCheck::Trigger_Implementation(const FSimulationTickParams & Params)
```

[Разбор связанной реализации](symbols-0223.md#sym-222990)

<a id="sym-223645"></a>

## UChaosEllipticalMovementPathPattern::InitializePattern

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosEllipticalMovementPathPattern.h, строка 16 · prototype

```
void UChaosEllipticalMovementPathPattern::InitializePattern(UChaosMoverSimulation * InSimulation)
```

[Разбор связанной реализации](symbols-0223.md#sym-222991)

<a id="sym-223646"></a>

## UChaosEllipticalMovementPathPattern::CalcUnmaskedTargetTransform

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosEllipticalMovementPathPattern.h, строка 19 · prototype

```
FTransform UChaosEllipticalMovementPathPattern::CalcUnmaskedTargetTransform(float OverallPathFraction,const FTransform & BasisTransform) const
```

[Разбор связанной реализации](symbols-0223.md#sym-222992)

<a id="sym-223647"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementControllerComponent.h, строка 21 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FChaosMover_OnPathedMovementStarted)
```

Явное объявление · строки 21–21

```
Объявляет многоадресный делегат. Аргументы объявления — (FChaosMover_OnPathedMovementStarted). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-223648"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementControllerComponent.h, строка 23 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FChaosMover_OnPathedMovementStopped,bool,bReachedEndOfPlayback)
```

Явное объявление · строки 23–23

```
Объявляет многоадресный делегат. Аргументы объявления — (FChaosMover_OnPathedMovementStopped,bool,bReachedEndOfPlayback). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-223649"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementControllerComponent.h, строка 25 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FChaosMover_OnPathedMovementBounced)
```

Явное объявление · строки 25–25

```
Объявляет многоадресный делегат. Аргументы объявления — (FChaosMover_OnPathedMovementBounced). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-223650"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementControllerComponent.h, строка 27 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FChaosMover_OnPathedMovementReversePlaybackChanged,bool,bIsReversePlayback)
```

Явное объявление · строки 27–27

```
Объявляет многоадресный делегат. Аргументы объявления — (FChaosMover_OnPathedMovementReversePlaybackChanged,bool,bIsReversePlayback). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-223651"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementControllerComponent.h, строка 29 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FChaosMover_OnPathedMovementLoopingPlaybackChanged,bool,bIsLoopingPlayback)
```

Явное объявление · строки 29–29

```
Объявляет многоадресный делегат. Аргументы объявления — (FChaosMover_OnPathedMovementLoopingPlaybackChanged,bool,bIsLoopingPlayback). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-223652"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementControllerComponent.h, строка 31 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FChaosMover_OnPathedMovementOneWayPlaybackChanged,bool,bIsOneWayPlayback)
```

Явное объявление · строки 31–31

```
Объявляет многоадресный делегат. Аргументы объявления — (FChaosMover_OnPathedMovementOneWayPlaybackChanged,bool,bIsOneWayPlayback). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-223653"></a>

## UChaosPathedMovementControllerComponent::UChaosPathedMovementControllerComponent

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementControllerComponent.h, строка 63 · prototype

```
UChaosPathedMovementControllerComponent::UChaosPathedMovementControllerComponent()
```

[Разбор связанной реализации](symbols-0223.md#sym-222993)

<a id="sym-223654"></a>

## UChaosPathedMovementControllerComponent::BeginPlay

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementControllerComponent.h, строка 66 · prototype

```
void UChaosPathedMovementControllerComponent::BeginPlay()
```

[Разбор связанной реализации](symbols-0223.md#sym-222996)

Комментарий исходника

```
UActorComponent
```

<a id="sym-223655"></a>

## UChaosPathedMovementControllerComponent::OnRegister

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementControllerComponent.h, строка 67 · prototype

```
void UChaosPathedMovementControllerComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0223.md#sym-222994)

<a id="sym-223656"></a>

## UChaosPathedMovementControllerComponent::OnUnregister

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementControllerComponent.h, строка 68 · prototype

```
void UChaosPathedMovementControllerComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-0223.md#sym-222995)

<a id="sym-223657"></a>

## UChaosPathedMovementControllerComponent::ProduceInput_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementControllerComponent.h, строка 71 · prototype

```
void UChaosPathedMovementControllerComponent::ProduceInput_Implementation(int32 SimTimeMs,FMoverInputCmdContext & InputCmdResult)
```

[Разбор связанной реализации](symbols-0223.md#sym-222997)

Комментарий исходника

```
IMoverInputProducerInterface
```

<a id="sym-223658"></a>

## UChaosPathedMovementControllerComponent::RequestStartPlayingPath

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementControllerComponent.h, строка 80 · prototype

```
void UChaosPathedMovementControllerComponent::RequestStartPlayingPath(EChaosPathedMovementExecutionType ExecutionType=EChaosPathedMovementExecutionType::AuthorityOnly,bool bIsScheduled=true)
```

[Разбор связанной реализации](symbols-0224.md#sym-223001)

Комментарий исходника

```
Request to start or resume moving along the path. If a previous non looping playback reached the end naturally, this will restart playback.
  @param ExecutionType The execution type of this action @see EChaosPathedMovementExecutionType
  @param bIsScheduled If true, the execution will be delayed to leave enough time for all end points to receive request and start at the same frame to avoid a correction. @see UChaosMoverSettings::PathedMovementSchedulingDelaySeconds
```

<a id="sym-223659"></a>

## UChaosPathedMovementControllerComponent::RequestStopPlayingPath

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementControllerComponent.h, строка 83 · prototype

```
void UChaosPathedMovementControllerComponent::RequestStopPlayingPath(EChaosPathedMovementExecutionType ExecutionType=EChaosPathedMovementExecutionType::AuthorityOnly,bool bIsScheduled=true)
```

[Разбор связанной реализации](symbols-0224.md#sym-223002)

Комментарий исходника

```
Request to stop playback.
```

<a id="sym-223660"></a>

## UChaosPathedMovementControllerComponent::WantsPlayingPath

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementControllerComponent.h, строка 86 · prototype

```
bool UChaosPathedMovementControllerComponent::WantsPlayingPath() const
```

[Разбор связанной реализации](symbols-0224.md#sym-223003)

Комментарий исходника

```
Do we want to be starting or resuming playback?
```

<a id="sym-223661"></a>

## UChaosPathedMovementControllerComponent::IsPlayingPath

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementControllerComponent.h, строка 89 · prototype

```
bool UChaosPathedMovementControllerComponent::IsPlayingPath() const
```

[Разбор связанной реализации](symbols-0224.md#sym-223004)

Комментарий исходника

```
Is a playback under way (not just requested) or stopped?
```

<a id="sym-223662"></a>

## UChaosPathedMovementControllerComponent::RequestReversePlayback

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementControllerComponent.h, строка 102 · prototype

```
void UChaosPathedMovementControllerComponent::RequestReversePlayback(bool bWantsReversePlayback,EChaosPathedMovementExecutionType ExecutionType=EChaosPathedMovementExecutionType::AuthorityOnly,bool bIsScheduled=true)
```

[Разбор связанной реализации](symbols-0224.md#sym-223005)

Комментарий исходника

```
Request to set playback in reverse (bWantsReversePlayback = True) or forward (False)
```

<a id="sym-223663"></a>

## UChaosPathedMovementControllerComponent::WantsReversePlayback

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementControllerComponent.h, строка 105 · prototype

```
bool UChaosPathedMovementControllerComponent::WantsReversePlayback() const
```

[Разбор связанной реализации](symbols-0224.md#sym-223006)

Комментарий исходника

```
Do we want the playback to be in reverse?
```

<a id="sym-223664"></a>

## UChaosPathedMovementControllerComponent::IsReversePlayback

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementControllerComponent.h, строка 108 · prototype

```
bool UChaosPathedMovementControllerComponent::IsReversePlayback() const
```

[Разбор связанной реализации](symbols-0224.md#sym-223007)

Комментарий исходника

```
Is the playback in reverse
```

<a id="sym-223665"></a>

## UChaosPathedMovementControllerComponent::RequestLoopingPlayback

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementControllerComponent.h, строка 116 · prototype

```
void UChaosPathedMovementControllerComponent::RequestLoopingPlayback(bool bWantsLoopingPlayback,EChaosPathedMovementExecutionType ExecutionType=EChaosPathedMovementExecutionType::AuthorityOnly,bool bIsScheduled=true)
```

[Разбор связанной реализации](symbols-0224.md#sym-223008)

Комментарий исходника

```
Request the playback to be looping (True) or not (False)
```

<a id="sym-223666"></a>

## UChaosPathedMovementControllerComponent::WantsLoopingPlayback

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementControllerComponent.h, строка 119 · prototype

```
bool UChaosPathedMovementControllerComponent::WantsLoopingPlayback() const
```

[Разбор связанной реализации](symbols-0224.md#sym-223009)

Комментарий исходника

```
Do we want the playback to be looping or forward?
```

<a id="sym-223667"></a>

## UChaosPathedMovementControllerComponent::IsLoopingPlayback

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementControllerComponent.h, строка 122 · prototype

```
bool UChaosPathedMovementControllerComponent::IsLoopingPlayback() const
```

[Разбор связанной реализации](symbols-0224.md#sym-223010)

Комментарий исходника

```
Is the playback looping
```

<a id="sym-223668"></a>

## UChaosPathedMovementControllerComponent::RequestOneWayPlayback

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementControllerComponent.h, строка 129 · prototype

```
void UChaosPathedMovementControllerComponent::RequestOneWayPlayback(bool bWantsOneWayPlayback,EChaosPathedMovementExecutionType ExecutionType=EChaosPathedMovementExecutionType::AuthorityOnly,bool bIsScheduled=true)
```

[Разбор связанной реализации](symbols-0224.md#sym-223011)

Комментарий исходника

```
Request the playback be one way (0->1), or round trip (there and back, 0->1->0)
```

<a id="sym-223669"></a>

## UChaosPathedMovementControllerComponent::WantsOneWayPlayback

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementControllerComponent.h, строка 132 · prototype

```
bool UChaosPathedMovementControllerComponent::WantsOneWayPlayback() const
```

[Разбор связанной реализации](symbols-0224.md#sym-223012)

Комментарий исходника

```
Do we want the playback to be one way or round trip?
```

<a id="sym-223670"></a>

## UChaosPathedMovementControllerComponent::IsOneWayPlayback

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementControllerComponent.h, строка 135 · prototype

```
bool UChaosPathedMovementControllerComponent::IsOneWayPlayback() const
```

[Разбор связанной реализации](symbols-0224.md#sym-223013)

Комментарий исходника

```
Is the playback one way or round trip
```

<a id="sym-223671"></a>

## UChaosPathedMovementControllerComponent::OnPostSimEventReceived

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementControllerComponent.h, строка 146 · prototype

```
void UChaosPathedMovementControllerComponent::OnPostSimEventReceived(const FMoverSimulationEventData & EventData)
```

[Разбор связанной реализации](symbols-0223.md#sym-222999)

Комментарий исходника

```
Processes output events coming from the simulation and broadcasts delegates accordingly
```

<a id="sym-223672"></a>

## UChaosPathedMovementControllerComponent::OnPostFinalize

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementControllerComponent.h, строка 149 · prototype

```
void UChaosPathedMovementControllerComponent::OnPostFinalize(const FMoverSyncState & SyncState,const FMoverAuxStateContext & AuxState)
```

[Разбор связанной реализации](symbols-0223.md#sym-222998)

<a id="sym-223673"></a>

## UChaosPathedMovementControllerComponent::ShouldDisplayProgressPreviewMesh_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementControllerComponent.h, строка 153 · prototype

```
bool UChaosPathedMovementControllerComponent::ShouldDisplayProgressPreviewMesh_Implementation() const
```

[Разбор связанной реализации](symbols-0224.md#sym-223018)

Комментарий исходника

```
IChaosPathedMovementDebugDrawInterface implementation
```

<a id="sym-223674"></a>

## UChaosPathedMovementControllerComponent::GetPreviewMeshOverallPathProgress_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementControllerComponent.h, строка 154 · prototype

```
float UChaosPathedMovementControllerComponent::GetPreviewMeshOverallPathProgress_Implementation() const
```

[Разбор связанной реализации](symbols-0224.md#sym-223019)

<a id="sym-223675"></a>

## UChaosPathedMovementControllerComponent::GetProgressPreviewMeshMaterial_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementControllerComponent.h, строка 155 · prototype

```
UMaterialInterface * UChaosPathedMovementControllerComponent::GetProgressPreviewMeshMaterial_Implementation() const
```

[Разбор связанной реализации](symbols-0224.md#sym-223020)

<a id="sym-223676"></a>

## UChaosPathedMovementControllerComponent::ExecuteOrScheduleChange

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementControllerComponent.h, строка 178 · prototype

```
void UChaosPathedMovementControllerComponent::ExecuteOrScheduleChange(const FChaosMutablePathedMovementProperties & NewProperties,bool bIsScheduled,bool bIsStart=false)
```

[Разбор связанной реализации](symbols-0224.md#sym-223015)

Комментарий исходника

```
Schedule NewProperties to take effect at the earliest possible time
 @param NewProperties The properties that should take effect
 @param bIsScheduled When true, a delay is added to ensure all end points execute the change on the same frame
 @param bIsStart If true, this indicates that a start is requested as part of the changes. This is to restart if bWantsToPlay was true but the pathed movement stopped by reaching the end of the path.
```

<a id="sym-223677"></a>

## UChaosPathedMovementControllerComponent::GetPhysicsSolver

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementControllerComponent.h, строка 181 · prototype

```
Chaos::FPhysicsSolver * UChaosPathedMovementControllerComponent::GetPhysicsSolver() const
```

[Разбор связанной реализации](symbols-0224.md#sym-223014)

Комментарий исходника

```
Util function to get the physics solver
```

<a id="sym-223678"></a>

## IChaosPathedMovementDebugDrawInterface::ShouldDisplayProgressPreviewMesh

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementDebugDrawComponent.h, строка 28 · prototype

```
bool IChaosPathedMovementDebugDrawInterface::ShouldDisplayProgressPreviewMesh() const
```

Явное объявление · строки 28–28

```
28 Событие IChaosPathedMovementDebugDrawInterface::ShouldDisplayProgressPreviewMesh допускает переопределение в Blueprint. Нативная точка реализации — ShouldDisplayProgressPreviewMesh_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-223679"></a>

## IChaosPathedMovementDebugDrawInterface::GetPreviewMeshOverallPathProgress

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementDebugDrawComponent.h, строка 32 · prototype

```
float IChaosPathedMovementDebugDrawInterface::GetPreviewMeshOverallPathProgress() const
```

Явное объявление · строки 32–32

```
32 Событие IChaosPathedMovementDebugDrawInterface::GetPreviewMeshOverallPathProgress допускает переопределение в Blueprint. Нативная точка реализации — GetPreviewMeshOverallPathProgress_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-223680"></a>

## IChaosPathedMovementDebugDrawInterface::GetProgressPreviewMeshMaterial

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementDebugDrawComponent.h, строка 36 · prototype

```
UMaterialInterface * IChaosPathedMovementDebugDrawInterface::GetProgressPreviewMeshMaterial() const
```

Явное объявление · строки 36–36

```
36 Событие IChaosPathedMovementDebugDrawInterface::GetProgressPreviewMeshMaterial допускает переопределение в Blueprint. Нативная точка реализации — GetProgressPreviewMeshMaterial_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-223681"></a>

## UChaosPathedMovementDebugDrawComponent::UChaosPathedMovementDebugDrawComponent

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementDebugDrawComponent.h, строка 46 · prototype

```
UChaosPathedMovementDebugDrawComponent::UChaosPathedMovementDebugDrawComponent()
```

[Разбор связанной реализации](symbols-0224.md#sym-223025)

<a id="sym-223682"></a>

## UChaosPathedMovementDebugDrawComponent::OnRegister

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementDebugDrawComponent.h, строка 48 · prototype

```
void UChaosPathedMovementDebugDrawComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0224.md#sym-223026)

<a id="sym-223683"></a>

## UChaosPathedMovementDebugDrawComponent::OnUnregister

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementDebugDrawComponent.h, строка 49 · prototype

```
void UChaosPathedMovementDebugDrawComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-0224.md#sym-223027)

<a id="sym-223684"></a>

## UChaosPathedMovementDebugDrawComponent::CalcBounds

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementDebugDrawComponent.h, строка 51 · prototype

```
FBoxSphereBounds UChaosPathedMovementDebugDrawComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-0224.md#sym-223028)

<a id="sym-223685"></a>

## UChaosPathedMovementDebugDrawComponent::CreateRenderState_Concurrent

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementDebugDrawComponent.h, строка 60 · prototype

```
void UChaosPathedMovementDebugDrawComponent::CreateRenderState_Concurrent(FRegisterComponentContext * Context)
```

[Разбор связанной реализации](symbols-0224.md#sym-223029)

<a id="sym-223686"></a>

## UChaosPathedMovementDebugDrawComponent::CreateDebugSceneProxy

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementDebugDrawComponent.h, строка 61 · prototype

```
FDebugRenderSceneProxy * UChaosPathedMovementDebugDrawComponent::CreateDebugSceneProxy()
```

[Разбор связанной реализации](symbols-0224.md#sym-223030)

<a id="sym-223687"></a>

## UChaosPathedMovementDebugDrawComponent::UpdatePreviewMeshComp

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementDebugDrawComponent.h, строка 63 · prototype

```
void UChaosPathedMovementDebugDrawComponent::UpdatePreviewMeshComp(bool bForce=false)
```

[Разбор связанной реализации](symbols-0224.md#sym-223031)

<a id="sym-223688"></a>

## UChaosPathedMovementDebugDrawComponent::DestroyProgressPreviewMeshComp

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementDebugDrawComponent.h, строка 64 · prototype

```
void UChaosPathedMovementDebugDrawComponent::DestroyProgressPreviewMeshComp()
```

[Разбор связанной реализации](symbols-0224.md#sym-223032)

<a id="sym-223689"></a>

## UChaosPathedMovementDebugDrawComponent::GetOwnerMeshRoot

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementDebugDrawComponent.h, строка 65 · prototype

```
UMeshComponent * UChaosPathedMovementDebugDrawComponent::GetOwnerMeshRoot() const
```

[Разбор связанной реализации](symbols-0224.md#sym-223033)

<a id="sym-223690"></a>

## UChaosPathedMovementDebugDrawComponent::GetMoverComponent

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementDebugDrawComponent.h, строка 66 · prototype

```
UMoverComponent * UChaosPathedMovementDebugDrawComponent::GetMoverComponent() const
```

[Разбор связанной реализации](symbols-0224.md#sym-223034)

<a id="sym-223691"></a>

## UChaosPathedMovementDebugDrawComponent::HandleObjectPropertyChanged

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementDebugDrawComponent.h, строка 69 · prototype

```
void UChaosPathedMovementDebugDrawComponent::HandleObjectPropertyChanged(UObject * Object,FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0224.md#sym-223035)

<a id="sym-223692"></a>

## UChaosPathedMovementMode::UChaosPathedMovementMode

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementMode.h, строка 32 · prototype

```
UChaosPathedMovementMode::UChaosPathedMovementMode(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0224.md#sym-223036)

<a id="sym-223693"></a>

## UChaosPathedMovementMode::OnRegistered

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementMode.h, строка 35 · prototype

```
void UChaosPathedMovementMode::OnRegistered(const FName ModeName,const FMoverSimContext & SimContext)
```

[Разбор связанной реализации](symbols-0224.md#sym-223037)

Комментарий исходника

```
UBaseMovementMode
```

<a id="sym-223694"></a>

## UChaosPathedMovementMode::GenerateMove_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementMode.h, строка 36 · prototype

```
void UChaosPathedMovementMode::GenerateMove_Implementation(const FMoverSimContext & SimContext,const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,FProposedMove & OutProposedMove) const
```

[Разбор связанной реализации](symbols-0224.md#sym-223041)

<a id="sym-223695"></a>

## UChaosPathedMovementMode::SimulationTick_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementMode.h, строка 37 · prototype

```
void UChaosPathedMovementMode::SimulationTick_Implementation(const FSimulationTickParams & Params,FMoverTickEndData & OutputState)
```

[Разбор связанной реализации](symbols-0224.md#sym-223042)

<a id="sym-223696"></a>

## UChaosPathedMovementMode::UsesMovementBasisTransform

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementMode.h, строка 38 · prototype

```
bool UChaosPathedMovementMode::UsesMovementBasisTransform() const
```

[Разбор связанной реализации](symbols-0224.md#sym-223043)

<a id="sym-223697"></a>

## UChaosPathedMovementMode::ShouldUseConstraint

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementMode.h, строка 41 · prototype

```
bool UChaosPathedMovementMode::ShouldUseConstraint() const
```

[Разбор связанной реализации](symbols-0224.md#sym-223039)

Комментарий исходника

```
IChaosConstraintMovementModeInterface
```

<a id="sym-223698"></a>

## UChaosPathedMovementMode::GetConstraintSettings

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementMode.h, строка 42 · prototype

```
const Chaos::FPBDJointSettings & UChaosPathedMovementMode::GetConstraintSettings() const
```

[Разбор связанной реализации](symbols-0224.md#sym-223040)

<a id="sym-223699"></a>

## UChaosPathedMovementMode::CalcTargetTransform

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementMode.h, строка 45 · prototype

```
FTransform UChaosPathedMovementMode::CalcTargetTransform(float OverallPathProgress,const FTransform & BasisTransform) const
```

[Разбор связанной реализации](symbols-0224.md#sym-223053)

Комментарий исходника

```
IChaosPathedMovementModeInterface
```

<a id="sym-223700"></a>

## UChaosPathedMovementMode::PostSimulationTick_Async

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementMode.h, строка 48 · prototype

```
void UChaosPathedMovementMode::PostSimulationTick_Async(FChaosMoverPostSimContext & Context)
```

[Разбор связанной реализации](symbols-0224.md#sym-223057)

Комментарий исходника

```
IChaosPostSimulationTickInterface
```

<a id="sym-223701"></a>

## UChaosPathedMovementMode::IsDataValid

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementMode.h, строка 53 · prototype

```
EDataValidationResult UChaosPathedMovementMode::IsDataValid(FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-0224.md#sym-223056)

Комментарий исходника

```
UBaseMovementMode Interface
```

<a id="sym-223702"></a>

## UChaosPathedMovementMode::InitializePath

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementMode.h, строка 57 · prototype

```
void UChaosPathedMovementMode::InitializePath()
```

[Разбор связанной реализации](symbols-0224.md#sym-223050)

Комментарий исходника

```
Called when the owning UChaosPathedPhysicsMoverComponent is registered (i.e. at both edit and game time)
```

<a id="sym-223703"></a>

## UChaosPathedMovementMode::BP_FindPattern

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementMode.h, строка 61 · prototype

```
UChaosPathedMovementPatternBase * UChaosPathedMovementMode::BP_FindPattern(TSubclassOf<UChaosPathedMovementPatternBase> PatternType) const
```

[Разбор связанной реализации](symbols-0224.md#sym-223051)

Комментарий исходника

```
Finds the first path pattern on this mode of the given type, if there is one
```

<a id="sym-223704"></a>

## UChaosPathedMovementMode::SetOneWayTripDuration_BeginPlayOnly

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementMode.h, строка 69 · prototype

```
void UChaosPathedMovementMode::SetOneWayTripDuration_BeginPlayOnly(float NewDuration)
```

[Разбор связанной реализации](symbols-0224.md#sym-223052)

Комментарий исходника

```
Set the time it takes to travel one way along this path from start to end.
Only valid to call in BeginPlay or the Construction Script, ignored otherwise.
Once play has begun, the path duration can be modified indirectly via SetMovementTimeDilation on the owning PathedMoverComponent
```

<a id="sym-223705"></a>

## UChaosPathedMovementMode::GetOneWayTripDuration

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementMode.h, строка 70 · function

```
float UChaosPathedMovementMode::GetOneWayTripDuration() const
```

AST · строки 70–70

```
70 Возвращает OneWayPlaybackDuration
```

<a id="sym-223706"></a>

## UChaosPathedMovementMode::OnPlaybackStarting

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementMode.h, строка 73 · prototype

```
void UChaosPathedMovementMode::OnPlaybackStarting(const FMoverTimeStep & SimTime)
```

[Разбор связанной реализации](symbols-0224.md#sym-223044)

<a id="sym-223707"></a>

## UChaosPathedMovementMode::OnPlaybackStopping

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementMode.h, строка 74 · prototype

```
void UChaosPathedMovementMode::OnPlaybackStopping(const FMoverTimeStep & SimTime,bool bReachedEndOfPlayback)
```

[Разбор связанной реализации](symbols-0224.md#sym-223045)

<a id="sym-223708"></a>

## UChaosPathedMovementMode::OnPlaybackBounced

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementMode.h, строка 75 · prototype

```
void UChaosPathedMovementMode::OnPlaybackBounced(const FMoverTimeStep & SimTime)
```

[Разбор связанной реализации](symbols-0224.md#sym-223046)

<a id="sym-223709"></a>

## UChaosPathedMovementMode::OnInReverseChanging

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementMode.h, строка 76 · prototype

```
void UChaosPathedMovementMode::OnInReverseChanging(const FMoverTimeStep & SimTime,bool bNewInReverse)
```

[Разбор связанной реализации](symbols-0224.md#sym-223047)

<a id="sym-223710"></a>

## UChaosPathedMovementMode::OnLoopingChanging

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementMode.h, строка 77 · prototype

```
void UChaosPathedMovementMode::OnLoopingChanging(const FMoverTimeStep & SimTime,bool bNewLooping)
```

[Разбор связанной реализации](symbols-0224.md#sym-223048)

<a id="sym-223711"></a>

## UChaosPathedMovementMode::OnOneWayChanging

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementMode.h, строка 78 · prototype

```
void UChaosPathedMovementMode::OnOneWayChanging(const FMoverTimeStep & SimTime,bool bNewOneWay)
```

[Разбор связанной реализации](symbols-0224.md#sym-223049)

<a id="sym-223712"></a>

## UChaosPathedMovementMode::SetDefaultJointConstraintProperties

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementMode.h, строка 80 · prototype

```
void UChaosPathedMovementMode::SetDefaultJointConstraintProperties()
```

[Разбор связанной реализации](symbols-0224.md#sym-223054)

<a id="sym-223713"></a>

## UChaosPathedMovementMode::MakeChangeTime

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementMode.h, строка 138 · prototype

```
FMoverTime UChaosPathedMovementMode::MakeChangeTime(const FMoverTimeStep & TimeStep) const
```

[Разбор связанной реализации](symbols-0224.md#sym-223038)

Комментарий исходника

```
Builds the FMoverTime reference point to store when a change occurs (start of the current frame).
Sets FrameCount in fixed-dt (async) mode, leaves it INDEX_NONE in variable-dt (non-async) mode.
```

<a id="sym-223714"></a>

## ENUM_CLASS_FLAGS

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementPatternBase.h, строка 28 · prototype

```
ENUM_CLASS_FLAGS(EChaosPatternAxisMaskFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-223715"></a>

## UChaosPathedMovementPatternBase::InitializePattern

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementPatternBase.h, строка 36 · prototype

```
void UChaosPathedMovementPatternBase::InitializePattern(UChaosMoverSimulation * InSimulation)
```

[Разбор связанной реализации](symbols-0224.md#sym-223058)

<a id="sym-223716"></a>

## UChaosPathedMovementPatternBase::GetSimulation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementPatternBase.h, строка 38 · function

```
const UChaosMoverSimulation * UChaosPathedMovementPatternBase::GetSimulation() const
```

AST · строки 38–41

```
40 Возвращает Simulation
```

<a id="sym-223717"></a>

## UChaosPathedMovementPatternBase::GetMovementMode

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementPatternBase.h, строка 43 · prototype

```
UChaosPathedMovementMode & UChaosPathedMovementPatternBase::GetMovementMode() const
```

[Разбор связанной реализации](symbols-0224.md#sym-223065)

<a id="sym-223718"></a>

## UChaosPathedMovementPatternBase::CalcTargetTransform

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementPatternBase.h, строка 46 · prototype

```
FTransform UChaosPathedMovementPatternBase::CalcTargetTransform(float OverallPathProgress,const FTransform & BasisTransform) const
```

[Разбор связанной реализации](symbols-0224.md#sym-223063)

Комментарий исходника

```
Calculates the path target transform in world coordinates, at OverallPathProgress, given the path basis transform
```

<a id="sym-223719"></a>

## UChaosPathedMovementPatternBase::DebugDrawUsingStepSamples

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementPatternBase.h, строка 48 · function

```
bool UChaosPathedMovementPatternBase::DebugDrawUsingStepSamples() const
```

AST · строки 48–48

```
48 Возвращает bDebugDrawPattern
```

<a id="sym-223720"></a>

## UChaosPathedMovementPatternBase::AppendDebugDrawElements

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementPatternBase.h, строка 49 · function

```
void UChaosPathedMovementPatternBase::AppendDebugDrawElements(UChaosPathedMovementDebugDrawComponent & DebugDrawComp,FBoxSphereBounds::Builder & InOutDebugBoundsBuilder)
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-223721"></a>

## UChaosPathedMovementPatternBase::CalcUnmaskedTargetTransform

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementPatternBase.h, строка 64 · function

```
FTransform UChaosPathedMovementPatternBase::CalcUnmaskedTargetTransform(float PatternProgress,const FTransform & BasisTransform) const
```

AST · строки 64–64

```
64 Возвращает BasisTransform
```

<a id="sym-223722"></a>

## UChaosPathedMovementPatternBase::CalcMaskedTargetTransform

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementPatternBase.h, строка 69 · prototype

```
FTransform UChaosPathedMovementPatternBase::CalcMaskedTargetTransform(float PatternProgress,const FTransform & BasisTransform) const
```

[Разбор связанной реализации](symbols-0224.md#sym-223064)

Комментарий исходника

```
Utility function that calls CalcUnmaskedTargetTransform and then applies masking. This is mostly for debug drawing, which wants to
  deal with PatternProgress and not OverallPathProgress but also get the masked transform
```

<a id="sym-223723"></a>

## UChaosPathedMovementPatternBase::ConvertPathToPatternProgress

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementPatternBase.h, строка 74 · prototype

```
float UChaosPathedMovementPatternBase::ConvertPathToPatternProgress(float OverallPathProgress) const
```

[Разбор связанной реализации](symbols-0224.md#sym-223061)

Комментарий исходника

```
Converts an overall path progress to a progress on the pattern
  Returns -1 if it can't do it, say, e.g. if somehow StartAtPathProgress > EndAtPathProgress
```

<a id="sym-223724"></a>

## UChaosPathedMovementPatternBase::ConvertPatternToPathProgress

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementPatternBase.h, строка 80 · prototype

```
float UChaosPathedMovementPatternBase::ConvertPatternToPathProgress(float PatternProgress) const
```

[Разбор связанной реализации](symbols-0224.md#sym-223062)

Комментарий исходника

```
Converts a pattern progress to one overall path possible progress
If the pattern is looping, it will return the path progress corresponding to the first loop
  Note that ConvertPathToPatternProgress is not invertible, it is a surjective mapping (i.e. many-to-one mapping)
```

<a id="sym-223725"></a>

## FChaosMutablePathedMovementProperties::NetSerialize

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementTypes.h, строка 54 · prototype

```
void FChaosMutablePathedMovementProperties::NetSerialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0224.md#sym-223066)

<a id="sym-223726"></a>

## FChaosMutablePathedMovementProperties::ToString

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementTypes.h, строка 55 · prototype

```
void FChaosMutablePathedMovementProperties::ToString(FAnsiStringBuilderBase & Out) const
```

[Разбор связанной реализации](symbols-0224.md#sym-223067)

<a id="sym-223727"></a>

## FChaosMutablePathedMovementProperties::operator ==

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementTypes.h, строка 57 · prototype

```
bool FChaosMutablePathedMovementProperties::operator ==(const FChaosMutablePathedMovementProperties & Other) const
```

[Разбор связанной реализации](symbols-0224.md#sym-223068)

<a id="sym-223728"></a>

## FChaosMutablePathedMovementProperties::operator !=

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementTypes.h, строка 58 · function

```
bool FChaosMutablePathedMovementProperties::operator !=(const FChaosMutablePathedMovementProperties & Other) const
```

AST · строки 58–58

```
58 Возвращает !operator==(Other)
```

<a id="sym-223729"></a>

## FChaosPathedMovementInputs::NetSerialize

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementTypes.h, строка 87 · prototype

```
bool FChaosPathedMovementInputs::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-0224.md#sym-223069)

Комментарий исходника

```
Implementation of FMoverDataStructBase
```

<a id="sym-223730"></a>

## FChaosPathedMovementInputs::Clone

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementTypes.h, строка 88 · function

```
FMoverDataStructBase * FChaosPathedMovementInputs::Clone() const
```

AST · строки 88–88

```
88 Возвращает new FChaosPathedMovementInputs(*this)
```

<a id="sym-223731"></a>

## FChaosPathedMovementInputs::GetScriptStruct

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementTypes.h, строка 89 · function

```
UScriptStruct * FChaosPathedMovementInputs::GetScriptStruct() const
```

Возвращает результат StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–89

```
89 Возвращает StaticStruct()
```

<a id="sym-223732"></a>

## FChaosPathedMovementInputs::ToString

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementTypes.h, строка 90 · prototype

```
void FChaosPathedMovementInputs::ToString(FAnsiStringBuilderBase & Out) const
```

[Разбор связанной реализации](symbols-0224.md#sym-223070)

<a id="sym-223733"></a>

## FChaosPathedMovementInputs::ShouldReconcile

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementTypes.h, строка 91 · prototype

```
bool FChaosPathedMovementInputs::ShouldReconcile(const FMoverDataStructBase & AuthorityState) const
```

[Разбор связанной реализации](symbols-0224.md#sym-223071)

<a id="sym-223734"></a>

## FChaosPathedMovementInputs::Interpolate

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementTypes.h, строка 92 · prototype

```
void FChaosPathedMovementInputs::Interpolate(const FMoverDataStructBase & From,const FMoverDataStructBase & To,float Pct)
```

[Разбор связанной реализации](symbols-0224.md#sym-223072)

<a id="sym-223735"></a>

## FChaosPathedMovementInputs::Merge

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementTypes.h, строка 93 · prototype

```
void FChaosPathedMovementInputs::Merge(const FMoverDataStructBase & From)
```

[Разбор связанной реализации](symbols-0224.md#sym-223073)

<a id="sym-223736"></a>

## FChaosPathedMovementState::NetSerialize

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementTypes.h, строка 136 · prototype

```
bool FChaosPathedMovementState::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-0224.md#sym-223074)

<a id="sym-223737"></a>

## FChaosPathedMovementState::Clone

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementTypes.h, строка 137 · function

```
FMoverDataStructBase * FChaosPathedMovementState::Clone() const
```

AST · строки 137–137

```
137 Возвращает new FChaosPathedMovementState(*this)
```

<a id="sym-223738"></a>

## FChaosPathedMovementState::GetScriptStruct

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementTypes.h, строка 138 · function

```
UScriptStruct * FChaosPathedMovementState::GetScriptStruct() const
```

Возвращает результат StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–138

```
138 Возвращает StaticStruct()
```

<a id="sym-223739"></a>

## FChaosPathedMovementState::ToString

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementTypes.h, строка 139 · prototype

```
void FChaosPathedMovementState::ToString(FAnsiStringBuilderBase & Out) const
```

[Разбор связанной реализации](symbols-0224.md#sym-223075)

<a id="sym-223740"></a>

## FChaosPathedMovementState::ShouldReconcile

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementTypes.h, строка 140 · prototype

```
bool FChaosPathedMovementState::ShouldReconcile(const FMoverDataStructBase & AuthorityState) const
```

[Разбор связанной реализации](symbols-0224.md#sym-223076)

<a id="sym-223741"></a>

## FChaosPathedMovementState::Interpolate

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementTypes.h, строка 141 · prototype

```
void FChaosPathedMovementState::Interpolate(const FMoverDataStructBase & From,const FMoverDataStructBase & To,float Pct)
```

[Разбор связанной реализации](symbols-0224.md#sym-223077)

<a id="sym-223742"></a>

## FChaosPathedMovementModeDebugData::Clone

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementTypes.h, строка 149 · prototype

```
FMoverDataStructBase * FChaosPathedMovementModeDebugData::Clone() const
```

[Разбор связанной реализации](symbols-0224.md#sym-223078)

<a id="sym-223743"></a>

## FChaosPathedMovementModeDebugData::GetScriptStruct

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementTypes.h, строка 150 · prototype

```
UScriptStruct * FChaosPathedMovementModeDebugData::GetScriptStruct() const
```

[Разбор связанной реализации](symbols-0224.md#sym-223079)

<a id="sym-223744"></a>

## FChaosPathedMovementModeDebugData::Advance

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementTypes.h, строка 152 · function

```
void FChaosPathedMovementModeDebugData::Advance()
```

AST · строки 152–162

```
154 Записывает в PreviousServerFrame значение ServerFrame
155 Записывает в bPlaybackStartedThisFrame значение false
156 Записывает в bPlaybackStoppedThisFrame значение false
157 Записывает в bPlaybackBouncedThisFrame значение false
158 Записывает в bPlaybackReachedEndThisFrame значение false
159 Записывает в bPlaybackReverseChangedThisFrame значение false
160 Записывает в bPlaybackLoopingChangedThisFrame значение false
161 Записывает в bPlaybackOneWayChangedThisFrame значение false
```

<a id="sym-223745"></a>

## FPathedMovementStartedEventData::FPathedMovementStartedEventData

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementTypes.h, строка 216 · function

```
FPathedMovementStartedEventData::FPathedMovementStartedEventData(const FMoverTimeStep & InEventTime)
```

AST · строки 216–219

```
217 Инициализирует — : FMoverSimulationEventData(InEventTime)
218 Пустое тело функции.
```

<a id="sym-223746"></a>

## FPathedMovementStartedEventData::FPathedMovementStartedEventData

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementTypes.h, строка 220 · function

```
FPathedMovementStartedEventData::FPathedMovementStartedEventData()
```

AST · строки 220–220

```
220 Пустое тело функции.
```

<a id="sym-223747"></a>

## FPathedMovementStartedEventData::GetScriptStruct

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementTypes.h, строка 222 · function

```
UScriptStruct * FPathedMovementStartedEventData::GetScriptStruct() const
```

Возвращает результат FPathedMovementStartedEventData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–225

```
224 Возвращает FPathedMovementStartedEventData::StaticStruct()
```

<a id="sym-223748"></a>

## FPathedMovementStoppedEventData::FPathedMovementStoppedEventData

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementTypes.h, строка 233 · function

```
FPathedMovementStoppedEventData::FPathedMovementStoppedEventData(const FMoverTimeStep & InEventTime,bool InbReachedEndOfPlayback)
```

AST · строки 233–237

```
234 Инициализирует — : FMoverSimulationEventData(InEventTime) , bReachedEndOfPlayback(InbReachedEndOfPlayback)
236 Пустое тело функции.
```

<a id="sym-223749"></a>

## FPathedMovementStoppedEventData::FPathedMovementStoppedEventData

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementTypes.h, строка 238 · function

```
FPathedMovementStoppedEventData::FPathedMovementStoppedEventData()
```

AST · строки 238–238

```
238 Пустое тело функции.
```

<a id="sym-223750"></a>

## FPathedMovementStoppedEventData::GetScriptStruct

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementTypes.h, строка 240 · function

```
UScriptStruct * FPathedMovementStoppedEventData::GetScriptStruct() const
```

Возвращает результат FPathedMovementStoppedEventData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–243

```
242 Возвращает FPathedMovementStoppedEventData::StaticStruct()
```

<a id="sym-223751"></a>

## FPathedMovementBouncedEventData::FPathedMovementBouncedEventData

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementTypes.h, строка 253 · function

```
FPathedMovementBouncedEventData::FPathedMovementBouncedEventData(const FMoverTimeStep & InEventTime)
```

AST · строки 253–256

```
254 Инициализирует — : FMoverSimulationEventData(InEventTime)
255 Пустое тело функции.
```

<a id="sym-223752"></a>

## FPathedMovementBouncedEventData::FPathedMovementBouncedEventData

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementTypes.h, строка 257 · function

```
FPathedMovementBouncedEventData::FPathedMovementBouncedEventData()
```

AST · строки 257–257

```
257 Пустое тело функции.
```

<a id="sym-223753"></a>

## FPathedMovementBouncedEventData::GetScriptStruct

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementTypes.h, строка 259 · function

```
UScriptStruct * FPathedMovementBouncedEventData::GetScriptStruct() const
```

Возвращает результат FPathedMovementBouncedEventData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 259–262

```
261 Возвращает FPathedMovementBouncedEventData::StaticStruct()
```

<a id="sym-223754"></a>

## FPathedMovementInReverseChangedEventData::FPathedMovementInReverseChangedEventData

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementTypes.h, строка 270 · function

```
FPathedMovementInReverseChangedEventData::FPathedMovementInReverseChangedEventData(const FMoverTimeStep & InEventTime,bool InbNewInReverse)
```

AST · строки 270–274

```
271 Инициализирует — : FMoverSimulationEventData(InEventTime) , bNewInReverse(InbNewInReverse)
273 Пустое тело функции.
```

<a id="sym-223755"></a>

## FPathedMovementInReverseChangedEventData::FPathedMovementInReverseChangedEventData

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementTypes.h, строка 275 · function

```
FPathedMovementInReverseChangedEventData::FPathedMovementInReverseChangedEventData()
```

AST · строки 275–275

```
275 Пустое тело функции.
```

<a id="sym-223756"></a>

## FPathedMovementInReverseChangedEventData::GetScriptStruct

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementTypes.h, строка 277 · function

```
UScriptStruct * FPathedMovementInReverseChangedEventData::GetScriptStruct() const
```

Возвращает результат FPathedMovementInReverseChangedEventData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 277–280

```
279 Возвращает FPathedMovementInReverseChangedEventData::StaticStruct()
```

<a id="sym-223757"></a>

## FPathedMovementLoopingChangedEventData::FPathedMovementLoopingChangedEventData

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementTypes.h, строка 290 · function

```
FPathedMovementLoopingChangedEventData::FPathedMovementLoopingChangedEventData(const FMoverTimeStep & InEventTime,bool InbNewLooping)
```

AST · строки 290–294

```
291 Инициализирует — : FMoverSimulationEventData(InEventTime) , bNewLooping(InbNewLooping)
293 Пустое тело функции.
```

<a id="sym-223758"></a>

## FPathedMovementLoopingChangedEventData::FPathedMovementLoopingChangedEventData

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementTypes.h, строка 295 · function

```
FPathedMovementLoopingChangedEventData::FPathedMovementLoopingChangedEventData()
```

AST · строки 295–295

```
295 Пустое тело функции.
```

<a id="sym-223759"></a>

## FPathedMovementLoopingChangedEventData::GetScriptStruct

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementTypes.h, строка 297 · function

```
UScriptStruct * FPathedMovementLoopingChangedEventData::GetScriptStruct() const
```

Возвращает результат FPathedMovementLoopingChangedEventData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 297–300

```
299 Возвращает FPathedMovementLoopingChangedEventData::StaticStruct()
```

<a id="sym-223760"></a>

## FPathedMovementOneWayChangedEventData::FPathedMovementOneWayChangedEventData

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementTypes.h, строка 310 · function

```
FPathedMovementOneWayChangedEventData::FPathedMovementOneWayChangedEventData(const FMoverTimeStep & InEventTime,bool InbNewOneWay)
```

AST · строки 310–314

```
311 Инициализирует — : FMoverSimulationEventData(InEventTime) , bNewOneWay(InbNewOneWay)
313 Пустое тело функции.
```

<a id="sym-223761"></a>

## FPathedMovementOneWayChangedEventData::FPathedMovementOneWayChangedEventData

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementTypes.h, строка 315 · function

```
FPathedMovementOneWayChangedEventData::FPathedMovementOneWayChangedEventData()
```

AST · строки 315–315

```
315 Пустое тело функции.
```

<a id="sym-223762"></a>

## FPathedMovementOneWayChangedEventData::GetScriptStruct

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementTypes.h, строка 317 · function

```
UScriptStruct * FPathedMovementOneWayChangedEventData::GetScriptStruct() const
```

Возвращает результат FPathedMovementOneWayChangedEventData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 317–320

```
319 Возвращает FPathedMovementOneWayChangedEventData::StaticStruct()
```

<a id="sym-223763"></a>

## IChaosMovementActuationInterface::ShouldUseConstraint

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementTypes.h, строка 338 · prototype

```
bool IChaosMovementActuationInterface::ShouldUseConstraint() const
```

Явное объявление · строки 338–338

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-223764"></a>

## IChaosMovementActuationInterface::GetConstraintSettings

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementTypes.h, строка 341 · prototype

```
const Chaos::FPBDJointSettings & IChaosMovementActuationInterface::GetConstraintSettings() const
```

Явное объявление · строки 341–341

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-223765"></a>

## IChaosPathedMovementModeInterface::CalcTargetTransform

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPathedMovementTypes.h, строка 361 · prototype

```
FTransform IChaosPathedMovementModeInterface::CalcTargetTransform(float Progression,const FTransform & BasisTransform) const
```

Явное объявление · строки 361–361

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-223766"></a>

## FChaosPointMovementPathPoint::FChaosPointMovementPathPoint

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPointMovementPathPattern.h, строка 29 · function

```
FChaosPointMovementPathPoint::FChaosPointMovementPathPoint()
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-223767"></a>

## FChaosPointMovementPathPoint::GetWorldTransform

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPointMovementPathPattern.h, строка 49 · prototype

```
FTransform FChaosPointMovementPathPoint::GetWorldTransform(const FTransform & BasisTransform) const
```

[Разбор связанной реализации](symbols-0224.md#sym-223084)

<a id="sym-223768"></a>

## UChaosPointMovementPathPattern::InitializePattern

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPointMovementPathPattern.h, строка 83 · prototype

```
void UChaosPointMovementPathPattern::InitializePattern(UChaosMoverSimulation * InSimulation)
```

[Разбор связанной реализации](symbols-0224.md#sym-223080)

<a id="sym-223769"></a>

## UChaosPointMovementPathPattern::PostEditChangeProperty

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPointMovementPathPattern.h, строка 86 · prototype

```
void UChaosPointMovementPathPattern::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0224.md#sym-223081)

<a id="sym-223770"></a>

## UChaosPointMovementPathPattern::AppendDebugDrawElements

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPointMovementPathPattern.h, строка 89 · prototype

```
void UChaosPointMovementPathPattern::AppendDebugDrawElements(UChaosPathedMovementDebugDrawComponent & DebugDrawComp,FBoxSphereBounds::Builder & InOutDebugBoundsBuilder)
```

[Разбор связанной реализации](symbols-0224.md#sym-223083)

<a id="sym-223771"></a>

## UChaosPointMovementPathPattern::CalcUnmaskedTargetTransform

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPointMovementPathPattern.h, строка 92 · prototype

```
FTransform UChaosPointMovementPathPattern::CalcUnmaskedTargetTransform(float PatternProgress,const FTransform & BasisTransform) const
```

[Разбор связанной реализации](symbols-0224.md#sym-223085)

<a id="sym-223772"></a>

## UChaosPointMovementPathPattern::RefreshAssignedPointProgress

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPointMovementPathPattern.h, строка 94 · prototype

```
void UChaosPointMovementPathPattern::RefreshAssignedPointProgress(const FTransform & PathBasisTransform) const
```

[Разбор связанной реализации](symbols-0224.md#sym-223086)

<a id="sym-223773"></a>

## UChaosPointMovementPathPattern::GetPathBasisTransform

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosPointMovementPathPattern.h, строка 95 · prototype

```
FTransform UChaosPointMovementPathPattern::GetPathBasisTransform() const
```

[Разбор связанной реализации](symbols-0224.md#sym-223082)

<a id="sym-223774"></a>

## UChaosSplineMovementPathPattern::InitializePattern

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosSplineMovementPathPattern.h, строка 30 · prototype

```
void UChaosSplineMovementPathPattern::InitializePattern(UChaosMoverSimulation * InSimulation)
```

[Разбор связанной реализации](symbols-0224.md#sym-223087)

<a id="sym-223775"></a>

## UChaosSplineMovementPathPattern::DebugDrawUsingStepSamples

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosSplineMovementPathPattern.h, строка 33 · function

```
bool UChaosSplineMovementPathPattern::DebugDrawUsingStepSamples() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 33–33

```
33 Возвращает false
```

<a id="sym-223776"></a>

## UChaosSplineMovementPathPattern::HasValidBounds

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosSplineMovementPathPattern.h, строка 35 · function

```
bool UChaosSplineMovementPathPattern::HasValidBounds() const
```

Результат определяет оператор > для левого операнда UpperBound и правого операнда LowerBound.

AST · строки 35–35

```
35 Возвращает UpperBound > LowerBound
```

<a id="sym-223777"></a>

## UChaosSplineMovementPathPattern::CalcUnmaskedTargetTransform

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/ChaosSplineMovementPathPattern.h, строка 38 · prototype

```
FTransform UChaosSplineMovementPathPattern::CalcUnmaskedTargetTransform(float PatternProgress,const FTransform & BasisTransform) const
```

[Разбор связанной реализации](symbols-0224.md#sym-223088)

<a id="sym-223778"></a>

## UChaosPathedMovementReachedEndTransition::UChaosPathedMovementReachedEndTransition

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/Transitions/ChaosPathedMovementReachedEndTransition.h, строка 18 · prototype

```
UE_API UChaosPathedMovementReachedEndTransition::UChaosPathedMovementReachedEndTransition(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0224.md#sym-223089)

<a id="sym-223779"></a>

## UChaosPathedMovementReachedEndTransition::Evaluate_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/Transitions/ChaosPathedMovementReachedEndTransition.h, строка 20 · prototype

```
UE_API FTransitionEvalResult UChaosPathedMovementReachedEndTransition::Evaluate_Implementation(const FSimulationTickParams & Params) const
```

[Разбор связанной реализации](symbols-0224.md#sym-223090)

<a id="sym-223780"></a>

## UChaosPathedMovementReachedEndTransition::Trigger_Implementation

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/PathedMovement/Transitions/ChaosPathedMovementReachedEndTransition.h, строка 21 · prototype

```
UE_API void UChaosPathedMovementReachedEndTransition::Trigger_Implementation(const FSimulationTickParams & Params)
```

[Разбор связанной реализации](symbols-0224.md#sym-223091)

<a id="sym-223781"></a>

## UChaosGroundMovementUtils::ComputeLocalGroundVelocity_Internal

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Utilities/ChaosGroundMovementUtils.h, строка 63 · prototype

```
FVector UChaosGroundMovementUtils::ComputeLocalGroundVelocity_Internal(const FVector & Position,const FFloorCheckResult & FloorResult)
```

[Разбор связанной реализации](symbols-0224.md#sym-223092)

Комментарий исходника

```
Computes the local velocity at the supplied position of the hit object in floor result
```

<a id="sym-223782"></a>

## UChaosGroundMovementUtils::ComputeRequestedMove

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Utilities/ChaosGroundMovementUtils.h, строка 67 · prototype

```
FProposedMove UChaosGroundMovementUtils::ComputeRequestedMove(const FRequestedMoveParams & Params)
```

[Разбор связанной реализации](symbols-0224.md#sym-223094)

Комментарий исходника

```
Computes the local velocity at the supplied position of the hit object in floor result
```

<a id="sym-223783"></a>

## UChaosGroundMovementUtils::GetRigidParticleHandleFromFloorResult_Internal

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Utilities/ChaosGroundMovementUtils.h, строка 69 · prototype

```
Chaos::FPBDRigidParticleHandle * UChaosGroundMovementUtils::GetRigidParticleHandleFromFloorResult_Internal(const FFloorCheckResult & FloorResult)
```

[Разбор связанной реализации](symbols-0224.md#sym-223093)

<a id="sym-223784"></a>

## UE::ChaosMover::Utils::FloorSweep_Internal

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Utilities/ChaosMoverQueryUtils.h, строка 28 · prototype

```
void UE::ChaosMover::Utils::FloorSweep_Internal(const FFloorSweepParams & Params,FFloorCheckResult & OutFloorResult,FWaterCheckResult & OutWaterResult)
```

[Разбор связанной реализации](symbols-0224.md#sym-223096)

<a id="sym-223785"></a>

## UE::ChaosMover::Utils::CapsuleOverlapTest_Internal

Plugins/Experimental/ChaosMover/Source/ChaosMover/Public/ChaosMover/Utilities/ChaosMoverQueryUtils.h, строка 43 · prototype

```
bool UE::ChaosMover::Utils::CapsuleOverlapTest_Internal(const FCapsuleOverlapTestParams & Params)
```

[Разбор связанной реализации](symbols-0224.md#sym-223097)

<a id="sym-223786"></a>

## FChaosDestructionEvent::GENERATED_USTRUCT_BODY

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 26 · prototype

```
FChaosDestructionEvent::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-223787"></a>

## FChaosDestructionEvent::FChaosDestructionEvent

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 55 · function

```
FChaosDestructionEvent::FChaosDestructionEvent()
```

AST · строки 55–66

```
56 Инициализирует — : Position(FVector::ZeroVector) , Normal(FVector::ZeroVector) , Velocity(FVector::ZeroVector) , AngularVelocity(FVector::ZeroVector) , ExtentMin(0.f) , ExtentMax(0.f) , ParticleID() , Time(0.f) , Type(-1)
65 Пустое тело функции.
```

<a id="sym-223788"></a>

## FChaosDestructionEvent::operator ==

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 68 · function

```
bool FChaosDestructionEvent::operator ==(const FChaosDestructionEvent & Other) const
```

AST · строки 68–80

```
70 Если ((Other.Position != Position) || (Other.Normal != Normal) || (Other.Velocity != Velocity) || (Other.AngularVelocity != AngularVelocity) || (Other.ExtentMin != ExtentMin) || (Other.ExtentMax != ExtentMax) || (Other.ParticleID != ParticleID) || (Other.Time != Time) || (Other.Type != Type))
77   Возвращает false
79 Возвращает true
```

<a id="sym-223789"></a>

## FChaosDestructionEvent::operator !=

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 82 · function

```
bool FChaosDestructionEvent::operator !=(const FChaosDestructionEvent & Other) const
```

AST · строки 82–85

```
84 Возвращает !(*this == Other)
```

<a id="sym-223790"></a>

## FSolverData::FSolverData

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 90 · function

```
FSolverData::FSolverData()
```

AST · строки 90–92

```
91 Инициализирует — : Solver(nullptr)
92 Пустое тело функции.
```

<a id="sym-223791"></a>

## FNiagaraDIChaosDestruction_GPUData::ResetAll

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 159 · function

```
void FNiagaraDIChaosDestruction_GPUData::ResetAll()
```

AST · строки 159–188

```
161 Вызывает PositionArray.Reset()
162 Вызывает VelocityArray.Reset()
163 Вызывает ExtentMinArray.Reset()
164 Вызывает ExtentMaxArray.Reset()
165 Вызывает VolumeArray.Reset()
166 Вызывает SolverIDArray.Reset()
167 Вызывает DensityArray.Reset()
168 Вызывает FrictionArray.Reset()
169 Вызывает RestitutionArray.Reset()
170 Вызывает SurfaceTypeArray.Reset()
171 Вызывает ColorArray.Reset()
173 Вызывает IncomingLocationArray.Reset()
174 Вызывает IncomingAccumulatedImpulseArray.Reset()
175 Вызывает IncomingNormalArray.Reset()
176 Вызывает IncomingVelocity1Array.Reset()
177 Вызывает IncomingVelocity2Array.Reset()
178 Вызывает IncomingAngularVelocity1Array.Reset()
179 Вызывает IncomingAngularVelocity2Array.Reset()
180 Вызывает IncomingMass1Array.Reset()
181 Вызывает IncomingMass2Array.Reset()
182 Вызывает IncomingTimeArray.Reset()
184 Вызывает TransformTranslationArray.Reset()
185 Вызывает TransformRotationArray.Reset()
186 Вызывает TransformScaleArray.Reset()
187 Вызывает BoundsArray.Reset()
```

<a id="sym-223792"></a>

## FNiagaraDIChaosDestruction_InstanceDataToPassToRT::FNiagaraDIChaosDestruction_InstanceDataToPassToRT

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 253 · function

```
FNiagaraDIChaosDestruction_InstanceDataToPassToRT::FNiagaraDIChaosDestruction_InstanceDataToPassToRT()
```

AST · строки 253–256

```
255 Вызывает FMemory::Memzero(this, sizeof(FNiagaraDIChaosDestruction_InstanceDataToPassToRT))
```

<a id="sym-223793"></a>

## UNiagaraDataInterfaceChaosDestruction::PostInitProperties

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 543 · prototype

```
UE_API void UNiagaraDataInterfaceChaosDestruction::PostInitProperties()
```

[Разбор связанной реализации](symbols-0224.md#sym-223911)

Комментарий исходника

```
----------------------------------------------------------------------------
UObject Interface
```

<a id="sym-223794"></a>

## UNiagaraDataInterfaceChaosDestruction::PostLoad

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 544 · prototype

```
UE_API void UNiagaraDataInterfaceChaosDestruction::PostLoad()
```

[Разбор связанной реализации](symbols-0224.md#sym-223912)

<a id="sym-223795"></a>

## UNiagaraDataInterfaceChaosDestruction::BeginDestroy

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 545 · prototype

```
UE_API void UNiagaraDataInterfaceChaosDestruction::BeginDestroy()
```

[Разбор связанной реализации](symbols-0224.md#sym-223913)

<a id="sym-223796"></a>

## UNiagaraDataInterfaceChaosDestruction::PostEditChangeProperty

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 547 · prototype

```
UE_API void UNiagaraDataInterfaceChaosDestruction::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0224.md#sym-223914)

<a id="sym-223797"></a>

## UNiagaraDataInterfaceChaosDestruction::InitPerInstanceData

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 552 · prototype

```
UE_API bool UNiagaraDataInterfaceChaosDestruction::InitPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0224.md#sym-223919)

Комментарий исходника

```
----------------------------------------------------------------------------
UNiagaraDataInterface Interface
```

<a id="sym-223798"></a>

## UNiagaraDataInterfaceChaosDestruction::DestroyPerInstanceData

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 553 · prototype

```
UE_API void UNiagaraDataInterfaceChaosDestruction::DestroyPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0224.md#sym-223921)

<a id="sym-223799"></a>

## UNiagaraDataInterfaceChaosDestruction::PerInstanceTick

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 554 · prototype

```
UE_API bool UNiagaraDataInterfaceChaosDestruction::PerInstanceTick(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0224.md#sym-223950)

<a id="sym-223800"></a>

## UNiagaraDataInterfaceChaosDestruction::PerInstanceDataSize

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 555 · prototype

```
UE_API int32 UNiagaraDataInterfaceChaosDestruction::PerInstanceDataSize() const
```

[Разбор связанной реализации](symbols-0224.md#sym-223917)

<a id="sym-223801"></a>

## UNiagaraDataInterfaceChaosDestruction::GetVMExternalFunction

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 557 · prototype

```
UE_API void UNiagaraDataInterfaceChaosDestruction::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

[Разбор связанной реализации](symbols-0224.md#sym-223972)

<a id="sym-223802"></a>

## UNiagaraDataInterfaceChaosDestruction::Equals

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 558 · prototype

```
UE_API bool UNiagaraDataInterfaceChaosDestruction::Equals(const UNiagaraDataInterface * Other) const
```

[Разбор связанной реализации](symbols-0224.md#sym-223916)

<a id="sym-223803"></a>

## UNiagaraDataInterfaceChaosDestruction::CanExecuteOnTarget

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 559 · function

```
bool UNiagaraDataInterfaceChaosDestruction::CanExecuteOnTarget(ENiagaraSimTarget Target) const
```

AST · строки 559–559

```
559 Возвращает true || (Target == ENiagaraSimTarget::CPUSim)
```

<a id="sym-223804"></a>

## UNiagaraDataInterfaceChaosDestruction::HasPreSimulateTick

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 561 · function

```
bool UNiagaraDataInterfaceChaosDestruction::HasPreSimulateTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 561–561

```
561 Возвращает true
```

<a id="sym-223805"></a>

## UNiagaraDataInterfaceChaosDestruction::AppendCompileHash

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 565 · prototype

```
UE_API bool UNiagaraDataInterfaceChaosDestruction::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0224.md#sym-223993)

<a id="sym-223806"></a>

## UNiagaraDataInterfaceChaosDestruction::GetParameterDefinitionHLSL

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 566 · prototype

```
UE_API void UNiagaraDataInterfaceChaosDestruction::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0224.md#sym-223994)

<a id="sym-223807"></a>

## UNiagaraDataInterfaceChaosDestruction::GetFunctionHLSL

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 567 · prototype

```
UE_API bool UNiagaraDataInterfaceChaosDestruction::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0224.md#sym-223995)

<a id="sym-223808"></a>

## UNiagaraDataInterfaceChaosDestruction::BuildShaderParameters

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 569 · prototype

```
UE_API void UNiagaraDataInterfaceChaosDestruction::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0224.md#sym-223996)

<a id="sym-223809"></a>

## UNiagaraDataInterfaceChaosDestruction::SetShaderParameters

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 570 · prototype

```
UE_API void UNiagaraDataInterfaceChaosDestruction::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

[Разбор связанной реализации](symbols-0224.md#sym-223997)

<a id="sym-223810"></a>

## UNiagaraDataInterfaceChaosDestruction::GetPosition

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 575 · prototype

```
void UNiagaraDataInterfaceChaosDestruction::GetPosition(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0224.md#sym-223973)

Комментарий исходника

```
----------------------------------------------------------------------------
EXPOSED FUNCTIONS
```

<a id="sym-223811"></a>

## UNiagaraDataInterfaceChaosDestruction::GetNormal

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 578 · prototype

```
void UNiagaraDataInterfaceChaosDestruction::GetNormal(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0224.md#sym-223974)

<a id="sym-223812"></a>

## UNiagaraDataInterfaceChaosDestruction::GetVelocity

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 581 · prototype

```
void UNiagaraDataInterfaceChaosDestruction::GetVelocity(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0224.md#sym-223975)

<a id="sym-223813"></a>

## UNiagaraDataInterfaceChaosDestruction::GetAngularVelocity

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 584 · prototype

```
void UNiagaraDataInterfaceChaosDestruction::GetAngularVelocity(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0224.md#sym-223976)

<a id="sym-223814"></a>

## UNiagaraDataInterfaceChaosDestruction::GetExtentMin

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 587 · prototype

```
void UNiagaraDataInterfaceChaosDestruction::GetExtentMin(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0224.md#sym-223977)

<a id="sym-223815"></a>

## UNiagaraDataInterfaceChaosDestruction::GetExtentMax

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 590 · prototype

```
void UNiagaraDataInterfaceChaosDestruction::GetExtentMax(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0224.md#sym-223978)

<a id="sym-223816"></a>

## UNiagaraDataInterfaceChaosDestruction::GetVolume

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 593 · prototype

```
void UNiagaraDataInterfaceChaosDestruction::GetVolume(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0224.md#sym-223979)

<a id="sym-223817"></a>

## UNiagaraDataInterfaceChaosDestruction::GetParticleIdsToSpawnAtTime

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 596 · prototype

```
void UNiagaraDataInterfaceChaosDestruction::GetParticleIdsToSpawnAtTime(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0224.md#sym-223980)

<a id="sym-223818"></a>

## UNiagaraDataInterfaceChaosDestruction::GetPointType

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 599 · prototype

```
void UNiagaraDataInterfaceChaosDestruction::GetPointType(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0224.md#sym-223981)

<a id="sym-223819"></a>

## UNiagaraDataInterfaceChaosDestruction::GetColor

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 602 · prototype

```
void UNiagaraDataInterfaceChaosDestruction::GetColor(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0224.md#sym-223982)

<a id="sym-223820"></a>

## UNiagaraDataInterfaceChaosDestruction::GetSolverTime

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 605 · prototype

```
void UNiagaraDataInterfaceChaosDestruction::GetSolverTime(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0224.md#sym-223983)

<a id="sym-223821"></a>

## UNiagaraDataInterfaceChaosDestruction::GetDensity

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 608 · prototype

```
void UNiagaraDataInterfaceChaosDestruction::GetDensity(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0224.md#sym-223984)

<a id="sym-223822"></a>

## UNiagaraDataInterfaceChaosDestruction::GetFriction

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 611 · prototype

```
void UNiagaraDataInterfaceChaosDestruction::GetFriction(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0224.md#sym-223985)

<a id="sym-223823"></a>

## UNiagaraDataInterfaceChaosDestruction::GetRestitution

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 614 · prototype

```
void UNiagaraDataInterfaceChaosDestruction::GetRestitution(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0224.md#sym-223986)

<a id="sym-223824"></a>

## UNiagaraDataInterfaceChaosDestruction::GetSize

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 617 · prototype

```
void UNiagaraDataInterfaceChaosDestruction::GetSize(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0224.md#sym-223988)

<a id="sym-223825"></a>

## UNiagaraDataInterfaceChaosDestruction::GetTransform

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 620 · prototype

```
void UNiagaraDataInterfaceChaosDestruction::GetTransform(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0224.md#sym-223987)

<a id="sym-223826"></a>

## UNiagaraDataInterfaceChaosDestruction::GetSurfaceType

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 623 · prototype

```
void UNiagaraDataInterfaceChaosDestruction::GetSurfaceType(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0224.md#sym-223989)

<a id="sym-223827"></a>

## UNiagaraDataInterfaceChaosDestruction::GetCollisionData

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 626 · prototype

```
void UNiagaraDataInterfaceChaosDestruction::GetCollisionData(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0224.md#sym-223990)

<a id="sym-223828"></a>

## UNiagaraDataInterfaceChaosDestruction::GetBreakingData

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 629 · prototype

```
void UNiagaraDataInterfaceChaosDestruction::GetBreakingData(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0224.md#sym-223991)

<a id="sym-223829"></a>

## UNiagaraDataInterfaceChaosDestruction::GetTrailingData

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 632 · prototype

```
void UNiagaraDataInterfaceChaosDestruction::GetTrailingData(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0224.md#sym-223992)

<a id="sym-223830"></a>

## UNiagaraDataInterfaceChaosDestruction::CollisionDataSortByMassPredicateMaxToMin

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 635 · function

```
bool UNiagaraDataInterfaceChaosDestruction::CollisionDataSortByMassPredicateMaxToMin(const Chaos::FCollidingDataExt & Lhs,const Chaos::FCollidingDataExt & Rhs)
```

AST · строки 635–638

```
637 Возвращает FMath::Max(Lhs.Mass1, Lhs.Mass2) > FMath::Max(Rhs.Mass1, Rhs.Mass2)
```

<a id="sym-223831"></a>

## UNiagaraDataInterfaceChaosDestruction::CollisionDataSortByMassPredicateMinToMax

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 640 · function

```
bool UNiagaraDataInterfaceChaosDestruction::CollisionDataSortByMassPredicateMinToMax(const Chaos::FCollidingDataExt & Lhs,const Chaos::FCollidingDataExt & Rhs)
```

AST · строки 640–643

```
642 Возвращает FMath::Max(Lhs.Mass1, Lhs.Mass2) < FMath::Max(Rhs.Mass1, Rhs.Mass2)
```

<a id="sym-223832"></a>

## UNiagaraDataInterfaceChaosDestruction::CollisionDataRandomShuffleSortPredicate

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 645 · function

```
bool UNiagaraDataInterfaceChaosDestruction::CollisionDataRandomShuffleSortPredicate(const Chaos::FCollidingDataExt & Lhs,const Chaos::FCollidingDataExt & Rhs)
```

AST · строки 645–648

```
647 Возвращает FMath::FRand() < 0.5f
```

<a id="sym-223833"></a>

## UNiagaraDataInterfaceChaosDestruction::BreakingDataSortByMassPredicateMaxToMin

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 650 · function

```
bool UNiagaraDataInterfaceChaosDestruction::BreakingDataSortByMassPredicateMaxToMin(const Chaos::FBreakingDataExt & Lhs,const Chaos::FBreakingDataExt & Rhs)
```

Результат определяет оператор > для левого операнда Lhs.Mass и правого операнда Rhs.Mass.

AST · строки 650–653

```
652 Возвращает Lhs.Mass > Rhs.Mass
```

<a id="sym-223834"></a>

## UNiagaraDataInterfaceChaosDestruction::BreakingDataSortByMassPredicateMinToMax

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 655 · function

```
bool UNiagaraDataInterfaceChaosDestruction::BreakingDataSortByMassPredicateMinToMax(const Chaos::FBreakingDataExt & Lhs,const Chaos::FBreakingDataExt & Rhs)
```

Результат определяет оператор < для левого операнда Lhs.Mass и правого операнда Rhs.Mass.

AST · строки 655–658

```
657 Возвращает Lhs.Mass < Rhs.Mass
```

<a id="sym-223835"></a>

## UNiagaraDataInterfaceChaosDestruction::BreakingDataRandomShuffleSortPredicate

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 660 · function

```
bool UNiagaraDataInterfaceChaosDestruction::BreakingDataRandomShuffleSortPredicate(const Chaos::FBreakingDataExt & Lhs,const Chaos::FBreakingDataExt & Rhs)
```

AST · строки 660–663

```
662 Возвращает FMath::FRand() < 0.5f
```

<a id="sym-223836"></a>

## UNiagaraDataInterfaceChaosDestruction::TrailingDataSortByMassPredicateMaxToMin

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 665 · function

```
bool UNiagaraDataInterfaceChaosDestruction::TrailingDataSortByMassPredicateMaxToMin(const Chaos::FTrailingDataExt & Lhs,const Chaos::FTrailingDataExt & Rhs)
```

Результат определяет оператор > для левого операнда Lhs.Mass и правого операнда Rhs.Mass.

AST · строки 665–668

```
667 Возвращает Lhs.Mass > Rhs.Mass
```

<a id="sym-223837"></a>

## UNiagaraDataInterfaceChaosDestruction::TrailingDataSortByMassPredicateMinToMax

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 670 · function

```
bool UNiagaraDataInterfaceChaosDestruction::TrailingDataSortByMassPredicateMinToMax(const Chaos::FTrailingDataExt & Lhs,const Chaos::FTrailingDataExt & Rhs)
```

Результат определяет оператор < для левого операнда Lhs.Mass и правого операнда Rhs.Mass.

AST · строки 670–673

```
672 Возвращает Lhs.Mass < Rhs.Mass
```

<a id="sym-223838"></a>

## UNiagaraDataInterfaceChaosDestruction::TrailingDataRandomShuffleSortPredicate

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 675 · function

```
bool UNiagaraDataInterfaceChaosDestruction::TrailingDataRandomShuffleSortPredicate(const Chaos::FTrailingDataExt & Lhs,const Chaos::FTrailingDataExt & Rhs)
```

AST · строки 675–678

```
677 Возвращает FMath::FRand() < 0.5f
```

<a id="sym-223839"></a>

## UNiagaraDataInterfaceChaosDestruction::GetLastSpawnedPointID

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 680 · function

```
int32 UNiagaraDataInterfaceChaosDestruction::GetLastSpawnedPointID()
```

AST · строки 680–683

```
682 Возвращает LastSpawnedPointID
```

<a id="sym-223840"></a>

## UNiagaraDataInterfaceChaosDestruction::GetSolverTime

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 684 · function

```
float UNiagaraDataInterfaceChaosDestruction::GetSolverTime()
```

AST · строки 684–687

```
686 Возвращает SolverTime
```

<a id="sym-223841"></a>

## UNiagaraDataInterfaceChaosDestruction::ProvidePerInstanceDataForRenderThread

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 689 · prototype

```
UE_API void UNiagaraDataInterfaceChaosDestruction::ProvidePerInstanceDataForRenderThread(void * DataForRenderThread,void * PerInstanceData,const FNiagaraSystemInstanceID & SystemInstance)
```

[Разбор связанной реализации](symbols-0224.md#sym-224000)

<a id="sym-223842"></a>

## UNiagaraDataInterfaceChaosDestruction::GetFunctionsInternal

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 693 · prototype

```
UE_API void UNiagaraDataInterfaceChaosDestruction::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0224.md#sym-223951)

<a id="sym-223843"></a>

## UNiagaraDataInterfaceChaosDestruction::RegisterWithSolverEventManager

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 696 · prototype

```
UE_API void UNiagaraDataInterfaceChaosDestruction::RegisterWithSolverEventManager(Chaos::FPhysicsSolver * Solver)
```

[Разбор связанной реализации](symbols-0224.md#sym-223918)

<a id="sym-223844"></a>

## UNiagaraDataInterfaceChaosDestruction::CopyToInternal

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 697 · prototype

```
UE_API bool UNiagaraDataInterfaceChaosDestruction::CopyToInternal(UNiagaraDataInterface * Destination) const
```

[Разбор связанной реализации](symbols-0224.md#sym-223915)

<a id="sym-223845"></a>

## UNiagaraDataInterfaceChaosDestruction::ResetInstData

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 699 · prototype

```
UE_API void UNiagaraDataInterfaceChaosDestruction::ResetInstData(FNDIChaosDestruction_InstanceData * InstData)
```

[Разбор связанной реализации](symbols-0224.md#sym-223949)

<a id="sym-223846"></a>

## UNiagaraDataInterfaceChaosDestruction::HandleCollisionEvents

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 701 · prototype

```
UE_API void UNiagaraDataInterfaceChaosDestruction::HandleCollisionEvents(const Chaos::FCollisionEventData & Event)
```

[Разбор связанной реализации](symbols-0224.md#sym-223925)

<a id="sym-223847"></a>

## UNiagaraDataInterfaceChaosDestruction::FilterAllCollisions

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 702 · prototype

```
UE_API void UNiagaraDataInterfaceChaosDestruction::FilterAllCollisions(TArray<Chaos::FCollidingDataExt> & AllCollisionsArray)
```

[Разбор связанной реализации](symbols-0224.md#sym-223926)

<a id="sym-223848"></a>

## UNiagaraDataInterfaceChaosDestruction::SortCollisions

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 704 · prototype

```
UE_API void UNiagaraDataInterfaceChaosDestruction::SortCollisions(TArray<Chaos::FCollidingDataExt> & CollisionsArray)
```

[Разбор связанной реализации](symbols-0224.md#sym-223928)

<a id="sym-223849"></a>

## UNiagaraDataInterfaceChaosDestruction::GetCollisionsToSpawnFromCollisions

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 706 · prototype

```
UE_API void UNiagaraDataInterfaceChaosDestruction::GetCollisionsToSpawnFromCollisions(TArray<Chaos::FCollidingDataExt> & AllCollisionsArray,TArray<Chaos::FCollidingDataExt> & CollisionsToSpawnArray)
```

[Разбор связанной реализации](symbols-0224.md#sym-223930)

<a id="sym-223850"></a>

## UNiagaraDataInterfaceChaosDestruction::SpawnParticlesFromCollision

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 709 · prototype

```
UE_API int32 UNiagaraDataInterfaceChaosDestruction::SpawnParticlesFromCollision(FSolverData SolverData,Chaos::FCollidingDataExt & Collision,FNDIChaosDestruction_InstanceData * InstData,float TimeData_MapsCreated,int32 IdxSolver)
```

[Разбор связанной реализации](symbols-0224.md#sym-223931)

<a id="sym-223851"></a>

## UNiagaraDataInterfaceChaosDestruction::HandleBreakingEvents

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 715 · prototype

```
UE_API void UNiagaraDataInterfaceChaosDestruction::HandleBreakingEvents(const Chaos::FBreakingEventData & Event)
```

[Разбор связанной реализации](symbols-0224.md#sym-223933)

<a id="sym-223852"></a>

## UNiagaraDataInterfaceChaosDestruction::FilterAllBreakings

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 716 · prototype

```
UE_API void UNiagaraDataInterfaceChaosDestruction::FilterAllBreakings(TArray<Chaos::FBreakingDataExt> & AllBreakingsArray)
```

[Разбор связанной реализации](symbols-0224.md#sym-223934)

<a id="sym-223853"></a>

## UNiagaraDataInterfaceChaosDestruction::SortBreakings

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 718 · prototype

```
UE_API void UNiagaraDataInterfaceChaosDestruction::SortBreakings(TArray<Chaos::FBreakingDataExt> & BreakingsArray)
```

[Разбор связанной реализации](symbols-0224.md#sym-223936)

<a id="sym-223854"></a>

## UNiagaraDataInterfaceChaosDestruction::GetBreakingsToSpawnFromBreakings

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 720 · prototype

```
UE_API void UNiagaraDataInterfaceChaosDestruction::GetBreakingsToSpawnFromBreakings(TArray<Chaos::FBreakingDataExt> & AllBreakingsArray,TArray<Chaos::FBreakingDataExt> & BreakingsToSpawnArray)
```

[Разбор связанной реализации](symbols-0224.md#sym-223938)

<a id="sym-223855"></a>

## UNiagaraDataInterfaceChaosDestruction::SpawnParticlesFromBreaking

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 723 · prototype

```
UE_API int32 UNiagaraDataInterfaceChaosDestruction::SpawnParticlesFromBreaking(FSolverData SolverData,Chaos::FBreakingDataExt & Breaking,FNDIChaosDestruction_InstanceData * InstData,float TimeData_MapsCreated,int32 IdxSolver)
```

[Разбор связанной реализации](symbols-0224.md#sym-223939)

<a id="sym-223856"></a>

## UNiagaraDataInterfaceChaosDestruction::HandleTrailingEvents

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 729 · prototype

```
UE_API void UNiagaraDataInterfaceChaosDestruction::HandleTrailingEvents(const Chaos::FTrailingEventData & Event)
```

[Разбор связанной реализации](symbols-0224.md#sym-223941)

<a id="sym-223857"></a>

## UNiagaraDataInterfaceChaosDestruction::FilterAllTrailings

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 730 · prototype

```
UE_API void UNiagaraDataInterfaceChaosDestruction::FilterAllTrailings(TArray<Chaos::FTrailingDataExt> & AllTrailingsArray)
```

[Разбор связанной реализации](symbols-0224.md#sym-223944)

<a id="sym-223858"></a>

## UNiagaraDataInterfaceChaosDestruction::SortTrailings

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 732 · prototype

```
UE_API void UNiagaraDataInterfaceChaosDestruction::SortTrailings(TArray<Chaos::FTrailingDataExt> & TrailingsArray)
```

[Разбор связанной реализации](symbols-0224.md#sym-223945)

<a id="sym-223859"></a>

## UNiagaraDataInterfaceChaosDestruction::GetTrailingsToSpawnFromTrailings

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 734 · prototype

```
UE_API void UNiagaraDataInterfaceChaosDestruction::GetTrailingsToSpawnFromTrailings(TArray<Chaos::FTrailingDataExt> & AllTrailingsArray,TArray<Chaos::FTrailingDataExt> & TrailingsToSpawnArray)
```

[Разбор связанной реализации](symbols-0224.md#sym-223946)

<a id="sym-223860"></a>

## UNiagaraDataInterfaceChaosDestruction::SpawnParticlesFromTrailing

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 737 · prototype

```
UE_API int32 UNiagaraDataInterfaceChaosDestruction::SpawnParticlesFromTrailing(FSolverData SolverData,Chaos::FTrailingDataExt & Trailing,FNDIChaosDestruction_InstanceData * InstData,float TimeData_MapsCreated,int32 IdxSolver)
```

[Разбор связанной реализации](symbols-0224.md#sym-223947)

<a id="sym-223861"></a>

## UNiagaraDataInterfaceChaosDestruction::CollisionCallback

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 743 · prototype

```
UE_API bool UNiagaraDataInterfaceChaosDestruction::CollisionCallback(FNDIChaosDestruction_InstanceData * InstData)
```

[Разбор связанной реализации](symbols-0224.md#sym-223932)

<a id="sym-223862"></a>

## UNiagaraDataInterfaceChaosDestruction::BreakingCallback

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 744 · prototype

```
UE_API bool UNiagaraDataInterfaceChaosDestruction::BreakingCallback(FNDIChaosDestruction_InstanceData * InstData)
```

[Разбор связанной реализации](symbols-0224.md#sym-223940)

<a id="sym-223863"></a>

## UNiagaraDataInterfaceChaosDestruction::TrailingCallback

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 745 · prototype

```
UE_API bool UNiagaraDataInterfaceChaosDestruction::TrailingCallback(FNDIChaosDestruction_InstanceData * InstData)
```

[Разбор связанной реализации](symbols-0224.md#sym-223948)

<a id="sym-223864"></a>

## UNiagaraDataInterfaceChaosDestruction::PushToRenderThreadImpl

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 747 · prototype

```
UE_API void UNiagaraDataInterfaceChaosDestruction::PushToRenderThreadImpl()
```

[Разбор связанной реализации](symbols-0224.md#sym-223998)

<a id="sym-223865"></a>

## FNiagaraDataInterfaceProxyChaosDestruction::ConsumePerInstanceDataFromGameThread

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 777 · prototype

```
void FNiagaraDataInterfaceProxyChaosDestruction::ConsumePerInstanceDataFromGameThread(void * PerInstanceData,const FNiagaraSystemInstanceID & Instance)
```

[Разбор связанной реализации](symbols-0225.md#sym-224003)

<a id="sym-223866"></a>

## FNiagaraDataInterfaceProxyChaosDestruction::PerInstanceDataPassedToRenderThreadSize

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 778 · function

```
int32 FNiagaraDataInterfaceProxyChaosDestruction::PerInstanceDataPassedToRenderThreadSize() const
```

Возвращает результат sizeof с аргументами FNiagaraDIChaosDestruction_InstanceDataToPassToRT. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 778–778

```
778 Возвращает sizeof(FNiagaraDIChaosDestruction_InstanceDataToPassToRT)
```

<a id="sym-223867"></a>

## FNiagaraDataInterfaceProxyChaosDestruction::PostSimulate

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 780 · prototype

```
void FNiagaraDataInterfaceProxyChaosDestruction::PostSimulate(const FNDIGpuComputePostSimulateContext & Context)
```

[Разбор связанной реализации](symbols-0225.md#sym-224004)

<a id="sym-223868"></a>

## FNiagaraDataInterfaceProxyChaosDestruction::CreatePerInstanceData

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 782 · prototype

```
void FNiagaraDataInterfaceProxyChaosDestruction::CreatePerInstanceData(const FNiagaraSystemInstanceID & SystemInstance)
```

[Разбор связанной реализации](symbols-0225.md#sym-224001)

<a id="sym-223869"></a>

## FNiagaraDataInterfaceProxyChaosDestruction::DestroyInstanceData

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfaceChaosDestruction.h, строка 784 · prototype

```
void FNiagaraDataInterfaceProxyChaosDestruction::DestroyInstanceData(const FNiagaraSystemInstanceID & SystemInstance)
```

[Разбор связанной реализации](symbols-0225.md#sym-224002)

<a id="sym-223870"></a>

## FNDIPhysicsFieldData::Init

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfacePhysicsField.h, строка 28 · prototype

```
void FNDIPhysicsFieldData::Init(FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0225.md#sym-224057)

Комментарий исходника

```
Initialize the resource
```

<a id="sym-223871"></a>

## FNDIPhysicsFieldData::Update

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfacePhysicsField.h, строка 31 · prototype

```
void FNDIPhysicsFieldData::Update(FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0225.md#sym-224058)

Комментарий исходника

```
Update the commands
```

<a id="sym-223872"></a>

## FNDIPhysicsFieldData::Release

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfacePhysicsField.h, строка 34 · prototype

```
void FNDIPhysicsFieldData::Release()
```

[Разбор связанной реализации](symbols-0225.md#sym-224056)

Комментарий исходника

```
Release the buffers
```

<a id="sym-223873"></a>

## UNiagaraDataInterfacePhysicsField::UNiagaraDataInterfacePhysicsField

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfacePhysicsField.h, строка 55 · prototype

```
UE_API UNiagaraDataInterfacePhysicsField::UNiagaraDataInterfacePhysicsField()
```

[Разбор связанной реализации](symbols-0225.md#sym-224062)

<a id="sym-223874"></a>

## UNiagaraDataInterfacePhysicsField::PostInitProperties

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfacePhysicsField.h, строка 58 · prototype

```
UE_API void UNiagaraDataInterfacePhysicsField::PostInitProperties()
```

[Разбор связанной реализации](symbols-0225.md#sym-224069)

Комментарий исходника

```
UObject Interface
```

<a id="sym-223875"></a>

## UNiagaraDataInterfacePhysicsField::GetVMExternalFunction

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfacePhysicsField.h, строка 61 · prototype

```
UE_API void UNiagaraDataInterfacePhysicsField::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

[Разбор связанной реализации](symbols-0225.md#sym-224076)

Комментарий исходника

```
UNiagaraDataInterface Interface
```

<a id="sym-223876"></a>

## UNiagaraDataInterfacePhysicsField::CanExecuteOnTarget

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfacePhysicsField.h, строка 62 · function

```
bool UNiagaraDataInterfacePhysicsField::CanExecuteOnTarget(ENiagaraSimTarget Target) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 62–62

```
62 Возвращает true
```

<a id="sym-223877"></a>

## UNiagaraDataInterfacePhysicsField::ShouldCompile

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfacePhysicsField.h, строка 64 · function

```
bool UNiagaraDataInterfacePhysicsField::ShouldCompile(EShaderPlatform ShaderPlatform) const
```

AST · строки 64–65

```
64 Возвращает !IsMobilePlatform(ShaderPlatform) && IsFeatureLevelSupported(ShaderPlatform, ERHIFeatureLevel::SM5)
```

<a id="sym-223878"></a>

## UNiagaraDataInterfacePhysicsField::InitPerInstanceData

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfacePhysicsField.h, строка 67 · prototype

```
UE_API bool UNiagaraDataInterfacePhysicsField::InitPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0225.md#sym-224063)

<a id="sym-223879"></a>

## UNiagaraDataInterfacePhysicsField::DestroyPerInstanceData

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfacePhysicsField.h, строка 68 · prototype

```
UE_API void UNiagaraDataInterfacePhysicsField::DestroyPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0225.md#sym-224064)

<a id="sym-223880"></a>

## UNiagaraDataInterfacePhysicsField::PerInstanceTickPostSimulate

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfacePhysicsField.h, строка 69 · prototype

```
UE_API bool UNiagaraDataInterfacePhysicsField::PerInstanceTickPostSimulate(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0225.md#sym-224066)

<a id="sym-223881"></a>

## UNiagaraDataInterfacePhysicsField::PerInstanceDataSize

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfacePhysicsField.h, строка 70 · function

```
int32 UNiagaraDataInterfacePhysicsField::PerInstanceDataSize() const
```

Возвращает результат sizeof с аргументами FNDIPhysicsFieldData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–70

```
70 Возвращает sizeof(FNDIPhysicsFieldData)
```

<a id="sym-223882"></a>

## UNiagaraDataInterfacePhysicsField::Equals

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfacePhysicsField.h, строка 71 · prototype

```
UE_API bool UNiagaraDataInterfacePhysicsField::Equals(const UNiagaraDataInterface * Other) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224068)

<a id="sym-223883"></a>

## UNiagaraDataInterfacePhysicsField::HasPostSimulateTick

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfacePhysicsField.h, строка 72 · function

```
bool UNiagaraDataInterfacePhysicsField::HasPostSimulateTick() const
```

Возвращает результат IsUsedWithCPUScript без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–72

```
72 Возвращает IsUsedWithCPUScript()
```

<a id="sym-223884"></a>

## UNiagaraDataInterfacePhysicsField::AppendCompileHash

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfacePhysicsField.h, строка 76 · prototype

```
UE_API bool UNiagaraDataInterfacePhysicsField::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224084)

<a id="sym-223885"></a>

## UNiagaraDataInterfacePhysicsField::GetParameterDefinitionHLSL

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfacePhysicsField.h, строка 77 · prototype

```
UE_API void UNiagaraDataInterfacePhysicsField::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0225.md#sym-224085)

<a id="sym-223886"></a>

## UNiagaraDataInterfacePhysicsField::GetFunctionHLSL

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfacePhysicsField.h, строка 78 · prototype

```
UE_API bool UNiagaraDataInterfacePhysicsField::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0225.md#sym-224082)

<a id="sym-223887"></a>

## UNiagaraDataInterfacePhysicsField::UpgradeFunctionCall

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfacePhysicsField.h, строка 79 · prototype

```
UE_API bool UNiagaraDataInterfacePhysicsField::UpgradeFunctionCall(FNiagaraFunctionSignature & FunctionSignature)
```

[Разбор связанной реализации](symbols-0225.md#sym-224083)

<a id="sym-223888"></a>

## UNiagaraDataInterfacePhysicsField::BuildShaderParameters

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfacePhysicsField.h, строка 81 · prototype

```
UE_API void UNiagaraDataInterfacePhysicsField::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224086)

<a id="sym-223889"></a>

## UNiagaraDataInterfacePhysicsField::SetShaderParameters

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfacePhysicsField.h, строка 82 · prototype

```
UE_API void UNiagaraDataInterfacePhysicsField::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224087)

<a id="sym-223890"></a>

## UNiagaraDataInterfacePhysicsField::ProvidePerInstanceDataForRenderThread

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfacePhysicsField.h, строка 84 · prototype

```
UE_API void UNiagaraDataInterfacePhysicsField::ProvidePerInstanceDataForRenderThread(void * DataForRenderThread,void * PerInstanceData,const FNiagaraSystemInstanceID & SystemInstance)
```

[Разбор связанной реализации](symbols-0225.md#sym-224088)

<a id="sym-223891"></a>

## UNiagaraDataInterfacePhysicsField::SamplePhysicsVectorField

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfacePhysicsField.h, строка 87 · prototype

```
UE_API void UNiagaraDataInterfacePhysicsField::SamplePhysicsVectorField(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0225.md#sym-224079)

Комментарий исходника

```
Sample the vector field
```

<a id="sym-223892"></a>

## UNiagaraDataInterfacePhysicsField::SamplePhysicsScalarField

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfacePhysicsField.h, строка 90 · prototype

```
UE_API void UNiagaraDataInterfacePhysicsField::SamplePhysicsScalarField(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0225.md#sym-224081)

Комментарий исходника

```
Sample the scalar field
```

<a id="sym-223893"></a>

## UNiagaraDataInterfacePhysicsField::SamplePhysicsIntegerField

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfacePhysicsField.h, строка 93 · prototype

```
UE_API void UNiagaraDataInterfacePhysicsField::SamplePhysicsIntegerField(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0225.md#sym-224080)

Комментарий исходника

```
Sample the integer field
```

<a id="sym-223894"></a>

## UNiagaraDataInterfacePhysicsField::GetPhysicsFieldResolution

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfacePhysicsField.h, строка 96 · prototype

```
UE_API void UNiagaraDataInterfacePhysicsField::GetPhysicsFieldResolution(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0225.md#sym-224077)

Комментарий исходника

```
Get the field resolution
```

<a id="sym-223895"></a>

## UNiagaraDataInterfacePhysicsField::GetPhysicsFieldBounds

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfacePhysicsField.h, строка 99 · prototype

```
UE_API void UNiagaraDataInterfacePhysicsField::GetPhysicsFieldBounds(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0225.md#sym-224078)

Комментарий исходника

```
Get the field bounds
```

<a id="sym-223896"></a>

## UNiagaraDataInterfacePhysicsField::GetFunctionsInternal

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfacePhysicsField.h, строка 103 · prototype

```
UE_API void UNiagaraDataInterfacePhysicsField::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224070)

<a id="sym-223897"></a>

## UNiagaraDataInterfacePhysicsField::CopyToInternal

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfacePhysicsField.h, строка 107 · prototype

```
UE_API bool UNiagaraDataInterfacePhysicsField::CopyToInternal(UNiagaraDataInterface * Destination) const
```

[Разбор связанной реализации](symbols-0225.md#sym-224067)

Комментарий исходника

```
Copy one niagara DI to this
```

<a id="sym-223898"></a>

## FNDIPhysicsFieldProxy::PerInstanceDataPassedToRenderThreadSize

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfacePhysicsField.h, строка 114 · function

```
int32 FNDIPhysicsFieldProxy::PerInstanceDataPassedToRenderThreadSize() const
```

Возвращает результат sizeof с аргументами FNDIFieldRenderData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–114

```
114 Возвращает sizeof(FNDIFieldRenderData)
```

<a id="sym-223899"></a>

## FNDIPhysicsFieldProxy::ConsumePerInstanceDataFromGameThread

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfacePhysicsField.h, строка 117 · prototype

```
void FNDIPhysicsFieldProxy::ConsumePerInstanceDataFromGameThread(void * PerInstanceData,const FNiagaraSystemInstanceID & Instance)
```

[Разбор связанной реализации](symbols-0225.md#sym-224059)

Комментарий исходника

```
Get the data that will be passed to render
```

<a id="sym-223900"></a>

## FNDIPhysicsFieldProxy::InitializePerInstanceData

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfacePhysicsField.h, строка 120 · prototype

```
void FNDIPhysicsFieldProxy::InitializePerInstanceData(const FNiagaraSystemInstanceID & SystemInstance)
```

[Разбор связанной реализации](symbols-0225.md#sym-224060)

Комментарий исходника

```
Initialize the per instance data
```

<a id="sym-223901"></a>

## FNDIPhysicsFieldProxy::DestroyPerInstanceData

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Classes/NiagaraDataInterfacePhysicsField.h, строка 123 · prototype

```
void FNDIPhysicsFieldProxy::DestroyPerInstanceData(const FNiagaraSystemInstanceID & SystemInstance)
```

[Разбор связанной реализации](symbols-0225.md#sym-224061)

Комментарий исходника

```
Destroy the proxy data if necessary
```

<a id="sym-223902"></a>

## FChaosNiagaraModule::StartupModule

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/ChaosNiagara.cpp, строка 12 · function

```
void FChaosNiagaraModule::StartupModule()
```

AST · строки 12–18

```
16 Объявляет — FString PluginShaderDir = FPaths::Combine(IPluginManager::Get().FindPlugin(TEXT("ChaosNiagara"))->GetBaseDir(), TEXT("Shaders"));
17 Вызывает AddShaderSourceDirectoryMapping(TEXT("/Plugin/Experimental/ChaosNiagara"), PluginShaderDir)
```

<a id="sym-223903"></a>

## FChaosNiagaraModule::ShutdownModule

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/ChaosNiagara.cpp, строка 20 · function

```
void FChaosNiagaraModule::ShutdownModule()
```

AST · строки 20–24

```
21 Пустое тело функции.
```

<a id="sym-223904"></a>

## NDIChaosDestructionLocal::SHADER_PARAMETER_RDG_BUFFER_SRV

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 61 · prototype

```
FShaderParameters, NDIChaosDestructionLocal::SHADER_PARAMETER_RDG_BUFFER_SRV(Buffer<float3>,PositionBuffer)
```

[Одноимённые определения макроса](macros.md#macro-1780)

<a id="sym-223905"></a>

## NDIChaosDestructionLocal::CopyVectorArray

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 115 · function

```
TArray<FVector3f> NDIChaosDestructionLocal::CopyVectorArray(TArrayView<FVector> DoubleArray)
```

AST · строки 115–124

```
117 Объявляет — TArray<FVector3f> FloatArray;
118 Вызывает FloatArray.AddUninitialized(DoubleArray.Num())
119 Цикл — for ( int i=0; i < DoubleArray.Num(); ++i )
121   Записывает в FloatArray[i] значение FVector3f(DoubleArray[i])
123 Возвращает FloatArray
```

<a id="sym-223906"></a>

## NDIChaosDestructionLocal::CopyQuatArray

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 126 · function

```
TArray<FQuat4f> NDIChaosDestructionLocal::CopyQuatArray(TArrayView<FQuat> DoubleArray)
```

AST · строки 126–135

```
128 Объявляет — TArray<FQuat4f> FloatArray;
129 Вызывает FloatArray.AddUninitialized(DoubleArray.Num())
130 Цикл — for (int i = 0; i < DoubleArray.Num(); ++i)
132   Записывает в FloatArray[i] значение FQuat4f(DoubleArray[i])
134 Возвращает FloatArray
```

<a id="sym-223907"></a>

## NDIChaosDestructionLocal::QueueBufferUpload

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 138 · function

```
void NDIChaosDestructionLocal::QueueBufferUpload(const FNiagaraDataInterfaceSetShaderParametersContext & Context,FRDGBufferSRVRef & ParameterBinding,FRDGBufferSRVRef & ExistingSRV,TConstArrayView<T> ArrayData,const T & DefaultValue,const EPixelFormat PixelFormat,const TCHAR * BufferName)
```

AST · строки 138–165

```
141 Если (Context.IsResourceBound(&ParameterBinding) == false)
143   Завершает вызов без значения
147 Если (ExistingSRV == nullptr)
149   Если (ArrayData.Num() == 0)
151     Записывает в ArrayData значение MakeArrayView<const T>(&DefaultValue, 1)
154   Вызывает check(GPixelFormats[PixelFormat].BlockBytes == sizeof(T))
156   Объявляет — FRDGBuilder& GraphBuilder = Context.GetGraphBuilder();
157   Объявляет — FRDGBufferRef CreatedBuffer = GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateBufferDesc(sizeof(T), ArrayData.Num()), BufferName);
158   Вызывает GraphBuilder.QueueBufferUpload(CreatedBuffer, ArrayData.GetData(), ArrayData.GetTypeSize() * ArrayData.Num())
160   Записывает в ExistingSRV значение GraphBuilder.CreateSRV(CreatedBuffer, PixelFormat)
164 Записывает в ParameterBinding значение ExistingSRV
```

<a id="sym-223908"></a>

## NDIChaosDestructionLocal::QueueBufferUpload

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 168 · function

```
void NDIChaosDestructionLocal::QueueBufferUpload(const FNiagaraDataInterfaceSetShaderParametersContext & Context,FRDGBufferSRVRef & ParameterBinding,FRDGBufferSRVRef & ExistingSRV,TConstArrayView<FVector3f> ArrayData,const FVector3f & DefaultValue,const EPixelFormat PixelFormat,const TCHAR * BufferName)
```

AST · строки 168–199

```
171 Если (Context.IsResourceBound(&ParameterBinding) == false)
173   Завершает вызов без значения
177 Если (ExistingSRV == nullptr)
179   Если (ArrayData.Num() == 0)
181     Записывает в ArrayData значение MakeArrayView<const FVector3f>(&DefaultValue, 1)
184   Вызывает check(PixelFormat == PF_A32B32G32R32F)
186   Объявляет — FRDGBuilder& GraphBuilder = Context.GetGraphBuilder();
187   Объявляет — FRDGBufferRef CreatedBuffer = GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateBufferDesc(sizeof(FVector4f), ArrayData.Num()), BufferName);
188   Объявляет — FVector4f* BufferData = GraphBuilder.AllocPODArray<FVector4f>(ArrayData.Num());
189   Цикл — for (int i = 0; i < ArrayData.Num(); ++i)
191     Записывает в BufferData[i] значение FVector4f(ArrayData[i])
193   Вызывает GraphBuilder.QueueBufferUpload(CreatedBuffer, BufferData, sizeof(FVector4f) * ArrayData.Num(), ERDGInitialDataFlags::NoCopy)
194   Записывает в ExistingSRV значение GraphBuilder.CreateSRV(CreatedBuffer, PixelFormat)
198 Записывает в ParameterBinding значение ExistingSRV
```

<a id="sym-223909"></a>

## NDIChaosDestructionLocal::GetEmptyBuffer

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 201 · function

```
void NDIChaosDestructionLocal::GetEmptyBuffer(const FNiagaraDataInterfaceSetShaderParametersContext & Context,FRDGBufferSRVRef & ParameterBinding,const EPixelFormat PixelFormat)
```

AST · строки 201–207

```
203 Если (Context.IsResourceBound(&ParameterBinding) == true)
205   Записывает в ParameterBinding значение Context.GetComputeDispatchInterface().GetEmptyBufferSRV(Context.GetGraphBuilder(), PixelFormat)
```

<a id="sym-223910"></a>

## UNiagaraDataInterfaceChaosDestruction::UNiagaraDataInterfaceChaosDestruction

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 210 · function

```
UNiagaraDataInterfaceChaosDestruction::UNiagaraDataInterfaceChaosDestruction(FObjectInitializer const & ObjectInitializer)
```

AST · строки 210–286

```
211 Инициализирует — : Super(ObjectInitializer) , DataSourceType(EDataSourceTypeEnum::ChaosNiagara_DataSourceType_Collision) , DataProcessFrequency(10) , MaxNumberOfDataEntriesToSpawn(50) , DoSpawn(true) , SpawnMultiplierMinMax(FVector2D(1, 1)) , SpawnChance(1.f) , ImpulseToSpawnMinMax(FVector2D(-1.f, -1.f)) , SpeedToSpawnMinMax(FVector2D(-1.f, -1.f)) , MassToSpawnMinMax(FVector2D(-1.f, -1.f)) , ExtentMinToSpawnMinMax(FVector2D(-1.f, -1.f)) , ExtentMaxToSpawnMinMax(FVector2D(-1.f, -1.f)) , VolumeToSpawnMinMax(FVector2D(-1.f, -1.f)) , SolverTimeToSpawnMinMax(FVector2D(-1.f, -1.f)) , SurfaceTypeToSpawn(-1.f) , LocationFilteringMode(ELocationFilteringModeEnum::ChaosNiagara_LocationFilteringMode_Inclusive) , LocationXToSpawn(ELocationXToSpawnEnum::ChaosNiagara_LocationXToSpawn_None) , LocationXToSpawnMinMax(FVector2D(0.f, 0.f)) , LocationYToSpawn(ELocationYToSpawnEnum::ChaosNiagara_LocationYToSpawn_None) , LocationYToSpawnMinMax(FVector2D(0.f, 0.f)) , LocationZToSpawn(ELocationZToSpawnEnum::ChaosNiagara_LocationZToSpawn_None) , LocationZToSpawnMinMax(FVector2D(0.f, 0.f)) , TrailMinSpeedToSpawn(50.f) , DataSortingType(EDataSortTypeEnum::ChaosNiagara_DataSortType_NoSorting) , bGetExternalCollisionData(false) , DoSpatialHash(false) , SpatialHashVolumeMin(FVector(-100.f)) , SpatialHashVolumeMax(FVector(100.f)) , SpatialHashVolumeCellSize(FVector(10.f)) , MaxDataPerCell(1) , bApplyMaterialsFilter(false) , bGetExternalBreakingData(true) , bGetExternalTrailingData(false) , RandomPositionMagnitudeMinMax(FVector2D(0.f, 0.f)) , InheritedVelocityMultiplier(1.f) , RandomVelocityGenerationType(ERandomVelocityGenerationTypeEnum::ChaosNiagara_RandomVelocityGenerationType_RandomDistribution) , RandomVelocityMagnitudeMinMax(FVector2D(1.f, 2.f)) , SpreadAngleMax(30.f) , VelocityOffsetMin(FVector(ForceInitToZero)) , VelocityOffsetMax(FVector(ForceInitToZero)) , FinalVelocityMagnitudeMinMax(FVector2D(-1.f, -1.f)) , MaxLatency(1.f) , DebugType(EDebugTypeEnum::ChaosNiagara_DebugType_NoDebug) , LastSpawnedPointID(-1) , LastSpawnTime(-1.f) , SolverTime(0.f) , TimeStampOfLastProcessedData(-1.f) , ShouldSpawn(true)
262 Вызывает ColorArray.Add({ 1.0, 1.0, 1.0 })
263 Вызывает ColorArray.Add({ 1.0, 0.0, 0.0 })
264 Вызывает ColorArray.Add({ 0.0, 1.0, 0.0 })
265 Вызывает ColorArray.Add({ 0.0, 0.0, 1.0 })
266 Вызывает ColorArray.Add({ 1.0, 1.0, 0.0 })
267 Вызывает ColorArray.Add({ 0.0, 1.0, 1.0 })
268 Вызывает ColorArray.Add({ 1.0, 0.0, 1.0 })
269 Вызывает ColorArray.Add({ 0.75, 0.75, 0.75 })
270 Вызывает ColorArray.Add({ 0.5, 0.5, 0.5 })
271 Вызывает ColorArray.Add({ 0.5, 0.0, 0.0 })
272 Вызывает ColorArray.Add({ 0.5, 0.5, 0.0 })
273 Вызывает ColorArray.Add({ 0.0, 0.5, 0.0 })
274 Вызывает ColorArray.Add({ 0.5, 0.0, 0.5 })
275 Вызывает ColorArray.Add({ 0.0, 0.5, 0.5 })
276 Вызывает ColorArray.Add({ 0.0, 0.0, 0.5 })
277 Вызывает ColorArray.Add({ 1.0, 165.0 / 255.0, 0.5 })
278 Вызывает ColorArray.Add({ 1.0, 215.0 / 255.0, 0.5 })
279 Вызывает ColorArray.Add({ 154.0 / 255.0, 205.0 / 255.0, 50.0 / 255.0 })
280 Вызывает ColorArray.Add({ 127.0 / 255.0, 255.0 / 255.0, 212.0 / 255.0 })
282 Вызывает Solvers.Reset()
284 Вызывает Proxy.Reset(new FNiagaraDataInterfaceProxyChaosDestruction())
285 Вызывает MarkRenderDataDirty()
```

<a id="sym-223911"></a>

## UNiagaraDataInterfaceChaosDestruction::PostInitProperties

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 288 · function

```
void UNiagaraDataInterfaceChaosDestruction::PostInitProperties()
```

AST · строки 288–310

```
290 Вызывает Super::PostInitProperties()
292 Если (HasAnyFlags(RF_ClassDefaultObject))
294   Объявляет — ENiagaraTypeRegistryFlags DIFlags = ENiagaraTypeRegistryFlags::AllowAnyVariable | ENiagaraTypeRegistryFlags::AllowParameter;
297   Вызывает FNiagaraTypeRegistry::Register(FNiagaraTypeDefinition(GetClass()), DIFlags)
299   Объявляет — ENiagaraTypeRegistryFlags EventFlags = ENiagaraTypeRegistryFlags::AllowAnyVariable | ENiagaraTypeRegistryFlags::AllowParameter | ENiagaraTypeRegistryFlags::AllowPayload;
303   Вызывает FNiagaraTypeRegistry::Register(FChaosDestructionEvent::StaticStruct(), EventFlags)
306 Записывает в LastSpawnedPointID значение -1
307 Записывает в LastSpawnTime значение -1.f
308 Записывает в TimeStampOfLastProcessedData значение -1.f
309 Вызывает MarkRenderDataDirty()
```

<a id="sym-223912"></a>

## UNiagaraDataInterfaceChaosDestruction::PostLoad

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 312 · function

```
void UNiagaraDataInterfaceChaosDestruction::PostLoad()
```

AST · строки 312–321

```
314 Вызывает Super::PostLoad()
316 Записывает в LastSpawnedPointID значение -1
317 Записывает в LastSpawnTime значение -1.f
318 Записывает в TimeStampOfLastProcessedData значение -1.f
320 Вызывает MarkRenderDataDirty()
```

<a id="sym-223913"></a>

## UNiagaraDataInterfaceChaosDestruction::BeginDestroy

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 323 · function

```
void UNiagaraDataInterfaceChaosDestruction::BeginDestroy()
```

AST · строки 323–339

```
325 Вызывает Super::BeginDestroy()
327 Перебор — for (FSolverData& SolverData : Solvers)
329   Объявляет — Chaos::FEventManager* EventManager = SolverData.Solver->GetEventManager();
330   Если (EventManager)
332     Вызывает EventManager->UnregisterHandler(Chaos::EEventType::Collision, this)
333     Вызывает EventManager->UnregisterHandler(Chaos::EEventType::Breaking, this)
334     Вызывает EventManager->UnregisterHandler(Chaos::EEventType::Trailing, this)
338 Вызывает Solvers.Reset()
```

<a id="sym-223914"></a>

## UNiagaraDataInterfaceChaosDestruction::PostEditChangeProperty

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 343 · function

```
void UNiagaraDataInterfaceChaosDestruction::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 343–423

```
345 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
347 Если (PropertyChangedEvent.Property)
349   Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UNiagaraDataInterfaceChaosDestruction, ChaosSolverActorSet))
351     Вызывает Modify()
352     Если (ChaosSolverActorSet.Num())
354       Записывает в LastSpawnedPointID значение -1
355       Записывает в LastSpawnTime значение -1.f
356       Записывает в TimeStampOfLastProcessedData значение -1.f
359   Иначе
359     Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UNiagaraDataInterfaceChaosDestruction, ChaosBreakingMaterialSet))
361       Вызывает Modify()
362       Если (ChaosBreakingMaterialSet.Num())
368     Иначе
368       Если (PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UNiagaraDataInterfaceChaosDestruction, DataProcessFrequency))
370         Записывает в DataProcessFrequency значение FMath::Max(1, DataProcessFrequency)
372       Иначе
372         Если (PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UNiagaraDataInterfaceChaosDestruction, MaxNumberOfDataEntriesToSpawn))
374           Записывает в MaxNumberOfDataEntriesToSpawn значение FMath::Max(0, MaxNumberOfDataEntriesToSpawn)
376         Иначе
376           Если (PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UNiagaraDataInterfaceChaosDestruction, SpawnMultiplierMinMax))
378             Если (PropertyChangedEvent.Property->GetFName() == FName("X"))
380               Записывает в SpawnMultiplierMinMax.X значение FMath::Max(0.f, SpawnMultiplierMinMax.X)
382             Иначе
382               Если (PropertyChangedEvent.Property->GetFName() == FName("Y"))
384                 Записывает в SpawnMultiplierMinMax.Y значение FMath::Max(0.f, SpawnMultiplierMinMax.Y)
387           Иначе
387             Если (PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UNiagaraDataInterfaceChaosDestruction, SpawnChance))
389               Записывает в SpawnChance значение FMath::Clamp(SpawnChance, 0.f, 1.f)
391             Иначе
391               Если (PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UNiagaraDataInterfaceChaosDestruction, SpatialHashVolumeCellSize))
393                 Записывает в SpatialHashVolumeCellSize.X значение FMath::Max<FVector::FReal>(1.0, SpatialHashVolumeCellSize.X)
394                 Записывает в SpatialHashVolumeCellSize.Y значение FMath::Max<FVector::FReal>(1.0, SpatialHashVolumeCellSize.Y)
395                 Записывает в SpatialHashVolumeCellSize.Z значение FMath::Max<FVector::FReal>(1.0, SpatialHashVolumeCellSize.Z)
397               Иначе
397                 Если (PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UNiagaraDataInterfaceChaosDestruction, MaxDataPerCell))
399                   Записывает в MaxDataPerCell значение FMath::Max(0, MaxDataPerCell)
401                 Иначе
401                   Если (PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UNiagaraDataInterfaceChaosDestruction, RandomVelocityMagnitudeMinMax))
403                     Если (PropertyChangedEvent.Property->GetFName() == FName("X"))
405                       Записывает в RandomVelocityMagnitudeMinMax.X значение FMath::Max(0.f, RandomVelocityMagnitudeMinMax.X)
407                     Иначе
407                       Если (PropertyChangedEvent.Property->GetFName() == FName("Y"))
409                         Записывает в RandomVelocityMagnitudeMinMax.Y значение FMath::Max(0.f, RandomVelocityMagnitudeMinMax.Y)
412                   Иначе
412                     Если (PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UNiagaraDataInterfaceChaosDestruction, SpreadAngleMax))
414                       Записывает в SpreadAngleMax значение FMath::Clamp(SpreadAngleMax, 0.f, 90.f)
416                     Иначе
416                       Если (PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UNiagaraDataInterfaceChaosDestruction, MaxLatency))
418                         Записывает в MaxLatency значение FMath::Max(0.f, MaxLatency)
422 Вызывает MarkRenderDataDirty()
```

<a id="sym-223915"></a>

## UNiagaraDataInterfaceChaosDestruction::CopyToInternal

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 427 · function

```
bool UNiagaraDataInterfaceChaosDestruction::CopyToInternal(UNiagaraDataInterface * Destination) const
```

AST · строки 427–490

```
429 Если (!Super::CopyToInternal(Destination))
431   Возвращает false
434 Если (UNiagaraDataInterfaceChaosDestruction* DestinationChaosDestruction = CastChecked<UNiagaraDataInterfaceChaosDestruction>(Destination))
436   Записывает в DestinationChaosDestruction->ChaosSolverActorSet значение ChaosSolverActorSet
437   Записывает в DestinationChaosDestruction->DataSourceType значение DataSourceType
438   Записывает в DestinationChaosDestruction->DataProcessFrequency значение DataProcessFrequency
439   Записывает в DestinationChaosDestruction->MaxNumberOfDataEntriesToSpawn значение MaxNumberOfDataEntriesToSpawn
440   Записывает в DestinationChaosDestruction->DoSpawn значение DoSpawn
441   Записывает в DestinationChaosDestruction->ShouldSpawn значение ShouldSpawn
442   Записывает в DestinationChaosDestruction->SpawnMultiplierMinMax значение SpawnMultiplierMinMax
443   Записывает в DestinationChaosDestruction->SpawnChance значение SpawnChance
444   Записывает в DestinationChaosDestruction->ImpulseToSpawnMinMax значение ImpulseToSpawnMinMax
445   Записывает в DestinationChaosDestruction->SpeedToSpawnMinMax значение SpeedToSpawnMinMax
446   Записывает в DestinationChaosDestruction->MassToSpawnMinMax значение MassToSpawnMinMax
447   Записывает в DestinationChaosDestruction->ExtentMinToSpawnMinMax значение ExtentMinToSpawnMinMax
448   Записывает в DestinationChaosDestruction->ExtentMaxToSpawnMinMax значение ExtentMaxToSpawnMinMax
449   Записывает в DestinationChaosDestruction->VolumeToSpawnMinMax значение VolumeToSpawnMinMax
450   Записывает в DestinationChaosDestruction->SolverTimeToSpawnMinMax значение SolverTimeToSpawnMinMax
451   Записывает в DestinationChaosDestruction->SurfaceTypeToSpawn значение SurfaceTypeToSpawn
452   Записывает в DestinationChaosDestruction->LocationFilteringMode значение LocationFilteringMode
453   Записывает в DestinationChaosDestruction->LocationXToSpawn значение LocationXToSpawn
454   Записывает в DestinationChaosDestruction->LocationXToSpawnMinMax значение LocationXToSpawnMinMax
455   Записывает в DestinationChaosDestruction->LocationYToSpawn значение LocationYToSpawn
456   Записывает в DestinationChaosDestruction->LocationYToSpawnMinMax значение LocationYToSpawnMinMax
457   Записывает в DestinationChaosDestruction->LocationZToSpawn значение LocationZToSpawn
458   Записывает в DestinationChaosDestruction->LocationZToSpawnMinMax значение LocationZToSpawnMinMax
459   Записывает в DestinationChaosDestruction->DataSortingType значение DataSortingType
460   Записывает в DestinationChaosDestruction->DoSpatialHash значение DoSpatialHash
461   Записывает в DestinationChaosDestruction->bGetExternalCollisionData значение bGetExternalCollisionData
462   Записывает в DestinationChaosDestruction->bGetExternalBreakingData значение bGetExternalBreakingData
463   Записывает в DestinationChaosDestruction->bGetExternalTrailingData значение bGetExternalTrailingData
464   Записывает в DestinationChaosDestruction->SpatialHashVolumeMin значение SpatialHashVolumeMin
465   Записывает в DestinationChaosDestruction->SpatialHashVolumeMax значение SpatialHashVolumeMax
466   Записывает в DestinationChaosDestruction->SpatialHashVolumeCellSize значение SpatialHashVolumeCellSize
467   Записывает в DestinationChaosDestruction->MaxDataPerCell значение MaxDataPerCell
468   Записывает в DestinationChaosDestruction->bApplyMaterialsFilter значение bApplyMaterialsFilter
469   Записывает в DestinationChaosDestruction->ChaosBreakingMaterialSet значение ChaosBreakingMaterialSet
470   Записывает в DestinationChaosDestruction->RandomPositionMagnitudeMinMax значение RandomPositionMagnitudeMinMax
471   Записывает в DestinationChaosDestruction->InheritedVelocityMultiplier значение InheritedVelocityMultiplier
472   Записывает в DestinationChaosDestruction->RandomVelocityGenerationType значение RandomVelocityGenerationType
473   Записывает в DestinationChaosDestruction->RandomVelocityMagnitudeMinMax значение RandomVelocityMagnitudeMinMax
474   Записывает в DestinationChaosDestruction->SpreadAngleMax значение SpreadAngleMax
475   Записывает в DestinationChaosDestruction->VelocityOffsetMin значение VelocityOffsetMin
476   Записывает в DestinationChaosDestruction->VelocityOffsetMax значение VelocityOffsetMax
477   Записывает в DestinationChaosDestruction->FinalVelocityMagnitudeMinMax значение FinalVelocityMagnitudeMinMax
478   Записывает в DestinationChaosDestruction->MaxLatency значение MaxLatency
479   Записывает в DestinationChaosDestruction->DebugType значение DebugType
480   Записывает в DestinationChaosDestruction->LastSpawnedPointID значение LastSpawnedPointID
481   Записывает в DestinationChaosDestruction->LastSpawnTime значение LastSpawnTime
482   Записывает в DestinationChaosDestruction->TimeStampOfLastProcessedData значение TimeStampOfLastProcessedData
483   Записывает в DestinationChaosDestruction->SolverTime значение SolverTime
484   Вызывает DestinationChaosDestruction->MarkRenderDataDirty()
486   Возвращает true
489 Возвращает false
```

<a id="sym-223916"></a>

## UNiagaraDataInterfaceChaosDestruction::Equals

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 492 · function

```
bool UNiagaraDataInterfaceChaosDestruction::Equals(const UNiagaraDataInterface * Other) const
```

AST · строки 492–570

```
494 Если (!Super::Equals(Other))
496   Возвращает false
499 Объявляет — const UNiagaraDataInterfaceChaosDestruction* OtherChaosDestruction = Cast<const UNiagaraDataInterfaceChaosDestruction>(Other);
500 Если (OtherChaosDestruction == nullptr)
502   Возвращает false
505 Если (OtherChaosDestruction->ChaosSolverActorSet.Num() != ChaosSolverActorSet.Num())
507   Возвращает false
511 Объявляет — TArray<AChaosSolverActor*> SolverActors = ChaosSolverActorSet.Array();
512 Объявляет — TArray<AChaosSolverActor*> OtherSolverActors = OtherChaosDestruction->ChaosSolverActorSet.Array();
514 Объявляет — bool bResult = true;
515 Цикл — for (int32 Idx = 0; Idx < SolverActors.Num(); ++Idx)
517   Объявляет — AChaosSolverActor* ThisActor = SolverActors[Idx];
518   Объявляет — AChaosSolverActor* OtherActor = OtherSolverActors[Idx];
520   Если (ThisActor && OtherActor)
522     Записывает в bResult значение bResult && ThisActor->GetName().Equals(OtherActor->GetName())
526 Возвращает bResult && OtherChaosDestruction->DoSpawn == DoSpawn && OtherChaosDestruction->ShouldSpawn == ShouldSpawn && OtherChaosDestruction->DataSourceType == DataSourceType && OtherChaosDestruction->DataProcessFrequency == DataProcessFrequency && OtherChaosDestruction->MaxNumberOfDataEntriesToSpawn == MaxNumberOfDataEntriesToSpawn && OtherChaosDestruction->SpawnMultiplierMinMax == SpawnMultiplierMinMax && OtherChaosDestruction->SpawnChance == SpawnChance && OtherChaosDestruction->ImpulseToSpawnMinMax == ImpulseToSpawnMinMax && OtherChaosDestruction->SpeedToSpawnMinMax == SpeedToSpawnMinMax && OtherChaosDestruction->MassToSpawnMinMax == MassToSpawnMinMax && OtherChaosDestruction->ExtentMinToSpawnMinMax == ExtentMinToSpawnMinMax && OtherChaosDestruction->ExtentMaxToSpawnMinMax == ExtentMaxToSpawnMinMax && OtherChaosDestruction->VolumeToSpawnMinMax == VolumeToSpawnMinMax && OtherChaosDestruction->SolverTimeToSpawnMinMax == SolverTimeToSpawnMinMax && OtherChaosDestruction->SurfaceTypeToSpawn == SurfaceTypeToSpawn && OtherChaosDestruction->LocationFilteringMode == LocationFilteringMode && OtherChaosDestruction->LocationXToSpawn == LocationXToSpawn && OtherChaosDestruction->LocationXToSpawnMinMax == LocationXToSpawnMinMax && OtherChaosDestruction->LocationYToSpawn == LocationYToSpawn && OtherChaosDestruction->LocationYToSpawnMinMax == LocationYToSpawnMinMax && OtherChaosDestruction->LocationZToSpawn == LocationZToSpawn && OtherChaosDestruction->LocationZToSpawnMinMax == LocationZToSpawnMinMax && OtherChaosDestruction->DataSortingType == DataSortingType && OtherChaosDestruction->DoSpatialHash == DoSpatialHash && OtherChaosDestruction->bGetExternalCollisionData == bGetExternalCollisionData && OtherChaosDestruction->bGetExternalBreakingData == bGetExternalBreakingData && OtherChaosDestruction->bGetExternalTrailingData == bGetExternalTrailingData && OtherChaosDestruction->SpatialHashVolumeMin == SpatialHashVolumeMin && OtherChaosDestruction->SpatialHashVolumeMax == SpatialHashVolumeMax && OtherChaosDestruction->SpatialHashVolumeCellSize == SpatialHashVolumeCellSize && OtherChaosDestruction->MaxDataPerCell == MaxDataPerCell && OtherChaosDestruction->bApplyMaterialsFilter == bApplyMaterialsFilter //&& OtherChaosDestruction->ChaosBreakingMaterialSet == ChaosBreakingMaterialSet // Error C2678 binary '==': no operator found which takes a left - hand operand of type 'const TSet<UPhysicalMaterial *,DefaultKeyFuncs<InElementType,false>,FDefaultSetAllocator>' (or there is no acceptable conversion) ChaosOdin Z : \Epic\Morten.Vassvik_DESKTOP - Dev - Destruction\Engine\Plugins\Experimental\ChaosNiagara\Source\ChaosNiagara\Private\NiagaraDataInterfaceChaosDestruction.cpp 369 && OtherChaosDestruction->RandomPositionMagnitudeMinMax == RandomPositionMagnitudeMinMax && OtherChaosDestruction->InheritedVelocityMultiplier == InheritedVelocityMultiplier && OtherChaosDestruction->RandomVelocityGenerationType == RandomVelocityGenerationType && OtherChaosDestruction->RandomVelocityMagnitudeMinMax == RandomVelocityMagnitudeMinMax && OtherChaosDestruction->SpreadAngleMax == SpreadAngleMax && OtherChaosDestruction->VelocityOffsetMin == VelocityOffsetMin && OtherChaosDestruction->VelocityOffsetMax == VelocityOffsetMax && OtherChaosDestruction->FinalVelocityMagnitudeMinMax == FinalVelocityMagnitudeMinMax && OtherChaosDestruction->MaxLatency == MaxLatency && OtherChaosDestruction->DebugType == DebugType
```

<a id="sym-223917"></a>

## UNiagaraDataInterfaceChaosDestruction::PerInstanceDataSize

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 572 · function

```
int32 UNiagaraDataInterfaceChaosDestruction::PerInstanceDataSize() const
```

Возвращает результат sizeof с аргументами FNDIChaosDestruction_InstanceData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 572–575

```
574 Возвращает sizeof(FNDIChaosDestruction_InstanceData)
```

<a id="sym-223918"></a>

## UNiagaraDataInterfaceChaosDestruction::RegisterWithSolverEventManager

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 577 · function

```
void UNiagaraDataInterfaceChaosDestruction::RegisterWithSolverEventManager(Chaos::FPhysicsSolver * Solver)
```

AST · строки 577–600

```
579 Объявляет — Chaos::FEventManager* EventManager = Solver->GetEventManager();
580 Если (EventManager)
582   Выбор ветви — switch (DataSourceType)
584     Ветка EDataSourceTypeEnum::ChaosNiagara_DataSourceType_Collision
585       Вызывает Solver->SetGenerateCollisionData(true)
586       Вызывает EventManager->RegisterHandler<Chaos::FCollisionEventData>(Chaos::EEventType::Collision, this, &UNiagaraDataInterfaceChaosDestruction::HandleCollisionEvents)
587       Выходит из ближайшего цикла или switch — break;
588     Ветка EDataSourceTypeEnum::ChaosNiagara_DataSourceType_Breaking
589       Вызывает Solver->SetGenerateBreakingData(true)
590       Вызывает EventManager->RegisterHandler<Chaos::FBreakingEventData>(Chaos::EEventType::Breaking, this, &UNiagaraDataInterfaceChaosDestruction::HandleBreakingEvents)
591       Выходит из ближайшего цикла или switch — break;
592     Ветка EDataSourceTypeEnum::ChaosNiagara_DataSourceType_Trailing
593       Вызывает Solver->SetGenerateBreakingData(true)
594       Вызывает EventManager->RegisterHandler<Chaos::FBreakingEventData>(Chaos::EEventType::Breaking, this, &UNiagaraDataInterfaceChaosDestruction::HandleBreakingEvents)
595       Вызывает Solver->SetGenerateTrailingData(true)
596       Вызывает EventManager->RegisterHandler<Chaos::FTrailingEventData>(Chaos::EEventType::Trailing, this, &UNiagaraDataInterfaceChaosDestruction::HandleTrailingEvents)
597       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-223919"></a>

## UNiagaraDataInterfaceChaosDestruction::InitPerInstanceData

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 603 · function

```
bool UNiagaraDataInterfaceChaosDestruction::InitPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

AST · строки 603–666

```
605 Объявляет — FNDIChaosDestruction_InstanceData* InstData = new (PerInstanceData) FNDIChaosDestruction_InstanceData();
607 Записывает в LastSpawnedPointID значение -1
608 Записывает в LastSpawnTime значение -1.0f
609 Записывает в TimeStampOfLastProcessedData значение -1.f
611 Объявляет — UWorld* CurrentWorld = GetWorld();
612 Если (CurrentWorld && CurrentWorld->IsGameWorld())
615   Если (ChaosSolverActorSet.Num() == 0)
617     Если (SystemInstance)
619       Если (UWorld* World = SystemInstance->GetWorld())
621         Объявляет — int32 NewIdx = Solvers.Add(FSolverData());
623         Объявляет — FSolverData& SolverData = Solvers[NewIdx];
624         Записывает в SolverData.PhysScene значение World->GetPhysicsScene()
625         Записывает в SolverData.Solver значение SolverData.PhysScene->GetSolver()
627         Вызывает RegisterWithSolverEventManager(SolverData.Solver)
634   Перебор — for(AChaosSolverActor* SolverActor : ChaosSolverActorSet)
636     Если (SolverActor)
638       Если (Chaos::FPhysicsSolver* Solver = SolverActor->GetSolver())
640         Объявляет — int32 NewIdx = Solvers.Add(FSolverData());
642         Объявляет — FSolverData& SolverData = Solvers[NewIdx];
643         Записывает в SolverData.PhysScene значение SolverActor->GetPhysicsScene().Get()
644         Записывает в SolverData.Solver значение Solver
646         Вызывает RegisterWithSolverEventManager(Solver)
653 Вызывает ResetInstData(InstData)
655 Если (SystemInstance)
657   Объявляет — FNiagaraDataInterfaceProxyChaosDestruction* ThisProxy = GetProxyAs<FNiagaraDataInterfaceProxyChaosDestruction>();
658   Вызывает ENQUEUE_RENDER_COMMAND(FNiagaraChaosDestructionDICreateRTInstance)( [ThisProxy, InstanceID = SystemInstance->GetId()](FRHICommandList& CmdList) { ThisProxy->CreatePerInstanceData(InstanceID); } )
665 Возвращает true
```

<a id="sym-223920"></a>

## UNiagaraDataInterfaceChaosDestruction::InitPerInstanceData::__anonfb86394e0102

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 660 · function

```
UNiagaraDataInterfaceChaosDestruction::InitPerInstanceData::__anonfb86394e0102(FRHICommandList& CmdList)
```

Лямбда AST · строки 660–662

```
659 Захват лямбды — [ThisProxy, InstanceID = SystemInstance->GetId()]
661 Вызывает ThisProxy->CreatePerInstanceData(InstanceID)
```

<a id="sym-223921"></a>

## UNiagaraDataInterfaceChaosDestruction::DestroyPerInstanceData

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 668 · function

```
void UNiagaraDataInterfaceChaosDestruction::DestroyPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

AST · строки 668–685

```
670 Объявляет — FNDIChaosDestruction_InstanceData* InstData = (FNDIChaosDestruction_InstanceData*)PerInstanceData;
671 Вызывает InstData->~FNDIChaosDestruction_InstanceData()
673 Вызывает check(SystemInstance)
674 Вызывает check(Proxy)
675 Если (SystemInstance)
677   Объявляет — FNiagaraDataInterfaceProxyChaosDestruction* ThisProxy = GetProxyAs<FNiagaraDataInterfaceProxyChaosDestruction>();
678   Вызывает ENQUEUE_RENDER_COMMAND(FNiagaraDIChaosDestructionDestroyInstanceData) ( [ThisProxy, InstanceID = SystemInstance->GetId()](FRHICommandListImmediate& CmdList) { ThisProxy->DestroyInstanceData(InstanceID); } )
```

<a id="sym-223922"></a>

## UNiagaraDataInterfaceChaosDestruction::DestroyPerInstanceData::__anonfb86394e0202

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 680 · function

```
UNiagaraDataInterfaceChaosDestruction::DestroyPerInstanceData::__anonfb86394e0202(FRHICommandListImmediate& CmdList)
```

Лямбда AST · строки 680–682

```
679 Захват лямбды — [ThisProxy, InstanceID = SystemInstance->GetId()]
681 Вызывает ThisProxy->DestroyInstanceData(InstanceID)
```

<a id="sym-223923"></a>

## GetMeshExtData

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 688 · function

```
void GetMeshExtData(FSolverData SolverData,const int32 ParticleIndex,const TArray<PhysicsProxyWrapper> & PhysicsProxyReverseMapping,const TArray<int32> & ParticleIndexReverseMapping,float & BoundingboxVolume,float & BoundingboxExtentMin,float & BoundingboxExtentMax,FBox & BoundingBox,int32 & SurfaceType,Chaos::TRigidTransform<float,3> & Transform,UPhysicalMaterial * & PhysicalMaterial)
```

AST · строки 688–770

```
700 Записывает в PhysicalMaterial значение nullptr
701 Если (ParticleIndex < 0)
703   Записывает в BoundingboxVolume значение 1000000.f
704   Записывает в BoundingboxExtentMin значение 100.f
705   Записывает в BoundingboxExtentMax значение 100.f
706   Записывает в SurfaceType значение 0
708 Иначе
708   Если (PhysicsProxyReverseMapping[ParticleIndex].Type == EPhysicsProxyType::GeometryCollectionType)
711     Вызывает ensure(IsInGameThread())
712     Если (IPhysicsProxyBase* PhysicsProxy = PhysicsProxyReverseMapping[ParticleIndex].PhysicsProxy)
714       Если (UGeometryCollectionComponent* GeometryCollectionComponent = SolverData.PhysScene->GetOwningComponent<UGeometryCollectionComponent>(PhysicsProxy))
716         Если (const UGeometryCollection* GeometryCollection = GeometryCollectionComponent->GetRestCollection())
718           Если (const TSharedPtr<FGeometryCollection, ESPMode::ThreadSafe> GeometryCollectionObject = GeometryCollection->GetGeometryCollection())
721             Если (!ensure(0 <= ParticleIndex && ParticleIndex < ParticleIndexReverseMapping.Num()))
723               Завершает вызов без значения
725             Объявляет — int32 TransformIndex = ParticleIndexReverseMapping[ParticleIndex];
729             Объявляет — int32 GeometryGroupIndex = GeometryCollectionObject->TransformToGeometryIndex[TransformIndex];
732             Если (!ensure(0 <= GeometryGroupIndex && GeometryGroupIndex < GeometryCollectionObject->BoundingBox.Num()))
734               Завершает вызов без значения
736             Записывает в BoundingBox значение GeometryCollectionObject->BoundingBox[GeometryGroupIndex]
738             Объявляет — FVector Extents = BoundingBox.GetSize();
739             Записывает в BoundingboxExtentMin значение FMath::Min3(Extents[0], Extents[1], Extents[2])
740             Записывает в BoundingboxExtentMax значение FMath::Max3(Extents[0], Extents[1], Extents[2])
741             Записывает в BoundingboxVolume значение BoundingBox.GetVolume()
744             Объявляет — int32 FaceStartIndex = GeometryCollectionObject->FaceStart[GeometryGroupIndex];
745             Объявляет — int32 MaterialID = GeometryCollectionObject->MaterialID[FaceStartIndex];
747             Объявляет — UMaterialInterface* Material = GeometryCollectionComponent->GetMaterial(MaterialID);
748             Вызывает ensure(Material)
749             Если (Material)
751               Записывает в PhysicalMaterial значение Material->GetPhysicalMaterial()
752               Вызывает ensure(PhysicalMaterial)
753               Если (PhysicalMaterial)
755                 Записывает в SurfaceType значение PhysicalMaterial->SurfaceType
760         Если (const FGeometryCollectionPhysicsProxy* GeomCollectionPhysicsProxy = GeometryCollectionComponent->GetPhysicsProxy())
762           Если (const FGeometryCollectionResults* PhysResult = GeomCollectionPhysicsProxy->GetConsumerResultsGT())
764             Записывает в Transform значение PhysResult->ParticleToWorldTransforms[ParticleIndex - PhysResult->BaseIndex]
```

<a id="sym-223924"></a>

## GetMesPhysicalData

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 772 · function

```
void GetMesPhysicalData(FSolverData SolverData,const int32 ParticleIndex,const TArray<PhysicsProxyWrapper> & PhysicsProxyReverseMapping,const TArray<int32> & ParticleIndexReverseMapping,FLinearColor & Color,float & Friction,float & Restitution,float & Density)
```

AST · строки 772–863

```
781 Объявляет — static FMaterialParameterInfo ChaosDestructionColorName[3] = { FMaterialParameterInfo(FName("ChaosDestructionColor1")), FMaterialParameterInfo(FName("ChaosDestructionColor2")), FMaterialParameterInfo(FName("ChaosDestructionColor3")), };
787 Если (ParticleIndex < 0)
789   Записывает в Friction значение 0.7f
790   Записывает в Restitution значение 0.3f
791   Записывает в Density значение 1.0f
793 Иначе
793   Если (PhysicsProxyReverseMapping[ParticleIndex].Type == EPhysicsProxyType::GeometryCollectionType)
796     Вызывает ensure(IsInGameThread())
798     Если (IPhysicsProxyBase* PhysicsProxy = PhysicsProxyReverseMapping[ParticleIndex].PhysicsProxy)
800       Если (UGeometryCollectionComponent* GeometryCollectionComponent = SolverData.PhysScene->GetOwningComponent<UGeometryCollectionComponent>(PhysicsProxy))
802         Если (const UGeometryCollection* GeometryCollection = GeometryCollectionComponent->GetRestCollection())
804           Если (const TSharedPtr<FGeometryCollection, ESPMode::ThreadSafe> GeometryCollectionObject = GeometryCollection->GetGeometryCollection())
807             Если (!ensure(0 <= ParticleIndex && ParticleIndex < ParticleIndexReverseMapping.Num()))
809               Завершает вызов без значения
811             Объявляет — int32 TransformIndex = ParticleIndexReverseMapping[ParticleIndex];
815             Если (!ensure(0 <= TransformIndex && TransformIndex < GeometryCollectionObject->TransformToGeometryIndex.Num()))
817               Завершает вызов без значения
819             Объявляет — int32 GeometryGroupIndex = GeometryCollectionObject->TransformToGeometryIndex[TransformIndex];
823             Если (!ensure(0 <= GeometryGroupIndex && GeometryGroupIndex < GeometryCollectionObject->BoundingBox.Num()))
825               Завершает вызов без значения
827             Объявляет — FBox BoundingBox = GeometryCollectionObject->BoundingBox[GeometryGroupIndex];
830             Объявляет — int32 FaceStartIndex = GeometryCollectionObject->FaceStart[GeometryGroupIndex];
831             Объявляет — int32 MaterialID = GeometryCollectionObject->MaterialID[FaceStartIndex];
833             Записывает в MaterialID значение 0
835             Объявляет — UMaterialInterface* Material = GeometryCollectionComponent->GetMaterial(MaterialID);
836             Вызывает ensure(Material)
837             Если (Material)
839               Объявляет — int RandVal = FMath::RandRange(0, sizeof(ChaosDestructionColorName) / sizeof(FMaterialParameterInfo) - 1);
841               Объявляет — FLinearColor ChaosDestructionColor;
842               Если (Material->GetVectorParameterValue(ChaosDestructionColorName[RandVal], ChaosDestructionColor))
844                 Записывает в Color значение ChaosDestructionColor
847               Объявляет — UPhysicalMaterial* PhysicalMaterial = Material->GetPhysicalMaterial();
848               Вызывает ensure(PhysicalMaterial)
849               Если (PhysicalMaterial)
853                 Записывает в Friction значение PhysicalMaterial->Friction
854                 Записывает в Restitution значение PhysicalMaterial->Restitution
855                 Записывает в Density значение PhysicalMaterial->Density
```

<a id="sym-223925"></a>

## UNiagaraDataInterfaceChaosDestruction::HandleCollisionEvents

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 866 · function

```
void UNiagaraDataInterfaceChaosDestruction::HandleCollisionEvents(const Chaos::FCollisionEventData & Event)
```

AST · строки 866–958

```
868 Вызывает ensure(IsInGameThread())
869 Объявляет — Chaos::FCollisionDataArray const& CollisionDataIn = Event.CollisionData.AllCollisionsArray;
871 Вызывает CollisionEvents.Reset()
875 Вызывает CollisionEvents.AddUninitialized(Event.CollisionData.AllCollisionsArray.Num())
877 Объявляет — int32 Idx = 0;
878 Перебор — for (Chaos::FCollidingData const& DataIn : CollisionDataIn)
880   Объявляет — auto& CopyData = CollisionEvents[Idx];
882   Записывает в CopyData значение DataIn
896   Объявляет — UPhysicalMaterial* PhysicalMaterial = nullptr;
897   Объявляет — int32 MaterialID = 0;
899   Объявляет — UGeometryCollectionComponent* GeometryCollectionComponent = nullptr;
900   Объявляет — UMaterialInterface* Material = nullptr;
902   Перебор — for (auto& Solver : Solvers)
904     Если (Solver.PhysScene)
906       Записывает в GeometryCollectionComponent значение Solver.PhysScene->GetOwningComponent<UGeometryCollectionComponent>(DataIn.Proxy1)
907       Если (GeometryCollectionComponent)
908         Выходит из ближайшего цикла или switch — break;
912   Если (GeometryCollectionComponent)
914     Записывает в PhysicalMaterial значение GeometryCollectionComponent->GetPhysicalMaterial()
915     Вызывает ensure(PhysicalMaterial)
916     Если (PhysicalMaterial)
918       Записывает в CopyData.SurfaceType1 значение PhysicalMaterial->SurfaceType
919       Записывает в CopyData.PhysicalMaterialName1 значение PhysicalMaterial->GetFName()
921     Иначе
923       Записывает в CopyData.PhysicalMaterialName1 значение FName()
927   Перебор — for (auto& Solver : Solvers)
929     Если (Solver.PhysScene)
931       Записывает в GeometryCollectionComponent значение Solver.PhysScene->GetOwningComponent<UGeometryCollectionComponent>(DataIn.Proxy2)
932       Если (GeometryCollectionComponent)
933         Выходит из ближайшего цикла или switch — break;
937   Если (GeometryCollectionComponent)
939     Записывает в PhysicalMaterial значение GeometryCollectionComponent->GetPhysicalMaterial()
940     Вызывает ensure(PhysicalMaterial)
941     Если (PhysicalMaterial)
943       Записывает в CopyData.SurfaceType2 значение PhysicalMaterial->SurfaceType
944       Записывает в CopyData.PhysicalMaterialName2 значение PhysicalMaterial->GetFName()
946     Иначе
948       Записывает в CopyData.PhysicalMaterialName2 значение FName()
952   Записывает в CopyData.BoundingboxVolume значение 1000000.f
953   Записывает в CopyData.BoundingboxExtentMin значение 100.f
954   Записывает в CopyData.BoundingboxExtentMax значение 100.f
956   Операция — Idx++
```

<a id="sym-223926"></a>

## UNiagaraDataInterfaceChaosDestruction::FilterAllCollisions

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 961 · function

```
void UNiagaraDataInterfaceChaosDestruction::FilterAllCollisions(TArray<Chaos::FCollidingDataExt> & AllCollisionsArray)
```

AST · строки 961–1089

```
963 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FilterAllCollisions)
965 Если (/*ParticleToProcess != nullptr ||*/ bApplyMaterialsFilter || ImpulseToSpawnMinMax.X > 0.f || ImpulseToSpawnMinMax.Y > 0.f || SpeedToSpawnMinMax.X > 0.f || SpeedToSpawnMinMax.Y > 0.f || MassToSpawnMinMax.X > 0.f || MassToSpawnMinMax.Y > 0.f || ExtentMinToSpawnMinMax.X > 0.f || ExtentMinToSpawnMinMax.Y > 0.f || ExtentMaxToSpawnMinMax.X > 0.f || ExtentMaxToSpawnMinMax.Y > 0.f || VolumeToSpawnMinMax.X > 0.f || VolumeToSpawnMinMax.Y > 0.f || SolverTimeToSpawnMinMax.X > 0.f || SolverTimeToSpawnMinMax.Y > 0.f || SurfaceTypeToSpawn != -1 || LocationXToSpawn != ELocationXToSpawnEnum::ChaosNiagara_LocationXToSpawn_None || LocationYToSpawn != ELocationYToSpawnEnum::ChaosNiagara_LocationYToSpawn_None || LocationZToSpawn != ELocationZToSpawnEnum::ChaosNiagara_LocationZToSpawn_None)
986   Объявляет — TArray<Chaos::FCollidingDataExt> FilteredAllCollisionsArray;
987   Вызывает FilteredAllCollisionsArray.SetNumUninitialized(AllCollisionsArray.Num())
989   Объявляет — int32 IdxFilteredCollisions = 0;
991   Объявляет — float MinImpulseToSpawnSquared = ImpulseToSpawnMinMax.X * ImpulseToSpawnMinMax.X;
992   Объявляет — float MaxImpulseToSpawnSquared = ImpulseToSpawnMinMax.Y * ImpulseToSpawnMinMax.Y;
993   Объявляет — float MinSpeedToSpawnSquared = SpeedToSpawnMinMax.X * SpeedToSpawnMinMax.X;
994   Объявляет — float MaxSpeedToSpawnSquared = SpeedToSpawnMinMax.Y * SpeedToSpawnMinMax.Y;
996   Объявляет — auto IsMaterialInFilter = [&](const FName& InMaterialName) { if (!InMaterialName.IsValid()) { return false; } for (const UPhysicalMaterial* Material : ChaosBreakingMaterialSet) { if (!Material) { continue; } if (Material->GetFName() == InMaterialName) { return true; } } return false; };
1019   Цикл — for (int32 IdxCollision = 0; IdxCollision < AllCollisionsArray.Num(); ++IdxCollision)
1021     Объявляет — float CollisionAccumulatedImpulseSquared = AllCollisionsArray[IdxCollision].AccumulatedImpulse.SizeSquared();
1022     Объявляет — float CollisionSpeedSquared = AllCollisionsArray[IdxCollision].Velocity1.SizeSquared();
1025     Если (/*(ParticleToProcess != nullptr && AllCollisionsArrayInOut[IdxCollision].Particle != ParticleToProcess) ||*/ (bApplyMaterialsFilter && !IsMaterialInFilter(AllCollisionsArray[IdxCollision].PhysicalMaterialName1) && !IsMaterialInFilter(AllCollisionsArray[IdxCollision].PhysicalMaterialName2)) || (ImpulseToSpawnMinMax.X > 0.f && ImpulseToSpawnMinMax.Y < 0.f && CollisionAccumulatedImpulseSquared < MinImpulseToSpawnSquared) || (ImpulseToSpawnMinMax.X < 0.f && ImpulseToSpawnMinMax.Y > 0.f && CollisionAccumulatedImpulseSquared > MaxImpulseToSpawnSquared) || (ImpulseToSpawnMinMax.X > 0.f && ImpulseToSpawnMinMax.Y > 0.f && (CollisionAccumulatedImpulseSquared < MinImpulseToSpawnSquared || CollisionAccumulatedImpulseSquared > MaxImpulseToSpawnSquared)) || (SpeedToSpawnMinMax.X > 0.f && SpeedToSpawnMinMax.Y < 0.f && CollisionSpeedSquared < MinSpeedToSpawnSquared) || (SpeedToSpawnMinMax.X < 0.f && SpeedToSpawnMinMax.Y > 0.f && CollisionSpeedSquared > MaxSpeedToSpawnSquared) || (SpeedToSpawnMinMax.X > 0.f && SpeedToSpawnMinMax.Y > 0.f && (CollisionSpeedSquared < MinSpeedToSpawnSquared || CollisionSpeedSquared > MaxSpeedToSpawnSquared)) || (MassToSpawnMinMax.X > 0.f && MassToSpawnMinMax.Y < 0.f && AllCollisionsArray[IdxCollision].Mass1 < MassToSpawnMinMax.X) || (MassToSpawnMinMax.X < 0.f && MassToSpawnMinMax.Y > 0.f && AllCollisionsArray[IdxCollision].Mass1 > MassToSpawnMinMax.Y) || (MassToSpawnMinMax.X > 0.f && MassToSpawnMinMax.Y > 0.f && (AllCollisionsArray[IdxCollision].Mass1 < MassToSpawnMinMax.X || AllCollisionsArray[IdxCollision].Mass1 > MassToSpawnMinMax.Y)) || (ExtentMinToSpawnMinMax.X > 0.f && ExtentMinToSpawnMinMax.Y < 0.f && AllCollisionsArray[IdxCollision].BoundingboxExtentMin < ExtentMinToSpawnMinMax.X) || (ExtentMinToSpawnMinMax.X < 0.f && ExtentMinToSpawnMinMax.Y > 0.f && AllCollisionsArray[IdxCollision].BoundingboxExtentMin > ExtentMinToSpawnMinMax.Y) || (ExtentMinToSpawnMinMax.X > 0.f && ExtentMinToSpawnMinMax.Y > 0.f && (AllCollisionsArray[IdxCollision].BoundingboxExtentMin < ExtentMinToSpawnMinMax.X || AllCollisionsArray[IdxCollision].BoundingboxExtentMin > ExtentMinToSpawnMinMax.Y)) || (ExtentMaxToSpawnMinMax.X > 0.f && ExtentMaxToSpawnMinMax.Y < 0.f && AllCollisionsArray[IdxCollision].BoundingboxExtentMax < ExtentMaxToSpawnMinMax.X) || (ExtentMaxToSpawnMinMax.X < 0.f && ExtentMaxToSpawnMinMax.Y > 0.f && AllCollisionsArray[IdxCollision].BoundingboxExtentMax > ExtentMaxToSpawnMinMax.Y) || (ExtentMaxToSpawnMinMax.X > 0.f && ExtentMaxToSpawnMinMax.Y > 0.f && (AllCollisionsArray[IdxCollision].BoundingboxExtentMax < ExtentMaxToSpawnMinMax.X || AllCollisionsArray[IdxCollision].BoundingboxExtentMax > ExtentMaxToSpawnMinMax.Y)) || (VolumeToSpawnMinMax.X > 0.f && VolumeToSpawnMinMax.Y < 0.f && AllCollisionsArray[IdxCollision].BoundingboxVolume < VolumeToSpawnMinMax.X) || (VolumeToSpawnMinMax.X < 0.f && VolumeToSpawnMinMax.Y > 0.f && AllCollisionsArray[IdxCollision].BoundingboxVolume > VolumeToSpawnMinMax.Y) || (VolumeToSpawnMinMax.X > 0.f && VolumeToSpawnMinMax.Y > 0.f && (AllCollisionsArray[IdxCollision].BoundingboxVolume < VolumeToSpawnMinMax.X || AllCollisionsArray[IdxCollision].BoundingboxVolume > VolumeToSpawnMinMax.Y)) || (SolverTimeToSpawnMinMax.X > 0.f && SolverTimeToSpawnMinMax.Y < 0.f && SolverTime < SolverTimeToSpawnMinMax.X) || (SolverTimeToSpawnMinMax.X < 0.f && SolverTimeToSpawnMinMax.Y > 0.f && SolverTime > SolverTimeToSpawnMinMax.Y) || (SolverTimeToSpawnMinMax.X > 0.f && SolverTimeToSpawnMinMax.Y > 0.f && (SolverTime < SolverTimeToSpawnMinMax.X || SolverTime > SolverTimeToSpawnMinMax.Y)) || (SurfaceTypeToSpawn != -1 && AllCollisionsArray[IdxCollision].SurfaceType1 != SurfaceTypeToSpawn && AllCollisionsArray[IdxCollision].SurfaceType2 != SurfaceTypeToSpawn) || (LocationFilteringMode == ELocationFilteringModeEnum::ChaosNiagara_LocationFilteringMode_Inclusive && LocationXToSpawn == ELocationXToSpawnEnum::ChaosNiagara_LocationXToSpawn_Min && AllCollisionsArray[IdxCollision].Location.X <= LocationXToSpawnMinMax.X) || (LocationFilteringMode == ELocationFilteringModeEnum::ChaosNiagara_LocationFilteringMode_Inclusive && LocationXToSpawn == ELocationXToSpawnEnum::ChaosNiagara_LocationXToSpawn_Max && AllCollisionsArray[IdxCollision].Location.X >= LocationXToSpawnMinMax.Y) || (LocationFilteringMode == ELocationFilteringModeEnum::ChaosNiagara_LocationFilteringMode_Inclusive && LocationXToSpawn == ELocationXToSpawnEnum::ChaosNiagara_LocationXToSpawn_MinMax && (AllCollisionsArray[IdxCollision].Location.X <= LocationXToSpawnMinMax.X || AllCollisionsArray[IdxCollision].Location.X >= LocationXToSpawnMinMax.Y)) || (LocationFilteringMode == ELocationFilteringModeEnum::ChaosNiagara_LocationFilteringMode_Inclusive && LocationYToSpawn == ELocationYToSpawnEnum::ChaosNiagara_LocationYToSpawn_Min && AllCollisionsArray[IdxCollision].Location.Y <= LocationYToSpawnMinMax.X) || (LocationFilteringMode == ELocationFilteringModeEnum::ChaosNiagara_LocationFilteringMode_Inclusive && LocationYToSpawn == ELocationYToSpawnEnum::ChaosNiagara_LocationYToSpawn_Max && AllCollisionsArray[IdxCollision].Location.Y >= LocationYToSpawnMinMax.Y) || (LocationFilteringMode == ELocationFilteringModeEnum::ChaosNiagara_LocationFilteringMode_Inclusive && LocationYToSpawn == ELocationYToSpawnEnum::ChaosNiagara_LocationYToSpawn_MinMax && (AllCollisionsArray[IdxCollision].Location.Y <= LocationYToSpawnMinMax.X || AllCollisionsArray[IdxCollision].Location.Y >= LocationYToSpawnMinMax.Y)) || (LocationFilteringMode == ELocationFilteringModeEnum::ChaosNiagara_LocationFilteringMode_Inclusive && LocationZToSpawn == ELocationZToSpawnEnum::ChaosNiagara_LocationZToSpawn_Min && AllCollisionsArray[IdxCollision].Location.Z <= LocationZToSpawnMinMax.X) || (LocationFilteringMode == ELocationFilteringModeEnum::ChaosNiagara_LocationFilteringMode_Inclusive && LocationZToSpawn == ELocationZToSpawnEnum::ChaosNiagara_LocationZToSpawn_Max && AllCollisionsArray[IdxCollision].Location.Z >= LocationZToSpawnMinMax.Y) || (LocationFilteringMode == ELocationFilteringModeEnum::ChaosNiagara_LocationFilteringMode_Inclusive && LocationZToSpawn == ELocationZToSpawnEnum::ChaosNiagara_LocationZToSpawn_MinMax && (AllCollisionsArray[IdxCollision].Location.Z <= LocationZToSpawnMinMax.X || AllCollisionsArray[IdxCollision].Location.Z >= LocationZToSpawnMinMax.Y)) || (LocationFilteringMode == ELocationFilteringModeEnum::ChaosNiagara_LocationFilteringMode_Exclusive && LocationXToSpawn == ELocationXToSpawnEnum::ChaosNiagara_LocationXToSpawn_Min && AllCollisionsArray[IdxCollision].Location.X > LocationXToSpawnMinMax.X) || (LocationFilteringMode == ELocationFilteringModeEnum::ChaosNiagara_LocationFilteringMode_Exclusive && LocationXToSpawn == ELocationXToSpawnEnum::ChaosNiagara_LocationXToSpawn_Max && AllCollisionsArray[IdxCollision].Location.X < LocationXToSpawnMinMax.Y) || (LocationFilteringMode == ELocationFilteringModeEnum::ChaosNiagara_LocationFilteringMode_Exclusive && LocationXToSpawn == ELocationXToSpawnEnum::ChaosNiagara_LocationXToSpawn_MinMax && !(AllCollisionsArray[IdxCollision].Location.X <= LocationXToSpawnMinMax.X || AllCollisionsArray[IdxCollision].Location.X >= LocationXToSpawnMinMax.Y)) || (LocationFilteringMode == ELocationFilteringModeEnum::ChaosNiagara_LocationFilteringMode_Exclusive && LocationYToSpawn == ELocationYToSpawnEnum::ChaosNiagara_LocationYToSpawn_Min && AllCollisionsArray[IdxCollision].Location.Y > LocationYToSpawnMinMax.X) || (LocationFilteringMode == ELocationFilteringModeEnum::ChaosNiagara_LocationFilteringMode_Exclusive && LocationYToSpawn == ELocationYToSpawnEnum::ChaosNiagara_LocationYToSpawn_Max && AllCollisionsArray[IdxCollision].Location.Y < LocationYToSpawnMinMax.Y) || (LocationFilteringMode == ELocationFilteringModeEnum::ChaosNiagara_LocationFilteringMode_Exclusive && LocationYToSpawn == ELocationYToSpawnEnum::ChaosNiagara_LocationYToSpawn_MinMax && !(AllCollisionsArray[IdxCollision].Location.Y <= LocationYToSpawnMinMax.X || AllCollisionsArray[IdxCollision].Location.Y >= LocationYToSpawnMinMax.Y)) || (LocationFilteringMode == ELocationFilteringModeEnum::ChaosNiagara_LocationFilteringMode_Exclusive && LocationZToSpawn == ELocationZToSpawnEnum::ChaosNiagara_LocationZToSpawn_Min && AllCollisionsArray[IdxCollision].Location.Z > LocationZToSpawnMinMax.X) || (LocationFilteringMode == ELocationFilteringModeEnum::ChaosNiagara_LocationFilteringMode_Exclusive && LocationZToSpawn == ELocationZToSpawnEnum::ChaosNiagara_LocationZToSpawn_Max && AllCollisionsArray[IdxCollision].Location.Z < LocationZToSpawnMinMax.Y) || (LocationFilteringMode == ELocationFilteringModeEnum::ChaosNiagara_LocationFilteringMode_Exclusive && LocationZToSpawn == ELocationZToSpawnEnum::ChaosNiagara_LocationZToSpawn_MinMax && !(AllCollisionsArray[IdxCollision].Location.Z <= LocationZToSpawnMinMax.X || AllCollisionsArray[IdxCollision].Location.Z >= LocationZToSpawnMinMax.Y)))
1068       Переходит к следующей итерации — continue;
1071     Записывает в FilteredAllCollisionsArray[IdxFilteredCollisions] значение AllCollisionsArray[IdxCollision]
1073     Операция — IdxFilteredCollisions++
1075   Вызывает FilteredAllCollisionsArray.SetNum(IdxFilteredCollisions)
1078   Если (FilteredAllCollisionsArray.Num() != AllCollisionsArray.Num())
1080     Вызывает AllCollisionsArray.SetNumUninitialized(FilteredAllCollisionsArray.Num())
1082   Цикл — for (int32 Idx = 0; Idx < FilteredAllCollisionsArray.Num(); ++Idx)
1084     Записывает в AllCollisionsArray[Idx] значение FilteredAllCollisionsArray[Idx]
1087   Вызывает INC_DWORD_STAT_BY(STAT_NiagaraNumFilteredAllCollisions, FilteredAllCollisionsArray.Num())
```

<a id="sym-223927"></a>

## UNiagaraDataInterfaceChaosDestruction::FilterAllCollisions::__anonfb86394e0302

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 997 · function

```
UNiagaraDataInterfaceChaosDestruction::FilterAllCollisions::__anonfb86394e0302(const FName& InMaterialName)
```

Лямбда AST · строки 997–1017

```
996 Захват лямбды — [&]
998 Если (!InMaterialName.IsValid())
1000   Возвращает false
1003 Перебор — for (const UPhysicalMaterial* Material : ChaosBreakingMaterialSet)
1005   Если (!Material)
1007     Переходит к следующей итерации — continue;
1010   Если (Material->GetFName() == InMaterialName)
1012     Возвращает true
1016 Возвращает false
```

<a id="sym-223928"></a>

## UNiagaraDataInterfaceChaosDestruction::SortCollisions

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 1091 · function

```
void UNiagaraDataInterfaceChaosDestruction::SortCollisions(TArray<Chaos::FCollidingDataExt> & CollisionsArray)
```

AST · строки 1091–1107

```
1093 Вызывает SCOPE_CYCLE_COUNTER(STAT_CollisionCallbackSorting)
1095 Если (DataSortingType == EDataSortTypeEnum::ChaosNiagara_DataSortType_SortByMassMaxToMin)
1097   Вызывает CollisionsArray.Sort(UNiagaraDataInterfaceChaosDestruction::CollisionDataSortByMassPredicateMaxToMin)
1099 Иначе
1099   Если (DataSortingType == EDataSortTypeEnum::ChaosNiagara_DataSortType_SortByMassMinToMax)
1101     Вызывает CollisionsArray.Sort(UNiagaraDataInterfaceChaosDestruction::CollisionDataSortByMassPredicateMinToMax)
1103   Иначе
1103     Если (DataSortingType == EDataSortTypeEnum::ChaosNiagara_DataSortType_RandomShuffle)
1105       Вызывает CollisionsArray.Sort(UNiagaraDataInterfaceChaosDestruction::CollisionDataRandomShuffleSortPredicate)
```

<a id="sym-223929"></a>

## ComputeHashTable

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 1109 · function

```
void ComputeHashTable(const TArray<Chaos::FCollidingDataExt> & CollisionsArray,const FBox & SpatialHashVolume,const FVector & SpatialHashVolumeCellSize,const uint32 NumberOfCellsX,const uint32 NumberOfCellsY,const uint32 NumberOfCellsZ,TMultiMap<uint32,int32> & HashTableMap)
```

AST · строки 1109–1132

```
1111 Объявляет — FVector CellSizeInv(1.f / SpatialHashVolumeCellSize.X, 1.f / SpatialHashVolumeCellSize.Y, 1.f / SpatialHashVolumeCellSize.Z);
1114 Объявляет — uint32 NumberOfCellsXY = NumberOfCellsX * NumberOfCellsY;
1115 Объявляет — uint32 NumberOfCellsXYZ = NumberOfCellsXY * NumberOfCellsZ;
1117 Цикл — for (int32 IdxCollision = 0; IdxCollision < CollisionsArray.Num(); ++IdxCollision)
1119   Объявляет — FVector Location = (FVector)CollisionsArray[IdxCollision].Location;
1120   Если (SpatialHashVolume.IsInsideOrOn(Location))
1122     Обновляет Location операцией -= с SpatialHashVolume.Min
1123     Объявляет — uint32 HashTableIdx = (uint32)(Location.X * CellSizeInv.X) + (uint32)(Location.Y * CellSizeInv.Y) * NumberOfCellsX + (uint32)(Location.Z * CellSizeInv.Z) * NumberOfCellsXY;
1126     Если (ensure(HashTableIdx < NumberOfCellsXYZ))
1128       Вызывает HashTableMap.Add(HashTableIdx, IdxCollision)
```

<a id="sym-223930"></a>

## UNiagaraDataInterfaceChaosDestruction::GetCollisionsToSpawnFromCollisions

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 1134 · function

```
void UNiagaraDataInterfaceChaosDestruction::GetCollisionsToSpawnFromCollisions(TArray<Chaos::FCollidingDataExt> & AllCollisionsArray,TArray<Chaos::FCollidingDataExt> & CollisionsToSpawnArray)
```

AST · строки 1134–1230

```
1137 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_GetCollisionsToSpawnFromCollisions)
1139 Объявляет — const float SpatialHasVolumeExtentMin = 100.f;
1140 Объявляет — const float SpatialHasVolumeExtentMax = 1e8;
1142 Если (DoSpatialHash && (SpatialHashVolumeMax.X - SpatialHashVolumeMin.X) > SpatialHasVolumeExtentMin && (SpatialHashVolumeMax.Y - SpatialHashVolumeMin.Y) > SpatialHasVolumeExtentMin && (SpatialHashVolumeMax.Z - SpatialHashVolumeMin.Z) > SpatialHasVolumeExtentMin && (SpatialHashVolumeMax.X - SpatialHashVolumeMin.X) < SpatialHasVolumeExtentMax && (SpatialHashVolumeMax.Y - SpatialHashVolumeMin.Y) < SpatialHasVolumeExtentMax && (SpatialHashVolumeMax.Z - SpatialHashVolumeMin.Z) < SpatialHasVolumeExtentMax && SpatialHashVolumeCellSize.X >= 1.f && SpatialHashVolumeCellSize.Y >= 1.f && SpatialHashVolumeCellSize.Z >= 1.f && AllCollisionsArray.Num() > 1)
1153   Объявляет — uint32 NumberOfCellsX = FMath::CeilToInt((SpatialHashVolumeMax.X - SpatialHashVolumeMin.X) / SpatialHashVolumeCellSize.X);
1154   Объявляет — uint32 NumberOfCellsY = FMath::CeilToInt((SpatialHashVolumeMax.Y - SpatialHashVolumeMin.Y) / SpatialHashVolumeCellSize.Y);
1155   Объявляет — uint32 NumberOfCellsZ = FMath::CeilToInt((SpatialHashVolumeMax.Z - SpatialHashVolumeMin.Z) / SpatialHashVolumeCellSize.Z);
1157   Объявляет — float dX = ((float)NumberOfCellsX * SpatialHashVolumeCellSize.X - (SpatialHashVolumeMax.X - SpatialHashVolumeMin.X)) / 2.f;
1158   Обновляет SpatialHashVolumeMin.X операцией -= с dX
1158   Обновляет SpatialHashVolumeMax.X операцией += с dX
1159   Объявляет — float dY = ((float)NumberOfCellsY * SpatialHashVolumeCellSize.Y - (SpatialHashVolumeMax.Y - SpatialHashVolumeMin.Y)) / 2.f;
1160   Обновляет SpatialHashVolumeMin.Y операцией -= с dY
1160   Обновляет SpatialHashVolumeMax.Y операцией += с dY
1161   Объявляет — float dZ = ((float)NumberOfCellsZ * SpatialHashVolumeCellSize.Z - (SpatialHashVolumeMax.Z - SpatialHashVolumeMin.Z)) / 2.f;
1162   Обновляет SpatialHashVolumeMin.Z операцией -= с dZ
1162   Обновляет SpatialHashVolumeMax.Z операцией += с dZ
1164   Объявляет — FBox SpatialHashVolume(SpatialHashVolumeMin, SpatialHashVolumeMax);
1167   Объявляет — TMultiMap<uint32, int32> HashTableMap;
1168   Вызывает ComputeHashTable(AllCollisionsArray, SpatialHashVolume, SpatialHashVolumeCellSize, NumberOfCellsX, NumberOfCellsY, NumberOfCellsZ, HashTableMap)
1170   Объявляет — TArray<uint32> UsedCellsArray;
1171   Вызывает HashTableMap.GetKeys(UsedCellsArray)
1173   Цикл — for (int32 IdxCell = 0; IdxCell < UsedCellsArray.Num(); ++IdxCell)
1175     Объявляет — TArray<int32> CollisionsInCellArray;
1176     Вызывает HashTableMap.MultiFind(UsedCellsArray[IdxCell], CollisionsInCellArray)
1178     Объявляет — int32 NumCollisionsToGetFromCell = FMath::Min(MaxDataPerCell, CollisionsInCellArray.Num());
1179     Цикл — for (int32 IdxCollision = 0; IdxCollision < NumCollisionsToGetFromCell; ++IdxCollision)
1181       Вызывает CollisionsToSpawnArray.Add(AllCollisionsArray[CollisionsInCellArray[IdxCollision]])
1186   Если (CollisionsToSpawnArray.Num() > MaxNumberOfDataEntriesToSpawn)
1188     Объявляет — TArray<Chaos::FCollidingDataExt> CollisionsArray1;
1190     Объявляет — float FInc = (float)CollisionsToSpawnArray.Num() / (float)MaxNumberOfDataEntriesToSpawn;
1192     Вызывает CollisionsArray1.SetNumUninitialized(MaxNumberOfDataEntriesToSpawn)
1193     Цикл — for (int32 IdxCollision = 0; IdxCollision < MaxNumberOfDataEntriesToSpawn; ++IdxCollision)
1195       Объявляет — int32 NewIdx = FMath::FloorToInt((float)IdxCollision * FInc);
1196       Записывает в CollisionsArray1[IdxCollision] значение CollisionsToSpawnArray[NewIdx]
1199     Вызывает CollisionsToSpawnArray.SetNumUninitialized(MaxNumberOfDataEntriesToSpawn)
1200     Цикл — for (int32 IdxCollision = 0; IdxCollision < MaxNumberOfDataEntriesToSpawn; ++IdxCollision)
1202       Записывает в CollisionsToSpawnArray[IdxCollision] значение CollisionsArray1[IdxCollision]
1206 Иначе
1208   Если (AllCollisionsArray.Num() <= MaxNumberOfDataEntriesToSpawn)
1210     Вызывает CollisionsToSpawnArray.SetNumUninitialized(AllCollisionsArray.Num())
1211     Цикл — for (int32 IdxCollision = 0; IdxCollision < AllCollisionsArray.Num(); ++IdxCollision)
1213       Записывает в CollisionsToSpawnArray[IdxCollision] значение AllCollisionsArray[IdxCollision]
1216   Иначе
1218     Объявляет — float FInc = (float)AllCollisionsArray.Num() / (float)MaxNumberOfDataEntriesToSpawn;
1220     Вызывает CollisionsToSpawnArray.SetNumUninitialized(MaxNumberOfDataEntriesToSpawn)
1221     Цикл — for (int32 IdxCollision = 0; IdxCollision < MaxNumberOfDataEntriesToSpawn; ++IdxCollision)
1223       Объявляет — int32 NewIdx = FMath::FloorToInt((float)IdxCollision * FInc);
1224       Записывает в CollisionsToSpawnArray[IdxCollision] значение AllCollisionsArray[NewIdx]
1229 Вызывает INC_DWORD_STAT_BY(STAT_NiagaraNumCollisionsToSpawnParticles, CollisionsToSpawnArray.Num())
```

<a id="sym-223931"></a>

## UNiagaraDataInterfaceChaosDestruction::SpawnParticlesFromCollision

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 1232 · function

```
int32 UNiagaraDataInterfaceChaosDestruction::SpawnParticlesFromCollision(FSolverData SolverData,Chaos::FCollidingDataExt & Collision,FNDIChaosDestruction_InstanceData * InstData,float TimeData_MapsCreated,int32 IdxSolver)
```

AST · строки 1232–1364

```
1238 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_SpawnParticlesFromCollision)
1239 Объявляет — float Latency = SolverData.Solver->GetSolverTime() - TimeData_MapsCreated;
1240 Если (Latency <= MaxLatency)
1242   Объявляет — int32 NumParticles = FMath::RandRange((int)SpawnMultiplierMinMax.X, (int)FMath::Max(SpawnMultiplierMinMax.X, SpawnMultiplierMinMax.Y));
1243   Цикл — for (int32 Idx = 0; Idx < NumParticles; ++Idx)
1245     Если (FMath::FRand() > FMath::Clamp(SpawnChance, 0.f, 1.f))
1247       Переходит к следующей итерации — continue;
1251     Объявляет — float sign[2] = { -1.f, 1.f };
1252     Объявляет — float RandomX = sign[FMath::RandRange(0, 1)] * FMath::FRandRange(FMath::Min(RandomPositionMagnitudeMinMax.X, RandomPositionMagnitudeMinMax.Y), FMath::Max(RandomPositionMagnitudeMinMax.X, RandomPositionMagnitudeMinMax.Y));
1253     Объявляет — float RandomY = sign[FMath::RandRange(0, 1)] * FMath::FRandRange(FMath::Min(RandomPositionMagnitudeMinMax.X, RandomPositionMagnitudeMinMax.Y), FMath::Max(RandomPositionMagnitudeMinMax.X, RandomPositionMagnitudeMinMax.Y));
1254     Объявляет — float RandomZ = sign[FMath::RandRange(0, 1)] * FMath::FRandRange(FMath::Min(RandomPositionMagnitudeMinMax.X, RandomPositionMagnitudeMinMax.Y), FMath::Max(RandomPositionMagnitudeMinMax.X, RandomPositionMagnitudeMinMax.Y));
1255     Объявляет — FVector RandomPosition(RandomX, RandomY, RandomZ);
1258     Объявляет — FVector VelocityOffset;
1259     Записывает в VelocityOffset.X значение FMath::FRandRange(FMath::Min(VelocityOffsetMin.X, VelocityOffsetMax.X), FMath::Max(VelocityOffsetMin.X, VelocityOffsetMax.X))
1260     Записывает в VelocityOffset.Y значение FMath::FRandRange(FMath::Min(VelocityOffsetMin.Y, VelocityOffsetMax.Y), FMath::Max(VelocityOffsetMin.Y, VelocityOffsetMax.Y))
1261     Записывает в VelocityOffset.Z значение FMath::FRandRange(FMath::Min(VelocityOffsetMin.Z, VelocityOffsetMax.Z), FMath::Max(VelocityOffsetMin.Z, VelocityOffsetMax.Z))
1264     Объявляет — FVector ParticleVelocity;
1265     Если (RandomVelocityGenerationType == ERandomVelocityGenerationTypeEnum::ChaosNiagara_RandomVelocityGenerationType_RandomDistribution)
1267       Объявляет — FVector RandomVector(FMath::FRandRange(-1.f, 1.f), FMath::FRandRange(-1.f, 1.f), FMath::FRandRange(-1.f, 1.f));
1268       Вызывает RandomVector.Normalize()
1270       Записывает в ParticleVelocity значение RandomVector * FMath::FRandRange(RandomVelocityMagnitudeMinMax.X, FMath::Max(RandomVelocityMagnitudeMinMax.X, RandomVelocityMagnitudeMinMax.Y))
1272     Иначе
1272       Если (RandomVelocityGenerationType == ERandomVelocityGenerationTypeEnum::ChaosNiagara_RandomVelocityGenerationType_CollisionNormalBased)
1274         Объявляет — FVector RandomVector = FMath::VRandCone(Collision.Normal, FMath::DegreesToRadians(SpreadAngleMax));
1275         Вызывает RandomVector.Normalize()
1277         Записывает в ParticleVelocity значение RandomVector * FMath::FRandRange(RandomVelocityMagnitudeMinMax.X, FMath::Max(RandomVelocityMagnitudeMinMax.X, RandomVelocityMagnitudeMinMax.Y))
1282       Иначе
1282         Если (RandomVelocityGenerationType == ERandomVelocityGenerationTypeEnum::ChaosNiagara_RandomVelocityGenerationType_RandomDistributionWithStreamers)
1284           Объявляет — FVector RandomVector(FMath::FRandRange(-1.f, 1.f), FMath::FRandRange(-1.f, 1.f), FMath::FRandRange(-1.f, 1.f));
1285           Вызывает RandomVector.Normalize()
1287           Записывает в ParticleVelocity значение RandomVector * FMath::FRandRange(RandomVelocityMagnitudeMinMax.X, FMath::Max(RandomVelocityMagnitudeMinMax.X, RandomVelocityMagnitudeMinMax.Y))
1289           Объявляет — float RandomMultiplier = (FMath::FRand() < 0.2) ? 1.25f : 1.f;
1290           Обновляет ParticleVelocity операцией *= с RandomMultiplier
1294     Объявляет — FVector ComputedVelocity = (Collision.Velocity1 - Collision.Velocity2) * InheritedVelocityMultiplier + ParticleVelocity + VelocityOffset;
1297     Если (FinalVelocityMagnitudeMinMax.X >= 0 && FinalVelocityMagnitudeMinMax.Y < 0)
1299       Если (ComputedVelocity.SizeSquared() < FinalVelocityMagnitudeMinMax.X * FinalVelocityMagnitudeMinMax.X)
1301         Вызывает ComputedVelocity.Normalize()
1302         Обновляет ComputedVelocity операцией *= с FinalVelocityMagnitudeMinMax.X
1305     Иначе
1305       Если (FinalVelocityMagnitudeMinMax.X < 0 && FinalVelocityMagnitudeMinMax.Y >= 0)
1307         Если (ComputedVelocity.SizeSquared() > FinalVelocityMagnitudeMinMax.Y * FinalVelocityMagnitudeMinMax.Y)
1309           Вызывает ComputedVelocity.Normalize()
1310           Обновляет ComputedVelocity операцией *= с FinalVelocityMagnitudeMinMax.Y
1313       Иначе
1313         Если (FinalVelocityMagnitudeMinMax.X >= 0 && FinalVelocityMagnitudeMinMax.Y >= 0)
1315           Если (ComputedVelocity.SizeSquared() < FinalVelocityMagnitudeMinMax.X * FinalVelocityMagnitudeMinMax.X)
1317             Вызывает ComputedVelocity.Normalize()
1318             Обновляет ComputedVelocity операцией *= с FinalVelocityMagnitudeMinMax.X
1320           Иначе
1320             Если (ComputedVelocity.SizeSquared() > FinalVelocityMagnitudeMinMax.Y * FinalVelocityMagnitudeMinMax.Y)
1322               Вызывает ComputedVelocity.Normalize()
1323               Обновляет ComputedVelocity операцией *= с FinalVelocityMagnitudeMinMax.Y
1328     Объявляет — FVector ParticleColor = FVector::OneVector;
1329     Если (DebugType == EDebugTypeEnum::ChaosNiagara_DebugType_ColorBySolver)
1331       Записывает в ParticleColor значение ColorArray[IdxSolver % ColorArray.Num()]
1333     Иначе
1333       Если (DebugType == EDebugTypeEnum::ChaosNiagara_DebugType_ColorByParticleIndex)
1339     Вызывает InstData->PositionArray.Add(Collision.Location + RandomPosition)
1340     Вызывает InstData->VelocityArray.Add(ComputedVelocity)
1341     Вызывает InstData->SolverIDArray.Add(IdxSolver)
1344     Вызывает InstData->IncomingLocationArray.Add(Collision.Location)
1345     Вызывает InstData->IncomingAccumulatedImpulseArray.Add(Collision.AccumulatedImpulse)
1346     Вызывает InstData->IncomingNormalArray.Add(Collision.Normal)
1347     Вызывает InstData->IncomingVelocity1Array.Add(Collision.Velocity1)
1348     Вызывает InstData->IncomingVelocity2Array.Add(Collision.Velocity2)
1349     Вызывает InstData->IncomingAngularVelocity1Array.Add(Collision.AngularVelocity1)
1350     Вызывает InstData->IncomingAngularVelocity2Array.Add(Collision.AngularVelocity2)
1351     Вызывает InstData->IncomingMass1Array.Add(Collision.Mass1)
1352     Вызывает InstData->IncomingMass2Array.Add(Collision.Mass2)
1353     Вызывает InstData->IncomingTimeArray.Add(TimeData_MapsCreated)
1356     Вызывает InstData->ExtentMinArray.Add(Collision.BoundingboxExtentMin)
1357     Вызывает InstData->ExtentMaxArray.Add(Collision.BoundingboxExtentMax)
1358     Вызывает InstData->VolumeArray.Add(Collision.BoundingboxVolume)
1361   Возвращает NumParticles
1363 Возвращает 0
```

<a id="sym-223932"></a>

## UNiagaraDataInterfaceChaosDestruction::CollisionCallback

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 1366 · function

```
bool UNiagaraDataInterfaceChaosDestruction::CollisionCallback(FNDIChaosDestruction_InstanceData * InstData)
```

AST · строки 1366–1447

```
1368 Объявляет — int32 IdxSolver = 0;
1369 Перебор — for (FSolverData SolverData : Solvers)
1371   Если (SolverData.Solver->GetEventFilters()->IsCollisionEventEnabled() && CollisionEvents.Num() > 0 && SolverData.Solver->GetSolverTime() > 0.f && MaxNumberOfDataEntriesToSpawn > 0)
1373     Объявляет — TArray<Chaos::FCollidingDataExt>& AllCollisionsArray = CollisionEvents;
1374     Объявляет — float TimeData_MapsCreated = SolverData.Solver->GetSolverTime();
1376     Ветка препроцессора — #if STATS
1378       Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_GatherMemoryStats)
1379       Объявляет — size_t SizeOfAllCollisions = sizeof(Chaos::FCollidingData) * AllCollisionsArray.Num();
1380       Вызывает SET_MEMORY_STAT(STAT_AllCollisionsDataMemory, SizeOfAllCollisions)
1383       Вызывает INC_DWORD_STAT_BY(STAT_NiagaraNumAllCollisions, AllCollisionsArray.Num())
1387     Если (AllCollisionsArray.Num() > 0)
1391       Вызывает FilterAllCollisions(AllCollisionsArray)
1394       Вызывает SortCollisions(AllCollisionsArray)
1397       Объявляет — TArray<Chaos::FCollidingDataExt> CollisionsToSpawnArray;
1399       Вызывает GetCollisionsToSpawnFromCollisions(AllCollisionsArray, CollisionsToSpawnArray)
1402       Цикл — for (int32 IdxCollision = 0; IdxCollision < CollisionsToSpawnArray.Num(); ++IdxCollision)
1404         Объявляет — int32 NumParticlesSpawned = SpawnParticlesFromCollision(SolverData, CollisionsToSpawnArray[IdxCollision], InstData, TimeData_MapsCreated, IdxSolver);
1410         Если (NumParticlesSpawned > 0)
1413           Объявляет — FLinearColor Color(1.f, 1.f, 1.f, 1.f);
1414           Объявляет — float Friction = 0.7f, Restitution = 0.3f, Density = 1.f;
1428           Цикл — for (int32 Idx = 0; Idx < NumParticlesSpawned; ++Idx)
1430             Вызывает InstData->SurfaceTypeArray.Add(CollisionsToSpawnArray[IdxCollision].SurfaceType1)
1431             Вызывает InstData->ColorArray.Add(Color)
1432             Вызывает InstData->FrictionArray.Add(Friction)
1433             Вызывает InstData->RestitutionArray.Add(Restitution)
1434             Вызывает InstData->DensityArray.Add(Density)
1441   Операция — IdxSolver++
1444 Вызывает INC_DWORD_STAT_BY(STAT_NiagaraNumParticlesSpawnedFromCollisions, InstData->PositionArray.Num())
1446 Возвращает false
```

<a id="sym-223933"></a>

## UNiagaraDataInterfaceChaosDestruction::HandleBreakingEvents

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 1449 · function

```
void UNiagaraDataInterfaceChaosDestruction::HandleBreakingEvents(const Chaos::FBreakingEventData & Event)
```

AST · строки 1449–1532

```
1451 Вызывает ensure(IsInGameThread())
1452 Объявляет — Chaos::FBreakingDataArray const& BreakingDataIn = Event.BreakingData.AllBreakingsArray;
1454 Вызывает BreakingEvents.Reset()
1457 Вызывает BreakingEvents.AddZeroed(BreakingDataIn.Num())
1459 Объявляет — int32 Idx = 0;
1460 Перебор — for (Chaos::FBreakingData const& DataIn : BreakingDataIn)
1462   Если (bGetExternalBreakingData)
1464     Объявляет — auto& CopyData = BreakingEvents[Idx];
1465     Записывает в CopyData значение DataIn
1467     Объявляет — Chaos::FRigidTransform3 Transform;
1470     Записывает в CopyData.TransformTranslation значение Transform.GetTranslation()
1471     Записывает в CopyData.TransformRotation значение Transform.GetRotation()
1472     Записывает в CopyData.TransformScale значение Transform.GetScale3D()
1474     Записывает в CopyData.BoundingBox значение FBox(DataIn.BoundingBox.Min(), DataIn.BoundingBox.Max())
1475     Объявляет — FVector Extents = CopyData.BoundingBox.GetSize();
1476     Записывает в CopyData.BoundingboxExtentMin значение FMath::Min3(Extents[0], Extents[1], Extents[2])
1477     Записывает в CopyData.BoundingboxExtentMax значение FMath::Max3(Extents[0], Extents[1], Extents[2])
1478     Записывает в CopyData.BoundingboxVolume значение CopyData.BoundingBox.GetVolume()
1480     Объявляет — UPhysicalMaterial* PhysicalMaterial = nullptr;
1481     Объявляет — int32 MaterialID = 0;
1489     Объявляет — UGeometryCollectionComponent* GeometryCollectionComponent = nullptr;
1490     Объявляет — UMaterialInterface* Material = nullptr;
1492     Перебор — for (auto& Solver : Solvers)
1494       Если (Solver.PhysScene)
1496         Записывает в GeometryCollectionComponent значение Solver.PhysScene->GetOwningComponent<UGeometryCollectionComponent>(DataIn.Proxy)
1497         Если (GeometryCollectionComponent)
1498           Выходит из ближайшего цикла или switch — break;
1502     Если (GeometryCollectionComponent)
1504       Записывает в PhysicalMaterial значение GeometryCollectionComponent->GetPhysicalMaterial()
1505       Вызывает ensure(PhysicalMaterial)
1506       Если (PhysicalMaterial)
1508         Записывает в CopyData.SurfaceType значение PhysicalMaterial->SurfaceType
1509         Записывает в CopyData.PhysicalMaterialName значение PhysicalMaterial->GetFName()
1511       Иначе
1513         Записывает в CopyData.PhysicalMaterialName значение FName()
1517   Иначе
1519     Записывает в BreakingEvents[Idx].BoundingboxVolume значение 1000000.f
1520     Записывает в BreakingEvents[Idx].BoundingboxExtentMin значение 100.0f
1521     Записывает в BreakingEvents[Idx].BoundingboxExtentMax значение 100.0f
1522     Записывает в BreakingEvents[Idx].BoundingBox значение FBox(FVector(-100.0f, -100.0f, -100.0f), FVector(100.0f, 100.0f, 100.0f))
1523     Записывает в BreakingEvents[Idx].SurfaceType значение 0
1524     Записывает в BreakingEvents[Idx].TransformTranslation значение FVector(0.0f, 0.0f, 0.0f)
1525     Записывает в BreakingEvents[Idx].TransformRotation значение FQuat(0.0f, 0.0f, 0.0f, 1.0f)
1526     Записывает в BreakingEvents[Idx].TransformScale значение FVector(1.0f, 1.0f, 1.0f)
1527     Записывает в BreakingEvents[Idx].PhysicalMaterialName значение FName()
1530   Операция — Idx++
```

<a id="sym-223934"></a>

## UNiagaraDataInterfaceChaosDestruction::FilterAllBreakings

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 1535 · function

```
void UNiagaraDataInterfaceChaosDestruction::FilterAllBreakings(TArray<Chaos::FBreakingDataExt> & AllBreakingsArray)
```

AST · строки 1535–1649

```
1537 Если (bApplyMaterialsFilter || SpeedToSpawnMinMax.X > 0.f || SpeedToSpawnMinMax.Y > 0.f || MassToSpawnMinMax.X > 0.f || MassToSpawnMinMax.Y > 0.f || ExtentMinToSpawnMinMax.X > 0.f || ExtentMinToSpawnMinMax.Y > 0.f || ExtentMaxToSpawnMinMax.X > 0.f || ExtentMaxToSpawnMinMax.Y > 0.f || VolumeToSpawnMinMax.X > 0.f || VolumeToSpawnMinMax.Y > 0.f || SolverTimeToSpawnMinMax.X > 0.f || SolverTimeToSpawnMinMax.Y > 0.f || SurfaceTypeToSpawn != -1 || LocationXToSpawn != ELocationXToSpawnEnum::ChaosNiagara_LocationXToSpawn_None || LocationYToSpawn != ELocationYToSpawnEnum::ChaosNiagara_LocationYToSpawn_None || LocationZToSpawn != ELocationZToSpawnEnum::ChaosNiagara_LocationZToSpawn_None)
1555   Объявляет — TArray<Chaos::FBreakingDataExt> FilteredAllBreakingsArray;
1556   Вызывает FilteredAllBreakingsArray.SetNumUninitialized(AllBreakingsArray.Num())
1558   Объявляет — int32 IdxFilteredBreakings = 0;
1560   Объявляет — float MinSpeedToSpawnSquared = SpeedToSpawnMinMax.X * SpeedToSpawnMinMax.X;
1561   Объявляет — float MaxSpeedToSpawnSquared = SpeedToSpawnMinMax.Y * SpeedToSpawnMinMax.Y;
1563   Объявляет — auto IsMaterialInFilter = [&](const FName& InMaterialName) { if (!InMaterialName.IsValid()) { return false; } for (const UPhysicalMaterial* Material : ChaosBreakingMaterialSet) { if (!Material) { continue; } if (Material->GetFName() == InMaterialName) { return true; } } return false; };
1585   Цикл — for (int32 IdxBreaking = 0; IdxBreaking < AllBreakingsArray.Num(); ++IdxBreaking)
1587     Объявляет — float BreakingSpeedSquared = AllBreakingsArray[IdxBreaking].Velocity.SizeSquared();
1589     Если ((bApplyMaterialsFilter && !IsMaterialInFilter(AllBreakingsArray[IdxBreaking].PhysicalMaterialName)) || (SpeedToSpawnMinMax.X > 0.f && SpeedToSpawnMinMax.Y < 0.f && BreakingSpeedSquared < MinSpeedToSpawnSquared) || (SpeedToSpawnMinMax.X < 0.f && SpeedToSpawnMinMax.Y > 0.f && BreakingSpeedSquared > MaxSpeedToSpawnSquared) || (SpeedToSpawnMinMax.X > 0.f && SpeedToSpawnMinMax.Y > 0.f && (BreakingSpeedSquared < MinSpeedToSpawnSquared || BreakingSpeedSquared > MaxSpeedToSpawnSquared)) || (MassToSpawnMinMax.X > 0.f && MassToSpawnMinMax.Y < 0.f && AllBreakingsArray[IdxBreaking].Mass < MassToSpawnMinMax.X) || (MassToSpawnMinMax.X < 0.f && MassToSpawnMinMax.Y > 0.f && AllBreakingsArray[IdxBreaking].Mass > MassToSpawnMinMax.Y) || (MassToSpawnMinMax.X > 0.f && MassToSpawnMinMax.Y > 0.f && (AllBreakingsArray[IdxBreaking].Mass < MassToSpawnMinMax.X || AllBreakingsArray[IdxBreaking].Mass > MassToSpawnMinMax.Y)) || (ExtentMinToSpawnMinMax.X > 0.f && ExtentMinToSpawnMinMax.Y < 0.f && AllBreakingsArray[IdxBreaking].BoundingboxExtentMin < ExtentMinToSpawnMinMax.X) || (ExtentMinToSpawnMinMax.X < 0.f && ExtentMinToSpawnMinMax.Y > 0.f && AllBreakingsArray[IdxBreaking].BoundingboxExtentMin > ExtentMinToSpawnMinMax.Y) || (ExtentMinToSpawnMinMax.X > 0.f && ExtentMinToSpawnMinMax.Y > 0.f && (AllBreakingsArray[IdxBreaking].BoundingboxExtentMin < ExtentMinToSpawnMinMax.X || AllBreakingsArray[IdxBreaking].BoundingboxExtentMin > ExtentMinToSpawnMinMax.Y)) || (ExtentMaxToSpawnMinMax.X > 0.f && ExtentMaxToSpawnMinMax.Y < 0.f && AllBreakingsArray[IdxBreaking].BoundingboxExtentMax < ExtentMaxToSpawnMinMax.X) || (ExtentMaxToSpawnMinMax.X < 0.f && ExtentMaxToSpawnMinMax.Y > 0.f && AllBreakingsArray[IdxBreaking].BoundingboxExtentMax > ExtentMaxToSpawnMinMax.Y) || (ExtentMaxToSpawnMinMax.X > 0.f && ExtentMaxToSpawnMinMax.Y > 0.f && (AllBreakingsArray[IdxBreaking].BoundingboxExtentMax < ExtentMaxToSpawnMinMax.X || AllBreakingsArray[IdxBreaking].BoundingboxExtentMax > ExtentMaxToSpawnMinMax.Y)) || (VolumeToSpawnMinMax.X > 0.f && VolumeToSpawnMinMax.Y < 0.f && AllBreakingsArray[IdxBreaking].BoundingboxVolume < VolumeToSpawnMinMax.X) || (VolumeToSpawnMinMax.X < 0.f && VolumeToSpawnMinMax.Y > 0.f && AllBreakingsArray[IdxBreaking].BoundingboxVolume > VolumeToSpawnMinMax.Y) || (VolumeToSpawnMinMax.X > 0.f && VolumeToSpawnMinMax.Y > 0.f && (AllBreakingsArray[IdxBreaking].BoundingboxVolume < VolumeToSpawnMinMax.X || AllBreakingsArray[IdxBreaking].BoundingboxVolume > VolumeToSpawnMinMax.Y)) || (SolverTimeToSpawnMinMax.X > 0.f && SolverTimeToSpawnMinMax.Y < 0.f && SolverTime < SolverTimeToSpawnMinMax.X) || (SolverTimeToSpawnMinMax.X < 0.f && SolverTimeToSpawnMinMax.Y > 0.f && SolverTime > SolverTimeToSpawnMinMax.Y) || (SolverTimeToSpawnMinMax.X > 0.f && SolverTimeToSpawnMinMax.Y > 0.f && (SolverTime < SolverTimeToSpawnMinMax.X || SolverTime > SolverTimeToSpawnMinMax.Y)) || (SurfaceTypeToSpawn != -1 && AllBreakingsArray[IdxBreaking].SurfaceType != SurfaceTypeToSpawn) || (LocationFilteringMode == ELocationFilteringModeEnum::ChaosNiagara_LocationFilteringMode_Inclusive && LocationXToSpawn == ELocationXToSpawnEnum::ChaosNiagara_LocationXToSpawn_Min && AllBreakingsArray[IdxBreaking].Location.X <= LocationXToSpawnMinMax.X) || (LocationFilteringMode == ELocationFilteringModeEnum::ChaosNiagara_LocationFilteringMode_Inclusive && LocationXToSpawn == ELocationXToSpawnEnum::ChaosNiagara_LocationXToSpawn_Max && AllBreakingsArray[IdxBreaking].Location.X >= LocationXToSpawnMinMax.Y) || (LocationFilteringMode == ELocationFilteringModeEnum::ChaosNiagara_LocationFilteringMode_Inclusive && LocationXToSpawn == ELocationXToSpawnEnum::ChaosNiagara_LocationXToSpawn_MinMax && (AllBreakingsArray[IdxBreaking].Location.X <= LocationXToSpawnMinMax.X || AllBreakingsArray[IdxBreaking].Location.X >= LocationXToSpawnMinMax.Y)) || (LocationFilteringMode == ELocationFilteringModeEnum::ChaosNiagara_LocationFilteringMode_Inclusive && LocationYToSpawn == ELocationYToSpawnEnum::ChaosNiagara_LocationYToSpawn_Min && AllBreakingsArray[IdxBreaking].Location.Y <= LocationYToSpawnMinMax.X) || (LocationFilteringMode == ELocationFilteringModeEnum::ChaosNiagara_LocationFilteringMode_Inclusive && LocationYToSpawn == ELocationYToSpawnEnum::ChaosNiagara_LocationYToSpawn_Max && AllBreakingsArray[IdxBreaking].Location.Y >= LocationYToSpawnMinMax.Y) || (LocationFilteringMode == ELocationFilteringModeEnum::ChaosNiagara_LocationFilteringMode_Inclusive && LocationYToSpawn == ELocationYToSpawnEnum::ChaosNiagara_LocationYToSpawn_MinMax && (AllBreakingsArray[IdxBreaking].Location.Y <= LocationYToSpawnMinMax.X || AllBreakingsArray[IdxBreaking].Location.Y >= LocationYToSpawnMinMax.Y)) || (LocationFilteringMode == ELocationFilteringModeEnum::ChaosNiagara_LocationFilteringMode_Inclusive && LocationZToSpawn == ELocationZToSpawnEnum::ChaosNiagara_LocationZToSpawn_Min && AllBreakingsArray[IdxBreaking].Location.Z <= LocationZToSpawnMinMax.X) || (LocationFilteringMode == ELocationFilteringModeEnum::ChaosNiagara_LocationFilteringMode_Inclusive && LocationZToSpawn == ELocationZToSpawnEnum::ChaosNiagara_LocationZToSpawn_Max && AllBreakingsArray[IdxBreaking].Location.Z >= LocationZToSpawnMinMax.Y) || (LocationFilteringMode == ELocationFilteringModeEnum::ChaosNiagara_LocationFilteringMode_Inclusive && LocationZToSpawn == ELocationZToSpawnEnum::ChaosNiagara_LocationZToSpawn_MinMax && (AllBreakingsArray[IdxBreaking].Location.Z <= LocationZToSpawnMinMax.X || AllBreakingsArray[IdxBreaking].Location.Z >= LocationZToSpawnMinMax.Y)) || (LocationFilteringMode == ELocationFilteringModeEnum::ChaosNiagara_LocationFilteringMode_Exclusive && LocationXToSpawn == ELocationXToSpawnEnum::ChaosNiagara_LocationXToSpawn_Min && AllBreakingsArray[IdxBreaking].Location.X > LocationXToSpawnMinMax.X) || (LocationFilteringMode == ELocationFilteringModeEnum::ChaosNiagara_LocationFilteringMode_Exclusive && LocationXToSpawn == ELocationXToSpawnEnum::ChaosNiagara_LocationXToSpawn_Max && AllBreakingsArray[IdxBreaking].Location.X < LocationXToSpawnMinMax.Y) || (LocationFilteringMode == ELocationFilteringModeEnum::ChaosNiagara_LocationFilteringMode_Exclusive && LocationXToSpawn == ELocationXToSpawnEnum::ChaosNiagara_LocationXToSpawn_MinMax && !(AllBreakingsArray[IdxBreaking].Location.X <= LocationXToSpawnMinMax.X || AllBreakingsArray[IdxBreaking].Location.X >= LocationXToSpawnMinMax.Y)) || (LocationFilteringMode == ELocationFilteringModeEnum::ChaosNiagara_LocationFilteringMode_Exclusive && LocationYToSpawn == ELocationYToSpawnEnum::ChaosNiagara_LocationYToSpawn_Min && AllBreakingsArray[IdxBreaking].Location.Y > LocationYToSpawnMinMax.X) || (LocationFilteringMode == ELocationFilteringModeEnum::ChaosNiagara_LocationFilteringMode_Exclusive && LocationYToSpawn == ELocationYToSpawnEnum::ChaosNiagara_LocationYToSpawn_Max && AllBreakingsArray[IdxBreaking].Location.Y < LocationYToSpawnMinMax.Y) || (LocationFilteringMode == ELocationFilteringModeEnum::ChaosNiagara_LocationFilteringMode_Exclusive && LocationYToSpawn == ELocationYToSpawnEnum::ChaosNiagara_LocationYToSpawn_MinMax && !(AllBreakingsArray[IdxBreaking].Location.Y <= LocationYToSpawnMinMax.X || AllBreakingsArray[IdxBreaking].Location.Y >= LocationYToSpawnMinMax.Y)) || (LocationFilteringMode == ELocationFilteringModeEnum::ChaosNiagara_LocationFilteringMode_Exclusive && LocationZToSpawn == ELocationZToSpawnEnum::ChaosNiagara_LocationZToSpawn_Min && AllBreakingsArray[IdxBreaking].Location.Z > LocationZToSpawnMinMax.X) || (LocationFilteringMode == ELocationFilteringModeEnum::ChaosNiagara_LocationFilteringMode_Exclusive && LocationZToSpawn == ELocationZToSpawnEnum::ChaosNiagara_LocationZToSpawn_Max && AllBreakingsArray[IdxBreaking].Location.Z < LocationZToSpawnMinMax.Y) || (LocationFilteringMode == ELocationFilteringModeEnum::ChaosNiagara_LocationFilteringMode_Exclusive && LocationZToSpawn == ELocationZToSpawnEnum::ChaosNiagara_LocationZToSpawn_MinMax && !(AllBreakingsArray[IdxBreaking].Location.Z <= LocationZToSpawnMinMax.X || AllBreakingsArray[IdxBreaking].Location.Z >= LocationZToSpawnMinMax.Y)))
1628       Переходит к следующей итерации — continue;
1631     Записывает в FilteredAllBreakingsArray[IdxFilteredBreakings] значение AllBreakingsArray[IdxBreaking]
1633     Операция — IdxFilteredBreakings++
1635   Вызывает FilteredAllBreakingsArray.SetNum(IdxFilteredBreakings)
1638   Если (FilteredAllBreakingsArray.Num() != AllBreakingsArray.Num())
1640     Вызывает AllBreakingsArray.SetNumUninitialized(FilteredAllBreakingsArray.Num())
1642   Цикл — for (int32 Idx = 0; Idx < FilteredAllBreakingsArray.Num(); ++Idx)
1644     Записывает в AllBreakingsArray[Idx] значение FilteredAllBreakingsArray[Idx]
1647   Вызывает INC_DWORD_STAT_BY(STAT_NiagaraNumFilteredAllBreakings, FilteredAllBreakingsArray.Num())
```

<a id="sym-223935"></a>

## UNiagaraDataInterfaceChaosDestruction::FilterAllBreakings::__anonfb86394e0402

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 1563 · function

```
UNiagaraDataInterfaceChaosDestruction::FilterAllBreakings::__anonfb86394e0402(const FName& InMaterialName)
```

Лямбда AST · строки 1563–1583

```
1563 Захват лямбды — [&]
1564 Если (!InMaterialName.IsValid())
1566   Возвращает false
1569 Перебор — for (const UPhysicalMaterial* Material : ChaosBreakingMaterialSet)
1571   Если (!Material)
1573     Переходит к следующей итерации — continue;
1576   Если (Material->GetFName() == InMaterialName)
1578     Возвращает true
1582 Возвращает false
```

<a id="sym-223936"></a>

## UNiagaraDataInterfaceChaosDestruction::SortBreakings

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 1651 · function

```
void UNiagaraDataInterfaceChaosDestruction::SortBreakings(TArray<Chaos::FBreakingDataExt> & BreakingsArray)
```

AST · строки 1651–1667

```
1653 Вызывает SCOPE_CYCLE_COUNTER(STAT_BreakingCallbackSorting)
1655 Если (DataSortingType == EDataSortTypeEnum::ChaosNiagara_DataSortType_SortByMassMaxToMin)
1657   Вызывает BreakingsArray.Sort(UNiagaraDataInterfaceChaosDestruction::BreakingDataSortByMassPredicateMaxToMin)
1659 Иначе
1659   Если (DataSortingType == EDataSortTypeEnum::ChaosNiagara_DataSortType_SortByMassMinToMax)
1661     Вызывает BreakingsArray.Sort(UNiagaraDataInterfaceChaosDestruction::BreakingDataSortByMassPredicateMinToMax)
1663   Иначе
1663     Если (DataSortingType == EDataSortTypeEnum::ChaosNiagara_DataSortType_RandomShuffle)
1665       Вызывает BreakingsArray.Sort(UNiagaraDataInterfaceChaosDestruction::BreakingDataRandomShuffleSortPredicate)
```

<a id="sym-223937"></a>

## ComputeHashTable

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 1669 · function

```
void ComputeHashTable(const TArray<Chaos::FBreakingDataExt> & BreakingsArray,const FBox & SpatialHashVolume,const FVector & SpatialHashVolumeCellSize,const uint32 NumberOfCellsX,const uint32 NumberOfCellsY,const uint32 NumberOfCellsZ,TMultiMap<uint32,int32> & HashTableMap)
```

AST · строки 1669–1692

```
1671 Объявляет — FVector CellSizeInv(1.f / SpatialHashVolumeCellSize.X, 1.f / SpatialHashVolumeCellSize.Y, 1.f / SpatialHashVolumeCellSize.Z);
1674 Объявляет — uint32 NumberOfCellsXY = NumberOfCellsX * NumberOfCellsY;
1675 Объявляет — uint32 NumberOfCellsXYZ = NumberOfCellsXY * NumberOfCellsZ;
1677 Цикл — for (int32 IdxBreaking = 0; IdxBreaking < BreakingsArray.Num(); ++IdxBreaking)
1679   Объявляет — FVector Location = (FVector)BreakingsArray[IdxBreaking].Location;
1680   Если (SpatialHashVolume.IsInsideOrOn(Location))
1682     Обновляет Location операцией -= с SpatialHashVolume.Min
1683     Объявляет — uint32 HashTableIdx = (uint32)(Location.X * CellSizeInv.X) + (uint32)(Location.Y * CellSizeInv.Y) * NumberOfCellsX + (uint32)(Location.Z * CellSizeInv.Z) * NumberOfCellsXY;
1686     Если (ensure(HashTableIdx < NumberOfCellsXYZ))
1688       Вызывает HashTableMap.Add(HashTableIdx, IdxBreaking)
```

<a id="sym-223938"></a>

## UNiagaraDataInterfaceChaosDestruction::GetBreakingsToSpawnFromBreakings

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 1694 · function

```
void UNiagaraDataInterfaceChaosDestruction::GetBreakingsToSpawnFromBreakings(TArray<Chaos::FBreakingDataExt> & AllBreakingsArray,TArray<Chaos::FBreakingDataExt> & BreakingsToSpawnArray)
```

AST · строки 1694–1788

```
1697 Объявляет — const float SpatialHasVolumeExtentMin = 100.f;
1698 Объявляет — const float SpatialHasVolumeExtentMax = 1e8;
1700 Если (DoSpatialHash && (SpatialHashVolumeMax.X - SpatialHashVolumeMin.X) > SpatialHasVolumeExtentMin && (SpatialHashVolumeMax.Y - SpatialHashVolumeMin.Y) > SpatialHasVolumeExtentMin && (SpatialHashVolumeMax.Z - SpatialHashVolumeMin.Z) > SpatialHasVolumeExtentMin && (SpatialHashVolumeMax.X - SpatialHashVolumeMin.X) < SpatialHasVolumeExtentMax && (SpatialHashVolumeMax.Y - SpatialHashVolumeMin.Y) < SpatialHasVolumeExtentMax && (SpatialHashVolumeMax.Z - SpatialHashVolumeMin.Z) < SpatialHasVolumeExtentMax && SpatialHashVolumeCellSize.X >= 1.f && SpatialHashVolumeCellSize.Y >= 1.f && SpatialHashVolumeCellSize.Z >= 1.f && AllBreakingsArray.Num() > 1)
1711   Объявляет — uint32 NumberOfCellsX = FMath::CeilToInt((SpatialHashVolumeMax.X - SpatialHashVolumeMin.X) / SpatialHashVolumeCellSize.X);
1712   Объявляет — uint32 NumberOfCellsY = FMath::CeilToInt((SpatialHashVolumeMax.Y - SpatialHashVolumeMin.Y) / SpatialHashVolumeCellSize.Y);
1713   Объявляет — uint32 NumberOfCellsZ = FMath::CeilToInt((SpatialHashVolumeMax.Z - SpatialHashVolumeMin.Z) / SpatialHashVolumeCellSize.Z);
1715   Объявляет — float dX = ((float)NumberOfCellsX * SpatialHashVolumeCellSize.X - (SpatialHashVolumeMax.X - SpatialHashVolumeMin.X)) / 2.f;
1716   Обновляет SpatialHashVolumeMin.X операцией -= с dX
1716   Обновляет SpatialHashVolumeMax.X операцией += с dX
1717   Объявляет — float dY = ((float)NumberOfCellsY * SpatialHashVolumeCellSize.Y - (SpatialHashVolumeMax.Y - SpatialHashVolumeMin.Y)) / 2.f;
1718   Обновляет SpatialHashVolumeMin.Y операцией -= с dY
1718   Обновляет SpatialHashVolumeMax.Y операцией += с dY
1719   Объявляет — float dZ = ((float)NumberOfCellsZ * SpatialHashVolumeCellSize.Z - (SpatialHashVolumeMax.Z - SpatialHashVolumeMin.Z)) / 2.f;
1720   Обновляет SpatialHashVolumeMin.Z операцией -= с dZ
1720   Обновляет SpatialHashVolumeMax.Z операцией += с dZ
1722   Объявляет — FBox SpatialHashVolume(SpatialHashVolumeMin, SpatialHashVolumeMax);
1725   Объявляет — TMultiMap<uint32, int32> HashTableMap;
1726   Вызывает ComputeHashTable(AllBreakingsArray, SpatialHashVolume, SpatialHashVolumeCellSize, NumberOfCellsX, NumberOfCellsY, NumberOfCellsZ, HashTableMap)
1728   Объявляет — TArray<uint32> UsedCellsArray;
1729   Вызывает HashTableMap.GetKeys(UsedCellsArray)
1731   Цикл — for (int32 IdxCell = 0; IdxCell < UsedCellsArray.Num(); ++IdxCell)
1733     Объявляет — TArray<int32> BreakingsInCellArray;
1734     Вызывает HashTableMap.MultiFind(UsedCellsArray[IdxCell], BreakingsInCellArray)
1736     Объявляет — int32 NumBreakingsToGetFromCell = FMath::Min(MaxDataPerCell, BreakingsInCellArray.Num());
1737     Цикл — for (int32 IdxBreaking = 0; IdxBreaking < NumBreakingsToGetFromCell; ++IdxBreaking)
1739       Вызывает BreakingsToSpawnArray.Add(AllBreakingsArray[BreakingsInCellArray[IdxBreaking]])
1744   Если (BreakingsToSpawnArray.Num() > MaxNumberOfDataEntriesToSpawn)
1746     Объявляет — TArray<Chaos::FBreakingDataExt> BreakingsArray1;
1748     Объявляет — float FInc = (float)BreakingsToSpawnArray.Num() / (float)MaxNumberOfDataEntriesToSpawn;
1750     Вызывает BreakingsArray1.SetNumUninitialized(MaxNumberOfDataEntriesToSpawn)
1751     Цикл — for (int32 IdxBreaking = 0; IdxBreaking < MaxNumberOfDataEntriesToSpawn; ++IdxBreaking)
1753       Объявляет — int32 NewIdx = FMath::FloorToInt((float)IdxBreaking * FInc);
1754       Записывает в BreakingsArray1[IdxBreaking] значение BreakingsToSpawnArray[NewIdx]
1757     Вызывает BreakingsToSpawnArray.SetNumUninitialized(MaxNumberOfDataEntriesToSpawn)
1758     Цикл — for (int32 IdxBreaking = 0; IdxBreaking < MaxNumberOfDataEntriesToSpawn; ++IdxBreaking)
1760       Записывает в BreakingsToSpawnArray[IdxBreaking] значение BreakingsArray1[IdxBreaking]
1764 Иначе
1766   Если (AllBreakingsArray.Num() <= MaxNumberOfDataEntriesToSpawn)
1768     Вызывает BreakingsToSpawnArray.SetNumUninitialized(AllBreakingsArray.Num())
1769     Цикл — for (int32 IdxBreaking = 0; IdxBreaking < AllBreakingsArray.Num(); ++IdxBreaking)
1771       Записывает в BreakingsToSpawnArray[IdxBreaking] значение AllBreakingsArray[IdxBreaking]
1774   Иначе
1776     Объявляет — float FInc = (float)AllBreakingsArray.Num() / (float)MaxNumberOfDataEntriesToSpawn;
1778     Вызывает BreakingsToSpawnArray.SetNumUninitialized(MaxNumberOfDataEntriesToSpawn)
1779     Цикл — for (int32 IdxBreaking = 0; IdxBreaking < MaxNumberOfDataEntriesToSpawn; ++IdxBreaking)
1781       Объявляет — int32 NewIdx = FMath::FloorToInt((float)IdxBreaking * FInc);
1782       Записывает в BreakingsToSpawnArray[IdxBreaking] значение AllBreakingsArray[NewIdx]
1787 Вызывает INC_DWORD_STAT_BY(STAT_NiagaraNumBreakingsToSpawnParticles, BreakingsToSpawnArray.Num())
```

<a id="sym-223939"></a>

## UNiagaraDataInterfaceChaosDestruction::SpawnParticlesFromBreaking

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 1790 · function

```
int32 UNiagaraDataInterfaceChaosDestruction::SpawnParticlesFromBreaking(FSolverData SolverData,Chaos::FBreakingDataExt & Breaking,FNDIChaosDestruction_InstanceData * InstData,float TimeData_MapsCreated,int32 IdxSolver)
```

AST · строки 1790–1915

```
1796 Объявляет — float Latency = SolverData.Solver->GetSolverTime() - TimeData_MapsCreated;
1797 Если (Latency <= MaxLatency)
1799   Объявляет — int32 NumParticles = FMath::RandRange((int)SpawnMultiplierMinMax.X, (int)FMath::Max(SpawnMultiplierMinMax.X, SpawnMultiplierMinMax.Y));
1800   Цикл — for (int32 Idx = 0; Idx < NumParticles; ++Idx)
1802     Если (FMath::FRand() > FMath::Clamp(SpawnChance, 0.f, 1.f))
1804       Переходит к следующей итерации — continue;
1808     Объявляет — float sign[2] = { -1.f, 1.f };
1809     Объявляет — float RandomX = sign[FMath::RandRange(0, 1)] * FMath::FRandRange(FMath::Min(RandomPositionMagnitudeMinMax.X, RandomPositionMagnitudeMinMax.Y), FMath::Max(RandomPositionMagnitudeMinMax.X, RandomPositionMagnitudeMinMax.Y));
1810     Объявляет — float RandomY = sign[FMath::RandRange(0, 1)] * FMath::FRandRange(FMath::Min(RandomPositionMagnitudeMinMax.X, RandomPositionMagnitudeMinMax.Y), FMath::Max(RandomPositionMagnitudeMinMax.X, RandomPositionMagnitudeMinMax.Y));
1811     Объявляет — float RandomZ = sign[FMath::RandRange(0, 1)] * FMath::FRandRange(FMath::Min(RandomPositionMagnitudeMinMax.X, RandomPositionMagnitudeMinMax.Y), FMath::Max(RandomPositionMagnitudeMinMax.X, RandomPositionMagnitudeMinMax.Y));
1812     Объявляет — FVector RandomPosition(RandomX, RandomY, RandomZ);
1815     Объявляет — FVector VelocityOffset;
1816     Записывает в VelocityOffset.X значение FMath::FRandRange(FMath::Min(VelocityOffsetMin.X, VelocityOffsetMax.X), FMath::Max(VelocityOffsetMin.X, VelocityOffsetMax.X))
1817     Записывает в VelocityOffset.Y значение FMath::FRandRange(FMath::Min(VelocityOffsetMin.Y, VelocityOffsetMax.Y), FMath::Max(VelocityOffsetMin.Y, VelocityOffsetMax.Y))
1818     Записывает в VelocityOffset.Z значение FMath::FRandRange(FMath::Min(VelocityOffsetMin.Z, VelocityOffsetMax.Z), FMath::Max(VelocityOffsetMin.Z, VelocityOffsetMax.Z))
1821     Объявляет — FVector ParticleVelocity;
1822     Если (RandomVelocityGenerationType == ERandomVelocityGenerationTypeEnum::ChaosNiagara_RandomVelocityGenerationType_RandomDistribution)
1824       Объявляет — FVector RandomVector(FMath::FRandRange(-1.f, 1.f), FMath::FRandRange(-1.f, 1.f), FMath::FRandRange(-1.f, 1.f));
1825       Вызывает RandomVector.Normalize()
1827       Записывает в ParticleVelocity значение RandomVector * FMath::FRandRange(RandomVelocityMagnitudeMinMax.X, FMath::Max(RandomVelocityMagnitudeMinMax.X, RandomVelocityMagnitudeMinMax.Y))
1829     Иначе
1829       Если (RandomVelocityGenerationType == ERandomVelocityGenerationTypeEnum::ChaosNiagara_RandomVelocityGenerationType_RandomDistributionWithStreamers)
1831         Объявляет — FVector RandomVector(FMath::FRandRange(-1.f, 1.f), FMath::FRandRange(-1.f, 1.f), FMath::FRandRange(-1.f, 1.f));
1832         Вызывает RandomVector.Normalize()
1834         Записывает в ParticleVelocity значение RandomVector * FMath::FRandRange(RandomVelocityMagnitudeMinMax.X, FMath::Max(RandomVelocityMagnitudeMinMax.X, RandomVelocityMagnitudeMinMax.Y))
1836         Объявляет — float RandomMultiplier = (FMath::FRand() < 0.2) ? 1.25f : 1.f;
1837         Обновляет ParticleVelocity операцией *= с RandomMultiplier
1841     Объявляет — FVector ComputedVelocity = Breaking.Velocity * InheritedVelocityMultiplier + ParticleVelocity + VelocityOffset;
1844     Если (FinalVelocityMagnitudeMinMax.X >= 0 && FinalVelocityMagnitudeMinMax.Y < 0)
1846       Если (ComputedVelocity.SizeSquared() < FinalVelocityMagnitudeMinMax.X * FinalVelocityMagnitudeMinMax.X)
1848         Вызывает ComputedVelocity.Normalize()
1849         Обновляет ComputedVelocity операцией *= с FinalVelocityMagnitudeMinMax.X
1852     Иначе
1852       Если (FinalVelocityMagnitudeMinMax.X < 0 && FinalVelocityMagnitudeMinMax.Y >= 0)
1854         Если (ComputedVelocity.SizeSquared() > FinalVelocityMagnitudeMinMax.Y * FinalVelocityMagnitudeMinMax.Y)
1856           Вызывает ComputedVelocity.Normalize()
1857           Обновляет ComputedVelocity операцией *= с FinalVelocityMagnitudeMinMax.Y
1860       Иначе
1860         Если (FinalVelocityMagnitudeMinMax.X >= 0 && FinalVelocityMagnitudeMinMax.Y >= 0)
1862           Если (ComputedVelocity.SizeSquared() < FinalVelocityMagnitudeMinMax.X * FinalVelocityMagnitudeMinMax.X)
1864             Вызывает ComputedVelocity.Normalize()
1865             Обновляет ComputedVelocity операцией *= с FinalVelocityMagnitudeMinMax.X
1867           Иначе
1867             Если (ComputedVelocity.SizeSquared() > FinalVelocityMagnitudeMinMax.Y * FinalVelocityMagnitudeMinMax.Y)
1869               Вызывает ComputedVelocity.Normalize()
1870               Обновляет ComputedVelocity операцией *= с FinalVelocityMagnitudeMinMax.Y
1875     Объявляет — FVector ParticleColor = FVector::OneVector;
1876     Если (DebugType == EDebugTypeEnum::ChaosNiagara_DebugType_ColorBySolver)
1878       Записывает в ParticleColor значение ColorArray[IdxSolver % ColorArray.Num()]
1880     Иначе
1880       Если (DebugType == EDebugTypeEnum::ChaosNiagara_DebugType_ColorByParticleIndex)
1886     Вызывает InstData->PositionArray.Add(Breaking.Location + RandomPosition)
1887     Вызывает InstData->VelocityArray.Add(ComputedVelocity)
1888     Вызывает InstData->SolverIDArray.Add(IdxSolver)
1891     Вызывает InstData->IncomingLocationArray.Add(Breaking.Location)
1892     Вызывает InstData->IncomingVelocity1Array.Add(Breaking.Velocity)
1893     Вызывает InstData->IncomingAngularVelocity1Array.Add(Breaking.AngularVelocity)
1894     Вызывает InstData->IncomingMass1Array.Add(Breaking.Mass)
1895     Вызывает InstData->IncomingTimeArray.Add(TimeData_MapsCreated)
1898     Вызывает InstData->ExtentMinArray.Add(Breaking.BoundingboxExtentMin)
1899     Вызывает InstData->ExtentMaxArray.Add(Breaking.BoundingboxExtentMax)
1900     Вызывает InstData->VolumeArray.Add(Breaking.BoundingboxVolume)
1901     Вызывает InstData->BoundsArray.Add(Breaking.BoundingBox.Max - Breaking.BoundingBox.Min)
1904     Вызывает InstData->IncomingAccumulatedImpulseArray.Add(FVector(ForceInitToZero))
1905     Вызывает InstData->IncomingNormalArray.Add(FVector(ForceInitToZero))
1906     Вызывает InstData->IncomingVelocity2Array.Add(FVector(ForceInitToZero))
1907     Вызывает InstData->IncomingAngularVelocity2Array.Add(FVector(ForceInitToZero))
1908     Вызывает InstData->IncomingMass2Array.Add(0.f)
1911   Возвращает NumParticles
1914 Возвращает 0
```

<a id="sym-223940"></a>

## UNiagaraDataInterfaceChaosDestruction::BreakingCallback

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 1917 · function

```
bool UNiagaraDataInterfaceChaosDestruction::BreakingCallback(FNDIChaosDestruction_InstanceData * InstData)
```

AST · строки 1917–2001

```
1919 Объявляет — int32 IdxSolver = 0;
1920 Перебор — for (FSolverData SolverData : Solvers)
1922   Если (SolverData.Solver->GetEventFilters()->IsBreakingEventEnabled() && BreakingEvents.Num() > 0 && SolverData.Solver->GetSolverTime() > 0.f && MaxNumberOfDataEntriesToSpawn > 0)
1924     Объявляет — TArray<Chaos::FBreakingDataExt>& AllBreakingsArray = BreakingEvents;
1925     Объявляет — float TimeData_MapsCreated = SolverData.Solver->GetSolverTime();
1928     Объявляет — size_t SizeOfAllBreakings = sizeof(Chaos::FBreakingData) * AllBreakingsArray.Num();
1929     Объявляет — size_t SizeOfAllBreakingsIndicesByPhysicsProxy = 0;
1930     Вызывает SET_MEMORY_STAT(STAT_AllBreakingsDataMemory, SizeOfAllBreakings)
1931     Вызывает SET_MEMORY_STAT(STAT_AllBreakingsIndicesByPhysicsProxyMemory, SizeOfAllBreakingsIndicesByPhysicsProxy)
1934     Вызывает INC_DWORD_STAT_BY(STAT_NiagaraNumAllBreakings, AllBreakingsArray.Num())
1936     Если (AllBreakingsArray.Num() > 0)
1940       Вызывает FilterAllBreakings(AllBreakingsArray)
1943       Вызывает SortBreakings(AllBreakingsArray)
1946       Объявляет — TArray<Chaos::FBreakingDataExt> BreakingsToSpawnArray;
1948       Вызывает GetBreakingsToSpawnFromBreakings(AllBreakingsArray, BreakingsToSpawnArray)
1951       Цикл — for (int32 IdxBreaking = 0; IdxBreaking < BreakingsToSpawnArray.Num(); ++IdxBreaking)
1953         Объявляет — int32 NumParticlesSpawned = SpawnParticlesFromBreaking(SolverData, BreakingsToSpawnArray[IdxBreaking], InstData, TimeData_MapsCreated, IdxSolver);
1959         Если (NumParticlesSpawned > 0)
1963           Объявляет — FLinearColor Color(1.f, 1.f, 1.f, 1.f);
1964           Объявляет — float Friction = 0.7f, Restitution = 0.3f, Density = 1.f;
1965           Если (bGetExternalBreakingData)
1978           Цикл — for (int32 Idx = 0; Idx < NumParticlesSpawned; ++Idx)
1980             Вызывает InstData->SurfaceTypeArray.Add(BreakingsToSpawnArray[IdxBreaking].SurfaceType)
1981             Вызывает InstData->TransformTranslationArray.Add(BreakingsToSpawnArray[IdxBreaking].TransformTranslation)
1982             Вызывает InstData->TransformRotationArray.Add(BreakingsToSpawnArray[IdxBreaking].TransformRotation)
1983             Вызывает InstData->TransformScaleArray.Add(BreakingsToSpawnArray[IdxBreaking].TransformScale)
1984             Вызывает InstData->ColorArray.Add(Color)
1985             Вызывает InstData->FrictionArray.Add(Friction)
1986             Вызывает InstData->RestitutionArray.Add(Restitution)
1987             Вызывает InstData->DensityArray.Add(Density)
1994   Операция — IdxSolver++
1997 Вызывает INC_DWORD_STAT_BY(STAT_NiagaraNumParticlesSpawnedFromBreakings, InstData->PositionArray.Num())
1999 Возвращает false
```

<a id="sym-223941"></a>

## UNiagaraDataInterfaceChaosDestruction::HandleTrailingEvents

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 2003 · function

```
void UNiagaraDataInterfaceChaosDestruction::HandleTrailingEvents(const Chaos::FTrailingEventData & Event)
```

AST · строки 2003–2080

```
2005 Вызывает ensure(IsInGameThread())
2007 Вызывает TrailingEvents.Reset()
2009 Объявляет — const float TrailMinSpeedToSpawnSquared = TrailMinSpeedToSpawn * TrailMinSpeedToSpawn;
2011 Объявляет — auto IsMaterialInFilter = [&](const FName& InMaterialName) { if (!InMaterialName.IsValid()) { return false; } for (const UPhysicalMaterial* Material : ChaosBreakingMaterialSet) { if (!Material) { continue; } if (Material->GetFName() == InMaterialName) { return true; } } return false; };
2034 Объявляет — auto GetGeometryCollectionComponentFromProxy = [this](IPhysicsProxyBase* InProxy) -> UGeometryCollectionComponent* { for (auto& Solver : Solvers) { if (Solver.PhysScene) { if (UGeometryCollectionComponent* GeometryCollectionComponent = Solver.PhysScene->GetOwningComponent<UGeometryCollectionComponent>(InProxy)) { return GeometryCollectionComponent; } } } return nullptr; };
2050 Объявляет — const Chaos::FTrailingDataArray& InEvents = Event.TrailingData.AllTrailingsArray;
2052 Перебор — for (const Chaos::FTrailingData& InEvent : InEvents)
2054   Если (InEvent.Velocity.SquaredLength() >= TrailMinSpeedToSpawnSquared)
2056     Если (UGeometryCollectionComponent* GeometryCollectionComponent = GetGeometryCollectionComponentFromProxy(InEvent.Proxy))
2058       Если (GeometryCollectionComponent->GetNotifyTrailing())
2060         Если (UPhysicalMaterial* PhysicalMaterial = GeometryCollectionComponent->GetPhysicalMaterial())
2062           Если (!bApplyMaterialsFilter || IsMaterialInFilter(PhysicalMaterial->GetFName()))
2064             Объявляет — Chaos::FTrailingDataExt TrailingData(InEvent);
2066             Записывает в TrailingData.SurfaceType значение PhysicalMaterial->SurfaceType
2067             Объявляет — const FBox BoundingBox(InEvent.BoundingBox.Min(), InEvent.BoundingBox.Max());
2068             Объявляет — const FVector Extents = BoundingBox.GetSize();
2069             Записывает в TrailingData.BoundingboxVolume значение BoundingBox.GetVolume()
2070             Записывает в TrailingData.BoundingboxExtentMin значение FMath::Min3(Extents[0], Extents[1], Extents[2])
2071             Записывает в TrailingData.BoundingboxExtentMax значение FMath::Max3(Extents[0], Extents[1], Extents[2])
2073             Вызывает TrailingEvents.Add(TrailingData)
```

<a id="sym-223942"></a>

## UNiagaraDataInterfaceChaosDestruction::HandleTrailingEvents::__anonfb86394e0502

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 2012 · function

```
UNiagaraDataInterfaceChaosDestruction::HandleTrailingEvents::__anonfb86394e0502(const FName& InMaterialName)
```

Лямбда AST · строки 2012–2032

```
2011 Захват лямбды — [&]
2013 Если (!InMaterialName.IsValid())
2015   Возвращает false
2018 Перебор — for (const UPhysicalMaterial* Material : ChaosBreakingMaterialSet)
2020   Если (!Material)
2022     Переходит к следующей итерации — continue;
2025   Если (Material->GetFName() == InMaterialName)
2027     Возвращает true
2031 Возвращает false
```

<a id="sym-223943"></a>

## UNiagaraDataInterfaceChaosDestruction::HandleTrailingEvents::__anonfb86394e0602

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 2036 · function

```
UGeometryCollectionComponent * UNiagaraDataInterfaceChaosDestruction::HandleTrailingEvents::__anonfb86394e0602(IPhysicsProxyBase* InProxy)
```

Лямбда AST · строки 2036–2048

```
2035 Захват лямбды — [this]
2037 Перебор — for (auto& Solver : Solvers)
2039   Если (Solver.PhysScene)
2041     Если (UGeometryCollectionComponent* GeometryCollectionComponent = Solver.PhysScene->GetOwningComponent<UGeometryCollectionComponent>(InProxy))
2043       Возвращает GeometryCollectionComponent
2047 Возвращает nullptr
```

<a id="sym-223944"></a>

## UNiagaraDataInterfaceChaosDestruction::FilterAllTrailings

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 2082 · function

```
void UNiagaraDataInterfaceChaosDestruction::FilterAllTrailings(TArray<Chaos::FTrailingDataExt> & AllTrailingsArray)
```

AST · строки 2082–2172

```
2084 Если (SpeedToSpawnMinMax.X > 0.f || SpeedToSpawnMinMax.Y > 0.f || MassToSpawnMinMax.X > 0.f || MassToSpawnMinMax.Y > 0.f || ExtentMinToSpawnMinMax.X > 0.f || ExtentMinToSpawnMinMax.Y > 0.f || ExtentMaxToSpawnMinMax.X > 0.f || ExtentMaxToSpawnMinMax.Y > 0.f || VolumeToSpawnMinMax.X > 0.f || VolumeToSpawnMinMax.Y > 0.f || SolverTimeToSpawnMinMax.X > 0.f || SolverTimeToSpawnMinMax.Y > 0.f || SurfaceTypeToSpawn != -1 || LocationXToSpawn != ELocationXToSpawnEnum::ChaosNiagara_LocationXToSpawn_None || LocationYToSpawn != ELocationYToSpawnEnum::ChaosNiagara_LocationYToSpawn_None || LocationZToSpawn != ELocationZToSpawnEnum::ChaosNiagara_LocationZToSpawn_None)
2101   Объявляет — TArray<Chaos::FTrailingDataExt> FilteredAllTrailingsArray;
2102   Вызывает FilteredAllTrailingsArray.SetNumUninitialized(AllTrailingsArray.Num())
2104   Объявляет — int32 IdxFilteredTrailings = 0;
2106   Объявляет — float MinSpeedToSpawnSquared = SpeedToSpawnMinMax.X * SpeedToSpawnMinMax.X;
2107   Объявляет — float MaxSpeedToSpawnSquared = SpeedToSpawnMinMax.Y * SpeedToSpawnMinMax.Y;
2109   Цикл — for (int32 IdxTrailing = 0; IdxTrailing < AllTrailingsArray.Num(); ++IdxTrailing)
2111     Объявляет — float TrailingSpeedSquared = AllTrailingsArray[IdxTrailing].Velocity.SizeSquared();
2113     Если ((SpeedToSpawnMinMax.X > 0.f && SpeedToSpawnMinMax.Y < 0.f && TrailingSpeedSquared < MinSpeedToSpawnSquared) || (SpeedToSpawnMinMax.X < 0.f && SpeedToSpawnMinMax.Y > 0.f && TrailingSpeedSquared > MaxSpeedToSpawnSquared) || (SpeedToSpawnMinMax.X > 0.f && SpeedToSpawnMinMax.Y > 0.f && (TrailingSpeedSquared < MinSpeedToSpawnSquared || TrailingSpeedSquared > MaxSpeedToSpawnSquared)) || (MassToSpawnMinMax.X > 0.f && MassToSpawnMinMax.Y < 0.f && AllTrailingsArray[IdxTrailing].Mass < MassToSpawnMinMax.X) || (MassToSpawnMinMax.X < 0.f && MassToSpawnMinMax.Y > 0.f && AllTrailingsArray[IdxTrailing].Mass > MassToSpawnMinMax.Y) || (MassToSpawnMinMax.X > 0.f && MassToSpawnMinMax.Y > 0.f && (AllTrailingsArray[IdxTrailing].Mass < MassToSpawnMinMax.X || AllTrailingsArray[IdxTrailing].Mass > MassToSpawnMinMax.Y)) || (ExtentMinToSpawnMinMax.X > 0.f && ExtentMinToSpawnMinMax.Y < 0.f && AllTrailingsArray[IdxTrailing].BoundingboxExtentMin < ExtentMinToSpawnMinMax.X) || (ExtentMinToSpawnMinMax.X < 0.f && ExtentMinToSpawnMinMax.Y > 0.f && AllTrailingsArray[IdxTrailing].BoundingboxExtentMin > ExtentMinToSpawnMinMax.Y) || (ExtentMinToSpawnMinMax.X > 0.f && ExtentMinToSpawnMinMax.Y > 0.f && (AllTrailingsArray[IdxTrailing].BoundingboxExtentMin < ExtentMinToSpawnMinMax.X || AllTrailingsArray[IdxTrailing].BoundingboxExtentMin > ExtentMinToSpawnMinMax.Y)) || (ExtentMaxToSpawnMinMax.X > 0.f && ExtentMaxToSpawnMinMax.Y < 0.f && AllTrailingsArray[IdxTrailing].BoundingboxExtentMax < ExtentMaxToSpawnMinMax.X) || (ExtentMaxToSpawnMinMax.X < 0.f && ExtentMaxToSpawnMinMax.Y > 0.f && AllTrailingsArray[IdxTrailing].BoundingboxExtentMax > ExtentMaxToSpawnMinMax.Y) || (ExtentMaxToSpawnMinMax.X > 0.f && ExtentMaxToSpawnMinMax.Y > 0.f && (AllTrailingsArray[IdxTrailing].BoundingboxExtentMax < ExtentMaxToSpawnMinMax.X || AllTrailingsArray[IdxTrailing].BoundingboxExtentMax > ExtentMaxToSpawnMinMax.Y)) || (VolumeToSpawnMinMax.X > 0.f && VolumeToSpawnMinMax.Y < 0.f && AllTrailingsArray[IdxTrailing].BoundingboxVolume < VolumeToSpawnMinMax.X) || (VolumeToSpawnMinMax.X < 0.f && VolumeToSpawnMinMax.Y > 0.f && AllTrailingsArray[IdxTrailing].BoundingboxVolume > VolumeToSpawnMinMax.Y) || (VolumeToSpawnMinMax.X > 0.f && VolumeToSpawnMinMax.Y > 0.f && (AllTrailingsArray[IdxTrailing].BoundingboxVolume < VolumeToSpawnMinMax.X || AllTrailingsArray[IdxTrailing].BoundingboxVolume > VolumeToSpawnMinMax.Y)) || (SolverTimeToSpawnMinMax.X > 0.f && SolverTimeToSpawnMinMax.Y < 0.f && SolverTime < SolverTimeToSpawnMinMax.X) || (SolverTimeToSpawnMinMax.X < 0.f && SolverTimeToSpawnMinMax.Y > 0.f && SolverTime > SolverTimeToSpawnMinMax.Y) || (SolverTimeToSpawnMinMax.X > 0.f && SolverTimeToSpawnMinMax.Y > 0.f && (SolverTime < SolverTimeToSpawnMinMax.X || SolverTime > SolverTimeToSpawnMinMax.Y)) || (SurfaceTypeToSpawn != -1 && AllTrailingsArray[IdxTrailing].SurfaceType != SurfaceTypeToSpawn) || (LocationFilteringMode == ELocationFilteringModeEnum::ChaosNiagara_LocationFilteringMode_Inclusive && LocationXToSpawn == ELocationXToSpawnEnum::ChaosNiagara_LocationXToSpawn_Min && AllTrailingsArray[IdxTrailing].Location.X <= LocationXToSpawnMinMax.X) || (LocationFilteringMode == ELocationFilteringModeEnum::ChaosNiagara_LocationFilteringMode_Inclusive && LocationXToSpawn == ELocationXToSpawnEnum::ChaosNiagara_LocationXToSpawn_Max && AllTrailingsArray[IdxTrailing].Location.X >= LocationXToSpawnMinMax.Y) || (LocationFilteringMode == ELocationFilteringModeEnum::ChaosNiagara_LocationFilteringMode_Inclusive && LocationXToSpawn == ELocationXToSpawnEnum::ChaosNiagara_LocationXToSpawn_MinMax && (AllTrailingsArray[IdxTrailing].Location.X <= LocationXToSpawnMinMax.X || AllTrailingsArray[IdxTrailing].Location.X >= LocationXToSpawnMinMax.Y)) || (LocationFilteringMode == ELocationFilteringModeEnum::ChaosNiagara_LocationFilteringMode_Inclusive && LocationYToSpawn == ELocationYToSpawnEnum::ChaosNiagara_LocationYToSpawn_Min && AllTrailingsArray[IdxTrailing].Location.Y <= LocationYToSpawnMinMax.X) || (LocationFilteringMode == ELocationFilteringModeEnum::ChaosNiagara_LocationFilteringMode_Inclusive && LocationYToSpawn == ELocationYToSpawnEnum::ChaosNiagara_LocationYToSpawn_Max && AllTrailingsArray[IdxTrailing].Location.Y >= LocationYToSpawnMinMax.Y) || (LocationFilteringMode == ELocationFilteringModeEnum::ChaosNiagara_LocationFilteringMode_Inclusive && LocationYToSpawn == ELocationYToSpawnEnum::ChaosNiagara_LocationYToSpawn_MinMax && (AllTrailingsArray[IdxTrailing].Location.Y <= LocationYToSpawnMinMax.X || AllTrailingsArray[IdxTrailing].Location.Y >= LocationYToSpawnMinMax.Y)) || (LocationFilteringMode == ELocationFilteringModeEnum::ChaosNiagara_LocationFilteringMode_Inclusive && LocationZToSpawn == ELocationZToSpawnEnum::ChaosNiagara_LocationZToSpawn_Min && AllTrailingsArray[IdxTrailing].Location.Z <= LocationZToSpawnMinMax.X) || (LocationFilteringMode == ELocationFilteringModeEnum::ChaosNiagara_LocationFilteringMode_Inclusive && LocationZToSpawn == ELocationZToSpawnEnum::ChaosNiagara_LocationZToSpawn_Max && AllTrailingsArray[IdxTrailing].Location.Z >= LocationZToSpawnMinMax.Y) || (LocationFilteringMode == ELocationFilteringModeEnum::ChaosNiagara_LocationFilteringMode_Inclusive && LocationZToSpawn == ELocationZToSpawnEnum::ChaosNiagara_LocationZToSpawn_MinMax && (AllTrailingsArray[IdxTrailing].Location.Z <= LocationZToSpawnMinMax.X || AllTrailingsArray[IdxTrailing].Location.Z >= LocationZToSpawnMinMax.Y)) || (LocationFilteringMode == ELocationFilteringModeEnum::ChaosNiagara_LocationFilteringMode_Exclusive && LocationXToSpawn == ELocationXToSpawnEnum::ChaosNiagara_LocationXToSpawn_Min && AllTrailingsArray[IdxTrailing].Location.X > LocationXToSpawnMinMax.X) || (LocationFilteringMode == ELocationFilteringModeEnum::ChaosNiagara_LocationFilteringMode_Exclusive && LocationXToSpawn == ELocationXToSpawnEnum::ChaosNiagara_LocationXToSpawn_Max && AllTrailingsArray[IdxTrailing].Location.X < LocationXToSpawnMinMax.Y) || (LocationFilteringMode == ELocationFilteringModeEnum::ChaosNiagara_LocationFilteringMode_Exclusive && LocationXToSpawn == ELocationXToSpawnEnum::ChaosNiagara_LocationXToSpawn_MinMax && !(AllTrailingsArray[IdxTrailing].Location.X <= LocationXToSpawnMinMax.X || AllTrailingsArray[IdxTrailing].Location.X >= LocationXToSpawnMinMax.Y)) || (LocationFilteringMode == ELocationFilteringModeEnum::ChaosNiagara_LocationFilteringMode_Exclusive && LocationYToSpawn == ELocationYToSpawnEnum::ChaosNiagara_LocationYToSpawn_Min && AllTrailingsArray[IdxTrailing].Location.Y > LocationYToSpawnMinMax.X) || (LocationFilteringMode == ELocationFilteringModeEnum::ChaosNiagara_LocationFilteringMode_Exclusive && LocationYToSpawn == ELocationYToSpawnEnum::ChaosNiagara_LocationYToSpawn_Max && AllTrailingsArray[IdxTrailing].Location.Y < LocationYToSpawnMinMax.Y) || (LocationFilteringMode == ELocationFilteringModeEnum::ChaosNiagara_LocationFilteringMode_Exclusive && LocationYToSpawn == ELocationYToSpawnEnum::ChaosNiagara_LocationYToSpawn_MinMax && !(AllTrailingsArray[IdxTrailing].Location.Y <= LocationYToSpawnMinMax.X || AllTrailingsArray[IdxTrailing].Location.Y >= LocationYToSpawnMinMax.Y)) || (LocationFilteringMode == ELocationFilteringModeEnum::ChaosNiagara_LocationFilteringMode_Exclusive && LocationZToSpawn == ELocationZToSpawnEnum::ChaosNiagara_LocationZToSpawn_Min && AllTrailingsArray[IdxTrailing].Location.Z > LocationZToSpawnMinMax.X) || (LocationFilteringMode == ELocationFilteringModeEnum::ChaosNiagara_LocationFilteringMode_Exclusive && LocationZToSpawn == ELocationZToSpawnEnum::ChaosNiagara_LocationZToSpawn_Max && AllTrailingsArray[IdxTrailing].Location.Z < LocationZToSpawnMinMax.Y) || (LocationFilteringMode == ELocationFilteringModeEnum::ChaosNiagara_LocationFilteringMode_Exclusive && LocationZToSpawn == ELocationZToSpawnEnum::ChaosNiagara_LocationZToSpawn_MinMax && !(AllTrailingsArray[IdxTrailing].Location.Z <= LocationZToSpawnMinMax.X || AllTrailingsArray[IdxTrailing].Location.Z >= LocationZToSpawnMinMax.Y)))
2151       Переходит к следующей итерации — continue;
2154     Записывает в FilteredAllTrailingsArray[IdxFilteredTrailings] значение AllTrailingsArray[IdxTrailing]
2156     Операция — IdxFilteredTrailings++
2158   Вызывает FilteredAllTrailingsArray.SetNum(IdxFilteredTrailings)
2161   Если (FilteredAllTrailingsArray.Num() != AllTrailingsArray.Num())
2163     Вызывает AllTrailingsArray.SetNumUninitialized(FilteredAllTrailingsArray.Num())
2165   Цикл — for (int32 Idx = 0; Idx < FilteredAllTrailingsArray.Num(); ++Idx)
2167     Записывает в AllTrailingsArray[Idx] значение FilteredAllTrailingsArray[Idx]
2170   Вызывает INC_DWORD_STAT_BY(STAT_NiagaraNumFilteredAllTrailings, FilteredAllTrailingsArray.Num())
```

<a id="sym-223945"></a>

## UNiagaraDataInterfaceChaosDestruction::SortTrailings

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 2174 · function

```
void UNiagaraDataInterfaceChaosDestruction::SortTrailings(TArray<Chaos::FTrailingDataExt> & TrailingsArray)
```

AST · строки 2174–2190

```
2176 Вызывает SCOPE_CYCLE_COUNTER(STAT_TrailingCallbackSorting)
2178 Если (DataSortingType == EDataSortTypeEnum::ChaosNiagara_DataSortType_SortByMassMaxToMin)
2180   Вызывает TrailingsArray.Sort(UNiagaraDataInterfaceChaosDestruction::TrailingDataSortByMassPredicateMaxToMin)
2182 Иначе
2182   Если (DataSortingType == EDataSortTypeEnum::ChaosNiagara_DataSortType_SortByMassMinToMax)
2184     Вызывает TrailingsArray.Sort(UNiagaraDataInterfaceChaosDestruction::TrailingDataSortByMassPredicateMinToMax)
2186   Иначе
2186     Если (DataSortingType == EDataSortTypeEnum::ChaosNiagara_DataSortType_RandomShuffle)
2188       Вызывает TrailingsArray.Sort(UNiagaraDataInterfaceChaosDestruction::TrailingDataRandomShuffleSortPredicate)
```

<a id="sym-223946"></a>

## UNiagaraDataInterfaceChaosDestruction::GetTrailingsToSpawnFromTrailings

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 2192 · function

```
void UNiagaraDataInterfaceChaosDestruction::GetTrailingsToSpawnFromTrailings(TArray<Chaos::FTrailingDataExt> & AllTrailingsArray,TArray<Chaos::FTrailingDataExt> & TrailingsToSpawnArray)
```

AST · строки 2192–2216

```
2195 Если (AllTrailingsArray.Num() <= MaxNumberOfDataEntriesToSpawn)
2197   Вызывает TrailingsToSpawnArray.SetNumUninitialized(AllTrailingsArray.Num())
2198   Цикл — for (int32 IdxTrailing = 0; IdxTrailing < AllTrailingsArray.Num(); ++IdxTrailing)
2200     Записывает в TrailingsToSpawnArray[IdxTrailing] значение AllTrailingsArray[IdxTrailing]
2203 Иначе
2205   Объявляет — float FInc = (float)AllTrailingsArray.Num() / (float)MaxNumberOfDataEntriesToSpawn;
2207   Вызывает TrailingsToSpawnArray.SetNumUninitialized(MaxNumberOfDataEntriesToSpawn)
2208   Цикл — for (int32 IdxTrailing = 0; IdxTrailing < MaxNumberOfDataEntriesToSpawn; ++IdxTrailing)
2210     Объявляет — int32 NewIdx = FMath::FloorToInt((float)IdxTrailing * FInc);
2211     Записывает в TrailingsToSpawnArray[IdxTrailing] значение AllTrailingsArray[NewIdx]
2215 Вызывает INC_DWORD_STAT_BY(STAT_NiagaraNumTrailingsToSpawnParticles, TrailingsToSpawnArray.Num())
```

<a id="sym-223947"></a>

## UNiagaraDataInterfaceChaosDestruction::SpawnParticlesFromTrailing

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 2218 · function

```
int32 UNiagaraDataInterfaceChaosDestruction::SpawnParticlesFromTrailing(FSolverData SolverData,Chaos::FTrailingDataExt & Trailing,FNDIChaosDestruction_InstanceData * InstData,float TimeData_MapsCreated,int32 IdxSolver)
```

AST · строки 2218–2342

```
2224 Объявляет — float Latency = SolverData.Solver->GetSolverTime() - TimeData_MapsCreated;
2225 Если (Latency <= MaxLatency)
2227   Объявляет — int32 NumParticles = FMath::RandRange((int)SpawnMultiplierMinMax.X, (int)FMath::Max(SpawnMultiplierMinMax.X, SpawnMultiplierMinMax.Y));
2228   Цикл — for (int32 Idx = 0; Idx < NumParticles; ++Idx)
2230     Если (FMath::FRand() > FMath::Clamp(SpawnChance, 0.f, 1.f))
2232       Переходит к следующей итерации — continue;
2236     Объявляет — float sign[2] = { -1.f, 1.f };
2237     Объявляет — float RandomX = sign[FMath::RandRange(0, 1)] * FMath::FRandRange(FMath::Min(RandomPositionMagnitudeMinMax.X, RandomPositionMagnitudeMinMax.Y), FMath::Max(RandomPositionMagnitudeMinMax.X, RandomPositionMagnitudeMinMax.Y));
2238     Объявляет — float RandomY = sign[FMath::RandRange(0, 1)] * FMath::FRandRange(FMath::Min(RandomPositionMagnitudeMinMax.X, RandomPositionMagnitudeMinMax.Y), FMath::Max(RandomPositionMagnitudeMinMax.X, RandomPositionMagnitudeMinMax.Y));
2239     Объявляет — float RandomZ = sign[FMath::RandRange(0, 1)] * FMath::FRandRange(FMath::Min(RandomPositionMagnitudeMinMax.X, RandomPositionMagnitudeMinMax.Y), FMath::Max(RandomPositionMagnitudeMinMax.X, RandomPositionMagnitudeMinMax.Y));
2240     Объявляет — FVector RandomPosition(RandomX, RandomY, RandomZ);
2243     Объявляет — FVector VelocityOffset;
2244     Записывает в VelocityOffset.X значение FMath::FRandRange(FMath::Min(VelocityOffsetMin.X, VelocityOffsetMax.X), FMath::Max(VelocityOffsetMin.X, VelocityOffsetMax.X))
2245     Записывает в VelocityOffset.Y значение FMath::FRandRange(FMath::Min(VelocityOffsetMin.Y, VelocityOffsetMax.Y), FMath::Max(VelocityOffsetMin.Y, VelocityOffsetMax.Y))
2246     Записывает в VelocityOffset.Z значение FMath::FRandRange(FMath::Min(VelocityOffsetMin.Z, VelocityOffsetMax.Z), FMath::Max(VelocityOffsetMin.Z, VelocityOffsetMax.Z))
2249     Объявляет — FVector ParticleVelocity;
2250     Если (RandomVelocityGenerationType == ERandomVelocityGenerationTypeEnum::ChaosNiagara_RandomVelocityGenerationType_RandomDistribution)
2252       Объявляет — FVector RandomVector(FMath::FRandRange(-1.f, 1.f), FMath::FRandRange(-1.f, 1.f), FMath::FRandRange(-1.f, 1.f));
2253       Вызывает RandomVector.Normalize()
2255       Записывает в ParticleVelocity значение RandomVector * FMath::FRandRange(RandomVelocityMagnitudeMinMax.X, FMath::Max(RandomVelocityMagnitudeMinMax.X, RandomVelocityMagnitudeMinMax.Y))
2257     Иначе
2257       Если (RandomVelocityGenerationType == ERandomVelocityGenerationTypeEnum::ChaosNiagara_RandomVelocityGenerationType_RandomDistributionWithStreamers)
2259         Объявляет — FVector RandomVector(FMath::FRandRange(-1.f, 1.f), FMath::FRandRange(-1.f, 1.f), FMath::FRandRange(-1.f, 1.f));
2260         Вызывает RandomVector.Normalize()
2262         Записывает в ParticleVelocity значение RandomVector * FMath::FRandRange(RandomVelocityMagnitudeMinMax.X, FMath::Max(RandomVelocityMagnitudeMinMax.X, RandomVelocityMagnitudeMinMax.Y))
2264         Объявляет — float RandomMultiplier = (FMath::FRand() < 0.2) ? 1.25f : 1.f;
2265         Обновляет ParticleVelocity операцией *= с RandomMultiplier
2269     Объявляет — FVector ComputedVelocity = Trailing.Velocity * InheritedVelocityMultiplier + ParticleVelocity + VelocityOffset;
2272     Если (FinalVelocityMagnitudeMinMax.X >= 0 && FinalVelocityMagnitudeMinMax.Y < 0)
2274       Если (ComputedVelocity.SizeSquared() < FinalVelocityMagnitudeMinMax.X * FinalVelocityMagnitudeMinMax.X)
2276         Вызывает ComputedVelocity.Normalize()
2277         Обновляет ComputedVelocity операцией *= с FinalVelocityMagnitudeMinMax.X
2280     Иначе
2280       Если (FinalVelocityMagnitudeMinMax.X < 0 && FinalVelocityMagnitudeMinMax.Y >= 0)
2282         Если (ComputedVelocity.SizeSquared() > FinalVelocityMagnitudeMinMax.Y * FinalVelocityMagnitudeMinMax.Y)
2284           Вызывает ComputedVelocity.Normalize()
2285           Обновляет ComputedVelocity операцией *= с FinalVelocityMagnitudeMinMax.Y
2288       Иначе
2288         Если (FinalVelocityMagnitudeMinMax.X >= 0 && FinalVelocityMagnitudeMinMax.Y >= 0)
2290           Если (ComputedVelocity.SizeSquared() < FinalVelocityMagnitudeMinMax.X * FinalVelocityMagnitudeMinMax.X)
2292             Вызывает ComputedVelocity.Normalize()
2293             Обновляет ComputedVelocity операцией *= с FinalVelocityMagnitudeMinMax.X
2295           Иначе
2295             Если (ComputedVelocity.SizeSquared() > FinalVelocityMagnitudeMinMax.Y * FinalVelocityMagnitudeMinMax.Y)
2297               Вызывает ComputedVelocity.Normalize()
2298               Обновляет ComputedVelocity операцией *= с FinalVelocityMagnitudeMinMax.Y
2303     Объявляет — FVector ParticleColor = FVector::OneVector;
2304     Если (DebugType == EDebugTypeEnum::ChaosNiagara_DebugType_ColorBySolver)
2306       Записывает в ParticleColor значение ColorArray[IdxSolver % ColorArray.Num()]
2308     Иначе
2308       Если (DebugType == EDebugTypeEnum::ChaosNiagara_DebugType_ColorByParticleIndex)
2314     Вызывает InstData->PositionArray.Add(Trailing.Location + RandomPosition)
2315     Вызывает InstData->VelocityArray.Add(ComputedVelocity)
2316     Вызывает InstData->SolverIDArray.Add(IdxSolver)
2319     Вызывает InstData->IncomingLocationArray.Add(Trailing.Location)
2320     Вызывает InstData->IncomingVelocity1Array.Add(Trailing.Velocity)
2321     Вызывает InstData->IncomingAngularVelocity1Array.Add(Trailing.AngularVelocity)
2322     Вызывает InstData->IncomingMass1Array.Add(Trailing.Mass)
2323     Вызывает InstData->IncomingTimeArray.Add(TimeData_MapsCreated)
2326     Вызывает InstData->ExtentMinArray.Add(Trailing.BoundingboxExtentMin)
2327     Вызывает InstData->ExtentMaxArray.Add(Trailing.BoundingboxExtentMax)
2328     Вызывает InstData->VolumeArray.Add(Trailing.BoundingboxVolume)
2331     Вызывает InstData->IncomingAccumulatedImpulseArray.Add(FVector(ForceInitToZero))
2332     Вызывает InstData->IncomingNormalArray.Add(FVector(ForceInitToZero))
2333     Вызывает InstData->IncomingVelocity2Array.Add(FVector(ForceInitToZero))
2334     Вызывает InstData->IncomingAngularVelocity2Array.Add(FVector(ForceInitToZero))
2335     Вызывает InstData->IncomingMass2Array.Add(0.f)
2338   Возвращает NumParticles
2341 Возвращает 0
```

<a id="sym-223948"></a>

## UNiagaraDataInterfaceChaosDestruction::TrailingCallback

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 2344 · function

```
bool UNiagaraDataInterfaceChaosDestruction::TrailingCallback(FNDIChaosDestruction_InstanceData * InstData)
```

AST · строки 2344–2421

```
2346 Объявляет — int32 IdxSolver = 0;
2347 Перебор — for (FSolverData SolverData : Solvers)
2349   Если (SolverData.Solver->GetEventFilters()->IsTrailingEventEnabled() && TrailingEvents.Num() > 0 && SolverData.Solver->GetSolverTime() > 0.f && MaxNumberOfDataEntriesToSpawn > 0)
2351     Объявляет — TArray<Chaos::FTrailingDataExt>& AllTrailingsArray = TrailingEvents;
2352     Объявляет — float TimeData_MapsCreated = SolverData.Solver->GetSolverTime();
2355     Объявляет — size_t SizeOfAllTrailings = sizeof(Chaos::FTrailingData) * AllTrailingsArray.Num();
2356     Объявляет — size_t SizeOfAllTrailingsIndicesByPhysicsProxy = 0;
2357     Вызывает SET_MEMORY_STAT(STAT_AllTrailingsDataMemory, SizeOfAllTrailings)
2358     Вызывает SET_MEMORY_STAT(STAT_AllTrailingsIndicesByPhysicsProxyMemory, SizeOfAllTrailingsIndicesByPhysicsProxy)
2361     Вызывает INC_DWORD_STAT_BY(STAT_NiagaraNumAllTrailings, AllTrailingsArray.Num())
2363     Если (AllTrailingsArray.Num() > 0)
2367       Вызывает FilterAllTrailings(AllTrailingsArray)
2370       Вызывает SortTrailings(AllTrailingsArray)
2373       Объявляет — TArray<Chaos::FTrailingDataExt> TrailingsToSpawnArray;
2375       Вызывает GetTrailingsToSpawnFromTrailings(AllTrailingsArray, TrailingsToSpawnArray)
2378       Цикл — for (int32 IdxTrailing = 0; IdxTrailing < TrailingsToSpawnArray.Num(); ++IdxTrailing)
2380         Объявляет — int32 NumParticlesSpawned = SpawnParticlesFromTrailing(SolverData, TrailingsToSpawnArray[IdxTrailing], InstData, TimeData_MapsCreated, IdxSolver);
2386         Если (NumParticlesSpawned > 0)
2389           Объявляет — FLinearColor Color(1.f, 1.f, 1.f, 1.f);
2390           Объявляет — float Friction = 0.7f, Restitution = 0.3f, Density = 1.f;
2402           Цикл — for (int32 Idx = 0; Idx < NumParticlesSpawned; ++Idx)
2404             Вызывает InstData->SurfaceTypeArray.Add(TrailingsToSpawnArray[IdxTrailing].SurfaceType)
2405             Вызывает InstData->ColorArray.Add(Color)
2406             Вызывает InstData->FrictionArray.Add(Friction)
2407             Вызывает InstData->RestitutionArray.Add(Restitution)
2408             Вызывает InstData->DensityArray.Add(Density)
2415   Операция — IdxSolver++
2418 Вызывает INC_DWORD_STAT_BY(STAT_NiagaraNumParticlesSpawnedFromTrailings, InstData->PositionArray.Num())
2420 Возвращает false
```

<a id="sym-223949"></a>

## UNiagaraDataInterfaceChaosDestruction::ResetInstData

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 2423 · function

```
void UNiagaraDataInterfaceChaosDestruction::ResetInstData(FNDIChaosDestruction_InstanceData * InstData)
```

AST · строки 2423–2452

```
2425 Вызывает InstData->PositionArray.Reset()
2426 Вызывает InstData->VelocityArray.Reset()
2427 Вызывает InstData->ExtentMinArray.Reset()
2428 Вызывает InstData->ExtentMaxArray.Reset()
2429 Вызывает InstData->VolumeArray.Reset()
2430 Вызывает InstData->SolverIDArray.Reset()
2431 Вызывает InstData->DensityArray.Reset()
2432 Вызывает InstData->FrictionArray.Reset()
2433 Вызывает InstData->RestitutionArray.Reset()
2434 Вызывает InstData->SurfaceTypeArray.Reset()
2435 Вызывает InstData->ColorArray.Reset()
2437 Вызывает InstData->IncomingLocationArray.Reset()
2438 Вызывает InstData->IncomingAccumulatedImpulseArray.Reset()
2439 Вызывает InstData->IncomingNormalArray.Reset()
2440 Вызывает InstData->IncomingVelocity1Array.Reset()
2441 Вызывает InstData->IncomingVelocity2Array.Reset()
2442 Вызывает InstData->IncomingAngularVelocity1Array.Reset()
2443 Вызывает InstData->IncomingAngularVelocity2Array.Reset()
2444 Вызывает InstData->IncomingMass1Array.Reset()
2445 Вызывает InstData->IncomingMass2Array.Reset()
2446 Вызывает InstData->IncomingTimeArray.Reset()
2448 Вызывает InstData->TransformTranslationArray.Reset()
2449 Вызывает InstData->TransformRotationArray.Reset()
2450 Вызывает InstData->TransformScaleArray.Reset()
2451 Вызывает InstData->BoundsArray.Reset()
```

<a id="sym-223950"></a>

## UNiagaraDataInterfaceChaosDestruction::PerInstanceTick

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 2454 · function

```
bool UNiagaraDataInterfaceChaosDestruction::PerInstanceTick(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

AST · строки 2454–2502

```
2456 Вызывает check(SystemInstance)
2457 Объявляет — FNDIChaosDestruction_InstanceData* InstData = (FNDIChaosDestruction_InstanceData*)PerInstanceData;
2460 Если (Solvers.Num() > 0)
2462   Объявляет — FSolverData SolverData = Solvers[0];
2463   Записывает в SolverTime значение SolverData.Solver->GetSolverTime()
2466 Записывает в ShouldSpawn значение false
2467 Если (SolverTime != LastSpawnTime && SolverTime - LastSpawnTime >= 1.0 / (float)DataProcessFrequency)
2474   Записывает в LastSpawnTime значение SolverTime
2475   Обновляет LastSpawnedPointID операцией += с InstData->PositionArray.Num()
2477   Записывает в ShouldSpawn значение true
2480 Вызывает ResetInstData(InstData)
2482 Если (ShouldSpawn && DoSpawn)
2484   Если (DataSourceType == EDataSourceTypeEnum::ChaosNiagara_DataSourceType_Collision)
2486     Вызывает SCOPE_CYCLE_COUNTER(STAT_CollisionCallback)
2487     Возвращает CollisionCallback(InstData)
2489   Иначе
2489     Если (DataSourceType == EDataSourceTypeEnum::ChaosNiagara_DataSourceType_Breaking)
2491       Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraBreakingCallback)
2492       Возвращает BreakingCallback(InstData)
2494     Иначе
2494       Если (DataSourceType == EDataSourceTypeEnum::ChaosNiagara_DataSourceType_Trailing)
2496         Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraTrailingCallback)
2497         Возвращает TrailingCallback(InstData)
2501 Возвращает false
```

<a id="sym-223951"></a>

## UNiagaraDataInterfaceChaosDestruction::GetFunctionsInternal

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 2506 · function

```
void UNiagaraDataInterfaceChaosDestruction::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

AST · строки 2506–2828

```
2508 Объявляет — using namespace NDIChaosDestructionLocal;
2511 Объявляет — FNiagaraFunctionSignature Sig;
2512 Записывает в Sig.Name значение GetPositionName
2513 Записывает в Sig.bMemberFunction значение true
2514 Записывает в Sig.bRequiresContext значение false
2515 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("DestructionData")))
2516 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("ParticleID")))
2517 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Position")))
2519 Вызывает Sig.SetDescription(LOCTEXT("DataInterfaceChaos_GetPosition", "Helper function returning the position value for a given ..."))
2521 Вызывает OutFunctions.Add(Sig)
2526 Объявляет — FNiagaraFunctionSignature Sig;
2527 Записывает в Sig.Name значение GetNormalName
2528 Записывает в Sig.bMemberFunction значение true
2529 Записывает в Sig.bRequiresContext значение false
2530 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("DestructionData")))
2531 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("ParticleID")))
2532 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Normal")))
2534 Вызывает Sig.SetDescription(LOCTEXT("DataInterfaceChaos_GetNormal", "Helper function returning the normal value for a given ..."))
2536 Вызывает OutFunctions.Add(Sig)
2541 Объявляет — FNiagaraFunctionSignature Sig;
2542 Записывает в Sig.Name значение GetVelocityName
2543 Записывает в Sig.bMemberFunction значение true
2544 Записывает в Sig.bRequiresContext значение false
2545 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("DestructionData")))
2546 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("ParticleID")))
2547 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Velocity")))
2549 Вызывает Sig.SetDescription(LOCTEXT("DataInterfaceChaos_GetVelocity", "Helper function returning the velocity value for a given ..."))
2551 Вызывает OutFunctions.Add(Sig)
2556 Объявляет — FNiagaraFunctionSignature Sig;
2557 Записывает в Sig.Name значение GetAngularVelocityName
2558 Записывает в Sig.bMemberFunction значение true
2559 Записывает в Sig.bRequiresContext значение false
2560 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("DestructionData")))
2561 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("ParticleID")))
2562 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("AngularVelocity")))
2564 Вызывает Sig.SetDescription(LOCTEXT("DataInterfaceChaos_GetAngularVelocity", "Helper function returning the angular velocity value for a given ..."))
2566 Вызывает OutFunctions.Add(Sig)
2571 Объявляет — FNiagaraFunctionSignature Sig;
2572 Записывает в Sig.Name значение GetExtentMinName
2573 Записывает в Sig.bMemberFunction значение true
2574 Записывает в Sig.bRequiresContext значение false
2575 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("DestructionData")))
2576 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("ParticleID")))
2577 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetFloatDef(), TEXT("ExtentMin")))
2579 Вызывает Sig.SetDescription(LOCTEXT("DataInterfaceChaos_GetExtentMin", "Helper function returning the min extent value for a given ..."))
2581 Вызывает OutFunctions.Add(Sig)
2586 Объявляет — FNiagaraFunctionSignature Sig;
2587 Записывает в Sig.Name значение GetExtentMaxName
2588 Записывает в Sig.bMemberFunction значение true
2589 Записывает в Sig.bRequiresContext значение false
2590 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("DestructionData")))
2591 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("ParticleID")))
2592 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetFloatDef(), TEXT("ExtentMax")))
2594 Вызывает Sig.SetDescription(LOCTEXT("DataInterfaceChaos_GetExtentMax", "Helper function returning the max extent value for a given ..."))
2596 Вызывает OutFunctions.Add(Sig)
2601 Объявляет — FNiagaraFunctionSignature Sig;
2602 Записывает в Sig.Name значение GetVolumeName
2603 Записывает в Sig.bMemberFunction значение true
2604 Записывает в Sig.bRequiresContext значение false
2605 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("DestructionData")))
2606 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("ParticleID")))
2607 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetFloatDef(), TEXT("Volume")))
2609 Вызывает Sig.SetDescription(LOCTEXT("DataInterfaceChaos_GetVolume", "Helper function returning the max extent value for a given ..."))
2611 Вызывает OutFunctions.Add(Sig)
2616 Объявляет — FNiagaraFunctionSignature Sig;
2617 Записывает в Sig.Name значение GetParticleIdsToSpawnAtTimeName
2618 Записывает в Sig.bMemberFunction значение true
2619 Записывает в Sig.bRequiresContext значение false
2620 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("DestructionData")))
2621 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetFloatDef(), TEXT("Time")))
2622 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("MinID")))
2623 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("MaxID")))
2624 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Count")))
2626 Вызывает Sig.SetDescription(LOCTEXT("DataInterfaceChaos_GetParticleIdsToSpawnAtTime", "Returns the count and IDs of the particles that should spawn for a given time value."))
2628 Вызывает OutFunctions.Add(Sig)
2633 Объявляет — FNiagaraFunctionSignature Sig;
2634 Записывает в Sig.Name значение GetPointTypeName
2635 Записывает в Sig.bMemberFunction значение true
2636 Записывает в Sig.bRequiresContext значение false
2637 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("DestructionData")))
2638 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("ParticleID")))
2639 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Type")))
2641 Вызывает Sig.SetDescription(LOCTEXT("DataInterfaceChaos_GetPointType", "Helper function returning the type value for a given particle when spawned.\n"))
2643 Вызывает OutFunctions.Add(Sig)
2648 Объявляет — FNiagaraFunctionSignature Sig;
2649 Записывает в Sig.Name значение GetColorName
2650 Записывает в Sig.bMemberFunction значение true
2651 Записывает в Sig.bRequiresContext значение false
2652 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("DestructionData")))
2653 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("ParticleID")))
2654 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetColorDef(), TEXT("Color")))
2656 Вызывает Sig.SetDescription(LOCTEXT("DataInterfaceChaos_GetColor", "Helper function returning the color for a given particle when spawned."))
2658 Вызывает OutFunctions.Add(Sig)
2663 Объявляет — FNiagaraFunctionSignature Sig;
2664 Записывает в Sig.Name значение GetSolverTimeName
2665 Записывает в Sig.bMemberFunction значение true
2666 Записывает в Sig.bRequiresContext значение false
2667 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("DestructionData")))
2668 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetFloatDef(), TEXT("SolverTime")))
2670 Вызывает Sig.SetDescription(LOCTEXT("DataInterfaceChaos_GetSolverTime", "Helper function returning the SolverTime."))
2672 Вызывает OutFunctions.Add(Sig)
2677 Объявляет — FNiagaraFunctionSignature Sig;
2678 Записывает в Sig.Name значение GetDensityName
2679 Записывает в Sig.bMemberFunction значение true
2680 Записывает в Sig.bRequiresContext значение false
2681 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("DestructionData")))
2682 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("ParticleID")))
2683 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetFloatDef(), TEXT("Density")))
2685 Вызывает Sig.SetDescription(LOCTEXT("DataInterfaceChaos_GetDensity", "Helper function returning the max extent value for a given ..."))
2687 Вызывает OutFunctions.Add(Sig)
2692 Объявляет — FNiagaraFunctionSignature Sig;
2693 Записывает в Sig.Name значение GetFrictionName
2694 Записывает в Sig.bMemberFunction значение true
2695 Записывает в Sig.bRequiresContext значение false
2696 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("DestructionData")))
2697 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("ParticleID")))
2698 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetFloatDef(), TEXT("Friction")))
2700 Вызывает Sig.SetDescription(LOCTEXT("DataInterfaceChaos_GetFriction", "Helper function returning the max extent value for a given ..."))
2702 Вызывает OutFunctions.Add(Sig)
2707 Объявляет — FNiagaraFunctionSignature Sig;
2708 Записывает в Sig.Name значение GetRestitutionName
2709 Записывает в Sig.bMemberFunction значение true
2710 Записывает в Sig.bRequiresContext значение false
2711 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("DestructionData")))
2712 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("ParticleID")))
2713 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetFloatDef(), TEXT("Restitution")))
2715 Вызывает Sig.SetDescription(LOCTEXT("DataInterfaceChaos_GetRestitution", "Helper function returning the max extent value for a given ..."))
2717 Вызывает OutFunctions.Add(Sig)
2722 Объявляет — FNiagaraFunctionSignature Sig;
2723 Записывает в Sig.Name значение GetSizeName
2724 Записывает в Sig.bMemberFunction значение true
2725 Записывает в Sig.bRequiresContext значение false
2726 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("DestructionData")))
2727 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("ParticleID")))
2728 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Size")))
2730 Вызывает Sig.SetDescription(LOCTEXT("DataInterfaceChaos_GetSize", "Helper function returning the max extent value for a given ..."))
2732 Вызывает OutFunctions.Add(Sig)
2737 Объявляет — FNiagaraFunctionSignature Sig;
2738 Записывает в Sig.Name значение GetTransformName
2739 Записывает в Sig.bMemberFunction значение true
2740 Записывает в Sig.bRequiresContext значение false
2741 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("DestructionData")))
2742 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("ParticleID")))
2743 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Translation")))
2744 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetQuatDef(), TEXT("Rotation")))
2745 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Scale")))
2747 Вызывает Sig.SetDescription(LOCTEXT("DataInterfaceChaos_GetTransform", "Helper function returning the max extent value for a given ..."))
2749 Вызывает OutFunctions.Add(Sig)
2754 Объявляет — FNiagaraFunctionSignature Sig;
2755 Записывает в Sig.Name значение GetSurfaceTypeName
2756 Записывает в Sig.bMemberFunction значение true
2757 Записывает в Sig.bRequiresContext значение false
2758 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("DestructionData")))
2759 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("ParticleID")))
2760 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("SurfaceType")))
2762 Вызывает Sig.SetDescription(LOCTEXT("DataInterfaceChaos_GetSurfaceType", "Helper function returning the max extent value for a given ..."))
2764 Вызывает OutFunctions.Add(Sig)
2769 Объявляет — FNiagaraFunctionSignature Sig;
2770 Записывает в Sig.Name значение GetCollisionDataName
2771 Записывает в Sig.bMemberFunction значение true
2772 Записывает в Sig.bRequiresContext значение false
2773 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("DestructionData")))
2774 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("ParticleID")))
2775 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("CollisionLocation")))
2776 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("CollisionAccumulatedImpulse")))
2777 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("CollisionNormal")))
2778 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("CollisionVelocity1")))
2779 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("CollisionVelocity2")))
2780 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("CollisionAngularVelocity1")))
2781 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("CollisionAngularVelocity2")))
2782 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetFloatDef(), TEXT("CollisionMass1")))
2783 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetFloatDef(), TEXT("CollisionMass2")))
2784 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetFloatDef(), TEXT("CollisionTime")))
2786 Вызывает Sig.SetDescription(LOCTEXT("DataInterfaceChaos_GetCollisionData", "Helper function returning  ..."))
2788 Вызывает OutFunctions.Add(Sig)
2793 Объявляет — FNiagaraFunctionSignature Sig;
2794 Записывает в Sig.Name значение GetBreakingDataName
2795 Записывает в Sig.bMemberFunction значение true
2796 Записывает в Sig.bRequiresContext значение false
2797 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("DestructionData")))
2798 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("ParticleID")))
2799 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("BreakingLocation")))
2800 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("BreakingVelocity")))
2801 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("BreakingAngularVelocity")))
2802 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetFloatDef(), TEXT("BreakingMass")))
2803 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetFloatDef(), TEXT("BreakingTime")))
2805 Вызывает Sig.SetDescription(LOCTEXT("DataInterfaceChaos_GetBreakingData", "Helper function returning  ..."))
2807 Вызывает OutFunctions.Add(Sig)
2812 Объявляет — FNiagaraFunctionSignature Sig;
2813 Записывает в Sig.Name значение GetTrailingDataName
2814 Записывает в Sig.bMemberFunction значение true
2815 Записывает в Sig.bRequiresContext значение false
2816 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("DestructionData")))
2817 Вызывает Sig.Inputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("ParticleID")))
2818 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("TrailingLocation")))
2819 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("TrailingVelocity")))
2820 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("TrailingAngularVelocity")))
2821 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetFloatDef(), TEXT("TrailingMass")))
2822 Вызывает Sig.Outputs.Add(FNiagaraVariable(FNiagaraTypeDefinition::GetFloatDef(), TEXT("TrailingTime")))
2824 Вызывает Sig.SetDescription(LOCTEXT("DataInterfaceChaos_GetTrailingData", "Helper function returning  ..."))
2826 Вызывает OutFunctions.Add(Sig)
```

<a id="sym-223952"></a>

## DEFINE_NDI_FUNC_BINDER

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 2831 · prototype

```
DEFINE_NDI_FUNC_BINDER(UNiagaraDataInterfaceChaosDestruction,GetPosition)
```

[Одноимённые определения макроса](macros.md#macro-430)

<a id="sym-223953"></a>

## DEFINE_NDI_FUNC_BINDER

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 2832 · prototype

```
DEFINE_NDI_FUNC_BINDER(UNiagaraDataInterfaceChaosDestruction,GetNormal)
```

[Одноимённые определения макроса](macros.md#macro-430)

<a id="sym-223954"></a>

## DEFINE_NDI_FUNC_BINDER

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 2833 · prototype

```
DEFINE_NDI_FUNC_BINDER(UNiagaraDataInterfaceChaosDestruction,GetVelocity)
```

[Одноимённые определения макроса](macros.md#macro-430)

<a id="sym-223955"></a>

## DEFINE_NDI_FUNC_BINDER

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 2834 · prototype

```
DEFINE_NDI_FUNC_BINDER(UNiagaraDataInterfaceChaosDestruction,GetAngularVelocity)
```

[Одноимённые определения макроса](macros.md#macro-430)

<a id="sym-223956"></a>

## DEFINE_NDI_FUNC_BINDER

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 2835 · prototype

```
DEFINE_NDI_FUNC_BINDER(UNiagaraDataInterfaceChaosDestruction,GetExtentMin)
```

[Одноимённые определения макроса](macros.md#macro-430)

<a id="sym-223957"></a>

## DEFINE_NDI_FUNC_BINDER

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 2836 · prototype

```
DEFINE_NDI_FUNC_BINDER(UNiagaraDataInterfaceChaosDestruction,GetExtentMax)
```

[Одноимённые определения макроса](macros.md#macro-430)

<a id="sym-223958"></a>

## DEFINE_NDI_FUNC_BINDER

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 2837 · prototype

```
DEFINE_NDI_FUNC_BINDER(UNiagaraDataInterfaceChaosDestruction,GetVolume)
```

[Одноимённые определения макроса](macros.md#macro-430)

<a id="sym-223959"></a>

## DEFINE_NDI_FUNC_BINDER

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 2838 · prototype

```
DEFINE_NDI_FUNC_BINDER(UNiagaraDataInterfaceChaosDestruction,GetParticleIdsToSpawnAtTime)
```

[Одноимённые определения макроса](macros.md#macro-430)

<a id="sym-223960"></a>

## DEFINE_NDI_FUNC_BINDER

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 2839 · prototype

```
DEFINE_NDI_FUNC_BINDER(UNiagaraDataInterfaceChaosDestruction,GetPointType)
```

[Одноимённые определения макроса](macros.md#macro-430)

<a id="sym-223961"></a>

## DEFINE_NDI_FUNC_BINDER

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 2840 · prototype

```
DEFINE_NDI_FUNC_BINDER(UNiagaraDataInterfaceChaosDestruction,GetColor)
```

[Одноимённые определения макроса](macros.md#macro-430)

<a id="sym-223962"></a>

## DEFINE_NDI_FUNC_BINDER

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 2841 · prototype

```
DEFINE_NDI_FUNC_BINDER(UNiagaraDataInterfaceChaosDestruction,GetSolverTime)
```

[Одноимённые определения макроса](macros.md#macro-430)

<a id="sym-223963"></a>

## DEFINE_NDI_FUNC_BINDER

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 2842 · prototype

```
DEFINE_NDI_FUNC_BINDER(UNiagaraDataInterfaceChaosDestruction,GetDensity)
```

[Одноимённые определения макроса](macros.md#macro-430)

<a id="sym-223964"></a>

## DEFINE_NDI_FUNC_BINDER

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 2843 · prototype

```
DEFINE_NDI_FUNC_BINDER(UNiagaraDataInterfaceChaosDestruction,GetFriction)
```

[Одноимённые определения макроса](macros.md#macro-430)

<a id="sym-223965"></a>

## DEFINE_NDI_FUNC_BINDER

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 2844 · prototype

```
DEFINE_NDI_FUNC_BINDER(UNiagaraDataInterfaceChaosDestruction,GetRestitution)
```

[Одноимённые определения макроса](macros.md#macro-430)

<a id="sym-223966"></a>

## DEFINE_NDI_FUNC_BINDER

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 2845 · prototype

```
DEFINE_NDI_FUNC_BINDER(UNiagaraDataInterfaceChaosDestruction,GetTransform)
```

[Одноимённые определения макроса](macros.md#macro-430)

<a id="sym-223967"></a>

## DEFINE_NDI_FUNC_BINDER

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 2846 · prototype

```
DEFINE_NDI_FUNC_BINDER(UNiagaraDataInterfaceChaosDestruction,GetSize)
```

[Одноимённые определения макроса](macros.md#macro-430)

<a id="sym-223968"></a>

## DEFINE_NDI_FUNC_BINDER

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 2847 · prototype

```
DEFINE_NDI_FUNC_BINDER(UNiagaraDataInterfaceChaosDestruction,GetSurfaceType)
```

[Одноимённые определения макроса](macros.md#macro-430)

<a id="sym-223969"></a>

## DEFINE_NDI_FUNC_BINDER

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 2848 · prototype

```
DEFINE_NDI_FUNC_BINDER(UNiagaraDataInterfaceChaosDestruction,GetCollisionData)
```

[Одноимённые определения макроса](macros.md#macro-430)

<a id="sym-223970"></a>

## DEFINE_NDI_FUNC_BINDER

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 2849 · prototype

```
DEFINE_NDI_FUNC_BINDER(UNiagaraDataInterfaceChaosDestruction,GetBreakingData)
```

[Одноимённые определения макроса](macros.md#macro-430)

<a id="sym-223971"></a>

## DEFINE_NDI_FUNC_BINDER

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 2850 · prototype

```
DEFINE_NDI_FUNC_BINDER(UNiagaraDataInterfaceChaosDestruction,GetTrailingData)
```

[Одноимённые определения макроса](macros.md#macro-430)

<a id="sym-223972"></a>

## UNiagaraDataInterfaceChaosDestruction::GetVMExternalFunction

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 2852 · function

```
void UNiagaraDataInterfaceChaosDestruction::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

AST · строки 2852–2943

```
2854 Объявляет — using namespace NDIChaosDestructionLocal;
2856 Если (BindingInfo.Name == GetPositionName && BindingInfo.GetNumInputs() == 2 && BindingInfo.GetNumOutputs() == 3)
2858   Вызывает TNDIParamBinder<1, int32, NDI_FUNC_BINDER(UNiagaraDataInterfaceChaosDestruction, GetPosition)>::Bind(this, BindingInfo, InstanceData, OutFunc)
2860 Иначе
2860   Если (BindingInfo.Name == GetNormalName && BindingInfo.GetNumInputs() == 2 && BindingInfo.GetNumOutputs() == 3)
2862     Вызывает TNDIParamBinder<1, int32, NDI_FUNC_BINDER(UNiagaraDataInterfaceChaosDestruction, GetNormal)>::Bind(this, BindingInfo, InstanceData, OutFunc)
2864   Иначе
2864     Если (BindingInfo.Name == GetVelocityName && BindingInfo.GetNumInputs() == 2 && BindingInfo.GetNumOutputs() == 3)
2866       Вызывает TNDIParamBinder<1, int32, NDI_FUNC_BINDER(UNiagaraDataInterfaceChaosDestruction, GetVelocity)>::Bind(this, BindingInfo, InstanceData, OutFunc)
2868     Иначе
2868       Если (BindingInfo.Name == GetAngularVelocityName && BindingInfo.GetNumInputs() == 2 && BindingInfo.GetNumOutputs() == 3)
2870         Вызывает TNDIParamBinder<1, int32, NDI_FUNC_BINDER(UNiagaraDataInterfaceChaosDestruction, GetAngularVelocity)>::Bind(this, BindingInfo, InstanceData, OutFunc)
2872       Иначе
2872         Если (BindingInfo.Name == GetExtentMinName && BindingInfo.GetNumInputs() == 2 && BindingInfo.GetNumOutputs() == 1)
2874           Вызывает TNDIParamBinder<1, int32, NDI_FUNC_BINDER(UNiagaraDataInterfaceChaosDestruction, GetExtentMin)>::Bind(this, BindingInfo, InstanceData, OutFunc)
2876         Иначе
2876           Если (BindingInfo.Name == GetExtentMaxName && BindingInfo.GetNumInputs() == 2 && BindingInfo.GetNumOutputs() == 1)
2878             Вызывает TNDIParamBinder<1, int32, NDI_FUNC_BINDER(UNiagaraDataInterfaceChaosDestruction, GetExtentMax)>::Bind(this, BindingInfo, InstanceData, OutFunc)
2880           Иначе
2880             Если (BindingInfo.Name == GetVolumeName && BindingInfo.GetNumInputs() == 2 && BindingInfo.GetNumOutputs() == 1)
2882               Вызывает TNDIParamBinder<1, int32, NDI_FUNC_BINDER(UNiagaraDataInterfaceChaosDestruction, GetVolume)>::Bind(this, BindingInfo, InstanceData, OutFunc)
2884             Иначе
2884               Если (BindingInfo.Name == GetParticleIdsToSpawnAtTimeName && BindingInfo.GetNumInputs() == 2 && BindingInfo.GetNumOutputs() == 3)
2886                 Вызывает TNDIParamBinder<1, float, NDI_FUNC_BINDER(UNiagaraDataInterfaceChaosDestruction, GetParticleIdsToSpawnAtTime)>::Bind(this, BindingInfo, InstanceData, OutFunc)
2888               Иначе
2888                 Если (BindingInfo.Name == GetPointTypeName && BindingInfo.GetNumInputs() == 2 && BindingInfo.GetNumOutputs() == 1)
2890                   Вызывает TNDIParamBinder<1, int32, NDI_FUNC_BINDER(UNiagaraDataInterfaceChaosDestruction, GetPointType)>::Bind(this, BindingInfo, InstanceData, OutFunc)
2892                 Иначе
2892                   Если (BindingInfo.Name == GetColorName && BindingInfo.GetNumInputs() == 2 && BindingInfo.GetNumOutputs() == 4)
2894                     Вызывает TNDIParamBinder<1, int32, NDI_FUNC_BINDER(UNiagaraDataInterfaceChaosDestruction, GetColor)>::Bind(this, BindingInfo, InstanceData, OutFunc)
2896                   Иначе
2896                     Если (BindingInfo.Name == GetSolverTimeName && BindingInfo.GetNumInputs() == 1 && BindingInfo.GetNumOutputs() == 1)
2898                       Вызывает TNDIParamBinder<1, int32, NDI_FUNC_BINDER(UNiagaraDataInterfaceChaosDestruction, GetSolverTime)>::Bind(this, BindingInfo, InstanceData, OutFunc)
2900                     Иначе
2900                       Если (BindingInfo.Name == GetDensityName && BindingInfo.GetNumInputs() == 2 && BindingInfo.GetNumOutputs() == 1)
2902                         Вызывает TNDIParamBinder<1, int32, NDI_FUNC_BINDER(UNiagaraDataInterfaceChaosDestruction, GetDensity)>::Bind(this, BindingInfo, InstanceData, OutFunc)
2904                       Иначе
2904                         Если (BindingInfo.Name == GetFrictionName && BindingInfo.GetNumInputs() == 2 && BindingInfo.GetNumOutputs() == 1)
2906                           Вызывает TNDIParamBinder<1, int32, NDI_FUNC_BINDER(UNiagaraDataInterfaceChaosDestruction, GetFriction)>::Bind(this, BindingInfo, InstanceData, OutFunc)
2908                         Иначе
2908                           Если (BindingInfo.Name == GetRestitutionName && BindingInfo.GetNumInputs() == 2 && BindingInfo.GetNumOutputs() == 1)
2910                             Вызывает TNDIParamBinder<1, int32, NDI_FUNC_BINDER(UNiagaraDataInterfaceChaosDestruction, GetRestitution)>::Bind(this, BindingInfo, InstanceData, OutFunc)
2912                           Иначе
2912                             Если (BindingInfo.Name == GetTransformName && BindingInfo.GetNumInputs() == 2 && BindingInfo.GetNumOutputs() == 10)
2914                               Вызывает TNDIParamBinder<1, int32, NDI_FUNC_BINDER(UNiagaraDataInterfaceChaosDestruction, GetTransform)>::Bind(this, BindingInfo, InstanceData, OutFunc)
2916                             Иначе
2916                               Если (BindingInfo.Name == GetSizeName && BindingInfo.GetNumInputs() == 2 && BindingInfo.GetNumOutputs() == 3)
2918                                 Вызывает TNDIParamBinder<1, int32, NDI_FUNC_BINDER(UNiagaraDataInterfaceChaosDestruction, GetSize)>::Bind(this, BindingInfo, InstanceData, OutFunc)
2920                               Иначе
2920                                 Если (BindingInfo.Name == GetSurfaceTypeName && BindingInfo.GetNumInputs() == 2 && BindingInfo.GetNumOutputs() == 1)
2922                                   Вызывает TNDIParamBinder<1, int32, NDI_FUNC_BINDER(UNiagaraDataInterfaceChaosDestruction, GetSurfaceType)>::Bind(this, BindingInfo, InstanceData, OutFunc)
2924                                 Иначе
2924                                   Если (BindingInfo.Name == GetCollisionDataName && BindingInfo.GetNumInputs() == 2 && BindingInfo.GetNumOutputs() == 24)
2926                                     Вызывает TNDIParamBinder<1, int32, NDI_FUNC_BINDER(UNiagaraDataInterfaceChaosDestruction, GetCollisionData)>::Bind(this, BindingInfo, InstanceData, OutFunc)
2928                                   Иначе
2928                                     Если (BindingInfo.Name == GetBreakingDataName && BindingInfo.GetNumInputs() == 2 && BindingInfo.GetNumOutputs() == 11)
2930                                       Вызывает TNDIParamBinder<1, int32, NDI_FUNC_BINDER(UNiagaraDataInterfaceChaosDestruction, GetBreakingData)>::Bind(this, BindingInfo, InstanceData, OutFunc)
2932                                     Иначе
2932                                       Если (BindingInfo.Name == GetTrailingDataName && BindingInfo.GetNumInputs() == 2 && BindingInfo.GetNumOutputs() == 11)
2934                                         Вызывает TNDIParamBinder<1, int32, NDI_FUNC_BINDER(UNiagaraDataInterfaceChaosDestruction, GetTrailingData)>::Bind(this, BindingInfo, InstanceData, OutFunc)
2936                                       Иначе
2938                                         Вызывает UE_LOGF(LogTemp, Error, "Could not find data interface function:\n\tName: %ls\n\tInputs: %i\n\tOutputs: %i", *BindingInfo.Name.ToString(), BindingInfo.GetNumInputs(), BindingInfo.GetNumOutputs())
2941                                         Записывает в OutFunc значение FVMExternalFunction()
```

<a id="sym-223973"></a>

## UNiagaraDataInterfaceChaosDestruction::GetPosition

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 2946 · function

```
void UNiagaraDataInterfaceChaosDestruction::GetPosition(FVectorVMExternalFunctionContext & Context)
```

AST · строки 2946–2959

```
2948 Объявляет — VectorVM::FUserPtrHandler<FNDIChaosDestruction_InstanceData> InstData(Context);
2949 Объявляет — ParticleIDParamType ParticleIDParam(Context);
2950 Объявляет — FNDIOutputParam<FVector3f> OutSample(Context);
2952 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
2954   Объявляет — const int32 ParticleID = ParticleIDParam.GetAndAdvance() - (LastSpawnedPointID + 1);
2956   Объявляет — const FVector3f Sample = InstData->PositionArray.IsValidIndex(ParticleID) ? (FVector3f)InstData->PositionArray[ParticleID] : FVector3f::Zero();
2957   Вызывает OutSample.SetAndAdvance(Sample)
```

<a id="sym-223974"></a>

## UNiagaraDataInterfaceChaosDestruction::GetNormal

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 2962 · function

```
void UNiagaraDataInterfaceChaosDestruction::GetNormal(FVectorVMExternalFunctionContext & Context)
```

AST · строки 2962–2974

```
2964 Объявляет — VectorVM::FUserPtrHandler<FNDIChaosDestruction_InstanceData> InstData(Context);
2965 Объявляет — ParticleIDParamType ParticleIDParam(Context);
2966 Объявляет — FNDIOutputParam<FVector3f> OutSample(Context);
2968 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
2970   Объявляет — const int32 ParticleID = ParticleIDParam.GetAndAdvance() - (LastSpawnedPointID + 1);
2971   Объявляет — const FVector3f Sample = InstData->IncomingNormalArray.IsValidIndex(ParticleID) ? (FVector3f)InstData->IncomingNormalArray[ParticleID] : FVector3f::Zero();
2972   Вызывает OutSample.SetAndAdvance(Sample)
```

<a id="sym-223975"></a>

## UNiagaraDataInterfaceChaosDestruction::GetVelocity

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 2977 · function

```
void UNiagaraDataInterfaceChaosDestruction::GetVelocity(FVectorVMExternalFunctionContext & Context)
```

AST · строки 2977–2989

```
2979 Объявляет — VectorVM::FUserPtrHandler<FNDIChaosDestruction_InstanceData> InstData(Context);
2980 Объявляет — ParticleIDParamType ParticleIDParam(Context);
2981 Объявляет — FNDIOutputParam<FVector3f> OutSample(Context);
2983 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
2985   Объявляет — const int32 ParticleID = ParticleIDParam.GetAndAdvance() - (LastSpawnedPointID + 1);
2986   Объявляет — const FVector3f Sample = InstData->VelocityArray.IsValidIndex(ParticleID) ? (FVector3f)InstData->VelocityArray[ParticleID] : FVector3f::Zero();
2987   Вызывает OutSample.SetAndAdvance(Sample)
```

<a id="sym-223976"></a>

## UNiagaraDataInterfaceChaosDestruction::GetAngularVelocity

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 2992 · function

```
void UNiagaraDataInterfaceChaosDestruction::GetAngularVelocity(FVectorVMExternalFunctionContext & Context)
```

AST · строки 2992–3004

```
2994 Объявляет — VectorVM::FUserPtrHandler<FNDIChaosDestruction_InstanceData> InstData(Context);
2995 Объявляет — ParticleIDParamType ParticleIDParam(Context);
2996 Объявляет — FNDIOutputParam<FVector3f> OutSample(Context);
2998 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
3000   Объявляет — const int32 ParticleID = ParticleIDParam.GetAndAdvance() - (LastSpawnedPointID + 1);
3001   Объявляет — const FVector3f Sample = InstData->IncomingAngularVelocity1Array.IsValidIndex(ParticleID) ? (FVector3f)InstData->IncomingAngularVelocity1Array[ParticleID] : FVector3f::Zero();
3002   Вызывает OutSample.SetAndAdvance(Sample)
```

<a id="sym-223977"></a>

## UNiagaraDataInterfaceChaosDestruction::GetExtentMin

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 3007 · function

```
void UNiagaraDataInterfaceChaosDestruction::GetExtentMin(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3007–3019

```
3009 Объявляет — VectorVM::FUserPtrHandler<FNDIChaosDestruction_InstanceData> InstData(Context);
3010 Объявляет — ParticleIDParamType ParticleIDParam(Context);
3011 Объявляет — FNDIOutputParam<float> OutSample(Context);
3013 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
3015   Объявляет — const int32 ParticleID = ParticleIDParam.GetAndAdvance() - (LastSpawnedPointID + 1);
3016   Объявляет — const float Sample = InstData->ExtentMinArray.IsValidIndex(ParticleID) ? InstData->ExtentMinArray[ParticleID] : 0.0f;
3017   Вызывает OutSample.SetAndAdvance(Sample)
```

<a id="sym-223978"></a>

## UNiagaraDataInterfaceChaosDestruction::GetExtentMax

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 3022 · function

```
void UNiagaraDataInterfaceChaosDestruction::GetExtentMax(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3022–3034

```
3024 Объявляет — VectorVM::FUserPtrHandler<FNDIChaosDestruction_InstanceData> InstData(Context);
3025 Объявляет — ParticleIDParamType ParticleIDParam(Context);
3026 Объявляет — FNDIOutputParam<float> OutSample(Context);
3028 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
3030   Объявляет — const int32 ParticleID = ParticleIDParam.GetAndAdvance() - (LastSpawnedPointID + 1);
3031   Объявляет — const float Sample = InstData->ExtentMaxArray.IsValidIndex(ParticleID) ? InstData->ExtentMaxArray[ParticleID] : 0.0f;
3032   Вызывает OutSample.SetAndAdvance(Sample)
```

<a id="sym-223979"></a>

## UNiagaraDataInterfaceChaosDestruction::GetVolume

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 3037 · function

```
void UNiagaraDataInterfaceChaosDestruction::GetVolume(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3037–3049

```
3039 Объявляет — VectorVM::FUserPtrHandler<FNDIChaosDestruction_InstanceData> InstData(Context);
3040 Объявляет — ParticleIDParamType ParticleIDParam(Context);
3041 Объявляет — FNDIOutputParam<float> OutSample(Context);
3043 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
3045   Объявляет — const int32 ParticleID = ParticleIDParam.GetAndAdvance() - (LastSpawnedPointID + 1);
3046   Объявляет — const float Sample = InstData->VolumeArray.IsValidIndex(ParticleID) ? InstData->VolumeArray[ParticleID] : 0.0f;
3047   Вызывает OutSample.SetAndAdvance(Sample)
```

<a id="sym-223980"></a>

## UNiagaraDataInterfaceChaosDestruction::GetParticleIdsToSpawnAtTime

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 3052 · function

```
void UNiagaraDataInterfaceChaosDestruction::GetParticleIdsToSpawnAtTime(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3052–3076

```
3054 Объявляет — VectorVM::FUserPtrHandler<FNDIChaosDestruction_InstanceData> InstData(Context);
3055 Объявляет — TimeParamType TimeParam(Context);
3056 Объявляет — FNDIOutputParam<int32> OutMinValue(Context);
3057 Объявляет — FNDIOutputParam<int32> OutMaxValue(Context);
3058 Объявляет — FNDIOutputParam<int32> OutCountValue(Context);
3060 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
3062   Если (DoSpawn && ShouldSpawn && InstData->PositionArray.Num())
3064     Вызывает OutMinValue.SetAndAdvance(LastSpawnedPointID + 1)
3065     Вызывает OutMaxValue.SetAndAdvance(LastSpawnedPointID + InstData->PositionArray.Num())
3066     Вызывает OutCountValue.SetAndAdvance(InstData->PositionArray.Num())
3069   Иначе
3071     Вызывает OutMinValue.SetAndAdvance(0)
3072     Вызывает OutMaxValue.SetAndAdvance(0)
3073     Вызывает OutCountValue.SetAndAdvance(0)
```

<a id="sym-223981"></a>

## UNiagaraDataInterfaceChaosDestruction::GetPointType

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 3079 · function

```
void UNiagaraDataInterfaceChaosDestruction::GetPointType(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3079–3102

```
3081 Объявляет — VectorVM::FUserPtrHandler<FNDIChaosDestruction_InstanceData> InstData(Context);
3082 Объявляет — ParticleIDParamType ParticleIDParam(Context);
3083 Объявляет — FNDIOutputParam<int32> OutSample(Context);
3085 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
3100   Вызывает OutSample.SetAndAdvance(0)
```

<a id="sym-223982"></a>

## UNiagaraDataInterfaceChaosDestruction::GetColor

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 3105 · function

```
void UNiagaraDataInterfaceChaosDestruction::GetColor(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3105–3117

```
3107 Объявляет — VectorVM::FUserPtrHandler<FNDIChaosDestruction_InstanceData> InstData(Context);
3108 Объявляет — ParticleIDParamType ParticleIDParam(Context);
3109 Объявляет — FNDIOutputParam<FLinearColor> OutSample(Context);
3111 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
3113   Объявляет — const int32 ParticleID = ParticleIDParam.GetAndAdvance() - (LastSpawnedPointID + 1);
3114   Объявляет — const FLinearColor Sample = InstData->ColorArray.IsValidIndex(ParticleID) ? InstData->ColorArray[ParticleID] : FLinearColor::White;
3115   Вызывает OutSample.SetAndAdvance(Sample)
```

<a id="sym-223983"></a>

## UNiagaraDataInterfaceChaosDestruction::GetSolverTime

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 3120 · function

```
void UNiagaraDataInterfaceChaosDestruction::GetSolverTime(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3120–3129

```
3122 Объявляет — VectorVM::FUserPtrHandler<FNDIChaosDestruction_InstanceData> InstData(Context);
3123 Объявляет — FNDIOutputParam<float> OutValue(Context);
3125 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
3127   Вызывает OutValue.SetAndAdvance(SolverTime)
```

<a id="sym-223984"></a>

## UNiagaraDataInterfaceChaosDestruction::GetDensity

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 3132 · function

```
void UNiagaraDataInterfaceChaosDestruction::GetDensity(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3132–3144

```
3134 Объявляет — VectorVM::FUserPtrHandler<FNDIChaosDestruction_InstanceData> InstData(Context);
3135 Объявляет — ParticleIDParamType ParticleIDParam(Context);
3136 Объявляет — FNDIOutputParam<float> OutSample(Context);
3138 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
3140   Объявляет — const int32 ParticleID = ParticleIDParam.GetAndAdvance() - (LastSpawnedPointID + 1);
3141   Объявляет — const float Sample = InstData->DensityArray.IsValidIndex(ParticleID) ? InstData->DensityArray[ParticleID] : 0.0f;
3142   Вызывает OutSample.SetAndAdvance(Sample)
```

<a id="sym-223985"></a>

## UNiagaraDataInterfaceChaosDestruction::GetFriction

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 3147 · function

```
void UNiagaraDataInterfaceChaosDestruction::GetFriction(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3147–3159

```
3149 Объявляет — VectorVM::FUserPtrHandler<FNDIChaosDestruction_InstanceData> InstData(Context);
3150 Объявляет — ParticleIDParamType ParticleIDParam(Context);
3151 Объявляет — FNDIOutputParam<float> OutSample(Context);
3153 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
3155   Объявляет — const int32 ParticleID = ParticleIDParam.GetAndAdvance() - (LastSpawnedPointID + 1);
3156   Объявляет — const float Sample = InstData->FrictionArray.IsValidIndex(ParticleID) ? InstData->FrictionArray[ParticleID] : 0.0f;
3157   Вызывает OutSample.SetAndAdvance(Sample)
```

<a id="sym-223986"></a>

## UNiagaraDataInterfaceChaosDestruction::GetRestitution

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 3162 · function

```
void UNiagaraDataInterfaceChaosDestruction::GetRestitution(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3162–3174

```
3164 Объявляет — VectorVM::FUserPtrHandler<FNDIChaosDestruction_InstanceData> InstData(Context);
3165 Объявляет — ParticleIDParamType ParticleIDParam(Context);
3166 Объявляет — FNDIOutputParam<float> OutSample(Context);
3168 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
3170   Объявляет — const int32 ParticleID = ParticleIDParam.GetAndAdvance() - (LastSpawnedPointID + 1);
3171   Объявляет — const float Sample = InstData->RestitutionArray.IsValidIndex(ParticleID) ? InstData->RestitutionArray[ParticleID] : 0.0f;
3172   Вызывает OutSample.SetAndAdvance(Sample)
```

<a id="sym-223987"></a>

## UNiagaraDataInterfaceChaosDestruction::GetTransform

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 3177 · function

```
void UNiagaraDataInterfaceChaosDestruction::GetTransform(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3177–3202

```
3179 Объявляет — VectorVM::FUserPtrHandler<FNDIChaosDestruction_InstanceData> InstData(Context);
3180 Объявляет — ParticleIDParamType ParticleIDParam(Context);
3181 Объявляет — FNDIOutputParam<FVector3f> OutTranslation(Context);
3182 Объявляет — FNDIOutputParam<FQuat4f> OutRotation(Context);
3183 Объявляет — FNDIOutputParam<FVector3f> OutScale(Context);
3185 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
3187   Объявляет — const int32 ParticleID = ParticleIDParam.GetAndAdvance() - (LastSpawnedPointID + 1);
3188   Если (InstData->TransformTranslationArray.IsValidIndex(ParticleID))
3191     Вызывает OutTranslation.SetAndAdvance((FVector3f)InstData->TransformTranslationArray[ParticleID])
3192     Вызывает OutRotation.SetAndAdvance((FQuat4f)InstData->TransformRotationArray[ParticleID])
3193     Вызывает OutScale.SetAndAdvance((FVector3f)InstData->TransformScaleArray[ParticleID])
3195   Иначе
3197     Вызывает OutTranslation.SetAndAdvance(FVector3f::Zero())
3198     Вызывает OutRotation.SetAndAdvance(FQuat4f::Identity)
3199     Вызывает OutScale.SetAndAdvance(FVector3f(1.0f, 1.0f, 1.0f))
```

<a id="sym-223988"></a>

## UNiagaraDataInterfaceChaosDestruction::GetSize

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 3205 · function

```
void UNiagaraDataInterfaceChaosDestruction::GetSize(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3205–3217

```
3207 Объявляет — VectorVM::FUserPtrHandler<FNDIChaosDestruction_InstanceData> InstData(Context);
3208 Объявляет — ParticleIDParamType ParticleIDParam(Context);
3209 Объявляет — FNDIOutputParam<FVector3f> OutSize(Context);
3211 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
3213   Объявляет — const int32 ParticleID = ParticleIDParam.GetAndAdvance() - (LastSpawnedPointID + 1);
3214   Объявляет — const FVector3f Size = InstData->BoundsArray.IsValidIndex(ParticleID) ? (FVector3f)InstData->BoundsArray[ParticleID] : FVector3f::Zero();
3215   Вызывает OutSize.SetAndAdvance(Size)
```

<a id="sym-223989"></a>

## UNiagaraDataInterfaceChaosDestruction::GetSurfaceType

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 3220 · function

```
void UNiagaraDataInterfaceChaosDestruction::GetSurfaceType(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3220–3232

```
3222 Объявляет — VectorVM::FUserPtrHandler<FNDIChaosDestruction_InstanceData> InstData(Context);
3223 Объявляет — ParticleIDParamType ParticleIDParam(Context);
3224 Объявляет — FNDIOutputParam<int32> OutValue(Context);
3226 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
3228   Объявляет — const int32 ParticleID = ParticleIDParam.GetAndAdvance() - (LastSpawnedPointID + 1);
3229   Объявляет — const int32 Value = InstData->SurfaceTypeArray.IsValidIndex(ParticleID) ? InstData->SurfaceTypeArray[ParticleID] : 0;
3230   Вызывает OutValue.SetAndAdvance(Value)
```

<a id="sym-223990"></a>

## UNiagaraDataInterfaceChaosDestruction::GetCollisionData

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 3235 · function

```
void UNiagaraDataInterfaceChaosDestruction::GetCollisionData(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3235–3266

```
3237 Объявляет — VectorVM::FUserPtrHandler<FNDIChaosDestruction_InstanceData> InstData(Context);
3238 Объявляет — ParticleIDParamType ParticleIDParam(Context);
3239 Объявляет — FNDIOutputParam<FVector3f> OutLocation(Context);
3240 Объявляет — FNDIOutputParam<FVector3f> OutAccumulatedImpulse(Context);
3241 Объявляет — FNDIOutputParam<FVector3f> OutNormal(Context);
3242 Объявляет — FNDIOutputParam<FVector3f> OutVelocity1(Context);
3243 Объявляет — FNDIOutputParam<FVector3f> OutVelocity2(Context);
3244 Объявляет — FNDIOutputParam<FVector3f> OutAngularVelocity1(Context);
3245 Объявляет — FNDIOutputParam<FVector3f> OutAngularVelocity2(Context);
3246 Объявляет — FNDIOutputParam<float> OutMass1(Context);
3247 Объявляет — FNDIOutputParam<float> OutMass2(Context);
3248 Объявляет — FNDIOutputParam<float> OutTime(Context);
3250 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
3252   Объявляет — const int32 ParticleID = ParticleIDParam.GetAndAdvance() - (LastSpawnedPointID + 1);
3255   Вызывает OutLocation.SetAndAdvance(InstData->IncomingLocationArray.IsValidIndex(ParticleID) ? (FVector3f)InstData->IncomingLocationArray[ParticleID] : FVector3f::Zero())
3256   Вызывает OutAccumulatedImpulse.SetAndAdvance(InstData->IncomingAccumulatedImpulseArray.IsValidIndex(ParticleID) ? (FVector3f)InstData->IncomingAccumulatedImpulseArray[ParticleID] : FVector3f::Zero())
3257   Вызывает OutNormal.SetAndAdvance(InstData->IncomingNormalArray.IsValidIndex(ParticleID) ? (FVector3f)InstData->IncomingNormalArray[ParticleID] : FVector3f::Zero())
3258   Вызывает OutVelocity1.SetAndAdvance(InstData->IncomingVelocity1Array.IsValidIndex(ParticleID) ? (FVector3f)InstData->IncomingVelocity1Array[ParticleID] : FVector3f::Zero())
3259   Вызывает OutVelocity2.SetAndAdvance(InstData->IncomingVelocity2Array.IsValidIndex(ParticleID) ? (FVector3f)InstData->IncomingVelocity2Array[ParticleID] : FVector3f::Zero())
3260   Вызывает OutAngularVelocity1.SetAndAdvance(InstData->IncomingAngularVelocity1Array.IsValidIndex(ParticleID) ? (FVector3f)InstData->IncomingAngularVelocity1Array[ParticleID] : FVector3f::Zero())
3261   Вызывает OutAngularVelocity2.SetAndAdvance(InstData->IncomingAngularVelocity2Array.IsValidIndex(ParticleID) ? (FVector3f)InstData->IncomingAngularVelocity2Array[ParticleID] : FVector3f::Zero())
3262   Вызывает OutMass1.SetAndAdvance(InstData->IncomingMass1Array.IsValidIndex(ParticleID) ? InstData->IncomingMass1Array[ParticleID] : 0.0f)
3263   Вызывает OutMass2.SetAndAdvance(InstData->IncomingMass2Array.IsValidIndex(ParticleID) ? InstData->IncomingMass2Array[ParticleID] : 0.0f)
3264   Вызывает OutTime.SetAndAdvance(InstData->IncomingTimeArray.IsValidIndex(ParticleID) ? InstData->IncomingTimeArray[ParticleID] : 0.0f)
```

<a id="sym-223991"></a>

## UNiagaraDataInterfaceChaosDestruction::GetBreakingData

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 3269 · function

```
void UNiagaraDataInterfaceChaosDestruction::GetBreakingData(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3269–3289

```
3271 Объявляет — VectorVM::FUserPtrHandler<FNDIChaosDestruction_InstanceData> InstData(Context);
3272 Объявляет — ParticleIDParamType ParticleIDParam(Context);
3273 Объявляет — FNDIOutputParam<FVector3f> OutLocation(Context);
3274 Объявляет — FNDIOutputParam<FVector3f> OutVelocity(Context);
3275 Объявляет — FNDIOutputParam<FVector3f> OutAngularVelocity(Context);
3276 Объявляет — FNDIOutputParam<float> OutMass(Context);
3277 Объявляет — FNDIOutputParam<float> OutTime(Context);
3279 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
3281   Объявляет — const int32 ParticleID = ParticleIDParam.GetAndAdvance() - (LastSpawnedPointID + 1);
3283   Вызывает OutLocation.SetAndAdvance(InstData->IncomingLocationArray.IsValidIndex(ParticleID) ? (FVector3f)InstData->IncomingLocationArray[ParticleID] : FVector3f::Zero())
3284   Вызывает OutVelocity.SetAndAdvance(InstData->IncomingVelocity1Array.IsValidIndex(ParticleID) ? (FVector3f)InstData->IncomingVelocity1Array[ParticleID] : FVector3f::Zero())
3285   Вызывает OutAngularVelocity.SetAndAdvance(InstData->IncomingAngularVelocity1Array.IsValidIndex(ParticleID) ? (FVector3f)InstData->IncomingAngularVelocity1Array[ParticleID] : FVector3f::Zero())
3286   Вызывает OutMass.SetAndAdvance(InstData->IncomingMass1Array.IsValidIndex(ParticleID) ? InstData->IncomingMass1Array[ParticleID] : 0.0f)
3287   Вызывает OutTime.SetAndAdvance(InstData->IncomingTimeArray.IsValidIndex(ParticleID) ? InstData->IncomingTimeArray[ParticleID] : 0.0f)
```

<a id="sym-223992"></a>

## UNiagaraDataInterfaceChaosDestruction::GetTrailingData

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 3292 · function

```
void UNiagaraDataInterfaceChaosDestruction::GetTrailingData(FVectorVMExternalFunctionContext & Context)
```

AST · строки 3292–3312

```
3294 Объявляет — VectorVM::FUserPtrHandler<FNDIChaosDestruction_InstanceData> InstData(Context);
3295 Объявляет — ParticleIDParamType ParticleIDParam(Context);
3296 Объявляет — FNDIOutputParam<FVector3f> OutLocation(Context);
3297 Объявляет — FNDIOutputParam<FVector3f> OutVelocity(Context);
3298 Объявляет — FNDIOutputParam<FVector3f> OutAngularVelocity(Context);
3299 Объявляет — FNDIOutputParam<float> OutMass(Context);
3300 Объявляет — FNDIOutputParam<float> OutTime(Context);
3302 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
3304   Объявляет — const int32 ParticleID = ParticleIDParam.GetAndAdvance() - (LastSpawnedPointID + 1);
3306   Вызывает OutLocation.SetAndAdvance(InstData->IncomingLocationArray.IsValidIndex(ParticleID) ? (FVector3f)InstData->IncomingLocationArray[ParticleID] : FVector3f::Zero())
3307   Вызывает OutVelocity.SetAndAdvance(InstData->IncomingVelocity1Array.IsValidIndex(ParticleID) ? (FVector3f)InstData->IncomingVelocity1Array[ParticleID] : FVector3f::Zero())
3308   Вызывает OutAngularVelocity.SetAndAdvance(InstData->IncomingAngularVelocity1Array.IsValidIndex(ParticleID) ? (FVector3f)InstData->IncomingAngularVelocity1Array[ParticleID] : FVector3f::Zero())
3309   Вызывает OutMass.SetAndAdvance(InstData->IncomingMass1Array.IsValidIndex(ParticleID) ? InstData->IncomingMass1Array[ParticleID] : 0.0f)
3310   Вызывает OutTime.SetAndAdvance(InstData->IncomingTimeArray.IsValidIndex(ParticleID) ? InstData->IncomingTimeArray[ParticleID] : 0.0f)
```

<a id="sym-223993"></a>

## UNiagaraDataInterfaceChaosDestruction::AppendCompileHash

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 3318 · function

```
bool UNiagaraDataInterfaceChaosDestruction::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

AST · строки 3318–3324

```
3320 Объявляет — bool bSuccess = Super::AppendCompileHash(InVisitor);
3321 Обновляет bSuccess операцией &= с InVisitor->UpdateShaderFile(NDIChaosDestructionLocal::TemplateShaderFilePath)
3322 Обновляет bSuccess операцией &= с InVisitor->UpdateShaderParameters<NDIChaosDestructionLocal::FShaderParameters>()
3323 Возвращает bSuccess
```

<a id="sym-223994"></a>

## UNiagaraDataInterfaceChaosDestruction::GetParameterDefinitionHLSL

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 3326 · function

```
void UNiagaraDataInterfaceChaosDestruction::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

AST · строки 3326–3330

```
3328 Объявляет — const TMap<FString, FStringFormatArg> TemplateArgs = { {TEXT("ParameterName"), ParamInfo.DataInterfaceHLSLSymbol}, };
3329 Вызывает AppendTemplateHLSL(OutHLSL, NDIChaosDestructionLocal::TemplateShaderFilePath, TemplateArgs)
```

<a id="sym-223995"></a>

## UNiagaraDataInterfaceChaosDestruction::GetFunctionHLSL

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 3332 · function

```
bool UNiagaraDataInterfaceChaosDestruction::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

AST · строки 3332–3361

```
3334 Объявляет — using namespace NDIChaosDestructionLocal;
3336 Объявляет — static const TSet<FName> ValidGpuFunction = { GetPositionName, GetNormalName, GetVelocityName, GetAngularVelocityName, GetExtentMinName, GetExtentMaxName, GetVolumeName, GetParticleIdsToSpawnAtTimeName, GetPointTypeName, GetColorName, GetSolverTimeName, GetDensityName, GetFrictionName, GetRestitutionName, GetTransformName, GetSizeName, GetSurfaceTypeName, GetCollisionDataName, GetBreakingDataName, GetTrailingDataName, };
3360 Возвращает ValidGpuFunction.Contains(FunctionInfo.DefinitionName)
```

<a id="sym-223996"></a>

## UNiagaraDataInterfaceChaosDestruction::BuildShaderParameters

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 3364 · function

```
void UNiagaraDataInterfaceChaosDestruction::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

AST · строки 3364–3367

```
3366 Вызывает ShaderParametersBuilder.AddNestedStruct<NDIChaosDestructionLocal::FShaderParameters>()
```

<a id="sym-223997"></a>

## UNiagaraDataInterfaceChaosDestruction::SetShaderParameters

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 3369 · function

```
void UNiagaraDataInterfaceChaosDestruction::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

AST · строки 3369–3441

```
3371 Объявляет — FNiagaraDataInterfaceProxyChaosDestruction& DIProxy = Context.GetProxy<FNiagaraDataInterfaceProxyChaosDestruction>();
3372 Объявляет — FNiagaraDIChaosDestruction_GPUData* InstanceData = DIProxy.SystemsToGPUInstanceData.Find(Context.GetSystemInstanceID());
3373 Объявляет — NDIChaosDestructionLocal::FShaderParameters* ShaderParameters = Context.GetParameterNestedStruct<NDIChaosDestructionLocal::FShaderParameters>();
3375 Если (InstanceData != nullptr && (InstanceData->PositionArray.Num() > 0))
3377   Вызывает NDIChaosDestructionLocal::QueueBufferUpload<FVector3f>(Context, ShaderParameters->PositionBuffer, InstanceData->RDGPositionSRV, InstanceData->PositionArray, FVector3f::ZeroVector, PF_A32B32G32R32F, TEXT("ChaosGPUBuffer_Position"))
3378   Вызывает NDIChaosDestructionLocal::QueueBufferUpload<FVector3f>(Context, ShaderParameters->VelocityBuffer, InstanceData->RDGVelocitySRV, InstanceData->VelocityArray, FVector3f::ZeroVector, PF_A32B32G32R32F, TEXT("ChaosGPUBuffer_Velocity"))
3379   Вызывает NDIChaosDestructionLocal::QueueBufferUpload<float>(Context, ShaderParameters->ExtentMinBuffer, InstanceData->RDGExtentMinBufferSRV, InstanceData->ExtentMinArray, 0.0f, PF_R32_FLOAT, TEXT("ChaosGPUBuffer_ExtentMin"))
3380   Вызывает NDIChaosDestructionLocal::QueueBufferUpload<float>(Context, ShaderParameters->ExtentMaxBuffer, InstanceData->RDGExtentMaxBufferSRV, InstanceData->ExtentMaxArray, 0.0f, PF_R32_FLOAT, TEXT("ChaosGPUBuffer_ExtentMax"))
3381   Вызывает NDIChaosDestructionLocal::QueueBufferUpload<float>(Context, ShaderParameters->VolumeBuffer, InstanceData->RDGVolumeBufferSRV, InstanceData->VolumeArray, 0.0f, PF_R32_FLOAT, TEXT("ChaosGPUBuffer_Volume"))
3382   Вызывает NDIChaosDestructionLocal::QueueBufferUpload<int>(Context, ShaderParameters->SolverIDBuffer, InstanceData->RDGSolverIDBufferSRV, InstanceData->SolverIDArray, 0, PF_R32_SINT, TEXT("ChaosGPUBuffer_SolverID"))
3383   Вызывает NDIChaosDestructionLocal::QueueBufferUpload<float>(Context, ShaderParameters->DensityBuffer, InstanceData->RDGDensityBufferSRV, InstanceData->DensityArray, 0.0f, PF_R32_FLOAT, TEXT("ChaosGPUBuffer_Density"))
3384   Вызывает NDIChaosDestructionLocal::QueueBufferUpload<float>(Context, ShaderParameters->FrictionBuffer, InstanceData->RDGFrictionBufferSRV, InstanceData->FrictionArray, 0.0f, PF_R32_FLOAT, TEXT("ChaosGPUBuffer_Friction"))
3385   Вызывает NDIChaosDestructionLocal::QueueBufferUpload<float>(Context, ShaderParameters->RestitutionBuffer, InstanceData->RDGRestitutionBufferSRV, InstanceData->RestitutionArray, 0.0f, PF_R32_FLOAT, TEXT("ChaosGPUBuffer_Restitution"))
3386   Вызывает NDIChaosDestructionLocal::QueueBufferUpload<int>(Context, ShaderParameters->SurfaceTypeBuffer, InstanceData->RDGSurfaceTypeBufferSRV, InstanceData->SurfaceTypeArray, 0, PF_R32_SINT, TEXT("ChaosGPUBuffer_SurfaceType"))
3387   Вызывает NDIChaosDestructionLocal::QueueBufferUpload<FLinearColor>(Context, ShaderParameters->ColorBuffer, InstanceData->RDGColorBufferSRV, InstanceData->ColorArray, FLinearColor::Black, PF_A32B32G32R32F, TEXT("ChaosGPUBuffer_Color"))
3389   Вызывает NDIChaosDestructionLocal::QueueBufferUpload<FVector3f>(Context, ShaderParameters->IncomingLocationBuffer, InstanceData->RDGIncomingLocationBufferSRV, InstanceData->IncomingLocationArray, FVector3f::ZeroVector, PF_A32B32G32R32F, TEXT("ChaosGPUBuffer_IncomingLocation"))
3390   Вызывает NDIChaosDestructionLocal::QueueBufferUpload<FVector3f>(Context, ShaderParameters->IncomingAccumulatedImpulseBuffer, InstanceData->RDGIncomingAccumulatedImpulseBufferSRV, InstanceData->IncomingAccumulatedImpulseArray, FVector3f::ZeroVector, PF_A32B32G32R32F, TEXT("ChaosGPUBuffer_IncomingAccumulatedImpulse"))
3391   Вызывает NDIChaosDestructionLocal::QueueBufferUpload<FVector3f>(Context, ShaderParameters->IncomingNormalBuffer, InstanceData->RDGIncomingNormalBufferSRV, InstanceData->IncomingNormalArray, FVector3f::ZeroVector, PF_A32B32G32R32F, TEXT("ChaosGPUBuffer_IncomingNormal"))
3392   Вызывает NDIChaosDestructionLocal::QueueBufferUpload<FVector3f>(Context, ShaderParameters->IncomingVelocity1Buffer, InstanceData->RDGIncomingVelocity1BufferSRV, InstanceData->IncomingVelocity1Array, FVector3f::ZeroVector, PF_A32B32G32R32F, TEXT("ChaosGPUBuffer_IncomingVelocity1"))
3393   Вызывает NDIChaosDestructionLocal::QueueBufferUpload<FVector3f>(Context, ShaderParameters->IncomingVelocity2Buffer, InstanceData->RDGIncomingVelocity2BufferSRV, InstanceData->IncomingVelocity2Array, FVector3f::ZeroVector, PF_A32B32G32R32F, TEXT("ChaosGPUBuffer_IncomingVelocity2"))
3394   Вызывает NDIChaosDestructionLocal::QueueBufferUpload<FVector3f>(Context, ShaderParameters->IncomingAngularVelocity1Buffer, InstanceData->RDGIncomingAngularVelocity1BufferSRV, InstanceData->IncomingAngularVelocity1Array, FVector3f::ZeroVector, PF_A32B32G32R32F, TEXT("ChaosGPUBuffer_IncomingAngualrVelocity1"))
3395   Вызывает NDIChaosDestructionLocal::QueueBufferUpload<FVector3f>(Context, ShaderParameters->IncomingAngularVelocity2Buffer, InstanceData->RDGIncomingAngularVelocity2BufferSRV, InstanceData->IncomingAngularVelocity2Array, FVector3f::ZeroVector, PF_A32B32G32R32F, TEXT("ChaosGPUBuffer_IncomingAngualrVelocity2"))
3396   Вызывает NDIChaosDestructionLocal::QueueBufferUpload<float>(Context, ShaderParameters->IncomingMass1Buffer, InstanceData->RDGIncomingMass1BufferSRV, InstanceData->IncomingMass1Array, 0.0f, PF_R32_FLOAT, TEXT("ChaosGPUBuffer_IncomingMass1"))
3397   Вызывает NDIChaosDestructionLocal::QueueBufferUpload<float>(Context, ShaderParameters->IncomingMass2Buffer, InstanceData->RDGIncomingMass2BufferSRV, InstanceData->IncomingMass2Array, 0.0f, PF_R32_FLOAT, TEXT("ChaosGPUBuffer_IncomingMass2"))
3398   Вызывает NDIChaosDestructionLocal::QueueBufferUpload<float>(Context, ShaderParameters->IncomingTimeBuffer, InstanceData->RDGIncomingTimeBufferSRV, InstanceData->IncomingTimeArray, 0.0f, PF_R32_FLOAT, TEXT("ChaosGPUBuffer_IncomingTime"))
3400   Вызывает NDIChaosDestructionLocal::QueueBufferUpload<FVector3f>(Context, ShaderParameters->TransformTranslationBuffer, InstanceData->RDGTransformTranslationBufferSRV, InstanceData->TransformTranslationArray, FVector3f::ZeroVector, PF_A32B32G32R32F, TEXT("ChaosGPUBuffer_TransformTranslation"))
3401   Вызывает NDIChaosDestructionLocal::QueueBufferUpload<FQuat4f>(Context, ShaderParameters->TransformRotationBuffer, InstanceData->RDGTransformRotationBufferSRV, InstanceData->TransformRotationArray, FQuat4f::Identity, PF_A32B32G32R32F, TEXT("ChaosGPUBuffer_TransformRotation"))
3402   Вызывает NDIChaosDestructionLocal::QueueBufferUpload<FVector3f>(Context, ShaderParameters->TransformScaleBuffer, InstanceData->RDGTransformScaleBufferSRV, InstanceData->TransformScaleArray, FVector3f::ZeroVector, PF_A32B32G32R32F, TEXT("ChaosGPUBuffer_TransformScale"))
3403   Вызывает NDIChaosDestructionLocal::QueueBufferUpload<FVector3f>(Context, ShaderParameters->BoundsBuffer, InstanceData->RDGBoundsBufferSRV, InstanceData->BoundsArray, FVector3f::ZeroVector, PF_A32B32G32R32F, TEXT("ChaosGPUBuffer_TransformBounds"))
3405   Записывает в ShaderParameters->LastSpawnedPointID значение InstanceData->LastSpawnedPointID
3406   Записывает в ShaderParameters->SolverTime значение InstanceData->SolverTime
3408 Иначе
3410   Вызывает NDIChaosDestructionLocal::GetEmptyBuffer(Context, ShaderParameters->PositionBuffer, PF_A32B32G32R32F)
3411   Вызывает NDIChaosDestructionLocal::GetEmptyBuffer(Context, ShaderParameters->VelocityBuffer, PF_A32B32G32R32F)
3412   Вызывает NDIChaosDestructionLocal::GetEmptyBuffer(Context, ShaderParameters->ExtentMinBuffer, PF_R32_FLOAT)
3413   Вызывает NDIChaosDestructionLocal::GetEmptyBuffer(Context, ShaderParameters->ExtentMaxBuffer, PF_R32_FLOAT)
3414   Вызывает NDIChaosDestructionLocal::GetEmptyBuffer(Context, ShaderParameters->VolumeBuffer, PF_R32_FLOAT)
3415   Вызывает NDIChaosDestructionLocal::GetEmptyBuffer(Context, ShaderParameters->SolverIDBuffer, PF_R32_SINT)
3416   Вызывает NDIChaosDestructionLocal::GetEmptyBuffer(Context, ShaderParameters->DensityBuffer, PF_R32_FLOAT)
3417   Вызывает NDIChaosDestructionLocal::GetEmptyBuffer(Context, ShaderParameters->FrictionBuffer, PF_R32_FLOAT)
3418   Вызывает NDIChaosDestructionLocal::GetEmptyBuffer(Context, ShaderParameters->RestitutionBuffer, PF_R32_FLOAT)
3419   Вызывает NDIChaosDestructionLocal::GetEmptyBuffer(Context, ShaderParameters->SurfaceTypeBuffer, PF_R32_SINT)
3420   Вызывает NDIChaosDestructionLocal::GetEmptyBuffer(Context, ShaderParameters->ColorBuffer, PF_A32B32G32R32F)
3422   Вызывает NDIChaosDestructionLocal::GetEmptyBuffer(Context, ShaderParameters->IncomingLocationBuffer, PF_A32B32G32R32F)
3423   Вызывает NDIChaosDestructionLocal::GetEmptyBuffer(Context, ShaderParameters->IncomingAccumulatedImpulseBuffer, PF_A32B32G32R32F)
3424   Вызывает NDIChaosDestructionLocal::GetEmptyBuffer(Context, ShaderParameters->IncomingNormalBuffer, PF_A32B32G32R32F)
3425   Вызывает NDIChaosDestructionLocal::GetEmptyBuffer(Context, ShaderParameters->IncomingVelocity1Buffer, PF_A32B32G32R32F)
3426   Вызывает NDIChaosDestructionLocal::GetEmptyBuffer(Context, ShaderParameters->IncomingVelocity2Buffer, PF_A32B32G32R32F)
3427   Вызывает NDIChaosDestructionLocal::GetEmptyBuffer(Context, ShaderParameters->IncomingAngularVelocity1Buffer, PF_A32B32G32R32F)
3428   Вызывает NDIChaosDestructionLocal::GetEmptyBuffer(Context, ShaderParameters->IncomingAngularVelocity2Buffer, PF_A32B32G32R32F)
3429   Вызывает NDIChaosDestructionLocal::GetEmptyBuffer(Context, ShaderParameters->IncomingMass1Buffer, PF_R32_FLOAT)
3430   Вызывает NDIChaosDestructionLocal::GetEmptyBuffer(Context, ShaderParameters->IncomingMass2Buffer, PF_R32_FLOAT)
3431   Вызывает NDIChaosDestructionLocal::GetEmptyBuffer(Context, ShaderParameters->IncomingTimeBuffer, PF_R32_FLOAT)
3433   Вызывает NDIChaosDestructionLocal::GetEmptyBuffer(Context, ShaderParameters->TransformTranslationBuffer, PF_A32B32G32R32F)
3434   Вызывает NDIChaosDestructionLocal::GetEmptyBuffer(Context, ShaderParameters->TransformRotationBuffer, PF_A32B32G32R32F)
3435   Вызывает NDIChaosDestructionLocal::GetEmptyBuffer(Context, ShaderParameters->TransformScaleBuffer, PF_A32B32G32R32F)
3436   Вызывает NDIChaosDestructionLocal::GetEmptyBuffer(Context, ShaderParameters->BoundsBuffer, PF_A32B32G32R32F)
3438   Записывает в ShaderParameters->LastSpawnedPointID значение 0
3439   Записывает в ShaderParameters->SolverTime значение 0.0f
```

<a id="sym-223998"></a>

## UNiagaraDataInterfaceChaosDestruction::PushToRenderThreadImpl

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 3443 · function

```
void UNiagaraDataInterfaceChaosDestruction::PushToRenderThreadImpl()
```

AST · строки 3443–3458

```
3445 Вызывает check(Proxy)
3446 Объявляет — FNiagaraDataInterfaceProxyChaosDestruction* RT_Proxy = GetProxyAs<FNiagaraDataInterfaceProxyChaosDestruction>();
3448 Объявляет — int32 RT_LastSpawnedPointID = LastSpawnedPointID;
3449 Объявляет — float RT_SolverTime = SolverTime;
3451 Вызывает ENQUEUE_RENDER_COMMAND(FPushDIChaosDestructionToRT) ( [RT_Proxy, RT_LastSpawnedPointID, RT_SolverTime](FRHICommandListImmediate& RHICmdList) { RT_Proxy->LastSpawnedPointID = RT_LastSpawnedPointID; RT_Proxy->SolverTime = RT_SolverTime; } )
```

<a id="sym-223999"></a>

## UNiagaraDataInterfaceChaosDestruction::PushToRenderThreadImpl::__anonfb86394e0702

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 3453 · function

```
UNiagaraDataInterfaceChaosDestruction::PushToRenderThreadImpl::__anonfb86394e0702(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 3453–3456

```
3452 Захват лямбды — [RT_Proxy, RT_LastSpawnedPointID, RT_SolverTime]
3454 Записывает в RT_Proxy->LastSpawnedPointID значение RT_LastSpawnedPointID
3455 Записывает в RT_Proxy->SolverTime значение RT_SolverTime
```

<a id="sym-224000"></a>

## UNiagaraDataInterfaceChaosDestruction::ProvidePerInstanceDataForRenderThread

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/Private/NiagaraDataInterfaceChaosDestruction.cpp, строка 3460 · function

```
void UNiagaraDataInterfaceChaosDestruction::ProvidePerInstanceDataForRenderThread(void * DataForRenderThread,void * PerInstanceData,const FNiagaraSystemInstanceID & SystemInstance)
```

AST · строки 3460–3496

```
3462 Вызывает check(Proxy)
3464 Объявляет — FNiagaraDIChaosDestruction_InstanceDataToPassToRT* DataToPass = new (DataForRenderThread) FNiagaraDIChaosDestruction_InstanceDataToPassToRT;
3465 Объявляет — FNDIChaosDestruction_InstanceData* InstanceData = static_cast<FNDIChaosDestruction_InstanceData*>(PerInstanceData);
3466 Вызывает check(InstanceData)
3468 Записывает в DataToPass->SolverTime значение GetSolverTime()
3469 Записывает в DataToPass->LastSpawnedPointID значение GetLastSpawnedPointID()
3471 Записывает в DataToPass->PositionArray значение NDIChaosDestructionLocal::CopyVectorArray(InstanceData->PositionArray)
3472 Записывает в DataToPass->VelocityArray значение NDIChaosDestructionLocal::CopyVectorArray(InstanceData->VelocityArray)
3473 Записывает в DataToPass->ExtentMinArray значение InstanceData->ExtentMinArray
3474 Записывает в DataToPass->ExtentMaxArray значение InstanceData->ExtentMaxArray
3475 Записывает в DataToPass->VolumeArray значение InstanceData->VolumeArray
3476 Записывает в DataToPass->SolverIDArray значение InstanceData->SolverIDArray
3477 Записывает в DataToPass->DensityArray значение InstanceData->DensityArray
3478 Записывает в DataToPass->FrictionArray значение InstanceData->FrictionArray
3479 Записывает в DataToPass->RestitutionArray значение InstanceData->RestitutionArray
3480 Записывает в DataToPass->TransformTranslationArray значение NDIChaosDestructionLocal::CopyVectorArray(InstanceData->TransformTranslationArray)
3481 Записывает в DataToPass->TransformRotationArray значение NDIChaosDestructionLocal::CopyQuatArray(InstanceData->TransformRotationArray)
3482 Записывает в DataToPass->TransformScaleArray значение NDIChaosDestructionLocal::CopyVectorArray(InstanceData->TransformScaleArray)
3483 Записывает в DataToPass->BoundsArray значение NDIChaosDestructionLocal::CopyVectorArray(InstanceData->BoundsArray)
3484 Записывает в DataToPass->SurfaceTypeArray значение InstanceData->SurfaceTypeArray
3485 Записывает в DataToPass->ColorArray значение InstanceData->ColorArray
3486 Записывает в DataToPass->IncomingLocationArray значение NDIChaosDestructionLocal::CopyVectorArray(InstanceData->IncomingLocationArray)
3487 Записывает в DataToPass->IncomingAccumulatedImpulseArray значение NDIChaosDestructionLocal::CopyVectorArray(InstanceData->IncomingAccumulatedImpulseArray)
3488 Записывает в DataToPass->IncomingNormalArray значение NDIChaosDestructionLocal::CopyVectorArray(InstanceData->IncomingNormalArray)
3489 Записывает в DataToPass->IncomingVelocity1Array значение NDIChaosDestructionLocal::CopyVectorArray(InstanceData->IncomingVelocity1Array)
3490 Записывает в DataToPass->IncomingVelocity2Array значение NDIChaosDestructionLocal::CopyVectorArray(InstanceData->IncomingVelocity2Array)
3491 Записывает в DataToPass->IncomingAngularVelocity1Array значение NDIChaosDestructionLocal::CopyVectorArray(InstanceData->IncomingAngularVelocity1Array)
3492 Записывает в DataToPass->IncomingAngularVelocity2Array значение NDIChaosDestructionLocal::CopyVectorArray(InstanceData->IncomingAngularVelocity2Array)
3493 Записывает в DataToPass->IncomingMass1Array значение InstanceData->IncomingMass1Array
3494 Записывает в DataToPass->IncomingMass2Array значение InstanceData->IncomingMass2Array
3495 Записывает в DataToPass->IncomingTimeArray значение InstanceData->IncomingTimeArray
```

