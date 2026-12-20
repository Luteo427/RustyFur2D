# Записи 272001–273000

[По модулям](README.md) · [Предыдущий том](symbols-0272.md) · [Следующий том](symbols-0274.md)

<a id="sym-272001"></a>

## UE::Mover::MakeSchedulingInfoForNextFrame

Plugins/Experimental/Mover/Source/Mover/Private/MoverSchedulingUtils.cpp, строка 20 · function

```
FMoverSchedulingInfo UE::Mover::MakeSchedulingInfoForNextFrame(const TScriptInterface<IMoverBackendLiaisonInterface> & Backend,const FMoverTimeStep & TimeStep)
```

AST · строки 20–44

```
22 Объявляет — bool bIsFixedDt = ensure(Backend) ? Backend->IsFixedDt() : false;
24 Если (bIsFixedDt)
26   Объявляет — const int32 CurrentServerFrame = TimeStep.ServerFrame;
27   Объявляет — const int32 ExecutionServerFrame = CurrentServerFrame + 1;
29   Возвращает FMoverSchedulingInfo( /* ServerIssuanceTime = */ FMoverTime(CurrentServerFrame, 0.0), /* ServerExecutionTime = */ FMoverTime(ExecutionServerFrame, 0.0), /* bIsFixedDt = */ bIsFixedDt)
34 Иначе
36   Объявляет — const double CurrentServerTimeMs = TimeStep.BaseSimTimeMs;
37   Объявляет — const double ExecutionServerTimeMs = CurrentServerTimeMs + UE_KINDA_SMALL_NUMBER;
39   Возвращает FMoverSchedulingInfo( /* ServerIssuanceTime = */ FMoverTime(INDEX_NONE, CurrentServerTimeMs), /* ServerExecutionTime = */ FMoverTime(INDEX_NONE, ExecutionServerTimeMs), /* bIsFixedDt = */ bIsFixedDt)
```

<a id="sym-272002"></a>

## UE::Mover::MakeScheduledEffect

Plugins/Experimental/Mover/Source/Mover/Private/MoverSchedulingUtils.cpp, строка 46 · function

```
FScheduledInstantMovementEffect UE::Mover::MakeScheduledEffect(const TScriptInterface<IMoverBackendLiaisonInterface> & Backend,const FMoverTimeStep & TimeStep,TSharedPtr<FInstantMovementEffect> InstantMovementEffect)
```

AST · строки 46–51

```
48 Вызывает ensure(InstantMovementEffect.IsValid())
50 Возвращает FScheduledInstantMovementEffect(MakeSchedulingInfoForScheduledNetworkTime(Backend, TimeStep), InstantMovementEffect)
```

<a id="sym-272003"></a>

## UE::Mover::MakeScheduledEffectForNextFrame

Plugins/Experimental/Mover/Source/Mover/Private/MoverSchedulingUtils.cpp, строка 53 · function

```
FScheduledInstantMovementEffect UE::Mover::MakeScheduledEffectForNextFrame(const TScriptInterface<IMoverBackendLiaisonInterface> & Backend,const FMoverTimeStep & TimeStep,TSharedPtr<FInstantMovementEffect> InstantMovementEffect)
```

AST · строки 53–58

```
55 Вызывает ensure(InstantMovementEffect.IsValid())
57 Возвращает FScheduledInstantMovementEffect(MakeSchedulingInfoForNextFrame(Backend, TimeStep), InstantMovementEffect)
```

<a id="sym-272004"></a>

## UE::Mover::MakeScheduledMove

Plugins/Experimental/Mover/Source/Mover/Private/MoverSchedulingUtils.cpp, строка 60 · function

```
FScheduledLayeredMove UE::Mover::MakeScheduledMove(const TScriptInterface<IMoverBackendLiaisonInterface> & Backend,const FMoverTimeStep & TimeStep,TSharedPtr<FLayeredMoveBase> Move)
```

AST · строки 60–65

```
62 Вызывает ensure(Move.IsValid())
64 Возвращает FScheduledLayeredMove(MakeSchedulingInfoForScheduledNetworkTime(Backend, TimeStep), Move)
```

<a id="sym-272005"></a>

## UE::Mover::MakeScheduledMoveForNextFrame

Plugins/Experimental/Mover/Source/Mover/Private/MoverSchedulingUtils.cpp, строка 67 · function

```
FScheduledLayeredMove UE::Mover::MakeScheduledMoveForNextFrame(const TScriptInterface<IMoverBackendLiaisonInterface> & Backend,const FMoverTimeStep & TimeStep,TSharedPtr<FLayeredMoveBase> Move)
```

AST · строки 67–72

```
69 Вызывает ensure(Move.IsValid())
71 Возвращает FScheduledLayeredMove(MakeSchedulingInfoForNextFrame(Backend, TimeStep), Move)
```

<a id="sym-272006"></a>

## UMoverSimulation::UMoverSimulation

Plugins/Experimental/Mover/Source/Mover/Private/MoverSimulation.cpp, строка 11 · function

```
UMoverSimulation::UMoverSimulation()
```

AST · строки 11–18

```
13 Записывает в Blackboard значение CreateDefaultSubobject<UMoverBlackboard>(TEXT("MoverSimulationBlackboard"))
14 Записывает в RollbackBlackboard значение CreateDefaultSubobject<URollbackBlackboard>(TEXT("MoverSimulationRollbackBlackboard"))
17 Записывает в RollbackBlackboardSimWrapper значение FRollbackBlackboardSimWrapper(*RollbackBlackboard, /*bIsPredictive*/ false)
```

<a id="sym-272007"></a>

## UMoverSimulation::GetBlackboard

Plugins/Experimental/Mover/Source/Mover/Private/MoverSimulation.cpp, строка 20 · function

```
const UMoverBlackboard * UMoverSimulation::GetBlackboard() const
```

AST · строки 20–23

```
22 Возвращает Blackboard
```

<a id="sym-272008"></a>

## UMoverSimulation::GetBlackboard_Mutable

Plugins/Experimental/Mover/Source/Mover/Private/MoverSimulation.cpp, строка 25 · function

```
UMoverBlackboard * UMoverSimulation::GetBlackboard_Mutable()
```

AST · строки 25–28

```
27 Возвращает Blackboard
```

<a id="sym-272009"></a>

## UMoverSimulation::GetRollbackBlackboardSimWrapper

Plugins/Experimental/Mover/Source/Mover/Private/MoverSimulation.cpp, строка 30 · function

```
FRollbackBlackboardSimWrapper UMoverSimulation::GetRollbackBlackboardSimWrapper() const
```

AST · строки 30–33

```
32 Возвращает RollbackBlackboardSimWrapper
```

<a id="sym-272010"></a>

## UMoverSimulation::GetRollbackBlackboardPredictionWrapper

Plugins/Experimental/Mover/Source/Mover/Private/MoverSimulation.cpp, строка 35 · function

```
FRollbackBlackboardSimWrapper UMoverSimulation::GetRollbackBlackboardPredictionWrapper() const
```

Возвращает результат FRollbackBlackboardSimWrapper с аргументами *RollbackBlackboard, /*bIsPredictive*/ true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает FRollbackBlackboardSimWrapper(*RollbackBlackboard, /*bIsPredictive*/ true)
```

<a id="sym-272011"></a>

## UMoverSimulation::QueueLayeredMove

Plugins/Experimental/Mover/Source/Mover/Private/MoverSimulation.cpp, строка 44 · function

```
void UMoverSimulation::QueueLayeredMove(const FScheduledLayeredMove & Move)
```

AST · строки 44–48

```
46 Объявляет — UE::TRWScopeLock Lock(SimQueueLock, SLT_Write);
47 Вызывает QueuedLayeredMoves.Add(Move)
```

<a id="sym-272012"></a>

## UMoverSimulation::QueueInstantMovementEffect

Plugins/Experimental/Mover/Source/Mover/Private/MoverSimulation.cpp, строка 50 · function

```
void UMoverSimulation::QueueInstantMovementEffect(const FScheduledInstantMovementEffect & Effect)
```

AST · строки 50–54

```
52 Объявляет — UE::TRWScopeLock Lock(SimQueueLock, SLT_Write);
53 Вызывает QueuedInstantMovementEffects.Add(Effect)
```

<a id="sym-272013"></a>

## UMoverSimulation::QueueLayeredMoveInstance

Plugins/Experimental/Mover/Source/Mover/Private/MoverSimulation.cpp, строка 56 · function

```
void UMoverSimulation::QueueLayeredMoveInstance(TSharedPtr<FLayeredMoveInstance> MoveInstance)
```

AST · строки 56–60

```
58 Объявляет — UE::TRWScopeLock Lock(SimQueueLock, SLT_Write);
59 Вызывает QueuedLayeredMoveInstances.Add(MoveInstance)
```

<a id="sym-272014"></a>

## UMoverSimulation::ConsumeQueuedLayeredMoves

Plugins/Experimental/Mover/Source/Mover/Private/MoverSimulation.cpp, строка 62 · function

```
TArray<FScheduledLayeredMove> UMoverSimulation::ConsumeQueuedLayeredMoves()
```

AST · строки 62–66

```
64 Объявляет — UE::TRWScopeLock Lock(SimQueueLock, SLT_Write);
65 Возвращает MoveTemp(QueuedLayeredMoves)
```

<a id="sym-272015"></a>

## UMoverSimulation::ConsumeQueuedInstantMovementEffects

Plugins/Experimental/Mover/Source/Mover/Private/MoverSimulation.cpp, строка 68 · function

```
TArray<FScheduledInstantMovementEffect> UMoverSimulation::ConsumeQueuedInstantMovementEffects()
```

AST · строки 68–72

```
70 Объявляет — UE::TRWScopeLock Lock(SimQueueLock, SLT_Write);
71 Возвращает MoveTemp(QueuedInstantMovementEffects)
```

<a id="sym-272016"></a>

## UMoverSimulation::ConsumeQueuedLayeredMoveInstances

Plugins/Experimental/Mover/Source/Mover/Private/MoverSimulation.cpp, строка 74 · function

```
TArray<TSharedPtr<FLayeredMoveInstance>> UMoverSimulation::ConsumeQueuedLayeredMoveInstances()
```

AST · строки 74–78

```
76 Объявляет — UE::TRWScopeLock Lock(SimQueueLock, SLT_Write);
77 Возвращает MoveTemp(QueuedLayeredMoveInstances)
```

<a id="sym-272017"></a>

## FMoverSimulationEventData::GetScriptStruct

Plugins/Experimental/Mover/Source/Mover/Private/MoverSimulationTypes.cpp, строка 31 · function

```
UScriptStruct * FMoverSimulationEventData::GetScriptStruct() const
```

AST · строки 31–35

```
33 Вызывает checkf(false, TEXT("%hs is being called erroneously. This must be overridden in derived types!"), __FUNCTION__)
34 Возвращает FMoverSimulationEventData::StaticStruct()
```

<a id="sym-272018"></a>

## UE::Mover::FSimulationOutputData::Reset

Plugins/Experimental/Mover/Source/Mover/Private/MoverSimulationTypes.cpp, строка 39 · function

```
void UE::Mover::FSimulationOutputData::Reset()
```

AST · строки 39–47

```
41 Вызывает SyncState.Reset()
42 Вызывает LastUsedInputCmd.Reset()
43 Вызывает AdditionalOutputData.Empty()
44 Вызывает Events.Empty()
45 Вызывает InternalGameplayTags.Reset()
46 Записывает в bIsValid значение false
```

<a id="sym-272019"></a>

## UE::Mover::FSimulationOutputData::Interpolate

Plugins/Experimental/Mover/Source/Mover/Private/MoverSimulationTypes.cpp, строка 49 · function

```
void UE::Mover::FSimulationOutputData::Interpolate(const FSimulationOutputData & From,const FSimulationOutputData & To,float Alpha,double SimTimeMs)
```

AST · строки 49–56

```
51 Вызывает SyncState.Interpolate(&From.SyncState, &To.SyncState, Alpha)
52 Вызывает LastUsedInputCmd.Interpolate(&From.LastUsedInputCmd, &To.LastUsedInputCmd, Alpha)
53 Вызывает AdditionalOutputData.Interpolate(From.AdditionalOutputData, To.AdditionalOutputData, Alpha)
54 Записывает в InternalGameplayTags значение From.InternalGameplayTags
55 Вызывает Events.Empty()
```

<a id="sym-272020"></a>

## UE::Mover::FSimulationOutputRecord::FData::Reset

Plugins/Experimental/Mover/Source/Mover/Private/MoverSimulationTypes.cpp, строка 58 · function

```
void UE::Mover::FSimulationOutputRecord::FData::Reset()
```

Границы Ctags · строки 58–62

```
60 Записывает в TimeStep значение FMoverTimeStep()
61 Вызывает SimOutputData.Reset()
```

<a id="sym-272021"></a>

## UE::Mover::FSimulationOutputRecord::Add

Plugins/Experimental/Mover/Source/Mover/Private/MoverSimulationTypes.cpp, строка 64 · function

```
void UE::Mover::FSimulationOutputRecord::Add(const FMoverTimeStep & InTimeStep,const FSimulationOutputData & InData)
```

AST · строки 64–76

```
66 Записывает в CurrentIndex значение (CurrentIndex + 1) % 2
67 Записывает в Data[CurrentIndex] значение { InTimeStep, InData }
70 Перебор — for (TSharedPtr<FMoverSimulationEventData>& Event : Data[CurrentIndex].SimOutputData.Events)
72   Вызывает Events.Add(Event)
74 Вызывает Data[CurrentIndex].SimOutputData.Events.Empty()
75 Операция — NextInterpolatedGeneration++
```

<a id="sym-272022"></a>

## UE::Mover::FSimulationOutputRecord::GetLatest

Plugins/Experimental/Mover/Source/Mover/Private/MoverSimulationTypes.cpp, строка 78 · function

```
const FSimulationOutputData & UE::Mover::FSimulationOutputRecord::GetLatest() const
```

Границы Ctags · строки 78–81

```
80 Возвращает Data[CurrentIndex].SimOutputData
```

<a id="sym-272023"></a>

## UE::Mover::FSimulationOutputRecord::LogTagInterpolate

Plugins/Experimental/Mover/Source/Mover/Private/MoverSimulationTypes.cpp, строка 83 · function

```
void UE::Mover::FSimulationOutputRecord::LogTagInterpolate(uint8 PrevIndex,double AtBaseTimeMs,bool bIsInterpolated) const
```

AST · строки 83–105

```
85 Если (!MoverCVars::bEnableGameplayTagLog)
87   Завершает вызов без значения
90 Вызывает MOVER_TAG_LOG(LogMover, "[GT:Interpolate] Actor=%s Role=%s Frame=%d..%d TimeMs=%.3f IsInterpolated=%d PrevIsResim=%d CurrIsResim=%d | PendingEvents=%d", *DebugOwnerName, *DebugOwnerRole, Data[PrevIndex].TimeStep.ServerFrame, Data[CurrentIndex].TimeStep.ServerFrame, AtBaseTimeMs, (int32)bIsInterpolated, (int32)Data[PrevIndex].TimeStep.bIsResimulating, (int32)Data[CurrentIndex].TimeStep.bIsResimulating, Events.Num())
93 Перебор — for (const TSharedPtr<FMoverSimulationEventData>& PendingEvt : Events)
95   Если (!PendingEvt.IsValid())
97     Переходит к следующей итерации — continue;
99   Если (const FMoverGameplayTagChangeEventData* TagEvt = PendingEvt->CastTo<FMoverGameplayTagChangeEventData>())
101     Вызывает MOVER_TAG_LOG(LogMover, "[GT:Interpolate:PendingEvent] Actor=%s Role=%s Frame=%d TimeMs=%.3f IsResim=%d IsRollback=%d Tag=%s Change=%s", *DebugOwnerName, *DebugOwnerRole, PendingEvt->Context.ServerFrame, PendingEvt->Context.EventTimeMs, (int32)PendingEvt->Context.bIsDuringResimulation, (int32)PendingEvt->Context.bIsCausedByRollback, *TagEvt->Tag.ToString(), TagEvt->bWasAdded ? TEXT("Added") : TEXT("Removed"))
```

<a id="sym-272024"></a>

## UE::Mover::FSimulationOutputRecord::CreateInterpolatedResult

Plugins/Experimental/Mover/Source/Mover/Private/MoverSimulationTypes.cpp, строка 107 · function

```
void UE::Mover::FSimulationOutputRecord::CreateInterpolatedResult(double AtBaseTimeMs,FMoverTimeStep & OutTimeStep,FSimulationOutputData & OutData)
```

AST · строки 107–206

```
109 Объявляет — const uint8 PrevIndex = (CurrentIndex + 1) % 2;
110 Объявляет — const double PrevTimeMs = Data[PrevIndex].TimeStep.BaseSimTimeMs;
111 Объявляет — const double CurrTimeMs = Data[CurrentIndex].TimeStep.BaseSimTimeMs;
113 Объявляет — bool bIsInterpolated = false;
115 Если (FMath::IsNearlyEqual(PrevTimeMs, CurrTimeMs) || (AtBaseTimeMs >= CurrTimeMs))
117   Записывает в OutData значение Data[CurrentIndex].SimOutputData
118   Записывает в OutTimeStep значение Data[CurrentIndex].TimeStep
120 Иначе
120   Если (AtBaseTimeMs <= PrevTimeMs)
122     Записывает в OutData значение Data[PrevIndex].SimOutputData
123     Записывает в OutTimeStep значение Data[PrevIndex].TimeStep
125   Иначе
127     Объявляет — const float Alpha = FMath::Clamp((AtBaseTimeMs - PrevTimeMs) / (CurrTimeMs - PrevTimeMs), 0.0f, 1.0f);
128     Вызывает OutData.Interpolate(Data[PrevIndex].SimOutputData, Data[CurrentIndex].SimOutputData, Alpha, AtBaseTimeMs)
129     Записывает в OutTimeStep значение Data[PrevIndex].TimeStep
130     Записывает в bIsInterpolated значение true
133 Записывает в OutTimeStep.BaseSimTimeMs значение AtBaseTimeMs
136 Вызывает LogTagInterpolate(PrevIndex, AtBaseTimeMs, bIsInterpolated)
147 Если (bIsInterpolated && LastInterpolatedGeneration == NextInterpolatedGeneration)
149   Записывает в OutData.InternalGameplayTags значение LastInterpolatedTags
152 Перебор — for (TSharedPtr<FMoverSimulationEventData>& Event : Events)
154   Если (!Event.IsValid())
156     Переходит к следующей итерации — continue;
159   Если (Event->Context.EventTimeMs <= AtBaseTimeMs)
161     Если (bIsInterpolated && Event->Context.EventTimeMs > PrevTimeMs)
163       Если (const FMoverGameplayTagChangeEventData* TagStateChangeEvent = Event->CastTo<FMoverGameplayTagChangeEventData>())
165         Если (TagStateChangeEvent->bWasAdded)
167           Вызывает UE_CLOGF(OutData.InternalGameplayTags.HasTagExact(TagStateChangeEvent->Tag), LogMover, Verbose, "Interpolated gameplay tag add for '%ls' but tag is already present in the From snapshot - possible drift between recorded tag snapshot and event log", *TagStateChangeEvent->Tag.ToString())
171           Вызывает OutData.InternalGameplayTags.AddTag(TagStateChangeEvent->Tag)
173         Иначе
175           Вызывает UE_CLOGF(!OutData.InternalGameplayTags.HasTagExact(TagStateChangeEvent->Tag), LogMover, Verbose, "Interpolated gameplay tag remove for '%ls' but tag is not present in the From snapshot - possible drift between recorded tag snapshot and event log", *TagStateChangeEvent->Tag.ToString())
179           Вызывает OutData.InternalGameplayTags.RemoveTag(TagStateChangeEvent->Tag)
184     Если (const FMoverGameplayTagChangeEventData* TagDispatch = Event->CastTo<FMoverGameplayTagChangeEventData>())
186       Вызывает MOVER_TAG_LOG(LogMover, "[GT:Interpolate:TagEventOutput] Actor=%s Role=%s Frame=%d TimeMs=%.3f Tag=%s Change=%s InternalTags=[%s]", *DebugOwnerName, *DebugOwnerRole, Event->Context.ServerFrame, Event->Context.EventTimeMs, *TagDispatch->Tag.ToString(), TagDispatch->bWasAdded ? TEXT("Added") : TEXT("Removed"), *OutData.InternalGameplayTags.ToStringSimple())
190     Вызывает OutData.Events.Add(MoveTemp(Event))
194 Вызывает Events.RemoveAll([](const TSharedPtr<FMoverSimulationEventData> Event) { return !Event.IsValid(); })
198 Если (bIsInterpolated)
200   Вызывает MOVER_TAG_LOG(LogMover, "[GT:Interpolate:TagState] Actor=%s Role=%s Frame=%d..%d TimeMs=%.3f PrevTags=[%s] InternalTags=[%s]", *DebugOwnerName, *DebugOwnerRole, Data[PrevIndex].TimeStep.ServerFrame, Data[CurrentIndex].TimeStep.ServerFrame, AtBaseTimeMs, *LastInterpolatedTags.ToStringSimple(), *OutData.InternalGameplayTags.ToStringSimple())
203   Записывает в LastInterpolatedGeneration значение NextInterpolatedGeneration
204   Записывает в LastInterpolatedTags значение OutData.InternalGameplayTags
```

<a id="sym-272025"></a>

## UE::Mover::FSimulationOutputRecord::CreateInterpolatedResult::__anonffea39e10102

Plugins/Experimental/Mover/Source/Mover/Private/MoverSimulationTypes.cpp, строка 194 · function

```
UE::Mover::FSimulationOutputRecord::CreateInterpolatedResult::__anonffea39e10102(const TSharedPtr<FMoverSimulationEventData> Event)
```

Лямбда AST · строки 194–196

```
194 Захват лямбды — []
195 Возвращает !Event.IsValid()
```

<a id="sym-272026"></a>

## UE::Mover::FSimulationOutputRecord::Clear

Plugins/Experimental/Mover/Source/Mover/Private/MoverSimulationTypes.cpp, строка 208 · function

```
void UE::Mover::FSimulationOutputRecord::Clear()
```

AST · строки 208–216

```
210 Записывает в CurrentIndex значение 1
211 Вызывает Data[0].Reset()
212 Вызывает Data[1].Reset()
213 Вызывает Events.Empty()
214 Записывает в LastInterpolatedGeneration значение INDEX_NONE
215 Вызывает LastInterpolatedTags.Reset()
```

<a id="sym-272027"></a>

## UE::Mover::FSimulationOutputRecord::PruneEventsFromFrame

Plugins/Experimental/Mover/Source/Mover/Private/MoverSimulationTypes.cpp, строка 218 · function

```
void UE::Mover::FSimulationOutputRecord::PruneEventsFromFrame(int32 FromServerFrame)
```

AST · строки 218–224

```
220 Вызывает Events.RemoveAll([FromServerFrame](const TSharedPtr<FMoverSimulationEventData>& Event) { return Event.IsValid() && Event->Context.ServerFrame >= FromServerFrame; })
```

<a id="sym-272028"></a>

## UE::Mover::FSimulationOutputRecord::PruneEventsFromFrame::__anonffea39e10202

Plugins/Experimental/Mover/Source/Mover/Private/MoverSimulationTypes.cpp, строка 221 · function

```
UE::Mover::FSimulationOutputRecord::PruneEventsFromFrame::__anonffea39e10202(const TSharedPtr<FMoverSimulationEventData>& Event)
```

Лямбда AST · строки 221–223

```
220 Захват лямбды — [FromServerFrame]
222 Возвращает Event.IsValid() && Event->Context.ServerFrame >= FromServerFrame
```

<a id="sym-272029"></a>

## FMoverOnImpactParams::FMoverOnImpactParams

Plugins/Experimental/Mover/Source/Mover/Private/MoverTypes.cpp, строка 29 · function

```
Mover_DisableLanding,"Mover.DisableLanding","Default Mover state flag indicating the transition to landing is not allowed." FMoverOnImpactParams::FMoverOnImpactParams()
```

AST · строки 29–32

```
30 Инициализирует — : AttemptedMoveDelta(0)
31 Пустое тело функции.
```

<a id="sym-272030"></a>

## FMoverOnImpactParams::FMoverOnImpactParams

Plugins/Experimental/Mover/Source/Mover/Private/MoverTypes.cpp, строка 34 · function

```
FMoverOnImpactParams::FMoverOnImpactParams(const FName & ModeName,const FHitResult & Hit,const FVector & Delta)
```

AST · строки 34–39

```
35 Инициализирует — : MovementModeName(ModeName) , HitResult(Hit) , AttemptedMoveDelta(Delta)
38 Пустое тело функции.
```

<a id="sym-272031"></a>

## FMoverEventContext::FMoverEventContext

Plugins/Experimental/Mover/Source/Mover/Private/MoverTypes.cpp, строка 41 · function

```
FMoverEventContext::FMoverEventContext()
```

AST · строки 41–43

```
42 Пустое тело функции.
```

<a id="sym-272032"></a>

## FMoverEventContext::FMoverEventContext

Plugins/Experimental/Mover/Source/Mover/Private/MoverTypes.cpp, строка 45 · function

```
FMoverEventContext::FMoverEventContext(const FMoverTimeStep & InEventTime)
```

AST · строки 45–50

```
46 Инициализирует — : EventTimeMs(InEventTime.BaseSimTimeMs) , ServerFrame(InEventTime.ServerFrame) , bIsDuringResimulation(InEventTime.bIsResimulating)
49 Пустое тело функции.
```

<a id="sym-272033"></a>

## FMoverDataStructBase::FMoverDataStructBase

Plugins/Experimental/Mover/Source/Mover/Private/MoverTypes.cpp, строка 52 · function

```
FMoverDataStructBase::FMoverDataStructBase()
```

AST · строки 52–54

```
53 Пустое тело функции.
```

<a id="sym-272034"></a>

## FMoverDataStructBase::Clone

Plugins/Experimental/Mover/Source/Mover/Private/MoverTypes.cpp, строка 56 · function

```
FMoverDataStructBase * FMoverDataStructBase::Clone() const
```

AST · строки 56–61

```
59 Вызывает checkf(false, TEXT("%hs is being called erroneously on [%s]. This must be overridden in derived types!"), __FUNCTION__, *GetScriptStruct()->GetName())
60 Возвращает nullptr
```

<a id="sym-272035"></a>

## FMoverDataStructBase::GetScriptStruct

Plugins/Experimental/Mover/Source/Mover/Private/MoverTypes.cpp, строка 63 · function

```
UScriptStruct * FMoverDataStructBase::GetScriptStruct() const
```

AST · строки 63–67

```
65 Вызывает checkf(false, TEXT("%hs is being called erroneously. This must be overridden in derived types!"), __FUNCTION__)
66 Возвращает FMoverDataStructBase::StaticStruct()
```

<a id="sym-272036"></a>

## FMoverDataStructBase::ShouldReconcile

Plugins/Experimental/Mover/Source/Mover/Private/MoverTypes.cpp, строка 69 · function

```
bool FMoverDataStructBase::ShouldReconcile(const FMoverDataStructBase & AuthorityState) const
```

AST · строки 69–74

```
71 Вызывает checkf(false, TEXT("%hs is being called erroneously on [%s]. This must be overridden in derived types that comprise STATE data (sync/aux) " "or INPUT data for use with physics-based movement"), __FUNCTION__, *GetScriptStruct()->GetName())
73 Возвращает false
```

<a id="sym-272037"></a>

## FMoverDataStructBase::Interpolate

Plugins/Experimental/Mover/Source/Mover/Private/MoverTypes.cpp, строка 76 · function

```
void FMoverDataStructBase::Interpolate(const FMoverDataStructBase & From,const FMoverDataStructBase & To,float Pct)
```

AST · строки 76–80

```
78 Вызывает checkf(false, TEXT("%hs is being called erroneously on [%s]. This must be overridden in derived types that comprise STATE data (sync/aux) " "or INPUT data for use with physics-based movement"), __FUNCTION__, *GetScriptStruct()->GetName())
```

<a id="sym-272038"></a>

## FMoverDataStructBase::Merge

Plugins/Experimental/Mover/Source/Mover/Private/MoverTypes.cpp, строка 82 · function

```
void FMoverDataStructBase::Merge(const FMoverDataStructBase & From)
```

AST · строки 82–86

```
84 Вызывает checkf(false, TEXT("%hs is being called erroneously on [%s]. This must be overridden in derived types that comprise INPUT data for use with physics-based movement"), __FUNCTION__, *GetScriptStruct()->GetName())
```

<a id="sym-272039"></a>

## FMoverDataStructBase::GetDataScriptStruct

Plugins/Experimental/Mover/Source/Mover/Private/MoverTypes.cpp, строка 88 · function

```
const UScriptStruct * FMoverDataStructBase::GetDataScriptStruct() const
```

Возвращает результат GetScriptStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает GetScriptStruct()
```

<a id="sym-272040"></a>

## FMoverDataCollection::FMoverDataCollection

Plugins/Experimental/Mover/Source/Mover/Private/MoverTypes.cpp, строка 94 · function

```
FMoverDataCollection::FMoverDataCollection()
```

AST · строки 94–96

```
95 Пустое тело функции.
```

<a id="sym-272041"></a>

## FMoverDataCollection::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Private/MoverTypes.cpp, строка 98 · function

```
bool FMoverDataCollection::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 98–110

```
100 Вызывает NetSerializeDataArray(Ar, Map, DataArray)
102 Если (Ar.IsError())
104   Записывает в bOutSuccess значение false
105   Возвращает false
108 Записывает в bOutSuccess значение true
109 Возвращает true
```

<a id="sym-272042"></a>

## FMoverDataDeleter::operator ()

Plugins/Experimental/Mover/Source/Mover/Private/MoverTypes.cpp, строка 114 · function

```
void FMoverDataDeleter::operator ()(FMoverDataStructBase * Object) const
```

AST · строки 114–121

```
116 Вызывает check(Object)
117 Объявляет — UScriptStruct* ScriptStruct = Object->GetScriptStruct();
118 Вызывает check(ScriptStruct)
119 Вызывает ScriptStruct->DestroyStruct(Object)
120 Вызывает FMemory::Free(Object)
```

<a id="sym-272043"></a>

## FMoverDataCollection::SerializeDebugData

Plugins/Experimental/Mover/Source/Mover/Private/MoverTypes.cpp, строка 124 · function

```
bool FMoverDataCollection::SerializeDebugData(FArchive & Ar)
```

AST · строки 124–173

```
129 Объявляет — int32 NumDataStructs;
130 Если (Ar.IsLoading())
132   Операция — Ar << NumDataStructs
133   Вызывает DataArray.SetNumZeroed(NumDataStructs)
135 Иначе
137   Записывает в NumDataStructs значение DataArray.Num()
138   Операция — Ar << NumDataStructs
141 Если (Ar.IsLoading())
143   Вызывает DataArray.Empty()
144   Цикл — for (int32 i = 0; i < NumDataStructs && !Ar.IsError(); ++i)
146     Объявляет — FString StructName;
147     Операция — Ar << StructName
148     Если (UScriptStruct* MoveDataStruct = Cast<UScriptStruct>(FindObject<UStruct>(nullptr, *StructName)))
150       Объявляет — FMoverDataStructBase* NewMoverData = AddDataByType(MoveDataStruct);
151       Вызывает MoveDataStruct->SerializeBin(Ar, NewMoverData)
155 Иначе
157   Цикл — for (int32 i = 0; i < DataArray.Num() && !Ar.IsError(); ++i)
159     Объявляет — FMoverDataStructBase* MoveDataStruct = DataArray[i].Get();
160     Если (MoveDataStruct)
163       Объявляет — FString FullStructName = MoveDataStruct->GetScriptStruct()->GetFullName(nullptr);
165       Объявляет — FString StructName = FullStructName.RightChop(13);
166       Операция — Ar << StructName
167       Вызывает MoveDataStruct->GetScriptStruct()->SerializeBin(Ar, MoveDataStruct)
172 Возвращает true
```

<a id="sym-272044"></a>

## FMoverDataCollection::operator =

Plugins/Experimental/Mover/Source/Mover/Private/MoverTypes.cpp, строка 175 · function

```
FMoverDataCollection & FMoverDataCollection::operator =(const FMoverDataCollection & Other)
```

Границы Ctags · строки 175–231

```
178 Если (this != &Other)
180   Объявляет — bool bCanCopyInPlace = (UE::Mover::DisableDataCopyInPlace == 0 && DataArray.Num() == Other.DataArray.Num());
181   Если (bCanCopyInPlace)
184     Цикл — for (int32 i = 0; i < DataArray.Num(); ++i)
186       Если (FMoverDataStructBase* SrcData = Other.DataArray[i].Get())
188         Объявляет — FMoverDataStructBase* DestData = DataArray[i].Get();
189         Объявляет — UScriptStruct* SourceStruct = SrcData->GetScriptStruct();
191         Если (DestData && SourceStruct == DestData->GetScriptStruct())
194           Вызывает SourceStruct->CopyScriptStruct(DestData, SrcData, 1)
196         Иначе
199           Записывает в DataArray[i] значение TSharedPtr<FMoverDataStructBase>(SrcData->Clone())
202       Иначе
205         Записывает в bCanCopyInPlace значение false
206         Выходит из ближайшего цикла или switch — break;
211   Если (!bCanCopyInPlace)
214     Вызывает DataArray.Empty(Other.DataArray.Num())
215     Цикл — for (int i = 0; i < Other.DataArray.Num(); ++i)
217       Если (Other.DataArray[i].IsValid())
219         Объявляет — FMoverDataStructBase* CopyOfSourcePtr = Other.DataArray[i]->Clone();
220         Вызывает DataArray.Add(TSharedPtr<FMoverDataStructBase>(CopyOfSourcePtr))
222       Иначе
224         Вызывает UE_LOGF(LogMover, Warning, "FMoverDataCollection::operator= trying to copy invalid Other DataArray element")
230 Возвращает *this
```

<a id="sym-272045"></a>

## FMoverDataCollection::operator ==

Plugins/Experimental/Mover/Source/Mover/Private/MoverTypes.cpp, строка 233 · function

```
bool FMoverDataCollection::operator ==(const FMoverDataCollection & Other) const
```

AST · строки 233–261

```
236 Если (DataArray.Num() != Other.DataArray.Num())
238   Возвращает false
241 Цикл — for (int32 i = 0; i < DataArray.Num(); ++i)
243   Если (DataArray[i].IsValid() == Other.DataArray[i].IsValid())
245     Если (DataArray[i].IsValid())
254   Иначе
256     Возвращает false
260 Возвращает true
```

<a id="sym-272046"></a>

## FMoverDataCollection::operator !=

Plugins/Experimental/Mover/Source/Mover/Private/MoverTypes.cpp, строка 263 · function

```
bool FMoverDataCollection::operator !=(const FMoverDataCollection & Other) const
```

AST · строки 263–266

```
265 Возвращает !(FMoverDataCollection::operator==(Other))
```

<a id="sym-272047"></a>

## FMoverDataCollection::ShouldReconcile

Plugins/Experimental/Mover/Source/Mover/Private/MoverTypes.cpp, строка 269 · function

```
bool FMoverDataCollection::ShouldReconcile(const FMoverDataCollection & Other) const
```

AST · строки 269–291

```
272 Если (DataArray.Num() != Other.DataArray.Num())
274   Возвращает true
277 Цикл — for (int32 i = 0; i < DataArray.Num(); ++i)
279   Объявляет — const FMoverDataStructBase* DataElement = DataArray[i].Get();
280   Объявляет — const FMoverDataStructBase* OtherDataElement = Other.FindDataByType(DataElement->GetDataScriptStruct());
283   Если (OtherDataElement == nullptr || DataElement->ShouldReconcile(*OtherDataElement))
286     Возвращает true
290 Возвращает false
```

<a id="sym-272048"></a>

## FMoverDataCollection::Interpolate

Plugins/Experimental/Mover/Source/Mover/Private/MoverTypes.cpp, строка 293 · function

```
void FMoverDataCollection::Interpolate(const FMoverDataCollection & From,const FMoverDataCollection & To,float Pct)
```

AST · строки 293–323

```
296 Объявляет — TSet<TObjectKey<UScriptStruct>> AddedDataTypes;
299 Перебор — for (const TSharedPtr<FMoverDataStructBase>& FromElement : From.DataArray)
301   Вызывает AddedDataTypes.Add(FromElement->GetDataScriptStruct())
303   Если (const FMoverDataStructBase* ToElement = To.FindDataByType(FromElement->GetDataScriptStruct()))
305     Объявляет — FMoverDataStructBase* InterpElement = FindOrAddDataByType(FromElement->GetDataScriptStruct());
306     Вызывает InterpElement->Interpolate(*FromElement, *ToElement, Pct)
308   Иначе
311     Вызывает AddDataByCopy(FromElement.Get())
316 Перебор — for (const TSharedPtr<FMoverDataStructBase>& ToElement : To.DataArray)
318   Если (!AddedDataTypes.Contains(ToElement->GetDataScriptStruct()))
320     Вызывает AddDataByCopy(ToElement.Get())
```

<a id="sym-272049"></a>

## FMoverDataCollection::Merge

Plugins/Experimental/Mover/Source/Mover/Private/MoverTypes.cpp, строка 325 · function

```
void FMoverDataCollection::Merge(const FMoverDataCollection & From)
```

AST · строки 325–339

```
327 Перебор — for (const TSharedPtr<FMoverDataStructBase>& FromElement : From.DataArray)
329   Если (FMoverDataStructBase* ExistingElement = FindDataByType(FromElement->GetDataScriptStruct()))
331     Вызывает ExistingElement->Merge(*FromElement)
333   Иначе
336     Вызывает AddDataByCopy(FromElement.Get())
```

<a id="sym-272050"></a>

## FMoverDataCollection::Decay

Plugins/Experimental/Mover/Source/Mover/Private/MoverTypes.cpp, строка 341 · function

```
void FMoverDataCollection::Decay(float DecayAmount)
```

AST · строки 341–347

```
343 Перебор — for (const TSharedPtr<FMoverDataStructBase>& Element : DataArray)
345   Вызывает Element->Decay(DecayAmount)
```

<a id="sym-272051"></a>

## FMoverDataCollection::HasSameContents

Plugins/Experimental/Mover/Source/Mover/Private/MoverTypes.cpp, строка 350 · function

```
bool FMoverDataCollection::HasSameContents(const FMoverDataCollection & Other) const
```

AST · строки 350–366

```
352 Если (DataArray.Num() != Other.DataArray.Num())
354   Возвращает false
357 Цикл — for (int32 i = 0; i < DataArray.Num(); ++i)
359   Если (DataArray[i]->GetDataScriptStruct() != Other.DataArray[i]->GetDataScriptStruct())
361     Возвращает false
365 Возвращает true
```

<a id="sym-272052"></a>

## FMoverDataCollection::AddStructReferencedObjects

Plugins/Experimental/Mover/Source/Mover/Private/MoverTypes.cpp, строка 368 · function

```
void FMoverDataCollection::AddStructReferencedObjects(FReferenceCollector & Collector) const
```

AST · строки 368–377

```
370 Перебор — for (const TSharedPtr<FMoverDataStructBase>& Data : DataArray)
372   Если (Data.IsValid())
374     Вызывает Data->AddReferencedObjects(Collector)
```

<a id="sym-272053"></a>

## FMoverDataCollection::ToString

Plugins/Experimental/Mover/Source/Mover/Private/MoverTypes.cpp, строка 379 · function

```
void FMoverDataCollection::ToString(FAnsiStringBuilderBase & Out) const
```

AST · строки 379–390

```
381 Перебор — for (const TSharedPtr<FMoverDataStructBase>& Data : DataArray)
383   Если (Data.IsValid())
385     Объявляет — UScriptStruct* Struct = Data->GetScriptStruct();
386     Вызывает Out.Appendf("\n[%s]\n", TCHAR_TO_ANSI(*Struct->GetName()))
387     Вызывает Data->ToString(Out)
```

<a id="sym-272054"></a>

## FMoverDataCollection::GetCollectionDataIterator

Plugins/Experimental/Mover/Source/Mover/Private/MoverTypes.cpp, строка 392 · function

```
TArray<TSharedPtr<FMoverDataStructBase>>::TConstIterator FMoverDataCollection::GetCollectionDataIterator() const
```

Возвращает результат DataArray.CreateConstIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 392–395

```
394 Возвращает DataArray.CreateConstIterator()
```

<a id="sym-272055"></a>

## FMoverDataCollection::CreateDataByType

Plugins/Experimental/Mover/Source/Mover/Private/MoverTypes.cpp, строка 398 · function

```
TSharedPtr<FMoverDataStructBase> FMoverDataCollection::CreateDataByType(const UScriptStruct * DataStructType)
```

AST · строки 398–406

```
400 Вызывает check(DataStructType->IsChildOf(FMoverDataStructBase::StaticStruct()))
402 Объявляет — FMoverDataStructBase* NewDataBlock = (FMoverDataStructBase*)FMemory::Malloc(DataStructType->GetCppStructOps()->GetSize());
403 Вызывает DataStructType->InitializeStruct(NewDataBlock)
405 Возвращает TSharedPtr<FMoverDataStructBase>(NewDataBlock, FMoverDataDeleter())
```

<a id="sym-272056"></a>

## FMoverDataCollection::AddDataByType

Plugins/Experimental/Mover/Source/Mover/Private/MoverTypes.cpp, строка 409 · function

```
FMoverDataStructBase * FMoverDataCollection::AddDataByType(const UScriptStruct * DataStructType)
```

AST · строки 409–430

```
411 Если (ensure(!FindDataByType(DataStructType)))
413   Объявляет — TSharedPtr<FMoverDataStructBase> NewDataInstance;
415   Если (DataStructType->IsA<UUserDefinedStruct>())
417     Записывает в NewDataInstance значение CreateDataByType(FMoverUserDefinedDataStruct::StaticStruct())
418     Вызывает static_cast<FMoverUserDefinedDataStruct*>(NewDataInstance.Get())->StructInstance.InitializeAs(DataStructType)
420   Иначе
422     Записывает в NewDataInstance значение CreateDataByType(DataStructType)
425   Вызывает DataArray.Add(NewDataInstance)
426   Возвращает NewDataInstance.Get()
429 Возвращает nullptr
```

<a id="sym-272057"></a>

## FMoverDataCollection::AddOrOverwriteData

Plugins/Experimental/Mover/Source/Mover/Private/MoverTypes.cpp, строка 433 · function

```
void FMoverDataCollection::AddOrOverwriteData(const TSharedPtr<FMoverDataStructBase> DataInstance)
```

AST · строки 433–437

```
435 Вызывает RemoveDataByType(DataInstance->GetDataScriptStruct())
436 Вызывает DataArray.Add(DataInstance)
```

<a id="sym-272058"></a>

## FMoverDataCollection::AddDataByCopy

Plugins/Experimental/Mover/Source/Mover/Private/MoverTypes.cpp, строка 440 · function

```
void FMoverDataCollection::AddDataByCopy(const FMoverDataStructBase * DataInstanceToCopy)
```

AST · строки 440–456

```
442 Вызывает check(DataInstanceToCopy)
444 Объявляет — const UScriptStruct* TypeToMatch = DataInstanceToCopy->GetDataScriptStruct();
446 Если (FMoverDataStructBase* ExistingMatchingData = FindDataByType(TypeToMatch))
449   Объявляет — const UScriptStruct* MoverDataTypeToCopy = DataInstanceToCopy->GetScriptStruct();
450   Вызывает MoverDataTypeToCopy->CopyScriptStruct(ExistingMatchingData, DataInstanceToCopy, 1)
452 Иначе
454   Вызывает DataArray.Add(TSharedPtr<FMoverDataStructBase>(DataInstanceToCopy->Clone()))
```

<a id="sym-272059"></a>

## FMoverDataCollection::FindDataByType

Plugins/Experimental/Mover/Source/Mover/Private/MoverTypes.cpp, строка 459 · function

```
FMoverDataStructBase * FMoverDataCollection::FindDataByType(const UScriptStruct * DataStructType) const
```

AST · строки 459–476

```
461 Перебор — for (const TSharedPtr<FMoverDataStructBase>& Data : DataArray)
463   Объявляет — const UStruct* CandidateStruct = Data->GetDataScriptStruct();
464   Цикл с условием — while (CandidateStruct)
466     Если (DataStructType == CandidateStruct)
468       Возвращает Data.Get()
471     Записывает в CandidateStruct значение CandidateStruct->GetSuperStruct()
475 Возвращает nullptr
```

<a id="sym-272060"></a>

## FMoverDataCollection::FindOrAddDataByType

Plugins/Experimental/Mover/Source/Mover/Private/MoverTypes.cpp, строка 479 · function

```
FMoverDataStructBase * FMoverDataCollection::FindOrAddDataByType(const UScriptStruct * DataStructType)
```

AST · строки 479–487

```
481 Если (FMoverDataStructBase* ExistingData = FindDataByType(DataStructType))
483   Возвращает ExistingData
486 Возвращает AddDataByType(DataStructType)
```

<a id="sym-272061"></a>

## FMoverDataCollection::RemoveDataByType

Plugins/Experimental/Mover/Source/Mover/Private/MoverTypes.cpp, строка 490 · function

```
bool FMoverDataCollection::RemoveDataByType(const UScriptStruct * DataStructType)
```

AST · строки 490–516

```
492 Объявляет — int32 IndexToRemove = -1;
494 Цикл — for (int32 i=0; i < DataArray.Num() && IndexToRemove < 0; ++i)
496   Объявляет — const UStruct* CandidateStruct = DataArray[i]->GetDataScriptStruct();
497   Цикл с условием — while (CandidateStruct)
499     Если (DataStructType == CandidateStruct)
501       Записывает в IndexToRemove значение i
502       Выходит из ближайшего цикла или switch — break;
505     Записывает в CandidateStruct значение CandidateStruct->GetSuperStruct()
509 Если (IndexToRemove >= 0)
511   Вызывает DataArray.RemoveAt(IndexToRemove)
512   Возвращает true
515 Возвращает false
```

<a id="sym-272062"></a>

## FMoverDataCollection::NetSerializeDataArray

Plugins/Experimental/Mover/Source/Mover/Private/MoverTypes.cpp, строка 519 · function

```
void FMoverDataCollection::NetSerializeDataArray(FArchive & Ar,UPackageMap * Map,TArray<TSharedPtr<FMoverDataStructBase>> & DataArray)
```

AST · строки 519–606

```
521 Объявляет — uint8 NumDataStructsToSerialize;
522 Если (Ar.IsSaving())
524   Записывает в NumDataStructsToSerialize значение DataArray.Num()
527 Операция — Ar << NumDataStructsToSerialize
529 Если (Ar.IsLoading())
531   Вызывает DataArray.SetNumZeroed(NumDataStructsToSerialize)
534 Цикл — for (int32 i = 0; i < NumDataStructsToSerialize && !Ar.IsError(); ++i)
536   Объявляет — TCheckedObjPtr<UScriptStruct> ScriptStruct = DataArray[i].IsValid() ? DataArray[i]->GetScriptStruct() : nullptr;
537   Объявляет — UScriptStruct* ScriptStructLocal = ScriptStruct.Get();
539   Операция — Ar << ScriptStruct
541   Если (ScriptStruct.IsValid())
548     Объявляет — bool bIsDerivedFromBase = false;
549     Объявляет — UStruct* CurrentSuperStruct = ScriptStruct->GetSuperStruct();
550     Цикл с условием — while (CurrentSuperStruct)
552       Если (CurrentSuperStruct == FMoverDataStructBase::StaticStruct())
554         Записывает в bIsDerivedFromBase значение true
555         Выходит из ближайшего цикла или switch — break;
557       Записывает в CurrentSuperStruct значение CurrentSuperStruct->GetSuperStruct()
560     Если (bIsDerivedFromBase)
562       Если (Ar.IsLoading())
564         Если (DataArray[i].IsValid() && ScriptStructLocal == ScriptStruct.Get())
569         Иначе
574           Объявляет — FMoverDataStructBase* NewDataBlock = (FMoverDataStructBase*)FMemory::Malloc(ScriptStruct->GetCppStructOps()->GetSize());
575           Вызывает ScriptStruct->InitializeStruct(NewDataBlock)
577           Записывает в DataArray[i] значение TSharedPtr<FMoverDataStructBase>(NewDataBlock, FMoverDataDeleter())
581       Объявляет — bool bArrayElementSuccess = false;
582       Вызывает DataArray[i]->NetSerialize(Ar, Map, bArrayElementSuccess)
584       Если (!bArrayElementSuccess)
586         Вызывает UE_LOGF(LogMover, Error, "FMoverDataCollection::NetSerialize: Failed to serialize ScriptStruct %ls", *ScriptStruct->GetName())
587         Вызывает Ar.SetError()
588         Выходит из ближайшего цикла или switch — break;
591     Иначе
593       Вызывает UE_LOGF(LogMover, Error, "FMoverDataCollection::NetSerialize: ScriptStruct not derived from FMoverDataStructBase attempted to serialize.")
594       Вызывает Ar.SetError()
595       Выходит из ближайшего цикла или switch — break;
598   Иначе
598     Если (ScriptStruct.IsError())
600       Вызывает UE_LOGF(LogMover, Error, "FMoverDataCollection::NetSerialize: Invalid ScriptStruct serialized.")
601       Вызывает Ar.SetError()
602       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-272063"></a>

## UMoverDataCollectionLibrary::K2_AddDataToCollection

Plugins/Experimental/Mover/Source/Mover/Private/MoverTypes.cpp, строка 610 · function

```
void UMoverDataCollectionLibrary::K2_AddDataToCollection(FMoverDataCollection & Collection,const int32 & SourceAsRawBytes)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 610–614

```
613 Вызывает checkNoEntry()
```

<a id="sym-272064"></a>

## DEFINE_FUNCTION

Plugins/Experimental/Mover/Source/Mover/Private/MoverTypes.cpp, строка 617 · function

```
DEFINE_FUNCTION(UMoverDataCollectionLibrary::execK2_AddDataToCollection)
```

AST · строки 617–666

```
619 Вызывает P_GET_STRUCT_REF(FMoverDataCollection, TargetCollection)
621 Записывает в Stack.MostRecentPropertyAddress значение nullptr
622 Записывает в Stack.MostRecentPropertyContainer значение nullptr
623 Вызывает Stack.StepCompiledIn<FStructProperty>(nullptr)
625 Объявляет — void* SourceDataAsRawPtr = Stack.MostRecentPropertyAddress;
626 Объявляет — FStructProperty* SourceStructProp = CastField<FStructProperty>(Stack.MostRecentProperty);
628 Операция — P_FINISH
630 Если (!SourceDataAsRawPtr || !SourceStructProp)
632   Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AbortExecution, LOCTEXT("MoverDataCollection_AddDataToCollection", "Failed to resolve the SourceAsRawBytes for AddDataToCollection") );
637   Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
639 Иначе
641   Операция — P_NATIVE_BEGIN
643   Если (ensure(SourceStructProp->Struct))
646     Если (SourceStructProp->Struct->IsA<UUserDefinedStruct>())
648       Объявляет — FMoverUserDefinedDataStruct UserDefinedDataWrapper;
649       Вызывает UserDefinedDataWrapper.StructInstance.InitializeAs(SourceStructProp->Struct, (uint8*)SourceDataAsRawPtr)
651       Вызывает TargetCollection.AddDataByCopy(&UserDefinedDataWrapper)
653     Иначе
653       Если (SourceStructProp->Struct->IsChildOf(FMoverDataStructBase::StaticStruct()))
655         Объявляет — FMoverDataStructBase* SourceDataAsBasePtr = reinterpret_cast<FMoverDataStructBase*>(SourceDataAsRawPtr);
656         Вызывает TargetCollection.AddDataByCopy(SourceDataAsBasePtr)
658       Иначе
660         Вызывает UE_LOGF(LogMover, Warning, "AddDataToCollection: invalid struct type submitted: %ls", *SourceStructProp->Struct->GetName())
664   Операция — P_NATIVE_END
```

<a id="sym-272065"></a>

## UMoverDataCollectionLibrary::K2_GetDataFromCollection

Plugins/Experimental/Mover/Source/Mover/Private/MoverTypes.cpp, строка 669 · function

```
void UMoverDataCollectionLibrary::K2_GetDataFromCollection(bool & DidSucceed,const FMoverDataCollection & Collection,int32 & TargetAsRawBytes)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 669–673

```
672 Вызывает checkNoEntry()
```

<a id="sym-272066"></a>

## DEFINE_FUNCTION

Plugins/Experimental/Mover/Source/Mover/Private/MoverTypes.cpp, строка 676 · function

```
DEFINE_FUNCTION(UMoverDataCollectionLibrary::execK2_GetDataFromCollection)
```

AST · строки 676–736

```
678 Вызывает P_GET_UBOOL_REF(DidSucceed)
679 Вызывает P_GET_STRUCT_REF(FMoverDataCollection, TargetCollection)
681 Записывает в Stack.MostRecentPropertyAddress значение nullptr
682 Записывает в Stack.MostRecentPropertyContainer значение nullptr
683 Вызывает Stack.StepCompiledIn<FStructProperty>(nullptr)
685 Объявляет — void* TargetDataAsRawPtr = Stack.MostRecentPropertyAddress;
686 Объявляет — FStructProperty* TargetStructProp = CastField<FStructProperty>(Stack.MostRecentProperty);
688 Операция — P_FINISH
690 Записывает в DidSucceed значение false
692 Если (!TargetDataAsRawPtr || !TargetStructProp)
694   Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AbortExecution, LOCTEXT("MoverDataCollection_GetDataFromCollection_UnresolvedTarget", "Failed to resolve the TargetAsRawBytes for GetDataFromCollection") );
699   Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
701 Иначе
701   Если (!TargetStructProp->Struct || (!TargetStructProp->Struct->IsChildOf(FMoverDataStructBase::StaticStruct()) && !TargetStructProp->Struct->IsA<UUserDefinedStruct>()))
704     Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AbortExecution, LOCTEXT("MoverDataCollection_GetDataFromCollection_BadType", "TargetAsRawBytes is not a valid type. Must be a child of FMoverDataStructBase or a User-Defined Struct type.") );
709     Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
711   Иначе
713     Операция — P_NATIVE_BEGIN
715     Если (TargetStructProp->Struct->IsA<UUserDefinedStruct>())
717       Если (FMoverDataStructBase* FoundDataInstance = TargetCollection.FindDataByType(TargetStructProp->Struct))
720         Объявляет — FMoverUserDefinedDataStruct* FoundBPDataInstance = static_cast<FMoverUserDefinedDataStruct*>(FoundDataInstance);
721         Вызывает TargetStructProp->Struct->CopyScriptStruct(TargetDataAsRawPtr, FoundBPDataInstance->StructInstance.GetMemory())
722         Записывает в DidSucceed значение true
725     Иначе
727       Если (FMoverDataStructBase* FoundDataInstance = TargetCollection.FindDataByType(TargetStructProp->Struct))
729         Вызывает TargetStructProp->Struct->CopyScriptStruct(TargetDataAsRawPtr, FoundDataInstance)
730         Записывает в DidSucceed значение true
734     Операция — P_NATIVE_END
```

<a id="sym-272067"></a>

## UMoverDataCollectionLibrary::ClearDataFromCollection

Plugins/Experimental/Mover/Source/Mover/Private/MoverTypes.cpp, строка 739 · function

```
void UMoverDataCollectionLibrary::ClearDataFromCollection(FMoverDataCollection & Collection)
```

Передаёт управление Collection.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 739–742

```
741 Вызывает Collection.Empty()
```

<a id="sym-272068"></a>

## FMoverUserDefinedDataStruct::ShouldReconcile

Plugins/Experimental/Mover/Source/Mover/Private/UserDefinedStructSupport.cpp, строка 21 · function

```
bool FMoverUserDefinedDataStruct::ShouldReconcile(const FMoverDataStructBase & AuthorityState) const
```

AST · строки 21–28

```
23 Объявляет — const FMoverUserDefinedDataStruct& TypedAuthority = static_cast<const FMoverUserDefinedDataStruct&>(AuthorityState);
25 Вызывает check(TypedAuthority.StructInstance.GetScriptStruct() == this->StructInstance.GetScriptStruct())
27 Возвращает !StructInstance.Identical(&TypedAuthority.StructInstance, EPropertyPortFlags::PPF_DeepComparison)
```

<a id="sym-272069"></a>

## FMoverUserDefinedDataStruct::Interpolate

Plugins/Experimental/Mover/Source/Mover/Private/UserDefinedStructSupport.cpp, строка 30 · function

```
void FMoverUserDefinedDataStruct::Interpolate(const FMoverDataStructBase & From,const FMoverDataStructBase & To,float LerpFactor)
```

AST · строки 30–36

```
32 Объявляет — const FMoverUserDefinedDataStruct& PrimarySource = static_cast<const FMoverUserDefinedDataStruct&>((LerpFactor < 0.5f) ? From : To);
35 Записывает в StructInstance значение PrimarySource.StructInstance
```

<a id="sym-272070"></a>

## FMoverUserDefinedDataStruct::Merge

Plugins/Experimental/Mover/Source/Mover/Private/UserDefinedStructSupport.cpp, строка 38 · function

```
void FMoverUserDefinedDataStruct::Merge(const FMoverDataStructBase & From)
```

AST · строки 38–66

```
40 Объявляет — const FMoverUserDefinedDataStruct& TypedFrom = static_cast<const FMoverUserDefinedDataStruct&>(From);
42 Вызывает check(TypedFrom.StructInstance.GetScriptStruct() == this->StructInstance.GetScriptStruct())
46 Если (const UScriptStruct* UdsScriptStruct = TypedFrom.StructInstance.GetScriptStruct())
48   Объявляет — uint8* ThisInstanceMemory = StructInstance.GetMutableMemory();
49   Объявляет — const uint8* FromInstanceMemory = TypedFrom.StructInstance.GetMemory();
51   Цикл — for (TFieldIterator<FBoolProperty> BoolProperty(UdsScriptStruct); BoolProperty; ++BoolProperty)
53     Объявляет — bool bMergedBool = BoolProperty->GetPropertyValue(ThisInstanceMemory);
55     Если (!bMergedBool)
57       Обновляет bMergedBool операцией |= с BoolProperty->GetPropertyValue(FromInstanceMemory)
59       Если (bMergedBool)
61         Вызывает BoolProperty->SetPropertyValue(ThisInstanceMemory, bMergedBool)
```

<a id="sym-272071"></a>

## FMoverUserDefinedDataStruct::Clone

Plugins/Experimental/Mover/Source/Mover/Private/UserDefinedStructSupport.cpp, строка 68 · function

```
FMoverDataStructBase * FMoverUserDefinedDataStruct::Clone() const
```

AST · строки 68–72

```
70 Объявляет — FMoverUserDefinedDataStruct* CopyPtr = new FMoverUserDefinedDataStruct(*this);
71 Возвращает CopyPtr
```

<a id="sym-272072"></a>

## FMoverUserDefinedDataStruct::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Private/UserDefinedStructSupport.cpp, строка 74 · function

```
bool FMoverUserDefinedDataStruct::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 74–84

```
76 Объявляет — bool bSuperSuccess, bStructSuccess;
78 Вызывает Super::NetSerialize(Ar, Map, bSuperSuccess)
79 Записывает в bStructSuccess значение NetSerializeUserDefinedStruct(StructInstance, Ar, Map)
81 Записывает в bOutSuccess значение bSuperSuccess && bStructSuccess
83 Возвращает true
```

<a id="sym-272073"></a>

## FMoverUserDefinedDataStruct::ToString

Plugins/Experimental/Mover/Source/Mover/Private/UserDefinedStructSupport.cpp, строка 87 · function

```
void FMoverUserDefinedDataStruct::ToString(FAnsiStringBuilderBase & Out) const
```

Передаёт управление Super::ToString с аргументами Out. Сам вызов записан как отдельная инструкция.

AST · строки 87–92

```
89 Вызывает Super::ToString(Out)
```

<a id="sym-272074"></a>

## FMoverUserDefinedDataStruct::GetDataScriptStruct

Plugins/Experimental/Mover/Source/Mover/Private/UserDefinedStructSupport.cpp, строка 94 · function

```
const UScriptStruct * FMoverUserDefinedDataStruct::GetDataScriptStruct() const
```

Возвращает результат StructInstance.GetScriptStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает StructInstance.GetScriptStruct()
```

<a id="sym-272075"></a>

## FMoverUserDefinedDataStruct::NetSerializeUserDefinedStruct

Plugins/Experimental/Mover/Source/Mover/Private/UserDefinedStructSupport.cpp, строка 100 · function

```
bool FMoverUserDefinedDataStruct::NetSerializeUserDefinedStruct(FInstancedStruct & UDSStructInstance,FArchive & Ar,UPackageMap * Map)
```

AST · строки 100–161

```
102 Объявляет — UScriptStruct* NonConstScriptStruct = nullptr;
104 Если (Ar.IsLoading())
106   Операция — Ar << NonConstScriptStruct
109   Если (UDSStructInstance.GetScriptStruct() != NonConstScriptStruct)
111     Вызывает UDSStructInstance.InitializeAs(NonConstScriptStruct)
114   Если (!UDSStructInstance.IsValid())
116     Записывает в NonConstScriptStruct значение nullptr
117     Вызывает UE_LOGF(LogMover, Error, "FMoverUserDefinedDataStruct::NetSerializeUserDefinedStruct: Bad script struct serialized when loading, cannot recover.")
118     Вызывает Ar.SetError()
121 Иначе
121   Если (Ar.IsSaving())
123     Записывает в NonConstScriptStruct значение const_cast<UScriptStruct*>(UDSStructInstance.GetScriptStruct())
124     Вызывает check(::IsValid(NonConstScriptStruct))
125     Операция — Ar << NonConstScriptStruct
129 Если (NonConstScriptStruct)
131   Вызывает check((NonConstScriptStruct->StructFlags & STRUCT_NetSerializeNative) == 0)
136   Объявляет — UNetDriver* NetDriver = nullptr;
138   Если (UPackageMapClient* MapClient = Cast<UPackageMapClient>(Map))
140     Если (UNetConnection* NetConnection = MapClient->GetConnection())
142       Записывает в NetDriver значение NetConnection->GetDriver()
145   Иначе
145     Если (UWorld* World = GEngine->GetCurrentPlayWorld())
147       Записывает в NetDriver значение World->GetNetDriver()
150   Вызывает check(::IsValid(NetDriver))
152   Объявляет — const TSharedPtr<FRepLayout> RepLayout = NetDriver->GetStructRepLayout(NonConstScriptStruct);
153   Вызывает check(RepLayout.IsValid())
155   Объявляет — bool bHasUnmapped = false;
156   Вызывает RepLayout->SerializePropertiesForStruct(NonConstScriptStruct, static_cast<FBitArchive&>(Ar), Map, UDSStructInstance.GetMutableMemory(), bHasUnmapped)
157   Возвращает true
160 Возвращает false
```

<a id="sym-272076"></a>

## IMoverBackendLiaisonInterface::GetCurrentSimTimeMs

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverBackendLiaison.h, строка 29 · prototype

```
double IMoverBackendLiaisonInterface::GetCurrentSimTimeMs()
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-272077"></a>

## IMoverBackendLiaisonInterface::GetCurrentSimFrame

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverBackendLiaison.h, строка 30 · prototype

```
int32 IMoverBackendLiaisonInterface::GetCurrentSimFrame()
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-272078"></a>

## IMoverBackendLiaisonInterface::IsAsync

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverBackendLiaison.h, строка 33 · function

```
bool IMoverBackendLiaisonInterface::IsAsync() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 33–33

```
33 Возвращает false
```

<a id="sym-272079"></a>

## IMoverBackendLiaisonInterface::IsFixedDt

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverBackendLiaison.h, строка 35 · function

```
bool IMoverBackendLiaisonInterface::IsFixedDt() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 35–35

```
35 Возвращает false
```

<a id="sym-272080"></a>

## IMoverBackendLiaisonInterface::ShouldResim

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverBackendLiaison.h, строка 37 · function

```
bool IMoverBackendLiaisonInterface::ShouldResim() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 37–37

```
37 Возвращает true
```

<a id="sym-272081"></a>

## IMoverBackendLiaisonInterface::GetEventSchedulingMinDelaySeconds

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverBackendLiaison.h, строка 40 · function

```
float IMoverBackendLiaisonInterface::GetEventSchedulingMinDelaySeconds() const
```

AST · строки 40–40

```
40 Возвращает 0.3f
```

<a id="sym-272082"></a>

## IMoverBackendLiaisonInterface::GetScheduledNetworkTime

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverBackendLiaison.h, строка 42 · function

```
FMoverTime IMoverBackendLiaisonInterface::GetScheduledNetworkTime(const FMoverTime & Time) const
```

AST · строки 42–46

```
44 Вызывает ensureMsgf(!IsFixedDt(), TEXT("In Fixed Dt it is recommended to also override GetScheduledNetworkTime to return a correct scheduled frame count time"))
45 Возвращает FMoverTime(INDEX_NONE, Time.TimeMs + GetEventSchedulingMinDelaySeconds() * 1000)
```

<a id="sym-272083"></a>

## IMoverBackendLiaisonInterface::ReadPendingSyncState

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverBackendLiaison.h, строка 49 · function

```
bool IMoverBackendLiaisonInterface::ReadPendingSyncState(OUT FMoverSyncState & OutSyncState)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 49–49

```
49 Возвращает false
```

<a id="sym-272084"></a>

## IMoverBackendLiaisonInterface::WritePendingSyncState

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverBackendLiaison.h, строка 50 · function

```
bool IMoverBackendLiaisonInterface::WritePendingSyncState(const FMoverSyncState & SyncStateToWrite)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 50–50

```
50 Возвращает false
```

<a id="sym-272085"></a>

## IMoverBackendLiaisonInterface::ReadPresentationSyncState

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverBackendLiaison.h, строка 53 · function

```
bool IMoverBackendLiaisonInterface::ReadPresentationSyncState(OUT FMoverSyncState & OutSyncState)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 53–53

```
53 Возвращает false
```

<a id="sym-272086"></a>

## IMoverBackendLiaisonInterface::WritePresentationSyncState

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverBackendLiaison.h, строка 54 · function

```
bool IMoverBackendLiaisonInterface::WritePresentationSyncState(const FMoverSyncState & SyncStateToWrite)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 54–54

```
54 Возвращает false
```

<a id="sym-272087"></a>

## IMoverBackendLiaisonInterface::ReadPrevPresentationSyncState

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverBackendLiaison.h, строка 57 · function

```
bool IMoverBackendLiaisonInterface::ReadPrevPresentationSyncState(OUT FMoverSyncState & OutSyncState)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 57–57

```
57 Возвращает false
```

<a id="sym-272088"></a>

## IMoverBackendLiaisonInterface::WritePrevPresentationSyncState

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverBackendLiaison.h, строка 58 · function

```
bool IMoverBackendLiaisonInterface::WritePrevPresentationSyncState(const FMoverSyncState & SyncStateToWrite)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 58–58

```
58 Возвращает false
```

<a id="sym-272089"></a>

## IMoverBackendLiaisonInterface::OnSimulationRollback

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverBackendLiaison.h, строка 65 · function

```
void IMoverBackendLiaisonInterface::OnSimulationRollback(const FMoverSyncState & NewSyncState,const FMoverTimeStep & NewBaseTimeStep,const FMoverTimeStep & PreRollbackTimeStep)
```

AST · строки 65–65

```
65 Пустое тело функции.
```

<a id="sym-272090"></a>

## IMoverBackendLiaisonInterface::ValidateData

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverBackendLiaison.h, строка 68 · function

```
EDataValidationResult IMoverBackendLiaisonInterface::ValidateData(FDataValidationContext & Context,const UMoverComponent & ValidationMoverComp) const
```

AST · строки 68–68

```
68 Возвращает EDataValidationResult::Valid
```

<a id="sym-272091"></a>

## UMoverNetworkPredictionLiaisonComponent::ProduceInput

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverNetworkPredictionLiaison.h, строка 36 · prototype

```
UE_API void UMoverNetworkPredictionLiaisonComponent::ProduceInput(const int32 DeltaTimeMS,FMoverInputCmdContext * Cmd)
```

[Разбор связанной реализации](symbols-0271.md#sym-270870)

Комментарий исходника

```
Begin NP Driver interface
Get latest local input prior to simulation step. Called by Network Prediction system on owner's instance (autonomous or authority).
```

<a id="sym-272092"></a>

## UMoverNetworkPredictionLiaisonComponent::ShouldReconcile

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverNetworkPredictionLiaison.h, строка 39 · prototype

```
UE_API bool UMoverNetworkPredictionLiaisonComponent::ShouldReconcile(const FMoverSyncState * PredictedSyncState,const FMoverSyncState * AuthoritySyncState) const
```

[Разбор связанной реализации](symbols-0271.md#sym-270871)

Комментарий исходника

```
Query whether a rollback / resim should occur based on how different the predicted and authority sync states were. Called by Network Prediction system.
```

<a id="sym-272093"></a>

## UMoverNetworkPredictionLiaisonComponent::ShouldReconcile

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverNetworkPredictionLiaison.h, строка 42 · prototype

```
UE_API bool UMoverNetworkPredictionLiaisonComponent::ShouldReconcile(const FMoverAuxStateContext * PredictedAuxState,const FMoverAuxStateContext * AuthorityAuxState) const
```

[Разбор связанной реализации](symbols-0271.md#sym-270872)

Комментарий исходника

```
Query whether a rollback / resim should occur based on how different the predicted and authority aux states were. Called by Network Prediction system.
```

<a id="sym-272094"></a>

## UMoverNetworkPredictionLiaisonComponent::RestoreFrame

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverNetworkPredictionLiaison.h, строка 45 · prototype

```
UE_API void UMoverNetworkPredictionLiaisonComponent::RestoreFrame(const FMoverSyncState * SyncState,const FMoverAuxStateContext * AuxState)
```

[Разбор связанной реализации](symbols-0271.md#sym-270873)

Комментарий исходника

```
Restore a previous frame prior to resimulating. Called by Network Prediction system.
```

<a id="sym-272095"></a>

## UMoverNetworkPredictionLiaisonComponent::FinalizeFrame

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverNetworkPredictionLiaison.h, строка 48 · prototype

```
UE_API void UMoverNetworkPredictionLiaisonComponent::FinalizeFrame(const FMoverSyncState * SyncState,const FMoverAuxStateContext * AuxState)
```

[Разбор связанной реализации](symbols-0271.md#sym-270874)

Комментарий исходника

```
Take output for simulation. Called by Network Prediction system.
```

<a id="sym-272096"></a>

## UMoverNetworkPredictionLiaisonComponent::FinalizeSmoothingFrame

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverNetworkPredictionLiaison.h, строка 51 · prototype

```
UE_API void UMoverNetworkPredictionLiaisonComponent::FinalizeSmoothingFrame(const FMoverSyncState * SyncState,const FMoverAuxStateContext * AuxState)
```

[Разбор связанной реализации](symbols-0271.md#sym-270875)

Комментарий исходника

```
Take output for smoothing. Called by Network Prediction system.
```

<a id="sym-272097"></a>

## UMoverNetworkPredictionLiaisonComponent::InitializeSimulationState

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverNetworkPredictionLiaison.h, строка 54 · prototype

```
UE_API void UMoverNetworkPredictionLiaisonComponent::InitializeSimulationState(FMoverSyncState * OutSync,FMoverAuxStateContext * OutAux)
```

[Разбор связанной реализации](symbols-0271.md#sym-270876)

Комментарий исходника

```
Seed initial values based on component's state. Called by Network Prediction system.
```

<a id="sym-272098"></a>

## UMoverNetworkPredictionLiaisonComponent::SimulationTick

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverNetworkPredictionLiaison.h, строка 57 · prototype

```
UE_API void UMoverNetworkPredictionLiaisonComponent::SimulationTick(const FNetSimTimeStep & TimeStep,const TNetSimInput<KinematicMoverStateTypes> & SimInput,const TNetSimOutput<KinematicMoverStateTypes> & SimOutput)
```

[Разбор связанной реализации](symbols-0271.md#sym-270877)

Комментарий исходника

```
Primary movement simulation update. Given an starting state and timestep, produce a new state. Called by Network Prediction system.
```

<a id="sym-272099"></a>

## UMoverNetworkPredictionLiaisonComponent::GetCurrentSimTimeMs

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverNetworkPredictionLiaison.h, строка 61 · prototype

```
UE_API double UMoverNetworkPredictionLiaisonComponent::GetCurrentSimTimeMs()
```

[Разбор связанной реализации](symbols-0271.md#sym-270878)

Комментарий исходника

```
IMoverBackendLiaisonInterface
```

<a id="sym-272100"></a>

## UMoverNetworkPredictionLiaisonComponent::GetCurrentSimFrame

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverNetworkPredictionLiaison.h, строка 62 · prototype

```
UE_API int32 UMoverNetworkPredictionLiaisonComponent::GetCurrentSimFrame()
```

[Разбор связанной реализации](symbols-0271.md#sym-270879)

<a id="sym-272101"></a>

## UMoverNetworkPredictionLiaisonComponent::ReadPendingSyncState

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverNetworkPredictionLiaison.h, строка 63 · prototype

```
UE_API bool UMoverNetworkPredictionLiaisonComponent::ReadPendingSyncState(OUT FMoverSyncState & OutSyncState)
```

[Разбор связанной реализации](symbols-0271.md#sym-270880)

<a id="sym-272102"></a>

## UMoverNetworkPredictionLiaisonComponent::WritePendingSyncState

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverNetworkPredictionLiaison.h, строка 64 · prototype

```
UE_API bool UMoverNetworkPredictionLiaisonComponent::WritePendingSyncState(const FMoverSyncState & SyncStateToWrite)
```

[Разбор связанной реализации](symbols-0271.md#sym-270881)

<a id="sym-272103"></a>

## UMoverNetworkPredictionLiaisonComponent::ReadPresentationSyncState

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverNetworkPredictionLiaison.h, строка 65 · prototype

```
UE_API bool UMoverNetworkPredictionLiaisonComponent::ReadPresentationSyncState(OUT FMoverSyncState & OutSyncState)
```

[Разбор связанной реализации](symbols-0271.md#sym-270883)

<a id="sym-272104"></a>

## UMoverNetworkPredictionLiaisonComponent::WritePresentationSyncState

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverNetworkPredictionLiaison.h, строка 66 · prototype

```
UE_API bool UMoverNetworkPredictionLiaisonComponent::WritePresentationSyncState(const FMoverSyncState & SyncStateToWrite)
```

[Разбор связанной реализации](symbols-0271.md#sym-270884)

<a id="sym-272105"></a>

## UMoverNetworkPredictionLiaisonComponent::ReadPrevPresentationSyncState

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverNetworkPredictionLiaison.h, строка 67 · prototype

```
UE_API bool UMoverNetworkPredictionLiaisonComponent::ReadPrevPresentationSyncState(FMoverSyncState & OutSyncState)
```

[Разбор связанной реализации](symbols-0271.md#sym-270886)

<a id="sym-272106"></a>

## UMoverNetworkPredictionLiaisonComponent::WritePrevPresentationSyncState

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverNetworkPredictionLiaison.h, строка 68 · prototype

```
UE_API bool UMoverNetworkPredictionLiaisonComponent::WritePrevPresentationSyncState(const FMoverSyncState & SyncStateToWrite)
```

[Разбор связанной реализации](symbols-0271.md#sym-270887)

<a id="sym-272107"></a>

## UMoverNetworkPredictionLiaisonComponent::ValidateData

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverNetworkPredictionLiaison.h, строка 70 · prototype

```
UE_API EDataValidationResult UMoverNetworkPredictionLiaisonComponent::ValidateData(FDataValidationContext & Context,const UMoverComponent & ValidationMoverComp) const
```

[Разбор связанной реализации](symbols-0271.md#sym-270889)

<a id="sym-272108"></a>

## UMoverNetworkPredictionLiaisonComponent::BeginPlay

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverNetworkPredictionLiaison.h, строка 74 · prototype

```
UE_API void UMoverNetworkPredictionLiaisonComponent::BeginPlay()
```

[Разбор связанной реализации](symbols-0271.md#sym-270890)

<a id="sym-272109"></a>

## UMoverNetworkPredictionLiaisonComponent::EndPlay

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverNetworkPredictionLiaison.h, строка 75 · prototype

```
UE_API void UMoverNetworkPredictionLiaisonComponent::EndPlay(const EEndPlayReason::Type Reason)
```

[Разбор связанной реализации](symbols-0271.md#sym-270891)

<a id="sym-272110"></a>

## UMoverNetworkPredictionLiaisonComponent::InitializeComponent

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverNetworkPredictionLiaison.h, строка 78 · prototype

```
UE_API void UMoverNetworkPredictionLiaisonComponent::InitializeComponent()
```

[Разбор связанной реализации](symbols-0271.md#sym-270892)

Комментарий исходника

```
UObject interface
```

<a id="sym-272111"></a>

## UMoverNetworkPredictionLiaisonComponent::UninitializeComponent

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverNetworkPredictionLiaison.h, строка 79 · prototype

```
UE_API void UMoverNetworkPredictionLiaisonComponent::UninitializeComponent()
```

[Разбор связанной реализации](symbols-0271.md#sym-270893)

<a id="sym-272112"></a>

## UMoverNetworkPredictionLiaisonComponent::OnRegister

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverNetworkPredictionLiaison.h, строка 80 · prototype

```
UE_API void UMoverNetworkPredictionLiaisonComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0271.md#sym-270898)

<a id="sym-272113"></a>

## UMoverNetworkPredictionLiaisonComponent::RegisterComponentTickFunctions

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverNetworkPredictionLiaison.h, строка 81 · prototype

```
UE_API void UMoverNetworkPredictionLiaisonComponent::RegisterComponentTickFunctions(bool bRegister)
```

[Разбор связанной реализации](symbols-0271.md#sym-270894)

<a id="sym-272114"></a>

## UMoverNetworkPredictionLiaisonComponent::InitializeNetworkPredictionProxy

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverNetworkPredictionLiaison.h, строка 85 · prototype

```
UE_API void UMoverNetworkPredictionLiaisonComponent::InitializeNetworkPredictionProxy()
```

[Разбор связанной реализации](symbols-0271.md#sym-270895)

Комментарий исходника

```
UNetworkPredictionComponent interface
```

<a id="sym-272115"></a>

## UMoverNetworkPredictionLiaisonComponent::UMoverNetworkPredictionLiaisonComponent

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverNetworkPredictionLiaison.h, строка 90 · prototype

```
UE_API UMoverNetworkPredictionLiaisonComponent::UMoverNetworkPredictionLiaisonComponent()
```

[Разбор связанной реализации](symbols-0271.md#sym-270869)

<a id="sym-272116"></a>

## UMoverNetworkPredictionLiaisonComponent::ResetSimulation

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverNetworkPredictionLiaison.h, строка 96 · prototype

```
void UMoverNetworkPredictionLiaisonComponent::ResetSimulation()
```

[Разбор связанной реализации](symbols-0271.md#sym-270896)

<a id="sym-272117"></a>

## UMoverNetworkPredictionLiaisonComponent::SetupSimulation

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverNetworkPredictionLiaison.h, строка 97 · prototype

```
void UMoverNetworkPredictionLiaisonComponent::SetupSimulation()
```

[Разбор связанной реализации](symbols-0271.md#sym-270897)

<a id="sym-272118"></a>

## FMoverStandaloneProduceInputTickFunction::ExecuteTick

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverStandaloneLiaison.h, строка 30 · prototype

```
void FMoverStandaloneProduceInputTickFunction::ExecuteTick(float DeltaTime,enum ELevelTick TickType,ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

[Разбор связанной реализации](symbols-0271.md#sym-270926)

<a id="sym-272119"></a>

## FMoverStandaloneProduceInputTickFunction::DiagnosticMessage

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverStandaloneLiaison.h, строка 31 · prototype

```
FString FMoverStandaloneProduceInputTickFunction::DiagnosticMessage()
```

[Разбор связанной реализации](symbols-0271.md#sym-270928)

<a id="sym-272120"></a>

## FMoverStandaloneProduceInputTickFunction::DiagnosticContext

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverStandaloneLiaison.h, строка 32 · prototype

```
FName FMoverStandaloneProduceInputTickFunction::DiagnosticContext(bool bDetailed)
```

[Разбор связанной реализации](symbols-0271.md#sym-270929)

<a id="sym-272121"></a>

## FMoverStandaloneSimulateMovementTickFunction::ExecuteTick

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverStandaloneLiaison.h, строка 54 · prototype

```
void FMoverStandaloneSimulateMovementTickFunction::ExecuteTick(float DeltaTime,enum ELevelTick TickType,ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

[Разбор связанной реализации](symbols-0271.md#sym-270930)

<a id="sym-272122"></a>

## FMoverStandaloneSimulateMovementTickFunction::DiagnosticMessage

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverStandaloneLiaison.h, строка 55 · prototype

```
FString FMoverStandaloneSimulateMovementTickFunction::DiagnosticMessage()
```

[Разбор связанной реализации](symbols-0271.md#sym-270932)

<a id="sym-272123"></a>

## FMoverStandaloneSimulateMovementTickFunction::DiagnosticContext

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverStandaloneLiaison.h, строка 56 · prototype

```
FName FMoverStandaloneSimulateMovementTickFunction::DiagnosticContext(bool bDetailed)
```

[Разбор связанной реализации](symbols-0271.md#sym-270933)

<a id="sym-272124"></a>

## FMoverStandaloneApplyStateTickFunction::ExecuteTick

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverStandaloneLiaison.h, строка 78 · prototype

```
void FMoverStandaloneApplyStateTickFunction::ExecuteTick(float DeltaTime,enum ELevelTick TickType,ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

[Разбор связанной реализации](symbols-0271.md#sym-270934)

<a id="sym-272125"></a>

## FMoverStandaloneApplyStateTickFunction::DiagnosticMessage

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverStandaloneLiaison.h, строка 79 · prototype

```
FString FMoverStandaloneApplyStateTickFunction::DiagnosticMessage()
```

[Разбор связанной реализации](symbols-0271.md#sym-270936)

<a id="sym-272126"></a>

## FMoverStandaloneApplyStateTickFunction::DiagnosticContext

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverStandaloneLiaison.h, строка 80 · prototype

```
FName FMoverStandaloneApplyStateTickFunction::DiagnosticContext(bool bDetailed)
```

[Разбор связанной реализации](symbols-0271.md#sym-270937)

<a id="sym-272127"></a>

## UMoverStandaloneLiaisonComponent::UMoverStandaloneLiaisonComponent

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverStandaloneLiaison.h, строка 105 · prototype

```
UE_API UMoverStandaloneLiaisonComponent::UMoverStandaloneLiaisonComponent(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0271.md#sym-270903)

<a id="sym-272128"></a>

## UMoverStandaloneLiaisonComponent::GetCurrentSimTimeMs

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverStandaloneLiaison.h, строка 108 · prototype

```
UE_API double UMoverStandaloneLiaisonComponent::GetCurrentSimTimeMs()
```

[Разбор связанной реализации](symbols-0271.md#sym-270904)

Комментарий исходника

```
IMoverBackendLiaisonInterface
```

<a id="sym-272129"></a>

## UMoverStandaloneLiaisonComponent::GetCurrentSimFrame

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverStandaloneLiaison.h, строка 109 · prototype

```
UE_API int32 UMoverStandaloneLiaisonComponent::GetCurrentSimFrame()
```

[Разбор связанной реализации](symbols-0271.md#sym-270905)

<a id="sym-272130"></a>

## UMoverStandaloneLiaisonComponent::ReadPendingSyncState

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverStandaloneLiaison.h, строка 110 · prototype

```
UE_API bool UMoverStandaloneLiaisonComponent::ReadPendingSyncState(OUT FMoverSyncState & OutSyncState)
```

[Разбор связанной реализации](symbols-0271.md#sym-270906)

<a id="sym-272131"></a>

## UMoverStandaloneLiaisonComponent::WritePendingSyncState

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverStandaloneLiaison.h, строка 111 · prototype

```
UE_API bool UMoverStandaloneLiaisonComponent::WritePendingSyncState(const FMoverSyncState & SyncStateToWrite)
```

[Разбор связанной реализации](symbols-0271.md#sym-270907)

<a id="sym-272132"></a>

## UMoverStandaloneLiaisonComponent::RegisterComponentTickFunctions

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverStandaloneLiaison.h, строка 115 · prototype

```
UE_API void UMoverStandaloneLiaisonComponent::RegisterComponentTickFunctions(bool bRegister)
```

[Разбор связанной реализации](symbols-0271.md#sym-270920)

Комментарий исходника

```
Begin UActorComponent interface
```

<a id="sym-272133"></a>

## UMoverStandaloneLiaisonComponent::InitializeComponent

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverStandaloneLiaison.h, строка 116 · prototype

```
UE_API void UMoverStandaloneLiaisonComponent::InitializeComponent()
```

[Разбор связанной реализации](symbols-0271.md#sym-270908)

<a id="sym-272134"></a>

## UMoverStandaloneLiaisonComponent::UninitializeComponent

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverStandaloneLiaison.h, строка 117 · prototype

```
UE_API void UMoverStandaloneLiaisonComponent::UninitializeComponent()
```

[Разбор связанной реализации](symbols-0271.md#sym-270909)

<a id="sym-272135"></a>

## UMoverStandaloneLiaisonComponent::BeginPlay

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverStandaloneLiaison.h, строка 118 · prototype

```
UE_API void UMoverStandaloneLiaisonComponent::BeginPlay()
```

[Разбор связанной реализации](symbols-0271.md#sym-270910)

<a id="sym-272136"></a>

## UMoverStandaloneLiaisonComponent::EndPlay

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverStandaloneLiaison.h, строка 119 · prototype

```
UE_API void UMoverStandaloneLiaisonComponent::EndPlay(const EEndPlayReason::Type Reason)
```

[Разбор связанной реализации](symbols-0271.md#sym-270911)

<a id="sym-272137"></a>

## UMoverStandaloneLiaisonComponent::FindTickFunction

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverStandaloneLiaison.h, строка 122 · prototype

```
UE_API FTickFunction * UMoverStandaloneLiaisonComponent::FindTickFunction(EMoverTickPhase MoverTickPhase)
```

[Разбор связанной реализации](symbols-0271.md#sym-270912)

<a id="sym-272138"></a>

## UMoverStandaloneLiaisonComponent::AddTickDependency

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverStandaloneLiaison.h, строка 131 · prototype

```
UE_API void UMoverStandaloneLiaisonComponent::AddTickDependency(UActorComponent * OtherComponent,EMoverTickDependencyOrder TickOrder,EMoverTickPhase TickPhase)
```

[Разбор связанной реализации](symbols-0271.md#sym-270913)

Комментарий исходника

```
Adds a tick dependency between another component and one of mover's tick functions.
@param OtherComponent		The component to add a dependency with.
@param TickOrder				What order OtherComponent's should have relative to TickPhase i.e. OtherComponent Before SimulateMovement.
@param TickPhase				The mover tick phase we want to a dependency with.
```

<a id="sym-272139"></a>

## UMoverStandaloneLiaisonComponent::SetUseAsyncProduceInput

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverStandaloneLiaison.h, строка 135 · prototype

```
UE_API void UMoverStandaloneLiaisonComponent::SetUseAsyncProduceInput(bool bUseAsyncInputProduction)
```

[Разбор связанной реализации](symbols-0271.md#sym-270914)

Комментарий исходника

```
Sets whether this instance's produce input can run on worker threads or not. See @bUseAsyncProduceInput and @SetEnableProduceInput
```

<a id="sym-272140"></a>

## UMoverStandaloneLiaisonComponent::GetUseAsyncProduceInput

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverStandaloneLiaison.h, строка 138 · prototype

```
UE_API bool UMoverStandaloneLiaisonComponent::GetUseAsyncProduceInput() const
```

[Разбор связанной реализации](symbols-0271.md#sym-270915)

<a id="sym-272141"></a>

## UMoverStandaloneLiaisonComponent::SetEnableProduceInput

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverStandaloneLiaison.h, строка 142 · prototype

```
UE_API void UMoverStandaloneLiaisonComponent::SetEnableProduceInput(bool bEnableInputProduction)
```

[Разбор связанной реализации](symbols-0271.md#sym-270916)

Комментарий исходника

```
Sets whether this instance's produce-input tick will run at all. It may be useful to disable on actors that don't rely on Mover input to move.
```

<a id="sym-272142"></a>

## UMoverStandaloneLiaisonComponent::GetEnableProduceInput

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverStandaloneLiaison.h, строка 146 · prototype

```
UE_API bool UMoverStandaloneLiaisonComponent::GetEnableProduceInput() const
```

[Разбор связанной реализации](symbols-0271.md#sym-270917)

Комментарий исходника

```
Whether this instance will have its produce-input tick called.
```

<a id="sym-272143"></a>

## UMoverStandaloneLiaisonComponent::SetUseAsyncMovementSimulationTick

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverStandaloneLiaison.h, строка 150 · prototype

```
UE_API void UMoverStandaloneLiaisonComponent::SetUseAsyncMovementSimulationTick(bool bUseAsyncMovementSim)
```

[Разбор связанной реализации](symbols-0271.md#sym-270918)

Комментарий исходника

```
Sets whether this instance's movement simulation tick can run on worker threads or not. See @bUseAsyncMovementSimulationTick
```

<a id="sym-272144"></a>

## UMoverStandaloneLiaisonComponent::GetUseAsyncMovementSimulationTick

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverStandaloneLiaison.h, строка 153 · prototype

```
UE_API bool UMoverStandaloneLiaisonComponent::GetUseAsyncMovementSimulationTick() const
```

[Разбор связанной реализации](symbols-0271.md#sym-270919)

<a id="sym-272145"></a>

## UMoverStandaloneLiaisonComponent::TickInputProduction

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverStandaloneLiaison.h, строка 156 · prototype

```
UE_API void UMoverStandaloneLiaisonComponent::TickInputProduction(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0271.md#sym-270922)

<a id="sym-272146"></a>

## UMoverStandaloneLiaisonComponent::TickMovementSimulation

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverStandaloneLiaison.h, строка 157 · prototype

```
UE_API void UMoverStandaloneLiaisonComponent::TickMovementSimulation(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0271.md#sym-270923)

<a id="sym-272147"></a>

## UMoverStandaloneLiaisonComponent::TickApplySimulationState

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverStandaloneLiaison.h, строка 158 · prototype

```
UE_API void UMoverStandaloneLiaisonComponent::TickApplySimulationState(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0271.md#sym-270924)

<a id="sym-272148"></a>

## UMoverStandaloneLiaisonComponent::UpdateSimulationTime

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverStandaloneLiaison.h, строка 160 · prototype

```
UE_API void UMoverStandaloneLiaisonComponent::UpdateSimulationTime()
```

[Разбор связанной реализации](symbols-0271.md#sym-270921)

<a id="sym-272149"></a>

## UMoverStandaloneLiaisonComponent::OnControllerChanged

Plugins/Experimental/Mover/Source/Mover/Public/Backends/MoverStandaloneLiaison.h, строка 164 · prototype

```
UE_API void UMoverStandaloneLiaisonComponent::OnControllerChanged(APawn * Pawn,AController * OldController,AController * NewController)
```

[Разбор связанной реализации](symbols-0271.md#sym-270925)

Комментарий исходника

```
Called when controller changes, used to manage ticking dependencies
```

<a id="sym-272150"></a>

## FMoverDictionaryData::Clone

Plugins/Experimental/Mover/Source/Mover/Public/BlueprintDataExt.h, строка 43 · function

```
FMoverDataStructBase * FMoverDictionaryData::Clone() const
```

AST · строки 43–46

```
45 Возвращает new FMoverDictionaryData(*this)
```

<a id="sym-272151"></a>

## FMoverDictionaryData::GetScriptStruct

Plugins/Experimental/Mover/Source/Mover/Public/BlueprintDataExt.h, строка 48 · function

```
UScriptStruct * FMoverDictionaryData::GetScriptStruct() const
```

Возвращает результат StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает StaticStruct()
```

<a id="sym-272152"></a>

## FMoverDictionaryData::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Public/BlueprintDataExt.h, строка 53 · prototype

```
bool FMoverDictionaryData::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-0271.md#sym-270938)

<a id="sym-272153"></a>

## FMoverDictionaryData::ToString

Plugins/Experimental/Mover/Source/Mover/Public/BlueprintDataExt.h, строка 54 · prototype

```
void FMoverDictionaryData::ToString(FAnsiStringBuilderBase & Out) const
```

[Разбор связанной реализации](symbols-0271.md#sym-270939)

<a id="sym-272154"></a>

## FMoverDictionaryData::Interpolate

Plugins/Experimental/Mover/Source/Mover/Public/BlueprintDataExt.h, строка 55 · prototype

```
void FMoverDictionaryData::Interpolate(const FMoverDataStructBase & From,const FMoverDataStructBase & To,float Alpha)
```

[Разбор связанной реализации](symbols-0271.md#sym-270940)

<a id="sym-272155"></a>

## FMoverDictionaryData::Merge

Plugins/Experimental/Mover/Source/Mover/Public/BlueprintDataExt.h, строка 56 · prototype

```
void FMoverDictionaryData::Merge(const FMoverDataStructBase & From)
```

[Разбор связанной реализации](symbols-0271.md#sym-270941)

<a id="sym-272156"></a>

## FMoverDictionaryData::ShouldReconcile

Plugins/Experimental/Mover/Source/Mover/Public/BlueprintDataExt.h, строка 57 · prototype

```
bool FMoverDictionaryData::ShouldReconcile(const FMoverDataStructBase & AuthorityState) const
```

[Разбор связанной реализации](symbols-0271.md#sym-270942)

<a id="sym-272157"></a>

## UE::MoverUtils::FMoverCVDRuntimeTrace::TraceMoverData

Plugins/Experimental/Mover/Source/Mover/Public/ChaosVisualDebugger/MoverCVDRuntimeTrace.h, строка 29 · prototype

```
void UE::MoverUtils::FMoverCVDRuntimeTrace::TraceMoverData(UMoverComponent * MoverComponent,const FMoverInputCmdContext * InputCmd,const FMoverSyncState * SyncState,const NamedDataCollections * LocalSimDataCollections=nullptr)
```

[Разбор связанной реализации](symbols-0271.md#sym-270953)

<a id="sym-272158"></a>

## UE::MoverUtils::FMoverCVDRuntimeTrace::TraceMoverData

Plugins/Experimental/Mover/Source/Mover/Public/ChaosVisualDebugger/MoverCVDRuntimeTrace.h, строка 30 · prototype

```
void UE::MoverUtils::FMoverCVDRuntimeTrace::TraceMoverData(uint32 SolverID,uint32 ParticleID,const FMoverInputCmdContext * InputCmd,const FMoverSyncState * SyncState,const NamedDataCollections * LocalSimDataCollections=nullptr)
```

[Разбор связанной реализации](symbols-0271.md#sym-270954)

<a id="sym-272159"></a>

## UE::MoverUtils::FMoverCVDRuntimeTrace::UnwrapSimData

Plugins/Experimental/Mover/Source/Mover/Public/ChaosVisualDebugger/MoverCVDRuntimeTrace.h, строка 32 · prototype

```
void UE::MoverUtils::FMoverCVDRuntimeTrace::UnwrapSimData(const FMoverCVDSimDataWrapper & InSimDataWrapper,TSharedPtr<FMoverInputCmdContext> & OutInputCmd,TSharedPtr<FMoverSyncState> & OutSyncState,TArray<TPair<FName,TSharedPtr<FMoverDataCollection>>> & OutLocalSimDataSections)
```

[Разбор связанной реализации](symbols-0271.md#sym-270951)

<a id="sym-272160"></a>

## UE::MoverUtils::FMoverCVDRuntimeTrace::WrapSimData

Plugins/Experimental/Mover/Source/Mover/Public/ChaosVisualDebugger/MoverCVDRuntimeTrace.h, строка 33 · prototype

```
void UE::MoverUtils::FMoverCVDRuntimeTrace::WrapSimData(uint32 SolverID,uint32 ParticleID,const FMoverInputCmdContext & InInputCmd,const FMoverSyncState & InSyncState,const NamedDataCollections * LocalSimDataCollections,FMoverCVDSimDataWrapper & OutSimDataWrapper)
```

[Разбор связанной реализации](symbols-0271.md#sym-270952)

<a id="sym-272161"></a>

## UE::MoverUtils::FMoverCVDRuntimeTrace::TraceMoverDataPrivate

Plugins/Experimental/Mover/Source/Mover/Public/ChaosVisualDebugger/MoverCVDRuntimeTrace.h, строка 36 · prototype

```
void UE::MoverUtils::FMoverCVDRuntimeTrace::TraceMoverDataPrivate(uint32 SolverID,uint32 ParticleID,const FMoverInputCmdContext * InputCmd,const FMoverSyncState * SyncState,const NamedDataCollections * LocalSimDataCollections=nullptr)
```

[Разбор связанной реализации](symbols-0271.md#sym-270955)

<a id="sym-272162"></a>

## UMoverDebugComponent::UMoverDebugComponent

Plugins/Experimental/Mover/Source/Mover/Public/Debug/MoverDebugComponent.h, строка 27 · prototype

```
UE_API UMoverDebugComponent::UMoverDebugComponent()
```

[Разбор связанной реализации](symbols-0271.md#sym-270976)

Комментарий исходника

```
Begin UActorComponent interface
```

<a id="sym-272163"></a>

## UMoverDebugComponent::InitializeComponent

Plugins/Experimental/Mover/Source/Mover/Public/Debug/MoverDebugComponent.h, строка 29 · prototype

```
UE_API void UMoverDebugComponent::InitializeComponent()
```

[Разбор связанной реализации](symbols-0271.md#sym-270977)

<a id="sym-272164"></a>

## UMoverDebugComponent::BeginPlay

Plugins/Experimental/Mover/Source/Mover/Public/Debug/MoverDebugComponent.h, строка 31 · prototype

```
UE_API void UMoverDebugComponent::BeginPlay()
```

[Разбор связанной реализации](symbols-0271.md#sym-270978)

<a id="sym-272165"></a>

## UMoverDebugComponent::EndPlay

Plugins/Experimental/Mover/Source/Mover/Public/Debug/MoverDebugComponent.h, строка 32 · prototype

```
UE_API void UMoverDebugComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0271.md#sym-270979)

<a id="sym-272166"></a>

## UMoverDebugComponent::TickComponent

Plugins/Experimental/Mover/Source/Mover/Public/Debug/MoverDebugComponent.h, строка 34 · prototype

```
UE_API void UMoverDebugComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0271.md#sym-270980)

<a id="sym-272167"></a>

## UMoverDebugComponent::DrawCorrections

Plugins/Experimental/Mover/Source/Mover/Public/Debug/MoverDebugComponent.h, строка 61 · prototype

```
UE_API void UMoverDebugComponent::DrawCorrections()
```

[Разбор связанной реализации](symbols-0271.md#sym-270991)

Комментарий исходника

```
Draw network corrections. Uses
```

<a id="sym-272168"></a>

## UMoverDebugComponent::DrawTrail

Plugins/Experimental/Mover/Source/Mover/Public/Debug/MoverDebugComponent.h, строка 64 · prototype

```
UE_API void UMoverDebugComponent::DrawTrail()
```

[Разбор связанной реализации](symbols-0271.md#sym-270992)

Комментарий исходника

```
Draw the trail behind the actor
```

<a id="sym-272169"></a>

## UMoverDebugComponent::DrawTrajectory

Plugins/Experimental/Mover/Source/Mover/Public/Debug/MoverDebugComponent.h, строка 67 · prototype

```
UE_API void UMoverDebugComponent::DrawTrajectory()
```

[Разбор связанной реализации](symbols-0271.md#sym-270988)

Комментарий исходника

```
Draw the current trajectory of the actor
```

<a id="sym-272170"></a>

## UMoverDebugComponent::SetHistoryTracking

Plugins/Experimental/Mover/Source/Mover/Public/Debug/MoverDebugComponent.h, строка 73 · prototype

```
UE_API void UMoverDebugComponent::SetHistoryTracking(float SecondsToTrack,float SamplesPerSecond)
```

[Разбор связанной реализации](symbols-0271.md#sym-270981)

Комментарий исходника

```
Change history tracking feature settings. Anything <= 0 for SecondsToTrack will disable the feature.
```

<a id="sym-272171"></a>

## UMoverDebugComponent::GetPastTrajectory

Plugins/Experimental/Mover/Source/Mover/Public/Debug/MoverDebugComponent.h, строка 77 · prototype

```
UE_API TArray<FTrajectorySampleInfo> UMoverDebugComponent::GetPastTrajectory() const
```

[Разбор связанной реализации](symbols-0271.md#sym-270982)

Комментарий исходника

```
Get a read-only sampling of where the actor has recently been, ordered by ascending age. Will be empty unless history tracking is enabled. @see SetHistoryTracking
```

<a id="sym-272172"></a>

## UMoverDebugComponent::InitHistoryTracking

Plugins/Experimental/Mover/Source/Mover/Public/Debug/MoverDebugComponent.h, строка 91 · prototype

```
UE_API void UMoverDebugComponent::InitHistoryTracking()
```

[Разбор связанной реализации](symbols-0271.md#sym-270983)

<a id="sym-272173"></a>

## UMoverDebugComponent::UpdateHistoryTrackingForFrame

Plugins/Experimental/Mover/Source/Mover/Public/Debug/MoverDebugComponent.h, строка 92 · prototype

```
UE_API void UMoverDebugComponent::UpdateHistoryTrackingForFrame(const FMoverTimeStep & TimeStep,const FMoverSyncState * SyncState,const FMoverAuxStateContext * AuxState)
```

[Разбор связанной реализации](symbols-0271.md#sym-270984)

<a id="sym-272174"></a>

## UMoverDebugComponent::OnHistoryTrackingRollback

Plugins/Experimental/Mover/Source/Mover/Public/Debug/MoverDebugComponent.h, строка 95 · prototype

```
UE_API void UMoverDebugComponent::OnHistoryTrackingRollback(const FMoverTimeStep & NewTimeStep,const FMoverTimeStep & InvalidatedTimeStep)
```

[Разбор связанной реализации](symbols-0271.md#sym-270986)

<a id="sym-272175"></a>

## UMoverDebugComponent::OnMovementSimTick

Plugins/Experimental/Mover/Source/Mover/Public/Debug/MoverDebugComponent.h, строка 104 · prototype

```
void UMoverDebugComponent::OnMovementSimTick(const FMoverTimeStep & TimeStep)
```

[Разбор связанной реализации](symbols-0271.md#sym-270989)

Комментарий исходника

```
Begin Trail simulation
```

<a id="sym-272176"></a>

## UMoverDebugComponent::OnMovementSimRollback

Plugins/Experimental/Mover/Source/Mover/Public/Debug/MoverDebugComponent.h, строка 107 · prototype

```
void UMoverDebugComponent::OnMovementSimRollback(const FMoverTimeStep & NewTimeStep,const FMoverTimeStep & InvalidatedTimeStep)
```

[Разбор связанной реализации](symbols-0271.md#sym-270990)

<a id="sym-272177"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/CharacterMoverComponent.h, строка 17 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FMover_OnStanceChanged,EStanceMode,OldStance,EStanceMode,NewStance)
```

Явное объявление · строки 17–17

```
Объявляет многоадресный делегат. Аргументы объявления — (FMover_OnStanceChanged,EStanceMode,OldStance,EStanceMode,NewStance). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-272178"></a>

## UCharacterMoverComponent::UCharacterMoverComponent

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/CharacterMoverComponent.h, строка 32 · prototype

```
UE_API UCharacterMoverComponent::UCharacterMoverComponent()
```

[Разбор связанной реализации](symbols-0271.md#sym-270993)

<a id="sym-272179"></a>

## UCharacterMoverComponent::BeginPlay

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/CharacterMoverComponent.h, строка 34 · prototype

```
UE_API void UCharacterMoverComponent::BeginPlay()
```

[Разбор связанной реализации](symbols-0271.md#sym-270994)

<a id="sym-272180"></a>

## UCharacterMoverComponent::GetHandleJump

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/CharacterMoverComponent.h, строка 39 · prototype

```
UE_API bool UCharacterMoverComponent::GetHandleJump() const
```

[Разбор связанной реализации](symbols-0271.md#sym-270995)

Комментарий исходника

```
Returns whether this component is tasked with handling jump input or not
```

<a id="sym-272181"></a>

## UCharacterMoverComponent::SetHandleJump

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/CharacterMoverComponent.h, строка 43 · prototype

```
UE_API void UCharacterMoverComponent::SetHandleJump(bool bInHandleJump)
```

[Разбор связанной реализации](symbols-0271.md#sym-270996)

Комментарий исходника

```
If true, this component will handle default character inputs for jumping
```

<a id="sym-272182"></a>

## UCharacterMoverComponent::GetHandleStanceChanges

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/CharacterMoverComponent.h, строка 47 · prototype

```
UE_API bool UCharacterMoverComponent::GetHandleStanceChanges() const
```

[Разбор связанной реализации](symbols-0271.md#sym-270997)

Комментарий исходника

```
Returns whether this component is tasked with handling character stance changes, including crouching
```

<a id="sym-272183"></a>

## UCharacterMoverComponent::SetHandleStanceChanges

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/CharacterMoverComponent.h, строка 51 · prototype

```
UE_API void UCharacterMoverComponent::SetHandleStanceChanges(bool bInHandleStanceChanges)
```

[Разбор связанной реализации](symbols-0271.md#sym-270998)

Комментарий исходника

```
If true, this component will process stancing changes and crouching inputs
```

<a id="sym-272184"></a>

## UCharacterMoverComponent::IsCrouching

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/CharacterMoverComponent.h, строка 55 · prototype

```
UE_API bool UCharacterMoverComponent::IsCrouching() const
```

[Разбор связанной реализации](symbols-0271.md#sym-270999)

Комментарий исходника

```
Returns true if currently crouching
```

<a id="sym-272185"></a>

## UCharacterMoverComponent::IsFlying

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/CharacterMoverComponent.h, строка 59 · prototype

```
UE_API bool UCharacterMoverComponent::IsFlying() const
```

[Разбор связанной реализации](symbols-0271.md#sym-271000)

Комментарий исходника

```
Returns true if currently flying (moving through a non-fluid volume without resting on the ground)
```

<a id="sym-272186"></a>

## UCharacterMoverComponent::IsFalling

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/CharacterMoverComponent.h, строка 63 · prototype

```
UE_API bool UCharacterMoverComponent::IsFalling() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271001)

Комментарий исходника

```
Is this actor in a falling state? Note that this includes upwards motion induced by jumping.
```

<a id="sym-272187"></a>

## UCharacterMoverComponent::IsAirborne

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/CharacterMoverComponent.h, строка 67 · prototype

```
UE_API bool UCharacterMoverComponent::IsAirborne() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271002)

Комментарий исходника

```
Is this actor in a airborne state? (e.g. Flying, Falling)
```

<a id="sym-272188"></a>

## UCharacterMoverComponent::IsOnGround

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/CharacterMoverComponent.h, строка 71 · prototype

```
UE_API bool UCharacterMoverComponent::IsOnGround() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271003)

Комментарий исходника

```
Is this actor in a grounded state? (e.g. Walking)
```

<a id="sym-272189"></a>

## UCharacterMoverComponent::IsSwimming

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/CharacterMoverComponent.h, строка 75 · prototype

```
UE_API bool UCharacterMoverComponent::IsSwimming() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271004)

Комментарий исходника

```
Is this actor in a Swimming state? (e.g. Swimming)
```

<a id="sym-272190"></a>

## UCharacterMoverComponent::IsSlopeSliding

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/CharacterMoverComponent.h, строка 79 · prototype

```
UE_API bool UCharacterMoverComponent::IsSlopeSliding() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271005)

Комментарий исходника

```
Is this actor sliding on an unwalkable slope
```

<a id="sym-272191"></a>

## UCharacterMoverComponent::CanActorJump

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/CharacterMoverComponent.h, строка 83 · prototype

```
UE_API bool UCharacterMoverComponent::CanActorJump() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271006)

Комментарий исходника

```
Can this Actor jump?
```

<a id="sym-272192"></a>

## UCharacterMoverComponent::Jump

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/CharacterMoverComponent.h, строка 87 · prototype

```
UE_API bool UCharacterMoverComponent::Jump()
```

[Разбор связанной реализации](symbols-0272.md#sym-271007)

Комментарий исходника

```
Perform jump on actor
```

<a id="sym-272193"></a>

## UCharacterMoverComponent::CanCrouch

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/CharacterMoverComponent.h, строка 91 · prototype

```
UE_API bool UCharacterMoverComponent::CanCrouch()
```

[Разбор связанной реализации](symbols-0272.md#sym-271008)

Комментарий исходника

```
Whether this actor can currently crouch or not
```

<a id="sym-272194"></a>

## UCharacterMoverComponent::Crouch

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/CharacterMoverComponent.h, строка 95 · prototype

```
UE_API void UCharacterMoverComponent::Crouch()
```

[Разбор связанной реализации](symbols-0272.md#sym-271009)

Комментарий исходника

```
Perform crouch on actor
```

<a id="sym-272195"></a>

## UCharacterMoverComponent::UnCrouch

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/CharacterMoverComponent.h, строка 99 · prototype

```
UE_API void UCharacterMoverComponent::UnCrouch()
```

[Разбор связанной реализации](symbols-0272.md#sym-271010)

Комментарий исходника

```
Perform uncrouch on actor
```

<a id="sym-272196"></a>

## UCharacterMoverComponent::GetCrouchIntent

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/CharacterMoverComponent.h, строка 103 · function

```
bool UCharacterMoverComponent::GetCrouchIntent() const
```

AST · строки 103–103

```
103 Возвращает bWantsToCrouch
```

<a id="sym-272197"></a>

## UCharacterMoverComponent::OnMoverPreSimulationTick

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/CharacterMoverComponent.h, строка 111 · prototype

```
UE_API void UCharacterMoverComponent::OnMoverPreSimulationTick(const FMoverTimeStep & TimeStep,const FMoverInputCmdContext & InputCmd)
```

[Разбор связанной реализации](symbols-0272.md#sym-271011)

<a id="sym-272198"></a>

## UCharacterMoverComponent::OnMoverPostFinalize

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/CharacterMoverComponent.h, строка 114 · prototype

```
UE_API void UCharacterMoverComponent::OnMoverPostFinalize(const FMoverSyncState & SyncState,const FMoverAuxStateContext & AuxState)
```

[Разбор связанной реализации](symbols-0272.md#sym-271012)

<a id="sym-272199"></a>

## UCharacterMoverComponent::OnHandlerSettingChanged

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/CharacterMoverComponent.h, строка 116 · prototype

```
UE_API void UCharacterMoverComponent::OnHandlerSettingChanged()
```

[Разбор связанной реализации](symbols-0272.md#sym-271013)

<a id="sym-272200"></a>

## UCharacterMoverComponent::UpdateSyncedMontageState

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/CharacterMoverComponent.h, строка 118 · prototype

```
UE_API void UCharacterMoverComponent::UpdateSyncedMontageState(const FMoverTimeStep & TimeStep,const FMoverSyncState & SyncState,const FMoverAuxStateContext & AuxState)
```

[Разбор связанной реализации](symbols-0272.md#sym-271014)

<a id="sym-272201"></a>

## FLandedEventData::FLandedEventData

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/CharacterMoverSimulationTypes.h, строка 15 · function

```
FLandedEventData::FLandedEventData(const FMoverTimeStep & InEventTime,const FHitResult & InHitResult,const FName InNewModeName)
```

AST · строки 15–20

```
16 Инициализирует — : FMoverSimulationEventData(InEventTime) , HitResult(InHitResult) , NewModeName(InNewModeName)
19 Пустое тело функции.
```

<a id="sym-272202"></a>

## FLandedEventData::FLandedEventData

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/CharacterMoverSimulationTypes.h, строка 21 · function

```
FLandedEventData::FLandedEventData()
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-272203"></a>

## FLandedEventData::GetScriptStruct

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/CharacterMoverSimulationTypes.h, строка 23 · function

```
UScriptStruct * FLandedEventData::GetScriptStruct() const
```

Возвращает результат FLandedEventData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает FLandedEventData::StaticStruct()
```

<a id="sym-272204"></a>

## FJumpedEventData::FJumpedEventData

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/CharacterMoverSimulationTypes.h, строка 37 · function

```
FJumpedEventData::FJumpedEventData(const FMoverTimeStep & InEventTime,float InJumpStartHeight)
```

AST · строки 37–41

```
38 Инициализирует — : FMoverSimulationEventData(InEventTime) , JumpStartHeight(InJumpStartHeight)
40 Пустое тело функции.
```

<a id="sym-272205"></a>

## FJumpedEventData::FJumpedEventData

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/CharacterMoverSimulationTypes.h, строка 42 · function

```
FJumpedEventData::FJumpedEventData()
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-272206"></a>

## FJumpedEventData::GetScriptStruct

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/CharacterMoverSimulationTypes.h, строка 44 · function

```
UScriptStruct * FJumpedEventData::GetScriptStruct() const
```

Возвращает результат FJumpedEventData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает FJumpedEventData::StaticStruct()
```

<a id="sym-272207"></a>

## FFloorResultData::FFloorResultData

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/CharacterMoverSimulationTypes.h, строка 61 · prototype

```
FFloorResultData::FFloorResultData()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-272208"></a>

## FFloorResultData::~FFloorResultData

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/CharacterMoverSimulationTypes.h, строка 62 · prototype

```
FFloorResultData::~FFloorResultData()
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-272209"></a>

## FFloorResultData::GetScriptStruct

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/CharacterMoverSimulationTypes.h, строка 64 · function

```
UScriptStruct * FFloorResultData::GetScriptStruct() const
```

Возвращает результат StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает StaticStruct()
```

<a id="sym-272210"></a>

## FFloorResultData::Clone

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/CharacterMoverSimulationTypes.h, строка 69 · function

```
FMoverDataStructBase * FFloorResultData::Clone() const
```

AST · строки 69–72

```
71 Возвращает new FFloorResultData(*this)
```

<a id="sym-272211"></a>

## FFloorResultData::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/CharacterMoverSimulationTypes.h, строка 74 · prototype

```
bool FFloorResultData::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-0272.md#sym-271015)

<a id="sym-272212"></a>

## FFloorResultData::ToString

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/CharacterMoverSimulationTypes.h, строка 75 · prototype

```
void FFloorResultData::ToString(FAnsiStringBuilderBase & Out) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271016)

<a id="sym-272213"></a>

## FFloorResultData::ShouldReconcile

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/CharacterMoverSimulationTypes.h, строка 76 · prototype

```
bool FFloorResultData::ShouldReconcile(const FMoverDataStructBase & AuthorityState) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271017)

<a id="sym-272214"></a>

## FFloorResultData::Interpolate

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/CharacterMoverSimulationTypes.h, строка 77 · prototype

```
void FFloorResultData::Interpolate(const FMoverDataStructBase & From,const FMoverDataStructBase & To,float Pct)
```

[Разбор связанной реализации](symbols-0272.md#sym-271018)

<a id="sym-272215"></a>

## FFloorResultData::Merge

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/CharacterMoverSimulationTypes.h, строка 78 · prototype

```
void FFloorResultData::Merge(const FMoverDataStructBase & From)
```

[Разбор связанной реализации](symbols-0272.md#sym-271019)

<a id="sym-272216"></a>

## FFloorResultData::Decay

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/CharacterMoverSimulationTypes.h, строка 79 · prototype

```
void FFloorResultData::Decay(float DecayAmount)
```

[Разбор связанной реализации](symbols-0272.md#sym-271020)

<a id="sym-272217"></a>

## FTeleportEffect::FTeleportEffect

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/InstantMovementEffects/BasicInstantMovementEffects.h, строка 19 · prototype

```
UE_API FTeleportEffect::FTeleportEffect()
```

[Разбор связанной реализации](symbols-0272.md#sym-271021)

<a id="sym-272218"></a>

## FTeleportEffect::~FTeleportEffect

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/InstantMovementEffects/BasicInstantMovementEffects.h, строка 20 · prototype

```
FTeleportEffect::~FTeleportEffect()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-272219"></a>

## FTeleportEffect::ApplyMovementEffect

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/InstantMovementEffects/BasicInstantMovementEffects.h, строка 34 · prototype

```
UE_API bool FTeleportEffect::ApplyMovementEffect(FApplyMovementEffectParams & ApplyEffectParams,FMoverSyncState & OutputState)
```

[Разбор связанной реализации](symbols-0272.md#sym-271022)

<a id="sym-272220"></a>

## FTeleportEffect::ApplyMovementEffect_Async

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/InstantMovementEffects/BasicInstantMovementEffects.h, строка 35 · prototype

```
UE_API bool FTeleportEffect::ApplyMovementEffect_Async(FApplyMovementEffectParams_Async & ApplyEffectParams,FMoverSyncState & OutputState)
```

[Разбор связанной реализации](symbols-0272.md#sym-271023)

<a id="sym-272221"></a>

## FTeleportEffect::Clone

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/InstantMovementEffects/BasicInstantMovementEffects.h, строка 37 · prototype

```
UE_API FInstantMovementEffect * FTeleportEffect::Clone() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271024)

<a id="sym-272222"></a>

## FTeleportEffect::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/InstantMovementEffects/BasicInstantMovementEffects.h, строка 39 · prototype

```
UE_API void FTeleportEffect::NetSerialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0272.md#sym-271025)

<a id="sym-272223"></a>

## FTeleportEffect::GetScriptStruct

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/InstantMovementEffects/BasicInstantMovementEffects.h, строка 41 · prototype

```
UE_API UScriptStruct * FTeleportEffect::GetScriptStruct() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271026)

<a id="sym-272224"></a>

## FTeleportEffect::ToSimpleString

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/InstantMovementEffects/BasicInstantMovementEffects.h, строка 43 · prototype

```
UE_API FString FTeleportEffect::ToSimpleString() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271027)

<a id="sym-272225"></a>

## FTeleportEffect::AddReferencedObjects

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/InstantMovementEffects/BasicInstantMovementEffects.h, строка 45 · prototype

```
UE_API void FTeleportEffect::AddReferencedObjects(class FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0272.md#sym-271028)

<a id="sym-272226"></a>

## FAsyncTeleportEffect::ApplyMovementEffect

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/InstantMovementEffects/BasicInstantMovementEffects.h, строка 54 · prototype

```
UE_API bool FAsyncTeleportEffect::ApplyMovementEffect(FApplyMovementEffectParams & ApplyEffectParams,FMoverSyncState & OutputState)
```

[Разбор связанной реализации](symbols-0272.md#sym-271029)

<a id="sym-272227"></a>

## FAsyncTeleportEffect::Clone

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/InstantMovementEffects/BasicInstantMovementEffects.h, строка 56 · prototype

```
UE_API FInstantMovementEffect * FAsyncTeleportEffect::Clone() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271030)

<a id="sym-272228"></a>

## FAsyncTeleportEffect::GetScriptStruct

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/InstantMovementEffects/BasicInstantMovementEffects.h, строка 58 · prototype

```
UE_API UScriptStruct * FAsyncTeleportEffect::GetScriptStruct() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271031)

<a id="sym-272229"></a>

## FAsyncTeleportEffect::ToSimpleString

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/InstantMovementEffects/BasicInstantMovementEffects.h, строка 60 · prototype

```
UE_API FString FAsyncTeleportEffect::ToSimpleString() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271032)

<a id="sym-272230"></a>

## FJumpImpulseEffect::FJumpImpulseEffect

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/InstantMovementEffects/BasicInstantMovementEffects.h, строка 71 · prototype

```
UE_API FJumpImpulseEffect::FJumpImpulseEffect()
```

[Разбор связанной реализации](symbols-0272.md#sym-271033)

<a id="sym-272231"></a>

## FJumpImpulseEffect::~FJumpImpulseEffect

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/InstantMovementEffects/BasicInstantMovementEffects.h, строка 73 · prototype

```
FJumpImpulseEffect::~FJumpImpulseEffect()
```

Явное объявление · строки 73–73

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-272232"></a>

## FJumpImpulseEffect::ApplyMovementEffect

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/InstantMovementEffects/BasicInstantMovementEffects.h, строка 79 · prototype

```
UE_API bool FJumpImpulseEffect::ApplyMovementEffect(FApplyMovementEffectParams & ApplyEffectParams,FMoverSyncState & OutputState)
```

[Разбор связанной реализации](symbols-0272.md#sym-271034)

<a id="sym-272233"></a>

## FJumpImpulseEffect::Clone

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/InstantMovementEffects/BasicInstantMovementEffects.h, строка 81 · prototype

```
UE_API FInstantMovementEffect * FJumpImpulseEffect::Clone() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271035)

<a id="sym-272234"></a>

## FJumpImpulseEffect::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/InstantMovementEffects/BasicInstantMovementEffects.h, строка 83 · prototype

```
UE_API void FJumpImpulseEffect::NetSerialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0272.md#sym-271036)

<a id="sym-272235"></a>

## FJumpImpulseEffect::GetScriptStruct

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/InstantMovementEffects/BasicInstantMovementEffects.h, строка 85 · prototype

```
UE_API UScriptStruct * FJumpImpulseEffect::GetScriptStruct() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271037)

<a id="sym-272236"></a>

## FJumpImpulseEffect::ToSimpleString

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/InstantMovementEffects/BasicInstantMovementEffects.h, строка 87 · prototype

```
UE_API FString FJumpImpulseEffect::ToSimpleString() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271038)

<a id="sym-272237"></a>

## FJumpImpulseEffect::AddReferencedObjects

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/InstantMovementEffects/BasicInstantMovementEffects.h, строка 89 · prototype

```
UE_API void FJumpImpulseEffect::AddReferencedObjects(class FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0272.md#sym-271039)

<a id="sym-272238"></a>

## FApplyVelocityEffect::FApplyVelocityEffect

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/InstantMovementEffects/BasicInstantMovementEffects.h, строка 100 · prototype

```
UE_API FApplyVelocityEffect::FApplyVelocityEffect()
```

[Разбор связанной реализации](symbols-0272.md#sym-271040)

<a id="sym-272239"></a>

## FApplyVelocityEffect::~FApplyVelocityEffect

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/InstantMovementEffects/BasicInstantMovementEffects.h, строка 101 · prototype

```
FApplyVelocityEffect::~FApplyVelocityEffect()
```

Явное объявление · строки 101–101

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-272240"></a>

## FApplyVelocityEffect::ApplyMovementEffect

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/InstantMovementEffects/BasicInstantMovementEffects.h, строка 115 · prototype

```
UE_API bool FApplyVelocityEffect::ApplyMovementEffect(FApplyMovementEffectParams & ApplyEffectParams,FMoverSyncState & OutputState)
```

[Разбор связанной реализации](symbols-0272.md#sym-271041)

<a id="sym-272241"></a>

## FApplyVelocityEffect::Clone

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/InstantMovementEffects/BasicInstantMovementEffects.h, строка 117 · prototype

```
UE_API FInstantMovementEffect * FApplyVelocityEffect::Clone() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271042)

<a id="sym-272242"></a>

## FApplyVelocityEffect::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/InstantMovementEffects/BasicInstantMovementEffects.h, строка 119 · prototype

```
UE_API void FApplyVelocityEffect::NetSerialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0272.md#sym-271043)

<a id="sym-272243"></a>

## FApplyVelocityEffect::GetScriptStruct

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/InstantMovementEffects/BasicInstantMovementEffects.h, строка 121 · prototype

```
UE_API UScriptStruct * FApplyVelocityEffect::GetScriptStruct() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271044)

<a id="sym-272244"></a>

## FApplyVelocityEffect::ToSimpleString

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/InstantMovementEffects/BasicInstantMovementEffects.h, строка 123 · prototype

```
UE_API FString FApplyVelocityEffect::ToSimpleString() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271045)

<a id="sym-272245"></a>

## FApplyVelocityEffect::AddReferencedObjects

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/InstantMovementEffects/BasicInstantMovementEffects.h, строка 125 · prototype

```
UE_API void FApplyVelocityEffect::AddReferencedObjects(class FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0272.md#sym-271046)

<a id="sym-272246"></a>

## UE_DECLARE_GAMEPLAY_TAG_EXTERN

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/AnimRootMotionLayeredMove.h, строка 18 · prototype

```
UE_API UE_DECLARE_GAMEPLAY_TAG_EXTERN(Mover_AnimRootMotion_Montage)
```

[Одноимённые определения макроса](macros.md#macro-1922)

<a id="sym-272247"></a>

## FLayeredMove_AnimRootMotion::FLayeredMove_AnimRootMotion

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/AnimRootMotionLayeredMove.h, строка 36 · prototype

```
UE_API FLayeredMove_AnimRootMotion::FLayeredMove_AnimRootMotion()
```

[Разбор связанной реализации](symbols-0272.md#sym-271047)

<a id="sym-272248"></a>

## FLayeredMove_AnimRootMotion::~FLayeredMove_AnimRootMotion

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/AnimRootMotionLayeredMove.h, строка 37 · prototype

```
FLayeredMove_AnimRootMotion::~FLayeredMove_AnimRootMotion()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-272249"></a>

## FLayeredMove_AnimRootMotion::GenerateMove

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/AnimRootMotionLayeredMove.h, строка 43 · prototype

```
UE_API bool FLayeredMove_AnimRootMotion::GenerateMove(const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,const UMoverComponent * MoverComp,UMoverBlackboard * SimBlackboard,FProposedMove & OutProposedMove)
```

[Разбор связанной реализации](symbols-0272.md#sym-271048)

Комментарий исходника

```
Generate a movement
```

<a id="sym-272250"></a>

## FLayeredMove_AnimRootMotion::HasGameplayTag

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/AnimRootMotionLayeredMove.h, строка 45 · prototype

```
UE_API bool FLayeredMove_AnimRootMotion::HasGameplayTag(FGameplayTag TagToFind,bool bExactMatch) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271049)

<a id="sym-272251"></a>

## FLayeredMove_AnimRootMotion::Clone

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/AnimRootMotionLayeredMove.h, строка 47 · prototype

```
UE_API FLayeredMoveBase * FLayeredMove_AnimRootMotion::Clone() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271050)

<a id="sym-272252"></a>

## FLayeredMove_AnimRootMotion::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/AnimRootMotionLayeredMove.h, строка 49 · prototype

```
UE_API void FLayeredMove_AnimRootMotion::NetSerialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0272.md#sym-271051)

<a id="sym-272253"></a>

## FLayeredMove_AnimRootMotion::GetScriptStruct

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/AnimRootMotionLayeredMove.h, строка 51 · prototype

```
UE_API UScriptStruct * FLayeredMove_AnimRootMotion::GetScriptStruct() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271052)

<a id="sym-272254"></a>

## FLayeredMove_AnimRootMotion::ToSimpleString

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/AnimRootMotionLayeredMove.h, строка 53 · prototype

```
UE_API FString FLayeredMove_AnimRootMotion::ToSimpleString() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271053)

<a id="sym-272255"></a>

## FLayeredMove_AnimRootMotion::AddReferencedObjects

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/AnimRootMotionLayeredMove.h, строка 55 · prototype

```
UE_API void FLayeredMove_AnimRootMotion::AddReferencedObjects(class FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0272.md#sym-271054)

<a id="sym-272256"></a>

## FLayeredMove_AnimRootMotion::GetMontageState

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/AnimRootMotionLayeredMove.h, строка 58 · prototype

```
UE_API FMoverAnimMontageState FLayeredMove_AnimRootMotion::GetMontageState() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271055)

Комментарий исходника

```
FLayeredMove_MontageStateProvider
```

<a id="sym-272257"></a>

## FLayeredMove_AnimRootMotion_SimDriven::~FLayeredMove_AnimRootMotion_SimDriven

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/AnimRootMotionLayeredMove.h, строка 83 · prototype

```
FLayeredMove_AnimRootMotion_SimDriven::~FLayeredMove_AnimRootMotion_SimDriven()
```

Явное объявление · строки 83–83

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-272258"></a>

## FLayeredMove_AnimRootMotion_SimDriven::SupportsAsync

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/AnimRootMotionLayeredMove.h, строка 109 · function

```
bool FLayeredMove_AnimRootMotion_SimDriven::SupportsAsync() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 109–109

```
109 Возвращает true
```

<a id="sym-272259"></a>

## FLayeredMove_AnimRootMotion_SimDriven::OnStart_Async

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/AnimRootMotionLayeredMove.h, строка 111 · prototype

```
void FLayeredMove_AnimRootMotion_SimDriven::OnStart_Async(UMoverBlackboard * SimBlackboard,const FMoverTime & SimTime)
```

[Разбор связанной реализации](symbols-0272.md#sym-271056)

<a id="sym-272260"></a>

## FLayeredMove_AnimRootMotion_SimDriven::GenerateMove_Async

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/AnimRootMotionLayeredMove.h, строка 113 · prototype

```
UE_API bool FLayeredMove_AnimRootMotion_SimDriven::GenerateMove_Async(const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,UMoverBlackboard * SimBlackboard,FProposedMove & OutProposedMove)
```

[Разбор связанной реализации](symbols-0272.md#sym-271057)

<a id="sym-272261"></a>

## FLayeredMove_AnimRootMotion_SimDriven::Clone

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/AnimRootMotionLayeredMove.h, строка 115 · prototype

```
UE_API FLayeredMoveBase * FLayeredMove_AnimRootMotion_SimDriven::Clone() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271059)

<a id="sym-272262"></a>

## FLayeredMove_AnimRootMotion_SimDriven::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/AnimRootMotionLayeredMove.h, строка 117 · prototype

```
UE_API void FLayeredMove_AnimRootMotion_SimDriven::NetSerialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0272.md#sym-271060)

<a id="sym-272263"></a>

## FLayeredMove_AnimRootMotion_SimDriven::GetScriptStruct

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/AnimRootMotionLayeredMove.h, строка 119 · prototype

```
UE_API UScriptStruct * FLayeredMove_AnimRootMotion_SimDriven::GetScriptStruct() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271061)

<a id="sym-272264"></a>

## FLayeredMove_AnimRootMotion_SimDriven::ToSimpleString

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/AnimRootMotionLayeredMove.h, строка 121 · prototype

```
UE_API FString FLayeredMove_AnimRootMotion_SimDriven::ToSimpleString() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271062)

<a id="sym-272265"></a>

## FLayeredMove_AnimRootMotion_SimDriven::AppendMontageOutputEntry

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/AnimRootMotionLayeredMove.h, строка 124 · prototype

```
UE_API void FLayeredMove_AnimRootMotion_SimDriven::AppendMontageOutputEntry(TArray<FMoverSimDrivenMontageEntry> & OutEntries,const FMoverTimeStep & TimeStep) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271063)

Комментарий исходника

```
FLayeredMove_MontageStateProvider
```

<a id="sym-272266"></a>

## FMoverMotionWarpingInputs::Clone

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/AnimRootMotionWarpingTypes.h, строка 53 · prototype

```
FMoverDataStructBase * FMoverMotionWarpingInputs::Clone() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271064)

<a id="sym-272267"></a>

## FMoverMotionWarpingInputs::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/AnimRootMotionWarpingTypes.h, строка 54 · prototype

```
bool FMoverMotionWarpingInputs::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-0272.md#sym-271065)

<a id="sym-272268"></a>

## FMoverMotionWarpingInputs::GetScriptStruct

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/AnimRootMotionWarpingTypes.h, строка 55 · prototype

```
UScriptStruct * FMoverMotionWarpingInputs::GetScriptStruct() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271066)

<a id="sym-272269"></a>

## FMoverMotionWarpingInputs::ShouldReconcile

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/AnimRootMotionWarpingTypes.h, строка 56 · prototype

```
bool FMoverMotionWarpingInputs::ShouldReconcile(const FMoverDataStructBase & AuthorityState) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271067)

<a id="sym-272270"></a>

## FMoverMotionWarpingInputs::Interpolate

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/AnimRootMotionWarpingTypes.h, строка 57 · prototype

```
void FMoverMotionWarpingInputs::Interpolate(const FMoverDataStructBase & From,const FMoverDataStructBase & To,float Pct)
```

[Разбор связанной реализации](symbols-0272.md#sym-271068)

<a id="sym-272271"></a>

## FMoverMotionWarpingInputs::Merge

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/AnimRootMotionWarpingTypes.h, строка 58 · prototype

```
void FMoverMotionWarpingInputs::Merge(const FMoverDataStructBase & From)
```

[Разбор связанной реализации](symbols-0272.md#sym-271069)

<a id="sym-272272"></a>

## FLayeredMove_LinearVelocity::FLayeredMove_LinearVelocity

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.h, строка 33 · prototype

```
UE_API FLayeredMove_LinearVelocity::FLayeredMove_LinearVelocity()
```

[Разбор связанной реализации](symbols-0272.md#sym-271070)

<a id="sym-272273"></a>

## FLayeredMove_LinearVelocity::~FLayeredMove_LinearVelocity

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.h, строка 35 · prototype

```
FLayeredMove_LinearVelocity::~FLayeredMove_LinearVelocity()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-272274"></a>

## FLayeredMove_LinearVelocity::SupportsAsync

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.h, строка 50 · function

```
bool FLayeredMove_LinearVelocity::SupportsAsync() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 50–50

```
50 Возвращает true
```

<a id="sym-272275"></a>

## FLayeredMove_LinearVelocity::GenerateMove

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.h, строка 53 · prototype

```
UE_API bool FLayeredMove_LinearVelocity::GenerateMove(const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,const UMoverComponent * MoverComp,UMoverBlackboard * SimBlackboard,FProposedMove & OutProposedMove)
```

[Разбор связанной реализации](symbols-0272.md#sym-271071)

Комментарий исходника

```
Generate a movement
```

<a id="sym-272276"></a>

## FLayeredMove_LinearVelocity::GenerateMove_Async

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.h, строка 55 · prototype

```
UE_API bool FLayeredMove_LinearVelocity::GenerateMove_Async(const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,UMoverBlackboard * SimBlackboard,FProposedMove & OutProposedMove)
```

[Разбор связанной реализации](symbols-0272.md#sym-271072)

Комментарий исходника

```
Async safe version of movement generation (does not use MagnitudeOverTime)
```

<a id="sym-272277"></a>

## FLayeredMove_LinearVelocity::Clone

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.h, строка 57 · prototype

```
UE_API FLayeredMoveBase * FLayeredMove_LinearVelocity::Clone() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271073)

<a id="sym-272278"></a>

## FLayeredMove_LinearVelocity::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.h, строка 59 · prototype

```
UE_API void FLayeredMove_LinearVelocity::NetSerialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0272.md#sym-271074)

<a id="sym-272279"></a>

## FLayeredMove_LinearVelocity::GetScriptStruct

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.h, строка 61 · prototype

```
UE_API UScriptStruct * FLayeredMove_LinearVelocity::GetScriptStruct() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271075)

<a id="sym-272280"></a>

## FLayeredMove_LinearVelocity::ToSimpleString

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.h, строка 63 · prototype

```
UE_API FString FLayeredMove_LinearVelocity::ToSimpleString() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271076)

<a id="sym-272281"></a>

## FLayeredMove_LinearVelocity::AddReferencedObjects

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.h, строка 65 · prototype

```
UE_API void FLayeredMove_LinearVelocity::AddReferencedObjects(class FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0272.md#sym-271077)

<a id="sym-272282"></a>

## FLinearVelocityMoveData::Clone

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.h, строка 98 · function

```
FLayeredMoveInstancedData * FLinearVelocityMoveData::Clone() const
```

AST · строки 98–98

```
98 Возвращает new FLinearVelocityMoveData(*this)
```

<a id="sym-272283"></a>

## FLinearVelocityMoveData::GetScriptStruct

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.h, строка 99 · function

```
UScriptStruct * FLinearVelocityMoveData::GetScriptStruct() const
```

Возвращает результат StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–99

```
99 Возвращает StaticStruct()
```

<a id="sym-272284"></a>

## FLinearVelocityMoveData::ActivateFromContext

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.h, строка 109 · prototype

```
void FLinearVelocityMoveData::ActivateFromContext(const FLayeredMoveActivationParams * ActivationParams)
```

[Разбор связанной реализации](symbols-0272.md#sym-271078)

<a id="sym-272285"></a>

## FLinearVelocityMoveData::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.h, строка 110 · prototype

```
void FLinearVelocityMoveData::NetSerialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0272.md#sym-271079)

<a id="sym-272286"></a>

## ULinearVelocityMoveLogic::ULinearVelocityMoveLogic

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.h, строка 132 · prototype

```
UE_API ULinearVelocityMoveLogic::ULinearVelocityMoveLogic()
```

[Разбор связанной реализации](symbols-0272.md#sym-271080)

<a id="sym-272287"></a>

## ULinearVelocityMoveLogic::SupportsAsync

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.h, строка 134 · function

```
bool ULinearVelocityMoveLogic::SupportsAsync() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 134–134

```
134 Возвращает true
```

<a id="sym-272288"></a>

## ULinearVelocityMoveLogic::GenerateMove_Implementation

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.h, строка 137 · prototype

```
UE_API bool ULinearVelocityMoveLogic::GenerateMove_Implementation(const FMoverTimeStep & TimeStep,UMoverBlackboard * SimBlackboard,const FMoverTickStartData & StartState,FProposedMove & OutProposedMove)
```

[Разбор связанной реализации](symbols-0272.md#sym-271081)

<a id="sym-272289"></a>

## ULinearVelocityMoveLogic::GenerateMove_Async_Implementation

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.h, строка 138 · prototype

```
UE_API bool ULinearVelocityMoveLogic::GenerateMove_Async_Implementation(const FMoverTimeStep & TimeStep,UMoverBlackboard * SimBlackboard,const FMoverTickStartData & StartState,FProposedMove & OutProposedMove)
```

[Разбор связанной реализации](symbols-0272.md#sym-271082)

<a id="sym-272290"></a>

## FLayeredMove_JumpImpulseOverDuration::FLayeredMove_JumpImpulseOverDuration

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.h, строка 151 · prototype

```
UE_API FLayeredMove_JumpImpulseOverDuration::FLayeredMove_JumpImpulseOverDuration()
```

[Разбор связанной реализации](symbols-0272.md#sym-271083)

<a id="sym-272291"></a>

## FLayeredMove_JumpImpulseOverDuration::~FLayeredMove_JumpImpulseOverDuration

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.h, строка 153 · prototype

```
FLayeredMove_JumpImpulseOverDuration::~FLayeredMove_JumpImpulseOverDuration()
```

Явное объявление · строки 153–153

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-272292"></a>

## FLayeredMove_JumpImpulseOverDuration::GenerateMove

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.h, строка 160 · prototype

```
UE_API bool FLayeredMove_JumpImpulseOverDuration::GenerateMove(const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,const UMoverComponent * MoverComp,UMoverBlackboard * SimBlackboard,FProposedMove & OutProposedMove)
```

[Разбор связанной реализации](symbols-0272.md#sym-271084)

Комментарий исходника

```
Generate a movement
```

<a id="sym-272293"></a>

## FLayeredMove_JumpImpulseOverDuration::Clone

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.h, строка 162 · prototype

```
UE_API FLayeredMoveBase * FLayeredMove_JumpImpulseOverDuration::Clone() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271085)

<a id="sym-272294"></a>

## FLayeredMove_JumpImpulseOverDuration::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.h, строка 164 · prototype

```
UE_API void FLayeredMove_JumpImpulseOverDuration::NetSerialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0272.md#sym-271086)

<a id="sym-272295"></a>

## FLayeredMove_JumpImpulseOverDuration::GetScriptStruct

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.h, строка 166 · prototype

```
UE_API UScriptStruct * FLayeredMove_JumpImpulseOverDuration::GetScriptStruct() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271087)

<a id="sym-272296"></a>

## FLayeredMove_JumpImpulseOverDuration::ToSimpleString

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.h, строка 168 · prototype

```
UE_API FString FLayeredMove_JumpImpulseOverDuration::ToSimpleString() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271088)

<a id="sym-272297"></a>

## FLayeredMove_JumpImpulseOverDuration::AddReferencedObjects

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.h, строка 170 · prototype

```
UE_API void FLayeredMove_JumpImpulseOverDuration::AddReferencedObjects(class FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0272.md#sym-271089)

<a id="sym-272298"></a>

## FLayeredMove_JumpTo::FLayeredMove_JumpTo

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.h, строка 191 · prototype

```
UE_API FLayeredMove_JumpTo::FLayeredMove_JumpTo()
```

[Разбор связанной реализации](symbols-0272.md#sym-271090)

<a id="sym-272299"></a>

## FLayeredMove_JumpTo::~FLayeredMove_JumpTo

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.h, строка 192 · prototype

```
FLayeredMove_JumpTo::~FLayeredMove_JumpTo()
```

Явное объявление · строки 192–192

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-272300"></a>

## FLayeredMove_JumpTo::GenerateMove

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.h, строка 219 · prototype

```
UE_API bool FLayeredMove_JumpTo::GenerateMove(const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,const UMoverComponent * MoverComp,UMoverBlackboard * SimBlackboard,FProposedMove & OutProposedMove)
```

[Разбор связанной реализации](symbols-0272.md#sym-271091)

Комментарий исходника

```
Generate a movement
```

<a id="sym-272301"></a>

## FLayeredMove_JumpTo::Clone

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.h, строка 221 · prototype

```
UE_API FLayeredMoveBase * FLayeredMove_JumpTo::Clone() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271092)

<a id="sym-272302"></a>

## FLayeredMove_JumpTo::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.h, строка 223 · prototype

```
UE_API void FLayeredMove_JumpTo::NetSerialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0272.md#sym-271093)

<a id="sym-272303"></a>

## FLayeredMove_JumpTo::GetScriptStruct

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.h, строка 225 · prototype

```
UE_API UScriptStruct * FLayeredMove_JumpTo::GetScriptStruct() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271094)

<a id="sym-272304"></a>

## FLayeredMove_JumpTo::ToSimpleString

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.h, строка 227 · prototype

```
UE_API FString FLayeredMove_JumpTo::ToSimpleString() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271095)

<a id="sym-272305"></a>

## FLayeredMove_JumpTo::AddReferencedObjects

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.h, строка 229 · prototype

```
UE_API void FLayeredMove_JumpTo::AddReferencedObjects(class FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0272.md#sym-271096)

<a id="sym-272306"></a>

## FLayeredMove_JumpTo::GetPathOffset

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.h, строка 232 · prototype

```
UE_API FVector FLayeredMove_JumpTo::GetPathOffset(const float MoveFraction) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271097)

Комментарий исходника

```
helper function to apply movement vector offset from the PathOffsetCurve
```

<a id="sym-272307"></a>

## FLayeredMove_JumpTo::EvaluateFloatCurveAtFraction

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.h, строка 235 · prototype

```
UE_API float FLayeredMove_JumpTo::EvaluateFloatCurveAtFraction(const UCurveFloat & Curve,const float Fraction) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271098)

Комментарий исходника

```
Helper function to apply TimeMappingCurve to the layered move
```

<a id="sym-272308"></a>

## FLayeredMove_JumpTo::GetRelativeLocation

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.h, строка 238 · prototype

```
UE_API FVector FLayeredMove_JumpTo::GetRelativeLocation(float MoveFraction,const FRotator & Rotator) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271099)

Комментарий исходника

```
Helper function for calculating position in jump given move fraction of total time for move
```

<a id="sym-272309"></a>

## FLayeredMove_MoveTo::FLayeredMove_MoveTo

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.h, строка 257 · prototype

```
UE_API FLayeredMove_MoveTo::FLayeredMove_MoveTo()
```

[Разбор связанной реализации](symbols-0272.md#sym-271100)

<a id="sym-272310"></a>

## FLayeredMove_MoveTo::~FLayeredMove_MoveTo

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.h, строка 258 · prototype

```
FLayeredMove_MoveTo::~FLayeredMove_MoveTo()
```

Явное объявление · строки 258–258

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-272311"></a>

## FLayeredMove_MoveTo::GenerateMove

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.h, строка 281 · prototype

```
UE_API bool FLayeredMove_MoveTo::GenerateMove(const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,const UMoverComponent * MoverComp,UMoverBlackboard * SimBlackboard,FProposedMove & OutProposedMove)
```

[Разбор связанной реализации](symbols-0272.md#sym-271103)

Комментарий исходника

```
Generate a movement
```

<a id="sym-272312"></a>

## FLayeredMove_MoveTo::Clone

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.h, строка 283 · prototype

```
UE_API FLayeredMoveBase * FLayeredMove_MoveTo::Clone() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271104)

<a id="sym-272313"></a>

## FLayeredMove_MoveTo::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.h, строка 285 · prototype

```
UE_API void FLayeredMove_MoveTo::NetSerialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0272.md#sym-271105)

<a id="sym-272314"></a>

## FLayeredMove_MoveTo::GetScriptStruct

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.h, строка 287 · prototype

```
UE_API UScriptStruct * FLayeredMove_MoveTo::GetScriptStruct() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271106)

<a id="sym-272315"></a>

## FLayeredMove_MoveTo::ToSimpleString

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.h, строка 289 · prototype

```
UE_API FString FLayeredMove_MoveTo::ToSimpleString() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271107)

<a id="sym-272316"></a>

## FLayeredMove_MoveTo::AddReferencedObjects

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.h, строка 291 · prototype

```
UE_API void FLayeredMove_MoveTo::AddReferencedObjects(class FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0272.md#sym-271108)

<a id="sym-272317"></a>

## FLayeredMove_MoveTo::GetPathOffsetInWorldSpace

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.h, строка 295 · prototype

```
UE_API FVector FLayeredMove_MoveTo::GetPathOffsetInWorldSpace(const float MoveFraction) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271101)

Комментарий исходника

```
helper function to apply movement vector offset from the PathOffsetCurve
```

<a id="sym-272318"></a>

## FLayeredMove_MoveTo::EvaluateFloatCurveAtFraction

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.h, строка 298 · prototype

```
UE_API float FLayeredMove_MoveTo::EvaluateFloatCurveAtFraction(const UCurveFloat & Curve,const float Fraction) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271102)

Комментарий исходника

```
Helper function to apply TimeMappingCurve to the layered move
```

<a id="sym-272319"></a>

## FLayeredMove_MoveToDynamic::FLayeredMove_MoveToDynamic

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.h, строка 320 · prototype

```
UE_API FLayeredMove_MoveToDynamic::FLayeredMove_MoveToDynamic()
```

[Разбор связанной реализации](symbols-0272.md#sym-271109)

<a id="sym-272320"></a>

## FLayeredMove_MoveToDynamic::~FLayeredMove_MoveToDynamic

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.h, строка 321 · prototype

```
FLayeredMove_MoveToDynamic::~FLayeredMove_MoveToDynamic()
```

Явное объявление · строки 321–321

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-272321"></a>

## FLayeredMove_MoveToDynamic::GenerateMove

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.h, строка 328 · prototype

```
UE_API bool FLayeredMove_MoveToDynamic::GenerateMove(const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,const UMoverComponent * MoverComp,UMoverBlackboard * SimBlackboard,FProposedMove & OutProposedMove)
```

[Разбор связанной реализации](symbols-0272.md#sym-271110)

Комментарий исходника

```
Generate a movement
```

<a id="sym-272322"></a>

## FLayeredMove_MoveToDynamic::Clone

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.h, строка 330 · prototype

```
UE_API FLayeredMoveBase * FLayeredMove_MoveToDynamic::Clone() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271111)

<a id="sym-272323"></a>

## FLayeredMove_MoveToDynamic::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.h, строка 332 · prototype

```
UE_API void FLayeredMove_MoveToDynamic::NetSerialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0272.md#sym-271112)

<a id="sym-272324"></a>

## FLayeredMove_MoveToDynamic::GetScriptStruct

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.h, строка 334 · prototype

```
UE_API UScriptStruct * FLayeredMove_MoveToDynamic::GetScriptStruct() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271113)

<a id="sym-272325"></a>

## FLayeredMove_MoveToDynamic::ToSimpleString

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.h, строка 336 · prototype

```
UE_API FString FLayeredMove_MoveToDynamic::ToSimpleString() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271114)

<a id="sym-272326"></a>

## FLayeredMove_MoveToDynamic::AddReferencedObjects

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.h, строка 338 · prototype

```
UE_API void FLayeredMove_MoveToDynamic::AddReferencedObjects(class FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0272.md#sym-271115)

<a id="sym-272327"></a>

## FLayeredMove_RadialImpulse::FLayeredMove_RadialImpulse

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.h, строка 357 · prototype

```
UE_API FLayeredMove_RadialImpulse::FLayeredMove_RadialImpulse()
```

[Разбор связанной реализации](symbols-0272.md#sym-271116)

<a id="sym-272328"></a>

## FLayeredMove_RadialImpulse::~FLayeredMove_RadialImpulse

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.h, строка 358 · prototype

```
FLayeredMove_RadialImpulse::~FLayeredMove_RadialImpulse()
```

Явное объявление · строки 358–358

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-272329"></a>

## FLayeredMove_RadialImpulse::GenerateMove

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.h, строка 401 · prototype

```
UE_API bool FLayeredMove_RadialImpulse::GenerateMove(const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,const UMoverComponent * MoverComp,UMoverBlackboard * SimBlackboard,FProposedMove & OutProposedMove)
```

[Разбор связанной реализации](symbols-0272.md#sym-271117)

Комментарий исходника

```
Generate a movement
```

<a id="sym-272330"></a>

## FLayeredMove_RadialImpulse::Clone

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.h, строка 403 · prototype

```
UE_API FLayeredMoveBase * FLayeredMove_RadialImpulse::Clone() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271118)

<a id="sym-272331"></a>

## FLayeredMove_RadialImpulse::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.h, строка 405 · prototype

```
UE_API void FLayeredMove_RadialImpulse::NetSerialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0272.md#sym-271119)

<a id="sym-272332"></a>

## FLayeredMove_RadialImpulse::GetScriptStruct

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.h, строка 407 · prototype

```
UE_API UScriptStruct * FLayeredMove_RadialImpulse::GetScriptStruct() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271120)

<a id="sym-272333"></a>

## FLayeredMove_RadialImpulse::ToSimpleString

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.h, строка 409 · prototype

```
UE_API FString FLayeredMove_RadialImpulse::ToSimpleString() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271121)

<a id="sym-272334"></a>

## FLayeredMove_RadialImpulse::AddReferencedObjects

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.h, строка 411 · prototype

```
UE_API void FLayeredMove_RadialImpulse::AddReferencedObjects(class FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0272.md#sym-271122)

<a id="sym-272335"></a>

## FLaunchMoveData::Clone

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/LaunchMove.h, строка 32 · function

```
FLayeredMoveInstancedData * FLaunchMoveData::Clone() const
```

AST · строки 32–32

```
32 Возвращает new FLaunchMoveData(*this)
```

<a id="sym-272336"></a>

## FLaunchMoveData::GetScriptStruct

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/LaunchMove.h, строка 33 · function

```
UScriptStruct * FLaunchMoveData::GetScriptStruct() const
```

Возвращает результат StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает StaticStruct()
```

<a id="sym-272337"></a>

## FLaunchMoveData::ActivateFromContext

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/LaunchMove.h, строка 43 · prototype

```
void FLaunchMoveData::ActivateFromContext(const FLayeredMoveActivationParams * ActivationParams)
```

[Разбор связанной реализации](symbols-0272.md#sym-271123)

<a id="sym-272338"></a>

## FLaunchMoveData::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/LaunchMove.h, строка 45 · prototype

```
void FLaunchMoveData::NetSerialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0272.md#sym-271124)

<a id="sym-272339"></a>

## ULaunchMoveLogic::ULaunchMoveLogic

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/LaunchMove.h, строка 55 · prototype

```
UE_API ULaunchMoveLogic::ULaunchMoveLogic()
```

[Разбор связанной реализации](symbols-0272.md#sym-271125)

<a id="sym-272340"></a>

## ULaunchMoveLogic::SupportsAsync

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/LaunchMove.h, строка 66 · function

```
bool ULaunchMoveLogic::SupportsAsync() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 66–66

```
66 Возвращает true
```

<a id="sym-272341"></a>

## ULaunchMoveLogic::GenerateMove_Implementation

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/LaunchMove.h, строка 69 · prototype

```
UE_API bool ULaunchMoveLogic::GenerateMove_Implementation(const FMoverTimeStep & TimeStep,UMoverBlackboard * SimBlackboard,const FMoverTickStartData & StartState,FProposedMove & OutProposedMove)
```

[Разбор связанной реализации](symbols-0272.md#sym-271126)

<a id="sym-272342"></a>

## ULaunchMoveLogic::GenerateMove_Async_Implementation

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/LaunchMove.h, строка 70 · prototype

```
UE_API bool ULaunchMoveLogic::GenerateMove_Async_Implementation(const FMoverTimeStep & TimeStep,UMoverBlackboard * SimBlackboard,const FMoverTickStartData & StartState,FProposedMove & OutProposedMove)
```

[Разбор связанной реализации](symbols-0272.md#sym-271127)

<a id="sym-272343"></a>

## FLayeredMove_Launch::FLayeredMove_Launch

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/LaunchMove.h, строка 79 · prototype

```
UE_API FLayeredMove_Launch::FLayeredMove_Launch()
```

[Разбор связанной реализации](symbols-0272.md#sym-271129)

<a id="sym-272344"></a>

## FLayeredMove_Launch::~FLayeredMove_Launch

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/LaunchMove.h, строка 80 · prototype

```
FLayeredMove_Launch::~FLayeredMove_Launch()
```

Явное объявление · строки 80–80

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-272345"></a>

## FLayeredMove_Launch::SupportsAsync

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/LaunchMove.h, строка 90 · function

```
bool FLayeredMove_Launch::SupportsAsync() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 90–90

```
90 Возвращает true
```

<a id="sym-272346"></a>

## FLayeredMove_Launch::GenerateMove

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/LaunchMove.h, строка 93 · prototype

```
UE_API bool FLayeredMove_Launch::GenerateMove(const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,const UMoverComponent * MoverComp,UMoverBlackboard * SimBlackboard,FProposedMove & OutProposedMove)
```

[Разбор связанной реализации](symbols-0272.md#sym-271130)

Комментарий исходника

```
Generate a movement
```

<a id="sym-272347"></a>

## FLayeredMove_Launch::GenerateMove_Async

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/LaunchMove.h, строка 94 · prototype

```
UE_API bool FLayeredMove_Launch::GenerateMove_Async(const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,UMoverBlackboard * SimBlackboard,FProposedMove & OutProposedMove)
```

[Разбор связанной реализации](symbols-0272.md#sym-271128)

<a id="sym-272348"></a>

## FLayeredMove_Launch::Clone

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/LaunchMove.h, строка 96 · prototype

```
UE_API FLayeredMoveBase * FLayeredMove_Launch::Clone() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271131)

<a id="sym-272349"></a>

## FLayeredMove_Launch::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/LaunchMove.h, строка 98 · prototype

```
UE_API void FLayeredMove_Launch::NetSerialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0272.md#sym-271132)

<a id="sym-272350"></a>

## FLayeredMove_Launch::GetScriptStruct

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/LaunchMove.h, строка 100 · prototype

```
UE_API UScriptStruct * FLayeredMove_Launch::GetScriptStruct() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271133)

<a id="sym-272351"></a>

## FLayeredMove_Launch::ToSimpleString

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/LaunchMove.h, строка 102 · prototype

```
UE_API FString FLayeredMove_Launch::ToSimpleString() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271134)

<a id="sym-272352"></a>

## FLayeredMove_Launch::AddReferencedObjects

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/LaunchMove.h, строка 104 · prototype

```
UE_API void FLayeredMove_Launch::AddReferencedObjects(class FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0272.md#sym-271135)

<a id="sym-272353"></a>

## FMoverAnimMontageState::Reset

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/MontageStateProvider.h, строка 55 · prototype

```
void FMoverAnimMontageState::Reset()
```

[Разбор связанной реализации](symbols-0272.md#sym-271136)

<a id="sym-272354"></a>

## FMoverAnimMontageState::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/MontageStateProvider.h, строка 56 · prototype

```
void FMoverAnimMontageState::NetSerialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0272.md#sym-271137)

<a id="sym-272355"></a>

## FLayeredMove_MontageStateProvider::AppendMontageOutputEntry

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/MontageStateProvider.h, строка 71 · function

```
void FLayeredMove_MontageStateProvider::AppendMontageOutputEntry(TArray<FMoverSimDrivenMontageEntry> & OutEntries,const FMoverTimeStep & TimeStep) const
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-272356"></a>

## FLayeredMove_MontageStateProvider::GetMontageState

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/MontageStateProvider.h, строка 73 · function

```
FMoverAnimMontageState FLayeredMove_MontageStateProvider::GetMontageState() const
```

AST · строки 73–77

```
75 Вызывает checkNoEntry()
76 Возвращает FMoverAnimMontageState()
```

<a id="sym-272357"></a>

## FLayeredMove_MultiJump::FLayeredMove_MultiJump

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/MultiJumpLayeredMove.h, строка 21 · prototype

```
UE_API FLayeredMove_MultiJump::FLayeredMove_MultiJump()
```

[Разбор связанной реализации](symbols-0272.md#sym-271138)

<a id="sym-272358"></a>

## FLayeredMove_MultiJump::~FLayeredMove_MultiJump

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/MultiJumpLayeredMove.h, строка 22 · prototype

```
FLayeredMove_MultiJump::~FLayeredMove_MultiJump()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-272359"></a>

## FLayeredMove_MultiJump::WantsToJump

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/MultiJumpLayeredMove.h, строка 33 · prototype

```
UE_API bool FLayeredMove_MultiJump::WantsToJump(const FMoverInputCmdContext & InputCmd)
```

[Разбор связанной реализации](symbols-0272.md#sym-271139)

Комментарий исходника

```
returns true if input context has state that the actor wants to jump
```

<a id="sym-272360"></a>

## FLayeredMove_MultiJump::GenerateMove

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/MultiJumpLayeredMove.h, строка 36 · prototype

```
UE_API bool FLayeredMove_MultiJump::GenerateMove(const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,const UMoverComponent * MoverComp,UMoverBlackboard * SimBlackboard,FProposedMove & OutProposedMove)
```

[Разбор связанной реализации](symbols-0272.md#sym-271140)

Комментарий исходника

```
Generate a movement
```

<a id="sym-272361"></a>

## FLayeredMove_MultiJump::Clone

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/MultiJumpLayeredMove.h, строка 38 · prototype

```
UE_API FLayeredMoveBase * FLayeredMove_MultiJump::Clone() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271141)

<a id="sym-272362"></a>

## FLayeredMove_MultiJump::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/MultiJumpLayeredMove.h, строка 40 · prototype

```
UE_API void FLayeredMove_MultiJump::NetSerialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0272.md#sym-271142)

<a id="sym-272363"></a>

## FLayeredMove_MultiJump::GetScriptStruct

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/MultiJumpLayeredMove.h, строка 42 · prototype

```
UE_API UScriptStruct * FLayeredMove_MultiJump::GetScriptStruct() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271143)

<a id="sym-272364"></a>

## FLayeredMove_MultiJump::ToSimpleString

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/MultiJumpLayeredMove.h, строка 44 · prototype

```
UE_API FString FLayeredMove_MultiJump::ToSimpleString() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271144)

<a id="sym-272365"></a>

## FLayeredMove_MultiJump::AddReferencedObjects

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/MultiJumpLayeredMove.h, строка 46 · prototype

```
UE_API void FLayeredMove_MultiJump::AddReferencedObjects(class FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0272.md#sym-271145)

<a id="sym-272366"></a>

## FLayeredMove_MultiJump::PerformJump

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/MultiJumpLayeredMove.h, строка 55 · prototype

```
UE_API bool FLayeredMove_MultiJump::PerformJump(const FMoverDefaultSyncState * SyncState,const FMoverTimeStep & TimeStep,const UMoverComponent * MoverComp,FProposedMove & OutProposedMove)
```

[Разбор связанной реализации](symbols-0272.md#sym-271146)

<a id="sym-272367"></a>

## UE_DECLARE_GAMEPLAY_TAG_EXTERN

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/RootMotionAttributeLayeredMove.h, строка 12 · prototype

```
UE_DECLARE_GAMEPLAY_TAG_EXTERN(Mover_AnimRootMotion_MeshAttribute)
```

[Одноимённые определения макроса](macros.md#macro-1922)

<a id="sym-272368"></a>

## FLayeredMove_RootMotionAttribute::FLayeredMove_RootMotionAttribute

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/RootMotionAttributeLayeredMove.h, строка 23 · prototype

```
UE_API FLayeredMove_RootMotionAttribute::FLayeredMove_RootMotionAttribute()
```

[Разбор связанной реализации](symbols-0272.md#sym-271147)

<a id="sym-272369"></a>

## FLayeredMove_RootMotionAttribute::~FLayeredMove_RootMotionAttribute

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/RootMotionAttributeLayeredMove.h, строка 24 · prototype

```
FLayeredMove_RootMotionAttribute::~FLayeredMove_RootMotionAttribute()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-272370"></a>

## FLayeredMove_RootMotionAttribute::GenerateMove

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/RootMotionAttributeLayeredMove.h, строка 37 · prototype

```
UE_API bool FLayeredMove_RootMotionAttribute::GenerateMove(const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,const UMoverComponent * MoverComp,UMoverBlackboard * SimBlackboard,FProposedMove & OutProposedMove)
```

[Разбор связанной реализации](symbols-0272.md#sym-271148)

Комментарий исходника

```
Generate a movement
```

<a id="sym-272371"></a>

## FLayeredMove_RootMotionAttribute::HasGameplayTag

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/RootMotionAttributeLayeredMove.h, строка 39 · prototype

```
UE_API bool FLayeredMove_RootMotionAttribute::HasGameplayTag(FGameplayTag TagToFind,bool bExactMatch) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271149)

<a id="sym-272372"></a>

## FLayeredMove_RootMotionAttribute::Clone

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/RootMotionAttributeLayeredMove.h, строка 41 · prototype

```
UE_API FLayeredMoveBase * FLayeredMove_RootMotionAttribute::Clone() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271150)

<a id="sym-272373"></a>

## FLayeredMove_RootMotionAttribute::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/RootMotionAttributeLayeredMove.h, строка 43 · prototype

```
UE_API void FLayeredMove_RootMotionAttribute::NetSerialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0272.md#sym-271151)

<a id="sym-272374"></a>

## FLayeredMove_RootMotionAttribute::GetScriptStruct

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/RootMotionAttributeLayeredMove.h, строка 45 · prototype

```
UE_API UScriptStruct * FLayeredMove_RootMotionAttribute::GetScriptStruct() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271152)

<a id="sym-272375"></a>

## FLayeredMove_RootMotionAttribute::ToSimpleString

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/RootMotionAttributeLayeredMove.h, строка 47 · prototype

```
UE_API FString FLayeredMove_RootMotionAttribute::ToSimpleString() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271153)

<a id="sym-272376"></a>

## FLayeredMove_RootMotionAttribute::AddReferencedObjects

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/LayeredMoves/RootMotionAttributeLayeredMove.h, строка 49 · prototype

```
UE_API void FLayeredMove_RootMotionAttribute::AddReferencedObjects(class FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0272.md#sym-271154)

<a id="sym-272377"></a>

## UAsyncFallingMode::UAsyncFallingMode

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/AsyncFallingMode.h, строка 25 · prototype

```
UE_API UAsyncFallingMode::UAsyncFallingMode(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0272.md#sym-271155)

<a id="sym-272378"></a>

## UAsyncFallingMode::OnRegistered

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/AsyncFallingMode.h, строка 27 · prototype

```
UE_API void UAsyncFallingMode::OnRegistered(const FName ModeName,const FMoverSimContext & SimContext)
```

[Разбор связанной реализации](symbols-0272.md#sym-271158)

<a id="sym-272379"></a>

## UAsyncFallingMode::OnUnregistered

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/AsyncFallingMode.h, строка 28 · prototype

```
UE_API void UAsyncFallingMode::OnUnregistered(const FMoverSimContext & SimContext)
```

[Разбор связанной реализации](symbols-0272.md#sym-271159)

<a id="sym-272380"></a>

## UAsyncFallingMode::GenerateMove_Implementation

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/AsyncFallingMode.h, строка 29 · prototype

```
UE_API void UAsyncFallingMode::GenerateMove_Implementation(const FMoverSimContext & SimContext,const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,FProposedMove & OutProposedMove) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271156)

<a id="sym-272381"></a>

## UAsyncFallingMode::SimulationTick_Implementation

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/AsyncFallingMode.h, строка 30 · prototype

```
UE_API void UAsyncFallingMode::SimulationTick_Implementation(const FSimulationTickParams & Params,FMoverTickEndData & OutputState)
```

[Разбор связанной реализации](symbols-0272.md#sym-271157)

<a id="sym-272382"></a>

## UAsyncFallingMode::ProcessLanded

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/AsyncFallingMode.h, строка 92 · prototype

```
UE_API void UAsyncFallingMode::ProcessLanded(const FFloorCheckResult & FloorResult,FVector Location,FVector & Velocity,FRelativeBaseInfo & BaseInfo,FMoverTickEndData & TickEndData) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271160)

Комментарий исходника

```
Is called at the end of the tick in falling mode. Handles checking any landings that should occur and switching to specific modes
(i.e. landing on a walkable surface would switch to the walking movement mode)
```

<a id="sym-272383"></a>

## UAsyncFallingMode::CaptureFinalState

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/AsyncFallingMode.h, строка 94 · prototype

```
UE_API void UAsyncFallingMode::CaptureFinalState(const FMoverDefaultSyncState * StartSyncState,const FVector FinalLocation,const FRotator FinalRotation,const FFloorCheckResult & FloorResult,float DeltaSeconds,float DeltaSecondsUsed,const FVector & AngularVelocityDegrees,FMoverDefaultSyncState & OutputSyncState,FMoverTickEndData & TickEndData,FMovementRecord & Record) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271161)

<a id="sym-272384"></a>

## UAsyncFlyingMode::OnRegistered

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/AsyncFlyingMode.h, строка 33 · prototype

```
UE_API void UAsyncFlyingMode::OnRegistered(const FName ModeName,const FMoverSimContext & SimContext)
```

[Разбор связанной реализации](symbols-0272.md#sym-271165)

<a id="sym-272385"></a>

## UAsyncFlyingMode::OnUnregistered

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/AsyncFlyingMode.h, строка 34 · prototype

```
UE_API void UAsyncFlyingMode::OnUnregistered(const FMoverSimContext & SimContext)
```

[Разбор связанной реализации](symbols-0272.md#sym-271166)

<a id="sym-272386"></a>

## UAsyncFlyingMode::GenerateMove_Implementation

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/AsyncFlyingMode.h, строка 35 · prototype

```
UE_API void UAsyncFlyingMode::GenerateMove_Implementation(const FMoverSimContext & SimContext,const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,FProposedMove & OutProposedMove) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271163)

<a id="sym-272387"></a>

## UAsyncFlyingMode::SimulationTick_Implementation

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/AsyncFlyingMode.h, строка 36 · prototype

```
UE_API void UAsyncFlyingMode::SimulationTick_Implementation(const FSimulationTickParams & Params,FMoverTickEndData & OutputState)
```

[Разбор связанной реализации](symbols-0272.md#sym-271164)

<a id="sym-272388"></a>

## UAsyncNavWalkingMode::UAsyncNavWalkingMode

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/AsyncNavWalkingMode.h, строка 30 · prototype

```
UE_API UAsyncNavWalkingMode::UAsyncNavWalkingMode()
```

[Разбор связанной реализации](symbols-0272.md#sym-271167)

<a id="sym-272389"></a>

## UAsyncNavWalkingMode::Activate

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/AsyncNavWalkingMode.h, строка 32 · prototype

```
UE_API void UAsyncNavWalkingMode::Activate(const FMoverEventContext & Context,FName PrevModeName,const FMoverSimContext & SimContext,const FMoverTickStartData & StartState,FMoverSyncState * OutSyncState,FMoverAuxStateContext * OutAuxState)
```

[Разбор связанной реализации](symbols-0272.md#sym-271173)

<a id="sym-272390"></a>

## UAsyncNavWalkingMode::SimulationTick_Implementation

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/AsyncNavWalkingMode.h, строка 33 · prototype

```
UE_API void UAsyncNavWalkingMode::SimulationTick_Implementation(const FSimulationTickParams & Params,FMoverTickEndData & OutputState)
```

[Разбор связанной реализации](symbols-0272.md#sym-271169)

<a id="sym-272391"></a>

## UAsyncNavWalkingMode::GenerateMove_Implementation

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/AsyncNavWalkingMode.h, строка 34 · prototype

```
UE_API void UAsyncNavWalkingMode::GenerateMove_Implementation(const FMoverSimContext & SimContext,const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,FProposedMove & OutProposedMove) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271168)

<a id="sym-272392"></a>

## UAsyncNavWalkingMode::FindNavFloor

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/AsyncNavWalkingMode.h, строка 94 · prototype

```
UE_API bool UAsyncNavWalkingMode::FindNavFloor(const FVector & TestLocation,FNavLocation & OutNavFloorLocation,const INavigationDataInterface * NavData) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271170)

Комментарий исходника

```
Project a location to navmesh to find adjusted height.
@param TestLocation			Location to project
@param OutNavFloorLocation	Location on navmesh
@param NavData				NavigationDataInterface to search TestLocation for
@return True if projection was performed (successfully or not)
```

<a id="sym-272393"></a>

## UAsyncNavWalkingMode::GetTurnGenerator

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/AsyncNavWalkingMode.h, строка 98 · prototype

```
UE_API UObject * UAsyncNavWalkingMode::GetTurnGenerator()
```

[Разбор связанной реализации](symbols-0272.md#sym-271171)

Комментарий исходника

```
Returns the active turn generator. Note: you will need to cast the return value to the generator you expect to get, it can also be none
```

<a id="sym-272394"></a>

## UAsyncNavWalkingMode::SetTurnGeneratorClass

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/AsyncNavWalkingMode.h, строка 102 · prototype

```
UE_API void UAsyncNavWalkingMode::SetTurnGeneratorClass(TSubclassOf<UObject> TurnGeneratorClass)
```

[Разбор связанной реализации](symbols-0272.md#sym-271172)

Комментарий исходника

```
Sets the active turn generator to use the class provided. Note: To set it back to the default implementation pass in none
```

<a id="sym-272395"></a>

## UAsyncNavWalkingMode::GetNavData

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/AsyncNavWalkingMode.h, строка 120 · prototype

```
UE_API const INavigationDataInterface * UAsyncNavWalkingMode::GetNavData() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271174)

Комментарий исходника

```
Get Navigation data for the actor. Returns null if there is no associated nav data.
```

<a id="sym-272396"></a>

## UAsyncNavWalkingMode::FindBestNavMeshLocation

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/AsyncNavWalkingMode.h, строка 123 · prototype

```
UE_API void UAsyncNavWalkingMode::FindBestNavMeshLocation(const FVector & TraceStart,const FVector & TraceEnd,const FVector & CurrentFeetLocation,const FVector & TargetNavLocation,FHitResult & OutHitResult) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271175)

Комментарий исходника

```
Performs trace for ProjectLocationFromNavMesh
```

<a id="sym-272397"></a>

## UAsyncNavWalkingMode::ProjectLocationFromNavMesh

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/AsyncNavWalkingMode.h, строка 130 · prototype

```
UE_API FVector UAsyncNavWalkingMode::ProjectLocationFromNavMesh(float DeltaSeconds,const FVector & CurrentFeetLocation,const FVector & TargetNavLocation,float UpOffset,float DownOffset)
```

[Разбор связанной реализации](symbols-0272.md#sym-271180)

Комментарий исходника

```
Attempts to better align navmesh walking actors with underlying geometry (sometimes
navmesh can differ quite significantly from geometry).
Updates CachedProjectedNavMeshHitResult, access this for more info about hits.
```

<a id="sym-272398"></a>

## UAsyncNavWalkingMode::OnRegistered

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/AsyncNavWalkingMode.h, строка 133 · prototype

```
UE_API void UAsyncNavWalkingMode::OnRegistered(const FName ModeName,const FMoverSimContext & SimContext)
```

[Разбор связанной реализации](symbols-0272.md#sym-271181)

<a id="sym-272399"></a>

## UAsyncNavWalkingMode::OnUnregistered

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/AsyncNavWalkingMode.h, строка 134 · prototype

```
UE_API void UAsyncNavWalkingMode::OnUnregistered(const FMoverSimContext & SimContext)
```

[Разбор связанной реализации](symbols-0272.md#sym-271182)

<a id="sym-272400"></a>

## UAsyncNavWalkingMode::CaptureOutputState

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/AsyncNavWalkingMode.h, строка 136 · prototype

```
UE_API void UAsyncNavWalkingMode::CaptureOutputState(const FMoverDefaultSyncState & StartSyncState,const FVector & FinalLocation,const FRotator & FinalRotation,const FMovementRecord & Record,const FVector & AngularVelocityDegrees,FMoverDefaultSyncState & OutputSyncState,FMoverTickEndData & OutputState) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271183)

<a id="sym-272401"></a>

## UAsyncWalkingMode::UAsyncWalkingMode

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/AsyncWalkingMode.h, строка 28 · prototype

```
UE_API UAsyncWalkingMode::UAsyncWalkingMode(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0272.md#sym-271184)

<a id="sym-272402"></a>

## UAsyncWalkingMode::Activate

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/AsyncWalkingMode.h, строка 30 · prototype

```
UE_API void UAsyncWalkingMode::Activate(const FMoverEventContext & Context,FName PrevModeName,const FMoverSimContext & SimContext,const FMoverTickStartData & StartState,FMoverSyncState * OutSyncState,FMoverAuxStateContext * OutAuxState)
```

[Разбор связанной реализации](symbols-0272.md#sym-271185)

<a id="sym-272403"></a>

## UAsyncWalkingMode::GenerateMove_Implementation

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/AsyncWalkingMode.h, строка 31 · prototype

```
UE_API void UAsyncWalkingMode::GenerateMove_Implementation(const FMoverSimContext & SimContext,const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,FProposedMove & OutProposedMove) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271186)

<a id="sym-272404"></a>

## UAsyncWalkingMode::SimulationTick_Implementation

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/AsyncWalkingMode.h, строка 32 · prototype

```
UE_API void UAsyncWalkingMode::SimulationTick_Implementation(const FSimulationTickParams & Params,FMoverTickEndData & OutputState)
```

[Разбор связанной реализации](symbols-0272.md#sym-271187)

<a id="sym-272405"></a>

## UAsyncWalkingMode::GetTurnGenerator

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/AsyncWalkingMode.h, строка 36 · prototype

```
UE_API UObject * UAsyncWalkingMode::GetTurnGenerator()
```

[Разбор связанной реализации](symbols-0272.md#sym-271188)

Комментарий исходника

```
Returns the active turn generator. Note: you will need to cast the return value to the generator you expect to get, it can also be none
```

<a id="sym-272406"></a>

## UAsyncWalkingMode::SetTurnGeneratorClass

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/AsyncWalkingMode.h, строка 40 · prototype

```
UE_API void UAsyncWalkingMode::SetTurnGeneratorClass(TSubclassOf<UObject> TurnGeneratorClass)
```

[Разбор связанной реализации](symbols-0272.md#sym-271189)

Комментарий исходника

```
Sets the active turn generator to use the class provided. Note: To set it back to the default implementation pass in none
```

<a id="sym-272407"></a>

## UAsyncWalkingMode::OnRegistered

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/AsyncWalkingMode.h, строка 52 · prototype

```
UE_API void UAsyncWalkingMode::OnRegistered(const FName ModeName,const FMoverSimContext & SimContext)
```

[Разбор связанной реализации](symbols-0272.md#sym-271190)

<a id="sym-272408"></a>

## UAsyncWalkingMode::OnUnregistered

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/AsyncWalkingMode.h, строка 53 · prototype

```
UE_API void UAsyncWalkingMode::OnUnregistered(const FMoverSimContext & SimContext)
```

[Разбор связанной реализации](symbols-0272.md#sym-271191)

<a id="sym-272409"></a>

## UAsyncWalkingMode::CaptureFinalState

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/AsyncWalkingMode.h, строка 55 · prototype

```
UE_API void UAsyncWalkingMode::CaptureFinalState(const FMoverDefaultSyncState * StartingState,const FVector FinalLocation,const FRotator FinalRotation,bool bDidAttemptMovement,const FFloorCheckResult & FloorResult,const FMovementRecord & Record,const FVector & AngularVelocityDegrees,FMoverDefaultSyncState & OutputSyncState) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271192)

<a id="sym-272410"></a>

## UAsyncWalkingMode::UpdateFloorAndBaseInfo

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/AsyncWalkingMode.h, строка 57 · prototype

```
UE_API FRelativeBaseInfo UAsyncWalkingMode::UpdateFloorAndBaseInfo(const FFloorCheckResult & FloorResult,FVector CurrentLocation) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271193)

<a id="sym-272411"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/FallingMode.h, строка 15 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FMover_OnLanded,const FName &,NextMovementModeName,const FHitResult &,HitResult)
```

Явное объявление · строки 15–15

```
Объявляет многоадресный делегат. Аргументы объявления — (FMover_OnLanded,const FName &,NextMovementModeName,const FHitResult &,HitResult). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-272412"></a>

## UFallingMode::GenerateMove_Implementation

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/FallingMode.h, строка 27 · prototype

```
UE_API void UFallingMode::GenerateMove_Implementation(const FMoverSimContext & SimContext,const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,FProposedMove & OutProposedMove) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271195)

<a id="sym-272413"></a>

## UFallingMode::SimulationTick_Implementation

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/FallingMode.h, строка 29 · prototype

```
UE_API void UFallingMode::SimulationTick_Implementation(const FSimulationTickParams & Params,FMoverTickEndData & OutputState)
```

[Разбор связанной реализации](symbols-0272.md#sym-271196)

<a id="sym-272414"></a>

## UFallingMode::ProcessLanded

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/FallingMode.h, строка 100 · prototype

```
UE_API void UFallingMode::ProcessLanded(const FFloorCheckResult & FloorResult,FVector Location,FVector & Velocity,FRelativeBaseInfo & BaseInfo,FMoverTickEndData & TickEndData) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271199)

Комментарий исходника

```
Is called at the end of the tick in falling mode. Handles checking any landings that should occur and switching to specific modes
(i.e. landing on a walkable surface would switch to the walking movement mode)
```

<a id="sym-272415"></a>

## UFallingMode::OnRegistered

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/FallingMode.h, строка 102 · prototype

```
UE_API void UFallingMode::OnRegistered(const FName ModeName,const FMoverSimContext & SimContext)
```

[Разбор связанной реализации](symbols-0272.md#sym-271197)

<a id="sym-272416"></a>

## UFallingMode::OnUnregistered

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/FallingMode.h, строка 103 · prototype

```
UE_API void UFallingMode::OnUnregistered(const FMoverSimContext & SimContext)
```

[Разбор связанной реализации](symbols-0272.md#sym-271198)

<a id="sym-272417"></a>

## UFallingMode::CaptureFinalState

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/FallingMode.h, строка 105 · prototype

```
UE_API void UFallingMode::CaptureFinalState(USceneComponent * UpdatedComponent,const FMoverDefaultSyncState & StartSyncState,const FFloorCheckResult & FloorResult,float DeltaSeconds,float DeltaSecondsUsed,const FVector & AngularVelocityDegrees,FMoverDefaultSyncState & OutputSyncState,FMoverTickEndData & TickEndData,FMovementRecord & Record) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271200)

<a id="sym-272418"></a>

## UFlyingMode::GenerateMove_Implementation

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/FlyingMode.h, строка 32 · prototype

```
UE_API void UFlyingMode::GenerateMove_Implementation(const FMoverSimContext & SimContext,const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,FProposedMove & OutProposedMove) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271202)

<a id="sym-272419"></a>

## UFlyingMode::SimulationTick_Implementation

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/FlyingMode.h, строка 34 · prototype

```
UE_API void UFlyingMode::SimulationTick_Implementation(const FSimulationTickParams & Params,FMoverTickEndData & OutputState)
```

[Разбор связанной реализации](symbols-0272.md#sym-271203)

<a id="sym-272420"></a>

## UFlyingMode::OnRegistered

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/FlyingMode.h, строка 37 · prototype

```
UE_API void UFlyingMode::OnRegistered(const FName ModeName,const FMoverSimContext & SimContext)
```

[Разбор связанной реализации](symbols-0272.md#sym-271205)

<a id="sym-272421"></a>

## UFlyingMode::OnUnregistered

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/FlyingMode.h, строка 38 · prototype

```
UE_API void UFlyingMode::OnUnregistered(const FMoverSimContext & SimContext)
```

[Разбор связанной реализации](symbols-0272.md#sym-271206)

<a id="sym-272422"></a>

## UFlyingMode::CaptureFinalState

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/FlyingMode.h, строка 40 · prototype

```
UE_API void UFlyingMode::CaptureFinalState(USceneComponent * UpdatedComponent,FMovementRecord & Record,const FMoverDefaultSyncState & StartSyncState,const FVector & AngularVelocityDegrees,FMoverDefaultSyncState & OutputSyncState,const float DeltaSeconds) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271204)

<a id="sym-272423"></a>

## NavWalkingUtils::CheckClientSideNavigationSettings

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/NavWalkingMode.h, строка 50 · prototype

```
void NavWalkingUtils::CheckClientSideNavigationSettings(const UMoverComponent * MoverComponent)
```

[Разбор связанной реализации](symbols-0272.md#sym-271207)

<a id="sym-272424"></a>

## UNavWalkingMode::UNavWalkingMode

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/NavWalkingMode.h, строка 64 · prototype

```
UE_API UNavWalkingMode::UNavWalkingMode()
```

[Разбор связанной реализации](symbols-0272.md#sym-271208)

<a id="sym-272425"></a>

## UNavWalkingMode::Activate

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/NavWalkingMode.h, строка 66 · prototype

```
UE_API void UNavWalkingMode::Activate(const FMoverEventContext & Context,FName PrevModeName,const FMoverSimContext & SimContext,const FMoverTickStartData & StartState,FMoverSyncState * OutSyncState,FMoverAuxStateContext * OutAuxState)
```

[Разбор связанной реализации](symbols-0272.md#sym-271215)

<a id="sym-272426"></a>

## UNavWalkingMode::Deactivate

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/NavWalkingMode.h, строка 67 · prototype

```
UE_API void UNavWalkingMode::Deactivate(const FMoverEventContext & Context,FName NextModeName,const FMoverSimContext & SimContext)
```

[Разбор связанной реализации](symbols-0272.md#sym-271216)

<a id="sym-272427"></a>

## UNavWalkingMode::SimulationTick_Implementation

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/NavWalkingMode.h, строка 68 · prototype

```
UE_API void UNavWalkingMode::SimulationTick_Implementation(const FSimulationTickParams & Params,FMoverTickEndData & OutputState)
```

[Разбор связанной реализации](symbols-0272.md#sym-271210)

<a id="sym-272428"></a>

## UNavWalkingMode::GenerateMove_Implementation

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/NavWalkingMode.h, строка 69 · prototype

```
UE_API void UNavWalkingMode::GenerateMove_Implementation(const FMoverSimContext & SimContext,const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,FProposedMove & OutProposedMove) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271209)

<a id="sym-272429"></a>

## UNavWalkingMode::FindNavFloor

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/NavWalkingMode.h, строка 128 · prototype

```
UE_API bool UNavWalkingMode::FindNavFloor(const FVector & TestLocation,FNavLocation & OutNavFloorLocation,const INavigationDataInterface * NavData) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271211)

Комментарий исходника

```
Project a location to navmesh to find adjusted height.
@param TestLocation			Location to project
@param OutNavFloorLocation	Location on navmesh
@param NavData				NavigationDataInterface to search TestLocation for
@return True if projection was performed (successfully or not)
```

<a id="sym-272430"></a>

## UNavWalkingMode::GetTurnGenerator

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/NavWalkingMode.h, строка 132 · prototype

```
UE_API UObject * UNavWalkingMode::GetTurnGenerator()
```

[Разбор связанной реализации](symbols-0272.md#sym-271212)

Комментарий исходника

```
Returns the active turn generator. Note: you will need to cast the return value to the generator you expect to get, it can also be none
```

<a id="sym-272431"></a>

## UNavWalkingMode::SetTurnGeneratorClass

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/NavWalkingMode.h, строка 136 · prototype

```
UE_API void UNavWalkingMode::SetTurnGeneratorClass(TSubclassOf<UObject> TurnGeneratorClass)
```

[Разбор связанной реализации](symbols-0272.md#sym-271213)

Комментарий исходника

```
Sets the active turn generator to use the class provided. Note: To set it back to the default implementation pass in none
```

<a id="sym-272432"></a>

## UNavWalkingMode::SetCollisionForNavWalking

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/NavWalkingMode.h, строка 155 · prototype

```
UE_API void UNavWalkingMode::SetCollisionForNavWalking(bool bEnable)
```

[Разбор связанной реализации](symbols-0272.md#sym-271214)

Комментарий исходника

```
Switch collision settings for NavWalking mode (ignore world collisions)
```

<a id="sym-272433"></a>

## UNavWalkingMode::GetNavData

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/NavWalkingMode.h, строка 158 · prototype

```
UE_API const INavigationDataInterface * UNavWalkingMode::GetNavData() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271217)

Комментарий исходника

```
Get Navigation data for the actor. Returns null if there is no associated nav data.
```

<a id="sym-272434"></a>

## UNavWalkingMode::FindBestNavMeshLocation

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/NavWalkingMode.h, строка 161 · prototype

```
UE_API void UNavWalkingMode::FindBestNavMeshLocation(const FVector & TraceStart,const FVector & TraceEnd,const FVector & CurrentFeetLocation,const FVector & TargetNavLocation,FHitResult & OutHitResult) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271218)

Комментарий исходника

```
Performs trace for ProjectLocationFromNavMesh
```

<a id="sym-272435"></a>

## UNavWalkingMode::ProjectLocationFromNavMesh

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/NavWalkingMode.h, строка 168 · prototype

```
UE_API FVector UNavWalkingMode::ProjectLocationFromNavMesh(float DeltaSeconds,const FVector & CurrentFeetLocation,const FVector & TargetNavLocation,float UpOffset,float DownOffset)
```

[Разбор связанной реализации](symbols-0272.md#sym-271223)

Комментарий исходника

```
Attempts to better align navmesh walking actors with underlying geometry (sometimes 
navmesh can differ quite significantly from geometry).
Updates CachedProjectedNavMeshHitResult, access this for more info about hits.
```

<a id="sym-272436"></a>

## UNavWalkingMode::OnRegistered

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/NavWalkingMode.h, строка 171 · prototype

```
UE_API void UNavWalkingMode::OnRegistered(const FName ModeName,const FMoverSimContext & SimContext)
```

[Разбор связанной реализации](symbols-0272.md#sym-271224)

<a id="sym-272437"></a>

## UNavWalkingMode::OnUnregistered

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/NavWalkingMode.h, строка 172 · prototype

```
UE_API void UNavWalkingMode::OnUnregistered(const FMoverSimContext & SimContext)
```

[Разбор связанной реализации](symbols-0272.md#sym-271225)

<a id="sym-272438"></a>

## UNavWalkingMode::CaptureFinalState

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/NavWalkingMode.h, строка 174 · prototype

```
UE_API void UNavWalkingMode::CaptureFinalState(USceneComponent * UpdatedComponent,const FMovementRecord & Record,const FVector & AngularVelocityDegrees,FMoverDefaultSyncState & OutputSyncState) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271226)

<a id="sym-272439"></a>

## USimpleFlyingMode::GenerateMove_Implementation

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/SimpleFlyingMode.h, строка 21 · prototype

```
UE_API void USimpleFlyingMode::GenerateMove_Implementation(const FMoverSimContext & SimContext,const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,FProposedMove & OutProposedMove) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271227)

<a id="sym-272440"></a>

## USimpleFlyingMode::GenerateFlyingMove

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/SimpleFlyingMode.h, строка 25 · prototype

```
UE_API void USimpleFlyingMode::GenerateFlyingMove(FMoverTickStartData & StartState,float DeltaSeconds,const FVector & DesiredVelocity,const FQuat & DesiredFacing,const FQuat & CurrentFacing,FVector & InOutAngularVelocityDegrees,FVector & InOutVelocity)
```

Явное объявление · строки 25–25

```
25 Событие USimpleFlyingMode::GenerateFlyingMove допускает переопределение в Blueprint. Нативная точка реализации — GenerateFlyingMove_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0272.md#sym-271228)

<a id="sym-272441"></a>

## USimpleSpringWalkingMode::SimulationTick_Implementation

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/SimpleSpringWalkingMode.h, строка 21 · prototype

```
UE_API void USimpleSpringWalkingMode::SimulationTick_Implementation(const FSimulationTickParams & Params,FMoverTickEndData & OutputState)
```

[Разбор связанной реализации](symbols-0272.md#sym-271242)

<a id="sym-272442"></a>

## USimpleSpringWalkingMode::GenerateWalkMove_Implementation

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/SimpleSpringWalkingMode.h, строка 22 · prototype

```
UE_API void USimpleSpringWalkingMode::GenerateWalkMove_Implementation(FMoverTickStartData & StartState,float DeltaSeconds,const FMoverSimContext & SimContext,const FVector & DesiredVelocity,const FQuat & DesiredFacing,const FQuat & CurrentFacing,FVector & InOutAngularVelocityDegrees,FVector & InOutVelocity)
```

[Разбор связанной реализации](symbols-0272.md#sym-271243)

<a id="sym-272443"></a>

## USimpleWalkingMode::OnRegistered

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/SimpleWalkingMode.h, строка 20 · prototype

```
UE_API void USimpleWalkingMode::OnRegistered(const FName ModeName,const FMoverSimContext & SimContext)
```

[Разбор связанной реализации](symbols-0272.md#sym-271244)

<a id="sym-272444"></a>

## USimpleWalkingMode::GenerateMove_Implementation

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/SimpleWalkingMode.h, строка 21 · prototype

```
UE_API void USimpleWalkingMode::GenerateMove_Implementation(const FMoverSimContext & SimContext,const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,FProposedMove & OutProposedMove) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271245)

<a id="sym-272445"></a>

## USimpleWalkingMode::GenerateWalkMove

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/SimpleWalkingMode.h, строка 25 · prototype

```
UE_API void USimpleWalkingMode::GenerateWalkMove(FMoverTickStartData & StartState,float DeltaSeconds,const FMoverSimContext & SimContext,const FVector & DesiredVelocity,const FQuat & DesiredFacing,const FQuat & CurrentFacing,FVector & InOutAngularVelocityDegrees,FVector & InOutVelocity)
```

Явное объявление · строки 25–25

```
25 Событие USimpleWalkingMode::GenerateWalkMove допускает переопределение в Blueprint. Нативная точка реализации — GenerateWalkMove_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0272.md#sym-271246)

<a id="sym-272446"></a>

## USmoothWalkingMode::SimulationTick_Implementation

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/SmoothWalkingMode.h, строка 21 · prototype

```
UE_API void USmoothWalkingMode::SimulationTick_Implementation(const FSimulationTickParams & Params,FMoverTickEndData & OutputState)
```

[Разбор связанной реализации](symbols-0272.md#sym-271248)

<a id="sym-272447"></a>

## USmoothWalkingMode::GenerateWalkMove_Implementation

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/SmoothWalkingMode.h, строка 22 · prototype

```
UE_API void USmoothWalkingMode::GenerateWalkMove_Implementation(FMoverTickStartData & StartState,float DeltaSeconds,const FMoverSimContext & SimContext,const FVector & DesiredVelocity,const FQuat & DesiredFacing,const FQuat & CurrentFacing,FVector & InOutAngularVelocityDegrees,FVector & InOutVelocity)
```

[Разбор связанной реализации](symbols-0272.md#sym-271249)

<a id="sym-272448"></a>

## FSwimmingControlSettings::FSwimmingControlSettings

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/SwimmingMode.h, строка 23 · function

```
FSwimmingControlSettings::FSwimmingControlSettings()
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-272449"></a>

## USwimmingMode::GenerateMove_Implementation

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/SwimmingMode.h, строка 201 · prototype

```
UE_API void USwimmingMode::GenerateMove_Implementation(const FMoverSimContext & SimContext,const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,FProposedMove & OutProposedMove) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271263)

<a id="sym-272450"></a>

## USwimmingMode::SimulationTick_Implementation

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/SwimmingMode.h, строка 203 · prototype

```
UE_API void USwimmingMode::SimulationTick_Implementation(const FSimulationTickParams & Params,FMoverTickEndData & OutputState)
```

[Разбор связанной реализации](symbols-0272.md#sym-271264)

<a id="sym-272451"></a>

## USwimmingMode::OnRegistered

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/SwimmingMode.h, строка 209 · prototype

```
UE_API void USwimmingMode::OnRegistered(const FName ModeName,const FMoverSimContext & SimContext)
```

[Разбор связанной реализации](symbols-0272.md#sym-271265)

<a id="sym-272452"></a>

## USwimmingMode::OnUnregistered

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/SwimmingMode.h, строка 210 · prototype

```
UE_API void USwimmingMode::OnUnregistered(const FMoverSimContext & SimContext)
```

[Разбор связанной реализации](symbols-0272.md#sym-271266)

<a id="sym-272453"></a>

## USwimmingMode::AttemptJump

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/SwimmingMode.h, строка 212 · prototype

```
UE_API bool USwimmingMode::AttemptJump(const FSimulationTickParams & Params,float UpwardsSpeed,FMoverTickEndData & Output)
```

[Разбор связанной реализации](symbols-0272.md#sym-271267)

<a id="sym-272454"></a>

## USwimmingMode::CaptureFinalState

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/SwimmingMode.h, строка 214 · prototype

```
UE_API void USwimmingMode::CaptureFinalState(USceneComponent * UpdatedComponent,const FFloorCheckResult & FloorResult,const FMovementRecord & Record,FMoverDefaultSyncState & OutputSyncState) const
```

Реализация для этой записи пока не установлена.

<a id="sym-272455"></a>

## USwimmingMode::UpdateFloorAndBaseInfo

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/SwimmingMode.h, строка 216 · prototype

```
UE_API FRelativeBaseInfo USwimmingMode::UpdateFloorAndBaseInfo(const FFloorCheckResult & FloorResult) const
```

Реализация для этой записи пока не установлена.

<a id="sym-272456"></a>

## UWalkingMode::Activate

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/WalkingMode.h, строка 40 · prototype

```
UE_API void UWalkingMode::Activate(const FMoverEventContext & Context,FName PrevModeName,const FMoverSimContext & SimContext,const FMoverTickStartData & StartState,FMoverSyncState * OutSyncState,FMoverAuxStateContext * OutAuxState)
```

[Разбор связанной реализации](symbols-0272.md#sym-271269)

<a id="sym-272457"></a>

## UWalkingMode::GenerateMove_Implementation

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/WalkingMode.h, строка 41 · prototype

```
UE_API void UWalkingMode::GenerateMove_Implementation(const FMoverSimContext & SimContext,const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,FProposedMove & OutProposedMove) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271270)

<a id="sym-272458"></a>

## UWalkingMode::SimulationTick_Implementation

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/WalkingMode.h, строка 42 · prototype

```
UE_API void UWalkingMode::SimulationTick_Implementation(const FSimulationTickParams & Params,FMoverTickEndData & OutputState)
```

[Разбор связанной реализации](symbols-0272.md#sym-271271)

<a id="sym-272459"></a>

## UWalkingMode::GetTurnGenerator

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/WalkingMode.h, строка 46 · prototype

```
UE_API UObject * UWalkingMode::GetTurnGenerator()
```

[Разбор связанной реализации](symbols-0272.md#sym-271272)

Комментарий исходника

```
Returns the active turn generator. Note: you will need to cast the return value to the generator you expect to get, it can also be none
```

<a id="sym-272460"></a>

## UWalkingMode::SetTurnGeneratorClass

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/WalkingMode.h, строка 50 · prototype

```
UE_API void UWalkingMode::SetTurnGeneratorClass(TSubclassOf<UObject> TurnGeneratorClass)
```

[Разбор связанной реализации](symbols-0272.md#sym-271273)

Комментарий исходника

```
Sets the active turn generator to use the class provided. Note: To set it back to the default implementation pass in none
```

<a id="sym-272461"></a>

## UWalkingMode::OnRegistered

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/WalkingMode.h, строка 62 · prototype

```
UE_API void UWalkingMode::OnRegistered(const FName ModeName,const FMoverSimContext & SimContext)
```

[Разбор связанной реализации](symbols-0272.md#sym-271274)

<a id="sym-272462"></a>

## UWalkingMode::OnUnregistered

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/WalkingMode.h, строка 63 · prototype

```
UE_API void UWalkingMode::OnUnregistered(const FMoverSimContext & SimContext)
```

[Разбор связанной реализации](symbols-0272.md#sym-271275)

<a id="sym-272463"></a>

## UWalkingMode::CaptureFinalState

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/WalkingMode.h, строка 65 · prototype

```
UE_API void UWalkingMode::CaptureFinalState(const FMoverDefaultSyncState * StartingState,USceneComponent * UpdatedComponent,bool bDidAttemptMovement,const FFloorCheckResult & FloorResult,const FMovementRecord & Record,const FMoverTimeStep & TimeStep,const FVector & AngularVelocityDegrees,FMoverDefaultSyncState & OutputSyncState) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271276)

<a id="sym-272464"></a>

## UWalkingMode::UpdateFloorAndBaseInfo

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Modes/WalkingMode.h, строка 67 · prototype

```
UE_API FRelativeBaseInfo UWalkingMode::UpdateFloorAndBaseInfo(const FFloorCheckResult & FloorResult,FVector CurrentLocation) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271277)

<a id="sym-272465"></a>

## FStanceModifier::FStanceModifier

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/MovementModifiers/StanceModifier.h, строка 35 · prototype

```
UE_API FStanceModifier::FStanceModifier()
```

[Разбор связанной реализации](symbols-0272.md#sym-271278)

<a id="sym-272466"></a>

## FStanceModifier::~FStanceModifier

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/MovementModifiers/StanceModifier.h, строка 36 · prototype

```
FStanceModifier::~FStanceModifier()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-272467"></a>

## FStanceModifier::HasGameplayTag

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/MovementModifiers/StanceModifier.h, строка 40 · prototype

```
UE_API bool FStanceModifier::HasGameplayTag(FGameplayTag TagToFind,bool bExactMatch) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271279)

<a id="sym-272468"></a>

## FStanceModifier::GetGameplayTags

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/MovementModifiers/StanceModifier.h, строка 41 · prototype

```
UE_API void FStanceModifier::GetGameplayTags(FGameplayTagContainer & InOutTags) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271280)

<a id="sym-272469"></a>

## FStanceModifier::OnStart

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/MovementModifiers/StanceModifier.h, строка 44 · prototype

```
UE_API void FStanceModifier::OnStart(UMoverComponent * MoverComp,const FMoverTimeStep & TimeStep,const FMoverSyncState & SyncState,const FMoverAuxStateContext & AuxState)
```

[Разбор связанной реализации](symbols-0272.md#sym-271281)

Комментарий исходника

```
Fired when this modifier is activated.
```

<a id="sym-272470"></a>

## FStanceModifier::OnEnd

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/MovementModifiers/StanceModifier.h, строка 47 · prototype

```
UE_API void FStanceModifier::OnEnd(UMoverComponent * MoverComp,const FMoverTimeStep & TimeStep,const FMoverSyncState & SyncState,const FMoverAuxStateContext & AuxState)
```

[Разбор связанной реализации](symbols-0272.md#sym-271282)

Комментарий исходника

```
Fired when this modifier is deactivated.
```

<a id="sym-272471"></a>

## FStanceModifier::OnPreMovement

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/MovementModifiers/StanceModifier.h, строка 50 · prototype

```
UE_API void FStanceModifier::OnPreMovement(UMoverComponent * MoverComp,const FMoverTimeStep & TimeStep)
```

[Разбор связанной реализации](symbols-0272.md#sym-271283)

Комментарий исходника

```
Fired just before a Substep
```

<a id="sym-272472"></a>

## FStanceModifier::OnPostMovement

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/MovementModifiers/StanceModifier.h, строка 53 · prototype

```
UE_API void FStanceModifier::OnPostMovement(UMoverComponent * MoverComp,const FMoverTimeStep & TimeStep,const FMoverSyncState & SyncState,const FMoverAuxStateContext & AuxState)
```

[Разбор связанной реализации](symbols-0272.md#sym-271284)

Комментарий исходника

```
Fired after a Substep
```

<a id="sym-272473"></a>

## FStanceModifier::Clone

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/MovementModifiers/StanceModifier.h, строка 56 · prototype

```
UE_API FMovementModifierBase * FStanceModifier::Clone() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271285)

Комментарий исходника

```
@return newly allocated copy of this FMovementModifier. Must be overridden by child classes
```

<a id="sym-272474"></a>

## FStanceModifier::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/MovementModifiers/StanceModifier.h, строка 58 · prototype

```
UE_API void FStanceModifier::NetSerialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0272.md#sym-271286)

<a id="sym-272475"></a>

## FStanceModifier::GetScriptStruct

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/MovementModifiers/StanceModifier.h, строка 60 · prototype

```
UE_API UScriptStruct * FStanceModifier::GetScriptStruct() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271287)

<a id="sym-272476"></a>

## FStanceModifier::ToSimpleString

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/MovementModifiers/StanceModifier.h, строка 62 · prototype

```
UE_API FString FStanceModifier::ToSimpleString() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271288)

<a id="sym-272477"></a>

## FStanceModifier::AddReferencedObjects

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/MovementModifiers/StanceModifier.h, строка 64 · prototype

```
UE_API void FStanceModifier::AddReferencedObjects(class FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0272.md#sym-271289)

<a id="sym-272478"></a>

## FStanceModifier::CanExpand

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/MovementModifiers/StanceModifier.h, строка 66 · prototype

```
UE_API bool FStanceModifier::CanExpand(const UCharacterMoverComponent * MoverComp) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271290)

<a id="sym-272479"></a>

## FStanceModifier::ShouldExpandingMaintainBase

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/MovementModifiers/StanceModifier.h, строка 69 · prototype

```
UE_API bool FStanceModifier::ShouldExpandingMaintainBase(const UCharacterMoverComponent * MoverComp) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271291)

Комментарий исходника

```
Whether expanding should be from the base of the capsule or not
```

<a id="sym-272480"></a>

## FStanceModifier::AdjustCapsule

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/MovementModifiers/StanceModifier.h, строка 73 · prototype

```
UE_API void FStanceModifier::AdjustCapsule(UMoverComponent * MoverComp,float OldHalfHeight,float NewHalfHeight,float NewEyeHeight)
```

[Разбор связанной реализации](symbols-0272.md#sym-271292)

Комментарий исходника

```
Modifies the updated component casted to a capsule component
```

<a id="sym-272481"></a>

## FStanceModifier::ApplyMovementSettings

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/MovementModifiers/StanceModifier.h, строка 76 · prototype

```
UE_API void FStanceModifier::ApplyMovementSettings(UMoverComponent * MoverComp)
```

[Разбор связанной реализации](symbols-0272.md#sym-271293)

Комментарий исходника

```
Applies any movement settings like acceleration or max speed changes
```

<a id="sym-272482"></a>

## FStanceModifier::RevertMovementSettings

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/MovementModifiers/StanceModifier.h, строка 79 · prototype

```
UE_API void FStanceModifier::RevertMovementSettings(UMoverComponent * MoverComp)
```

[Разбор связанной реализации](symbols-0272.md#sym-271294)

Комментарий исходника

```
Reverts any movement settings like acceleration or max speed changes
```

<a id="sym-272483"></a>

## FMoverSimDrivenMontageData::GetScriptStruct

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/MoverMontageSimulationTypes.h, строка 81 · function

```
UScriptStruct * FMoverSimDrivenMontageData::GetScriptStruct() const
```

Возвращает результат StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–81

```
81 Возвращает StaticStruct()
```

<a id="sym-272484"></a>

## FMoverSimDrivenMontageData::Clone

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/MoverMontageSimulationTypes.h, строка 82 · function

```
FMoverDataStructBase * FMoverSimDrivenMontageData::Clone() const
```

AST · строки 82–82

```
82 Возвращает new FMoverSimDrivenMontageData(*this)
```

<a id="sym-272485"></a>

## FMoverSimDrivenMontageData::Interpolate

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/MoverMontageSimulationTypes.h, строка 88 · prototype

```
UE_API void FMoverSimDrivenMontageData::Interpolate(const FMoverDataStructBase & From,const FMoverDataStructBase & To,float Pct)
```

[Разбор связанной реализации](symbols-0272.md#sym-271295)

Комментарий исходника

```
Lerps CurrentPosition between simulation frames for smooth game thread animation.
Lifecycle flags (bShouldBlendOut, bIsFinished) are recomputed from the interpolated simulation time
crossing BlendOutSimTimeMs/FinishSimTimeMs, so they fire at the precise display moment rather than
snapping to the To-frame value.
```

<a id="sym-272486"></a>

## UNavMoverComponent::UNavMoverComponent

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/NavMoverComponent.h, строка 32 · prototype

```
UE_API UNavMoverComponent::UNavMoverComponent()
```

[Разбор связанной реализации](symbols-0272.md#sym-271298)

<a id="sym-272487"></a>

## UNavMoverComponent::SetAvoidanceGroupMask

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/NavMoverComponent.h, строка 51 · prototype

```
UE_API void UNavMoverComponent::SetAvoidanceGroupMask(const FNavAvoidanceMask & GroupMask)
```

[Разбор связанной реализации](symbols-0272.md#sym-271299)

<a id="sym-272488"></a>

## UNavMoverComponent::SetGroupsToAvoidMask

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/NavMoverComponent.h, строка 58 · prototype

```
UE_API void UNavMoverComponent::SetGroupsToAvoidMask(const FNavAvoidanceMask & GroupMask)
```

[Разбор связанной реализации](symbols-0272.md#sym-271300)

<a id="sym-272489"></a>

## UNavMoverComponent::SetGroupsToIgnoreMask

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/NavMoverComponent.h, строка 65 · prototype

```
UE_API void UNavMoverComponent::SetGroupsToIgnoreMask(const FNavAvoidanceMask & GroupMask)
```

[Разбор связанной реализации](symbols-0272.md#sym-271301)

<a id="sym-272490"></a>

## UNavMoverComponent::InitializeComponent

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/NavMoverComponent.h, строка 99 · prototype

```
UE_API void UNavMoverComponent::InitializeComponent()
```

[Разбор связанной реализации](symbols-0272.md#sym-271302)

<a id="sym-272491"></a>

## UNavMoverComponent::BeginPlay

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/NavMoverComponent.h, строка 100 · prototype

```
UE_API void UNavMoverComponent::BeginPlay()
```

[Разбор связанной реализации](symbols-0272.md#sym-271303)

<a id="sym-272492"></a>

## UNavMoverComponent::GetOwnerAsObject

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/NavMoverComponent.h, строка 103 · function

```
UObject * UNavMoverComponent::GetOwnerAsObject() const
```

Возвращает результат GetOwner без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–103

```
103 Возвращает GetOwner()
```

<a id="sym-272493"></a>

## UNavMoverComponent::GetUpdatedObject

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/NavMoverComponent.h, строка 106 · function

```
TObjectPtr<UObject> UNavMoverComponent::GetUpdatedObject() const
```

AST · строки 106–106

```
106 Возвращает MoverComponent.IsValid() ? MoverComponent->GetUpdatedComponent() : nullptr
```

<a id="sym-272494"></a>

## UNavMoverComponent::GetSimpleCollisionCylinder

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/NavMoverComponent.h, строка 109 · prototype

```
UE_API void UNavMoverComponent::GetSimpleCollisionCylinder(float & CollisionRadius,float & CollisionHalfHeight) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271327)

Комментарий исходника

```
Get axis-aligned cylinder around this actor, used for simple collision checks in nav movement
```

<a id="sym-272495"></a>

## UNavMoverComponent::GetSimpleCollisionCylinderExtent

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/NavMoverComponent.h, строка 112 · prototype

```
UE_API FVector UNavMoverComponent::GetSimpleCollisionCylinderExtent() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271328)

Комментарий исходника

```
Returns collision extents vector for this object, based on GetSimpleCollisionCylinder.
```

<a id="sym-272496"></a>

## UNavMoverComponent::GetForwardVector

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/NavMoverComponent.h, строка 115 · prototype

```
UE_API FVector UNavMoverComponent::GetForwardVector() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271329)

Комментарий исходника

```
Get forward vector of the object being driven by nav movement
```

<a id="sym-272497"></a>

## UNavMoverComponent::GetVelocityForNavMovement

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/NavMoverComponent.h, строка 119 · prototype

```
UE_API FVector UNavMoverComponent::GetVelocityForNavMovement() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271330)

Комментарий исходника

```
Get the current velocity of the movement component
```

<a id="sym-272498"></a>

## UNavMoverComponent::GetMaxSpeedForNavMovement

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/NavMoverComponent.h, строка 123 · prototype

```
UE_API float UNavMoverComponent::GetMaxSpeedForNavMovement() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271304)

Комментарий исходника

```
Get the max speed of the movement component
```

<a id="sym-272499"></a>

## UNavMoverComponent::StopMovementImmediately

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/NavMoverComponent.h, строка 126 · prototype

```
UE_API void UNavMoverComponent::StopMovementImmediately()
```

[Разбор связанной реализации](symbols-0272.md#sym-271305)

Комментарий исходника

```
Overridden to also call StopActiveMovement().
```

<a id="sym-272500"></a>

## UNavMoverComponent::ConsumeNavMovementData

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/NavMoverComponent.h, строка 130 · prototype

```
UE_API bool UNavMoverComponent::ConsumeNavMovementData(FVector & OutMoveInputIntent,FVector & OutMoveInputVelocity)
```

[Разбор связанной реализации](symbols-0272.md#sym-271306)

Комментарий исходника

```
Writes internal cached requested velocities to the MoveInput passed in. Returns true if it had move input to write.
```

<a id="sym-272501"></a>

## UNavMoverComponent::GetLocation

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/NavMoverComponent.h, строка 133 · prototype

```
UE_API FVector UNavMoverComponent::GetLocation() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271307)

Комментарий исходника

```
Returns location of controlled actor - meaning center of collision bounding box
```

<a id="sym-272502"></a>

## UNavMoverComponent::GetFeetLocation

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/NavMoverComponent.h, строка 135 · prototype

```
UE_API FVector UNavMoverComponent::GetFeetLocation() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271308)

Комментарий исходника

```
Returns location of controlled actor's "feet": the center bottom of its collision bounding box at its current location
```

<a id="sym-272503"></a>

## UNavMoverComponent::GetFeetLocationAt

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/NavMoverComponent.h, строка 137 · prototype

```
UE_API FVector UNavMoverComponent::GetFeetLocationAt(FVector ComponentLocation) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271309)

Комментарий исходника

```
Returns location of controlled actor's "feet": the center bottom of its collision bounding box, as if it was at a specific location
```

<a id="sym-272504"></a>

## UNavMoverComponent::GetFeetLocationBased

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/NavMoverComponent.h, строка 139 · prototype

```
UE_API FBasedPosition UNavMoverComponent::GetFeetLocationBased() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271310)

Комментарий исходника

```
Returns based location of controlled actor
```

<a id="sym-272505"></a>

## UNavMoverComponent::UpdateNavAgent

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/NavMoverComponent.h, строка 142 · prototype

```
UE_API void UNavMoverComponent::UpdateNavAgent(const UObject & ObjectToUpdateFrom)
```

[Разбор связанной реализации](symbols-0272.md#sym-271311)

Комментарий исходника

```
Set nav agent properties from an object
```

<a id="sym-272506"></a>

## UNavMoverComponent::RequestDirectMove

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/NavMoverComponent.h, строка 145 · prototype

```
UE_API void UNavMoverComponent::RequestDirectMove(const FVector & MoveVelocity,bool bForceMaxSpeed)
```

[Разбор связанной реализации](symbols-0272.md#sym-271312)

Комментарий исходника

```
path following: request new velocity
```

<a id="sym-272507"></a>

## UNavMoverComponent::RequestPathMove

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/NavMoverComponent.h, строка 148 · prototype

```
UE_API void UNavMoverComponent::RequestPathMove(const FVector & MoveInput)
```

[Разбор связанной реализации](symbols-0272.md#sym-271313)

Комментарий исходника

```
path following: request new move input (normal vector = full strength)
```

<a id="sym-272508"></a>

## UNavMoverComponent::CanStopPathFollowing

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/NavMoverComponent.h, строка 152 · prototype

```
UE_API bool UNavMoverComponent::CanStopPathFollowing() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271314)

Комментарий исходника

```
check if current move target can be reached right now if positions are matching
 (e.g. performing scripted move and can't stop)
```

<a id="sym-272509"></a>

## UNavMoverComponent::GetNavMovementProperties

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/NavMoverComponent.h, строка 155 · function

```
FNavMovementProperties * UNavMoverComponent::GetNavMovementProperties()
```

Применяет унарный оператор & к NavMovementProperties и возвращает результат.

AST · строки 155–155

```
155 Возвращает &NavMovementProperties
```

<a id="sym-272510"></a>

## UNavMoverComponent::GetNavMovementProperties

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/NavMoverComponent.h, строка 157 · function

```
const FNavMovementProperties & UNavMoverComponent::GetNavMovementProperties() const
```

Границы Ctags · строки 157–157

```
157 Возвращает NavMovementProperties
```

<a id="sym-272511"></a>

## UNavMoverComponent::SetPathFollowingAgent

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/NavMoverComponent.h, строка 159 · prototype

```
UE_API void UNavMoverComponent::SetPathFollowingAgent(IPathFollowingAgentInterface * InPathFollowingAgent)
```

[Разбор связанной реализации](symbols-0272.md#sym-271315)

<a id="sym-272512"></a>

## UNavMoverComponent::GetPathFollowingAgent

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/NavMoverComponent.h, строка 160 · prototype

```
UE_API IPathFollowingAgentInterface * UNavMoverComponent::GetPathFollowingAgent()
```

[Разбор связанной реализации](symbols-0272.md#sym-271316)

<a id="sym-272513"></a>

## UNavMoverComponent::GetPathFollowingAgent

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/NavMoverComponent.h, строка 161 · prototype

```
UE_API const IPathFollowingAgentInterface * UNavMoverComponent::GetPathFollowingAgent() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271317)

<a id="sym-272514"></a>

## UNavMoverComponent::GetNavAgentPropertiesRef

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/NavMoverComponent.h, строка 164 · prototype

```
UE_API const FNavAgentProperties & UNavMoverComponent::GetNavAgentPropertiesRef() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271318)

Комментарий исходника

```
Returns the NavAgentProps(const)
```

<a id="sym-272515"></a>

## UNavMoverComponent::GetNavAgentPropertiesRef

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/NavMoverComponent.h, строка 166 · prototype

```
UE_API FNavAgentProperties & UNavMoverComponent::GetNavAgentPropertiesRef()
```

[Разбор связанной реализации](symbols-0272.md#sym-271319)

Комментарий исходника

```
Returns the NavAgentProps
```

<a id="sym-272516"></a>

## UNavMoverComponent::ResetMoveState

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/NavMoverComponent.h, строка 169 · prototype

```
UE_API void UNavMoverComponent::ResetMoveState()
```

[Разбор связанной реализации](symbols-0272.md#sym-271320)

Комментарий исходника

```
Resets runtime movement state to character's movement capabilities
```

<a id="sym-272517"></a>

## UNavMoverComponent::CanStartPathFollowing

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/NavMoverComponent.h, строка 172 · prototype

```
UE_API bool UNavMoverComponent::CanStartPathFollowing() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271321)

Комментарий исходника

```
Returns true if path following can start
```

<a id="sym-272518"></a>

## UNavMoverComponent::IsCrouching

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/NavMoverComponent.h, строка 175 · prototype

```
UE_API bool UNavMoverComponent::IsCrouching() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271322)

Комментарий исходника

```
Returns true if currently crouching
```

<a id="sym-272519"></a>

## UNavMoverComponent::IsFalling

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/NavMoverComponent.h, строка 178 · prototype

```
UE_API bool UNavMoverComponent::IsFalling() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271323)

Комментарий исходника

```
Returns true if currently falling (not flying, in a non-fluid volume, and not on the ground)
```

<a id="sym-272520"></a>

## UNavMoverComponent::IsMovingOnGround

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/NavMoverComponent.h, строка 181 · prototype

```
UE_API bool UNavMoverComponent::IsMovingOnGround() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271324)

Комментарий исходника

```
Returns true if currently moving on the ground (e.g. walking or driving)
```

<a id="sym-272521"></a>

## UNavMoverComponent::IsSwimming

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/NavMoverComponent.h, строка 185 · prototype

```
UE_API bool UNavMoverComponent::IsSwimming() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271325)

Комментарий исходника

```
Returns true if currently swimming (moving through a fluid volume)
```

<a id="sym-272522"></a>

## UNavMoverComponent::IsFlying

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/NavMoverComponent.h, строка 188 · prototype

```
UE_API bool UNavMoverComponent::IsFlying() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271326)

Комментарий исходника

```
Returns true if currently flying (moving through a non-fluid volume without resting on the ground)
```

<a id="sym-272523"></a>

## UNavMoverComponent::SetRVOAvoidanceUID

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/NavMoverComponent.h, строка 191 · prototype

```
UE_API void UNavMoverComponent::SetRVOAvoidanceUID(int32 UID)
```

[Разбор связанной реализации](symbols-0272.md#sym-271331)

Комментарий исходника

```
BEGIN IRVOAvoidanceInterface
```

<a id="sym-272524"></a>

## UNavMoverComponent::GetRVOAvoidanceUID

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/NavMoverComponent.h, строка 192 · prototype

```
UE_API int32 UNavMoverComponent::GetRVOAvoidanceUID()
```

[Разбор связанной реализации](symbols-0272.md#sym-271332)

<a id="sym-272525"></a>

## UNavMoverComponent::SetRVOAvoidanceWeight

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/NavMoverComponent.h, строка 193 · prototype

```
UE_API void UNavMoverComponent::SetRVOAvoidanceWeight(float Weight)
```

[Разбор связанной реализации](symbols-0272.md#sym-271333)

<a id="sym-272526"></a>

## UNavMoverComponent::GetRVOAvoidanceWeight

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/NavMoverComponent.h, строка 194 · prototype

```
UE_API float UNavMoverComponent::GetRVOAvoidanceWeight()
```

[Разбор связанной реализации](symbols-0272.md#sym-271334)

<a id="sym-272527"></a>

## UNavMoverComponent::GetRVOAvoidanceOrigin

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/NavMoverComponent.h, строка 195 · prototype

```
UE_API FVector UNavMoverComponent::GetRVOAvoidanceOrigin()
```

[Разбор связанной реализации](symbols-0272.md#sym-271335)

<a id="sym-272528"></a>

## UNavMoverComponent::GetRVOAvoidanceRadius

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/NavMoverComponent.h, строка 196 · prototype

```
UE_API float UNavMoverComponent::GetRVOAvoidanceRadius()
```

[Разбор связанной реализации](symbols-0272.md#sym-271336)

<a id="sym-272529"></a>

## UNavMoverComponent::GetRVOAvoidanceHeight

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/NavMoverComponent.h, строка 197 · prototype

```
UE_API float UNavMoverComponent::GetRVOAvoidanceHeight()
```

[Разбор связанной реализации](symbols-0272.md#sym-271338)

<a id="sym-272530"></a>

## UNavMoverComponent::GetRVOAvoidanceConsiderationRadius

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/NavMoverComponent.h, строка 198 · prototype

```
UE_API float UNavMoverComponent::GetRVOAvoidanceConsiderationRadius()
```

[Разбор связанной реализации](symbols-0272.md#sym-271337)

<a id="sym-272531"></a>

## UNavMoverComponent::GetVelocityForRVOConsideration

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/NavMoverComponent.h, строка 199 · prototype

```
UE_API FVector UNavMoverComponent::GetVelocityForRVOConsideration()
```

[Разбор связанной реализации](symbols-0272.md#sym-271339)

<a id="sym-272532"></a>

## UNavMoverComponent::SetAvoidanceGroupMask

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/NavMoverComponent.h, строка 200 · prototype

```
UE_API void UNavMoverComponent::SetAvoidanceGroupMask(int32 GroupFlags)
```

[Разбор связанной реализации](symbols-0272.md#sym-271340)

<a id="sym-272533"></a>

## UNavMoverComponent::GetAvoidanceGroupMask

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/NavMoverComponent.h, строка 201 · prototype

```
UE_API int32 UNavMoverComponent::GetAvoidanceGroupMask()
```

[Разбор связанной реализации](symbols-0272.md#sym-271341)

<a id="sym-272534"></a>

## UNavMoverComponent::SetGroupsToAvoidMask

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/NavMoverComponent.h, строка 202 · prototype

```
UE_API void UNavMoverComponent::SetGroupsToAvoidMask(int32 GroupFlags)
```

[Разбор связанной реализации](symbols-0272.md#sym-271342)

<a id="sym-272535"></a>

## UNavMoverComponent::GetGroupsToAvoidMask

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/NavMoverComponent.h, строка 203 · prototype

```
UE_API int32 UNavMoverComponent::GetGroupsToAvoidMask()
```

[Разбор связанной реализации](symbols-0272.md#sym-271343)

<a id="sym-272536"></a>

## UNavMoverComponent::SetGroupsToIgnoreMask

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/NavMoverComponent.h, строка 204 · prototype

```
UE_API void UNavMoverComponent::SetGroupsToIgnoreMask(int32 GroupFlags)
```

[Разбор связанной реализации](symbols-0272.md#sym-271344)

<a id="sym-272537"></a>

## UNavMoverComponent::GetGroupsToIgnoreMask

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/NavMoverComponent.h, строка 205 · prototype

```
UE_API int32 UNavMoverComponent::GetGroupsToIgnoreMask()
```

[Разбор связанной реализации](symbols-0272.md#sym-271345)

<a id="sym-272538"></a>

## UCommonLegacyMovementSettings::GetDisplayName

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Settings/CommonLegacyMovementSettings.h, строка 17 · function

```
FString UCommonLegacyMovementSettings::GetDisplayName() const
```

Возвращает результат GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает GetName()
```

<a id="sym-272539"></a>

## UStanceSettings::GetDisplayName

Plugins/Experimental/Mover/Source/Mover/Public/DefaultMovementSet/Settings/StanceSettings.h, строка 16 · function

```
FString UStanceSettings::GetDisplayName() const
```

Возвращает результат GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–16

```
16 Возвращает GetName()
```

<a id="sym-272540"></a>

## FMoverInputContainerDataStruct::ShouldReconcile

Plugins/Experimental/Mover/Source/Mover/Public/InputContainerStruct.h, строка 29 · function

```
bool FMoverInputContainerDataStruct::ShouldReconcile(const FMoverDataStructBase & AuthorityState) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 29–29

```
29 Возвращает false
```

<a id="sym-272541"></a>

## FMoverInputContainerDataStruct::Interpolate

Plugins/Experimental/Mover/Source/Mover/Public/InputContainerStruct.h, строка 30 · prototype

```
void FMoverInputContainerDataStruct::Interpolate(const FMoverDataStructBase & From,const FMoverDataStructBase & To,float LerpFactor)
```

[Разбор связанной реализации](symbols-0272.md#sym-271346)

<a id="sym-272542"></a>

## FMoverInputContainerDataStruct::Clone

Plugins/Experimental/Mover/Source/Mover/Public/InputContainerStruct.h, строка 31 · prototype

```
FMoverDataStructBase * FMoverInputContainerDataStruct::Clone() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271347)

<a id="sym-272543"></a>

## FMoverInputContainerDataStruct::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Public/InputContainerStruct.h, строка 32 · prototype

```
bool FMoverInputContainerDataStruct::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-0272.md#sym-271348)

<a id="sym-272544"></a>

## FMoverInputContainerDataStruct::GetScriptStruct

Plugins/Experimental/Mover/Source/Mover/Public/InputContainerStruct.h, строка 34 · function

```
UScriptStruct * FMoverInputContainerDataStruct::GetScriptStruct() const
```

Возвращает результат StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает StaticStruct()
```

<a id="sym-272545"></a>

## FInstantMovementEffect::FInstantMovementEffect

Plugins/Experimental/Mover/Source/Mover/Public/InstantMovementEffect.h, строка 55 · function

```
FInstantMovementEffect::FInstantMovementEffect()
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-272546"></a>

## FInstantMovementEffect::~FInstantMovementEffect

Plugins/Experimental/Mover/Source/Mover/Public/InstantMovementEffect.h, строка 57 · prototype

```
FInstantMovementEffect::~FInstantMovementEffect()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-272547"></a>

## FInstantMovementEffect::Clone

Plugins/Experimental/Mover/Source/Mover/Public/InstantMovementEffect.h, строка 60 · prototype

```
UE_API FInstantMovementEffect * FInstantMovementEffect::Clone() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271349)

Комментарий исходника

```
@return newly allocated copy of this FInstantMovementEffect. Must be overridden by child classes
```

<a id="sym-272548"></a>

## FInstantMovementEffect::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Public/InstantMovementEffect.h, строка 62 · prototype

```
UE_API void FInstantMovementEffect::NetSerialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0272.md#sym-271350)

<a id="sym-272549"></a>

## FInstantMovementEffect::GetScriptStruct

Plugins/Experimental/Mover/Source/Mover/Public/InstantMovementEffect.h, строка 64 · prototype

```
UE_API UScriptStruct * FInstantMovementEffect::GetScriptStruct() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271351)

<a id="sym-272550"></a>

## FInstantMovementEffect::ToSimpleString

Plugins/Experimental/Mover/Source/Mover/Public/InstantMovementEffect.h, строка 66 · prototype

```
UE_API FString FInstantMovementEffect::ToSimpleString() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271352)

<a id="sym-272551"></a>

## FInstantMovementEffect::AddReferencedObjects

Plugins/Experimental/Mover/Source/Mover/Public/InstantMovementEffect.h, строка 68 · function

```
void FInstantMovementEffect::AddReferencedObjects(class FReferenceCollector & Collector)
```

AST · строки 68–68

```
68 Пустое тело функции.
```

<a id="sym-272552"></a>

## FInstantMovementEffect::IsNearlyEqualTo

Plugins/Experimental/Mover/Source/Mover/Public/InstantMovementEffect.h, строка 78 · function

```
bool FInstantMovementEffect::IsNearlyEqualTo(const FInstantMovementEffect & Other) const
```

AST · строки 78–81

```
80 Возвращает GetScriptStruct()->CompareScriptStruct(this, &Other, /* PortFlags = */ 0)
```

<a id="sym-272553"></a>

## FInstantMovementEffect::ApplyMovementEffect

Plugins/Experimental/Mover/Source/Mover/Public/InstantMovementEffect.h, строка 84 · function

```
bool FInstantMovementEffect::ApplyMovementEffect(FApplyMovementEffectParams & ApplyEffectParams,FMoverSyncState & OutputState)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 84–84

```
84 Возвращает false
```

<a id="sym-272554"></a>

## FInstantMovementEffect::ApplyMovementEffect_Async

Plugins/Experimental/Mover/Source/Mover/Public/InstantMovementEffect.h, строка 85 · function

```
bool FInstantMovementEffect::ApplyMovementEffect_Async(FApplyMovementEffectParams_Async & ApplyEffectParams,FMoverSyncState & OutputState)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 85–85

```
85 Возвращает false
```

<a id="sym-272555"></a>

## UKinematicActorSimulation::UKinematicActorSimulation

Plugins/Experimental/Mover/Source/Mover/Public/KinematicActorSimulation.h, строка 35 · prototype

```
UE_API UKinematicActorSimulation::UKinematicActorSimulation()
```

[Разбор связанной реализации](symbols-0272.md#sym-271353)

<a id="sym-272556"></a>

## UKinematicActorSimulation::BeginDestroy

Plugins/Experimental/Mover/Source/Mover/Public/KinematicActorSimulation.h, строка 36 · prototype

```
UE_API void UKinematicActorSimulation::BeginDestroy()
```

[Разбор связанной реализации](symbols-0272.md#sym-271354)

<a id="sym-272557"></a>

## UKinematicActorSimulation::Init

Plugins/Experimental/Mover/Source/Mover/Public/KinematicActorSimulation.h, строка 38 · prototype

```
UE_API void UKinematicActorSimulation::Init(const FInitParams & InInitParams)
```

[Разбор связанной реализации](symbols-0272.md#sym-271355)

<a id="sym-272558"></a>

## UKinematicActorSimulation::Uninit

Plugins/Experimental/Mover/Source/Mover/Public/KinematicActorSimulation.h, строка 39 · prototype

```
UE_API void UKinematicActorSimulation::Uninit()
```

[Разбор связанной реализации](symbols-0272.md#sym-271356)

<a id="sym-272559"></a>

## UKinematicActorSimulation::InitializeSimulationState

Plugins/Experimental/Mover/Source/Mover/Public/KinematicActorSimulation.h, строка 43 · prototype

```
UE_API void UKinematicActorSimulation::InitializeSimulationState(FMoverSyncState & OutSync,FMoverAuxStateContext & OutAux)
```

[Разбор связанной реализации](symbols-0272.md#sym-271357)

Комментарий исходника

```
Simulation driver interface: backend will call these on this simulation
```

<a id="sym-272560"></a>

## UKinematicActorSimulation::DoSimulationTick

Plugins/Experimental/Mover/Source/Mover/Public/KinematicActorSimulation.h, строка 45 · prototype

```
UE_API void UKinematicActorSimulation::DoSimulationTick(const FMoverTimeStep & InTimeStep,const FMoverTickStartData & StartData,OUT FMoverTickEndData & EndData)
```

[Разбор связанной реализации](symbols-0272.md#sym-271358)

Комментарий исходника

```
UE_API virtual void ProduceInput(const int32 DeltaTimeMS, FMoverInputCmdContext* Cmd);
```

<a id="sym-272561"></a>

## UKinematicActorSimulation::RollbackToPriorState

Plugins/Experimental/Mover/Source/Mover/Public/KinematicActorSimulation.h, строка 46 · prototype

```
UE_API void UKinematicActorSimulation::RollbackToPriorState(const FMoverTimeStep & NewBaseTimeStep,const FMoverSyncState & SyncState,const FMoverAuxStateContext & AuxState)
```

[Разбор связанной реализации](symbols-0272.md#sym-271359)

<a id="sym-272562"></a>

## UKinematicActorSimulation::QueueNextMode

Plugins/Experimental/Mover/Source/Mover/Public/KinematicActorSimulation.h, строка 50 · prototype

```
UE_API void UKinematicActorSimulation::QueueNextMode(FModeChangeParams ModeChangeParams)
```

[Разбор связанной реализации](symbols-0272.md#sym-271360)

Комментарий исходника

```
UMoverSimulation overrides:  threadsafe functions for external systems or internal simulation mechanisms to influence the simulation
```

<a id="sym-272563"></a>

## UKinematicActorSimulation::GetNextModeName

Plugins/Experimental/Mover/Source/Mover/Public/KinematicActorSimulation.h, строка 52 · prototype

```
UE_API FName UKinematicActorSimulation::GetNextModeName() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271361)

<a id="sym-272564"></a>

## UKinematicActorSimulation::HasFeaturesWithTag

Plugins/Experimental/Mover/Source/Mover/Public/KinematicActorSimulation.h, строка 54 · prototype

```
UE_API bool UKinematicActorSimulation::HasFeaturesWithTag(FGameplayTag TagToMatch,bool bRequireExactMatch) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271362)

<a id="sym-272565"></a>

## UKinematicActorSimulation::CancelFeaturesWithTag

Plugins/Experimental/Mover/Source/Mover/Public/KinematicActorSimulation.h, строка 55 · prototype

```
UE_API void UKinematicActorSimulation::CancelFeaturesWithTag(FGameplayTag TagToCancel,bool bRequireExactMatch=false)
```

[Разбор связанной реализации](symbols-0272.md#sym-271363)

<a id="sym-272566"></a>

## UKinematicActorSimulation::RegisterMovementMode

Plugins/Experimental/Mover/Source/Mover/Public/KinematicActorSimulation.h, строка 57 · prototype

```
UE_API void UKinematicActorSimulation::RegisterMovementMode(FModeRegistrationParams ModeRegisterParams)
```

[Разбор связанной реализации](symbols-0272.md#sym-271364)

<a id="sym-272567"></a>

## UKinematicActorSimulation::UnregisterMovementMode

Plugins/Experimental/Mover/Source/Mover/Public/KinematicActorSimulation.h, строка 58 · prototype

```
UE_API void UKinematicActorSimulation::UnregisterMovementMode(FModeRegistrationParams ModeRegisterParams)
```

[Разбор связанной реализации](symbols-0272.md#sym-271365)

<a id="sym-272568"></a>

## UKinematicActorSimulation::FindQueuedModifier

Plugins/Experimental/Mover/Source/Mover/Public/KinematicActorSimulation.h, строка 60 · prototype

```
UE_API const FMovementModifierBase * UKinematicActorSimulation::FindQueuedModifier(FMovementModifierHandle ModifierHandle) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271366)

<a id="sym-272569"></a>

## UKinematicActorSimulation::FindQueuedModifierByType

Plugins/Experimental/Mover/Source/Mover/Public/KinematicActorSimulation.h, строка 61 · prototype

```
UE_API const FMovementModifierBase * UKinematicActorSimulation::FindQueuedModifierByType(const UScriptStruct * ModifierType) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271367)

<a id="sym-272570"></a>

## UKinematicActorSimulation::QueueMovementModifier

Plugins/Experimental/Mover/Source/Mover/Public/KinematicActorSimulation.h, строка 62 · prototype

```
UE_API FMovementModifierHandle UKinematicActorSimulation::QueueMovementModifier(TSharedPtr<FMovementModifierBase> Modifier)
```

[Разбор связанной реализации](symbols-0272.md#sym-271368)

<a id="sym-272571"></a>

## UKinematicActorSimulation::CancelModifierFromHandle

Plugins/Experimental/Mover/Source/Mover/Public/KinematicActorSimulation.h, строка 63 · prototype

```
UE_API void UKinematicActorSimulation::CancelModifierFromHandle(FMovementModifierHandle ModifierHandle)
```

[Разбор связанной реализации](symbols-0272.md#sym-271369)

<a id="sym-272572"></a>

## UKinematicActorSimulation::RegisterMovementModes

Plugins/Experimental/Mover/Source/Mover/Public/KinematicActorSimulation.h, строка 69 · prototype

```
UE_API void UKinematicActorSimulation::RegisterMovementModes(const TMap<FName,TWeakObjectPtr<UBaseMovementMode>> & ModeMap,FName StartingModeName)
```

[Разбор связанной реализации](symbols-0272.md#sym-271370)

Комментарий исходника

```
Setup functions
```

<a id="sym-272573"></a>

## UKinematicActorSimulation::RegisterGlobalTransitions

Plugins/Experimental/Mover/Source/Mover/Public/KinematicActorSimulation.h, строка 70 · prototype

```
UE_API void UKinematicActorSimulation::RegisterGlobalTransitions(const TArray<TWeakObjectPtr<UBaseMovementModeTransition>> & Transitions)
```

[Разбор связанной реализации](symbols-0272.md#sym-271371)

<a id="sym-272574"></a>

## UKinematicActorSimulation::CheckForExternalChanges

Plugins/Experimental/Mover/Source/Mover/Public/KinematicActorSimulation.h, строка 72 · prototype

```
UE_API void UKinematicActorSimulation::CheckForExternalChanges(const FMoverTickStartData & SimStartingData)
```

[Разбор связанной реализации](symbols-0272.md#sym-271372)

<a id="sym-272575"></a>

## UKinematicActorSimulation::PrepareStateDataForNewFrame

Plugins/Experimental/Mover/Source/Mover/Public/KinematicActorSimulation.h, строка 76 · prototype

```
UE_API void UKinematicActorSimulation::PrepareStateDataForNewFrame(const FMoverTimeStep & TimeStep,const FMoverTickStartData & StartData,FMoverTickEndData & EndData)
```

[Разбор связанной реализации](symbols-0272.md#sym-271373)

Комментарий исходника

```
JAH NOTE: this is a good candidate for being in the base class
```

<a id="sym-272576"></a>

## UKinematicActorSimulation::OnPreSimulationAdvance

Plugins/Experimental/Mover/Source/Mover/Public/KinematicActorSimulation.h, строка 82 · prototype

```
UE_API void UKinematicActorSimulation::OnPreSimulationAdvance(const FMoverTimeStep & TimeStep,const FMoverTickStartData & StartData,FMoverTickEndData & EndData)
```

[Разбор связанной реализации](symbols-0272.md#sym-271374)

Комментарий исходника

```
Customizable events called by this simulation
UE_API virtual void OnInit();
UE_API virtual void OnDeinit();
```

<a id="sym-272577"></a>

## UKinematicActorSimulation::AdvanceSimulation

Plugins/Experimental/Mover/Source/Mover/Public/KinematicActorSimulation.h, строка 83 · prototype

```
UE_API void UKinematicActorSimulation::AdvanceSimulation(const FMoverTimeStep & TimeStep,const FMoverTickStartData & StartData,FMoverTickEndData & EndData)
```

[Разбор связанной реализации](symbols-0272.md#sym-271375)

<a id="sym-272578"></a>

## UKinematicActorSimulation::OnPostSimulationAdvance

Plugins/Experimental/Mover/Source/Mover/Public/KinematicActorSimulation.h, строка 84 · prototype

```
UE_API void UKinematicActorSimulation::OnPostSimulationAdvance(const FMoverTimeStep & TimeStep,const FMoverTickStartData & StartData,FMoverTickEndData & EndData)
```

[Разбор связанной реализации](symbols-0272.md#sym-271376)

<a id="sym-272579"></a>

## UKinematicActorSimulation::OnSimulationRolledBack

Plugins/Experimental/Mover/Source/Mover/Public/KinematicActorSimulation.h, строка 90 · prototype

```
UE_API void UKinematicActorSimulation::OnSimulationRolledBack(const FMoverTimeStep & NewBaseTimeStep,const FMoverSyncState & SyncState,const FMoverAuxStateContext & AuxState)
```

[Разбор связанной реализации](symbols-0272.md#sym-271377)

Комментарий исходника

```
JAH TODO: Make a version of this that provides the PREVIOUS state as well
UE_API virtual void OnSimulationRolledBack(const FMoverTimeStep& NewBaseTimeStep, const FMoverSyncState& PrevSyncState);
```

<a id="sym-272580"></a>

## UKinematicActorSimulation::GetContextNameSafe

Plugins/Experimental/Mover/Source/Mover/Public/KinematicActorSimulation.h, строка 129 · prototype

```
FString UKinematicActorSimulation::GetContextNameSafe() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271378)

<a id="sym-272581"></a>

## FLayeredMoveFinishVelocitySettings::FLayeredMoveFinishVelocitySettings

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMove.h, строка 39 · function

```
FLayeredMoveFinishVelocitySettings::FLayeredMoveFinishVelocitySettings()
```

AST · строки 39–43

```
40 Инициализирует — : SetVelocity(FVector::ZeroVector) , ClampVelocity(0.f) , FinishVelocityMode(ELayeredMoveFinishVelocityMode::MaintainLastRootMotionVelocity)
43 Пустое тело функции.
```

<a id="sym-272582"></a>

## FLayeredMoveFinishVelocitySettings::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMove.h, строка 45 · prototype

```
void FLayeredMoveFinishVelocitySettings::NetSerialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0272.md#sym-271379)

<a id="sym-272583"></a>

## FLayeredMoveBase::FLayeredMoveBase

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMove.h, строка 78 · prototype

```
UE_API FLayeredMoveBase::FLayeredMoveBase()
```

[Разбор связанной реализации](symbols-0272.md#sym-271380)

<a id="sym-272584"></a>

## FLayeredMoveBase::~FLayeredMoveBase

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMove.h, строка 79 · prototype

```
FLayeredMoveBase::~FLayeredMoveBase()
```

Явное объявление · строки 79–79

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-272585"></a>

## FLayeredMoveBase::HasGameplayTag

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMove.h, строка 112 · function

```
bool FLayeredMoveBase::HasGameplayTag(FGameplayTag TagToFind,bool bExactMatch) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 112–115

```
114 Возвращает false
```

<a id="sym-272586"></a>

## FLayeredMoveBase::GetGameplayTags

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMove.h, строка 118 · function

```
void FLayeredMoveBase::GetGameplayTags(FGameplayTagContainer & InOutTags) const
```

AST · строки 118–118

```
118 Пустое тело функции.
```

<a id="sym-272587"></a>

## FLayeredMoveBase::StartMove

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMove.h, строка 121 · prototype

```
UE_API void FLayeredMoveBase::StartMove(const UMoverComponent * MoverComp,UMoverBlackboard * SimBlackboard,double CurrentSimTimeMs)
```

[Разбор связанной реализации](symbols-0272.md#sym-271381)

Комментарий исходника

```
Kicks off this move, allowing any initialization to occur.
```

<a id="sym-272588"></a>

## FLayeredMoveBase::StartMove_Async

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMove.h, строка 123 · prototype

```
UE_API void FLayeredMoveBase::StartMove_Async(UMoverBlackboard * SimBlackboard,const FMoverTime & SimTime)
```

[Разбор связанной реализации](symbols-0272.md#sym-271382)

Комментарий исходника

```
Async version of the above
```

<a id="sym-272589"></a>

## FLayeredMoveBase::OnStart

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMove.h, строка 126 · function

```
void FLayeredMoveBase::OnStart(const UMoverComponent * MoverComp,UMoverBlackboard * SimBlackboard)
```

AST · строки 126–126

```
126 Пустое тело функции.
```

<a id="sym-272590"></a>

## FLayeredMoveBase::OnStart_Async

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMove.h, строка 128 · function

```
void FLayeredMoveBase::OnStart_Async(UMoverBlackboard * SimBlackboard,const FMoverTime & SimTime)
```

AST · строки 128–128

```
128 Пустое тело функции.
```

<a id="sym-272591"></a>

## FLayeredMoveBase::GenerateMove

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMove.h, строка 132 · function

```
bool FLayeredMoveBase::GenerateMove(const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,const UMoverComponent * MoverComp,UMoverBlackboard * SimBlackboard,FProposedMove & OutProposedMove)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 132–132

```
132 Возвращает false
```

<a id="sym-272592"></a>

## FLayeredMoveBase::GenerateMove_Async

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMove.h, строка 134 · prototype

```
UE_API bool FLayeredMoveBase::GenerateMove_Async(const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,UMoverBlackboard * SimBlackboard,FProposedMove & OutProposedMove)
```

[Разбор связанной реализации](symbols-0272.md#sym-271383)

Комментарий исходника

```
Async version of the above
```

<a id="sym-272593"></a>

## FLayeredMoveBase::SupportsAsync

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMove.h, строка 138 · function

```
bool FLayeredMoveBase::SupportsAsync() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 138–138

```
138 Возвращает false
```

<a id="sym-272594"></a>

## FLayeredMoveBase::IsFinished

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMove.h, строка 141 · prototype

```
UE_API bool FLayeredMoveBase::IsFinished(double CurrentSimTimeMs) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271384)

Комментарий исходника

```
Runtime query whether this move is finished and can be destroyed. The default implementation is based on DurationMs.
```

<a id="sym-272595"></a>

## FLayeredMoveBase::EndMove

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMove.h, строка 144 · prototype

```
UE_API void FLayeredMoveBase::EndMove(const UMoverComponent * MoverComp,UMoverBlackboard * SimBlackboard,double CurrentSimTimeMs)
```

[Разбор связанной реализации](symbols-0272.md#sym-271385)

Комментарий исходника

```
Ends this move, allowing any cleanup to occur.
```

<a id="sym-272596"></a>

## FLayeredMoveBase::EndMove_Async

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMove.h, строка 146 · prototype

```
UE_API void FLayeredMoveBase::EndMove_Async(UMoverBlackboard * SimBlackboard,double CurrentSimTimeMs)
```

[Разбор связанной реализации](symbols-0272.md#sym-271386)

Комментарий исходника

```
Async version of the above
```

<a id="sym-272597"></a>

## FLayeredMoveBase::OnEnd

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMove.h, строка 149 · function

```
void FLayeredMoveBase::OnEnd(const UMoverComponent * MoverComp,UMoverBlackboard * SimBlackboard,double CurrentSimTimeMs)
```

AST · строки 149–149

```
149 Пустое тело функции.
```

<a id="sym-272598"></a>

## FLayeredMoveBase::OnEnd_Async

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMove.h, строка 151 · function

```
void FLayeredMoveBase::OnEnd_Async(UMoverBlackboard * SimBlackboard,double CurrentSimTimeMs)
```

AST · строки 151–151

```
151 Пустое тело функции.
```

<a id="sym-272599"></a>

## FLayeredMoveBase::Clone

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMove.h, строка 154 · prototype

```
UE_API FLayeredMoveBase * FLayeredMoveBase::Clone() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271387)

Комментарий исходника

```
@return newly allocated copy of this FLayeredMoveBase. Must be overridden by child classes
```

<a id="sym-272600"></a>

## FLayeredMoveBase::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMove.h, строка 156 · prototype

```
UE_API void FLayeredMoveBase::NetSerialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0272.md#sym-271388)

<a id="sym-272601"></a>

## FLayeredMoveBase::GetScriptStruct

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMove.h, строка 158 · prototype

```
UE_API UScriptStruct * FLayeredMoveBase::GetScriptStruct() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271389)

<a id="sym-272602"></a>

## FLayeredMoveBase::ToSimpleString

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMove.h, строка 160 · prototype

```
UE_API FString FLayeredMoveBase::ToSimpleString() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271390)

<a id="sym-272603"></a>

## FLayeredMoveBase::AddReferencedObjects

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMove.h, строка 162 · function

```
void FLayeredMoveBase::AddReferencedObjects(class FReferenceCollector & Collector)
```

AST · строки 162–162

```
162 Пустое тело функции.
```

<a id="sym-272604"></a>

## FLayeredMoveBase::IsNearlyEqualTo

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMove.h, строка 172 · function

```
bool FLayeredMoveBase::IsNearlyEqualTo(const FLayeredMoveBase & Other) const
```

AST · строки 172–175

```
174 Возвращает GetScriptStruct()->CompareScriptStruct(this, &Other, /* PortFlags = */ 0)
```

<a id="sym-272605"></a>

## FLayeredMoveGroup::FLayeredMoveGroup

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMove.h, строка 195 · prototype

```
UE_API FLayeredMoveGroup::FLayeredMoveGroup()
```

[Разбор связанной реализации](symbols-0272.md#sym-271391)

<a id="sym-272606"></a>

## FLayeredMoveGroup::QueueLayeredMove

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMove.h, строка 204 · prototype

```
UE_API void FLayeredMoveGroup::QueueLayeredMove(TSharedPtr<FLayeredMoveBase> Move)
```

[Разбор связанной реализации](symbols-0272.md#sym-271392)

<a id="sym-272607"></a>

## FLayeredMoveGroup::CancelMovesByTag

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMove.h, строка 207 · prototype

```
void FLayeredMoveGroup::CancelMovesByTag(FGameplayTag Tag,bool bRequireExactMatch=false)
```

[Разбор связанной реализации](symbols-0272.md#sym-271393)

Комментарий исходника

```
Schedule matching layered moves to be cancelled ASAP
```

<a id="sym-272608"></a>

## FLayeredMoveGroup::HasAnyMoves

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMove.h, строка 209 · function

```
bool FLayeredMoveGroup::HasAnyMoves() const
```

AST · строки 209–209

```
209 Возвращает (!ActiveLayeredMoves.IsEmpty() || !QueuedLayeredMoves.IsEmpty())
```

<a id="sym-272609"></a>

## FLayeredMoveGroup::HasMove

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMove.h, строка 213 · function

```
bool FLayeredMoveGroup::HasMove() const
```

AST · строки 213–216

```
215 Возвращает FindActiveMove<MoveType>() || FindQueuedMove<MoveType>()
```

<a id="sym-272610"></a>

## FLayeredMoveGroup::GenerateActiveMoves

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMove.h, строка 219 · prototype

```
UE_API TArray<TSharedPtr<FLayeredMoveBase>> FLayeredMoveGroup::GenerateActiveMoves(const FMoverTimeStep & TimeStep,const UMoverComponent * MoverComp,UMoverBlackboard * SimBlackboard)
```

[Разбор связанной реализации](symbols-0272.md#sym-271395)

Комментарий исходника

```
Generates active layered move list (by calling FlushMoveArrays) and returns the an array of all currently active layered moves
```

<a id="sym-272611"></a>

## FLayeredMoveGroup::GenerateActiveMoves_Async

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMove.h, строка 220 · prototype

```
UE_API TArray<TSharedPtr<FLayeredMoveBase>> FLayeredMoveGroup::GenerateActiveMoves_Async(const FMoverTimeStep & TimeStep,UMoverBlackboard * SimBlackboard)
```

[Разбор связанной реализации](symbols-0272.md#sym-271396)

<a id="sym-272612"></a>

## FLayeredMoveGroup::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMove.h, строка 223 · prototype

```
UE_API void FLayeredMoveGroup::NetSerialize(FArchive & Ar,uint8 MaxNumMovesToSerialize=MAX_uint8)
```

[Разбор связанной реализации](symbols-0272.md#sym-271397)

Комментарий исходника

```
Serialize all moves and their states for this group
```

<a id="sym-272613"></a>

## FLayeredMoveGroup::operator =

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMove.h, строка 226 · prototype

```
UE_API FLayeredMoveGroup & FLayeredMoveGroup::operator =(const FLayeredMoveGroup & Other)
```

[Разбор связанной реализации](symbols-0272.md#sym-271399)

Комментарий исходника

```
Copy operator - deep copy so it can be used for archiving/saving off moves
```

<a id="sym-272614"></a>

## FLayeredMoveGroup::operator ==

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMove.h, строка 229 · prototype

```
UE_API bool FLayeredMoveGroup::operator ==(const FLayeredMoveGroup & Other) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271400)

Комментарий исходника

```
Comparison operator - needs matching LayeredMoves along with identical states in those structs
```

<a id="sym-272615"></a>

## FLayeredMoveGroup::operator !=

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMove.h, строка 232 · prototype

```
UE_API bool FLayeredMoveGroup::operator !=(const FLayeredMoveGroup & Other) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271401)

Комментарий исходника

```
Comparison operator
```

<a id="sym-272616"></a>

## FLayeredMoveGroup::HasSameContents

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMove.h, строка 235 · prototype

```
UE_API bool FLayeredMoveGroup::HasSameContents(const FLayeredMoveGroup & Other) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271402)

Комментарий исходника

```
Checks only whether there are matching LayeredMoves, but NOT necessarily identical states of each move
```

<a id="sym-272617"></a>

## FLayeredMoveGroup::AddStructReferencedObjects

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMove.h, строка 238 · prototype

```
UE_API void FLayeredMoveGroup::AddStructReferencedObjects(FReferenceCollector & Collector) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271403)

Комментарий исходника

```
Exposes references to GC system
```

<a id="sym-272618"></a>

## FLayeredMoveGroup::ToSimpleString

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMove.h, строка 241 · prototype

```
UE_API FString FLayeredMoveGroup::ToSimpleString() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271404)

Комментарий исходника

```
Get a simplified string representation of this group. Typically for debugging.
```

<a id="sym-272619"></a>

## FLayeredMoveGroup::PrepareCVDMirror

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMove.h, строка 246 · prototype

```
UE_API void FLayeredMoveGroup::PrepareCVDMirror() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271415)

Комментарий исходника

```
Populate Debug_ActiveMoves from ActiveLayeredMoves so CVD can display them via reflection.
Call just before tracing.
```

<a id="sym-272620"></a>

## FLayeredMoveGroup::GetActiveMoves

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMove.h, строка 249 · function

```
const TArray<TSharedPtr<FLayeredMoveBase>> & FLayeredMoveGroup::GetActiveMoves() const
```

Границы Ctags · строки 249–249

```
249 Возвращает ActiveLayeredMoves
```

<a id="sym-272621"></a>

## FLayeredMoveGroup::GetQueuedMoves

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMove.h, строка 250 · function

```
const TArray<TSharedPtr<FLayeredMoveBase>> & FLayeredMoveGroup::GetQueuedMoves() const
```

Границы Ctags · строки 250–250

```
250 Возвращает QueuedLayeredMoves
```

<a id="sym-272622"></a>

## FLayeredMoveGroup::FindActiveMove

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMove.h, строка 254 · function

```
const MoveType * FLayeredMoveGroup::FindActiveMove() const
```

AST · строки 254–257

```
256 Возвращает static_cast<const MoveType*>(FindActiveMove(MoveType::StaticStruct()))
```

<a id="sym-272623"></a>

## FLayeredMoveGroup::FindActiveMove

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMove.h, строка 258 · prototype

```
UE_API const FLayeredMoveBase * FLayeredMoveGroup::FindActiveMove(const UScriptStruct * LayeredMoveStructType) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271405)

<a id="sym-272624"></a>

## FLayeredMoveGroup::ForEachActiveMoveOfType

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMove.h, строка 262 · function

```
void FLayeredMoveGroup::ForEachActiveMoveOfType(TFunctionRef<void (MoveType &)> Func)
```

AST · строки 262–271

```
264 Перебор — for (const TSharedPtr<FLayeredMoveBase>& Move : ActiveLayeredMoves)
266   Если (Move.IsValid() && Move->GetScriptStruct()->IsChildOf(MoveType::StaticStruct()))
268     Вызывает Func(*static_cast<MoveType*>(Move.Get()))
```

<a id="sym-272625"></a>

## FLayeredMoveGroup::ForEachActiveMoveOfType

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMove.h, строка 275 · function

```
void FLayeredMoveGroup::ForEachActiveMoveOfType(TFunctionRef<void (const MoveType &)> Func) const
```

AST · строки 275–284

```
277 Перебор — for (const TSharedPtr<FLayeredMoveBase>& Move : ActiveLayeredMoves)
279   Если (Move.IsValid() && Move->GetScriptStruct()->IsChildOf(MoveType::StaticStruct()))
281     Вызывает Func(*static_cast<const MoveType*>(Move.Get()))
```

<a id="sym-272626"></a>

## FLayeredMoveGroup::FindQueuedMove

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMove.h, строка 288 · function

```
const MoveType * FLayeredMoveGroup::FindQueuedMove() const
```

AST · строки 288–291

```
290 Возвращает static_cast<const MoveType*>(FindQueuedMove(MoveType::StaticStruct()))
```

<a id="sym-272627"></a>

## FLayeredMoveGroup::FindQueuedMove

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMove.h, строка 292 · prototype

```
UE_API const FLayeredMoveBase * FLayeredMoveGroup::FindQueuedMove(const UScriptStruct * LayeredMoveStructType) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271406)

<a id="sym-272628"></a>

## FLayeredMoveGroup::ResetResidualVelocity

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMove.h, строка 295 · prototype

```
UE_API void FLayeredMoveGroup::ResetResidualVelocity()
```

[Разбор связанной реализации](symbols-0272.md#sym-271413)

Комментарий исходника

```
Resets residual velocity related settings
```

<a id="sym-272629"></a>

## FLayeredMoveGroup::Reset

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMove.h, строка 298 · prototype

```
UE_API void FLayeredMoveGroup::Reset()
```

[Разбор связанной реализации](symbols-0272.md#sym-271414)

Комментарий исходника

```
Resets residual velocity and clears active and queued moves
```

<a id="sym-272630"></a>

## FLayeredMoveGroup::FlushMoveArrays

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMove.h, строка 302 · prototype

```
UE_API void FLayeredMoveGroup::FlushMoveArrays(const UMoverComponent * MoverComp,UMoverBlackboard * SimBlackboard,const FMoverTime & SimTime,bool bIsAsync)
```

[Разбор связанной реализации](symbols-0272.md#sym-271407)

Комментарий исходника

```
Clears out any finished or invalid active moves and adds any queued moves to the active moves
```

<a id="sym-272631"></a>

## FLayeredMoveGroup::GatherResidualVelocitySettings

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMove.h, строка 305 · prototype

```
UE_API void FLayeredMoveGroup::GatherResidualVelocitySettings(const TSharedPtr<FLayeredMoveBase> & Move,bool & bResidualVelocityOverriden,bool & bClampVelocityOverriden)
```

[Разбор связанной реализации](symbols-0272.md#sym-271410)

Комментарий исходника

```
Helper function for gathering any residual velocity settings from layered moves that just ended
```

<a id="sym-272632"></a>

## FLayeredMoveGroup::NetSerializeLayeredMovesArray

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMove.h, строка 308 · prototype

```
UE_API void FLayeredMoveGroup::NetSerializeLayeredMovesArray(FArchive & Ar,TArray<TSharedPtr<FLayeredMoveBase>> & LayeredMovesArray,uint8 MaxNumLayeredMovesToSerialize=MAX_uint8)
```

[Разбор связанной реализации](symbols-0272.md#sym-271412)

Комментарий исходника

```
Helper function for serializing array of root motion sources
```

<a id="sym-272633"></a>

## FLayeredMoveInstancedData::USING_PARAMS

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 54 · prototype

```
FLayeredMoveInstancedData::USING_PARAMS(FLayeredMoveActivationParams)
```

[Одноимённые определения макроса](macros.md#macro-2010)

Комментарий исходника

```
@todo DanH: If we're already using a macro, might as well put the boilerplate virtuals in here
```

<a id="sym-272634"></a>

## FLayeredMoveInstancedData::FLayeredMoveInstancedData

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 56 · function

```
FLayeredMoveInstancedData::FLayeredMoveInstancedData()
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-272635"></a>

## FLayeredMoveInstancedData::~FLayeredMoveInstancedData

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 57 · prototype

```
FLayeredMoveInstancedData::~FLayeredMoveInstancedData()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-272636"></a>

## FLayeredMoveInstancedData::operator ==

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 59 · prototype

```
UE_API bool FLayeredMoveInstancedData::operator ==(const FLayeredMoveInstancedData & Other) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271416)

Комментарий исходника

```
Checks if
```

<a id="sym-272637"></a>

## FLayeredMoveInstancedData::operator !=

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 60 · function

```
bool FLayeredMoveInstancedData::operator !=(const FLayeredMoveInstancedData & Other) const
```

AST · строки 60–60

```
60 Возвращает !operator==(Other)
```

<a id="sym-272638"></a>

## FLayeredMoveInstancedData::Clone

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 63 · function

```
FLayeredMoveInstancedData * FLayeredMoveInstancedData::Clone() const
```

AST · строки 63–63

```
63 Возвращает new FLayeredMoveInstancedData(*this)
```

<a id="sym-272639"></a>

## FLayeredMoveInstancedData::GetScriptStruct

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 66 · function

```
UScriptStruct * FLayeredMoveInstancedData::GetScriptStruct() const
```

Возвращает результат StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–66

```
66 Возвращает StaticStruct()
```

<a id="sym-272640"></a>

## FLayeredMoveInstancedData::Equals

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 69 · prototype

```
UE_API bool FLayeredMoveInstancedData::Equals(const FLayeredMoveInstancedData & OtherData) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271417)

Комментарий исходника

```
@return True if this move data is identical to OtherData. OtherData is guaranteed to be safe to cast to the implementing type.
```

<a id="sym-272641"></a>

## FLayeredMoveInstancedData::IsNearlyEqualTo

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 79 · function

```
bool FLayeredMoveInstancedData::IsNearlyEqualTo(const FLayeredMoveInstancedData & Other) const
```

AST · строки 79–82

```
81 Возвращает GetScriptStruct()->CompareScriptStruct(this, &Other, /* PortFlags = */ 0)
```

<a id="sym-272642"></a>

## FLayeredMoveInstancedData::ActivateFromContext

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 85 · prototype

```
UE_API void FLayeredMoveInstancedData::ActivateFromContext(const FLayeredMoveActivationParams * ActivationParams)
```

[Разбор связанной реализации](symbols-0272.md#sym-271418)

Комментарий исходника

```
Called when a queued layered move is activated. Provides an opportunity to initialize Layered MoveData
```

<a id="sym-272643"></a>

## FLayeredMoveInstancedData::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 87 · prototype

```
UE_API void FLayeredMoveInstancedData::NetSerialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0272.md#sym-271419)

<a id="sym-272644"></a>

## FLayeredMoveInstancedData::AddReferencedObjects

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 89 · function

```
void FLayeredMoveInstancedData::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 89–89

```
89 Пустое тело функции.
```

<a id="sym-272645"></a>

## FLayeredMoveInstancedData::HasGameplayTag

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 92 · function

```
bool FLayeredMoveInstancedData::HasGameplayTag(FGameplayTag TagToFind,bool bExactMatch) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 92–92

```
92 Возвращает false
```

<a id="sym-272646"></a>

## FLayeredMoveInstancedData::GetStartSimTimeMs

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 94 · function

```
double FLayeredMoveInstancedData::GetStartSimTimeMs() const
```

AST · строки 94–94

```
94 Возвращает StartSimTimeMs
```

<a id="sym-272647"></a>

## ULayeredMoveLogic::USING_MOVE_DATA

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 138 · prototype

```
ULayeredMoveLogic::USING_MOVE_DATA(FLayeredMoveInstancedData)
```

[Одноимённые определения макроса](macros.md#macro-2009)

<a id="sym-272648"></a>

## ULayeredMoveLogic::GetInstancedDataType

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 142 · function

```
UScriptStruct * ULayeredMoveLogic::GetInstancedDataType() const
```

AST · строки 142–142

```
142 Возвращает InstancedDataStructType
```

<a id="sym-272649"></a>

## ULayeredMoveLogic::GetFinishVelocitySettings

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 144 · function

```
const FLayeredMoveFinishVelocitySettings & ULayeredMoveLogic::GetFinishVelocitySettings() const
```

Границы Ctags · строки 144–144

```
144 Возвращает FinishVelocitySettings
```

<a id="sym-272650"></a>

## ULayeredMoveLogic::GetMixMode

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 145 · function

```
EMoveMixMode ULayeredMoveLogic::GetMixMode() const
```

AST · строки 145–145

```
145 Возвращает MixMode
```

<a id="sym-272651"></a>

## ULayeredMoveLogic::GetPriority

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 146 · function

```
uint8 ULayeredMoveLogic::GetPriority() const
```

AST · строки 146–146

```
146 Возвращает Priority
```

<a id="sym-272652"></a>

## ULayeredMoveLogic::ValidateMoveDataGetSet

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 149 · prototype

```
bool ULayeredMoveLogic::ValidateMoveDataGetSet(const UObject * ObjectValidatingData,const ULayeredMoveLogic * MoveLogic,const FStructProperty * MoveDataProperty,const uint8 * MoveDataPtr,FFrame & StackFrame)
```

[Разбор связанной реализации](symbols-0272.md#sym-271429)

Комментарий исходника

```
Helper function for validating move data when passing data and logic to/from BP
```

<a id="sym-272653"></a>

## ULayeredMoveLogic::SupportsAsync

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 153 · function

```
bool ULayeredMoveLogic::SupportsAsync() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 153–153

```
153 Возвращает false
```

<a id="sym-272654"></a>

## ULayeredMoveLogic::OnStart

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 163 · prototype

```
UE_API void ULayeredMoveLogic::OnStart(const FMoverTimeStep & TimeStep,UMoverBlackboard * SimBlackboard)
```

Явное объявление · строки 163–163

```
163 Событие ULayeredMoveLogic::OnStart допускает переопределение в Blueprint. Нативная точка реализации — OnStart_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0273.md#sym-272658)

<a id="sym-272655"></a>

## ULayeredMoveLogic::OnEnd

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 167 · prototype

```
UE_API void ULayeredMoveLogic::OnEnd(const FMoverTimeStep & TimeStep,UMoverBlackboard * SimBlackboard)
```

Явное объявление · строки 167–167

```
167 Событие ULayeredMoveLogic::OnEnd допускает переопределение в Blueprint. Нативная точка реализации — OnEnd_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0273.md#sym-272659)

<a id="sym-272656"></a>

## ULayeredMoveLogic::GenerateMove

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 171 · prototype

```
UE_API bool ULayeredMoveLogic::GenerateMove(const FMoverTimeStep & TimeStep,UMoverBlackboard * SimBlackboard,const FMoverTickStartData & StartState,FProposedMove & OutProposedMove)
```

Явное объявление · строки 171–171

```
171 Событие ULayeredMoveLogic::GenerateMove допускает переопределение в Blueprint. Нативная точка реализации — GenerateMove_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0273.md#sym-272660)

<a id="sym-272657"></a>

## ULayeredMoveLogic::IsFinished

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 175 · prototype

```
UE_API bool ULayeredMoveLogic::IsFinished(const FMoverTimeStep & TimeStep,const UMoverBlackboard * SimBlackboard)
```

Явное объявление · строки 175–175

```
175 Событие ULayeredMoveLogic::IsFinished допускает переопределение в Blueprint. Нативная точка реализации — IsFinished_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0272.md#sym-271421)

<a id="sym-272658"></a>

## ULayeredMoveLogic::OnStart_Implementation

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 177 · function

```
void ULayeredMoveLogic::OnStart_Implementation(const FMoverTimeStep & TimeStep,UMoverBlackboard * SimBlackboard)
```

AST · строки 177–177

```
177 Пустое тело функции.
```

<a id="sym-272659"></a>

## ULayeredMoveLogic::OnEnd_Implementation

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 178 · function

```
void ULayeredMoveLogic::OnEnd_Implementation(const FMoverTimeStep & TimeStep,UMoverBlackboard * SimBlackboard)
```

AST · строки 178–178

```
178 Пустое тело функции.
```

<a id="sym-272660"></a>

## ULayeredMoveLogic::GenerateMove_Implementation

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 179 · function

```
bool ULayeredMoveLogic::GenerateMove_Implementation(const FMoverTimeStep & TimeStep,UMoverBlackboard * SimBlackboard,const FMoverTickStartData & StartState,FProposedMove & OutProposedMove)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 179–179

```
179 Возвращает false
```

<a id="sym-272661"></a>

## ULayeredMoveLogic::IsFinished_Implementation

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 180 · prototype

```
UE_API bool ULayeredMoveLogic::IsFinished_Implementation(const FMoverTimeStep & TimeStep,const UMoverBlackboard * SimBlackboard)
```

[Разбор связанной реализации](symbols-0272.md#sym-271421)

<a id="sym-272662"></a>

## ULayeredMoveLogic::OnStart_Async

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 184 · prototype

```
UE_API void ULayeredMoveLogic::OnStart_Async(UMoverBlackboard * SimBlackboard,const FMoverTime & SimTime)
```

Явное объявление · строки 184–184

```
184 Событие ULayeredMoveLogic::OnStart_Async допускает переопределение в Blueprint. Нативная точка реализации — OnStart_Async_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0273.md#sym-272665)

<a id="sym-272663"></a>

## ULayeredMoveLogic::GenerateMove_Async

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 188 · prototype

```
UE_API bool ULayeredMoveLogic::GenerateMove_Async(const FMoverTimeStep & TimeStep,UMoverBlackboard * SimBlackboard,const FMoverTickStartData & StartState,FProposedMove & OutProposedMove)
```

Явное объявление · строки 188–188

```
188 Событие ULayeredMoveLogic::GenerateMove_Async допускает переопределение в Blueprint. Нативная точка реализации — GenerateMove_Async_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0273.md#sym-272666)

<a id="sym-272664"></a>

## ULayeredMoveLogic::OnEnd_Async

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 192 · prototype

```
UE_API void ULayeredMoveLogic::OnEnd_Async(UMoverBlackboard * SimBlackboard,const FMoverTime & SimTime)
```

Явное объявление · строки 192–192

```
192 Событие ULayeredMoveLogic::OnEnd_Async допускает переопределение в Blueprint. Нативная точка реализации — OnEnd_Async_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0273.md#sym-272667)

<a id="sym-272665"></a>

## ULayeredMoveLogic::OnStart_Async_Implementation

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 194 · function

```
void ULayeredMoveLogic::OnStart_Async_Implementation(UMoverBlackboard *,const FMoverTime &)
```

AST · строки 194–194

```
194 Пустое тело функции.
```

<a id="sym-272666"></a>

## ULayeredMoveLogic::GenerateMove_Async_Implementation

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 195 · function

```
bool ULayeredMoveLogic::GenerateMove_Async_Implementation(const FMoverTimeStep &,UMoverBlackboard *,const FMoverTickStartData &,FProposedMove &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 195–195

```
195 Возвращает false
```

<a id="sym-272667"></a>

## ULayeredMoveLogic::OnEnd_Async_Implementation

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 196 · function

```
void ULayeredMoveLogic::OnEnd_Async_Implementation(UMoverBlackboard *,const FMoverTime &)
```

AST · строки 196–196

```
196 Пустое тело функции.
```

<a id="sym-272668"></a>

## ULayeredMoveLogic::AccessExecutionMoveData

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 200 · function

```
MoveDataT & ULayeredMoveLogic::AccessExecutionMoveData() const
```

Границы Ctags с фрагментами · строки 200–213

```
202 Ветка препроцессора — #if UE_BUILD_SHIPPING || UE_BUILD_TEST
203   Если (!ensure(InstancedDataStructType))
205     Вызывает UE_LOGF(LogMover, Error, "Move Logic needs an active data struct type. If no data is needed consider using the default move data type.")
206     Объявляет — static MoveDataT GarbageData;
207     Возвращает GarbageData
211 Вызывает check(InstancedDataStructType)
212 Возвращает static_cast<MoveDataT&>(*CurrentInstancedData)
```

<a id="sym-272669"></a>

## ULayeredMoveLogic::K2_GetActiveMoveData

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 220 · prototype

```
bool ULayeredMoveLogic::K2_GetActiveMoveData(ULayeredMoveLogic * MoveLogic,FLayeredMoveInstancedData & OutMoveData)
```

[Разбор связанной реализации](symbols-0272.md#sym-271422)

Комментарий исходника

```
Gets active move data that is tied to this active move. Use SetActiveMoveData to write active move data.
Note: Make sure break node is the correct data type specified by the layered move logic.
```

<a id="sym-272670"></a>

## ULayeredMoveLogic::DECLARE_FUNCTION

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 221 · prototype

```
ULayeredMoveLogic::DECLARE_FUNCTION(execK2_GetActiveMoveData)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-272671"></a>

## ULayeredMoveLogic::K2_SetActiveMoveData

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 228 · prototype

```
void ULayeredMoveLogic::K2_SetActiveMoveData(ULayeredMoveLogic * MoveLogic,const FLayeredMoveInstancedData & OutMoveData)
```

[Разбор связанной реализации](symbols-0272.md#sym-271424)

Комментарий исходника

```
Sets active move data that is tied to this active move. Use GetActiveMoveData to read current active move data.
Note: Make sure make node is the correct data type specified by the layered move logic.
```

<a id="sym-272672"></a>

## ULayeredMoveLogic::DECLARE_FUNCTION

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 229 · prototype

```
ULayeredMoveLogic::DECLARE_FUNCTION(execK2_SetActiveMoveData)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-272673"></a>

## FLayeredMoveInstance::FLayeredMoveInstance

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 272 · prototype

```
UE_API FLayeredMoveInstance::FLayeredMoveInstance()
```

[Разбор связанной реализации](symbols-0272.md#sym-271426)

<a id="sym-272674"></a>

## FLayeredMoveInstance::FLayeredMoveInstance

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 273 · prototype

```
UE_API FLayeredMoveInstance::FLayeredMoveInstance(const FLayeredMoveInstance & OtherLayeredMoveInstance)
```

[Разбор связанной реализации](symbols-0272.md#sym-271427)

<a id="sym-272675"></a>

## FLayeredMoveInstance::FLayeredMoveInstance

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 274 · prototype

```
UE_API FLayeredMoveInstance::FLayeredMoveInstance(const TSharedRef<FLayeredMoveInstancedData> & InMoveData,ULayeredMoveLogic * InMoveLogic=nullptr)
```

[Разбор связанной реализации](symbols-0272.md#sym-271428)

<a id="sym-272676"></a>

## FLayeredMoveInstance::operator ==

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 277 · function

```
bool FLayeredMoveInstance::operator ==(const TSubclassOf<ULayeredMoveLogic> & LogicClass) const
```

AST · строки 277–277

```
277 Возвращает MoveLogic && MoveLogic->IsA(LogicClass)
```

<a id="sym-272677"></a>

## FLayeredMoveInstance::operator ==

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 278 · function

```
bool FLayeredMoveInstance::operator ==(const UScriptStruct * MoveDataType) const
```

AST · строки 278–278

```
278 Возвращает InstanceMoveData->GetScriptStruct()->IsChildOf(MoveDataType)
```

<a id="sym-272678"></a>

## FLayeredMoveInstance::HasLogic

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 280 · function

```
bool FLayeredMoveInstance::HasLogic() const
```

Результат определяет оператор != для левого операнда MoveLogic и правого операнда nullptr.

AST · строки 280–280

```
280 Возвращает MoveLogic != nullptr
```

<a id="sym-272679"></a>

## FLayeredMoveInstance::GetLogicClass

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 281 · function

```
const UClass * FLayeredMoveInstance::GetLogicClass() const
```

Возвращает результат MoveLogic->GetClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–281

```
281 Возвращает MoveLogic->GetClass()
```

<a id="sym-272680"></a>

## FLayeredMoveInstance::StartMove

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 283 · prototype

```
UE_API void FLayeredMoveInstance::StartMove(const FMoverTimeStep & TimeStep,UMoverBlackboard * SimBlackboard) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271439)

<a id="sym-272681"></a>

## FLayeredMoveInstance::GenerateMove

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 284 · prototype

```
UE_API bool FLayeredMoveInstance::GenerateMove(const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,UMoverBlackboard * SimBlackboard,FProposedMove & OutProposedMove) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271440)

<a id="sym-272682"></a>

## FLayeredMoveInstance::EndMove

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 285 · prototype

```
UE_API void FLayeredMoveInstance::EndMove(const FMoverTimeStep & TimeStep,UMoverBlackboard * SimBlackboard) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271441)

<a id="sym-272683"></a>

## FLayeredMoveInstance::IsFinished

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 286 · prototype

```
UE_API bool FLayeredMoveInstance::IsFinished(const FMoverTimeStep & TimeStep,const UMoverBlackboard * SimBlackboard) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271442)

<a id="sym-272684"></a>

## FLayeredMoveInstance::StartMove_Async

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 289 · prototype

```
UE_API void FLayeredMoveInstance::StartMove_Async(UMoverBlackboard * SimBlackboard,const FMoverTime & SimTime) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271443)

Комментарий исходника

```
Async equivalents, safe to call from the simulation worker thread when the logic SupportsAsync()
```

<a id="sym-272685"></a>

## FLayeredMoveInstance::GenerateMove_Async

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 290 · prototype

```
UE_API bool FLayeredMoveInstance::GenerateMove_Async(const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,UMoverBlackboard * SimBlackboard,FProposedMove & OutProposedMove) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271444)

<a id="sym-272686"></a>

## FLayeredMoveInstance::EndMove_Async

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 291 · prototype

```
UE_API void FLayeredMoveInstance::EndMove_Async(UMoverBlackboard * SimBlackboard,const FMoverTime & SimTime) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271445)

<a id="sym-272687"></a>

## FLayeredMoveInstance::GetLogic

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 294 · function

```
ULayeredMoveLogic * FLayeredMoveInstance::GetLogic() const
```

Возвращает результат MoveLogic.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 294–294

```
294 Возвращает MoveLogic.Get()
```

<a id="sym-272688"></a>

## FLayeredMoveInstance::GetFinishVelocitySettings

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 296 · prototype

```
UE_API const FLayeredMoveFinishVelocitySettings & FLayeredMoveInstance::GetFinishVelocitySettings() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271446)

<a id="sym-272689"></a>

## FLayeredMoveInstance::GetMixMode

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 297 · prototype

```
UE_API EMoveMixMode FLayeredMoveInstance::GetMixMode() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271447)

<a id="sym-272690"></a>

## FLayeredMoveInstance::GetPriority

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 298 · function

```
uint8 FLayeredMoveInstance::GetPriority() const
```

Возвращает результат MoveLogic->GetPriority без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 298–298

```
298 Возвращает MoveLogic->GetPriority()
```

<a id="sym-272691"></a>

## FLayeredMoveInstance::GetStartingTimeMs

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 299 · function

```
double FLayeredMoveInstance::GetStartingTimeMs() const
```

Возвращает результат InstanceMoveData->GetStartSimTimeMs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 299–299

```
299 Возвращает InstanceMoveData->GetStartSimTimeMs()
```

<a id="sym-272692"></a>

## FLayeredMoveInstance::HasGameplayTag

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 300 · function

```
bool FLayeredMoveInstance::HasGameplayTag(FGameplayTag TagToFind,bool bExactMatch) const
```

Возвращает результат InstanceMoveData->HasGameplayTag с аргументами TagToFind, bExactMatch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 300–300

```
300 Возвращает InstanceMoveData->HasGameplayTag(TagToFind, bExactMatch)
```

<a id="sym-272693"></a>

## FLayeredMoveInstance::Clone

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 302 · prototype

```
UE_API FLayeredMoveInstance FLayeredMoveInstance::Clone() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271448)

<a id="sym-272694"></a>

## FLayeredMoveInstance::GetDataStructType

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 303 · function

```
UScriptStruct * FLayeredMoveInstance::GetDataStructType() const
```

Возвращает результат InstanceMoveData->GetScriptStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 303–303

```
303 Возвращает InstanceMoveData->GetScriptStruct()
```

<a id="sym-272695"></a>

## FLayeredMoveInstance::GetMoveData

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 304 · function

```
const FLayeredMoveInstancedData * FLayeredMoveInstance::GetMoveData() const
```

Возвращает результат InstanceMoveData.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 304–304

```
304 Возвращает InstanceMoveData.Get()
```

<a id="sym-272696"></a>

## FLayeredMoveInstance::AddReferencedObjects

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 305 · function

```
void FLayeredMoveInstance::AddReferencedObjects(FReferenceCollector & Collector) const
```

Передаёт управление InstanceMoveData->AddReferencedObjects с аргументами Collector. Сам вызов записан как отдельная инструкция.

AST · строки 305–305

```
305 Вызывает InstanceMoveData->AddReferencedObjects(Collector)
```

<a id="sym-272697"></a>

## FLayeredMoveInstance::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 307 · prototype

```
UE_API void FLayeredMoveInstance::NetSerialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0272.md#sym-271449)

<a id="sym-272698"></a>

## FLayeredMoveInstance::GetSerializedMoveLogicClass

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 309 · prototype

```
UE_API const UClass * FLayeredMoveInstance::GetSerializedMoveLogicClass() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271451)

<a id="sym-272699"></a>

## FLayeredMoveInstance::PopulateMissingActiveMoveLogic

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveBase.h, строка 317 · prototype

```
UE_API bool FLayeredMoveInstance::PopulateMissingActiveMoveLogic(const TArray<TObjectPtr<ULayeredMoveLogic>> & RegisteredMoves)
```

[Разбор связанной реализации](symbols-0272.md#sym-271452)

Комментарий исходника

```
This function populates the MoveLogic reference of ActiveMoves that don't have any logic classes. This is necessary as
active move data received from NetSerialize doesn't necessarily have the Logic class it was activated with.
Note: Currently we are NetSerializing the MoveLogic class so that we can then populate Logic from using the registered move array
on the MoverComponent but eventually we should use a ID mapping or something better to avoid serializing the MoveLogic class.
```

<a id="sym-272700"></a>

## FLayeredMoveInstanceGroup::FLayeredMoveInstanceGroup

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveGroup.h, строка 30 · prototype

```
UE_API FLayeredMoveInstanceGroup::FLayeredMoveInstanceGroup()
```

[Разбор связанной реализации](symbols-0272.md#sym-271453)

<a id="sym-272701"></a>

## FLayeredMoveInstanceGroup::operator =

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveGroup.h, строка 31 · prototype

```
UE_API FLayeredMoveInstanceGroup & FLayeredMoveInstanceGroup::operator =(const FLayeredMoveInstanceGroup & Other)
```

[Разбор связанной реализации](symbols-0272.md#sym-271454)

<a id="sym-272702"></a>

## FLayeredMoveInstanceGroup::operator ==

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveGroup.h, строка 32 · prototype

```
UE_API bool FLayeredMoveInstanceGroup::operator ==(const FLayeredMoveInstanceGroup & Other) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271456)

<a id="sym-272703"></a>

## FLayeredMoveInstanceGroup::operator !=

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveGroup.h, строка 33 · function

```
bool FLayeredMoveInstanceGroup::operator !=(const FLayeredMoveInstanceGroup & Other) const
```

AST · строки 33–33

```
33 Возвращает !operator==(Other)
```

<a id="sym-272704"></a>

## FLayeredMoveInstanceGroup::HasSameContents

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveGroup.h, строка 36 · prototype

```
UE_API bool FLayeredMoveInstanceGroup::HasSameContents(const FLayeredMoveInstanceGroup & Other) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271458)

Комментарий исходника

```
Checks only whether there are matching LayeredMoves, but NOT necessarily identical states of each move
```

<a id="sym-272705"></a>

## FLayeredMoveInstanceGroup::GenerateMixedMove

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveGroup.h, строка 38 · prototype

```
UE_API bool FLayeredMoveInstanceGroup::GenerateMixedMove(const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,UMovementMixer & MovementMixer,UMoverBlackboard * SimBlackboard,FProposedMove & OutMixedMove)
```

[Разбор связанной реализации](symbols-0272.md#sym-271460)

<a id="sym-272706"></a>

## FLayeredMoveInstanceGroup::ApplyResidualVelocity

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveGroup.h, строка 39 · prototype

```
UE_API void FLayeredMoveInstanceGroup::ApplyResidualVelocity(FProposedMove & InOutProposedMove)
```

[Разбор связанной реализации](symbols-0272.md#sym-271459)

<a id="sym-272707"></a>

## FLayeredMoveInstanceGroup::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveGroup.h, строка 40 · prototype

```
UE_API void FLayeredMoveInstanceGroup::NetSerialize(FArchive & Ar,uint8 MaxNumMovesToSerialize=MAX_uint8)
```

[Разбор связанной реализации](symbols-0272.md#sym-271461)

<a id="sym-272708"></a>

## FLayeredMoveInstanceGroup::AddStructReferencedObjects

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveGroup.h, строка 41 · prototype

```
UE_API void FLayeredMoveInstanceGroup::AddStructReferencedObjects(FReferenceCollector & Collector) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271463)

<a id="sym-272709"></a>

## FLayeredMoveInstanceGroup::ResetResidualVelocity

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveGroup.h, строка 42 · prototype

```
UE_API void FLayeredMoveInstanceGroup::ResetResidualVelocity()
```

[Разбор связанной реализации](symbols-0272.md#sym-271464)

<a id="sym-272710"></a>

## FLayeredMoveInstanceGroup::Reset

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveGroup.h, строка 43 · prototype

```
UE_API void FLayeredMoveInstanceGroup::Reset()
```

[Разбор связанной реализации](symbols-0272.md#sym-271465)

<a id="sym-272711"></a>

## FLayeredMoveInstanceGroup::PopulateMissingActiveMoveLogic

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveGroup.h, строка 49 · prototype

```
UE_API void FLayeredMoveInstanceGroup::PopulateMissingActiveMoveLogic(const TArray<TObjectPtr<ULayeredMoveLogic>> & RegisteredMoves)
```

[Разбор связанной реализации](symbols-0272.md#sym-271466)

Комментарий исходника

```
Loops through all Queued and Active moves and populates any missing MoveLogic using FLayeredMoveInstance::PopulateMissingActiveMoveLogic.
See FLayeredMoveInstance::PopulateMissingActiveMoveLogic function for more details.
```

<a id="sym-272712"></a>

## FLayeredMoveInstanceGroup::QueueLayeredMove

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveGroup.h, строка 52 · prototype

```
UE_API void FLayeredMoveInstanceGroup::QueueLayeredMove(const TSharedPtr<FLayeredMoveInstance> & Move)
```

[Разбор связанной реализации](symbols-0272.md#sym-271457)

Комментарий исходника

```
Adds the active move to the queued array of the move group
```

<a id="sym-272713"></a>

## FLayeredMoveInstanceGroup::HasAnyMoves

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveGroup.h, строка 55 · function

```
bool FLayeredMoveInstanceGroup::HasAnyMoves() const
```

AST · строки 55–55

```
55 Возвращает (!ActiveMoves.IsEmpty() || !QueuedMoves.IsEmpty())
```

<a id="sym-272714"></a>

## FLayeredMoveInstanceGroup::HasMove

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveGroup.h, строка 59 · function

```
bool FLayeredMoveInstanceGroup::HasMove() const
```

AST · строки 59–62

```
61 Возвращает FindActiveMove<MoveElementT>() || FindQueuedMove<MoveElementT>()
```

<a id="sym-272715"></a>

## FLayeredMoveInstanceGroup::ToSimpleString

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveGroup.h, строка 65 · prototype

```
UE_API FString FLayeredMoveInstanceGroup::ToSimpleString() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271467)

Комментарий исходника

```
Get a simplified string representation of this group. Typically for debugging.
```

<a id="sym-272716"></a>

## FLayeredMoveInstanceGroup::FindActiveMove

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveGroup.h, строка 69 · function

```
const FLayeredMoveInstance * FLayeredMoveInstanceGroup::FindActiveMove(TSubclassOf<ULayeredMoveLogic> MoveLogicClass=MoveLogicT::StaticClass ()) const
```

Возвращает результат PrivateFindActiveMove с аргументами MoveLogicClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает PrivateFindActiveMove(MoveLogicClass)
```

<a id="sym-272717"></a>

## FLayeredMoveInstanceGroup::FindActiveMove

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveGroup.h, строка 76 · function

```
const FLayeredMoveInstance * FLayeredMoveInstanceGroup::FindActiveMove(const UScriptStruct * MoveDataType=MoveDataT::StaticStruct ()) const
```

Возвращает результат PrivateFindActiveMove с аргументами MoveDataType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает PrivateFindActiveMove(MoveDataType)
```

<a id="sym-272718"></a>

## FLayeredMoveInstanceGroup::FindQueuedMove

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveGroup.h, строка 83 · function

```
const FLayeredMoveInstance * FLayeredMoveInstanceGroup::FindQueuedMove(TSubclassOf<ULayeredMoveLogic> MoveLogicClass=MoveLogicT::StaticClass ()) const
```

Возвращает результат PrivateFindQueuedMove с аргументами MoveLogicClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает PrivateFindQueuedMove(MoveLogicClass)
```

<a id="sym-272719"></a>

## FLayeredMoveInstanceGroup::FindQueuedMove

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveGroup.h, строка 90 · function

```
const FLayeredMoveInstance * FLayeredMoveInstanceGroup::FindQueuedMove(const UScriptStruct * MoveDataType=MoveDataT::StaticStruct ()) const
```

Возвращает результат PrivateFindQueuedMove с аргументами MoveDataType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает PrivateFindQueuedMove(MoveDataType)
```

<a id="sym-272720"></a>

## FLayeredMoveInstanceGroup::CancelMovesByTag

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveGroup.h, строка 96 · prototype

```
void FLayeredMoveInstanceGroup::CancelMovesByTag(FGameplayTag Tag,bool bRequireExactMatch)
```

[Разбор связанной реализации](symbols-0272.md#sym-271472)

Комментарий исходника

```
Cancel any active or queued moves with a matching tag
```

<a id="sym-272721"></a>

## FLayeredMoveInstanceGroup::FlushMoveArrays

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveGroup.h, строка 99 · prototype

```
UE_API void FLayeredMoveInstanceGroup::FlushMoveArrays(const FMoverTimeStep & TimeStep,UMoverBlackboard * SimBlackboard,bool bIsAsync=false)
```

[Разбор связанной реализации](symbols-0272.md#sym-271474)

Комментарий исходника

```
Clears out any finished or invalid active moves and adds any queued moves to the active moves
```

<a id="sym-272722"></a>

## FLayeredMoveInstanceGroup::GenerateActiveMoves_Async

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveGroup.h, строка 102 · prototype

```
UE_API TArray<TSharedPtr<FLayeredMoveInstance>> FLayeredMoveInstanceGroup::GenerateActiveMoves_Async(const FMoverTimeStep & TimeStep,UMoverBlackboard * SimBlackboard)
```

[Разбор связанной реализации](symbols-0272.md#sym-271477)

Комментарий исходника

```
Flushes move arrays using async start/end calls, then returns only moves whose logic SupportsAsync()
```

<a id="sym-272723"></a>

## FLayeredMoveInstanceGroup::ProcessFinishedMove

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveGroup.h, строка 106 · prototype

```
void FLayeredMoveInstanceGroup::ProcessFinishedMove(const FLayeredMoveInstance & Move,bool & bResidualVelocityOverriden,bool & bClampVelocityOverriden)
```

[Разбор связанной реализации](symbols-0272.md#sym-271479)

Комментарий исходника

```
Helper function for gathering any residual velocity settings from layered moves that just ended
```

<a id="sym-272724"></a>

## FLayeredMoveInstanceGroup::PrivateFindActiveMove

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveGroup.h, строка 115 · prototype

```
const FLayeredMoveInstance * FLayeredMoveInstanceGroup::PrivateFindActiveMove(const TSubclassOf<ULayeredMoveLogic> & MoveLogicClass) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271468)

<a id="sym-272725"></a>

## FLayeredMoveInstanceGroup::PrivateFindActiveMove

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveGroup.h, строка 116 · prototype

```
const FLayeredMoveInstance * FLayeredMoveInstanceGroup::PrivateFindActiveMove(const UScriptStruct * MoveDataType) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271469)

<a id="sym-272726"></a>

## FLayeredMoveInstanceGroup::PrivateFindQueuedMove

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveGroup.h, строка 117 · prototype

```
const FLayeredMoveInstance * FLayeredMoveInstanceGroup::PrivateFindQueuedMove(const TSubclassOf<ULayeredMoveLogic> & MoveLogicClass) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271470)

<a id="sym-272727"></a>

## FLayeredMoveInstanceGroup::PrivateFindQueuedMove

Plugins/Experimental/Mover/Source/Mover/Public/LayeredMoveGroup.h, строка 118 · prototype

```
const FLayeredMoveInstance * FLayeredMoveInstanceGroup::PrivateFindQueuedMove(const UScriptStruct * MoveDataType) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271471)

<a id="sym-272728"></a>

## UMotionWarpingMoverAdapter::BeginDestroy

Plugins/Experimental/Mover/Source/Mover/Public/MotionWarpingMoverAdapter.h, строка 19 · prototype

```
UE_API void UMotionWarpingMoverAdapter::BeginDestroy()
```

[Разбор связанной реализации](symbols-0272.md#sym-271480)

<a id="sym-272729"></a>

## UMotionWarpingMoverAdapter::SetMoverComp

Plugins/Experimental/Mover/Source/Mover/Public/MotionWarpingMoverAdapter.h, строка 21 · prototype

```
UE_API void UMotionWarpingMoverAdapter::SetMoverComp(UMoverComponent * InMoverComp)
```

[Разбор связанной реализации](symbols-0272.md#sym-271481)

<a id="sym-272730"></a>

## UMotionWarpingMoverAdapter::GetActor

Plugins/Experimental/Mover/Source/Mover/Public/MotionWarpingMoverAdapter.h, строка 23 · prototype

```
UE_API AActor * UMotionWarpingMoverAdapter::GetActor() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271482)

<a id="sym-272731"></a>

## UMotionWarpingMoverAdapter::GetMesh

Plugins/Experimental/Mover/Source/Mover/Public/MotionWarpingMoverAdapter.h, строка 24 · prototype

```
UE_API USkeletalMeshComponent * UMotionWarpingMoverAdapter::GetMesh() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271483)

<a id="sym-272732"></a>

## UMotionWarpingMoverAdapter::GetVisualRootLocation

Plugins/Experimental/Mover/Source/Mover/Public/MotionWarpingMoverAdapter.h, строка 25 · prototype

```
UE_API FVector UMotionWarpingMoverAdapter::GetVisualRootLocation() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271484)

<a id="sym-272733"></a>

## UMotionWarpingMoverAdapter::GetBaseVisualTranslationOffset

Plugins/Experimental/Mover/Source/Mover/Public/MotionWarpingMoverAdapter.h, строка 26 · prototype

```
UE_API FVector UMotionWarpingMoverAdapter::GetBaseVisualTranslationOffset() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271485)

<a id="sym-272734"></a>

## UMotionWarpingMoverAdapter::GetBaseVisualRotationOffset

Plugins/Experimental/Mover/Source/Mover/Public/MotionWarpingMoverAdapter.h, строка 27 · prototype

```
UE_API FQuat UMotionWarpingMoverAdapter::GetBaseVisualRotationOffset() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271486)

<a id="sym-272735"></a>

## UMotionWarpingMoverAdapter::WarpLocalRootMotionOnMoverComp

Plugins/Experimental/Mover/Source/Mover/Public/MotionWarpingMoverAdapter.h, строка 31 · prototype

```
FTransform UMotionWarpingMoverAdapter::WarpLocalRootMotionOnMoverComp(const FTransform & LocalRootMotionTransform,float DeltaSeconds,const FMotionWarpingUpdateContext * OptionalWarpingContext)
```

[Разбор связанной реализации](symbols-0272.md#sym-271487)

Комментарий исходника

```
This is called when our Mover actor wants to warp local motion, and passes the responsibility onto the warping component
```

<a id="sym-272736"></a>

## UAirMovementUtils::ComputeControlledFreeMove

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/AirMovementUtils.h, строка 75 · prototype

```
UE_API FProposedMove UAirMovementUtils::ComputeControlledFreeMove(const FFreeMoveParams & InParams)
```

[Разбор связанной реализации](symbols-0272.md#sym-271488)

Комментарий исходника

```
Generate a new movement based on move/orientation intents and the prior state, unconstrained like when flying
```

<a id="sym-272737"></a>

## UAirMovementUtils::IsValidLandingSpot

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/AirMovementUtils.h, строка 79 · prototype

```
UE_API bool UAirMovementUtils::IsValidLandingSpot(const FMovingComponentSet & MovingComps,const FVector & Location,const FHitResult & Hit,const FFloorCheckSettings & FloorCheckSettings,FFloorCheckResult & OutFloorResult)
```

[Разбор связанной реализации](symbols-0272.md#sym-271489)

Комментарий исходника

```
Checks if a hit result represents a walkable location that an actor can land on
```

<a id="sym-272738"></a>

## UAirMovementUtils::IsValidLandingSpot

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/AirMovementUtils.h, строка 82 · prototype

```
UE_API bool UAirMovementUtils::IsValidLandingSpot(const FMovingComponentSet & MovingComps,const FVector & Location,const FHitResult & Hit,float FloorSweepDistance,float MaxWalkSlopeCosine,bool bUseFlatBaseForFloorChecks,FFloorCheckResult & OutFloorResult,float PerchRadiusThreshold=0.f)
```

[Разбор связанной реализации](symbols-0272.md#sym-271490)

<a id="sym-272739"></a>

## UAirMovementUtils::TryMoveToFallAlongSurface

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/AirMovementUtils.h, строка 86 · prototype

```
UE_API float UAirMovementUtils::TryMoveToFallAlongSurface(const FMovingComponentSet & MovingComps,const FVector & Delta,float PctOfDeltaToMove,const FQuat Rotation,const FVector & Normal,FHitResult & Hit,bool bHandleImpact,const FFloorCheckSettings & FloorCheckSettings,FFloorCheckResult & OutFloorResult,FMovementRecord & MoveRecord)
```

[Разбор связанной реализации](symbols-0272.md#sym-271491)

Комментарий исходника

```
Attempts to move a component along a surface, while checking for landing on a walkable surface. Intended for use while falling. Returns the percent of time applied, with 0.0 meaning no movement occurred.
```

<a id="sym-272740"></a>

## UAirMovementUtils::TryMoveToFallAlongSurface

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/AirMovementUtils.h, строка 89 · prototype

```
UE_API float UAirMovementUtils::TryMoveToFallAlongSurface(const FMovingComponentSet & MovingComps,const FVector & Delta,float PctOfDeltaToMove,const FQuat Rotation,const FVector & Normal,FHitResult & Hit,bool bHandleImpact,float FloorSweepDistance,float MaxWalkSlopeCosine,bool bUseFlatBaseForFloorChecks,FFloorCheckResult & OutFloorResult,FMovementRecord & MoveRecord,float PerchRadiusThreshold=0.f)
```

[Разбор связанной реализации](symbols-0272.md#sym-271492)

<a id="sym-272741"></a>

## UAirMovementUtils::TestFallingMoveAlongHitSurface

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/AirMovementUtils.h, строка 101 · prototype

```
UE_API float UAirMovementUtils::TestFallingMoveAlongHitSurface(const FMovingComponentSet & MovingComps,const FVector & OriginalMoveDelta,const FVector & LocationAtHit,const FQuat & TargetRotation,bool bHandleImpact,const FFloorCheckSettings & FloorCheckSettings,FHitResult & InOutHit,FFloorCheckResult & OutFloorResult,FMovementRecord & InOutMoveRecord)
```

[Разбор связанной реализации](symbols-0272.md#sym-271493)

Комментарий исходника

```
Tests potential movement of a component falling/sliding along a surface, while checking for landing on a walkable surface. Intended for use while falling. 
Modifies InOutHit with final movement hit data
Sets OutFloorResult with any found walkable surface info
Appends to InOutMoveRecord with any movement substeps
Returns the percent of time applied, with 0.0 meaning no movement would occur.
```

<a id="sym-272742"></a>

## UAirMovementUtils::TestFallingMoveAlongHitSurface

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/AirMovementUtils.h, строка 104 · prototype

```
UE_API float UAirMovementUtils::TestFallingMoveAlongHitSurface(const FMovingComponentSet & MovingComps,const FVector & OriginalMoveDelta,const FVector & LocationAtHit,const FQuat & TargetRotation,bool bHandleImpact,float FloorSweepDistance,float MaxWalkSlopeCosine,bool bUseFlatBaseForFloorChecks,FHitResult & InOutHit,FFloorCheckResult & OutFloorResult,FMovementRecord & InOutMoveRecord,float PerchRadiusThreshold=0.f)
```

[Разбор связанной реализации](symbols-0272.md#sym-271494)

<a id="sym-272743"></a>

## UAsyncMovementUtils::TestDepenetratingMove

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/AsyncMovementUtils.h, строка 35 · prototype

```
UE_API bool UAsyncMovementUtils::TestDepenetratingMove(const FMovingComponentSet & MovingComps,const FVector & StartLocation,const FVector & TargetLocation,const FQuat & StartRotation,const FQuat & TargetRotation,bool bShouldSweep,FHitResult & OutHit,FMovementRecord & InOutMoveRecord)
```

[Разбор связанной реализации](symbols-0272.md#sym-271495)

Комментарий исходника

```
Tests potential movement of a component without actually moving it, taking penetration resolution issues into account first.  
Returns true if any movement was possible
Modifies OutHit with final movement hit data
Appends to InOutMoveRecord with any movement substeps
```

<a id="sym-272744"></a>

## UAsyncMovementUtils::TestDepenetratingMove

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/AsyncMovementUtils.h, строка 42 · prototype

```
UE_API bool UAsyncMovementUtils::TestDepenetratingMove(const FMovingComponentSet & MovingComps,const FVector & StartLocation,const FVector & TargetLocation,const FQuat & StartRotation,const FQuat & TargetRotation,bool bShouldSweep,FMoverCollisionParams & CollisionParams,FHitResult & OutHit,FMovementRecord & InOutMoveRecord)
```

[Разбор связанной реализации](symbols-0272.md#sym-271496)

Комментарий исходника

```
Tests potential movement of a component without actually moving it, taking penetration resolution issues into account first.  Relies on CollisionParams to describe the query.
Returns true if any movement was possible
Modifies OutHit with final movement hit data
Appends to InOutMoveRecord with any movement substeps
```

<a id="sym-272745"></a>

## UAsyncMovementUtils::TestSlidingMoveAlongHitSurface

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/AsyncMovementUtils.h, строка 50 · prototype

```
UE_API float UAsyncMovementUtils::TestSlidingMoveAlongHitSurface(const FMovingComponentSet & MovingComps,const FVector & OriginalMoveDelta,const FVector & LocationAtHit,const FQuat & TargetRotation,FHitResult & InOutHit,FMovementRecord & InOutMoveRecord)
```

[Разбор связанной реализации](symbols-0272.md#sym-271497)

Комментарий исходника

```
Tests potential movement of a component sliding along a surface, without actually moving it. 
Returns the percent of time applied, with 0.0 meaning no movement would occur. 
Modifies InOutHit with final movement hit data
Appends to InOutMoveRecord with any movement substeps
```

<a id="sym-272746"></a>

## UAsyncMovementUtils::TestSlidingMoveAlongHitSurface

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/AsyncMovementUtils.h, строка 58 · prototype

```
UE_API float UAsyncMovementUtils::TestSlidingMoveAlongHitSurface(const FMovingComponentSet & MovingComps,const FVector & OriginalMoveDelta,const FVector & LocationAtHit,const FQuat & TargetRotation,FMoverCollisionParams & CollisionParams,FHitResult & InOutHit,FMovementRecord & InOutMoveRecord)
```

[Разбор связанной реализации](symbols-0272.md#sym-271498)

Комментарий исходника

```
Tests potential movement of a component sliding along a surface, without actually moving it. Relies on CollisionParams to describe the query.
Returns the percent of time applied, with 0.0 meaning no movement would occur. 
Modifies InOutHit with final movement hit data
Appends to InOutMoveRecord with any movement substeps
```

<a id="sym-272747"></a>

## UAsyncMovementUtils::FindMoveToResolveInitialPenetration_Internal

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/AsyncMovementUtils.h, строка 64 · prototype

```
UE_API bool UAsyncMovementUtils::FindMoveToResolveInitialPenetration_Internal(const FMovingComponentSet & MovingComps,const FVector & StartLocation,const FQuat & StartRotation,const FHitResult & PenetratingHit,FMoverCollisionParams & CollisionParams,FVector & OutAdjustmentDelta)
```

[Разбор связанной реализации](symbols-0272.md#sym-271499)

Комментарий исходника

```
Attempts to find a move that would resolve an initially penetrating blockage.
Returns true if an adjustment was found. The adjustment will be in OutAdjustmentDelta.
```

<a id="sym-272748"></a>

## UAsyncMovementUtils::TestMoveComponent_Internal

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/AsyncMovementUtils.h, строка 71 · prototype

```
UE_API bool UAsyncMovementUtils::TestMoveComponent_Internal(const FMovingComponentSet & MovingComps,const FVector & StartLocation,const FVector & TargetLocation,const FQuat & StartRotation,const FQuat & TargetRotation,bool bShouldSweep,FMoverCollisionParams & CollisionParams,FHitResult & OutHit)
```

[Разбор связанной реализации](symbols-0272.md#sym-271502)

Комментарий исходника

```
Tests a move of a component without actually moving it. 
Returns true if any motion could occur. Detailed blocking hit results are written to OutHit.  
If not sweeping, full movement will always be allowed even if new blocking overlaps would occur.
```

<a id="sym-272749"></a>

## FRelativeBaseInfo::Clear

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/BasedMovementUtils.h, строка 49 · prototype

```
UE_API void FRelativeBaseInfo::Clear()
```

[Разбор связанной реализации](symbols-0272.md#sym-271503)

<a id="sym-272750"></a>

## FRelativeBaseInfo::HasRelativeInfo

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/BasedMovementUtils.h, строка 51 · prototype

```
UE_API bool FRelativeBaseInfo::HasRelativeInfo() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271504)

<a id="sym-272751"></a>

## FRelativeBaseInfo::UsesSameBase

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/BasedMovementUtils.h, строка 52 · prototype

```
UE_API bool FRelativeBaseInfo::UsesSameBase(const FRelativeBaseInfo & Other) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271505)

<a id="sym-272752"></a>

## FRelativeBaseInfo::UsesSameBase

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/BasedMovementUtils.h, строка 53 · prototype

```
UE_API bool FRelativeBaseInfo::UsesSameBase(const UPrimitiveComponent * OtherComp,FName OtherBoneName=NAME_None) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271506)

<a id="sym-272753"></a>

## FRelativeBaseInfo::SetFromFloorResult

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/BasedMovementUtils.h, строка 55 · prototype

```
UE_API void FRelativeBaseInfo::SetFromFloorResult(const FFloorCheckResult & FloorTestResult,const FVector ObjectWorldLocation,const FVector UpDir)
```

[Разбор связанной реализации](symbols-0272.md#sym-271507)

<a id="sym-272754"></a>

## FRelativeBaseInfo::UpdateToLatestBaseTransform

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/BasedMovementUtils.h, строка 57 · prototype

```
UE_API void FRelativeBaseInfo::UpdateToLatestBaseTransform()
```

[Разбор связанной реализации](symbols-0272.md#sym-271508)

<a id="sym-272755"></a>

## FRelativeBaseInfo::ToString

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/BasedMovementUtils.h, строка 59 · prototype

```
UE_API FString FRelativeBaseInfo::ToString() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271509)

<a id="sym-272756"></a>

## UBasedMovementUtils::IsADynamicBase

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/BasedMovementUtils.h, строка 74 · prototype

```
UE_API bool UBasedMovementUtils::IsADynamicBase(const UPrimitiveComponent * MovementBase)
```

[Разбор связанной реализации](symbols-0272.md#sym-271510)

Комментарий исходника

```
Determine whether MovementBase can possibly move.
```

<a id="sym-272757"></a>

## UBasedMovementUtils::IsBaseSimulatingPhysics

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/BasedMovementUtils.h, строка 78 · prototype

```
UE_API bool UBasedMovementUtils::IsBaseSimulatingPhysics(const UPrimitiveComponent * MovementBase)
```

[Разбор связанной реализации](symbols-0272.md#sym-271511)

Комментарий исходника

```
Determine whether MovementBase's movement is performed via physics.
```

<a id="sym-272758"></a>

## UBasedMovementUtils::GetMovementBaseTransform

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/BasedMovementUtils.h, строка 82 · prototype

```
UE_API bool UBasedMovementUtils::GetMovementBaseTransform(const UPrimitiveComponent * MovementBase,const FName BoneName,FVector & OutLocation,FQuat & OutQuat)
```

[Разбор связанной реализации](symbols-0272.md#sym-271512)

Комментарий исходника

```
Get the transform (local-to-world) for the given MovementBase, optionally at the location of a bone. Returns false if MovementBase is nullptr, or if BoneName is not a valid bone.
```

<a id="sym-272759"></a>

## UBasedMovementUtils::GetMovementBaseVelocity

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/BasedMovementUtils.h, строка 86 · prototype

```
UE_API bool UBasedMovementUtils::GetMovementBaseVelocity(const UPrimitiveComponent * MovementBase,FVector & OutWorldVelocity)
```

[Разбор связанной реализации](symbols-0272.md#sym-271513)

Комментарий исходника

```
Get the velocity (world space) for the given MovementBase. Returns false and sets OutWorldVelocity to zero if MovementBase/Bone isn't valid.
```

<a id="sym-272760"></a>

## UBasedMovementUtils::GetMovementBaseVelocityAtPoint

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/BasedMovementUtils.h, строка 90 · prototype

```
UE_API bool UBasedMovementUtils::GetMovementBaseVelocityAtPoint(const UPrimitiveComponent * MovementBase,const FVector & WorldPoint,FVector & OutWorldVelocity)
```

[Разбор связанной реализации](symbols-0272.md#sym-271514)

Комментарий исходника

```
Get the velocity (world space) for the given MovementBase at a given point, taking its translation and angular velocity into account. Returns false and sets OutWorldVelocity to zero if MovementBase/Bone isn't valid.
```

<a id="sym-272761"></a>

## UBasedMovementUtils::TransformBasedLocationToWorld

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/BasedMovementUtils.h, строка 94 · prototype

```
UE_API bool UBasedMovementUtils::TransformBasedLocationToWorld(const UPrimitiveComponent * MovementBase,const FName BoneName,FVector LocalLocation,FVector & OutLocationWorldSpace)
```

[Разбор связанной реализации](symbols-0272.md#sym-271515)

Комментарий исходника

```
Convert a local location to a world location for a given MovementBase. Returns false if MovementBase is nullptr, or if BoneName is not a valid bone. Scaling is ignored.
```

<a id="sym-272762"></a>

## UBasedMovementUtils::TransformWorldLocationToBased

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/BasedMovementUtils.h, строка 98 · prototype

```
UE_API bool UBasedMovementUtils::TransformWorldLocationToBased(const UPrimitiveComponent * MovementBase,const FName BoneName,FVector WorldSpaceLocation,FVector & OutLocalLocation)
```

[Разбор связанной реализации](symbols-0272.md#sym-271516)

Комментарий исходника

```
Convert a world location to a local location for a given MovementBase, optionally at the location of a bone. Returns false if MovementBase is nullptr, or if BoneName is not a valid bone. Scaling is ignored.
```

<a id="sym-272763"></a>

## UBasedMovementUtils::TransformBasedDirectionToWorld

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/BasedMovementUtils.h, строка 102 · prototype

```
UE_API bool UBasedMovementUtils::TransformBasedDirectionToWorld(const UPrimitiveComponent * MovementBase,const FName BoneName,FVector LocalDirection,FVector & OutDirectionWorldSpace)
```

[Разбор связанной реализации](symbols-0272.md#sym-271517)

Комментарий исходника

```
Convert a local direction to a world direction for a given MovementBase. Returns false if MovementBase is nullptr, or if BoneName is not a valid bone. Scaling is ignored.
```

<a id="sym-272764"></a>

## UBasedMovementUtils::TransformWorldDirectionToBased

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/BasedMovementUtils.h, строка 106 · prototype

```
UE_API bool UBasedMovementUtils::TransformWorldDirectionToBased(const UPrimitiveComponent * MovementBase,const FName BoneName,FVector WorldSpaceDirection,FVector & OutLocalDirection)
```

[Разбор связанной реализации](symbols-0272.md#sym-271518)

Комментарий исходника

```
Convert a world direction to a local direction for a given MovementBase, optionally relative to the orientation of a bone. Returns false if MovementBase is nullptr, or if BoneName is not a valid bone. Scaling is ignored.
```

<a id="sym-272765"></a>

## UBasedMovementUtils::TransformBasedRotatorToWorld

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/BasedMovementUtils.h, строка 110 · prototype

```
UE_API bool UBasedMovementUtils::TransformBasedRotatorToWorld(const UPrimitiveComponent * MovementBase,const FName BoneName,FRotator LocalRotator,FRotator & OutWorldSpaceRotator)
```

[Разбор связанной реализации](symbols-0272.md#sym-271519)

Комментарий исходника

```
Convert a local rotator to world space for a given MovementBase. Returns false if MovementBase is nullptr, or if BoneName is not a valid bone. Scaling is ignored.
```

<a id="sym-272766"></a>

## UBasedMovementUtils::TransformWorldRotatorToBased

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/BasedMovementUtils.h, строка 114 · prototype

```
UE_API bool UBasedMovementUtils::TransformWorldRotatorToBased(const UPrimitiveComponent * MovementBase,const FName BoneName,FRotator WorldSpaceRotator,FRotator & OutLocalRotator)
```

[Разбор связанной реализации](symbols-0272.md#sym-271520)

Комментарий исходника

```
Convert a world space rotator to a local rotator for a given MovementBase, optionally relative to the orientation of a bone. Returns false if MovementBase is nullptr, or if BoneName is not a valid bone. Scaling is ignored.
```

<a id="sym-272767"></a>

## UBasedMovementUtils::TransformLocationToWorld

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/BasedMovementUtils.h, строка 118 · prototype

```
UE_API void UBasedMovementUtils::TransformLocationToWorld(FVector BasePos,FQuat BaseQuat,FVector LocalLocation,FVector & OutLocationWorldSpace)
```

[Разбор связанной реализации](symbols-0272.md#sym-271521)

Комментарий исходника

```
Convert a local location to a world location for a given MovementBase. Returns false if MovementBase is nullptr, or if BoneName is not a valid bone. Scaling is ignored.
```

<a id="sym-272768"></a>

## UBasedMovementUtils::TransformLocationToLocal

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/BasedMovementUtils.h, строка 122 · prototype

```
UE_API void UBasedMovementUtils::TransformLocationToLocal(FVector BasePos,FQuat BaseQuat,FVector WorldSpaceLocation,FVector & OutLocalLocation)
```

[Разбор связанной реализации](symbols-0272.md#sym-271522)

Комментарий исходника

```
Convert a world location to a local location for a given MovementBase, optionally at the location of a bone. Returns false if MovementBase is nullptr, or if BoneName is not a valid bone. Scaling is ignored.
```

<a id="sym-272769"></a>

## UBasedMovementUtils::TransformDirectionToWorld

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/BasedMovementUtils.h, строка 126 · prototype

```
UE_API void UBasedMovementUtils::TransformDirectionToWorld(FQuat BaseQuat,FVector LocalDirection,FVector & OutDirectionWorldSpace)
```

[Разбор связанной реализации](symbols-0272.md#sym-271523)

Комментарий исходника

```
Convert a local direction to a world direction for a given MovementBase. Returns false if MovementBase is nullptr, or if BoneName is not a valid bone. Scaling is ignored.
```

<a id="sym-272770"></a>

## UBasedMovementUtils::TransformDirectionToLocal

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/BasedMovementUtils.h, строка 130 · prototype

```
UE_API void UBasedMovementUtils::TransformDirectionToLocal(FQuat BaseQuat,FVector WorldSpaceDirection,FVector & OutLocalDirection)
```

[Разбор связанной реализации](symbols-0272.md#sym-271524)

Комментарий исходника

```
Convert a world direction to a local direction for a given MovementBase, optionally relative to the orientation of a bone. Returns false if MovementBase is nullptr, or if BoneName is not a valid bone. Scaling is ignored.
```

<a id="sym-272771"></a>

## UBasedMovementUtils::TransformRotatorToWorld

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/BasedMovementUtils.h, строка 134 · prototype

```
UE_API void UBasedMovementUtils::TransformRotatorToWorld(FQuat BaseQuat,FRotator LocalRotator,FRotator & OutWorldSpaceRotator)
```

[Разбор связанной реализации](symbols-0272.md#sym-271525)

Комментарий исходника

```
Convert a local rotator to world space for a given MovementBase. Returns false if MovementBase is nullptr, or if BoneName is not a valid bone. Scaling is ignored.
```

<a id="sym-272772"></a>

## UBasedMovementUtils::TransformRotatorToLocal

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/BasedMovementUtils.h, строка 138 · prototype

```
UE_API void UBasedMovementUtils::TransformRotatorToLocal(FQuat BaseQuat,FRotator WorldSpaceRotator,FRotator & OutLocalRotator)
```

[Разбор связанной реализации](symbols-0272.md#sym-271526)

Комментарий исходника

```
Convert a world space rotator to a local rotator for a given MovementBase, optionally relative to the orientation of a bone. Returns false if MovementBase is nullptr, or if BoneName is not a valid bone. Scaling is ignored.
```

<a id="sym-272773"></a>

## UBasedMovementUtils::ApplyMovementBaseChange

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/BasedMovementUtils.h, строка 141 · prototype

```
UE_API FRelativeBaseInfo UBasedMovementUtils::ApplyMovementBaseChange(UMoverComponent * TargetMoverComp,const FRelativeBaseInfo & RelativeBaseInfo,bool bIgnoreBaseRotation)
```

[Разбор связанной реализации](symbols-0272.md#sym-271527)

Комментарий исходника

```
Apply a sweeping movement to attempt to follow a movement base that we're moving relative to. This is typically called during movement simulation.
```

<a id="sym-272774"></a>

## UBasedMovementUtils::AddTickDependency

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/BasedMovementUtils.h, строка 144 · prototype

```
UE_API void UBasedMovementUtils::AddTickDependency(FTickFunction & BasedObjectTick,UPrimitiveComponent * NewBase)
```

[Разбор связанной реализации](symbols-0272.md#sym-271528)

Комментарий исходника

```
Makes it so BasedObjectTick ticks after NewBase's actor ticking
```

<a id="sym-272775"></a>

## UBasedMovementUtils::RemoveTickDependency

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/BasedMovementUtils.h, строка 147 · prototype

```
UE_API void UBasedMovementUtils::RemoveTickDependency(FTickFunction & BasedObjectTick,UPrimitiveComponent * OldBase)
```

[Разбор связанной реализации](symbols-0272.md#sym-271529)

Комментарий исходника

```
Removes ticking dependency of BasedObjectTick on OldBase
```

<a id="sym-272776"></a>

## UBasedMovementUtils::UpdateSimpleBasedMovement

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/BasedMovementUtils.h, строка 150 · prototype

```
UE_API void UBasedMovementUtils::UpdateSimpleBasedMovement(UMoverComponent * TargetMoverComp)
```

[Разбор связанной реализации](symbols-0272.md#sym-271530)

Комментарий исходника

```
Attempts to move the actor to keep up with its base's movement using a simple sweep. This function is not intended to be called during a Mover actor's simulation tick.
```

<a id="sym-272777"></a>

## FMoverDynamicBasedMovementTickFunction::ExecuteTick

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/BasedMovementUtils.h, строка 175 · prototype

```
void FMoverDynamicBasedMovementTickFunction::ExecuteTick(float DeltaTime,enum ELevelTick TickType,ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

[Разбор связанной реализации](symbols-0272.md#sym-271531)

Комментарий исходника

```
Abstract function actually execute the tick.
@param DeltaTime - frame time to advance, in seconds
@param TickType - kind of tick for this frame
@param CurrentThread - thread we are executing on, useful to pass along as new tasks are created
@param MyCompletionGraphEvent - completion event for this task. Useful for holding the completion of this task until certain child tasks are complete.
```

<a id="sym-272778"></a>

## FMoverDynamicBasedMovementTickFunction::DiagnosticMessage

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/BasedMovementUtils.h, строка 177 · prototype

```
FString FMoverDynamicBasedMovementTickFunction::DiagnosticMessage()
```

[Разбор связанной реализации](symbols-0272.md#sym-271533)

Комментарий исходника

```
Abstract function to describe this tick. Used to print messages about illegal cycles in the dependency graph *
```

<a id="sym-272779"></a>

## FMoverDynamicBasedMovementTickFunction::DiagnosticContext

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/BasedMovementUtils.h, строка 179 · prototype

```
FName FMoverDynamicBasedMovementTickFunction::DiagnosticContext(bool bDetailed)
```

[Разбор связанной реализации](symbols-0272.md#sym-271534)

Комментарий исходника

```
Function used to describe this tick for active tick reporting. *
```

<a id="sym-272780"></a>

## UPlanarConstraintUtils::SetPlanarConstraintEnabled

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/ConstrainedMoveUtils.h, строка 49 · prototype

```
UE_API void UPlanarConstraintUtils::SetPlanarConstraintEnabled(FPlanarConstraint & Constraint,bool bEnabled)
```

[Разбор связанной реализации](symbols-0272.md#sym-271535)

Комментарий исходника

```
Sets whether or not the constraint is enabled
```

<a id="sym-272781"></a>

## UPlanarConstraintUtils::SetPlanarConstraintNormal

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/ConstrainedMoveUtils.h, строка 57 · prototype

```
UE_API void UPlanarConstraintUtils::SetPlanarConstraintNormal(FPlanarConstraint & Constraint,FVector PlaneNormal)
```

[Разбор связанной реализации](symbols-0272.md#sym-271536)

Комментарий исходника

```
Sets the normal of the plane that constrains movement, enforced if the plane constraint is enabled.

@param PlaneNormal	The normal of the plane. If non-zero in length, it will be normalized.
```

<a id="sym-272782"></a>

## UPlanarConstraintUtils::SetPlaneConstraintOrigin

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/ConstrainedMoveUtils.h, строка 61 · prototype

```
UE_API void UPlanarConstraintUtils::SetPlaneConstraintOrigin(FPlanarConstraint & Constraint,FVector PlaneOrigin)
```

[Разбор связанной реализации](symbols-0272.md#sym-271537)

Комментарий исходника

```
Sets the origin of the plane that constrains movement, enforced if the plane constraint is enabled.
```

<a id="sym-272783"></a>

## UPlanarConstraintUtils::ConstrainDirectionToPlane

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/ConstrainedMoveUtils.h, строка 67 · prototype

```
UE_API FVector UPlanarConstraintUtils::ConstrainDirectionToPlane(const FPlanarConstraint & Constraint,FVector Direction,bool bMaintainMagnitude=false)
```

[Разбор связанной реализации](symbols-0272.md#sym-271538)

Комментарий исходника

```
Constrains a direction to be on the plane, if enabled
```

<a id="sym-272784"></a>

## UPlanarConstraintUtils::ConstrainLocationToPlane

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/ConstrainedMoveUtils.h, строка 71 · prototype

```
UE_API FVector UPlanarConstraintUtils::ConstrainLocationToPlane(const FPlanarConstraint & Constraint,FVector Location)
```

[Разбор связанной реализации](symbols-0272.md#sym-271539)

Комментарий исходника

```
Constrains a location to be on the plane, if enabled
```

<a id="sym-272785"></a>

## UPlanarConstraintUtils::ConstrainNormalToPlane

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/ConstrainedMoveUtils.h, строка 75 · prototype

```
UE_API FVector UPlanarConstraintUtils::ConstrainNormalToPlane(const FPlanarConstraint & Constraint,FVector Normal)
```

[Разбор связанной реализации](symbols-0272.md#sym-271540)

Комментарий исходника

```
Constrains a normal to be on the plane, if enabled. Result will be re-normalized.
```

<a id="sym-272786"></a>

## FFloorCheckResult::FFloorCheckResult

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/FloorQueryUtils.h, строка 79 · function

```
FFloorCheckResult::FFloorCheckResult()
```

AST · строки 79–87

```
80 Инициализирует — : bBlockingHit(false) , bWalkableFloor(false) , bLineTrace(false) , LineDist(0.f) , FloorDist(0.f) , HitResult(1.f)
86 Пустое тело функции.
```

<a id="sym-272787"></a>

## FFloorCheckResult::IsWalkableFloor

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/FloorQueryUtils.h, строка 90 · function

```
bool FFloorCheckResult::IsWalkableFloor() const
```

AST · строки 90–93

```
92 Возвращает bBlockingHit && bWalkableFloor
```

<a id="sym-272788"></a>

## FFloorCheckResult::Clear

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/FloorQueryUtils.h, строка 95 · function

```
void FFloorCheckResult::Clear()
```

AST · строки 95–103

```
97 Записывает в bBlockingHit значение false
98 Записывает в bWalkableFloor значение false
99 Записывает в FloorDist значение 0.f
100 Записывает в bLineTrace значение false
101 Записывает в LineDist значение 0.f
102 Вызывает HitResult.Reset(1.f, false)
```

<a id="sym-272789"></a>

## FFloorCheckResult::GetDistanceToFloor

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/FloorQueryUtils.h, строка 106 · function

```
float FFloorCheckResult::GetDistanceToFloor() const
```

AST · строки 106–109

```
108 Возвращает FloorDist
```

<a id="sym-272790"></a>

## FFloorCheckResult::SetFromSweep

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/FloorQueryUtils.h, строка 112 · prototype

```
UE_API void FFloorCheckResult::SetFromSweep(const FHitResult & InHit,const float InSweepFloorDist,const bool bIsWalkableFloor)
```

[Разбор связанной реализации](symbols-0272.md#sym-271549)

Комментарий исходника

```
Sets the passed in hit result with data from the floor Sweep
```

<a id="sym-272791"></a>

## FFloorCheckResult::SetFromLineTrace

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/FloorQueryUtils.h, строка 114 · prototype

```
UE_API void FFloorCheckResult::SetFromLineTrace(const FHitResult & InHit,const float InSweepFloorDist,const float InLineDist,const bool bIsWalkableFloor)
```

[Разбор связанной реализации](symbols-0272.md#sym-271550)

Комментарий исходника

```
Sets the passed in hit result with data from the line trace
```

<a id="sym-272792"></a>

## FOptionalFloorCheckResult::FOptionalFloorCheckResult

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/FloorQueryUtils.h, строка 123 · function

```
FOptionalFloorCheckResult::FOptionalFloorCheckResult()
```

Выполняет присваивание bHasFloorResult из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 123–126

```
125 Записывает в bHasFloorResult значение false
```

<a id="sym-272793"></a>

## UFloorQueryUtils::FindFloor

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/FloorQueryUtils.h, строка 138 · prototype

```
UE_API void UFloorQueryUtils::FindFloor(const FMovingComponentSet & MovingComps,const FFloorCheckSettings & FloorCheckSettings,const FVector & Location,FFloorCheckResult & OutFloorResult)
```

[Разбор связанной реализации](symbols-0272.md#sym-271541)

<a id="sym-272794"></a>

## UFloorQueryUtils::FindFloor

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/FloorQueryUtils.h, строка 141 · prototype

```
UE_API void UFloorQueryUtils::FindFloor(const FMovingComponentSet & MovingComps,float FloorSweepDistance,float MaxWalkSlopeCosine,bool bUseFlatBaseForFloorChecks,const FVector & Location,FFloorCheckResult & OutFloorResult,float PerchRadiusThreshold=0.f)
```

[Разбор связанной реализации](symbols-0272.md#sym-271542)

<a id="sym-272795"></a>

## UFloorQueryUtils::ComputeFloorDist

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/FloorQueryUtils.h, строка 143 · prototype

```
UE_API void UFloorQueryUtils::ComputeFloorDist(const FMovingComponentSet & MovingComps,const FFloorCheckSettings & FloorCheckSettings,float LineTraceDistance,const FVector & Location,FFloorCheckResult & OutFloorResult)
```

[Разбор связанной реализации](symbols-0272.md#sym-271543)

<a id="sym-272796"></a>

## UFloorQueryUtils::ComputeFloorDist

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/FloorQueryUtils.h, строка 146 · prototype

```
UE_API void UFloorQueryUtils::ComputeFloorDist(const FMovingComponentSet & MovingComps,float LineTraceDistance,float FloorSweepDistance,float MaxWalkSlopeCosine,const FVector & Location,bool bUseFlatBaseForFloorChecks,FFloorCheckResult & OutFloorResult,float PerchRadiusThreshold=0.f)
```

[Разбор связанной реализации](symbols-0272.md#sym-271544)

<a id="sym-272797"></a>

## UFloorQueryUtils::FloorSweepTest

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/FloorQueryUtils.h, строка 148 · prototype

```
UE_API bool UFloorQueryUtils::FloorSweepTest(const FMovingComponentSet & MovingComps,FHitResult & OutHit,const FVector & Start,const FVector & End,ECollisionChannel TraceChannel,const FCollisionShape & CollisionShape,const struct FCollisionQueryParams & Params,const struct FCollisionResponseParams & ResponseParam,bool bUseFlatBaseForFloorChecks,float PerchRadiusThreshold=0.f)
```

[Разбор связанной реализации](symbols-0272.md#sym-271545)

<a id="sym-272798"></a>

## UFloorQueryUtils::IsHitSurfaceWalkable

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/FloorQueryUtils.h, строка 151 · prototype

```
UE_API bool UFloorQueryUtils::IsHitSurfaceWalkable(const FHitResult & Hit,const FVector & UpDirection,float MaxWalkSlopeCosine)
```

[Разбор связанной реализации](symbols-0272.md#sym-271546)

<a id="sym-272799"></a>

## UFloorQueryUtils::IsWithinEdgeTolerance

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/FloorQueryUtils.h, строка 157 · prototype

```
UE_API bool UFloorQueryUtils::IsWithinEdgeTolerance(const FVector & CapsuleLocation,const FVector & TestImpactPoint,float CapsuleRadius,const FVector & UpDirection)
```

[Разбор связанной реализации](symbols-0272.md#sym-271547)

Комментарий исходника

```
Return true if the 2D distance to the impact point is inside the edge tolerance (CapsuleRadius minus a small rejection threshold).
Useful for rejecting adjacent hits when finding a floor or landing spot.
```

<a id="sym-272800"></a>

## UFloorQueryUtils::TryFindFloor

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/FloorQueryUtils.h, строка 164 · prototype

```
UE_API void UFloorQueryUtils::TryFindFloor(UMoverComponent * MoverComp,bool & DidFindWalkableFloor,FFloorCheckResult & FloorResult)
```

Комментарий исходника

```
Try to find a floor underneath a Mover actor. Requires use of UCommonLegacyMovementSettings.
```

<a id="sym-272801"></a>

## UGroundMovementUtils::ComputeControlledGroundMove

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/GroundMovementUtils.h, строка 86 · prototype

```
UE_API FProposedMove UGroundMovementUtils::ComputeControlledGroundMove(const FGroundMoveParams & InParams)
```

[Разбор связанной реализации](symbols-0272.md#sym-271551)

Комментарий исходника

```
Generate a new movement based on move/orientation intents and the prior state, constrained to the ground movement plane. Also applies deceleration friction as necessary.
```

<a id="sym-272802"></a>

## UGroundMovementUtils::TryMoveToStepUp

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/GroundMovementUtils.h, строка 89 · prototype

```
UE_API float UGroundMovementUtils::TryMoveToStepUp(const FMovingComponentSet & MovingComps,const FVector & GravDir,float MaxStepHeight,const FFloorCheckSettings & FloorCheckSettings,const FVector & MoveDelta,const FHitResult & Hit,const FFloorCheckResult & CurrentFloor,bool bIsFalling,FOptionalFloorCheckResult * OutStepDownResult,FMovementRecord & MoveRecord)
```

[Разбор связанной реализации](symbols-0272.md#sym-271552)

Комментарий исходника

```
Move up steps or slope. Returns the percent of time applied, with 0.0 meaning no movement occurred and hit surface is invalid for step-up use.
```

<a id="sym-272803"></a>

## UGroundMovementUtils::TryMoveToStepUp

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/GroundMovementUtils.h, строка 92 · prototype

```
UE_API float UGroundMovementUtils::TryMoveToStepUp(const FMovingComponentSet & MovingComps,const FVector & GravDir,float MaxStepHeight,float MaxWalkSlopeCosine,bool bUseFlatBaseForFloorChecks,float FloorSweepDistance,const FVector & MoveDelta,const FHitResult & Hit,const FFloorCheckResult & CurrentFloor,bool bIsFalling,FOptionalFloorCheckResult * OutStepDownResult,FMovementRecord & MoveRecord,float PerchRadiusThreshold=0.f)
```

[Разбор связанной реализации](symbols-0272.md#sym-271553)

<a id="sym-272804"></a>

## UGroundMovementUtils::TryMoveToAdjustHeightAboveFloor

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/GroundMovementUtils.h, строка 95 · prototype

```
UE_API bool UGroundMovementUtils::TryMoveToAdjustHeightAboveFloor(const FMovingComponentSet & MovingComps,FFloorCheckResult & CurrentFloor,float MaxWalkSlopeCosine,FMovementRecord & MoveRecord)
```

[Разбор связанной реализации](symbols-0272.md#sym-271555)

Комментарий исходника

```
Moves vertically to stay within range of the walkable floor. Does nothing and returns false if floor is unwalkable or if already in range.
```

<a id="sym-272805"></a>

## UGroundMovementUtils::TryMoveToKeepMinHeightAboveFloor

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/GroundMovementUtils.h, строка 98 · prototype

```
UE_API bool UGroundMovementUtils::TryMoveToKeepMinHeightAboveFloor(const FMovingComponentSet & MovingComps,FFloorCheckResult & CurrentFloor,float MaxWalkSlopeCosine,FMovementRecord & MoveRecord)
```

[Разбор связанной реализации](symbols-0272.md#sym-271556)

Комментарий исходника

```
Moves vertically to maintain the minimum distance above the walkable floor. Does nothing and returns false if floor is unwalkable or if already far enough away.
```

<a id="sym-272806"></a>

## UGroundMovementUtils::TryWalkToSlideAlongSurface

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/GroundMovementUtils.h, строка 104 · prototype

```
UE_API float UGroundMovementUtils::TryWalkToSlideAlongSurface(const FMovingComponentSet & MovingComps,const FVector & Delta,float PctOfDeltaToMove,const FQuat Rotation,const FVector & Normal,FHitResult & Hit,bool bHandleImpact,FMovementRecord & MoveRecord,float MaxWalkSlopeCosine,float MaxStepHeight)
```

[Разбор связанной реализации](symbols-0272.md#sym-271557)

Комментарий исходника

```
Attempts to move a component along a surface in the walking mode. Returns the percent of time applied, with 0.0 meaning no movement occurred.
 Note: This modifies the normal and calls UMovementUtils::TryMoveToSlideAlongSurface
```

<a id="sym-272807"></a>

## UGroundMovementUtils::ComputeDeflectedMoveOntoRamp

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/GroundMovementUtils.h, строка 108 · prototype

```
UE_API FVector UGroundMovementUtils::ComputeDeflectedMoveOntoRamp(const FVector & OrigMoveDelta,const FVector & UpDirection,const FHitResult & RampHitResult,float MaxWalkSlopeCosine,const bool bHitFromLineTrace)
```

[Разбор связанной реализации](symbols-0272.md#sym-271558)

Комментарий исходника

```
Used to change a movement to be along a ramp's surface, typically to prevent slow movement when running up/down a ramp
```

<a id="sym-272808"></a>

## UGroundMovementUtils::CanStepUpOnHitSurface

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/GroundMovementUtils.h, строка 111 · prototype

```
UE_API bool UGroundMovementUtils::CanStepUpOnHitSurface(const FHitResult & Hit)
```

[Разбор связанной реализации](symbols-0272.md#sym-271559)

<a id="sym-272809"></a>

## UGroundMovementUtils::TestGroundedMoveAlongHitSurface

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/GroundMovementUtils.h, строка 122 · prototype

```
UE_API float UGroundMovementUtils::TestGroundedMoveAlongHitSurface(const FMovingComponentSet & MovingComps,const FVector & OriginalMoveDelta,const FVector & LocationAtHit,const FQuat & TargetRotation,bool bHandleImpact,float MaxStepHeight,float MaxWalkSlopeCosine,FHitResult & InOutHit,FMovementRecord & InOutMoveRecord)
```

[Разбор связанной реализации](symbols-0272.md#sym-271560)

Комментарий исходника

```
Tests a potential movement along a walkable surface. 
Modifies InOutHit with final movement hit data
Appends to InOutMoveRecord with any movement substeps
Returns the percent of time applied, with 0.0 meaning no movement would occur.
```

<a id="sym-272810"></a>

## UGroundMovementUtils::TestMoveToAdjustToFloor

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/GroundMovementUtils.h, строка 130 · prototype

```
UE_API FVector UGroundMovementUtils::TestMoveToAdjustToFloor(const FMovingComponentSet & MovingComps,const FVector & Location,const FQuat & Rotation,float MaxWalkSlopeCosine,FFloorCheckResult & InOutCurrentFloor,FMovementRecord & InOutMoveRecord)
```

[Разбор связанной реализации](symbols-0272.md#sym-271562)

Комментарий исходника

```
Tests potential movement of a component up/down to adjust to a walkable floor. Intended for use while performing ground movement. 
Modifies InOutCurrentFloor to account for adjustments, if any was made
Appends to InOutMoveRecord with any movement substeps
Returns new location, including any adjustment if it was made
```

<a id="sym-272811"></a>

## UGroundMovementUtils::TestMoveToKeepMinHeightAboveFloor

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/GroundMovementUtils.h, строка 138 · prototype

```
UE_API FVector UGroundMovementUtils::TestMoveToKeepMinHeightAboveFloor(const FMovingComponentSet & MovingComps,const FVector & Location,const FQuat & Rotation,float MaxWalkSlopeCosine,FFloorCheckResult & InOutCurrentFloor,FMovementRecord & InOutMoveRecord)
```

[Разбор связанной реализации](symbols-0272.md#sym-271563)

Комментарий исходника

```
Tests potential vertical movement of a component to float a bit above a walkable floor. Intended for use while moving along ground surfaces.
Modifies InOutCurrentFloor to account for adjustments, if any was made
Appends to InOutMoveRecord with any movement substeps
Returns new location, including any adjustment if it was made
```

<a id="sym-272812"></a>

## UGroundMovementUtils::TestMoveToStepOver

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/GroundMovementUtils.h, строка 146 · prototype

```
UE_API float UGroundMovementUtils::TestMoveToStepOver(const FMovingComponentSet & MovingComps,const FVector & GravDir,float MaxStepHeight,const FFloorCheckSettings & FloorCheckSettings,const FVector & MoveDelta,const FQuat & Rotation,const FHitResult & MoveHitResult,const FFloorCheckResult & CurrentFloor,bool bIsFalling,FOptionalFloorCheckResult * OutFloorTestResult,FVector & OutFinalLocation,FMovementRecord & InOutMoveRecord)
```

[Разбор связанной реализации](symbols-0272.md#sym-271564)

Комментарий исходника

```
Tests potential up-and-over movement of a component to overcome a blocking obstacle hit, such as moving up steps or slope.
Sets OutFloorTestResult with final floor info (optional)
Sets OutFinalLocation with final component location
Appends to InOutMoveRecord with any movement substeps
Returns the percent of time applied, with 0.0 meaning no movement would occur.
```

<a id="sym-272813"></a>

## UGroundMovementUtils::TestMoveToStepOver

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/GroundMovementUtils.h, строка 149 · prototype

```
UE_API float UGroundMovementUtils::TestMoveToStepOver(const FMovingComponentSet & MovingComps,const FVector & GravDir,float MaxStepHeight,float MaxWalkSlopeCosine,bool bUseFlatBaseForFloorChecks,float FloorSweepDistance,const FVector & MoveDelta,const FQuat & Rotation,const FHitResult & MoveHitResult,const FFloorCheckResult & CurrentFloor,bool bIsFalling,FOptionalFloorCheckResult * OutFloorTestResult,FVector & OutFinalLocation,FMovementRecord & InOutMoveRecord,float PerchRadiusThreshold=0.f)
```

[Разбор связанной реализации](symbols-0272.md#sym-271565)

<a id="sym-272814"></a>

## ITurnGeneratorInterface::GetTurn

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/ModularMovement.h, строка 35 · prototype

```
FVector ITurnGeneratorInterface::GetTurn(FRotator TargetOrientation,const FMoverTickStartData & FullStartState,const FMoverDefaultSyncState & MoverState,const FMoverTimeStep & TimeStep,const FProposedMove & ProposedMove,UMoverBlackboard * SimBlackboard)
```

Явное объявление · строки 35–35

```
35 Событие ITurnGeneratorInterface::GetTurn допускает переопределение в Blueprint. Нативная точка реализации — GetTurn_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-272815"></a>

## ULinearTurnGenerator::GetTurn_Implementation

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/ModularMovement.h, строка 62 · prototype

```
UE_API FVector ULinearTurnGenerator::GetTurn_Implementation(FRotator TargetOrientation,const FMoverTickStartData & FullStartState,const FMoverDefaultSyncState & MoverState,const FMoverTimeStep & TimeStep,const FProposedMove & ProposedMove,UMoverBlackboard * SimBlackboard)
```

[Разбор связанной реализации](symbols-0272.md#sym-271566)

<a id="sym-272816"></a>

## UExactDampedTurnGenerator::GetTurn_Implementation

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/ModularMovement.h, строка 80 · prototype

```
UE_API FVector UExactDampedTurnGenerator::GetTurn_Implementation(FRotator TargetOrientation,const FMoverTickStartData & FullStartState,const FMoverDefaultSyncState & MoverState,const FMoverTimeStep & TimeStep,const FProposedMove & ProposedMove,UMoverBlackboard * SimBlackboard)
```

[Разбор связанной реализации](symbols-0272.md#sym-271568)

<a id="sym-272817"></a>

## UMovementMixer::UMovementMixer

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementMixer.h, строка 23 · prototype

```
UE_API UMovementMixer::UMovementMixer()
```

[Разбор связанной реализации](symbols-0272.md#sym-271569)

<a id="sym-272818"></a>

## UMovementMixer::MixLayeredMove

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementMixer.h, строка 26 · prototype

```
UE_API void UMovementMixer::MixLayeredMove(const FLayeredMoveBase & ActiveMove,const FProposedMove & MoveStep,FProposedMove & OutCumulativeMove)
```

[Разбор связанной реализации](symbols-0272.md#sym-271570)

Комментарий исходника

```
In charge of mixing Layered Move proposed moves into a cumulative proposed move based on mix mode and priority.
```

<a id="sym-272819"></a>

## UMovementMixer::MixLayeredMove

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementMixer.h, строка 29 · prototype

```
UE_API void UMovementMixer::MixLayeredMove(const FLayeredMoveInstance & ActiveMove,const FProposedMove & MoveStep,FProposedMove & OutCumulativeMove)
```

[Разбор связанной реализации](symbols-0272.md#sym-271571)

Комментарий исходника

```
In charge of mixing Layered Move proposed moves into a cumulative proposed move based on mix mode and priority.
```

<a id="sym-272820"></a>

## UMovementMixer::MixProposedMoves

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementMixer.h, строка 32 · prototype

```
UE_API void UMovementMixer::MixProposedMoves(const FProposedMove & MoveToMix,FVector UpDirection,FProposedMove & OutCumulativeMove)
```

[Разбор связанной реализации](symbols-0272.md#sym-271572)

Комментарий исходника

```
In charge of mixing proposed moves together. Is similar to MixLayeredMove but is only responsible for mixing proposed moves instead of layered moves.
```

<a id="sym-272821"></a>

## UMovementMixer::ResetMixerState

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementMixer.h, строка 35 · prototype

```
UE_API void UMovementMixer::ResetMixerState()
```

[Разбор связанной реализации](symbols-0272.md#sym-271573)

Комментарий исходника

```
Resets all state used for mixing. Should be called before or after finished mixing moves.
```

<a id="sym-272822"></a>

## UMovementMixer::CheckPriority

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementMixer.h, строка 48 · prototype

```
UE_API bool UMovementMixer::CheckPriority(const FLayeredMoveBase * LayeredMove,uint8 & InOutHighestPriority,double & InOutCurrentLayeredMoveStartTimeMs)
```

[Разбор связанной реализации](symbols-0272.md#sym-271574)

Комментарий исходника

```
Helper function for layered move mixing to check priority and start time if priority is the same.
Returns true if this layered move should take priority given current HighestPriority and CurrentLayeredMoveStartTimeMs
```

<a id="sym-272823"></a>

## UMovementMixer::CheckPriority

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementMixer.h, строка 49 · prototype

```
UE_API bool UMovementMixer::CheckPriority(uint8 LayeredMovePriority,double LayeredMoveStartTimeMs,uint8 & InOutHighestPriority,double & InOutCurrentLayeredMoveStartTimeMs)
```

[Разбор связанной реализации](symbols-0272.md#sym-271575)

<a id="sym-272824"></a>

## FMovementSubstep::FMovementSubstep

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementRecord.h, строка 15 · function

```
FMovementSubstep::FMovementSubstep()
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-272825"></a>

## FMovementSubstep::FMovementSubstep

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementRecord.h, строка 16 · function

```
FMovementSubstep::FMovementSubstep(FName InMoveName,FVector InMoveDelta,bool InIsRelevant=true)
```

AST · строки 16–17

```
17 Инициализирует — : MoveName(InMoveName), MoveDelta(InMoveDelta), bIsRelevant(InIsRelevant)
17 Пустое тело функции.
```

<a id="sym-272826"></a>

## FMovementRecord::Reset

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementRecord.h, строка 36 · prototype

```
UE_API void FMovementRecord::Reset()
```

[Разбор связанной реализации](symbols-0272.md#sym-271576)

<a id="sym-272827"></a>

## FMovementRecord::Append

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementRecord.h, строка 38 · prototype

```
UE_API void FMovementRecord::Append(FMovementSubstep Substep)
```

[Разбор связанной реализации](symbols-0272.md#sym-271577)

<a id="sym-272828"></a>

## FMovementRecord::LockRelevancy

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementRecord.h, строка 42 · function

```
void FMovementRecord::LockRelevancy(bool bLockValue)
```

AST · строки 42–42

```
42 Записывает в bIsRelevancyLocked значение true
42 Записывает в bRelevancyLockValue значение bLockValue
```

<a id="sym-272829"></a>

## FMovementRecord::UnlockRelevancy

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementRecord.h, строка 43 · function

```
void FMovementRecord::UnlockRelevancy()
```

Выполняет присваивание bIsRelevancyLocked из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 43–43

```
43 Записывает в bIsRelevancyLocked значение false
```

<a id="sym-272830"></a>

## FMovementRecord::SetDeltaSeconds

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementRecord.h, строка 45 · function

```
void FMovementRecord::SetDeltaSeconds(float DeltaSeconds)
```

Выполняет присваивание TotalDeltaSeconds из DeltaSeconds. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 45–45

```
45 Записывает в TotalDeltaSeconds значение DeltaSeconds
```

<a id="sym-272831"></a>

## FMovementRecord::GetSubsteps

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementRecord.h, строка 47 · function

```
const TArray<FMovementSubstep> & FMovementRecord::GetSubsteps() const
```

Границы Ctags · строки 47–47

```
47 Возвращает Substeps
```

<a id="sym-272832"></a>

## FMovementRecord::GetTotalMoveDelta

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementRecord.h, строка 48 · function

```
const FVector & FMovementRecord::GetTotalMoveDelta() const
```

Границы Ctags · строки 48–48

```
48 Возвращает TotalMoveDelta
```

<a id="sym-272833"></a>

## FMovementRecord::GetRelevantMoveDelta

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementRecord.h, строка 49 · function

```
const FVector & FMovementRecord::GetRelevantMoveDelta() const
```

Границы Ctags · строки 49–49

```
49 Возвращает RelevantMoveDelta
```

<a id="sym-272834"></a>

## FMovementRecord::GetRelevantVelocity

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementRecord.h, строка 50 · function

```
FVector FMovementRecord::GetRelevantVelocity() const
```

AST · строки 50–50

```
50 Возвращает ((TotalDeltaSeconds > 0.f) ? (RelevantMoveDelta / TotalDeltaSeconds) : FVector::ZeroVector)
```

<a id="sym-272835"></a>

## FMovementRecord::ToString

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementRecord.h, строка 52 · prototype

```
UE_API FString FMovementRecord::ToString() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271578)

<a id="sym-272836"></a>

## UMovementRecordUtils::K2_SetDeltaSeconds

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementRecordUtils.h, строка 23 · prototype

```
UE_API void UMovementRecordUtils::K2_SetDeltaSeconds(FMovementRecord & OutMovementRecord,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0272.md#sym-271580)

Комментарий исходника

```
Sets the delta time these moves took place over
```

<a id="sym-272837"></a>

## UMovementRecordUtils::K2_GetTotalMoveDelta

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementRecordUtils.h, строка 27 · prototype

```
UE_API const FVector & UMovementRecordUtils::K2_GetTotalMoveDelta(const FMovementRecord & MovementRecord)
```

[Разбор связанной реализации](symbols-0272.md#sym-271581)

Комментарий исходника

```
Get all the move delta applied to the actor/record
```

<a id="sym-272838"></a>

## UMovementRecordUtils::K2_GetRelevantMoveDelta

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementRecordUtils.h, строка 31 · prototype

```
UE_API const FVector & UMovementRecordUtils::K2_GetRelevantMoveDelta(const FMovementRecord & MovementRecord)
```

[Разбор связанной реализации](symbols-0272.md#sym-271582)

Комментарий исходника

```
Get relevant move delta applied to the actor/record
```

<a id="sym-272839"></a>

## UMovementRecordUtils::K2_GetRelevantVelocity

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementRecordUtils.h, строка 35 · prototype

```
UE_API FVector UMovementRecordUtils::K2_GetRelevantVelocity(const FMovementRecord & MovementRecord)
```

[Разбор связанной реализации](symbols-0272.md#sym-271583)

Комментарий исходника

```
Get relevant velocity applied to the actor/record
```

<a id="sym-272840"></a>

## UMovementUtils::GetOriginalComponentType

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementUtils.h, строка 147 · prototype

```
const ComponentType * UMovementUtils::GetOriginalComponentType(const AActor * MoverCompOwner)
```

[Разбор связанной реализации](symbols-0273.md#sym-272878)

Комментарий исходника

```
Gets CDO component type - useful for getting original values
```

<a id="sym-272841"></a>

## UMovementUtils::IsExceedingMaxSpeed

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementUtils.h, строка 151 · prototype

```
UE_API bool UMovementUtils::IsExceedingMaxSpeed(const FVector & Velocity,float InMaxSpeed)
```

[Разбор связанной реализации](symbols-0272.md#sym-271584)

Комментарий исходника

```
Checks whether a given velocity is exceeding a maximum speed, with some leeway to account for numeric imprecision
```

<a id="sym-272842"></a>

## UMovementUtils::ComputeVelocity

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementUtils.h, строка 155 · prototype

```
UE_API FVector UMovementUtils::ComputeVelocity(const FComputeVelocityParams & InParams)
```

[Разбор связанной реализации](symbols-0272.md#sym-271585)

Комментарий исходника

```
Returns new ground-based velocity (worldspace) based on previous state, movement intent (worldspace), and movement settings
```

<a id="sym-272843"></a>

## UMovementUtils::ComputeCombinedVelocity

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementUtils.h, строка 159 · prototype

```
UE_API FVector UMovementUtils::ComputeCombinedVelocity(const FComputeCombinedVelocityParams & InParams)
```

[Разбор связанной реализации](symbols-0272.md#sym-271586)

Комментарий исходника

```
Returns new velocity based on previous state, movement intent, movement mode's influence and movement settings
```

<a id="sym-272844"></a>

## UMovementUtils::ComputeVelocityFromGravity

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementUtils.h, строка 163 · function

```
FVector UMovementUtils::ComputeVelocityFromGravity(const FVector & GravityAccel,float DeltaSeconds)
```

AST · строки 163–163

```
163 Возвращает GravityAccel * DeltaSeconds
```

<a id="sym-272845"></a>

## UMovementUtils::DeduceUpDirectionFromGravity

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementUtils.h, строка 167 · prototype

```
UE_API FVector UMovementUtils::DeduceUpDirectionFromGravity(const FVector & GravityAcceleration)
```

[Разбор связанной реализации](symbols-0272.md#sym-271587)

Комментарий исходника

```
Returns the up direction deduced from gravity acceleration, but defaults to mover constants up direction if zero
```

<a id="sym-272846"></a>

## UMovementUtils::CanEscapeGravity

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementUtils.h, строка 171 · prototype

```
UE_API bool UMovementUtils::CanEscapeGravity(const FVector & PriorVelocity,const FVector & NewVelocity,const FVector & GravityAccel,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0272.md#sym-271588)

Комментарий исходника

```
Checks whether a given velocity is strong enough to lift off against gravity
```

<a id="sym-272847"></a>

## UMovementUtils::ConstrainToPlane

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementUtils.h, строка 177 · prototype

```
UE_API FVector UMovementUtils::ConstrainToPlane(const FVector & Vector,const FPlane & MovementPlane,bool bMaintainMagnitude=true)
```

[Разбор связанной реализации](symbols-0272.md#sym-271589)

Комментарий исходника

```
Ensures input Vector (typically a velocity, acceleration, or move delta) is limited to a movement plane. 
@param bMaintainMagnitude - if true, vector will be scaled after projection in an attempt to keep magnitude the same
```

<a id="sym-272848"></a>

## UMovementUtils::ApplyGravityToOrientationIntent

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementUtils.h, строка 181 · prototype

```
UE_API FRotator UMovementUtils::ApplyGravityToOrientationIntent(const FRotator & IntendedOrientation,const FQuat & WorldToGravity,bool bStayVertical=true)
```

[Разбор связанной реализации](symbols-0272.md#sym-271590)

Комментарий исходника

```
Converts intended orientation into orientation rotated by out current gravity
```

<a id="sym-272849"></a>

## UMovementUtils::ProjectToGravityFloor

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementUtils.h, строка 185 · function

```
FVector UMovementUtils::ProjectToGravityFloor(const FVector & Vector,const FVector & UpDirection)
```

Возвращает результат FVector::VectorPlaneProject с аргументами Vector, -UpDirection. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–185

```
185 Возвращает FVector::VectorPlaneProject(Vector, -UpDirection)
```

<a id="sym-272850"></a>

## UMovementUtils::GetGravityVerticalComponent

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementUtils.h, строка 189 · function

```
FVector UMovementUtils::GetGravityVerticalComponent(const FVector & Vector,const FVector & UpDirection)
```

AST · строки 189–189

```
189 Возвращает Vector.Dot(-UpDirection) * -UpDirection
```

<a id="sym-272851"></a>

## UMovementUtils::SetGravityVerticalComponent

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementUtils.h, строка 192 · function

```
void UMovementUtils::SetGravityVerticalComponent(FVector & Vector,const FVector::FReal VerticalValue,const FVector & UpDirection)
```

AST · строки 192–192

```
192 Записывает в Vector значение ProjectToGravityFloor(Vector, UpDirection) - VerticalValue * -UpDirection
```

<a id="sym-272852"></a>

## UMovementUtils::ComputeSlideDelta

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementUtils.h, строка 198 · prototype

```
UE_API FVector UMovementUtils::ComputeSlideDelta(const FMovingComponentSet & MovingComps,const FVector & Delta,const float PctOfDeltaToMove,const FVector & Normal,const FHitResult & Hit)
```

[Разбор связанной реализации](symbols-0272.md#sym-271591)

Комментарий исходника

```
Returns an alternative move delta to slide along a surface, based on parameters describing a blocked attempted move
```

<a id="sym-272853"></a>

## UMovementUtils::ComputeTwoWallAdjustedDelta

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementUtils.h, строка 201 · prototype

```
UE_API FVector UMovementUtils::ComputeTwoWallAdjustedDelta(const FMovingComponentSet & MovingComps,const FVector & MoveDelta,const FHitResult & Hit,const FVector & OldHitNormal)
```

[Разбор связанной реализации](symbols-0272.md#sym-271592)

Комментарий исходника

```
Returns an alternative move delta when we are in contact with 2 surfaces
```

<a id="sym-272854"></a>

## UMovementUtils::TryMoveToSlideAlongSurface

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementUtils.h, строка 208 · prototype

```
UE_API float UMovementUtils::TryMoveToSlideAlongSurface(const FMovingComponentSet & MovingComps,const FVector & Delta,float PctOfDeltaToMove,const FQuat Rotation,const FVector & Normal,FHitResult & Hit,bool bHandleImpact,FMovementRecord & MoveRecord)
```

[Разбор связанной реализации](symbols-0272.md#sym-271593)

Комментарий исходника

```
Attempts to move a component along a surface. Returns the percent of time applied, with 0.0 meaning no movement occurred.
Note: This function takes a movement record that collects moves applied to the actor see @FMovementRecord
```

<a id="sym-272855"></a>

## UMovementUtils::TryMoveToSlideAlongSurfaceNoMovementRecord

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementUtils.h, строка 215 · prototype

```
UE_API float UMovementUtils::TryMoveToSlideAlongSurfaceNoMovementRecord(const FMovingComponentSet & MovingComps,const FVector & Delta,float PctOfDeltaToMove,const FQuat Rotation,const FVector & Normal,FHitResult & Hit,bool bHandleImpact)
```

[Разбор связанной реализации](symbols-0272.md#sym-271594)

Комментарий исходника

```
Attempts to move a component along a surface. Returns the percent of time applied, with 0.0 meaning no movement occurred.
Note: This function doesn't update a movement record so velocity should be gathered/set using a different method
```

<a id="sym-272856"></a>

## UMovementUtils::TrySafeMoveAndSlideUpdatedComponent

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementUtils.h, строка 236 · prototype

```
UE_API float UMovementUtils::TrySafeMoveAndSlideUpdatedComponent(const FMovingComponentSet & MovingComps,const FVector & Delta,const FQuat & NewRotation,bool bSweep,FHitResult & OutHit,ETeleportType Teleport,FMovementRecord & MoveRecord,bool bSlideAlongSurface=true)
```

[Разбор связанной реализации](symbols-0272.md#sym-271595)

Комментарий исходника

```
Attempts to move a component and resolve any penetration issues with the proposed move Delta.
This function handles blocking moves and slides along the surface or stops on impact. It uses @TryMoveToSlideAlongSurface to slide
along the surface on hit, so if other behavior is needed for sliding (like Falling based sliding) consider using
@TrySafeMoveUpdatedComponent and a slide function or setting @bSlideAlongSurface to false and then using a separate sliding function.
Note: This function takes a movement record that collects moves applied to the actor see @FMovementRecord.
@param MovingComps Encapsulates components involved in movement
@param Delta The desired location change in world space
@param NewRotation The new desired rotation in world space
@param bSweep Whether we sweep to the destination location
@param OutHit Optional output describing the blocking hit that stopped the move, if any
@param Teleport Whether we teleport the physics state (if physics collision is enabled for this object)
@param MoveRecord Move record to add moves to
@param bSlideAlongSurface If true the actor slides along a blocking surface. If false the actor will stop if the move was blocked
@return Returns the percent of the move applied 0 to 1, where 1 represents the whole move being applied
```

<a id="sym-272857"></a>

## UMovementUtils::TrySafeMoveAndSlideUpdatedComponentNoMovementRecord

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementUtils.h, строка 254 · prototype

```
UE_API float UMovementUtils::TrySafeMoveAndSlideUpdatedComponentNoMovementRecord(const FMovingComponentSet & MovingComps,const FVector & Delta,const FQuat & NewRotation,bool bSweep,FHitResult & OutHit,ETeleportType Teleport,bool bSlideAlongSurface=true)
```

[Разбор связанной реализации](symbols-0272.md#sym-271596)

Комментарий исходника

```
Attempts to move a component and resolve any penetration issues with the proposed move Delta.
This function handles blocking moves and slides along the surface or stops on impact. It uses @TryMoveToSlideAlongSurface to slide
along the surface on hit, so if other behavior is needed for sliding (like Falling based sliding) consider using
@TrySafeMoveUpdatedComponent and a slide function or setting @bSlideAlongSurface to false and then using a separate sliding function.
Note: This function doesn't update a movement record so velocity should be gathered/set using a different method
@param MovingComps Encapsulates components involved in movement
@param Delta The desired location change in world space
@param NewRotation The new desired rotation in world space
@param bSweep Whether we sweep to the destination location
@param OutHit Optional output describing the blocking hit that stopped the move, if any
@param Teleport Whether we teleport the physics state (if physics collision is enabled for this object)
@param bSlideAlongSurface If true the actor slides along a blocking surface. If false the actor will stop if the move was blocked
@return Returns the percent of the move applied 0 to 1, where 1 represents the whole move being applied
```

<a id="sym-272858"></a>

## UMovementUtils::TrySafeMoveUpdatedComponent

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementUtils.h, строка 261 · prototype

```
UE_API bool UMovementUtils::TrySafeMoveUpdatedComponent(const FMovingComponentSet & MovingComps,const FVector & Delta,const FQuat & NewRotation,bool bSweep,FHitResult & OutHit,ETeleportType Teleport,FMovementRecord & MoveRecord)
```

[Разбор связанной реализации](symbols-0272.md#sym-271597)

Комментарий исходника

```
Attempts to move a component and resolve any penetration issues with the proposed move Delta
Note: This function takes a movement record that collects moves applied to the actor see @FMovementRecord
```

<a id="sym-272859"></a>

## UMovementUtils::TrySafeMoveUpdatedComponentNoMovementRecord

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementUtils.h, строка 268 · prototype

```
UE_API bool UMovementUtils::TrySafeMoveUpdatedComponentNoMovementRecord(const FMovingComponentSet & MovingComps,const FVector & Delta,const FQuat & NewRotation,bool bSweep,FHitResult & OutHit,ETeleportType Teleport)
```

[Разбор связанной реализации](symbols-0272.md#sym-271598)

Комментарий исходника

```
Attempts to move a component and resolve any penetration issues with the proposed move Delta
Note: This function doesn't update a movement record so velocity should be gathered/set using a different method
```

<a id="sym-272860"></a>

## UMovementUtils::ComputePenetrationAdjustment

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementUtils.h, строка 271 · prototype

```
UE_API FVector UMovementUtils::ComputePenetrationAdjustment(const FHitResult & Hit)
```

[Разбор связанной реализации](symbols-0272.md#sym-271599)

Комментарий исходника

```
Returns a movement step that should get the subject of the hit result out of an initial penetration condition
```

<a id="sym-272861"></a>

## UMovementUtils::TryMoveToResolvePenetration

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementUtils.h, строка 274 · prototype

```
UE_API bool UMovementUtils::TryMoveToResolvePenetration(const FMovingComponentSet & MovingComps,EMoveComponentFlags MoveComponentFlags,const FVector & ProposedAdjustment,const FHitResult & Hit,const FQuat & NewRotationQuat,FMovementRecord & MoveRecord)
```

[Разбор связанной реализации](symbols-0272.md#sym-271600)

Комментарий исходника

```
Attempts to move out of a situation where the component is stuck in geometry, using a suggested adjustment to start.
```

<a id="sym-272862"></a>

## UMovementUtils::InitCollisionParams

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementUtils.h, строка 275 · prototype

```
UE_API void UMovementUtils::InitCollisionParams(const UPrimitiveComponent * UpdatedPrimitive,FCollisionQueryParams & OutParams,FCollisionResponseParams & OutResponseParam)
```

[Разбор связанной реализации](symbols-0272.md#sym-271601)

<a id="sym-272863"></a>

## UMovementUtils::OverlapTest

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementUtils.h, строка 276 · prototype

```
UE_API bool UMovementUtils::OverlapTest(const USceneComponent * UpdatedComponent,const UPrimitiveComponent * UpdatedPrimitive,const FVector & Location,const FQuat & RotationQuat,const ECollisionChannel CollisionChannel,const FCollisionShape & CollisionShape,const AActor * IgnoreActor)
```

[Разбор связанной реализации](symbols-0272.md#sym-271602)

<a id="sym-272864"></a>

## UMovementUtils::ComputeVelocityFromPositions

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementUtils.h, строка 280 · prototype

```
UE_API FVector UMovementUtils::ComputeVelocityFromPositions(const FVector & FromPos,const FVector & ToPos,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0272.md#sym-271603)

Комментарий исходника

```
Computes velocity based on start and end positions over time
```

<a id="sym-272865"></a>

## UMovementUtils::ComputeAngularVelocity

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementUtils.h, строка 285 · prototype

```
UE_API FRotator UMovementUtils::ComputeAngularVelocity(const FRotator & From,const FRotator & To,const FQuat & WorldToGravity,float DeltaSeconds,float TurningRateLimit=-1.f)
```

[Разбор связанной реализации](symbols-0272.md#sym-271604)

Комментарий исходника

```
Computes the angular velocity needed to change from one orientation to another within a time frame. Use the optional TurningRateLimit to clamp to a maximum step (negative=unlimited).
```

<a id="sym-272866"></a>

## UMovementUtils::ComputeAngularVelocityDegrees

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementUtils.h, строка 289 · prototype

```
UE_API FVector UMovementUtils::ComputeAngularVelocityDegrees(const FRotator & From,const FRotator & To,float DeltaSeconds,float TurningRateLimit=-1.0f)
```

[Разбор связанной реализации](symbols-0272.md#sym-271605)

Комментарий исходника

```
Computes the angular velocity needed to change from one orientation to another within a time frame. Use the optional TurningRateLimit to clamp to a maximum step in degrees per second (negative=unlimited).
```

<a id="sym-272867"></a>

## UMovementUtils::ComputeDirectionIntent

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementUtils.h, строка 293 · prototype

```
UE_API FVector UMovementUtils::ComputeDirectionIntent(const FVector & MoveInput,EMoveInputType MoveInputType,float MaxSpeed)
```

[Разбор связанной реализации](symbols-0272.md#sym-271606)

Комментарий исходника

```
Computes the directional movement intent based on input vector and associated type
```

<a id="sym-272868"></a>

## UMovementUtils::IsAngularVelocityZero

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementUtils.h, строка 298 · prototype

```
UE_API bool UMovementUtils::IsAngularVelocityZero(const FRotator & AngularVelocity)
```

[Разбор связанной реализации](symbols-0272.md#sym-271607)

Комментарий исходника

```
Returns whether this rotator representing angular velocity has any non-zero values. This function exists due to FRotator::IsZero queries performing undesired wrapping and clamping.
```

<a id="sym-272869"></a>

## UMovementUtils::ApplyAngularVelocityToRotator

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementUtils.h, строка 302 · prototype

```
UE_API FRotator UMovementUtils::ApplyAngularVelocityToRotator(const FRotator & StartingOrient,const FVector & AngularVelocityDegrees,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0272.md#sym-271609)

Комментарий исходника

```
Applies a desired angular velocity to a starting rotator over time. Returns the new orientation rotator.
```

<a id="sym-272870"></a>

## UMovementUtils::ApplyAngularVelocityToQuat

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementUtils.h, строка 306 · prototype

```
UE_API FQuat UMovementUtils::ApplyAngularVelocityToQuat(const FQuat & StartingOrient,const FVector & AngularVelocityDegrees,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0272.md#sym-271610)

Комментарий исходника

```
Applies a desired angular velocity to a starting quaternion over time. Returns the new orientation quaternion.
```

<a id="sym-272871"></a>

## UMovementUtils::ApplyAngularVelocity

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementUtils.h, строка 311 · prototype

```
UE_API FRotator UMovementUtils::ApplyAngularVelocity(const FRotator & StartingOrient,const FRotator & AngularVelocity,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0272.md#sym-271608)

Комментарий исходника

```
Applies a desired angular velocity to a starting rotator over time. Returns the new orientation rotator.
```

<a id="sym-272872"></a>

## UMovementUtils::FindTeleportSpot

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementUtils.h, строка 319 · prototype

```
UE_API bool UMovementUtils::FindTeleportSpot(const UMoverComponent * MoverComp,FVector & TestLocation,FRotator TestRotation)
```

[Разбор связанной реализации](symbols-0272.md#sym-271611)

Комментарий исходника

```
Try to find an acceptable non-colliding location to place TestActor as close to possible to TestLocation. Expects TestLocation to be a valid location inside the level.
Returns true if a location without blocking collision is found, in which case TestLocation is overwritten with the new clear location.
Returns false if no suitable location could be found, in which case TestLocation is unmodified.
```

<a id="sym-272873"></a>

## UMovementUtils::TestEncroachment

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementUtils.h, строка 323 · prototype

```
UE_API bool UMovementUtils::TestEncroachment(const UMoverComponent * MoverComp,FVector TestLocation,FRotator TestRotation)
```

[Разбор связанной реализации](symbols-0272.md#sym-271612)

Комментарий исходника

```
Returns whether MoverComp's Actor would encroach at TestLocation on something that blocks it.
```

<a id="sym-272874"></a>

## UMovementUtils::TestEncroachmentAndAdjust

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementUtils.h, строка 331 · prototype

```
UE_API bool UMovementUtils::TestEncroachmentAndAdjust(const UMoverComponent * MoverComp,FVector TestLocation,FRotator TestRotation,FVector & OutProposedAdjustment)
```

Комментарий исходника

```
Returns whether MoverComp's Actor would encroach at TestLocation on something that blocks it.
If blocked, we'll attempt to find an adjustment and set OutProposedAdjustment accordingly. 
OutProposedAdjustment will be zero'd if there's no blockage or an adjustment could not be found.
```

<a id="sym-272875"></a>

## UMovementUtils::TryMoveUpdatedComponent_Internal

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementUtils.h, строка 339 · prototype

```
UE_API bool UMovementUtils::TryMoveUpdatedComponent_Internal(const FMovingComponentSet & MovingComps,const FVector & Delta,const FQuat & NewRotation,bool bSweep,EMoveComponentFlags MoveComponentFlags,FHitResult * OutHit,ETeleportType Teleport)
```

[Разбор связанной реализации](symbols-0272.md#sym-271614)

Комментарий исходника

```
Internal function that other move functions use to perform all actual component movement and retrieve results
 Note: This function moves the character directly and should only be used if needed. Consider using something like TrySafeMoveUpdatedComponent.
```

<a id="sym-272876"></a>

## UMovementUtils::TestEncroachment_Internal

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementUtils.h, строка 342 · prototype

```
UE_API bool UMovementUtils::TestEncroachment_Internal(const UWorld * World,const AActor * TestActor,const UPrimitiveComponent * PrimComp,const FTransform & TestWorldTransform,const TArray<AActor * > & IgnoreActors)
```

[Разбор связанной реализации](symbols-0272.md#sym-271615)

Комментарий исходника

```
Internal function for testing whether a Mover actor would encroach at a test location
```

<a id="sym-272877"></a>

## UMovementUtils::TestEncroachmentWithAdjustment_Internal

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementUtils.h, строка 346 · prototype

```
UE_API bool UMovementUtils::TestEncroachmentWithAdjustment_Internal(const UWorld * World,const AActor * TestActor,const UPrimitiveComponent * PrimComp,const FTransform & TestWorldTransform,const TArray<AActor * > & IgnoreActors,OUT FVector & OutProposedAdjustment)
```

[Разбор связанной реализации](symbols-0272.md#sym-271616)

Комментарий исходника

```
Internal function for testing whether a Mover actor would encroach at a test location, and computes a proposed adjustment where they won't encroach (if found).
```

<a id="sym-272878"></a>

## UMovementUtils::GetOriginalComponentType

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementUtils.h, строка 351 · function

```
const ComponentType * UMovementUtils::GetOriginalComponentType(const AActor * MoverCompOwner)
```

AST · строки 351–394

```
353 Объявляет — const ComponentType* OriginalComponent = nullptr;
355 Если (MoverCompOwner)
357   Если (const AActor* OwnerCDO = Cast<AActor>(MoverCompOwner->GetClass()->GetDefaultObject()))
360     Записывает в OriginalComponent значение OwnerCDO->FindComponentByClass<ComponentType>()
363     Если (!OriginalComponent)
365       Если (const UBlueprintGeneratedClass* OwnerClassAsBP = Cast<UBlueprintGeneratedClass>(OwnerCDO->GetClass()))
367         Объявляет — TArray<const UBlueprintGeneratedClass*> BlueprintClasses;
368         Вызывает UBlueprintGeneratedClass::GetGeneratedClassesHierarchy(OwnerClassAsBP, BlueprintClasses)
369         Перебор — for (const UBlueprintGeneratedClass* BlueprintClass : BlueprintClasses)
371           Если (BlueprintClass->SimpleConstructionScript)
374             Объявляет — const TArray<USCS_Node*>& SCSNodes = BlueprintClass->SimpleConstructionScript->GetAllNodes();
375             Перебор — for (USCS_Node* SCSNode : SCSNodes)
377               Если (SCSNode)
379                 Если (const ComponentType* BPComponent = Cast<ComponentType>(SCSNode->ComponentTemplate))
381                   Записывает в OriginalComponent значение BPComponent
382                   Выходит из ближайшего цикла или switch — break;
393 Возвращает OriginalComponent
```

<a id="sym-272879"></a>

## FProposedMove::FProposedMove

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementUtilsTypes.h, строка 38 · function

```
FProposedMove::FProposedMove()
```

AST · строки 38–40

```
38 Инициализирует — : bHasDirIntent(false)
40 Пустое тело функции.
```

<a id="sym-272880"></a>

## FMovingComponentSet::FMovingComponentSet

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementUtilsTypes.h, строка 81 · function

```
FMovingComponentSet::FMovingComponentSet()
```

AST · строки 81–81

```
81 Пустое тело функции.
```

<a id="sym-272881"></a>

## FMovingComponentSet::FMovingComponentSet

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementUtilsTypes.h, строка 82 · function

```
FMovingComponentSet::FMovingComponentSet(USceneComponent * InUpdatedComponent)
```

Передаёт управление SetFrom с аргументами InUpdatedComponent. Сам вызов записан как отдельная инструкция.

AST · строки 82–82

```
82 Вызывает SetFrom(InUpdatedComponent)
```

<a id="sym-272882"></a>

## FMovingComponentSet::FMovingComponentSet

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementUtilsTypes.h, строка 83 · function

```
FMovingComponentSet::FMovingComponentSet(UMoverComponent * InMoverComponent)
```

Передаёт управление SetFrom с аргументами InMoverComponent. Сам вызов записан как отдельная инструкция.

AST · строки 83–83

```
83 Вызывает SetFrom(InMoverComponent)
```

<a id="sym-272883"></a>

## FMovingComponentSet::SetFrom

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementUtilsTypes.h, строка 85 · prototype

```
UE_API void FMovingComponentSet::SetFrom(USceneComponent * InUpdatedComponent)
```

[Разбор связанной реализации](symbols-0272.md#sym-271617)

<a id="sym-272884"></a>

## FMovingComponentSet::SetFrom

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementUtilsTypes.h, строка 86 · prototype

```
UE_API void FMovingComponentSet::SetFrom(UMoverComponent * InMoverComponent)
```

[Разбор связанной реализации](symbols-0272.md#sym-271618)

<a id="sym-272885"></a>

## FMoverCollisionParams::FMoverCollisionParams

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementUtilsTypes.h, строка 105 · function

```
FMoverCollisionParams::FMoverCollisionParams()
```

AST · строки 105–105

```
105 Пустое тело функции.
```

<a id="sym-272886"></a>

## FMoverCollisionParams::FMoverCollisionParams

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementUtilsTypes.h, строка 106 · prototype

```
UE_API FMoverCollisionParams::FMoverCollisionParams(const USceneComponent * SceneComp)
```

[Разбор связанной реализации](symbols-0272.md#sym-271619)

<a id="sym-272887"></a>

## FMoverCollisionParams::SetFromPrimitiveComponent

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MovementUtilsTypes.h, строка 108 · prototype

```
UE_API void FMoverCollisionParams::SetFromPrimitiveComponent(const UPrimitiveComponent * PrimitiveComp)
```

[Разбор связанной реализации](symbols-0272.md#sym-271620)

<a id="sym-272888"></a>

## UMoverBlackboard::BlackboardObject::ObjectContainer::ObjectContainer

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MoverBlackboard.h, строка 46 · function

```
UMoverBlackboard::BlackboardObject::ObjectContainer::ObjectContainer(const T & t)
```

AST · строки 46–46

```
46 Инициализирует — : Object(t)
46 Пустое тело функции.
```

<a id="sym-272889"></a>

## UMoverBlackboard::BlackboardObject::ObjectContainer::Get

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MoverBlackboard.h, строка 48 · function

```
const T & UMoverBlackboard::BlackboardObject::ObjectContainer::Get()
```

Границы Ctags · строки 48–48

```
48 Возвращает Object
```

<a id="sym-272890"></a>

## UMoverBlackboard::BlackboardObject::ObjectContainer::GetMutable

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MoverBlackboard.h, строка 49 · function

```
T & UMoverBlackboard::BlackboardObject::ObjectContainer::GetMutable()
```

Границы Ctags · строки 49–49

```
49 Возвращает Object
```

<a id="sym-272891"></a>

## UMoverBlackboard::BlackboardObject::BlackboardObject

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MoverBlackboard.h, строка 58 · function

```
UMoverBlackboard::BlackboardObject::BlackboardObject(const T & obj)
```

AST · строки 58–58

```
58 Инициализирует — : ContainerPtr(MakeShared<ObjectContainer<T>>(obj))
58 Пустое тело функции.
```

<a id="sym-272892"></a>

## UMoverBlackboard::BlackboardObject::Get

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MoverBlackboard.h, строка 61 · function

```
const T & UMoverBlackboard::BlackboardObject::Get() const
```

Границы Ctags · строки 61–65

```
63 Объявляет — ObjectContainer<T>* TypedContainer = static_cast<ObjectContainer<T>*>(ContainerPtr.Get());
64 Возвращает TypedContainer->Get()
```

<a id="sym-272893"></a>

## UMoverBlackboard::BlackboardObject::GetMutable

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MoverBlackboard.h, строка 68 · function

```
T & UMoverBlackboard::BlackboardObject::GetMutable() const
```

Границы Ctags · строки 68–72

```
70 Объявляет — ObjectContainer<T>* TypedContainer = static_cast<ObjectContainer<T>*>(ContainerPtr.Get());
71 Возвращает TypedContainer->GetMutable()
```

<a id="sym-272894"></a>

## UMoverBlackboard::TryGet

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MoverBlackboard.h, строка 82 · function

```
bool UMoverBlackboard::TryGet(FName ObjName,T & OutFoundValue) const
```

AST · строки 82–93

```
84 Объявляет — UE::TReadScopeLock Lock(ObjectsMapLock);
86 Если (const TUniquePtr<BlackboardObject>* ExistingObject = ObjectsByName.Find(ObjName))
88   Записывает в OutFoundValue значение ExistingObject->Get()->Get<T>()
89   Возвращает true
92 Возвращает false
```

<a id="sym-272895"></a>

## UMoverBlackboard::Contains

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MoverBlackboard.h, строка 117 · function

```
bool UMoverBlackboard::Contains(FName ObjName) const
```

AST · строки 117–121

```
119 Объявляет — UE::TReadScopeLock Lock(ObjectsMapLock);
120 Возвращает ObjectsByName.Contains(ObjName)
```

<a id="sym-272896"></a>

## UMoverBlackboard::Set

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MoverBlackboard.h, строка 125 · function

```
void UMoverBlackboard::Set(FName ObjName,T Obj)
```

AST · строки 125–129

```
127 Объявляет — UE::TWriteScopeLock Lock(ObjectsMapLock);
128 Вызывает ObjectsByName.Emplace(ObjName, MakeUnique<BlackboardObject>(Obj))
```

<a id="sym-272897"></a>

## UMoverBlackboard::Invalidate

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MoverBlackboard.h, строка 132 · prototype

```
UE_API void UMoverBlackboard::Invalidate(FName ObjName)
```

[Разбор связанной реализации](symbols-0272.md#sym-271621)

Комментарий исходника

```
Invalidate an object by name
```

<a id="sym-272898"></a>

## UMoverBlackboard::Invalidate

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MoverBlackboard.h, строка 135 · prototype

```
UE_API void UMoverBlackboard::Invalidate(EInvalidationReason Reason)
```

[Разбор связанной реализации](symbols-0272.md#sym-271622)

Комментарий исходника

```
Invalidate all objects that can be affected by a particular circumstance (such as a rollback)
```

<a id="sym-272899"></a>

## UMoverBlackboard::InvalidateAll

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MoverBlackboard.h, строка 138 · function

```
void UMoverBlackboard::InvalidateAll()
```

Передаёт управление Invalidate с аргументами EInvalidationReason::FullReset. Сам вызов записан как отдельная инструкция.

AST · строки 138–138

```
138 Вызывает Invalidate(EInvalidationReason::FullReset)
```

<a id="sym-272900"></a>

## UMoverBlackboard::BeginDestroy

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/MoverBlackboard.h, строка 141 · prototype

```
UE_API void UMoverBlackboard::BeginDestroy()
```

[Разбор связанной реализации](symbols-0272.md#sym-271623)

Комментарий исходника

```
UObject interface
```

<a id="sym-272901"></a>

## UPlayMoverMontageCallbackProxy::CreateProxyObjectForPlayMoverMontage

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/PlayMoverMontageCallbackProxy.h, строка 29 · prototype

```
UE_API UPlayMoverMontageCallbackProxy * UPlayMoverMontageCallbackProxy::CreateProxyObjectForPlayMoverMontage(UMoverComponent * InMoverComponent,UAnimMontage * MontageToPlay,float PlayRate=1.f,float StartingPosition=0.f,FName StartingSection=NAME_None,bool bShouldStopAllMontages=true,float BlendOutOverride=-1.f)
```

[Разбор связанной реализации](symbols-0272.md#sym-271627)

Комментарий исходника

```
Called to perform the query internally
```

<a id="sym-272902"></a>

## UPlayMoverMontageCallbackProxy::BeginDestroy

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/PlayMoverMontageCallbackProxy.h, строка 40 · prototype

```
UE_API void UPlayMoverMontageCallbackProxy::BeginDestroy()
```

[Разбор связанной реализации](symbols-0272.md#sym-271631)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-272903"></a>

## UPlayMoverMontageCallbackProxy::PlayMoverMontage

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/PlayMoverMontageCallbackProxy.h, строка 44 · prototype

```
UE_API bool UPlayMoverMontageCallbackProxy::PlayMoverMontage(UMoverComponent * InMoverComponent,USkeletalMeshComponent * InSkeletalMeshComponent,UAnimMontage * MontageToPlay,float PlayRate=1.f,float StartingPosition=0.f,FName StartingSection=NAME_None,bool bShouldStopAllMontages=true,float BlendOutOverride=-1.f,EMoveMixMode MixMode=EMoveMixMode::OverrideAll)
```

[Разбор связанной реализации](symbols-0272.md#sym-271628)

<a id="sym-272904"></a>

## UPlayMoverMontageCallbackProxy::OnMoverMontageEnded

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/PlayMoverMontageCallbackProxy.h, строка 56 · prototype

```
UE_API void UPlayMoverMontageCallbackProxy::OnMoverMontageEnded(FName IgnoredNotifyName)
```

[Разбор связанной реализации](symbols-0272.md#sym-271629)

<a id="sym-272905"></a>

## UPlayMoverMontageCallbackProxy::UnbindMontageDelegates

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/PlayMoverMontageCallbackProxy.h, строка 58 · prototype

```
UE_API void UPlayMoverMontageCallbackProxy::UnbindMontageDelegates()
```

[Разбор связанной реализации](symbols-0272.md#sym-271630)

<a id="sym-272906"></a>

## URollbackBlackboard::EntryTimeStamp::EntryTimeStamp

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackBlackboard.h, строка 132 · function

```
URollbackBlackboard::EntryTimeStamp::EntryTimeStamp()
```

AST · строки 132–132

```
132 Пустое тело функции.
```

<a id="sym-272907"></a>

## URollbackBlackboard::EntryTimeStamp::EntryTimeStamp

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackBlackboard.h, строка 133 · function

```
URollbackBlackboard::EntryTimeStamp::EntryTimeStamp(double InTimeMs,uint32 InFrame)
```

AST · строки 133–133

```
133 Инициализирует — : TimeMs(InTimeMs), Frame(InFrame)
133 Пустое тело функции.
```

<a id="sym-272908"></a>

## URollbackBlackboard::EntryTimeStamp::IsValid

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackBlackboard.h, строка 138 · function

```
bool URollbackBlackboard::EntryTimeStamp::IsValid() const
```

Результат определяет оператор >= для левого операнда TimeMs и правого операнда 0.0.

AST · строки 138–141

```
140 Возвращает TimeMs >= 0.0
```

<a id="sym-272909"></a>

## URollbackBlackboard::EntryTimeStamp::Invalidate

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackBlackboard.h, строка 143 · function

```
void URollbackBlackboard::EntryTimeStamp::Invalidate()
```

AST · строки 143–147

```
145 Записывает в TimeMs значение -1.0
146 Записывает в Frame значение 0
```

<a id="sym-272910"></a>

## URollbackBlackboard::BlackboardEntryBase::BlackboardEntryBase

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackBlackboard.h, строка 161 · prototype

```
URollbackBlackboard::BlackboardEntryBase::BlackboardEntryBase()
```

Явное объявление · строки 161–161

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-272911"></a>

## URollbackBlackboard::BlackboardEntryBase::BlackboardEntryBase

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackBlackboard.h, строка 162 · prototype

```
UE_API URollbackBlackboard::BlackboardEntryBase::BlackboardEntryBase(const EntrySettings & InSettings,uint32 BufferSize,ERollbackBufferFlags BufferFlags)
```

[Разбор связанной реализации](symbols-0272.md#sym-271634)

<a id="sym-272912"></a>

## URollbackBlackboard::BlackboardEntryBase::~BlackboardEntryBase

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackBlackboard.h, строка 164 · function

```
URollbackBlackboard::BlackboardEntryBase::~BlackboardEntryBase()
```

AST · строки 164–166

```
165 Пустое тело функции.
```

<a id="sym-272913"></a>

## URollbackBlackboard::BlackboardEntryBase::OnSimulationFrameEnd

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackBlackboard.h, строка 168 · function

```
void URollbackBlackboard::BlackboardEntryBase::OnSimulationFrameEnd()
```

Выполняет присваивание ExternalIdx из InternalIdx. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 168–172

```
171 Записывает в ExternalIdx значение InternalIdx
```

<a id="sym-272914"></a>

## URollbackBlackboard::BlackboardEntryBase::RollBack

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackBlackboard.h, строка 175 · prototype

```
UE_API void URollbackBlackboard::BlackboardEntryBase::RollBack(uint32 NewPendingFrame)
```

[Разбор связанной реализации](symbols-0272.md#sym-271635)

Комментарий исходника

```
Note that NewPendingFrame means the frame that will now be re-simulated. So any existing entries with a Frame >= NewPendingFrame can be invalidated.
```

<a id="sym-272915"></a>

## URollbackBlackboard::BlackboardEntryBase::InvalidatePredictiveState

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackBlackboard.h, строка 177 · prototype

```
UE_API void URollbackBlackboard::BlackboardEntryBase::InvalidatePredictiveState()
```

[Разбор связанной реализации](symbols-0272.md#sym-271636)

<a id="sym-272916"></a>

## URollbackBlackboard::BlackboardEntryBase::ComputeBufferSize

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackBlackboard.h, строка 180 · prototype

```
UE_API uint32 URollbackBlackboard::BlackboardEntryBase::ComputeBufferSize(EBlackboardSizingPolicy InSizingPolicy,uint32 FixedBufferSize=-1)
```

[Разбор связанной реализации](symbols-0272.md#sym-271633)

<a id="sym-272917"></a>

## URollbackBlackboard::BlackboardEntryBase::CanReadEntryAtTime

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackBlackboard.h, строка 183 · prototype

```
UE_API bool URollbackBlackboard::BlackboardEntryBase::CanReadEntryAtTime(const EntryTimeStamp & ReaderTimeStamp,EEntryIndexType IndexType) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271638)

<a id="sym-272918"></a>

## URollbackBlackboard::BlackboardEntryBase::CanReadEntryAtTime

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackBlackboard.h, строка 184 · prototype

```
UE_API bool URollbackBlackboard::BlackboardEntryBase::CanReadEntryAtTime(const EntryTimeStamp & ReaderTimeStamp,const EntryTimeStamp & EntryTimeStamp) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271637)

<a id="sym-272919"></a>

## URollbackBlackboard::BlackboardEntryBase::ResetPredictiveElement

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackBlackboard.h, строка 186 · function

```
void URollbackBlackboard::BlackboardEntryBase::ResetPredictiveElement()
```

AST · строки 186–186

```
186 Пустое тело функции.
```

<a id="sym-272920"></a>

## URollbackBlackboard::BlackboardEntry::BlackboardEntry

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackBlackboard.h, строка 201 · prototype

```
URollbackBlackboard::BlackboardEntry::BlackboardEntry()
```

Явное объявление · строки 201–201

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-272921"></a>

## URollbackBlackboard::BlackboardEntry::BlackboardEntry

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackBlackboard.h, строка 206 · function

```
URollbackBlackboard::BlackboardEntry::BlackboardEntry(const EntrySettings & InSettings,uint32 InBufferSize,ERollbackBufferFlags InBufferFlags,const EntryT * OptionalInitialObj=nullptr)
```

AST · строки 206–220

```
207 Инициализирует — : BlackboardEntryBase(InSettings, InBufferSize, InBufferFlags) , EntryBuffer(InBufferSize, InBufferFlags), DefaultValue()
211 Если (OptionalInitialObj)
213   Цикл — for (uint32 i = 0; i < EntryBuffer.Capacity(); i++)
215     Записывает в EntryBuffer[i] значение *OptionalInitialObj
218   Записывает в DefaultValue значение *OptionalInitialObj
```

<a id="sym-272922"></a>

## URollbackBlackboard::BlackboardEntry::SetValueAtTime_External

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackBlackboard.h, строка 222 · function

```
void URollbackBlackboard::BlackboardEntry::SetValueAtTime_External(const EntryT & Value,const EntryTimeStamp & TimeStamp)
```

AST · строки 222–226

```
224 Записывает в EntryBuffer[ExternalIdx] значение Value
225 Записывает в Timestamps[ExternalIdx] значение TimeStamp
```

<a id="sym-272923"></a>

## URollbackBlackboard::BlackboardEntry::TryGetValueAtTime_External

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackBlackboard.h, строка 228 · function

```
bool URollbackBlackboard::BlackboardEntry::TryGetValueAtTime_External(const EntryTimeStamp & CurrentExternalTime,EntryT & ValueOut) const
```

AST · строки 228–237

```
230 Если (CanReadEntryAtTime(CurrentExternalTime, EEntryIndexType::External))
232   Записывает в ValueOut значение EntryBuffer[ExternalIdx]
233   Возвращает true
236 Возвращает false
```

<a id="sym-272924"></a>

## URollbackBlackboard::BlackboardEntry::TryGetRefAtTime_External

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackBlackboard.h, строка 240 · function

```
const EntryT * URollbackBlackboard::BlackboardEntry::TryGetRefAtTime_External(const EntryTimeStamp & CurrentExternalTime) const
```

AST · строки 240–248

```
242 Если (CanReadEntryAtTime(CurrentExternalTime, EEntryIndexType::External))
244   Возвращает &EntryBuffer[ExternalIdx]
247 Возвращает nullptr
```

<a id="sym-272925"></a>

## URollbackBlackboard::BlackboardEntry::TryGetValueAtTime_Internal

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackBlackboard.h, строка 250 · function

```
bool URollbackBlackboard::BlackboardEntry::TryGetValueAtTime_Internal(const EntryTimeStamp & InternalTime,EntryT & ValueOut) const
```

AST · строки 250–259

```
252 Если (CanReadEntryAtTime(InternalTime, EEntryIndexType::Internal))
254   Записывает в ValueOut значение EntryBuffer[InternalIdx]
255   Возвращает true
258 Возвращает false
```

<a id="sym-272926"></a>

## URollbackBlackboard::BlackboardEntry::TryGetRefAtTime_Internal

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackBlackboard.h, строка 261 · function

```
const EntryT * URollbackBlackboard::BlackboardEntry::TryGetRefAtTime_Internal(const EntryTimeStamp & InternalTime) const
```

AST · строки 261–269

```
263 Если (CanReadEntryAtTime(InternalTime, EEntryIndexType::Internal))
265   Возвращает &EntryBuffer[InternalIdx]
268 Возвращает nullptr
```

<a id="sym-272927"></a>

## URollbackBlackboard::BlackboardEntry::SetValueAtTime_Internal

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackBlackboard.h, строка 271 · function

```
void URollbackBlackboard::BlackboardEntry::SetValueAtTime_Internal(const EntryT & Value,const EntryTimeStamp & TimeStamp)
```

AST · строки 271–277

```
273 Записывает в InternalIdx значение ExternalIdx + 1
275 Записывает в EntryBuffer[InternalIdx] значение Value
276 Записывает в Timestamps[InternalIdx] значение TimeStamp
```

<a id="sym-272928"></a>

## URollbackBlackboard::BlackboardEntry::TryGetValueAtTime_Predictive

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackBlackboard.h, строка 279 · function

```
bool URollbackBlackboard::BlackboardEntry::TryGetValueAtTime_Predictive(const EntryTimeStamp & PredictiveReaderTime,EntryT & ValueOut) const
```

AST · строки 279–300

```
283 Объявляет — const bool bHasPredictiveValue = Timestamps.GetPredictiveElement().IsValid();
285 Если (bHasPredictiveValue)
287   Если (CanReadEntryAtTime(PredictiveReaderTime, EEntryIndexType::Predictive))
289     Записывает в ValueOut значение EntryBuffer.GetPredictiveElement()
290     Возвращает true
293 Иначе
296   Возвращает TryGetValueAtTime_External(PredictiveReaderTime, ValueOut)
299 Возвращает false
```

<a id="sym-272929"></a>

## URollbackBlackboard::BlackboardEntry::TryGetRefAtTime_Predictive

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackBlackboard.h, строка 302 · function

```
const EntryT * URollbackBlackboard::BlackboardEntry::TryGetRefAtTime_Predictive(const EntryTimeStamp & PredictiveReaderTime) const
```

AST · строки 302–322

```
306 Объявляет — const bool bHasPredictiveValue = Timestamps.GetPredictiveElement().IsValid();
308 Если (bHasPredictiveValue)
310   Если (CanReadEntryAtTime(PredictiveReaderTime, EEntryIndexType::Predictive))
312     Возвращает &EntryBuffer.GetPredictiveElement()
315 Иначе
318   Возвращает TryGetRefAtTime_External(PredictiveReaderTime)
321 Возвращает nullptr
```

<a id="sym-272930"></a>

## URollbackBlackboard::BlackboardEntry::SetValueAtTime_Predictive

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackBlackboard.h, строка 324 · function

```
void URollbackBlackboard::BlackboardEntry::SetValueAtTime_Predictive(const EntryT & Value,const EntryTimeStamp & TimeStamp)
```

AST · строки 324–329

```
327 Записывает в EntryBuffer.GetPredictiveElement() значение Value
328 Записывает в Timestamps.GetPredictiveElement() значение TimeStamp
```

<a id="sym-272931"></a>

## URollbackBlackboard::BlackboardEntry::ResetPredictiveElement

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackBlackboard.h, строка 331 · function

```
void URollbackBlackboard::BlackboardEntry::ResetPredictiveElement()
```

AST · строки 331–334

```
333 Записывает в EntryBuffer.GetPredictiveElement() значение DefaultValue
```

<a id="sym-272932"></a>

## URollbackBlackboard::CreateEntry

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackBlackboard.h, строка 347 · function

```
bool URollbackBlackboard::CreateEntry(FName EntryName,const EntrySettings & InSettings)
```

AST · строки 347–358

```
349 Если (EntryMap.Contains(EntryName))
351   Вызывает UE_LOGF(LogMover, Verbose, "Skipping attempt to create a new blackboard entry named %ls since it already exists. Policy settings from the first entry will be retained.", *EntryName.ToString())
352   Возвращает false
355 Объявляет — const uint32 BufferSize = BlackboardEntryBase::ComputeBufferSize(InSettings.SizingPolicy, InSettings.FixedSize);
356 Вызывает EntryMap.Emplace(EntryName, MakeUnique<BlackboardEntry<EntryT>>(InSettings, BufferSize, BufferFlags, nullptr))
357 Возвращает true
```

<a id="sym-272933"></a>

## URollbackBlackboard::HasEntry

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackBlackboard.h, строка 360 · function

```
bool URollbackBlackboard::HasEntry(FName EntryName) const
```

Возвращает результат EntryMap.Contains с аргументами EntryName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 360–363

```
362 Возвращает EntryMap.Contains(EntryName)
```

<a id="sym-272934"></a>

## URollbackBlackboard::TrySet_External

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackBlackboard.h, строка 368 · function

```
bool URollbackBlackboard::TrySet_External(FName ObjName,const EntryT & Obj)
```

AST · строки 368–379

```
372 Если (BlackboardEntry<EntryT>* Entry = static_cast<BlackboardEntry<EntryT>*>(FindEntry(ObjName)))
374   Вызывает Entry->SetValueAtTime_External(Obj, CurrentSimTimeStamp)
375   Возвращает true
378 Возвращает false
```

<a id="sym-272935"></a>

## URollbackBlackboard::TryGet_External

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackBlackboard.h, строка 384 · function

```
bool URollbackBlackboard::TryGet_External(FName ObjName,EntryT & OutFoundValue) const
```

AST · строки 384–392

```
386 Если (BlackboardEntry<EntryT>* Entry = static_cast<BlackboardEntry<EntryT>*>(FindEntry(ObjName)))
388   Возвращает Entry->TryGetValueAtTime_External(CurrentSimTimeStamp, OutFoundValue)
391 Возвращает false
```

<a id="sym-272936"></a>

## URollbackBlackboard::TryGetRef_External

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackBlackboard.h, строка 398 · function

```
const EntryT * URollbackBlackboard::TryGetRef_External(FName ObjName) const
```

AST · строки 398–406

```
400 Если (BlackboardEntry<EntryT>* Entry = static_cast<BlackboardEntry<EntryT>*>(FindEntry(ObjName)))
402   Возвращает Entry->TryGetRefAtTime_External(CurrentSimTimeStamp)
405 Возвращает nullptr
```

<a id="sym-272937"></a>

## URollbackBlackboard::TrySet_Internal

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackBlackboard.h, строка 411 · function

```
bool URollbackBlackboard::TrySet_Internal(FName ObjName,const EntryT & Obj)
```

AST · строки 411–423

```
413 Вызывает check((bIsSimulationInProgress && (InProgressSimFrameThreadId == FPlatformTLS::GetCurrentThreadId())) || (bIsRollbackInProgress && (InRollbackThreadId == FPlatformTLS::GetCurrentThreadId())))
416 Если (BlackboardEntry<EntryT>* Entry = static_cast<BlackboardEntry<EntryT>*>(FindEntry(ObjName)))
418   Вызывает Entry->SetValueAtTime_Internal(Obj, InProgressSimTimeStamp)
419   Возвращает true
422 Возвращает false
```

<a id="sym-272938"></a>

## URollbackBlackboard::TryGet_Internal

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackBlackboard.h, строка 426 · function

```
bool URollbackBlackboard::TryGet_Internal(FName ObjName,EntryT & OutFoundValue) const
```

AST · строки 426–437

```
428 Вызывает check((bIsSimulationInProgress && (InProgressSimFrameThreadId == FPlatformTLS::GetCurrentThreadId())) || (bIsRollbackInProgress && (InRollbackThreadId == FPlatformTLS::GetCurrentThreadId())))
431 Если (BlackboardEntry<EntryT>* Entry = static_cast<BlackboardEntry<EntryT>*>(FindEntry(ObjName)))
433   Возвращает Entry->TryGetValueAtTime_Internal(InProgressSimTimeStamp, OutFoundValue)
436 Возвращает false
```

<a id="sym-272939"></a>

## URollbackBlackboard::TryGetRef_Internal

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackBlackboard.h, строка 440 · function

```
const EntryT * URollbackBlackboard::TryGetRef_Internal(FName ObjName) const
```

AST · строки 440–451

```
442 Вызывает check((bIsSimulationInProgress && (InProgressSimFrameThreadId == FPlatformTLS::GetCurrentThreadId())) || (bIsRollbackInProgress && (InRollbackThreadId == FPlatformTLS::GetCurrentThreadId())))
445 Если (BlackboardEntry<EntryT>* Entry = static_cast<BlackboardEntry<EntryT>*>(FindEntry(ObjName)))
447   Возвращает Entry->TryGetRefAtTime_Internal(InProgressSimTimeStamp)
450 Возвращает nullptr
```

<a id="sym-272940"></a>

## URollbackBlackboard::TrySet_Predictive

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackBlackboard.h, строка 456 · function

```
bool URollbackBlackboard::TrySet_Predictive(FName ObjName,const EntryT & Obj)
```

AST · строки 456–467

```
458 Вызывает check(bIsPredictionInProgress && (InPredictionThreadId == FPlatformTLS::GetCurrentThreadId()))
460 Если (BlackboardEntry<EntryT>* Entry = static_cast<BlackboardEntry<EntryT>*>(FindEntry(ObjName)))
462   Вызывает Entry->SetValueAtTime_Predictive(Obj, InProgressSimTimeStamp)
463   Возвращает true
466 Возвращает false
```

<a id="sym-272941"></a>

## URollbackBlackboard::TryGet_Predictive

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackBlackboard.h, строка 470 · function

```
bool URollbackBlackboard::TryGet_Predictive(FName ObjName,EntryT & OutFoundValue) const
```

AST · строки 470–480

```
472 Вызывает check(bIsPredictionInProgress && (InPredictionThreadId == FPlatformTLS::GetCurrentThreadId()))
474 Если (BlackboardEntry<EntryT>* Entry = static_cast<BlackboardEntry<EntryT>*>(FindEntry(ObjName)))
476   Возвращает Entry->TryGetValueAtTime_Predictive(InProgressSimTimeStamp, OutFoundValue)
479 Возвращает false
```

<a id="sym-272942"></a>

## URollbackBlackboard::TryGetRef_Predictive

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackBlackboard.h, строка 483 · function

```
const EntryT * URollbackBlackboard::TryGetRef_Predictive(FName ObjName) const
```

AST · строки 483–493

```
485 Вызывает check(bIsPredictionInProgress && (InPredictionThreadId == FPlatformTLS::GetCurrentThreadId()))
487 Если (BlackboardEntry<EntryT>* Entry = static_cast<BlackboardEntry<EntryT>*>(FindEntry(ObjName)))
489   Возвращает Entry->TryGetRefAtTime_Predictive(InProgressSimTimeStamp)
492 Возвращает nullptr
```

<a id="sym-272943"></a>

## URollbackBlackboard::FindEntry

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackBlackboard.h, строка 497 · function

```
BlackboardEntryBase * URollbackBlackboard::FindEntry(FName EntryName) const
```

AST · строки 497–505

```
499 Если (const TUniquePtr<BlackboardEntryBase>* EntryPtr = EntryMap.Find(EntryName))
501   Возвращает EntryPtr->Get()
504 Возвращает nullptr
```

<a id="sym-272944"></a>

## URollbackBlackboard::BeginSimulationFrame

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackBlackboard.h, строка 511 · prototype

```
UE_API void URollbackBlackboard::BeginSimulationFrame(const FMoverTimeStep & PendingTimeStep)
```

[Разбор связанной реализации](symbols-0272.md#sym-271639)

Комментарий исходника

```
Begin/EndSimulationFrames: advances true simulation flow, regardless of whether this is resimulation or not. Calls will bookend a simulation frame.
```

<a id="sym-272945"></a>

## URollbackBlackboard::EndSimulationFrame

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackBlackboard.h, строка 512 · prototype

```
UE_API void URollbackBlackboard::EndSimulationFrame()
```

[Разбор связанной реализации](symbols-0272.md#sym-271640)

<a id="sym-272946"></a>

## URollbackBlackboard::BeginRollback

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackBlackboard.h, строка 515 · prototype

```
UE_API void URollbackBlackboard::BeginRollback(const FMoverTimeStep & NewBaseTimeStep)
```

[Разбор связанной реализации](symbols-0272.md#sym-271641)

Комментарий исходника

```
Begin/EndRollback: reverts the blackboard back to an older state. EndRollback will be called before any simulation frames are started (resim or not).
```

<a id="sym-272947"></a>

## URollbackBlackboard::EndRollback

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackBlackboard.h, строка 516 · prototype

```
UE_API void URollbackBlackboard::EndRollback()
```

[Разбор связанной реализации](symbols-0272.md#sym-271642)

<a id="sym-272948"></a>

## URollbackBlackboard::BeginPredictionFrame

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackBlackboard.h, строка 519 · prototype

```
UE_API void URollbackBlackboard::BeginPredictionFrame(const FMoverTimeStep & PendingTimeStep)
```

[Разбор связанной реализации](symbols-0272.md#sym-271643)

Комментарий исходника

```
BeginPredictionFrame/EndPrediction: this is for predictive simulation that is temporary and can't rollback. Note there may be multiple calls to BeginPredictionFrame before a single call to EndPrediction.
```

<a id="sym-272949"></a>

## URollbackBlackboard::EndPrediction

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackBlackboard.h, строка 520 · prototype

```
UE_API void URollbackBlackboard::EndPrediction()
```

[Разбор связанной реализации](symbols-0272.md#sym-271644)

<a id="sym-272950"></a>

## URollbackBlackboard::IsInSimulationThread

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackBlackboard.h, строка 523 · prototype

```
UE_API bool URollbackBlackboard::IsInSimulationThread() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271645)

<a id="sym-272951"></a>

## URollbackBlackboard::IsInPredictionThread

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackBlackboard.h, строка 524 · prototype

```
UE_API bool URollbackBlackboard::IsInPredictionThread() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271646)

<a id="sym-272952"></a>

## URollbackBlackboardLibrary::MakeEventEntrySettings

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackBlackboardLibrary.h, строка 31 · prototype

```
UE_API URollbackBlackboard::EntrySettings URollbackBlackboardLibrary::MakeEventEntrySettings(int32 MaxHistoryCount)
```

[Разбор связанной реализации](symbols-0272.md#sym-271647)

Комментарий исходника

```
An 'event' entry is good for data that is rarely authored each frame and may be useful for some time into the future.
These are commonly used to denote gameplay events that need to be referenced a short time later.
Examples: 
    - recording a jump apex's time & height, to be used upon landing to see how far a character fell
    - denoting a state like "was ducking" at the start of navigating under an obstacle, to be used later to restore the ducking behavior after clearing the obstacle
For MaxHistoryCount, consider how many times this entry might change during your worst-case prediction window, which is typically 1000 milliseconds or less.
```

<a id="sym-272953"></a>

## URollbackBlackboardLibrary::MakeSingleFrameEntrySettings

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackBlackboardLibrary.h, строка 38 · prototype

```
UE_API URollbackBlackboard::EntrySettings URollbackBlackboardLibrary::MakeSingleFrameEntrySettings()
```

[Разбор связанной реализации](symbols-0272.md#sym-271648)

Комментарий исходника

```
Single-frame entries are good for data that only needs to be communicated between different parts of the 
movement sim during the current frame and has no use beyond that.
Example: information about acceleration used in a mode's GenerateMove that you want to capture and include in the SyncState during SimulationTick
```

<a id="sym-272954"></a>

## URollbackBlackboardLibrary::MakeRollingEntrySettings

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackBlackboardLibrary.h, строка 46 · prototype

```
UE_API URollbackBlackboard::EntrySettings URollbackBlackboardLibrary::MakeRollingEntrySettings()
```

[Разбор связанной реализации](symbols-0272.md#sym-271649)

Комментарий исходника

```
A 'rolling' entry is good for data that changes every frame.
Examples:
    - a dynamic homing target location, or motion warping position, that is moving as we relate to it
    - information about animation state from an associated skeletal mesh
```

<a id="sym-272955"></a>

## FRollbackBlackboardExternalWrapper::FRollbackBlackboardExternalWrapper

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackBlackboardWrappers.h, строка 22 · prototype

```
UE_API FRollbackBlackboardExternalWrapper::FRollbackBlackboardExternalWrapper(URollbackBlackboard & InBlackboard)
```

[Разбор связанной реализации](symbols-0272.md#sym-271650)

<a id="sym-272956"></a>

## FRollbackBlackboardExternalWrapper::FRollbackBlackboardExternalWrapper

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackBlackboardWrappers.h, строка 23 · prototype

```
UE_API FRollbackBlackboardExternalWrapper::FRollbackBlackboardExternalWrapper(const FRollbackBlackboardExternalWrapper & Other)
```

[Разбор связанной реализации](symbols-0272.md#sym-271651)

<a id="sym-272957"></a>

## FRollbackBlackboardExternalWrapper::FRollbackBlackboardExternalWrapper

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackBlackboardWrappers.h, строка 25 · prototype

```
UE_API FRollbackBlackboardExternalWrapper::FRollbackBlackboardExternalWrapper()
```

[Разбор связанной реализации](symbols-0272.md#sym-271652)

Комментарий исходника

```
Default constructor exists only for reflection / BP support.  Typically constructed with a blackboard or as a copy.
```

<a id="sym-272958"></a>

## FRollbackBlackboardExternalWrapper::CreateEntry

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackBlackboardWrappers.h, строка 28 · function

```
bool FRollbackBlackboardExternalWrapper::CreateEntry(FName EntryName,const URollbackBlackboard::EntrySettings & InSettings)
```

AST · строки 28–36

```
30 Если (Blackboard == nullptr)
32   Возвращает false
35 Возвращает Blackboard->CreateEntry<EntryT>(EntryName, InSettings)
```

<a id="sym-272959"></a>

## FRollbackBlackboardExternalWrapper::HasEntry

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackBlackboardWrappers.h, строка 38 · function

```
bool FRollbackBlackboardExternalWrapper::HasEntry(FName EntryName) const
```

AST · строки 38–46

```
40 Если (Blackboard == nullptr)
42   Возвращает false
45 Возвращает Blackboard->HasEntry(EntryName)
```

<a id="sym-272960"></a>

## FRollbackBlackboardExternalWrapper::TrySet

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackBlackboardWrappers.h, строка 49 · function

```
bool FRollbackBlackboardExternalWrapper::TrySet(FName ObjName,const EntryT & Obj)
```

AST · строки 49–57

```
51 Если (Blackboard == nullptr)
53   Возвращает false
56 Возвращает Blackboard->TrySet_External<EntryT>(ObjName, Obj)
```

<a id="sym-272961"></a>

## FRollbackBlackboardExternalWrapper::TryGet

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackBlackboardWrappers.h, строка 60 · function

```
bool FRollbackBlackboardExternalWrapper::TryGet(FName ObjName,EntryT & OutFoundValue) const
```

AST · строки 60–68

```
62 Если (Blackboard == nullptr)
64   Возвращает false
67 Возвращает Blackboard->TryGet_External(ObjName, OutFoundValue)
```

<a id="sym-272962"></a>

## FRollbackBlackboardExternalWrapper::TryGetRef

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackBlackboardWrappers.h, строка 71 · function

```
const EntryT * FRollbackBlackboardExternalWrapper::TryGetRef(FName ObjName) const
```

AST · строки 71–79

```
73 Если (Blackboard == nullptr)
75   Возвращает false
78 Возвращает Blackboard->TryGetRef_External<EntryT>(ObjName)
```

<a id="sym-272963"></a>

## FRollbackBlackboardSimWrapper::FRollbackBlackboardSimWrapper

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackBlackboardWrappers.h, строка 101 · prototype

```
UE_API FRollbackBlackboardSimWrapper::FRollbackBlackboardSimWrapper(URollbackBlackboard & InBlackboard,bool bUsePredictiveMode=false)
```

[Разбор связанной реализации](symbols-0272.md#sym-271653)

<a id="sym-272964"></a>

## FRollbackBlackboardSimWrapper::FRollbackBlackboardSimWrapper

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackBlackboardWrappers.h, строка 102 · prototype

```
UE_API FRollbackBlackboardSimWrapper::FRollbackBlackboardSimWrapper(const FRollbackBlackboardSimWrapper & Other)
```

[Разбор связанной реализации](symbols-0272.md#sym-271654)

<a id="sym-272965"></a>

## FRollbackBlackboardSimWrapper::FRollbackBlackboardSimWrapper

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackBlackboardWrappers.h, строка 104 · prototype

```
UE_API FRollbackBlackboardSimWrapper::FRollbackBlackboardSimWrapper()
```

[Разбор связанной реализации](symbols-0272.md#sym-271655)

Комментарий исходника

```
Default constructor exists only for reflection / BP support. Typically constructed with a blackboard or as a copy.
```

<a id="sym-272966"></a>

## FRollbackBlackboardSimWrapper::CreateEntry

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackBlackboardWrappers.h, строка 107 · function

```
bool FRollbackBlackboardSimWrapper::CreateEntry(FName EntryName,const URollbackBlackboard::EntrySettings & InSettings)
```

AST · строки 107–115

```
109 Если (Blackboard == nullptr)
111   Возвращает false
114 Возвращает Blackboard->CreateEntry<EntryT>(EntryName, InSettings)
```

<a id="sym-272967"></a>

## FRollbackBlackboardSimWrapper::HasEntry

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackBlackboardWrappers.h, строка 117 · function

```
bool FRollbackBlackboardSimWrapper::HasEntry(FName EntryName) const
```

AST · строки 117–125

```
119 Если (Blackboard == nullptr)
121   Возвращает false
124 Возвращает Blackboard->HasEntry(EntryName)
```

<a id="sym-272968"></a>

## FRollbackBlackboardSimWrapper::TrySet

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackBlackboardWrappers.h, строка 128 · function

```
bool FRollbackBlackboardSimWrapper::TrySet(FName ObjName,const EntryT & Obj)
```

AST · строки 128–143

```
130 Если (Blackboard == nullptr)
132   Возвращает false
135 Если (bInPredictiveMode)
137   Возвращает Blackboard->TrySet_Predictive<EntryT>(ObjName, Obj)
139 Иначе
141   Возвращает Blackboard->TrySet_Internal<EntryT>(ObjName, Obj)
```

<a id="sym-272969"></a>

## FRollbackBlackboardSimWrapper::TryGet

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackBlackboardWrappers.h, строка 146 · function

```
bool FRollbackBlackboardSimWrapper::TryGet(FName ObjName,EntryT & OutFoundValue) const
```

AST · строки 146–161

```
148 Если (Blackboard == nullptr)
150   Возвращает false
153 Если (bInPredictiveMode)
155   Возвращает Blackboard->TryGet_Predictive(ObjName, OutFoundValue)
157 Иначе
159   Возвращает Blackboard->TryGet_Internal(ObjName, OutFoundValue)
```

<a id="sym-272970"></a>

## FRollbackBlackboardSimWrapper::TryGetRef

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackBlackboardWrappers.h, строка 164 · function

```
const EntryT * FRollbackBlackboardSimWrapper::TryGetRef(FName ObjName) const
```

AST · строки 164–179

```
166 Если (Blackboard == nullptr)
168   Возвращает false
171 Если (bInPredictiveMode)
173   Возвращает Blackboard->TryGetRef_Predictive<EntryT>(ObjName)
175 Иначе
177   Возвращает Blackboard->TryGetRef_Internal<EntryT>(ObjName)
```

<a id="sym-272971"></a>

## TRollbackCircularBuffer::TRollbackCircularBuffer

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackCircularBuffer.h, строка 35 · function

```
TRollbackCircularBuffer::TRollbackCircularBuffer(uint32 Capacity,ERollbackBufferFlags Flags)
```

AST · строки 35–54

```
37 Вызывает checkSlow(Capacity <= 0x8000000u)
39 Записывает в Capacity значение FMath::Max(Capacity, 1u)
41 Объявляет — uint32 NumElementsToAllocate = FMath::RoundUpToPowerOfTwo(Capacity);
42 Записывает в NonPredictedCapacity значение NumElementsToAllocate
45 Если ((Flags & ERollbackBufferFlags::Prediction) == ERollbackBufferFlags::Prediction)
47   Операция — ++NumElementsToAllocate
50 Вызывает check(NonPredictedCapacity <= NumElementsToAllocate)
52 Вызывает Elements.AddDefaulted(NumElementsToAllocate)
53 Записывает в IndexMask значение NonPredictedCapacity - 1
```

<a id="sym-272972"></a>

## TRollbackCircularBuffer::TRollbackCircularBuffer

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackCircularBuffer.h, строка 63 · function

```
TRollbackCircularBuffer::TRollbackCircularBuffer(uint32 Capacity,ERollbackBufferFlags Flags,const ElementType & InitialValue)
```

AST · строки 63–82

```
65 Вызывает checkSlow(Capacity <= 0x8000000u)
67 Записывает в Capacity значение FMath::Max(Capacity, 1u)
69 Объявляет — uint32 NumElementsToAllocate = FMath::RoundUpToPowerOfTwo(Capacity);
70 Записывает в NonPredictedCapacity значение NumElementsToAllocate
73 Если ((Flags & ERollbackBufferFlags::Prediction) == ERollbackBufferFlags::Prediction)
75   Операция — ++NumElementsToAllocate
78 Вызывает check(NonPredictedCapacity <= NumElementsToAllocate)
80 Вызывает Elements.Init(InitialValue, NumElementsToAllocate)
81 Записывает в IndexMask значение NonPredictedCapacity - 1
```

<a id="sym-272973"></a>

## TRollbackCircularBuffer::operator []

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackCircularBuffer.h, строка 91 · function

```
UE_FORCEINLINE_HINT ElementType & TRollbackCircularBuffer::operator [](uint32 Index)
```

Границы Ctags · строки 91–94

```
93 Возвращает Elements[Index & IndexMask]
```

<a id="sym-272974"></a>

## TRollbackCircularBuffer::GetPredictiveElement

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackCircularBuffer.h, строка 99 · function

```
UE_FORCEINLINE_HINT ElementType & TRollbackCircularBuffer::GetPredictiveElement()
```

Границы Ctags · строки 99–104

```
101 Вызывает check((uint32)Elements.Num() > NonPredictedCapacity)
103 Возвращает Elements[Elements.Num()-1]
```

<a id="sym-272975"></a>

## TRollbackCircularBuffer::operator []

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackCircularBuffer.h, строка 111 · function

```
UE_FORCEINLINE_HINT const ElementType & TRollbackCircularBuffer::operator [](uint32 Index) const
```

Границы Ctags · строки 111–114

```
113 Возвращает Elements[Index & IndexMask]
```

<a id="sym-272976"></a>

## TRollbackCircularBuffer::GetPredictiveElement

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackCircularBuffer.h, строка 120 · function

```
UE_FORCEINLINE_HINT const ElementType & TRollbackCircularBuffer::GetPredictiveElement() const
```

Границы Ctags · строки 120–125

```
122 Вызывает check((uint32)Elements.Num() > NonPredictedCapacity)
124 Возвращает Elements[Elements.Num() - 1]
```

<a id="sym-272977"></a>

## TRollbackCircularBuffer::Capacity

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackCircularBuffer.h, строка 134 · function

```
UE_FORCEINLINE_HINT uint32 TRollbackCircularBuffer::Capacity() const
```

AST · строки 134–137

```
136 Возвращает NonPredictedCapacity
```

<a id="sym-272978"></a>

## TRollbackCircularBuffer::GetNextIndex

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackCircularBuffer.h, строка 145 · function

```
UE_FORCEINLINE_HINT uint32 TRollbackCircularBuffer::GetNextIndex(uint32 CurrentIndex) const
```

AST · строки 145–148

```
147 Возвращает ((CurrentIndex + 1) & IndexMask)
```

<a id="sym-272979"></a>

## TRollbackCircularBuffer::GetPreviousIndex

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/RollbackCircularBuffer.h, строка 156 · function

```
UE_FORCEINLINE_HINT uint32 TRollbackCircularBuffer::GetPreviousIndex(uint32 CurrentIndex) const
```

AST · строки 156–159

```
158 Возвращает ((CurrentIndex - 1) & IndexMask)
```

<a id="sym-272980"></a>

## FWaterFlowSplineData::FWaterFlowSplineData

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/WaterMovementUtils.h, строка 74 · function

```
FWaterFlowSplineData::FWaterFlowSplineData()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 74–77

```
76 Вызывает Reset()
```

<a id="sym-272981"></a>

## FWaterFlowSplineData::IsValid

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/WaterMovementUtils.h, строка 96 · function

```
bool FWaterFlowSplineData::IsValid() const
```

Результат определяет оператор >= для левого операнда SplineInputKey и правого операнда 0.

AST · строки 96–96

```
96 Возвращает SplineInputKey >= 0
```

<a id="sym-272982"></a>

## FWaterFlowSplineData::Reset

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/WaterMovementUtils.h, строка 98 · function

```
void FWaterFlowSplineData::Reset()
```

AST · строки 98–116

```
100 Записывает в SplineInputKey значение -1.0f
101 Записывает в ImmersionDepth значение -1.0f
102 Записывает в ImmersionPercent значение 0.f
103 Записывает в WaterDepth значение 0.f
104 Записывает в WaterVelocityDepthMultiplier значение 1.0f
105 Записывает в WaveAttenuationFactor значение 1.0f
106 Записывает в WaveReferenceTime значение 0.0f
107 Записывает в RawWaterVelocity значение FVector::ZeroVector
108 Записывает в WaterVelocity значение FVector::ZeroVector
109 Записывает в PlayerRelativeVelocityToWater значение FVector::ZeroVector
110 Записывает в WaterSurfaceLocation значение FVector::ZeroVector
111 Записывает в WaterSurfaceNormal значение FVector::UpVector
112 Записывает в WaterSurfaceOffset значение FVector::ZeroVector
113 Записывает в WaterPlaneLocation значение FVector::ZeroVector
114 Записывает в WaterPlaneNormal значение FVector(0.0f, 0.0f, 1.0f)
115 Записывает в WaterBody значение nullptr
```

<a id="sym-272983"></a>

## FWaterCheckResult::FWaterCheckResult

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/WaterMovementUtils.h, строка 138 · function

```
FWaterCheckResult::FWaterCheckResult()
```

AST · строки 138–143

```
139 Инициализирует — : bSwimmableVolume(false) , HitResult(-1.f) , WaterSplineData()
142 Пустое тело функции.
```

<a id="sym-272984"></a>

## FWaterCheckResult::IsSwimmableVolume

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/WaterMovementUtils.h, строка 146 · function

```
bool FWaterCheckResult::IsSwimmableVolume() const
```

AST · строки 146–149

```
148 Возвращает bSwimmableVolume
```

<a id="sym-272985"></a>

## FWaterCheckResult::Clear

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/WaterMovementUtils.h, строка 151 · function

```
void FWaterCheckResult::Clear()
```

AST · строки 151–155

```
153 Записывает в bSwimmableVolume значение false
154 Вызывает HitResult.Reset(-1.f, false)
```

<a id="sym-272986"></a>

## UWaterMovementUtils::ComputeControlledWaterMove

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/WaterMovementUtils.h, строка 194 · prototype

```
UE_API FProposedMove UWaterMovementUtils::ComputeControlledWaterMove(const FWaterMoveParams & InParams)
```

[Разбор связанной реализации](symbols-0272.md#sym-271656)

Комментарий исходника

```
Generate a new movement based on move/orientation intents and the prior state for the swimming move
```

<a id="sym-272987"></a>

## UWaterMovementUtils::UpdateWaterSplineData

Plugins/Experimental/Mover/Source/Mover/Public/MoveLibrary/WaterMovementUtils.h, строка 198 · prototype

```
UE_API void UWaterMovementUtils::UpdateWaterSplineData(const FUpdateWaterSplineDataParams & UpdateWaterSplineDataParams,FWaterCheckResult & WaterCheckResult)
```

[Разбор связанной реализации](symbols-0272.md#sym-271657)

Комментарий исходника

```
Updates the water spline data used in calculated swimming movement
```

<a id="sym-272988"></a>

## IMovementSettingsInterface::GetDisplayName

Plugins/Experimental/Mover/Source/Mover/Public/MovementMode.h, строка 33 · prototype

```
FString IMovementSettingsInterface::GetDisplayName() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-272989"></a>

## UBaseMovementMode::GetWorld

Plugins/Experimental/Mover/Source/Mover/Public/MovementMode.h, строка 45 · prototype

```
UE_API UWorld * UBaseMovementMode::GetWorld() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271658)

<a id="sym-272990"></a>

## UBaseMovementMode::OnRegistered

Plugins/Experimental/Mover/Source/Mover/Public/MovementMode.h, строка 47 · prototype

```
UE_API void UBaseMovementMode::OnRegistered(const FName ModeName,const FMoverSimContext & SimContext)
```

[Разбор связанной реализации](symbols-0272.md#sym-271659)

<a id="sym-272991"></a>

## UBaseMovementMode::OnUnregistered

Plugins/Experimental/Mover/Source/Mover/Public/MovementMode.h, строка 48 · prototype

```
UE_API void UBaseMovementMode::OnUnregistered(const FMoverSimContext & SimContext)
```

[Разбор связанной реализации](symbols-0272.md#sym-271660)

<a id="sym-272992"></a>

## UBaseMovementMode::Activate

Plugins/Experimental/Mover/Source/Mover/Public/MovementMode.h, строка 51 · prototype

```
UE_API void UBaseMovementMode::Activate(const FMoverEventContext & Context,FName PrevModeName,const FMoverSimContext & SimContext,const FMoverTickStartData & StartState,FMoverSyncState * OutSyncState,FMoverAuxStateContext * OutAuxState)
```

[Разбор связанной реализации](symbols-0272.md#sym-271661)

Комментарий исходника

```
These functions are called immediately within the simulation. If using async movement, it may be on a worker thread and unsafe to perform some operations on external objects.
```

<a id="sym-272993"></a>

## UBaseMovementMode::Deactivate

Plugins/Experimental/Mover/Source/Mover/Public/MovementMode.h, строка 52 · prototype

```
UE_API void UBaseMovementMode::Deactivate(const FMoverEventContext & Context,FName NextModeName,const FMoverSimContext & SimContext)
```

[Разбор связанной реализации](symbols-0272.md#sym-271662)

<a id="sym-272994"></a>

## UBaseMovementMode::Activate_External

Plugins/Experimental/Mover/Source/Mover/Public/MovementMode.h, строка 56 · prototype

```
UE_API void UBaseMovementMode::Activate_External(const FMoverEventContext & Context)
```

[Разбор связанной реализации](symbols-0272.md#sym-271663)

Комментарий исходника

```
These functions are called when the sync state is changed on the game thread
and a new mode is activated/deactivated
```

<a id="sym-272995"></a>

## UBaseMovementMode::Deactivate_External

Plugins/Experimental/Mover/Source/Mover/Public/MovementMode.h, строка 57 · prototype

```
UE_API void UBaseMovementMode::Deactivate_External(const FMoverEventContext & Context)
```

[Разбор связанной реализации](symbols-0272.md#sym-271664)

<a id="sym-272996"></a>

## UBaseMovementMode::GenerateMove

Plugins/Experimental/Mover/Source/Mover/Public/MovementMode.h, строка 60 · prototype

```
UE_API void UBaseMovementMode::GenerateMove(const FMoverSimContext & SimContext,const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,FProposedMove & OutProposedMove) const
```

Явное объявление · строки 60–60

```
60 Событие UBaseMovementMode::GenerateMove допускает переопределение в Blueprint. Нативная точка реализации — GenerateMove_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0272.md#sym-271665)

<a id="sym-272997"></a>

## UBaseMovementMode::SimulationTick

Plugins/Experimental/Mover/Source/Mover/Public/MovementMode.h, строка 63 · prototype

```
UE_API void UBaseMovementMode::SimulationTick(const FSimulationTickParams & Params,FMoverTickEndData & OutputState)
```

Явное объявление · строки 63–63

```
63 Событие UBaseMovementMode::SimulationTick допускает переопределение в Blueprint. Нативная точка реализации — SimulationTick_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0272.md#sym-271666)

<a id="sym-272998"></a>

## UBaseMovementMode::K2_GetMoverComponent

Plugins/Experimental/Mover/Source/Mover/Public/MovementMode.h, строка 67 · prototype

```
UE_API UMoverComponent * UBaseMovementMode::K2_GetMoverComponent() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271667)

Комментарий исходника

```
Gets the MoverComponent that owns this movement mode
```

<a id="sym-272999"></a>

## UBaseMovementMode::GetMoverComponent

Plugins/Experimental/Mover/Source/Mover/Public/MovementMode.h, строка 73 · function

```
MoverT * UBaseMovementMode::GetMoverComponent() const
```

AST · строки 73–76

```
75 Возвращает Cast<MoverT>(GetOuter())
```

<a id="sym-273000"></a>

## UBaseMovementMode::GetMoverComponentChecked

Plugins/Experimental/Mover/Source/Mover/Public/MovementMode.h, строка 82 · function

```
MoverT & UBaseMovementMode::GetMoverComponentChecked() const
```

Границы Ctags · строки 82–85

```
84 Возвращает *CastChecked<MoverT>(GetOuter())
```

