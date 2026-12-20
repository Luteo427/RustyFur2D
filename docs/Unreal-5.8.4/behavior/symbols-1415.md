# Записи 1414001–1415000

[По модулям](README.md) · [Предыдущий том](symbols-1414.md) · [Следующий том](symbols-1416.md)

<a id="sym-1414001"></a>

## FChaosVisualDebuggerTrace::IsInRelevancyVolume

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 589 · function

```
bool FChaosVisualDebuggerTrace::IsInRelevancyVolume(const Chaos::FVec3 & InStartPoint,const Chaos::FVec3 & InEndPoint)
```

AST · строки 589–598

```
591 Если (!SessionState.TraceRelevancyVolume.IsValid)
594   Возвращает true
597 Возвращает SessionState.TraceRelevancyVolume.Intersect(FBox(FVector::Min(InStartPoint, InEndPoint), FVector::Max(InStartPoint, InEndPoint)))
```

<a id="sym-1414002"></a>

## FChaosVisualDebuggerTrace::IsInRelevancyVolume

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 600 · prototype

```
bool FChaosVisualDebuggerTrace::IsInRelevancyVolume(const Chaos::FGeometryParticleHandle * InParticleHandle)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399354)

<a id="sym-1414003"></a>

## FChaosVisualDebuggerTrace::IsInRelevancyVolume

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 601 · prototype

```
bool FChaosVisualDebuggerTrace::IsInRelevancyVolume(const Chaos::FImplicitObject * Geometry,const Chaos::FRigidTransform3 & InTransform)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399355)

<a id="sym-1414004"></a>

## FChaosVisualDebuggerTrace::GetSolverIDFromWorld

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 607 · prototype

```
int32 FChaosVisualDebuggerTrace::GetSolverIDFromWorld(WorldType * World)
```

[Разбор связанной реализации](symbols-1415.md#sym-1414028)

Комментарий исходника

```
Returns the ID of the main solver of the provided world
@param World Ptr to the world we want to get the solverID from
```

<a id="sym-1414005"></a>

## FChaosVisualDebuggerTrace::GetSolverID

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 612 · prototype

```
int32 FChaosVisualDebuggerTrace::GetSolverID(Chaos::FPhysicsSolverBase & Solver)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399361)

Комментарий исходника

```
Returns the CVD solver ID of the provided solver
@param Solver Reference to the solver instance we want to get the id from
```

<a id="sym-1414006"></a>

## FChaosVisualDebuggerTrace::ShouldPerformFullCapture

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 615 · prototype

```
bool FChaosVisualDebuggerTrace::ShouldPerformFullCapture(int32 SolverID)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399362)

Комментарий исходника

```
Returns true if the provided solver ID needs a Full Capture
```

<a id="sym-1414007"></a>

## FChaosVisualDebuggerTrace::GetCVDContext

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 624 · prototype

```
void FChaosVisualDebuggerTrace::GetCVDContext(T & ObjectWithContext,FChaosVDContext & OutCVDContext)
```

[Разбор связанной реализации](symbols-1415.md#sym-1414029)

Комментарий исходника

```
Gets the CVD Context data form an object that has such data. Usually Solvers
@tparam T type of the object with CVD context
@param ObjectWithContext A reference to where to get the CVD Context
@param OutCVDContext A reference to the CVD contexts in the provided object
```

<a id="sym-1414008"></a>

## FChaosVisualDebuggerTrace::GetDebugName

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 630 · prototype

```
FString FChaosVisualDebuggerTrace::GetDebugName(T & ObjectWithDebugName)
```

[Разбор связанной реализации](symbols-1415.md#sym-1414030)

Комментарий исходника

```
Returns the debug name string of the provided object
```

<a id="sym-1414009"></a>

## FChaosVisualDebuggerTrace::IsTracing

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 633 · prototype

```
bool FChaosVisualDebuggerTrace::IsTracing()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399401)

Комментарий исходника

```
Returns true if a CVD trace is running
```

<a id="sym-1414010"></a>

## FChaosVisualDebuggerTrace::RegisterEventHandlers

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 636 · prototype

```
void FChaosVisualDebuggerTrace::RegisterEventHandlers()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399402)

Комментарий исходника

```
Binds to the static events triggered by the ChaosVD Runtime module
```

<a id="sym-1414011"></a>

## FChaosVisualDebuggerTrace::UnregisterEventHandlers

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 639 · prototype

```
void FChaosVisualDebuggerTrace::UnregisterEventHandlers()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399403)

Комментарий исходника

```
Unbinds to the static events triggered by the ChaosVD Runtime module
```

<a id="sym-1414012"></a>

## FChaosVisualDebuggerTrace::GetNameTableInstance

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 641 · prototype

```
TSharedRef<FChaosVDSerializableNameTable> & FChaosVisualDebuggerTrace::GetNameTableInstance()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399404)

<a id="sym-1414013"></a>

## FChaosVisualDebuggerTrace::OverrideDefaultEnabledDataChannels

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 647 · prototype

```
void FChaosVisualDebuggerTrace::OverrideDefaultEnabledDataChannels(TConstArrayView<FString> EnabledDataChannelsOverrideList)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399408)

Комментарий исходника

```
If the provided array is not empty, all data channels that are not in the list and can be disabled, will be disabled
@param EnabledDataChannelsOverrideList List of the only channels that should be enabled by default
```

<a id="sym-1414014"></a>

## FChaosVisualDebuggerTrace::RegisterExternalParticleDebugNameGenerator

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 649 · prototype

```
void FChaosVisualDebuggerTrace::RegisterExternalParticleDebugNameGenerator(const Chaos::VD::FRecordingSessionState::FParticleMetaDataGeneratorDelegate & InCallback)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399410)

<a id="sym-1414015"></a>

## FChaosVisualDebuggerTrace::TraceParticleClusterChildData

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 659 · prototype

```
void FChaosVisualDebuggerTrace::TraceParticleClusterChildData(const Chaos::TParticleView<Chaos::TPBDRigidParticles<Chaos::FReal,3>> & ParticlesView,Chaos::FRigidClustering * ClusteringData,const FChaosVDContext & CVDContextData)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399356)

Комментарий исходника

```
Traces data from all Child Particles from any Cluster Particle inside the provided view array, using the provided CVD Context and Clustering Data
@param ParticlesView Particles Array view to process and Trace
@param ClusteringData Object containing the mappings required to find all child particles for a given cluster particle
@param CVDContextData Context to be used to tie this Trace event with specific solver frame and step
```

<a id="sym-1414016"></a>

## FChaosVisualDebuggerTrace::TraceParticle

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 666 · prototype

```
void FChaosVisualDebuggerTrace::TraceParticle(Chaos::FGeometryParticleHandle * ParticleHandle,const FChaosVDContext & ContextData)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399350)

Комментарий исходника

```
Traces data from a Particle Handle using the provided CVD Context
@param ParticleHandle Handle to process and Trace
@param ContextData Context to be used to tie this Trace event with specific solver frame and step
```

<a id="sym-1414017"></a>

## FChaosVisualDebuggerTrace::TraceNonSolverLocation

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 674 · prototype

```
void FChaosVisualDebuggerTrace::TraceNonSolverLocation(const FVector & InLocation,FStringView DebugNameID)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399387)

Комментарий исходника

```
Traces the provided location using with the provided ID -
These are not tied to any solver step so they will be recorded as part of the current game frame data
@param InLocation Location to Trace
@param DebugNameID Name to use as ID
```

<a id="sym-1414018"></a>

## FChaosVisualDebuggerTrace::TraceNonSolverTransform

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 682 · prototype

```
void FChaosVisualDebuggerTrace::TraceNonSolverTransform(const FTransform & InTransform,FStringView DebugNameID)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399388)

Комментарий исходника

```
Traces the provided transform using with the provided ID -
These are not tied to any solver step so they will be recorded as part of the current game frame data
@param InTransform Transform to Trace
@param DebugNameID Name to use as ID
```

<a id="sym-1414019"></a>

## FChaosVisualDebuggerTrace::CanTraceDebugDrawShape

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 690 · prototype

```
bool FChaosVisualDebuggerTrace::CanTraceDebugDrawShape(int32 & OutSolverID)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399394)

Комментарий исходника

```
Evaluated the current thread context to determine if we can trace the requested shape. It also updates the solver ID passed as reference
if it was invalid, but we have a valid cvd context
@param OutSolverID Solver ID to update if needed using the CVD context data
@return True if we can trace shapes
```

<a id="sym-1414020"></a>

## FChaosVisualDebuggerTrace::Reset

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 693 · prototype

```
void FChaosVisualDebuggerTrace::Reset()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399405)

Комментарий исходника

```
Resets the state of the CVD Tracer
```

<a id="sym-1414021"></a>

## FChaosVisualDebuggerTrace::HandleRecordingStop

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 695 · prototype

```
void FChaosVisualDebuggerTrace::HandleRecordingStop()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399406)

<a id="sym-1414022"></a>

## FChaosVisualDebuggerTrace::TraceArchiveHeader

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 696 · prototype

```
void FChaosVisualDebuggerTrace::TraceArchiveHeader()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399407)

<a id="sym-1414023"></a>

## FChaosVisualDebuggerTrace::HandleRecordingStart

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 697 · prototype

```
void FChaosVisualDebuggerTrace::HandleRecordingStart()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399411)

<a id="sym-1414024"></a>

## FChaosVisualDebuggerTrace::PerformFullCapture

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 700 · prototype

```
void FChaosVisualDebuggerTrace::PerformFullCapture(EChaosVDFullCaptureFlags CaptureOptions)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399412)

Комментарий исходника

```
Sets up the tracer to perform a full capture in the next solver frame
```

<a id="sym-1414025"></a>

## FChaosVisualDebuggerTrace::SetupForFullCaptureIfNeeded

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 703 · prototype

```
void FChaosVisualDebuggerTrace::SetupForFullCaptureIfNeeded(int32 SolverID,bool & bOutFullCaptureRequested)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399360)

Комментарий исходника

```
Setups the current Solver frame for a full capture if needed
```

<a id="sym-1414026"></a>

## FChaosVisualDebuggerTrace::TraceParticlesView

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 711 · function

```
void FChaosVisualDebuggerTrace::TraceParticlesView(const Chaos::TParticleView<ParticleType> & ParticlesView)
```

AST · строки 711–731

```
713 Если (!IsTracing())
715   Завершает вызов без значения
718 Объявляет — const FChaosVDContext* CVDContextData = FChaosVDThreadContext::Get().GetCurrentContext(EChaosVDContextType::Solver);
719 Если (!ensure(CVDContextData))
721   Завершает вызов без значения
724 Объявляет — FChaosVDContext CopyContext = *CVDContextData;
726 Вызывает ParticlesView.ParallelFor([CopyContext](auto& Particle, int32 Index) { CVD_SCOPE_CONTEXT(CopyContext); TraceParticle(Particle.Handle()); })
```

<a id="sym-1414027"></a>

## FChaosVisualDebuggerTrace::TraceParticlesView::__anon846ed1c20202

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 727 · function

```
FChaosVisualDebuggerTrace::TraceParticlesView::__anon846ed1c20202(auto& Particle, int32 Index)
```

Лямбда AST · строки 727–730

```
726 Захват лямбды — [CopyContext]
728 Вызывает CVD_SCOPE_CONTEXT(CopyContext)
729 Вызывает TraceParticle(Particle.Handle())
```

<a id="sym-1414028"></a>

## FChaosVisualDebuggerTrace::GetSolverIDFromWorld

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 734 · function

```
int32 FChaosVisualDebuggerTrace::GetSolverIDFromWorld(WorldType * World)
```

AST · строки 734–746

```
736 Объявляет — int32 SolverID = INDEX_NONE;
737 Если (World)
739   Если (Chaos::FPhysicsSolverBase* Solver = World->GetPhysicsScene() ? World->GetPhysicsScene()->GetSolver() : nullptr)
741     Записывает в SolverID значение GetSolverID(*Solver)
745 Возвращает SolverID
```

<a id="sym-1414029"></a>

## FChaosVisualDebuggerTrace::GetCVDContext

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 749 · function

```
void FChaosVisualDebuggerTrace::GetCVDContext(T & ObjectWithContext,FChaosVDContext & OutCVDContext)
```

AST · строки 749–752

```
751 Записывает в OutCVDContext значение ObjectWithContext.GetChaosVDContextData()
```

<a id="sym-1414030"></a>

## FChaosVisualDebuggerTrace::GetDebugName

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 755 · function

```
FString FChaosVisualDebuggerTrace::GetDebugName(T & ObjectWithDebugName)
```

AST · строки 755–762

```
757 Ветка препроцессора — #if CHAOS_SOLVER_DEBUG_NAME
758   Возвращает ObjectWithDebugName.GetDebugName().ToString()
759   Ветка препроцессора — #else
760     Возвращает FString("COMPILED OUT")
```

<a id="sym-1414031"></a>

## FChaosVDScopeSolverStep::FChaosVDScopeSolverStep

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 766 · function

```
FChaosVDScopeSolverStep::FChaosVDScopeSolverStep(FStringView StepName)
```

Передаёт управление CVD_TRACE_SOLVER_STEP_START с аргументами StepName. Сам вызов записан как отдельная инструкция.

AST · строки 766–769

```
768 Вызывает CVD_TRACE_SOLVER_STEP_START(StepName)
```

<a id="sym-1414032"></a>

## FChaosVDScopeSolverStep::~FChaosVDScopeSolverStep

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 771 · function

```
FChaosVDScopeSolverStep::~FChaosVDScopeSolverStep()
```

Передаёт управление CVD_TRACE_SOLVER_STEP_END без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 771–774

```
773 Вызывает CVD_TRACE_SOLVER_STEP_END()
```

<a id="sym-1414033"></a>

## FChaosVDScopeSolverFrame::FChaosVDScopeSolverFrame

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 780 · function

```
FChaosVDScopeSolverFrame::FChaosVDScopeSolverFrame(T & InSolverRef)
```

AST · строки 780–783

```
780 Инициализирует — : SolverRef(InSolverRef)
782 Вызывает CVD_TRACE_SOLVER_START_FRAME(T, SolverRef)
```

<a id="sym-1414034"></a>

## FChaosVDScopeSolverFrame::~FChaosVDScopeSolverFrame

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 785 · function

```
FChaosVDScopeSolverFrame::~FChaosVDScopeSolverFrame()
```

Передаёт управление CVD_TRACE_SOLVER_END_FRAME с аргументами T, SolverRef. Сам вызов записан как отдельная инструкция.

AST · строки 785–788

```
787 Вызывает CVD_TRACE_SOLVER_END_FRAME(T, SolverRef)
```

<a id="sym-1414035"></a>

## FChaosVDScopeSceneQueryVisit::FChaosVDScopeSceneQueryVisit

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 795 · function

```
FChaosVDScopeSceneQueryVisit::FChaosVDScopeSceneQueryVisit(FChaosVDQueryVisitStep & InVisitData)
```

AST · строки 795–797

```
795 Инициализирует — : VisitData(InVisitData)
796 Пустое тело функции.
```

<a id="sym-1414036"></a>

## FChaosVDScopeSceneQueryVisit::~FChaosVDScopeSceneQueryVisit

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 799 · function

```
FChaosVDScopeSceneQueryVisit::~FChaosVDScopeSceneQueryVisit()
```

AST · строки 799–802

```
801 Вызывает CVD_TRACE_SCENE_QUERY_VISIT(MoveTemp(VisitData))
```

<a id="sym-1414037"></a>

## Chaos::VisualDebugger::WriteDataToBuffer

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 810 · function

```
void Chaos::VisualDebugger::WriteDataToBuffer(TArray<uint8> & InOutDataBuffer,TDataToSerialize & Data)
```

AST · строки 810–816

```
812 Объявляет — FChaosVDMemoryWriter MemWriterAr(InOutDataBuffer, FChaosVisualDebuggerTrace::GetNameTableInstance());
813 Вызывает MemWriterAr.SetShouldSkipUpdateCustomVersion(true)
815 Вызывает Data.Serialize(MemWriterAr)
```

<a id="sym-1414038"></a>

## Chaos::VisualDebugger::WriteDataToBuffer

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 819 · function

```
void Chaos::VisualDebugger::WriteDataToBuffer(TArray<uint8> & InOutDataBuffer,TDataToSerialize & Data)
```

AST · строки 819–826

```
821 Объявляет — FChaosVDMemoryWriter MemWriterAr(InOutDataBuffer, FChaosVisualDebuggerTrace::GetNameTableInstance());
822 Объявляет — TArchive Ar(MemWriterAr);
823 Вызывает Ar.SetShouldSkipUpdateCustomVersion(true)
825 Вызывает Data.Serialize(Ar)
```

<a id="sym-1414039"></a>

## Chaos::VisualDebugger::WriteDataToBuffer

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 829 · function

```
void Chaos::VisualDebugger::WriteDataToBuffer(TArray<uint8> & InOutDataBuffer,TDataToSerialize & Data,const TSharedRef<FChaosArchiveContext> & InSharedArchiveContext)
```

AST · строки 829–836

```
831 Объявляет — FChaosVDMemoryWriter MemWriterAr(InOutDataBuffer, FChaosVisualDebuggerTrace::GetNameTableInstance());
832 Объявляет — FChaosVDSharedContextArchive Ar(MemWriterAr, InSharedArchiveContext);
833 Вызывает Ar.SetShouldSkipUpdateCustomVersion(true)
835 Вызывает Data.Serialize(Ar)
```

<a id="sym-1414040"></a>

## Chaos::FEventDefaults::RegisterSystemEvents

Source/Runtime/Experimental/Chaos/Public/EventDefaults.h, строка 16 · prototype

```
void Chaos::FEventDefaults::RegisterSystemEvents(FEventManager & EventManager)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399414)

Комментарий исходника

```
Register default event types
```

<a id="sym-1414041"></a>

## Chaos::FEventDefaults::RegisterCollisionEvent

Source/Runtime/Experimental/Chaos/Public/EventDefaults.h, строка 23 · prototype

```
void Chaos::FEventDefaults::RegisterCollisionEvent(FEventManager & EventManager)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399415)

Комментарий исходника

```
Register collision event gathering function & data type
```

<a id="sym-1414042"></a>

## Chaos::FEventDefaults::RegisterBreakingEvent

Source/Runtime/Experimental/Chaos/Public/EventDefaults.h, строка 28 · prototype

```
void Chaos::FEventDefaults::RegisterBreakingEvent(FEventManager & EventManager)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399419)

Комментарий исходника

```
Register breaking event gathering function & data type
```

<a id="sym-1414043"></a>

## Chaos::FEventDefaults::RegisterTrailingEvent

Source/Runtime/Experimental/Chaos/Public/EventDefaults.h, строка 33 · prototype

```
void Chaos::FEventDefaults::RegisterTrailingEvent(FEventManager & EventManager)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399421)

Комментарий исходника

```
Register trailing event gathering function & data type
```

<a id="sym-1414044"></a>

## Chaos::FEventDefaults::RegisterSleepingEvent

Source/Runtime/Experimental/Chaos/Public/EventDefaults.h, строка 38 · prototype

```
void Chaos::FEventDefaults::RegisterSleepingEvent(FEventManager & EventManager)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399423)

Комментарий исходника

```
Register sleeping event gathering function & data type
```

<a id="sym-1414045"></a>

## Chaos::FEventDefaults::RegisterRemovalEvent

Source/Runtime/Experimental/Chaos/Public/EventDefaults.h, строка 43 · prototype

```
void Chaos::FEventDefaults::RegisterRemovalEvent(FEventManager & EventManager)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399425)

Комментарий исходника

```
Register removal event gathering function & data type
```

<a id="sym-1414046"></a>

## Chaos::FEventDefaults::RegisterCrumblingEvent

Source/Runtime/Experimental/Chaos/Public/EventDefaults.h, строка 48 · prototype

```
void Chaos::FEventDefaults::RegisterCrumblingEvent(FEventManager & EventManager)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399427)

Комментарий исходника

```
Register crumbling event gathering function & data type
```

<a id="sym-1414047"></a>

## Chaos::IEventHandler::~IEventHandler

Source/Runtime/Experimental/Chaos/Public/EventManager.h, строка 56 · prototype

```
Chaos::IEventHandler::~IEventHandler()
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1414048"></a>

## Chaos::IEventHandler::HandleEvent

Source/Runtime/Experimental/Chaos/Public/EventManager.h, строка 57 · prototype

```
void Chaos::IEventHandler::HandleEvent(const void * EventData) const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1414049"></a>

## Chaos::IEventHandler::GetInterestedProxyOwners

Source/Runtime/Experimental/Chaos/Public/EventManager.h, строка 58 · prototype

```
bool Chaos::IEventHandler::GetInterestedProxyOwners(TArray<UObject * > & Output) const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1414050"></a>

## Chaos::IEventHandler::GetHandler

Source/Runtime/Experimental/Chaos/Public/EventManager.h, строка 59 · prototype

```
void * Chaos::IEventHandler::GetHandler() const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1414051"></a>

## Chaos::TRawEventHandler::TRawEventHandler

Source/Runtime/Experimental/Chaos/Public/EventManager.h, строка 70 · function

```
Chaos::TRawEventHandler::TRawEventHandler(HandlerType * InHandler,FHandlerFunction InFunction,FInterestedProxyOwnerFunction InFunctionProxyOwners=nullptr)
```

AST · строки 70–79

```
71 Инициализирует — : Handler(InHandler) , HandlerFunction(InFunction) , InterestedProxyOwnersFunction(InFunctionProxyOwners)
75 Вызывает check(Handler)
76 Вызывает check(HandlerFunction)
```

<a id="sym-1414052"></a>

## Chaos::TRawEventHandler::HandleEvent

Source/Runtime/Experimental/Chaos/Public/EventManager.h, строка 81 · function

```
void Chaos::TRawEventHandler::HandleEvent(const void * EventData) const
```

AST с фрагментами · строки 81–84

```
83 Вызывает (Handler->*HandlerFunction)(*(const PayloadType*)EventData)
```

<a id="sym-1414053"></a>

## Chaos::TRawEventHandler::GetInterestedProxyOwners

Source/Runtime/Experimental/Chaos/Public/EventManager.h, строка 86 · function

```
bool Chaos::TRawEventHandler::GetInterestedProxyOwners(TArray<UObject * > & Output) const
```

AST с фрагментами · строки 86–95

```
88 Если (!InterestedProxyOwnersFunction)
90   Возвращает false
93 Записывает в Output значение (Handler->*InterestedProxyOwnersFunction)()
94 Возвращает true
```

<a id="sym-1414054"></a>

## Chaos::TRawEventHandler::GetHandler

Source/Runtime/Experimental/Chaos/Public/EventManager.h, строка 97 · function

```
void * Chaos::TRawEventHandler::GetHandler() const
```

AST · строки 97–100

```
99 Возвращает Handler
```

<a id="sym-1414055"></a>

## Chaos::FEventContainerBase::~FEventContainerBase

Source/Runtime/Experimental/Chaos/Public/EventManager.h, строка 121 · prototype

```
Chaos::FEventContainerBase::~FEventContainerBase()
```

Явное объявление · строки 121–121

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1414056"></a>

## Chaos::FEventContainerBase::RegisterHandler

Source/Runtime/Experimental/Chaos/Public/EventManager.h, строка 125 · prototype

```
void Chaos::FEventContainerBase::RegisterHandler(const FEventHandlerPtr & Handler)
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1414057"></a>

## Chaos::FEventContainerBase::UnregisterHandler

Source/Runtime/Experimental/Chaos/Public/EventManager.h, строка 130 · prototype

```
void Chaos::FEventContainerBase::UnregisterHandler(const void * Handler)
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1414058"></a>

## Chaos::FEventContainerBase::InjectProducerData

Source/Runtime/Experimental/Chaos/Public/EventManager.h, строка 135 · prototype

```
void Chaos::FEventContainerBase::InjectProducerData(const FPBDRigidsSolver * Solver,bool bResetData)
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1414059"></a>

## Chaos::FEventContainerBase::FlipBufferIfRequired

Source/Runtime/Experimental/Chaos/Public/EventManager.h, строка 140 · prototype

```
void Chaos::FEventContainerBase::FlipBufferIfRequired()
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1414060"></a>

## Chaos::FEventContainerBase::ResetConsumerBuffer

Source/Runtime/Experimental/Chaos/Public/EventManager.h, строка 145 · prototype

```
void Chaos::FEventContainerBase::ResetConsumerBuffer()
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1414061"></a>

## Chaos::FEventContainerBase::DispatchConsumerData

Source/Runtime/Experimental/Chaos/Public/EventManager.h, строка 150 · prototype

```
void Chaos::FEventContainerBase::DispatchConsumerData()
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1414062"></a>

## Chaos::TEventContainer::TEventContainer

Source/Runtime/Experimental/Chaos/Public/EventManager.h, строка 164 · function

```
Chaos::TEventContainer::TEventContainer(const Chaos::EMultiBufferMode & BufferMode,TFunction<void (const FPBDRigidsSolver * Solver,PayloadType & EventDataInOut,bool bResetData)> InFunction)
```

AST · строки 164–168

```
165 Инициализирует — : InjectedFunction(InFunction) , EventBuffer(Chaos::FMultiBufferFactory<PayloadType>::CreateBuffer(BufferMode))
167 Пустое тело функции.
```

<a id="sym-1414063"></a>

## Chaos::TEventContainer::TEventContainer

Source/Runtime/Experimental/Chaos/Public/EventManager.h, строка 173 · function

```
Chaos::TEventContainer::TEventContainer(TEventContainer<PayloadType> & Other)
```

AST · строки 173–178

```
175 Записывает в InjectedFunction значение Other.InjectedFunction
176 Записывает в EventBuffer значение MoveTemp(Other.EventBuffer)
177 Записывает в bDispatchInProgress значение Other.bDispatchInProgress
```

<a id="sym-1414064"></a>

## Chaos::TEventContainer::~TEventContainer

Source/Runtime/Experimental/Chaos/Public/EventManager.h, строка 183 · function

```
Chaos::TEventContainer::~TEventContainer()
```

AST · строки 183–192

```
185 Объявляет — UE::TWriteScopeLock ScopeLock(HandlerLock);
187 Перебор — for (TPair<void*, FEventHandlerPtr>& Pair : HandlerMap)
189   Операция — delete Pair.Value
190   Записывает в Pair.Value значение nullptr
```

<a id="sym-1414065"></a>

## Chaos::TEventContainer::RegisterHandler

Source/Runtime/Experimental/Chaos/Public/EventManager.h, строка 197 · function

```
void Chaos::TEventContainer::RegisterHandler(const FEventHandlerPtr & Handler)
```

AST · строки 197–229

```
199 Вызывает check(IsInGameThread())
201 Если (bDispatchInProgress)
203   Объявляет — UE::TWriteScopeLock ScopeLock(DeferredHandlerLock);
204   Вызывает DeferredHandlers.AddUnique(Handler)
206   Завершает вызов без значения
209 Объявляет — UE::TRWScopeLock ScopeLock(HandlerLock, SLT_Write);
211 Вызывает HandlerMap.Add(Handler->GetHandler(), Handler)
212 Объявляет — TArray<UObject*> ProxyOwners;
213 Объявляет — bool bValidProxyFilter = Handler->GetInterestedProxyOwners(ProxyOwners);
215 Если (bValidProxyFilter)
217   Перебор — for(UObject* ProxyOwner : ProxyOwners)
219     Вызывает ProxyOwnerToHandlerMap.Add(ProxyOwner, Handler)
222 Иначе
224   Если (GetProxyToIndexMap(EventBuffer.Get()->GetConsumerBuffer()) != nullptr)
226     Вызывает HandlersNotInProxyOwnerMap.Add(Handler->GetHandler(), Handler)
```

<a id="sym-1414066"></a>

## Chaos::TEventContainer::UnregisterHandler

Source/Runtime/Experimental/Chaos/Public/EventManager.h, строка 234 · function

```
void Chaos::TEventContainer::UnregisterHandler(const void * InHandler)
```

AST · строки 234–270

```
236 Вызывает check(IsInGameThread())
238 Если (bDispatchInProgress)
240   Объявляет — UE::TWriteScopeLock ScopeLock(DeferredHandlerLock);
241   Вызывает DeferredUnregisterHandlers.AddUnique(InHandler)
243   Завершает вызов без значения
246 Объявляет — UE::TWriteScopeLock ScopeLock(HandlerLock);
248 Объявляет — TArray<TPair<UObject*, FEventHandlerPtr>> KeysAndValuesToRemove;
249 Перебор — for(const TPair<UObject*, FEventHandlerPtr>& KeyValue : ProxyOwnerToHandlerMap)
251   Объявляет — const FEventHandlerPtr Value = KeyValue.Value;
252   Если (Value && Value->GetHandler() == InHandler)
254     Вызывает KeysAndValuesToRemove.Add(KeyValue)
258 Перебор — for(const TPair<UObject*, FEventHandlerPtr>& KeyAndValue : KeysAndValuesToRemove)
260   Вызывает ProxyOwnerToHandlerMap.Remove(KeyAndValue.Get<0>(), KeyAndValue.Get<1>())
263 Вызывает HandlersNotInProxyOwnerMap.Remove(InHandler)
265 Если (FEventHandlerPtr* HandlerPtr = HandlerMap.Find(InHandler))
267   Вызывает DeleteHandler(*HandlerPtr)
268   Вызывает HandlerMap.Remove(InHandler)
```

<a id="sym-1414067"></a>

## Chaos::TEventContainer::InjectProducerData

Source/Runtime/Experimental/Chaos/Public/EventManager.h, строка 275 · function

```
void Chaos::TEventContainer::InjectProducerData(const FPBDRigidsSolver * Solver,bool bResetData)
```

AST · строки 275–278

```
277 Вызывает InjectedFunction(Solver, *EventBuffer->AccessProducerBuffer(), bResetData)
```

<a id="sym-1414068"></a>

## Chaos::TEventContainer::DestroyStaleEvents

Source/Runtime/Experimental/Chaos/Public/EventManager.h, строка 281 · function

```
void Chaos::TEventContainer::DestroyStaleEvents(TFunction<void (PayloadType & EventDataInOut)> InFunction)
```

AST · строки 281–284

```
283 Вызывает InFunction(*EventBuffer->AccessProducerBuffer())
```

<a id="sym-1414069"></a>

## Chaos::TEventContainer::AddEvent

Source/Runtime/Experimental/Chaos/Public/EventManager.h, строка 286 · function

```
void Chaos::TEventContainer::AddEvent(TFunction<void (PayloadType & EventDataInOut)> InFunction)
```

AST · строки 286–289

```
288 Вызывает InFunction(*EventBuffer->AccessProducerBuffer())
```

<a id="sym-1414070"></a>

## Chaos::TEventContainer::FlipBufferIfRequired

Source/Runtime/Experimental/Chaos/Public/EventManager.h, строка 294 · function

```
void Chaos::TEventContainer::FlipBufferIfRequired()
```

Передаёт управление EventBuffer->FlipProducer без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 294–297

```
296 Вызывает EventBuffer->FlipProducer()
```

<a id="sym-1414071"></a>

## Chaos::TEventContainer::ResetConsumerBuffer

Source/Runtime/Experimental/Chaos/Public/EventManager.h, строка 302 · function

```
void Chaos::TEventContainer::ResetConsumerBuffer()
```

AST · строки 302–305

```
304 Вызывает EventBuffer->GetConsumerBufferMutable()->Reset()
```

<a id="sym-1414072"></a>

## Chaos::TEventContainer::DispatchConsumerData

Source/Runtime/Experimental/Chaos/Public/EventManager.h, строка 310 · function

```
void Chaos::TEventContainer::DispatchConsumerData()
```

AST · строки 310–377

```
312 Вызывает check(IsInGameThread())
314 Объявляет — const PayloadType* Buffer = EventBuffer.Get()->GetConsumerBuffer();
319 Объявляет — const bool bDispatchEmptyEvents = Private::bEventManagerDispatchEmptyEvents;
320 Если (IsEventDataEmpty(Buffer) && !bDispatchEmptyEvents)
322   Завершает вызов без значения
326 Вызывает UnregisterDeferedHandler()
330 Объявляет — UE::TReadScopeLock ScopeLock(HandlerLock);
334 Объявляет — TGuardValue<bool> ReentrancyGuard(bDispatchInProgress, true);
336 Объявляет — const TMap<IPhysicsProxyBase*, TArray<int32>>* Map = GetProxyToIndexMap(Buffer);
338 Если (Map && Map->Num() + HandlersNotInProxyOwnerMap.Num() < HandlerMap.Num())
340   Если (!ProxyOwnerToHandlerMap.IsEmpty())
342     Объявляет — TSet<FEventHandlerPtr> UniqueHandlers;
343     Вызывает UniqueHandlers.Reserve(Map->Num())
344     Перебор — for(auto& KeyValue : *Map) // Only iterating over objects that are associated with events here
346       Объявляет — const IPhysicsProxyBase* Proxy = KeyValue.Get<0>();
347       Объявляет — const UObject* Owner = Proxy->GetOwner();
348       Цикл — for(TMultiMap<UObject*, FEventHandlerPtr>::TConstKeyIterator It = ProxyOwnerToHandlerMap.CreateConstKeyIterator(Owner); It; ++It)
350         Вызывает UniqueHandlers.Add(It.Value())
354     Перебор — for(const FEventHandlerPtr Handler : UniqueHandlers)
356       Вызывает Handler->HandleEvent(Buffer)
360   Перебор — for(const TPair<void*, FEventHandlerPtr>& Pair : HandlersNotInProxyOwnerMap)
362     Вызывает Pair.Value->HandleEvent(Buffer)
365 Иначе
368   Перебор — for(const TPair<void*, FEventHandlerPtr>& Pair : HandlerMap)
370     Вызывает Pair.Value->HandleEvent(Buffer)
376 Вызывает RegisterDeferedHandler()
```

<a id="sym-1414073"></a>

## Chaos::TEventContainer::UnregisterDeferedHandler

Source/Runtime/Experimental/Chaos/Public/EventManager.h, строка 381 · function

```
void Chaos::TEventContainer::UnregisterDeferedHandler()
```

AST · строки 381–396

```
383 Объявляет — TArray<const void*> DeferredRequests;
386 Объявляет — UE::TWriteScopeLock ScopeLock(DeferredHandlerLock);
388 Записывает в DeferredRequests значение MoveTemp(DeferredUnregisterHandlers)
389 Вызывает check(DeferredUnregisterHandlers.Num() == 0)
392 Перебор — for (const void* HandlerPtr : DeferredRequests)
394   Вызывает UnregisterHandler(HandlerPtr)
```

<a id="sym-1414074"></a>

## Chaos::TEventContainer::RegisterDeferedHandler

Source/Runtime/Experimental/Chaos/Public/EventManager.h, строка 398 · function

```
void Chaos::TEventContainer::RegisterDeferedHandler()
```

AST · строки 398–413

```
400 Объявляет — TArray<FEventHandlerPtr> DeferredRequests;
403 Объявляет — UE::TWriteScopeLock ScopeLock(DeferredHandlerLock);
405 Записывает в DeferredRequests значение MoveTemp(DeferredHandlers)
406 Вызывает check(DeferredHandlers.Num() == 0)
409 Перебор — for (const FEventHandlerPtr& HandlerPtr : DeferredRequests)
411   Вызывает RegisterHandler(HandlerPtr)
```

<a id="sym-1414075"></a>

## Chaos::TEventContainer::DeleteHandler

Source/Runtime/Experimental/Chaos/Public/EventManager.h, строка 415 · function

```
void Chaos::TEventContainer::DeleteHandler(FEventHandlerPtr & HandlerPtr)
```

AST · строки 415–419

```
417 Операция — delete HandlerPtr
418 Записывает в HandlerPtr значение nullptr
```

<a id="sym-1414076"></a>

## Chaos::FEventManager::FLockWriteScope::FLockWriteScope

Source/Runtime/Experimental/Chaos/Public/EventManager.h, строка 459 · prototype

```
Chaos::FEventManager::FLockWriteScope::FLockWriteScope(const FLockWriteScope &)
```

Явное объявление · строки 459–459

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1414077"></a>

## Chaos::FEventManager::FLockWriteScope::operator =

Source/Runtime/Experimental/Chaos/Public/EventManager.h, строка 460 · prototype

```
FLockWriteScope & Chaos::FEventManager::FLockWriteScope::operator =(const FLockWriteScope &)
```

Явное объявление · строки 460–460

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1414078"></a>

## Chaos::FEventManager::FLockWriteScope::FLockWriteScope

Source/Runtime/Experimental/Chaos/Public/EventManager.h, строка 461 · function

```
Chaos::FEventManager::FLockWriteScope::FLockWriteScope(TVariant<FTransactionallySafeRWLock,UE::FTransactionallySafeSharedRecursiveMutex> & Mutex)
```

AST · строки 461–471

```
463 Если (UE::FTransactionallySafeSharedRecursiveMutex* M = Mutex.TryGet<UE::FTransactionallySafeSharedRecursiveMutex>())
465   Вызывает Lock.Emplace<UE::TUniqueLock<UE::FTransactionallySafeSharedRecursiveMutex>>(*M)
467 Иначе
469   Вызывает Lock.Emplace<UE::TWriteScopeLock<FTransactionallySafeRWLock>>(Mutex.Get<FTransactionallySafeRWLock>())
```

<a id="sym-1414079"></a>

## Chaos::FEventManager::FLockReadScope::FLockReadScope

Source/Runtime/Experimental/Chaos/Public/EventManager.h, строка 477 · prototype

```
Chaos::FEventManager::FLockReadScope::FLockReadScope(const FLockReadScope &)
```

Явное объявление · строки 477–477

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1414080"></a>

## Chaos::FEventManager::FLockReadScope::operator =

Source/Runtime/Experimental/Chaos/Public/EventManager.h, строка 478 · prototype

```
FLockReadScope & Chaos::FEventManager::FLockReadScope::operator =(const FLockReadScope &)
```

Явное объявление · строки 478–478

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1414081"></a>

## Chaos::FEventManager::FLockReadScope::FLockReadScope

Source/Runtime/Experimental/Chaos/Public/EventManager.h, строка 479 · function

```
Chaos::FEventManager::FLockReadScope::FLockReadScope(TVariant<FTransactionallySafeRWLock,UE::FTransactionallySafeSharedRecursiveMutex> & Mutex)
```

AST · строки 479–489

```
481 Если (UE::FTransactionallySafeSharedRecursiveMutex* M = Mutex.TryGet<UE::FTransactionallySafeSharedRecursiveMutex>())
483   Вызывает Lock.Emplace<UE::TSharedLock<UE::FTransactionallySafeSharedRecursiveMutex>>(*M)
485 Иначе
487   Вызывает Lock.Emplace<UE::TReadScopeLock<FTransactionallySafeRWLock>>(Mutex.Get<FTransactionallySafeRWLock>())
```

<a id="sym-1414082"></a>

## Chaos::FEventManager::FEventManager

Source/Runtime/Experimental/Chaos/Public/EventManager.h, строка 495 · prototype

```
Chaos::FEventManager::FEventManager(const Chaos::EMultiBufferMode & BufferModeIn)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399429)

<a id="sym-1414083"></a>

## Chaos::FEventManager::~FEventManager

Source/Runtime/Experimental/Chaos/Public/EventManager.h, строка 498 · function

```
Chaos::FEventManager::~FEventManager()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 498–501

```
500 Вызывает Reset()
```

<a id="sym-1414084"></a>

## Chaos::FEventManager::Reset

Source/Runtime/Experimental/Chaos/Public/EventManager.h, строка 506 · prototype

```
void Chaos::FEventManager::Reset()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399430)

Комментарий исходника

```
Clears out every handler and container calling destructors on held items
```

<a id="sym-1414085"></a>

## Chaos::FEventManager::SetBufferMode

Source/Runtime/Experimental/Chaos/Public/EventManager.h, строка 511 · function

```
void Chaos::FEventManager::SetBufferMode(const Chaos::EMultiBufferMode & BufferModeIn)
```

Выполняет присваивание BufferMode из BufferModeIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 511–514

```
513 Записывает в BufferMode значение BufferModeIn
```

<a id="sym-1414086"></a>

## Chaos::FEventManager::RegisterEvent

Source/Runtime/Experimental/Chaos/Public/EventManager.h, строка 520 · function

```
void Chaos::FEventManager::RegisterEvent(const EEventType & EventType,TFunction<void (const Chaos::FPBDRigidsSolver * Solver,PayloadType & EventData,bool bResetData)> InFunction)
```

AST · строки 520–524

```
522 Объявляет — FLockWriteScope ContainerWriteScope(ContainerLock);
523 Вызывает InternalRegisterInjector(FEventID(EventType), new TEventContainer<PayloadType>(BufferMode, InFunction))
```

<a id="sym-1414087"></a>

## Chaos::FEventManager::ClearEvents

Source/Runtime/Experimental/Chaos/Public/EventManager.h, строка 530 · function

```
void Chaos::FEventManager::ClearEvents(const EEventType & EventType,TFunction<void (PayloadType & EventData)> InFunction)
```

AST · строки 530–538

```
532 Объявляет — FLockWriteScope ContainerWriteScope(ContainerLock);
534 Если (TEventContainer<PayloadType>* EventContainer = StaticCast<TEventContainer<PayloadType>*>(EventContainers[FEventID(EventType)]))
536   Вызывает EventContainer->DestroyStaleEvents(InFunction)
```

<a id="sym-1414088"></a>

## Chaos::FEventManager::UnregisterEvent

Source/Runtime/Experimental/Chaos/Public/EventManager.h, строка 543 · prototype

```
void Chaos::FEventManager::UnregisterEvent(const EEventType & EventType)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399431)

Комментарий исходника

```
Unregister specified event from system
```

<a id="sym-1414089"></a>

## Chaos::FEventManager::RegisterHandler

Source/Runtime/Experimental/Chaos/Public/EventManager.h, строка 549 · function

```
void Chaos::FEventManager::RegisterHandler(const EEventType & EventType,HandlerType * Handler,typename TRawEventHandler<PayloadType,HandlerType>::FHandlerFunction HandlerFunction,typename TRawEventHandler<PayloadType,HandlerType>::FInterestedProxyOwnerFunction InterestedProxyOwnerFunction=nullptr)
```

AST · строки 549–555

```
551 Объявляет — const FEventID EventID = FEventID(EventType);
552 Объявляет — FLockReadScope ContainerReadScope(ContainerLock);
553 Вызывает checkf(EventID < EventContainers.Num(), TEXT("Registering event Handler for an event ID that does not exist"))
554 Вызывает EventContainers[EventID]->RegisterHandler(new TRawEventHandler<PayloadType, HandlerType>(Handler, HandlerFunction, InterestedProxyOwnerFunction))
```

<a id="sym-1414090"></a>

## Chaos::FEventManager::UnregisterHandler

Source/Runtime/Experimental/Chaos/Public/EventManager.h, строка 560 · prototype

```
void Chaos::FEventManager::UnregisterHandler(const EEventType & EventType,const void * InHandler)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399432)

Комментарий исходника

```
Unregister the specified event handler
```

<a id="sym-1414091"></a>

## Chaos::FEventManager::FillProducerData

Source/Runtime/Experimental/Chaos/Public/EventManager.h, строка 565 · prototype

```
void Chaos::FEventManager::FillProducerData(const Chaos::FPBDRigidsSolver * Solver,bool bResetData=true)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399433)

Комментарий исходника

```
Called by the solver to invoke the functions that fill the producer side of all the event data buffers
```

<a id="sym-1414092"></a>

## Chaos::FEventManager::FlipBuffersIfRequired

Source/Runtime/Experimental/Chaos/Public/EventManager.h, строка 570 · prototype

```
void Chaos::FEventManager::FlipBuffersIfRequired()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399435)

Комментарий исходника

```
Flips the event data buffer if it is of double or triple buffer type
```

<a id="sym-1414093"></a>

## Chaos::FEventManager::DispatchEvents

Source/Runtime/Experimental/Chaos/Public/EventManager.h, строка 575 · prototype

```
void Chaos::FEventManager::DispatchEvents()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399437)

Комментарий исходника

```
// Dispatch events to the registered handlers
```

<a id="sym-1414094"></a>

## Chaos::FEventManager::EncodeCollisionIndex

Source/Runtime/Experimental/Chaos/Public/EventManager.h, строка 578 · prototype

```
int32 Chaos::FEventManager::EncodeCollisionIndex(int32 ActualCollisionIndex,bool bSwapOrder)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399440)

Комментарий исходника

```
Returns encoded collision index.
```

<a id="sym-1414095"></a>

## Chaos::FEventManager::DecodeCollisionIndex

Source/Runtime/Experimental/Chaos/Public/EventManager.h, строка 580 · prototype

```
int32 Chaos::FEventManager::DecodeCollisionIndex(int32 EncodedCollisionIdx,bool & bSwapOrder)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399441)

Комментарий исходника

```
Returns decoded collision index.
```

<a id="sym-1414096"></a>

## Chaos::FEventManager::AddEvent

Source/Runtime/Experimental/Chaos/Public/EventManager.h, строка 583 · function

```
void Chaos::FEventManager::AddEvent(const EEventType & EventType,TFunction<void (PayloadType & EventData)> InFunction)
```

AST · строки 583–603

```
585 Объявляет — auto ContainerLambda = [this, EventType, InFunction]() { FLockReadScope ContainerReadScope(ContainerLock); if (TEventContainer<PayloadType>* EventContainer = StaticCast<TEventContainer<PayloadType>*>(EventContainers[FEventID(EventType)])) { EventContainer->AddEvent(InFunction); } };
594 Если (BufferMode == EMultiBufferMode::Double)
596   Объявляет — FLockReadScope ResourceReadScope(ResourceLock);
597   Вызывает ContainerLambda()
599 Иначе
601   Вызывает ContainerLambda()
```

<a id="sym-1414097"></a>

## Chaos::FEventManager::AddEvent::__anon7ec164d30102

Source/Runtime/Experimental/Chaos/Public/EventManager.h, строка 586 · function

```
Chaos::FEventManager::AddEvent::__anon7ec164d30102()
```

Лямбда AST · строки 586–592

```
585 Захват лямбды — [this, EventType, InFunction]
587 Объявляет — FLockReadScope ContainerReadScope(ContainerLock);
588 Если (TEventContainer<PayloadType>* EventContainer = StaticCast<TEventContainer<PayloadType>*>(EventContainers[FEventID(EventType)]))
590   Вызывает EventContainer->AddEvent(InFunction)
```

<a id="sym-1414098"></a>

## Chaos::FEventManager::InternalRegisterInjector

Source/Runtime/Experimental/Chaos/Public/EventManager.h, строка 607 · prototype

```
void Chaos::FEventManager::InternalRegisterInjector(const FEventID & EventID,const FEventContainerBasePtr & Container)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399439)

<a id="sym-1414099"></a>

## Chaos::FTimeResource::FTimeResource

Source/Runtime/Experimental/Chaos/Public/EventsData.h, строка 16 · function

```
Chaos::FTimeResource::FTimeResource()
```

AST · строки 16–16

```
16 Инициализирует — : TimeCreated(-TNumericLimits<FReal>::Max())
16 Пустое тело функции.
```

<a id="sym-1414100"></a>

## Chaos::FIndicesByPhysicsProxy::FIndicesByPhysicsProxy

Source/Runtime/Experimental/Chaos/Public/EventsData.h, строка 34 · function

```
Chaos::FIndicesByPhysicsProxy::FIndicesByPhysicsProxy()
```

AST · строки 34–36

```
35 Инициализирует — : PhysicsProxyToIndicesMap(TMap<IPhysicsProxyBase*, TArray<int32>>())
36 Пустое тело функции.
```

<a id="sym-1414101"></a>

## Chaos::FIndicesByPhysicsProxy::Reset

Source/Runtime/Experimental/Chaos/Public/EventsData.h, строка 38 · function

```
void Chaos::FIndicesByPhysicsProxy::Reset()
```

Передаёт управление PhysicsProxyToIndicesMap.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает PhysicsProxyToIndicesMap.Reset()
```

<a id="sym-1414102"></a>

## Chaos::FAllCollisionData::FAllCollisionData

Source/Runtime/Experimental/Chaos/Public/EventsData.h, строка 53 · function

```
Chaos::FAllCollisionData::FAllCollisionData()
```

AST · строки 53–53

```
53 Инициализирует — : AllCollisionsArray(FCollisionDataArray())
53 Пустое тело функции.
```

<a id="sym-1414103"></a>

## Chaos::FAllCollisionData::Reset

Source/Runtime/Experimental/Chaos/Public/EventsData.h, строка 55 · function

```
void Chaos::FAllCollisionData::Reset()
```

Передаёт управление AllCollisionsArray.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает AllCollisionsArray.Reset()
```

<a id="sym-1414104"></a>

## Chaos::FCollisionEventData::FCollisionEventData

Source/Runtime/Experimental/Chaos/Public/EventsData.h, строка 65 · function

```
Chaos::FCollisionEventData::FCollisionEventData()
```

AST · строки 65–65

```
65 Пустое тело функции.
```

<a id="sym-1414105"></a>

## Chaos::FCollisionEventData::Reset

Source/Runtime/Experimental/Chaos/Public/EventsData.h, строка 67 · function

```
void Chaos::FCollisionEventData::Reset()
```

AST · строки 67–71

```
69 Вызывает PhysicsProxyToCollisionIndices.PhysicsProxyToIndicesMap.Reset()
70 Вызывает CollisionData.Reset()
```

<a id="sym-1414106"></a>

## Chaos::FAllBreakingData::FAllBreakingData

Source/Runtime/Experimental/Chaos/Public/EventsData.h, строка 84 · function

```
Chaos::FAllBreakingData::FAllBreakingData()
```

AST · строки 84–84

```
84 Инициализирует — : AllBreakingsArray(FBreakingDataArray()), bHasGlobalEvent(false)
84 Пустое тело функции.
```

<a id="sym-1414107"></a>

## Chaos::FAllBreakingData::Reset

Source/Runtime/Experimental/Chaos/Public/EventsData.h, строка 86 · function

```
void Chaos::FAllBreakingData::Reset()
```

AST · строки 86–90

```
88 Вызывает AllBreakingsArray.Reset()
89 Записывает в bHasGlobalEvent значение false
```

<a id="sym-1414108"></a>

## Chaos::FBreakingEventData::FBreakingEventData

Source/Runtime/Experimental/Chaos/Public/EventsData.h, строка 98 · function

```
Chaos::FBreakingEventData::FBreakingEventData()
```

AST · строки 98–98

```
98 Пустое тело функции.
```

<a id="sym-1414109"></a>

## Chaos::FBreakingEventData::Reset

Source/Runtime/Experimental/Chaos/Public/EventsData.h, строка 100 · function

```
void Chaos::FBreakingEventData::Reset()
```

AST · строки 100–104

```
102 Вызывает BreakingData.Reset()
103 Вызывает PhysicsProxyToBreakingIndices.PhysicsProxyToIndicesMap.Reset()
```

<a id="sym-1414110"></a>

## Chaos::FAllTrailingData::FAllTrailingData

Source/Runtime/Experimental/Chaos/Public/EventsData.h, строка 117 · function

```
Chaos::FAllTrailingData::FAllTrailingData()
```

AST · строки 117–117

```
117 Инициализирует — : AllTrailingsArray(FTrailingDataArray()), bHasGlobalEvent(false)
117 Пустое тело функции.
```

<a id="sym-1414111"></a>

## Chaos::FAllTrailingData::Reset

Source/Runtime/Experimental/Chaos/Public/EventsData.h, строка 119 · function

```
void Chaos::FAllTrailingData::Reset()
```

AST · строки 119–123

```
121 Вызывает AllTrailingsArray.Reset()
122 Записывает в bHasGlobalEvent значение false
```

<a id="sym-1414112"></a>

## Chaos::FTrailingEventData::FTrailingEventData

Source/Runtime/Experimental/Chaos/Public/EventsData.h, строка 132 · function

```
Chaos::FTrailingEventData::FTrailingEventData()
```

AST · строки 132–132

```
132 Пустое тело функции.
```

<a id="sym-1414113"></a>

## Chaos::FTrailingEventData::Reset

Source/Runtime/Experimental/Chaos/Public/EventsData.h, строка 134 · function

```
void Chaos::FTrailingEventData::Reset()
```

AST · строки 134–138

```
136 Вызывает TrailingData.Reset()
137 Вызывает PhysicsProxyToTrailingIndices.Reset()
```

<a id="sym-1414114"></a>

## Chaos::FAllRemovalData::FAllRemovalData

Source/Runtime/Experimental/Chaos/Public/EventsData.h, строка 151 · function

```
Chaos::FAllRemovalData::FAllRemovalData()
```

AST · строки 151–151

```
151 Инициализирует — : AllRemovalArray(FRemovalDataArray())
151 Пустое тело функции.
```

<a id="sym-1414115"></a>

## Chaos::FAllRemovalData::Reset

Source/Runtime/Experimental/Chaos/Public/EventsData.h, строка 153 · function

```
void Chaos::FAllRemovalData::Reset()
```

Передаёт управление AllRemovalArray.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 153–156

```
155 Вызывает AllRemovalArray.Reset()
```

<a id="sym-1414116"></a>

## Chaos::FRemovalEventData::FRemovalEventData

Source/Runtime/Experimental/Chaos/Public/EventsData.h, строка 164 · function

```
Chaos::FRemovalEventData::FRemovalEventData()
```

AST · строки 164–164

```
164 Пустое тело функции.
```

<a id="sym-1414117"></a>

## Chaos::FRemovalEventData::Reset

Source/Runtime/Experimental/Chaos/Public/EventsData.h, строка 166 · function

```
void Chaos::FRemovalEventData::Reset()
```

AST · строки 166–170

```
168 Вызывает RemovalData.Reset()
169 Вызывает PhysicsProxyToRemovalIndices.PhysicsProxyToIndicesMap.Reset()
```

<a id="sym-1414118"></a>

## Chaos::FSleepingEventData::FSleepingEventData

Source/Runtime/Experimental/Chaos/Public/EventsData.h, строка 178 · function

```
Chaos::FSleepingEventData::FSleepingEventData()
```

AST · строки 178–178

```
178 Пустое тело функции.
```

<a id="sym-1414119"></a>

## Chaos::FSleepingEventData::Reset

Source/Runtime/Experimental/Chaos/Public/EventsData.h, строка 180 · function

```
void Chaos::FSleepingEventData::Reset()
```

Передаёт управление SleepingData.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 180–183

```
182 Вызывает SleepingData.Reset()
```

<a id="sym-1414120"></a>

## Chaos::FAllCrumblingData::FAllCrumblingData

Source/Runtime/Experimental/Chaos/Public/EventsData.h, строка 193 · function

```
Chaos::FAllCrumblingData::FAllCrumblingData()
```

AST · строки 193–193

```
193 Инициализирует — : AllCrumblingsArray(FCrumblingDataArray()), bHasGlobalEvent(false)
193 Пустое тело функции.
```

<a id="sym-1414121"></a>

## Chaos::FAllCrumblingData::Reset

Source/Runtime/Experimental/Chaos/Public/EventsData.h, строка 195 · function

```
void Chaos::FAllCrumblingData::Reset()
```

AST · строки 195–199

```
197 Вызывает AllCrumblingsArray.Reset()
198 Записывает в bHasGlobalEvent значение false
```

<a id="sym-1414122"></a>

## Chaos::FCrumblingEventData::FCrumblingEventData

Source/Runtime/Experimental/Chaos/Public/EventsData.h, строка 207 · function

```
Chaos::FCrumblingEventData::FCrumblingEventData()
```

AST · строки 207–207

```
207 Пустое тело функции.
```

<a id="sym-1414123"></a>

## Chaos::FCrumblingEventData::Reset

Source/Runtime/Experimental/Chaos/Public/EventsData.h, строка 209 · function

```
void Chaos::FCrumblingEventData::Reset()
```

AST · строки 209–213

```
211 Вызывает CrumblingData.Reset()
212 Вызывает PhysicsProxyToCrumblingIndices.Reset()
```

<a id="sym-1414124"></a>

## Chaos::FCrumblingEventData::Reserve

Source/Runtime/Experimental/Chaos/Public/EventsData.h, строка 215 · function

```
void Chaos::FCrumblingEventData::Reserve(int32 Num)
```

Передаёт управление CrumblingData.AllCrumblingsArray.Reserve с аргументами Num. Сам вызов записан как отдельная инструкция.

AST · строки 215–218

```
217 Вызывает CrumblingData.AllCrumblingsArray.Reserve(Num)
```

<a id="sym-1414125"></a>

## Chaos::FCrumblingEventData::SetTimeCreated

Source/Runtime/Experimental/Chaos/Public/EventsData.h, строка 220 · function

```
void Chaos::FCrumblingEventData::SetTimeCreated(FReal TimeCreatedIn)
```

Выполняет присваивание CrumblingData.TimeCreated из TimeCreatedIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 220–223

```
222 Записывает в CrumblingData.TimeCreated значение TimeCreatedIn
```

<a id="sym-1414126"></a>

## Chaos::FCrumblingEventData::AddCrumbling

Source/Runtime/Experimental/Chaos/Public/EventsData.h, строка 225 · function

```
void Chaos::FCrumblingEventData::AddCrumbling(const FCrumblingData & CrumblingToAdd)
```

AST · строки 225–230

```
227 Объявляет — const int32 NewIndex = CrumblingData.AllCrumblingsArray.Emplace(CrumblingToAdd);
228 Объявляет — TArray<int32>& Indices = PhysicsProxyToCrumblingIndices.PhysicsProxyToIndicesMap.FindOrAdd(CrumblingToAdd.Proxy);
229 Вызывает Indices.Add(NewIndex)
```

<a id="sym-1414127"></a>

## Chaos::IsEventDataEmpty

Source/Runtime/Experimental/Chaos/Public/EventsData.h, строка 237 · function

```
bool Chaos::IsEventDataEmpty(const PayloadType * Buffer)
```

AST · строки 237–272

```
239 Если (!Buffer)
241   Возвращает false
244 Если (std::is_same_v<PayloadType, FCollisionEventData>)
246   Возвращает Buffer->CollisionData.AllCollisionsArray.IsEmpty()
248 Иначе
248   Если (std::is_same_v<PayloadType, FBreakingEventData>)
250     Возвращает Buffer->BreakingData.AllBreakingsArray.IsEmpty()
252   Иначе
252     Если (std::is_same_v<PayloadType, FTrailingEventData>)
254       Возвращает Buffer->TrailingData.AllTrailingsArray.IsEmpty()
256     Иначе
256       Если (std::is_same_v<PayloadType, FRemovalEventData>)
258         Возвращает Buffer->RemovalData.AllRemovalArray.IsEmpty()
260       Иначе
260         Если (std::is_same_v<PayloadType, FSleepingEventData>)
262           Возвращает Buffer->SleepingData.IsEmpty()
264         Иначе
264           Если (std::is_same_v<PayloadType, FCrumblingEventData>)
266             Возвращает Buffer->CrumblingData.AllCrumblingsArray.IsEmpty()
268           Иначе
270             Возвращает false
```

<a id="sym-1414128"></a>

## Chaos::GetProxyToIndexMap

Source/Runtime/Experimental/Chaos/Public/EventsData.h, строка 275 · function

```
const TMap<IPhysicsProxyBase *,TArray<int32>> * Chaos::GetProxyToIndexMap(const PayloadType * Buffer)
```

AST · строки 275–310

```
277 Если (!Buffer)
279   Возвращает nullptr
282 Если (std::is_same_v<PayloadType, FCollisionEventData>)
284   Возвращает &Buffer->PhysicsProxyToCollisionIndices.PhysicsProxyToIndicesMap
286 Иначе
286   Если (std::is_same_v<PayloadType, FBreakingEventData>)
288     Возвращает &Buffer->PhysicsProxyToBreakingIndices.PhysicsProxyToIndicesMap
290   Иначе
290     Если (std::is_same_v<PayloadType, FTrailingEventData>)
292       Возвращает nullptr
294     Иначе
294       Если (std::is_same_v<PayloadType, FRemovalEventData>)
296         Возвращает &Buffer->PhysicsProxyToRemovalIndices.PhysicsProxyToIndicesMap
298       Иначе
298         Если (std::is_same_v<PayloadType, FSleepingEventData>)
300           Возвращает nullptr
302         Иначе
302           Если (std::is_same_v<PayloadType, FCrumblingEventData>)
304             Возвращает &Buffer->PhysicsProxyToCrumblingIndices.PhysicsProxyToIndicesMap
306           Иначе
308             Возвращает nullptr
```

<a id="sym-1414129"></a>

## Chaos::FCollidingDataIndex::FCollidingDataIndex

Source/Runtime/Experimental/Chaos/Public/EventsData.h, строка 322 · function

```
Chaos::FCollidingDataIndex::FCollidingDataIndex()
```

AST · строки 322–326

```
323 Инициализирует — : ProxyIndex(0) , CollisionIndex(INDEX_NONE)
325 Пустое тело функции.
```

<a id="sym-1414130"></a>

## Chaos::FCollidingDataIndex::FCollidingDataIndex

Source/Runtime/Experimental/Chaos/Public/EventsData.h, строка 330 · function

```
Chaos::FCollidingDataIndex::FCollidingDataIndex(int32 InCollisionIndex,int32 InProxyIndex)
```

AST · строки 330–337

```
331 Инициализирует — : ProxyIndex(InProxyIndex) , CollisionIndex(InCollisionIndex)
334 Вызывает check(InCollisionIndex >= 0)
335 Вызывает check(InProxyIndex >= 0)
336 Вызывает check(InProxyIndex <= 1)
```

<a id="sym-1414131"></a>

## Chaos::FCollidingDataIndex::Reset

Source/Runtime/Experimental/Chaos/Public/EventsData.h, строка 340 · function

```
void Chaos::FCollidingDataIndex::Reset()
```

AST · строки 340–344

```
342 Записывает в ProxyIndex значение 0
343 Записывает в CollisionIndex значение INDEX_NONE
```

<a id="sym-1414132"></a>

## Chaos::FCollidingDataIndex::IsValid

Source/Runtime/Experimental/Chaos/Public/EventsData.h, строка 347 · function

```
bool Chaos::FCollidingDataIndex::IsValid() const
```

Результат определяет оператор >= для левого операнда CollisionIndex и правого операнда 0.

AST · строки 347–350

```
349 Возвращает CollisionIndex >= 0
```

<a id="sym-1414133"></a>

## Chaos::FCollidingDataIndex::GetIndex

Source/Runtime/Experimental/Chaos/Public/EventsData.h, строка 353 · function

```
int32 Chaos::FCollidingDataIndex::GetIndex() const
```

AST · строки 353–356

```
355 Возвращает CollisionIndex
```

<a id="sym-1414134"></a>

## Chaos::FCollidingDataIndex::GetProxyIndex

Source/Runtime/Experimental/Chaos/Public/EventsData.h, строка 359 · function

```
int32 Chaos::FCollidingDataIndex::GetProxyIndex() const
```

AST · строки 359–362

```
361 Возвращает ProxyIndex
```

<a id="sym-1414135"></a>

## Chaos::FCollisionEventDataIterator::FCollisionEventDataIterator

Source/Runtime/Experimental/Chaos/Public/EventsData.h, строка 392 · prototype

```
Chaos::FCollisionEventDataIterator::FCollisionEventDataIterator(const TArrayView<const IPhysicsProxyBase * > & InProxies,const Chaos::FCollisionEventData & InCollisionEventData)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399442)

<a id="sym-1414136"></a>

## Chaos::FCollisionEventDataIterator::Reset

Source/Runtime/Experimental/Chaos/Public/EventsData.h, строка 395 · prototype

```
void Chaos::FCollisionEventDataIterator::Reset()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399443)

Комментарий исходника

```
Reset the iterator to point at the first FCollidingData for the first proxy that has any collisions.
```

<a id="sym-1414137"></a>

## Chaos::FCollisionEventDataIterator::Next

Source/Runtime/Experimental/Chaos/Public/EventsData.h, строка 399 · prototype

```
void Chaos::FCollisionEventDataIterator::Next()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399444)

Комментарий исходника

```
Move to the next collision. If we have reached the end of collisions for the current proxy,
move to the next proxy with collisions and select its first collision.
```

<a id="sym-1414138"></a>

## Chaos::FCollisionEventDataIterator::GetCurrentCollidingDataIndex

Source/Runtime/Experimental/Chaos/Public/EventsData.h, строка 403 · prototype

```
FCollidingDataIndex Chaos::FCollisionEventDataIterator::GetCurrentCollidingDataIndex() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399445)

Комментарий исходника

```
Get the index of the current collision in the CollisionEventData's CollidingData array
or INDEX_NONE if we have reached the end of the collisions for all proxies.
```

<a id="sym-1414139"></a>

## Chaos::FCollisionEventDataIterator::GetCurrentProxy

Source/Runtime/Experimental/Chaos/Public/EventsData.h, строка 407 · prototype

```
const IPhysicsProxyBase * Chaos::FCollisionEventDataIterator::GetCurrentProxy() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399446)

Комментарий исходника

```
Get the Proxy that the iterator is currently pointing to
or null if we have reached the end of the collisions for all proxies.
```

<a id="sym-1414140"></a>

## Chaos::FCollisionEventDataIterator::IsFinished

Source/Runtime/Experimental/Chaos/Public/EventsData.h, строка 410 · function

```
bool Chaos::FCollisionEventDataIterator::IsFinished() const
```

AST · строки 410–413

```
412 Возвращает (ProxyIndex >= Proxies.Num())
```

<a id="sym-1414141"></a>

## Chaos::FCollisionEventDataIterator::operator bool

Source/Runtime/Experimental/Chaos/Public/EventsData.h, строка 416 · function

```
Chaos::FCollisionEventDataIterator::operator bool() const
```

Границы Ctags · строки 416–419

```
418 Возвращает !IsFinished()
```

<a id="sym-1414142"></a>

## Chaos::FCollisionEventDataIterator::operator ++

Source/Runtime/Experimental/Chaos/Public/EventsData.h, строка 422 · function

```
FCollisionEventDataIterator & Chaos::FCollisionEventDataIterator::operator ++()
```

Границы Ctags · строки 422–426

```
424 Вызывает Next()
425 Возвращает *this
```

<a id="sym-1414143"></a>

## Chaos::FCollisionEventDataIterator::operator ++

Source/Runtime/Experimental/Chaos/Public/EventsData.h, строка 432 · prototype

```
FCollisionEventDataIterator Chaos::FCollisionEventDataIterator::operator ++(int)
```

Явное объявление · строки 432–432

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1414144"></a>

## TFieldArrayView::TFieldArrayView

Source/Runtime/Experimental/Chaos/Public/Field/FieldArrayView.h, строка 26 · function

```
TFieldArrayView::TFieldArrayView(TArray<ElementType> & InElementArray,const SizeType InArrayOffset,const SizeType InArrayNum)
```

AST · строки 26–32

```
27 Инициализирует — : ElementArray(InElementArray) , ArrayOffset(InArrayOffset) , ArrayNum(InArrayNum)
31 Вызывает checkf(InArrayOffset + InArrayNum <= ElementArray.Num(), TEXT("Field array size out of bounds: %i from an array of size %i"), InArrayOffset + InArrayNum, ElementArray.Num())
```

<a id="sym-1414145"></a>

## TFieldArrayView::GetData

Source/Runtime/Experimental/Chaos/Public/Field/FieldArrayView.h, строка 39 · function

```
ElementType * TFieldArrayView::GetData() const
```

AST · строки 39–42

```
41 Возвращает ElementArray.GetData() + ArrayOffset
```

<a id="sym-1414146"></a>

## TFieldArrayView::GetTypeSize

Source/Runtime/Experimental/Chaos/Public/Field/FieldArrayView.h, строка 49 · function

```
size_t TFieldArrayView::GetTypeSize()
```

Возвращает результат sizeof с аргументами ElementType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает sizeof(ElementType)
```

<a id="sym-1414147"></a>

## TFieldArrayView::GetTypeAlignment

Source/Runtime/Experimental/Chaos/Public/Field/FieldArrayView.h, строка 57 · function

```
size_t TFieldArrayView::GetTypeAlignment()
```

Возвращает результат alignof с аргументами ElementType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает alignof(ElementType)
```

<a id="sym-1414148"></a>

## TFieldArrayView::CheckInvariants

Source/Runtime/Experimental/Chaos/Public/Field/FieldArrayView.h, строка 66 · function

```
void TFieldArrayView::CheckInvariants() const
```

Передаёт управление checkSlow с аргументами ArrayNum >= 0. Сам вызов записан как отдельная инструкция.

AST · строки 66–69

```
68 Вызывает checkSlow(ArrayNum >= 0)
```

<a id="sym-1414149"></a>

## TFieldArrayView::RangeCheck

Source/Runtime/Experimental/Chaos/Public/Field/FieldArrayView.h, строка 76 · function

```
void TFieldArrayView::RangeCheck(SizeType Index) const
```

AST · строки 76–81

```
78 Вызывает CheckInvariants()
80 Вызывает checkf((Index >= 0) & (Index < ArrayNum), TEXT("Array index out of bounds: %i from an array of size %i"), Index, ArrayNum)
```

<a id="sym-1414150"></a>

## TFieldArrayView::IsValidIndex

Source/Runtime/Experimental/Chaos/Public/Field/FieldArrayView.h, строка 90 · function

```
bool TFieldArrayView::IsValidIndex(SizeType Index) const
```

AST · строки 90–93

```
92 Возвращает (Index >= 0) && (Index < ArrayNum)
```

<a id="sym-1414151"></a>

## TFieldArrayView::IsEmpty

Source/Runtime/Experimental/Chaos/Public/Field/FieldArrayView.h, строка 101 · function

```
bool TFieldArrayView::IsEmpty() const
```

Результат определяет оператор == для левого операнда ArrayNum и правого операнда 0.

AST · строки 101–104

```
103 Возвращает ArrayNum == 0
```

<a id="sym-1414152"></a>

## TFieldArrayView::Num

Source/Runtime/Experimental/Chaos/Public/Field/FieldArrayView.h, строка 111 · function

```
SizeType TFieldArrayView::Num() const
```

AST · строки 111–114

```
113 Возвращает ArrayNum
```

<a id="sym-1414153"></a>

## TFieldArrayView::operator []

Source/Runtime/Experimental/Chaos/Public/Field/FieldArrayView.h, строка 121 · function

```
ElementType & TFieldArrayView::operator [](SizeType Index) const
```

Границы Ctags · строки 121–125

```
123 Вызывает RangeCheck(Index)
124 Возвращает ElementArray[ArrayOffset + Index]
```

<a id="sym-1414154"></a>

## TFieldArrayView::begin

Source/Runtime/Experimental/Chaos/Public/Field/FieldArrayView.h, строка 131 · function

```
ElementType * TFieldArrayView::begin() const
```

Возвращает результат GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–131

```
131 Возвращает GetData()
```

<a id="sym-1414155"></a>

## TFieldArrayView::end

Source/Runtime/Experimental/Chaos/Public/Field/FieldArrayView.h, строка 132 · function

```
ElementType * TFieldArrayView::end() const
```

AST · строки 132–132

```
132 Возвращает GetData() + Num()
```

<a id="sym-1414156"></a>

## FFieldContextIndex::FFieldContextIndex

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 23 · function

```
FFieldContextIndex::FFieldContextIndex(int32 InSample=INDEX_NONE,int32 InResult=INDEX_NONE)
```

AST · строки 23–26

```
24 Инициализирует — : Sample(InSample) , Result(InResult)
26 Пустое тело функции.
```

<a id="sym-1414157"></a>

## FFieldContextIndex::ContiguousIndices

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 28 · function

```
void FFieldContextIndex::ContiguousIndices(TArray<FFieldContextIndex> & Array,const int NumParticles,const bool bForce=true)
```

AST · строки 28–42

```
33 Если (bForce)
35   Вызывает Array.SetNum(NumParticles)
36   Цикл — for(int32 i = 0; i < Array.Num(); ++i)
38     Записывает в Array[i].Result значение i
39     Записывает в Array[i].Sample значение i
```

<a id="sym-1414158"></a>

## ResetResultsArray

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 104 · function

```
void ResetResultsArray(const int32 FieldSize,TArray<FieldType> & FieldArray,const FieldType DefaultValue)
```

AST · строки 104–111

```
106 Вызывает FieldArray.SetNum(FieldSize, EAllowShrinking::No)
107 Цикл — for (int32 i = 0; i < FieldSize; ++i)
109   Записывает в FieldArray[i] значение DefaultValue
```

<a id="sym-1414159"></a>

## ResetResultsArrays

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 115 · function

```
void ResetResultsArrays(const int32 FieldSize,const TArray<EFieldCommandOutputType> & FieldTargets,TArray<FieldType> FieldArray[(uint8)EFieldCommandOutputType::NumOutputs],const FieldType DefaultValue)
```

AST · строки 115–124

```
117 Перебор — for (const EFieldCommandOutputType& FieldTarget : FieldTargets)
119   Если (FieldTarget < EFieldCommandOutputType::NumOutputs)
121     Вызывает ResetResultsArray(FieldSize, FieldArray[FieldTarget], DefaultValue)
```

<a id="sym-1414160"></a>

## EmptyResultsArray

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 128 · function

```
void EmptyResultsArray(TArray<FieldType> & FieldArray)
```

Передаёт управление FieldArray.SetNum с аргументами 0, EAllowShrinking::No. Сам вызов записан как отдельная инструкция.

AST · строки 128–131

```
130 Вызывает FieldArray.SetNum(0, EAllowShrinking::No)
```

<a id="sym-1414161"></a>

## EmptyResultsArrays

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 135 · function

```
void EmptyResultsArrays(const TArray<EFieldCommandOutputType> & FieldTargets,TArray<FieldType> FieldArray[(uint8)EFieldCommandOutputType::NumOutputs])
```

AST · строки 135–144

```
137 Перебор — for (const EFieldCommandOutputType& FieldTarget : FieldTargets)
139   Если (FieldTarget < EFieldCommandOutputType::NumOutputs)
141     Вызывает EmptyResultsArray(FieldArray[(uint8)FieldTarget])
```

<a id="sym-1414162"></a>

## FFieldSystemMetaData::~FFieldSystemMetaData

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 169 · prototype

```
FFieldSystemMetaData::~FFieldSystemMetaData()
```

Явное объявление · строки 169–169

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1414163"></a>

## FFieldSystemMetaData::Type

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 170 · prototype

```
EMetaType FFieldSystemMetaData::Type() const
```

Явное объявление · строки 170–170

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1414164"></a>

## FFieldSystemMetaData::NewCopy

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 171 · prototype

```
FFieldSystemMetaData * FFieldSystemMetaData::NewCopy() const
```

Явное объявление · строки 171–171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1414165"></a>

## FFieldSystemMetaDataProcessingResolution::FFieldSystemMetaDataProcessingResolution

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 177 · function

```
FFieldSystemMetaDataProcessingResolution::FFieldSystemMetaDataProcessingResolution(EFieldResolutionType ProcessingResolutionIn)
```

AST · строки 177–177

```
177 Инициализирует — : ProcessingResolution(ProcessingResolutionIn)
177 Пустое тело функции.
```

<a id="sym-1414166"></a>

## FFieldSystemMetaDataProcessingResolution::~FFieldSystemMetaDataProcessingResolution

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 178 · prototype

```
FFieldSystemMetaDataProcessingResolution::~FFieldSystemMetaDataProcessingResolution()
```

Явное объявление · строки 178–178

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1414167"></a>

## FFieldSystemMetaDataProcessingResolution::Type

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 179 · function

```
EMetaType FFieldSystemMetaDataProcessingResolution::Type() const
```

AST · строки 179–179

```
179 Возвращает EMetaType::ECommandData_ProcessingResolution
```

<a id="sym-1414168"></a>

## FFieldSystemMetaDataProcessingResolution::NewCopy

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 180 · function

```
FFieldSystemMetaData * FFieldSystemMetaDataProcessingResolution::NewCopy() const
```

AST · строки 180–180

```
180 Возвращает new FFieldSystemMetaDataProcessingResolution(ProcessingResolution)
```

<a id="sym-1414169"></a>

## FFieldSystemMetaDataFilter::FFieldSystemMetaDataFilter

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 187 · function

```
FFieldSystemMetaDataFilter::FFieldSystemMetaDataFilter(EFieldFilterType FilterTypeIn,EFieldObjectType ObjectTypeIn,EFieldPositionType PositionTypeIn)
```

AST · строки 187–187

```
187 Инициализирует — : FilterType(FilterTypeIn), ObjectType(ObjectTypeIn), PositionType(PositionTypeIn)
187 Пустое тело функции.
```

<a id="sym-1414170"></a>

## FFieldSystemMetaDataFilter::~FFieldSystemMetaDataFilter

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 188 · prototype

```
FFieldSystemMetaDataFilter::~FFieldSystemMetaDataFilter()
```

Явное объявление · строки 188–188

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1414171"></a>

## FFieldSystemMetaDataFilter::Type

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 189 · function

```
EMetaType FFieldSystemMetaDataFilter::Type() const
```

AST · строки 189–189

```
189 Возвращает EMetaType::ECommandData_Filter
```

<a id="sym-1414172"></a>

## FFieldSystemMetaDataFilter::NewCopy

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 190 · function

```
FFieldSystemMetaData * FFieldSystemMetaDataFilter::NewCopy() const
```

AST · строки 190–190

```
190 Возвращает new FFieldSystemMetaDataFilter(FilterType, ObjectType, PositionType)
```

<a id="sym-1414173"></a>

## FFieldSystemMetaDataResults::FFieldSystemMetaDataResults

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 200 · function

```
FFieldSystemMetaDataResults::FFieldSystemMetaDataResults(const TFieldArrayView<T> & ResultsIn)
```

AST · строки 200–200

```
200 Инициализирует — : Results(ResultsIn)
200 Пустое тело функции.
```

<a id="sym-1414174"></a>

## FFieldSystemMetaDataResults::~FFieldSystemMetaDataResults

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 201 · prototype

```
FFieldSystemMetaDataResults::~FFieldSystemMetaDataResults()
```

Явное объявление · строки 201–201

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1414175"></a>

## FFieldSystemMetaDataResults::Type

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 202 · function

```
EMetaType FFieldSystemMetaDataResults::Type() const
```

AST · строки 202–202

```
202 Возвращает EMetaType::ECommandData_Results
```

<a id="sym-1414176"></a>

## FFieldSystemMetaDataResults::NewCopy

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 203 · function

```
FFieldSystemMetaData * FFieldSystemMetaDataResults::NewCopy() const
```

AST · строки 203–203

```
203 Возвращает new FFieldSystemMetaDataResults(Results)
```

<a id="sym-1414177"></a>

## FFieldSystemMetaDataIteration::FFieldSystemMetaDataIteration

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 210 · function

```
FFieldSystemMetaDataIteration::FFieldSystemMetaDataIteration(int32 IterationsIn)
```

AST · строки 210–210

```
210 Инициализирует — : Iterations(IterationsIn)
210 Пустое тело функции.
```

<a id="sym-1414178"></a>

## FFieldSystemMetaDataIteration::~FFieldSystemMetaDataIteration

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 211 · prototype

```
FFieldSystemMetaDataIteration::~FFieldSystemMetaDataIteration()
```

Явное объявление · строки 211–211

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1414179"></a>

## FFieldSystemMetaDataIteration::Type

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 212 · function

```
EMetaType FFieldSystemMetaDataIteration::Type() const
```

AST · строки 212–212

```
212 Возвращает EMetaType::ECommandData_Iteration
```

<a id="sym-1414180"></a>

## FFieldSystemMetaDataIteration::NewCopy

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 213 · function

```
FFieldSystemMetaData * FFieldSystemMetaDataIteration::NewCopy() const
```

AST · строки 213–213

```
213 Возвращает new FFieldSystemMetaDataIteration(Iterations)
```

<a id="sym-1414181"></a>

## FFieldSystemMetaDataCulling::FFieldSystemMetaDataCulling

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 221 · function

```
FFieldSystemMetaDataCulling::FFieldSystemMetaDataCulling(TArray<FFieldContextIndex> & CullingIndicesIn)
```

AST · строки 221–224

```
222 Инициализирует — : bCullingActive(false) , CullingIndices(CullingIndicesIn)
224 Пустое тело функции.
```

<a id="sym-1414182"></a>

## FFieldSystemMetaDataCulling::~FFieldSystemMetaDataCulling

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 226 · prototype

```
FFieldSystemMetaDataCulling::~FFieldSystemMetaDataCulling()
```

Явное объявление · строки 226–226

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1414183"></a>

## FFieldSystemMetaDataCulling::Type

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 228 · function

```
EMetaType FFieldSystemMetaDataCulling::Type() const
```

AST · строки 228–231

```
230 Возвращает EMetaType::ECommandData_Culling
```

<a id="sym-1414184"></a>

## FFieldSystemMetaDataCulling::NewCopy

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 232 · function

```
FFieldSystemMetaData * FFieldSystemMetaDataCulling::NewCopy() const
```

AST · строки 232–235

```
234 Возвращает new FFieldSystemMetaDataCulling(CullingIndices)
```

<a id="sym-1414185"></a>

## FFieldContext::FFieldContext

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 246 · prototype

```
FFieldContext::FFieldContext()
```

Явное объявление · строки 246–246

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1414186"></a>

## FFieldContext::FFieldContext

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 248 · prototype

```
FFieldContext::FFieldContext(const FFieldContext &)
```

Явное объявление · строки 248–248

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1414187"></a>

## FFieldContext::FFieldContext

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 249 · prototype

```
FFieldContext::FFieldContext(FFieldContext &&)
```

Явное объявление · строки 249–249

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1414188"></a>

## FFieldContext::operator =

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 250 · prototype

```
FFieldContext & FFieldContext::operator =(const FFieldContext &)
```

Явное объявление · строки 250–250

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1414189"></a>

## FFieldContext::operator =

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 251 · prototype

```
FFieldContext & FFieldContext::operator =(FFieldContext &&)
```

Явное объявление · строки 251–251

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1414190"></a>

## FFieldContext::FFieldContext

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 253 · function

```
FFieldContext::FFieldContext(const TFieldArrayView<FFieldContextIndex> & SampleIndicesIn,const TFieldArrayView<FVector> & SamplePositionsIn,const UniquePointerMap & MetaDataIn,const Chaos::FReal TimeSecondsIn,TArray<FVector> & VectorResultsIn,TArray<float> & ScalarResultsIn,TArray<int32> & IntegerResultsIn,TArray<FFieldContextIndex> & IndexResultsIn,TArray<FFieldContextIndex> & CullingResultsIn)
```

AST · строки 253–272

```
256 Инициализирует — : SampleIndices(SampleIndicesIn) , SamplePositions(SamplePositionsIn) , TimeSeconds(TimeSecondsIn) , VectorResults(VectorResultsIn) , ScalarResults(ScalarResultsIn) , IntegerResults(IntegerResultsIn) , IndexResults(IndexResultsIn)
265 Перебор — for (const TPair<FFieldSystemMetaData::EMetaType, TUniquePtr<FFieldSystemMetaData>>& Meta : MetaDataIn)
267   Записывает в MetaData.Add(Meta.Key) значение Meta.Value.Get()
270 Записывает в CullingData значение MakeUnique<FFieldSystemMetaDataCulling>(CullingResultsIn)
271 Вызывает MetaData.Add(FFieldSystemMetaData::EMetaType::ECommandData_Culling, CullingData.Get())
```

<a id="sym-1414191"></a>

## FFieldContext::FFieldContext

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 273 · function

```
FFieldContext::FFieldContext(const TFieldArrayView<FFieldContextIndex> & SampleIndicesIn,const TFieldArrayView<FVector> & SamplePositionsIn,const PointerMap & MetaDataIn,const Chaos::FReal TimeSecondsIn,TArray<FVector> & VectorResultsIn,TArray<float> & ScalarResultsIn,TArray<int32> & IntegerResultsIn,TArray<FFieldContextIndex> & IndexResultsIn,TArray<FFieldContextIndex> & CullingResultsIn)
```

AST · строки 273–287

```
276 Инициализирует — : SampleIndices(SampleIndicesIn) , SamplePositions(SamplePositionsIn) , MetaData(MetaDataIn) , TimeSeconds(TimeSecondsIn) , VectorResults(VectorResultsIn) , ScalarResults(ScalarResultsIn) , IntegerResults(IntegerResultsIn) , IndexResults(IndexResultsIn)
285 Записывает в CullingData значение MakeUnique<FFieldSystemMetaDataCulling>(CullingResultsIn)
286 Вызывает MetaData.Add(FFieldSystemMetaData::EMetaType::ECommandData_Culling, CullingData.Get())
```

<a id="sym-1414192"></a>

## FFieldContext::FFieldContext

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 289 · function

```
FFieldContext::FFieldContext(FFieldExecutionDatas & ExecutionDatas,const UniquePointerMap & MetaDataIn,const Chaos::FReal TimeSecondsIn)
```

AST · строки 289–306

```
291 Инициализирует — : SampleIndices(ExecutionDatas.SampleIndices, 0, ExecutionDatas.SampleIndices.Num()) , SamplePositions(ExecutionDatas.SamplePositions, 0, ExecutionDatas.SamplePositions.Num()) , TimeSeconds(TimeSecondsIn) , VectorResults(ExecutionDatas.VectorResults[(uint8)EFieldCommandResultType::TransientResult]) , ScalarResults(ExecutionDatas.ScalarResults[(uint8)EFieldCommandResultType::TransientResult]) , IntegerResults(ExecutionDatas.IntegerResults[(uint8)EFieldCommandResultType::TransientResult]) , IndexResults(ExecutionDatas.IndexResults[(uint8)EFieldCommandResultType::TransientResult])
299 Перебор — for (const TPair<FFieldSystemMetaData::EMetaType, TUniquePtr<FFieldSystemMetaData>>& Meta : MetaDataIn)
301   Записывает в MetaData.Add(Meta.Key) значение Meta.Value.Get()
304 Записывает в CullingData значение MakeUnique<FFieldSystemMetaDataCulling>(ExecutionDatas.IndexResults[(uint8)EFieldCommandResultType::FinalResult])
305 Вызывает MetaData.Add(FFieldSystemMetaData::EMetaType::ECommandData_Culling, CullingData.Get())
```

<a id="sym-1414193"></a>

## FFieldContext::GetEvaluatedSamples

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 308 · function

```
TFieldArrayView<FFieldContextIndex> FFieldContext::GetEvaluatedSamples()
```

AST · строки 308–318

```
310 Если (!CullingData->bCullingActive)
313   Возвращает SampleIndices
317 Возвращает TFieldArrayView<FFieldContextIndex>(CullingData->CullingIndices, 0, CullingData->CullingIndices.Num())
```

<a id="sym-1414194"></a>

## GetResultArray

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 341 · prototype

```
TArray<ResultType> & GetResultArray(FFieldContext & FieldContext)
```

Комментарий исходника

```
Get the vector execution array given a result type
```

<a id="sym-1414195"></a>

## GetResultArray

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 345 · function

```
TArray<FVector> & GetResultArray(FFieldContext & FieldContext)
```

Границы Ctags · строки 345–348

```
347 Возвращает FieldContext.VectorResults
```

<a id="sym-1414196"></a>

## GetResultArray

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 352 · function

```
TArray<float> & GetResultArray(FFieldContext & FieldContext)
```

Границы Ctags · строки 352–355

```
354 Возвращает FieldContext.ScalarResults
```

<a id="sym-1414197"></a>

## GetResultArray

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 359 · function

```
TArray<int32> & GetResultArray(FFieldContext & FieldContext)
```

Границы Ctags · строки 359–362

```
361 Возвращает FieldContext.IntegerResults
```

<a id="sym-1414198"></a>

## FScopedFieldContextMetaData::FScopedFieldContextMetaData

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 371 · prototype

```
FScopedFieldContextMetaData::FScopedFieldContextMetaData()
```

Явное объявление · строки 371–371

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1414199"></a>

## FScopedFieldContextMetaData::FScopedFieldContextMetaData

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 372 · prototype

```
FScopedFieldContextMetaData::FScopedFieldContextMetaData(const FScopedFieldContextMetaData &)
```

Явное объявление · строки 372–372

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1414200"></a>

## FScopedFieldContextMetaData::FScopedFieldContextMetaData

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 373 · prototype

```
FScopedFieldContextMetaData::FScopedFieldContextMetaData(FScopedFieldContextMetaData &&)
```

Явное объявление · строки 373–373

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1414201"></a>

## FScopedFieldContextMetaData::operator =

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 374 · prototype

```
FScopedFieldContextMetaData & FScopedFieldContextMetaData::operator =(const FScopedFieldContextMetaData &)
```

Явное объявление · строки 374–374

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1414202"></a>

## FScopedFieldContextMetaData::operator =

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 375 · prototype

```
FScopedFieldContextMetaData & FScopedFieldContextMetaData::operator =(FScopedFieldContextMetaData &&)
```

Явное объявление · строки 375–375

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1414203"></a>

## FScopedFieldContextMetaData::FScopedFieldContextMetaData

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 379 · function

```
FScopedFieldContextMetaData::FScopedFieldContextMetaData(FFieldContext & InContext,FFieldSystemMetaData * InMetaData)
```

AST · строки 379–385

```
380 Инициализирует — : TargetContext(InContext)
382 Вызывает check(InMetaData)
383 Записывает в MetaType значение InMetaData->Type()
384 Вызывает TargetContext.MetaData.Add(MetaType, InMetaData)
```

<a id="sym-1414204"></a>

## FScopedFieldContextMetaData::~FScopedFieldContextMetaData

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 387 · function

```
FScopedFieldContextMetaData::~FScopedFieldContextMetaData()
```

Передаёт управление TargetContext.MetaData.Remove с аргументами MetaType. Сам вызов записан как отдельная инструкция.

AST · строки 387–390

```
389 Вызывает TargetContext.MetaData.Remove(MetaType)
```

<a id="sym-1414205"></a>

## FFieldNodeBase::FFieldNodeBase

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 439 · function

```
FFieldNodeBase::FFieldNodeBase()
```

AST · строки 439–439

```
439 Инициализирует — : Name("")
439 Пустое тело функции.
```

<a id="sym-1414206"></a>

## FFieldNodeBase::~FFieldNodeBase

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 440 · prototype

```
FFieldNodeBase::~FFieldNodeBase()
```

Явное объявление · строки 440–440

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1414207"></a>

## FFieldNodeBase::Type

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 441 · function

```
EFieldType FFieldNodeBase::Type() const
```

AST · строки 441–441

```
441 Вызывает check(false)
441 Возвращает EFieldType::EField_None
```

<a id="sym-1414208"></a>

## FFieldNodeBase::SerializationType

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 442 · function

```
ESerializationType FFieldNodeBase::SerializationType() const
```

AST · строки 442–442

```
442 Вызывает check(false)
442 Возвращает ESerializationType::FieldNode_Null
```

<a id="sym-1414209"></a>

## FFieldNodeBase::NewCopy

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 443 · prototype

```
FFieldNodeBase * FFieldNodeBase::NewCopy() const
```

Явное объявление · строки 443–443

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1414210"></a>

## FFieldNodeBase::Serialize

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 444 · function

```
void FFieldNodeBase::Serialize(FArchive & Ar)
```

AST · строки 444–444

```
444 Операция — Ar << Name
```

<a id="sym-1414211"></a>

## FFieldNodeBase::operator ==

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 445 · function

```
bool FFieldNodeBase::operator ==(const FFieldNodeBase & Node)
```

AST · строки 445–445

```
445 Возвращает Name.IsEqual(Node.GetName())
```

<a id="sym-1414212"></a>

## FFieldNodeBase::FillSetupCount

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 448 · function

```
void FFieldNodeBase::FillSetupCount(int32 & NumOffsets,int32 & NumParams) const
```

AST · строки 448–448

```
448 Пустое тело функции.
```

<a id="sym-1414213"></a>

## FFieldNodeBase::FillSetupDatas

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 451 · function

```
void FFieldNodeBase::FillSetupDatas(TArray<int32> & NodesOffsets,TArray<float> & NodesParams,const float CommandTime) const
```

AST · строки 451–451

```
451 Пустое тело функции.
```

<a id="sym-1414214"></a>

## FFieldNodeBase::EvalMaxMagnitude

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 454 · function

```
float FFieldNodeBase::EvalMaxMagnitude() const
```

AST · строки 454–454

```
454 Возвращает 1.0
```

<a id="sym-1414215"></a>

## FFieldNodeBase::ComputeFieldBounds

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 457 · function

```
void FFieldNodeBase::ComputeFieldBounds(FVector & MinBounds,FVector & MaxBounds,FVector & CenterPosition) const
```

AST · строки 457–462

```
459 Записывает в MinBounds значение FVector(-FLT_MAX)
460 Записывает в MaxBounds значение FVector(FLT_MAX)
461 Записывает в CenterPosition значение FVector::Zero()
```

<a id="sym-1414216"></a>

## FFieldNodeBase::GetName

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 464 · function

```
FName FFieldNodeBase::GetName() const
```

AST · строки 464–464

```
464 Возвращает Name
```

<a id="sym-1414217"></a>

## FFieldNodeBase::SetName

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 465 · function

```
void FFieldNodeBase::SetName(const FName & NameIn)
```

Выполняет присваивание Name из NameIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 465–465

```
465 Записывает в Name значение NameIn
```

<a id="sym-1414218"></a>

## FFieldNode::~FFieldNode

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 485 · prototype

```
FFieldNode::~FFieldNode()
```

Явное объявление · строки 485–485

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1414219"></a>

## FFieldNode::Evaluate

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 487 · prototype

```
void FFieldNode::Evaluate(FFieldContext &,TFieldArrayView<T> & Results) const
```

Явное объявление · строки 487–487

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1414220"></a>

## FFieldNode::StaticType

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 489 · prototype

```
EFieldType FFieldNode::StaticType()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1415.md#sym-1414224) · [вариант 2](symbols-1415.md#sym-1414225) · [вариант 3](symbols-1415.md#sym-1414226)

Употребления имени в той же области · [строка 490](symbols-1415.md#sym-1414221)

<a id="sym-1414221"></a>

## FFieldNode::Type

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 490 · function

```
EFieldType FFieldNode::Type() const
```

Возвращает результат StaticType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 490–490

```
490 Возвращает StaticType()
```

<a id="sym-1414222"></a>

## FFieldNode::FillSetupCount

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 493 · function

```
void FFieldNode::FillSetupCount(int32 & NumOffsets,int32 & NumParams) const
```

AST · строки 493–497

```
495 Операция — ++NumOffsets
496 Обновляет NumParams операцией += с 2
```

<a id="sym-1414223"></a>

## FFieldNode::FillSetupDatas

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 500 · function

```
void FFieldNode::FillSetupDatas(TArray<int32> & NodesOffsets,TArray<float> & NodesParams,const float CommandTime) const
```

AST · строки 500–505

```
502 Вызывает NodesOffsets.Add(NodesParams.Num())
503 Вызывает NodesParams.Add(static_cast<float>(Type()))
504 Вызывает NodesParams.Add(static_cast<float>(SerializationType()))
```

<a id="sym-1414224"></a>

## FFieldNode::StaticType

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 508 · function

```
FFieldNodeBase::EFieldType FFieldNode::StaticType()
```

AST · строки 508–508

```
508 Возвращает EFieldType::EField_Int32
```

<a id="sym-1414225"></a>

## FFieldNode::StaticType

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 509 · function

```
FFieldNodeBase::EFieldType FFieldNode::StaticType()
```

AST · строки 509–509

```
509 Возвращает EFieldType::EField_Float
```

<a id="sym-1414226"></a>

## FFieldNode::StaticType

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 510 · function

```
FFieldNodeBase::EFieldType FFieldNode::StaticType()
```

AST · строки 510–510

```
510 Возвращает EFieldType::EField_FVector
```

<a id="sym-1414227"></a>

## FFieldSystemCommand::FFieldSystemCommand

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 525 · function

```
FFieldSystemCommand::FFieldSystemCommand()
```

AST · строки 525–534

```
526 Инициализирует — : TargetAttribute("") , RootNode(nullptr) , CommandName("") , TimeCreation(0.0) , BoundingBox(FVector(-FLT_MAX), FVector(FLT_MAX)) , PhysicsType(EFieldPhysicsType::Field_None) , MaxMagnitude(1.0) , CenterPosition(FVector::Zero())
534 Пустое тело функции.
```

<a id="sym-1414228"></a>

## FFieldSystemCommand::FFieldSystemCommand

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 535 · function

```
FFieldSystemCommand::FFieldSystemCommand(const FName & TargetAttributeIn,FFieldNodeBase * RootNodeIn)
```

AST · строки 535–544

```
536 Инициализирует — : TargetAttribute(TargetAttributeIn) , RootNode(RootNodeIn) , CommandName("") , TimeCreation(0.0) , BoundingBox(FVector(-FLT_MAX), FVector(FLT_MAX)) , PhysicsType(GetFieldPhysicsType(TargetAttributeIn)) , MaxMagnitude(1.0) , CenterPosition(FVector::Zero())
544 Пустое тело функции.
```

<a id="sym-1414229"></a>

## FFieldSystemCommand::FFieldSystemCommand

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 545 · function

```
FFieldSystemCommand::FFieldSystemCommand(const EFieldPhysicsType PhsyicsTypeIn,FFieldNodeBase * RootNodeIn)
```

AST · строки 545–554

```
546 Инициализирует — : TargetAttribute(GetFieldPhysicsName(PhsyicsTypeIn)) , RootNode(RootNodeIn) , CommandName("") , TimeCreation(0.0) , BoundingBox(FVector(-FLT_MAX), FVector(FLT_MAX)) , PhysicsType(PhsyicsTypeIn) , MaxMagnitude(1.0) , CenterPosition(FVector::Zero())
554 Пустое тело функции.
```

<a id="sym-1414230"></a>

## FFieldSystemCommand::FFieldSystemCommand

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 558 · function

```
FFieldSystemCommand::FFieldSystemCommand(const FFieldSystemCommand & Other)
```

AST · строки 558–572

```
559 Инициализирует — : TargetAttribute(Other.RootNode ? Other.TargetAttribute:"") , RootNode(Other.RootNode?Other.RootNode->NewCopy():nullptr) , CommandName(Other.CommandName) , TimeCreation(Other.TimeCreation) , BoundingBox(Other.BoundingBox) , PhysicsType(Other.RootNode ? Other.PhysicsType : EFieldPhysicsType::Field_None) , MaxMagnitude(Other.MaxMagnitude) , CenterPosition(Other.CenterPosition)
568 Перебор — for (const TPair<FFieldSystemMetaData::EMetaType, TUniquePtr<FFieldSystemMetaData>>& Meta : Other.MetaData)
570   Вызывает MetaData.Add(Meta.Key).Reset(Meta.Value->NewCopy())
```

<a id="sym-1414231"></a>

## FFieldSystemCommand::HasMetaData

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 574 · function

```
bool FFieldSystemCommand::HasMetaData(const FFieldSystemMetaData::EMetaType Key) const
```

AST · строки 574–577

```
576 Возвращает MetaData.Contains(Key) && GetMetaData(Key) != nullptr
```

<a id="sym-1414232"></a>

## FFieldSystemCommand::GetMetaData

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 579 · function

```
const TUniquePtr<FFieldSystemMetaData> & FFieldSystemCommand::GetMetaData(const FFieldSystemMetaData::EMetaType Key) const
```

Возвращает результат индексирования MetaData значением Key. Проверка допустимости индекса внутри оператора [] зависит от типа MetaData.

Границы Ctags · строки 579–583

```
582 Возвращает MetaData[Key]
```

<a id="sym-1414233"></a>

## FFieldSystemCommand::GetMetaDataAs

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 586 · function

```
const TMetaData * FFieldSystemCommand::GetMetaDataAs(const FFieldSystemMetaData::EMetaType Key) const
```

AST · строки 586–589

```
588 Возвращает static_cast<const TMetaData*>(GetMetaData(Key).Get())
```

<a id="sym-1414234"></a>

## FFieldSystemCommand::SetMetaData

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 591 · function

```
void FFieldSystemCommand::SetMetaData(const FFieldSystemMetaData::EMetaType Key,TUniquePtr<FFieldSystemMetaData> && Value)
```

AST · строки 591–594

```
593 Вызывает MetaData.Add(Key, MoveTemp(Value))
```

<a id="sym-1414235"></a>

## FFieldSystemCommand::SetMetaData

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 596 · function

```
void FFieldSystemCommand::SetMetaData(const FFieldSystemMetaData::EMetaType Key,FFieldSystemMetaData * Value)
```

AST · строки 596–599

```
598 Вызывает MetaData[Key].Reset(Value)
```

<a id="sym-1414236"></a>

## FFieldSystemCommand::InitFieldNodes

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 601 · function

```
void FFieldSystemCommand::InitFieldNodes(const double TimeSeconds,const FName & Name)
```

AST · строки 601–605

```
603 Записывает в CommandName значение Name
604 Записывает в TimeCreation значение (float)TimeSeconds
```

<a id="sym-1414237"></a>

## FFieldSystemCommand::Serialize

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 607 · prototype

```
void FFieldSystemCommand::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399447)

<a id="sym-1414238"></a>

## FFieldSystemCommand::operator ==

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 608 · prototype

```
bool FFieldSystemCommand::operator ==(const FFieldSystemCommand &) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399448)

<a id="sym-1414239"></a>

## FFieldSystemCommand::operator !=

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 609 · function

```
bool FFieldSystemCommand::operator !=(const FFieldSystemCommand & Other) const
```

AST с фрагментами · строки 609–609

```
609 Возвращает !this->operator==(Other)
```

<a id="sym-1414240"></a>

## FieldsEqual

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystem.h, строка 631 · function

```
bool FieldsEqual(const TUniquePtr<T> & NodeA,const TUniquePtr<T> & NodeB)
```

AST с фрагментами · строки 631–648

```
633 Если (NodeA.IsValid() == NodeB.IsValid())
635   Если (NodeA.IsValid())
637     Если (NodeA->SerializationType() == NodeB->SerializationType())
639       Возвращает NodeA->operator==(*NodeB)
642   Иначе
644     Возвращает true
647 Возвращает false
```

<a id="sym-1414241"></a>

## FUniformInteger::FUniformInteger

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 19 · function

```
FUniformInteger::FUniformInteger(int32 MagnitudeIn=0)
```

AST · строки 19–22

```
20 Инициализирует — : Super() , Magnitude(MagnitudeIn)
22 Пустое тело функции.
```

<a id="sym-1414242"></a>

## FUniformInteger::NewCopy

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 23 · function

```
FFieldNodeBase * FUniformInteger::NewCopy() const
```

AST · строки 23–23

```
23 Возвращает new FUniformInteger(Magnitude)
```

<a id="sym-1414243"></a>

## FUniformInteger::~FUniformInteger

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 24 · prototype

```
FUniformInteger::~FUniformInteger()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1414244"></a>

## FUniformInteger::Evaluate

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 26 · prototype

```
void FUniformInteger::Evaluate(FFieldContext &,TFieldArrayView<int32> & Results) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399455)

<a id="sym-1414245"></a>

## FUniformInteger::operator ==

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 27 · prototype

```
bool FUniformInteger::operator ==(const FFieldNodeBase & Node)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399457)

<a id="sym-1414246"></a>

## FUniformInteger::SerializationType

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 30 · function

```
FFieldNodeBase::ESerializationType FUniformInteger::SerializationType() const
```

AST · строки 30–30

```
30 Возвращает FFieldNodeBase::ESerializationType::FieldNode_FUniformInteger
```

<a id="sym-1414247"></a>

## FUniformInteger::Serialize

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 31 · prototype

```
void FUniformInteger::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399456)

<a id="sym-1414248"></a>

## FUniformInteger::FillSetupCount

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 34 · prototype

```
void FUniformInteger::FillSetupCount(int32 & NumOffsets,int32 & NumParams) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399458)

Комментарий исходника

```
Count the number of offsets/params that will be used by the world physics field
```

<a id="sym-1414249"></a>

## FUniformInteger::FillSetupDatas

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 37 · prototype

```
void FUniformInteger::FillSetupDatas(TArray<int32> & NodesOffsets,TArray<float> & NodesParams,const float CommandTime) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399459)

Комментарий исходника

```
Fill the offsets/params arrays that will be used by the world physics field
```

<a id="sym-1414250"></a>

## FUniformInteger::EvalMaxMagnitude

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 40 · prototype

```
float FUniformInteger::EvalMaxMagnitude() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399460)

Комментарий исходника

```
Evaluate the maximum magnitude of the field graph
```

<a id="sym-1414251"></a>

## FRadialIntMask::FRadialIntMask

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 56 · function

```
FRadialIntMask::FRadialIntMask(float RadiusIn=0,FVector PositionIn=FVector (0,0,0),int32 InteriorValueIn=1.0,int32 ExteriorValueIn=0,ESetMaskConditionType SetMaskConditionIn=ESetMaskConditionType::Field_Set_Always)
```

AST · строки 56–67

```
61 Инициализирует — : Super() , Radius(RadiusIn) , Position(PositionIn) , InteriorValue(InteriorValueIn) , ExteriorValue(ExteriorValueIn) , SetMaskCondition(SetMaskConditionIn)
67 Пустое тело функции.
```

<a id="sym-1414252"></a>

## FRadialIntMask::NewCopy

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 68 · function

```
FFieldNodeBase * FRadialIntMask::NewCopy() const
```

AST · строки 68–68

```
68 Возвращает new FRadialIntMask(Radius,Position,InteriorValue,ExteriorValue,SetMaskCondition)
```

<a id="sym-1414253"></a>

## FRadialIntMask::~FRadialIntMask

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 69 · prototype

```
FRadialIntMask::~FRadialIntMask()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1414254"></a>

## FRadialIntMask::Evaluate

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 71 · prototype

```
void FRadialIntMask::Evaluate(FFieldContext &,TFieldArrayView<int32> & Results) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399461)

<a id="sym-1414255"></a>

## FRadialIntMask::operator ==

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 72 · prototype

```
bool FRadialIntMask::operator ==(const FFieldNodeBase & Node)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399463)

<a id="sym-1414256"></a>

## FRadialIntMask::SerializationType

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 75 · function

```
FFieldNodeBase::ESerializationType FRadialIntMask::SerializationType() const
```

AST · строки 75–75

```
75 Возвращает FFieldNodeBase::ESerializationType::FieldNode_FRadialIntMask
```

<a id="sym-1414257"></a>

## FRadialIntMask::Serialize

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 76 · prototype

```
void FRadialIntMask::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399462)

<a id="sym-1414258"></a>

## FRadialIntMask::FillSetupCount

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 79 · prototype

```
void FRadialIntMask::FillSetupCount(int32 & NumOffsets,int32 & NumParams) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399464)

Комментарий исходника

```
Count the number of offsets/params that will be used by the world physics field
```

<a id="sym-1414259"></a>

## FRadialIntMask::FillSetupDatas

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 82 · prototype

```
void FRadialIntMask::FillSetupDatas(TArray<int32> & NodesOffsets,TArray<float> & NodesParams,const float CommandTime) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399465)

Комментарий исходника

```
Fill the offsets/params arrays that will be used by the world physics field
```

<a id="sym-1414260"></a>

## FRadialIntMask::EvalMaxMagnitude

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 85 · prototype

```
float FRadialIntMask::EvalMaxMagnitude() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399466)

Комментарий исходника

```
Evaluate the maximum magnitude of the field graph
```

<a id="sym-1414261"></a>

## FRadialIntMask::ComputeFieldBounds

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 88 · prototype

```
void FRadialIntMask::ComputeFieldBounds(FVector & MinBounds,FVector & MaxBounds,FVector & CenterPosition) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399467)

Комментарий исходника

```
Compute the min/max spatial bounds of the field
```

<a id="sym-1414262"></a>

## FUniformScalar::FUniformScalar

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 108 · function

```
FUniformScalar::FUniformScalar(float MagnitudeIn=1.f)
```

AST · строки 108–111

```
109 Инициализирует — : Super() , Magnitude(MagnitudeIn)
111 Пустое тело функции.
```

<a id="sym-1414263"></a>

## FUniformScalar::NewCopy

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 112 · function

```
FFieldNodeBase * FUniformScalar::NewCopy() const
```

AST · строки 112–112

```
112 Возвращает new FUniformScalar(Magnitude)
```

<a id="sym-1414264"></a>

## FUniformScalar::~FUniformScalar

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 114 · prototype

```
FUniformScalar::~FUniformScalar()
```

Явное объявление · строки 114–114

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1414265"></a>

## FUniformScalar::Evaluate

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 116 · prototype

```
void FUniformScalar::Evaluate(FFieldContext &,TFieldArrayView<float> & Results) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399468)

<a id="sym-1414266"></a>

## FUniformScalar::operator ==

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 117 · prototype

```
bool FUniformScalar::operator ==(const FFieldNodeBase & Node)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399470)

<a id="sym-1414267"></a>

## FUniformScalar::SerializationType

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 120 · function

```
FFieldNodeBase::ESerializationType FUniformScalar::SerializationType() const
```

AST · строки 120–120

```
120 Возвращает FFieldNodeBase::ESerializationType::FieldNode_FUniformScalar
```

<a id="sym-1414268"></a>

## FUniformScalar::Serialize

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 121 · prototype

```
void FUniformScalar::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399469)

<a id="sym-1414269"></a>

## FUniformScalar::FillSetupCount

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 124 · prototype

```
void FUniformScalar::FillSetupCount(int32 & NumOffsets,int32 & NumParams) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399471)

Комментарий исходника

```
Count the number of offsets/params that will be used by the world physics field
```

<a id="sym-1414270"></a>

## FUniformScalar::FillSetupDatas

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 127 · prototype

```
void FUniformScalar::FillSetupDatas(TArray<int32> & NodesOffsets,TArray<float> & NodesParams,const float CommandTime) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399472)

Комментарий исходника

```
Fill the offsets/params arrays that will be used by the world physics field
```

<a id="sym-1414271"></a>

## FUniformScalar::EvalMaxMagnitude

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 130 · prototype

```
float FUniformScalar::EvalMaxMagnitude() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399473)

Комментарий исходника

```
Evaluate the maximum magnitude of the field graph
```

<a id="sym-1414272"></a>

## FWaveScalar::FWaveScalar

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 145 · function

```
FWaveScalar::FWaveScalar(float MagnitudeIn=1.f,const FVector & PositionIn=FVector (0,0,0),const float WavelengthIn=1000,const float PeriodIn=1.0,const EWaveFunctionType FunctionIn=EWaveFunctionType::Field_Wave_Cosine,const EFieldFalloffType FallofffIn=EFieldFalloffType::Field_Falloff_Linear)
```

AST · строки 145–154

```
147 Инициализирует — : Super() , Magnitude(MagnitudeIn) , Position(PositionIn) , Wavelength(WavelengthIn) , Period(PeriodIn) , Function(FunctionIn) , Falloff(FallofffIn)
154 Пустое тело функции.
```

<a id="sym-1414273"></a>

## FWaveScalar::NewCopy

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 155 · function

```
FFieldNodeBase * FWaveScalar::NewCopy() const
```

AST · строки 155–155

```
155 Возвращает new FWaveScalar(Magnitude, Position, Wavelength, Period, Function, Falloff)
```

<a id="sym-1414274"></a>

## FWaveScalar::~FWaveScalar

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 157 · prototype

```
FWaveScalar::~FWaveScalar()
```

Явное объявление · строки 157–157

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1414275"></a>

## FWaveScalar::Evaluate

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 159 · prototype

```
void FWaveScalar::Evaluate(FFieldContext &,TFieldArrayView<float> & Results) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399474)

<a id="sym-1414276"></a>

## FWaveScalar::operator ==

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 160 · prototype

```
bool FWaveScalar::operator ==(const FFieldNodeBase & Node)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399476)

<a id="sym-1414277"></a>

## FWaveScalar::SerializationType

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 163 · function

```
FFieldNodeBase::ESerializationType FWaveScalar::SerializationType() const
```

AST · строки 163–163

```
163 Возвращает FFieldNodeBase::ESerializationType::FieldNode_FWaveScalar
```

<a id="sym-1414278"></a>

## FWaveScalar::Serialize

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 164 · prototype

```
void FWaveScalar::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399475)

<a id="sym-1414279"></a>

## FWaveScalar::FillSetupCount

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 167 · prototype

```
void FWaveScalar::FillSetupCount(int32 & NumOffsets,int32 & NumParams) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399477)

Комментарий исходника

```
Count the number of offsets/params that will be used by the world physics field
```

<a id="sym-1414280"></a>

## FWaveScalar::FillSetupDatas

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 170 · prototype

```
void FWaveScalar::FillSetupDatas(TArray<int32> & NodesOffsets,TArray<float> & NodesParams,const float CommandTime) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399478)

Комментарий исходника

```
Fill the offsets/params arrays that will be used by the world physics field
```

<a id="sym-1414281"></a>

## FWaveScalar::EvalMaxMagnitude

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 173 · prototype

```
float FWaveScalar::EvalMaxMagnitude() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399479)

Комментарий исходника

```
Evaluate the maximum magnitude of the field graph
```

<a id="sym-1414282"></a>

## FWaveScalar::ComputeFieldBounds

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 176 · prototype

```
void FWaveScalar::ComputeFieldBounds(FVector & MinBounds,FVector & MaxBounds,FVector & CenterPosition) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399480)

Комментарий исходника

```
Compute the min/max spatial bounds of the field
```

<a id="sym-1414283"></a>

## FRadialFalloff::FRadialFalloff

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 196 · function

```
FRadialFalloff::FRadialFalloff(float MagnitudeIn=1.f,float MinRangeIn=0.f,float MaxRangeIn=1.f,float DefaultIn=0.f,float RadiusIn=0.f,FVector PositionIn=FVector (0,0,0),EFieldFalloffType FalloffIn=EFieldFalloffType::Field_Falloff_Linear)
```

AST · строки 196–212

```
204 Инициализирует — : Super() , Magnitude(MagnitudeIn) , MinRange(MinRangeIn) , MaxRange(MaxRangeIn) , Default(DefaultIn) , Radius(RadiusIn) , Position(PositionIn) , Falloff(FalloffIn)
212 Пустое тело функции.
```

<a id="sym-1414284"></a>

## FRadialFalloff::NewCopy

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 213 · function

```
FFieldNodeBase * FRadialFalloff::NewCopy() const
```

AST · строки 213–213

```
213 Возвращает new FRadialFalloff(Magnitude,MinRange,MaxRange,Default,Radius,Position,Falloff)
```

<a id="sym-1414285"></a>

## FRadialFalloff::~FRadialFalloff

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 215 · prototype

```
FRadialFalloff::~FRadialFalloff()
```

Явное объявление · строки 215–215

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1414286"></a>

## FRadialFalloff::Evaluate

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 217 · prototype

```
void FRadialFalloff::Evaluate(FFieldContext &,TFieldArrayView<float> & Results) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399489)

<a id="sym-1414287"></a>

## FRadialFalloff::operator ==

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 218 · prototype

```
bool FRadialFalloff::operator ==(const FFieldNodeBase & Node)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399491)

<a id="sym-1414288"></a>

## FRadialFalloff::SerializationType

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 221 · function

```
FFieldNodeBase::ESerializationType FRadialFalloff::SerializationType() const
```

AST · строки 221–221

```
221 Возвращает FFieldNodeBase::ESerializationType::FieldNode_FRadialFalloff
```

<a id="sym-1414289"></a>

## FRadialFalloff::Serialize

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 222 · prototype

```
void FRadialFalloff::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399490)

<a id="sym-1414290"></a>

## FRadialFalloff::FillSetupCount

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 225 · prototype

```
void FRadialFalloff::FillSetupCount(int32 & NumOffsets,int32 & NumParams) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399492)

Комментарий исходника

```
Count the number of offsets/params that will be used by the world physics field
```

<a id="sym-1414291"></a>

## FRadialFalloff::FillSetupDatas

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 228 · prototype

```
void FRadialFalloff::FillSetupDatas(TArray<int32> & NodesOffsets,TArray<float> & NodesParams,const float CommandTime) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399493)

Комментарий исходника

```
Fill the offsets/params arrays that will be used by the world physics field
```

<a id="sym-1414292"></a>

## FRadialFalloff::EvalMaxMagnitude

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 231 · prototype

```
float FRadialFalloff::EvalMaxMagnitude() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399494)

Комментарий исходника

```
Evaluate the maximum magnitude of the field graph
```

<a id="sym-1414293"></a>

## FRadialFalloff::ComputeFieldBounds

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 234 · prototype

```
void FRadialFalloff::ComputeFieldBounds(FVector & MinBounds,FVector & MaxBounds,FVector & CenterPosition) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399495)

Комментарий исходника

```
Compute the min/max spatial bounds of the field
```

<a id="sym-1414294"></a>

## FRadialFalloff::Evaluator

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 245 · prototype

```
void FRadialFalloff::Evaluator(const FFieldContext & Context,TFieldArrayView<float> & Results) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399488)

<a id="sym-1414295"></a>

## FPlaneFalloff::FPlaneFalloff

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 258 · function

```
FPlaneFalloff::FPlaneFalloff(float MagnitudeIn=1.f,float MinRangeIn=0.f,float MaxRangeIn=1.f,float DefaultIn=0.f,float DistanceIn=0.f,FVector PositionIn=FVector (0,0,0),FVector NormalIn=FVector (0,0,1),EFieldFalloffType FalloffIn=EFieldFalloffType::Field_Falloff_Linear)
```

AST · строки 258–277

```
268 Инициализирует — : Super() , Magnitude(MagnitudeIn) , MinRange(MinRangeIn) , MaxRange(MaxRangeIn) , Default(DefaultIn) , Distance(DistanceIn) , Position(PositionIn) , Normal(NormalIn) , Falloff(FalloffIn)
277 Пустое тело функции.
```

<a id="sym-1414296"></a>

## FPlaneFalloff::NewCopy

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 278 · function

```
FFieldNodeBase * FPlaneFalloff::NewCopy() const
```

AST · строки 278–278

```
278 Возвращает new FPlaneFalloff(Magnitude, MinRange, MaxRange, Default, Distance, Position, Normal, Falloff)
```

<a id="sym-1414297"></a>

## FPlaneFalloff::~FPlaneFalloff

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 279 · prototype

```
FPlaneFalloff::~FPlaneFalloff()
```

Явное объявление · строки 279–279

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1414298"></a>

## FPlaneFalloff::Evaluate

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 281 · prototype

```
void FPlaneFalloff::Evaluate(FFieldContext &,TFieldArrayView<float> & Results) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399497)

<a id="sym-1414299"></a>

## FPlaneFalloff::operator ==

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 282 · prototype

```
bool FPlaneFalloff::operator ==(const FFieldNodeBase & Node)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399499)

<a id="sym-1414300"></a>

## FPlaneFalloff::SerializationType

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 285 · function

```
FFieldNodeBase::ESerializationType FPlaneFalloff::SerializationType() const
```

AST · строки 285–285

```
285 Возвращает FFieldNodeBase::ESerializationType::FieldNode_FPlaneFalloff
```

<a id="sym-1414301"></a>

## FPlaneFalloff::Serialize

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 286 · prototype

```
void FPlaneFalloff::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399498)

<a id="sym-1414302"></a>

## FPlaneFalloff::FillSetupCount

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 289 · prototype

```
void FPlaneFalloff::FillSetupCount(int32 & NumOffsets,int32 & NumParams) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399500)

Комментарий исходника

```
Count the number of offsets/params that will be used by the world physics field
```

<a id="sym-1414303"></a>

## FPlaneFalloff::FillSetupDatas

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 292 · prototype

```
void FPlaneFalloff::FillSetupDatas(TArray<int32> & NodesOffsets,TArray<float> & NodesParams,const float CommandTime) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399501)

Комментарий исходника

```
Fill the offsets/params arrays that will be used by the world physics field
```

<a id="sym-1414304"></a>

## FPlaneFalloff::EvalMaxMagnitude

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 295 · prototype

```
float FPlaneFalloff::EvalMaxMagnitude() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399502)

Комментарий исходника

```
Evaluate the maximum magnitude of the field graph
```

<a id="sym-1414305"></a>

## FPlaneFalloff::ComputeFieldBounds

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 298 · prototype

```
void FPlaneFalloff::ComputeFieldBounds(FVector & MinBounds,FVector & MaxBounds,FVector & CenterPosition) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399503)

Комментарий исходника

```
Compute the min/max spatial bounds of the field
```

<a id="sym-1414306"></a>

## FPlaneFalloff::Evaluator

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 311 · prototype

```
void FPlaneFalloff::Evaluator(const FFieldContext & Context,const FPlane & Plane,TFieldArrayView<float> & Results) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399496)

<a id="sym-1414307"></a>

## FBoxFalloff::FBoxFalloff

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 324 · function

```
FBoxFalloff::FBoxFalloff(float MagnitudeIn=1.f,float MinRangeIn=0.f,float MaxRangeIn=1.f,float DefaultIn=0.f,FTransform TransformIn=FTransform::Identity,EFieldFalloffType FalloffIn=EFieldFalloffType::Field_Falloff_Linear)
```

AST · строки 324–339

```
332 Инициализирует — : Super() , Magnitude(MagnitudeIn) , MinRange(MinRangeIn) , MaxRange(MaxRangeIn) , Default(DefaultIn) , Transform(TransformIn) , Falloff(FalloffIn)
339 Пустое тело функции.
```

<a id="sym-1414308"></a>

## FBoxFalloff::NewCopy

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 340 · function

```
FFieldNodeBase * FBoxFalloff::NewCopy() const
```

AST · строки 340–340

```
340 Возвращает new FBoxFalloff(Magnitude, MinRange, MaxRange, Default, Transform, Falloff)
```

<a id="sym-1414309"></a>

## FBoxFalloff::~FBoxFalloff

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 341 · prototype

```
FBoxFalloff::~FBoxFalloff()
```

Явное объявление · строки 341–341

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1414310"></a>

## FBoxFalloff::Evaluate

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 343 · prototype

```
void FBoxFalloff::Evaluate(FFieldContext &,TFieldArrayView<float> & Results) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399505)

<a id="sym-1414311"></a>

## FBoxFalloff::operator ==

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 344 · prototype

```
bool FBoxFalloff::operator ==(const FFieldNodeBase & Node)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399507)

<a id="sym-1414312"></a>

## FBoxFalloff::SerializationType

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 347 · function

```
FFieldNodeBase::ESerializationType FBoxFalloff::SerializationType() const
```

AST · строки 347–347

```
347 Возвращает FFieldNodeBase::ESerializationType::FieldNode_FBoxFalloff
```

<a id="sym-1414313"></a>

## FBoxFalloff::Serialize

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 348 · prototype

```
void FBoxFalloff::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399506)

<a id="sym-1414314"></a>

## FBoxFalloff::FillSetupCount

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 351 · prototype

```
void FBoxFalloff::FillSetupCount(int32 & NumOffsets,int32 & NumParams) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399508)

Комментарий исходника

```
Count the number of offsets/params that will be used by the world physics field
```

<a id="sym-1414315"></a>

## FBoxFalloff::FillSetupDatas

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 354 · prototype

```
void FBoxFalloff::FillSetupDatas(TArray<int32> & NodesOffsets,TArray<float> & NodesParams,const float CommandTime) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399509)

Комментарий исходника

```
Fill the offsets/params arrays that will be used by the world physics field
```

<a id="sym-1414316"></a>

## FBoxFalloff::EvalMaxMagnitude

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 357 · prototype

```
float FBoxFalloff::EvalMaxMagnitude() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399510)

Комментарий исходника

```
Evaluate the maximum magnitude of the field graph
```

<a id="sym-1414317"></a>

## FBoxFalloff::ComputeFieldBounds

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 360 · prototype

```
void FBoxFalloff::ComputeFieldBounds(FVector & MinBounds,FVector & MaxBounds,FVector & CenterPosition) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399511)

Комментарий исходника

```
Compute the min/max spatial bounds of the field
```

<a id="sym-1414318"></a>

## FBoxFalloff::Evaluator

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 370 · prototype

```
void FBoxFalloff::Evaluator(const FFieldContext & Context,TFieldArrayView<float> & Results) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399504)

<a id="sym-1414319"></a>

## FNoiseField::FNoiseField

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 384 · function

```
FNoiseField::FNoiseField(float MinRangeIn=0.f,float MaxRangeIn=0.f,FTransform TransformIn=FTransform::Identity)
```

AST · строки 384–389

```
385 Инициализирует — : Super() , MinRange(MinRangeIn) , MaxRange(MaxRangeIn) , Transform(TransformIn)
389 Пустое тело функции.
```

<a id="sym-1414320"></a>

## FNoiseField::NewCopy

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 390 · function

```
FFieldNodeBase * FNoiseField::NewCopy() const
```

AST · строки 390–390

```
390 Возвращает new FNoiseField(MinRange,MaxRange,Transform)
```

<a id="sym-1414321"></a>

## FNoiseField::~FNoiseField

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 391 · prototype

```
FNoiseField::~FNoiseField()
```

Явное объявление · строки 391–391

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1414322"></a>

## FNoiseField::Evaluate

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 393 · prototype

```
void FNoiseField::Evaluate(FFieldContext &,TFieldArrayView<float> & Results) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399512)

<a id="sym-1414323"></a>

## FNoiseField::operator ==

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 394 · prototype

```
bool FNoiseField::operator ==(const FFieldNodeBase & Node)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399514)

<a id="sym-1414324"></a>

## FNoiseField::SerializationType

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 397 · function

```
FFieldNodeBase::ESerializationType FNoiseField::SerializationType() const
```

AST · строки 397–397

```
397 Возвращает FFieldNodeBase::ESerializationType::FieldNode_FNoiseField
```

<a id="sym-1414325"></a>

## FNoiseField::Serialize

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 398 · prototype

```
void FNoiseField::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399513)

<a id="sym-1414326"></a>

## FNoiseField::FillSetupCount

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 401 · prototype

```
void FNoiseField::FillSetupCount(int32 & NumOffsets,int32 & NumParams) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399515)

Комментарий исходника

```
Count the number of offsets/params that will be used by the world physics field
```

<a id="sym-1414327"></a>

## FNoiseField::FillSetupDatas

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 404 · prototype

```
void FNoiseField::FillSetupDatas(TArray<int32> & NodesOffsets,TArray<float> & NodesParams,const float CommandTime) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399516)

Комментарий исходника

```
Fill the offsets/params arrays that will be used by the world physics field
```

<a id="sym-1414328"></a>

## FNoiseField::EvalMaxMagnitude

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 407 · prototype

```
float FNoiseField::EvalMaxMagnitude() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399517)

Комментарий исходника

```
Evaluate the maximum magnitude of the field graph
```

<a id="sym-1414329"></a>

## FUniformVector::FUniformVector

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 424 · function

```
FUniformVector::FUniformVector(float MagnitudeIn=1.f,FVector DirectionIn=FVector (0,0,0))
```

AST · строки 424–429

```
426 Инициализирует — : Super() , Magnitude(MagnitudeIn) , Direction(DirectionIn)
429 Пустое тело функции.
```

<a id="sym-1414330"></a>

## FUniformVector::NewCopy

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 430 · function

```
FFieldNodeBase * FUniformVector::NewCopy() const
```

AST · строки 430–430

```
430 Возвращает new FUniformVector(Magnitude,Direction)
```

<a id="sym-1414331"></a>

## FUniformVector::~FUniformVector

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 431 · prototype

```
FUniformVector::~FUniformVector()
```

Явное объявление · строки 431–431

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1414332"></a>

## FUniformVector::Evaluate

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 433 · prototype

```
void FUniformVector::Evaluate(FFieldContext &,TFieldArrayView<FVector> & Results) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399518)

<a id="sym-1414333"></a>

## FUniformVector::operator ==

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 434 · prototype

```
bool FUniformVector::operator ==(const FFieldNodeBase & Node)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399520)

<a id="sym-1414334"></a>

## FUniformVector::SerializationType

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 437 · function

```
FFieldNodeBase::ESerializationType FUniformVector::SerializationType() const
```

AST · строки 437–437

```
437 Возвращает FFieldNodeBase::ESerializationType::FieldNode_FUniformVector
```

<a id="sym-1414335"></a>

## FUniformVector::Serialize

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 438 · prototype

```
void FUniformVector::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399519)

<a id="sym-1414336"></a>

## FUniformVector::FillSetupCount

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 441 · prototype

```
void FUniformVector::FillSetupCount(int32 & NumOffsets,int32 & NumParams) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399521)

Комментарий исходника

```
Count the number of offsets/params that will be used by the world physics field
```

<a id="sym-1414337"></a>

## FUniformVector::FillSetupDatas

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 444 · prototype

```
void FUniformVector::FillSetupDatas(TArray<int32> & NodesOffsets,TArray<float> & NodesParams,const float CommandTime) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399522)

Комментарий исходника

```
Fill the offsets/params arrays that will be used by the world physics field
```

<a id="sym-1414338"></a>

## FUniformVector::EvalMaxMagnitude

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 447 · prototype

```
float FUniformVector::EvalMaxMagnitude() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399523)

Комментарий исходника

```
Evaluate the maximum magnitude of the field graph
```

<a id="sym-1414339"></a>

## FRadialVector::FRadialVector

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 463 · function

```
FRadialVector::FRadialVector(float MagnitudeIn=1.f,FVector PositionIn=FVector (0,0,0))
```

AST · строки 463–468

```
465 Инициализирует — : Super() , Magnitude(MagnitudeIn) , Position(PositionIn)
468 Пустое тело функции.
```

<a id="sym-1414340"></a>

## FRadialVector::NewCopy

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 469 · function

```
FFieldNodeBase * FRadialVector::NewCopy() const
```

AST · строки 469–469

```
469 Возвращает new FRadialVector(Magnitude,Position)
```

<a id="sym-1414341"></a>

## FRadialVector::~FRadialVector

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 470 · prototype

```
FRadialVector::~FRadialVector()
```

Явное объявление · строки 470–470

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1414342"></a>

## FRadialVector::Evaluate

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 472 · prototype

```
void FRadialVector::Evaluate(FFieldContext &,TFieldArrayView<FVector> & Results) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399524)

<a id="sym-1414343"></a>

## FRadialVector::operator ==

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 473 · prototype

```
bool FRadialVector::operator ==(const FFieldNodeBase & Node)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399526)

<a id="sym-1414344"></a>

## FRadialVector::SerializationType

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 476 · function

```
FFieldNodeBase::ESerializationType FRadialVector::SerializationType() const
```

AST · строки 476–476

```
476 Возвращает FFieldNodeBase::ESerializationType::FieldNode_FRadialVector
```

<a id="sym-1414345"></a>

## FRadialVector::Serialize

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 477 · prototype

```
void FRadialVector::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399525)

<a id="sym-1414346"></a>

## FRadialVector::FillSetupCount

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 480 · prototype

```
void FRadialVector::FillSetupCount(int32 & NumOffsets,int32 & NumParams) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399527)

Комментарий исходника

```
Count the number of offsets/params that will be used by the world physics field
```

<a id="sym-1414347"></a>

## FRadialVector::FillSetupDatas

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 483 · prototype

```
void FRadialVector::FillSetupDatas(TArray<int32> & NodesOffsets,TArray<float> & NodesParams,const float CommandTime) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399528)

Комментарий исходника

```
Fill the offsets/params arrays that will be used by the world physics field
```

<a id="sym-1414348"></a>

## FRadialVector::EvalMaxMagnitude

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 486 · prototype

```
float FRadialVector::EvalMaxMagnitude() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399529)

Комментарий исходника

```
Evaluate the maximum magnitude of the field graph
```

<a id="sym-1414349"></a>

## FRadialVector::ComputeFieldBounds

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 489 · prototype

```
void FRadialVector::ComputeFieldBounds(FVector & MinBounds,FVector & MaxBounds,FVector & CenterPosition) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399530)

Комментарий исходника

```
Compute the min/max spatial bounds of the field
```

<a id="sym-1414350"></a>

## FRotatedRadialVector::FRotatedRadialVector

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 506 · function

```
FRotatedRadialVector::FRotatedRadialVector(float MagnitudeIn=1.f,FVector PositionIn=FVector (0,0,0),float AngleIn=0.f,FVector AxisIn=FVector (0,0,1))
```

AST · строки 506–515

```
510 Инициализирует — : Super() , Magnitude(MagnitudeIn) , Position(PositionIn) , Angle(AngleIn) , Axis(AxisIn)
515 Пустое тело функции.
```

<a id="sym-1414351"></a>

## FRotatedRadialVector::NewCopy

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 516 · function

```
FFieldNodeBase * FRotatedRadialVector::NewCopy() const
```

AST · строки 516–516

```
516 Возвращает new FRotatedRadialVector(Magnitude, Position, Angle, Axis)
```

<a id="sym-1414352"></a>

## FRotatedRadialVector::~FRotatedRadialVector

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 517 · prototype

```
FRotatedRadialVector::~FRotatedRadialVector()
```

Явное объявление · строки 517–517

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1414353"></a>

## FRotatedRadialVector::Evaluate

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 519 · prototype

```
void FRotatedRadialVector::Evaluate(FFieldContext &,TFieldArrayView<FVector> & Results) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399531)

<a id="sym-1414354"></a>

## FRotatedRadialVector::operator ==

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 520 · prototype

```
bool FRotatedRadialVector::operator ==(const FFieldNodeBase & Node)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399533)

<a id="sym-1414355"></a>

## FRotatedRadialVector::SerializationType

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 523 · function

```
FFieldNodeBase::ESerializationType FRotatedRadialVector::SerializationType() const
```

AST · строки 523–523

```
523 Возвращает FFieldNodeBase::ESerializationType::FieldNode_FRotatedRadialVector
```

<a id="sym-1414356"></a>

## FRotatedRadialVector::Serialize

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 524 · prototype

```
void FRotatedRadialVector::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399532)

<a id="sym-1414357"></a>

## FRotatedRadialVector::FillSetupCount

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 527 · prototype

```
void FRotatedRadialVector::FillSetupCount(int32 & NumOffsets,int32 & NumParams) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399534)

Комментарий исходника

```
Count the number of offsets/params that will be used by the world physics field
```

<a id="sym-1414358"></a>

## FRotatedRadialVector::FillSetupDatas

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 530 · prototype

```
void FRotatedRadialVector::FillSetupDatas(TArray<int32> & NodesOffsets,TArray<float> & NodesParams,const float CommandTime) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399535)

Комментарий исходника

```
Fill the offsets/params arrays that will be used by the world physics field
```

<a id="sym-1414359"></a>

## FRotatedRadialVector::EvalMaxMagnitude

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 533 · prototype

```
float FRotatedRadialVector::EvalMaxMagnitude() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399536)

Комментарий исходника

```
Evaluate the maximum magnitude of the field graph
```

<a id="sym-1414360"></a>

## FRotatedRadialVector::ComputeFieldBounds

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 536 · prototype

```
void FRotatedRadialVector::ComputeFieldBounds(FVector & MinBounds,FVector & MaxBounds,FVector & CenterPosition) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399537)

Комментарий исходника

```
Compute the min/max spatial bounds of the field
```

<a id="sym-1414361"></a>

## FRandomVector::FRandomVector

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 554 · function

```
FRandomVector::FRandomVector(float MagnitudeIn=1.f)
```

AST · строки 554–557

```
555 Инициализирует — : Super() , Magnitude(MagnitudeIn)
557 Пустое тело функции.
```

<a id="sym-1414362"></a>

## FRandomVector::NewCopy

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 558 · function

```
FFieldNodeBase * FRandomVector::NewCopy() const
```

AST · строки 558–558

```
558 Возвращает new FRandomVector(Magnitude)
```

<a id="sym-1414363"></a>

## FRandomVector::~FRandomVector

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 559 · prototype

```
FRandomVector::~FRandomVector()
```

Явное объявление · строки 559–559

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1414364"></a>

## FRandomVector::Evaluate

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 561 · prototype

```
void FRandomVector::Evaluate(FFieldContext &,TFieldArrayView<FVector> & Results) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399538)

<a id="sym-1414365"></a>

## FRandomVector::operator ==

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 562 · prototype

```
bool FRandomVector::operator ==(const FFieldNodeBase & Node)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399540)

<a id="sym-1414366"></a>

## FRandomVector::SerializationType

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 565 · function

```
FFieldNodeBase::ESerializationType FRandomVector::SerializationType() const
```

AST · строки 565–565

```
565 Возвращает FFieldNodeBase::ESerializationType::FieldNode_FRandomVector
```

<a id="sym-1414367"></a>

## FRandomVector::Serialize

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 566 · prototype

```
void FRandomVector::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399539)

<a id="sym-1414368"></a>

## FRandomVector::FillSetupCount

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 569 · prototype

```
void FRandomVector::FillSetupCount(int32 & NumOffsets,int32 & NumParams) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399541)

Комментарий исходника

```
Count the number of offsets/params that will be used by the world physics field
```

<a id="sym-1414369"></a>

## FRandomVector::FillSetupDatas

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 572 · prototype

```
void FRandomVector::FillSetupDatas(TArray<int32> & NodesOffsets,TArray<float> & NodesParams,const float CommandTime) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399542)

Комментарий исходника

```
Fill the offsets/params arrays that will be used by the world physics field
```

<a id="sym-1414370"></a>

## FRandomVector::EvalMaxMagnitude

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 575 · prototype

```
float FRandomVector::EvalMaxMagnitude() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399543)

Комментарий исходника

```
Evaluate the maximum magnitude of the field graph
```

<a id="sym-1414371"></a>

## FSumScalar::FSumScalar

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 590 · function

```
FSumScalar::FSumScalar(float MagnitudeIn=1.f,FFieldNode<float> * ScalarRightIn=nullptr,FFieldNode<float> * ScalarLeftIn=nullptr,EFieldOperationType OperationIn=EFieldOperationType::Field_Multiply)
```

AST · строки 590–599

```
594 Инициализирует — : Super() , Magnitude(MagnitudeIn) , ScalarRight(TUniquePtr< FFieldNode<float> >(ScalarRightIn)) , ScalarLeft(TUniquePtr< FFieldNode<float> >(ScalarLeftIn)) , Operation(OperationIn)
599 Пустое тело функции.
```

<a id="sym-1414372"></a>

## FSumScalar::NewCopy

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 600 · function

```
FFieldNodeBase * FSumScalar::NewCopy() const
```

AST · строки 600–606

```
602 Возвращает new FSumScalar(Magnitude, ScalarRight.Get() ? static_cast<FFieldNode<float> *>(ScalarRight->NewCopy()) : nullptr, ScalarLeft.Get() ? static_cast<FFieldNode<float> *>(ScalarLeft->NewCopy()) : nullptr, Operation)
```

<a id="sym-1414373"></a>

## FSumScalar::~FSumScalar

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 607 · prototype

```
FSumScalar::~FSumScalar()
```

Явное объявление · строки 607–607

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1414374"></a>

## FSumScalar::Evaluate

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 609 · prototype

```
void FSumScalar::Evaluate(FFieldContext &,TFieldArrayView<float> & Results) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399544)

<a id="sym-1414375"></a>

## FSumScalar::operator ==

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 610 · prototype

```
bool FSumScalar::operator ==(const FFieldNodeBase & Node)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399546)

<a id="sym-1414376"></a>

## FSumScalar::SerializationType

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 613 · function

```
FFieldNodeBase::ESerializationType FSumScalar::SerializationType() const
```

AST · строки 613–613

```
613 Возвращает FFieldNodeBase::ESerializationType::FieldNode_FSumScalar
```

<a id="sym-1414377"></a>

## FSumScalar::Serialize

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 614 · prototype

```
void FSumScalar::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399545)

<a id="sym-1414378"></a>

## FSumScalar::FillSetupCount

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 617 · prototype

```
void FSumScalar::FillSetupCount(int32 & NumOffsets,int32 & NumParams) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399547)

Комментарий исходника

```
Count the number of offsets/params that will be used by the world physics field
```

<a id="sym-1414379"></a>

## FSumScalar::FillSetupDatas

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 620 · prototype

```
void FSumScalar::FillSetupDatas(TArray<int32> & NodesOffsets,TArray<float> & NodesParams,const float CommandTime) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399548)

Комментарий исходника

```
Fill the offsets/params arrays that will be used by the world physics field
```

<a id="sym-1414380"></a>

## FSumScalar::EvalMaxMagnitude

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 623 · prototype

```
float FSumScalar::EvalMaxMagnitude() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399549)

Комментарий исходника

```
Evaluate the maximum magnitude of the field graph
```

<a id="sym-1414381"></a>

## FSumScalar::ComputeFieldBounds

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 626 · prototype

```
void FSumScalar::ComputeFieldBounds(FVector & MinBounds,FVector & MaxBounds,FVector & CenterPosition) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399550)

Комментарий исходника

```
Compute the min/max spatial bounds of the field
```

<a id="sym-1414382"></a>

## FSumScalar::FillDefaultSetup

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 629 · function

```
void FSumScalar::FillDefaultSetup(TArray<int32> & NodesOffsets,TArray<float> & NodesParams)
```

AST · строки 629–638

```
631 Вызывает NodesOffsets.Add(NodesParams.Num())
632 Вызывает NodesParams.Add(static_cast<float>(Super::StaticType()))
633 Вызывает NodesParams.Add(static_cast<float>(FFieldNodeBase::ESerializationType::FieldNode_FSumScalar))
634 Вызывает NodesParams.Add(1.0)
635 Вызывает NodesParams.Add(1.0)
636 Вызывает NodesParams.Add(1.0)
637 Вызывает NodesParams.Add(static_cast<float>(EFieldOperationType::Field_Add))
```

<a id="sym-1414383"></a>

## FSumVector::FSumVector

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 656 · function

```
FSumVector::FSumVector(float MagnitudeIn=1.f,FFieldNode<float> * ScalarIn=nullptr,FFieldNode<FVector> * VectorRightIn=nullptr,FFieldNode<FVector> * VectorLeftIn=nullptr,EFieldOperationType OperationIn=EFieldOperationType::Field_Multiply)
```

AST · строки 656–667

```
661 Инициализирует — : Super() , Magnitude(MagnitudeIn) , Scalar(TUniquePtr< FFieldNode<float> >(ScalarIn) ) , VectorRight(TUniquePtr< FFieldNode<FVector> >(VectorRightIn) ) , VectorLeft(TUniquePtr< FFieldNode<FVector> >(VectorLeftIn) ) , Operation(OperationIn)
667 Пустое тело функции.
```

<a id="sym-1414384"></a>

## FSumVector::NewCopy

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 668 · function

```
FFieldNodeBase * FSumVector::NewCopy() const
```

AST · строки 668–675

```
670 Возвращает new FSumVector(Magnitude, Scalar.Get() ? static_cast<FFieldNode<float> *>(Scalar->NewCopy()) : nullptr, VectorRight.Get() ? static_cast<FFieldNode<FVector> *>(VectorRight->NewCopy()) : nullptr, VectorLeft.Get() ? static_cast<FFieldNode<FVector> *>(VectorLeft->NewCopy()) : nullptr, Operation)
```

<a id="sym-1414385"></a>

## FSumVector::~FSumVector

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 676 · prototype

```
FSumVector::~FSumVector()
```

Явное объявление · строки 676–676

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1414386"></a>

## FSumVector::Evaluate

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 678 · prototype

```
void FSumVector::Evaluate(FFieldContext &,TFieldArrayView<FVector> & Results) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399551)

<a id="sym-1414387"></a>

## FSumVector::operator ==

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 679 · prototype

```
bool FSumVector::operator ==(const FFieldNodeBase & Node)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399553)

<a id="sym-1414388"></a>

## FSumVector::SerializationType

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 682 · function

```
FFieldNodeBase::ESerializationType FSumVector::SerializationType() const
```

AST · строки 682–682

```
682 Возвращает FFieldNodeBase::ESerializationType::FieldNode_FSumVector
```

<a id="sym-1414389"></a>

## FSumVector::Serialize

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 683 · prototype

```
void FSumVector::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399552)

<a id="sym-1414390"></a>

## FSumVector::FillSetupCount

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 686 · prototype

```
void FSumVector::FillSetupCount(int32 & NumOffsets,int32 & NumParams) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399554)

Комментарий исходника

```
Count the number of offsets/params that will be used by the world physics field
```

<a id="sym-1414391"></a>

## FSumVector::FillSetupDatas

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 689 · prototype

```
void FSumVector::FillSetupDatas(TArray<int32> & NodesOffsets,TArray<float> & NodesParams,const float CommandTime) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399555)

Комментарий исходника

```
Fill the offsets/params arrays that will be used by the world physics field
```

<a id="sym-1414392"></a>

## FSumVector::EvalMaxMagnitude

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 692 · prototype

```
float FSumVector::EvalMaxMagnitude() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399556)

Комментарий исходника

```
Evaluate the maximum magnitude of the field graph
```

<a id="sym-1414393"></a>

## FSumVector::ComputeFieldBounds

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 695 · prototype

```
void FSumVector::ComputeFieldBounds(FVector & MinBounds,FVector & MaxBounds,FVector & CenterPosition) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399557)

Комментарий исходника

```
Compute the min/max spatial bounds of the field
```

<a id="sym-1414394"></a>

## FSumVector::FillDefaultSetup

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 698 · function

```
void FSumVector::FillDefaultSetup(TArray<int32> & NodesOffsets,TArray<float> & NodesParams)
```

AST · строки 698–708

```
700 Вызывает NodesOffsets.Add(NodesParams.Num())
701 Вызывает NodesParams.Add(static_cast<float>(Super::StaticType()))
702 Вызывает NodesParams.Add(static_cast<float>(FFieldNodeBase::ESerializationType::FieldNode_FSumVector))
703 Вызывает NodesParams.Add(1.0)
704 Вызывает NodesParams.Add(0.0)
705 Вызывает NodesParams.Add(1.0)
706 Вызывает NodesParams.Add(1.0)
707 Вызывает NodesParams.Add(static_cast<float>(EFieldOperationType::Field_Add))
```

<a id="sym-1414395"></a>

## FConversionField::FConversionField

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 728 · function

```
FConversionField::FConversionField(FFieldNode<InT> * InFieldIn=nullptr)
```

AST · строки 728–731

```
729 Инициализирует — : Super() , InputField(TUniquePtr< FFieldNode<InT> >(InFieldIn))
731 Пустое тело функции.
```

<a id="sym-1414396"></a>

## FConversionField::NewCopy

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 732 · function

```
FFieldNodeBase * FConversionField::NewCopy() const
```

AST · строки 732–735

```
734 Возвращает new FConversionField(InputField.Get() ? static_cast<FFieldNode<InT> *>(InputField->NewCopy()) : nullptr)
```

<a id="sym-1414397"></a>

## FConversionField::~FConversionField

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 736 · prototype

```
FConversionField::~FConversionField()
```

Явное объявление · строки 736–736

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1414398"></a>

## FConversionField::Evaluate

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 738 · prototype

```
void FConversionField::Evaluate(FFieldContext &,TFieldArrayView<OutT> & Results) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399558)

<a id="sym-1414399"></a>

## FConversionField::operator ==

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 739 · prototype

```
bool FConversionField::operator ==(const FFieldNodeBase & Node)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399560)

<a id="sym-1414400"></a>

## FConversionField::SerializationType

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 742 · function

```
FFieldNodeBase::ESerializationType FConversionField::SerializationType() const
```

AST · строки 742–742

```
742 Возвращает FFieldNodeBase::ESerializationType::FieldNode_FConversionField
```

<a id="sym-1414401"></a>

## FConversionField::Serialize

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 743 · prototype

```
void FConversionField::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399559)

<a id="sym-1414402"></a>

## FConversionField::FillSetupCount

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 746 · prototype

```
void FConversionField::FillSetupCount(int32 & NumOffsets,int32 & NumParams) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399561)

Комментарий исходника

```
Count the number of offsets/params that will be used by the world physics field
```

<a id="sym-1414403"></a>

## FConversionField::FillSetupDatas

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 749 · prototype

```
void FConversionField::FillSetupDatas(TArray<int32> & NodesOffsets,TArray<float> & NodesParams,const float CommandTime) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399562)

Комментарий исходника

```
Fill the offsets/params arrays that will be used by the world physics field
```

<a id="sym-1414404"></a>

## FConversionField::EvalMaxMagnitude

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 752 · prototype

```
float FConversionField::EvalMaxMagnitude() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399563)

Комментарий исходника

```
Evaluate the maximum magnitude of the field graph
```

<a id="sym-1414405"></a>

## FConversionField::ComputeFieldBounds

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 755 · prototype

```
void FConversionField::ComputeFieldBounds(FVector & MinBounds,FVector & MaxBounds,FVector & CenterPosition) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399564)

Комментарий исходника

```
Compute the min/max spatial bounds of the field
```

<a id="sym-1414406"></a>

## FConversionField::FillDefaultSetup

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 758 · function

```
void FConversionField::FillDefaultSetup(TArray<int32> & NodesOffsets,TArray<float> & NodesParams)
```

AST · строки 758–764

```
760 Вызывает NodesOffsets.Add(NodesParams.Num())
761 Вызывает NodesParams.Add(static_cast<float>(Super::StaticType()))
762 Вызывает NodesParams.Add(static_cast<float>(FFieldNodeBase::ESerializationType::FieldNode_FConversionField))
763 Вызывает NodesParams.Add(1.0)
```

<a id="sym-1414407"></a>

## FCullingField::FCullingField

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 780 · function

```
FCullingField::FCullingField(FFieldNode<float> * CullingIn=nullptr,FFieldNode<T> * InputIn=nullptr,EFieldCullingOperationType OperationIn=EFieldCullingOperationType::Field_Culling_Inside)
```

AST · строки 780–789

```
785 Инициализирует — : Super() , Culling(TUniquePtr< FFieldNode<float> >(CullingIn)) , Input(TUniquePtr< FFieldNode<T> >(InputIn)) , Operation(OperationIn)
789 Пустое тело функции.
```

<a id="sym-1414408"></a>

## FCullingField::NewCopy

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 790 · function

```
FFieldNodeBase * FCullingField::NewCopy() const
```

AST · строки 790–796

```
792 Возвращает new FCullingField<T>( Culling.Get() ? static_cast<FFieldNode<float> *>(Culling->NewCopy()) : nullptr, Input.Get() ? static_cast<FFieldNode<T> *>(Input->NewCopy()) : nullptr, Operation)
```

<a id="sym-1414409"></a>

## FCullingField::~FCullingField

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 797 · prototype

```
FCullingField::~FCullingField()
```

Явное объявление · строки 797–797

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1414410"></a>

## FCullingField::Evaluate

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 799 · prototype

```
void FCullingField::Evaluate(FFieldContext &,TFieldArrayView<T> & Results) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399565)

<a id="sym-1414411"></a>

## FCullingField::operator ==

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 800 · prototype

```
bool FCullingField::operator ==(const FFieldNodeBase & Node)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399567)

<a id="sym-1414412"></a>

## FCullingField::SerializationType

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 803 · function

```
FFieldNodeBase::ESerializationType FCullingField::SerializationType() const
```

AST · строки 803–803

```
803 Возвращает FFieldNodeBase::ESerializationType::FieldNode_FCullingField
```

<a id="sym-1414413"></a>

## FCullingField::Serialize

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 804 · prototype

```
void FCullingField::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399566)

<a id="sym-1414414"></a>

## FCullingField::FillSetupCount

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 807 · prototype

```
void FCullingField::FillSetupCount(int32 & NumOffsets,int32 & NumParams) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399568)

Комментарий исходника

```
Count the number of offsets/params that will be used by the world physics field
```

<a id="sym-1414415"></a>

## FCullingField::FillSetupDatas

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 810 · prototype

```
void FCullingField::FillSetupDatas(TArray<int32> & NodesOffsets,TArray<float> & NodesParams,const float CommandTime) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399569)

Комментарий исходника

```
Fill the offsets/params arrays that will be used by the world physics field
```

<a id="sym-1414416"></a>

## FCullingField::EvalMaxMagnitude

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 813 · prototype

```
float FCullingField::EvalMaxMagnitude() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399570)

Комментарий исходника

```
Evaluate the maximum magnitude of the field graph
```

<a id="sym-1414417"></a>

## FCullingField::ComputeFieldBounds

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 816 · prototype

```
void FCullingField::ComputeFieldBounds(FVector & MinBounds,FVector & MaxBounds,FVector & CenterPosition) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399571)

Комментарий исходника

```
Compute the min/max spatial bounds of the field
```

<a id="sym-1414418"></a>

## FReturnResultsTerminal::FReturnResultsTerminal

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 840 · function

```
FReturnResultsTerminal::FReturnResultsTerminal()
```

AST · строки 840–841

```
840 Инициализирует — : Super()
841 Пустое тело функции.
```

<a id="sym-1414419"></a>

## FReturnResultsTerminal::NewCopy

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 842 · function

```
FFieldNodeBase * FReturnResultsTerminal::NewCopy() const
```

AST · строки 842–845

```
844 Возвращает new FReturnResultsTerminal<T>()
```

<a id="sym-1414420"></a>

## FReturnResultsTerminal::~FReturnResultsTerminal

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 846 · prototype

```
FReturnResultsTerminal::~FReturnResultsTerminal()
```

Явное объявление · строки 846–846

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1414421"></a>

## FReturnResultsTerminal::Evaluate

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 848 · prototype

```
void FReturnResultsTerminal::Evaluate(FFieldContext &,TFieldArrayView<T> & Results) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399572)

<a id="sym-1414422"></a>

## FReturnResultsTerminal::operator ==

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 849 · prototype

```
bool FReturnResultsTerminal::operator ==(const FFieldNodeBase & Node)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399574)

<a id="sym-1414423"></a>

## FReturnResultsTerminal::SerializationType

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 852 · function

```
FFieldNodeBase::ESerializationType FReturnResultsTerminal::SerializationType() const
```

AST · строки 852–852

```
852 Возвращает FFieldNodeBase::ESerializationType::FieldNode_FReturnResultsTerminal
```

<a id="sym-1414424"></a>

## FReturnResultsTerminal::Serialize

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 853 · prototype

```
void FReturnResultsTerminal::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399573)

<a id="sym-1414425"></a>

## FieldNodeFactory

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNodes.h, строка 865 · prototype

```
FFieldNodeBase * FieldNodeFactory(FFieldNodeBase::EFieldType BaseType,FFieldNodeBase::ESerializationType Type)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399452)

Комментарий исходника

```
Serialization Factory
```

<a id="sym-1414426"></a>

## Field::PerlinNoise::Sample

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemNoiseAlgo.h, строка 15 · prototype

```
void Field::PerlinNoise::Sample(float * Dst,float X,float Y,float Z)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399578)

<a id="sym-1414427"></a>

## GetFieldTargetTypes

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemTypes.h, строка 237 · function

```
TArray<EFieldPhysicsType> GetFieldTargetTypes(EFieldOutputType OutputType)
```

AST · строки 237–277

```
239 Объявляет — TArray<EFieldPhysicsType> PhysicsTypes;
240 Выбор ветви — switch (OutputType)
242   Ветка Field_Output_Vector
244     Записывает в PhysicsTypes значение { EFieldPhysicsType::Field_LinearForce, EFieldPhysicsType::Field_LinearVelocity, EFieldPhysicsType::Field_AngularVelociy, EFieldPhysicsType::Field_AngularTorque, EFieldPhysicsType::Field_PositionTarget, EFieldPhysicsType::Field_InitialLinearVelocity, EFieldPhysicsType::Field_InitialAngularVelocity, EFieldPhysicsType::Field_LinearImpulse }
252     Выходит из ближайшего цикла или switch — break;
254   Ветка Field_Output_Scalar
256     Записывает в PhysicsTypes значение { EFieldPhysicsType::Field_ExternalClusterStrain, EFieldPhysicsType::Field_Kill, EFieldPhysicsType::Field_DisableThreshold, EFieldPhysicsType::Field_SleepingThreshold, EFieldPhysicsType::Field_InternalClusterStrain, EFieldPhysicsType::Field_DynamicConstraint }
262     Выходит из ближайшего цикла или switch — break;
264   Ветка Field_Output_Integer
266     Записывает в PhysicsTypes значение { EFieldPhysicsType::Field_DynamicState, EFieldPhysicsType::Field_ActivateDisabled, EFieldPhysicsType::Field_CollisionGroup, EFieldPhysicsType::Field_PositionAnimated, EFieldPhysicsType::Field_PositionStatic }
271     Выходит из ближайшего цикла или switch — break;
273   Ветка default
274     Выходит из ближайшего цикла или switch — break;
276 Возвращает MoveTemp(PhysicsTypes)
```

<a id="sym-1414428"></a>

## GetFieldTargetIndex

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemTypes.h, строка 280 · function

```
EFieldOutputType GetFieldTargetIndex(const TArray<EFieldPhysicsType> & VectorTypes,const TArray<EFieldPhysicsType> & ScalarTypes,const TArray<EFieldPhysicsType> & IntegerTypes,const EFieldPhysicsType FieldTarget,int32 & TargetIndex)
```

AST · строки 280–309

```
285 Объявляет — EFieldOutputType OutputType = EFieldOutputType::Field_Output_Max;
287 Записывает в TargetIndex значение VectorTypes.Find(FieldTarget)
288 Если (TargetIndex == INDEX_NONE)
290   Записывает в TargetIndex значение ScalarTypes.Find(FieldTarget)
291   Если (TargetIndex == INDEX_NONE)
293     Записывает в TargetIndex значение IntegerTypes.Find(FieldTarget)
294     Если (TargetIndex != INDEX_NONE)
296       Записывает в OutputType значение EFieldOutputType::Field_Output_Integer
299   Иначе
301     Записывает в OutputType значение EFieldOutputType::Field_Output_Scalar
304 Иначе
306   Записывает в OutputType значение EFieldOutputType::Field_Output_Vector
308 Возвращает OutputType
```

<a id="sym-1414429"></a>

## GetFieldTargetOutput

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemTypes.h, строка 312 · function

```
EFieldOutputType GetFieldTargetOutput(const EFieldPhysicsType FieldTarget)
```

AST · строки 312–322

```
314 Объявляет — EFieldOutputType OutputType = EFieldOutputType::Field_Output_Max;
316 Объявляет — static const TArray<EFieldPhysicsType> VectorTypes = GetFieldTargetTypes(EFieldOutputType::Field_Output_Vector);
317 Объявляет — static const TArray<EFieldPhysicsType> ScalarTypes = GetFieldTargetTypes(EFieldOutputType::Field_Output_Scalar);
318 Объявляет — static const TArray<EFieldPhysicsType> IntegerTypes = GetFieldTargetTypes(EFieldOutputType::Field_Output_Integer);
320 Объявляет — int32 TargetIndex = INDEX_NONE;
321 Возвращает GetFieldTargetIndex(VectorTypes, ScalarTypes, IntegerTypes, FieldTarget, TargetIndex)
```

<a id="sym-1414430"></a>

## GetFieldOutputName

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemTypes.h, строка 325 · function

```
FName GetFieldOutputName(const EFieldOutputType Type)
```

AST · строки 325–337

```
327 Выбор ветви — switch (Type)
329   Ветка EFieldOutputType::Field_Output_Vector
330     Возвращает "Vector"
331   Ветка EFieldOutputType::Field_Output_Scalar
332     Возвращает "Scalar"
333   Ветка EFieldOutputType::Field_Output_Integer
334     Возвращает "Integer"
336 Возвращает "None"
```

<a id="sym-1414431"></a>

## GetFieldPhysicsNames

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemTypes.h, строка 339 · function

```
const TArray<FName> & GetFieldPhysicsNames()
```

Границы Ctags · строки 339–347

```
341 Объявляет — static const TArray<FName> FieldPhysicsNames = { "Node", "DynamicState", "LinearForce", "ExternalClusterStrain", "Kill", "LinearVelocity", "AngularVelocity", "AngularTorque", "InternalClusterStrain", "DisableThreshold", "SleepingThreshold", "PositionStatic", "PositionAnimated", "PositionTarget", "DynamicConstraint", "CollisionGroup", "ActivateDisabled", "InitialLinearVelocity", "InitialAngularVelocity", "LinearImpulse"};
346 Возвращает FieldPhysicsNames
```

<a id="sym-1414432"></a>

## GetFieldPhysicsTypes

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemTypes.h, строка 349 · function

```
const TArray<EFieldPhysicsType> & GetFieldPhysicsTypes()
```

Границы Ctags · строки 349–373

```
351 Объявляет — static const TArray<EFieldPhysicsType> FieldPhysicsTypes ={ EFieldPhysicsType::Field_None, EFieldPhysicsType::Field_DynamicState, EFieldPhysicsType::Field_LinearForce, EFieldPhysicsType::Field_ExternalClusterStrain, EFieldPhysicsType::Field_Kill, EFieldPhysicsType::Field_LinearVelocity, EFieldPhysicsType::Field_AngularVelociy, EFieldPhysicsType::Field_AngularTorque, EFieldPhysicsType::Field_InternalClusterStrain, EFieldPhysicsType::Field_DisableThreshold, EFieldPhysicsType::Field_SleepingThreshold, EFieldPhysicsType::Field_PositionStatic, EFieldPhysicsType::Field_PositionAnimated, EFieldPhysicsType::Field_PositionTarget, EFieldPhysicsType::Field_DynamicConstraint, EFieldPhysicsType::Field_CollisionGroup, EFieldPhysicsType::Field_ActivateDisabled, EFieldPhysicsType::Field_InitialLinearVelocity, EFieldPhysicsType::Field_InitialAngularVelocity, EFieldPhysicsType::Field_LinearImpulse };
372 Возвращает FieldPhysicsTypes
```

<a id="sym-1414433"></a>

## GetFieldPhysicsName

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemTypes.h, строка 375 · function

```
const FName & GetFieldPhysicsName(EFieldPhysicsType PhysicsType)
```

Границы Ctags · строки 375–381

```
377 Объявляет — const TArray<FName>& FieldPhysicsNames = GetFieldPhysicsNames();
378 Объявляет — static const FName NoneField;
380 Возвращает (PhysicsType < FieldPhysicsNames.Num()) ? FieldPhysicsNames[PhysicsType] : NoneField
```

<a id="sym-1414434"></a>

## GetFieldPhysicsType

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemTypes.h, строка 383 · function

```
EFieldPhysicsType GetFieldPhysicsType(const FName & PhysicsName)
```

AST · строки 383–390

```
385 Объявляет — const TArray<FName>& FieldPhysicsNames = GetFieldPhysicsNames();
386 Объявляет — const int32 PhysicsIndex = FieldPhysicsNames.Find(PhysicsName);
388 Возвращает ((PhysicsIndex != INDEX_NONE) && (PhysicsIndex < EFieldPhysicsType::Field_PhysicsType_Max)) ? (EFieldPhysicsType)PhysicsIndex : EFieldPhysicsType::Field_None
```

<a id="sym-1414435"></a>

## FFieldCollection::GENERATED_USTRUCT_BODY

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemTypes.h, строка 411 · function

```
FFieldCollection::GENERATED_USTRUCT_BODY()
```

Возвращает результат FName с аргументами "FFieldCollection". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 411–413

```
413 Возвращает FName("FFieldCollection")
```

<a id="sym-1414436"></a>

## FFieldCollection::FFieldCollection

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemTypes.h, строка 414 · function

```
FFieldCollection::FFieldCollection()
```

AST · строки 414–420

```
416 Вызывает AddGroup("VectorField")
417 Вызывает AddAttribute<FVector3f>("Start", "VectorField")
418 Вызывает AddAttribute<FVector3f>("End", "VectorField")
419 Вызывает AddAttribute<FLinearColor>("Color", "VectorField")
```

<a id="sym-1414437"></a>

## FFieldCollection::AddVectorToField

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemTypes.h, строка 422 · function

```
int32 FFieldCollection::AddVectorToField(FVector3f Start,FVector3f End)
```

AST · строки 422–429

```
424 Объявляет — int32 Size = AddElements(1, "VectorField");
425 Записывает в ModifyAttribute<FVector3f>("Start", "VectorField")[Size] значение Start
426 Записывает в ModifyAttribute<FVector3f>("End", "VectorField")[Size] значение End
427 Записывает в ModifyAttribute<FLinearColor>("Color", "VectorField")[Size] значение FLinearColor(0.6f, 0.6f, 0.6f)
428 Возвращает Size
```

<a id="sym-1414438"></a>

## FFieldCollection::SetColorOnVector

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemTypes.h, строка 431 · function

```
void FFieldCollection::SetColorOnVector(int32 Index,FLinearColor Color)
```

AST · строки 431–437

```
433 Если (0 <= Index && Index < NumElements("VectorField"))
435   Записывает в ModifyAttribute<FLinearColor>("Color", "VectorField")[Index] значение Color
```

<a id="sym-1414439"></a>

## FFieldCollection::GetVectorField

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemTypes.h, строка 439 · function

```
TArray<TPair<FVector3f,FVector3f>> FFieldCollection::GetVectorField() const
```

AST · строки 439–452

```
441 Объявляет — TArray<TPair<FVector3f, FVector3f>> VectorField;
442 Если (FindAttribute<FVector3f>("Start", "VectorField") != nullptr && FindAttribute<FVector3f>("End", "VectorField") != nullptr)
444   Объявляет — const TManagedArray<FVector3f>& VectorFieldStart = GetAttribute<FVector3f>("Start", "VectorField");
445   Объявляет — const TManagedArray<FVector3f>& VectorFieldEnd = GetAttribute<FVector3f>("End", "VectorField");
446   Цикл — for (int32 i = 0; i < NumElements("VectorField"); i++)
448     Вызывает VectorField.Add(TPair<FVector3f, FVector3f>(VectorFieldStart[i], VectorFieldEnd[i]))
451 Возвращает VectorField
```

<a id="sym-1414440"></a>

## FFieldCollection::GetVectorColor

Source/Runtime/Experimental/Chaos/Public/Field/FieldSystemTypes.h, строка 454 · function

```
TArray<FLinearColor> FFieldCollection::GetVectorColor() const
```

AST · строки 454–465

```
456 Если (FindAttribute<FLinearColor>("Color", "VectorField") != nullptr)
458   Объявляет — const TManagedArray<FLinearColor>& Color = GetAttribute<FLinearColor>("Color", "VectorField");
459   Возвращает Color.GetConstArray()
461 Иначе
463   Возвращает TArray<FLinearColor>()
```

<a id="sym-1414441"></a>

## Chaos::FDebugSolverTask::FDebugSolverTask

Source/Runtime/Experimental/Chaos/Public/Framework/DebugSolverTasks.h, строка 23 · prototype

```
Chaos::FDebugSolverTask::FDebugSolverTask(TFunction<void ()> InStepFunction,FDebugSubstep & InDebugSubstep)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399579)

<a id="sym-1414442"></a>

## Chaos::FDebugSolverTask::~FDebugSolverTask

Source/Runtime/Experimental/Chaos/Public/Framework/DebugSolverTasks.h, строка 24 · prototype

```
Chaos::FDebugSolverTask::~FDebugSolverTask()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1414443"></a>

## Chaos::FDebugSolverTask::DoWork

Source/Runtime/Experimental/Chaos/Public/Framework/DebugSolverTasks.h, строка 27 · prototype

```
void Chaos::FDebugSolverTask::DoWork()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399580)

Комментарий исходника

```
Solver advances.
```

<a id="sym-1414444"></a>

## Chaos::FDebugSolverTask::FDebugSolverTask

Source/Runtime/Experimental/Chaos/Public/Framework/DebugSolverTasks.h, строка 30 · prototype

```
Chaos::FDebugSolverTask::FDebugSolverTask(const FDebugSolverTask &)
```

Явное объявление · строки 30–30

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1414445"></a>

## Chaos::FDebugSolverTask::operator =

Source/Runtime/Experimental/Chaos/Public/Framework/DebugSolverTasks.h, строка 31 · prototype

```
FDebugSolverTask & Chaos::FDebugSolverTask::operator =(const FDebugSolverTask &)
```

Явное объявление · строки 31–31

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1414446"></a>

## Chaos::FDebugSolverTask::GetStatId

Source/Runtime/Experimental/Chaos/Public/Framework/DebugSolverTasks.h, строка 33 · function

```
TStatId Chaos::FDebugSolverTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FDebugSolverTask, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FDebugSolverTask, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-1414447"></a>

## Chaos::FDebugSolverTasks::FDebugSolverTasks

Source/Runtime/Experimental/Chaos/Public/Framework/DebugSolverTasks.h, строка 49 · function

```
Chaos::FDebugSolverTasks::FDebugSolverTasks()
```

AST · строки 49–49

```
49 Инициализирует — : SolverToTaskMap()
49 Пустое тело функции.
```

<a id="sym-1414448"></a>

## Chaos::FDebugSolverTasks::~FDebugSolverTasks

Source/Runtime/Experimental/Chaos/Public/Framework/DebugSolverTasks.h, строка 50 · function

```
Chaos::FDebugSolverTasks::~FDebugSolverTasks()
```

Передаёт управление Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 50–50

```
50 Вызывает Shutdown()
```

<a id="sym-1414449"></a>

## Chaos::FDebugSolverTasks::Add

Source/Runtime/Experimental/Chaos/Public/Framework/DebugSolverTasks.h, строка 53 · prototype

```
void Chaos::FDebugSolverTasks::Add(FPhysicsSolverBase * Solver)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399582)

Комментарий исходника

```
Add debug task entry for the specified solver.
```

<a id="sym-1414450"></a>

## Chaos::FDebugSolverTasks::Remove

Source/Runtime/Experimental/Chaos/Public/Framework/DebugSolverTasks.h, строка 56 · prototype

```
void Chaos::FDebugSolverTasks::Remove(FPhysicsSolverBase * Solver)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399583)

Комментарий исходника

```
Remove the debug task entry for the specified solver, and delete its task if any was created.
```

<a id="sym-1414451"></a>

## Chaos::FDebugSolverTasks::DebugStep

Source/Runtime/Experimental/Chaos/Public/Framework/DebugSolverTasks.h, строка 59 · prototype

```
void Chaos::FDebugSolverTasks::DebugStep(FPhysicsSolverBase * Solver,TFunction<void ()> StepFunction)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399581)

Комментарий исходника

```
Run the specified step function in one go within the current thread, or in a debug thread substep by substep depending on the Solver's DebugSustep status.
```

<a id="sym-1414452"></a>

## Chaos::FDebugSolverTasks::Shutdown

Source/Runtime/Experimental/Chaos/Public/Framework/DebugSolverTasks.h, строка 62 · prototype

```
void Chaos::FDebugSolverTasks::Shutdown()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399584)

Комментарий исходника

```
Shutdown all debug threads.
```

<a id="sym-1414453"></a>

## Chaos::FDebugSolverTasks::FDebugSolverTasks

Source/Runtime/Experimental/Chaos/Public/Framework/DebugSolverTasks.h, строка 81 · function

```
Chaos::FDebugSolverTasks::FDebugSolverTasks()
```

AST · строки 81–81

```
81 Пустое тело функции.
```

<a id="sym-1414454"></a>

## Chaos::FDebugSolverTasks::~FDebugSolverTasks

Source/Runtime/Experimental/Chaos/Public/Framework/DebugSolverTasks.h, строка 82 · prototype

```
Chaos::FDebugSolverTasks::~FDebugSolverTasks()
```

[Разбор связанной реализации](symbols-1415.md#sym-1414448)

<a id="sym-1414455"></a>

## Chaos::FDebugSolverTasks::Add

Source/Runtime/Experimental/Chaos/Public/Framework/DebugSolverTasks.h, строка 84 · function

```
void Chaos::FDebugSolverTasks::Add(FPhysicsSolverBase *)
```

AST · строки 84–84

```
84 Пустое тело функции.
```

<a id="sym-1414456"></a>

## Chaos::FDebugSolverTasks::Remove

Source/Runtime/Experimental/Chaos/Public/Framework/DebugSolverTasks.h, строка 85 · function

```
void Chaos::FDebugSolverTasks::Remove(FPhysicsSolverBase *)
```

AST · строки 85–85

```
85 Пустое тело функции.
```

<a id="sym-1414457"></a>

## Chaos::FDebugSolverTasks::DebugStep

Source/Runtime/Experimental/Chaos/Public/Framework/DebugSolverTasks.h, строка 87 · function

```
void Chaos::FDebugSolverTasks::DebugStep(FPhysicsSolverBase *,TFunction<void ()> StepFunction)
```

Передаёт управление StepFunction без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 87–87

```
87 Вызывает StepFunction()
```

<a id="sym-1414458"></a>

## Chaos::FDebugSolverTasks::Shutdown

Source/Runtime/Experimental/Chaos/Public/Framework/DebugSolverTasks.h, строка 89 · function

```
void Chaos::FDebugSolverTasks::Shutdown()
```

AST · строки 89–89

```
89 Пустое тело функции.
```

<a id="sym-1414459"></a>

## Chaos::TThreadCheckedData::TThreadCheckedData

Source/Runtime/Experimental/Chaos/Public/Framework/ThreadCheckedData.h, строка 16 · function

```
Chaos::TThreadCheckedData::TThreadCheckedData(ArgTs...Args)
```

AST · строки 16–16

```
16 Инициализирует — : Data(Args...)
16 Пустое тело функции.
```

<a id="sym-1414460"></a>

## Chaos::TThreadCheckedData::~TThreadCheckedData

Source/Runtime/Experimental/Chaos/Public/Framework/ThreadCheckedData.h, строка 18 · prototype

```
Chaos::TThreadCheckedData::~TThreadCheckedData()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1414461"></a>

## Chaos::TThreadCheckedData::Get

Source/Runtime/Experimental/Chaos/Public/Framework/ThreadCheckedData.h, строка 20 · function

```
const T & Chaos::TThreadCheckedData::Get() const
```

Границы Ctags · строки 20–24

```
22 Вызывает CheckT::CheckRead()
23 Возвращает Data
```

<a id="sym-1414462"></a>

## Chaos::TThreadCheckedData::Get

Source/Runtime/Experimental/Chaos/Public/Framework/ThreadCheckedData.h, строка 26 · function

```
T & Chaos::TThreadCheckedData::Get()
```

Границы Ctags · строки 26–30

```
28 Вызывает CheckT::CheckReadWrite()
29 Возвращает Data
```

<a id="sym-1414463"></a>

## Chaos::TThreadCheckedData::operator ->

Source/Runtime/Experimental/Chaos/Public/Framework/ThreadCheckedData.h, строка 32 · function

```
T * Chaos::TThreadCheckedData::operator ->()
```

AST · строки 32–36

```
34 Вызывает CheckT::CheckRead()
35 Возвращает &Data
```

<a id="sym-1414464"></a>

## Chaos::TThreadCheckedData::operator ->

Source/Runtime/Experimental/Chaos/Public/Framework/ThreadCheckedData.h, строка 38 · function

```
const T * Chaos::TThreadCheckedData::operator ->() const
```

AST · строки 38–42

```
40 Вызывает CheckT::CheckRead()
41 Возвращает &Data
```

<a id="sym-1414465"></a>

## Chaos::FCheckGameplayThread::CheckRead

Source/Runtime/Experimental/Chaos/Public/Framework/ThreadCheckedData.h, строка 51 · function

```
void Chaos::FCheckGameplayThread::CheckRead()
```

AST · строки 51–54

```
53 Вызывает CHAOS_CHECK(IsInGameThread())
```

<a id="sym-1414466"></a>

## Chaos::FCheckGameplayThread::CheckReadWrite

Source/Runtime/Experimental/Chaos/Public/Framework/ThreadCheckedData.h, строка 56 · function

```
void Chaos::FCheckGameplayThread::CheckReadWrite()
```

AST · строки 56–59

```
58 Вызывает CHAOS_CHECK(IsInGameThread())
```

<a id="sym-1414467"></a>

## Chaos::FCheckPhysicsThread::CheckRead

Source/Runtime/Experimental/Chaos/Public/Framework/ThreadCheckedData.h, строка 64 · function

```
void Chaos::FCheckPhysicsThread::CheckRead()
```

Передаёт управление CheckReadWrite без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает CheckReadWrite()
```

<a id="sym-1414468"></a>

## Chaos::FCheckPhysicsThread::CheckReadWrite

Source/Runtime/Experimental/Chaos/Public/Framework/ThreadCheckedData.h, строка 69 · function

```
void Chaos::FCheckPhysicsThread::CheckReadWrite()
```

AST · строки 69–73

```
70 Пустое тело функции.
```

<a id="sym-1414469"></a>

## Chaos::ThreadingPrivate::IncReadDepth

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 79 · prototype

```
void Chaos::ThreadingPrivate::IncReadDepth(void * Instance)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399600)

Комментарий исходника

```
Control the current thread read/write depths
```

<a id="sym-1414470"></a>

## Chaos::ThreadingPrivate::IncWriteDepth

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 80 · prototype

```
void Chaos::ThreadingPrivate::IncWriteDepth(void * Instance)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399601)

<a id="sym-1414471"></a>

## Chaos::ThreadingPrivate::DecReadDepth

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 81 · prototype

```
void Chaos::ThreadingPrivate::DecReadDepth(void * Instance)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399602)

<a id="sym-1414472"></a>

## Chaos::ThreadingPrivate::DecWriteDepth

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 82 · prototype

```
void Chaos::ThreadingPrivate::DecWriteDepth(void * Instance)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399603)

<a id="sym-1414473"></a>

## Chaos::ThreadingPrivate::GetThreadReadDepth

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 85 · prototype

```
uint32 Chaos::ThreadingPrivate::GetThreadReadDepth(void * Instance)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399604)

Комментарий исходника

```
Get the calling thread's current read depth
```

<a id="sym-1414474"></a>

## Chaos::ThreadingPrivate::CheckLockReadAssumption

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 94 · prototype

```
void Chaos::ThreadingPrivate::CheckLockReadAssumption(const TCHAR * Context)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399598)

Комментарий исходника

```
Checks assumptions for functions marked _AssumesLocked in the interface.
```

<a id="sym-1414475"></a>

## Chaos::ThreadingPrivate::CheckLockWriteAssumption

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 95 · prototype

```
void Chaos::ThreadingPrivate::CheckLockWriteAssumption(const TCHAR * Context)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399599)

<a id="sym-1414476"></a>

## Chaos::FPhysicsThreadContext::IsInPhysicsSimContext

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 174 · function

```
bool Chaos::FPhysicsThreadContext::IsInPhysicsSimContext() const
```

Результат определяет оператор > для левого операнда PhysicsSimContext и правого операнда 0.

AST · строки 174–177

```
176 Возвращает PhysicsSimContext > 0
```

<a id="sym-1414477"></a>

## Chaos::FPhysicsThreadContext::IsInGameThreadContext

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 179 · function

```
bool Chaos::FPhysicsThreadContext::IsInGameThreadContext() const
```

AST · строки 179–182

```
181 Возвращает (IsInGameThread() || GameThreadContext > 0) && !bFrozenGameThread
```

<a id="sym-1414478"></a>

## Chaos::FPhysicsThreadContext::IncPhysicsSimContext

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 184 · function

```
void Chaos::FPhysicsThreadContext::IncPhysicsSimContext()
```

AST · строки 184–187

```
186 Операция — ++PhysicsSimContext
```

<a id="sym-1414479"></a>

## Chaos::FPhysicsThreadContext::DecPhysicsSimContext

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 189 · function

```
void Chaos::FPhysicsThreadContext::DecPhysicsSimContext()
```

AST · строки 189–193

```
191 Вызывает check(PhysicsSimContext > 0)
192 Операция — --PhysicsSimContext
```

<a id="sym-1414480"></a>

## Chaos::FPhysicsThreadContext::IncGameThreadContext

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 195 · function

```
void Chaos::FPhysicsThreadContext::IncGameThreadContext()
```

AST · строки 195–198

```
197 Операция — ++GameThreadContext
```

<a id="sym-1414481"></a>

## Chaos::FPhysicsThreadContext::DecGameThreadContext

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 200 · function

```
void Chaos::FPhysicsThreadContext::DecGameThreadContext()
```

AST · строки 200–204

```
202 Вызывает check(GameThreadContext > 0)
203 Операция — --GameThreadContext
```

<a id="sym-1414482"></a>

## Chaos::FPhysicsThreadContext::FreezeGameThreadContext

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 206 · function

```
void Chaos::FPhysicsThreadContext::FreezeGameThreadContext()
```

AST · строки 206–210

```
208 Вызывает ensure(!bFrozenGameThread)
209 Записывает в bFrozenGameThread значение true
```

<a id="sym-1414483"></a>

## Chaos::FPhysicsThreadContext::UnFreezeGameThreadContext

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 212 · function

```
void Chaos::FPhysicsThreadContext::UnFreezeGameThreadContext()
```

AST · строки 212–216

```
214 Вызывает ensure(bFrozenGameThread)
215 Записывает в bFrozenGameThread значение false
```

<a id="sym-1414484"></a>

## Chaos::FPhysicsThreadContextScope::FPhysicsThreadContextScope

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 226 · function

```
Chaos::FPhysicsThreadContextScope::FPhysicsThreadContextScope(bool InParentIsPhysicsSimContext)
```

AST · строки 226–233

```
227 Инициализирует — : bParentIsPhysicsSimContext(InParentIsPhysicsSimContext)
229 Если (bParentIsPhysicsSimContext)
231   Вызывает FPhysicsThreadContext::Get().IncPhysicsSimContext()
```

<a id="sym-1414485"></a>

## Chaos::FPhysicsThreadContextScope::~FPhysicsThreadContextScope

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 235 · function

```
Chaos::FPhysicsThreadContextScope::~FPhysicsThreadContextScope()
```

AST · строки 235–241

```
237 Если (bParentIsPhysicsSimContext)
239   Вызывает FPhysicsThreadContext::Get().DecPhysicsSimContext()
```

<a id="sym-1414486"></a>

## Chaos::FGameThreadContextScope::FGameThreadContextScope

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 248 · function

```
Chaos::FGameThreadContextScope::FGameThreadContextScope(bool InParentIsGameThreadContext)
```

AST · строки 248–255

```
249 Инициализирует — : bParentIsGameThreadContext(InParentIsGameThreadContext)
251 Если (bParentIsGameThreadContext)
253   Вызывает FPhysicsThreadContext::Get().IncGameThreadContext()
```

<a id="sym-1414487"></a>

## Chaos::FGameThreadContextScope::~FGameThreadContextScope

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 257 · function

```
Chaos::FGameThreadContextScope::~FGameThreadContextScope()
```

AST · строки 257–263

```
259 Если (bParentIsGameThreadContext)
261   Вызывает FPhysicsThreadContext::Get().DecGameThreadContext()
```

<a id="sym-1414488"></a>

## Chaos::FFrozenGameThreadContextScope::FFrozenGameThreadContextScope

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 270 · function

```
Chaos::FFrozenGameThreadContextScope::FFrozenGameThreadContextScope()
```

AST · строки 270–273

```
272 Вызывает FPhysicsThreadContext::Get().FreezeGameThreadContext()
```

<a id="sym-1414489"></a>

## Chaos::FFrozenGameThreadContextScope::~FFrozenGameThreadContextScope

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 275 · function

```
Chaos::FFrozenGameThreadContextScope::~FFrozenGameThreadContextScope()
```

AST · строки 275–278

```
277 Вызывает FPhysicsThreadContext::Get().UnFreezeGameThreadContext()
```

<a id="sym-1414490"></a>

## Chaos::IsInPhysicsThreadContext

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 282 · function

```
bool Chaos::IsInPhysicsThreadContext()
```

AST · строки 282–285

```
284 Возвращает FPhysicsThreadContext::Get().IsInPhysicsSimContext()
```

<a id="sym-1414491"></a>

## Chaos::IsInGameThreadContext

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 287 · function

```
bool Chaos::IsInGameThreadContext()
```

AST · строки 287–290

```
289 Возвращает FPhysicsThreadContext::Get().IsInGameThreadContext()
```

<a id="sym-1414492"></a>

## Chaos::EnsureIsInPhysicsThreadContext

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 292 · function

```
void Chaos::EnsureIsInPhysicsThreadContext()
```

AST · строки 292–295

```
294 Вызывает ensure(IsInPhysicsThreadContext())
```

<a id="sym-1414493"></a>

## Chaos::EnsureIsInGameThreadContext

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 297 · function

```
void Chaos::EnsureIsInGameThreadContext()
```

AST · строки 297–300

```
299 Вызывает ensure(IsInGameThreadContext())
```

<a id="sym-1414494"></a>

## Chaos::EnsureIsInPhysicsThreadContext

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 302 · function

```
void Chaos::EnsureIsInPhysicsThreadContext()
```

AST · строки 302–304

```
303 Пустое тело функции.
```

<a id="sym-1414495"></a>

## Chaos::EnsureIsInGameThreadContext

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 306 · function

```
void Chaos::EnsureIsInGameThreadContext()
```

AST · строки 306–308

```
307 Пустое тело функции.
```

<a id="sym-1414496"></a>

## Chaos::FPhysicsSceneGuard::FPhysicsSceneGuard

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 328 · function

```
Chaos::FPhysicsSceneGuard::FPhysicsSceneGuard()
```

AST · строки 328–332

```
330 Записывает в TlsSlot значение FPlatformTLS::AllocTlsSlot()
331 Вызывает CurrentWriterThreadId.Store(0)
```

<a id="sym-1414497"></a>

## Chaos::FPhysicsSceneGuard::~FPhysicsSceneGuard

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 334 · function

```
Chaos::FPhysicsSceneGuard::~FPhysicsSceneGuard()
```

AST · строки 334–344

```
336 Если (FPlatformTLS::IsValidTlsSlot(TlsSlot))
339   Ветка препроцессора — #if CHAOS_CHECKED
340     Вызывает ensureMsgf(CurrentWriterThreadId.Load() == 0, TEXT("Shutting down a physics scene guard but thread %u still holds a write lock"), CurrentWriterThreadId.Load())
342   Вызывает FPlatformTLS::FreeTlsSlot(TlsSlot)
```

<a id="sym-1414498"></a>

## Chaos::FPhysicsSceneGuard::FPhysicsSceneGuard

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 346 · prototype

```
Chaos::FPhysicsSceneGuard::FPhysicsSceneGuard(const FPhysicsSceneGuard & InOther)
```

Явное объявление · строки 346–346

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1414499"></a>

## Chaos::FPhysicsSceneGuard::FPhysicsSceneGuard

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 347 · prototype

```
Chaos::FPhysicsSceneGuard::FPhysicsSceneGuard(FPhysicsSceneGuard && InOther)
```

Явное объявление · строки 347–347

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1414500"></a>

## Chaos::FPhysicsSceneGuard::operator =

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 348 · prototype

```
FPhysicsSceneGuard & Chaos::FPhysicsSceneGuard::operator =(const FPhysicsSceneGuard & InOther)
```

Явное объявление · строки 348–348

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1414501"></a>

## Chaos::FPhysicsSceneGuard::operator =

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 349 · prototype

```
FPhysicsSceneGuard & Chaos::FPhysicsSceneGuard::operator =(FPhysicsSceneGuard && InOther)
```

Явное объявление · строки 349–349

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1414502"></a>

## Chaos::FPhysicsSceneGuard::ReadLock

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 351 · function

```
void Chaos::FPhysicsSceneGuard::ReadLock()
```

AST · строки 351–367

```
353 Объявляет — const FSceneLockTls ThreadData = ModifyTls([](FSceneLockTls& ThreadDataInner) {ThreadDataInner.ReadDepth++; });
355 Объявляет — const uint32 ThisThreadId = FPlatformTLS::GetCurrentThreadId();
358 Если (CurrentWriterThreadId.Load() != ThisThreadId && ThreadData.ReadDepth == 1)
360   Вызывает InnerLock.ReadLock()
363 Ветка препроцессора — #if PHYSICS_THREAD_CONTEXT
365   Вызывает FPhysicsThreadContext::Get().IncGameThreadContext()
```

<a id="sym-1414503"></a>

## Chaos::FPhysicsSceneGuard::ReadLock::__anon05c881290102

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 353 · function

```
Chaos::FPhysicsSceneGuard::ReadLock::__anon05c881290102(FSceneLockTls& ThreadDataInner)
```

Лямбда AST · строки 353–353

```
353 Захват лямбды — []
353 Операция — ThreadDataInner.ReadDepth++
```

<a id="sym-1414504"></a>

## Chaos::FPhysicsSceneGuard::WriteLock

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 369 · function

```
void Chaos::FPhysicsSceneGuard::WriteLock()
```

AST · строки 369–385

```
371 Вызывает ModifyTls([](FSceneLockTls& ThreadDataInner) {ThreadDataInner.WriteDepth++; })
373 Объявляет — const uint32 ThisThreadId = FPlatformTLS::GetCurrentThreadId();
375 Если (CurrentWriterThreadId.Load() != ThisThreadId)
377   Вызывает InnerLock.WriteLock()
378   Вызывает CurrentWriterThreadId.Store(ThisThreadId)
381 Ветка препроцессора — #if PHYSICS_THREAD_CONTEXT
383   Вызывает FPhysicsThreadContext::Get().IncGameThreadContext()
```

<a id="sym-1414505"></a>

## Chaos::FPhysicsSceneGuard::WriteLock::__anon05c881290202

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 371 · function

```
Chaos::FPhysicsSceneGuard::WriteLock::__anon05c881290202(FSceneLockTls& ThreadDataInner)
```

Лямбда AST · строки 371–371

```
371 Захват лямбды — []
371 Операция — ThreadDataInner.WriteDepth++
```

<a id="sym-1414506"></a>

## Chaos::FPhysicsSceneGuard::ReadUnlock

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 387 · function

```
void Chaos::FPhysicsSceneGuard::ReadUnlock()
```

AST с фрагментами · строки 387–417

```
389 Объявляет — const FSceneLockTls ThreadData = ModifyTls([](FSceneLockTls& ThreadDataInner) { if(ThreadDataInner.ReadDepth > 0) { ThreadDataInner.ReadDepth--; } else { #if CHAOS_CHECKED ensureMsgf(false, TEXT("ReadUnlock called on physics scene guard when the thread does not hold the lock")); #else UE_LOGF(LogChaos, Warning, "ReadUnlock called on physics scene guard when the thread does not hold the lock") #endif } });
406 Объявляет — const uint32 ThisThreadId = FPlatformTLS::GetCurrentThreadId();
408 Если (CurrentWriterThreadId.Load() != ThisThreadId && ThreadData.ReadDepth == 0)
410   Вызывает InnerLock.ReadUnlock()
413 Ветка препроцессора — #if PHYSICS_THREAD_CONTEXT
415   Вызывает FPhysicsThreadContext::Get().DecGameThreadContext()
```

<a id="sym-1414507"></a>

## Chaos::FPhysicsSceneGuard::ReadUnlock::__anon05c881290302

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 390 · function

```
Chaos::FPhysicsSceneGuard::ReadUnlock::__anon05c881290302(FSceneLockTls& ThreadDataInner)
```

Лямбда AST с фрагментами · строки 390–404

```
389 Захват лямбды — []
391 Если (ThreadDataInner.ReadDepth > 0)
393   Операция — ThreadDataInner.ReadDepth--
395 Иначе
397   Ветка препроцессора — #if CHAOS_CHECKED
398     Вызывает ensureMsgf(false, TEXT("ReadUnlock called on physics scene guard when the thread does not hold the lock"))
399     Ветка препроцессора — #else
400       Вызывает UE_LOGF(LogChaos, Warning, "ReadUnlock called on physics scene guard when the thread does not hold the lock")
```

<a id="sym-1414508"></a>

## Chaos::FPhysicsSceneGuard::WriteUnlock

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 419 · function

```
void Chaos::FPhysicsSceneGuard::WriteUnlock()
```

AST с фрагментами · строки 419–446

```
421 Объявляет — const uint32 ThisThreadId = FPlatformTLS::GetCurrentThreadId();
423 Если (CurrentWriterThreadId.Load() == ThisThreadId)
425   Объявляет — const FSceneLockTls ThreadData = ModifyTls([](FSceneLockTls& ThreadDataInner) {ThreadDataInner.WriteDepth--; });
427   Если (ThreadData.WriteDepth == 0)
429     Вызывает CurrentWriterThreadId.Store(0)
430     Вызывает InnerLock.WriteUnlock()
433 Иначе
435   Ветка препроцессора — #if CHAOS_CHECKED
436     Вызывает ensureMsgf(false, TEXT("WriteUnlock called on physics scene guard when the thread does not hold the lock"))
437     Ветка препроцессора — #else
438       Вызывает UE_LOGF(LogChaos, Warning, "ReadUnlock called on physics scene guard when the thread does not hold the lock")
442 Ветка препроцессора — #if PHYSICS_THREAD_CONTEXT
444   Вызывает FPhysicsThreadContext::Get().DecGameThreadContext()
```

<a id="sym-1414509"></a>

## Chaos::FPhysicsSceneGuard::WriteUnlock::__anon05c881290402

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 425 · function

```
Chaos::FPhysicsSceneGuard::WriteUnlock::__anon05c881290402(FSceneLockTls& ThreadDataInner)
```

Лямбда AST · строки 425–425

```
425 Захват лямбды — []
425 Операция — ThreadDataInner.WriteDepth--
```

<a id="sym-1414510"></a>

## Chaos::FPhysicsSceneGuard::FSceneLockTls::FSceneLockTls

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 457 · function

```
Chaos::FPhysicsSceneGuard::FSceneLockTls::FSceneLockTls()
```

AST · строки 457–460

```
458 Инициализирует — : WriteDepth(0) , ReadDepth(0)
460 Пустое тело функции.
```

<a id="sym-1414511"></a>

## Chaos::FPhysicsSceneGuard::ModifyTls

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 476 · function

```
const FSceneLockTls Chaos::FPhysicsSceneGuard::ModifyTls(CallableType Callable)
```

AST · строки 476–490

```
478 Вызывает checkSlow(FPlatformTLS::IsValidTlsSlot(TlsSlot))
480 Объявляет — void* ThreadData = FPlatformTLS::GetTlsValue(TlsSlot);
482 Объявляет — FSceneLockTls TlsData;
483 Записывает в TlsData.PtrDummy значение ThreadData
485 Вызывает Callable(TlsData)
487 Вызывает FPlatformTLS::SetTlsValue(TlsSlot, TlsData.PtrDummy)
489 Возвращает TlsData
```

<a id="sym-1414512"></a>

## Chaos::TMutexScopeLock::TMutexScopeLock

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 504 · function

```
Chaos::TMutexScopeLock::TMutexScopeLock(MutexType & InMutex)
```

AST · строки 504–508

```
505 Инициализирует — : Mutex(InMutex)
507 Вызывает Mutex.Lock()
```

<a id="sym-1414513"></a>

## Chaos::TMutexScopeLock::~TMutexScopeLock

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 510 · function

```
Chaos::TMutexScopeLock::~TMutexScopeLock()
```

Передаёт управление Mutex.Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 510–513

```
512 Вызывает Mutex.Unlock()
```

<a id="sym-1414514"></a>

## Chaos::TMutexScopeLock::TMutexScopeLock

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 518 · prototype

```
Chaos::TMutexScopeLock::TMutexScopeLock()
```

Явное объявление · строки 518–518

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1414515"></a>

## Chaos::TMutexScopeLock::TMutexScopeLock

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 519 · prototype

```
Chaos::TMutexScopeLock::TMutexScopeLock(const TMutexScopeLock &)
```

Явное объявление · строки 519–519

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1414516"></a>

## Chaos::TMutexScopeLock::TMutexScopeLock

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 520 · prototype

```
Chaos::TMutexScopeLock::TMutexScopeLock(TMutexScopeLock &&)
```

Явное объявление · строки 520–520

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1414517"></a>

## Chaos::TMutexScopeLock::operator =

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 521 · prototype

```
TMutexScopeLock & Chaos::TMutexScopeLock::operator =(const TMutexScopeLock &)
```

Явное объявление · строки 521–521

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1414518"></a>

## Chaos::TMutexScopeLock::operator =

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 522 · prototype

```
TMutexScopeLock & Chaos::TMutexScopeLock::operator =(TMutexScopeLock &&)
```

Явное объявление · строки 522–522

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1414519"></a>

## Chaos::TRwFifoLock::TRwFifoLock

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 542 · function

```
Chaos::TRwFifoLock::TRwFifoLock()
```

AST · строки 542–546

```
543 Инициализирует — : NumReaders(0)
544 Пустое тело функции.
```

<a id="sym-1414520"></a>

## Chaos::TRwFifoLock::~TRwFifoLock

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 548 · prototype

```
Chaos::TRwFifoLock::~TRwFifoLock()
```

Явное объявление · строки 548–548

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1414521"></a>

## Chaos::TRwFifoLock::ReadLock

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 550 · function

```
void Chaos::TRwFifoLock::ReadLock()
```

AST · строки 550–577

```
552 Вызывает TRACE_CHAOS_BEGIN_LOCK(Chaos::Insights::ELockEventType::RWLockReadLock)
553 Если (ThreadingPrivate::GetThreadReadDepth(this) == 0)
555   Объявляет — TMutexScopeLock<MutexType> Guard(Mutex);
559   Операция — ++NumReaders
561 Иначе
566   Операция — ++NumReaders
569 Ветка препроцессора — #if PHYSICS_THREAD_CONTEXT
571   Вызывает FPhysicsThreadContext::Get().IncGameThreadContext()
574 Операция — CHAOS_RECORD_ENTER_READ_LOCK
576 Вызывает TRACE_CHAOS_ACQUIRE_LOCK()
```

<a id="sym-1414522"></a>

## Chaos::TRwFifoLock::WriteLock

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 579 · function

```
void Chaos::TRwFifoLock::WriteLock()
```

AST · строки 579–622

```
581 Вызывает TRACE_CHAOS_BEGIN_LOCK(Chaos::Insights::ELockEventType::RWLockWriteLock)
583 Ветка препроцессора — #if CHAOS_SCENE_LOCK_CHECKS
584   Если (ThreadingPrivate::GetThreadReadDepth(this) > 0)
586     Вызывает ensureMsgf(false, TEXT("A thread holding a read lock on the physics scene attempted to upgrade to a write lock - this is not supported, performing an unsafe write."))
589     Ветка препроцессора — #if PHYSICS_THREAD_CONTEXT
591       Вызывает FPhysicsThreadContext::Get().IncGameThreadContext()
594     Завершает вызов без значения
598 Вызывает Mutex.Lock()
601 Цикл — for(;;)
603   Если (NumReaders.load() == 0)
606     Выходит из ближайшего цикла или switch — break;
612   Вызывает FPlatformProcess::Yield()
615 Операция — CHAOS_RECORD_ENTER_WRITE_LOCK
617 Ветка препроцессора — #if PHYSICS_THREAD_CONTEXT
619   Вызывает FPhysicsThreadContext::Get().IncGameThreadContext()
621 Вызывает TRACE_CHAOS_ACQUIRE_LOCK()
```

<a id="sym-1414523"></a>

## Chaos::TRwFifoLock::ReadUnlock

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 624 · function

```
void Chaos::TRwFifoLock::ReadUnlock()
```

AST · строки 624–637

```
626 Операция — CHAOS_RECORD_LEAVE_READ_LOCK
629 Операция — --NumReaders
631 Ветка препроцессора — #if PHYSICS_THREAD_CONTEXT
633   Вызывает FPhysicsThreadContext::Get().DecGameThreadContext()
636 Вызывает TRACE_CHAOS_END_LOCK()
```

<a id="sym-1414524"></a>

## Chaos::TRwFifoLock::WriteUnlock

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 639 · function

```
void Chaos::TRwFifoLock::WriteUnlock()
```

AST · строки 639–650

```
641 Операция — CHAOS_RECORD_LEAVE_WRITE_LOCK
643 Вызывает Mutex.Unlock()
644 Ветка препроцессора — #if PHYSICS_THREAD_CONTEXT
646   Вызывает FPhysicsThreadContext::Get().DecGameThreadContext()
649 Вызывает TRACE_CHAOS_END_LOCK()
```

<a id="sym-1414525"></a>

## Chaos::FPhysSpinLock::FPhysSpinLock

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 667 · function

```
Chaos::FPhysSpinLock::FPhysSpinLock()
```

AST · строки 667–672

```
668 Инициализирует — : Next(0) , Current(0) , WriterId(0) , Count()
672 Пустое тело функции.
```

<a id="sym-1414526"></a>

## Chaos::FPhysSpinLock::Lock

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 674 · function

```
void Chaos::FPhysSpinLock::Lock()
```

AST · строки 674–701

```
677 Если (WriterId.load() == FPlatformTLS::GetCurrentThreadId())
679   Операция — Count++
680   Завершает вызов без значения
684 Объявляет — uint32 WaitFor = Next.fetch_add(1, std::memory_order_acquire);
685 Цикл — for(;;)
687   Если (WaitFor == Current.load())
689     Выходит из ближайшего цикла или switch — break;
695   Вызывает FPlatformProcess::Yield()
699 Вызывает WriterId.store(FPlatformTLS::GetCurrentThreadId())
700 Операция — Count++
```

<a id="sym-1414527"></a>

## Chaos::FPhysSpinLock::Unlock

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 703 · function

```
void Chaos::FPhysSpinLock::Unlock()
```

AST · строки 703–718

```
705 Вызывает checkf(WriterId.load() == FPlatformTLS::GetCurrentThreadId(), TEXT("A thread unlocked without owning the lock (calling Lock first)"))
706 Вызывает checkf(Count > 0, TEXT("A thread unlocked a lock that had no outstanding lock scopes"))
709 Если (--Count == 0)
712   Вызывает WriterId.store(0)
716   Операция — ++Current
```

<a id="sym-1414528"></a>

## Chaos::FPhysicsRwLock::FRwLockInfo::FRwLockInfo

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 735 · function

```
Chaos::FPhysicsRwLock::FRwLockInfo::FRwLockInfo(void * TlsSlotValue)
```

AST · строки 735–739

```
737 Записывает в ThreadReadDepth значение uint32(uint64(TlsSlotValue))
738 Записывает в ThreadWriteDepth значение uint64(TlsSlotValue) >> 32
```

<a id="sym-1414529"></a>

## Chaos::FPhysicsRwLock::FRwLockInfo::GetTlsSlotValue

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 740 · function

```
void * Chaos::FPhysicsRwLock::FRwLockInfo::GetTlsSlotValue()
```

AST · строки 740–744

```
742 Объявляет — uint64 ValueOut = uint64(ThreadReadDepth) | (uint64(ThreadWriteDepth) << 32);
743 Возвращает (void*)ValueOut
```

<a id="sym-1414530"></a>

## Chaos::FPhysicsRwLock::FPhysicsRwLock

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 752 · function

```
Chaos::FPhysicsRwLock::FPhysicsRwLock()
```

AST · строки 752–756

```
754 Записывает в TlsSlot значение FPlatformTLS::AllocTlsSlot()
755 Вызывает check(FPlatformTLS::IsValidTlsSlot(TlsSlot))
```

<a id="sym-1414531"></a>

## Chaos::FPhysicsRwLock::~FPhysicsRwLock

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 758 · function

```
Chaos::FPhysicsRwLock::~FPhysicsRwLock()
```

AST · строки 758–762

```
760 Вызывает check(FPlatformTLS::IsValidTlsSlot(TlsSlot))
761 Вызывает FPlatformTLS::FreeTlsSlot(TlsSlot)
```

<a id="sym-1414532"></a>

## Chaos::FPhysicsRwLock::ReadLock

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 764 · function

```
void Chaos::FPhysicsRwLock::ReadLock()
```

AST с фрагментами · строки 764–782

```
766 Вызывает TRACE_CHAOS_BEGIN_LOCK(Chaos::Insights::ELockEventType::RWLockReadLock)
768 Объявляет — FRwLockInfo ThreadInfo(FPlatformTLS::GetTlsValue(TlsSlot));
769 Операция — ThreadInfo.ThreadReadDepth++
770 Вызывает FPlatformTLS::SetTlsValue(TlsSlot, ThreadInfo.GetTlsSlotValue())
772 Если (ThreadInfo.ThreadReadDepth + ThreadInfo.ThreadWriteDepth == 1)
774   Вызывает RwLock.ReadLock()
777 Ветка препроцессора — #if PHYSICS_THREAD_CONTEXT
779   Вызывает FPhysicsThreadContext::Get().IncGameThreadContext()
781 Вызывает TRACE_CHAOS_ACQUIRE_LOCK()
```

<a id="sym-1414533"></a>

## Chaos::FPhysicsRwLock::WriteLock

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 783 · function

```
void Chaos::FPhysicsRwLock::WriteLock()
```

AST с фрагментами · строки 783–806

```
785 Вызывает TRACE_CHAOS_BEGIN_LOCK(Chaos::Insights::ELockEventType::RWLockWriteLock)
787 Объявляет — FRwLockInfo ThreadInfo(FPlatformTLS::GetTlsValue(TlsSlot));
788 Операция — ThreadInfo.ThreadWriteDepth++
789 Вызывает FPlatformTLS::SetTlsValue(TlsSlot, ThreadInfo.GetTlsSlotValue())
791 Ветка препроцессора — #if CHAOS_SCENE_LOCK_CHECKS
792   Если (ThreadInfo.ThreadReadDepth > 0)
794     Вызывает UE_LOGF(LogChaos, Warning, "Attempt to upgrade a read lock to a write lock. This is not supported. Writes will be unsafe")
797 Если (ThreadInfo.ThreadReadDepth + ThreadInfo.ThreadWriteDepth == 1)
799   Вызывает RwLock.WriteLock()
801 Ветка препроцессора — #if PHYSICS_THREAD_CONTEXT
803   Вызывает FPhysicsThreadContext::Get().IncGameThreadContext()
805 Вызывает TRACE_CHAOS_ACQUIRE_LOCK()
```

<a id="sym-1414534"></a>

## Chaos::FPhysicsRwLock::ReadUnlock

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 807 · function

```
void Chaos::FPhysicsRwLock::ReadUnlock()
```

AST с фрагментами · строки 807–823

```
809 Объявляет — FRwLockInfo ThreadInfo(FPlatformTLS::GetTlsValue(TlsSlot));
810 Операция — ThreadInfo.ThreadReadDepth--
811 Вызывает FPlatformTLS::SetTlsValue(TlsSlot, ThreadInfo.GetTlsSlotValue())
813 Если (ThreadInfo.ThreadWriteDepth + ThreadInfo.ThreadReadDepth == 0)
815   Вызывает RwLock.ReadUnlock()
818 Ветка препроцессора — #if PHYSICS_THREAD_CONTEXT
820   Вызывает FPhysicsThreadContext::Get().DecGameThreadContext()
822 Вызывает TRACE_CHAOS_END_LOCK()
```

<a id="sym-1414535"></a>

## Chaos::FPhysicsRwLock::WriteUnlock

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 824 · function

```
void Chaos::FPhysicsRwLock::WriteUnlock()
```

AST с фрагментами · строки 824–839

```
826 Объявляет — FRwLockInfo ThreadInfo(FPlatformTLS::GetTlsValue(TlsSlot));
827 Операция — ThreadInfo.ThreadWriteDepth--
828 Вызывает FPlatformTLS::SetTlsValue(TlsSlot, ThreadInfo.GetTlsSlotValue())
829 Если (ThreadInfo.ThreadWriteDepth + ThreadInfo.ThreadReadDepth == 0)
831   Вызывает RwLock.WriteUnlock()
834 Ветка препроцессора — #if PHYSICS_THREAD_CONTEXT
836   Вызывает FPhysicsThreadContext::Get().DecGameThreadContext()
838 Вызывает TRACE_CHAOS_END_LOCK()
```

<a id="sym-1414536"></a>

## Chaos::FPhysicsSimpleMutexLock::FPhysicsSimpleMutexLock

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 853 · function

```
Chaos::FPhysicsSimpleMutexLock::FPhysicsSimpleMutexLock()
```

AST · строки 853–855

```
854 Пустое тело функции.
```

<a id="sym-1414537"></a>

## Chaos::FPhysicsSimpleMutexLock::~FPhysicsSimpleMutexLock

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 857 · prototype

```
Chaos::FPhysicsSimpleMutexLock::~FPhysicsSimpleMutexLock()
```

Явное объявление · строки 857–857

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1414538"></a>

## Chaos::FPhysicsSimpleMutexLock::ReadLock

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 859 · function

```
void Chaos::FPhysicsSimpleMutexLock::ReadLock()
```

AST · строки 859–866

```
861 Вызывает Cs.Lock()
862 Ветка препроцессора — #if PHYSICS_THREAD_CONTEXT
864   Вызывает FPhysicsThreadContext::Get().IncGameThreadContext()
```

<a id="sym-1414539"></a>

## Chaos::FPhysicsSimpleMutexLock::WriteLock

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 867 · function

```
void Chaos::FPhysicsSimpleMutexLock::WriteLock()
```

AST · строки 867–874

```
869 Вызывает Cs.Lock()
870 Ветка препроцессора — #if PHYSICS_THREAD_CONTEXT
872   Вызывает FPhysicsThreadContext::Get().IncGameThreadContext()
```

<a id="sym-1414540"></a>

## Chaos::FPhysicsSimpleMutexLock::ReadUnlock

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 875 · function

```
void Chaos::FPhysicsSimpleMutexLock::ReadUnlock()
```

AST · строки 875–883

```
877 Вызывает Cs.Unlock()
879 Ветка препроцессора — #if PHYSICS_THREAD_CONTEXT
881   Вызывает FPhysicsThreadContext::Get().DecGameThreadContext()
```

<a id="sym-1414541"></a>

## Chaos::FPhysicsSimpleMutexLock::WriteUnlock

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 884 · function

```
void Chaos::FPhysicsSimpleMutexLock::WriteUnlock()
```

AST · строки 884–892

```
886 Вызывает Cs.Unlock()
888 Ветка препроцессора — #if PHYSICS_THREAD_CONTEXT
890   Вызывает FPhysicsThreadContext::Get().DecGameThreadContext()
```

<a id="sym-1414542"></a>

## Chaos::TPhysicsSceneGuardScopedWrite::TPhysicsSceneGuardScopedWrite

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 906 · function

```
Chaos::TPhysicsSceneGuardScopedWrite::TPhysicsSceneGuardScopedWrite(MutexType & InMutex)
```

AST · строки 906–911

```
907 Инициализирует — : Mutex(InMutex)
909 Вызывает CSV_SCOPED_TIMING_STAT(PhysicsVerbose,AcquireSceneWriteLock)
910 Вызывает Mutex.WriteLock()
```

<a id="sym-1414543"></a>

## Chaos::TPhysicsSceneGuardScopedWrite::~TPhysicsSceneGuardScopedWrite

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 913 · function

```
Chaos::TPhysicsSceneGuardScopedWrite::~TPhysicsSceneGuardScopedWrite()
```

Передаёт управление Mutex.WriteUnlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 913–916

```
915 Вызывает Mutex.WriteUnlock()
```

<a id="sym-1414544"></a>

## Chaos::TPhysicsSceneGuardScopedWrite::TPhysicsSceneGuardScopedWrite

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 919 · prototype

```
Chaos::TPhysicsSceneGuardScopedWrite::TPhysicsSceneGuardScopedWrite()
```

Явное объявление · строки 919–919

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1414545"></a>

## Chaos::TPhysicsSceneGuardScopedWrite::TPhysicsSceneGuardScopedWrite

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 920 · prototype

```
Chaos::TPhysicsSceneGuardScopedWrite::TPhysicsSceneGuardScopedWrite(const TPhysicsSceneGuardScopedWrite &)
```

Явное объявление · строки 920–920

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1414546"></a>

## Chaos::TPhysicsSceneGuardScopedWrite::TPhysicsSceneGuardScopedWrite

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 921 · prototype

```
Chaos::TPhysicsSceneGuardScopedWrite::TPhysicsSceneGuardScopedWrite(TPhysicsSceneGuardScopedWrite &&)
```

Явное объявление · строки 921–921

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1414547"></a>

## Chaos::TPhysicsSceneGuardScopedWrite::operator =

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 922 · prototype

```
TPhysicsSceneGuardScopedWrite & Chaos::TPhysicsSceneGuardScopedWrite::operator =(const TPhysicsSceneGuardScopedWrite &)
```

Явное объявление · строки 922–922

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1414548"></a>

## Chaos::TPhysicsSceneGuardScopedWrite::operator =

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 923 · prototype

```
TPhysicsSceneGuardScopedWrite & Chaos::TPhysicsSceneGuardScopedWrite::operator =(TPhysicsSceneGuardScopedWrite &&)
```

Явное объявление · строки 923–923

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1414549"></a>

## Chaos::TPhysicsSceneGuardScopedRead::TPhysicsSceneGuardScopedRead

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 935 · function

```
Chaos::TPhysicsSceneGuardScopedRead::TPhysicsSceneGuardScopedRead(MutexType & InMutex)
```

AST · строки 935–940

```
936 Инициализирует — : Mutex(InMutex)
938 Вызывает CSV_SCOPED_TIMING_STAT(PhysicsVerbose, AcquireSceneReadLock)
939 Вызывает Mutex.ReadLock()
```

<a id="sym-1414550"></a>

## Chaos::TPhysicsSceneGuardScopedRead::~TPhysicsSceneGuardScopedRead

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 942 · function

```
Chaos::TPhysicsSceneGuardScopedRead::~TPhysicsSceneGuardScopedRead()
```

Передаёт управление Mutex.ReadUnlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 942–945

```
944 Вызывает Mutex.ReadUnlock()
```

<a id="sym-1414551"></a>

## Chaos::TPhysicsSceneGuardScopedRead::TPhysicsSceneGuardScopedRead

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 948 · prototype

```
Chaos::TPhysicsSceneGuardScopedRead::TPhysicsSceneGuardScopedRead()
```

Явное объявление · строки 948–948

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1414552"></a>

## Chaos::TPhysicsSceneGuardScopedRead::TPhysicsSceneGuardScopedRead

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 949 · prototype

```
Chaos::TPhysicsSceneGuardScopedRead::TPhysicsSceneGuardScopedRead(const TPhysicsSceneGuardScopedRead &)
```

Явное объявление · строки 949–949

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1414553"></a>

## Chaos::TPhysicsSceneGuardScopedRead::TPhysicsSceneGuardScopedRead

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 950 · prototype

```
Chaos::TPhysicsSceneGuardScopedRead::TPhysicsSceneGuardScopedRead(TPhysicsSceneGuardScopedRead &&)
```

Явное объявление · строки 950–950

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1414554"></a>

## Chaos::TPhysicsSceneGuardScopedRead::operator =

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 951 · prototype

```
TPhysicsSceneGuardScopedRead & Chaos::TPhysicsSceneGuardScopedRead::operator =(const TPhysicsSceneGuardScopedRead &)
```

Явное объявление · строки 951–951

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1414555"></a>

## Chaos::TPhysicsSceneGuardScopedRead::operator =

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 952 · prototype

```
TPhysicsSceneGuardScopedRead & Chaos::TPhysicsSceneGuardScopedRead::operator =(TPhysicsSceneGuardScopedRead &&)
```

Явное объявление · строки 952–952

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1414556"></a>

## Chaos::FPhysSceneLockTransactionallySafe::FPhysSceneLockTransactionallySafe

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 1002 · function

```
UE_AUTORTFM_ALWAYS_OPEN Chaos::FPhysSceneLockTransactionallySafe::FPhysSceneLockTransactionallySafe()
```

AST · строки 1002–1016

```
1002 Инициализирует — : State(MakeShared<FState>())
1004 Если (AutoRTFM::IsTransactional())
1006   Объявляет — const AutoRTFM::ETransactionStatus Status = AutoRTFM::Close([this] { AutoRTFM::PushOnAbortHandler(this, [this] { this->~FPhysSceneLockTransactionallySafe(); }); });
1014   Вызывает ensure(AutoRTFM::ETransactionStatus::Executing == Status)
```

<a id="sym-1414557"></a>

## Chaos::FPhysSceneLockTransactionallySafe::FPhysSceneLockTransactionallySafe::__anon05c881290702

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 1007 · function

```
Chaos::FPhysSceneLockTransactionallySafe::FPhysSceneLockTransactionallySafe::__anon05c881290702
```

Лямбда AST · строки 1007–1012

```
1006 Захват лямбды — [this]
1008 Вызывает AutoRTFM::PushOnAbortHandler(this, [this] { this->~FPhysSceneLockTransactionallySafe(); })
```

<a id="sym-1414558"></a>

## Chaos::FPhysSceneLockTransactionallySafe::FPhysSceneLockTransactionallySafe::__anon05c881290702::__anon05c881290802

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 1009 · function

```
Chaos::FPhysSceneLockTransactionallySafe::FPhysSceneLockTransactionallySafe::__anon05c881290702::__anon05c881290802
```

Лямбда AST · строки 1009–1011

```
1008 Захват лямбды — [this]
1010 Вызывает this->~FPhysSceneLockTransactionallySafe()
```

<a id="sym-1414559"></a>

## Chaos::FPhysSceneLockTransactionallySafe::~FPhysSceneLockTransactionallySafe

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 1018 · function

```
Chaos::FPhysSceneLockTransactionallySafe::~FPhysSceneLockTransactionallySafe()
```

AST с фрагментами · строки 1018–1039

```
1020 Если (AutoRTFM::IsTransactional())
1022   Объявляет — const AutoRTFM::ETransactionStatus Status = AutoRTFM::Close([this] { AutoRTFM::PopOnAbortHandler(this); // We explicitly copy the state here for the case that `this` was stack // allocated and has already died before the on-commit is hit. AutoRTFM::OnCommit([State = AutoRTFM::TOpenWrapper{this->State}] { ensure(0 == State.Object->TransactionalLockCount); }); });
1034   Вызывает ensure(AutoRTFM::ETransactionStatus::Executing == Status)
1038 Вызывает AutoRTFM::Open([&] AUTORTFM_DISABLE { State = nullptr; })
```

<a id="sym-1414560"></a>

## Chaos::FPhysSceneLockTransactionallySafe::~FPhysSceneLockTransactionallySafe::__anon05c881290902

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 1023 · function

```
Chaos::FPhysSceneLockTransactionallySafe::~FPhysSceneLockTransactionallySafe::__anon05c881290902
```

Лямбда AST · строки 1023–1032

```
1022 Захват лямбды — [this]
1024 Вызывает AutoRTFM::PopOnAbortHandler(this)
1028 Вызывает AutoRTFM::OnCommit([State = AutoRTFM::TOpenWrapper{this->State}] { ensure(0 == State.Object->TransactionalLockCount); })
```

<a id="sym-1414561"></a>

## Chaos::FPhysSceneLockTransactionallySafe::~FPhysSceneLockTransactionallySafe::__anon05c881290902::__anon05c881290a02

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 1029 · function

```
Chaos::FPhysSceneLockTransactionallySafe::~FPhysSceneLockTransactionallySafe::__anon05c881290902::__anon05c881290a02
```

Лямбда AST · строки 1029–1031

```
1028 Захват лямбды — [State = AutoRTFM::TOpenWrapper{this->State}]
1030 Вызывает ensure(0 == State.Object->TransactionalLockCount)
```

<a id="sym-1414562"></a>

## Chaos::FPhysSceneLockTransactionallySafe::ReadLock

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 1041 · function

```
void Chaos::FPhysSceneLockTransactionallySafe::ReadLock()
```

AST · строки 1041–1053

```
1043 Если (!AutoRTFM::IsIdle())
1046   Вызывает WriteLock()
1048 Иначе
1050   Вызывает State->Lock.ReadLock()
1051   Вызывает ensure(0 == State->TransactionalLockCount)
```

<a id="sym-1414563"></a>

## Chaos::FPhysSceneLockTransactionallySafe::ReadUnlock

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 1055 · function

```
void Chaos::FPhysSceneLockTransactionallySafe::ReadUnlock()
```

AST · строки 1055–1067

```
1057 Если (!AutoRTFM::IsIdle())
1060   Вызывает WriteUnlock()
1062 Иначе
1064   Вызывает ensure(0 == State->TransactionalLockCount)
1065   Вызывает State->Lock.ReadUnlock()
```

<a id="sym-1414564"></a>

## Chaos::FPhysSceneLockTransactionallySafe::WriteLock

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 1069 · function

```
void Chaos::FPhysSceneLockTransactionallySafe::WriteLock()
```

AST с фрагментами · строки 1069–1104

```
1071 Если (!AutoRTFM::IsIdle())
1073   Операция — UE_AUTORTFM_OPEN { // The transactional system which can increment TransactionalLockCount // is always single-threaded, thus this is safe to check without atomicity. if (0 == State->TransactionalLockCount) { State->Lock.WriteLock(); } State->TransactionalLockCount += 1; }
1087   Вызывает AutoRTFM::OnAbort([State = AutoRTFM::TOpenWrapper{this->State}] { ensure(0 != State.Object->TransactionalLockCount); State.Object->TransactionalLockCount -= 1; if (0 == State.Object->TransactionalLockCount) { State.Object->Lock.WriteUnlock(); } })
1099 Иначе
1101   Вызывает State->Lock.WriteLock()
1102   Вызывает ensure(0 == State->TransactionalLockCount)
```

<a id="sym-1414565"></a>

## Chaos::FPhysSceneLockTransactionallySafe::WriteLock::__anon05c881290b02

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 1088 · function

```
Chaos::FPhysSceneLockTransactionallySafe::WriteLock::__anon05c881290b02
```

Лямбда AST · строки 1088–1097

```
1087 Захват лямбды — [State = AutoRTFM::TOpenWrapper{this->State}]
1089 Вызывает ensure(0 != State.Object->TransactionalLockCount)
1091 Обновляет State.Object->TransactionalLockCount операцией -= с 1
1093 Если (0 == State.Object->TransactionalLockCount)
1095   Вызывает State.Object->Lock.WriteUnlock()
```

<a id="sym-1414566"></a>

## Chaos::FPhysSceneLockTransactionallySafe::WriteUnlock

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 1106 · function

```
void Chaos::FPhysSceneLockTransactionallySafe::WriteUnlock()
```

AST · строки 1106–1129

```
1108 Если (!AutoRTFM::IsIdle())
1112   Вызывает AutoRTFM::OnCommit([State = AutoRTFM::TOpenWrapper{this->State}] { ensure(0 != State.Object->TransactionalLockCount); State.Object->TransactionalLockCount -= 1; if (0 == State.Object->TransactionalLockCount) { State.Object->Lock.WriteUnlock(); } })
1124 Иначе
1126   Вызывает ensure(0 == State->TransactionalLockCount)
1127   Вызывает State->Lock.WriteUnlock()
```

<a id="sym-1414567"></a>

## Chaos::FPhysSceneLockTransactionallySafe::WriteUnlock::__anon05c881290c02

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 1113 · function

```
Chaos::FPhysSceneLockTransactionallySafe::WriteUnlock::__anon05c881290c02
```

Лямбда AST · строки 1113–1122

```
1112 Захват лямбды — [State = AutoRTFM::TOpenWrapper{this->State}]
1114 Вызывает ensure(0 != State.Object->TransactionalLockCount)
1116 Обновляет State.Object->TransactionalLockCount операцией -= с 1
1118 Если (0 == State.Object->TransactionalLockCount)
1120   Вызывает State.Object->Lock.WriteUnlock()
```

<a id="sym-1414568"></a>

## Chaos::FPhysSceneLockRemoteObject::ReadLock

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 1161 · function

```
void Chaos::FPhysSceneLockRemoteObject::ReadLock()
```

AST · строки 1161–1167

```
1163 Если (GPhysSceneLockRemoteObjectCallbacks.ReadLock)
1164   Вызывает GPhysSceneLockRemoteObjectCallbacks.ReadLock(this)
1165 Иначе
1166   Вызывает UnderlyingLock.ReadLock()
```

<a id="sym-1414569"></a>

## Chaos::FPhysSceneLockRemoteObject::ReadUnlock

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 1169 · function

```
void Chaos::FPhysSceneLockRemoteObject::ReadUnlock()
```

AST · строки 1169–1175

```
1171 Если (GPhysSceneLockRemoteObjectCallbacks.ReadUnlock)
1172   Вызывает GPhysSceneLockRemoteObjectCallbacks.ReadUnlock(this)
1173 Иначе
1174   Вызывает UnderlyingLock.ReadUnlock()
```

<a id="sym-1414570"></a>

## Chaos::FPhysSceneLockRemoteObject::WriteLock

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 1177 · function

```
void Chaos::FPhysSceneLockRemoteObject::WriteLock()
```

AST · строки 1177–1183

```
1179 Если (GPhysSceneLockRemoteObjectCallbacks.WriteLock)
1180   Вызывает GPhysSceneLockRemoteObjectCallbacks.WriteLock(this)
1181 Иначе
1182   Вызывает UnderlyingLock.WriteLock()
```

<a id="sym-1414571"></a>

## Chaos::FPhysSceneLockRemoteObject::WriteUnlock

Source/Runtime/Experimental/Chaos/Public/Framework/Threading.h, строка 1185 · function

```
void Chaos::FPhysSceneLockRemoteObject::WriteUnlock()
```

AST · строки 1185–1191

```
1187 Если (GPhysSceneLockRemoteObjectCallbacks.WriteUnlock)
1188   Вызывает GPhysSceneLockRemoteObjectCallbacks.WriteUnlock(this)
1189 Иначе
1190   Вызывает UnderlyingLock.WriteUnlock()
```

<a id="sym-1414572"></a>

## Chaos::ITimeStep::~ITimeStep

Source/Runtime/Experimental/Chaos/Public/Framework/TimeStep.h, строка 12 · prototype

```
Chaos::ITimeStep::~ITimeStep()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1414573"></a>

## Chaos::ITimeStep::Reset

Source/Runtime/Experimental/Chaos/Public/Framework/TimeStep.h, строка 19 · function

```
void Chaos::ITimeStep::Reset()
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-1414574"></a>

## Chaos::ITimeStep::Update

Source/Runtime/Experimental/Chaos/Public/Framework/TimeStep.h, строка 25 · prototype

```
void Chaos::ITimeStep::Update()
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1414575"></a>

## Chaos::ITimeStep::GetCalculatedDt

Source/Runtime/Experimental/Chaos/Public/Framework/TimeStep.h, строка 28 · prototype

```
float Chaos::ITimeStep::GetCalculatedDt() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1414576"></a>

## Chaos::ITimeStep::GetActualDt

Source/Runtime/Experimental/Chaos/Public/Framework/TimeStep.h, строка 34 · function

```
float Chaos::ITimeStep::GetActualDt() const
```

Возвращает результат GetCalculatedDt без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает GetCalculatedDt()
```

<a id="sym-1414577"></a>

## Chaos::ITimeStep::SetTarget

Source/Runtime/Experimental/Chaos/Public/Framework/TimeStep.h, строка 37 · function

```
void Chaos::ITimeStep::SetTarget(float InTarget)
```

AST · строки 37–37

```
37 Операция — (void)InTarget
```

<a id="sym-1414578"></a>

## Chaos::ITimeStep::GetTarget

Source/Runtime/Experimental/Chaos/Public/Framework/TimeStep.h, строка 40 · function

```
float Chaos::ITimeStep::GetTarget() const
```

Возвращает результат GetCalculatedDt без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает GetCalculatedDt()
```

<a id="sym-1414579"></a>

## Chaos::FFixedTimeStep::Reset

Source/Runtime/Experimental/Chaos/Public/Framework/TimeStep.h, строка 48 · prototype

```
void Chaos::FFixedTimeStep::Reset()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399605)

Комментарий исходника

```
ITimeStep interface
```

<a id="sym-1414580"></a>

## Chaos::FFixedTimeStep::Update

Source/Runtime/Experimental/Chaos/Public/Framework/TimeStep.h, строка 49 · prototype

```
void Chaos::FFixedTimeStep::Update()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399606)

<a id="sym-1414581"></a>

## Chaos::FFixedTimeStep::GetCalculatedDt

Source/Runtime/Experimental/Chaos/Public/Framework/TimeStep.h, строка 50 · prototype

```
float Chaos::FFixedTimeStep::GetCalculatedDt() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399607)

<a id="sym-1414582"></a>

## Chaos::FFixedTimeStep::GetActualDt

Source/Runtime/Experimental/Chaos/Public/Framework/TimeStep.h, строка 51 · prototype

```
float Chaos::FFixedTimeStep::GetActualDt() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399608)

<a id="sym-1414583"></a>

## Chaos::FFixedTimeStep::SetTarget

Source/Runtime/Experimental/Chaos/Public/Framework/TimeStep.h, строка 52 · prototype

```
void Chaos::FFixedTimeStep::SetTarget(float InTarget)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399609)

<a id="sym-1414584"></a>

## Chaos::FFixedTimeStep::GetTarget

Source/Runtime/Experimental/Chaos/Public/Framework/TimeStep.h, строка 53 · prototype

```
float Chaos::FFixedTimeStep::GetTarget() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399610)

<a id="sym-1414585"></a>

## Chaos::FVariableTimeStep::Reset

Source/Runtime/Experimental/Chaos/Public/Framework/TimeStep.h, строка 68 · prototype

```
void Chaos::FVariableTimeStep::Reset()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399611)

Комментарий исходника

```
ITimeStep interface
```

<a id="sym-1414586"></a>

## Chaos::FVariableTimeStep::Update

Source/Runtime/Experimental/Chaos/Public/Framework/TimeStep.h, строка 69 · prototype

```
void Chaos::FVariableTimeStep::Update()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399612)

<a id="sym-1414587"></a>

## Chaos::FVariableTimeStep::GetCalculatedDt

Source/Runtime/Experimental/Chaos/Public/Framework/TimeStep.h, строка 70 · prototype

```
float Chaos::FVariableTimeStep::GetCalculatedDt() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399613)

<a id="sym-1414588"></a>

## Chaos::FVariableWithCapTimestep::Reset

Source/Runtime/Experimental/Chaos/Public/Framework/TimeStep.h, строка 82 · prototype

```
void Chaos::FVariableWithCapTimestep::Reset()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399619)

Комментарий исходника

```
ITimeStep interface
```

<a id="sym-1414589"></a>

## Chaos::FVariableWithCapTimestep::Update

Source/Runtime/Experimental/Chaos/Public/Framework/TimeStep.h, строка 83 · prototype

```
void Chaos::FVariableWithCapTimestep::Update()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399620)

<a id="sym-1414590"></a>

## Chaos::FVariableWithCapTimestep::GetCalculatedDt

Source/Runtime/Experimental/Chaos/Public/Framework/TimeStep.h, строка 84 · prototype

```
float Chaos::FVariableWithCapTimestep::GetCalculatedDt() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399621)

<a id="sym-1414591"></a>

## Chaos::FVariableWithCapTimestep::GetActualDt

Source/Runtime/Experimental/Chaos/Public/Framework/TimeStep.h, строка 85 · prototype

```
float Chaos::FVariableWithCapTimestep::GetActualDt() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399622)

<a id="sym-1414592"></a>

## Chaos::FVariableMinimumWithCapTimestep::Reset

Source/Runtime/Experimental/Chaos/Public/Framework/TimeStep.h, строка 99 · prototype

```
void Chaos::FVariableMinimumWithCapTimestep::Reset()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399614)

Комментарий исходника

```
ITimeStep interface
```

<a id="sym-1414593"></a>

## Chaos::FVariableMinimumWithCapTimestep::Update

Source/Runtime/Experimental/Chaos/Public/Framework/TimeStep.h, строка 100 · prototype

```
void Chaos::FVariableMinimumWithCapTimestep::Update()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399615)

<a id="sym-1414594"></a>

## Chaos::FVariableMinimumWithCapTimestep::GetCalculatedDt

Source/Runtime/Experimental/Chaos/Public/Framework/TimeStep.h, строка 101 · prototype

```
float Chaos::FVariableMinimumWithCapTimestep::GetCalculatedDt() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399616)

<a id="sym-1414595"></a>

## Chaos::FVariableMinimumWithCapTimestep::GetActualDt

Source/Runtime/Experimental/Chaos/Public/Framework/TimeStep.h, строка 102 · prototype

```
float Chaos::FVariableMinimumWithCapTimestep::GetActualDt() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399617)

<a id="sym-1414596"></a>

## Chaos::FVariableMinimumWithCapTimestep::SetTarget

Source/Runtime/Experimental/Chaos/Public/Framework/TimeStep.h, строка 103 · prototype

```
void Chaos::FVariableMinimumWithCapTimestep::SetTarget(float InTarget)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399618)

<a id="sym-1414597"></a>

## Chaos::TTripleBufferedData::TTripleBufferedData

Source/Runtime/Experimental/Chaos/Public/Framework/TripleBufferedData.h, строка 75 · function

```
Chaos::TTripleBufferedData::TTripleBufferedData()
```

AST · строки 75–81

```
76 Инициализирует — : ProducerThreadBuffer(&Buffers[0]) , ConsumerThreadBuffer(&Buffers[1]) , Interchange(&Buffers[2]) , Counter(0) , LastId(0)
81 Пустое тело функции.
```

<a id="sym-1414598"></a>

## Chaos::TTripleBufferedData::ExchangeProducerBuffer

Source/Runtime/Experimental/Chaos/Public/Framework/TripleBufferedData.h, строка 114 · function

```
DataType * Chaos::TTripleBufferedData::ExchangeProducerBuffer()
```

AST · строки 114–123

```
116 Записывает в ProducerThreadBuffer значение Interchange.Exchange(ProducerThreadBuffer)
117 Если (!ProducerThreadBuffer->Value)
119   Записывает в ProducerThreadBuffer->Value значение TUniquePtr<DataType>(new DataType())
121 Записывает в ProducerThreadBuffer->Id значение ++Counter
122 Возвращает ProducerThreadBuffer->Value.Get()
```

<a id="sym-1414599"></a>

## Chaos::TTripleBufferedData::ExchangeConsumerBuffer

Source/Runtime/Experimental/Chaos/Public/Framework/TripleBufferedData.h, строка 152 · function

```
DataType * Chaos::TTripleBufferedData::ExchangeConsumerBuffer()
```

AST · строки 152–162

```
154 Записывает в ConsumerThreadBuffer значение Interchange.Exchange(ConsumerThreadBuffer)
155 Если (ConsumerThreadBuffer->Id <= LastId && LastId - ConsumerThreadBuffer->Id < TNumericLimits<uint32>::Max())
158   Возвращает nullptr
160 Записывает в LastId значение ConsumerThreadBuffer->Id
161 Возвращает ConsumerThreadBuffer->Value.Get()
```

<a id="sym-1414600"></a>

## Chaos::TTripleBufferedData::TTripleBufferedData

Source/Runtime/Experimental/Chaos/Public/Framework/TripleBufferedData.h, строка 166 · prototype

```
Chaos::TTripleBufferedData::TTripleBufferedData(TTripleBufferedData && Other)
```

Явное объявление · строки 166–166

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1414601"></a>

## Chaos::TTripleBufferedData::TTripleBufferedData

Source/Runtime/Experimental/Chaos/Public/Framework/TripleBufferedData.h, строка 167 · prototype

```
Chaos::TTripleBufferedData::TTripleBufferedData(const TTripleBufferedData &)
```

Явное объявление · строки 167–167

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1414602"></a>

## Chaos::TTripleBufferedData::operator =

Source/Runtime/Experimental/Chaos/Public/Framework/TripleBufferedData.h, строка 168 · prototype

```
TTripleBufferedData & Chaos::TTripleBufferedData::operator =(TTripleBufferedData &&)
```

Явное объявление · строки 168–168

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1414603"></a>

## Chaos::TTripleBufferedData::operator =

Source/Runtime/Experimental/Chaos/Public/Framework/TripleBufferedData.h, строка 169 · prototype

```
TTripleBufferedData & Chaos::TTripleBufferedData::operator =(const TTripleBufferedData &)
```

Явное объявление · строки 169–169

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1414604"></a>

## Chaos::TTripleBufferedData::DataTypeWrapper::DataTypeWrapper

Source/Runtime/Experimental/Chaos/Public/Framework/TripleBufferedData.h, строка 173 · function

```
Chaos::TTripleBufferedData::DataTypeWrapper::DataTypeWrapper()
```

AST · строки 173–176

```
174 Инициализирует — : Value(nullptr) , Id(0)
176 Пустое тело функции.
```

<a id="sym-1414605"></a>

## Chaos::TTripleBufferedData::DataTypeWrapper::DataTypeWrapper

Source/Runtime/Experimental/Chaos/Public/Framework/TripleBufferedData.h, строка 177 · prototype

```
Chaos::TTripleBufferedData::DataTypeWrapper::DataTypeWrapper(const DataTypeWrapper &)
```

Явное объявление · строки 177–177

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1414606"></a>

## Chaos::TTripleBufferedData::DataTypeWrapper::DataTypeWrapper

Source/Runtime/Experimental/Chaos/Public/Framework/TripleBufferedData.h, строка 178 · function

```
Chaos::TTripleBufferedData::DataTypeWrapper::DataTypeWrapper(DataTypeWrapper && Other)
```

AST · строки 178–181

```
179 Инициализирует — : Value(MoveTemp(Other.Value)) , Id(MoveTemp(Other.Id))
181 Пустое тело функции.
```

<a id="sym-1414607"></a>

## Chaos::TTripleBufferedData::DataTypeWrapper::operator =

Source/Runtime/Experimental/Chaos/Public/Framework/TripleBufferedData.h, строка 183 · prototype

```
void Chaos::TTripleBufferedData::DataTypeWrapper::operator =(const DataTypeWrapper & Other)
```

Явное объявление · строки 183–183

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1414608"></a>

## Chaos::Facades::FCollectionAnchoringFacade::FCollectionAnchoringFacade

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionAnchoringFacade.h, строка 17 · prototype

```
Chaos::Facades::FCollectionAnchoringFacade::FCollectionAnchoringFacade(FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399623)

<a id="sym-1414609"></a>

## Chaos::Facades::FCollectionAnchoringFacade::FCollectionAnchoringFacade

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionAnchoringFacade.h, строка 18 · prototype

```
Chaos::Facades::FCollectionAnchoringFacade::FCollectionAnchoringFacade(const FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399624)

<a id="sym-1414610"></a>

## Chaos::Facades::FCollectionAnchoringFacade::DefineSchema

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionAnchoringFacade.h, строка 21 · function

```
void Chaos::Facades::FCollectionAnchoringFacade::DefineSchema()
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-1414611"></a>

## Chaos::Facades::FCollectionAnchoringFacade::IsValid

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionAnchoringFacade.h, строка 24 · prototype

```
bool Chaos::Facades::FCollectionAnchoringFacade::IsValid() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399625)

Комментарий исходника

```
Valid if all accessors arrays are available
```

<a id="sym-1414612"></a>

## Chaos::Facades::FCollectionAnchoringFacade::IsConst

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionAnchoringFacade.h, строка 27 · function

```
bool Chaos::Facades::FCollectionAnchoringFacade::IsConst() const
```

Возвращает результат InitialDynamicStateAttribute.IsConst без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает InitialDynamicStateAttribute.IsConst()
```

<a id="sym-1414613"></a>

## Chaos::Facades::FCollectionAnchoringFacade::HasInitialDynamicStateAttribute

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionAnchoringFacade.h, строка 33 · prototype

```
bool Chaos::Facades::FCollectionAnchoringFacade::HasInitialDynamicStateAttribute() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399626)

<a id="sym-1414614"></a>

## Chaos::Facades::FCollectionAnchoringFacade::GetInitialDynamicState

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionAnchoringFacade.h, строка 35 · prototype

```
EObjectStateType Chaos::Facades::FCollectionAnchoringFacade::GetInitialDynamicState(int32 TransformIndex) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399630)

<a id="sym-1414615"></a>

## Chaos::Facades::FCollectionAnchoringFacade::SetInitialDynamicState

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionAnchoringFacade.h, строка 36 · prototype

```
void Chaos::Facades::FCollectionAnchoringFacade::SetInitialDynamicState(int32 TransformIndex,EObjectStateType State)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399631)

<a id="sym-1414616"></a>

## Chaos::Facades::FCollectionAnchoringFacade::SetInitialDynamicState

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionAnchoringFacade.h, строка 37 · prototype

```
void Chaos::Facades::FCollectionAnchoringFacade::SetInitialDynamicState(const TArray<int32> & TransformIndices,EObjectStateType State)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399632)

<a id="sym-1414617"></a>

## Chaos::Facades::FCollectionAnchoringFacade::HasAnchoredAttribute

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionAnchoringFacade.h, строка 39 · prototype

```
bool Chaos::Facades::FCollectionAnchoringFacade::HasAnchoredAttribute() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399627)

<a id="sym-1414618"></a>

## Chaos::Facades::FCollectionAnchoringFacade::AddAnchoredAttribute

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionAnchoringFacade.h, строка 40 · prototype

```
void Chaos::Facades::FCollectionAnchoringFacade::AddAnchoredAttribute()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399628)

<a id="sym-1414619"></a>

## Chaos::Facades::FCollectionAnchoringFacade::CopyAnchoredAttribute

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionAnchoringFacade.h, строка 41 · prototype

```
void Chaos::Facades::FCollectionAnchoringFacade::CopyAnchoredAttribute(const FCollectionAnchoringFacade & Other)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399629)

<a id="sym-1414620"></a>

## Chaos::Facades::FCollectionAnchoringFacade::IsAnchored

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionAnchoringFacade.h, строка 43 · prototype

```
bool Chaos::Facades::FCollectionAnchoringFacade::IsAnchored(int32 TransformIndex) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399633)

<a id="sym-1414621"></a>

## Chaos::Facades::FCollectionAnchoringFacade::SetAnchored

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionAnchoringFacade.h, строка 44 · prototype

```
void Chaos::Facades::FCollectionAnchoringFacade::SetAnchored(int32 TransformIndex,bool bValue)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399634)

<a id="sym-1414622"></a>

## Chaos::Facades::FCollectionAnchoringFacade::SetAnchored

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionAnchoringFacade.h, строка 45 · prototype

```
void Chaos::Facades::FCollectionAnchoringFacade::SetAnchored(const TArray<int32> & TransformIndices,bool bValue)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399635)

<a id="sym-1414623"></a>

## GeometryCollection::Facades::FBoundsFacade::FBoundsFacade

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionBoundsFacade.h, строка 29 · prototype

```
GeometryCollection::Facades::FBoundsFacade::FBoundsFacade(FManagedArrayCollection & InSelf)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399636)

Комментарий исходника

```
FBoundsFacade Constuctor
@param FManagedArrayCollection : Collection input
```

<a id="sym-1414624"></a>

## GeometryCollection::Facades::FBoundsFacade::FBoundsFacade

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionBoundsFacade.h, строка 30 · prototype

```
GeometryCollection::Facades::FBoundsFacade::FBoundsFacade(const FManagedArrayCollection & InSelf)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399637)

<a id="sym-1414625"></a>

## GeometryCollection::Facades::FBoundsFacade::DefineSchema

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionBoundsFacade.h, строка 33 · prototype

```
void GeometryCollection::Facades::FBoundsFacade::DefineSchema()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399638)

Комментарий исходника

```
Create the facade attributes.
```

<a id="sym-1414626"></a>

## GeometryCollection::Facades::FBoundsFacade::IsConst

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionBoundsFacade.h, строка 36 · function

```
bool GeometryCollection::Facades::FBoundsFacade::IsConst() const
```

Возвращает результат BoundingBoxAttribute.IsConst без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает BoundingBoxAttribute.IsConst()
```

<a id="sym-1414627"></a>

## GeometryCollection::Facades::FBoundsFacade::IsValid

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionBoundsFacade.h, строка 39 · prototype

```
bool GeometryCollection::Facades::FBoundsFacade::IsValid() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399639)

Комментарий исходника

```
Is the Facade defined on the collection?
```

<a id="sym-1414628"></a>

## GeometryCollection::Facades::FBoundsFacade::UpdateBoundingBox

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionBoundsFacade.h, строка 42 · prototype

```
void GeometryCollection::Facades::FBoundsFacade::UpdateBoundingBox()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399640)

Комментарий исходника

```
UpdateBoundingBox
```

<a id="sym-1414629"></a>

## GeometryCollection::Facades::FBoundsFacade::GetBoundingBoxes

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionBoundsFacade.h, строка 45 · function

```
const TManagedArray<FBox> & GeometryCollection::Facades::FBoundsFacade::GetBoundingBoxes() const
```

Возвращает результат BoundingBoxAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 45–45

```
45 Возвращает BoundingBoxAttribute.Get()
```

<a id="sym-1414630"></a>

## GeometryCollection::Facades::FBoundsFacade::GetCentroids

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionBoundsFacade.h, строка 51 · prototype

```
TArray<FVector> GeometryCollection::Facades::FBoundsFacade::GetCentroids() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399643)

Комментарий исходника

```
Get center of bounding boxes 
warning : this is indexed on the geometry group not the transform group
```

<a id="sym-1414631"></a>

## GeometryCollection::Facades::FBoundsFacade::GetTransformCentroidsInCollectionSpace

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionBoundsFacade.h, строка 58 · prototype

```
TArray<FVector> GeometryCollection::Facades::FBoundsFacade::GetTransformCentroidsInCollectionSpace() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399644)

Комментарий исходника

```
Get centroid in collection space ( center of the bounding boxes of each transform )
NOTE : Only transform with geometry associated with them will have a centroid , the rest will have a centroid set a the origin of the collection
IMPORTANT : The resulting array is indexed on transform group
```

<a id="sym-1414632"></a>

## GeometryCollection::Facades::FBoundsFacade::GetBoundingBoxInCollectionSpace

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionBoundsFacade.h, строка 61 · prototype

```
FBox GeometryCollection::Facades::FBoundsFacade::GetBoundingBoxInCollectionSpace() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399645)

Комментарий исходника

```
BoundingBox for the whole collection in Collection space
```

<a id="sym-1414633"></a>

## GeometryCollection::Facades::FBoundsFacade::GetBoundingBoxVertexPositions

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionBoundsFacade.h, строка 64 · prototype

```
TArray<FVector> GeometryCollection::Facades::FBoundsFacade::GetBoundingBoxVertexPositions(const FBox & InBox)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399646)

Комментарий исходника

```
Returns the positions of the vertices of an FBox
```

<a id="sym-1414634"></a>

## GeometryCollection::Facades::FBoundsFacade::GetTransformToGeometryIndex

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionBoundsFacade.h, строка 67 · function

```
const TManagedArray<int32> & GeometryCollection::Facades::FBoundsFacade::GetTransformToGeometryIndex() const
```

Возвращает результат TransformToGeometryIndexAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 67–67

```
67 Возвращает TransformToGeometryIndexAttribute.Get()
```

<a id="sym-1414635"></a>

## GeometryCollection::Facades::FBoundsFacade::GetBoundingSphereInCollectionSpace

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionBoundsFacade.h, строка 70 · prototype

```
FSphere GeometryCollection::Facades::FBoundsFacade::GetBoundingSphereInCollectionSpace()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399651)

Комментарий исходника

```
BoundingSphere for the whole collection in Collection space
```

<a id="sym-1414636"></a>

## GeometryCollection::Facades::FBoundsFacade::ComputeBoundingBox

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionBoundsFacade.h, строка 73 · prototype

```
FBox GeometryCollection::Facades::FBoundsFacade::ComputeBoundingBox(const TArray<FVector> InPoints)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399652)

Комментарий исходника

```
Compute boundingBox for a point cloud
```

<a id="sym-1414637"></a>

## GeometryCollection::Facades::FBoundsFacade::UpdateTransformBasedBoundingBox

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionBoundsFacade.h, строка 78 · prototype

```
void GeometryCollection::Facades::FBoundsFacade::UpdateTransformBasedBoundingBox()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399641)

Комментарий исходника

```
Transform based bounds evaluation, where the vertices are nested within a transform
```

<a id="sym-1414638"></a>

## GeometryCollection::Facades::FBoundsFacade::UpdateVertexBasedBoundingBox

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionBoundsFacade.h, строка 81 · prototype

```
void GeometryCollection::Facades::FBoundsFacade::UpdateVertexBasedBoundingBox()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399642)

Комментарий исходника

```
Vertex based bounds evaluation, where the vertices are NOT nested within a transform
```

<a id="sym-1414639"></a>

## GeometryCollection::Facades::FBoundsFacade::ComputeBoundingSphere

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionBoundsFacade.h, строка 85 · prototype

```
FSphere GeometryCollection::Facades::FBoundsFacade::ComputeBoundingSphere(const FBox & InBoundingBox)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399647)

Комментарий исходника

```
Compute a bounding sphere of a box
```

<a id="sym-1414640"></a>

## GeometryCollection::Facades::FBoundsFacade::ComputeBoundingSphereImpl

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionBoundsFacade.h, строка 89 · prototype

```
void GeometryCollection::Facades::FBoundsFacade::ComputeBoundingSphereImpl(const TArray<FVector> & InVertices,FSphere & OutSphere) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399648)

Комментарий исходника

```
Compute a bounding sphere of a point cloud 
These are different implementations and we use the better result
```

<a id="sym-1414641"></a>

## GeometryCollection::Facades::FBoundsFacade::ComputeBoundingSphereImpl2

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionBoundsFacade.h, строка 90 · prototype

```
void GeometryCollection::Facades::FBoundsFacade::ComputeBoundingSphereImpl2(const TArray<FVector> & InVertices,FSphere & OutSphere) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399649)

<a id="sym-1414642"></a>

## GeometryCollection::Facades::FBoundsFacade::ComputeBoundingSphere

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionBoundsFacade.h, строка 91 · prototype

```
void GeometryCollection::Facades::FBoundsFacade::ComputeBoundingSphere(const TArray<FVector> & InVertices,FSphere & OutSphere) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399650)

<a id="sym-1414643"></a>

## GeometryCollection::Facades::FCollisionFacade::FCollisionFacade

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionCollisionFacade.h, строка 29 · prototype

```
GeometryCollection::Facades::FCollisionFacade::FCollisionFacade(FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399653)

<a id="sym-1414644"></a>

## GeometryCollection::Facades::FCollisionFacade::FCollisionFacade

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionCollisionFacade.h, строка 31 · prototype

```
GeometryCollection::Facades::FCollisionFacade::FCollisionFacade(const FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399654)

<a id="sym-1414645"></a>

## GeometryCollection::Facades::FCollisionFacade::DefineSchema

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionCollisionFacade.h, строка 34 · prototype

```
void GeometryCollection::Facades::FCollisionFacade::DefineSchema()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399655)

Комментарий исходника

```
Define the facade
```

<a id="sym-1414646"></a>

## GeometryCollection::Facades::FCollisionFacade::IsConst

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionCollisionFacade.h, строка 37 · function

```
bool GeometryCollection::Facades::FCollisionFacade::IsConst() const
```

Результат определяет оператор == для левого операнда Collection и правого операнда nullptr.

AST · строки 37–37

```
37 Возвращает Collection == nullptr
```

<a id="sym-1414647"></a>

## GeometryCollection::Facades::FCollisionFacade::IsValid

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionCollisionFacade.h, строка 39 · prototype

```
bool GeometryCollection::Facades::FCollisionFacade::IsValid() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399656)

<a id="sym-1414648"></a>

## GeometryCollection::Facades::FCollisionFacade::SetCollisionEnabled

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionCollisionFacade.h, строка 41 · prototype

```
void GeometryCollection::Facades::FCollisionFacade::SetCollisionEnabled(const TArray<int32> & VertexIndices)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399657)

<a id="sym-1414649"></a>

## GeometryCollection::Facades::FCollisionFacade::IsCollisionEnabled

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionCollisionFacade.h, строка 43 · prototype

```
bool GeometryCollection::Facades::FCollisionFacade::IsCollisionEnabled(int32 VertexIndex) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399658)

<a id="sym-1414650"></a>

## GeometryCollection::Facades::FCollectionConnectionGraphFacade::FCollectionConnectionGraphFacade

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionConnectionGraphFacade.h, строка 17 · prototype

```
GeometryCollection::Facades::FCollectionConnectionGraphFacade::FCollectionConnectionGraphFacade(FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399659)

<a id="sym-1414651"></a>

## GeometryCollection::Facades::FCollectionConnectionGraphFacade::FCollectionConnectionGraphFacade

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionConnectionGraphFacade.h, строка 18 · prototype

```
GeometryCollection::Facades::FCollectionConnectionGraphFacade::FCollectionConnectionGraphFacade(const FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399660)

<a id="sym-1414652"></a>

## GeometryCollection::Facades::FCollectionConnectionGraphFacade::IsValid

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionConnectionGraphFacade.h, строка 21 · prototype

```
bool GeometryCollection::Facades::FCollectionConnectionGraphFacade::IsValid() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399661)

Комментарий исходника

```
Does the collection support the facade.
```

<a id="sym-1414653"></a>

## GeometryCollection::Facades::FCollectionConnectionGraphFacade::IsConst

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionConnectionGraphFacade.h, строка 24 · function

```
bool GeometryCollection::Facades::FCollectionConnectionGraphFacade::IsConst() const
```

Возвращает результат ConnectionEdgeStartAttribute.IsConst без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает ConnectionEdgeStartAttribute.IsConst()
```

<a id="sym-1414654"></a>

## GeometryCollection::Facades::FCollectionConnectionGraphFacade::DefineSchema

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionConnectionGraphFacade.h, строка 30 · prototype

```
void GeometryCollection::Facades::FCollectionConnectionGraphFacade::DefineSchema()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399662)

Комментарий исходника

```
Create the facade attributes.
```

<a id="sym-1414655"></a>

## GeometryCollection::Facades::FCollectionConnectionGraphFacade::ClearAttributes

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionConnectionGraphFacade.h, строка 33 · prototype

```
void GeometryCollection::Facades::FCollectionConnectionGraphFacade::ClearAttributes()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399663)

Комментарий исходника

```
Remove the attributes
```

<a id="sym-1414656"></a>

## GeometryCollection::Facades::FCollectionConnectionGraphFacade::ConnectWithContact

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionConnectionGraphFacade.h, строка 36 · prototype

```
void GeometryCollection::Facades::FCollectionConnectionGraphFacade::ConnectWithContact(int32 BoneA,int32 BoneB,float ContactArea)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399667)

Комментарий исходника

```
Connect two bones
```

<a id="sym-1414657"></a>

## GeometryCollection::Facades::FCollectionConnectionGraphFacade::Connect

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionConnectionGraphFacade.h, строка 39 · prototype

```
void GeometryCollection::Facades::FCollectionConnectionGraphFacade::Connect(int32 BoneA,int32 BoneB)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399665)

Комментарий исходника

```
Connect two bones
```

<a id="sym-1414658"></a>

## GeometryCollection::Facades::FCollectionConnectionGraphFacade::EnableContactAreas

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionConnectionGraphFacade.h, строка 42 · prototype

```
void GeometryCollection::Facades::FCollectionConnectionGraphFacade::EnableContactAreas(bool bEnable,float DefaultContactArea=1.0f)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399666)

Комментарий исходника

```
Enable or disable the Contact Area attribute
```

<a id="sym-1414659"></a>

## GeometryCollection::Facades::FCollectionConnectionGraphFacade::ReserveAdditionalConnections

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionConnectionGraphFacade.h, строка 45 · prototype

```
void GeometryCollection::Facades::FCollectionConnectionGraphFacade::ReserveAdditionalConnections(int32 NumAdditionalConnections)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399664)

Комментарий исходника

```
Reserve space for a number of additional connections
```

<a id="sym-1414660"></a>

## GeometryCollection::Facades::FCollectionConnectionGraphFacade::GetConnection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionConnectionGraphFacade.h, строка 52 · prototype

```
TPair<int32,int32> GeometryCollection::Facades::FCollectionConnectionGraphFacade::GetConnection(int32 ConnectionIndex) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399669)

Комментарий исходника

```
Get the transform indices for the ConnectionIndex
```

<a id="sym-1414661"></a>

## GeometryCollection::Facades::FCollectionConnectionGraphFacade::GetConnectionContactArea

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionConnectionGraphFacade.h, строка 54 · prototype

```
float GeometryCollection::Facades::FCollectionConnectionGraphFacade::GetConnectionContactArea(int32 ConnectionIndex) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399670)

Комментарий исходника

```
Get the contact area for the ConnectionIndex
```

<a id="sym-1414662"></a>

## GeometryCollection::Facades::FCollectionConnectionGraphFacade::HasContactAreas

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionConnectionGraphFacade.h, строка 56 · prototype

```
bool GeometryCollection::Facades::FCollectionConnectionGraphFacade::HasContactAreas() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399671)

<a id="sym-1414663"></a>

## GeometryCollection::Facades::FCollectionConnectionGraphFacade::NumConnections

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionConnectionGraphFacade.h, строка 59 · prototype

```
int32 GeometryCollection::Facades::FCollectionConnectionGraphFacade::NumConnections() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399672)

Комментарий исходника

```
Number of connection edges
```

<a id="sym-1414664"></a>

## GeometryCollection::Facades::FCollectionConnectionGraphFacade::HasValidConnections

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionConnectionGraphFacade.h, строка 62 · prototype

```
bool GeometryCollection::Facades::FCollectionConnectionGraphFacade::HasValidConnections() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399673)

Комментарий исходника

```
Verifies the connections indices are valid indices into the Collection's Transform group
```

<a id="sym-1414665"></a>

## GeometryCollection::Facades::FCollectionConnectionGraphFacade::ResetConnections

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionConnectionGraphFacade.h, строка 65 · prototype

```
void GeometryCollection::Facades::FCollectionConnectionGraphFacade::ResetConnections()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399668)

Комментарий исходника

```
Remove all edge connections, but keep the connection attributes
```

<a id="sym-1414666"></a>

## GeometryCollection::Facades::FConstraintOverridesCandidateData::FConstraintOverridesCandidateData

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionConstraintOverrideFacade.h, строка 17 · function

```
GeometryCollection::Facades::FConstraintOverridesCandidateData::FConstraintOverridesCandidateData()
```

AST · строки 17–20

```
18 Инициализирует — : VertexIndex(INDEX_NONE) , BoneIndex(INDEX_NONE)
20 Пустое тело функции.
```

<a id="sym-1414667"></a>

## GeometryCollection::Facades::FConstraintOverridesTargetData::FConstraintOverridesTargetData

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionConstraintOverrideFacade.h, строка 31 · function

```
GeometryCollection::Facades::FConstraintOverridesTargetData::FConstraintOverridesTargetData()
```

AST · строки 31–33

```
32 Инициализирует — : VertexIndex(INDEX_NONE)
33 Пустое тело функции.
```

<a id="sym-1414668"></a>

## GeometryCollection::Facades::FConstraintOverrideCandidateFacade::FConstraintOverrideCandidateFacade

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionConstraintOverrideFacade.h, строка 49 · prototype

```
GeometryCollection::Facades::FConstraintOverrideCandidateFacade::FConstraintOverrideCandidateFacade(FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399674)

<a id="sym-1414669"></a>

## GeometryCollection::Facades::FConstraintOverrideCandidateFacade::FConstraintOverrideCandidateFacade

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionConstraintOverrideFacade.h, строка 50 · prototype

```
GeometryCollection::Facades::FConstraintOverrideCandidateFacade::FConstraintOverrideCandidateFacade(const FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399675)

<a id="sym-1414670"></a>

## GeometryCollection::Facades::FConstraintOverrideCandidateFacade::DefineSchema

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionConstraintOverrideFacade.h, строка 52 · prototype

```
void GeometryCollection::Facades::FConstraintOverrideCandidateFacade::DefineSchema()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399676)

<a id="sym-1414671"></a>

## GeometryCollection::Facades::FConstraintOverrideCandidateFacade::IsConst

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionConstraintOverrideFacade.h, строка 53 · function

```
bool GeometryCollection::Facades::FConstraintOverrideCandidateFacade::IsConst() const
```

Результат определяет оператор == для левого операнда Collection и правого операнда nullptr.

AST · строки 53–53

```
53 Возвращает Collection == nullptr
```

<a id="sym-1414672"></a>

## GeometryCollection::Facades::FConstraintOverrideCandidateFacade::IsValid

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionConstraintOverrideFacade.h, строка 54 · prototype

```
bool GeometryCollection::Facades::FConstraintOverrideCandidateFacade::IsValid() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399677)

<a id="sym-1414673"></a>

## GeometryCollection::Facades::FConstraintOverrideCandidateFacade::Add

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionConstraintOverrideFacade.h, строка 56 · prototype

```
int32 GeometryCollection::Facades::FConstraintOverrideCandidateFacade::Add(FConstraintOverridesCandidateData & InputData)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399678)

<a id="sym-1414674"></a>

## GeometryCollection::Facades::FConstraintOverrideCandidateFacade::Clear

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionConstraintOverrideFacade.h, строка 57 · prototype

```
void GeometryCollection::Facades::FConstraintOverrideCandidateFacade::Clear()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399679)

<a id="sym-1414675"></a>

## GeometryCollection::Facades::FConstraintOverrideCandidateFacade::Get

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionConstraintOverrideFacade.h, строка 58 · prototype

```
FConstraintOverridesCandidateData GeometryCollection::Facades::FConstraintOverrideCandidateFacade::Get(const int32 Index) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399680)

<a id="sym-1414676"></a>

## GeometryCollection::Facades::FConstraintOverrideCandidateFacade::Num

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionConstraintOverrideFacade.h, строка 59 · function

```
int32 GeometryCollection::Facades::FConstraintOverrideCandidateFacade::Num() const
```

Возвращает результат TargetIndexAttribute.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–59

```
59 Возвращает TargetIndexAttribute.Num()
```

<a id="sym-1414677"></a>

## GeometryCollection::Facades::FConstraintOverrideTargetFacade::FConstraintOverrideTargetFacade

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionConstraintOverrideFacade.h, строка 79 · prototype

```
GeometryCollection::Facades::FConstraintOverrideTargetFacade::FConstraintOverrideTargetFacade(FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399681)

<a id="sym-1414678"></a>

## GeometryCollection::Facades::FConstraintOverrideTargetFacade::FConstraintOverrideTargetFacade

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionConstraintOverrideFacade.h, строка 80 · prototype

```
GeometryCollection::Facades::FConstraintOverrideTargetFacade::FConstraintOverrideTargetFacade(const FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399682)

<a id="sym-1414679"></a>

## GeometryCollection::Facades::FConstraintOverrideTargetFacade::DefineSchema

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionConstraintOverrideFacade.h, строка 82 · prototype

```
void GeometryCollection::Facades::FConstraintOverrideTargetFacade::DefineSchema()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399683)

<a id="sym-1414680"></a>

## GeometryCollection::Facades::FConstraintOverrideTargetFacade::IsConst

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionConstraintOverrideFacade.h, строка 83 · function

```
bool GeometryCollection::Facades::FConstraintOverrideTargetFacade::IsConst() const
```

Результат определяет оператор == для левого операнда Collection и правого операнда nullptr.

AST · строки 83–83

```
83 Возвращает Collection == nullptr
```

<a id="sym-1414681"></a>

## GeometryCollection::Facades::FConstraintOverrideTargetFacade::IsValid

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionConstraintOverrideFacade.h, строка 84 · prototype

```
bool GeometryCollection::Facades::FConstraintOverrideTargetFacade::IsValid() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399684)

<a id="sym-1414682"></a>

## GeometryCollection::Facades::FConstraintOverrideTargetFacade::Add

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionConstraintOverrideFacade.h, строка 86 · prototype

```
int32 GeometryCollection::Facades::FConstraintOverrideTargetFacade::Add(FConstraintOverridesTargetData & InputData)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399685)

<a id="sym-1414683"></a>

## GeometryCollection::Facades::FConstraintOverrideTargetFacade::Clear

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionConstraintOverrideFacade.h, строка 87 · prototype

```
void GeometryCollection::Facades::FConstraintOverrideTargetFacade::Clear()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399686)

<a id="sym-1414684"></a>

## GeometryCollection::Facades::FConstraintOverrideTargetFacade::Get

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionConstraintOverrideFacade.h, строка 88 · prototype

```
FConstraintOverridesTargetData GeometryCollection::Facades::FConstraintOverrideTargetFacade::Get(const int32 Index) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399687)

<a id="sym-1414685"></a>

## GeometryCollection::Facades::FConstraintOverrideTargetFacade::GetIndex

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionConstraintOverrideFacade.h, строка 89 · prototype

```
int32 GeometryCollection::Facades::FConstraintOverrideTargetFacade::GetIndex(const int32 Index) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399688)

<a id="sym-1414686"></a>

## GeometryCollection::Facades::FConstraintOverrideTargetFacade::GetPosition

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionConstraintOverrideFacade.h, строка 90 · prototype

```
const FVector3f & GeometryCollection::Facades::FConstraintOverrideTargetFacade::GetPosition(const int32 Index) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399689)

<a id="sym-1414687"></a>

## GeometryCollection::Facades::FConstraintOverrideTargetFacade::Num

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionConstraintOverrideFacade.h, строка 91 · function

```
int32 GeometryCollection::Facades::FConstraintOverrideTargetFacade::Num() const
```

Возвращает результат TargetIndexAttribute.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–91

```
91 Возвращает TargetIndexAttribute.Num()
```

<a id="sym-1414688"></a>

## GeometryCollection::Facades::FCollectionCurveGeometryFacade::FCollectionCurveGeometryFacade

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionCurveFacade.h, строка 29 · prototype

```
GeometryCollection::Facades::FCollectionCurveGeometryFacade::FCollectionCurveGeometryFacade(FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399690)

<a id="sym-1414689"></a>

## GeometryCollection::Facades::FCollectionCurveGeometryFacade::FCollectionCurveGeometryFacade

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionCurveFacade.h, строка 30 · prototype

```
GeometryCollection::Facades::FCollectionCurveGeometryFacade::FCollectionCurveGeometryFacade(const FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399691)

<a id="sym-1414690"></a>

## GeometryCollection::Facades::FCollectionCurveGeometryFacade::DefineSchema

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionCurveFacade.h, строка 33 · prototype

```
void GeometryCollection::Facades::FCollectionCurveGeometryFacade::DefineSchema()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399693)

Комментарий исходника

```
Create the facade attributes.
```

<a id="sym-1414691"></a>

## GeometryCollection::Facades::FCollectionCurveGeometryFacade::IsConst

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionCurveFacade.h, строка 36 · function

```
bool GeometryCollection::Facades::FCollectionCurveGeometryFacade::IsConst() const
```

Результат определяет оператор == для левого операнда Collection и правого операнда nullptr.

AST · строки 36–36

```
36 Возвращает Collection == nullptr
```

<a id="sym-1414692"></a>

## GeometryCollection::Facades::FCollectionCurveGeometryFacade::IsValid

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionCurveFacade.h, строка 39 · prototype

```
bool GeometryCollection::Facades::FCollectionCurveGeometryFacade::IsValid() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399692)

Комментарий исходника

```
Is the Facade defined on the collection?
```

<a id="sym-1414693"></a>

## GeometryCollection::Facades::FCollectionCurveGeometryFacade::GetNumCurves

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionCurveFacade.h, строка 42 · function

```
int32 GeometryCollection::Facades::FCollectionCurveGeometryFacade::GetNumCurves() const
```

Возвращает результат CurvePointOffsets.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает CurvePointOffsets.Num()
```

<a id="sym-1414694"></a>

## GeometryCollection::Facades::FCollectionCurveGeometryFacade::GetNumGeometry

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionCurveFacade.h, строка 45 · function

```
int32 GeometryCollection::Facades::FCollectionCurveGeometryFacade::GetNumGeometry() const
```

Возвращает результат GeometryCurveOffsets.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает GeometryCurveOffsets.Num()
```

<a id="sym-1414695"></a>

## GeometryCollection::Facades::FCollectionCurveGeometryFacade::GetNumPoints

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionCurveFacade.h, строка 48 · function

```
int32 GeometryCollection::Facades::FCollectionCurveGeometryFacade::GetNumPoints() const
```

Возвращает результат PointRestPositions.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает PointRestPositions.Num()
```

<a id="sym-1414696"></a>

## GeometryCollection::Facades::FCollectionCurveGeometryFacade::GetPointRestPositions

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionCurveFacade.h, строка 51 · function

```
const TArray<FVector3f> & GeometryCollection::Facades::FCollectionCurveGeometryFacade::GetPointRestPositions() const
```

Границы Ctags · строки 51–51

```
51 Возвращает PointRestPositions.Get().GetConstArray()
```

<a id="sym-1414697"></a>

## GeometryCollection::Facades::FCollectionCurveGeometryFacade::GetPointRestOrientations

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionCurveFacade.h, строка 54 · function

```
const TArray<FQuat4f> & GeometryCollection::Facades::FCollectionCurveGeometryFacade::GetPointRestOrientations() const
```

Границы Ctags · строки 54–54

```
54 Возвращает PointRestOrientations.Get().GetConstArray()
```

<a id="sym-1414698"></a>

## GeometryCollection::Facades::FCollectionCurveGeometryFacade::GetCurvePointOffsets

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionCurveFacade.h, строка 57 · function

```
const TArray<int32> & GeometryCollection::Facades::FCollectionCurveGeometryFacade::GetCurvePointOffsets() const
```

Границы Ctags · строки 57–57

```
57 Возвращает CurvePointOffsets.Get().GetConstArray()
```

<a id="sym-1414699"></a>

## GeometryCollection::Facades::FCollectionCurveGeometryFacade::GetGeometryCurveOffsets

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionCurveFacade.h, строка 60 · function

```
const TArray<int32> & GeometryCollection::Facades::FCollectionCurveGeometryFacade::GetGeometryCurveOffsets() const
```

Границы Ctags · строки 60–60

```
60 Возвращает GeometryCurveOffsets.Get().GetConstArray()
```

<a id="sym-1414700"></a>

## GeometryCollection::Facades::FCollectionCurveGeometryFacade::GetPointCurveIndices

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionCurveFacade.h, строка 63 · function

```
const TArray<int32> & GeometryCollection::Facades::FCollectionCurveGeometryFacade::GetPointCurveIndices() const
```

Границы Ctags · строки 63–63

```
63 Возвращает PointCurveIndices.Get().GetConstArray()
```

<a id="sym-1414701"></a>

## GeometryCollection::Facades::FCollectionCurveGeometryFacade::GetCurveGeometryIndices

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionCurveFacade.h, строка 66 · function

```
const TArray<int32> & GeometryCollection::Facades::FCollectionCurveGeometryFacade::GetCurveGeometryIndices() const
```

Границы Ctags · строки 66–66

```
66 Возвращает CurveGeometryIndices.Get().GetConstArray()
```

<a id="sym-1414702"></a>

## GeometryCollection::Facades::FCollectionCurveGeometryFacade::GetGeometryGroupNames

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionCurveFacade.h, строка 69 · function

```
const TArray<FString> & GeometryCollection::Facades::FCollectionCurveGeometryFacade::GetGeometryGroupNames() const
```

Границы Ctags · строки 69–69

```
69 Возвращает GeometryGroupNames.Get().GetConstArray()
```

<a id="sym-1414703"></a>

## GeometryCollection::Facades::FCollectionCurveGeometryFacade::GetGeometryCurveThickness

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionCurveFacade.h, строка 72 · function

```
const TArray<float> & GeometryCollection::Facades::FCollectionCurveGeometryFacade::GetGeometryCurveThickness() const
```

Границы Ctags · строки 72–72

```
72 Возвращает GeometryCurveThickness.Get().GetConstArray()
```

<a id="sym-1414704"></a>

## GeometryCollection::Facades::FCollectionCurveGeometryFacade::GetCurveSourceIndices

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionCurveFacade.h, строка 75 · function

```
const TArray<int32> & GeometryCollection::Facades::FCollectionCurveGeometryFacade::GetCurveSourceIndices() const
```

Границы Ctags · строки 75–75

```
75 Возвращает CurveSourceIndices.Get().GetConstArray()
```

<a id="sym-1414705"></a>

## GeometryCollection::Facades::FCollectionCurveGeometryFacade::SetPointRestPositions

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionCurveFacade.h, строка 78 · function

```
void GeometryCollection::Facades::FCollectionCurveGeometryFacade::SetPointRestPositions(const TArray<FVector3f> & InPointRestPositions)
```

AST · строки 78–78

```
78 Записывает в PointRestPositions.Modify() значение InPointRestPositions
78 Вызывает UpdatePointRestOrientations()
```

<a id="sym-1414706"></a>

## GeometryCollection::Facades::FCollectionCurveGeometryFacade::SetGeometryGroupNames

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionCurveFacade.h, строка 81 · function

```
void GeometryCollection::Facades::FCollectionCurveGeometryFacade::SetGeometryGroupNames(const TArray<FString> & InGeometryGroupNames)
```

AST · строки 81–81

```
81 Записывает в GeometryGroupNames.Modify() значение InGeometryGroupNames
```

<a id="sym-1414707"></a>

## GeometryCollection::Facades::FCollectionCurveGeometryFacade::SetGeometryCurveThickness

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionCurveFacade.h, строка 84 · function

```
void GeometryCollection::Facades::FCollectionCurveGeometryFacade::SetGeometryCurveThickness(const TArray<float> & InGeometryCurveThickness)
```

AST · строки 84–84

```
84 Записывает в GeometryCurveThickness.Modify() значение InGeometryCurveThickness
```

<a id="sym-1414708"></a>

## GeometryCollection::Facades::FCollectionCurveGeometryFacade::SetCurvePointOffsets

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionCurveFacade.h, строка 87 · function

```
void GeometryCollection::Facades::FCollectionCurveGeometryFacade::SetCurvePointOffsets(const TArray<int32> & InCurvePointOffsets)
```

AST · строки 87–87

```
87 Записывает в CurvePointOffsets.Modify() значение InCurvePointOffsets
87 Вызывает UpdatePointCurveIndices()
```

<a id="sym-1414709"></a>

## GeometryCollection::Facades::FCollectionCurveGeometryFacade::SetGeometryCurveOffsets

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionCurveFacade.h, строка 90 · function

```
void GeometryCollection::Facades::FCollectionCurveGeometryFacade::SetGeometryCurveOffsets(const TArray<int32> & InGeometryCurveOffsets)
```

AST · строки 90–90

```
90 Записывает в GeometryCurveOffsets.Modify() значение InGeometryCurveOffsets
90 Вызывает UpdateCurveGeometryIndices()
```

<a id="sym-1414710"></a>

## GeometryCollection::Facades::FCollectionCurveGeometryFacade::SetCurveSourceIndices

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionCurveFacade.h, строка 93 · function

```
void GeometryCollection::Facades::FCollectionCurveGeometryFacade::SetCurveSourceIndices(const TArray<int32> & InCurveSourceIndices)
```

AST · строки 93–93

```
93 Записывает в CurveSourceIndices.Modify() значение InCurveSourceIndices
```

<a id="sym-1414711"></a>

## GeometryCollection::Facades::FCollectionCurveGeometryFacade::InitCurvesCollection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionCurveFacade.h, строка 96 · prototype

```
void GeometryCollection::Facades::FCollectionCurveGeometryFacade::InitCurvesCollection(const TArray<FVector3f> & InPointRestPositions,const TArray<int32> & InCurvePointOffsets,const TArray<int32> & InGeometryCurveOffsets,const TArray<FString> & InGeometryGroupNames,const TArray<float> & InGeometryCurveThickness,const TArray<int32> & InCurveSourceIndices)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399694)

Комментарий исходника

```
Initialize the whole curve collection
```

<a id="sym-1414712"></a>

## GeometryCollection::Facades::FCollectionCurveGeometryFacade::GetManagedArrayCollection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionCurveFacade.h, строка 100 · function

```
const FManagedArrayCollection & GeometryCollection::Facades::FCollectionCurveGeometryFacade::GetManagedArrayCollection() const
```

Границы Ctags · строки 100–100

```
100 Возвращает ConstCollection
```

<a id="sym-1414713"></a>

## GeometryCollection::Facades::FCollectionCurveGeometryFacade::GetCurvePointPositions

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionCurveFacade.h, строка 103 · prototype

```
void GeometryCollection::Facades::FCollectionCurveGeometryFacade::GetCurvePointPositions(const int32 CurveIndex,TArray<FVector3f> & OutPoints) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399699)

Комментарий исходника

```
Get the point positions of a specific curve
```

<a id="sym-1414714"></a>

## GeometryCollection::Facades::FCollectionCurveGeometryFacade::GetCurveResampledPositions

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionCurveFacade.h, строка 109 · prototype

```
void GeometryCollection::Facades::FCollectionCurveGeometryFacade::GetCurveResampledPositions(const int32 CurveIndex,int32 NumSamples,TArray<FVector3f> & OutPoints) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399700)

Комментарий исходника

```
Get the resampled positions of a specific curve 
the curve will be sampled at regular interval along the curve, to match the NumSamples parameters
```

<a id="sym-1414715"></a>

## GeometryCollection::Facades::FCollectionCurveGeometryFacade::BuildGeometryCollection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionCurveFacade.h, строка 114 · prototype

```
void GeometryCollection::Facades::FCollectionCurveGeometryFacade::BuildGeometryCollection()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399695)

Комментарий исходника

```
Build geometry collection from the curves one
```

<a id="sym-1414716"></a>

## GeometryCollection::Facades::FCollectionCurveGeometryFacade::UpdatePointRestOrientations

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionCurveFacade.h, строка 117 · prototype

```
void GeometryCollection::Facades::FCollectionCurveGeometryFacade::UpdatePointRestOrientations()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399698)

Комментарий исходника

```
Update the point rest orientations with parallel transport
```

<a id="sym-1414717"></a>

## GeometryCollection::Facades::FCollectionCurveGeometryFacade::UpdatePointCurveIndices

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionCurveFacade.h, строка 120 · prototype

```
void GeometryCollection::Facades::FCollectionCurveGeometryFacade::UpdatePointCurveIndices()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399697)

Комментарий исходника

```
Update the point curve indices from the offsets
```

<a id="sym-1414718"></a>

## GeometryCollection::Facades::FCollectionCurveGeometryFacade::UpdateCurveGeometryIndices

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionCurveFacade.h, строка 123 · prototype

```
void GeometryCollection::Facades::FCollectionCurveGeometryFacade::UpdateCurveGeometryIndices()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399696)

Комментарий исходника

```
Update the curve object indices from the offsets
```

<a id="sym-1414719"></a>

## GeometryCollection::Facades::FCollectionCurveHierarchyFacade::FCollectionCurveHierarchyFacade

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionCurveFacade.h, строка 167 · prototype

```
GeometryCollection::Facades::FCollectionCurveHierarchyFacade::FCollectionCurveHierarchyFacade(FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399701)

<a id="sym-1414720"></a>

## GeometryCollection::Facades::FCollectionCurveHierarchyFacade::FCollectionCurveHierarchyFacade

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionCurveFacade.h, строка 168 · prototype

```
GeometryCollection::Facades::FCollectionCurveHierarchyFacade::FCollectionCurveHierarchyFacade(const FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399702)

<a id="sym-1414721"></a>

## GeometryCollection::Facades::FCollectionCurveHierarchyFacade::DefineSchema

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionCurveFacade.h, строка 171 · prototype

```
void GeometryCollection::Facades::FCollectionCurveHierarchyFacade::DefineSchema()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399704)

Комментарий исходника

```
Create the facade attributes.
```

<a id="sym-1414722"></a>

## GeometryCollection::Facades::FCollectionCurveHierarchyFacade::IsConst

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionCurveFacade.h, строка 174 · function

```
bool GeometryCollection::Facades::FCollectionCurveHierarchyFacade::IsConst() const
```

Результат определяет оператор == для левого операнда Collection и правого операнда nullptr.

AST · строки 174–174

```
174 Возвращает Collection == nullptr
```

<a id="sym-1414723"></a>

## GeometryCollection::Facades::FCollectionCurveHierarchyFacade::IsValid

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionCurveFacade.h, строка 177 · prototype

```
bool GeometryCollection::Facades::FCollectionCurveHierarchyFacade::IsValid() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399703)

Комментарий исходника

```
Is the Facade defined on the collection?
```

<a id="sym-1414724"></a>

## GeometryCollection::Facades::FCollectionCurveHierarchyFacade::GetNumCurves

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionCurveFacade.h, строка 180 · function

```
int32 GeometryCollection::Facades::FCollectionCurveHierarchyFacade::GetNumCurves() const
```

Возвращает результат CurveLodIndices.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–180

```
180 Возвращает CurveLodIndices.Num()
```

<a id="sym-1414725"></a>

## GeometryCollection::Facades::FCollectionCurveHierarchyFacade::GetCurveLodIndices

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionCurveFacade.h, строка 183 · function

```
const TArray<int32> & GeometryCollection::Facades::FCollectionCurveHierarchyFacade::GetCurveLodIndices() const
```

Границы Ctags · строки 183–183

```
183 Возвращает CurveLodIndices.Get().GetConstArray()
```

<a id="sym-1414726"></a>

## GeometryCollection::Facades::FCollectionCurveHierarchyFacade::GetCurveParentIndices

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionCurveFacade.h, строка 186 · function

```
const TArray<int32> & GeometryCollection::Facades::FCollectionCurveHierarchyFacade::GetCurveParentIndices() const
```

Границы Ctags · строки 186–186

```
186 Возвращает CurveParentIndices.Get().GetConstArray()
```

<a id="sym-1414727"></a>

## GeometryCollection::Facades::FCollectionCurveHierarchyFacade::SetCurveLodIndices

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionCurveFacade.h, строка 189 · function

```
void GeometryCollection::Facades::FCollectionCurveHierarchyFacade::SetCurveLodIndices(const TArray<int32> & InCurveLodIndices)
```

AST · строки 189–189

```
189 Записывает в CurveLodIndices.Modify() значение InCurveLodIndices
```

<a id="sym-1414728"></a>

## GeometryCollection::Facades::FCollectionCurveHierarchyFacade::SetCurveParentIndices

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionCurveFacade.h, строка 192 · function

```
void GeometryCollection::Facades::FCollectionCurveHierarchyFacade::SetCurveParentIndices(const TArray<int32> & InCurveParentIndices)
```

AST · строки 192–192

```
192 Записывает в CurveParentIndices.Modify() значение InCurveParentIndices
```

<a id="sym-1414729"></a>

## GeometryCollection::Facades::FCollectionCurveHierarchyFacade::GetManagedArrayCollection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionCurveFacade.h, строка 195 · function

```
const FManagedArrayCollection & GeometryCollection::Facades::FCollectionCurveHierarchyFacade::GetManagedArrayCollection() const
```

Границы Ctags · строки 195–195

```
195 Возвращает ConstCollection
```

<a id="sym-1414730"></a>

## GeometryCollection::Facades::FCollectionCurveHierarchyFacade::BuildGeometryCollection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionCurveFacade.h, строка 200 · prototype

```
void GeometryCollection::Facades::FCollectionCurveHierarchyFacade::BuildGeometryCollection()
```

Комментарий исходника

```
Build geometry collection from the curves one
```

<a id="sym-1414731"></a>

## GeometryCollection::Facades::FCollectionCurveHierarchyFacade::UpdatePointRestOrientations

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionCurveFacade.h, строка 203 · prototype

```
void GeometryCollection::Facades::FCollectionCurveHierarchyFacade::UpdatePointRestOrientations()
```

Комментарий исходника

```
Update the point rest orientations with parallel transport
```

<a id="sym-1414732"></a>

## GeometryCollection::Facades::FCollectionCurveHierarchyFacade::UpdatePointCurveIndices

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionCurveFacade.h, строка 206 · prototype

```
void GeometryCollection::Facades::FCollectionCurveHierarchyFacade::UpdatePointCurveIndices()
```

Комментарий исходника

```
Update the point curve indices from the offsets
```

<a id="sym-1414733"></a>

## GeometryCollection::Facades::FCollectionCurveHierarchyFacade::UpdateCurveGeometryIndices

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionCurveFacade.h, строка 209 · prototype

```
void GeometryCollection::Facades::FCollectionCurveHierarchyFacade::UpdateCurveGeometryIndices()
```

Комментарий исходника

```
Update the curve object indices from the offsets
```

<a id="sym-1414734"></a>

## GeometryCollection::Facades::FCollectionCurveAttributesFacade::FCollectionCurveAttributesFacade

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionCurveFacade.h, строка 231 · prototype

```
GeometryCollection::Facades::FCollectionCurveAttributesFacade::FCollectionCurveAttributesFacade(FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399705)

<a id="sym-1414735"></a>

## GeometryCollection::Facades::FCollectionCurveAttributesFacade::FCollectionCurveAttributesFacade

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionCurveFacade.h, строка 232 · prototype

```
GeometryCollection::Facades::FCollectionCurveAttributesFacade::FCollectionCurveAttributesFacade(const FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399706)

<a id="sym-1414736"></a>

## GeometryCollection::Facades::FCollectionCurveAttributesFacade::DefineSchema

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionCurveFacade.h, строка 235 · prototype

```
void GeometryCollection::Facades::FCollectionCurveAttributesFacade::DefineSchema()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399708)

Комментарий исходника

```
Create the facade attributes.
```

<a id="sym-1414737"></a>

## GeometryCollection::Facades::FCollectionCurveAttributesFacade::IsConst

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionCurveFacade.h, строка 238 · function

```
bool GeometryCollection::Facades::FCollectionCurveAttributesFacade::IsConst() const
```

Результат определяет оператор == для левого операнда Collection и правого операнда nullptr.

AST · строки 238–238

```
238 Возвращает Collection == nullptr
```

<a id="sym-1414738"></a>

## GeometryCollection::Facades::FCollectionCurveAttributesFacade::IsValid

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionCurveFacade.h, строка 241 · prototype

```
bool GeometryCollection::Facades::FCollectionCurveAttributesFacade::IsValid() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399707)

Комментарий исходника

```
Is the Facade defined on the collection?
```

<a id="sym-1414739"></a>

## GeometryCollection::Facades::FCollectionCurveAttributesFacade::GetNumCurves

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionCurveFacade.h, строка 244 · function

```
int32 GeometryCollection::Facades::FCollectionCurveAttributesFacade::GetNumCurves() const
```

Возвращает результат CurveCardGroups.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–244

```
244 Возвращает CurveCardGroups.Num()
```

<a id="sym-1414740"></a>

## GeometryCollection::Facades::FCollectionCurveAttributesFacade::GetCurveCardGroups

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionCurveFacade.h, строка 247 · function

```
const TArray<FName> & GeometryCollection::Facades::FCollectionCurveAttributesFacade::GetCurveCardGroups() const
```

Границы Ctags · строки 247–247

```
247 Возвращает CurveCardGroups.Get().GetConstArray()
```

<a id="sym-1414741"></a>

## GeometryCollection::Facades::FCollectionCurveAttributesFacade::SetCurveCardGroups

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionCurveFacade.h, строка 250 · function

```
void GeometryCollection::Facades::FCollectionCurveAttributesFacade::SetCurveCardGroups(const TArray<FName> & InCurveCardGroups)
```

AST · строки 250–250

```
250 Записывает в CurveCardGroups.Modify() значение InCurveCardGroups
```

<a id="sym-1414742"></a>

## GeometryCollection::Facades::FCollectionCurveAttributesFacade::GetManagedArrayCollection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionCurveFacade.h, строка 253 · function

```
const FManagedArrayCollection & GeometryCollection::Facades::FCollectionCurveAttributesFacade::GetManagedArrayCollection() const
```

Границы Ctags · строки 253–253

```
253 Возвращает ConstCollection
```

<a id="sym-1414743"></a>

## GeometryCollection::Facades::FCollectionExplodedVectorFacade::FCollectionExplodedVectorFacade

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionExplodedVectorFacade.h, строка 15 · prototype

```
GeometryCollection::Facades::FCollectionExplodedVectorFacade::FCollectionExplodedVectorFacade(FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399709)

<a id="sym-1414744"></a>

## GeometryCollection::Facades::FCollectionExplodedVectorFacade::FCollectionExplodedVectorFacade

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionExplodedVectorFacade.h, строка 16 · prototype

```
GeometryCollection::Facades::FCollectionExplodedVectorFacade::FCollectionExplodedVectorFacade(const FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399710)

<a id="sym-1414745"></a>

## GeometryCollection::Facades::FCollectionExplodedVectorFacade::IsValid

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionExplodedVectorFacade.h, строка 22 · prototype

```
bool GeometryCollection::Facades::FCollectionExplodedVectorFacade::IsValid() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399711)

Комментарий исходника

```
returns true if all the necessary attributes are present
if not then the API can be used to create
```

<a id="sym-1414746"></a>

## GeometryCollection::Facades::FCollectionExplodedVectorFacade::DefineSchema

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionExplodedVectorFacade.h, строка 27 · prototype

```
void GeometryCollection::Facades::FCollectionExplodedVectorFacade::DefineSchema()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399712)

Комментарий исходника

```
Add the necessary attributes if they are missing
```

<a id="sym-1414747"></a>

## GeometryCollection::Facades::FCollectionExplodedVectorFacade::UpdateGlobalMatricesWithExplodedVectors

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionExplodedVectorFacade.h, строка 32 · prototype

```
void GeometryCollection::Facades::FCollectionExplodedVectorFacade::UpdateGlobalMatricesWithExplodedVectors(TArray<FMatrix> & InOutGlobalMatrices) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399713)

Комментарий исходника

```
Adds exploded vector to global matrices translation
```

<a id="sym-1414748"></a>

## GeometryCollection::Facades::FCollectionExplodedVectorFacade::UpdateGlobalMatricesWithExplodedVectors

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionExplodedVectorFacade.h, строка 33 · prototype

```
void GeometryCollection::Facades::FCollectionExplodedVectorFacade::UpdateGlobalMatricesWithExplodedVectors(TArray<FTransform> & InOutGlobalTransforms) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399714)

<a id="sym-1414749"></a>

## Chaos::Facades::FCollectionHierarchyFacade::FCollectionHierarchyFacade

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionHierarchyFacade.h, строка 23 · prototype

```
Chaos::Facades::FCollectionHierarchyFacade::FCollectionHierarchyFacade(FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399715)

<a id="sym-1414750"></a>

## Chaos::Facades::FCollectionHierarchyFacade::FCollectionHierarchyFacade

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionHierarchyFacade.h, строка 24 · prototype

```
Chaos::Facades::FCollectionHierarchyFacade::FCollectionHierarchyFacade(const FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399716)

<a id="sym-1414751"></a>

## Chaos::Facades::FCollectionHierarchyFacade::DefineSchema

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionHierarchyFacade.h, строка 27 · function

```
void Chaos::Facades::FCollectionHierarchyFacade::DefineSchema()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-1414752"></a>

## Chaos::Facades::FCollectionHierarchyFacade::IsValid

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionHierarchyFacade.h, строка 30 · prototype

```
bool Chaos::Facades::FCollectionHierarchyFacade::IsValid() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399717)

Комментарий исходника

```
Valid if parent and children arrays are available
```

<a id="sym-1414753"></a>

## Chaos::Facades::FCollectionHierarchyFacade::IsConst

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionHierarchyFacade.h, строка 33 · function

```
bool Chaos::Facades::FCollectionHierarchyFacade::IsConst() const
```

Возвращает результат ParentAttribute.IsConst без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает ParentAttribute.IsConst()
```

<a id="sym-1414754"></a>

## Chaos::Facades::FCollectionHierarchyFacade::HasLevelAttribute

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionHierarchyFacade.h, строка 36 · prototype

```
bool Chaos::Facades::FCollectionHierarchyFacade::HasLevelAttribute() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399718)

Комментарий исходника

```
whether the level attribute is available
```

<a id="sym-1414755"></a>

## Chaos::Facades::FCollectionHierarchyFacade::IsLevelAttributePersistent

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionHierarchyFacade.h, строка 39 · prototype

```
bool Chaos::Facades::FCollectionHierarchyFacade::IsLevelAttributePersistent() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399719)

Комментарий исходника

```
whether the level attribute is persistent
```

<a id="sym-1414756"></a>

## Chaos::Facades::FCollectionHierarchyFacade::GetRootIndex

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionHierarchyFacade.h, строка 42 · prototype

```
int32 Chaos::Facades::FCollectionHierarchyFacade::GetRootIndex() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399720)

Комментарий исходника

```
Get the root index
```

<a id="sym-1414757"></a>

## Chaos::Facades::FCollectionHierarchyFacade::GetRootIndices

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionHierarchyFacade.h, строка 45 · prototype

```
TArray<int32> Chaos::Facades::FCollectionHierarchyFacade::GetRootIndices() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399721)

Комментарий исходника

```
Get the root indicies
```

<a id="sym-1414758"></a>

## Chaos::Facades::FCollectionHierarchyFacade::GetChildrenAsArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionHierarchyFacade.h, строка 48 · prototype

```
TArray<int32> Chaos::Facades::FCollectionHierarchyFacade::GetChildrenAsArray(int32 TransformIndex) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399722)

Комментарий исходника

```
Get direct children from a specific transform index. Assumes parent attribute is valid.
```

<a id="sym-1414759"></a>

## Chaos::Facades::FCollectionHierarchyFacade::FindChildren

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionHierarchyFacade.h, строка 51 · prototype

```
const TSet<int32> * Chaos::Facades::FCollectionHierarchyFacade::FindChildren(int32 TransformIndex) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399723)

Комментарий исходника

```
Get set of children from a transform index, or nullptr if not available
```

<a id="sym-1414760"></a>

## Chaos::Facades::FCollectionHierarchyFacade::GetParent

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionHierarchyFacade.h, строка 54 · prototype

```
int32 Chaos::Facades::FCollectionHierarchyFacade::GetParent(int32 TransformIndex) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399724)

Комментарий исходника

```
Get parent of a specific transform index
```

<a id="sym-1414761"></a>

## Chaos::Facades::FCollectionHierarchyFacade::EnumerateChildTransforms

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionHierarchyFacade.h, строка 59 · prototype

```
void Chaos::Facades::FCollectionHierarchyFacade::EnumerateChildTransforms(int32 TransformIndex,TFunctionRef<bool (int32)> ShouldProcess,TFunctionRef<void (int32)> ProcessTransformFunc) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399725)

Комментарий исходника

```
Enumerate transforms at or under TransformIndex where ShouldProcess returns true, stopping recursion and calling ProcessTransformFunc on such transforms.
```

<a id="sym-1414762"></a>

## Chaos::Facades::FCollectionHierarchyFacade::GetInitialLevel

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionHierarchyFacade.h, строка 65 · prototype

```
int32 Chaos::Facades::FCollectionHierarchyFacade::GetInitialLevel(int32 TransformIndex) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399726)

Комментарий исходника

```
Get initial level of a specific transform index 
If the attribute is missing return INDEX_NONE
```

<a id="sym-1414763"></a>

## Chaos::Facades::FCollectionHierarchyFacade::GenerateLevelAttribute

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionHierarchyFacade.h, строка 71 · prototype

```
void Chaos::Facades::FCollectionHierarchyFacade::GenerateLevelAttribute()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399727)

Комментарий исходника

```
Update level attribute for all elements (and create it if it is missing ) 
@Param PersistencePolicy whether to make the attribute persistent or keep the existing state
```

<a id="sym-1414764"></a>

## Chaos::Facades::FCollectionHierarchyFacade::GetTransformArrayInDepthFirstOrder

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionHierarchyFacade.h, строка 76 · prototype

```
TArray<int32> Chaos::Facades::FCollectionHierarchyFacade::GetTransformArrayInDepthFirstOrder() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399729)

Комментарий исходника

```
Get transform indices in a depth first order
```

<a id="sym-1414765"></a>

## Chaos::Facades::FCollectionHierarchyFacade::ComputeTransformIndicesInDepthFirstOrder

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionHierarchyFacade.h, строка 81 · prototype

```
TArray<int32> Chaos::Facades::FCollectionHierarchyFacade::ComputeTransformIndicesInDepthFirstOrder() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399730)

Комментарий исходника

```
compute transform indices in a depth first order
```

<a id="sym-1414766"></a>

## Chaos::Facades::FCollectionHierarchyFacade::ComputeTransformIndicesInBreadthFirstOrder

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionHierarchyFacade.h, строка 86 · prototype

```
TArray<int32> Chaos::Facades::FCollectionHierarchyFacade::ComputeTransformIndicesInBreadthFirstOrder() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399732)

Комментарий исходника

```
compute transform indices in a breadth first order ( root to leaves )
```

<a id="sym-1414767"></a>

## Chaos::Facades::FCollectionHierarchyFacade::GenerateBreadthFirstOrderIndicesAttribute

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionHierarchyFacade.h, строка 91 · prototype

```
void Chaos::Facades::FCollectionHierarchyFacade::GenerateBreadthFirstOrderIndicesAttribute()
```

Комментарий исходника

```
generate a non serialize array that stores the indices of the transforms in a breath first order
```

<a id="sym-1414768"></a>

## Chaos::Facades::FCollectionHierarchyFacade::GetBreadthFirstOrderIndicesFromAttribute

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionHierarchyFacade.h, строка 97 · prototype

```
const TArray<int32> & Chaos::Facades::FCollectionHierarchyFacade::GetBreadthFirstOrderIndicesFromAttribute() const
```

Комментарий исходника

```
get the breadth first ordered transform indices from the stored attribute if any
may return empty array if the attribute does not exists
```

<a id="sym-1414769"></a>

## Chaos::Facades::FCollectionHierarchyFacade::ComputeLevelAttributeMax

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionHierarchyFacade.h, строка 99 · prototype

```
int32 Chaos::Facades::FCollectionHierarchyFacade::ComputeLevelAttributeMax() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399733)

<a id="sym-1414770"></a>

## Chaos::Facades::FCollectionHierarchyFacade::GetRootIndices

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionHierarchyFacade.h, строка 103 · prototype

```
TArray<int32> Chaos::Facades::FCollectionHierarchyFacade::GetRootIndices(const TManagedArrayAccessor<int32> & ParentAttribute)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399728)

Комментарий исходника

```
Get the root indicies
```

<a id="sym-1414771"></a>

## GeometryCollection::Facades::FCollectionInstancedMeshFacade::FCollectionInstancedMeshFacade

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionInstancedMeshFacade.h, строка 17 · prototype

```
GeometryCollection::Facades::FCollectionInstancedMeshFacade::FCollectionInstancedMeshFacade(FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399734)

<a id="sym-1414772"></a>

## GeometryCollection::Facades::FCollectionInstancedMeshFacade::FCollectionInstancedMeshFacade

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionInstancedMeshFacade.h, строка 18 · prototype

```
GeometryCollection::Facades::FCollectionInstancedMeshFacade::FCollectionInstancedMeshFacade(const FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399735)

<a id="sym-1414773"></a>

## GeometryCollection::Facades::FCollectionInstancedMeshFacade::DefineSchema

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionInstancedMeshFacade.h, строка 21 · prototype

```
void GeometryCollection::Facades::FCollectionInstancedMeshFacade::DefineSchema()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399736)

Комментарий исходника

```
Create the facade attributes.
```

<a id="sym-1414774"></a>

## GeometryCollection::Facades::FCollectionInstancedMeshFacade::IsValid

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionInstancedMeshFacade.h, строка 24 · prototype

```
bool GeometryCollection::Facades::FCollectionInstancedMeshFacade::IsValid() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399737)

Комментарий исходника

```
Valid if parent and children arrays are available
```

<a id="sym-1414775"></a>

## GeometryCollection::Facades::FCollectionInstancedMeshFacade::IsConst

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionInstancedMeshFacade.h, строка 27 · prototype

```
bool GeometryCollection::Facades::FCollectionInstancedMeshFacade::IsConst() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399738)

Комментарий исходника

```
Is the facade defined constant.
```

<a id="sym-1414776"></a>

## GeometryCollection::Facades::FCollectionInstancedMeshFacade::GetNumIndices

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionInstancedMeshFacade.h, строка 30 · prototype

```
int32 GeometryCollection::Facades::FCollectionInstancedMeshFacade::GetNumIndices() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399739)

Комментарий исходника

```
get the total number of indices
```

<a id="sym-1414777"></a>

## GeometryCollection::Facades::FCollectionInstancedMeshFacade::GetIndex

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionInstancedMeshFacade.h, строка 33 · prototype

```
int32 GeometryCollection::Facades::FCollectionInstancedMeshFacade::GetIndex(int32 TransformIndex) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399740)

Комментарий исходника

```
get the instance mesh index for specific transform index
```

<a id="sym-1414778"></a>

## GeometryCollection::Facades::FCollectionInstancedMeshFacade::SetIndex

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionInstancedMeshFacade.h, строка 36 · prototype

```
void GeometryCollection::Facades::FCollectionInstancedMeshFacade::SetIndex(int32 TransformIndex,int32 InstanceMeshIndex)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399741)

Комментарий исходника

```
set the instance mesh index for specific transform index
```

<a id="sym-1414779"></a>

## GeometryCollection::Facades::FKinematicBindingFacade::FKinematicBindingFacade

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionKinematicBindingFacade.h, строка 26 · prototype

```
GeometryCollection::Facades::FKinematicBindingFacade::FKinematicBindingFacade(FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399742)

<a id="sym-1414780"></a>

## GeometryCollection::Facades::FKinematicBindingFacade::FKinematicBindingFacade

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionKinematicBindingFacade.h, строка 27 · prototype

```
GeometryCollection::Facades::FKinematicBindingFacade::FKinematicBindingFacade(const FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399743)

<a id="sym-1414781"></a>

## GeometryCollection::Facades::FKinematicBindingFacade::DefineSchema

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionKinematicBindingFacade.h, строка 30 · prototype

```
void GeometryCollection::Facades::FKinematicBindingFacade::DefineSchema()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399745)

Комментарий исходника

```
Create the facade attributes.
```

<a id="sym-1414782"></a>

## GeometryCollection::Facades::FKinematicBindingFacade::IsConst

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionKinematicBindingFacade.h, строка 33 · function

```
bool GeometryCollection::Facades::FKinematicBindingFacade::IsConst() const
```

Результат определяет оператор == для левого операнда Collection и правого операнда nullptr.

AST · строки 33–33

```
33 Возвращает Collection==nullptr
```

<a id="sym-1414783"></a>

## GeometryCollection::Facades::FKinematicBindingFacade::IsValid

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionKinematicBindingFacade.h, строка 36 · prototype

```
bool GeometryCollection::Facades::FKinematicBindingFacade::IsValid() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399744)

Комментарий исходника

```
Is the Facade defined on the collection?
```

<a id="sym-1414784"></a>

## GeometryCollection::Facades::FKinematicBindingFacade::SetBoneBindings

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionKinematicBindingFacade.h, строка 41 · prototype

```
FBindingKey GeometryCollection::Facades::FKinematicBindingFacade::SetBoneBindings(const int32 BoneIndex,const TArray<int32> & Vertices,const TArray<float> & Weights)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399746)

Комментарий исходника

```

Skeletal Mesh Bone Bindings
```

<a id="sym-1414785"></a>

## GeometryCollection::Facades::FKinematicBindingFacade::GetBoneBindings

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionKinematicBindingFacade.h, строка 42 · prototype

```
void GeometryCollection::Facades::FKinematicBindingFacade::GetBoneBindings(const FBindingKey & Key,int32 & OutBoneIndex,TArray<int32> & OutBoneVerts,TArray<float> & OutBoneWeights) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1414786"></a>

## GeometryCollection::Facades::FKinematicBindingFacade::AddKinematicBinding

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionKinematicBindingFacade.h, строка 44 · prototype

```
int32 GeometryCollection::Facades::FKinematicBindingFacade::AddKinematicBinding(const FBindingKey & Key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1414787"></a>

## GeometryCollection::Facades::FKinematicBindingFacade::NumKinematicBindings

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionKinematicBindingFacade.h, строка 45 · function

```
int32 GeometryCollection::Facades::FKinematicBindingFacade::NumKinematicBindings() const
```

Возвращает результат KinemaitcBoneBindingAttribute.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает KinemaitcBoneBindingAttribute.Num()
```

<a id="sym-1414788"></a>

## GeometryCollection::Facades::FKinematicBindingFacade::GetKinematicBindingKey

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionKinematicBindingFacade.h, строка 46 · prototype

```
FBindingKey GeometryCollection::Facades::FKinematicBindingFacade::GetKinematicBindingKey(int Index) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399749)

<a id="sym-1414789"></a>

## GeometryCollection::Facades::FCollectionMeshFacade::FCollectionMeshFacade

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionMeshFacade.h, строка 16 · prototype

```
GeometryCollection::Facades::FCollectionMeshFacade::FCollectionMeshFacade(FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399750)

<a id="sym-1414790"></a>

## GeometryCollection::Facades::FCollectionMeshFacade::FCollectionMeshFacade

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionMeshFacade.h, строка 17 · prototype

```
GeometryCollection::Facades::FCollectionMeshFacade::FCollectionMeshFacade(const FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399751)

<a id="sym-1414791"></a>

## GeometryCollection::Facades::FCollectionMeshFacade::IsValid

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionMeshFacade.h, строка 23 · prototype

```
bool GeometryCollection::Facades::FCollectionMeshFacade::IsValid() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399752)

Комментарий исходника

```
returns true if all the necessary attributes are present
if not then the API can be used to create
```

<a id="sym-1414792"></a>

## GeometryCollection::Facades::FCollectionMeshFacade::DefineSchema

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionMeshFacade.h, строка 28 · prototype

```
void GeometryCollection::Facades::FCollectionMeshFacade::DefineSchema()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399753)

Комментарий исходника

```
Add the necessary attributes if they are missing
```

<a id="sym-1414793"></a>

## GeometryCollection::Facades::FCollectionMeshFacade::GetVertexIndices

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionMeshFacade.h, строка 33 · prototype

```
const TArray<int32> GeometryCollection::Facades::FCollectionMeshFacade::GetVertexIndices(int32 BoneIdx) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399754)

Комментарий исходника

```
Returns the vertex indicies for the bone
```

<a id="sym-1414794"></a>

## GeometryCollection::Facades::FCollectionMeshFacade::GetVertexPositions

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionMeshFacade.h, строка 38 · prototype

```
const TArrayView<const FVector3f> GeometryCollection::Facades::FCollectionMeshFacade::GetVertexPositions(int32 BoneIdx) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399755)

Комментарий исходника

```
Returns the vertex positions for the bone in bone space
```

<a id="sym-1414795"></a>

## GeometryCollection::Facades::FCollectionMeshFacade::GetVerticesInCollectionSpace

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionMeshFacade.h, строка 43 · prototype

```
void GeometryCollection::Facades::FCollectionMeshFacade::GetVerticesInCollectionSpace(TArray<FVector3f> & OutPositions) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399756)

Комментарий исходника

```
Returns the vertex positions in collection space
```

<a id="sym-1414796"></a>

## GeometryCollection::Facades::FCollectionMeshFacade::GetTriangles

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionMeshFacade.h, строка 48 · prototype

```
const TArrayView<const FIntVector> GeometryCollection::Facades::FCollectionMeshFacade::GetTriangles(int32 BoneIdx) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399757)

Комментарий исходника

```
Returns the triangles for the bone
```

<a id="sym-1414797"></a>

## GeometryCollection::Facades::FCollectionMeshFacade::GetFaceIndices

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionMeshFacade.h, строка 53 · prototype

```
const TArray<int32> GeometryCollection::Facades::FCollectionMeshFacade::GetFaceIndices(int32 BoneIdx) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399758)

Комментарий исходника

```
Returns the face indices for the bone
```

<a id="sym-1414798"></a>

## GeometryCollection::Facades::FCollectionMeshFacade::BakeTransform

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionMeshFacade.h, строка 63 · prototype

```
void GeometryCollection::Facades::FCollectionMeshFacade::BakeTransform(int32 TransformIdx,const FTransform & InTransform)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399759)

Комментарий исходника

```
Bakes the transforms into the vertex positions and sets the bone transforms to identity
```

<a id="sym-1414799"></a>

## GeometryCollection::Facades::FCollectionMeshFacade::GetGeometryGroupIndexArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionMeshFacade.h, строка 65 · prototype

```
const TArray<int32> GeometryCollection::Facades::FCollectionMeshFacade::GetGeometryGroupIndexArray() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399760)

<a id="sym-1414800"></a>

## GeometryCollection::Facades::FMuscleActivationFacade::FMuscleActivationFacade

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionMuscleActivationFacade.h, строка 53 · prototype

```
GeometryCollection::Facades::FMuscleActivationFacade::FMuscleActivationFacade(FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399762)

<a id="sym-1414801"></a>

## GeometryCollection::Facades::FMuscleActivationFacade::FMuscleActivationFacade

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionMuscleActivationFacade.h, строка 54 · prototype

```
GeometryCollection::Facades::FMuscleActivationFacade::FMuscleActivationFacade(const FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399763)

<a id="sym-1414802"></a>

## GeometryCollection::Facades::FMuscleActivationFacade::DefineSchema

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionMuscleActivationFacade.h, строка 57 · prototype

```
void GeometryCollection::Facades::FMuscleActivationFacade::DefineSchema()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399765)

Комментарий исходника

```
Create the facade attributes.
```

<a id="sym-1414803"></a>

## GeometryCollection::Facades::FMuscleActivationFacade::IsConst

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionMuscleActivationFacade.h, строка 60 · function

```
bool GeometryCollection::Facades::FMuscleActivationFacade::IsConst() const
```

Результат определяет оператор == для левого операнда Collection и правого операнда nullptr.

AST · строки 60–60

```
60 Возвращает Collection == nullptr
```

<a id="sym-1414804"></a>

## GeometryCollection::Facades::FMuscleActivationFacade::IsValid

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionMuscleActivationFacade.h, строка 63 · prototype

```
bool GeometryCollection::Facades::FMuscleActivationFacade::IsValid() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399764)

Комментарий исходника

```
Is the Facade defined on the collection?
```

<a id="sym-1414805"></a>

## GeometryCollection::Facades::FMuscleActivationFacade::AddMuscleActivationData

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionMuscleActivationFacade.h, строка 68 · prototype

```
int32 GeometryCollection::Facades::FMuscleActivationFacade::AddMuscleActivationData(const FMuscleActivationData & InputData)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399766)

Комментарий исходника

```

Skeletal Mesh Bone Bindings
```

<a id="sym-1414806"></a>

## GeometryCollection::Facades::FMuscleActivationFacade::UpdateMuscleActivationData

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionMuscleActivationFacade.h, строка 69 · prototype

```
bool GeometryCollection::Facades::FMuscleActivationFacade::UpdateMuscleActivationData(const int32 DataIndex,const FMuscleActivationData & InputData)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399767)

<a id="sym-1414807"></a>

## GeometryCollection::Facades::FMuscleActivationFacade::GetMuscleActivationData

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionMuscleActivationFacade.h, строка 70 · prototype

```
FMuscleActivationData GeometryCollection::Facades::FMuscleActivationFacade::GetMuscleActivationData(const int32 DataIndex) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399768)

<a id="sym-1414808"></a>

## GeometryCollection::Facades::FMuscleActivationFacade::IsValidGeometryIndex

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionMuscleActivationFacade.h, строка 71 · function

```
bool GeometryCollection::Facades::FMuscleActivationFacade::IsValidGeometryIndex(const int32 Index) const
```

AST · строки 71–71

```
71 Возвращает 0 <= Index && Index < ConstCollection.NumElements(FGeometryCollection::GeometryGroup)
```

<a id="sym-1414809"></a>

## GeometryCollection::Facades::FMuscleActivationFacade::IsValidElementIndex

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionMuscleActivationFacade.h, строка 72 · function

```
bool GeometryCollection::Facades::FMuscleActivationFacade::IsValidElementIndex(const int32 Index) const
```

AST · строки 72–72

```
72 Возвращает 0 <= Index && Index < ConstCollection.NumElements("Tetrahedral")
```

<a id="sym-1414810"></a>

## GeometryCollection::Facades::FMuscleActivationFacade::NumMuscles

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionMuscleActivationFacade.h, строка 73 · function

```
int32 GeometryCollection::Facades::FMuscleActivationFacade::NumMuscles() const
```

Возвращает результат MuscleActivationElementAttribute.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает MuscleActivationElementAttribute.Num()
```

<a id="sym-1414811"></a>

## GeometryCollection::Facades::FMuscleActivationFacade::IsValidMuscleIndex

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionMuscleActivationFacade.h, строка 74 · function

```
bool GeometryCollection::Facades::FMuscleActivationFacade::IsValidMuscleIndex(const int32 Index) const
```

AST · строки 74–74

```
74 Возвращает 0 <= Index && Index < NumMuscles()
```

<a id="sym-1414812"></a>

## GeometryCollection::Facades::FMuscleActivationFacade::MuscleVertexOffset

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionMuscleActivationFacade.h, строка 75 · prototype

```
int32 GeometryCollection::Facades::FMuscleActivationFacade::MuscleVertexOffset(const int32 MuscleIndex) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399769)

<a id="sym-1414813"></a>

## GeometryCollection::Facades::FMuscleActivationFacade::NumMuscleVertices

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionMuscleActivationFacade.h, строка 76 · prototype

```
int32 GeometryCollection::Facades::FMuscleActivationFacade::NumMuscleVertices(const int32 MuscleIndex) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399770)

<a id="sym-1414814"></a>

## GeometryCollection::Facades::FMuscleActivationFacade::FindMuscleName

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionMuscleActivationFacade.h, строка 77 · prototype

```
FString GeometryCollection::Facades::FMuscleActivationFacade::FindMuscleName(const int32 MuscleIndex) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399771)

<a id="sym-1414815"></a>

## GeometryCollection::Facades::FMuscleActivationFacade::FindMuscleIndexByName

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionMuscleActivationFacade.h, строка 78 · prototype

```
int32 GeometryCollection::Facades::FMuscleActivationFacade::FindMuscleIndexByName(const FString MuscleName) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399772)

<a id="sym-1414816"></a>

## GeometryCollection::Facades::FMuscleActivationFacade::FindMuscleGeometryIndex

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionMuscleActivationFacade.h, строка 79 · prototype

```
int32 GeometryCollection::Facades::FMuscleActivationFacade::FindMuscleGeometryIndex(const int32 MuscleIndex) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399773)

<a id="sym-1414817"></a>

## GeometryCollection::Facades::FMuscleActivationFacade::RemoveInvalidMuscles

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionMuscleActivationFacade.h, строка 80 · prototype

```
int32 GeometryCollection::Facades::FMuscleActivationFacade::RemoveInvalidMuscles()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399774)

<a id="sym-1414818"></a>

## GeometryCollection::Facades::FMuscleActivationFacade::SetUpMuscleActivation

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionMuscleActivationFacade.h, строка 81 · prototype

```
bool GeometryCollection::Facades::FMuscleActivationFacade::SetUpMuscleActivation(const TArray<int32> & Origin,const TArray<int32> & Insertion,float ContractionVolumeScale=1.f)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399775)

<a id="sym-1414819"></a>

## GeometryCollection::Facades::FMuscleActivationFacade::UpdateGlobalMuscleActivationParameters

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionMuscleActivationFacade.h, строка 82 · prototype

```
void GeometryCollection::Facades::FMuscleActivationFacade::UpdateGlobalMuscleActivationParameters(float InGlobalContractionVolumeScale,float InGlobalFiberLengthRatioAtMaxActivation,float InGlobalMuscleLengthRatioThresholdForMaxActivation,float InGlobalInflationVolumeScale)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399776)

<a id="sym-1414820"></a>

## GeometryCollection::Facades::FMuscleActivationFacade::UpdateMuscleActivationParameters

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionMuscleActivationFacade.h, строка 87 · prototype

```
bool GeometryCollection::Facades::FMuscleActivationFacade::UpdateMuscleActivationParameters(int32 MuscleIndex,float InContractionVolumeScale,float InFiberLengthRatioAtMaxActivation,float InMuscleLengthRatioThresholdForMaxActivation,float InInflationVolumeScale)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399777)

<a id="sym-1414821"></a>

## GeometryCollection::Facades::FMuscleActivationFacade::UpdateGlobalLengthActivationCurve

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionMuscleActivationFacade.h, строка 93 · prototype

```
void GeometryCollection::Facades::FMuscleActivationFacade::UpdateGlobalLengthActivationCurve(const Chaos::FLinearCurve & InGlobalLengthActivationCurve)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399778)

<a id="sym-1414822"></a>

## GeometryCollection::Facades::FMuscleActivationFacade::UpdateLengthActivationCurve

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionMuscleActivationFacade.h, строка 94 · prototype

```
void GeometryCollection::Facades::FMuscleActivationFacade::UpdateLengthActivationCurve(int32 MuscleIndex,const Chaos::FLinearCurve & InLengthActivationCurve)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399779)

<a id="sym-1414823"></a>

## GeometryCollection::Facades::FMuscleActivationFacade::GetLengthActivationCurve

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionMuscleActivationFacade.h, строка 95 · prototype

```
Chaos::FLinearCurve GeometryCollection::Facades::FMuscleActivationFacade::GetLengthActivationCurve(int32 MuscleIndex) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399780)

<a id="sym-1414824"></a>

## GeometryCollection::Facades::FMuscleActivationFacade::BuildStreamlines

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionMuscleActivationFacade.h, строка 96 · prototype

```
TArray<TArray<TArray<FVector3f>>> GeometryCollection::Facades::FMuscleActivationFacade::BuildStreamlines(const TArray<int32> & Origin,const TArray<int32> & Insertion,int32 NumLinesMultiplier,int32 MaxStreamlineIterations,int32 MaxPointsPerLine)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399781)

<a id="sym-1414825"></a>

## GeometryCollection::Facades::FMuscleActivationFacade::AssignCurveName

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionMuscleActivationFacade.h, строка 98 · prototype

```
int32 GeometryCollection::Facades::FMuscleActivationFacade::AssignCurveName(const FString & CurveName,const FString & MuscleName)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399783)

<a id="sym-1414826"></a>

## GeometryCollection::Facades::FMuscleActivationFacade::FindMuscleIndexByCurveName

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionMuscleActivationFacade.h, строка 99 · prototype

```
TArray<int32> GeometryCollection::Facades::FMuscleActivationFacade::FindMuscleIndexByCurveName(const FString & CurveName) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399784)

<a id="sym-1414827"></a>

## GeometryCollection::Facades::FPositionTargetsData::FPositionTargetsData

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionPositionTargetFacade.h, строка 28 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS GeometryCollection::Facades::FPositionTargetsData::FPositionTargetsData()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1414828"></a>

## GeometryCollection::Facades::FPositionTargetsData::FPositionTargetsData

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionPositionTargetFacade.h, строка 29 · prototype

```
GeometryCollection::Facades::FPositionTargetsData::FPositionTargetsData(const FPositionTargetsData &)
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1414829"></a>

## GeometryCollection::Facades::FPositionTargetsData::FPositionTargetsData

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionPositionTargetFacade.h, строка 30 · prototype

```
GeometryCollection::Facades::FPositionTargetsData::FPositionTargetsData(FPositionTargetsData &&)
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1414830"></a>

## GeometryCollection::Facades::FPositionTargetsData::operator =

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionPositionTargetFacade.h, строка 31 · prototype

```
FPositionTargetsData & GeometryCollection::Facades::FPositionTargetsData::operator =(const FPositionTargetsData &)
```

Явное объявление · строки 31–31

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1414831"></a>

## GeometryCollection::Facades::FPositionTargetsData::operator =

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionPositionTargetFacade.h, строка 32 · prototype

```
FPositionTargetsData & GeometryCollection::Facades::FPositionTargetsData::operator =(FPositionTargetsData &&)
```

Явное объявление · строки 32–32

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1414832"></a>

## GeometryCollection::Facades::FPositionTargetFacade::FPositionTargetFacade

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionPositionTargetFacade.h, строка 60 · prototype

```
GeometryCollection::Facades::FPositionTargetFacade::FPositionTargetFacade(FManagedArrayCollection & InCollection,const FName & InVerticesGroup=FGeometryCollection::VerticesGroup)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399785)

<a id="sym-1414833"></a>

## GeometryCollection::Facades::FPositionTargetFacade::FPositionTargetFacade

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionPositionTargetFacade.h, строка 61 · prototype

```
GeometryCollection::Facades::FPositionTargetFacade::FPositionTargetFacade(const FManagedArrayCollection & InCollection,const FName & InVerticesGroup=FGeometryCollection::VerticesGroup)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399786)

<a id="sym-1414834"></a>

## GeometryCollection::Facades::FPositionTargetFacade::FPositionTargetFacade

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionPositionTargetFacade.h, строка 64 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS GeometryCollection::Facades::FPositionTargetFacade::FPositionTargetFacade(FPositionTargetFacade &&)
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1414835"></a>

## GeometryCollection::Facades::FPositionTargetFacade::DefineSchema

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionPositionTargetFacade.h, строка 68 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void GeometryCollection::Facades::FPositionTargetFacade::DefineSchema()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399788)

Комментарий исходника

```
Create the facade attributes.
```

<a id="sym-1414836"></a>

## GeometryCollection::Facades::FPositionTargetFacade::IsConst

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionPositionTargetFacade.h, строка 71 · function

```
bool GeometryCollection::Facades::FPositionTargetFacade::IsConst() const
```

Результат определяет оператор == для левого операнда Collection и правого операнда nullptr.

AST · строки 71–71

```
71 Возвращает Collection == nullptr
```

<a id="sym-1414837"></a>

## GeometryCollection::Facades::FPositionTargetFacade::IsValid

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionPositionTargetFacade.h, строка 74 · prototype

```
bool GeometryCollection::Facades::FPositionTargetFacade::IsValid() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399787)

Комментарий исходника

```
Is the Facade defined on the collection?
```

<a id="sym-1414838"></a>

## GeometryCollection::Facades::FPositionTargetFacade::AddPositionTarget

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionPositionTargetFacade.h, строка 79 · prototype

```
int32 GeometryCollection::Facades::FPositionTargetFacade::AddPositionTarget(const FPositionTargetsData & InputData)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399789)

Комментарий исходника

```

Skeletal Mesh Bone Bindings
```

<a id="sym-1414839"></a>

## GeometryCollection::Facades::FPositionTargetFacade::GetPositionTarget

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionPositionTargetFacade.h, строка 80 · prototype

```
FPositionTargetsData GeometryCollection::Facades::FPositionTargetFacade::GetPositionTarget(const int32 DataIndex) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399790)

<a id="sym-1414840"></a>

## GeometryCollection::Facades::FPositionTargetFacade::NumPositionTargets

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionPositionTargetFacade.h, строка 81 · function

```
int32 GeometryCollection::Facades::FPositionTargetFacade::NumPositionTargets() const
```

Возвращает результат TargetIndexAttribute.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–81

```
81 Возвращает TargetIndexAttribute.Num()
```

<a id="sym-1414841"></a>

## GeometryCollection::Facades::FPositionTargetFacade::RemoveInvalidPositionTarget

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionPositionTargetFacade.h, строка 84 · prototype

```
int32 GeometryCollection::Facades::FPositionTargetFacade::RemoveInvalidPositionTarget()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399791)

Комментарий исходника

```
Remove position targets with invalid indices
```

<a id="sym-1414842"></a>

## GeometryCollection::Facades::FPositionTargetFacade::RemovePositionTargetBetween

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionPositionTargetFacade.h, строка 86 · prototype

```
int32 GeometryCollection::Facades::FPositionTargetFacade::RemovePositionTargetBetween(TFunctionRef<bool (const int32 VertexIdx)> IsVertexGroup1,TFunctionRef<bool (const int32 VertexIdx)> IsVertexGroup2)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399792)

Комментарий исходника

```
Remove position targets between two groups of vertices
```

<a id="sym-1414843"></a>

## GeometryCollection::Facades::FRemoveOnBreakData::FRemoveOnBreakData

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRemoveOnBreakFacade.h, строка 20 · prototype

```
GeometryCollection::Facades::FRemoveOnBreakData::FRemoveOnBreakData()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399793)

<a id="sym-1414844"></a>

## GeometryCollection::Facades::FRemoveOnBreakData::FRemoveOnBreakData

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRemoveOnBreakFacade.h, строка 21 · prototype

```
GeometryCollection::Facades::FRemoveOnBreakData::FRemoveOnBreakData(const FVector4f & InPackedData)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399794)

<a id="sym-1414845"></a>

## GeometryCollection::Facades::FRemoveOnBreakData::FRemoveOnBreakData

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRemoveOnBreakFacade.h, строка 22 · prototype

```
GeometryCollection::Facades::FRemoveOnBreakData::FRemoveOnBreakData(bool bEnable,const FVector2f & BreakTimer,bool bClusterCrumbling,const FVector2f & RemovalTimer)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399795)

<a id="sym-1414846"></a>

## GeometryCollection::Facades::FRemoveOnBreakData::GetPackedData

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRemoveOnBreakFacade.h, строка 24 · prototype

```
const FVector4f & GeometryCollection::Facades::FRemoveOnBreakData::GetPackedData() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399796)

<a id="sym-1414847"></a>

## GeometryCollection::Facades::FRemoveOnBreakData::IsEnabled

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRemoveOnBreakFacade.h, строка 26 · prototype

```
bool GeometryCollection::Facades::FRemoveOnBreakData::IsEnabled() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399797)

<a id="sym-1414848"></a>

## GeometryCollection::Facades::FRemoveOnBreakData::GetClusterCrumbling

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRemoveOnBreakFacade.h, строка 27 · prototype

```
bool GeometryCollection::Facades::FRemoveOnBreakData::GetClusterCrumbling() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399798)

<a id="sym-1414849"></a>

## GeometryCollection::Facades::FRemoveOnBreakData::GetBreakTimer

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRemoveOnBreakFacade.h, строка 28 · prototype

```
FVector2f GeometryCollection::Facades::FRemoveOnBreakData::GetBreakTimer() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399799)

<a id="sym-1414850"></a>

## GeometryCollection::Facades::FRemoveOnBreakData::GetRemovalTimer

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRemoveOnBreakFacade.h, строка 29 · prototype

```
FVector2f GeometryCollection::Facades::FRemoveOnBreakData::GetRemovalTimer() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399800)

<a id="sym-1414851"></a>

## GeometryCollection::Facades::FRemoveOnBreakData::SetEnabled

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRemoveOnBreakFacade.h, строка 31 · prototype

```
void GeometryCollection::Facades::FRemoveOnBreakData::SetEnabled(bool bEnable)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399801)

<a id="sym-1414852"></a>

## GeometryCollection::Facades::FRemoveOnBreakData::SetClusterCrumbling

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRemoveOnBreakFacade.h, строка 32 · prototype

```
void GeometryCollection::Facades::FRemoveOnBreakData::SetClusterCrumbling(bool bClusterCrumbling)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399802)

<a id="sym-1414853"></a>

## GeometryCollection::Facades::FRemoveOnBreakData::SetBreakTimer

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRemoveOnBreakFacade.h, строка 33 · prototype

```
void GeometryCollection::Facades::FRemoveOnBreakData::SetBreakTimer(float MinTime,float MaxTime)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399803)

<a id="sym-1414854"></a>

## GeometryCollection::Facades::FRemoveOnBreakData::SetRemovalTimer

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRemoveOnBreakFacade.h, строка 34 · prototype

```
void GeometryCollection::Facades::FRemoveOnBreakData::SetRemovalTimer(float MinTime,float MaxTime)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399804)

<a id="sym-1414855"></a>

## GeometryCollection::Facades::FCollectionRemoveOnBreakFacade::FCollectionRemoveOnBreakFacade

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRemoveOnBreakFacade.h, строка 46 · prototype

```
GeometryCollection::Facades::FCollectionRemoveOnBreakFacade::FCollectionRemoveOnBreakFacade(FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399805)

<a id="sym-1414856"></a>

## GeometryCollection::Facades::FCollectionRemoveOnBreakFacade::FCollectionRemoveOnBreakFacade

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRemoveOnBreakFacade.h, строка 47 · prototype

```
GeometryCollection::Facades::FCollectionRemoveOnBreakFacade::FCollectionRemoveOnBreakFacade(const FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399806)

<a id="sym-1414857"></a>

## GeometryCollection::Facades::FCollectionRemoveOnBreakFacade::DefineSchema

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRemoveOnBreakFacade.h, строка 50 · prototype

```
void GeometryCollection::Facades::FCollectionRemoveOnBreakFacade::DefineSchema()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399807)

Комментарий исходника

```
Create the facade attributes.
```

<a id="sym-1414858"></a>

## GeometryCollection::Facades::FCollectionRemoveOnBreakFacade::RemoveSchema

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRemoveOnBreakFacade.h, строка 53 · prototype

```
void GeometryCollection::Facades::FCollectionRemoveOnBreakFacade::RemoveSchema()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399808)

Комментарий исходника

```
remove the facade attributes
```

<a id="sym-1414859"></a>

## GeometryCollection::Facades::FCollectionRemoveOnBreakFacade::IsValid

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRemoveOnBreakFacade.h, строка 56 · prototype

```
bool GeometryCollection::Facades::FCollectionRemoveOnBreakFacade::IsValid() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399809)

Комментарий исходника

```
Valid if related attributes are available
```

<a id="sym-1414860"></a>

## GeometryCollection::Facades::FCollectionRemoveOnBreakFacade::IsConst

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRemoveOnBreakFacade.h, строка 59 · prototype

```
bool GeometryCollection::Facades::FCollectionRemoveOnBreakFacade::IsConst() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399810)

Комментарий исходника

```
Is this facade const access
```

<a id="sym-1414861"></a>

## GeometryCollection::Facades::FCollectionRemoveOnBreakFacade::SetFromIndexArray

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRemoveOnBreakFacade.h, строка 62 · prototype

```
void GeometryCollection::Facades::FCollectionRemoveOnBreakFacade::SetFromIndexArray(const TArray<int32> & Indices,const FRemoveOnBreakData & Data)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399811)

Комментарий исходника

```
set a specific value to a array of transforms
```

<a id="sym-1414862"></a>

## GeometryCollection::Facades::FCollectionRemoveOnBreakFacade::SetToAll

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRemoveOnBreakFacade.h, строка 65 · prototype

```
void GeometryCollection::Facades::FCollectionRemoveOnBreakFacade::SetToAll(const FRemoveOnBreakData & Data)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399812)

Комментарий исходника

```
set a specific value to all transforms
```

<a id="sym-1414863"></a>

## GeometryCollection::Facades::FCollectionRemoveOnBreakFacade::GetData

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRemoveOnBreakFacade.h, строка 68 · prototype

```
const FRemoveOnBreakData GeometryCollection::Facades::FCollectionRemoveOnBreakFacade::GetData(int32 Index) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399813)

Комментарий исходника

```
Get a specific value by index
```

<a id="sym-1414864"></a>

## GeometryCollection::Facades::FRenderingFacade::FRenderingFacade

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRenderingFacade.h, строка 30 · prototype

```
GeometryCollection::Facades::FRenderingFacade::FRenderingFacade(FManagedArrayCollection & InSelf)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399814)

Комментарий исходника

```
FRenderingFacade Constuctor
@param VertexDependencyGroup : GroupName the index attribute is dependent on.
```

<a id="sym-1414865"></a>

## GeometryCollection::Facades::FRenderingFacade::FRenderingFacade

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRenderingFacade.h, строка 31 · prototype

```
GeometryCollection::Facades::FRenderingFacade::FRenderingFacade(const FManagedArrayCollection & InSelf)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399815)

<a id="sym-1414866"></a>

## GeometryCollection::Facades::FRenderingFacade::DefineSchema

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRenderingFacade.h, строка 34 · prototype

```
void GeometryCollection::Facades::FRenderingFacade::DefineSchema()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399816)

Комментарий исходника

```
Create the facade.
```

<a id="sym-1414867"></a>

## GeometryCollection::Facades::FRenderingFacade::IsConst

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRenderingFacade.h, строка 37 · function

```
bool GeometryCollection::Facades::FRenderingFacade::IsConst() const
```

Результат определяет оператор == для левого операнда Collection и правого операнда nullptr.

AST · строки 37–37

```
37 Возвращает Collection==nullptr
```

<a id="sym-1414868"></a>

## GeometryCollection::Facades::FRenderingFacade::IsValid

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRenderingFacade.h, строка 40 · prototype

```
bool GeometryCollection::Facades::FRenderingFacade::IsValid() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399818)

Комментарий исходника

```
Is the Facade defined on the collection?
```

<a id="sym-1414869"></a>

## GeometryCollection::Facades::FRenderingFacade::CanRenderSurface

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRenderingFacade.h, строка 43 · prototype

```
bool GeometryCollection::Facades::FRenderingFacade::CanRenderSurface() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399817)

Комментарий исходника

```
Does it support rendering surfaces.
```

<a id="sym-1414870"></a>

## GeometryCollection::Facades::FRenderingFacade::NumTriangles

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRenderingFacade.h, строка 50 · prototype

```
int32 GeometryCollection::Facades::FRenderingFacade::NumTriangles() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399819)

Комментарий исходника

```
Number of triangles to render.
```

<a id="sym-1414871"></a>

## GeometryCollection::Facades::FRenderingFacade::AddPoint

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRenderingFacade.h, строка 53 · prototype

```
void GeometryCollection::Facades::FRenderingFacade::AddPoint(const FVector3f & InPoint)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399821)

Комментарий исходника

```
Add a point to the rendering view.
```

<a id="sym-1414872"></a>

## GeometryCollection::Facades::FRenderingFacade::AddPoints

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRenderingFacade.h, строка 56 · prototype

```
void GeometryCollection::Facades::FRenderingFacade::AddPoints(TArray<FVector3f> && InPoints)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399822)

Комментарий исходника

```
Add point cloud to the rendering view.
```

<a id="sym-1414873"></a>

## GeometryCollection::Facades::FRenderingFacade::AddTriangle

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRenderingFacade.h, строка 59 · prototype

```
void GeometryCollection::Facades::FRenderingFacade::AddTriangle(const Chaos::FTriangle & InTriangle)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399823)

Комментарий исходника

```
Add a triangle to the rendering view.
```

<a id="sym-1414874"></a>

## GeometryCollection::Facades::FRenderingFacade::AddFaces

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRenderingFacade.h, строка 62 · prototype

```
void GeometryCollection::Facades::FRenderingFacade::AddFaces(const TArray<FVector3f> & InVertices,TArray<FIntVector> & InIndices,TArray<FLinearColor> & InColors)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399844)

Комментарий исходника

```
Given a list of triangles, expand them to faces with face-normals
```

<a id="sym-1414875"></a>

## GeometryCollection::Facades::FRenderingFacade::AddBox

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRenderingFacade.h, строка 65 · prototype

```
void GeometryCollection::Facades::FRenderingFacade::AddBox(const FBox & InBox)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399825)

Комментарий исходника

```
Add a box to the rendering view.
```

<a id="sym-1414876"></a>

## GeometryCollection::Facades::FRenderingFacade::AddBox

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRenderingFacade.h, строка 66 · prototype

```
void GeometryCollection::Facades::FRenderingFacade::AddBox(const FVector3f & InMinVertex,const FVector3f & InMaxVertex)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399826)

<a id="sym-1414877"></a>

## GeometryCollection::Facades::FRenderingFacade::AddBoxes

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRenderingFacade.h, строка 69 · prototype

```
void GeometryCollection::Facades::FRenderingFacade::AddBoxes(const TArray<FBox> & InBoxes)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399827)

Комментарий исходника

```
Add boxes to the rendering view.
```

<a id="sym-1414878"></a>

## GeometryCollection::Facades::FRenderingFacade::AddSphere

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRenderingFacade.h, строка 72 · prototype

```
void GeometryCollection::Facades::FRenderingFacade::AddSphere(const FSphere & InSphere,const FLinearColor & InColor)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399828)

Комментарий исходника

```
Add a sphere to the rendering view.
```

<a id="sym-1414879"></a>

## GeometryCollection::Facades::FRenderingFacade::AddSphere

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRenderingFacade.h, строка 73 · prototype

```
void GeometryCollection::Facades::FRenderingFacade::AddSphere(const FVector3f & InCenter,const float InRadius,const FLinearColor & InColor)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399829)

<a id="sym-1414880"></a>

## GeometryCollection::Facades::FRenderingFacade::AddSpheres

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRenderingFacade.h, строка 76 · prototype

```
void GeometryCollection::Facades::FRenderingFacade::AddSpheres(const TArray<FSphere> & InSpheres,const FLinearColor & InColor)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399830)

Комментарий исходника

```
Add spheres to the rendering view.
```

<a id="sym-1414881"></a>

## GeometryCollection::Facades::FRenderingFacade::AddCapsule

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRenderingFacade.h, строка 79 · prototype

```
void GeometryCollection::Facades::FRenderingFacade::AddCapsule(const float Length,const float Radius,FLinearColor Color=FLinearColor::White,int32 Sides=8)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399843)

Комментарий исходника

```
Add a capsule to the rendering view
```

<a id="sym-1414882"></a>

## GeometryCollection::Facades::FRenderingFacade::AddSurface

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRenderingFacade.h, строка 82 · prototype

```
void GeometryCollection::Facades::FRenderingFacade::AddSurface(TArray<FVector3f> && InVertices,TArray<FIntVector> && InIndices,TArray<FVector3f> && InNormals,TArray<FLinearColor> && InColors)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399834)

Комментарий исходника

```
Add a surface to the rendering view.
```

<a id="sym-1414883"></a>

## GeometryCollection::Facades::FRenderingFacade::AddSurface

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRenderingFacade.h, строка 85 · prototype

```
void GeometryCollection::Facades::FRenderingFacade::AddSurface(TArray<FVector3f> && InVertices,TArray<FIntVector> && InIndices,TArray<FVector3f> && InNormals,TArray<FLinearColor> && InColors,TArray<TArray<FVector2f>> && InUVs,TArray<int32> && InMaterialIDs,TArray<FString> && MaterialPaths)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399836)

Комментарий исходника

```
Add a surface with UV layers, Material IDs and material paths to the rendering view.
```

<a id="sym-1414884"></a>

## GeometryCollection::Facades::FRenderingFacade::AddSurfaceBoneWeightsAndIndices

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRenderingFacade.h, строка 88 · prototype

```
void GeometryCollection::Facades::FRenderingFacade::AddSurfaceBoneWeightsAndIndices(TArray<TArray<float>> && InBoneWeights,TArray<TArray<int32>> && InBoneIndices)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399833)

Комментарий исходника

```
Add surface bone weights and indices to the rendering view - AddSurface must have been called before .
```

<a id="sym-1414885"></a>

## GeometryCollection::Facades::FRenderingFacade::AddTetrahedron

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRenderingFacade.h, строка 91 · prototype

```
void GeometryCollection::Facades::FRenderingFacade::AddTetrahedron(const TArray<FVector3f> & InVertices,const FIntVector4 & InIndices)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399831)

Комментарий исходника

```
Add a tetrahedron to the rendering view.
```

<a id="sym-1414886"></a>

## GeometryCollection::Facades::FRenderingFacade::AddTetrahedrons

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRenderingFacade.h, строка 94 · prototype

```
void GeometryCollection::Facades::FRenderingFacade::AddTetrahedrons(TArray<FVector3f> && InVertices,TArray<FIntVector4> && InIndices)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399832)

Комментарий исходника

```
Add a tetrahedrons to the rendering view.
```

<a id="sym-1414887"></a>

## GeometryCollection::Facades::FRenderingFacade::GetIndices

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRenderingFacade.h, строка 97 · function

```
const TManagedArray<FIntVector> & GeometryCollection::Facades::FRenderingFacade::GetIndices() const
```

Возвращает результат IndicesAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 97–97

```
97 Возвращает IndicesAttribute.Get()
```

<a id="sym-1414888"></a>

## GeometryCollection::Facades::FRenderingFacade::GetMaterialID

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRenderingFacade.h, строка 100 · function

```
const TManagedArray<int32> & GeometryCollection::Facades::FRenderingFacade::GetMaterialID() const
```

Возвращает результат MaterialIDAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 100–100

```
100 Возвращает MaterialIDAttribute.Get()
```

<a id="sym-1414889"></a>

## GeometryCollection::Facades::FRenderingFacade::GetTriangleSections

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRenderingFacade.h, строка 103 · function

```
const TManagedArray<FTriangleSection> & GeometryCollection::Facades::FRenderingFacade::GetTriangleSections() const
```

Возвращает результат TriangleSectionAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 103–103

```
103 Возвращает TriangleSectionAttribute.Get()
```

<a id="sym-1414890"></a>

## GeometryCollection::Facades::FRenderingFacade::BuildMeshSections

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRenderingFacade.h, строка 106 · prototype

```
TArray<FTriangleSection> GeometryCollection::Facades::FRenderingFacade::BuildMeshSections(const TArray<FIntVector> & Indices,TArray<int32> BaseMeshOriginalIndicesIndex,TArray<FIntVector> & RetIndices) const
```

Комментарий исходника

```
BuildMeshSections
```

<a id="sym-1414891"></a>

## GeometryCollection::Facades::FRenderingFacade::GetVertices

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRenderingFacade.h, строка 114 · function

```
const TManagedArray<FVector3f> & GeometryCollection::Facades::FRenderingFacade::GetVertices() const
```

Возвращает результат VertexAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 114–114

```
114 Возвращает VertexAttribute.Get()
```

<a id="sym-1414892"></a>

## GeometryCollection::Facades::FRenderingFacade::ModifyVertices

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRenderingFacade.h, строка 115 · function

```
TManagedArray<FVector3f> & GeometryCollection::Facades::FRenderingFacade::ModifyVertices()
```

Границы Ctags · строки 115–115

```
115 Вызывает check(!IsConst())
115 Возвращает VertexAttribute.Modify()
```

<a id="sym-1414893"></a>

## GeometryCollection::Facades::FRenderingFacade::GetNormals

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRenderingFacade.h, строка 118 · function

```
const TManagedArray<FVector3f> & GeometryCollection::Facades::FRenderingFacade::GetNormals() const
```

Возвращает результат VertexNormalAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 118–118

```
118 Возвращает VertexNormalAttribute.Get()
```

<a id="sym-1414894"></a>

## GeometryCollection::Facades::FRenderingFacade::ModifyNormals

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRenderingFacade.h, строка 119 · function

```
TManagedArray<FVector3f> & GeometryCollection::Facades::FRenderingFacade::ModifyNormals()
```

Границы Ctags · строки 119–119

```
119 Вызывает check(!IsConst())
119 Возвращает VertexNormalAttribute.Modify()
```

<a id="sym-1414895"></a>

## GeometryCollection::Facades::FRenderingFacade::GetVertexSelection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRenderingFacade.h, строка 122 · function

```
const TManagedArray<int32> & GeometryCollection::Facades::FRenderingFacade::GetVertexSelection() const
```

Возвращает результат VertexSelectionAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 122–122

```
122 Возвращает VertexSelectionAttribute.Get()
```

<a id="sym-1414896"></a>

## GeometryCollection::Facades::FRenderingFacade::ModifyVertexSelection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRenderingFacade.h, строка 123 · function

```
TManagedArray<int32> & GeometryCollection::Facades::FRenderingFacade::ModifyVertexSelection()
```

Границы Ctags · строки 123–123

```
123 Вызывает check(!IsConst())
123 Возвращает VertexSelectionAttribute.Modify()
```

<a id="sym-1414897"></a>

## GeometryCollection::Facades::FRenderingFacade::GetVertexToGeometryIndex

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRenderingFacade.h, строка 126 · function

```
const TManagedArray<int32> & GeometryCollection::Facades::FRenderingFacade::GetVertexToGeometryIndex() const
```

Возвращает результат VertexToGeometryIndexAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 126–126

```
126 Возвращает VertexToGeometryIndexAttribute.Get()
```

<a id="sym-1414898"></a>

## GeometryCollection::Facades::FRenderingFacade::ModifyVertexToGeometryIndex

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRenderingFacade.h, строка 127 · function

```
TManagedArray<int32> & GeometryCollection::Facades::FRenderingFacade::ModifyVertexToGeometryIndex()
```

Границы Ctags · строки 127–127

```
127 Вызывает check(!IsConst())
127 Возвращает VertexToGeometryIndexAttribute.Modify()
```

<a id="sym-1414899"></a>

## GeometryCollection::Facades::FRenderingFacade::GetVertexHitProxyIndex

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRenderingFacade.h, строка 130 · function

```
const TManagedArray<int32> & GeometryCollection::Facades::FRenderingFacade::GetVertexHitProxyIndex() const
```

Возвращает результат VertexHitProxyIndexAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 130–130

```
130 Возвращает VertexHitProxyIndexAttribute.Get()
```

<a id="sym-1414900"></a>

## GeometryCollection::Facades::FRenderingFacade::ModifyVertexHitProxyIndex

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRenderingFacade.h, строка 131 · function

```
TManagedArray<int32> & GeometryCollection::Facades::FRenderingFacade::ModifyVertexHitProxyIndex()
```

Границы Ctags · строки 131–131

```
131 Вызывает check(!IsConst())
131 Возвращает VertexHitProxyIndexAttribute.Modify()
```

<a id="sym-1414901"></a>

## GeometryCollection::Facades::FRenderingFacade::NumVertices

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRenderingFacade.h, строка 134 · function

```
int32 GeometryCollection::Facades::FRenderingFacade::NumVertices() const
```

Возвращает результат VertexAttribute.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–134

```
134 Возвращает VertexAttribute.Num()
```

<a id="sym-1414902"></a>

## GeometryCollection::Facades::FRenderingFacade::GetVertexColor

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRenderingFacade.h, строка 137 · function

```
const TManagedArray<FLinearColor> & GeometryCollection::Facades::FRenderingFacade::GetVertexColor() const
```

Возвращает результат VertexColorAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 137–137

```
137 Возвращает VertexColorAttribute.Get()
```

<a id="sym-1414903"></a>

## GeometryCollection::Facades::FRenderingFacade::ModifyVertexColor

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRenderingFacade.h, строка 138 · function

```
TManagedArray<FLinearColor> & GeometryCollection::Facades::FRenderingFacade::ModifyVertexColor()
```

Границы Ctags · строки 138–138

```
138 Вызывает check(!IsConst())
138 Возвращает VertexColorAttribute.Modify()
```

<a id="sym-1414904"></a>

## GeometryCollection::Facades::FRenderingFacade::GetVertexUV

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRenderingFacade.h, строка 141 · function

```
const TManagedArray<TArray<FVector2f>> & GeometryCollection::Facades::FRenderingFacade::GetVertexUV() const
```

Возвращает результат VertexUVAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 141–141

```
141 Возвращает VertexUVAttribute.Get()
```

<a id="sym-1414905"></a>

## GeometryCollection::Facades::FRenderingFacade::ModifyVertexUV

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRenderingFacade.h, строка 142 · function

```
TManagedArray<TArray<FVector2f>> & GeometryCollection::Facades::FRenderingFacade::ModifyVertexUV()
```

Границы Ctags · строки 142–142

```
142 Вызывает check(!IsConst())
142 Возвращает VertexUVAttribute.Modify()
```

<a id="sym-1414906"></a>

## GeometryCollection::Facades::FRenderingFacade::FindBoneWeights

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRenderingFacade.h, строка 145 · function

```
const TManagedArray<TArray<float>> * GeometryCollection::Facades::FRenderingFacade::FindBoneWeights() const
```

Возвращает результат BoneWeightsAttribute.Find без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–145

```
145 Возвращает BoneWeightsAttribute.Find()
```

<a id="sym-1414907"></a>

## GeometryCollection::Facades::FRenderingFacade::FindBoneIndices

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRenderingFacade.h, строка 146 · function

```
const TManagedArray<TArray<int32>> * GeometryCollection::Facades::FRenderingFacade::FindBoneIndices() const
```

Возвращает результат BoneIndicesAttribute.Find без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–146

```
146 Возвращает BoneIndicesAttribute.Find()
```

<a id="sym-1414908"></a>

## GeometryCollection::Facades::FRenderingFacade::StartGeometryGroup

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRenderingFacade.h, строка 153 · prototype

```
int32 GeometryCollection::Facades::FRenderingFacade::StartGeometryGroup(FString InName,const FTransform & InTm=FTransform::Identity)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399838)

Комментарий исходника

```
Geometry Group Start :
```

<a id="sym-1414909"></a>

## GeometryCollection::Facades::FRenderingFacade::EndGeometryGroup

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRenderingFacade.h, строка 156 · prototype

```
void GeometryCollection::Facades::FRenderingFacade::EndGeometryGroup(int32 InGeometryGroupIndex)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399839)

Комментарий исходника

```
Geometry Group End :
```

<a id="sym-1414910"></a>

## GeometryCollection::Facades::FRenderingFacade::SetGroupTransform

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRenderingFacade.h, строка 159 · prototype

```
void GeometryCollection::Facades::FRenderingFacade::SetGroupTransform(int32 InGeometryGroupIndex,const FTransform & InTm)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399840)

Комментарий исходника

```
Modify the transform of a pre-declared group
```

<a id="sym-1414911"></a>

## GeometryCollection::Facades::FRenderingFacade::NumGeometry

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRenderingFacade.h, строка 161 · function

```
int32 GeometryCollection::Facades::FRenderingFacade::NumGeometry() const
```

Возвращает результат GeometryNameAttribute.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–161

```
161 Возвращает GeometryNameAttribute.Num()
```

<a id="sym-1414912"></a>

## GeometryCollection::Facades::FRenderingFacade::GetGeometryName

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRenderingFacade.h, строка 164 · function

```
const TManagedArray<FString> & GeometryCollection::Facades::FRenderingFacade::GetGeometryName() const
```

Возвращает результат GeometryNameAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 164–164

```
164 Возвращает GeometryNameAttribute.Get()
```

<a id="sym-1414913"></a>

## GeometryCollection::Facades::FRenderingFacade::GetGeometryTransform

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRenderingFacade.h, строка 167 · function

```
const TManagedArray<FTransform> & GeometryCollection::Facades::FRenderingFacade::GetGeometryTransform() const
```

Возвращает результат GeometryTransformAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 167–167

```
167 Возвращает GeometryTransformAttribute.Get()
```

<a id="sym-1414914"></a>

## GeometryCollection::Facades::FRenderingFacade::GetGeometryHitProxyIndex

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRenderingFacade.h, строка 170 · function

```
const TManagedArray<int32> & GeometryCollection::Facades::FRenderingFacade::GetGeometryHitProxyIndex() const
```

Возвращает результат GeometryHitProxyIndexAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 170–170

```
170 Возвращает GeometryHitProxyIndexAttribute.Get()
```

<a id="sym-1414915"></a>

## GeometryCollection::Facades::FRenderingFacade::ModifyGeometryHitProxyIndex

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRenderingFacade.h, строка 171 · function

```
TManagedArray<int32> & GeometryCollection::Facades::FRenderingFacade::ModifyGeometryHitProxyIndex()
```

Границы Ctags · строки 171–171

```
171 Вызывает check(!IsConst())
171 Возвращает GeometryHitProxyIndexAttribute.Modify()
```

<a id="sym-1414916"></a>

## GeometryCollection::Facades::FRenderingFacade::GetVertexStart

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRenderingFacade.h, строка 174 · function

```
const TManagedArray<int32> & GeometryCollection::Facades::FRenderingFacade::GetVertexStart() const
```

Возвращает результат VertexStartAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 174–174

```
174 Возвращает VertexStartAttribute.Get()
```

<a id="sym-1414917"></a>

## GeometryCollection::Facades::FRenderingFacade::GetVertexCount

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRenderingFacade.h, строка 177 · function

```
const TManagedArray<int32> & GeometryCollection::Facades::FRenderingFacade::GetVertexCount() const
```

Возвращает результат VertexCountAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 177–177

```
177 Возвращает VertexCountAttribute.Get()
```

<a id="sym-1414918"></a>

## GeometryCollection::Facades::FRenderingFacade::GetIndicesStart

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRenderingFacade.h, строка 180 · function

```
const TManagedArray<int32> & GeometryCollection::Facades::FRenderingFacade::GetIndicesStart() const
```

Возвращает результат IndicesStartAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 180–180

```
180 Возвращает IndicesStartAttribute.Get()
```

<a id="sym-1414919"></a>

## GeometryCollection::Facades::FRenderingFacade::GetIndicesCount

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRenderingFacade.h, строка 183 · function

```
const TManagedArray<int32> & GeometryCollection::Facades::FRenderingFacade::GetIndicesCount() const
```

Возвращает результат IndicesCountAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 183–183

```
183 Возвращает IndicesCountAttribute.Get()
```

<a id="sym-1414920"></a>

## GeometryCollection::Facades::FRenderingFacade::GetSelectionState

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRenderingFacade.h, строка 186 · function

```
const TManagedArray<int32> & GeometryCollection::Facades::FRenderingFacade::GetSelectionState() const
```

Возвращает результат GeometrySelectionAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 186–186

```
186 Возвращает GeometrySelectionAttribute.Get()
```

<a id="sym-1414921"></a>

## GeometryCollection::Facades::FRenderingFacade::ModifySelectionState

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRenderingFacade.h, строка 187 · function

```
TManagedArray<int32> & GeometryCollection::Facades::FRenderingFacade::ModifySelectionState()
```

Границы Ctags · строки 187–187

```
187 Вызывает check(!IsConst())
187 Возвращает GeometrySelectionAttribute.Modify()
```

<a id="sym-1414922"></a>

## GeometryCollection::Facades::FRenderingFacade::NumVerticesOnSelectedGeometry

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRenderingFacade.h, строка 190 · prototype

```
int32 GeometryCollection::Facades::FRenderingFacade::NumVerticesOnSelectedGeometry() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399842)

Комментарий исходника

```
NumVerticesOnSelectedGeometry
```

<a id="sym-1414923"></a>

## GeometryCollection::Facades::FRenderingFacade::GetGeometryNameToIndexMap

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRenderingFacade.h, строка 193 · prototype

```
FStringIntMap GeometryCollection::Facades::FRenderingFacade::GetGeometryNameToIndexMap() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399841)

Комментарий исходника

```
GetGeometryNameToIndexMap
```

<a id="sym-1414924"></a>

## GeometryCollection::Facades::FRenderingFacade::GetMaterialPaths

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRenderingFacade.h, строка 196 · function

```
const TManagedArray<FString> & GeometryCollection::Facades::FRenderingFacade::GetMaterialPaths() const
```

Возвращает результат MaterialPathAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 196–196

```
196 Возвращает MaterialPathAttribute.Get()
```

<a id="sym-1414925"></a>

## GeometryCollection::Facades::FRenderingFacade::GetMaterialStart

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRenderingFacade.h, строка 199 · function

```
const TManagedArray<int32> & GeometryCollection::Facades::FRenderingFacade::GetMaterialStart() const
```

Возвращает результат MaterialStartAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 199–199

```
199 Возвращает MaterialStartAttribute.Get()
```

<a id="sym-1414926"></a>

## GeometryCollection::Facades::FRenderingFacade::GetMaterialCount

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRenderingFacade.h, строка 202 · function

```
const TManagedArray<int32> & GeometryCollection::Facades::FRenderingFacade::GetMaterialCount() const
```

Возвращает результат MaterialCountAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 202–202

```
202 Возвращает MaterialCountAttribute.Get()
```

<a id="sym-1414927"></a>

## GeometryCollection::Facades::FRenderingFacade::NumMaterials

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionRenderingFacade.h, строка 205 · function

```
int32 GeometryCollection::Facades::FRenderingFacade::NumMaterials() const
```

Возвращает результат MaterialPathAttribute.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–205

```
205 Возвращает MaterialPathAttribute.Num()
```

<a id="sym-1414928"></a>

## GeometryCollection::Facades::FSelectionFacade::InitUnboundedGroup

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionSelectionFacade.h, строка 42 · prototype

```
void GeometryCollection::Facades::FSelectionFacade::InitUnboundedGroup(FName GroupName,FName DependencyGroup)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399847)

<a id="sym-1414929"></a>

## GeometryCollection::Facades::FSelectionFacade::InitWeightedUnboundedGroup

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionSelectionFacade.h, строка 43 · prototype

```
void GeometryCollection::Facades::FSelectionFacade::InitWeightedUnboundedGroup(FName GroupName,FName DependencyGroup)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399848)

<a id="sym-1414930"></a>

## GeometryCollection::Facades::FSelectionFacade::InitBoundedGroup

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionSelectionFacade.h, строка 44 · prototype

```
void GeometryCollection::Facades::FSelectionFacade::InitBoundedGroup(FName GroupName,FName DependencyGroup,FName BoneDependencyGroup)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399849)

<a id="sym-1414931"></a>

## GeometryCollection::Facades::FSelectionFacade::InitWeightedBoundedGroup

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionSelectionFacade.h, строка 45 · prototype

```
void GeometryCollection::Facades::FSelectionFacade::InitWeightedBoundedGroup(FName GroupName,FName DependencyGroup,FName BoneDependencyGroup)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399850)

<a id="sym-1414932"></a>

## GeometryCollection::Facades::FSelectionFacade::FSelectionKey::FSelectionKey

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionSelectionFacade.h, строка 67 · function

```
GeometryCollection::Facades::FSelectionFacade::FSelectionKey::FSelectionKey(int32 InIndex=INDEX_NONE,FName InGroupName="")
```

AST · строки 67–68

```
67 Инициализирует — : Index(InIndex), GroupName(InGroupName)
68 Пустое тело функции.
```

<a id="sym-1414933"></a>

## GeometryCollection::Facades::FSelectionFacade::FSelectionFacade

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionSelectionFacade.h, строка 76 · prototype

```
GeometryCollection::Facades::FSelectionFacade::FSelectionFacade(FManagedArrayCollection & InSelf)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399845)

Комментарий исходника

```
FSelectionFacade Constuctor
```

<a id="sym-1414934"></a>

## GeometryCollection::Facades::FSelectionFacade::FSelectionFacade

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionSelectionFacade.h, строка 77 · prototype

```
GeometryCollection::Facades::FSelectionFacade::FSelectionFacade(const FManagedArrayCollection & InSelf)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399846)

<a id="sym-1414935"></a>

## GeometryCollection::Facades::FSelectionFacade::IsConst

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionSelectionFacade.h, строка 80 · function

```
bool GeometryCollection::Facades::FSelectionFacade::IsConst() const
```

Результат определяет оператор == для левого операнда Collection и правого операнда nullptr.

AST · строки 80–80

```
80 Возвращает Collection==nullptr
```

<a id="sym-1414936"></a>

## GeometryCollection::Facades::FSelectionFacade::AddSelection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionSelectionFacade.h, строка 85 · prototype

```
FSelectionKey GeometryCollection::Facades::FSelectionFacade::AddSelection(const TArray<int32> & Indices,FName DependencyGroup)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399851)

Комментарий исходника

```
Add the indices to the FVertexSetInterface::UnboundGroup
```

<a id="sym-1414937"></a>

## GeometryCollection::Facades::FSelectionFacade::AddSelection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionSelectionFacade.h, строка 90 · prototype

```
FSelectionKey GeometryCollection::Facades::FSelectionFacade::AddSelection(const TArray<int32> & Indices,const TArray<float> & Weights,FName DependencyGroup)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399852)

Комментарий исходника

```
Add the indices to the FVertexSetInterface::WeightedUnboundGroup
```

<a id="sym-1414938"></a>

## GeometryCollection::Facades::FSelectionFacade::AddSelection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionSelectionFacade.h, строка 95 · prototype

```
FSelectionKey GeometryCollection::Facades::FSelectionFacade::AddSelection(const int32 BoneIndex,const TArray<int32> & Indices,FName DependencyGroup,FName BoneDependencyGroup=FName ())
```

[Разбор связанной реализации](symbols-1400.md#sym-1399853)

Комментарий исходника

```
Add the indices to the FVertexSetInterface::BoundGroup
```

<a id="sym-1414939"></a>

## GeometryCollection::Facades::FSelectionFacade::AddSelection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionSelectionFacade.h, строка 100 · prototype

```
FSelectionKey GeometryCollection::Facades::FSelectionFacade::AddSelection(const int32 BoneIndex,const TArray<int32> & Indices,const TArray<float> & Weights,FName DependencyGroup,FName BoneDependencyGroup=FName ())
```

[Разбор связанной реализации](symbols-1400.md#sym-1399854)

Комментарий исходника

```
Add the indices to the FVertexSetInterface::BoundGroup
```

<a id="sym-1414940"></a>

## GeometryCollection::Facades::FSelectionFacade::GetSelection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionSelectionFacade.h, строка 107 · prototype

```
void GeometryCollection::Facades::FSelectionFacade::GetSelection(const FSelectionKey & Key,TArray<int32> & Indices) const
```

Комментарий исходника

```
Return the vertex list from the given key 
@param Key : <GroupName and Index>
@param Indices : Return indices, empty if not found.
```

<a id="sym-1414941"></a>

## GeometryCollection::Facades::FSelectionFacade::GetSelection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionSelectionFacade.h, строка 116 · prototype

```
void GeometryCollection::Facades::FSelectionFacade::GetSelection(const FSelectionKey & Key,TArray<int32> & Indices,TArray<float> & Weights) const
```

Комментарий исходника

```
Return the vertex list, bone index, and weights from the given key
@param Key : <GroupName and Index>
@param BoneIndex : Return BoneIndex, INDEX_NONE if not found.
@param Indices : Return indices, empty if not found.
@param Weights : Return vertex weights, empty if not found.
```

<a id="sym-1414942"></a>

## GeometryCollection::Facades::FSelectionFacade::GetSelection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionSelectionFacade.h, строка 124 · prototype

```
void GeometryCollection::Facades::FSelectionFacade::GetSelection(const FSelectionKey & Key,int32 & BoneIndex,TArray<int32> & Indices) const
```

Комментарий исходника

```
Return the vertex list and bone index from the given key
@param Key : <GroupName and Index>
@param BoneIndex : Return BoneIndex, INDEX_NONE if not found.
@param Indices : Return indices, empty if not found.
```

<a id="sym-1414943"></a>

## GeometryCollection::Facades::FSelectionFacade::GetSelection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionSelectionFacade.h, строка 133 · prototype

```
void GeometryCollection::Facades::FSelectionFacade::GetSelection(const FSelectionKey & Key,int32 & BoneIndex,TArray<int32> & Indices,TArray<float> & Weights) const
```

Комментарий исходника

```
Return the vertex list, bone index, and weights from the given key
@param Key : <GroupName and Index>
@param BoneIndex : Return BoneIndex, INDEX_NONE if not found.
@param Indices : Return indices, empty if not found.
@param Weights : Return vertex weights, empty if not found.
```

<a id="sym-1414944"></a>

## GeometryCollection::Facades::FSelectionFacade::AddSelectionToCollection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionSelectionFacade.h, строка 135 · prototype

```
void GeometryCollection::Facades::FSelectionFacade::AddSelectionToCollection(const FName InGroupName,const TBitArray<> & InSelectionArray,const FString InAttribute,const bool bStoreAsFloat)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399859)

<a id="sym-1414945"></a>

## GeometryCollection::Facades::FSelectionFacade::GetSelectionFromCollection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionSelectionFacade.h, строка 137 · prototype

```
EErrorCode GeometryCollection::Facades::FSelectionFacade::GetSelectionFromCollection(const FName InGroupName,const FString & InAttribute,TBitArray<> & OutSelectionArray) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399861)

<a id="sym-1414946"></a>

## GeometryCollection::Facades::FSelectionFacade::RegisterSelectionInCollection

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionSelectionFacade.h, строка 145 · prototype

```
void GeometryCollection::Facades::FSelectionFacade::RegisterSelectionInCollection(const FName InGroupName,FString InAttribute)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399860)

<a id="sym-1414947"></a>

## GeometryCollection::Facades::FleshDeformerImpl::FleshDeformerImpl

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralBindingsFacade.h, строка 17 · function

```
GeometryCollection::Facades::FleshDeformerImpl::FleshDeformerImpl()
```

AST · строки 17–18

```
18 Пустое тело функции.
```

<a id="sym-1414948"></a>

## GeometryCollection::Facades::FleshDeformerImpl::GetTangentBasis

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralBindingsFacade.h, строка 21 · prototype

```
Chaos::PMatrix<float,3,3> GeometryCollection::Facades::FleshDeformerImpl::GetTangentBasis(const FVector3f & TangentZ)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399862)

Комментарий исходника

```
Non-branching tangent basis vectors. Discontinuity at TangentZ.z == 0
```

<a id="sym-1414949"></a>

## GeometryCollection::Facades::FleshDeformerImpl::GetOrthogonalBasisVectors

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralBindingsFacade.h, строка 23 · prototype

```
Chaos::PMatrix<float,3,3> GeometryCollection::Facades::FleshDeformerImpl::GetOrthogonalBasisVectors(const FVector3f & PtA,const FVector3f & PtB,const FVector3f & PtC)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399863)

Комментарий исходника

```
Returns an orthogonal basis from triangle vertices.
```

<a id="sym-1414950"></a>

## GeometryCollection::Facades::FleshDeformerImpl::GetRotatedOffsetVector

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralBindingsFacade.h, строка 30 · prototype

```
FVector3f GeometryCollection::Facades::FleshDeformerImpl::GetRotatedOffsetVector(const FVector3f & Offset,const FVector3f & RestPtA,const FVector3f & RestPtB,const FVector3f & RestPtC,const FVector3f & CurrPtA,const FVector3f & CurrPtB,const FVector3f & CurrPtC)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399864)

Комментарий исходника

```
Given an \p Offset vector relative to rest triangle configuration \p RestPtA, \p RestPtB,
\p RestPtC, returns a rotated offset vector relative to the current triangle configuration,
\p CurrPtA, \p CurrPtB, CurrPtC.
```

<a id="sym-1414951"></a>

## GeometryCollection::Facades::FleshDeformerImpl::GetRotatedOffsetVector

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralBindingsFacade.h, строка 31 · prototype

```
FVector3f GeometryCollection::Facades::FleshDeformerImpl::GetRotatedOffsetVector(const FIntVector4 & Parents,const FVector3f & Offset,const TManagedArray<FVector3f> & RestVertices,const TArray<Chaos::TVector<Chaos::FRealSingle,3>> & CurrVertices)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399865)

<a id="sym-1414952"></a>

## GeometryCollection::Facades::FleshDeformerImpl::GetEmbeddedPosition

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralBindingsFacade.h, строка 43 · prototype

```
FVector3f GeometryCollection::Facades::FleshDeformerImpl::GetEmbeddedPosition(const int32 SurfaceIndex,const TManagedArrayAccessor<FIntVector4> * ParentsArray,const TManagedArrayAccessor<FVector4f> * WeightsArray,const TManagedArrayAccessor<FVector3f> * OffsetArray,const TManagedArray<FVector3f> & RestVertices,const TArray<Chaos::TVector<Chaos::FRealSingle,3>> & CurrVertices)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399866)

Комментарий исходника

```
Evaluate the tetrahedral bindings for \p SurfaceIndex.

\p SurfaceIndex - the bindings index to evaluate.
\p ParentsArray - bindings parents buffer.
\p WeightsArray - bindings weights buffer.
\p OffsetArray - bindings offset buffer.
\p RestVertices - tetrahedral mesh rest points.
\p CurrVertices - tetrahedral mesh current points.
```

<a id="sym-1414953"></a>

## GeometryCollection::Facades::FTetrahedralBindings::FTetrahedralBindings

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralBindingsFacade.h, строка 86 · prototype

```
GeometryCollection::Facades::FTetrahedralBindings::FTetrahedralBindings(FManagedArrayCollection & InSelf)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399867)

Комментарий исходника

```
FSelectionFacade Constuctor
@param VertixDependencyGroup : GroupName the index attribute is dependent on.
```

<a id="sym-1414954"></a>

## GeometryCollection::Facades::FTetrahedralBindings::FTetrahedralBindings

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralBindingsFacade.h, строка 87 · prototype

```
GeometryCollection::Facades::FTetrahedralBindings::FTetrahedralBindings(const FManagedArrayCollection & InSelf)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399868)

<a id="sym-1414955"></a>

## GeometryCollection::Facades::FTetrahedralBindings::~FTetrahedralBindings

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralBindingsFacade.h, строка 88 · prototype

```
GeometryCollection::Facades::FTetrahedralBindings::~FTetrahedralBindings()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399869)

<a id="sym-1414956"></a>

## GeometryCollection::Facades::FTetrahedralBindings::DefineSchema

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralBindingsFacade.h, строка 93 · prototype

```
void GeometryCollection::Facades::FTetrahedralBindings::DefineSchema()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399870)

Комментарий исходника

```
Create the facade schema.
```

<a id="sym-1414957"></a>

## GeometryCollection::Facades::FTetrahedralBindings::IsConst

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralBindingsFacade.h, строка 96 · function

```
bool GeometryCollection::Facades::FTetrahedralBindings::IsConst() const
```

Возвращает результат MeshIdAttribute.IsConst без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–96

```
96 Возвращает MeshIdAttribute.IsConst()
```

<a id="sym-1414958"></a>

## GeometryCollection::Facades::FTetrahedralBindings::IsValid

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralBindingsFacade.h, строка 102 · prototype

```
bool GeometryCollection::Facades::FTetrahedralBindings::IsValid() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399871)

Комментарий исходника

```
Returns \c true if the Facade defined on the collection, and is initialized to
a valid bindings group.
```

<a id="sym-1414959"></a>

## GeometryCollection::Facades::FTetrahedralBindings::GenerateMeshGroupName

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralBindingsFacade.h, строка 108 · prototype

```
FName GeometryCollection::Facades::FTetrahedralBindings::GenerateMeshGroupName(const int32 TetMeshIdx,const FName & MeshId,const int32 LOD)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399872)

Комментарий исходника

```
Given a \p MeshId (by convention \code Mesh->GetPrimaryAssetId() \endcode) and
a Level Of Detail rank, generate the associated bindings group name.
```

<a id="sym-1414960"></a>

## GeometryCollection::Facades::FTetrahedralBindings::GetTetMeshIndex

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralBindingsFacade.h, строка 113 · prototype

```
int32 GeometryCollection::Facades::FTetrahedralBindings::GetTetMeshIndex(const FName & MeshId,const int32 LOD) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399875)

Комментарий исходника

```
For a given \p MeshId and \p LOD, return the associated tetrahedral mesh index.
```

<a id="sym-1414961"></a>

## GeometryCollection::Facades::FTetrahedralBindings::ContainsBindingsGroup

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralBindingsFacade.h, строка 118 · prototype

```
bool GeometryCollection::Facades::FTetrahedralBindings::ContainsBindingsGroup(const int32 TetMeshIdx,const FName & MeshId,const int32 LOD) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399873)

Комментарий исходника

```
Returns \c true if the specified bindings group exists.
```

<a id="sym-1414962"></a>

## GeometryCollection::Facades::FTetrahedralBindings::ContainsBindingsGroup

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralBindingsFacade.h, строка 119 · prototype

```
bool GeometryCollection::Facades::FTetrahedralBindings::ContainsBindingsGroup(const FName & GroupName) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399874)

<a id="sym-1414963"></a>

## GeometryCollection::Facades::FTetrahedralBindings::AddBindingsGroup

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralBindingsFacade.h, строка 124 · prototype

```
void GeometryCollection::Facades::FTetrahedralBindings::AddBindingsGroup(const int32 TetMeshIdx,const FName & MeshId,const int32 LOD)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399876)

Комментарий исходника

```
Create a new bindings group, allocating new arrays.
```

<a id="sym-1414964"></a>

## GeometryCollection::Facades::FTetrahedralBindings::AddBindingsGroup

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralBindingsFacade.h, строка 125 · prototype

```
void GeometryCollection::Facades::FTetrahedralBindings::AddBindingsGroup(const FName & GroupName)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399877)

<a id="sym-1414965"></a>

## GeometryCollection::Facades::FTetrahedralBindings::ReadBindingsGroup

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralBindingsFacade.h, строка 131 · prototype

```
bool GeometryCollection::Facades::FTetrahedralBindings::ReadBindingsGroup(const int32 TetMeshIdx,const FName & MeshId,const int32 LOD)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399878)

Комментарий исходника

```
Initialize local arrays to point at a bindings group associated with \p MeshId 
and \p LOD.  Returns \c false if it doesn't exist.
```

<a id="sym-1414966"></a>

## GeometryCollection::Facades::FTetrahedralBindings::ReadBindingsGroup

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralBindingsFacade.h, строка 132 · prototype

```
bool GeometryCollection::Facades::FTetrahedralBindings::ReadBindingsGroup(const FName & GroupName)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399879)

<a id="sym-1414967"></a>

## GeometryCollection::Facades::FTetrahedralBindings::RemoveBindingsGroup

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralBindingsFacade.h, строка 138 · prototype

```
void GeometryCollection::Facades::FTetrahedralBindings::RemoveBindingsGroup(const int32 TetMeshIdx,const FName & MeshId,const int32 LOD)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399880)

Комментарий исходника

```
Removes a group from the list of bindings groups, removes the bindings arrays 
from the geometry collection, and removes the group if it's empty.
```

<a id="sym-1414968"></a>

## GeometryCollection::Facades::FTetrahedralBindings::RemoveBindingsGroup

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralBindingsFacade.h, строка 139 · prototype

```
void GeometryCollection::Facades::FTetrahedralBindings::RemoveBindingsGroup(const FName & GroupName)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399881)

<a id="sym-1414969"></a>

## GeometryCollection::Facades::FTetrahedralBindings::SetBindingsData

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralBindingsFacade.h, строка 152 · prototype

```
void GeometryCollection::Facades::FTetrahedralBindings::SetBindingsData(const TArray<FIntVector4> & ParentsIn,const TArray<FVector4f> & WeightsIn,const TArray<FVector3f> & OffsetsIn,const TArray<float> & MaskIn)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399882)

Комментарий исходника

```
Authors bindings data.

\p Parents are indicies of vertices; tetrahedron or surface triangle where final 
   elem is \c INDEX_NONE.
\p Weights are barycentric coordinates.
\p Offsets are vectors from the barycentric point to the location, in the case 
   of a surface binding.
\p Mask are per-vertex multipliers on the deformer, 0 for no deformation, 1.0 for 
   full deformation.
```

<a id="sym-1414970"></a>

## GeometryCollection::Facades::FTetrahedralBindings::SetBindingsData

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralBindingsFacade.h, строка 153 · function

```
void GeometryCollection::Facades::FTetrahedralBindings::SetBindingsData(const TArray<FIntVector4> & ParentsIn,const TArray<FVector4f> & WeightsIn,const TArray<FVector3f> & OffsetsIn)
```

AST · строки 153–161

```
155 Объявляет — TArray<float> MaskTmp;
155 Вызывает MaskTmp.SetNum(ParentsIn.Num())
156 Цикл — for (int32 i = 0; i < ParentsIn.Num(); i++)
158   Записывает в MaskTmp[i] значение 1.0
160 Вызывает SetBindingsData(ParentsIn, WeightsIn, OffsetsIn, MaskTmp)
```

<a id="sym-1414971"></a>

## GeometryCollection::Facades::FTetrahedralBindings::GetParentsRO

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralBindingsFacade.h, строка 166 · function

```
const TManagedArrayAccessor<FIntVector4> * GeometryCollection::Facades::FTetrahedralBindings::GetParentsRO() const
```

Возвращает результат Parents.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–166

```
166 Возвращает Parents.Get()
```

<a id="sym-1414972"></a>

## GeometryCollection::Facades::FTetrahedralBindings::GetParents

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralBindingsFacade.h, строка 167 · function

```
TManagedArrayAccessor<FIntVector4> * GeometryCollection::Facades::FTetrahedralBindings::GetParents()
```

AST · строки 167–167

```
167 Вызывает check(!IsConst())
167 Возвращает Parents.Get()
```

<a id="sym-1414973"></a>

## GeometryCollection::Facades::FTetrahedralBindings::GetWeightsRO

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralBindingsFacade.h, строка 171 · function

```
const TManagedArrayAccessor<FVector4f> * GeometryCollection::Facades::FTetrahedralBindings::GetWeightsRO() const
```

Возвращает результат Weights.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–171

```
171 Возвращает Weights.Get()
```

<a id="sym-1414974"></a>

## GeometryCollection::Facades::FTetrahedralBindings::GetWeights

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralBindingsFacade.h, строка 172 · function

```
TManagedArrayAccessor<FVector4f> * GeometryCollection::Facades::FTetrahedralBindings::GetWeights()
```

AST · строки 172–172

```
172 Вызывает check(!IsConst())
172 Возвращает Weights.Get()
```

<a id="sym-1414975"></a>

## GeometryCollection::Facades::FTetrahedralBindings::GetOffsetsRO

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralBindingsFacade.h, строка 176 · function

```
const TManagedArrayAccessor<FVector3f> * GeometryCollection::Facades::FTetrahedralBindings::GetOffsetsRO() const
```

Возвращает результат Offsets.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–176

```
176 Возвращает Offsets.Get()
```

<a id="sym-1414976"></a>

## GeometryCollection::Facades::FTetrahedralBindings::GetOffsets

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralBindingsFacade.h, строка 177 · function

```
TManagedArrayAccessor<FVector3f> * GeometryCollection::Facades::FTetrahedralBindings::GetOffsets()
```

AST · строки 177–177

```
177 Вызывает check(!IsConst())
177 Возвращает Offsets.Get()
```

<a id="sym-1414977"></a>

## GeometryCollection::Facades::FTetrahedralBindings::GetMaskRO

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralBindingsFacade.h, строка 181 · function

```
const TManagedArrayAccessor<float> * GeometryCollection::Facades::FTetrahedralBindings::GetMaskRO() const
```

Возвращает результат Masks.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–181

```
181 Возвращает Masks.Get()
```

<a id="sym-1414978"></a>

## GeometryCollection::Facades::FTetrahedralBindings::GetMask

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralBindingsFacade.h, строка 182 · function

```
TManagedArrayAccessor<float> * GeometryCollection::Facades::FTetrahedralBindings::GetMask()
```

AST · строки 182–182

```
182 Вызывает check(!IsConst())
182 Возвращает Masks.Get()
```

<a id="sym-1414979"></a>

## GeometryCollection::Facades::FTetrahedralBindings::Evaluator::Evaluator

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralBindingsFacade.h, строка 193 · function

```
GeometryCollection::Facades::FTetrahedralBindings::Evaluator::Evaluator(const TManagedArrayAccessor<FIntVector4> * Parents,const TManagedArrayAccessor<FVector4f> * Weights,const TManagedArrayAccessor<FVector3f> * Offsets,const TManagedArray<FVector3f> * RestVertices)
```

AST · строки 193–204

```
198 Инициализирует — : MinIndexValue(TNumericLimits<int32>::Max()) , MaxIndexValue(INDEX_NONE) , ParentsArray(Parents) , WeightsArray(Weights) , OffsetsArray(Offsets) , RestVerticesArray(RestVertices)
204 Пустое тело функции.
```

<a id="sym-1414980"></a>

## GeometryCollection::Facades::FTetrahedralBindings::Evaluator::IsValid

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralBindingsFacade.h, строка 206 · function

```
bool GeometryCollection::Facades::FTetrahedralBindings::Evaluator::IsValid() const
```

AST · строки 206–211

```
208 Возвращает ParentsArray && WeightsArray && OffsetsArray && (ParentsArray->Get().Num()==WeightsArray->Get().Num() && ParentsArray->Get().Num()==OffsetsArray->Get().Num()) && (RestVerticesArray->IsValidIndex(MinIndex()) && RestVerticesArray->IsValidIndex(MaxIndex()))
```

<a id="sym-1414981"></a>

## GeometryCollection::Facades::FTetrahedralBindings::Evaluator::NumVertices

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralBindingsFacade.h, строка 212 · function

```
int32 GeometryCollection::Facades::FTetrahedralBindings::Evaluator::NumVertices() const
```

Возвращает результат ParentsArray->Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–212

```
212 Возвращает ParentsArray->Num()
```

<a id="sym-1414982"></a>

## GeometryCollection::Facades::FTetrahedralBindings::Evaluator::MinIndex

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralBindingsFacade.h, строка 213 · function

```
int32 GeometryCollection::Facades::FTetrahedralBindings::Evaluator::MinIndex() const
```

AST · строки 213–227

```
215 Если (MinIndexValue == TNumericLimits<int32>::Max())
217   Перебор — for (const FIntVector4& Tet : ParentsArray->Get())
219     Объявляет — const int32 IndexEnd = Tet[3] == INDEX_NONE ? 3 : 4;
220     Цикл — for (int32 LocalIdx = 0; LocalIdx < IndexEnd; ++LocalIdx)
222       Записывает в MinIndexValue значение FMath::Min(MinIndexValue, Tet[LocalIdx])
226 Возвращает MinIndexValue
```

<a id="sym-1414983"></a>

## GeometryCollection::Facades::FTetrahedralBindings::Evaluator::MinIndexPosition

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralBindingsFacade.h, строка 228 · function

```
int32 GeometryCollection::Facades::FTetrahedralBindings::Evaluator::MinIndexPosition() const
```

AST · строки 228–246

```
230 Записывает в MinIndexValue значение TNumericLimits<int32>::Max()
231 Объявляет — int32 OutMinIndexPosition = INDEX_NONE;
232 Цикл — for (int32 TetIdx = 0; TetIdx < ParentsArray->Get().Num(); ++TetIdx)
234   Объявляет — const FIntVector4& Tet = ParentsArray->Get()[TetIdx];
235   Объявляет — const int32 IndexEnd = Tet[3] == INDEX_NONE ? 3 : 4;
236   Цикл — for (int32 LocalIdx = 0; LocalIdx < IndexEnd; ++LocalIdx)
238     Если (Tet[LocalIdx] < MinIndexValue)
240       Записывает в MinIndexValue значение FMath::Min(MinIndexValue, Tet[LocalIdx])
241       Записывает в OutMinIndexPosition значение TetIdx
245 Возвращает OutMinIndexPosition
```

<a id="sym-1414984"></a>

## GeometryCollection::Facades::FTetrahedralBindings::Evaluator::MaxIndex

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralBindingsFacade.h, строка 247 · function

```
int32 GeometryCollection::Facades::FTetrahedralBindings::Evaluator::MaxIndex() const
```

AST · строки 247–261

```
249 Если (MaxIndexValue == INDEX_NONE)
251   Перебор — for (const FIntVector4& Tet : ParentsArray->Get())
253     Объявляет — const int32 IndexEnd = Tet[3] == INDEX_NONE ? 3 : 4;
254     Цикл — for (int32 LocalIdx = 0; LocalIdx < IndexEnd; ++LocalIdx)
256       Записывает в MaxIndexValue значение FMath::Max(MaxIndexValue, Tet[LocalIdx])
260 Возвращает MaxIndexValue
```

<a id="sym-1414985"></a>

## GeometryCollection::Facades::FTetrahedralBindings::Evaluator::GetEmbeddedPosition

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralBindingsFacade.h, строка 262 · function

```
FVector3f GeometryCollection::Facades::FTetrahedralBindings::Evaluator::GetEmbeddedPosition(const int32 Index,const TArray<Chaos::TVector<Chaos::FRealSingle,3>> & CurrVertices) const
```

Возвращает результат FleshDeformerImpl::GetEmbeddedPosition с аргументами Index, ParentsArray, WeightsArray, OffsetsArray, *RestVerticesArray, CurrVertices. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 262–265

```
264 Возвращает FleshDeformerImpl::GetEmbeddedPosition(Index, ParentsArray, WeightsArray, OffsetsArray, *RestVerticesArray, CurrVertices)
```

<a id="sym-1414986"></a>

## GeometryCollection::Facades::FTetrahedralBindings::MaskedEvaluator::MaskedEvaluator

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralBindingsFacade.h, строка 285 · function

```
GeometryCollection::Facades::FTetrahedralBindings::MaskedEvaluator::MaskedEvaluator(const TManagedArrayAccessor<FIntVector4> * Parents,const TManagedArrayAccessor<FVector4f> * Weights,const TManagedArrayAccessor<FVector3f> * Offsets,const TManagedArrayAccessor<float> * Masks,const TManagedArray<FVector3f> * RestVertices)
```

AST · строки 285–294

```
291 Инициализирует — : UnmaskedEval(Parents, Weights, Offsets, RestVertices) , ParentsArray(Parents) , MasksArray(Masks)
294 Пустое тело функции.
```

<a id="sym-1414987"></a>

## GeometryCollection::Facades::FTetrahedralBindings::MaskedEvaluator::IsValid

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralBindingsFacade.h, строка 296 · function

```
bool GeometryCollection::Facades::FTetrahedralBindings::MaskedEvaluator::IsValid() const
```

AST · строки 296–296

```
296 Возвращает UnmaskedEval.IsValid() && (ParentsArray->Get().Num() == MasksArray->Get().Num())
```

<a id="sym-1414988"></a>

## GeometryCollection::Facades::FTetrahedralBindings::MaskedEvaluator::NumVertices

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralBindingsFacade.h, строка 297 · function

```
int32 GeometryCollection::Facades::FTetrahedralBindings::MaskedEvaluator::NumVertices() const
```

Возвращает результат UnmaskedEval.NumVertices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 297–297

```
297 Возвращает UnmaskedEval.NumVertices()
```

<a id="sym-1414989"></a>

## GeometryCollection::Facades::FTetrahedralBindings::MaskedEvaluator::MinIndex

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralBindingsFacade.h, строка 298 · function

```
int32 GeometryCollection::Facades::FTetrahedralBindings::MaskedEvaluator::MinIndex() const
```

Возвращает результат UnmaskedEval.MinIndex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 298–298

```
298 Возвращает UnmaskedEval.MinIndex()
```

<a id="sym-1414990"></a>

## GeometryCollection::Facades::FTetrahedralBindings::MaskedEvaluator::MaxIndex

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralBindingsFacade.h, строка 299 · function

```
int32 GeometryCollection::Facades::FTetrahedralBindings::MaskedEvaluator::MaxIndex() const
```

Возвращает результат UnmaskedEval.MaxIndex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 299–299

```
299 Возвращает UnmaskedEval.MaxIndex()
```

<a id="sym-1414991"></a>

## GeometryCollection::Facades::FTetrahedralBindings::MaskedEvaluator::GetEmbeddedPosition

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralBindingsFacade.h, строка 300 · function

```
FVector3f GeometryCollection::Facades::FTetrahedralBindings::MaskedEvaluator::GetEmbeddedPosition(const int32 Index,const FVector3f & RigPosition,const TArray<Chaos::TVector<Chaos::FRealSingle,3>> & CurrVertices) const
```

AST · строки 300–316

```
302 Объявляет — const float Mask = MasksArray->Get()[Index];
303 Если (Mask < 1.0e-6)
305   Возвращает RigPosition
307 Иначе
307   Если (Mask > 1.0 - 1.0e-6)
309     Возвращает UnmaskedEval.GetEmbeddedPosition(Index, CurrVertices)
311   Иначе
313     Объявляет — FVector3f EmbeddedPos = UnmaskedEval.GetEmbeddedPosition(Index, CurrVertices);
314     Возвращает (1.0 - Mask) * RigPosition + Mask * EmbeddedPos
```

<a id="sym-1414992"></a>

## GeometryCollection::Facades::FTetrahedralBindings::InitEvaluator

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralBindingsFacade.h, строка 326 · function

```
TUniquePtr<Evaluator> GeometryCollection::Facades::FTetrahedralBindings::InitEvaluator(const TManagedArray<FVector3f> * RestVertices) const
```

AST · строки 326–329

```
328 Возвращает TUniquePtr<Evaluator>(new Evaluator(Parents.Get(), Weights.Get(), Offsets.Get(), RestVertices))
```

<a id="sym-1414993"></a>

## GeometryCollection::Facades::FTetrahedralBindings::InitMaskedEvaluator

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralBindingsFacade.h, строка 335 · function

```
TUniquePtr<MaskedEvaluator> GeometryCollection::Facades::FTetrahedralBindings::InitMaskedEvaluator(const TManagedArray<FVector3f> * RestVertices) const
```

AST · строки 335–336

```
336 Возвращает TUniquePtr<MaskedEvaluator>(new MaskedEvaluator(Parents.Get(), Weights.Get(), Offsets.Get(), Masks.Get(), RestVertices))
```

<a id="sym-1414994"></a>

## GeometryCollection::Facades::TetrahedralParticleEmbedding::TetrahedralParticleEmbedding

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralFacade.h, строка 15 · function

```
GeometryCollection::Facades::TetrahedralParticleEmbedding::TetrahedralParticleEmbedding(int32 InParticleIndex=INDEX_NONE,int32 InGeometryIndex=INDEX_NONE,int32 InTetrahedronIndex=INDEX_NONE,TArray<float> InBarycentricWeights=TArray<float> ())
```

AST · строки 15–23

```
20 Инициализирует — : ParticleIndex(InParticleIndex) , GeometryIndex(InGeometryIndex) , TetrahedronIndex(InTetrahedronIndex) , BarycentricWeights(InBarycentricWeights)
23 Пустое тело функции.
```

<a id="sym-1414995"></a>

## GeometryCollection::Facades::FTetrahedralFacade::FTetrahedralFacade

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralFacade.h, строка 46 · prototype

```
GeometryCollection::Facades::FTetrahedralFacade::FTetrahedralFacade(FManagedArrayCollection & InSelf)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399883)

Комментарий исходника

```
FSelectionFacade Constuctor
@param VertixDependencyGroup : GroupName the index attribute is dependent on.
```

<a id="sym-1414996"></a>

## GeometryCollection::Facades::FTetrahedralFacade::FTetrahedralFacade

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralFacade.h, строка 47 · prototype

```
GeometryCollection::Facades::FTetrahedralFacade::FTetrahedralFacade(const FManagedArrayCollection & InSelf)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399884)

<a id="sym-1414997"></a>

## GeometryCollection::Facades::FTetrahedralFacade::~FTetrahedralFacade

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralFacade.h, строка 48 · prototype

```
GeometryCollection::Facades::FTetrahedralFacade::~FTetrahedralFacade()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399885)

<a id="sym-1414998"></a>

## GeometryCollection::Facades::FTetrahedralFacade::DefineSchema

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralFacade.h, строка 53 · prototype

```
void GeometryCollection::Facades::FTetrahedralFacade::DefineSchema()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399886)

Комментарий исходника

```
Create the facade schema.
```

<a id="sym-1414999"></a>

## GeometryCollection::Facades::FTetrahedralFacade::IsConst

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralFacade.h, строка 56 · function

```
bool GeometryCollection::Facades::FTetrahedralFacade::IsConst() const
```

Результат определяет оператор == для левого операнда Collection и правого операнда nullptr.

AST · строки 56–56

```
56 Возвращает Collection==nullptr
```

<a id="sym-1415000"></a>

## GeometryCollection::Facades::FTetrahedralFacade::IsValid

Source/Runtime/Experimental/Chaos/Public/GeometryCollection/Facades/CollectionTetrahedralFacade.h, строка 62 · prototype

```
bool GeometryCollection::Facades::FTetrahedralFacade::IsValid() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399887)

Комментарий исходника

```
Returns \c true if the Facade defined on the collection, and is initialized to
a valid bindings group.
```

