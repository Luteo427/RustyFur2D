# Записи 1401001–1402000

[По модулям](README.md) · [Предыдущий том](symbols-1401.md) · [Следующий том](symbols-1403.md)

<a id="sym-1401001"></a>

## Chaos::FJointConstraintPhysicsProxy::BufferPhysicsResults

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/JointConstraintProxy.cpp, строка 46 · function

```
void Chaos::FJointConstraintPhysicsProxy::BufferPhysicsResults(FDirtyJointConstraintData & Buffer)
```

AST · строки 46–64

```
48 Вызывает Buffer.SetProxy(*this)
49 Если (Constraint_PT != nullptr && (Constraint_PT->IsValid() || Constraint_PT->IsConstraintBreaking() || Constraint_PT->IsDriveTargetChanged()))
51   Записывает в Buffer.OutputData.bIsBreaking значение Constraint_PT->IsConstraintBreaking()
52   Записывает в Buffer.OutputData.bIsBroken значение !Constraint_PT->IsConstraintEnabled()
53   Записывает в Buffer.OutputData.bIsViolating значение Constraint_PT->IsConstraintViolating()
54   Записывает в Buffer.OutputData.bDriveTargetChanged значение Constraint_PT->IsDriveTargetChanged()
55   Записывает в Buffer.OutputData.Force значение Constraint_PT->GetLinearImpulse()
56   Записывает в Buffer.OutputData.Torque значение Constraint_PT->GetAngularImpulse()
57   Записывает в Buffer.OutputData.LinearViolation значение Constraint_PT->GetLinearViolation()
58   Записывает в Buffer.OutputData.AngularViolation значение Constraint_PT->GetAngularViolation()
60   Вызывает Constraint_PT->ClearConstraintBreaking()
61   Вызывает Constraint_PT->ClearConstraintViolating()
62   Вызывает Constraint_PT->ClearDriveTargetChanged()
```

<a id="sym-1401002"></a>

## Chaos::FJointConstraintPhysicsProxy::PullFromPhysicsState

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/JointConstraintProxy.cpp, строка 67 · function

```
bool Chaos::FJointConstraintPhysicsProxy::PullFromPhysicsState(const FDirtyJointConstraintData & Buffer,const int32 SolverSyncTimestamp)
```

AST · строки 67–86

```
69 Если (Constraint_GT != nullptr && Constraint_GT->IsValid())
71   Если (Buffer.OutputData.bIsBreaking || Buffer.OutputData.bDriveTargetChanged)
73     Записывает в Constraint_GT->GetOutputData().bIsBreaking значение Buffer.OutputData.bIsBreaking
74     Записывает в Constraint_GT->GetOutputData().bIsBroken значение Buffer.OutputData.bIsBroken
75     Записывает в Constraint_GT->GetOutputData().bDriveTargetChanged значение Buffer.OutputData.bDriveTargetChanged
77   Записывает в Constraint_GT->GetOutputData().Force значение Buffer.OutputData.Force
78   Записывает в Constraint_GT->GetOutputData().Torque значение Buffer.OutputData.Torque
80   Записывает в Constraint_GT->GetOutputData().bIsViolating значение Buffer.OutputData.bIsViolating
81   Записывает в Constraint_GT->GetOutputData().LinearViolation значение Buffer.OutputData.LinearViolation
82   Записывает в Constraint_GT->GetOutputData().AngularViolation значение Buffer.OutputData.AngularViolation
85 Возвращает true
```

<a id="sym-1401003"></a>

## Chaos::FixConnectorTransformsForRoot

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/JointConstraintProxy.cpp, строка 89 · function

```
void Chaos::FixConnectorTransformsForRoot(const FParticlePair & OriginalHandles,const FParticlePair & RootHandles,TransformType & InOutTransformsToFix)
```

AST · строки 89–99

```
91 Цикл — for (int32 Index = 0; Index < 2; Index++)
93   Если (OriginalHandles[Index] && RootHandles[Index] && RootHandles[Index] != OriginalHandles[Index])
95     Объявляет — const FTransform TransformOffset = OriginalHandles[Index]->GetTransformXR().GetRelativeTransform(RootHandles[Index]->GetTransformXR());
96     Обновляет InOutTransformsToFix[Index] операцией *= с TransformOffset
```

<a id="sym-1401004"></a>

## Chaos::FJointConstraintPhysicsProxy::InitializeOnPhysicsThread

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/JointConstraintProxy.cpp, строка 101 · function

```
void Chaos::FJointConstraintPhysicsProxy::InitializeOnPhysicsThread(FPBDRigidsSolver * InSolver,FDirtyPropertiesManager & Manager,int32 DataIdx,FDirtyChaosProperties & RemoteData)
```

AST · строки 101–135

```
103 Объявляет — auto& Handles = InSolver->GetParticles().GetParticleHandles();
104 Если (Handles.Size())
106   Объявляет — auto& JointConstraints = InSolver->GetJointCombinedConstraints();
107   Если (const FPhysicsObjectPairProperty* BodyPairs = RemoteData.FindJointPhysicsObjects(Manager, DataIdx))
109     Объявляет — FParticlePair RootHandles { BodyPairs->PhysicsBodies[0]->GetRootParticle<Chaos::EThreadContext::Internal>(), BodyPairs->PhysicsBodies[1]->GetRootParticle<Chaos::EThreadContext::Internal>(), };
115     Если (RootHandles[0] && RootHandles[1])
117       Если (const FPBDJointSettings* SrcJointSettings = RemoteData.FindJointSettings(Manager, DataIdx))
119         Объявляет — FPBDJointSettings JointSettings = *SrcJointSettings;
123         Записывает в OriginalParticleHandles_PT значение { BodyPairs->PhysicsBodies[0]->GetParticle<Chaos::EThreadContext::Internal>(), BodyPairs->PhysicsBodies[1]->GetParticle<Chaos::EThreadContext::Internal>(), }
128         Вызывает FixConnectorTransformsForRoot(OriginalParticleHandles_PT, RootHandles, JointSettings.ConnectorTransforms)
130         Записывает в Constraint_PT значение InSolver->GetEvolution()->CreateJointConstraint(RootHandles, JointSettings)
```

<a id="sym-1401005"></a>

## Chaos::FJointConstraintPhysicsProxy::DestroyOnPhysicsThread

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/JointConstraintProxy.cpp, строка 137 · function

```
void Chaos::FJointConstraintPhysicsProxy::DestroyOnPhysicsThread(FPBDRigidsSolver * InSolver)
```

AST · строки 137–146

```
139 Если (Constraint_PT)
141   Вызывает InSolver->GetEvolution()->DestroyJointConstraint(Constraint_PT)
143   Записывает в Constraint_PT значение nullptr
144   Записывает в OriginalParticleHandles_PT значение { nullptr, nullptr }
```

<a id="sym-1401006"></a>

## Chaos::FJointConstraintPhysicsProxy::DestroyOnGameThread

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/JointConstraintProxy.cpp, строка 148 · function

```
void Chaos::FJointConstraintPhysicsProxy::DestroyOnGameThread()
```

AST · строки 148–152

```
150 Операция — delete Constraint_GT
151 Записывает в Constraint_GT значение nullptr
```

<a id="sym-1401007"></a>

## Chaos::FJointConstraintPhysicsProxy::PushStateOnGameThread

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/JointConstraintProxy.cpp, строка 155 · function

```
void Chaos::FJointConstraintPhysicsProxy::PushStateOnGameThread(FDirtyPropertiesManager & Manager,int32 DataIdx,FDirtyChaosProperties & RemoteData)
```

AST · строки 155–161

```
157 Если (Constraint_GT && Constraint_GT->IsValid())
159   Вызывает Constraint_GT->SyncRemoteData(Manager, DataIdx, RemoteData)
```

<a id="sym-1401008"></a>

## Chaos::FJointConstraintPhysicsProxy::PushStateOnPhysicsThread

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/JointConstraintProxy.cpp, строка 164 · function

```
void Chaos::FJointConstraintPhysicsProxy::PushStateOnPhysicsThread(FPBDRigidsSolver * InSolver,const FDirtyPropertiesManager & Manager,int32 DataIdx,const FDirtyChaosProperties & RemoteData)
```

AST · строки 164–180

```
166 Если (Constraint_PT && Constraint_PT->IsValid())
168   Если (const FPBDJointSettings* Data = RemoteData.FindJointSettings(Manager, DataIdx))
170     Объявляет — FPBDJointSettings JointSettingsToSet = *Data;
174     Вызывает FixConnectorTransformsForRoot(OriginalParticleHandles_PT, Constraint_PT->GetConstrainedParticles(), JointSettingsToSet.ConnectorTransforms)
177     Записывает в Constraint_PT значение InSolver->GetEvolution()->SetJointConstraintSettings(Constraint_PT, JointSettingsToSet)
```

<a id="sym-1401009"></a>

## ResetIndicesArray

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/PerSolverFieldSystem.cpp, строка 12 · function

```
void ResetIndicesArray(TArray<int32> & IndicesArray,int32 Size)
```

AST · строки 12–22

```
14 Если (IndicesArray.Num() != Size)
16   Вызывает IndicesArray.SetNum(Size)
17   Цикл — for (int32 i = 0; i < IndicesArray.Num(); ++i)
19     Записывает в IndicesArray[i] значение i
```

<a id="sym-1401010"></a>

## FPerSolverFieldSystem::FieldParameterUpdateInternal

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/PerSolverFieldSystem.cpp, строка 28 · function

```
void FPerSolverFieldSystem::FieldParameterUpdateInternal(Chaos::FPBDRigidsSolver * RigidSolver,Chaos::FPBDPositionConstraints & PositionTarget,TMap<int32,int32> & TargetedParticles,TArray<FFieldSystemCommand> & Commands,const bool IsTransient)
```

AST · строки 28–99

```
34 Вызывает SCOPE_CYCLE_COUNTER(STAT_ParamUpdateField_Object)
36 Объявляет — const int32 NumCommands = Commands.Num();
37 Если (NumCommands && RigidSolver)
39   Объявляет — TArray<int32> CommandsToRemove;
40   Вызывает CommandsToRemove.Reserve(NumCommands)
42   Объявляет — EFieldResolutionType PrevResolutionType = EFieldResolutionType::Field_Resolution_Max;
43   Объявляет — EFieldFilterType PrevFilterType = EFieldFilterType::Field_Filter_Max;
44   Объявляет — EFieldObjectType PrevObjectType = EFieldObjectType::Field_Object_Max;
45   Объявляет — EFieldPositionType PrevPositionType = EFieldPositionType::Field_Position_Max;
47   Цикл — for (int32 CommandIndex = 0; CommandIndex < NumCommands; CommandIndex++)
49     Объявляет — const FFieldSystemCommand& FieldCommand = Commands[CommandIndex];
50     Если (IsParameterFieldValid(FieldCommand))
52       Если (Chaos::BuildFieldSamplePoints(this, RigidSolver, FieldCommand, ExecutionDatas, PrevResolutionType, PrevFilterType, PrevObjectType, PrevPositionType))
54         Объявляет — const Chaos::FReal TimeSeconds = RigidSolver->GetSolverTime() - FieldCommand.TimeCreation;
56         Объявляет — FFieldContext FieldContext( ExecutionDatas, FieldCommand.MetaData, TimeSeconds);
61         Объявляет — TArray<Chaos::FGeometryParticleHandle*>& ParticleHandles = ExecutionDatas.ParticleHandles[(uint8)EFieldCommandHandlesType::InsideHandles];
63         Если (FieldCommand.RootNode->Type() == FFieldNodeBase::EFieldType::EField_Int32)
65           Объявляет — TArray<int32>& FinalResults = ExecutionDatas.IntegerResults[(uint8)EFieldCommandResultType::FinalResult];
66           Вызывает ResetResultsArray < int32 >(ExecutionDatas.SamplePositions.Num(), FinalResults, 0)
68           Вызывает Chaos::FieldIntegerParameterUpdate(RigidSolver, FieldCommand, ParticleHandles, FieldContext, PositionTarget, TargetedParticles, FinalResults)
71         Иначе
71           Если (FieldCommand.RootNode->Type() == FFieldNodeBase::EFieldType::EField_Float)
73             Объявляет — TArray<float>& FinalResults = ExecutionDatas.ScalarResults[(uint8)EFieldCommandResultType::FinalResult];
74             Вызывает ResetResultsArray < float >(ExecutionDatas.SamplePositions.Num(), FinalResults, 0.0)
76             Вызывает Chaos::FieldScalarParameterUpdate(RigidSolver, FieldCommand, ParticleHandles, FieldContext, PositionTarget, TargetedParticles, FinalResults)
79           Иначе
79             Если (FieldCommand.RootNode->Type() == FFieldNodeBase::EFieldType::EField_FVector)
81               Объявляет — TArray<FVector>& FinalResults = ExecutionDatas.VectorResults[(uint8)EFieldCommandResultType::FinalResult];
82               Вызывает ResetResultsArray < FVector >(ExecutionDatas.SamplePositions.Num(), FinalResults, FVector::ZeroVector)
84               Вызывает Chaos::FieldVectorParameterUpdate(RigidSolver, FieldCommand, ParticleHandles, FieldContext, PositionTarget, TargetedParticles, FinalResults)
88       Вызывает CommandsToRemove.Add(CommandIndex)
91   Если (IsTransient)
93     Цикл — for (int32 Index = CommandsToRemove.Num() - 1; Index >= 0; --Index)
95       Вызывает Commands.RemoveAt(CommandsToRemove[Index])
```

<a id="sym-1401011"></a>

## FPerSolverFieldSystem::FieldParameterUpdateCallback

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/PerSolverFieldSystem.cpp, строка 103 · function

```
void FPerSolverFieldSystem::FieldParameterUpdateCallback(Chaos::FPBDRigidsSolver * InSolver,Chaos::FPBDPositionConstraints & PositionTarget,TMap<int32,int32> & TargetedParticles)
```

AST · строки 103–113

```
108 Если (InSolver && !InSolver->IsShuttingDown())
110   Вызывает FieldParameterUpdateInternal(InSolver, PositionTarget, TargetedParticles, TransientCommands, true)
111   Вызывает FieldParameterUpdateInternal(InSolver, PositionTarget, TargetedParticles, PersistentCommands, false)
```

<a id="sym-1401012"></a>

## FPerSolverFieldSystem::FieldForcesUpdateInternal

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/PerSolverFieldSystem.cpp, строка 115 · function

```
void FPerSolverFieldSystem::FieldForcesUpdateInternal(Chaos::FPBDRigidsSolver * RigidSolver,TArray<FFieldSystemCommand> & Commands,const bool IsTransient)
```

AST · строки 115–169

```
119 Вызывает SCOPE_CYCLE_COUNTER(STAT_ForceUpdateField_Object)
121 Объявляет — const int32 NumCommands = Commands.Num();
122 Если (NumCommands && RigidSolver)
124   Объявляет — TArray<int32> CommandsToRemove;
125   Вызывает CommandsToRemove.Reserve(NumCommands)
127   Объявляет — EFieldResolutionType PrevResolutionType = EFieldResolutionType::Field_Resolution_Max;
128   Объявляет — EFieldFilterType PrevFilterType = EFieldFilterType::Field_Filter_Max;
129   Объявляет — EFieldObjectType PrevObjectType = EFieldObjectType::Field_Object_Max;
130   Объявляет — EFieldPositionType PrevPositionType = EFieldPositionType::Field_Position_Max;
132   Цикл — for (int32 CommandIndex = 0; CommandIndex < NumCommands; CommandIndex++)
134     Объявляет — const FFieldSystemCommand& FieldCommand = Commands[CommandIndex];
136     Если (IsForceFieldValid(FieldCommand))
138       Если (Chaos::BuildFieldSamplePoints(this, RigidSolver, FieldCommand, ExecutionDatas, PrevResolutionType, PrevFilterType, PrevObjectType, PrevPositionType))
140         Объявляет — const Chaos::FReal TimeSeconds = RigidSolver->GetSolverTime() - FieldCommand.TimeCreation;
142         Объявляет — FFieldContext FieldContext( ExecutionDatas, FieldCommand.MetaData, TimeSeconds);
147         Объявляет — TArray<Chaos::FGeometryParticleHandle*>& ParticleHandles = ExecutionDatas.ParticleHandles[(uint8)EFieldCommandHandlesType::InsideHandles];
149         Если (FieldCommand.RootNode->Type() == FFieldNodeBase::EFieldType::EField_FVector)
151           Объявляет — TArray<FVector>& FinalResults = ExecutionDatas.VectorResults[(uint8)EFieldCommandResultType::FinalResult];
152           Вызывает ResetResultsArray < FVector >(ExecutionDatas.SamplePositions.Num(), FinalResults, FVector::ZeroVector)
154           Вызывает Chaos::FieldVectorForceUpdate(RigidSolver, FieldCommand, ParticleHandles, FieldContext, FinalResults)
158       Вызывает CommandsToRemove.Add(CommandIndex)
161   Если (IsTransient)
163     Цикл — for (int32 Index = CommandsToRemove.Num() - 1; Index >= 0; --Index)
165       Вызывает Commands.RemoveAt(CommandsToRemove[Index])
```

<a id="sym-1401013"></a>

## FPerSolverFieldSystem::FieldForcesUpdateCallback

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/PerSolverFieldSystem.cpp, строка 171 · function

```
void FPerSolverFieldSystem::FieldForcesUpdateCallback(Chaos::FPBDRigidsSolver * InSolver)
```

AST · строки 171–179

```
174 Если (InSolver && !InSolver->IsShuttingDown())
176   Вызывает FieldForcesUpdateInternal(InSolver, TransientCommands, true)
177   Вызывает FieldForcesUpdateInternal(InSolver, PersistentCommands, false)
```

<a id="sym-1401014"></a>

## EvaluateImpulseField

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/PerSolverFieldSystem.cpp, строка 181 · function

```
void EvaluateImpulseField(const FFieldSystemCommand & FieldCommand,FFieldContext & FieldContext,TFieldArrayView<FVector> & ResultsView,TArray<FVector> & OutputImpulse)
```

AST · строки 181–209

```
187 Вызывает static_cast<const FFieldNode<FVector>*>(FieldCommand.RootNode.Get())->Evaluate(FieldContext, ResultsView)
188 Если (OutputImpulse.Num() == 0)
190   Вызывает OutputImpulse.SetNumZeroed(ResultsView.Num(), EAllowShrinking::No)
191   Перебор — for (const FFieldContextIndex& Index : FieldContext.GetEvaluatedSamples())
193     Если (Index.Sample < OutputImpulse.Num() && Index.Result < ResultsView.Num())
195       Записывает в OutputImpulse[Index.Sample] значение ResultsView[Index.Result]
199 Иначе
201   Перебор — for (const FFieldContextIndex& Index : FieldContext.GetEvaluatedSamples())
203     Если (Index.Sample < OutputImpulse.Num() && Index.Result < ResultsView.Num())
205       Обновляет OutputImpulse[Index.Sample] операцией += с ResultsView[Index.Result]
```

<a id="sym-1401015"></a>

## ComputeFieldRigidImpulseInternal

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/PerSolverFieldSystem.cpp, строка 211 · function

```
void ComputeFieldRigidImpulseInternal(FFieldExecutionDatas & ExecutionDatas,const Chaos::FReal SolverTime,TArray<FFieldSystemCommand> & Commands,const bool IsTransient)
```

AST · строки 211–284

```
216 Объявляет — const int32 NumCommands = Commands.Num();
217 Если (NumCommands)
219   Объявляет — TArray<int32> CommandsToRemove;
220   Вызывает CommandsToRemove.Reserve(NumCommands)
222   Цикл — for (int32 CommandIndex = 0; CommandIndex < NumCommands; CommandIndex++)
224     Объявляет — const FFieldSystemCommand& FieldCommand = Commands[CommandIndex];
226     Объявляет — EFieldObjectType ObjectType = EFieldObjectType::Field_Object_Max;
227     Если (FieldCommand.HasMetaData(FFieldSystemMetaData::EMetaType::ECommandData_Filter))
229       Записывает в ObjectType значение FieldCommand.GetMetaDataAs<FFieldSystemMetaDataFilter>(FFieldSystemMetaData::EMetaType::ECommandData_Filter)->ObjectType
232     Если ((ObjectType == EFieldObjectType::Field_Object_Character) || (ObjectType == EFieldObjectType::Field_Object_All) || (ObjectType == EFieldObjectType::Field_Object_Max))
234       Объявляет — const Chaos::FReal TimeSeconds = SolverTime - FieldCommand.TimeCreation;
236       Объявляет — FFieldContext FieldContext( ExecutionDatas, FieldCommand.MetaData, TimeSeconds);
241       Если (FieldCommand.RootNode->Type() == FFieldNodeBase::EFieldType::EField_FVector)
243         Объявляет — TArray<FVector>& FinalResults = ExecutionDatas.VectorResults[(uint8)EFieldCommandResultType::FinalResult];
244         Вызывает ResetResultsArray < FVector >(ExecutionDatas.SamplePositions.Num(), FinalResults, FVector::ZeroVector)
246         Объявляет — TFieldArrayView<FVector> ResultsView(FinalResults, 0, FinalResults.Num());
248         Если (FieldCommand.PhysicsType == EFieldPhysicsType::Field_LinearVelocity)
250           Вызывает SCOPE_CYCLE_COUNTER(STAT_ParamUpdateField_LinearVelocity)
252           Вызывает EvaluateImpulseField(FieldCommand, FieldContext, ResultsView, ExecutionDatas.FieldOutputs[(uint8)EFieldCommandOutputType::LinearVelocity])
254         Иначе
254           Если (FieldCommand.PhysicsType == EFieldPhysicsType::Field_LinearForce)
256             Вызывает SCOPE_CYCLE_COUNTER(STAT_ForceUpdateField_LinearForce)
258             Вызывает EvaluateImpulseField(FieldCommand, FieldContext, ResultsView, ExecutionDatas.FieldOutputs[(uint8)EFieldCommandOutputType::LinearForce])
260         Если (FieldCommand.PhysicsType == EFieldPhysicsType::Field_AngularVelociy)
262           Вызывает SCOPE_CYCLE_COUNTER(STAT_ParamUpdateField_AngularVelocity)
264           Вызывает EvaluateImpulseField(FieldCommand, FieldContext, ResultsView, ExecutionDatas.FieldOutputs[(uint8)EFieldCommandOutputType::AngularVelocity])
266         Иначе
266           Если (FieldCommand.PhysicsType == EFieldPhysicsType::Field_AngularTorque)
268             Вызывает SCOPE_CYCLE_COUNTER(STAT_ForceUpdateField_AngularTorque)
270             Вызывает EvaluateImpulseField(FieldCommand, FieldContext, ResultsView, ExecutionDatas.FieldOutputs[(uint8)EFieldCommandOutputType::AngularTorque])
274     Вызывает CommandsToRemove.Add(CommandIndex)
276   Если (IsTransient)
278     Цикл — for (int32 Index = CommandsToRemove.Num() - 1; Index >= 0; --Index)
280       Вызывает Commands.RemoveAt(CommandsToRemove[Index])
```

<a id="sym-1401016"></a>

## FPerSolverFieldSystem::ComputeFieldRigidImpulse

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/PerSolverFieldSystem.cpp, строка 286 · function

```
void FPerSolverFieldSystem::ComputeFieldRigidImpulse(const Chaos::FReal SolverTime)
```

AST · строки 286–299

```
289 Объявляет — static const TArray<EFieldCommandOutputType> EmptyTargets = { EFieldCommandOutputType::LinearVelocity, EFieldCommandOutputType::LinearForce, EFieldCommandOutputType::AngularVelocity, EFieldCommandOutputType::AngularTorque };
295 Вызывает EmptyResultsArrays <FVector> (EmptyTargets, ExecutionDatas.FieldOutputs)
297 Вызывает ComputeFieldRigidImpulseInternal(ExecutionDatas, SolverTime, TransientCommands, true)
298 Вызывает ComputeFieldRigidImpulseInternal(ExecutionDatas, SolverTime, PersistentCommands, false)
```

<a id="sym-1401017"></a>

## ComputeFieldLinearImpulseInternal

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/PerSolverFieldSystem.cpp, строка 301 · function

```
void ComputeFieldLinearImpulseInternal(FFieldExecutionDatas & ExecutionDatas,const Chaos::FReal SolverTime,TArray<FFieldSystemCommand> & Commands,const bool IsTransient)
```

AST · строки 301–362

```
306 Объявляет — const int32 NumCommands = Commands.Num();
307 Если (NumCommands)
309   Объявляет — TArray<int32> CommandsToRemove;
310   Вызывает CommandsToRemove.Reserve(NumCommands)
312   Цикл — for (int32 CommandIndex = 0; CommandIndex < NumCommands; CommandIndex++)
314     Объявляет — const FFieldSystemCommand& FieldCommand = Commands[CommandIndex];
316     Объявляет — EFieldObjectType ObjectType = EFieldObjectType::Field_Object_Max;
317     Если (FieldCommand.HasMetaData(FFieldSystemMetaData::EMetaType::ECommandData_Filter))
319       Записывает в ObjectType значение FieldCommand.GetMetaDataAs<FFieldSystemMetaDataFilter>(FFieldSystemMetaData::EMetaType::ECommandData_Filter)->ObjectType
322     Если ((ObjectType == EFieldObjectType::Field_Object_Cloth) || (ObjectType == EFieldObjectType::Field_Object_All) || (ObjectType == EFieldObjectType::Field_Object_Max))
324       Объявляет — const Chaos::FReal TimeSeconds = SolverTime - FieldCommand.TimeCreation;
326       Объявляет — FFieldContext FieldContext( ExecutionDatas, FieldCommand.MetaData, TimeSeconds);
331       Если (FieldCommand.RootNode->Type() == FFieldNodeBase::EFieldType::EField_FVector)
333         Объявляет — TArray<FVector>& FinalResults = ExecutionDatas.VectorResults[(uint8)EFieldCommandResultType::FinalResult];
334         Вызывает ResetResultsArray < FVector >(ExecutionDatas.SamplePositions.Num(), FinalResults, FVector::ZeroVector)
336         Объявляет — TFieldArrayView<FVector> ResultsView(FinalResults, 0, FinalResults.Num());
338         Если (FieldCommand.PhysicsType == EFieldPhysicsType::Field_LinearVelocity)
340           Вызывает SCOPE_CYCLE_COUNTER(STAT_ParamUpdateField_LinearVelocity)
342           Вызывает EvaluateImpulseField(FieldCommand, FieldContext, ResultsView, ExecutionDatas.FieldOutputs[(uint8)EFieldCommandOutputType::LinearVelocity])
344         Иначе
344           Если (FieldCommand.PhysicsType == EFieldPhysicsType::Field_LinearForce)
346             Вызывает SCOPE_CYCLE_COUNTER(STAT_ForceUpdateField_LinearForce)
348             Вызывает EvaluateImpulseField(FieldCommand, FieldContext, ResultsView, ExecutionDatas.FieldOutputs[(uint8)EFieldCommandOutputType::LinearForce])
352     Вызывает CommandsToRemove.Add(CommandIndex)
354   Если (IsTransient)
356     Цикл — for (int32 Index = CommandsToRemove.Num() - 1; Index >= 0; --Index)
358       Вызывает Commands.RemoveAt(CommandsToRemove[Index])
```

<a id="sym-1401018"></a>

## FPerSolverFieldSystem::ComputeFieldLinearImpulse

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/PerSolverFieldSystem.cpp, строка 364 · function

```
void FPerSolverFieldSystem::ComputeFieldLinearImpulse(const Chaos::FReal SolverTime)
```

AST · строки 364–373

```
366 Объявляет — static const TArray<EFieldCommandOutputType> EmptyTargets = { EFieldCommandOutputType::LinearVelocity, EFieldCommandOutputType::LinearForce };
369 Вызывает EmptyResultsArrays<FVector>(EmptyTargets, ExecutionDatas.FieldOutputs)
371 Вызывает ComputeFieldLinearImpulseInternal(ExecutionDatas, SolverTime, TransientCommands, true)
372 Вызывает ComputeFieldLinearImpulseInternal(ExecutionDatas, SolverTime, PersistentCommands, false)
```

<a id="sym-1401019"></a>

## FPerSolverFieldSystem::AddTransientCommand

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/PerSolverFieldSystem.cpp, строка 375 · function

```
void FPerSolverFieldSystem::AddTransientCommand(const FFieldSystemCommand & FieldCommand)
```

Передаёт управление TransientCommands.Add с аргументами FieldCommand. Сам вызов записан как отдельная инструкция.

AST · строки 375–378

```
377 Вызывает TransientCommands.Add(FieldCommand)
```

<a id="sym-1401020"></a>

## FPerSolverFieldSystem::AddPersistentCommand

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/PerSolverFieldSystem.cpp, строка 380 · function

```
void FPerSolverFieldSystem::AddPersistentCommand(const FFieldSystemCommand & FieldCommand)
```

Передаёт управление PersistentCommands.Add с аргументами FieldCommand. Сам вызов записан как отдельная инструкция.

AST · строки 380–383

```
382 Вызывает PersistentCommands.Add(FieldCommand)
```

<a id="sym-1401021"></a>

## FPerSolverFieldSystem::RemoveTransientCommand

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/PerSolverFieldSystem.cpp, строка 385 · function

```
void FPerSolverFieldSystem::RemoveTransientCommand(const FFieldSystemCommand & FieldCommand)
```

Передаёт управление TransientCommands.Remove с аргументами FieldCommand. Сам вызов записан как отдельная инструкция.

AST · строки 385–388

```
387 Вызывает TransientCommands.Remove(FieldCommand)
```

<a id="sym-1401022"></a>

## FPerSolverFieldSystem::RemovePersistentCommand

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/PerSolverFieldSystem.cpp, строка 390 · function

```
void FPerSolverFieldSystem::RemovePersistentCommand(const FFieldSystemCommand & FieldCommand)
```

Передаёт управление PersistentCommands.Remove с аргументами FieldCommand. Сам вызов записан как отдельная инструкция.

AST · строки 390–393

```
392 Вызывает PersistentCommands.Remove(FieldCommand)
```

<a id="sym-1401023"></a>

## AddClusterChildren

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/PerSolverFieldSystem.cpp, строка 396 · function

```
void AddClusterChildren(TArray<Chaos::FGeometryParticleHandle * > & Handles,const Chaos::FPBDRigidsSolver * RigidSolver,const Chaos::TPBDRigidClusteredParticleHandleImp<Chaos::FReal,3,false> * Clustered)
```

AST · строки 396–414

```
400 Операция — using FClusterMap = Chaos::FRigidClustering::FClusterMap;
401 Операция — using FParticleHandel = Chaos::TPBDRigidParticleHandle<Chaos::FReal, 3>;
403 Если (Clustered && Clustered->ClusterIds().NumChildren)
405   Объявляет — const FClusterMap& ClusterMap = RigidSolver->GetEvolution()->GetRigidClustering().GetChildrenMap();
406   Если (ClusterMap.Contains(Clustered->Handle()))
408     Перебор — for (FParticleHandel* Child : ClusterMap[Clustered->Handle()])
410       Вызывает Handles.Add(Child)
```

<a id="sym-1401024"></a>

## FPerSolverFieldSystem::GetRelevantParticleHandles

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/PerSolverFieldSystem.cpp, строка 416 · function

```
void FPerSolverFieldSystem::GetRelevantParticleHandles(TArray<Chaos::FGeometryParticleHandle * > & Handles,const Chaos::FPBDRigidsSolver * RigidSolver,const EFieldResolutionType ResolutionType)
```

AST · строки 416–461

```
421 Вызывает Handles.SetNum(0, EAllowShrinking::No)
422 Объявляет — const Chaos::FPBDRigidsSOAs& SolverParticles = RigidSolver->GetParticles();
424 Если (ResolutionType == EFieldResolutionType::Field_Resolution_Minimal)
426   Объявляет — const Chaos::TParticleView<Chaos::FGeometryParticles>& ParticleView = SolverParticles.GetNonDisabledView();
428   Вызывает Handles.Reserve(ParticleView.Num())
429   Цикл — for (Chaos::TParticleIterator<Chaos::FGeometryParticles> It = ParticleView.Begin(), ItEnd = ParticleView.End(); It != ItEnd; ++It)
432     Объявляет — const Chaos::TTransientGeometryParticleHandle<Chaos::FReal,3>* Handle = &(*It);
433     Вызывает Handles.Add(GetHandleHelper(const_cast<Chaos::TTransientGeometryParticleHandle<Chaos::FReal,3>*>(Handle)))
434     Вызывает AddClusterChildren(Handles, RigidSolver, It->CastToClustered())
437 Иначе
437   Если (ResolutionType == EFieldResolutionType::Field_Resolution_DisabledParents)
439     Объявляет — const auto& Clustering = RigidSolver->GetEvolution()->GetRigidClustering();
440     Объявляет — const auto& ClusterMap = Clustering.GetChildrenMap();
441     Вызывает Handles.Reserve(Clustering.GetTopLevelClusterParents().Num())
443     Перебор — for (Chaos::TPBDRigidClusteredParticleHandle<Chaos::FReal, 3> * TopLevelParent : Clustering.GetTopLevelClusterParents())
445       Вызывает Handles.Add(TopLevelParent)
448   Иначе
448     Если (ResolutionType == EFieldResolutionType::Field_Resolution_Maximum)
450       Объявляет — const Chaos::TParticleView<Chaos::FGeometryParticles>& ParticleView = SolverParticles.GetAllParticlesView();
452       Вызывает Handles.Reserve(ParticleView.Num())
454       Цикл — for (Chaos::TParticleIterator<Chaos::FGeometryParticles> It = ParticleView.Begin(), ItEnd = ParticleView.End(); It != ItEnd; ++It)
457         Объявляет — const Chaos::TTransientGeometryParticleHandle<Chaos::FReal,3>* Handle = &(*It);
458         Вызывает Handles.Add(GetHandleHelper(const_cast<Chaos::TTransientGeometryParticleHandle<Chaos::FReal,3>*>(Handle)))
```

<a id="sym-1401025"></a>

## ValidateParticle

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/PerSolverFieldSystem.cpp, строка 464 · function

```
bool ValidateParticle(const EFieldObjectType ObjectType,const ParticleHandleType & ParticleHandle)
```

AST · строки 464–473

```
466 Объявляет — using namespace Chaos;
467 Объявляет — const EParticleType ParticleType = ParticleHandle->GetParticleType();
468 Объявляет — const bool bIsDestructionParticle = (ParticleType == EParticleType::GeometryCollection || ParticleType == EParticleType::Clustered);
469 Возвращает (ObjectType == EFieldObjectType::Field_Object_All) || (ObjectType == EFieldObjectType::Field_Object_Max) || ((ObjectType == EFieldObjectType::Field_Object_Rigid) && !bIsDestructionParticle) || ((ObjectType == EFieldObjectType::Field_Object_Destruction) && bIsDestructionParticle)
```

<a id="sym-1401026"></a>

## FPerSolverFieldSystem::GetFilteredParticleHandles

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/PerSolverFieldSystem.cpp, строка 475 · function

```
void FPerSolverFieldSystem::GetFilteredParticleHandles(TArray<Chaos::FGeometryParticleHandle * > & Handles,const Chaos::FPBDRigidsSolver * RigidSolver,const EFieldFilterType FilterType,const EFieldObjectType ObjectType)
```

AST · строки 475–599

```
481 Вызывает Handles.SetNum(0, EAllowShrinking::No)
482 Объявляет — const Chaos::FPBDRigidsSOAs& SolverParticles = RigidSolver->GetParticles();
483 Если (FilterType == EFieldFilterType::Field_Filter_Dynamic)
485   Объявляет — const Chaos::TParticleView<Chaos::TPBDRigidParticles<Chaos::FReal, 3>>& ParticleView = SolverParticles.GetNonDisabledDynamicView();
487   Вызывает Handles.Reserve(ParticleView.Num())
489   Цикл — for (Chaos::TParticleIterator<Chaos::TPBDRigidParticles<Chaos::FReal, 3>> It = ParticleView.Begin(), ItEnd = ParticleView.End(); It != ItEnd; ++It)
492     Если (!It->Sleeping() && ValidateParticle(ObjectType, It))
494       Объявляет — const Chaos::TTransientGeometryParticleHandle<Chaos::FReal, 3>* Handle = &(*It);
495       Вызывает Handles.Add(GetHandleHelper(const_cast<Chaos::TTransientGeometryParticleHandle<Chaos::FReal, 3>*>(Handle)))
496       Вызывает AddClusterChildren(Handles, RigidSolver, It->CastToClustered())
500 Иначе
500   Если (FilterType == EFieldFilterType::Field_Filter_Static)
502     Объявляет — const Chaos::TParticleView<Chaos::FGeometryParticles>& ParticleView = SolverParticles.GetActiveStaticParticlesView();
504     Вызывает Handles.Reserve(ParticleView.Num())
506     Цикл — for (Chaos::TParticleIterator<Chaos::FGeometryParticles> It = ParticleView.Begin(), ItEnd = ParticleView.End(); It != ItEnd; ++It)
509       Если (ValidateParticle(ObjectType, It))
511         Объявляет — const Chaos::TTransientGeometryParticleHandle<Chaos::FReal, 3>* Handle = &(*It);
512         Вызывает Handles.Add(GetHandleHelper(const_cast<Chaos::TTransientGeometryParticleHandle<Chaos::FReal, 3>*>(Handle)))
516   Иначе
516     Если (FilterType == EFieldFilterType::Field_Filter_Kinematic)
518       Объявляет — const Chaos::TParticleView<Chaos::FKinematicGeometryParticles>& ParticleView = SolverParticles.GetActiveKinematicParticlesView();
520       Вызывает Handles.Reserve(ParticleView.Num())
522       Цикл — for (Chaos::TParticleIterator<Chaos::FKinematicGeometryParticles> It = ParticleView.Begin(), ItEnd = ParticleView.End(); It != ItEnd; ++It)
525         Если (ValidateParticle(ObjectType, It))
527           Объявляет — const Chaos::TTransientGeometryParticleHandle<Chaos::FReal, 3>* Handle = &(*It);
528           Вызывает Handles.Add(GetHandleHelper(const_cast<Chaos::TTransientGeometryParticleHandle<Chaos::FReal, 3>*>(Handle)))
532     Иначе
532       Если (FilterType == EFieldFilterType::Field_Filter_Sleeping)
534         Объявляет — const Chaos::TParticleView<Chaos::TPBDRigidParticles<Chaos::FReal, 3>>& ParticleView = SolverParticles.GetNonDisabledDynamicView();
536         Вызывает Handles.Reserve(ParticleView.Num())
538         Цикл — for (Chaos::TParticleIterator<Chaos::TPBDRigidParticles<Chaos::FReal, 3>> It = ParticleView.Begin(), ItEnd = ParticleView.End(); It != ItEnd; ++It)
541           Если (It->Sleeping() && ValidateParticle(ObjectType, It))
543             Объявляет — const Chaos::TTransientGeometryParticleHandle<Chaos::FReal, 3>* Handle = &(*It);
544             Вызывает Handles.Add(GetHandleHelper(const_cast<Chaos::TTransientGeometryParticleHandle<Chaos::FReal, 3>*>(Handle)))
548       Иначе
548         Если (FilterType == EFieldFilterType::Field_Filter_Disabled)
550           Объявляет — const Chaos::TParticleView<Chaos::FGeometryParticles>& ParticleView = SolverParticles.GetAllParticlesView();
552           Вызывает Handles.Reserve(ParticleView.Num())
554           Цикл — for (Chaos::TParticleIterator<Chaos::FGeometryParticles> It = ParticleView.Begin(), ItEnd = ParticleView.End(); It != ItEnd; ++It)
557             Объявляет — Chaos::TPBDRigidParticleHandleImp<Chaos::FReal, 3, false>* RigidHandle = It->CastToRigidParticle();
558             Если (RigidHandle && RigidHandle->Disabled() && ValidateParticle(ObjectType, RigidHandle))
560               Объявляет — const Chaos::TTransientGeometryParticleHandle<Chaos::FReal, 3>* Handle = &(*It);
561               Вызывает Handles.Add(GetHandleHelper(const_cast<Chaos::TTransientGeometryParticleHandle<Chaos::FReal, 3>*>(Handle)))
565         Иначе
565           Если (FilterType == EFieldFilterType::Field_Filter_DynamicAndSleeping)
567             Объявляет — const Chaos::TParticleView<Chaos::TPBDRigidParticles<Chaos::FReal, 3>>& ParticleView = SolverParticles.GetNonDisabledDynamicView();
569             Вызывает Handles.Reserve(ParticleView.Num())
571             Цикл — for (Chaos::TParticleIterator<Chaos::TPBDRigidParticles<Chaos::FReal, 3>> It = ParticleView.Begin(), ItEnd = ParticleView.End(); It != ItEnd; ++It)
574               Если (ValidateParticle(ObjectType, It))
576                 Объявляет — const Chaos::TTransientGeometryParticleHandle<Chaos::FReal, 3>* Handle = &(*It);
577                 Вызывает Handles.Add(GetHandleHelper(const_cast<Chaos::TTransientGeometryParticleHandle<Chaos::FReal, 3>*>(Handle)))
578                 Вызывает AddClusterChildren(Handles, RigidSolver, It->CastToClustered())
582           Иначе
582             Если (FilterType == EFieldFilterType::Field_Filter_All)
584               Объявляет — const Chaos::TParticleView<Chaos::FGeometryParticles>& ParticleView = SolverParticles.GetNonDisabledView();
586               Вызывает Handles.Reserve(ParticleView.Num())
588               Цикл — for (Chaos::TParticleIterator<Chaos::FGeometryParticles> It = ParticleView.Begin(), ItEnd = ParticleView.End(); It != ItEnd; ++It)
591                 Если (ValidateParticle(ObjectType, It))
593                   Объявляет — const Chaos::TTransientGeometryParticleHandle<Chaos::FReal, 3>* Handle = &(*It);
594                   Вызывает Handles.Add(GetHandleHelper(const_cast<Chaos::TTransientGeometryParticleHandle<Chaos::FReal, 3>*>(Handle)))
595                   Вызывает AddClusterChildren(Handles, RigidSolver, It->CastToClustered())
```

<a id="sym-1401027"></a>

## Chaos::FSingleParticlePhysicsProxy::FSingleParticlePhysicsProxy

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/SingleParticlePhysicsProxy.cpp, строка 43 · function

```
Chaos::FSingleParticlePhysicsProxy::FSingleParticlePhysicsProxy(TUniquePtr<PARTICLE_TYPE> && InParticle,FParticleHandle * InHandle,UObject * InOwner)
```

AST · строки 43–51

```
44 Инициализирует — : IPhysicsProxyBase(EPhysicsProxyType::SingleParticleProxy, InOwner, MakeShared<FSingleParticleProxyTimestamp>()) , Particle(MoveTemp(InParticle)) , Handle(InHandle)
48 Вызывает Particle->SetProxy(this)
49 Записывает в Reference значение FPhysicsObjectFactory::CreatePhysicsObject(this)
50 Записывает в InterpolationData значение MakeUnique<FProxyInterpolationBase>()
```

<a id="sym-1401028"></a>

## Chaos::FSingleParticlePhysicsProxy::~FSingleParticlePhysicsProxy

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/SingleParticlePhysicsProxy.cpp, строка 54 · function

```
Chaos::FSingleParticlePhysicsProxy::~FSingleParticlePhysicsProxy()
```

AST · строки 54–56

```
55 Пустое тело функции.
```

<a id="sym-1401029"></a>

## Chaos::PushToPhysicsStateImp

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/SingleParticlePhysicsProxy.cpp, строка 62 · function

```
void Chaos::PushToPhysicsStateImp(const Chaos::FDirtyPropertiesManager & Manager,Chaos::FGeometryParticleHandle * Handle,int32 DataIdx,const Chaos::FDirtyProxy & Dirty,Chaos::FShapeDirtyData * ShapesData,Chaos::FPBDRigidsSolver & Solver,bool bResimInitialized,Chaos::FReal ExternalDt)
```

AST с фрагментами · строки 62–236

```
64 Объявляет — using namespace Chaos;
65 Объявляет — constexpr bool bHasKinematicData = ParticleType != EParticleType::Static;
66 Объявляет — constexpr bool bHasDynamicData = ParticleType == EParticleType::Rigid;
67 Объявляет — auto KinematicHandle = bHasKinematicData ? static_cast<Chaos::FKinematicGeometryParticleHandle*>(Handle) : nullptr;
68 Объявляет — auto RigidHandle = bHasDynamicData ? static_cast<Chaos::FPBDRigidParticleHandle*>(Handle) : nullptr;
69 Объявляет — const FDirtyChaosProperties& ParticleData = Dirty.PropertyData;
70 Объявляет — FPBDRigidsEvolutionGBF& Evolution = *Solver.GetEvolution();
72 Объявляет — const FParticleNonFrequentData* NewNonFrequentData = ParticleData.FindNonFrequentData(Manager, DataIdx);
74 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
75   Объявляет — bool bIsMigrated = false;
76   Если (FSerializedDataBufferPtr PendingStateData = Dirty.Proxy && !Dirty.Proxy->IsInitialized() ? Solver.GetSerializer().PopPendingInternalSerializedStateForProxy(Dirty.Proxy) : nullptr)
80     Если (NewNonFrequentData)
82       Вызывает Handle->SetNonFrequentData(*NewNonFrequentData)
85     Вызывает Solver.GetSerializer().ApplySerializedStateToParticle(Handle, *PendingStateData)
87     Записывает в bIsMigrated значение true
91 Если (bResimInitialized)
93   Вызывает Evolution.EnableParticle(Handle)
97 Объявляет — auto NewXR = ParticleData.FindXR(Manager, DataIdx);
98 Объявляет — auto NewDynamicMiscData = ParticleData.FindDynamicMisc(Manager, DataIdx);
100 Если (NewXR)
105   Объявляет — const bool bIsTeleport = true;
106   Объявляет — bool bWakeUp = true;
107   Если (NewDynamicMiscData && NewDynamicMiscData->ObjectState() == EObjectStateType::Sleeping)
109     Записывает в bWakeUp значение false
112   Вызывает Evolution.SetParticleTransform(Handle, NewXR->X(), NewXR->R(), bIsTeleport, bWakeUp)
115 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
116   Если (!bIsMigrated)
116     Операция — 
119 Если (NewNonFrequentData)
122   Вызывает Evolution.InvalidateParticle(Handle)
124   Вызывает Handle->SetNonFrequentData(*NewNonFrequentData)
128 Объявляет — auto NewVelocities = bHasKinematicData ? ParticleData.FindVelocities(Manager, DataIdx) : nullptr;
129 Если (NewVelocities)
131   Вызывает Evolution.SetParticleVelocities(KinematicHandle, NewVelocities->V(), NewVelocities->W())
134 Объявляет — auto NewKinematicTargetGT = bHasKinematicData ? ParticleData.FindKinematicTarget(Manager, DataIdx) : nullptr;
135 Объявляет — bool bSkipDirtyParticle = false;
136 Если (NewKinematicTargetGT)
138   Записывает в bSkipDirtyParticle значение Evolution.SetParticleKinematicTarget(KinematicHandle, *NewKinematicTargetGT)
141 Если (NewXR || NewNonFrequentData || NewVelocities || NewKinematicTargetGT)
145   Объявляет — const bool bHasKinematicTarget = (NewKinematicTargetGT != nullptr) && (NewKinematicTargetGT->GetMode() == EKinematicTargetMode::Position);
146   Объявляет — const FRigidTransform3 WorldTransform = !bHasKinematicTarget ? FRigidTransform3(Handle->GetX(), Handle->GetR()) : NewKinematicTargetGT->GetTransform();
147   Вызывает Handle->UpdateWorldSpaceState(WorldTransform, FVec3(0))
151   Если (!bSkipDirtyParticle)
153     Вызывает Evolution.DirtyParticle(*Handle)
158 Если (bHasDynamicData)
160   Если (const FParticleMassProps* NewData = ParticleData.FindMassProps(Manager,DataIdx))
162     Вызывает Evolution.SetParticleMassProps(RigidHandle, *NewData)
165   Если (const FParticleDynamics* NewData = ParticleData.FindDynamics(Manager, DataIdx))
167     Вызывает Evolution.SetParticleDynamics(RigidHandle, *NewData)
170   Если (NewDynamicMiscData )
172     Вызывает Solver.SetParticleDynamicMisc(RigidHandle, *NewDynamicMiscData)
179 Объявляет — bool bUpdateCollisionData = false;
180 Объявляет — bool bHasCollision = false;
181 Объявляет — bool bHasMaterial = false;
182 Перебор — for(int32 ShapeDataIdx : Dirty.ShapeDataIndices)
184   Объявляет — const FShapeDirtyData& ShapeData = ShapesData[ShapeDataIdx];
185   Объявляет — const int32 ShapeIdx = ShapeData.GetShapeIdx();
187   Если (auto NewData = ShapeData.FindCollisionData(Manager, ShapeDataIdx))
189     Записывает в bUpdateCollisionData значение true
190     Вызывает Handle->ShapesArray()[ShapeIdx]->SetCollisionData(*NewData)
192     Объявляет — const FCollisionData& CollisionData = Handle->ShapesArray()[ShapeIdx]->GetCollisionData();
193     Обновляет bHasCollision операцией |= с CollisionData.HasCollisionData()
195   Если (auto NewData = ShapeData.FindMaterials(Manager, ShapeDataIdx))
197     Вызывает Handle->ShapesArray()[ShapeIdx]->SetMaterialData(*NewData)
198     Записывает в bHasMaterial значение true
203 Если (bHasMaterial || bUpdateCollisionData || NewNonFrequentData || bHasDynamicData)
205   Вызывает Evolution.ParticleMaterialChanged(Handle)
208 Если (bUpdateCollisionData && !ForceNoCollisionIntoSQ)
211   Если (!bHasCollision && Dirty.ShapeDataIndices.Num() != Handle->ShapesArray().Num())
213     Перебор — for (const TUniquePtr<FPerShapeData>& Shape : Handle->ShapesArray())
215       Объявляет — const FCollisionData& CollisionData = Shape->GetCollisionData();
216       Обновляет bHasCollision операцией |= с CollisionData.HasCollisionData()
218       Если (bHasCollision)
218         Выходит из ближайшего цикла или switch — break;
222   Вызывает Handle->SetHasCollision(bHasCollision)
224   Если (bHasCollision)
227     Вызывает Evolution.DestroyTransientConstraints(Handle)
229     Вызывает Evolution.DirtyParticle(*Handle)
231   Иначе
233     Вызывает Evolution.RemoveParticleFromAccelerationStructure(*Handle)
```

<a id="sym-1401030"></a>

## Chaos::FSingleParticlePhysicsProxy::PushToPhysicsState

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/SingleParticlePhysicsProxy.cpp, строка 242 · function

```
void Chaos::FSingleParticlePhysicsProxy::PushToPhysicsState(const Chaos::FDirtyPropertiesManager & Manager,int32 DataIdx,const Chaos::FDirtyProxy & Dirty,Chaos::FShapeDirtyData * ShapesData,Chaos::FReal ExternalDt)
```

AST · строки 242–256

```
244 Объявляет — using namespace Chaos;
245 Объявляет — FPBDRigidsSolver& RigidsSolver = *static_cast<FPBDRigidsSolver*>(Solver);
246 Объявляет — const int32 CurFrame = RigidsSolver.GetCurrentFrame();
247 Объявляет — const FRewindData* RewindData = RigidsSolver.GetRewindData();
248 Объявляет — const bool bResimInitialized = RewindData && RewindData->IsResim() && CurFrame == InitializedOnStep;
249 Выбор ветви — switch(Dirty.PropertyData.GetParticleBufferType())
251   Ветка EParticleType::Static
251     Вызывает PushToPhysicsStateImp<EParticleType::Static>(Manager, Handle, DataIdx, Dirty, ShapesData, RigidsSolver, bResimInitialized, ExternalDt)
251     Выходит из ближайшего цикла или switch — break;
252   Ветка EParticleType::Kinematic
252     Вызывает PushToPhysicsStateImp<EParticleType::Kinematic>(Manager, Handle, DataIdx, Dirty, ShapesData, RigidsSolver, bResimInitialized, ExternalDt)
252     Выходит из ближайшего цикла или switch — break;
253   Ветка EParticleType::Rigid
253     Вызывает PushToPhysicsStateImp<EParticleType::Rigid>(Manager, Handle, DataIdx, Dirty, ShapesData, RigidsSolver, bResimInitialized, ExternalDt)
253     Выходит из ближайшего цикла или switch — break;
254   Ветка default
254     Вызывает check(false)
```

<a id="sym-1401031"></a>

## Chaos::FSingleParticlePhysicsProxy::ClearAccumulatedData

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/SingleParticlePhysicsProxy.cpp, строка 258 · function

```
void Chaos::FSingleParticlePhysicsProxy::ClearAccumulatedData()
```

AST · строки 258–269

```
260 Если (auto Rigid = Particle->CastToRigidParticle())
262   Вызывает Rigid->ClearForces(false)
263   Вызывает Rigid->ClearTorques(false)
264   Вызывает Rigid->SetLinearImpulseVelocity(Chaos::FVec3(0), false)
265   Вызывает Rigid->SetAngularImpulseVelocity(Chaos::FVec3(0), false)
268 Вызывает Particle->ClearDirtyFlags()
```

<a id="sym-1401032"></a>

## Chaos::BufferPhysicsResultsImp

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/SingleParticlePhysicsProxy.cpp, строка 272 · function

```
void Chaos::BufferPhysicsResultsImp(Chaos::FDirtyRigidParticleData & PullData,T * Particle)
```

AST · строки 272–279

```
274 Записывает в PullData.X значение Particle->GetX()
275 Записывает в PullData.R значение Particle->GetR()
276 Записывает в PullData.V значение Particle->GetV()
277 Записывает в PullData.W значение Particle->GetW()
278 Записывает в PullData.ObjectState значение Particle->ObjectState()
```

<a id="sym-1401033"></a>

## Chaos::FSingleParticlePhysicsProxy::BufferPhysicsResults

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/SingleParticlePhysicsProxy.cpp, строка 281 · function

```
void Chaos::FSingleParticlePhysicsProxy::BufferPhysicsResults(Chaos::FDirtyRigidParticleData & PullData)
```

AST · строки 281–291

```
283 Объявляет — using namespace Chaos;
285 Объявляет — FPBDRigidParticleHandle* RigidHandle = Handle ? Handle->CastToRigidParticle() : nullptr;
286 Если (RigidHandle)
288   Вызывает PullData.SetProxy(*this)
289   Вызывает BufferPhysicsResultsImp(PullData, RigidHandle)
```

<a id="sym-1401034"></a>

## Chaos::FSingleParticlePhysicsProxy::BufferPhysicsResults_External

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/SingleParticlePhysicsProxy.cpp, строка 293 · function

```
void Chaos::FSingleParticlePhysicsProxy::BufferPhysicsResults_External(Chaos::FDirtyRigidParticleData & PullData)
```

AST · строки 293–300

```
295 Если (auto Rigid = Particle->CastToRigidParticle())
297   Вызывает PullData.SetProxy(*this)
298   Вызывает BufferPhysicsResultsImp(PullData, Rigid)
```

<a id="sym-1401035"></a>

## Chaos::ShouldUpdateTransformFromSimulation

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/SingleParticlePhysicsProxy.cpp, строка 302 · function

```
bool Chaos::ShouldUpdateTransformFromSimulation(const Chaos::FPBDRigidParticle & Rigid)
```

AST · строки 302–317

```
304 Если (Rigid.ObjectState() == Chaos::EObjectStateType::Kinematic)
306   Выбор ветви — switch (Chaos::SyncKinematicOnGameThread)
308     Ветка 0
309       Возвращает false
310     Ветка 1
311       Возвращает true
312     Ветка default
313       Возвращает Rigid.UpdateKinematicFromSimulation()
316 Возвращает true
```

<a id="sym-1401036"></a>

## Chaos::FSingleParticlePhysicsProxy::PullFromPhysicsState

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/SingleParticlePhysicsProxy.cpp, строка 319 · function

```
bool Chaos::FSingleParticlePhysicsProxy::PullFromPhysicsState(const Chaos::FDirtyRigidParticleData & PullData,int32 SolverSyncTimestamp,const Chaos::FDirtyRigidParticleData * NextPullData,const Chaos::FRealSingle * Alpha,const FDirtyRigidParticleReplicationErrorData * Error,const Chaos::FReal AsyncFixedTimeStep)
```

AST · строки 319–540

```
321 Объявляет — using namespace Chaos;
324 Объявляет — Chaos::FPBDRigidParticle* Rigid = Particle ? Particle->CastToRigidParticle() : nullptr;
325 Если (Rigid)
327   Объявляет — bool bNeedUpdateShapeBounds = bPullPhysicsStateForceUpdateBounds;
331   Объявляет — bool bUpdatePositionFromSimulation = ShouldUpdateTransformFromSimulation(*Rigid);
332   Объявляет — const FSingleParticleProxyTimestamp* ProxyTimestamp = PullData.GetTimestamp();
334   Объявляет — FProxyInterpolationBase* InterpData = GetInterpolationData();
335   Если (Error)
337     Если (RenderInterpolationCVars::bRenderInterpErrorVelocityCorrection)
339       Записывает в InterpData значение GetOrCreateErrorInterpolationData<FProxyInterpolationErrorVelocity>()
341     Иначе
343       Записывает в InterpData значение GetOrCreateErrorInterpolationData<FProxyInterpolationError>()
345     Вызывает check(InterpData)
348     Объявляет — const FReal ErrorDistanceSqr = Error->ErrorX.SizeSquared();
349     Объявляет — FReal ErrorCorrectionDuration = RenderInterpolationCVars::RenderInterpErrorCorrectionDuration;
350     Объявляет — FReal MaxErrorCorrection = RenderInterpolationCVars::RenderInterpMaximumErrorCorrectionBeforeSnapping;
351     Объявляет — FReal MaxErrorDesyncTime = RenderInterpolationCVars::RenderInterpMaximumErrorCorrectionDesyncTimeBeforeSnapping;
352     Если (FErrorInterpolationSettings * ErrorSettings = InterpData->GetErrorInterpolationSettings())
354       Записывает в ErrorCorrectionDuration значение ErrorSettings->ErrorCorrectionDuration
355       Записывает в MaxErrorCorrection значение ErrorSettings->MaximumErrorCorrectionBeforeSnapping
356       Записывает в MaxErrorDesyncTime значение ErrorSettings->MaximumErrorCorrectionDesyncTimeBeforeSnapping
358     Записывает в MaxErrorCorrection значение MaxErrorCorrection * MaxErrorCorrection
360     Объявляет — auto VelocitySnapLimitHelper = [ErrorDistanceSqr, MaxErrorDesyncTime](const FVec3& Velocity) -> const bool { if (MaxErrorDesyncTime <= 0.0) { return false; } return ErrorDistanceSqr < (Velocity * MaxErrorDesyncTime).SizeSquared(); };
370     Если (ErrorDistanceSqr < MaxErrorCorrection || VelocitySnapLimitHelper(Rigid->V()) || VelocitySnapLimitHelper(PullData.V) || (NextPullData && VelocitySnapLimitHelper(NextPullData->V)))
372       Объявляет — const int32 RenderInterpErrorCorrectionDurationTicks = FMath::FloorToInt32(ErrorCorrectionDuration / AsyncFixedTimeStep);
373       Вызывает InterpData->AccumulateErrorXR(Error->ErrorX, Error->ErrorR, SolverSyncTimestamp, RenderInterpErrorCorrectionDurationTicks)
375       Объявляет — const int32 RenderInterpErrorVelocitySmoothingDurationTicks = FMath::FloorToInt32(RenderInterpolationCVars::RenderInterpErrorVelocitySmoothingDuration / AsyncFixedTimeStep);
376       Вызывает InterpData->SetVelocitySmoothing(Rigid->V(), Rigid->X(), RenderInterpErrorVelocitySmoothingDurationTicks)
379   Объявляет — const bool bHasInterpolationData = InterpData != nullptr;
381   Если (NextPullData)
383     Объявляет — const Chaos::FRealSingle LerpAlpha = RenderInterpolationCVars::bSnapToLatest ? 1.0f : *Alpha;
385     Объявляет — auto LerpHelper = [SolverSyncTimestamp](const auto& Prev, const auto& OverwriteProperty) -> const auto* { //if overwrite is in the future, do nothing //if overwrite is on this step, we want to interpolate from overwrite to the result of the frame that consumed the overwrite //if overwrite is in the past, just do normal interpolation //this is nested because otherwise compiler can't figure out the type of nullptr with an auto return type return OverwriteProperty.Timestamp <= SolverSyncTimestamp ? (OverwriteProperty.Timestamp < SolverSyncTimestamp ? &Prev : &OverwriteProperty.Value) : nullptr; };
395     Если (bUpdatePositionFromSimulation)
397       Если (bHasInterpolationData)
399         Вызывает InterpData->UpdateError(SolverSyncTimestamp, AsyncFixedTimeStep)
402       Объявляет — const bool bIsReplicationErrorSmoothing = bHasInterpolationData ? InterpData->IsErrorSmoothing() : false;
403       Объявляет — bool DirectionalDecayPerformed = false;
405       Если (const FVec3* Prev = LerpHelper(PullData.X, ProxyTimestamp->OverWriteX))
407         Объявляет — FVec3 Target = FMath::Lerp(*Prev, NextPullData->X, LerpAlpha);
408         Если (bIsReplicationErrorSmoothing)
410           Записывает в DirectionalDecayPerformed значение InterpData->DirectionalDecay(NextPullData->X - *Prev, RenderInterpolationCVars::RenderInterpErrorDirectionalDecayMultiplier)
412           Обновляет Target операцией += с InterpData->GetErrorX(LerpAlpha)
414           Если (InterpData->IsErrorVelocitySmoothing())
416             Ветка препроцессора — #if CHAOS_DEBUG_DRAW
417               Если (RenderInterpolationCVars::bRenderInterpDebugDraw)
419                 Объявляет — const FVector ZOffset = FVector(0,0, RenderInterpolationCVars::RenderInterpDebugDrawZOffset);
420                 Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugDirectionalArrow(ZOffset + (Target - InterpData->GetErrorX(LerpAlpha)), ZOffset + Target, 1, FColor::Blue, false, 5.0f, 0, 0.5f)
421                 Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugDirectionalArrow(ZOffset + InterpData->GetErrorVelocitySmoothingX(LerpAlpha), ZOffset + Target, 1, FColor::Blue, false, 5.0f, 0, 0.5f)
422                 Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugBox(ZOffset + Target, FVector(2, 1, 1), Rigid->R(), FColor::Cyan, false, 5.f, 0, 0.25f)
426             Объявляет — const int32 RenderInterpErrorVelocitySmoothingDurationTicks = FMath::FloorToInt32(RenderInterpolationCVars::RenderInterpErrorVelocitySmoothingDuration / AsyncFixedTimeStep);
427             Записывает в Target значение FMath::Lerp(Target, InterpData->GetErrorVelocitySmoothingX(LerpAlpha), InterpData->GetErrorVelocitySmoothingAlpha(RenderInterpErrorVelocitySmoothingDurationTicks))
431         Вызывает Rigid->SetX(Target, false)
432         Записывает в bNeedUpdateShapeBounds значение true
435       Если (const FQuat* Prev = LerpHelper(PullData.R, ProxyTimestamp->OverWriteR))
437         Объявляет — FQuat Target = FMath::Lerp(*Prev, NextPullData->R, LerpAlpha);
438         Если (bIsReplicationErrorSmoothing)
440           Записывает в Target значение Target * InterpData->GetErrorR(LerpAlpha)
442         Вызывает Rigid->SetR(Target, false)
443         Записывает в bNeedUpdateShapeBounds значение true
446       Ветка препроцессора — #if CHAOS_DEBUG_DRAW
447         Если (RenderInterpolationCVars::bRenderInterpDebugDraw)
449           Объявляет — const FVector ZOffset = FVector(0, 0, RenderInterpolationCVars::RenderInterpDebugDrawZOffset);
450           Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugBox(ZOffset + NextPullData->X, FVector(2, 1, 1), NextPullData->R, FColor::Yellow, false, 5.f, 0, 0.5f)
451           Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugDirectionalArrow(ZOffset + PullData.X, ZOffset + NextPullData->X, 0.5f, FColor::Yellow, false, 5.0f, 0, 0.5f)
452           Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugBox(ZOffset + Rigid->X(), FVector(2, 1, 1), Rigid->R(), DirectionalDecayPerformed ? FColor::Cyan : FColor::Green, false, 5.f, 0, 0.5f)
454           Если (bIsReplicationErrorSmoothing)
456             Если (Error)
458               Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugBox(ZOffset + PullData.X, FVector(4, 2, 2), PullData.R, FColor::Red, false, 5.f, 0, 0.5f)
459               Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugDirectionalArrow(ZOffset + (PullData.X + Error->ErrorX), ZOffset + PullData.X, 1, FColor::Red, false, 5.0f, 0, 0.5f)
462             Если (InterpData->IsErrorVelocitySmoothing())
464               Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugBox(ZOffset + InterpData->GetErrorVelocitySmoothingX(LerpAlpha), FVector(2, 2, 2), Rigid->R(), FColor::Purple, false, 5.f, 0, 0.5f)
466             Иначе
468               Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugDirectionalArrow(ZOffset + (Rigid->X() - InterpData->GetErrorX(LerpAlpha)), ZOffset + Rigid->X(), 1, FColor::Blue, false, 5.0f, 0, 0.5f)
475     Если (const FVec3* Prev = LerpHelper(PullData.V, ProxyTimestamp->OverWriteV))
477       Объявляет — FVec3 Target = FMath::Lerp(*Prev, NextPullData->V, LerpAlpha);
478       Вызывает Rigid->SetV(Target, false)
481     Если (const FVec3* Prev = LerpHelper(PullData.W, ProxyTimestamp->OverWriteW))
483       Объявляет — FVec3 Target = FMath::Lerp(*Prev, NextPullData->W, LerpAlpha);
484       Вызывает Rigid->SetW(Target, false)
489     Если (ProxyTimestamp->ObjectStateTimestamp < SolverSyncTimestamp)
491       Вызывает Rigid->SetObjectState(PullData.ObjectState, true, /*bInvalidate=*/false)
493     Иначе
493       Если (ProxyTimestamp->ObjectStateTimestamp == SolverSyncTimestamp && LerpAlpha == 1.f)
497         Вызывает Rigid->SetObjectState(NextPullData->ObjectState, true, /*bInvalidate=*/false)
500   Иначе
502     Если (bUpdatePositionFromSimulation)
505       Если (SolverSyncTimestamp >= ProxyTimestamp->OverWriteX.Timestamp)
507         Вызывает Rigid->SetX(PullData.X, false)
508         Записывает в bNeedUpdateShapeBounds значение true
511       Если (SolverSyncTimestamp >= ProxyTimestamp->OverWriteR.Timestamp)
513         Вызывает Rigid->SetR(PullData.R, false)
514         Записывает в bNeedUpdateShapeBounds значение true
518     Если (SolverSyncTimestamp >= ProxyTimestamp->OverWriteV.Timestamp)
520       Вызывает Rigid->SetV(PullData.V, false)
523     Если (SolverSyncTimestamp >= ProxyTimestamp->OverWriteW.Timestamp)
525       Вызывает Rigid->SetW(PullData.W, false)
528     Если (SolverSyncTimestamp >= ProxyTimestamp->ObjectStateTimestamp)
530       Вызывает Rigid->SetObjectState(PullData.ObjectState, true, /*bInvalidate=*/false)
534   Если (bNeedUpdateShapeBounds)
536     Вызывает Rigid->UpdateShapeBounds()
539 Возвращает true
```

<a id="sym-1401037"></a>

## Chaos::FSingleParticlePhysicsProxy::PullFromPhysicsState::__anoned69061c0102

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/SingleParticlePhysicsProxy.cpp, строка 361 · function

```
const bool Chaos::FSingleParticlePhysicsProxy::PullFromPhysicsState::__anoned69061c0102(const FVec3& Velocity)
```

Лямбда AST · строки 361–367

```
360 Захват лямбды — [ErrorDistanceSqr, MaxErrorDesyncTime]
362 Если (MaxErrorDesyncTime <= 0.0)
364   Возвращает false
366 Возвращает ErrorDistanceSqr < (Velocity * MaxErrorDesyncTime).SizeSquared()
```

<a id="sym-1401038"></a>

## Chaos::FSingleParticlePhysicsProxy::PullFromPhysicsState::__anoned69061c0202

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/SingleParticlePhysicsProxy.cpp, строка 386 · function

```
const auto * Chaos::FSingleParticlePhysicsProxy::PullFromPhysicsState::__anoned69061c0202(const auto& Prev, const auto& OverwriteProperty)
```

Лямбда AST · строки 386–393

```
385 Захват лямбды — [SolverSyncTimestamp]
392 Возвращает OverwriteProperty.Timestamp <= SolverSyncTimestamp ? (OverwriteProperty.Timestamp < SolverSyncTimestamp ? &Prev : &OverwriteProperty.Value) : nullptr
```

<a id="sym-1401039"></a>

## Chaos::FSingleParticlePhysicsProxy::IsDirty

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/SingleParticlePhysicsProxy.cpp, строка 542 · function

```
bool Chaos::FSingleParticlePhysicsProxy::IsDirty()
```

Возвращает результат Particle->IsDirty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 542–545

```
544 Возвращает Particle->IsDirty()
```

<a id="sym-1401040"></a>

## Chaos::FSingleParticlePhysicsProxy::GetWakeEvent

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/SingleParticlePhysicsProxy.cpp, строка 547 · function

```
Chaos::EWakeEventEntry Chaos::FSingleParticlePhysicsProxy::GetWakeEvent() const
```

AST · строки 547–552

```
550 Объявляет — auto Rigid = Particle->CastToRigidParticle();
551 Возвращает Rigid ? Rigid->GetWakeEvent() : Chaos::EWakeEventEntry::None
```

<a id="sym-1401041"></a>

## Chaos::FSingleParticlePhysicsProxy::ClearEvents

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/SingleParticlePhysicsProxy.cpp, строка 554 · function

```
void Chaos::FSingleParticlePhysicsProxy::ClearEvents()
```

AST · строки 554–561

```
557 Если (auto Rigid = Particle->CastToRigidParticle())
559   Вызывает Rigid->ClearEvents()
```

<a id="sym-1401042"></a>

## Chaos::FRigidBodyHandle_External::SetShapeFilterData

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/SingleParticlePhysicsProxy.cpp, строка 563 · function

```
void Chaos::FRigidBodyHandle_External::SetShapeFilterData(int32 InShapeIndex,const Filter::FShapeFilterData & FilterData)
```

AST · строки 563–567

```
565 Вызывает VerifyContext()
566 Вызывает GetParticle_LowLevel()->SetShapeFilterData(InShapeIndex, FilterData)
```

<a id="sym-1401043"></a>

## Chaos::FRigidBodyHandle_External::SetShapeFilterInstanceData

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/SingleParticlePhysicsProxy.cpp, строка 569 · function

```
void Chaos::FRigidBodyHandle_External::SetShapeFilterInstanceData(int32 InShapeIndex,const Filter::FInstanceData & InstanceData)
```

AST · строки 569–573

```
571 Вызывает VerifyContext()
572 Вызывает GetParticle_LowLevel()->SetShapeFilterInstanceData(InShapeIndex, InstanceData)
```

<a id="sym-1401044"></a>

## FSkeletalMeshPhysicsProxy::FSkeletalMeshPhysicsProxy

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/SkeletalMeshPhysicsProxy.cpp, строка 10 · function

```
FSkeletalMeshPhysicsProxy::FSkeletalMeshPhysicsProxy(UObject * InOwner,const FInitFunc & InInitFunc)
```

AST · строки 10–13

```
11 Инициализирует — : Base(InOwner)
12 Пустое тело функции.
```

<a id="sym-1401045"></a>

## FSkeletalMeshPhysicsProxy::~FSkeletalMeshPhysicsProxy

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/SkeletalMeshPhysicsProxy.cpp, строка 15 · function

```
FSkeletalMeshPhysicsProxy::~FSkeletalMeshPhysicsProxy()
```

AST · строки 15–17

```
16 Пустое тело функции.
```

<a id="sym-1401046"></a>

## FSkeletalMeshPhysicsProxy::Initialize

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/SkeletalMeshPhysicsProxy.cpp, строка 19 · function

```
void FSkeletalMeshPhysicsProxy::Initialize()
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-1401047"></a>

## FSkeletalMeshPhysicsProxy::Reset

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/SkeletalMeshPhysicsProxy.cpp, строка 23 · function

```
void FSkeletalMeshPhysicsProxy::Reset()
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-1401048"></a>

## FSkeletalMeshPhysicsProxy::IsSimulating

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/SkeletalMeshPhysicsProxy.cpp, строка 27 · function

```
bool FSkeletalMeshPhysicsProxy::IsSimulating() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 27–30

```
29 Возвращает false
```

<a id="sym-1401049"></a>

## FSkeletalMeshPhysicsProxy::UpdateKinematicBodiesCallback

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/SkeletalMeshPhysicsProxy.cpp, строка 32 · function

```
void FSkeletalMeshPhysicsProxy::UpdateKinematicBodiesCallback(const FParticlesType & Particles,const float Dt,const float Time,FKinematicProxy & Proxy)
```

AST · строки 32–34

```
33 Пустое тело функции.
```

<a id="sym-1401050"></a>

## FSkeletalMeshPhysicsProxy::StartFrameCallback

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/SkeletalMeshPhysicsProxy.cpp, строка 36 · function

```
void FSkeletalMeshPhysicsProxy::StartFrameCallback(const float InDt,const float InTime)
```

AST · строки 36–38

```
37 Пустое тело функции.
```

<a id="sym-1401051"></a>

## FSkeletalMeshPhysicsProxy::EndFrameCallback

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/SkeletalMeshPhysicsProxy.cpp, строка 40 · function

```
void FSkeletalMeshPhysicsProxy::EndFrameCallback(const float InDt)
```

AST · строки 40–42

```
41 Пустое тело функции.
```

<a id="sym-1401052"></a>

## FSkeletalMeshPhysicsProxy::CreateRigidBodyCallback

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/SkeletalMeshPhysicsProxy.cpp, строка 44 · function

```
void FSkeletalMeshPhysicsProxy::CreateRigidBodyCallback(FParticlesType & Particles)
```

AST · строки 44–46

```
45 Пустое тело функции.
```

<a id="sym-1401053"></a>

## FSkeletalMeshPhysicsProxy::ParameterUpdateCallback

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/SkeletalMeshPhysicsProxy.cpp, строка 48 · function

```
void FSkeletalMeshPhysicsProxy::ParameterUpdateCallback(FParticlesType & InParticles,const float InTime)
```

AST · строки 48–49

```
49 Пустое тело функции.
```

<a id="sym-1401054"></a>

## FSkeletalMeshPhysicsProxy::DisableCollisionsCallback

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/SkeletalMeshPhysicsProxy.cpp, строка 51 · function

```
void FSkeletalMeshPhysicsProxy::DisableCollisionsCallback(TSet<TTuple<int32,int32>> & InPairs)
```

AST · строки 51–52

```
52 Пустое тело функции.
```

<a id="sym-1401055"></a>

## FSkeletalMeshPhysicsProxy::AddForceCallback

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/SkeletalMeshPhysicsProxy.cpp, строка 54 · function

```
void FSkeletalMeshPhysicsProxy::AddForceCallback(FParticlesType & InParticles,const float InDt,const int32 InIndex)
```

AST · строки 54–55

```
55 Пустое тело функции.
```

<a id="sym-1401056"></a>

## FSkeletalMeshPhysicsProxy::BindParticleCallbackMapping

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/SkeletalMeshPhysicsProxy.cpp, строка 57 · function

```
void FSkeletalMeshPhysicsProxy::BindParticleCallbackMapping(Chaos::TArrayCollectionArray<PhysicsProxyWrapper> & PhysicsProxyReverseMap,Chaos::TArrayCollectionArray<int32> & ParticleIDReverseMap)
```

AST · строки 57–59

```
58 Пустое тело функции.
```

<a id="sym-1401057"></a>

## FSkeletalMeshPhysicsProxy::SyncBeforeDestroy

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/SkeletalMeshPhysicsProxy.cpp, строка 61 · function

```
void FSkeletalMeshPhysicsProxy::SyncBeforeDestroy()
```

AST · строки 61–62

```
62 Пустое тело функции.
```

<a id="sym-1401058"></a>

## FSkeletalMeshPhysicsProxy::OnRemoveFromScene

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/SkeletalMeshPhysicsProxy.cpp, строка 64 · function

```
void FSkeletalMeshPhysicsProxy::OnRemoveFromScene()
```

AST · строки 64–66

```
65 Пустое тело функции.
```

<a id="sym-1401059"></a>

## FSkeletalMeshPhysicsProxy::BufferPhysicsResults

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/SkeletalMeshPhysicsProxy.cpp, строка 68 · function

```
void FSkeletalMeshPhysicsProxy::BufferPhysicsResults()
```

AST · строки 68–70

```
69 Пустое тело функции.
```

<a id="sym-1401060"></a>

## FSkeletalMeshPhysicsProxy::FlipBuffer

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/SkeletalMeshPhysicsProxy.cpp, строка 72 · function

```
void FSkeletalMeshPhysicsProxy::FlipBuffer()
```

AST · строки 72–74

```
73 Пустое тело функции.
```

<a id="sym-1401061"></a>

## FSkeletalMeshPhysicsProxy::PullFromPhysicsState

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/SkeletalMeshPhysicsProxy.cpp, строка 76 · function

```
bool FSkeletalMeshPhysicsProxy::PullFromPhysicsState(const int32 SolverSyncTimestamp)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 76–79

```
78 Возвращает true
```

<a id="sym-1401062"></a>

## FSkeletalMeshPhysicsProxy::CaptureInputs

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/SkeletalMeshPhysicsProxy.cpp, строка 81 · function

```
void FSkeletalMeshPhysicsProxy::CaptureInputs(const float Dt,const FInputFunc & InputFunc)
```

AST · строки 81–83

```
82 Пустое тело функции.
```

<a id="sym-1401063"></a>

## Chaos::FSolverCollisionEventFilter::Pass

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/SolverEventFilters.cpp, строка 12 · function

```
bool Chaos::FSolverCollisionEventFilter::Pass(const FCollidingData & InData) const
```

AST · строки 12–27

```
14 Объявляет — const FReal MinVelocitySquared = FMath::Square(Settings.MinSpeed);
15 Объявляет — const FReal MinImpulseSquared = FMath::Square(Settings.MinImpulse);
17 Если (Settings.MinMass > 0.0f && InData.Mass1 < Settings.MinMass && InData.Mass2 < Settings.MinMass)
18   Возвращает false
20 Если (Settings.MinSpeed > 0.0f && InData.Velocity1.SizeSquared() < MinVelocitySquared && InData.Velocity2.SizeSquared() < MinVelocitySquared)
21   Возвращает false
23 Если (Settings.MinImpulse > 0.0f && InData.AccumulatedImpulse.SizeSquared() < MinImpulseSquared)
24   Возвращает false
26 Возвращает true
```

<a id="sym-1401064"></a>

## Chaos::FSolverTrailingEventFilter::Pass

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/SolverEventFilters.cpp, строка 29 · function

```
bool Chaos::FSolverTrailingEventFilter::Pass(const FTrailingData & InData) const
```

AST · строки 29–49

```
31 Объявляет — const FReal MinSpeedThresholdSquared = Settings.MinSpeed * Settings.MinSpeed;
33 Если (Settings.MinMass > 0.0f && InData.Mass < Settings.MinMass)
34   Возвращает false
36 Если (Settings.MinSpeed > 0 && InData.Velocity.SizeSquared() < MinSpeedThresholdSquared)
37   Возвращает false
39 Если (Settings.MinVolume > 0)
41   Объявляет — FVec3 Extents = InData.BoundingBox.Extents();
42   Объявляет — FReal Volume = Extents[0] * Extents[1] * Extents[2];
44   Если (Volume < Settings.MinVolume)
45     Возвращает false
48 Возвращает true
```

<a id="sym-1401065"></a>

## Chaos::FSolverBreakingEventFilter::Pass

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/SolverEventFilters.cpp, строка 51 · function

```
bool Chaos::FSolverBreakingEventFilter::Pass(const FBreakingData & InData) const
```

AST · строки 51–71

```
53 Объявляет — const FReal MinSpeedThresholdSquared = Settings.MinSpeed * Settings.MinSpeed;
55 Если (Settings.MinMass > 0.0f && InData.Mass < Settings.MinMass)
56   Возвращает false
58 Если (Settings.MinSpeed > 0 && InData.Velocity.SizeSquared() < MinSpeedThresholdSquared)
59   Возвращает false
61 Если (Settings.MinVolume > 0)
63   Объявляет — FVec3 Extents = InData.BoundingBox.Extents();
64   Объявляет — FReal Volume = Extents[0] * Extents[1] * Extents[2];
66   Если (Volume < Settings.MinVolume)
67     Возвращает false
70 Возвращает true
```

<a id="sym-1401066"></a>

## Chaos::FSolverRemovalEventFilter::Pass

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/SolverEventFilters.cpp, строка 73 · function

```
bool Chaos::FSolverRemovalEventFilter::Pass(const FRemovalData & InData) const
```

AST · строки 73–88

```
75 Если (Settings.MinMass > 0.0f && InData.Mass < Settings.MinMass)
76   Возвращает false
78 Если (Settings.MinVolume > 0)
80   Объявляет — FVec3 Extents = InData.BoundingBox.Extents();
81   Объявляет — FReal Volume = Extents[0] * Extents[1] * Extents[2];
83   Если (Volume < Settings.MinVolume)
84     Возвращает false
87 Возвращает true
```

<a id="sym-1401067"></a>

## FStaticMeshPhysicsProxy::FStaticMeshPhysicsProxy

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/StaticMeshPhysicsObject.cpp, строка 15 · function

```
FStaticMeshPhysicsProxy::FStaticMeshPhysicsProxy(UObject * InOwner,FCallbackInitFunc InInitFunc,FSyncDynamicFunc InSyncFunc)
```

AST · строки 15–18

```
16 Инициализирует — : Base(InOwner)
17 Пустое тело функции.
```

<a id="sym-1401068"></a>

## FStaticMeshPhysicsProxy::Initialize

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/StaticMeshPhysicsObject.cpp, строка 20 · function

```
void FStaticMeshPhysicsProxy::Initialize()
```

AST · строки 20–22

```
21 Пустое тело функции.
```

<a id="sym-1401069"></a>

## FStaticMeshPhysicsProxy::Reset

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/StaticMeshPhysicsObject.cpp, строка 24 · function

```
void FStaticMeshPhysicsProxy::Reset()
```

AST · строки 24–26

```
25 Пустое тело функции.
```

<a id="sym-1401070"></a>

## FStaticMeshPhysicsProxy::BufferKinematicUpdate

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/StaticMeshPhysicsObject.cpp, строка 28 · function

```
void FStaticMeshPhysicsProxy::BufferKinematicUpdate(const FPhysicsProxyKinematicUpdate & InParamUpdate)
```

Границы Ctags · строки 28–30

```
29 Пустое тело функции.
```

<a id="sym-1401071"></a>

## FStaticMeshPhysicsProxy::IsSimulating

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/StaticMeshPhysicsObject.cpp, строка 32 · function

```
bool FStaticMeshPhysicsProxy::IsSimulating() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 32–35

```
34 Возвращает false
```

<a id="sym-1401072"></a>

## FStaticMeshPhysicsProxy::UpdateKinematicBodiesCallback

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/StaticMeshPhysicsObject.cpp, строка 37 · function

```
void FStaticMeshPhysicsProxy::UpdateKinematicBodiesCallback(const FParticlesType & Particles,const float Dt,const float Time,FKinematicProxy & Proxy)
```

AST · строки 37–39

```
38 Пустое тело функции.
```

<a id="sym-1401073"></a>

## FStaticMeshPhysicsProxy::StartFrameCallback

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/StaticMeshPhysicsObject.cpp, строка 41 · function

```
void FStaticMeshPhysicsProxy::StartFrameCallback(const float InDt,const float InTime)
```

AST · строки 41–44

```
42 Пустое тело функции.
```

<a id="sym-1401074"></a>

## FStaticMeshPhysicsProxy::EndFrameCallback

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/StaticMeshPhysicsObject.cpp, строка 46 · function

```
void FStaticMeshPhysicsProxy::EndFrameCallback(const float InDt)
```

AST · строки 46–48

```
47 Пустое тело функции.
```

<a id="sym-1401075"></a>

## FStaticMeshPhysicsProxy::BindParticleCallbackMapping

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/StaticMeshPhysicsObject.cpp, строка 50 · function

```
void FStaticMeshPhysicsProxy::BindParticleCallbackMapping(Chaos::TArrayCollectionArray<PhysicsProxyWrapper> & PhysicsProxyReverseMap,Chaos::TArrayCollectionArray<int32> & ParticleIDReverseMap)
```

AST · строки 50–52

```
51 Пустое тело функции.
```

<a id="sym-1401076"></a>

## FStaticMeshPhysicsProxy::CreateRigidBodyCallback

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/StaticMeshPhysicsObject.cpp, строка 54 · function

```
void FStaticMeshPhysicsProxy::CreateRigidBodyCallback(FParticlesType & Particles)
```

AST · строки 54–56

```
55 Пустое тело функции.
```

<a id="sym-1401077"></a>

## FStaticMeshPhysicsProxy::ParameterUpdateCallback

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/StaticMeshPhysicsObject.cpp, строка 58 · function

```
void FStaticMeshPhysicsProxy::ParameterUpdateCallback(FParticlesType & InParticles,const float InTime)
```

AST · строки 58–60

```
59 Пустое тело функции.
```

<a id="sym-1401078"></a>

## FStaticMeshPhysicsProxy::DisableCollisionsCallback

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/StaticMeshPhysicsObject.cpp, строка 62 · function

```
void FStaticMeshPhysicsProxy::DisableCollisionsCallback(TSet<TTuple<int32,int32>> & InPairs)
```

AST · строки 62–64

```
63 Пустое тело функции.
```

<a id="sym-1401079"></a>

## FStaticMeshPhysicsProxy::AddForceCallback

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/StaticMeshPhysicsObject.cpp, строка 66 · function

```
void FStaticMeshPhysicsProxy::AddForceCallback(FParticlesType & InParticles,const float InDt,const int32 InIndex)
```

AST · строки 66–68

```
67 Пустое тело функции.
```

<a id="sym-1401080"></a>

## FStaticMeshPhysicsProxy::OnRemoveFromScene

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/StaticMeshPhysicsObject.cpp, строка 70 · function

```
void FStaticMeshPhysicsProxy::OnRemoveFromScene()
```

AST · строки 70–72

```
71 Пустое тело функции.
```

<a id="sym-1401081"></a>

## FStaticMeshPhysicsProxy::BufferPhysicsResults

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/StaticMeshPhysicsObject.cpp, строка 74 · function

```
void FStaticMeshPhysicsProxy::BufferPhysicsResults()
```

AST · строки 74–76

```
75 Пустое тело функции.
```

<a id="sym-1401082"></a>

## FStaticMeshPhysicsProxy::FlipBuffer

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/StaticMeshPhysicsObject.cpp, строка 78 · function

```
void FStaticMeshPhysicsProxy::FlipBuffer()
```

AST · строки 78–80

```
79 Пустое тело функции.
```

<a id="sym-1401083"></a>

## FStaticMeshPhysicsProxy::PullFromPhysicsState

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/StaticMeshPhysicsObject.cpp, строка 82 · function

```
bool FStaticMeshPhysicsProxy::PullFromPhysicsState(const int32 SolverSyncTimestamp)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 82–85

```
84 Возвращает true
```

<a id="sym-1401084"></a>

## Chaos::FSuspensionConstraintPhysicsProxy::FSuspensionConstraintPhysicsProxy

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/SuspensionConstraintProxy.cpp, строка 21 · function

```
Chaos::FSuspensionConstraintPhysicsProxy::FSuspensionConstraintPhysicsProxy(FSuspensionConstraint * InConstraint,FPBDSuspensionConstraintHandle * InHandle,UObject * InOwner)
```

AST · строки 21–29

```
22 Инициализирует — : Base(EPhysicsProxyType::SuspensionConstraintType, InOwner, MakeShared<FProxyTimestampBase>()) , Constraint_GT(InConstraint) , Constraint_PT(InHandle) , bInitialized(false)
27 Вызывает check(Constraint_GT!=nullptr)
28 Вызывает Constraint_GT->SetProxy(this)
```

<a id="sym-1401085"></a>

## Chaos::FSuspensionConstraintPhysicsProxy::GetParticleHandleFromProxy

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/SuspensionConstraintProxy.cpp, строка 32 · function

```
TGeometryParticleHandle<FReal,3> * Chaos::FSuspensionConstraintPhysicsProxy::GetParticleHandleFromProxy(IPhysicsProxyBase * ProxyBase)
```

AST · строки 32–42

```
34 Если (ProxyBase)
36   Если (ProxyBase->GetType() == EPhysicsProxyType::SingleParticleProxy)
38     Возвращает ((FSingleParticlePhysicsProxy*)ProxyBase)->GetHandle_LowLevel()
41 Возвращает nullptr
```

<a id="sym-1401086"></a>

## Chaos::FSuspensionConstraintPhysicsProxy::InitializeOnPhysicsThread

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/SuspensionConstraintProxy.cpp, строка 44 · function

```
void Chaos::FSuspensionConstraintPhysicsProxy::InitializeOnPhysicsThread(FPBDRigidsSolver * InSolver,FDirtyPropertiesManager & Manager,int32 DataIdx,FDirtyChaosProperties & RemoteData)
```

AST · строки 44–67

```
46 Объявляет — auto& Handles = InSolver->GetParticles().GetParticleHandles();
47 Если (Handles.Size())
49   Объявляет — auto& SuspensionConstraints = InSolver->GetSuspensionConstraints();
50   Если (const FPhysicsObjectProperty* Body = RemoteData.FindSuspensionPhysicsObject(Manager, DataIdx))
52     Объявляет — FGeometryParticleHandle* Handle = Body->PhysicsBody->GetRootParticle<Chaos::EThreadContext::Internal>();
54     Если (Handle)
56       Объявляет — const FPBDSuspensionSettings* SuspensionSettings = RemoteData.FindSuspensionSettings(Manager, DataIdx);
57       Объявляет — const FSuspensionLocation* SuspensionLocation = RemoteData.FindSuspensionLocation(Manager, DataIdx);
59       Если (SuspensionSettings && SuspensionLocation)
61         Записывает в Constraint_PT значение SuspensionConstraints.AddConstraint(Handle, SuspensionLocation->Location, *SuspensionSettings)
62         Вызывает Handle->AddConstraintHandle(Constraint_PT)
```

<a id="sym-1401087"></a>

## Chaos::FSuspensionConstraintPhysicsProxy::PushStateOnGameThread

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/SuspensionConstraintProxy.cpp, строка 70 · function

```
void Chaos::FSuspensionConstraintPhysicsProxy::PushStateOnGameThread(FDirtyPropertiesManager & Manager,int32 DataIdx,FDirtyChaosProperties & RemoteData)
```

AST · строки 70–76

```
72 Если (Constraint_GT && Constraint_GT->IsValid())
74   Вызывает Constraint_GT->SyncRemoteData(Manager, DataIdx, RemoteData)
```

<a id="sym-1401088"></a>

## Chaos::FSuspensionConstraintPhysicsProxy::PushStateOnPhysicsThread

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/SuspensionConstraintProxy.cpp, строка 79 · function

```
void Chaos::FSuspensionConstraintPhysicsProxy::PushStateOnPhysicsThread(FPBDRigidsSolver * InSolver,const FDirtyPropertiesManager & Manager,int32 DataIdx,const FDirtyChaosProperties & RemoteData)
```

AST · строки 79–88

```
81 Если (Constraint_PT && Constraint_PT->IsValid())
83   Если (const FPBDSuspensionSettings* Data = RemoteData.FindSuspensionSettings(Manager, DataIdx))
85     Записывает в Constraint_PT->GetSettings() значение *Data
```

<a id="sym-1401089"></a>

## Chaos::FSuspensionConstraintPhysicsProxy::DestroyOnGameThread

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/SuspensionConstraintProxy.cpp, строка 91 · function

```
void Chaos::FSuspensionConstraintPhysicsProxy::DestroyOnGameThread()
```

AST · строки 91–98

```
93 Если (Constraint_GT)
95   Операция — delete Constraint_GT
96   Записывает в Constraint_GT значение nullptr
```

<a id="sym-1401090"></a>

## Chaos::FSuspensionConstraintPhysicsProxy::DestroyOnPhysicsThread

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/SuspensionConstraintProxy.cpp, строка 100 · function

```
void Chaos::FSuspensionConstraintPhysicsProxy::DestroyOnPhysicsThread(FPBDRigidsSolver * RBDSolver)
```

AST · строки 100–110

```
102 Если (Constraint_PT)
105   Вызывает RBDSolver->GetEvolution()->RemoveConstraintFromConstraintGraph(Constraint_PT)
106   Объявляет — auto& SuspensionConstraints = RBDSolver->GetSuspensionConstraints();
107   Вызывает SuspensionConstraints.RemoveConstraint(Constraint_PT->GetConstraintIndex())
108   Записывает в Constraint_PT значение nullptr
```

<a id="sym-1401091"></a>

## Chaos::FSuspensionConstraintPhysicsProxy::UpdateTargetOnPhysicsThread

Source/Runtime/Experimental/Chaos/Private/PhysicsProxy/SuspensionConstraintProxy.cpp, строка 112 · function

```
void Chaos::FSuspensionConstraintPhysicsProxy::UpdateTargetOnPhysicsThread(FPBDRigidsSolver * RBDSolver,const FVector & TargetPos,const IPhysicsProxyBase * GroundProxy,const FVector & Normal,bool Enabled)
```

AST · строки 112–132

```
114 Если (Constraint_PT && Constraint_PT->IsValid())
116   Объявляет — auto& SuspensionConstraints = RBDSolver->GetSuspensionConstraints();
117   Записывает в SuspensionConstraints.GetSettings(Constraint_PT->GetConstraintIndex()).Target значение TargetPos
118   Записывает в SuspensionConstraints.GetSettings(Constraint_PT->GetConstraintIndex()).Normal значение Normal
119   Записывает в SuspensionConstraints.GetSettings(Constraint_PT->GetConstraintIndex()).Enabled значение Enabled
121   Объявляет — FGeometryParticleHandle* GroundParticle = nullptr;
122   Если (GroundProxy)
124     Если (GroundProxy->GetType() == EPhysicsProxyType::SingleParticleProxy)
126       Записывает в GroundParticle значение ((FSingleParticlePhysicsProxy*)GroundProxy)->GetHandle_LowLevel()
130   Вызывает SuspensionConstraints.SetGroundParticle(Constraint_PT->GetConstraintIndex(), GroundParticle)
```

<a id="sym-1401092"></a>

## Chaos::FGeometryParticleStateBase::SyncSimWritablePropsFromSim

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 70 · function

```
void Chaos::FGeometryParticleStateBase::SyncSimWritablePropsFromSim(FDirtyPropData Manager,const TPBDRigidParticleHandle<FReal,3> & Rigid)
```

AST · строки 70–102

```
72 Объявляет — FDirtyChaosPropertyFlags Flags;
73 Вызывает Flags.MarkDirty(EChaosPropertyFlags::XR)
74 Вызывает Flags.MarkDirty(EChaosPropertyFlags::Velocities)
75 Вызывает Flags.MarkDirty(EChaosPropertyFlags::DynamicMisc)
76 Объявляет — FDirtyChaosProperties Dirty;
77 Вызывает Dirty.SetFlags(Flags)
79 Ветка препроцессора — #if 0
80   Вызывает ParticlePositionRotation.SyncRemoteData(Manager,Dirty,[&Rigid](auto& Data) { Data.CopyFrom(Rigid); })
85   Вызывает Velocities.SyncRemoteData(Manager,Dirty,[&Rigid](auto& Data) { Data.SetV(Rigid.PreV()); Data.SetW(Rigid.PreW()); })
91   Вызывает KinematicTarget.SyncRemoteData(Manager, Dirty, [&Rigid](auto& Data) { Data = Rigid.KinematicTarget(); })
96   Вызывает DynamicsMisc.SyncRemoteData(Manager, Dirty, [&Rigid](auto& Data) { Data.CopyFrom(Rigid); Data.SetObjectState(Rigid.PreObjectState()); //everything else is not writable by sim so must be the same })
```

<a id="sym-1401093"></a>

## Chaos::FGeometryParticleStateBase::SyncDirtyDynamics

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 104 · function

```
void Chaos::FGeometryParticleStateBase::SyncDirtyDynamics(FDirtyPropData & DestManager,const FDirtyChaosProperties & Dirty,const FConstDirtyPropData & SrcManager)
```

AST · строки 104–115

```
106 Ветка препроцессора — #if 0
107   Объявляет — FParticleDirtyData DirtyFlags;
108   Вызывает DirtyFlags.SetFlags(Dirty.GetFlags())
110   Вызывает Dynamics.SyncRemoteData(DestManager,DirtyFlags,[&Dirty,&SrcManager](auto& Data) { Data = Dirty.GetDynamics(*SrcManager.Ptr,SrcManager.DataIdx); })
```

<a id="sym-1401094"></a>

## Chaos::SimWritablePropsMayChange

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 117 · function

```
bool Chaos::SimWritablePropsMayChange(const TGeometryParticleHandle<FReal,3> & Handle)
```

AST · строки 117–121

```
119 Объявляет — const auto ObjectState = Handle.ObjectState();
120 Возвращает ObjectState == EObjectStateType::Dynamic || ObjectState == EObjectStateType::Sleeping
```

<a id="sym-1401095"></a>

## Chaos::FGeometryParticleStateBase::IsInSync

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 130 · function

```
bool Chaos::FGeometryParticleStateBase::IsInSync(const FGeometryParticleHandle & Handle,const FFrameAndPhase FrameAndPhase,const FDirtyPropertiesPool & Pool) const
```

AST · строки 130–186

```
132 Если (!ParticlePositionRotation.IsInSync(Handle, FrameAndPhase, Pool))
134   Возвращает false
137 Если (!NonFrequentData.IsInSync(Handle, FrameAndPhase, Pool))
139   Возвращает false
144 Если (auto Kinematic = Handle.CastToKinematicParticle())
146   Если (!Velocities.IsInSync(*Kinematic, FrameAndPhase, Pool))
148     Возвращает false
151   Если (!KinematicTarget.IsInSync(*Kinematic, FrameAndPhase, Pool))
153     Возвращает false
157 Если (auto Rigid = Handle.CastToRigidParticle())
159   Если (!bSkipDynamics)
161     Если (!Dynamics.IsInSync(*Rigid, FrameAndPhase, Pool))
163       Возвращает false
167   Если (!DynamicsMisc.IsInSync(*Rigid, FrameAndPhase, Pool))
169     Возвращает false
172   Если (!MassProps.IsInSync(*Rigid, FrameAndPhase, Pool))
174     Возвращает false
185 Возвращает true
```

<a id="sym-1401096"></a>

## Chaos::FJointStateBase::IsInSync

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 189 · function

```
bool Chaos::FJointStateBase::IsInSync(const FPBDJointConstraintHandle & Handle,const FFrameAndPhase FrameAndPhase,const FDirtyPropertiesPool & Pool) const
```

AST · строки 189–197

```
191 Если (!JointSettings.IsInSync(Handle, FrameAndPhase, Pool))
193   Возвращает false
196 Возвращает true
```

<a id="sym-1401097"></a>

## Chaos::CalculateNumFrames

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 203 · function

```
int32 Chaos::CalculateNumFrames(FPBDRigidsSolver * InSolver,int32 NumFrames)
```

AST · строки 203–210

```
205 Если (ensure(InSolver) && NumFrames <= 0 && InSolver->GetAsyncDeltaTime() > UE_SMALL_NUMBER)
207   Записывает в NumFrames значение FMath::Max<int32>(1, FMath::CeilToInt32((0.001f * FPBDRigidsSolver::GetPhysicsHistoryTimeLength()) / InSolver->GetAsyncDeltaTime()))
209 Возвращает NumFrames
```

<a id="sym-1401098"></a>

## Chaos::FRewindData::FRewindData

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 212 · function

```
Chaos::FRewindData::FRewindData(FPBDRigidsSolver * InSolver,int32 NumFrames,bool InRewindDataOptimization,int32 InCurrentFrame)
```

AST · строки 212–232

```
213 Инициализирует — : Managers(CalculateNumFrames(InSolver, NumFrames) + 1) , Solver(InSolver) , CurFrame(InCurrentFrame) , LatestFrame(InCurrentFrame) , FramesSaved(0) , DataIdxOffset(0) , bNeedsSave(false) , bRewindDataOptimization(InRewindDataOptimization) , LatestTargetFrame(0) , AllowResizingFromTickTrate(false)
224 Если (NumFrames <= 0 && Solver)
226   Записывает в AllowResizingFromTickTrate значение true
227   Записывает в InitializedDeltaTime значение Solver->GetAsyncDeltaTime()
230 Записывает в ResimClampedFrames значение Managers.Capacity()
231 Вызывает RegisterEvolutionCallbacks()
```

<a id="sym-1401099"></a>

## Chaos::FRewindData::FRewindData

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 234 · function

```
Chaos::FRewindData::FRewindData(FPBDRigidsSolver * InSolver,int32 NumFrames,int32 InCurrentFrame)
```

AST · строки 234–254

```
235 Инициализирует — : Managers(CalculateNumFrames(InSolver, NumFrames) + 1) , Solver(InSolver) , CurFrame(InCurrentFrame) , LatestFrame(InCurrentFrame) , FramesSaved(0) , DataIdxOffset(0) , bNeedsSave(false) , bRewindDataOptimization(bCVarRewindDataOptimization) , LatestTargetFrame(0) , AllowResizingFromTickTrate(false)
246 Если (NumFrames <= 0 && Solver)
248   Записывает в AllowResizingFromTickTrate значение true
249   Записывает в InitializedDeltaTime значение Solver->GetAsyncDeltaTime()
252 Записывает в ResimClampedFrames значение Managers.Capacity()
253 Вызывает RegisterEvolutionCallbacks()
```

<a id="sym-1401100"></a>

## Chaos::FRewindData::Init

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 256 · function

```
void Chaos::FRewindData::Init(FPBDRigidsSolver * InSolver,int32 NumFrames,bool InRewindDataOptimization,int32 InCurrentFrame)
```

AST · строки 256–275

```
258 Записывает в Solver значение InSolver
259 Записывает в CurFrame значение InCurrentFrame
260 Записывает в LatestFrame значение InCurrentFrame
261 Записывает в bRewindDataOptimization значение InRewindDataOptimization
262 Записывает в LatestTargetFrame значение 0
263 Записывает в AllowResizingFromTickTrate значение false
265 Если (NumFrames <= 0 && Solver)
267   Записывает в AllowResizingFromTickTrate значение true
268   Записывает в InitializedDeltaTime значение Solver->GetAsyncDeltaTime()
271 Записывает в Managers значение TCircularBuffer<FFrameManagerInfo>(CalculateNumFrames(InSolver, NumFrames) + 1)
272 Записывает в ResimClampedFrames значение Managers.Capacity()
274 Вызывает RegisterEvolutionCallbacks()
```

<a id="sym-1401101"></a>

## Chaos::FRewindData::Init

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 277 · function

```
void Chaos::FRewindData::Init(FPBDRigidsSolver * InSolver,int32 NumFrames,int32 InCurrentFrame)
```

AST · строки 277–295

```
279 Записывает в Solver значение InSolver
280 Записывает в CurFrame значение InCurrentFrame
281 Записывает в LatestFrame значение InCurrentFrame
282 Записывает в LatestTargetFrame значение 0
283 Записывает в AllowResizingFromTickTrate значение false
285 Если (NumFrames <= 0 && Solver)
287   Записывает в AllowResizingFromTickTrate значение true
288   Записывает в InitializedDeltaTime значение Solver->GetAsyncDeltaTime()
291 Записывает в Managers значение TCircularBuffer<FFrameManagerInfo>(CalculateNumFrames(InSolver, NumFrames) + 1)
292 Записывает в ResimClampedFrames значение Managers.Capacity()
294 Вызывает RegisterEvolutionCallbacks()
```

<a id="sym-1401102"></a>

## Chaos::FRewindData::RegisterEvolutionCallbacks

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 297 · function

```
void Chaos::FRewindData::RegisterEvolutionCallbacks()
```

AST · строки 297–318

```
299 Если (!ensureMsgf(Solver, TEXT("FRewindData::RegisterEvolutionCallbacks No Solver")))
301   Завершает вызов без значения
304 Если (!ensureMsgf(Solver->GetEvolution(), TEXT("FRewindData::RegisterEvolutionCallbacks No Evolution")))
306   Завершает вызов без значения
309 Вызывает Solver->GetEvolution()->SetCaptureRewindKinematicTargetFunction([this](const TParticleView<TPBDRigidParticles<FReal, 3>>& ActiveKinematicParticles) { ProcessDirtyKinematicTargets(ActiveKinematicParticles); })
314 Вызывает Solver->GetEvolution()->SetCaptureRewindDataFunction([this](const TParticleView<TPBDRigidParticles<FReal, 3>>& ActiveParticles) { ProcessDirtyPTParticles(ActiveParticles); })
```

<a id="sym-1401103"></a>

## Chaos::FRewindData::RegisterEvolutionCallbacks::__anona2b099700102

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 310 · function

```
Chaos::FRewindData::RegisterEvolutionCallbacks::__anona2b099700102(const TParticleView<TPBDRigidParticles<FReal, 3>>& ActiveKinematicParticles)
```

Лямбда AST · строки 310–312

```
309 Захват лямбды — [this]
311 Вызывает ProcessDirtyKinematicTargets(ActiveKinematicParticles)
```

<a id="sym-1401104"></a>

## Chaos::FRewindData::RegisterEvolutionCallbacks::__anona2b099700202

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 315 · function

```
Chaos::FRewindData::RegisterEvolutionCallbacks::__anona2b099700202(const TParticleView<TPBDRigidParticles<FReal, 3>>& ActiveParticles)
```

Лямбда AST · строки 315–317

```
314 Захват лямбды — [this]
316 Вызывает ProcessDirtyPTParticles(ActiveParticles)
```

<a id="sym-1401105"></a>

## Chaos::FRewindData::ApplyInputs

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 320 · function

```
void Chaos::FRewindData::ApplyInputs(const int32 ApplyFrame,const bool bResetSolver)
```

AST с фрагментами · строки 320–331

```
322 Перебор — for (TWeakPtr<FBaseRewindHistory>& InputHistory : InputHistories)
324   Если (InputHistory.IsValid())
326     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS InputHistory.Pin().Get()->ApplyInputs(ApplyFrame, bResetSolver);
328     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1401106"></a>

## Chaos::FRewindData::RewindStates

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 332 · function

```
void Chaos::FRewindData::RewindStates(const int32 RewindFrame,const bool bResetSolver)
```

AST с фрагментами · строки 332–343

```
334 Перебор — for (TWeakPtr<FBaseRewindHistory>& StateHistory : StateHistories)
336   Если (StateHistory.IsValid())
338     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS StateHistory.Pin().Get()->RewindStates(RewindFrame, bResetSolver);
340     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1401107"></a>

## Chaos::FRewindData::ApplyTargets

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 345 · function

```
void Chaos::FRewindData::ApplyTargets(const int32 Frame,const bool bResetSimulation)
```

AST · строки 345–474

```
347 Вызывает QUICK_SCOPE_CYCLE_COUNTER(ChaosRewindAndResim_ApplyTargets)
348 Вызывает CVD_SCOPE_TRACE_SOLVER_STEP(CVDDC_ResimDetails, TEXT("Rewind Apply Targets"))
350 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS RewindStates(Frame, bResetSimulation);
352 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS EnsureIsInPhysicsThreadContext();
357 Объявляет — FFrameAndPhase RewindFrameAndPhase{ Frame, FFrameAndPhase::PrePushData };
359 Объявляет — auto RewindHelper = [RewindFrameAndPhase, this](auto Obj, bool bResimAsFollower, auto& Property, const auto& RewindFunc) { if (!Property.IsClean(RewindFrameAndPhase) && !bResimAsFollower) { RewindFunc(Obj, *Property.Read(RewindFrameAndPhase, PropertiesPool)); } };
367 Вызывает DynamicHandlesUpdateHolder.Reset(0)
368 Вызывает SleepingHandlesUpdateHolder.Reset(0)
369 Вызывает StaticHandlesUpdateHolder.Reset(0)
370 Вызывает KinematicHandlesUpdateHolder.Reset(0)
372 Перебор — for (FDirtyParticleInfo& DirtyParticleInfo : DirtyParticles)
374   Объявляет — FGeometryParticleHandle* PTParticle = DirtyParticleInfo.GetObjectPtr();
375   Объявляет — FGeometryParticleStateBase& History = DirtyParticleInfo.GetHistory();
378   Если (ResimConsoleVars::bIsBubbleResimEnabled && PTParticle->ResimType() == EResimType::FrozenDuringResim)
380     Переходит к следующей итерации — continue;
383   Объявляет — const bool bResimAsFollower = DirtyParticleInfo.bResimAsFollower;
385   Вызывает RewindHelper(PTParticle, bResimAsFollower, History.TargetPositions, [](auto Particle, const auto& Data) { Particle->SetXR(Data); })
389   Вызывает RewindHelper(PTParticle->CastToKinematicParticle(), bResimAsFollower, History.TargetVelocities, [](auto Particle, const auto& Data) { Particle->SetV(Data.V()); Particle->SetW(Data.W()); })
394   Вызывает RewindHelper(PTParticle->CastToRigidParticle(), bResimAsFollower, History.TargetStates, [this](auto Particle, const auto& Data) { if (Particle == nullptr || Solver->GetEvolution() == nullptr) { return; } // Enable or disable the particle if (Particle->Disabled() != Data.Disabled()) { if (Data.Disabled()) { Solver->GetEvolution()->DisableParticle(Particle); } else { Solver->GetEvolution()->EnableParticle(Particle); } } // If we changed kinematics we need to rebuild the inertia conditioning const bool bDirtyInertiaConditioning = (Particle->ObjectState() != Data.ObjectState()); if (bDirtyInertiaConditioning) { Particle->SetInertiaConditioningDirty(); } switch (Data.ObjectState()) { case EObjectStateType::Dynamic: { DynamicHandlesUpdateHolder.Add(Particle); break; } case EObjectStateType::Sleeping: { SleepingHandlesUpdateHolder.Add(Particle); break; } case EObjectStateType::Static: { StaticHandlesUpdateHolder.Add(Particle); break; } case EObjectStateType::Kinematic: { KinematicHandlesUpdateHolder.Add(Particle); break; } } })
446   Если (FPBDRigidsEvolution* Evolution = Solver->GetEvolution())
448     Вызывает QUICK_SCOPE_CYCLE_COUNTER(ChaosRewindAndResim_ApplyTargets_UpdateObjectsState)
451     Вызывает Evolution->SetParticlesObjectState(DynamicHandlesUpdateHolder, EObjectStateType::Dynamic, false)
452     Вызывает Evolution->SetParticlesObjectState(SleepingHandlesUpdateHolder, EObjectStateType::Sleeping, false)
453     Вызывает Evolution->SetParticlesObjectState(StaticHandlesUpdateHolder, EObjectStateType::Static, false)
454     Вызывает Evolution->SetParticlesObjectState(KinematicHandlesUpdateHolder, EObjectStateType::Kinematic, false)
457     Вызывает Evolution->GetParticles().UpdateDirtyViews()
460   Ветка препроцессора — #if WITH_CHAOS_VISUAL_DEBUGGER
461     Если (FChaosVisualDebuggerTrace::IsTracing() && CVDDC_ResimDetails->IsChannelEnabled())
463       Вызывает CVD_TRACE_PARTICLE(PTParticle)
467   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
468     Если (!History.TargetPositions.IsClean(RewindFrameAndPhase) && Chaos::FPhysicsSolverBase::CanDebugNetworkPhysicsPrediction())
470       Вызывает UE_LOGF(LogChaos, Log, "Reset particle %d position to the target %ls at frame %d", PTParticle->UniqueIdx().Idx, *PTParticle->GetX().ToString(), Frame)
```

<a id="sym-1401108"></a>

## Chaos::FRewindData::ApplyTargets::__anona2b099700302

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 360 · function

```
Chaos::FRewindData::ApplyTargets::__anona2b099700302(auto Obj, bool bResimAsFollower, auto& Property, const auto& RewindFunc)
```

Лямбда AST · строки 360–365

```
359 Захват лямбды — [RewindFrameAndPhase, this]
361 Если (!Property.IsClean(RewindFrameAndPhase) && !bResimAsFollower)
363   Вызывает RewindFunc(Obj, *Property.Read(RewindFrameAndPhase, PropertiesPool))
```

<a id="sym-1401109"></a>

## Chaos::FRewindData::ApplyTargets::__anona2b099700402

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 386 · function

```
Chaos::FRewindData::ApplyTargets::__anona2b099700402(auto Particle, const auto& Data)
```

Лямбда AST · строки 386–388

```
385 Захват лямбды — []
387 Вызывает Particle->SetXR(Data)
```

<a id="sym-1401110"></a>

## Chaos::FRewindData::ApplyTargets::__anona2b099700502

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 390 · function

```
Chaos::FRewindData::ApplyTargets::__anona2b099700502(auto Particle, const auto& Data)
```

Лямбда AST · строки 390–393

```
389 Захват лямбды — []
391 Вызывает Particle->SetV(Data.V())
392 Вызывает Particle->SetW(Data.W())
```

<a id="sym-1401111"></a>

## Chaos::FRewindData::ApplyTargets::__anona2b099700602

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 395 · function

```
Chaos::FRewindData::ApplyTargets::__anona2b099700602(auto Particle, const auto& Data)
```

Лямбда AST · строки 395–444

```
394 Захват лямбды — [this]
396 Если (Particle == nullptr || Solver->GetEvolution() == nullptr)
398   Завершает вызов без значения
402 Если (Particle->Disabled() != Data.Disabled())
404   Если (Data.Disabled())
406     Вызывает Solver->GetEvolution()->DisableParticle(Particle)
408   Иначе
410     Вызывает Solver->GetEvolution()->EnableParticle(Particle)
415 Объявляет — const bool bDirtyInertiaConditioning = (Particle->ObjectState() != Data.ObjectState());
416 Если (bDirtyInertiaConditioning)
418   Вызывает Particle->SetInertiaConditioningDirty()
421 Выбор ветви — switch (Data.ObjectState())
423   Ветка EObjectStateType::Dynamic
425     Вызывает DynamicHandlesUpdateHolder.Add(Particle)
426     Выходит из ближайшего цикла или switch — break;
428   Ветка EObjectStateType::Sleeping
430     Вызывает SleepingHandlesUpdateHolder.Add(Particle)
431     Выходит из ближайшего цикла или switch — break;
433   Ветка EObjectStateType::Static
435     Вызывает StaticHandlesUpdateHolder.Add(Particle)
436     Выходит из ближайшего цикла или switch — break;
438   Ветка EObjectStateType::Kinematic
440     Вызывает KinematicHandlesUpdateHolder.Add(Particle)
441     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1401112"></a>

## Chaos::FRewindData::CompareTargetsToLastFrame

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 476 · function

```
const int32 Chaos::FRewindData::CompareTargetsToLastFrame()
```

AST · строки 476–549

```
478 Объявляет — int32 RewindFrame = INDEX_NONE;
479 Объявляет — const FFrameAndPhase FrameAndPhase{ CurrentFrame() - 1, FFrameAndPhase::PrePushData };
481 Если (LatestTargetFrame < FrameAndPhase.Frame)
485   Возвращает RewindFrame
489 Объявляет — const bool bCompareX = Chaos::FPhysicsSolverBase::GetResimulationErrorPositionThresholdEnabled();
490 Объявляет — const bool bCompareR = Chaos::FPhysicsSolverBase::GetResimulationErrorRotationThresholdEnabled();
491 Объявляет — const bool bCompareV = Chaos::FPhysicsSolverBase::GetResimulationErrorLinearVelocityThresholdEnabled();
492 Объявляет — const bool bCompareW = Chaos::FPhysicsSolverBase::GetResimulationErrorAngularVelocityThresholdEnabled();
494 Объявляет — bool ShouldTriggerResim = false;
497 Перебор — for (FDirtyParticleInfo& DirtyParticleInfo : DirtyParticles)
501   Объявляет — FGeometryParticleStateBase& History = DirtyParticleInfo.GetHistory();
502   Если ((bCompareX || bCompareR) && !History.TargetPositions.IsEmpty())
505     Если (const FParticlePositionRotation* TargetState = History.TargetPositions.Read(FrameAndPhase, PropertiesPool))
507       Если (const FParticlePositionRotation* PastState = History.ParticlePositionRotation.Read(FrameAndPhase, PropertiesPool))
509         Если (bCompareX)
511           Обновляет ShouldTriggerResim операцией |= с FRewindData::CheckVectorThreshold(TargetState->GetX(), PastState->GetX(), FPhysicsSolverBase::GetResimulationErrorPositionThreshold())
514         Если (bCompareR && !ShouldTriggerResim)
516           Обновляет ShouldTriggerResim операцией |= с FRewindData::CheckQuaternionThreshold(TargetState->GetR(), PastState->GetR(), FPhysicsSolverBase::GetResimulationErrorRotationThreshold())
522   Если (!ShouldTriggerResim && (bCompareV || bCompareW) && !History.TargetVelocities.IsEmpty())
525     Если (const FParticleVelocities* TargetState = History.TargetVelocities.Read(FrameAndPhase, PropertiesPool))
527       Если (const FParticleVelocities* PastState = History.Velocities.Read(FrameAndPhase, PropertiesPool))
529         Если (bCompareV)
531           Обновляет ShouldTriggerResim операцией |= с FRewindData::CheckVectorThreshold(TargetState->GetV(), PastState->GetV(), FPhysicsSolverBase::GetResimulationErrorLinearVelocityThreshold())
534         Если (bCompareW && !ShouldTriggerResim)
536           Обновляет ShouldTriggerResim операцией |= с FRewindData::CheckVectorThreshold(TargetState->GetW(), PastState->GetW(), FPhysicsSolverBase::GetResimulationErrorAngularVelocityThreshold())
543 Если (ShouldTriggerResim)
545   Записывает в RewindFrame значение FrameAndPhase.Frame
548 Возвращает RewindFrame
```

<a id="sym-1401113"></a>

## Chaos::FRewindData::CheckVectorThreshold

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 551 · function

```
bool Chaos::FRewindData::CheckVectorThreshold(FVec3 A,FVec3 B,float Threshold)
```

AST · строки 551–555

```
553 Объявляет — const FVector Delta = A - B;
554 Возвращает Delta.SizeSquared() >= (Threshold * Threshold)
```

<a id="sym-1401114"></a>

## Chaos::FRewindData::CheckQuaternionThreshold

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 557 · function

```
bool Chaos::FRewindData::CheckQuaternionThreshold(FQuat A,FQuat B,float ThresholdDegrees)
```

AST · строки 557–565

```
560 Объявляет — const double ShortestArcAngle = FMath::Abs(FMath::Clamp(A | B, -1.0f, 1.0f));
561 Объявляет — const double AngleRadians = 2.0f * FMath::Acos(ShortestArcAngle);
562 Объявляет — const double AngleDegrees = FMath::RadiansToDegrees(AngleRadians);
564 Возвращает AngleDegrees >= ThresholdDegrees
```

<a id="sym-1401115"></a>

## Chaos::FRewindData::OverlapsAnyResimBubble

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 567 · function

```
bool Chaos::FRewindData::OverlapsAnyResimBubble(const Chaos::FAABB3 & InAABB) const
```

AST · строки 567–578

```
569 Перебор — for (const FAABB3& ResimBubble : ResimBubbles)
571   Если (ResimBubble.Intersects(InAABB))
573     Возвращает true
577 Возвращает false
```

<a id="sym-1401116"></a>

## Chaos::FRewindData::GetParticleSweptAABB

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 580 · function

```
FAABB3 Chaos::FRewindData::GetParticleSweptAABB(const FGeometryParticleHandle * ParticleHandle,FRewindData::FDirtyParticleInfo * DirtyParticleInfo,const FFrameAndPhase & AtFrameAndPhase,float HorizonDuration,float ExtraSweptDistance,float ExtraThickness) const
```

AST · строки 580–631

```
582 Объявляет — FAABB3 ResultAABB = FAABB3::ZeroAABB();
583 Объявляет — const FGeometryParticleHandle* GeometryParticle = DirtyParticleInfo ? DirtyParticleInfo->GetObjectPtr() : ParticleHandle;
584 Если (GeometryParticle)
586   Объявляет — FVector ParticlePosition = FVector::ZeroVector;
587   Объявляет — FQuat ParticleRotation = FQuat::Identity;
588   Объявляет — FVector ParticleVelocity = FVector::ZeroVector;
589   Объявляет — bool HistoryFound = false;
590   Объявляет — bool VelocityHistoryFound = false;
591   Если (DirtyParticleInfo)
593     Объявляет — FGeometryParticleStateBase& History = DirtyParticleInfo->GetHistory();
594     Объявляет — const FParticlePositionRotation* PositionRotation = History.TargetPositions.Read(AtFrameAndPhase, PropertiesPool);
595     Записывает в PositionRotation значение PositionRotation ? PositionRotation : History.ParticlePositionRotation.Read(AtFrameAndPhase, PropertiesPool)
596     Если (PositionRotation)
598       Записывает в ParticlePosition значение PositionRotation->GetX()
599       Записывает в ParticleRotation значение PositionRotation->GetR()
600       Записывает в HistoryFound значение true
602     Объявляет — const FParticleVelocities* Velocities = History.TargetVelocities.Read(AtFrameAndPhase, PropertiesPool);
603     Записывает в Velocities значение Velocities ? Velocities : History.Velocities.Read(AtFrameAndPhase, PropertiesPool)
604     Если (Velocities)
606       Записывает в ParticleVelocity значение Velocities->GetV()
607       Записывает в VelocityHistoryFound значение true
610   Если (!HistoryFound)
612     Записывает в ParticlePosition значение GeometryParticle->GetX()
613     Записывает в ParticleRotation значение GeometryParticle->GetR()
615   Если (!VelocityHistoryFound)
617     Если (const FKinematicGeometryParticleHandle* KinematicParticle = GeometryParticle->CastToKinematicParticle())
619       Записывает в ParticleVelocity значение KinematicParticle->GetV()
622   Записывает в ResultAABB значение GeometryParticle->LocalBounds().TransformedAABB(FTransform(ParticleRotation, ParticlePosition))
623   Вызывает ResultAABB.Thicken(ExtraThickness)
624   Объявляет — FVector ParticleVelocityNormal = ParticleVelocity;
625   Если (ParticleVelocityNormal.Normalize())
627     Вызывает ResultAABB.GrowByVector(HorizonDuration * ParticleVelocity + ExtraSweptDistance * ParticleVelocityNormal)
630 Возвращает ResultAABB
```

<a id="sym-1401117"></a>

## Chaos::FNonStaticUniqueOverlapVisitor::FNonStaticUniqueOverlapVisitor

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 637 · function

```
Chaos::FNonStaticUniqueOverlapVisitor::FNonStaticUniqueOverlapVisitor(FVisitorFunctionType InParticleVisitor)
```

AST · строки 637–637

```
637 Инициализирует — : ParticleVisitor(InParticleVisitor)
637 Пустое тело функции.
```

<a id="sym-1401118"></a>

## Chaos::FNonStaticUniqueOverlapVisitor::Overlap

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 638 · function

```
bool Chaos::FNonStaticUniqueOverlapVisitor::Overlap(const TSpatialVisitorData<FAccelerationStructureHandle> & Instance)
```

AST · строки 638–653

```
640 Если (FGeometryParticleHandle* Particle = Instance.Payload.GetGeometryParticleHandle_PhysicsThread())
642   Объявляет — bool WasParticleAlreadyInSet = false;
643   Если (Particle->ObjectState() != EObjectStateType::Static)
645     Вызывает OverlappingParticles.Add(Particle, &WasParticleAlreadyInSet)
646     Если (!WasParticleAlreadyInSet)
648       Возвращает ParticleVisitor(Particle)
652 Возвращает true
```

<a id="sym-1401119"></a>

## Chaos::FNonStaticUniqueOverlapVisitor::Raycast

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 654 · function

```
bool Chaos::FNonStaticUniqueOverlapVisitor::Raycast(const TSpatialVisitorData<FAccelerationStructureHandle> & Instance,FQueryFastData & CurData)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 654–654

```
654 Возвращает false
```

<a id="sym-1401120"></a>

## Chaos::FNonStaticUniqueOverlapVisitor::Sweep

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 655 · function

```
bool Chaos::FNonStaticUniqueOverlapVisitor::Sweep(const TSpatialVisitorData<FAccelerationStructureHandle> & Instance,FQueryFastData & CurData)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 655–655

```
655 Возвращает false
```

<a id="sym-1401121"></a>

## Chaos::FRewindData::FindParticlesOverlappingResimBubbles

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 661 · function

```
void Chaos::FRewindData::FindParticlesOverlappingResimBubbles(const FFrameAndPhase & RewindFrameAndPhase,float TotalResimDuration,TSet<FGeometryParticleHandle * > & OutParticlesOverlappingResimBubbles)
```

AST · строки 661–738

```
663 Если (!ResimConsoleVars::bIsBubbleResimEnabled)
665   Завершает вызов без значения
668 Объявляет — FPBDRigidsEvolution* Evolution = Solver->GetEvolution();
672 Вызывает QUICK_SCOPE_CYCLE_COUNTER(ChaosRewindAndResim_SeedResimBubbles)
673 Перебор — for (FDirtyParticleInfo& DirtyParticleInfo : DirtyParticles)
675   Если (DirtyParticleInfo.bNeedsResim)
677     Объявляет — FGeometryParticleHandle* ParticleNeedingResim = DirtyParticleInfo.GetObjectPtr();
678     Объявляет — FAABB3 ResimAABB = GetParticleSweptAABB(DirtyParticleInfo.GetObjectPtr(), &DirtyParticleInfo, RewindFrameAndPhase, TotalResimDuration, Chaos::ResimConsoleVars::BubbleResimExtraSweptDistance, Chaos::ResimConsoleVars::BubbleResimExtraThickness);
682     Вызывает ResimBubbles.Add(ResimAABB)
686     Вызывает OutParticlesOverlappingResimBubbles.Add(ParticleNeedingResim)
687     Вызывает CVD_TRACE_DEBUG_DRAW_BOX(FBox(ResimAABB.Min(), ResimAABB.Max()), ResimDefines::BubbleResimDebugDrawTag, FColor(255,255,191)/*Pale Yellow*/)
694 Если (ISpatialAccelerationCollection<FAccelerationStructureHandle, FReal, 3>*SpatialAcceleration = Evolution->GetSpatialAcceleration())
696   Вызывает QUICK_SCOPE_CYCLE_COUNTER(ChaosRewindAndResim_GrowResimBubbles)
697   Перебор — for (FAABB3& ResimAABB : ResimBubbles)
699     Объявляет — int32 NumTries = 0;
700     Объявляет — int32 MaxNumTries = Chaos::ResimConsoleVars::BubbleResimGrowthMaxNumTries;
701     Объявляет — bool FoundNewOverlaps = true;
704     Объявляет — auto LambdaParticleVisitor = [&](const FGeometryParticleHandle* Particle)->bool { FDirtyParticleInfo* DirtyParticleInfo = DirtyParticles.Find(Particle); FAABB3 ParticleResimAABB = GetParticleSweptAABB(Particle, DirtyParticleInfo, RewindFrameAndPhase, TotalResimDuration, Chaos::ResimConsoleVars::BubbleResimExtraSweptDistance, Chaos::ResimConsoleVars::BubbleResimExtraThickness); bool bIsParticleKinematic = (Particle->ObjectState() == EObjectStateType::Kinematic); bool bIncludeInBubbleGrowth = !bIsParticleKinematic || Chaos::ResimConsoleVars::bIncludeKinematicParticlesInBubbleGrowth; if (bIncludeInBubbleGrowth) { ResimAABB.GrowToInclude(ParticleResimAABB); FoundNewOverlaps = true; } #if WITH_CHAOS_VISUAL_DEBUGGER float Alpha = float(NumTries) / float(MaxNumTries <= 1 ? 1 : MaxNumTries - 1); FLinearColor OverlapDrawColor = FMath::Lerp(FLinearColor(FColor::Magenta), FLinearColor(FColor::Purple), Alpha); CVD_TRACE_DEBUG_DRAW_BOX(FBox(ParticleResimAABB.Min(), ParticleResimAABB.Max()), ResimDefines::BubbleResimDebugDrawTag, OverlapDrawColor.ToFColor(true)); #endif // WITH_CHAOS_VISUAL_DEBUGGER return true; // Keep going };
723     Объявляет — FNonStaticUniqueOverlapVisitor OverlapVisitor(LambdaParticleVisitor);
724     Цикл с условием — while (FoundNewOverlaps && NumTries < MaxNumTries)
726       Записывает в FoundNewOverlaps значение false
727       Вызывает SpatialAcceleration->Overlap(ResimAABB, OverlapVisitor)
728       Ветка препроцессора — #if WITH_CHAOS_VISUAL_DEBUGGER
729         Объявляет — float Alpha = float(NumTries) / float(MaxNumTries <= 1 ? 1 : MaxNumTries - 1);
730         Объявляет — FLinearColor BubbleDrawColor = FMath::Lerp(FLinearColor::Yellow, FLinearColor::Red, Alpha);
731         Вызывает CVD_TRACE_DEBUG_DRAW_BOX(FBox(ResimAABB.Min(), ResimAABB.Max()), ResimDefines::BubbleResimDebugDrawTag, BubbleDrawColor.ToFColor(true))
733       Операция — NumTries++
735     Вызывает OutParticlesOverlappingResimBubbles.Append(OverlapVisitor.OverlappingParticles)
```

<a id="sym-1401122"></a>

## Chaos::FRewindData::FindParticlesOverlappingResimBubbles::__anona2b099700702

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 705 · function

```
bool Chaos::FRewindData::FindParticlesOverlappingResimBubbles::__anona2b099700702(const FGeometryParticleHandle* Particle)
```

Лямбда AST · строки 705–722

```
704 Захват лямбды — [&]
706 Объявляет — FDirtyParticleInfo* DirtyParticleInfo = DirtyParticles.Find(Particle);
707 Объявляет — FAABB3 ParticleResimAABB = GetParticleSweptAABB(Particle, DirtyParticleInfo, RewindFrameAndPhase, TotalResimDuration, Chaos::ResimConsoleVars::BubbleResimExtraSweptDistance, Chaos::ResimConsoleVars::BubbleResimExtraThickness);
709 Объявляет — bool bIsParticleKinematic = (Particle->ObjectState() == EObjectStateType::Kinematic);
710 Объявляет — bool bIncludeInBubbleGrowth = !bIsParticleKinematic || Chaos::ResimConsoleVars::bIncludeKinematicParticlesInBubbleGrowth;
711 Если (bIncludeInBubbleGrowth)
713   Вызывает ResimAABB.GrowToInclude(ParticleResimAABB)
714   Записывает в FoundNewOverlaps значение true
716 Ветка препроцессора — #if WITH_CHAOS_VISUAL_DEBUGGER
717   Объявляет — float Alpha = float(NumTries) / float(MaxNumTries <= 1 ? 1 : MaxNumTries - 1);
718   Объявляет — FLinearColor OverlapDrawColor = FMath::Lerp(FLinearColor(FColor::Magenta), FLinearColor(FColor::Purple), Alpha);
719   Вызывает CVD_TRACE_DEBUG_DRAW_BOX(FBox(ParticleResimAABB.Min(), ParticleResimAABB.Max()), ResimDefines::BubbleResimDebugDrawTag, OverlapDrawColor.ToFColor(true))
721 Возвращает true
```

<a id="sym-1401123"></a>

## Chaos::FRewindData::FreezeParticlesOutsideResimBubbles

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 740 · function

```
void Chaos::FRewindData::FreezeParticlesOutsideResimBubbles()
```

AST · строки 740–801

```
742 Если (!ResimConsoleVars::bIsBubbleResimEnabled)
744   Завершает вызов без значения
747 Вызывает QUICK_SCOPE_CYCLE_COUNTER(ChaosRewindAndResim_FreezeNonResimmingParticles)
749 Объявляет — FPBDRigidsEvolution* Evolution = Solver->GetEvolution();
751 Объявляет — TArray<FPBDRigidParticleHandle*, TInlineAllocator<64>> ParticlesToFreezeInResim;
752 Вызывает ParticlesToFreezeInResim.Reserve(64)
754 Перебор — for (auto& Particle : Evolution->GetParticles().GetActiveDynamicMovingKinematicParticlesView())
756   Если (FGeometryParticleHandle* ParticleHandle = Particle.Handle())
758     Если (FPBDRigidParticleHandle* RigidParticleHandle = ParticleHandle->CastToRigidParticle(); RigidParticleHandle && (RigidParticleHandle->ResimType() == EResimType::FrozenDuringResim) && (RigidParticleHandle->ObjectState() != EObjectStateType::Static))
763       Вызывает ParticlesToFreezeInResim.Add(RigidParticleHandle)
768 Вызывает FrozenParticles.Reserve(ParticlesToFreezeInResim.Num())
770 Объявляет — TArray<FPBDRigidParticleHandle*> ParticleHandles;
771 Если (Chaos::ResimConsoleVars::BubbleResimEnableCheapFreeze)
773   Вызывает ParticleHandles.Reserve(ParticlesToFreezeInResim.Num())
775 Объявляет — const EObjectStateType FrozenObjectState = (ResimConsoleVars::BubbleResimFreezeMode == 0) ? EObjectStateType::Static : EObjectStateType::Kinematic;
776 Цикл — for (int32 ParticleToFreezeIndex = 0; ParticleToFreezeIndex < ParticlesToFreezeInResim.Num(); ++ParticleToFreezeIndex)
778   Объявляет — FPBDRigidParticleHandle* RigidParticleHandle = ParticlesToFreezeInResim[ParticleToFreezeIndex];
779   Если (IPhysicsProxyBase* PhysicsProxy = RigidParticleHandle->PhysicsProxy())
781     Вызывает FrozenParticles.Add({PhysicsProxy, RigidParticleHandle->ObjectState()})
783     Если (Chaos::ResimConsoleVars::BubbleResimEnableCheapFreeze)
785       Вызывает ParticleHandles.Add(RigidParticleHandle)
787     Иначе
791       Вызывает Evolution->SetParticleObjectState(RigidParticleHandle, FrozenObjectState)
795 Если (Chaos::ResimConsoleVars::BubbleResimEnableCheapFreeze)
797   Вызывает QUICK_SCOPE_CYCLE_COUNTER(ChaosRewindAndResim_UpdateObjectsState)
798   Объявляет — TArrayView<FPBDRigidParticleHandle*> DynamicParticles(ParticleHandles.GetData(), ParticleHandles.Num());
799   Вызывает Evolution->SetParticlesObjectState(DynamicParticles, FrozenObjectState, true)
```

<a id="sym-1401124"></a>

## Chaos::FRewindData::UnfreezeParticlesOutsideResimBubbles

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 803 · function

```
void Chaos::FRewindData::UnfreezeParticlesOutsideResimBubbles()
```

AST · строки 803–893

```
805 Если (!ResimConsoleVars::bIsBubbleResimEnabled)
807   Завершает вызов без значения
810 Объявляет — FPBDRigidsEvolution* Evolution = Solver->GetEvolution();
814 Вызывает QUICK_SCOPE_CYCLE_COUNTER(ChaosRewindAndResim_RevertObjectState)
816 Если (Chaos::ResimConsoleVars::BubbleResimEnableCheapFreeze)
818   Вызывает DynamicHandlesUpdateHolder.Reset(FrozenParticles.Num())
819   Вызывает SleepingHandlesUpdateHolder.Reset(FrozenParticles.Num())
820   Вызывает StaticHandlesUpdateHolder.Reset(FrozenParticles.Num())
821   Вызывает KinematicHandlesUpdateHolder.Reset(FrozenParticles.Num())
823 Перебор — for (TPair<Chaos::FPhysicsProxyHandle, EObjectStateType>& FrozenParticle : FrozenParticles)
825   Если (IPhysicsProxyBase* Proxy = FrozenParticle.Key.Get())
827     Объявляет — EObjectStateType PreResimObjectState = FrozenParticle.Value;
828     Объявляет — FSingleParticlePhysicsProxy* SingleParticlePhysicsProxy = static_cast<FSingleParticlePhysicsProxy*>(Proxy);
829     Если (FPBDRigidParticleHandle* RigidParticleHandle = SingleParticlePhysicsProxy->GetHandle_LowLevel()->CastToRigidParticle())
831       Если (RigidParticleHandle->ObjectState() != PreResimObjectState)
833         Если (Chaos::ResimConsoleVars::BubbleResimEnableCheapFreeze)
835           Если (PreResimObjectState == EObjectStateType::Dynamic)
837             Вызывает DynamicHandlesUpdateHolder.Add(RigidParticleHandle)
839           Иначе
839             Если (PreResimObjectState == EObjectStateType::Sleeping)
841               Вызывает SleepingHandlesUpdateHolder.Add(RigidParticleHandle)
843           Если (PreResimObjectState == EObjectStateType::Static)
845             Вызывает StaticHandlesUpdateHolder.Add(RigidParticleHandle)
847           Иначе
847             Если (PreResimObjectState == EObjectStateType::Kinematic)
849               Вызывает KinematicHandlesUpdateHolder.Add(RigidParticleHandle)
852         Иначе
855           Вызывает Evolution->SetParticleObjectState(RigidParticleHandle, PreResimObjectState)
858       Ветка препроцессора — #if WITH_CHAOS_VISUAL_DEBUGGER
859         Если (FChaosVisualDebuggerTrace::IsTracing() && CVDDC_ResimDetails->IsChannelEnabled())
862           Вызывает CVD_TRACE_PARTICLE(RigidParticleHandle)
869 Если (Chaos::ResimConsoleVars::BubbleResimEnableCheapFreeze)
871   Вызывает QUICK_SCOPE_CYCLE_COUNTER(ChaosRewindAndResim_ReportObjectsState)
874   Вызывает Evolution->SetParticlesObjectState(DynamicHandlesUpdateHolder, EObjectStateType::Dynamic, false)
875   Вызывает Evolution->SetParticlesObjectState(SleepingHandlesUpdateHolder, EObjectStateType::Sleeping, false)
876   Вызывает Evolution->SetParticlesObjectState(StaticHandlesUpdateHolder, EObjectStateType::Static, false)
877   Вызывает Evolution->SetParticlesObjectState(KinematicHandlesUpdateHolder, EObjectStateType::Kinematic, false)
880   Вызывает Evolution->GetParticles().UpdateDirtyViews()
883 Вызывает QUICK_SCOPE_CYCLE_COUNTER(ChaosRewindAndResim_MarkAllFrozenInResimByDefault)
886 Перебор — for (auto& Particle : Evolution->GetParticles().GetActiveDynamicMovingKinematicParticlesView())
888   Вызывает Particle.SetResimType(EResimType::FrozenDuringResim)
892 Вызывает FrozenParticles.Empty()
```

<a id="sym-1401125"></a>

## Chaos::FRewindData::AllowRewindToFrame

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 901 · function

```
bool Chaos::FRewindData::AllowRewindToFrame(int32 RewindFrame) const
```

AST · строки 901–916

```
904 Если (LatestFrame < ResimCooldownUntilFrame)
906   Возвращает false
910 Если (bGuardFromPerformanceCollapse && ResimPerformanceCooldownCycleCounter > FPlatformTime::Cycles64())
912   Возвращает false
915 Возвращает true
```

<a id="sym-1401126"></a>

## Chaos::FRewindData::CanRewindToFrame

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 918 · function

```
bool Chaos::FRewindData::CanRewindToFrame(int32 RewindFrame)
```

AST · строки 918–987

```
920 Объявляет — auto ClearResimHelper = [&]() { // Clear ResimFrame since we will never be able to resim to this frame SetResimFrame(INDEX_NONE); if (Solver && Solver->GetEvolution()) { Solver->GetEvolution()->GetIslandManager().ResetParticleResimFrame(); } };
930 Если (bForceSkipResim)
932   Вызывает ClearResimHelper()
933   Возвращает false
937 Если (RewindFrame > LatestFrame)
939   Если (Chaos::ResimConsoleVars::bEnableRewindLogs)
941     Вызывает UE_LOGF(LogChaos, Log, "CLIENT | PT | CanRewindToFrame | Failed due to rewind frame being later than latest simulated frame | Rewind Frame: %d | Latest Frame: %d", RewindFrame, LatestFrame)
944   Вызывает ClearResimHelper()
945   Возвращает false
949 Объявляет — const int32 NumResimFrames = LatestFrame - RewindFrame;
950 Если (Solver && NumResimFrames > Solver->GetMarshallingManager().GetNumHistory_Internal())
952   Если (Chaos::ResimConsoleVars::bEnableRewindLogs)
954     Вызывает UE_LOGF(LogChaos, Log, "CLIENT | PT | CanRewindToFrame | Failed due to NumResimFrames is larger than the cached data in marshaling manager | Rewind Frame: %d | Resim Frames: %d | Marshaling History Count:: %d", RewindFrame, NumResimFrames, Solver->GetMarshallingManager().GetNumHistory_Internal())
957   Вызывает ClearResimHelper()
958   Возвращает false
962 Объявляет — const int32 EarliestFrame = GetEarliestFrame_Internal();
963 Если (RewindFrame < EarliestFrame)
965   Если (Chaos::ResimConsoleVars::bEnableRewindLogs)
967     Вызывает UE_LOGF(LogChaos, Log, "CLIENT | PT | CanRewindToFrame | Failed due to rewind frame earlier than available history | Rewind Frame: %d | Earliest Frame: %d", RewindFrame, EarliestFrame)
970   Вызывает ClearResimHelper()
971   Возвращает false
975 Если (RewindFrame == EarliestFrame && bNeedsSave && FramesSaved == Managers.Capacity())
977   Если (Chaos::ResimConsoleVars::bEnableRewindLogs)
979     Вызывает UE_LOGF(LogChaos, Log, "CLIENT | PT | CanRewindToFrame | Failed due to rewinding to last available frame and bNeedsSave is set to true")
982   Вызывает ClearResimHelper()
983   Возвращает false
986 Возвращает true
```

<a id="sym-1401127"></a>

## Chaos::FRewindData::CanRewindToFrame::__anona2b099700802

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 921 · function

```
Chaos::FRewindData::CanRewindToFrame::__anona2b099700802()
```

Лямбда AST · строки 921–928

```
920 Захват лямбды — [&]
923 Вызывает SetResimFrame(INDEX_NONE)
924 Если (Solver && Solver->GetEvolution())
926   Вызывает Solver->GetEvolution()->GetIslandManager().ResetParticleResimFrame()
```

<a id="sym-1401128"></a>

## Chaos::FRewindData::RewindToFrame

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 998 · function

```
void Chaos::FRewindData::RewindToFrame(int32 RewindFrame)
```

AST · строки 998–1255

```
1000 Объявляет — FPBDRigidsEvolution* Evolution = Solver ? Solver->GetEvolution() : nullptr;
1001 Если (!Evolution)
1003   Завершает вызов без значения
1006 Вызывает CVD_SCOPE_TRACE_SOLVER_STEP(CVDDC_ResimDetails, TEXT("Rewind To Frame"))
1009 Записывает в ResimStartCycleCounter значение FPlatformTime::Cycles64()
1011 Вызывает QUICK_SCOPE_CYCLE_COUNTER(RewindToFrame)
1013 Вызывает EnsureIsInPhysicsThreadContext()
1015 Если (Chaos::ResimConsoleVars::bEnableRewindLogs)
1017   Вызывает UE_LOGF(LogChaos, Log, "CLIENT | PT | FRewindData::RewindToFrame | Rewinding from Frame %d to Frame %d", CurFrame, RewindFrame)
1021 Объявляет — FFrameAndPhase RewindFrameAndPhase{ RewindFrame, FFrameAndPhase::PrePushData };
1022 Объявляет — FFrameAndPhase CurFrameAndPhase{ CurFrame, FFrameAndPhase::PrePushData };
1024 Если (bResimAllowRewindToResimulatedFrames)
1026   Объявляет — float NumFrames = static_cast<float>(CurFrame - RewindFrame);
1027   Обновляет NumFrames операцией *= с ResimAllowRewindToResimulatedFramesOverlapPercent
1028   Записывает в BlockResimFrame значение CurFrame - FMath::CeilToInt(NumFrames)
1030 Иначе
1032   Записывает в BlockResimFrame значение CurFrame
1035 Вызывает SetResimFrame(RewindFrame)
1036 Записывает в ResimCooldownUntilFrame значение LatestFrame + FMath::Max(ResimCooldownFrames, 0)
1038 Записывает в CurFrame значение RewindFrame
1039 Записывает в bNeedsSave значение false
1042 Объявляет — int32 NumResimFrames = CurFrameAndPhase.Frame - RewindFrameAndPhase.Frame;
1043 Объявляет — float TotalResimDuration = static_cast<float>(NumResimFrames * (Solver ? Solver->GetAsyncDeltaTime() : 0.0));
1047 Объявляет — TSet<FGeometryParticleHandle*> ParticlesOverlappingBubble;
1048 Вызывает FindParticlesOverlappingResimBubbles(RewindFrameAndPhase, TotalResimDuration, /*out param*/ParticlesOverlappingBubble)
1050 Объявляет — auto RewindHelper = [RewindFrameAndPhase, CurFrameAndPhase, this](auto Obj, bool bResimAsFollower, auto& Property, const auto& RewindFunc) -> bool { if (bResimAsFollower) { //If we're rewinding a particle that doesn't need to save head (resim as follower never checks for desync so we don't care about head)
				if (auto Val = Property.Read(RewindFrameAndPhase, PropertiesPool))
				{
					RewindFunc(Obj, *Val);
					return true;
				}
			}
			else
			{
				//If we're rewinding an object that needs to save head (during resim when we get back to latest frame and phase we need to check for desync) if (!Property.IsClean(RewindFrameAndPhase)) { if (!bRewindDataOptimization) { // When not using optimized RewindData cache the current state in Phase::PrePushData on rewind. CopyDataFromObject(Property.WriteAccessMonotonic(CurFrameAndPhase, PropertiesPool), *Obj); } RewindFunc(Obj, *Property.Read(RewindFrameAndPhase, PropertiesPool)); return true; } } return false; };
1079 Если (ResimConsoleVars::bIsBubbleResimEnabled)
1082   Вызывает QUICK_SCOPE_CYCLE_COUNTER(ChaosRewindAndResim_MarkAllParticlesInBubbleFullResim)
1083   Перебор — for (FDirtyParticleInfo& DirtyParticleInfo : DirtyParticles)
1085     Записывает в DirtyParticleInfo.bResimAsFollower значение ParticlesToForceResimAsFollower.Contains(DirtyParticleInfo.GetObjectPtr())
1088   Перебор — for (FGeometryParticleHandle* GeometryParticle : ParticlesOverlappingBubble)
1090     Если (GeometryParticle)
1092       Если (FDirtyParticleInfo* DirtyParticleInfo = FindDirtyObj(*GeometryParticle))
1094         Если (!DirtyParticleInfo->bResimAsFollower)
1096           Объявляет — const IPhysicsProxyBase* PhysicsProxy = GeometryParticle->PhysicsProxy();
1097           Если (PhysicsProxy && PhysicsProxy->GetMarkedDeleted())
1100             Записывает в DirtyParticleInfo->bResimAsFollower значение true
1103         Вызывает GeometryParticle->SetResimType(DirtyParticleInfo->bResimAsFollower ? EResimType::ResimAsFollower : EResimType::FullResim)
1105       Иначе
1107         Вызывает GeometryParticle->SetResimType(ParticlesToForceResimAsFollower.Contains(GeometryParticle) ? EResimType::ResimAsFollower : EResimType::FullResim)
1112 Иначе
1114   Перебор — for (FDirtyParticleInfo& DirtyParticleInfo : DirtyParticles)
1116     Объявляет — FGeometryParticleHandle* GeometryParticle = DirtyParticleInfo.GetObjectPtr();
1117     Записывает в DirtyParticleInfo.bResimAsFollower значение GeometryParticle->ObjectState() != EObjectStateType::Dynamic && GeometryParticle->ObjectState() != EObjectStateType::Sleeping
1119     Если (!DirtyParticleInfo.bResimAsFollower)
1122       Записывает в DirtyParticleInfo.bResimAsFollower значение ParticlesToForceResimAsFollower.Contains(GeometryParticle)
1125     Если (!DirtyParticleInfo.bResimAsFollower)
1127       Объявляет — const IPhysicsProxyBase* PhysicsProxy = GeometryParticle->PhysicsProxy();
1128       Если (PhysicsProxy && PhysicsProxy->GetMarkedDeleted())
1131         Записывает в DirtyParticleInfo.bResimAsFollower значение true
1134     Вызывает GeometryParticle->SetResimType(DirtyParticleInfo.bResimAsFollower ? EResimType::ResimAsFollower : EResimType::FullResim)
1139 Вызывает QUICK_SCOPE_CYCLE_COUNTER(ChaosRewindAndResim_RewindParticles)
1140 Перебор — for (FDirtyParticleInfo& DirtyParticleInfo : DirtyParticles)
1142   Объявляет — FGeometryParticleHandle* GeometryParticle = DirtyParticleInfo.GetObjectPtr();
1143   Объявляет — FKinematicGeometryParticleHandle* KinematicParticle = GeometryParticle->CastToKinematicParticle();
1144   Объявляет — FPBDRigidParticleHandle* RigidParticle = GeometryParticle->CastToRigidParticle();
1147   Вызывает ensure(GeometryParticle->SyncState() == ESyncState::InSync)
1149   Объявляет — FGeometryParticleStateBase& History = DirtyParticleInfo.GetHistory();
1151   Объявляет — const bool bResimAsFollower = DirtyParticleInfo.bResimAsFollower;
1153   Если (GeometryParticle->ResimType() == EResimType::FullResim)
1155     Вызывает CachePreResimState(*GeometryParticle)
1158   Если (KinematicParticle)
1161     Объявляет — static const FKinematicTarget DefaultKinematicTarget = FKinematicTarget();
1162     Вызывает KinematicParticle->SetKinematicTarget(DefaultKinematicTarget)
1165   Объявляет — bool bAnyChange = false;
1168   Объявляет — bool ShouldRewind = GeometryParticle->ResimType() != EResimType::FrozenDuringResim;
1169   Если (ShouldRewind)
1171     Записывает в bAnyChange значение RewindHelper(GeometryParticle, bResimAsFollower, History.ParticlePositionRotation, [&](auto Particle, const auto& Data) {Particle->SetXR(Data); })
1172     Обновляет bAnyChange операцией |= с RewindHelper(KinematicParticle, bResimAsFollower, History.Velocities, [](auto Particle, const auto& Data) { Particle->SetV(Data.V()); Particle->SetW(Data.W()); })
1173     Обновляет bAnyChange операцией |= с RewindHelper(GeometryParticle, bResimAsFollower, History.NonFrequentData, [Evolution](auto Particle, const auto& Data) { Evolution->InvalidateParticle(Particle); // Clear collision/constraints before updating NonFrequentData Particle->SetNonFrequentData(Data); })
1178     Обновляет bAnyChange операцией |= с RewindHelper(KinematicParticle, bResimAsFollower, History.KinematicTarget, [Evolution](auto Particle, const auto& Data) { if (Data.GetMode() != EKinematicTargetMode::None) { Particle->SetKinematicTarget(Data); Evolution->GetParticles().MarkMovingKinematic(Particle->Handle()); } })
1186     Обновляет bAnyChange операцией |= с RewindHelper(RigidParticle, bResimAsFollower, History.Dynamics, [](auto Particle, const auto& Data) {Particle->SetDynamics(Data); })
1187     Обновляет bAnyChange операцией |= с RewindHelper(RigidParticle, bResimAsFollower, History.DynamicsMisc, [this](auto Particle, const auto& Data) { Solver->SetParticleDynamicMisc(Particle, Data); })
1188     Обновляет bAnyChange операцией |= с RewindHelper(RigidParticle, bResimAsFollower, History.MassProps, [](auto Particle, const auto& Data) {Particle->SetMassProps(Data); })
1191   Если (!bResimAsFollower && bAnyChange)
1196     Вызывает Evolution->GetParticles().MarkTransientDirtyParticle(DirtyParticleInfo.GetObjectPtr())
1198     Записывает в DirtyParticleInfo.DirtyDynamics значение INDEX_NONE
1201     Вызывает DirtyParticleInfo.GetObjectPtr()->SetEnabledDuringResim(true)
1206     Если (RigidParticle)
1208       Вызывает RigidParticle->ParticleCollisions().VisitCollisions( [](FPBDCollisionConstraint& Constraint) -> ECollisionVisitorResult { for (FManifoldPoint& MP : Constraint.GetManifoldPoints()) { MP.Flags.bHasStaticFrictionAnchor = false; } return ECollisionVisitorResult::Continue; })
1220   Если (DirtyParticleInfo.InitializedOnStep > RewindFrame)
1225     Вызывает Evolution->DisableParticle(DirtyParticleInfo.GetObjectPtr())
1230   Ветка препроцессора — #if WITH_CHAOS_VISUAL_DEBUGGER
1231     Если (bAnyChange && !ResimConsoleVars::bIsBubbleResimEnabled)
1233       Вызывает ParticlesModifiedDuringRewind.Add(GeometryParticle)
1240 Вызывает FreezeParticlesOutsideResimBubbles()
1242 Ветка препроцессора — #if WITH_CHAOS_VISUAL_DEBUGGER
1243   Вызывает TraceParticlesModifiedDuringRewind()
1246 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1248   Перебор — for(FDirtyJointInfo& DirtyJointInfo : DirtyJoints)
1250     Объявляет — const FPBDJointConstraintHandle* Joint = DirtyJointInfo.GetObjectPtr();
1252     Вызывает ensure(Joint->SyncState() == ESyncState::InSync)
```

<a id="sym-1401129"></a>

## Chaos::FRewindData::RewindToFrame::__anona2b099700902

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 1051 · function

```
bool Chaos::FRewindData::RewindToFrame::__anona2b099700902(auto Obj, bool bResimAsFollower, auto& Property, const auto& RewindFunc)
```

Лямбда AST · строки 1051–1076

```
1050 Захват лямбды — [RewindFrameAndPhase, CurFrameAndPhase, this]
1052 Если (bResimAsFollower)
1055   Если (auto Val = Property.Read(RewindFrameAndPhase, PropertiesPool))
1057     Вызывает RewindFunc(Obj, *Val)
1058     Возвращает true
1061 Иначе
1064   Если (!Property.IsClean(RewindFrameAndPhase))
1066     Если (!bRewindDataOptimization)
1069       Вызывает CopyDataFromObject(Property.WriteAccessMonotonic(CurFrameAndPhase, PropertiesPool), *Obj)
1071     Вызывает RewindFunc(Obj, *Property.Read(RewindFrameAndPhase, PropertiesPool))
1072     Возвращает true
1075 Возвращает false
```

<a id="sym-1401130"></a>

## Chaos::FRewindData::RewindToFrame::__anona2b099700a02

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 1171 · function

```
Chaos::FRewindData::RewindToFrame::__anona2b099700a02(auto Particle, const auto& Data)
```

Лямбда AST · строки 1171–1171

```
1171 Захват лямбды — [&]
1171 Вызывает Particle->SetXR(Data)
```

<a id="sym-1401131"></a>

## Chaos::FRewindData::RewindToFrame::__anona2b099700b02

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 1172 · function

```
Chaos::FRewindData::RewindToFrame::__anona2b099700b02(auto Particle, const auto& Data)
```

Лямбда AST · строки 1172–1172

```
1172 Захват лямбды — []
1172 Вызывает Particle->SetV(Data.V())
1172 Вызывает Particle->SetW(Data.W())
```

<a id="sym-1401132"></a>

## Chaos::FRewindData::RewindToFrame::__anona2b099700c02

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 1174 · function

```
Chaos::FRewindData::RewindToFrame::__anona2b099700c02(auto Particle, const auto& Data)
```

Лямбда AST · строки 1174–1177

```
1173 Захват лямбды — [Evolution]
1175 Вызывает Evolution->InvalidateParticle(Particle)
1176 Вызывает Particle->SetNonFrequentData(Data)
```

<a id="sym-1401133"></a>

## Chaos::FRewindData::RewindToFrame::__anona2b099700d02

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 1179 · function

```
Chaos::FRewindData::RewindToFrame::__anona2b099700d02(auto Particle, const auto& Data)
```

Лямбда AST · строки 1179–1185

```
1178 Захват лямбды — [Evolution]
1180 Если (Data.GetMode() != EKinematicTargetMode::None)
1182   Вызывает Particle->SetKinematicTarget(Data)
1183   Вызывает Evolution->GetParticles().MarkMovingKinematic(Particle->Handle())
```

<a id="sym-1401134"></a>

## Chaos::FRewindData::RewindToFrame::__anona2b099700e02

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 1186 · function

```
Chaos::FRewindData::RewindToFrame::__anona2b099700e02(auto Particle, const auto& Data)
```

Лямбда AST · строки 1186–1186

```
1186 Захват лямбды — []
1186 Вызывает Particle->SetDynamics(Data)
```

<a id="sym-1401135"></a>

## Chaos::FRewindData::RewindToFrame::__anona2b099700f02

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 1187 · function

```
Chaos::FRewindData::RewindToFrame::__anona2b099700f02(auto Particle, const auto& Data)
```

Лямбда AST · строки 1187–1187

```
1187 Захват лямбды — [this]
1187 Вызывает Solver->SetParticleDynamicMisc(Particle, Data)
```

<a id="sym-1401136"></a>

## Chaos::FRewindData::RewindToFrame::__anona2b099701002

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 1188 · function

```
Chaos::FRewindData::RewindToFrame::__anona2b099701002(auto Particle, const auto& Data)
```

Лямбда AST · строки 1188–1188

```
1188 Захват лямбды — []
1188 Вызывает Particle->SetMassProps(Data)
```

<a id="sym-1401137"></a>

## Chaos::FRewindData::RewindToFrame::__anona2b099701102

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 1210 · function

```
ECollisionVisitorResult Chaos::FRewindData::RewindToFrame::__anona2b099701102(FPBDCollisionConstraint& Constraint)
```

Лямбда AST · строки 1210–1216

```
1209 Захват лямбды — []
1211 Перебор — for (FManifoldPoint& MP : Constraint.GetManifoldPoints())
1213   Записывает в MP.Flags.bHasStaticFrictionAnchor значение false
1215 Возвращает ECollisionVisitorResult::Continue
```

<a id="sym-1401138"></a>

## Chaos::FRewindData::TraceParticlesModifiedDuringRewind

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 1258 · function

```
void Chaos::FRewindData::TraceParticlesModifiedDuringRewind()
```

AST · строки 1258–1280

```
1260 Если (FChaosVisualDebuggerTrace::IsTracing() && CVDDC_ResimDetails->IsChannelEnabled())
1265   Если (ResimConsoleVars::bIsBubbleResimEnabled)
1267     Если (FPBDRigidsEvolution* Evolution = Solver ? Solver->GetEvolution() : nullptr)
1269       Вызывает CVD_TRACE_PARTICLES_VIEW(Evolution->GetParticles().GetActiveDynamicMovingKinematicParticlesView())
1272   Иначе
1274     Перебор — for (const FGeometryParticleHandle* GeometryParticle : ParticlesModifiedDuringRewind)
1276       Вызывает CVD_TRACE_PARTICLE(GeometryParticle)
```

<a id="sym-1401139"></a>

## Chaos::FRewindData::EndResim

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 1283 · function

```
void Chaos::FRewindData::EndResim()
```

AST · строки 1283–1305

```
1285 Вызывает CVD_SCOPE_TRACE_SOLVER_STEP(CVDDC_ResimDetails, TEXT("End Resim"))
1286 Вызывает QUICK_SCOPE_CYCLE_COUNTER(ChaosRewindAndResim_EndResim)
1289 Вызывает UnfreezeParticlesOutsideResimBubbles()
1292 Вызывает ResimBubbles.Empty()
1294 Ветка препроцессора — #if WITH_CHAOS_VISUAL_DEBUGGER
1295   Вызывает ParticlesModifiedDuringRewind.Empty()
1299 Объявляет — const uint64 ResimCycles = FPlatformTime::Cycles64() - ResimStartCycleCounter;
1300 Объявляет — const uint64 BudgetCycles = Solver ? static_cast<uint64>(Solver->GetAsyncDeltaTime() / FPlatformTime::GetSecondsPerCycle64()) : 0;
1301 Если (ResimCycles > BudgetCycles)
1303   Записывает в ResimPerformanceCooldownCycleCounter значение FPlatformTime::Cycles64() + (ResimCycles - BudgetCycles)
```

<a id="sym-1401140"></a>

## Chaos::FRewindData::StepNonResimParticles

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 1307 · function

```
void Chaos::FRewindData::StepNonResimParticles(const int32 Frame)
```

AST · строки 1307–1500

```
1309 Вызывает QUICK_SCOPE_CYCLE_COUNTER(ChaosRewindAndResim_StepNonResimParticles)
1310 Вызывает CVD_SCOPE_TRACE_SOLVER_STEP(CVDDC_ResimDetails, TEXT("Step Non Resim Particles"))
1312 Объявляет — const FFrameAndPhase FrameAndPhase{ Frame, FFrameAndPhase::PrePushData };
1313 Объявляет — auto RewindHelper = [FrameAndPhase, this](auto Obj, auto& Property, const auto& RewindFunc) -> bool { if (auto Val = Property.Read(FrameAndPhase, PropertiesPool)) { return RewindFunc(Obj, *Val); } return false; };
1322 Если (bRewindDataOptimization)
1324   Вызывает DynamicHandlesUpdateHolder.Reset(0)
1325   Вызывает SleepingHandlesUpdateHolder.Reset(0)
1326   Вызывает StaticHandlesUpdateHolder.Reset(0)
1327   Вызывает KinematicHandlesUpdateHolder.Reset(0)
1330 Перебор — for (FDirtyParticleInfo& DirtyParticleInfo : DirtyParticles)
1332   Объявляет — FGeometryParticleHandle* GeometryParticle = DirtyParticleInfo.GetObjectPtr();
1334   Если (GeometryParticle->ResimType() != EResimType::ResimAsFollower)
1336     Переходит к следующей итерации — continue;
1339   Объявляет — FKinematicGeometryParticleHandle* KinematicParticle = GeometryParticle->CastToKinematicParticle();
1340   Объявляет — FPBDRigidParticleHandle* RigidParticle = GeometryParticle->CastToRigidParticle();
1342   Объявляет — bool bHasChanged = false;
1343   Объявляет — const FGeometryParticleStateBase& History = DirtyParticleInfo.GetHistory();
1345   Если (KinematicParticle)
1348     Объявляет — static const FKinematicTarget DefaultKinematicTarget = FKinematicTarget();
1349     Вызывает KinematicParticle->SetKinematicTarget(DefaultKinematicTarget)
1353   Записывает в bHasChanged значение RewindHelper(GeometryParticle, History.ParticlePositionRotation, [](auto Particle, const auto& Data) -> bool { if (Particle->GetX() != Data.GetX() || Particle->GetR() != Data.GetR()) { Particle->SetXR(Data); return true; } return false; })
1364   Обновляет bHasChanged операцией |= с RewindHelper(KinematicParticle, History.Velocities, [](auto Particle, const auto& Data) -> bool { if (Particle->GetV() != Data.GetV() || Particle->GetW() != Data.GetW()) { Particle->SetV(Data.GetV()); Particle->SetW(Data.GetW()); return true; } return false; })
1375   Обновляет bHasChanged операцией |= с RewindHelper(KinematicParticle, History.KinematicTarget, [this](auto Particle, const FKinematicTarget& Data) -> bool { if (Data.GetMode() != EKinematicTargetMode::None) { Particle->SetKinematicTarget(Data); if (!bRewindDataOptimization) { Solver->GetEvolution()->GetParticles().MarkMovingKinematic(Particle->Handle()); // Update SOA views with this particle as being moving kinematic } return true; } return false; })
1389   Если (bRewindDataOptimization)
1392     Обновляет bHasChanged операцией |= с RewindHelper(RigidParticle, History.DynamicsMisc, [this, bHasChanged](auto Particle, const auto& Data) -> bool { if (Particle == nullptr) { return false; } bool bAppliedChange = false; if (Particle->Disabled() != Data.Disabled()) { if (Data.Disabled()) { Solver->GetEvolution()->DisableParticle(Particle); } else { Solver->GetEvolution()->EnableParticle(Particle); } bAppliedChange |= true; } if (Particle->ObjectState() != Data.ObjectState()) { bAppliedChange = true; } if (bHasChanged || bAppliedChange) { switch (Data.ObjectState()) { case EObjectStateType::Dynamic: { // If the particle is dynamic we must fix the collision anchors so that friction doesn't undo the movement Particle->ParticleCollisions().VisitCollisions( [this, Particle](FPBDCollisionConstraint& Collision) { Collision.UpdateParticleTransform(Particle); return ECollisionVisitorResult::Continue; }); DynamicHandlesUpdateHolder.Add(Particle); break; } case EObjectStateType::Sleeping: { SleepingHandlesUpdateHolder.Add(Particle); break; } case EObjectStateType::Static: { StaticHandlesUpdateHolder.Add(Particle); break; } case EObjectStateType::Kinematic: { KinematicHandlesUpdateHolder.Add(Particle); break; } } } return bAppliedChange; })
1456   Иначе
1459     Если (!bHasChanged)
1461       Переходит к следующей итерации — continue;
1464     Вызывает RewindHelper(GeometryParticle, History.NonFrequentData, [this](auto Particle, const auto& Data) -> bool { Solver->GetEvolution()->InvalidateParticle(Particle); // Clear collision/constraints before updating NonFrequentData Particle->SetNonFrequentData(Data); return true; })
1470     Вызывает RewindHelper(RigidParticle, History.Dynamics, [](auto Particle, const auto& Data) -> bool { Particle->SetDynamics(Data); return true; })
1471     Вызывает RewindHelper(RigidParticle, History.DynamicsMisc, [this](auto Particle, const auto& Data) -> bool { Solver->SetParticleDynamicMisc(Particle, Data); return true; })
1472     Вызывает RewindHelper(RigidParticle, History.MassProps, [](auto Particle, const auto& Data) -> bool { Particle->SetMassProps(Data); return true; })
1476   Ветка препроцессора — #if WITH_CHAOS_VISUAL_DEBUGGER
1477     Если (bHasChanged && RigidParticle && FChaosVisualDebuggerTrace::IsTracing() && CVDDC_ResimDetails->IsChannelEnabled())
1479       Вызывает CVD_TRACE_PARTICLE(RigidParticle)
1484 Если (bRewindDataOptimization)
1486   Если (FPBDRigidsEvolution* Evolution = Solver->GetEvolution())
1488     Вызывает QUICK_SCOPE_CYCLE_COUNTER(ChaosRewindAndResim_StepNonResimParticles_UpdateObjectsState)
1491     Вызывает Evolution->SetParticlesObjectState(DynamicHandlesUpdateHolder, EObjectStateType::Dynamic, false)
1492     Вызывает Evolution->SetParticlesObjectState(SleepingHandlesUpdateHolder, EObjectStateType::Sleeping, false)
1493     Вызывает Evolution->SetParticlesObjectState(StaticHandlesUpdateHolder, EObjectStateType::Static, false)
1494     Вызывает Evolution->SetParticlesObjectState(KinematicHandlesUpdateHolder, EObjectStateType::Kinematic, false)
1497     Вызывает Evolution->GetParticles().UpdateDirtyViews()
```

<a id="sym-1401141"></a>

## Chaos::FRewindData::StepNonResimParticles::__anona2b099701202

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 1314 · function

```
bool Chaos::FRewindData::StepNonResimParticles::__anona2b099701202(auto Obj, auto& Property, const auto& RewindFunc)
```

Лямбда AST · строки 1314–1320

```
1313 Захват лямбды — [FrameAndPhase, this]
1315 Если (auto Val = Property.Read(FrameAndPhase, PropertiesPool))
1317   Возвращает RewindFunc(Obj, *Val)
1319 Возвращает false
```

<a id="sym-1401142"></a>

## Chaos::FRewindData::StepNonResimParticles::__anona2b099701302

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 1354 · function

```
bool Chaos::FRewindData::StepNonResimParticles::__anona2b099701302(auto Particle, const auto& Data)
```

Лямбда AST · строки 1354–1361

```
1353 Захват лямбды — []
1355 Если (Particle->GetX() != Data.GetX() || Particle->GetR() != Data.GetR())
1357   Вызывает Particle->SetXR(Data)
1358   Возвращает true
1360 Возвращает false
```

<a id="sym-1401143"></a>

## Chaos::FRewindData::StepNonResimParticles::__anona2b099701402

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 1365 · function

```
bool Chaos::FRewindData::StepNonResimParticles::__anona2b099701402(auto Particle, const auto& Data)
```

Лямбда AST · строки 1365–1372

```
1364 Захват лямбды — []
1366 Если (Particle->GetV() != Data.GetV() || Particle->GetW() != Data.GetW())
1368   Вызывает Particle->SetV(Data.GetV())
1368   Вызывает Particle->SetW(Data.GetW())
1369   Возвращает true
1371 Возвращает false
```

<a id="sym-1401144"></a>

## Chaos::FRewindData::StepNonResimParticles::__anona2b099701502

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 1376 · function

```
bool Chaos::FRewindData::StepNonResimParticles::__anona2b099701502(auto Particle, const FKinematicTarget& Data)
```

Лямбда AST · строки 1376–1387

```
1375 Захват лямбды — [this]
1377 Если (Data.GetMode() != EKinematicTargetMode::None)
1379   Вызывает Particle->SetKinematicTarget(Data)
1380   Если (!bRewindDataOptimization)
1382     Вызывает Solver->GetEvolution()->GetParticles().MarkMovingKinematic(Particle->Handle())
1384   Возвращает true
1386 Возвращает false
```

<a id="sym-1401145"></a>

## Chaos::FRewindData::StepNonResimParticles::__anona2b099701602

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 1393 · function

```
bool Chaos::FRewindData::StepNonResimParticles::__anona2b099701602(auto Particle, const auto& Data)
```

Лямбда AST · строки 1393–1454

```
1392 Захват лямбды — [this, bHasChanged]
1394 Если (Particle == nullptr)
1396   Возвращает false
1399 Объявляет — bool bAppliedChange = false;
1400 Если (Particle->Disabled() != Data.Disabled())
1402   Если (Data.Disabled())
1404     Вызывает Solver->GetEvolution()->DisableParticle(Particle)
1406   Иначе
1408     Вызывает Solver->GetEvolution()->EnableParticle(Particle)
1410   Обновляет bAppliedChange операцией |= с true
1413 Если (Particle->ObjectState() != Data.ObjectState())
1415   Записывает в bAppliedChange значение true
1418 Если (bHasChanged || bAppliedChange)
1420   Выбор ветви — switch (Data.ObjectState())
1422     Ветка EObjectStateType::Dynamic
1425       Вызывает Particle->ParticleCollisions().VisitCollisions( [this, Particle](FPBDCollisionConstraint& Collision) { Collision.UpdateParticleTransform(Particle); return ECollisionVisitorResult::Continue; })
1432       Вызывает DynamicHandlesUpdateHolder.Add(Particle)
1433       Выходит из ближайшего цикла или switch — break;
1435     Ветка EObjectStateType::Sleeping
1437       Вызывает SleepingHandlesUpdateHolder.Add(Particle)
1438       Выходит из ближайшего цикла или switch — break;
1440     Ветка EObjectStateType::Static
1442       Вызывает StaticHandlesUpdateHolder.Add(Particle)
1443       Выходит из ближайшего цикла или switch — break;
1445     Ветка EObjectStateType::Kinematic
1447       Вызывает KinematicHandlesUpdateHolder.Add(Particle)
1448       Выходит из ближайшего цикла или switch — break;
1453 Возвращает bAppliedChange
```

<a id="sym-1401146"></a>

## Chaos::FRewindData::StepNonResimParticles::__anona2b099701602::__anona2b099701702

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 1427 · function

```
Chaos::FRewindData::StepNonResimParticles::__anona2b099701602::__anona2b099701702(FPBDCollisionConstraint& Collision)
```

Лямбда AST · строки 1427–1430

```
1426 Захват лямбды — [this, Particle]
1428 Вызывает Collision.UpdateParticleTransform(Particle)
1429 Возвращает ECollisionVisitorResult::Continue
```

<a id="sym-1401147"></a>

## Chaos::FRewindData::StepNonResimParticles::__anona2b099701802

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 1465 · function

```
bool Chaos::FRewindData::StepNonResimParticles::__anona2b099701802(auto Particle, const auto& Data)
```

Лямбда AST · строки 1465–1469

```
1464 Захват лямбды — [this]
1466 Вызывает Solver->GetEvolution()->InvalidateParticle(Particle)
1467 Вызывает Particle->SetNonFrequentData(Data)
1468 Возвращает true
```

<a id="sym-1401148"></a>

## Chaos::FRewindData::StepNonResimParticles::__anona2b099701902

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 1470 · function

```
bool Chaos::FRewindData::StepNonResimParticles::__anona2b099701902(auto Particle, const auto& Data)
```

Лямбда AST · строки 1470–1470

```
1470 Захват лямбды — []
1470 Вызывает Particle->SetDynamics(Data)
1470 Возвращает true
```

<a id="sym-1401149"></a>

## Chaos::FRewindData::StepNonResimParticles::__anona2b099701a02

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 1471 · function

```
bool Chaos::FRewindData::StepNonResimParticles::__anona2b099701a02(auto Particle, const auto& Data)
```

Лямбда AST · строки 1471–1471

```
1471 Захват лямбды — [this]
1471 Вызывает Solver->SetParticleDynamicMisc(Particle, Data)
1471 Возвращает true
```

<a id="sym-1401150"></a>

## Chaos::FRewindData::StepNonResimParticles::__anona2b099701b02

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 1472 · function

```
bool Chaos::FRewindData::StepNonResimParticles::__anona2b099701b02(auto Particle, const auto& Data)
```

Лямбда AST · строки 1472–1472

```
1472 Захват лямбды — []
1472 Вызывает Particle->SetMassProps(Data)
1472 Возвращает true
```

<a id="sym-1401151"></a>

## Chaos::FRewindData::DesyncIfNecessary

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 1503 · function

```
void Chaos::FRewindData::DesyncIfNecessary(TDirtyInfo & Info,const FFrameAndPhase FrameAndPhase)
```

AST · строки 1503–1518

```
1505 Вызывает ensure(IsResim())
1507 Объявляет — auto Handle = Info.GetObjectPtr();
1508 Объявляет — const auto& History = Info.GetHistory();
1510 Если (Handle->SyncState() == ESyncState::InSync && !History.template IsInSync<bSkipDynamics>(*Handle, FrameAndPhase, PropertiesPool))
1512   Если (!SkipDesyncTest)
1515     Вызывает DesyncObject(Info, FrameAndPhase)
```

<a id="sym-1401152"></a>

## Chaos::FRewindData::FinishFrame

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 1520 · function

```
void Chaos::FRewindData::FinishFrame()
```

AST · строки 1520–1591

```
1522 Вызывает QUICK_SCOPE_CYCLE_COUNTER(RewindDataFinishFrame)
1524 Если (IsResim())
1526   Объявляет — FFrameAndPhase FutureFrame{ CurFrame + 1, FFrameAndPhase::PrePushData };
1528   Объявляет — auto DesyncIfNecessaryHelper = [this, FutureFrame](auto& DirtyObjs) { for (auto& Info : DirtyObjs) { if (!Info.bResimAsFollower) { auto& Handle = *Info.GetObjectPtr(); if (Handle.ResimType() == EResimType::FullResim) { //solver doesn't affect dynamics, so no reason to test if they desynced from original sim //question: should we skip all other properties? dynamics is a commonly changed one but might be worth skipping everything solver skips DesyncIfNecessary</*bSkipDynamics=*/true>(Info, FutureFrame); } } } };
1545   Объявляет — auto FinalResimHelper = [this, FutureFrame](auto& DirtyObjs) { for (auto& Info : DirtyObjs) { if (!Info.bResimAsFollower) { auto& Handle = *Info.GetObjectPtr(); if (Handle.ResimType() == EResimType::FullResim) { //Last resim so mark as in sync Handle.SetSyncState(ESyncState::InSync); Handle.SetEnabledDuringResim(false); //Anything saved on upcoming frame (was done during rewind) can be removed since we are now at head Info.ClearPhaseAndFuture(FutureFrame); } } // Trying if this gets rid of the ensure on subsequent resims where some particles were left as hard desync, I don't know why // TODO: This needs urgent attention (retest, does it still happen?) because it may indicate something is not done correctly in bubble resim if (ResimConsoleVars::bIsBubbleResimEnabled) { auto& Handle = *Info.GetObjectPtr(); Handle.SetSyncState(ESyncState::InSync); } } };
1572   Объявляет — bool bIsFinalResim = IsFinalResim();
1574   Если (!bIsFinalResim)
1576     Если (!bRewindDataOptimization)
1578       Вызывает DesyncIfNecessaryHelper(DirtyParticles)
1579       Вызывает DesyncIfNecessaryHelper(DirtyJoints)
1582   Иначе
1584     Вызывает FinalResimHelper(DirtyParticles)
1585     Вызывает FinalResimHelper(DirtyJoints)
1589 Операция — ++CurFrame
1590 Записывает в LatestFrame значение FMath::Max(LatestFrame, CurFrame)
```

<a id="sym-1401153"></a>

## Chaos::FRewindData::FinishFrame::__anona2b099701c02

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 1529 · function

```
Chaos::FRewindData::FinishFrame::__anona2b099701c02(auto& DirtyObjs)
```

Лямбда AST · строки 1529–1543

```
1528 Захват лямбды — [this, FutureFrame]
1530 Перебор — for (auto& Info : DirtyObjs)
1532   Если (!Info.bResimAsFollower)
1534     Объявляет — auto& Handle = *Info.GetObjectPtr();
1535     Если (Handle.ResimType() == EResimType::FullResim)
1539       Вызывает DesyncIfNecessary</*bSkipDynamics=*/true>(Info, FutureFrame)
```

<a id="sym-1401154"></a>

## Chaos::FRewindData::FinishFrame::__anona2b099701d02

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 1546 · function

```
Chaos::FRewindData::FinishFrame::__anona2b099701d02(auto& DirtyObjs)
```

Лямбда AST · строки 1546–1570

```
1545 Захват лямбды — [this, FutureFrame]
1547 Перебор — for (auto& Info : DirtyObjs)
1549   Если (!Info.bResimAsFollower)
1551     Объявляет — auto& Handle = *Info.GetObjectPtr();
1552     Если (Handle.ResimType() == EResimType::FullResim)
1555       Вызывает Handle.SetSyncState(ESyncState::InSync)
1556       Вызывает Handle.SetEnabledDuringResim(false)
1559       Вызывает Info.ClearPhaseAndFuture(FutureFrame)
1564   Если (ResimConsoleVars::bIsBubbleResimEnabled)
1566     Объявляет — auto& Handle = *Info.GetObjectPtr();
1567     Вызывает Handle.SetSyncState(ESyncState::InSync)
```

<a id="sym-1401155"></a>

## Chaos::FRewindData::SkipFrames

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 1593 · function

```
void Chaos::FRewindData::SkipFrames(int32 NumFramesToSkip)
```

AST · строки 1593–1599

```
1597 Обновляет CurFrame операцией += с NumFramesToSkip
1598 Записывает в LatestFrame значение FMath::Max(LatestFrame, CurFrame)
```

<a id="sym-1401156"></a>

## Chaos::FRewindData::DumpHistory_Internal

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 1601 · function

```
void Chaos::FRewindData::DumpHistory_Internal(const int32 FramePrintOffset,const FString & Filename)
```

AST · строки 1601–1629

```
1603 Объявляет — FStringOutputDevice Out;
1604 Объявляет — const int32 EarliestFrame = LatestFrame - FramesSaved;
1605 Цикл — for(int32 Frame = EarliestFrame; Frame < CurFrame; ++Frame)
1607   Цикл — for (int32 Phase = 0; Phase < FFrameAndPhase::EParticleHistoryPhase::NumPhases; ++Phase)
1609     Перебор — for(const FDirtyParticleInfo& Info : DirtyParticles)
1611       Вызывает Out.Logf(TEXT("Frame:%d Phase:%d\n"), Frame + FramePrintOffset, Phase)
1612       Объявляет — FGeometryParticleState State = GetPastStateAtFrame(*Info.GetObjectPtr(), Frame, (FFrameAndPhase::EParticleHistoryPhase)Phase);
1613       Вызывает Out.Logf(TEXT("%s\n"), *State.ToString())
1616     Перебор — for (const FDirtyJointInfo& Info : DirtyJoints)
1618       Вызывает Out.Logf(TEXT("Frame:%d Phase:%d\n"), Frame + FramePrintOffset, Phase)
1620       Объявляет — FJointState State = GetPastJointStateAtFrame(*Info.GetObjectPtr(), Frame, (FFrameAndPhase::EParticleHistoryPhase)Phase);
1621       Вызывает Out.Logf(TEXT("%s\n"), *State.ToString())
1626 Объявляет — FString Path = FPaths::ProfilingDir() + FString::Printf(TEXT("/RewindData/%s_%d_%d.txt"), *Filename, EarliestFrame + FramePrintOffset, CurFrame - 1 + FramePrintOffset);
1627 Вызывает FFileHelper::SaveStringToFile(Out, *Path)
1628 Вызывает UE_LOGF(LogChaos, Warning, "Saved:%ls", *Path)
```

<a id="sym-1401157"></a>

## Chaos::FRewindData::GetUseCollisionResimCache

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 1631 · function

```
bool Chaos::FRewindData::GetUseCollisionResimCache() const
```

AST · строки 1631–1634

```
1633 Возвращает Solver ? Solver->GetUseCollisionResimCache() : false
```

<a id="sym-1401158"></a>

## Chaos::FRewindData::ResizeRewindDataIfNeeded

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 1639 · function

```
void Chaos::FRewindData::ResizeRewindDataIfNeeded()
```

AST · строки 1639–1656

```
1641 Если (!AllowResizingFromTickTrate || ResizeHistoryFromTickRate != 1)
1643   Завершает вызов без значения
1647 Если (Solver && !IsResim() && FMath::IsNearlyEqual(InitializedDeltaTime, Solver->GetAsyncDeltaTime()) == false)
1649   Вызывает Solver->EnableRewindCapture()
1650   Вызывает BlockResim()
1651   Если (RewindDataResize.IsBound())
1653     Вызывает RewindDataResize.Broadcast(Managers.Capacity())
```

<a id="sym-1401159"></a>

## Chaos::FRewindData::AdvanceFrameImp

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 1661 · function

```
void Chaos::FRewindData::AdvanceFrameImp(IResimCacheBase * ResimCache)
```

AST · строки 1661–1754

```
1663 Вызывает ResizeRewindDataIfNeeded()
1665 Записывает в FramesSaved значение FMath::Min(FramesSaved + 1, static_cast<int32>(Managers.Capacity()))
1667 Объявляет — const bool bHasResimCache = ResimCache != nullptr;
1668 Объявляет — const int32 EarliestFrame = CurFrame - FramesSaved;
1669 Объявляет — const FFrameAndPhase FrameAndPhase{ CurFrame, FFrameAndPhase::PostCallbacks };
1671 Объявляет — auto AdvanceHelper = [this, EarliestFrame, FrameAndPhase](auto& DirtyObjects, const auto& DesyncFunc, const auto& AdvanceDirtyFunc) { const int32 InitialNumDirtyObjects = DirtyObjects.Num(); for (int32 DirtyIdx = InitialNumDirtyObjects - 1; DirtyIdx >= 0; --DirtyIdx) { auto& Info = DirtyObjects.GetDenseAt(DirtyIdx); ensure(IsResimAndInSync(*Info.GetObjectPtr()) || Info.GetHistory().IsClean(FrameAndPhase)); //Sim hasn't run yet so PostCallbacks (sim results) should be clean
	
			//if hasn't changed in a while stop tracking if (Info.LastDirtyFrame < EarliestFrame && !IsResim()) { RemoveObject(Info.GetObjectPtr(), EAllowShrinking::No); } else { auto Handle = Info.GetObjectPtr(); Info.bResimAsFollower = Handle->ResimType() == EResimType::ResimAsFollower; if (IsResim()) { if (!bRewindDataOptimization && Handle->ResimType() == EResimType::FullResim) { DesyncIfNecessary</*bSkipDynamics=*/false>(Info, FrameAndPhase); } if (Handle->SyncState() != ESyncState::InSync && !SkipDesyncTest) { Handle->SetEnabledDuringResim(true); //for now just mark anything out of sync as resim enabled. TODO: use bubble DesyncFunc(Handle); } Info.bNeedsResim = false; } AdvanceDirtyFunc(Info, Handle); } } if (InitialNumDirtyObjects > 0) { DirtyObjects.Shrink(); } };
1715 Объявляет — TArray<FGeometryParticleHandle*> DesyncedParticles;
1716 Если (IsResim() && bHasResimCache)
1718   Вызывает DesyncedParticles.Reserve(DirtyParticles.Num())
1721 Вызывает AdvanceHelper(DirtyParticles, [&DesyncedParticles, bHasResimCache](FGeometryParticleHandle* DesyncedHandle) { if (bHasResimCache) { DesyncedParticles.Add(DesyncedHandle); } }, [this, FrameAndPhase](FDirtyParticleInfo& Info, FGeometryParticleHandle* Handle) { if (!bRewindDataOptimization && Info.DirtyDynamics == CurFrame && !IsResimAndInSync(*Handle)) { //we only need to check the cast because right now there's no property system on PT, so any time a sim callback touches a particle we just mark it as dirty dynamics if (auto Rigid = Handle->CastToRigidParticle()) { //sim callback is finished so record the dynamics before solve starts Info.MarkDirty(CurFrame); FGeometryParticleStateBase& Latest = Info.GetHistory(); Latest.Dynamics.WriteAccessMonotonic(FrameAndPhase, PropertiesPool).CopyFrom(*Rigid); } } })
1745 Вызывает AdvanceHelper(DirtyJoints, [](const FPBDJointConstraintHandle*) {}, [](const FDirtyJointInfo&, const FPBDJointConstraintHandle*) {})
1750 Если (IsResim() && bHasResimCache)
1752   Вызывает ResimCache->SetDesyncedParticles(MoveTemp(DesyncedParticles))
```

<a id="sym-1401160"></a>

## Chaos::FRewindData::AdvanceFrameImp::__anona2b099701e02

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 1672 · function

```
Chaos::FRewindData::AdvanceFrameImp::__anona2b099701e02(auto& DirtyObjects, const auto& DesyncFunc, const auto& AdvanceDirtyFunc)
```

Лямбда AST · строки 1672–1713

```
1671 Захват лямбды — [this, EarliestFrame, FrameAndPhase]
1673 Объявляет — const int32 InitialNumDirtyObjects = DirtyObjects.Num();
1674 Цикл — for (int32 DirtyIdx = InitialNumDirtyObjects - 1; DirtyIdx >= 0; --DirtyIdx)
1676   Объявляет — auto& Info = DirtyObjects.GetDenseAt(DirtyIdx);
1678   Вызывает ensure(IsResimAndInSync(*Info.GetObjectPtr()) || Info.GetHistory().IsClean(FrameAndPhase))
1681   Если (Info.LastDirtyFrame < EarliestFrame && !IsResim())
1683     Вызывает RemoveObject(Info.GetObjectPtr(), EAllowShrinking::No)
1685   Иначе
1687     Объявляет — auto Handle = Info.GetObjectPtr();
1688     Записывает в Info.bResimAsFollower значение Handle->ResimType() == EResimType::ResimAsFollower
1690     Если (IsResim())
1692       Если (!bRewindDataOptimization && Handle->ResimType() == EResimType::FullResim)
1694         Вызывает DesyncIfNecessary</*bSkipDynamics=*/false>(Info, FrameAndPhase)
1697       Если (Handle->SyncState() != ESyncState::InSync && !SkipDesyncTest)
1699         Вызывает Handle->SetEnabledDuringResim(true)
1700         Вызывает DesyncFunc(Handle)
1703       Записывает в Info.bNeedsResim значение false
1706     Вызывает AdvanceDirtyFunc(Info, Handle)
1709 Если (InitialNumDirtyObjects > 0)
1711   Вызывает DirtyObjects.Shrink()
```

<a id="sym-1401161"></a>

## Chaos::FRewindData::AdvanceFrameImp::__anona2b099701f02

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 1723 · function

```
Chaos::FRewindData::AdvanceFrameImp::__anona2b099701f02(FGeometryParticleHandle* DesyncedHandle)
```

Лямбда AST · строки 1723–1728

```
1722 Захват лямбды — [&DesyncedParticles, bHasResimCache]
1724 Если (bHasResimCache)
1726   Вызывает DesyncedParticles.Add(DesyncedHandle)
```

<a id="sym-1401162"></a>

## Chaos::FRewindData::AdvanceFrameImp::__anona2b099702002

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 1731 · function

```
Chaos::FRewindData::AdvanceFrameImp::__anona2b099702002(FDirtyParticleInfo& Info, FGeometryParticleHandle* Handle)
```

Лямбда AST · строки 1731–1743

```
1730 Захват лямбды — [this, FrameAndPhase]
1732 Если (!bRewindDataOptimization && Info.DirtyDynamics == CurFrame && !IsResimAndInSync(*Handle))
1735   Если (auto Rigid = Handle->CastToRigidParticle())
1738     Вызывает Info.MarkDirty(CurFrame)
1739     Объявляет — FGeometryParticleStateBase& Latest = Info.GetHistory();
1740     Вызывает Latest.Dynamics.WriteAccessMonotonic(FrameAndPhase, PropertiesPool).CopyFrom(*Rigid)
```

<a id="sym-1401163"></a>

## Chaos::FRewindData::AdvanceFrameImp::__anona2b099702102

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 1745 · function

```
Chaos::FRewindData::AdvanceFrameImp::__anona2b099702102(const FPBDJointConstraintHandle*)
```

Лямбда AST · строки 1745–1745

```
1745 Захват лямбды — []
1745 Пустое тело функции.
```

<a id="sym-1401164"></a>

## Chaos::FRewindData::AdvanceFrameImp::__anona2b099702202

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 1745 · function

```
Chaos::FRewindData::AdvanceFrameImp::__anona2b099702202(const FDirtyJointInfo&, const FPBDJointConstraintHandle*)
```

Лямбда AST · строки 1745–1745

```
1745 Захват лямбды — []
1745 Пустое тело функции.
```

<a id="sym-1401165"></a>

## Chaos::FRewindData::PushGTDirtyData

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 1760 · function

```
void Chaos::FRewindData::PushGTDirtyData(const FDirtyPropertiesManager & SrcManager,const int32 SrcDataIdx,const FDirtyProxy & Dirty,const FShapeDirtyData * ShapeDirtyData)
```

AST · строки 1760–1935

```
1763 Записывает в bNeedsSave значение true
1765 Объявляет — IPhysicsProxyBase* Proxy = Dirty.Proxy;
1766 Если (Proxy == nullptr)
1768   Завершает вызов без значения
1773 Объявляет — auto CopyHelper = [this, Proxy](auto Object, const auto& CopyFunc) -> bool { //Don't bother tracking static particles. We assume they stream in and out and don't need to be rewound //TODO: find a way to skip statics that stream in and out - gameplay can technically spawn/destroy these so we can't just ignore statics
		/*if(PTParticle->CastToKinematicParticle() == nullptr)
		{
			return;
		}*/

		//During a resim the same exact push data comes from gt
		//If the particle is already in sync, it will stay in sync so no need to touch history
		if (IsResim() && Object->SyncState() == ESyncState::InSync)
		{
			return false;
		}

		if (IsResim() && Proxy->GetInitializedStep() == CurFrame)
		{
			//Particle is reinitialized, since it's out of sync it must be at a different time //So make sure it's considered during resim
			//TODO: should check if in bubble
			Object->SetEnabledDuringResim(true);
		}

		auto& Info = FindOrAddDirtyObj(*Object, Proxy->IsInitialized() ? INDEX_NONE : CurFrame);
		Info.MarkDirty(CurFrame);
		auto& Latest = Info.GetHistory();

		//At this point all phases should be clean
		ensure(Latest.IsClean(FFrameAndPhase{ CurFrame, FFrameAndPhase::PrePushData }));

		//Most objects never change but may be created/destroyed often due to streaming
		//To avoid useless writes we call this function before PushData is processed.
		//This means we will skip objects that are streamed in since they never change
		//So if Proxy has initialized it means the particle isn't just streaming in, it's actually changing if (Info.InitializedOnStep < CurFrame) { CopyFunc(Latest); } ensure(Latest.IsClean(FFrameAndPhase{ CurFrame, FFrameAndPhase::PostPushData })); //PostPushData is untouched ensure(Latest.IsClean(FFrameAndPhase{ CurFrame, FFrameAndPhase::PostCallbacks })); //PostCallback is untouched return true; };
1819 Объявляет — auto DirtyPropHelper = [this, &Dirty](auto& Property, const EChaosPropertyFlags PropName, const auto& Object) { if (Dirty.PropertyData.IsDirty(PropName)) { auto& Data = Property.WriteAccessMonotonic(FFrameAndPhase{ CurFrame, FFrameAndPhase::PrePushData }, PropertiesPool); CopyDataFromObject(Data, Object); } };
1828 Выбор ветви — switch(Proxy->GetType())
1830   Ветка EPhysicsProxyType::SingleParticleProxy
1832     Объявляет — FSingleParticlePhysicsProxy* ParticleProxy = static_cast<FSingleParticlePhysicsProxy*>(Proxy);
1833     Если (ParticleProxy == nullptr)
1835       Выходит из ближайшего цикла или switch — break;
1838     Объявляет — FGeometryParticleHandle* PTParticle = ParticleProxy->GetHandle_LowLevel();
1839     Если (PTParticle == nullptr)
1841       Выходит из ближайшего цикла или switch — break;
1844     Если (bRewindDataOptimization)
1847       Если (FDirtyParticleInfo* DirtyParticleInfo = FindDirtyObj(*PTParticle))
1849         Вызывает DirtyParticleInfo->MarkDirty(CurFrame)
1851       Иначе
1854         Вызывает FindOrAddDirtyObj(*PTParticle, ParticleProxy->IsInitialized() ? INDEX_NONE : CurFrame)
1855         Вызывает CacheDirtyParticleData(PTParticle, FFrameAndPhase::PrePushData, /*bDirty*/true)
1857       Выходит из ближайшего цикла или switch — break;
1860     Объявляет — const bool bKeepRecording = CopyHelper(PTParticle, [PTParticle, &DirtyPropHelper](FGeometryParticleStateBase& Latest) { DirtyPropHelper(Latest.ParticlePositionRotation, EChaosPropertyFlags::XR, *PTParticle); DirtyPropHelper(Latest.NonFrequentData, EChaosPropertyFlags::NonFrequentData, *PTParticle); if (auto Kinematic = PTParticle->CastToKinematicParticle()) { DirtyPropHelper(Latest.Velocities, EChaosPropertyFlags::Velocities, *Kinematic); DirtyPropHelper(Latest.KinematicTarget, EChaosPropertyFlags::KinematicTarget, *Kinematic); if (auto Rigid = Kinematic->CastToRigidParticle()) { DirtyPropHelper(Latest.DynamicsMisc, EChaosPropertyFlags::DynamicMisc, *Rigid); DirtyPropHelper(Latest.MassProps, EChaosPropertyFlags::MassProps, *Rigid); } } });
1878     Если (bKeepRecording)
1881       Если (auto NewData = Dirty.PropertyData.FindDynamics(SrcManager, SrcDataIdx))
1883         Объявляет — FDirtyParticleInfo& Info = FindOrAddDirtyObj(*PTParticle, ParticleProxy->IsInitialized() ? INDEX_NONE : CurFrame);
1884         Вызывает Info.MarkDirty(CurFrame)
1885         Объявляет — FGeometryParticleStateBase& Latest = Info.GetHistory();
1886         Объявляет — const FFrameAndPhase PostPushData{ CurFrame, FFrameAndPhase::PostPushData };
1887         Записывает в Latest.Dynamics.WriteAccessMonotonic(PostPushData, PropertiesPool) значение *NewData
1888         Записывает в Info.DirtyDynamics значение CurFrame
1890         Вызывает ensure(Latest.IsCleanExcludingDynamics(PostPushData))
1893     Выходит из ближайшего цикла или switch — break;
1895   Ветка EPhysicsProxyType::JointConstraintType
1897     Объявляет — FJointConstraintPhysicsProxy* JointProxy = static_cast<FJointConstraintPhysicsProxy*>(Proxy);
1898     Если (JointProxy == nullptr)
1900       Выходит из ближайшего цикла или switch — break;
1902     Объявляет — FPBDJointConstraintHandle* Joint = JointProxy->GetHandle();
1903     Если (Joint == nullptr)
1905       Выходит из ближайшего цикла или switch — break;
1908     Если (bRewindDataOptimization)
1911       Если (FDirtyJointInfo* DirtyJointInfo = FindDirtyObj(*Joint))
1913         Вызывает DirtyJointInfo->MarkDirty(CurFrame)
1915       Иначе
1918         Вызывает FindOrAddDirtyObj(*Joint, JointProxy->IsInitialized() ? INDEX_NONE : CurFrame)
1919         Вызывает CacheDirtyJointData(Joint, FFrameAndPhase::PrePushData, /*bDirty*/true)
1921       Выходит из ближайшего цикла или switch — break;
1924     Вызывает CopyHelper(Joint, [Joint, &DirtyPropHelper](FJointStateBase& Latest) { DirtyPropHelper(Latest.JointSettings, EChaosPropertyFlags::JointSettings, *Joint); })
1928     Выходит из ближайшего цикла или switch — break;
1930   Ветка default
1932     Вызывает ensure(false)
```

<a id="sym-1401166"></a>

## Chaos::FRewindData::PushGTDirtyData::__anona2b099702302

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 1774 · function

```
bool Chaos::FRewindData::PushGTDirtyData::__anona2b099702302(auto Object, const auto& CopyFunc)
```

Лямбда AST · строки 1774–1817

```
1773 Захват лямбды — [this, Proxy]
1784 Если (IsResim() && Object->SyncState() == ESyncState::InSync)
1786   Возвращает false
1789 Если (IsResim() && Proxy->GetInitializedStep() == CurFrame)
1794   Вызывает Object->SetEnabledDuringResim(true)
1797 Объявляет — auto& Info = FindOrAddDirtyObj(*Object, Proxy->IsInitialized() ? INDEX_NONE : CurFrame);
1798 Вызывает Info.MarkDirty(CurFrame)
1799 Объявляет — auto& Latest = Info.GetHistory();
1802 Вызывает ensure(Latest.IsClean(FFrameAndPhase{ CurFrame, FFrameAndPhase::PrePushData }))
1808 Если (Info.InitializedOnStep < CurFrame)
1810   Вызывает CopyFunc(Latest)
1813 Вызывает ensure(Latest.IsClean(FFrameAndPhase{ CurFrame, FFrameAndPhase::PostPushData }))
1814 Вызывает ensure(Latest.IsClean(FFrameAndPhase{ CurFrame, FFrameAndPhase::PostCallbacks }))
1816 Возвращает true
```

<a id="sym-1401167"></a>

## Chaos::FRewindData::PushGTDirtyData::__anona2b099702402

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 1820 · function

```
Chaos::FRewindData::PushGTDirtyData::__anona2b099702402(auto& Property, const EChaosPropertyFlags PropName, const auto& Object)
```

Лямбда AST · строки 1820–1826

```
1819 Захват лямбды — [this, &Dirty]
1821 Если (Dirty.PropertyData.IsDirty(PropName))
1823   Объявляет — auto& Data = Property.WriteAccessMonotonic(FFrameAndPhase{ CurFrame, FFrameAndPhase::PrePushData }, PropertiesPool);
1824   Вызывает CopyDataFromObject(Data, Object)
```

<a id="sym-1401168"></a>

## Chaos::FRewindData::PushGTDirtyData::__anona2b099702502

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 1861 · function

```
Chaos::FRewindData::PushGTDirtyData::__anona2b099702502(FGeometryParticleStateBase& Latest)
```

Лямбда AST · строки 1861–1876

```
1860 Захват лямбды — [PTParticle, &DirtyPropHelper]
1862 Вызывает DirtyPropHelper(Latest.ParticlePositionRotation, EChaosPropertyFlags::XR, *PTParticle)
1863 Вызывает DirtyPropHelper(Latest.NonFrequentData, EChaosPropertyFlags::NonFrequentData, *PTParticle)
1865 Если (auto Kinematic = PTParticle->CastToKinematicParticle())
1867   Вызывает DirtyPropHelper(Latest.Velocities, EChaosPropertyFlags::Velocities, *Kinematic)
1868   Вызывает DirtyPropHelper(Latest.KinematicTarget, EChaosPropertyFlags::KinematicTarget, *Kinematic)
1870   Если (auto Rigid = Kinematic->CastToRigidParticle())
1872     Вызывает DirtyPropHelper(Latest.DynamicsMisc, EChaosPropertyFlags::DynamicMisc, *Rigid)
1873     Вызывает DirtyPropHelper(Latest.MassProps, EChaosPropertyFlags::MassProps, *Rigid)
```

<a id="sym-1401169"></a>

## Chaos::FRewindData::PushGTDirtyData::__anona2b099702602

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 1925 · function

```
Chaos::FRewindData::PushGTDirtyData::__anona2b099702602(FJointStateBase& Latest)
```

Лямбда AST · строки 1925–1927

```
1924 Захват лямбды — [Joint, &DirtyPropHelper]
1926 Вызывает DirtyPropHelper(Latest.JointSettings, EChaosPropertyFlags::JointSettings, *Joint)
```

<a id="sym-1401170"></a>

## Chaos::FRewindData::SpawnProxyIfNeeded

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 1937 · function

```
void Chaos::FRewindData::SpawnProxyIfNeeded(FSingleParticlePhysicsProxy & Proxy)
```

AST · строки 1937–1952

```
1939 Если (Proxy.GetInitializedStep() > CurFrame)
1941   Объявляет — FGeometryParticleHandle* Handle = Proxy.GetHandle_LowLevel();
1942   Объявляет — FDirtyParticleInfo& Info = FindOrAddDirtyObj(*Handle, CurFrame);
1944   Вызывает Solver->GetEvolution()->EnableParticle(Handle)
1945   Если (Proxy.GetInitializedStep() != CurFrame)
1947     Вызывает DesyncObject(Info, FFrameAndPhase{ Proxy.GetInitializedStep(), FFrameAndPhase::PrePushData })
1948     Вызывает Proxy.SetInitialized(CurFrame)
1949     Записывает в Info.InitializedOnStep значение CurFrame
```

<a id="sym-1401171"></a>

## Chaos::FRewindData::DisableInHistoryFromFrame

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 1954 · function

```
void Chaos::FRewindData::DisableInHistoryFromFrame(IPhysicsProxyBase * PhysicsProxy,int32 DisableFromFrame)
```

AST · строки 1954–2049

```
1956 Если (!Solver || !Solver->GetEvolution())
1958   Завершает вызов без значения
1962 Если (DisableFromFrame == INDEX_NONE)
1964   Записывает в DisableFromFrame значение LatestFrame - FMath::RoundToInt32(NumPredictedFramesAverage)
1967 Объявляет — auto DisableInHistoryHelper = [&, DisableFromFrame](const FGeometryParticleHandle* Handle) { if (FDirtyParticleInfo* Info = FindDirtyObj(*Handle)) { FGeometryParticleStateBase& History = Info->GetHistory(); FFrameAndPhase FrameAndPhase { DisableFromFrame , FFrameAndPhase::PrePushData }; for (int32 Frame = DisableFromFrame; Frame <= LatestFrame; Frame++) { FrameAndPhase.Frame = Frame; // Check if we have particle data in history to overwrite if (!History.DynamicsMisc.IsClean(FrameAndPhase)) { FParticleDynamicMisc& DynamicsMisc = History.DynamicsMisc.Insert(FrameAndPhase, PropertiesPool); DynamicsMisc.SetDisabled(true); } // Check if we have target state data in history to overwrite if (!History.TargetStates.IsClean(FrameAndPhase)) { FParticleDynamicMisc& DynamicsMisc = History.TargetStates.Insert(FrameAndPhase, PropertiesPool); DynamicsMisc.SetDisabled(true); } } } };
1994 Если (PhysicsProxy)
1996   Выбор ветви — switch (PhysicsProxy->GetType())
1998     Ветка EPhysicsProxyType::SingleParticleProxy
2000       Если (const FSingleParticlePhysicsProxy* Proxy = static_cast<const FSingleParticlePhysicsProxy*>(PhysicsProxy))
2002         Если (const FGeometryParticleHandle* Handle = Proxy->GetHandle_LowLevel())
2004           Вызывает DisableInHistoryHelper(Handle)
2007       Выходит из ближайшего цикла или switch — break;
2009     Ветка EPhysicsProxyType::ClusterUnionProxy
2011       Если (const FClusterUnionPhysicsProxy* Proxy = static_cast<const FClusterUnionPhysicsProxy*>(PhysicsProxy))
2013         Если (const FGeometryParticleHandle* Handle = Proxy->GetParticle_Internal())
2015           Вызывает DisableInHistoryHelper(Handle)
2018           Объявляет — FClusterUnionManager& ClusterUnionManager = Solver->GetEvolution()->GetRigidClustering().GetClusterUnionManager();
2019           Если (const Chaos::FClusterUnion* Union = ClusterUnionManager.FindClusterUnionFromParticle(Handle->CastToRigidParticle()))
2021             Перебор — for (Chaos::FPBDRigidParticleHandle* Child : Union->GeometryChildParticles)
2023               Если (Child)
2025                 Вызывает DisableInHistoryHelper(Child)
2031       Выходит из ближайшего цикла или switch — break;
2033     Ветка EPhysicsProxyType::GeometryCollectionType
2035       Если (const FGeometryCollectionPhysicsProxy* Proxy = static_cast<const FGeometryCollectionPhysicsProxy*>(PhysicsProxy))
2037         Перебор — for (const FGeometryParticleHandle* Handle : Proxy->GetUnorderedParticles_Internal())
2039           Если (Handle)
2041             Вызывает DisableInHistoryHelper(Handle)
2045       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1401172"></a>

## Chaos::FRewindData::DisableInHistoryFromFrame::__anona2b099702702

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 1968 · function

```
Chaos::FRewindData::DisableInHistoryFromFrame::__anona2b099702702(const FGeometryParticleHandle* Handle)
```

Лямбда AST · строки 1968–1992

```
1967 Захват лямбды — [&, DisableFromFrame]
1969 Если (FDirtyParticleInfo* Info = FindDirtyObj(*Handle))
1971   Объявляет — FGeometryParticleStateBase& History = Info->GetHistory();
1972   Объявляет — FFrameAndPhase FrameAndPhase { DisableFromFrame , FFrameAndPhase::PrePushData };
1973   Цикл — for (int32 Frame = DisableFromFrame; Frame <= LatestFrame; Frame++)
1975     Записывает в FrameAndPhase.Frame значение Frame
1978     Если (!History.DynamicsMisc.IsClean(FrameAndPhase))
1980       Объявляет — FParticleDynamicMisc& DynamicsMisc = History.DynamicsMisc.Insert(FrameAndPhase, PropertiesPool);
1981       Вызывает DynamicsMisc.SetDisabled(true)
1985     Если (!History.TargetStates.IsClean(FrameAndPhase))
1987       Объявляет — FParticleDynamicMisc& DynamicsMisc = History.TargetStates.Insert(FrameAndPhase, PropertiesPool);
1988       Вызывает DynamicsMisc.SetDisabled(true)
```

<a id="sym-1401173"></a>

## Chaos::FRewindData::CachePreResimState

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 2051 · function

```
void Chaos::FRewindData::CachePreResimState(FGeometryParticleHandle & Handle)
```

AST · строки 2051–2121

```
2053 Если (!Solver || !Solver->GetEvolution())
2055   Завершает вызов без значения
2058 Объявляет — const IPhysicsProxyBase* PhysicsProxy = Handle.PhysicsProxy();
2059 Если (!PhysicsProxy || PhysicsProxy->GetMarkedDeleted())
2061   Завершает вызов без значения
2065 Объявляет — auto FindOrAddPreResimState = [this](FGeometryParticleHandle* ParticleHandle) -> FParticleSimpleState& { if (FParticleSimpleState* Found = DirtyParticlePreResimState.Find(ParticleHandle)) { return *Found; } return DirtyParticlePreResimState.Add(ParticleHandle, FParticleSimpleState(*ParticleHandle)); };
2075 Объявляет — auto CacheState = [&](FGeometryParticleHandle* ParticleHandle) { if (!ParticleHandle) { return; } if (const FPBDRigidParticleHandle* RigidParticle = ParticleHandle->CastToRigidParticle()) { if (RigidParticle->Disabled()) { return; } } FParticleSimpleState& PreResimState = FindOrAddPreResimState(ParticleHandle); // Cache dirty particle XR before a resimulation PreResimState.CacheXR(ParticleHandle->GetX(), ParticleHandle->GetR()); /** Cache dirty kinematic or rigid particle VW before a resimulation * NOTE: Rigids are based on kinematic so can always cast to kinematic */ if (FKinematicGeometryParticleHandle* KinematicHandle = ParticleHandle->CastToKinematicParticle()) { PreResimState.CacheVW(KinematicHandle->GetV(), KinematicHandle->GetW()); } };
2104 Вызывает CacheState(&Handle)
2107 Если (PhysicsProxy->GetType() == EPhysicsProxyType::ClusterUnionProxy)
2109   Объявляет — FClusterUnionManager& ClusterUnionManager = Solver->GetEvolution()->GetRigidClustering().GetClusterUnionManager();
2110   Если (const Chaos::FClusterUnion* Union = ClusterUnionManager.FindClusterUnionFromParticle(Handle.CastToRigidParticle()))
2112     Перебор — for (Chaos::FPBDRigidParticleHandle* Child : Union->GeometryChildParticles)
2114       Если (Child)
2116         Вызывает CacheState(Child)
```

<a id="sym-1401174"></a>

## Chaos::FRewindData::CachePreResimState::__anona2b099702802

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 2066 · function

```
FParticleSimpleState & Chaos::FRewindData::CachePreResimState::__anona2b099702802(FGeometryParticleHandle* ParticleHandle)
```

Лямбда AST · строки 2066–2073

```
2065 Захват лямбды — [this]
2067 Если (FParticleSimpleState* Found = DirtyParticlePreResimState.Find(ParticleHandle))
2069   Возвращает *Found
2072 Возвращает DirtyParticlePreResimState.Add(ParticleHandle, FParticleSimpleState(*ParticleHandle))
```

<a id="sym-1401175"></a>

## Chaos::FRewindData::CachePreResimState::__anona2b099702902

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 2076 · function

```
Chaos::FRewindData::CachePreResimState::__anona2b099702902(FGeometryParticleHandle* ParticleHandle)
```

Лямбда AST · строки 2076–2101

```
2075 Захват лямбды — [&]
2077 Если (!ParticleHandle)
2079   Завершает вызов без значения
2082 Если (const FPBDRigidParticleHandle* RigidParticle = ParticleHandle->CastToRigidParticle())
2084   Если (RigidParticle->Disabled())
2086     Завершает вызов без значения
2090 Объявляет — FParticleSimpleState& PreResimState = FindOrAddPreResimState(ParticleHandle);
2093 Вызывает PreResimState.CacheXR(ParticleHandle->GetX(), ParticleHandle->GetR())
2097 Если (FKinematicGeometryParticleHandle* KinematicHandle = ParticleHandle->CastToKinematicParticle())
2099   Вызывает PreResimState.CacheVW(KinematicHandle->GetV(), KinematicHandle->GetW())
```

<a id="sym-1401176"></a>

## Chaos::FRewindData::GetPreResimState

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 2123 · function

```
void Chaos::FRewindData::GetPreResimState(Chaos::FGeometryParticleHandle * GeometryParticle,FParticleSimpleState * & OutPreResimState)
```

AST · строки 2123–2126

```
2125 Записывает в OutPreResimState значение DirtyParticlePreResimState.Find(GeometryParticle)
```

<a id="sym-1401177"></a>

## Chaos::FRewindData::RemovePreResimState

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 2128 · function

```
void Chaos::FRewindData::RemovePreResimState(Chaos::FGeometryParticleHandle * GeometryParticle)
```

Передаёт управление DirtyParticlePreResimState.Remove с аргументами GeometryParticle, EAllowShrinking::No. Сам вызов записан как отдельная инструкция.

AST · строки 2128–2131

```
2130 Вызывает DirtyParticlePreResimState.Remove(GeometryParticle, EAllowShrinking::No)
```

<a id="sym-1401178"></a>

## Chaos::FRewindData::AccumulateErrorIfNecessary

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 2134 · function

```
void Chaos::FRewindData::AccumulateErrorIfNecessary(FGeometryParticleHandle & Obj,const FFrameAndPhase FrameAndPhase)
```

AST · строки 2134–2165

```
2136 Объявляет — FParticleSimpleState* PreResimState = DirtyParticlePreResimState.Find(&Obj);
2137 Если (!PreResimState)
2139   Завершает вызов без значения
2143 Объявляет — const FVec3 ErrorX = PreResimState->GetX() - Obj.GetX();
2144 Объявляет — FQuat ErrorR = Obj.GetR().Inverse() * PreResimState->GetR();
2145 Вызывает ErrorR.EnforceShortestArcWith(FQuat::Identity)
2146 Вызывает ErrorR.Normalize()
2149 Если (!ErrorX.IsNearlyZero(0.1) || !ErrorR.IsIdentity(0.02))
2152   Объявляет — FDirtyParticleErrorInfo& ErrorInfo = [&]() ->FDirtyParticleErrorInfo& { if (FDirtyParticleErrorInfo* Found = DirtyParticleErrors.Find(&Obj)) { return *Found; } return DirtyParticleErrors.Add(&Obj, FDirtyParticleErrorInfo(Obj)); }();
2163   Вызывает ErrorInfo.AccumulateError(ErrorX, ErrorR)
```

<a id="sym-1401179"></a>

## Chaos::FRewindData::AccumulateErrorIfNecessary::__anona2b099702a02

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 2153 · function

```
FDirtyParticleErrorInfo & Chaos::FRewindData::AccumulateErrorIfNecessary::__anona2b099702a02()
```

Лямбда AST · строки 2153–2160

```
2152 Захват лямбды — [&]
2154 Если (FDirtyParticleErrorInfo* Found = DirtyParticleErrors.Find(&Obj))
2156   Возвращает *Found
2159 Возвращает DirtyParticleErrors.Add(&Obj, FDirtyParticleErrorInfo(Obj))
```

<a id="sym-1401180"></a>

## Chaos::FRewindData::BufferPhysicsResults

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 2168 · function

```
void Chaos::FRewindData::BufferPhysicsResults(TMap<const IPhysicsProxyBase *,struct FDirtyRigidParticleReplicationErrorData> & DirtyRigidErrors)
```

AST · строки 2168–2207

```
2170 Если (IsFinalResim())
2172   Объявляет — FFrameAndPhase FutureFrame{ CurFrame + 1, FFrameAndPhase::PrePushData };
2174   Объявляет — auto ErrorDataHelper = [this, FutureFrame](auto& DirtyObjs) { for (auto& Info : DirtyObjs) { if (!Info.GetObjectPtr() || Info.GetObjectPtr()->ResimType() != EResimType::FullResim) { continue; } // Cache the correction offset after a resimulation AccumulateErrorIfNecessary(*Info.GetObjectPtr(), FutureFrame); } };
2188   Вызывает ErrorDataHelper(DirtyParticlePreResimState)
2189   Вызывает DirtyParticlePreResimState.Reset()
2192 Вызывает DirtyRigidErrors.Reserve(DirtyParticleErrors.Num())
2194 Перебор — for (const FDirtyParticleErrorInfo& ErrorInfo : DirtyParticleErrors)
2196   Объявляет — FDirtyRigidParticleReplicationErrorData ErrorData;
2197   Записывает в ErrorData.ErrorX значение ErrorInfo.GetErrorX()
2198   Записывает в ErrorData.ErrorR значение ErrorInfo.GetErrorR()
2200   Если (const IPhysicsProxyBase* PhysicsProxy = static_cast<const IPhysicsProxyBase*>(ErrorInfo.GetObjectPtr()->PhysicsProxy()))
2202     Вызывает DirtyRigidErrors.Add(PhysicsProxy, ErrorData)
2206 Вызывает DirtyParticleErrors.Reset()
```

<a id="sym-1401181"></a>

## Chaos::FRewindData::BufferPhysicsResults::__anona2b099702b02

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 2175 · function

```
Chaos::FRewindData::BufferPhysicsResults::__anona2b099702b02(auto& DirtyObjs)
```

Лямбда AST · строки 2175–2186

```
2174 Захват лямбды — [this, FutureFrame]
2176 Перебор — for (auto& Info : DirtyObjs)
2178   Если (!Info.GetObjectPtr() || Info.GetObjectPtr()->ResimType() != EResimType::FullResim)
2180     Переходит к следующей итерации — continue;
2184   Вызывает AccumulateErrorIfNecessary(*Info.GetObjectPtr(), FutureFrame)
```

<a id="sym-1401182"></a>

## Chaos::FRewindData::MarkDirtyFromPT

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 2209 · function

```
void Chaos::FRewindData::MarkDirtyFromPT(FGeometryParticleHandle & Handle)
```

AST · строки 2209–2269

```
2211 Если (bRewindDataOptimization)
2214   Если (FDirtyParticleInfo* DirtyParticleInfo = FindDirtyObj(Handle))
2216     Вызывает DirtyParticleInfo->MarkDirty(CurFrame)
2218   Иначе
2220     Вызывает CacheDirtyParticleData(&Handle, FFrameAndPhase::PrePushData, /*bDirty*/true)
2222   Завершает вызов без значения
2225 Объявляет — FDirtyParticleInfo& Info = FindOrAddDirtyObj(Handle);
2226 Записывает в Info.DirtyDynamics значение CurFrame
2228 Объявляет — const bool bRecordingHistory = !IsResimAndInSync(Handle);
2230 Вызывает Info.MarkDirty(CurFrame)
2231 Объявляет — FGeometryParticleStateBase& Latest = Info.GetHistory();
2238 Объявляет — const FFrameAndPhase FrameAndPhase{ CurFrame, FFrameAndPhase::PostPushData };
2240 Если (bRecordingHistory || Latest.ParticlePositionRotation.IsClean(FrameAndPhase))
2242   Если (auto Data = Latest.ParticlePositionRotation.WriteAccessNonDecreasing(FrameAndPhase, PropertiesPool))
2244     Вызывает Data->CopyFrom(Handle)
2248 Если (auto Kinematic = Handle.CastToKinematicParticle())
2250   Если (bRecordingHistory || Latest.Velocities.IsClean(FrameAndPhase))
2252     Если (auto Data = Latest.Velocities.WriteAccessNonDecreasing(FrameAndPhase, PropertiesPool))
2254       Вызывает Data->CopyFrom(*Kinematic)
2258   Если (auto Rigid = Kinematic->CastToRigidParticle())
2260     Если (bRecordingHistory || Latest.DynamicsMisc.IsClean(FrameAndPhase))
2262       Если (auto Data = Latest.DynamicsMisc.WriteAccessNonDecreasing(FrameAndPhase, PropertiesPool))
2264         Вызывает Data->CopyFrom(*Rigid)
```

<a id="sym-1401183"></a>

## Chaos::FRewindData::MarkDirtyJointFromPT

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 2271 · function

```
void Chaos::FRewindData::MarkDirtyJointFromPT(FPBDJointConstraintHandle & Handle)
```

AST · строки 2271–2304

```
2273 Если (bRewindDataOptimization)
2276   Если (FDirtyJointInfo* DirtyJointInfo = FindDirtyObj(Handle))
2278     Вызывает DirtyJointInfo->MarkDirty(CurFrame)
2280   Иначе
2282     Вызывает CacheDirtyJointData(&Handle, FFrameAndPhase::PrePushData, /*bDirty*/true)
2284   Завершает вызов без значения
2287 Объявляет — const bool bRecordingHistory = !IsResimAndInSync(Handle);
2289 Объявляет — FDirtyJointInfo& Info = FindOrAddDirtyObj(Handle);
2290 Вызывает Info.MarkDirty(CurFrame)
2291 Объявляет — FJointStateBase& Latest = Info.GetHistory();
2295 Объявляет — const FFrameAndPhase FrameAndPhase{ CurFrame, FFrameAndPhase::PostPushData };
2297 Если (bRecordingHistory || Latest.JointSettings.IsClean(FrameAndPhase))
2299   Если (auto Data = Latest.JointSettings.WriteAccessNonDecreasing(FrameAndPhase, PropertiesPool))
2301     Вызывает CopyDataFromObject(*Data, Handle)
```

<a id="sym-1401184"></a>

## Chaos::FRewindData::ClearPhaseAndFuture

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 2306 · function

```
void Chaos::FRewindData::ClearPhaseAndFuture(FGeometryParticleHandle & Handle,int32 Frame,FFrameAndPhase::EParticleHistoryPhase Phase)
```

AST · строки 2306–2311

```
2308 Объявляет — FDirtyParticleInfo& Info = FindOrAddDirtyObj(Handle);
2309 Объявляет — const FFrameAndPhase FrameAndPhase{ Frame, Phase };
2310 Вызывает Info.ClearPhaseAndFuture(FrameAndPhase)
```

<a id="sym-1401185"></a>

## Chaos::FRewindData::ExtendHistoryWithFrame

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 2313 · function

```
void Chaos::FRewindData::ExtendHistoryWithFrame(const int32 Frame)
```

AST · строки 2313–2316

```
2315 Записывает в FramesSaved значение FMath::Max(CurFrame - Frame+1, FramesSaved)
```

<a id="sym-1401186"></a>

## Chaos::FRewindData::FindValidResimFrame

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 2340 · function

```
int32 Chaos::FRewindData::FindValidResimFrame(const int32 RequestedFrame)
```

AST с фрагментами · строки 2340–2551

```
2342 Объявляет — int32 ValidFrame = INDEX_NONE;
2343 Объявляет — int32 ValidTargetFrame = INDEX_NONE;
2345 Если (RequestedFrame <= BlockResimFrame)
2347   Если (Chaos::ResimConsoleVars::bEnableRewindLogs)
2349     Вызывает UE_LOGF(LogChaos, Log, "CLIENT | PT | FindValidResimFrame | Resim is blocked | BlockResimFrame: %d | RequestedFrame: %d", BlockResimFrame, RequestedFrame)
2351   Возвращает ValidFrame
2354 Вызывает EnsureIsInPhysicsThreadContext()
2356 Объявляет — auto TargetFinderHelper = [&](FDirtyParticleInfo* DirtyParticleInfo, const FFrameAndPhase FrameAndPhase) -> bool { bool bValid = true; bool bResimAsFollower = false; if (bUseParticleResimAsFollowerDuringTargetValidation) { bResimAsFollower = DirtyParticleInfo->bResimAsFollower; } FGeometryParticleStateBase& History = DirtyParticleInfo->GetHistory(); if (const FParticleDynamicMisc* DynamicMisc = History.DynamicsMisc.Read(FrameAndPhase, PropertiesPool)) { if (!DynamicMisc->Disabled() && (DynamicMisc->ObjectState() == EObjectStateType::Dynamic) && !History.TargetPositions.IsEmpty() && !History.TargetVelocities.IsEmpty() && !History.TargetStates.IsEmpty()) { if (bResimAsFollower || History.TargetPositions.IsClean(FrameAndPhase) || History.TargetVelocities.IsClean(FrameAndPhase) || History.TargetStates.IsClean(FrameAndPhase)) { bValid = false; } } } return bValid; };
2379 Объявляет — auto CustomDataFinderHelper = [&](FDirtyParticleInfo* DirtyParticleInfo, const FFrameAndPhase FrameAndPhase) -> bool { if (!DirtyParticleInfo->bNeedsResim) { return true; } bool bValid = true; FGeometryParticleHandle* Handle = DirtyParticleInfo->GetObjectPtr(); if (bFindValidInputHistory) { if (const TWeakPtr<FBaseRewindHistory>* InputHistory = InputParticleHistories.Find(Handle)) { if (InputHistory->IsValid() && !InputHistory->Pin().Get()->HasValidData(FrameAndPhase.Frame)) { bValid = false; } } } if (bValid && bFindValidStateHistory) { if (const TWeakPtr<FBaseRewindHistory>* StateHistory = StateParticleHistories.Find(Handle)) { if (StateHistory->IsValid() && !StateHistory->Pin().Get()->HasValidData(FrameAndPhase.Frame)) { bValid = false; } } } return bValid; };
2414 Объявляет — Private::FPBDIslandManager& IslandManager = Solver->GetEvolution()->GetIslandManager();
2417 Если (ResimFrameValidation == static_cast<int32>(EResimFrameValidation::IslandValidation))
2419   Вызывает IslandValidationIslands.Reset()
2420   Вызывает IslandValidationIslandParticles.Reset()
2421   Перебор — for (FDirtyParticleInfo& DirtyParticleInfo : DirtyParticles)
2423     Объявляет — FGeometryParticleHandle* Handle = DirtyParticleInfo.GetObjectPtr();
2424     Если (IslandManager.GetParticleResimFrame(Handle) != INDEX_NONE)
2426       Вызывает IslandManager.FindParticleIslands(Handle, OUT IslandValidationIslands)
2431     Если (DirtyParticleInfo.bNeedsResim)
2433       Вызывает IslandValidationIslandParticles.AddUnique(Handle)
2437   Вызывает IslandManager.FindParticlesInIslands(IslandValidationIslands, OUT IslandValidationIslandParticles)
2444 Объявляет — const int32 FramesBehindSettings = FMath::Max(FMath::Max(FindValidFrameNFramesBehind, 0), FMath::CeilToInt32(static_cast<float>(Capacity()) * FMath::Clamp(FindValidFrameNPercentBehind, 0.0f, 1.0f)));
2445 Объявляет — const int32 EarliestFrame = FMath::Max3(GetEarliestFrame_Internal(), BlockResimFrame, RequestedFrame - 1 - FramesBehindSettings);
2446 Объявляет — bool bHasTargetHistory = false;
2447 Объявляет — bool bHasCustomDataHistory = false;
2449 Цикл — for (int32 CheckFrame = RequestedFrame; CheckFrame > EarliestFrame; CheckFrame--)
2451   Объявляет — const FFrameAndPhase FrameAndPhase{ CheckFrame, FFrameAndPhase::PrePushData };
2452   Записывает в bHasTargetHistory значение true
2453   Записывает в bHasCustomDataHistory значение true
2455   Ветка препроцессора — #if DEBUG_REWIND_DATA
2456     Вызывает UE_LOGF(LogChaos, Log, "CLIENT | PT | FindValidResimFrame | Processing resim particles | Check Frame: %d | Total Particle Count: %d | ResimIslands Particle Count: %d | ResimFrameValidation: %d | ValidTargetFrame: %d", CheckFrame, DirtyParticles.Num(), IslandValidationIslandParticles.Num(), ResimFrameValidation, ValidTargetFrame)
2459   Если (ResimFrameValidation == static_cast<int32>(EResimFrameValidation::IslandValidation))
2462     Перебор — for (const FGeometryParticleHandle* IslandParticle : IslandValidationIslandParticles)
2465       Если (FDirtyParticleInfo* DirtyParticleInfo = FindDirtyObj(*IslandParticle))
2467         Если (!TargetFinderHelper(DirtyParticleInfo, FrameAndPhase))
2469           Записывает в bHasTargetHistory значение false
2470           Выходит из ближайшего цикла или switch — break;
2473         Если (!CustomDataFinderHelper(DirtyParticleInfo, FrameAndPhase))
2475           Записывает в bHasCustomDataHistory значение false
2476           Выходит из ближайшего цикла или switch — break;
2481   Иначе
2483     Перебор — for (FDirtyParticleInfo& DirtyParticleInfo : DirtyParticles)
2486       Если (ResimFrameValidation == static_cast<int32>(EResimFrameValidation::TriggerParticleValidation))
2488         Объявляет — FGeometryParticleHandle* Handle = DirtyParticleInfo.GetObjectPtr();
2489         Если (IslandManager.GetParticleResimFrame(Handle) == INDEX_NONE)
2491           Переходит к следующей итерации — continue;
2495       Если (!TargetFinderHelper(&DirtyParticleInfo, FrameAndPhase))
2497         Записывает в bHasTargetHistory значение false
2498         Выходит из ближайшего цикла или switch — break;
2501       Если (!CustomDataFinderHelper(&DirtyParticleInfo, FrameAndPhase))
2503         Записывает в bHasCustomDataHistory значение false
2504         Выходит из ближайшего цикла или switch — break;
2509   Если (bHasTargetHistory && bHasCustomDataHistory)
2511     Записывает в ValidFrame значение CheckFrame
2512     Выходит из ближайшего цикла или switch — break;
2514   Иначе
2514     Если (bHasTargetHistory && ValidTargetFrame == INDEX_NONE)
2517       Записывает в ValidTargetFrame значение CheckFrame
2522 Если (ValidFrame == INDEX_NONE)
2525   Если (ValidTargetFrame != INDEX_NONE)
2527     Записывает в ValidFrame значение ValidTargetFrame
2529   Иначе
2532     Записывает в ValidFrame значение (bResimIncompleteHistory && IsFrameWithinRewindHistory(RequestedFrame)) ? RequestedFrame : INDEX_NONE
2535     Перебор — for (FDirtyParticleInfo& DirtyParticleInfo : DirtyParticles)
2537       Записывает в DirtyParticleInfo.bNeedsResim значение false
2539     Перебор — for (FDirtyJointInfo& DirtyJointInfo : DirtyJoints)
2541       Записывает в DirtyJointInfo.bNeedsResim значение false
2544     Ветка препроцессора — #if DEBUG_REWIND_DATA
2545       Вызывает UE_LOGF(LogChaos, Warning, "CLIENT | PT | FindValidResimFrame | No valid resim frame found | RequestedFrame: %d | ValidFrame: %d | ValidTargetFrame: %d | EarliestFrame: %d | HasTargetHistory: %d | HasCustomDataHistory: %d | EarliestHistoryFrame: %d | CurrentFrame: %d | FramesSaved: %d | ResimFrameValidation: %d", RequestedFrame, ValidFrame, ValidTargetFrame, EarliestFrame, bHasTargetHistory, bHasCustomDataHistory, GetEarliestFrame_Internal(), CurrentFrame(), FramesSaved, ResimFrameValidation)
2550 Возвращает ValidFrame
```

<a id="sym-1401187"></a>

## Chaos::FRewindData::FindValidResimFrame::__anona2b099702c02

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 2357 · function

```
bool Chaos::FRewindData::FindValidResimFrame::__anona2b099702c02(FDirtyParticleInfo* DirtyParticleInfo, const FFrameAndPhase FrameAndPhase)
```

Лямбда AST · строки 2357–2377

```
2356 Захват лямбды — [&]
2358 Объявляет — bool bValid = true;
2359 Объявляет — bool bResimAsFollower = false;
2360 Если (bUseParticleResimAsFollowerDuringTargetValidation)
2362   Записывает в bResimAsFollower значение DirtyParticleInfo->bResimAsFollower
2364 Объявляет — FGeometryParticleStateBase& History = DirtyParticleInfo->GetHistory();
2365 Если (const FParticleDynamicMisc* DynamicMisc = History.DynamicsMisc.Read(FrameAndPhase, PropertiesPool))
2367   Если (!DynamicMisc->Disabled() && (DynamicMisc->ObjectState() == EObjectStateType::Dynamic) && !History.TargetPositions.IsEmpty() && !History.TargetVelocities.IsEmpty() && !History.TargetStates.IsEmpty())
2369     Если (bResimAsFollower || History.TargetPositions.IsClean(FrameAndPhase) || History.TargetVelocities.IsClean(FrameAndPhase) || History.TargetStates.IsClean(FrameAndPhase))
2371       Записывает в bValid значение false
2376 Возвращает bValid
```

<a id="sym-1401188"></a>

## Chaos::FRewindData::FindValidResimFrame::__anona2b099702d02

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 2380 · function

```
bool Chaos::FRewindData::FindValidResimFrame::__anona2b099702d02(FDirtyParticleInfo* DirtyParticleInfo, const FFrameAndPhase FrameAndPhase)
```

Лямбда AST · строки 2380–2412

```
2379 Захват лямбды — [&]
2381 Если (!DirtyParticleInfo->bNeedsResim)
2383   Возвращает true
2386 Объявляет — bool bValid = true;
2387 Объявляет — FGeometryParticleHandle* Handle = DirtyParticleInfo->GetObjectPtr();
2389 Если (bFindValidInputHistory)
2391   Если (const TWeakPtr<FBaseRewindHistory>* InputHistory = InputParticleHistories.Find(Handle))
2393     Если (InputHistory->IsValid() && !InputHistory->Pin().Get()->HasValidData(FrameAndPhase.Frame))
2395       Записывает в bValid значение false
2400 Если (bValid && bFindValidStateHistory)
2402   Если (const TWeakPtr<FBaseRewindHistory>* StateHistory = StateParticleHistories.Find(Handle))
2404     Если (StateHistory->IsValid() && !StateHistory->Pin().Get()->HasValidData(FrameAndPhase.Frame))
2406       Записывает в bValid значение false
2411 Возвращает bValid
```

<a id="sym-1401189"></a>

## Chaos::FRewindData::PushStateAtFrame

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 2553 · function

```
void Chaos::FRewindData::PushStateAtFrame(FGeometryParticleHandle & Handle,int32 Frame,FFrameAndPhase::EParticleHistoryPhase Phase,const FVector & Position,const FQuat & Quaternion,const FVector & LinVelocity,const FVector & AngVelocity,const bool bShouldSleep)
```

AST · строки 2553–2583

```
2556 Объявляет — const bool bRecordingHistory = !IsResimAndInSync(Handle);
2558 Объявляет — FDirtyParticleInfo& Info = FindOrAddDirtyObj(Handle);
2559 Объявляет — FGeometryParticleStateBase& History = Info.GetHistory();
2560 Объявляет — const FFrameAndPhase FrameAndPhase{ Frame, Phase };
2561 Записывает в LatestTargetFrame значение bRecordingHistory ? FMath::Max(LatestTargetFrame, Frame) : LatestTargetFrame
2563 Если (bRecordingHistory || History.TargetPositions.IsClean(FrameAndPhase))
2565   Объявляет — FParticlePositionRotation& PositionRotation = History.TargetPositions.Insert(FrameAndPhase, PropertiesPool);
2566   Вызывает PositionRotation.SetX(Position)
2567   Вызывает PositionRotation.SetR(Quaternion)
2570 Если (bRecordingHistory || History.TargetVelocities.IsClean(FrameAndPhase))
2572   Объявляет — FParticleVelocities& Velocities = History.TargetVelocities.Insert(FrameAndPhase, PropertiesPool);
2573   Вызывает Velocities.SetV(LinVelocity)
2574   Вызывает Velocities.SetW(AngVelocity)
2577 Если (bRecordingHistory || History.TargetStates.IsClean(FrameAndPhase))
2579   Объявляет — FParticleDynamicMisc& DynamicsMisc = History.TargetStates.Insert(FrameAndPhase, PropertiesPool);
2580   Вызывает DynamicsMisc.SetObjectState(bShouldSleep ? EObjectStateType::Sleeping : EObjectStateType::Dynamic)
2581   Вызывает DynamicsMisc.SetDisabled(false)
```

<a id="sym-1401190"></a>

## Chaos::FRewindData::ProcessDirtyKinematicTargets

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 2585 · function

```
void Chaos::FRewindData::ProcessDirtyKinematicTargets(const TParticleView<TPBDRigidParticles<FReal,3>> & ActiveKinematicParticles)
```

AST · строки 2585–2592

```
2588 Перебор — for (FTransientPBDRigidParticleHandle& ActiveKinematicParticle : ActiveKinematicParticles)
2590   Вызывает CacheKinematicTarget(*ActiveKinematicParticle.Handle())
```

<a id="sym-1401191"></a>

## Chaos::FRewindData::ProcessDirtyPTParticles

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 2594 · function

```
void Chaos::FRewindData::ProcessDirtyPTParticles(const TParticleView<TPBDRigidParticles<FReal,3>> & DirtyPTParticles)
```

AST с фрагментами · строки 2594–2609

```
2596 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
2601 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // Cache dirty particles from simulation int32 DataIdx = 0;
2605 Перебор — for (TPBDRigidParticleHandleImp<FReal, 3, false>& DirtyPTParticle : DirtyPTParticles)
2607   Вызывает PushPTDirtyData(*DirtyPTParticle.Handle(), DataIdx++)
```

<a id="sym-1401192"></a>

## Chaos::FRewindData::PushPTDirtyData

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 2611 · function

```
void Chaos::FRewindData::PushPTDirtyData(TPBDRigidParticleHandle<FReal,3> & Handle,const int32 SrcDataIdx)
```

AST · строки 2611–2675

```
2613 Если (bRewindDataOptimization)
2618   Объявляет — FDirtyParticleInfo* Info = FindDirtyObj(Handle);
2619   Если (!Info || Info->InitializedOnStep == CurFrame)
2621     Вызывает CacheDirtyParticleData(&Handle, FFrameAndPhase::PostCallbacks, /*bDirty*/true)
2623   Иначе
2626     Вызывает Info->MarkDirty(CurFrame)
2628   Завершает вызов без значения
2631 Объявляет — const bool bRecordingHistory = !IsResimAndInSync(Handle);
2633 Объявляет — FDirtyParticleInfo& Info = FindOrAddDirtyObj(Handle);
2634 Вызывает Info.MarkDirty(CurFrame)
2635 Объявляет — FGeometryParticleStateBase& Latest = Info.GetHistory();
2637 Объявляет — const FFrameAndPhase FrameAndPhase{ CurFrame, FFrameAndPhase::PostCallbacks };
2639 Если (bRecordingHistory || Latest.ParticlePositionRotation.IsClean(FrameAndPhase))
2641   Если (FParticlePositionRotation* PreXR = Latest.ParticlePositionRotation.WriteAccessNonDecreasing(FrameAndPhase, PropertiesPool))
2646     Если (Handle.IsMovingKinematic())
2648       Вызывает PreXR->SetX(Handle.GetX() - (Handle.GetV() * Solver->GetLastDt()))
2649       Вызывает PreXR->SetR(Chaos::FRotation3::IntegrateRotationWithAngularVelocity(Handle.GetR(), Handle.GetWf(), -Solver->GetLastDt()))
2651     Иначе
2653       Вызывает PreXR->CopyFrom(Handle)
2658 Если (bRecordingHistory || Latest.Velocities.IsClean(FrameAndPhase))
2660   Если (FParticleVelocities* PreVelocities = Latest.Velocities.WriteAccessNonDecreasing(FrameAndPhase, PropertiesPool))
2662     Вызывает PreVelocities->SetV(Handle.GetPreV())
2663     Вызывает PreVelocities->SetW(Handle.GetPreW())
2667 Если (bRecordingHistory || Latest.DynamicsMisc.IsClean(FrameAndPhase))
2669   Если (FParticleDynamicMisc* PreDynamicMisc = Latest.DynamicsMisc.WriteAccessNonDecreasing(FrameAndPhase, PropertiesPool))
2671     Вызывает PreDynamicMisc->CopyFrom(Handle)
2672     Вызывает PreDynamicMisc->SetObjectState(Handle.PreObjectState())
```

<a id="sym-1401193"></a>

## Chaos::FRewindData::CacheKinematicTarget

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 2677 · function

```
void Chaos::FRewindData::CacheKinematicTarget(TPBDRigidParticleHandle<FReal,3> & Handle)
```

AST · строки 2677–2720

```
2679 Если (!bRewindDataOptimization)
2681   Завершает вызов без значения
2684 Объявляет — FKinematicGeometryParticleHandle* Kinematic = Handle.CastToKinematicParticle();
2685 Если (!Kinematic || Kinematic->KinematicTarget().GetMode() == EKinematicTargetMode::None)
2687   Завершает вызов без значения
2690 Объявляет — const FFrameAndPhase FrameAndPhase{ CurFrame, FFrameAndPhase::PrePushData };
2692 Объявляет — FDirtyParticleInfo& Info = FindOrAddDirtyObj(Handle);
2693 Вызывает Info.MarkDirty(CurFrame)
2695 Если (IsResim())
2697   Если (!Info.bResimAsFollower)
2700     Вызывает DesyncIfNecessary</*bSkipDynamics=*/false>(Info, FrameAndPhase)
2703   Если (Kinematic->SyncState() == ESyncState::InSync)
2706     Завершает вызов без значения
2710 Объявляет — FGeometryParticleStateBase& Latest = Info.GetHistory();
2712 Объявляет — const bool bRecordingHistory = !IsResimAndInSync(Handle);
2713 Если (bRecordingHistory)
2715   Если (auto* Data = Latest.KinematicTarget.WriteAccessNonDecreasing(FrameAndPhase, PropertiesPool))
2717     Вызывает CopyDataFromObject(*Data, *Kinematic)
```

<a id="sym-1401194"></a>

## Chaos::FRewindData::CacheDirtyParticleData

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 2722 · function

```
void Chaos::FRewindData::CacheDirtyParticleData(FGeometryParticleHandle * Particle,const FFrameAndPhase::EParticleHistoryPhase & CurrentPhase,const bool & bDirty)
```

AST · строки 2722–2860

```
2725 Если (IsResim() && Particle->ResimType() != EResimType::FullResim)
2727   Завершает вызов без значения
2730 Объявляет — FDirtyParticleInfo& DirtyParticleInfo = FindOrAddDirtyObj(*Particle);
2731 Если (bDirty)
2733   Вызывает DirtyParticleInfo.MarkDirty(CurFrame)
2736 Если (DirtyParticleInfo.InitializedOnStep > CurFrame)
2739   Завершает вызов без значения
2741 Иначе
2741   Если (DirtyParticleInfo.InitializedOnStep == CurFrame && CurrentPhase < FFrameAndPhase::PostCallbacks)
2745     Завершает вызов без значения
2749 Объявляет — const FFrameAndPhase FrameAndPhase{ CurFrame, bRewindDataOptimization ? FFrameAndPhase::PrePushData : CurrentPhase };
2751 Если (IsResim())
2756   Вызывает DesyncIfNecessary</*bSkipDynamics=*/false>(DirtyParticleInfo, FrameAndPhase)
2759   Если (Particle->SyncState() == ESyncState::InSync)
2762     Завершает вызов без значения
2766 Объявляет — const bool bCachePreFromPost = bRewindDataOptimization && CurrentPhase == FFrameAndPhase::PostCallbacks;
2768 Объявляет — auto DirtyPropHelper = [this, FrameAndPhase](auto& Property, const auto& Particle, const auto& CacheFunction) { const bool bRecordingHistory = !IsResimAndInSync(Particle); if (bRecordingHistory || Property.IsClean(FrameAndPhase)) { if (auto* Data = Property.WriteAccessNonDecreasing(FrameAndPhase, PropertiesPool)) { CacheFunction(Particle, *Data); } } };
2781 Объявляет — FKinematicGeometryParticleHandle* KinematicParticle = Particle->CastToKinematicParticle();
2782 Объявляет — FPBDRigidParticleHandle* RigidParticle = KinematicParticle ? KinematicParticle->CastToRigidParticle() : nullptr;
2782 Операция — ;
2784 Объявляет — FGeometryParticleStateBase& Latest = DirtyParticleInfo.GetHistory();
2786 Вызывает DirtyPropHelper(Latest.ParticlePositionRotation, *Particle, [this, &bCachePreFromPost, &RigidParticle](const auto& Particle, FParticlePositionRotation& Data) { if (bCachePreFromPost && RigidParticle && RigidParticle->IsMovingKinematic()) { /** FFrameAndPhase::PostCallbacks is called at the end of the physics solve * If this is a kinematic moving object then XR have been updated already in the integrate step via KinematicTarget and the velocity has been updated based on the XR change * Get the pre-solve state by stepping XR back once via the velocities. */ Data.SetX(RigidParticle->GetX() - (RigidParticle->GetV() * Solver->GetLastDt())); Data.SetR(Chaos::FRotation3::IntegrateRotationWithAngularVelocity(RigidParticle->GetR(), RigidParticle->GetWf(), -Solver->GetLastDt())); } else { // This works during PostCallback since XR is not yet updated from PQ even if it's actually called PostSolve instead of PostCallback CopyDataFromObject(Data, Particle); } })
2804 Вызывает DirtyPropHelper(Latest.NonFrequentData, *Particle, [this](const auto& Particle, FParticleNonFrequentData& Data) { CopyDataFromObject(Data, Particle); })
2809 Если (KinematicParticle)
2811   Вызывает DirtyPropHelper(Latest.Velocities, *KinematicParticle, [this, &bCachePreFromPost, &RigidParticle](const auto& Particle, FParticleVelocities& Data) { if (bCachePreFromPost && RigidParticle) { Data.SetV(RigidParticle->GetPreV()); Data.SetW(RigidParticle->GetPreW()); } else { CopyDataFromObject(Data, Particle); } })
2824   Если (!bRewindDataOptimization)
2827     Вызывает DirtyPropHelper(Latest.KinematicTarget, *KinematicParticle, [this](const auto& Particle, FKinematicTarget& Data) { CopyDataFromObject(Data, Particle); })
2833   Если (RigidParticle)
2835     Если (FrameAndPhase.Phase != FFrameAndPhase::PrePushData)
2838       Вызывает DirtyPropHelper(Latest.Dynamics, *RigidParticle, [this, &bCachePreFromPost](const auto& Particle, FParticleDynamics& Data) { CopyDataFromObject(Data, Particle); })
2844     Вызывает DirtyPropHelper(Latest.DynamicsMisc, *RigidParticle, [this, &bCachePreFromPost](const auto& Particle, FParticleDynamicMisc& Data) { CopyDataFromObject(Data, Particle); if (bCachePreFromPost) { /** FFrameAndPhase::PostCallbacks is called at the end of the physics solve, get the object state from before the solve */ Data.SetObjectState(Particle.PreObjectState()); } })
2854     Вызывает DirtyPropHelper(Latest.MassProps, *RigidParticle, [this](const auto& Particle, FParticleMassProps& Data) { CopyDataFromObject(Data, Particle); })
```

<a id="sym-1401195"></a>

## Chaos::FRewindData::CacheDirtyParticleData::__anona2b099702e02

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 2769 · function

```
Chaos::FRewindData::CacheDirtyParticleData::__anona2b099702e02(auto& Property, const auto& Particle, const auto& CacheFunction)
```

Лямбда AST · строки 2769–2779

```
2768 Захват лямбды — [this, FrameAndPhase]
2770 Объявляет — const bool bRecordingHistory = !IsResimAndInSync(Particle);
2772 Если (bRecordingHistory || Property.IsClean(FrameAndPhase))
2774   Если (auto* Data = Property.WriteAccessNonDecreasing(FrameAndPhase, PropertiesPool))
2776     Вызывает CacheFunction(Particle, *Data)
```

<a id="sym-1401196"></a>

## Chaos::FRewindData::CacheDirtyParticleData::__anona2b099702f02

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 2787 · function

```
Chaos::FRewindData::CacheDirtyParticleData::__anona2b099702f02(const auto& Particle, FParticlePositionRotation& Data)
```

Лямбда AST · строки 2787–2802

```
2786 Захват лямбды — [this, &bCachePreFromPost, &RigidParticle]
2788 Если (bCachePreFromPost && RigidParticle && RigidParticle->IsMovingKinematic())
2794   Вызывает Data.SetX(RigidParticle->GetX() - (RigidParticle->GetV() * Solver->GetLastDt()))
2795   Вызывает Data.SetR(Chaos::FRotation3::IntegrateRotationWithAngularVelocity(RigidParticle->GetR(), RigidParticle->GetWf(), -Solver->GetLastDt()))
2797 Иначе
2800   Вызывает CopyDataFromObject(Data, Particle)
```

<a id="sym-1401197"></a>

## Chaos::FRewindData::CacheDirtyParticleData::__anona2b099703002

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 2805 · function

```
Chaos::FRewindData::CacheDirtyParticleData::__anona2b099703002(const auto& Particle, FParticleNonFrequentData& Data)
```

Лямбда AST · строки 2805–2807

```
2804 Захват лямбды — [this]
2806 Вызывает CopyDataFromObject(Data, Particle)
```

<a id="sym-1401198"></a>

## Chaos::FRewindData::CacheDirtyParticleData::__anona2b099703102

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 2812 · function

```
Chaos::FRewindData::CacheDirtyParticleData::__anona2b099703102(const auto& Particle, FParticleVelocities& Data)
```

Лямбда AST · строки 2812–2822

```
2811 Захват лямбды — [this, &bCachePreFromPost, &RigidParticle]
2813 Если (bCachePreFromPost && RigidParticle)
2815   Вызывает Data.SetV(RigidParticle->GetPreV())
2816   Вызывает Data.SetW(RigidParticle->GetPreW())
2818 Иначе
2820   Вызывает CopyDataFromObject(Data, Particle)
```

<a id="sym-1401199"></a>

## Chaos::FRewindData::CacheDirtyParticleData::__anona2b099703202

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 2828 · function

```
Chaos::FRewindData::CacheDirtyParticleData::__anona2b099703202(const auto& Particle, FKinematicTarget& Data)
```

Лямбда AST · строки 2828–2830

```
2827 Захват лямбды — [this]
2829 Вызывает CopyDataFromObject(Data, Particle)
```

<a id="sym-1401200"></a>

## Chaos::FRewindData::CacheDirtyParticleData::__anona2b099703302

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 2839 · function

```
Chaos::FRewindData::CacheDirtyParticleData::__anona2b099703302(const auto& Particle, FParticleDynamics& Data)
```

Лямбда AST · строки 2839–2841

```
2838 Захват лямбды — [this, &bCachePreFromPost]
2840 Вызывает CopyDataFromObject(Data, Particle)
```

<a id="sym-1401201"></a>

## Chaos::FRewindData::CacheDirtyParticleData::__anona2b099703402

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 2845 · function

```
Chaos::FRewindData::CacheDirtyParticleData::__anona2b099703402(const auto& Particle, FParticleDynamicMisc& Data)
```

Лямбда AST · строки 2845–2852

```
2844 Захват лямбды — [this, &bCachePreFromPost]
2846 Вызывает CopyDataFromObject(Data, Particle)
2847 Если (bCachePreFromPost)
2850   Вызывает Data.SetObjectState(Particle.PreObjectState())
```

<a id="sym-1401202"></a>

## Chaos::FRewindData::CacheDirtyParticleData::__anona2b099703502

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 2855 · function

```
Chaos::FRewindData::CacheDirtyParticleData::__anona2b099703502(const auto& Particle, FParticleMassProps& Data)
```

Лямбда AST · строки 2855–2857

```
2854 Захват лямбды — [this]
2856 Вызывает CopyDataFromObject(Data, Particle)
```

<a id="sym-1401203"></a>

## Chaos::FRewindData::CacheDirtyJointData

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 2862 · function

```
void Chaos::FRewindData::CacheDirtyJointData(FPBDJointConstraintHandle * Joint,const FFrameAndPhase::EParticleHistoryPhase & CurrentPhase,const bool & bDirty)
```

AST · строки 2862–2916

```
2864 Объявляет — FDirtyJointInfo& DirtyJointInfo = FindOrAddDirtyObj(*Joint);
2865 Если (bDirty)
2867   Вызывает DirtyJointInfo.MarkDirty(CurFrame)
2870 Если (DirtyJointInfo.InitializedOnStep > CurFrame)
2873   Завершает вызов без значения
2875 Иначе
2875   Если (DirtyJointInfo.InitializedOnStep == CurFrame && CurrentPhase < FFrameAndPhase::PostCallbacks)
2879     Завершает вызов без значения
2883 Объявляет — const FFrameAndPhase FrameAndPhase{ CurFrame, bRewindDataOptimization ? FFrameAndPhase::PrePushData : CurrentPhase };
2885 Объявляет — auto DirtyPropHelper = [this, FrameAndPhase](auto& Property, const auto& Object) { const bool bRecordingHistory = !IsResimAndInSync(Object); if (bRecordingHistory || Property.IsClean(FrameAndPhase)) { if (auto* Data = Property.WriteAccessNonDecreasing(FrameAndPhase, PropertiesPool)) { CopyDataFromObject(*Data, Object); } } };
2898 Если (IsResim())
2900   Если (!DirtyJointInfo.bResimAsFollower)
2903     Вызывает DesyncIfNecessary</*bSkipDynamics=*/false>(DirtyJointInfo, FrameAndPhase)
2906   Если (Joint->SyncState() == ESyncState::InSync)
2909     Завершает вызов без значения
2913 Объявляет — FJointStateBase& Latest = DirtyJointInfo.GetHistory();
2915 Вызывает DirtyPropHelper(Latest.JointSettings, *Joint)
```

<a id="sym-1401204"></a>

## Chaos::FRewindData::CacheDirtyJointData::__anona2b099703602

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 2886 · function

```
Chaos::FRewindData::CacheDirtyJointData::__anona2b099703602(auto& Property, const auto& Object)
```

Лямбда AST · строки 2886–2896

```
2885 Захват лямбды — [this, FrameAndPhase]
2887 Объявляет — const bool bRecordingHistory = !IsResimAndInSync(Object);
2889 Если (bRecordingHistory || Property.IsClean(FrameAndPhase))
2891   Если (auto* Data = Property.WriteAccessNonDecreasing(FrameAndPhase, PropertiesPool))
2893     Вызывает CopyDataFromObject(*Data, Object)
```

<a id="sym-1401205"></a>

## Chaos::FRewindData::CacheCurrentDirtyData

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 2918 · function

```
void Chaos::FRewindData::CacheCurrentDirtyData(const FFrameAndPhase::EParticleHistoryPhase & CurrentPhase)
```

AST · строки 2918–2950

```
2920 Вызывает QUICK_SCOPE_CYCLE_COUNTER(Chaos_CacheCurrentDirtyData)
2922 Если (!bRewindDataOptimization)
2925   Завершает вызов без значения
2928 Объявляет — const bool bIsResim = IsResim();
2929 Перебор — for (FDirtyParticleInfo& DirtyParticleInfo : DirtyParticles)
2931   Если (FGeometryParticleHandle* Geometry = DirtyParticleInfo.GetObjectPtr())
2935     Если (bIsResim && Geometry->ResimType() != EResimType::FullResim)
2937       Переходит к следующей итерации — continue;
2939     Вызывает CacheDirtyParticleData(Geometry, CurrentPhase, /*bDirty*/false)
2943 Перебор — for (FDirtyJointInfo& DirtyJointInfo : DirtyJoints)
2945   Если (FPBDJointConstraintHandle* Joint = DirtyJointInfo.GetObjectPtr())
2947     Вызывает CacheDirtyJointData(Joint, CurrentPhase, /*bDirty*/false)
```

<a id="sym-1401206"></a>

## Chaos::FRewindData::GetPastStateAtFrame

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 2952 · function

```
FGeometryParticleState Chaos::FRewindData::GetPastStateAtFrame(const FGeometryParticleHandle & Handle,int32 Frame,FFrameAndPhase::EParticleHistoryPhase Phase) const
```

AST · строки 2952–2955

```
2954 Возвращает GetPastStateAtFrameImp<FGeometryParticleState>(DirtyParticles, Handle, Frame, bRewindDataOptimization ? FFrameAndPhase::EParticleHistoryPhase::PrePushData : Phase)
```

<a id="sym-1401207"></a>

## Chaos::FRewindData::GetPastJointStateAtFrame

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 2957 · function

```
FJointState Chaos::FRewindData::GetPastJointStateAtFrame(const FPBDJointConstraintHandle & Handle,int32 Frame,FFrameAndPhase::EParticleHistoryPhase Phase) const
```

AST · строки 2957–2960

```
2959 Возвращает GetPastStateAtFrameImp<FJointState>(DirtyJoints, Handle, Frame, bRewindDataOptimization ? FFrameAndPhase::EParticleHistoryPhase::PrePushData : Phase)
```

<a id="sym-1401208"></a>

## Chaos::FRewindData::SetTargetStateAtFrame

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 2968 · function

```
void Chaos::FRewindData::SetTargetStateAtFrame(FGeometryParticleHandle & Handle,const int32 Frame,FFrameAndPhase::EParticleHistoryPhase Phase,const FVector & Position,const FQuat & Quaternion,const FVector & LinVelocity,const FVector & AngVelocity,const bool bShouldSleep)
```

AST · строки 2968–3018

```
2971 Если (InterpolateTargetGaps > 0)
2973   Объявляет — FDirtyParticleInfo& Info = FindOrAddDirtyObj(Handle);
2974   Объявляет — FGeometryParticleStateBase& History = Info.GetHistory();
2975   Объявляет — FFrameAndPhase FrameAndPhase;
2977   Если (History.TargetPositions.GetHeadFrameAndPhase(FrameAndPhase))
2979     Объявляет — const int32 FrameDiff = Frame - FrameAndPhase.Frame;
2980     Если (FrameDiff > 1 && FrameDiff <= InterpolateTargetGaps)
2982       Объявляет — const FParticlePositionRotation* TargetXR = History.TargetPositions.Read(FrameAndPhase, PropertiesPool);
2983       Объявляет — const FParticleVelocities* TargetVW = History.TargetVelocities.Read(FrameAndPhase, PropertiesPool);
2984       Объявляет — const FParticleDynamicMisc* TargetDynamic = History.TargetStates.Read(FrameAndPhase, PropertiesPool);
2985       Если (TargetXR && TargetVW && TargetDynamic)
2988         Объявляет — const FVector PrevX = TargetXR->GetX();
2989         Объявляет — const FQuat PrevR = TargetXR->GetR();
2990         Объявляет — const FVector PrevV = TargetVW->GetV();
2991         Объявляет — const FVector PrevW = TargetVW->GetW();
2992         Объявляет — const bool bSleep = bShouldSleep && TargetDynamic->ObjectState() == EObjectStateType::Sleeping;
2994         Цикл — for (int32 InterpFrame = 1; InterpFrame < FrameDiff; InterpFrame++)
2996           Объявляет — const float Alpha = static_cast<float>(InterpFrame) / static_cast<float>(FrameDiff);
2998           Вызывает PushStateAtFrame(Handle, FrameAndPhase.Frame + InterpFrame, Phase, FMath::Lerp(PrevX, Position, Alpha), FRotation3::Slerp(PrevR, Quaternion, Alpha), FMath::Lerp(PrevV, LinVelocity, Alpha), FMath::Lerp(PrevW, AngVelocity, Alpha), bSleep)
3010 Вызывает PushStateAtFrame(Handle, Frame, Phase, Position, Quaternion, LinVelocity, AngVelocity, bShouldSleep)
3013 Если (!IsResim() && Frame > 0)
3015   Объявляет — const float PredictedFrames = static_cast<float>(LatestFrame - Frame);
3016   Обновляет NumPredictedFramesAverage операцией += с (PredictedFrames - NumPredictedFramesAverage) * FMath::Clamp(AveragePredictedFramesScalar, 0.01f, 1.0f)
```

<a id="sym-1401209"></a>

## Chaos::FRewindData::ForceResimAsFollower

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 3020 · function

```
void Chaos::FRewindData::ForceResimAsFollower(FGeometryParticleHandle * Handle,bool bForceResim)
```

AST · строки 3020–3030

```
3022 Если (bForceResim)
3024   Вызывает ParticlesToForceResimAsFollower.Add(Handle)
3026 Иначе
3028   Вызывает ParticlesToForceResimAsFollower.Remove(Handle)
```

<a id="sym-1401210"></a>

## Chaos::FRewindData::GetLatestReceivedTargetStateFrame

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 3032 · function

```
int32 Chaos::FRewindData::GetLatestReceivedTargetStateFrame(Chaos::FGeometryParticleHandle & Handle) const
```

AST · строки 3032–3043

```
3034 Если (const FDirtyParticleInfo* DirtyParticleInfo = FindDirtyObj(Handle))
3036   Объявляет — FFrameAndPhase FrameAndPhase;
3037   Если (DirtyParticleInfo->GetHistory().TargetPositions.GetHeadFrameAndPhase(FrameAndPhase))
3039     Возвращает FrameAndPhase.Frame
3042 Возвращает INDEX_NONE
```

<a id="sym-1401211"></a>

## Chaos::FRewindData::RequestResimulation

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 3045 · function

```
void Chaos::FRewindData::RequestResimulation(int32 Frame,Chaos::FGeometryParticleHandle * Particle)
```

AST · строки 3045–3067

```
3047 Если (IsResim())
3049   Завершает вызов без значения
3053 Вызывает SetResimFrame((ResimFrame == INDEX_NONE) ? Frame : FMath::Min(ResimFrame, Frame))
3055 Если (Particle && ensure(Solver))
3057   Если (FDirtyParticleInfo* DirtyParticleInfo = FindDirtyObj(*Particle))
3059     Записывает в DirtyParticleInfo->bNeedsResim значение true
3062   Если (Chaos::FPBDRigidsEvolution* Evolution = Solver->GetEvolution())
3064     Вызывает Evolution->GetIslandManager().SetParticleResimFrame(Particle, ResimFrame)
```

<a id="sym-1401212"></a>

## Chaos::FRewindData::GetEarliestFrame_Internal

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 3072 · function

```
int32 Chaos::FRewindData::GetEarliestFrame_Internal() const
```

AST · строки 3072–3078

```
3074 Вызывает checkf(ResimClampedFrames > INDEX_NONE, TEXT("FRewindData not initialized correctly, ensure use of proper constructor or Init() function calls"))
3076 Объявляет — const int32 EffectiveResimClamp = FMath::Min((ResimClampedFramesOverride > 0) ? ResimClampedFramesOverride : ResimClampedFrames, FramesSaved);
3077 Возвращает LatestFrame - EffectiveResimClamp
```

<a id="sym-1401213"></a>

## Chaos::FRewindData::BlockResim

Source/Runtime/Experimental/Chaos/Private/RewindData.cpp, строка 3080 · function

```
void Chaos::FRewindData::BlockResim()
```

AST · строки 3080–3086

```
3082 Если (LatestFrame > BlockResimFrame)
3084   Записывает в BlockResimFrame значение LatestFrame
```

<a id="sym-1401214"></a>

## Chaos::Private::FTaskDispatcherSolver::Initialize

Source/Runtime/Experimental/Chaos/Private/TaskDispatcherSolver.cpp, строка 12 · function

```
void Chaos::Private::FTaskDispatcherSolver::Initialize(TParticleView<FPBDRigidParticles> & DirtyParticles)
```

AST · строки 12–48

```
14 Операция — using TSOA = typename TParticleView<FPBDRigidParticles>::TSOA;
15 Операция — using THandle = typename TSOA::THandleType;
16 Операция — using THandleBase = typename THandle::THandleBase;
17 Операция — using TTransientHandle = typename THandle::TTransientHandle;
18 Объявляет — int32 DispatchBatchIndex = 0;
21 Записывает в NumRigidBatches значение 0
22 Цикл — for (int32 ViewIndex = 0; ViewIndex < DirtyParticles.SOAViews.Num(); ++ViewIndex)
24   Объявляет — const TSOAView<TSOA>& SOAView = DirtyParticles.SOAViews[ViewIndex];
25   Объявляет — const int32 NumParticles = SOAView.Size();
26   Если (NumParticles == 0)
28     Переходит к следующей итерации — continue;
30   Объявляет — constexpr int32 MinRigidPerTask = 50;
31   Объявляет — const int32 NumTasks = FMath::Max(FMath::Min(FTaskGraphInterface::Get().GetNumWorkerThreads() - 1, Chaos::MaxNumWorkers), 1);
32   Объявляет — const int32 NumRigidTask = FMath::Max(FMath::Min(NumTasks, NumParticles), 1);
33   Объявляет — const int32 DirtyByTask = FMath::Max(FMath::DivideAndRoundUp(NumParticles, NumRigidTask), MinRigidPerTask);
34   Обновляет NumRigidBatches операцией += с FMath::DivideAndRoundUp(NumParticles, DirtyByTask)
37 Вызывает DirtyRigidPendingTasks.Reset(NumRigidBatches)
38 Записывает в DirtyGCAndClusterPendingTask значение UE::Tasks::FTask()
40 Вызывает ActiveRigidArray.SetNum(NumRigidBatches)
42 Вызывает ActiveGC.Reset()
43 Вызывает ActiveClusterUnions.Reset()
45 Вызывает PullDataDirtyRigidsArray.Reset()
47 Записывает в PreviousCopyRigidTask значение UE::Tasks::FTask()
```

<a id="sym-1401215"></a>

## Chaos::Private::FTaskDispatcherSolver::BufferRigidResults

Source/Runtime/Experimental/Chaos/Private/TaskDispatcherSolver.cpp, строка 50 · function

```
void Chaos::Private::FTaskDispatcherSolver::BufferRigidResults(FPullPhysicsData * PullData)
```

AST · строки 50–83

```
53 Вызывает check(ActiveRigidArray.Num() == NumRigidBatches)
54 Вызывает check(ActiveRigidArray.Num() == DirtyRigidPendingTasks.Num())
56 Вызывает PullDataDirtyRigidsArray.SetNum(NumRigidBatches)
58 Вызывает ensure(PullData->DirtyRigids.Num() == 0)
60 Цикл — for (int32 BatchIndex = 0; BatchIndex < NumRigidBatches; BatchIndex++)
62   Объявляет — TArray<FDirtyRigidParticleData>& PullDataDirtyRigids = PullDataDirtyRigidsArray[BatchIndex];
63   Вызывает PullDataDirtyRigids.Reset()
64   Объявляет — TArray<FSingleParticlePhysicsProxy*>& ActiveRigid = ActiveRigidArray[BatchIndex];
65   Объявляет — UE::Tasks::FTask RigidPendingTask = UE::Tasks::Launch(UE_SOURCE_LOCATION, [&ActiveRigid, &PullDataDirtyRigids]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_BufferRigidResultsTasks); for (int32 Idx = 0; Idx < ActiveRigid.Num(); ++Idx) { PullDataDirtyRigids.AddDefaulted(); ActiveRigid[Idx]->BufferPhysicsResults(PullDataDirtyRigids.Last()); } }, DirtyRigidPendingTasks[BatchIndex]);
76   Объявляет — UE::Tasks::FTask RigidCopyPendingTask = UE::Tasks::Launch(UE_SOURCE_LOCATION, [PullData, &PullDataDirtyRigids]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_BufferRigidResultsCopyTasks); PullData->DirtyRigids.Append(PullDataDirtyRigids); }, TArray<UE::Tasks::FTask>{RigidPendingTask, PreviousCopyRigidTask});
81   Записывает в PreviousCopyRigidTask значение RigidCopyPendingTask
```

<a id="sym-1401216"></a>

## Chaos::Private::FTaskDispatcherSolver::BufferRigidResults::__anonfeacde620102

Source/Runtime/Experimental/Chaos/Private/TaskDispatcherSolver.cpp, строка 66 · function

```
Chaos::Private::FTaskDispatcherSolver::BufferRigidResults::__anonfeacde620102()
```

Лямбда AST · строки 66–73

```
65 Захват лямбды — [&ActiveRigid, &PullDataDirtyRigids]
67 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_BufferRigidResultsTasks)
68 Цикл — for (int32 Idx = 0; Idx < ActiveRigid.Num(); ++Idx)
70   Вызывает PullDataDirtyRigids.AddDefaulted()
71   Вызывает ActiveRigid[Idx]->BufferPhysicsResults(PullDataDirtyRigids.Last())
```

<a id="sym-1401217"></a>

## Chaos::Private::FTaskDispatcherSolver::BufferRigidResults::__anonfeacde620202

Source/Runtime/Experimental/Chaos/Private/TaskDispatcherSolver.cpp, строка 77 · function

```
Chaos::Private::FTaskDispatcherSolver::BufferRigidResults::__anonfeacde620202()
```

Лямбда AST · строки 77–80

```
76 Захват лямбды — [PullData, &PullDataDirtyRigids]
78 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_BufferRigidResultsCopyTasks)
79 Вызывает PullData->DirtyRigids.Append(PullDataDirtyRigids)
```

<a id="sym-1401218"></a>

## Chaos::Private::FTaskDispatcherSolver::BufferRigidResults::__anonfeacde620302

Source/Runtime/Experimental/Chaos/Private/TaskDispatcherSolver.cpp, строка 80 · function

```
Chaos::Private::FTaskDispatcherSolver::BufferRigidResults::__anonfeacde620302()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1401218)

<a id="sym-1401219"></a>

## Chaos::Private::FTaskDispatcherSolver::BufferGCResults

Source/Runtime/Experimental/Chaos/Private/TaskDispatcherSolver.cpp, строка 85 · function

```
void Chaos::Private::FTaskDispatcherSolver::BufferGCResults(FPullPhysicsData * PullData,FPBDRigidsSolver * RigidsSolver)
```

AST · строки 85–121

```
87 Записывает в GCPendingTask значение UE::Tasks::Launch(UE_SOURCE_LOCATION, [this, PullData, RigidsSolver]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_BufferGCResultsTask); // This ActiveGC cannot be read while the last DirtyGCAndClusterPendingTask is not finished // that why we need to have this code in a dependent task int32 NumGC = ActiveGC.Num(); constexpr int32 MinGCPerTask = 1; const int32 NumTasks = FMath::Max(FMath::Min(FTaskGraphInterface::Get().GetNumWorkerThreads() - 1, Chaos::MaxNumWorkers), 1); const int32 NumGCTask = FMath::Max(FMath::Min(NumTasks, NumGC), 1); const int32 GCByTask = FMath::Max(FMath::DivideAndRoundUp(NumGC, NumGCTask), MinGCPerTask); const int32 NumGCBatches = FMath::DivideAndRoundUp(NumGC, GCByTask); //we only fill this once per frame ensure(PullData->DirtyGeometryCollections.Num() == 0); PullData->DirtyGeometryCollections.SetNum(NumGC); GCBatchTasks.SetNum(NumGCBatches); for (int32 BatchIndex = 0; BatchIndex < NumGCBatches; BatchIndex++) { const int32 StartIndex = BatchIndex * GCByTask; int32 EndIndex = (BatchIndex + 1) * GCByTask; EndIndex = FMath::Min(NumGC, EndIndex); GCBatchTasks[BatchIndex] = UE::Tasks::Launch(UE_SOURCE_LOCATION, [StartIndex, EndIndex, RigidsSolver, &ActiveGC = ActiveGC, &DirtyGeometryCollections = PullData->DirtyGeometryCollections]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_BufferGCResultsTasks); for (int32 Idx = StartIndex; Idx < EndIndex; ++Idx) { ActiveGC[Idx]->BufferPhysicsResults_Internal(RigidsSolver, DirtyGeometryCollections[Idx]); } }); } }, DirtyGCAndClusterPendingTask)
```

<a id="sym-1401220"></a>

## Chaos::Private::FTaskDispatcherSolver::BufferGCResults::__anonfeacde620402

Source/Runtime/Experimental/Chaos/Private/TaskDispatcherSolver.cpp, строка 88 · function

```
Chaos::Private::FTaskDispatcherSolver::BufferGCResults::__anonfeacde620402()
```

Лямбда AST · строки 88–120

```
87 Захват лямбды — [this, PullData, RigidsSolver]
89 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_BufferGCResultsTask)
93 Объявляет — int32 NumGC = ActiveGC.Num();
94 Объявляет — constexpr int32 MinGCPerTask = 1;
95 Объявляет — const int32 NumTasks = FMath::Max(FMath::Min(FTaskGraphInterface::Get().GetNumWorkerThreads() - 1, Chaos::MaxNumWorkers), 1);
96 Объявляет — const int32 NumGCTask = FMath::Max(FMath::Min(NumTasks, NumGC), 1);
97 Объявляет — const int32 GCByTask = FMath::Max(FMath::DivideAndRoundUp(NumGC, NumGCTask), MinGCPerTask);
98 Объявляет — const int32 NumGCBatches = FMath::DivideAndRoundUp(NumGC, GCByTask);
101 Вызывает ensure(PullData->DirtyGeometryCollections.Num() == 0)
102 Вызывает PullData->DirtyGeometryCollections.SetNum(NumGC)
104 Вызывает GCBatchTasks.SetNum(NumGCBatches)
105 Цикл — for (int32 BatchIndex = 0; BatchIndex < NumGCBatches; BatchIndex++)
107   Объявляет — const int32 StartIndex = BatchIndex * GCByTask;
108   Объявляет — int32 EndIndex = (BatchIndex + 1) * GCByTask;
109   Записывает в EndIndex значение FMath::Min(NumGC, EndIndex)
111   Записывает в GCBatchTasks[BatchIndex] значение UE::Tasks::Launch(UE_SOURCE_LOCATION, [StartIndex, EndIndex, RigidsSolver, &ActiveGC = ActiveGC, &DirtyGeometryCollections = PullData->DirtyGeometryCollections]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_BufferGCResultsTasks); for (int32 Idx = StartIndex; Idx < EndIndex; ++Idx) { ActiveGC[Idx]->BufferPhysicsResults_Internal(RigidsSolver, DirtyGeometryCollections[Idx]); } })
```

<a id="sym-1401221"></a>

## Chaos::Private::FTaskDispatcherSolver::BufferGCResults::__anonfeacde620402::__anonfeacde620502

Source/Runtime/Experimental/Chaos/Private/TaskDispatcherSolver.cpp, строка 112 · function

```
Chaos::Private::FTaskDispatcherSolver::BufferGCResults::__anonfeacde620402::__anonfeacde620502()
```

Лямбда AST · строки 112–118

```
111 Захват лямбды — [StartIndex, EndIndex, RigidsSolver, &ActiveGC = ActiveGC, &DirtyGeometryCollections = PullData->DirtyGeometryCollections]
113 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_BufferGCResultsTasks)
114 Цикл — for (int32 Idx = StartIndex; Idx < EndIndex; ++Idx)
116   Вызывает ActiveGC[Idx]->BufferPhysicsResults_Internal(RigidsSolver, DirtyGeometryCollections[Idx])
```

<a id="sym-1401222"></a>

## Chaos::Private::FTaskDispatcherSolver::BufferClusterResults

Source/Runtime/Experimental/Chaos/Private/TaskDispatcherSolver.cpp, строка 124 · function

```
void Chaos::Private::FTaskDispatcherSolver::BufferClusterResults(FPullPhysicsData * PullData)
```

AST · строки 124–160

```
126 Записывает в ClusterPendingTask значение UE::Tasks::Launch(UE_SOURCE_LOCATION, [this, PullData]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_BufferClusterResultsTask); // This value cannot be read while the last DirtyGCAndClusterPendingTask is not finished // that why we need to have this code in a dependent task int32 NumClusters = ActiveClusterUnions.Num(); constexpr int32 MinClusterPerTask = 1; const int32 NumTasks = FMath::Max(FMath::Min(FTaskGraphInterface::Get().GetNumWorkerThreads() - 1, Chaos::MaxNumWorkers), 1); const int32 NumClusterTask = FMath::Max(FMath::Min(NumTasks, NumClusters), 1); const int32 ClusterByTask = FMath::Max(FMath::DivideAndRoundUp(NumClusters, NumClusterTask), MinClusterPerTask); const int32 NumClusterBatches = FMath::DivideAndRoundUp(NumClusters, ClusterByTask); //we only fill this once per frame ensure(PullData->DirtyClusterUnions.Num() == 0); PullData->DirtyClusterUnions.SetNum(NumClusters); ClusterBatchTasks.SetNum(NumClusterBatches); for (int32 BatchIndex = 0; BatchIndex < NumClusterBatches; BatchIndex++) { const int32 StartIndex = BatchIndex * ClusterByTask; int32 EndIndex = (BatchIndex + 1) * ClusterByTask; EndIndex = FMath::Min(NumClusters, EndIndex); ClusterBatchTasks[BatchIndex] = UE::Tasks::Launch(UE_SOURCE_LOCATION, [StartIndex, EndIndex, &ActiveClusterUnions = ActiveClusterUnions, &DirtyClusterUnions = PullData->DirtyClusterUnions]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_BufferClusterResultsTasks); for (int32 Idx = StartIndex; Idx < EndIndex; ++Idx) { ActiveClusterUnions[Idx]->BufferPhysicsResults_Internal(DirtyClusterUnions[Idx]); } }, GCBatchTasks); } }, GCPendingTask)
```

<a id="sym-1401223"></a>

## Chaos::Private::FTaskDispatcherSolver::BufferClusterResults::__anonfeacde620602

Source/Runtime/Experimental/Chaos/Private/TaskDispatcherSolver.cpp, строка 127 · function

```
Chaos::Private::FTaskDispatcherSolver::BufferClusterResults::__anonfeacde620602()
```

Лямбда AST · строки 127–159

```
126 Захват лямбды — [this, PullData]
128 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_BufferClusterResultsTask)
132 Объявляет — int32 NumClusters = ActiveClusterUnions.Num();
133 Объявляет — constexpr int32 MinClusterPerTask = 1;
134 Объявляет — const int32 NumTasks = FMath::Max(FMath::Min(FTaskGraphInterface::Get().GetNumWorkerThreads() - 1, Chaos::MaxNumWorkers), 1);
135 Объявляет — const int32 NumClusterTask = FMath::Max(FMath::Min(NumTasks, NumClusters), 1);
136 Объявляет — const int32 ClusterByTask = FMath::Max(FMath::DivideAndRoundUp(NumClusters, NumClusterTask), MinClusterPerTask);
137 Объявляет — const int32 NumClusterBatches = FMath::DivideAndRoundUp(NumClusters, ClusterByTask);
140 Вызывает ensure(PullData->DirtyClusterUnions.Num() == 0)
141 Вызывает PullData->DirtyClusterUnions.SetNum(NumClusters)
143 Вызывает ClusterBatchTasks.SetNum(NumClusterBatches)
144 Цикл — for (int32 BatchIndex = 0; BatchIndex < NumClusterBatches; BatchIndex++)
146   Объявляет — const int32 StartIndex = BatchIndex * ClusterByTask;
147   Объявляет — int32 EndIndex = (BatchIndex + 1) * ClusterByTask;
148   Записывает в EndIndex значение FMath::Min(NumClusters, EndIndex)
150   Записывает в ClusterBatchTasks[BatchIndex] значение UE::Tasks::Launch(UE_SOURCE_LOCATION, [StartIndex, EndIndex, &ActiveClusterUnions = ActiveClusterUnions, &DirtyClusterUnions = PullData->DirtyClusterUnions]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_BufferClusterResultsTasks); for (int32 Idx = StartIndex; Idx < EndIndex; ++Idx) { ActiveClusterUnions[Idx]->BufferPhysicsResults_Internal(DirtyClusterUnions[Idx]); } }, GCBatchTasks)
```

<a id="sym-1401224"></a>

## Chaos::Private::FTaskDispatcherSolver::BufferClusterResults::__anonfeacde620602::__anonfeacde620702

Source/Runtime/Experimental/Chaos/Private/TaskDispatcherSolver.cpp, строка 151 · function

```
Chaos::Private::FTaskDispatcherSolver::BufferClusterResults::__anonfeacde620602::__anonfeacde620702()
```

Лямбда AST · строки 151–157

```
150 Захват лямбды — [StartIndex, EndIndex, &ActiveClusterUnions = ActiveClusterUnions, &DirtyClusterUnions = PullData->DirtyClusterUnions]
152 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_BufferClusterResultsTasks)
153 Цикл — for (int32 Idx = StartIndex; Idx < EndIndex; ++Idx)
155   Вызывает ActiveClusterUnions[Idx]->BufferPhysicsResults_Internal(DirtyClusterUnions[Idx])
```

<a id="sym-1401225"></a>

## Chaos::Private::FTaskDispatcherSolver::WaitTaskEndBufferResults

Source/Runtime/Experimental/Chaos/Private/TaskDispatcherSolver.cpp, строка 162 · function

```
void Chaos::Private::FTaskDispatcherSolver::WaitTaskEndBufferResults() const
```

AST · строки 162–177

```
164 Вызывает check(ActiveRigidArray.Num() == NumRigidBatches)
165 Вызывает check(ActiveRigidArray.Num() == DirtyRigidPendingTasks.Num())
168 Вызывает UE::Tasks::Wait(TArray<UE::Tasks::FTask>{GCPendingTask})
171 Вызывает UE::Tasks::Wait(TArray<UE::Tasks::FTask>{ClusterPendingTask})
173 Объявляет — TArray<UE::Tasks::FTask> TaskToWaitOn({ PreviousCopyRigidTask });
174 Вызывает TaskToWaitOn.Append(GCBatchTasks)
175 Вызывает TaskToWaitOn.Append(ClusterBatchTasks)
176 Вызывает UE::Tasks::Wait(TaskToWaitOn)
```

<a id="sym-1401226"></a>

## Chaos::Private::FTaskDispatcherSolver::GetNumRigidBatches

Source/Runtime/Experimental/Chaos/Private/TaskDispatcherSolver.h, строка 55 · function

```
int32 Chaos::Private::FTaskDispatcherSolver::GetNumRigidBatches() const
```

AST · строки 55–55

```
55 Возвращает NumRigidBatches
```

<a id="sym-1401227"></a>

## Chaos::Private::FTaskDispatcherSolver::FTaskDispatcherSolver

Source/Runtime/Experimental/Chaos/Private/TaskDispatcherSolver.h, строка 57 · function

```
Chaos::Private::FTaskDispatcherSolver::FTaskDispatcherSolver()
```

AST · строки 57–59

```
58 Пустое тело функции.
```

<a id="sym-1401228"></a>

## Chaos::Private::FTaskDispatcherSolver::Initialize

Source/Runtime/Experimental/Chaos/Private/TaskDispatcherSolver.h, строка 61 · prototype

```
void Chaos::Private::FTaskDispatcherSolver::Initialize(TParticleView<FPBDRigidParticles> & DirtyParticles)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401214)

<a id="sym-1401229"></a>

## Chaos::Private::FTaskDispatcherSolver::GetActiveGC

Source/Runtime/Experimental/Chaos/Private/TaskDispatcherSolver.h, строка 63 · function

```
TArray<FGeometryCollectionPhysicsProxy * > & Chaos::Private::FTaskDispatcherSolver::GetActiveGC()
```

Границы Ctags · строки 63–66

```
65 Возвращает ActiveGC
```

<a id="sym-1401230"></a>

## Chaos::Private::FTaskDispatcherSolver::CollectPhysicsResults

Source/Runtime/Experimental/Chaos/Private/TaskDispatcherSolver.h, строка 69 · function

```
int32 Chaos::Private::FTaskDispatcherSolver::CollectPhysicsResults(LambdaRigid CollectRigidResults,LambdaGCAndCluster CollectGCAndClustersResults,int32 NumDirty,int32 DispatchBatchIndex)
```

AST · строки 69–110

```
71 Объявляет — constexpr int32 MinRigidPerTask = 50;
72 Объявляет — const int32 NumTasks = FMath::Max(FMath::Min(FTaskGraphInterface::Get().GetNumWorkerThreads() - 1, Chaos::MaxNumWorkers), 1);
73 Объявляет — const int32 NumDirtyTask = FMath::Max(FMath::Min(NumTasks, NumDirty), 1);
74 Объявляет — const int32 DirtyByTask = FMath::Max(FMath::DivideAndRoundUp(NumDirty, NumDirtyTask), MinRigidPerTask);
75 Объявляет — const int32 LocalNumRigidBatches = FMath::DivideAndRoundUp(NumDirty, DirtyByTask);
81 Цикл — for (int32 BatchIndex = 0; BatchIndex < LocalNumRigidBatches; BatchIndex++)
83   Объявляет — const int32 StartIndex = BatchIndex * DirtyByTask;
84   Объявляет — int32 EndIndex = (BatchIndex + 1) * DirtyByTask;
85   Записывает в EndIndex значение FMath::Min(NumDirty, EndIndex)
87   Объявляет — TArray<FSingleParticlePhysicsProxy*>& ActiveRigid = ActiveRigidArray[DispatchBatchIndex + BatchIndex];
88   Вызывает ActiveRigid.Reset()
91   Объявляет — UE::Tasks::FTask DirtyPendingTask = UE::Tasks::Launch(UE_SOURCE_LOCATION, [StartIndex, EndIndex, &ActiveRigid, CollectRigidResults]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_CollectRigidsTasks); CollectRigidResults(StartIndex, EndIndex, ActiveRigid); });
96   Вызывает DirtyRigidPendingTasks.Add(DirtyPendingTask)
102 Объявляет — UE::Tasks::FTask DirtyPendingTask = UE::Tasks::Launch(UE_SOURCE_LOCATION, [this, NumDirty, CollectGCAndClustersResults]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_CollectGCAndClustersTasks); CollectGCAndClustersResults(0, NumDirty, ActiveGC, ActiveClusterUnions); }, DirtyGCAndClusterPendingTask);
107 Записывает в DirtyGCAndClusterPendingTask значение DirtyPendingTask
109 Возвращает LocalNumRigidBatches
```

<a id="sym-1401231"></a>

## Chaos::Private::FTaskDispatcherSolver::CollectPhysicsResults::__anon0ecf07070102

Source/Runtime/Experimental/Chaos/Private/TaskDispatcherSolver.h, строка 92 · function

```
Chaos::Private::FTaskDispatcherSolver::CollectPhysicsResults::__anon0ecf07070102()
```

Лямбда AST · строки 92–95

```
91 Захват лямбды — [StartIndex, EndIndex, &ActiveRigid, CollectRigidResults]
93 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_CollectRigidsTasks)
94 Вызывает CollectRigidResults(StartIndex, EndIndex, ActiveRigid)
```

<a id="sym-1401232"></a>

## Chaos::Private::FTaskDispatcherSolver::CollectPhysicsResults::__anon0ecf07070202

Source/Runtime/Experimental/Chaos/Private/TaskDispatcherSolver.h, строка 103 · function

```
Chaos::Private::FTaskDispatcherSolver::CollectPhysicsResults::__anon0ecf07070202()
```

Лямбда AST · строки 103–106

```
102 Захват лямбды — [this, NumDirty, CollectGCAndClustersResults]
104 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_CollectGCAndClustersTasks)
105 Вызывает CollectGCAndClustersResults(0, NumDirty, ActiveGC, ActiveClusterUnions)
```

<a id="sym-1401233"></a>

## Chaos::Private::FTaskDispatcherSolver::BufferRigidResults

Source/Runtime/Experimental/Chaos/Private/TaskDispatcherSolver.h, строка 112 · prototype

```
void Chaos::Private::FTaskDispatcherSolver::BufferRigidResults(FPullPhysicsData * PullData)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401215)

<a id="sym-1401234"></a>

## Chaos::Private::FTaskDispatcherSolver::BufferGCResults

Source/Runtime/Experimental/Chaos/Private/TaskDispatcherSolver.h, строка 113 · prototype

```
void Chaos::Private::FTaskDispatcherSolver::BufferGCResults(FPullPhysicsData * PullData,FPBDRigidsSolver * RigidsSolver)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401219)

<a id="sym-1401235"></a>

## Chaos::Private::FTaskDispatcherSolver::BufferClusterResults

Source/Runtime/Experimental/Chaos/Private/TaskDispatcherSolver.h, строка 114 · prototype

```
void Chaos::Private::FTaskDispatcherSolver::BufferClusterResults(FPullPhysicsData * PullData)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401222)

<a id="sym-1401236"></a>

## Chaos::Private::FTaskDispatcherSolver::WaitTaskEndBufferResults

Source/Runtime/Experimental/Chaos/Private/TaskDispatcherSolver.h, строка 115 · prototype

```
void Chaos::Private::FTaskDispatcherSolver::WaitTaskEndBufferResults() const
```

[Разбор связанной реализации](symbols-1402.md#sym-1401225)

<a id="sym-1401237"></a>

## FAutoRTFMChaosPhysSceneLock::RunTest

Source/Runtime/Experimental/Chaos/Private/Tests/AutoRTFMPhysSceneLockTests.cpp, строка 18 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FAutoRTFMChaosPhysSceneLock,"AutoRTFM + FPhysSceneLock",EAutomationTestFlags::EngineFilter|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ServerContext|EAutomationTestFlags::CommandletContext)bool FAutoRTFMChaosPhysSceneLock::RunTest(const FString & Parameters)
```

AST · строки 18–135

```
20 Если (!AutoRTFM::ForTheRuntime::IsAutoRTFMRuntimeEnabled())
22   Вызывает ExecutionInfo.AddEvent(FAutomationEvent(EAutomationEventType::Info, TEXT("SKIPPED 'FAutoRTFMChaosPhysSceneLock' test. AutoRTFM disabled.")))
24   Возвращает true
28 Вызывает AutoRTFM::Transact([&] { Chaos::FPhysSceneLock CreateInTransaction; })
34 Вызывает AutoRTFM::Transact([&] { Chaos::FPhysSceneLock CreateInTransaction; CreateInTransaction.ReadLock(); AutoRTFM::AbortTransaction(); })
42 Вызывает AutoRTFM::Transact([&] { Chaos::FPhysSceneLock CreateInTransaction; CreateInTransaction.ReadLock(); CreateInTransaction.ReadUnlock(); AutoRTFM::AbortTransaction(); })
52 Вызывает AutoRTFM::Transact([&] { Chaos::FPhysSceneLock CreateInTransaction; CreateInTransaction.ReadLock(); CreateInTransaction.ReadUnlock(); })
61 Вызывает AutoRTFM::Transact([&] { Chaos::FPhysSceneLock CreateInTransaction; CreateInTransaction.WriteLock(); AutoRTFM::AbortTransaction(); })
69 Вызывает AutoRTFM::Transact([&] { Chaos::FPhysSceneLock CreateInTransaction; CreateInTransaction.WriteLock(); CreateInTransaction.WriteUnlock(); AutoRTFM::AbortTransaction(); })
79 Вызывает AutoRTFM::Transact([&] { Chaos::FPhysSceneLock CreateInTransaction; CreateInTransaction.WriteLock(); CreateInTransaction.WriteUnlock(); })
88 Объявляет — Chaos::FPhysSceneLock CreateOutwithTransaction;
92 Вызывает AutoRTFM::Transact([&] { CreateOutwithTransaction.ReadLock(); AutoRTFM::AbortTransaction(); })
99 Вызывает AutoRTFM::Transact([&] { CreateOutwithTransaction.ReadLock(); CreateOutwithTransaction.ReadUnlock(); AutoRTFM::AbortTransaction(); })
107 Вызывает AutoRTFM::Transact([&] { CreateOutwithTransaction.ReadLock(); CreateOutwithTransaction.ReadUnlock(); })
114 Вызывает AutoRTFM::Transact([&] { CreateOutwithTransaction.WriteLock(); AutoRTFM::AbortTransaction(); })
121 Вызывает AutoRTFM::Transact([&] { CreateOutwithTransaction.WriteLock(); CreateOutwithTransaction.WriteUnlock(); AutoRTFM::AbortTransaction(); })
128 Вызывает AutoRTFM::Transact([&] { CreateOutwithTransaction.WriteLock(); CreateOutwithTransaction.WriteUnlock(); })
134 Возвращает true
```

<a id="sym-1401238"></a>

## FAutoRTFMChaosPhysSceneLock::RunTest::__anoncf7569af0102

Source/Runtime/Experimental/Chaos/Private/Tests/AutoRTFMPhysSceneLockTests.cpp, строка 29 · function

```
FAutoRTFMChaosPhysSceneLock::RunTest::__anoncf7569af0102
```

Лямбда AST · строки 29–31

```
28 Захват лямбды — [&]
30 Объявляет — Chaos::FPhysSceneLock CreateInTransaction;
```

<a id="sym-1401239"></a>

## FAutoRTFMChaosPhysSceneLock::RunTest::__anoncf7569af0202

Source/Runtime/Experimental/Chaos/Private/Tests/AutoRTFMPhysSceneLockTests.cpp, строка 35 · function

```
FAutoRTFMChaosPhysSceneLock::RunTest::__anoncf7569af0202
```

Лямбда AST · строки 35–39

```
34 Захват лямбды — [&]
36 Объявляет — Chaos::FPhysSceneLock CreateInTransaction;
37 Вызывает CreateInTransaction.ReadLock()
38 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1401240"></a>

## FAutoRTFMChaosPhysSceneLock::RunTest::__anoncf7569af0302

Source/Runtime/Experimental/Chaos/Private/Tests/AutoRTFMPhysSceneLockTests.cpp, строка 43 · function

```
FAutoRTFMChaosPhysSceneLock::RunTest::__anoncf7569af0302
```

Лямбда AST · строки 43–49

```
42 Захват лямбды — [&]
44 Объявляет — Chaos::FPhysSceneLock CreateInTransaction;
46 Вызывает CreateInTransaction.ReadLock()
47 Вызывает CreateInTransaction.ReadUnlock()
48 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1401241"></a>

## FAutoRTFMChaosPhysSceneLock::RunTest::__anoncf7569af0402

Source/Runtime/Experimental/Chaos/Private/Tests/AutoRTFMPhysSceneLockTests.cpp, строка 53 · function

```
FAutoRTFMChaosPhysSceneLock::RunTest::__anoncf7569af0402
```

Лямбда AST · строки 53–58

```
52 Захват лямбды — [&]
54 Объявляет — Chaos::FPhysSceneLock CreateInTransaction;
56 Вызывает CreateInTransaction.ReadLock()
57 Вызывает CreateInTransaction.ReadUnlock()
```

<a id="sym-1401242"></a>

## FAutoRTFMChaosPhysSceneLock::RunTest::__anoncf7569af0502

Source/Runtime/Experimental/Chaos/Private/Tests/AutoRTFMPhysSceneLockTests.cpp, строка 62 · function

```
FAutoRTFMChaosPhysSceneLock::RunTest::__anoncf7569af0502
```

Лямбда AST · строки 62–66

```
61 Захват лямбды — [&]
63 Объявляет — Chaos::FPhysSceneLock CreateInTransaction;
64 Вызывает CreateInTransaction.WriteLock()
65 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1401243"></a>

## FAutoRTFMChaosPhysSceneLock::RunTest::__anoncf7569af0602

Source/Runtime/Experimental/Chaos/Private/Tests/AutoRTFMPhysSceneLockTests.cpp, строка 70 · function

```
FAutoRTFMChaosPhysSceneLock::RunTest::__anoncf7569af0602
```

Лямбда AST · строки 70–76

```
69 Захват лямбды — [&]
71 Объявляет — Chaos::FPhysSceneLock CreateInTransaction;
73 Вызывает CreateInTransaction.WriteLock()
74 Вызывает CreateInTransaction.WriteUnlock()
75 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1401244"></a>

## FAutoRTFMChaosPhysSceneLock::RunTest::__anoncf7569af0702

Source/Runtime/Experimental/Chaos/Private/Tests/AutoRTFMPhysSceneLockTests.cpp, строка 80 · function

```
FAutoRTFMChaosPhysSceneLock::RunTest::__anoncf7569af0702
```

Лямбда AST · строки 80–85

```
79 Захват лямбды — [&]
81 Объявляет — Chaos::FPhysSceneLock CreateInTransaction;
83 Вызывает CreateInTransaction.WriteLock()
84 Вызывает CreateInTransaction.WriteUnlock()
```

<a id="sym-1401245"></a>

## FAutoRTFMChaosPhysSceneLock::RunTest::__anoncf7569af0802

Source/Runtime/Experimental/Chaos/Private/Tests/AutoRTFMPhysSceneLockTests.cpp, строка 93 · function

```
FAutoRTFMChaosPhysSceneLock::RunTest::__anoncf7569af0802
```

Лямбда AST · строки 93–96

```
92 Захват лямбды — [&]
94 Вызывает CreateOutwithTransaction.ReadLock()
95 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1401246"></a>

## FAutoRTFMChaosPhysSceneLock::RunTest::__anoncf7569af0902

Source/Runtime/Experimental/Chaos/Private/Tests/AutoRTFMPhysSceneLockTests.cpp, строка 100 · function

```
FAutoRTFMChaosPhysSceneLock::RunTest::__anoncf7569af0902
```

Лямбда AST · строки 100–104

```
99 Захват лямбды — [&]
101 Вызывает CreateOutwithTransaction.ReadLock()
102 Вызывает CreateOutwithTransaction.ReadUnlock()
103 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1401247"></a>

## FAutoRTFMChaosPhysSceneLock::RunTest::__anoncf7569af0a02

Source/Runtime/Experimental/Chaos/Private/Tests/AutoRTFMPhysSceneLockTests.cpp, строка 108 · function

```
FAutoRTFMChaosPhysSceneLock::RunTest::__anoncf7569af0a02
```

Лямбда AST · строки 108–111

```
107 Захват лямбды — [&]
109 Вызывает CreateOutwithTransaction.ReadLock()
110 Вызывает CreateOutwithTransaction.ReadUnlock()
```

<a id="sym-1401248"></a>

## FAutoRTFMChaosPhysSceneLock::RunTest::__anoncf7569af0b02

Source/Runtime/Experimental/Chaos/Private/Tests/AutoRTFMPhysSceneLockTests.cpp, строка 115 · function

```
FAutoRTFMChaosPhysSceneLock::RunTest::__anoncf7569af0b02
```

Лямбда AST · строки 115–118

```
114 Захват лямбды — [&]
116 Вызывает CreateOutwithTransaction.WriteLock()
117 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1401249"></a>

## FAutoRTFMChaosPhysSceneLock::RunTest::__anoncf7569af0c02

Source/Runtime/Experimental/Chaos/Private/Tests/AutoRTFMPhysSceneLockTests.cpp, строка 122 · function

```
FAutoRTFMChaosPhysSceneLock::RunTest::__anoncf7569af0c02
```

Лямбда AST · строки 122–126

```
121 Захват лямбды — [&]
123 Вызывает CreateOutwithTransaction.WriteLock()
124 Вызывает CreateOutwithTransaction.WriteUnlock()
125 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1401250"></a>

## FAutoRTFMChaosPhysSceneLock::RunTest::__anoncf7569af0d02

Source/Runtime/Experimental/Chaos/Private/Tests/AutoRTFMPhysSceneLockTests.cpp, строка 129 · function

```
FAutoRTFMChaosPhysSceneLock::RunTest::__anoncf7569af0d02
```

Лямбда AST · строки 129–132

```
128 Захват лямбды — [&]
130 Вызывает CreateOutwithTransaction.WriteLock()
131 Вызывает CreateOutwithTransaction.WriteUnlock()
```

<a id="sym-1401251"></a>

## FAutoRTFMChaosRefCountedObject::RunTest

Source/Runtime/Experimental/Chaos/Private/Tests/AutoRTFMRefCountedObjectTests.cpp, строка 18 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FAutoRTFMChaosRefCountedObject,"AutoRTFM + ChaosRefCountedObject",EAutomationTestFlags::EngineFilter|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ServerContext|EAutomationTestFlags::CommandletContext)bool FAutoRTFMChaosRefCountedObject::RunTest(const FString & Parameters)
```

AST · строки 18–108

```
20 Если (!AutoRTFM::ForTheRuntime::IsAutoRTFMRuntimeEnabled())
22   Вызывает ExecutionInfo.AddEvent(FAutomationEvent(EAutomationEventType::Info, TEXT("SKIPPED 'FAutoRTFMChaosRefCountedObject' test. AutoRTFM disabled.")))
24   Возвращает true
28 Вызывает AutoRTFM::Transact([&] { Chaos::FChaosRefCountedObject DoNothingObject; })
35 Объявляет — auto* TransientObject = new Chaos::FChaosRefCountedObject();
36 Вызывает AutoRTFM::Transact([&] { TransientObject->AddRef(); TransientObject->Release(); })
45 Объявляет — auto* TransientObject = new Chaos::FChaosRefCountedObject();
46 Вызывает TransientObject->AddRef()
47 Вызывает CHECK_EQ(TransientObject->GetRefCount(), 1)
48 Вызывает AutoRTFM::Transact([&] { TransientObject->AddRef(); CHECK_EQ(TransientObject->GetRefCount(), 2); AutoRTFM::AbortTransaction(); })
54 Вызывает CHECK_EQ(TransientObject->GetRefCount(), 1)
55 Вызывает TransientObject->Release()
60 Объявляет — auto* TransientObject = new Chaos::FChaosRefCountedObject();
61 Вызывает TransientObject->AddRef()
62 Вызывает CHECK_EQ(TransientObject->GetRefCount(), 1)
63 Вызывает AutoRTFM::Transact([&] { TransientObject->Release(); AutoRTFM::AbortTransaction(); })
68 Вызывает CHECK_EQ(TransientObject->GetRefCount(), 1)
69 Вызывает TransientObject->Release()
75 Объявляет — auto TransientObject = MakeUnique<Chaos::FChaosRefCountedObject>();
76 Вызывает AutoRTFM::Transact([&] { TransientObject->AddRef(); AutoRTFM::AbortTransaction(); })
81 Вызывает CHECK_EQ(TransientObject->GetRefCount(), 0)
87 Объявляет — auto PersistentObject = MakeUnique<Chaos::FChaosRefCountedObject>();
88 Вызывает PersistentObject->MakePersistent()
89 Вызывает AutoRTFM::Transact([&] { PersistentObject->AddRef(); PersistentObject->Release(); })
98 Объявляет — auto PersistentObject = MakeUnique<Chaos::FChaosRefCountedObject>();
99 Вызывает AutoRTFM::Transact([&] { PersistentObject->MakePersistent(); PersistentObject->AddRef(); PersistentObject->Release(); })
107 Возвращает true
```

<a id="sym-1401252"></a>

## FAutoRTFMChaosRefCountedObject::RunTest::__anon3bc24eda0102

Source/Runtime/Experimental/Chaos/Private/Tests/AutoRTFMRefCountedObjectTests.cpp, строка 29 · function

```
FAutoRTFMChaosRefCountedObject::RunTest::__anon3bc24eda0102
```

Лямбда AST · строки 29–31

```
28 Захват лямбды — [&]
30 Объявляет — Chaos::FChaosRefCountedObject DoNothingObject;
```

<a id="sym-1401253"></a>

## FAutoRTFMChaosRefCountedObject::RunTest::__anon3bc24eda0202

Source/Runtime/Experimental/Chaos/Private/Tests/AutoRTFMRefCountedObjectTests.cpp, строка 37 · function

```
FAutoRTFMChaosRefCountedObject::RunTest::__anon3bc24eda0202
```

Лямбда AST · строки 37–40

```
36 Захват лямбды — [&]
38 Вызывает TransientObject->AddRef()
39 Вызывает TransientObject->Release()
```

<a id="sym-1401254"></a>

## FAutoRTFMChaosRefCountedObject::RunTest::__anon3bc24eda0302

Source/Runtime/Experimental/Chaos/Private/Tests/AutoRTFMRefCountedObjectTests.cpp, строка 49 · function

```
FAutoRTFMChaosRefCountedObject::RunTest::__anon3bc24eda0302
```

Лямбда AST · строки 49–53

```
48 Захват лямбды — [&]
50 Вызывает TransientObject->AddRef()
51 Вызывает CHECK_EQ(TransientObject->GetRefCount(), 2)
52 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1401255"></a>

## FAutoRTFMChaosRefCountedObject::RunTest::__anon3bc24eda0402

Source/Runtime/Experimental/Chaos/Private/Tests/AutoRTFMRefCountedObjectTests.cpp, строка 64 · function

```
FAutoRTFMChaosRefCountedObject::RunTest::__anon3bc24eda0402
```

Лямбда AST · строки 64–67

```
63 Захват лямбды — [&]
65 Вызывает TransientObject->Release()
66 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1401256"></a>

## FAutoRTFMChaosRefCountedObject::RunTest::__anon3bc24eda0502

Source/Runtime/Experimental/Chaos/Private/Tests/AutoRTFMRefCountedObjectTests.cpp, строка 77 · function

```
FAutoRTFMChaosRefCountedObject::RunTest::__anon3bc24eda0502
```

Лямбда AST · строки 77–80

```
76 Захват лямбды — [&]
78 Вызывает TransientObject->AddRef()
79 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1401257"></a>

## FAutoRTFMChaosRefCountedObject::RunTest::__anon3bc24eda0602

Source/Runtime/Experimental/Chaos/Private/Tests/AutoRTFMRefCountedObjectTests.cpp, строка 90 · function

```
FAutoRTFMChaosRefCountedObject::RunTest::__anon3bc24eda0602
```

Лямбда AST · строки 90–93

```
89 Захват лямбды — [&]
91 Вызывает PersistentObject->AddRef()
92 Вызывает PersistentObject->Release()
```

<a id="sym-1401258"></a>

## FAutoRTFMChaosRefCountedObject::RunTest::__anon3bc24eda0702

Source/Runtime/Experimental/Chaos/Private/Tests/AutoRTFMRefCountedObjectTests.cpp, строка 100 · function

```
FAutoRTFMChaosRefCountedObject::RunTest::__anon3bc24eda0702
```

Лямбда AST · строки 100–104

```
99 Захват лямбды — [&]
101 Вызывает PersistentObject->MakePersistent()
102 Вызывает PersistentObject->AddRef()
103 Вызывает PersistentObject->Release()
```

<a id="sym-1401259"></a>

## FkHitResult::FkHitResult

Source/Runtime/Experimental/Chaos/Private/kDOP.h, строка 24 · function

```
FkHitResult::FkHitResult()
```

AST · строки 24–29

```
25 Инициализирует — : Normal (0,0,0,0) , Time (1.0f) , Item (INDEX_NONE)
28 Пустое тело функции.
```

<a id="sym-1401260"></a>

## TTraversalHistory::TTraversalHistory

Source/Runtime/Experimental/Chaos/Private/kDOP.h, строка 84 · function

```
TTraversalHistory::TTraversalHistory()
```

AST · строки 84–91

```
86 Цикл — for (int32 NodeIndex = 0; NodeIndex < NodeHistoryLength; NodeIndex++)
89   Записывает в Nodes[NodeIndex] значение 0xFFFFFFFF
```

<a id="sym-1401261"></a>

## TTraversalHistory::AddNode

Source/Runtime/Experimental/Chaos/Private/kDOP.h, строка 93 · function

```
TTraversalHistory TTraversalHistory::AddNode(KDOP_IDX_TYPE NewNodeIndex) const
```

AST · строки 93–101

```
95 Объявляет — TTraversalHistory NewHistory;
97 Вызывает CopyAssignItems(NewHistory.Nodes + 1, Nodes, NodeHistoryLength - 1)
99 Записывает в NewHistory.Nodes[0] значение NewNodeIndex
100 Возвращает NewHistory
```

<a id="sym-1401262"></a>

## TTraversalHistory::GetOldestNode

Source/Runtime/Experimental/Chaos/Private/kDOP.h, строка 103 · function

```
KDOP_IDX_TYPE TTraversalHistory::GetOldestNode() const
```

AST · строки 103–107

```
106 Возвращает Nodes[NodeHistoryLength - 1]
```

<a id="sym-1401263"></a>

## appLineCheckTriangle

Source/Runtime/Experimental/Chaos/Private/kDOP.h, строка 123 · function

```
bool appLineCheckTriangle(const FVector4 & Start,const FVector4 & End,const FVector4 & Dir,const FVector4 & V0,const FVector4 & V1,const FVector4 & V2,const FVector4 & Normal,float & IntersectionTime)
```

AST с фрагментами · строки 123–167

```
125 Объявляет — const FPlane::FReal StartDist = FPlane(Normal).PlaneDot(Start);
126 Объявляет — const FPlane::FReal EndDist = FPlane(Normal).PlaneDot(End);
129 Ветка препроцессора — #if 1
130   Если ((StartDist == EndDist) || (StartDist < -0.001f && EndDist < -0.001f) || (StartDist > 0.001f && EndDist > 0.001f))
132     Если ( (StartDist * EndDist) > -0.0001f )
132       Операция — 
135 Возвращает false
139 Объявляет — float Time = float(-StartDist / (EndDist - StartDist));
142 Если (Time < 0.f || Time >= IntersectionTime)
144   Возвращает false
148 Объявляет — const FVector4& Intersection = Start + Dir * Time;
149 Объявляет — const FVector4* Verts[3] = { &V0, &V1, &V2 };
155 Цикл — for( int32 SideIndex = 0; SideIndex < 3; SideIndex++ )
157   Объявляет — const FVector4& SideDirection = Normal ^ (*Verts[(SideIndex + 1) % 3] - *Verts[SideIndex]);
158   Объявляет — const FVector4::FReal SideW = Dot3(SideDirection, *Verts[SideIndex]);
159   Объявляет — const FVector4::FReal DotW = Dot3(SideDirection, Intersection);
160   Если ((DotW - SideW) >= 0.001f)
162     Возвращает false
165 Записывает в IntersectionTime значение Time
166 Возвращает true
```

<a id="sym-1401264"></a>

## appLineCheckTriangleSOA

Source/Runtime/Experimental/Chaos/Private/kDOP.h, строка 191 · function

```
int32 appLineCheckTriangleSOA(const FVector3SOA & Start,const FVector3SOA & End,const FVector3SOA & Dir,const FTriangleSOA & Triangle4,float & InOutIntersectionTime)
```

AST · строки 191–269

```
193 Объявляет — VectorRegister TriangleMask;
195 Объявляет — VectorRegister StartDist;
196 Записывает в StartDist значение VectorMultiplyAdd( Triangle4.Normals.X, Start.X, Triangle4.Normals.W )
197 Записывает в StartDist значение VectorMultiplyAdd( Triangle4.Normals.Y, Start.Y, StartDist )
198 Записывает в StartDist значение VectorMultiplyAdd( Triangle4.Normals.Z, Start.Z, StartDist )
200 Объявляет — VectorRegister EndDist;
201 Записывает в EndDist значение VectorMultiplyAdd( Triangle4.Normals.X, End.X, Triangle4.Normals.W )
202 Записывает в EndDist значение VectorMultiplyAdd( Triangle4.Normals.Y, End.Y, EndDist )
203 Записывает в EndDist значение VectorMultiplyAdd( Triangle4.Normals.Z, End.Z, EndDist )
206 Записывает в TriangleMask значение VectorCompareLE(VectorMultiply(StartDist, EndDist), GSmallNegativeNumber)
207 Если ( VectorMaskBits(TriangleMask) == 0 )
209   Возвращает -1
213 Объявляет — VectorRegister Time = VectorDivide( StartDist, VectorSubtract(StartDist, EndDist) );
216 Объявляет — VectorRegister IntersectionTime = VectorLoadFloat1( &InOutIntersectionTime );
217 Записывает в TriangleMask значение VectorBitwiseAnd( TriangleMask, VectorCompareGE( Time, VectorZero() ) )
218 Записывает в TriangleMask значение VectorBitwiseAnd( TriangleMask, VectorCompareLT( Time, IntersectionTime ) )
219 Если ( VectorMaskBits(TriangleMask) == 0 )
221   Возвращает -1
225 Объявляет — const VectorRegister IntersectionX = VectorMultiplyAdd( Dir.X, Time, Start.X );
226 Объявляет — const VectorRegister IntersectionY = VectorMultiplyAdd( Dir.Y, Time, Start.Y );
227 Объявляет — const VectorRegister IntersectionZ = VectorMultiplyAdd( Dir.Z, Time, Start.Z );
230 Цикл — for( int32 SideIndex = 0; SideIndex < 3; SideIndex++ )
232   Объявляет — const VectorRegister EdgeX = VectorSubtract( Triangle4.Positions[(SideIndex + 1) % 3].X, Triangle4.Positions[SideIndex].X );
233   Объявляет — const VectorRegister EdgeY = VectorSubtract( Triangle4.Positions[(SideIndex + 1) % 3].Y, Triangle4.Positions[SideIndex].Y );
234   Объявляет — const VectorRegister EdgeZ = VectorSubtract( Triangle4.Positions[(SideIndex + 1) % 3].Z, Triangle4.Positions[SideIndex].Z );
235   Объявляет — const VectorRegister SideDirectionX = VectorNegateMultiplyAdd( Triangle4.Normals.Z, EdgeY, VectorMultiply(Triangle4.Normals.Y, EdgeZ) );
236   Объявляет — const VectorRegister SideDirectionY = VectorNegateMultiplyAdd( Triangle4.Normals.X, EdgeZ, VectorMultiply(Triangle4.Normals.Z, EdgeX) );
237   Объявляет — const VectorRegister SideDirectionZ = VectorNegateMultiplyAdd( Triangle4.Normals.Y, EdgeX, VectorMultiply(Triangle4.Normals.X, EdgeY) );
238   Объявляет — VectorRegister SideW;
239   Записывает в SideW значение VectorMultiply( SideDirectionX, Triangle4.Positions[SideIndex].X )
240   Записывает в SideW значение VectorMultiplyAdd( SideDirectionY, Triangle4.Positions[SideIndex].Y, SideW )
241   Записывает в SideW значение VectorMultiplyAdd( SideDirectionZ, Triangle4.Positions[SideIndex].Z, SideW )
242   Объявляет — VectorRegister DotW;
243   Записывает в DotW значение VectorMultiply( SideDirectionX, IntersectionX )
244   Записывает в DotW значение VectorMultiplyAdd( SideDirectionY, IntersectionY, DotW )
245   Записывает в DotW значение VectorMultiplyAdd( SideDirectionZ, IntersectionZ, DotW )
246   Записывает в TriangleMask значение VectorBitwiseAnd( TriangleMask, VectorCompareLT( VectorSubtract(DotW, SideW), GSmallNumber ) )
247   Если ( VectorMaskBits(TriangleMask) == 0 )
249     Возвращает -1
254 Записывает в Time значение VectorSelect( TriangleMask, Time, VectorOne() )
257 Объявляет — VectorRegister BestTimes = VectorMin( Time, VectorSwizzle(Time, 2, 3, 0, 0) );
258 Записывает в BestTimes значение VectorMin( BestTimes, VectorSwizzle(BestTimes, 1, 0, 0, 0) )
259 Записывает в IntersectionTime значение VectorReplicate( BestTimes, 0 )
263 Объявляет — int32 SubIndex = VectorMaskBits( VectorCompareEQ( Time, IntersectionTime ) );
264 Записывает в SubIndex значение appCountTrailingZeros( SubIndex )
267 Вызывает VectorStoreFloat1( IntersectionTime, &InOutIntersectionTime )
268 Возвращает SubIndex
```

<a id="sym-1401265"></a>

## FkDOPBuildCollisionTriangle::GetCentroid

Source/Runtime/Experimental/Chaos/Private/kDOP.h, строка 292 · function

```
FVector4 FkDOPBuildCollisionTriangle::GetCentroid() const
```

AST · строки 292–295

```
294 Возвращает (V0 + V1 + V2) / 3.f
```

<a id="sym-1401266"></a>

## FkDOPBuildCollisionTriangle::GetLocalNormal

Source/Runtime/Experimental/Chaos/Private/kDOP.h, строка 296 · function

```
FVector4 FkDOPBuildCollisionTriangle::GetLocalNormal() const
```

AST · строки 296–301

```
298 Объявляет — FVector4 LocalNormal = ((V1 - V2) ^ (V0 - V2)).GetSafeNormal();
299 Записывает в LocalNormal.W значение Dot3(V0, LocalNormal)
300 Возвращает LocalNormal
```

<a id="sym-1401267"></a>

## FkDOPBuildCollisionTriangle::FkDOPBuildCollisionTriangle

Source/Runtime/Experimental/Chaos/Private/kDOP.h, строка 307 · function

```
FkDOPBuildCollisionTriangle::FkDOPBuildCollisionTriangle(KDOP_IDX_TYPE InMaterialIndex,const FVector4 & vert0,const FVector4 & vert1,const FVector4 & vert2)
```

AST · строки 307–313

```
309 Инициализирует — : V0(vert0), V1(vert1), V2(vert2), MaterialIndex(InMaterialIndex)
312 Пустое тело функции.
```

<a id="sym-1401268"></a>

## FFourBox::SetBox

Source/Runtime/Experimental/Chaos/Private/kDOP.h, строка 342 · function

```
void FFourBox::SetBox(int32 BoundingVolumeIndex,const FBox & Box)
```

AST · строки 342–351

```
344 Операция — using FVec4Real = decltype(FVector4::X);
345 Записывает в Min[0].Component(BoundingVolumeIndex) значение (FVec4Real)Box.Min.X
346 Записывает в Min[1].Component(BoundingVolumeIndex) значение (FVec4Real)Box.Min.Y
347 Записывает в Min[2].Component(BoundingVolumeIndex) значение (FVec4Real)Box.Min.Z
348 Записывает в Max[0].Component(BoundingVolumeIndex) значение (FVec4Real)Box.Max.X
349 Записывает в Max[1].Component(BoundingVolumeIndex) значение (FVec4Real)Box.Max.Y
350 Записывает в Max[2].Component(BoundingVolumeIndex) значение (FVec4Real)Box.Max.Z
```

<a id="sym-1401269"></a>

## FFourBox::GetBox

Source/Runtime/Experimental/Chaos/Private/kDOP.h, строка 360 · function

```
FBox FFourBox::GetBox(int32 BoundingVolumeIndex)
```

AST · строки 360–366

```
362 Объявляет — FBox Box;
363 Записывает в Box.Min значение FVector4(Min[0][BoundingVolumeIndex],Min[1][BoundingVolumeIndex],Min[2][BoundingVolumeIndex],1)
364 Записывает в Box.Max значение FVector4(Max[0][BoundingVolumeIndex],Max[1][BoundingVolumeIndex],Max[2][BoundingVolumeIndex],1)
365 Возвращает Box
```

<a id="sym-1401270"></a>

## TkDOPNode::TkDOPNode

Source/Runtime/Experimental/Chaos/Private/kDOP.h, строка 415 · function

```
TkDOPNode::TkDOPNode()
```

AST · строки 415–419

```
417 Записывает в n.LeftNode значение ((KDOP_IDX_TYPE) -1)
418 Записывает в n.RightNode значение ((KDOP_IDX_TYPE) -1)
```

<a id="sym-1401271"></a>

## TkDOPNode::SplitTriangleList

Source/Runtime/Experimental/Chaos/Private/kDOP.h, строка 432 · function

```
FBox TkDOPNode::SplitTriangleList(int32 Start,int32 NumTris,TArray<FkDOPBuildCollisionTriangle<KDOP_IDX_TYPE>> & BuildTriangles,kDOPArray<FTriangleSOA> & SOATriangles,kDOPArray<NodeType> & Nodes)
```

AST · строки 432–633

```
438 Если (NumTris > 4)
441   Записывает в bIsLeaf значение 0
442   Записывает в Occupancy значение 0
443   Объявляет — int32 BestPlane = -1;
444   Объявляет — double BestMean = 0.f;
445   Объявляет — double BestVariance = 0.f;
449   Объявляет — double Mean[NUM_PLANES] = { 0 };
450   Объявляет — double Variance[NUM_PLANES] = { 0 };
453   Цикл — for (int32 nTriangle = Start; nTriangle < Start + NumTris; nTriangle++)
458     Объявляет — FVector4 Centroid = BuildTriangles[nTriangle].GetCentroid();
460     Цикл — for (int32 nPlane = 0; nPlane < NUM_PLANES; nPlane++)
462       Обновляет Mean[nPlane] операцией += с Centroid[nPlane]
467   Цикл — for (int32 nPlane = 0; nPlane < NUM_PLANES; nPlane++)
469     Обновляет Mean[nPlane] операцией /= с NumTris
473   Цикл — for (int32 nTriangle = Start; nTriangle < Start + NumTris; nTriangle++)
476     Объявляет — FVector4 Centroid = BuildTriangles[nTriangle].GetCentroid();
479     Цикл — for (int32 nPlane = 0; nPlane < NUM_PLANES; nPlane++)
481       Обновляет Variance[nPlane] операцией += с (Centroid[nPlane] - Mean[nPlane]) * (Centroid[nPlane] - Mean[nPlane])
486   Цикл — for (int32 nPlane = 0; nPlane < NUM_PLANES; nPlane++)
489     Обновляет Variance[nPlane] операцией /= с NumTris
490     Если (Variance[nPlane] >= BestVariance)
492       Записывает в BestPlane значение nPlane
493       Записывает в BestVariance значение Variance[nPlane]
494       Записывает в BestMean значение Mean[nPlane]
501   Объявляет — int32 Left = Start - 1;
502   Объявляет — int32 Right = Start + NumTris;
504   Цикл — for (;;)
509     Объявляет — FVector4::FReal Dot;
511     Цикл — for (++Left; Left < Right; ++Left)
513       Записывает в Dot значение BuildTriangles[Left].GetCentroid()[BestPlane]
514       Если (Dot < BestMean)
516         Выходит из ближайшего цикла или switch — break;
519     Если (Left == Right)
521       Выходит из ближайшего цикла или switch — break;
524     Цикл — for (--Right; Left < Right; --Right)
526       Записывает в Dot значение BuildTriangles[Right].GetCentroid()[BestPlane]
527       Если (Dot >= BestMean)
529         Выходит из ближайшего цикла или switch — break;
532     Если (Left == Right)
534       Выходит из ближайшего цикла или switch — break;
537     Вызывает Swap(BuildTriangles[Left], BuildTriangles[Right])
542   Если (Left == Start + NumTris || Right == Start)
544     Записывает в Left значение Start + (NumTris / 2)
547   Записывает в n.LeftNode значение Nodes.AddZeroed(2)
548   Записывает в n.RightNode значение n.LeftNode + 1
550   Объявляет — FBox LeftBoundingVolume = Nodes[n.LeftNode].SplitTriangleList(Start,Left - Start,BuildTriangles,SOATriangles,Nodes);
551   Вызывает BoundingVolumes.SetBox(0,LeftBoundingVolume)
553   Вызывает BoundingVolumes.SetBox(2,Nodes[n.LeftNode].BoundingVolumes.GetBox(0))
554   Вызывает BoundingVolumes.SetBox(3,Nodes[n.LeftNode].BoundingVolumes.GetBox(1))
557   Объявляет — FBox RightBoundingVolume = Nodes[n.RightNode].SplitTriangleList(Left,Start + NumTris - Left,BuildTriangles,SOATriangles,Nodes);
558   Вызывает BoundingVolumes.SetBox(1,RightBoundingVolume)
561   Возвращает LeftBoundingVolume + RightBoundingVolume
563 Иначе
569   Объявляет — FkDOPBuildCollisionTriangle<KDOP_IDX_TYPE> EmptyTriangle(0,FVector4(0,0,0,0),FVector4(0,0,0,0),FVector4(0,0,0,0));
571   Записывает в t.StartIndex значение SOATriangles.Num()
572   Записывает в t.NumTriangles значение Align<int32>(NumTris, 4) / 4
573   Вызывает SOATriangles.AddZeroed( t.NumTriangles )
575   Объявляет — int32 BuildTriIndex = Start;
576   Цикл — for ( uint32 SOAIndex=0; SOAIndex < t.NumTriangles; ++SOAIndex )
578     Объявляет — FkDOPBuildCollisionTriangle<KDOP_IDX_TYPE>* Tris[4] = { &EmptyTriangle, &EmptyTriangle, &EmptyTriangle, &EmptyTriangle };
579     Объявляет — FTriangleSOA& SOA = SOATriangles[t.StartIndex + SOAIndex];
580     Объявляет — int32 SubIndex = 0;
581     Цикл — for ( ; SubIndex < 4 && BuildTriIndex < (Start+NumTris); ++SubIndex, ++BuildTriIndex )
583       Записывает в Tris[SubIndex] значение &BuildTriangles[BuildTriIndex]
584       Записывает в SOA.Payload[SubIndex] значение Tris[SubIndex]->MaterialIndex
586     Цикл — for ( ; SubIndex < 4; ++SubIndex )
588       Записывает в SOA.Payload[SubIndex] значение 0xffffffff
591     Записывает в SOA.Positions[0].X значение VectorSet( Tris[0]->V0.X, Tris[1]->V0.X, Tris[2]->V0.X, Tris[3]->V0.X )
592     Записывает в SOA.Positions[0].Y значение VectorSet( Tris[0]->V0.Y, Tris[1]->V0.Y, Tris[2]->V0.Y, Tris[3]->V0.Y )
593     Записывает в SOA.Positions[0].Z значение VectorSet( Tris[0]->V0.Z, Tris[1]->V0.Z, Tris[2]->V0.Z, Tris[3]->V0.Z )
594     Записывает в SOA.Positions[1].X значение VectorSet( Tris[0]->V1.X, Tris[1]->V1.X, Tris[2]->V1.X, Tris[3]->V1.X )
595     Записывает в SOA.Positions[1].Y значение VectorSet( Tris[0]->V1.Y, Tris[1]->V1.Y, Tris[2]->V1.Y, Tris[3]->V1.Y )
596     Записывает в SOA.Positions[1].Z значение VectorSet( Tris[0]->V1.Z, Tris[1]->V1.Z, Tris[2]->V1.Z, Tris[3]->V1.Z )
597     Записывает в SOA.Positions[2].X значение VectorSet( Tris[0]->V2.X, Tris[1]->V2.X, Tris[2]->V2.X, Tris[3]->V2.X )
598     Записывает в SOA.Positions[2].Y значение VectorSet( Tris[0]->V2.Y, Tris[1]->V2.Y, Tris[2]->V2.Y, Tris[3]->V2.Y )
599     Записывает в SOA.Positions[2].Z значение VectorSet( Tris[0]->V2.Z, Tris[1]->V2.Z, Tris[2]->V2.Z, Tris[3]->V2.Z )
601     Объявляет — const FVector4& Tris0LocalNormal = Tris[0]->GetLocalNormal();
602     Объявляет — const FVector4& Tris1LocalNormal = Tris[1]->GetLocalNormal();
603     Объявляет — const FVector4& Tris2LocalNormal = Tris[2]->GetLocalNormal();
604     Объявляет — const FVector4& Tris3LocalNormal = Tris[3]->GetLocalNormal();
606     Записывает в SOA.Normals.X значение VectorSet( Tris0LocalNormal.X, Tris1LocalNormal.X, Tris2LocalNormal.X, Tris3LocalNormal.X )
607     Записывает в SOA.Normals.Y значение VectorSet( Tris0LocalNormal.Y, Tris1LocalNormal.Y, Tris2LocalNormal.Y, Tris3LocalNormal.Y )
608     Записывает в SOA.Normals.Z значение VectorSet( Tris0LocalNormal.Z, Tris1LocalNormal.Z, Tris2LocalNormal.Z, Tris3LocalNormal.Z )
609     Записывает в SOA.Normals.W значение VectorSet( -Tris0LocalNormal.W, -Tris1LocalNormal.W, -Tris2LocalNormal.W, -Tris3LocalNormal.W )
613   Записывает в bIsLeaf значение 1
615   Вызывает check(NumTris <= std::numeric_limits<uint8>::max())
616   Записывает в Occupancy значение static_cast<uint8>(NumTris)
619   Объявляет — FBox BoundingVolume(ForceInit);
620   Цикл — for (int32 TriangleIndex=Start; TriangleIndex<Start + NumTris; TriangleIndex++)
622     Обновляет BoundingVolume операцией += с FVector(BuildTriangles[TriangleIndex].V0)
623     Обновляет BoundingVolume операцией += с FVector(BuildTriangles[TriangleIndex].V1)
624     Обновляет BoundingVolume операцией += с FVector(BuildTriangles[TriangleIndex].V2)
626   Вызывает BoundingVolumes.SetBox(0,BoundingVolume)
627   Вызывает BoundingVolumes.SetBox(1,BoundingVolume)
628   Вызывает BoundingVolumes.SetBox(2,BoundingVolume)
629   Вызывает BoundingVolumes.SetBox(3,BoundingVolume)
631   Возвращает BoundingVolume
```

<a id="sym-1401272"></a>

## TkDOPNode::LineCheckBounds

Source/Runtime/Experimental/Chaos/Private/kDOP.h, строка 655 · function

```
void TkDOPNode::LineCheckBounds(TkDOPLineCollisionCheck<COLL_DATA_PROVIDER,KDOP_IDX_TYPE> & Check,FVector4 & HitTime,int32 NodeHit[4]) const
```

AST · строки 655–726

```
657 Операция — #define PLAIN_C 0
658 Ветка препроцессора — #if PLAIN_C
659   Цикл — for( int32 BoxIndex=0; BoxIndex<4; BoxIndex++ )
662     Объявляет — FVector4 BoxMin( BoundingVolumes.Min[0][BoxIndex], BoundingVolumes.Min[1][BoxIndex], BoundingVolumes.Min[2][BoxIndex], 0 );
663     Объявляет — FVector4 BoxMax( BoundingVolumes.Max[0][BoxIndex], BoundingVolumes.Max[1][BoxIndex], BoundingVolumes.Max[2][BoxIndex], 0 );
666     Объявляет — FVector4 Slab1 = (BoxMin - Check.LocalStart) * Check.LocalOneOverDir;
667     Объявляет — FVector4 Slab2 = (BoxMax - Check.LocalStart) * Check.LocalOneOverDir;
670     Объявляет — FVector4 SlabMin = FVector4( FMath::Min(Slab1.X, Slab2.X), FMath::Min(Slab1.Y, Slab2.Y), FMath::Min(Slab1.Z, Slab2.Z), FMath::Min(Slab1.W, Slab2.W) );
671     Объявляет — FVector4 SlabMax = FVector4( FMath::Max(Slab1.X, Slab2.X), FMath::Max(Slab1.Y, Slab2.Y), FMath::Max(Slab1.Z, Slab2.Z), FMath::Max(Slab1.W, Slab2.W) );
674     Объявляет — float MinTime = Max3( SlabMin.X, SlabMin.Y, SlabMin.Z );
675     Объявляет — float MaxTime = Min3( SlabMax.X, SlabMax.Y, SlabMax.Z );
678     Записывает в HitTime[BoxIndex] значение MinTime
679     Записывает в NodeHit[BoxIndex] значение (MaxTime >= 0 && MaxTime >= MinTime && MinTime < Check.Result->Time) ? 0xFFFFFFFF : 0
681   Ветка препроцессора — #else
683     Объявляет — const VectorRegister OriginX = VectorSetFloat1( Check.LocalStart.X );
684     Объявляет — const VectorRegister OriginY = VectorSetFloat1( Check.LocalStart.Y );
685     Объявляет — const VectorRegister OriginZ = VectorSetFloat1( Check.LocalStart.Z );
686     Объявляет — const VectorRegister InvDirX = VectorSetFloat1( Check.LocalOneOverDir.X );
687     Объявляет — const VectorRegister InvDirY = VectorSetFloat1( Check.LocalOneOverDir.Y );
688     Объявляет — const VectorRegister InvDirZ = VectorSetFloat1( Check.LocalOneOverDir.Z );
689     Объявляет — const VectorRegister CurrentHitTime = VectorSetFloat1( Check.Result->Time );
691     Объявляет — const VectorRegister BoxMinX = VectorLoadAligned( &BoundingVolumes.Min[0] );
692     Объявляет — const VectorRegister BoxMinY = VectorLoadAligned( &BoundingVolumes.Min[1] );
693     Объявляет — const VectorRegister BoxMinZ = VectorLoadAligned( &BoundingVolumes.Min[2] );
694     Объявляет — const VectorRegister BoxMaxX = VectorLoadAligned( &BoundingVolumes.Max[0] );
695     Объявляет — const VectorRegister BoxMaxY = VectorLoadAligned( &BoundingVolumes.Max[1] );
696     Объявляет — const VectorRegister BoxMaxZ = VectorLoadAligned( &BoundingVolumes.Max[2] );
699     Объявляет — const VectorRegister BoxMinSlabX = VectorMultiply( VectorSubtract( BoxMinX, OriginX ), InvDirX );
700     Объявляет — const VectorRegister BoxMinSlabY = VectorMultiply( VectorSubtract( BoxMinY, OriginY ), InvDirY );
701     Объявляет — const VectorRegister BoxMinSlabZ = VectorMultiply( VectorSubtract( BoxMinZ, OriginZ ), InvDirZ );
702     Объявляет — const VectorRegister BoxMaxSlabX = VectorMultiply( VectorSubtract( BoxMaxX, OriginX ), InvDirX );
703     Объявляет — const VectorRegister BoxMaxSlabY = VectorMultiply( VectorSubtract( BoxMaxY, OriginY ), InvDirY );
704     Объявляет — const VectorRegister BoxMaxSlabZ = VectorMultiply( VectorSubtract( BoxMaxZ, OriginZ ), InvDirZ );
707     Объявляет — const VectorRegister SlabMinX = VectorMin( BoxMinSlabX, BoxMaxSlabX );
708     Объявляет — const VectorRegister SlabMinY = VectorMin( BoxMinSlabY, BoxMaxSlabY );
709     Объявляет — const VectorRegister SlabMinZ = VectorMin( BoxMinSlabZ, BoxMaxSlabZ );
710     Объявляет — const VectorRegister SlabMaxX = VectorMax( BoxMinSlabX, BoxMaxSlabX );
711     Объявляет — const VectorRegister SlabMaxY = VectorMax( BoxMinSlabY, BoxMaxSlabY );
712     Объявляет — const VectorRegister SlabMaxZ = VectorMax( BoxMinSlabZ, BoxMaxSlabZ );
715     Объявляет — const VectorRegister SlabMinXY = VectorMax( SlabMinX , SlabMinY );
716     Объявляет — const VectorRegister MinTime = VectorMax( SlabMinXY, SlabMinZ );
717     Объявляет — const VectorRegister SlabMaxXY = VectorMin( SlabMaxX , SlabMaxY );
718     Объявляет — const VectorRegister MaxTime = VectorMin( SlabMaxXY, SlabMaxZ );
721     Вызывает VectorStoreAligned( MinTime, &HitTime )
722     Объявляет — const VectorRegister OutNodeHit = VectorBitwiseAnd( VectorCompareGE( MaxTime, VectorZero() ), VectorCompareGE( MaxTime, MinTime ) );
723     Объявляет — const VectorRegister CloserNodeHit = VectorBitwiseAnd( OutNodeHit, VectorCompareGT( CurrentHitTime, MinTime ) );
724     Вызывает VectorStoreAligned( CloserNodeHit, (float*) NodeHit )
```

<a id="sym-1401273"></a>

## TkDOPNode::LineCheck

Source/Runtime/Experimental/Chaos/Private/kDOP.h, строка 735 · function

```
bool TkDOPNode::LineCheck(TkDOPLineCollisionCheck<COLL_DATA_PROVIDER,KDOP_IDX_TYPE> & Check,TTraversalHistory<KDOP_IDX_TYPE> History) const
```

AST с фрагментами · строки 735–806

```
737 Объявляет — bool bHit = 0;
741 Если (bIsLeaf == 0)
744   Объявляет — FVector4 NodeHitTime;
745   Вызывает MS_ALIGN(16)
745   Объявляет — int32 NodeHit[4]
745   Вызывает GCC_ALIGN(16)
746   Вызывает LineCheckBounds( Check, NodeHitTime, NodeHit )
749   Если ( NodeHit[0] )
752     Если ( NodeHit[1] )
755       Если ( NodeHitTime.X < NodeHitTime.Y )
757         Записывает в bHit значение Check.Nodes[n.LeftNode].LineCheckPreCalculated(Check,NodeHitTime,History.AddNode(n.LeftNode),NodeHit)
759         Если ( NodeHitTime.Y < Check.Result->Time // No need to check if we have a hit and don't care about closest && (!bHit || Check.bFindClosestIntersection))
763           Обновляет bHit операцией |= с Check.Nodes[n.RightNode].LineCheck(Check,History.AddNode(n.RightNode))
767       Иначе
769         Записывает в bHit значение Check.Nodes[n.RightNode].LineCheck(Check,History.AddNode(n.RightNode))
771         Если ( NodeHitTime.X < Check.Result->Time // No need to check if we have a hit and don't care about closest && (!bHit || Check.bFindClosestIntersection))
775           Обновляет bHit операцией |= с Check.Nodes[n.LeftNode].LineCheckPreCalculated(Check,NodeHitTime,History.AddNode(n.LeftNode),NodeHit)
780     Иначе
782       Записывает в bHit значение Check.Nodes[n.LeftNode].LineCheckPreCalculated(Check,NodeHitTime,History.AddNode(n.LeftNode),NodeHit)
786   Иначе
789     Если ( NodeHit[1] )
791       Записывает в bHit значение Check.Nodes[n.RightNode].LineCheck(Check,History.AddNode(n.RightNode))
794     Иначе
796       Возвращает false
800 Иначе
803   Записывает в bHit значение LineCheckTriangles(Check,History)
805 Возвращает bHit
```

<a id="sym-1401274"></a>

## TkDOPNode::LineCheckPreCalculated

Source/Runtime/Experimental/Chaos/Private/kDOP.h, строка 815 · function

```
bool TkDOPNode::LineCheckPreCalculated(TkDOPLineCollisionCheck<COLL_DATA_PROVIDER,KDOP_IDX_TYPE> & Check,const FVector4 & NodeHitTime,TTraversalHistory<KDOP_IDX_TYPE> History,int32 * NodeHit) const
```

AST · строки 815–881

```
817 Объявляет — bool bHit = 0;
821 Если (bIsLeaf == 0)
824   Если ( NodeHit[2] )
827     Если ( NodeHit[3] )
830       Если ( NodeHitTime.Z < NodeHitTime.W )
832         Записывает в bHit значение Check.Nodes[n.LeftNode].LineCheck(Check,History.AddNode(n.LeftNode))
834         Если ( NodeHitTime.W < Check.Result->Time // No need to check if we have a hit and don't care about closest && (!bHit || Check.bFindClosestIntersection))
838           Обновляет bHit операцией |= с Check.Nodes[n.RightNode].LineCheck(Check,History.AddNode(n.RightNode))
842       Иначе
844         Записывает в bHit значение Check.Nodes[n.RightNode].LineCheck(Check,History.AddNode(n.RightNode))
846         Если ( NodeHitTime.Z < Check.Result->Time // No need to check if we have a hit and don't care about closest && (!bHit || Check.bFindClosestIntersection))
850           Обновляет bHit операцией |= с Check.Nodes[n.LeftNode].LineCheck(Check,History.AddNode(n.LeftNode))
855     Иначе
857       Записывает в bHit значение Check.Nodes[n.LeftNode].LineCheck(Check,History.AddNode(n.LeftNode))
861   Иначе
864     Если ( NodeHit[3] )
866       Записывает в bHit значение Check.Nodes[n.RightNode].LineCheck(Check,History.AddNode(n.RightNode))
869     Иначе
871       Возвращает false
875 Иначе
878   Записывает в bHit значение LineCheckTriangles(Check,History)
880 Возвращает bHit
```

<a id="sym-1401275"></a>

## TkDOPNode::LineCheckTriangles

Source/Runtime/Experimental/Chaos/Private/kDOP.h, строка 889 · function

```
bool TkDOPNode::LineCheckTriangles(TkDOPLineCollisionCheck<COLL_DATA_PROVIDER,KDOP_IDX_TYPE> & Check,const TTraversalHistory<KDOP_IDX_TYPE> & History) const
```

AST · строки 889–914

```
892 Объявляет — bool bHit = false;
893 Цикл — for ( KDOP_IDX_TYPE SOAIndex = t.StartIndex; SOAIndex < (t.StartIndex + t.NumTriangles); SOAIndex++ )
895   Объявляет — const FTriangleSOA& TriangleSOA = Check.SOATriangles[SOAIndex];
896   Объявляет — int32 SubIndex = appLineCheckTriangleSOA( Check.StartSOA, Check.EndSOA, Check.DirSOA, TriangleSOA, Check.Result->Time );
897   Если ( SubIndex >= 0 )
899     Записывает в bHit значение true
900     Записывает в Check.LocalHitNormal.X значение (decltype(FVector4::X))VectorGetComponentDynamic(TriangleSOA.Normals.X, SubIndex)
901     Записывает в Check.LocalHitNormal.Y значение (decltype(FVector4::Y))VectorGetComponentDynamic(TriangleSOA.Normals.Y, SubIndex)
902     Записывает в Check.LocalHitNormal.Z значение (decltype(FVector4::X))VectorGetComponentDynamic(TriangleSOA.Normals.Z, SubIndex)
903     Записывает в Check.Result->Item значение TriangleSOA.Payload[SubIndex]
904     Записывает в Check.HitNodeIndex значение History.GetOldestNode()
907     Если ( !Check.bFindClosestIntersection )
909       Выходит из ближайшего цикла или switch — break;
913 Возвращает bHit
```

<a id="sym-1401276"></a>

## TkDOPTree::Build

Source/Runtime/Experimental/Chaos/Private/kDOP.h, строка 942 · function

```
void TkDOPTree::Build(TArray<FkDOPBuildCollisionTriangle<KDOP_IDX_TYPE>> & BuildTriangles)
```

AST · строки 942–963

```
944 Объявляет — float kDOPBuildTime = 0;
950 Вызывает Nodes.Empty(BuildTriangles.Num())
951 Вызывает SOATriangles.Empty(BuildTriangles.Num())
954 Вызывает Nodes.AddZeroed()
957 Вызывает Nodes[0].SplitTriangleList(0,BuildTriangles.Num(),BuildTriangles,SOATriangles,Nodes)
960 Вызывает Nodes.Shrink()
961 Вызывает SOATriangles.Shrink()
```

<a id="sym-1401277"></a>

## TkDOPTree::LineCheck

Source/Runtime/Experimental/Chaos/Private/kDOP.h, строка 971 · function

```
bool TkDOPTree::LineCheck(TkDOPLineCollisionCheck<COLL_DATA_PROVIDER,KDOP_IDX_TYPE> & Check) const
```

AST · строки 971–977

```
974 Объявляет — TTraversalHistory<KDOP_IDX_TYPE> History;
975 Объявляет — bool bHit = Nodes[0].LineCheck(Check, History.AddNode(0));
976 Возвращает bHit
```

<a id="sym-1401278"></a>

## TkDOPCollisionCheck::TkDOPCollisionCheck

Source/Runtime/Experimental/Chaos/Private/kDOP.h, строка 1016 · function

```
TkDOPCollisionCheck::TkDOPCollisionCheck(const DataProviderType & InCollDataProvider)
```

AST · строки 1016–1022

```
1016 Инициализирует — : CollDataProvider(InCollDataProvider), kDOPTree(CollDataProvider.GetkDOPTree()), Nodes(kDOPTree.Nodes), SOATriangles(kDOPTree.SOATriangles)
1021 Пустое тело функции.
```

<a id="sym-1401279"></a>

## TkDOPLineCollisionCheck::TkDOPLineCollisionCheck

Source/Runtime/Experimental/Chaos/Private/kDOP.h, строка 1075 · function

```
TkDOPLineCollisionCheck::TkDOPLineCollisionCheck(const FVector4 & InStart,const FVector4 & InEnd,bool bInbFindClosestIntersection,const COLL_DATA_PROVIDER & InCollDataProvider,FkHitResult * InResult)
```

AST · строки 1075–1108

```
1079 Инициализирует — : TkDOPCollisionCheck<COLL_DATA_PROVIDER,KDOP_IDX_TYPE>(InCollDataProvider), Result(InResult), Start(InStart), End(InEnd), bFindClosestIntersection(bInbFindClosestIntersection), HitNodeIndex(0xFFFFFFFF)
1087 Объявляет — const FMatrix& WorldToLocal = TkDOPCollisionCheck<COLL_DATA_PROVIDER,KDOP_IDX_TYPE>::CollDataProvider.GetWorldToLocal();
1089 Записывает в LocalStart значение WorldToLocal.TransformPosition(Start)
1090 Записывает в LocalEnd значение WorldToLocal.TransformPosition(End)
1092 Записывает в LocalDir значение LocalEnd - LocalStart
1094 Записывает в LocalOneOverDir.X значение LocalDir.X ? 1.f / LocalDir.X : MAX_FLT
1095 Записывает в LocalOneOverDir.Y значение LocalDir.Y ? 1.f / LocalDir.Y : MAX_FLT
1096 Записывает в LocalOneOverDir.Z значение LocalDir.Z ? 1.f / LocalDir.Z : MAX_FLT
1099 Записывает в StartSOA.X значение VectorLoadFloat1( &LocalStart.X )
1100 Записывает в StartSOA.Y значение VectorLoadFloat1( &LocalStart.Y )
1101 Записывает в StartSOA.Z значение VectorLoadFloat1( &LocalStart.Z )
1102 Записывает в EndSOA.X значение VectorLoadFloat1( &LocalEnd.X )
1103 Записывает в EndSOA.Y значение VectorLoadFloat1( &LocalEnd.Y )
1104 Записывает в EndSOA.Z значение VectorLoadFloat1( &LocalEnd.Z )
1105 Записывает в DirSOA.X значение VectorLoadFloat1( &LocalDir.X )
1106 Записывает в DirSOA.Y значение VectorLoadFloat1( &LocalDir.Y )
1107 Записывает в DirSOA.Z значение VectorLoadFloat1( &LocalDir.Z )
```

<a id="sym-1401280"></a>

## TkDOPLineCollisionCheck::GetHitNormal

Source/Runtime/Experimental/Chaos/Private/kDOP.h, строка 1114 · function

```
FVector4 TkDOPLineCollisionCheck::GetHitNormal(void)
```

AST · строки 1114–1124

```
1117 Объявляет — FVector4 Normal = TkDOPCollisionCheck<COLL_DATA_PROVIDER,KDOP_IDX_TYPE>::CollDataProvider.GetLocalToWorldTransposeAdjoint().TransformVector(LocalHitNormal).GetSafeNormal();
1119 Если (TkDOPCollisionCheck<COLL_DATA_PROVIDER,KDOP_IDX_TYPE>::CollDataProvider.GetDeterminant() < 0.f)
1121   Записывает в Normal значение -Normal
1123 Возвращает Normal
```

<a id="sym-1401281"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Experimental/Chaos/Public/BoneHierarchy.h, строка 6 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(USkeletalMeshSimulationComponentLogging,NoLogging,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1401282"></a>

## FBoneHierarchy::FBoneHierarchy

Source/Runtime/Experimental/Chaos/Public/BoneHierarchy.h, строка 20 · function

```
FBoneHierarchy::FBoneHierarchy()
```

AST · строки 20–22

```
21 Инициализирует — : ActorLocalToWorldDirty(false)
22 Пустое тело функции.
```

<a id="sym-1401283"></a>

## FBoneHierarchy::FBoneHierarchy

Source/Runtime/Experimental/Chaos/Public/BoneHierarchy.h, строка 23 · prototype

```
FBoneHierarchy::FBoneHierarchy(const FBoneHierarchy &)
```

Явное объявление · строки 23–23

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1401284"></a>

## FBoneHierarchy::FBoneHierarchy

Source/Runtime/Experimental/Chaos/Public/BoneHierarchy.h, строка 24 · function

```
FBoneHierarchy::FBoneHierarchy(FBoneHierarchy && Other)
```

AST · строки 24–24

```
24 Записывает в *this значение MoveTemp(Other)
```

<a id="sym-1401285"></a>

## FBoneHierarchy::operator =

Source/Runtime/Experimental/Chaos/Public/BoneHierarchy.h, строка 26 · prototype

```
FBoneHierarchy & FBoneHierarchy::operator =(const FBoneHierarchy &)
```

Явное объявление · строки 26–26

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1401286"></a>

## FBoneHierarchy::operator =

Source/Runtime/Experimental/Chaos/Public/BoneHierarchy.h, строка 27 · function

```
FBoneHierarchy & FBoneHierarchy::operator =(FBoneHierarchy && Other)
```

Границы Ctags · строки 27–54

```
29 Записывает в ImplicitGroups значение MoveTemp(Other.ImplicitGroups)
30 Записывает в BoneIndices значение MoveTemp(Other.BoneIndices)
31 Записывает в SocketIndices значение MoveTemp(Other.SocketIndices)
33 Записывает в BoneToShapeGroup значение MoveTemp(Other.BoneToShapeGroup)
34 Записывает в Roots значение MoveTemp(Other.Roots)
36 Записывает в BoneToTransformIndex значение MoveTemp(Other.BoneToTransformIndex)
37 Записывает в TransformToBoneIndex значение MoveTemp(Other.TransformToBoneIndex)
39 Записывает в LocalSpaceTransforms значение MoveTemp(Other.LocalSpaceTransforms)
40 Записывает в WorldSpaceTransforms значение MoveTemp(Other.WorldSpaceTransforms)
41 Записывает в PrevWorldSpaceTransforms значение MoveTemp(Other.PrevWorldSpaceTransforms)
43 Записывает в AnimDirty значение MoveTemp(Other.AnimDirty)
45 Записывает в ParentIndices значение MoveTemp(Other.ParentIndices)
46 Записывает в ChildIndices значение MoveTemp(Other.ChildIndices)
48 Записывает в ActorLocalToWorld значение MoveTemp(Other.ActorLocalToWorld)
49 Записывает в ActorLocalToWorldDirty значение MoveTemp(Other.ActorLocalToWorldDirty)
51 Записывает в TempTargetIndices значение MoveTemp(Other.TempTargetIndices)
53 Возвращает *this
```

<a id="sym-1401287"></a>

## FBoneHierarchy::InitPreAdd

Source/Runtime/Experimental/Chaos/Public/BoneHierarchy.h, строка 63 · function

```
void FBoneHierarchy::InitPreAdd(const int32 NumBones)
```

AST · строки 63–71

```
65 Вызывает ImplicitGroups.Reset()
66 Вызывает ImplicitGroups.Reserve(NumBones)
67 Вызывает BoneIndices.Reset()
68 Вызывает BoneIndices.Reserve(NumBones)
69 Вызывает BoneToShapeGroup.Reset()
70 Вызывает BoneToShapeGroup.Reserve(NumBones)
```

<a id="sym-1401288"></a>

## FBoneHierarchy::Add

Source/Runtime/Experimental/Chaos/Public/BoneHierarchy.h, строка 76 · function

```
void FBoneHierarchy::Add(TUniquePtr<FAnalyticImplicitGroup> && AnalyticShapeGroupIn)
```

AST · строки 76–89

```
79 Вызывает check(AnalyticShapeGroupIn->IsValid())
81 Объявляет — const int32 Index = ImplicitGroups.Add(MoveTemp(AnalyticShapeGroupIn));
82 Объявляет — const TUniquePtr<FAnalyticImplicitGroup> &AnalyticShapeGroup = ImplicitGroups[Index];
84 Вызывает check(BoneIndices.Find(AnalyticShapeGroup->GetBoneIndex()) == INDEX_NONE)
85 Вызывает BoneIndices.Add(AnalyticShapeGroup->GetBoneIndex())
86 Вызывает check(BoneToShapeGroup.Contains(AnalyticShapeGroup->GetBoneIndex()) == false)
87 Вызывает BoneToShapeGroup.Add(AnalyticShapeGroup->GetBoneIndex(), AnalyticShapeGroup.Get())
88 Вызывает check(BoneToShapeGroup.Num() == BoneIndices.Num())
```

<a id="sym-1401289"></a>

## FBoneHierarchy::InitPostAdd

Source/Runtime/Experimental/Chaos/Public/BoneHierarchy.h, строка 95 · function

```
void FBoneHierarchy::InitPostAdd()
```

Передаёт управление InitHierarchy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 95–98

```
97 Вызывает InitHierarchy()
```

<a id="sym-1401290"></a>

## FBoneHierarchy::HasBoneIndex

Source/Runtime/Experimental/Chaos/Public/BoneHierarchy.h, строка 100 · function

```
bool FBoneHierarchy::HasBoneIndex(const uint32 BoneIndex) const
```

Возвращает результат BoneToShapeGroup.Contains с аргументами BoneIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–103

```
102 Возвращает BoneToShapeGroup.Contains(BoneIndex)
```

<a id="sym-1401291"></a>

## FBoneHierarchy::GetBoneIndices

Source/Runtime/Experimental/Chaos/Public/BoneHierarchy.h, строка 105 · function

```
const TArray<int32> & FBoneHierarchy::GetBoneIndices() const
```

Границы Ctags · строки 105–108

```
107 Возвращает BoneIndices
```

<a id="sym-1401292"></a>

## FBoneHierarchy::SetSocketIndexForBone

Source/Runtime/Experimental/Chaos/Public/BoneHierarchy.h, строка 110 · function

```
void FBoneHierarchy::SetSocketIndexForBone(const uint32 BoneIndex,const int32 SocketIndex)
```

AST · строки 110–113

```
112 Записывает в SocketIndices[BoneToTransformIndex[BoneIndex]] значение SocketIndex
```

<a id="sym-1401293"></a>

## FBoneHierarchy::GetSocketIndexForBone

Source/Runtime/Experimental/Chaos/Public/BoneHierarchy.h, строка 115 · function

```
int32 FBoneHierarchy::GetSocketIndexForBone(const uint32 BoneIndex) const
```

AST · строки 115–118

```
117 Возвращает SocketIndices[BoneToTransformIndex[BoneIndex]]
```

<a id="sym-1401294"></a>

## FBoneHierarchy::GetAnalyticShapeGroups

Source/Runtime/Experimental/Chaos/Public/BoneHierarchy.h, строка 120 · function

```
const TArray<TUniquePtr<FAnalyticImplicitGroup>> & FBoneHierarchy::GetAnalyticShapeGroups() const
```

Границы Ctags · строки 120–123

```
122 Возвращает ImplicitGroups
```

<a id="sym-1401295"></a>

## FBoneHierarchy::GetAnalyticShapeGroups

Source/Runtime/Experimental/Chaos/Public/BoneHierarchy.h, строка 125 · function

```
TArray<TUniquePtr<FAnalyticImplicitGroup>> & FBoneHierarchy::GetAnalyticShapeGroups()
```

Границы Ctags · строки 125–128

```
127 Возвращает ImplicitGroups
```

<a id="sym-1401296"></a>

## FBoneHierarchy::GetAnalyticShapeGroup

Source/Runtime/Experimental/Chaos/Public/BoneHierarchy.h, строка 130 · function

```
FAnalyticImplicitGroup * FBoneHierarchy::GetAnalyticShapeGroup(const int32 BoneIndex)
```

Возвращает результат индексирования BoneToShapeGroup значением BoneIndex. Проверка допустимости индекса внутри оператора [] зависит от типа BoneToShapeGroup.

AST · строки 130–133

```
132 Возвращает BoneToShapeGroup[BoneIndex]
```

<a id="sym-1401297"></a>

## FBoneHierarchy::GetAnalyticShapeGroup

Source/Runtime/Experimental/Chaos/Public/BoneHierarchy.h, строка 135 · function

```
const FAnalyticImplicitGroup * FBoneHierarchy::GetAnalyticShapeGroup(const int32 BoneIndex) const
```

Возвращает результат индексирования BoneToShapeGroup значением BoneIndex. Проверка допустимости индекса внутри оператора [] зависит от типа BoneToShapeGroup.

AST · строки 135–138

```
137 Возвращает BoneToShapeGroup[BoneIndex]
```

<a id="sym-1401298"></a>

## FBoneHierarchy::PrepareForUpdate

Source/Runtime/Experimental/Chaos/Public/BoneHierarchy.h, строка 145 · function

```
void FBoneHierarchy::PrepareForUpdate()
```

AST · строки 145–151

```
147 Цикл — for (int32 Index = 0; Index < WorldSpaceTransforms.Num(); Index++)
149   Записывает в PrevWorldSpaceTransforms[Index] значение WorldSpaceTransforms[Index]
```

<a id="sym-1401299"></a>

## FBoneHierarchy::SetAnimLocalSpaceTransform

Source/Runtime/Experimental/Chaos/Public/BoneHierarchy.h, строка 159 · function

```
void FBoneHierarchy::SetAnimLocalSpaceTransform(const int32 BoneIndex,const FTransform & BoneXf)
```

AST · строки 159–174

```
161 Вызывает check(BoneToTransformIndex.Contains(BoneIndex))
162 Объявляет — const int32 TransformIndex = BoneToTransformIndex[BoneIndex];
163 Объявляет — FTransform& TargetXf = LocalSpaceTransforms[TransformIndex];
166 Если (!TargetXf.GetTranslation().Equals(BoneXf.GetTranslation(), 1.0e-8f) || !TargetXf.GetRotation().Equals(BoneXf.GetRotation(), 1.0e-8f) || !TargetXf.GetScale3D().Equals(BoneXf.GetScale3D(), 1.0e-8f))
170   Записывает в TargetXf значение BoneXf
171   Вызывает SetAnimLocalDirty(TransformIndex)
172   Вызывает check(GetAnimLocalDirty(TransformIndex) == true)
```

<a id="sym-1401300"></a>

## FBoneHierarchy::SetActorWorldSpaceTransform

Source/Runtime/Experimental/Chaos/Public/BoneHierarchy.h, строка 180 · function

```
void FBoneHierarchy::SetActorWorldSpaceTransform(const FTransform & InActorLocalToWorld)
```

AST · строки 180–189

```
184 Обновляет ActorLocalToWorldDirty операцией |= с !ActorLocalToWorld.GetTranslation().Equals(InActorLocalToWorld.GetTranslation(), 1.0e-8f) || !ActorLocalToWorld.GetRotation().Equals(InActorLocalToWorld.GetRotation(), 1.0e-8f) || !ActorLocalToWorld.GetScale3D().Equals(InActorLocalToWorld.GetScale3D(), 1.0e-8f)
188 Записывает в ActorLocalToWorld значение InActorLocalToWorld
```

<a id="sym-1401301"></a>

## FBoneHierarchy::PrepareAnimWorldSpaceTransforms

Source/Runtime/Experimental/Chaos/Public/BoneHierarchy.h, строка 199 · function

```
bool FBoneHierarchy::PrepareAnimWorldSpaceTransforms()
```

AST · строки 199–206

```
201 Вызывает PropagateAnimDirtyFlags()
202 Вызывает GetDirtyAnimIndices(TempTargetIndices)
203 Объявляет — bool DidSomething = UpdateAnimWorldSpaceTransforms(TempTargetIndices);
204 Вызывает check(ActorLocalToWorldDirty == false)
205 Возвращает DidSomething
```

<a id="sym-1401302"></a>

## FBoneHierarchy::GetAnimWorldSpaceTransformsForBone

Source/Runtime/Experimental/Chaos/Public/BoneHierarchy.h, строка 215 · function

```
const FTransform * FBoneHierarchy::GetAnimWorldSpaceTransformsForBone(const int32 BoneIndex) const
```

AST · строки 215–222

```
218 Вызывает check(BoneToTransformIndex.Contains(BoneIndex))
220 Вызывает check(ActorLocalToWorldDirty == false)
221 Возвращает &WorldSpaceTransforms[BoneToTransformIndex[BoneIndex]]
```

<a id="sym-1401303"></a>

## FBoneHierarchy::GetPrevAnimWorldSpaceTransformForBone

Source/Runtime/Experimental/Chaos/Public/BoneHierarchy.h, строка 224 · function

```
const FTransform * FBoneHierarchy::GetPrevAnimWorldSpaceTransformForBone(const int32 BoneIndex) const
```

AST · строки 224–228

```
226 Объявляет — const int32 TransformIndex = BoneToTransformIndex[BoneIndex];
227 Возвращает PrevWorldSpaceTransforms.IsValidIndex(TransformIndex) ? &PrevWorldSpaceTransforms[TransformIndex] : nullptr
```

<a id="sym-1401304"></a>

## FBoneHierarchy::GetTransformIndex

Source/Runtime/Experimental/Chaos/Public/BoneHierarchy.h, строка 230 · function

```
int32 FBoneHierarchy::GetTransformIndex(const int32 BoneIndex) const
```

Возвращает результат индексирования BoneToTransformIndex значением BoneIndex. Проверка допустимости индекса внутри оператора [] зависит от типа BoneToTransformIndex.

AST · строки 230–233

```
232 Возвращает BoneToTransformIndex[BoneIndex]
```

<a id="sym-1401305"></a>

## FBoneHierarchy::InitHierarchy

Source/Runtime/Experimental/Chaos/Public/BoneHierarchy.h, строка 250 · function

```
void FBoneHierarchy::InitHierarchy()
```

AST · строки 250–368

```
253 Вызывает BoneIndices.Sort( [this](const int32 BoneIndexL, const int32 BoneIndexR) { const FAnalyticImplicitGroup* GroupL = GetAnalyticShapeGroup(BoneIndexL); const FAnalyticImplicitGroup* GroupR = GetAnalyticShapeGroup(BoneIndexR); const bool bHasBodyL = GroupL->NumStructures() > 0; const bool bHasBodyR = GroupR->NumStructures() > 0; if (bHasBodyL && !bHasBodyR) { return true; } else if (!bHasBodyL && bHasBodyR) { return false; } return BoneIndexL < BoneIndexR; })
273 Перебор — for (TUniquePtr<FAnalyticImplicitGroup> &Group : ImplicitGroups)
276   Вызывает Group->ClearHierarchy()
278 Вызывает Roots.Reset()
279 Объявляет — int32 NumTransforms = 0;
280 Перебор — for (TUniquePtr<FAnalyticImplicitGroup> &Group : ImplicitGroups)
282   Объявляет — const int32 ParentBoneIndex = Group->GetParentBoneIndex();
283   Если (ParentBoneIndex == INDEX_NONE)
285     Вызывает Roots.Add(Group.Get())
287   Иначе
289     Вызывает check(BoneToShapeGroup.Contains(ParentBoneIndex))
290     Объявляет — FAnalyticImplicitGroup *Parent = BoneToShapeGroup[ParentBoneIndex];
291     Вызывает check(Parent != nullptr)
292     Вызывает Parent->AddChild(Group.Get())
293     Вызывает Group->SetParent(Parent)
294     Вызывает check(Group->GetParent() == Parent)
298   Операция — NumTransforms++
300 Вызывает check(Roots.Num() != 0)
301 Вызывает check(NumTransforms == ImplicitGroups.Num())
302 Вызывает UE_LOGF(USkeletalMeshSimulationComponentLogging, Log, "USkeletalMeshPhysicsProxy::InitHierarchy() - this: %p - " "Implicit groups: %d, num transforms: %d, num roots: %d", this, ImplicitGroups.Num(), NumTransforms, Roots.Num())
311 Вызывает LocalSpaceTransforms.Init(FTransform::Identity, NumTransforms)
312 Вызывает WorldSpaceTransforms.Init(FTransform::Identity, NumTransforms)
313 Вызывает PrevWorldSpaceTransforms.Init(FTransform::Identity, NumTransforms)
314 Вызывает AnimDirty.Init(0, NumTransforms)
316 Вызывает SocketIndices.Init(INDEX_NONE, NumTransforms)
317 Вызывает ParentIndices.Init(INDEX_NONE, NumTransforms)
318 Вызывает ChildIndices.Reset()
319 Вызывает ChildIndices.AddDefaulted(NumTransforms)
323 Объявляет — TArray<const TArray<FAnalyticImplicitGroup*>*> TraversalGroups;
324 Вызывает TraversalGroups.Reserve(ImplicitGroups.Num())
325 Вызывает TraversalGroups.Add(&Roots)
326 Объявляет — int32 TransformIndex = 0;
327 Цикл — for (int32 i = 0; i < TraversalGroups.Num(); i++)
329   Объявляет — const TArray<FAnalyticImplicitGroup*> *Groups = TraversalGroups[i];
330   Перебор — for (FAnalyticImplicitGroup* Group : *Groups)
332     Объявляет — const int32 BoneIndex = Group->GetBoneIndex();
333     Вызывает BoneToTransformIndex.Add(BoneIndex, TransformIndex)
334     Вызывает TransformToBoneIndex.Add(TransformIndex, BoneIndex)
337     Если (const FAnalyticImplicitGroup* ParentGroup = Group->GetParent())
339       Объявляет — const int32 ParentBoneIndex = ParentGroup->GetBoneIndex();
340       Вызывает check(ParentBoneIndex != INDEX_NONE)
341       Вызывает check(BoneToTransformIndex.Contains(ParentBoneIndex))
342       Объявляет — const int32 ParentTransformIndex = BoneToTransformIndex[ParentBoneIndex];
343       Вызывает ChildIndices[ParentTransformIndex].Add(TransformIndex)
344       Записывает в ParentIndices[TransformIndex] значение ParentTransformIndex
346     Иначе
348       Вызывает check(Group->GetParentBoneIndex() == INDEX_NONE)
349       Вызывает check(Roots.Find(Group) != INDEX_NONE)
352     Объявляет — const TArray<FAnalyticImplicitGroup*>& Children = Group->GetChildren();
353     Вызывает ChildIndices[TransformIndex].Reserve(/*Group->NumStructures() + */Children.Num())
354     Операция — TransformIndex++
360     Если (Children.Num())
363       Вызывает TraversalGroups.Add(&Children)
```

<a id="sym-1401306"></a>

## FBoneHierarchy::InitHierarchy::__anon01d149b90102

Source/Runtime/Experimental/Chaos/Public/BoneHierarchy.h, строка 255 · function

```
FBoneHierarchy::InitHierarchy::__anon01d149b90102(const int32 BoneIndexL, const int32 BoneIndexR)
```

Лямбда AST · строки 255–271

```
254 Захват лямбды — [this]
256 Объявляет — const FAnalyticImplicitGroup* GroupL = GetAnalyticShapeGroup(BoneIndexL);
257 Объявляет — const FAnalyticImplicitGroup* GroupR = GetAnalyticShapeGroup(BoneIndexR);
258 Объявляет — const bool bHasBodyL = GroupL->NumStructures() > 0;
259 Объявляет — const bool bHasBodyR = GroupR->NumStructures() > 0;
261 Если (bHasBodyL && !bHasBodyR)
263   Возвращает true
265 Иначе
265   Если (!bHasBodyL && bHasBodyR)
267     Возвращает false
270 Возвращает BoneIndexL < BoneIndexR
```

<a id="sym-1401307"></a>

## FBoneHierarchy::UpdateAnimWorldSpaceTransforms

Source/Runtime/Experimental/Chaos/Public/BoneHierarchy.h, строка 374 · function

```
bool FBoneHierarchy::UpdateAnimWorldSpaceTransforms(const TArray<int32> & TargetIndices)
```

AST · строки 374–417

```
390 Перебор — for(const int32 TransformIndex : TargetIndices)
392   Вызывает check(GetAnimLocalDirty(TransformIndex) == true)
394   Объявляет — const int32 ParentTransformIndex = ParentIndices[TransformIndex];
395   Объявляет — const FTransform& ChildXf = LocalSpaceTransforms[TransformIndex];
396   Объявляет — FTransform& WorldParentToChildXf = WorldSpaceTransforms[TransformIndex];
397   Если (ParentTransformIndex == INDEX_NONE)
401     Записывает в WorldParentToChildXf значение ChildXf * ActorLocalToWorld
403   Иначе
407     Вызывает check(GetAnimLocalDirty(ParentTransformIndex) == false)
408     Объявляет — const FTransform& ParentXf = WorldSpaceTransforms[ParentTransformIndex];
409     Записывает в WorldParentToChildXf значение ChildXf * ParentXf
412   Вызывает SetAnimLocalClean(TransformIndex)
413   Вызывает check(GetAnimLocalDirty(TransformIndex) == false)
415 Записывает в ActorLocalToWorldDirty значение false
416 Возвращает (TargetIndices.Num() > 0)
```

<a id="sym-1401308"></a>

## FBoneHierarchy::PropagateAnimDirtyFlags

Source/Runtime/Experimental/Chaos/Public/BoneHierarchy.h, строка 422 · function

```
void FBoneHierarchy::PropagateAnimDirtyFlags()
```

AST · строки 422–438

```
424 Если (ActorLocalToWorldDirty)
426   Цикл — for (int32 TransformIndex = 0; TransformIndex < AnimDirty.Num(); TransformIndex++)
427     Вызывает SetAnimLocalDirty(TransformIndex)
429 Иначе
431   Цикл — for (int32 TransformIndex = 0; TransformIndex < ChildIndices.Num(); TransformIndex++)
432     Если (GetAnimLocalDirty(TransformIndex))
434       Перебор — for (const int32 ChildTransformIndex : ChildIndices[TransformIndex])
435         Вызывает SetAnimLocalDirty(ChildTransformIndex)
```

<a id="sym-1401309"></a>

## FBoneHierarchy::GetDirtyIndices

Source/Runtime/Experimental/Chaos/Public/BoneHierarchy.h, строка 443 · function

```
void FBoneHierarchy::GetDirtyIndices(TArray<int32> & TargetIndices,const uint8 Mask) const
```

AST · строки 443–452

```
446 Вызывает TargetIndices.Reset()
447 Цикл — for (int i = 0; i < AnimDirty.Num(); i++)
449   Если (AnimDirty[i] & Mask)
450     Вызывает TargetIndices.Add(i)
```

<a id="sym-1401310"></a>

## FBoneHierarchy::GetDirtyAnimIndices

Source/Runtime/Experimental/Chaos/Public/BoneHierarchy.h, строка 458 · function

```
void FBoneHierarchy::GetDirtyAnimIndices(TArray<int32> & TargetIndices)
```

Передаёт управление GetDirtyIndices с аргументами TargetIndices, 0b0001. Сам вызов записан как отдельная инструкция.

AST · строки 458–459

```
459 Вызывает GetDirtyIndices(TargetIndices, 0b0001)
```

<a id="sym-1401311"></a>

## FBoneHierarchy::GetAnimLocalDirty

Source/Runtime/Experimental/Chaos/Public/BoneHierarchy.h, строка 461 · function

```
bool FBoneHierarchy::GetAnimLocalDirty(const int32 TransformIndex) const
```

AST · строки 461–462

```
462 Возвращает AnimDirty[TransformIndex] & 0b0001
```

<a id="sym-1401312"></a>

## FBoneHierarchy::SetAnimLocalDirty

Source/Runtime/Experimental/Chaos/Public/BoneHierarchy.h, строка 463 · function

```
void FBoneHierarchy::SetAnimLocalDirty(const int32 TransformIndex)
```

AST · строки 463–464

```
464 Обновляет AnimDirty[TransformIndex] операцией |= с 0b0001
```

<a id="sym-1401313"></a>

## FBoneHierarchy::SetAnimLocalClean

Source/Runtime/Experimental/Chaos/Public/BoneHierarchy.h, строка 465 · function

```
void FBoneHierarchy::SetAnimLocalClean(const int32 TransformIndex)
```

AST · строки 465–466

```
466 Обновляет AnimDirty[TransformIndex] операцией &= с 0b1110
```

<a id="sym-1401314"></a>

## CSV_DECLARE_CATEGORY_EXTERN

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 24 · prototype

```
CSV_DECLARE_CATEGORY_EXTERN(ChaosPhysicsTimers)
```

[Одноимённые определения макроса](macros.md#macro-198)

<a id="sym-1401315"></a>

## Chaos::AABBTreeStatistics::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 92 · function

```
void Chaos::AABBTreeStatistics::Reset()
```

AST · строки 92–98

```
94 Записывает в StatNumNonEmptyCellsInGrid значение 0
95 Записывает в StatNumElementsTooLargeForGrid значение 0
96 Записывает в StatNumDirtyElements значение 0
97 Записывает в StatNumGridOverflowElements значение 0
```

<a id="sym-1401316"></a>

## Chaos::AABBTreeStatistics::MergeStatistics

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 100 · function

```
AABBTreeStatistics & Chaos::AABBTreeStatistics::MergeStatistics(const AABBTreeStatistics & Rhs)
```

Границы Ctags · строки 100–107

```
102 Обновляет StatNumNonEmptyCellsInGrid операцией += с Rhs.StatNumNonEmptyCellsInGrid
103 Обновляет StatNumElementsTooLargeForGrid операцией += с Rhs.StatNumElementsTooLargeForGrid
104 Обновляет StatNumDirtyElements операцией += с Rhs.StatNumDirtyElements
105 Обновляет StatNumGridOverflowElements операцией += с Rhs.StatNumGridOverflowElements
106 Возвращает *this
```

<a id="sym-1401317"></a>

## Chaos::AABBTreeExpensiveStatistics::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 117 · function

```
void Chaos::AABBTreeExpensiveStatistics::Reset()
```

AST · строки 117–124

```
119 Записывает в StatMaxNumLeaves значение 0
120 Записывает в StatMaxDirtyElements значение 0
121 Записывает в StatMaxLeafSize значение 0
122 Записывает в StatMaxTreeDepth значение 0
123 Записывает в StatGlobalPayloadsSize значение 0
```

<a id="sym-1401318"></a>

## Chaos::AABBTreeExpensiveStatistics::MergeStatistics

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 126 · function

```
AABBTreeExpensiveStatistics & Chaos::AABBTreeExpensiveStatistics::MergeStatistics(const AABBTreeExpensiveStatistics & Rhs)
```

Границы Ctags · строки 126–134

```
128 Записывает в StatMaxNumLeaves значение FMath::Max(StatMaxNumLeaves, Rhs.StatMaxNumLeaves)
129 Записывает в StatMaxDirtyElements значение FMath::Max(StatMaxDirtyElements, Rhs.StatMaxDirtyElements)
130 Записывает в StatMaxLeafSize значение FMath::Max(StatMaxLeafSize, Rhs.StatMaxLeafSize)
131 Записывает в StatMaxTreeDepth значение FMath::Max(StatMaxTreeDepth, Rhs.StatMaxTreeDepth)
132 Обновляет StatGlobalPayloadsSize операцией += с Rhs.StatGlobalPayloadsSize
133 Возвращает *this
```

<a id="sym-1401319"></a>

## Chaos::CIsUpdatableElement::Requires

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 152 · prototype

```
decltype(InElem.UpdateFrom (InOtherElem)) Chaos::CIsUpdatableElement::Requires(ElementT & InElem,const ElementT & InOtherElem)
```

Реализация для этой записи пока не установлена.

<a id="sym-1401320"></a>

## Chaos::UpdateElementHelper

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 156 · function

```
void Chaos::UpdateElementHelper(T & InElem,const T & InFrom)
```

AST · строки 156–159

```
157 Пустое тело функции.
```

<a id="sym-1401321"></a>

## Chaos::UpdateElementHelper

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 162 · function

```
void Chaos::UpdateElementHelper(T & InElem,const T & InFrom)
```

AST · строки 162–168

```
164 Если (FAABBTreeCVars::UpdateDirtyElementPayloadData != 0)
166   Вызывает InElem.UpdateFrom(InFrom)
```

<a id="sym-1401322"></a>

## Chaos::TAABBTreeIntersectionHelper::Intersects

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 173 · function

```
bool Chaos::TAABBTreeIntersectionHelper::Intersects(const FVec3 & Start,TQueryFastData & QueryFastData,FReal & TOI,const FAABB3 & Bounds,const FAABB3 & QueryBounds,const FVec3 & QueryHalfExtents,const FVec3 & Dir,const FVec3 InvDir,const bool bParallel[3])
```

AST · строки 173–178

```
176 Вызывает check(false)
177 Возвращает true
```

<a id="sym-1401323"></a>

## Chaos::TAABBTreeIntersectionHelper::Intersects

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 184 · function

```
bool Chaos::TAABBTreeIntersectionHelper::Intersects(const FVec3 & Start,FQueryFastData & QueryFastData,FReal & TOI,const FAABB3 & Bounds,const FAABB3 & QueryBounds,const FVec3 & QueryHalfExtents,const FVec3 & Dir,const FVec3 InvDir,const bool bParallel[3])
```

AST · строки 184–189

```
187 Объявляет — FReal TmpExitTime;
188 Возвращает Bounds.RaycastFast(Start, Dir, InvDir, bParallel, QueryFastData.CurrentLength, QueryFastData.InvCurrentLength, TOI, TmpExitTime)
```

<a id="sym-1401324"></a>

## Chaos::TAABBTreeIntersectionHelper::Intersects

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 196 · function

```
bool Chaos::TAABBTreeIntersectionHelper::Intersects(const FVec3 & Start,FQueryFastData & QueryFastData,FReal & TOI,const FAABB3 & Bounds,const FAABB3 & QueryBounds,const FVec3 & QueryHalfExtents,const FVec3 & Dir,const FVec3 InvDir,const bool bParallel[3])
```

AST · строки 196–202

```
199 Объявляет — FAABB3 SweepBounds(Bounds.Min() - QueryHalfExtents, Bounds.Max() + QueryHalfExtents);
200 Объявляет — FReal TmpExitTime;
201 Возвращает SweepBounds.RaycastFast(Start, Dir, InvDir, bParallel, QueryFastData.CurrentLength, QueryFastData.InvCurrentLength, TOI, TmpExitTime)
```

<a id="sym-1401325"></a>

## Chaos::TAABBTreeIntersectionHelper::Intersects

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 209 · function

```
bool Chaos::TAABBTreeIntersectionHelper::Intersects(const FVec3 & Start,FQueryFastDataVoid & QueryFastData,FReal & TOI,const FAABB3 & Bounds,const FAABB3 & QueryBounds,const FVec3 & QueryHalfExtents,const FVec3 & Dir,const FVec3 InvDir,const bool bParallel[3])
```

Возвращает результат QueryBounds.Intersects с аргументами Bounds. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–213

```
212 Возвращает QueryBounds.Intersects(Bounds)
```

<a id="sym-1401326"></a>

## Chaos::TBoundsWrapperHelper::ComputeBounds

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 224 · function

```
void Chaos::TBoundsWrapperHelper::ComputeBounds(const TArray<TPayloadBoundsElement<TPayloadType,T>> & Elems,bool bDynamicTree)
```

AST · строки 224–237

```
226 Записывает в Bounds значение TAABB<T, 3>::EmptyAABB()
228 Перебор — for (const auto& Elem : Elems)
230   Вызывает Bounds.GrowToInclude(Elem.Bounds)
232 Если (!Elems.IsEmpty() && bDynamicTree)
235   Вызывает Bounds.ThickenSymmetrically(Bounds.Extents() * FAABBTreeCVars::DynamicTreeLeafEnlargePercent*0.5)
```

<a id="sym-1401327"></a>

## Chaos::TBoundsWrapperHelper::GetBounds

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 239 · function

```
const TAABB<T,3> & Chaos::TBoundsWrapperHelper::GetBounds() const
```

Границы Ctags · строки 239–239

```
239 Возвращает Bounds
```

<a id="sym-1401328"></a>

## Chaos::TBoundsWrapperHelper::ComputeBounds

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 248 · function

```
void Chaos::TBoundsWrapperHelper::ComputeBounds(const TArray<TPayloadBoundsElement<TPayloadType,T>> &,bool bDynamicTree)
```

AST · строки 248–250

```
249 Пустое тело функции.
```

<a id="sym-1401329"></a>

## Chaos::TBoundsWrapperHelper::GetBounds

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 252 · function

```
const TAABB<T,3> Chaos::TBoundsWrapperHelper::GetBounds() const
```

AST · строки 252–255

```
254 Возвращает TAABB<T, 3>::EmptyAABB()
```

<a id="sym-1401330"></a>

## Chaos::TAABBTreeLeafArray::TAABBTreeLeafArray

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 261 · function

```
Chaos::TAABBTreeLeafArray::TAABBTreeLeafArray()
```

AST · строки 261–261

```
261 Пустое тело функции.
```

<a id="sym-1401331"></a>

## Chaos::TAABBTreeLeafArray::TAABBTreeLeafArray

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 263 · function

```
Chaos::TAABBTreeLeafArray::TAABBTreeLeafArray(const TArray<TPayloadBoundsElement<TPayloadType,T>> & InElems)
```

AST · строки 263–267

```
264 Инициализирует — : Elems(InElems)
266 Вызывает this->ComputeBounds(Elems, false)
```

<a id="sym-1401332"></a>

## Chaos::TAABBTreeLeafArray::GatherElements

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 269 · function

```
void Chaos::TAABBTreeLeafArray::GatherElements(TArray<TPayloadBoundsElement<TPayloadType,T>> & OutElements) const
```

Передаёт управление OutElements.Append с аргументами Elems. Сам вызов записан как отдельная инструкция.

AST · строки 269–272

```
271 Вызывает OutElements.Append(Elems)
```

<a id="sym-1401333"></a>

## Chaos::TAABBTreeLeafArray::GetReserveCount

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 274 · function

```
SIZE_T Chaos::TAABBTreeLeafArray::GetReserveCount() const
```

Возвращает результат Elems.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 274–278

```
277 Возвращает Elems.Num()
```

<a id="sym-1401334"></a>

## Chaos::TAABBTreeLeafArray::GetElementCount

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 280 · function

```
SIZE_T Chaos::TAABBTreeLeafArray::GetElementCount() const
```

Возвращает результат Elems.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 280–283

```
282 Возвращает Elems.Num()
```

<a id="sym-1401335"></a>

## Chaos::TAABBTreeLeafArray::RecomputeBounds

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 285 · function

```
void Chaos::TAABBTreeLeafArray::RecomputeBounds(bool bDynamicTree)
```

Передаёт управление this->ComputeBounds с аргументами Elems, bDynamicTree. Сам вызов записан как отдельная инструкция.

AST · строки 285–288

```
287 Вызывает this->ComputeBounds(Elems, bDynamicTree)
```

<a id="sym-1401336"></a>

## Chaos::TAABBTreeLeafArray::IsLeafDirty

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 293 · function

```
bool Chaos::TAABBTreeLeafArray::IsLeafDirty() const
```

AST · строки 293–296

```
295 Возвращает bDirtyLeaf
```

<a id="sym-1401337"></a>

## Chaos::TAABBTreeLeafArray::SetDirtyState

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 301 · function

```
void Chaos::TAABBTreeLeafArray::SetDirtyState(const bool bDirtyState)
```

Выполняет присваивание bDirtyLeaf из bDirtyState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 301–304

```
303 Записывает в bDirtyLeaf значение bDirtyState
```

<a id="sym-1401338"></a>

## Chaos::TAABBTreeLeafArray::RaycastFast

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 307 · function

```
bool Chaos::TAABBTreeLeafArray::RaycastFast(const TVec3<T> & Start,TQueryFastData & QueryFastData,TSQVisitor & Visitor,const TVec3<T> & Dir,const TVec3<T> & InvDir,const bool bParallel[3]) const
```

AST · строки 307–310

```
309 Возвращает RaycastSweepImp</*bSweep=*/false>(Start, QueryFastData, TVec3<T>((T)0), Visitor, Dir, InvDir, bParallel)
```

<a id="sym-1401339"></a>

## Chaos::TAABBTreeLeafArray::RaycastFastSimd

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 313 · function

```
bool Chaos::TAABBTreeLeafArray::RaycastFastSimd(const VectorRegister4Double & Start,TQueryFastData & QueryFastData,TSQVisitor & Visitor,const VectorRegister4Double & Dir,const VectorRegister4Double & InvDir,const VectorRegister4Double & Parallel,const VectorRegister4Double & Length) const
```

Возвращает результат RaycastImpSimd с аргументами Start, QueryFastData, Visitor, InvDir, Parallel, Length. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 313–316

```
315 Возвращает RaycastImpSimd(Start, QueryFastData, Visitor, InvDir, Parallel, Length)
```

<a id="sym-1401340"></a>

## Chaos::TAABBTreeLeafArray::SweepFast

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 319 · function

```
bool Chaos::TAABBTreeLeafArray::SweepFast(const TVec3<T> & Start,TQueryFastData & QueryFastData,const TVec3<T> & QueryHalfExtents,TSQVisitor & Visitor,const TVec3<T> & Dir,const TVec3<T> InvDir,const bool bParallel[3]) const
```

AST · строки 319–323

```
322 Возвращает RaycastSweepImp</*bSweep=*/true>(Start, QueryFastData, QueryHalfExtents, Visitor, Dir, InvDir, bParallel)
```

<a id="sym-1401341"></a>

## Chaos::TAABBTreeLeafArray::OverlapFast

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 326 · function

```
bool Chaos::TAABBTreeLeafArray::OverlapFast(const FAABB3 & QueryBounds,TSQVisitor & Visitor) const
```

AST · строки 326–397

```
328 Вызывает PHYSICS_CSV_CUSTOM_VERY_EXPENSIVE(PhysicsCounters, MaxLeafSize, Elems.Num(), ECsvCustomStatOp::Max)
330 Объявляет — const int32 NumElems = Elems.Num();
331 Объявляет — const int32 SimdIters = NumElems / 4;
333 Цикл — for (int32 SimdIter = 0; SimdIter < SimdIters; ++SimdIter)
335   Объявляет — const int32 StartIndex = SimdIter * 4;
336   Объявляет — VectorRegister4Double MinX = MakeVectorRegisterDouble(Elems[StartIndex].Bounds.Min()[0], Elems[StartIndex + 1].Bounds.Min()[0], Elems[StartIndex + 2].Bounds.Min()[0], Elems[StartIndex + 3].Bounds.Min()[0]);
337   Объявляет — VectorRegister4Double MaxX = MakeVectorRegisterDouble(Elems[StartIndex].Bounds.Max()[0], Elems[StartIndex + 1].Bounds.Max()[0], Elems[StartIndex + 2].Bounds.Max()[0], Elems[StartIndex + 3].Bounds.Max()[0]);
338   Объявляет — VectorRegister4Double MinY = MakeVectorRegisterDouble(Elems[StartIndex].Bounds.Min()[1], Elems[StartIndex + 1].Bounds.Min()[1], Elems[StartIndex + 2].Bounds.Min()[1], Elems[StartIndex + 3].Bounds.Min()[1]);
339   Объявляет — VectorRegister4Double MaxY = MakeVectorRegisterDouble(Elems[StartIndex].Bounds.Max()[1], Elems[StartIndex + 1].Bounds.Max()[1], Elems[StartIndex + 2].Bounds.Max()[1], Elems[StartIndex + 3].Bounds.Max()[1]);
340   Объявляет — VectorRegister4Double MinZ = MakeVectorRegisterDouble(Elems[StartIndex].Bounds.Min()[2], Elems[StartIndex + 1].Bounds.Min()[2], Elems[StartIndex + 2].Bounds.Min()[2], Elems[StartIndex + 3].Bounds.Min()[2]);
341   Объявляет — VectorRegister4Double MaxZ = MakeVectorRegisterDouble(Elems[StartIndex].Bounds.Max()[2], Elems[StartIndex + 1].Bounds.Max()[2], Elems[StartIndex + 2].Bounds.Max()[2], Elems[StartIndex + 3].Bounds.Max()[2]);
343   Объявляет — const VectorRegister4Double OtherMinX = VectorSetDouble1(QueryBounds.Min().X);
344   Объявляет — const VectorRegister4Double OtherMinY = VectorSetDouble1(QueryBounds.Min().Y);
345   Объявляет — const VectorRegister4Double OtherMinZ = VectorSetDouble1(QueryBounds.Min().Z);
347   Объявляет — const VectorRegister4Double OtherMaxX = VectorSetDouble1(QueryBounds.Max().X);
348   Объявляет — const VectorRegister4Double OtherMaxY = VectorSetDouble1(QueryBounds.Max().Y);
349   Объявляет — const VectorRegister4Double OtherMaxZ = VectorSetDouble1(QueryBounds.Max().Z);
351   Объявляет — VectorRegister4Double IsFalseX = VectorBitwiseOr(VectorCompareGT(MinX, OtherMaxX), VectorCompareGT(OtherMinX, MaxX));
352   Объявляет — VectorRegister4Double IsFalseY = VectorBitwiseOr(VectorCompareGT(MinY, OtherMaxY), VectorCompareGT(OtherMinY, MaxY));
353   Объявляет — VectorRegister4Double IsFalseZ = VectorBitwiseOr(VectorCompareGT(MinZ, OtherMaxZ), VectorCompareGT(OtherMinZ, MaxZ));
355   Объявляет — VectorRegister4Double IsFalse = VectorBitwiseOr(VectorBitwiseOr(IsFalseX, IsFalseY), IsFalseZ);
357   Объявляет — int32 MaskBitFalse = VectorMaskBits(IsFalse);
359   Цикл — for (int32 MaskIndex = 0; MaskIndex < 4; ++MaskIndex)
361     Если ((MaskBitFalse & (1 << MaskIndex)) == 0)
363       Объявляет — const TPayloadBoundsElement<TPayloadType, T >& Elem = Elems[StartIndex + MaskIndex];
364       Если (PrePreFilterHelper(Elem.Payload, Visitor))
366         Переходит к следующей итерации — continue;
368       Объявляет — const FAABB3 InstanceBounds(Elem.Bounds.Min(), Elem.Bounds.Max());
369       Объявляет — TSpatialVisitorData<TPayloadType> VisitData(Elem.Payload, true, InstanceBounds);
370       Если (Visitor.VisitOverlap(VisitData) == false)
372         Возвращает false
378 Цикл — for (int32 SlowIter = SimdIters * 4; SlowIter < NumElems; ++SlowIter)
380   Объявляет — const TPayloadBoundsElement<TPayloadType, T >& Elem = Elems[SlowIter];
381   Если (PrePreFilterHelper(Elem.Payload, Visitor))
383     Переходит к следующей итерации — continue;
386   Если (Elem.Bounds.Intersects(QueryBounds))
388     Объявляет — TSpatialVisitorData<TPayloadType> VisitData(Elem.Payload, true, FAABB3(Elem.Bounds.Min(), Elem.Bounds.Max()));
389     Если (Visitor.VisitOverlap(VisitData) == false)
391       Возвращает false
396 Возвращает true
```

<a id="sym-1401342"></a>

## Chaos::TAABBTreeLeafArray::RaycastSweepImp

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 400 · function

```
bool Chaos::TAABBTreeLeafArray::RaycastSweepImp(const TVec3<T> & Start,TQueryFastData & QueryFastData,const TVec3<T> & QueryHalfExtents,TSQVisitor & Visitor,const TVec3<T> & Dir,const TVec3<T> InvDir,const bool bParallel[3]) const
```

AST · строки 400–424

```
402 Вызывает PHYSICS_CSV_CUSTOM_VERY_EXPENSIVE(PhysicsCounters, MaxLeafSize, Elems.Num(), ECsvCustomStatOp::Max)
403 Объявляет — FReal TOI;
404 Перебор — for (const auto& Elem : Elems)
406   Если (PrePreFilterHelper(Elem.Payload, Visitor))
408     Переходит к следующей итерации — continue;
411   Объявляет — const FAABB3 InstanceBounds(Elem.Bounds.Min(), Elem.Bounds.Max());
412   Если (TAABBTreeIntersectionHelper<TQueryFastData, bSweep ? EAABBQueryType::Sweep : EAABBQueryType::Raycast>::Intersects(Start, QueryFastData, TOI, InstanceBounds, FAABB3(), QueryHalfExtents, Dir, InvDir, bParallel))
415     Объявляет — TSpatialVisitorData<TPayloadType> VisitData(Elem.Payload, true, InstanceBounds);
416     Объявляет — const bool bContinue = (bSweep && Visitor.VisitSweep(VisitData, QueryFastData)) || (!bSweep && Visitor.VisitRaycast(VisitData, QueryFastData));
417     Если (!bContinue)
419       Возвращает false
423 Возвращает true
```

<a id="sym-1401343"></a>

## Chaos::TAABBTreeLeafArray::RaycastImpSimd

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 427 · function

```
bool Chaos::TAABBTreeLeafArray::RaycastImpSimd(const VectorRegister4Double & Start,TQueryFastData & QueryFastData,TSQVisitor & Visitor,const VectorRegister4Double & InvDir,const VectorRegister4Double & Parallel,const VectorRegister4Double & Length) const
```

AST · строки 427–449

```
429 Вызывает PHYSICS_CSV_CUSTOM_VERY_EXPENSIVE(PhysicsCounters, MaxLeafSize, Elems.Num(), ECsvCustomStatOp::Max)
430 Объявляет — VectorRegister4Double TOI;
431 Перебор — for (const auto& Elem : Elems)
433   Объявляет — const FAABBVectorizedDouble InstanceBounds(Elem.Bounds);
434   Если (InstanceBounds.RaycastFast(Start, InvDir, Parallel, Length, TOI))
436     Если (PrePreFilterHelper(Elem.Payload, Visitor))
438       Переходит к следующей итерации — continue;
440     Объявляет — TSpatialVisitorData<TPayloadType> VisitData(Elem.Payload, true, FAABB3(Elem.Bounds.Min(), Elem.Bounds.Max()));
441     Объявляет — const bool bContinue = Visitor.VisitRaycast(VisitData, QueryFastData);
442     Если (!bContinue)
444       Возвращает false
448 Возвращает true
```

<a id="sym-1401344"></a>

## Chaos::TAABBTreeLeafArray::RemoveElement

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 452 · function

```
void Chaos::TAABBTreeLeafArray::RemoveElement(TPayloadType Payload)
```

AST · строки 452–467

```
454 Цикл — for (int32 Idx = 0; Idx < Elems.Num(); ++Idx)
456   Если (Elems[Idx].Payload == Payload)
458     Вызывает Elems.RemoveAtSwap(Idx)
459     Выходит из ближайшего цикла или switch — break;
461   Если (UNLIKELY(!ensure(Idx != Elems.Num() - 1)))
463     Вызывает UE_LOGF(LogChaos, Warning, "AABBTree: Element not removed")
466 Записывает в bDirtyLeaf значение true
```

<a id="sym-1401345"></a>

## Chaos::TAABBTreeLeafArray::UpdateElement

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 469 · function

```
void Chaos::TAABBTreeLeafArray::UpdateElement(const TPayloadType & Payload,const TAABB<T,3> & NewBounds,bool bHasBounds)
```

AST · строки 469–484

```
471 Если (!bHasBounds)
472   Завершает вызов без значения
474 Цикл — for (int32 Idx = 0; Idx < Elems.Num(); ++Idx)
476   Если (Elems[Idx].Payload == Payload)
478     Записывает в Elems[Idx].Bounds значение NewBounds
479     Вызывает UpdateElementHelper(Elems[Idx].Payload, Payload)
480     Выходит из ближайшего цикла или switch — break;
483 Записывает в bDirtyLeaf значение true
```

<a id="sym-1401346"></a>

## Chaos::TAABBTreeLeafArray::UpdateElementWithoutDirty

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 486 · function

```
void Chaos::TAABBTreeLeafArray::UpdateElementWithoutDirty(const TPayloadType & Payload,const TAABB<T,3> & NewBounds)
```

AST · строки 486–497

```
488 Цикл — for (int32 Idx = 0; Idx < Elems.Num(); ++Idx)
490   Если (Elems[Idx].Payload == Payload)
492     Записывает в Elems[Idx].Bounds значение NewBounds
493     Вызывает UpdateElementHelper(Elems[Idx].Payload, Payload)
494     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1401347"></a>

## Chaos::TAABBTreeLeafArray::AddElement

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 499 · function

```
void Chaos::TAABBTreeLeafArray::AddElement(const TPayloadBoundsElement<TPayloadType,T> & Element)
```

AST · строки 499–503

```
501 Вызывает Elems.Add(Element)
502 Записывает в bDirtyLeaf значение true
```

<a id="sym-1401348"></a>

## Chaos::TAABBTreeLeafArray::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 505 · function

```
void Chaos::TAABBTreeLeafArray::Reset()
```

AST · строки 505–509

```
507 Вызывает Elems.Reset()
508 Записывает в bDirtyLeaf значение false
```

<a id="sym-1401349"></a>

## Chaos::TAABBTreeLeafArray::DebugDrawLeaf

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 512 · function

```
void Chaos::TAABBTreeLeafArray::DebugDrawLeaf(ISpacialDebugDrawInterface<T> & InInterface,const FLinearColor & InLinearColor,float InThickness) const
```

AST · строки 512–526

```
514 Объявляет — const TAABB<T, 3> LeafBounds = TBoundsWrapperHelper<TPayloadType, T, bComputeBounds>::GetBounds();
516 Объявляет — const float Alpha = (float)Elems.Num() / 10.f;
517 Объявляет — const FLinearColor ColorByCount = FLinearColor::Green * (1.f - Alpha) + FLinearColor::Red * Alpha;
518 Объявляет — const FVec3 ColorAsVec = { ColorByCount.R, ColorByCount.G, ColorByCount.B };
520 Вызывает InInterface.Box(LeafBounds, ColorAsVec, InThickness)
521 Перебор — for (const auto& Elem : Elems)
523   Вызывает InInterface.Line(LeafBounds.Center(), Elem.Bounds.Center(), ColorAsVec, InThickness)
524   Вызывает InInterface.Box(Elem.Bounds, { (T)1.0, (T)0.2, (T)0.2 }, 1.0f)
```

<a id="sym-1401350"></a>

## Chaos::TAABBTreeLeafArray::PrintLeaf

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 530 · function

```
void Chaos::TAABBTreeLeafArray::PrintLeaf() const
```

AST · строки 530–540

```
532 Объявляет — int32 ElemIndex = 0;
533 Перебор — for (const auto& Elem : Elems)
535   Вызывает UE_LOGF(LogChaos, Log, "Elem[%d] with bounds = %f %f %f | %f %f %f", ElemIndex, Elem.Bounds.Min()[0], Elem.Bounds.Min()[1], Elem.Bounds.Min()[2], Elem.Bounds.Max()[0], Elem.Bounds.Max()[1], Elem.Bounds.Max()[2])
538   Операция — ++ElemIndex
```

<a id="sym-1401351"></a>

## Chaos::TAABBTreeLeafArray::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 542 · function

```
void Chaos::TAABBTreeLeafArray::Serialize(FChaosArchive & Ar)
```

AST · строки 542–545

```
544 Операция — Ar << Elems
```

<a id="sym-1401352"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 556 · function

```
FChaosArchive & Chaos::operator <<(FChaosArchive & Ar,TAABBTreeLeafArray<TPayloadType,bComputeBounds,T> & LeafArray)
```

Границы Ctags · строки 556–560

```
558 Вызывает LeafArray.Serialize(Ar)
559 Возвращает Ar
```

<a id="sym-1401353"></a>

## Chaos::TLeafContainer::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 568 · function

```
void Chaos::TLeafContainer::Serialize(FChaosArchive & Ar)
```

AST · строки 568–571

```
570 Операция — Ar << *static_cast<TArray<LeafType>*>(this)
```

<a id="sym-1401354"></a>

## Chaos::TLeafContainer::operator []

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 590 · function

```
FLeafType & Chaos::TLeafContainer::operator [](SizeType Index)
```

Границы Ctags · строки 590–593

```
592 Возвращает FParent::operator[](Index)
```

<a id="sym-1401355"></a>

## Chaos::TLeafContainer::operator []

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 594 · function

```
const FLeafType & Chaos::TLeafContainer::operator [](SizeType Index) const
```

Границы Ctags · строки 594–597

```
596 Возвращает FParent::operator[](Index)
```

<a id="sym-1401356"></a>

## Chaos::TLeafContainer::Num

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 598 · function

```
SizeType Chaos::TLeafContainer::Num() const
```

AST · строки 598–601

```
600 Возвращает NumOfValidElements
```

<a id="sym-1401357"></a>

## Chaos::TLeafContainer::Reserve

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 602 · function

```
void Chaos::TLeafContainer::Reserve(SizeType Number)
```

Передаёт управление FParent::Reserve с аргументами Number. Сам вызов записан как отдельная инструкция.

AST · строки 602–605

```
604 Вызывает FParent::Reserve(Number)
```

<a id="sym-1401358"></a>

## Chaos::TLeafContainer::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 606 · function

```
void Chaos::TLeafContainer::Reset()
```

AST · строки 606–613

```
608 Цикл — for (int32 ElementIndex = 0; ElementIndex < NumOfValidElements; ElementIndex++)
610   Вызывает (*this)[ElementIndex].Reset()
612 Записывает в NumOfValidElements значение 0
```

<a id="sym-1401359"></a>

## Chaos::TLeafContainer::Add

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 614 · function

```
SizeType Chaos::TLeafContainer::Add(const FLeafType & Item)
```

AST · строки 614–626

```
616 Операция — NumOfValidElements++
617 Если (NumOfValidElements > FParent::Num())
619   Вызывает FParent::Add(Item)
621 Иначе
623   Записывает в (*this)[NumOfValidElements - 1] значение Item
625 Возвращает NumOfValidElements - 1
```

<a id="sym-1401360"></a>

## Chaos::TLeafContainer::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 628 · function

```
void Chaos::TLeafContainer::Serialize(FChaosArchive & Ar)
```

Передаёт управление ensure с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 628–631

```
630 Вызывает ensure(false)
```

<a id="sym-1401361"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 639 · function

```
FChaosArchive & Chaos::operator <<(FChaosArchive & Ar,TLeafContainer<LeafType> & LeafArray)
```

Границы Ctags · строки 639–644

```
641 Вызывает LeafArray.Serialize(Ar)
643 Возвращает Ar
```

<a id="sym-1401362"></a>

## Chaos::TAABBTreeNode::TAABBTreeNode

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 649 · function

```
Chaos::TAABBTreeNode::TAABBTreeNode()
```

AST · строки 649–655

```
650 Инициализирует — : ChildrenBounds{TAABB<T, 3>() , TAABB<T, 3>()} , ChildrenNodes{INDEX_NONE, INDEX_NONE} , ParentNode(INDEX_NONE) , bLeaf(false) , bDirtyNode(false)
655 Пустое тело функции.
```

<a id="sym-1401363"></a>

## Chaos::TAABBTreeNode::DebugDraw

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 664 · function

```
void Chaos::TAABBTreeNode::DebugDraw(ISpacialDebugDrawInterface<T> & InInterface,const TArray<TAABBTreeNode<T>> & Nodes,const FVec3 & InLinearColor,float InThickness) const
```

AST · строки 664–684

```
666 Объявляет — constexpr float ColorRatio = 0.75f;
667 Объявляет — constexpr float LineThicknessRatio = 0.75f;
668 Если (!bLeaf)
670   Объявляет — FLinearColor ChildColor = FLinearColor::MakeRandomColor();
671   Цикл — for (int ChildIndex = 0; ChildIndex < 2; ++ChildIndex)
673     Объявляет — int32 NodeIndex = ChildrenNodes[ChildIndex];
674     Если (NodeIndex > 0 && NodeIndex < Nodes.Num())
676       Вызывает Nodes[NodeIndex].DebugDraw(InInterface, Nodes, { ChildColor.R, ChildColor.G, ChildColor.B }, InThickness * LineThicknessRatio)
679   Цикл — for (int ChildIndex = 0; ChildIndex < 2; ++ChildIndex)
681     Вызывает InInterface.Box(ChildrenBounds[ChildIndex], InLinearColor, InThickness)
```

<a id="sym-1401364"></a>

## Chaos::TAABBTreeNode::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 687 · function

```
void Chaos::TAABBTreeNode::Serialize(FChaosArchive & Ar)
```

AST · строки 687–709

```
689 Перебор — for (auto& Bounds : ChildrenBounds)
691   Вызывает TBox<T, 3>::SerializeAsAABB(Ar, Bounds)
694 Перебор — for (auto& Node : ChildrenNodes)
696   Операция — Ar << Node
700 Объявляет — bool bLeafCopy = bLeaf;
701 Операция — Ar << bLeafCopy
704 Если (Ar.IsLoading())
706   Записывает в ParentNode значение INDEX_NONE
707   Записывает в bLeaf значение bLeafCopy
```

<a id="sym-1401365"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 713 · function

```
FChaosArchive & Chaos::operator <<(FChaosArchive & Ar,TAABBTreeNode<T> & Node)
```

Границы Ctags · строки 713–717

```
715 Вызывает Node.Serialize(Ar)
716 Возвращает Ar
```

<a id="sym-1401366"></a>

## Chaos::FAABBTreePayloadInfo::FAABBTreePayloadInfo

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 727 · function

```
Chaos::FAABBTreePayloadInfo::FAABBTreePayloadInfo(int32 InGlobalPayloadIdx=INDEX_NONE,int32 InDirtyIdx=INDEX_NONE,int32 InLeafIdx=INDEX_NONE,int32 InDirtyGridOverflowIdx=INDEX_NONE,int32 InNodeIdx=INDEX_NONE)
```

AST · строки 727–733

```
728 Инициализирует — : GlobalPayloadIdx(InGlobalPayloadIdx) , DirtyPayloadIdx(InDirtyIdx) , LeafIdx(InLeafIdx) , DirtyGridOverflowIdx(InDirtyGridOverflowIdx) , NodeIdx(InNodeIdx)
733 Пустое тело функции.
```

<a id="sym-1401367"></a>

## Chaos::FAABBTreePayloadInfo::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 735 · function

```
void Chaos::FAABBTreePayloadInfo::Serialize(FArchive & Ar)
```

AST · строки 735–746

```
737 Операция — Ar << GlobalPayloadIdx
738 Операция — Ar << DirtyPayloadIdx
739 Операция — Ar << LeafIdx
740 Операция — Ar << DirtyGridOverflowIdx
742 Если (Ar.IsLoading())
744   Записывает в NodeIdx значение INDEX_NONE
```

<a id="sym-1401368"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 749 · function

```
FArchive & Chaos::operator <<(FArchive & Ar,FAABBTreePayloadInfo & PayloadInfo)
```

Границы Ctags · строки 749–753

```
751 Вызывает PayloadInfo.Serialize(Ar)
752 Возвращает Ar
```

<a id="sym-1401369"></a>

## Chaos::DirtyGridHashEntry::DirtyGridHashEntry

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 759 · function

```
Chaos::DirtyGridHashEntry::DirtyGridHashEntry()
```

AST · строки 759–763

```
761 Записывает в Index значение 0
762 Записывает в Count значение 0
```

<a id="sym-1401370"></a>

## Chaos::DirtyGridHashEntry::DirtyGridHashEntry

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 765 · function

```
Chaos::DirtyGridHashEntry::DirtyGridHashEntry(const DirtyGridHashEntry & Other)
```

AST · строки 765–769

```
767 Записывает в Index значение Other.Index
768 Записывает в Count значение Other.Count
```

<a id="sym-1401371"></a>

## Chaos::TDefaultAABBTreeStorageTraits::InitPayloadToInfo

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 780 · function

```
void Chaos::TDefaultAABBTreeStorageTraits::InitPayloadToInfo(PayloadToInfoType & PayloadToInfo)
```

AST · строки 780–781

```
781 Пустое тело функции.
```

<a id="sym-1401372"></a>

## Chaos::TAABBTree::TAABBTree

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 800 · function

```
Chaos::TAABBTree::TAABBTree()
```

AST · строки 800–817

```
801 Инициализирует — : ISpatialAcceleration<TPayloadType, T, 3>(StaticType) , bDynamicTree(false) , RootNode(INDEX_NONE) , FirstFreeInternalNode(INDEX_NONE) , FirstFreeLeafNode(INDEX_NONE) , MaxChildrenInLeaf(DefaultMaxChildrenInLeaf) , MaxTreeDepth(DefaultMaxTreeDepth) , MaxPayloadBounds(DefaultMaxPayloadBounds) , MaxNumToProcess(DefaultMaxNumToProcess) , bModifyingTreeMultiThreadingFastCheck(false) , bShouldRebuild(true) , bBuildOverlapCache(true)
814 Вызывает GetCVars()
816 Вызывает StorageTraits::InitPayloadToInfo(PayloadToInfo)
```

<a id="sym-1401373"></a>

## Chaos::TAABBTree::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 819 · function

```
void Chaos::TAABBTree::Reset()
```

AST · строки 819–859

```
821 Вызывает Nodes.Reset()
822 Вызывает Leaves.Reset()
823 Вызывает DirtyElements.Reset()
824 Вызывает CellHashToFlatArray.Reset()
825 Вызывает FlattenedCellArrayOfDirtyIndices.Reset()
826 Вызывает DirtyElementsGridOverflow.Reset()
827 Вызывает TreeStats.Reset()
828 Вызывает TreeExpensiveStats.Reset()
829 Вызывает GlobalPayloads.Reset()
830 Вызывает PayloadToInfo.Reset()
832 Вызывает OverlappingLeaves.Reset()
833 Вызывает OverlappingOffsets.Reset()
834 Вызывает OverlappingPairs.Reset()
835 Вызывает OverlappingCounts.Reset()
837 Записывает в NumProcessedThisSlice значение 0
839 Записывает в StartSliceTimeStamp значение 0.0
840 Записывает в CurrentDataElementsCopiedSinceLastCheck значение 0
841 Записывает в CurrentProcessedNodesSinceChecked значение 0
843 Вызывает WorkStack.Reset()
844 Вызывает WorkPoolFreeList.Reset()
845 Вызывает WorkPool.Reset()
847 Записывает в bShouldRebuild значение true
849 Записывает в RootNode значение INDEX_NONE
850 Записывает в FirstFreeInternalNode значение INDEX_NONE
851 Записывает в FirstFreeLeafNode значение INDEX_NONE
853 Вызывает this->SetAsyncTimeSlicingComplete(true)
855 Если (DirtyElementTree != nullptr)
857   Вызывает DirtyElementTree->Reset()
```

<a id="sym-1401374"></a>

## Chaos::TAABBTree::ProgressAsyncTimeSlicing

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 861 · function

```
void Chaos::TAABBTree::ProgressAsyncTimeSlicing(bool ForceBuildCompletion)
```

AST · строки 861–885

```
863 Вызывает SCOPE_CYCLE_COUNTER(STAT_AABBTreeProgressTimeSlice)
865 Если (bDynamicTree)
868   Вызывает this->SetAsyncTimeSlicingComplete(true)
869   Завершает вызов без значения
873 Если (ForceBuildCompletion)
875   Записывает в MaxNumToProcess значение 0
879 Если (WorkStack.Num())
881   Записывает в NumProcessedThisSlice значение 0
882   Записывает в StartSliceTimeStamp значение FPlatformTime::Seconds()
883   Вызывает SplitNode()
```

<a id="sym-1401375"></a>

## Chaos::TAABBTree::TAABBTree

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 888 · function

```
Chaos::TAABBTree::TAABBTree(const TParticles & Particles,int32 InMaxChildrenInLeaf=DefaultMaxChildrenInLeaf,int32 InMaxTreeDepth=DefaultMaxTreeDepth,T InMaxPayloadBounds=DefaultMaxPayloadBounds,int32 InMaxNumToProcess=DefaultMaxNumToProcess,bool bInDynamicTree=false,bool bInUseDirtyTree=false,bool bInBuildOverlapCache=true)
```

AST · строки 888–908

```
889 Инициализирует — : ISpatialAcceleration<TPayloadType, T, 3>(StaticType) , bDynamicTree(bInDynamicTree) , MaxChildrenInLeaf(InMaxChildrenInLeaf) , MaxTreeDepth(InMaxTreeDepth) , MaxPayloadBounds(InMaxPayloadBounds) , MaxNumToProcess(InMaxNumToProcess) , bModifyingTreeMultiThreadingFastCheck(false) , bShouldRebuild(true) , bBuildOverlapCache(bInBuildOverlapCache)
899 Если (bInUseDirtyTree)
901   Записывает в DirtyElementTree значение TUniquePtr<TAABBTree>(new TAABBTree())
902   Вызывает DirtyElementTree->SetTreeToDynamic()
905 Вызывает StorageTraits::InitPayloadToInfo(PayloadToInfo)
907 Вызывает GenerateTree(Particles)
```

<a id="sym-1401376"></a>

## Chaos::TAABBTree::TAABBTree

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 913 · function

```
Chaos::TAABBTree::TAABBTree(EmptyInit,int32 InMaxChildrenInLeaf=DefaultMaxChildrenInLeaf,int32 InMaxTreeDepth=DefaultMaxTreeDepth,T InMaxPayloadBounds=DefaultMaxPayloadBounds,int32 InMaxNumToProcess=DefaultMaxNumToProcess,bool bInDynamicTree=false,bool bInUseDirtyTree=false,bool bInBuildOverlapCache=true)
```

AST · строки 913–931

```
914 Инициализирует — : ISpatialAcceleration<TPayloadType, T, 3>(StaticType) , bDynamicTree(bInDynamicTree) , MaxChildrenInLeaf(InMaxChildrenInLeaf) , MaxTreeDepth(InMaxTreeDepth) , MaxPayloadBounds(InMaxPayloadBounds) , MaxNumToProcess(InMaxNumToProcess) , bModifyingTreeMultiThreadingFastCheck(false) , bShouldRebuild(true) , bBuildOverlapCache(bInBuildOverlapCache)
924 Если (bInUseDirtyTree)
926   Записывает в DirtyElementTree значение TUniquePtr<TAABBTree>(new TAABBTree())
927   Вызывает DirtyElementTree->SetTreeToDynamic()
930 Вызывает StorageTraits::InitPayloadToInfo(PayloadToInfo)
```

<a id="sym-1401377"></a>

## Chaos::TAABBTree::Reinitialize

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 934 · function

```
void Chaos::TAABBTree::Reinitialize(const ParticleView & Particles,int32 InMaxChildrenInLeaf=DefaultMaxChildrenInLeaf,int32 InMaxTreeDepth=DefaultMaxTreeDepth,T InMaxPayloadBounds=DefaultMaxPayloadBounds,int32 InMaxNumToProcess=DefaultMaxNumToProcess,bool bInDynamicTree=false,bool bInbBuildOverlapCache=true)
```

AST · строки 934–945

```
936 Записывает в bDynamicTree значение bInDynamicTree
937 Записывает в MaxChildrenInLeaf значение InMaxChildrenInLeaf
938 Записывает в MaxTreeDepth значение InMaxTreeDepth
939 Записывает в MaxPayloadBounds значение InMaxPayloadBounds
940 Записывает в MaxNumToProcess значение InMaxNumToProcess
941 Записывает в bModifyingTreeMultiThreadingFastCheck значение false
942 Записывает в bShouldRebuild значение true
943 Записывает в bBuildOverlapCache значение bInbBuildOverlapCache
944 Вызывает GenerateTree(Particles)
```

<a id="sym-1401378"></a>

## Chaos::TAABBTree::FindAllIntersections

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 947 · function

```
TArray<TPayloadType> Chaos::TAABBTree::FindAllIntersections(const FAABB3 & Box) const
```

Возвращает результат FindAllIntersectionsImp с аргументами Box. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 947–947

```
947 Возвращает FindAllIntersectionsImp(Box)
```

<a id="sym-1401379"></a>

## Chaos::TAABBTree::GetAsBoundsArray

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 949 · function

```
bool Chaos::TAABBTree::GetAsBoundsArray(TArray<TAABB<T,3>> & AllBounds,int32 NodeIdx,int32 ParentNode,TAABB<T,3> & Bounds)
```

AST · строки 949–962

```
951 Если (Nodes[NodeIdx].bLeaf)
953   Вызывает AllBounds.Add(Bounds)
954   Возвращает false
956 Иначе
958   Вызывает GetAsBoundsArray(AllBounds, Nodes[NodeIdx].ChildrenNodes[0], NodeIdx, Nodes[NodeIdx].ChildrenBounds[0])
959   Вызывает GetAsBoundsArray(AllBounds, Nodes[NodeIdx].ChildrenNodes[1], NodeIdx, Nodes[NodeIdx].ChildrenBounds[0])
961 Возвращает true
```

<a id="sym-1401380"></a>

## Chaos::TAABBTree::~TAABBTree

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 964 · prototype

```
Chaos::TAABBTree::~TAABBTree()
```

Явное объявление · строки 964–964

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1401381"></a>

## Chaos::TAABBTree::CopyFrom

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 966 · function

```
void Chaos::TAABBTree::CopyFrom(const TAABBTree & Other)
```

AST · строки 966–969

```
968 Записывает в (*this) значение Other
```

<a id="sym-1401382"></a>

## Chaos::TAABBTree::Copy

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 971 · function

```
TUniquePtr<ISpatialAcceleration<TPayloadType,T,3>> Chaos::TAABBTree::Copy() const
```

AST · строки 971–974

```
973 Возвращает TUniquePtr<ISpatialAcceleration<TPayloadType, T, 3>>(new TAABBTree(*this))
```

<a id="sym-1401383"></a>

## Chaos::TAABBTree::Raycast

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 976 · function

```
void Chaos::TAABBTree::Raycast(const FVec3 & Start,const FVec3 & Dir,const FReal Length,ISpatialVisitor<TPayloadType,FReal> & Visitor) const
```

AST · строки 976–980

```
978 Объявляет — TSpatialVisitor<TPayloadType, FReal> ProxyVisitor(Visitor);
979 Вызывает Raycast(Start, Dir, Length, ProxyVisitor)
```

<a id="sym-1401384"></a>

## Chaos::TAABBTree::Raycast

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 983 · function

```
void Chaos::TAABBTree::Raycast(const FVec3 & Start,const FVec3 & Dir,const FReal Length,SQVisitor & Visitor) const
```

AST · строки 983–987

```
985 Объявляет — FQueryFastData QueryFastData(Dir, Length);
986 Вызывает QueryImp<EAABBQueryType::Raycast>(Start, QueryFastData, FVec3(), FAABB3(), Visitor, QueryFastData.Dir, QueryFastData.InvDir, QueryFastData.bParallel)
```

<a id="sym-1401385"></a>

## Chaos::TAABBTree::RaycastFast

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 990 · function

```
bool Chaos::TAABBTree::RaycastFast(const FVec3 & Start,FQueryFastData & CurData,SQVisitor & Visitor,const FVec3 & Dir,const FVec3 InvDir,const bool bParallel[3]) const
```

AST · строки 990–993

```
992 Возвращает QueryImp<EAABBQueryType::Raycast>(Start, CurData, TVec3<T>(), TAABB<T, 3>(), Visitor, Dir, InvDir, bParallel)
```

<a id="sym-1401386"></a>

## Chaos::TAABBTree::Sweep

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 995 · function

```
void Chaos::TAABBTree::Sweep(const FVec3 & Start,const FVec3 & Dir,const FReal Length,const FVec3 QueryHalfExtents,ISpatialVisitor<TPayloadType,FReal> & Visitor) const
```

AST · строки 995–999

```
997 Объявляет — TSpatialVisitor<TPayloadType, FReal> ProxyVisitor(Visitor);
998 Вызывает Sweep(Start, Dir, Length, QueryHalfExtents, ProxyVisitor)
```

<a id="sym-1401387"></a>

## Chaos::TAABBTree::Sweep

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 1002 · function

```
void Chaos::TAABBTree::Sweep(const FVec3 & Start,const FVec3 & Dir,const FReal Length,const FVec3 QueryHalfExtents,SQVisitor & Visitor) const
```

AST · строки 1002–1006

```
1004 Объявляет — FQueryFastData QueryFastData(Dir, Length);
1005 Вызывает QueryImp<EAABBQueryType::Sweep>(Start, QueryFastData, QueryHalfExtents, FAABB3(), Visitor, QueryFastData.Dir, QueryFastData.InvDir, QueryFastData.bParallel)
```

<a id="sym-1401388"></a>

## Chaos::TAABBTree::SweepFast

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 1009 · function

```
bool Chaos::TAABBTree::SweepFast(const FVec3 & Start,FQueryFastData & CurData,const FVec3 QueryHalfExtents,SQVisitor & Visitor,const FVec3 & Dir,const FVec3 InvDir,const bool bParallel[3]) const
```

AST · строки 1009–1012

```
1011 Возвращает QueryImp<EAABBQueryType::Sweep>(Start,CurData, QueryHalfExtents, FAABB3(), Visitor, Dir, InvDir, bParallel)
```

<a id="sym-1401389"></a>

## Chaos::TAABBTree::Overlap

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 1014 · function

```
void Chaos::TAABBTree::Overlap(const FAABB3 & QueryBounds,ISpatialVisitor<TPayloadType,FReal> & Visitor) const
```

AST · строки 1014–1018

```
1016 Объявляет — TSpatialVisitor<TPayloadType, FReal> ProxyVisitor(Visitor);
1017 Вызывает Overlap(QueryBounds, ProxyVisitor)
```

<a id="sym-1401390"></a>

## Chaos::TAABBTree::Overlap

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 1021 · function

```
void Chaos::TAABBTree::Overlap(const FAABB3 & QueryBounds,SQVisitor & Visitor) const
```

Передаёт управление OverlapFast с аргументами QueryBounds, Visitor. Сам вызов записан как отдельная инструкция.

AST · строки 1021–1024

```
1023 Вызывает OverlapFast(QueryBounds, Visitor)
```

<a id="sym-1401391"></a>

## Chaos::TAABBTree::OverlapFast

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 1027 · function

```
bool Chaos::TAABBTree::OverlapFast(const FAABB3 & QueryBounds,SQVisitor & Visitor) const
```

AST · строки 1027–1032

```
1030 Объявляет — FQueryFastDataVoid VoidData;
1031 Возвращает QueryImp<EAABBQueryType::Overlap>(FVec3(), VoidData, FVec3(), QueryBounds, Visitor, VoidData.Dir, VoidData.InvDir, VoidData.bParallel)
```

<a id="sym-1401392"></a>

## Chaos::TAABBTree::GetCVars

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 1035 · function

```
void Chaos::TAABBTree::GetCVars()
```

AST · строки 1035–1050

```
1037 Записывает в DirtyElementGridCellSize значение (T) FAABBTreeDirtyGridCVars::DirtyElementGridCellSize
1038 Если (DirtyElementGridCellSize > UE_SMALL_NUMBER)
1040   Записывает в DirtyElementGridCellSizeInv значение 1.0f / DirtyElementGridCellSize
1042 Иначе
1044   Записывает в DirtyElementGridCellSizeInv значение 1.0f
1047 Записывает в DirtyElementMaxGridCellQueryCount значение FAABBTreeDirtyGridCVars::DirtyElementMaxGridCellQueryCount
1048 Записывает в DirtyElementMaxPhysicalSizeInCells значение FAABBTreeDirtyGridCVars::DirtyElementMaxPhysicalSizeInCells
1049 Записывает в DirtyElementMaxCellCapacity значение FAABBTreeDirtyGridCVars::DirtyElementMaxCellCapacity
```

<a id="sym-1401393"></a>

## Chaos::TAABBTree::DirtyElementGridEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 1052 · function

```
bool Chaos::TAABBTree::DirtyElementGridEnabled() const
```

AST · строки 1052–1058

```
1054 Возвращает DirtyElementTree == nullptr && DirtyElementGridCellSize > 0.0f && DirtyElementMaxGridCellQueryCount > 0 && DirtyElementMaxPhysicalSizeInCells > 0 && DirtyElementMaxCellCapacity > 0
```

<a id="sym-1401394"></a>

## Chaos::TAABBTree::EnoughSpaceInGridCell

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 1060 · function

```
bool Chaos::TAABBTree::EnoughSpaceInGridCell(int32 Hash)
```

AST · строки 1060–1072

```
1062 Объявляет — DirtyGridHashEntry* HashEntry = CellHashToFlatArray.Find(Hash);
1063 Если (HashEntry)
1065   Если (HashEntry->Count >= DirtyElementMaxCellCapacity)
1067     Возвращает false
1071 Возвращает true
```

<a id="sym-1401395"></a>

## Chaos::TAABBTree::AddNewDirtyParticleIndexToGridCell

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 1076 · function

```
bool Chaos::TAABBTree::AddNewDirtyParticleIndexToGridCell(int32 Hash,int32 NewDirtyIndex)
```

AST · строки 1076–1101

```
1078 Объявляет — DirtyGridHashEntry* HashEntry = CellHashToFlatArray.Find(Hash);
1079 Если (HashEntry)
1081   Если (HashEntry->Count < DirtyElementMaxCellCapacity)
1083     Если (ensure(InsertValueIntoSortedSubArray(FlattenedCellArrayOfDirtyIndices, NewDirtyIndex, HashEntry->Index, HashEntry->Count)))
1085       Операция — ++(HashEntry->Count)
1087     Возвращает true
1090 Иначе
1092   Объявляет — DirtyGridHashEntry& NewHashEntry = CellHashToFlatArray.Add(Hash);
1093   Записывает в NewHashEntry.Index значение FlattenedCellArrayOfDirtyIndices.Num()
1094   Записывает в NewHashEntry.Count значение 1
1095   Вызывает FlattenedCellArrayOfDirtyIndices.AddUninitialized(DirtyElementMaxCellCapacity)
1096   Записывает в FlattenedCellArrayOfDirtyIndices[NewHashEntry.Index] значение NewDirtyIndex
1097   Операция — TreeStats.StatNumNonEmptyCellsInGrid++
1098   Возвращает true
1100 Возвращает false
```

<a id="sym-1401396"></a>

## Chaos::TAABBTree::DeleteDirtyParticleIndexFromGridCell

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 1104 · function

```
bool Chaos::TAABBTree::DeleteDirtyParticleIndexFromGridCell(int32 Hash,int32 DirtyIndex)
```

AST · строки 1104–1117

```
1106 Объявляет — DirtyGridHashEntry* HashEntry = CellHashToFlatArray.Find(Hash);
1107 Если (HashEntry && HashEntry->Count >= 1)
1109   Если (DeleteValueFromSortedSubArray(FlattenedCellArrayOfDirtyIndices, DirtyIndex, HashEntry->Index, HashEntry->Count))
1111     Операция — --(HashEntry->Count)
1113     Возвращает true
1116 Возвращает false
```

<a id="sym-1401397"></a>

## Chaos::TAABBTree::DeleteDirtyParticleEverywhere

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 1119 · function

```
void Chaos::TAABBTree::DeleteDirtyParticleEverywhere(int32 DeleteDirtyParticleIdx,int32 DeleteDirtyGridOverflowIdx)
```

AST · строки 1119–1169

```
1121 Если (DeleteDirtyGridOverflowIdx == INDEX_NONE)
1124   Вызывает DoForOverlappedCells(DirtyElements[DeleteDirtyParticleIdx].Bounds, DirtyElementGridCellSize, DirtyElementGridCellSizeInv, [&](int32 Hash) { ensure(DeleteDirtyParticleIndexFromGridCell(Hash, DeleteDirtyParticleIdx)); return true; })
1129 Иначе
1132   Вызывает ensure(DirtyElementsGridOverflow[DeleteDirtyGridOverflowIdx] == DeleteDirtyParticleIdx)
1134   Если (DeleteDirtyGridOverflowIdx + 1 < DirtyElementsGridOverflow.Num())
1136     Объявляет — auto LastOverflowPayload = DirtyElements[DirtyElementsGridOverflow.Last()].Payload;
1137     Записывает в PayloadToInfo.FindChecked(LastOverflowPayload).DirtyGridOverflowIdx значение DeleteDirtyGridOverflowIdx
1139   Вызывает DirtyElementsGridOverflow.RemoveAtSwap(DeleteDirtyGridOverflowIdx)
1142 Если (DeleteDirtyParticleIdx + 1 < DirtyElements.Num())
1146   Объявляет — int32 LastDirtyElementIndex = DirtyElements.Num() - 1;
1147   Объявляет — auto LastDirtyPayload = DirtyElements[LastDirtyElementIndex].Payload;
1148   Объявляет — int32 LastDirtyGridOverflowIdx = PayloadToInfo.FindChecked(LastDirtyPayload).DirtyGridOverflowIdx;
1149   Если (LastDirtyGridOverflowIdx == INDEX_NONE)
1152     Вызывает DoForOverlappedCells(DirtyElements.Last().Bounds, DirtyElementGridCellSize, DirtyElementGridCellSizeInv, [&](int32 Hash) { ensure(DeleteDirtyParticleIndexFromGridCell(Hash, LastDirtyElementIndex)); ensure(AddNewDirtyParticleIndexToGridCell(Hash, DeleteDirtyParticleIdx)); return true; })
1158   Иначе
1161     Записывает в DirtyElementsGridOverflow[LastDirtyGridOverflowIdx] значение DeleteDirtyParticleIdx
1166   Записывает в PayloadToInfo.FindChecked(LastDirtyPayload).DirtyPayloadIdx значение DeleteDirtyParticleIdx
1168 Вызывает DirtyElements.RemoveAtSwap(DeleteDirtyParticleIdx)
```

<a id="sym-1401398"></a>

## Chaos::TAABBTree::DeleteDirtyParticleEverywhere::__anone00a00890102

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 1124 · function

```
Chaos::TAABBTree::DeleteDirtyParticleEverywhere::__anone00a00890102(int32 Hash)
```

Лямбда AST · строки 1124–1127

```
1124 Захват лямбды — [&]
1125 Вызывает ensure(DeleteDirtyParticleIndexFromGridCell(Hash, DeleteDirtyParticleIdx))
1126 Возвращает true
```

<a id="sym-1401399"></a>

## Chaos::TAABBTree::DeleteDirtyParticleEverywhere::__anone00a00890202

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 1152 · function

```
Chaos::TAABBTree::DeleteDirtyParticleEverywhere::__anone00a00890202(int32 Hash)
```

Лямбда AST · строки 1152–1156

```
1152 Захват лямбды — [&]
1153 Вызывает ensure(DeleteDirtyParticleIndexFromGridCell(Hash, LastDirtyElementIndex))
1154 Вызывает ensure(AddNewDirtyParticleIndexToGridCell(Hash, DeleteDirtyParticleIdx))
1155 Возвращает true
```

<a id="sym-1401400"></a>

## Chaos::TAABBTree::AddDirtyElementToGrid

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 1171 · function

```
int32 Chaos::TAABBTree::AddDirtyElementToGrid(const TAABB<T,3> & NewBounds,int32 NewDirtyElement)
```

AST · строки 1171–1205

```
1173 Объявляет — bool bAddToGrid = !TooManyOverlapQueryCells(NewBounds, DirtyElementGridCellSizeInv, DirtyElementMaxPhysicalSizeInCells);
1174 Если (!bAddToGrid)
1176   Операция — TreeStats.StatNumElementsTooLargeForGrid++
1179 Если (bAddToGrid)
1181   Вызывает DoForOverlappedCells(NewBounds, DirtyElementGridCellSize, DirtyElementGridCellSizeInv, [&](int32 Hash) { if (!EnoughSpaceInGridCell(Hash)) { bAddToGrid = false; return false; // early exit to avoid going through all the cells } return true; })
1191 Если (bAddToGrid)
1193   Вызывает DoForOverlappedCells(NewBounds, DirtyElementGridCellSize, DirtyElementGridCellSizeInv, [&](int32 Hash) { ensure(AddNewDirtyParticleIndexToGridCell(Hash, NewDirtyElement)); return true; })
1198 Иначе
1200   Объявляет — int32 NewOverflowIndex = DirtyElementsGridOverflow.Add(NewDirtyElement);
1201   Возвращает NewOverflowIndex
1204 Возвращает INDEX_NONE
```

<a id="sym-1401401"></a>

## Chaos::TAABBTree::AddDirtyElementToGrid::__anone00a00890302

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 1181 · function

```
Chaos::TAABBTree::AddDirtyElementToGrid::__anone00a00890302(int32 Hash)
```

Лямбда AST · строки 1181–1188

```
1181 Захват лямбды — [&]
1182 Если (!EnoughSpaceInGridCell(Hash))
1184   Записывает в bAddToGrid значение false
1185   Возвращает false
1187 Возвращает true
```

<a id="sym-1401402"></a>

## Chaos::TAABBTree::AddDirtyElementToGrid::__anone00a00890402

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 1193 · function

```
Chaos::TAABBTree::AddDirtyElementToGrid::__anone00a00890402(int32 Hash)
```

Лямбда AST · строки 1193–1196

```
1193 Захват лямбды — [&]
1194 Вызывает ensure(AddNewDirtyParticleIndexToGridCell(Hash, NewDirtyElement))
1195 Возвращает true
```

<a id="sym-1401403"></a>

## Chaos::TAABBTree::UpdateDirtyElementInGrid

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 1207 · function

```
int32 Chaos::TAABBTree::UpdateDirtyElementInGrid(const TAABB<T,3> & NewBounds,int32 DirtyElementIndex,int32 DirtyGridOverflowIdx)
```

AST · строки 1207–1235

```
1209 Если (DirtyGridOverflowIdx == INDEX_NONE)
1211   Объявляет — const TAABB<T, 3>& OldBounds = DirtyElements[DirtyElementIndex].Bounds;
1214   Вызывает DoForOverlappedCellsExclude(OldBounds, NewBounds, DirtyElementGridCellSize, DirtyElementGridCellSizeInv, [&](int32 Hash) -> bool { ensure(DeleteDirtyParticleIndexFromGridCell(Hash, DirtyElementIndex)); return true; })
1220   Если (!DoForOverlappedCellsExclude(NewBounds, OldBounds, DirtyElementGridCellSize, DirtyElementGridCellSizeInv, [&](int32 Hash) -> bool { return AddNewDirtyParticleIndexToGridCell(Hash, DirtyElementIndex); }))
1225     Вызывает DoForOverlappedCells(NewBounds, DirtyElementGridCellSize, DirtyElementGridCellSizeInv, [&](int32 Hash) { DeleteDirtyParticleIndexFromGridCell(Hash, DirtyElementIndex); return true; })
1230     Объявляет — int32 NewOverflowIndex = DirtyElementsGridOverflow.Add(DirtyElementIndex);
1231     Возвращает NewOverflowIndex
1234 Возвращает DirtyGridOverflowIdx
```

<a id="sym-1401404"></a>

## Chaos::TAABBTree::UpdateDirtyElementInGrid::__anone00a00890502

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 1214 · function

```
bool Chaos::TAABBTree::UpdateDirtyElementInGrid::__anone00a00890502(int32 Hash)
```

Лямбда AST · строки 1214–1217

```
1214 Захват лямбды — [&]
1215 Вызывает ensure(DeleteDirtyParticleIndexFromGridCell(Hash, DirtyElementIndex))
1216 Возвращает true
```

<a id="sym-1401405"></a>

## Chaos::TAABBTree::UpdateDirtyElementInGrid::__anone00a00890602

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 1220 · function

```
bool Chaos::TAABBTree::UpdateDirtyElementInGrid::__anone00a00890602(int32 Hash)
```

Лямбда AST · строки 1220–1222

```
1220 Захват лямбды — [&]
1221 Возвращает AddNewDirtyParticleIndexToGridCell(Hash, DirtyElementIndex)
```

<a id="sym-1401406"></a>

## Chaos::TAABBTree::UpdateDirtyElementInGrid::__anone00a00890702

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 1225 · function

```
Chaos::TAABBTree::UpdateDirtyElementInGrid::__anone00a00890702(int32 Hash)
```

Лямбда AST · строки 1225–1228

```
1225 Захват лямбды — [&]
1226 Вызывает DeleteDirtyParticleIndexFromGridCell(Hash, DirtyElementIndex)
1227 Возвращает true
```

<a id="sym-1401407"></a>

## Chaos::TAABBTree::DebugGetElementsCollection

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 1245 · function

```
FElementsCollection Chaos::TAABBTree::DebugGetElementsCollection() const
```

AST · строки 1245–1284

```
1247 Объявляет — TArray<FElement> AllElements;
1248 Цикл — for(int LeafIndex = 0; LeafIndex < Leaves.Num(); LeafIndex++)
1250   Объявляет — const TLeafType& Leaf = Leaves[LeafIndex];
1251   Вызывает Leaf.GatherElements(AllElements)
1254 Объявляет — int32 MaxDepth = 0;
1255 Объявляет — int32 DepthTotal = 0;
1256 Перебор — for(const FElement& Element : AllElements)
1258   Объявляет — const FAABBTreePayloadInfo* PayloadInfo = PayloadToInfo.Find(Element.Payload);
1260   Если (!PayloadInfo)
1262     Переходит к следующей итерации — continue;
1265   Объявляет — int32 Depth = 0;
1266   Объявляет — int32 Node = PayloadInfo->NodeIdx;
1268   Цикл с условием — while(Node != INDEX_NONE)
1270     Записывает в Node значение Nodes[Node].ParentNode
1271     Если (Node != INDEX_NONE)
1273       Операция — Depth++
1276   Если (Depth > MaxDepth)
1278     Записывает в MaxDepth значение Depth
1280   Обновляет DepthTotal операцией += с Depth
1283 Возвращает { AllElements, DepthTotal, MaxDepth, DirtyElements.Num() }
```

<a id="sym-1401408"></a>

## Chaos::TAABBTree::DynamicTreeDebugStats

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 1287 · function

```
void Chaos::TAABBTree::DynamicTreeDebugStats() const
```

AST · строки 1287–1297

```
1289 Объявляет — const FElementsCollection ElemData = DebugGetElementsCollection();
1291 Ветка препроцессора — #if !WITH_EDITOR
1292   Вызывает CSV_CUSTOM_STAT(ChaosPhysicsTimers, MaximumTreeDepth, ElemData.MaxDepth, ECsvCustomStatOp::Max)
1293   Вызывает CSV_CUSTOM_STAT(ChaosPhysicsTimers, AvgTreeDepth, ElemData.DepthTotal / ElemData.AllElements.Num(), ECsvCustomStatOp::Max)
1294   Вызывает CSV_CUSTOM_STAT(ChaosPhysicsTimers, Dirty, ElemData.DirtyElementCount, ECsvCustomStatOp::Max)
```

<a id="sym-1401409"></a>

## Chaos::TAABBTree::DumpStats

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 1300 · function

```
void Chaos::TAABBTree::DumpStats() const
```

AST · строки 1300–1306

```
1302 Если (GLog)
1304   Вызывает DumpStatsTo(*GLog)
```

<a id="sym-1401410"></a>

## Chaos::TAABBTree::DumpStatsTo

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 1308 · function

```
void Chaos::TAABBTree::DumpStatsTo(FOutputDevice & Ar) const
```

AST · строки 1308–1332

```
1310 Объявляет — const FElementsCollection ElemData = DebugGetElementsCollection();
1312 Объявляет — const int32 ElementsNum = ElemData.AllElements.Num();
1313 Объявляет — const int32 PayloadMapNum = PayloadToInfo.Num();
1314 Объявляет — const int32 PayloadMapCapacity = PayloadToInfo.Capacity();
1315 Объявляет — const uint64 PayloadAllocsize = (uint64)PayloadToInfo.GetAllocatedSize();
1316 Объявляет — const float AvgDepth = ElementsNum > 0 ? (float)ElemData.DepthTotal / (float)ElementsNum : 0.0f;
1318 Вызывает Ar.Logf(ELogVerbosity::Log, TEXT("\t\tContains %d elements"), ElementsNum)
1319 Вызывает Ar.Logf(ELogVerbosity::Log, TEXT("\t\tMax depth is %d"), ElemData.MaxDepth)
1320 Вызывает Ar.Logf(ELogVerbosity::Log, TEXT("\t\tAvg depth is %.3f"), AvgDepth)
1321 Вызывает Ar.Logf(ELogVerbosity::Log, TEXT("\t\tDirty element count is %d"), ElemData.DirtyElementCount)
1322 Вызывает Ar.Logf(ELogVerbosity::Log, TEXT("\t\tPayload container size is %d elements"), PayloadMapNum)
1323 Вызывает Ar.Logf(ELogVerbosity::Log, TEXT("\t\tPayload container capacity is %d elements"), PayloadMapCapacity)
1324 Вызывает Ar.Logf(ELogVerbosity::Log, TEXT("\t\tAllocated size of payload container is %u bytes (%u per tree element)"), PayloadAllocsize, ElementsNum > 0 ? PayloadAllocsize / (uint32)ElementsNum : 0)
1326 Если (DirtyElementTree)
1328   Вызывает Ar.Logf(ELogVerbosity::Log, TEXT(""))
1329   Вызывает Ar.Logf(ELogVerbosity::Log, TEXT("\t\tDirty Tree:"))
1330   Вызывает DirtyElementTree->DumpStatsTo(Ar)
```

<a id="sym-1401411"></a>

## Chaos::TAABBTree::AllocateInternalNode

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 1335 · function

```
int32 Chaos::TAABBTree::AllocateInternalNode()
```

AST · строки 1335–1354

```
1337 Объявляет — int32 AllocatedNodeIdx = FirstFreeInternalNode;
1338 Если (FirstFreeInternalNode != INDEX_NONE)
1341   Записывает в FirstFreeInternalNode значение Nodes[FirstFreeInternalNode].ChildrenNodes[1]
1343 Иначе
1346   Записывает в AllocatedNodeIdx значение Nodes.AddUninitialized(1)
1346   Операция — ;
1347   Записывает в Nodes[AllocatedNodeIdx].bLeaf значение false
1349 Если (UNLIKELY(!ensure(Nodes[AllocatedNodeIdx].bLeaf == false)))
1351   Вызывает UE_LOGF(LogChaos, Warning, "AABBTree: Allocated internal node is a leaf")
1353 Возвращает AllocatedNodeIdx
```

<a id="sym-1401412"></a>

## Chaos::TAABBTree::AllocateLeafNodeAndLeaf

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 1363 · function

```
NodeAndLeafIndices Chaos::TAABBTree::AllocateLeafNodeAndLeaf(const TPayloadType & Payload,const TAABB<T,3> & NewBounds)
```

AST · строки 1363–1402

```
1365 Объявляет — int32 AllocatedNodeIdx = FirstFreeLeafNode;
1366 Объявляет — int32 LeafIndex;
1367 Если (FirstFreeLeafNode != INDEX_NONE)
1369   Записывает в FirstFreeLeafNode значение Nodes[FirstFreeLeafNode].ChildrenNodes[1]
1370   Записывает в LeafIndex значение Nodes[AllocatedNodeIdx].ChildrenNodes[0]
1371   Объявляет — FElement NewElement{ Payload, NewBounds };
1372   Вызывает Leaves[LeafIndex].AddElement(NewElement)
1373   Вызывает Leaves[LeafIndex].RecomputeBounds(bDynamicTree)
1375 Иначе
1377   Записывает в LeafIndex значение Leaves.Num()
1380   Записывает в AllocatedNodeIdx значение Nodes.AddUninitialized(1)
1381   Записывает в Nodes[AllocatedNodeIdx].ChildrenNodes[0] значение LeafIndex
1382   Записывает в Nodes[AllocatedNodeIdx].bLeaf значение true
1384   Объявляет — FElement NewElement{ Payload, NewBounds };
1385   Объявляет — TArray<FElement> SingleElementArray;
1386   Вызывает SingleElementArray.Add(NewElement)
1387   Вызывает Leaves.Add(TLeafType{ SingleElementArray })
1391 Объявляет — TAABB<T, 3> ExpandedBounds = NewBounds;
1392 Вызывает ExpandedBounds.Thicken(FAABBTreeCVars::DynamicTreeBoundingBoxPadding)
1393 Записывает в Nodes[AllocatedNodeIdx].ChildrenBounds[0] значение ExpandedBounds
1395 Записывает в Nodes[AllocatedNodeIdx].ParentNode значение INDEX_NONE
1396 Если (UNLIKELY(!ensure(Nodes[AllocatedNodeIdx].bLeaf == true)))
1398   Вызывает UE_LOGF(LogChaos, Warning, "AABBTree: Allocated leaf node is not a leaf")
1401 Возвращает NodeAndLeafIndices{ AllocatedNodeIdx , LeafIndex }
```

<a id="sym-1401413"></a>

## Chaos::TAABBTree::DeAllocateInternalNode

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 1404 · function

```
void Chaos::TAABBTree::DeAllocateInternalNode(int32 NodeIdx)
```

AST · строки 1404–1412

```
1406 Записывает в Nodes[NodeIdx].ChildrenNodes[1] значение FirstFreeInternalNode
1407 Записывает в FirstFreeInternalNode значение NodeIdx
1408 Если (UNLIKELY(!ensure(Nodes[NodeIdx].bLeaf == false)))
1410   Вызывает UE_LOGF(LogChaos, Warning, "AABBTree: Deallocated Internal node is a leaf")
```

<a id="sym-1401414"></a>

## Chaos::TAABBTree::DeAllocateLeafNode

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 1414 · function

```
void Chaos::TAABBTree::DeAllocateLeafNode(int32 NodeIdx)
```

AST · строки 1414–1425

```
1417 Вызывает Leaves[Nodes[NodeIdx].ChildrenNodes[0]].Reset()
1419 Записывает в Nodes[NodeIdx].ChildrenNodes[1] значение FirstFreeLeafNode
1420 Записывает в FirstFreeLeafNode значение NodeIdx
1421 Если (UNLIKELY(!ensure(Nodes[NodeIdx].bLeaf == true)))
1423   Вызывает UE_LOGF(LogChaos, Warning, "AABBTree: Deallocated Leaf node is not a leaf")
```

<a id="sym-1401415"></a>

## Chaos::TAABBTree::WhichChildAmI

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 1428 · function

```
int32 Chaos::TAABBTree::WhichChildAmI(int32 NodeIdx)
```

AST · строки 1428–1445

```
1430 Вызывает check(NodeIdx != INDEX_NONE)
1431 Объявляет — int32 ParentIdx = Nodes[NodeIdx].ParentNode;
1432 Вызывает check(ParentIdx != INDEX_NONE)
1433 Если (Nodes[ParentIdx].ChildrenNodes[0] == NodeIdx)
1435   Возвращает 0
1437 Иначе
1439   Если (UNLIKELY(!ensure(Nodes[ParentIdx].ChildrenNodes[1] == NodeIdx)))
1441     Вызывает UE_LOGF(LogChaos, Warning, "AABBTree: Child node not found")
1443   Возвращает 1
```

<a id="sym-1401416"></a>

## Chaos::TAABBTree::GetSiblingIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 1448 · function

```
int32 Chaos::TAABBTree::GetSiblingIndex(int32 NodeIdx)
```

AST · строки 1448–1451

```
1450 Возвращает (WhichChildAmI(NodeIdx) ^ 1)
```

<a id="sym-1401417"></a>

## Chaos::TAABBTree::FindBestSibling

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 1454 · function

```
int32 Chaos::TAABBTree::FindBestSibling(const TAABB<T,3> & InNewBounds,bool & bOutAddToLeaf)
```

AST · строки 1454–1539

```
1456 Записывает в bOutAddToLeaf значение false
1458 Объявляет — TAABB<T, 3> NewBounds = InNewBounds;
1459 Вызывает NewBounds.Thicken(FAABBTreeCVars::DynamicTreeBoundingBoxPadding)
1460 Объявляет — const FReal NewBoundsArea = NewBounds.GetArea();
1463 Вызывает PriorityQ.Reset()
1465 Объявляет — int32 QIndex = 0;
1468 Объявляет — FNode& RNode = Nodes[RootNode];
1469 Объявляет — TAABB<T, 3> WorkingAABB{ NewBounds };
1470 Вызывает WorkingAABB.GrowToInclude(RNode.ChildrenBounds[0])
1471 Если (!RNode.bLeaf)
1473   Вызывает WorkingAABB.GrowToInclude(RNode.ChildrenBounds[1])
1476 Объявляет — int32 BestSiblingIdx = RootNode;
1477 Объявляет — FReal BestCost = WorkingAABB.GetArea();
1478 Вызывает PriorityQ.Emplace(RNode, RootNode, 0.0f)
1480 Цикл с условием — while (PriorityQ.Num() - QIndex)
1483   Объявляет — const FNodeIndexAndCost NodeAndCost = PriorityQ[QIndex];
1484   Объявляет — FNode& TestNode = NodeAndCost.template Get<0>();
1485   Объявляет — const FReal SumDeltaCost = NodeAndCost.template Get<2>();
1486   Операция — QIndex++
1489   Объявляет — bool bAddToLeaf = false;
1490   Записывает в WorkingAABB значение TestNode.ChildrenBounds[0]
1491   Если (!TestNode.bLeaf)
1493     Вызывает WorkingAABB.GrowToInclude(TestNode.ChildrenBounds[1])
1495   Иначе
1497     Объявляет — int32 LeafIdx = TestNode.ChildrenNodes[0];
1498     Записывает в bAddToLeaf значение Leaves[LeafIdx].GetElementCount() < FAABBTreeCVars::DynamicTreeLeafCapacity
1501   Объявляет — const FReal TestSiblingArea = WorkingAABB.GetArea();
1503   Вызывает WorkingAABB.GrowToInclude(NewBounds)
1505   Объявляет — const FReal NewPotentialNodeArea = WorkingAABB.GetArea();
1506   Объявляет — const FReal CostForChoosingNode = NewPotentialNodeArea + SumDeltaCost;
1508   Если (bAddToLeaf)
1515   Объявляет — const FReal NewDeltaCost = NewPotentialNodeArea - TestSiblingArea;
1517   Если (CostForChoosingNode < BestCost)
1519     Записывает в BestCost значение CostForChoosingNode
1520     Записывает в BestSiblingIdx значение NodeAndCost.template Get<1>()
1521     Записывает в bOutAddToLeaf значение bAddToLeaf
1525   Объявляет — const FReal NewCost = NewDeltaCost + SumDeltaCost;
1526   Объявляет — const FReal ChildCostLowerBound = NewBoundsArea + NewCost;
1528   Если (!TestNode.bLeaf && ChildCostLowerBound < BestCost)
1531     Вызывает PriorityQ.Reserve(PriorityQ.Num() + 2)
1532     Вызывает PriorityQ.Emplace(Nodes[TestNode.ChildrenNodes[0]], TestNode.ChildrenNodes[0], NewCost)
1533     Вызывает PriorityQ.Emplace(Nodes[TestNode.ChildrenNodes[1]], TestNode.ChildrenNodes[1], NewCost)
1538 Возвращает BestSiblingIdx
```

<a id="sym-1401418"></a>

## Chaos::TAABBTree::RotateNode

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 1543 · function

```
void Chaos::TAABBTree::RotateNode(uint32 NodeIdx,bool debugAssert=false)
```

AST · строки 1543–1623

```
1545 Объявляет — int32 BestGrandChildToSwap = INDEX_NONE;
1546 Объявляет — int32 BestAuntToSwap = INDEX_NONE;
1547 Объявляет — FReal BestDeltaCost = 0.0f;
1549 Вызывает check(!Nodes[NodeIdx].bLeaf)
1551 Цикл — for (uint32 AuntLocalIdx = 0; AuntLocalIdx < 2; AuntLocalIdx++)
1553   Объявляет — int32 Aunt = Nodes[NodeIdx].ChildrenNodes[AuntLocalIdx];
1554   Объявляет — int32 Mother = Nodes[NodeIdx].ChildrenNodes[AuntLocalIdx ^ 1];
1555   Если (Nodes[Mother].bLeaf)
1557     Переходит к следующей итерации — continue;
1559   Перебор — for (int32 GrandChild : Nodes[Mother].ChildrenNodes)
1562     Объявляет — TAABB<T, 3> NewMotherAABB{ Nodes[NodeIdx].ChildrenBounds[AuntLocalIdx]};
1563     Вызывает NewMotherAABB.GrowToInclude(Nodes[Mother].ChildrenBounds[GetSiblingIndex(GrandChild)])
1564     Объявляет — FReal MotherCostWithoutRotation = Nodes[NodeIdx].ChildrenBounds[AuntLocalIdx ^ 1].GetArea();
1565     Объявляет — FReal MotherCostWithRotation = NewMotherAABB.GetArea();
1566     Объявляет — FReal DeltaCost = MotherCostWithRotation - MotherCostWithoutRotation;
1568     Если (DeltaCost < BestDeltaCost)
1570       Записывает в BestDeltaCost значение DeltaCost
1571       Записывает в BestAuntToSwap значение Aunt
1572       Записывает в BestGrandChildToSwap значение GrandChild
1579 Если (BestGrandChildToSwap != INDEX_NONE)
1581   Вызывает check(BestAuntToSwap != INDEX_NONE)
1582   Если (debugAssert)
1584     Вызывает check(false)
1587   Объявляет — int32 AuntLocalChildIdx = WhichChildAmI(BestAuntToSwap);
1588   Объявляет — int32 GrandChildLocalChildIdx = WhichChildAmI(BestGrandChildToSwap);
1590   Объявляет — int32 MotherOfBestGrandChild = Nodes[BestGrandChildToSwap].ParentNode;
1592   Если (UNLIKELY(!ensure(BestGrandChildToSwap != NodeIdx)))
1594     Вызывает UE_LOGF(LogChaos, Warning, "AABBTree: 1: Rotate Node loop detected")
1595     Завершает вызов без значения
1598   Если (UNLIKELY(!ensure(BestAuntToSwap != MotherOfBestGrandChild)))
1601     Вызывает UE_LOGF(LogChaos, Warning, "AABBTree: 2: Rotate Node loop detected")
1602     Завершает вызов без значения
1606   Записывает в Nodes[NodeIdx].ChildrenNodes[AuntLocalChildIdx] значение BestGrandChildToSwap
1609   Записывает в Nodes[BestGrandChildToSwap].ParentNode значение NodeIdx
1612   Записывает в Nodes[BestAuntToSwap].ParentNode значение MotherOfBestGrandChild
1614   Записывает в Nodes[MotherOfBestGrandChild].ChildrenNodes[GrandChildLocalChildIdx] значение BestAuntToSwap
1616   Объявляет — TAABB<T, 3> AuntAABB = Nodes[NodeIdx].ChildrenBounds[AuntLocalChildIdx];
1617   Записывает в Nodes[NodeIdx].ChildrenBounds[AuntLocalChildIdx] значение Nodes[MotherOfBestGrandChild].ChildrenBounds[GrandChildLocalChildIdx]
1618   Записывает в Nodes[MotherOfBestGrandChild].ChildrenBounds[GrandChildLocalChildIdx] значение AuntAABB
1620   Записывает в Nodes[NodeIdx].ChildrenBounds[AuntLocalChildIdx ^ 1] значение Nodes[MotherOfBestGrandChild].ChildrenBounds[0]
1621   Вызывает Nodes[NodeIdx].ChildrenBounds[AuntLocalChildIdx ^ 1].GrowToInclude(Nodes[MotherOfBestGrandChild].ChildrenBounds[1])
```

<a id="sym-1401419"></a>

## Chaos::TAABBTree::InsertLeaf

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 1626 · function

```
NodeAndLeafIndices Chaos::TAABBTree::InsertLeaf(const TPayloadType & Payload,const TAABB<T,3> & NewBounds)
```

AST · строки 1626–1703

```
1636 Если (RootNode == INDEX_NONE)
1638   Объявляет — NodeAndLeafIndices NewIndices = AllocateLeafNodeAndLeaf(Payload, NewBounds);
1639   Записывает в RootNode значение NewIndices.NodeIdx
1640   Возвращает NewIndices
1644 Объявляет — bool bAddToLeaf;
1645 Объявляет — int32 BestSibling = FindBestSibling(NewBounds, bAddToLeaf);
1647 Если (bAddToLeaf)
1649   Объявляет — const int32 LeafIdx = Nodes[BestSibling].ChildrenNodes[0];
1650   Вызывает Leaves[LeafIdx].AddElement(TPayloadBoundsElement<TPayloadType, T>{Payload, NewBounds})
1651   Вызывает Leaves[LeafIdx].RecomputeBounds(bDynamicTree)
1652   Объявляет — TAABB<T, 3> ExpandedBounds = Leaves[LeafIdx].GetBounds();
1653   Вызывает ExpandedBounds.Thicken(FAABBTreeCVars::DynamicTreeBoundingBoxPadding)
1654   Записывает в Nodes[BestSibling].ChildrenBounds[0] значение ExpandedBounds
1655   Вызывает UpdateAncestorBounds(BestSibling, true)
1656   Возвращает NodeAndLeafIndices{ BestSibling , LeafIdx }
1659 Объявляет — const NodeAndLeafIndices NewLeafIndices = AllocateLeafNodeAndLeaf(Payload, NewBounds);
1662 Объявляет — const int32 OldParent = Nodes[BestSibling].ParentNode;
1663 Объявляет — const int32 NewParent = AllocateInternalNode();
1664 Объявляет — FNode& NewParentNode = Nodes[NewParent];
1665 Если (UNLIKELY(!ensure(NewParent != OldParent)))
1667   Вызывает UE_LOGF(LogChaos, Warning, "AABBTree: 1: Insert leaf loop detected")
1669 Записывает в NewParentNode.ParentNode значение OldParent
1670 Записывает в NewParentNode.ChildrenNodes[0] значение BestSibling
1671 Записывает в NewParentNode.ChildrenNodes[1] значение NewLeafIndices.NodeIdx
1672 Записывает в NewParentNode.ChildrenBounds[0] значение Nodes[BestSibling].ChildrenBounds[0]
1673 Если (!Nodes[BestSibling].bLeaf)
1675   Вызывает NewParentNode.ChildrenBounds[0].GrowToInclude(Nodes[BestSibling].ChildrenBounds[1])
1677 Записывает в NewParentNode.ChildrenBounds[1] значение Nodes[NewLeafIndices.NodeIdx].ChildrenBounds[0]
1679 Если (OldParent != INDEX_NONE)
1681   Объявляет — const int32 ChildIdx = WhichChildAmI(BestSibling);
1682   Записывает в Nodes[OldParent].ChildrenNodes[ChildIdx] значение NewParent
1684 Иначе
1686   Записывает в RootNode значение NewParent
1689 Если (UNLIKELY(!ensure(BestSibling != NewParent)))
1691   Вызывает UE_LOGF(LogChaos, Warning, "AABBTree: 2: Insert leaf loop detected")
1693 Записывает в Nodes[BestSibling].ParentNode значение NewParent
1694 Если (UNLIKELY(!ensure(NewLeafIndices.NodeIdx != NewParent)))
1696   Вызывает UE_LOGF(LogChaos, Warning, "AABBTree: 3: Insert leaf loop detected")
1698 Записывает в Nodes[NewLeafIndices.NodeIdx].ParentNode значение NewParent
1700 Вызывает UpdateAncestorBounds(NewParent, true)
1702 Возвращает NewLeafIndices
```

<a id="sym-1401420"></a>

## Chaos::TAABBTree::UpdateAncestorBounds

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 1705 · function

```
void Chaos::TAABBTree::UpdateAncestorBounds(int32 NodeIdx,bool bDoRotation=false)
```

AST · строки 1705–1739

```
1707 Объявляет — int32 CurrentNodeIdx = NodeIdx;
1708 Объявляет — int32 ParentNodeIdx = Nodes[NodeIdx].ParentNode;
1716 Цикл с условием — while (ParentNodeIdx != INDEX_NONE)
1718   Если (UNLIKELY(!ensure(CurrentNodeIdx != ParentNodeIdx)))
1720     Вызывает UE_LOGF(LogChaos, Warning, "AABBTree: 1: UpdateAncestorBounds loop detected")
1721     Вызывает check(false)
1722     Завершает вызов без значения
1724   Объявляет — int32 ChildIndex = WhichChildAmI(CurrentNodeIdx);
1725   Записывает в Nodes[ParentNodeIdx].ChildrenBounds[ChildIndex] значение Nodes[CurrentNodeIdx].ChildrenBounds[0]
1726   Если (!Nodes[CurrentNodeIdx].bLeaf)
1728     Вызывает Nodes[ParentNodeIdx].ChildrenBounds[ChildIndex].GrowToInclude(Nodes[CurrentNodeIdx].ChildrenBounds[1])
1731   Если (bDoRotation)
1733     Вызывает RotateNode(ParentNodeIdx)
1736   Записывает в CurrentNodeIdx значение ParentNodeIdx
1737   Записывает в ParentNodeIdx значение Nodes[CurrentNodeIdx].ParentNode
```

<a id="sym-1401421"></a>

## Chaos::TAABBTree::RemoveLeafNode

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 1741 · function

```
void Chaos::TAABBTree::RemoveLeafNode(int32 LeafNodeIdx,const TPayloadType & Payload)
```

AST · строки 1741–1798

```
1743 Если (UNLIKELY(!ensure(Nodes[LeafNodeIdx].bLeaf == true)))
1745   Вызывает UE_LOGF(LogChaos, Warning, "AABBTree: RemoveLeafNode on node that is not a leaf")
1749 Объявляет — int32 LeafIdx = Nodes[LeafNodeIdx].ChildrenNodes[0];
1751 Если (Leaves[LeafIdx].GetElementCount() > 1)
1753   Вызывает Leaves[LeafIdx].RemoveElement(Payload)
1754   Вызывает Leaves[LeafIdx].RecomputeBounds(bDynamicTree)
1755   Объявляет — TAABB<T, 3> ExpandedBounds = Leaves[LeafIdx].GetBounds();
1756   Вызывает ExpandedBounds.Thicken(FAABBTreeCVars::DynamicTreeBoundingBoxPadding)
1757   Записывает в Nodes[LeafNodeIdx].ChildrenBounds[0] значение ExpandedBounds
1758   Вызывает UpdateAncestorBounds(LeafNodeIdx)
1759   Завершает вызов без значения
1761 Иначе
1763   Вызывает Leaves[LeafIdx].RemoveElement(Payload)
1766 Объявляет — int32 ParentNodeIdx = Nodes[LeafNodeIdx].ParentNode;
1768 Если (ParentNodeIdx != INDEX_NONE)
1770   Объявляет — int32 GrandParentNodeIdx = Nodes[ParentNodeIdx].ParentNode;
1771   Объявляет — int32 SiblingNodeLocalIdx = GetSiblingIndex(LeafNodeIdx);
1772   Объявляет — int32 SiblingNodeIdx = Nodes[ParentNodeIdx].ChildrenNodes[SiblingNodeLocalIdx];
1774   Если (GrandParentNodeIdx != INDEX_NONE)
1776     Объявляет — int32 ChildLocalIdx = WhichChildAmI(ParentNodeIdx);
1777     Записывает в Nodes[GrandParentNodeIdx].ChildrenNodes[ChildLocalIdx] значение SiblingNodeIdx
1779   Иначе
1781     Записывает в RootNode значение SiblingNodeIdx
1784   Если (UNLIKELY(!ensure(SiblingNodeIdx != GrandParentNodeIdx)))
1786     Вызывает UE_LOGF(LogChaos, Warning, "AABBTree: RemoveLeafNode loop detected")
1789   Записывает в Nodes[SiblingNodeIdx].ParentNode значение GrandParentNodeIdx
1790   Вызывает UpdateAncestorBounds(SiblingNodeIdx)
1791   Вызывает DeAllocateInternalNode(ParentNodeIdx)
1793 Иначе
1795   Записывает в RootNode значение INDEX_NONE
1797 Вызывает DeAllocateLeafNode(LeafNodeIdx)
```

<a id="sym-1401422"></a>

## Chaos::TAABBTree::RemoveElement

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 1800 · function

```
bool Chaos::TAABBTree::RemoveElement(const TPayloadType & Payload)
```

AST · строки 1800–1863

```
1802 Если (UNLIKELY(!ensure(bModifyingTreeMultiThreadingFastCheck == false)))
1804   Вызывает UE_LOGF(LogChaos, Warning, "AABBTree: RemoveElement unsafe updated from multiple threads detected")
1806 Записывает в bModifyingTreeMultiThreadingFastCheck значение true
1807 Если (ensure(bMutable))
1809   Если (FAABBTreePayloadInfo* PayloadInfo = PayloadToInfo.Find(Payload))
1811     Если (PayloadInfo->GlobalPayloadIdx != INDEX_NONE)
1813       Вызывает ensure(PayloadInfo->DirtyPayloadIdx == INDEX_NONE)
1814       Вызывает ensure(PayloadInfo->DirtyGridOverflowIdx == INDEX_NONE)
1815       Вызывает ensure(PayloadInfo->LeafIdx == INDEX_NONE)
1816       Если (PayloadInfo->GlobalPayloadIdx + 1 < GlobalPayloads.Num())
1818         Объявляет — auto LastGlobalPayload = GlobalPayloads.Last().Payload;
1819         Записывает в PayloadToInfo.FindChecked(LastGlobalPayload).GlobalPayloadIdx значение PayloadInfo->GlobalPayloadIdx
1821       Вызывает GlobalPayloads.RemoveAtSwap(PayloadInfo->GlobalPayloadIdx)
1823     Иначе
1823       Если (PayloadInfo->DirtyPayloadIdx != INDEX_NONE)
1825         Если (DirtyElementTree != nullptr)
1827           Вызывает DirtyElementTree->RemoveLeafNode(PayloadInfo->DirtyPayloadIdx, Payload)
1829         Иначе
1829           Если (DirtyElementGridEnabled())
1831             Вызывает DeleteDirtyParticleEverywhere(PayloadInfo->DirtyPayloadIdx, PayloadInfo->DirtyGridOverflowIdx)
1833           Иначе
1835             Если (PayloadInfo->DirtyPayloadIdx + 1 < DirtyElements.Num())
1837               Объявляет — auto LastDirtyPayload = DirtyElements.Last().Payload;
1838               Записывает в PayloadToInfo.FindChecked(LastDirtyPayload).DirtyPayloadIdx значение PayloadInfo->DirtyPayloadIdx
1840             Вызывает DirtyElements.RemoveAtSwap(PayloadInfo->DirtyPayloadIdx)
1843       Иначе
1843         Если (ensure(PayloadInfo->LeafIdx != INDEX_NONE))
1845           Если (bDynamicTree)
1847             Вызывает RemoveLeafNode(PayloadInfo->NodeIdx, Payload)
1849           Иначе
1851             Вызывает Leaves[PayloadInfo->LeafIdx].RemoveElement(Payload)
1855     Вызывает PayloadToInfo.Remove(Payload)
1856     Записывает в bShouldRebuild значение true
1857     Записывает в bModifyingTreeMultiThreadingFastCheck значение false
1858     Возвращает true
1861 Записывает в bModifyingTreeMultiThreadingFastCheck значение false
1862 Возвращает false
```

<a id="sym-1401423"></a>

## Chaos::TAABBTree::NeedUpdateElement

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 1867 · function

```
bool Chaos::TAABBTree::NeedUpdateElement(const TPayloadType & Payload,const TAABB<T,3> & NewBounds)
```

AST · строки 1867–1886

```
1869 Вызывает ensure(bMutable)
1870 Объявляет — FAABBTreePayloadInfo* PayloadInfo = PayloadToInfo.Find(Payload);
1871 Если (PayloadInfo && bDynamicTree)
1873   Если (PayloadInfo->LeafIdx != INDEX_NONE)
1876     Объявляет — const TAABB<T, 3>& LeafNodeBounds = Nodes[PayloadInfo->NodeIdx].ChildrenBounds[0];
1877     Если (LeafNodeBounds.Contains(NewBounds.Min()) && LeafNodeBounds.Contains(NewBounds.Max()))
1880       Вызывает Leaves[PayloadInfo->LeafIdx].UpdateElementWithoutDirty(Payload, NewBounds)
1881       Возвращает false
1885 Возвращает true
```

<a id="sym-1401424"></a>

## Chaos::TAABBTree::UpdateElement

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 1889 · function

```
bool Chaos::TAABBTree::UpdateElement(const TPayloadType & Payload,const TAABB<T,3> & NewBounds,bool bInHasBounds)
```

AST · строки 1889–2125

```
1891 Если (UNLIKELY(!ensure(bModifyingTreeMultiThreadingFastCheck == false)))
1893   Вызывает UE_LOGF(LogChaos, Warning, "AABBTree: UpdateElement unsafe updated from multiple threads detected")
1895 Записывает в bModifyingTreeMultiThreadingFastCheck значение true
1896 Ветка препроцессора — #if !WITH_EDITOR
1902 Объявляет — bool bHasBounds = bInHasBounds;
1904 Если (bHasBounds && ValidateBounds(NewBounds) == false)
1906   Записывает в bHasBounds значение false
1907   Объявляет — TSharedPtr<FString, ESPMode::ThreadSafe> DebugName;
1908   Ветка препроцессора — #if CHAOS_DEBUG_NAME
1909     Если (std::is_same_v<TPayloadType, FAccelerationStructureHandle>)
1911       Если (IsInPhysicsThreadContext())
1913         Если (const FGeometryParticleHandle* Particle = Payload.GetGeometryParticleHandle_PhysicsThread())
1915           Записывает в DebugName значение Particle->DebugName()
1918       Иначе
1920         Если (const FGeometryParticle* Particle = Payload.GetExternalGeometryParticle_ExternalThread())
1922           Записывает в DebugName значение Particle->DebugName()
1927   Вызывает UE_LOGF(LogChaos, Warning, "AABBTree encountered invalid bounds. Min: %ls Max: %ls Name: %ls" , *NewBounds.Min().ToString() , *NewBounds.Max().ToString() , DebugName.IsValid() ? **DebugName : TEXT("<Unknown>"))
1932 Объявляет — bool bElementExisted = true;
1933 Если (ensure(bMutable))
1935   Объявляет — FAABBTreePayloadInfo* PayloadInfo = PayloadToInfo.Find(Payload);
1936   Если (PayloadInfo)
1938     Если (PayloadInfo->LeafIdx != INDEX_NONE)
1941       Если (bHasBounds)
1943         Если (bDynamicTree)
1946           Объявляет — const TAABB<T, 3>& LeafNodeBounds = Nodes[PayloadInfo->NodeIdx].ChildrenBounds[0];
1947           Если (LeafNodeBounds.Contains(NewBounds.Min()) && LeafNodeBounds.Contains(NewBounds.Max()))
1950             Вызывает Leaves[PayloadInfo->LeafIdx].UpdateElement(Payload, NewBounds, bHasBounds)
1951             Записывает в bModifyingTreeMultiThreadingFastCheck значение false
1952             Возвращает bElementExisted
1955         Иначе
1957           Объявляет — const TAABB<T, 3>& LeafBounds = Leaves[PayloadInfo->LeafIdx].GetBounds();
1958           Если (LeafBounds.Contains(NewBounds.Min()) && LeafBounds.Contains(NewBounds.Max()))
1961             Вызывает Leaves[PayloadInfo->LeafIdx].UpdateElement(Payload, NewBounds, bHasBounds)
1962             Записывает в bModifyingTreeMultiThreadingFastCheck значение false
1963             Возвращает bElementExisted
1970       Если (bDynamicTree)
1972         Вызывает RemoveLeafNode(PayloadInfo->NodeIdx, Payload)
1973         Записывает в PayloadInfo->LeafIdx значение INDEX_NONE
1974         Записывает в PayloadInfo->NodeIdx значение INDEX_NONE
1976       Иначе
1978         Вызывает Leaves[PayloadInfo->LeafIdx].RemoveElement(Payload)
1979         Записывает в PayloadInfo->LeafIdx значение INDEX_NONE
1983   Иначе
1985     Записывает в bElementExisted значение false
1986     Записывает в PayloadInfo значение &PayloadToInfo.Add(Payload)
1989   Записывает в bShouldRebuild значение true
1991   Объявляет — bool bTooBig = false;
1992   Если (bHasBounds)
1994     Если (NewBounds.Extents().Max() > MaxPayloadBounds)
1996       Записывает в bTooBig значение true
1997       Записывает в bHasBounds значение false
2001   Если (bHasBounds)
2003     Если (PayloadInfo->DirtyPayloadIdx == INDEX_NONE)
2005       Если (bDynamicTree)
2007         Объявляет — NodeAndLeafIndices Indices = InsertLeaf(Payload, NewBounds);
2008         Записывает в PayloadInfo->NodeIdx значение Indices.NodeIdx
2009         Записывает в PayloadInfo->LeafIdx значение Indices.LeafIdx
2011       Иначе
2013         Если (DirtyElementTree)
2016           Записывает в PayloadInfo->DirtyPayloadIdx значение DirtyElementTree->InsertLeaf(Payload, NewBounds).NodeIdx
2018         Иначе
2020           Записывает в PayloadInfo->DirtyPayloadIdx значение DirtyElements.Add(FElement{ Payload, NewBounds })
2022           Если (DirtyElementGridEnabled())
2024             Записывает в PayloadInfo->DirtyGridOverflowIdx значение AddDirtyElementToGrid(NewBounds, PayloadInfo->DirtyPayloadIdx)
2029     Иначе
2031       Объявляет — const int32 DirtyElementIndex = PayloadInfo->DirtyPayloadIdx;
2032       Если (DirtyElementTree)
2035         Объявляет — const TAABB<T, 3>& LeafNodeBounds = DirtyElementTree->Nodes[DirtyElementIndex].ChildrenBounds[0];
2036         Если (LeafNodeBounds.Contains(NewBounds.Min()) && LeafNodeBounds.Contains(NewBounds.Max()))
2039           Объявляет — const int32 DirtyLeafIndex = DirtyElementTree->Nodes[DirtyElementIndex].ChildrenNodes[0];
2040           Вызывает DirtyElementTree->Leaves[DirtyLeafIndex].UpdateElement(Payload, NewBounds, bHasBounds)
2041           Вызывает DirtyElementTree->Leaves[DirtyLeafIndex].RecomputeBounds(bDynamicTree)
2043         Иначе
2046           Вызывает DirtyElementTree->RemoveLeafNode(DirtyElementIndex, Payload)
2047           Записывает в PayloadInfo->DirtyPayloadIdx значение DirtyElementTree->InsertLeaf(Payload, NewBounds).NodeIdx
2050       Иначе
2052         Если (DirtyElementGridEnabled())
2055           Записывает в PayloadInfo->DirtyGridOverflowIdx значение UpdateDirtyElementInGrid(NewBounds, DirtyElementIndex, PayloadInfo->DirtyGridOverflowIdx)
2057         Записывает в DirtyElements[DirtyElementIndex].Bounds значение NewBounds
2058         Вызывает UpdateElementHelper(DirtyElements[DirtyElementIndex].Payload, Payload)
2063     Если (PayloadInfo->GlobalPayloadIdx != INDEX_NONE)
2065       Если (PayloadInfo->GlobalPayloadIdx + 1 < GlobalPayloads.Num())
2067         Объявляет — auto LastGlobalPayload = GlobalPayloads.Last().Payload;
2068         Записывает в PayloadToInfo.FindChecked(LastGlobalPayload).GlobalPayloadIdx значение PayloadInfo->GlobalPayloadIdx
2070       Вызывает GlobalPayloads.RemoveAtSwap(PayloadInfo->GlobalPayloadIdx)
2072       Записывает в PayloadInfo->GlobalPayloadIdx значение INDEX_NONE
2075   Иначе
2077     Объявляет — TAABB<T, 3> GlobalBounds = bTooBig ? NewBounds : TAABB<T, 3>(TVec3<T>(TNumericLimits<T>::Lowest()), TVec3<T>(TNumericLimits<T>::Max()));
2078     Если (PayloadInfo->GlobalPayloadIdx == INDEX_NONE)
2080       Записывает в PayloadInfo->GlobalPayloadIdx значение GlobalPayloads.Add(FElement{ Payload, GlobalBounds })
2082     Иначе
2084       Записывает в GlobalPayloads[PayloadInfo->GlobalPayloadIdx].Bounds значение GlobalBounds
2085       Вызывает UpdateElementHelper(GlobalPayloads[PayloadInfo->GlobalPayloadIdx].Payload, Payload)
2089     Если (PayloadInfo->DirtyPayloadIdx != INDEX_NONE)
2091       Если (DirtyElementTree)
2093         Вызывает DirtyElementTree->RemoveLeafNode(PayloadInfo->DirtyPayloadIdx, Payload)
2095       Иначе
2097         Если (DirtyElementGridEnabled())
2099           Вызывает DeleteDirtyParticleEverywhere(PayloadInfo->DirtyPayloadIdx, PayloadInfo->DirtyGridOverflowIdx)
2101         Иначе
2103           Если (PayloadInfo->DirtyPayloadIdx + 1 < DirtyElements.Num())
2105             Объявляет — auto LastDirtyPayload = DirtyElements.Last().Payload;
2106             Записывает в PayloadToInfo.FindChecked(LastDirtyPayload).DirtyPayloadIdx значение PayloadInfo->DirtyPayloadIdx
2108           Вызывает DirtyElements.RemoveAtSwap(PayloadInfo->DirtyPayloadIdx)
2112       Записывает в PayloadInfo->DirtyPayloadIdx значение INDEX_NONE
2113       Записывает в PayloadInfo->DirtyGridOverflowIdx значение INDEX_NONE
2118 Если (!DirtyElementTree && !bDynamicTree && DirtyElements.Num() > MaxDirtyElements)
2120   Вызывает UE_LOGF(LogChaos, Verbose, "Bounding volume exceeded maximum dirty elements (%d dirty of max %d) and is forcing a tree rebuild.", DirtyElements.Num(), MaxDirtyElements)
2121   Вызывает ReoptimizeTree()
2123 Записывает в bModifyingTreeMultiThreadingFastCheck значение false
2124 Возвращает bElementExisted
```

<a id="sym-1401425"></a>

## Chaos::TAABBTree::NumDirtyElements

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 2127 · function

```
int32 Chaos::TAABBTree::NumDirtyElements() const
```

Возвращает результат DirtyElements.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2127–2130

```
2129 Возвращает DirtyElements.Num()
```

<a id="sym-1401426"></a>

## Chaos::TAABBTree::GetAABBTreeStatistics

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 2133 · function

```
const AABBTreeStatistics & Chaos::TAABBTree::GetAABBTreeStatistics()
```

Границы Ctags · строки 2133–2139

```
2136 Записывает в TreeStats.StatNumDirtyElements значение DirtyElements.Num()
2137 Записывает в TreeStats.StatNumGridOverflowElements значение DirtyElementsGridOverflow.Num()
2138 Возвращает TreeStats
```

<a id="sym-1401427"></a>

## Chaos::TAABBTree::GetAABBTreeExpensiveStatistics

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 2141 · function

```
const AABBTreeExpensiveStatistics & Chaos::TAABBTree::GetAABBTreeExpensiveStatistics()
```

Границы Ctags · строки 2141–2157

```
2143 Записывает в TreeExpensiveStats.StatMaxDirtyElements значение DirtyElements.Num()
2144 Записывает в TreeExpensiveStats.StatMaxNumLeaves значение Leaves.Num()
2145 Объявляет — int32 StatMaxLeafSize = 0;
2146 Цикл — for (int LeafIndex = 0; LeafIndex < Leaves.Num(); LeafIndex++)
2148   Объявляет — const TLeafType& Leaf = Leaves[LeafIndex];
2150   Записывает в StatMaxLeafSize значение FMath::Max(StatMaxLeafSize, (int32)Leaf.GetElementCount())
2152 Записывает в TreeExpensiveStats.StatMaxLeafSize значение StatMaxLeafSize
2153 Записывает в TreeExpensiveStats.StatMaxTreeDepth значение (Nodes.Num() == 0) ? 0 : GetSubtreeDepth(0)
2154 Записывает в TreeExpensiveStats.StatGlobalPayloadsSize значение GlobalPayloads.Num()
2156 Возвращает TreeExpensiveStats
```

<a id="sym-1401428"></a>

## Chaos::TAABBTree::GetSubtreeDepth

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 2159 · function

```
const int32 Chaos::TAABBTree::GetSubtreeDepth(const int32 NodeIdx)
```

AST · строки 2159–2170

```
2161 Объявляет — const FNode& Node = Nodes[NodeIdx];
2162 Если (Node.bLeaf)
2164   Возвращает 1
2166 Иначе
2168   Возвращает FMath::Max(GetSubtreeDepth(Node.ChildrenNodes[0]), GetSubtreeDepth(Node.ChildrenNodes[1])) + 1
```

<a id="sym-1401429"></a>

## Chaos::TAABBTree::GlobalObjects

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 2172 · function

```
const TArray<TPayloadBoundsElement<TPayloadType,T>> & Chaos::TAABBTree::GlobalObjects() const
```

Границы Ctags · строки 2172–2175

```
2174 Возвращает GlobalPayloads
```

<a id="sym-1401430"></a>

## Chaos::TAABBTree::ShouldRebuild

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 2178 · function

```
bool Chaos::TAABBTree::ShouldRebuild()
```

Выбирает возвращаемое выражение по условию bDynamicTree. При истинном условии вычисляется false, при ложном — bShouldRebuild.

AST · строки 2178–2178

```
2178 Возвращает bDynamicTree ? false : bShouldRebuild
```

<a id="sym-1401431"></a>

## Chaos::TAABBTree::ClearShouldRebuild

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 2180 · function

```
void Chaos::TAABBTree::ClearShouldRebuild()
```

Выполняет присваивание bShouldRebuild из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2180–2180

```
2180 Записывает в bShouldRebuild значение false
```

<a id="sym-1401432"></a>

## Chaos::TAABBTree::IsTreeDynamic

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 2182 · function

```
bool Chaos::TAABBTree::IsTreeDynamic() const
```

AST · строки 2182–2182

```
2182 Возвращает bDynamicTree
```

<a id="sym-1401433"></a>

## Chaos::TAABBTree::SetTreeToDynamic

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 2183 · function

```
void Chaos::TAABBTree::SetTreeToDynamic()
```

Выполняет присваивание bDynamicTree из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2183–2183

```
2183 Записывает в bDynamicTree значение true
```

<a id="sym-1401434"></a>

## Chaos::TAABBTree::PrepareCopyTimeSliced

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 2185 · function

```
void Chaos::TAABBTree::PrepareCopyTimeSliced(const ISpatialAcceleration<TPayloadType,T,3> & InFrom)
```

AST · строки 2185–2246

```
2187 Вызывает check(this != &InFrom)
2188 Вызывает check(InFrom.GetType() == ESpatialAcceleration::AABBTree)
2189 Объявляет — const TAABBTree& From = static_cast<const TAABBTree&>(InFrom);
2191 Вызывает Reset()
2195 Вызывает ISpatialAcceleration<TPayloadType, T, 3>::DeepAssign(From)
2197 Записывает в DirtyElementGridCellSize значение From.DirtyElementGridCellSize
2198 Записывает в DirtyElementGridCellSizeInv значение From.DirtyElementGridCellSizeInv
2199 Записывает в DirtyElementMaxGridCellQueryCount значение From.DirtyElementMaxGridCellQueryCount
2200 Записывает в DirtyElementMaxPhysicalSizeInCells значение From.DirtyElementMaxPhysicalSizeInCells
2201 Записывает в DirtyElementMaxCellCapacity значение From.DirtyElementMaxCellCapacity
2203 Записывает в MaxChildrenInLeaf значение From.MaxChildrenInLeaf
2204 Записывает в MaxTreeDepth значение From.MaxTreeDepth
2205 Записывает в MaxPayloadBounds значение From.MaxPayloadBounds
2206 Записывает в MaxNumToProcess значение From.MaxNumToProcess
2207 Записывает в NumProcessedThisSlice значение From.NumProcessedThisSlice
2209 Записывает в StartSliceTimeStamp значение From.StartSliceTimeStamp
2211 Записывает в bShouldRebuild значение From.bShouldRebuild
2213 Записывает в RootNode значение From.RootNode
2214 Записывает в FirstFreeInternalNode значение From.FirstFreeInternalNode
2215 Записывает в FirstFreeLeafNode значение From.FirstFreeLeafNode
2219 Вызывает Nodes.Reserve(From.Nodes.Num())
2220 Вызывает Leaves.Reserve(From.Leaves.Num())
2221 Вызывает DirtyElements.Reserve(From.DirtyElements.Num())
2222 Вызывает CellHashToFlatArray.Reserve(From.CellHashToFlatArray.Num())
2223 Вызывает FlattenedCellArrayOfDirtyIndices.Reserve(From.FlattenedCellArrayOfDirtyIndices.Num())
2224 Вызывает DirtyElementsGridOverflow.Reserve(From.DirtyElementsGridOverflow.Num())
2225 Вызывает GlobalPayloads.Reserve(From.GlobalPayloads.Num())
2226 Вызывает PayloadToInfo.Reserve(From.PayloadToInfo.Num())
2227 Вызывает OverlappingLeaves.Reserve(From.OverlappingLeaves.Num())
2228 Вызывает OverlappingOffsets.Reserve(From.OverlappingOffsets.Num())
2229 Вызывает OverlappingPairs.Reserve(From.OverlappingPairs.Num())
2230 Вызывает OverlappingCounts.Reserve(From.OverlappingCounts.Num())
2232 Вызывает this->SetAsyncTimeSlicingComplete(false)
2234 Если (From.DirtyElementTree)
2236   Если (!DirtyElementTree)
2238     Записывает в DirtyElementTree значение TUniquePtr<TAABBTree>(new TAABBTree())
2240   Вызывает DirtyElementTree->PrepareCopyTimeSliced(*(From.DirtyElementTree))
2242 Иначе
2244   Записывает в DirtyElementTree значение nullptr
```

<a id="sym-1401435"></a>

## Chaos::TAABBTree::ProgressCopyTimeSliced

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 2248 · function

```
void Chaos::TAABBTree::ProgressCopyTimeSliced(const ISpatialAcceleration<TPayloadType,T,3> & InFrom,int MaximumBytesToCopy)
```

AST · строки 2248–2363

```
2250 Вызывает check(this != &InFrom)
2251 Вызывает check(InFrom.GetType() == ESpatialAcceleration::AABBTree)
2252 Объявляет — const TAABBTree& From = static_cast<const TAABBTree&>(InFrom);
2254 Объявляет — int32 SizeToCopyLeft = MaximumBytesToCopy;
2255 Вызывает check(From.CellHashToFlatArray.Num() == 0)
2257 Объявляет — auto CanContinueCopyingDataCallback = [this](int32 MaxSizeToCopy, int32 CurrentCopiedSize) { bool bCanContinueCopy = true; const bool bForceCopyAll = MaxSizeToCopy == -1; if (bForceCopyAll) { return bCanContinueCopy; } if (FAABBTimeSliceCVars::bUseTimeSliceMillisecondBudget) { // Checking for platform time every time is expensive as its cost adds up fast, so only do it between a configured amount of elements. // This means we might overshoot the budget, but on the other hand we will keep most of the time doing actual work. CurrentDataElementsCopiedSinceLastCheck++; if (CurrentDataElementsCopiedSinceLastCheck > FAABBTimeSliceCVars::MinDataChunkToProcessBetweenTimeChecks) { CurrentDataElementsCopiedSinceLastCheck = 0; return bCanContinueCopy; } const double ElapseTime = FPlatformTime::Seconds() - StartSliceTimeStamp; if (!FMath::IsNearlyZero(StartSliceTimeStamp) && ElapseTime > FAABBTimeSliceCVars::MaxProcessingTimePerSliceSeconds) { bCanContinueCopy = false; } } else { bCanContinueCopy = MaxSizeToCopy < 0 || CurrentCopiedSize < MaxSizeToCopy; } return bCanContinueCopy; };
2292 Объявляет — constexpr int32 SizeCopiedSoFar = 0;
2293 Если (!CanContinueCopyingDataCallback(MaximumBytesToCopy, SizeCopiedSoFar))
2297   Записывает в StartSliceTimeStamp значение 0.0
2298   Завершает вызов без значения
2301 Если (FMath::IsNearlyZero(StartSliceTimeStamp))
2303   Записывает в StartSliceTimeStamp значение FPlatformTime::Seconds()
2306 Если (!ContinueTimeSliceCopy(From.Nodes, Nodes, SizeToCopyLeft, CanContinueCopyingDataCallback))
2308   Завершает вызов без значения
2310 Если (!ContinueTimeSliceCopy(From.Leaves, Leaves, SizeToCopyLeft, CanContinueCopyingDataCallback))
2312   Завершает вызов без значения
2314 Если (!ContinueTimeSliceCopy(From.DirtyElements, DirtyElements, SizeToCopyLeft, CanContinueCopyingDataCallback))
2316   Завершает вызов без значения
2319 Если (!ContinueTimeSliceCopy(From.FlattenedCellArrayOfDirtyIndices, FlattenedCellArrayOfDirtyIndices, SizeToCopyLeft, CanContinueCopyingDataCallback))
2321   Завершает вызов без значения
2323 Если (!ContinueTimeSliceCopy(From.DirtyElementsGridOverflow, DirtyElementsGridOverflow, SizeToCopyLeft, CanContinueCopyingDataCallback))
2325   Завершает вызов без значения
2327 Если (!ContinueTimeSliceCopy(From.GlobalPayloads, GlobalPayloads, SizeToCopyLeft, CanContinueCopyingDataCallback))
2329   Завершает вызов без значения
2331 Если (!ContinueTimeSliceCopy(From.PayloadToInfo, PayloadToInfo, SizeToCopyLeft, CanContinueCopyingDataCallback))
2333   Завершает вызов без значения
2335 Если (!ContinueTimeSliceCopy(From.OverlappingLeaves, OverlappingLeaves, SizeToCopyLeft, CanContinueCopyingDataCallback))
2337   Завершает вызов без значения
2339 Если (!ContinueTimeSliceCopy(From.OverlappingOffsets, OverlappingOffsets, SizeToCopyLeft, CanContinueCopyingDataCallback))
2341   Завершает вызов без значения
2343 Если (!ContinueTimeSliceCopy(From.OverlappingCounts, OverlappingCounts, SizeToCopyLeft, CanContinueCopyingDataCallback))
2345   Завершает вызов без значения
2347 Если (!ContinueTimeSliceCopy(From.OverlappingPairs, OverlappingPairs, SizeToCopyLeft, CanContinueCopyingDataCallback))
2349   Завершает вызов без значения
2352 Если (DirtyElementTree)
2354   Вызывает check(From.DirtyElementTree)
2355   Вызывает DirtyElementTree->ProgressCopyTimeSliced(*(From.DirtyElementTree), MaximumBytesToCopy)
2356   Если (!DirtyElementTree->IsAsyncTimeSlicingComplete())
2358     Завершает вызов без значения
2362 Вызывает this->SetAsyncTimeSlicingComplete(true)
```

<a id="sym-1401436"></a>

## Chaos::TAABBTree::ProgressCopyTimeSliced::__anone00a00890802

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 2258 · function

```
Chaos::TAABBTree::ProgressCopyTimeSliced::__anone00a00890802(int32 MaxSizeToCopy, int32 CurrentCopiedSize)
```

Лямбда AST · строки 2258–2290

```
2257 Захват лямбды — [this]
2259 Объявляет — bool bCanContinueCopy = true;
2260 Объявляет — const bool bForceCopyAll = MaxSizeToCopy == -1;
2261 Если (bForceCopyAll)
2263   Возвращает bCanContinueCopy
2266 Если (FAABBTimeSliceCVars::bUseTimeSliceMillisecondBudget)
2270   Операция — CurrentDataElementsCopiedSinceLastCheck++
2271   Если (CurrentDataElementsCopiedSinceLastCheck > FAABBTimeSliceCVars::MinDataChunkToProcessBetweenTimeChecks)
2273     Записывает в CurrentDataElementsCopiedSinceLastCheck значение 0
2274     Возвращает bCanContinueCopy
2277   Объявляет — const double ElapseTime = FPlatformTime::Seconds() - StartSliceTimeStamp;
2279   Если (!FMath::IsNearlyZero(StartSliceTimeStamp) && ElapseTime > FAABBTimeSliceCVars::MaxProcessingTimePerSliceSeconds)
2281     Записывает в bCanContinueCopy значение false
2284 Иначе
2286   Записывает в bCanContinueCopy значение MaxSizeToCopy < 0 || CurrentCopiedSize < MaxSizeToCopy
2289 Возвращает bCanContinueCopy
```

<a id="sym-1401437"></a>

## Chaos::TAABBTree::ValidateBounds

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 2366 · function

```
bool Chaos::TAABBTree::ValidateBounds(const TAABB<T,3> & Bounds)
```

Возвращает результат Bounds.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2366–2369

```
2368 Возвращает Bounds.IsValid()
```

<a id="sym-1401438"></a>

## Chaos::TAABBTree::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 2371 · function

```
void Chaos::TAABBTree::Serialize(FChaosArchive & Ar)
```

AST · строки 2371–2432

```
2373 Вызывает Ar.UsingCustomVersion(FExternalPhysicsCustomObjectVersion::GUID)
2375 Если (Ar.CustomVer(FExternalPhysicsCustomObjectVersion::GUID) < FExternalPhysicsCustomObjectVersion::RemovedAABBTreeFullBounds)
2378   Объявляет — TAABB<T, 3> Dummy(TVec3<T>((T)0), TVec3<T>((T)0));
2379   Вызывает TBox<T, 3>::SerializeAsAABB(Ar, Dummy)
2381 Операция — Ar << Nodes
2382 Операция — Ar << Leaves
2383 Операция — Ar << DirtyElements
2384 Операция — Ar << GlobalPayloads
2386 Объявляет — bool bSerializePayloadToInfo = !bMutable;
2387 Если (Ar.CustomVer(FExternalPhysicsCustomObjectVersion::GUID) >= FExternalPhysicsCustomObjectVersion::ImmutableAABBTree)
2389   Операция — Ar << bSerializePayloadToInfo
2391 Иначе
2393   Записывает в bSerializePayloadToInfo значение true
2396 Если (bSerializePayloadToInfo)
2398   Операция — Ar << PayloadToInfo
2400   Если (!bMutable)
2402     Вызывает PayloadToInfo.Empty()
2406 Операция — Ar << MaxChildrenInLeaf
2407 Операция — Ar << MaxTreeDepth
2408 Операция — Ar << MaxPayloadBounds
2410 Если (Ar.IsLoading())
2413   Записывает в DirtyElementGridCellSize значение 0.0f
2414   Записывает в DirtyElementGridCellSizeInv значение 1.0f
2415   Записывает в bShouldRebuild значение true
2419 Если (Ar.IsLoading())
2421   Записывает в bModifyingTreeMultiThreadingFastCheck значение false
2422   Записывает в bDynamicTree значение false
2423   Записывает в bBuildOverlapCache значение true
2424   Записывает в RootNode значение INDEX_NONE
2425   Записывает в FirstFreeInternalNode значение INDEX_NONE
2426   Записывает в FirstFreeLeafNode значение INDEX_NONE
2428 Иначе
2430   Вызывает ensure(bDynamicTree == false)
```

<a id="sym-1401439"></a>

## Chaos::TAABBTree::FindOverlappingLeaf

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 2439 · function

```
void Chaos::TAABBTree::FindOverlappingLeaf(const int32 FirstNode,const int32 LeafIndex,TArray<int32> & NodeStack)
```

AST · строки 2439–2472

```
2441 Объявляет — const TAABB<T,3>& LeafBounds = Leaves[LeafIndex].GetBounds();
2443 Вызывает NodeStack.Reset()
2444 Вызывает NodeStack.Add(FirstNode)
2446 Объявляет — int32 NodeIndex = INDEX_NONE;
2447 Цикл с условием — while (NodeStack.Num())
2449   Записывает в NodeIndex значение NodeStack.Pop(EAllowShrinking::No)
2450   Объявляет — const FNode& Node = Nodes[NodeIndex];
2453   Если (Node.bLeaf)
2455     Если (LeafBounds.Intersects(Leaves[Node.ChildrenNodes[0]].GetBounds()))
2457       Вызывает OverlappingLeaves.Add(Node.ChildrenNodes[0])
2460   Иначе
2463     Цикл — for(int32 ChildIndex = 0; ChildIndex < 2; ++ChildIndex)
2465       Если (LeafBounds.Intersects(Node.ChildrenBounds[ChildIndex]) && Node.ChildrenNodes[ChildIndex] != INDEX_NONE)
2467         Вызывает NodeStack.Add(Node.ChildrenNodes[ChildIndex])
```

<a id="sym-1401440"></a>

## Chaos::TAABBTree::AddNodesOverlappingLeaves

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 2475 · function

```
void Chaos::TAABBTree::AddNodesOverlappingLeaves(const TAABBTreeNode<T> & LeftNode,const TAABB<T,3> & LeftBounds,const TAABBTreeNode<T> & RightNode,const TAABB<T,3> & RightBounds,const bool bDirtyFilter)
```

AST · строки 2475–2514

```
2479 Если (!bDirtyFilter || (bDirtyFilter && (LeftNode.bDirtyNode || RightNode.bDirtyNode)))
2481   Если (LeftBounds.Intersects(RightBounds))
2484     Если (LeftNode.bLeaf && RightNode.bLeaf)
2486       Объявляет — const int32 LeftLeaf = LeftNode.ChildrenNodes[0];
2487       Объявляет — const int32 RightLeaf = RightNode.ChildrenNodes[0];
2490       Если (!bDirtyFilter || (bDirtyFilter && (Leaves[LeftLeaf].IsLeafDirty() || Leaves[RightLeaf].IsLeafDirty())))
2492         Если (Leaves[LeftLeaf].GetBounds().Intersects(Leaves[RightLeaf].GetBounds()))
2494           Вызывает OverlappingPairs.Add(FIntVector2(LeftLeaf, RightLeaf))
2495           Операция — ++OverlappingCounts[LeftLeaf]
2496           Операция — ++OverlappingCounts[RightLeaf]
2501     Иначе
2501       Если (LeftNode.bLeaf)
2503         Вызывает AddNodesOverlappingLeaves(LeftNode, LeftBounds, Nodes[RightNode.ChildrenNodes[0]], RightNode.ChildrenBounds[0], bDirtyFilter)
2504         Вызывает AddNodesOverlappingLeaves(LeftNode, LeftBounds, Nodes[RightNode.ChildrenNodes[1]], RightNode.ChildrenBounds[1], bDirtyFilter)
2507       Иначе
2509         Вызывает AddNodesOverlappingLeaves(Nodes[LeftNode.ChildrenNodes[0]], LeftNode.ChildrenBounds[0], RightNode, RightBounds, bDirtyFilter)
2510         Вызывает AddNodesOverlappingLeaves(Nodes[LeftNode.ChildrenNodes[1]], LeftNode.ChildrenBounds[1], RightNode, RightBounds, bDirtyFilter)
```

<a id="sym-1401441"></a>

## Chaos::TAABBTree::AddRootOverlappingLeaves

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 2517 · function

```
void Chaos::TAABBTree::AddRootOverlappingLeaves(const TAABBTreeNode<T> & TreeNode,const bool bDirtyFilter)
```

AST · строки 2517–2529

```
2519 Если (!TreeNode.bLeaf)
2522   Вызывает AddRootOverlappingLeaves(Nodes[TreeNode.ChildrenNodes[0]], bDirtyFilter)
2523   Вызывает AddRootOverlappingLeaves(Nodes[TreeNode.ChildrenNodes[1]], bDirtyFilter)
2526   Вызывает AddNodesOverlappingLeaves(Nodes[TreeNode.ChildrenNodes[0]], TreeNode.ChildrenBounds[0], Nodes[TreeNode.ChildrenNodes[1]], TreeNode.ChildrenBounds[1], bDirtyFilter)
```

<a id="sym-1401442"></a>

## Chaos::TAABBTree::FillPersistentOverlappingPairs

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 2532 · function

```
void Chaos::TAABBTree::FillPersistentOverlappingPairs()
```

AST · строки 2532–2560

```
2534 Цикл — for(int32 LeafIndex = 0, NumLeaves = Leaves.Num(); LeafIndex < NumLeaves; ++LeafIndex)
2536   Объявляет — int32 NumOverlaps = 0;
2537   Если (!Leaves[LeafIndex].IsLeafDirty())
2539     Цикл — for(int32 OverlappingIndex = OverlappingOffsets[LeafIndex]; OverlappingIndex < OverlappingOffsets[LeafIndex+1]; ++OverlappingIndex)
2541       Если (!Leaves[OverlappingLeaves[OverlappingIndex]].IsLeafDirty())
2543         Если (LeafIndex < OverlappingLeaves[OverlappingIndex])
2545           Вызывает OverlappingPairs.Add(FIntVector2(LeafIndex, OverlappingLeaves[OverlappingIndex]))
2547         Если (LeafIndex != OverlappingLeaves[OverlappingIndex])
2549           Операция — ++NumOverlaps
2555   Вызывает OverlappingPairs.Add(FIntVector2(LeafIndex, LeafIndex))
2556   Операция — ++NumOverlaps
2558   Записывает в OverlappingCounts[LeafIndex] значение NumOverlaps
```

<a id="sym-1401443"></a>

## Chaos::TAABBTree::PropagateLeavesDirtyFlag

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 2562 · function

```
void Chaos::TAABBTree::PropagateLeavesDirtyFlag()
```

AST · строки 2562–2580

```
2564 Цикл — for(int32 NodeIndex = 0, NumNodes = Nodes.Num(); NodeIndex < NumNodes; ++NodeIndex)
2566   Если (Nodes[NodeIndex].bLeaf)
2568     Записывает в Nodes[NodeIndex].bDirtyNode значение Leaves[Nodes[NodeIndex].ChildrenNodes[0]].IsLeafDirty()
2569     Если (Nodes[NodeIndex].bDirtyNode)
2571       Объявляет — int32 NodeParent = Nodes[NodeIndex].ParentNode;
2572       Цикл с условием — while(NodeParent != INDEX_NONE && !Nodes[NodeParent].bDirtyNode)
2574         Записывает в Nodes[NodeParent].bDirtyNode значение true
2575         Записывает в NodeParent значение Nodes[NodeParent].ParentNode
```

<a id="sym-1401444"></a>

## Chaos::TAABBTree::ComputeOverlappingCacheFromRoot

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 2583 · function

```
void Chaos::TAABBTree::ComputeOverlappingCacheFromRoot(const bool bDirtyFilter)
```

AST · строки 2583–2637

```
2585 Если (!bDynamicTree || (bDynamicTree && RootNode == INDEX_NONE))
2585   Завершает вызов без значения
2587 Вызывает OverlappingOffsets.SetNum(Leaves.Num()+1, EAllowShrinking::No)
2588 Вызывает OverlappingCounts.SetNum(Leaves.Num(), EAllowShrinking::No)
2589 Вызывает OverlappingPairs.Reset()
2591 Если (bDirtyFilter)
2593   Вызывает FillPersistentOverlappingPairs()
2594   Вызывает PropagateLeavesDirtyFlag()
2596 Иначе
2598   Цикл — for(int32 LeafIndex = 0, NumLeaves = Leaves.Num(); LeafIndex < NumLeaves; ++LeafIndex)
2601     Вызывает OverlappingPairs.Add(FIntVector2(LeafIndex, LeafIndex))
2602     Записывает в OverlappingCounts[LeafIndex] значение 1
2605 Вызывает AddRootOverlappingLeaves(Nodes[RootNode], bDirtyFilter)
2607 Записывает в OverlappingOffsets[0] значение 0
2608 Цикл — for(int32 LeafIndex = 0, NumLeaves = Leaves.Num(); LeafIndex < NumLeaves; ++LeafIndex)
2610   Записывает в OverlappingOffsets[LeafIndex+1] значение OverlappingOffsets[LeafIndex] + OverlappingCounts[LeafIndex]
2611   Записывает в OverlappingCounts[LeafIndex] значение OverlappingOffsets[LeafIndex]
2613 Вызывает OverlappingLeaves.SetNum(OverlappingOffsets.Last(), EAllowShrinking::No)
2614 Перебор — for(auto& OverlappingPair : OverlappingPairs)
2616   Если (OverlappingPair[0] != OverlappingPair[1])
2618     Записывает в OverlappingLeaves[OverlappingCounts[OverlappingPair[0]]++] значение OverlappingPair[1]
2619     Записывает в OverlappingLeaves[OverlappingCounts[OverlappingPair[1]]++] значение OverlappingPair[0]
2621   Иначе
2623     Записывает в OverlappingLeaves[OverlappingCounts[OverlappingPair[0]]++] значение OverlappingPair[0]
2626 Если (bDirtyFilter)
2628   Цикл — for(int32 LeafIndex = 0, NumLeaves = Leaves.Num(); LeafIndex < NumLeaves; ++LeafIndex)
2630     Вызывает Leaves[LeafIndex].SetDirtyState(false)
2632   Цикл — for(int32 NodeIndex = 0, NumNodes = Nodes.Num(); NodeIndex < NumNodes; ++NodeIndex)
2634     Записывает в Nodes[NodeIndex].bDirtyNode значение false
```

<a id="sym-1401445"></a>

## Chaos::TAABBTree::ComputeOverlappingCacheFromLeaf

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 2640 · function

```
void Chaos::TAABBTree::ComputeOverlappingCacheFromLeaf()
```

AST · строки 2640–2656

```
2642 Вызывает OverlappingOffsets.SetNum(Leaves.Num()+1, EAllowShrinking::No)
2643 Вызывает OverlappingLeaves.Reset()
2645 Если (!bDynamicTree || (bDynamicTree && RootNode == INDEX_NONE))
2645   Завершает вызов без значения
2647 Объявляет — TArray<int32> NodeStack;
2648 Объявляет — const int32 FirstNode = bDynamicTree ? RootNode : 0;
2650 Цикл — for(int32 LeafIndex = 0, NumLeaves = Leaves.Num(); LeafIndex < NumLeaves; ++LeafIndex)
2652   Записывает в OverlappingOffsets[LeafIndex] значение OverlappingLeaves.Num()
2653   Вызывает FindOverlappingLeaf(FirstNode, LeafIndex, NodeStack)
2655 Записывает в OverlappingOffsets.Last() значение OverlappingLeaves.Num()
```

<a id="sym-1401446"></a>

## Chaos::TAABBTree::CacheOverlappingLeaves

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 2659 · function

```
void Chaos::TAABBTree::CacheOverlappingLeaves()
```

AST · строки 2659–2679

```
2661 Если (!bBuildOverlapCache)
2663   Завершает вызов без значения
2668 Объявляет — const bool bCachingRoot = true;
2669 Объявляет — const bool bDirtyFilter = false;
2671 Если (bCachingRoot)
2673   Вызывает ComputeOverlappingCacheFromRoot(bDirtyFilter)
2675 Иначе
2677   Вызывает ComputeOverlappingCacheFromLeaf()
```

<a id="sym-1401447"></a>

## Chaos::TAABBTree::PrintOverlappingLeaves

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 2682 · function

```
void Chaos::TAABBTree::PrintOverlappingLeaves()
```

AST · строки 2682–2697

```
2684 Вызывает UE_LOGF(LogChaos, Log, "Num Leaves = %d", Leaves.Num())
2685 Цикл — for(int32 LeafIndex = 0, NumLeaves = Leaves.Num(); LeafIndex < NumLeaves; ++LeafIndex)
2687   Объявляет — auto& Leaf = Leaves[LeafIndex];
2688   Вызывает UE_LOGF(LogChaos, Log, "Overlapping Count[%d] = %d with bounds = %f %f %f | %f %f %f", LeafIndex, OverlappingOffsets[LeafIndex+1] - OverlappingOffsets[LeafIndex], Leaf.GetBounds().Min()[0], Leaf.GetBounds().Min()[1], Leaf.GetBounds().Min()[2], Leaf.GetBounds().Max()[0], Leaf.GetBounds().Max()[1], Leaf.GetBounds().Max()[2])
2692   Цикл — for(int32 OverlappingIndex = OverlappingOffsets[LeafIndex]; OverlappingIndex < OverlappingOffsets[LeafIndex+1]; ++OverlappingIndex)
2694     Вызывает UE_LOGF(LogChaos, Log, "Overlapping Leaf[%d] = %d", LeafIndex, OverlappingLeaves[OverlappingIndex])
```

<a id="sym-1401448"></a>

## Chaos::TAABBTree::GetNodes

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 2699 · function

```
const TArray<TAABBTreeNode<T>> & Chaos::TAABBTree::GetNodes() const
```

Границы Ctags · строки 2699–2699

```
2699 Возвращает Nodes
```

<a id="sym-1401449"></a>

## Chaos::TAABBTree::GetLeaves

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 2700 · function

```
const TArray<TLeafType> & Chaos::TAABBTree::GetLeaves() const
```

Границы Ctags · строки 2700–2700

```
2700 Возвращает Leaves
```

<a id="sym-1401450"></a>

## Chaos::TAABBTree::ReoptimizeTree

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 2704 · function

```
void Chaos::TAABBTree::ReoptimizeTree()
```

AST · строки 2704–2731

```
2706 Вызывает check(!DirtyElementTree && !bDynamicTree)
2707 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(TAABBTree::ReoptimizeTree)
2708 Объявляет — TArray<FElement> AllElements;
2710 Объявляет — int32 ReserveCount = DirtyElements.Num() + GlobalPayloads.Num();
2711 Цикл — for (int LeafIndex = 0; LeafIndex < Leaves.Num(); LeafIndex++)
2713   Объявляет — const TLeafType& Leaf = Leaves[LeafIndex];
2714   Обновляет ReserveCount операцией += с static_cast<int32>(Leaf.GetReserveCount())
2717 Вызывает AllElements.Reserve(ReserveCount)
2719 Вызывает AllElements.Append(DirtyElements)
2720 Вызывает AllElements.Append(GlobalPayloads)
2722 Цикл — for (int LeafIndex = 0; LeafIndex < Leaves.Num(); LeafIndex++)
2724   Объявляет — TLeafType& Leaf = Leaves[LeafIndex];
2725   Вызывает Leaf.GatherElements(AllElements)
2728 Объявляет — TAABBTree NewTree(AllElements);
2729 Записывает в *this значение NewTree
2730 Записывает в bShouldRebuild значение true
```

<a id="sym-1401451"></a>

## Chaos::TAABBTree::DoForHitGridCellsAndOverflow

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 2736 · function

```
bool Chaos::TAABBTree::DoForHitGridCellsAndOverflow(TArray<DirtyGridHashEntry> & HashEntryForOverlappedCells,FunctionType Function) const
```

AST · строки 2736–2809

```
2740 Объявляет — bool DoneWithGridElements = false;
2741 Объявляет — bool DoneWithNonGridElements = false;
2742 Объявляет — int NonGridElementIter = 0;
2743 Цикл с условием — while (!DoneWithGridElements || !DoneWithNonGridElements)
2747   Объявляет — int32 SmallestDirtyParticleIndex = INT_MAX;
2749   Если (!DoneWithGridElements)
2753     Записывает в DoneWithGridElements значение true
2754     Перебор — for (const DirtyGridHashEntry& HashEntry : HashEntryForOverlappedCells)
2756       Объявляет — int32 Count = HashEntry.Count;
2757       Если (Count > 0)
2759         Объявляет — int32 DirtyParticleIndex = FlattenedCellArrayOfDirtyIndices[HashEntry.Index];
2760         Если (DirtyParticleIndex < SmallestDirtyParticleIndex)
2762           Записывает в SmallestDirtyParticleIndex значение DirtyParticleIndex
2763           Записывает в DoneWithGridElements значение false
2770   Если (!DoneWithGridElements)
2772     Перебор — for (DirtyGridHashEntry& HashEntry : HashEntryForOverlappedCells)
2774       Объявляет — int32 Count = HashEntry.Count;
2775       Если (Count > 0)
2777         Объявляет — int32 DirtyParticleIndex = FlattenedCellArrayOfDirtyIndices[HashEntry.Index];
2778         Если (DirtyParticleIndex == SmallestDirtyParticleIndex)
2780           Операция — ++HashEntry.Index
2781           Операция — --HashEntry.Count
2787   Записывает в DoneWithNonGridElements значение NonGridElementIter >= DirtyElementsGridOverflow.Num()
2788   Если (DoneWithGridElements && !DoneWithNonGridElements)
2790     Записывает в SmallestDirtyParticleIndex значение DirtyElementsGridOverflow[NonGridElementIter]
2791     Операция — ++NonGridElementIter
2795   Вызывает ensure(DoneWithGridElements || PayloadToInfo.Find(DirtyElements[SmallestDirtyParticleIndex].Payload)->DirtyGridOverflowIdx == INDEX_NONE)
2797   Если ((!DoneWithGridElements || !DoneWithNonGridElements))
2799     Объявляет — const int32 Index = SmallestDirtyParticleIndex;
2800     Объявляет — const auto& Elem = DirtyElements[Index];
2802     Если (!Function(Elem))
2804       Возвращает false
2808 Возвращает true
```

<a id="sym-1401452"></a>

## Chaos::TAABBTree::OverlapCached

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 2818 · function

```
bool Chaos::TAABBTree::OverlapCached(const FAABB3 & QueryBounds,SQVisitor & Visitor,bool & bOverlapResult) const
```

AST · строки 2818–2848

```
2820 Объявляет — bool bCouldUseCache = false;
2821 Записывает в bOverlapResult значение true
2823 Если (Query == EAABBQueryType::Overlap && Visitor.GetQueryPayload())
2826   Объявляет — const TPayloadType& QueryPayload = *static_cast<const TPayloadType*>(Visitor.GetQueryPayload());
2827   Если ( const FAABBTreePayloadInfo* QueryInfo = PayloadToInfo.Find(QueryPayload))
2829     Объявляет — const int32 LeafIndex = QueryInfo->LeafIdx;
2830     Если (LeafIndex != INDEX_NONE && LeafIndex < (OverlappingOffsets.Num()-1))
2833       Цикл — for(int32 OverlappingIndex = OverlappingOffsets[LeafIndex]; OverlappingIndex < OverlappingOffsets[LeafIndex+1]; ++OverlappingIndex)
2836         Объявляет — const TLeafType& OverlappingLeaf = Leaves[OverlappingLeaves[OverlappingIndex]];
2837         Если (OverlappingLeaf.OverlapFast(QueryBounds, Visitor) == false)
2839           Записывает в bOverlapResult значение false
2840           Выходит из ближайшего цикла или switch — break;
2843       Записывает в bCouldUseCache значение true
2847 Возвращает bCouldUseCache
```

<a id="sym-1401453"></a>

## Chaos::TAABBTree::QueryImp

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 2851 · function

```
bool Chaos::TAABBTree::QueryImp(const FVec3 & RESTRICT Start,TQueryFastData & CurData,const FVec3 & QueryHalfExtents,const FAABB3 & QueryBounds,SQVisitor & Visitor,const FVec3 & Dir,const FVec3 & InvDir,const bool bParallel[3]) const
```

AST · строки 2851–3174

```
2853 Вызывает PHYSICS_CSV_CUSTOM_VERY_EXPENSIVE(PhysicsCounters, MaxDirtyElements, DirtyElements.Num(), ECsvCustomStatOp::Max)
2854 Вызывает PHYSICS_CSV_CUSTOM_VERY_EXPENSIVE(PhysicsCounters, MaxNumLeaves, Leaves.Num(), ECsvCustomStatOp::Max)
2855 Вызывает PHYSICS_CSV_SCOPED_VERY_EXPENSIVE(PhysicsVerbose, QueryImp)
2857 Ветка препроцессора — #if !WITH_EDITOR
2860 Объявляет — FReal TOI = 0;
2863 Вызывает PHYSICS_CSV_SCOPED_VERY_EXPENSIVE(PhysicsVerbose, QueryImp_Global)
2864 Перебор — for(const auto& Elem : GlobalPayloads)
2866   Если (PrePreFilterHelper(Elem.Payload, Visitor))
2868     Переходит к следующей итерации — continue;
2871   Объявляет — const FAABB3 InstanceBounds(Elem.Bounds.Min(), Elem.Bounds.Max());
2872   Если (TAABBTreeIntersectionHelper<TQueryFastData,Query>::Intersects(Start, CurData, TOI, InstanceBounds, QueryBounds, QueryHalfExtents, Dir, InvDir, bParallel))
2874     Объявляет — TSpatialVisitorData<TPayloadType> VisitData(Elem.Payload,true, InstanceBounds);
2875     Объявляет — bool bContinue;
2876     Если (Query == EAABBQueryType::Overlap)
2878       Записывает в bContinue значение Visitor.VisitOverlap(VisitData)
2879     Иначе
2881       Записывает в bContinue значение Query == EAABBQueryType::Sweep ? Visitor.VisitSweep(VisitData,CurData) : Visitor.VisitRaycast(VisitData,CurData)
2884     Если (!bContinue)
2886       Возвращает false
2892 Если (DirtyElementTree)
2894   Если (!DirtyElementTree->template QueryImp<Query, TQueryFastData, SQVisitor>(Start, CurData, QueryHalfExtents, QueryBounds, Visitor, Dir, InvDir, bParallel))
2896     Возвращает false
2899 Иначе
2899   Если (bMutable)
2901     Объявляет — auto IntersectAndVisit = [&](const FElement& Elem) -> bool { const FAABB3 InstanceBounds(Elem.Bounds.Min(), Elem.Bounds.Max()); if (PrePreFilterHelper(Elem.Payload, Visitor)) { return true; } if (TAABBTreeIntersectionHelper<TQueryFastData, Query>::Intersects(Start, CurData, TOI, InstanceBounds, QueryBounds, QueryHalfExtents, Dir, InvDir, bParallel)) { TSpatialVisitorData<TPayloadType> VisitData(Elem.Payload, true, InstanceBounds); bool bContinue; if constexpr (Query == EAABBQueryType::Overlap) { bContinue = Visitor.VisitOverlap(VisitData); } else { bContinue = Query == EAABBQueryType::Sweep ? Visitor.VisitSweep(VisitData, CurData) : Visitor.VisitRaycast(VisitData, CurData); } if (!bContinue) { return false; } } return true; };
2931     Если (DirtyElements.Num() > 0)
2933       Объявляет — bool bUseGrid = false;
2935       Если (DirtyElementGridEnabled() && CellHashToFlatArray.Num() > 0)
2937         Если (Query == EAABBQueryType::Overlap)
2939           Записывает в bUseGrid значение !TooManyOverlapQueryCells(QueryBounds, DirtyElementGridCellSizeInv, DirtyElementMaxGridCellQueryCount)
2941         Иначе
2941           Если (Query == EAABBQueryType::Raycast)
2943             Записывает в bUseGrid значение !TooManyRaycastQueryCells(Start, CurData.Dir, CurData.CurrentLength, DirtyElementGridCellSizeInv, DirtyElementMaxGridCellQueryCount)
2945           Иначе
2945             Если (Query == EAABBQueryType::Sweep)
2947               Записывает в bUseGrid значение !TooManySweepQueryCells(QueryHalfExtents, Start, CurData.Dir, CurData.CurrentLength, DirtyElementGridCellSizeInv, DirtyElementMaxGridCellQueryCount)
2951       Если (bUseGrid)
2953         Вызывает PHYSICS_CSV_SCOPED_VERY_EXPENSIVE(PhysicsVerbose, QueryImp_DirtyElementsGrid)
2954         Объявляет — TArray<DirtyGridHashEntry> HashEntryForOverlappedCells;
2956         Объявляет — auto AddHashEntry = [&](int32 QueryCellHash) { const DirtyGridHashEntry* HashEntry = CellHashToFlatArray.Find(QueryCellHash); if (HashEntry) { HashEntryForOverlappedCells.Add(*HashEntry); } return true; };
2966         Если (Query == EAABBQueryType::Overlap)
2968           Вызывает DoForOverlappedCells(QueryBounds, DirtyElementGridCellSize, DirtyElementGridCellSizeInv, AddHashEntry)
2970         Иначе
2970           Если (Query == EAABBQueryType::Raycast)
2972             Вызывает DoForRaycastIntersectCells(Start, CurData.Dir, CurData.CurrentLength, DirtyElementGridCellSize, DirtyElementGridCellSizeInv, AddHashEntry)
2974           Иначе
2974             Если (Query == EAABBQueryType::Sweep)
2976               Вызывает DoForSweepIntersectCells(QueryHalfExtents, Start, CurData.Dir, CurData.CurrentLength, DirtyElementGridCellSize, DirtyElementGridCellSizeInv, [&](FReal X, FReal Y) { int32 QueryCellHash = HashCoordinates(X, Y, DirtyElementGridCellSizeInv); const DirtyGridHashEntry* HashEntry = CellHashToFlatArray.Find(QueryCellHash); if (HashEntry) { HashEntryForOverlappedCells.Add(*HashEntry); } })
2988         Если (!DoForHitGridCellsAndOverflow(HashEntryForOverlappedCells, IntersectAndVisit))
2990           Возвращает false
2994       Иначе
2996         Вызывает PHYSICS_CSV_SCOPED_VERY_EXPENSIVE(PhysicsVerbose, QueryImp_DirtyElements)
2997         Перебор — for (const auto& Elem : DirtyElements)
2999           Если (!IntersectAndVisit(Elem))
3001             Возвращает false
3008 Операция — struct FNodeQueueEntry { int32 NodeIdx; FReal TOI; }
3015 Если (bDynamicTree && !OverlappingLeaves.IsEmpty())
3018   Объявляет — bool bOverlapResult = true;
3019   Если (OverlapCached<Query, SQVisitor>(QueryBounds, Visitor, bOverlapResult))
3021     Возвращает bOverlapResult
3025 Объявляет — constexpr int32 MaxNodeStackNumOnSystemStack = 255;
3026 Объявляет — TArray<FNodeQueueEntry, TSizedInlineAllocator<MaxNodeStackNumOnSystemStack,32> > NodeStack;
3028 Если (bDynamicTree)
3031   Если (RootNode != INDEX_NONE)
3033     Вызывает NodeStack.Emplace(FNodeQueueEntry{RootNode, 0})
3036 Иначе
3036   Если (Nodes.Num())
3038     Вызывает NodeStack.Emplace(FNodeQueueEntry{ 0, 0 })
3051 Объявляет — VectorRegister4Double StartSimd;
3052 Объявляет — VectorRegister4Double DirSimd;
3053 Объявляет — VectorRegister4Double Parallel;
3054 Объявляет — VectorRegister4Double InvDirSimd;
3055 Объявляет — VectorRegister4Double LengthSimd;
3057 Если (Query == EAABBQueryType::Raycast)
3059   Записывает в StartSimd значение VectorLoadDouble3(&Start.X)
3060   Записывает в DirSimd значение VectorLoadDouble3(&Dir.X)
3061   Записывает в Parallel значение VectorCompareGT(GlobalVectorConstants::DoubleSmallNumber, VectorAbs(DirSimd))
3062   Записывает в InvDirSimd значение VectorBitwiseNotAnd(Parallel, VectorDivide(VectorOne(), DirSimd))
3063   Записывает в LengthSimd значение VectorSetDouble1(CurData.CurrentLength)
3066 Цикл с условием — while (NodeStack.Num())
3068   Вызывает PHYSICS_CSV_SCOPED_VERY_EXPENSIVE(PhysicsVerbose, QueryImp_NodeTraverse)
3076   Объявляет — const FNodeQueueEntry NodeEntry = NodeStack.Pop(EAllowShrinking::No);
3077   Если (Query != EAABBQueryType::Overlap)
3079     Если (NodeEntry.TOI > CurData.CurrentLength)
3081       Переходит к следующей итерации — continue;
3085   Объявляет — const FNode& Node = Nodes[NodeEntry.NodeIdx];
3086   Если (Node.bLeaf)
3088     Вызывает PHYSICS_CSV_SCOPED_VERY_EXPENSIVE(PhysicsVerbose, NodeTraverse_Leaf)
3089     Объявляет — const auto& Leaf = Leaves[Node.ChildrenNodes[0]];
3090     Если (Query == EAABBQueryType::Overlap)
3092       Если (Leaf.OverlapFast(QueryBounds, Visitor) == false)
3094         Возвращает false
3097     Иначе
3097       Если (Query == EAABBQueryType::Sweep)
3099         Если (Leaf.SweepFast(Start, CurData, QueryHalfExtents, Visitor, Dir, InvDir, bParallel) == false)
3101           Возвращает false
3104       Иначе
3104         Если (Leaf.RaycastFastSimd(StartSimd, CurData, Visitor, DirSimd, InvDirSimd, Parallel, LengthSimd) == false)
3106           Возвращает false
3109   Иначе
3111     Вызывает PHYSICS_CSV_SCOPED_VERY_EXPENSIVE(PhysicsVerbose, NodeTraverse_Branch)
3112     Объявляет — int32 Idx = 0;
3114     Если (Query != EAABBQueryType::Overlap)
3116       Объявляет — bool bIntersect0, bIntersect1;
3117       Объявляет — FReal TOI0, TOI1;
3118       Если (Query == EAABBQueryType::Raycast)
3120         Объявляет — FAABBVectorizedDouble AABBVectorized(Node.ChildrenBounds[0]);
3121         Объявляет — VectorRegister4Double TOISimd;
3122         Записывает в bIntersect0 значение AABBVectorized.RaycastFast(StartSimd, InvDirSimd, Parallel, LengthSimd, TOISimd)
3123         Вызывает VectorStoreDouble1(TOISimd, &TOI0)
3125         Записывает в AABBVectorized значение FAABBVectorizedDouble(Node.ChildrenBounds[1])
3126         Записывает в bIntersect1 значение AABBVectorized.RaycastFast(StartSimd, InvDirSimd, Parallel, LengthSimd, TOISimd)
3127         Вызывает VectorStoreDouble1(TOISimd, &TOI1)
3129       Иначе
3131         Объявляет — FAABB3 AABB0(Node.ChildrenBounds[0].Min(), Node.ChildrenBounds[0].Max());
3132         Записывает в bIntersect0 значение TAABBTreeIntersectionHelper<TQueryFastData, Query>::Intersects(Start, CurData, TOI0, AABB0, QueryBounds, QueryHalfExtents, Dir, InvDir, bParallel)
3134         Объявляет — FAABB3 AABB1(Node.ChildrenBounds[1].Min(), Node.ChildrenBounds[1].Max());
3135         Записывает в bIntersect1 значение TAABBTreeIntersectionHelper<TQueryFastData, Query>::Intersects(Start, CurData, TOI1, AABB1, QueryBounds, QueryHalfExtents, Dir, InvDir, bParallel)
3137       Если (bIntersect0 && bIntersect1)
3139         Если (TOI1 > TOI0)
3141           Вызывает NodeStack.Emplace(FNodeQueueEntry{Node.ChildrenNodes[1], TOI1})
3142           Вызывает NodeStack.Emplace(FNodeQueueEntry{Node.ChildrenNodes[0], TOI0})
3144         Иначе
3146           Вызывает NodeStack.Emplace(FNodeQueueEntry{Node.ChildrenNodes[0], TOI0})
3147           Вызывает NodeStack.Emplace(FNodeQueueEntry{ Node.ChildrenNodes[1], TOI1 })
3150       Иначе
3150         Если (bIntersect0)
3152           Вызывает NodeStack.Emplace(FNodeQueueEntry{Node.ChildrenNodes[0], TOI0})
3154         Иначе
3154           Если (bIntersect1)
3156             Вызывает NodeStack.Emplace(FNodeQueueEntry{ Node.ChildrenNodes[1], TOI1 })
3159     Иначе
3161       Перебор — for (const TAABB<T, 3>&AABB : Node.ChildrenBounds)
3163         Если (TAABBTreeIntersectionHelper<TQueryFastData, Query>::Intersects(Start, CurData, TOI, FAABB3(AABB.Min(), AABB.Max()), QueryBounds, QueryHalfExtents, Dir, InvDir, bParallel))
3165           Вызывает NodeStack.Emplace(FNodeQueueEntry{ Node.ChildrenNodes[Idx], TOI })
3167         Операция — ++Idx
3173 Возвращает true
```

<a id="sym-1401454"></a>

## Chaos::TAABBTree::QueryImp::__anone00a00890902

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 2902 · function

```
bool Chaos::TAABBTree::QueryImp::__anone00a00890902(const FElement& Elem)
```

Лямбда AST · строки 2902–2928

```
2901 Захват лямбды — [&]
2903 Объявляет — const FAABB3 InstanceBounds(Elem.Bounds.Min(), Elem.Bounds.Max());
2904 Если (PrePreFilterHelper(Elem.Payload, Visitor))
2906   Возвращает true
2909 Если (TAABBTreeIntersectionHelper<TQueryFastData, Query>::Intersects(Start, CurData, TOI, InstanceBounds, QueryBounds, QueryHalfExtents, Dir, InvDir, bParallel))
2911   Объявляет — TSpatialVisitorData<TPayloadType> VisitData(Elem.Payload, true, InstanceBounds);
2912   Объявляет — bool bContinue;
2913   Если (Query == EAABBQueryType::Overlap)
2915     Записывает в bContinue значение Visitor.VisitOverlap(VisitData)
2917   Иначе
2919     Записывает в bContinue значение Query == EAABBQueryType::Sweep ? Visitor.VisitSweep(VisitData, CurData) : Visitor.VisitRaycast(VisitData, CurData)
2922   Если (!bContinue)
2924     Возвращает false
2927 Возвращает true
```

<a id="sym-1401455"></a>

## Chaos::TAABBTree::QueryImp::__anone00a00890a02

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 2957 · function

```
Chaos::TAABBTree::QueryImp::__anone00a00890a02(int32 QueryCellHash)
```

Лямбда AST · строки 2957–2964

```
2956 Захват лямбды — [&]
2958 Объявляет — const DirtyGridHashEntry* HashEntry = CellHashToFlatArray.Find(QueryCellHash);
2959 Если (HashEntry)
2961   Вызывает HashEntryForOverlappedCells.Add(*HashEntry)
2963 Возвращает true
```

<a id="sym-1401456"></a>

## Chaos::TAABBTree::QueryImp::__anone00a00890b02

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 2978 · function

```
Chaos::TAABBTree::QueryImp::__anone00a00890b02(FReal X, FReal Y)
```

Лямбда AST · строки 2978–2985

```
2977 Захват лямбды — [&]
2979 Объявляет — int32 QueryCellHash = HashCoordinates(X, Y, DirtyElementGridCellSizeInv);
2980 Объявляет — const DirtyGridHashEntry* HashEntry = CellHashToFlatArray.Find(QueryCellHash);
2981 Если (HashEntry)
2983   Вызывает HashEntryForOverlappedCells.Add(*HashEntry)
```

<a id="sym-1401457"></a>

## Chaos::TAABBTree::GetNewWorkSnapshot

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 3176 · function

```
int32 Chaos::TAABBTree::GetNewWorkSnapshot()
```

AST · строки 3176–3186

```
3178 Если (WorkPoolFreeList.Num())
3180   Возвращает WorkPoolFreeList.Pop()
3182 Иначе
3184   Возвращает WorkPool.AddDefaulted(1)
```

<a id="sym-1401458"></a>

## Chaos::TAABBTree::FreeWorkSnapshot

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 3188 · function

```
void Chaos::TAABBTree::FreeWorkSnapshot(int32 WorkSnapshotIdx)
```

AST · строки 3188–3194

```
3191 Записывает в WorkPool[WorkSnapshotIdx] значение FWorkSnapshot()
3192 Вызывает WorkPoolFreeList.Add(WorkSnapshotIdx)
```

<a id="sym-1401459"></a>

## Chaos::TAABBTree::GenerateTree

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 3197 · function

```
void Chaos::TAABBTree::GenerateTree(const TParticles & Particles)
```

AST · строки 3197–3372

```
3199 Вызывает SCOPE_CYCLE_COUNTER(STAT_AABBTreeGenerateTree)
3200 Вызывает this->SetAsyncTimeSlicingComplete(false)
3202 Вызывает ensure(WorkStack.Num() == 0)
3204 Объявляет — int32 NumParticles = 0;
3205 Объявляет — constexpr bool bIsValidParticleArray = !std::is_same_v<TParticles, std::nullptr_t>;
3206 Если (bIsValidParticleArray)
3208   Записывает в NumParticles значение Particles.Num()
3211 Объявляет — const int32 ExpectedNumLeaves = NumParticles / MaxChildrenInLeaf;
3212 Объявляет — const int32 ExpectedNumNodes = ExpectedNumLeaves;
3214 Вызывает WorkStack.Reserve(ExpectedNumNodes)
3216 Объявляет — const int32 CurIdx = GetNewWorkSnapshot();
3217 Объявляет — FWorkSnapshot& WorkSnapshot = WorkPool[CurIdx];
3218 Вызывает WorkSnapshot.Elems.Reserve(NumParticles)
3221 Вызывает GlobalPayloads.Reset()
3222 Вызывает Leaves.Reset()
3223 Вызывает Nodes.Reset()
3224 Записывает в RootNode значение INDEX_NONE
3225 Записывает в FirstFreeInternalNode значение INDEX_NONE
3226 Записывает в FirstFreeLeafNode значение INDEX_NONE
3227 Вызывает DirtyElements.Reset()
3228 Вызывает CellHashToFlatArray.Reset()
3229 Вызывает FlattenedCellArrayOfDirtyIndices.Reset()
3230 Вызывает DirtyElementsGridOverflow.Reset()
3231 Если (DirtyElementTree)
3233   Вызывает DirtyElementTree->Reset()
3236 Вызывает TreeStats.Reset()
3237 Вызывает TreeExpensiveStats.Reset()
3238 Вызывает PayloadToInfo.Reset()
3239 Записывает в NumProcessedThisSlice значение 0
3241 Записывает в StartSliceTimeStamp значение FPlatformTime::Seconds()
3243 Вызывает GetCVars()
3245 Если (bDynamicTree)
3247   Объявляет — int32 Idx = 0;
3248   Если (bIsValidParticleArray)
3250     Перебор — for (auto& Particle : Particles)
3252       Объявляет — bool bHasBoundingBox = HasBoundingBox(Particle);
3253       Объявляет — auto Payload = Particle.template GetPayload<TPayloadType>(Idx);
3254       Объявляет — TAABB<T, 3> ElemBounds = ComputeWorldSpaceBoundingBox(Particle, false, (T)0);
3256       Вызывает UpdateElement(Payload, ElemBounds, bHasBoundingBox)
3257       Операция — ++Idx
3260   Вызывает this->SetAsyncTimeSlicingComplete(true)
3261   Завершает вызов без значения
3264 Записывает в WorkSnapshot.Bounds значение TAABB<T, 3>::EmptyAABB()
3267 Вызывает SCOPE_CYCLE_COUNTER(STAT_AABBTreeTimeSliceSetup)
3270 Записывает в WorkSnapshot.AverageCenter значение FVec3(0)
3271 Записывает в WorkSnapshot.ScaledCenterVariance значение FVec3(0)
3273 Объявляет — int32 Idx = 0;
3276 Объявляет — TVec3<T> CenterSum(0);
3278 Если (bIsValidParticleArray)
3280   Перебор — for (auto& Particle : Particles)
3282     Объявляет — bool bHasBoundingBox = HasBoundingBox(Particle);
3283     Объявляет — auto Payload = Particle.template GetPayload<TPayloadType>(Idx);
3284     Объявляет — TAABB<T, 3> ElemBounds = ComputeWorldSpaceBoundingBox(Particle, false, (T)0);
3287     Если (bHasBoundingBox && ValidateBounds(ElemBounds) == false)
3289       Записывает в bHasBoundingBox значение false
3290       Вызывает ensureMsgf(false, TEXT("AABBTree encountered invalid bounds input. Forcing element to global payload. Min: %s Max: %s."), *ElemBounds.Min().ToString(), *ElemBounds.Max().ToString())
3295     Если (bHasBoundingBox)
3297       Если (ElemBounds.Extents().Max() > MaxPayloadBounds)
3299         Записывает в bHasBoundingBox значение false
3301       Иначе
3303         Объявляет — FReal NumElems = (FReal)(WorkSnapshot.Elems.Add(FElement{ Payload, ElemBounds }) + 1);
3304         Вызывает WorkSnapshot.Bounds.GrowToInclude(ElemBounds)
3307         Объявляет — TVec3<T> CenterDelta = ElemBounds.Center() - WorkSnapshot.AverageCenter;
3308         Обновляет WorkSnapshot.AverageCenter операцией += с CenterDelta / (T)NumElems
3309         Обновляет WorkSnapshot.ScaledCenterVariance операцией += с (ElemBounds.Center() - WorkSnapshot.AverageCenter) * CenterDelta
3312     Иначе
3314       Записывает в ElemBounds значение TAABB<T, 3>(TVec3<T>(TNumericLimits<T>::Lowest()), TVec3<T>(TNumericLimits<T>::Max()))
3317     Если (!bHasBoundingBox)
3319       Если (bMutable)
3321         Вызывает PayloadToInfo.Add(Payload, FAABBTreePayloadInfo{ GlobalPayloads.Num(), INDEX_NONE, INDEX_NONE, INDEX_NONE })
3323       Вызывает GlobalPayloads.Add(FElement{ Payload, ElemBounds })
3326     Операция — ++Idx
3332 Записывает в NumProcessedThisSlice значение NumParticles
3335 Вызывает SCOPE_CYCLE_COUNTER(STAT_AABBTreeInitialTimeSlice)
3336 Записывает в WorkSnapshot.NewNodeIdx значение 0
3337 Записывает в WorkSnapshot.NodeLevel значение 0
3340 Вызывает WorkStack.Add(CurIdx)
3342 Вызывает SplitNode()
```

<a id="sym-1401460"></a>

## Chaos::TAABBTree::FWorkSnapshot::FWorkSnapshot

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 3389 · function

```
Chaos::TAABBTree::FWorkSnapshot::FWorkSnapshot()
```

AST · строки 3389–3393

```
3390 Инициализирует — : TimeslicePhase(eTimeSlicePhase::PreFindBestBounds)
3391 Пустое тело функции.
```

<a id="sym-1401461"></a>

## Chaos::TAABBTree::GetLastIndexToProcess

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 3412 · function

```
int32 Chaos::TAABBTree::GetLastIndexToProcess(int32 CurrentIndex)
```

AST · строки 3412–3429

```
3414 Объявляет — int32 LastNodeToProcessIndex = 0;
3415 Если (FAABBTimeSliceCVars::bUseTimeSliceMillisecondBudget)
3419   Записывает в LastNodeToProcessIndex значение WorkPool[CurrentIndex].Elems.Num()
3421 Иначе
3423   Объявляет — const bool WeAreTimeslicing = (MaxNumToProcess > 0);
3424   Объявляет — const int32 NumWeCanProcess = MaxNumToProcess - NumProcessedThisSlice;
3425   Записывает в LastNodeToProcessIndex значение WeAreTimeslicing ? FMath::Min(WorkPool[CurrentIndex].BestBoundsCurIdx + NumWeCanProcess, WorkPool[CurrentIndex].Elems.Num()) : WorkPool[CurrentIndex].Elems.Num()
3428 Возвращает LastNodeToProcessIndex
```

<a id="sym-1401462"></a>

## Chaos::TAABBTree::CanContinueProcessingNodes

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 3431 · function

```
bool Chaos::TAABBTree::CanContinueProcessingNodes(bool bOnlyUseTimeStampCheck=true)
```

AST · строки 3431–3477

```
3433 Объявляет — bool bCanDoWork = true;
3435 Если (FAABBTimeSliceCVars::bUseTimeSliceMillisecondBudget)
3437   Объявляет — bool bCheckIfHasAvailableTime = false;
3439   Если (bOnlyUseTimeStampCheck)
3441     Записывает в bCheckIfHasAvailableTime значение true
3443   Иначе
3447     Операция — CurrentProcessedNodesSinceChecked++
3448     Если (CurrentProcessedNodesSinceChecked > FAABBTimeSliceCVars::MinNodesChunkToProcessBetweenTimeChecks)
3450       Записывает в CurrentProcessedNodesSinceChecked значение 0
3451       Записывает в bCheckIfHasAvailableTime значение true
3455   Если (bCheckIfHasAvailableTime)
3457     Объявляет — const double ElapsedTime = FPlatformTime::Seconds() - StartSliceTimeStamp;
3458     Объявляет — const bool WeAreTimeslicing = FAABBTimeSliceCVars::MaxProcessingTimePerSliceSeconds > 0 && MaxNumToProcess > 0;
3459     Если (WeAreTimeslicing && !FMath::IsNearlyZero(StartSliceTimeStamp) && ElapsedTime > FAABBTimeSliceCVars::MaxProcessingTimePerSliceSeconds)
3462       Записывает в bCanDoWork значение false
3466 Иначе
3468   Объявляет — const bool WeAreTimeslicing = (MaxNumToProcess > 0);
3469   Если (WeAreTimeslicing && (NumProcessedThisSlice >= MaxNumToProcess))
3472     Записывает в bCanDoWork значение false
3476 Возвращает bCanDoWork
```

<a id="sym-1401463"></a>

## Chaos::TAABBTree::FindBestBounds

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 3479 · function

```
void Chaos::TAABBTree::FindBestBounds(const int32 StartElemIdx,int32 & InOutLastElem,FWorkSnapshot & CurrentSnapshot,int32 MaxAxis,const TVec3<T> & SplitCenter)
```

AST · строки 3479–3526

```
3481 Объявляет — const T SplitVal = SplitCenter[MaxAxis];
3484 Цикл — for (int32 ElemIdx = StartElemIdx; ElemIdx < InOutLastElem; ++ElemIdx)
3486   Объявляет — const FElement& Elem = CurrentSnapshot.Elems[ElemIdx];
3487   Объявляет — int32 BoxIdx = 0;
3488   Объявляет — const TVec3<T> ElemCenter = Elem.Bounds.Center();
3493   Объявляет — T CenterVal = ElemCenter[0];
3494   Если (MaxAxis == 1)
3496     Записывает в CenterVal значение ElemCenter[1]
3498   Иначе
3498     Если (MaxAxis == 2)
3500       Записывает в CenterVal значение ElemCenter[2]
3503   Объявляет — const int32 MinBoxIdx = CenterVal <= SplitVal ? 0 : 1;
3505   Объявляет — FSplitInfo& SplitInfo = CurrentSnapshot.SplitInfos[MinBoxIdx];
3506   Объявляет — FWorkSnapshot& WorkSnapshot = WorkPool[SplitInfo.WorkSnapshotIdx];
3507   Объявляет — T NumElems = (T)(WorkSnapshot.Elems.Add(Elem) + 1);
3508   Вызывает SplitInfo.RealBounds.GrowToInclude(Elem.Bounds)
3511   Объявляет — TVec3<T> CenterDelta = ElemCenter - WorkSnapshot.AverageCenter;
3512   Обновляет WorkSnapshot.AverageCenter операцией += с CenterDelta / NumElems
3513   Обновляет WorkSnapshot.ScaledCenterVariance операцией += с (ElemCenter - WorkSnapshot.AverageCenter) * CenterDelta
3515   Объявляет — constexpr bool bOnlyUSeTimeStampCheck = false;
3516   Если (!CanContinueProcessingNodes(bOnlyUSeTimeStampCheck))
3519     Объявляет — const bool bIsProcessingLastRequestedIndex = ElemIdx == InOutLastElem - 1;
3520     Записывает в InOutLastElem значение bIsProcessingLastRequestedIndex ? InOutLastElem : ElemIdx + 1
3521     Выходит из ближайшего цикла или switch — break;
3525 Обновляет NumProcessedThisSlice операцией += с InOutLastElem - StartElemIdx
```

<a id="sym-1401464"></a>

## Chaos::TAABBTree::SplitNode

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 3528 · function

```
void Chaos::TAABBTree::SplitNode()
```

AST · строки 3528–3695

```
3530 Цикл с условием — while (WorkStack.Num())
3533   Объявляет — const int32 CurIdx = WorkStack.Last();
3535   Если (WorkPool[CurIdx].TimeslicePhase == eTimeSlicePhase::ProcessingChildren)
3538     Вызывает WorkStack.Pop(EAllowShrinking::No)
3539     Вызывает FreeWorkSnapshot(CurIdx)
3540     Переходит к следующей итерации — continue;
3543   Объявляет — const int32 NewNodeIdx = WorkPool[CurIdx].NewNodeIdx;
3546   Если (NewNodeIdx >= Nodes.Num())
3548     Вызывает Nodes.AddDefaulted((1 + NewNodeIdx) - Nodes.Num())
3551   Если (!CanContinueProcessingNodes())
3553     Завершает вызов без значения
3556   Объявляет — auto& PayloadToInfoRef = PayloadToInfo;
3557   Объявляет — auto& LeavesRef = Leaves;
3558   Объявляет — auto& NodesRef = Nodes;
3559   Объявляет — auto& WorkPoolRef = WorkPool;
3560   Объявляет — auto& TreeExpensiveStatsRef = TreeExpensiveStats;
3561   Объявляет — auto MakeLeaf = [NewNodeIdx, &PayloadToInfoRef, &WorkPoolRef, CurIdx, &LeavesRef, &NodesRef, &TreeExpensiveStatsRef]() { if (bMutable) { //todo: does this need time slicing in the case when we have a ton of elements that can't be split? //hopefully not a real issue for (const FElement& Elem : WorkPoolRef[CurIdx].Elems) { PayloadToInfoRef.Add(Elem.Payload, FAABBTreePayloadInfo{ INDEX_NONE, INDEX_NONE, LeavesRef.Num() }); } } NodesRef[NewNodeIdx].bLeaf = true; NodesRef[NewNodeIdx].ChildrenNodes[0] = LeavesRef.Add(TLeafType{ WorkPoolRef[CurIdx].Elems }); //todo: avoid copy? };
3577   Если (WorkPool[CurIdx].Elems.Num() <= MaxChildrenInLeaf || WorkPool[CurIdx].NodeLevel >= MaxTreeDepth)
3580     Вызывает MakeLeaf()
3581     Вызывает WorkStack.Pop(EAllowShrinking::No)
3582     Вызывает FreeWorkSnapshot(CurIdx)
3583     Переходит к следующей итерации — continue;
3586   Если (WorkPool[CurIdx].TimeslicePhase == eTimeSlicePhase::PreFindBestBounds)
3589     Объявляет — const int32 FirstChildIdx = GetNewWorkSnapshot();
3590     Объявляет — const int32 SecondChildIdx = GetNewWorkSnapshot();
3593     Записывает в WorkPool[CurIdx].SplitInfos[0].WorkSnapshotIdx значение FirstChildIdx
3594     Записывает в WorkPool[CurIdx].SplitInfos[1].WorkSnapshotIdx значение SecondChildIdx
3596     Перебор — for (FSplitInfo& SplitInfo : WorkPool[CurIdx].SplitInfos)
3598       Записывает в SplitInfo.RealBounds значение TAABB<T, 3>::EmptyAABB()
3601     Записывает в WorkPool[CurIdx].BestBoundsCurIdx значение 0
3602     Записывает в WorkPool[CurIdx].TimeslicePhase значение eTimeSlicePhase::DuringFindBestBounds
3603     Объявляет — const int32 ExpectedNumPerChild = WorkPool[CurIdx].Elems.Num() / 2;
3605     Вызывает WorkPool[FirstChildIdx].Elems.Reserve(ExpectedNumPerChild)
3606     Вызывает WorkPool[SecondChildIdx].Elems.Reserve(ExpectedNumPerChild)
3609     Записывает в WorkPool[FirstChildIdx].AverageCenter значение TVec3<T>(0)
3610     Записывает в WorkPool[FirstChildIdx].ScaledCenterVariance значение TVec3<T>(0)
3611     Записывает в WorkPool[SecondChildIdx].AverageCenter значение TVec3<T>(0)
3612     Записывает в WorkPool[SecondChildIdx].ScaledCenterVariance значение TVec3<T>(0)
3615     Если (!CanContinueProcessingNodes())
3618       Завершает вызов без значения
3622   Если (WorkPool[CurIdx].TimeslicePhase == eTimeSlicePhase::DuringFindBestBounds)
3624     Объявляет — int32 LastIdxToProcess = GetLastIndexToProcess(CurIdx);
3629     Объявляет — const int32 MaxAxis = (FAABBTreeCVars::SplitOnVarianceAxis != 1) ? WorkPool[CurIdx].Bounds.LargestAxis() : (WorkPool[CurIdx].ScaledCenterVariance[0] > WorkPool[CurIdx].ScaledCenterVariance[1] ? (WorkPool[CurIdx].ScaledCenterVariance[0] > WorkPool[CurIdx].ScaledCenterVariance[2] ? 0 : 2) : (WorkPool[CurIdx].ScaledCenterVariance[1] > WorkPool[CurIdx].ScaledCenterVariance[2] ? 1 : 2));
3636     Объявляет — const TVec3<T>& Center = (FAABBTreeCVars::SplitAtAverageCenter != 1) ? WorkPool[CurIdx].Bounds.Center() : WorkPool[CurIdx].AverageCenter;
3638     Вызывает FindBestBounds(WorkPool[CurIdx].BestBoundsCurIdx, LastIdxToProcess, WorkPool[CurIdx], MaxAxis, Center)
3639     Записывает в WorkPool[CurIdx].BestBoundsCurIdx значение LastIdxToProcess
3641     Если (!CanContinueProcessingNodes())
3644       Завершает вызов без значения
3648   Объявляет — const int32 FirstChildIdx = WorkPool[CurIdx].SplitInfos[0].WorkSnapshotIdx;
3649   Объявляет — const int32 SecondChildIdx = WorkPool[CurIdx].SplitInfos[1].WorkSnapshotIdx;
3651   Объявляет — const bool bChildrenInBothHalves = WorkPool[FirstChildIdx].Elems.Num() && WorkPool[SecondChildIdx].Elems.Num();
3654   Если (bChildrenInBothHalves)
3656     Записывает в Nodes[NewNodeIdx].bLeaf значение false
3658     Записывает в Nodes[NewNodeIdx].ChildrenBounds[0] значение WorkPool[CurIdx].SplitInfos[0].RealBounds
3659     Записывает в WorkPool[FirstChildIdx].Bounds значение Nodes[NewNodeIdx].ChildrenBounds[0]
3660     Записывает в Nodes[NewNodeIdx].ChildrenNodes[0] значение Nodes.Num()
3662     Записывает в Nodes[NewNodeIdx].ChildrenBounds[1] значение WorkPool[CurIdx].SplitInfos[1].RealBounds
3663     Записывает в WorkPool[SecondChildIdx].Bounds значение Nodes[NewNodeIdx].ChildrenBounds[1]
3664     Записывает в Nodes[NewNodeIdx].ChildrenNodes[1] значение Nodes.Num() + 1
3666     Записывает в WorkPool[FirstChildIdx].NodeLevel значение WorkPool[CurIdx].NodeLevel + 1
3667     Записывает в WorkPool[SecondChildIdx].NodeLevel значение WorkPool[CurIdx].NodeLevel + 1
3669     Записывает в WorkPool[FirstChildIdx].NewNodeIdx значение Nodes[NewNodeIdx].ChildrenNodes[0]
3670     Записывает в WorkPool[SecondChildIdx].NewNodeIdx значение Nodes[NewNodeIdx].ChildrenNodes[1]
3673     Вызывает WorkStack.Add(SecondChildIdx)
3674     Вызывает WorkStack.Add(FirstChildIdx)
3677     Объявляет — const int32 HighestNodeIdx = Nodes[NewNodeIdx].ChildrenNodes[1];
3678     Вызывает Nodes.AddDefaulted((1 + HighestNodeIdx) - Nodes.Num())
3680     Записывает в WorkPool[CurIdx].TimeslicePhase значение eTimeSlicePhase::ProcessingChildren
3682   Иначе
3685     Вызывает MakeLeaf()
3686     Вызывает WorkStack.Pop(EAllowShrinking::No)
3687     Вызывает FreeWorkSnapshot(CurIdx)
3691 Вызывает check(WorkStack.Num() == 0)
3694 Вызывает this->SetAsyncTimeSlicingComplete(true)
```

<a id="sym-1401465"></a>

## Chaos::TAABBTree::SplitNode::__anone00a00890c02

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 3562 · function

```
Chaos::TAABBTree::SplitNode::__anone00a00890c02()
```

Лямбда AST · строки 3562–3575

```
3561 Захват лямбды — [NewNodeIdx, &PayloadToInfoRef, &WorkPoolRef, CurIdx, &LeavesRef, &NodesRef, &TreeExpensiveStatsRef]
3563 Если (bMutable)
3567   Перебор — for (const FElement& Elem : WorkPoolRef[CurIdx].Elems)
3569     Вызывает PayloadToInfoRef.Add(Elem.Payload, FAABBTreePayloadInfo{ INDEX_NONE, INDEX_NONE, LeavesRef.Num() })
3573 Записывает в NodesRef[NewNodeIdx].bLeaf значение true
3574 Записывает в NodesRef[NewNodeIdx].ChildrenNodes[0] значение LeavesRef.Add(TLeafType{ WorkPoolRef[CurIdx].Elems })
```

<a id="sym-1401466"></a>

## Chaos::TAABBTree::FindAllIntersectionsImp

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 3697 · function

```
TArray<TPayloadType> Chaos::TAABBTree::FindAllIntersectionsImp(const FAABB3 & Intersection) const
```

AST · строки 3697–3739

```
3699 Операция — struct FSimpleVisitor { FSimpleVisitor(TArray<TPayloadType>& InResults) : CollectedResults(InResults) {} bool VisitOverlap(const TSpatialVisitorData<TPayloadType>& Instance) { CollectedResults.Add(Instance.Payload); return true; } bool VisitSweep(const TSpatialVisitorData<TPayloadType>& Instance, FQueryFastData& CurData) { check(false); return true; } bool VisitRaycast(const TSpatialVisitorData<TPayloadType>& Instance, FQueryFastData& CurData) { check(false); return true; } bool PrePreFilter(const TPayloadType&) const { return false; } /** Return a pointer to the payload on which we are querying the acceleration structure */ const void* GetQueryPayload() const { return nullptr; } bool HasBlockingHit() const { return false; } TArray<TPayloadType>& CollectedResults; }
3734 Объявляет — TArray<TPayloadType> Results;
3735 Объявляет — FSimpleVisitor Collector(Results);
3736 Вызывает Overlap(Intersection, Collector)
3738 Возвращает Results
```

<a id="sym-1401467"></a>

## Chaos::TAABBTree::FindAllIntersectionsImp::FSimpleVisitor::FSimpleVisitor

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 3701 · function

```
Chaos::TAABBTree::FindAllIntersectionsImp::FSimpleVisitor::FSimpleVisitor(TArray<TPayloadType> & InResults)
```

AST · строки 3701–3701

```
3701 Инициализирует — : CollectedResults(InResults)
3701 Пустое тело функции.
```

<a id="sym-1401468"></a>

## Chaos::TAABBTree::FindAllIntersectionsImp::FSimpleVisitor::VisitOverlap

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 3702 · function

```
bool Chaos::TAABBTree::FindAllIntersectionsImp::FSimpleVisitor::VisitOverlap(const TSpatialVisitorData<TPayloadType> & Instance)
```

AST · строки 3702–3706

```
3704 Вызывает CollectedResults.Add(Instance.Payload)
3705 Возвращает true
```

<a id="sym-1401469"></a>

## Chaos::TAABBTree::FindAllIntersectionsImp::FSimpleVisitor::VisitSweep

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 3707 · function

```
bool Chaos::TAABBTree::FindAllIntersectionsImp::FSimpleVisitor::VisitSweep(const TSpatialVisitorData<TPayloadType> & Instance,FQueryFastData & CurData)
```

AST · строки 3707–3711

```
3709 Вызывает check(false)
3710 Возвращает true
```

<a id="sym-1401470"></a>

## Chaos::TAABBTree::FindAllIntersectionsImp::FSimpleVisitor::VisitRaycast

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 3712 · function

```
bool Chaos::TAABBTree::FindAllIntersectionsImp::FSimpleVisitor::VisitRaycast(const TSpatialVisitorData<TPayloadType> & Instance,FQueryFastData & CurData)
```

AST · строки 3712–3716

```
3714 Вызывает check(false)
3715 Возвращает true
```

<a id="sym-1401471"></a>

## Chaos::TAABBTree::FindAllIntersectionsImp::FSimpleVisitor::PrePreFilter

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 3718 · function

```
bool Chaos::TAABBTree::FindAllIntersectionsImp::FSimpleVisitor::PrePreFilter(const TPayloadType &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3718–3718

```
3718 Возвращает false
```

<a id="sym-1401472"></a>

## Chaos::TAABBTree::FindAllIntersectionsImp::FSimpleVisitor::GetQueryPayload

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 3721 · function

```
const void * Chaos::TAABBTree::FindAllIntersectionsImp::FSimpleVisitor::GetQueryPayload() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 3721–3724

```
3723 Возвращает nullptr
```

<a id="sym-1401473"></a>

## Chaos::TAABBTree::FindAllIntersectionsImp::FSimpleVisitor::HasBlockingHit

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 3726 · function

```
bool Chaos::TAABBTree::FindAllIntersectionsImp::FSimpleVisitor::HasBlockingHit() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3726–3729

```
3728 Возвращает false
```

<a id="sym-1401474"></a>

## Chaos::TAABBTree::AddToContainerHelper

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 3744 · function

```
void Chaos::TAABBTree::AddToContainerHelper(const ContainerType & ContainerFrom,ContainerType & ContainerTo,int32 Index)
```

AST · строки 3744–3758

```
3746 Если (std::is_same_v<ContainerType, TArrayAsMap<TPayloadType, FAABBTreePayloadInfo>>)
3748   Вызывает ContainerTo.AddFrom(ContainerFrom, Index)
3750 Иначе
3750   Если (std::is_same_v<ContainerType, TSQMap<TPayloadType, FAABBTreePayloadInfo>>)
3752     Вызывает ContainerTo.AddFrom(ContainerFrom, Index)
3754   Иначе
3756     Вызывает ContainerTo.Add(ContainerFrom[Index])
```

<a id="sym-1401475"></a>

## Chaos::TAABBTree::ContainerElementSizeHelper

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 3761 · function

```
int32 Chaos::TAABBTree::ContainerElementSizeHelper(const ContainerType & Container,int32 Index)
```

AST · строки 3761–3775

```
3763 Если (std::is_same_v<ContainerType, TArray<TAABBTreeLeafArray<TPayloadType, true>>>)
3765   Возвращает sizeof(typename TArray<TAABBTreeLeafArray<TPayloadType, true>>::ElementType) + sizeof(typename decltype(Container[Index].Elems)::ElementType) * Container[Index].GetElementCount()
3767 Иначе
3767   Если (std::is_same_v<ContainerType, TArray<TAABBTreeLeafArray<TPayloadType, false>>>)
3769     Возвращает sizeof(typename TArray<TAABBTreeLeafArray<TPayloadType, false>>::ElementType) + sizeof(typename decltype(Container[Index].Elems)::ElementType) * Container[Index].GetElementCount()
3771   Иначе
3773     Возвращает sizeof(typename ContainerType::ElementType)
```

<a id="sym-1401476"></a>

## Chaos::TAABBTree::ContinueTimeSliceCopy

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 3778 · function

```
bool Chaos::TAABBTree::ContinueTimeSliceCopy(const ContainerType & ContainerFrom,ContainerType & ContainerTo,int32 & InOutMaxSize,const TCanContinueCallback & CanContinueCallback)
```

AST · строки 3778–3803

```
3780 Объявляет — int32 SizeCopied = 0;
3782 Цикл — for (int32 Index = ContainerTo.Num(); Index < ContainerFrom.Num() && CanContinueCallback(InOutMaxSize, SizeCopied); Index++)
3784   Вызывает AddToContainerHelper(ContainerFrom, ContainerTo, Index)
3785   Обновляет SizeCopied операцией += с ContainerElementSizeHelper(ContainerFrom, Index)
3789 Если (InOutMaxSize > 0)
3791   Если (SizeCopied > InOutMaxSize)
3793     Записывает в InOutMaxSize значение 0
3795   Иначе
3797     Обновляет InOutMaxSize операцией -= с SizeCopied
3801 Объявляет — bool Done = ContainerTo.Num() == ContainerFrom.Num();
3802 Возвращает Done
```

<a id="sym-1401477"></a>

## Chaos::TAABBTree::DebugDraw

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 3807 · function

```
void Chaos::TAABBTree::DebugDraw(ISpacialDebugDrawInterface<T> * InInterface) const
```

AST · строки 3807–3826

```
3809 Если (InInterface)
3811   Объявляет — int32 RootNodeIndex = bDynamicTree ? RootNode : 0;
3812   Если (Nodes.Num() > 0 && Nodes.IsValidIndex(RootNodeIndex))
3814     Вызывает Nodes[RootNodeIndex].DebugDraw(*InInterface, Nodes, { 1.f, 1.f, 1.f }, 5.f)
3816   Цикл — for (int LeafIndex = 0; LeafIndex < Leaves.Num(); LeafIndex++)
3818     Объявляет — const TLeafType& Leaf = Leaves[LeafIndex];
3819     Вызывает Leaf.DebugDrawLeaf(*InInterface, FLinearColor::MakeRandomColor(), 10.f)
3821   Если (DirtyElementTree)
3823     Вызывает DirtyElementTree->DebugDraw(InInterface)
```

<a id="sym-1401478"></a>

## Chaos::TAABBTree::TAABBTree

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 3830 · function

```
Chaos::TAABBTree::TAABBTree(const TAABBTree & Other)
```

AST · строки 3830–3872

```
3831 Инициализирует — : ISpatialAcceleration<TPayloadType, T, 3>(StaticType) , Nodes(Other.Nodes) , Leaves(Other.Leaves) , DirtyElements(Other.DirtyElements) , bDynamicTree(Other.bDynamicTree) , RootNode(Other.RootNode) , FirstFreeInternalNode(Other.FirstFreeInternalNode) , FirstFreeLeafNode(Other.FirstFreeLeafNode) , CellHashToFlatArray(Other.CellHashToFlatArray) , FlattenedCellArrayOfDirtyIndices(Other.FlattenedCellArrayOfDirtyIndices) , DirtyElementsGridOverflow(Other.DirtyElementsGridOverflow) , DirtyElementTree(nullptr) , DirtyElementGridCellSize(Other.DirtyElementGridCellSize) , DirtyElementGridCellSizeInv(Other.DirtyElementGridCellSizeInv) , DirtyElementMaxGridCellQueryCount(Other.DirtyElementMaxGridCellQueryCount) , DirtyElementMaxPhysicalSizeInCells(Other.DirtyElementMaxPhysicalSizeInCells) , DirtyElementMaxCellCapacity(Other.DirtyElementMaxCellCapacity) , TreeStats(Other.TreeStats) , TreeExpensiveStats(Other.TreeExpensiveStats) , GlobalPayloads(Other.GlobalPayloads) , PayloadToInfo(Other.PayloadToInfo) , MaxChildrenInLeaf(Other.MaxChildrenInLeaf) , MaxTreeDepth(Other.MaxTreeDepth) , MaxPayloadBounds(Other.MaxPayloadBounds) , MaxNumToProcess(Other.MaxNumToProcess) , NumProcessedThisSlice(Other.NumProcessedThisSlice) , StartSliceTimeStamp(Other.StartSliceTimeStamp) , bModifyingTreeMultiThreadingFastCheck(Other.bModifyingTreeMultiThreadingFastCheck) , bShouldRebuild(Other.bShouldRebuild) , bBuildOverlapCache(Other.bBuildOverlapCache) , OverlappingLeaves(Other.OverlappingLeaves) , OverlappingOffsets(Other.OverlappingOffsets) , OverlappingPairs(Other.OverlappingPairs) , OverlappingCounts(Other.OverlappingCounts)
3866 Вызывает ensure(bDynamicTree == Other.IsTreeDynamic())
3867 Вызывает PriorityQ.Reserve(32)
3868 Если (Other.DirtyElementTree)
3870   Записывает в DirtyElementTree значение TUniquePtr<TAABBTree>(new TAABBTree(*(Other.DirtyElementTree)))
```

<a id="sym-1401479"></a>

## Chaos::TAABBTree::DeepAssign

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 3874 · function

```
void Chaos::TAABBTree::DeepAssign(const ISpatialAcceleration<TPayloadType,T,3> & Other)
```

AST · строки 3874–3878

```
3876 Вызывает check(Other.GetType() == ESpatialAcceleration::AABBTree)
3877 Записывает в *this значение static_cast<const TAABBTree&>(Other)
```

<a id="sym-1401480"></a>

## Chaos::TAABBTree::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 3880 · function

```
TAABBTree & Chaos::TAABBTree::operator =(const TAABBTree & Rhs)
```

Границы Ctags · строки 3880–3937

```
3882 Вызывает ISpatialAcceleration<TPayloadType, T, 3>::DeepAssign(Rhs)
3883 Вызывает ensure(Rhs.WorkStack.Num() == 0)
3886 Вызывает WorkStack.Empty()
3887 Вызывает WorkPool.Empty()
3888 Вызывает WorkPoolFreeList.Empty()
3889 Если (this != &Rhs)
3891   Записывает в Nodes значение Rhs.Nodes
3892   Записывает в Leaves значение Rhs.Leaves
3893   Записывает в DirtyElements значение Rhs.DirtyElements
3894   Записывает в bDynamicTree значение Rhs.bDynamicTree
3895   Записывает в RootNode значение Rhs.RootNode
3896   Записывает в FirstFreeInternalNode значение Rhs.FirstFreeInternalNode
3897   Записывает в FirstFreeLeafNode значение Rhs.FirstFreeLeafNode
3899   Записывает в CellHashToFlatArray значение Rhs.CellHashToFlatArray
3900   Записывает в FlattenedCellArrayOfDirtyIndices значение Rhs.FlattenedCellArrayOfDirtyIndices
3901   Записывает в DirtyElementsGridOverflow значение Rhs.DirtyElementsGridOverflow
3902   Записывает в TreeStats значение Rhs.TreeStats
3903   Записывает в TreeExpensiveStats значение Rhs.TreeExpensiveStats
3905   Записывает в DirtyElementGridCellSize значение Rhs.DirtyElementGridCellSize
3906   Записывает в DirtyElementGridCellSizeInv значение Rhs.DirtyElementGridCellSizeInv
3907   Записывает в DirtyElementMaxGridCellQueryCount значение Rhs.DirtyElementMaxGridCellQueryCount
3908   Записывает в DirtyElementMaxPhysicalSizeInCells значение Rhs.DirtyElementMaxPhysicalSizeInCells
3909   Записывает в DirtyElementMaxCellCapacity значение Rhs.DirtyElementMaxCellCapacity
3911   Записывает в GlobalPayloads значение Rhs.GlobalPayloads
3912   Записывает в PayloadToInfo значение Rhs.PayloadToInfo
3913   Записывает в MaxChildrenInLeaf значение Rhs.MaxChildrenInLeaf
3914   Записывает в MaxTreeDepth значение Rhs.MaxTreeDepth
3915   Записывает в MaxPayloadBounds значение Rhs.MaxPayloadBounds
3916   Записывает в MaxNumToProcess значение Rhs.MaxNumToProcess
3917   Записывает в NumProcessedThisSlice значение Rhs.NumProcessedThisSlice
3918   Записывает в StartSliceTimeStamp значение Rhs.StartSliceTimeStamp
3919   Записывает в bModifyingTreeMultiThreadingFastCheck значение Rhs.bModifyingTreeMultiThreadingFastCheck
3920   Записывает в bShouldRebuild значение Rhs.bShouldRebuild
3921   Записывает в bBuildOverlapCache значение Rhs.bBuildOverlapCache
3922   Если (Rhs.DirtyElementTree)
3924     Если (!DirtyElementTree)
3926       Записывает в DirtyElementTree значение TUniquePtr<TAABBTree>(new TAABBTree())
3928     Записывает в *DirtyElementTree значение *Rhs.DirtyElementTree
3930   Иначе
3932     Записывает в DirtyElementTree значение nullptr
3936 Возвращает *this
```

<a id="sym-1401481"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTree.h, строка 4013 · function

```
FArchive & Chaos::operator <<(FChaosArchive & Ar,TAABBTree<TPayloadType,TLeafType,bMutable,T,StorageTraits> & AABBTree)
```

Границы Ctags · строки 4013–4017

```
4015 Вызывает AABBTree.Serialize(Ar)
4016 Возвращает Ar
```

<a id="sym-1401482"></a>

## Chaos::InterleaveWithZeros

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTreeDirtyGridUtils.h, строка 12 · function

```
uint32 Chaos::InterleaveWithZeros(uint16 input)
```

AST · строки 12–20

```
14 Объявляет — uint32 Intermediate = (uint32)input;
15 Записывает в Intermediate значение (Intermediate ^ (Intermediate << 8)) & 0x00ff00ff
16 Записывает в Intermediate значение (Intermediate ^ (Intermediate << 4)) & 0x0f0f0f0f
17 Записывает в Intermediate значение (Intermediate ^ (Intermediate << 2)) & 0x33333333
18 Записывает в Intermediate значение (Intermediate ^ (Intermediate << 1)) & 0x55555555
19 Возвращает Intermediate
```

<a id="sym-1401483"></a>

## Chaos::GetDirtyCellIndexFromWorldCoordinate

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTreeDirtyGridUtils.h, строка 22 · function

```
int64 Chaos::GetDirtyCellIndexFromWorldCoordinate(FReal Coordinate,FReal DirtyElementGridCellSizeInv)
```

AST · строки 22–29

```
24 Объявляет — FReal CellIndex = Coordinate * DirtyElementGridCellSizeInv;
27 Объявляет — FReal FloatingPointMaxCellIndexError = FMath::Abs(CellIndex) * std::numeric_limits<FReal>::epsilon();
28 Возвращает (int64)(FMath::Floor(CellIndex + FloatingPointMaxCellIndexError))
```

<a id="sym-1401484"></a>

## Chaos::HashCell

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTreeDirtyGridUtils.h, строка 31 · function

```
int32 Chaos::HashCell(int64 XCell,int64 YCell)
```

AST · строки 31–34

```
33 Возвращает (int32)(InterleaveWithZeros((uint16)XCell) | (InterleaveWithZeros((uint16)YCell) << 1))
```

<a id="sym-1401485"></a>

## Chaos::HashCoordinates

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTreeDirtyGridUtils.h, строка 36 · function

```
int32 Chaos::HashCoordinates(FReal Xcoordinate,FReal Ycoordinate,FReal DirtyElementGridCellSizeInv)
```

AST · строки 36–43

```
39 Объявляет — int64 X = GetDirtyCellIndexFromWorldCoordinate(Xcoordinate,DirtyElementGridCellSizeInv);
40 Объявляет — int64 Y = GetDirtyCellIndexFromWorldCoordinate(Ycoordinate,DirtyElementGridCellSizeInv);
42 Возвращает HashCell(X, Y)
```

<a id="sym-1401486"></a>

## Chaos::TooManyOverlapQueryCells

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTreeDirtyGridUtils.h, строка 46 · function

```
bool Chaos::TooManyOverlapQueryCells(const TAABB<T,3> & AABB,FReal DirtyElementGridCellSizeInv,int32 MaximumOverlap)
```

AST · строки 46–66

```
48 Объявляет — const int64 CellStartX = GetDirtyCellIndexFromWorldCoordinate(AABB.Min().X, DirtyElementGridCellSizeInv);
49 Объявляет — const int64 CellStartY = GetDirtyCellIndexFromWorldCoordinate(AABB.Min().Y, DirtyElementGridCellSizeInv);
51 Объявляет — const int64 CellEndX = GetDirtyCellIndexFromWorldCoordinate(AABB.Max().X, DirtyElementGridCellSizeInv);
52 Объявляет — const int64 CellEndY = GetDirtyCellIndexFromWorldCoordinate(AABB.Max().Y, DirtyElementGridCellSizeInv);
54 Если (ensure(CellEndX >= CellStartX && CellEndY >= CellStartY))
56   Объявляет — const uint64 XsampleCount = (CellEndX - CellStartX) + 1;
57   Объявляет — const uint64 YsampleCount = (CellEndY - CellStartY) + 1;
58   Если ((XsampleCount <= (uint64)MaximumOverlap) && (YsampleCount <= (uint64)MaximumOverlap) && (XsampleCount * YsampleCount <= (uint64)MaximumOverlap))
62     Возвращает false
65 Возвращает true
```

<a id="sym-1401487"></a>

## Chaos::DoForOverlappedCells

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTreeDirtyGridUtils.h, строка 69 · function

```
bool Chaos::DoForOverlappedCells(const TAABB<T,3> & AABB,FReal DirtyElementGridCellSize,FReal DirtyElementGridCellSizeInv,FunctionType Function)
```

AST · строки 69–88

```
71 Объявляет — int64 CellStartX = GetDirtyCellIndexFromWorldCoordinate(AABB.Min().X, DirtyElementGridCellSizeInv);
72 Объявляет — int64 CellStartY = GetDirtyCellIndexFromWorldCoordinate(AABB.Min().Y, DirtyElementGridCellSizeInv);
74 Объявляет — int64 CellEndX = GetDirtyCellIndexFromWorldCoordinate(AABB.Max().X, DirtyElementGridCellSizeInv);
75 Объявляет — int64 CellEndY = GetDirtyCellIndexFromWorldCoordinate(AABB.Max().Y, DirtyElementGridCellSizeInv);
77 Цикл — for (int64 X = CellStartX; X <= CellEndX; X++)
79   Цикл — for (int64 Y = CellStartY; Y <= CellEndY; Y++)
81     Если (!Function(HashCell(X, Y)))
83       Возвращает false
87 Возвращает true
```

<a id="sym-1401488"></a>

## Chaos::DoForOverlappedCellsExclude

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTreeDirtyGridUtils.h, строка 92 · function

```
bool Chaos::DoForOverlappedCellsExclude(const TAABB<T,3> & AABB,const TAABB<T,3> & AABBExclude,FReal DirtyElementGridCellSize,FReal DirtyElementGridCellSizeInv,FunctionType Function)
```

AST · строки 92–130

```
95 Объявляет — int64 NewCellStartX = GetDirtyCellIndexFromWorldCoordinate((FReal)AABB.Min().X, DirtyElementGridCellSizeInv);
96 Объявляет — int64 NewCellStartY = GetDirtyCellIndexFromWorldCoordinate((FReal)AABB.Min().Y, DirtyElementGridCellSizeInv);
98 Объявляет — int64 NewCellEndX = GetDirtyCellIndexFromWorldCoordinate((FReal)AABB.Max().X, DirtyElementGridCellSizeInv);
99 Объявляет — int64 NewCellEndY = GetDirtyCellIndexFromWorldCoordinate((FReal)AABB.Max().Y, DirtyElementGridCellSizeInv);
101 Объявляет — int64 OldCellStartX = GetDirtyCellIndexFromWorldCoordinate((FReal)AABBExclude.Min().X, DirtyElementGridCellSizeInv);
102 Объявляет — int64 OldCellStartY = GetDirtyCellIndexFromWorldCoordinate((FReal)AABBExclude.Min().Y, DirtyElementGridCellSizeInv);
104 Объявляет — int64 OldCellEndX = GetDirtyCellIndexFromWorldCoordinate((FReal)AABBExclude.Max().X, DirtyElementGridCellSizeInv);
105 Объявляет — int64 OldCellEndY = GetDirtyCellIndexFromWorldCoordinate((FReal)AABBExclude.Max().Y, DirtyElementGridCellSizeInv);
108 Если (OldCellStartX <= NewCellStartX && OldCellStartY <= NewCellStartY && OldCellEndX >= NewCellEndX && OldCellEndY >= NewCellEndY)
113   Возвращает true
116 Цикл — for (int64 X = NewCellStartX; X <= NewCellEndX; X++)
118   Цикл — for (int64 Y = NewCellStartY; Y <= NewCellEndY; Y++)
120     Если (!(X >= OldCellStartX && X <= OldCellEndX && Y >= OldCellStartY && Y <= OldCellEndY))
122       Если (!Function(HashCell(X, Y)))
124         Возвращает false
129 Возвращает true
```

<a id="sym-1401489"></a>

## Chaos::FindInSortedArray

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTreeDirtyGridUtils.h, строка 132 · function

```
int32 Chaos::FindInSortedArray(const TArray<int32> & Array,int32 FindValue,int32 StartIndex,int32 EndIndex)
```

AST · строки 132–159

```
134 Объявляет — int32 TestIndex = (EndIndex + StartIndex) / 2;
135 Объявляет — int32 TestValue = Array[TestIndex];
136 Если (TestValue == FindValue)
138   Возвращает TestIndex
141 Если (StartIndex == EndIndex)
143   Возвращает INDEX_NONE
146 Если (TestValue < FindValue)
149   Возвращает FindInSortedArray(Array, FindValue, TestIndex + 1, EndIndex)
152 Если (StartIndex == TestIndex)
154   Возвращает INDEX_NONE
158 Возвращает FindInSortedArray(Array, FindValue, StartIndex, TestIndex - 1)
```

<a id="sym-1401490"></a>

## Chaos::FindInsertIndexIntoSortedArray

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTreeDirtyGridUtils.h, строка 161 · function

```
int32 Chaos::FindInsertIndexIntoSortedArray(const TArray<int32> & Array,int32 FindValue,int32 StartIndex,int32 EndIndex)
```

AST · строки 161–188

```
163 Объявляет — int32 TestIndex = (EndIndex + StartIndex) / 2;
164 Объявляет — int32 TestValue = Array[TestIndex];
165 Если (TestValue == FindValue)
167   Возвращает INDEX_NONE
170 Если (StartIndex == EndIndex)
172   Возвращает FindValue > TestValue ? StartIndex + 1 : StartIndex
175 Если (TestValue < FindValue)
178   Возвращает FindInsertIndexIntoSortedArray(Array, FindValue, TestIndex + 1, EndIndex)
181 Если (StartIndex == TestIndex)
183   Возвращает TestIndex
187 Возвращает FindInsertIndexIntoSortedArray(Array, FindValue, StartIndex, TestIndex - 1)
```

<a id="sym-1401491"></a>

## Chaos::InsertValueIntoSortedSubArray

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTreeDirtyGridUtils.h, строка 192 · function

```
bool Chaos::InsertValueIntoSortedSubArray(TArray<int32> & Array,int32 Value,int32 StartIndex,int32 Count)
```

AST · строки 192–218

```
195 Если (Count > 0)
197   Объявляет — int32 EndIndex = StartIndex + Count - 1;
198   Объявляет — int32 InsertIndex = FindInsertIndexIntoSortedArray(Array, Value, StartIndex, EndIndex);
200   Если (InsertIndex != INDEX_NONE)
202     Цикл — for (int32 Index = EndIndex + 1; Index > InsertIndex; Index--)
204       Записывает в Array[Index] значение Array[Index - 1]
206     Записывает в Array[InsertIndex] значение Value
208   Иначе
210     Возвращает false
213 Иначе
215   Записывает в Array[StartIndex] значение Value
217 Возвращает true
```

<a id="sym-1401492"></a>

## Chaos::DeleteValueFromSortedSubArray

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTreeDirtyGridUtils.h, строка 223 · function

```
bool Chaos::DeleteValueFromSortedSubArray(TArray<int32> & Array,int32 Value,int32 StartIndex,int32 Count)
```

AST · строки 223–239

```
225 Если (ensure(Count > 0))
227   Объявляет — int32 EndIndex = StartIndex + Count - 1;
228   Объявляет — int32 DeleteIndex = FindInSortedArray(Array, Value, StartIndex, EndIndex);
229   Если (DeleteIndex != INDEX_NONE)
231     Цикл — for (int32 Index = DeleteIndex; Index < EndIndex; Index++)
233       Записывает в Array[Index] значение Array[Index + 1]
235     Возвращает true
238 Возвращает false
```

<a id="sym-1401493"></a>

## Chaos::TooManySweepQueryCells

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTreeDirtyGridUtils.h, строка 241 · function

```
bool Chaos::TooManySweepQueryCells(const TVec3<FReal> & QueryHalfExtents,const FVec3 & StartPoint,const FVec3 & Dir,FReal Length,FReal DirtyElementGridCellSizeInv,int32 DirtyElementMaxGridCellQueryCount)
```

AST · строки 241–253

```
243 Если (Length > (FReal)TNumericLimits<uint64>::Max())
245   Возвращает true
248 Объявляет — const uint64 EstimatedNumberOfCells = ((uint64)(QueryHalfExtents.X * 2 * DirtyElementGridCellSizeInv) + 2) * ((uint64)(QueryHalfExtents.Y * 2 * DirtyElementGridCellSizeInv) + 2) + ((uint64)(FMath::Max(QueryHalfExtents.X, QueryHalfExtents.Y) * 2 * DirtyElementGridCellSizeInv) + 2) * ((uint64)(Length * DirtyElementGridCellSizeInv) + 2);
252 Возвращает EstimatedNumberOfCells > (uint64)DirtyElementMaxGridCellQueryCount
```

<a id="sym-1401494"></a>

## Chaos::DoForSweepIntersectCellsImp

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTreeDirtyGridUtils.h, строка 259 · function

```
void Chaos::DoForSweepIntersectCellsImp(const FReal QueryHalfExtentsX,const FReal QueryHalfExtentsY,const FReal StartPointX,const FReal StartPointY,const FReal RayX,const FReal RayY,FReal DirtyElementGridCellSize,FReal DirtyElementGridCellSizeInv,FunctionType InFunction)
```

AST · строки 259–439

```
281 Объявляет — const int64 ReferenceCellIndexX = GetDirtyCellIndexFromWorldCoordinate(StartPointX, DirtyElementGridCellSizeInv);
282 Объявляет — const int64 ReferenceCellIndexY = GetDirtyCellIndexFromWorldCoordinate(StartPointY, DirtyElementGridCellSizeInv);
283 Объявляет — const TVector<FReal, 2> LocalCoordinatesOrigin{ (FReal)ReferenceCellIndexX * DirtyElementGridCellSize, (FReal)ReferenceCellIndexY * DirtyElementGridCellSize};
284 Объявляет — const TVector<FReal, 2> StartPointLocal{ StartPointX - LocalCoordinatesOrigin.X, StartPointY - LocalCoordinatesOrigin.Y };
285 Объявляет — const TVector<FReal, 2> EndPointLocal{ StartPointLocal.X + RayX, StartPointLocal.Y + RayY};
287 Объявляет — FReal DeltaX = RayX;
288 Объявляет — FReal DeltaY = RayY;
290 Объявляет — FReal AbsDx = FMath::Abs(DeltaX);
291 Объявляет — FReal AbsDy = FMath::Abs(DeltaY);
293 Объявляет — bool DxTooSmall = AbsDx <= UE_SMALL_NUMBER;
294 Объявляет — bool DyTooSmall = AbsDy <= UE_SMALL_NUMBER;
296 Объявляет — int64 DeltaCelIndexX;
297 Объявляет — int64 DeltaCelIndexY;
298 Объявляет — FReal DtDy = 0;
299 Объявляет — FReal DtDx = 0;
301 Если (DxTooSmall)
304   Записывает в DeltaCelIndexX значение 1
305   Записывает в DeltaCelIndexY значение 1
307 Иначе
309   Записывает в DeltaCelIndexX значение DeltaX >= 0 ? 1 : -1
310   Записывает в DeltaCelIndexY значение DeltaY >= 0 ? 1 : -1
316 Записывает в DtDx значение (FReal)DeltaCelIndexX
317 Записывает в DtDy значение DyTooSmall ? 1 : (FReal)DeltaCelIndexX * DeltaX / DeltaY
320 Объявляет — FReal XEndPointExpanded = EndPointLocal.X + (DeltaCelIndexX >= 0 ? QueryHalfExtentsX : -QueryHalfExtentsX);
321 Объявляет — FReal YEndPointExpanded = EndPointLocal.Y + (DeltaCelIndexY >= 0 ? QueryHalfExtentsY : -QueryHalfExtentsY);
322 Объявляет — FReal XStartPointExpanded = StartPointLocal.X + (DeltaCelIndexX >= 0 ? -QueryHalfExtentsX : QueryHalfExtentsX);
323 Объявляет — FReal YStartPointExpanded = StartPointLocal.Y + (DeltaCelIndexY >= 0 ? -QueryHalfExtentsY : QueryHalfExtentsY);
324 Объявляет — int64 TurningPointForLine1;
325 Записывает в TurningPointForLine1 значение GetDirtyCellIndexFromWorldCoordinate(StartPointLocal.X + (DeltaCelIndexX >= 0 ? QueryHalfExtentsX : -QueryHalfExtentsX), DirtyElementGridCellSizeInv)
328 Объявляет — FReal X0 = XStartPointExpanded;
329 Объявляет — FReal Y0 = YStartPointExpanded + QueryHalfExtentsY * (FReal)DeltaCelIndexY * 2;
332 Объявляет — FReal X1 = XStartPointExpanded;
333 Объявляет — FReal Y1 = YStartPointExpanded;
335 Объявляет — int64 CurrentCellIndexX0 = GetDirtyCellIndexFromWorldCoordinate(X0 + LocalCoordinatesOrigin.X, DirtyElementGridCellSizeInv);
336 Объявляет — int64 CurrentCellIndexY0 = GetDirtyCellIndexFromWorldCoordinate(Y0 + LocalCoordinatesOrigin.Y, DirtyElementGridCellSizeInv);
338 Объявляет — int64 CurrentCellIndexX1 = GetDirtyCellIndexFromWorldCoordinate(X1 + LocalCoordinatesOrigin.X, DirtyElementGridCellSizeInv);
339 Объявляет — int64 CurrentCellIndexY1 = GetDirtyCellIndexFromWorldCoordinate(Y1 + LocalCoordinatesOrigin.Y, DirtyElementGridCellSizeInv);
341 Объявляет — int64 LastCellIndexX = GetDirtyCellIndexFromWorldCoordinate(XEndPointExpanded + LocalCoordinatesOrigin.X, DirtyElementGridCellSizeInv);
342 Объявляет — int64 LastCellIndexY = GetDirtyCellIndexFromWorldCoordinate(YEndPointExpanded + LocalCoordinatesOrigin.Y, DirtyElementGridCellSizeInv);
347 Если (DxTooSmall)
349   Записывает в LastCellIndexY значение FMath::Max(CurrentCellIndexY0, LastCellIndexY)
352 Объявляет — bool Done = false;
353 Цикл с условием — while (!Done)
357   Если (CurrentCellIndexY0 * DeltaCelIndexY < LastCellIndexY * DeltaCelIndexY && !DyTooSmall)
359     Объявляет — FReal CrossingVerticleCellBorderT = std::numeric_limits<FReal>::max();
360     Объявляет — FReal CrossingHorizontalCellBorderT = std::numeric_limits<FReal>::max();
361     Записывает в CrossingVerticleCellBorderT значение DtDx * ((FReal)(CurrentCellIndexX0 - ReferenceCellIndexX + (DeltaCelIndexX > 0 ? 1 : 0)) * DirtyElementGridCellSize - X0)
362     Записывает в CrossingHorizontalCellBorderT значение DtDy * ((FReal)(CurrentCellIndexY0 - ReferenceCellIndexY + (DeltaCelIndexY > 0 ? 1 : 0)) * DirtyElementGridCellSize - Y0)
363     Если (CrossingHorizontalCellBorderT < CrossingVerticleCellBorderT)
365       Обновляет X0 операцией += с CrossingHorizontalCellBorderT * (1 / DtDx)
366       Обновляет Y0 операцией += с CrossingHorizontalCellBorderT * (1 / DtDy)
367       Обновляет CurrentCellIndexY0 операцией += с DeltaCelIndexY
371   Цикл — for (int64 CurrentFillCellIndexY = CurrentCellIndexY1; CurrentFillCellIndexY * DeltaCelIndexY <= CurrentCellIndexY0 * DeltaCelIndexY; CurrentFillCellIndexY += DeltaCelIndexY)
373     Вызывает InFunction((FReal)CurrentCellIndexX0 * DirtyElementGridCellSize, (FReal)CurrentFillCellIndexY * DirtyElementGridCellSize)
378   Если (CurrentCellIndexY0 != LastCellIndexY && !DyTooSmall)
380     Объявляет — FReal CrossingVerticleCellBorderT = std::numeric_limits<FReal>::max();
381     Записывает в CrossingVerticleCellBorderT значение DtDx * ((FReal)(CurrentCellIndexX0 - ReferenceCellIndexX + (DeltaCelIndexX > 0 ? 1 : 0)) * DirtyElementGridCellSize - X0)
382     Обновляет X0 операцией += с CrossingVerticleCellBorderT * (1 / DtDx)
383     Обновляет Y0 операцией += с CrossingVerticleCellBorderT * (1 / DtDy)
385   Иначе
387     Обновляет X0 операцией += с DirtyElementGridCellSize * (FReal)DeltaCelIndexX
392   Если (CurrentCellIndexX1 != LastCellIndexX)
394     Если ((CurrentCellIndexX1 - ReferenceCellIndexX) * DeltaCelIndexX < TurningPointForLine1 * DeltaCelIndexX)
396       Обновляет X1 операцией += с DirtyElementGridCellSize * (FReal)DeltaCelIndexX
398     Иначе
400       Если ((CurrentCellIndexX1 - ReferenceCellIndexX) == TurningPointForLine1)
403         Записывает в X1 значение StartPointLocal.X + (DeltaCelIndexX >= 0 ? QueryHalfExtentsX : -QueryHalfExtentsX)
406       Объявляет — FReal CrossingVerticleCellBorderT = std::numeric_limits<FReal>::max();
407       Объявляет — FReal CrossingHorizontalCellBorderT = std::numeric_limits<FReal>::max();
408       Если (!DxTooSmall)
410         Записывает в CrossingVerticleCellBorderT значение DtDx * ((FReal)(CurrentCellIndexX1 - ReferenceCellIndexX + (DeltaCelIndexX > 0 ? 1 : 0)) * DirtyElementGridCellSize - X1)
413       Если (!DyTooSmall)
415         Записывает в CrossingHorizontalCellBorderT значение DtDy * ((FReal)(CurrentCellIndexY1 - ReferenceCellIndexY + (DeltaCelIndexY > 0 ? 1 : 0)) * DirtyElementGridCellSize - Y1)
418       Если (CrossingHorizontalCellBorderT < CrossingVerticleCellBorderT)
420         Обновляет CurrentCellIndexY1 операцией += с DeltaCelIndexY
423       Если (!DxTooSmall)
425         Обновляет X1 операцией += с CrossingVerticleCellBorderT * (1 / DtDx)
428       Если (!DyTooSmall)
430         Обновляет Y1 операцией += с CrossingVerticleCellBorderT * (1 / DtDy)
433     Обновляет CurrentCellIndexX1 операцией += с DeltaCelIndexX
436   Обновляет CurrentCellIndexX0 операцией += с DeltaCelIndexX
437   Записывает в Done значение (CurrentCellIndexY0 == LastCellIndexY) && (DeltaCelIndexX * CurrentCellIndexX0 > LastCellIndexX * DeltaCelIndexX)
```

<a id="sym-1401495"></a>

## Chaos::DoForSweepIntersectCells

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTreeDirtyGridUtils.h, строка 442 · function

```
void Chaos::DoForSweepIntersectCells(const FVec3 QueryHalfExtents,const FVec3 & StartPoint,const FVec3 & Dir,FReal Length,FReal DirtyElementGridCellSize,FReal DirtyElementGridCellSizeInv,FunctionType InFunction)
```

AST · строки 442–481

```
444 Объявляет — FReal AbsDx = FMath::Abs(Dir.X * Length);
445 Объявляет — FReal AbsDy = FMath::Abs(Dir.Y * Length);
447 Объявляет — bool XDirectionDominant = AbsDx >= AbsDy;
450 Если (AbsDx <= UE_SMALL_NUMBER && AbsDy <= UE_SMALL_NUMBER)
453   Объявляет — const FAABB3 QueryBounds(StartPoint- QueryHalfExtents, StartPoint + QueryHalfExtents);
455   Объявляет — const int64 CellStartX = GetDirtyCellIndexFromWorldCoordinate(QueryBounds.Min().X, DirtyElementGridCellSizeInv);
456   Объявляет — const int64 CellStartY = GetDirtyCellIndexFromWorldCoordinate(QueryBounds.Min().Y, DirtyElementGridCellSizeInv);
457   Объявляет — const int64 CellEndX = GetDirtyCellIndexFromWorldCoordinate(QueryBounds.Max().X, DirtyElementGridCellSizeInv);
458   Объявляет — const int64 CellEndY = GetDirtyCellIndexFromWorldCoordinate(QueryBounds.Max().Y, DirtyElementGridCellSizeInv);
460   Цикл — for (int64 X = CellStartX; X <= CellEndX; X++)
462     Цикл — for (int64 Y = CellStartY; Y <= CellEndY; Y++)
464       Вызывает InFunction((FReal)X * DirtyElementGridCellSize, (FReal)Y * DirtyElementGridCellSize)
468 Иначе
470   Если (XDirectionDominant)
472     Вызывает DoForSweepIntersectCellsImp(QueryHalfExtents.X, QueryHalfExtents.Y, StartPoint.X, StartPoint.Y, Dir.X * Length, Dir.Y * Length, DirtyElementGridCellSize, DirtyElementGridCellSizeInv, InFunction)
474   Иначе
477     Вызывает DoForSweepIntersectCellsImp(QueryHalfExtents.Y, QueryHalfExtents.X, StartPoint.Y, StartPoint.X, Dir.Y * Length, Dir.X * Length, DirtyElementGridCellSize, DirtyElementGridCellSizeInv, [&](auto X, auto Y) {InFunction(Y, X); })
```

<a id="sym-1401496"></a>

## Chaos::DoForSweepIntersectCells::__anon36cfb7cc0102

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTreeDirtyGridUtils.h, строка 477 · function

```
Chaos::DoForSweepIntersectCells::__anon36cfb7cc0102(auto X, auto Y)
```

Лямбда AST · строки 477–477

```
477 Захват лямбды — [&]
477 Вызывает InFunction(Y, X)
```

<a id="sym-1401497"></a>

## Chaos::TooManyRaycastQueryCells

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTreeDirtyGridUtils.h, строка 483 · function

```
bool Chaos::TooManyRaycastQueryCells(const FVec3 & StartPoint,const FVec3 & Dir,const FReal Length,FReal DirtyElementGridCellSizeInv,int32 DirtyElementMaxGridCellQueryCount)
```

AST · строки 483–513

```
485 Если (Length > (FReal)TNumericLimits<uint64>::Max() || DirtyElementGridCellSizeInv == 0)
487   Возвращает true
490 Объявляет — FVec3 EndPoint = StartPoint + Length * Dir;
492 Объявляет — const FReal ElementAbsLimit = (FReal)TNumericLimits<int64>::Max() / DirtyElementGridCellSizeInv;
493 Если (StartPoint.GetAbsMax() >= ElementAbsLimit || EndPoint.GetAbsMax() >= ElementAbsLimit)
495   Возвращает true
498 Объявляет — int64 FirstCellIndexX = GetDirtyCellIndexFromWorldCoordinate(StartPoint.X, DirtyElementGridCellSizeInv);
499 Объявляет — int64 FirstCellIndexY = GetDirtyCellIndexFromWorldCoordinate(StartPoint.Y, DirtyElementGridCellSizeInv);
501 Объявляет — int64 LastCellIndexX = GetDirtyCellIndexFromWorldCoordinate(EndPoint.X, DirtyElementGridCellSizeInv);
502 Объявляет — int64 LastCellIndexY = GetDirtyCellIndexFromWorldCoordinate(EndPoint.Y, DirtyElementGridCellSizeInv);
505 Объявляет — uint64 CellCount = FMath::Abs(FirstCellIndexX - LastCellIndexX) + FMath::Abs(FirstCellIndexY - LastCellIndexY);
507 Если (CellCount > (uint64)DirtyElementMaxGridCellQueryCount)
509   Возвращает true
512 Возвращает false
```

<a id="sym-1401498"></a>

## Chaos::DoForRaycastIntersectCells

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBTreeDirtyGridUtils.h, строка 516 · function

```
void Chaos::DoForRaycastIntersectCells(const FVec3 & StartPoint,const FVec3 & Dir,FReal Length,FReal DirtyElementGridCellSize,FReal DirtyElementGridCellSizeInv,FunctionType InFunction)
```

AST · строки 516–617

```
518 Объявляет — const int64 FirstCellIndexX = GetDirtyCellIndexFromWorldCoordinate(StartPoint.X, DirtyElementGridCellSizeInv);
519 Объявляет — const int64 FirstCellIndexY = GetDirtyCellIndexFromWorldCoordinate(StartPoint.Y, DirtyElementGridCellSizeInv);
521 Объявляет — int64 CurrentCellIndexX = FirstCellIndexX;
522 Объявляет — int64 CurrentCellIndexY = FirstCellIndexY;
525 Объявляет — const FVec3 LocalCoordinatesOrigin{ (FReal)CurrentCellIndexX * DirtyElementGridCellSize, (FReal)CurrentCellIndexY * DirtyElementGridCellSize, StartPoint.Z};
527 Объявляет — const FVec3 StartPointLocal = StartPoint - LocalCoordinatesOrigin;
529 Объявляет — const FVec3 EndPointLocal = StartPointLocal + Length * Dir;
530 Объявляет — const FVec3 EndPoint = LocalCoordinatesOrigin + EndPointLocal;
531 Объявляет — int64 LastCellIndexX = GetDirtyCellIndexFromWorldCoordinate(EndPoint.X, DirtyElementGridCellSizeInv);
532 Объявляет — int64 LastCellIndexY = GetDirtyCellIndexFromWorldCoordinate(EndPoint.Y, DirtyElementGridCellSizeInv);
534 Объявляет — FReal DeltaX = EndPointLocal.X - StartPointLocal.X;
535 Объявляет — FReal DeltaY = EndPointLocal.Y - StartPointLocal.Y;
537 Объявляет — FReal AbsDx = FMath::Abs(DeltaX);
538 Объявляет — FReal AbsDy = FMath::Abs(DeltaY);
540 Объявляет — bool DxTooSmall = AbsDx <= UE_SMALL_NUMBER;
541 Объявляет — bool DyTooSmall = AbsDy <= UE_SMALL_NUMBER;
543 Если (DxTooSmall && DyTooSmall)
545   Вызывает InFunction(HashCoordinates(StartPoint.X, StartPoint.Y, DirtyElementGridCellSizeInv))
546   Завершает вызов без значения
549 Объявляет — int DeltaCelIndexX = DeltaX >= 0 ? 1 : -1;
550 Объявляет — int DeltaCelIndexY = DeltaY >= 0 ? 1 : -1;
552 Объявляет — FReal DtDy = 0;
553 Объявляет — FReal DtDx = 0;
555 Объявляет — bool XDirectionDominant = AbsDx >= AbsDy;
559 Если (XDirectionDominant)
561   Записывает в DtDx значение (FReal)DeltaCelIndexX
562   Записывает в DtDy значение DyTooSmall ? 1 : (FReal)DeltaCelIndexX * DeltaX / DeltaY
564 Иначе
566   Записывает в DtDx значение DxTooSmall ? 1 : (FReal)DeltaCelIndexY * DeltaY / DeltaX
567   Записывает в DtDy значение (FReal)DeltaCelIndexY
571 Объявляет — FReal X = StartPointLocal.X;
572 Объявляет — FReal Y = StartPointLocal.Y;
574 Объявляет — bool Done = false;
575 Цикл с условием — while (!Done)
577   Вызывает InFunction(HashCell(CurrentCellIndexX, CurrentCellIndexY))
578   Объявляет — FReal CrossingVerticleCellBorderT = std::numeric_limits<FReal>::max();
579   Объявляет — FReal CrossingHorizontalCellBorderT = std::numeric_limits<FReal>::max();
580   Если (!DxTooSmall)
582     Записывает в CrossingVerticleCellBorderT значение DtDx * ((FReal)(CurrentCellIndexX - FirstCellIndexX + (DeltaCelIndexX > 0 ? 1 : 0)) * DirtyElementGridCellSize - X)
585   Если (!DyTooSmall)
587     Записывает в CrossingHorizontalCellBorderT значение DtDy * ((FReal)(CurrentCellIndexY - FirstCellIndexY + (DeltaCelIndexY > 0 ? 1 : 0)) * DirtyElementGridCellSize - Y)
590   Объявляет — FReal SmallestT;
591   Если (CrossingVerticleCellBorderT <= CrossingHorizontalCellBorderT)
593     Обновляет CurrentCellIndexX операцией += с DeltaCelIndexX
594     Записывает в SmallestT значение CrossingVerticleCellBorderT
596   Иначе
598     Обновляет CurrentCellIndexY операцией += с DeltaCelIndexY
599     Записывает в SmallestT значение CrossingHorizontalCellBorderT
602   Если (!DxTooSmall)
604     Обновляет X операцией += с SmallestT * (1 / DtDx)
607   Если (!DyTooSmall)
609     Обновляет Y операцией += с SmallestT * (1 / DtDy)
612   Если (DeltaCelIndexX * CurrentCellIndexX > DeltaCelIndexX * LastCellIndexX || DeltaCelIndexY * CurrentCellIndexY > DeltaCelIndexY * LastCellIndexY)
614     Записывает в Done значение true
```

<a id="sym-1401499"></a>

## Chaos::FAABBVectorized::FAABBVectorized

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBVectorized.h, строка 18 · function

```
Chaos::FAABBVectorized::FAABBVectorized()
```

AST · строки 18–22

```
20 Записывает в Min значение GlobalVectorConstants::BigNumber
21 Записывает в Max значение VectorNegate(GlobalVectorConstants::BigNumber)
```

<a id="sym-1401500"></a>

## Chaos::FAABBVectorized::FAABBVectorized

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBVectorized.h, строка 24 · function

```
Chaos::FAABBVectorized::FAABBVectorized(const VectorRegister4Float & InMin,const VectorRegister4Float & InMax)
```

Границы Ctags · строки 24–28

```
27 Пустое тело функции.
```

<a id="sym-1401501"></a>

## Chaos::FAABBVectorized::FAABBVectorized

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBVectorized.h, строка 30 · function

```
Chaos::FAABBVectorized::FAABBVectorized(const TAABB<T,3> & AABB)
```

AST · строки 30–36

```
32 Объявляет — const VectorRegister4Float MinSmid = MakeVectorRegisterFloatFromDouble(MakeVectorRegisterDouble(AABB.Min().X, AABB.Min().Y, AABB.Min().Z, 0.0));
33 Объявляет — const VectorRegister4Float MaxSmid = MakeVectorRegisterFloatFromDouble(MakeVectorRegisterDouble(AABB.Max().X, AABB.Max().Y, AABB.Max().Z, 0.0));
34 Записывает в Min значение MinSmid
35 Записывает в Max значение MaxSmid
```

<a id="sym-1401502"></a>

## Chaos::FAABBVectorized::GetMin

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBVectorized.h, строка 38 · function

```
const VectorRegister4Float & Chaos::FAABBVectorized::GetMin() const
```

Границы Ctags · строки 38–38

```
38 Возвращает Min
```

<a id="sym-1401503"></a>

## Chaos::FAABBVectorized::GetMax

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBVectorized.h, строка 39 · function

```
const VectorRegister4Float & Chaos::FAABBVectorized::GetMax() const
```

Границы Ctags · строки 39–39

```
39 Возвращает Max
```

<a id="sym-1401504"></a>

## Chaos::FAABBVectorized::SetMin

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBVectorized.h, строка 41 · function

```
void Chaos::FAABBVectorized::SetMin(const VectorRegister4Float & InMin)
```

Выполняет присваивание Min из InMin. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 41–41

```
41 Записывает в Min значение InMin
```

<a id="sym-1401505"></a>

## Chaos::FAABBVectorized::SetMax

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBVectorized.h, строка 42 · function

```
void Chaos::FAABBVectorized::SetMax(const VectorRegister4Float & InMax)
```

Выполняет присваивание Max из InMax. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 42–42

```
42 Записывает в Max значение InMax
```

<a id="sym-1401506"></a>

## Chaos::FAABBVectorized::RaycastFast

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBVectorized.h, строка 44 · function

```
bool Chaos::FAABBVectorized::RaycastFast(const VectorRegister4Float & StartPoint,const VectorRegister4Float & InvDir,const VectorRegister4Float & Parallel,const VectorRegister4Float & Length) const
```

AST · строки 44–78

```
46 Объявляет — const VectorRegister4Float StarToMinGTZero = VectorCompareGT(Min, StartPoint);
47 Объявляет — const VectorRegister4Float ZeroGTStarToMax = VectorCompareGT(StartPoint, Max);
48 Объявляет — VectorRegister4Float IsFalse = VectorBitwiseAnd(VectorBitwiseOr(StarToMinGTZero, ZeroGTStarToMax), Parallel);
50 Если (::VectorMaskBits(IsFalse))
52   Возвращает false
55 Объявляет — const VectorRegister4Float StartToMin = VectorSubtract(Min, StartPoint);
56 Объявляет — const VectorRegister4Float StartToMax = VectorSubtract(Max, StartPoint);
57 Объявляет — const VectorRegister4Float StartToMinInvDir = VectorMultiply(StartToMin, InvDir);
58 Объявляет — const VectorRegister4Float StartToMaxInvDir = VectorMultiply(StartToMax, InvDir);
60 Объявляет — const VectorRegister4Float Time1 = VectorBitwiseNotAnd(Parallel, StartToMinInvDir);
61 Объявляет — const VectorRegister4Float Time2 = VectorSelect(Parallel, Length, StartToMaxInvDir);
63 Объявляет — const VectorRegister4Float SortedTime1 = VectorMin(Time1, Time2);
64 Объявляет — const VectorRegister4Float SortedTime2 = VectorMax(Time1, Time2);
66 Объявляет — VectorRegister4Float LatestStartTime = VectorMax(SortedTime1, VectorSwizzle(SortedTime1, 1, 2, 0, 3));
67 Записывает в LatestStartTime значение VectorMax(LatestStartTime, VectorSwizzle(SortedTime1, 2, 0, 1, 3))
68 Записывает в LatestStartTime значение VectorMax(LatestStartTime, VectorZero())
70 Объявляет — VectorRegister4Float EarliestEndTime = VectorMin(SortedTime2, VectorSwizzle(SortedTime2, 1, 2, 0, 3));
71 Записывает в EarliestEndTime значение VectorMin(EarliestEndTime, VectorSwizzle(SortedTime2, 2, 0, 1, 3))
72 Записывает в EarliestEndTime значение VectorMin(EarliestEndTime, Length)
75 Записывает в IsFalse значение VectorCompareGT(LatestStartTime, EarliestEndTime)
77 Возвращает ::VectorMaskBits(IsFalse) == 0
```

<a id="sym-1401507"></a>

## Chaos::FAABBVectorized::Intersects

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBVectorized.h, строка 80 · function

```
bool Chaos::FAABBVectorized::Intersects(const FAABBVectorized & Other) const
```

AST · строки 80–85

```
82 Объявляет — VectorRegister4Float IsFalse = VectorBitwiseOr(VectorCompareGT(Min, Other.GetMax()), VectorCompareGT(Other.GetMin(), Max));
84 Возвращает !static_cast<bool>(::VectorMaskBits(IsFalse))
```

<a id="sym-1401508"></a>

## Chaos::FAABBVectorized::Thicken

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBVectorized.h, строка 87 · function

```
FAABBVectorized & Chaos::FAABBVectorized::Thicken(const VectorRegister4Float & Thickness)
```

Границы Ctags · строки 87–92

```
89 Записывает в Min значение VectorSubtract(Min, Thickness)
90 Записывает в Max значение VectorAdd(Max, Thickness)
91 Возвращает *this
```

<a id="sym-1401509"></a>

## Chaos::FAABBVectorizedDouble::FAABBVectorizedDouble

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBVectorizedDouble.h, строка 18 · function

```
Chaos::FAABBVectorizedDouble::FAABBVectorizedDouble()
```

AST · строки 18–22

```
20 Записывает в Min значение GlobalVectorConstants::DoubleBigNumber
21 Записывает в Max значение VectorNegate(GlobalVectorConstants::DoubleBigNumber)
```

<a id="sym-1401510"></a>

## Chaos::FAABBVectorizedDouble::FAABBVectorizedDouble

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBVectorizedDouble.h, строка 24 · function

```
Chaos::FAABBVectorizedDouble::FAABBVectorizedDouble(const VectorRegister4Double & InMin,const VectorRegister4Double & InMax)
```

Границы Ctags · строки 24–28

```
27 Пустое тело функции.
```

<a id="sym-1401511"></a>

## Chaos::FAABBVectorizedDouble::FAABBVectorizedDouble

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBVectorizedDouble.h, строка 30 · function

```
Chaos::FAABBVectorizedDouble::FAABBVectorizedDouble(const TAABB<T,3> & AABB)
```

AST · строки 30–34

```
32 Записывает в Min значение MakeVectorRegisterDouble(AABB.Min().X, AABB.Min().Y, AABB.Min().Z, 0.0)
33 Записывает в Max значение MakeVectorRegisterDouble(AABB.Max().X, AABB.Max().Y, AABB.Max().Z, 0.0)
```

<a id="sym-1401512"></a>

## Chaos::FAABBVectorizedDouble::GetMin

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBVectorizedDouble.h, строка 36 · function

```
const VectorRegister4Double & Chaos::FAABBVectorizedDouble::GetMin() const
```

Границы Ctags · строки 36–36

```
36 Возвращает Min
```

<a id="sym-1401513"></a>

## Chaos::FAABBVectorizedDouble::GetMax

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBVectorizedDouble.h, строка 37 · function

```
const VectorRegister4Double & Chaos::FAABBVectorizedDouble::GetMax() const
```

Границы Ctags · строки 37–37

```
37 Возвращает Max
```

<a id="sym-1401514"></a>

## Chaos::FAABBVectorizedDouble::SetMin

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBVectorizedDouble.h, строка 39 · function

```
void Chaos::FAABBVectorizedDouble::SetMin(const VectorRegister4Double & InMin)
```

Выполняет присваивание Min из InMin. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 39–39

```
39 Записывает в Min значение InMin
```

<a id="sym-1401515"></a>

## Chaos::FAABBVectorizedDouble::SetMax

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBVectorizedDouble.h, строка 40 · function

```
void Chaos::FAABBVectorizedDouble::SetMax(const VectorRegister4Double & InMax)
```

Выполняет присваивание Max из InMax. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 40–40

```
40 Записывает в Max значение InMax
```

<a id="sym-1401516"></a>

## Chaos::FAABBVectorizedDouble::RaycastFast

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBVectorizedDouble.h, строка 42 · function

```
bool Chaos::FAABBVectorizedDouble::RaycastFast(const VectorRegister4Double & StartPoint,const VectorRegister4Double & InvDir,const VectorRegister4Double & Parallel,const VectorRegister4Double & Length,VectorRegister4Double & LatestStartTime) const
```

AST · строки 42–76

```
44 Объявляет — const VectorRegister4Double StarToMinGTZero = VectorCompareGT(Min, StartPoint);
45 Объявляет — const VectorRegister4Double ZeroGTStarToMax = VectorCompareGT(StartPoint, Max);
46 Объявляет — VectorRegister4Double IsFalse = VectorBitwiseAnd(VectorBitwiseOr(StarToMinGTZero, ZeroGTStarToMax), Parallel);
48 Если (VectorMaskBits(IsFalse))
50   Возвращает false
53 Объявляет — const VectorRegister4Double StartToMin = VectorSubtract(Min, StartPoint);
54 Объявляет — const VectorRegister4Double StartToMax = VectorSubtract(Max, StartPoint);
55 Объявляет — const VectorRegister4Double StartToMinInvDir = VectorMultiply(StartToMin, InvDir);
56 Объявляет — const VectorRegister4Double StartToMaxInvDir = VectorMultiply(StartToMax, InvDir);
58 Объявляет — const VectorRegister4Double Time1 = VectorBitwiseNotAnd(Parallel, StartToMinInvDir);
59 Объявляет — const VectorRegister4Double Time2 = VectorSelect(Parallel, Length, StartToMaxInvDir);
61 Объявляет — const VectorRegister4Double SortedTime1 = VectorMin(Time1, Time2);
62 Объявляет — const VectorRegister4Double SortedTime2 = VectorMax(Time1, Time2);
64 Записывает в LatestStartTime значение VectorMax(SortedTime1, VectorSwizzle(SortedTime1, 1, 2, 0, 3))
65 Записывает в LatestStartTime значение VectorMax(LatestStartTime, VectorSwizzle(SortedTime1, 2, 0, 1, 3))
66 Записывает в LatestStartTime значение VectorMax(LatestStartTime, VectorZero())
68 Объявляет — VectorRegister4Double EarliestEndTime = VectorMin(SortedTime2, VectorSwizzle(SortedTime2, 1, 2, 0, 3));
69 Записывает в EarliestEndTime значение VectorMin(EarliestEndTime, VectorSwizzle(SortedTime2, 2, 0, 1, 3))
70 Записывает в EarliestEndTime значение VectorMin(EarliestEndTime, Length)
73 Записывает в IsFalse значение VectorCompareGT(LatestStartTime, EarliestEndTime)
75 Возвращает VectorMaskBits(IsFalse) == 0
```

<a id="sym-1401517"></a>

## Chaos::FAABBVectorizedDouble::Intersects

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBVectorizedDouble.h, строка 78 · function

```
bool Chaos::FAABBVectorizedDouble::Intersects(const FAABBVectorizedDouble & Other) const
```

AST · строки 78–83

```
80 Объявляет — VectorRegister4Double IsFalse = VectorBitwiseOr(VectorCompareGT(Min, Other.GetMax()), VectorCompareGT(Other.GetMin(), Max));
82 Возвращает !static_cast<bool>(VectorMaskBits(IsFalse))
```

<a id="sym-1401518"></a>

## Chaos::FAABBVectorizedDouble::Thicken

Source/Runtime/Experimental/Chaos/Public/Chaos/AABBVectorizedDouble.h, строка 85 · function

```
FAABBVectorizedDouble & Chaos::FAABBVectorizedDouble::Thicken(const VectorRegister4Double & Thickness)
```

Границы Ctags · строки 85–90

```
87 Записывает в Min значение VectorSubtract(Min, Thickness)
88 Записывает в Max значение VectorAdd(Max, Thickness)
89 Возвращает *this
```

<a id="sym-1401519"></a>

## Chaos::Private::FChaosAsyncInitBodyWriteScopeLock::FChaosAsyncInitBodyWriteScopeLock

Source/Runtime/Experimental/Chaos/Public/Chaos/AsyncInitBodyHelper.h, строка 20 · function

```
Chaos::Private::FChaosAsyncInitBodyWriteScopeLock::FChaosAsyncInitBodyWriteScopeLock(T & InLock)
```

AST · строки 20–27

```
21 Инициализирует — : Lock(Chaos::CVars::bEnableAsyncInitBody ? &InLock : nullptr)
23 Если (Lock)
25   Вызывает Lock->WriteLock()
```

<a id="sym-1401520"></a>

## Chaos::Private::FChaosAsyncInitBodyWriteScopeLock::~FChaosAsyncInitBodyWriteScopeLock

Source/Runtime/Experimental/Chaos/Public/Chaos/AsyncInitBodyHelper.h, строка 29 · function

```
Chaos::Private::FChaosAsyncInitBodyWriteScopeLock::~FChaosAsyncInitBodyWriteScopeLock()
```

AST · строки 29–35

```
31 Если (Lock)
33   Вызывает Lock->WriteUnlock()
```

<a id="sym-1401521"></a>

## Chaos::Private::FChaosAsyncInitBodyReadScopeLock::FChaosAsyncInitBodyReadScopeLock

Source/Runtime/Experimental/Chaos/Public/Chaos/AsyncInitBodyHelper.h, строка 43 · function

```
Chaos::Private::FChaosAsyncInitBodyReadScopeLock::FChaosAsyncInitBodyReadScopeLock(T & InLock)
```

AST · строки 43–50

```
44 Инициализирует — : Lock(Chaos::CVars::bEnableAsyncInitBody ? &InLock : nullptr)
46 Если (Lock)
48   Вызывает Lock->ReadLock()
```

<a id="sym-1401522"></a>

## Chaos::Private::FChaosAsyncInitBodyReadScopeLock::~FChaosAsyncInitBodyReadScopeLock

Source/Runtime/Experimental/Chaos/Public/Chaos/AsyncInitBodyHelper.h, строка 52 · function

```
Chaos::Private::FChaosAsyncInitBodyReadScopeLock::~FChaosAsyncInitBodyReadScopeLock()
```

AST · строки 52–58

```
54 Если (Lock)
56   Вызывает Lock->ReadUnlock()
```

<a id="sym-1401523"></a>

## Chaos::FBVHParticles::FBVHParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/BVHParticles.h, строка 30 · prototype

```
Chaos::FBVHParticles::FBVHParticles()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394572)

<a id="sym-1401524"></a>

## Chaos::FBVHParticles::FBVHParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/BVHParticles.h, строка 31 · prototype

```
Chaos::FBVHParticles::FBVHParticles(FBVHParticles && Other)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394573)

<a id="sym-1401525"></a>

## Chaos::FBVHParticles::FBVHParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/BVHParticles.h, строка 32 · prototype

```
Chaos::FBVHParticles::FBVHParticles(FParticles && Other)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394574)

<a id="sym-1401526"></a>

## Chaos::FBVHParticles::~FBVHParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/BVHParticles.h, строка 33 · prototype

```
Chaos::FBVHParticles::~FBVHParticles()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394575)

<a id="sym-1401527"></a>

## Chaos::FBVHParticles::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/BVHParticles.h, строка 35 · prototype

```
FBVHParticles & Chaos::FBVHParticles::operator =(const FBVHParticles & Other)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394576)

<a id="sym-1401528"></a>

## Chaos::FBVHParticles::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/BVHParticles.h, строка 36 · prototype

```
FBVHParticles & Chaos::FBVHParticles::operator =(FBVHParticles && Other)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394577)

<a id="sym-1401529"></a>

## Chaos::FBVHParticles::NewCopy

Source/Runtime/Experimental/Chaos/Public/Chaos/BVHParticles.h, строка 38 · function

```
FBVHParticles * Chaos::FBVHParticles::NewCopy() const
```

AST · строки 38–41

```
40 Возвращает new FBVHParticles(*this)
```

<a id="sym-1401530"></a>

## Chaos::FBVHParticles::UpdateAccelerationStructures

Source/Runtime/Experimental/Chaos/Public/Chaos/BVHParticles.h, строка 43 · prototype

```
void Chaos::FBVHParticles::UpdateAccelerationStructures()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394579)

<a id="sym-1401531"></a>

## Chaos::FBVHParticles::FindAllIntersections

Source/Runtime/Experimental/Chaos/Public/Chaos/BVHParticles.h, строка 44 · prototype

```
const TArray<int32> Chaos::FBVHParticles::FindAllIntersections(const FAABB3 & Object) const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394580)

<a id="sym-1401532"></a>

## Chaos::FBVHParticles::SerializationFactory

Source/Runtime/Experimental/Chaos/Public/Chaos/BVHParticles.h, строка 46 · function

```
FBVHParticles * Chaos::FBVHParticles::SerializationFactory(FChaosArchive & Ar,FBVHParticles * BVHParticles)
```

AST · строки 46–49

```
48 Возвращает Ar.IsLoading() ? new FBVHParticles() : nullptr
```

<a id="sym-1401533"></a>

## Chaos::FBVHParticles::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/BVHParticles.h, строка 51 · prototype

```
void Chaos::FBVHParticles::Serialize(FChaosArchive & Ar)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394581)

<a id="sym-1401534"></a>

## Chaos::FBVHParticles::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/BVHParticles.h, строка 53 · function

```
void Chaos::FBVHParticles::Serialize(FArchive & Ar)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает check(false)
```

<a id="sym-1401535"></a>

## Chaos::FBVHParticles::FBVHParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/BVHParticles.h, строка 59 · prototype

```
Chaos::FBVHParticles::FBVHParticles(const FBVHParticles & Other)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394578)

<a id="sym-1401536"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/BVHParticles.h, строка 64 · function

```
FChaosArchive & Chaos::operator <<(FChaosArchive & Ar,FBVHParticles & Value)
```

Границы Ctags · строки 64–68

```
66 Вызывает Value.Serialize(Ar)
67 Возвращает Ar
```

<a id="sym-1401537"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/BVHParticles.h, строка 70 · function

```
FArchive & Chaos::operator <<(FArchive & Ar,FBVHParticles & Value)
```

Границы Ctags · строки 70–74

```
72 Вызывает Value.Serialize(Ar)
73 Возвращает Ar
```

<a id="sym-1401538"></a>

## Chaos::Softs::FBlendedXPBDCorotatedTetrahedralConstraints::FBlendedXPBDCorotatedTetrahedralConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/BlendedXPBDCorotatedConstraints.h, строка 27 · function

```
Chaos::Softs::FBlendedXPBDCorotatedTetrahedralConstraints::FBlendedXPBDCorotatedTetrahedralConstraints(const FSolverParticles & InParticles,const TArray<TVector<int32,4>> & InMesh,const bool bRecordMetricIn=true,const FSolverReal & EMesh=(FSolverReal)10.0,const FSolverReal & NuMesh=(FSolverReal).3,const FSolverReal & InZeta=(FSolverReal)1.)
```

AST · строки 27–48

```
35 Инициализирует — : Base(InParticles, InMesh, bRecordMetricIn, EMesh, NuMesh), Zeta(InZeta)
37 Если (Zeta < (FSolverReal)0.)
39   Записывает в Zeta значение (FSolverReal)0.
41 Если (Zeta > (FSolverReal)1.)
43   Записывает в Zeta значение (FSolverReal)1.
46 Вызывает C1Contribution.Init(TVec4<TVector<FSolverReal, 3>>(TVector<FSolverReal, 3>((FSolverReal)0.)), InMesh.Num())
47 Вызывает C2Contribution.Init(TVec4<TVector<FSolverReal, 3>>(TVector<FSolverReal, 3>((FSolverReal)0.)), InMesh.Num())
```

<a id="sym-1401539"></a>

## Chaos::Softs::FBlendedXPBDCorotatedTetrahedralConstraints::FBlendedXPBDCorotatedTetrahedralConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/BlendedXPBDCorotatedConstraints.h, строка 51 · function

```
Chaos::Softs::FBlendedXPBDCorotatedTetrahedralConstraints::FBlendedXPBDCorotatedTetrahedralConstraints(const FSolverParticles & InParticles,const TArray<TVector<int32,4>> & InMesh,const TArray<FSolverReal> & EMeshArray,const FSolverReal & NuMesh=(FSolverReal).3,const bool bRecordMetricIn=false,const FSolverReal & InZeta=(FSolverReal)1.)
```

AST · строки 51–72

```
59 Инициализирует — : Base(InParticles, InMesh, EMeshArray, NuMesh, bRecordMetricIn), Zeta(InZeta)
61 Если (Zeta < (FSolverReal)0.)
63   Записывает в Zeta значение (FSolverReal)0.
65 Если (Zeta > (FSolverReal)1.)
67   Записывает в Zeta значение (FSolverReal)1.
70 Вызывает C1Contribution.Init(TVec4<TVector<FSolverReal, 3>>(TVector<FSolverReal, 3>((FSolverReal)0.)), InMesh.Num())
71 Вызывает C2Contribution.Init(TVec4<TVector<FSolverReal, 3>>(TVector<FSolverReal, 3>((FSolverReal)0.)), InMesh.Num())
```

<a id="sym-1401540"></a>

## Chaos::Softs::FBlendedXPBDCorotatedTetrahedralConstraints::~FBlendedXPBDCorotatedTetrahedralConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/BlendedXPBDCorotatedConstraints.h, строка 74 · prototype

```
Chaos::Softs::FBlendedXPBDCorotatedTetrahedralConstraints::~FBlendedXPBDCorotatedTetrahedralConstraints()
```

Явное объявление · строки 74–74

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1401541"></a>

## Chaos::Softs::FBlendedXPBDCorotatedTetrahedralConstraints::ApplyInSerial

Source/Runtime/Experimental/Chaos/Public/Chaos/BlendedXPBDCorotatedConstraints.h, строка 76 · function

```
void Chaos::Softs::FBlendedXPBDCorotatedTetrahedralConstraints::ApplyInSerial(FSolverParticlesRange & Particles,const FSolverReal Dt,const int32 ElementIndex) const
```

AST · строки 76–91

```
78 Объявляет — TVec4<TVector<FSolverReal, 3>> PolarDelta = GetPolarDelta(Particles, Dt, ElementIndex);
80 Цикл — for (int i = 0; i < 4; i++)
82   Обновляет Particles.P(MeshConstraints[ElementIndex][i]) операцией += с PolarDelta[i]
85 Объявляет — TVec4<TVector<FSolverReal, 3>> DetDelta = GetDeterminantDelta(Particles, Dt, ElementIndex);
87 Цикл — for (int i = 0; i < 4; i++)
89   Обновляет Particles.P(MeshConstraints[ElementIndex][i]) операцией += с DetDelta[i]
```

<a id="sym-1401542"></a>

## Chaos::Softs::FBlendedXPBDCorotatedTetrahedralConstraints::Init

Source/Runtime/Experimental/Chaos/Public/Chaos/BlendedXPBDCorotatedConstraints.h, строка 93 · function

```
void Chaos::Softs::FBlendedXPBDCorotatedTetrahedralConstraints::Init() const
```

AST · строки 93–98

```
95 Перебор — for (FSolverReal& Lambdas : LambdaArray)
95   Записывает в Lambdas значение (FSolverReal)0.
96 Вызывает C1Contribution.Init(TVec4<TVector<FSolverReal, 3>>(TVector<FSolverReal, 3>((FSolverReal)0.)), MeshConstraints.Num())
97 Вызывает C2Contribution.Init(TVec4<TVector<FSolverReal, 3>>(TVector<FSolverReal, 3>((FSolverReal)0.)), MeshConstraints.Num())
```

<a id="sym-1401543"></a>

## Chaos::Softs::FBlendedXPBDCorotatedTetrahedralConstraints::GetDeterminantDelta

Source/Runtime/Experimental/Chaos/Public/Chaos/BlendedXPBDCorotatedConstraints.h, строка 101 · function

```
TVec4<TVector<FSolverReal,3>> Chaos::Softs::FBlendedXPBDCorotatedTetrahedralConstraints::GetDeterminantDelta(const FSolverParticlesRange & Particles,const FSolverReal Dt,const int32 ElementIndex,const FSolverReal Tol=(FSolverReal)1e-3) const
```

AST · строки 101–159

```
103 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(STAT_ChaosBlendedXPBDCorotatedApplyDet)
105 Объявляет — const PMatrix<FSolverReal, 3, 3> Fe = Base::F(ElementIndex, Particles);
106 Объявляет — PMatrix<FSolverReal, 3, 3> DmInvT = Base::ElementDmInv(ElementIndex).GetTransposed();
108 Объявляет — FSolverReal J = Fe.Determinant();
109 Если (J - (FSolverReal)1. < Tol)
111   Возвращает TVec4<TVector<FSolverReal, 3>>(TVector<FSolverReal, 3>((FSolverReal)0.))
114 Объявляет — TVec4<TVector<FSolverReal, 3>> dC2 = Base::GetDeterminantGradient(Fe, DmInvT);
116 Объявляет — FSolverReal AlphaTilde = (FSolverReal)2. / (Dt * Dt * Base::Lambda * Measure[ElementIndex]);
118 Объявляет — FSolverReal DLambda = (1 - J) - AlphaTilde * LambdaArray[2 * ElementIndex + 1];
120 Объявляет — FSolverReal Denom = AlphaTilde;
121 Цикл — for (int i = 0; i < 4; i++)
123   Цикл — for (int j = 0; j < 3; j++)
125     Обновляет Denom операцией += с dC2[i][j] * Particles.InvM(MeshConstraints[ElementIndex][i]) * dC2[i][j]
128 Обновляет DLambda операцией /= с Denom
129 Обновляет LambdaArray[2 * ElementIndex + 1] операцией += с DLambda
130 Объявляет — TVec4<TVector<FSolverReal, 3>> Delta2(TVector<FSolverReal, 3>((FSolverReal)0.));
131 Цикл — for (int i = 0; i < 4; i++)
133   Цикл — for (int j = 0; j < 3; j++)
135     Записывает в Delta2[i][j] значение Particles.InvM(MeshConstraints[ElementIndex][i]) * dC2[i][j] * DLambda
138 Объявляет — TVec4<TVector<FSolverReal, 3>> Delta1(TVector<FSolverReal, 3>((FSolverReal)0.));
139 Цикл — for (int i = 0; i < 4; i++)
141   Цикл — for (int j = 0; j < 3; j++)
143     Записывает в Delta1[i][j] значение Particles.InvM(MeshConstraints[ElementIndex][i]) * dC2[i][j] * LambdaArray[2 * ElementIndex + 1] - C2Contribution[ElementIndex][i][j]
147 Объявляет — TVec4<TVector<FSolverReal, 3>> Delta(TVector<FSolverReal, 3>((FSolverReal)0.));
148 Цикл — for (int i = 0; i < 4; i++)
150   Записывает в Delta[i] значение Zeta * Delta1[i] + ((FSolverReal)1. - Zeta) * Delta2[i]
153 Цикл — for (int i = 0; i < 4; i++)
155   Обновляет C2Contribution[ElementIndex][i] операцией += с Delta[i]
158 Возвращает Delta
```

<a id="sym-1401544"></a>

## Chaos::Softs::FBlendedXPBDCorotatedTetrahedralConstraints::GetPolarDelta

Source/Runtime/Experimental/Chaos/Public/Chaos/BlendedXPBDCorotatedConstraints.h, строка 161 · function

```
TVec4<TVector<FSolverReal,3>> Chaos::Softs::FBlendedXPBDCorotatedTetrahedralConstraints::GetPolarDelta(const FSolverParticlesRange & Particles,const FSolverReal Dt,const int32 ElementIndex,const FSolverReal Tol=(FSolverReal)1e-3) const
```

AST · строки 161–235

```
163 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(STAT_ChaosBlendedXPBDCorotatedApplyPolar)
164 Вызывает SCOPE_CYCLE_COUNTER(STAT_ChaosXPBDCorotatedPolar)
165 Объявляет — const PMatrix<FSolverReal, 3, 3> Fe = Base::F(ElementIndex, Particles);
167 Объявляет — PMatrix<FSolverReal, 3, 3> Re((FSolverReal)0.), Se((FSolverReal)0.);
169 Вызывает Chaos::PolarDecomposition(Fe, Re, Se)
171 Объявляет — FSolverReal C1 = (FSolverReal)0.;
172 Цикл — for (int i = 0; i < 3; i++)
174   Цикл — for (int j = 0; j < 3; j++)
176     Обновляет C1 операцией += с FMath::Square((Fe - Re).GetAt(i, j))
179 Записывает в C1 значение FMath::Sqrt(C1)
181 Если (C1 < Tol)
183   Возвращает TVec4<TVector<FSolverReal, 3>>(TVector<FSolverReal, 3>((FSolverReal)0.))
186 Объявляет — PMatrix<FSolverReal, 3, 3> DmInvT = Base::ElementDmInv(ElementIndex).GetTransposed();
188 Объявляет — TVec4<TVector<FSolverReal, 3>> dC1 = Base::GetPolarGradient(Fe, Re, DmInvT, C1);
190 Объявляет — FSolverReal AlphaTilde = (FSolverReal)1. / (Dt * Dt * Base::Mu * Measure[ElementIndex]);
192 Объявляет — FSolverReal DLambda = -C1 - AlphaTilde * LambdaArray[2 * ElementIndex + 0];
194 Объявляет — FSolverReal Denom = AlphaTilde;
195 Цикл — for (int i = 0; i < 4; i++)
197   Цикл — for (int j = 0; j < 3; j++)
199     Обновляет Denom операцией += с dC1[i][j] * Particles.InvM(MeshConstraints[ElementIndex][i]) * dC1[i][j]
202 Обновляет DLambda операцией /= с Denom
203 Обновляет LambdaArray[2 * ElementIndex + 0] операцией += с DLambda
205 Объявляет — TVec4<TVector<FSolverReal, 3>> Delta2(TVector<FSolverReal, 3>((FSolverReal)0.));
206 Цикл — for (int i = 0; i < 4; i++)
208   Цикл — for (int j = 0; j < 3; j++)
210     Записывает в Delta2[i][j] значение Particles.InvM(MeshConstraints[ElementIndex][i]) * dC1[i][j] * DLambda
213 Объявляет — TVec4<TVector<FSolverReal, 3>> Delta1(TVector<FSolverReal, 3>((FSolverReal)0.));
214 Цикл — for (int i = 0; i < 4; i++)
216   Цикл — for (int j = 0; j < 3; j++)
218     Записывает в Delta1[i][j] значение Particles.InvM(MeshConstraints[ElementIndex][i]) * dC1[i][j] * LambdaArray[2 * ElementIndex + 0] - C1Contribution[ElementIndex][i][j]
222 Объявляет — TVec4<TVector<FSolverReal, 3>> Delta(TVector<FSolverReal, 3>((FSolverReal)0.));
223 Цикл — for (int i = 0; i < 4; i++)
225   Записывает в Delta[i] значение Zeta * Delta1[i] + ((FSolverReal)1. - Zeta) * Delta2[i]
228 Цикл — for (int i = 0; i < 4; i++)
230   Обновляет C1Contribution[ElementIndex][i] операцией += с Delta[i]
233 Возвращает Delta
```

<a id="sym-1401545"></a>

## CParticleView::Requires

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolume.h, строка 50 · prototype

```
void CParticleView::Requires(typename T::THandleType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1401546"></a>

## Chaos::TBVCellElement::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolume.h, строка 76 · function

```
void Chaos::TBVCellElement::Serialize(FChaosArchive & Ar)
```

AST · строки 76–82

```
78 Вызывает TBox<T, d>::SerializeAsAABB(Ar, Bounds)
79 Операция — Ar << Payload
80 Операция — Ar << StartIdx
81 Операция — Ar << EndIdx
```

<a id="sym-1401547"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolume.h, строка 86 · function

```
FChaosArchive & Chaos::operator <<(FChaosArchive & Ar,TBVCellElement<TPayloadType,T,d> & Elem)
```

Границы Ctags · строки 86–90

```
88 Вызывает Elem.Serialize(Ar)
89 Возвращает Ar
```

<a id="sym-1401548"></a>

## Chaos::TBVPayloadInfo::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolume.h, строка 100 · function

```
void Chaos::TBVPayloadInfo::Serialize(FArchive & Ar)
```

AST · строки 100–106

```
102 Операция — Ar << GlobalPayloadIdx
103 Операция — Ar << DirtyPayloadIdx
104 Операция — Ar << StartIdx
105 Операция — Ar << EndIdx
```

<a id="sym-1401549"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolume.h, строка 110 · function

```
FArchive & Chaos::operator <<(FArchive & Ar,TBVPayloadInfo<T,d> & Info)
```

Границы Ctags · строки 110–114

```
112 Вызывает Info.Serialize(Ar)
113 Возвращает Ar
```

<a id="sym-1401550"></a>

## Chaos::TBoundingVolume::TBoundingVolume

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolume.h, строка 128 · function

```
Chaos::TBoundingVolume::TBoundingVolume()
```

AST · строки 128–132

```
129 Инициализирует — : ISpatialAcceleration<InPayloadType, T, d>(StaticType) , MaxPayloadBounds(DefaultMaxPayloadBounds)
131 Пустое тело функции.
```

<a id="sym-1401551"></a>

## Chaos::TBoundingVolume::TBoundingVolume

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolume.h, строка 135 · function

```
Chaos::TBoundingVolume::TBoundingVolume(const ParticleView & Particles,const bool bUseVelocity=false,const T Dt=0,const int32 MaxCells=DefaultMaxCells,const T InMaxPayloadBounds=DefaultMaxPayloadBounds)
```

AST · строки 135–140

```
136 Инициализирует — : ISpatialAcceleration<InPayloadType, T, d>(StaticType) , MaxPayloadBounds(InMaxPayloadBounds)
139 Вызывает Reinitialize(Particles, bUseVelocity, Dt, MaxCells)
```

<a id="sym-1401552"></a>

## Chaos::TBoundingVolume::TBoundingVolume

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolume.h, строка 142 · function

```
Chaos::TBoundingVolume::TBoundingVolume(TBoundingVolume<TPayloadType,T,d> && Other)
```

AST · строки 142–152

```
143 Инициализирует — : ISpatialAcceleration<InPayloadType, T, d>(StaticType) , MGlobalPayloads(MoveTemp(Other.MGlobalPayloads)) , MGrid(MoveTemp(Other.MGrid)) , MElements(MoveTemp(Other.MElements)) , MDirtyElements(MoveTemp(Other.MDirtyElements)) , MPayloadInfo(MoveTemp(Other.MPayloadInfo)) , MaxPayloadBounds(Other.MaxPayloadBounds) , bIsEmpty(Other.bIsEmpty)
151 Пустое тело функции.
```

<a id="sym-1401553"></a>

## Chaos::TBoundingVolume::TBoundingVolume

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolume.h, строка 155 · function

```
Chaos::TBoundingVolume::TBoundingVolume(const TBoundingVolume<TPayloadType,T,d> & Other)
```

AST · строки 155–165

```
156 Инициализирует — : ISpatialAcceleration<InPayloadType, T, d>(StaticType) , MGlobalPayloads(Other.MGlobalPayloads) , MGrid(Other.MGrid) , MElements(Other.MElements.Copy()) , MDirtyElements(Other.MDirtyElements) , MPayloadInfo(Other.MPayloadInfo) , MaxPayloadBounds(Other.MaxPayloadBounds) , bIsEmpty(Other.bIsEmpty)
164 Пустое тело функции.
```

<a id="sym-1401554"></a>

## Chaos::TBoundingVolume::DeepAssign

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolume.h, строка 169 · function

```
void Chaos::TBoundingVolume::DeepAssign(const ISpatialAcceleration<TPayloadType,T,d> & Other)
```

AST · строки 169–174

```
172 Вызывает check(Other.GetType() == ESpatialAcceleration::BoundingVolume)
173 Записывает в *this значение static_cast<const TBoundingVolume<TPayloadType, T, d>&>(Other)
```

<a id="sym-1401555"></a>

## Chaos::TBoundingVolume::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolume.h, строка 176 · function

```
TBoundingVolume<TPayloadType,T,d> & Chaos::TBoundingVolume::operator =(const TBoundingVolume<TPayloadType,T,d> & Other)
```

Границы Ctags · строки 176–187

```
178 Вызывает ISpatialAcceleration<TPayloadType, FReal, 3>::DeepAssign(Other)
179 Записывает в MGlobalPayloads значение Other.MGlobalPayloads
180 Записывает в MGrid значение Other.MGrid
181 Записывает в MElements значение Other.MElements
182 Записывает в MDirtyElements значение Other.MDirtyElements
183 Записывает в MPayloadInfo значение Other.MPayloadInfo
184 Записывает в MaxPayloadBounds значение Other.MaxPayloadBounds
185 Записывает в bIsEmpty значение Other.bIsEmpty
186 Возвращает *this
```

<a id="sym-1401556"></a>

## Chaos::TBoundingVolume::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolume.h, строка 189 · function

```
TBoundingVolume<TPayloadType,T,d> & Chaos::TBoundingVolume::operator =(TBoundingVolume<TPayloadType,T,d> && Other)
```

Границы Ctags · строки 189–199

```
191 Записывает в MGlobalPayloads значение MoveTemp(Other.MGlobalPayloads)
192 Записывает в MGrid значение MoveTemp(Other.MGrid)
193 Записывает в MElements значение MoveTemp(Other.MElements)
194 Записывает в MDirtyElements значение MoveTemp(Other.MDirtyElements)
195 Записывает в MPayloadInfo значение MoveTemp(Other.MPayloadInfo)
196 Записывает в MaxPayloadBounds значение Other.MaxPayloadBounds
197 Записывает в bIsEmpty значение Other.bIsEmpty
198 Возвращает *this
```

<a id="sym-1401557"></a>

## Chaos::TBoundingVolume::Copy

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolume.h, строка 201 · function

```
TUniquePtr<ISpatialAcceleration<TPayloadType,T,d>> Chaos::TBoundingVolume::Copy() const
```

AST · строки 201–204

```
203 Возвращает TUniquePtr<ISpatialAcceleration<TPayloadType, T, d>>(new TBoundingVolume<TPayloadType, T, d>(*this))
```

<a id="sym-1401558"></a>

## Chaos::TBoundingVolume::Reinitialize

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolume.h, строка 207 · function

```
void Chaos::TBoundingVolume::Reinitialize(const ParticleView & Particles,const bool bUseVelocity=false,const T Dt=0,const int32 MaxCells=DefaultMaxCells)
```

Передаёт управление GenerateTree с аргументами Particles, bUseVelocity, Dt, MaxCells. Сам вызов записан как отдельная инструкция.

AST · строки 207–210

```
209 Вызывает GenerateTree(Particles, bUseVelocity, Dt, MaxCells)
```

<a id="sym-1401559"></a>

## Chaos::TBoundingVolume::FindAllIntersectionsImp

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolume.h, строка 212 · function

```
TArray<TPayloadType> Chaos::TBoundingVolume::FindAllIntersectionsImp(const TAABB<T,d> & Intersection) const
```

AST · строки 212–232

```
214 Операция — struct FSimpleVisitor { FSimpleVisitor(TArray<TPayloadType>& InResults) : CollectedResults(InResults) {} bool VisitOverlap(const TSpatialVisitorData<TPayloadType>& Instance) { CollectedResults.Add(Instance.Payload); return true; } bool PrePreFilter(const TPayloadType&) const { return false; } const void* GetQueryPayload() const { return nullptr; } TArray<TPayloadType>& CollectedResults; }
227 Объявляет — TArray<TPayloadType> Results;
228 Объявляет — FSimpleVisitor Collector(Results);
229 Вызывает Overlap(Intersection, Collector)
231 Возвращает Results
```

<a id="sym-1401560"></a>

## Chaos::TBoundingVolume::FindAllIntersectionsImp::FSimpleVisitor::FSimpleVisitor

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolume.h, строка 216 · function

```
Chaos::TBoundingVolume::FindAllIntersectionsImp::FSimpleVisitor::FSimpleVisitor(TArray<TPayloadType> & InResults)
```

AST · строки 216–216

```
216 Инициализирует — : CollectedResults(InResults)
216 Пустое тело функции.
```

<a id="sym-1401561"></a>

## Chaos::TBoundingVolume::FindAllIntersectionsImp::FSimpleVisitor::VisitOverlap

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolume.h, строка 217 · function

```
bool Chaos::TBoundingVolume::FindAllIntersectionsImp::FSimpleVisitor::VisitOverlap(const TSpatialVisitorData<TPayloadType> & Instance)
```

AST · строки 217–221

```
219 Вызывает CollectedResults.Add(Instance.Payload)
220 Возвращает true
```

<a id="sym-1401562"></a>

## Chaos::TBoundingVolume::FindAllIntersectionsImp::FSimpleVisitor::PrePreFilter

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolume.h, строка 222 · function

```
bool Chaos::TBoundingVolume::FindAllIntersectionsImp::FSimpleVisitor::PrePreFilter(const TPayloadType &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 222–222

```
222 Возвращает false
```

<a id="sym-1401563"></a>

## Chaos::TBoundingVolume::FindAllIntersectionsImp::FSimpleVisitor::GetQueryPayload

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolume.h, строка 223 · function

```
const void * Chaos::TBoundingVolume::FindAllIntersectionsImp::FSimpleVisitor::GetQueryPayload() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 223–223

```
223 Возвращает nullptr
```

<a id="sym-1401564"></a>

## Chaos::TBoundingVolume::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolume.h, строка 234 · function

```
void Chaos::TBoundingVolume::Reset()
```

AST · строки 234–242

```
236 Вызывает MGlobalPayloads.Reset()
237 Вызывает MGrid.Reset()
238 Вызывает MElements.Reset()
239 Вызывает MDirtyElements.Reset()
240 Вызывает MPayloadInfo.Reset()
241 Записывает в bIsEmpty значение true
```

<a id="sym-1401565"></a>

## Chaos::TBoundingVolume::RemoveElement

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolume.h, строка 244 · function

```
bool Chaos::TBoundingVolume::RemoveElement(const TPayloadType & Payload)
```

AST · строки 244–262

```
246 Вызывает SCOPE_CYCLE_COUNTER(STAT_BoundingVolumeRemoveElement)
247 Если (const FPayloadInfo* PayloadInfo = MPayloadInfo.Find(Payload))
249   Если (PayloadInfo->GlobalPayloadIdx != INDEX_NONE)
251     Вызывает RemoveGlobalElement(Payload, *PayloadInfo)
253   Иначе
255     Вызывает RemoveElementFromExistingGrid(Payload, *PayloadInfo)
258   Вызывает MPayloadInfo.Remove(Payload)
259   Возвращает true
261 Возвращает false
```

<a id="sym-1401566"></a>

## Chaos::TBoundingVolume::UpdateElement

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolume.h, строка 264 · function

```
bool Chaos::TBoundingVolume::UpdateElement(const TPayloadType & Payload,const TAABB<T,d> & NewBounds,bool bHasBounds)
```

AST · строки 264–289

```
266 Вызывает SCOPE_CYCLE_COUNTER(STAT_BoundingVolumeUpdateElement)
267 Объявляет — bool bElementExisted = true;
268 Если (FPayloadInfo* PayloadInfo = MPayloadInfo.Find(Payload))
270   Вызывает ensure(bHasBounds || PayloadInfo->GlobalPayloadIdx != INDEX_NONE)
271   Если (PayloadInfo->GlobalPayloadIdx == INDEX_NONE)
273     Вызывает RemoveElementFromExistingGrid(Payload, *PayloadInfo)
274     Вызывает AddElementToExistingGrid(Payload, *PayloadInfo, NewBounds, bHasBounds)
276   Иначе
276     Если (bHasBounds)
278       Вызывает RemoveGlobalElement(Payload, *PayloadInfo)
279       Вызывает AddElementToExistingGrid(Payload, *PayloadInfo, NewBounds, bHasBounds)
282 Иначе
284   Записывает в bElementExisted значение false
285   Объявляет — FPayloadInfo& NewPayloadInfo = MPayloadInfo.Add(Payload);
286   Вызывает AddElementToExistingGrid(Payload, NewPayloadInfo, NewBounds, bHasBounds)
288 Возвращает bElementExisted
```

<a id="sym-1401567"></a>

## Chaos::TBoundingVolume::UpdateElementWithoutDirty

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolume.h, строка 291 · function

```
void Chaos::TBoundingVolume::UpdateElementWithoutDirty(const TPayloadType & Payload,const TAABB<T,3> & NewBounds)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 291–295

```
294 Вызывает check(false)
```

<a id="sym-1401568"></a>

## Chaos::TBoundingVolume::AddElement

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolume.h, строка 297 · function

```
void Chaos::TBoundingVolume::AddElement(const TPayloadBoundsElement<TPayloadType,T> & Payload)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 297–301

```
300 Вызывает check(false)
```

<a id="sym-1401569"></a>

## Chaos::TBoundingVolume::RecomputeBounds

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolume.h, строка 303 · function

```
void Chaos::TBoundingVolume::RecomputeBounds(bool bDynamicTree)
```

AST · строки 303–305

```
304 Пустое тело функции.
```

<a id="sym-1401570"></a>

## Chaos::TBoundingVolume::GetElementCount

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolume.h, строка 307 · function

```
int32 Chaos::TBoundingVolume::GetElementCount()
```

AST · строки 307–312

```
310 Вызывает check(false)
311 Возвращает 0
```

<a id="sym-1401571"></a>

## Chaos::TBoundingVolume::FindAllIntersections

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolume.h, строка 316 · function

```
TArray<TPayloadType> Chaos::TBoundingVolume::FindAllIntersections(const FAABB3 & Box) const
```

Возвращает результат FindAllIntersectionsImp с аргументами Box. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 316–316

```
316 Возвращает FindAllIntersectionsImp(Box)
```

<a id="sym-1401572"></a>

## Chaos::TBoundingVolume::GlobalObjects

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolume.h, строка 318 · function

```
const TArray<TPayloadBoundsElement<TPayloadType,T>> & Chaos::TBoundingVolume::GlobalObjects() const
```

Границы Ctags · строки 318–321

```
320 Возвращает MGlobalPayloads
```

<a id="sym-1401573"></a>

## Chaos::TBoundingVolume::Raycast

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolume.h, строка 323 · function

```
void Chaos::TBoundingVolume::Raycast(const TVector<T,d> & Start,const TVector<T,d> & Dir,const T Length,ISpatialVisitor<TPayloadType,T> & Visitor) const
```

AST · строки 323–327

```
325 Объявляет — TSpatialVisitor<TPayloadType, T> ProxyVisitor(Visitor);
326 Возвращает Raycast(Start, Dir, Length, ProxyVisitor)
```

<a id="sym-1401574"></a>

## Chaos::TBoundingVolume::RaycastFast

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolume.h, строка 330 · function

```
bool Chaos::TBoundingVolume::RaycastFast(const TVector<T,d> & Start,FQueryFastData & CurData,SQVisitor & Visitor,const FVec3 & Dir,const FVec3 InvDir,const bool bParallel[3]) const
```

Возвращает результат RaycastImp с аргументами Start, CurData, Visitor, Dir, InvDir, bParallel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 330–333

```
332 Возвращает RaycastImp(Start, CurData, Visitor, Dir, InvDir, bParallel)
```

<a id="sym-1401575"></a>

## Chaos::TBoundingVolume::RaycastFastSimd

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolume.h, строка 336 · function

```
bool Chaos::TBoundingVolume::RaycastFastSimd(const VectorRegister4Double & Start,FQueryFastData & CurData,SQVisitor & Visitor,const VectorRegister4Double & Dir,const VectorRegister4Double & InvDir,const VectorRegister4Double & Parallel,const VectorRegister4Double & Length) const
```

AST · строки 336–341

```
338 Объявляет — FVec3 StartReal;
339 Вызывает VectorStoreDouble3(Start, &StartReal[0])
340 Возвращает RaycastImp(StartReal, CurData, Visitor, CurData.Dir, CurData.InvDir, CurData.bParallel)
```

<a id="sym-1401576"></a>

## Chaos::TBoundingVolume::Raycast

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolume.h, строка 344 · function

```
void Chaos::TBoundingVolume::Raycast(const TVector<T,d> & Start,const TVector<T,d> & Dir,const T Length,SQVisitor & Visitor) const
```

AST · строки 344–348

```
346 Объявляет — FQueryFastData CurData(Dir, Length);
347 Вызывает RaycastImp<SQVisitor, bPruneDuplicates>(Start, CurData, Visitor, CurData.Dir, CurData.InvDir, CurData.bParallel)
```

<a id="sym-1401577"></a>

## Chaos::TBoundingVolume::Sweep

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolume.h, строка 350 · function

```
void Chaos::TBoundingVolume::Sweep(const TVector<T,d> & Start,const TVector<T,d> & Dir,const T Length,const TVector<T,d> QueryHalfExtents,ISpatialVisitor<TPayloadType,T> & Visitor) const
```

AST · строки 350–354

```
352 Объявляет — TSpatialVisitor<TPayloadType, T> ProxyVisitor(Visitor);
353 Вызывает Sweep(Start, Dir, Length, QueryHalfExtents, ProxyVisitor)
```

<a id="sym-1401578"></a>

## Chaos::TBoundingVolume::SweepFast

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolume.h, строка 357 · function

```
bool Chaos::TBoundingVolume::SweepFast(const TVector<T,d> & Start,FQueryFastData & CurData,const TVector<T,d> & QueryHalfExtents,SQVisitor & Visitor,const FVec3 & Dir,const FVec3 InvDir,const bool bParallel[3]) const
```

Возвращает результат SweepImp с аргументами Start, CurData, QueryHalfExtents, Visitor, Dir, InvDir, bParallel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 357–360

```
359 Возвращает SweepImp(Start, CurData, QueryHalfExtents, Visitor, Dir, InvDir, bParallel)
```

<a id="sym-1401579"></a>

## Chaos::TBoundingVolume::Sweep

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolume.h, строка 363 · function

```
void Chaos::TBoundingVolume::Sweep(const TVector<T,d> & Start,const TVector<T,d> & Dir,const T Length,const TVector<T,d> QueryHalfExtents,SQVisitor & Visitor) const
```

AST · строки 363–367

```
365 Объявляет — FQueryFastData CurData(Dir, Length);
366 Вызывает SweepImp<SQVisitor, bPruneDuplicates>(Start, CurData, QueryHalfExtents, Visitor, CurData.Dir, CurData.InvDir, CurData.bParallel)
```

<a id="sym-1401580"></a>

## Chaos::TBoundingVolume::Overlap

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolume.h, строка 369 · function

```
void Chaos::TBoundingVolume::Overlap(const TAABB<T,d> & QueryBounds,ISpatialVisitor<TPayloadType,T> & Visitor) const
```

AST · строки 369–373

```
371 Объявляет — TSpatialVisitor<TPayloadType, T> ProxyVisitor(Visitor);
372 Вызывает Overlap(QueryBounds, ProxyVisitor)
```

<a id="sym-1401581"></a>

## Chaos::TBoundingVolume::OverlapFast

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolume.h, строка 376 · function

```
bool Chaos::TBoundingVolume::OverlapFast(const TAABB<T,d> & QueryBounds,SQVisitor & Visitor) const
```

Возвращает результат OverlapImp с аргументами QueryBounds, Visitor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 376–379

```
378 Возвращает OverlapImp(QueryBounds, Visitor)
```

<a id="sym-1401582"></a>

## Chaos::TBoundingVolume::Overlap

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolume.h, строка 382 · function

```
void Chaos::TBoundingVolume::Overlap(const TAABB<T,d> & QueryBounds,SQVisitor & Visitor) const
```

AST · строки 382–385

```
384 Вызывает OverlapImp<SQVisitor, bPruneDuplicates>(QueryBounds, Visitor)
```

<a id="sym-1401583"></a>

## Chaos::TBoundingVolume::IsLeafDirty

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolume.h, строка 390 · function

```
bool Chaos::TBoundingVolume::IsLeafDirty() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 390–393

```
392 Возвращает false
```

<a id="sym-1401584"></a>

## Chaos::TBoundingVolume::SetDirtyState

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolume.h, строка 398 · function

```
void Chaos::TBoundingVolume::SetDirtyState(const bool bDirtyState)
```

AST · строки 398–399

```
399 Пустое тело функции.
```

<a id="sym-1401585"></a>

## Chaos::TBoundingVolume::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolume.h, строка 401 · function

```
void Chaos::TBoundingVolume::Serialize(FChaosArchive & Ar)
```

AST · строки 401–429

```
403 Вызывает Ar.UsingCustomVersion(FExternalPhysicsCustomObjectVersion::GUID)
404 Если (Ar.CustomVer(FExternalPhysicsCustomObjectVersion::GUID) < FExternalPhysicsCustomObjectVersion::GlobalElementsHaveBounds)
406   Объявляет — TArray<TPayloadType> TmpPayloads;
407   Операция — Ar << TmpPayloads
408   Вызывает MGlobalPayloads.Reserve(TmpPayloads.Num())
409   Перебор — for (auto& Payload : TmpPayloads)
411     Вызывает MGlobalPayloads.Add({ Payload, TAABB<T,d>(TVector<T,d>(TNumericLimits<T>::Lowest()), TVector<T,d>(TNumericLimits<T>::Max())) })
413   Записывает в MaxPayloadBounds значение DefaultMaxPayloadBounds
415 Иначе
417   Операция — Ar << MGlobalPayloads
418   Операция — Ar << MaxPayloadBounds
421 Операция — Ar << MGrid
422 Операция — Ar << MElements
423 Операция — Ar << MDirtyElements
424 Операция — Ar << bIsEmpty
426 Операция — Ar << MPayloadInfo
```

<a id="sym-1401586"></a>

## Chaos::TBoundingVolume::GatherElements

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolume.h, строка 431 · function

```
void Chaos::TBoundingVolume::GatherElements(TArray<TPayloadBoundsElement<TPayloadType,T>> & OutElements) const
```

AST · строки 431–460

```
433 Вызывает OutElements.Reserve(GetReserveCount())
434 Вызывает OutElements.Append(MGlobalPayloads)
436 Перебор — for (const FCellElement& Elem : MDirtyElements)
438   Вызывает OutElements.Add(TPayloadBoundsElement<TPayloadType,T>{Elem.Payload,Elem.Bounds})
441 Объявляет — const auto& Counts = MGrid.Counts();
442 Цикл — for (int32 X = 0; X < Counts[0]; ++X)
444   Цикл — for (int32 Y = 0; Y < Counts[1]; ++Y)
446     Цикл — for (int32 Z = 0; Z < Counts[2]; ++Z)
448       Объявляет — const auto& Elems = MElements(X, Y, Z);
449       Перебор — for (const auto& Elem : Elems)
452         Если (Elem.StartIdx == TVector<int32, 3>(X, Y, Z))
454           Вызывает OutElements.Add(TPayloadBoundsElement<TPayloadType, T>{Elem.Payload, Elem.Bounds})
```

<a id="sym-1401587"></a>

## Chaos::TBoundingVolume::GetReserveCount

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolume.h, строка 462 · function

```
int32 Chaos::TBoundingVolume::GetReserveCount() const
```

AST · строки 462–468

```
465 Объявляет — const TVector<int32, d>& Counts = MGrid.Counts();
466 Объявляет — const int32 GridCount = Counts[0] * Counts[1] * Counts[2] * MElements.Num();
467 Возвращает MGlobalPayloads.Num() + MDirtyElements.Num() + GridCount
```

<a id="sym-1401588"></a>

## Chaos::TBoundingVolume::GetBounds

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolume.h, строка 470 · function

```
TAABB<T,d> Chaos::TBoundingVolume::GetBounds() const
```

AST · строки 470–473

```
472 Возвращает TAABB<T, d>(MGrid.MinCorner(), MGrid.MaxCorner())
```

<a id="sym-1401589"></a>

## Chaos::TBoundingVolume::RemoveGlobalElement

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolume.h, строка 480 · function

```
void Chaos::TBoundingVolume::RemoveGlobalElement(const TPayloadType & Payload,const FPayloadInfo & PayloadInfo)
```

AST · строки 480–489

```
482 Вызывает ensure(PayloadInfo.DirtyPayloadIdx == INDEX_NONE)
483 Объявляет — auto LastGlobalPayload = MGlobalPayloads.Last().Payload;
484 Если (!(LastGlobalPayload == Payload))
486   Записывает в MPayloadInfo.FindChecked(LastGlobalPayload).GlobalPayloadIdx значение PayloadInfo.GlobalPayloadIdx
488 Вызывает MGlobalPayloads.RemoveAtSwap(PayloadInfo.GlobalPayloadIdx)
```

<a id="sym-1401590"></a>

## Chaos::TBoundingVolume::RaycastImp

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolume.h, строка 492 · function

```
bool Chaos::TBoundingVolume::RaycastImp(const TVector<T,d> & Start,FQueryFastData & CurData,SQVisitor & Visitor,const FVec3 & Dir,const FVec3 InvDir,const bool bParallel[3]) const
```

AST · строки 492–662

```
494 Объявляет — T TOI, ExitTime;
496 Перебор — for (const auto& Elem : MGlobalPayloads)
498   Если (PrePreFilterHelper(Elem.Payload, Visitor))
500     Переходит к следующей итерации — continue;
503   Объявляет — const auto& InstanceBounds = Elem.Bounds;
504   Если (InstanceBounds.RaycastFast(Start, Dir, InvDir, bParallel, CurData.CurrentLength, CurData.InvCurrentLength, TOI, ExitTime))
507     Объявляет — TSpatialVisitorData<TPayloadType> VisitData(Elem.Payload, true, InstanceBounds);
508     Объявляет — const bool bContinue = Visitor.VisitRaycast(VisitData, CurData);
510     Если (!bContinue)
512       Возвращает false
517 Перебор — for (const auto& Elem : MDirtyElements)
519   Если (PrePreFilterHelper(Elem.Payload, Visitor))
521     Переходит к следующей итерации — continue;
524   Объявляет — const auto& InstanceBounds = Elem.Bounds;
525   Если (InstanceBounds.RaycastFast(Start, Dir, InvDir, bParallel, CurData.CurrentLength, CurData.InvCurrentLength, TOI, ExitTime))
528     Объявляет — TSpatialVisitorData<TPayloadType> VisitData(Elem.Payload, true, InstanceBounds);
529     Объявляет — const bool bContinue = Visitor.VisitRaycast(VisitData, CurData);
530     Если (!bContinue)
532       Возвращает false
537 Если (bIsEmpty)
539   Возвращает true
542 Объявляет — TAABB<T, d> GlobalBounds(MGrid.MinCorner(), MGrid.MaxCorner());
543 Объявляет — TVector<T, d> NextStart;
544 Объявляет — TVector<int32, d> CellIdx;
545 Объявляет — bool bCellsLeft = MElements.Num() && GlobalBounds.RaycastFast(Start, Dir, InvDir, bParallel, CurData.CurrentLength, CurData.InvCurrentLength, TOI, NextStart);
547 Если (bCellsLeft)
549   Записывает в CellIdx значение MGrid.Cell(NextStart)
550   Объявляет — FGridSet CellsVisited(MGrid.Counts());
552   Тело цикла — do
555     Объявляет — const auto& Elems = MElements(CellIdx);
558     Перебор — for (const auto& Elem : Elems)
560       Если (PrePreFilterHelper(Elem.Payload, Visitor))
562         Переходит к следующей итерации — continue;
565       Если (bPruneDuplicates)
567         Объявляет — bool bSkip = false;
568         Если (Elem.StartIdx[0] != Elem.EndIdx[0] || Elem.StartIdx[1] != Elem.EndIdx[1] || Elem.StartIdx[2] != Elem.EndIdx[2])
570           Цикл — for (int32 X = Elem.StartIdx[0]; X <= Elem.EndIdx[0]; ++X)
572             Цикл — for (int32 Y = Elem.StartIdx[1]; Y <= Elem.EndIdx[1]; ++Y)
574               Цикл — for (int32 Z = Elem.StartIdx[2]; Z <= Elem.EndIdx[2]; ++Z)
576                 Если (CellsVisited.Contains(TVector<int32, 3>(X, Y, Z)))
578                   Записывает в bSkip значение true
579                   Выходит из ближайшего цикла или switch — break;
585           Если (bSkip)
587             Переходит к следующей итерации — continue;
591       Объявляет — const auto& InstanceBounds = Elem.Bounds;
592       Если (InstanceBounds.RaycastFast(Start, Dir, InvDir, bParallel, CurData.CurrentLength, CurData.InvCurrentLength, TOI, ExitTime))
595         Объявляет — TSpatialVisitorData<TPayloadType> VisitData(Elem.Payload, true, InstanceBounds);
596         Объявляет — const bool bContinue = Visitor.VisitRaycast(VisitData, CurData);
597         Если (!bContinue)
599           Возвращает false
605     Если (Visitor.HasBlockingHit())
607       Возвращает false
610     Вызывает CellsVisited.Add(CellIdx)
616     Объявляет — const TVector<T, d> CellCenter = MGrid.Location(CellIdx);
617     Объявляет — const TVector<T, d>& Dx = MGrid.Dx();
619     Объявляет — T Times[3];
620     Объявляет — T BestTime = CurData.CurrentLength;
621     Объявляет — bool bTerminate = true;
622     Цикл — for (int Axis = 0; Axis < d; ++Axis)
624       Если (!bParallel[Axis])
626         Объявляет — const T CrossPoint = Dir[Axis] > 0 ? CellCenter[Axis] + Dx[Axis] / 2 : CellCenter[Axis] - Dx[Axis] / 2;
627         Объявляет — const T Distance = CrossPoint - NextStart[Axis];
628         Объявляет — const T Time = Distance * InvDir[Axis];
629         Записывает в Times[Axis] значение Time
630         Если (Time < BestTime)
632           Записывает в bTerminate значение false
633           Записывает в BestTime значение Time
636       Иначе
638         Записывает в Times[Axis] значение TNumericLimits<T>::Max()
642     Если (bTerminate)
644       Возвращает true
647     Цикл — for (int Axis = 0; Axis < d; ++Axis)
649       Объявляет — constexpr T Epsilon = 1e-2f;
650       Обновляет CellIdx[Axis] операцией += с (Times[Axis] <= BestTime + Epsilon) ? (Dir[Axis] > 0 ? 1 : -1) : 0
651       Если (CellIdx[Axis] < 0 || CellIdx[Axis] >= MGrid.Counts()[Axis])
653         Возвращает true
657     Записывает в NextStart значение NextStart + Dir * BestTime
552   Условие продолжения — (true)
661 Возвращает true
```

<a id="sym-1401591"></a>

## Chaos::TBoundingVolume::SweepImp

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolume.h, строка 665 · function

```
bool Chaos::TBoundingVolume::SweepImp(const TVector<T,d> & Start,FQueryFastData & CurData,const TVector<T,d> QueryHalfExtents,SQVisitor & Visitor,const FVec3 & Dir,const FVec3 InvDir,const bool bParallel[3]) const
```

AST · строки 665–901

```
667 Объявляет — T TOI = 0;
668 Перебор — for (const auto& Elem : MGlobalPayloads)
670   Если (PrePreFilterHelper(Elem.Payload, Visitor))
672     Переходит к следующей итерации — continue;
675   Объявляет — const TAABB<T, d>& InstanceBounds = Elem.Bounds;
676   Объявляет — const TVector<T, d> Min = InstanceBounds.Min() - QueryHalfExtents;
677   Объявляет — const TVector<T, d> Max = InstanceBounds.Max() + QueryHalfExtents;
678   Объявляет — TVector<T, d> TmpPosition;
679   Если (TAABB<T, d>(Min,Max).RaycastFast(Start, Dir, InvDir, bParallel, CurData.CurrentLength, CurData.InvCurrentLength, TOI, TmpPosition))
681     Объявляет — TSpatialVisitorData<TPayloadType> VisitData(Elem.Payload, true, InstanceBounds);
682     Объявляет — const bool bContinue = Visitor.VisitSweep(VisitData, CurData);
683     Если (!bContinue)
685       Возвращает false
690 Перебор — for (const auto& Elem : MDirtyElements)
692   Если (PrePreFilterHelper(Elem.Payload, Visitor))
694     Переходит к следующей итерации — continue;
697   Объявляет — const TAABB<T, d>& InstanceBounds = Elem.Bounds;
698   Объявляет — const TVector<T, d> Min = InstanceBounds.Min() - QueryHalfExtents;
699   Объявляет — const TVector<T, d> Max = InstanceBounds.Max() + QueryHalfExtents;
700   Объявляет — TVector<T, d> TmpPosition;
701   Если (TAABB<T, d>(Min, Max).RaycastFast(Start, Dir, InvDir, bParallel, CurData.CurrentLength, CurData.InvCurrentLength, TOI, TmpPosition))
703     Объявляет — TSpatialVisitorData<TPayloadType> VisitData(Elem.Payload, true, InstanceBounds);
704     Объявляет — const bool bContinue = Visitor.VisitSweep(VisitData, CurData);
705     Если (!bContinue)
707       Возвращает false
712 Если (bIsEmpty)
714   Возвращает true
717 Объявляет — TAABB<T, d> GlobalBounds(MGrid.MinCorner() - QueryHalfExtents, MGrid.MaxCorner() + QueryHalfExtents);
720 Операция — struct FCellIntersection { TVector<int32, d> CellIdx; T TOI; }
726 Объявляет — const TVector<int32, d> StartMinIndex = MGrid.Cell(Start - QueryHalfExtents);
727 Объявляет — const TVector<int32, d> StartMaxIndex = MGrid.Cell(Start + QueryHalfExtents);
729 Если (StartMinIndex == StartMaxIndex)
731   Объявляет — const TVector<T, d> End = Start + CurData.CurrentLength * Dir;
732   Объявляет — const TVector<int32, d> EndMinIndex = MGrid.Cell(End - QueryHalfExtents);
733   Объявляет — const TVector<int32, d> EndMaxIndex = MGrid.Cell(End + QueryHalfExtents);
734   Если (StartMinIndex == EndMinIndex && StartMinIndex == EndMaxIndex)
737     Объявляет — const auto& Elems = MElements(StartMinIndex);
738     Объявляет — TVector<T, d> TmpPoint;
739     Перебор — for (const auto& Elem : Elems)
741       Объявляет — const TAABB<T, d>& InstanceBounds = Elem.Bounds;
742       Объявляет — const TVector<T, d> Min = InstanceBounds.Min() - QueryHalfExtents;
743       Объявляет — const TVector<T, d> Max = InstanceBounds.Max() + QueryHalfExtents;
744       Если (TAABB<T, d>(Min, Max).RaycastFast(Start, Dir, InvDir, bParallel, CurData.CurrentLength, CurData.InvCurrentLength, TOI, TmpPoint))
746         Объявляет — TSpatialVisitorData<TPayloadType> VisitData(Elem.Payload, true, InstanceBounds);
747         Объявляет — const bool bContinue = Visitor.VisitSweep(VisitData, CurData);
748         Если (!bContinue)
750           Возвращает false
755     Возвращает true
759 Объявляет — FGridSet IdxsSeen(MGrid.Counts());
760 Объявляет — FGridSet CellsVisited(MGrid.Counts());
761 Объявляет — TArray<FCellIntersection> IdxsQueue;
763 Цикл — for (int32 X = StartMinIndex[0]; X <= StartMaxIndex[0]; ++X)
765   Цикл — for (int32 Y = StartMinIndex[1]; Y <= StartMaxIndex[1]; ++Y)
767     Цикл — for (int32 Z = StartMinIndex[2]; Z <= StartMaxIndex[2]; ++Z)
769       Объявляет — const TVector<int32, 3> Idx(X, Y, Z);
770       Вызывает IdxsQueue.Add({Idx, 0 })
771       Вызывает IdxsSeen.Add(Idx)
776 Объявляет — TVector<T, d> HitPoint;
777 Объявляет — const bool bInitialHit = GlobalBounds.RaycastFast(Start, Dir, InvDir, bParallel, CurData.CurrentLength, CurData.InvCurrentLength, TOI, HitPoint);
778 Если (bInitialHit)
781   Объявляет — TVector<int32, d> HitCellIdx = MGrid.Cell(HitPoint);
783   Если (!IdxsSeen.Contains(HitCellIdx))
785     Вызывает ensure(TOI > 0)
786     Вызывает IdxsQueue.Add({ HitCellIdx, TOI })
789   Объявляет — const TVector<T, d> HalfDx = MGrid.Dx() * (T)0.5;
791   Объявляет — int32 QueueIdx = 0;
792   Цикл с условием — while (QueueIdx < IdxsQueue.Num())
794     Объявляет — const FCellIntersection CellIntersection = IdxsQueue[QueueIdx++];
795     Если (CellIntersection.TOI > CurData.CurrentLength)
797       Переходит к следующей итерации — continue;
801     Вызывает check(d == 3)
802     Объявляет — static const TVector<int32, 3> Neighbors[] = { //grid on z=-1 plane {-1, -1, -1}, {0, -1, -1}, {1, -1, -1}, {-1, 0, -1}, {0, 0, -1}, {1, 0, -1}, {-1, 1, -1}, {0, 1, -1}, {1, 1, -1}, //grid on z=0 plane {-1, -1, 0}, {0, -1, 0}, {1, -1, 0}, {-1, 0, 0}, {1, 0, 0}, {-1, 1, 0}, {0, 1, 0}, {1, 0, 0}, //grid on z=1 plane {-1, -1, 1}, {0, -1, 1}, {1, -1, 1}, {-1, 0, 1}, {0, 0, 1}, {1, 0, 1}, {-1, 1, 1}, {0, 1, 1}, {1, 1, 1} };
820     Перебор — for (const TVector<int32, 3>& Neighbor : Neighbors)
822       Объявляет — const TVector<int32, 3> NeighborIdx = Neighbor + CellIntersection.CellIdx;
823       Объявляет — bool bSkip = false;
824       Цикл — for (int32 Axis = 0; Axis < d; ++Axis)
826         Если (NeighborIdx[Axis] < 0 || NeighborIdx[Axis] >= MGrid.Counts()[Axis])
828           Записывает в bSkip значение true
829           Выходит из ближайшего цикла или switch — break;
832       Если (!bSkip && !IdxsSeen.Contains(NeighborIdx))
834         Вызывает IdxsSeen.Add(NeighborIdx)
836         Объявляет — const TVector<T, d> NeighborCenter = MGrid.Location(NeighborIdx);
837         Объявляет — const TVector<T, d> Min = NeighborCenter - QueryHalfExtents - HalfDx;
838         Объявляет — const TVector<T, d> Max = NeighborCenter + QueryHalfExtents + HalfDx;
839         Если (TAABB<T, d>(Min, Max).RaycastFast(Start, Dir, InvDir, bParallel, CurData.CurrentLength, CurData.InvCurrentLength, TOI, HitPoint))
841           Вызывает IdxsQueue.Add({ NeighborIdx, TOI })
847     Объявляет — const auto& Elems = MElements(CellIntersection.CellIdx);
848     Перебор — for (const auto& Elem : Elems)
850       Если (PrePreFilterHelper(Elem.Payload, Visitor))
852         Переходит к следующей итерации — continue;
855       Если (bPruneDuplicates)
857         Объявляет — bool bSkip = false;
858         Если (Elem.StartIdx[0] != Elem.EndIdx[0] || Elem.StartIdx[1] != Elem.EndIdx[1] || Elem.StartIdx[2] != Elem.EndIdx[2])
860           Цикл — for (int32 X = Elem.StartIdx[0]; X <= Elem.EndIdx[0]; ++X)
862             Цикл — for (int32 Y = Elem.StartIdx[1]; Y <= Elem.EndIdx[1]; ++Y)
864               Цикл — for (int32 Z = Elem.StartIdx[2]; Z <= Elem.EndIdx[2]; ++Z)
866                 Если (CellsVisited.Contains(TVector<int32, 3>(X, Y, Z)))
868                   Записывает в bSkip значение true
869                   Выходит из ближайшего цикла или switch — break;
875           Если (bSkip)
877             Переходит к следующей итерации — continue;
882       Объявляет — const TAABB<T, d>& InstanceBounds = Elem.Bounds;
883       Объявляет — const TVector<T, d> Min = InstanceBounds.Min() - QueryHalfExtents;
884       Объявляет — const TVector<T, d> Max = InstanceBounds.Max() + QueryHalfExtents;
885       Если (TAABB<T, d>(Min,Max).RaycastFast(Start, Dir, InvDir, bParallel, CurData.CurrentLength, CurData.InvCurrentLength, TOI, HitPoint))
888         Объявляет — TSpatialVisitorData<TPayloadType> VisitData(Elem.Payload, true, InstanceBounds);
889         Объявляет — const bool bContinue = Visitor.VisitSweep(VisitData, CurData);
890         Если (!bContinue)
892           Возвращает false
896     Вызывает CellsVisited.Add(CellIntersection.CellIdx)
900 Возвращает true
```

<a id="sym-1401592"></a>

## Chaos::TBoundingVolume::OverlapImp

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolume.h, строка 904 · function

```
bool Chaos::TBoundingVolume::OverlapImp(const TAABB<T,d> & QueryBounds,SQVisitor & Visitor) const
```

AST · строки 904–989

```
906 Перебор — for (const auto& Elem : MGlobalPayloads)
908   Если (PrePreFilterHelper(Elem.Payload, Visitor))
910     Переходит к следующей итерации — continue;
913   Объявляет — const TAABB<T, d>& InstanceBounds = Elem.Bounds;
914   Если (QueryBounds.Intersects(InstanceBounds))
916     Объявляет — TSpatialVisitorData<TPayloadType> VisitData(Elem.Payload, true, InstanceBounds);
917     Если (Visitor.VisitOverlap(VisitData) == false)
919       Возвращает false
924 Перебор — for (const auto& Elem : MDirtyElements)
926   Если (PrePreFilterHelper(Elem.Payload, Visitor))
928     Переходит к следующей итерации — continue;
931   Объявляет — const TAABB<T, d>& InstanceBounds = Elem.Bounds;
932   Если (QueryBounds.Intersects(InstanceBounds))
934     Объявляет — TSpatialVisitorData<TPayloadType> VisitData(Elem.Payload, true, InstanceBounds);
935     Если (Visitor.VisitOverlap(VisitData) == false)
937       Возвращает false
942 Если (bIsEmpty)
944   Возвращает true
947 Объявляет — TAABB<T, d> GlobalBounds(MGrid.MinCorner(), MGrid.MaxCorner());
949 Объявляет — const TVector<int32, d> StartIndex = MGrid.Cell(QueryBounds.Min());
950 Объявляет — const TVector<int32, d> EndIndex = MGrid.Cell(QueryBounds.Max());
951 Объявляет — TSet<FUniqueIdx> InstancesSeen;
953 Цикл — for (int32 X = StartIndex[0]; X <= EndIndex[0]; ++X)
955   Цикл — for (int32 Y = StartIndex[1]; Y <= EndIndex[1]; ++Y)
957     Цикл — for (int32 Z = StartIndex[2]; Z <= EndIndex[2]; ++Z)
959       Объявляет — const auto& Elems = MElements(X, Y, Z);
960       Перебор — for (const auto& Elem : Elems)
962         Если (PrePreFilterHelper(Elem.Payload, Visitor))
964           Переходит к следующей итерации — continue;
966         Если (bPruneDuplicates)
968           Если (InstancesSeen.Contains(GetUniqueIdx(Elem.Payload)))
970             Переходит к следующей итерации — continue;
972           Вызывает InstancesSeen.Add(GetUniqueIdx(Elem.Payload))
974         Объявляет — const TAABB<T, d>& InstanceBounds = Elem.Bounds;
975         Если (QueryBounds.Intersects(InstanceBounds))
977           Объявляет — TSpatialVisitorData<TPayloadType> VisitData(Elem.Payload, true, InstanceBounds);
978           Если (Visitor.VisitOverlap(VisitData) == false)
980             Возвращает false
988 Возвращает true
```

<a id="sym-1401593"></a>

## Chaos::TBoundingVolume::GenerateTree

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolume.h, строка 992 · function

```
void Chaos::TBoundingVolume::GenerateTree(const ParticleView & Particles,const bool bUseVelocity,const T Dt,const int32 MaxCells)
```

AST · строки 992–1167

```
994 Вызывает MGlobalPayloads.Reset()
995 Вызывает MPayloadInfo.Reset()
996 Записывает в bIsEmpty значение true
998 Если (!Particles.Num())
1000   Записывает в bIsEmpty значение true
1001   Завершает вызов без значения
1004 Вызывает SCOPE_CYCLE_COUNTER(STAT_BoundingVolumeGenerateTree)
1005 Объявляет — TArray<TAABB<T, d>> AllBounds;
1006 Объявляет — TArray<bool> HasBounds;
1008 Вызывает AllBounds.SetNum(Particles.Num())
1009 Вызывает HasBounds.SetNum(Particles.Num())
1010 Объявляет — T MaxPayloadBoundsCopy = MaxPayloadBounds;
1011 Объявляет — auto GetValidBounds = [MaxPayloadBoundsCopy, bUseVelocity, Dt](const auto& Particle, TAABB<T,d>& OutBounds) -> bool { if (HasBoundingBox(Particle)) { OutBounds = ComputeWorldSpaceBoundingBox(Particle, bUseVelocity, Dt); //todo: avoid computing on the fly //todo: check if bounds are outside of something we deem reasonable (i.e. object really far out in space) if (OutBounds.Extents().Max() < MaxPayloadBoundsCopy) { return true; } } return false; };
1027 Объявляет — auto& GlobalPayloads = MGlobalPayloads;
1028 Объявляет — auto& PayloadInfos = MPayloadInfo;
1029 Объявляет — T NumObjectsWithBounds = 0;
1031 Объявляет — auto ComputeBoxAndDx = [&Particles, &AllBounds, &HasBounds, &GlobalPayloads, &PayloadInfos, &GetValidBounds, &NumObjectsWithBounds](TAABB<T,d>& OutGlobalBox, bool bFirstPass) -> T { SCOPE_CYCLE_COUNTER(STAT_BoundingVolumeComputeGlobalBox); OutGlobalBox = TAABB<T, d>::EmptyAABB(); constexpr T InvD = (T)1 / d; int32 Idx = 0; T Dx = 0; NumObjectsWithBounds = 0; for (auto& Particle : Particles) { TAABB<T,d>& Bounds = AllBounds[Idx]; if ((bFirstPass && GetValidBounds(Particle, Bounds)) || (!bFirstPass && HasBounds[Idx])) { HasBounds[Idx] = true; OutGlobalBox.GrowToInclude(Bounds); Dx += TVector<T, d>::DotProduct(Bounds.Extents(), TVector<T, d>(1)) * InvD;; NumObjectsWithBounds += 1; } else if(bFirstPass) { HasBounds[Idx] = false; auto Payload = Particle.template GetPayload<TPayloadType>(Idx); const int32 GlobalPayloadIdx = GlobalPayloads.Num(); bool bTooBig = HasBoundingBox(Particle); //todo: avoid this as it was already called in GetValidBounds GlobalPayloads.Add({ Payload, bTooBig ? Bounds : TAABB<T,d>(TVector<T,d>(TNumericLimits<T>::Lowest()), TVector<T,d>(TNumericLimits<T>::Max())) }); PayloadInfos.Add(Payload, FPayloadInfo{ GlobalPayloadIdx, INDEX_NONE }); } ++Idx; } Dx = NumObjectsWithBounds > 0 ? Dx / NumObjectsWithBounds : (T)0; return Dx; };
1065 Объявляет — TAABB<T, d> GlobalBox;
1066 Объявляет — T Dx = ComputeBoxAndDx(GlobalBox, /*bFirstPass=*/true);
1068 Если (FBoundingVolumeCVars::FilterFarBodies)
1070   Объявляет — bool bRecomputeBoxAndDx = false;
1071   Объявляет — int32 Idx = 0;
1072   Перебор — for (auto& Particle : Particles)
1074     Если (HasBounds[Idx])
1076       Объявляет — bool bEvictElement = false;
1077       Объявляет — const auto& WorldSpaceBox = AllBounds[Idx];
1078       Объявляет — const TVector<T, d> MinToDXRatio = WorldSpaceBox.Min() / Dx;
1079       Цикл — for (int32 Axis = 0; Axis < d; ++Axis)
1081         Если (FMath::Abs(MinToDXRatio[Axis]) > 1e7)
1083           Записывает в bEvictElement значение true
1084           Выходит из ближайшего цикла или switch — break;
1088       Если (bEvictElement)
1090         Записывает в bRecomputeBoxAndDx значение true
1091         Записывает в HasBounds[Idx] значение false
1092         Объявляет — auto Payload = Particle.template GetPayload<TPayloadType>(Idx);
1094         Объявляет — const int32 GlobalPayloadIdx = GlobalPayloads.Num();
1095         Вызывает GlobalPayloads.Add({ Payload, WorldSpaceBox })
1096         Вызывает MPayloadInfo.Add(Payload, FPayloadInfo{ GlobalPayloadIdx, INDEX_NONE})
1100     Операция — ++Idx
1103   Если (bRecomputeBoxAndDx)
1105     Записывает в Dx значение ComputeBoxAndDx(GlobalBox, /*bFirstPass=*/false)
1109 Объявляет — TVector<int32, d> Cells = Dx > 0 ? GlobalBox.Extents() / Dx : TVector<int32, d>(MaxCells);
1110 Обновляет Cells операцией += с TVector<int32, d>(1)
1111 Цикл — for (int32 Axis = 0; Axis < d; ++Axis)
1113   Если (Cells[Axis] > MaxCells)
1114     Записывает в Cells[Axis] значение MaxCells
1115   Если (!(ensure(Cells[Axis] >= 0)))
1117     Записывает в Cells[Axis] значение MaxCells
1121 Ветка препроцессора — #if ENABLE_NAN_DIAGNOSTIC
1122   Если (!ensure(!GlobalBox.Min().ContainsNaN() && !GlobalBox.Max().ContainsNaN()))
1124     Вызывает UE_LOGF(LogChaos, Error, "BoundingVolume computed invalid GlobalBox from bounds: GlobalBox.Min(): (%f, %f, %f), GlobalBox.Max(): (%f, %f, %f)", GlobalBox.Min().X, GlobalBox.Min().Y, GlobalBox.Min().Z, GlobalBox.Max().X, GlobalBox.Max().Y, GlobalBox.Max().Z)
1129 Записывает в MGrid значение TUniformGrid<T, d>(GlobalBox.Min(), GlobalBox.Max(), Cells)
1130 Записывает в MElements значение TArrayND<TArray<FCellElement>, d>(MGrid)
1133 Объявляет — T NumObjectsInCells = 0;
1135 Вызывает SCOPE_CYCLE_COUNTER(STAT_BoundingVolumeFillGrid)
1136 Объявляет — int32 Idx = 0;
1137 Перебор — for (auto& Particle : Particles)
1139   Если (HasBounds[Idx])
1141     Объявляет — const TAABB<T, d>& ObjectBox = AllBounds[Idx];
1142     Обновляет NumObjectsWithBounds операцией += с 1
1143     Объявляет — const auto StartIndex = MGrid.Cell(ObjectBox.Min());
1144     Объявляет — const auto EndIndex = MGrid.Cell(ObjectBox.Max());
1146     Объявляет — auto Payload = Particle.template GetPayload<TPayloadType>(Idx);
1147     Вызывает MPayloadInfo.Add(Payload, FPayloadInfo{ INDEX_NONE, INDEX_NONE, StartIndex, EndIndex })
1149     Цикл — for (int32 x = StartIndex[0]; x <= EndIndex[0]; ++x)
1151       Цикл — for (int32 y = StartIndex[1]; y <= EndIndex[1]; ++y)
1153         Цикл — for (int32 z = StartIndex[2]; z <= EndIndex[2]; ++z)
1155           Вызывает MElements(x, y, z).Add({ ObjectBox, Payload, StartIndex, EndIndex })
1156           Обновляет NumObjectsInCells операцией += с 1
1161   Операция — ++Idx
1165 Записывает в bIsEmpty значение NumObjectsInCells == 0
1166 Вызывает UE_LOGF(LogChaos, Verbose, "Generated Tree with (%d, %d, %d) Nodes and %f Per Cell", MGrid.Counts()[0], MGrid.Counts()[1], MGrid.Counts()[2], NumObjectsInCells / NumObjectsWithBounds)
```

<a id="sym-1401594"></a>

## Chaos::TBoundingVolume::GenerateTree::__anonbc7caea10102

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolume.h, строка 1012 · function

```
bool Chaos::TBoundingVolume::GenerateTree::__anonbc7caea10102(const auto& Particle, TAABB<T,d>& OutBounds)
```

Лямбда AST · строки 1012–1024

```
1011 Захват лямбды — [MaxPayloadBoundsCopy, bUseVelocity, Dt]
1013 Если (HasBoundingBox(Particle))
1015   Записывает в OutBounds значение ComputeWorldSpaceBoundingBox(Particle, bUseVelocity, Dt)
1017   Если (OutBounds.Extents().Max() < MaxPayloadBoundsCopy)
1019     Возвращает true
1023 Возвращает false
```

<a id="sym-1401595"></a>

## Chaos::TBoundingVolume::GenerateTree::__anonbc7caea10202

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolume.h, строка 1032 · function

```
T Chaos::TBoundingVolume::GenerateTree::__anonbc7caea10202(TAABB<T,d>& OutGlobalBox, bool bFirstPass)
```

Лямбда AST · строки 1032–1063

```
1031 Захват лямбды — [&Particles, &AllBounds, &HasBounds, &GlobalPayloads, &PayloadInfos, &GetValidBounds, &NumObjectsWithBounds]
1033 Вызывает SCOPE_CYCLE_COUNTER(STAT_BoundingVolumeComputeGlobalBox)
1034 Записывает в OutGlobalBox значение TAABB<T, d>::EmptyAABB()
1035 Объявляет — constexpr T InvD = (T)1 / d;
1036 Объявляет — int32 Idx = 0;
1037 Объявляет — T Dx = 0;
1038 Записывает в NumObjectsWithBounds значение 0
1039 Перебор — for (auto& Particle : Particles)
1041   Объявляет — TAABB<T,d>& Bounds = AllBounds[Idx];
1042   Если ((bFirstPass && GetValidBounds(Particle, Bounds)) || (!bFirstPass && HasBounds[Idx]))
1044     Записывает в HasBounds[Idx] значение true
1045     Вызывает OutGlobalBox.GrowToInclude(Bounds)
1046     Обновляет Dx операцией += с TVector<T, d>::DotProduct(Bounds.Extents(), TVector<T, d>(1)) * InvD
1046     Операция — ;
1047     Обновляет NumObjectsWithBounds операцией += с 1
1049   Иначе
1049     Если (bFirstPass)
1051       Записывает в HasBounds[Idx] значение false
1052       Объявляет — auto Payload = Particle.template GetPayload<TPayloadType>(Idx);
1054       Объявляет — const int32 GlobalPayloadIdx = GlobalPayloads.Num();
1055       Объявляет — bool bTooBig = HasBoundingBox(Particle);
1056       Вызывает GlobalPayloads.Add({ Payload, bTooBig ? Bounds : TAABB<T,d>(TVector<T,d>(TNumericLimits<T>::Lowest()), TVector<T,d>(TNumericLimits<T>::Max())) })
1057       Вызывает PayloadInfos.Add(Payload, FPayloadInfo{ GlobalPayloadIdx, INDEX_NONE })
1059   Операция — ++Idx
1061 Записывает в Dx значение NumObjectsWithBounds > 0 ? Dx / NumObjectsWithBounds : (T)0
1062 Возвращает Dx
```

<a id="sym-1401596"></a>

## Chaos::TBoundingVolume::RemoveElementFromExistingGrid

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolume.h, строка 1169 · function

```
void Chaos::TBoundingVolume::RemoveElementFromExistingGrid(const TPayloadType & Payload,const FPayloadInfo & PayloadInfo)
```

AST · строки 1169–1205

```
1171 Вызывает ensure(PayloadInfo.GlobalPayloadIdx == INDEX_NONE)
1172 Если (PayloadInfo.DirtyPayloadIdx == INDEX_NONE)
1174   Цикл — for (int32 X = PayloadInfo.StartIdx[0]; X <= PayloadInfo.EndIdx[0]; ++X)
1176     Цикл — for (int32 Y = PayloadInfo.StartIdx[1]; Y <= PayloadInfo.EndIdx[1]; ++Y)
1178       Цикл — for (int32 Z = PayloadInfo.StartIdx[2]; Z <= PayloadInfo.EndIdx[2]; ++Z)
1180         Объявляет — TArray<FCellElement>& Elems = MElements(X, Y, Z);
1181         Объявляет — int32 ElemIdx = 0;
1182         Перебор — for (FCellElement& Elem : Elems)
1184           Если (Elem.Payload == Payload)
1186             Вызывает Elems.RemoveAtSwap(ElemIdx)
1187             Выходит из ближайшего цикла или switch — break;
1189           Операция — ++ElemIdx
1195 Иначе
1198   Объявляет — auto LastPayload = MDirtyElements.Last().Payload;
1199   Если (!(LastPayload == Payload))
1201     Записывает в MPayloadInfo.FindChecked(LastPayload).DirtyPayloadIdx значение PayloadInfo.DirtyPayloadIdx
1203   Вызывает MDirtyElements.RemoveAtSwap(PayloadInfo.DirtyPayloadIdx)
```

<a id="sym-1401597"></a>

## Chaos::TBoundingVolume::AddElementToExistingGrid

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolume.h, строка 1207 · function

```
void Chaos::TBoundingVolume::AddElementToExistingGrid(const TPayloadType & Payload,FPayloadInfo & PayloadInfo,const TAABB<T,d> & NewBounds,bool bHasBounds)
```

AST · строки 1207–1269

```
1209 Объявляет — bool bTooBig = false;
1210 Если (bHasBounds)
1212   Если (NewBounds.Extents().Max() > MaxPayloadBounds)
1214     Записывает в bTooBig значение true
1215     Записывает в bHasBounds значение false
1219 Если (bHasBounds)
1221   Записывает в PayloadInfo.GlobalPayloadIdx значение INDEX_NONE
1223   Если (bIsEmpty == false)
1226     Объявляет — TVector<int32, 3> StartIndex = MGrid.CellUnsafe(NewBounds.Min());
1227     Объявляет — TVector<int32, 3> EndIndex = MGrid.CellUnsafe(NewBounds.Max());
1229     Объявляет — bool bDirty = false;
1230     Цикл — for (int Axis = 0; Axis < d; ++Axis)
1232       Если (StartIndex[Axis] < 0 || EndIndex[Axis] >= MGrid.Counts()[Axis])
1234         Записывает в bDirty значение true
1235         Выходит из ближайшего цикла или switch — break;
1239     Если (!bDirty)
1241       Записывает в PayloadInfo.DirtyPayloadIdx значение INDEX_NONE
1242       Записывает в PayloadInfo.StartIdx значение StartIndex
1243       Записывает в PayloadInfo.EndIdx значение EndIndex
1245       Цикл — for (int32 x = StartIndex[0]; x <= EndIndex[0]; ++x)
1247         Цикл — for (int32 y = StartIndex[1]; y <= EndIndex[1]; ++y)
1249           Цикл — for (int32 z = StartIndex[2]; z <= EndIndex[2]; ++z)
1251             Вызывает MElements(x, y, z).Add({ NewBounds, Payload, StartIndex, EndIndex })
1256       Завершает вызов без значения
1260   Записывает в PayloadInfo.DirtyPayloadIdx значение MDirtyElements.Num()
1261   Вызывает MDirtyElements.Add({ NewBounds, Payload })
1263 Иначе
1265   Записывает в PayloadInfo.GlobalPayloadIdx значение MGlobalPayloads.Num()
1266   Записывает в PayloadInfo.DirtyPayloadIdx значение INDEX_NONE
1267   Вызывает MGlobalPayloads.Add({ Payload, bTooBig ? NewBounds : TAABB<T,d>(TVector<T,d>(TNumericLimits<T>::Lowest()), TVector<T,d>(TNumericLimits<T>::Max())) })
```

<a id="sym-1401598"></a>

## Chaos::TBoundingVolume::FindAllIntersectionsHelper

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolume.h, строка 1271 · function

```
TArray<TPayloadType> Chaos::TBoundingVolume::FindAllIntersectionsHelper(const TAABB<T,d> & ObjectBox) const
```

AST · строки 1271–1309

```
1273 Объявляет — TArray<TPayloadType> Intersections;
1274 Объявляет — const auto StartIndex = MGrid.Cell(ObjectBox.Min());
1275 Объявляет — const auto EndIndex = MGrid.Cell(ObjectBox.Max());
1276 Цикл — for (int32 x = StartIndex[0]; x <= EndIndex[0]; ++x)
1278   Цикл — for (int32 y = StartIndex[1]; y <= EndIndex[1]; ++y)
1280     Цикл — for (int32 z = StartIndex[2]; z <= EndIndex[2]; ++z)
1282       Объявляет — const TArray<FCellElement>& CellElements = MElements(x, y, z);
1283       Вызывает Intersections.Reserve(Intersections.Num() + CellElements.Num())
1284       Перебор — for (const FCellElement& Elem : CellElements)
1286         Если (ObjectBox.Intersects(Elem.Bounds))
1288           Вызывает Intersections.Add(Elem.Payload)
1295 Вызывает Algo::Sort(Intersections,[](const TPayloadType& A,const TPayloadType& B) { return GetUniqueIdx(A) < GetUniqueIdx(B); })
1300 Цикл — for (int32 i = Intersections.Num() - 1; i > 0; i--)
1302   Если (Intersections[i] == Intersections[i - 1])
1304     Вызывает Intersections.RemoveAtSwap(i, EAllowShrinking::No)
1308 Возвращает Intersections
```

<a id="sym-1401599"></a>

## Chaos::TBoundingVolume::FindAllIntersectionsHelper::__anonbc7caea10302

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolume.h, строка 1296 · function

```
Chaos::TBoundingVolume::FindAllIntersectionsHelper::__anonbc7caea10302(const TPayloadType& A,const TPayloadType& B)
```

Лямбда AST · строки 1296–1298

```
1295 Захват лямбды — []
1297 Возвращает GetUniqueIdx(A) < GetUniqueIdx(B)
```

<a id="sym-1401600"></a>

## Chaos::TBoundingVolume::FGridSet::FGridSet

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolume.h, строка 1314 · function

```
Chaos::TBoundingVolume::FGridSet::FGridSet(TVector<int32,3> Size)
```

AST · строки 1314–1323

```
1315 Инициализирует — : NumX(Size[0]) , NumY(Size[1]) , NumZ(Size[2])
1319 Объявляет — int32 BitsNeeded = NumX * NumY * NumZ;
1320 Объявляет — int32 BytesNeeded = 1 + (BitsNeeded) / 8;
1321 Записывает в Data значение new uint8[BytesNeeded]
1322 Вызывает FMemory::Memzero(Data, BytesNeeded)
```

<a id="sym-1401601"></a>

## Chaos::TBoundingVolume::FGridSet::Contains

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolume.h, строка 1325 · function

```
bool Chaos::TBoundingVolume::FGridSet::Contains(const TVector<int32,3> & Coordinate)
```

AST · строки 1325–1333

```
1328 Объявляет — int32 Idx = (NumY * NumZ) * Coordinate[0] + (NumZ * Coordinate[1]) + Coordinate[2];
1329 Объявляет — int32 ByteIdx = Idx / 8;
1330 Объявляет — int32 BitIdx = Idx % 8;
1331 Объявляет — bool bContains = (Data[ByteIdx] >> BitIdx) & 0x1;
1332 Возвращает bContains
```

<a id="sym-1401602"></a>

## Chaos::TBoundingVolume::FGridSet::Add

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolume.h, строка 1335 · function

```
void Chaos::TBoundingVolume::FGridSet::Add(const TVector<int32,3> & Coordinate)
```

AST · строки 1335–1343

```
1338 Объявляет — int32 Idx = (NumY * NumZ) * Coordinate[0] + (NumZ * Coordinate[1]) + Coordinate[2];
1339 Объявляет — int32 ByteIdx = Idx / 8;
1340 Объявляет — int32 BitIdx = Idx % 8;
1341 Объявляет — uint8 Mask = static_cast<uint8>(1 << BitIdx);
1342 Обновляет Data[ByteIdx] операцией |= с Mask
```

<a id="sym-1401603"></a>

## Chaos::TBoundingVolume::FGridSet::~FGridSet

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolume.h, строка 1345 · function

```
Chaos::TBoundingVolume::FGridSet::~FGridSet()
```

AST · строки 1345–1348

```
1347 Операция — delete[] Data
```

<a id="sym-1401604"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolume.h, строка 1369 · function

```
FArchive & Chaos::operator <<(FArchive & Ar,TBoundingVolume<TPayloadType,T,d> & BoundingVolume)
```

Границы Ctags · строки 1369–1373

```
1371 Вызывает check(false)
1372 Возвращает Ar
```

<a id="sym-1401605"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolume.h, строка 1376 · function

```
FArchive & Chaos::operator <<(FChaosArchive & Ar,TBoundingVolume<TPayloadType,T,d> & BoundingVolume)
```

Границы Ctags · строки 1376–1380

```
1378 Вызывает BoundingVolume.Serialize(Ar)
1379 Возвращает Ar
```

<a id="sym-1401606"></a>

## CComplexBVHLeaf::Requires

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeHierarchy.h, строка 35 · prototype

```
void CComplexBVHLeaf::Requires(typename T::TPayloadType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1401607"></a>

## Chaos::TBVHNode::TBVHNode

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeHierarchy.h, строка 44 · function

```
Chaos::TBVHNode::TBVHNode()
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-1401608"></a>

## Chaos::TBVHNode::~TBVHNode

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeHierarchy.h, строка 45 · prototype

```
Chaos::TBVHNode::~TBVHNode()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1401609"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeHierarchy.h, строка 53 · function

```
FArchive & Chaos::operator <<(FArchive & Ar,TBVHNode<T,d> & LeafNode)
```

Границы Ctags · строки 53–56

```
55 Возвращает Ar << LeafNode.LeafIndex << LeafNode.MAxis << LeafNode.MChildren << LeafNode.MMax << LeafNode.MMin
```

<a id="sym-1401610"></a>

## Chaos::TBoundingVolumeHierarchy::TBoundingVolumeHierarchy

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeHierarchy.h, строка 68 · function

```
Chaos::TBoundingVolumeHierarchy::TBoundingVolumeHierarchy()
```

AST · строки 68–72

```
69 Инициализирует — : MObjects(nullptr) , MMaxLevels(DefaultMaxLevels)
71 Пустое тело функции.
```

<a id="sym-1401611"></a>

## Chaos::TBoundingVolumeHierarchy::TBoundingVolumeHierarchy

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeHierarchy.h, строка 74 · prototype

```
Chaos::TBoundingVolumeHierarchy::TBoundingVolumeHierarchy(const OBJECT_ARRAY & Objects,const int32 MaxLevels=DefaultMaxLevels,const bool bUseVelocity=DefaultUseVelocity,const T Dt=DefaultDt)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394582)

<a id="sym-1401612"></a>

## Chaos::TBoundingVolumeHierarchy::TBoundingVolumeHierarchy

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeHierarchy.h, строка 75 · prototype

```
Chaos::TBoundingVolumeHierarchy::TBoundingVolumeHierarchy(const OBJECT_ARRAY & Objects,const TArray<uint32> & ActiveIndices,const int32 MaxLevels=DefaultMaxLevels,const bool bUseVelocity=DefaultUseVelocity,const T Dt=DefaultDt)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394583)

<a id="sym-1401613"></a>

## Chaos::TBoundingVolumeHierarchy::TBoundingVolumeHierarchy

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeHierarchy.h, строка 77 · prototype

```
Chaos::TBoundingVolumeHierarchy::TBoundingVolumeHierarchy(const TBoundingVolumeHierarchy<OBJECT_ARRAY,LEAF_TYPE,T,d> & Other)
```

Явное объявление · строки 77–77

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1401614"></a>

## Chaos::TBoundingVolumeHierarchy::TBoundingVolumeHierarchy

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeHierarchy.h, строка 78 · function

```
Chaos::TBoundingVolumeHierarchy::TBoundingVolumeHierarchy(TBoundingVolumeHierarchy<OBJECT_ARRAY,LEAF_TYPE,T,d> && Other)
```

AST · строки 78–81

```
79 Инициализирует — : MObjects(Other.MObjects), MGlobalObjects(MoveTemp(Other.MGlobalObjects)), MWorldSpaceBoxes(MoveTemp(Other.MWorldSpaceBoxes)), MMaxLevels(Other.MMaxLevels), Elements(MoveTemp(Other.Elements)), Leafs(MoveTemp(Other.Leafs))
80 Пустое тело функции.
```

<a id="sym-1401615"></a>

## Chaos::TBoundingVolumeHierarchy::DeepAssign

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeHierarchy.h, строка 83 · function

```
void Chaos::TBoundingVolumeHierarchy::DeepAssign(const ISpatialAcceleration<int32,T,d> & Other)
```

AST · строки 83–88

```
86 Вызывает check(Other.GetType() == ESpatialAcceleration::AABBTreeBV)
87 Записывает в *this значение static_cast<const TBoundingVolumeHierarchy<OBJECT_ARRAY, LEAF_TYPE, T, d>&>(Other)
```

<a id="sym-1401616"></a>

## Chaos::TBoundingVolumeHierarchy::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeHierarchy.h, строка 90 · function

```
TBoundingVolumeHierarchy & Chaos::TBoundingVolumeHierarchy::operator =(const TBoundingVolumeHierarchy<OBJECT_ARRAY,LEAF_TYPE,T,d> & Other)
```

Границы Ctags · строки 90–100

```
92 Вызывает ISpatialAcceleration<int32, T, d>::DeepAssign(Other)
93 Записывает в MObjects значение Other.MObjects
94 Записывает в MGlobalObjects значение Other.MGlobalObjects
95 Записывает в MWorldSpaceBoxes значение Other.MWorldSpaceBoxes
96 Записывает в MMaxLevels значение Other.MMaxLevels
97 Записывает в Elements значение Other.Elements
98 Записывает в Leafs значение Other.Leafs
99 Возвращает *this
```

<a id="sym-1401617"></a>

## Chaos::TBoundingVolumeHierarchy::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeHierarchy.h, строка 102 · function

```
TBoundingVolumeHierarchy & Chaos::TBoundingVolumeHierarchy::operator =(TBoundingVolumeHierarchy<OBJECT_ARRAY,LEAF_TYPE,T,d> && Other)
```

Границы Ctags · строки 102–111

```
104 Записывает в MObjects значение Other.MObjects
105 Записывает в MGlobalObjects значение MoveTemp(Other.MGlobalObjects)
106 Записывает в MWorldSpaceBoxes значение MoveTemp(Other.MWorldSpaceBoxes)
107 Записывает в MMaxLevels значение Other.MMaxLevels
108 Записывает в Elements значение MoveTemp(Other.Elements)
109 Записывает в Leafs значение MoveTemp(Other.Leafs)
110 Возвращает *this
```

<a id="sym-1401618"></a>

## Chaos::TBoundingVolumeHierarchy::UpdateHierarchy

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeHierarchy.h, строка 113 · prototype

```
void Chaos::TBoundingVolumeHierarchy::UpdateHierarchy(const bool AllowMultipleSplitting=DefaultAllowMultipleSplitting,const bool bUseVelocity=DefaultUseVelocity,const T Dt=DefaultDt)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394589)

<a id="sym-1401619"></a>

## Chaos::TBoundingVolumeHierarchy::UpdateHierarchy

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeHierarchy.h, строка 114 · prototype

```
void Chaos::TBoundingVolumeHierarchy::UpdateHierarchy(const TArray<uint32> & ActiveIndices,const bool AllowMultipleSplitting=DefaultAllowMultipleSplitting,const bool bUseVelocity=DefaultUseVelocity,const T Dt=DefaultDt)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394590)

<a id="sym-1401620"></a>

## Chaos::TBoundingVolumeHierarchy::Reinitialize

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeHierarchy.h, строка 116 · function

```
void Chaos::TBoundingVolumeHierarchy::Reinitialize(bool bUseVelocity,T Dt)
```

Передаёт управление UpdateHierarchy с аргументами DefaultAllowMultipleSplitting, bUseVelocity, Dt. Сам вызов записан как отдельная инструкция.

AST · строки 116–119

```
118 Вызывает UpdateHierarchy(DefaultAllowMultipleSplitting, bUseVelocity, Dt)
```

<a id="sym-1401621"></a>

## Chaos::TBoundingVolumeHierarchy::Reinitialize

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeHierarchy.h, строка 121 · function

```
void Chaos::TBoundingVolumeHierarchy::Reinitialize(const TArray<uint32> & ActiveIndices,bool bUseVelocity,T Dt)
```

Передаёт управление UpdateHierarchy с аргументами ActiveIndices, DefaultAllowMultipleSplitting, bUseVelocity, Dt. Сам вызов записан как отдельная инструкция.

AST · строки 121–124

```
123 Вызывает UpdateHierarchy(ActiveIndices, DefaultAllowMultipleSplitting, bUseVelocity, Dt)
```

<a id="sym-1401622"></a>

## Chaos::TBoundingVolumeHierarchy::FindAllIntersectionsImp

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeHierarchy.h, строка 127 · function

```
TArray<int32> Chaos::TBoundingVolumeHierarchy::FindAllIntersectionsImp(const T_INTERSECTION & Intersection) const
```

AST · строки 127–139

```
129 Если (Elements.Num())
131   Объявляет — TArray<int32> IntersectionList = FindAllIntersectionsHelper(Elements[0], Intersection);
132   Вызывает IntersectionList.Append(MGlobalObjects)
133   Возвращает IntersectionList
135 Иначе
137   Возвращает MGlobalObjects
```

<a id="sym-1401623"></a>

## Chaos::TBoundingVolumeHierarchy::VisitAllIntersections

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeHierarchy.h, строка 144 · function

```
void Chaos::TBoundingVolumeHierarchy::VisitAllIntersections(const FAABB3 & LocalBounds,const TVisitor & Visitor) const
```

AST · строки 144–150

```
146 Если (Elements.Num())
148   Вызывает VisitAllIntersectionsRecursive(Elements[0], LocalBounds, Visitor)
```

<a id="sym-1401624"></a>

## Chaos::TBoundingVolumeHierarchy::FindAllIntersections

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeHierarchy.h, строка 153 · function

```
TArray<int32> Chaos::TBoundingVolumeHierarchy::FindAllIntersections(const FAABB3 & Box) const
```

Возвращает результат FindAllIntersectionsImp с аргументами Box. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–153

```
153 Возвращает FindAllIntersectionsImp(Box)
```

<a id="sym-1401625"></a>

## Chaos::TBoundingVolumeHierarchy::FindAllIntersections

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeHierarchy.h, строка 154 · function

```
TArray<int32> Chaos::TBoundingVolumeHierarchy::FindAllIntersections(const TSpatialRay<T,d> & Ray) const
```

Возвращает результат FindAllIntersectionsImp с аргументами Ray. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–154

```
154 Возвращает FindAllIntersectionsImp(Ray)
```

<a id="sym-1401626"></a>

## Chaos::TBoundingVolumeHierarchy::FindAllIntersections

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeHierarchy.h, строка 155 · function

```
TArray<int32> Chaos::TBoundingVolumeHierarchy::FindAllIntersections(const TVector<T,d> & Point) const
```

Возвращает результат FindAllIntersectionsImp с аргументами Point. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–155

```
155 Возвращает FindAllIntersectionsImp(Point)
```

<a id="sym-1401627"></a>

## Chaos::TBoundingVolumeHierarchy::FindAllIntersections

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeHierarchy.h, строка 156 · prototype

```
TArray<int32> Chaos::TBoundingVolumeHierarchy::FindAllIntersections(const TGeometryParticles<T,d> & InParticles,const int32 i) const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394604)

<a id="sym-1401628"></a>

## Chaos::TBoundingVolumeHierarchy::GlobalObjects

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeHierarchy.h, строка 159 · function

```
const TArray<int32> & Chaos::TBoundingVolumeHierarchy::GlobalObjects() const
```

Границы Ctags · строки 159–162

```
161 Возвращает MGlobalObjects
```

<a id="sym-1401629"></a>

## Chaos::TBoundingVolumeHierarchy::GetWorldSpaceBoundingBox

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeHierarchy.h, строка 165 · prototype

```
const TAABB<T,d> & Chaos::TBoundingVolumeHierarchy::GetWorldSpaceBoundingBox(const TGeometryParticles<T,d> & InParticles,const int32 Index)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394584)

Комментарий исходника

```
TODO(mlentine): Need to move this elsewhere; probably on CollisionConstraint
```

<a id="sym-1401630"></a>

## Chaos::TBoundingVolumeHierarchy::DebugDraw

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeHierarchy.h, строка 168 · prototype

```
void Chaos::TBoundingVolumeHierarchy::DebugDraw(ISpacialDebugDrawInterface<T> * InInterface) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1401631"></a>

## Chaos::TBoundingVolumeHierarchy::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeHierarchy.h, строка 171 · prototype

```
void Chaos::TBoundingVolumeHierarchy::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394613)

<a id="sym-1401632"></a>

## Chaos::TBoundingVolumeHierarchy::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeHierarchy.h, строка 173 · function

```
void Chaos::TBoundingVolumeHierarchy::Serialize(FChaosArchive & Ar)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 173–176

```
175 Вызывает check(false)
```

<a id="sym-1401633"></a>

## Chaos::TBoundingVolumeHierarchy::PrintTree

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeHierarchy.h, строка 179 · function

```
void Chaos::TBoundingVolumeHierarchy::PrintTree(FString Prefix,const TBVHNode<T,d> * MyNode) const
```

AST · строки 179–186

```
181 Вызывает UE_LOGF(LogChaos, Verbose, "%lsNode has Box: (%f, %f, %f) to (%f, %f, %f) with %d Children", *Prefix, MyNode->MMin[0], MyNode->MMin[1], MyNode->MMin[2], MyNode->MMax[0], MyNode->MMax[1], MyNode->MMax[2], MyNode->MChildren.Num())
182 Перебор — for (auto& Child : MyNode->MChildren)
184   Вызывает PrintTree(Prefix + " ", &Elements[Child])
```

<a id="sym-1401634"></a>

## Chaos::TBoundingVolumeHierarchy::VisitAllIntersectionsRecursive

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeHierarchy.h, строка 189 · function

```
void Chaos::TBoundingVolumeHierarchy::VisitAllIntersectionsRecursive(const TBVHNode<T,d> & MyNode,const FAABB3 & ObjectBox,const TVisitor & Visitor) const
```

AST · строки 189–208

```
191 Объявляет — TAABB<T, d> Box(MyNode.MMin, MyNode.MMax);
192 Если (!Box.Intersects(ObjectBox))
194   Завершает вызов без значения
197 Если (MyNode.MChildren.Num() == 0)
199   Вызывает Visitor(Leafs[MyNode.LeafIndex])
200   Завершает вызов без значения
203 Объявляет — int32 NumChildren = MyNode.MChildren.Num();
204 Цикл — for (int32 Child = 0; Child < NumChildren; ++Child)
206   Вызывает VisitAllIntersectionsRecursive(Elements[MyNode.MChildren[Child]], ObjectBox, Visitor)
```

<a id="sym-1401635"></a>

## Chaos::TBoundingVolumeHierarchy::FindAllIntersectionsHelper

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeHierarchy.h, строка 211 · prototype

```
TArray<int32> Chaos::TBoundingVolumeHierarchy::FindAllIntersectionsHelper(const TBVHNode<T,d> & MyNode,const TVector<T,d> & Point) const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394594)

<a id="sym-1401636"></a>

## Chaos::TBoundingVolumeHierarchy::FindAllIntersectionsHelper

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeHierarchy.h, строка 212 · prototype

```
TArray<int32> Chaos::TBoundingVolumeHierarchy::FindAllIntersectionsHelper(const TBVHNode<T,d> & MyNode,const TAABB<T,d> & ObjectBox) const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394602)

<a id="sym-1401637"></a>

## Chaos::TBoundingVolumeHierarchy::FindAllIntersectionsHelper

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeHierarchy.h, строка 213 · prototype

```
TArray<int32> Chaos::TBoundingVolumeHierarchy::FindAllIntersectionsHelper(const TBVHNode<T,d> & MyNode,const TSpatialRay<T,d> & Ray) const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394603)

<a id="sym-1401638"></a>

## Chaos::TBoundingVolumeHierarchy::FindAllIntersectionsHelperRecursive

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeHierarchy.h, строка 216 · prototype

```
void Chaos::TBoundingVolumeHierarchy::FindAllIntersectionsHelperRecursive(const TBVHNode<T,d> & MyNode,const QUERY_OBJECT & ObjectBox,TArray<int32> & AccumulateElements) const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394601)

<a id="sym-1401639"></a>

## Chaos::TBoundingVolumeHierarchy::UpdateHierarchyImp

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeHierarchy.h, строка 217 · prototype

```
void Chaos::TBoundingVolumeHierarchy::UpdateHierarchyImp(const TArray<int32> & AllObjects,const bool bAllowMultipleSplitting,const bool bUseVelocity,const T Dt)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394591)

<a id="sym-1401640"></a>

## Chaos::TBoundingVolumeHierarchy::GenerateNextLevel

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeHierarchy.h, строка 219 · prototype

```
int32 Chaos::TBoundingVolumeHierarchy::GenerateNextLevel(const TVector<T,d> & GlobalMin,const TVector<T,d> & GlobalMax,const TArray<int32> & Objects,const int32 Axis,const int32 Level,const bool AllowMultipleSplitting,TArray<TBVHNode<T,d>> & OutElements,TArray<LEAF_TYPE> & OutLeafs)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394607)

<a id="sym-1401641"></a>

## Chaos::TBoundingVolumeHierarchy::GenerateNextLevel

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeHierarchy.h, строка 220 · prototype

```
int32 Chaos::TBoundingVolumeHierarchy::GenerateNextLevel(const TVector<T,d> & GlobalMin,const TVector<T,d> & GlobalMax,const TArray<int32> & Objects,const int32 Level,TArray<TBVHNode<T,d>> & OutElements,TArray<LEAF_TYPE> & OutLeafs)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394609)

<a id="sym-1401642"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeHierarchy.h, строка 232 · function

```
FArchive & Chaos::operator <<(FArchive & Ar,TBoundingVolumeHierarchy<OBJECT_ARRAY,LEAF_TYPE,T,d> & BVH)
```

Границы Ctags · строки 232–236

```
234 Вызывает BVH.Serialize(Ar)
235 Возвращает Ar
```

<a id="sym-1401643"></a>

## Chaos::ComputeBoundsThickness

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeUtilities.h, строка 21 · function

```
FVec3 Chaos::ComputeBoundsThickness(FVec3 Vel,FReal Dt,FReal MinBoundsThickness,FReal MaxBoundsThickness,FReal BoundsVelocityInflation)
```

AST · строки 21–29

```
23 Цикл — for (int i = 0; i < 3; ++i)
25   Объявляет — const FReal BoundsThickness = FMath::Abs(Vel[i]) * Dt * BoundsVelocityInflation;
26   Записывает в Vel[i] значение FMath::Clamp(BoundsThickness, MinBoundsThickness, MaxBoundsThickness)
28 Возвращает Vel
```

<a id="sym-1401644"></a>

## Chaos::ComputeBoundsThickness

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeUtilities.h, строка 31 · function

```
FVec3 Chaos::ComputeBoundsThickness(const TPBDRigidParticles<FReal,3> & InParticles,FReal Dt,int32 BodyIndex,FReal MinBoundsThickness,FReal BoundsVelocityInflation)
```

AST · строки 31–56

```
33 Объявляет — const bool bIsBounded = InParticles.HasBounds(BodyIndex);
34 Объявляет — const bool bIsCCD = InParticles.ControlFlags(BodyIndex).GetCCDEnabled();
36 Если (!bIsCCD && (BoundsVelocityInflation == FReal(0)))
38   Возвращает FVec3(MinBoundsThickness)
42 Объявляет — FReal MaxBoundsThickness = TNumericLimits<FReal>::Max();
43 Если (bIsBounded)
45   Если (bIsCCD)
47     Записывает в BoundsVelocityInflation значение FMath::Max(FReal(1), BoundsVelocityInflation)
49   Иначе
51     Записывает в MaxBoundsThickness значение Chaos_Bounds_MaxInflationScale * InParticles.LocalBounds(BodyIndex).Extents().GetMax()
55 Возвращает ComputeBoundsThickness(InParticles.GetV(BodyIndex), Dt, MinBoundsThickness, MaxBoundsThickness, BoundsVelocityInflation)
```

<a id="sym-1401645"></a>

## Chaos::ComputeBoundsThickness

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeUtilities.h, строка 59 · function

```
FVec3 Chaos::ComputeBoundsThickness(const THandle & ParticleHandle,FReal Dt,FReal MinBoundsThickness,FReal BoundsVelocityInflation)
```

AST · строки 59–94

```
61 Объявляет — const typename THandle::FDynamicParticleHandleType* RigidParticle = ParticleHandle.CastToRigidParticle();
62 Объявляет — const typename THandle::FKinematicParticleHandleType* KinematicParticle = ParticleHandle.CastToKinematicParticle();
63 Объявляет — const bool bIsBounded = ParticleHandle.HasBounds();
64 Объявляет — const bool bIsCCD = (RigidParticle != nullptr) && RigidParticle->CCDEnabled();
66 Если (!bIsCCD && (BoundsVelocityInflation == FReal(0)))
68   Возвращает FVec3(MinBoundsThickness)
74 Объявляет — FReal MaxBoundsThickness = TNumericLimits<FReal>::Max();
75 Если (bIsBounded)
77   Если (bIsCCD)
79     Записывает в BoundsVelocityInflation значение FMath::Max(FReal(1), BoundsVelocityInflation)
81   Иначе
83     Записывает в MaxBoundsThickness значение Chaos_Bounds_MaxInflationScale * ParticleHandle.LocalBounds().Extents().GetMax()
87 Объявляет — FVec3 Vel(0);
88 Если (KinematicParticle != nullptr)
90   Записывает в Vel значение KinematicParticle->V()
93 Возвращает ComputeBoundsThickness(Vel, Dt, MinBoundsThickness, MaxBoundsThickness, BoundsVelocityInflation)
```

<a id="sym-1401646"></a>

## Chaos::HasBoundingBox

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeUtilities.h, строка 97 · function

```
bool Chaos::HasBoundingBox(const OBJECT_ARRAY & Objects,const int32 i)
```

AST · строки 97–100

```
99 Возвращает Objects[i]->HasBoundingBox()
```

<a id="sym-1401647"></a>

## Chaos::HasBoundingBox

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeUtilities.h, строка 103 · function

```
bool Chaos::HasBoundingBox(const TParticles<T,d> & Objects,const int32 i)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 103–106

```
105 Возвращает true
```

<a id="sym-1401648"></a>

## Chaos::HasBoundingBox

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeUtilities.h, строка 109 · function

```
bool Chaos::HasBoundingBox(const TGeometryParticles<T,d> & Objects,const int32 i)
```

AST · строки 109–112

```
111 Возвращает Objects.GetGeometry(i)->HasBoundingBox()
```

<a id="sym-1401649"></a>

## Chaos::HasBoundingBox

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeUtilities.h, строка 115 · function

```
bool Chaos::HasBoundingBox(const TPBDRigidParticles<T,d> & Objects,const int32 i)
```

AST · строки 115–122

```
117 Если (Objects.GetGeometry(i))
119   Возвращает Objects.GetGeometry(i)->HasBoundingBox()
121 Возвращает Objects.CollisionParticles(i) != nullptr && Objects.CollisionParticles(i)->Size() > 0
```

<a id="sym-1401650"></a>

## Chaos::HasBoundingBox

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeUtilities.h, строка 125 · function

```
bool Chaos::HasBoundingBox(const Generic & Item)
```

Возвращает результат Item.HasBoundingBox без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает Item.HasBoundingBox()
```

<a id="sym-1401651"></a>

## Chaos::HasBoundingBox

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeUtilities.h, строка 131 · function

```
bool Chaos::HasBoundingBox(const TGeometryParticleHandleImp<T,d,bPersistent> & Handle)
```

Возвращает результат Handle.HasBounds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает Handle.HasBounds()
```

<a id="sym-1401652"></a>

## Chaos::HasBoundingBox

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeUtilities.h, строка 137 · function

```
bool Chaos::HasBoundingBox(const TPBDRigidParticleHandleImp<T,d,bPersistent> & Handle)
```

Возвращает результат Handle.HasBounds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–140

```
139 Возвращает Handle.HasBounds()
```

<a id="sym-1401653"></a>

## Chaos::GetWorldSpaceBoundingBox

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeUtilities.h, строка 143 · function

```
const TAABB<T,d> Chaos::GetWorldSpaceBoundingBox(const OBJECT_ARRAY & Objects,const int32 i,const TMap<int32,TAABB<T,d>> & WorldSpaceBoxes)
```

AST · строки 143–146

```
145 Возвращает Objects[i]->BoundingBox()
```

<a id="sym-1401654"></a>

## Chaos::GetWorldSpaceBoundingBox

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeUtilities.h, строка 149 · function

```
const TAABB<T,d> & Chaos::GetWorldSpaceBoundingBox(const TParticles<T,d> & Objects,const int32 i,const TMap<int32,TAABB<T,d>> & WorldSpaceBoxes)
```

Возвращает результат индексирования WorldSpaceBoxes значением i. Проверка допустимости индекса внутри оператора [] зависит от типа WorldSpaceBoxes.

Границы Ctags · строки 149–152

```
151 Возвращает WorldSpaceBoxes[i]
```

<a id="sym-1401655"></a>

## Chaos::GetWorldSpaceBoundingBox

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeUtilities.h, строка 155 · function

```
const TAABB<T,d> & Chaos::GetWorldSpaceBoundingBox(const TGeometryParticles<T,d> & Objects,const int32 i,const TMap<int32,TAABB<T,d>> & WorldSpaceBoxes)
```

Границы Ctags · строки 155–158

```
157 Возвращает GetWorldSpaceBoundingBox(static_cast<const TParticles<T, d>&>(Objects), i, WorldSpaceBoxes)
```

<a id="sym-1401656"></a>

## Chaos::GetWorldSpaceBoundingBox

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeUtilities.h, строка 161 · function

```
const TAABB<T,d> Chaos::GetWorldSpaceBoundingBox(const TPBDRigidParticles<T,d> & Objects,const int32 i,const TMap<int32,TAABB<T,d>> & WorldSpaceBoxes)
```

AST · строки 161–164

```
163 Возвращает GetWorldSpaceBoundingBox(static_cast<const TParticles<T, d>&>(Objects), i, WorldSpaceBoxes)
```

<a id="sym-1401657"></a>

## Chaos::ComputeWorldSpaceBoundingBox

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeUtilities.h, строка 167 · function

```
TAABB<T,d> Chaos::ComputeWorldSpaceBoundingBox(const TParticles<T,d> & Objects,const int32 i,bool bUseVelocity=false,T Dt=0)
```

AST · строки 167–171

```
169 Вызывает ensure(!bUseVelocity)
170 Возвращает TAABB<T, d>(Objects.GetX(i), Objects.GetX(i))
```

<a id="sym-1401658"></a>

## Chaos::ComputeWorldSpaceBoundingBox

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeUtilities.h, строка 174 · function

```
TAABB<T,d> Chaos::ComputeWorldSpaceBoundingBox(const TGeometryParticles<T,d> & Objects,const int32 i,bool bUseVelocity=false,T Dt=0)
```

AST · строки 174–180

```
176 Вызывает ensure(!bUseVelocity)
177 Объявляет — TRigidTransform<T, d> LocalToWorld(Objects.GetX(i), Objects.GetR(i));
178 Объявляет — const auto& LocalBoundingBox = Objects.GetGeometry(i)->BoundingBox();
179 Возвращает LocalBoundingBox.TransformedAABB(LocalToWorld)
```

<a id="sym-1401659"></a>

## Chaos::ComputeWorldSpaceBoundingBox

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeUtilities.h, строка 183 · function

```
TAABB<T,d> Chaos::ComputeWorldSpaceBoundingBox(const TPBDRigidParticles<T,d> & Objects,const int32 i,bool bUseVelocity=false,T Dt=0)
```

AST · строки 183–208

```
185 Объявляет — TRigidTransform<T, d> LocalToWorld(Objects.GetP(i), Objects.GetQ(i));
186 Объявляет — TAABB<T, d> WorldSpaceBox;
187 Если (Objects.GetGeometry(i))
189   Объявляет — const auto& LocalBoundingBox = Objects.GetGeometry(i)->BoundingBox();
190   Записывает в WorldSpaceBox значение LocalBoundingBox.TransformedAABB(LocalToWorld)
192 Иначе
194   Вызывает check(Objects.CollisionParticles(i) && Objects.CollisionParticles(i)->Size())
195   Объявляет — TAABB<T, d> LocalBoundingBox(Objects.CollisionParticles(i)->GetX(0), Objects.CollisionParticles(i)->GetX(0));
196   Цикл — for (uint32 j = 1; j < Objects.CollisionParticles(i)->Size(); ++j)
198     Вызывает LocalBoundingBox.GrowToInclude(Objects.CollisionParticles(i)->GetX(j))
200   Записывает в WorldSpaceBox значение LocalBoundingBox.TransformedAABB(LocalToWorld)
203 Если (bUseVelocity)
205   Вызывает WorldSpaceBox.ThickenSymmetrically(ComputeBoundsThickness(Objects, Dt, i, 0, 1))
207 Возвращает WorldSpaceBox
```

<a id="sym-1401660"></a>

## Chaos::ComputeWorldSpaceBoundingBoxForHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeUtilities.h, строка 211 · function

```
TAABB<T,d> Chaos::ComputeWorldSpaceBoundingBoxForHandle(const THandle & Handle)
```

AST · строки 211–231

```
213 Объявляет — const auto PBDRigid = Handle.CastToRigidParticle();
214 Объявляет — const bool bIsRigidDynamic = PBDRigid && PBDRigid->ObjectState() == EObjectStateType::Dynamic;
216 Объявляет — TRigidTransform<T, d> LocalToWorld = bIsRigidDynamic ? TRigidTransform<T, d>(PBDRigid->P(), PBDRigid->Q()) : TRigidTransform<T, d>(Handle.X(), Handle.R());
217 Если (Handle.Geometry())
219   Объявляет — const auto& LocalBoundingBox = Handle.Geometry()->BoundingBox();
220   Возвращает LocalBoundingBox.TransformedBox(LocalToWorld)
223 Вызывает check(PBDRigid)
224 Вызывает check(PBDRigid->CollisionParticles() && PBDRigid->CollisionParticles()->Size())
225 Объявляет — TAABB<T, d> LocalBoundingBox(PBDRigid->CollisionParticles()->X(0), PBDRigid->CollisionParticles()->X(0));
226 Цикл — for(uint32 j = 1; j < PBDRigid->CollisionParticles()->Size(); ++j)
228   Вызывает LocalBoundingBox.GrowToInclude(PBDRigid->CollisionParticles()->X(j))
230 Возвращает LocalBoundingBox.TransformedBox(LocalToWorld)
```

<a id="sym-1401661"></a>

## Chaos::ComputeWorldSpaceBoundingBox

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeUtilities.h, строка 234 · function

```
TAABB<T,d> Chaos::ComputeWorldSpaceBoundingBox(const TGeometryParticleHandleImp<T,d,bPersistent> & Handle,bool bUseVelocity=false,T Dt=0)
```

Возвращает результат Handle.WorldSpaceInflatedBounds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–237

```
236 Возвращает Handle.WorldSpaceInflatedBounds()
```

<a id="sym-1401662"></a>

## Chaos::ComputeWorldSpaceBoundingBox

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeUtilities.h, строка 240 · function

```
TAABB<T,d> Chaos::ComputeWorldSpaceBoundingBox(const TPBDRigidParticleHandleImp<T,d,bPersistent> & Handle,bool bUseVelocity=false,T Dt=0)
```

Возвращает результат Handle.WorldSpaceInflatedBounds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–243

```
242 Возвращает Handle.WorldSpaceInflatedBounds()
```

<a id="sym-1401663"></a>

## Chaos::ComputeWorldSpaceBoundingBox

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeUtilities.h, строка 246 · function

```
TAABB<T,3> Chaos::ComputeWorldSpaceBoundingBox(const GenericEntry & InEntry,bool bUseVelocity=false,T Dt=0)
```

AST · строки 246–250

```
248 Вызывает ensure(!bUseVelocity)
249 Возвращает InEntry.BoundingBox()
```

<a id="sym-1401664"></a>

## Chaos::ComputeGlobalBoxAndSplitAxis

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeUtilities.h, строка 253 · function

```
const TAABB<T,d> Chaos::ComputeGlobalBoxAndSplitAxis(const OBJECT_ARRAY & Objects,const TArray<int32> & AllObjects,const TMap<int32,TAABB<T,d>> & WorldSpaceBoxes,bool bAllowMultipleSplitting,int32 & OutAxis)
```

AST · строки 253–277

```
255 Объявляет — TAABB<T, d> GlobalBox = GetWorldSpaceBoundingBox(Objects, AllObjects[0], WorldSpaceBoxes);
256 Цикл — for (int32 i = 1; i < AllObjects.Num(); ++i)
258   Вызывает GlobalBox.GrowToInclude(GetWorldSpaceBoundingBox(Objects, AllObjects[i], WorldSpaceBoxes))
260 Объявляет — int32 Axis = 0;
261 Объявляет — TVector<T, d> GlobalExtents = GlobalBox.Extents();
262 Если (GlobalExtents[2] > GlobalExtents[0] && GlobalExtents[2] > GlobalExtents[1])
264   Записывает в Axis значение 2
266 Иначе
266   Если (GlobalExtents[1] > GlobalExtents[0])
268     Записывает в Axis значение 1
270 Если (bAllowMultipleSplitting && GlobalExtents[Axis] < GlobalExtents[(Axis + 1) % 3] * 1.25 && GlobalExtents[Axis] < GlobalExtents[(Axis + 2) % 3] * 1.25 && AllObjects.Num() > 4 * MIN_NUM_OBJECTS)
272   Записывает в Axis значение -1
275 Записывает в OutAxis значение Axis
276 Возвращает GlobalBox
```

<a id="sym-1401665"></a>

## Chaos::ComputeGlobalBoxAndSplitAxis

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeUtilities.h, строка 280 · function

```
const TAABB<T,d> Chaos::ComputeGlobalBoxAndSplitAxis(const TParticles<T,d> & Objects,const TArray<int32> & AllObjects,const TMap<int32,TAABB<T,d>> & WorldSpaceBoxes,bool bAllowMultipleSplitting,int32 & OutAxis)
```

AST · строки 280–326

```
283 Объявляет — TPair<int32, int32> Counts[d];
285 Цикл — for (int32 i = 0; i < d; ++i)
287   Записывает в Counts[i].Key значение 0
288   Записывает в Counts[i].Value значение 0
289 Операция — ;
291 Объявляет — auto CountLambda = [&](const TVector<T, d>& Point) { for (int32 i = 0; i < d; ++i) { Counts[i].Key += Point[i] > 0 ? 0 : 1; Counts[i].Value += Point[i] > 0 ? 1 : 0; }; };
300 Объявляет — TAABB<T, d> GlobalBox = GetWorldSpaceBoundingBox(Objects, AllObjects[0], WorldSpaceBoxes);
301 Вызывает CountLambda(GlobalBox.Center())
302 Цикл — for (int32 i = 1; i < AllObjects.Num(); ++i)
304   Объявляет — TAABB<T, d> PtBox = GetWorldSpaceBoundingBox(Objects, AllObjects[i], WorldSpaceBoxes);
305   Вызывает GlobalBox.GrowToInclude(PtBox)
306   Вызывает CountLambda(PtBox.Center())
310 Объявляет — int32 BestAxis = 0;
311 Объявляет — int32 MaxCulled = 0;
312 Цикл — for (int32 Axis = 0; Axis < d; ++Axis)
314   Объявляет — int32 CulledWorstCase = FMath::Min(Counts[Axis].Key, Counts[Axis].Value);
315   Если (CulledWorstCase > MaxCulled)
317     Записывает в MaxCulled значение CulledWorstCase
318     Записывает в BestAxis значение Axis
324 Записывает в OutAxis значение BestAxis
325 Возвращает GlobalBox
```

<a id="sym-1401666"></a>

## Chaos::ComputeGlobalBoxAndSplitAxis::__anonde92f95d0102

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeUtilities.h, строка 292 · function

```
Chaos::ComputeGlobalBoxAndSplitAxis::__anonde92f95d0102(const TVector<T, d>& Point)
```

Лямбда AST · строки 292–298

```
291 Захват лямбды — [&]
293 Цикл — for (int32 i = 0; i < d; ++i)
295   Обновляет Counts[i].Key операцией += с Point[i] > 0 ? 0 : 1
296   Обновляет Counts[i].Value операцией += с Point[i] > 0 ? 1 : 0
297 Операция — ;
```

<a id="sym-1401667"></a>

## Chaos::ComputeAllWorldSpaceBoundingBoxes

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeUtilities.h, строка 329 · function

```
void Chaos::ComputeAllWorldSpaceBoundingBoxes(const OBJECT_ARRAY & Objects,const TArray<int32> & AllObjects,const bool bUseVelocity,const T Dt,TMap<int32,TAABB<T,d>> & WorldSpaceBoxes)
```

Передаёт управление check с аргументами !bUseVelocity. Сам вызов записан как отдельная инструкция.

AST · строки 329–332

```
331 Вызывает check(!bUseVelocity)
```

<a id="sym-1401668"></a>

## Chaos::ComputeAllWorldSpaceBoundingBoxes

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeUtilities.h, строка 335 · function

```
void Chaos::ComputeAllWorldSpaceBoundingBoxes(const TParticles<T,d> & Objects,const TArray<int32> & AllObjects,const bool bUseVelocity,const T Dt,TMap<int32,TAABB<T,d>> & WorldSpaceBoxes)
```

AST · строки 335–345

```
337 Вызывает check(!bUseVelocity)
338 Вызывает WorldSpaceBoxes.Reserve(AllObjects.Num())
340 Перебор — for (int32 i : AllObjects)
342   Записывает в WorldSpaceBoxes.FindOrAdd(i) значение ComputeWorldSpaceBoundingBox(Objects, i)
```

<a id="sym-1401669"></a>

## Chaos::ComputeAllWorldSpaceBoundingBoxes

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeUtilities.h, строка 348 · function

```
void Chaos::ComputeAllWorldSpaceBoundingBoxes(const TGeometryParticles<T,d> & Objects,const TArray<int32> & AllObjects,const bool bUseVelocity,const T Dt,TMap<int32,TAABB<T,d>> & WorldSpaceBoxes)
```

AST · строки 348–358

```
350 Вызывает check(!bUseVelocity)
351 Вызывает WorldSpaceBoxes.Reserve(AllObjects.Num())
353 Перебор — for (int32 i : AllObjects)
355   Записывает в WorldSpaceBoxes.FindOrAdd(i) значение ComputeWorldSpaceBoundingBox(Objects, i)
```

<a id="sym-1401670"></a>

## Chaos::ComputeAllWorldSpaceBoundingBoxes

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeUtilities.h, строка 361 · function

```
void Chaos::ComputeAllWorldSpaceBoundingBoxes(const TPBDRigidParticles<T,d> & Objects,const TArray<int32> & AllObjects,const bool bUseVelocity,const T Dt,TMap<int32,TAABB<T,d>> & WorldSpaceBoxes)
```

AST · строки 361–372

```
363 Вызывает WorldSpaceBoxes.Reserve(AllObjects.Num())
365 Цикл — for (int32 i = 0; i < AllObjects.Num(); ++i)
367   Объявляет — const int32 BodyIndex = AllObjects[i];
368   Объявляет — TAABB<T, d>& WorldSpaceBox = WorldSpaceBoxes.FindOrAdd(BodyIndex);
369   Записывает в WorldSpaceBox значение ComputeWorldSpaceBoundingBox(Objects, BodyIndex, bUseVelocity, Dt)
```

<a id="sym-1401671"></a>

## Chaos::CParticleView::Requires

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeUtilities.h, строка 379 · prototype

```
decltype(T::THandleType) Chaos::CParticleView::Requires()
```

Реализация для этой записи пока не установлена.

<a id="sym-1401672"></a>

## Chaos::ComputeAllWorldSpaceBoundingBoxes

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeUtilities.h, строка 384 · function

```
TEnableIf<TModels_V<CParticleView,ParticleView>>::Type Chaos::ComputeAllWorldSpaceBoundingBoxes(const ParticleView & Particles,const TArray<bool> & RequiresBounds,const bool bUseVelocity,const T Dt,TArray<TAABB<T,d>> & WorldSpaceBoxes)
```

AST · строки 384–401

```
386 Вызывает WorldSpaceBoxes.AddUninitialized(Particles.Num())
387 Вызывает ParticlesParallelFor(Particles, [&RequiresBounds, &WorldSpaceBoxes, bUseVelocity, Dt](const auto& Particle, int32 Index) { if (RequiresBounds[Index]) { WorldSpaceBoxes[Index] = ComputeWorldSpaceBoundingBox(Particle); if (bUseVelocity) { if (const auto PBDRigid = Particle.AsDynamic()) { WorldSpaceBoxes[Index].ThickenSymmetrically(ComputeBoundsThickness(*PBDRigid, Dt, 0, 1)); } } } })
```

<a id="sym-1401673"></a>

## Chaos::ComputeAllWorldSpaceBoundingBoxes::__anonde92f95d0202

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeUtilities.h, строка 388 · function

```
Chaos::ComputeAllWorldSpaceBoundingBoxes::__anonde92f95d0202(const auto& Particle, int32 Index)
```

Лямбда AST · строки 388–400

```
387 Захват лямбды — [&RequiresBounds, &WorldSpaceBoxes, bUseVelocity, Dt]
389 Если (RequiresBounds[Index])
391   Записывает в WorldSpaceBoxes[Index] значение ComputeWorldSpaceBoundingBox(Particle)
392   Если (bUseVelocity)
394     Если (const auto PBDRigid = Particle.AsDynamic())
396       Вызывает WorldSpaceBoxes[Index].ThickenSymmetrically(ComputeBoundsThickness(*PBDRigid, Dt, 0, 1))
```

<a id="sym-1401674"></a>

## Chaos::ComputeAllWorldSpaceBoundingBoxes

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeUtilities.h, строка 404 · function

```
TEnableIf<!TModels_V<CParticleView,ParticleView>>::Type Chaos::ComputeAllWorldSpaceBoundingBoxes(const ParticleView & Particles,const TArray<bool> & RequiresBounds,const bool bUseVelocity,const T Dt,TArray<TAABB<T,d>> & WorldSpaceBoxes)
```

AST · строки 404–414

```
406 Вызывает WorldSpaceBoxes.AddUninitialized(Particles.Num())
407 Вызывает ParticlesParallelFor(Particles, [&RequiresBounds, &WorldSpaceBoxes, bUseVelocity, Dt](const auto& Particle, int32 Index) { if(RequiresBounds[Index]) { WorldSpaceBoxes[Index] = ComputeWorldSpaceBoundingBox(Particle); } })
```

<a id="sym-1401675"></a>

## Chaos::ComputeAllWorldSpaceBoundingBoxes::__anonde92f95d0302

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeUtilities.h, строка 408 · function

```
Chaos::ComputeAllWorldSpaceBoundingBoxes::__anonde92f95d0302(const auto& Particle, int32 Index)
```

Лямбда AST · строки 408–413

```
407 Захват лямбды — [&RequiresBounds, &WorldSpaceBoxes, bUseVelocity, Dt]
409 Если (RequiresBounds[Index])
411   Записывает в WorldSpaceBoxes[Index] значение ComputeWorldSpaceBoundingBox(Particle)
```

<a id="sym-1401676"></a>

## Chaos::GetObjectCount

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeUtilities.h, строка 417 · function

```
int32 Chaos::GetObjectCount(const OBJECT_ARRAY & Objects)
```

Возвращает результат Objects.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 417–420

```
419 Возвращает Objects.Num()
```

<a id="sym-1401677"></a>

## Chaos::GetObjectCount

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeUtilities.h, строка 423 · function

```
int32 Chaos::GetObjectCount(const TParticles<T,d> & Objects)
```

Возвращает результат Objects.Size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 423–426

```
425 Возвращает Objects.Size()
```

<a id="sym-1401678"></a>

## Chaos::GetObjectCount

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeUtilities.h, строка 429 · function

```
int32 Chaos::GetObjectCount(const TGeometryParticles<T,d> & Objects)
```

AST · строки 429–432

```
431 Возвращает GetObjectCount(static_cast<const TParticles<T, d>&>(Objects))
```

<a id="sym-1401679"></a>

## Chaos::GetObjectCount

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeUtilities.h, строка 435 · function

```
int32 Chaos::GetObjectCount(const TPBDRigidParticles<T,d> & Objects)
```

AST · строки 435–438

```
437 Возвращает GetObjectCount(static_cast<const TParticles<T, d>&>(Objects))
```

<a id="sym-1401680"></a>

## Chaos::IsDisabled

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeUtilities.h, строка 441 · function

```
bool Chaos::IsDisabled(const OBJECT_ARRAY & Objects,const uint32 Index)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 441–444

```
443 Возвращает false
```

<a id="sym-1401681"></a>

## Chaos::IsDisabled

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeUtilities.h, строка 447 · function

```
bool Chaos::IsDisabled(const TGeometryParticles<T,d> & Objects,const uint32 Index)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 447–450

```
449 Возвращает false
```

<a id="sym-1401682"></a>

## Chaos::IsDisabled

Source/Runtime/Experimental/Chaos/Public/Chaos/BoundingVolumeUtilities.h, строка 453 · function

```
bool Chaos::IsDisabled(const TPBDRigidParticles<T,d> & Objects,const uint32 Index)
```

Возвращает результат Objects.Disabled с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 453–456

```
455 Возвращает Objects.Disabled(Index)
```

<a id="sym-1401683"></a>

## Chaos::TBox::StaticType

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 28 · function

```
EImplicitObjectType Chaos::TBox::StaticType()
```

AST · строки 28–28

```
28 Возвращает ImplicitObjectType::Box
```

<a id="sym-1401684"></a>

## Chaos::TBox::TBox

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 31 · function

```
Chaos::TBox::TBox()
```

Границы Ctags · строки 31–32

```
32 Пустое тело функции.
```

<a id="sym-1401685"></a>

## Chaos::TBox::TBox

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 33 · function

```
Chaos::TBox::TBox(const TVector<T,d> & Min,const TVector<T,d> & Max)
```

Границы Ctags · строки 33–42

```
36 Пустое тело функции.
```

<a id="sym-1401686"></a>

## Chaos::TBox::TBox

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 47 · function

```
Chaos::TBox::TBox(const TVector<T,d> & InMin,const TVector<T,d> & InMax,FReal InMargin)
```

Границы Ctags · строки 47–52

```
50 Записывает в AABB значение TAABB<T, d>(InMin, InMax)
51 Вызывает SetMargin(ClampedMargin(InMargin))
```

<a id="sym-1401687"></a>

## Chaos::TBox::TBox

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 54 · function

```
Chaos::TBox::TBox(const TBox<T,d> & Other)
```

Границы Ctags · строки 54–59

```
58 Вызывает SetMargin(Other.GetMarginf())
```

<a id="sym-1401688"></a>

## Chaos::TBox::TBox

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 61 · function

```
Chaos::TBox::TBox(TBox<T,d> && Other)
```

Границы Ctags · строки 61–66

```
65 Вызывает SetMargin(Other.GetMarginf())
```

<a id="sym-1401689"></a>

## Chaos::TBox::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 68 · function

```
TBox<T,d> & Chaos::TBox::operator =(const TBox<T,d> & Other)
```

Границы Ctags · строки 68–78

```
70 Записывает в this->Type значение Other.Type
71 Записывает в this->bIsConvex значение Other.bIsConvex
72 Записывает в this->bDoCollide значение Other.bDoCollide
73 Записывает в this->bHasBoundingBox значение Other.bHasBoundingBox
75 Записывает в AABB значение Other.AABB
76 Вызывает SetMargin(Other.GetMarginf())
77 Возвращает *this
```

<a id="sym-1401690"></a>

## Chaos::TBox::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 80 · function

```
TBox<T,d> & Chaos::TBox::operator =(TBox<T,d> && Other)
```

Границы Ctags · строки 80–90

```
82 Записывает в this->Type значение Other.Type
83 Записывает в this->bIsConvex значение Other.bIsConvex
84 Записывает в this->bDoCollide значение Other.bDoCollide
85 Записывает в this->bHasBoundingBox значение Other.bHasBoundingBox
87 Записывает в AABB значение MoveTemp(Other.AABB)
88 Вызывает SetMargin(Other.GetMarginf())
89 Возвращает *this
```

<a id="sym-1401691"></a>

## Chaos::TBox::~TBox

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 92 · prototype

```
Chaos::TBox::~TBox()
```

Явное объявление · строки 92–92

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1401692"></a>

## Chaos::TBox::CopyGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 94 · function

```
Chaos::FImplicitObjectPtr Chaos::TBox::CopyGeometry() const
```

AST · строки 94–97

```
96 Возвращает Chaos::FImplicitObjectPtr(new TBox<T,d>(*this))
```

<a id="sym-1401693"></a>

## Chaos::TBox::CopyGeometryWithScale

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 99 · function

```
Chaos::FImplicitObjectPtr Chaos::TBox::CopyGeometryWithScale(const FVec3 & Scale) const
```

AST · строки 99–102

```
101 Возвращает Chaos::FImplicitObjectPtr(new TBox<T, d>(AABB.Min() * Scale, AABB.Max() * Scale, Margin * Scale.Min()))
```

<a id="sym-1401694"></a>

## Chaos::TBox::GetRadius

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 104 · function

```
FReal Chaos::TBox::GetRadius() const
```

AST · строки 104–107

```
106 Возвращает 0.0f
```

<a id="sym-1401695"></a>

## Chaos::TBox::ComputeLocalSamplePoints

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 112 · function

```
TArray<TVector<T,d>> Chaos::TBox::ComputeLocalSamplePoints() const
```

AST · строки 112–115

```
114 Возвращает BoundingBox().ComputeLocalSamplePoints()
```

<a id="sym-1401696"></a>

## Chaos::TBox::ComputeSamplePoints

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 120 · function

```
TArray<TVector<T,d>> Chaos::TBox::ComputeSamplePoints() const
```

AST · строки 120–123

```
122 Возвращает BoundingBox().ComputeSamplePoints()
```

<a id="sym-1401697"></a>

## Chaos::TBox::Contains

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 125 · function

```
bool Chaos::TBox::Contains(const TVector<T,d> & Point) const
```

AST · строки 125–128

```
127 Возвращает BoundingBox().Contains(Point)
```

<a id="sym-1401698"></a>

## Chaos::TBox::Contains

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 130 · function

```
bool Chaos::TBox::Contains(const TVector<T,d> & Point,const T Tolerance) const
```

AST · строки 130–133

```
132 Возвращает BoundingBox().Contains(Point, Tolerance)
```

<a id="sym-1401699"></a>

## Chaos::TBox::Min

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 136 · function

```
const TVector<T,d> & Chaos::TBox::Min() const
```

Возвращает результат AABB.Min без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 136–139

```
138 Возвращает AABB.Min()
```

<a id="sym-1401700"></a>

## Chaos::TBox::Max

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 142 · function

```
const TVector<T,d> & Chaos::TBox::Max() const
```

Возвращает результат AABB.Max без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 142–145

```
144 Возвращает AABB.Max()
```

<a id="sym-1401701"></a>

## Chaos::TBox::BoundingBox

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 148 · function

```
const TAABB<FReal,3> Chaos::TBox::BoundingBox() const
```

AST · строки 148–152

```
151 Возвращает TAABB<FReal, 3>(AABB)
```

<a id="sym-1401702"></a>

## Chaos::TBox::ClampedMargin

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 155 · function

```
FReal Chaos::TBox::ClampedMargin(FReal InMargin) const
```

AST · строки 155–159

```
157 Объявляет — FReal MaxMargin = 0.5f * AABB.Extents().Min();
158 Возвращает FMath::Min(InMargin, MaxMargin)
```

<a id="sym-1401703"></a>

## Chaos::TBox::PhiWithNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 162 · function

```
FReal Chaos::TBox::PhiWithNormal(const FVec3 & Pos,FVec3 & Normal) const
```

Возвращает результат AABB.PhiWithNormal с аргументами Pos, Normal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–165

```
164 Возвращает AABB.PhiWithNormal(Pos, Normal)
```

<a id="sym-1401704"></a>

## Chaos::TBox::PhiWithNormalScaled

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 167 · function

```
FReal Chaos::TBox::PhiWithNormalScaled(const FVec3 & Pos,const FVec3 & Scale,FVec3 & Normal) const
```

AST · строки 167–170

```
169 Возвращает TAABB<T, d>(Scale * AABB.Min(), Scale * AABB.Max()).PhiWithNormal(Pos, Normal)
```

<a id="sym-1401705"></a>

## Chaos::TBox::RaycastFast

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 172 · function

```
bool Chaos::TBox::RaycastFast(const TVector<T,d> & InMin,const TVector<T,d> & InMax,const TVector<T,d> & StartPoint,const TVector<T,d> & Dir,const TVector<T,d> & InvDir,const bool * bParallel,const T Length,const T InvLength,T & OutTime,TVector<T,d> & OutPosition)
```

AST · строки 172–175

```
174 Возвращает TAABB<T, d>(InMin, InMax).RaycastFast(StartPoint, Dir, InvDir, bParallel, Length, InvLength, OutTime, OutPosition)
```

<a id="sym-1401706"></a>

## Chaos::TBox::Raycast

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 177 · function

```
bool Chaos::TBox::Raycast(const FVec3 & StartPoint,const FVec3 & Dir,const FReal Length,const FReal Thickness,FReal & OutTime,FVec3 & OutPosition,FVec3 & OutNormal,int32 & OutFaceIndex) const
```

AST · строки 177–184

```
179 Если (AABB.Raycast(StartPoint, Dir, Length, Thickness, OutTime, OutPosition, OutNormal, OutFaceIndex))
181   Возвращает true
183 Возвращает false
```

<a id="sym-1401707"></a>

## Chaos::TBox::FindClosestPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 186 · function

```
TVector<T,d> Chaos::TBox::FindClosestPoint(const TVector<T,d> & StartPoint,const T Thickness=(T)0) const
```

Возвращает результат AABB.FindClosestPoint с аргументами StartPoint, Thickness. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–189

```
188 Возвращает AABB.FindClosestPoint(StartPoint, Thickness)
```

<a id="sym-1401708"></a>

## Chaos::TBox::FindClosestIntersectionImp

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 191 · function

```
Pair<FVec3,bool> Chaos::TBox::FindClosestIntersectionImp(const FVec3 & StartPoint,const FVec3 & EndPoint,const FReal Thickness) const
```

Возвращает результат AABB.FindClosestIntersectionImp с аргументами StartPoint, EndPoint, Thickness. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–194

```
193 Возвращает AABB.FindClosestIntersectionImp(StartPoint, EndPoint, Thickness)
```

<a id="sym-1401709"></a>

## Chaos::TBox::FindGeometryOpposingNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 196 · function

```
FVec3 Chaos::TBox::FindGeometryOpposingNormal(const FVec3 & DenormDir,int32 FaceIndex,const FVec3 & OriginalNormal) const
```

Возвращает результат AABB.FindGeometryOpposingNormal с аргументами DenormDir, FaceIndex, OriginalNormal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–199

```
198 Возвращает AABB.FindGeometryOpposingNormal(DenormDir, FaceIndex, OriginalNormal)
```

<a id="sym-1401710"></a>

## Chaos::TBox::GetMostOpposingPlane

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 202 · function

```
int32 Chaos::TBox::GetMostOpposingPlane(const TVector<T,d> & Normal) const
```

AST · строки 202–211

```
205 Объявляет — int32 AxisIndex = FVec3(Normal.GetAbs()).MaxAxis();
206 Если (Normal[AxisIndex] < 0.0f)
208   Обновляет AxisIndex операцией += с 3
210 Возвращает AxisIndex
```

<a id="sym-1401711"></a>

## Chaos::TBox::GetMostOpposingPlaneScaled

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 213 · function

```
int32 Chaos::TBox::GetMostOpposingPlaneScaled(const TVector<T,d> & Normal,const TVector<T,d> & Scale) const
```

Возвращает результат GetMostOpposingPlane с аргументами Normal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–217

```
216 Возвращает GetMostOpposingPlane(Normal)
```

<a id="sym-1401712"></a>

## Chaos::TBox::GetClosestEdge

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 221 · function

```
FVec3 Chaos::TBox::GetClosestEdge(int32 PlaneIndexHint,const FVec3 & Position,FVec3 & OutEdgePos0,FVec3 & OutEdgePos1) const
```

AST · строки 221–258

```
223 Объявляет — TVector<T, d> ClosestEdgePosition = FVec3(0);
224 Если (PlaneIndexHint >= 0)
226   Объявляет — FReal ClosestDistanceSq = FLT_MAX;
228   Объявляет — int32 PlaneVerticesNum = NumPlaneVertices(PlaneIndexHint);
229   Если (PlaneVerticesNum > 0)
231     Объявляет — FVec3 P0 = GetVertex(GetPlaneVertex(PlaneIndexHint, PlaneVerticesNum - 1));
232     Цикл — for (int32 PlaneVertexIndex = 0; PlaneVertexIndex < PlaneVerticesNum; ++PlaneVertexIndex)
234       Объявляет — const int32 VertexIndex = GetPlaneVertex(PlaneIndexHint, PlaneVertexIndex);
235       Объявляет — const TVector<T, d> P1 = GetVertex(VertexIndex);
237       Объявляет — const TVector<T, d> EdgePosition = FMath::ClosestPointOnLine(P0, P1, Position);
238       Объявляет — const FReal EdgeDistanceSq = (EdgePosition - Position).SizeSquared();
240       Если (EdgeDistanceSq < ClosestDistanceSq)
242         Записывает в ClosestDistanceSq значение EdgeDistanceSq
243         Записывает в ClosestEdgePosition значение EdgePosition
244         Записывает в OutEdgePos0 значение P0
245         Записывает в OutEdgePos1 значение P1
248       Записывает в P0 значение P1
252 Иначе
255   Вызывает check(false)
257 Возвращает ClosestEdgePosition
```

<a id="sym-1401713"></a>

## Chaos::TBox::GetClosestEdgePosition

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 261 · function

```
TVector<T,d> Chaos::TBox::GetClosestEdgePosition(int32 PlaneIndexHint,const TVector<T,d> & Position) const
```

AST · строки 261–265

```
263 Объявляет — TVector<T, d> Unused0, Unused1;
264 Возвращает GetClosestEdge(PlaneIndexHint, Position, Unused0, Unused1)
```

<a id="sym-1401714"></a>

## Chaos::TBox::GetClosestEdgeVertices

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 267 · function

```
bool Chaos::TBox::GetClosestEdgeVertices(int32 PlaneIndexHint,const FVec3 & Position,int32 & OutVertexIndex0,int32 & OutVertexIndex1) const
```

AST · строки 267–306

```
269 Если (PlaneIndexHint >= 0)
271   Объявляет — FReal ClosestDistanceSq = FLT_MAX;
273   Объявляет — int32 PlaneVerticesNum = NumPlaneVertices(PlaneIndexHint);
274   Если (PlaneVerticesNum > 0)
276     Объявляет — int32 VertexIndex0 = GetPlaneVertex(PlaneIndexHint, PlaneVerticesNum - 1);
277     Объявляет — FVec3 P0 = GetVertex(VertexIndex0);
279     Цикл — for (int32 PlaneVertexIndex = 0; PlaneVertexIndex < PlaneVerticesNum; ++PlaneVertexIndex)
281       Объявляет — const int32 VertexIndex1 = GetPlaneVertex(PlaneIndexHint, PlaneVertexIndex);
282       Объявляет — const FVec3 P1 = GetVertex(VertexIndex1);
284       Объявляет — const TVector<T, d> EdgePosition = FMath::ClosestPointOnLine(P0, P1, Position);
285       Объявляет — const FReal EdgeDistanceSq = (EdgePosition - Position).SizeSquared();
287       Если (EdgeDistanceSq < ClosestDistanceSq)
289         Записывает в OutVertexIndex0 значение VertexIndex0
290         Записывает в OutVertexIndex1 значение VertexIndex1
291         Записывает в ClosestDistanceSq значение EdgeDistanceSq
294       Записывает в VertexIndex0 значение VertexIndex1
295       Записывает в P0 значение P1
297     Возвращает true
300 Иначе
303   Вызывает check(false)
305 Возвращает false
```

<a id="sym-1401715"></a>

## Chaos::TBox::FindVertexPlanes

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 310 · function

```
int32 Chaos::TBox::FindVertexPlanes(int32 VertexIndex,int32 * OutVertexPlanes,int32 MaxVertexPlanes) const
```

Возвращает результат SStructureData.FindVertexPlanes с аргументами VertexIndex, OutVertexPlanes, MaxVertexPlanes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 310–313

```
312 Возвращает SStructureData.FindVertexPlanes(VertexIndex, OutVertexPlanes, MaxVertexPlanes)
```

<a id="sym-1401716"></a>

## Chaos::TBox::GetVertexPlanes3

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 317 · function

```
int32 Chaos::TBox::GetVertexPlanes3(int32 VertexIndex,int32 & PlaneIndex0,int32 & PlaneIndex1,int32 & PlaneIndex2) const
```

Возвращает результат SStructureData.GetVertexPlanes3 с аргументами VertexIndex, PlaneIndex0, PlaneIndex1, PlaneIndex2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 317–320

```
319 Возвращает SStructureData.GetVertexPlanes3(VertexIndex, PlaneIndex0, PlaneIndex1, PlaneIndex2)
```

<a id="sym-1401717"></a>

## Chaos::TBox::NumPlaneVertices

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 323 · function

```
int32 Chaos::TBox::NumPlaneVertices(int32 PlaneIndex) const
```

Возвращает результат SStructureData.NumPlaneVertices с аргументами PlaneIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 323–326

```
325 Возвращает SStructureData.NumPlaneVertices(PlaneIndex)
```

<a id="sym-1401718"></a>

## Chaos::TBox::GetPlaneVertex

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 329 · function

```
int32 Chaos::TBox::GetPlaneVertex(int32 PlaneIndex,int32 PlaneVertexIndex) const
```

Возвращает результат SStructureData.GetPlaneVertex с аргументами PlaneIndex, PlaneVertexIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 329–332

```
331 Возвращает SStructureData.GetPlaneVertex(PlaneIndex, PlaneVertexIndex)
```

<a id="sym-1401719"></a>

## Chaos::TBox::GetEdgeVertex

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 334 · function

```
int32 Chaos::TBox::GetEdgeVertex(int32 EdgeIndex,int32 EdgeVertexIndex) const
```

Возвращает результат SStructureData.GetEdgeVertex с аргументами EdgeIndex, EdgeVertexIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 334–337

```
336 Возвращает SStructureData.GetEdgeVertex(EdgeIndex, EdgeVertexIndex)
```

<a id="sym-1401720"></a>

## Chaos::TBox::GetEdgePlane

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 339 · function

```
int32 Chaos::TBox::GetEdgePlane(int32 EdgeIndex,int32 EdgePlaneIndex) const
```

Возвращает результат SStructureData.GetEdgePlane с аргументами EdgeIndex, EdgePlaneIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 339–342

```
341 Возвращает SStructureData.GetEdgePlane(EdgeIndex, EdgePlaneIndex)
```

<a id="sym-1401721"></a>

## Chaos::TBox::NumPlanes

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 344 · function

```
int32 Chaos::TBox::NumPlanes() const
```

Возвращает результат SNormals.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 344–344

```
344 Возвращает SNormals.Num()
```

<a id="sym-1401722"></a>

## Chaos::TBox::NumEdges

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 346 · function

```
int32 Chaos::TBox::NumEdges() const
```

Возвращает результат SStructureData.NumEdges без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 346–346

```
346 Возвращает SStructureData.NumEdges()
```

<a id="sym-1401723"></a>

## Chaos::TBox::NumVertices

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 348 · function

```
int32 Chaos::TBox::NumVertices() const
```

Возвращает результат SVertices.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 348–348

```
348 Возвращает SVertices.Num()
```

<a id="sym-1401724"></a>

## Chaos::TBox::GetPlane

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 351 · function

```
const TPlaneConcrete<FReal> Chaos::TBox::GetPlane(int32 FaceIndex) const
```

AST · строки 351–356

```
353 Объявляет — const FVec3& PlaneN = SNormals[FaceIndex];
354 Объявляет — const FVec3 PlaneX = AABB.Center() + 0.5f * (PlaneN * AABB.Extents());
355 Возвращает TPlaneConcrete<FReal>(PlaneX, PlaneN)
```

<a id="sym-1401725"></a>

## Chaos::TBox::GetPlaneNX

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 358 · function

```
void Chaos::TBox::GetPlaneNX(const int32 FaceIndex,FVec3 & OutN,FVec3 & OutX) const
```

AST · строки 358–362

```
360 Записывает в OutN значение SNormals[FaceIndex]
361 Записывает в OutX значение AABB.Center() + 0.5f * (SNormals[FaceIndex] * AABB.Extents())
```

<a id="sym-1401726"></a>

## Chaos::TBox::GetVertex

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 365 · function

```
const FVec3 Chaos::TBox::GetVertex(int32 VertexIndex) const
```

AST · строки 365–369

```
367 Объявляет — const FVec3& Vertex = SVertices[VertexIndex];
368 Возвращает AABB.Center() + 0.5f * (Vertex * AABB.Extents())
```

<a id="sym-1401727"></a>

## Chaos::TBox::Support

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 372 · function

```
TVector<T,d> Chaos::TBox::Support(const TVector<T,d> & Direction,const T Thickness,int32 & VertexIndex) const
```

Возвращает результат AABB.Support с аргументами Direction, Thickness, VertexIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 372–375

```
374 Возвращает AABB.Support(Direction, Thickness, VertexIndex)
```

<a id="sym-1401728"></a>

## Chaos::TBox::SupportCore

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 378 · function

```
TVector<T,d> Chaos::TBox::SupportCore(const TVector<T,d> & Direction,const FReal InMargin,FReal * OutSupportDelta,int32 & VertexIndex) const
```

Возвращает результат AABB.SupportCore с аргументами Direction, InMargin, OutSupportDelta, VertexIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 378–381

```
380 Возвращает AABB.SupportCore(Direction, InMargin, OutSupportDelta, VertexIndex)
```

<a id="sym-1401729"></a>

## Chaos::TBox::SupportCoreSimd

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 384 · function

```
VectorRegister4Float Chaos::TBox::SupportCoreSimd(const VectorRegister4Float & Direction,const FReal InMargin) const
```

AST · строки 384–391

```
386 Объявляет — FVec3 DirectionVec3;
387 Вызывает VectorStoreFloat3(Direction, &DirectionVec3)
388 Объявляет — int32 VertexIndex = INDEX_NONE;
389 Объявляет — FVec3 SupportVert = AABB.SupportCore(DirectionVec3, InMargin, nullptr, VertexIndex);
390 Возвращает MakeVectorRegisterFloatFromDouble(MakeVectorRegister(SupportVert.X, SupportVert.Y, SupportVert.Z, 0.0))
```

<a id="sym-1401730"></a>

## Chaos::TBox::SupportCoreScaled

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 393 · function

```
TVector<T,d> Chaos::TBox::SupportCoreScaled(const TVector<T,d> & Direction,const FReal InMargin,const TVector<T,d> & Scale,T * OutSupportDelta,int32 & VertexIndex) const
```

Возвращает результат AABB.SupportCoreScaled с аргументами Direction, InMargin, Scale, OutSupportDelta, VertexIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 393–405

```
395 Возвращает AABB.SupportCoreScaled(Direction, InMargin, Scale, OutSupportDelta, VertexIndex)
```

<a id="sym-1401731"></a>

## Chaos::TBox::GetWindingOrder

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 408 · function

```
FReal Chaos::TBox::GetWindingOrder() const
```

AST · строки 408–411

```
410 Возвращает 1.0f
```

<a id="sym-1401732"></a>

## Chaos::TBox::Center

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 413 · function

```
TVector<T,d> Chaos::TBox::Center() const
```

Возвращает результат AABB.Center без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 413–413

```
413 Возвращает AABB.Center()
```

<a id="sym-1401733"></a>

## Chaos::TBox::GetCenter

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 414 · function

```
TVector<T,d> Chaos::TBox::GetCenter() const
```

Возвращает результат AABB.GetCenter без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 414–414

```
414 Возвращает AABB.GetCenter()
```

<a id="sym-1401734"></a>

## Chaos::TBox::GetCenterOfMass

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 415 · function

```
TVector<T,d> Chaos::TBox::GetCenterOfMass() const
```

Возвращает результат AABB.GetCenterOfMass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 415–415

```
415 Возвращает AABB.GetCenterOfMass()
```

<a id="sym-1401735"></a>

## Chaos::TBox::Extents

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 416 · function

```
TVector<T,d> Chaos::TBox::Extents() const
```

Возвращает результат AABB.Extents без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 416–416

```
416 Возвращает AABB.Extents()
```

<a id="sym-1401736"></a>

## Chaos::TBox::LargestAxis

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 418 · function

```
int Chaos::TBox::LargestAxis() const
```

Возвращает результат AABB.LargestAxis без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 418–421

```
420 Возвращает AABB.LargestAxis()
```

<a id="sym-1401737"></a>

## Chaos::TBox::GetArea

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 424 · function

```
T Chaos::TBox::GetArea() const
```

AST · строки 424–424

```
424 Возвращает BoundingBox().GetArea()
```

<a id="sym-1401738"></a>

## Chaos::TBox::GetVolume

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 427 · function

```
T Chaos::TBox::GetVolume() const
```

AST · строки 427–427

```
427 Возвращает BoundingBox().GetVolume()
```

<a id="sym-1401739"></a>

## Chaos::TBox::GetInertiaTensor

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 429 · function

```
PMatrix<T,d,d> Chaos::TBox::GetInertiaTensor(const T Mass) const
```

AST · строки 429–429

```
429 Возвращает GetInertiaTensor(Mass, Extents())
```

<a id="sym-1401740"></a>

## Chaos::TBox::GetInertiaTensor

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 430 · function

```
PMatrix<T,3,3> Chaos::TBox::GetInertiaTensor(const T Mass,const TVector<T,3> & Dim)
```

AST · строки 430–438

```
433 Объявляет — const T M = Mass / 12;
434 Объявляет — const T WW = Dim[0] * Dim[0];
435 Объявляет — const T HH = Dim[1] * Dim[1];
436 Объявляет — const T DD = Dim[2] * Dim[2];
437 Возвращает PMatrix<T, 3, 3>(M * (HH + DD), M * (WW + DD), M * (WW + HH))
```

<a id="sym-1401741"></a>

## Chaos::TBox::GetRotationOfMass

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 441 · function

```
TRotation<T,d> Chaos::TBox::GetRotationOfMass()
```

AST · строки 441–444

```
443 Возвращает TAABB<T, d>::GetRotationOfMass()
```

<a id="sym-1401742"></a>

## Chaos::TBox::ToString

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 446 · function

```
FString Chaos::TBox::ToString() const
```

AST · строки 446–449

```
448 Возвращает FString::Printf(TEXT("Box: Min: [%s], Max: [%s], Margin: %f"), *Min().ToString(), *Max().ToString(), GetMarginf())
```

<a id="sym-1401743"></a>

## Chaos::TBox::SerializeImp

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 451 · function

```
void Chaos::TBox::SerializeImp(FArchive & Ar)
```

AST · строки 451–463

```
453 Вызывает FImplicitObject::SerializeImp(Ar)
454 Вызывает AABB.Serialize(Ar)
456 Вызывает Ar.UsingCustomVersion(FReleaseObjectVersion::GUID)
457 Если (Ar.CustomVer(FReleaseObjectVersion::GUID) >= FReleaseObjectVersion::MarginAddedToConvexAndBox)
459   Объявляет — FRealSingle MarginFloat = (FRealSingle)FImplicitObject::Margin;
460   Операция — Ar << MarginFloat
461   Записывает в FImplicitObject::Margin значение (FRealSingle)MarginFloat
```

<a id="sym-1401744"></a>

## Chaos::TBox::SerializeAsAABB

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 467 · function

```
void Chaos::TBox::SerializeAsAABB(FArchive & Ar,TAABB<T,d> & AABB)
```

AST · строки 467–480

```
469 Вызывает Ar.UsingCustomVersion(FExternalPhysicsCustomObjectVersion::GUID)
470 Если (Ar.CustomVer(FExternalPhysicsCustomObjectVersion::GUID) < FExternalPhysicsCustomObjectVersion::TBoxReplacedWithTAABB)
472   Объявляет — TBox<T, d> Tmp;
473   Операция — Ar << Tmp
474   Записывает в AABB значение Tmp.AABB
476 Иначе
478   Вызывает AABB.Serialize(Ar)
```

<a id="sym-1401745"></a>

## Chaos::TBox::SerializeAsAABBs

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 484 · function

```
void Chaos::TBox::SerializeAsAABBs(FArchive & Ar,TArray<TAABB<OtherType,d>> & AABBs)
```

AST · строки 484–523

```
486 Вызывает Ar.UsingCustomVersion(FExternalPhysicsCustomObjectVersion::GUID)
487 Если (Ar.CustomVer(FExternalPhysicsCustomObjectVersion::GUID) < FExternalPhysicsCustomObjectVersion::TBoxReplacedWithTAABB)
489   Объявляет — TArray<TBox<T, d>> Tmp;
490   Операция — Ar << Tmp
491   Вызывает AABBs.Reset(Tmp.Num())
492   Перебор — for (const TBox<T, d>& Box : Tmp)
494     Вызывает AABBs.Emplace(TAABB<OtherType, d>(Box.AABB))
497 Иначе
497   Если (std::is_same_v<T, OtherType>)
499     Операция — Ar << AABBs
501   Иначе
501     Если (Ar.IsLoading())
504       Объявляет — TArray<TAABB<T, d>> TmpAABBs;
505       Операция — Ar << TmpAABBs
506       Вызывает AABBs.Reset(TmpAABBs.Num())
507       Перебор — for (const TAABB<T, d>& TmpAABB : TmpAABBs)
509         Вызывает AABBs.Emplace(TAABB<OtherType, d>(TmpAABB))
512     Иначе
515       Объявляет — TArray<TAABB<T, d>> TmpAABBs;
516       Вызывает TmpAABBs.Reserve(AABBs.Num())
517       Перебор — for (const TAABB<OtherType, d>& AABB : AABBs)
519         Вызывает TmpAABBs.Emplace(TAABB<T, d>(AABB))
521       Операция — Ar << TmpAABBs
```

<a id="sym-1401746"></a>

## Chaos::TBox::SerializeAsAABBs

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 527 · function

```
void Chaos::TBox::SerializeAsAABBs(FArchive & Ar,TMap<Key,TAABB<T,d>> & AABBs)
```

AST · строки 527–544

```
529 Вызывает Ar.UsingCustomVersion(FExternalPhysicsCustomObjectVersion::GUID)
530 Если (Ar.CustomVer(FExternalPhysicsCustomObjectVersion::GUID) < FExternalPhysicsCustomObjectVersion::TBoxReplacedWithTAABB)
532   Объявляет — TMap<Key,TBox<T, d>> Tmp;
533   Операция — Ar << Tmp
535   Перебор — for (const auto& Itr : Tmp)
537     Вызывает AABBs.Add(Itr.Key, Itr.Value.AABB)
540 Иначе
542   Операция — Ar << AABBs
```

<a id="sym-1401747"></a>

## Chaos::TBox::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 546 · function

```
void Chaos::TBox::Serialize(FChaosArchive & Ar)
```

AST · строки 546–550

```
548 Объявляет — FChaosArchiveScopedMemory ScopedMemory(Ar, GetTypeName());
549 Вызывает SerializeImp(Ar)
```

<a id="sym-1401748"></a>

## Chaos::TBox::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 552 · function

```
void Chaos::TBox::Serialize(FArchive & Ar)
```

Передаёт управление SerializeImp с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 552–552

```
552 Вызывает SerializeImp(Ar)
```

<a id="sym-1401749"></a>

## Chaos::TBox::GetTypeHash

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 554 · function

```
uint32 Chaos::TBox::GetTypeHash() const
```

Возвращает результат AABB.GetTypeHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 554–557

```
556 Возвращает AABB.GetTypeHash()
```

<a id="sym-1401750"></a>

## Chaos::FBoxFloat3::FBoxFloat3

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 573 · function

```
Chaos::FBoxFloat3::FBoxFloat3()
```

AST · строки 573–575

```
574 Инициализирует — : FImplicitObject(EImplicitObject::FiniteConvex, ImplicitObjectType::Box)
575 Пустое тело функции.
```

<a id="sym-1401751"></a>

## Chaos::FBoxFloat3::PhiWithNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 577 · function

```
FReal Chaos::FBoxFloat3::PhiWithNormal(const FVec3 & x,FVec3 & Normal) const
```

AST · строки 577–581

```
579 Вызывает check(false)
580 Возвращает 0.
```

<a id="sym-1401752"></a>

## Chaos::FBoxFloat3::SerializeImp

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 583 · function

```
void Chaos::FBoxFloat3::SerializeImp(FArchive & Ar)
```

AST · строки 583–593

```
585 Вызывает FImplicitObject::SerializeImp(Ar)
586 Операция — Ar << MMin << MMax
588 Вызывает Ar.UsingCustomVersion(FReleaseObjectVersion::GUID)
589 Если (Ar.CustomVer(FReleaseObjectVersion::GUID) >= FReleaseObjectVersion::MarginAddedToConvexAndBox)
591   Операция — Ar << FImplicitObject::Margin
```

<a id="sym-1401753"></a>

## Chaos::FBoxFloat3::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 595 · function

```
void Chaos::FBoxFloat3::Serialize(FChaosArchive & Ar)
```

AST · строки 595–599

```
597 Объявляет — FChaosArchiveScopedMemory ScopedMemory(Ar, GetTypeName());
598 Вызывает SerializeImp(Ar)
```

<a id="sym-1401754"></a>

## Chaos::FBoxFloat3::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 601 · function

```
void Chaos::FBoxFloat3::Serialize(FArchive & Ar)
```

Передаёт управление SerializeImp с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 601–601

```
601 Вызывает SerializeImp(Ar)
```

<a id="sym-1401755"></a>

## Chaos::FBoxFloat3::GetTypeHash

Source/Runtime/Experimental/Chaos/Public/Chaos/Box.h, строка 603 · function

```
uint32 Chaos::FBoxFloat3::GetTypeHash() const
```

AST · строки 603–606

```
605 Возвращает HashCombine(Chaos::GetTypeHash(MMin), Chaos::GetTypeHash(MMax))
```

<a id="sym-1401756"></a>

## Chaos::FCCDModifier::FCCDModifier

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDModification.h, строка 33 · function

```
Chaos::FCCDModifier::FCCDModifier()
```

AST · строки 33–35

```
34 Инициализирует — : Constraint(nullptr)
35 Пустое тело функции.
```

<a id="sym-1401757"></a>

## Chaos::FCCDModifier::IsValid

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDModification.h, строка 37 · function

```
bool Chaos::FCCDModifier::IsValid() const
```

Результат определяет оператор != для левого операнда Constraint и правого операнда nullptr.

AST · строки 37–40

```
39 Возвращает Constraint != nullptr
```

<a id="sym-1401758"></a>

## Chaos::FCCDModifier::IsSweepHit

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDModification.h, строка 47 · prototype

```
bool Chaos::FCCDModifier::IsSweepHit() const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394615)

Комментарий исходника

```
Whether the two particle actually hit each other in the sweep
```

<a id="sym-1401759"></a>

## Chaos::FCCDModifier::GetSweepHitTOI

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDModification.h, строка 50 · prototype

```
FReal Chaos::FCCDModifier::GetSweepHitTOI() const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394616)

Комментарий исходника

```
Get the time of impact. This is as a fraction of total movement and will be in the range [0,1] if a hit was found
```

<a id="sym-1401760"></a>

## Chaos::FCCDModifier::GetWorldSweepHitLocation

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDModification.h, строка 54 · prototype

```
FVec3 Chaos::FCCDModifier::GetWorldSweepHitLocation(const int32 ParticleIndex) const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394617)

Комментарий исходника

```
Get the sweep impact position for the specified body
NOTE: See class comments.
```

<a id="sym-1401761"></a>

## Chaos::FCCDModifier::GetWorldSweepHitNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDModification.h, строка 58 · prototype

```
FVec3 Chaos::FCCDModifier::GetWorldSweepHitNormal() const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394618)

Комментарий исходника

```
Get the sweep impact normal
NOTE: See class comments.
```

<a id="sym-1401762"></a>

## Chaos::FCCDModifier::GetParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDModification.h, строка 60 · prototype

```
const FGeometryParticleHandle * Chaos::FCCDModifier::GetParticle(const int32 ParticleIndex) const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394619)

<a id="sym-1401763"></a>

## Chaos::FCCDModifier::GetOtherParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDModification.h, строка 61 · prototype

```
const FGeometryParticleHandle * Chaos::FCCDModifier::GetOtherParticle(const FGeometryParticleHandle * InParticle) const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394620)

<a id="sym-1401764"></a>

## Chaos::FCCDModifier::Enable

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDModification.h, строка 68 · prototype

```
void Chaos::FCCDModifier::Enable()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394621)

Комментарий исходника

```
Re-enable this contact (if it was previously disabled)
```

<a id="sym-1401765"></a>

## Chaos::FCCDModifier::Disable

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDModification.h, строка 71 · prototype

```
void Chaos::FCCDModifier::Disable()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394622)

Комментарий исходника

```
Disable this contact
```

<a id="sym-1401766"></a>

## Chaos::FCCDModifier::ConvertToProbe

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDModification.h, строка 74 · prototype

```
void Chaos::FCCDModifier::ConvertToProbe()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394623)

Комментарий исходника

```
Convert this contact to a probe
```

<a id="sym-1401767"></a>

## Chaos::FCCDModifier::FCCDModifier

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDModification.h, строка 77 · function

```
Chaos::FCCDModifier::FCCDModifier(FCCDModifierAccessor * InAccessor,FPBDCollisionConstraint * InConstraint)
```

AST · строки 77–82

```
80 Инициализирует — : Accessor(InAccessor) , Constraint(InConstraint)
82 Пустое тело функции.
```

<a id="sym-1401768"></a>

## Chaos::FCCDModifier::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDModification.h, строка 84 · function

```
void Chaos::FCCDModifier::Reset()
```

AST · строки 84–88

```
86 Записывает в Accessor значение nullptr
87 Записывает в Constraint значение nullptr
```

<a id="sym-1401769"></a>

## Chaos::FCCDModifierParticleIterator::operator *

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDModification.h, строка 102 · function

```
FCCDModifier & Chaos::FCCDModifierParticleIterator::operator *()
```

Границы Ctags · строки 102–105

```
104 Возвращает PairModifier
```

<a id="sym-1401770"></a>

## Chaos::FCCDModifierParticleIterator::operator ->

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDModification.h, строка 107 · function

```
FCCDModifier * Chaos::FCCDModifierParticleIterator::operator ->()
```

Применяет унарный оператор & к PairModifier и возвращает результат.

AST · строки 107–110

```
109 Возвращает &PairModifier
```

<a id="sym-1401771"></a>

## Chaos::FCCDModifierParticleIterator::operator ++

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDModification.h, строка 112 · function

```
FCCDModifierParticleIterator & Chaos::FCCDModifierParticleIterator::operator ++()
```

Возвращает результат MoveToNext без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 112–115

```
114 Возвращает MoveToNext()
```

<a id="sym-1401772"></a>

## Chaos::FCCDModifierParticleIterator::operator bool

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDModification.h, строка 117 · function

```
Chaos::FCCDModifierParticleIterator::operator bool() const
```

Возвращает результат PairModifier.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 117–120

```
119 Возвращает PairModifier.IsValid()
```

<a id="sym-1401773"></a>

## Chaos::operator ==

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDModification.h, строка 122 · function

```
bool Chaos::operator ==(const FCCDModifierParticleIterator & L,const FCCDModifierParticleIterator & R)
```

AST · строки 122–125

```
124 Возвращает (L.Range == R.Range) && (L.ConstraintIndex == R.ConstraintIndex)
```

<a id="sym-1401774"></a>

## Chaos::operator !=

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDModification.h, строка 127 · function

```
bool Chaos::operator !=(const FCCDModifierParticleIterator & L,const FCCDModifierParticleIterator & R)
```

AST · строки 127–130

```
129 Возвращает !(L == R)
```

<a id="sym-1401775"></a>

## Chaos::FCCDModifierParticleIterator::FCCDModifierParticleIterator

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDModification.h, строка 133 · function

```
Chaos::FCCDModifierParticleIterator::FCCDModifierParticleIterator(FCCDModifierParticleRange * InRange)
```

AST · строки 133–137

```
134 Инициализирует — : Range(InRange) , ConstraintIndex(INDEX_NONE)
136 Пустое тело функции.
```

<a id="sym-1401776"></a>

## Chaos::FCCDModifierParticleIterator::MoveToBegin

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDModification.h, строка 139 · prototype

```
FCCDModifierParticleIterator & Chaos::FCCDModifierParticleIterator::MoveToBegin()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394624)

<a id="sym-1401777"></a>

## Chaos::FCCDModifierParticleIterator::MoveToEnd

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDModification.h, строка 140 · prototype

```
FCCDModifierParticleIterator & Chaos::FCCDModifierParticleIterator::MoveToEnd()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394625)

<a id="sym-1401778"></a>

## Chaos::FCCDModifierParticleIterator::MoveToNext

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDModification.h, строка 141 · prototype

```
FCCDModifierParticleIterator & Chaos::FCCDModifierParticleIterator::MoveToNext()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394626)

<a id="sym-1401779"></a>

## Chaos::FCCDModifierParticleRange::FCCDModifierParticleRange

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDModification.h, строка 156 · prototype

```
Chaos::FCCDModifierParticleRange::FCCDModifierParticleRange(FCCDModifierAccessor * InAccessor,FGeometryParticleHandle * InParticle)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394627)

<a id="sym-1401780"></a>

## Chaos::FCCDModifierParticleRange::begin

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDModification.h, строка 160 · prototype

```
FCCDModifierParticleIterator Chaos::FCCDModifierParticleRange::begin()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394628)

<a id="sym-1401781"></a>

## Chaos::FCCDModifierParticleRange::end

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDModification.h, строка 161 · prototype

```
FCCDModifierParticleIterator Chaos::FCCDModifierParticleRange::end()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394629)

<a id="sym-1401782"></a>

## Chaos::FCCDModifierParticleRange::GetAccessor

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDModification.h, строка 164 · function

```
FCCDModifierAccessor * Chaos::FCCDModifierParticleRange::GetAccessor() const
```

AST · строки 164–164

```
164 Возвращает Accessor
```

<a id="sym-1401783"></a>

## Chaos::FCCDModifierParticleRange::GetParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDModification.h, строка 165 · function

```
FGeometryParticleHandle * Chaos::FCCDModifierParticleRange::GetParticle() const
```

AST · строки 165–165

```
165 Возвращает Particle
```

<a id="sym-1401784"></a>

## Chaos::FCCDModifierParticleRange::GetNumConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDModification.h, строка 166 · function

```
int32 Chaos::FCCDModifierParticleRange::GetNumConstraints() const
```

Возвращает результат Constraints.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–166

```
166 Возвращает Constraints.Num()
```

<a id="sym-1401785"></a>

## Chaos::FCCDModifierParticleRange::GetConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDModification.h, строка 167 · function

```
FPBDCollisionConstraint * Chaos::FCCDModifierParticleRange::GetConstraint(const int32 Index) const
```

Возвращает результат индексирования Constraints значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Constraints.

AST · строки 167–167

```
167 Возвращает Constraints[Index]
```

<a id="sym-1401786"></a>

## Chaos::FCCDModifierParticleRange::CollectConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDModification.h, строка 168 · prototype

```
void Chaos::FCCDModifierParticleRange::CollectConstraints()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394630)

<a id="sym-1401787"></a>

## Chaos::FCCDModifierAccessor::FCCDModifierAccessor

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDModification.h, строка 183 · prototype

```
Chaos::FCCDModifierAccessor::FCCDModifierAccessor(const FReal InDt)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394632)

<a id="sym-1401788"></a>

## Chaos::FCCDModifierAccessor::GetModifiers

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDModification.h, строка 186 · prototype

```
FCCDModifierParticleRange Chaos::FCCDModifierAccessor::GetModifiers(FGeometryParticleHandle * Particle)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394633)

Комментарий исходника

```
Get an object which allows for range iteration over the CCD modifiers for a particle
```

<a id="sym-1401789"></a>

## Chaos::FCCDModifierAccessor::GetDt

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDModification.h, строка 188 · function

```
FReal Chaos::FCCDModifierAccessor::GetDt() const
```

AST · строки 188–191

```
190 Возвращает Dt
```

<a id="sym-1401790"></a>

## Chaos::FCCDParticle::FCCDParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDUtilities.h, строка 27 · function

```
Chaos::FCCDParticle::FCCDParticle()
```

AST · строки 27–35

```
28 Инициализирует — : Particle(nullptr) , Island(INDEX_NONE) , TOI(1.f) , Done(false)
33 Вызывает OverlappingDynamicParticles.Reserve(8)
34 Вызывает AttachedCCDConstraints.Reserve(8)
```

<a id="sym-1401791"></a>

## Chaos::FCCDParticle::FCCDParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDUtilities.h, строка 37 · function

```
Chaos::FCCDParticle::FCCDParticle(TPBDRigidParticleHandle<FReal,3> * InParticle)
```

AST · строки 37–45

```
38 Инициализирует — : Particle(InParticle) , Island(INDEX_NONE) , TOI(1.f) , Done(false)
43 Вызывает OverlappingDynamicParticles.Reserve(8)
44 Вызывает AttachedCCDConstraints.Reserve(8)
```

<a id="sym-1401792"></a>

## Chaos::FCCDParticle::AddOverlappingDynamicParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDUtilities.h, строка 47 · prototype

```
void Chaos::FCCDParticle::AddOverlappingDynamicParticle(FCCDParticle * const InParticle)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394634)

<a id="sym-1401793"></a>

## Chaos::FCCDParticle::AddConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDUtilities.h, строка 48 · prototype

```
void Chaos::FCCDParticle::AddConstraint(FCCDConstraint * const Constraint)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394635)

<a id="sym-1401794"></a>

## Chaos::FCCDConstraint::FCCDConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDUtilities.h, строка 62 · function

```
Chaos::FCCDConstraint::FCCDConstraint()
```

AST · строки 62–69

```
63 Инициализирует — : SweptConstraint(nullptr) , Particle{ nullptr, nullptr } , Island(INDEX_NONE) , ProcessedCount(0) , FastMovingKinematicIndex(INDEX_NONE) , NetImpulse(0)
69 Пустое тело функции.
```

<a id="sym-1401795"></a>

## Chaos::FCCDConstraint::FCCDConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDUtilities.h, строка 71 · function

```
Chaos::FCCDConstraint::FCCDConstraint(FPBDCollisionConstraint * const InConstraint,FCCDParticle * InParticle[],const FVec3 Displacements[])
```

AST · строки 71–78

```
72 Инициализирует — : SweptConstraint(InConstraint) , Particle{ InParticle[0], InParticle[1] } , Island(INDEX_NONE) , ProcessedCount(0) , FastMovingKinematicIndex(GetFastMovingKinematicIndex(InConstraint, Displacements)) , NetImpulse(0)
78 Пустое тело функции.
```

<a id="sym-1401796"></a>

## Chaos::FCCDConstraint::GetFastMovingKinematicIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDUtilities.h, строка 80 · prototype

```
int32 Chaos::FCCDConstraint::GetFastMovingKinematicIndex(const FPBDCollisionConstraint * Constraint,const FVec3 Displacements[]) const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394636)

<a id="sym-1401797"></a>

## Chaos::FCCDManager::FCCDManager

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDUtilities.h, строка 86 · function

```
Chaos::FCCDManager::FCCDManager()
```

AST · строки 86–86

```
86 Пустое тело функции.
```

<a id="sym-1401798"></a>

## Chaos::FCCDManager::ApplyCCD

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDUtilities.h, строка 90 · prototype

```
void Chaos::FCCDManager::ApplyCCD(const FReal Dt,TArrayView<FPBDCollisionConstraint * const> SweptConstraints,const int32 NumDynamicParticles)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394637)

Комментарий исходника

```
Apply the CCD solver to the set of constraints. Currently this just moves the particles so that they overlap by
an amount that can be resolved by the standard collision solver.
```

<a id="sym-1401799"></a>

## Chaos::FCCDManager::ProjectCCD

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDUtilities.h, строка 94 · prototype

```
void Chaos::FCCDManager::ProjectCCD(const FReal Dt,TArrayView<FPBDCollisionConstraint * const> SweptConstraints)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394657)

Комментарий исходника

```
Fix up any remaining penetration following the main constraint solver phase. E.g., this prevents heavy objects
pushing light CCD objects through the world.
```

<a id="sym-1401800"></a>

## Chaos::FCCDManager::ApplyConstraintsPhaseCCD

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDUtilities.h, строка 97 · function

```
void Chaos::FCCDManager::ApplyConstraintsPhaseCCD(const FReal Dt,Private::FCollisionConstraintAllocator * CollisionAllocator,const int32 NumDynamicParticles=TNumericLimits<int32>::Max ())
```

AST · строки 97–97

```
97 Пустое тело функции.
```

<a id="sym-1401801"></a>

## Chaos::FCCDManager::ApplyCorrections

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDUtilities.h, строка 100 · function

```
void Chaos::FCCDManager::ApplyCorrections(const FReal Dt)
```

AST · строки 100–100

```
100 Пустое тело функции.
```

<a id="sym-1401802"></a>

## Chaos::FCCDManager::ApplySweptConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDUtilities.h, строка 103 · prototype

```
void Chaos::FCCDManager::ApplySweptConstraints(const FReal Dt,TArrayView<FPBDCollisionConstraint * const> SweptConstraints,const int32 NumDynamicParticles=TNumericLimits<int32>::Max ())
```

[Разбор связанной реализации](symbols-1395.md#sym-1394638)

<a id="sym-1401803"></a>

## Chaos::FCCDManager::UpdateParticleSweptConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDUtilities.h, строка 104 · prototype

```
bool Chaos::FCCDManager::UpdateParticleSweptConstraints(FCCDParticle * CCDParticle,const FReal IslandTOI,const FReal Dt)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394647)

<a id="sym-1401804"></a>

## Chaos::FCCDManager::UpdateSweptConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDUtilities.h, строка 106 · prototype

```
void Chaos::FCCDManager::UpdateSweptConstraints(const FReal Dt)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394655)

Комментарий исходника

```
This is called after ApplySweptConstraints. This function updates manifold data which will be used in normal solve.
```

<a id="sym-1401805"></a>

## Chaos::FCCDManager::OverwriteXUsingV

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDUtilities.h, строка 107 · prototype

```
void Chaos::FCCDManager::OverwriteXUsingV(const FReal Dt)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394660)

<a id="sym-1401806"></a>

## Chaos::FCCDManager::Init

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDUtilities.h, строка 108 · prototype

```
bool Chaos::FCCDManager::Init(const FReal Dt,TArrayView<FPBDCollisionConstraint * const> SweptConstraints,const int32 NumDynamicParticles=TNumericLimits<int32>::Max ())
```

[Разбор связанной реализации](symbols-1395.md#sym-1394640)

<a id="sym-1401807"></a>

## Chaos::FCCDManager::AssignParticleIslandsAndGroupParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDUtilities.h, строка 109 · prototype

```
void Chaos::FCCDManager::AssignParticleIslandsAndGroupParticles()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394641)

<a id="sym-1401808"></a>

## Chaos::FCCDManager::AssignConstraintIslandsAndRecordConstraintNum

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDUtilities.h, строка 110 · prototype

```
void Chaos::FCCDManager::AssignConstraintIslandsAndRecordConstraintNum()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394642)

<a id="sym-1401809"></a>

## Chaos::FCCDManager::GroupConstraintsWithIslands

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDUtilities.h, строка 111 · prototype

```
void Chaos::FCCDManager::GroupConstraintsWithIslands()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394643)

<a id="sym-1401810"></a>

## Chaos::FCCDManager::ApplyIslandSweptConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDUtilities.h, строка 112 · prototype

```
void Chaos::FCCDManager::ApplyIslandSweptConstraints(const int32 Island,const FReal Dt)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394646)

<a id="sym-1401811"></a>

## Chaos::FCCDManager::ApplyIslandSweptConstraints2

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDUtilities.h, строка 113 · prototype

```
void Chaos::FCCDManager::ApplyIslandSweptConstraints2(const int32 Island,const FReal Dt)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394645)

<a id="sym-1401812"></a>

## Chaos::FCCDManager::ResetIslandParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDUtilities.h, строка 114 · prototype

```
void Chaos::FCCDManager::ResetIslandParticles(const int32 Island)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394648)

<a id="sym-1401813"></a>

## Chaos::FCCDManager::ResetIslandConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDUtilities.h, строка 115 · prototype

```
void Chaos::FCCDManager::ResetIslandConstraints(const int32 Island)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394649)

<a id="sym-1401814"></a>

## Chaos::FCCDManager::AdvanceParticleXToTOI

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDUtilities.h, строка 116 · prototype

```
void Chaos::FCCDManager::AdvanceParticleXToTOI(FCCDParticle * CCDParticle,const FReal TOI,const FReal Dt) const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394650)

<a id="sym-1401815"></a>

## Chaos::FCCDManager::UpdateParticleP

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDUtilities.h, строка 117 · prototype

```
void Chaos::FCCDManager::UpdateParticleP(FCCDParticle * CCDParticle,const FReal Dt) const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394651)

<a id="sym-1401816"></a>

## Chaos::FCCDManager::ClipParticleP

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDUtilities.h, строка 118 · prototype

```
void Chaos::FCCDManager::ClipParticleP(FCCDParticle * CCDParticle) const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394652)

<a id="sym-1401817"></a>

## Chaos::FCCDManager::ClipParticleP

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDUtilities.h, строка 119 · prototype

```
void Chaos::FCCDManager::ClipParticleP(FCCDParticle * CCDParticle,const FVec3 Offset) const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394653)

<a id="sym-1401818"></a>

## Chaos::FCCDManager::ApplyImpulse

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDUtilities.h, строка 120 · prototype

```
void Chaos::FCCDManager::ApplyImpulse(FCCDConstraint * CCDConstraint)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394654)

<a id="sym-1401819"></a>

## Chaos::FCCDHelpers::GetParticleTransformAtTOI

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDUtilities.h, строка 136 · prototype

```
FRigidTransform3 Chaos::FCCDHelpers::GetParticleTransformAtTOI(const FGeometryParticleHandle * Particle,const FReal TOI,const FReal Dt)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394661)

<a id="sym-1401820"></a>

## Chaos::FCCDHelpers::DeltaExceedsThreshold

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDUtilities.h, строка 140 · prototype

```
bool Chaos::FCCDHelpers::DeltaExceedsThreshold(const FVec3 & AxisThreshold,const FVec3 & DeltaX,const FQuat & R)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394662)

Комментарий исходника

```
Return true if DeltaX indicates a movement beyond a set of threshold
distances for each local axis.
```

<a id="sym-1401821"></a>

## Chaos::FCCDHelpers::DeltaExceedsThreshold

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDUtilities.h, строка 141 · prototype

```
bool Chaos::FCCDHelpers::DeltaExceedsThreshold(const FVec3 & AxisThreshold,const FVec3 & DeltaX,const FQuat & R,FVec3 & OutAbsLocalDelta,FVec3 & AxisThresholdScaled,FVec3 & AxisThresholdDiff)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394663)

<a id="sym-1401822"></a>

## Chaos::FCCDHelpers::DeltaExceedsThreshold

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDUtilities.h, строка 146 · prototype

```
bool Chaos::FCCDHelpers::DeltaExceedsThreshold(const FVec3 & AxisThreshold0,const FVec3 & DeltaX0,const FQuat & R0,const FVec3 & AxisThreshold1,const FVec3 & DeltaX1,const FQuat & R1)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394664)

Комментарий исходника

```
Return true if a pair of DeltaXs potentially indicate closing
motion between two bodies which would cause the crossing of a combined
threshold on any local axis.
```

<a id="sym-1401823"></a>

## Chaos::FCCDHelpers::DeltaExceedsThreshold

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDUtilities.h, строка 153 · prototype

```
bool Chaos::FCCDHelpers::DeltaExceedsThreshold(const FGeometryParticleHandle & Particle0,const FGeometryParticleHandle & Particle1)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394665)

Комментарий исходника

```
Variant of the two-particle of DeltaExceedsThreshold which chooses
DeltaX: For rigid particles, use X-P. For non-rigids, use Vec3::ZeroVector.
R: For rigid particles, use Q. For non-rigids, use R.
```

<a id="sym-1401824"></a>

## Chaos::FCCDHelpers::DeltaExceedsThreshold

Source/Runtime/Experimental/Chaos/Public/Chaos/CCDUtilities.h, строка 158 · prototype

```
bool Chaos::FCCDHelpers::DeltaExceedsThreshold(const FGeometryParticleHandle & Particle0,const FGeometryParticleHandle & Particle1,const FReal Dt)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394666)

Комментарий исходника

```
Variant of the two-particle of DeltaExceedsThreshold which chooses
DeltaX: For rigid particles, use V*Dt. For non-rigids, use Vec3::ZeroVector.
R: For rigid particles, use Q. For non-rigids, use R.
```

<a id="sym-1401825"></a>

## Chaos::FCapsule::FCapsule

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 28 · function

```
Chaos::FCapsule::FCapsule()
```

AST · строки 28–30

```
29 Инициализирует — : FImplicitObject(EImplicitObject::FiniteConvex, ImplicitObjectType::Capsule)
30 Пустое тело функции.
```

<a id="sym-1401826"></a>

## Chaos::FCapsule::FCapsule

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 31 · function

```
Chaos::FCapsule::FCapsule(const FVec3 & x1,const FVec3 & x2,const FReal Radius)
```

AST · строки 31–36

```
32 Инициализирует — : FImplicitObject(EImplicitObject::FiniteConvex, ImplicitObjectType::Capsule) , MSegment(x1, x2)
35 Вызывает SetRadius(static_cast<FRealSingle>(Radius))
```

<a id="sym-1401827"></a>

## Chaos::FCapsule::FCapsule

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 38 · function

```
Chaos::FCapsule::FCapsule(const FCapsule & Other)
```

AST · строки 38–43

```
39 Инициализирует — : FImplicitObject(EImplicitObject::FiniteConvex, ImplicitObjectType::Capsule) , MSegment(Other.MSegment)
42 Вызывает SetRadius(Other.GetRadiusf())
```

<a id="sym-1401828"></a>

## Chaos::FCapsule::FCapsule

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 45 · function

```
Chaos::FCapsule::FCapsule(FCapsule && Other)
```

AST · строки 45–50

```
46 Инициализирует — : FImplicitObject(EImplicitObject::FiniteConvex, ImplicitObjectType::Capsule) , MSegment(MoveTemp(Other.MSegment))
49 Вызывает SetRadius(Other.GetRadiusf())
```

<a id="sym-1401829"></a>

## Chaos::FCapsule::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 52 · function

```
FCapsule & Chaos::FCapsule::operator =(FCapsule && InSteal)
```

Границы Ctags · строки 52–63

```
54 Записывает в this->Type значение InSteal.Type
55 Записывает в this->bIsConvex значение InSteal.bIsConvex
56 Записывает в this->bDoCollide значение InSteal.bDoCollide
57 Записывает в this->bHasBoundingBox значение InSteal.bHasBoundingBox
59 Записывает в MSegment значение MoveTemp(InSteal.MSegment)
60 Вызывает SetRadius(InSteal.GetRadiusf())
62 Возвращает *this
```

<a id="sym-1401830"></a>

## Chaos::FCapsule::~FCapsule

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 65 · prototype

```
Chaos::FCapsule::~FCapsule()
```

Явное объявление · строки 65–65

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1401831"></a>

## Chaos::FCapsule::StaticType

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 67 · function

```
EImplicitObjectType Chaos::FCapsule::StaticType()
```

AST · строки 67–67

```
67 Возвращает ImplicitObjectType::Capsule
```

<a id="sym-1401832"></a>

## Chaos::FCapsule::NewFromOriginAndAxis

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 69 · function

```
FCapsule Chaos::FCapsule::NewFromOriginAndAxis(const FVec3 & Origin,const FVec3 & Axis,const FReal Height,const FReal Radius)
```

AST · строки 69–74

```
71 Объявляет — auto X1 = Origin + Axis * Radius;
72 Объявляет — auto X2 = Origin + Axis * (Radius + Height);
73 Возвращает FCapsule(X1, X2, Radius)
```

<a id="sym-1401833"></a>

## Chaos::FCapsule::GetRadius

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 77 · function

```
FReal Chaos::FCapsule::GetRadius() const
```

AST · строки 77–80

```
79 Возвращает static_cast<FReal>(Margin)
```

<a id="sym-1401834"></a>

## Chaos::FCapsule::GetRadiusf

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 82 · function

```
FRealSingle Chaos::FCapsule::GetRadiusf() const
```

AST · строки 82–85

```
84 Возвращает Margin
```

<a id="sym-1401835"></a>

## Chaos::FCapsule::ComputeLocalSamplePoints

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 92 · prototype

```
TArray<FVec3> Chaos::FCapsule::ComputeLocalSamplePoints(const int32 NumPoints) const
```

[Разбор связанной реализации](symbols-1402.md#sym-1401898)

Комментарий исходника

```
Returns sample points centered about the origin.

\p NumPoints specifies how many points to generate.
```

<a id="sym-1401836"></a>

## Chaos::FCapsule::ComputeLocalSamplePoints

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 100 · function

```
TArray<FVec3> Chaos::FCapsule::ComputeLocalSamplePoints(const FReal PointsPerUnitArea,const int32 MinPoints=0,const int32 MaxPoints=1000) const
```

AST · строки 100–101

```
101 Возвращает ComputeLocalSamplePoints(FMath::Clamp(static_cast<int32>(ceil(PointsPerUnitArea * GetArea())), MinPoints, MaxPoints))
```

<a id="sym-1401837"></a>

## Chaos::FCapsule::ComputeSamplePoints

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 106 · prototype

```
TArray<FVec3> Chaos::FCapsule::ComputeSamplePoints(const int32 NumPoints) const
```

[Разбор связанной реализации](symbols-1402.md#sym-1401899)

Комментарий исходника

```
Returns sample points at the current location of the cylinder.
```

<a id="sym-1401838"></a>

## Chaos::FCapsule::ComputeSamplePoints

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 114 · function

```
TArray<FVec3> Chaos::FCapsule::ComputeSamplePoints(const FReal PointsPerUnitArea,const int32 MinPoints=0,const int32 MaxPoints=1000) const
```

AST · строки 114–115

```
115 Возвращает ComputeSamplePoints(FMath::Clamp(static_cast<int32>(ceil(PointsPerUnitArea * GetArea())), MinPoints, MaxPoints))
```

<a id="sym-1401839"></a>

## Chaos::FCapsule::PhiWithNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 117 · function

```
FReal Chaos::FCapsule::PhiWithNormal(const FVec3 & x,FVec3 & Normal) const
```

AST · строки 117–124

```
119 Объявляет — FVec3 xf = x;
120 Объявляет — FRealSingle Dot = FMath::Clamp(FVec3f::DotProduct(xf - GetX1f(), GetAxisf()), 0.0f, GetHeightf());
121 Объявляет — FVec3f ProjectedPoint = Dot * GetAxisf() + GetX1f();
122 Записывает в Normal значение xf - ProjectedPoint
123 Возвращает Normal.SafeNormalize() - GetRadiusf()
```

<a id="sym-1401840"></a>

## Chaos::FCapsule::BoundingBox

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 126 · function

```
const FAABB3 Chaos::FCapsule::BoundingBox() const
```

AST · строки 126–131

```
128 Объявляет — FAABB3 Box = FAABB3(MSegment.BoundingBox());
129 Вызывает Box.Thicken(GetRadiusf())
130 Возвращает Box
```

<a id="sym-1401841"></a>

## Chaos::FCapsule::CalculateTransformedBounds

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 133 · function

```
FAABB3 Chaos::FCapsule::CalculateTransformedBounds(const FRigidTransform3 & Transform) const
```

AST · строки 133–142

```
135 Объявляет — const FVec3 X1 = Transform.TransformPositionNoScale(FVec3(MSegment.GetX1()));
136 Объявляет — const FVec3 X2 = Transform.TransformPositionNoScale(FVec3(MSegment.GetX2()));
137 Объявляет — const FVec3 MinSegment = X1.ComponentwiseMin(X2);
138 Объявляет — const FVec3 MaxSegment = X1.ComponentwiseMax(X2);
140 Объявляет — const FVec3 RadiusV = FVec3(GetRadiusf());
141 Возвращает FAABB3(MinSegment - RadiusV, MaxSegment + RadiusV)
```

<a id="sym-1401842"></a>

## Chaos::FCapsule::RaycastFast

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 144 · function

```
bool Chaos::FCapsule::RaycastFast(FReal MRadius,FReal MHeight,const FVec3 & MVector,const FVec3 & X1,const FVec3 & X2,const FVec3 & StartPoint,const FVec3 & Dir,const FReal Length,const FReal Thickness,FReal & OutTime,FVec3 & OutPosition,FVec3 & OutNormal,int32 & OutFaceIndex)
```

AST · строки 144–148

```
146 Записывает в OutFaceIndex значение INDEX_NONE
147 Возвращает Raycasts::RayCapsule(StartPoint, Dir, Length, Thickness, MRadius, MHeight, MVector, X1, X2, OutTime, OutPosition, OutNormal)
```

<a id="sym-1401843"></a>

## Chaos::FCapsule::Raycast

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 150 · function

```
bool Chaos::FCapsule::Raycast(const FVec3 & StartPoint,const FVec3 & Dir,const FReal Length,const FReal Thickness,FReal & OutTime,FVec3 & OutPosition,FVec3 & OutNormal,int32 & OutFaceIndex) const
```

AST · строки 150–153

```
152 Возвращает RaycastFast(GetRadiusf(), GetHeightf(), GetAxis(), GetX1f(), GetX2f(), StartPoint, Dir, Length, Thickness, OutTime, OutPosition, OutNormal, OutFaceIndex)
```

<a id="sym-1401844"></a>

## Chaos::FCapsule::Support

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 155 · function

```
FVec3 Chaos::FCapsule::Support(const FVec3 & Direction,const FReal Thickness,int32 & VertexIndex) const
```

AST · строки 155–158

```
157 Возвращает MSegment.Support(FVec3f(Direction), GetRadiusf() + FRealSingle(Thickness), VertexIndex)
```

<a id="sym-1401845"></a>

## Chaos::FCapsule::Supportf

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 160 · function

```
FVec3f Chaos::FCapsule::Supportf(const FVec3f & Direction,const FRealSingle Thickness,int32 & VertexIndex) const
```

AST · строки 160–163

```
162 Возвращает MSegment.Support(Direction, GetRadiusf() + Thickness, VertexIndex)
```

<a id="sym-1401846"></a>

## Chaos::FCapsule::SupportCore

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 165 · function

```
FVec3 Chaos::FCapsule::SupportCore(const FVec3 & Direction,const FReal InMargin,FReal * OutSupportDelta,int32 & VertexIndex) const
```

AST · строки 165–169

```
168 Возвращает MSegment.SupportCore(FVec3f(Direction), VertexIndex)
```

<a id="sym-1401847"></a>

## Chaos::FCapsule::SupportCore

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 171 · function

```
FVec3f Chaos::FCapsule::SupportCore(const FVec3f & Direction,const FRealSingle InMargin,FRealSingle * OutSupportDelta,int32 & VertexIndex) const
```

Возвращает результат MSegment.SupportCore с аргументами Direction, VertexIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–175

```
174 Возвращает MSegment.SupportCore(Direction, VertexIndex)
```

<a id="sym-1401848"></a>

## Chaos::FCapsule::SupportCoreSimd

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 177 · function

```
VectorRegister4Float Chaos::FCapsule::SupportCoreSimd(const VectorRegister4Float & Direction,const FReal InMargin) const
```

AST · строки 177–185

```
180 Объявляет — FVec3 DirectionVec3;
181 Вызывает VectorStoreFloat3(Direction, &DirectionVec3)
182 Объявляет — int32 VertexIndex = INDEX_NONE;
183 Объявляет — FVec3 SupportVert = MSegment.SupportCore(DirectionVec3, VertexIndex);
184 Возвращает MakeVectorRegisterFloatFromDouble(MakeVectorRegister(SupportVert.X, SupportVert.Y, SupportVert.Z, 0.0))
```

<a id="sym-1401849"></a>

## Chaos::FCapsule::SupportCoreScaled

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 188 · function

```
FVec3 Chaos::FCapsule::SupportCoreScaled(const FVec3 & Direction,const FReal InMargin,const FVec3 & Scale,FReal * OutSupportDelta,int32 & VertexIndex) const
```

AST · строки 188–199

```
192 Объявляет — FRealSingle SupportDeltaSingle;
193 Объявляет — const FVec3 Result = SupportCore(Scale * Direction, GetMarginf(), &SupportDeltaSingle, VertexIndex) * Scale;
194 Если (OutSupportDelta)
196   Записывает в *OutSupportDelta значение SupportDeltaSingle
198 Возвращает Result
```

<a id="sym-1401850"></a>

## Chaos::FCapsule::SerializeImp

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 201 · function

```
void Chaos::FCapsule::SerializeImp(FArchive & Ar)
```

AST · строки 201–217

```
203 Вызывает Ar.UsingCustomVersion(FExternalPhysicsCustomObjectVersion::GUID)
204 Вызывает FImplicitObject::SerializeImp(Ar)
205 Вызывает MSegment.Serialize(Ar)
208 Объявляет — FRealSingle ArRadius = GetRadiusf();
209 Операция — Ar << ArRadius
210 Вызывает SetRadius(ArRadius)
212 Если (Ar.CustomVer(FExternalPhysicsCustomObjectVersion::GUID) < FExternalPhysicsCustomObjectVersion::CapsulesNoUnionOrAABBs)
214   Объявляет — FAABB3 DummyBox;
215   Вызывает TBox<FReal,3>::SerializeAsAABB(Ar,DummyBox)
```

<a id="sym-1401851"></a>

## Chaos::FCapsule::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 219 · function

```
void Chaos::FCapsule::Serialize(FChaosArchive & Ar)
```

AST · строки 219–230

```
221 Вызывает Ar.UsingCustomVersion(FExternalPhysicsCustomObjectVersion::GUID)
222 Объявляет — FChaosArchiveScopedMemory ScopedMemory(Ar, GetTypeName());
223 Вызывает SerializeImp(Ar)
225 Если (Ar.CustomVer(FExternalPhysicsCustomObjectVersion::GUID) < FExternalPhysicsCustomObjectVersion::CapsulesNoUnionOrAABBs)
227   Объявляет — TUniquePtr<FImplicitObjectUnion> TmpUnion;
228   Операция — Ar << TmpUnion
```

<a id="sym-1401852"></a>

## Chaos::FCapsule::ToString

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 232 · function

```
FString Chaos::FCapsule::ToString() const
```

AST · строки 232–235

```
234 Возвращает FString::Printf(TEXT("Capsule: Height: %f Radius: %f"), GetHeightf(), GetRadiusf())
```

<a id="sym-1401853"></a>

## Chaos::FCapsule::CopyGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 237 · function

```
Chaos::FImplicitObjectPtr Chaos::FCapsule::CopyGeometry() const
```

AST · строки 237–240

```
239 Возвращает Chaos::FImplicitObjectPtr(new FCapsule(*this))
```

<a id="sym-1401854"></a>

## Chaos::FCapsule::CopyGeometryWithScale

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 242 · function

```
Chaos::FImplicitObjectPtr Chaos::FCapsule::CopyGeometryWithScale(const FVec3 & Scale) const
```

AST · строки 242–245

```
244 Возвращает Chaos::FImplicitObjectPtr(new FCapsule(GetX1f() * Scale, GetX2f() * Scale, GetRadiusf() * Scale.Min()))
```

<a id="sym-1401855"></a>

## Chaos::FCapsule::GetHeight

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 248 · function

```
FReal Chaos::FCapsule::GetHeight() const
```

AST · строки 248–248

```
248 Возвращает FReal(MSegment.GetLength())
```

<a id="sym-1401856"></a>

## Chaos::FCapsule::GetHeightf

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 249 · function

```
FRealSingle Chaos::FCapsule::GetHeightf() const
```

Возвращает результат MSegment.GetLength без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–249

```
249 Возвращает MSegment.GetLength()
```

<a id="sym-1401857"></a>

## Chaos::FCapsule::GetOrigin

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 252 · function

```
const FVec3 Chaos::FCapsule::GetOrigin() const
```

AST · строки 252–252

```
252 Возвращает GetX1f() + GetAxisf() * -GetRadiusf()
```

<a id="sym-1401858"></a>

## Chaos::FCapsule::GetOriginf

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 253 · function

```
const FVec3f Chaos::FCapsule::GetOriginf() const
```

AST · строки 253–253

```
253 Возвращает GetX1f() + GetAxisf() * -GetRadiusf()
```

<a id="sym-1401859"></a>

## Chaos::FCapsule::GetInsertion

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 255 · function

```
const FVec3f Chaos::FCapsule::GetInsertion() const
```

AST · строки 255–255

```
255 Возвращает GetX1f() + GetAxisf() * (GetHeightf() + GetRadiusf())
```

<a id="sym-1401860"></a>

## Chaos::FCapsule::GetCenter

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 257 · function

```
FVec3 Chaos::FCapsule::GetCenter() const
```

Возвращает результат MSegment.GetCenter без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 257–257

```
257 Возвращает MSegment.GetCenter()
```

<a id="sym-1401861"></a>

## Chaos::FCapsule::GetCenterf

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 258 · function

```
FVec3f Chaos::FCapsule::GetCenterf() const
```

Возвращает результат MSegment.GetCenter без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–258

```
258 Возвращает MSegment.GetCenter()
```

<a id="sym-1401862"></a>

## Chaos::FCapsule::GetCenterOfMass

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 260 · function

```
FVec3 Chaos::FCapsule::GetCenterOfMass() const
```

Возвращает результат GetCenterf без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–260

```
260 Возвращает GetCenterf()
```

<a id="sym-1401863"></a>

## Chaos::FCapsule::GetCenterOfMassf

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 261 · function

```
FVec3f Chaos::FCapsule::GetCenterOfMassf() const
```

Возвращает результат GetCenterf без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–261

```
261 Возвращает GetCenterf()
```

<a id="sym-1401864"></a>

## Chaos::FCapsule::GetAxis

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 262 · function

```
const FVec3 Chaos::FCapsule::GetAxis() const
```

Возвращает результат MSegment.GetAxis без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 262–262

```
262 Возвращает MSegment.GetAxis()
```

<a id="sym-1401865"></a>

## Chaos::FCapsule::GetX1

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 264 · function

```
const FVec3 Chaos::FCapsule::GetX1() const
```

Возвращает результат MSegment.GetX1 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 264–264

```
264 Возвращает MSegment.GetX1()
```

<a id="sym-1401866"></a>

## Chaos::FCapsule::GetX2

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 266 · function

```
FVec3 Chaos::FCapsule::GetX2() const
```

Возвращает результат MSegment.GetX2 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 266–266

```
266 Возвращает MSegment.GetX2()
```

<a id="sym-1401867"></a>

## Chaos::FCapsule::GetAxisf

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 267 · function

```
const FVec3f Chaos::FCapsule::GetAxisf() const
```

Возвращает результат MSegment.GetAxis без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 267–267

```
267 Возвращает MSegment.GetAxis()
```

<a id="sym-1401868"></a>

## Chaos::FCapsule::GetX1f

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 268 · function

```
const FVec3f Chaos::FCapsule::GetX1f() const
```

Возвращает результат MSegment.GetX1 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 268–268

```
268 Возвращает MSegment.GetX1()
```

<a id="sym-1401869"></a>

## Chaos::FCapsule::GetX2f

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 269 · function

```
FVec3f Chaos::FCapsule::GetX2f() const
```

Возвращает результат MSegment.GetX2 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 269–269

```
269 Возвращает MSegment.GetX2()
```

<a id="sym-1401870"></a>

## Chaos::FCapsule::GetSegment

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 270 · function

```
TSegment<FReal> Chaos::FCapsule::GetSegment() const
```

AST · строки 270–270

```
270 Возвращает TSegment<FReal>(GetX1f(), GetX2f())
```

<a id="sym-1401871"></a>

## Chaos::FCapsule::GetArea

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 272 · function

```
FReal Chaos::FCapsule::GetArea() const
```

AST · строки 272–272

```
272 Возвращает GetArea(GetHeightf(), GetRadiusf())
```

<a id="sym-1401872"></a>

## Chaos::FCapsule::GetArea

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 273 · function

```
FReal Chaos::FCapsule::GetArea(const FReal Height,const FReal Radius)
```

AST · строки 273–277

```
275 Объявляет — static const FReal PI2 = 2.f * UE_PI;
276 Возвращает PI2 * Radius * (Height + 2.f * Radius)
```

<a id="sym-1401873"></a>

## Chaos::FCapsule::GetVolume

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 279 · function

```
FReal Chaos::FCapsule::GetVolume() const
```

AST · строки 279–279

```
279 Возвращает GetVolume(GetHeightf(), GetRadiusf())
```

<a id="sym-1401874"></a>

## Chaos::FCapsule::GetVolume

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 280 · function

```
FReal Chaos::FCapsule::GetVolume(const FReal Height,const FReal Radius)
```

AST · строки 280–280

```
280 Объявляет — static const FReal FourThirds = 4.0f / 3.0f;
280 Возвращает UE_PI * Radius * Radius * (Height + FourThirds * Radius)
```

<a id="sym-1401875"></a>

## Chaos::FCapsule::GetInertiaTensor

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 282 · function

```
FMatrix33 Chaos::FCapsule::GetInertiaTensor(const FReal Mass) const
```

AST · строки 282–282

```
282 Возвращает GetInertiaTensor(Mass, GetHeightf(), GetRadiusf())
```

<a id="sym-1401876"></a>

## Chaos::FCapsule::GetInertiaTensor

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 283 · function

```
FMatrix33 Chaos::FCapsule::GetInertiaTensor(const FReal Mass,const FReal Height,const FReal Radius)
```

AST · строки 283–297

```
286 Объявляет — const FReal R = FMath::Clamp(Radius, (FReal)0., TNumericLimits<FReal>::Max());
287 Объявляет — const FReal H = FMath::Clamp(Height, (FReal)0., TNumericLimits<FReal>::Max());
288 Объявляет — const FReal RR = R * R;
289 Объявляет — const FReal HH = H * H;
292 Объявляет — const FReal Diag12 = static_cast<FReal>(Mass * (5.*HH*H + 20.*HH*R + 45.*H*RR + 32.*RR*R) / (60.*H + 80.*R));
294 Объявляет — const FReal Diag3 = static_cast<FReal>(Mass * (RR * (15.*H + 16.*R)) / (30.*H + 40.*R));
296 Возвращает FMatrix33(Diag12, Diag12, Diag3)
```

<a id="sym-1401877"></a>

## Chaos::FCapsule::GetRotationOfMass

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 299 · function

```
FRotation3 Chaos::FCapsule::GetRotationOfMass() const
```

AST · строки 299–299

```
299 Возвращает GetRotationOfMass(GetAxis())
```

<a id="sym-1401878"></a>

## Chaos::FCapsule::GetRotationOfMass

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 300 · function

```
FRotation3 Chaos::FCapsule::GetRotationOfMass(const FVec3 & Axis)
```

AST · строки 300–305

```
304 Возвращает FRotation3::FromRotatedVector(FVec3(0, 0, 1), Axis)
```

<a id="sym-1401879"></a>

## Chaos::FCapsule::GetTypeHash

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 307 · function

```
uint32 Chaos::FCapsule::GetTypeHash() const
```

AST · строки 307–310

```
309 Возвращает HashCombine(UE::Math::GetTypeHash(GetX1f()), UE::Math::GetTypeHash(GetAxis()))
```

<a id="sym-1401880"></a>

## Chaos::FCapsule::GetClosestEdgePosition

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 312 · function

```
FVec3 Chaos::FCapsule::GetClosestEdgePosition(int32 PlaneIndexHint,const FVec3 & Position) const
```

AST · строки 312–318

```
314 Объявляет — FVec3 P0 = GetX1f();
315 Объявляет — FVec3 P1 = GetX2f();
316 Объявляет — const FVec3 EdgePosition = FMath::ClosestPointOnLine(P0, P1, Position);
317 Возвращает EdgePosition
```

<a id="sym-1401881"></a>

## Chaos::FCapsule::NumPlaneVertices

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 324 · function

```
int32 Chaos::FCapsule::NumPlaneVertices(int32 PlaneIndex) const
```

AST · строки 324–327

```
326 Возвращает 2
```

<a id="sym-1401882"></a>

## Chaos::FCapsule::GetWindingOrder

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 332 · function

```
FReal Chaos::FCapsule::GetWindingOrder() const
```

AST · строки 332–336

```
334 Вызывает ensure(false)
335 Возвращает 1.0f
```

<a id="sym-1401883"></a>

## Chaos::FCapsule::GetVertex

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 340 · function

```
const FVec3 Chaos::FCapsule::GetVertex(int32 VertexIndex) const
```

AST · строки 340–353

```
342 Объявляет — FVec3 Result(0);
344 Выбор ветви — switch (VertexIndex)
346   Ветка 0
347     Записывает в Result значение GetX1f()
347     Выходит из ближайшего цикла или switch — break;
348   Ветка 1
349     Записывает в Result значение GetX2f()
349     Выходит из ближайшего цикла или switch — break;
352 Возвращает Result
```

<a id="sym-1401884"></a>

## Chaos::FCapsule::GetMostOpposingPlane

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 357 · function

```
int32 Chaos::FCapsule::GetMostOpposingPlane(const FVec3 & Normal) const
```

AST · строки 357–360

```
359 Возвращает 0
```

<a id="sym-1401885"></a>

## Chaos::FCapsule::GetMostOpposingPlaneScaled

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 362 · function

```
int32 Chaos::FCapsule::GetMostOpposingPlaneScaled(const FVec3 & Normal,const FVec3 & Scale) const
```

AST · строки 362–365

```
364 Возвращает 0
```

<a id="sym-1401886"></a>

## Chaos::FCapsule::GetPlaneVertex

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 369 · function

```
int32 Chaos::FCapsule::GetPlaneVertex(int32 PlaneIndex,int32 PlaneVertexIndex) const
```

AST · строки 369–372

```
371 Возвращает PlaneVertexIndex
```

<a id="sym-1401887"></a>

## Chaos::FCapsule::GetPlane

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 375 · function

```
const TPlaneConcrete<FReal,3> Chaos::FCapsule::GetPlane(int32 FaceIndex) const
```

AST · строки 375–378

```
377 Возвращает TPlaneConcrete<FReal, 3>(FVec3(0), FVec3(0))
```

<a id="sym-1401888"></a>

## Chaos::FCapsule::GetPlaneNX

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 380 · function

```
void Chaos::FCapsule::GetPlaneNX(const int32 FaceIndex,FVec3 & OutN,FVec3 & OutX) const
```

AST · строки 380–384

```
382 Записывает в OutN значение FVec3(0)
383 Записывает в OutX значение FVec3(0)
```

<a id="sym-1401889"></a>

## Chaos::FCapsule::FindVertexPlanes

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 388 · function

```
int32 Chaos::FCapsule::FindVertexPlanes(int32 VertexIndex,int32 * OutVertexPlanes,int32 MaxVertexPlanes) const
```

AST · строки 388–391

```
390 Возвращает 0
```

<a id="sym-1401890"></a>

## Chaos::FCapsule::GetVertexPlanes3

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 395 · function

```
int32 Chaos::FCapsule::GetVertexPlanes3(int32 VertexIndex,int32 & PlaneIndex0,int32 & PlaneIndex1,int32 & PlaneIndex2) const
```

AST · строки 395–398

```
397 Возвращает 0
```

<a id="sym-1401891"></a>

## Chaos::FCapsule::NumPlanes

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 402 · function

```
int32 Chaos::FCapsule::NumPlanes() const
```

AST · строки 402–402

```
402 Возвращает 0
```

<a id="sym-1401892"></a>

## Chaos::FCapsule::FISPCDataVerifier::OffsetOfMSegment

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 410 · function

```
int32 Chaos::FCapsule::FISPCDataVerifier::OffsetOfMSegment()
```

Возвращает результат offsetof с аргументами FCapsule, MSegment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 410–410

```
410 Возвращает offsetof(FCapsule, MSegment)
```

<a id="sym-1401893"></a>

## Chaos::FCapsule::FISPCDataVerifier::SizeOfMSegment

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 411 · function

```
int32 Chaos::FCapsule::FISPCDataVerifier::SizeOfMSegment()
```

Возвращает результат sizeof с аргументами FCapsule::MSegment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 411–411

```
411 Возвращает sizeof(FCapsule::MSegment)
```

<a id="sym-1401894"></a>

## Chaos::FCapsule::SetRadius

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 417 · function

```
void Chaos::FCapsule::SetRadius(FRealSingle InRadius)
```

Передаёт управление SetMargin с аргументами InRadius. Сам вызов записан как отдельная инструкция.

AST · строки 417–417

```
417 Вызывает SetMargin(InRadius)
```

<a id="sym-1401895"></a>

## Chaos::FCapsuleSpecializeSamplingHelper::ComputeSamplePoints

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 424 · function

```
void Chaos::FCapsuleSpecializeSamplingHelper::ComputeSamplePoints(TArray<FVec3> & Points,const FCapsule & Capsule,const int32 NumPoints)
```

AST · строки 424–444

```
426 Если (NumPoints <= 1 || Capsule.GetRadiusf() <= UE_SMALL_NUMBER)
428   Объявляет — const int32 Offset = Points.Num();
429   Если (Capsule.GetHeightf() <= UE_SMALL_NUMBER)
431     Вызывает Points.SetNumUninitialized(Offset + 1)
432     Записывает в Points[Offset] значение Capsule.GetCenterf()
434   Иначе
436     Вызывает Points.SetNumUninitialized(Offset + 3)
437     Записывает в Points[0] значение Capsule.GetOriginf()
438     Записывает в Points[1] значение Capsule.GetCenterf()
439     Записывает в Points[2] значение Capsule.GetInsertion()
441   Завершает вызов без значения
443 Вызывает ComputeGoldenSpiralPoints(Points, Capsule, NumPoints)
```

<a id="sym-1401896"></a>

## Chaos::FCapsuleSpecializeSamplingHelper::ComputeGoldenSpiralPoints

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 446 · function

```
void Chaos::FCapsuleSpecializeSamplingHelper::ComputeGoldenSpiralPoints(TArray<FVec3> & Points,const FCapsule & Capsule,const int32 NumPoints)
```

AST · строки 446–447

```
447 Вызывает ComputeGoldenSpiralPoints(Points, Capsule.GetOriginf(), Capsule.GetAxisf(), Capsule.GetHeightf(), Capsule.GetRadiusf(), NumPoints)
```

<a id="sym-1401897"></a>

## Chaos::FCapsuleSpecializeSamplingHelper::ComputeGoldenSpiralPoints

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 449 · function

```
void Chaos::FCapsuleSpecializeSamplingHelper::ComputeGoldenSpiralPoints(TArray<FVec3> & Points,const FVec3 & Origin,const FVec3 & Axis,const FReal Height,const FReal Radius,const int32 NumPoints)
```

AST · строки 449–550

```
458 Вызывает checkSlow(FMath::Abs(Axis.Size() - 1.0) < UE_KINDA_SMALL_NUMBER)
461 Объявляет — int32 NumPointsEndCap;
462 Объявляет — int32 NumPointsCylinder;
463 Объявляет — const FReal CapArea = 4 * UE_PI * Radius * Radius;
464 Объявляет — const FReal CylArea = static_cast<FReal>(2.0 * UE_PI * Radius * Height);
465 Если (CylArea > UE_KINDA_SMALL_NUMBER)
467   Объявляет — const FReal AllArea = CylArea + CapArea;
468   Записывает в NumPointsCylinder значение static_cast<int32>(round(CylArea / AllArea * static_cast<FReal>(NumPoints)))
469   Обновляет NumPointsCylinder операцией += с (NumPoints - NumPointsCylinder) % 2
470   Записывает в NumPointsEndCap значение (NumPoints - NumPointsCylinder) / 2
472 Иначе
474   Записывает в NumPointsCylinder значение 0
475   Записывает в NumPointsEndCap значение (NumPoints - (NumPoints % 2)) / 2
477 Объявляет — const int32 NumPointsToAdd = NumPointsCylinder + NumPointsEndCap * 2;
478 Вызывает Points.Reserve(Points.Num() + NumPointsToAdd)
480 Объявляет — const int32 Offset = Points.Num();
481 Объявляет — const FReal HalfHeight = Height / 2;
484 Вызывает TSphereSpecializeSamplingHelper<FReal, 3>::ComputeBottomHalfSemiSphere( Points, FSphere(FVec3(0, 0, -HalfHeight), Radius), NumPointsEndCap, Points.Num())
486 Ветка препроцессора — #if 0
488   Объявляет — FSphere Sphere(FVec3(0, 0, -HalfHeight), Radius);
489   Цикл — for(int32 i=Offset; i < Points.Num(); i++)
491     Объявляет — const FVec3& Pt = Points[i];
492     Объявляет — const FReal Phi = Sphere.SignedDistance(Pt);
493     Вызывает checkSlow(FMath::Abs(Phi) < KINDA_SMALL_NUMBER)
494     Вызывает checkSlow(Pt[2] > -Radius - HalfHeight - KINDA_SMALL_NUMBER && Pt[2] < -HalfHeight + KINDA_SMALL_NUMBER)
499 Вызывает FCylinderSpecializeSamplingHelper::ComputeGoldenSpiralPointsUnoriented( Points, Radius, Height, NumPointsCylinder, false, Points.Num())
501 Ветка препроцессора — #if 0
503   Объявляет — TCylinder<FReal> Cylinder(FVec3(0, 0, -HalfHeight), FVec3(0, 0, HalfHeight), Radius);
504   Цикл — for(int32 i=TmpOffset; i < Points.Num(); i++)
506     Объявляет — const FVec3& Pt = Points[i];
507     Объявляет — const FReal Phi = Cylinder.SignedDistance(Pt);
508     Вызывает checkSlow(FMath::Abs(Phi) < KINDA_SMALL_NUMBER)
509     Вызывает checkSlow(Pt[2] > -HalfHeight - KINDA_SMALL_NUMBER && Pt[2] < HalfHeight + KINDA_SMALL_NUMBER)
514 Вызывает TSphereSpecializeSamplingHelper<FReal, 3>::ComputeTopHalfSemiSphere( Points, FSphere(FVec3(0, 0, HalfHeight), Radius), NumPointsEndCap, Points.Num())
516 Ветка препроцессора — #if 0
518   Объявляет — FSphere Sphere(FVec3(0, 0, HalfHeight), Radius);
519   Цикл — for(int32 i=TmpOffset; i < Points.Num(); i++)
521     Объявляет — const FVec3& Pt = Points[i];
522     Объявляет — const FReal Phi = Sphere.SignedDistance(Pt);
523     Вызывает checkSlow(FMath::Abs(Phi) < KINDA_SMALL_NUMBER)
524     Вызывает checkSlow(Pt[2] > HalfHeight - KINDA_SMALL_NUMBER && Pt[2] < HalfHeight + Radius + KINDA_SMALL_NUMBER)
528 Ветка препроцессора — #if 0
530   Вызывает FCapsule(FVec3(0, 0, -HalfHeight), FVec3(0, 0, HalfHeight), Radius)
531   Цикл — for(int32 i=Offset; i < Points.Num(); i++)
533     Объявляет — const FVec3& Pt = Points[i];
534     Объявляет — const FReal Phi = Cylinder.SignedDistance(Pt);
535     Вызывает checkSlow(FMath::Abs(Phi) < KINDA_SMALL_NUMBER)
541 Объявляет — const FRotation3 Rotation = FRotation3::FromRotatedVector(FVec3(0, 0, 1), Axis);
542 Вызывает checkSlow(((Origin + Axis * (Height + Radius * 2)) - (Rotation.RotateVector(FVec3(0, 0, Height + Radius * 2)) + Origin)).Size() < UE_KINDA_SMALL_NUMBER)
543 Цикл — for (int32 i = Offset; i < Points.Num(); i++)
545   Объявляет — FVec3& Point = Points[i];
546   Объявляет — const FVec3 PointNew = Rotation.RotateVector(Point + FVec3(0, 0, HalfHeight + Radius)) + Origin;
547   Вызывает checkSlow(FMath::Abs(FCapsule::NewFromOriginAndAxis(Origin, Axis, Height, Radius).SignedDistance(PointNew)) < UE_KINDA_SMALL_NUMBER)
548   Записывает в Point значение PointNew
```

<a id="sym-1401898"></a>

## Chaos::FCapsule::ComputeLocalSamplePoints

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 553 · function

```
TArray<FVec3> Chaos::FCapsule::ComputeLocalSamplePoints(const int32 NumPoints) const
```

AST · строки 553–560

```
555 Объявляет — TArray<FVec3> Points;
556 Объявляет — const FVec3f Mid = GetCenterf();
557 Объявляет — const FCapsule Capsule(GetX1f() - Mid, GetX1f() + (GetAxisf() * GetHeightf()) - Mid, GetRadiusf());
558 Вызывает FCapsuleSpecializeSamplingHelper::ComputeSamplePoints(Points, Capsule, NumPoints)
559 Возвращает Points
```

<a id="sym-1401899"></a>

## Chaos::FCapsule::ComputeSamplePoints

Source/Runtime/Experimental/Chaos/Public/Chaos/Capsule.h, строка 562 · function

```
TArray<FVec3> Chaos::FCapsule::ComputeSamplePoints(const int32 NumPoints) const
```

AST · строки 562–567

```
564 Объявляет — TArray<FVec3> Points;
565 Вызывает FCapsuleSpecializeSamplingHelper::ComputeSamplePoints(Points, *this, NumPoints)
566 Возвращает Points
```

<a id="sym-1401900"></a>

## Chaos::Utilities::CastHelper

Source/Runtime/Experimental/Chaos/Public/Chaos/CastingUtilities.h, строка 21 · function

```
decltype(auto) Chaos::Utilities::CastHelper(const FImplicitObject & Geom,const Lambda & Func)
```

AST · строки 21–83

```
23 Объявляет — const EImplicitObjectType Type = Geom.GetType();
24 Выбор ветви — switch (Type)
26   Ветка ImplicitObjectType::Sphere
28     Возвращает Func(Geom.template GetObjectChecked<FSphere>())
30   Ветка ImplicitObjectType::Box
32     Возвращает Func(Geom.template GetObjectChecked<TBox<FReal, 3>>())
34   Ветка ImplicitObjectType::Capsule
36     Возвращает Func(Geom.template GetObjectChecked<FCapsule>())
38   Ветка ImplicitObjectType::Convex
40     Возвращает Func(Geom.template GetObjectChecked<FConvex>())
42   Ветка ImplicitObjectType::IsScaled | ImplicitObjectType::Sphere
44     Возвращает Func(Geom.template GetObjectChecked<TImplicitObjectScaled<FSphere>>())
46   Ветка ImplicitObjectType::IsScaled | ImplicitObjectType::Box
48     Возвращает Func(Geom.template GetObjectChecked< TImplicitObjectScaled<TBox<FReal, 3>>>())
50   Ветка ImplicitObjectType::IsScaled | ImplicitObjectType::Capsule
52     Возвращает Func(Geom.template GetObjectChecked< TImplicitObjectScaled<FCapsule>>())
54   Ветка ImplicitObjectType::IsScaled | ImplicitObjectType::Convex
56     Возвращает Func(Geom.template GetObjectChecked< TImplicitObjectScaled<FConvex>>())
58   Ветка ImplicitObjectType::IsInstanced | ImplicitObjectType::Sphere
60     Возвращает Func(Geom.template GetObjectChecked< TImplicitObjectInstanced<FSphere>>().GetInstancedObject()->template GetObjectChecked<FSphere>())
62   Ветка ImplicitObjectType::IsInstanced | ImplicitObjectType::Box
64     Возвращает Func(Geom.template GetObjectChecked< TImplicitObjectInstanced<TBox<FReal, 3>>>().GetInstancedObject()->template GetObjectChecked<TBox<FReal, 3>>())
66   Ветка ImplicitObjectType::IsInstanced | ImplicitObjectType::Capsule
68     Возвращает Func(Geom.template GetObjectChecked< TImplicitObjectInstanced<FCapsule>>().GetInstancedObject()->template GetObjectChecked<FCapsule>())
70   Ветка ImplicitObjectType::IsInstanced | ImplicitObjectType::Convex
72     Возвращает Func(Geom.template GetObjectChecked< TImplicitObjectInstanced<FConvex>>().GetInstancedObject()->template GetObjectChecked<FConvex>())
74   Ветка ImplicitObjectType::Transformed
76     Объявляет — const auto& ImplicitObjectTransformed = (Geom.template GetObjectChecked<TImplicitObjectTransformed<FReal, 3>>());
77     Возвращает CastHelper(*ImplicitObjectTransformed.GetTransformedObject(), Func)
79   Ветка default
80     Вызывает check(false)
82 Возвращает Func(Geom.template GetObjectChecked<FSphere>())
```

<a id="sym-1401901"></a>

## Chaos::Utilities::CastHelper

Source/Runtime/Experimental/Chaos/Public/Chaos/CastingUtilities.h, строка 87 · function

```
decltype(auto) Chaos::Utilities::CastHelper(const FImplicitObject & Geom,const FRigidTransform3 & TM,const Lambda & Func)
```

AST · строки 87–125

```
89 Объявляет — const EImplicitObjectType Type = Geom.GetType();
90 Выбор ветви — switch (Type)
92   Ветка ImplicitObjectType::Sphere
92     Возвращает Func(Geom.template GetObjectChecked<FSphere>(), TM)
93   Ветка ImplicitObjectType::Box
93     Возвращает Func(Geom.template GetObjectChecked<TBox<FReal, 3>>(), TM)
94   Ветка ImplicitObjectType::Capsule
94     Возвращает Func(Geom.template GetObjectChecked<FCapsule>(), TM)
95   Ветка ImplicitObjectType::Convex
95     Возвращает Func(Geom.template GetObjectChecked<FConvex>(), TM)
96   Ветка ImplicitObjectType::IsScaled | ImplicitObjectType::Sphere
96     Возвращает Func(Geom.template GetObjectChecked<TImplicitObjectScaled<FSphere>>(), TM)
97   Ветка ImplicitObjectType::IsScaled | ImplicitObjectType::Box
97     Возвращает Func(Geom.template GetObjectChecked< TImplicitObjectScaled<TBox<FReal, 3>>>(), TM)
98   Ветка ImplicitObjectType::IsScaled | ImplicitObjectType::Capsule
98     Возвращает Func(Geom.template GetObjectChecked< TImplicitObjectScaled<FCapsule>>(), TM)
99   Ветка ImplicitObjectType::IsScaled | ImplicitObjectType::Convex
99     Возвращает Func(Geom.template GetObjectChecked< TImplicitObjectScaled<FConvex>>(), TM)
100   Ветка ImplicitObjectType::IsInstanced | ImplicitObjectType::Sphere
102     Возвращает Func(Geom.template GetObjectChecked< TImplicitObjectInstanced<FSphere>>().GetInstancedObject()->template GetObjectChecked<FSphere>(), TM)
104   Ветка ImplicitObjectType::IsInstanced | ImplicitObjectType::Box
106     Возвращает Func(Geom.template GetObjectChecked< TImplicitObjectInstanced<TBox<FReal, 3>>>().GetInstancedObject()->template GetObjectChecked<TBox<FReal, 3>>(), TM)
108   Ветка ImplicitObjectType::IsInstanced | ImplicitObjectType::Capsule
110     Возвращает Func(Geom.template GetObjectChecked< TImplicitObjectInstanced<FCapsule>>().GetInstancedObject()->template GetObjectChecked<FCapsule>(), TM)
112   Ветка ImplicitObjectType::IsInstanced | ImplicitObjectType::Convex
114     Возвращает Func(Geom.template GetObjectChecked< TImplicitObjectInstanced<FConvex>>().GetInstancedObject()->template GetObjectChecked<FConvex>(), TM)
116   Ветка ImplicitObjectType::Transformed
118     Объявляет — const auto& ImplicitObjectTransformed = (Geom.template GetObjectChecked<TImplicitObjectTransformed<FReal, 3>>());
119     Возвращает CastHelper(*ImplicitObjectTransformed.GetTransformedObject(), ImplicitObjectTransformed.GetTransform() * TM, Func)
122   Ветка default
122     Вызывает check(false)
124 Возвращает Func(Geom.template GetObjectChecked<FSphere>(), TM)
```

<a id="sym-1401902"></a>

## Chaos::Utilities::CastHelperNoUnwrap

Source/Runtime/Experimental/Chaos/Public/Chaos/CastingUtilities.h, строка 129 · function

```
decltype(auto) Chaos::Utilities::CastHelperNoUnwrap(const FImplicitObject & Geom,const FRigidTransform3 & TM,const Lambda & Func)
```

AST · строки 129–155

```
131 Объявляет — const EImplicitObjectType Type = Geom.GetType();
132 Выбор ветви — switch (Type)
134   Ветка ImplicitObjectType::Sphere
134     Возвращает Func(Geom.template GetObjectChecked<FSphere>(), TM)
135   Ветка ImplicitObjectType::Box
135     Возвращает Func(Geom.template GetObjectChecked<TBox<FReal, 3>>(), TM)
136   Ветка ImplicitObjectType::Capsule
136     Возвращает Func(Geom.template GetObjectChecked<FCapsule>(), TM)
137   Ветка ImplicitObjectType::Convex
137     Возвращает Func(Geom.template GetObjectChecked<FConvex>(), TM)
138   Ветка ImplicitObjectType::IsScaled | ImplicitObjectType::Sphere
138     Возвращает Func(Geom.template GetObjectChecked<TImplicitObjectScaled<FSphere>>(), TM)
139   Ветка ImplicitObjectType::IsScaled | ImplicitObjectType::Box
139     Возвращает Func(Geom.template GetObjectChecked< TImplicitObjectScaled<TBox<FReal, 3>>>(), TM)
140   Ветка ImplicitObjectType::IsScaled | ImplicitObjectType::Capsule
140     Возвращает Func(Geom.template GetObjectChecked< TImplicitObjectScaled<FCapsule>>(), TM)
141   Ветка ImplicitObjectType::IsScaled | ImplicitObjectType::Convex
141     Возвращает Func(Geom.template GetObjectChecked< TImplicitObjectScaled<FConvex>>(), TM)
142   Ветка ImplicitObjectType::IsInstanced | ImplicitObjectType::Sphere
142     Возвращает Func(Geom.template GetObjectChecked< TImplicitObjectInstanced<FSphere>>(), TM)
143   Ветка ImplicitObjectType::IsInstanced | ImplicitObjectType::Box
143     Возвращает Func(Geom.template GetObjectChecked< TImplicitObjectInstanced<TBox<FReal, 3>>>(), TM)
144   Ветка ImplicitObjectType::IsInstanced | ImplicitObjectType::Capsule
144     Возвращает Func(Geom.template GetObjectChecked< TImplicitObjectInstanced<FCapsule>>(), TM)
145   Ветка ImplicitObjectType::IsInstanced | ImplicitObjectType::Convex
145     Возвращает Func(Geom.template GetObjectChecked< TImplicitObjectInstanced<FConvex>>(), TM)
146   Ветка ImplicitObjectType::Transformed
148     Объявляет — const auto& ImplicitObjectTransformed = (Geom.template GetObjectChecked<TImplicitObjectTransformed<FReal, 3>>());
149     Возвращает CastHelper(*ImplicitObjectTransformed.GetTransformedObject(), ImplicitObjectTransformed.GetTransform() * TM, Func)
152   Ветка default
152     Вызывает check(false)
154 Возвращает Func(Geom.template GetObjectChecked<FSphere>(), TM)
```

<a id="sym-1401903"></a>

## Chaos::Utilities::CastHelperNoUnwrap

Source/Runtime/Experimental/Chaos/Public/Chaos/CastingUtilities.h, строка 158 · function

```
decltype(auto) Chaos::Utilities::CastHelperNoUnwrap(const FImplicitObject & Geom,const FRigidTransform3 & TM0,const FRigidTransform3 & TM1,const Lambda & Func)
```

AST · строки 158–184

```
160 Объявляет — const EImplicitObjectType Type = Geom.GetType();
161 Выбор ветви — switch (Type)
163   Ветка ImplicitObjectType::Sphere
163     Возвращает Func(Geom.template GetObjectChecked<FSphere>(), TM0, TM1)
164   Ветка ImplicitObjectType::Box
164     Возвращает Func(Geom.template GetObjectChecked<TBox<FReal, 3>>(), TM0, TM1)
165   Ветка ImplicitObjectType::Capsule
165     Возвращает Func(Geom.template GetObjectChecked<FCapsule>(), TM0, TM1)
166   Ветка ImplicitObjectType::Convex
166     Возвращает Func(Geom.template GetObjectChecked<FConvex>(), TM0, TM1)
167   Ветка ImplicitObjectType::IsScaled | ImplicitObjectType::Sphere
167     Возвращает Func(Geom.template GetObjectChecked<TImplicitObjectScaled<FSphere>>(), TM0, TM1)
168   Ветка ImplicitObjectType::IsScaled | ImplicitObjectType::Box
168     Возвращает Func(Geom.template GetObjectChecked< TImplicitObjectScaled<TBox<FReal, 3>>>(), TM0, TM1)
169   Ветка ImplicitObjectType::IsScaled | ImplicitObjectType::Capsule
169     Возвращает Func(Geom.template GetObjectChecked< TImplicitObjectScaled<FCapsule>>(), TM0, TM1)
170   Ветка ImplicitObjectType::IsScaled | ImplicitObjectType::Convex
170     Возвращает Func(Geom.template GetObjectChecked< TImplicitObjectScaled<FConvex>>(), TM0, TM1)
171   Ветка ImplicitObjectType::IsInstanced | ImplicitObjectType::Sphere
171     Возвращает Func(Geom.template GetObjectChecked< TImplicitObjectInstanced<FSphere>>(), TM0, TM1)
172   Ветка ImplicitObjectType::IsInstanced | ImplicitObjectType::Box
172     Возвращает Func(Geom.template GetObjectChecked< TImplicitObjectInstanced<TBox<FReal, 3>>>(), TM0, TM1)
173   Ветка ImplicitObjectType::IsInstanced | ImplicitObjectType::Capsule
173     Возвращает Func(Geom.template GetObjectChecked< TImplicitObjectInstanced<FCapsule>>(), TM0, TM1)
174   Ветка ImplicitObjectType::IsInstanced | ImplicitObjectType::Convex
174     Возвращает Func(Geom.template GetObjectChecked< TImplicitObjectInstanced<FConvex>>(), TM0, TM1)
175   Ветка ImplicitObjectType::Transformed
177     Объявляет — const auto& ImplicitObjectTransformed = (Geom.template GetObjectChecked<TImplicitObjectTransformed<FReal, 3>>());
178     Возвращает CastHelperNoUnwrap(*ImplicitObjectTransformed.GetTransformedObject(), ImplicitObjectTransformed.GetTransform() * TM0, ImplicitObjectTransformed.GetTransform() * TM1, Func)
181   Ветка default
181     Вызывает check(false)
183 Возвращает Func(Geom.template GetObjectChecked<FSphere>(), TM0, TM1)
```

<a id="sym-1401904"></a>

## Chaos::Utilities::ImplicitChildHelper

Source/Runtime/Experimental/Chaos/Public/Chaos/CastingUtilities.h, строка 187 · function

```
const FImplicitObject * Chaos::Utilities::ImplicitChildHelper(const FImplicitObject * ImplicitObject)
```

AST · строки 187–237

```
189 Объявляет — EImplicitObjectType ImplicitType = ImplicitObject->GetType();
190 Если (ImplicitType == TImplicitObjectTransformed<FReal, 3>::StaticType())
192   Возвращает ImplicitObject->template GetObject<const TImplicitObjectTransformed<FReal, 3>>()->GetTransformedObject()
195 Иначе
195   Если (ImplicitType == TImplicitObjectScaled<FConvex>::StaticType())
197     Возвращает ImplicitObject->template GetObject<const TImplicitObjectScaled<FConvex>>()->GetUnscaledObject()
199   Иначе
199     Если (ImplicitType == TImplicitObjectScaled<TBox<FReal, 3>>::StaticType())
201       Возвращает ImplicitObject->template GetObject<const TImplicitObjectScaled<TBox<FReal, 3>>>()->GetUnscaledObject()
203     Иначе
203       Если (ImplicitType == TImplicitObjectScaled<FCapsule>::StaticType())
205         Возвращает ImplicitObject->template GetObject<const TImplicitObjectScaled<FCapsule>>()->GetUnscaledObject()
207       Иначе
207         Если (ImplicitType == TImplicitObjectScaled<FSphere>::StaticType())
209           Возвращает ImplicitObject->template GetObject<const TImplicitObjectScaled<FSphere>>()->GetUnscaledObject()
211         Иначе
211           Если (ImplicitType == TImplicitObjectScaled<FTriangleMeshImplicitObject>::StaticType())
213             Возвращает ImplicitObject->template GetObject<const TImplicitObjectScaled<FTriangleMeshImplicitObject>>()->GetUnscaledObject()
216           Иначе
216             Если (ImplicitType == TImplicitObjectInstanced<FConvex>::StaticType())
218               Возвращает ImplicitObject->template GetObject<const TImplicitObjectInstanced<FConvex>>()->GetInstancedObject()
220             Иначе
220               Если (ImplicitType == TImplicitObjectInstanced<TBox<FReal, 3>>::StaticType())
222                 Возвращает ImplicitObject->template GetObject<const TImplicitObjectInstanced<TBox<FReal, 3>>>()->GetInstancedObject()
224               Иначе
224                 Если (ImplicitType == TImplicitObjectInstanced<FCapsule>::StaticType())
226                   Возвращает ImplicitObject->template GetObject<const TImplicitObjectInstanced<FCapsule>>()->GetInstancedObject()
228                 Иначе
228                   Если (ImplicitType == TImplicitObjectInstanced<FSphere>::StaticType())
230                     Возвращает ImplicitObject->template GetObject<const TImplicitObjectInstanced<FSphere>>()->GetInstancedObject()
232                   Иначе
232                     Если (ImplicitType == TImplicitObjectInstanced<FTriangleMeshImplicitObject>::StaticType())
234                       Возвращает ImplicitObject->template GetObject<const TImplicitObjectInstanced<FTriangleMeshImplicitObject>>()->GetInstancedObject()
236 Возвращает nullptr
```

<a id="sym-1401905"></a>

## Chaos::Utilities::CastWrapped

Source/Runtime/Experimental/Chaos/Public/Chaos/CastingUtilities.h, строка 244 · function

```
decltype(auto) Chaos::Utilities::CastWrapped(const FImplicitObject & A,const Lambda & Func)
```

AST · строки 244–262

```
246 Если (const TImplicitObjectScaled<T>* ScaledImplicit = A.template GetObject<TImplicitObjectScaled<T>>())
248   Возвращает Func(ScaledImplicit)
250 Иначе
250   Если (const TImplicitObjectInstanced<T>* InstancedImplicit = A.template GetObject<TImplicitObjectInstanced<T>>())
252     Возвращает Func(InstancedImplicit)
254   Иначе
254     Если (const T* RawImplicit = A.template GetObject<T>())
256       Возвращает Func(RawImplicit)
258     Иначе
260       Возвращает Func((T*)nullptr)
```

<a id="sym-1401906"></a>

## Chaos::Utilities::VisitConcreteObjectsImpl

Source/Runtime/Experimental/Chaos/Public/Chaos/CastingUtilities.h, строка 265 · function

```
void Chaos::Utilities::VisitConcreteObjectsImpl(const FImplicitObject & Geom,const Lambda & Func,int32 RootObjectIndex)
```

AST · строки 265–289

```
267 Если (const FImplicitObjectUnion* Union = Geom.AsA<FImplicitObjectUnion>())
269   Перебор — for (const FImplicitObjectPtr& ObjectPtr : Union->GetObjects())
271     Если (const FImplicitObject* Object = ObjectPtr.GetReference())
273       Вызывает VisitConcreteObjectsImpl<Lambda, false>(*Object, Func, RootObjectIndex)
276     Если (bRootObject)
278       Операция — ++RootObjectIndex
282 Иначе
284   Вызывает CastHelper(Geom, [&Func, RootObjectIndex](const auto& Concrete) { Func(Concrete, RootObjectIndex); })
```

<a id="sym-1401907"></a>

## Chaos::Utilities::VisitConcreteObjectsImpl::__anona1134a580102

Source/Runtime/Experimental/Chaos/Public/Chaos/CastingUtilities.h, строка 285 · function

```
Chaos::Utilities::VisitConcreteObjectsImpl::__anona1134a580102(const auto& Concrete)
```

Лямбда AST · строки 285–287

```
284 Захват лямбды — [&Func, RootObjectIndex]
286 Вызывает Func(Concrete, RootObjectIndex)
```

<a id="sym-1401908"></a>

## Chaos::Utilities::VisitConcreteObjects

Source/Runtime/Experimental/Chaos/Public/Chaos/CastingUtilities.h, строка 298 · function

```
void Chaos::Utilities::VisitConcreteObjects(const FImplicitObject & Geom,const Lambda & Func)
```

AST · строки 298–301

```
300 Вызывает VisitConcreteObjectsImpl<Lambda, true>(Geom, Func, 0)
```

<a id="sym-1401909"></a>

## Chaos::FChaosArchiveSectionData::FChaosArchiveSectionData

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosArchive.h, строка 28 · function

```
Chaos::FChaosArchiveSectionData::FChaosArchiveSectionData()
```

AST · строки 28–28

```
28 Инициализирует — : Count(0), SizeInclusive(0), SizeExclusive(0)
28 Пустое тело функции.
```

<a id="sym-1401910"></a>

## Chaos::FChaosArchiveMemoryTrackingContext::FChaosArchiveMemoryTrackingContext

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosArchive.h, строка 37 · function

```
Chaos::FChaosArchiveMemoryTrackingContext::FChaosArchiveMemoryTrackingContext()
```

AST · строки 37–39

```
38 Инициализирует — : ChildAbsorbers(0) , UntrackedSerializations(0)
39 Пустое тело функции.
```

<a id="sym-1401911"></a>

## Chaos::FChaosArchiveMemoryTrackingContext::~FChaosArchiveMemoryTrackingContext

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosArchive.h, строка 41 · function

```
Chaos::FChaosArchiveMemoryTrackingContext::~FChaosArchiveMemoryTrackingContext()
```

AST · строки 41–44

```
43 Вызывает check(SectionStack.Num() == 0)
```

<a id="sym-1401912"></a>

## Chaos::FChaosArchiveMemoryTrackingContext::PushSection

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosArchive.h, строка 49 · prototype

```
void Chaos::FChaosArchiveMemoryTrackingContext::PushSection(const FName & SectionName,const int64 MemoryLocation,const bool bAbsorbChildren)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394670)

<a id="sym-1401913"></a>

## Chaos::FChaosArchiveMemoryTrackingContext::PopSection

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosArchive.h, строка 51 · prototype

```
void Chaos::FChaosArchiveMemoryTrackingContext::PopSection(const int64 MemoryLocation)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394671)

<a id="sym-1401914"></a>

## Chaos::FChaosArchiveMemoryTrackingContext::BeginSerialize

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosArchive.h, строка 53 · prototype

```
void Chaos::FChaosArchiveMemoryTrackingContext::BeginSerialize(const int64 MemoryLocation)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394672)

<a id="sym-1401915"></a>

## Chaos::FChaosArchiveMemoryTrackingContext::EndSerialize

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosArchive.h, строка 55 · prototype

```
void Chaos::FChaosArchiveMemoryTrackingContext::EndSerialize(const int64 MemoryLocation)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394673)

<a id="sym-1401916"></a>

## Chaos::FChaosArchiveContext::FChaosArchiveContext

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosArchive.h, строка 84 · prototype

```
Chaos::FChaosArchiveContext::FChaosArchiveContext()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394667)

<a id="sym-1401917"></a>

## Chaos::FChaosArchiveContext::~FChaosArchiveContext

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosArchive.h, строка 86 · prototype

```
Chaos::FChaosArchiveContext::~FChaosArchiveContext()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394668)

<a id="sym-1401918"></a>

## Chaos::FChaosArchiveContext::ToSharedPointerHelper

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosArchive.h, строка 89 · function

```
TSharedPtr<T,Mode> & Chaos::FChaosArchiveContext::ToSharedPointerHelper(TSerializablePtr<T> & Obj)
```

Границы Ctags · строки 89–104

```
91 Объявляет — T* RawPtr = const_cast<T*>(Obj.Get());
92 Если (FSharedPtrHolder* BaseHolder = ObjToSharedPtrHolder.FindRef(RawPtr))
94   Объявляет — auto ConcreteHolder = static_cast<TSharedPtrHolder<T, Mode>*>(BaseHolder);
95   Возвращает ConcreteHolder->SP
97 Иначе
99   Объявляет — auto NewHolder = new TSharedPtrHolder<T, Mode>(RawPtr);
100   Объявляет — TSharedPtr<T, Mode>& NewSP = NewHolder->SP;
101   Вызывает ObjToSharedPtrHolder.Add((void*)RawPtr, NewHolder)
102   Возвращает NewSP
```

<a id="sym-1401919"></a>

## Chaos::FChaosArchiveContext::ToRefCountPointerHelper

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosArchive.h, строка 107 · function

```
TRefCountPtr<T> & Chaos::FChaosArchiveContext::ToRefCountPointerHelper(TSerializablePtr<T> & Obj)
```

Границы Ctags · строки 107–122

```
109 Объявляет — T* RawPtr = const_cast<T*>(Obj.Get());
110 Если (FRefCountPtrHolder* BaseHolder = ObjToRefCountPtrHolder.FindRef(RawPtr))
112   Объявляет — auto ConcreteHolder = static_cast<TRefCountPtrHolder<T>*>(BaseHolder);
113   Возвращает ConcreteHolder->RCP
115 Иначе
117   Объявляет — auto NewHolder = new TRefCountPtrHolder<T>(RawPtr);
118   Объявляет — TRefCountPtr<T>& NewRCP = NewHolder->RCP;
119   Вызывает ObjToRefCountPtrHolder.Add((void*)RawPtr, NewHolder)
120   Возвращает NewRCP
```

<a id="sym-1401920"></a>

## Chaos::FChaosArchiveContext::GetObjectTag

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosArchive.h, строка 124 · function

```
int32 Chaos::FChaosArchiveContext::GetObjectTag(const void * ObjectPtr) const
```

AST · строки 124–131

```
126 Если (const int32* SerializedObjectPtrTag = ObjToTag.Find(ObjectPtr))
128   Возвращает *SerializedObjectPtrTag
130 Возвращает INDEX_NONE
```

<a id="sym-1401921"></a>

## Chaos::FChaosArchiveContext::FSharedPtrHolder::FSharedPtrHolder

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosArchive.h, строка 137 · prototype

```
Chaos::FChaosArchiveContext::FSharedPtrHolder::FSharedPtrHolder()
```

Явное объявление · строки 137–137

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1401922"></a>

## Chaos::FChaosArchiveContext::FSharedPtrHolder::~FSharedPtrHolder

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosArchive.h, строка 138 · prototype

```
Chaos::FChaosArchiveContext::FSharedPtrHolder::~FSharedPtrHolder()
```

Явное объявление · строки 138–138

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1401923"></a>

## Chaos::FChaosArchiveContext::TSharedPtrHolder::TSharedPtrHolder

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosArchive.h, строка 145 · function

```
Chaos::FChaosArchiveContext::TSharedPtrHolder::TSharedPtrHolder(T * Obj)
```

AST · строки 145–145

```
145 Инициализирует — : SP(Obj)
145 Пустое тело функции.
```

<a id="sym-1401924"></a>

## Chaos::FChaosArchiveContext::FRefCountPtrHolder::FRefCountPtrHolder

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosArchive.h, строка 152 · prototype

```
Chaos::FChaosArchiveContext::FRefCountPtrHolder::FRefCountPtrHolder()
```

Явное объявление · строки 152–152

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1401925"></a>

## Chaos::FChaosArchiveContext::FRefCountPtrHolder::~FRefCountPtrHolder

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosArchive.h, строка 153 · prototype

```
Chaos::FChaosArchiveContext::FRefCountPtrHolder::~FRefCountPtrHolder()
```

Явное объявление · строки 153–153

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1401926"></a>

## Chaos::FChaosArchiveContext::TRefCountPtrHolder::TRefCountPtrHolder

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosArchive.h, строка 160 · function

```
Chaos::FChaosArchiveContext::TRefCountPtrHolder::TRefCountPtrHolder(T * Obj)
```

AST · строки 160–160

```
160 Инициализирует — : RCP(Obj)
160 Пустое тело функции.
```

<a id="sym-1401927"></a>

## Chaos::FChaosArchive::FChaosArchive

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosArchive.h, строка 171 · function

```
Chaos::FChaosArchive::FChaosArchive(FArchive & ArIn)
```

AST · строки 171–175

```
172 Инициализирует — : FArchiveProxy(ArIn) , Context(MakeShared<FChaosArchiveContext>())
174 Пустое тело функции.
```

<a id="sym-1401928"></a>

## Chaos::FChaosArchive::FChaosArchive

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosArchive.h, строка 178 · function

```
Chaos::FChaosArchive::FChaosArchive(FArchive & ArIn,const TSharedRef<FChaosArchiveContext> & InExternalSharedContext)
```

AST · строки 178–182

```
179 Инициализирует — : FArchiveProxy(ArIn) , Context(InExternalSharedContext)
181 Пустое тело функции.
```

<a id="sym-1401929"></a>

## Chaos::FChaosArchive::SerializePtr

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosArchive.h, строка 187 · function

```
void Chaos::FChaosArchive::SerializePtr(TSerializablePtr<T> & Obj)
```

AST · строки 187–252

```
189 Объявляет — bool bExists = Obj.Get() != nullptr;
190 Операция — InnerArchive << bExists
191 Если (!bExists)
193   Вызывает Obj.Reset()
194   Завершает вызов без значения
197 Если (InnerArchive.IsLoading())
199   Объявляет — int32 Tag;
200   Операция — InnerArchive << Tag
202   Если (Tag < 0)
204     Вызывает InnerArchive.SetCriticalError()
205     Завершает вызов без значения
208   Объявляет — const int32 SlotsNeeded = Tag + 1 - Context->TagToObject.Num();
209   Если (SlotsNeeded > 0)
211     Вызывает Context->TagToObject.AddZeroed(SlotsNeeded)
214   Если (!Context->TagToObject.IsValidIndex(Tag))
216     Вызывает InnerArchive.SetCriticalError()
217     Завершает вызов без значения
220   Если (Context->TagToObject[Tag])
222     Вызывает Obj.SetFromRawLowLevel((const T*)(Context->TagToObject[Tag]))
224   Иначе
226     Вызывает StaticSerialize(Obj)
227     Записывает в Context->TagToObject[Tag] значение (void*)Obj.Get()
228     Вызывает Context->ObjToTag.Add((void*)Obj.Get(), Tag)
231 Иначе
231   Если (InnerArchive.IsSaving() || InnerArchive.IsCountingMemory())
233     Объявляет — void* ObjRaw = (void*)Obj.Get();
234     Вызывает check(Context->PendingAdds.Contains(ObjRaw) == false)
235     Если (Context->ObjToTag.Contains(ObjRaw))
237       Операция — InnerArchive << Context->ObjToTag[ObjRaw]
239     Иначе
241       Вызывает Context->PendingAdds.Add(ObjRaw)
243       Объявляет — int32 Tag = Context->TagCount++;
244       Вызывает Context->ObjToTag.Add(ObjRaw, Tag)
246       Операция — InnerArchive << Tag
247       Вызывает StaticSerialize(Obj)
249       Вызывает Context->PendingAdds.Remove(ObjRaw)
```

<a id="sym-1401930"></a>

## Chaos::FChaosArchive::SerializePtr

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosArchive.h, строка 255 · function

```
void Chaos::FChaosArchive::SerializePtr(TUniquePtr<T> & Obj)
```

AST · строки 255–273

```
257 Вызывает InnerArchive.UsingCustomVersion(FDestructionObjectVersion::GUID)
258 Если (InnerArchive.CustomVer(FDestructionObjectVersion::GUID) < FDestructionObjectVersion::ChaosArchiveAdded)
260   Вызывает SerializeLegacy(Obj)
262 Иначе
264   Объявляет — TSerializablePtr<T> Copy(Obj);
265   Вызывает SerializePtr(Copy)
267   Если (InnerArchive.IsLoading())
270     Вызывает Obj.Reset(const_cast<T*>(Copy.Get()))
```

<a id="sym-1401931"></a>

## Chaos::FChaosArchive::SerializePtr

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosArchive.h, строка 276 · function

```
void Chaos::FChaosArchive::SerializePtr(TRefCountPtr<T> & Obj)
```

AST · строки 276–284

```
278 Объявляет — TSerializablePtr<T> Copy = MakeSerializable(Obj);
279 Вызывает SerializePtr(Copy)
280 Если (IsLoading())
282   Записывает в Obj значение Context->ToRefCountPointerHelper<T>(Copy)
```

<a id="sym-1401932"></a>

## Chaos::FChaosArchive::SerializeConstPtr

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosArchive.h, строка 287 · function

```
void Chaos::FChaosArchive::SerializeConstPtr(TRefCountPtr<const T> & Obj)
```

AST · строки 287–295

```
289 Объявляет — TSerializablePtr<T> Copy = MakeSerializable(Obj);
290 Вызывает SerializePtr(Copy)
291 Если (IsLoading())
293   Записывает в Obj значение Context->ToRefCountPointerHelper<T>(Copy)
```

<a id="sym-1401933"></a>

## Chaos::FChaosArchive::SerializePtr

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosArchive.h, строка 298 · function

```
void Chaos::FChaosArchive::SerializePtr(TSharedPtr<T,Mode> & Obj)
```

AST · строки 298–306

```
300 Объявляет — TSerializablePtr<T> Copy = MakeSerializable(Obj);
301 Вызывает SerializePtr(Copy)
302 Если (IsLoading())
304   Записывает в Obj значение Context->ToSharedPointerHelper<T,Mode>(Copy)
```

<a id="sym-1401934"></a>

## Chaos::FChaosArchive::SerializeConstPtr

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosArchive.h, строка 309 · function

```
void Chaos::FChaosArchive::SerializeConstPtr(TSharedPtr<const T,Mode> & Obj)
```

AST · строки 309–317

```
311 Объявляет — TSerializablePtr<T> Copy = MakeSerializable(Obj);
312 Вызывает SerializePtr(Copy)
313 Если (IsLoading())
315   Записывает в Obj значение Context->ToSharedPointerHelper<T, Mode>(Copy)
```

<a id="sym-1401935"></a>

## Chaos::FChaosArchive::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosArchive.h, строка 320 · function

```
void Chaos::FChaosArchive::Serialize(void * V,int64 Length)
```

AST · строки 320–325

```
322 Вызывает Context->BeginSerialize(Tell())
323 Вызывает FArchiveProxy::Serialize(V, Length)
324 Вызывает Context->EndSerialize(Tell())
```

<a id="sym-1401936"></a>

## Chaos::FChaosArchive::SetContext

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosArchive.h, строка 329 · function

```
void Chaos::FChaosArchive::SetContext(TUniquePtr<FChaosArchiveContext> && InContext)
```

AST · строки 329–331

```
330 Пустое тело функции.
```

<a id="sym-1401937"></a>

## Chaos::FChaosArchive::StealContext

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosArchive.h, строка 334 · function

```
TUniquePtr<FChaosArchiveContext> Chaos::FChaosArchive::StealContext()
```

AST · строки 334–337

```
336 Возвращает MakeUnique<FChaosArchiveContext>()
```

<a id="sym-1401938"></a>

## Chaos::FChaosArchive::SerializeLegacy

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosArchive.h, строка 342 · function

```
void Chaos::FChaosArchive::SerializeLegacy(TUniquePtr<T> & Obj)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 342–345

```
344 Вызывает check(false)
```

<a id="sym-1401939"></a>

## Chaos::FChaosArchive::SerializeLegacy

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosArchive.h, строка 346 · prototype

```
void Chaos::FChaosArchive::SerializeLegacy(TUniquePtr<FImplicitObject> & Obj)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394669)

<a id="sym-1401940"></a>

## Chaos::FChaosArchive::StaticSerialize

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosArchive.h, строка 349 · function

```
void Chaos::FChaosArchive::StaticSerialize(TSerializablePtr<T> & Serializable)
```

AST с фрагментами · строки 349–365

```
351 Объявляет — T* RawPtr = const_cast<T*>(Serializable.Get());
352 Объявляет — FChaosArchive& Ar = *this;
353 Если (auto CreatedObj = T::SerializationFactory(Ar, RawPtr))
355   Вызывает check(Ar.IsLoading())
356   Записывает в RawPtr значение static_cast<T*>(CreatedObj)
357   Вызывает Serializable.SetFromRawLowLevel(RawPtr)
359 Иначе
361   Вызывает check(!Ar.IsLoading())
364 Вызывает RawPtr->Serialize(Ar)
```

<a id="sym-1401941"></a>

## Chaos::FChaosArchiveScopedMemory::FChaosArchiveScopedMemory

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosArchive.h, строка 377 · function

```
Chaos::FChaosArchiveScopedMemory::FChaosArchiveScopedMemory(FChaosArchive & ArIn,const FName & SectionName,const bool bAbsorbChildren=true)
```

Границы Ctags · строки 377–382

```
381 Вызывает Ar.Context->PushSection(SectionName, Ar.Tell(), bAbsorbChildren)
```

<a id="sym-1401942"></a>

## Chaos::FChaosArchiveScopedMemory::~FChaosArchiveScopedMemory

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosArchive.h, строка 384 · function

```
Chaos::FChaosArchiveScopedMemory::~FChaosArchiveScopedMemory()
```

AST · строки 384–387

```
386 Вызывает Ar.Context->PopSection(Ar.Tell())
```

<a id="sym-1401943"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosArchive.h, строка 396 · function

```
FChaosArchive & Chaos::operator <<(FChaosArchive & Ar,TArray<T,TAllocator> & Array)
```

Границы Ctags · строки 396–411

```
398 Вызывает Array.CountBytes(Ar)
400 Объявляет — int32 ArrayNum = Array.Num();
401 Операция — Ar << ArrayNum
402 Вызывает Array.Reserve(ArrayNum)
403 Вызывает Array.SetNum(ArrayNum)
405 Цикл — for (int32 Idx = 0; Idx < ArrayNum; ++Idx)
407   Операция — Ar << Array[Idx]
410 Возвращает Ar
```

<a id="sym-1401944"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosArchive.h, строка 413 · function

```
FChaosArchive & Chaos::operator <<(FChaosArchive & Ar,Chaos::FReal & Real)
```

Границы Ctags с фрагментами · строки 413–433

```
416 Если (Ar.UEVer() >= EUnrealEngineObjectUE5Version::LARGE_WORLD_COORDINATES)
419   Фрагмент с неоднозначным синтаксисом — operator<<((FArchive&)
419   Операция — Ar, Real
421 Иначе
425   Объявляет — FRealSingle RealSingle = (FRealSingle)Real;
426   Фрагмент с неоднозначным синтаксисом — operator<<((FArchive&)
426   Операция — Ar, RealSingle
427   Если (Ar.IsLoading())
429     Записывает в Real значение (FReal)RealSingle
432 Возвращает Ar
```

<a id="sym-1401945"></a>

## Chaos::CSerializablePtr::Requires

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosArchive.h, строка 438 · prototype

```
decltype(T::SerializationFactory (InAr,(T *)nullptr)) Chaos::CSerializablePtr::Requires(T * InType,FChaosArchive & InAr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1401946"></a>

## Chaos::IsSerializablePtr

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosArchive.h, строка 442 · function

```
TEnableIf<TModels_V<CSerializablePtr,T>,bool>::Type Chaos::IsSerializablePtr()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 442–445

```
444 Возвращает true
```

<a id="sym-1401947"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosArchive.h, строка 448 · function

```
TEnableIf<IsSerializablePtr<T> (),FChaosArchive &>::Type Chaos::operator <<(FChaosArchive & Ar,TRefCountPtr<T> & Obj)
```

AST · строки 448–452

```
450 Вызывает Ar.SerializePtr(Obj)
451 Возвращает Ar
```

<a id="sym-1401948"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosArchive.h, строка 455 · function

```
TEnableIf<IsSerializablePtr<T> (),FChaosArchive &>::Type Chaos::operator <<(FChaosArchive & Ar,TUniquePtr<T> & Obj)
```

AST · строки 455–459

```
457 Вызывает Ar.SerializePtr(Obj)
458 Возвращает Ar
```

<a id="sym-1401949"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosArchive.h, строка 462 · function

```
TEnableIf<IsSerializablePtr<T> (),FChaosArchive &>::Type Chaos::operator <<(FChaosArchive & Ar,TSharedPtr<T,Mode> & Obj)
```

AST · строки 462–466

```
464 Вызывает Ar.SerializePtr(Obj)
465 Возвращает Ar
```

<a id="sym-1401950"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosArchive.h, строка 469 · function

```
TEnableIf<IsSerializablePtr<T> (),FChaosArchive &>::Type Chaos::operator <<(FChaosArchive & Ar,TSerializablePtr<T> & Serializable)
```

AST · строки 469–473

```
471 Вызывает Ar.SerializePtr(Serializable)
472 Возвращает Ar
```

<a id="sym-1401951"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosArchive.h, строка 476 · function

```
TEnableIf<T::AlwaysSerializable,FChaosArchive &>::Type Chaos::operator <<(FChaosArchive & Ar,T * & Obj)
```

AST · строки 476–480

```
478 Вызывает Ar.SerializePtr(AsAlwaysSerializable(Obj))
479 Возвращает Ar
```

<a id="sym-1401952"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosArchive.h, строка 483 · function

```
TEnableIf<T::AlwaysSerializable,FChaosArchive &>::Type Chaos::operator <<(FChaosArchive & Ar,TArray<T *,TAllocator> & Array)
```

AST · строки 483–487

```
485 Операция — Ar << AsAlwaysSerializableArray(Array)
486 Возвращает Ar
```

<a id="sym-1401953"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosArchive.h, строка 490 · function

```
TEnableIf<IsSerializablePtr<T> (),FChaosArchive &>::Type Chaos::operator <<(FChaosArchive & Ar,TArray<TRefCountPtr<T>,TAllocator> & Array)
```

AST · строки 490–503

```
492 Объявляет — int32 ArrayNum = Array.Num();
493 Операция — Ar << ArrayNum
494 Вызывает Array.Reserve(ArrayNum)
495 Вызывает Array.SetNum(ArrayNum)
497 Цикл — for (int32 Idx = 0; Idx < ArrayNum; ++Idx)
499   Операция — Ar << Array[Idx]
502 Возвращает Ar
```

<a id="sym-1401954"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosArchive.h, строка 506 · function

```
TEnableIf<IsSerializablePtr<T> (),FChaosArchive &>::Type Chaos::operator <<(FChaosArchive & Ar,TArray<TArray<TRefCountPtr<T>,TAllocator>,TAllocator2> & Array)
```

AST · строки 506–519

```
508 Объявляет — int32 ArrayNum = Array.Num();
509 Операция — Ar << ArrayNum
510 Вызывает Array.Reserve(ArrayNum)
511 Вызывает Array.SetNum(ArrayNum)
513 Цикл — for (int32 Idx = 0; Idx < ArrayNum; ++Idx)
515   Операция — Ar << Array[Idx]
518 Возвращает Ar
```

<a id="sym-1401955"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosArchive.h, строка 522 · function

```
TEnableIf<IsSerializablePtr<T> (),FChaosArchive &>::Type Chaos::operator <<(FChaosArchive & Ar,TArray<TUniquePtr<T>,TAllocator> & Array)
```

AST · строки 522–535

```
524 Объявляет — int32 ArrayNum = Array.Num();
525 Операция — Ar << ArrayNum
526 Вызывает Array.Reserve(ArrayNum)
527 Вызывает Array.SetNum(ArrayNum)
529 Цикл — for (int32 Idx = 0; Idx < ArrayNum; ++Idx)
531   Операция — Ar << Array[Idx]
534 Возвращает Ar
```

<a id="sym-1401956"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosArchive.h, строка 538 · function

```
TEnableIf<IsSerializablePtr<T> (),FChaosArchive &>::Type Chaos::operator <<(FChaosArchive & Ar,TArray<TArray<TUniquePtr<T>,TAllocator>,TAllocator2> & Array)
```

AST · строки 538–551

```
540 Объявляет — int32 ArrayNum = Array.Num();
541 Операция — Ar << ArrayNum
542 Вызывает Array.Reserve(ArrayNum)
543 Вызывает Array.SetNum(ArrayNum)
545 Цикл — for (int32 Idx = 0; Idx < ArrayNum; ++Idx)
547   Операция — Ar << Array[Idx]
550 Возвращает Ar
```

<a id="sym-1401957"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosArchive.h, строка 554 · function

```
TEnableIf<IsSerializablePtr<T> (),FChaosArchive &>::Type Chaos::operator <<(FChaosArchive & Ar,TArray<TSharedPtr<T,Mode>,TAllocator> & Array)
```

AST · строки 554–567

```
556 Объявляет — int32 ArrayNum = Array.Num();
557 Операция — Ar << ArrayNum
558 Вызывает Array.Reserve(ArrayNum)
559 Вызывает Array.SetNum(ArrayNum)
561 Цикл — for (int32 Idx = 0; Idx < ArrayNum; ++Idx)
563   Операция — Ar << Array[Idx]
566 Возвращает Ar
```

<a id="sym-1401958"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosArchive.h, строка 570 · function

```
TEnableIf<IsSerializablePtr<T> (),FChaosArchive &>::Type Chaos::operator <<(FChaosArchive & Ar,TArray<TArray<TSharedPtr<T,Mode>,TAllocator>,TAllocator2> & Array)
```

AST · строки 570–583

```
572 Объявляет — int32 ArrayNum = Array.Num();
573 Операция — Ar << ArrayNum
574 Вызывает Array.Reserve(ArrayNum)
575 Вызывает Array.SetNum(ArrayNum)
577 Цикл — for (int32 Idx = 0; Idx < ArrayNum; ++Idx)
579   Операция — Ar << Array[Idx]
582 Возвращает Ar
```

<a id="sym-1401959"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosArchive.h, строка 586 · function

```
TEnableIf<IsSerializablePtr<T> (),FChaosArchive &>::Type Chaos::operator <<(FChaosArchive & Ar,TArray<TSerializablePtr<T>,TAllocator> & Array)
```

AST · строки 586–598

```
588 Объявляет — int32 ArrayNum = Array.Num();
589 Операция — Ar << ArrayNum
590 Вызывает Array.SetNum(ArrayNum)
592 Цикл — for (int32 Idx = 0; Idx < ArrayNum; ++Idx)
594   Операция — Ar << Array[Idx]
597 Возвращает Ar
```

<a id="sym-1401960"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosArchive.h, строка 601 · function

```
TEnableIf<IsSerializablePtr<T> (),FChaosArchive &>::Type Chaos::operator <<(FChaosArchive & Ar,TArray<TArray<TSerializablePtr<T>,TAllocator>,TAllocator2> & Array)
```

AST · строки 601–614

```
603 Объявляет — int32 ArrayNum = Array.Num();
604 Операция — Ar << ArrayNum
605 Вызывает Array.Reserve(ArrayNum)
606 Вызывает Array.SetNum(ArrayNum)
608 Цикл — for (int32 Idx = 0; Idx < ArrayNum; ++Idx)
610   Операция — Ar << Array[Idx]
613 Возвращает Ar
```

<a id="sym-1401961"></a>

## Chaos::DebugDraw::FChaosDebugDrawColorsByState::FChaosDebugDrawColorsByState

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDraw.h, строка 30 · prototype

```
Chaos::DebugDraw::FChaosDebugDrawColorsByState::FChaosDebugDrawColorsByState(FColor InDynamicColor,FColor InSleepingColor,FColor InKinematicColor,FColor InStaticColor,FColor InDebrisColor=FColor::Green)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394689)

<a id="sym-1401962"></a>

## Chaos::DebugDraw::FChaosDebugDrawColorsByState::GetColorFromState

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDraw.h, строка 44 · prototype

```
FColor Chaos::DebugDraw::FChaosDebugDrawColorsByState::GetColorFromState(EObjectStateType State,bool bIsDebris=false) const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394690)

<a id="sym-1401963"></a>

## Chaos::DebugDraw::FChaosDebugDrawColorsByShapeType::FChaosDebugDrawColorsByShapeType

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDraw.h, строка 49 · prototype

```
Chaos::DebugDraw::FChaosDebugDrawColorsByShapeType::FChaosDebugDrawColorsByShapeType(FColor InSimpleTypeColor,FColor InConvexColor,FColor InHeightFieldColor,FColor InTriangleMeshColor,FColor InLevelSetColor)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394698)

<a id="sym-1401964"></a>

## Chaos::DebugDraw::FChaosDebugDrawColorsByShapeType::GetColorFromShapeType

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDraw.h, строка 64 · prototype

```
FColor Chaos::DebugDraw::FChaosDebugDrawColorsByShapeType::GetColorFromShapeType(EImplicitObjectType ShapeType) const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394699)

<a id="sym-1401965"></a>

## Chaos::DebugDraw::FChaosDebugDrawSettings::FChaosDebugDrawSettings

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDraw.h, строка 70 · function

```
Chaos::DebugDraw::FChaosDebugDrawSettings::FChaosDebugDrawSettings(FRealSingle InArrowSize,FRealSingle InBodyAxisLen,FRealSingle InContactLen,FRealSingle InContactWidth,FRealSingle InContactInfoWidth,FRealSingle InContactOwnerWidth,FRealSingle InConstraintAxisLen,FRealSingle InJointComSize,FRealSingle InLineThickness,FRealSingle InDrawScale,FRealSingle InFontHeight,FRealSingle InFontScale,FRealSingle InShapeThicknesScale,FRealSingle InPointSize,FRealSingle InVelScale,FRealSingle InAngVelScale,FRealSingle InImpulseScale,FRealSingle InPushOutScale,FRealSingle InInertiaScale,int32 InDrawPriority,bool bInShowSimpleCollision,bool bInShowComplexCollision,bool bInShowLevelSetCollision,const FChaosDebugDrawColorsByState & InShapesColorsPerState,const FChaosDebugDrawColorsByShapeType & InShapesColorsPerShapeType,const FChaosDebugDrawColorsByState & InBoundsColorsPerState,const FChaosDebugDrawColorsByShapeType & InBoundsColorsPerShapeType)
```

AST · строки 70–127

```
99 Инициализирует — : ArrowSize(InArrowSize) , BodyAxisLen(InBodyAxisLen) , ContactLen(InContactLen) , ContactWidth(InContactWidth) , ContactInfoWidth(InContactInfoWidth) , ContactOwnerWidth(InContactOwnerWidth) , ConstraintAxisLen(InConstraintAxisLen) , JointComSize(InJointComSize) , LineThickness(InLineThickness) , DrawScale(InDrawScale) , FontHeight(InFontHeight) , FontScale(InFontScale) , ShapeThicknesScale(InShapeThicknesScale) , PointSize(InPointSize) , VelScale(InVelScale) , AngVelScale(InAngVelScale) , ImpulseScale(InImpulseScale) , PushOutScale(InPushOutScale) , InertiaScale(InInertiaScale) , DrawPriority(InDrawPriority) , bShowSimpleCollision(bInShowSimpleCollision) , bShowComplexCollision(bInShowComplexCollision) , bShowLevelSetCollision(bInShowLevelSetCollision) , ShapesColorsPerState(InShapesColorsPerState) , ShapesColorsPerShapeType(InShapesColorsPerShapeType) , BoundsColorsPerState(InBoundsColorsPerState) , BoundsColorsPerShapeType(InBoundsColorsPerShapeType)
126 Пустое тело функции.
```

<a id="sym-1401966"></a>

## Chaos::DebugDraw::FChaosDebugDrawJointFeatures::FChaosDebugDrawJointFeatures

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDraw.h, строка 163 · function

```
Chaos::DebugDraw::FChaosDebugDrawJointFeatures::FChaosDebugDrawJointFeatures()
```

AST · строки 163–172

```
164 Инициализирует — : bCoMConnector(false) , bActorConnector(false) , bStretch(false) , bAxes(false) , bLevel(false) , bIndex(false) , bColor(false) , bIsland(false)
172 Пустое тело функции.
```

<a id="sym-1401967"></a>

## Chaos::DebugDraw::FChaosDebugDrawJointFeatures::MakeEmpty

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDraw.h, строка 174 · function

```
FChaosDebugDrawJointFeatures Chaos::DebugDraw::FChaosDebugDrawJointFeatures::MakeEmpty()
```

Возвращает результат FChaosDebugDrawJointFeatures без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–177

```
176 Возвращает FChaosDebugDrawJointFeatures()
```

<a id="sym-1401968"></a>

## Chaos::DebugDraw::FChaosDebugDrawJointFeatures::MakeDefault

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDraw.h, строка 179 · function

```
FChaosDebugDrawJointFeatures Chaos::DebugDraw::FChaosDebugDrawJointFeatures::MakeDefault()
```

AST · строки 179–185

```
181 Объявляет — FChaosDebugDrawJointFeatures Features = FChaosDebugDrawJointFeatures();
182 Записывает в Features.bActorConnector значение true
183 Записывает в Features.bStretch значение true
184 Возвращает Features
```

<a id="sym-1401969"></a>

## Chaos::DebugDraw::GetDefaultShapesColorsByState

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDraw.h, строка 197 · prototype

```
const FChaosDebugDrawColorsByState & Chaos::DebugDraw::GetDefaultShapesColorsByState()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394691)

<a id="sym-1401970"></a>

## Chaos::DebugDraw::GetDefaultBoundsColorsByState

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDraw.h, строка 198 · prototype

```
const FChaosDebugDrawColorsByState & Chaos::DebugDraw::GetDefaultBoundsColorsByState()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394692)

<a id="sym-1401971"></a>

## Chaos::DebugDraw::GetDefaultShapesColorsByShapeType

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDraw.h, строка 200 · prototype

```
const FChaosDebugDrawColorsByShapeType & Chaos::DebugDraw::GetDefaultShapesColorsByShapeType()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394700)

<a id="sym-1401972"></a>

## Chaos::DebugDraw::GetDefaultBoundsColorsByShapeType

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDraw.h, строка 201 · prototype

```
const FChaosDebugDrawColorsByShapeType & Chaos::DebugDraw::GetDefaultBoundsColorsByShapeType()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394701)

<a id="sym-1401973"></a>

## Chaos::DebugDraw::DrawParticleShapes

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDraw.h, строка 203 · prototype

```
void Chaos::DebugDraw::DrawParticleShapes(const FRigidTransform3 & SpaceTransform,const TParticleView<FGeometryParticles> & ParticlesView,FReal ColorScale,const FChaosDebugDrawSettings * Settings=nullptr)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394757)

<a id="sym-1401974"></a>

## Chaos::DebugDraw::DrawParticleShapes

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDraw.h, строка 204 · prototype

```
void Chaos::DebugDraw::DrawParticleShapes(const FRigidTransform3 & SpaceTransform,const TParticleView<FKinematicGeometryParticles> & ParticlesView,FReal ColorScale,const FChaosDebugDrawSettings * Settings=nullptr)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394758)

<a id="sym-1401975"></a>

## Chaos::DebugDraw::DrawParticleShapes

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDraw.h, строка 205 · prototype

```
void Chaos::DebugDraw::DrawParticleShapes(const FRigidTransform3 & SpaceTransform,const TParticleView<FPBDRigidParticles> & ParticlesView,FReal ColorScale,const FChaosDebugDrawSettings * Settings=nullptr)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394759)

<a id="sym-1401976"></a>

## Chaos::DebugDraw::DrawParticleShapes

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDraw.h, строка 206 · prototype

```
void Chaos::DebugDraw::DrawParticleShapes(const FRigidTransform3 & SpaceTransform,const FGeometryParticleHandle * Particle,const FRigidTransform3 & ParticleTransform,const FColor & Color,const FChaosDebugDrawSettings * Settings=nullptr)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394760)

<a id="sym-1401977"></a>

## Chaos::DebugDraw::DrawParticleShapes

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDraw.h, строка 207 · prototype

```
void Chaos::DebugDraw::DrawParticleShapes(const FRigidTransform3 & SpaceTransform,const FGeometryParticleHandle * Particle,const FColor & Color,const FChaosDebugDrawSettings * Settings=nullptr)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394761)

<a id="sym-1401978"></a>

## Chaos::DebugDraw::DrawParticleShapes

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDraw.h, строка 208 · prototype

```
void Chaos::DebugDraw::DrawParticleShapes(const FRigidTransform3 & SpaceTransform,const FGeometryParticle * Particle,const FColor & Color,const FChaosDebugDrawSettings * Settings=nullptr)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394762)

<a id="sym-1401979"></a>

## Chaos::DebugDraw::DrawParticleBVH

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDraw.h, строка 209 · prototype

```
void Chaos::DebugDraw::DrawParticleBVH(const FRigidTransform3 & SpaceTransform,const FGeometryParticleHandle * Particle,const FColor & Color,const FChaosDebugDrawSettings * Settings=nullptr)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394763)

<a id="sym-1401980"></a>

## Chaos::DebugDraw::DrawParticleBounds

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDraw.h, строка 210 · prototype

```
void Chaos::DebugDraw::DrawParticleBounds(const FRigidTransform3 & SpaceTransform,const TParticleView<FGeometryParticles> & ParticlesView,const FReal Dt,const FChaosDebugDrawSettings * Settings=nullptr)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394764)

<a id="sym-1401981"></a>

## Chaos::DebugDraw::DrawParticleBounds

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDraw.h, строка 211 · prototype

```
void Chaos::DebugDraw::DrawParticleBounds(const FRigidTransform3 & SpaceTransform,const TParticleView<FKinematicGeometryParticles> & ParticlesView,const FReal Dt,const FChaosDebugDrawSettings * Settings=nullptr)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394765)

<a id="sym-1401982"></a>

## Chaos::DebugDraw::DrawParticleBounds

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDraw.h, строка 212 · prototype

```
void Chaos::DebugDraw::DrawParticleBounds(const FRigidTransform3 & SpaceTransform,const TParticleView<FPBDRigidParticles> & ParticlesView,const FReal Dt,const FChaosDebugDrawSettings * Settings=nullptr)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394766)

<a id="sym-1401983"></a>

## Chaos::DebugDraw::DrawParticleTransforms

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDraw.h, строка 213 · prototype

```
void Chaos::DebugDraw::DrawParticleTransforms(const FRigidTransform3 & SpaceTransform,const TParticleView<FGeometryParticles> & ParticlesView,const FChaosDebugDrawSettings * Settings=nullptr)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394767)

<a id="sym-1401984"></a>

## Chaos::DebugDraw::DrawParticleTransforms

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDraw.h, строка 214 · prototype

```
void Chaos::DebugDraw::DrawParticleTransforms(const FRigidTransform3 & SpaceTransform,const TParticleView<FKinematicGeometryParticles> & ParticlesView,const FChaosDebugDrawSettings * Settings=nullptr)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394768)

<a id="sym-1401985"></a>

## Chaos::DebugDraw::DrawParticleTransforms

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDraw.h, строка 215 · prototype

```
void Chaos::DebugDraw::DrawParticleTransforms(const FRigidTransform3 & SpaceTransform,const TParticleView<FPBDRigidParticles> & ParticlesView,const FChaosDebugDrawSettings * Settings=nullptr)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394769)

<a id="sym-1401986"></a>

## Chaos::DebugDraw::DrawParticleCollisions

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDraw.h, строка 216 · prototype

```
void Chaos::DebugDraw::DrawParticleCollisions(const FRigidTransform3 & SpaceTransform,const FGeometryParticleHandle * Particle,const FPBDCollisionConstraints & Collisions,const FChaosDebugDrawSettings * Settings=nullptr)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394770)

<a id="sym-1401987"></a>

## Chaos::DebugDraw::DrawCollision

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDraw.h, строка 217 · prototype

```
void Chaos::DebugDraw::DrawCollision(const FRigidTransform3 & SpaceTransform,const FPBDCollisionConstraint & Collision,FRealSingle ColorScale,const FChaosDebugDrawSettings * Settings=nullptr)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394771)

<a id="sym-1401988"></a>

## Chaos::DebugDraw::DrawCollisions

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDraw.h, строка 218 · prototype

```
void Chaos::DebugDraw::DrawCollisions(const FRigidTransform3 & SpaceTransform,const FPBDCollisionConstraints & Collisions,FRealSingle ColorScale,const FChaosDebugDrawSettings * Settings=nullptr)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394772)

<a id="sym-1401989"></a>

## Chaos::DebugDraw::DrawCollisions

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDraw.h, строка 219 · prototype

```
void Chaos::DebugDraw::DrawCollisions(const FRigidTransform3 & SpaceTransform,const Private::FCollisionConstraintAllocator & CollisionAllocator,FRealSingle ColorScale,const FChaosDebugDrawSettings * Settings=nullptr)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394773)

<a id="sym-1401990"></a>

## Chaos::DebugDraw::DrawParticleMass

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDraw.h, строка 220 · prototype

```
void Chaos::DebugDraw::DrawParticleMass(const FRigidTransform3 & SpaceTransform,const TParticleView<FKinematicGeometryParticles> & ParticlesView,const FChaosDebugDrawSettings * Settings=nullptr)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394775)

<a id="sym-1401991"></a>

## Chaos::DebugDraw::DrawParticleMass

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDraw.h, строка 221 · prototype

```
void Chaos::DebugDraw::DrawParticleMass(const FRigidTransform3 & SpaceTransform,const TParticleView<FPBDRigidParticles> & ParticlesView,const FChaosDebugDrawSettings * Settings=nullptr)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394776)

<a id="sym-1401992"></a>

## Chaos::DebugDraw::DrawParticleDensity

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDraw.h, строка 222 · prototype

```
void Chaos::DebugDraw::DrawParticleDensity(const FRigidTransform3 & SpaceTransform,const TParticleView<FKinematicGeometryParticles> & ParticlesView,const FChaosDebugDrawSettings * Settings=nullptr)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394777)

<a id="sym-1401993"></a>

## Chaos::DebugDraw::DrawParticleDensity

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDraw.h, строка 223 · prototype

```
void Chaos::DebugDraw::DrawParticleDensity(const FRigidTransform3 & SpaceTransform,const TParticleView<FPBDRigidParticles> & ParticlesView,const FChaosDebugDrawSettings * Settings=nullptr)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394778)

<a id="sym-1401994"></a>

## Chaos::DebugDraw::DrawJointConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDraw.h, строка 224 · prototype

```
void Chaos::DebugDraw::DrawJointConstraints(const FRigidTransform3 & SpaceTransform,const TArray<FPBDJointConstraintHandle * > & ConstraintHandles,FRealSingle ColorScale,const FChaosDebugDrawJointFeatures & FeatureMask=FChaosDebugDrawJointFeatures::MakeDefault (),const FChaosDebugDrawSettings * Settings=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1401995"></a>

## Chaos::DebugDraw::DrawJointConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDraw.h, строка 225 · prototype

```
void Chaos::DebugDraw::DrawJointConstraints(const FRigidTransform3 & SpaceTransform,const FPBDJointConstraints & Constraints,FRealSingle ColorScale,const FChaosDebugDrawJointFeatures & FeatureMask=FChaosDebugDrawJointFeatures::MakeDefault (),const FChaosDebugDrawSettings * Settings=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1401996"></a>

## Chaos::DebugDraw::DrawCharacterGroundConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDraw.h, строка 226 · prototype

```
void Chaos::DebugDraw::DrawCharacterGroundConstraints(const FRigidTransform3 & SpaceTransform,const FCharacterGroundConstraintContainer & Constraints,const FChaosDebugDrawSettings * Settings=nullptr)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394792)

<a id="sym-1401997"></a>

## Chaos::DebugDraw::DrawShape

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDraw.h, строка 227 · prototype

```
void Chaos::DebugDraw::DrawShape(const FRigidTransform3 & ShapeTransform,const FImplicitObject * Implicit,const FPerShapeData * Shape,const FColor & Color,const float Duration,const FChaosDebugDrawSettings * Settings=nullptr)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394709)

<a id="sym-1401998"></a>

## Chaos::DebugDraw::DrawSimulationSpace

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDraw.h, строка 228 · prototype

```
void Chaos::DebugDraw::DrawSimulationSpace(const FTransform & SpaceTransform,const FSimulationSpace & SimSpace,const FChaosDebugDrawSettings * Settings=nullptr)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394781)

<a id="sym-1401999"></a>

## Chaos::DebugDraw::DrawConstraintGraph

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDraw.h, строка 229 · prototype

```
void Chaos::DebugDraw::DrawConstraintGraph(const FRigidTransform3 & ShapeTransform,const Private::FPBDIslandManager & Graph,const FChaosDebugDrawSettings * Settings=nullptr)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394782)

<a id="sym-1402000"></a>

## Chaos::DebugDraw::DrawConnectionGraph

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDraw.h, строка 230 · prototype

```
void Chaos::DebugDraw::DrawConnectionGraph(const FRigidClustering & Clustering,const FChaosDebugDrawSettings * Settings=nullptr)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394783)

