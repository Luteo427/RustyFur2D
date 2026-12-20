# Записи 229001–230000

[По модулям](README.md) · [Предыдущий том](symbols-0229.md) · [Следующий том](symbols-0231.md)

<a id="sym-229001"></a>

## FRigDynamicsSolver::AnyKinematicExceedsSpeed

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.h, строка 224 · prototype

```
bool FRigDynamicsSolver::AnyKinematicExceedsSpeed(float Threshold) const
```

[Разбор связанной реализации](symbols-0229.md#sym-228958)

Комментарий исходника

```
True if any particle with InvMass == 0 has Info.TargetVelocity.Size() > Threshold.
Short-circuits on first match. Caller should only invoke when Threshold > 0.
```

<a id="sym-229002"></a>

## FRigDynamicsSolver::AnyParticleExceedsDistanceFromOrigin

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.h, строка 228 · prototype

```
bool FRigDynamicsSolver::AnyParticleExceedsDistanceFromOrigin(float Threshold) const
```

[Разбор связанной реализации](symbols-0229.md#sym-228959)

Комментарий исходника

```
True if any particle's simulation-space distance from the origin exceeds Threshold.
Short-circuits on first match. Caller should only invoke when Threshold > 0.
```

<a id="sym-229003"></a>

## FRigDynamicsSolver::UpdateSimulationSpaceStateTransforms

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.h, строка 235 · prototype

```
void FRigDynamicsSolver::UpdateSimulationSpaceStateTransforms(const FRigVMExecuteContext & ExecuteContext,const URigHierarchy & Hierarchy,const FRigDynamicsSolverComponent & SolverComponent,float DeltaTime,FRigDynamicsSimulationSpaceState & OutState,bool bReset=false)
```

[Разбор связанной реализации](symbols-0229.md#sym-228964)

Комментарий исходника

```
Computes the component and simulation-space transforms from the solver settings and calls
OutState.Update(). When DeltaTime > 0, velocities and accelerations are derived from the
position change. When DeltaTime == 0, only the transforms are set. When bReset is true,
the state is fully reset (zeroing velocities/accelerations) - used after teleports or when
resuming from a pass-through that wasn't tracking.
```

<a id="sym-229004"></a>

## DrainLegacySimulationSpaceSettings

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolverComponent.cpp, строка 10 · prototype

```
void DrainLegacySimulationSpaceSettings(FArchive & Ar)
```

Комментарий исходника

```
Defined in RigDynamicsData.cpp - drains a pre-SimulationSpaceRegrouping
FRigDynamicsSimulationSpaceSettings record from the archive, discarding all values.
```

<a id="sym-229005"></a>

## FRigDynamicsSolverComponent::Serialize

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolverComponent.cpp, строка 13 · function

```
void FRigDynamicsSolverComponent::Serialize(FArchive & Ar)
```

AST · строки 13–56

```
15 Операция — Ar << Particles
16 Операция — Ar << Colliders
17 Если (Ar.CustomVer(FRigDynamicsObjectVersion::GUID) >= FRigDynamicsObjectVersion::Constraints)
19   Операция — Ar << Constraints
21 Если (Ar.CustomVer(FRigDynamicsObjectVersion::GUID) >= FRigDynamicsObjectVersion::ConeLimits)
23   Операция — Ar << ConeLimits
25 Операция — Ar << Settings
26 Если (Ar.CustomVer(FRigDynamicsObjectVersion::GUID) >= FRigDynamicsObjectVersion::SimulationSpaceRegrouping)
30   Операция — Ar << SpaceMotion
31   Операция — Ar << TeleportDetection
33 Иначе
38   Если (Ar.IsLoading())
40     Если (Ar.CustomVer(FRigDynamicsObjectVersion::GUID) >= FRigDynamicsObjectVersion::SimulationSpace)
42       Вызывает DrainLegacySimulationSpaceSettings(Ar)
44     Если (Ar.CustomVer(FRigDynamicsObjectVersion::GUID) >= FRigDynamicsObjectVersion::DragSettings)
46       Объявляет — FRigDynamicsSimulationDragSettings LegacyDragSettings;
47       Операция — Ar << LegacyDragSettings
52 Если (Ar.CustomVer(FRigDynamicsObjectVersion::GUID) >= FRigDynamicsObjectVersion::Confiners)
54   Операция — Ar << Confiners
```

<a id="sym-229006"></a>

## FRigDynamicsSolverComponent::Save

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolverComponent.cpp, строка 59 · function

```
void FRigDynamicsSolverComponent::Save(FArchive & Ar)
```

AST · строки 59–64

```
61 Вызывает Ar.UsingCustomVersion(FRigDynamicsObjectVersion::GUID)
62 Вызывает FRigBaseComponent::Save(Ar)
63 Вызывает Serialize(Ar)
```

<a id="sym-229007"></a>

## FRigDynamicsSolverComponent::Load

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolverComponent.cpp, строка 67 · function

```
void FRigDynamicsSolverComponent::Load(FArchive & Ar)
```

AST · строки 67–71

```
69 Вызывает FRigBaseComponent::Load(Ar)
70 Вызывает Serialize(Ar)
```

<a id="sym-229008"></a>

## FRigDynamicsSolverComponent::GetDynamicsSolver

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolverComponent.cpp, строка 74 · function

```
FRigDynamicsSolver * FRigDynamicsSolverComponent::GetDynamicsSolver() const
```

AST · строки 74–81

```
76 Если (!DynamicsSolverPtr.IsValid())
78   Записывает в DynamicsSolverPtr значение MakeShared<FRigDynamicsSolver>(TEXT("DynamicsSolver"))
80 Возвращает DynamicsSolverPtr.Get()
```

<a id="sym-229009"></a>

## FRigUnit_SpawnDynamicsSolver_Execute

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolverExecution.cpp, строка 85 · function

```
FRigUnit_SpawnDynamicsSolver_Execute()
```

AST · строки 85–115

```
87 Если (!ExecuteContext.Hierarchy)
89   Завершает вызов без значения
91 Если (ExecuteContext.GetEventName() != FRigUnit_PrepareForExecution::EventName)
93   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_ERROR(TEXT("SpawnDynamicsSolver can only be used during Setup"))
94   Завершает вызов без значения
97 Если (URigHierarchyController* Controller = ExecuteContext.Hierarchy->GetController())
99   Объявляет — FRigHierarchyControllerInstructionBracket InstructionBracket( Controller, ExecuteContext.GetInstructionIndex());
101   Записывает в DynamicsSolverComponentKey значение Controller->AddComponent( FRigDynamicsSolverComponent::StaticStruct(), SolverComponentName, Owner)
103   Если (DynamicsSolverComponentKey.IsValid())
105     Если (FRigDynamicsSolverComponent* Component = GetSolver(*ExecuteContext.Hierarchy, DynamicsSolverComponentKey))
108       Записывает в Component->Settings значение Settings
109       Вызывает ConvertLegacyDynamicsSimulationSpaceSettings( SimulationSpaceSettings, Component->SpaceMotion, Component->TeleportDetection)
111       Записывает в Component->SpaceMotion.Drag значение DragSettings
```

<a id="sym-229010"></a>

## FRigUnit_SpawnDynamicsSolver::GetUpgradeInfo

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolverExecution.cpp, строка 118 · function

```
FRigVMStructUpgradeInfo FRigUnit_SpawnDynamicsSolver::GetUpgradeInfo() const
```

AST · строки 118–160

```
120 Объявляет — FRigUnit_SpawnDynamicsSolver1 NewNode;
121 Записывает в NewNode.Owner значение Owner
122 Записывает в NewNode.SolverComponentName значение SolverComponentName
123 Записывает в NewNode.Settings значение Settings
124 Вызывает ConvertLegacyDynamicsSimulationSpaceSettings( SimulationSpaceSettings, NewNode.SpaceMotion, NewNode.TeleportDetection)
126 Записывает в NewNode.SpaceMotion.Drag значение DragSettings
128 Объявляет — FRigVMStructUpgradeInfo Info(*this, NewNode);
133 Вызывает Info.AddRemappedPin(TEXT("SimulationSpaceSettings.SpaceMovementAmount"), TEXT("SpaceMotion.InertialForces.Amount"))
134 Вызывает Info.AddRemappedPin(TEXT("SimulationSpaceSettings.VelocityScaleZ"), TEXT("SpaceMotion.VerticalMotionScale"))
135 Вызывает Info.AddRemappedPin(TEXT("SimulationSpaceSettings.bClampLinearVelocity"), TEXT("SpaceMotion.bClampLinearVelocity"))
136 Вызывает Info.AddRemappedPin(TEXT("SimulationSpaceSettings.MaxLinearVelocity"), TEXT("SpaceMotion.MaxLinearVelocity"))
137 Вызывает Info.AddRemappedPin(TEXT("SimulationSpaceSettings.bClampAngularVelocity"), TEXT("SpaceMotion.bClampAngularVelocity"))
138 Вызывает Info.AddRemappedPin(TEXT("SimulationSpaceSettings.MaxAngularVelocity"), TEXT("SpaceMotion.MaxAngularVelocity"))
139 Вызывает Info.AddRemappedPin(TEXT("SimulationSpaceSettings.bClampLinearAcceleration"), TEXT("SpaceMotion.bClampLinearAcceleration"))
140 Вызывает Info.AddRemappedPin(TEXT("SimulationSpaceSettings.MaxLinearAcceleration"), TEXT("SpaceMotion.MaxLinearAcceleration"))
141 Вызывает Info.AddRemappedPin(TEXT("SimulationSpaceSettings.bClampAngularAcceleration"), TEXT("SpaceMotion.bClampAngularAcceleration"))
142 Вызывает Info.AddRemappedPin(TEXT("SimulationSpaceSettings.MaxAngularAcceleration"), TEXT("SpaceMotion.MaxAngularAcceleration"))
143 Вызывает Info.AddRemappedPin(TEXT("SimulationSpaceSettings.bTeleportFromLinearAcceleration"), TEXT("TeleportDetection.bFromLinearAcceleration"))
144 Вызывает Info.AddRemappedPin(TEXT("SimulationSpaceSettings.LinearAccelerationThresholdForTeleport"), TEXT("TeleportDetection.LinearAccelerationThreshold"))
145 Вызывает Info.AddRemappedPin(TEXT("SimulationSpaceSettings.bTeleportFromAngularAcceleration"), TEXT("TeleportDetection.bFromAngularAcceleration"))
146 Вызывает Info.AddRemappedPin(TEXT("SimulationSpaceSettings.AngularAccelerationThresholdForTeleport"),TEXT("TeleportDetection.AngularAccelerationThreshold"))
147 Вызывает Info.AddRemappedPin(TEXT("SimulationSpaceSettings.bTeleportFromPositionChange"), TEXT("TeleportDetection.bFromPositionChange"))
148 Вызывает Info.AddRemappedPin(TEXT("SimulationSpaceSettings.PositionChangeThresholdForTeleport"), TEXT("TeleportDetection.PositionChangeThreshold"))
149 Вызывает Info.AddRemappedPin(TEXT("SimulationSpaceSettings.bTeleportFromOrientationChange"), TEXT("TeleportDetection.bFromOrientationChange"))
150 Вызывает Info.AddRemappedPin(TEXT("SimulationSpaceSettings.OrientationChangeThresholdForTeleport"), TEXT("TeleportDetection.OrientationChangeThreshold"))
153 Вызывает Info.AddRemappedPin(TEXT("DragSettings.LinearDragMultiplier"), TEXT("SpaceMotion.Drag.LinearDragMultiplier"))
154 Вызывает Info.AddRemappedPin(TEXT("DragSettings.AngularDragMultiplier"), TEXT("SpaceMotion.Drag.AngularDragMultiplier"))
155 Вызывает Info.AddRemappedPin(TEXT("DragSettings.ExternalLinearVelocity"), TEXT("SpaceMotion.Drag.ExternalLinearVelocity"))
156 Вызывает Info.AddRemappedPin(TEXT("DragSettings.ExternalAngularVelocity"), TEXT("SpaceMotion.Drag.ExternalAngularVelocity"))
157 Вызывает Info.AddRemappedPin(TEXT("DragSettings.ExternalTurbulenceVelocity"), TEXT("SpaceMotion.Drag.ExternalTurbulenceVelocity"))
159 Возвращает Info
```

<a id="sym-229011"></a>

## FRigUnit_SpawnDynamicsSolver1_Execute

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolverExecution.cpp, строка 163 · function

```
FRigUnit_SpawnDynamicsSolver1_Execute()
```

AST · строки 163–192

```
165 Если (!ExecuteContext.Hierarchy)
167   Завершает вызов без значения
169 Если (ExecuteContext.GetEventName() != FRigUnit_PrepareForExecution::EventName)
171   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_ERROR(TEXT("SpawnDynamicsSolver can only be used during Setup"))
172   Завершает вызов без значения
175 Если (URigHierarchyController* Controller = ExecuteContext.Hierarchy->GetController())
177   Объявляет — FRigHierarchyControllerInstructionBracket InstructionBracket( Controller, ExecuteContext.GetInstructionIndex());
179   Записывает в DynamicsSolverComponentKey значение Controller->AddComponent( FRigDynamicsSolverComponent::StaticStruct(), SolverComponentName, Owner)
181   Если (DynamicsSolverComponentKey.IsValid())
183     Если (FRigDynamicsSolverComponent* Component = GetSolver(*ExecuteContext.Hierarchy, DynamicsSolverComponentKey))
186       Записывает в Component->Settings значение Settings
187       Записывает в Component->SpaceMotion значение SpaceMotion
188       Записывает в Component->TeleportDetection значение TeleportDetection
```

<a id="sym-229012"></a>

## FRigUnit_GetDynamicsSolverExists_Execute

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolverExecution.cpp, строка 195 · function

```
FRigUnit_GetDynamicsSolverExists_Execute()
```

AST · строки 195–202

```
197 Если (!ExecuteContext.Hierarchy)
199   Завершает вызов без значения
201 Записывает в bExists значение GetSolver(*ExecuteContext.Hierarchy, DynamicsSolverComponentKey) != nullptr
```

<a id="sym-229013"></a>

## FRigUnit_InstantiateDynamics_Execute

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolverExecution.cpp, строка 205 · function

```
FRigUnit_InstantiateDynamics_Execute()
```

AST · строки 205–225

```
207 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
208 Вызывает SCOPED_NAMED_EVENT(RigDynamicsSolver_Instantiate, FColor::Yellow)
210 Если (!ExecuteContext.Hierarchy)
212   Завершает вызов без значения
214 Объявляет — URigHierarchy& Hierarchy = *ExecuteContext.Hierarchy;
216 Объявляет — const FRigDynamicsSolverComponent* SolverComponent = GetSolver(Hierarchy, DynamicsSolverComponentKey);
218 Если (SolverComponent)
220   Если (FRigDynamicsSolver* Solver = SolverComponent->GetDynamicsSolver())
222     Вызывает Solver->Instantiate(ExecuteContext, Hierarchy, *SolverComponent)
```

<a id="sym-229014"></a>

## FRigUnit_StepDynamicsSolver_Execute

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolverExecution.cpp, строка 228 · function

```
FRigUnit_StepDynamicsSolver_Execute()
```

AST · строки 228–279

```
230 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
231 Вызывает SCOPED_NAMED_EVENT(RigDynamicsSolver_StepSimulation, FColor::Yellow)
233 Если (!ExecuteContext.Hierarchy)
235   Завершает вызов без значения
237 Если (CVarControlRigDynamicsEnableStepSolver.GetValueOnAnyThread() <= 0)
239   Завершает вызов без значения
241 Объявляет — URigHierarchy& Hierarchy = *ExecuteContext.Hierarchy;
243 Объявляет — const FRigDynamicsSolverComponent* SolverComponent = GetSolver(Hierarchy, CachedSolverComponent);
245 Если (!SolverComponent || (SolverComponent->GetKey() != DynamicsSolverComponentKey))
247   Записывает в CachedSolverComponent значение FCachedRigComponent(DynamicsSolverComponentKey, &Hierarchy, true)
248   Записывает в SolverComponent значение GetSolver(Hierarchy, CachedSolverComponent)
251 Если (SolverComponent)
253   Если (UControlRig* ControlRig = Cast<UControlRig>(Hierarchy.GetOuter()))
257     Вызывает ControlRig->SetContainsSimulation()
259     Если (FRigDynamicsSolver* Solver = SolverComponent->GetDynamicsSolver())
261       Объявляет — const USceneComponent* OwningSceneComponent = ControlRig->GetOwningSceneComponent();
262       Объявляет — const AActor* OwningActorPtr = OwningSceneComponent ? OwningSceneComponent->GetOwner() : nullptr;
264       Вызывает Solver->StepSimulation( ExecuteContext, Hierarchy, *SolverComponent, OwningActorPtr, DeltaTimeOverride, SimulationSpaceDeltaTimeOverride, Alpha, bTrackVelocitiesDuringPassThrough)
268       Если (Alpha > 0.0f && CVarControlRigDynamicsAllowVisualization.GetValueOnAnyThread() != 0 && RigDynamicsShouldVisualize(VisualizationSettings))
272         Вызывает Solver->Draw( ExecuteContext.GetDrawInterface(), Hierarchy, ExecuteContext.GetWorld(), VisualizationSettings)
```

<a id="sym-229015"></a>

## FRigUnit_GetDynamicsSolverData_Execute

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolverExecution.cpp, строка 282 · function

```
FRigUnit_GetDynamicsSolverData_Execute()
```

AST · строки 282–306

```
284 Если (!ExecuteContext.Hierarchy)
286   Завершает вызов без значения
288 Если (const FRigDynamicsSolverComponent* SolverComponent = GetSolver(*ExecuteContext.Hierarchy, DynamicsSolverComponentKey))
291   Если (const FRigDynamicsSolver* Solver = SolverComponent->GetDynamicsSolver())
293     Объявляет — const FRigDynamicsSimulationSpaceState& State = Solver->GetSimulationSpaceState();
294     Записывает в SimulationSpaceLinearVelocity значение State.GetLinearVelocity()
297     Записывает в SimulationSpaceAngularVelocity значение FMath::RadiansToDegrees(State.GetAngularVelocity())
298     Записывает в SimulationSpaceLinearAcceleration значение State.GetLinearAcceleration()
299     Записывает в SimulationSpaceAngularAcceleration значение FMath::RadiansToDegrees(State.GetAngularAcceleration())
300     Записывает в bTeleportDetected значение State.WasTeleportDetectedInLastUpdate()
301     Записывает в bKinematicSpeedResetTriggered значение Solver->WasKinematicSpeedResetInLastStep()
302     Записывает в bPositionResetTriggered значение Solver->WasPositionResetInLastStep()
303     Записывает в bEvaluationIntervalResetTriggered значение Solver->WasEvaluationIntervalResetInLastStep()
```

<a id="sym-229016"></a>

## GetControlRigDynamicsShow

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver_Visualization.cpp, строка 60 · function

```
bool GetControlRigDynamicsShow(const bool SettingsValue,const TAutoConsoleVariable<int> & CVar)
```

AST · строки 60–64

```
62 Объявляет — const int32 ShowOverride = CVar.GetValueOnAnyThread();
63 Возвращает ShowOverride < 0 ? SettingsValue : (ShowOverride != 0)
```

<a id="sym-229017"></a>

## GetControlRigDynamicsParticleValueDisplay

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver_Visualization.cpp, строка 67 · function

```
ERigDynamicsParticleValueDisplay GetControlRigDynamicsParticleValueDisplay(ERigDynamicsParticleValueDisplay SettingsValue,const TAutoConsoleVariable<FString> & CVar)
```

AST · строки 67–78

```
70 Объявляет — const FString OverrideString = CVar.GetValueOnAnyThread();
71 Если (OverrideString.IsEmpty())
73   Возвращает SettingsValue
75 Объявляет — const UEnum* EnumPtr = StaticEnum<ERigDynamicsParticleValueDisplay>();
76 Объявляет — const int64 Value = EnumPtr ? EnumPtr->GetValueByNameString(OverrideString) : INDEX_NONE;
77 Возвращает Value == INDEX_NONE ? SettingsValue : static_cast<ERigDynamicsParticleValueDisplay>(Value)
```

<a id="sym-229018"></a>

## RigDynamicsShouldVisualize

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver_Visualization.cpp, строка 84 · function

```
bool RigDynamicsShouldVisualize(const FRigDynamicsVisualizationSettings & VisualizationSettings)
```

AST · строки 84–105

```
86 Возвращает GetControlRigDynamicsShow( VisualizationSettings.bShowParticles, CVarControlRigDynamicsShowParticlesOverride) || GetControlRigDynamicsShow( VisualizationSettings.bShowColliders, CVarControlRigDynamicsShowCollidersOverride) || GetControlRigDynamicsShow( VisualizationSettings.bShowConfiners, CVarControlRigDynamicsShowConfinersOverride) || GetControlRigDynamicsShow( VisualizationSettings.bShowSkeletalConstraints, CVarControlRigDynamicsShowSkeletalConstraintsOverride) || GetControlRigDynamicsShow( VisualizationSettings.bShowHardConstraints, CVarControlRigDynamicsShowHardConstraintsOverride) || GetControlRigDynamicsShow( VisualizationSettings.bShowSoftConstraints, CVarControlRigDynamicsShowSoftConstraintsOverride) || GetControlRigDynamicsShow( VisualizationSettings.bShowAngleLimits, CVarControlRigDynamicsShowAngleLimitsOverride) || GetControlRigDynamicsShow( VisualizationSettings.bShowConeLimits, CVarControlRigDynamicsShowConeLimitsOverride) || GetControlRigDynamicsParticleValueDisplay( VisualizationSettings.ParticleValueDisplay, CVarControlRigDynamicsParticleValueDisplayOverride) != ERigDynamicsParticleValueDisplay::None
```

<a id="sym-229019"></a>

## ShouldDrawForceFieldDebug

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver_Visualization.cpp, строка 108 · function

```
bool ShouldDrawForceFieldDebug(const bool SettingsValue)
```

Возвращает результат GetControlRigDynamicsShow с аргументами SettingsValue, CVarControlRigDynamicsShowForceFieldsOverride. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает GetControlRigDynamicsShow(SettingsValue, CVarControlRigDynamicsShowForceFieldsOverride)
```

<a id="sym-229020"></a>

## GetForceFieldDebugScale

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver_Visualization.cpp, строка 114 · function

```
float GetForceFieldDebugScale(const float SettingsValue)
```

AST · строки 114–118

```
116 Объявляет — const float Override = CVarControlRigDynamicsForceFieldDebugScaleOverride.GetValueOnAnyThread();
117 Возвращает Override < 0.0f ? SettingsValue : Override
```

<a id="sym-229021"></a>

## RigDynamicsSolverDraw::GetParticlePropertyValue

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver_Visualization.cpp, строка 141 · function

```
float RigDynamicsSolverDraw::GetParticlePropertyValue(const FRigDynamicsParticleProperties & Props,ERigDynamicsParticleValueDisplay Which)
```

AST · строки 141–158

```
144 Выбор ветви — switch (Which)
146   Ветка ERigDynamicsParticleValueDisplay::Radius
146     Возвращает Props.Radius
147   Ветка ERigDynamicsParticleValueDisplay::Mass
147     Возвращает Props.Mass
148   Ветка ERigDynamicsParticleValueDisplay::GravityMultiplier
148     Возвращает Props.GravityMultiplier
149   Ветка ERigDynamicsParticleValueDisplay::Strength
149     Возвращает Props.Strength
150   Ветка ERigDynamicsParticleValueDisplay::DampingRatio
150     Возвращает Props.DampingRatio
151   Ветка ERigDynamicsParticleValueDisplay::ExtraDamping
151     Возвращает Props.ExtraDamping
152   Ветка ERigDynamicsParticleValueDisplay::Damping
152     Возвращает Props.Damping
153   Ветка ERigDynamicsParticleValueDisplay::TargetMode
153     Возвращает Props.TargetMode
154   Ветка ERigDynamicsParticleValueDisplay::AngleLimit
154     Возвращает Props.AngleLimit
155   Ветка ERigDynamicsParticleValueDisplay::AngleLimitStrength
155     Возвращает Props.AngleLimitStrength
156   Ветка default
156     Возвращает 0.0f
```

<a id="sym-229022"></a>

## RigDynamicsSolverDraw::DrawDistanceConstraintLine

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver_Visualization.cpp, строка 167 · function

```
void RigDynamicsSolverDraw::DrawDistanceConstraintLine(FRigVMDrawInterface * DI,const FVector & PosA,const FVector & PosB,float TargetDistance,float Thickness)
```

AST · строки 167–200

```
170 Объявляет — const FVector Delta = PosB - PosA;
171 Объявляет — const float Current = Delta.Size();
173 Если (TargetDistance < KINDA_SMALL_NUMBER || Current < KINDA_SMALL_NUMBER || FMath::Abs(Current - TargetDistance) < KINDA_SMALL_NUMBER)
177   Вызывает DI->DrawLine(FTransform::Identity, PosA, PosB, ConstraintColor, Thickness)
178   Завершает вызов без значения
181 Объявляет — const FVector Dir = Delta / Current;
183 Если (Current > TargetDistance)
185   Объявляет — const FVector Mid = (PosA + PosB) * 0.5f;
186   Объявляет — const FVector HalfTargetOffset = Dir * (TargetDistance * 0.5f);
187   Объявляет — const FVector W1 = Mid - HalfTargetOffset;
188   Объявляет — const FVector W2 = Mid + HalfTargetOffset;
189   Вызывает DI->DrawLine(FTransform::Identity, PosA, W1, StretchColor, Thickness)
190   Вызывает DI->DrawLine(FTransform::Identity, W1, W2, ConstraintColor, Thickness)
191   Вызывает DI->DrawLine(FTransform::Identity, W2, PosB, StretchColor, Thickness)
193 Иначе
195   Объявляет — const FVector HalfOverhang = Dir * ((TargetDistance - Current) * 0.5f);
196   Вызывает DI->DrawLine(FTransform::Identity, PosA - HalfOverhang, PosA, CompressColor, Thickness)
197   Вызывает DI->DrawLine(FTransform::Identity, PosA, PosB, ConstraintColor, Thickness)
198   Вызывает DI->DrawLine(FTransform::Identity, PosB, PosB + HalfOverhang, CompressColor, Thickness)
```

<a id="sym-229023"></a>

## RigDynamicsSolverDraw::DrawConstraintSet

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver_Visualization.cpp, строка 204 · function

```
void RigDynamicsSolverDraw::DrawConstraintSet(FRigVMDrawInterface * DI,const RigParticleSimulation::FSimulationState & SimulationState,const FRigDynamicsSimulationSpaceState & SimulationSpaceState,const TArray<TInfo> & Infos,const TArray<TConstraint> & Constraints,const float Thickness)
```

AST · строки 204–222

```
212 Объявляет — const int32 NumConstraints = Constraints.Num();
213 Цикл — for (int32 Index = 0; Index < NumConstraints; ++Index)
215   Объявляет — const TInfo& Info = Infos[Index];
216   Объявляет — const FVector A = SimulationSpaceState.ConvertSimSpacePositionToComponentSpace( SimulationState.Particles[Info.ParentIndex].Position);
218   Объявляет — const FVector B = SimulationSpaceState.ConvertSimSpacePositionToComponentSpace( SimulationState.Particles[Info.ChildIndex].Position);
220   Вызывает DrawDistanceConstraintLine(DI, A, B, Constraints[Index].TargetDistance, Thickness)
```

<a id="sym-229024"></a>

## RigDynamicsSolverDraw::DrawAngleLimit

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver_Visualization.cpp, строка 231 · function

```
void RigDynamicsSolverDraw::DrawAngleLimit(FRigVMDrawInterface * DI,const FVector & ParentPos,const FVector & ChildPos,const FVector & TargetDir,const float CosAngleLimit,const float SinAngleLimit,const float Thickness,const int32 NumSides,const FLinearColor & InsideColor,const FLinearColor & OutsideColor)
```

AST · строки 231–288

```
243 Объявляет — const FVector Bone = ChildPos - ParentPos;
244 Объявляет — const float BoneLength = Bone.Size();
245 Если (BoneLength < KINDA_SMALL_NUMBER)
247   Завершает вызов без значения
250 Объявляет — const FVector CurrentDir = Bone / BoneLength;
251 Объявляет — const bool bInside = FVector::DotProduct(CurrentDir, TargetDir) >= CosAngleLimit;
252 Объявляет — const FLinearColor& Color = bInside ? InsideColor : OutsideColor;
255 Объявляет — const FVector UpGuess = (FMath::Abs(TargetDir.Z) < 0.9f) ? FVector(0.0f, 0.0f, 1.0f) : FVector(1.0f, 0.0f, 0.0f);
257 Объявляет — const FVector Perp1 = FVector::CrossProduct(TargetDir, UpGuess).GetSafeNormal();
258 Объявляет — const FVector Perp2 = FVector::CrossProduct(TargetDir, Perp1);
262 Объявляет — const FVector MouthCenter = ParentPos + TargetDir * (BoneLength * CosAngleLimit);
263 Объявляет — const float MouthRadius = BoneLength * SinAngleLimit;
265 Объявляет — TArray<FVector, TInlineAllocator<32>> MouthPoints;
266 Вызывает MouthPoints.Reserve(NumSides)
267 Цикл — for (int32 I = 0; I < NumSides; ++I)
269   Объявляет — const float T = (2.0f * PI * I) / NumSides;
270   Объявляет — const FVector Offset = (Perp1 * FMath::Cos(T) + Perp2 * FMath::Sin(T)) * MouthRadius;
271   Вызывает MouthPoints.Add(MouthCenter + Offset)
275 Цикл — for (int32 I = 0; I < NumSides; ++I)
277   Объявляет — const int32 J = (I + 1) % NumSides;
278   Вызывает DI->DrawLine(FTransform::Identity, MouthPoints[I], MouthPoints[J], Color, Thickness)
282 Объявляет — const int32 NumRadialLines = FMath::Min(NumSides, 8);
283 Цикл — for (int32 I = 0; I < NumRadialLines; ++I)
285   Объявляет — const int32 Idx = (I * NumSides) / NumRadialLines;
286   Вызывает DI->DrawLine(FTransform::Identity, ParentPos, MouthPoints[Idx], Color, Thickness)
```

<a id="sym-229025"></a>

## FRigDynamicsSolver::Draw

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver_Visualization.cpp, строка 292 · function

```
void FRigDynamicsSolver::Draw(FRigVMDrawInterface * DI,const URigHierarchy & Hierarchy,const UWorld * DebugWorld,const FRigDynamicsVisualizationSettings & VisualizationSettings) const
```

AST · строки 292–552

```
298 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RigDynamics_Draw)
300 Если (!DI)
302   Завершает вызов без значения
305 Объявляет — const bool bShowParticles = GetControlRigDynamicsShow( VisualizationSettings.bShowParticles, CVarControlRigDynamicsShowParticlesOverride);
307 Объявляет — const bool bShowColliders = GetControlRigDynamicsShow( VisualizationSettings.bShowColliders, CVarControlRigDynamicsShowCollidersOverride);
309 Объявляет — const bool bShowConfiners = GetControlRigDynamicsShow( VisualizationSettings.bShowConfiners, CVarControlRigDynamicsShowConfinersOverride);
311 Объявляет — const bool bShowSkeletalConstraints = GetControlRigDynamicsShow( VisualizationSettings.bShowSkeletalConstraints, CVarControlRigDynamicsShowSkeletalConstraintsOverride);
313 Объявляет — const bool bShowHardConstraints = GetControlRigDynamicsShow( VisualizationSettings.bShowHardConstraints, CVarControlRigDynamicsShowHardConstraintsOverride);
315 Объявляет — const bool bShowSoftConstraints = GetControlRigDynamicsShow( VisualizationSettings.bShowSoftConstraints, CVarControlRigDynamicsShowSoftConstraintsOverride);
317 Объявляет — const bool bShowAngleLimits = GetControlRigDynamicsShow( VisualizationSettings.bShowAngleLimits, CVarControlRigDynamicsShowAngleLimitsOverride);
319 Объявляет — const bool bShowConeLimits = GetControlRigDynamicsShow( VisualizationSettings.bShowConeLimits, CVarControlRigDynamicsShowConeLimitsOverride);
321 Объявляет — const ERigDynamicsParticleValueDisplay EffectiveValueDisplay = GetControlRigDynamicsParticleValueDisplay( VisualizationSettings.ParticleValueDisplay, CVarControlRigDynamicsParticleValueDisplayOverride);
326 Если (bShowColliders)
328   Перебор — for (const RigParticleSimulation::FShapeCollection& Collider : SimulationState.Colliders)
330     Перебор — for (const RigParticleSimulation::FPlaneShape& PlaneShape : Collider.PlaneShapes)
332       Если (GEngine && GEngine->ConstraintLimitMaterialPrismatic)
334         Вызывает DI->DrawPlane( SimulationSpaceState.ConvertSimSpaceTransformToComponentSpace(PlaneShape.TM * Collider.TM), FVector2D(PlaneShape.Extents * 0.5f), RigDynamicsSolverDraw::ColliderColor, true, RigDynamicsSolverDraw::ColliderColor, GEngine->ConstraintLimitMaterialPrismatic->GetRenderProxy())
341     Перебор — for (const RigParticleSimulation::FBoxShape& BoxShape : Collider.BoxShapes)
343       Вызывает DI->DrawBox( SimulationSpaceState.ConvertSimSpaceTransformToComponentSpace(BoxShape.TM * Collider.TM), FTransform(FQuat::Identity, FVector::ZeroVector, FVector(BoxShape.Extents)), RigDynamicsSolverDraw::ColliderColor, VisualizationSettings.LineThickness)
348     Перебор — for (const RigParticleSimulation::FCapsuleShape& CapsuleShape : Collider.CapsuleShapes)
350       Объявляет — const FTransform ShapeTM = SimulationSpaceState.ConvertSimSpaceTransformToComponentSpace(CapsuleShape.TM * Collider.TM);
352       Если (CapsuleShape.Length < KINDA_SMALL_NUMBER)
354         Вызывает DI->DrawSphere(ShapeTM, FTransform(), CapsuleShape.Radius, RigDynamicsSolverDraw::ColliderColor, VisualizationSettings.LineThickness, VisualizationSettings.ShapeDetail)
358       Иначе
360         Вызывает DI->DrawCapsule(ShapeTM, FTransform(), CapsuleShape.Radius, CapsuleShape.Length, RigDynamicsSolverDraw::ColliderColor, VisualizationSettings.LineThickness, VisualizationSettings.ShapeDetail)
370 Если (bShowConfiners)
372   Перебор — for (const RigParticleSimulation::FShapeCollection& Confiner : SimulationState.Confiners)
374     Перебор — for (const RigParticleSimulation::FPlaneShape& PlaneShape : Confiner.PlaneShapes)
376       Если (GEngine && GEngine->ConstraintLimitMaterialPrismatic)
378         Вызывает DI->DrawPlane( SimulationSpaceState.ConvertSimSpaceTransformToComponentSpace(PlaneShape.TM * Confiner.TM), FVector2D(PlaneShape.Extents * 0.5f), RigDynamicsSolverDraw::ConfinerColor, true, RigDynamicsSolverDraw::ConfinerColor, GEngine->ConstraintLimitMaterialPrismatic->GetRenderProxy())
385     Перебор — for (const RigParticleSimulation::FBoxShape& BoxShape : Confiner.BoxShapes)
387       Вызывает DI->DrawBox( SimulationSpaceState.ConvertSimSpaceTransformToComponentSpace(BoxShape.TM * Confiner.TM), FTransform(FQuat::Identity, FVector::ZeroVector, FVector(BoxShape.Extents)), RigDynamicsSolverDraw::ConfinerColor, VisualizationSettings.LineThickness)
392     Перебор — for (const RigParticleSimulation::FCapsuleShape& CapsuleShape : Confiner.CapsuleShapes)
394       Объявляет — const FTransform ShapeTM = SimulationSpaceState.ConvertSimSpaceTransformToComponentSpace(CapsuleShape.TM * Confiner.TM);
396       Если (CapsuleShape.Length < KINDA_SMALL_NUMBER)
398         Вызывает DI->DrawSphere(ShapeTM, FTransform(), CapsuleShape.Radius, RigDynamicsSolverDraw::ConfinerColor, VisualizationSettings.LineThickness, VisualizationSettings.ShapeDetail)
402       Иначе
404         Вызывает DI->DrawCapsule(ShapeTM, FTransform(), CapsuleShape.Radius, CapsuleShape.Length, RigDynamicsSolverDraw::ConfinerColor, VisualizationSettings.LineThickness, VisualizationSettings.ShapeDetail)
413 Если (bShowSkeletalConstraints)
415   Вызывает RigDynamicsSolverDraw::DrawConstraintSet( DI, SimulationState, SimulationSpaceState, SimulationState.SkeletalConstraintInfos, SimulationState.SkeletalConstraints, VisualizationSettings.LineThickness)
419 Если (bShowHardConstraints)
421   Вызывает RigDynamicsSolverDraw::DrawConstraintSet( DI, SimulationState, SimulationSpaceState, SimulationState.HardDistanceConstraintInfos, SimulationState.HardDistanceConstraints, VisualizationSettings.LineThickness)
425 Если (bShowSoftConstraints)
427   Вызывает RigDynamicsSolverDraw::DrawConstraintSet( DI, SimulationState, SimulationSpaceState, SimulationState.SoftDistanceConstraintInfos, SimulationState.SoftDistanceConstraints, VisualizationSettings.LineThickness)
432 Если (bShowAngleLimits)
434   Объявляет — const int32 NumParticles = SimulationState.Particles.Num();
435   Цикл — for (int32 Index = 0; Index < NumParticles; ++Index)
437     Объявляет — const RigParticleSimulation::FParticleInfo& Info = SimulationState.ParticleInfos[Index];
438     Если (Info.ParentParticleIndex == INDEX_NONE)
440       Переходит к следующей итерации — continue;
443     Объявляет — const RigParticleSimulation::FParticleTarget& Target = SimulationState.ParticleTargets[Index];
444     Если (Target.AngleLimitCompliance <= 0.0f)
446       Переходит к следующей итерации — continue;
449     Объявляет — const RigParticleSimulation::FSimVector& SimParent = SimulationState.Particles[Info.ParentParticleIndex].Position;
451     Объявляет — const FVector ParentPos = SimulationSpaceState.ConvertSimSpacePositionToComponentSpace(SimParent);
452     Объявляет — const FVector ChildPos = SimulationSpaceState.ConvertSimSpacePositionToComponentSpace( SimulationState.Particles[Index].Position);
457     Объявляет — const FVector ParentPlusDirCS = SimulationSpaceState.ConvertSimSpacePositionToComponentSpace( SimParent + Target.TargetDirectionFromParent);
459     Объявляет — const FVector TargetDirCS = (ParentPlusDirCS - ParentPos).GetSafeNormal();
461     Вызывает RigDynamicsSolverDraw::DrawAngleLimit( DI, ParentPos, ChildPos, TargetDirCS, Target.CosAngleLimit, Target.SinAngleLimit, VisualizationSettings.LineThickness, VisualizationSettings.ShapeDetail, RigDynamicsSolverDraw::AngleLimitInsideColor, RigDynamicsSolverDraw::AngleLimitOutsideColor)
471 Если (bShowConeLimits)
473   Объявляет — const int32 NumConeLimits = SimulationState.ConeLimits.Num();
474   Цикл — for (int32 Index = 0; Index < NumConeLimits; ++Index)
476     Объявляет — const RigParticleSimulation::FConeLimitInfo& Info = SimulationState.ConeLimitInfos[Index];
477     Объявляет — const RigParticleSimulation::FConeLimit& ConeLimit = SimulationState.ConeLimits[Index];
479     Объявляет — const RigParticleSimulation::FSimVector& SimGrandparent = SimulationState.Particles[Info.GrandparentIndex].Position;
481     Объявляет — const RigParticleSimulation::FSimVector& SimParent = SimulationState.Particles[Info.ParentIndex].Position;
484     Объявляет — const FVector GrandparentPos = SimulationSpaceState.ConvertSimSpacePositionToComponentSpace(SimGrandparent);
486     Объявляет — const FVector ParentPos = SimulationSpaceState.ConvertSimSpacePositionToComponentSpace(SimParent);
488     Объявляет — const FVector ChildPos = SimulationSpaceState.ConvertSimSpacePositionToComponentSpace( SimulationState.Particles[Info.ChildIndex].Position);
491     Объявляет — const FVector IncomingBone = ParentPos - GrandparentPos;
492     Объявляет — const float IncomingLen = IncomingBone.Size();
493     Если (IncomingLen < KINDA_SMALL_NUMBER)
495       Переходит к следующей итерации — continue;
497     Объявляет — const FVector TargetDirCS = IncomingBone / IncomingLen;
499     Объявляет — const float CosAngle = FMath::Cos(ConeLimit.Angle);
500     Объявляет — const float SinAngle = FMath::Sin(ConeLimit.Angle);
502     Вызывает RigDynamicsSolverDraw::DrawAngleLimit( DI, ParentPos, ChildPos, TargetDirCS, CosAngle, SinAngle, VisualizationSettings.LineThickness, VisualizationSettings.ShapeDetail, RigDynamicsSolverDraw::ConeLimitInsideColor, RigDynamicsSolverDraw::ConeLimitOutsideColor)
509 Если (bShowParticles)
511   Объявляет — const int32 NumParticles = SimulationState.Particles.Num();
512   Цикл — for (int32 Index = 0; Index != NumParticles; ++Index)
514     Объявляет — const RigParticleSimulation::FParticle& Particle = SimulationState.Particles[Index];
515     Объявляет — const RigParticleSimulation::FParticleCollider& ParticleCollider = SimulationState.ParticleColliders[Index];
517     Объявляет — FTransform ParticleComponentTM = Hierarchy.GetGlobalTransform( ParticleOwnerComponents[Index].GetElementKey());
519     Вызывает ParticleComponentTM.SetTranslation( SimulationSpaceState.ConvertSimSpacePositionToComponentSpace(Particle.Position))
522     Вызывает DI->DrawSphere( ParticleComponentTM, FTransform(), ParticleCollider.Radius, Particle.InvMass != 0.0f ? RigDynamicsSolverDraw::SimulatedParticleColor : RigDynamicsSolverDraw::KinematicParticleColor, VisualizationSettings.LineThickness, VisualizationSettings.ShapeDetail)
529 Если (EffectiveValueDisplay != ERigDynamicsParticleValueDisplay::None)
531   Объявляет — const int32 NumParticles = SimulationState.Particles.Num();
532   Цикл — for (int32 Index = 0; Index != NumParticles; ++Index)
534     Объявляет — const FRigDynamicsParticleComponent* ParticleComponent = GetParticle(Hierarchy, ParticleOwnerComponents[Index].GetComponentKey());
536     Если (!ParticleComponent)
538       Переходит к следующей итерации — continue;
541     Объявляет — const float Value = RigDynamicsSolverDraw::GetParticlePropertyValue( ParticleComponent->ParticleProperties, EffectiveValueDisplay);
544     Объявляет — const RigParticleSimulation::FParticle& Particle = SimulationState.Particles[Index];
545     Объявляет — const FVector ComponentSpacePos = SimulationSpaceState.ConvertSimSpacePositionToComponentSpace(Particle.Position);
548     Вызывает DI->DrawText( FTransform::Identity, ComponentSpacePos, FString::Printf(TEXT("%.2f"), Value), FLinearColor::White)
```

<a id="sym-229026"></a>

## DrawForceFieldEllipsoid

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver_Visualization.cpp, строка 555 · function

```
void DrawForceFieldEllipsoid(FRigVMDrawInterface * DI,const FTransform & Pose,const FVector & Radii,float Thickness,int32 Detail)
```

AST · строки 555–599

```
559 Если (!DI || CVarControlRigDynamicsAllowVisualization.GetValueOnAnyThread() == 0)
561   Завершает вызов без значения
564 Объявляет — const int32 NumSides = FMath::Max(Detail, 6);
565 Объявляет — const float StepAngle = TWO_PI / static_cast<float>(NumSides);
567 Объявляет — TArray<FVector, TInlineAllocator<32>> Points;
568 Вызывает Points.Reserve(NumSides + 1)
571 Вызывает Points.Reset()
572 Цикл — for (int32 i = 0; i <= NumSides; ++i)
574   Объявляет — const float Theta = StepAngle * i;
575   Объявляет — const FVector LocalP(Radii.X * FMath::Cos(Theta), Radii.Y * FMath::Sin(Theta), 0.0);
576   Вызывает Points.Add(Pose.TransformPositionNoScale(LocalP))
578 Вызывает DI->DrawLineStrip(FTransform::Identity, Points, RigDynamicsSolverDraw::ForceFieldColor, Thickness)
581 Вызывает Points.Reset()
582 Цикл — for (int32 i = 0; i <= NumSides; ++i)
584   Объявляет — const float Theta = StepAngle * i;
585   Объявляет — const FVector LocalP(0.0, Radii.Y * FMath::Cos(Theta), Radii.Z * FMath::Sin(Theta));
586   Вызывает Points.Add(Pose.TransformPositionNoScale(LocalP))
588 Вызывает DI->DrawLineStrip(FTransform::Identity, Points, RigDynamicsSolverDraw::ForceFieldColor, Thickness)
591 Вызывает Points.Reset()
592 Цикл — for (int32 i = 0; i <= NumSides; ++i)
594   Объявляет — const float Theta = StepAngle * i;
595   Объявляет — const FVector LocalP(Radii.X * FMath::Cos(Theta), 0.0, Radii.Z * FMath::Sin(Theta));
596   Вызывает Points.Add(Pose.TransformPositionNoScale(LocalP))
598 Вызывает DI->DrawLineStrip(FTransform::Identity, Points, RigDynamicsSolverDraw::ForceFieldColor, Thickness)
```

<a id="sym-229027"></a>

## DrawForceFieldArrow

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver_Visualization.cpp, строка 602 · function

```
void DrawForceFieldArrow(FRigVMDrawInterface * DI,const FVector & Origin,const FVector & Vector,float Thickness)
```

AST · строки 602–627

```
606 Если (!DI || CVarControlRigDynamicsAllowVisualization.GetValueOnAnyThread() == 0)
608   Завершает вызов без значения
611 Объявляет — const float Length = static_cast<float>(Vector.Size());
612 Если (Length < KINDA_SMALL_NUMBER)
614   Завершает вызов без значения
620 Объявляет — const FVector Dir = Vector / Length;
621 Объявляет — const FVector UpGuess = (FMath::Abs(Dir.Z) < 0.9f) ? FVector(0.0, 0.0, 1.0) : FVector(1.0, 0.0, 0.0);
622 Объявляет — const FVector PerpUnit = FVector::CrossProduct(Dir, UpGuess).GetSafeNormal();
623 Объявляет — const FVector Side = PerpUnit * (Length * 0.15f);
625 Объявляет — const FTransform WorldOffset(FQuat::Identity, Origin);
626 Вызывает DI->DrawArrow(WorldOffset, Vector, Side, RigDynamicsSolverDraw::ForceFieldColor, Thickness)
```

<a id="sym-229028"></a>

## RigParticleSimulation::GetSafeNormalFast

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigParticleSimulation.cpp, строка 17 · function

```
FSimVector RigParticleSimulation::GetSafeNormalFast(const FSimVector & V)
```

AST · строки 17–21

```
19 Объявляет — const FSimScalar SquareSum = V.SizeSquared();
20 Возвращает (SquareSum < UE_SMALL_NUMBER) ? FSimVector::ZeroVector : V * FMath::InvSqrt(SquareSum)
```

<a id="sym-229029"></a>

## RigParticleSimulation::StepParticleDynamic

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigParticleSimulation.cpp, строка 24 · function

```
void RigParticleSimulation::StepParticleDynamic(FParticle & Particle,const FParticleInfo & Info,const float InDeltaTime,const float InDtRatio,const float InStepAlpha,const FSimVector & InGravity,const FSimulationSpaceMotion & SimulationSpaceMotion)
```

AST · строки 24–116

```
33 Вызывает check(Particle.InvMass != 0.0f)
35 Записывает в Particle.TargetPosition значение FMath::Lerp(Info.PreviousTargetPosition, Info.TargetPosition, InStepAlpha)
36 Записывает в Particle.TargetVelocity значение FMath::Lerp(Info.PreviousTargetVelocity, Info.TargetVelocity, InStepAlpha)
45 Объявляет — FSimVector Acceleration = InGravity + Info.ExternalForce * Particle.InvMass;
49 Объявляет — const float InertialForceAmount = SimulationSpaceMotion.InertialForceAmount;
50 Если (InertialForceAmount > KINDA_SMALL_NUMBER)
52   Объявляет — const FSimVector R = Particle.Position;
53   Объявляет — const FSimVector& W = SimulationSpaceMotion.AngularVelocity;
55   Объявляет — FSimVector PseudoAccel = FSimVector::ZeroVector;
57   Если (SimulationSpaceMotion.bAccelerationsValid)
60     Обновляет PseudoAccel операцией -= с SimulationSpaceMotion.LinearAcceleration * SimulationSpaceMotion.LinearEulerAmount
62     Обновляет PseudoAccel операцией -= с FSimVector::CrossProduct(SimulationSpaceMotion.AngularAcceleration, R) * SimulationSpaceMotion.AngularEulerAmount
66   Объявляет — const FSimVector WxR = FSimVector::CrossProduct(W, R);
67   Обновляет PseudoAccel операцией -= с FSimVector::CrossProduct(W, WxR) * SimulationSpaceMotion.CentrifugalAmount
70   Объявляет — const FSimVector V = (Particle.Position - Particle.PrevPosition) / InDeltaTime;
71   Обновляет PseudoAccel операцией -= с (2.0f * SimulationSpaceMotion.CoriolisAmount) * FSimVector::CrossProduct(W, V)
73   Обновляет Acceleration операцией += с PseudoAccel * InertialForceAmount
76 Объявляет — const FSimVector OldPosition = Particle.Position;
77 Обновляет Particle.Position операцией += с (Particle.Position - Particle.PrevPosition) * InDtRatio + Acceleration * FMath::Square(InDeltaTime)
79 Записывает в Particle.PrevPosition значение OldPosition
88 Объявляет — const float EffectiveDamping = Info.Damping + SimulationSpaceMotion.AdditionalDamping;
89 Если (EffectiveDamping > KINDA_SMALL_NUMBER)
91   Объявляет — const FSimVector R = Particle.Position;
99   Объявляет — const FSimVector WxR = FSimVector::CrossProduct(SimulationSpaceMotion.AngularVelocity, R);
100   Объявляет — const FSimVector ExtWxR = FSimVector::CrossProduct(SimulationSpaceMotion.ExternalAngularVelocity, R);
102   Объявляет — const FSimVector EtherVel = -SimulationSpaceMotion.LinearVelocity * SimulationSpaceMotion.LinearDragMultiplier - WxR * SimulationSpaceMotion.AngularDragMultiplier + SimulationSpaceMotion.ExternalLinearVelocity + ExtWxR;
108   Объявляет — const float Exponent = Info.bScaleDampingByInverseMass ? EffectiveDamping * Particle.InvMass * InDeltaTime : EffectiveDamping * InDeltaTime;
110   Объявляет — const float DampingRate = 1.0f - FMath::Exp(-Exponent);
112   Объявляет — const FSimVector CurrentVel = (Particle.Position - Particle.PrevPosition) / InDeltaTime;
113   Объявляет — const FSimVector NewVel = FMath::Lerp(CurrentVel, EtherVel, DampingRate);
114   Записывает в Particle.PrevPosition значение Particle.Position - NewVel * InDeltaTime
```

<a id="sym-229030"></a>

## RigParticleSimulation::StepParticleKinematic

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigParticleSimulation.cpp, строка 119 · function

```
void RigParticleSimulation::StepParticleKinematic(FParticle & Particle,const FParticleInfo & Info,const float InDeltaTime,const float InStepAlpha)
```

AST · строки 119–133

```
125 Вызывает check(Particle.InvMass == 0.0f)
127 Записывает в Particle.TargetPosition значение FMath::Lerp(Info.PreviousTargetPosition, Info.TargetPosition, InStepAlpha)
128 Записывает в Particle.TargetVelocity значение FMath::Lerp(Info.PreviousTargetVelocity, Info.TargetVelocity, InStepAlpha)
131 Записывает в Particle.Position значение Particle.TargetPosition
132 Записывает в Particle.PrevPosition значение Particle.Position - Particle.TargetVelocity * InDeltaTime
```

<a id="sym-229031"></a>

## RigParticleSimulation::StepParticleTarget

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigParticleSimulation.cpp, строка 136 · function

```
void RigParticleSimulation::StepParticleTarget(FParticleTarget & ParticleTarget,const float InStepAlpha,const FSimVector & InPrevTargetDirectionFromParent,const FSimVector & InTargetDirectionFromParent)
```

AST · строки 136–147

```
141 Объявляет — const FSimVector InterpDir = FMath::Lerp(InPrevTargetDirectionFromParent, InTargetDirectionFromParent, InStepAlpha);
143 Объявляет — const FSimScalar InterpLen = InterpDir.Size();
144 Записывает в ParticleTarget.TargetDirectionFromParent значение (InterpLen > KINDA_SMALL_NUMBER) ? InterpDir * (1.0f / InterpLen) : FSimVector::ZeroVector
146 Записывает в ParticleTarget.Lambda значение FSimVector::ZeroVector
```

<a id="sym-229032"></a>

## RigParticleSimulation::StepSoftDistanceConstraint

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigParticleSimulation.cpp, строка 150 · function

```
void RigParticleSimulation::StepSoftDistanceConstraint(FSoftDistanceConstraint & Constraint)
```

Выполняет присваивание Constraint.Lambda из 0.0f. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 150–153

```
152 Записывает в Constraint.Lambda значение 0.0f
```

<a id="sym-229033"></a>

## RigParticleSimulation::StepConeLimit

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigParticleSimulation.cpp, строка 156 · function

```
void RigParticleSimulation::StepConeLimit(FConeLimit & ConeLimit)
```

Выполняет присваивание ConeLimit.Lambda из 0.0f. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 156–159

```
158 Записывает в ConeLimit.Lambda значение 0.0f
```

<a id="sym-229034"></a>

## RigParticleSimulation::StepShapeCollection

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigParticleSimulation.cpp, строка 162 · function

```
void RigParticleSimulation::StepShapeCollection(FShapeCollection & Collider,const float StepAlpha)
```

Передаёт управление Collider.TM.Blend с аргументами Collider.PreviousTM, Collider.TargetTM, StepAlpha. Сам вызов записан как отдельная инструкция.

AST · строки 162–165

```
164 Вызывает Collider.TM.Blend(Collider.PreviousTM, Collider.TargetTM, StepAlpha)
```

<a id="sym-229035"></a>

## RigParticleSimulation::SolveTargetConstraint

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigParticleSimulation.cpp, строка 168 · function

```
void RigParticleSimulation::SolveTargetConstraint(FParticle & Particle,FParticleTarget & ParticleTarget,FParticle * ParentParticlePtr,const bool bOnlyMoveChild,const float DeltaTime,const float InvDeltaTime)
```

AST · строки 168–243

```
177 Вызывает check(Particle.InvMass > 0.0f)
181 Объявляет — const float Alpha = ParentParticlePtr ? ParticleTarget.TargetMode : 0.0f;
184 Объявляет — const FSimVector C_sim = Particle.Position - Particle.TargetPosition;
187 Объявляет — FSimVector C_dir = FSimVector::ZeroVector;
188 Если (Alpha > KINDA_SMALL_NUMBER && ParentParticlePtr)
190   Объявляет — const FSimVector Delta = Particle.Position - ParentParticlePtr->Position;
191   Объявляет — const FSimScalar DeltaLen = Delta.Size();
192   Если (DeltaLen > KINDA_SMALL_NUMBER && !ParticleTarget.TargetDirectionFromParent.IsNearlyZero(KINDA_SMALL_NUMBER))
195     Записывает в C_dir значение Delta - ParticleTarget.TargetDirectionFromParent * DeltaLen
200 Объявляет — const FSimVector C = FMath::Lerp(C_sim, C_dir, Alpha);
203 Объявляет — const float ParentInvMass = ParentParticlePtr ? ParentParticlePtr->InvMass : 0.0f;
204 Объявляет — const float InvMassForDenom = bOnlyMoveChild ? Particle.InvMass : (Particle.InvMass + Alpha * Alpha * ParentInvMass);
208 Объявляет — const FSimVector ChildVel = (Particle.Position - Particle.PrevPosition) * InvDeltaTime;
209 Объявляет — FSimVector CurrentVelocity = ChildVel;
210 Если (Alpha > KINDA_SMALL_NUMBER && ParentParticlePtr)
212   Объявляет — const FSimVector ParentVel = (ParentParticlePtr->Position - ParentParticlePtr->PrevPosition) * InvDeltaTime;
214   Обновляет CurrentVelocity операцией -= с Alpha * ParentVel
217 Объявляет — FSimVector RefVelocity = Particle.TargetVelocity * ParticleTarget.TargetVelocityInfluence;
218 Если (Alpha > KINDA_SMALL_NUMBER && ParentParticlePtr)
220   Обновляет RefVelocity операцией -= с Alpha * ParentParticlePtr->TargetVelocity * ParticleTarget.TargetVelocityInfluence
224 Объявляет — const float A = ParticleTarget.Compliance * FMath::Square(InvDeltaTime);
226 Объявляет — const float G = ParticleTarget.Compliance * ParticleTarget.Damping * InvDeltaTime;
228 Объявляет — const FSimVector RelVelocity = CurrentVelocity - RefVelocity;
231 Объявляет — const float Denom = (1.0f + G) * InvMassForDenom + A;
232 Объявляет — const FSimVector DeltaLambda = (-C - A * ParticleTarget.Lambda - G * RelVelocity * DeltaTime) / Denom;
235 Обновляет ParticleTarget.Lambda операцией += с DeltaLambda
236 Обновляет Particle.Position операцией += с DeltaLambda * Particle.InvMass
239 Если (Alpha > KINDA_SMALL_NUMBER && ParentParticlePtr && !bOnlyMoveChild)
241   Обновляет ParentParticlePtr->Position операцией -= с Alpha * DeltaLambda * ParentParticlePtr->InvMass
```

<a id="sym-229036"></a>

## RigParticleSimulation::SolveTargetAngleConstraint

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigParticleSimulation.cpp, строка 250 · function

```
void RigParticleSimulation::SolveTargetAngleConstraint(FParticle & Particle,const FParticleTarget & ParticleTarget,FParticle * ParentParticlePtr,const bool bOnlyMoveChild,const float InvDeltaTime)
```

AST · строки 250–329

```
257 Если (ParticleTarget.AngleLimitCompliance <= 0.0f || !ParentParticlePtr)
259   Завершает вызов без значения
262 Если (ParticleTarget.TargetDirectionFromParent.IsNearlyZero(KINDA_SMALL_NUMBER))
264   Завершает вызов без значения
267 Объявляет — const FSimVector Delta = Particle.Position - ParentParticlePtr->Position;
268 Объявляет — const FSimScalar DeltaLen = Delta.Size();
269 Если (DeltaLen < KINDA_SMALL_NUMBER)
271   Завершает вызов без значения
274 Объявляет — const FSimVector CurrentDir = Delta * (1.0f / DeltaLen);
275 Объявляет — const FSimVector& TargetDir = ParticleTarget.TargetDirectionFromParent;
277 Объявляет — const FSimScalar CosTheta = FMath::Clamp( FSimVector::DotProduct(CurrentDir, TargetDir), FSimScalar(-1.0f + KINDA_SMALL_NUMBER), FSimScalar(1.0f - KINDA_SMALL_NUMBER));
282 Если (CosTheta >= ParticleTarget.CosAngleLimit)
284   Завершает вызов без значения
288 Объявляет — FSimVector Axis = FSimVector::CrossProduct(CurrentDir, TargetDir);
289 Объявляет — const FSimScalar AxisLen = Axis.Size();
290 Если (AxisLen < KINDA_SMALL_NUMBER)
292   Завершает вызов без значения
294 Обновляет Axis операцией *= с (1.0f / AxisLen)
303 Объявляет — const FSimScalar SinTheta = FMath::Sqrt(1.0f - CosTheta * CosTheta);
304 Объявляет — const FSimScalar CosExcess = CosTheta * ParticleTarget.CosAngleLimit + SinTheta * ParticleTarget.SinAngleLimit;
305 Объявляет — const FSimScalar SinExcess = SinTheta * ParticleTarget.CosAngleLimit - CosTheta * ParticleTarget.SinAngleLimit;
306 Объявляет — const FSimVector NewDelta = Delta * CosExcess + FSimVector::CrossProduct(Axis, Delta) * SinExcess;
311 Объявляет — const float InvMassSum = Particle.InvMass + (bOnlyMoveChild ? 0.0f : ParentParticlePtr->InvMass);
313 Объявляет — const float A = ParticleTarget.AngleLimitCompliance * FMath::Square(InvDeltaTime);
314 Объявляет — const float Alpha = InvMassSum / (InvMassSum + A);
315 Объявляет — const FSimVector Correction = (NewDelta - Delta) * Alpha;
317 Если (bOnlyMoveChild)
319   Обновляет Particle.Position операцией += с Correction
321 Иначе
323   Если (InvMassSum > KINDA_SMALL_NUMBER)
325     Обновляет Particle.Position операцией += с Correction * (Particle.InvMass / InvMassSum)
326     Обновляет ParentParticlePtr->Position операцией -= с Correction * (ParentParticlePtr->InvMass / InvMassSum)
```

<a id="sym-229037"></a>

## RigParticleSimulation::SolveHardDistanceConstraint

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigParticleSimulation.cpp, строка 332 · function

```
void RigParticleSimulation::SolveHardDistanceConstraint(const FHardDistanceConstraint & Constraint,FParticle & ParentParticle,FParticle & ChildParticle,const bool bOnlyMoveChild)
```

AST · строки 332–378

```
338 Если (bOnlyMoveChild)
340   Если (ChildParticle.InvMass == 0)
342     Завершает вызов без значения
345   Объявляет — const FSimVector Delta = ChildParticle.Position - ParentParticle.Position;
346   Объявляет — const FSimScalar DeltaLen = Delta.Size();
347   Если (DeltaLen < KINDA_SMALL_NUMBER)
349     Завершает вызов без значения
352   Объявляет — const FSimVector N = Delta * (1.0f / DeltaLen);
353   Обновляет ChildParticle.Position операцией += с N * (Constraint.TargetDistance - DeltaLen)
355 Иначе
357   Объявляет — const FSimVector Delta = ChildParticle.Position - ParentParticle.Position;
358   Объявляет — const FSimScalar DeltaLen = Delta.Size();
359   Если (DeltaLen < KINDA_SMALL_NUMBER)
361     Завершает вызов без значения
364   Объявляет — const float InvMassParent = ParentParticle.InvMass;
365   Объявляет — const float InvMassChild = ChildParticle.InvMass;
366   Объявляет — const float InvMassSum = InvMassParent + InvMassChild;
367   Если (InvMassSum == 0)
369     Завершает вызов без значения
372   Объявляет — const FSimVector N = Delta * (1.0f / DeltaLen);
373   Объявляет — const FSimVector Correction = N * ((Constraint.TargetDistance - DeltaLen) / InvMassSum);
375   Обновляет ParentParticle.Position операцией -= с Correction * InvMassParent
376   Обновляет ChildParticle.Position операцией += с Correction * InvMassChild
```

<a id="sym-229038"></a>

## RigParticleSimulation::SolveSoftDistanceConstraint

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigParticleSimulation.cpp, строка 381 · function

```
void RigParticleSimulation::SolveSoftDistanceConstraint(FSoftDistanceConstraint & Constraint,FParticle & ParentParticle,FParticle & ChildParticle,const float DeltaTime,const float InvDeltaTime)
```

AST · строки 381–429

```
388 Объявляет — const float InvMassParent = ParentParticle.InvMass;
389 Объявляет — const float InvMassChild = ChildParticle.InvMass;
390 Объявляет — const float InvMassSum = InvMassParent + InvMassChild;
391 Если (InvMassSum == 0)
393   Завершает вызов без значения
396 Объявляет — const FSimVector Delta = ChildParticle.Position - ParentParticle.Position;
397 Объявляет — const FSimScalar DeltaLen = Delta.Size();
398 Если (DeltaLen < KINDA_SMALL_NUMBER)
400   Завершает вызов без значения
403 Объявляет — const FSimVector N = Delta * (1.0f / DeltaLen);
404 Объявляет — const FSimScalar C = DeltaLen - Constraint.TargetDistance;
407 Объявляет — const float A = Constraint.Compliance * FMath::Square(InvDeltaTime);
410 Объявляет — const float G = Constraint.Compliance * Constraint.Damping * InvDeltaTime;
413 Объявляет — const FSimVector RelVelocity = (ChildParticle.Position - ChildParticle.PrevPosition - ParentParticle.Position + ParentParticle.PrevPosition) * InvDeltaTime;
416 Объявляет — const FSimScalar dCdt = N.Dot(RelVelocity);
419 Объявляет — const FSimScalar Num = -C - A * Constraint.Lambda - G * dCdt * DeltaTime;
420 Объявляет — const float Denom = (1.0f + G) * InvMassSum + A;
421 Объявляет — const FSimScalar DeltaLambda = Num / Denom;
423 Обновляет Constraint.Lambda операцией += с DeltaLambda
426 Объявляет — FSimVector Correction = N * DeltaLambda;
427 Обновляет ParentParticle.Position операцией -= с Correction * InvMassParent
428 Обновляет ChildParticle.Position операцией += с Correction * InvMassChild
```

<a id="sym-229039"></a>

## RigParticleSimulation::SolveConeLimit

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigParticleSimulation.cpp, строка 436 · function

```
void RigParticleSimulation::SolveConeLimit(FConeLimit & ConeLimit,FParticle & GrandparentParticle,FParticle & ParentParticle,FParticle & ChildParticle,const float DeltaTime,const float InvDeltaTime)
```

AST · строки 436–527

```
444 Объявляет — const float InvMassG = GrandparentParticle.InvMass;
445 Объявляет — const float InvMassP = ParentParticle.InvMass;
446 Объявляет — const float InvMassK = ChildParticle.InvMass;
448 Если (InvMassG + InvMassP + InvMassK < KINDA_SMALL_NUMBER)
450   Завершает вызов без значения
454 Объявляет — const FSimVector D1 = ParentParticle.Position - GrandparentParticle.Position;
455 Объявляет — const FSimVector D2 = ChildParticle.Position - ParentParticle.Position;
456 Объявляет — const FSimScalar R1 = D1.Size();
457 Объявляет — const FSimScalar R2 = D2.Size();
459 Если (R1 < KINDA_SMALL_NUMBER || R2 < KINDA_SMALL_NUMBER)
461   Завершает вызов без значения
464 Объявляет — const FSimVector N1 = D1 * (1.0f / R1);
465 Объявляет — const FSimVector N2 = D2 * (1.0f / R2);
467 Объявляет — const FSimScalar CosTheta = FMath::Clamp( FSimVector::DotProduct(N1, N2), FSimScalar(-1.0f + KINDA_SMALL_NUMBER), FSimScalar(1.0f - KINDA_SMALL_NUMBER));
470 Объявляет — const FSimScalar SinTheta = FMath::Sqrt(1.0f - CosTheta * CosTheta);
472 Если (SinTheta < KINDA_SMALL_NUMBER)
474   Завершает вызов без значения
477 Объявляет — const FSimScalar Theta = FMath::Acos(CosTheta);
478 Объявляет — const FSimScalar C = Theta - ConeLimit.Angle;
480 Если (C <= 0.0f)
482   Завершает вызов без значения
485 Объявляет — const FSimScalar InvSinTheta = 1.0f / SinTheta;
489 Объявляет — const FSimVector GradG = (N2 - CosTheta * N1) * (InvSinTheta / R1);
490 Объявляет — const FSimVector GradK = -(N1 - CosTheta * N2) * (InvSinTheta / R2);
491 Объявляет — const FSimVector GradP = -(GradG + GradK);
494 Объявляет — const FSimScalar W = InvMassG * GradG.SizeSquared() + InvMassP * GradP.SizeSquared() + InvMassK * GradK.SizeSquared();
498 Если (W < KINDA_SMALL_NUMBER)
500   Завершает вызов без значения
505 Объявляет — const float A = ConeLimit.Compliance * FMath::Square(InvDeltaTime);
507 Объявляет — const float G = ConeLimit.Compliance * ConeLimit.Damping * InvDeltaTime;
510 Объявляет — const FSimVector VelG = (GrandparentParticle.Position - GrandparentParticle.PrevPosition) * InvDeltaTime;
511 Объявляет — const FSimVector VelP = (ParentParticle.Position - ParentParticle.PrevPosition) * InvDeltaTime;
512 Объявляет — const FSimVector VelK = (ChildParticle.Position - ChildParticle.PrevPosition) * InvDeltaTime;
513 Объявляет — const FSimScalar dCdt = FSimVector::DotProduct(GradG, VelG) + FSimVector::DotProduct(GradP, VelP) + FSimVector::DotProduct(GradK, VelK);
517 Объявляет — const FSimScalar Num = -C - A * ConeLimit.Lambda - G * dCdt * DeltaTime;
518 Объявляет — const FSimScalar Denom = (1.0f + G) * W + A;
519 Объявляет — const FSimScalar DeltaLambda = Num / Denom;
521 Обновляет ConeLimit.Lambda операцией += с DeltaLambda
524 Обновляет GrandparentParticle.Position операцией += с GradG * (InvMassG * DeltaLambda)
525 Обновляет ParentParticle.Position операцией += с GradP * (InvMassP * DeltaLambda)
526 Обновляет ChildParticle.Position операцией += с GradK * (InvMassK * DeltaLambda)
```

<a id="sym-229040"></a>

## RigParticleSimulation::SolveContactConstraint

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigParticleSimulation.cpp, строка 531 · function

```
void RigParticleSimulation::SolveContactConstraint(const FBoxShape & BoxShape,const FSimTransform & ColliderTM,FParticle & Particle,const FParticleCollider & ParticleCollider)
```

AST · строки 531–610

```
537 Объявляет — const FSimTransform TM = BoxShape.TM * ColliderTM;
539 Объявляет — const FSimVector HalfExtents = BoxShape.Extents * 0.5f;
540 Объявляет — const FSimVector LocalPos = TM.InverseTransformPositionNoScale(Particle.Position);
543 Объявляет — const float DPosX = HalfExtents.X - LocalPos.X;
544 Объявляет — const float DNegX = HalfExtents.X + LocalPos.X;
545 Объявляет — const float DPosY = HalfExtents.Y - LocalPos.Y;
546 Объявляет — const float DNegY = HalfExtents.Y + LocalPos.Y;
547 Объявляет — const float DPosZ = HalfExtents.Z - LocalPos.Z;
548 Объявляет — const float DNegZ = HalfExtents.Z + LocalPos.Z;
550 Объявляет — FSimVector N;
551 Объявляет — float C;
553 Если (DPosX >= 0.0f && DNegX >= 0.0f && DPosY >= 0.0f && DNegY >= 0.0f && DPosZ >= 0.0f && DNegZ >= 0.0f)
558   Объявляет — float MinDist = DPosX;
559   Объявляет — FSimVector LocalNormal(1.0f, 0.0f, 0.0f);
561   Если (DNegX < MinDist)
562     Записывает в MinDist значение DNegX
563     Записывает в LocalNormal значение FSimVector(-1.0f, 0.0f, 0.0f)
565   Если (DPosY < MinDist)
567     Записывает в MinDist значение DPosY
568     Записывает в LocalNormal значение FSimVector(0.0f, 1.0f, 0.0f)
570   Если (DNegY < MinDist)
572     Записывает в MinDist значение DNegY
573     Записывает в LocalNormal значение FSimVector(0.0f, -1.0f, 0.0f)
575   Если (DPosZ < MinDist)
577     Записывает в MinDist значение DPosZ
578     Записывает в LocalNormal значение FSimVector(0.0f, 0.0f, 1.0f)
580   Если (DNegZ < MinDist)
582     Записывает в MinDist значение DNegZ
583     Записывает в LocalNormal значение FSimVector(0.0f, 0.0f, -1.0f)
586   Записывает в N значение TM.TransformVectorNoScale(LocalNormal)
587   Записывает в C значение MinDist + ParticleCollider.Radius
589 Иначе
592   Объявляет — const FSimVector ClampedPos( FMath::Clamp(LocalPos.X, -HalfExtents.X, HalfExtents.X), FMath::Clamp(LocalPos.Y, -HalfExtents.Y, HalfExtents.Y), FMath::Clamp(LocalPos.Z, -HalfExtents.Z, HalfExtents.Z));
596   Объявляет — const FSimVector ClosestPoint = TM.TransformPositionNoScale(ClampedPos);
597   Объявляет — const FSimVector Delta = Particle.Position - ClosestPoint;
598   Объявляет — const FSimScalar DeltaLenSq = Delta.SizeSquared();
599   Если (DeltaLenSq > FMath::Square(ParticleCollider.Radius) || DeltaLenSq < KINDA_SMALL_NUMBER)
601     Завершает вызов без значения
604   Объявляет — const FSimScalar DeltaLen = FMath::Sqrt(DeltaLenSq);
605   Записывает в N значение Delta * (1.0f / DeltaLen)
606   Записывает в C значение ParticleCollider.Radius - DeltaLen
609 Обновляет Particle.Position операцией += с N * C
```

<a id="sym-229041"></a>

## RigParticleSimulation::SolveContactConstraint

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigParticleSimulation.cpp, строка 614 · function

```
void RigParticleSimulation::SolveContactConstraint(const FCapsuleShape & CapsuleShape,const FSimTransform & ColliderTM,FParticle & Particle,const FParticleCollider & ParticleCollider)
```

AST · строки 614–658

```
620 Объявляет — const FSimTransform TM = CapsuleShape.TM * ColliderTM;
622 Объявляет — const float MinDistance = CapsuleShape.Radius + ParticleCollider.Radius;
623 Если (MinDistance <= 0.0f)
625   Завершает вызов без значения
628 Объявляет — FSimVector SegmentPoint;
629 Если (CapsuleShape.Length < KINDA_SMALL_NUMBER)
631   Записывает в SegmentPoint значение TM.GetLocation()
633 Иначе
636   Объявляет — const FSimVector SegA = TM.TransformPositionNoScale(FSimVector(0, 0, -CapsuleShape.Length * 0.5f));
637   Объявляет — const FSimVector SegB = TM.TransformPositionNoScale(FSimVector(0, 0, CapsuleShape.Length * 0.5f));
638   Объявляет — const FSimVector Seg = SegB - SegA;
639   Объявляет — const float T = FMath::Clamp( FSimVector::DotProduct(Particle.Position - SegA, Seg) / FMath::Max(FSimVector::DotProduct(Seg, Seg), KINDA_SMALL_NUMBER), 0.0f, 1.0f);
643   Записывает в SegmentPoint значение SegA + T * Seg
646 Объявляет — const FSimVector Delta = Particle.Position - SegmentPoint;
647 Объявляет — const FSimScalar DeltaLenSq = Delta.SizeSquared();
648 Если (DeltaLenSq > FMath::Square(MinDistance) || DeltaLenSq < KINDA_SMALL_NUMBER)
650   Завершает вызов без значения
653 Объявляет — const FSimScalar DeltaLen = FMath::Sqrt(DeltaLenSq);
654 Объявляет — const FSimVector N = Delta * (1.0f / DeltaLen);
655 Объявляет — const FSimScalar C = MinDistance - DeltaLen;
657 Обновляет Particle.Position операцией += с N * C
```

<a id="sym-229042"></a>

## RigParticleSimulation::SolveContactConstraint

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigParticleSimulation.cpp, строка 662 · function

```
void RigParticleSimulation::SolveContactConstraint(const FPlaneShape & PlaneShape,const FSimTransform & ColliderTM,FParticle & Particle,const FParticleCollider & ParticleCollider)
```

AST · строки 662–691

```
668 Объявляет — const FSimTransform TM = PlaneShape.TM * ColliderTM;
670 Объявляет — const FSimVector LocalPos = TM.InverseTransformPositionNoScale(Particle.Position);
673 Объявляет — const float SignedDist = LocalPos.Z;
674 Если (SignedDist >= ParticleCollider.Radius)
676   Завершает вызов без значения
680 Объявляет — const FSimVector2D HalfExtent = PlaneShape.Extents * 0.5f;
681 Если (FMath::Abs(LocalPos.X) > HalfExtent.X || FMath::Abs(LocalPos.Y) > HalfExtent.Y)
683   Завершает вызов без значения
687 Объявляет — const FSimVector N = TM.TransformVectorNoScale(FSimVector(0, 0, 1));
688 Объявляет — const float C = ParticleCollider.Radius - SignedDist;
690 Обновляет Particle.Position операцией += с N * C
```

<a id="sym-229043"></a>

## RigParticleSimulation::SolveColliderContacts

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigParticleSimulation.cpp, строка 694 · function

```
void RigParticleSimulation::SolveColliderContacts(FParticle & Particle,const FParticleCollider & ParticleCollider,const FParticleNoCollision & ParticleNoCollision,TArrayView<const FShapeCollection> Colliders)
```

AST · строки 694–731

```
700 Если (Particle.InvMass == 0.0f || !ParticleCollider.bCollideWithColliders)
702   Завершает вызов без значения
708 Объявляет — const int32 NumColliders = Colliders.Num();
709 Цикл — for (int32 ColliderIndex = 0; ColliderIndex < NumColliders; ++ColliderIndex)
711   Если (ParticleNoCollision.NoCollisionColliderIndices[ColliderIndex])
713     Переходит к следующей итерации — continue;
716   Объявляет — const FShapeCollection& Collider = Colliders[ColliderIndex];
718   Перебор — for (const FBoxShape& BoxShape : Collider.BoxShapes)
720     Вызывает SolveContactConstraint(BoxShape, Collider.TM, Particle, ParticleCollider)
722   Перебор — for (const FCapsuleShape& CapsuleShape : Collider.CapsuleShapes)
724     Вызывает SolveContactConstraint(CapsuleShape, Collider.TM, Particle, ParticleCollider)
726   Перебор — for (const FPlaneShape& PlaneShape : Collider.PlaneShapes)
728     Вызывает SolveContactConstraint(PlaneShape, Collider.TM, Particle, ParticleCollider)
```

<a id="sym-229044"></a>

## RigParticleSimulation::ComputeConfinerPenetration

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigParticleSimulation.cpp, строка 737 · function

```
bool RigParticleSimulation::ComputeConfinerPenetration(const FBoxShape & BoxShape,const FSimTransform & ConfinerTM,const FParticle & Particle,FSimVector & OutInwardNormal,FSimScalar & OutPenetration)
```

AST · строки 737–772

```
744 Объявляет — const FSimTransform TM = BoxShape.TM * ConfinerTM;
745 Объявляет — const FSimVector HalfExtents = BoxShape.Extents * 0.5f;
746 Объявляет — const FSimVector LocalPos = TM.InverseTransformPositionNoScale(Particle.Position);
749 Если (FMath::Abs(LocalPos.X) <= HalfExtents.X && FMath::Abs(LocalPos.Y) <= HalfExtents.Y && FMath::Abs(LocalPos.Z) <= HalfExtents.Z)
753   Возвращает false
757 Объявляет — const FSimVector ClampedPos( FMath::Clamp(LocalPos.X, -HalfExtents.X, HalfExtents.X), FMath::Clamp(LocalPos.Y, -HalfExtents.Y, HalfExtents.Y), FMath::Clamp(LocalPos.Z, -HalfExtents.Z, HalfExtents.Z));
761 Объявляет — const FSimVector ClosestPoint = TM.TransformPositionNoScale(ClampedPos);
762 Объявляет — const FSimVector Delta = ClosestPoint - Particle.Position;
763 Объявляет — const FSimScalar DeltaLenSq = Delta.SizeSquared();
764 Если (DeltaLenSq < KINDA_SMALL_NUMBER)
766   Возвращает false
768 Объявляет — const FSimScalar DeltaLen = FMath::Sqrt(DeltaLenSq);
769 Записывает в OutInwardNormal значение Delta * (1.0f / DeltaLen)
770 Записывает в OutPenetration значение DeltaLen
771 Возвращает true
```

<a id="sym-229045"></a>

## RigParticleSimulation::ComputeConfinerPenetration

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigParticleSimulation.cpp, строка 777 · function

```
bool RigParticleSimulation::ComputeConfinerPenetration(const FCapsuleShape & CapsuleShape,const FSimTransform & ConfinerTM,const FParticle & Particle,FSimVector & OutInwardNormal,FSimScalar & OutPenetration)
```

AST · строки 777–814

```
784 Объявляет — const FSimTransform TM = CapsuleShape.TM * ConfinerTM;
786 Объявляет — FSimVector SegmentPoint;
787 Если (CapsuleShape.Length < KINDA_SMALL_NUMBER)
789   Записывает в SegmentPoint значение TM.GetLocation()
791 Иначе
793   Объявляет — const FSimVector SegA = TM.TransformPositionNoScale(FSimVector(0, 0, -CapsuleShape.Length * 0.5f));
794   Объявляет — const FSimVector SegB = TM.TransformPositionNoScale(FSimVector(0, 0, CapsuleShape.Length * 0.5f));
795   Объявляет — const FSimVector Seg = SegB - SegA;
796   Объявляет — const float T = FMath::Clamp( FSimVector::DotProduct(Particle.Position - SegA, Seg) / FMath::Max(FSimVector::DotProduct(Seg, Seg), KINDA_SMALL_NUMBER), 0.0f, 1.0f);
800   Записывает в SegmentPoint значение SegA + T * Seg
803 Объявляет — const FSimVector Delta = SegmentPoint - Particle.Position;
804 Объявляет — const FSimScalar DeltaLenSq = Delta.SizeSquared();
805 Объявляет — const FSimScalar MaxSq = FSimScalar(CapsuleShape.Radius) * FSimScalar(CapsuleShape.Radius);
806 Если (DeltaLenSq <= MaxSq)
808   Возвращает false
810 Объявляет — const FSimScalar DeltaLen = FMath::Sqrt(DeltaLenSq);
811 Записывает в OutInwardNormal значение Delta * (1.0f / DeltaLen)
812 Записывает в OutPenetration значение DeltaLen - FSimScalar(CapsuleShape.Radius)
813 Возвращает true
```

<a id="sym-229046"></a>

## RigParticleSimulation::ComputeConfinerPenetration

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigParticleSimulation.cpp, строка 820 · function

```
bool RigParticleSimulation::ComputeConfinerPenetration(const FPlaneShape & PlaneShape,const FSimTransform & ConfinerTM,const FParticle & Particle,FSimVector & OutInwardNormal,FSimScalar & OutPenetration)
```

AST · строки 820–840

```
827 Объявляет — const FSimTransform TM = PlaneShape.TM * ConfinerTM;
828 Объявляет — const FSimVector LocalPos = TM.InverseTransformPositionNoScale(Particle.Position);
831 Объявляет — const float SignedDist = LocalPos.Z;
832 Если (SignedDist >= 0.0f)
834   Возвращает false
837 Записывает в OutInwardNormal значение TM.TransformVectorNoScale(FSimVector(0, 0, 1))
838 Записывает в OutPenetration значение FSimScalar(-SignedDist)
839 Возвращает true
```

<a id="sym-229047"></a>

## RigParticleSimulation::SolveConfinerContacts

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigParticleSimulation.cpp, строка 847 · function

```
void RigParticleSimulation::SolveConfinerContacts(FParticle & Particle,const FParticleConfinement & ParticleConfinement,TArrayView<const FShapeCollection> Confiners,TArrayView<const float> ConfinerStrengths,const float InvDeltaTime)
```

AST · строки 847–904

```
854 Если (Particle.InvMass == 0.0f)
856   Завершает вызов без значения
859 Перебор — for (const int32 ConfinerIndex : ParticleConfinement.ConfinerIndices)
861   Если (!Confiners.IsValidIndex(ConfinerIndex) || !ConfinerStrengths.IsValidIndex(ConfinerIndex))
863     Переходит к следующей итерации — continue;
865   Объявляет — const FShapeCollection& Confiner = Confiners[ConfinerIndex];
870   Объявляет — const float Strength = ConfinerStrengths[ConfinerIndex];
871   Если (Strength <= 0.0f)
873     Переходит к следующей итерации — continue;
875   Объявляет — const float W = Strength * TWO_PI;
876   Объявляет — const float Ratio = InvDeltaTime / W;
877   Объявляет — const float Alpha = 1.0f / (1.0f + Ratio * Ratio);
879   Объявляет — FSimVector N;
880   Объявляет — FSimScalar C;
882   Перебор — for (const FBoxShape& Box : Confiner.BoxShapes)
884     Если (ComputeConfinerPenetration(Box, Confiner.TM, Particle, N, C))
886       Обновляет Particle.Position операцией += с N * (C * Alpha)
889   Перебор — for (const FCapsuleShape& Capsule : Confiner.CapsuleShapes)
891     Если (ComputeConfinerPenetration(Capsule, Confiner.TM, Particle, N, C))
893       Обновляет Particle.Position операцией += с N * (C * Alpha)
896   Перебор — for (const FPlaneShape& Plane : Confiner.PlaneShapes)
898     Если (ComputeConfinerPenetration(Plane, Confiner.TM, Particle, N, C))
900       Обновляет Particle.Position операцией += с N * (C * Alpha)
```

<a id="sym-229048"></a>

## RigParticleSimulation::SolveParticleToParticleContact

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigParticleSimulation.cpp, строка 907 · function

```
void RigParticleSimulation::SolveParticleToParticleContact(FParticle & ParticleA,const FParticleCollider & ParticleACollider,FParticle & ParticleB,const FParticleCollider & ParticleBCollider)
```

AST · строки 907–934

```
911 Объявляет — const FSimScalar CombinedRadius = ParticleACollider.Radius + ParticleBCollider.Radius;
913 Объявляет — const FSimVector Delta = ParticleA.Position - ParticleB.Position;
914 Объявляет — const FSimScalar DeltaLenSq = Delta.SizeSquared();
915 Если (DeltaLenSq > FMath::Square(CombinedRadius) || DeltaLenSq < KINDA_SMALL_NUMBER)
917   Завершает вызов без значения
920 Объявляет — const float InvMassA = ParticleA.InvMass;
921 Объявляет — const float InvMassB = ParticleB.InvMass;
922 Объявляет — const float InvMassSum = InvMassA + InvMassB;
923 Если (InvMassSum == 0)
925   Завершает вызов без значения
928 Объявляет — const FSimScalar DeltaLen = FMath::Sqrt(DeltaLenSq);
929 Объявляет — const FSimVector N = Delta * (1.0f / DeltaLen);
930 Объявляет — const FSimVector Correction = N * ((CombinedRadius - DeltaLen) / InvMassSum);
932 Обновляет ParticleA.Position операцией += с Correction * InvMassA
933 Обновляет ParticleB.Position операцией -= с Correction * InvMassB
```

<a id="sym-229049"></a>

## RigParticleSimulation::UpdateParticleTarget

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigParticleSimulation.cpp, строка 944 · function

```
void RigParticleSimulation::UpdateParticleTarget(FSimulationState & State,const int32 Index,float InvDeltaTime,const FSimVector & InTargetPosition,const float InStrength,const float InDampingRatio,const float InExtraDamping,const float InTargetVelocityInfluence,const float InTargetMode,const float InAngleLimit,const float InAngleLimitStrength,const bool bInAccelerationMode)
```

AST · строки 944–1044

```
958 Объявляет — FParticleInfo& Info = State.ParticleInfos[Index];
959 Объявляет — const FParticle& Particle = State.Particles[Index];
960 Объявляет — FParticleTarget& ParticleTarget = State.ParticleTargets[Index];
963 Записывает в Info.PreviousTargetPosition значение Info.TargetPosition
964 Записывает в Info.PreviousTargetVelocity значение Info.TargetVelocity
967 Записывает в Info.TargetPosition значение InTargetPosition
968 Записывает в Info.TargetVelocity значение (Info.TargetPosition - Info.PreviousTargetPosition) * InvDeltaTime
970 Если (Particle.InvMass == 0.0f)
973   Завершает вызов без значения
980 Объявляет — const float Strength = FMath::Max(InStrength, 0.0f);
981 Объявляет — const float AngleLimitStrength = FMath::Max(InAngleLimitStrength, 0.0f);
985 Объявляет — const bool bHasParent = State.Particles.IsValidIndex(Info.ParentParticleIndex);
986 Объявляет — const FParticle* ParentParticle = bHasParent ? &State.Particles[Info.ParentParticleIndex] : nullptr;
987 Объявляет — const FParticleInfo* ParentInfo = bHasParent ? &State.ParticleInfos[Info.ParentParticleIndex] : nullptr;
992 Объявляет — const bool bAngleLimitActive = AngleLimitStrength > KINDA_SMALL_NUMBER;
993 Если ((InTargetMode > KINDA_SMALL_NUMBER || bAngleLimitActive) && ParentInfo)
995   Объявляет — const FSimVector& ParentTargetPos = ParentInfo->TargetPosition;
996   Записывает в Info.PreviousTargetDirectionFromParent значение GetSafeNormalFast(Info.PreviousTargetPosition - ParentTargetPos)
998   Записывает в Info.TargetDirectionFromParent значение GetSafeNormalFast(Info.TargetPosition - ParentTargetPos)
1002 Если (bAngleLimitActive && ParentParticle)
1004   Объявляет — const float AngleLimitRadians = FMath::DegreesToRadians(FMath::Max(InAngleLimit, 0.0f));
1005   Вызывает FMath::SinCos(&ParticleTarget.SinAngleLimit, &ParticleTarget.CosAngleLimit, AngleLimitRadians)
1007   Объявляет — const float W = AngleLimitStrength * TWO_PI;
1008   Объявляет — const float InvMassSum = Particle.InvMass + ParentParticle->InvMass;
1012   Записывает в ParticleTarget.AngleLimitCompliance значение InvMassSum / FMath::Max(W * W, KINDA_SMALL_NUMBER)
1014 Иначе
1016   Записывает в ParticleTarget.CosAngleLimit значение 1.0f
1017   Записывает в ParticleTarget.SinAngleLimit значение 0.0f
1018   Записывает в ParticleTarget.AngleLimitCompliance значение 0.0f
1021 Записывает в ParticleTarget.TargetVelocityInfluence значение InTargetVelocityInfluence
1022 Записывает в ParticleTarget.TargetMode значение InTargetMode
1028 Объявляет — const float Alpha = ParentParticle ? InTargetMode : 0.0f;
1029 Объявляет — const float ParentInvMass = ParentParticle ? ParentParticle->InvMass : 0.0f;
1030 Объявляет — const float InvMass = Particle.InvMass + Alpha * Alpha * ParentInvMass;
1031 Объявляет — const float W = Strength * TWO_PI;
1032 Объявляет — const float WSquaredSafe = FMath::Max(W * W, KINDA_SMALL_NUMBER);
1033 Если (bInAccelerationMode)
1035   Записывает в ParticleTarget.Compliance значение InvMass / WSquaredSafe
1036   Записывает в ParticleTarget.Damping значение (2.0f * InDampingRatio * W + InExtraDamping) / FMath::Max(InvMass, KINDA_SMALL_NUMBER)
1039 Иначе
1041   Записывает в ParticleTarget.Compliance значение 1.0f / WSquaredSafe
1042   Записывает в ParticleTarget.Damping значение 2.0f * InDampingRatio * W + InExtraDamping
```

<a id="sym-229050"></a>

## RigParticleSimulation::UpdateDynamicsStep

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigParticleSimulation.cpp, строка 1047 · function

```
void RigParticleSimulation::UpdateDynamicsStep(FSimulationState & SimulationState,const FSolverSettings & SolverSettings,const FSimulationSpaceMotion & SimulationSpaceMotion,const float DeltaTime,const int32 StepIndex,const int32 NumSteps)
```

AST · строки 1047–1242

```
1055 Если (DeltaTime < SMALL_NUMBER)
1057   Завершает вызов без значения
1059 Объявляет — const float StepAlpha = (float)(StepIndex + 1) / (float)NumSteps;
1060 Объявляет — const float InvDeltaTime = 1.0f / DeltaTime;
1063 Объявляет — const float DtRatio = (SimulationState.PrevStepTime > SMALL_NUMBER) ? (DeltaTime / SimulationState.PrevStepTime) : 1.0f;
1067 Объявляет — const int32 NumParticles = SimulationState.Particles.Num();
1068 Объявляет — const int32 NumSoftConstraints = SimulationState.SoftDistanceConstraints.Num();
1069 Объявляет — const int32 NumConeLimits = SimulationState.ConeLimits.Num();
1070 Объявляет — const int32 NumHardConstraints = SimulationState.HardDistanceConstraints.Num();
1071 Объявляет — const int32 NumSkeletalConstraints = SimulationState.SkeletalConstraints.Num();
1074 Перебор — for (FSoftDistanceConstraint& Constraint : SimulationState.SoftDistanceConstraints)
1076   Вызывает StepSoftDistanceConstraint(Constraint)
1079 Перебор — for (FConeLimit& ConeLimit : SimulationState.ConeLimits)
1081   Вызывает StepConeLimit(ConeLimit)
1086 Перебор — for (FShapeCollection& Collider : SimulationState.Colliders)
1088   Вызывает StepShapeCollection(Collider, StepAlpha)
1091 Перебор — for (FShapeCollection& Confiner : SimulationState.Confiners)
1093   Вызывает StepShapeCollection(Confiner, StepAlpha)
1096 Цикл — for (int32 Index = 0; Index < NumParticles; ++Index)
1098   Объявляет — const FParticleInfo& Info = SimulationState.ParticleInfos[Index];
1099   Объявляет — FParticle& Particle = SimulationState.Particles[Index];
1100   Объявляет — FParticleTarget& ParticleTarget = SimulationState.ParticleTargets[Index];
1102   Если (Particle.InvMass != 0.0f)
1104     Вызывает StepParticleDynamic(Particle, Info, DeltaTime, DtRatio, StepAlpha, FSimVector(Info.GravityMultiplier * SolverSettings.Gravity), SimulationSpaceMotion)
1106     Вызывает StepParticleTarget(ParticleTarget, StepAlpha, Info.PreviousTargetDirectionFromParent, Info.TargetDirectionFromParent)
1109   Иначе
1111     Вызывает StepParticleKinematic(Particle, Info, DeltaTime, StepAlpha)
1117 Цикл — for (int32 Iter = 0; Iter != SolverSettings.NumIterations; ++Iter)
1119   Объявляет — const bool bTargetOnlyMoveChild = (Iter == SolverSettings.NumIterations - 1);
1120   Цикл — for (int32 Index = 0; Index < NumParticles; ++Index)
1122     Объявляет — FParticle& Particle = SimulationState.Particles[Index];
1123     Если (Particle.InvMass != 0.0f)
1125       Объявляет — FParticleTarget& ParticleTarget = SimulationState.ParticleTargets[Index];
1126       Объявляет — const FParticleInfo& Info = SimulationState.ParticleInfos[Index];
1127       Объявляет — FParticle* ParentParticlePtr = SimulationState.Particles.IsValidIndex(Info.ParentParticleIndex) ? &SimulationState.Particles[Info.ParentParticleIndex] : nullptr;
1130       Вызывает SolveTargetConstraint( Particle, ParticleTarget, ParentParticlePtr, bTargetOnlyMoveChild, DeltaTime, InvDeltaTime)
1133       Если (ParticleTarget.AngleLimitCompliance > 0.0f)
1135         Вызывает SolveTargetAngleConstraint( Particle, ParticleTarget, ParentParticlePtr, bTargetOnlyMoveChild, InvDeltaTime)
1143   Цикл — for (int32 ConstraintIter = 0; ConstraintIter != SolverSettings.NumConstraintSubIterations; ++ConstraintIter)
1146     Цикл — for (int32 Index = 0; Index != NumSoftConstraints; ++Index)
1148       Объявляет — const FSoftDistanceConstraintInfo& Info = SimulationState.SoftDistanceConstraintInfos[Index];
1150       Объявляет — FSoftDistanceConstraint& Constraint = SimulationState.SoftDistanceConstraints[Index];
1153       Вызывает check(SimulationState.Particles.IsValidIndex(Info.ParentIndex) && SimulationState.Particles.IsValidIndex(Info.ChildIndex))
1155       Вызывает SolveSoftDistanceConstraint( Constraint, SimulationState.Particles[Info.ParentIndex], SimulationState.Particles[Info.ChildIndex], DeltaTime, InvDeltaTime)
1161     Цикл — for (int32 Index = 0; Index != NumConeLimits; ++Index)
1163       Объявляет — const FConeLimitInfo& Info = SimulationState.ConeLimitInfos[Index];
1164       Объявляет — FConeLimit& ConeLimit = SimulationState.ConeLimits[Index];
1166       Вызывает check(SimulationState.Particles.IsValidIndex(Info.GrandparentIndex) && SimulationState.Particles.IsValidIndex(Info.ParentIndex) && SimulationState.Particles.IsValidIndex(Info.ChildIndex))
1169       Вызывает SolveConeLimit( ConeLimit, SimulationState.Particles[Info.GrandparentIndex], SimulationState.Particles[Info.ParentIndex], SimulationState.Particles[Info.ChildIndex], DeltaTime, InvDeltaTime)
1176     Цикл — for (int32 Index = 0; Index != NumHardConstraints; ++Index)
1178       Объявляет — const FHardDistanceConstraintInfo& Info = SimulationState.HardDistanceConstraintInfos[Index];
1179       Объявляет — const FHardDistanceConstraint& Constraint = SimulationState.HardDistanceConstraints[Index];
1181       Вызывает check(SimulationState.Particles.IsValidIndex(Info.ParentIndex) && SimulationState.Particles.IsValidIndex(Info.ChildIndex))
1183       Вызывает SolveHardDistanceConstraint( Constraint, SimulationState.Particles[Info.ParentIndex], SimulationState.Particles[Info.ChildIndex], false)
1189     Цикл — for (int32 ParticleIndex = 0; ParticleIndex != NumParticles; ++ParticleIndex)
1191       Объявляет — FParticle& Particle = SimulationState.Particles[ParticleIndex];
1192       Объявляет — const FParticleCollider& ParticleCollider = SimulationState.ParticleColliders[ParticleIndex];
1193       Объявляет — const FParticleToParticleCollision& ParticleToParticleCollision = SimulationState.ParticleToParticleCollision[ParticleIndex];
1195       Перебор — for (int32 OtherParticleIndex : ParticleToParticleCollision.CollisionParticleIndices)
1197         Вызывает check(SimulationState.Particles.IsValidIndex(OtherParticleIndex))
1198         Объявляет — FParticle& OtherParticle = SimulationState.Particles[OtherParticleIndex];
1199         Объявляет — const FParticleCollider& OtherParticleCollider = SimulationState.ParticleColliders[OtherParticleIndex];
1200         Вызывает SolveParticleToParticleContact( Particle, ParticleCollider, OtherParticle, OtherParticleCollider)
1206     Цикл — for (int32 ParticleIndex = 0; ParticleIndex != NumParticles; ++ParticleIndex)
1208       Объявляет — FParticle& Particle = SimulationState.Particles[ParticleIndex];
1209       Объявляет — const FParticleCollider& ParticleCollider = SimulationState.ParticleColliders[ParticleIndex];
1210       Объявляет — const FParticleNoCollision& ParticleNoCollision = SimulationState.ParticleNoCollision[ParticleIndex];
1211       Вызывает SolveColliderContacts(Particle, ParticleCollider, ParticleNoCollision, SimulationState.Colliders)
1215     Цикл — for (int32 ParticleIndex = 0; ParticleIndex != NumParticles; ++ParticleIndex)
1217       Объявляет — FParticle& Particle = SimulationState.Particles[ParticleIndex];
1218       Объявляет — const FParticleConfinement& Confinement = SimulationState.ParticleConfinement[ParticleIndex];
1219       Вызывает SolveConfinerContacts( Particle, Confinement, SimulationState.Confiners, SimulationState.ConfinerStrengths, InvDeltaTime)
1226     Объявляет — bool bOnlyMoveChild = (Iter == SolverSettings.NumIterations - 1) && (ConstraintIter == SolverSettings.NumConstraintSubIterations - 1);
1229     Цикл — for (int32 Index = 0; Index != NumSkeletalConstraints; ++Index)
1231       Объявляет — const FHardDistanceConstraintInfo& Info = SimulationState.SkeletalConstraintInfos[Index];
1232       Объявляет — const FHardDistanceConstraint& Constraint = SimulationState.SkeletalConstraints[Index];
1234       Вызывает check(SimulationState.Particles.IsValidIndex(Info.ParentIndex) && SimulationState.Particles.IsValidIndex(Info.ChildIndex))
1236       Вызывает SolveHardDistanceConstraint( Constraint, SimulationState.Particles[Info.ParentIndex], SimulationState.Particles[Info.ChildIndex], bOnlyMoveChild)
```

<a id="sym-229051"></a>

## RigParticleSimulation::Simulate

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigParticleSimulation.cpp, строка 1245 · function

```
void RigParticleSimulation::Simulate(FSimulationState & SimulationState,const FSolverSettings & SolverSettings,const FSimulationSpaceMotion & SimulationSpaceMotion,const float DeltaTime)
```

AST · строки 1245–1287

```
1251 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RigParticleSimulation_Simulate)
1253 Если (SolverSettings.MaxNumSteps < 1 || SolverSettings.MaxTimeStep <= SMALL_NUMBER)
1260   Перебор — for (FShapeCollection& Collider : SimulationState.Colliders)
1262     Записывает в Collider.TM значение Collider.TargetTM
1264   Перебор — for (FShapeCollection& Confiner : SimulationState.Confiners)
1266     Записывает в Confiner.TM значение Confiner.TargetTM
1268   Завершает вызов без значения
1271 Объявляет — const float MaxStep = FMath::Max(SolverSettings.MaxTimeStep, SMALL_NUMBER);
1272 Объявляет — const int32 NumSteps = FMath::Clamp(FMath::CeilToInt(DeltaTime / MaxStep), 1, SolverSettings.MaxNumSteps);
1277 Объявляет — const float StepTime = FMath::Min(DeltaTime / NumSteps, MaxStep);
1278 Цикл — for (int32 StepIndex = 0; StepIndex != NumSteps; ++StepIndex)
1280   Вызывает UpdateDynamicsStep(SimulationState, SolverSettings, SimulationSpaceMotion, StepTime, StepIndex, NumSteps)
1285   Записывает в SimulationState.PrevStepTime значение StepTime
```

<a id="sym-229052"></a>

## RigParticleSimulation::SortParticlesRootToLeaf

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigParticleSimulation.cpp, строка 1290 · function

```
TArray<int32> RigParticleSimulation::SortParticlesRootToLeaf(FSimulationState & State)
```

AST · строки 1290–1419

```
1292 Объявляет — const int32 NumParticles = State.Particles.Num();
1293 Если (NumParticles <= 1)
1295   Объявляет — TArray<int32> Identity;
1296   Если (NumParticles == 1)
1298     Вызывает Identity.Add(0)
1300   Возвращает Identity
1304 Объявляет — TArray<TArray<int32>> Children;
1305 Вызывает Children.SetNum(NumParticles)
1307 Объявляет — TArray<int32> Queue;
1308 Вызывает Queue.Reserve(NumParticles)
1310 Цикл — for (int32 ParticleIndex = 0; ParticleIndex < NumParticles; ++ParticleIndex)
1312   Объявляет — const int32 ParentIndex = State.ParticleInfos[ParticleIndex].ParentParticleIndex;
1313   Если (ParentIndex == INDEX_NONE)
1315     Вызывает Queue.Add(ParticleIndex)
1317   Иначе
1319     Вызывает check(State.ParticleInfos.IsValidIndex(ParentIndex))
1320     Вызывает Children[ParentIndex].Add(ParticleIndex)
1325 Объявляет — TArray<int32> SortedOrder;
1326 Вызывает SortedOrder.Reserve(NumParticles)
1328 Объявляет — int32 Head = 0;
1329 Цикл с условием — while (Head < Queue.Num())
1331   Объявляет — const int32 Current = Queue[Head++];
1332   Вызывает SortedOrder.Add(Current)
1333   Перебор — for (const int32 Child : Children[Current])
1335     Вызывает Queue.Add(Child)
1340 Вызывает check(SortedOrder.Num() == NumParticles)
1343 Объявляет — TArray<int32> OldToNew;
1344 Вызывает OldToNew.SetNum(NumParticles)
1345 Цикл — for (int32 NewIndex = 0; NewIndex < NumParticles; ++NewIndex)
1347   Записывает в OldToNew[SortedOrder[NewIndex]] значение NewIndex
1352 Объявляет — TArray<FParticleInfo> TempInfos;
1352 Вызывает TempInfos.SetNum(NumParticles)
1353 Объявляет — TArray<FParticle> TempParticles;
1353 Вызывает TempParticles.SetNum(NumParticles)
1354 Объявляет — TArray<FParticleTarget> TempTargets;
1354 Вызывает TempTargets.SetNum(NumParticles)
1355 Объявляет — TArray<FParticleCollider> TempColliders;
1355 Вызывает TempColliders.SetNum(NumParticles)
1356 Объявляет — TArray<FParticleNoCollision> TempNoCollision;
1356 Вызывает TempNoCollision.SetNum(NumParticles)
1357 Объявляет — TArray<FParticleToParticleCollision> TempP2PCollision;
1357 Вызывает TempP2PCollision.SetNum(NumParticles)
1358 Объявляет — TArray<FParticleConfinement> TempConfinement;
1358 Вызывает TempConfinement.SetNum(NumParticles)
1360 Цикл — for (int32 NewIndex = 0; NewIndex < NumParticles; ++NewIndex)
1362   Объявляет — const int32 OldIndex = SortedOrder[NewIndex];
1363   Записывает в TempInfos[NewIndex] значение MoveTemp(State.ParticleInfos[OldIndex])
1364   Записывает в TempParticles[NewIndex] значение MoveTemp(State.Particles[OldIndex])
1365   Записывает в TempTargets[NewIndex] значение MoveTemp(State.ParticleTargets[OldIndex])
1366   Записывает в TempColliders[NewIndex] значение MoveTemp(State.ParticleColliders[OldIndex])
1367   Записывает в TempNoCollision[NewIndex] значение MoveTemp(State.ParticleNoCollision[OldIndex])
1368   Записывает в TempP2PCollision[NewIndex] значение MoveTemp(State.ParticleToParticleCollision[OldIndex])
1369   Записывает в TempConfinement[NewIndex] значение MoveTemp(State.ParticleConfinement[OldIndex])
1372 Записывает в State.ParticleInfos значение MoveTemp(TempInfos)
1373 Записывает в State.Particles значение MoveTemp(TempParticles)
1374 Записывает в State.ParticleTargets значение MoveTemp(TempTargets)
1375 Записывает в State.ParticleColliders значение MoveTemp(TempColliders)
1376 Записывает в State.ParticleNoCollision значение MoveTemp(TempNoCollision)
1377 Записывает в State.ParticleToParticleCollision значение MoveTemp(TempP2PCollision)
1378 Записывает в State.ParticleConfinement значение MoveTemp(TempConfinement)
1384 Цикл — for (int32 I = 0; I < NumParticles; ++I)
1386   Объявляет — int32& ParentIndex = State.ParticleInfos[I].ParentParticleIndex;
1387   Если (ParentIndex != INDEX_NONE)
1389     Записывает в ParentIndex значение OldToNew[ParentIndex]
1391   Перебор — for (int32& OtherIndex : State.ParticleToParticleCollision[I].CollisionParticleIndices)
1393     Записывает в OtherIndex значение OldToNew[OtherIndex]
1396 Перебор — for (FHardDistanceConstraintInfo& Info : State.SkeletalConstraintInfos)
1398   Записывает в Info.ParentIndex значение OldToNew[Info.ParentIndex]
1399   Записывает в Info.ChildIndex значение OldToNew[Info.ChildIndex]
1401 Перебор — for (FHardDistanceConstraintInfo& Info : State.HardDistanceConstraintInfos)
1403   Записывает в Info.ParentIndex значение OldToNew[Info.ParentIndex]
1404   Записывает в Info.ChildIndex значение OldToNew[Info.ChildIndex]
1406 Перебор — for (FSoftDistanceConstraintInfo& Info : State.SoftDistanceConstraintInfos)
1408   Записывает в Info.ParentIndex значение OldToNew[Info.ParentIndex]
1409   Записывает в Info.ChildIndex значение OldToNew[Info.ChildIndex]
1411 Перебор — for (FConeLimitInfo& Info : State.ConeLimitInfos)
1413   Записывает в Info.GrandparentIndex значение OldToNew[Info.GrandparentIndex]
1414   Записывает в Info.ParentIndex значение OldToNew[Info.ParentIndex]
1415   Записывает в Info.ChildIndex значение OldToNew[Info.ChildIndex]
1418 Возвращает SortedOrder
```

<a id="sym-229053"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/ControlRigDynamicsModule.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogControlRigDynamics,Warning,Warning)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-229054"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/ControlRigDynamicsModule.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogControlRigDynamics,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-229055"></a>

## FControlRigDynamicsModule::StartupModule

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/ControlRigDynamicsModule.h, строка 20 · prototype

```
void FControlRigDynamicsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0229.md#sym-228832)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-229056"></a>

## FControlRigDynamicsModule::ShutdownModule

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/ControlRigDynamicsModule.h, строка 21 · prototype

```
void FControlRigDynamicsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0229.md#sym-228833)

<a id="sym-229057"></a>

## FRigDynamicsColliderComponent::DECLARE_RIG_COMPONENT_METHODS

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsColliderComponent.h, строка 22 · prototype

```
FRigDynamicsColliderComponent::DECLARE_RIG_COMPONENT_METHODS(FRigDynamicsColliderComponent)
```

[Одноимённые определения макроса](macros.md#macro-358)

<a id="sym-229058"></a>

## FRigDynamicsColliderComponent::Save

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsColliderComponent.h, строка 27 · prototype

```
UE_API void FRigDynamicsColliderComponent::Save(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0229.md#sym-228834)

<a id="sym-229059"></a>

## FRigDynamicsColliderComponent::Load

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsColliderComponent.h, строка 28 · prototype

```
UE_API void FRigDynamicsColliderComponent::Load(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0229.md#sym-228835)

<a id="sym-229060"></a>

## FRigDynamicsColliderComponent::GetDefaultComponentName

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsColliderComponent.h, строка 30 · function

```
FName FRigDynamicsColliderComponent::GetDefaultComponentName() const
```

Возвращает результат GetDefaultName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает GetDefaultName()
```

<a id="sym-229061"></a>

## FRigDynamicsColliderComponent::GetDefaultName

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsColliderComponent.h, строка 31 · function

```
FName FRigDynamicsColliderComponent::GetDefaultName()
```

Возвращает результат TEXT с аргументами "DynamicsCollider". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает TEXT("DynamicsCollider")
```

<a id="sym-229062"></a>

## FRigUnit_SpawnDynamicsCollider::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsColliderExecution.h, строка 23 · prototype

```
FRigUnit_SpawnDynamicsCollider::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229063"></a>

## FRigUnit_GetDynamicsColliderExists::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsColliderExecution.h, строка 57 · prototype

```
FRigUnit_GetDynamicsColliderExists::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229064"></a>

## FRigUnit_HierarchySetDynamicsColliderShapes::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsColliderExecution.h, строка 79 · prototype

```
FRigUnit_HierarchySetDynamicsColliderShapes::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229065"></a>

## FRigUnit_HierarchyGetDynamicsColliderShapes::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsColliderExecution.h, строка 99 · prototype

```
FRigUnit_HierarchyGetDynamicsColliderShapes::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229066"></a>

## FRigUnit_HierarchySetDynamicsColliderBox::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsColliderExecution.h, строка 119 · prototype

```
FRigUnit_HierarchySetDynamicsColliderBox::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229067"></a>

## FRigUnit_HierarchyGetDynamicsColliderBox::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsColliderExecution.h, строка 139 · prototype

```
FRigUnit_HierarchyGetDynamicsColliderBox::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229068"></a>

## FRigUnit_HierarchySetDynamicsColliderCapsule::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsColliderExecution.h, строка 163 · prototype

```
FRigUnit_HierarchySetDynamicsColliderCapsule::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229069"></a>

## FRigUnit_HierarchyGetDynamicsColliderCapsule::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsColliderExecution.h, строка 183 · prototype

```
FRigUnit_HierarchyGetDynamicsColliderCapsule::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229070"></a>

## FRigUnit_HierarchySetDynamicsColliderPlane::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsColliderExecution.h, строка 207 · prototype

```
FRigUnit_HierarchySetDynamicsColliderPlane::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229071"></a>

## FRigUnit_HierarchyGetDynamicsColliderPlane::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsColliderExecution.h, строка 227 · prototype

```
FRigUnit_HierarchyGetDynamicsColliderPlane::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229072"></a>

## FRigUnit_HierarchySetDynamicsColliderBoxTM::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsColliderExecution.h, строка 251 · prototype

```
FRigUnit_HierarchySetDynamicsColliderBoxTM::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229073"></a>

## FRigUnit_HierarchyGetDynamicsColliderBoxTM::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsColliderExecution.h, строка 275 · prototype

```
FRigUnit_HierarchyGetDynamicsColliderBoxTM::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229074"></a>

## FRigUnit_HierarchySetDynamicsColliderBoxExtents::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsColliderExecution.h, строка 300 · prototype

```
FRigUnit_HierarchySetDynamicsColliderBoxExtents::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229075"></a>

## FRigUnit_HierarchyGetDynamicsColliderBoxExtents::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsColliderExecution.h, строка 324 · prototype

```
FRigUnit_HierarchyGetDynamicsColliderBoxExtents::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229076"></a>

## FRigUnit_HierarchySetDynamicsColliderCapsuleTM::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsColliderExecution.h, строка 349 · prototype

```
FRigUnit_HierarchySetDynamicsColliderCapsuleTM::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229077"></a>

## FRigUnit_HierarchyGetDynamicsColliderCapsuleTM::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsColliderExecution.h, строка 373 · prototype

```
FRigUnit_HierarchyGetDynamicsColliderCapsuleTM::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229078"></a>

## FRigUnit_HierarchySetDynamicsColliderCapsuleRadius::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsColliderExecution.h, строка 398 · prototype

```
FRigUnit_HierarchySetDynamicsColliderCapsuleRadius::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229079"></a>

## FRigUnit_HierarchyGetDynamicsColliderCapsuleRadius::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsColliderExecution.h, строка 422 · prototype

```
FRigUnit_HierarchyGetDynamicsColliderCapsuleRadius::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229080"></a>

## FRigUnit_HierarchySetDynamicsColliderCapsuleLength::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsColliderExecution.h, строка 446 · prototype

```
FRigUnit_HierarchySetDynamicsColliderCapsuleLength::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229081"></a>

## FRigUnit_HierarchyGetDynamicsColliderCapsuleLength::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsColliderExecution.h, строка 470 · prototype

```
FRigUnit_HierarchyGetDynamicsColliderCapsuleLength::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229082"></a>

## FRigUnit_HierarchySetDynamicsColliderPlaneTM::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsColliderExecution.h, строка 495 · prototype

```
FRigUnit_HierarchySetDynamicsColliderPlaneTM::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229083"></a>

## FRigUnit_HierarchyGetDynamicsColliderPlaneTM::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsColliderExecution.h, строка 519 · prototype

```
FRigUnit_HierarchyGetDynamicsColliderPlaneTM::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229084"></a>

## FRigUnit_HierarchySetDynamicsColliderPlaneExtents::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsColliderExecution.h, строка 544 · prototype

```
FRigUnit_HierarchySetDynamicsColliderPlaneExtents::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229085"></a>

## FRigUnit_HierarchyGetDynamicsColliderPlaneExtents::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsColliderExecution.h, строка 568 · prototype

```
FRigUnit_HierarchyGetDynamicsColliderPlaneExtents::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229086"></a>

## FRigDynamicsConeLimitComponent::DECLARE_RIG_COMPONENT_METHODS

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsConeLimitComponent.h, строка 21 · prototype

```
FRigDynamicsConeLimitComponent::DECLARE_RIG_COMPONENT_METHODS(FRigDynamicsConeLimitComponent)
```

[Одноимённые определения макроса](macros.md#macro-358)

<a id="sym-229087"></a>

## FRigDynamicsConeLimitComponent::Save

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsConeLimitComponent.h, строка 52 · prototype

```
UE_API void FRigDynamicsConeLimitComponent::Save(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0229.md#sym-228841)

<a id="sym-229088"></a>

## FRigDynamicsConeLimitComponent::Load

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsConeLimitComponent.h, строка 53 · prototype

```
UE_API void FRigDynamicsConeLimitComponent::Load(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0229.md#sym-228842)

<a id="sym-229089"></a>

## FRigDynamicsConeLimitComponent::GetDefaultComponentName

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsConeLimitComponent.h, строка 55 · function

```
FName FRigDynamicsConeLimitComponent::GetDefaultComponentName() const
```

Возвращает результат GetDefaultName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает GetDefaultName()
```

<a id="sym-229090"></a>

## FRigDynamicsConeLimitComponent::GetDefaultName

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsConeLimitComponent.h, строка 56 · function

```
FName FRigDynamicsConeLimitComponent::GetDefaultName()
```

Возвращает результат TEXT с аргументами "DynamicsConeLimit". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–56

```
56 Возвращает TEXT("DynamicsConeLimit")
```

<a id="sym-229091"></a>

## FRigDynamicsConeLimitComponent::Serialize

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsConeLimitComponent.h, строка 59 · prototype

```
void FRigDynamicsConeLimitComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0229.md#sym-228840)

<a id="sym-229092"></a>

## FRigUnit_SpawnDynamicsConeLimit::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsConeLimitExecution.h, строка 25 · prototype

```
FRigUnit_SpawnDynamicsConeLimit::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229093"></a>

## FRigUnit_GetDynamicsConeLimitExists::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsConeLimitExecution.h, строка 84 · prototype

```
FRigUnit_GetDynamicsConeLimitExists::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229094"></a>

## FRigUnit_HierarchySetDynamicsConeLimitStrength::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsConeLimitExecution.h, строка 104 · prototype

```
FRigUnit_HierarchySetDynamicsConeLimitStrength::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229095"></a>

## FRigUnit_HierarchyGetDynamicsConeLimitStrength::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsConeLimitExecution.h, строка 124 · prototype

```
FRigUnit_HierarchyGetDynamicsConeLimitStrength::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229096"></a>

## FRigUnit_HierarchySetDynamicsConeLimitDampingRatio::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsConeLimitExecution.h, строка 144 · prototype

```
FRigUnit_HierarchySetDynamicsConeLimitDampingRatio::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229097"></a>

## FRigUnit_HierarchyGetDynamicsConeLimitDampingRatio::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsConeLimitExecution.h, строка 164 · prototype

```
FRigUnit_HierarchyGetDynamicsConeLimitDampingRatio::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229098"></a>

## FRigUnit_HierarchySetDynamicsConeLimitAngle::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsConeLimitExecution.h, строка 184 · prototype

```
FRigUnit_HierarchySetDynamicsConeLimitAngle::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229099"></a>

## FRigUnit_HierarchyGetDynamicsConeLimitAngle::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsConeLimitExecution.h, строка 204 · prototype

```
FRigUnit_HierarchyGetDynamicsConeLimitAngle::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229100"></a>

## FRigDynamicsConfinerComponent::DECLARE_RIG_COMPONENT_METHODS

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsConfinerComponent.h, строка 23 · prototype

```
FRigDynamicsConfinerComponent::DECLARE_RIG_COMPONENT_METHODS(FRigDynamicsConfinerComponent)
```

[Одноимённые определения макроса](macros.md#macro-358)

<a id="sym-229101"></a>

## FRigDynamicsConfinerComponent::Save

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsConfinerComponent.h, строка 33 · prototype

```
UE_API void FRigDynamicsConfinerComponent::Save(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0229.md#sym-228845)

<a id="sym-229102"></a>

## FRigDynamicsConfinerComponent::Load

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsConfinerComponent.h, строка 34 · prototype

```
UE_API void FRigDynamicsConfinerComponent::Load(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0229.md#sym-228846)

<a id="sym-229103"></a>

## FRigDynamicsConfinerComponent::GetDefaultComponentName

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsConfinerComponent.h, строка 36 · function

```
FName FRigDynamicsConfinerComponent::GetDefaultComponentName() const
```

Возвращает результат GetDefaultName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает GetDefaultName()
```

<a id="sym-229104"></a>

## FRigDynamicsConfinerComponent::GetDefaultName

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsConfinerComponent.h, строка 37 · function

```
FName FRigDynamicsConfinerComponent::GetDefaultName()
```

Возвращает результат TEXT с аргументами "DynamicsConfiner". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает TEXT("DynamicsConfiner")
```

<a id="sym-229105"></a>

## FRigUnit_SpawnDynamicsConfiner::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsConfinerExecution.h, строка 24 · prototype

```
FRigUnit_SpawnDynamicsConfiner::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229106"></a>

## FRigUnit_GetDynamicsConfinerExists::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsConfinerExecution.h, строка 68 · prototype

```
FRigUnit_GetDynamicsConfinerExists::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229107"></a>

## FRigUnit_HierarchySetDynamicsConfinerShapes::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsConfinerExecution.h, строка 90 · prototype

```
FRigUnit_HierarchySetDynamicsConfinerShapes::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229108"></a>

## FRigUnit_HierarchyGetDynamicsConfinerShapes::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsConfinerExecution.h, строка 110 · prototype

```
FRigUnit_HierarchyGetDynamicsConfinerShapes::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229109"></a>

## FRigUnit_HierarchySetDynamicsConfinerBox::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsConfinerExecution.h, строка 130 · prototype

```
FRigUnit_HierarchySetDynamicsConfinerBox::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229110"></a>

## FRigUnit_HierarchyGetDynamicsConfinerBox::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsConfinerExecution.h, строка 150 · prototype

```
FRigUnit_HierarchyGetDynamicsConfinerBox::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229111"></a>

## FRigUnit_HierarchySetDynamicsConfinerCapsule::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsConfinerExecution.h, строка 174 · prototype

```
FRigUnit_HierarchySetDynamicsConfinerCapsule::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229112"></a>

## FRigUnit_HierarchyGetDynamicsConfinerCapsule::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsConfinerExecution.h, строка 194 · prototype

```
FRigUnit_HierarchyGetDynamicsConfinerCapsule::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229113"></a>

## FRigUnit_HierarchySetDynamicsConfinerPlane::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsConfinerExecution.h, строка 218 · prototype

```
FRigUnit_HierarchySetDynamicsConfinerPlane::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229114"></a>

## FRigUnit_HierarchyGetDynamicsConfinerPlane::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsConfinerExecution.h, строка 238 · prototype

```
FRigUnit_HierarchyGetDynamicsConfinerPlane::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229115"></a>

## FRigUnit_HierarchySetDynamicsConfinerBoxTM::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsConfinerExecution.h, строка 262 · prototype

```
FRigUnit_HierarchySetDynamicsConfinerBoxTM::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229116"></a>

## FRigUnit_HierarchyGetDynamicsConfinerBoxTM::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsConfinerExecution.h, строка 286 · prototype

```
FRigUnit_HierarchyGetDynamicsConfinerBoxTM::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229117"></a>

## FRigUnit_HierarchySetDynamicsConfinerBoxExtents::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsConfinerExecution.h, строка 311 · prototype

```
FRigUnit_HierarchySetDynamicsConfinerBoxExtents::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229118"></a>

## FRigUnit_HierarchyGetDynamicsConfinerBoxExtents::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsConfinerExecution.h, строка 335 · prototype

```
FRigUnit_HierarchyGetDynamicsConfinerBoxExtents::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229119"></a>

## FRigUnit_HierarchySetDynamicsConfinerCapsuleTM::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsConfinerExecution.h, строка 360 · prototype

```
FRigUnit_HierarchySetDynamicsConfinerCapsuleTM::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229120"></a>

## FRigUnit_HierarchyGetDynamicsConfinerCapsuleTM::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsConfinerExecution.h, строка 384 · prototype

```
FRigUnit_HierarchyGetDynamicsConfinerCapsuleTM::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229121"></a>

## FRigUnit_HierarchySetDynamicsConfinerCapsuleRadius::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsConfinerExecution.h, строка 409 · prototype

```
FRigUnit_HierarchySetDynamicsConfinerCapsuleRadius::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229122"></a>

## FRigUnit_HierarchyGetDynamicsConfinerCapsuleRadius::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsConfinerExecution.h, строка 433 · prototype

```
FRigUnit_HierarchyGetDynamicsConfinerCapsuleRadius::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229123"></a>

## FRigUnit_HierarchySetDynamicsConfinerCapsuleLength::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsConfinerExecution.h, строка 457 · prototype

```
FRigUnit_HierarchySetDynamicsConfinerCapsuleLength::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229124"></a>

## FRigUnit_HierarchyGetDynamicsConfinerCapsuleLength::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsConfinerExecution.h, строка 481 · prototype

```
FRigUnit_HierarchyGetDynamicsConfinerCapsuleLength::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229125"></a>

## FRigUnit_HierarchySetDynamicsConfinerPlaneTM::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsConfinerExecution.h, строка 507 · prototype

```
FRigUnit_HierarchySetDynamicsConfinerPlaneTM::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229126"></a>

## FRigUnit_HierarchyGetDynamicsConfinerPlaneTM::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsConfinerExecution.h, строка 531 · prototype

```
FRigUnit_HierarchyGetDynamicsConfinerPlaneTM::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229127"></a>

## FRigUnit_HierarchySetDynamicsConfinerPlaneExtents::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsConfinerExecution.h, строка 556 · prototype

```
FRigUnit_HierarchySetDynamicsConfinerPlaneExtents::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229128"></a>

## FRigUnit_HierarchyGetDynamicsConfinerPlaneExtents::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsConfinerExecution.h, строка 580 · prototype

```
FRigUnit_HierarchyGetDynamicsConfinerPlaneExtents::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229129"></a>

## FRigUnit_HierarchySetDynamicsConfinerStrength::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsConfinerExecution.h, строка 605 · prototype

```
FRigUnit_HierarchySetDynamicsConfinerStrength::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229130"></a>

## FRigUnit_HierarchyGetDynamicsConfinerStrength::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsConfinerExecution.h, строка 625 · prototype

```
FRigUnit_HierarchyGetDynamicsConfinerStrength::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229131"></a>

## FRigDynamicsConstraintComponent::DECLARE_RIG_COMPONENT_METHODS

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsConstraintComponent.h, строка 21 · prototype

```
FRigDynamicsConstraintComponent::DECLARE_RIG_COMPONENT_METHODS(FRigDynamicsConstraintComponent)
```

[Одноимённые определения макроса](macros.md#macro-358)

<a id="sym-229132"></a>

## FRigDynamicsConstraintComponent::Save

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsConstraintComponent.h, строка 66 · prototype

```
UE_API void FRigDynamicsConstraintComponent::Save(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0229.md#sym-228854)

<a id="sym-229133"></a>

## FRigDynamicsConstraintComponent::Load

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsConstraintComponent.h, строка 67 · prototype

```
UE_API void FRigDynamicsConstraintComponent::Load(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0229.md#sym-228855)

<a id="sym-229134"></a>

## FRigDynamicsConstraintComponent::GetDefaultComponentName

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsConstraintComponent.h, строка 69 · function

```
FName FRigDynamicsConstraintComponent::GetDefaultComponentName() const
```

Возвращает результат GetDefaultName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–69

```
69 Возвращает GetDefaultName()
```

<a id="sym-229135"></a>

## FRigDynamicsConstraintComponent::GetDefaultName

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsConstraintComponent.h, строка 70 · function

```
FName FRigDynamicsConstraintComponent::GetDefaultName()
```

Возвращает результат TEXT с аргументами "DynamicsConstraint". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–70

```
70 Возвращает TEXT("DynamicsConstraint")
```

<a id="sym-229136"></a>

## FRigDynamicsConstraintComponent::Serialize

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsConstraintComponent.h, строка 73 · prototype

```
void FRigDynamicsConstraintComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0229.md#sym-228853)

<a id="sym-229137"></a>

## FRigUnit_SpawnDynamicsConstraint::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsConstraintExecution.h, строка 25 · prototype

```
FRigUnit_SpawnDynamicsConstraint::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229138"></a>

## FRigUnit_GetDynamicsConstraintExists::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsConstraintExecution.h, строка 98 · prototype

```
FRigUnit_GetDynamicsConstraintExists::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229139"></a>

## FRigUnit_HierarchySetDynamicsConstraintStrength::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsConstraintExecution.h, строка 118 · prototype

```
FRigUnit_HierarchySetDynamicsConstraintStrength::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229140"></a>

## FRigUnit_HierarchyGetDynamicsConstraintStrength::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsConstraintExecution.h, строка 138 · prototype

```
FRigUnit_HierarchyGetDynamicsConstraintStrength::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229141"></a>

## FRigUnit_HierarchySetDynamicsConstraintDampingRatio::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsConstraintExecution.h, строка 158 · prototype

```
FRigUnit_HierarchySetDynamicsConstraintDampingRatio::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229142"></a>

## FRigUnit_HierarchyGetDynamicsConstraintDampingRatio::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsConstraintExecution.h, строка 178 · prototype

```
FRigUnit_HierarchyGetDynamicsConstraintDampingRatio::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229143"></a>

## FRigUnit_HierarchySetDynamicsConstraintExtraDamping::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsConstraintExecution.h, строка 198 · prototype

```
FRigUnit_HierarchySetDynamicsConstraintExtraDamping::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229144"></a>

## FRigUnit_HierarchyGetDynamicsConstraintExtraDamping::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsConstraintExecution.h, строка 218 · prototype

```
FRigUnit_HierarchyGetDynamicsConstraintExtraDamping::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229145"></a>

## FRigUnit_HierarchySetDynamicsConstraintLengthMultiplier::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsConstraintExecution.h, строка 238 · prototype

```
FRigUnit_HierarchySetDynamicsConstraintLengthMultiplier::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229146"></a>

## FRigUnit_HierarchyGetDynamicsConstraintLengthMultiplier::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsConstraintExecution.h, строка 258 · prototype

```
FRigUnit_HierarchyGetDynamicsConstraintLengthMultiplier::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229147"></a>

## FRigUnit_HierarchySetDynamicsConstraintExtraLength::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsConstraintExecution.h, строка 278 · prototype

```
FRigUnit_HierarchySetDynamicsConstraintExtraLength::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229148"></a>

## FRigUnit_HierarchyGetDynamicsConstraintExtraLength::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsConstraintExecution.h, строка 298 · prototype

```
FRigUnit_HierarchyGetDynamicsConstraintExtraLength::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229149"></a>

## FRigUnit_HierarchySetDynamicsConstraintAccelerationMode::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsConstraintExecution.h, строка 319 · prototype

```
FRigUnit_HierarchySetDynamicsConstraintAccelerationMode::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229150"></a>

## FRigUnit_HierarchyGetDynamicsConstraintAccelerationMode::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsConstraintExecution.h, строка 339 · prototype

```
FRigUnit_HierarchyGetDynamicsConstraintAccelerationMode::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229151"></a>

## FRigDynamicsShapeBox::FRigDynamicsShapeBox

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsData.h, строка 25 · function

```
FRigDynamicsShapeBox::FRigDynamicsShapeBox()
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-229152"></a>

## FRigDynamicsShapeBox::FRigDynamicsShapeBox

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsData.h, строка 27 · function

```
FRigDynamicsShapeBox::FRigDynamicsShapeBox(const FName InName,const FTransform & InTM,const FVector & InExtents)
```

AST · строки 27–28

```
28 Инициализирует — : Name(InName), TM(InTM), Extents(InExtents)
28 Пустое тело функции.
```

<a id="sym-229153"></a>

## FRigDynamicsShapeCapsule::FRigDynamicsShapeCapsule

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsData.h, строка 49 · function

```
FRigDynamicsShapeCapsule::FRigDynamicsShapeCapsule()
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-229154"></a>

## FRigDynamicsShapeCapsule::FRigDynamicsShapeCapsule

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsData.h, строка 51 · function

```
FRigDynamicsShapeCapsule::FRigDynamicsShapeCapsule(const FName InName,const FTransform & InTM,const float InRadius,const float InLength)
```

AST · строки 51–52

```
52 Инициализирует — : Name(InName), TM(InTM), Radius(InRadius), Length(InLength)
52 Пустое тело функции.
```

<a id="sym-229155"></a>

## FRigDynamicsShapePlane::FRigDynamicsShapePlane

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsData.h, строка 78 · function

```
FRigDynamicsShapePlane::FRigDynamicsShapePlane()
```

AST · строки 78–78

```
78 Пустое тело функции.
```

<a id="sym-229156"></a>

## FRigDynamicsShapePlane::FRigDynamicsShapePlane

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsData.h, строка 80 · function

```
FRigDynamicsShapePlane::FRigDynamicsShapePlane(const FName InName,const FTransform & InTM,const FVector2D & InExtents)
```

AST · строки 80–81

```
81 Инициализирует — : Name(InName), TM(InTM), Extents(InExtents)
81 Пустое тело функции.
```

<a id="sym-229157"></a>

## FRigDynamicsShapeCollection::IsEmpty

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsData.h, строка 111 · function

```
bool FRigDynamicsShapeCollection::IsEmpty() const
```

AST · строки 111–111

```
111 Возвращает Boxes.IsEmpty() && Capsules.IsEmpty() && Planes.IsEmpty()
```

<a id="sym-229158"></a>

## FRigDynamicsShapeCollection::NumShapes

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsData.h, строка 112 · function

```
int32 FRigDynamicsShapeCollection::NumShapes() const
```

AST · строки 112–112

```
112 Возвращает Boxes.Num() + Capsules.Num() + Planes.Num()
```

<a id="sym-229159"></a>

## ConvertLegacyDynamicsSimulationSpaceSettings

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsData.h, строка 481 · prototype

```
UE_API void ConvertLegacyDynamicsSimulationSpaceSettings(const FRigDynamicsSimulationSpaceSettings & In,FRigDynamicsSimulationSpaceMotion & OutMotion,FRigDynamicsTeleportDetectionSettings & OutTeleport)
```

[Разбор связанной реализации](symbols-0229.md#sym-228870)

Комментарий исходника

```
======================================================================================================================
Translates the legacy combined struct (from the deprecated FRigUnit_SpawnDynamicsSolver pin
layout) into the new SpaceMotion / TeleportDetection structs. SpaceMotion.Drag is left untouched -
in the legacy layout drag fields lived on a separate FRigDynamicsSimulationDragSettings pin, so
the caller is expected to assign that separately.
```

<a id="sym-229160"></a>

## FRigDynamicsParticleForce::FRigDynamicsParticleForce

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsData.h, строка 664 · prototype

```
FRigDynamicsParticleForce::FRigDynamicsParticleForce()
```

Явное объявление · строки 664–664

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-229161"></a>

## FRigDynamicsParticleForce::FRigDynamicsParticleForce

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsData.h, строка 666 · function

```
FRigDynamicsParticleForce::FRigDynamicsParticleForce(const FVector & InForce,EPhysicsControlSpace InSpace,EPhysicsControlForceType InType)
```

AST · строки 666–668

```
668 Инициализирует — : Force(InForce), Space(InSpace), Type(InType)
668 Пустое тело функции.
```

<a id="sym-229162"></a>

## operator <<

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsData.h, строка 686 · prototype

```
UE_API FArchive & operator <<(FArchive & Ar,FRigDynamicsParticleProperties & Data)
```

[Разбор связанной реализации](symbols-0229.md#sym-228860)

Комментарий исходника

```
======================================================================================================================
```

<a id="sym-229163"></a>

## operator <<

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsData.h, строка 687 · prototype

```
UE_API FArchive & operator <<(FArchive & Ar,FRigDynamicsTeleportDetectionSettings & Data)
```

[Разбор связанной реализации](symbols-0229.md#sym-228868)

<a id="sym-229164"></a>

## operator <<

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsData.h, строка 688 · prototype

```
UE_API FArchive & operator <<(FArchive & Ar,FRigDynamicsInertialForceSettings & Data)
```

[Разбор связанной реализации](symbols-0229.md#sym-228866)

<a id="sym-229165"></a>

## operator <<

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsData.h, строка 689 · prototype

```
UE_API FArchive & operator <<(FArchive & Ar,FRigDynamicsSimulationSpaceMotion & Data)
```

[Разбор связанной реализации](symbols-0229.md#sym-228867)

<a id="sym-229166"></a>

## operator <<

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsData.h, строка 690 · prototype

```
UE_API FArchive & operator <<(FArchive & Ar,FRigDynamicsSimulationDragSettings & Data)
```

[Разбор связанной реализации](symbols-0229.md#sym-228865)

<a id="sym-229167"></a>

## operator <<

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsData.h, строка 691 · prototype

```
UE_API FArchive & operator <<(FArchive & Ar,FRigDynamicsSolverSettings & Data)
```

[Разбор связанной реализации](symbols-0229.md#sym-228871)

<a id="sym-229168"></a>

## operator <<

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsData.h, строка 692 · prototype

```
UE_API FArchive & operator <<(FArchive & Ar,FRigDynamicsShapeCollection & Data)
```

[Разбор связанной реализации](symbols-0229.md#sym-228864)

<a id="sym-229169"></a>

## operator <<

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsData.h, строка 693 · prototype

```
UE_API FArchive & operator <<(FArchive & Ar,FRigDynamicsShapePlane & Data)
```

[Разбор связанной реализации](symbols-0229.md#sym-228863)

<a id="sym-229170"></a>

## operator <<

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsData.h, строка 694 · prototype

```
UE_API FArchive & operator <<(FArchive & Ar,FRigDynamicsShapeCapsule & Data)
```

[Разбор связанной реализации](symbols-0229.md#sym-228862)

<a id="sym-229171"></a>

## operator <<

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsData.h, строка 695 · prototype

```
UE_API FArchive & operator <<(FArchive & Ar,FRigDynamicsShapeBox & Data)
```

[Разбор связанной реализации](symbols-0229.md#sym-228861)

<a id="sym-229172"></a>

## FParticleChainCurves::FParticleChainCurves

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsExecutionHelpers.h, строка 42 · function

```
FParticleChainCurves::FParticleChainCurves()
```

AST · строки 42–61

```
45 Объявляет — auto InitFlatOne = [](FRuntimeFloatCurve& Curve) { FRichCurve* C = Curve.GetRichCurve(); C->AddKey(0.0f, 1.0f); C->AddKey(1.0f, 1.0f); };
51 Вызывает InitFlatOne(RadiusMultiplier)
52 Вызывает InitFlatOne(MassMultiplier)
53 Вызывает InitFlatOne(GravityMultiplier)
54 Вызывает InitFlatOne(StrengthMultiplier)
55 Вызывает InitFlatOne(DampingRatioMultiplier)
56 Вызывает InitFlatOne(ExtraDampingMultiplier)
57 Вызывает InitFlatOne(DampingMultiplier)
58 Вызывает InitFlatOne(TargetModeMultiplier)
59 Вызывает InitFlatOne(AngleLimitMultiplier)
60 Вызывает InitFlatOne(AngleLimitStrengthMultiplier)
```

<a id="sym-229173"></a>

## FParticleChainCurves::FParticleChainCurves::__anon6d2980cc0102

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsExecutionHelpers.h, строка 46 · function

```
FParticleChainCurves::FParticleChainCurves::__anon6d2980cc0102(FRuntimeFloatCurve& Curve)
```

Лямбда AST · строки 46–50

```
45 Захват лямбды — []
47 Объявляет — FRichCurve* C = Curve.GetRichCurve();
48 Вызывает C->AddKey(0.0f, 1.0f)
49 Вызывает C->AddKey(1.0f, 1.0f)
```

<a id="sym-229174"></a>

## FRigUnit_SpawnDynamicsChains::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsExecutionHelpers.h, строка 145 · prototype

```
FRigUnit_SpawnDynamicsChains::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229175"></a>

## FRigUnit_SpawnDynamicsChains::FRigUnit_SpawnDynamicsChains

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsExecutionHelpers.h, строка 148 · function

```
FRigUnit_SpawnDynamicsChains::FRigUnit_SpawnDynamicsChains()
```

Выполняет присваивание ParticleProperties.GravityMultiplier из 0.0f. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 148–151

```
150 Записывает в ParticleProperties.GravityMultiplier значение 0.0f
```

<a id="sym-229176"></a>

## FRigUnit_HierarchyImportDynamicsCollidersFromPhysicsAsset::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsExecutionHelpers.h, строка 226 · prototype

```
FRigUnit_HierarchyImportDynamicsCollidersFromPhysicsAsset::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229177"></a>

## FRigUnit_HierarchyImportDynamicsCollidersFromPhysicsAsset::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsExecutionHelpers.h, строка 229 · prototype

```
FRigUnit_HierarchyImportDynamicsCollidersFromPhysicsAsset::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229178"></a>

## FRigUnit_HierarchyImportDynamicsCollidersFromPhysicsAsset1::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsExecutionHelpers.h, строка 264 · prototype

```
FRigUnit_HierarchyImportDynamicsCollidersFromPhysicsAsset1::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229179"></a>

## FRigDynamicsForceFieldCurves::FRigDynamicsForceFieldCurves

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsExecutionHelpers.h, строка 311 · function

```
FRigDynamicsForceFieldCurves::FRigDynamicsForceFieldCurves()
```

AST · строки 311–323

```
314 Объявляет — auto InitRamp = [](FRuntimeFloatCurve& Curve) { FRichCurve* C = Curve.GetRichCurve(); C->AddKey(0.0f, 1.0f); C->AddKey(1.0f, 0.0f); };
320 Вызывает InitRamp(RadialMultiplier)
321 Вызывает InitRamp(LinearMultiplier)
322 Вызывает InitRamp(RotationalMultiplier)
```

<a id="sym-229180"></a>

## FRigDynamicsForceFieldCurves::FRigDynamicsForceFieldCurves::__anon6d2980cc0202

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsExecutionHelpers.h, строка 315 · function

```
FRigDynamicsForceFieldCurves::FRigDynamicsForceFieldCurves::__anon6d2980cc0202(FRuntimeFloatCurve& Curve)
```

Лямбда AST · строки 315–319

```
314 Захват лямбды — []
316 Объявляет — FRichCurve* C = Curve.GetRichCurve();
317 Вызывает C->AddKey(0.0f, 1.0f)
318 Вызывает C->AddKey(1.0f, 0.0f)
```

<a id="sym-229181"></a>

## FRigUnit_HierarchyAddDynamicsParticleForceField::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsExecutionHelpers.h, строка 354 · prototype

```
FRigUnit_HierarchyAddDynamicsParticleForceField::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229182"></a>

## FRigUnit_HierarchyAddDynamicsParticleForceField::FRigUnit_HierarchyAddDynamicsParticleForceField

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsExecutionHelpers.h, строка 357 · function

```
FRigUnit_HierarchyAddDynamicsParticleForceField::FRigUnit_HierarchyAddDynamicsParticleForceField()
```

AST · строки 357–362

```
360 Объявляет — float FieldSize = 1000;
361 Вызывает FieldTransform.SetScale3D(FVector(FieldSize))
```

<a id="sym-229183"></a>

## FRigDynamicsParticleComponent::DECLARE_RIG_COMPONENT_METHODS

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsParticleComponent.h, строка 22 · prototype

```
FRigDynamicsParticleComponent::DECLARE_RIG_COMPONENT_METHODS(FRigDynamicsParticleComponent)
```

[Одноимённые определения макроса](macros.md#macro-358)

<a id="sym-229184"></a>

## FRigDynamicsParticleComponent::Save

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsParticleComponent.h, строка 33 · prototype

```
UE_API void FRigDynamicsParticleComponent::Save(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0229.md#sym-228906)

<a id="sym-229185"></a>

## FRigDynamicsParticleComponent::Load

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsParticleComponent.h, строка 34 · prototype

```
UE_API void FRigDynamicsParticleComponent::Load(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0229.md#sym-228907)

<a id="sym-229186"></a>

## FRigDynamicsParticleComponent::GetDefaultComponentName

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsParticleComponent.h, строка 36 · function

```
FName FRigDynamicsParticleComponent::GetDefaultComponentName() const
```

Возвращает результат GetDefaultName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает GetDefaultName()
```

<a id="sym-229187"></a>

## FRigDynamicsParticleComponent::GetDefaultName

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsParticleComponent.h, строка 37 · function

```
FName FRigDynamicsParticleComponent::GetDefaultName()
```

Возвращает результат TEXT с аргументами "DynamicsParticle". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает TEXT("DynamicsParticle")
```

<a id="sym-229188"></a>

## FRigDynamicsParticleComponent::Serialize

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsParticleComponent.h, строка 40 · prototype

```
void FRigDynamicsParticleComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0229.md#sym-228905)

<a id="sym-229189"></a>

## FRigUnit_SpawnDynamicsParticle::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsParticleExecution.h, строка 23 · prototype

```
FRigUnit_SpawnDynamicsParticle::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229190"></a>

## FRigUnit_GetDynamicsParticleExists::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsParticleExecution.h, строка 57 · prototype

```
FRigUnit_GetDynamicsParticleExists::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229191"></a>

## FRigUnit_HierarchyDisableDynamicsCollisionWithCollider::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsParticleExecution.h, строка 77 · prototype

```
FRigUnit_HierarchyDisableDynamicsCollisionWithCollider::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229192"></a>

## FRigUnit_HierarchyAllowDynamicsCollisionWithCollider::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsParticleExecution.h, строка 102 · prototype

```
FRigUnit_HierarchyAllowDynamicsCollisionWithCollider::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229193"></a>

## FRigUnit_HierarchySetDynamicsParticleNoCollisionColliders::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsParticleExecution.h, строка 124 · prototype

```
FRigUnit_HierarchySetDynamicsParticleNoCollisionColliders::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229194"></a>

## FRigUnit_HierarchyGetDynamicsParticleNoCollisionColliders::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsParticleExecution.h, строка 144 · prototype

```
FRigUnit_HierarchyGetDynamicsParticleNoCollisionColliders::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229195"></a>

## FRigUnit_HierarchyEnableDynamicsCollisionWithParticle::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsParticleExecution.h, строка 167 · prototype

```
FRigUnit_HierarchyEnableDynamicsCollisionWithParticle::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229196"></a>

## FRigUnit_HierarchyDisableDynamicsCollisionWithParticle::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsParticleExecution.h, строка 193 · prototype

```
FRigUnit_HierarchyDisableDynamicsCollisionWithParticle::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229197"></a>

## FRigUnit_HierarchyEnableDynamicsConfinementWithConfiner::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsParticleExecution.h, строка 216 · prototype

```
FRigUnit_HierarchyEnableDynamicsConfinementWithConfiner::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229198"></a>

## FRigUnit_HierarchyDisableDynamicsConfinementWithConfiner::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsParticleExecution.h, строка 237 · prototype

```
FRigUnit_HierarchyDisableDynamicsConfinementWithConfiner::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229199"></a>

## FRigUnit_HierarchySetDynamicsParticleMass::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsParticleExecution.h, строка 258 · prototype

```
FRigUnit_HierarchySetDynamicsParticleMass::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229200"></a>

## FRigUnit_HierarchyGetDynamicsParticleMass::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsParticleExecution.h, строка 278 · prototype

```
FRigUnit_HierarchyGetDynamicsParticleMass::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229201"></a>

## FRigUnit_HierarchySetDynamicsParticleRadius::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsParticleExecution.h, строка 298 · prototype

```
FRigUnit_HierarchySetDynamicsParticleRadius::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229202"></a>

## FRigUnit_HierarchyGetDynamicsParticleRadius::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsParticleExecution.h, строка 318 · prototype

```
FRigUnit_HierarchyGetDynamicsParticleRadius::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229203"></a>

## FRigUnit_HierarchySetDynamicsParticleMovementType::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsParticleExecution.h, строка 338 · prototype

```
FRigUnit_HierarchySetDynamicsParticleMovementType::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229204"></a>

## FRigUnit_HierarchyGetDynamicsParticleMovementType::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsParticleExecution.h, строка 358 · prototype

```
FRigUnit_HierarchyGetDynamicsParticleMovementType::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229205"></a>

## FRigUnit_HierarchySetDynamicsParticleGravityMultiplier::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsParticleExecution.h, строка 378 · prototype

```
FRigUnit_HierarchySetDynamicsParticleGravityMultiplier::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229206"></a>

## FRigUnit_HierarchyGetDynamicsParticleGravityMultiplier::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsParticleExecution.h, строка 398 · prototype

```
FRigUnit_HierarchyGetDynamicsParticleGravityMultiplier::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229207"></a>

## FRigUnit_HierarchySetDynamicsParticleStrength::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsParticleExecution.h, строка 418 · prototype

```
FRigUnit_HierarchySetDynamicsParticleStrength::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229208"></a>

## FRigUnit_HierarchyGetDynamicsParticleStrength::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsParticleExecution.h, строка 438 · prototype

```
FRigUnit_HierarchyGetDynamicsParticleStrength::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229209"></a>

## FRigUnit_HierarchySetDynamicsParticleDampingRatio::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsParticleExecution.h, строка 458 · prototype

```
FRigUnit_HierarchySetDynamicsParticleDampingRatio::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229210"></a>

## FRigUnit_HierarchyGetDynamicsParticleDampingRatio::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsParticleExecution.h, строка 478 · prototype

```
FRigUnit_HierarchyGetDynamicsParticleDampingRatio::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229211"></a>

## FRigUnit_HierarchySetDynamicsParticleExtraDamping::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsParticleExecution.h, строка 498 · prototype

```
FRigUnit_HierarchySetDynamicsParticleExtraDamping::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229212"></a>

## FRigUnit_HierarchyGetDynamicsParticleExtraDamping::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsParticleExecution.h, строка 518 · prototype

```
FRigUnit_HierarchyGetDynamicsParticleExtraDamping::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229213"></a>

## FRigUnit_HierarchySetDynamicsParticleDrag::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsParticleExecution.h, строка 541 · prototype

```
FRigUnit_HierarchySetDynamicsParticleDrag::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229214"></a>

## FRigUnit_HierarchyGetDynamicsParticleDrag::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsParticleExecution.h, строка 563 · prototype

```
FRigUnit_HierarchyGetDynamicsParticleDrag::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229215"></a>

## FRigUnit_HierarchySetDynamicsParticleDamping::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsParticleExecution.h, строка 586 · prototype

```
FRigUnit_HierarchySetDynamicsParticleDamping::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229216"></a>

## FRigUnit_HierarchyGetDynamicsParticleDamping::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsParticleExecution.h, строка 608 · prototype

```
FRigUnit_HierarchyGetDynamicsParticleDamping::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229217"></a>

## FRigUnit_HierarchySetDynamicsParticleTargetVelocityInfluence::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsParticleExecution.h, строка 628 · prototype

```
FRigUnit_HierarchySetDynamicsParticleTargetVelocityInfluence::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229218"></a>

## FRigUnit_HierarchyGetDynamicsParticleTargetVelocityInfluence::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsParticleExecution.h, строка 648 · prototype

```
FRigUnit_HierarchyGetDynamicsParticleTargetVelocityInfluence::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229219"></a>

## FRigUnit_HierarchySetDynamicsParticleTargetMode::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsParticleExecution.h, строка 668 · prototype

```
FRigUnit_HierarchySetDynamicsParticleTargetMode::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229220"></a>

## FRigUnit_HierarchyGetDynamicsParticleTargetMode::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsParticleExecution.h, строка 688 · prototype

```
FRigUnit_HierarchyGetDynamicsParticleTargetMode::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229221"></a>

## FRigUnit_HierarchySetDynamicsParticleAngleLimit::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsParticleExecution.h, строка 708 · prototype

```
FRigUnit_HierarchySetDynamicsParticleAngleLimit::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229222"></a>

## FRigUnit_HierarchyGetDynamicsParticleAngleLimit::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsParticleExecution.h, строка 730 · prototype

```
FRigUnit_HierarchyGetDynamicsParticleAngleLimit::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229223"></a>

## FRigUnit_HierarchySetDynamicsParticleAngleLimitStrength::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsParticleExecution.h, строка 752 · prototype

```
FRigUnit_HierarchySetDynamicsParticleAngleLimitStrength::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229224"></a>

## FRigUnit_HierarchyGetDynamicsParticleAngleLimitStrength::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsParticleExecution.h, строка 774 · prototype

```
FRigUnit_HierarchyGetDynamicsParticleAngleLimitStrength::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229225"></a>

## FRigUnit_HierarchySetDynamicsParticleCollideWithColliders::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsParticleExecution.h, строка 796 · prototype

```
FRigUnit_HierarchySetDynamicsParticleCollideWithColliders::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229226"></a>

## FRigUnit_HierarchyGetDynamicsParticleCollideWithColliders::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsParticleExecution.h, строка 816 · prototype

```
FRigUnit_HierarchyGetDynamicsParticleCollideWithColliders::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229227"></a>

## FRigUnit_HierarchySetDynamicsParticleAccelerationMode::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsParticleExecution.h, строка 838 · prototype

```
FRigUnit_HierarchySetDynamicsParticleAccelerationMode::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229228"></a>

## FRigUnit_HierarchyGetDynamicsParticleAccelerationMode::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsParticleExecution.h, строка 858 · prototype

```
FRigUnit_HierarchyGetDynamicsParticleAccelerationMode::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229229"></a>

## FRigUnit_HierarchySetDynamicsParticleScaleDampingByInverseMass::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsParticleExecution.h, строка 878 · prototype

```
FRigUnit_HierarchySetDynamicsParticleScaleDampingByInverseMass::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229230"></a>

## FRigUnit_HierarchyGetDynamicsParticleScaleDampingByInverseMass::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsParticleExecution.h, строка 898 · prototype

```
FRigUnit_HierarchyGetDynamicsParticleScaleDampingByInverseMass::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229231"></a>

## FRigUnit_HierarchyAddDynamicsParticleForce::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsParticleExecution.h, строка 921 · prototype

```
FRigUnit_HierarchyAddDynamicsParticleForce::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229232"></a>

## FRigDynamicsSimulationSpaceState::Update

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsSimulationSpace.h, строка 23 · prototype

```
void FRigDynamicsSimulationSpaceState::Update(const FRigDynamicsTeleportDetectionSettings & TeleportDetection,const FTransform & InComponentTM,const FTransform & InSimulationSpaceTM,float DeltaTime)
```

[Разбор связанной реализации](symbols-0229.md#sym-228933)

Комментарий исходника

```
If DeltaTime > 0 then this does a full update, calculating new velocities etc. If DeltaTime
<= 0 then this just updates the current position and orientation - no changes to velocity etc.
TeleportDetection is used to detect discontinuous simulation-space movement; when one is
detected the newly-computed velocities/accelerations are zeroed and UpdatesSinceReset is
reset so the following frame's acceleration is also suppressed via bAccelerationsValid.
```

<a id="sym-229233"></a>

## FRigDynamicsSimulationSpaceState::Reset

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsSimulationSpace.h, строка 30 · prototype

```
void FRigDynamicsSimulationSpaceState::Reset(const FTransform & InComponentTM,const FTransform & InSimulationSpaceTM)
```

[Разбор связанной реализации](symbols-0229.md#sym-228934)

Комментарий исходника

```
This sets the position/orientation, and resets everything else.
```

<a id="sym-229234"></a>

## FRigDynamicsSimulationSpaceState::CalculateMotion

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsSimulationSpace.h, строка 35 · prototype

```
RigParticleSimulation::FSimulationSpaceMotion FRigDynamicsSimulationSpaceState::CalculateMotion(const FRigDynamicsSimulationSpaceMotion & SpaceMotion,double AbsoluteTime) const
```

[Разбор связанной реализации](symbols-0229.md#sym-228936)

Комментарий исходника

```
Calculates the simulation space motion data from the current state and SpaceMotion (which
holds the conditioning, the inertial-force amount, and the nested air/ether drag settings),
ready to be passed to RigParticleSimulation::Simulate.
```

<a id="sym-229235"></a>

## FRigDynamicsSimulationSpaceState::ConvertComponentSpacePositionToSimSpace

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsSimulationSpace.h, строка 41 · prototype

```
RigParticleSimulation::FSimVector FRigDynamicsSimulationSpaceState::ConvertComponentSpacePositionToSimSpace(const FVector & ComponentSpacePosition) const
```

[Разбор связанной реализации](symbols-0230.md#sym-229249)

Комментарий исходника

```
Convert a position from component space (where the hierarchy lives) into simulation
space (where particles live). Identity when SimulationSpace=Component.
```

<a id="sym-229236"></a>

## FRigDynamicsSimulationSpaceState::ConvertSimSpacePositionToComponentSpace

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsSimulationSpace.h, строка 44 · prototype

```
FVector FRigDynamicsSimulationSpaceState::ConvertSimSpacePositionToComponentSpace(const RigParticleSimulation::FSimVector & SimSpacePosition) const
```

[Разбор связанной реализации](symbols-0230.md#sym-229250)

Комментарий исходника

```
Convert a position from simulation space back to component space.
```

<a id="sym-229237"></a>

## FRigDynamicsSimulationSpaceState::ConvertComponentSpaceTransformToSimSpace

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsSimulationSpace.h, строка 47 · prototype

```
RigParticleSimulation::FSimTransform FRigDynamicsSimulationSpaceState::ConvertComponentSpaceTransformToSimSpace(const FTransform & ComponentSpaceTransform) const
```

[Разбор связанной реализации](symbols-0230.md#sym-229251)

Комментарий исходника

```
Convert a transform from component space into simulation space (rotation + translation, no scale).
```

<a id="sym-229238"></a>

## FRigDynamicsSimulationSpaceState::ConvertSimSpaceTransformToComponentSpace

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsSimulationSpace.h, строка 50 · prototype

```
FTransform FRigDynamicsSimulationSpaceState::ConvertSimSpaceTransformToComponentSpace(const RigParticleSimulation::FSimTransform & SimSpaceTransform) const
```

[Разбор связанной реализации](symbols-0230.md#sym-229252)

Комментарий исходника

```
Convert a transform from simulation space back to component space.
```

<a id="sym-229239"></a>

## FRigDynamicsSimulationSpaceState::ConvertWorldVectorToSimSpace

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsSimulationSpace.h, строка 53 · prototype

```
RigParticleSimulation::FSimVector FRigDynamicsSimulationSpaceState::ConvertWorldVectorToSimSpace(const FVector & WorldVector) const
```

[Разбор связанной реализации](symbols-0230.md#sym-229253)

Комментарий исходника

```
Convert a direction/velocity vector from world space into simulation space.
```

<a id="sym-229240"></a>

## FRigDynamicsSimulationSpaceState::ConvertComponentSpaceVectorToSimSpace

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsSimulationSpace.h, строка 56 · prototype

```
RigParticleSimulation::FSimVector FRigDynamicsSimulationSpaceState::ConvertComponentSpaceVectorToSimSpace(const FVector & ComponentSpaceVector) const
```

[Разбор связанной реализации](symbols-0230.md#sym-229254)

Комментарий исходника

```
Convert a direction/velocity vector from component space into simulation space.
```

<a id="sym-229241"></a>

## FRigDynamicsSimulationSpaceState::ConvertWorldSpaceTransformToSimSpace

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsSimulationSpace.h, строка 59 · prototype

```
RigParticleSimulation::FSimTransform FRigDynamicsSimulationSpaceState::ConvertWorldSpaceTransformToSimSpace(const FTransform & WorldSpaceTransform) const
```

[Разбор связанной реализации](symbols-0230.md#sym-229255)

Комментарий исходника

```
Convert a transform from world space into simulation space (rotation + translation, no scale).
```

<a id="sym-229242"></a>

## FRigDynamicsSimulationSpaceState::GetComponentTM

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsSimulationSpace.h, строка 63 · function

```
const FTransform & FRigDynamicsSimulationSpaceState::GetComponentTM() const
```

Границы Ctags · строки 63–63

```
63 Возвращает ComponentTM
```

<a id="sym-229243"></a>

## FRigDynamicsSimulationSpaceState::GetLinearVelocity

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsSimulationSpace.h, строка 67 · function

```
const FVector & FRigDynamicsSimulationSpaceState::GetLinearVelocity() const
```

Границы Ctags · строки 67–67

```
67 Возвращает LinearVelocity
```

<a id="sym-229244"></a>

## FRigDynamicsSimulationSpaceState::GetAngularVelocity

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsSimulationSpace.h, строка 70 · function

```
const FVector & FRigDynamicsSimulationSpaceState::GetAngularVelocity() const
```

Границы Ctags · строки 70–70

```
70 Возвращает AngularVelocity
```

<a id="sym-229245"></a>

## FRigDynamicsSimulationSpaceState::GetLinearAcceleration

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsSimulationSpace.h, строка 73 · function

```
const FVector & FRigDynamicsSimulationSpaceState::GetLinearAcceleration() const
```

Границы Ctags · строки 73–73

```
73 Возвращает LinearAcceleration
```

<a id="sym-229246"></a>

## FRigDynamicsSimulationSpaceState::GetAngularAcceleration

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsSimulationSpace.h, строка 76 · function

```
const FVector & FRigDynamicsSimulationSpaceState::GetAngularAcceleration() const
```

Границы Ctags · строки 76–76

```
76 Возвращает AngularAcceleration
```

<a id="sym-229247"></a>

## FRigDynamicsSimulationSpaceState::WasTeleportDetectedInLastUpdate

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsSimulationSpace.h, строка 81 · function

```
bool FRigDynamicsSimulationSpaceState::WasTeleportDetectedInLastUpdate() const
```

AST · строки 81–81

```
81 Возвращает bTeleportDetectedInLastUpdate
```

<a id="sym-229248"></a>

## FRigDynamicsSimulationSpaceState::RecomputeCompositeTransforms

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsSimulationSpace.h, строка 86 · prototype

```
void FRigDynamicsSimulationSpaceState::RecomputeCompositeTransforms()
```

[Разбор связанной реализации](symbols-0229.md#sym-228935)

Комментарий исходника

```
Called when the component/simulation TMs have been updated
```

<a id="sym-229249"></a>

## FRigDynamicsSimulationSpaceState::ConvertComponentSpacePositionToSimSpace

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsSimulationSpace.h, строка 130 · function

```
RigParticleSimulation::FSimVector FRigDynamicsSimulationSpaceState::ConvertComponentSpacePositionToSimSpace(const FVector & ComponentSpacePosition) const
```

AST · строки 130–135

```
133 Возвращает RigParticleSimulation::FSimVector( ComponentToSimSpaceTM.TransformPositionNoScale(ComponentSpacePosition))
```

<a id="sym-229250"></a>

## FRigDynamicsSimulationSpaceState::ConvertSimSpacePositionToComponentSpace

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsSimulationSpace.h, строка 138 · function

```
FVector FRigDynamicsSimulationSpaceState::ConvertSimSpacePositionToComponentSpace(const RigParticleSimulation::FSimVector & SimSpacePosition) const
```

AST · строки 138–142

```
141 Возвращает SimToComponentSpaceTM.TransformPositionNoScale(FVector(SimSpacePosition))
```

<a id="sym-229251"></a>

## FRigDynamicsSimulationSpaceState::ConvertComponentSpaceTransformToSimSpace

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsSimulationSpace.h, строка 145 · function

```
RigParticleSimulation::FSimTransform FRigDynamicsSimulationSpaceState::ConvertComponentSpaceTransformToSimSpace(const FTransform & ComponentSpaceTransform) const
```

AST · строки 145–151

```
148 Объявляет — FTransform Result = ComponentSpaceTransform * ComponentToSimSpaceTM;
149 Вызывает Result.SetScale3D(FVector::OneVector)
150 Возвращает RigParticleSimulation::FSimTransform(Result)
```

<a id="sym-229252"></a>

## FRigDynamicsSimulationSpaceState::ConvertSimSpaceTransformToComponentSpace

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsSimulationSpace.h, строка 154 · function

```
FTransform FRigDynamicsSimulationSpaceState::ConvertSimSpaceTransformToComponentSpace(const RigParticleSimulation::FSimTransform & SimSpaceTransform) const
```

AST · строки 154–160

```
157 Объявляет — FTransform Result = FTransform(SimSpaceTransform) * SimToComponentSpaceTM;
158 Вызывает Result.SetScale3D(FVector::OneVector)
159 Возвращает Result
```

<a id="sym-229253"></a>

## FRigDynamicsSimulationSpaceState::ConvertWorldVectorToSimSpace

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsSimulationSpace.h, строка 163 · function

```
RigParticleSimulation::FSimVector FRigDynamicsSimulationSpaceState::ConvertWorldVectorToSimSpace(const FVector & WorldVector) const
```

AST · строки 163–168

```
166 Возвращает RigParticleSimulation::FSimVector( SimulationSpaceTM.InverseTransformVectorNoScale(WorldVector))
```

<a id="sym-229254"></a>

## FRigDynamicsSimulationSpaceState::ConvertComponentSpaceVectorToSimSpace

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsSimulationSpace.h, строка 171 · function

```
RigParticleSimulation::FSimVector FRigDynamicsSimulationSpaceState::ConvertComponentSpaceVectorToSimSpace(const FVector & ComponentSpaceVector) const
```

AST · строки 171–176

```
174 Возвращает RigParticleSimulation::FSimVector( ComponentToSimSpaceTM.TransformVectorNoScale(ComponentSpaceVector))
```

<a id="sym-229255"></a>

## FRigDynamicsSimulationSpaceState::ConvertWorldSpaceTransformToSimSpace

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsSimulationSpace.h, строка 179 · function

```
RigParticleSimulation::FSimTransform FRigDynamicsSimulationSpaceState::ConvertWorldSpaceTransformToSimSpace(const FTransform & WorldSpaceTransform) const
```

AST · строки 179–185

```
182 Объявляет — FTransform Result = WorldSpaceTransform * SimulationSpaceTM.Inverse();
183 Вызывает Result.SetScale3D(FVector::OneVector)
184 Возвращает RigParticleSimulation::FSimTransform(Result)
```

<a id="sym-229256"></a>

## FRigDynamicsSolverComponent::DECLARE_RIG_COMPONENT_METHODS

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsSolverComponent.h, строка 25 · prototype

```
FRigDynamicsSolverComponent::DECLARE_RIG_COMPONENT_METHODS(FRigDynamicsSolverComponent)
```

[Одноимённые определения макроса](macros.md#macro-358)

<a id="sym-229257"></a>

## FRigDynamicsSolverComponent::Save

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsSolverComponent.h, строка 63 · prototype

```
UE_API void FRigDynamicsSolverComponent::Save(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0230.md#sym-229006)

<a id="sym-229258"></a>

## FRigDynamicsSolverComponent::Load

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsSolverComponent.h, строка 64 · prototype

```
UE_API void FRigDynamicsSolverComponent::Load(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0230.md#sym-229007)

<a id="sym-229259"></a>

## FRigDynamicsSolverComponent::GetDefaultComponentName

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsSolverComponent.h, строка 66 · function

```
FName FRigDynamicsSolverComponent::GetDefaultComponentName() const
```

Возвращает результат GetDefaultName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–66

```
66 Возвращает GetDefaultName()
```

<a id="sym-229260"></a>

## FRigDynamicsSolverComponent::GetDefaultName

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsSolverComponent.h, строка 67 · function

```
FName FRigDynamicsSolverComponent::GetDefaultName()
```

Возвращает результат TEXT с аргументами "DynamicsSolver". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–67

```
67 Возвращает TEXT("DynamicsSolver")
```

<a id="sym-229261"></a>

## FRigDynamicsSolverComponent::GetDynamicsSolver

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsSolverComponent.h, строка 70 · prototype

```
FRigDynamicsSolver * FRigDynamicsSolverComponent::GetDynamicsSolver() const
```

[Разбор связанной реализации](symbols-0230.md#sym-229008)

Комментарий исходника

```
This will make the internally owned solver if necessary, and return it
```

<a id="sym-229262"></a>

## FRigDynamicsSolverComponent::Serialize

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsSolverComponent.h, строка 73 · prototype

```
void FRigDynamicsSolverComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0230.md#sym-229005)

<a id="sym-229263"></a>

## FRigUnit_SpawnDynamicsSolver::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsSolverExecution.h, строка 28 · prototype

```
FRigUnit_SpawnDynamicsSolver::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229264"></a>

## FRigUnit_SpawnDynamicsSolver::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsSolverExecution.h, строка 31 · prototype

```
FRigUnit_SpawnDynamicsSolver::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229265"></a>

## FRigUnit_SpawnDynamicsSolver1::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsSolverExecution.h, строка 71 · prototype

```
FRigUnit_SpawnDynamicsSolver1::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229266"></a>

## FRigUnit_GetDynamicsSolverExists::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsSolverExecution.h, строка 113 · prototype

```
FRigUnit_GetDynamicsSolverExists::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229267"></a>

## FRigUnit_InstantiateDynamics::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsSolverExecution.h, строка 136 · prototype

```
FRigUnit_InstantiateDynamics::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229268"></a>

## FRigUnit_StepDynamicsSolver::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsSolverExecution.h, строка 153 · prototype

```
FRigUnit_StepDynamicsSolver::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229269"></a>

## FRigUnit_HierarchySetDynamicsSolverSettings::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsSolverExecution.h, строка 202 · prototype

```
FRigUnit_HierarchySetDynamicsSolverSettings::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229270"></a>

## FRigUnit_HierarchyGetDynamicsSolverSettings::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsSolverExecution.h, строка 222 · prototype

```
FRigUnit_HierarchyGetDynamicsSolverSettings::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229271"></a>

## FRigUnit_HierarchySetDynamicsSolverGravity::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsSolverExecution.h, строка 242 · prototype

```
FRigUnit_HierarchySetDynamicsSolverGravity::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229272"></a>

## FRigUnit_HierarchyGetDynamicsSolverGravity::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsSolverExecution.h, строка 262 · prototype

```
FRigUnit_HierarchyGetDynamicsSolverGravity::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229273"></a>

## FRigUnit_HierarchySetDynamicsSolverMaxTimeStep::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsSolverExecution.h, строка 282 · prototype

```
FRigUnit_HierarchySetDynamicsSolverMaxTimeStep::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229274"></a>

## FRigUnit_HierarchyGetDynamicsSolverMaxTimeStep::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsSolverExecution.h, строка 302 · prototype

```
FRigUnit_HierarchyGetDynamicsSolverMaxTimeStep::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229275"></a>

## FRigUnit_HierarchySetDynamicsSolverMaxNumSteps::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsSolverExecution.h, строка 322 · prototype

```
FRigUnit_HierarchySetDynamicsSolverMaxNumSteps::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229276"></a>

## FRigUnit_HierarchyGetDynamicsSolverMaxNumSteps::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsSolverExecution.h, строка 342 · prototype

```
FRigUnit_HierarchyGetDynamicsSolverMaxNumSteps::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229277"></a>

## FRigUnit_HierarchySetDynamicsSolverNumIterations::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsSolverExecution.h, строка 362 · prototype

```
FRigUnit_HierarchySetDynamicsSolverNumIterations::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229278"></a>

## FRigUnit_HierarchyGetDynamicsSolverNumIterations::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsSolverExecution.h, строка 382 · prototype

```
FRigUnit_HierarchyGetDynamicsSolverNumIterations::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229279"></a>

## FRigUnit_HierarchySetDynamicsSolverNumConstraintSubIterations::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsSolverExecution.h, строка 402 · prototype

```
FRigUnit_HierarchySetDynamicsSolverNumConstraintSubIterations::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229280"></a>

## FRigUnit_HierarchyGetDynamicsSolverNumConstraintSubIterations::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsSolverExecution.h, строка 422 · prototype

```
FRigUnit_HierarchyGetDynamicsSolverNumConstraintSubIterations::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229281"></a>

## FRigUnit_HierarchySetDynamicsSolverSpaceMotion::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsSolverExecution.h, строка 443 · prototype

```
FRigUnit_HierarchySetDynamicsSolverSpaceMotion::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229282"></a>

## FRigUnit_HierarchyGetDynamicsSolverSpaceMotion::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsSolverExecution.h, строка 463 · prototype

```
FRigUnit_HierarchyGetDynamicsSolverSpaceMotion::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229283"></a>

## FRigUnit_HierarchySetDynamicsSolverTeleportDetection::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsSolverExecution.h, строка 483 · prototype

```
FRigUnit_HierarchySetDynamicsSolverTeleportDetection::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229284"></a>

## FRigUnit_HierarchyGetDynamicsSolverTeleportDetection::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsSolverExecution.h, строка 503 · prototype

```
FRigUnit_HierarchyGetDynamicsSolverTeleportDetection::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229285"></a>

## FRigUnit_GetDynamicsSolverData::RIGVM_METHOD

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigDynamicsSolverExecution.h, строка 524 · prototype

```
FRigUnit_GetDynamicsSolverData::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229286"></a>

## RigParticleSimulation::FBoxShape::Update

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigParticleSimulation.h, строка 224 · function

```
void RigParticleSimulation::FBoxShape::Update(const FSimTransform & InTM,const FSimVector & InExtents)
```

AST · строки 224–228

```
226 Записывает в TM значение InTM
227 Записывает в Extents значение InExtents
```

<a id="sym-229287"></a>

## RigParticleSimulation::FCapsuleShape::Update

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigParticleSimulation.h, строка 238 · function

```
void RigParticleSimulation::FCapsuleShape::Update(const FSimTransform & InTM,float InLength,float InRadius)
```

AST · строки 238–243

```
240 Записывает в TM значение InTM
241 Записывает в Length значение InLength
242 Записывает в Radius значение InRadius
```

<a id="sym-229288"></a>

## RigParticleSimulation::FPlaneShape::Update

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigParticleSimulation.h, строка 255 · function

```
void RigParticleSimulation::FPlaneShape::Update(const FSimTransform & InTM,const FSimVector2D & InExtents)
```

AST · строки 255–259

```
257 Записывает в TM значение InTM
258 Записывает в Extents значение InExtents
```

<a id="sym-229289"></a>

## RigParticleSimulation::UpdateParticle

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigParticleSimulation.h, строка 392 · prototype

```
UE_API void RigParticleSimulation::UpdateParticle(FSimulationState & State,int32 Index,float InMass,float InGravityMultiplier,float InRadius,float InDamping,bool bInScaleDampingByInverseMass,bool bInCollideWithColliders)
```

[Разбор связанной реализации](symbols-0230.md#sym-229305)

Комментарий исходника

```
======================================================================================================================
Optionally updates a single particle's simulation properties for the current frame. If the values
have changed, it should be called once per particle, before simulation.

Index                          - particle index into the simulation state arrays
InMass                         - particle mass (used with movement type to compute InvMass)
InGravityMultiplier            - scales solver gravity for this particle
InRadius                       - collision radius
InDamping                      - air/ether drag rate in 1/time (zero disables per-particle drag)
bInScaleDampingByInverseMass   - true scales damping by InvMass (drag-like), false leaves it mass-independent
bInCollideWithColliders        - false disables collider contacts for this particle
======================================================================================================================
```

<a id="sym-229290"></a>

## RigParticleSimulation::UpdateParticleTarget

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigParticleSimulation.h, строка 422 · prototype

```
UE_API void RigParticleSimulation::UpdateParticleTarget(FSimulationState & State,int32 Index,float InvDeltaTime,const FSimVector & InTargetPosition,float InStrength,float InDampingRatio,float InExtraDamping,float InTargetVelocityInfluence,float InTargetMode,float InAngleLimit,float InAngleLimitStrength,bool bInAccelerationMode)
```

[Разбор связанной реализации](symbols-0230.md#sym-229049)

Комментарий исходника

```
======================================================================================================================
Updates a single particle's target position and properties for the current frame. Should be
called once per particle per update, unless the values and target position haven't changed
for two updates (since velocity is calculated)

Index                     - particle index into the simulation state arrays
InvDeltaTime              - 1 / DeltaTime (or 0 if DeltaTime is near zero)
InTargetPosition          - world-space target position from animation
InStrength                - target tracking oscillation frequency
InDampingRatio            - target tracking damping ratio
InExtraDamping            - additional damping
InTargetVelocityInfluence - how much target velocity contributes to damping
InTargetMode              - 0 = SimSpace, 1 = directional, blend in between
InAngleLimit              - max deviation from target direction in degrees
InAngleLimitStrength      - oscillation frequency for the angle limit softness
bInAccelerationMode       - target tracking only. True (default): compliance/damping cancel mass so
frequency is mass-independent. False: spring/damper acts as a true force;
heavier particles oscillate slower. The angle-limit constraint is always
acceleration-mode regardless of this flag.
======================================================================================================================
```

<a id="sym-229291"></a>

## RigParticleSimulation::UpdateCollider

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigParticleSimulation.h, строка 440 · prototype

```
UE_API void RigParticleSimulation::UpdateCollider(FSimulationState & State,int32 Index,const FSimTransform & TM)
```

[Разбор связанной реализации](symbols-0230.md#sym-229303)

Комментарий исходника

```
======================================================================================================================
Updates a single collider for the current frame. Should be called once per collider per update,
unless the values and target position haven't changed for two updates
======================================================================================================================
```

<a id="sym-229292"></a>

## RigParticleSimulation::UpdateConfiner

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigParticleSimulation.h, строка 446 · prototype

```
UE_API void RigParticleSimulation::UpdateConfiner(FSimulationState & State,int32 Index,const FSimTransform & TM)
```

[Разбор связанной реализации](symbols-0230.md#sym-229304)

Комментарий исходника

```
======================================================================================================================
Updates a single confiner's transform for the current frame. Shares FShapeCollection's transform
interpolation (PreviousTM -> TargetTM -> TM). Should be called once per confiner per update.
======================================================================================================================
```

<a id="sym-229293"></a>

## RigParticleSimulation::UpdateSkeletalConstraint

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigParticleSimulation.h, строка 452 · prototype

```
UE_API void RigParticleSimulation::UpdateSkeletalConstraint(FSimulationState & State,int32 Index)
```

[Разбор связанной реализации](symbols-0230.md#sym-229299)

Комментарий исходника

```
======================================================================================================================
Updates a single skeletal (bone-chain) distance constraint's target distance from the current
particle target positions. Call once per constraint per update when bone lengths may change (but skip if they can't).
======================================================================================================================
```

<a id="sym-229294"></a>

## RigParticleSimulation::UpdateHardDistanceConstraint

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigParticleSimulation.h, строка 459 · prototype

```
UE_API void RigParticleSimulation::UpdateHardDistanceConstraint(FSimulationState & State,int32 Index,float InLengthMultiplier,float InExtraLength)
```

[Разбор связанной реализации](symbols-0230.md#sym-229300)

Комментарий исходника

```
======================================================================================================================
Updates a single user-defined hard distance constraint for the current frame. Recomputes the
target distance from particle target positions, scaled by InLengthMultiplier and offset by
InExtraLength. Call once per constraint per update when values have changed.
======================================================================================================================
```

<a id="sym-229295"></a>

## RigParticleSimulation::UpdateSoftDistanceConstraint

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigParticleSimulation.h, строка 468 · prototype

```
UE_API void RigParticleSimulation::UpdateSoftDistanceConstraint(FSimulationState & State,int32 Index,float InLengthMultiplier,float InExtraLength,float InStrength,float InDampingRatio,float InExtraDamping,bool bInAccelerationMode)
```

[Разбор связанной реализации](symbols-0230.md#sym-229301)

Комментарий исходника

```
======================================================================================================================
Updates a single user-defined soft distance constraint for the current frame. Recomputes the
target distance and compliance/damping from the given parameters. Call once per constraint per
update when values have changed. bInAccelerationMode true (default) cancels mass from the
compliance/damping so natural frequency is mass-independent; false makes it a force-mode spring.
======================================================================================================================
```

<a id="sym-229296"></a>

## RigParticleSimulation::UpdateConeLimit

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigParticleSimulation.h, строка 477 · prototype

```
UE_API void RigParticleSimulation::UpdateConeLimit(FSimulationState & State,int32 Index,float InAngleDegrees,float InStrength,float InDampingRatio)
```

[Разбор связанной реализации](symbols-0230.md#sym-229302)

Комментарий исходника

```
======================================================================================================================
Updates a single cone limit for the current frame. Recomputes the angle limit and
compliance/damping from the given parameters. Call once per cone limit per update when values
have changed.
======================================================================================================================
```

<a id="sym-229297"></a>

## RigParticleSimulation::Simulate

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigParticleSimulation.h, строка 489 · prototype

```
UE_API void RigParticleSimulation::Simulate(FSimulationState & SimulationState,const FSolverSettings & SolverSettings,const FSimulationSpaceMotion & SimulationSpaceMotion,float DeltaTime)
```

[Разбор связанной реализации](symbols-0230.md#sym-229051)

Комментарий исходника

```
======================================================================================================================
Runs the simulation for one frame. Internally substeps according to MaxTimeStep/MaxNumSteps.
The caller should have called the Update functions above to set particle targets, constraint
distances, and collider transforms for the current frame before calling this.
Particles should be in root-to-leaf order (see SortParticlesRootToLeaf) so that parent
particles are processed before their children during constraint solving and readback.
SimulationSpaceMotion is used to pass information about movement of the simulation space itself
so that effects of non-inertial motion etc can be applied to the simulated particles.
======================================================================================================================
```

<a id="sym-229298"></a>

## RigParticleSimulation::SortParticlesRootToLeaf

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigParticleSimulation.h, строка 504 · prototype

```
UE_API TArray<int32> RigParticleSimulation::SortParticlesRootToLeaf(FSimulationState & State)
```

[Разбор связанной реализации](symbols-0230.md#sym-229052)

Комментарий исходника

```
======================================================================================================================
Sorts all particle-parallel arrays in the simulation state into root-to-leaf (BFS) order.
After sorting, ParticleInfos[i].ParentParticleIndex < i for all non-root particles.
All stored particle index references are remapped (ParentParticleIndex, constraint
ParentIndex/ChildIndex, and particle-to-particle collision indices), so this can be called
at any point after particles and their parent indices have been set up.
Returns the permutation: Result[new_index] = old_index, so the caller can reorder any
additional parallel arrays it owns outside FSimulationState.
======================================================================================================================
```

<a id="sym-229299"></a>

## RigParticleSimulation::UpdateSkeletalConstraint

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigParticleSimulation.h, строка 511 · function

```
void RigParticleSimulation::UpdateSkeletalConstraint(FSimulationState & State,const int32 Index)
```

AST · строки 511–519

```
513 Вызывает check(State.SkeletalConstraintInfos.IsValidIndex(Index))
514 Объявляет — const FHardDistanceConstraintInfo& Info = State.SkeletalConstraintInfos[Index];
515 Вызывает check(State.ParticleInfos.IsValidIndex(Info.ParentIndex) && State.ParticleInfos.IsValidIndex(Info.ChildIndex))
516 Объявляет — const FSimVector& ParentPos = State.ParticleInfos[Info.ParentIndex].TargetPosition;
517 Объявляет — const FSimVector& ChildPos = State.ParticleInfos[Info.ChildIndex].TargetPosition;
518 Записывает в State.SkeletalConstraints[Index].TargetDistance значение FSimVector::Dist(ParentPos, ChildPos)
```

<a id="sym-229300"></a>

## RigParticleSimulation::UpdateHardDistanceConstraint

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigParticleSimulation.h, строка 522 · function

```
void RigParticleSimulation::UpdateHardDistanceConstraint(FSimulationState & State,const int32 Index,const float InLengthMultiplier,const float InExtraLength)
```

AST · строки 522–532

```
525 Вызывает check(State.HardDistanceConstraintInfos.IsValidIndex(Index))
526 Объявляет — const FHardDistanceConstraintInfo& Info = State.HardDistanceConstraintInfos[Index];
527 Вызывает check(State.ParticleInfos.IsValidIndex(Info.ParentIndex) && State.ParticleInfos.IsValidIndex(Info.ChildIndex))
528 Объявляет — const FSimVector& ParentPos = State.ParticleInfos[Info.ParentIndex].TargetPosition;
529 Объявляет — const FSimVector& ChildPos = State.ParticleInfos[Info.ChildIndex].TargetPosition;
530 Записывает в State.HardDistanceConstraints[Index].TargetDistance значение FSimVector::Dist(ParentPos, ChildPos) * InLengthMultiplier + InExtraLength
```

<a id="sym-229301"></a>

## RigParticleSimulation::UpdateSoftDistanceConstraint

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigParticleSimulation.h, строка 535 · function

```
void RigParticleSimulation::UpdateSoftDistanceConstraint(FSimulationState & State,const int32 Index,const float InLengthMultiplier,const float InExtraLength,const float InStrength,const float InDampingRatio,const float InExtraDamping,const bool bInAccelerationMode)
```

AST · строки 535–566

```
539 Вызывает check(State.SoftDistanceConstraintInfos.IsValidIndex(Index))
540 Объявляет — const FSoftDistanceConstraintInfo& Info = State.SoftDistanceConstraintInfos[Index];
541 Вызывает check(State.ParticleInfos.IsValidIndex(Info.ParentIndex) && State.ParticleInfos.IsValidIndex(Info.ChildIndex))
542 Объявляет — const FSimVector& ParentPos = State.ParticleInfos[Info.ParentIndex].TargetPosition;
543 Объявляет — const FSimVector& ChildPos = State.ParticleInfos[Info.ChildIndex].TargetPosition;
544 Объявляет — FSoftDistanceConstraint& Constraint = State.SoftDistanceConstraints[Index];
545 Записывает в Constraint.TargetDistance значение FSimVector::Dist(ParentPos, ChildPos) * InLengthMultiplier + InExtraLength
549 Объявляет — const float Strength = FMath::Max(InStrength, 0.0f);
550 Объявляет — const float W = Strength * TWO_PI;
551 Объявляет — const float WSquaredSafe = FMath::Max(W * W, KINDA_SMALL_NUMBER);
552 Если (bInAccelerationMode)
555   Объявляет — const float InvMassSum = State.Particles[Info.ParentIndex].InvMass + State.Particles[Info.ChildIndex].InvMass;
557   Записывает в Constraint.Compliance значение InvMassSum / WSquaredSafe
558   Записывает в Constraint.Damping значение (2.0f * InDampingRatio * W + InExtraDamping) / FMath::Max(InvMassSum, KINDA_SMALL_NUMBER)
560 Иначе
563   Записывает в Constraint.Compliance значение 1.0f / WSquaredSafe
564   Записывает в Constraint.Damping значение 2.0f * InDampingRatio * W + InExtraDamping
```

<a id="sym-229302"></a>

## RigParticleSimulation::UpdateConeLimit

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigParticleSimulation.h, строка 569 · function

```
void RigParticleSimulation::UpdateConeLimit(FSimulationState & State,const int32 Index,const float InAngleDegrees,const float InStrength,const float InDampingRatio)
```

AST · строки 569–587

```
573 Вызывает check(State.ConeLimitInfos.IsValidIndex(Index))
574 Объявляет — const FConeLimitInfo& Info = State.ConeLimitInfos[Index];
575 Вызывает check(State.Particles.IsValidIndex(Info.GrandparentIndex) && State.Particles.IsValidIndex(Info.ParentIndex) && State.Particles.IsValidIndex(Info.ChildIndex))
577 Объявляет — FConeLimit& ConeLimit = State.ConeLimits[Index];
578 Записывает в ConeLimit.Angle значение FMath::DegreesToRadians(InAngleDegrees)
581 Объявляет — const float Strength = FMath::Max(InStrength, 0.0f);
582 Объявляет — const float W = Strength * TWO_PI;
583 Объявляет — const float InvMassSum = State.Particles[Info.GrandparentIndex].InvMass + State.Particles[Info.ParentIndex].InvMass + State.Particles[Info.ChildIndex].InvMass;
585 Записывает в ConeLimit.Compliance значение InvMassSum / FMath::Max(W * W, KINDA_SMALL_NUMBER)
586 Записывает в ConeLimit.Damping значение (2.0f * InDampingRatio * W) / FMath::Max(InvMassSum, KINDA_SMALL_NUMBER)
```

<a id="sym-229303"></a>

## RigParticleSimulation::UpdateCollider

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigParticleSimulation.h, строка 590 · function

```
void RigParticleSimulation::UpdateCollider(FSimulationState & State,int32 Index,const FSimTransform & TM)
```

AST · строки 590–596

```
592 Вызывает check(State.Colliders.IsValidIndex(Index))
593 Объявляет — RigParticleSimulation::FShapeCollection& Collider = State.Colliders[Index];
594 Записывает в Collider.PreviousTM значение Collider.TargetTM
595 Записывает в Collider.TargetTM значение TM
```

<a id="sym-229304"></a>

## RigParticleSimulation::UpdateConfiner

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigParticleSimulation.h, строка 599 · function

```
void RigParticleSimulation::UpdateConfiner(FSimulationState & State,int32 Index,const FSimTransform & TM)
```

AST · строки 599–605

```
601 Вызывает check(State.Confiners.IsValidIndex(Index))
602 Объявляет — RigParticleSimulation::FShapeCollection& Confiner = State.Confiners[Index];
603 Записывает в Confiner.PreviousTM значение Confiner.TargetTM
604 Записывает в Confiner.TargetTM значение TM
```

<a id="sym-229305"></a>

## RigParticleSimulation::UpdateParticle

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Public/RigParticleSimulation.h, строка 608 · function

```
void RigParticleSimulation::UpdateParticle(FSimulationState & State,const int32 Index,const float InMass,const float InGravityMultiplier,const float InRadius,const float InDamping,const bool bInScaleDampingByInverseMass,const bool bInCollideWithColliders)
```

AST · строки 608–628

```
618 Вызывает check(State.ParticleInfos.IsValidIndex(Index) && State.Particles.IsValidIndex(Index) && State.ParticleColliders.IsValidIndex(Index))
620 Объявляет — FParticleInfo& Info = State.ParticleInfos[Index];
621 Записывает в Info.GravityMultiplier значение InGravityMultiplier
622 Записывает в Info.Damping значение InDamping
623 Записывает в Info.bScaleDampingByInverseMass значение bInScaleDampingByInverseMass
624 Записывает в State.Particles[Index].InvMass значение (Info.MovementType == ERigParticleSimulationMovementType::Simulated) ? 1.0f / FMath::Max(InMass, KINDA_SMALL_NUMBER) : 0.0f
626 Записывает в State.ParticleColliders[Index].Radius значение InRadius
627 Записывает в State.ParticleColliders[Index].bCollideWithColliders значение bInCollideWithColliders
```

<a id="sym-229306"></a>

## ControlRigDynamicsEditor::FCVarSimpleToggleBinding::FCVarSimpleToggleBinding

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.cpp, строка 20 · function

```
ControlRigDynamicsEditor::FCVarSimpleToggleBinding::FCVarSimpleToggleBinding(const FString & InCVarName,const FText & InTooltip)
```

AST · строки 20–24

```
21 Инициализирует — : Tooltip(InTooltip)
23 Записывает в CachedCVar значение IConsoleManager::Get().FindConsoleVariable(*InCVarName)
```

<a id="sym-229307"></a>

## ControlRigDynamicsEditor::FCVarSimpleToggleBinding::~FCVarSimpleToggleBinding

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.cpp, строка 27 · function

```
ControlRigDynamicsEditor::FCVarSimpleToggleBinding::~FCVarSimpleToggleBinding()
```

AST · строки 27–33

```
29 Если (CachedCVar && OnChangedHandle.IsValid())
31   Вызывает CachedCVar->OnChangedDelegate().Remove(OnChangedHandle)
```

<a id="sym-229308"></a>

## ControlRigDynamicsEditor::FCVarSimpleToggleBinding::Initialize

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.cpp, строка 36 · function

```
void ControlRigDynamicsEditor::FCVarSimpleToggleBinding::Initialize(TWeakPtr<SWidget> InOwnerWidget)
```

AST · строки 36–44

```
38 Записывает в OwnerWidget значение InOwnerWidget
39 Если (CachedCVar && !OnChangedHandle.IsValid())
41   Записывает в OnChangedHandle значение CachedCVar->OnChangedDelegate().AddSP( AsShared(), &FCVarSimpleToggleBinding::HandleCVarChanged)
```

<a id="sym-229309"></a>

## ControlRigDynamicsEditor::FCVarSimpleToggleBinding::BuildOverrideCell

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.cpp, строка 47 · function

```
TSharedRef<SWidget> ControlRigDynamicsEditor::FCVarSimpleToggleBinding::BuildOverrideCell()
```

Возвращает результат SNew с аргументами SSpacer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–51

```
50 Возвращает SNew(SSpacer)
```

<a id="sym-229310"></a>

## ControlRigDynamicsEditor::FCVarSimpleToggleBinding::BuildValueCell

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.cpp, строка 54 · function

```
TSharedRef<SWidget> ControlRigDynamicsEditor::FCVarSimpleToggleBinding::BuildValueCell()
```

AST · строки 54–61

```
56 Возвращает SNew(SCheckBox) .IsChecked(this, &FCVarSimpleToggleBinding::GetValueCheckState) .OnCheckStateChanged(this, &FCVarSimpleToggleBinding::OnValueCheckStateChanged) .IsEnabled(CachedCVar != nullptr) .ToolTipText(Tooltip)
```

<a id="sym-229311"></a>

## ControlRigDynamicsEditor::FCVarSimpleToggleBinding::HandleCVarChanged

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.cpp, строка 64 · function

```
void ControlRigDynamicsEditor::FCVarSimpleToggleBinding::HandleCVarChanged(IConsoleVariable *)
```

AST · строки 64–70

```
66 Если (TSharedPtr<SWidget> Owner = OwnerWidget.Pin())
68   Вызывает Owner->Invalidate(EInvalidateWidgetReason::Paint)
```

<a id="sym-229312"></a>

## ControlRigDynamicsEditor::FCVarSimpleToggleBinding::GetValueCheckState

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.cpp, строка 73 · function

```
ECheckBoxState ControlRigDynamicsEditor::FCVarSimpleToggleBinding::GetValueCheckState() const
```

AST · строки 73–80

```
75 Если (!CachedCVar)
77   Возвращает ECheckBoxState::Unchecked
79 Возвращает CachedCVar->GetInt() != 0 ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-229313"></a>

## ControlRigDynamicsEditor::FCVarSimpleToggleBinding::OnValueCheckStateChanged

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.cpp, строка 83 · function

```
void ControlRigDynamicsEditor::FCVarSimpleToggleBinding::OnValueCheckStateChanged(ECheckBoxState NewState)
```

AST · строки 83–91

```
85 Если (!CachedCVar)
87   Завершает вызов без значения
89 Объявляет — const int32 NewValue = (NewState == ECheckBoxState::Checked) ? 1 : 0;
90 Вызывает CachedCVar->Set(NewValue, ECVF_SetByConsole)
```

<a id="sym-229314"></a>

## ControlRigDynamicsEditor::FCVarOverrideToggleBinding::FCVarOverrideToggleBinding

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.cpp, строка 99 · function

```
ControlRigDynamicsEditor::FCVarOverrideToggleBinding::FCVarOverrideToggleBinding(const FString & InCVarName,const FText & InTooltip)
```

AST · строки 99–111

```
100 Инициализирует — : Tooltip(InTooltip)
102 Записывает в CachedCVar значение IConsoleManager::Get().FindConsoleVariable(*InCVarName)
103 Если (CachedCVar)
105   Объявляет — const int32 CurrentValue = CachedCVar->GetInt();
106   Если (CurrentValue == 0 || CurrentValue == 1)
108     Записывает в PendingValue значение CurrentValue
```

<a id="sym-229315"></a>

## ControlRigDynamicsEditor::FCVarOverrideToggleBinding::~FCVarOverrideToggleBinding

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.cpp, строка 114 · function

```
ControlRigDynamicsEditor::FCVarOverrideToggleBinding::~FCVarOverrideToggleBinding()
```

AST · строки 114–120

```
116 Если (CachedCVar && OnChangedHandle.IsValid())
118   Вызывает CachedCVar->OnChangedDelegate().Remove(OnChangedHandle)
```

<a id="sym-229316"></a>

## ControlRigDynamicsEditor::FCVarOverrideToggleBinding::Initialize

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.cpp, строка 123 · function

```
void ControlRigDynamicsEditor::FCVarOverrideToggleBinding::Initialize(TWeakPtr<SWidget> InOwnerWidget)
```

AST · строки 123–131

```
125 Записывает в OwnerWidget значение InOwnerWidget
126 Если (CachedCVar && !OnChangedHandle.IsValid())
128   Записывает в OnChangedHandle значение CachedCVar->OnChangedDelegate().AddSP( AsShared(), &FCVarOverrideToggleBinding::HandleCVarChanged)
```

<a id="sym-229317"></a>

## ControlRigDynamicsEditor::FCVarOverrideToggleBinding::BuildOverrideCell

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.cpp, строка 134 · function

```
TSharedRef<SWidget> ControlRigDynamicsEditor::FCVarOverrideToggleBinding::BuildOverrideCell()
```

AST · строки 134–141

```
136 Возвращает SNew(SCheckBox) .IsChecked(this, &FCVarOverrideToggleBinding::GetApplyCheckState) .OnCheckStateChanged(this, &FCVarOverrideToggleBinding::OnApplyCheckStateChanged) .IsEnabled(CachedCVar != nullptr) .ToolTipText(Tooltip)
```

<a id="sym-229318"></a>

## ControlRigDynamicsEditor::FCVarOverrideToggleBinding::BuildValueCell

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.cpp, строка 144 · function

```
TSharedRef<SWidget> ControlRigDynamicsEditor::FCVarOverrideToggleBinding::BuildValueCell()
```

AST · строки 144–151

```
146 Возвращает SNew(SCheckBox) .IsChecked(this, &FCVarOverrideToggleBinding::GetValueCheckState) .OnCheckStateChanged(this, &FCVarOverrideToggleBinding::OnValueCheckStateChanged) .IsEnabled(this, &FCVarOverrideToggleBinding::IsValueToggleEnabled) .ToolTipText(Tooltip)
```

<a id="sym-229319"></a>

## ControlRigDynamicsEditor::FCVarOverrideToggleBinding::HandleCVarChanged

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.cpp, строка 154 · function

```
void ControlRigDynamicsEditor::FCVarOverrideToggleBinding::HandleCVarChanged(IConsoleVariable *)
```

AST · строки 154–168

```
156 Если (CachedCVar)
158   Объявляет — const int32 CurrentValue = CachedCVar->GetInt();
159   Если (CurrentValue == 0 || CurrentValue == 1)
161     Записывает в PendingValue значение CurrentValue
164 Если (TSharedPtr<SWidget> Owner = OwnerWidget.Pin())
166   Вызывает Owner->Invalidate(EInvalidateWidgetReason::Paint)
```

<a id="sym-229320"></a>

## ControlRigDynamicsEditor::FCVarOverrideToggleBinding::GetApplyCheckState

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.cpp, строка 171 · function

```
ECheckBoxState ControlRigDynamicsEditor::FCVarOverrideToggleBinding::GetApplyCheckState() const
```

AST · строки 171–178

```
173 Если (!CachedCVar)
175   Возвращает ECheckBoxState::Unchecked
177 Возвращает CachedCVar->GetInt() >= 0 ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-229321"></a>

## ControlRigDynamicsEditor::FCVarOverrideToggleBinding::OnApplyCheckStateChanged

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.cpp, строка 181 · function

```
void ControlRigDynamicsEditor::FCVarOverrideToggleBinding::OnApplyCheckStateChanged(ECheckBoxState NewState)
```

AST · строки 181–195

```
183 Если (!CachedCVar)
185   Завершает вызов без значения
187 Если (NewState == ECheckBoxState::Checked)
189   Вызывает CachedCVar->Set(PendingValue, ECVF_SetByConsole)
191 Иначе
193   Вызывает CachedCVar->Set(-1, ECVF_SetByConsole)
```

<a id="sym-229322"></a>

## ControlRigDynamicsEditor::FCVarOverrideToggleBinding::GetValueCheckState

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.cpp, строка 198 · function

```
ECheckBoxState ControlRigDynamicsEditor::FCVarOverrideToggleBinding::GetValueCheckState() const
```

AST · строки 198–207

```
200 Если (!CachedCVar)
202   Возвращает ECheckBoxState::Unchecked
204 Объявляет — const int32 CurrentValue = CachedCVar->GetInt();
205 Объявляет — const int32 ValueToShow = (CurrentValue >= 0) ? CurrentValue : PendingValue;
206 Возвращает ValueToShow != 0 ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-229323"></a>

## ControlRigDynamicsEditor::FCVarOverrideToggleBinding::OnValueCheckStateChanged

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.cpp, строка 210 · function

```
void ControlRigDynamicsEditor::FCVarOverrideToggleBinding::OnValueCheckStateChanged(ECheckBoxState NewState)
```

AST · строки 210–221

```
212 Если (!CachedCVar)
214   Завершает вызов без значения
216 Записывает в PendingValue значение (NewState == ECheckBoxState::Checked) ? 1 : 0
217 Если (CachedCVar->GetInt() >= 0)
219   Вызывает CachedCVar->Set(PendingValue, ECVF_SetByConsole)
```

<a id="sym-229324"></a>

## ControlRigDynamicsEditor::FCVarOverrideToggleBinding::IsValueToggleEnabled

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.cpp, строка 224 · function

```
bool ControlRigDynamicsEditor::FCVarOverrideToggleBinding::IsValueToggleEnabled() const
```

AST · строки 224–227

```
226 Возвращает CachedCVar != nullptr && CachedCVar->GetInt() >= 0
```

<a id="sym-229325"></a>

## ControlRigDynamicsEditor::FCVarEnumDropdownBinding::FCVarEnumDropdownBinding

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.cpp, строка 235 · function

```
ControlRigDynamicsEditor::FCVarEnumDropdownBinding::FCVarEnumDropdownBinding(const FString & InCVarName,const FText & InTooltip,UEnum * InEnum,const FString & InDefaultWhenApplied)
```

AST · строки 235–270

```
240 Инициализирует — : Tooltip(InTooltip) , Enum(InEnum) , DefaultWhenApplied(InDefaultWhenApplied) , PendingValue(InDefaultWhenApplied)
245 Записывает в CachedCVar значение IConsoleManager::Get().FindConsoleVariable(*InCVarName)
248 Если (Enum)
250   Объявляет — const int32 NumEntries = Enum->NumEnums();
251   Цикл — for (int32 Index = 0; Index < NumEntries; ++Index)
253     Объявляет — const FString EntryShortName = Enum->GetNameStringByIndex(Index);
254     Если (EntryShortName.EndsWith(TEXT("_MAX")))
256       Переходит к следующей итерации — continue;
258     Вызывает Options.Add(MakeShared<FString>(EntryShortName))
262 Если (CachedCVar)
264   Объявляет — const FString CurrentValue = CachedCVar->GetString();
265   Если (!CurrentValue.IsEmpty() && FindOptionForString(CurrentValue).IsValid())
267     Записывает в PendingValue значение CurrentValue
```

<a id="sym-229326"></a>

## ControlRigDynamicsEditor::FCVarEnumDropdownBinding::~FCVarEnumDropdownBinding

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.cpp, строка 273 · function

```
ControlRigDynamicsEditor::FCVarEnumDropdownBinding::~FCVarEnumDropdownBinding()
```

AST · строки 273–279

```
275 Если (CachedCVar && OnChangedHandle.IsValid())
277   Вызывает CachedCVar->OnChangedDelegate().Remove(OnChangedHandle)
```

<a id="sym-229327"></a>

## ControlRigDynamicsEditor::FCVarEnumDropdownBinding::Initialize

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.cpp, строка 282 · function

```
void ControlRigDynamicsEditor::FCVarEnumDropdownBinding::Initialize(TWeakPtr<SWidget> InOwnerWidget)
```

AST · строки 282–290

```
284 Записывает в OwnerWidget значение InOwnerWidget
285 Если (CachedCVar && !OnChangedHandle.IsValid())
287   Записывает в OnChangedHandle значение CachedCVar->OnChangedDelegate().AddSP( AsShared(), &FCVarEnumDropdownBinding::HandleCVarChanged)
```

<a id="sym-229328"></a>

## ControlRigDynamicsEditor::FCVarEnumDropdownBinding::BuildOverrideCell

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.cpp, строка 293 · function

```
TSharedRef<SWidget> ControlRigDynamicsEditor::FCVarEnumDropdownBinding::BuildOverrideCell()
```

AST · строки 293–300

```
295 Возвращает SNew(SCheckBox) .IsChecked(this, &FCVarEnumDropdownBinding::GetApplyCheckState) .OnCheckStateChanged(this, &FCVarEnumDropdownBinding::OnApplyCheckStateChanged) .IsEnabled(CachedCVar != nullptr) .ToolTipText(Tooltip)
```

<a id="sym-229329"></a>

## ControlRigDynamicsEditor::FCVarEnumDropdownBinding::BuildValueCell

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.cpp, строка 303 · function

```
TSharedRef<SWidget> ControlRigDynamicsEditor::FCVarEnumDropdownBinding::BuildValueCell()
```

AST · строки 303–318

```
305 Объявляет — const TSharedPtr<FString> InitialSelection = FindOptionForString(PendingValue);
307 Возвращает SAssignNew(ComboWidget, SComboBox<TSharedPtr<FString>>) .OptionsSource(&Options) .InitiallySelectedItem(InitialSelection) .OnGenerateWidget(this, &FCVarEnumDropdownBinding::OnGenerateComboItem) .OnSelectionChanged(this, &FCVarEnumDropdownBinding::OnComboSelectionChanged) .IsEnabled(this, &FCVarEnumDropdownBinding::IsValueComboEnabled) .ToolTipText(Tooltip) [ SNew(STextBlock) .Text(this, &FCVarEnumDropdownBinding::GetComboSelectedText) ]
```

<a id="sym-229330"></a>

## ControlRigDynamicsEditor::FCVarEnumDropdownBinding::HandleCVarChanged

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.cpp, строка 321 · function

```
void ControlRigDynamicsEditor::FCVarEnumDropdownBinding::HandleCVarChanged(IConsoleVariable *)
```

AST · строки 321–342

```
323 Если (CachedCVar)
325   Объявляет — const FString CurrentValue = CachedCVar->GetString();
326   Если (!CurrentValue.IsEmpty())
328     Если (TSharedPtr<FString> Match = FindOptionForString(CurrentValue))
330       Записывает в PendingValue значение *Match
331       Если (ComboWidget.IsValid())
333         Вызывает ComboWidget->SetSelectedItem(Match)
338 Если (TSharedPtr<SWidget> Owner = OwnerWidget.Pin())
340   Вызывает Owner->Invalidate(EInvalidateWidgetReason::Paint)
```

<a id="sym-229331"></a>

## ControlRigDynamicsEditor::FCVarEnumDropdownBinding::GetApplyCheckState

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.cpp, строка 345 · function

```
ECheckBoxState ControlRigDynamicsEditor::FCVarEnumDropdownBinding::GetApplyCheckState() const
```

AST · строки 345–352

```
347 Если (!CachedCVar)
349   Возвращает ECheckBoxState::Unchecked
351 Возвращает CachedCVar->GetString().IsEmpty() ? ECheckBoxState::Unchecked : ECheckBoxState::Checked
```

<a id="sym-229332"></a>

## ControlRigDynamicsEditor::FCVarEnumDropdownBinding::OnApplyCheckStateChanged

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.cpp, строка 355 · function

```
void ControlRigDynamicsEditor::FCVarEnumDropdownBinding::OnApplyCheckStateChanged(ECheckBoxState NewState)
```

AST · строки 355–370

```
357 Если (!CachedCVar)
359   Завершает вызов без значения
361 Если (NewState == ECheckBoxState::Checked)
363   Объявляет — const FString ValueToSet = PendingValue.IsEmpty() ? DefaultWhenApplied : PendingValue;
364   Вызывает CachedCVar->Set(*ValueToSet, ECVF_SetByConsole)
366 Иначе
368   Вызывает CachedCVar->Set(TEXT(""), ECVF_SetByConsole)
```

<a id="sym-229333"></a>

## ControlRigDynamicsEditor::FCVarEnumDropdownBinding::IsValueComboEnabled

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.cpp, строка 373 · function

```
bool ControlRigDynamicsEditor::FCVarEnumDropdownBinding::IsValueComboEnabled() const
```

AST · строки 373–376

```
375 Возвращает CachedCVar != nullptr && !CachedCVar->GetString().IsEmpty()
```

<a id="sym-229334"></a>

## ControlRigDynamicsEditor::FCVarEnumDropdownBinding::OnGenerateComboItem

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.cpp, строка 379 · function

```
TSharedRef<SWidget> ControlRigDynamicsEditor::FCVarEnumDropdownBinding::OnGenerateComboItem(TSharedPtr<FString> InItem)
```

AST · строки 379–382

```
381 Возвращает SNew(STextBlock).Text(FText::FromString(InItem.IsValid() ? *InItem : FString()))
```

<a id="sym-229335"></a>

## ControlRigDynamicsEditor::FCVarEnumDropdownBinding::OnComboSelectionChanged

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.cpp, строка 385 · function

```
void ControlRigDynamicsEditor::FCVarEnumDropdownBinding::OnComboSelectionChanged(TSharedPtr<FString> InItem,ESelectInfo::Type SelectInfo)
```

AST · строки 385–398

```
389 Если (SelectInfo == ESelectInfo::Direct || !InItem.IsValid())
391   Завершает вызов без значения
393 Записывает в PendingValue значение *InItem
394 Если (CachedCVar && !CachedCVar->GetString().IsEmpty())
396   Вызывает CachedCVar->Set(*PendingValue, ECVF_SetByConsole)
```

<a id="sym-229336"></a>

## ControlRigDynamicsEditor::FCVarEnumDropdownBinding::GetComboSelectedText

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.cpp, строка 401 · function

```
FText ControlRigDynamicsEditor::FCVarEnumDropdownBinding::GetComboSelectedText() const
```

AST · строки 401–410

```
403 Если (!CachedCVar)
405   Возвращает FText::GetEmpty()
407 Объявляет — const FString CurrentValue = CachedCVar->GetString();
408 Объявляет — const FString ValueToShow = CurrentValue.IsEmpty() ? PendingValue : CurrentValue;
409 Возвращает FText::FromString(ValueToShow)
```

<a id="sym-229337"></a>

## ControlRigDynamicsEditor::FCVarEnumDropdownBinding::FindOptionForString

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.cpp, строка 413 · function

```
TSharedPtr<FString> ControlRigDynamicsEditor::FCVarEnumDropdownBinding::FindOptionForString(const FString & InValue) const
```

AST · строки 413–423

```
415 Перебор — for (const TSharedPtr<FString>& Option : Options)
417   Если (Option.IsValid() && *Option == InValue)
419     Возвращает Option
422 Возвращает nullptr
```

<a id="sym-229338"></a>

## ControlRigDynamicsEditor::FCVarSimpleToggleBinding::FCVarSimpleToggleBinding

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.h, строка 43 · prototype

```
ControlRigDynamicsEditor::FCVarSimpleToggleBinding::FCVarSimpleToggleBinding(const FString & InCVarName,const FText & InTooltip)
```

[Разбор связанной реализации](symbols-0230.md#sym-229306)

<a id="sym-229339"></a>

## ControlRigDynamicsEditor::FCVarSimpleToggleBinding::~FCVarSimpleToggleBinding

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.h, строка 44 · prototype

```
ControlRigDynamicsEditor::FCVarSimpleToggleBinding::~FCVarSimpleToggleBinding()
```

[Разбор связанной реализации](symbols-0230.md#sym-229307)

<a id="sym-229340"></a>

## ControlRigDynamicsEditor::FCVarSimpleToggleBinding::Initialize

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.h, строка 46 · prototype

```
void ControlRigDynamicsEditor::FCVarSimpleToggleBinding::Initialize(TWeakPtr<SWidget> InOwnerWidget)
```

[Разбор связанной реализации](symbols-0230.md#sym-229308)

<a id="sym-229341"></a>

## ControlRigDynamicsEditor::FCVarSimpleToggleBinding::BuildOverrideCell

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.h, строка 48 · prototype

```
TSharedRef<SWidget> ControlRigDynamicsEditor::FCVarSimpleToggleBinding::BuildOverrideCell()
```

[Разбор связанной реализации](symbols-0230.md#sym-229309)

<a id="sym-229342"></a>

## ControlRigDynamicsEditor::FCVarSimpleToggleBinding::BuildValueCell

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.h, строка 49 · prototype

```
TSharedRef<SWidget> ControlRigDynamicsEditor::FCVarSimpleToggleBinding::BuildValueCell()
```

[Разбор связанной реализации](symbols-0230.md#sym-229310)

<a id="sym-229343"></a>

## ControlRigDynamicsEditor::FCVarSimpleToggleBinding::HandleCVarChanged

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.h, строка 52 · prototype

```
void ControlRigDynamicsEditor::FCVarSimpleToggleBinding::HandleCVarChanged(IConsoleVariable * InVariable)
```

[Разбор связанной реализации](symbols-0230.md#sym-229311)

<a id="sym-229344"></a>

## ControlRigDynamicsEditor::FCVarSimpleToggleBinding::GetValueCheckState

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.h, строка 53 · prototype

```
ECheckBoxState ControlRigDynamicsEditor::FCVarSimpleToggleBinding::GetValueCheckState() const
```

[Разбор связанной реализации](symbols-0230.md#sym-229312)

<a id="sym-229345"></a>

## ControlRigDynamicsEditor::FCVarSimpleToggleBinding::OnValueCheckStateChanged

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.h, строка 54 · prototype

```
void ControlRigDynamicsEditor::FCVarSimpleToggleBinding::OnValueCheckStateChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-0230.md#sym-229313)

<a id="sym-229346"></a>

## ControlRigDynamicsEditor::FCVarOverrideToggleBinding::FCVarOverrideToggleBinding

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.h, строка 68 · prototype

```
ControlRigDynamicsEditor::FCVarOverrideToggleBinding::FCVarOverrideToggleBinding(const FString & InCVarName,const FText & InTooltip)
```

[Разбор связанной реализации](symbols-0230.md#sym-229314)

<a id="sym-229347"></a>

## ControlRigDynamicsEditor::FCVarOverrideToggleBinding::~FCVarOverrideToggleBinding

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.h, строка 69 · prototype

```
ControlRigDynamicsEditor::FCVarOverrideToggleBinding::~FCVarOverrideToggleBinding()
```

[Разбор связанной реализации](symbols-0230.md#sym-229315)

<a id="sym-229348"></a>

## ControlRigDynamicsEditor::FCVarOverrideToggleBinding::Initialize

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.h, строка 71 · prototype

```
void ControlRigDynamicsEditor::FCVarOverrideToggleBinding::Initialize(TWeakPtr<SWidget> InOwnerWidget)
```

[Разбор связанной реализации](symbols-0230.md#sym-229316)

<a id="sym-229349"></a>

## ControlRigDynamicsEditor::FCVarOverrideToggleBinding::BuildOverrideCell

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.h, строка 73 · prototype

```
TSharedRef<SWidget> ControlRigDynamicsEditor::FCVarOverrideToggleBinding::BuildOverrideCell()
```

[Разбор связанной реализации](symbols-0230.md#sym-229317)

<a id="sym-229350"></a>

## ControlRigDynamicsEditor::FCVarOverrideToggleBinding::BuildValueCell

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.h, строка 74 · prototype

```
TSharedRef<SWidget> ControlRigDynamicsEditor::FCVarOverrideToggleBinding::BuildValueCell()
```

[Разбор связанной реализации](symbols-0230.md#sym-229318)

<a id="sym-229351"></a>

## ControlRigDynamicsEditor::FCVarOverrideToggleBinding::HandleCVarChanged

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.h, строка 77 · prototype

```
void ControlRigDynamicsEditor::FCVarOverrideToggleBinding::HandleCVarChanged(IConsoleVariable * InVariable)
```

[Разбор связанной реализации](symbols-0230.md#sym-229319)

<a id="sym-229352"></a>

## ControlRigDynamicsEditor::FCVarOverrideToggleBinding::GetApplyCheckState

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.h, строка 79 · prototype

```
ECheckBoxState ControlRigDynamicsEditor::FCVarOverrideToggleBinding::GetApplyCheckState() const
```

[Разбор связанной реализации](symbols-0230.md#sym-229320)

<a id="sym-229353"></a>

## ControlRigDynamicsEditor::FCVarOverrideToggleBinding::OnApplyCheckStateChanged

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.h, строка 80 · prototype

```
void ControlRigDynamicsEditor::FCVarOverrideToggleBinding::OnApplyCheckStateChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-0230.md#sym-229321)

<a id="sym-229354"></a>

## ControlRigDynamicsEditor::FCVarOverrideToggleBinding::GetValueCheckState

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.h, строка 82 · prototype

```
ECheckBoxState ControlRigDynamicsEditor::FCVarOverrideToggleBinding::GetValueCheckState() const
```

[Разбор связанной реализации](symbols-0230.md#sym-229322)

<a id="sym-229355"></a>

## ControlRigDynamicsEditor::FCVarOverrideToggleBinding::OnValueCheckStateChanged

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.h, строка 83 · prototype

```
void ControlRigDynamicsEditor::FCVarOverrideToggleBinding::OnValueCheckStateChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-0230.md#sym-229323)

<a id="sym-229356"></a>

## ControlRigDynamicsEditor::FCVarOverrideToggleBinding::IsValueToggleEnabled

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.h, строка 84 · prototype

```
bool ControlRigDynamicsEditor::FCVarOverrideToggleBinding::IsValueToggleEnabled() const
```

[Разбор связанной реализации](symbols-0230.md#sym-229324)

<a id="sym-229357"></a>

## ControlRigDynamicsEditor::FCVarEnumDropdownBinding::FCVarEnumDropdownBinding

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.h, строка 101 · prototype

```
ControlRigDynamicsEditor::FCVarEnumDropdownBinding::FCVarEnumDropdownBinding(const FString & InCVarName,const FText & InTooltip,UEnum * InEnum,const FString & InDefaultWhenApplied)
```

[Разбор связанной реализации](symbols-0230.md#sym-229325)

<a id="sym-229358"></a>

## ControlRigDynamicsEditor::FCVarEnumDropdownBinding::~FCVarEnumDropdownBinding

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.h, строка 106 · prototype

```
ControlRigDynamicsEditor::FCVarEnumDropdownBinding::~FCVarEnumDropdownBinding()
```

[Разбор связанной реализации](symbols-0230.md#sym-229326)

<a id="sym-229359"></a>

## ControlRigDynamicsEditor::FCVarEnumDropdownBinding::Initialize

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.h, строка 108 · prototype

```
void ControlRigDynamicsEditor::FCVarEnumDropdownBinding::Initialize(TWeakPtr<SWidget> InOwnerWidget)
```

[Разбор связанной реализации](symbols-0230.md#sym-229327)

<a id="sym-229360"></a>

## ControlRigDynamicsEditor::FCVarEnumDropdownBinding::BuildOverrideCell

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.h, строка 110 · prototype

```
TSharedRef<SWidget> ControlRigDynamicsEditor::FCVarEnumDropdownBinding::BuildOverrideCell()
```

[Разбор связанной реализации](symbols-0230.md#sym-229328)

<a id="sym-229361"></a>

## ControlRigDynamicsEditor::FCVarEnumDropdownBinding::BuildValueCell

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.h, строка 111 · prototype

```
TSharedRef<SWidget> ControlRigDynamicsEditor::FCVarEnumDropdownBinding::BuildValueCell()
```

[Разбор связанной реализации](symbols-0230.md#sym-229329)

<a id="sym-229362"></a>

## ControlRigDynamicsEditor::FCVarEnumDropdownBinding::HandleCVarChanged

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.h, строка 114 · prototype

```
void ControlRigDynamicsEditor::FCVarEnumDropdownBinding::HandleCVarChanged(IConsoleVariable * InVariable)
```

[Разбор связанной реализации](symbols-0230.md#sym-229330)

<a id="sym-229363"></a>

## ControlRigDynamicsEditor::FCVarEnumDropdownBinding::GetApplyCheckState

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.h, строка 116 · prototype

```
ECheckBoxState ControlRigDynamicsEditor::FCVarEnumDropdownBinding::GetApplyCheckState() const
```

[Разбор связанной реализации](symbols-0230.md#sym-229331)

<a id="sym-229364"></a>

## ControlRigDynamicsEditor::FCVarEnumDropdownBinding::OnApplyCheckStateChanged

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.h, строка 117 · prototype

```
void ControlRigDynamicsEditor::FCVarEnumDropdownBinding::OnApplyCheckStateChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-0230.md#sym-229332)

<a id="sym-229365"></a>

## ControlRigDynamicsEditor::FCVarEnumDropdownBinding::IsValueComboEnabled

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.h, строка 118 · prototype

```
bool ControlRigDynamicsEditor::FCVarEnumDropdownBinding::IsValueComboEnabled() const
```

[Разбор связанной реализации](symbols-0230.md#sym-229333)

<a id="sym-229366"></a>

## ControlRigDynamicsEditor::FCVarEnumDropdownBinding::OnGenerateComboItem

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.h, строка 120 · prototype

```
TSharedRef<SWidget> ControlRigDynamicsEditor::FCVarEnumDropdownBinding::OnGenerateComboItem(TSharedPtr<FString> InItem)
```

[Разбор связанной реализации](symbols-0230.md#sym-229334)

<a id="sym-229367"></a>

## ControlRigDynamicsEditor::FCVarEnumDropdownBinding::OnComboSelectionChanged

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.h, строка 121 · prototype

```
void ControlRigDynamicsEditor::FCVarEnumDropdownBinding::OnComboSelectionChanged(TSharedPtr<FString> InItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0230.md#sym-229335)

<a id="sym-229368"></a>

## ControlRigDynamicsEditor::FCVarEnumDropdownBinding::GetComboSelectedText

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.h, строка 122 · prototype

```
FText ControlRigDynamicsEditor::FCVarEnumDropdownBinding::GetComboSelectedText() const
```

[Разбор связанной реализации](symbols-0230.md#sym-229336)

<a id="sym-229369"></a>

## ControlRigDynamicsEditor::FCVarEnumDropdownBinding::FindOptionForString

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.h, строка 123 · prototype

```
TSharedPtr<FString> ControlRigDynamicsEditor::FCVarEnumDropdownBinding::FindOptionForString(const FString & InValue) const
```

[Разбор связанной реализации](symbols-0230.md#sym-229337)

<a id="sym-229370"></a>

## ControlRigDynamicsEditor::FCVarOverrideNumericBinding::FCVarOverrideNumericBinding

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.h, строка 145 · function

```
ControlRigDynamicsEditor::FCVarOverrideNumericBinding::FCVarOverrideNumericBinding(const FString & InCVarName,const FText & InTooltip,NumericType InDefaultValue,NumericType InMinAllowedValue)
```

AST · строки 145–163

```
150 Инициализирует — : Tooltip(InTooltip) , PendingValue(InDefaultValue) , MinAllowedValue(InMinAllowedValue)
154 Записывает в CachedCVar значение IConsoleManager::Get().FindConsoleVariable(*InCVarName)
155 Если (CachedCVar)
157   Объявляет — const NumericType CurrentValue = ReadCVar();
158   Если (CurrentValue >= NumericType(0))
160     Записывает в PendingValue значение CurrentValue
```

<a id="sym-229371"></a>

## ControlRigDynamicsEditor::FCVarOverrideNumericBinding::~FCVarOverrideNumericBinding

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.h, строка 166 · function

```
ControlRigDynamicsEditor::FCVarOverrideNumericBinding::~FCVarOverrideNumericBinding()
```

AST · строки 166–172

```
168 Если (CachedCVar && OnChangedHandle.IsValid())
170   Вызывает CachedCVar->OnChangedDelegate().Remove(OnChangedHandle)
```

<a id="sym-229372"></a>

## ControlRigDynamicsEditor::FCVarOverrideNumericBinding::Initialize

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.h, строка 175 · function

```
void ControlRigDynamicsEditor::FCVarOverrideNumericBinding::Initialize(TWeakPtr<SWidget> InOwnerWidget)
```

AST · строки 175–183

```
177 Записывает в OwnerWidget значение InOwnerWidget
178 Если (CachedCVar && !OnChangedHandle.IsValid())
180   Записывает в OnChangedHandle значение CachedCVar->OnChangedDelegate().AddSP( this->AsShared(), &FCVarOverrideNumericBinding<NumericType>::HandleCVarChanged)
```

<a id="sym-229373"></a>

## ControlRigDynamicsEditor::FCVarOverrideNumericBinding::BuildOverrideCell

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.h, строка 186 · function

```
TSharedRef<SWidget> ControlRigDynamicsEditor::FCVarOverrideNumericBinding::BuildOverrideCell()
```

AST · строки 186–193

```
188 Возвращает SNew(SCheckBox) .IsChecked(this, &FCVarOverrideNumericBinding<NumericType>::GetApplyCheckState) .OnCheckStateChanged(this, &FCVarOverrideNumericBinding<NumericType>::OnApplyCheckStateChanged) .IsEnabled(CachedCVar != nullptr) .ToolTipText(Tooltip)
```

<a id="sym-229374"></a>

## ControlRigDynamicsEditor::FCVarOverrideNumericBinding::BuildValueCell

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.h, строка 196 · function

```
TSharedRef<SWidget> ControlRigDynamicsEditor::FCVarOverrideNumericBinding::BuildValueCell()
```

AST · строки 196–207

```
198 Возвращает SNew(SNumericEntryBox<NumericType>) .Value(this, &FCVarOverrideNumericBinding<NumericType>::GetDisplayValue) .OnValueCommitted(this, &FCVarOverrideNumericBinding<NumericType>::OnValueCommitted) .IsEnabled(this, &FCVarOverrideNumericBinding<NumericType>::IsValueEntryEnabled) .MinDesiredValueWidth(80.0f) .AllowSpin(true) .MinValue(MinAllowedValue) .MinSliderValue(MinAllowedValue) .ToolTipText(Tooltip)
```

<a id="sym-229375"></a>

## ControlRigDynamicsEditor::FCVarOverrideNumericBinding::ReadCVar

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.h, строка 211 · function

```
NumericType ControlRigDynamicsEditor::FCVarOverrideNumericBinding::ReadCVar() const
```

AST · строки 211–221

```
213 Если (std::is_same_v<NumericType, float>)
215   Возвращает CachedCVar->GetFloat()
217 Иначе
219   Возвращает static_cast<NumericType>(CachedCVar->GetInt())
```

<a id="sym-229376"></a>

## ControlRigDynamicsEditor::FCVarOverrideNumericBinding::WriteCVar

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.h, строка 224 · function

```
void ControlRigDynamicsEditor::FCVarOverrideNumericBinding::WriteCVar(NumericType Value)
```

AST · строки 224–228

```
226 Объявляет — const FString ValueString = LexToString(Value);
227 Вызывает CachedCVar->Set(*ValueString, ECVF_SetByConsole)
```

<a id="sym-229377"></a>

## ControlRigDynamicsEditor::FCVarOverrideNumericBinding::IsOverrideActive

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.h, строка 231 · function

```
bool ControlRigDynamicsEditor::FCVarOverrideNumericBinding::IsOverrideActive() const
```

AST · строки 231–234

```
233 Возвращает CachedCVar != nullptr && ReadCVar() >= NumericType(0)
```

<a id="sym-229378"></a>

## ControlRigDynamicsEditor::FCVarOverrideNumericBinding::HandleCVarChanged

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.h, строка 237 · function

```
void ControlRigDynamicsEditor::FCVarOverrideNumericBinding::HandleCVarChanged(IConsoleVariable *)
```

AST · строки 237–251

```
239 Если (CachedCVar)
241   Объявляет — const NumericType CurrentValue = ReadCVar();
242   Если (CurrentValue >= NumericType(0))
244     Записывает в PendingValue значение CurrentValue
247 Если (TSharedPtr<SWidget> Owner = OwnerWidget.Pin())
249   Вызывает Owner->Invalidate(EInvalidateWidgetReason::Paint)
```

<a id="sym-229379"></a>

## ControlRigDynamicsEditor::FCVarOverrideNumericBinding::GetApplyCheckState

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.h, строка 254 · function

```
ECheckBoxState ControlRigDynamicsEditor::FCVarOverrideNumericBinding::GetApplyCheckState() const
```

AST · строки 254–257

```
256 Возвращает IsOverrideActive() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-229380"></a>

## ControlRigDynamicsEditor::FCVarOverrideNumericBinding::OnApplyCheckStateChanged

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.h, строка 260 · function

```
void ControlRigDynamicsEditor::FCVarOverrideNumericBinding::OnApplyCheckStateChanged(ECheckBoxState NewState)
```

AST · строки 260–274

```
262 Если (!CachedCVar)
264   Завершает вызов без значения
266 Если (NewState == ECheckBoxState::Checked)
268   Вызывает WriteCVar(PendingValue)
270 Иначе
272   Вызывает CachedCVar->Set(TEXT("-1"), ECVF_SetByConsole)
```

<a id="sym-229381"></a>

## ControlRigDynamicsEditor::FCVarOverrideNumericBinding::GetDisplayValue

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.h, строка 277 · function

```
TOptional<NumericType> ControlRigDynamicsEditor::FCVarOverrideNumericBinding::GetDisplayValue() const
```

AST · строки 277–284

```
279 Если (IsOverrideActive())
281   Возвращает ReadCVar()
283 Возвращает PendingValue
```

<a id="sym-229382"></a>

## ControlRigDynamicsEditor::FCVarOverrideNumericBinding::OnValueCommitted

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.h, строка 287 · function

```
void ControlRigDynamicsEditor::FCVarOverrideNumericBinding::OnValueCommitted(NumericType NewValue,ETextCommit::Type)
```

AST · строки 287–298

```
289 Если (NewValue < MinAllowedValue)
291   Записывает в NewValue значение MinAllowedValue
293 Записывает в PendingValue значение NewValue
294 Если (IsOverrideActive())
296   Вызывает WriteCVar(PendingValue)
```

<a id="sym-229383"></a>

## ControlRigDynamicsEditor::FCVarOverrideNumericBinding::IsValueEntryEnabled

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsCVarBindings.h, строка 301 · function

```
bool ControlRigDynamicsEditor::FCVarOverrideNumericBinding::IsValueEntryEnabled() const
```

Возвращает результат IsOverrideActive без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 301–304

```
303 Возвращает IsOverrideActive()
```

<a id="sym-229384"></a>

## ControlRigDynamicsEditorModulePrivate::ScheduleSiblingDockingIfNeeded

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsEditorModule.cpp, строка 50 · function

```
void ControlRigDynamicsEditorModulePrivate::ScheduleSiblingDockingIfNeeded(const TSharedRef<SDockTab> & NewlySpawnedTab,const FText & TabLabel)
```

AST с фрагментами · строки 50–113

```
52 Объявляет — TWeakPtr<SDockTab> WeakNewTab = NewlySpawnedTab;
57 Объявляет — TSharedRef<FTSTicker::FDelegateHandle> HandleHolder = MakeShared<FTSTicker::FDelegateHandle>();
59 Записывает в *HandleHolder значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda( [WeakNewTab, TabLabel, HandleHolder](float /*DeltaTime*/) -> bool { ON_SCOPE_EXIT { PendingTickerHandles.RemoveSingleSwap(*HandleHolder); }; if (bIsShuttingDown) { return false; } TSharedPtr<SDockTab> NewTab = WeakNewTab.Pin(); if (!NewTab.IsValid()) { return false; } const TSharedPtr<SDockTab> Sibling = FGlobalTabmanager::Get()->FindExistingLiveTab(FTabId(SiblingDebugTabID)); if (!Sibling.IsValid()) { return false; } const TSharedPtr<SDockingTabStack> SiblingStack = Sibling->GetParentDockTabStack(); const TSharedPtr<SDockingTabStack> CurrentStack = NewTab->GetParentDockTabStack(); if (!SiblingStack.IsValid() || !CurrentStack.IsValid() || SiblingStack == CurrentStack) { return false; } const TSharedRef<SDockTab> ReplacementTab = SNew(SDockTab) .TabRole(ETabRole::NomadTab) .Label(TabLabel) [ SNew(SControlRigDynamicsDebugWidget) ]; // Close original first so the tab manager doesn't briefly track two tabs with the same TabType. NewTab->RequestCloseTab(); FGlobalTabmanager::Get()->InsertNewDocumentTab( SiblingDebugTabID, DebugTabID, FTabManager::FLiveTabSearch(), ReplacementTab); CurrentDebugTab = ReplacementTab; return false; }), 0.0f)
112 Вызывает PendingTickerHandles.Add(*HandleHolder)
```

<a id="sym-229385"></a>

## ControlRigDynamicsEditorModulePrivate::ScheduleSiblingDockingIfNeeded::__anon45043f910102

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsEditorModule.cpp, строка 61 · function

```
bool ControlRigDynamicsEditorModulePrivate::ScheduleSiblingDockingIfNeeded::__anon45043f910102(float )
```

Лямбда AST с фрагментами · строки 61–111

```
60 Захват лямбды — [WeakNewTab, TabLabel, HandleHolder]
62 Операция — ON_SCOPE_EXIT { PendingTickerHandles.RemoveSingleSwap(*HandleHolder); }
67 Если (bIsShuttingDown)
69   Возвращает false
72 Объявляет — TSharedPtr<SDockTab> NewTab = WeakNewTab.Pin();
73 Если (!NewTab.IsValid())
75   Возвращает false
78 Объявляет — const TSharedPtr<SDockTab> Sibling = FGlobalTabmanager::Get()->FindExistingLiveTab(FTabId(SiblingDebugTabID));
80 Если (!Sibling.IsValid())
82   Возвращает false
85 Объявляет — const TSharedPtr<SDockingTabStack> SiblingStack = Sibling->GetParentDockTabStack();
86 Объявляет — const TSharedPtr<SDockingTabStack> CurrentStack = NewTab->GetParentDockTabStack();
87 Если (!SiblingStack.IsValid() || !CurrentStack.IsValid() || SiblingStack == CurrentStack)
89   Возвращает false
92 Объявляет — const TSharedRef<SDockTab> ReplacementTab = SNew(SDockTab) .TabRole(ETabRole::NomadTab) .Label(TabLabel) [ SNew(SControlRigDynamicsDebugWidget) ];
100 Вызывает NewTab->RequestCloseTab()
102 Вызывает FGlobalTabmanager::Get()->InsertNewDocumentTab( SiblingDebugTabID, DebugTabID, FTabManager::FLiveTabSearch(), ReplacementTab)
108 Записывает в CurrentDebugTab значение ReplacementTab
110 Возвращает false
```

<a id="sym-229386"></a>

## FControlRigDynamicsEditorModule::StartupModule

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsEditorModule.cpp, строка 117 · function

```
void FControlRigDynamicsEditorModule::StartupModule()
```

AST · строки 117–145

```
119 Объявляет — using namespace ControlRigDynamicsEditorModulePrivate;
122 Записывает в bIsShuttingDown значение false
124 Объявляет — const FSlateIcon TabIcon(FAppStyle::GetAppStyleSetName(), "Icons.Settings");
126 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner( DebugTabID, FOnSpawnTab::CreateRaw(this, &FControlRigDynamicsEditorModule::OnSpawnDebugTab)) .SetDisplayName(LOCTEXT("DebugTabTitle", "ControlRig Dynamics Debug")) .SetTooltipText(LOCTEXT("DebugTabTooltip", "Opens the ControlRig Dynamics debug panel: toggle visualization, override solver time-step settings, etc.")) .SetGroup(WorkspaceMenu::GetMenuStructure().GetDeveloperToolsDebugCategory()) .SetIcon(TabIcon) // The default reuse method (Spawner->SpawnedTabPtr.Pin()) goes stale after we close-and-reopen during // relocation, and FindExistingLiveTab uses strict FTabId equality so it can't find the relocated tab // either (InstanceId mismatch). Track the current tab ourselves; updated on spawn and after relocation. .SetReuseTabMethod(FOnFindTabToReuse::CreateLambda([](const FTabId& /*InTabId*/) { return ControlRigDynamicsEditorModulePrivate::CurrentDebugTab.Pin(); }))
143 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateRaw( this, &FControlRigDynamicsEditorModule::RegisterMenus))
```

<a id="sym-229387"></a>

## FControlRigDynamicsEditorModule::StartupModule::__anon45043f910202

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsEditorModule.cpp, строка 138 · function

```
FControlRigDynamicsEditorModule::StartupModule::__anon45043f910202(const FTabId& )
```

Лямбда AST · строки 138–140

```
137 Захват лямбды — []
139 Возвращает ControlRigDynamicsEditorModulePrivate::CurrentDebugTab.Pin()
```

<a id="sym-229388"></a>

## FControlRigDynamicsEditorModule::ShutdownModule

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsEditorModule.cpp, строка 148 · function

```
void FControlRigDynamicsEditorModule::ShutdownModule()
```

AST · строки 148–165

```
150 Объявляет — using namespace ControlRigDynamicsEditorModulePrivate;
152 Записывает в bIsShuttingDown значение true
155 Перебор — for (const FTSTicker::FDelegateHandle& Handle : PendingTickerHandles)
157   Вызывает FTSTicker::GetCoreTicker().RemoveTicker(Handle)
159 Вызывает PendingTickerHandles.Reset()
161 Вызывает UToolMenus::UnRegisterStartupCallback(this)
162 Вызывает UToolMenus::UnregisterOwner(this)
164 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(DebugTabID)
```

<a id="sym-229389"></a>

## FControlRigDynamicsEditorModule::RegisterMenus

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsEditorModule.cpp, строка 168 · function

```
void FControlRigDynamicsEditorModule::RegisterMenus()
```

AST · строки 168–191

```
170 Объявляет — using namespace ControlRigDynamicsEditorModulePrivate;
172 Объявляет — FToolMenuOwnerScoped OwnerScoped(this);
174 Объявляет — UToolMenu* ControlRigToolBar = UToolMenus::Get()->ExtendMenu("AssetEditor.ControlRigEditor.ToolBar");
175 Если (!ControlRigToolBar)
177   Завершает вызов без значения
180 Объявляет — FToolMenuSection& Section = ControlRigToolBar->FindOrAddSection("ControlRigDynamicsDebug");
182 Вызывает Section.AddEntry(FToolMenuEntry::InitToolBarButton( "OpenControlRigDynamicsDebug", FUIAction(FExecuteAction::CreateLambda([TabID = DebugTabID]() { FGlobalTabmanager::Get()->TryInvokeTab(FTabId(TabID)); })), LOCTEXT("ToolBarButtonLabel", "Dynamics Debug"), LOCTEXT("ToolBarButtonTooltip", "Open the ControlRig Dynamics debug panel."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Settings")))
```

<a id="sym-229390"></a>

## FControlRigDynamicsEditorModule::RegisterMenus::__anon45043f910302

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsEditorModule.cpp, строка 185 · function

```
FControlRigDynamicsEditorModule::RegisterMenus::__anon45043f910302()
```

Лямбда AST · строки 185–187

```
184 Захват лямбды — [TabID = DebugTabID]
186 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FTabId(TabID))
```

<a id="sym-229391"></a>

## FControlRigDynamicsEditorModule::OnSpawnDebugTab

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsEditorModule.cpp, строка 194 · function

```
TSharedRef<SDockTab> FControlRigDynamicsEditorModule::OnSpawnDebugTab(const FSpawnTabArgs &)
```

AST · строки 194–209

```
196 Объявляет — const FText TabLabel = LOCTEXT("DebugTabTitle", "ControlRig Dynamics Debug");
198 Объявляет — const TSharedRef<SDockTab> NewTab = SNew(SDockTab) .TabRole(ETabRole::NomadTab) .Label(TabLabel) [ SNew(SControlRigDynamicsDebugWidget) ];
205 Записывает в ControlRigDynamicsEditorModulePrivate::CurrentDebugTab значение NewTab
206 Вызывает ControlRigDynamicsEditorModulePrivate::ScheduleSiblingDockingIfNeeded(NewTab, TabLabel)
208 Возвращает NewTab
```

<a id="sym-229392"></a>

## FControlRigDynamicsEditorModule::StartupModule

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsEditorModule.h, строка 15 · prototype

```
void FControlRigDynamicsEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0230.md#sym-229386)

<a id="sym-229393"></a>

## FControlRigDynamicsEditorModule::ShutdownModule

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsEditorModule.h, строка 16 · prototype

```
void FControlRigDynamicsEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0230.md#sym-229388)

<a id="sym-229394"></a>

## FControlRigDynamicsEditorModule::OnSpawnDebugTab

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsEditorModule.h, строка 19 · prototype

```
TSharedRef<SDockTab> FControlRigDynamicsEditorModule::OnSpawnDebugTab(const FSpawnTabArgs & SpawnTabArgs)
```

[Разбор связанной реализации](symbols-0230.md#sym-229391)

<a id="sym-229395"></a>

## FControlRigDynamicsEditorModule::RegisterMenus

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/ControlRigDynamicsEditorModule.h, строка 20 · prototype

```
void FControlRigDynamicsEditorModule::RegisterMenus()
```

[Разбор связанной реализации](symbols-0230.md#sym-229389)

<a id="sym-229396"></a>

## ControlRigDynamicsDebugWidgetPrivate::MakeSectionHeader

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/SControlRigDynamicsDebugWidget.cpp, строка 50 · function

```
TSharedRef<SWidget> ControlRigDynamicsDebugWidgetPrivate::MakeSectionHeader(const FText & InText)
```

AST · строки 50–60

```
52 Возвращает SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("ToolPanel.GroupBorder")) .Padding(FMargin(6.0f, 4.0f)) [ SNew(STextBlock) .Text(InText) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 10)) ]
```

<a id="sym-229397"></a>

## ControlRigDynamicsDebugWidgetPrivate::MakeLabelCell

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/SControlRigDynamicsDebugWidget.cpp, строка 63 · function

```
TSharedRef<SWidget> ControlRigDynamicsDebugWidgetPrivate::MakeLabelCell(const FText & InText,const FText & InTooltip)
```

AST · строки 63–68

```
65 Возвращает SNew(STextBlock) .Text(InText) .ToolTipText(InTooltip)
```

<a id="sym-229398"></a>

## SControlRigDynamicsDebugWidget::Construct

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/SControlRigDynamicsDebugWidget.cpp, строка 72 · function

```
void SControlRigDynamicsDebugWidget::Construct(const FArguments &)
```

AST · строки 72–367

```
74 Объявляет — using namespace ControlRigDynamicsDebugWidgetPrivate;
78 Объявляет — const FText EnableStepSolverTooltip = LOCTEXT("EnableStepSolverTooltip", "When off, every solver step is skipped. Useful for pausing dynamics while debugging.");
80 Объявляет — const FText MaxTimeStepTooltip = LOCTEXT("MaxTimeStepOverrideTooltip", "When applied, overrides the solver's MaxTimeStep (seconds). Controls how large a single substep is allowed to be.");
82 Объявляет — const FText MaxNumStepsTooltip = LOCTEXT("MaxNumStepsOverrideTooltip", "When applied, overrides the solver's MaxNumSteps (maximum substeps per frame).");
84 Объявляет — const FText AllowVisualizationTooltip = LOCTEXT("AllowVisualizationTooltip", "Master allow-switch for dynamics debug visualization. When off, all debug drawing is suppressed regardless of the rig's settings (useful for profiling). When on, drawing is gated by the rig's individual show flags.");
86 Объявляет — const FText ShowParticlesTooltip = LOCTEXT("ShowParticlesTooltip", "Overrides whether particle spheres are drawn.");
88 Объявляет — const FText ShowCollidersTooltip = LOCTEXT("ShowCollidersTooltip", "Overrides whether collider shapes are drawn.");
90 Объявляет — const FText ShowConfinersTooltip = LOCTEXT("ShowConfinersTooltip", "Overrides whether confiner shapes are drawn.");
92 Объявляет — const FText ShowSkeletalConstraintsTooltip = LOCTEXT("ShowSkeletalConstraintsTooltip", "Overrides whether skeletal parent/child distance constraints are drawn.");
94 Объявляет — const FText ShowHardConstraintsTooltip = LOCTEXT("ShowHardConstraintsTooltip", "Overrides whether user-authored hard distance constraints are drawn.");
96 Объявляет — const FText ShowSoftConstraintsTooltip = LOCTEXT("ShowSoftConstraintsTooltip", "Overrides whether user-authored soft distance constraints are drawn.");
98 Объявляет — const FText ShowAngleLimitsTooltip = LOCTEXT("ShowAngleLimitsTooltip", "Overrides whether per-particle angle-limit cones are drawn.");
100 Объявляет — const FText ShowConeLimitsTooltip = LOCTEXT("ShowConeLimitsTooltip", "Overrides whether triple-particle cone-limit cones are drawn.");
102 Объявляет — const FText ShowForceFieldsTooltip = LOCTEXT("ShowForceFieldsTooltip", "Overrides per-instance force-field debug drawing (the field node's bDrawDebug pin). Affects both the ellipsoid wireframe and the per-particle arrows.");
104 Объявляет — const FText ForceFieldDebugScaleTooltip = LOCTEXT("ForceFieldDebugScaleTooltip", "When applied, overrides every force-field's DebugForceScale pin. Use to globally rescale arrow lengths without editing individual nodes.");
106 Объявляет — const FText ParticleValueDisplayTooltip = LOCTEXT("ParticleValueDisplayTooltip", "Overrides which particle property the numeric overlay prints (None/Radius/Mass/Drag/...).");
109 Объявляет — const FText EnableDrawInterfaceInGameTooltip = LOCTEXT("EnableDrawInterfaceInGameTooltip", "Enables/disables general Control Rig debug drawing during PIE and in-game. " "Required to be on for any of the Visualization toggles above to take effect at runtime.");
112 Объявляет — const FText AnimNodeControlRigDebugTooltip = LOCTEXT("AnimNodeControlRigDebugTooltip", "Enables/disables debug drawing for AnimNode_ControlRigBase. Required for the Visualization toggles above to take effect " "when the rig is driven by an AnimGraph node. Only registered in builds with ENABLE_ANIM_DEBUG.");
118 Записывает в EnableStepSolverBinding значение MakeShared<FCVarSimpleToggleBinding>( TEXT("ControlRig.Dynamics.EnableStepSolver"), EnableStepSolverTooltip)
120 Записывает в MaxTimeStepBinding значение MakeShared<FCVarOverrideNumericBinding<float>>( TEXT("ControlRig.Dynamics.MaxTimeStepOverride"), MaxTimeStepTooltip, 1.0f / 60.0f, 0.0f)
122 Записывает в MaxNumStepsBinding значение MakeShared<FCVarOverrideNumericBinding<int32>>( TEXT("ControlRig.Dynamics.MaxNumStepsOverride"), MaxNumStepsTooltip, 4, 0)
124 Записывает в AllowVisualizationBinding значение MakeShared<FCVarSimpleToggleBinding>( TEXT("ControlRig.Dynamics.AllowVisualization"), AllowVisualizationTooltip)
126 Записывает в ShowParticlesBinding значение MakeShared<FCVarOverrideToggleBinding>( TEXT("ControlRig.Dynamics.ShowParticlesOverride"), ShowParticlesTooltip)
128 Записывает в ShowCollidersBinding значение MakeShared<FCVarOverrideToggleBinding>( TEXT("ControlRig.Dynamics.ShowCollidersOverride"), ShowCollidersTooltip)
130 Записывает в ShowConfinersBinding значение MakeShared<FCVarOverrideToggleBinding>( TEXT("ControlRig.Dynamics.ShowConfinersOverride"), ShowConfinersTooltip)
132 Записывает в ShowSkeletalConstraintsBinding значение MakeShared<FCVarOverrideToggleBinding>( TEXT("ControlRig.Dynamics.ShowSkeletalConstraintsOverride"), ShowSkeletalConstraintsTooltip)
134 Записывает в ShowHardConstraintsBinding значение MakeShared<FCVarOverrideToggleBinding>( TEXT("ControlRig.Dynamics.ShowHardConstraintsOverride"), ShowHardConstraintsTooltip)
136 Записывает в ShowSoftConstraintsBinding значение MakeShared<FCVarOverrideToggleBinding>( TEXT("ControlRig.Dynamics.ShowSoftConstraintsOverride"), ShowSoftConstraintsTooltip)
138 Записывает в ShowAngleLimitsBinding значение MakeShared<FCVarOverrideToggleBinding>( TEXT("ControlRig.Dynamics.ShowAngleLimitsOverride"), ShowAngleLimitsTooltip)
140 Записывает в ShowConeLimitsBinding значение MakeShared<FCVarOverrideToggleBinding>( TEXT("ControlRig.Dynamics.ShowConeLimitsOverride"), ShowConeLimitsTooltip)
142 Записывает в ShowForceFieldsBinding значение MakeShared<FCVarOverrideToggleBinding>( TEXT("ControlRig.Dynamics.ShowForceFieldsOverride"), ShowForceFieldsTooltip)
144 Записывает в ForceFieldDebugScaleBinding значение MakeShared<FCVarOverrideNumericBinding<float>>( TEXT("ControlRig.Dynamics.ForceFieldDebugScaleOverride"), ForceFieldDebugScaleTooltip, 1.0f, 0.0f)
146 Записывает в ParticleValueDisplayBinding значение MakeShared<FCVarEnumDropdownBinding>( TEXT("ControlRig.Dynamics.ParticleValueDisplayOverride"), ParticleValueDisplayTooltip, StaticEnum<ERigDynamicsParticleValueDisplay>(), TEXT("Mass"))
150 Записывает в EnableDrawInterfaceInGameBinding значение MakeShared<FCVarSimpleToggleBinding>( TEXT("ControlRig.EnableDrawInterfaceInGame"), EnableDrawInterfaceInGameTooltip)
152 Записывает в AnimNodeControlRigDebugBinding значение MakeShared<FCVarSimpleToggleBinding>( TEXT("a.AnimNode.ControlRig.Debug"), AnimNodeControlRigDebugTooltip)
157 Объявляет — TSharedRef<SGridPanel> Grid = SNew(SGridPanel).FillColumn(ColName, 1.0f);
159 Объявляет — const FMargin CellPadding(4.0f, 3.0f);
160 Объявляет — int32 Row = 0;
162 Объявляет — auto AddSectionHeader = [&Grid, &Row](const FText& InText) { Grid->AddSlot(ColOverride, Row) .ColumnSpan(NumColumns) .Padding(FMargin(0.0f, 6.0f, 0.0f, 2.0f)) [ MakeSectionHeader(InText) ]; ++Row; };
173 Объявляет — auto AddBindingRow = [&Grid, &Row, CellPadding]( const TSharedRef<SWidget>& OverrideCell, const FText& Label, const FText& Tooltip, const TSharedRef<SWidget>& ValueCell) { Grid->AddSlot(ColOverride, Row) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(CellPadding) [ OverrideCell ]; Grid->AddSlot(ColName, Row) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(CellPadding) [ MakeLabelCell(Label, Tooltip) ]; Grid->AddSlot(ColValue, Row) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(CellPadding) [ ValueCell ]; ++Row; };
205 Вызывает AddSectionHeader(LOCTEXT("SimulationSection", "Simulation"))
207 Вызывает AddBindingRow( EnableStepSolverBinding->BuildOverrideCell(), LOCTEXT("EnableStepSolverLabel", "Enable Step Solver"), EnableStepSolverTooltip, EnableStepSolverBinding->BuildValueCell())
212 Вызывает AddBindingRow( MaxTimeStepBinding->BuildOverrideCell(), LOCTEXT("MaxTimeStepOverrideLabel", "Max Time Step"), MaxTimeStepTooltip, MaxTimeStepBinding->BuildValueCell())
217 Вызывает AddBindingRow( MaxNumStepsBinding->BuildOverrideCell(), LOCTEXT("MaxNumStepsOverrideLabel", "Max Num Steps"), MaxNumStepsTooltip, MaxNumStepsBinding->BuildValueCell())
224 Вызывает AddSectionHeader(LOCTEXT("VisualizationSection", "Visualization"))
226 Вызывает AddBindingRow( AllowVisualizationBinding->BuildOverrideCell(), LOCTEXT("AllowVisualizationLabel", "Allow Visualization"), AllowVisualizationTooltip, AllowVisualizationBinding->BuildValueCell())
231 Вызывает AddBindingRow( ShowParticlesBinding->BuildOverrideCell(), LOCTEXT("ShowParticlesLabel", "Show Particles"), ShowParticlesTooltip, ShowParticlesBinding->BuildValueCell())
236 Вызывает AddBindingRow( ShowCollidersBinding->BuildOverrideCell(), LOCTEXT("ShowCollidersLabel", "Show Colliders"), ShowCollidersTooltip, ShowCollidersBinding->BuildValueCell())
241 Вызывает AddBindingRow( ShowConfinersBinding->BuildOverrideCell(), LOCTEXT("ShowConfinersLabel", "Show Confiners"), ShowConfinersTooltip, ShowConfinersBinding->BuildValueCell())
246 Вызывает AddBindingRow( ShowSkeletalConstraintsBinding->BuildOverrideCell(), LOCTEXT("ShowSkeletalConstraintsLabel", "Show Skeletal Constraints"), ShowSkeletalConstraintsTooltip, ShowSkeletalConstraintsBinding->BuildValueCell())
251 Вызывает AddBindingRow( ShowHardConstraintsBinding->BuildOverrideCell(), LOCTEXT("ShowHardConstraintsLabel", "Show Hard Constraints"), ShowHardConstraintsTooltip, ShowHardConstraintsBinding->BuildValueCell())
256 Вызывает AddBindingRow( ShowSoftConstraintsBinding->BuildOverrideCell(), LOCTEXT("ShowSoftConstraintsLabel", "Show Soft Constraints"), ShowSoftConstraintsTooltip, ShowSoftConstraintsBinding->BuildValueCell())
261 Вызывает AddBindingRow( ShowAngleLimitsBinding->BuildOverrideCell(), LOCTEXT("ShowAngleLimitsLabel", "Show Angle Limits"), ShowAngleLimitsTooltip, ShowAngleLimitsBinding->BuildValueCell())
266 Вызывает AddBindingRow( ShowConeLimitsBinding->BuildOverrideCell(), LOCTEXT("ShowConeLimitsLabel", "Show Cone Limits"), ShowConeLimitsTooltip, ShowConeLimitsBinding->BuildValueCell())
271 Вызывает AddBindingRow( ShowForceFieldsBinding->BuildOverrideCell(), LOCTEXT("ShowForceFieldsLabel", "Show Force Fields"), ShowForceFieldsTooltip, ShowForceFieldsBinding->BuildValueCell())
276 Вызывает AddBindingRow( ForceFieldDebugScaleBinding->BuildOverrideCell(), LOCTEXT("ForceFieldDebugScaleLabel", "Force Field Debug Scale"), ForceFieldDebugScaleTooltip, ForceFieldDebugScaleBinding->BuildValueCell())
281 Вызывает AddBindingRow( ParticleValueDisplayBinding->BuildOverrideCell(), LOCTEXT("ParticleValueDisplayLabel", "Particle Value Display"), ParticleValueDisplayTooltip, ParticleValueDisplayBinding->BuildValueCell())
290 Вызывает AddSectionHeader(LOCTEXT("InGameSection", "In-Game"))
292 Вызывает AddBindingRow( EnableDrawInterfaceInGameBinding->BuildOverrideCell(), LOCTEXT("EnableDrawInterfaceInGameLabel", "ControlRig.EnableDrawInterfaceInGame"), EnableDrawInterfaceInGameTooltip, EnableDrawInterfaceInGameBinding->BuildValueCell())
297 Вызывает AddBindingRow( AnimNodeControlRigDebugBinding->BuildOverrideCell(), LOCTEXT("AnimNodeControlRigDebugLabel", "a.AnimNode.ControlRig.Debug"), AnimNodeControlRigDebugTooltip, AnimNodeControlRigDebugBinding->BuildValueCell())
304 Операция — ChildSlot .Padding(4.0f) [ SNew(SBox) .MinDesiredWidth(460.0f) [ SNew(SVerticalBox) // Scrollable area: the grid. Takes all remaining vertical space and scrolls when squished. + SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SScrollBox) + SScrollBox::Slot() [ Grid ] ] // Separator and Clear Overrides button stay pinned at the bottom, outside the scroll area. + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 8.0f) [ SNew(SSeparator) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(4.0f) [ SNew(SButton) .Text(LOCTEXT("ClearOverridesButton", "Clear Overrides")) .ToolTipText(LOCTEXT("ClearOverridesTooltip", "Clears the override checkboxes, and resets only the values that don't have an override checkbox to their defaults. " "Values guarded by an override checkbox are preserved, so re-enabling the checkbox restores what you had.")) .OnClicked(this, &SControlRigDynamicsDebugWidget::OnClearOverridesClicked) ] ] ]
348 Объявляет — const TWeakPtr<SWidget> WeakSelf = SharedThis(this);
350 Вызывает EnableStepSolverBinding->Initialize(WeakSelf)
351 Вызывает MaxTimeStepBinding->Initialize(WeakSelf)
352 Вызывает MaxNumStepsBinding->Initialize(WeakSelf)
353 Вызывает AllowVisualizationBinding->Initialize(WeakSelf)
354 Вызывает ShowParticlesBinding->Initialize(WeakSelf)
355 Вызывает ShowCollidersBinding->Initialize(WeakSelf)
356 Вызывает ShowConfinersBinding->Initialize(WeakSelf)
357 Вызывает ShowSkeletalConstraintsBinding->Initialize(WeakSelf)
358 Вызывает ShowHardConstraintsBinding->Initialize(WeakSelf)
359 Вызывает ShowSoftConstraintsBinding->Initialize(WeakSelf)
360 Вызывает ShowAngleLimitsBinding->Initialize(WeakSelf)
361 Вызывает ShowConeLimitsBinding->Initialize(WeakSelf)
362 Вызывает ShowForceFieldsBinding->Initialize(WeakSelf)
363 Вызывает ForceFieldDebugScaleBinding->Initialize(WeakSelf)
364 Вызывает ParticleValueDisplayBinding->Initialize(WeakSelf)
365 Вызывает EnableDrawInterfaceInGameBinding->Initialize(WeakSelf)
366 Вызывает AnimNodeControlRigDebugBinding->Initialize(WeakSelf)
```

<a id="sym-229399"></a>

## SControlRigDynamicsDebugWidget::Construct::__anon137c77e20102

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/SControlRigDynamicsDebugWidget.cpp, строка 163 · function

```
SControlRigDynamicsDebugWidget::Construct::__anon137c77e20102(const FText& InText)
```

Лямбда AST · строки 163–171

```
162 Захват лямбды — [&Grid, &Row]
164 Операция — Grid->AddSlot(ColOverride, Row) .ColumnSpan(NumColumns) .Padding(FMargin(0.0f, 6.0f, 0.0f, 2.0f)) [ MakeSectionHeader(InText) ]
170 Операция — ++Row
```

<a id="sym-229400"></a>

## SControlRigDynamicsDebugWidget::Construct::__anon137c77e20202

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/SControlRigDynamicsDebugWidget.cpp, строка 178 · function

```
SControlRigDynamicsDebugWidget::Construct::__anon137c77e20202( const TSharedRef<SWidget>& OverrideCell, const FText& Label, const FText& Tooltip, const TSharedRef<SWidget>& ValueCell)
```

Лямбда AST · строки 178–201

```
173 Захват лямбды — [&Grid, &Row, CellPadding]
179 Операция — Grid->AddSlot(ColOverride, Row) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(CellPadding) [ OverrideCell ]
186 Операция — Grid->AddSlot(ColName, Row) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(CellPadding) [ MakeLabelCell(Label, Tooltip) ]
193 Операция — Grid->AddSlot(ColValue, Row) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(CellPadding) [ ValueCell ]
200 Операция — ++Row
```

<a id="sym-229401"></a>

## SControlRigDynamicsDebugWidget::OnClearOverridesClicked

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/SControlRigDynamicsDebugWidget.cpp, строка 370 · function

```
FReply SControlRigDynamicsDebugWidget::OnClearOverridesClicked()
```

AST · строки 370–412

```
372 Объявляет — using namespace ControlRigDynamicsDebugWidgetPrivate;
374 Объявляет — IConsoleManager& ConsoleManager = IConsoleManager::Get();
376 Перебор — for (const TCHAR* CVarName : AllOverrideCVarNames)
378   Если (IConsoleVariable* CVar = ConsoleManager.FindConsoleVariable(CVarName))
380     Вызывает CVar->Set(TEXT("-1"), ECVF_SetByConsole)
384 Если (IConsoleVariable* EnableStepSolver = ConsoleManager.FindConsoleVariable(TEXT("ControlRig.Dynamics.EnableStepSolver")))
386   Вызывает EnableStepSolver->Set(TEXT("1"), ECVF_SetByConsole)
389 Если (IConsoleVariable* AllowVisualization = ConsoleManager.FindConsoleVariable(TEXT("ControlRig.Dynamics.AllowVisualization")))
391   Вызывает AllowVisualization->Set(TEXT("1"), ECVF_SetByConsole)
395 Если (IConsoleVariable* ParticleValueDisplay = ConsoleManager.FindConsoleVariable( TEXT("ControlRig.Dynamics.ParticleValueDisplayOverride")))
398   Вызывает ParticleValueDisplay->Set(TEXT(""), ECVF_SetByConsole)
401 Если (IConsoleVariable* EnableDrawInGame = ConsoleManager.FindConsoleVariable(TEXT("ControlRig.EnableDrawInterfaceInGame")))
403   Вызывает EnableDrawInGame->Set(TEXT("0"), ECVF_SetByConsole)
406 Если (IConsoleVariable* AnimNodeDebug = ConsoleManager.FindConsoleVariable(TEXT("a.AnimNode.ControlRig.Debug")))
408   Вызывает AnimNodeDebug->Set(TEXT("0"), ECVF_SetByConsole)
411 Возвращает FReply::Handled()
```

<a id="sym-229402"></a>

## SControlRigDynamicsDebugWidget::SLATE_BEGIN_ARGS

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/SControlRigDynamicsDebugWidget.h, строка 18 · function

```
SControlRigDynamicsDebugWidget::SLATE_BEGIN_ARGS(SControlRigDynamicsDebugWidget)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-229403"></a>

## SControlRigDynamicsDebugWidget::SLATE_END_ARGS

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/SControlRigDynamicsDebugWidget.h, строка 19 · prototype

```
SControlRigDynamicsDebugWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-229404"></a>

## SControlRigDynamicsDebugWidget::OnClearOverridesClicked

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/Private/SControlRigDynamicsDebugWidget.h, строка 24 · prototype

```
FReply SControlRigDynamicsDebugWidget::OnClearOverridesClicked()
```

[Разбор связанной реализации](symbols-0230.md#sym-229401)

<a id="sym-229405"></a>

## FControlRigPhysicsEditorStyle::FControlRigPhysicsEditorStyle

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/ControlRigPhysicsEditorStyle.h, строка 17 · function

```
FControlRigPhysicsEditorStyle::FControlRigPhysicsEditorStyle()
```

AST · строки 17–37

```
18 Инициализирует — : FSlateStyleSet("ControlRigPhysicsEditorStyle")
20 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
22 Объявляет — const FString RigPluginContentDir = FPaths::EnginePluginsDir() / TEXT("Experimental/ControlRigPhysics/Content");
23 Вызывает SetContentRoot(RigPluginContentDir)
27 Вызывает Set("ControlRigPhysics.Component.Solver", new IMAGE_BRUSH_SVG("Slate/Solver_16", Icon16x16))
28 Вызывает Set("ControlRigPhysics.Component.BodyMultipleDefault", new IMAGE_BRUSH_SVG("Slate/BodyMultipleDefault_16", Icon16x16))
29 Вызывает Set("ControlRigPhysics.Component.BodyMultipleKinematic", new IMAGE_BRUSH_SVG("Slate/BodyMultipleKinematic_16", Icon16x16))
30 Вызывает Set("ControlRigPhysics.Component.BodyMultipleSimulated", new IMAGE_BRUSH_SVG("Slate/BodyMultipleSimulated_16", Icon16x16))
31 Вызывает Set("ControlRigPhysics.Component.BodySingleDefault", new IMAGE_BRUSH_SVG("Slate/BodySingleDefault_16", Icon16x16))
32 Вызывает Set("ControlRigPhysics.Component.BodySingleKinematic", new IMAGE_BRUSH_SVG("Slate/BodySingleKinematic_16", Icon16x16))
33 Вызывает Set("ControlRigPhysics.Component.BodySingleSimulated", new IMAGE_BRUSH_SVG("Slate/BodySingleSimulated_16", Icon16x16))
36 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-229406"></a>

## FControlRigPhysicsEditorStyle::Get

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/ControlRigPhysicsEditorStyle.h, строка 39 · function

```
FControlRigPhysicsEditorStyle & FControlRigPhysicsEditorStyle::Get()
```

Границы Ctags · строки 39–43

```
41 Объявляет — static FControlRigPhysicsEditorStyle Inst;
42 Возвращает Inst
```

<a id="sym-229407"></a>

## FControlRigPhysicsEditorStyle::~FControlRigPhysicsEditorStyle

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/ControlRigPhysicsEditorStyle.h, строка 45 · function

```
FControlRigPhysicsEditorStyle::~FControlRigPhysicsEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-229408"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/ControlRigPhysicsModule.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY(LogControlRigPhysics)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-229409"></a>

## FControlRigPhysicsModule::StartupModule

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/ControlRigPhysicsModule.cpp, строка 26 · function

```
void FControlRigPhysicsModule::StartupModule()
```

AST · строки 26–32

```
28 Ветка препроцессора — #if WITH_EDITOR
30   Вызывает FControlRigPhysicsEditorStyle::Get()
```

<a id="sym-229410"></a>

## FControlRigPhysicsModule::ShutdownModule

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/ControlRigPhysicsModule.cpp, строка 35 · function

```
void FControlRigPhysicsModule::ShutdownModule()
```

AST · строки 35–37

```
36 Пустое тело функции.
```

<a id="sym-229411"></a>

## FRigPhysicsBodyComponent::Save

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsBodyComponent.cpp, строка 19 · function

```
void FRigPhysicsBodyComponent::Save(FArchive & Ar)
```

AST · строки 19–31

```
21 Вызывает Ar.UsingCustomVersion(FPhysicsControlObjectVersion::GUID)
22 Вызывает Ar.UsingCustomVersion(FRigPhysicsObjectVersion::GUID)
24 Вызывает FRigBaseComponent::Save(Ar)
25 Операция — Ar << BodySolverSettings
26 Операция — Ar << Dynamics
27 Операция — Ar << Collision
28 Операция — Ar << BodyData
29 Операция — Ar << KinematicTarget
30 Операция — Ar << NoCollisionBodies
```

<a id="sym-229412"></a>

## FRigPhysicsBodyComponent::Load

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsBodyComponent.cpp, строка 34 · function

```
void FRigPhysicsBodyComponent::Load(FArchive & Ar)
```

AST · строки 34–68

```
36 Вызывает FRigBaseComponent::Load(Ar)
37 Операция — Ar << BodySolverSettings
38 Операция — Ar << Dynamics
39 Операция — Ar << Collision
40 Если (Ar.CustomVer(FPhysicsControlObjectVersion::GUID) < FPhysicsControlObjectVersion::ControlRigSeparateOutJointFromBody)
42   Объявляет — FRigPhysicsJointData Joint;
43   Операция — Ar << Joint
45 Операция — Ar << BodyData
46 Операция — Ar << KinematicTarget
47 Если (Ar.CustomVer(FPhysicsControlObjectVersion::GUID) < FPhysicsControlObjectVersion::RemoveUseSkeletalAnimation)
49   Объявляет — EPhysicsControlKinematicTargetSpace KinematicTargetSpace;
50   Операция — Ar << KinematicTargetSpace
53 Если (Ar.CustomVer(FPhysicsControlObjectVersion::GUID) < FPhysicsControlObjectVersion::ControlRigRemoveCurrentDataFromPhysicsComponent)
56   Объявляет — FPhysicsControlModifierData CurrentBodyData;
57   Операция — Ar << CurrentBodyData
60   Записывает в BodyData значение CurrentBodyData
63 Если (Ar.CustomVer(FPhysicsControlObjectVersion::GUID) >= FPhysicsControlObjectVersion::ControlRigSupportNoCollisionBodies)
66   Операция — Ar << NoCollisionBodies
```

<a id="sym-229413"></a>

## FRigPhysicsBodyComponent::GetIconForUI

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsBodyComponent.cpp, строка 72 · function

```
const FSlateIcon & FRigPhysicsBodyComponent::GetIconForUI() const
```

Границы Ctags · строки 72–100

```
74 Объявляет — static const FSlateIcon BodyMultipleDefaultIcon = FSlateIcon( FControlRigPhysicsEditorStyle::Get().GetStyleSetName(), "ControlRigPhysics.Component.BodyMultipleDefault");
76 Объявляет — static const FSlateIcon BodyMultipleKinematicIcon = FSlateIcon( FControlRigPhysicsEditorStyle::Get().GetStyleSetName(), "ControlRigPhysics.Component.BodyMultipleKinematic");
78 Объявляет — static const FSlateIcon BodyMultipleSimulatedIcon = FSlateIcon( FControlRigPhysicsEditorStyle::Get().GetStyleSetName(), "ControlRigPhysics.Component.BodyMultipleSimulated");
80 Объявляет — static const FSlateIcon BodySingleDefaultIcon = FSlateIcon( FControlRigPhysicsEditorStyle::Get().GetStyleSetName(), "ControlRigPhysics.Component.BodySingleDefault");
82 Объявляет — static const FSlateIcon BodySingleKinematicIcon = FSlateIcon( FControlRigPhysicsEditorStyle::Get().GetStyleSetName(), "ControlRigPhysics.Component.BodySingleKinematic");
84 Объявляет — static const FSlateIcon BodySingleSimulatedIcon = FSlateIcon( FControlRigPhysicsEditorStyle::Get().GetStyleSetName(), "ControlRigPhysics.Component.BodySingleSimulated");
87 Объявляет — const int32 NumShapes = Collision.NumShapes();
87 Операция — ;
88 Если (NumShapes == 0)
90   Возвращает BodySingleDefaultIcon
93 Если (BodyData.MovementType == EPhysicsMovementType::Simulated)
95   Возвращает NumShapes <= 1 ? BodySingleSimulatedIcon : BodyMultipleSimulatedIcon
99 Возвращает NumShapes <= 1 ? BodySingleKinematicIcon : BodyMultipleKinematicIcon
```

<a id="sym-229414"></a>

## FRigPhysicsBodyComponent::OnAddedToHierarchy

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsBodyComponent.cpp, строка 104 · function

```
void FRigPhysicsBodyComponent::OnAddedToHierarchy(URigHierarchy * InHierarchy,URigHierarchyController * InController)
```

AST · строки 104–110

```
106 Если (!IsProcedural())
108   Вызывает AutoCalculateCollision(InHierarchy)
```

<a id="sym-229415"></a>

## FRigPhysicsBodyComponent::AutoCalculateCollision

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsBodyComponent.cpp, строка 113 · function

```
void FRigPhysicsBodyComponent::AutoCalculateCollision(URigHierarchy * InHierarchy,float MinAspectRatio,float InMinSize)
```

AST · строки 113–205

```
117 Записывает в Collision значение FRigPhysicsCollision()
118 Объявляет — const float MinSize = FMath::Max(InMinSize, UE_KINDA_SMALL_NUMBER);
120 Объявляет — TArray<FVector> Points{ FVector::ZeroVector };
121 Объявляет — FVector MidPoint = FVector::ZeroVector;
122 Объявляет — TArray<FRigElementKey> ChildKeys = InHierarchy->GetChildren(GetElementKey());
123 Перебор — for (FRigElementKey ChildKey : ChildKeys)
125   Объявляет — FVector ChildPosition = InHierarchy->GetLocalTransform(ChildKey, true).GetTranslation();
126   Если (ChildPosition.SquaredLength() > UE_SMALL_NUMBER)
128     Вызывает Points.Add(ChildPosition)
129     Обновляет MidPoint операцией += с ChildPosition
132 Обновляет MidPoint операцией /= с Points.Num()
134 Если (Points.Num() == 1)
138   Объявляет — FTransform TM = InHierarchy->GetLocalTransform(GetElementKey(), true);
139   Если (TM.GetTranslation().SquaredLength() < UE_SMALL_NUMBER)
143     Вызывает Collision.Spheres.Add(FRigPhysicsCollisionSphere(TM, 0.5f * MinSize))
145   Иначе
147     Вызывает TM.SetTranslation(TM.GetTranslation() * 0.5)
149     Вызывает TM.SetRotation(FQuat::FindBetweenVectors(FVector(0, 0, 1), TM.GetTranslation()))
151     Объявляет — float Length = TM.GetTranslation().Length() * 2.0f;
152     Объявляет — const float Radius = 0.5f * FMath::Max(MinSize, Length * MinAspectRatio);
153     Обновляет Length операцией -= с 2.0f * Radius
154     Записывает в Length значение FMath::Max(0.0f, Length)
155     Если (Length > UE_KINDA_SMALL_NUMBER)
157       Вызывает Collision.Capsules.Add(FRigPhysicsCollisionCapsule(TM, Radius, Length))
159     Иначе
161       Вызывает Collision.Spheres.Add(FRigPhysicsCollisionSphere(TM, Radius))
166 Иначе
166   Если (Points.Num() == 2)
170     Объявляет — FTransform TM(MidPoint);
172     Вызывает TM.SetRotation(FQuat::FindBetweenVectors(FVector(0, 0, 1), Points[1]))
174     Объявляет — float Length = TM.GetTranslation().Length() * 2.0f;
175     Объявляет — const float Radius = 0.5f * FMath::Max(MinSize, Length * MinAspectRatio);
176     Обновляет Length операцией -= с 2.0f * Radius
177     Если (Length > UE_KINDA_SMALL_NUMBER)
179       Вызывает Collision.Capsules.Add(FRigPhysicsCollisionCapsule(TM, Radius, Length))
181     Иначе
183       Вызывает Collision.Spheres.Add(FRigPhysicsCollisionSphere(TM, Radius))
186   Иначе
192     Объявляет — UE::Geometry::FAxisAlignedBox3d Box;
193     Вызывает Box.Contain(Points)
195     Объявляет — const FTransform TM(Box.Center());
196     Объявляет — FVector Extents = Box.Extents() * 2.0;
197     Объявляет — const double MaxExtent = Extents.GetAbsMax();
198     Записывает в Extents.X значение FMath::Max(MinSize, FMath::Max(Extents.X, MaxExtent * MinAspectRatio))
199     Записывает в Extents.Y значение FMath::Max(MinSize, FMath::Max(Extents.Y, MaxExtent * MinAspectRatio))
200     Записывает в Extents.Z значение FMath::Max(MinSize, FMath::Max(Extents.Z, MaxExtent * MinAspectRatio))
201     Вызывает Collision.Boxes.Add(FRigPhysicsCollisionBox(TM, Extents))
204 Вызывает InHierarchy->Notify(ERigHierarchyNotification::ComponentContentChanged, this)
```

<a id="sym-229416"></a>

## FRigPhysicsBodyComponent::OnRigHierarchyKeyChanged

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsBodyComponent.cpp, строка 208 · function

```
void FRigPhysicsBodyComponent::OnRigHierarchyKeyChanged(const FRigHierarchyKey & InOldKey,const FRigHierarchyKey & InNewKey)
```

AST · строки 208–213

```
210 Вызывает FRigBaseComponent::OnRigHierarchyKeyChanged(InOldKey, InNewKey)
212 Вызывает BodySolverSettings.OnRigHierarchyKeyChanged(InOldKey, InNewKey)
```

<a id="sym-229417"></a>

## GetBody

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsBodyExecution.cpp, строка 14 · function

```
FRigPhysicsBodyComponent * GetBody(URigHierarchy * Hierarchy,const FRigComponentKey & Key)
```

AST · строки 14–17

```
16 Возвращает Cast<FRigPhysicsBodyComponent>(Hierarchy->FindComponent(Key))
```

<a id="sym-229418"></a>

## FRigUnit_AddPhysicsBody_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsBodyExecution.cpp, строка 20 · function

```
FRigUnit_AddPhysicsBody_Execute()
```

AST · строки 20–53

```
22 Если (!ExecuteContext.Hierarchy)
24   Завершает вызов без значения
26 Если (ExecuteContext.GetEventName() != FRigUnit_PrepareForExecution::EventName)
28   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_ERROR(TEXT("AddPhysicsBody can only be used during Setup"))
29   Завершает вызов без значения
32 Если (URigHierarchyController* Controller = ExecuteContext.Hierarchy->GetController())
34   Объявляет — FRigHierarchyControllerInstructionBracket InstructionBracket( Controller, ExecuteContext.GetInstructionIndex());
36   Записывает в PhysicsBodyComponentKey значение Controller->AddComponent( FRigPhysicsBodyComponent::StaticStruct(), FRigPhysicsBodyComponent::GetDefaultName(), Owner)
38   Если (PhysicsBodyComponentKey.IsValid())
40     Если (FRigPhysicsBodyComponent* Component = GetBody(ExecuteContext.Hierarchy, PhysicsBodyComponentKey))
42       Записывает в Component->BodySolverSettings значение Solver
43       Записывает в Component->Dynamics значение Dynamics
44       Записывает в Component->BodyData значение BodyData
45       Записывает в Component->Collision значение Collision
46       Если (Collision.IsEmpty())
48         Вызывает Component->AutoCalculateCollision(ExecuteContext.Hierarchy)
```

<a id="sym-229419"></a>

## FRigUnit_GetPhysicsBodyExists_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsBodyExecution.cpp, строка 56 · function

```
FRigUnit_GetPhysicsBodyExists_Execute()
```

AST · строки 56–64

```
58 Если (!ExecuteContext.Hierarchy)
60   Завершает вызов без значения
62 Записывает в bExists значение Cast<FRigPhysicsBodyComponent>( ExecuteContext.Hierarchy->FindComponent(PhysicsBodyComponentKey)) != nullptr
```

<a id="sym-229420"></a>

## FRigUnit_HierarchyAutoCalculateCollision_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsBodyExecution.cpp, строка 67 · function

```
FRigUnit_HierarchyAutoCalculateCollision_Execute()
```

AST · строки 67–83

```
69 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
70 Если (!ExecuteContext.Hierarchy)
72   Завершает вызов без значения
74 Если (ExecuteContext.GetEventName() != FRigUnit_PrepareForExecution::EventName)
76   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_ERROR(TEXT("AutoCalculateCollision can only be used during Setup"))
77   Завершает вызов без значения
79 Если (FRigPhysicsBodyComponent* Component = GetBody(ExecuteContext.Hierarchy, PhysicsBodyComponentKey))
81   Вызывает Component->AutoCalculateCollision(ExecuteContext.Hierarchy, MinAspectRatio, MinSize)
```

<a id="sym-229421"></a>

## FRigUnit_HierarchySetBodySolverSettings_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsBodyExecution.cpp, строка 86 · function

```
FRigUnit_HierarchySetBodySolverSettings_Execute()
```

AST · строки 86–102

```
88 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
89 Если (!ExecuteContext.Hierarchy)
91   Завершает вызов без значения
93 Если (ExecuteContext.GetEventName() != FRigUnit_PrepareForExecution::EventName)
95   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_ERROR(TEXT("SetBodySolverSettings can only be used during Setup"))
96   Завершает вызов без значения
98 Если (FRigPhysicsBodyComponent* Component = GetBody(ExecuteContext.Hierarchy, PhysicsBodyComponentKey))
100   Записывает в Component->BodySolverSettings значение BodySolverSettings
```

<a id="sym-229422"></a>

## FRigUnit_HierarchySetDynamics_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsBodyExecution.cpp, строка 106 · function

```
FRigUnit_HierarchySetDynamics_Execute()
```

AST · строки 106–122

```
108 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
109 Если (!ExecuteContext.Hierarchy)
111   Завершает вызов без значения
113 Если (ExecuteContext.GetEventName() != FRigUnit_PrepareForExecution::EventName)
115   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_ERROR(TEXT("SetDynamics can only be used during Setup"))
116   Завершает вызов без значения
118 Если (FRigPhysicsBodyComponent* Component = GetBody(ExecuteContext.Hierarchy, PhysicsBodyComponentKey))
120   Записывает в Component->Dynamics значение Dynamics
```

<a id="sym-229423"></a>

## FRigUnit_HierarchySetCollision_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsBodyExecution.cpp, строка 125 · function

```
FRigUnit_HierarchySetCollision_Execute()
```

AST · строки 125–141

```
127 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
128 Если (!ExecuteContext.Hierarchy)
130   Завершает вызов без значения
132 Если (ExecuteContext.GetEventName() != FRigUnit_PrepareForExecution::EventName)
134   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_ERROR(TEXT("SetCollision can only be used during Setup"))
135   Завершает вызов без значения
137 Если (FRigPhysicsBodyComponent* Component = GetBody(ExecuteContext.Hierarchy, PhysicsBodyComponentKey))
139   Записывает в Component->Collision значение Collision
```

<a id="sym-229424"></a>

## FRigUnit_HierarchyDisableCollisionBetween_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsBodyExecution.cpp, строка 144 · function

```
FRigUnit_HierarchyDisableCollisionBetween_Execute()
```

AST · строки 144–160

```
146 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
147 Если (!ExecuteContext.Hierarchy)
149   Завершает вызов без значения
151 Если (ExecuteContext.GetEventName() != FRigUnit_PrepareForExecution::EventName)
153   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_ERROR(TEXT("DisableCollisionBetween can only be used during Setup"))
154   Завершает вызов без значения
156 Если (FRigPhysicsBodyComponent* Component1 = GetBody(ExecuteContext.Hierarchy, PhysicsBodyComponentKey1))
158   Вызывает Component1->NoCollisionBodies.Add(PhysicsBodyComponentKey2)
```

<a id="sym-229425"></a>

## FRigUnit_HierarchySetPhysicsBodySourceBone_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsBodyExecution.cpp, строка 164 · function

```
FRigUnit_HierarchySetPhysicsBodySourceBone_Execute()
```

AST · строки 164–175

```
166 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
167 Если (!ExecuteContext.Hierarchy)
169   Завершает вызов без значения
171 Если (FRigPhysicsBodyComponent* Component = GetBody(ExecuteContext.Hierarchy, PhysicsBodyComponentKey))
173   Записывает в Component->BodySolverSettings.SourceBone значение SourceBone
```

<a id="sym-229426"></a>

## FRigUnit_HierarchySetPhysicsBodyTargetBone_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsBodyExecution.cpp, строка 178 · function

```
FRigUnit_HierarchySetPhysicsBodyTargetBone_Execute()
```

AST · строки 178–194

```
180 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
181 Если (!ExecuteContext.Hierarchy)
183   Завершает вызов без значения
185 Если (ExecuteContext.GetEventName() != FRigUnit_PrepareForExecution::EventName)
187   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_ERROR(TEXT("SetPhysicsBodyTargetBone can only be used during Setup"))
188   Завершает вызов без значения
190 Если (FRigPhysicsBodyComponent* Component = GetBody(ExecuteContext.Hierarchy, PhysicsBodyComponentKey))
192   Записывает в Component->BodySolverSettings.TargetBone значение TargetBone
```

<a id="sym-229427"></a>

## FRigUnit_HierarchySetPhysicsBodyKinematicTarget_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsBodyExecution.cpp, строка 197 · function

```
FRigUnit_HierarchySetPhysicsBodyKinematicTarget_Execute()
```

AST · строки 197–208

```
199 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
200 Если (!ExecuteContext.Hierarchy)
202   Завершает вызов без значения
204 Если (FRigPhysicsBodyComponent* Component = GetBody(ExecuteContext.Hierarchy, PhysicsBodyComponentKey))
206   Записывает в Component->KinematicTarget значение KinematicTarget
```

<a id="sym-229428"></a>

## FRigUnit_HierarchySetPhysicsBodyKinematicTargetSpace_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsBodyExecution.cpp, строка 211 · function

```
FRigUnit_HierarchySetPhysicsBodyKinematicTargetSpace_Execute()
```

AST · строки 211–222

```
213 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
214 Если (!ExecuteContext.Hierarchy)
216   Завершает вызов без значения
218 Если (FRigPhysicsBodyComponent* Component = GetBody(ExecuteContext.Hierarchy, PhysicsBodyComponentKey))
220   Записывает в Component->BodyData.KinematicTargetSpace значение KinematicTargetSpace
```

<a id="sym-229429"></a>

## FRigUnit_HierarchySetPhysicsBodySparseData_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsBodyExecution.cpp, строка 228 · function

```
FRigUnit_HierarchySetPhysicsBodySparseData_Execute()
```

AST · строки 228–239

```
230 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
231 Если (!ExecuteContext.Hierarchy)
233   Завершает вызов без значения
235 Если (FRigPhysicsBodyComponent* Component = GetBody(ExecuteContext.Hierarchy, PhysicsBodyComponentKey))
237   Вызывает Component->BodyData.UpdateFromSparseData(Data)
```

<a id="sym-229430"></a>

## FRigUnit_HierarchySetPhysicsBodyMovementType_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsBodyExecution.cpp, строка 242 · function

```
FRigUnit_HierarchySetPhysicsBodyMovementType_Execute()
```

AST · строки 242–253

```
244 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
245 Если (!ExecuteContext.Hierarchy)
247   Завершает вызов без значения
249 Если (FRigPhysicsBodyComponent* Component = GetBody(ExecuteContext.Hierarchy, PhysicsBodyComponentKey))
251   Записывает в Component->BodyData.MovementType значение MovementType
```

<a id="sym-229431"></a>

## FRigUnit_HierarchySetPhysicsBodyEnableCCD_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsBodyExecution.cpp, строка 256 · function

```
FRigUnit_HierarchySetPhysicsBodyEnableCCD_Execute()
```

AST · строки 256–267

```
258 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
259 Если (!ExecuteContext.Hierarchy)
261   Завершает вызов без значения
263 Если (FRigPhysicsBodyComponent* Component = GetBody(ExecuteContext.Hierarchy, PhysicsBodyComponentKey))
265   Записывает в Component->BodyData.bEnableCCD значение bEnableCCD
```

<a id="sym-229432"></a>

## FRigUnit_HierarchySetPhysicsBodyCollisionType_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsBodyExecution.cpp, строка 270 · function

```
FRigUnit_HierarchySetPhysicsBodyCollisionType_Execute()
```

AST · строки 270–281

```
272 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
273 Если (!ExecuteContext.Hierarchy)
275   Завершает вызов без значения
277 Если (FRigPhysicsBodyComponent* Component = GetBody(ExecuteContext.Hierarchy, PhysicsBodyComponentKey))
279   Записывает в Component->BodyData.CollisionType значение CollisionType
```

<a id="sym-229433"></a>

## FRigUnit_HierarchySetPhysicsBodyIncludeInChecksForReset_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsBodyExecution.cpp, строка 284 · function

```
FRigUnit_HierarchySetPhysicsBodyIncludeInChecksForReset_Execute()
```

AST · строки 284–295

```
286 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
287 Если (!ExecuteContext.Hierarchy)
289   Завершает вызов без значения
291 Если (FRigPhysicsBodyComponent* Component = GetBody(ExecuteContext.Hierarchy, PhysicsBodyComponentKey))
293   Записывает в Component->BodySolverSettings.bIncludeInChecksForReset значение bInclude
```

<a id="sym-229434"></a>

## FRigUnit_HierarchySetPhysicsBodyMaterial_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsBodyExecution.cpp, строка 298 · function

```
FRigUnit_HierarchySetPhysicsBodyMaterial_Execute()
```

AST · строки 298–315

```
300 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
301 Если (!ExecuteContext.Hierarchy)
303   Завершает вызов без значения
305 Если (ExecuteContext.GetEventName() != FRigUnit_PrepareForExecution::EventName)
307   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_ERROR(TEXT("SetPhysicsBodyMaterial can only be used during Setup"))
308   Завершает вызов без значения
311 Если (FRigPhysicsBodyComponent* Component = GetBody(ExecuteContext.Hierarchy, PhysicsBodyComponentKey))
313   Записывает в Component->Collision.Material значение Material
```

<a id="sym-229435"></a>

## FRigUnit_HierarchySetPhysicsBodyGravityMultiplier_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsBodyExecution.cpp, строка 318 · function

```
FRigUnit_HierarchySetPhysicsBodyGravityMultiplier_Execute()
```

AST · строки 318–329

```
320 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
321 Если (!ExecuteContext.Hierarchy)
323   Завершает вызов без значения
325 Если (FRigPhysicsBodyComponent* Component = GetBody(ExecuteContext.Hierarchy, PhysicsBodyComponentKey))
327   Записывает в Component->BodyData.GravityMultiplier значение GravityMultiplier
```

<a id="sym-229436"></a>

## FRigUnit_HierarchySetPhysicsBodyPhysicsBlendWeight_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsBodyExecution.cpp, строка 332 · function

```
FRigUnit_HierarchySetPhysicsBodyPhysicsBlendWeight_Execute()
```

AST · строки 332–343

```
334 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
335 Если (!ExecuteContext.Hierarchy)
337   Завершает вызов без значения
339 Если (FRigPhysicsBodyComponent* Component = GetBody(ExecuteContext.Hierarchy, PhysicsBodyComponentKey))
341   Записывает в Component->BodyData.PhysicsBlendWeight значение PhysicsBlendWeight
```

<a id="sym-229437"></a>

## FRigUnit_HierarchySetPhysicsBodyUpdateKinematicFromSimulation_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsBodyExecution.cpp, строка 346 · function

```
FRigUnit_HierarchySetPhysicsBodyUpdateKinematicFromSimulation_Execute()
```

AST · строки 346–357

```
348 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
349 Если (!ExecuteContext.Hierarchy)
351   Завершает вызов без значения
353 Если (FRigPhysicsBodyComponent* Component = GetBody(ExecuteContext.Hierarchy, PhysicsBodyComponentKey))
355   Записывает в Component->BodyData.bUpdateKinematicFromSimulation значение bUpdateKinematicFromSimulation
```

<a id="sym-229438"></a>

## FRigUnit_HierarchySetPhysicsBodyDamping_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsBodyExecution.cpp, строка 360 · function

```
FRigUnit_HierarchySetPhysicsBodyDamping_Execute()
```

AST · строки 360–372

```
362 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
363 Если (!ExecuteContext.Hierarchy)
365   Завершает вызов без значения
367 Если (FRigPhysicsBodyComponent* Component = GetBody(ExecuteContext.Hierarchy, PhysicsBodyComponentKey))
369   Записывает в Component->Dynamics.LinearDamping значение LinearDamping
370   Записывает в Component->Dynamics.AngularDamping значение AngularDamping
```

<a id="sym-229439"></a>

## FRigUnit_HierarchyAddPhysicsBodyForce_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsBodyExecution.cpp, строка 375 · function

```
FRigUnit_HierarchyAddPhysicsBodyForce_Execute()
```

AST · строки 375–386

```
377 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
378 Если (!ExecuteContext.Hierarchy)
380   Завершает вызов без значения
382 Если (FRigPhysicsBodyComponent* Component = GetBody(ExecuteContext.Hierarchy, PhysicsBodyComponentKey))
384   Вызывает Component->ForceAndTorques.Add(FPhysicsControlNamedForceAndTorqueData(Name, ForceAndTorque))
```

<a id="sym-229440"></a>

## FRigUnit_HierarchyRemovePhysicsBodyForce_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsBodyExecution.cpp, строка 389 · function

```
FRigUnit_HierarchyRemovePhysicsBodyForce_Execute()
```

AST · строки 389–403

```
391 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
392 Если (!ExecuteContext.Hierarchy)
394   Завершает вызов без значения
396 Если (FRigPhysicsBodyComponent* Component = GetBody(ExecuteContext.Hierarchy, PhysicsBodyComponentKey))
398   Вызывает Component->ForceAndTorques.RemoveAll([Name](const FPhysicsControlNamedForceAndTorqueData& Data) { return Data.Name == Name; })
```

<a id="sym-229441"></a>

## FRigUnit_HierarchyRemovePhysicsBodyForce_Execute::__anonf4fcce3f0102

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsBodyExecution.cpp, строка 399 · function

```
FRigUnit_HierarchyRemovePhysicsBodyForce_Execute::__anonf4fcce3f0102(const FPhysicsControlNamedForceAndTorqueData& Data)
```

Лямбда AST · строки 399–401

```
398 Захват лямбды — [Name]
400 Возвращает Data.Name == Name
```

<a id="sym-229442"></a>

## FRigUnit_HierarchyGetPhysicsBodyTransform_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsBodyExecution.cpp, строка 406 · function

```
FRigUnit_HierarchyGetPhysicsBodyTransform_Execute()
```

AST · строки 406–417

```
408 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
409 Если (!ExecuteContext.Hierarchy)
411   Завершает вызов без значения
413 Если (const FRigPhysicsBodyComponent* Component = GetBody(ExecuteContext.Hierarchy, PhysicsBodyComponentKey))
415   Записывает в Transform значение Component->Transform
```

<a id="sym-229443"></a>

## FRigUnit_HierarchyGetPhysicsBodyCoMTransform_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsBodyExecution.cpp, строка 420 · function

```
FRigUnit_HierarchyGetPhysicsBodyCoMTransform_Execute()
```

AST · строки 420–431

```
422 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
423 Если (!ExecuteContext.Hierarchy)
425   Завершает вызов без значения
427 Если (const FRigPhysicsBodyComponent* Component = GetBody(ExecuteContext.Hierarchy, PhysicsBodyComponentKey))
429   Записывает в CoMTransform значение Component->CoMTransform
```

<a id="sym-229444"></a>

## FRigUnit_HierarchyGetPhysicsBodyLinearVelocity_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsBodyExecution.cpp, строка 434 · function

```
FRigUnit_HierarchyGetPhysicsBodyLinearVelocity_Execute()
```

AST · строки 434–445

```
436 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
437 Если (!ExecuteContext.Hierarchy)
439   Завершает вызов без значения
441 Если (const FRigPhysicsBodyComponent* Component = GetBody(ExecuteContext.Hierarchy, PhysicsBodyComponentKey))
443   Записывает в LinearVelocity значение Component->LinearVelocity
```

<a id="sym-229445"></a>

## FRigUnit_HierarchyGetPhysicsBodyAngularVelocity_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsBodyExecution.cpp, строка 448 · function

```
FRigUnit_HierarchyGetPhysicsBodyAngularVelocity_Execute()
```

AST · строки 448–459

```
450 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
451 Если (!ExecuteContext.Hierarchy)
453   Завершает вызов без значения
455 Если (const FRigPhysicsBodyComponent* Component = GetBody(ExecuteContext.Hierarchy, PhysicsBodyComponentKey))
457   Записывает в AngularVelocity значение Component->AngularVelocity
```

<a id="sym-229446"></a>

## FRigUnit_HierarchyGetPhysicsBodyPointVelocity_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsBodyExecution.cpp, строка 462 · function

```
FRigUnit_HierarchyGetPhysicsBodyPointVelocity_Execute()
```

AST · строки 462–492

```
464 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
465 Если (!ExecuteContext.Hierarchy)
467   Завершает вызов без значения
469 Если (const FRigPhysicsBodyComponent* Component = GetBody(ExecuteContext.Hierarchy, PhysicsBodyComponentKey))
471   Записывает в Velocity значение Component->LinearVelocity
472   Объявляет — FVector AngularVelocity = Component->AngularVelocity;
473   Объявляет — FVector Location;
474   Выбор ветви — switch (Space)
477     Ветка EPhysicsControlSpace::World
478     Ветка EPhysicsControlSpace::Component
479       Записывает в Location значение Position
480       Выходит из ближайшего цикла или switch — break;
481     Ветка EPhysicsControlSpace::Body
482       Записывает в Location значение Component->Transform.TransformPositionNoScale(Position)
483       Выходит из ближайшего цикла или switch — break;
484     Ветка default
485       Записывает в Location значение Position
486       Выходит из ближайшего цикла или switch — break;
489   Объявляет — FVector Delta = Location - Component->CoMTransform.GetLocation();
490   Обновляет Velocity операцией += с FVector::CrossProduct(AngularVelocity, Delta)
```

<a id="sym-229447"></a>

## FRigPhysicsControlComponent::Save

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsControlComponent.cpp, строка 9 · function

```
void FRigPhysicsControlComponent::Save(FArchive & Ar)
```

AST · строки 9–20

```
11 Вызывает Ar.UsingCustomVersion(FPhysicsControlObjectVersion::GUID)
13 Вызывает FRigBaseComponent::Save(Ar)
14 Операция — Ar << ParentBodyComponentKey
15 Операция — Ar << bUseParentBodyAsDefault
16 Операция — Ar << ChildBodyComponentKey
17 Операция — Ar << ControlData
18 Операция — Ar << ControlTarget
19 Операция — Ar << ControlMultiplier
```

<a id="sym-229448"></a>

## FRigPhysicsControlComponent::Load

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsControlComponent.cpp, строка 23 · function

```
void FRigPhysicsControlComponent::Load(FArchive & Ar)
```

AST · строки 23–45

```
25 Вызывает FRigBaseComponent::Load(Ar)
26 Операция — Ar << ParentBodyComponentKey
27 Если (Ar.CustomVer(FPhysicsControlObjectVersion::GUID) >= FPhysicsControlObjectVersion::ControlRigSeparateOutJointFromBody)
30   Операция — Ar << bUseParentBodyAsDefault
32 Если (Ar.CustomVer(FPhysicsControlObjectVersion::GUID) >= FPhysicsControlObjectVersion::ControlRigControlAddChildBodyComponentKey)
35   Операция — Ar << ChildBodyComponentKey
37 Операция — Ar << ControlData
38 Операция — Ar << ControlTarget
39 Если (Ar.CustomVer(FPhysicsControlObjectVersion::GUID) >= FPhysicsControlObjectVersion::ControlRigControlAddChildBodyComponentKey)
42   Операция — Ar << ControlMultiplier
44 Записывает в DirtyFlags значение ERigPhysicsControlComponentDirtyFlags::All
```

<a id="sym-229449"></a>

## FRigPhysicsControlComponent::CanBeAddedTo

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsControlComponent.cpp, строка 48 · function

```
bool FRigPhysicsControlComponent::CanBeAddedTo(const FRigElementKey & InElementKey,const URigHierarchy * InHierarchy,FString * OutFailureReason) const
```

AST · строки 48–60

```
51 Если (InElementKey.Type != ERigElementType::Bone)
53   Если (OutFailureReason)
55     Записывает в *OutFailureReason значение TEXT("Physics control components can only be added to bones.")
57   Возвращает false
59 Возвращает true
```

<a id="sym-229450"></a>

## FRigPhysicsControlComponent::OnRigHierarchyKeyChanged

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsControlComponent.cpp, строка 63 · function

```
void FRigPhysicsControlComponent::OnRigHierarchyKeyChanged(const FRigHierarchyKey & InOldKey,const FRigHierarchyKey & InNewKey)
```

AST · строки 63–80

```
66 Вызывает FRigBaseComponent::OnRigHierarchyKeyChanged(InOldKey, InNewKey)
68 Если (InOldKey.IsComponent() && InNewKey.IsComponent())
70   Если (ParentBodyComponentKey == InOldKey.GetComponent())
72     Записывает в ParentBodyComponentKey значение InNewKey.GetComponent()
74   Если (ChildBodyComponentKey == InOldKey.GetComponent())
76     Записывает в ChildBodyComponentKey значение InNewKey.GetComponent()
79 Записывает в DirtyFlags значение ERigPhysicsControlComponentDirtyFlags::All
```

<a id="sym-229451"></a>

## GetControl

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsControlExecution.cpp, строка 15 · function

```
FRigPhysicsControlComponent * GetControl(URigHierarchy * Hierarchy,const FRigComponentKey & Key)
```

AST · строки 15–18

```
17 Возвращает Cast<FRigPhysicsControlComponent>(Hierarchy->FindComponent(Key))
```

<a id="sym-229452"></a>

## FRigUnit_AddPhysicsControl_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsControlExecution.cpp, строка 21 · function

```
FRigUnit_AddPhysicsControl_Execute()
```

AST · строки 21–55

```
23 Если (!ExecuteContext.Hierarchy)
25   Завершает вызов без значения
27 Если (ExecuteContext.GetEventName() != FRigUnit_PrepareForExecution::EventName)
29   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_ERROR(TEXT("AddPhysicsControl can only be used during Setup"))
30   Завершает вызов без значения
33 Если (URigHierarchyController* Controller = ExecuteContext.Hierarchy->GetController())
35   Объявляет — FRigHierarchyControllerInstructionBracket InstructionBracket( Controller, ExecuteContext.GetInstructionIndex());
38   Записывает в ControlComponentKey значение Controller->AddComponent(FRigPhysicsControlComponent::StaticStruct(), FRigPhysicsControlComponent::GetDefaultName(), Owner)
40   Если (ControlComponentKey.IsValid())
42     Если (FRigPhysicsControlComponent* Component = Cast<FRigPhysicsControlComponent>( ExecuteContext.Hierarchy->FindComponent(ControlComponentKey)))
45       Записывает в Component->ParentBodyComponentKey значение ParentBodyComponentKey
46       Записывает в Component->bUseParentBodyAsDefault значение bUseParentBodyAsDefault
47       Записывает в Component->ChildBodyComponentKey значение ChildBodyComponentKey
48       Записывает в Component->ControlData значение ControlData
49       Записывает в Component->ControlMultiplier значение ControlMultiplier
50       Записывает в Component->ControlTarget значение ControlTarget
51       Обновляет Component->DirtyFlags операцией |= с ERigPhysicsControlComponentDirtyFlags::Data
```

<a id="sym-229453"></a>

## FRigUnit_GetPhysicsControlExists_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsControlExecution.cpp, строка 58 · function

```
FRigUnit_GetPhysicsControlExists_Execute()
```

AST · строки 58–66

```
60 Если (!ExecuteContext.Hierarchy)
62   Завершает вызов без значения
64 Записывает в bExists значение Cast<FRigPhysicsControlComponent>( ExecuteContext.Hierarchy->FindComponent(PhysicsControlComponentKey)) != nullptr
```

<a id="sym-229454"></a>

## FRigUnit_HierarchySetControlEnabled_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsControlExecution.cpp, строка 69 · function

```
FRigUnit_HierarchySetControlEnabled_Execute()
```

AST · строки 69–80

```
71 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
72 Если (ExecuteContext.Hierarchy)
74   Если (FRigPhysicsControlComponent* Component = GetControl(ExecuteContext.Hierarchy, PhysicsControlComponentKey))
76     Записывает в Component->ControlData.bEnabled значение bEnabled
77     Обновляет Component->DirtyFlags операцией |= с ERigPhysicsControlComponentDirtyFlags::Data
```

<a id="sym-229455"></a>

## FRigUnit_HierarchySetControlCustomControlPoint_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsControlExecution.cpp, строка 83 · function

```
FRigUnit_HierarchySetControlCustomControlPoint_Execute()
```

AST · строки 83–99

```
85 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
86 Если (ExecuteContext.Hierarchy)
88   Если (FRigPhysicsControlComponent* Component = GetControl(ExecuteContext.Hierarchy, PhysicsControlComponentKey))
90     Если (Component->ControlData.CustomControlPoint != CustomControlPoint || Component->ControlData.bUseCustomControlPoint != bUseCustomControlPoint)
93       Записывает в Component->ControlData.CustomControlPoint значение CustomControlPoint
94       Записывает в Component->ControlData.bUseCustomControlPoint значение bUseCustomControlPoint
95       Обновляет Component->DirtyFlags операцией |= с ERigPhysicsControlComponentDirtyFlags::Data
```

<a id="sym-229456"></a>

## FRigUnit_HierarchySetControlData_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsControlExecution.cpp, строка 102 · function

```
FRigUnit_HierarchySetControlData_Execute()
```

AST · строки 102–116

```
104 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
105 Если (ExecuteContext.Hierarchy)
107   Если (FRigPhysicsControlComponent* Component = GetControl(ExecuteContext.Hierarchy, PhysicsControlComponentKey))
109     Если (Component->ControlData != ControlData)
111       Записывает в Component->ControlData значение ControlData
112       Обновляет Component->DirtyFlags операцией |= с ERigPhysicsControlComponentDirtyFlags::Data
```

<a id="sym-229457"></a>

## FRigUnit_HierarchyGetControlData_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsControlExecution.cpp, строка 119 · function

```
FRigUnit_HierarchyGetControlData_Execute()
```

AST · строки 119–130

```
121 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
122 Если (ExecuteContext.Hierarchy)
124   Если (const FRigPhysicsControlComponent* Component = GetControl(ExecuteContext.Hierarchy, PhysicsControlComponentKey))
127     Записывает в ControlData значение Component->ControlData
```

<a id="sym-229458"></a>

## FRigUnit_HierarchySetControlLinearStrength_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsControlExecution.cpp, строка 133 · function

```
FRigUnit_HierarchySetControlLinearStrength_Execute()
```

AST · строки 133–144

```
135 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
136 Если (ExecuteContext.Hierarchy)
138   Если (FRigPhysicsControlComponent* Component = GetControl(ExecuteContext.Hierarchy, PhysicsControlComponentKey))
140     Записывает в Component->ControlData.LinearStrength значение Strength
141     Обновляет Component->DirtyFlags операцией |= с ERigPhysicsControlComponentDirtyFlags::Data
```

<a id="sym-229459"></a>

## FRigUnit_HierarchySetControlLinearDampingRatio_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsControlExecution.cpp, строка 147 · function

```
FRigUnit_HierarchySetControlLinearDampingRatio_Execute()
```

AST · строки 147–158

```
149 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
150 Если (ExecuteContext.Hierarchy)
152   Если (FRigPhysicsControlComponent* Component = GetControl(ExecuteContext.Hierarchy, PhysicsControlComponentKey))
154     Записывает в Component->ControlData.LinearDampingRatio значение DampingRatio
155     Обновляет Component->DirtyFlags операцией |= с ERigPhysicsControlComponentDirtyFlags::Data
```

<a id="sym-229460"></a>

## FRigUnit_HierarchySetControlTargetVelocityMultipliers_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsControlExecution.cpp, строка 161 · function

```
FRigUnit_HierarchySetControlTargetVelocityMultipliers_Execute()
```

AST · строки 161–173

```
163 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
164 Если (ExecuteContext.Hierarchy)
166   Если (FRigPhysicsControlComponent* Component = GetControl(ExecuteContext.Hierarchy, PhysicsControlComponentKey))
168     Записывает в Component->ControlData.LinearTargetVelocityMultiplier значение LinearTargetVelocityMultiplier
169     Записывает в Component->ControlData.AngularTargetVelocityMultiplier значение AngularTargetVelocityMultiplier
170     Обновляет Component->DirtyFlags операцией |= с ERigPhysicsControlComponentDirtyFlags::Data
```

<a id="sym-229461"></a>

## FRigUnit_HierarchySetControlAngularStrength_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsControlExecution.cpp, строка 176 · function

```
FRigUnit_HierarchySetControlAngularStrength_Execute()
```

AST · строки 176–187

```
178 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
179 Если (ExecuteContext.Hierarchy)
181   Если (FRigPhysicsControlComponent* Component = GetControl(ExecuteContext.Hierarchy, PhysicsControlComponentKey))
183     Записывает в Component->ControlData.AngularStrength значение Strength
184     Обновляет Component->DirtyFlags операцией |= с ERigPhysicsControlComponentDirtyFlags::Data
```

<a id="sym-229462"></a>

## FRigUnit_HierarchySetControlAngularDampingRatio_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsControlExecution.cpp, строка 190 · function

```
FRigUnit_HierarchySetControlAngularDampingRatio_Execute()
```

AST · строки 190–204

```
192 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
193 Если (ExecuteContext.Hierarchy)
195   Если (FRigPhysicsControlComponent* Component = GetControl(ExecuteContext.Hierarchy, PhysicsControlComponentKey))
197     Если (Component->ControlData.AngularDampingRatio != DampingRatio)
199       Записывает в Component->ControlData.AngularDampingRatio значение DampingRatio
200       Обновляет Component->DirtyFlags операцией |= с ERigPhysicsControlComponentDirtyFlags::Data
```

<a id="sym-229463"></a>

## FRigUnit_HierarchySetControlMultiplier_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsControlExecution.cpp, строка 207 · function

```
FRigUnit_HierarchySetControlMultiplier_Execute()
```

AST · строки 207–221

```
209 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
210 Если (ExecuteContext.Hierarchy)
212   Если (FRigPhysicsControlComponent* Component = GetControl(ExecuteContext.Hierarchy, PhysicsControlComponentKey))
214     Если (Component->ControlMultiplier != ControlMultiplier)
216       Записывает в Component->ControlMultiplier значение ControlMultiplier
217       Обновляет Component->DirtyFlags операцией |= с ERigPhysicsControlComponentDirtyFlags::Data
```

<a id="sym-229464"></a>

## FRigUnit_HierarchySetControlDataAndMultiplier_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsControlExecution.cpp, строка 224 · function

```
FRigUnit_HierarchySetControlDataAndMultiplier_Execute()
```

AST · строки 224–243

```
226 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
227 Если (ExecuteContext.Hierarchy)
229   Если (FRigPhysicsControlComponent* Component = GetControl(ExecuteContext.Hierarchy, PhysicsControlComponentKey))
231     Если (Component->ControlData != ControlData)
233       Записывает в Component->ControlData значение ControlData
234       Обновляет Component->DirtyFlags операцией |= с ERigPhysicsControlComponentDirtyFlags::Data
236     Если (Component->ControlMultiplier != ControlMultiplier)
238       Записывает в Component->ControlMultiplier значение ControlMultiplier
239       Обновляет Component->DirtyFlags операцией |= с ERigPhysicsControlComponentDirtyFlags::Data
```

<a id="sym-229465"></a>

## FRigUnit_HierarchySetControlTarget_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsControlExecution.cpp, строка 246 · function

```
FRigUnit_HierarchySetControlTarget_Execute()
```

AST · строки 246–257

```
248 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
249 Если (ExecuteContext.Hierarchy)
251   Если (FRigPhysicsControlComponent* Component = GetControl(ExecuteContext.Hierarchy, PhysicsControlComponentKey))
253     Записывает в Component->ControlTarget значение ControlTarget
254     Обновляет Component->DirtyFlags операцией |= с ERigPhysicsControlComponentDirtyFlags::Target
```

<a id="sym-229466"></a>

## FRigUnit_HierarchyUpdateControlTarget_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsControlExecution.cpp, строка 260 · function

```
FRigUnit_HierarchyUpdateControlTarget_Execute()
```

AST · строки 260–276

```
262 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
263 Если (ExecuteContext.Hierarchy)
265   Если (FRigPhysicsControlComponent* Component = GetControl(ExecuteContext.Hierarchy, PhysicsControlComponentKey))
267     Записывает в Component->ControlTarget.TargetVelocity значение UE::PhysicsControl::CalculateLinearVelocity( TargetPosition, Component->ControlTarget.TargetPosition, DeltaTime)
269     Записывает в Component->ControlTarget.TargetAngularVelocity значение UE::PhysicsControl::CalculateAngularVelocity( TargetOrientation.Quaternion(), Component->ControlTarget.TargetOrientation.Quaternion(), DeltaTime)
271     Записывает в Component->ControlTarget.TargetPosition значение TargetPosition
272     Записывает в Component->ControlTarget.TargetOrientation значение TargetOrientation
273     Обновляет Component->DirtyFlags операцией |= с ERigPhysicsControlComponentDirtyFlags::Target
```

<a id="sym-229467"></a>

## FRigPhysicsVisualizationSettings1::FRigPhysicsVisualizationSettings1

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsData.cpp, строка 13 · function

```
FRigPhysicsVisualizationSettings1::FRigPhysicsVisualizationSettings1(const FRigPhysicsVisualizationSettings & Other)
```

AST · строки 13–26

```
15 Записывает в LineThickness значение Other.LineThickness
16 Записывает в ShapeSize значение Other.ShapeSize
17 Записывает в ShapeDetail значение Other.ShapeDetail
18 Записывает в bShowBodies значение Other.bEnableVisualization && Other.bShowBodies
19 Записывает в bShowCentreOfMass значение Other.bEnableVisualization && Other.bShowCentreOfMass
20 Записывает в bShowJoints значение Other.bEnableVisualization && Other.bShowJoints
21 Записывает в bShowControls значение Other.bEnableVisualization && Other.bShowControls
22 Записывает в bShowWorldObjects значение Other.bEnableVisualization && Other.bShowWorldObjects
23 Записывает в bShowWorldOverlapBox значение Other.bEnableVisualization && Other.bShowWorldOverlapBox
24 Записывает в bShowActiveContacts значение Other.bEnableVisualization && Other.bShowActiveContacts
25 Записывает в bShowInactiveContacts значение Other.bEnableVisualization && Other.bShowInactiveContacts
```

<a id="sym-229468"></a>

## operator <<

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsData.cpp, строка 29 · function

```
FArchive & operator <<(FArchive & Ar,FRigPhysicsCollisionShape & Data)
```

Границы Ctags · строки 29–35

```
31 Операция — Ar << Data.RestOffset
32 Операция — Ar << Data.Name
33 Операция — Ar << Data.bContributeToMass
34 Возвращает Ar
```

<a id="sym-229469"></a>

## operator <<

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsData.cpp, строка 38 · function

```
FArchive & operator <<(FArchive & Ar,FRigPhysicsCollisionBox & Data)
```

Границы Ctags · строки 38–47

```
40 Если (Ar.CustomVer(FPhysicsControlObjectVersion::GUID) >= FPhysicsControlObjectVersion::ControlRigShapeData)
42   Операция — Ar << static_cast<FRigPhysicsCollisionShape&>(Data)
44 Операция — Ar << Data.TM
45 Операция — Ar << Data.Extents
46 Возвращает Ar
```

<a id="sym-229470"></a>

## operator <<

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsData.cpp, строка 50 · function

```
FArchive & operator <<(FArchive & Ar,FRigPhysicsCollisionSphere & Data)
```

Границы Ctags · строки 50–59

```
52 Если (Ar.CustomVer(FPhysicsControlObjectVersion::GUID) >= FPhysicsControlObjectVersion::ControlRigShapeData)
54   Операция — Ar << static_cast<FRigPhysicsCollisionShape&>(Data)
56 Операция — Ar << Data.TM
57 Операция — Ar << Data.Radius
58 Возвращает Ar
```

<a id="sym-229471"></a>

## operator <<

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsData.cpp, строка 62 · function

```
FArchive & operator <<(FArchive & Ar,FRigPhysicsCollisionCapsule & Data)
```

Границы Ctags · строки 62–72

```
64 Если (Ar.CustomVer(FPhysicsControlObjectVersion::GUID) >= FPhysicsControlObjectVersion::ControlRigShapeData)
66   Операция — Ar << static_cast<FRigPhysicsCollisionShape&>(Data)
68 Операция — Ar << Data.TM
69 Операция — Ar << Data.Radius
70 Операция — Ar << Data.Length
71 Возвращает Ar
```

<a id="sym-229472"></a>

## operator <<

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsData.cpp, строка 75 · function

```
FArchive & operator <<(FArchive & Ar,FRigPhysicsCollisionConvex & Data)
```

Границы Ctags · строки 75–81

```
77 Операция — Ar << static_cast<FRigPhysicsCollisionShape&>(Data)
78 Операция — Ar << Data.TM
79 Операция — Ar << Data.VertexData
80 Возвращает Ar
```

<a id="sym-229473"></a>

## ArchiveConstraintBaseParams

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsData.cpp, строка 84 · function

```
FArchive & ArchiveConstraintBaseParams(FArchive & Ar,FConstraintBaseParams & Data)
```

Границы Ctags · строки 84–94

```
86 Операция — Ar << Data.Stiffness
87 Операция — Ar << Data.Damping
88 Операция — Ar << Data.Restitution
89 Операция — Ar << Data.ContactDistance
90 Объявляет — bool bSoftConstraint = Data.bSoftConstraint;
91 Операция — Ar << bSoftConstraint
92 Записывает в Data.bSoftConstraint значение bSoftConstraint
93 Возвращает Ar
```

<a id="sym-229474"></a>

## operator <<

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsData.cpp, строка 97 · function

```
FArchive & operator <<(FArchive & Ar,FLinearConstraint & Data)
```

Границы Ctags · строки 97–105

```
99 Вызывает ArchiveConstraintBaseParams(Ar, Data)
100 Операция — Ar << Data.Limit
101 Операция — Ar << Data.XMotion
102 Операция — Ar << Data.YMotion
103 Операция — Ar << Data.ZMotion
104 Возвращает Ar
```

<a id="sym-229475"></a>

## operator <<

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsData.cpp, строка 108 · function

```
FArchive & operator <<(FArchive & Ar,FConeConstraint & Data)
```

Границы Ctags · строки 108–116

```
110 Вызывает ArchiveConstraintBaseParams(Ar, Data)
111 Операция — Ar << Data.Swing1LimitDegrees
112 Операция — Ar << Data.Swing2LimitDegrees
113 Операция — Ar << Data.Swing1Motion
114 Операция — Ar << Data.Swing2Motion
115 Возвращает Ar
```

<a id="sym-229476"></a>

## operator <<

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsData.cpp, строка 119 · function

```
FArchive & operator <<(FArchive & Ar,FTwistConstraint & Data)
```

Границы Ctags · строки 119–125

```
121 Вызывает ArchiveConstraintBaseParams(Ar, Data)
122 Операция — Ar << Data.TwistLimitDegrees
123 Операция — Ar << Data.TwistMotion
124 Возвращает Ar
```

<a id="sym-229477"></a>

## operator <<

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsData.cpp, строка 128 · function

```
FArchive & operator <<(FArchive & Ar,FConstraintDrive & Data)
```

Границы Ctags · строки 128–140

```
130 Операция — Ar << Data.Stiffness
131 Операция — Ar << Data.Damping
132 Операция — Ar << Data.MaxForce
133 Объявляет — bool bEnablePositionDrive = Data.bEnablePositionDrive;
134 Объявляет — bool bEnableVelocityDrive = Data.bEnableVelocityDrive;
135 Операция — Ar << bEnablePositionDrive
136 Операция — Ar << bEnableVelocityDrive
137 Записывает в Data.bEnablePositionDrive значение bEnablePositionDrive
138 Записывает в Data.bEnableVelocityDrive значение bEnableVelocityDrive
139 Возвращает Ar
```

<a id="sym-229478"></a>

## operator <<

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsData.cpp, строка 143 · function

```
FArchive & operator <<(FArchive & Ar,FLinearDriveConstraint & Data)
```

Границы Ctags · строки 143–152

```
145 Операция — Ar << Data.PositionTarget
146 Операция — Ar << Data.VelocityTarget
147 Операция — Ar << Data.XDrive
148 Операция — Ar << Data.YDrive
149 Операция — Ar << Data.ZDrive
150 Операция — Ar << Data.bAccelerationMode
151 Возвращает Ar
```

<a id="sym-229479"></a>

## operator <<

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsData.cpp, строка 155 · function

```
FArchive & operator <<(FArchive & Ar,FAngularDriveConstraint & Data)
```

Границы Ctags · строки 155–165

```
157 Операция — Ar << Data.TwistDrive
158 Операция — Ar << Data.SwingDrive
159 Операция — Ar << Data.SlerpDrive
160 Операция — Ar << Data.OrientationTarget
161 Операция — Ar << Data.AngularVelocityTarget
162 Операция — Ar << Data.AngularDriveMode
163 Операция — Ar << Data.bAccelerationMode
164 Возвращает Ar
```

<a id="sym-229480"></a>

## operator <<

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsData.cpp, строка 168 · function

```
FArchive & operator <<(FArchive & Ar,FRigPhysicsJointData & Data)
```

Границы Ctags · строки 168–267

```
170 Если (Ar.CustomVer(FPhysicsControlObjectVersion::GUID) >= FPhysicsControlObjectVersion::ControlRigJointEnabled)
172   Операция — Ar << Data.bEnabled
174 Если (Ar.CustomVer(FPhysicsControlObjectVersion::GUID) < FPhysicsControlObjectVersion::ControlRigSeparateOutJointFromBody)
176   Объявляет — bool bEnable;
177   Объявляет — FRigComponentKey ParentBody;
178   Операция — Ar << bEnable
179   Операция — Ar << ParentBody
181 Операция — Ar << Data.bAutoCalculateParentOffset
182 Операция — Ar << Data.bAutoCalculateChildOffset
183 Операция — Ar << Data.ExtraParentOffset
184 Операция — Ar << Data.ExtraChildOffset
185 Если (Ar.CustomVer(FPhysicsControlObjectVersion::GUID) < FPhysicsControlObjectVersion::ControlRigSupportFullConstraintData)
187   Объявляет — float LinearLimit = 0.0f;
188   Объявляет — FVector AngularLimit = FVector(-1.0);
189   Операция — Ar << LinearLimit
190   Операция — Ar << AngularLimit
191   Если (Ar.IsLoading())
193     Записывает в Data.LinearConstraint.bSoftConstraint значение false
194     Записывает в Data.ConeConstraint.bSoftConstraint значение false
195     Записывает в Data.TwistConstraint.bSoftConstraint значение false
197     Записывает в Data.LinearConstraint.Limit значение LinearLimit
198     Записывает в Data.TwistConstraint.TwistLimitDegrees значение AngularLimit.X
199     Записывает в Data.ConeConstraint.Swing1LimitDegrees значение AngularLimit.Y
200     Записывает в Data.ConeConstraint.Swing2LimitDegrees значение AngularLimit.Z
202     Записывает в Data.LinearConstraint.XMotion значение ELinearConstraintMotion::LCM_Limited
203     Записывает в Data.LinearConstraint.YMotion значение ELinearConstraintMotion::LCM_Limited
204     Записывает в Data.LinearConstraint.ZMotion значение ELinearConstraintMotion::LCM_Limited
206     Если (Data.LinearConstraint.Limit == 0)
208       Записывает в Data.LinearConstraint.XMotion значение ELinearConstraintMotion::LCM_Locked
210     Иначе
210       Если (Data.LinearConstraint.Limit < 0)
212         Записывает в Data.LinearConstraint.XMotion значение ELinearConstraintMotion::LCM_Free
215     Записывает в Data.TwistConstraint.TwistMotion значение EAngularConstraintMotion::ACM_Limited
216     Записывает в Data.ConeConstraint.Swing1Motion значение EAngularConstraintMotion::ACM_Limited
217     Записывает в Data.ConeConstraint.Swing2Motion значение EAngularConstraintMotion::ACM_Limited
219     Если (Data.TwistConstraint.TwistLimitDegrees == 0)
221       Записывает в Data.TwistConstraint.TwistMotion значение EAngularConstraintMotion::ACM_Locked
223     Иначе
223       Если (Data.TwistConstraint.TwistLimitDegrees < 0)
225         Записывает в Data.TwistConstraint.TwistMotion значение EAngularConstraintMotion::ACM_Free
228     Если (Data.ConeConstraint.Swing1LimitDegrees == 0)
230       Записывает в Data.ConeConstraint.Swing1Motion значение EAngularConstraintMotion::ACM_Locked
232     Иначе
232       Если (Data.ConeConstraint.Swing1LimitDegrees < 0)
234         Записывает в Data.ConeConstraint.Swing1Motion значение EAngularConstraintMotion::ACM_Free
237     Если (Data.ConeConstraint.Swing2LimitDegrees == 0)
239       Записывает в Data.ConeConstraint.Swing2Motion значение EAngularConstraintMotion::ACM_Locked
241     Иначе
241       Если (Data.ConeConstraint.Swing2LimitDegrees < 0)
243         Записывает в Data.ConeConstraint.Swing2Motion значение EAngularConstraintMotion::ACM_Free
248 Иначе
250   Операция — Ar << Data.LinearConstraint
251   Операция — Ar << Data.ConeConstraint
252   Операция — Ar << Data.TwistConstraint
254 Операция — Ar << Data.bDisableCollision
255 Операция — Ar << Data.LinearProjectionAmount
256 Операция — Ar << Data.AngularProjectionAmount
257 Операция — Ar << Data.ParentInverseMassScale
258 Если (Ar.CustomVer(FPhysicsControlObjectVersion::GUID) >= FPhysicsControlObjectVersion::ControlRigIncludeDriveInJoint)
260   Если (Ar.CustomVer(FPhysicsControlObjectVersion::GUID) < FPhysicsControlObjectVersion::ControlRigSeparateOutJointFromBody)
262     Объявляет — FRigPhysicsDriveData Drive;
263     Операция — Ar << Drive
266 Возвращает Ar
```

<a id="sym-229481"></a>

## operator <<

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsData.cpp, строка 270 · function

```
FArchive & operator <<(FArchive & Ar,FRigPhysicsSimulationSpaceSettings & Data)
```

Границы Ctags · строки 270–302

```
272 Операция — Ar << Data.SpaceMovementAmount
273 Операция — Ar << Data.VelocityScaleZ
274 Операция — Ar << Data.bClampLinearVelocity
275 Операция — Ar << Data.MaxLinearVelocity
276 Операция — Ar << Data.bClampAngularVelocity
277 Операция — Ar << Data.MaxAngularVelocity
278 Операция — Ar << Data.bClampLinearAcceleration
279 Операция — Ar << Data.MaxLinearAcceleration
280 Операция — Ar << Data.bClampAngularAcceleration
281 Операция — Ar << Data.MaxAngularAcceleration
282 Операция — Ar << Data.LinearAccelerationThresholdForTeleport
283 Операция — Ar << Data.AngularAccelerationThresholdForTeleport
284 Если (Ar.CustomVer(FPhysicsControlObjectVersion::GUID) >= FPhysicsControlObjectVersion::ControlRigDetectTeleportFromDistanceChange)
286   Операция — Ar << Data.PositionChangeThresholdForTeleport
287   Операция — Ar << Data.OrientationChangeThresholdForTeleport
289 Если (Ar.CustomVer(FPhysicsControlObjectVersion::GUID) >= FPhysicsControlObjectVersion::ControlRigDetectTeleportFromDistanceChange)
291   Операция — Ar << Data.LinearDragMultiplier
292   Операция — Ar << Data.AngularDragMultiplier
294 Операция — Ar << Data.ExternalLinearDrag
295 Операция — Ar << Data.ExternalLinearVelocity
296 Операция — Ar << Data.ExternalAngularVelocity
297 Если (Ar.CustomVer(FPhysicsControlObjectVersion::GUID) >= FPhysicsControlObjectVersion::ControlRigDetectExternalVelocityTurbulence)
299   Операция — Ar << Data.ExternalTurbulenceVelocity
301 Возвращает Ar
```

<a id="sym-229482"></a>

## operator <<

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsData.cpp, строка 305 · function

```
FArchive & operator <<(FArchive & Ar,FRigPhysicsInertialForceSettings & Data)
```

Границы Ctags · строки 305–313

```
307 Операция — Ar << Data.Amount
308 Операция — Ar << Data.LinearEulerAmount
309 Операция — Ar << Data.AngularEulerAmount
310 Операция — Ar << Data.CentrifugalAmount
311 Операция — Ar << Data.CoriolisAmount
312 Возвращает Ar
```

<a id="sym-229483"></a>

## operator <<

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsData.cpp, строка 316 · function

```
FArchive & operator <<(FArchive & Ar,FRigPhysicsSimulationDragSettings & Data)
```

Границы Ctags · строки 316–325

```
318 Операция — Ar << Data.LinearDragMultiplier
319 Операция — Ar << Data.AngularDragMultiplier
320 Операция — Ar << Data.ExternalLinearDrag
321 Операция — Ar << Data.ExternalLinearVelocity
322 Операция — Ar << Data.ExternalAngularVelocity
323 Операция — Ar << Data.ExternalTurbulenceVelocity
324 Возвращает Ar
```

<a id="sym-229484"></a>

## operator <<

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsData.cpp, строка 328 · function

```
FArchive & operator <<(FArchive & Ar,FRigPhysicsSimulationSpaceMotion & Data)
```

Границы Ctags · строки 328–342

```
330 Операция — Ar << Data.VerticalMotionScale
331 Операция — Ar << Data.bClampLinearVelocity
332 Операция — Ar << Data.MaxLinearVelocity
333 Операция — Ar << Data.bClampAngularVelocity
334 Операция — Ar << Data.MaxAngularVelocity
335 Операция — Ar << Data.bClampLinearAcceleration
336 Операция — Ar << Data.MaxLinearAcceleration
337 Операция — Ar << Data.bClampAngularAcceleration
338 Операция — Ar << Data.MaxAngularAcceleration
339 Операция — Ar << Data.InertialForces
340 Операция — Ar << Data.Drag
341 Возвращает Ar
```

<a id="sym-229485"></a>

## operator <<

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsData.cpp, строка 345 · function

```
FArchive & operator <<(FArchive & Ar,FRigPhysicsTeleportDetectionSettings & Data)
```

Границы Ctags · строки 345–356

```
347 Операция — Ar << Data.bFromPositionChange
348 Операция — Ar << Data.PositionChangeThreshold
349 Операция — Ar << Data.bFromOrientationChange
350 Операция — Ar << Data.OrientationChangeThreshold
351 Операция — Ar << Data.bFromLinearAcceleration
352 Операция — Ar << Data.LinearAccelerationThreshold
353 Операция — Ar << Data.bFromAngularAcceleration
354 Операция — Ar << Data.AngularAccelerationThreshold
355 Возвращает Ar
```

<a id="sym-229486"></a>

## TranslateLegacyPhysicsSimulationSpaceSettings

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsData.cpp, строка 362 · function

```
void TranslateLegacyPhysicsSimulationSpaceSettings(FArchive & Ar,FRigPhysicsSimulationSpaceMotion & OutMotion,FRigPhysicsTeleportDetectionSettings & OutTeleport)
```

AST · строки 362–438

```
367 Объявляет — float SpaceMovementAmount = 1.0f;
368 Объявляет — float VelocityScaleZ = 1.0f;
369 Объявляет — bool bClampLinVel = false, bClampAngVel = false, bClampLinAcc = false, bClampAngAcc = false;
370 Объявляет — float MaxLinVel = 10000.0f, MaxAngVel = 10000.0f, MaxLinAcc = 10000.0f, MaxAngAcc = 10000.0f;
371 Объявляет — float LinAccThresh = 100000.0f, AngAccThresh = 100000.0f;
372 Объявляет — float PosThresh = 100.0f, OriThresh = 30.0f;
373 Объявляет — float LinDrag = 1.0f, AngDrag = 1.0f;
374 Объявляет — FVector ExtLinDrag = FVector::ZeroVector;
375 Объявляет — FVector ExtLinVel = FVector::ZeroVector;
376 Объявляет — FVector ExtAngVel = FVector::ZeroVector;
377 Объявляет — FVector ExtTurbulence = FVector::ZeroVector;
379 Операция — Ar << SpaceMovementAmount
380 Операция — Ar << VelocityScaleZ
381 Операция — Ar << bClampLinVel
381 Операция — Ar << MaxLinVel
382 Операция — Ar << bClampAngVel
382 Операция — Ar << MaxAngVel
383 Операция — Ar << bClampLinAcc
383 Операция — Ar << MaxLinAcc
384 Операция — Ar << bClampAngAcc
384 Операция — Ar << MaxAngAcc
385 Операция — Ar << LinAccThresh
386 Операция — Ar << AngAccThresh
387 Если (Ar.CustomVer(FPhysicsControlObjectVersion::GUID) >= FPhysicsControlObjectVersion::ControlRigDetectTeleportFromDistanceChange)
389   Операция — Ar << PosThresh
390   Операция — Ar << OriThresh
392 Если (Ar.CustomVer(FPhysicsControlObjectVersion::GUID) >= FPhysicsControlObjectVersion::ControlRigDetectTeleportFromDistanceChange)
394   Операция — Ar << LinDrag
395   Операция — Ar << AngDrag
397 Операция — Ar << ExtLinDrag
398 Операция — Ar << ExtLinVel
399 Операция — Ar << ExtAngVel
400 Если (Ar.CustomVer(FPhysicsControlObjectVersion::GUID) >= FPhysicsControlObjectVersion::ControlRigDetectExternalVelocityTurbulence)
402   Операция — Ar << ExtTurbulence
405 Записывает в OutMotion.VerticalMotionScale значение VelocityScaleZ
406 Записывает в OutMotion.bClampLinearVelocity значение bClampLinVel
407 Записывает в OutMotion.MaxLinearVelocity значение MaxLinVel
408 Записывает в OutMotion.bClampAngularVelocity значение bClampAngVel
409 Записывает в OutMotion.MaxAngularVelocity значение MaxAngVel
410 Записывает в OutMotion.bClampLinearAcceleration значение bClampLinAcc
411 Записывает в OutMotion.MaxLinearAcceleration значение MaxLinAcc
412 Записывает в OutMotion.bClampAngularAcceleration значение bClampAngAcc
413 Записывает в OutMotion.MaxAngularAcceleration значение MaxAngAcc
414 Записывает в OutMotion.InertialForces.Amount значение SpaceMovementAmount
417 Записывает в OutMotion.InertialForces.LinearEulerAmount значение 1.0f
418 Записывает в OutMotion.InertialForces.AngularEulerAmount значение 1.0f
419 Записывает в OutMotion.InertialForces.CentrifugalAmount значение 1.0f
420 Записывает в OutMotion.InertialForces.CoriolisAmount значение 1.0f
421 Записывает в OutMotion.Drag.LinearDragMultiplier значение LinDrag
422 Записывает в OutMotion.Drag.AngularDragMultiplier значение AngDrag
423 Записывает в OutMotion.Drag.ExternalLinearDrag значение ExtLinDrag
424 Записывает в OutMotion.Drag.ExternalLinearVelocity значение ExtLinVel
425 Записывает в OutMotion.Drag.ExternalAngularVelocity значение ExtAngVel
426 Записывает в OutMotion.Drag.ExternalTurbulenceVelocity значение ExtTurbulence
430 Записывает в OutTeleport.bFromLinearAcceleration значение LinAccThresh > 0.0f
431 Записывает в OutTeleport.LinearAccelerationThreshold значение LinAccThresh > 0.0f ? LinAccThresh : 100000.0f
432 Записывает в OutTeleport.bFromAngularAcceleration значение AngAccThresh > 0.0f
433 Записывает в OutTeleport.AngularAccelerationThreshold значение AngAccThresh > 0.0f ? AngAccThresh : 100000.0f
434 Записывает в OutTeleport.bFromPositionChange значение PosThresh > 0.0f
435 Записывает в OutTeleport.PositionChangeThreshold значение PosThresh > 0.0f ? PosThresh : 100.0f
436 Записывает в OutTeleport.bFromOrientationChange значение OriThresh > 0.0f
437 Записывает в OutTeleport.OrientationChangeThreshold значение OriThresh > 0.0f ? OriThresh : 30.0f
```

<a id="sym-229487"></a>

## ConvertLegacyPhysicsSimulationSpaceSettings

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsData.cpp, строка 443 · function

```
void ConvertLegacyPhysicsSimulationSpaceSettings(const FRigPhysicsSimulationSpaceSettings & In,FRigPhysicsSimulationSpaceMotion & OutMotion,FRigPhysicsTeleportDetectionSettings & OutTeleport)
```

AST · строки 443–481

```
448 Записывает в OutMotion.VerticalMotionScale значение In.VelocityScaleZ
449 Записывает в OutMotion.bClampLinearVelocity значение In.bClampLinearVelocity
450 Записывает в OutMotion.MaxLinearVelocity значение In.MaxLinearVelocity
451 Записывает в OutMotion.bClampAngularVelocity значение In.bClampAngularVelocity
452 Записывает в OutMotion.MaxAngularVelocity значение In.MaxAngularVelocity
453 Записывает в OutMotion.bClampLinearAcceleration значение In.bClampLinearAcceleration
454 Записывает в OutMotion.MaxLinearAcceleration значение In.MaxLinearAcceleration
455 Записывает в OutMotion.bClampAngularAcceleration значение In.bClampAngularAcceleration
456 Записывает в OutMotion.MaxAngularAcceleration значение In.MaxAngularAcceleration
457 Записывает в OutMotion.InertialForces.Amount значение In.SpaceMovementAmount
458 Записывает в OutMotion.InertialForces.LinearEulerAmount значение 1.0f
459 Записывает в OutMotion.InertialForces.AngularEulerAmount значение 1.0f
460 Записывает в OutMotion.InertialForces.CentrifugalAmount значение 1.0f
461 Записывает в OutMotion.InertialForces.CoriolisAmount значение 1.0f
462 Записывает в OutMotion.Drag.LinearDragMultiplier значение In.LinearDragMultiplier
463 Записывает в OutMotion.Drag.AngularDragMultiplier значение In.AngularDragMultiplier
464 Записывает в OutMotion.Drag.ExternalLinearDrag значение In.ExternalLinearDrag
465 Записывает в OutMotion.Drag.ExternalLinearVelocity значение In.ExternalLinearVelocity
466 Записывает в OutMotion.Drag.ExternalAngularVelocity значение In.ExternalAngularVelocity
467 Записывает в OutMotion.Drag.ExternalTurbulenceVelocity значение In.ExternalTurbulenceVelocity
469 Записывает в OutTeleport.bFromLinearAcceleration значение In.LinearAccelerationThresholdForTeleport > 0.0f
470 Записывает в OutTeleport.LinearAccelerationThreshold значение In.LinearAccelerationThresholdForTeleport > 0.0f ? In.LinearAccelerationThresholdForTeleport : 100000.0f
472 Записывает в OutTeleport.bFromAngularAcceleration значение In.AngularAccelerationThresholdForTeleport > 0.0f
473 Записывает в OutTeleport.AngularAccelerationThreshold значение In.AngularAccelerationThresholdForTeleport > 0.0f ? In.AngularAccelerationThresholdForTeleport : 100000.0f
475 Записывает в OutTeleport.bFromPositionChange значение In.PositionChangeThresholdForTeleport > 0.0f
476 Записывает в OutTeleport.PositionChangeThreshold значение In.PositionChangeThresholdForTeleport > 0.0f ? In.PositionChangeThresholdForTeleport : 100.0f
478 Записывает в OutTeleport.bFromOrientationChange значение In.OrientationChangeThresholdForTeleport > 0.0f
479 Записывает в OutTeleport.OrientationChangeThreshold значение In.OrientationChangeThresholdForTeleport > 0.0f ? In.OrientationChangeThresholdForTeleport : 30.0f
```

<a id="sym-229488"></a>

## BuildLegacyPhysicsSimulationSpaceSettingsView

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsData.cpp, строка 488 · function

```
FRigPhysicsSimulationSpaceSettings BuildLegacyPhysicsSimulationSpaceSettingsView(const FRigPhysicsSimulationSpaceMotion & Motion,const FRigPhysicsTeleportDetectionSettings & Teleport)
```

AST · строки 488–515

```
492 Объявляет — FRigPhysicsSimulationSpaceSettings Out;
493 Записывает в Out.SpaceMovementAmount значение Motion.InertialForces.Amount
494 Записывает в Out.VelocityScaleZ значение Motion.VerticalMotionScale
495 Записывает в Out.bClampLinearVelocity значение Motion.bClampLinearVelocity
496 Записывает в Out.MaxLinearVelocity значение Motion.MaxLinearVelocity
497 Записывает в Out.bClampAngularVelocity значение Motion.bClampAngularVelocity
498 Записывает в Out.MaxAngularVelocity значение Motion.MaxAngularVelocity
499 Записывает в Out.bClampLinearAcceleration значение Motion.bClampLinearAcceleration
500 Записывает в Out.MaxLinearAcceleration значение Motion.MaxLinearAcceleration
501 Записывает в Out.bClampAngularAcceleration значение Motion.bClampAngularAcceleration
502 Записывает в Out.MaxAngularAcceleration значение Motion.MaxAngularAcceleration
503 Записывает в Out.LinearDragMultiplier значение Motion.Drag.LinearDragMultiplier
504 Записывает в Out.AngularDragMultiplier значение Motion.Drag.AngularDragMultiplier
505 Записывает в Out.ExternalLinearDrag значение Motion.Drag.ExternalLinearDrag
506 Записывает в Out.ExternalLinearVelocity значение Motion.Drag.ExternalLinearVelocity
507 Записывает в Out.ExternalAngularVelocity значение Motion.Drag.ExternalAngularVelocity
508 Записывает в Out.ExternalTurbulenceVelocity значение Motion.Drag.ExternalTurbulenceVelocity
510 Записывает в Out.LinearAccelerationThresholdForTeleport значение Teleport.bFromLinearAcceleration ? Teleport.LinearAccelerationThreshold : 0.0f
511 Записывает в Out.AngularAccelerationThresholdForTeleport значение Teleport.bFromAngularAcceleration ? Teleport.AngularAccelerationThreshold : 0.0f
512 Записывает в Out.PositionChangeThresholdForTeleport значение Teleport.bFromPositionChange ? Teleport.PositionChangeThreshold : 0.0f
513 Записывает в Out.OrientationChangeThresholdForTeleport значение Teleport.bFromOrientationChange ? Teleport.OrientationChangeThreshold : 0.0f
514 Возвращает Out
```

<a id="sym-229489"></a>

## operator <<

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsData.cpp, строка 518 · function

```
FArchive & operator <<(FArchive & Ar,FRigPhysicsSolverSettings & Data)
```

Границы Ctags · строки 518–627

```
520 Операция — Ar << Data.SimulationSpace
521 Операция — Ar << Data.CollisionSpace
522 Операция — Ar << Data.SpaceBone
523 Операция — Ar << Data.Collision
524 Операция — Ar << Data.Gravity
525 Операция — Ar << Data.PositionIterations
526 Операция — Ar << Data.VelocityIterations
527 Операция — Ar << Data.ProjectionIterations
528 Операция — Ar << Data.MaxNumRollingAverageStepTimes
529 Если (Ar.CustomVer(FPhysicsControlObjectVersion::GUID) >= FPhysicsControlObjectVersion::ControlRigSolverSettingsIncludesCollisionBoundsExpansion)
531   Операция — Ar << Data.CollisionBoundsExpansion
532   Операция — Ar << Data.BoundsVelocityMultiplier
533   Операция — Ar << Data.MaxVelocityBoundsExpansion
535 Операция — Ar << Data.MaxDepenetrationVelocity
536 Операция — Ar << Data.FixedTimeStep
537 Операция — Ar << Data.MaxTimeSteps
538 Операция — Ar << Data.MaxDeltaTime
539 Операция — Ar << Data.bUseLinearJointSolver
540 Операция — Ar << Data.bSolveJointPositionsLast
541 Операция — Ar << Data.bUseManifolds
543 Если (Ar.CustomVer(FPhysicsControlObjectVersion::GUID) >= FPhysicsControlObjectVersion::ControlRigAllowCCD)
545   Операция — Ar << Data.bAllowCCD
548 Операция — Ar << Data.PositionThresholdForReset
549 Если (Ar.CustomVer(FPhysicsControlObjectVersion::GUID) >= FPhysicsControlObjectVersion::ControlRigSpeedThresholdForReset)
551   Операция — Ar << Data.KinematicSpeedThresholdForReset
553 Если (Ar.CustomVer(FPhysicsControlObjectVersion::GUID) >= FPhysicsControlObjectVersion::ControlRigAccelerationThresholdForReset)
555   Операция — Ar << Data.KinematicAccelerationThresholdForReset
557 Если (Ar.CustomVer(FPhysicsControlObjectVersion::GUID) < FPhysicsControlObjectVersion::ControlRigRemoveResetCooldownFrames)
559   Если (Ar.CustomVer(FPhysicsControlObjectVersion::GUID) >= FPhysicsControlObjectVersion::ControlRigResetCooldownFrames)
561     Объявляет — int ResetCooldownFrames = 0;
562     Операция — Ar << ResetCooldownFrames
565 Если (Ar.CustomVer(FPhysicsControlObjectVersion::GUID) >= FPhysicsControlObjectVersion::ControlRigAutomaticallyAddPhysicsBodyComponents)
567   Операция — Ar << Data.bAutomaticallyAddPhysicsBodyComponents
569 Если (Ar.CustomVer(FPhysicsControlObjectVersion::GUID) >= FPhysicsControlObjectVersion::ControlRigWorldCollision)
571   Операция — Ar << Data.WorldCollisionType
572   Если (Ar.CustomVer(FRigPhysicsObjectVersion::GUID) < FRigPhysicsObjectVersion::WorldCollisionExpiryFramesRemoved)
575     Объявляет — int32 LegacyWorldCollisionExpiryFrames = 0;
576     Операция — Ar << LegacyWorldCollisionExpiryFrames
578   Операция — Ar << Data.WorldCollisionBoundsExpansion
584 Если (Ar.CustomVer(FRigPhysicsObjectVersion::GUID) >= FRigPhysicsObjectVersion::WorldCollisionFilterFlags)
586   Операция — Ar << Data.bWorldCollisionIncludePhysics
587   Операция — Ar << Data.bWorldCollisionIncludeQuery
588   Операция — Ar << Data.bWorldCollisionIncludeProbe
591 Если (Ar.CustomVer(FRigPhysicsObjectVersion::GUID) >= FRigPhysicsObjectVersion::ResetGatesSplit)
593   Операция — Ar << Data.bResetFromPosition
594   Операция — Ar << Data.bResetFromKinematicSpeed
595   Операция — Ar << Data.bResetFromKinematicAcceleration
597 Иначе
597   Если (Ar.IsLoading())
600     Записывает в Data.bResetFromPosition значение Data.PositionThresholdForReset > 0.0f
601     Записывает в Data.bResetFromKinematicSpeed значение Data.KinematicSpeedThresholdForReset > 0.0f
602     Записывает в Data.bResetFromKinematicAcceleration значение Data.KinematicAccelerationThresholdForReset > 0.0f
606     Если (Data.PositionThresholdForReset == 0.0f)
608       Записывает в Data.PositionThresholdForReset значение 10000.0f
610     Если (Data.KinematicSpeedThresholdForReset == 0.0f)
612       Записывает в Data.KinematicSpeedThresholdForReset значение 5000.0f
614     Если (Data.KinematicAccelerationThresholdForReset == 0.0f)
616       Записывает в Data.KinematicAccelerationThresholdForReset значение 100000.0f
620 Если (Ar.CustomVer(FRigPhysicsObjectVersion::GUID) >= FRigPhysicsObjectVersion::EvaluationIntervalReset)
622   Операция — Ar << Data.bResetFromEvaluationInterval
623   Операция — Ar << Data.EvaluationIntervalThresholdForReset
626 Возвращает Ar
```

<a id="sym-229490"></a>

## operator <<

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsData.cpp, строка 630 · function

```
FArchive & operator <<(FArchive & Ar,FRigPhysicsDriveData & Data)
```

Границы Ctags · строки 630–729

```
632 Если (Ar.CustomVer(FPhysicsControlObjectVersion::GUID) >= FPhysicsControlObjectVersion::ControlRigSupportFullDriveConstraintData)
634   Операция — Ar << Data.LinearDriveConstraint
635   Операция — Ar << Data.AngularDriveConstraint
637 Иначе
639   Объявляет — bool bEnable = false;
640   Объявляет — float LinearStrength = 0.0f;
641   Объявляет — float LinearDampingRatio = 1.0f;
642   Объявляет — float LinearExtraDamping = 0.0f;
643   Объявляет — float MaxForce = 0.0;
644   Объявляет — float AngularStrength = 0.0f;
645   Объявляет — float AngularDampingRatio = 1.0f;
646   Объявляет — float AngularExtraDamping = 0.0f;
647   Объявляет — float MaxTorque = 0.0f;
649   Операция — Ar << bEnable
650   Операция — Ar << LinearStrength
651   Операция — Ar << LinearDampingRatio
652   Операция — Ar << LinearExtraDamping
653   Операция — Ar << MaxForce
654   Операция — Ar << AngularStrength
655   Операция — Ar << AngularDampingRatio
656   Операция — Ar << AngularExtraDamping
657   Операция — Ar << MaxTorque
659   Если (Ar.IsLoading())
662     Объявляет — float AngularSpring;
663     Объявляет — float AngularDamping;
665     Объявляет — float LinearSpring;
666     Объявляет — float LinearDamping;
668     Вызывает UE::PhysicsControl::ConvertStrengthToSpringParams( AngularSpring, AngularDamping, AngularStrength, AngularDampingRatio, AngularExtraDamping)
671     Вызывает UE::PhysicsControl::ConvertStrengthToSpringParams( LinearSpring, LinearDamping, LinearStrength, LinearDampingRatio, LinearExtraDamping)
677     Обновляет LinearSpring операцией /= с Chaos::ConstraintSettings::LinearDriveStiffnessScale()
678     Обновляет LinearDamping операцией /= с Chaos::ConstraintSettings::LinearDriveDampingScale()
679     Обновляет AngularSpring операцией /= с Chaos::ConstraintSettings::AngularDriveStiffnessScale()
680     Обновляет AngularDamping операцией /= с Chaos::ConstraintSettings::AngularDriveDampingScale()
682     Записывает в Data.LinearDriveConstraint.XDrive.Stiffness значение LinearSpring
683     Записывает в Data.LinearDriveConstraint.YDrive.Stiffness значение LinearSpring
684     Записывает в Data.LinearDriveConstraint.ZDrive.Stiffness значение LinearSpring
686     Записывает в Data.LinearDriveConstraint.XDrive.Damping значение LinearDamping
687     Записывает в Data.LinearDriveConstraint.YDrive.Damping значение LinearDamping
688     Записывает в Data.LinearDriveConstraint.ZDrive.Damping значение LinearDamping
690     Записывает в Data.LinearDriveConstraint.XDrive.MaxForce значение MaxForce
691     Записывает в Data.LinearDriveConstraint.YDrive.MaxForce значение MaxForce
692     Записывает в Data.LinearDriveConstraint.ZDrive.MaxForce значение MaxForce
694     Записывает в Data.AngularDriveConstraint.SlerpDrive.Stiffness значение AngularSpring
695     Записывает в Data.AngularDriveConstraint.SwingDrive.Stiffness значение AngularSpring
696     Записывает в Data.AngularDriveConstraint.TwistDrive.Stiffness значение AngularSpring
698     Записывает в Data.AngularDriveConstraint.SlerpDrive.Damping значение AngularDamping
699     Записывает в Data.AngularDriveConstraint.SwingDrive.Damping значение AngularDamping
700     Записывает в Data.AngularDriveConstraint.TwistDrive.Damping значение AngularDamping
702     Записывает в Data.AngularDriveConstraint.SlerpDrive.MaxForce значение MaxTorque
703     Записывает в Data.AngularDriveConstraint.SwingDrive.MaxForce значение MaxTorque
704     Записывает в Data.AngularDriveConstraint.TwistDrive.MaxForce значение MaxTorque
706     Записывает в Data.LinearDriveConstraint.XDrive.bEnablePositionDrive значение bEnable
707     Записывает в Data.LinearDriveConstraint.YDrive.bEnablePositionDrive значение bEnable
708     Записывает в Data.LinearDriveConstraint.ZDrive.bEnablePositionDrive значение bEnable
710     Записывает в Data.LinearDriveConstraint.XDrive.bEnableVelocityDrive значение bEnable
711     Записывает в Data.LinearDriveConstraint.YDrive.bEnableVelocityDrive значение bEnable
712     Записывает в Data.LinearDriveConstraint.ZDrive.bEnableVelocityDrive значение bEnable
714     Записывает в Data.AngularDriveConstraint.SlerpDrive.bEnablePositionDrive значение bEnable
715     Записывает в Data.AngularDriveConstraint.SwingDrive.bEnablePositionDrive значение bEnable
716     Записывает в Data.AngularDriveConstraint.TwistDrive.bEnablePositionDrive значение bEnable
718     Записывает в Data.AngularDriveConstraint.SlerpDrive.bEnableVelocityDrive значение bEnable
719     Записывает в Data.AngularDriveConstraint.SwingDrive.bEnableVelocityDrive значение bEnable
720     Записывает в Data.AngularDriveConstraint.TwistDrive.bEnableVelocityDrive значение bEnable
723 Операция — Ar << Data.SkeletalAnimationVelocityMultiplier
724 Если (Ar.CustomVer(FPhysicsControlObjectVersion::GUID) >= FPhysicsControlObjectVersion::ControlRigDriveRelativeToAnimation)
726   Операция — Ar << Data.bUseSkeletalAnimation
728 Возвращает Ar
```

<a id="sym-229491"></a>

## operator <<

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsData.cpp, строка 732 · function

```
FArchive & operator <<(FArchive & Ar,FRigPhysicsBodySolverSettings & Data)
```

Границы Ctags · строки 732–746

```
734 Операция — Ar << Data.PhysicsSolverComponentKey
735 Операция — Ar << Data.TargetBone
736 Операция — Ar << Data.SourceBone
737 Если (Ar.CustomVer(FPhysicsControlObjectVersion::GUID) >= FPhysicsControlObjectVersion::ControlRigUseAutomaticSolver)
739   Операция — Ar << Data.bUseAutomaticSolver
741 Если (Ar.CustomVer(FPhysicsControlObjectVersion::GUID) >= FPhysicsControlObjectVersion::ControlRigBodyIncludeInChecksForReset)
743   Операция — Ar << Data.bIncludeInChecksForReset
745 Возвращает Ar
```

<a id="sym-229492"></a>

## operator <<

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsData.cpp, строка 749 · function

```
FArchive & operator <<(FArchive & Ar,FRigPhysicsCollision & Data)
```

Границы Ctags · строки 749–763

```
751 Операция — Ar << Data.Boxes
752 Операция — Ar << Data.Spheres
753 Операция — Ar << Data.Capsules
754 Если (Ar.CustomVer(FPhysicsControlObjectVersion::GUID) >= FPhysicsControlObjectVersion::ControlRigCollisionHasMaterial)
756   Операция — Ar << Data.Material
758 Если (Ar.CustomVer(FPhysicsControlObjectVersion::GUID) >= FPhysicsControlObjectVersion::ControlRigConvexCollision)
760   Операция — Ar << Data.Convexes
762 Возвращает Ar
```

<a id="sym-229493"></a>

## FRigPhysicsBodySolverSettings::OnRigHierarchyKeyChanged

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsData.cpp, строка 766 · function

```
void FRigPhysicsBodySolverSettings::OnRigHierarchyKeyChanged(const FRigHierarchyKey & InOldKey,const FRigHierarchyKey & InNewKey)
```

AST · строки 766–787

```
769 Если (InOldKey.IsComponent() && InNewKey.IsComponent())
771   Если (PhysicsSolverComponentKey == InOldKey.GetComponent())
773     Записывает в PhysicsSolverComponentKey значение InNewKey.GetComponent()
776 Если (InOldKey.IsElement() && InNewKey.IsElement())
778   Если (SourceBone == InOldKey.GetElement())
780     Записывает в SourceBone значение InNewKey.GetElement()
782   Если (TargetBone == InOldKey.GetElement())
784     Записывает в TargetBone значение InNewKey.GetElement()
```

<a id="sym-229494"></a>

## operator <<

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsData.cpp, строка 790 · function

```
FArchive & operator <<(FArchive & Ar,FRigPhysicsDynamics & Data)
```

Границы Ctags · строки 790–815

```
792 Если (Ar.CustomVer(FPhysicsControlObjectVersion::GUID) >= FPhysicsControlObjectVersion::ControlRigBodyDynamicsHasDensity)
794   Операция — Ar << Data.Density
796 Операция — Ar << Data.MassOverride
797 Операция — Ar << Data.bOverrideCentreOfMass
798 Операция — Ar << Data.CentreOfMassOverride
799 Если (Ar.CustomVer(FPhysicsControlObjectVersion::GUID) >= FPhysicsControlObjectVersion::ControlRigCentreOfMassNudge)
801   Операция — Ar << Data.CentreOfMassNudge
803 Операция — Ar << Data.bOverrideMomentsOfInertia
804 Операция — Ar << Data.MomentsOfInertiaOverride
805 Если (Ar.CustomVer(FPhysicsControlObjectVersion::GUID) >= FPhysicsControlObjectVersion::ControlRigSupportBodyDamping)
807   Операция — Ar << Data.LinearDamping
808   Операция — Ar << Data.AngularDamping
810 Если (Ar.CustomVer(FRigPhysicsObjectVersion::GUID) >= FRigPhysicsObjectVersion::BodyDampingScaleByInverseMass)
812   Операция — Ar << Data.bScaleDampingByInverseMass
814 Возвращает Ar
```

<a id="sym-229495"></a>

## operator <<

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsData.cpp, строка 818 · function

```
FArchive & operator <<(FArchive & Ar,FRigPhysicsMaterial & Data)
```

Границы Ctags · строки 818–825

```
820 Операция — Ar << Data.Friction
821 Операция — Ar << Data.Restitution
822 Операция — Ar << Data.FrictionCombineMode
823 Операция — Ar << Data.RestitutionCombineMode
824 Возвращает Ar
```

<a id="sym-229496"></a>

## FRigUnit_AddPhysicsComponents_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsExecution.cpp, строка 22 · function

```
FRigUnit_AddPhysicsComponents_Execute()
```

AST · строки 22–108

```
24 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
25 Если (!ExecuteContext.Hierarchy)
27   Завершает вызов без значения
29 Если (ExecuteContext.GetEventName() != FRigUnit_PrepareForExecution::EventName)
31   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_ERROR(TEXT("AddPhysicsComponents can only be used during Setup"))
32   Завершает вызов без значения
35 Если (URigHierarchyController* Controller = ExecuteContext.Hierarchy->GetController())
37   Объявляет — FRigHierarchyControllerInstructionBracket InstructionBracket( Controller, ExecuteContext.GetInstructionIndex());
40   Записывает в PhysicsBodyComponentKey значение Controller->AddComponent( FRigPhysicsBodyComponent::StaticStruct(), FRigPhysicsBodyComponent::GetDefaultName(), Owner)
42   Если (PhysicsBodyComponentKey.IsValid())
44     Если (FRigPhysicsBodyComponent* Component = Cast<FRigPhysicsBodyComponent>( ExecuteContext.Hierarchy->FindComponent(PhysicsBodyComponentKey)))
47       Записывает в Component->BodySolverSettings значение Solver
48       Записывает в Component->Dynamics значение Dynamics
49       Записывает в Component->BodyData значение BodyData
50       Записывает в Component->Collision значение Collision
51       Если (Collision.IsEmpty())
53         Вызывает Component->AutoCalculateCollision(ExecuteContext.Hierarchy)
57     Если (bAddJoint)
59       Записывает в PhysicsJointComponentKey значение Controller->AddComponent( FRigPhysicsJointComponent::StaticStruct(), FRigPhysicsJointComponent::GetDefaultName(), Owner)
61       Если (PhysicsJointComponentKey.IsValid())
63         Если (FRigPhysicsJointComponent* Component = Cast<FRigPhysicsJointComponent>( ExecuteContext.Hierarchy->FindComponent(PhysicsJointComponentKey)))
67           Записывает в Component->ChildBodyComponentKey значение PhysicsBodyComponentKey
68           Записывает в Component->JointData значение JointData
69           Записывает в Component->DriveData значение DriveData
70           Обновляет Component->DirtyFlags операцией |= с ERigPhysicsJointComponentDirtyFlags::All
75     Если (bAddSimSpaceControl)
77       Записывает в SimSpaceControlComponentKey значение Controller->AddComponent(FRigPhysicsControlComponent::StaticStruct(), TEXT("SimSpaceControl"), Owner)
79       Если (SimSpaceControlComponentKey.IsValid())
81         Если (FRigPhysicsControlComponent* Component = Cast<FRigPhysicsControlComponent>( ExecuteContext.Hierarchy->FindComponent(SimSpaceControlComponentKey)))
84           Записывает в Component->bUseParentBodyAsDefault значение false
85           Записывает в Component->ChildBodyComponentKey значение PhysicsBodyComponentKey
86           Записывает в Component->ControlData значение SimSpaceControlData
91     Если (bAddParentSpaceControl)
93       Записывает в ParentSpaceControlComponentKey значение Controller->AddComponent(FRigPhysicsControlComponent::StaticStruct(), TEXT("ParentSpaceControl"), Owner)
95       Если (ParentSpaceControlComponentKey.IsValid())
97         Если (FRigPhysicsControlComponent* Component = Cast<FRigPhysicsControlComponent>( ExecuteContext.Hierarchy->FindComponent(ParentSpaceControlComponentKey)))
100           Записывает в Component->bUseParentBodyAsDefault значение true
101           Записывает в Component->ChildBodyComponentKey значение PhysicsBodyComponentKey
102           Записывает в Component->ControlData значение ParentSpaceControlData
```

<a id="sym-229497"></a>

## SetCommonProperties

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsExecution.cpp, строка 111 · function

```
void SetCommonProperties(FRigPhysicsCollisionShape & Shape,const FKShapeElem & ShapeElem)
```

AST · строки 111–116

```
113 Записывает в Shape.RestOffset значение ShapeElem.RestOffset
114 Записывает в Shape.Name значение ShapeElem.GetName()
115 Записывает в Shape.bContributeToMass значение ShapeElem.GetContributeToMass()
```

<a id="sym-229498"></a>

## SetUpJointData

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsExecution.cpp, строка 119 · function

```
void SetUpJointData(FRigPhysicsJointData & JointData,const FConstraintInstance & ConstraintInstance,const FConstraintProfileProperties & ConstraintProfileProperties)
```

AST · строки 119–139

```
124 Записывает в JointData.bAutoCalculateChildOffset значение false
125 Записывает в JointData.bAutoCalculateParentOffset значение false
127 Записывает в JointData.ExtraChildOffset значение ConstraintInstance.GetRefFrame(EConstraintFrame::Frame1)
128 Записывает в JointData.ExtraParentOffset значение ConstraintInstance.GetRefFrame(EConstraintFrame::Frame2)
130 Вызывает JointData.ExtraParentOffset.SetRotation(JointData.ExtraParentOffset.GetRotation() * ConstraintInstance.AngularRotationOffset.Quaternion())
133 Записывает в JointData.LinearConstraint значение ConstraintProfileProperties.LinearLimit
134 Записывает в JointData.ConeConstraint значение ConstraintProfileProperties.ConeLimit
135 Записывает в JointData.TwistConstraint значение ConstraintProfileProperties.TwistLimit
137 Записывает в JointData.LinearProjectionAmount значение ConstraintProfileProperties.ProjectionLinearAlpha
138 Записывает в JointData.AngularProjectionAmount значение ConstraintProfileProperties.ProjectionAngularAlpha
```

<a id="sym-229499"></a>

## FindPhysicsBodyComponentWithSolver

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsExecution.cpp, строка 142 · function

```
FRigComponentKey FindPhysicsBodyComponentWithSolver(const URigHierarchy * Hierarchy,const FRigElementKey & ElementKey,const FRigComponentKey & SolverKey)
```

AST · строки 142–168

```
147 Объявляет — const TArray<FRigComponentKey> CandidateBodyComponentKeys = Hierarchy->GetComponentKeys(ElementKey);
149 Если (const FRigComponentKey* CC = CandidateBodyComponentKeys.FindByPredicate( [SolverKey, &Hierarchy](const FRigComponentKey& Other) { if (const FRigPhysicsBodyComponent* PBC = Cast<FRigPhysicsBodyComponent>( Hierarchy->FindComponent(Other))) { if (PBC->BodySolverSettings.bUseAutomaticSolver || PBC->BodySolverSettings.PhysicsSolverComponentKey == SolverKey) { return true; } } return false; }))
163   Возвращает *CC
166 Возвращает FRigComponentKey()
```

<a id="sym-229500"></a>

## FindPhysicsBodyComponentWithSolver::__anonf254daf10102

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsExecution.cpp, строка 150 · function

```
FindPhysicsBodyComponentWithSolver::__anonf254daf10102(const FRigComponentKey& Other)
```

Лямбда AST · строки 150–161

```
150 Захват лямбды — [SolverKey, &Hierarchy]
151 Если (const FRigPhysicsBodyComponent* PBC = Cast<FRigPhysicsBodyComponent>( Hierarchy->FindComponent(Other)))
154   Если (PBC->BodySolverSettings.bUseAutomaticSolver || PBC->BodySolverSettings.PhysicsSolverComponentKey == SolverKey)
157     Возвращает true
160 Возвращает false
```

<a id="sym-229501"></a>

## FRigUnit_HierarchyInstantiateFromPhysicsAsset_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsExecution.cpp, строка 171 · function

```
FRigUnit_HierarchyInstantiateFromPhysicsAsset_Execute()
```

AST · строки 171–569

```
173 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
174 Если (!ExecuteContext.Hierarchy)
176   Завершает вызов без значения
178 Если (ExecuteContext.GetEventName() != FRigUnit_PrepareForExecution::EventName)
180   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_ERROR(TEXT("InstantiateFromPhysicsAsset can only be used during Setup"))
181   Завершает вызов без значения
186 Вызывает PhysicsBodyComponentKeys.Reset()
187 Вызывает PhysicsJointComponentKeys.Reset()
188 Вызывает SimSpaceControlComponentKeys.Reset()
189 Вызывает ParentSpaceControlComponentKeys.Reset()
191 Если (!PhysicsAsset)
193   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_ERROR(TEXT("InstantiateFromPhysicsAsset needs a valid physics asset"))
194   Завершает вызов без значения
197 Объявляет — URigHierarchyController * Controller = ExecuteContext.Hierarchy->GetController();
198 Если (!Controller)
200   Завершает вызов без значения
203 Объявляет — FRigHierarchyControllerInstructionBracket InstructionBracket(Controller, ExecuteContext.GetInstructionIndex());
206 Объявляет — TMap<FName, FRigComponentKey> BoneToBodyComponentKeyMap;
208 Перебор — for (TObjectPtr<USkeletalBodySetup> SkeletalBodySetup : PhysicsAsset->SkeletalBodySetups)
210   Если (!SkeletalBodySetup)
212     Переходит к следующей итерации — continue;
217   Объявляет — bool bNeedBodyAsHelper = false;
220   Объявляет — const FName BoneName = SkeletalBodySetup->BoneName;
221   Объявляет — const FRigElementKey OwnerElementKey(BoneName, ERigElementType::Bone);
222   Если (!ExecuteContext.Hierarchy->Find(OwnerElementKey))
224     Переходит к следующей итерации — continue;
226   Если (!BonesToUse.IsEmpty() && BonesToUse.Find(OwnerElementKey) == INDEX_NONE)
228     Если (bMakeHelperBodies)
236       Перебор — for (const TObjectPtr<UPhysicsConstraintTemplate>& ConstraintTemplate : PhysicsAsset->ConstraintSetup)
238         Если (!ConstraintTemplate)
240           Переходит к следующей итерации — continue;
242         Объявляет — FConstraintInstance& ConstraintInstance = ConstraintTemplate->DefaultInstance;
243         Объявляет — const FName ChildBoneName = ConstraintInstance.ConstraintBone1;
244         Объявляет — const FName ParentBoneName = ConstraintInstance.ConstraintBone2;
246         Если (BoneName == ParentBoneName && ExecuteContext.Hierarchy->Find(FRigElementKey(ChildBoneName, ERigElementType::Bone)) && BonesToUse.Find(FRigElementKey(ChildBoneName, ERigElementType::Bone)) != INDEX_NONE)
250           Записывает в bNeedBodyAsHelper значение true
251           Выходит из ближайшего цикла или switch — break;
255         Если (BoneName == ChildBoneName && ExecuteContext.Hierarchy->Find(FRigElementKey(ParentBoneName, ERigElementType::Bone)) && BonesToUse.Find(FRigElementKey(ParentBoneName, ERigElementType::Bone)) != INDEX_NONE)
259           Записывает в bNeedBodyAsHelper значение true
260           Выходит из ближайшего цикла или switch — break;
264       Если (!bNeedBodyAsHelper)
266         Переходит к следующей итерации — continue;
269     Иначе
271       Переходит к следующей итерации — continue;
281   Объявляет — FRigComponentKey PhysicsBodyComponentKey = FindPhysicsBodyComponentWithSolver( ExecuteContext.Hierarchy, OwnerElementKey, PhysicsSolverComponentKey);
297   Если (!(PhysicsBodyComponentKey.IsValid() && bNeedBodyAsHelper))
299     Объявляет — FRigPhysicsCollision Collision;
300     Объявляет — FRigPhysicsDynamics Dynamics;
301     Объявляет — FPhysicsControlModifierData BodyData;
304     Объявляет — const FKAggregateGeom& AggGeom = SkeletalBodySetup->AggGeom;
305     Перебор — for (const FKBoxElem& BoxElem : AggGeom.BoxElems)
307       Объявляет — FTransform TM(BoxElem.Rotation, BoxElem.Center);
308       Объявляет — FRigPhysicsCollisionBox Box(TM, FVector(BoxElem.X, BoxElem.Y, BoxElem.Z));
309       Вызывает SetCommonProperties(Box, BoxElem)
310       Вызывает Collision.Boxes.Add(Box)
312     Перебор — for (const FKSphereElem& SphereElem : AggGeom.SphereElems)
314       Объявляет — FTransform TM(SphereElem.Center);
315       Объявляет — FRigPhysicsCollisionSphere Sphere(TM, SphereElem.Radius);
316       Вызывает SetCommonProperties(Sphere, SphereElem)
317       Вызывает Collision.Spheres.Add(Sphere)
319     Перебор — for (const FKSphylElem& SphylElem : AggGeom.SphylElems)
321       Объявляет — FTransform TM(SphylElem.Rotation, SphylElem.Center);
322       Объявляет — FRigPhysicsCollisionCapsule Capsule(TM, SphylElem.Radius, SphylElem.Length);
323       Вызывает SetCommonProperties(Capsule, SphylElem)
324       Вызывает Collision.Capsules.Add(Capsule)
326     Перебор — for (const FKConvexElem& ConvexElem : AggGeom.ConvexElems)
328       Объявляет — FRigPhysicsCollisionConvex Convex(ConvexElem.GetTransform(), ConvexElem.VertexData);
329       Вызывает SetCommonProperties(Convex, ConvexElem)
330       Вызывает Collision.Convexes.Add(Convex)
333     Объявляет — const UPhysicalMaterial* Material = SkeletalBodySetup->GetPhysMaterial();
334     Записывает в Material значение Material ? Material : GetDefault<UPhysicalMaterial>()
335     Если (Material)
337       Записывает в Collision.Material.Friction значение FMath::Max(Material->Friction, Material->StaticFriction)
338       Записывает в Collision.Material.Restitution значение Material->Restitution
339       Записывает в Collision.Material.FrictionCombineMode значение (ERigPhysicsCombineMode) Material->FrictionCombineMode.GetValue()
341       Записывает в Collision.Material.RestitutionCombineMode значение (ERigPhysicsCombineMode) Material->RestitutionCombineMode.GetValue()
346     Записывает в Dynamics.MassOverride значение SkeletalBodySetup->CalculateMass()
347     Записывает в Dynamics.LinearDamping значение SkeletalBodySetup->DefaultInstance.LinearDamping
348     Записывает в Dynamics.AngularDamping значение SkeletalBodySetup->DefaultInstance.AngularDamping
349     Записывает в Dynamics.CentreOfMassNudge значение SkeletalBodySetup->DefaultInstance.COMNudge
352     Записывает в BodyData.MovementType значение SkeletalBodySetup->PhysicsType == EPhysicsType::PhysType_Simulated ? EPhysicsMovementType::Simulated : EPhysicsMovementType::Kinematic
355     Записывает в BodyData.CollisionType значение SkeletalBodySetup->CollisionReponse == EBodyCollisionResponse::BodyCollision_Enabled ? ECollisionEnabled::PhysicsOnly : ECollisionEnabled::NoCollision
358     Записывает в BodyData.bEnableCCD значение SkeletalBodySetup->DefaultInstance.bUseCCD
360     Если (bNeedBodyAsHelper)
362       Записывает в BodyData.MovementType значение EPhysicsMovementType::Kinematic
363       Записывает в BodyData.CollisionType значение ECollisionEnabled::NoCollision
367     Если (!PhysicsBodyComponentKey.IsValid())
369       Записывает в PhysicsBodyComponentKey значение Controller->AddComponent( FRigPhysicsBodyComponent::StaticStruct(), TEXT("PhysicsBody"), OwnerElementKey)
374     Если (FRigPhysicsBodyComponent* Component = Cast<FRigPhysicsBodyComponent>( ExecuteContext.Hierarchy->FindComponent(PhysicsBodyComponentKey)))
377       Записывает в Component->BodySolverSettings.PhysicsSolverComponentKey значение PhysicsSolverComponentKey
378       Записывает в Component->BodySolverSettings.bUseAutomaticSolver значение bUseAutomaticSolver
379       Записывает в Component->Dynamics значение Dynamics
380       Записывает в Component->BodyData значение BodyData
381       Записывает в Component->Collision значение Collision
383       Вызывает BoneToBodyComponentKeyMap.Add(BoneName, PhysicsBodyComponentKey)
384       Если (!bNeedBodyAsHelper)
386         Вызывает PhysicsBodyComponentKeys.Add(PhysicsBodyComponentKey)
390   Иначе
392     Вызывает BoneToBodyComponentKeyMap.Add(BoneName, PhysicsBodyComponentKey)
396   Если (bAddSimSpaceControl && !bNeedBodyAsHelper)
398     Объявляет — FRigComponentKey SimSpaceControlComponentKey = Controller->AddComponent( FRigPhysicsControlComponent::StaticStruct(), TEXT("SimSpaceControl"), PhysicsBodyComponentKey.ElementKey);
401     Если (FRigPhysicsControlComponent* Component = Cast<FRigPhysicsControlComponent>( ExecuteContext.Hierarchy->FindComponent(SimSpaceControlComponentKey)))
404       Записывает в Component->bUseParentBodyAsDefault значение false
405       Записывает в Component->ChildBodyComponentKey значение PhysicsBodyComponentKey
406       Записывает в Component->ControlData значение SimSpaceControlData
408       Вызывает SimSpaceControlComponentKeys.Add(SimSpaceControlComponentKey)
413   Если (bAddParentSpaceControl && !bNeedBodyAsHelper)
419     Объявляет — FRigComponentKey ParentSpaceControlComponentKey = Controller->AddComponent( FRigPhysicsControlComponent::StaticStruct(), TEXT("ParentSpaceControl"), PhysicsBodyComponentKey.ElementKey);
422     Если (FRigPhysicsControlComponent* Component = Cast<FRigPhysicsControlComponent>( ExecuteContext.Hierarchy->FindComponent(ParentSpaceControlComponentKey)))
425       Записывает в Component->bUseParentBodyAsDefault значение true
426       Записывает в Component->ChildBodyComponentKey значение PhysicsBodyComponentKey
427       Записывает в Component->ControlData значение ParentSpaceControlData
429       Вызывает ParentSpaceControlComponentKeys.Add(ParentSpaceControlComponentKey)
440 Объявляет — const TMap<FRigidBodyIndexPair, bool>& CollisionDisableTable = PhysicsAsset->CollisionDisableTable;
441 Перебор — for (const TPair<FRigidBodyIndexPair, bool>& PairPair : CollisionDisableTable)
443   Если (!PairPair.Value)
445     Объявляет — const FRigidBodyIndexPair& Pair = PairPair.Key;
446     Объявляет — int32 I1 = Pair.Indices[0];
447     Объявляет — int32 I2 = Pair.Indices[1];
448     Если (I1 >= 0 && I1 < PhysicsAsset->SkeletalBodySetups.Num() && I2 >= 0 && I2 < PhysicsAsset->SkeletalBodySetups.Num())
451       Если (PhysicsAsset->SkeletalBodySetups[I1] && PhysicsAsset->SkeletalBodySetups[I2])
453         Объявляет — const FName BoneName1 = PhysicsAsset->SkeletalBodySetups[I1]->BoneName;
454         Объявляет — const FName BoneName2 = PhysicsAsset->SkeletalBodySetups[I2]->BoneName;
455         Объявляет — bool bInclude1 = (BoneToBodyComponentKeyMap.Find(BoneName1) != nullptr);
456         Объявляет — bool bInclude2 = (BoneToBodyComponentKeyMap.Find(BoneName2) != nullptr);
458         Если (bInclude1 || bInclude2)
469           Объявляет — FRigComponentKey BodyComponentKey1 = FindPhysicsBodyComponentWithSolver( ExecuteContext.Hierarchy, FRigElementKey(BoneName1, ERigElementType::Bone), PhysicsSolverComponentKey);
473           Если (BodyComponentKey1.IsValid())
475             Объявляет — FRigComponentKey BodyComponentKey2 = FindPhysicsBodyComponentWithSolver( ExecuteContext.Hierarchy, FRigElementKey(BoneName2, ERigElementType::Bone), PhysicsSolverComponentKey);
479             Если (BodyComponentKey2.IsValid())
481               Объявляет — FRigPhysicsBodyComponent* Component1 = Cast<FRigPhysicsBodyComponent>( ExecuteContext.Hierarchy->FindComponent(BodyComponentKey1));
483               Объявляет — FRigPhysicsBodyComponent* Component2 = Cast<FRigPhysicsBodyComponent>( ExecuteContext.Hierarchy->FindComponent(BodyComponentKey2));
487               Если (bInclude1 && Component1)
489                 Вызывает Component1->NoCollisionBodies.AddUnique(BodyComponentKey2)
491               Иначе
491                 Если (Component2)
493                   Вызывает Component2->NoCollisionBodies.AddUnique(BodyComponentKey1)
504 Если (bEnableJoints)
506   Перебор — for (const TObjectPtr<UPhysicsConstraintTemplate>& ConstraintTemplate : PhysicsAsset->ConstraintSetup)
508     Если (!ConstraintTemplate)
510       Переходит к следующей итерации — continue;
515     Объявляет — FConstraintInstance& ConstraintInstance = ConstraintTemplate->DefaultInstance;
516     Объявляет — const FName ChildBoneName = ConstraintInstance.ConstraintBone1;
517     Объявляет — const FName ParentBoneName = ConstraintInstance.ConstraintBone2;
519     Объявляет — const FRigComponentKey* ChildBodyComponentKey = BoneToBodyComponentKeyMap.Find(ChildBoneName);
520     Объявляет — const FRigComponentKey* ParentBodyComponentKey = BoneToBodyComponentKeyMap.Find(ParentBoneName);
522     Если (!ChildBodyComponentKey || !ParentBodyComponentKey)
524       Если (BonesToUse.IsEmpty())
529         Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_WARNING( TEXT("InstantiateFromPhysicsAsset - unable to make physics joint between %s and %s"), *ChildBoneName.ToString(), *ParentBoneName.ToString())
533       Переходит к следующей итерации — continue;
536     Объявляет — const FConstraintProfileProperties& ConstraintProfileProperties = ConstraintTemplate->GetConstraintProfilePropertiesOrDefault(ConstraintProfileName);
539     Объявляет — FRigPhysicsJointData JointData;
540     Вызывает SetUpJointData(JointData, ConstraintInstance, ConstraintProfileProperties)
541     Объявляет — FRigPhysicsDriveData DriveData;
542     Если (bEnableDrives)
544       Записывает в DriveData.LinearDriveConstraint значение ConstraintProfileProperties.LinearDrive
545       Записывает в DriveData.AngularDriveConstraint значение ConstraintProfileProperties.AngularDrive
547       Записывает в DriveData.bUseSkeletalAnimation значение false
551     Объявляет — FRigComponentKey PhysicsJointComponentKey = Controller->AddComponent( FRigPhysicsJointComponent::StaticStruct(), TEXT("PhysicsJoint"), ChildBodyComponentKey->ElementKey);
553     Если (PhysicsJointComponentKey.IsValid())
555       Если (FRigPhysicsJointComponent* Component = Cast<FRigPhysicsJointComponent>( ExecuteContext.Hierarchy->FindComponent(PhysicsJointComponentKey)))
558         Записывает в Component->JointData значение JointData
559         Записывает в Component->DriveData значение DriveData
560         Записывает в Component->ParentBodyComponentKey значение *ParentBodyComponentKey
561         Записывает в Component->ChildBodyComponentKey значение *ChildBodyComponentKey
562         Обновляет Component->DirtyFlags операцией |= с ERigPhysicsJointComponentDirtyFlags::All
564         Вызывает PhysicsJointComponentKeys.Add(PhysicsJointComponentKey)
```

<a id="sym-229502"></a>

## FRigUnit_HierarchyImportCollisionFromPhysicsAsset_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsExecution.cpp, строка 572 · function

```
FRigUnit_HierarchyImportCollisionFromPhysicsAsset_Execute()
```

AST · строки 572–702

```
574 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
575 Если (!ExecuteContext.Hierarchy)
577   Завершает вызов без значения
579 Если (ExecuteContext.GetEventName() != FRigUnit_PrepareForExecution::EventName)
581   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_ERROR(TEXT("InstantiateFromPhysicsAsset can only be used during Setup"))
582   Завершает вызов без значения
587 Вызывает BoneKeys.Reset()
588 Вызывает PhysicsBodyComponentKeys.Reset()
590 Если (!PhysicsAsset)
592   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_ERROR(TEXT("InstantiateFromPhysicsAsset needs a valid physics asset"))
593   Завершает вызов без значения
596 Объявляет — URigHierarchyController* Controller = ExecuteContext.Hierarchy->GetController();
597 Если (!Controller)
599   Завершает вызов без значения
602 Объявляет — FRigHierarchyControllerInstructionBracket InstructionBracket(Controller, ExecuteContext.GetInstructionIndex());
604 Перебор — for (TObjectPtr<USkeletalBodySetup> SkeletalBodySetup : PhysicsAsset->SkeletalBodySetups)
606   Если (!SkeletalBodySetup)
608     Переходит к следующей итерации — continue;
612   Объявляет — FName PhysicsBoneName = SkeletalBodySetup->BoneName;
614   Если (!BonesToUse.IsEmpty() && BonesToUse.Find(PhysicsBoneName) == INDEX_NONE)
616     Переходит к следующей итерации — continue;
619   Объявляет — FName BoneName(NameSpace.ToString() + PhysicsBoneName.ToString());
620   Объявляет — FRigElementKey BoneKey = Controller->AddBone(BoneName, Owner, FTransform(), true, ERigBoneType::Imported);
622   Если (BoneKey.IsValid())
625     Объявляет — FRigPhysicsCollision Collision;
626     Объявляет — const FKAggregateGeom& AggGeom = SkeletalBodySetup->AggGeom;
627     Перебор — for (const FKBoxElem& BoxElem : AggGeom.BoxElems)
629       Объявляет — FTransform TM(BoxElem.Rotation, BoxElem.Center);
630       Объявляет — FRigPhysicsCollisionBox Box(TM, FVector(BoxElem.X, BoxElem.Y, BoxElem.Z));
631       Вызывает SetCommonProperties(Box, BoxElem)
632       Вызывает Collision.Boxes.Add(Box)
634     Перебор — for (const FKSphereElem& SphereElem : AggGeom.SphereElems)
636       Объявляет — FTransform TM(SphereElem.Center);
637       Объявляет — FRigPhysicsCollisionSphere Sphere(TM, SphereElem.Radius);
638       Вызывает SetCommonProperties(Sphere, SphereElem)
639       Вызывает Collision.Spheres.Add(Sphere)
641     Перебор — for (const FKSphylElem& SphylElem : AggGeom.SphylElems)
643       Объявляет — FTransform TM(SphylElem.Rotation, SphylElem.Center);
644       Объявляет — FRigPhysicsCollisionCapsule Capsule(TM, SphylElem.Radius, SphylElem.Length);
645       Вызывает SetCommonProperties(Capsule, SphylElem)
646       Вызывает Collision.Capsules.Add(Capsule)
648     Перебор — for (const FKConvexElem& ConvexElem : AggGeom.ConvexElems)
650       Объявляет — FRigPhysicsCollisionConvex Convex(ConvexElem.GetTransform(), ConvexElem.VertexData);
651       Вызывает SetCommonProperties(Convex, ConvexElem)
652       Вызывает Collision.Convexes.Add(Convex)
655     Объявляет — const UPhysicalMaterial* Material = SkeletalBodySetup->GetPhysMaterial();
656     Записывает в Material значение Material ? Material : GetDefault<UPhysicalMaterial>()
657     Если (Material)
659       Записывает в Collision.Material.Friction значение FMath::Max(Material->Friction, Material->StaticFriction)
660       Записывает в Collision.Material.Restitution значение Material->Restitution
661       Записывает в Collision.Material.FrictionCombineMode значение (ERigPhysicsCombineMode) Material->FrictionCombineMode.GetValue()
663       Записывает в Collision.Material.RestitutionCombineMode значение (ERigPhysicsCombineMode) Material->RestitutionCombineMode.GetValue()
668     Объявляет — FRigPhysicsDynamics Dynamics;
669     Записывает в Dynamics.MassOverride значение SkeletalBodySetup->CalculateMass()
670     Записывает в Dynamics.LinearDamping значение SkeletalBodySetup->DefaultInstance.LinearDamping
671     Записывает в Dynamics.AngularDamping значение SkeletalBodySetup->DefaultInstance.AngularDamping
674     Объявляет — FPhysicsControlModifierData BodyData;
675     Записывает в BodyData.MovementType значение EPhysicsMovementType::Kinematic
676     Записывает в BodyData.CollisionType значение SkeletalBodySetup->CollisionReponse == EBodyCollisionResponse::BodyCollision_Enabled ? ECollisionEnabled::PhysicsOnly : ECollisionEnabled::NoCollision
679     Записывает в BodyData.bEnableCCD значение SkeletalBodySetup->DefaultInstance.bUseCCD
682     Объявляет — FRigComponentKey PhysicsBodyComponentKey = Controller->AddComponent( FRigPhysicsBodyComponent::StaticStruct(), TEXT("PhysicsBody"), BoneKey);
684     Если (FRigPhysicsBodyComponent* Component = Cast<FRigPhysicsBodyComponent>( ExecuteContext.Hierarchy->FindComponent(PhysicsBodyComponentKey)))
687       Записывает в Component->BodySolverSettings.PhysicsSolverComponentKey значение PhysicsSolverComponentKey
688       Записывает в Component->BodySolverSettings.bUseAutomaticSolver значение bUseAutomaticSolver
689       Записывает в Component->Dynamics значение Dynamics
690       Записывает в Component->BodyData значение BodyData
691       Записывает в Component->Collision значение Collision
693       Вызывает PhysicsBodyComponentKeys.Add(PhysicsBodyComponentKey)
694       Вызывает BoneKeys.Add(BoneKey)
696     Иначе
698       Вызывает Controller->RemoveElement(BoneKey)
```

<a id="sym-229503"></a>

## GetPhysicsBody

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsHelpers.h, строка 13 · function

```
FRigPhysicsBodyComponent * GetPhysicsBody(URigHierarchy & Hierarchy,const FRigComponentKey & Key)
```

AST · строки 13–16

```
15 Возвращает Cast<FRigPhysicsBodyComponent>(Hierarchy.FindComponent(Key))
```

<a id="sym-229504"></a>

## GetPhysicsBody

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsHelpers.h, строка 19 · function

```
const FRigPhysicsBodyComponent * GetPhysicsBody(const URigHierarchy & Hierarchy,const FRigComponentKey & Key)
```

AST · строки 19–22

```
21 Возвращает Cast<FRigPhysicsBodyComponent>(Hierarchy.FindComponent(Key))
```

<a id="sym-229505"></a>

## GetPhysicsBody

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsHelpers.h, строка 26 · function

```
const FRigPhysicsBodyComponent * GetPhysicsBody(const URigHierarchy & Hierarchy,FCachedRigComponent & CachedComponent)
```

AST · строки 26–30

```
29 Возвращает Cast<FRigPhysicsBodyComponent>(CachedComponent.GetComponent(&Hierarchy))
```

<a id="sym-229506"></a>

## GetPhysicsBody

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsHelpers.h, строка 36 · function

```
FRigPhysicsBodyComponent * GetPhysicsBody(URigHierarchy & Hierarchy,FCachedRigComponent & CachedComponent)
```

AST · строки 36–40

```
38 Возвращает const_cast<FRigPhysicsBodyComponent*>( Cast<FRigPhysicsBodyComponent>(CachedComponent.GetComponent(&Hierarchy)))
```

<a id="sym-229507"></a>

## GetPhysicsJoint

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsHelpers.h, строка 43 · function

```
FRigPhysicsJointComponent * GetPhysicsJoint(URigHierarchy & Hierarchy,const FRigComponentKey & Key)
```

AST · строки 43–46

```
45 Возвращает Cast<FRigPhysicsJointComponent>(Hierarchy.FindComponent(Key))
```

<a id="sym-229508"></a>

## GetPhysicsJoint

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsHelpers.h, строка 49 · function

```
const FRigPhysicsJointComponent * GetPhysicsJoint(const URigHierarchy & Hierarchy,const FRigComponentKey & Key)
```

AST · строки 49–52

```
51 Возвращает Cast<FRigPhysicsJointComponent>(Hierarchy.FindComponent(Key))
```

<a id="sym-229509"></a>

## GetPhysicsJoint

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsHelpers.h, строка 56 · function

```
const FRigPhysicsJointComponent * GetPhysicsJoint(const URigHierarchy & Hierarchy,FCachedRigComponent & CachedComponent)
```

AST · строки 56–60

```
59 Возвращает Cast<FRigPhysicsJointComponent>(CachedComponent.GetComponent(&Hierarchy))
```

<a id="sym-229510"></a>

## GetPhysicsJoint

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsHelpers.h, строка 64 · function

```
FRigPhysicsJointComponent * GetPhysicsJoint(URigHierarchy & Hierarchy,FCachedRigComponent & CachedComponent)
```

AST · строки 64–68

```
66 Возвращает const_cast<FRigPhysicsJointComponent*>( Cast<FRigPhysicsJointComponent>(CachedComponent.GetComponent(&Hierarchy)))
```

<a id="sym-229511"></a>

## GetPhysicsControl

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsHelpers.h, строка 71 · function

```
FRigPhysicsControlComponent * GetPhysicsControl(URigHierarchy & Hierarchy,const FRigComponentKey & Key)
```

AST · строки 71–74

```
73 Возвращает Cast<FRigPhysicsControlComponent>(Hierarchy.FindComponent(Key))
```

<a id="sym-229512"></a>

## GetPhysicsControl

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsHelpers.h, строка 77 · function

```
const FRigPhysicsControlComponent * GetPhysicsControl(const URigHierarchy & Hierarchy,const FRigComponentKey & Key)
```

AST · строки 77–80

```
79 Возвращает Cast<FRigPhysicsControlComponent>(Hierarchy.FindComponent(Key))
```

<a id="sym-229513"></a>

## GetPhysicsControl

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsHelpers.h, строка 84 · function

```
const FRigPhysicsControlComponent * GetPhysicsControl(const URigHierarchy & Hierarchy,FCachedRigComponent & CachedComponent)
```

AST · строки 84–88

```
87 Возвращает Cast<FRigPhysicsControlComponent>(CachedComponent.GetComponent(&Hierarchy))
```

<a id="sym-229514"></a>

## GetPhysicsControl

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsHelpers.h, строка 92 · function

```
FRigPhysicsControlComponent * GetPhysicsControl(URigHierarchy & Hierarchy,FCachedRigComponent & CachedComponent)
```

AST · строки 92–96

```
94 Возвращает const_cast<FRigPhysicsControlComponent*>( Cast<FRigPhysicsControlComponent>(CachedComponent.GetComponent(&Hierarchy)))
```

<a id="sym-229515"></a>

## GetElementIndex

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsHelpers.h, строка 101 · function

```
int32 GetElementIndex(const URigHierarchy & Hierarchy,FCachedRigComponent & CachedRigComponent)
```

AST · строки 101–108

```
103 Вызывает CachedRigComponent.UpdateCache(&Hierarchy)
104 Объявляет — const FRigBaseElement* Element = CachedRigComponent.GetElement();
106 Вызывает check(Element)
107 Возвращает Element->GetIndex()
```

<a id="sym-229516"></a>

## GetGlobalTransform

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsHelpers.h, строка 113 · function

```
FTransform GetGlobalTransform(const URigHierarchy & Hierarchy,FCachedRigComponent & CachedRigComponent)
```

AST · строки 113–117

```
115 Объявляет — const int32 Index = GetElementIndex(Hierarchy, CachedRigComponent);
116 Возвращает Hierarchy.GetGlobalTransform(Index)
```

<a id="sym-229517"></a>

## FRigPhysicsJointComponent::Save

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsJointComponent.cpp, строка 17 · function

```
void FRigPhysicsJointComponent::Save(FArchive & Ar)
```

AST · строки 17–26

```
19 Вызывает Ar.UsingCustomVersion(FPhysicsControlObjectVersion::GUID)
21 Вызывает FRigBaseComponent::Save(Ar)
22 Операция — Ar << ParentBodyComponentKey
23 Операция — Ar << ChildBodyComponentKey
24 Операция — Ar << JointData
25 Операция — Ar << DriveData
```

<a id="sym-229518"></a>

## FRigPhysicsJointComponent::Load

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsJointComponent.cpp, строка 29 · function

```
void FRigPhysicsJointComponent::Load(FArchive & Ar)
```

AST · строки 29–37

```
31 Вызывает FRigBaseComponent::Load(Ar)
32 Операция — Ar << ParentBodyComponentKey
33 Операция — Ar << ChildBodyComponentKey
34 Операция — Ar << JointData
35 Операция — Ar << DriveData
36 Записывает в DirtyFlags значение ERigPhysicsJointComponentDirtyFlags::All
```

<a id="sym-229519"></a>

## FRigPhysicsJointComponent::CanBeAddedTo

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsJointComponent.cpp, строка 40 · function

```
bool FRigPhysicsJointComponent::CanBeAddedTo(const FRigElementKey & InElementKey,const URigHierarchy * InHierarchy,FString * OutFailureReason) const
```

AST · строки 40–52

```
43 Если (InElementKey.Type != ERigElementType::Bone)
45   Если (OutFailureReason)
47     Записывает в *OutFailureReason значение TEXT("Physics joint components can only be added to bones.")
49   Возвращает false
51 Возвращает true
```

<a id="sym-229520"></a>

## FRigPhysicsJointComponent::OnRigHierarchyKeyChanged

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsJointComponent.cpp, строка 56 · function

```
void FRigPhysicsJointComponent::OnRigHierarchyKeyChanged(const FRigHierarchyKey & InOldKey,const FRigHierarchyKey & InNewKey)
```

AST · строки 56–72

```
58 Вызывает FRigBaseComponent::OnRigHierarchyKeyChanged(InOldKey, InNewKey)
60 Если (InOldKey.IsComponent() && InNewKey.IsComponent())
62   Если (ParentBodyComponentKey == InOldKey.GetComponent())
64     Записывает в ParentBodyComponentKey значение InNewKey.GetComponent()
66   Если (ChildBodyComponentKey == InOldKey.GetComponent())
68     Записывает в ChildBodyComponentKey значение InNewKey.GetComponent()
71 Записывает в DirtyFlags значение ERigPhysicsJointComponentDirtyFlags::All
```

<a id="sym-229521"></a>

## GetJoint

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsJointExecution.cpp, строка 18 · function

```
FRigPhysicsJointComponent * GetJoint(URigHierarchy * Hierarchy,const FRigComponentKey & Key)
```

AST · строки 18–21

```
20 Возвращает Cast<FRigPhysicsJointComponent>(Hierarchy->FindComponent(Key))
```

<a id="sym-229522"></a>

## FRigUnit_AddPhysicsJoint_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsJointExecution.cpp, строка 24 · function

```
FRigUnit_AddPhysicsJoint_Execute()
```

AST · строки 24–55

```
26 Если (!ExecuteContext.Hierarchy)
28   Завершает вызов без значения
30 Если (ExecuteContext.GetEventName() != FRigUnit_PrepareForExecution::EventName)
32   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_ERROR(TEXT("AddPhysicsJoint can only be used during Setup"))
33   Завершает вызов без значения
36 Если (URigHierarchyController* Controller = ExecuteContext.Hierarchy->GetController())
38   Объявляет — FRigHierarchyControllerInstructionBracket InstructionBracket( Controller, ExecuteContext.GetInstructionIndex());
40   Записывает в PhysicsJointComponentKey значение Controller->AddComponent( FRigPhysicsJointComponent::StaticStruct(), FRigPhysicsJointComponent::GetDefaultName(), Owner)
42   Если (PhysicsJointComponentKey.IsValid())
44     Если (FRigPhysicsJointComponent* Component = Cast<FRigPhysicsJointComponent>( ExecuteContext.Hierarchy->FindComponent(PhysicsJointComponentKey)))
47       Записывает в Component->ParentBodyComponentKey значение ParentBodyComponentKey
48       Записывает в Component->ChildBodyComponentKey значение ChildBodyComponentKey
49       Записывает в Component->JointData значение JointData
50       Записывает в Component->DriveData значение DriveData
51       Записывает в Component->DirtyFlags значение ERigPhysicsJointComponentDirtyFlags::All
```

<a id="sym-229523"></a>

## FRigUnit_GetPhysicsJointExists_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsJointExecution.cpp, строка 58 · function

```
FRigUnit_GetPhysicsJointExists_Execute()
```

AST · строки 58–66

```
60 Если (!ExecuteContext.Hierarchy)
62   Завершает вызов без значения
64 Записывает в bExists значение Cast<FRigPhysicsJointComponent>( ExecuteContext.Hierarchy->FindComponent(PhysicsJointComponentKey)) != nullptr
```

<a id="sym-229524"></a>

## FRigUnit_HierarchySetJointData_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsJointExecution.cpp, строка 69 · function

```
FRigUnit_HierarchySetJointData_Execute()
```

AST · строки 69–81

```
71 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
72 Если (!ExecuteContext.Hierarchy)
74   Завершает вызов без значения
76 Если (FRigPhysicsJointComponent* Component = GetJoint(ExecuteContext.Hierarchy, PhysicsJointComponentKey))
78   Записывает в Component->JointData значение JointData
79   Обновляет Component->DirtyFlags операцией |= с ERigPhysicsJointComponentDirtyFlags::Joint
```

<a id="sym-229525"></a>

## FRigUnit_HierarchyGetJointData_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsJointExecution.cpp, строка 84 · function

```
FRigUnit_HierarchyGetJointData_Execute()
```

AST · строки 84–95

```
86 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
87 Если (!ExecuteContext.Hierarchy)
89   Завершает вызов без значения
91 Если (FRigPhysicsJointComponent* Component = GetJoint(ExecuteContext.Hierarchy, PhysicsJointComponentKey))
93   Записывает в JointData значение Component->JointData
```

<a id="sym-229526"></a>

## FRigUnit_HierarchySetJointLinearLimit_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsJointExecution.cpp, строка 98 · function

```
FRigUnit_HierarchySetJointLinearLimit_Execute()
```

AST · строки 98–110

```
100 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
101 Если (!ExecuteContext.Hierarchy)
103   Завершает вызов без значения
105 Если (FRigPhysicsJointComponent* Component = GetJoint(ExecuteContext.Hierarchy, PhysicsJointComponentKey))
107   Записывает в Component->JointData.LinearConstraint значение LinearLimit.LinearConstraint
108   Обновляет Component->DirtyFlags операцией |= с ERigPhysicsJointComponentDirtyFlags::Joint
```

<a id="sym-229527"></a>

## FRigUnit_HierarchySetJointConeLimit_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsJointExecution.cpp, строка 113 · function

```
FRigUnit_HierarchySetJointConeLimit_Execute()
```

AST · строки 113–125

```
115 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
116 Если (!ExecuteContext.Hierarchy)
118   Завершает вызов без значения
120 Если (FRigPhysicsJointComponent* Component = GetJoint(ExecuteContext.Hierarchy, PhysicsJointComponentKey))
122   Записывает в Component->JointData.ConeConstraint значение ConeLimit.ConeConstraint
123   Обновляет Component->DirtyFlags операцией |= с ERigPhysicsJointComponentDirtyFlags::Joint
```

<a id="sym-229528"></a>

## FRigUnit_HierarchySetJointTwistLimit_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsJointExecution.cpp, строка 128 · function

```
FRigUnit_HierarchySetJointTwistLimit_Execute()
```

AST · строки 128–140

```
130 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
131 Если (!ExecuteContext.Hierarchy)
133   Завершает вызов без значения
135 Если (FRigPhysicsJointComponent* Component = GetJoint(ExecuteContext.Hierarchy, PhysicsJointComponentKey))
137   Записывает в Component->JointData.TwistConstraint значение TwistLimit.TwistConstraint
138   Обновляет Component->DirtyFlags операцией |= с ERigPhysicsJointComponentDirtyFlags::Joint
```

<a id="sym-229529"></a>

## FRigUnit_HierarchySetJointEnabled_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsJointExecution.cpp, строка 143 · function

```
FRigUnit_HierarchySetJointEnabled_Execute()
```

AST · строки 143–155

```
145 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
146 Если (!ExecuteContext.Hierarchy)
148   Завершает вызов без значения
150 Если (FRigPhysicsJointComponent* Component = GetJoint(ExecuteContext.Hierarchy, PhysicsJointComponentKey))
152   Записывает в Component->JointData.bEnabled значение bEnabled
153   Обновляет Component->DirtyFlags операцией |= с ERigPhysicsJointComponentDirtyFlags::Joint
```

<a id="sym-229530"></a>

## FRigUnit_HierarchySetJointDriveData_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsJointExecution.cpp, строка 158 · function

```
FRigUnit_HierarchySetJointDriveData_Execute()
```

AST · строки 158–170

```
160 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
161 Если (!ExecuteContext.Hierarchy)
163   Завершает вызов без значения
165 Если (FRigPhysicsJointComponent* Component = GetJoint(ExecuteContext.Hierarchy, PhysicsJointComponentKey))
167   Записывает в Component->DriveData значение DriveData
168   Обновляет Component->DirtyFlags операцией |= с ERigPhysicsJointComponentDirtyFlags::Drive
```

<a id="sym-229531"></a>

## FRigUnit_HierarchyGetJointDriveData_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsJointExecution.cpp, строка 173 · function

```
FRigUnit_HierarchyGetJointDriveData_Execute()
```

AST · строки 173–184

```
175 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
176 Если (!ExecuteContext.Hierarchy)
178   Завершает вызов без значения
180 Если (FRigPhysicsJointComponent* Component = GetJoint(ExecuteContext.Hierarchy, PhysicsJointComponentKey))
182   Записывает в DriveData значение Component->DriveData
```

<a id="sym-229532"></a>

## FRigUnit_HierarchySetJointDriveUseSkeletalAnimation_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsJointExecution.cpp, строка 187 · function

```
FRigUnit_HierarchySetJointDriveUseSkeletalAnimation_Execute()
```

AST · строки 187–199

```
189 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
190 Если (!ExecuteContext.Hierarchy)
192   Завершает вызов без значения
194 Если (FRigPhysicsJointComponent* Component = GetJoint(ExecuteContext.Hierarchy, PhysicsJointComponentKey))
196   Записывает в Component->DriveData.bUseSkeletalAnimation значение bUseSkeletalAnimation
197   Обновляет Component->DirtyFlags операцией |= с ERigPhysicsJointComponentDirtyFlags::Drive
```

<a id="sym-229533"></a>

## FRigUnit_MakeArticulationJointData_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsJointExecution.cpp, строка 202 · function

```
FRigUnit_MakeArticulationJointData_Execute()
```

AST · строки 202–296

```
204 Объявляет — FVector SoftStiffness;
205 Объявляет — FVector SoftDamping;
207 Вызывает UE::PhysicsControl::ConvertStrengthToSpringParams( SoftStiffness, SoftDamping, SoftStrength, SoftDampingRatio, FVector(0))
212 Обновляет SoftStiffness операцией /= с Chaos::ConstraintSettings::SoftAngularStiffnessScale()
213 Обновляет SoftDamping операцией /= с Chaos::ConstraintSettings::SoftAngularDampingScale()
216 Если (AngularLimit.X < 0)
218   Записывает в JointData.TwistConstraint.TwistMotion значение EAngularConstraintMotion::ACM_Free
220 Иначе
220   Если (AngularLimit.X == 0)
222     Записывает в JointData.TwistConstraint.TwistMotion значение EAngularConstraintMotion::ACM_Locked
224   Иначе
226     Записывает в JointData.TwistConstraint.TwistMotion значение EAngularConstraintMotion::ACM_Limited
227     Записывает в JointData.TwistConstraint.TwistLimitDegrees значение AngularLimit.X
229     Записывает в JointData.TwistConstraint.Stiffness значение SoftStiffness.X
230     Записывает в JointData.TwistConstraint.Damping значение SoftDamping.X
232     Если (SoftStrength.X >= 0)
234       Записывает в JointData.TwistConstraint.bSoftConstraint значение true
236     Иначе
238       Записывает в JointData.TwistConstraint.bSoftConstraint значение false
243 Если (AngularLimit.Y < 0)
245   Записывает в JointData.ConeConstraint.Swing1Motion значение EAngularConstraintMotion::ACM_Free
247 Иначе
247   Если (AngularLimit.Y == 0)
249     Записывает в JointData.ConeConstraint.Swing1Motion значение EAngularConstraintMotion::ACM_Locked
251   Иначе
253     Записывает в JointData.ConeConstraint.Swing1Motion значение EAngularConstraintMotion::ACM_Limited
254     Записывает в JointData.ConeConstraint.Swing1LimitDegrees значение AngularLimit.Y
256     Записывает в JointData.ConeConstraint.Stiffness значение SoftStiffness.Y
257     Записывает в JointData.ConeConstraint.Damping значение SoftDamping.Y
259     Если (SoftStrength.Y >= 0)
261       Записывает в JointData.ConeConstraint.bSoftConstraint значение true
263     Иначе
265       Записывает в JointData.ConeConstraint.bSoftConstraint значение false
270 Если (AngularLimit.Z < 0)
272   Записывает в JointData.ConeConstraint.Swing2Motion значение EAngularConstraintMotion::ACM_Free
274 Иначе
274   Если (AngularLimit.Z == 0)
276     Записывает в JointData.ConeConstraint.Swing2Motion значение EAngularConstraintMotion::ACM_Locked
278   Иначе
280     Записывает в JointData.ConeConstraint.Swing2Motion значение EAngularConstraintMotion::ACM_Limited
281     Записывает в JointData.ConeConstraint.Swing2LimitDegrees значение AngularLimit.Z
283     Записывает в JointData.ConeConstraint.Stiffness значение SoftStiffness.Z
284     Записывает в JointData.ConeConstraint.Damping значение SoftDamping.Z
286     Если (SoftStrength.Z >= 0)
288       Записывает в JointData.ConeConstraint.bSoftConstraint значение true
290     Иначе
292       Записывает в JointData.ConeConstraint.bSoftConstraint значение false
```

<a id="sym-229534"></a>

## FRigUnit_MakeArticulationDriveData_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsJointExecution.cpp, строка 299 · function

```
FRigUnit_MakeArticulationDriveData_Execute()
```

AST · строки 299–337

```
302 Объявляет — float AngularSpring;
303 Объявляет — float AngularDamping;
305 Вызывает UE::PhysicsControl::ConvertStrengthToSpringParams( AngularSpring, AngularDamping, AngularStrength, AngularDampingRatio, AngularExtraDamping)
310 Обновляет AngularSpring операцией /= с Chaos::ConstraintSettings::AngularDriveStiffnessScale()
311 Обновляет AngularDamping операцией /= с Chaos::ConstraintSettings::AngularDriveDampingScale()
313 Записывает в DriveData.SkeletalAnimationVelocityMultiplier значение SkeletalAnimationVelocityMultiplier
315 Вызывает DriveData.LinearDriveConstraint.SetLinearPositionDrive(false, false, false)
316 Вызывает DriveData.LinearDriveConstraint.SetLinearVelocityDrive(false, false, false)
318 Если (bEnableAngularDrive)
320   Вызывает DriveData.AngularDriveConstraint.SetOrientationDriveTwistAndSwing(true, true)
321   Вызывает DriveData.AngularDriveConstraint.SetOrientationDriveSLERP(true)
322   Вызывает DriveData.AngularDriveConstraint.SetAngularVelocityDriveTwistAndSwing(true, true)
323   Вызывает DriveData.AngularDriveConstraint.SetAngularVelocityDriveSLERP(true)
325   Вызывает DriveData.AngularDriveConstraint.SetDriveParams(AngularSpring, AngularDamping, 0.0f)
326   Вызывает DriveData.AngularDriveConstraint.SetAngularDriveMode(AngularDriveMode)
327   Вызывает DriveData.AngularDriveConstraint.SetAccelerationMode(true)
329 Иначе
331   Вызывает DriveData.AngularDriveConstraint.SetOrientationDriveTwistAndSwing(false, false)
332   Вызывает DriveData.AngularDriveConstraint.SetOrientationDriveSLERP(false)
333   Вызывает DriveData.AngularDriveConstraint.SetAngularVelocityDriveTwistAndSwing(false, false)
334   Вызывает DriveData.AngularDriveConstraint.SetAngularVelocityDriveSLERP(false)
```

<a id="sym-229535"></a>

## FRigUnit_MakeDriveData_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsJointExecution.cpp, строка 339 · function

```
FRigUnit_MakeDriveData_Execute()
```

AST · строки 339–395

```
342 Объявляет — float AngularSpring;
343 Объявляет — float AngularDamping;
345 Объявляет — float LinearSpring;
346 Объявляет — float LinearDamping;
348 Вызывает UE::PhysicsControl::ConvertStrengthToSpringParams( AngularSpring, AngularDamping, AngularStrength, AngularDampingRatio, AngularExtraDamping)
351 Вызывает UE::PhysicsControl::ConvertStrengthToSpringParams( LinearSpring, LinearDamping, LinearStrength, LinearDampingRatio, LinearExtraDamping)
357 Обновляет LinearSpring операцией /= с Chaos::ConstraintSettings::LinearDriveStiffnessScale()
358 Обновляет LinearDamping операцией /= с Chaos::ConstraintSettings::LinearDriveDampingScale()
359 Обновляет AngularSpring операцией /= с Chaos::ConstraintSettings::AngularDriveStiffnessScale()
360 Обновляет AngularDamping операцией /= с Chaos::ConstraintSettings::AngularDriveDampingScale()
362 Записывает в DriveData.SkeletalAnimationVelocityMultiplier значение SkeletalAnimationVelocityMultiplier
364 Если (bEnableLinearDrive)
366   Вызывает DriveData.LinearDriveConstraint.SetLinearPositionDrive(true, true, true)
367   Вызывает DriveData.LinearDriveConstraint.SetLinearVelocityDrive(true, true, true)
368   Вызывает DriveData.LinearDriveConstraint.SetDriveParams(FVector(LinearSpring), FVector(LinearDamping), FVector(0))
369   Вызывает DriveData.LinearDriveConstraint.SetAccelerationMode(true)
371 Иначе
373   Вызывает DriveData.LinearDriveConstraint.SetLinearPositionDrive(false, false, false)
374   Вызывает DriveData.LinearDriveConstraint.SetLinearVelocityDrive(false, false, false)
377 Если (bEnableAngularDrive)
379   Вызывает DriveData.AngularDriveConstraint.SetOrientationDriveTwistAndSwing(true, true)
380   Вызывает DriveData.AngularDriveConstraint.SetOrientationDriveSLERP(true)
381   Вызывает DriveData.AngularDriveConstraint.SetAngularVelocityDriveTwistAndSwing(true, true)
382   Вызывает DriveData.AngularDriveConstraint.SetAngularVelocityDriveSLERP(true)
384   Вызывает DriveData.AngularDriveConstraint.SetDriveParams(AngularSpring, AngularDamping, 0.0f)
385   Вызывает DriveData.AngularDriveConstraint.SetAngularDriveMode(AngularDriveMode)
386   Вызывает DriveData.AngularDriveConstraint.SetAccelerationMode(true)
388 Иначе
390   Вызывает DriveData.AngularDriveConstraint.SetOrientationDriveTwistAndSwing(false, false)
391   Вызывает DriveData.AngularDriveConstraint.SetOrientationDriveSLERP(false)
392   Вызывает DriveData.AngularDriveConstraint.SetAngularVelocityDriveTwistAndSwing(false, false)
393   Вызывает DriveData.AngularDriveConstraint.SetAngularVelocityDriveSLERP(false)
```

<a id="sym-229536"></a>

## TranslateLegacyPhysicsSimulationSpaceSettings

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsLegacyConversion.h, строка 18 · prototype

```
void TranslateLegacyPhysicsSimulationSpaceSettings(FArchive & Ar,FRigPhysicsSimulationSpaceMotion & OutMotion,FRigPhysicsTeleportDetectionSettings & OutTeleport)
```

[Разбор связанной реализации](symbols-0230.md#sym-229486)

Комментарий исходника

```
Decomposes a pre-SimulationSpaceRegrouping FRigPhysicsSimulationSpaceSettings record into the
new SpaceMotion + TeleportDetection layout. Reads bytes from the archive in the same order as
FRigPhysicsSimulationSpaceSettings::operator<<.
```

<a id="sym-229537"></a>

## ConvertLegacyPhysicsSimulationSpaceSettings

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsLegacyConversion.h, строка 26 · prototype

```
void ConvertLegacyPhysicsSimulationSpaceSettings(const FRigPhysicsSimulationSpaceSettings & In,FRigPhysicsSimulationSpaceMotion & OutMotion,FRigPhysicsTeleportDetectionSettings & OutTeleport)
```

[Разбор связанной реализации](symbols-0230.md#sym-229487)

Комментарий исходника

```
In-memory equivalent of TranslateLegacyPhysicsSimulationSpaceSettings (no archive read). Used by
the deprecated rig units' Execute bodies to convert their input pin into the new component
members.
```

<a id="sym-229538"></a>

## BuildLegacyPhysicsSimulationSpaceSettingsView

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsLegacyConversion.h, строка 35 · prototype

```
FRigPhysicsSimulationSpaceSettings BuildLegacyPhysicsSimulationSpaceSettingsView(const FRigPhysicsSimulationSpaceMotion & Motion,const FRigPhysicsTeleportDetectionSettings & Teleport)
```

[Разбор связанной реализации](symbols-0230.md#sym-229488)

Комментарий исходника

```
Inverse of ConvertLegacyPhysicsSimulationSpaceSettings - composes a legacy settings view from
the new component members so the deprecated Get rig unit can present its output pin. Per-term
inertial gains are dropped (the legacy struct doesn't hold them); a gate=false on a teleport
detector translates to threshold=0 (the legacy "disabled" convention).
```

<a id="sym-229539"></a>

## FRigPhysicsObjectVersion::FRigPhysicsObjectVersion

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsObjectVersion.h, строка 31 · function

```
FRigPhysicsObjectVersion::FRigPhysicsObjectVersion()
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-229540"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.cpp, строка 58 · prototype

```
DEFINE_LOG_CATEGORY(LogRigPhysics)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-229541"></a>

## FRigPhysicsSolver::FRigPhysicsSolver

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.cpp, строка 76 · function

```
FRigPhysicsSolver::FRigPhysicsSolver(const FRigComponentKey & InSolverComponentKey)
```

AST · строки 76–81

```
77 Инициализирует — : PhysicsSolverComponentKey(InSolverComponentKey)
79 Записывает в WorldObjects значение MakeShared<TMap<FWorldObjectKey, FWorldObject>>()
80 Записывает в SimulationMutex значение MakeShared<FTransactionallySafeCriticalSection>()
```

<a id="sym-229542"></a>

## FRigPhysicsSolver::ShouldComponentBeInSimulation

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.cpp, строка 84 · function

```
bool FRigPhysicsSolver::ShouldComponentBeInSimulation(const URigHierarchy & Hierarchy,const FRigPhysicsSolverComponent & SolverComponent,const FRigComponentKey & ComponentKey) const
```

AST · строки 84–126

```
89 Объявляет — const FRigPhysicsBodyComponent* PhysicsBodyComponent = Cast<FRigPhysicsBodyComponent>( Hierarchy.FindComponent(ComponentKey));
92 Если (!PhysicsBodyComponent)
94   Возвращает false
97 Вызывает check(PhysicsSolverComponentKey == SolverComponent.GetKey())
98 Если (PhysicsBodyComponent->BodySolverSettings.PhysicsSolverComponentKey == PhysicsSolverComponentKey)
100   Возвращает true
103 Если (!SolverComponent.SolverSettings.bAutomaticallyAddPhysicsBodyComponents)
105   Возвращает false
108 Если (PhysicsBodyComponent->BodySolverSettings.bUseAutomaticSolver)
110   Объявляет — FRigElementKey ElementKey = PhysicsBodyComponent->GetElementKey();
111   Цикл с условием — while (ElementKey.IsValid())
113     Перебор — for (FRigComponentKey CK : Hierarchy.GetComponentKeys(ElementKey))
115       Если (CK == PhysicsSolverComponentKey)
117         Возвращает true
121     Записывает в ElementKey значение Hierarchy.GetFirstParent(ElementKey)
125 Возвращает false
```

<a id="sym-229543"></a>

## FRigPhysicsSolver::FindAncestorBodyInSimulation

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.cpp, строка 130 · function

```
FRigComponentKey FRigPhysicsSolver::FindAncestorBodyInSimulation(const URigHierarchy & Hierarchy,const FRigPhysicsSolverComponent & SolverComponent,const FRigElementKey & InChildElementKey) const
```

AST · строки 130–148

```
135 Объявляет — FRigElementKey AncestorElementKey = Hierarchy.GetFirstParent(InChildElementKey);
136 Цикл с условием — while (AncestorElementKey.IsValid())
138   Перебор — for (const FRigComponentKey& AncestorComponentKey : Hierarchy.GetComponentKeys(AncestorElementKey))
140     Если (ShouldComponentBeInSimulation(Hierarchy, SolverComponent, AncestorComponentKey))
142       Возвращает AncestorComponentKey
145   Записывает в AncestorElementKey значение Hierarchy.GetFirstParent(AncestorElementKey)
147 Возвращает FRigComponentKey()
```

<a id="sym-229544"></a>

## FRigPhysicsSolver::InitialiseSimulation

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.cpp, строка 151 · function

```
void FRigPhysicsSolver::InitialiseSimulation()
```

AST · строки 151–175

```
153 Вызывает DestroyPhysicsSimulation()
155 Записывает в Simulation значение MakeShared<ImmediatePhysics::FSimulation>()
157 Ветка препроцессора — #if CHAOS_SOLVER_DEBUG_NAME
158   Вызывает Simulation->SetDebugName(FName(TEXT("ControlRigPhysics")))
161 Ветка препроцессора — #if WITH_CHAOS_VISUAL_DEBUGGER
162   Записывает в Simulation->GetChaosVDContextData().Id значение FChaosVDRuntimeModule::Get().GenerateUniqueID()
163   Записывает в Simulation->GetChaosVDContextData().Type значение static_cast<int32>(EChaosVDContextType::Solver)
170 Вызывает Simulation->SetRewindVelocities(true)
173 Записывает в SimulationActorHandle значение CreateBody( FName(TEXT("Simulation")), FRigPhysicsCollision(), nullptr, nullptr, FTransform())
```

<a id="sym-229545"></a>

## FRigPhysicsSolver::InitialiseControlRecords

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.cpp, строка 178 · function

```
void FRigPhysicsSolver::InitialiseControlRecords(const URigHierarchy & Hierarchy,const FRigPhysicsSolverComponent & SolverComponent)
```

AST · строки 178–239

```
181 Вызывает ensure(ControlRecords.IsEmpty())
183 Объявляет — TArray<FRigComponentKey> AllComponentKeys = Hierarchy.GetAllComponentKeys();
185 Перебор — for (FRigComponentKey ComponentKey : AllComponentKeys)
187   Если (const FRigPhysicsControlComponent* ControlComponent = Cast<FRigPhysicsControlComponent>( Hierarchy.FindComponent(ComponentKey)))
192     Объявляет — FRigComponentKey ParentBodyKey = ControlComponent->ParentBodyComponentKey;
193     Объявляет — FRigComponentKey ChildBodyKey = ControlComponent->ChildBodyComponentKey;
196     Если (!ChildBodyKey.IsValid())
198       Объявляет — TArray<FRigComponentKey> SiblingComponentKeys = Hierarchy.GetComponentKeys(ComponentKey.ElementKey);
199       Перебор — for (FRigComponentKey SiblingComponentKey : SiblingComponentKeys)
201         Если (ShouldComponentBeInSimulation(Hierarchy, SolverComponent, SiblingComponentKey))
203           Записывает в ChildBodyKey значение SiblingComponentKey
204           Выходит из ближайшего цикла или switch — break;
209     Если (ControlComponent->bUseParentBodyAsDefault)
211       Если (!ParentBodyKey.IsValid())
213         Записывает в ParentBodyKey значение FindAncestorBodyInSimulation(Hierarchy, SolverComponent, ComponentKey.ElementKey)
218     Если (ShouldComponentBeInSimulation(Hierarchy, SolverComponent, ChildBodyKey))
221       Если (!ParentBodyKey.IsValid() || ShouldComponentBeInSimulation(Hierarchy, SolverComponent, ParentBodyKey))
226         Объявляет — FRigControlRecord ControlRecord;
227         Записывает в ControlRecord.CachedPhysicsControlComponent значение FCachedRigComponent(ComponentKey, &Hierarchy, true)
228         Записывает в ControlRecord.CachedChildBodyComponent значение FCachedRigComponent(ChildBodyKey, &Hierarchy, true)
229         Если (ParentBodyKey.IsValid())
231           Записывает в ControlRecord.CachedParentBodyComponent значение FCachedRigComponent(ParentBodyKey, &Hierarchy, true)
234         Вызывает ControlRecords.Add(ComponentKey, ControlRecord)
```

<a id="sym-229546"></a>

## FRigPhysicsSolver::InitialiseJointRecords

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.cpp, строка 242 · function

```
void FRigPhysicsSolver::InitialiseJointRecords(const URigHierarchy & Hierarchy,const FRigPhysicsSolverComponent & SolverComponent)
```

AST · строки 242–298

```
245 Вызывает ensure(JointRecords.IsEmpty())
247 Объявляет — FRigComponentKey SolverComponentKey = SolverComponent.GetKey();
249 Объявляет — TArray<FRigComponentKey> AllComponentKeys = Hierarchy.GetAllComponentKeys();
251 Перебор — for (FRigComponentKey ComponentKey : AllComponentKeys)
254   Если (const FRigPhysicsJointComponent* JointComponent = Cast<FRigPhysicsJointComponent>( Hierarchy.FindComponent(ComponentKey)))
259     Объявляет — FRigComponentKey ParentBodyKey = JointComponent->ParentBodyComponentKey;
260     Объявляет — FRigComponentKey ChildBodyKey = JointComponent->ChildBodyComponentKey;
262     Если (!ChildBodyKey.IsValid())
265       Объявляет — TArray<FRigComponentKey> SiblingComponentKeys = Hierarchy.GetComponentKeys(ComponentKey.ElementKey);
266       Перебор — for (FRigComponentKey SiblingComponentKey : SiblingComponentKeys)
268         Если (ShouldComponentBeInSimulation(Hierarchy, SolverComponent, SiblingComponentKey))
270           Записывает в ChildBodyKey значение SiblingComponentKey
271           Выходит из ближайшего цикла или switch — break;
276     Если (!ParentBodyKey.IsValid())
279       Записывает в ParentBodyKey значение FindAncestorBodyInSimulation(Hierarchy, SolverComponent, ComponentKey.ElementKey)
283     Если (ShouldComponentBeInSimulation(Hierarchy, SolverComponent, ChildBodyKey))
285       Если (ShouldComponentBeInSimulation(Hierarchy, SolverComponent, ParentBodyKey))
288         Объявляет — FRigJointRecord JointRecord;
289         Записывает в JointRecord.CachedPhysicsJointComponent значение FCachedRigComponent(ComponentKey, &Hierarchy, true)
290         Записывает в JointRecord.CachedChildBodyComponent значение FCachedRigComponent(ChildBodyKey, &Hierarchy, true)
291         Записывает в JointRecord.CachedParentBodyComponent значение FCachedRigComponent(ParentBodyKey, &Hierarchy, true)
293         Вызывает JointRecords.Add(ComponentKey, JointRecord)
```

<a id="sym-229547"></a>

## FRigPhysicsSolver::InitialiseBodyRecords

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.cpp, строка 302 · function

```
void FRigPhysicsSolver::InitialiseBodyRecords(const URigHierarchy & Hierarchy,const FRigPhysicsSolverComponent & SolverComponent)
```

AST · строки 302–339

```
305 Вызывает ensure(BodyRecords.IsEmpty())
307 Объявляет — FRigComponentKey SolverComponentKey = SolverComponent.GetKey();
309 Объявляет — TArray<FRigComponentKey> AllComponentKeys = Hierarchy.GetAllComponentKeys();
312 Объявляет — TArray<FRigComponentKey> UnsortedBodyComponentKeys;
314 Перебор — for (FRigComponentKey ComponentKey : AllComponentKeys)
316   Если (ShouldComponentBeInSimulation(Hierarchy, SolverComponent, ComponentKey))
319     Объявляет — FRigBodyRecord& Record = BodyRecords.Add(ComponentKey);
321     Записывает в Record.CachedPhysicsBodyComponent значение FCachedRigComponent(ComponentKey, &Hierarchy, true)
322     Вызывает UnsortedBodyComponentKeys.Add(ComponentKey)
327 Вызывает SortedBodyComponentKeys.Empty(UnsortedBodyComponentKeys.Num())
328 Вызывает Hierarchy.Traverse([this, &UnsortedBodyComponentKeys](FRigBaseElement* Element, bool& bContinue) { const FRigElementKey& Key = Element->GetKey(); for (const FRigComponentKey& ComponentKey : UnsortedBodyComponentKeys) { if (ComponentKey.ElementKey == Key) { SortedBodyComponentKeys.Push(ComponentKey); } } })
```

<a id="sym-229548"></a>

## FRigPhysicsSolver::InitialiseBodyRecords::__anonb640e0f80102

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.cpp, строка 329 · function

```
FRigPhysicsSolver::InitialiseBodyRecords::__anonb640e0f80102(FRigBaseElement* Element, bool& bContinue)
```

Лямбда AST · строки 329–338

```
328 Захват лямбды — [this, &UnsortedBodyComponentKeys]
330 Объявляет — const FRigElementKey& Key = Element->GetKey();
331 Перебор — for (const FRigComponentKey& ComponentKey : UnsortedBodyComponentKeys)
333   Если (ComponentKey.ElementKey == Key)
335     Вызывает SortedBodyComponentKeys.Push(ComponentKey)
```

<a id="sym-229549"></a>

## FRigPhysicsSolver::DestroyPhysicsSimulation

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.cpp, строка 342 · function

```
void FRigPhysicsSolver::DestroyPhysicsSimulation()
```

AST · строки 342–392

```
344 Если (Simulation.IsValid())
346   Перебор — for (TPair<FRigComponentKey, FRigBodyRecord>& BodyRecordPair : BodyRecords)
348     Объявляет — FRigBodyRecord& Record = BodyRecordPair.Value;
349     Если (Record.ActorHandle)
351       Вызывает Simulation->DestroyActor(Record.ActorHandle)
355   Перебор — for (TPair<FRigComponentKey, FRigJointRecord>& JointRecordPair : JointRecords)
357     Объявляет — FRigJointRecord& Record = JointRecordPair.Value;
358     Если (Record.JointHandle)
360       Вызывает Simulation->DestroyJoint(Record.JointHandle)
364   Перебор — for (TPair<FRigComponentKey, FRigControlRecord>& ControlRecordPair : ControlRecords)
366     Объявляет — FRigControlRecord& Record = ControlRecordPair.Value;
367     Если (Record.JointHandle)
369       Вызывает Simulation->DestroyJoint(Record.JointHandle)
373   Если (CollisionActorHandle)
375     Вызывает Simulation->DestroyActor(CollisionActorHandle)
378   Если (SimulationActorHandle)
380     Вызывает Simulation->DestroyActor(SimulationActorHandle)
384 Вызывает BodyRecords.Empty()
385 Вызывает JointRecords.Empty()
386 Вызывает ControlRecords.Empty()
388 Записывает в CollisionActorHandle значение nullptr
389 Записывает в SimulationActorHandle значение nullptr
391 Вызывает Simulation.Reset()
```

<a id="sym-229550"></a>

## SetCommonProperties

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.cpp, строка 395 · function

```
void SetCommonProperties(const FRigPhysicsCollisionShape & Shape,FKShapeElem & ShapeElem)
```

AST · строки 395–405

```
397 Записывает в ShapeElem.RestOffset значение Shape.RestOffset
398 Вызывает ShapeElem.SetName(Shape.Name)
399 Вызывает ShapeElem.SetContributeToMass(Shape.bContributeToMass)
400 Ветка препроцессора — #ifdef PER_SHAPE_COLLISION
403   Вызывает ShapeElem.SetCollisionEnabled(Shape.CollisionEnabled)
```

<a id="sym-229551"></a>

## CreateGeometry

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.cpp, строка 408 · function

```
bool CreateGeometry(const FRigPhysicsCollision & Collision,const FRigPhysicsDynamics * Dynamics,const Chaos::FReal Density,Chaos::FReal & OutMass,Chaos::FVec3 & OutInertia,Chaos::FRigidTransform3 & OutCoMTransform,Chaos::FImplicitObjectPtr & OutGeom,TArray<TUniquePtr<Chaos::FPerShapeData>> & OutShapes)
```

AST · строки 408–555

```
418 Объявляет — using namespace Chaos;
420 Записывает в OutMass значение 0.0f
421 Записывает в OutInertia значение FVector::ZeroVector
422 Записывает в OutCoMTransform значение FTransform::Identity
426 Объявляет — FBodyCollisionData BodyCollisionData;
428 Объявляет — const Chaos::Filter::FShapeFilterData ShapeFilter = Chaos::Filter::FShapeFilterBuilder::BuildBlockAll(Chaos::EFilterFlags::All);
429 Записывает в BodyCollisionData.CollisionFilterData.ComplexShapeFilterData значение BodyCollisionData.CollisionFilterData.SimpleShapeFilterData = ShapeFilter
430 Записывает в BodyCollisionData.CollisionFilterData.FilterInstanceData значение Chaos::Filter::FInstanceData()
433 Записывает в BodyCollisionData.CollisionFlags.bEnableQueryCollision значение false
434 Записывает в BodyCollisionData.CollisionFlags.bEnableSimCollisionSimple значение true
435 Записывает в BodyCollisionData.CollisionFlags.bEnableSimCollisionComplex значение false
436 Записывает в BodyCollisionData.CollisionFlags.bEnableProbeCollision значение false
438 Объявляет — FKAggregateGeom AggGeom;
439 Перебор — for (const FRigPhysicsCollisionBox& Shape : Collision.Boxes)
441   Объявляет — FKBoxElem Elem(Shape.Extents.X, Shape.Extents.Y, Shape.Extents.Z);
442   Вызывает SetCommonProperties(Shape, Elem)
443   Записывает в Elem.Center значение Shape.TM.GetTranslation()
444   Записывает в Elem.Rotation значение Shape.TM.Rotator()
445   Вызывает AggGeom.BoxElems.Add(Elem)
448 Перебор — for (const FRigPhysicsCollisionSphere& Shape : Collision.Spheres)
450   Объявляет — FKSphereElem Elem(Shape.Radius);
451   Вызывает SetCommonProperties(Shape, Elem)
452   Записывает в Elem.Center значение Shape.TM.GetTranslation()
454   Вызывает AggGeom.SphereElems.Add(Elem)
457 Перебор — for (const FRigPhysicsCollisionCapsule& Shape : Collision.Capsules)
459   Объявляет — FKSphylElem Elem(Shape.Radius, Shape.Length);
460   Вызывает SetCommonProperties(Shape, Elem)
461   Записывает в Elem.Center значение Shape.TM.GetTranslation()
462   Записывает в Elem.Rotation значение Shape.TM.Rotator()
463   Вызывает AggGeom.SphylElems.Add(Elem)
466 Перебор — for (const FRigPhysicsCollisionConvex& Shape : Collision.Convexes)
470   Если (Shape.VertexData.Num() < 4)
472     Переходит к следующей итерации — continue;
476   Объявляет — FKConvexElem& Elem = AggGeom.ConvexElems[AggGeom.ConvexElems.AddDefaulted()];
477   Вызывает SetCommonProperties(Shape, Elem)
483   Вызывает Elem.VertexData.Reserve(Shape.VertexData.Num())
484   Объявляет — TArray<Chaos::FConvex::FVec3Type> FloatVerts;
485   Вызывает FloatVerts.Reserve(Shape.VertexData.Num())
486   Перебор — for (const FVector& V : Shape.VertexData)
488     Объявляет — const FVector Transformed = Shape.TM.TransformPosition(V);
489     Вызывает Elem.VertexData.Add(Transformed)
490     Вызывает FloatVerts.Add(Chaos::FConvex::FVec3Type(Transformed))
492   Вызывает Elem.UpdateElemBox()
493   Вызывает Elem.SetConvexMeshObject( Chaos::FConvexPtr(new Chaos::FConvex(FloatVerts, 0.0f)), FKConvexElem::EConvexDataUpdateMethod::UpdateConvexDataOnlyIfMissing)
498 Объявляет — FGeometryAddParams AddParams;
499 Записывает в AddParams.CollisionData значение BodyCollisionData
500 Записывает в AddParams.CollisionTraceType значение ECollisionTraceFlag::CTF_UseSimpleAsComplex
501 Записывает в AddParams.Scale значение FVector(1, 1, 1)
502 Записывает в AddParams.LocalTransform значение FTransform::Identity
503 Записывает в AddParams.WorldTransform значение FTransform::Identity
504 Записывает в AddParams.Geometry значение &AggGeom
506 Объявляет — TArray<Chaos::FImplicitObjectPtr> Geoms;
507 Объявляет — FShapesArray Shapes;
508 Вызывает ChaosInterface::CreateGeometry(AddParams, Geoms, Shapes)
510 Если (Geoms.Num() == 0)
512   Возвращает false
516 Если (Dynamics)
520   Объявляет — TArray<bool> bContributesToMass;
521   Вызывает bContributesToMass.Reserve(Shapes.Num())
522   Цикл — for (int32 ShapeIndex = 0; ShapeIndex < Shapes.Num(); ++ShapeIndex)
524     Объявляет — const TUniquePtr<FPerShapeData>& Shape = Shapes[ShapeIndex];
525     Объявляет — const FKShapeElem* ShapeElem = FChaosUserData::Get<FKShapeElem>(Shape->GetUserData());
526     Объявляет — bool bHasMass = ShapeElem && ShapeElem->GetContributeToMass();
527     Вызывает bContributesToMass.Add(bHasMass)
530   Объявляет — Chaos::FMassProperties MassProperties;
531   Вызывает ChaosInterface::CalculateMassPropertiesFromShapeCollection( MassProperties, Shapes, bContributesToMass, Density)
534   Записывает в OutMass значение MassProperties.Mass
535   Записывает в OutInertia значение MassProperties.InertiaTensor.GetDiagonal()
536   Записывает в OutCoMTransform значение FTransform(MassProperties.RotationOfMass, MassProperties.CenterOfMass)
540 Если (Geoms.Num() == 1)
542   Записывает в OutGeom значение MoveTemp(Geoms[0])
544 Иначе
546   Записывает в OutGeom значение MakeImplicitObjectPtr<FImplicitObjectUnion>(MoveTemp(Geoms))
549 Перебор — for (TUniquePtr<FPerShapeData>& Shape : Shapes)
551   Вызывает OutShapes.Emplace(MoveTemp(Shape))
554 Возвращает true
```

<a id="sym-229552"></a>

## FRigPhysicsSolver::CreateBody

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.cpp, строка 558 · function

```
ImmediatePhysics::FActorHandle * FRigPhysicsSolver::CreateBody(const FName BodyName,const FRigPhysicsCollision & Collision,const FRigPhysicsDynamics * Dynamics,const FPhysicsControlModifierData * BodyData,const FTransform & BodyRelSimSpaceTM) const
```

AST · строки 558–676

```
565 Объявляет — ImmediatePhysics::FActorSetup ActorSetup;
567 Если (Dynamics)
569   Записывает в ActorSetup.ActorType значение ImmediatePhysics::EActorType::DynamicActor
570   Записывает в ActorSetup.bEnableGravity значение true
573 Иначе
575   Записывает в ActorSetup.ActorType значение ImmediatePhysics::EActorType::KinematicActor
578 Если (BodyData)
580   Записывает в ActorSetup.bUpdateKinematicFromSimulation значение BodyData->bUpdateKinematicFromSimulation
582 Иначе
584   Записывает в ActorSetup.bUpdateKinematicFromSimulation значение false
587 Объявляет — Chaos::FVec3 Inertia;
588 Объявляет — Chaos::FRigidTransform3 CoMTransform;
589 Объявляет — Chaos::FReal Mass;
590 Объявляет — Chaos::FImplicitObjectPtr BodyGeom;
591 Объявляет — TArray<TUniquePtr<Chaos::FPerShapeData>> BodyShapes;
592 Объявляет — Chaos::FReal Density = Dynamics ? Dynamics->Density : 1.0f;
595 Обновляет Density операцией *= с 1e-3
597 Объявляет — bool bGeometryCreated = CreateGeometry( Collision, Dynamics, Density, Mass, Inertia, CoMTransform, BodyGeom, BodyShapes);
601 Записывает в ActorSetup.Mass значение Mass
602 Записывает в ActorSetup.Inertia значение Inertia
603 Записывает в ActorSetup.Transform значение BodyRelSimSpaceTM
604 Записывает в ActorSetup.CoMTransform значение CoMTransform
605 Записывает в ActorSetup.Geometry значение MoveTemp(BodyGeom)
606 Записывает в ActorSetup.Shapes значение MoveTemp(BodyShapes)
608 Если (Dynamics)
610   Если (Mass > 0.0f && Dynamics->MassOverride > 0.0f)
612     Записывает в ActorSetup.Mass значение Dynamics->MassOverride
613     Записывает в ActorSetup.Inertia значение (Dynamics->MassOverride / Mass) * Inertia
615   Если (Dynamics->bOverrideMomentsOfInertia)
617     Записывает в ActorSetup.Inertia значение Dynamics->MomentsOfInertiaOverride
619   Если (Dynamics->bOverrideCentreOfMass)
621     Вызывает ActorSetup.CoMTransform.SetLocation(Dynamics->CentreOfMassOverride)
623   Вызывает ActorSetup.CoMTransform.AddToTranslation(Dynamics->CentreOfMassNudge)
627   Объявляет — const float DampingScale = Dynamics->bScaleDampingByInverseMass ? ((ActorSetup.Mass > UE_SMALL_NUMBER) ? 1.0f / static_cast<float>(ActorSetup.Mass) : 0.0f) : 1.0f;
630   Записывает в ActorSetup.LinearDamping значение Dynamics->LinearDamping * DampingScale
631   Записывает в ActorSetup.AngularDamping значение Dynamics->AngularDamping * DampingScale
635 Записывает в ActorSetup.Material значение MakeUnique<Chaos::FChaosPhysicsMaterial>()
636 Записывает в ActorSetup.Material->Friction значение Collision.Material.Friction
637 Записывает в ActorSetup.Material->StaticFriction значение Collision.Material.Friction
638 Записывает в ActorSetup.Material->Restitution значение Collision.Material.Restitution
639 Записывает в ActorSetup.Material->FrictionCombineMode значение (Chaos::FChaosPhysicsMaterial::ECombineMode)Collision.Material.FrictionCombineMode
641 Записывает в ActorSetup.Material->RestitutionCombineMode значение (Chaos::FChaosPhysicsMaterial::ECombineMode)Collision.Material.RestitutionCombineMode
644 Объявляет — ImmediatePhysics::FActorHandle* ActorHandle = Simulation->CreateActor(MoveTemp(ActorSetup));
645 Если (!ActorHandle)
647   Вызывает UE_LOGF(LogRigPhysics, Warning, "Unable to create body %ls", *BodyName.ToString())
649   Возвращает nullptr
652 Вызывает ActorHandle->SetName(BodyName)
653 Ветка препроцессора — #if CHAOS_DEBUG_NAME
654   Если (Chaos::FGeometryParticleHandle* ParticleHandle = ActorHandle->GetParticle())
656     Вызывает ParticleHandle->SetDebugName(MakeShared<FString>(BodyName.ToString()))
660 Если (bGeometryCreated)
662   Вызывает Simulation->AddToCollidingPairs(ActorHandle)
663   Если (Dynamics)
667     Вызывает ActorHandle->SetEnabled(true)
670 Иначе
672   Вызывает Simulation->SetHasCollision(ActorHandle, false)
675 Возвращает ActorHandle
```

<a id="sym-229553"></a>

## FRigPhysicsSolver::Instantiate

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.cpp, строка 679 · function

```
void FRigPhysicsSolver::Instantiate(const FRigVMExecuteContext & ExecuteContext,URigHierarchy & Hierarchy,const FRigPhysicsSolverComponent & SolverComponent)
```

AST с фрагментами · строки 679–721

```
684 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
685 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RigPhysics_Instantiate)
687 Если (!bNeedToInstantiate)
689   Завершает вызов без значения
693 Объявляет — UE::TScopeLock<FTransactionallySafeCriticalSection> Lock(*SimulationMutex.Get());
698 Вызывает UpdateSimulationSpaceStateAndCalculateData( ExecuteContext, Hierarchy, SolverComponent, 0.0f, ExecuteContext.GetAbsoluteTime())
701 Вызывает InitialiseSimulation()
703 Вызывает InitialiseBodyRecords(Hierarchy, SolverComponent)
705 Вызывает InitialiseJointRecords(Hierarchy, SolverComponent)
707 Вызывает InitialiseControlRecords(Hierarchy, SolverComponent)
709 Объявляет — FRigPhysicsIgnorePairs IgnorePairs;
711 Вызывает InstantiatePhysicsBodies(Hierarchy, SolverComponent, IgnorePairs)
713 Вызывает InstantiatePhysicsJoints(Hierarchy, SolverComponent, IgnorePairs)
715 Вызывает InstantiateControls(Hierarchy, SolverComponent, IgnorePairs)
718 Вызывает InstantiateSolverCollision(SolverComponent, IgnorePairs)
720 Записывает в bNeedToInstantiate значение false
```

<a id="sym-229554"></a>

## FRigPhysicsSolver::GetActor

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.cpp, строка 724 · function

```
ImmediatePhysics::FActorHandle * FRigPhysicsSolver::GetActor(const FRigComponentKey & ComponentKey) const
```

AST · строки 724–736

```
726 Если (const FRigBodyRecord* BodyRecord = BodyRecords.Find(ComponentKey))
728   Возвращает BodyRecord->ActorHandle
731 Если (ComponentKey == PhysicsSolverComponentKey)
733   Возвращает SimulationActorHandle
735 Возвращает nullptr
```

<a id="sym-229555"></a>

## FRigPhysicsSolver::InstantiateSolverCollision

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.cpp, строка 739 · function

```
void FRigPhysicsSolver::InstantiateSolverCollision(const FRigPhysicsSolverComponent & SolverComponent,FRigPhysicsIgnorePairs & IgnorePairs)
```

AST · строки 739–770

```
744 Если (!SolverComponent.SolverSettings.Collision.IsEmpty())
748   Объявляет — FTransform BodyRelSimSpaceTM = ConvertCollisionSpaceTransformToSimSpace( SolverComponent.SolverSettings, FTransform());
751   Записывает в CollisionActorHandle значение CreateBody( FName(TEXT("Environment")), SolverComponent.SolverSettings.Collision, nullptr, nullptr, BodyRelSimSpaceTM)
756 Объявляет — TArray<ImmediatePhysics_Chaos::FSimulation::FIgnorePair> ChaosIgnorePairs;
758 Перебор — for (const FRigPhysicsIgnorePair& IgnorePair : IgnorePairs)
760   Объявляет — ImmediatePhysics::FSimulation::FIgnorePair ChaosPair;
761   Записывает в ChaosPair.A значение GetActor(IgnorePair.A)
762   Записывает в ChaosPair.B значение GetActor(IgnorePair.B)
763   Если (ChaosPair.A && ChaosPair.B)
765     Вызывает ChaosIgnorePairs.Add(ChaosPair)
768 Вызывает Simulation->SetIgnoreCollisionPairTable(ChaosIgnorePairs)
```

<a id="sym-229556"></a>

## FRigPhysicsSolver::InstantiatePhysicsBodies

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.cpp, строка 773 · function

```
void FRigPhysicsSolver::InstantiatePhysicsBodies(URigHierarchy & Hierarchy,const FRigPhysicsSolverComponent & SolverComponent,FRigPhysicsIgnorePairs & IgnorePairs)
```

AST с фрагментами · строки 773–828

```
778 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
779 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RigPhysics_InstantiatePhysicsBodies)
781 Объявляет — const FRigPhysicsSolverSettings& SolverSettings = SolverComponent.SolverSettings;
783 Перебор — for (TPair<FRigComponentKey, FRigBodyRecord>& BodyRecordPair : BodyRecords)
785   Объявляет — const FRigComponentKey& ComponentKey = BodyRecordPair.Key;
786   Объявляет — FRigBodyRecord& Record = BodyRecordPair.Value;
788   Если (FRigPhysicsBodyComponent* PhysicsBodyComponent = Cast<FRigPhysicsBodyComponent>( Hierarchy.FindComponent(ComponentKey)))
791     Объявляет — const FRigPhysicsCollision& Collision = PhysicsBodyComponent->Collision;
792     Объявляет — const FRigPhysicsDynamics& Dynamics = PhysicsBodyComponent->Dynamics;
793     Объявляет — const FPhysicsControlModifierData& BodyData = PhysicsBodyComponent->BodyData;
795     Объявляет — FRigElementKey SourceKey = PhysicsBodyComponent->BodySolverSettings.SourceBone;
796     Если (!SourceKey.IsValid())
798       Записывает в SourceKey значение ComponentKey.ElementKey
802     Если (SourceKey.IsValid())
804       Записывает в Record.FinalComponentSpaceTM значение Hierarchy.GetGlobalTransform(SourceKey)
805       Объявляет — const FTransform SourceSimulationSpaceTM = ConvertComponentSpaceTransformToSimSpace( SolverComponent.SolverSettings, Record.FinalComponentSpaceTM);
808       Записывает в Record.ActorHandle значение CreateBody( ComponentKey.ElementKey.Name, Collision, &Dynamics, &BodyData, SourceSimulationSpaceTM)
810       Если (Record.ActorHandle)
812         Вызывает SetPhysicsBodyComponentState(SolverSettings, Record, *PhysicsBodyComponent)
816     Записывает в Record.TargetElementKey значение PhysicsBodyComponent->BodySolverSettings.TargetBone
817     Если (!Record.TargetElementKey.IsValid())
819       Записывает в Record.TargetElementKey значение ComponentKey.ElementKey
822     Перебор — for (const FRigComponentKey& NoCollisionKey : PhysicsBodyComponent->NoCollisionBodies)
824       Вызывает IgnorePairs.Add(FRigPhysicsIgnorePair(ComponentKey, NoCollisionKey))
```

<a id="sym-229557"></a>

## FRigPhysicsSolver::SetPhysicsBodyComponentState

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.cpp, строка 831 · function

```
void FRigPhysicsSolver::SetPhysicsBodyComponentState(const FRigPhysicsSolverSettings & SolverSettings,FRigBodyRecord & Record,FRigPhysicsBodyComponent & PhysicsBodyComponent) const
```

AST · строки 831–842

```
836 Записывает в PhysicsBodyComponent.Transform значение Record.FinalComponentSpaceTM
837 Записывает в PhysicsBodyComponent.CoMTransform значение Record.ActorHandle->GetLocalCoMTransform() * Record.FinalComponentSpaceTM
838 Записывает в PhysicsBodyComponent.LinearVelocity значение ConvertSimSpaceVectorToComponentSpace(SolverSettings, Record.ActorHandle->GetLinearVelocity())
840 Записывает в PhysicsBodyComponent.AngularVelocity значение ConvertSimSpaceVectorToComponentSpace(SolverSettings, Record.ActorHandle->GetAngularVelocity())
```

<a id="sym-229558"></a>

## FRigPhysicsSolver::InstantiatePhysicsJoints

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.cpp, строка 845 · function

```
void FRigPhysicsSolver::InstantiatePhysicsJoints(const URigHierarchy & Hierarchy,const FRigPhysicsSolverComponent & SolverComponent,FRigPhysicsIgnorePairs & IgnorePairs)
```

AST с фрагментами · строки 845–948

```
850 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
851 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RigPhysics_InstantiatePhysicsJoints)
853 Объявляет — const FRigPhysicsSolverSettings& SolverSettings = SolverComponent.SolverSettings;
856 Перебор — for (TPair<FRigComponentKey, FRigJointRecord>& JointRecordPair : JointRecords)
858   Объявляет — FRigJointRecord& JointRecord = JointRecordPair.Value;
860   Если (const FRigPhysicsJointComponent* PhysicsJointComponent = GetPhysicsJoint(Hierarchy, JointRecord.CachedPhysicsJointComponent))
863     Объявляет — const FRigPhysicsJointData& JointData = PhysicsJointComponent->JointData;
865     Объявляет — const FRigComponentKey ChildBodyComponentKey = JointRecord.CachedChildBodyComponent.GetComponentKey();
866     Объявляет — const FRigElementKey ChildBoneKey = ChildBodyComponentKey.ElementKey;
868     Объявляет — const FRigComponentKey ParentBodyComponentKey = JointRecord.CachedParentBodyComponent.GetComponentKey();
869     Объявляет — const FRigElementKey ParentBoneKey = ParentBodyComponentKey.ElementKey;
872     Объявляет — const FRigPhysicsBodyComponent* ChildPhysicsBodyComponent = GetPhysicsBody(Hierarchy, JointRecord.CachedChildBodyComponent);
874     Объявляет — FRigBodyRecord* ChildBodyRecord = BodyRecords.Find(ChildBodyComponentKey);
875     Объявляет — ImmediatePhysics::FActorHandle* ChildActorHandle = ChildBodyRecord ? ChildBodyRecord->ActorHandle : nullptr;
876     Если (!ChildActorHandle)
878       Переходит к следующей итерации — continue;
881     Объявляет — const FRigPhysicsBodyComponent* ParentPhysicsBodyComponent = GetPhysicsBody(Hierarchy, JointRecord.CachedParentBodyComponent);
883     Объявляет — FRigBodyRecord* ParentBodyRecord = BodyRecords.Find(ParentBodyComponentKey);
884     Объявляет — ImmediatePhysics::FActorHandle* ParentActorHandle = ParentBodyRecord ? ParentBodyRecord->ActorHandle : nullptr;
885     Если (!ParentActorHandle)
887       Переходит к следующей итерации — continue;
893     Объявляет — const FTransform ParentCoMTransform = ParentActorHandle->GetLocalCoMTransform();
894     Объявляет — const FTransform ChildCoMTransform = ChildActorHandle->GetLocalCoMTransform();
896     Объявляет — Chaos::FPBDJointSettings JointSettings;
897     Если (JointData.bAutoCalculateChildOffset)
899       Записывает в JointSettings.ConnectorTransforms[ConstraintChildIndex] значение FTransform()
901     Записывает в JointSettings.ConnectorTransforms[ConstraintChildIndex] значение JointData.ExtraChildOffset * JointSettings.ConnectorTransforms[ConstraintChildIndex]
904     Если (JointData.bAutoCalculateParentOffset)
908       Записывает в JointSettings.ConnectorTransforms[ConstraintParentIndex] значение Hierarchy.GetLocalTransform(ChildBoneKey, true)
911     Записывает в JointSettings.ConnectorTransforms[ConstraintParentIndex] значение JointData.ExtraParentOffset * JointSettings.ConnectorTransforms[ConstraintParentIndex]
914     Вызывает ImmediatePhysics::UpdateJointSettingsFromLinearConstraint(JointData.LinearConstraint, JointSettings)
915     Вызывает ImmediatePhysics::UpdateJointSettingsFromConeConstraint(JointData.ConeConstraint, JointSettings)
916     Вызывает ImmediatePhysics::UpdateJointSettingsFromTwistConstraint(JointData.TwistConstraint, JointSettings)
920     Записывает в JointSettings.bCollisionEnabled значение !JointData.bDisableCollision
921     Записывает в JointSettings.bProjectionEnabled значение JointData.LinearProjectionAmount > 0.0f || JointData.AngularProjectionAmount > 0.0f
923     Записывает в JointSettings.AngularProjection значение JointData.AngularProjectionAmount
924     Записывает в JointSettings.LinearProjection значение JointData.LinearProjectionAmount
925     Записывает в JointSettings.ParentInvMassScale значение JointData.ParentInverseMassScale
927     Записывает в JointSettings.bUseLinearSolver значение SolverSettings.bUseLinearJointSolver
929     Записывает в JointRecord.JointHandle значение Simulation->CreateJoint( ImmediatePhysics::FJointSetup(JointSettings, ChildActorHandle, ParentActorHandle))
932     Если (JointRecord.JointHandle)
934       Если (Chaos::FPBDJointConstraintHandle* Constraint = JointRecord.JointHandle->GetConstraint())
936         Объявляет — Chaos::FPBDJointSettings Settings = Constraint->GetSettings();
937         Если (!Settings.bCollisionEnabled)
939           Вызывает IgnorePairs.Add(FRigPhysicsIgnorePair( JointRecord.CachedChildBodyComponent.GetComponentKey(), JointRecord.CachedParentBodyComponent.GetComponentKey()))
```

<a id="sym-229559"></a>

## FRigPhysicsSolver::InstantiateControls

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.cpp, строка 951 · function

```
void FRigPhysicsSolver::InstantiateControls(const URigHierarchy & Hierarchy,const FRigPhysicsSolverComponent & SolverComponent,FRigPhysicsIgnorePairs & IgnorePairs)
```

AST с фрагментами · строки 951–1016

```
956 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
957 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RigPhysics_InstantiateControls)
959 Если (!Simulation.IsValid())
961   Завершает вызов без значения
964 Перебор — for (TPair<FRigComponentKey, FRigControlRecord>& ControlRecordPair : ControlRecords)
966   Объявляет — FRigControlRecord& ControlRecord = ControlRecordPair.Value;
968   Если (const FRigPhysicsControlComponent* ControlComponent = GetPhysicsControl(Hierarchy, ControlRecord.CachedPhysicsControlComponent))
971     Если (FRigBodyRecord* ChildBodyRecord = BodyRecords.Find(ControlRecord.CachedChildBodyComponent.GetComponentKey()))
973       Объявляет — FRigBodyRecord* ParentBodyRecord = BodyRecords.Find(ControlRecord.CachedParentBodyComponent.GetComponentKey());
983       Если (!ParentBodyRecord && ControlComponent->bUseParentBodyAsDefault)
987         Переходит к следующей итерации — continue;
990       Объявляет — ImmediatePhysics::FActorHandle* const ChildBodyHandle = ChildBodyRecord->ActorHandle;
991       Объявляет — ImmediatePhysics::FActorHandle* const ParentBodyHandle = ParentBodyRecord ? ParentBodyRecord->ActorHandle : SimulationActorHandle;
994       Если (ChildBodyHandle && ParentBodyHandle)
997         Записывает в ControlRecord.JointHandle значение CreatePhysicsJoint(*Simulation.Get(), *ChildBodyHandle, *ParentBodyHandle)
1000       Если (!ControlRecord.JointHandle)
1002         Вызывает UE_LOGF(LogRigPhysics, Warning, "Unable to create control constraint for %ls", *ControlComponent->GetKey().ToString())
1007       Если (ControlComponent->ControlData.bDisableCollision)
1009         Вызывает IgnorePairs.Add(FRigPhysicsIgnorePair( ControlRecord.CachedChildBodyComponent.GetComponentKey(), ControlRecord.CachedParentBodyComponent.GetComponentKey()))
```

<a id="sym-229560"></a>

## FRigPhysicsSolver::UpdateBodyRecordPrePhysics

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.cpp, строка 1019 · function

```
void FRigPhysicsSolver::UpdateBodyRecordPrePhysics(const URigHierarchy & Hierarchy,const FRigPhysicsSolverComponent & SolverComponent,const float DeltaTime,FRigBodyRecord & Record,const FRigPhysicsBodyComponent * PhysicsBodyComponent)
```

AST · строки 1019–1060

```
1026 Если (!Record.ActorHandle)
1028   Завершает вызов без значения
1030 Объявляет — const FRigComponentKey ComponentKey = PhysicsBodyComponent->GetKey();
1033 Записывает в Record.PrevSourceComponentSpaceVelocity значение Record.SourceComponentSpaceVelocity
1034 Записывает в Record.PrevSourceComponentSpaceAngularVelocity значение Record.SourceComponentSpaceAngularVelocity
1035 Записывает в Record.PrevSourceComponentSpaceTM значение Record.SourceComponentSpaceTM
1037 Объявляет — FRigElementKey SourceKey = PhysicsBodyComponent->BodySolverSettings.SourceBone;
1038 Если (!SourceKey.IsValid())
1040   Записывает в SourceKey значение ComponentKey.ElementKey
1042 Если (SourceKey.IsValid())
1044   Записывает в Record.SourceComponentSpaceTM значение Hierarchy.GetGlobalTransform(SourceKey)
1047 Если (UpdateCounter == PreviousUpdateCounter + 1)
1049   Записывает в Record.SourceComponentSpaceVelocity значение UE::PhysicsControl::CalculateLinearVelocity( Record.PrevSourceComponentSpaceTM.GetTranslation(), Record.SourceComponentSpaceTM.GetTranslation(), DeltaTime)
1051   Записывает в Record.SourceComponentSpaceAngularVelocity значение UE::PhysicsControl::CalculateAngularVelocity( Record.PrevSourceComponentSpaceTM.GetRotation(), Record.SourceComponentSpaceTM.GetRotation(), DeltaTime)
1054 Иначе
1056   Записывает в Record.PrevSourceComponentSpaceTM значение Record.SourceComponentSpaceTM
1057   Записывает в Record.SourceComponentSpaceVelocity значение FVector::ZeroVector
1058   Записывает в Record.SourceComponentSpaceAngularVelocity значение FVector::ZeroVector
```

<a id="sym-229561"></a>

## FRigPhysicsSolver::UpdateBodyRecordsPrePhysics

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.cpp, строка 1063 · function

```
void FRigPhysicsSolver::UpdateBodyRecordsPrePhysics(const URigHierarchy & Hierarchy,const FRigPhysicsSolverComponent & SolverComponent,const float DeltaTime)
```

AST с фрагментами · строки 1063–1079

```
1068 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
1069 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RigPhysics_UpdateBodyRecordsPrePhysics)
1070 Перебор — for (TPair<FRigComponentKey, FRigBodyRecord>& BodyRecordPair : BodyRecords)
1072   Объявляет — FRigBodyRecord& Record = BodyRecordPair.Value;
1073   Если (const FRigPhysicsBodyComponent* PhysicsBodyComponent = GetPhysicsBody(Hierarchy, Record.CachedPhysicsBodyComponent))
1076     Вызывает UpdateBodyRecordPrePhysics(Hierarchy, SolverComponent, DeltaTime, Record, PhysicsBodyComponent)
```

<a id="sym-229562"></a>

## FRigPhysicsSolver::ClearBodyForceAndTorques

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.cpp, строка 1082 · function

```
void FRigPhysicsSolver::ClearBodyForceAndTorques(URigHierarchy & Hierarchy)
```

AST · строки 1082–1093

```
1084 Перебор — for (TPair<FRigComponentKey, FRigBodyRecord>& BodyRecordPair : BodyRecords)
1086   Объявляет — FRigBodyRecord& Record = BodyRecordPair.Value;
1087   Если (FRigPhysicsBodyComponent* PhysicsBodyComponent = GetPhysicsBody(Hierarchy, Record.CachedPhysicsBodyComponent))
1090     Вызывает PhysicsBodyComponent->ForceAndTorques.Empty()
```

<a id="sym-229563"></a>

## FRigPhysicsSolver::ResetPoseFromAnimation

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.cpp, строка 1096 · function

```
void FRigPhysicsSolver::ResetPoseFromAnimation(const FRigPhysicsSolverComponent & SolverComponent,const bool bUseSourceVelocity)
```

AST · строки 1096–1131

```
1100 Объявляет — const FRigPhysicsSolverSettings& SolverSettings = SolverComponent.SolverSettings;
1102 Перебор — for (TPair<FRigComponentKey, FRigBodyRecord>& BodyRecordPair : BodyRecords)
1104   Объявляет — FRigBodyRecord& Record = BodyRecordPair.Value;
1105   Если (!Record.ActorHandle || Record.ActorHandle->GetIsKinematic())
1109     Переходит к следующей итерации — continue;
1112   Объявляет — const FTransform SourceSimSpaceTM = ConvertComponentSpaceTransformToSimSpace( SolverSettings, Record.SourceComponentSpaceTM);
1114   Вызывает Record.ActorHandle->SetWorldTransform(SourceSimSpaceTM)
1116   Если (bUseSourceVelocity)
1118     Объявляет — const FVector V = ConvertComponentSpaceVectorToSimSpace( SolverSettings, Record.SourceComponentSpaceVelocity);
1120     Объявляет — const FVector W = ConvertComponentSpaceVectorToSimSpace( SolverSettings, Record.SourceComponentSpaceAngularVelocity);
1122     Вызывает Record.ActorHandle->SetLinearVelocity(V)
1123     Вызывает Record.ActorHandle->SetAngularVelocity(W)
1125   Иначе
1127     Вызывает Record.ActorHandle->SetLinearVelocity(FVector::ZeroVector)
1128     Вызывает Record.ActorHandle->SetAngularVelocity(FVector::ZeroVector)
```

<a id="sym-229564"></a>

## FRigPhysicsSolver::UpdateBodyPrePhysics

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.cpp, строка 1134 · function

```
void FRigPhysicsSolver::UpdateBodyPrePhysics(const FRigVMExecuteContext & ExecuteContext,const FRigPhysicsSolverComponent & SolverComponent,const FRigBodyRecord & Record,const FRigPhysicsBodyComponent & PhysicsBodyComponent)
```

AST · строки 1134–1248

```
1140 Если (!Record.ActorHandle)
1142   Завершает вызов без значения
1144 Объявляет — const FRigComponentKey ComponentKey = PhysicsBodyComponent.GetKey();
1146 Объявляет — FPhysicsControlModifierData BodyData = PhysicsBodyComponent.BodyData;
1147 Объявляет — EPhysicsControlKinematicTargetSpace KinematicTargetSpace = BodyData.KinematicTargetSpace;
1149 Если (SolverComponent.TrackInputCounter > 0)
1153   Если (BodyData.MovementType != EPhysicsMovementType::Kinematic)
1155     Записывает в BodyData.MovementType значение EPhysicsMovementType::Kinematic
1156     Записывает в KinematicTargetSpace значение EPhysicsControlKinematicTargetSpace::IgnoreTarget
1160 Вызывает UpdateBodyFromModifierData( *Record.ActorHandle, *Simulation.Get(), BodyData, SimulationSpaceData.Gravity)
1163 Если (Record.ActorHandle->GetIsKinematic())
1168   Объявляет — FTransform KinematicTargetCS;
1169   Объявляет — const FTransform KinematicTargetTM = PhysicsBodyComponent.KinematicTarget;
1170   Выбор ветви — switch (KinematicTargetSpace)
1172     Ветка EPhysicsControlKinematicTargetSpace::Component
1174       Записывает в KinematicTargetCS значение KinematicTargetTM
1175       Выходит из ближайшего цикла или switch — break;
1177     Ветка EPhysicsControlKinematicTargetSpace::World
1179       Записывает в KinematicTargetCS значение KinematicTargetTM.GetRelativeTransform(SimulationSpaceState.ComponentTM)
1180       Выходит из ближайшего цикла или switch — break;
1182     Ветка default
1186       Объявляет — FRigElementKey SourceKey = PhysicsBodyComponent.BodySolverSettings.SourceBone;
1187       Если (!SourceKey.IsValid())
1189         Записывает в SourceKey значение ComponentKey.ElementKey
1191       Если (SourceKey.IsValid())
1193         Выбор ветви — switch (KinematicTargetSpace)
1195           Ветка EPhysicsControlKinematicTargetSpace::OffsetInBoneSpace
1197             Записывает в KinematicTargetCS значение KinematicTargetTM * Record.SourceComponentSpaceTM
1198             Выходит из ближайшего цикла или switch — break;
1200           Ветка EPhysicsControlKinematicTargetSpace::OffsetInWorldSpace
1202             Объявляет — const FTransform ComponentTM(SimulationSpaceState.ComponentTM);
1204             Объявляет — FTransform KinematicTargetWS = Record.SourceComponentSpaceTM * ComponentTM;
1207             Вызывает KinematicTargetWS.AddToTranslation(KinematicTargetTM.GetTranslation())
1208             Вызывает KinematicTargetWS.SetRotation(KinematicTargetTM.GetRotation() * KinematicTargetWS.GetRotation())
1209             Записывает в KinematicTargetCS значение KinematicTargetWS.GetRelativeTransform(ComponentTM)
1210             Выходит из ближайшего цикла или switch — break;
1212           Ветка EPhysicsControlKinematicTargetSpace::OffsetInComponentSpace
1217             Записывает в KinematicTargetCS значение Record.SourceComponentSpaceTM * KinematicTargetTM
1218             Выходит из ближайшего цикла или switch — break;
1220           Ветка EPhysicsControlKinematicTargetSpace::IgnoreTarget
1222             Записывает в KinematicTargetCS значение Record.SourceComponentSpaceTM
1223             Выходит из ближайшего цикла или switch — break;
1225           Ветка default
1227             Записывает в KinematicTargetCS значение Record.SourceComponentSpaceTM
1228             Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_ERROR(TEXT("Kinematic target space is not valid"))
1234   Объявляет — const FTransform KinematicTargetSimSpaceTM = ConvertComponentSpaceTransformToSimSpace( SolverComponent.SolverSettings, KinematicTargetCS);
1236   Вызывает Record.ActorHandle->SetKinematicTarget(KinematicTargetSimSpaceTM)
1238 Иначе
1241   Объявляет — const FRigPhysicsDynamics& Dynamics = PhysicsBodyComponent.Dynamics;
1242   Объявляет — const float DampingScale = Dynamics.bScaleDampingByInverseMass ? static_cast<float>(Record.ActorHandle->GetInverseMass()) : 1.0f;
1245   Вызывает Record.ActorHandle->SetLinearDamping(Dynamics.LinearDamping * DampingScale)
1246   Вызывает Record.ActorHandle->SetAngularDamping(Dynamics.AngularDamping * DampingScale)
```

<a id="sym-229565"></a>

## FRigPhysicsSolver::ApplyForcesPrePhysics

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.cpp, строка 1251 · function

```
void FRigPhysicsSolver::ApplyForcesPrePhysics(const FRigVMExecuteContext & ExecuteContext,const FRigPhysicsSolverComponent & SolverComponent,const FRigBodyRecord & Record,const FRigPhysicsBodyComponent & PhysicsBodyComponent)
```

AST · строки 1251–1319

```
1257 Если (PhysicsBodyComponent.ForceAndTorques.IsEmpty() || !Record.ActorHandle || Record.ActorHandle->GetIsKinematic())
1259   Завершает вызов без значения
1262 Объявляет — ImmediatePhysics::FActorHandle& ActorHandle = *Record.ActorHandle;
1263 Объявляет — const FRigPhysicsSolverSettings& SolverSettings = SolverComponent.SolverSettings;
1265 Перебор — for (const FPhysicsControlNamedForceAndTorqueData& Data : PhysicsBodyComponent.ForceAndTorques)
1267   Объявляет — const FPhysicsControlForceAndTorqueData& ForceAndTorqueData = Data.ForceAndTorqueData;
1270   Объявляет — FVector LinearSS;
1271   Объявляет — FVector AngularSS;
1273   Объявляет — FTransform BodyTM = ActorHandle.GetWorldTransform();
1275   Выбор ветви — switch (ForceAndTorqueData.ForceAndTorqueSpace)
1277     Ветка EPhysicsControlSpace::World
1278     Ветка EPhysicsControlSpace::Component
1279       Записывает в LinearSS значение ConvertComponentSpaceVectorToSimSpace( SolverSettings, SimulationSpaceState.ComponentTM.InverseTransformVector(ForceAndTorqueData.Linear))
1281       Записывает в AngularSS значение ConvertComponentSpaceVectorToSimSpace( SolverSettings, SimulationSpaceState.ComponentTM.InverseTransformVector(ForceAndTorqueData.Angular))
1283       Выходит из ближайшего цикла или switch — break;
1284     Ветка EPhysicsControlSpace::Body
1285       Записывает в LinearSS значение BodyTM.GetRotation() * ForceAndTorqueData.Linear
1286       Записывает в AngularSS значение BodyTM.GetRotation() * ForceAndTorqueData.Angular
1287       Выходит из ближайшего цикла или switch — break;
1288     Ветка default
1289       Записывает в LinearSS значение FVector::ZeroVector
1290       Записывает в AngularSS значение FVector::ZeroVector
1291       Выходит из ближайшего цикла или switch — break;
1295   Объявляет — ImmediatePhysics_Shared::EForceType FT = ConvertForceType(ForceAndTorqueData.Type);
1296   Выбор ветви — switch (ForceAndTorqueData.LocationSpace)
1298     Ветка EPhysicsControlSpace::World
1299     Ветка EPhysicsControlSpace::Component
1301       Объявляет — FVector SimSpaceLocation = ConvertWorldPositionToSimSpaceNoScale( SolverSettings, ForceAndTorqueData.Location);
1303       Вызывает ActorHandle.AddForceAtLocation(LinearSS, SimSpaceLocation, FT)
1305       Выходит из ближайшего цикла или switch — break;
1306     Ветка EPhysicsControlSpace::Body
1308       Объявляет — FVector SimSpaceLocation = ActorHandle.GetWorldTransform().TransformPositionNoScale( ActorHandle.GetLocalCoMLocation() + ForceAndTorqueData.Location);
1310       Вызывает ActorHandle.AddForceAtLocation(LinearSS, SimSpaceLocation, FT)
1312       Выходит из ближайшего цикла или switch — break;
1313     Ветка default
1314       Выходит из ближайшего цикла или switch — break;
1317   Вызывает ActorHandle.AddTorque(AngularSS, FT)
```

<a id="sym-229566"></a>

## FRigPhysicsSolver::UpdateJointPrePhysics

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.cpp, строка 1322 · function

```
void FRigPhysicsSolver::UpdateJointPrePhysics(const URigHierarchy & Hierarchy,FRigJointRecord & Record,const FRigPhysicsJointComponent & PhysicsJointComponent,const float DeltaTime)
```

AST · строки 1322–1463

```
1329 Если (!Record.JointHandle)
1331   Завершает вызов без значения
1333 Если (Chaos::FPBDJointConstraintHandle* Constraint = Record.JointHandle->GetConstraint())
1335   Объявляет — const FRigComponentKey ComponentKey = PhysicsJointComponent.GetKey();
1338   Объявляет — const FRigPhysicsJointData& JointData = PhysicsJointComponent.JointData;
1339   Объявляет — const FRigPhysicsDriveData& DriveData = PhysicsJointComponent.DriveData;
1341   Если (PhysicsJointComponent.DirtyFlags != ERigPhysicsJointComponentDirtyFlags::None)
1343     Объявляет — Chaos::FPBDJointSettings Settings = Constraint->GetSettings();
1345     Если ((PhysicsJointComponent.DirtyFlags & ERigPhysicsJointComponentDirtyFlags::Joint) != ERigPhysicsJointComponentDirtyFlags::None)
1348       Вызывает SetPhysicsJointEnabled(*Record.JointHandle, JointData.bEnabled)
1350       Вызывает ImmediatePhysics::UpdateJointSettingsFromLinearConstraint(JointData.LinearConstraint, Settings)
1351       Вызывает ImmediatePhysics::UpdateJointSettingsFromConeConstraint(JointData.ConeConstraint, Settings)
1352       Вызывает ImmediatePhysics::UpdateJointSettingsFromTwistConstraint(JointData.TwistConstraint, Settings)
1355     Если ((PhysicsJointComponent.DirtyFlags & ERigPhysicsJointComponentDirtyFlags::Drive) != ERigPhysicsJointComponentDirtyFlags::None)
1358       Вызывает ImmediatePhysics::UpdateJointSettingsFromLinearDriveConstraint(DriveData.LinearDriveConstraint, Settings)
1359       Вызывает ImmediatePhysics::UpdateJointSettingsFromAngularDriveConstraint(DriveData.AngularDriveConstraint, Settings)
1362     Вызывает Constraint->SetSettings(Settings)
1364     Записывает в PhysicsJointComponent.DirtyFlags значение ERigPhysicsJointComponentDirtyFlags::None
1367   Объявляет — const Chaos::FPBDJointSettings& Settings = Constraint->GetSettings();
1370   Если (JointData.bEnabled && ( Settings.AngularDriveStiffness.SquaredLength() > 0.0f || Settings.AngularDriveDamping.SquaredLength() > 0.0f || Settings.LinearDriveStiffness.SquaredLength() > 0.0f || Settings.LinearDriveDamping.SquaredLength() > 0.0f))
1380     Объявляет — float TargetVelocityMultiplier = 1.0f;
1382     Объявляет — FRigElementKey ChildSourceKey;
1383     Если (const FRigPhysicsBodyComponent* ChildPhysicsBodyComponent = GetPhysicsBody(Hierarchy, Record.CachedChildBodyComponent))
1386       Записывает в ChildSourceKey значение ChildPhysicsBodyComponent->BodySolverSettings.SourceBone
1387       Если (!ChildSourceKey.IsValid())
1389         Записывает в ChildSourceKey значение ComponentKey.ElementKey
1391       Записывает в TargetVelocityMultiplier значение DriveData.SkeletalAnimationVelocityMultiplier
1394     Объявляет — FTransform DriveTargetTM;
1395     Если (DriveData.bUseSkeletalAnimation)
1397       Объявляет — FRigElementKey ParentSourceKey;
1398       Если (const FRigPhysicsBodyComponent* ParentPhysicsBodyComponent = GetPhysicsBody(Hierarchy, Record.CachedParentBodyComponent))
1401         Записывает в ParentSourceKey значение ParentPhysicsBodyComponent->BodySolverSettings.SourceBone
1402         Если (!ParentSourceKey.IsValid())
1404           Записывает в ParentSourceKey значение Record.CachedParentBodyComponent.GetElementKey()
1408       Если (!ChildSourceKey.IsValid() || !ParentSourceKey.IsValid())
1410         Завершает вызов без значения
1418       Объявляет — const FTransform ChildTM(Hierarchy.GetGlobalTransform(ChildSourceKey));
1419       Объявляет — const FTransform ParentTM(Hierarchy.GetGlobalTransform(ParentSourceKey));
1421       Объявляет — const FTransform ComponentSpaceParentFrameTM = Settings.ConnectorTransforms[ConstraintParentIndex] * ParentTM;
1423       Объявляет — const FTransform ComponentSpaceChildFrameTM = Settings.ConnectorTransforms[ConstraintChildIndex] * ChildTM;
1426       Записывает в DriveTargetTM значение ComponentSpaceChildFrameTM.GetRelativeTransform(ComponentSpaceParentFrameTM)
1430     Записывает в DriveTargetTM значение FTransform( DriveData.AngularDriveConstraint.OrientationTarget.Quaternion(), DriveData.LinearDriveConstraint.PositionTarget) * DriveTargetTM
1434     Вызывает Constraint->SetLinearDrivePositionTarget(DriveTargetTM.GetTranslation())
1435     Вызывает Constraint->SetAngularDrivePositionTarget(DriveTargetTM.GetRotation())
1437     Если (Record.PreviousDriveTargetUpdateCounter + 1 == UpdateCounter && TargetVelocityMultiplier > 0.0f)
1439       Если (DeltaTime > SMALL_NUMBER)
1441         Объявляет — const FTransform DriveTargetTMDelta = Record.PreviousDriveTargetTM.GetRelativeTransformReverse(DriveTargetTM);
1443         Объявляет — const FVector Velocity = DriveTargetTMDelta.GetTranslation() / DeltaTime;
1444         Объявляет — const FVector AngularVelocity = DriveTargetTMDelta.GetRotation().GetShortestArcWith( FQuat::Identity).ToRotationVector() / DeltaTime;
1447         Если (!Velocity.ContainsNaN() && !AngularVelocity.ContainsNaN())
1449           Вызывает Constraint->SetLinearDriveVelocityTarget(Velocity * TargetVelocityMultiplier)
1450           Вызывает Constraint->SetAngularDriveVelocityTarget(AngularVelocity * TargetVelocityMultiplier)
1454     Иначе
1456       Вызывает Constraint->SetLinearDriveVelocityTarget(Chaos::FVec3(0))
1457       Вызывает Constraint->SetAngularDriveVelocityTarget(Chaos::FVec3(0))
1459     Записывает в Record.PreviousDriveTargetUpdateCounter значение UpdateCounter
1460     Записывает в Record.PreviousDriveTargetTM значение DriveTargetTM
```

<a id="sym-229567"></a>

## CalculateTargetTM

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.cpp, строка 1466 · function

```
FTransform CalculateTargetTM(const URigHierarchy & Hierarchy,const Chaos::FPBDJointSettings & JointSettings,FRigControlRecord & Record)
```

AST · строки 1466–1484

```
1471 Объявляет — const FTransform ChildTM = Record.CachedChildBodyComponent.GetComponentKey().IsValid() ? GetGlobalTransform(Hierarchy, Record.CachedChildBodyComponent) : FTransform();
1474 Объявляет — const FTransform ChildTargetTM = JointSettings.ConnectorTransforms[ConstraintChildIndex] * ChildTM;
1476 Если (Record.CachedParentBodyComponent.GetComponentKey().IsValid())
1478   Объявляет — const FTransform ParentTM( GetGlobalTransform(Hierarchy, Record.CachedParentBodyComponent));
1480   Объявляет — const FTransform ParentTargetTM = JointSettings.ConnectorTransforms[ConstraintParentIndex] * ParentTM;
1481   Возвращает ChildTargetTM.GetRelativeTransform(ParentTargetTM)
1483 Возвращает ChildTargetTM
```

<a id="sym-229568"></a>

## FRigPhysicsSolver::CheckForResetsPrePhysics

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.cpp, строка 1487 · function

```
void FRigPhysicsSolver::CheckForResetsPrePhysics(const URigHierarchy & Hierarchy,FRigPhysicsSolverComponent & SolverComponent,const float DeltaTime)
```

AST с фрагментами · строки 1487–1545

```
1490 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
1491 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RigPhysics_CheckForResetsPrePhysics)
1493 Объявляет — const FRigPhysicsSolverSettings& SolverSettings = SolverComponent.SolverSettings;
1495 Объявляет — double SpeedThresholdForResetSquared = SolverSettings.bResetFromKinematicSpeed ? FMath::Square(SolverSettings.KinematicSpeedThresholdForReset) : TNumericLimits<double>::Max();
1498 Объявляет — double AccelerationThresholdForResetSquared = SolverSettings.bResetFromKinematicAcceleration ? FMath::Square(SolverSettings.KinematicAccelerationThresholdForReset) : TNumericLimits<double>::Max();
1501 Если (SpeedThresholdForResetSquared == TNumericLimits<double>::Max() && AccelerationThresholdForResetSquared == TNumericLimits<double>::Max())
1504   Завершает вызов без значения
1507 Объявляет — double HighestSpeedSq = -1.0;
1508 Объявляет — double HighestAccelerationSq = -1.0;
1510 Перебор — for (TPair<FRigComponentKey, FRigBodyRecord>& BodyRecordPair : BodyRecords)
1512   Объявляет — FRigBodyRecord& Record = BodyRecordPair.Value;
1514   Если (Record.ActorHandle && Record.ActorHandle->GetIsKinematic())
1516     Если (const FRigPhysicsBodyComponent* PhysicsBodyComponent = GetPhysicsBody(Hierarchy, Record.CachedPhysicsBodyComponent))
1519       Если (PhysicsBodyComponent->BodySolverSettings.bIncludeInChecksForReset)
1521         Объявляет — const FVector Velocity = Record.SourceComponentSpaceVelocity;
1522         Объявляет — const FVector Acceleration = DeltaTime > SMALL_NUMBER && (UpdateCounter == PreviousUpdateCounter + 1) ? (Record.SourceComponentSpaceVelocity - Record.PrevSourceComponentSpaceVelocity) / DeltaTime : FVector::ZeroVector;
1527         Записывает в HighestSpeedSq значение FMath::Max(HighestSpeedSq, Velocity.SquaredLength())
1528         Записывает в HighestAccelerationSq значение FMath::Max(HighestAccelerationSq, Acceleration.SquaredLength())
1533 Если (HighestSpeedSq > SpeedThresholdForResetSquared || HighestAccelerationSq > AccelerationThresholdForResetSquared)
1535   Если (HighestSpeedSq > SpeedThresholdForResetSquared)
1537     Вызывает UE_LOGF(LogRigPhysics, Log, "Speed %f triggered reset", FMath::Sqrt(HighestSpeedSq))
1539   Если (HighestAccelerationSq > AccelerationThresholdForResetSquared)
1541     Вызывает UE_LOGF(LogRigPhysics, Log, "Acceleration %f triggered reset", FMath::Sqrt(HighestAccelerationSq))
1543   Записывает в SolverComponent.TrackInputCounter значение FMath::Max(SolverComponent.TrackInputCounter, 3)
```

<a id="sym-229569"></a>

## FRigPhysicsSolver::UpdatePrePhysics

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.cpp, строка 1548 · function

```
void FRigPhysicsSolver::UpdatePrePhysics(const FRigVMExecuteContext & ExecuteContext,const URigHierarchy & Hierarchy,FRigPhysicsSolverComponent & SolverComponent,const float DeltaTime)
```

AST с фрагментами · строки 1548–1650

```
1554 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
1555 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RigPhysics_UpdatePrePhysics)
1557 Если (!Simulation.IsValid())
1559   Завершает вызов без значения
1562 Если (CollisionActorHandle)
1564   Объявляет — FTransform BodyRelSimSpaceTM = ConvertCollisionSpaceTransformToSimSpace( SolverComponent.SolverSettings, FTransform());
1566   Вызывает CollisionActorHandle->SetKinematicTarget(BodyRelSimSpaceTM)
1569 Вызывает UpdateBodyRecordsPrePhysics(Hierarchy, SolverComponent, DeltaTime)
1571 Если (bNeedToResetPose)
1578   Вызывает ResetPoseFromAnimation(SolverComponent, /*bUseSourceVelocity=*/false)
1579   Записывает в SolverComponent.TrackInputCounter значение FMath::Max(SolverComponent.TrackInputCounter, 3)
1580   Записывает в bNeedToResetPose значение false
1583 Вызывает CheckForResetsPrePhysics(Hierarchy, SolverComponent, DeltaTime)
1585 Если (SolverComponent.TrackInputCounter > 0)
1587   Вызывает UE_LOGF(LogRigPhysics, Log, "Forcing tracking (counter = %d) of input", SolverComponent.TrackInputCounter)
1592 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
1593 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RigPhysics_UpdateBodiesPrePhysics)
1594 Перебор — for (TPair<FRigComponentKey, FRigBodyRecord>& BodyRecordPair : BodyRecords)
1596   Объявляет — FRigBodyRecord& Record = BodyRecordPair.Value;
1597   Если (const FRigPhysicsBodyComponent* PhysicsBodyComponent = GetPhysicsBody(Hierarchy, Record.CachedPhysicsBodyComponent))
1600     Вызывает UpdateBodyPrePhysics(ExecuteContext, SolverComponent, Record, *PhysicsBodyComponent)
1606 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
1607 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RigPhysics_UpdateJointsPrePhysics)
1608 Перебор — for (TPair<FRigComponentKey, FRigJointRecord>& JointRecordPair : JointRecords)
1610   Объявляет — FRigJointRecord& JointRecord = JointRecordPair.Value;
1612   Если (const FRigPhysicsJointComponent* JointComponent = GetPhysicsJoint(Hierarchy, JointRecord.CachedPhysicsJointComponent))
1615     Вызывает UpdateJointPrePhysics(Hierarchy, JointRecord, *JointComponent, DeltaTime)
1621 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
1622 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RigPhysics_UpdateControlsPrePhysics)
1623 Перебор — for (TPair<FRigComponentKey, FRigControlRecord>& ControlRecordPair : ControlRecords)
1625   Объявляет — FRigControlRecord& ControlRecord = ControlRecordPair.Value;
1627   Если (const FRigPhysicsControlComponent* ControlComponent = GetPhysicsControl(Hierarchy, ControlRecord.CachedPhysicsControlComponent))
1630     Вызывает UpdateControlPrePhysics(ControlRecord, *ControlComponent, SolverComponent, Hierarchy, DeltaTime)
1636 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
1637 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RigPhysics_ApplyForcesPrePhysics)
1638 Перебор — for (TPair<FRigComponentKey, FRigBodyRecord>& BodyRecordPair : BodyRecords)
1640   Объявляет — FRigBodyRecord& Record = BodyRecordPair.Value;
1642   Если (const FRigPhysicsBodyComponent* PhysicsBodyComponent = GetPhysicsBody(Hierarchy, Record.CachedPhysicsBodyComponent))
1645     Вызывает ApplyForcesPrePhysics(ExecuteContext, SolverComponent, Record, *PhysicsBodyComponent)
```

<a id="sym-229570"></a>

## FRigPhysicsSolver::UpdateControlPrePhysics

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.cpp, строка 1653 · function

```
void FRigPhysicsSolver::UpdateControlPrePhysics(FRigControlRecord & ControlRecord,const FRigPhysicsControlComponent & ControlComponent,const FRigPhysicsSolverComponent & SolverComponent,const URigHierarchy & Hierarchy,const float DeltaTime)
```

AST · строки 1653–1794

```
1660 Объявляет — const FRigPhysicsSolverSettings& SolverSettings = SolverComponent.SolverSettings;
1662 Объявляет — ImmediatePhysics::FJointHandle* JointHandle = ControlRecord.JointHandle;
1663 Если (!JointHandle)
1665   Завершает вызов без значения
1667 Объявляет — Chaos::FPBDJointConstraintHandle* Constraint = JointHandle->GetConstraint();
1668 Если (!Constraint)
1670   Завершает вызов без значения
1673 Если (!ControlComponent.ControlData.bEnabled)
1675   Вызывает SetPhysicsJointEnabled(*JointHandle, false)
1676   Завершает вызов без значения
1679 Объявляет — float ThisDeltaTime = DeltaTime;
1681 Если (ControlRecord.PreviousTargetUpdateCounter + 1 != UpdateCounter)
1686   Записывает в ThisDeltaTime значение 0.0f
1689 Если ((ControlComponent.DirtyFlags & ERigPhysicsControlComponentDirtyFlags::Data) != ERigPhysicsControlComponentDirtyFlags::None)
1692   Вызывает Constraint->SetCollisionEnabled(!ControlComponent.ControlData.bDisableCollision)
1693   Вызывает Constraint->SetParentInvMassScale(ControlComponent.ControlData.bOnlyControlChildObject ? 0 : 1)
1699 Объявляет — const ImmediatePhysics::FActorHandle* ChildActorHandle = JointHandle->GetActorHandles()[ConstraintChildIndex];
1700 Объявляет — const ImmediatePhysics::FActorHandle* ParentActorHandle = JointHandle->GetActorHandles()[ConstraintParentIndex];
1701 Если (!ChildActorHandle || !ParentActorHandle)
1703   Завершает вызов без значения
1706 Объявляет — const Chaos::FPBDJointSettings& JointSettings = Constraint->GetSettings();
1709 Если ((ControlComponent.DirtyFlags & ERigPhysicsControlComponentDirtyFlags::Data) != ERigPhysicsControlComponentDirtyFlags::None)
1712   Обновляет ControlComponent.DirtyFlags операцией &= с ~ERigPhysicsControlComponentDirtyFlags::Data
1713   Если (!UpdateDriveSpringDamperSettings( *JointHandle, JointSettings, ControlComponent.ControlData, ControlComponent.ControlMultiplier))
1716     Записывает в ControlRecord.bCachedHasStrengthOrDamping значение false
1717     Завершает вызов без значения
1719   Иначе
1721     Записывает в ControlRecord.bCachedHasStrengthOrDamping значение true
1724 Иначе
1726   Если (!ControlRecord.bCachedHasStrengthOrDamping)
1728     Завершает вызов без значения
1738 Если (!ChildActorHandle->GetIsKinematic())
1741   Вызывает Constraint->SetChildConnectorLocation( ControlComponent.ControlData.GetControlPoint(ChildActorHandle))
1745 Объявляет — FTransform TargetTM( ControlComponent.ControlTarget.TargetOrientation, ControlComponent.ControlTarget.TargetPosition);
1749 Если (ControlComponent.ControlData.bUseSkeletalAnimation)
1751   Объявляет — const FTransform ComponentSpaceAnimTargetTM = CalculateTargetTM(Hierarchy, JointSettings, ControlRecord);
1752   Объявляет — const FTransform SimSpaceAnimTargetTM = ConvertComponentSpaceTransformToSimSpace( SolverSettings, ComponentSpaceAnimTargetTM);
1754   Записывает в TargetTM значение TargetTM * SimSpaceAnimTargetTM
1756 Иначе
1758   Записывает в TargetTM значение ConvertComponentSpaceTransformToSimSpace(SolverSettings, TargetTM)
1761 Вызывает Constraint->SetLinearDrivePositionTarget(TargetTM.GetTranslation())
1762 Вызывает Constraint->SetAngularDrivePositionTarget(TargetTM.GetRotation())
1764 Если ((ThisDeltaTime * ControlComponent.ControlData.LinearTargetVelocityMultiplier) != 0)
1766   Объявляет — const FVector Velocity = UE::PhysicsControl::CalculateLinearVelocity( ControlRecord.PreviousTargetTM.GetTranslation(), TargetTM.GetTranslation(), ThisDeltaTime);
1768   Вызывает Constraint->SetLinearDriveVelocityTarget( Velocity * ControlComponent.ControlData.LinearTargetVelocityMultiplier)
1771 Иначе
1773   Вызывает Constraint->SetLinearDriveVelocityTarget(Chaos::FVec3(0))
1776 Если ((ThisDeltaTime * ControlComponent.ControlData.AngularTargetVelocityMultiplier) != 0)
1778   Объявляет — const FQuat Q = TargetTM.GetRotation();
1779   Объявляет — const FQuat PrevQ = ControlRecord.PreviousTargetTM.GetRotation();
1780   Объявляет — const FVector AngularVelocity = UE::PhysicsControl::CalculateAngularVelocity(PrevQ, Q, ThisDeltaTime);
1781   Вызывает Constraint->SetAngularDriveVelocityTarget( AngularVelocity * ControlComponent.ControlData.AngularTargetVelocityMultiplier)
1784 Иначе
1786   Вызывает Constraint->SetAngularDriveVelocityTarget(Chaos::FVec3(0))
1790 Обновляет ControlComponent.DirtyFlags операцией &= с ~ERigPhysicsControlComponentDirtyFlags::Target
1792 Записывает в ControlRecord.PreviousTargetTM значение TargetTM
1793 Записывает в ControlRecord.PreviousTargetUpdateCounter значение UpdateCounter
```

<a id="sym-229571"></a>

## FRigPhysicsSolver::UpdatePostPhysics

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.cpp, строка 1799 · function

```
void FRigPhysicsSolver::UpdatePostPhysics(URigHierarchy & Hierarchy,FRigPhysicsSolverComponent & SolverComponent,const float Alpha,const float DeltaTime,const bool bUsingFixedStep)
```

AST с фрагментами · строки 1799–1959

```
1806 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
1807 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RigPhysics_UpdatePostPhysics)
1811 Вызывает check(Alpha > 0.0f)
1813 Объявляет — const FRigPhysicsSolverSettings& SolverSettings = SolverComponent.SolverSettings;
1814 Объявляет — bool bGotInvalidSimulationData = false;
1816 Объявляет — double PositionThresholdForResetSquared = SolverSettings.bResetFromPosition ? FMath::Square(SolverSettings.PositionThresholdForReset) : TNumericLimits<double>::Max();
1818 Объявляет — double HighestPosition = -1.0;
1821 Перебор — for (const FRigComponentKey& ComponentKey : SortedBodyComponentKeys)
1823   Объявляет — FRigBodyRecord& Record = *BodyRecords.Find(ComponentKey);
1825   Если (Record.ActorHandle && Record.TargetElementKey.IsValid())
1828     Объявляет — FTransform SimSpaceTM = Record.ActorHandle->GetWorldTransform();
1829     Объявляет — double DistSq = SimSpaceTM.GetTranslation().SquaredLength();
1830     Если (!SimSpaceTM.IsValid() || DistSq > PositionThresholdForResetSquared)
1832       Записывает в HighestPosition значение FMath::Max(HighestPosition, FMath::Sqrt(DistSq))
1833       Записывает в bGotInvalidSimulationData значение true
1839     Записывает в Record.FinalComponentSpaceTM значение ConvertSimSpaceTransformToComponentSpace(SolverSettings, SimSpaceTM)
1841     Если (FRigPhysicsBodyComponent* PhysicsBodyComponent = GetPhysicsBody(Hierarchy, Record.CachedPhysicsBodyComponent))
1844       Вызывает PhysicsBodyComponent->ForceAndTorques.Empty()
1845       Записывает в Record.PhysicsBlendWeight значение PhysicsBodyComponent->BodyData.PhysicsBlendWeight
1846       Вызывает SetPhysicsBodyComponentState(SolverSettings, Record, *PhysicsBodyComponent)
1851 Если (bGotInvalidSimulationData)
1853   Если (HighestPosition > 0)
1855     Вызывает UE_LOGF(LogRigPhysics, Log, "Position %f triggered teleport - resetting pose", HighestPosition)
1859   Обновляет UpdateCounter операцией += с 1
1862   Записывает в SolverComponent.TrackInputCounter значение FMath::Max(SolverComponent.TrackInputCounter, 3)
1866   Вызывает UE_LOGF(LogRigPhysics, Log, "Resetting state to input pose")
1867   Перебор — for (TPair<FRigComponentKey, FRigBodyRecord>& BodyRecordPair : BodyRecords)
1869     Объявляет — const FRigComponentKey& ComponentKey = BodyRecordPair.Key;
1870     Объявляет — FRigBodyRecord& Record = BodyRecordPair.Value;
1872     Если (const FRigPhysicsBodyComponent* PhysicsBodyComponent = GetPhysicsBody(Hierarchy, Record.CachedPhysicsBodyComponent))
1875       Если (Record.ActorHandle && !Record.ActorHandle->GetIsKinematic())
1878         Объявляет — FRigElementKey SourceKey = PhysicsBodyComponent->BodySolverSettings.SourceBone;
1879         Если (!SourceKey.IsValid())
1881           Записывает в SourceKey значение ComponentKey.ElementKey
1883         Если (SourceKey.IsValid())
1885           Объявляет — const FTransform SourceSimulationSpaceTM = ConvertComponentSpaceTransformToSimSpace(SolverSettings, Record.SourceComponentSpaceTM);
1887           Вызывает Record.ActorHandle->SetWorldTransform(SourceSimulationSpaceTM)
1889         Вызывает Record.ActorHandle->SetLinearVelocity(FVector::ZeroVector)
1890         Вызывает Record.ActorHandle->SetAngularVelocity(FVector::ZeroVector)
1895 Иначе
1898   Перебор — for (const FRigComponentKey& ComponentKey : SortedBodyComponentKeys)
1900     Объявляет — const FRigBodyRecord& Record = *BodyRecords.Find(ComponentKey);
1901     Если (Record.ActorHandle)
1907       Если (bUsingFixedStep && Record.ActorHandle->GetIsKinematic())
1909         Объявляет — FVector V = ConvertComponentSpaceVectorToSimSpace( SolverSettings, Record.SourceComponentSpaceVelocity);
1911         Объявляет — FVector W = ConvertComponentSpaceVectorToSimSpace( SolverSettings, Record.SourceComponentSpaceAngularVelocity);
1913         Вызывает Record.ActorHandle->SetLinearVelocity(V)
1914         Вызывает Record.ActorHandle->SetAngularVelocity(W)
1917       Если (Record.TargetElementKey.IsValid())
1935         Объявляет — const float EffectiveAlpha = Alpha * Record.PhysicsBlendWeight;
1936         Если (EffectiveAlpha >= 0.999f)
1938           Вызывает Hierarchy.SetGlobalTransform(Record.TargetElementKey, Record.FinalComponentSpaceTM, false, true)
1940         Иначе
1940           Если (EffectiveAlpha > 0.0f)
1942             Объявляет — FTransform BlendedTM = Record.FinalComponentSpaceTM;
1943             Объявляет — const FQuat BlendedQ = FQuat::Slerp( Record.SourceComponentSpaceTM.GetRotation(), Record.FinalComponentSpaceTM.GetRotation(), EffectiveAlpha);
1946             Объявляет — const FVector BlendedT = FMath::Lerp( Record.SourceComponentSpaceTM.GetTranslation(), Record.FinalComponentSpaceTM.GetTranslation(), EffectiveAlpha);
1949             Вызывает BlendedTM.SetRotation(BlendedQ)
1950             Вызывает BlendedTM.SetTranslation(BlendedT)
1951             Вызывает Hierarchy.SetGlobalTransform(Record.TargetElementKey, BlendedTM, false, true)
```

<a id="sym-229572"></a>

## FRigPhysicsSolver::StepSimulation

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.cpp, строка 1962 · function

```
void FRigPhysicsSolver::StepSimulation(const UWorld * World,const AActor * OwningActorPtr,const FRigVMExecuteContext & ExecuteContext,URigHierarchy & Hierarchy,FRigPhysicsSolverComponent & SolverComponent,const float DeltaTimeOverride,const float SimulationSpaceDeltaTimeOverride,const float Alpha,const bool bTrackVelocitiesDuringPassThrough)
```

AST с фрагментами · строки 1962–2163

```
1973 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
1974 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RigPhysics_StepSimulation)
1977 Операция — ++UpdateCounter
1979 Объявляет — float PhysicsDeltaTime = ExecuteContext.GetDeltaTime();
1980 Если (DeltaTimeOverride > 0.0f)
1982   Записывает в PhysicsDeltaTime значение DeltaTimeOverride
1984 Иначе
1984   Если (DeltaTimeOverride < 0.0f)
1986     Записывает в PhysicsDeltaTime значение 0.0f
1989 Объявляет — float PhysicsSimulationSpaceDeltaTime = PhysicsDeltaTime;
1990 Если (SimulationSpaceDeltaTimeOverride > 0.0f)
1992   Записывает в PhysicsSimulationSpaceDeltaTime значение SimulationSpaceDeltaTimeOverride
2000 Объявляет — const FRigPhysicsSolverSettings& SolverSettings = SolverComponent.SolverSettings;
2001 Объявляет — const double CurrentAbsoluteTime = ExecuteContext.GetAbsoluteTime();
2002 Объявляет — const double PreviousAbsoluteTime = LastEvaluationAbsoluteTime;
2003 Записывает в LastEvaluationAbsoluteTime значение CurrentAbsoluteTime
2005 Если (SolverSettings.bResetFromEvaluationInterval && PreviousAbsoluteTime >= 0.0)
2007   Объявляет — const double Interval = CurrentAbsoluteTime - PreviousAbsoluteTime;
2009   Объявляет — double constexpr DeltaTimeMargin = 0.01;
2010   Если (Interval > SolverSettings.EvaluationIntervalThresholdForReset && Interval > (PhysicsDeltaTime + DeltaTimeMargin))
2013     Вызывает UE_LOGF(LogRigPhysics, Log, "Evaluation interval %f triggered reset", Interval)
2014     Записывает в SolverComponent.TrackInputCounter значение FMath::Max(SolverComponent.TrackInputCounter, 3)
2020 Объявляет — UE::TScopeLock<FTransactionallySafeCriticalSection> Lock(*SimulationMutex.Get());
2023 Если (Alpha <= 0.0f)
2025   Если (bTrackVelocitiesDuringPassThrough && PhysicsDeltaTime > 0.0f)
2032     Записывает в SimulationSpaceData значение UpdateSimulationSpaceStateAndCalculateData( ExecuteContext, Hierarchy, SolverComponent, PhysicsSimulationSpaceDeltaTime, ExecuteContext.GetAbsoluteTime())
2035     Вызывает Instantiate(ExecuteContext, Hierarchy, SolverComponent)
2036     Если (Simulation)
2038       Вызывает UpdateBodyRecordsPrePhysics(Hierarchy, SolverComponent, PhysicsDeltaTime)
2039       Вызывает ResetPoseFromAnimation(SolverComponent, /*bUseSourceVelocity=*/true)
2043       Записывает в PreviousUpdateCounter значение UpdateCounter
2044       Записывает в bNeedToResetPose значение false
2047   Иначе
2047     Если (!bNeedToInstantiate)
2052       Записывает в bNeedToResetPose значение true
2057   Вызывает ClearBodyForceAndTorques(Hierarchy)
2058   Завершает вызов без значения
2062 Записывает в SimulationSpaceData значение UpdateSimulationSpaceStateAndCalculateData( ExecuteContext, Hierarchy, SolverComponent, PhysicsSimulationSpaceDeltaTime, ExecuteContext.GetAbsoluteTime())
2068 Вызывает Instantiate(ExecuteContext, Hierarchy, SolverComponent)
2070 Если (!Simulation)
2072   Завершает вызов без значения
2075 Объявляет — const FRigPhysicsSolverSettings& SolverSettings = SolverComponent.SolverSettings;
2076 Объявляет — const FRigPhysicsSimulationSpaceMotion& SpaceMotion = SolverComponent.SpaceMotion;
2078 Объявляет — float FixedTimeStep = CVarControlRigPhysicsFixedTimeStepOverride.GetValueOnAnyThread() < 0 ? SolverSettings.FixedTimeStep : CVarControlRigPhysicsFixedTimeStepOverride.GetValueOnAnyThread();
2080 Объявляет — int MaxTimeSteps = CVarControlRigPhysicsMaxTimeStepsOverride.GetValueOnAnyThread() < 0 ? SolverSettings.MaxTimeSteps : CVarControlRigPhysicsMaxTimeStepsOverride.GetValueOnAnyThread();
2082 Объявляет — float MaxDeltaTime = CVarControlRigPhysicsMaxDeltaTimeOverride.GetValueOnAnyThread() < 0 ? SolverSettings.MaxDeltaTime : CVarControlRigPhysicsMaxDeltaTimeOverride.GetValueOnAnyThread();
2086 Вызывает Simulation->SetSolverSettings( FixedTimeStep, SolverSettings.CollisionBoundsExpansion, SolverSettings.MaxDepenetrationVelocity, SolverSettings.bUseLinearJointSolver, SolverSettings.PositionIterations, SolverSettings.VelocityIterations, SolverSettings.ProjectionIterations, SolverSettings.bUseManifolds)
2096 Вызывает Simulation->SetUseMinStepTime(false)
2097 Вызывает Simulation->SetUseFixedStepTolerance(false)
2099 Объявляет — Chaos::FCollisionDetectorSettings CollisionDetectorSettings = Simulation->GetCollisionDetectorSettings();
2100 Записывает в CollisionDetectorSettings.BoundsVelocityInflation значение SolverSettings.BoundsVelocityMultiplier
2101 Записывает в CollisionDetectorSettings.MaxVelocityBoundsExpansion значение SolverSettings.MaxVelocityBoundsExpansion
2102 Записывает в CollisionDetectorSettings.bAllowCCD значение SolverSettings.bAllowCCD
2103 Вызывает Simulation->SetCollisionDetectorSettings(CollisionDetectorSettings)
2106 Вызывает Simulation->SetMaxNumRollingAverageStepTimes(SolverSettings.MaxNumRollingAverageStepTimes)
2109 Записывает в ChaosJointSolverSettings.bSolvePositionLast значение SolverSettings.bSolveJointPositionsLast
2110 Записывает в ChaosJointSolverSettings.bSortEnabled значение true
2113 Объявляет — Chaos::FSimulationSpaceSettings ChaosSimulationSpaceSettings = Simulation->GetSimulationSpaceSettings();
2114 Записывает в ChaosSimulationSpaceSettings.bEnabled значение (SpaceMotion.InertialForces.Amount > 0.0f)
2115 Записывает в ChaosSimulationSpaceSettings.ExternalLinearEtherDrag значение SpaceMotion.Drag.ExternalLinearDrag
2116 Записывает в ChaosSimulationSpaceSettings.LinearVelocityAlpha значение SpaceMotion.Drag.LinearDragMultiplier
2117 Записывает в ChaosSimulationSpaceSettings.AngularVelocityAlpha значение SpaceMotion.Drag.AngularDragMultiplier
2118 Записывает в ChaosSimulationSpaceSettings.LinearAccelerationAlpha значение SpaceMotion.InertialForces.LinearEulerAmount
2119 Записывает в ChaosSimulationSpaceSettings.EulerAlpha значение SpaceMotion.InertialForces.AngularEulerAmount
2120 Записывает в ChaosSimulationSpaceSettings.CentrifugalAlpha значение SpaceMotion.InertialForces.CentrifugalAmount
2121 Записывает в ChaosSimulationSpaceSettings.CoriolisAlpha значение SpaceMotion.InertialForces.CoriolisAmount
2122 Вызывает Simulation->SetSimulationSpaceSettings(ChaosSimulationSpaceSettings)
2123 Вызывает Simulation->UpdateSimulationSpace( SimulationSpaceState.SimulationSpaceTM, SpaceMotion.InertialForces.Amount * SimulationSpaceData.LinearVelocity, SpaceMotion.InertialForces.Amount * SimulationSpaceData.AngularVelocity, SpaceMotion.InertialForces.Amount * SimulationSpaceData.LinearAcceleration, SpaceMotion.InertialForces.Amount * SimulationSpaceData.AngularAcceleration)
2130 Вызывает UpdateWorldObjectsPrePhysics(SolverSettings)
2138 Если (PhysicsDeltaTime > 0.0f)
2140   Вызывает UpdatePrePhysics(ExecuteContext, Hierarchy, SolverComponent, PhysicsDeltaTime)
2142   Вызывает Simulation->Simulate( PhysicsDeltaTime, MaxDeltaTime, MaxTimeSteps, SimulationSpaceData.Gravity, &ChaosJointSolverSettings)
2146   Записывает в PreviousUpdateCounter значение UpdateCounter
2150 Вызывает UpdatePostPhysics(Hierarchy, SolverComponent, FMath::Clamp(Alpha, 0.0f, 1.0f), PhysicsDeltaTime, FixedTimeStep > 0)
2157 Вызывает UpdateWorldObjectsPostPhysics(World, SolverSettings, OwningActorPtr)
2159 Если (SolverComponent.TrackInputCounter > 0)
2161   Операция — --SolverComponent.TrackInputCounter
```

<a id="sym-229573"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.h, строка 32 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogRigPhysics,Warning,Warning)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-229574"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.h, строка 34 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogRigPhysics,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-229575"></a>

## FRigPhysicsIgnorePair::FRigPhysicsIgnorePair

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.h, строка 42 · function

```
FRigPhysicsIgnorePair::FRigPhysicsIgnorePair(const FRigComponentKey & InA,const FRigComponentKey & InB)
```

AST · строки 42–43

```
43 Инициализирует — : A(InA), B(InB)
43 Пустое тело функции.
```

<a id="sym-229576"></a>

## FRigPhysicsIgnorePair::operator ==

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.h, строка 47 · function

```
bool FRigPhysicsIgnorePair::operator ==(const FRigPhysicsIgnorePair & Other) const
```

AST · строки 47–50

```
49 Возвращает (A == Other.A && B == Other.B) || (A == Other.B && B == Other.A)
```

<a id="sym-229577"></a>

## GetTypeHash

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.h, строка 53 · function

```
uint32 GetTypeHash(const FRigPhysicsIgnorePair & Pair)
```

AST · строки 53–56

```
55 Возвращает HashCombine(GetTypeHash(FMath::Min(Pair.A, Pair.B)), GetTypeHash(FMath::Max(Pair.A, Pair.B)))
```

<a id="sym-229578"></a>

## FWorldObjectKey::FWorldObjectKey

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.h, строка 64 · function

```
FWorldObjectKey::FWorldObjectKey(uint32 InComponentId,int32 InInstanceIndex)
```

AST · строки 64–65

```
65 Инициализирует — : ComponentId(InComponentId), InstanceIndex(InInstanceIndex)
65 Пустое тело функции.
```

<a id="sym-229579"></a>

## FWorldObjectKey::operator ==

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.h, строка 70 · function

```
bool FWorldObjectKey::operator ==(const FWorldObjectKey & Other) const
```

AST · строки 70–73

```
72 Возвращает ComponentId == Other.ComponentId && InstanceIndex == Other.InstanceIndex
```

<a id="sym-229580"></a>

## GetTypeHash

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.h, строка 76 · function

```
uint32 GetTypeHash(const FWorldObjectKey & Key)
```

AST · строки 76–79

```
78 Возвращает HashCombine(Key.ComponentId, static_cast<uint32>(Key.InstanceIndex))
```

<a id="sym-229581"></a>

## RigPhysicsShouldVisualize

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.h, строка 177 · prototype

```
bool RigPhysicsShouldVisualize(const FRigPhysicsVisualizationSettings1 & VisualizationSettings)
```

[Разбор связанной реализации](symbols-0230.md#sym-229679)

Комментарий исходника

```
======================================================================================================================
True if any per-element draw would actually emit geometry, given the rig's bShow* flags AND the
per-element ControlRig.Physics.Show*Override CVars
======================================================================================================================
```

<a id="sym-229582"></a>

## FRigPhysicsSolver::FRigPhysicsSolver

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.h, строка 188 · function

```
FRigPhysicsSolver::FRigPhysicsSolver()
```

AST · строки 188–188

```
188 Пустое тело функции.
```

<a id="sym-229583"></a>

## FRigPhysicsSolver::FRigPhysicsSolver

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.h, строка 189 · prototype

```
FRigPhysicsSolver::FRigPhysicsSolver(const FRigComponentKey & SolverComponentKey)
```

[Разбор связанной реализации](symbols-0230.md#sym-229541)

<a id="sym-229584"></a>

## FRigPhysicsSolver::Instantiate

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.h, строка 192 · prototype

```
void FRigPhysicsSolver::Instantiate(const FRigVMExecuteContext & ExecuteContext,URigHierarchy & Hierarchy,const FRigPhysicsSolverComponent & SolverComponent)
```

[Разбор связанной реализации](symbols-0230.md#sym-229553)

Комментарий исходника

```
This will initialise/create the simulation and then create everything we need in it.
```

<a id="sym-229585"></a>

## FRigPhysicsSolver::StepSimulation

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.h, строка 205 · prototype

```
void FRigPhysicsSolver::StepSimulation(const UWorld * World,const AActor * OwningActorPtr,const FRigVMExecuteContext & ExecuteContext,URigHierarchy & Hierarchy,FRigPhysicsSolverComponent & SolverComponent,const float DeltaTimeOverride,const float SimulationSpaceDeltaTimeOverride,const float Alpha,const bool bTrackVelocitiesDuringPassThrough)
```

[Разбор связанной реализации](symbols-0230.md#sym-229572)

Комментарий исходника

```
Integrates the simulation forwards.
If DeltaTimeOverride is +ve, then that value is used.
If it is zero, then delta time is taken from the execute context
If it is negative, then the simulation isn't stepped.
When Alpha is <= 0 the simulation is bypassed entirely (pass-through). If
bTrackVelocitiesDuringPassThrough is true the solver still updates source bone transforms
and sim-space state each frame so velocities are valid on resume. Otherwise the resume
schedules a brief kinematic warm-up via TrackInputCounter.
```

<a id="sym-229586"></a>

## FRigPhysicsSolver::Draw

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.h, строка 217 · prototype

```
void FRigPhysicsSolver::Draw(FRigVMDrawInterface * DI,const FRigPhysicsSolverSettings & SolverSettings,const FRigPhysicsVisualizationSettings1 & VisualizationSettings,const UWorld * DebugWorld) const
```

[Разбор связанной реализации](symbols-0230.md#sym-229686)

Комментарий исходника

```
Draws shapes etc AND (potentially) enables the low-level Chaos debug draw
```

<a id="sym-229587"></a>

## FRigPhysicsSolver::GetSimulationSpaceData

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.h, строка 237 · function

```
const FSimulationSpaceData & FRigPhysicsSolver::GetSimulationSpaceData() const
```

Границы Ctags · строки 237–237

```
237 Возвращает SimulationSpaceData
```

<a id="sym-229588"></a>

## FRigPhysicsSolver::GetSolverComponentKey

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.h, строка 240 · function

```
const FRigComponentKey & FRigPhysicsSolver::GetSolverComponentKey() const
```

Границы Ctags · строки 240–240

```
240 Возвращает PhysicsSolverComponentKey
```

<a id="sym-229589"></a>

## FRigPhysicsSolver::InitialiseSimulation

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.h, строка 261 · prototype

```
void FRigPhysicsSolver::InitialiseSimulation()
```

[Разбор связанной реализации](symbols-0230.md#sym-229544)

Комментарий исходника

```
Creates the low level simulation
```

<a id="sym-229590"></a>

## FRigPhysicsSolver::InitialiseBodyRecords

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.h, строка 264 · prototype

```
void FRigPhysicsSolver::InitialiseBodyRecords(const URigHierarchy & Hierarchy,const FRigPhysicsSolverComponent & SolverComponent)
```

[Разбор связанной реализации](symbols-0230.md#sym-229547)

Комментарий исходника

```
This collects all the bodies associated with the solver and makes records for them
```

<a id="sym-229591"></a>

## FRigPhysicsSolver::InitialiseJointRecords

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.h, строка 267 · prototype

```
void FRigPhysicsSolver::InitialiseJointRecords(const URigHierarchy & Hierarchy,const FRigPhysicsSolverComponent & SolverComponent)
```

[Разбор связанной реализации](symbols-0230.md#sym-229546)

Комментарий исходника

```
This collects all the joints associated with the solver and makes records for them
```

<a id="sym-229592"></a>

## FRigPhysicsSolver::InitialiseControlRecords

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.h, строка 270 · prototype

```
void FRigPhysicsSolver::InitialiseControlRecords(const URigHierarchy & Hierarchy,const FRigPhysicsSolverComponent & SolverComponent)
```

[Разбор связанной реализации](symbols-0230.md#sym-229545)

Комментарий исходника

```
This collects all the controls associated with the solver and makes records for them
```

<a id="sym-229593"></a>

## FRigPhysicsSolver::InstantiatePhysicsBodies

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.h, строка 273 · prototype

```
void FRigPhysicsSolver::InstantiatePhysicsBodies(URigHierarchy & Hierarchy,const FRigPhysicsSolverComponent & SolverComponent,FRigPhysicsIgnorePairs & IgnorePairs)
```

[Разбор связанной реализации](symbols-0230.md#sym-229556)

Комментарий исходника

```
Creates low level bodies
```

<a id="sym-229594"></a>

## FRigPhysicsSolver::InstantiatePhysicsJoints

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.h, строка 279 · prototype

```
void FRigPhysicsSolver::InstantiatePhysicsJoints(const URigHierarchy & Hierarchy,const FRigPhysicsSolverComponent & SolverComponent,FRigPhysicsIgnorePairs & IgnorePairs)
```

[Разбор связанной реализации](symbols-0230.md#sym-229558)

Комментарий исходника

```
Creates low level physics joints
```

<a id="sym-229595"></a>

## FRigPhysicsSolver::InstantiateControls

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.h, строка 285 · prototype

```
void FRigPhysicsSolver::InstantiateControls(const URigHierarchy & Hierarchy,const FRigPhysicsSolverComponent & SolverComponent,FRigPhysicsIgnorePairs & IgnorePairs)
```

[Разбор связанной реализации](symbols-0230.md#sym-229559)

Комментарий исходника

```
Creates low level controls
```

<a id="sym-229596"></a>

## FRigPhysicsSolver::InstantiateSolverCollision

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.h, строка 291 · prototype

```
void FRigPhysicsSolver::InstantiateSolverCollision(const FRigPhysicsSolverComponent & SolverComponent,FRigPhysicsIgnorePairs & IgnorePairs)
```

[Разбор связанной реализации](symbols-0230.md#sym-229555)

Комментарий исходника

```
Creates collision shapes associated with the solver. Also applies IgnorePairs
```

<a id="sym-229597"></a>

## FRigPhysicsSolver::ShouldComponentBeInSimulation

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.h, строка 297 · prototype

```
bool FRigPhysicsSolver::ShouldComponentBeInSimulation(const URigHierarchy & Hierarchy,const FRigPhysicsSolverComponent & SolverComponent,const FRigComponentKey & ComponentKey) const
```

[Разбор связанной реализации](symbols-0230.md#sym-229542)

Комментарий исходника

```
Returns true if the component is physics, and its solver matches the/our solver component
(directly, or automatically)
```

<a id="sym-229598"></a>

## FRigPhysicsSolver::FindAncestorBodyInSimulation

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.h, строка 307 · prototype

```
FRigComponentKey FRigPhysicsSolver::FindAncestorBodyInSimulation(const URigHierarchy & Hierarchy,const FRigPhysicsSolverComponent & SolverComponent,const FRigElementKey & InChildElementKey) const
```

[Разбор связанной реализации](symbols-0230.md#sym-229543)

Комментарий исходника

```
Walks the parent-element chain starting from InChildElementKey's first parent and returns
the first component on any ancestor that ShouldComponentBeInSimulation accepts. Returns an
invalid key if no ancestor has a qualifying component. Used to auto-resolve the parent body
for joint and control components when the user left the parent key blank - physics assets
may skip bodies on intermediate joints, so we keep walking until we find one.
```

<a id="sym-229599"></a>

## FRigPhysicsSolver::CreateBody

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.h, строка 313 · prototype

```
ImmediatePhysics::FActorHandle * FRigPhysicsSolver::CreateBody(const FName BodyName,const FRigPhysicsCollision & Collision,const FRigPhysicsDynamics * Dynamics,const FPhysicsControlModifierData * BodyData,const FTransform & BodyRelSimSpaceTM) const
```

[Разбор связанной реализации](symbols-0230.md#sym-229552)

Комментарий исходника

```
Creates an actor with collision. This will be dynamic if Dynamics is valid, or otherwise kinematic
```

<a id="sym-229600"></a>

## FRigPhysicsSolver::DestroyPhysicsSimulation

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.h, строка 322 · prototype

```
void FRigPhysicsSolver::DestroyPhysicsSimulation()
```

[Разбор связанной реализации](symbols-0230.md#sym-229549)

Комментарий исходника

```
This releases the actors etc in the simulation, destroys the simulation, and resets our
internal records.
```

<a id="sym-229601"></a>

## FRigPhysicsSolver::UpdatePrePhysics

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.h, строка 324 · prototype

```
void FRigPhysicsSolver::UpdatePrePhysics(const FRigVMExecuteContext & ExecuteContext,const URigHierarchy & Hierarchy,FRigPhysicsSolverComponent & SolverComponent,const float DeltaTime)
```

[Разбор связанной реализации](symbols-0230.md#sym-229569)

<a id="sym-229602"></a>

## FRigPhysicsSolver::UpdateBodyRecordPrePhysics

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.h, строка 330 · prototype

```
void FRigPhysicsSolver::UpdateBodyRecordPrePhysics(const URigHierarchy & Hierarchy,const FRigPhysicsSolverComponent & SolverComponent,const float DeltaTime,FRigBodyRecord & Record,const FRigPhysicsBodyComponent * PhysicsComponent)
```

[Разбор связанной реализации](symbols-0230.md#sym-229560)

<a id="sym-229603"></a>

## FRigPhysicsSolver::UpdateBodyRecordsPrePhysics

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.h, строка 339 · prototype

```
void FRigPhysicsSolver::UpdateBodyRecordsPrePhysics(const URigHierarchy & Hierarchy,const FRigPhysicsSolverComponent & SolverComponent,const float DeltaTime)
```

[Разбор связанной реализации](symbols-0230.md#sym-229561)

Комментарий исходника

```
Iterates all BodyRecords and calls UpdateBodyRecordPrePhysics on each. Used by
UpdatePrePhysics and by the Alpha=0 pass-through path when velocity tracking is enabled.
```

<a id="sym-229604"></a>

## FRigPhysicsSolver::ClearBodyForceAndTorques

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.h, строка 347 · prototype

```
void FRigPhysicsSolver::ClearBodyForceAndTorques(URigHierarchy & Hierarchy)
```

[Разбор связанной реализации](symbols-0230.md#sym-229562)

Комментарий исходника

```
Drops all queued ForceAndTorques entries across all bodies. Called on pass-through frames
where ApplyForcesPrePhysics/UpdatePostPhysics won't run, so the queue cannot leak across
the pause.
```

<a id="sym-229605"></a>

## FRigPhysicsSolver::ResetPoseFromAnimation

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.h, строка 355 · prototype

```
void FRigPhysicsSolver::ResetPoseFromAnimation(const FRigPhysicsSolverComponent & SolverComponent,const bool bUseSourceVelocity)
```

[Разбор связанной реализации](symbols-0230.md#sym-229563)

Комментарий исходника

```
Snaps every dynamic actor handle to the current Record.SourceComponentSpaceTM (after
converting into simulation space). Used by the Alpha=0 pass-through path so that during
(and on resume from) pass-through, the simulation is at the input animation pose rather
than the last simulated pose. When bUseSourceVelocity is true, the actor velocities are
set from Record.SourceComponent[Angular]Velocity (tracking mode - smooth resume).
Otherwise they are zeroed (reset mode).
```

<a id="sym-229606"></a>

## FRigPhysicsSolver::UpdateBodyPrePhysics

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.h, строка 359 · prototype

```
void FRigPhysicsSolver::UpdateBodyPrePhysics(const FRigVMExecuteContext & ExecuteContext,const FRigPhysicsSolverComponent & SolverComponent,const FRigBodyRecord & Record,const FRigPhysicsBodyComponent & PhysicsComponent)
```

[Разбор связанной реализации](symbols-0230.md#sym-229564)

<a id="sym-229607"></a>

## FRigPhysicsSolver::ApplyForcesPrePhysics

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.h, строка 365 · prototype

```
void FRigPhysicsSolver::ApplyForcesPrePhysics(const FRigVMExecuteContext & ExecuteContext,const FRigPhysicsSolverComponent & SolverComponent,const FRigBodyRecord & Record,const FRigPhysicsBodyComponent & PhysicsComponent)
```

[Разбор связанной реализации](symbols-0230.md#sym-229565)

<a id="sym-229608"></a>

## FRigPhysicsSolver::UpdateJointPrePhysics

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.h, строка 371 · prototype

```
void FRigPhysicsSolver::UpdateJointPrePhysics(const URigHierarchy & Hierarchy,FRigJointRecord & JointRecord,const FRigPhysicsJointComponent & JointComponent,const float DeltaTime)
```

[Разбор связанной реализации](symbols-0230.md#sym-229566)

<a id="sym-229609"></a>

## FRigPhysicsSolver::UpdateControlPrePhysics

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.h, строка 377 · prototype

```
void FRigPhysicsSolver::UpdateControlPrePhysics(FRigControlRecord & ControlRecord,const FRigPhysicsControlComponent & ControlComponent,const FRigPhysicsSolverComponent & SolverComponent,const URigHierarchy & Hierarchy,const float DeltaTime)
```

[Разбор связанной реализации](symbols-0230.md#sym-229570)

<a id="sym-229610"></a>

## FRigPhysicsSolver::UpdatePostPhysics

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.h, строка 384 · prototype

```
void FRigPhysicsSolver::UpdatePostPhysics(URigHierarchy & Hierarchy,FRigPhysicsSolverComponent & SolverComponent,const float Alpha,const float DeltaTime,const bool bUsingFixedStep)
```

[Разбор связанной реализации](symbols-0230.md#sym-229571)

<a id="sym-229611"></a>

## FRigPhysicsSolver::UpdateWorldObjectsPrePhysics

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.h, строка 392 · prototype

```
void FRigPhysicsSolver::UpdateWorldObjectsPrePhysics(const FRigPhysicsSolverSettings & SolverSettings)
```

[Разбор связанной реализации](symbols-0230.md#sym-229689)

Комментарий исходника

```
This will walk through the WorldObjects, which should now be updated, and update the simulation
```

<a id="sym-229612"></a>

## FRigPhysicsSolver::UpdateWorldObjectsPostPhysics

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.h, строка 395 · prototype

```
void FRigPhysicsSolver::UpdateWorldObjectsPostPhysics(const UWorld * World,const FRigPhysicsSolverSettings & SolverSetting,const AActor * OwningActorPtr)
```

[Разбор связанной реализации](symbols-0230.md#sym-229690)

Комментарий исходника

```
This will trigger a game-thread update of WorldObjects, ready for the next update
```

<a id="sym-229613"></a>

## FRigPhysicsSolver::InitSimulationSpace

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.h, строка 400 · prototype

```
void FRigPhysicsSolver::InitSimulationSpace(const FTransform & ComponentToWorld,const FTransform & BoneToComponent)
```

[Разбор связанной реализации](symbols-0230.md#sym-229660)

<a id="sym-229614"></a>

## FRigPhysicsSolver::CheckForResetsPrePhysics

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.h, строка 402 · prototype

```
void FRigPhysicsSolver::CheckForResetsPrePhysics(const URigHierarchy & Hierarchy,FRigPhysicsSolverComponent & SolverComponent,const float DeltaTime)
```

[Разбор связанной реализации](symbols-0230.md#sym-229568)

<a id="sym-229615"></a>

## FRigPhysicsSolver::UpdateSimulationSpaceStateAndCalculateData

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.h, строка 406 · prototype

```
FSimulationSpaceData FRigPhysicsSolver::UpdateSimulationSpaceStateAndCalculateData(const FRigVMExecuteContext & ExecuteContext,const URigHierarchy & Hierarchy,const FRigPhysicsSolverComponent & SolverComponent,const float Dt,const double AbsoluteTime)
```

[Разбор связанной реализации](symbols-0230.md#sym-229664)

Комментарий исходника

```
AbsoluteTime is used for calculating turbulence when applying the "wind"
```

<a id="sym-229616"></a>

## FRigPhysicsSolver::GetSpaceTransform

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.h, строка 413 · prototype

```
FTransform FRigPhysicsSolver::GetSpaceTransform(ERigPhysicsSimulationSpace Space,const FTransform & ComponentTM,const FTransform & BoneTM)
```

[Разбор связанной реализации](symbols-0230.md#sym-229665)

<a id="sym-229617"></a>

## FRigPhysicsSolver::GetSimulationSpaceTransform

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.h, строка 417 · prototype

```
FTransform FRigPhysicsSolver::GetSimulationSpaceTransform(const FRigPhysicsSolverSettings & SolverSettings) const
```

[Разбор связанной реализации](symbols-0230.md#sym-229666)

Комментарий исходника

```
Returns the simulation space transform, in world space
```

<a id="sym-229618"></a>

## FRigPhysicsSolver::ConvertComponentSpaceTransformToSimSpace

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.h, строка 421 · prototype

```
FTransform FRigPhysicsSolver::ConvertComponentSpaceTransformToSimSpace(const FRigPhysicsSolverSettings & SolverSettings,const FTransform & ComponentSpaceTM) const
```

[Разбор связанной реализации](symbols-0230.md#sym-229667)

Комментарий исходника

```
Converts a transform from component space (e.g. coming from the owning control rig) into the
simulation space
```

<a id="sym-229619"></a>

## FRigPhysicsSolver::ConvertComponentSpacePositionToSimSpace

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.h, строка 425 · prototype

```
FVector FRigPhysicsSolver::ConvertComponentSpacePositionToSimSpace(const FRigPhysicsSolverSettings & SolverSettings,const FVector & ComponentSpacePosition) const
```

[Разбор связанной реализации](symbols-0230.md#sym-229668)

Комментарий исходника

```
Converts a component space position to simulation space, including translation
```

<a id="sym-229620"></a>

## FRigPhysicsSolver::ConvertComponentSpaceVectorToSimSpace

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.h, строка 429 · prototype

```
FVector FRigPhysicsSolver::ConvertComponentSpaceVectorToSimSpace(const FRigPhysicsSolverSettings & SolverSettings,const FVector & ComponentSpaceVector) const
```

[Разбор связанной реализации](symbols-0230.md#sym-229669)

Комментарий исходника

```
Converts a component space vector to simulation space, ignoring translation
```

<a id="sym-229621"></a>

## FRigPhysicsSolver::ConvertWorldTransformToSimSpace

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.h, строка 433 · prototype

```
FTransform FRigPhysicsSolver::ConvertWorldTransformToSimSpace(const FRigPhysicsSolverSettings & SolverSettings,const FTransform & WorldSpaceTM) const
```

[Разбор связанной реализации](symbols-0230.md#sym-229676)

Комментарий исходника

```
Converts a transform specified in world space to the simulation space
```

<a id="sym-229622"></a>

## FRigPhysicsSolver::ConvertWorldPositionToSimSpaceNoScale

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.h, строка 437 · prototype

```
FVector FRigPhysicsSolver::ConvertWorldPositionToSimSpaceNoScale(const FRigPhysicsSolverSettings & SolverSettings,const FVector & WorldSpacePosition) const
```

[Разбор связанной реализации](symbols-0230.md#sym-229675)

Комментарий исходника

```
Converts a position specified in world space to the simulation space
```

<a id="sym-229623"></a>

## FRigPhysicsSolver::ConvertWorldVectorToSimSpaceNoScale

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.h, строка 441 · prototype

```
FVector FRigPhysicsSolver::ConvertWorldVectorToSimSpaceNoScale(const FRigPhysicsSolverSettings & SolverSettings,const FVector & WorldSpaceVector) const
```

[Разбор связанной реализации](symbols-0230.md#sym-229674)

Комментарий исходника

```
Converts a vector specified in world space to the simulation space (e.g. converting gravity)
```

<a id="sym-229624"></a>

## FRigPhysicsSolver::ConvertSimSpaceTransformToComponentSpace

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.h, строка 446 · prototype

```
FTransform FRigPhysicsSolver::ConvertSimSpaceTransformToComponentSpace(const FRigPhysicsSolverSettings & SolverSettings,const FTransform & SimSpaceTM) const
```

[Разбор связанной реализации](symbols-0230.md#sym-229670)

Комментарий исходника

```
Converts a transform from the simulation space to component space (e.g. for writing back to
the owning control rig)
```

<a id="sym-229625"></a>

## FRigPhysicsSolver::ConvertSimSpacePositionToComponentSpace

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.h, строка 450 · prototype

```
FVector FRigPhysicsSolver::ConvertSimSpacePositionToComponentSpace(const FRigPhysicsSolverSettings & SolverSettings,const FVector & SimSpacePosition) const
```

[Разбор связанной реализации](symbols-0230.md#sym-229671)

Комментарий исходника

```
Converts a simulation space position to component space, including translation
```

<a id="sym-229626"></a>

## FRigPhysicsSolver::ConvertSimSpaceVectorToComponentSpace

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.h, строка 454 · prototype

```
FVector FRigPhysicsSolver::ConvertSimSpaceVectorToComponentSpace(const FRigPhysicsSolverSettings & SolverSettings,const FVector & SimSpaceVector) const
```

[Разбор связанной реализации](symbols-0230.md#sym-229672)

Комментарий исходника

```
Converts a simulation space vector to component space (ignoring translation)
```

<a id="sym-229627"></a>

## FRigPhysicsSolver::ConvertCollisionSpaceTransformToSimSpace

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.h, строка 458 · prototype

```
FTransform FRigPhysicsSolver::ConvertCollisionSpaceTransformToSimSpace(const FRigPhysicsSolverSettings & SolverSettings,const FTransform & TM) const
```

[Разбор связанной реализации](symbols-0230.md#sym-229677)

Комментарий исходника

```
Converts a collision space transform to simulation space
```

<a id="sym-229628"></a>

## FRigPhysicsSolver::GetActor

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.h, строка 463 · prototype

```
ImmediatePhysics::FActorHandle * FRigPhysicsSolver::GetActor(const FRigComponentKey & ComponentKey) const
```

[Разбор связанной реализации](symbols-0230.md#sym-229554)

Комментарий исходника

```
Gets the simulation actor handle for a component key. Note that the component key could be a
body or a solver component. Can return nullptr
```

<a id="sym-229629"></a>

## FRigPhysicsSolver::SetPhysicsBodyComponentState

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.h, строка 467 · prototype

```
void FRigPhysicsSolver::SetPhysicsBodyComponentState(const FRigPhysicsSolverSettings & SolverSettings,FRigBodyRecord & Record,FRigPhysicsBodyComponent & PhysicsBodyComponent) const
```

[Разбор связанной реализации](symbols-0230.md#sym-229557)

Комментарий исходника

```
Updates the PhysicsBodyComponent with the state of the rigid body from the record. Assumes
that FinalComponentSpaceTM has been set.
```

<a id="sym-229630"></a>

## FRigPhysicsSolver::FWorldObject::FWorldObject

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.h, строка 531 · function

```
FRigPhysicsSolver::FWorldObject::FWorldObject()
```

AST · строки 531–531

```
531 Инициализирует — : ActorHandle(nullptr), LastSeenUpdateCounter(0)
531 Пустое тело функции.
```

<a id="sym-229631"></a>

## FRigPhysicsSolver::FWorldObject::FWorldObject

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.h, строка 532 · function

```
FRigPhysicsSolver::FWorldObject::FWorldObject(ImmediatePhysics::FActorHandle * InActorHandle,int64 InLastSeenUpdateCounter)
```

AST · строки 532–535

```
533 Инициализирует — : ActorHandle(InActorHandle) , LastSeenUpdateCounter(InLastSeenUpdateCounter)
534 Пустое тело функции.
```

<a id="sym-229632"></a>

## FRigPhysicsSolver::FWorldObject::GetExpired

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver.h, строка 555 · function

```
bool FRigPhysicsSolver::FWorldObject::GetExpired(int64 InUpdateCounter) const
```

AST · строки 555–566

```
557 Если (LastSeenUpdateCounter != -1 && InUpdateCounter > LastSeenUpdateCounter + 1)
559   Возвращает true
561 Если (!WorldPrimitiveComponent.IsValid() || !ActorHandle)
563   Возвращает true
565 Возвращает false
```

<a id="sym-229633"></a>

## SerializeSolverComponent

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolverComponent.cpp, строка 17 · function

```
void SerializeSolverComponent(FArchive & Ar,FRigPhysicsSolverComponent & Self)
```

AST · строки 17–31

```
19 Операция — Ar << Self.SolverSettings
20 Если (Ar.CustomVer(FRigPhysicsObjectVersion::GUID) >= FRigPhysicsObjectVersion::SimulationSpaceRegrouping)
22   Операция — Ar << Self.SpaceMotion
23   Операция — Ar << Self.TeleportDetection
25 Иначе
25   Если (Ar.IsLoading())
29     Вызывает TranslateLegacyPhysicsSimulationSpaceSettings(Ar, Self.SpaceMotion, Self.TeleportDetection)
```

<a id="sym-229634"></a>

## FRigPhysicsSolverComponent::Save

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolverComponent.cpp, строка 34 · function

```
void FRigPhysicsSolverComponent::Save(FArchive & Ar)
```

AST · строки 34–41

```
36 Вызывает Ar.UsingCustomVersion(FPhysicsControlObjectVersion::GUID)
37 Вызывает Ar.UsingCustomVersion(FRigPhysicsObjectVersion::GUID)
39 Вызывает FRigBaseComponent::Save(Ar)
40 Вызывает SerializeSolverComponent(Ar, *this)
```

<a id="sym-229635"></a>

## FRigPhysicsSolverComponent::Load

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolverComponent.cpp, строка 44 · function

```
void FRigPhysicsSolverComponent::Load(FArchive & Ar)
```

AST · строки 44–48

```
46 Вызывает FRigBaseComponent::Load(Ar)
47 Вызывает SerializeSolverComponent(Ar, *this)
```

<a id="sym-229636"></a>

## FRigPhysicsSolverComponent::OnAddedToHierarchy

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolverComponent.cpp, строка 51 · function

```
void FRigPhysicsSolverComponent::OnAddedToHierarchy(URigHierarchy * InHierarchy,URigHierarchyController * InController)
```

AST · строки 51–62

```
53 Если (!IsProcedural())
57   Записывает в SolverSettings.Collision.Material.Friction значение 1.0f
58   Записывает в SolverSettings.Collision.Material.Restitution значение 1.0f
60   Вызывает InHierarchy->Notify(ERigHierarchyNotification::ComponentContentChanged, this)
```

<a id="sym-229637"></a>

## FRigPhysicsSolverComponent::GetPhysicsSolver

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolverComponent.cpp, строка 65 · function

```
FRigPhysicsSolver * FRigPhysicsSolverComponent::GetPhysicsSolver() const
```

AST · строки 65–75

```
67 Если (!PhysicsSolverPtr.IsValid())
69   Объявляет — const FRigComponentKey SolverComponentKey = GetKey();
70   Записывает в PhysicsSolverPtr значение MakeShared<FRigPhysicsSolver>(SolverComponentKey)
72 Объявляет — FRigPhysicsSolver* Result = PhysicsSolverPtr.Get();
73 Вызывает check(Result->GetSolverComponentKey() == GetKey())
74 Возвращает Result
```

<a id="sym-229638"></a>

## FRigPhysicsSolverComponent::GetIconForUI

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolverComponent.cpp, строка 79 · function

```
const FSlateIcon & FRigPhysicsSolverComponent::GetIconForUI() const
```

Границы Ctags · строки 79–84

```
81 Объявляет — static const FSlateIcon SolverIcon = FSlateIcon( FControlRigPhysicsEditorStyle::Get().GetStyleSetName(), "ControlRigPhysics.Component.Solver");
83 Возвращает SolverIcon
```

<a id="sym-229639"></a>

## FRigUnit_AddPhysicsSolver_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolverExecution.cpp, строка 33 · function

```
FRigUnit_AddPhysicsSolver_Execute()
```

AST · строки 33–63

```
35 Если (!ExecuteContext.Hierarchy)
37   Завершает вызов без значения
40 Если (ExecuteContext.GetEventName() != FRigUnit_PrepareForExecution::EventName)
42   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_ERROR(TEXT("AddPhysicsSolver can only be used during Setup"))
43   Завершает вызов без значения
46 Если (URigHierarchyController* Controller = ExecuteContext.Hierarchy->GetController())
48   Объявляет — FRigHierarchyControllerInstructionBracket InstructionBracket( Controller, ExecuteContext.GetInstructionIndex());
50   Записывает в PhysicsSolverComponentKey значение Controller->AddComponent( FRigPhysicsSolverComponent::StaticStruct(), TEXT("PhysicsSolver"), Owner)
52   Если (PhysicsSolverComponentKey.IsValid())
54     Если (FRigPhysicsSolverComponent* Component = Cast<FRigPhysicsSolverComponent>( ExecuteContext.Hierarchy->FindComponent(PhysicsSolverComponentKey)))
57       Записывает в Component->SolverSettings значение SolverSettings
58       Вызывает ConvertLegacyPhysicsSimulationSpaceSettings( SimulationSpaceSettings, Component->SpaceMotion, Component->TeleportDetection)
```

<a id="sym-229640"></a>

## FRigUnit_AddPhysicsSolver::GetUpgradeInfo

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolverExecution.cpp, строка 66 · function

```
FRigVMStructUpgradeInfo FRigUnit_AddPhysicsSolver::GetUpgradeInfo() const
```

AST · строки 66–100

```
68 Объявляет — FRigUnit_SpawnPhysicsSolver NewNode;
69 Записывает в NewNode.Owner значение Owner
70 Записывает в NewNode.SolverSettings значение SolverSettings
71 Вызывает ConvertLegacyPhysicsSimulationSpaceSettings( SimulationSpaceSettings, NewNode.SpaceMotion, NewNode.TeleportDetection)
74 Объявляет — FRigVMStructUpgradeInfo Info(*this, NewNode);
78 Вызывает Info.AddRemappedPin(TEXT("SimulationSpaceSettings.SpaceMovementAmount"), TEXT("SpaceMotion.InertialForces.Amount"))
79 Вызывает Info.AddRemappedPin(TEXT("SimulationSpaceSettings.VelocityScaleZ"), TEXT("SpaceMotion.VerticalMotionScale"))
80 Вызывает Info.AddRemappedPin(TEXT("SimulationSpaceSettings.bClampLinearVelocity"), TEXT("SpaceMotion.bClampLinearVelocity"))
81 Вызывает Info.AddRemappedPin(TEXT("SimulationSpaceSettings.MaxLinearVelocity"), TEXT("SpaceMotion.MaxLinearVelocity"))
82 Вызывает Info.AddRemappedPin(TEXT("SimulationSpaceSettings.bClampAngularVelocity"), TEXT("SpaceMotion.bClampAngularVelocity"))
83 Вызывает Info.AddRemappedPin(TEXT("SimulationSpaceSettings.MaxAngularVelocity"), TEXT("SpaceMotion.MaxAngularVelocity"))
84 Вызывает Info.AddRemappedPin(TEXT("SimulationSpaceSettings.bClampLinearAcceleration"), TEXT("SpaceMotion.bClampLinearAcceleration"))
85 Вызывает Info.AddRemappedPin(TEXT("SimulationSpaceSettings.MaxLinearAcceleration"), TEXT("SpaceMotion.MaxLinearAcceleration"))
86 Вызывает Info.AddRemappedPin(TEXT("SimulationSpaceSettings.bClampAngularAcceleration"), TEXT("SpaceMotion.bClampAngularAcceleration"))
87 Вызывает Info.AddRemappedPin(TEXT("SimulationSpaceSettings.MaxAngularAcceleration"), TEXT("SpaceMotion.MaxAngularAcceleration"))
88 Вызывает Info.AddRemappedPin(TEXT("SimulationSpaceSettings.LinearDragMultiplier"), TEXT("SpaceMotion.Drag.LinearDragMultiplier"))
89 Вызывает Info.AddRemappedPin(TEXT("SimulationSpaceSettings.AngularDragMultiplier"), TEXT("SpaceMotion.Drag.AngularDragMultiplier"))
90 Вызывает Info.AddRemappedPin(TEXT("SimulationSpaceSettings.ExternalLinearDrag"), TEXT("SpaceMotion.Drag.ExternalLinearDrag"))
91 Вызывает Info.AddRemappedPin(TEXT("SimulationSpaceSettings.ExternalLinearVelocity"), TEXT("SpaceMotion.Drag.ExternalLinearVelocity"))
92 Вызывает Info.AddRemappedPin(TEXT("SimulationSpaceSettings.ExternalAngularVelocity"), TEXT("SpaceMotion.Drag.ExternalAngularVelocity"))
93 Вызывает Info.AddRemappedPin(TEXT("SimulationSpaceSettings.ExternalTurbulenceVelocity"), TEXT("SpaceMotion.Drag.ExternalTurbulenceVelocity"))
94 Вызывает Info.AddRemappedPin(TEXT("SimulationSpaceSettings.LinearAccelerationThresholdForTeleport"), TEXT("TeleportDetection.LinearAccelerationThreshold"))
95 Вызывает Info.AddRemappedPin(TEXT("SimulationSpaceSettings.AngularAccelerationThresholdForTeleport"), TEXT("TeleportDetection.AngularAccelerationThreshold"))
96 Вызывает Info.AddRemappedPin(TEXT("SimulationSpaceSettings.PositionChangeThresholdForTeleport"), TEXT("TeleportDetection.PositionChangeThreshold"))
97 Вызывает Info.AddRemappedPin(TEXT("SimulationSpaceSettings.OrientationChangeThresholdForTeleport"), TEXT("TeleportDetection.OrientationChangeThreshold"))
99 Возвращает Info
```

<a id="sym-229641"></a>

## FRigUnit_SpawnPhysicsSolver_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolverExecution.cpp, строка 103 · function

```
FRigUnit_SpawnPhysicsSolver_Execute()
```

AST · строки 103–133

```
105 Если (!ExecuteContext.Hierarchy)
107   Завершает вызов без значения
110 Если (ExecuteContext.GetEventName() != FRigUnit_PrepareForExecution::EventName)
112   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_ERROR(TEXT("SpawnPhysicsSolver can only be used during Setup"))
113   Завершает вызов без значения
116 Если (URigHierarchyController* Controller = ExecuteContext.Hierarchy->GetController())
118   Объявляет — FRigHierarchyControllerInstructionBracket InstructionBracket( Controller, ExecuteContext.GetInstructionIndex());
120   Записывает в PhysicsSolverComponentKey значение Controller->AddComponent( FRigPhysicsSolverComponent::StaticStruct(), TEXT("PhysicsSolver"), Owner)
122   Если (PhysicsSolverComponentKey.IsValid())
124     Если (FRigPhysicsSolverComponent* Component = Cast<FRigPhysicsSolverComponent>( ExecuteContext.Hierarchy->FindComponent(PhysicsSolverComponentKey)))
127       Записывает в Component->SolverSettings значение SolverSettings
128       Записывает в Component->SpaceMotion значение SpaceMotion
129       Записывает в Component->TeleportDetection значение TeleportDetection
```

<a id="sym-229642"></a>

## FRigUnit_GetPhysicsSolverExists_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolverExecution.cpp, строка 136 · function

```
FRigUnit_GetPhysicsSolverExists_Execute()
```

AST · строки 136–144

```
138 Если (!ExecuteContext.Hierarchy)
140   Завершает вызов без значения
142 Записывает в bExists значение Cast<FRigPhysicsSolverComponent>( ExecuteContext.Hierarchy->FindComponent(PhysicsSolverComponentKey)) != nullptr
```

<a id="sym-229643"></a>

## FRigUnit_InstantiatePhysics_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolverExecution.cpp, строка 147 · function

```
FRigUnit_InstantiatePhysics_Execute()
```

AST · строки 147–166

```
149 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
150 Если (!ExecuteContext.Hierarchy)
152   Завершает вызов без значения
154 Объявляет — URigHierarchy& Hierarchy = *ExecuteContext.Hierarchy;
155 Если (UControlRig* ControlRig = Cast<UControlRig>(Hierarchy.GetOuter()))
157   Если (FRigPhysicsSolverComponent* SolverComponent = Cast<FRigPhysicsSolverComponent>( ExecuteContext.Hierarchy->FindComponent(PhysicsSolverComponentKey)))
160     Если (FRigPhysicsSolver* PhysicsSolver = SolverComponent->GetPhysicsSolver())
162       Вызывает PhysicsSolver->Instantiate(ExecuteContext, Hierarchy, *SolverComponent)
```

<a id="sym-229644"></a>

## FRigUnit_TrackInputPose_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolverExecution.cpp, строка 169 · function

```
FRigUnit_TrackInputPose_Execute()
```

AST · строки 169–188

```
171 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
172 Если (!ExecuteContext.Hierarchy)
174   Завершает вызов без значения
176 Если (FRigPhysicsSolverComponent* SolverComponent = Cast<FRigPhysicsSolverComponent>( ExecuteContext.Hierarchy->FindComponent(PhysicsSolverComponentKey)))
179   Если (bForceNumberOfFrames)
181     Записывает в SolverComponent->TrackInputCounter значение NumberOfFrames
183   Иначе
185     Записывает в SolverComponent->TrackInputCounter значение FMath::Max(SolverComponent->TrackInputCounter, NumberOfFrames)
```

<a id="sym-229645"></a>

## FRigUnit_TrackInputPose::GetUpgradeInfo

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolverExecution.cpp, строка 191 · function

```
FRigVMStructUpgradeInfo FRigUnit_TrackInputPose::GetUpgradeInfo() const
```

Возвращает результат FRigVMStructUpgradeInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–196

```
195 Возвращает FRigVMStructUpgradeInfo()
```

<a id="sym-229646"></a>

## FRigUnit_StepPhysicsSolver_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolverExecution.cpp, строка 199 · function

```
FRigUnit_StepPhysicsSolver_Execute()
```

AST · строки 199–251

```
201 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
202 Вызывает SCOPED_NAMED_EVENT(RigPhysicsSolver_StepSimulation, FColor::Yellow)
204 Если (!ExecuteContext.Hierarchy)
206   Завершает вызов без значения
208 Если (CVarControlRigPhysicsEnableStepSolver.GetValueOnAnyThread() <= 0)
210   Завершает вызов без значения
213 Объявляет — URigHierarchy& Hierarchy = *ExecuteContext.Hierarchy;
215 Объявляет — FRigPhysicsSolverComponent* SolverComponent = Cast<FRigPhysicsSolverComponent>( Hierarchy.FindComponent(PhysicsSolverComponentKey));
218 Если (SolverComponent)
220   Если (UControlRig* ControlRig = Cast<UControlRig>(Hierarchy.GetOuter()))
224     Вызывает ControlRig->SetContainsSimulation()
226     Если (FRigPhysicsSolver* PhysicsSolver = SolverComponent->GetPhysicsSolver())
228       Объявляет — const USceneComponent* OwningSceneComponent = ControlRig->GetOwningSceneComponent();
229       Объявляет — const AActor* OwningActorPtr = OwningSceneComponent ? OwningSceneComponent->GetOwner() : nullptr;
234       Вызывает PhysicsSolver->StepSimulation( ControlRig->GetWorld(), OwningActorPtr, ExecuteContext, Hierarchy, *SolverComponent, DeltaTimeOverride, SimulationSpaceDeltaTimeOverride, Alpha, /*bTrackVelocitiesDuringPassThrough=*/true)
238       Объявляет — FRigPhysicsVisualizationSettings1 VisualizationSettings1 = VisualizationSettings;
240       Если (Alpha > 0.0f && CVarControlRigPhysicsAllowVisualization.GetValueOnAnyThread() != 0 && RigPhysicsShouldVisualize(VisualizationSettings1))
244         Вызывает PhysicsSolver->Draw( ExecuteContext.GetDrawInterface(), SolverComponent->SolverSettings, VisualizationSettings1, ExecuteContext.GetWorld())
```

<a id="sym-229647"></a>

## FRigUnit_StepPhysicsSolver::GetUpgradeInfo

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolverExecution.cpp, строка 254 · function

```
FRigVMStructUpgradeInfo FRigUnit_StepPhysicsSolver::GetUpgradeInfo() const
```

AST · строки 254–263

```
256 Объявляет — FRigUnit_StepPhysicsSolver1 NewNode;
257 Записывает в NewNode.PhysicsSolverComponentKey значение PhysicsSolverComponentKey
258 Записывает в NewNode.DeltaTimeOverride значение DeltaTimeOverride
259 Записывает в NewNode.SimulationSpaceDeltaTimeOverride значение SimulationSpaceDeltaTimeOverride
260 Записывает в NewNode.Alpha значение Alpha
261 Записывает в NewNode.VisualizationSettings значение VisualizationSettings
262 Возвращает FRigVMStructUpgradeInfo(*this, NewNode)
```

<a id="sym-229648"></a>

## FRigUnit_StepPhysicsSolver1_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolverExecution.cpp, строка 266 · function

```
FRigUnit_StepPhysicsSolver1_Execute()
```

AST · строки 266–313

```
268 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
269 Вызывает SCOPED_NAMED_EVENT(RigPhysicsSolver_StepSimulation, FColor::Yellow)
271 Если (!ExecuteContext.Hierarchy)
273   Завершает вызов без значения
275 Если (CVarControlRigPhysicsEnableStepSolver.GetValueOnAnyThread() <= 0)
277   Завершает вызов без значения
280 Объявляет — URigHierarchy& Hierarchy = *ExecuteContext.Hierarchy;
282 Объявляет — FRigPhysicsSolverComponent* SolverComponent = Cast<FRigPhysicsSolverComponent>( Hierarchy.FindComponent(PhysicsSolverComponentKey));
285 Если (SolverComponent)
287   Если (UControlRig* ControlRig = Cast<UControlRig>(Hierarchy.GetOuter()))
291     Вызывает ControlRig->SetContainsSimulation()
293     Если (FRigPhysicsSolver* PhysicsSolver = SolverComponent->GetPhysicsSolver())
295       Объявляет — const USceneComponent* OwningSceneComponent = ControlRig->GetOwningSceneComponent();
296       Объявляет — const AActor* OwningActorPtr = OwningSceneComponent ? OwningSceneComponent->GetOwner() : nullptr;
298       Вызывает PhysicsSolver->StepSimulation( ControlRig->GetWorld(), OwningActorPtr, ExecuteContext, Hierarchy, *SolverComponent, DeltaTimeOverride, SimulationSpaceDeltaTimeOverride, Alpha, bTrackVelocitiesDuringPassThrough)
302       Если (Alpha > 0.0f && CVarControlRigPhysicsAllowVisualization.GetValueOnAnyThread() != 0 && RigPhysicsShouldVisualize(VisualizationSettings))
306         Вызывает PhysicsSolver->Draw( ExecuteContext.GetDrawInterface(), SolverComponent->SolverSettings, VisualizationSettings, ExecuteContext.GetWorld())
```

<a id="sym-229649"></a>

## FRigUnit_SetPhysicsSolverSimulationSpaceSettings_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolverExecution.cpp, строка 316 · function

```
FRigUnit_SetPhysicsSolverSimulationSpaceSettings_Execute()
```

AST · строки 316–330

```
318 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
319 Если (!ExecuteContext.Hierarchy)
321   Завершает вызов без значения
323 Объявляет — URigHierarchy& Hierarchy = *ExecuteContext.Hierarchy;
324 Если (FRigPhysicsSolverComponent* SolverComponent = Cast<FRigPhysicsSolverComponent>( Hierarchy.FindComponent(PhysicsSolverComponentKey)))
327   Вызывает ConvertLegacyPhysicsSimulationSpaceSettings( SimulationSpaceSettings, SolverComponent->SpaceMotion, SolverComponent->TeleportDetection)
```

<a id="sym-229650"></a>

## FRigUnit_GetPhysicsSolverSimulationSpaceSettings_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolverExecution.cpp, строка 333 · function

```
FRigUnit_GetPhysicsSolverSimulationSpaceSettings_Execute()
```

AST · строки 333–347

```
335 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
336 Если (!ExecuteContext.Hierarchy)
338   Завершает вызов без значения
340 Объявляет — URigHierarchy& Hierarchy = *ExecuteContext.Hierarchy;
341 Если (const FRigPhysicsSolverComponent* SolverComponent = Cast<FRigPhysicsSolverComponent>( Hierarchy.FindComponent(PhysicsSolverComponentKey)))
344   Записывает в SimulationSpaceSettings значение BuildLegacyPhysicsSimulationSpaceSettingsView( SolverComponent->SpaceMotion, SolverComponent->TeleportDetection)
```

<a id="sym-229651"></a>

## FRigUnit_SetPhysicsSolverSimulationSpaceSettings::GetUpgradeInfo

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolverExecution.cpp, строка 350 · function

```
FRigVMStructUpgradeInfo FRigUnit_SetPhysicsSolverSimulationSpaceSettings::GetUpgradeInfo() const
```

Возвращает результат FRigVMStructUpgradeInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 350–353

```
352 Возвращает FRigVMStructUpgradeInfo()
```

<a id="sym-229652"></a>

## FRigUnit_GetPhysicsSolverSimulationSpaceSettings::GetUpgradeInfo

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolverExecution.cpp, строка 356 · function

```
FRigVMStructUpgradeInfo FRigUnit_GetPhysicsSolverSimulationSpaceSettings::GetUpgradeInfo() const
```

Возвращает результат FRigVMStructUpgradeInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 356–359

```
358 Возвращает FRigVMStructUpgradeInfo()
```

<a id="sym-229653"></a>

## FRigUnit_SetPhysicsSolverSpaceMotion_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolverExecution.cpp, строка 362 · function

```
FRigUnit_SetPhysicsSolverSpaceMotion_Execute()
```

AST · строки 362–375

```
364 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
365 Если (!ExecuteContext.Hierarchy)
367   Завершает вызов без значения
369 Объявляет — URigHierarchy& Hierarchy = *ExecuteContext.Hierarchy;
370 Если (FRigPhysicsSolverComponent* SolverComponent = Cast<FRigPhysicsSolverComponent>( Hierarchy.FindComponent(PhysicsSolverComponentKey)))
373   Записывает в SolverComponent->SpaceMotion значение SpaceMotion
```

<a id="sym-229654"></a>

## FRigUnit_GetPhysicsSolverSpaceMotion_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolverExecution.cpp, строка 378 · function

```
FRigUnit_GetPhysicsSolverSpaceMotion_Execute()
```

AST · строки 378–391

```
380 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
381 Если (!ExecuteContext.Hierarchy)
383   Завершает вызов без значения
385 Объявляет — URigHierarchy& Hierarchy = *ExecuteContext.Hierarchy;
386 Если (const FRigPhysicsSolverComponent* SolverComponent = Cast<FRigPhysicsSolverComponent>( Hierarchy.FindComponent(PhysicsSolverComponentKey)))
389   Записывает в SpaceMotion значение SolverComponent->SpaceMotion
```

<a id="sym-229655"></a>

## FRigUnit_SetPhysicsSolverTeleportDetection_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolverExecution.cpp, строка 394 · function

```
FRigUnit_SetPhysicsSolverTeleportDetection_Execute()
```

AST · строки 394–407

```
396 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
397 Если (!ExecuteContext.Hierarchy)
399   Завершает вызов без значения
401 Объявляет — URigHierarchy& Hierarchy = *ExecuteContext.Hierarchy;
402 Если (FRigPhysicsSolverComponent* SolverComponent = Cast<FRigPhysicsSolverComponent>( Hierarchy.FindComponent(PhysicsSolverComponentKey)))
405   Записывает в SolverComponent->TeleportDetection значение TeleportDetection
```

<a id="sym-229656"></a>

## FRigUnit_GetPhysicsSolverTeleportDetection_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolverExecution.cpp, строка 410 · function

```
FRigUnit_GetPhysicsSolverTeleportDetection_Execute()
```

AST · строки 410–423

```
412 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
413 Если (!ExecuteContext.Hierarchy)
415   Завершает вызов без значения
417 Объявляет — URigHierarchy& Hierarchy = *ExecuteContext.Hierarchy;
418 Если (const FRigPhysicsSolverComponent* SolverComponent = Cast<FRigPhysicsSolverComponent>( Hierarchy.FindComponent(PhysicsSolverComponentKey)))
421   Записывает в TeleportDetection значение SolverComponent->TeleportDetection
```

<a id="sym-229657"></a>

## FRigUnit_SetPhysicsSolverExternalVelocity_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolverExecution.cpp, строка 426 · function

```
FRigUnit_SetPhysicsSolverExternalVelocity_Execute()
```

AST · строки 426–441

```
428 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
429 Если (!ExecuteContext.Hierarchy)
431   Завершает вызов без значения
433 Объявляет — URigHierarchy& Hierarchy = *ExecuteContext.Hierarchy;
434 Если (FRigPhysicsSolverComponent* SolverComponent = Cast<FRigPhysicsSolverComponent>( Hierarchy.FindComponent(PhysicsSolverComponentKey)))
437   Записывает в SolverComponent->SpaceMotion.Drag.ExternalLinearVelocity значение ExternalLinearVelocity
438   Записывает в SolverComponent->SpaceMotion.Drag.ExternalAngularVelocity значение ExternalAngularVelocity
439   Записывает в SolverComponent->SpaceMotion.Drag.ExternalTurbulenceVelocity значение ExternalTurbulenceVelocity
```

<a id="sym-229658"></a>

## FRigUnit_GetPhysicsSolverSpaceData_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolverExecution.cpp, строка 444 · function

```
FRigUnit_GetPhysicsSolverSpaceData_Execute()
```

AST · строки 444–466

```
446 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
447 Если (!ExecuteContext.Hierarchy)
449   Завершает вызов без значения
451 Если (FRigPhysicsSolverComponent* SolverComponent = Cast<FRigPhysicsSolverComponent>( ExecuteContext.Hierarchy->FindComponent(PhysicsSolverComponentKey)))
454   Если (FRigPhysicsSolver* PhysicsSolver = SolverComponent->GetPhysicsSolver())
456     Объявляет — const FRigPhysicsSolver::FSimulationSpaceData& SimulationSpaceData = PhysicsSolver->GetSimulationSpaceData();
459     Записывает в LinearVelocity значение SimulationSpaceData.LinearVelocity
460     Записывает в AngularVelocity значение SimulationSpaceData.AngularVelocity
461     Записывает в LinearAcceleration значение SimulationSpaceData.LinearAcceleration
462     Записывает в AngularAcceleration значение SimulationSpaceData.AngularAcceleration
463     Записывает в Gravity значение SimulationSpaceData.Gravity
```

<a id="sym-229659"></a>

## FRigUnit_HierarchySetPhysicsSolverAllowCCD_Execute

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolverExecution.cpp, строка 469 · function

```
FRigUnit_HierarchySetPhysicsSolverAllowCCD_Execute()
```

AST · строки 469–480

```
471 Если (!ExecuteContext.Hierarchy)
473   Завершает вызов без значения
475 Если (FRigPhysicsSolverComponent* SolverComponent = Cast<FRigPhysicsSolverComponent>( ExecuteContext.Hierarchy->FindComponent(PhysicsSolverComponentKey)))
478   Записывает в SolverComponent->SolverSettings.bAllowCCD значение bAllowCCD
```

<a id="sym-229660"></a>

## FRigPhysicsSolver::InitSimulationSpace

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver_Space.cpp, строка 36 · function

```
void FRigPhysicsSolver::InitSimulationSpace(const FTransform & ComponentTM,const FTransform & BoneRelComponentTM)
```

AST · строки 36–42

```
40 Записывает в SimulationSpaceState.ComponentTM значение ComponentTM
41 Записывает в SimulationSpaceState.BoneRelComponentTM значение BoneRelComponentTM
```

<a id="sym-229661"></a>

## FPerlinHelpers::Grad1

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver_Space.cpp, строка 67 · function

```
float FPerlinHelpers::Grad1(int32 Hash,double X)
```

AST · строки 67–72

```
70 Объявляет — static const double Grad1Scales[16] = { -8 / 8, -7 / 8., -6 / 8., -5 / 8., -4 / 8., -3 / 8., -2 / 8., -1 / 8., 1 / 8., 2 / 8., 3 / 8., 4 / 8., 5 / 8., 6 / 8., 7 / 8., 8 / 8 };
71 Возвращает Grad1Scales[Hash & 15] * X
```

<a id="sym-229662"></a>

## FPerlinHelpers::SmoothCurve

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver_Space.cpp, строка 76 · function

```
double FPerlinHelpers::SmoothCurve(double X)
```

AST · строки 76–79

```
78 Возвращает X * X * X * (X * (X * 6.0 - 15.0) + 10.0)
```

<a id="sym-229663"></a>

## FPerlinHelpers::PerlinNoise1D

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver_Space.cpp, строка 81 · function

```
float FPerlinHelpers::PerlinNoise1D(double X)
```

AST · строки 81–95

```
83 Объявляет — const double Xfl = FMath::FloorToFloat(X);
84 Объявляет — const int64 Xi = (int64)(Xfl) & 255;
85 Обновляет X операцией -= с Xfl
86 Объявляет — const double Xm1 = X - 1.0;
88 Объявляет — const int32 A = Permutation[Xi];
89 Объявляет — const int32 B = Permutation[Xi + 1];
91 Объявляет — const double U = SmoothCurve(X);
94 Возвращает 2.0f * FMath::Lerp(Grad1(A, X), Grad1(B, Xm1), U)
```

<a id="sym-229664"></a>

## FRigPhysicsSolver::UpdateSimulationSpaceStateAndCalculateData

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver_Space.cpp, строка 100 · function

```
FRigPhysicsSolver::FSimulationSpaceData FRigPhysicsSolver::UpdateSimulationSpaceStateAndCalculateData(const FRigVMExecuteContext & ExecuteContext,const URigHierarchy & Hierarchy,const FRigPhysicsSolverComponent & SolverComponent,const float Dt,const double AbsoluteTime)
```

AST · строки 100–324

```
107 Объявляет — const FRigPhysicsSolverSettings& SolverSettings = SolverComponent.SolverSettings;
108 Объявляет — const FRigPhysicsSimulationSpaceMotion& SpaceMotion = SolverComponent.SpaceMotion;
109 Объявляет — const FRigPhysicsTeleportDetectionSettings& Teleport = SolverComponent.TeleportDetection;
111 Записывает в SimulationSpaceState.ComponentTM значение ExecuteContext.GetToWorldSpaceTransform()
113 Если (SolverSettings.SimulationSpace == ERigPhysicsSimulationSpace::SpaceBone && SolverSettings.SpaceBone.IsValid())
115   Записывает в SimulationSpaceState.BoneRelComponentTM значение Hierarchy.GetGlobalTransform(SolverSettings.SpaceBone)
121 Если (Dt > SMALL_NUMBER)
123   Записывает в SimulationSpaceState.PrevDt значение SimulationSpaceState.Dt
124   Записывает в SimulationSpaceState.Dt значение Dt
126   Записывает в SimulationSpaceState.PrevPrevSimulationSpaceTM значение SimulationSpaceState.PrevSimulationSpaceTM
127   Записывает в SimulationSpaceState.PrevSimulationSpaceTM значение SimulationSpaceState.SimulationSpaceTM
130 Записывает в SimulationSpaceState.SimulationSpaceTM значение GetSpaceTransform( SolverSettings.SimulationSpace, SimulationSpaceState.ComponentTM, SimulationSpaceState.BoneRelComponentTM)
133 Записывает в SimulationSpaceData значение FSimulationSpaceData()
134 Записывает в SimulationSpaceData.Gravity значение ::ConvertWorldVectorToSimSpaceNoScale( SolverSettings.SimulationSpace, SolverSettings.Gravity, SimulationSpaceState.ComponentTM, SimulationSpaceState.BoneRelComponentTM)
138 Если (SolverSettings.SimulationSpace == ERigPhysicsSimulationSpace::World)
141   Вызывает InitSimulationSpace(SimulationSpaceState.ComponentTM, SimulationSpaceState.BoneRelComponentTM)
142   Записывает в SimulationSpaceData.LinearVelocity значение SpaceMotion.Drag.ExternalLinearVelocity
143   Записывает в SimulationSpaceData.AngularVelocity значение FMath::DegreesToRadians(SpaceMotion.Drag.ExternalAngularVelocity)
144   Возвращает SimulationSpaceData
149 Если (SimulationSpaceState.Dt < SMALL_NUMBER || UpdateCounter != PreviousUpdateCounter + 1)
151   Записывает в SimulationSpaceData.LinearVelocity значение FVector::ZeroVector
152   Записывает в SimulationSpaceData.AngularVelocity значение FVector::ZeroVector
153   Записывает в SimulationSpaceData.LinearAcceleration значение FVector::ZeroVector
154   Записывает в SimulationSpaceData.AngularAcceleration значение FVector::ZeroVector
155   Возвращает SimulationSpaceData
167 Объявляет — const float AccelerationDt = 0.5f * (SimulationSpaceState.Dt + SimulationSpaceState.PrevDt);
170 Записывает в SimulationSpaceData.LinearVelocity значение UE::PhysicsControl::CalculateLinearVelocity( SimulationSpaceState.PrevSimulationSpaceTM.GetTranslation(), SimulationSpaceState.SimulationSpaceTM.GetTranslation(), SimulationSpaceState.Dt)
173 Объявляет — const FVector PrevSpaceLinearVel = SimulationSpaceState.PrevDt < SMALL_NUMBER ? SimulationSpaceData.LinearVelocity : UE::PhysicsControl::CalculateLinearVelocity( SimulationSpaceState.PrevPrevSimulationSpaceTM.GetTranslation(), SimulationSpaceState.PrevSimulationSpaceTM.GetTranslation(), SimulationSpaceState.PrevDt);
179 Записывает в SimulationSpaceData.LinearAcceleration значение (SimulationSpaceData.LinearVelocity - PrevSpaceLinearVel) / AccelerationDt
183 Записывает в SimulationSpaceData.AngularVelocity значение UE::PhysicsControl::CalculateAngularVelocity( SimulationSpaceState.PrevSimulationSpaceTM.GetRotation(), SimulationSpaceState.SimulationSpaceTM.GetRotation(), SimulationSpaceState.Dt)
186 Объявляет — const FVector PrevSpaceAngularVel = SimulationSpaceState.PrevDt < SMALL_NUMBER ? SimulationSpaceData.AngularVelocity : UE::PhysicsControl::CalculateAngularVelocity( SimulationSpaceState.PrevPrevSimulationSpaceTM.GetRotation(), SimulationSpaceState.PrevSimulationSpaceTM.GetRotation(), SimulationSpaceState.PrevDt);
192 Записывает в SimulationSpaceData.AngularAcceleration значение (SimulationSpaceData.AngularVelocity - PrevSpaceAngularVel) / AccelerationDt
196 Обновляет SimulationSpaceData.LinearVelocity.Z операцией *= с SpaceMotion.VerticalMotionScale
197 Обновляет SimulationSpaceData.LinearAcceleration.Z операцией *= с SpaceMotion.VerticalMotionScale
199 Объявляет — bool bLinearAccelerationTrigger = Teleport.bFromLinearAcceleration && SimulationSpaceData.LinearAcceleration.SquaredLength() > FMath::Square(Teleport.LinearAccelerationThreshold);
202 Объявляет — bool bAngularAccelerationTrigger = Teleport.bFromAngularAcceleration && SimulationSpaceData.AngularAcceleration.SquaredLength() > FMath::Square(FMath::DegreesToRadians(Teleport.AngularAccelerationThreshold));
205 Объявляет — bool bPositionTrigger = Teleport.bFromPositionChange && SimulationSpaceData.LinearVelocity.SquaredLength() > FMath::Square(Teleport.PositionChangeThreshold / SimulationSpaceState.Dt);
208 Объявляет — bool bOrientationTrigger = Teleport.bFromOrientationChange && SimulationSpaceData.AngularVelocity.SquaredLength() > FMath::Square(FMath::DegreesToRadians( Teleport.OrientationChangeThreshold / SimulationSpaceState.Dt));
214 Если (bLinearAccelerationTrigger || bAngularAccelerationTrigger || bPositionTrigger || bOrientationTrigger)
216   Если (bLinearAccelerationTrigger)
218     Вызывает UE_LOGF(LogRigPhysics, Log, "Detected linear Acceleration (%f > %f) teleport", SimulationSpaceData.LinearAcceleration.Length(), Teleport.LinearAccelerationThreshold)
222   Если (bAngularAccelerationTrigger)
224     Вызывает UE_LOGF(LogRigPhysics, Log, "Detected angular Acceleration (%f > %f) teleport", FMath::RadiansToDegrees(SimulationSpaceData.AngularAcceleration.Length()), Teleport.AngularAccelerationThreshold)
228   Если (bPositionTrigger)
230     Вызывает UE_LOGF(LogRigPhysics, Log, "Detected position (%f > %f) teleport", SimulationSpaceData.LinearVelocity.Length() * SimulationSpaceState.Dt, Teleport.PositionChangeThreshold)
234   Если (bOrientationTrigger)
236     Вызывает UE_LOGF(LogRigPhysics, Log, "Detected orientation (%f > %f) teleport", FMath::RadiansToDegrees(SimulationSpaceData.AngularVelocity.Length() * SimulationSpaceState.Dt), Teleport.OrientationChangeThreshold)
243   Записывает в SimulationSpaceData.LinearVelocity значение FVector::ZeroVector
244   Записывает в SimulationSpaceData.AngularVelocity значение FVector::ZeroVector
245   Записывает в SimulationSpaceData.LinearAcceleration значение FVector::ZeroVector
246   Записывает в SimulationSpaceData.AngularAcceleration значение FVector::ZeroVector
249   Записывает в SimulationSpaceState.PrevSimulationSpaceTM значение SimulationSpaceState.SimulationSpaceTM
250   Записывает в SimulationSpaceState.PrevPrevSimulationSpaceTM значение SimulationSpaceState.SimulationSpaceTM
251   Записывает в SimulationSpaceState.PrevDt значение 0
252   Записывает в SimulationSpaceState.Dt значение 0
254   Обновляет UpdateCounter операцией += с 1
256 Иначе
258   Если (SpaceMotion.bClampLinearVelocity)
260     Записывает в SimulationSpaceData.LinearVelocity значение SimulationSpaceData.LinearVelocity.GetClampedToMaxSize(SpaceMotion.MaxLinearVelocity)
263   Если (SpaceMotion.bClampAngularVelocity)
265     Записывает в SimulationSpaceData.AngularVelocity значение SimulationSpaceData.AngularVelocity.GetClampedToMaxSize(SpaceMotion.MaxAngularVelocity)
268   Если (SpaceMotion.bClampLinearAcceleration)
270     Записывает в SimulationSpaceData.LinearAcceleration значение SimulationSpaceData.LinearAcceleration.GetClampedToMaxSize(SpaceMotion.MaxLinearAcceleration)
273   Если (SpaceMotion.bClampAngularAcceleration)
275     Записывает в SimulationSpaceData.AngularAcceleration значение SimulationSpaceData.AngularAcceleration.GetClampedToMaxSize(SpaceMotion.MaxAngularAcceleration)
280 Обновляет SimulationSpaceData.LinearVelocity операцией += с SpaceMotion.Drag.ExternalLinearVelocity
281 Обновляет SimulationSpaceData.AngularVelocity операцией += с FMath::DegreesToRadians(SpaceMotion.Drag.ExternalAngularVelocity)
283 Если (!SpaceMotion.Drag.ExternalTurbulenceVelocity.IsNearlyZero())
285   Объявляет — FVector T( FPerlinHelpers::PerlinNoise1D(AbsoluteTime), FPerlinHelpers::PerlinNoise1D(AbsoluteTime + 10.0), FPerlinHelpers::PerlinNoise1D(AbsoluteTime + 20.0));
290   Объявляет — FVector Turbulence = T * SpaceMotion.Drag.ExternalTurbulenceVelocity;
292   Обновляет SimulationSpaceData.LinearVelocity операцией += с Turbulence
294   Если (GEngine && CVarControlRigPhysicsShowSimulationSpaceInfo.GetValueOnAnyThread())
296     Вызывает GEngine->AddOnScreenDebugMessage(INDEX_NONE, 0.f, FColor::Yellow, FString::Printf(TEXT("Turbulence %s"), *Turbulence.ToString()))
304 Записывает в SimulationSpaceData.LinearVelocity значение SimulationSpaceState.SimulationSpaceTM.InverseTransformVectorNoScale(SimulationSpaceData.LinearVelocity)
306 Записывает в SimulationSpaceData.AngularVelocity значение SimulationSpaceState.SimulationSpaceTM.InverseTransformVectorNoScale(SimulationSpaceData.AngularVelocity)
308 Записывает в SimulationSpaceData.LinearAcceleration значение SimulationSpaceState.SimulationSpaceTM.InverseTransformVectorNoScale(SimulationSpaceData.LinearAcceleration)
310 Записывает в SimulationSpaceData.AngularAcceleration значение SimulationSpaceState.SimulationSpaceTM.InverseTransformVectorNoScale(SimulationSpaceData.AngularAcceleration)
313 Если (GEngine && CVarControlRigPhysicsShowSimulationSpaceInfo.GetValueOnAnyThread())
315   Вызывает GEngine->AddOnScreenDebugMessage(INDEX_NONE, 0.f, FColor::Yellow, FString::Printf(TEXT("Dt %6.2fms Space P %35s V %35s A %35s"), Dt * 1000.0f, *SimulationSpaceState.SimulationSpaceTM.GetLocation().ToString(), *SimulationSpaceData.LinearVelocity.ToString(), *SimulationSpaceData.LinearAcceleration.ToString()))
323 Возвращает SimulationSpaceData
```

<a id="sym-229665"></a>

## FRigPhysicsSolver::GetSpaceTransform

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver_Space.inl, строка 11 · function

```
FTransform FRigPhysicsSolver::GetSpaceTransform(ERigPhysicsSimulationSpace Space,const FTransform & ComponentTM,const FTransform & BoneTM)
```

AST · строки 11–21

```
14 Выбор ветви — switch (Space)
16   Ветка ERigPhysicsSimulationSpace::Component
16     Возвращает ComponentTM
17   Ветка ERigPhysicsSimulationSpace::World
17     Возвращает FTransform::Identity
18   Ветка ERigPhysicsSimulationSpace::SpaceBone
18     Возвращает BoneTM * ComponentTM
19   Ветка default
19     Вызывает ensureMsgf(false, TEXT("Unsupported Simulation Space"))
19     Возвращает FTransform::Identity
```

<a id="sym-229666"></a>

## FRigPhysicsSolver::GetSimulationSpaceTransform

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver_Space.inl, строка 24 · function

```
FTransform FRigPhysicsSolver::GetSimulationSpaceTransform(const FRigPhysicsSolverSettings & SolverSettings) const
```

AST · строки 24–34

```
26 Выбор ветви — switch (SolverSettings.SimulationSpace)
28   Ветка ERigPhysicsSimulationSpace::Component
28     Возвращает SimulationSpaceState.ComponentTM
29   Ветка ERigPhysicsSimulationSpace::World
29     Возвращает FTransform::Identity
30   Ветка ERigPhysicsSimulationSpace::SpaceBone
30     Возвращает SimulationSpaceState.BoneRelComponentTM * SimulationSpaceState.ComponentTM
32   Ветка default
32     Вызывает ensureMsgf(false, TEXT("Unsupported Simulation Space"))
32     Возвращает FTransform::Identity
```

<a id="sym-229667"></a>

## FRigPhysicsSolver::ConvertComponentSpaceTransformToSimSpace

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver_Space.inl, строка 37 · function

```
FTransform FRigPhysicsSolver::ConvertComponentSpaceTransformToSimSpace(const FRigPhysicsSolverSettings & SolverSettings,const FTransform & TM) const
```

AST · строки 37–47

```
40 Выбор ветви — switch (SolverSettings.SimulationSpace)
42   Ветка ERigPhysicsSimulationSpace::Component
42     Возвращает TM
43   Ветка ERigPhysicsSimulationSpace::World
43     Возвращает TM * SimulationSpaceState.ComponentTM
44   Ветка ERigPhysicsSimulationSpace::SpaceBone
44     Возвращает TM.GetRelativeTransform(SimulationSpaceState.BoneRelComponentTM)
45   Ветка default
45     Вызывает ensureMsgf(false, TEXT("Unsupported Simulation Space"))
45     Возвращает TM
```

<a id="sym-229668"></a>

## FRigPhysicsSolver::ConvertComponentSpacePositionToSimSpace

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver_Space.inl, строка 50 · function

```
FVector FRigPhysicsSolver::ConvertComponentSpacePositionToSimSpace(const FRigPhysicsSolverSettings & SolverSettings,const FVector & P) const
```

AST · строки 50–60

```
53 Выбор ветви — switch (SolverSettings.SimulationSpace)
55   Ветка ERigPhysicsSimulationSpace::Component
55     Возвращает P
56   Ветка ERigPhysicsSimulationSpace::World
56     Возвращает SimulationSpaceState.ComponentTM.TransformPositionNoScale(P)
57   Ветка ERigPhysicsSimulationSpace::SpaceBone
57     Возвращает SimulationSpaceState.BoneRelComponentTM.InverseTransformPositionNoScale(P)
58   Ветка default
58     Вызывает ensureMsgf(false, TEXT("Unsupported Simulation Space"))
58     Возвращает P
```

<a id="sym-229669"></a>

## FRigPhysicsSolver::ConvertComponentSpaceVectorToSimSpace

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver_Space.inl, строка 63 · function

```
FVector FRigPhysicsSolver::ConvertComponentSpaceVectorToSimSpace(const FRigPhysicsSolverSettings & SolverSettings,const FVector & V) const
```

AST · строки 63–74

```
66 Выбор ветви — switch (SolverSettings.SimulationSpace)
68   Ветка ERigPhysicsSimulationSpace::Component
68     Возвращает V
69   Ветка ERigPhysicsSimulationSpace::World
69     Возвращает SimulationSpaceState.ComponentTM.TransformVectorNoScale(V)
70   Ветка ERigPhysicsSimulationSpace::SpaceBone
71     Возвращает SimulationSpaceState.BoneRelComponentTM.InverseTransformVectorNoScale(V)
72   Ветка default
72     Вызывает ensureMsgf(false, TEXT("Unsupported Simulation Space"))
72     Возвращает V
```

<a id="sym-229670"></a>

## FRigPhysicsSolver::ConvertSimSpaceTransformToComponentSpace

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver_Space.inl, строка 77 · function

```
FTransform FRigPhysicsSolver::ConvertSimSpaceTransformToComponentSpace(const FRigPhysicsSolverSettings & SolverSettings,const FTransform & TM) const
```

AST · строки 77–87

```
80 Выбор ветви — switch (SolverSettings.SimulationSpace)
82   Ветка ERigPhysicsSimulationSpace::Component
82     Возвращает TM
83   Ветка ERigPhysicsSimulationSpace::World
83     Возвращает TM.GetRelativeTransform(SimulationSpaceState.ComponentTM)
84   Ветка ERigPhysicsSimulationSpace::SpaceBone
84     Возвращает TM * SimulationSpaceState.BoneRelComponentTM
85   Ветка default
85     Вызывает ensureMsgf(false, TEXT("Unsupported Simulation Space"))
85     Возвращает TM
```

<a id="sym-229671"></a>

## FRigPhysicsSolver::ConvertSimSpacePositionToComponentSpace

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver_Space.inl, строка 90 · function

```
FVector FRigPhysicsSolver::ConvertSimSpacePositionToComponentSpace(const FRigPhysicsSolverSettings & SolverSettings,const FVector & Position) const
```

AST · строки 90–100

```
93 Выбор ветви — switch (SolverSettings.SimulationSpace)
95   Ветка ERigPhysicsSimulationSpace::Component
95     Возвращает Position
96   Ветка ERigPhysicsSimulationSpace::World
96     Возвращает SimulationSpaceState.ComponentTM.InverseTransformPositionNoScale(Position)
97   Ветка ERigPhysicsSimulationSpace::SpaceBone
97     Возвращает SimulationSpaceState.BoneRelComponentTM.TransformPositionNoScale(Position)
98   Ветка default
98     Вызывает ensureMsgf(false, TEXT("Unsupported Simulation Space"))
98     Возвращает Position
```

<a id="sym-229672"></a>

## FRigPhysicsSolver::ConvertSimSpaceVectorToComponentSpace

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver_Space.inl, строка 103 · function

```
FVector FRigPhysicsSolver::ConvertSimSpaceVectorToComponentSpace(const FRigPhysicsSolverSettings & SolverSettings,const FVector & Vector) const
```

AST · строки 103–113

```
106 Выбор ветви — switch (SolverSettings.SimulationSpace)
108   Ветка ERigPhysicsSimulationSpace::Component
108     Возвращает Vector
109   Ветка ERigPhysicsSimulationSpace::World
109     Возвращает SimulationSpaceState.ComponentTM.InverseTransformVectorNoScale(Vector)
110   Ветка ERigPhysicsSimulationSpace::SpaceBone
110     Возвращает SimulationSpaceState.BoneRelComponentTM.TransformVectorNoScale(Vector)
111   Ветка default
111     Вызывает ensureMsgf(false, TEXT("Unsupported Simulation Space"))
111     Возвращает Vector
```

<a id="sym-229673"></a>

## ConvertWorldVectorToSimSpaceNoScale

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver_Space.inl, строка 116 · function

```
FVector ConvertWorldVectorToSimSpaceNoScale(ERigPhysicsSimulationSpace Space,const FVector & WorldVector,const FTransform & ComponentTM,const FTransform & BoneTM)
```

AST · строки 116–128

```
120 Выбор ветви — switch (Space)
122   Ветка ERigPhysicsSimulationSpace::Component
122     Возвращает ComponentTM.InverseTransformVectorNoScale(WorldVector)
123   Ветка ERigPhysicsSimulationSpace::World
123     Возвращает WorldVector
124   Ветка ERigPhysicsSimulationSpace::SpaceBone
125     Возвращает BoneTM.InverseTransformVectorNoScale(ComponentTM.InverseTransformVectorNoScale(WorldVector))
126   Ветка default
126     Вызывает ensureMsgf(false, TEXT("Unsupported Simulation Space"))
126     Возвращает WorldVector
```

<a id="sym-229674"></a>

## FRigPhysicsSolver::ConvertWorldVectorToSimSpaceNoScale

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver_Space.inl, строка 131 · function

```
FVector FRigPhysicsSolver::ConvertWorldVectorToSimSpaceNoScale(const FRigPhysicsSolverSettings & SolverSettings,const FVector & WorldVector) const
```

AST · строки 131–144

```
134 Выбор ветви — switch (SolverSettings.SimulationSpace)
136   Ветка ERigPhysicsSimulationSpace::Component
137     Возвращает SimulationSpaceState.ComponentTM.InverseTransformVectorNoScale(WorldVector)
138   Ветка ERigPhysicsSimulationSpace::World
138     Возвращает WorldVector
139   Ветка ERigPhysicsSimulationSpace::SpaceBone
140     Возвращает SimulationSpaceState.BoneRelComponentTM.InverseTransformVectorNoScale( SimulationSpaceState.ComponentTM.InverseTransformVectorNoScale(WorldVector))
142   Ветка default
142     Вызывает ensureMsgf(false, TEXT("Unsupported Simulation Space"))
142     Возвращает WorldVector
```

<a id="sym-229675"></a>

## FRigPhysicsSolver::ConvertWorldPositionToSimSpaceNoScale

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver_Space.inl, строка 147 · function

```
FVector FRigPhysicsSolver::ConvertWorldPositionToSimSpaceNoScale(const FRigPhysicsSolverSettings & SolverSettings,const FVector & WorldPosition) const
```

AST · строки 147–160

```
150 Выбор ветви — switch (SolverSettings.SimulationSpace)
152   Ветка ERigPhysicsSimulationSpace::Component
153     Возвращает SimulationSpaceState.ComponentTM.InverseTransformPositionNoScale(WorldPosition)
154   Ветка ERigPhysicsSimulationSpace::World
154     Возвращает WorldPosition
155   Ветка ERigPhysicsSimulationSpace::SpaceBone
156     Возвращает SimulationSpaceState.BoneRelComponentTM.InverseTransformPositionNoScale( SimulationSpaceState.ComponentTM.InverseTransformPositionNoScale(WorldPosition))
158   Ветка default
158     Вызывает ensureMsgf(false, TEXT("Unsupported Simulation Space"))
158     Возвращает WorldPosition
```

<a id="sym-229676"></a>

## FRigPhysicsSolver::ConvertWorldTransformToSimSpace

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver_Space.inl, строка 163 · function

```
FTransform FRigPhysicsSolver::ConvertWorldTransformToSimSpace(const FRigPhysicsSolverSettings & SolverSettings,const FTransform & WorldTM) const
```

AST · строки 163–174

```
166 Выбор ветви — switch (SolverSettings.SimulationSpace)
168   Ветка ERigPhysicsSimulationSpace::Component
168     Возвращает WorldTM.GetRelativeTransform(SimulationSpaceState.ComponentTM)
169   Ветка ERigPhysicsSimulationSpace::World
169     Возвращает WorldTM
170   Ветка ERigPhysicsSimulationSpace::SpaceBone
171     Возвращает WorldTM.GetRelativeTransform(SimulationSpaceState.BoneRelComponentTM * SimulationSpaceState.ComponentTM)
172   Ветка default
172     Вызывает ensureMsgf(false, TEXT("Unsupported Simulation Space"))
172     Возвращает WorldTM
```

<a id="sym-229677"></a>

## FRigPhysicsSolver::ConvertCollisionSpaceTransformToSimSpace

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver_Space.inl, строка 177 · function

```
FTransform FRigPhysicsSolver::ConvertCollisionSpaceTransformToSimSpace(const FRigPhysicsSolverSettings & SolverSettings,const FTransform & TM) const
```

AST · строки 177–186

```
180 Объявляет — FTransform SimSpaceTM = GetSpaceTransform( SolverSettings.SimulationSpace, SimulationSpaceState.ComponentTM, SimulationSpaceState.BoneRelComponentTM);
182 Объявляет — FTransform CollisionSpaceTM = GetSpaceTransform( SolverSettings.CollisionSpace, SimulationSpaceState.ComponentTM, SimulationSpaceState.BoneRelComponentTM);
184 Объявляет — FTransform WorldSpaceTM = TM * CollisionSpaceTM;
185 Возвращает WorldSpaceTM.GetRelativeTransform(SimSpaceTM)
```

<a id="sym-229678"></a>

## GetControlRigPhysicsShow

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver_Visualization.cpp, строка 76 · function

```
bool GetControlRigPhysicsShow(const bool SettingsValue,const TAutoConsoleVariable<int> & CVar)
```

AST · строки 76–80

```
78 Объявляет — const int32 ShowOverride = CVar.GetValueOnAnyThread();
79 Возвращает ShowOverride < 0 ? SettingsValue : (ShowOverride != 0)
```

<a id="sym-229679"></a>

## RigPhysicsShouldVisualize

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver_Visualization.cpp, строка 87 · function

```
bool RigPhysicsShouldVisualize(const FRigPhysicsVisualizationSettings1 & VisualizationSettings)
```

AST · строки 87–105

```
89 Возвращает GetControlRigPhysicsShow( VisualizationSettings.bShowBodies, CVarControlRigPhysicsShowBodiesOverride) || GetControlRigPhysicsShow( VisualizationSettings.bShowCentreOfMass, CVarControlRigPhysicsShowCentreOfMassOverride) || GetControlRigPhysicsShow( VisualizationSettings.bShowJoints, CVarControlRigPhysicsShowJointsOverride) || GetControlRigPhysicsShow( VisualizationSettings.bShowControls, CVarControlRigPhysicsShowControlsOverride) || GetControlRigPhysicsShow( VisualizationSettings.bShowWorldObjects, CVarControlRigPhysicsShowWorldObjectsOverride) || GetControlRigPhysicsShow( VisualizationSettings.bShowWorldOverlapBox, CVarControlRigPhysicsShowWorldOverlapBoxOverride) || GetControlRigPhysicsShow( VisualizationSettings.bShowActiveContacts, CVarControlRigPhysicsShowActiveContactsOverride) || GetControlRigPhysicsShow( VisualizationSettings.bShowInactiveContacts, CVarControlRigPhysicsShowInactiveContactsOverride)
```

<a id="sym-229680"></a>

## GetColor

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver_Visualization.cpp, строка 108 · function

```
FLinearColor GetColor(bool bIsKinematic,bool bCollides)
```

AST · строки 108–120

```
110 Если (bIsKinematic)
112   Возвращает bCollides ? RigPhysicsSolverDraw::KinematicCollisionColor : RigPhysicsSolverDraw::KinematicNoCollisionColor
115 Иначе
117   Возвращает bCollides ? RigPhysicsSolverDraw::DynamicCollisionColor : RigPhysicsSolverDraw::DynamicNoCollisionColor
```

<a id="sym-229681"></a>

## DrawShapes

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver_Visualization.cpp, строка 123 · function

```
void DrawShapes(FRigVMDrawInterface & DI,const FRigPhysicsVisualizationSettings1 & VisualizationSettings,const bool bIsKinematic,const bool bCollides,const Chaos::FGeometryParticleHandle * Particle,const FTransform & ShapeTransform,const Chaos::FImplicitObject * ImplicitObject,const Chaos::FPerShapeData * Shape)
```

AST · строки 123–236

```
133 Объявляет — using namespace Chaos;
135 Если (!ImplicitObject)
137   Завершает вызов без значения
139 Объявляет — const EImplicitObjectType PackedType = ImplicitObject->GetType();
140 Объявляет — const EImplicitObjectType InnerType = GetInnerType(ImplicitObject->GetType());
144 Если (!ImplicitObject)
146   Завершает вызов без значения
149 Выбор ветви — switch (InnerType)
151   Ветка ImplicitObjectType::Transformed
153     Объявляет — const TImplicitObjectTransformed<FReal, 3>* Transformed = ImplicitObject->GetObject<TImplicitObjectTransformed<FReal, 3>>();
155     Объявляет — FTransform TransformedTransform = FTransform( ShapeTransform.GetRotation() * Transformed->GetTransform().GetRotation(), ShapeTransform.TransformPosition(Transformed->GetTransform().GetLocation()));
158     Вызывает DrawShapes( DI, VisualizationSettings, bIsKinematic, bCollides, Particle, TransformedTransform, Transformed->GetTransformedObject(), Shape)
161     Завершает вызов без значения
163   Ветка ImplicitObjectType::Sphere
165     Объявляет — const Chaos::FSphere* Sphere = ImplicitObject->GetObject<Chaos::FSphere>();
166     Вызывает DI.DrawSphere(ShapeTransform, FTransform(FVec3(Sphere->GetCenterOfMass())), Sphere->GetRadiusf(), GetColor(bIsKinematic, bCollides), VisualizationSettings.LineThickness, VisualizationSettings.ShapeDetail)
169     Выходит из ближайшего цикла или switch — break;
171   Ветка ImplicitObjectType::Box
173     Объявляет — const TBox<FReal, 3>* Box = ImplicitObject->GetObject<TBox<FReal, 3>>();
174     Вызывает DI.DrawBox( FTransform(FQuat::Identity, Box->GetCenter()) * ShapeTransform, FTransform(FQuat::Identity, FVector::ZeroVector, Box->Extents()), GetColor(bIsKinematic, bCollides), VisualizationSettings.LineThickness)
179     Выходит из ближайшего цикла или switch — break;
181   Ветка ImplicitObjectType::Capsule
183     Объявляет — const Chaos::FCapsule* Capsule = ImplicitObject->GetObject<Chaos::FCapsule>();
184     Объявляет — const FQuat Q = FRotationMatrix::MakeFromZ(Capsule->GetAxis()).ToQuat();
185     Вызывает DI.DrawCapsule(ShapeTransform, FTransform(Q, Capsule->GetCenterOfMass()), Capsule->GetRadiusf(), Capsule->GetHeightf(), GetColor(bIsKinematic, bCollides), VisualizationSettings.LineThickness)
189     Выходит из ближайшего цикла или switch — break;
191   Ветка ImplicitObjectType::Convex
195     Объявляет — const FConvex* Convex = nullptr;
196     Если (IsInstanced(PackedType))
198       Если (const auto* Wrapped = ImplicitObject->GetObject<TImplicitObjectInstanced<FConvex>>())
200         Записывает в Convex значение Wrapped->GetInstancedObject()
203     Иначе
203       Если (IsScaled(PackedType))
205         Если (const auto* Wrapped = ImplicitObject->GetObject<TImplicitObjectScaled<FConvex>>())
207           Записывает в Convex значение Wrapped->GetUnscaledObject()
210       Иначе
212         Записывает в Convex значение ImplicitObject->GetObject<FConvex>()
215     Если (Convex)
217       Объявляет — const int32 NumEdges = Convex->NumEdges();
218       Объявляет — TArray<FVector> Endpoints;
219       Вызывает Endpoints.Reserve(NumEdges * 2)
220       Цикл — for (int32 EdgeIndex = 0; EdgeIndex < NumEdges; ++EdgeIndex)
222         Вызывает Endpoints.Add(FVector(Convex->GetVertex(Convex->GetEdgeVertex(EdgeIndex, 0))))
223         Вызывает Endpoints.Add(FVector(Convex->GetVertex(Convex->GetEdgeVertex(EdgeIndex, 1))))
225       Вызывает DI.DrawLines( ShapeTransform, Endpoints, GetColor(bIsKinematic, bCollides), VisualizationSettings.LineThickness)
230     Выходит из ближайшего цикла или switch — break;
232   Ветка default
234     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-229682"></a>

## DrawActor

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver_Visualization.cpp, строка 239 · function

```
void DrawActor(FRigVMDrawInterface & DI,const FRigPhysicsVisualizationSettings1 & VisualizationSettings,const bool bShowCentreOfMass,const FTransform & SpaceTransform,const ImmediatePhysics::FActorHandle & ActorHandle)
```

AST · строки 239–266

```
246 Объявляет — bool bIsKinematic = ActorHandle.GetIsKinematic();
247 Объявляет — bool bCollides = ActorHandle.GetHasCollision();
249 Объявляет — const Chaos::FGeometryParticleHandle* GeometryParticleHandle = ActorHandle.GetParticle();
250 Объявляет — const FTransform ParticleTransform = GeometryParticleHandle->GetTransformXR() * SpaceTransform;
251 Перебор — for (const Chaos::FShapeInstancePtr& ShapeInstance : GeometryParticleHandle->ShapeInstances())
253   Объявляет — const Chaos::FImplicitObject* ImplicitObject = ShapeInstance->GetGeometry();
254   Вызывает DrawShapes( DI, VisualizationSettings, bIsKinematic, bCollides, GeometryParticleHandle, ParticleTransform, ImplicitObject, ShapeInstance.Get())
259 Если (bShowCentreOfMass)
261   Объявляет — float Size = 1.0f * VisualizationSettings.ShapeSize;
262   Вызывает DI.DrawAxes( ParticleTransform, ActorHandle.GetLocalCoMTransform(), Size, VisualizationSettings.LineThickness)
```

<a id="sym-229683"></a>

## GetLimitAngleRadians

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver_Visualization.cpp, строка 278 · function

```
float GetLimitAngleRadians(float LimitAngle,Chaos::EJointMotionType LimitType)
```

AST · строки 278–286

```
280 Выбор ветви — switch (LimitType)
282   Ветка Chaos::EJointMotionType::Free
282     Возвращает UE_PI
283   Ветка Chaos::EJointMotionType::Locked
283     Возвращает 0.f
284   Ветка default
284     Возвращает LimitAngle
```

<a id="sym-229684"></a>

## DrawJoint

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver_Visualization.cpp, строка 289 · function

```
void DrawJoint(FRigVMDrawInterface & DI,const FRigPhysicsVisualizationSettings1 & VisualizationSettings,const FTransform & SpaceTransform,const ImmediatePhysics::FJointHandle & JointHandle,const bool bDrawAsAxes)
```

AST · строки 289–447

```
296 Объявляет — const Chaos::FPBDJointConstraintHandle* ConstraintHandle = JointHandle.GetConstraint();
297 Если (!ConstraintHandle)
299   Завершает вызов без значения
302 Объявляет — const Chaos::TVec2<const ImmediatePhysics_Chaos::FActorHandle*>& ActorHandles = JointHandle.GetActorHandles();
303 Объявляет — const ImmediatePhysics_Chaos::FActorHandle* ChildActor = ActorHandles[0];
304 Объявляет — const ImmediatePhysics_Chaos::FActorHandle* ParentActor = ActorHandles[1];
306 Объявляет — FTransform ChildActorTM = (ChildActor ? ChildActor->GetWorldTransform() : FTransform()) * SpaceTransform;
307 Объявляет — FTransform ParentActorTM = (ParentActor ? ParentActor->GetWorldTransform() : FTransform()) * SpaceTransform;
309 Объявляет — bool bChildIsKinematic = ChildActor ? ChildActor->GetIsKinematic() : true;
310 Объявляет — bool bParentIsKinematic = ParentActor ? ParentActor->GetIsKinematic() : true;
312 Объявляет — float Size = 5.0f * VisualizationSettings.ShapeSize;
314 Объявляет — const Chaos::FPBDJointSettings& JointSettings = ConstraintHandle->GetSettings();
316 Объявляет — FTransform DialFrame = JointSettings.ConnectorTransforms[0] * ChildActorTM;
317 Объявляет — FTransform LimitFrame = JointSettings.ConnectorTransforms[1] * ParentActorTM;
319 Если (bDrawAsAxes)
321   Вызывает DI.DrawAxes( FTransform(JointSettings.AngularDrivePositionTarget, JointSettings.LinearDrivePositionTarget) * LimitFrame, FTransform(), Size, VisualizationSettings.LineThickness * 2)
324   Вызывает DI.DrawAxes(DialFrame, FTransform(), Size, VisualizationSettings.LineThickness)
331 Объявляет — FVector LimitAngleRadians( GetLimitAngleRadians(JointSettings.AngularLimits[0], JointSettings.AngularMotionTypes[0]), GetLimitAngleRadians(JointSettings.AngularLimits[2], JointSettings.AngularMotionTypes[2]), GetLimitAngleRadians(JointSettings.AngularLimits[1], JointSettings.AngularMotionTypes[1]) );
337 Объявляет — Chaos::FReal TwistAngle, Swing1Angle, Swing2Angle;
338 Объявляет — const FQuat LimitQ = LimitFrame.GetRotation();
339 Объявляет — FQuat DialQ = DialFrame.GetRotation();
340 Вызывает DialQ.EnforceShortestArcWith(LimitQ)
341 Вызывает Chaos::FPBDJointUtilities::GetSwingTwistAngles(LimitQ, DialQ, TwistAngle, Swing1Angle, Swing2Angle)
343 Объявляет — bool bDrawViolatedLimits = true;
345 Объявляет — bool bTwistViolated = false;
346 Объявляет — bool bSwing1Violated = false;
347 Объявляет — bool bSwing2Violated = false;
349 Если (bDrawViolatedLimits)
351   Записывает в bTwistViolated значение JointSettings.AngularMotionTypes[TwistIndex] == Chaos::EJointMotionType::Limited && FMath::Abs(TwistAngle) > LimitAngleRadians[0]
354   Записывает в bSwing1Violated значение JointSettings.AngularMotionTypes[Swing1Index] == Chaos::EJointMotionType::Limited && FMath::Abs(Swing1Angle) > LimitAngleRadians[1]
357   Записывает в bSwing2Violated значение JointSettings.AngularMotionTypes[Swing2Index] == Chaos::EJointMotionType::Limited && FMath::Abs(Swing2Angle) > LimitAngleRadians[2]
361 Объявляет — const bool bLockSwing1 = JointSettings.AngularMotionTypes[Swing1Index] == Chaos::EJointMotionType::Locked;
362 Объявляет — const bool bLockSwing2 = JointSettings.AngularMotionTypes[Swing2Index] == Chaos::EJointMotionType::Locked;
363 Объявляет — const bool bLockAllSwing = bLockSwing1 && bLockSwing2;
365 Вызывает check(GEngine->ConstraintLimitMaterialX && GEngine->ConstraintLimitMaterialY && GEngine->ConstraintLimitMaterialZ)
366 Объявляет — static UMaterialInterface* LimitMaterialX = GEngine->ConstraintLimitMaterialX;
367 Объявляет — static UMaterialInterface* LimitMaterialXAxis = GEngine->ConstraintLimitMaterialXAxis;
368 Объявляет — static UMaterialInterface* LimitMaterialY = GEngine->ConstraintLimitMaterialY;
369 Объявляет — static UMaterialInterface* LimitMaterialYAxis = GEngine->ConstraintLimitMaterialYAxis;
370 Объявляет — static UMaterialInterface* LimitMaterialZ = GEngine->ConstraintLimitMaterialZ;
371 Объявляет — static UMaterialInterface* LimitMaterialZAxis = GEngine->ConstraintLimitMaterialZAxis;
373 Объявляет — float ArrowLength = Size * 1.05f;
376 Если (!bLockAllSwing)
378   Если (JointSettings.AngularMotionTypes[Swing1Index] == Chaos::EJointMotionType::Free && JointSettings.AngularMotionTypes[Swing2Index] == Chaos::EJointMotionType::Free)
381     Вызывает DI.DrawSphere(LimitFrame, FTransform(), Size * 0.2f, FColor::White, VisualizationSettings.LineThickness, VisualizationSettings.ShapeDetail)
384   Иначе
386     Объявляет — FTransform ConeLimitTM = LimitFrame;
387     Вызывает ConeLimitTM.SetScale3D(FVector(Size))
388     Объявляет — const float Swing1LimitAngle = LimitAngleRadians[Swing1Index];
389     Объявляет — const float Swing2LimitAngle = LimitAngleRadians[Swing2Index];
390     Вызывает DI.DrawCone( ConeLimitTM, FTransform(), Swing1LimitAngle, Swing2LimitAngle, VisualizationSettings.ShapeDetail, true, FColor::Red, LimitMaterialX->GetRenderProxy(), VisualizationSettings.LineThickness)
397   Вызывает DI.DrawArrow(FTransform(LimitFrame.GetTranslation()), DialFrame.GetUnitAxis(EAxis::X) * ArrowLength, DialFrame.GetUnitAxis(EAxis::Y), FColor::Red, VisualizationSettings.LineThickness)
401   Если (bSwing1Violated || bSwing2Violated)
405     Вызывает DI.DrawSphere(FTransform( DialFrame.GetRotation(), LimitFrame.GetTranslation() + DialFrame.GetUnitAxis(EAxis::X) * ArrowLength), FTransform(), ArrowLength * 0.01f, FColor::Orange, VisualizationSettings.LineThickness * 4)
415 Если (JointSettings.AngularMotionTypes[TwistIndex] != Chaos::EJointMotionType::Locked)
418   Объявляет — FTransform ConeLimitTM = LimitFrame;
419   Вызывает ConeLimitTM.SetScale3D(FVector(Size))
420   Объявляет — const float TwistLimitAngle = LimitAngleRadians[TwistIndex];
421   Вызывает DI.DrawCone(ConeLimitTM, FTransform( FQuat::MakeFromRotationVector(FVector(0, 1, 0) * -HALF_PI) * FQuat::MakeFromRotationVector(FVector(0, 0, 1) * HALF_PI)), TwistLimitAngle, 0.0f, VisualizationSettings.ShapeDetail, true, FColor::Green, LimitMaterialYAxis->GetRenderProxy(), VisualizationSettings.LineThickness)
429   Объявляет — FQuat Rot(LimitFrame.GetUnitAxis(EAxis::X), TwistAngle);
430   Объявляет — FVector TwistArrow = Rot * LimitFrame.GetUnitAxis(EAxis::Y);
431   Объявляет — FVector TwistSideDir = FVector::CrossProduct(LimitFrame.GetUnitAxis(EAxis::Z), TwistArrow);
433   Вызывает DI.DrawArrow(FTransform(LimitFrame.GetTranslation()), TwistArrow * ArrowLength, TwistSideDir, FColor::Green, VisualizationSettings.LineThickness)
437   Если (bTwistViolated)
439     Вызывает DI.DrawSphere(FTransform( DialFrame.GetRotation(), LimitFrame.GetTranslation() + TwistArrow * ArrowLength), FTransform(), ArrowLength * 0.01f, FColor::Orange, VisualizationSettings.LineThickness * 4)
```

<a id="sym-229685"></a>

## IsConstraintDriveActive

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver_Visualization.cpp, строка 450 · function

```
bool IsConstraintDriveActive(const Chaos::FPBDJointConstraintHandle & Constraint)
```

AST · строки 450–476

```
452 Объявляет — const Chaos::FPBDJointSettings& Settings = Constraint.GetSettings();
453 Если (Settings.bAngularSLerpPositionDriveEnabled || Settings.bAngularSwingPositionDriveEnabled || Settings.bAngularTwistPositionDriveEnabled)
455   Если (Settings.AngularDriveStiffness.SizeSquared() > 0.0)
457     Возвращает true
460 Если (Settings.bAngularSLerpVelocityDriveEnabled || Settings.bAngularSwingVelocityDriveEnabled || Settings.bAngularTwistVelocityDriveEnabled)
462   Если (Settings.AngularDriveDamping.SizeSquared() > 0.0)
464     Возвращает true
467 Если (Settings.bLinearPositionDriveEnabled.Max() && Settings.LinearDriveStiffness.SizeSquared() > 0.0)
469   Возвращает true
471 Если (Settings.bLinearVelocityDriveEnabled.Max() && Settings.LinearDriveDamping.SizeSquared() > 0.0)
473   Возвращает true
475 Возвращает false
```

<a id="sym-229686"></a>

## FRigPhysicsSolver::Draw

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver_Visualization.cpp, строка 479 · function

```
void FRigPhysicsSolver::Draw(FRigVMDrawInterface * DI,const FRigPhysicsSolverSettings & SolverSettings,const FRigPhysicsVisualizationSettings1 & VisualizationSettings,const UWorld * DebugWorld) const
```

AST с фрагментами · строки 479–639

```
485 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
486 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RigPhysics_Draw)
489 Объявляет — UE::TScopeLock<FTransactionallySafeCriticalSection> Lock(*SimulationMutex.Get());
491 Ветка препроцессора — #if CHAOS_DEBUG_DRAW
493   Если (DebugWorld && DebugWorld->GetPhysicsScene() && DebugWorld->GetPhysicsScene()->GetDebugDrawScene())
495     Вызывает Simulation->SetDebugDrawScene(FString("ControlRig"), DebugWorld->GetPhysicsScene()->GetDebugDrawScene())
496     Вызывает Simulation->DebugDraw()
500 Если (!DI)
502   Завершает вызов без значения
507 Объявляет — const FTransform SpaceTransform = ConvertSimSpaceTransformToComponentSpace(SolverSettings, FTransform());
510 Объявляет — const bool bShowBodies = GetControlRigPhysicsShow( VisualizationSettings.bShowBodies, CVarControlRigPhysicsShowBodiesOverride);
512 Объявляет — const bool bShowCentreOfMass = GetControlRigPhysicsShow( VisualizationSettings.bShowCentreOfMass, CVarControlRigPhysicsShowCentreOfMassOverride);
514 Объявляет — const bool bShowJoints = GetControlRigPhysicsShow( VisualizationSettings.bShowJoints, CVarControlRigPhysicsShowJointsOverride);
516 Объявляет — const bool bShowControls = GetControlRigPhysicsShow( VisualizationSettings.bShowControls, CVarControlRigPhysicsShowControlsOverride);
518 Объявляет — const bool bShowWorldObjects = GetControlRigPhysicsShow( VisualizationSettings.bShowWorldObjects, CVarControlRigPhysicsShowWorldObjectsOverride);
520 Объявляет — const bool bShowWorldOverlapBox = GetControlRigPhysicsShow( VisualizationSettings.bShowWorldOverlapBox, CVarControlRigPhysicsShowWorldOverlapBoxOverride);
522 Объявляет — const bool bShowActiveContacts = GetControlRigPhysicsShow( VisualizationSettings.bShowActiveContacts, CVarControlRigPhysicsShowActiveContactsOverride);
524 Объявляет — const bool bShowInactiveContacts = GetControlRigPhysicsShow( VisualizationSettings.bShowInactiveContacts, CVarControlRigPhysicsShowInactiveContactsOverride);
527 Если (bShowBodies)
529   Если (CollisionActorHandle)
531     Вызывает DrawActor(*DI, VisualizationSettings, bShowCentreOfMass, SpaceTransform, *CollisionActorHandle)
534   Перебор — for (const TPair<FRigComponentKey, FRigBodyRecord>& BodyRecordPair : BodyRecords)
536     Объявляет — const FRigBodyRecord& Record = BodyRecordPair.Value;
537     Если (const ImmediatePhysics::FActorHandle* ActorHandle = Record.ActorHandle)
539       Вызывает DrawActor(*DI, VisualizationSettings, bShowCentreOfMass, SpaceTransform, *ActorHandle)
544 Если (bShowJoints)
546   Перебор — for (const TPair<FRigComponentKey, FRigJointRecord>& JointRecordPair : JointRecords)
548     Объявляет — const FRigJointRecord& Record = JointRecordPair.Value;
549     Если (const ImmediatePhysics::FJointHandle* JointHandle = Record.JointHandle)
551       Вызывает DrawJoint(*DI, VisualizationSettings, SpaceTransform, *JointHandle, false)
556 Если (bShowControls)
558   Перебор — for (const TPair<FRigComponentKey, FRigControlRecord>& ControlRecordPair : ControlRecords)
560     Объявляет — const FRigControlRecord& Record = ControlRecordPair.Value;
561     Если (const ImmediatePhysics::FJointHandle* JointHandle = Record.JointHandle)
563       Если (const Chaos::FPBDJointConstraintHandle* Constraint = JointHandle->GetConstraint())
565         Если (IsConstraintDriveActive(*Constraint))
567           Вызывает DrawJoint(*DI, VisualizationSettings, SpaceTransform, *JointHandle, true)
574 Если (bShowWorldOverlapBox)
576   Если (WorldOverlapBox.IsValid)
579     Объявляет — FTransform BoxRelWorldTM(FQuat::Identity, WorldOverlapBox.GetCenter());
580     Объявляет — FTransform BoxRelComponentTM = BoxRelWorldTM.GetRelativeTransform(SimulationSpaceState.ComponentTM);
581     Вызывает DI->DrawBox( BoxRelComponentTM, FTransform(FQuat::Identity, FVector::ZeroVector, WorldOverlapBox.GetSize()), FColor::Green, VisualizationSettings.LineThickness)
589 Если (bShowWorldObjects)
591   Перебор — for (TPair<FWorldObjectKey, FWorldObject>& WorldObjectPair : *WorldObjects.Get())
593     Объявляет — FWorldObject& WorldObject = WorldObjectPair.Value;
594     Если (WorldObject.ActorHandle)
596       Вызывает DrawActor(*DI, VisualizationSettings, bShowCentreOfMass, SpaceTransform, *WorldObject.ActorHandle)
601 Если (bShowActiveContacts || bShowInactiveContacts)
603   Вызывает Simulation->VisitCollisions( [DI, &SpaceTransform, &VisualizationSettings, bShowActiveContacts, bShowInactiveContacts] (const ImmediatePhysics::FSimulation::FCollisionData& Collision) { using namespace Chaos; bool bIsActive = Collision.GetCollisionAccumulatedImpulse().IsZero(); if ((bIsActive && bShowActiveContacts) || (!bIsActive && bShowInactiveContacts)) { float Size = 5.0f * VisualizationSettings.ShapeSize; int32 NumManifoldPoints = Collision.GetNumManifoldPoints(); for (int32 PointIndex = 0; PointIndex != NumManifoldPoints; ++PointIndex) { Chaos::FRealSingle Depth; Chaos::FVec3 PlaneNormal; Chaos::FVec3 PointLocation; Chaos::FVec3 PlaneLocation; Collision.GetManifoldPointData( PointIndex, Depth, PlaneNormal, PointLocation, PlaneLocation); const FVec3 PointPlaneLocation = PointLocation - FVec3::DotProduct(PointLocation - PlaneLocation, PlaneNormal) * PlaneNormal; FMatrix Axes = FRotationMatrix::MakeFromZ(PlaneNormal); FTransform TM(Axes); TM.SetTranslation(PointPlaneLocation); DI->DrawCircle( SpaceTransform, TM, Size, bIsActive ? RigPhysicsSolverDraw::ActiveContactColor : RigPhysicsSolverDraw::InactiveContactColor, VisualizationSettings.LineThickness, VisualizationSettings.ShapeDetail); } } }, Chaos::ECollisionVisitorFlags::VisitDefault)
```

<a id="sym-229687"></a>

## FRigPhysicsSolver::Draw::__anon418d9d490202

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver_Visualization.cpp, строка 606 · function

```
FRigPhysicsSolver::Draw::__anon418d9d490202(const ImmediatePhysics::FSimulation::FCollisionData& Collision)
```

Лямбда AST · строки 606–637

```
604 Захват лямбды — [DI, &SpaceTransform, &VisualizationSettings, bShowActiveContacts, bShowInactiveContacts]
607 Объявляет — using namespace Chaos;
609 Объявляет — bool bIsActive = Collision.GetCollisionAccumulatedImpulse().IsZero();
610 Если ((bIsActive && bShowActiveContacts) || (!bIsActive && bShowInactiveContacts))
612   Объявляет — float Size = 5.0f * VisualizationSettings.ShapeSize;
614   Объявляет — int32 NumManifoldPoints = Collision.GetNumManifoldPoints();
615   Цикл — for (int32 PointIndex = 0; PointIndex != NumManifoldPoints; ++PointIndex)
617     Объявляет — Chaos::FRealSingle Depth;
618     Объявляет — Chaos::FVec3 PlaneNormal;
619     Объявляет — Chaos::FVec3 PointLocation;
620     Объявляет — Chaos::FVec3 PlaneLocation;
621     Вызывает Collision.GetManifoldPointData( PointIndex, Depth, PlaneNormal, PointLocation, PlaneLocation)
624     Объявляет — const FVec3 PointPlaneLocation = PointLocation - FVec3::DotProduct(PointLocation - PlaneLocation, PlaneNormal) * PlaneNormal;
627     Объявляет — FMatrix Axes = FRotationMatrix::MakeFromZ(PlaneNormal);
628     Объявляет — FTransform TM(Axes);
629     Вызывает TM.SetTranslation(PointPlaneLocation)
631     Вызывает DI->DrawCircle( SpaceTransform, TM, Size, bIsActive ? RigPhysicsSolverDraw::ActiveContactColor : RigPhysicsSolverDraw::InactiveContactColor, VisualizationSettings.LineThickness, VisualizationSettings.ShapeDetail)
```

<a id="sym-229688"></a>

## __anon6f3bcd490111::IsBodyDesiredInSim

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver_WorldObjects.cpp, строка 24 · function

```
bool __anon6f3bcd490111::IsBodyDesiredInSim(const FBodyInstance * Body,bool bPhysicsCollision,bool bQueryCollision,bool bProbeCollision)
```

AST · строки 24–31

```
26 Объявляет — const ECollisionEnabled::Type CollisionEnabled = Body->GetCollisionEnabled();
28 Возвращает (bPhysicsCollision && CollisionEnabledHasPhysics(CollisionEnabled)) || (bQueryCollision && CollisionEnabledHasQuery(CollisionEnabled)) || (bProbeCollision && CollisionEnabledHasProbe(CollisionEnabled))
```

<a id="sym-229689"></a>

## FRigPhysicsSolver::UpdateWorldObjectsPrePhysics

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver_WorldObjects.cpp, строка 36 · function

```
void FRigPhysicsSolver::UpdateWorldObjectsPrePhysics(const FRigPhysicsSolverSettings & SolverSettings)
```

AST с фрагментами · строки 36–107

```
38 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
39 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RigPhysics_UpdateWorldObjectsPrePhysics)
41 Если (SolverSettings.WorldCollisionType == ERigPhysicsWorldCollisionType::None)
43   Перебор — for (TPair<FWorldObjectKey, FWorldObject>& WorldObjectPair : *WorldObjects.Get())
45     Объявляет — FWorldObject& WorldObject = WorldObjectPair.Value;
46     Если (WorldObject.ActorHandle)
48       Вызывает UE_LOGF(LogRigPhysics, Warning, "Expiring world object %ls", *WorldObject.ActorHandle->GetName().ToString())
51       Вызывает Simulation->DestroyActor(WorldObject.ActorHandle)
54   Вызывает WorldObjects->Reset()
56 Иначе
58   Объявляет — TArray<FWorldObjectKey> EntriesToRemove;
59   Перебор — for (TPair<FWorldObjectKey, FWorldObject>& WorldObjectPair : *WorldObjects.Get())
61     Объявляет — FWorldObject& WorldObject = WorldObjectPair.Value;
62     Если (WorldObject.GetExpired(UpdateCounter))
64       Если (WorldObject.ActorHandle)
66         Вызывает UE_LOGF(LogRigPhysics, Log, "Expiring world object %ls", *WorldObject.ActorHandle->GetName().ToString())
69         Вызывает Simulation->DestroyActor(WorldObject.ActorHandle)
70         Записывает в WorldObject.ActorHandle значение nullptr
72       Вызывает EntriesToRemove.Add(WorldObjectPair.Key)
75   Перебор — for (const FWorldObjectKey& EntryToRemove : EntriesToRemove)
77     Вызывает WorldObjects->Remove(EntryToRemove)
81 Перебор — for (TPair<FWorldObjectKey, FWorldObject>& WorldObjectPair : *WorldObjects.Get())
83   Объявляет — FWorldObject& WorldObject = WorldObjectPair.Value;
84   Объявляет — FTransform SimSpaceTM = ConvertWorldTransformToSimSpace(SolverSettings, WorldObject.ComponentWorldTransform);
86   Если (ensure(WorldObject.ActorHandle != nullptr))
88     Если (WorldObject.LastSeenUpdateCounter == -1)
90       Вызывает UE_LOGF(LogRigPhysics, Log, "Adding object %ls", *WorldObject.ActorHandle->GetName().ToString())
96       Вызывает WorldObject.ActorHandle->InitWorldTransform(SimSpaceTM)
99       Записывает в WorldObject.LastSeenUpdateCounter значение UpdateCounter
101     Иначе
103       Вызывает WorldObject.ActorHandle->SetKinematicTarget(SimSpaceTM)
```

<a id="sym-229690"></a>

## FRigPhysicsSolver::UpdateWorldObjectsPostPhysics

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver_WorldObjects.cpp, строка 112 · function

```
void FRigPhysicsSolver::UpdateWorldObjectsPostPhysics(const UWorld * World,const FRigPhysicsSolverSettings & SolverSettings,const AActor * OwningActorPtr)
```

AST с фрагментами · строки 112–329

```
115 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
116 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RigPhysics_UpdateWorldObjectsPostPhysics)
118 Записывает в WorldOverlapBox значение FBox()
119 Если (SolverSettings.WorldCollisionType == ERigPhysicsWorldCollisionType::None)
121   Завершает вызов без значения
125 Объявляет — const FTransform SpaceTransform = ConvertSimSpaceTransformToComponentSpace(SolverSettings, FTransform()) * SimulationSpaceState.ComponentTM;
127 Перебор — for (TPair<FRigComponentKey, FRigBodyRecord>& BodyRecordPair : BodyRecords)
129   Объявляет — const FRigComponentKey& ComponentKey = BodyRecordPair.Key;
130   Объявляет — const FRigBodyRecord& Record = BodyRecordPair.Value;
132   Если (const ImmediatePhysics::FActorHandle* ActorHandle = Record.ActorHandle)
134     Если (!ActorHandle->GetIsKinematic())
136       Объявляет — const Chaos::FGeometryParticleHandle* GeometryParticleHandle = ActorHandle->GetParticle();
137       Объявляет — const FTransform ParticleTransform = GeometryParticleHandle->GetTransformXR() * SpaceTransform;
139       Объявляет — const auto& AABB = GeometryParticleHandle->LocalBounds();
140       Если (!AABB.IsEmpty())
142         Цикл — for (int32 Index = 0; Index != 8; ++Index)
144           Обновляет WorldOverlapBox операцией += с ParticleTransform.TransformPosition(AABB.GetVertex(Index))
151 Если (!WorldOverlapBox.IsValid)
153   Завершает вызов без значения
156 Объявляет — TWeakPtr<TMap<FWorldObjectKey, FWorldObject>> WeakWorldObjects = WorldObjects;
157 Объявляет — int64 UpdateCounterCopy = UpdateCounter;
158 Объявляет — const AActor* OwningActorPtrCopy = OwningActorPtr;
159 Объявляет — TSharedPtr<ImmediatePhysics::FSimulation> SimulationCopy = Simulation;
161 Объявляет — const TWeakObjectPtr<const UWorld> WeakWorld = World;
163 Объявляет — FVector NewHalfExtent = WorldOverlapBox.GetExtent() * SolverSettings.WorldCollisionBoundsExpansion;
164 Объявляет — FVector OverlapAABoxCenter = WorldOverlapBox.GetCenter();
165 Записывает в WorldOverlapBox значение FBox(OverlapAABoxCenter - NewHalfExtent, OverlapAABoxCenter + NewHalfExtent)
166 Объявляет — FCollisionShape OverlapAABox = FCollisionShape::MakeBox(NewHalfExtent);
168 Объявляет — FCollisionQueryParams QueryParams = FCollisionQueryParams( SCENE_QUERY_STAT(ControlRigPhysicsFindGeometry), /*bTraceComplex=*/false);
170 Записывает в QueryParams.MobilityType значение EQueryMobilityType::Any
172 Объявляет — FCollisionObjectQueryParams ObjectQueryParams;
173 Выбор ветви — switch (SolverSettings.WorldCollisionType)
175   Ветка ERigPhysicsWorldCollisionType::Static
176     Записывает в ObjectQueryParams значение FCollisionObjectQueryParams(FCollisionObjectQueryParams::InitType::AllStaticObjects)
176     Выходит из ближайшего цикла или switch — break;
177   Ветка ERigPhysicsWorldCollisionType::Dynamic
178     Записывает в ObjectQueryParams значение FCollisionObjectQueryParams(FCollisionObjectQueryParams::InitType::AllDynamicObjects)
178     Выходит из ближайшего цикла или switch — break;
179   Ветка ERigPhysicsWorldCollisionType::All
180     Записывает в ObjectQueryParams значение FCollisionObjectQueryParams(FCollisionObjectQueryParams::InitType::AllObjects)
180     Выходит из ближайшего цикла или switch — break;
181   Ветка default
182     Выходит из ближайшего цикла или switch — break;
186 Объявляет — const bool bWorldCollisionIncPhysics = SolverSettings.bWorldCollisionIncludePhysics;
187 Объявляет — const bool bWorldCollisionIncQuery = SolverSettings.bWorldCollisionIncludeQuery;
188 Объявляет — const bool bWorldCollisionIncProbe = SolverSettings.bWorldCollisionIncludeProbe;
193 Если (ObjectQueryParams.GetObjectTypesToQuery())
197   Объявляет — TWeakPtr<FTransactionallySafeCriticalSection> WeakSimulationMutex = SimulationMutex;
199   Объявляет — auto TaskBody = [WeakSimulationMutex, WeakWorld, WeakWorldObjects, OverlapAABox, OverlapAABoxCenter, QueryParams, ObjectQueryParams, UpdateCounterCopy, OwningActorPtrCopy, SimulationCopy, bWorldCollisionIncPhysics, bWorldCollisionIncQuery, bWorldCollisionIncProbe]() { if (TSharedPtr<FTransactionallySafeCriticalSection> SimulationMutex = WeakSimulationMutex.Pin()) { UE::TScopeLock<FTransactionallySafeCriticalSection> Lock(*SimulationMutex.Get()); if (TStrongObjectPtr<const UWorld> World = WeakWorld.Pin()) { if (TSharedPtr<TMap<FWorldObjectKey, FWorldObject>> WorldObjects = WeakWorldObjects.Pin()) { TArray<FOverlapResult> Overlaps; World->OverlapMultiByObjectType( Overlaps, OverlapAABoxCenter, FQuat::Identity, ObjectQueryParams, OverlapAABox, QueryParams); for (const FOverlapResult& Overlap : Overlaps) { if (UPrimitiveComponent* OverlapComp = Overlap.GetComponent()) { if (!IsValid(OverlapComp)) { continue; } // For instanced static mesh components, each overlap result // corresponds to a specific instance via Overlap.ItemIndex. // The component-level BodyInstance has null BodySetup and no // physics actor, so we must use the per-instance body instead. int32 OverlapInstanceIndex = INDEX_NONE; if (OverlapComp->IsA<UInstancedStaticMeshComponent>()) { OverlapInstanceIndex = Overlap.ItemIndex; } // Use a per-instance composite key for ISM so each instance // gets its own FWorldObject entry. FWorldObjectKey Key(OverlapComp->GetUniqueID(), OverlapInstanceIndex); FWorldObject* WorldObject = WorldObjects->Find(Key); if (!WorldObject) { if (!OverlapComp->GetOwner() || OverlapComp->GetOwner() == OwningActorPtrCopy) { continue; } const FBodyInstance* BodyInstanceToUse = OverlapComp->GetBodyInstance(NAME_None, false, OverlapInstanceIndex); if (BodyInstanceToUse == nullptr || !BodyInstanceToUse->IsValidBodyInstance()) { continue; } // New object - add it to the sim if it has the desired collision settings if (IsBodyDesiredInSim(BodyInstanceToUse, bWorldCollisionIncPhysics, bWorldCollisionIncQuery, bWorldCollisionIncProbe)) { // Chaos holds scale separately to the world transform of the body FTransform TransformToUse = BodyInstanceToUse->GetUnrealWorldTransform(); TransformToUse.SetScale3D(BodyInstanceToUse->Scale3D); WorldObject = &WorldObjects->Add(Key, FWorldObject()); WorldObject->WorldPrimitiveComponent = OverlapComp; WorldObject->InstanceBodyIndex = OverlapInstanceIndex; // Note that we need to create the simulation actor here, even // though we're in the game thread, so we can copy data out of the
											// object. This should be safe because we only run this task after
											// we've finished using the simulation in the worker thread. WorldObject->ActorHandle = SimulationCopy->CreateActor( ImmediatePhysics::MakeKinematicActorSetup( BodyInstanceToUse, TransformToUse)); if (WorldObject->ActorHandle) { #if WITH_EDITOR WorldObject->ActorHandle->SetName(*OverlapComp->GetOwner()->GetActorLabel()); #endif SimulationCopy->AddToCollidingPairs(WorldObject->ActorHandle); } WorldObject->ComponentWorldTransform = TransformToUse; // Flag that the simulation TM needs to be set, rather // than using a kinematic target. WorldObject->LastSeenUpdateCounter = -1; } } else { if (TStrongObjectPtr<UPrimitiveComponent> WPC = WorldObject->WorldPrimitiveComponent.Pin()) { FBodyInstance* BodyInstanceToUse = WPC->GetBodyInstance(NAME_None, false, WorldObject->InstanceBodyIndex); if (BodyInstanceToUse == nullptr || !BodyInstanceToUse->IsValidBodyInstance()) { // Instance has no valid physics body continue; } // Chaos holds scale separately to the world transform FTransform TransformToUse = BodyInstanceToUse->GetUnrealWorldTransform(); TransformToUse.SetScale3D(BodyInstanceToUse->Scale3D); WorldObject->ComponentWorldTransform = TransformToUse; WorldObject->LastSeenUpdateCounter = UpdateCounterCopy; } } } } } } } };
316   Ветка препроцессора — #if WITH_EDITOR
317     Если (IsInGameThread())
319       Вызывает TaskBody()
321     Иначе
323       Вызывает AsyncTask(ENamedThreads::GameThread, MoveTemp(TaskBody))
325     Ветка препроцессора — #else
326       Вызывает AsyncTask(ENamedThreads::GameThread, MoveTemp(TaskBody))
```

<a id="sym-229691"></a>

## FRigPhysicsSolver::UpdateWorldObjectsPostPhysics::__anon6f3bcd490202

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Private/RigPhysicsSolver_WorldObjects.cpp, строка 203 · function

```
FRigPhysicsSolver::UpdateWorldObjectsPostPhysics::__anon6f3bcd490202()
```

Лямбда AST · строки 203–315

```
200 Захват лямбды — [WeakSimulationMutex, WeakWorld, WeakWorldObjects, OverlapAABox, OverlapAABoxCenter, QueryParams, ObjectQueryParams, UpdateCounterCopy, OwningActorPtrCopy, SimulationCopy, bWorldCollisionIncPhysics, bWorldCollisionIncQuery, bWorldCollisionIncProbe]
204 Если (TSharedPtr<FTransactionallySafeCriticalSection> SimulationMutex = WeakSimulationMutex.Pin())
206   Объявляет — UE::TScopeLock<FTransactionallySafeCriticalSection> Lock(*SimulationMutex.Get());
208   Если (TStrongObjectPtr<const UWorld> World = WeakWorld.Pin())
210     Если (TSharedPtr<TMap<FWorldObjectKey, FWorldObject>> WorldObjects = WeakWorldObjects.Pin())
212       Объявляет — TArray<FOverlapResult> Overlaps;
213       Вызывает World->OverlapMultiByObjectType( Overlaps, OverlapAABoxCenter, FQuat::Identity, ObjectQueryParams, OverlapAABox, QueryParams)
217       Перебор — for (const FOverlapResult& Overlap : Overlaps)
219         Если (UPrimitiveComponent* OverlapComp = Overlap.GetComponent())
221           Если (!IsValid(OverlapComp))
223             Переходит к следующей итерации — continue;
230           Объявляет — int32 OverlapInstanceIndex = INDEX_NONE;
231           Если (OverlapComp->IsA<UInstancedStaticMeshComponent>())
233             Записывает в OverlapInstanceIndex значение Overlap.ItemIndex
238           Объявляет — FWorldObjectKey Key(OverlapComp->GetUniqueID(), OverlapInstanceIndex);
240           Объявляет — FWorldObject* WorldObject = WorldObjects->Find(Key);
241           Если (!WorldObject)
243             Если (!OverlapComp->GetOwner() || OverlapComp->GetOwner() == OwningActorPtrCopy)
245               Переходит к следующей итерации — continue;
248             Объявляет — const FBodyInstance* BodyInstanceToUse = OverlapComp->GetBodyInstance(NAME_None, false, OverlapInstanceIndex);
249             Если (BodyInstanceToUse == nullptr || !BodyInstanceToUse->IsValidBodyInstance())
251               Переходит к следующей итерации — continue;
255             Если (IsBodyDesiredInSim(BodyInstanceToUse, bWorldCollisionIncPhysics, bWorldCollisionIncQuery, bWorldCollisionIncProbe))
258               Объявляет — FTransform TransformToUse = BodyInstanceToUse->GetUnrealWorldTransform();
259               Вызывает TransformToUse.SetScale3D(BodyInstanceToUse->Scale3D)
261               Записывает в WorldObject значение &WorldObjects->Add(Key, FWorldObject())
263               Записывает в WorldObject->WorldPrimitiveComponent значение OverlapComp
264               Записывает в WorldObject->InstanceBodyIndex значение OverlapInstanceIndex
271               Записывает в WorldObject->ActorHandle значение SimulationCopy->CreateActor( ImmediatePhysics::MakeKinematicActorSetup( BodyInstanceToUse, TransformToUse))
275               Если (WorldObject->ActorHandle)
277                 Ветка препроцессора — #if WITH_EDITOR
278                   Вызывает WorldObject->ActorHandle->SetName(*OverlapComp->GetOwner()->GetActorLabel())
280                 Вызывает SimulationCopy->AddToCollidingPairs(WorldObject->ActorHandle)
282               Записывает в WorldObject->ComponentWorldTransform значение TransformToUse
286               Записывает в WorldObject->LastSeenUpdateCounter значение -1
289           Иначе
291             Если (TStrongObjectPtr<UPrimitiveComponent> WPC = WorldObject->WorldPrimitiveComponent.Pin())
294               Объявляет — FBodyInstance* BodyInstanceToUse = WPC->GetBodyInstance(NAME_None, false, WorldObject->InstanceBodyIndex);
296               Если (BodyInstanceToUse == nullptr || !BodyInstanceToUse->IsValidBodyInstance())
299                 Переходит к следующей итерации — continue;
303               Объявляет — FTransform TransformToUse = BodyInstanceToUse->GetUnrealWorldTransform();
304               Вызывает TransformToUse.SetScale3D(BodyInstanceToUse->Scale3D)
306               Записывает в WorldObject->ComponentWorldTransform значение TransformToUse
307               Записывает в WorldObject->LastSeenUpdateCounter значение UpdateCounterCopy
```

<a id="sym-229692"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/ControlRigPhysicsModule.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogControlRigPhysics,Warning,Warning)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-229693"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/ControlRigPhysicsModule.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogControlRigPhysics,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-229694"></a>

## FControlRigPhysicsModule::StartupModule

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/ControlRigPhysicsModule.h, строка 20 · prototype

```
void FControlRigPhysicsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0230.md#sym-229409)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-229695"></a>

## FControlRigPhysicsModule::ShutdownModule

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/ControlRigPhysicsModule.h, строка 21 · prototype

```
void FControlRigPhysicsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0230.md#sym-229410)

<a id="sym-229696"></a>

## FRigPhysicsBodyComponent::DECLARE_RIG_COMPONENT_METHODS

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsBodyComponent.h, строка 18 · prototype

```
FRigPhysicsBodyComponent::DECLARE_RIG_COMPONENT_METHODS(FRigPhysicsBodyComponent)
```

[Одноимённые определения макроса](macros.md#macro-358)

<a id="sym-229697"></a>

## FRigPhysicsBodyComponent::AutoCalculateCollision

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsBodyComponent.h, строка 56 · prototype

```
UE_API void FRigPhysicsBodyComponent::AutoCalculateCollision(URigHierarchy * Hierarchy,float MinAspectRatio=0.25f,float MinSize=0.0f)
```

[Разбор связанной реализации](symbols-0230.md#sym-229415)

Комментарий исходника

```
Removes any existing collision, and replaces it with a shape calculated from the joint
positions (if possible). The shape will be a single box when there are enough joints, but
when there are only a few joints it may be a sphere or capsule, depending on what is most appropriate.

@param Hierarchy The hierarchy - the joint positions will be used to calculate the shape.
@param MinAspectRatio The minimum box extent, as a proportion of the maximum box extent.
@param MinSize The minimum size (in each dimension) of the created shape.
```

<a id="sym-229698"></a>

## FRigPhysicsBodyComponent::Save

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsBodyComponent.h, строка 58 · prototype

```
UE_API void FRigPhysicsBodyComponent::Save(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0230.md#sym-229411)

<a id="sym-229699"></a>

## FRigPhysicsBodyComponent::Load

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsBodyComponent.h, строка 59 · prototype

```
UE_API void FRigPhysicsBodyComponent::Load(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0230.md#sym-229412)

<a id="sym-229700"></a>

## FRigPhysicsBodyComponent::GetIconForUI

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsBodyComponent.h, строка 62 · prototype

```
UE_API const FSlateIcon & FRigPhysicsBodyComponent::GetIconForUI() const
```

[Разбор связанной реализации](symbols-0230.md#sym-229413)

<a id="sym-229701"></a>

## FRigPhysicsBodyComponent::OnAddedToHierarchy

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsBodyComponent.h, строка 65 · prototype

```
UE_API void FRigPhysicsBodyComponent::OnAddedToHierarchy(URigHierarchy * InHierarchy,URigHierarchyController * InController)
```

[Разбор связанной реализации](symbols-0230.md#sym-229414)

<a id="sym-229702"></a>

## FRigPhysicsBodyComponent::OnRigHierarchyKeyChanged

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsBodyComponent.h, строка 67 · prototype

```
UE_API void FRigPhysicsBodyComponent::OnRigHierarchyKeyChanged(const FRigHierarchyKey & InOldKey,const FRigHierarchyKey & InNewKey)
```

[Разбор связанной реализации](symbols-0230.md#sym-229416)

<a id="sym-229703"></a>

## FRigPhysicsBodyComponent::GetDefaultComponentName

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsBodyComponent.h, строка 69 · function

```
FName FRigPhysicsBodyComponent::GetDefaultComponentName() const
```

Возвращает результат GetDefaultName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–69

```
69 Возвращает GetDefaultName()
```

<a id="sym-229704"></a>

## FRigPhysicsBodyComponent::GetDefaultName

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsBodyComponent.h, строка 71 · function

```
FName FRigPhysicsBodyComponent::GetDefaultName()
```

Возвращает результат TEXT с аргументами "PhysicsBody". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает TEXT("PhysicsBody")
```

<a id="sym-229705"></a>

## FRigUnit_AddPhysicsBody::FRigUnit_AddPhysicsBody

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsBodyExecution.h, строка 19 · function

```
FRigUnit_AddPhysicsBody::FRigUnit_AddPhysicsBody()
```

AST · строки 19–24

```
21 Записывает в Owner.Type значение ERigElementType::Bone
22 Записывает в Solver.PhysicsSolverComponentKey.ElementKey.Type значение ERigElementType::Bone
23 Записывает в Solver.PhysicsSolverComponentKey.Name значение FRigPhysicsSolverComponent::GetDefaultName()
```

<a id="sym-229706"></a>

## FRigUnit_AddPhysicsBody::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsBodyExecution.h, строка 26 · prototype

```
FRigUnit_AddPhysicsBody::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229707"></a>

## FRigUnit_GetPhysicsBodyExists::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsBodyExecution.h, строка 60 · prototype

```
FRigUnit_GetPhysicsBodyExists::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229708"></a>

## FRigUnit_HierarchyAutoCalculateCollision::FRigUnit_HierarchyAutoCalculateCollision

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsBodyExecution.h, строка 81 · function

```
FRigUnit_HierarchyAutoCalculateCollision::FRigUnit_HierarchyAutoCalculateCollision()
```

AST · строки 81–85

```
83 Записывает в PhysicsBodyComponentKey.ElementKey.Type значение ERigElementType::Bone
84 Записывает в PhysicsBodyComponentKey.Name значение FRigPhysicsBodyComponent::GetDefaultName()
```

<a id="sym-229709"></a>

## FRigUnit_HierarchyAutoCalculateCollision::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsBodyExecution.h, строка 87 · prototype

```
FRigUnit_HierarchyAutoCalculateCollision::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229710"></a>

## FRigUnit_HierarchySetBodySolverSettings::FRigUnit_HierarchySetBodySolverSettings

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsBodyExecution.h, строка 113 · function

```
FRigUnit_HierarchySetBodySolverSettings::FRigUnit_HierarchySetBodySolverSettings()
```

AST · строки 113–117

```
115 Записывает в PhysicsBodyComponentKey.ElementKey.Type значение ERigElementType::Bone
116 Записывает в PhysicsBodyComponentKey.Name значение FRigPhysicsBodyComponent::GetDefaultName()
```

<a id="sym-229711"></a>

## FRigUnit_HierarchySetBodySolverSettings::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsBodyExecution.h, строка 119 · prototype

```
FRigUnit_HierarchySetBodySolverSettings::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229712"></a>

## FRigUnit_HierarchySetDynamics::FRigUnit_HierarchySetDynamics

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsBodyExecution.h, строка 140 · function

```
FRigUnit_HierarchySetDynamics::FRigUnit_HierarchySetDynamics()
```

AST · строки 140–144

```
142 Записывает в PhysicsBodyComponentKey.ElementKey.Type значение ERigElementType::Bone
143 Записывает в PhysicsBodyComponentKey.Name значение FRigPhysicsBodyComponent::GetDefaultName()
```

<a id="sym-229713"></a>

## FRigUnit_HierarchySetDynamics::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsBodyExecution.h, строка 146 · prototype

```
FRigUnit_HierarchySetDynamics::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229714"></a>

## FRigUnit_HierarchySetCollision::FRigUnit_HierarchySetCollision

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsBodyExecution.h, строка 166 · function

```
FRigUnit_HierarchySetCollision::FRigUnit_HierarchySetCollision()
```

AST · строки 166–170

```
168 Записывает в PhysicsBodyComponentKey.ElementKey.Type значение ERigElementType::Bone
169 Записывает в PhysicsBodyComponentKey.Name значение FRigPhysicsBodyComponent::GetDefaultName()
```

<a id="sym-229715"></a>

## FRigUnit_HierarchySetCollision::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsBodyExecution.h, строка 172 · prototype

```
FRigUnit_HierarchySetCollision::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229716"></a>

## FRigUnit_HierarchyDisableCollisionBetween::FRigUnit_HierarchyDisableCollisionBetween

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsBodyExecution.h, строка 193 · function

```
FRigUnit_HierarchyDisableCollisionBetween::FRigUnit_HierarchyDisableCollisionBetween()
```

AST · строки 193–199

```
195 Записывает в PhysicsBodyComponentKey1.ElementKey.Type значение ERigElementType::Bone
196 Записывает в PhysicsBodyComponentKey1.Name значение FRigPhysicsBodyComponent::GetDefaultName()
197 Записывает в PhysicsBodyComponentKey2.ElementKey.Type значение ERigElementType::Bone
198 Записывает в PhysicsBodyComponentKey2.Name значение FRigPhysicsBodyComponent::GetDefaultName()
```

<a id="sym-229717"></a>

## FRigUnit_HierarchyDisableCollisionBetween::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsBodyExecution.h, строка 201 · prototype

```
FRigUnit_HierarchyDisableCollisionBetween::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229718"></a>

## FRigUnit_HierarchySetPhysicsBodySourceBone::FRigUnit_HierarchySetPhysicsBodySourceBone

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsBodyExecution.h, строка 224 · function

```
FRigUnit_HierarchySetPhysicsBodySourceBone::FRigUnit_HierarchySetPhysicsBodySourceBone()
```

AST · строки 224–229

```
226 Записывает в PhysicsBodyComponentKey.ElementKey.Type значение ERigElementType::Bone
227 Записывает в PhysicsBodyComponentKey.Name значение FRigPhysicsBodyComponent::GetDefaultName()
228 Записывает в SourceBone.Type значение ERigElementType::Bone
```

<a id="sym-229719"></a>

## FRigUnit_HierarchySetPhysicsBodySourceBone::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsBodyExecution.h, строка 231 · prototype

```
FRigUnit_HierarchySetPhysicsBodySourceBone::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229720"></a>

## FRigUnit_HierarchySetPhysicsBodyTargetBone::FRigUnit_HierarchySetPhysicsBodyTargetBone

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsBodyExecution.h, строка 251 · function

```
FRigUnit_HierarchySetPhysicsBodyTargetBone::FRigUnit_HierarchySetPhysicsBodyTargetBone()
```

AST · строки 251–256

```
253 Записывает в PhysicsBodyComponentKey.ElementKey.Type значение ERigElementType::Bone
254 Записывает в PhysicsBodyComponentKey.Name значение FRigPhysicsBodyComponent::GetDefaultName()
255 Записывает в TargetBone.Type значение ERigElementType::Bone
```

<a id="sym-229721"></a>

## FRigUnit_HierarchySetPhysicsBodyTargetBone::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsBodyExecution.h, строка 258 · prototype

```
FRigUnit_HierarchySetPhysicsBodyTargetBone::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229722"></a>

## FRigUnit_HierarchySetPhysicsBodySparseData::FRigUnit_HierarchySetPhysicsBodySparseData

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsBodyExecution.h, строка 278 · function

```
FRigUnit_HierarchySetPhysicsBodySparseData::FRigUnit_HierarchySetPhysicsBodySparseData()
```

AST · строки 278–282

```
280 Записывает в PhysicsBodyComponentKey.ElementKey.Type значение ERigElementType::Bone
281 Записывает в PhysicsBodyComponentKey.Name значение FRigPhysicsBodyComponent::GetDefaultName()
```

<a id="sym-229723"></a>

## FRigUnit_HierarchySetPhysicsBodySparseData::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsBodyExecution.h, строка 284 · prototype

```
FRigUnit_HierarchySetPhysicsBodySparseData::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229724"></a>

## FRigUnit_HierarchySetPhysicsBodyKinematicTarget::FRigUnit_HierarchySetPhysicsBodyKinematicTarget

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsBodyExecution.h, строка 302 · function

```
FRigUnit_HierarchySetPhysicsBodyKinematicTarget::FRigUnit_HierarchySetPhysicsBodyKinematicTarget()
```

AST · строки 302–306

```
304 Записывает в PhysicsBodyComponentKey.ElementKey.Type значение ERigElementType::Bone
305 Записывает в PhysicsBodyComponentKey.Name значение FRigPhysicsBodyComponent::GetDefaultName()
```

<a id="sym-229725"></a>

## FRigUnit_HierarchySetPhysicsBodyKinematicTarget::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsBodyExecution.h, строка 308 · prototype

```
FRigUnit_HierarchySetPhysicsBodyKinematicTarget::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229726"></a>

## FRigUnit_HierarchySetPhysicsBodyKinematicTargetSpace::FRigUnit_HierarchySetPhysicsBodyKinematicTargetSpace

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsBodyExecution.h, строка 327 · function

```
FRigUnit_HierarchySetPhysicsBodyKinematicTargetSpace::FRigUnit_HierarchySetPhysicsBodyKinematicTargetSpace()
```

AST · строки 327–331

```
329 Записывает в PhysicsBodyComponentKey.ElementKey.Type значение ERigElementType::Bone
330 Записывает в PhysicsBodyComponentKey.Name значение FRigPhysicsBodyComponent::GetDefaultName()
```

<a id="sym-229727"></a>

## FRigUnit_HierarchySetPhysicsBodyKinematicTargetSpace::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsBodyExecution.h, строка 333 · prototype

```
FRigUnit_HierarchySetPhysicsBodyKinematicTargetSpace::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229728"></a>

## FRigUnit_HierarchySetPhysicsBodyMovementType::FRigUnit_HierarchySetPhysicsBodyMovementType

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsBodyExecution.h, строка 351 · function

```
FRigUnit_HierarchySetPhysicsBodyMovementType::FRigUnit_HierarchySetPhysicsBodyMovementType()
```

AST · строки 351–355

```
353 Записывает в PhysicsBodyComponentKey.ElementKey.Type значение ERigElementType::Bone
354 Записывает в PhysicsBodyComponentKey.Name значение FRigPhysicsBodyComponent::GetDefaultName()
```

<a id="sym-229729"></a>

## FRigUnit_HierarchySetPhysicsBodyMovementType::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsBodyExecution.h, строка 357 · prototype

```
FRigUnit_HierarchySetPhysicsBodyMovementType::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229730"></a>

## FRigUnit_HierarchySetPhysicsBodyCollisionType::FRigUnit_HierarchySetPhysicsBodyCollisionType

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsBodyExecution.h, строка 375 · function

```
FRigUnit_HierarchySetPhysicsBodyCollisionType::FRigUnit_HierarchySetPhysicsBodyCollisionType()
```

AST · строки 375–379

```
377 Записывает в PhysicsBodyComponentKey.ElementKey.Type значение ERigElementType::Bone
378 Записывает в PhysicsBodyComponentKey.Name значение FRigPhysicsBodyComponent::GetDefaultName()
```

<a id="sym-229731"></a>

## FRigUnit_HierarchySetPhysicsBodyCollisionType::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsBodyExecution.h, строка 381 · prototype

```
FRigUnit_HierarchySetPhysicsBodyCollisionType::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229732"></a>

## FRigUnit_HierarchySetPhysicsBodyIncludeInChecksForReset::FRigUnit_HierarchySetPhysicsBodyIncludeInChecksForReset

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsBodyExecution.h, строка 400 · function

```
FRigUnit_HierarchySetPhysicsBodyIncludeInChecksForReset::FRigUnit_HierarchySetPhysicsBodyIncludeInChecksForReset()
```

AST · строки 400–404

```
402 Записывает в PhysicsBodyComponentKey.ElementKey.Type значение ERigElementType::Bone
403 Записывает в PhysicsBodyComponentKey.Name значение FRigPhysicsBodyComponent::GetDefaultName()
```

<a id="sym-229733"></a>

## FRigUnit_HierarchySetPhysicsBodyIncludeInChecksForReset::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsBodyExecution.h, строка 406 · prototype

```
FRigUnit_HierarchySetPhysicsBodyIncludeInChecksForReset::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229734"></a>

## FRigUnit_HierarchySetPhysicsBodyMaterial::FRigUnit_HierarchySetPhysicsBodyMaterial

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsBodyExecution.h, строка 426 · function

```
FRigUnit_HierarchySetPhysicsBodyMaterial::FRigUnit_HierarchySetPhysicsBodyMaterial()
```

AST · строки 426–430

```
428 Записывает в PhysicsBodyComponentKey.ElementKey.Type значение ERigElementType::Bone
429 Записывает в PhysicsBodyComponentKey.Name значение FRigPhysicsBodyComponent::GetDefaultName()
```

<a id="sym-229735"></a>

## FRigUnit_HierarchySetPhysicsBodyMaterial::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsBodyExecution.h, строка 432 · prototype

```
FRigUnit_HierarchySetPhysicsBodyMaterial::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229736"></a>

## FRigUnit_HierarchySetPhysicsBodyGravityMultiplier::FRigUnit_HierarchySetPhysicsBodyGravityMultiplier

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsBodyExecution.h, строка 450 · function

```
FRigUnit_HierarchySetPhysicsBodyGravityMultiplier::FRigUnit_HierarchySetPhysicsBodyGravityMultiplier()
```

AST · строки 450–454

```
452 Записывает в PhysicsBodyComponentKey.ElementKey.Type значение ERigElementType::Bone
453 Записывает в PhysicsBodyComponentKey.Name значение FRigPhysicsBodyComponent::GetDefaultName()
```

<a id="sym-229737"></a>

## FRigUnit_HierarchySetPhysicsBodyGravityMultiplier::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsBodyExecution.h, строка 456 · prototype

```
FRigUnit_HierarchySetPhysicsBodyGravityMultiplier::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229738"></a>

## FRigUnit_HierarchySetPhysicsBodyPhysicsBlendWeight::FRigUnit_HierarchySetPhysicsBodyPhysicsBlendWeight

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsBodyExecution.h, строка 474 · function

```
FRigUnit_HierarchySetPhysicsBodyPhysicsBlendWeight::FRigUnit_HierarchySetPhysicsBodyPhysicsBlendWeight()
```

AST · строки 474–478

```
476 Записывает в PhysicsBodyComponentKey.ElementKey.Type значение ERigElementType::Bone
477 Записывает в PhysicsBodyComponentKey.Name значение FRigPhysicsBodyComponent::GetDefaultName()
```

<a id="sym-229739"></a>

## FRigUnit_HierarchySetPhysicsBodyPhysicsBlendWeight::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsBodyExecution.h, строка 480 · prototype

```
FRigUnit_HierarchySetPhysicsBodyPhysicsBlendWeight::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229740"></a>

## FRigUnit_HierarchySetPhysicsBodyUpdateKinematicFromSimulation::FRigUnit_HierarchySetPhysicsBodyUpdateKinematicFromSimulation

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsBodyExecution.h, строка 504 · function

```
FRigUnit_HierarchySetPhysicsBodyUpdateKinematicFromSimulation::FRigUnit_HierarchySetPhysicsBodyUpdateKinematicFromSimulation()
```

AST · строки 504–508

```
506 Записывает в PhysicsBodyComponentKey.ElementKey.Type значение ERigElementType::Bone
507 Записывает в PhysicsBodyComponentKey.Name значение FRigPhysicsBodyComponent::GetDefaultName()
```

<a id="sym-229741"></a>

## FRigUnit_HierarchySetPhysicsBodyUpdateKinematicFromSimulation::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsBodyExecution.h, строка 510 · prototype

```
FRigUnit_HierarchySetPhysicsBodyUpdateKinematicFromSimulation::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229742"></a>

## FRigUnit_HierarchySetPhysicsBodyDamping::FRigUnit_HierarchySetPhysicsBodyDamping

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsBodyExecution.h, строка 533 · function

```
FRigUnit_HierarchySetPhysicsBodyDamping::FRigUnit_HierarchySetPhysicsBodyDamping()
```

AST · строки 533–537

```
535 Записывает в PhysicsBodyComponentKey.ElementKey.Type значение ERigElementType::Bone
536 Записывает в PhysicsBodyComponentKey.Name значение FRigPhysicsBodyComponent::GetDefaultName()
```

<a id="sym-229743"></a>

## FRigUnit_HierarchySetPhysicsBodyDamping::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsBodyExecution.h, строка 539 · prototype

```
FRigUnit_HierarchySetPhysicsBodyDamping::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229744"></a>

## FRigUnit_HierarchySetPhysicsBodyEnableCCD::FRigUnit_HierarchySetPhysicsBodyEnableCCD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsBodyExecution.h, строка 562 · function

```
FRigUnit_HierarchySetPhysicsBodyEnableCCD::FRigUnit_HierarchySetPhysicsBodyEnableCCD()
```

AST · строки 562–566

```
564 Записывает в PhysicsBodyComponentKey.ElementKey.Type значение ERigElementType::Bone
565 Записывает в PhysicsBodyComponentKey.Name значение FRigPhysicsBodyComponent::GetDefaultName()
```

<a id="sym-229745"></a>

## FRigUnit_HierarchySetPhysicsBodyEnableCCD::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsBodyExecution.h, строка 568 · prototype

```
FRigUnit_HierarchySetPhysicsBodyEnableCCD::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229746"></a>

## FRigUnit_HierarchyAddPhysicsBodyForce::FRigUnit_HierarchyAddPhysicsBodyForce

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsBodyExecution.h, строка 590 · function

```
FRigUnit_HierarchyAddPhysicsBodyForce::FRigUnit_HierarchyAddPhysicsBodyForce()
```

AST · строки 590–594

```
592 Записывает в PhysicsBodyComponentKey.ElementKey.Type значение ERigElementType::Bone
593 Записывает в PhysicsBodyComponentKey.Name значение FRigPhysicsBodyComponent::GetDefaultName()
```

<a id="sym-229747"></a>

## FRigUnit_HierarchyAddPhysicsBodyForce::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsBodyExecution.h, строка 596 · prototype

```
FRigUnit_HierarchyAddPhysicsBodyForce::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229748"></a>

## FRigUnit_HierarchyRemovePhysicsBodyForce::FRigUnit_HierarchyRemovePhysicsBodyForce

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsBodyExecution.h, строка 619 · function

```
FRigUnit_HierarchyRemovePhysicsBodyForce::FRigUnit_HierarchyRemovePhysicsBodyForce()
```

AST · строки 619–623

```
621 Записывает в PhysicsBodyComponentKey.ElementKey.Type значение ERigElementType::Bone
622 Записывает в PhysicsBodyComponentKey.Name значение FRigPhysicsBodyComponent::GetDefaultName()
```

<a id="sym-229749"></a>

## FRigUnit_HierarchyRemovePhysicsBodyForce::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsBodyExecution.h, строка 625 · prototype

```
FRigUnit_HierarchyRemovePhysicsBodyForce::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229750"></a>

## FRigUnit_HierarchyGetPhysicsBodyTransform::FRigUnit_HierarchyGetPhysicsBodyTransform

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsBodyExecution.h, строка 643 · function

```
FRigUnit_HierarchyGetPhysicsBodyTransform::FRigUnit_HierarchyGetPhysicsBodyTransform()
```

AST · строки 643–647

```
645 Записывает в PhysicsBodyComponentKey.ElementKey.Type значение ERigElementType::Bone
646 Записывает в PhysicsBodyComponentKey.Name значение FRigPhysicsBodyComponent::GetDefaultName()
```

<a id="sym-229751"></a>

## FRigUnit_HierarchyGetPhysicsBodyTransform::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsBodyExecution.h, строка 649 · prototype

```
FRigUnit_HierarchyGetPhysicsBodyTransform::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229752"></a>

## FRigUnit_HierarchyGetPhysicsBodyCoMTransform::FRigUnit_HierarchyGetPhysicsBodyCoMTransform

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsBodyExecution.h, строка 667 · function

```
FRigUnit_HierarchyGetPhysicsBodyCoMTransform::FRigUnit_HierarchyGetPhysicsBodyCoMTransform()
```

AST · строки 667–671

```
669 Записывает в PhysicsBodyComponentKey.ElementKey.Type значение ERigElementType::Bone
670 Записывает в PhysicsBodyComponentKey.Name значение FRigPhysicsBodyComponent::GetDefaultName()
```

<a id="sym-229753"></a>

## FRigUnit_HierarchyGetPhysicsBodyCoMTransform::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsBodyExecution.h, строка 673 · prototype

```
FRigUnit_HierarchyGetPhysicsBodyCoMTransform::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229754"></a>

## FRigUnit_HierarchyGetPhysicsBodyLinearVelocity::FRigUnit_HierarchyGetPhysicsBodyLinearVelocity

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsBodyExecution.h, строка 691 · function

```
FRigUnit_HierarchyGetPhysicsBodyLinearVelocity::FRigUnit_HierarchyGetPhysicsBodyLinearVelocity()
```

AST · строки 691–695

```
693 Записывает в PhysicsBodyComponentKey.ElementKey.Type значение ERigElementType::Bone
694 Записывает в PhysicsBodyComponentKey.Name значение FRigPhysicsBodyComponent::GetDefaultName()
```

<a id="sym-229755"></a>

## FRigUnit_HierarchyGetPhysicsBodyLinearVelocity::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsBodyExecution.h, строка 697 · prototype

```
FRigUnit_HierarchyGetPhysicsBodyLinearVelocity::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229756"></a>

## FRigUnit_HierarchyGetPhysicsBodyAngularVelocity::FRigUnit_HierarchyGetPhysicsBodyAngularVelocity

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsBodyExecution.h, строка 715 · function

```
FRigUnit_HierarchyGetPhysicsBodyAngularVelocity::FRigUnit_HierarchyGetPhysicsBodyAngularVelocity()
```

AST · строки 715–719

```
717 Записывает в PhysicsBodyComponentKey.ElementKey.Type значение ERigElementType::Bone
718 Записывает в PhysicsBodyComponentKey.Name значение FRigPhysicsBodyComponent::GetDefaultName()
```

<a id="sym-229757"></a>

## FRigUnit_HierarchyGetPhysicsBodyAngularVelocity::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsBodyExecution.h, строка 721 · prototype

```
FRigUnit_HierarchyGetPhysicsBodyAngularVelocity::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229758"></a>

## FRigUnit_HierarchyGetPhysicsBodyPointVelocity::FRigUnit_HierarchyGetPhysicsBodyPointVelocity

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsBodyExecution.h, строка 739 · function

```
FRigUnit_HierarchyGetPhysicsBodyPointVelocity::FRigUnit_HierarchyGetPhysicsBodyPointVelocity()
```

AST · строки 739–743

```
741 Записывает в PhysicsBodyComponentKey.ElementKey.Type значение ERigElementType::Bone
742 Записывает в PhysicsBodyComponentKey.Name значение FRigPhysicsBodyComponent::GetDefaultName()
```

<a id="sym-229759"></a>

## FRigUnit_HierarchyGetPhysicsBodyPointVelocity::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsBodyExecution.h, строка 745 · prototype

```
FRigUnit_HierarchyGetPhysicsBodyPointVelocity::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229760"></a>

## ENUM_CLASS_FLAGS

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsControlComponent.h, строка 19 · prototype

```
ENUM_CLASS_FLAGS(ERigPhysicsControlComponentDirtyFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-229761"></a>

## FRigPhysicsControlComponent::FRigPhysicsControlComponent

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsControlComponent.h, строка 32 · function

```
FRigPhysicsControlComponent FRigPhysicsControlComponent::FRigPhysicsControlComponent()
```

AST · строки 32–38

```
34 Записывает в ParentBodyComponentKey.ElementKey.Type значение ERigElementType::Bone
35 Записывает в ParentBodyComponentKey.Name значение FRigPhysicsBodyComponent::GetDefaultName()
36 Записывает в ChildBodyComponentKey.ElementKey.Type значение ERigElementType::Bone
37 Записывает в ChildBodyComponentKey.Name значение FRigPhysicsBodyComponent::GetDefaultName()
```

<a id="sym-229762"></a>

## FRigPhysicsControlComponent::Save

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsControlComponent.h, строка 71 · prototype

```
UE_API void FRigPhysicsControlComponent::Save(FArchive & A)
```

[Разбор связанной реализации](symbols-0230.md#sym-229447)

<a id="sym-229763"></a>

## FRigPhysicsControlComponent::Load

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsControlComponent.h, строка 72 · prototype

```
UE_API void FRigPhysicsControlComponent::Load(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0230.md#sym-229448)

<a id="sym-229764"></a>

## FRigPhysicsControlComponent::CanBeAddedTo

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsControlComponent.h, строка 74 · prototype

```
UE_API bool FRigPhysicsControlComponent::CanBeAddedTo(const FRigElementKey & InElementKey,const URigHierarchy * InHierarchy,FString * OutFailureReason) const
```

[Разбор связанной реализации](symbols-0230.md#sym-229449)

<a id="sym-229765"></a>

## FRigPhysicsControlComponent::OnRigHierarchyKeyChanged

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsControlComponent.h, строка 77 · prototype

```
UE_API void FRigPhysicsControlComponent::OnRigHierarchyKeyChanged(const FRigHierarchyKey & InOldKey,const FRigHierarchyKey & InNewKey)
```

[Разбор связанной реализации](symbols-0230.md#sym-229450)

<a id="sym-229766"></a>

## FRigPhysicsControlComponent::GetDefaultComponentName

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsControlComponent.h, строка 79 · function

```
FName FRigPhysicsControlComponent::GetDefaultComponentName() const
```

Возвращает результат GetDefaultName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–79

```
79 Возвращает GetDefaultName()
```

<a id="sym-229767"></a>

## FRigPhysicsControlComponent::GetDefaultName

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsControlComponent.h, строка 81 · function

```
FName FRigPhysicsControlComponent::GetDefaultName()
```

Возвращает результат TEXT с аргументами "PhysicsControl". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–81

```
81 Возвращает TEXT("PhysicsControl")
```

<a id="sym-229768"></a>

## FRigUnit_AddPhysicsControl::FRigUnit_AddPhysicsControl

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsControlExecution.h, строка 20 · function

```
FRigUnit_AddPhysicsControl::FRigUnit_AddPhysicsControl()
```

AST · строки 20–27

```
22 Записывает в Owner.Type значение ERigElementType::Bone
23 Записывает в ParentBodyComponentKey.ElementKey.Type значение ERigElementType::Bone
24 Записывает в ParentBodyComponentKey.Name значение FRigPhysicsBodyComponent::GetDefaultName()
25 Записывает в ChildBodyComponentKey.ElementKey.Type значение ERigElementType::Bone
26 Записывает в ChildBodyComponentKey.Name значение FRigPhysicsBodyComponent::GetDefaultName()
```

<a id="sym-229769"></a>

## FRigUnit_AddPhysicsControl::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsControlExecution.h, строка 29 · prototype

```
FRigUnit_AddPhysicsControl::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229770"></a>

## FRigUnit_GetPhysicsControlExists::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsControlExecution.h, строка 75 · prototype

```
FRigUnit_GetPhysicsControlExists::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229771"></a>

## FRigUnit_HierarchySetControlEnabled::FRigUnit_HierarchySetControlEnabled

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsControlExecution.h, строка 94 · function

```
FRigUnit_HierarchySetControlEnabled::FRigUnit_HierarchySetControlEnabled()
```

AST · строки 94–98

```
96 Записывает в PhysicsControlComponentKey.ElementKey.Type значение ERigElementType::Bone
97 Записывает в PhysicsControlComponentKey.Name значение FRigPhysicsControlComponent::GetDefaultName()
```

<a id="sym-229772"></a>

## FRigUnit_HierarchySetControlEnabled::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsControlExecution.h, строка 100 · prototype

```
FRigUnit_HierarchySetControlEnabled::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229773"></a>

## FRigUnit_HierarchySetControlCustomControlPoint::FRigUnit_HierarchySetControlCustomControlPoint

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsControlExecution.h, строка 118 · function

```
FRigUnit_HierarchySetControlCustomControlPoint::FRigUnit_HierarchySetControlCustomControlPoint()
```

AST · строки 118–122

```
120 Записывает в PhysicsControlComponentKey.ElementKey.Type значение ERigElementType::Bone
121 Записывает в PhysicsControlComponentKey.Name значение FRigPhysicsControlComponent::GetDefaultName()
```

<a id="sym-229774"></a>

## FRigUnit_HierarchySetControlCustomControlPoint::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsControlExecution.h, строка 124 · prototype

```
FRigUnit_HierarchySetControlCustomControlPoint::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229775"></a>

## FRigUnit_HierarchySetControlData::FRigUnit_HierarchySetControlData

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsControlExecution.h, строка 147 · function

```
FRigUnit_HierarchySetControlData::FRigUnit_HierarchySetControlData()
```

AST · строки 147–151

```
149 Записывает в PhysicsControlComponentKey.ElementKey.Type значение ERigElementType::Bone
150 Записывает в PhysicsControlComponentKey.Name значение FRigPhysicsControlComponent::GetDefaultName()
```

<a id="sym-229776"></a>

## FRigUnit_HierarchySetControlData::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsControlExecution.h, строка 153 · prototype

```
FRigUnit_HierarchySetControlData::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229777"></a>

## FRigUnit_HierarchyGetControlData::FRigUnit_HierarchyGetControlData

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsControlExecution.h, строка 171 · function

```
FRigUnit_HierarchyGetControlData::FRigUnit_HierarchyGetControlData()
```

AST · строки 171–175

```
173 Записывает в PhysicsControlComponentKey.ElementKey.Type значение ERigElementType::Bone
174 Записывает в PhysicsControlComponentKey.Name значение FRigPhysicsControlComponent::GetDefaultName()
```

<a id="sym-229778"></a>

## FRigUnit_HierarchyGetControlData::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsControlExecution.h, строка 177 · prototype

```
FRigUnit_HierarchyGetControlData::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229779"></a>

## FRigUnit_HierarchySetControlLinearStrength::FRigUnit_HierarchySetControlLinearStrength

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsControlExecution.h, строка 195 · function

```
FRigUnit_HierarchySetControlLinearStrength::FRigUnit_HierarchySetControlLinearStrength()
```

AST · строки 195–199

```
197 Записывает в PhysicsControlComponentKey.ElementKey.Type значение ERigElementType::Bone
198 Записывает в PhysicsControlComponentKey.Name значение FRigPhysicsControlComponent::GetDefaultName()
```

<a id="sym-229780"></a>

## FRigUnit_HierarchySetControlLinearStrength::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsControlExecution.h, строка 201 · prototype

```
FRigUnit_HierarchySetControlLinearStrength::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229781"></a>

## FRigUnit_HierarchySetControlLinearDampingRatio::FRigUnit_HierarchySetControlLinearDampingRatio

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsControlExecution.h, строка 223 · function

```
FRigUnit_HierarchySetControlLinearDampingRatio::FRigUnit_HierarchySetControlLinearDampingRatio()
```

AST · строки 223–227

```
225 Записывает в PhysicsControlComponentKey.ElementKey.Type значение ERigElementType::Bone
226 Записывает в PhysicsControlComponentKey.Name значение FRigPhysicsControlComponent::GetDefaultName()
```

<a id="sym-229782"></a>

## FRigUnit_HierarchySetControlLinearDampingRatio::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsControlExecution.h, строка 229 · prototype

```
FRigUnit_HierarchySetControlLinearDampingRatio::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229783"></a>

## FRigUnit_HierarchySetControlAngularStrength::FRigUnit_HierarchySetControlAngularStrength

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsControlExecution.h, строка 250 · function

```
FRigUnit_HierarchySetControlAngularStrength::FRigUnit_HierarchySetControlAngularStrength()
```

AST · строки 250–254

```
252 Записывает в PhysicsControlComponentKey.ElementKey.Type значение ERigElementType::Bone
253 Записывает в PhysicsControlComponentKey.Name значение FRigPhysicsControlComponent::GetDefaultName()
```

<a id="sym-229784"></a>

## FRigUnit_HierarchySetControlAngularStrength::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsControlExecution.h, строка 256 · prototype

```
FRigUnit_HierarchySetControlAngularStrength::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229785"></a>

## FRigUnit_HierarchySetControlAngularDampingRatio::FRigUnit_HierarchySetControlAngularDampingRatio

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsControlExecution.h, строка 276 · function

```
FRigUnit_HierarchySetControlAngularDampingRatio::FRigUnit_HierarchySetControlAngularDampingRatio()
```

AST · строки 276–280

```
278 Записывает в PhysicsControlComponentKey.ElementKey.Type значение ERigElementType::Bone
279 Записывает в PhysicsControlComponentKey.Name значение FRigPhysicsControlComponent::GetDefaultName()
```

<a id="sym-229786"></a>

## FRigUnit_HierarchySetControlAngularDampingRatio::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsControlExecution.h, строка 282 · prototype

```
FRigUnit_HierarchySetControlAngularDampingRatio::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229787"></a>

## FRigUnit_HierarchySetControlTargetVelocityMultipliers::FRigUnit_HierarchySetControlTargetVelocityMultipliers

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsControlExecution.h, строка 303 · function

```
FRigUnit_HierarchySetControlTargetVelocityMultipliers::FRigUnit_HierarchySetControlTargetVelocityMultipliers()
```

AST · строки 303–307

```
305 Записывает в PhysicsControlComponentKey.ElementKey.Type значение ERigElementType::Bone
306 Записывает в PhysicsControlComponentKey.Name значение FRigPhysicsControlComponent::GetDefaultName()
```

<a id="sym-229788"></a>

## FRigUnit_HierarchySetControlTargetVelocityMultipliers::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsControlExecution.h, строка 309 · prototype

```
FRigUnit_HierarchySetControlTargetVelocityMultipliers::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229789"></a>

## FRigUnit_HierarchySetControlMultiplier::FRigUnit_HierarchySetControlMultiplier

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsControlExecution.h, строка 333 · function

```
FRigUnit_HierarchySetControlMultiplier::FRigUnit_HierarchySetControlMultiplier()
```

AST · строки 333–337

```
335 Записывает в PhysicsControlComponentKey.ElementKey.Type значение ERigElementType::Bone
336 Записывает в PhysicsControlComponentKey.Name значение FRigPhysicsControlComponent::GetDefaultName()
```

<a id="sym-229790"></a>

## FRigUnit_HierarchySetControlMultiplier::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsControlExecution.h, строка 339 · prototype

```
FRigUnit_HierarchySetControlMultiplier::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229791"></a>

## FRigUnit_HierarchySetControlDataAndMultiplier::FRigUnit_HierarchySetControlDataAndMultiplier

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsControlExecution.h, строка 358 · function

```
FRigUnit_HierarchySetControlDataAndMultiplier::FRigUnit_HierarchySetControlDataAndMultiplier()
```

AST · строки 358–362

```
360 Записывает в PhysicsControlComponentKey.ElementKey.Type значение ERigElementType::Bone
361 Записывает в PhysicsControlComponentKey.Name значение FRigPhysicsControlComponent::GetDefaultName()
```

<a id="sym-229792"></a>

## FRigUnit_HierarchySetControlDataAndMultiplier::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsControlExecution.h, строка 364 · prototype

```
FRigUnit_HierarchySetControlDataAndMultiplier::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229793"></a>

## FRigUnit_HierarchySetControlTarget::FRigUnit_HierarchySetControlTarget

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsControlExecution.h, строка 386 · function

```
FRigUnit_HierarchySetControlTarget::FRigUnit_HierarchySetControlTarget()
```

AST · строки 386–390

```
388 Записывает в PhysicsControlComponentKey.ElementKey.Type значение ERigElementType::Bone
389 Записывает в PhysicsControlComponentKey.Name значение FRigPhysicsControlComponent::GetDefaultName()
```

<a id="sym-229794"></a>

## FRigUnit_HierarchySetControlTarget::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsControlExecution.h, строка 392 · prototype

```
FRigUnit_HierarchySetControlTarget::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229795"></a>

## FRigUnit_HierarchyUpdateControlTarget::FRigUnit_HierarchyUpdateControlTarget

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsControlExecution.h, строка 411 · function

```
FRigUnit_HierarchyUpdateControlTarget::FRigUnit_HierarchyUpdateControlTarget()
```

AST · строки 411–415

```
413 Записывает в PhysicsControlComponentKey.ElementKey.Type значение ERigElementType::Bone
414 Записывает в PhysicsControlComponentKey.Name значение FRigPhysicsControlComponent::GetDefaultName()
```

<a id="sym-229796"></a>

## FRigUnit_HierarchyUpdateControlTarget::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsControlExecution.h, строка 417 · prototype

```
FRigUnit_HierarchyUpdateControlTarget::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229797"></a>

## operator <<

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsData.h, строка 25 · prototype

```
UE_API FArchive & operator <<(FArchive & Ar,FConstraintDrive & Data)
```

[Разбор связанной реализации](symbols-0230.md#sym-229477)

<a id="sym-229798"></a>

## operator <<

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsData.h, строка 26 · prototype

```
UE_API FArchive & operator <<(FArchive & Ar,FLinearDriveConstraint & Data)
```

[Разбор связанной реализации](symbols-0230.md#sym-229478)

<a id="sym-229799"></a>

## operator <<

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsData.h, строка 27 · prototype

```
UE_API FArchive & operator <<(FArchive & Ar,FAngularDriveConstraint & Data)
```

[Разбор связанной реализации](symbols-0230.md#sym-229479)

<a id="sym-229800"></a>

## FRigPhysicsVisualizationSettings1::FRigPhysicsVisualizationSettings1

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsData.h, строка 92 · prototype

```
FRigPhysicsVisualizationSettings1::FRigPhysicsVisualizationSettings1()
```

Явное объявление · строки 92–92

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-229801"></a>

## FRigPhysicsVisualizationSettings1::FRigPhysicsVisualizationSettings1

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsData.h, строка 95 · prototype

```
FRigPhysicsVisualizationSettings1::FRigPhysicsVisualizationSettings1(const FRigPhysicsVisualizationSettings & Other)
```

[Разбор связанной реализации](symbols-0230.md#sym-229467)

Комментарий исходника

```
Does an "upgrade" from the old structure
```

<a id="sym-229802"></a>

## FRigPhysicsCollisionBox::FRigPhysicsCollisionBox

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsData.h, строка 193 · function

```
FRigPhysicsCollisionBox::FRigPhysicsCollisionBox(const FTransform & InTM,const FVector & InExtents)
```

AST · строки 193–194

```
193 Инициализирует — : TM(InTM), Extents(InExtents)
194 Пустое тело функции.
```

<a id="sym-229803"></a>

## FRigPhysicsCollisionBox::FRigPhysicsCollisionBox

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsData.h, строка 195 · function

```
FRigPhysicsCollisionBox::FRigPhysicsCollisionBox()
```

AST · строки 195–195

```
195 Пустое тело функции.
```

<a id="sym-229804"></a>

## FRigPhysicsCollisionSphere::FRigPhysicsCollisionSphere

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsData.h, строка 213 · function

```
FRigPhysicsCollisionSphere::FRigPhysicsCollisionSphere(const FTransform & InTM,const float InRadius)
```

AST · строки 213–215

```
213 Инициализирует — : TM(InTM), Radius(InRadius)
214 Пустое тело функции.
```

<a id="sym-229805"></a>

## FRigPhysicsCollisionSphere::FRigPhysicsCollisionSphere

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsData.h, строка 216 · function

```
FRigPhysicsCollisionSphere::FRigPhysicsCollisionSphere()
```

AST · строки 216–216

```
216 Пустое тело функции.
```

<a id="sym-229806"></a>

## FRigPhysicsCollisionCapsule::FRigPhysicsCollisionCapsule

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsData.h, строка 233 · function

```
FRigPhysicsCollisionCapsule::FRigPhysicsCollisionCapsule(const FTransform & InTM,const float InRadius,const float InLength)
```

AST · строки 233–234

```
234 Инициализирует — : TM(InTM), Radius(InRadius), Length(InLength)
234 Пустое тело функции.
```

<a id="sym-229807"></a>

## FRigPhysicsCollisionCapsule::FRigPhysicsCollisionCapsule

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsData.h, строка 235 · function

```
FRigPhysicsCollisionCapsule::FRigPhysicsCollisionCapsule()
```

AST · строки 235–235

```
235 Пустое тело функции.
```

<a id="sym-229808"></a>

## FRigPhysicsCollisionConvex::FRigPhysicsCollisionConvex

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsData.h, строка 256 · function

```
FRigPhysicsCollisionConvex::FRigPhysicsCollisionConvex(const FTransform & InTM,const TArray<FVector> & InVertexData)
```

AST · строки 256–257

```
257 Инициализирует — : TM(InTM), VertexData(InVertexData)
257 Пустое тело функции.
```

<a id="sym-229809"></a>

## FRigPhysicsCollisionConvex::FRigPhysicsCollisionConvex

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsData.h, строка 258 · function

```
FRigPhysicsCollisionConvex::FRigPhysicsCollisionConvex()
```

AST · строки 258–258

```
258 Пустое тело функции.
```

<a id="sym-229810"></a>

## FRigPhysicsCollision::IsEmpty

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsData.h, строка 330 · function

```
bool FRigPhysicsCollision::IsEmpty() const
```

AST · строки 330–330

```
330 Возвращает Boxes.IsEmpty() && Spheres.IsEmpty() && Capsules.IsEmpty() && Convexes.IsEmpty()
```

<a id="sym-229811"></a>

## FRigPhysicsCollision::NumShapes

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsData.h, строка 331 · function

```
int32 FRigPhysicsCollision::NumShapes() const
```

AST · строки 331–331

```
331 Возвращает Boxes.Num() + Capsules.Num() + Spheres.Num() + Convexes.Num()
```

<a id="sym-229812"></a>

## FRigPhysicsBodySolverSettings::FRigPhysicsBodySolverSettings

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsData.h, строка 1026 · function

```
FRigPhysicsBodySolverSettings::FRigPhysicsBodySolverSettings(FRigComponentKey InPhysicsSolverComponentKey=FRigComponentKey (),FRigElementKey InTargetBone=FRigElementKey ())
```

AST · строки 1026–1028

```
1028 Инициализирует — : PhysicsSolverComponentKey(InPhysicsSolverComponentKey), TargetBone(InTargetBone)
1028 Пустое тело функции.
```

<a id="sym-229813"></a>

## FRigPhysicsBodySolverSettings::OnRigHierarchyKeyChanged

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsData.h, строка 1058 · prototype

```
UE_API void FRigPhysicsBodySolverSettings::OnRigHierarchyKeyChanged(const FRigHierarchyKey & InOldKey,const FRigHierarchyKey & InNewKey)
```

[Разбор связанной реализации](symbols-0230.md#sym-229493)

<a id="sym-229814"></a>

## FRigUnit_AddPhysicsComponents::FRigUnit_AddPhysicsComponents

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsExecution.h, строка 37 · function

```
FRigUnit_AddPhysicsComponents::FRigUnit_AddPhysicsComponents()
```

AST · строки 37–42

```
39 Записывает в Owner.Type значение ERigElementType::Bone
40 Записывает в Solver.PhysicsSolverComponentKey.ElementKey.Type значение ERigElementType::Bone
41 Записывает в Solver.PhysicsSolverComponentKey.Name значение FRigPhysicsSolverComponent::GetDefaultName()
```

<a id="sym-229815"></a>

## FRigUnit_AddPhysicsComponents::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsExecution.h, строка 44 · prototype

```
FRigUnit_AddPhysicsComponents::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229816"></a>

## FRigUnit_HierarchyImportCollisionFromPhysicsAsset::FRigUnit_HierarchyImportCollisionFromPhysicsAsset

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsExecution.h, строка 121 · function

```
FRigUnit_HierarchyImportCollisionFromPhysicsAsset::FRigUnit_HierarchyImportCollisionFromPhysicsAsset()
```

AST · строки 121–125

```
123 Записывает в PhysicsSolverComponentKey.ElementKey.Type значение ERigElementType::Bone
124 Записывает в PhysicsSolverComponentKey.Name значение FRigPhysicsSolverComponent::GetDefaultName()
```

<a id="sym-229817"></a>

## FRigUnit_HierarchyImportCollisionFromPhysicsAsset::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsExecution.h, строка 127 · prototype

```
FRigUnit_HierarchyImportCollisionFromPhysicsAsset::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229818"></a>

## FRigUnit_HierarchyInstantiateFromPhysicsAsset::FRigUnit_HierarchyInstantiateFromPhysicsAsset

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsExecution.h, строка 176 · function

```
FRigUnit_HierarchyInstantiateFromPhysicsAsset::FRigUnit_HierarchyInstantiateFromPhysicsAsset()
```

AST · строки 176–180

```
178 Записывает в PhysicsSolverComponentKey.ElementKey.Type значение ERigElementType::Bone
179 Записывает в PhysicsSolverComponentKey.Name значение FRigPhysicsSolverComponent::GetDefaultName()
```

<a id="sym-229819"></a>

## FRigUnit_HierarchyInstantiateFromPhysicsAsset::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsExecution.h, строка 182 · prototype

```
FRigUnit_HierarchyInstantiateFromPhysicsAsset::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229820"></a>

## ENUM_CLASS_FLAGS

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsJointComponent.h, строка 19 · prototype

```
ENUM_CLASS_FLAGS(ERigPhysicsJointComponentDirtyFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-229821"></a>

## FRigPhysicsJointComponent::FRigPhysicsJointComponent

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsJointComponent.h, строка 29 · function

```
FRigPhysicsJointComponent FRigPhysicsJointComponent::FRigPhysicsJointComponent()
```

AST · строки 29–35

```
31 Записывает в ParentBodyComponentKey.ElementKey.Type значение ERigElementType::Bone
32 Записывает в ParentBodyComponentKey.Name значение FRigPhysicsBodyComponent::GetDefaultName()
33 Записывает в ChildBodyComponentKey.ElementKey.Type значение ERigElementType::Bone
34 Записывает в ChildBodyComponentKey.Name значение FRigPhysicsBodyComponent::GetDefaultName()
```

<a id="sym-229822"></a>

## FRigPhysicsJointComponent::Save

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsJointComponent.h, строка 59 · prototype

```
UE_API void FRigPhysicsJointComponent::Save(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0230.md#sym-229517)

<a id="sym-229823"></a>

## FRigPhysicsJointComponent::Load

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsJointComponent.h, строка 60 · prototype

```
UE_API void FRigPhysicsJointComponent::Load(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0230.md#sym-229518)

<a id="sym-229824"></a>

## FRigPhysicsJointComponent::CanBeAddedTo

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsJointComponent.h, строка 62 · prototype

```
UE_API bool FRigPhysicsJointComponent::CanBeAddedTo(const FRigElementKey & InElementKey,const URigHierarchy * InHierarchy,FString * OutFailureReason) const
```

[Разбор связанной реализации](symbols-0230.md#sym-229519)

<a id="sym-229825"></a>

## FRigPhysicsJointComponent::OnRigHierarchyKeyChanged

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsJointComponent.h, строка 65 · prototype

```
UE_API void FRigPhysicsJointComponent::OnRigHierarchyKeyChanged(const FRigHierarchyKey & InOldKey,const FRigHierarchyKey & InNewKey)
```

[Разбор связанной реализации](symbols-0230.md#sym-229520)

<a id="sym-229826"></a>

## FRigPhysicsJointComponent::GetDefaultComponentName

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsJointComponent.h, строка 67 · function

```
FName FRigPhysicsJointComponent::GetDefaultComponentName() const
```

Возвращает результат GetDefaultName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–67

```
67 Возвращает GetDefaultName()
```

<a id="sym-229827"></a>

## FRigPhysicsJointComponent::GetDefaultName

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsJointComponent.h, строка 69 · function

```
FName FRigPhysicsJointComponent::GetDefaultName()
```

Возвращает результат TEXT с аргументами "PhysicsJoint". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–69

```
69 Возвращает TEXT("PhysicsJoint")
```

<a id="sym-229828"></a>

## FRigUnit_AddPhysicsJoint::FRigUnit_AddPhysicsJoint

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsJointExecution.h, строка 20 · function

```
FRigUnit_AddPhysicsJoint::FRigUnit_AddPhysicsJoint()
```

AST · строки 20–27

```
22 Записывает в Owner.Type значение ERigElementType::Bone
23 Записывает в ParentBodyComponentKey.ElementKey.Type значение ERigElementType::Bone
24 Записывает в ParentBodyComponentKey.Name значение FRigPhysicsBodyComponent::GetDefaultName()
25 Записывает в ChildBodyComponentKey.ElementKey.Type значение ERigElementType::Bone
26 Записывает в ChildBodyComponentKey.Name значение FRigPhysicsBodyComponent::GetDefaultName()
```

<a id="sym-229829"></a>

## FRigUnit_AddPhysicsJoint::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsJointExecution.h, строка 29 · prototype

```
FRigUnit_AddPhysicsJoint::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229830"></a>

## FRigUnit_GetPhysicsJointExists::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsJointExecution.h, строка 66 · prototype

```
FRigUnit_GetPhysicsJointExists::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229831"></a>

## FRigUnit_HierarchySetJointData::FRigUnit_HierarchySetJointData

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsJointExecution.h, строка 85 · function

```
FRigUnit_HierarchySetJointData::FRigUnit_HierarchySetJointData()
```

AST · строки 85–89

```
87 Записывает в PhysicsJointComponentKey.ElementKey.Type значение ERigElementType::Bone
88 Записывает в PhysicsJointComponentKey.Name значение FRigPhysicsJointComponent::GetDefaultName()
```

<a id="sym-229832"></a>

## FRigUnit_HierarchySetJointData::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsJointExecution.h, строка 91 · prototype

```
FRigUnit_HierarchySetJointData::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229833"></a>

## FRigUnit_HierarchyGetJointData::FRigUnit_HierarchyGetJointData

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsJointExecution.h, строка 109 · function

```
FRigUnit_HierarchyGetJointData::FRigUnit_HierarchyGetJointData()
```

AST · строки 109–113

```
111 Записывает в PhysicsJointComponentKey.ElementKey.Type значение ERigElementType::Bone
112 Записывает в PhysicsJointComponentKey.Name значение FRigPhysicsJointComponent::GetDefaultName()
```

<a id="sym-229834"></a>

## FRigUnit_HierarchyGetJointData::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsJointExecution.h, строка 115 · prototype

```
FRigUnit_HierarchyGetJointData::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229835"></a>

## FRigUnit_HierarchySetJointLinearLimit::FRigUnit_HierarchySetJointLinearLimit

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsJointExecution.h, строка 133 · function

```
FRigUnit_HierarchySetJointLinearLimit::FRigUnit_HierarchySetJointLinearLimit()
```

AST · строки 133–137

```
135 Записывает в PhysicsJointComponentKey.ElementKey.Type значение ERigElementType::Bone
136 Записывает в PhysicsJointComponentKey.Name значение FRigPhysicsJointComponent::GetDefaultName()
```

<a id="sym-229836"></a>

## FRigUnit_HierarchySetJointLinearLimit::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsJointExecution.h, строка 139 · prototype

```
FRigUnit_HierarchySetJointLinearLimit::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229837"></a>

## FRigUnit_HierarchySetJointConeLimit::FRigUnit_HierarchySetJointConeLimit

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsJointExecution.h, строка 157 · function

```
FRigUnit_HierarchySetJointConeLimit::FRigUnit_HierarchySetJointConeLimit()
```

AST · строки 157–161

```
159 Записывает в PhysicsJointComponentKey.ElementKey.Type значение ERigElementType::Bone
160 Записывает в PhysicsJointComponentKey.Name значение FRigPhysicsJointComponent::GetDefaultName()
```

<a id="sym-229838"></a>

## FRigUnit_HierarchySetJointConeLimit::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsJointExecution.h, строка 163 · prototype

```
FRigUnit_HierarchySetJointConeLimit::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229839"></a>

## FRigUnit_HierarchySetJointTwistLimit::FRigUnit_HierarchySetJointTwistLimit

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsJointExecution.h, строка 181 · function

```
FRigUnit_HierarchySetJointTwistLimit::FRigUnit_HierarchySetJointTwistLimit()
```

AST · строки 181–185

```
183 Записывает в PhysicsJointComponentKey.ElementKey.Type значение ERigElementType::Bone
184 Записывает в PhysicsJointComponentKey.Name значение FRigPhysicsJointComponent::GetDefaultName()
```

<a id="sym-229840"></a>

## FRigUnit_HierarchySetJointTwistLimit::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsJointExecution.h, строка 187 · prototype

```
FRigUnit_HierarchySetJointTwistLimit::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229841"></a>

## FRigUnit_HierarchySetJointEnabled::FRigUnit_HierarchySetJointEnabled

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsJointExecution.h, строка 205 · function

```
FRigUnit_HierarchySetJointEnabled::FRigUnit_HierarchySetJointEnabled()
```

AST · строки 205–209

```
207 Записывает в PhysicsJointComponentKey.ElementKey.Type значение ERigElementType::Bone
208 Записывает в PhysicsJointComponentKey.Name значение FRigPhysicsJointComponent::GetDefaultName()
```

<a id="sym-229842"></a>

## FRigUnit_HierarchySetJointEnabled::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsJointExecution.h, строка 211 · prototype

```
FRigUnit_HierarchySetJointEnabled::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229843"></a>

## FRigUnit_HierarchySetJointDriveData::FRigUnit_HierarchySetJointDriveData

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsJointExecution.h, строка 229 · function

```
FRigUnit_HierarchySetJointDriveData::FRigUnit_HierarchySetJointDriveData()
```

AST · строки 229–233

```
231 Записывает в PhysicsJointComponentKey.ElementKey.Type значение ERigElementType::Bone
232 Записывает в PhysicsJointComponentKey.Name значение FRigPhysicsJointComponent::GetDefaultName()
```

<a id="sym-229844"></a>

## FRigUnit_HierarchySetJointDriveData::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsJointExecution.h, строка 235 · prototype

```
FRigUnit_HierarchySetJointDriveData::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229845"></a>

## FRigUnit_HierarchyGetJointDriveData::FRigUnit_HierarchyGetJointDriveData

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsJointExecution.h, строка 253 · function

```
FRigUnit_HierarchyGetJointDriveData::FRigUnit_HierarchyGetJointDriveData()
```

AST · строки 253–257

```
255 Записывает в PhysicsJointComponentKey.ElementKey.Type значение ERigElementType::Bone
256 Записывает в PhysicsJointComponentKey.Name значение FRigPhysicsJointComponent::GetDefaultName()
```

<a id="sym-229846"></a>

## FRigUnit_HierarchyGetJointDriveData::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsJointExecution.h, строка 259 · prototype

```
FRigUnit_HierarchyGetJointDriveData::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229847"></a>

## FRigUnit_HierarchySetJointDriveUseSkeletalAnimation::FRigUnit_HierarchySetJointDriveUseSkeletalAnimation

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsJointExecution.h, строка 277 · function

```
FRigUnit_HierarchySetJointDriveUseSkeletalAnimation::FRigUnit_HierarchySetJointDriveUseSkeletalAnimation()
```

AST · строки 277–281

```
279 Записывает в PhysicsJointComponentKey.ElementKey.Type значение ERigElementType::Bone
280 Записывает в PhysicsJointComponentKey.Name значение FRigPhysicsJointComponent::GetDefaultName()
```

<a id="sym-229848"></a>

## FRigUnit_HierarchySetJointDriveUseSkeletalAnimation::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsJointExecution.h, строка 283 · prototype

```
FRigUnit_HierarchySetJointDriveUseSkeletalAnimation::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229849"></a>

## FRigUnit_MakeArticulationJointData::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsJointExecution.h, строка 303 · prototype

```
FRigUnit_MakeArticulationJointData::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229850"></a>

## FRigUnit_MakeArticulationDriveData::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsJointExecution.h, строка 334 · prototype

```
FRigUnit_MakeArticulationDriveData::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229851"></a>

## FRigUnit_MakeDriveData::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsJointExecution.h, строка 376 · prototype

```
FRigUnit_MakeDriveData::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229852"></a>

## FRigPhysicsSolverComponent::DECLARE_RIG_COMPONENT_METHODS

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsSolverComponent.h, строка 24 · prototype

```
FRigPhysicsSolverComponent::DECLARE_RIG_COMPONENT_METHODS(FRigPhysicsSolverComponent)
```

[Одноимённые определения макроса](macros.md#macro-358)

<a id="sym-229853"></a>

## FRigPhysicsSolverComponent::Save

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsSolverComponent.h, строка 40 · prototype

```
UE_API void FRigPhysicsSolverComponent::Save(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0230.md#sym-229634)

<a id="sym-229854"></a>

## FRigPhysicsSolverComponent::Load

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsSolverComponent.h, строка 41 · prototype

```
UE_API void FRigPhysicsSolverComponent::Load(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0230.md#sym-229635)

<a id="sym-229855"></a>

## FRigPhysicsSolverComponent::GetIconForUI

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsSolverComponent.h, строка 44 · prototype

```
UE_API const FSlateIcon & FRigPhysicsSolverComponent::GetIconForUI() const
```

[Разбор связанной реализации](symbols-0230.md#sym-229638)

<a id="sym-229856"></a>

## FRigPhysicsSolverComponent::OnAddedToHierarchy

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsSolverComponent.h, строка 47 · prototype

```
UE_API void FRigPhysicsSolverComponent::OnAddedToHierarchy(URigHierarchy * InHierarchy,URigHierarchyController * InController)
```

[Разбор связанной реализации](symbols-0230.md#sym-229636)

<a id="sym-229857"></a>

## FRigPhysicsSolverComponent::GetDefaultComponentName

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsSolverComponent.h, строка 49 · function

```
FName FRigPhysicsSolverComponent::GetDefaultComponentName() const
```

Возвращает результат GetDefaultName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает GetDefaultName()
```

<a id="sym-229858"></a>

## FRigPhysicsSolverComponent::GetDefaultName

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsSolverComponent.h, строка 50 · function

```
FName FRigPhysicsSolverComponent::GetDefaultName()
```

Возвращает результат TEXT с аргументами "PhysicsSolver". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает TEXT("PhysicsSolver")
```

<a id="sym-229859"></a>

## FRigPhysicsSolverComponent::GetPhysicsSolver

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsSolverComponent.h, строка 55 · prototype

```
FRigPhysicsSolver * FRigPhysicsSolverComponent::GetPhysicsSolver() const
```

[Разбор связанной реализации](symbols-0230.md#sym-229637)

Комментарий исходника

```
This will make the internally owned solver if necessary, and return it. Note that there's no
danger of this being called concurrently from different threads, since each FRigPhysicsSolver
is owned by just one rig.
```

<a id="sym-229860"></a>

## FRigUnit_AddPhysicsSolver::FRigUnit_AddPhysicsSolver

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsSolverExecution.h, строка 25 · function

```
FRigUnit_AddPhysicsSolver::FRigUnit_AddPhysicsSolver()
```

AST · строки 25–35

```
27 Записывает в Owner.Type значение ERigElementType::Bone
31 Записывает в SolverSettings.Collision.Material.Friction значение 1.0f
32 Записывает в SolverSettings.Collision.Material.Restitution значение 1.0f
33 Записывает в SolverSettings.Collision.Material.FrictionCombineMode значение ERigPhysicsCombineMode::Multiply
34 Записывает в SolverSettings.Collision.Material.RestitutionCombineMode значение ERigPhysicsCombineMode::Multiply
```

<a id="sym-229861"></a>

## FRigUnit_AddPhysicsSolver::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsSolverExecution.h, строка 37 · prototype

```
FRigUnit_AddPhysicsSolver::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229862"></a>

## FRigUnit_AddPhysicsSolver::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsSolverExecution.h, строка 62 · prototype

```
FRigUnit_AddPhysicsSolver::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

Комментарий исходника

```
Maps the legacy SimulationSpaceSettings pin onto the FRigUnit_SpawnPhysicsSolver layout
(SpaceMotion + TeleportDetection sub-pins). Lets users right-click and upgrade to the new
node manually; the deprecated Execute body stays functional for graphs that haven't been
upgraded yet.
```

<a id="sym-229863"></a>

## FRigUnit_SpawnPhysicsSolver::FRigUnit_SpawnPhysicsSolver

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsSolverExecution.h, строка 74 · function

```
FRigUnit_SpawnPhysicsSolver::FRigUnit_SpawnPhysicsSolver()
```

AST · строки 74–84

```
76 Записывает в Owner.Type значение ERigElementType::Bone
80 Записывает в SolverSettings.Collision.Material.Friction значение 1.0f
81 Записывает в SolverSettings.Collision.Material.Restitution значение 1.0f
82 Записывает в SolverSettings.Collision.Material.FrictionCombineMode значение ERigPhysicsCombineMode::Multiply
83 Записывает в SolverSettings.Collision.Material.RestitutionCombineMode значение ERigPhysicsCombineMode::Multiply
```

<a id="sym-229864"></a>

## FRigUnit_SpawnPhysicsSolver::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsSolverExecution.h, строка 86 · prototype

```
FRigUnit_SpawnPhysicsSolver::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229865"></a>

## FRigUnit_GetPhysicsSolverExists::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsSolverExecution.h, строка 116 · prototype

```
FRigUnit_GetPhysicsSolverExists::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229866"></a>

## FRigUnit_InstantiatePhysics::FRigUnit_InstantiatePhysics

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsSolverExecution.h, строка 138 · function

```
FRigUnit_InstantiatePhysics::FRigUnit_InstantiatePhysics()
```

AST · строки 138–142

```
140 Записывает в PhysicsSolverComponentKey.ElementKey.Type значение ERigElementType::Bone
141 Записывает в PhysicsSolverComponentKey.Name значение FRigPhysicsSolverComponent::GetDefaultName()
```

<a id="sym-229867"></a>

## FRigUnit_InstantiatePhysics::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsSolverExecution.h, строка 144 · prototype

```
FRigUnit_InstantiatePhysics::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229868"></a>

## FRigUnit_StepPhysicsSolver::FRigUnit_StepPhysicsSolver

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsSolverExecution.h, строка 158 · function

```
FRigUnit_StepPhysicsSolver::FRigUnit_StepPhysicsSolver()
```

AST · строки 158–162

```
160 Записывает в PhysicsSolverComponentKey.ElementKey.Type значение ERigElementType::Bone
161 Записывает в PhysicsSolverComponentKey.Name значение FRigPhysicsSolverComponent::GetDefaultName()
```

<a id="sym-229869"></a>

## FRigUnit_StepPhysicsSolver::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsSolverExecution.h, строка 164 · prototype

```
FRigUnit_StepPhysicsSolver::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229870"></a>

## FRigUnit_StepPhysicsSolver::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsSolverExecution.h, строка 193 · prototype

```
FRigUnit_StepPhysicsSolver::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229871"></a>

## FRigUnit_StepPhysicsSolver1::FRigUnit_StepPhysicsSolver1

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsSolverExecution.h, строка 203 · function

```
FRigUnit_StepPhysicsSolver1::FRigUnit_StepPhysicsSolver1()
```

AST · строки 203–207

```
205 Записывает в PhysicsSolverComponentKey.ElementKey.Type значение ERigElementType::Bone
206 Записывает в PhysicsSolverComponentKey.Name значение FRigPhysicsSolverComponent::GetDefaultName()
```

<a id="sym-229872"></a>

## FRigUnit_StepPhysicsSolver1::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsSolverExecution.h, строка 209 · prototype

```
FRigUnit_StepPhysicsSolver1::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229873"></a>

## FRigUnit_SetPhysicsSolverSimulationSpaceSettings::FRigUnit_SetPhysicsSolverSimulationSpaceSettings

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsSolverExecution.h, строка 265 · function

```
FRigUnit_SetPhysicsSolverSimulationSpaceSettings::FRigUnit_SetPhysicsSolverSimulationSpaceSettings()
```

AST · строки 265–269

```
267 Записывает в PhysicsSolverComponentKey.ElementKey.Type значение ERigElementType::Bone
268 Записывает в PhysicsSolverComponentKey.Name значение FRigPhysicsSolverComponent::GetDefaultName()
```

<a id="sym-229874"></a>

## FRigUnit_SetPhysicsSolverSimulationSpaceSettings::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsSolverExecution.h, строка 271 · prototype

```
FRigUnit_SetPhysicsSolverSimulationSpaceSettings::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229875"></a>

## FRigUnit_SetPhysicsSolverSimulationSpaceSettings::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsSolverExecution.h, строка 284 · prototype

```
FRigUnit_SetPhysicsSolverSimulationSpaceSettings::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

Комментарий исходника

```
Returns an invalid upgrade info so existing graphs keep this node in place rather than
auto-swapping it. The Execute body remains functional.
```

<a id="sym-229876"></a>

## FRigUnit_GetPhysicsSolverSimulationSpaceSettings::FRigUnit_GetPhysicsSolverSimulationSpaceSettings

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsSolverExecution.h, строка 297 · function

```
FRigUnit_GetPhysicsSolverSimulationSpaceSettings::FRigUnit_GetPhysicsSolverSimulationSpaceSettings()
```

AST · строки 297–301

```
299 Записывает в PhysicsSolverComponentKey.ElementKey.Type значение ERigElementType::Bone
300 Записывает в PhysicsSolverComponentKey.Name значение FRigPhysicsSolverComponent::GetDefaultName()
```

<a id="sym-229877"></a>

## FRigUnit_GetPhysicsSolverSimulationSpaceSettings::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsSolverExecution.h, строка 303 · prototype

```
FRigUnit_GetPhysicsSolverSimulationSpaceSettings::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229878"></a>

## FRigUnit_GetPhysicsSolverSimulationSpaceSettings::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsSolverExecution.h, строка 316 · prototype

```
FRigUnit_GetPhysicsSolverSimulationSpaceSettings::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

Комментарий исходника

```
Returns an invalid upgrade info so existing graphs keep this node in place rather than
auto-swapping it. The Execute body remains functional.
```

<a id="sym-229879"></a>

## FRigUnit_SetPhysicsSolverSpaceMotion::FRigUnit_SetPhysicsSolverSpaceMotion

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsSolverExecution.h, строка 327 · function

```
FRigUnit_SetPhysicsSolverSpaceMotion::FRigUnit_SetPhysicsSolverSpaceMotion()
```

AST · строки 327–331

```
329 Записывает в PhysicsSolverComponentKey.ElementKey.Type значение ERigElementType::Bone
330 Записывает в PhysicsSolverComponentKey.Name значение FRigPhysicsSolverComponent::GetDefaultName()
```

<a id="sym-229880"></a>

## FRigUnit_SetPhysicsSolverSpaceMotion::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsSolverExecution.h, строка 333 · prototype

```
FRigUnit_SetPhysicsSolverSpaceMotion::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229881"></a>

## FRigUnit_GetPhysicsSolverSpaceMotion::FRigUnit_GetPhysicsSolverSpaceMotion

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsSolverExecution.h, строка 351 · function

```
FRigUnit_GetPhysicsSolverSpaceMotion::FRigUnit_GetPhysicsSolverSpaceMotion()
```

AST · строки 351–355

```
353 Записывает в PhysicsSolverComponentKey.ElementKey.Type значение ERigElementType::Bone
354 Записывает в PhysicsSolverComponentKey.Name значение FRigPhysicsSolverComponent::GetDefaultName()
```

<a id="sym-229882"></a>

## FRigUnit_GetPhysicsSolverSpaceMotion::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsSolverExecution.h, строка 357 · prototype

```
FRigUnit_GetPhysicsSolverSpaceMotion::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229883"></a>

## FRigUnit_SetPhysicsSolverTeleportDetection::FRigUnit_SetPhysicsSolverTeleportDetection

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsSolverExecution.h, строка 376 · function

```
FRigUnit_SetPhysicsSolverTeleportDetection::FRigUnit_SetPhysicsSolverTeleportDetection()
```

AST · строки 376–380

```
378 Записывает в PhysicsSolverComponentKey.ElementKey.Type значение ERigElementType::Bone
379 Записывает в PhysicsSolverComponentKey.Name значение FRigPhysicsSolverComponent::GetDefaultName()
```

<a id="sym-229884"></a>

## FRigUnit_SetPhysicsSolverTeleportDetection::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsSolverExecution.h, строка 382 · prototype

```
FRigUnit_SetPhysicsSolverTeleportDetection::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229885"></a>

## FRigUnit_GetPhysicsSolverTeleportDetection::FRigUnit_GetPhysicsSolverTeleportDetection

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsSolverExecution.h, строка 400 · function

```
FRigUnit_GetPhysicsSolverTeleportDetection::FRigUnit_GetPhysicsSolverTeleportDetection()
```

AST · строки 400–404

```
402 Записывает в PhysicsSolverComponentKey.ElementKey.Type значение ERigElementType::Bone
403 Записывает в PhysicsSolverComponentKey.Name значение FRigPhysicsSolverComponent::GetDefaultName()
```

<a id="sym-229886"></a>

## FRigUnit_GetPhysicsSolverTeleportDetection::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsSolverExecution.h, строка 406 · prototype

```
FRigUnit_GetPhysicsSolverTeleportDetection::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229887"></a>

## FRigUnit_SetPhysicsSolverExternalVelocity::FRigUnit_SetPhysicsSolverExternalVelocity

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsSolverExecution.h, строка 425 · function

```
FRigUnit_SetPhysicsSolverExternalVelocity::FRigUnit_SetPhysicsSolverExternalVelocity()
```

AST · строки 425–429

```
427 Записывает в PhysicsSolverComponentKey.ElementKey.Type значение ERigElementType::Bone
428 Записывает в PhysicsSolverComponentKey.Name значение FRigPhysicsSolverComponent::GetDefaultName()
```

<a id="sym-229888"></a>

## FRigUnit_SetPhysicsSolverExternalVelocity::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsSolverExecution.h, строка 431 · prototype

```
FRigUnit_SetPhysicsSolverExternalVelocity::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229889"></a>

## FRigUnit_TrackInputPose::FRigUnit_TrackInputPose

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsSolverExecution.h, строка 469 · function

```
FRigUnit_TrackInputPose::FRigUnit_TrackInputPose()
```

AST · строки 469–473

```
471 Записывает в PhysicsSolverComponentKey.ElementKey.Type значение ERigElementType::Bone
472 Записывает в PhysicsSolverComponentKey.Name значение FRigPhysicsSolverComponent::GetDefaultName()
```

<a id="sym-229890"></a>

## FRigUnit_TrackInputPose::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsSolverExecution.h, строка 475 · prototype

```
FRigUnit_TrackInputPose::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229891"></a>

## FRigUnit_TrackInputPose::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsSolverExecution.h, строка 493 · prototype

```
FRigUnit_TrackInputPose::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

Комментарий исходника

```
Returns an invalid upgrade info so existing graphs keep this node in place rather than
auto-swapping it. The Execute body remains functional.
```

<a id="sym-229892"></a>

## FRigUnit_GetPhysicsSolverSpaceData::FRigUnit_GetPhysicsSolverSpaceData

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsSolverExecution.h, строка 504 · function

```
FRigUnit_GetPhysicsSolverSpaceData::FRigUnit_GetPhysicsSolverSpaceData()
```

AST · строки 504–508

```
506 Записывает в PhysicsSolverComponentKey.ElementKey.Type значение ERigElementType::Bone
507 Записывает в PhysicsSolverComponentKey.Name значение FRigPhysicsSolverComponent::GetDefaultName()
```

<a id="sym-229893"></a>

## FRigUnit_GetPhysicsSolverSpaceData::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsSolverExecution.h, строка 510 · prototype

```
FRigUnit_GetPhysicsSolverSpaceData::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229894"></a>

## FRigUnit_HierarchySetPhysicsSolverAllowCCD::FRigUnit_HierarchySetPhysicsSolverAllowCCD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsSolverExecution.h, строка 545 · function

```
FRigUnit_HierarchySetPhysicsSolverAllowCCD::FRigUnit_HierarchySetPhysicsSolverAllowCCD()
```

AST · строки 545–549

```
547 Записывает в PhysicsSolverComponentKey.ElementKey.Type значение ERigElementType::Bone
548 Записывает в PhysicsSolverComponentKey.Name значение FRigPhysicsSolverComponent::GetDefaultName()
```

<a id="sym-229895"></a>

## FRigUnit_HierarchySetPhysicsSolverAllowCCD::RIGVM_METHOD

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/Public/RigPhysicsSolverExecution.h, строка 551 · prototype

```
FRigUnit_HierarchySetPhysicsSolverAllowCCD::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-229896"></a>

## ControlRigPhysicsEditor::FCVarSimpleToggleBinding::FCVarSimpleToggleBinding

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/ControlRigPhysicsCVarBindings.cpp, строка 18 · function

```
ControlRigPhysicsEditor::FCVarSimpleToggleBinding::FCVarSimpleToggleBinding(const FString & InCVarName,const FText & InTooltip)
```

AST · строки 18–22

```
19 Инициализирует — : Tooltip(InTooltip)
21 Записывает в CachedCVar значение IConsoleManager::Get().FindConsoleVariable(*InCVarName)
```

<a id="sym-229897"></a>

## ControlRigPhysicsEditor::FCVarSimpleToggleBinding::~FCVarSimpleToggleBinding

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/ControlRigPhysicsCVarBindings.cpp, строка 25 · function

```
ControlRigPhysicsEditor::FCVarSimpleToggleBinding::~FCVarSimpleToggleBinding()
```

AST · строки 25–31

```
27 Если (CachedCVar && OnChangedHandle.IsValid())
29   Вызывает CachedCVar->OnChangedDelegate().Remove(OnChangedHandle)
```

<a id="sym-229898"></a>

## ControlRigPhysicsEditor::FCVarSimpleToggleBinding::Initialize

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/ControlRigPhysicsCVarBindings.cpp, строка 34 · function

```
void ControlRigPhysicsEditor::FCVarSimpleToggleBinding::Initialize(TWeakPtr<SWidget> InOwnerWidget)
```

AST · строки 34–42

```
36 Записывает в OwnerWidget значение InOwnerWidget
37 Если (CachedCVar && !OnChangedHandle.IsValid())
39   Записывает в OnChangedHandle значение CachedCVar->OnChangedDelegate().AddSP( AsShared(), &FCVarSimpleToggleBinding::HandleCVarChanged)
```

<a id="sym-229899"></a>

## ControlRigPhysicsEditor::FCVarSimpleToggleBinding::BuildOverrideCell

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/ControlRigPhysicsCVarBindings.cpp, строка 45 · function

```
TSharedRef<SWidget> ControlRigPhysicsEditor::FCVarSimpleToggleBinding::BuildOverrideCell()
```

Возвращает результат SNew с аргументами SSpacer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–49

```
48 Возвращает SNew(SSpacer)
```

<a id="sym-229900"></a>

## ControlRigPhysicsEditor::FCVarSimpleToggleBinding::BuildValueCell

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/ControlRigPhysicsCVarBindings.cpp, строка 52 · function

```
TSharedRef<SWidget> ControlRigPhysicsEditor::FCVarSimpleToggleBinding::BuildValueCell()
```

AST · строки 52–59

```
54 Возвращает SNew(SCheckBox) .IsChecked(this, &FCVarSimpleToggleBinding::GetValueCheckState) .OnCheckStateChanged(this, &FCVarSimpleToggleBinding::OnValueCheckStateChanged) .IsEnabled(CachedCVar != nullptr) .ToolTipText(Tooltip)
```

<a id="sym-229901"></a>

## ControlRigPhysicsEditor::FCVarSimpleToggleBinding::HandleCVarChanged

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/ControlRigPhysicsCVarBindings.cpp, строка 62 · function

```
void ControlRigPhysicsEditor::FCVarSimpleToggleBinding::HandleCVarChanged(IConsoleVariable *)
```

AST · строки 62–68

```
64 Если (TSharedPtr<SWidget> Owner = OwnerWidget.Pin())
66   Вызывает Owner->Invalidate(EInvalidateWidgetReason::Paint)
```

<a id="sym-229902"></a>

## ControlRigPhysicsEditor::FCVarSimpleToggleBinding::GetValueCheckState

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/ControlRigPhysicsCVarBindings.cpp, строка 71 · function

```
ECheckBoxState ControlRigPhysicsEditor::FCVarSimpleToggleBinding::GetValueCheckState() const
```

AST · строки 71–78

```
73 Если (!CachedCVar)
75   Возвращает ECheckBoxState::Unchecked
77 Возвращает CachedCVar->GetInt() != 0 ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-229903"></a>

## ControlRigPhysicsEditor::FCVarSimpleToggleBinding::OnValueCheckStateChanged

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/ControlRigPhysicsCVarBindings.cpp, строка 81 · function

```
void ControlRigPhysicsEditor::FCVarSimpleToggleBinding::OnValueCheckStateChanged(ECheckBoxState NewState)
```

AST · строки 81–89

```
83 Если (!CachedCVar)
85   Завершает вызов без значения
87 Объявляет — const int32 NewValue = (NewState == ECheckBoxState::Checked) ? 1 : 0;
88 Вызывает CachedCVar->Set(NewValue, ECVF_SetByConsole)
```

<a id="sym-229904"></a>

## ControlRigPhysicsEditor::FCVarOverrideToggleBinding::FCVarOverrideToggleBinding

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/ControlRigPhysicsCVarBindings.cpp, строка 97 · function

```
ControlRigPhysicsEditor::FCVarOverrideToggleBinding::FCVarOverrideToggleBinding(const FString & InCVarName,const FText & InTooltip)
```

AST · строки 97–109

```
98 Инициализирует — : Tooltip(InTooltip)
100 Записывает в CachedCVar значение IConsoleManager::Get().FindConsoleVariable(*InCVarName)
101 Если (CachedCVar)
103   Объявляет — const int32 CurrentValue = CachedCVar->GetInt();
104   Если (CurrentValue == 0 || CurrentValue == 1)
106     Записывает в PendingValue значение CurrentValue
```

<a id="sym-229905"></a>

## ControlRigPhysicsEditor::FCVarOverrideToggleBinding::~FCVarOverrideToggleBinding

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/ControlRigPhysicsCVarBindings.cpp, строка 112 · function

```
ControlRigPhysicsEditor::FCVarOverrideToggleBinding::~FCVarOverrideToggleBinding()
```

AST · строки 112–118

```
114 Если (CachedCVar && OnChangedHandle.IsValid())
116   Вызывает CachedCVar->OnChangedDelegate().Remove(OnChangedHandle)
```

<a id="sym-229906"></a>

## ControlRigPhysicsEditor::FCVarOverrideToggleBinding::Initialize

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/ControlRigPhysicsCVarBindings.cpp, строка 121 · function

```
void ControlRigPhysicsEditor::FCVarOverrideToggleBinding::Initialize(TWeakPtr<SWidget> InOwnerWidget)
```

AST · строки 121–129

```
123 Записывает в OwnerWidget значение InOwnerWidget
124 Если (CachedCVar && !OnChangedHandle.IsValid())
126   Записывает в OnChangedHandle значение CachedCVar->OnChangedDelegate().AddSP( AsShared(), &FCVarOverrideToggleBinding::HandleCVarChanged)
```

<a id="sym-229907"></a>

## ControlRigPhysicsEditor::FCVarOverrideToggleBinding::BuildOverrideCell

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/ControlRigPhysicsCVarBindings.cpp, строка 132 · function

```
TSharedRef<SWidget> ControlRigPhysicsEditor::FCVarOverrideToggleBinding::BuildOverrideCell()
```

AST · строки 132–139

```
134 Возвращает SNew(SCheckBox) .IsChecked(this, &FCVarOverrideToggleBinding::GetApplyCheckState) .OnCheckStateChanged(this, &FCVarOverrideToggleBinding::OnApplyCheckStateChanged) .IsEnabled(CachedCVar != nullptr) .ToolTipText(Tooltip)
```

<a id="sym-229908"></a>

## ControlRigPhysicsEditor::FCVarOverrideToggleBinding::BuildValueCell

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/ControlRigPhysicsCVarBindings.cpp, строка 142 · function

```
TSharedRef<SWidget> ControlRigPhysicsEditor::FCVarOverrideToggleBinding::BuildValueCell()
```

AST · строки 142–149

```
144 Возвращает SNew(SCheckBox) .IsChecked(this, &FCVarOverrideToggleBinding::GetValueCheckState) .OnCheckStateChanged(this, &FCVarOverrideToggleBinding::OnValueCheckStateChanged) .IsEnabled(this, &FCVarOverrideToggleBinding::IsValueToggleEnabled) .ToolTipText(Tooltip)
```

<a id="sym-229909"></a>

## ControlRigPhysicsEditor::FCVarOverrideToggleBinding::HandleCVarChanged

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/ControlRigPhysicsCVarBindings.cpp, строка 152 · function

```
void ControlRigPhysicsEditor::FCVarOverrideToggleBinding::HandleCVarChanged(IConsoleVariable *)
```

AST · строки 152–166

```
154 Если (CachedCVar)
156   Объявляет — const int32 CurrentValue = CachedCVar->GetInt();
157   Если (CurrentValue == 0 || CurrentValue == 1)
159     Записывает в PendingValue значение CurrentValue
162 Если (TSharedPtr<SWidget> Owner = OwnerWidget.Pin())
164   Вызывает Owner->Invalidate(EInvalidateWidgetReason::Paint)
```

<a id="sym-229910"></a>

## ControlRigPhysicsEditor::FCVarOverrideToggleBinding::GetApplyCheckState

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/ControlRigPhysicsCVarBindings.cpp, строка 169 · function

```
ECheckBoxState ControlRigPhysicsEditor::FCVarOverrideToggleBinding::GetApplyCheckState() const
```

AST · строки 169–176

```
171 Если (!CachedCVar)
173   Возвращает ECheckBoxState::Unchecked
175 Возвращает CachedCVar->GetInt() >= 0 ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-229911"></a>

## ControlRigPhysicsEditor::FCVarOverrideToggleBinding::OnApplyCheckStateChanged

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/ControlRigPhysicsCVarBindings.cpp, строка 179 · function

```
void ControlRigPhysicsEditor::FCVarOverrideToggleBinding::OnApplyCheckStateChanged(ECheckBoxState NewState)
```

AST · строки 179–193

```
181 Если (!CachedCVar)
183   Завершает вызов без значения
185 Если (NewState == ECheckBoxState::Checked)
187   Вызывает CachedCVar->Set(PendingValue, ECVF_SetByConsole)
189 Иначе
191   Вызывает CachedCVar->Set(-1, ECVF_SetByConsole)
```

<a id="sym-229912"></a>

## ControlRigPhysicsEditor::FCVarOverrideToggleBinding::GetValueCheckState

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/ControlRigPhysicsCVarBindings.cpp, строка 196 · function

```
ECheckBoxState ControlRigPhysicsEditor::FCVarOverrideToggleBinding::GetValueCheckState() const
```

AST · строки 196–205

```
198 Если (!CachedCVar)
200   Возвращает ECheckBoxState::Unchecked
202 Объявляет — const int32 CurrentValue = CachedCVar->GetInt();
203 Объявляет — const int32 ValueToShow = (CurrentValue >= 0) ? CurrentValue : PendingValue;
204 Возвращает ValueToShow != 0 ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-229913"></a>

## ControlRigPhysicsEditor::FCVarOverrideToggleBinding::OnValueCheckStateChanged

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/ControlRigPhysicsCVarBindings.cpp, строка 208 · function

```
void ControlRigPhysicsEditor::FCVarOverrideToggleBinding::OnValueCheckStateChanged(ECheckBoxState NewState)
```

AST · строки 208–219

```
210 Если (!CachedCVar)
212   Завершает вызов без значения
214 Записывает в PendingValue значение (NewState == ECheckBoxState::Checked) ? 1 : 0
215 Если (CachedCVar->GetInt() >= 0)
217   Вызывает CachedCVar->Set(PendingValue, ECVF_SetByConsole)
```

<a id="sym-229914"></a>

## ControlRigPhysicsEditor::FCVarOverrideToggleBinding::IsValueToggleEnabled

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/ControlRigPhysicsCVarBindings.cpp, строка 222 · function

```
bool ControlRigPhysicsEditor::FCVarOverrideToggleBinding::IsValueToggleEnabled() const
```

AST · строки 222–225

```
224 Возвращает CachedCVar != nullptr && CachedCVar->GetInt() >= 0
```

<a id="sym-229915"></a>

## ControlRigPhysicsEditor::FCVarSimpleToggleBinding::FCVarSimpleToggleBinding

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/ControlRigPhysicsCVarBindings.h, строка 41 · prototype

```
ControlRigPhysicsEditor::FCVarSimpleToggleBinding::FCVarSimpleToggleBinding(const FString & InCVarName,const FText & InTooltip)
```

[Разбор связанной реализации](symbols-0230.md#sym-229896)

<a id="sym-229916"></a>

## ControlRigPhysicsEditor::FCVarSimpleToggleBinding::~FCVarSimpleToggleBinding

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/ControlRigPhysicsCVarBindings.h, строка 42 · prototype

```
ControlRigPhysicsEditor::FCVarSimpleToggleBinding::~FCVarSimpleToggleBinding()
```

[Разбор связанной реализации](symbols-0230.md#sym-229897)

<a id="sym-229917"></a>

## ControlRigPhysicsEditor::FCVarSimpleToggleBinding::Initialize

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/ControlRigPhysicsCVarBindings.h, строка 44 · prototype

```
void ControlRigPhysicsEditor::FCVarSimpleToggleBinding::Initialize(TWeakPtr<SWidget> InOwnerWidget)
```

[Разбор связанной реализации](symbols-0230.md#sym-229898)

<a id="sym-229918"></a>

## ControlRigPhysicsEditor::FCVarSimpleToggleBinding::BuildOverrideCell

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/ControlRigPhysicsCVarBindings.h, строка 46 · prototype

```
TSharedRef<SWidget> ControlRigPhysicsEditor::FCVarSimpleToggleBinding::BuildOverrideCell()
```

[Разбор связанной реализации](symbols-0230.md#sym-229899)

<a id="sym-229919"></a>

## ControlRigPhysicsEditor::FCVarSimpleToggleBinding::BuildValueCell

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/ControlRigPhysicsCVarBindings.h, строка 47 · prototype

```
TSharedRef<SWidget> ControlRigPhysicsEditor::FCVarSimpleToggleBinding::BuildValueCell()
```

[Разбор связанной реализации](symbols-0230.md#sym-229900)

<a id="sym-229920"></a>

## ControlRigPhysicsEditor::FCVarSimpleToggleBinding::HandleCVarChanged

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/ControlRigPhysicsCVarBindings.h, строка 50 · prototype

```
void ControlRigPhysicsEditor::FCVarSimpleToggleBinding::HandleCVarChanged(IConsoleVariable * InVariable)
```

[Разбор связанной реализации](symbols-0230.md#sym-229901)

<a id="sym-229921"></a>

## ControlRigPhysicsEditor::FCVarSimpleToggleBinding::GetValueCheckState

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/ControlRigPhysicsCVarBindings.h, строка 51 · prototype

```
ECheckBoxState ControlRigPhysicsEditor::FCVarSimpleToggleBinding::GetValueCheckState() const
```

[Разбор связанной реализации](symbols-0230.md#sym-229902)

<a id="sym-229922"></a>

## ControlRigPhysicsEditor::FCVarSimpleToggleBinding::OnValueCheckStateChanged

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/ControlRigPhysicsCVarBindings.h, строка 52 · prototype

```
void ControlRigPhysicsEditor::FCVarSimpleToggleBinding::OnValueCheckStateChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-0230.md#sym-229903)

<a id="sym-229923"></a>

## ControlRigPhysicsEditor::FCVarOverrideToggleBinding::FCVarOverrideToggleBinding

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/ControlRigPhysicsCVarBindings.h, строка 66 · prototype

```
ControlRigPhysicsEditor::FCVarOverrideToggleBinding::FCVarOverrideToggleBinding(const FString & InCVarName,const FText & InTooltip)
```

[Разбор связанной реализации](symbols-0230.md#sym-229904)

<a id="sym-229924"></a>

## ControlRigPhysicsEditor::FCVarOverrideToggleBinding::~FCVarOverrideToggleBinding

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/ControlRigPhysicsCVarBindings.h, строка 67 · prototype

```
ControlRigPhysicsEditor::FCVarOverrideToggleBinding::~FCVarOverrideToggleBinding()
```

[Разбор связанной реализации](symbols-0230.md#sym-229905)

<a id="sym-229925"></a>

## ControlRigPhysicsEditor::FCVarOverrideToggleBinding::Initialize

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/ControlRigPhysicsCVarBindings.h, строка 69 · prototype

```
void ControlRigPhysicsEditor::FCVarOverrideToggleBinding::Initialize(TWeakPtr<SWidget> InOwnerWidget)
```

[Разбор связанной реализации](symbols-0230.md#sym-229906)

<a id="sym-229926"></a>

## ControlRigPhysicsEditor::FCVarOverrideToggleBinding::BuildOverrideCell

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/ControlRigPhysicsCVarBindings.h, строка 71 · prototype

```
TSharedRef<SWidget> ControlRigPhysicsEditor::FCVarOverrideToggleBinding::BuildOverrideCell()
```

[Разбор связанной реализации](symbols-0230.md#sym-229907)

<a id="sym-229927"></a>

## ControlRigPhysicsEditor::FCVarOverrideToggleBinding::BuildValueCell

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/ControlRigPhysicsCVarBindings.h, строка 72 · prototype

```
TSharedRef<SWidget> ControlRigPhysicsEditor::FCVarOverrideToggleBinding::BuildValueCell()
```

[Разбор связанной реализации](symbols-0230.md#sym-229908)

<a id="sym-229928"></a>

## ControlRigPhysicsEditor::FCVarOverrideToggleBinding::HandleCVarChanged

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/ControlRigPhysicsCVarBindings.h, строка 75 · prototype

```
void ControlRigPhysicsEditor::FCVarOverrideToggleBinding::HandleCVarChanged(IConsoleVariable * InVariable)
```

[Разбор связанной реализации](symbols-0230.md#sym-229909)

<a id="sym-229929"></a>

## ControlRigPhysicsEditor::FCVarOverrideToggleBinding::GetApplyCheckState

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/ControlRigPhysicsCVarBindings.h, строка 77 · prototype

```
ECheckBoxState ControlRigPhysicsEditor::FCVarOverrideToggleBinding::GetApplyCheckState() const
```

[Разбор связанной реализации](symbols-0230.md#sym-229910)

<a id="sym-229930"></a>

## ControlRigPhysicsEditor::FCVarOverrideToggleBinding::OnApplyCheckStateChanged

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/ControlRigPhysicsCVarBindings.h, строка 78 · prototype

```
void ControlRigPhysicsEditor::FCVarOverrideToggleBinding::OnApplyCheckStateChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-0230.md#sym-229911)

<a id="sym-229931"></a>

## ControlRigPhysicsEditor::FCVarOverrideToggleBinding::GetValueCheckState

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/ControlRigPhysicsCVarBindings.h, строка 80 · prototype

```
ECheckBoxState ControlRigPhysicsEditor::FCVarOverrideToggleBinding::GetValueCheckState() const
```

[Разбор связанной реализации](symbols-0230.md#sym-229912)

<a id="sym-229932"></a>

## ControlRigPhysicsEditor::FCVarOverrideToggleBinding::OnValueCheckStateChanged

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/ControlRigPhysicsCVarBindings.h, строка 81 · prototype

```
void ControlRigPhysicsEditor::FCVarOverrideToggleBinding::OnValueCheckStateChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-0230.md#sym-229913)

<a id="sym-229933"></a>

## ControlRigPhysicsEditor::FCVarOverrideToggleBinding::IsValueToggleEnabled

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/ControlRigPhysicsCVarBindings.h, строка 82 · prototype

```
bool ControlRigPhysicsEditor::FCVarOverrideToggleBinding::IsValueToggleEnabled() const
```

[Разбор связанной реализации](symbols-0230.md#sym-229914)

<a id="sym-229934"></a>

## ControlRigPhysicsEditor::FCVarOverrideNumericBinding::FCVarOverrideNumericBinding

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/ControlRigPhysicsCVarBindings.h, строка 100 · function

```
ControlRigPhysicsEditor::FCVarOverrideNumericBinding::FCVarOverrideNumericBinding(const FString & InCVarName,const FText & InTooltip,NumericType InDefaultValue,NumericType InMinAllowedValue)
```

AST · строки 100–118

```
105 Инициализирует — : Tooltip(InTooltip) , PendingValue(InDefaultValue) , MinAllowedValue(InMinAllowedValue)
109 Записывает в CachedCVar значение IConsoleManager::Get().FindConsoleVariable(*InCVarName)
110 Если (CachedCVar)
112   Объявляет — const NumericType CurrentValue = ReadCVar();
113   Если (CurrentValue >= NumericType(0))
115     Записывает в PendingValue значение CurrentValue
```

<a id="sym-229935"></a>

## ControlRigPhysicsEditor::FCVarOverrideNumericBinding::~FCVarOverrideNumericBinding

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/ControlRigPhysicsCVarBindings.h, строка 121 · function

```
ControlRigPhysicsEditor::FCVarOverrideNumericBinding::~FCVarOverrideNumericBinding()
```

AST · строки 121–127

```
123 Если (CachedCVar && OnChangedHandle.IsValid())
125   Вызывает CachedCVar->OnChangedDelegate().Remove(OnChangedHandle)
```

<a id="sym-229936"></a>

## ControlRigPhysicsEditor::FCVarOverrideNumericBinding::Initialize

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/ControlRigPhysicsCVarBindings.h, строка 130 · function

```
void ControlRigPhysicsEditor::FCVarOverrideNumericBinding::Initialize(TWeakPtr<SWidget> InOwnerWidget)
```

AST · строки 130–138

```
132 Записывает в OwnerWidget значение InOwnerWidget
133 Если (CachedCVar && !OnChangedHandle.IsValid())
135   Записывает в OnChangedHandle значение CachedCVar->OnChangedDelegate().AddSP( this->AsShared(), &FCVarOverrideNumericBinding<NumericType>::HandleCVarChanged)
```

<a id="sym-229937"></a>

## ControlRigPhysicsEditor::FCVarOverrideNumericBinding::BuildOverrideCell

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/ControlRigPhysicsCVarBindings.h, строка 141 · function

```
TSharedRef<SWidget> ControlRigPhysicsEditor::FCVarOverrideNumericBinding::BuildOverrideCell()
```

AST · строки 141–148

```
143 Возвращает SNew(SCheckBox) .IsChecked(this, &FCVarOverrideNumericBinding<NumericType>::GetApplyCheckState) .OnCheckStateChanged(this, &FCVarOverrideNumericBinding<NumericType>::OnApplyCheckStateChanged) .IsEnabled(CachedCVar != nullptr) .ToolTipText(Tooltip)
```

<a id="sym-229938"></a>

## ControlRigPhysicsEditor::FCVarOverrideNumericBinding::BuildValueCell

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/ControlRigPhysicsCVarBindings.h, строка 151 · function

```
TSharedRef<SWidget> ControlRigPhysicsEditor::FCVarOverrideNumericBinding::BuildValueCell()
```

AST · строки 151–162

```
153 Возвращает SNew(SNumericEntryBox<NumericType>) .Value(this, &FCVarOverrideNumericBinding<NumericType>::GetDisplayValue) .OnValueCommitted(this, &FCVarOverrideNumericBinding<NumericType>::OnValueCommitted) .IsEnabled(this, &FCVarOverrideNumericBinding<NumericType>::IsValueEntryEnabled) .MinDesiredValueWidth(80.0f) .AllowSpin(true) .MinValue(MinAllowedValue) .MinSliderValue(MinAllowedValue) .ToolTipText(Tooltip)
```

<a id="sym-229939"></a>

## ControlRigPhysicsEditor::FCVarOverrideNumericBinding::ReadCVar

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/ControlRigPhysicsCVarBindings.h, строка 166 · function

```
NumericType ControlRigPhysicsEditor::FCVarOverrideNumericBinding::ReadCVar() const
```

AST · строки 166–176

```
168 Если (std::is_same_v<NumericType, float>)
170   Возвращает CachedCVar->GetFloat()
172 Иначе
174   Возвращает static_cast<NumericType>(CachedCVar->GetInt())
```

<a id="sym-229940"></a>

## ControlRigPhysicsEditor::FCVarOverrideNumericBinding::WriteCVar

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/ControlRigPhysicsCVarBindings.h, строка 179 · function

```
void ControlRigPhysicsEditor::FCVarOverrideNumericBinding::WriteCVar(NumericType Value)
```

AST · строки 179–183

```
181 Объявляет — const FString ValueString = LexToString(Value);
182 Вызывает CachedCVar->Set(*ValueString, ECVF_SetByConsole)
```

<a id="sym-229941"></a>

## ControlRigPhysicsEditor::FCVarOverrideNumericBinding::IsOverrideActive

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/ControlRigPhysicsCVarBindings.h, строка 186 · function

```
bool ControlRigPhysicsEditor::FCVarOverrideNumericBinding::IsOverrideActive() const
```

AST · строки 186–189

```
188 Возвращает CachedCVar != nullptr && ReadCVar() >= NumericType(0)
```

<a id="sym-229942"></a>

## ControlRigPhysicsEditor::FCVarOverrideNumericBinding::HandleCVarChanged

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/ControlRigPhysicsCVarBindings.h, строка 192 · function

```
void ControlRigPhysicsEditor::FCVarOverrideNumericBinding::HandleCVarChanged(IConsoleVariable *)
```

AST · строки 192–206

```
194 Если (CachedCVar)
196   Объявляет — const NumericType CurrentValue = ReadCVar();
197   Если (CurrentValue >= NumericType(0))
199     Записывает в PendingValue значение CurrentValue
202 Если (TSharedPtr<SWidget> Owner = OwnerWidget.Pin())
204   Вызывает Owner->Invalidate(EInvalidateWidgetReason::Paint)
```

<a id="sym-229943"></a>

## ControlRigPhysicsEditor::FCVarOverrideNumericBinding::GetApplyCheckState

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/ControlRigPhysicsCVarBindings.h, строка 209 · function

```
ECheckBoxState ControlRigPhysicsEditor::FCVarOverrideNumericBinding::GetApplyCheckState() const
```

AST · строки 209–212

```
211 Возвращает IsOverrideActive() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-229944"></a>

## ControlRigPhysicsEditor::FCVarOverrideNumericBinding::OnApplyCheckStateChanged

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/ControlRigPhysicsCVarBindings.h, строка 215 · function

```
void ControlRigPhysicsEditor::FCVarOverrideNumericBinding::OnApplyCheckStateChanged(ECheckBoxState NewState)
```

AST · строки 215–229

```
217 Если (!CachedCVar)
219   Завершает вызов без значения
221 Если (NewState == ECheckBoxState::Checked)
223   Вызывает WriteCVar(PendingValue)
225 Иначе
227   Вызывает CachedCVar->Set(TEXT("-1"), ECVF_SetByConsole)
```

<a id="sym-229945"></a>

## ControlRigPhysicsEditor::FCVarOverrideNumericBinding::GetDisplayValue

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/ControlRigPhysicsCVarBindings.h, строка 232 · function

```
TOptional<NumericType> ControlRigPhysicsEditor::FCVarOverrideNumericBinding::GetDisplayValue() const
```

AST · строки 232–239

```
234 Если (IsOverrideActive())
236   Возвращает ReadCVar()
238 Возвращает PendingValue
```

<a id="sym-229946"></a>

## ControlRigPhysicsEditor::FCVarOverrideNumericBinding::OnValueCommitted

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/ControlRigPhysicsCVarBindings.h, строка 242 · function

```
void ControlRigPhysicsEditor::FCVarOverrideNumericBinding::OnValueCommitted(NumericType NewValue,ETextCommit::Type)
```

AST · строки 242–253

```
244 Если (NewValue < MinAllowedValue)
246   Записывает в NewValue значение MinAllowedValue
248 Записывает в PendingValue значение NewValue
249 Если (IsOverrideActive())
251   Вызывает WriteCVar(PendingValue)
```

<a id="sym-229947"></a>

## ControlRigPhysicsEditor::FCVarOverrideNumericBinding::IsValueEntryEnabled

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/ControlRigPhysicsCVarBindings.h, строка 256 · function

```
bool ControlRigPhysicsEditor::FCVarOverrideNumericBinding::IsValueEntryEnabled() const
```

Возвращает результат IsOverrideActive без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–259

```
258 Возвращает IsOverrideActive()
```

<a id="sym-229948"></a>

## ControlRigPhysicsEditorModulePrivate::ScheduleSiblingDockingIfNeeded

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/ControlRigPhysicsEditorModule.cpp, строка 51 · function

```
void ControlRigPhysicsEditorModulePrivate::ScheduleSiblingDockingIfNeeded(const TSharedRef<SDockTab> & NewlySpawnedTab,const FText & TabLabel)
```

AST с фрагментами · строки 51–114

```
53 Объявляет — TWeakPtr<SDockTab> WeakNewTab = NewlySpawnedTab;
58 Объявляет — TSharedRef<FTSTicker::FDelegateHandle> HandleHolder = MakeShared<FTSTicker::FDelegateHandle>();
60 Записывает в *HandleHolder значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda( [WeakNewTab, TabLabel, HandleHolder](float /*DeltaTime*/) -> bool { ON_SCOPE_EXIT { PendingTickerHandles.RemoveSingleSwap(*HandleHolder); }; if (bIsShuttingDown) { return false; } TSharedPtr<SDockTab> NewTab = WeakNewTab.Pin(); if (!NewTab.IsValid()) { return false; } const TSharedPtr<SDockTab> Sibling = FGlobalTabmanager::Get()->FindExistingLiveTab(FTabId(SiblingDebugTabID)); if (!Sibling.IsValid()) { return false; } const TSharedPtr<SDockingTabStack> SiblingStack = Sibling->GetParentDockTabStack(); const TSharedPtr<SDockingTabStack> CurrentStack = NewTab->GetParentDockTabStack(); if (!SiblingStack.IsValid() || !CurrentStack.IsValid() || SiblingStack == CurrentStack) { return false; } const TSharedRef<SDockTab> ReplacementTab = SNew(SDockTab) .TabRole(ETabRole::NomadTab) .Label(TabLabel) [ SNew(SControlRigPhysicsDebugWidget) ]; // Close original first so the tab manager doesn't briefly track two tabs with the same TabType. NewTab->RequestCloseTab(); FGlobalTabmanager::Get()->InsertNewDocumentTab( SiblingDebugTabID, DebugTabID, FTabManager::FLiveTabSearch(), ReplacementTab); CurrentDebugTab = ReplacementTab; return false; }), 0.0f)
113 Вызывает PendingTickerHandles.Add(*HandleHolder)
```

<a id="sym-229949"></a>

## ControlRigPhysicsEditorModulePrivate::ScheduleSiblingDockingIfNeeded::__anon58c111920102

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/ControlRigPhysicsEditorModule.cpp, строка 62 · function

```
bool ControlRigPhysicsEditorModulePrivate::ScheduleSiblingDockingIfNeeded::__anon58c111920102(float )
```

Лямбда AST с фрагментами · строки 62–112

```
61 Захват лямбды — [WeakNewTab, TabLabel, HandleHolder]
63 Операция — ON_SCOPE_EXIT { PendingTickerHandles.RemoveSingleSwap(*HandleHolder); }
68 Если (bIsShuttingDown)
70   Возвращает false
73 Объявляет — TSharedPtr<SDockTab> NewTab = WeakNewTab.Pin();
74 Если (!NewTab.IsValid())
76   Возвращает false
79 Объявляет — const TSharedPtr<SDockTab> Sibling = FGlobalTabmanager::Get()->FindExistingLiveTab(FTabId(SiblingDebugTabID));
81 Если (!Sibling.IsValid())
83   Возвращает false
86 Объявляет — const TSharedPtr<SDockingTabStack> SiblingStack = Sibling->GetParentDockTabStack();
87 Объявляет — const TSharedPtr<SDockingTabStack> CurrentStack = NewTab->GetParentDockTabStack();
88 Если (!SiblingStack.IsValid() || !CurrentStack.IsValid() || SiblingStack == CurrentStack)
90   Возвращает false
93 Объявляет — const TSharedRef<SDockTab> ReplacementTab = SNew(SDockTab) .TabRole(ETabRole::NomadTab) .Label(TabLabel) [ SNew(SControlRigPhysicsDebugWidget) ];
101 Вызывает NewTab->RequestCloseTab()
103 Вызывает FGlobalTabmanager::Get()->InsertNewDocumentTab( SiblingDebugTabID, DebugTabID, FTabManager::FLiveTabSearch(), ReplacementTab)
109 Записывает в CurrentDebugTab значение ReplacementTab
111 Возвращает false
```

<a id="sym-229950"></a>

## FControlRigPhysicsEditorModule::StartupModule

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/ControlRigPhysicsEditorModule.cpp, строка 118 · function

```
void FControlRigPhysicsEditorModule::StartupModule()
```

AST · строки 118–146

```
120 Объявляет — using namespace ControlRigPhysicsEditorModulePrivate;
123 Записывает в bIsShuttingDown значение false
125 Объявляет — const FSlateIcon TabIcon(FAppStyle::GetAppStyleSetName(), "Icons.Settings");
127 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner( DebugTabID, FOnSpawnTab::CreateRaw(this, &FControlRigPhysicsEditorModule::OnSpawnDebugTab)) .SetDisplayName(LOCTEXT("DebugTabTitle", "ControlRig Physics Debug")) .SetTooltipText(LOCTEXT("DebugTabTooltip", "Opens the ControlRig Physics debug panel: toggle visualization, override solver time-step settings, etc.")) .SetGroup(WorkspaceMenu::GetMenuStructure().GetDeveloperToolsDebugCategory()) .SetIcon(TabIcon) // The default reuse method (Spawner->SpawnedTabPtr.Pin()) goes stale after we close-and-reopen during // relocation, and FindExistingLiveTab uses strict FTabId equality so it can't find the relocated tab // either (InstanceId mismatch). Track the current tab ourselves; updated on spawn and after relocation. .SetReuseTabMethod(FOnFindTabToReuse::CreateLambda([](const FTabId& /*InTabId*/) { return ControlRigPhysicsEditorModulePrivate::CurrentDebugTab.Pin(); }))
144 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateRaw( this, &FControlRigPhysicsEditorModule::RegisterMenus))
```

<a id="sym-229951"></a>

## FControlRigPhysicsEditorModule::StartupModule::__anon58c111920202

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/ControlRigPhysicsEditorModule.cpp, строка 139 · function

```
FControlRigPhysicsEditorModule::StartupModule::__anon58c111920202(const FTabId& )
```

Лямбда AST · строки 139–141

```
138 Захват лямбды — []
140 Возвращает ControlRigPhysicsEditorModulePrivate::CurrentDebugTab.Pin()
```

<a id="sym-229952"></a>

## FControlRigPhysicsEditorModule::ShutdownModule

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/ControlRigPhysicsEditorModule.cpp, строка 149 · function

```
void FControlRigPhysicsEditorModule::ShutdownModule()
```

AST · строки 149–166

```
151 Объявляет — using namespace ControlRigPhysicsEditorModulePrivate;
153 Записывает в bIsShuttingDown значение true
156 Перебор — for (const FTSTicker::FDelegateHandle& Handle : PendingTickerHandles)
158   Вызывает FTSTicker::GetCoreTicker().RemoveTicker(Handle)
160 Вызывает PendingTickerHandles.Reset()
162 Вызывает UToolMenus::UnRegisterStartupCallback(this)
163 Вызывает UToolMenus::UnregisterOwner(this)
165 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(DebugTabID)
```

<a id="sym-229953"></a>

## FControlRigPhysicsEditorModule::RegisterMenus

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/ControlRigPhysicsEditorModule.cpp, строка 169 · function

```
void FControlRigPhysicsEditorModule::RegisterMenus()
```

AST · строки 169–192

```
171 Объявляет — using namespace ControlRigPhysicsEditorModulePrivate;
173 Объявляет — FToolMenuOwnerScoped OwnerScoped(this);
175 Объявляет — UToolMenu* ControlRigToolBar = UToolMenus::Get()->ExtendMenu("AssetEditor.ControlRigEditor.ToolBar");
176 Если (!ControlRigToolBar)
178   Завершает вызов без значения
181 Объявляет — FToolMenuSection& Section = ControlRigToolBar->FindOrAddSection("ControlRigPhysicsDebug");
183 Вызывает Section.AddEntry(FToolMenuEntry::InitToolBarButton( "OpenControlRigPhysicsDebug", FUIAction(FExecuteAction::CreateLambda([TabID = DebugTabID]() { FGlobalTabmanager::Get()->TryInvokeTab(FTabId(TabID)); })), LOCTEXT("ToolBarButtonLabel", "Physics Debug"), LOCTEXT("ToolBarButtonTooltip", "Open the ControlRig Physics debug panel."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Settings")))
```

<a id="sym-229954"></a>

## FControlRigPhysicsEditorModule::RegisterMenus::__anon58c111920302

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/ControlRigPhysicsEditorModule.cpp, строка 186 · function

```
FControlRigPhysicsEditorModule::RegisterMenus::__anon58c111920302()
```

Лямбда AST · строки 186–188

```
185 Захват лямбды — [TabID = DebugTabID]
187 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FTabId(TabID))
```

<a id="sym-229955"></a>

## FControlRigPhysicsEditorModule::OnSpawnDebugTab

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/ControlRigPhysicsEditorModule.cpp, строка 195 · function

```
TSharedRef<SDockTab> FControlRigPhysicsEditorModule::OnSpawnDebugTab(const FSpawnTabArgs &)
```

AST · строки 195–210

```
197 Объявляет — const FText TabLabel = LOCTEXT("DebugTabTitle", "ControlRig Physics Debug");
199 Объявляет — const TSharedRef<SDockTab> NewTab = SNew(SDockTab) .TabRole(ETabRole::NomadTab) .Label(TabLabel) [ SNew(SControlRigPhysicsDebugWidget) ];
206 Записывает в ControlRigPhysicsEditorModulePrivate::CurrentDebugTab значение NewTab
207 Вызывает ControlRigPhysicsEditorModulePrivate::ScheduleSiblingDockingIfNeeded(NewTab, TabLabel)
209 Возвращает NewTab
```

<a id="sym-229956"></a>

## FControlRigPhysicsEditorModule::StartupModule

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/ControlRigPhysicsEditorModule.h, строка 15 · prototype

```
void FControlRigPhysicsEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0230.md#sym-229950)

<a id="sym-229957"></a>

## FControlRigPhysicsEditorModule::ShutdownModule

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/ControlRigPhysicsEditorModule.h, строка 16 · prototype

```
void FControlRigPhysicsEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0230.md#sym-229952)

<a id="sym-229958"></a>

## FControlRigPhysicsEditorModule::OnSpawnDebugTab

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/ControlRigPhysicsEditorModule.h, строка 19 · prototype

```
TSharedRef<SDockTab> FControlRigPhysicsEditorModule::OnSpawnDebugTab(const FSpawnTabArgs & SpawnTabArgs)
```

[Разбор связанной реализации](symbols-0230.md#sym-229955)

<a id="sym-229959"></a>

## FControlRigPhysicsEditorModule::RegisterMenus

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/ControlRigPhysicsEditorModule.h, строка 20 · prototype

```
void FControlRigPhysicsEditorModule::RegisterMenus()
```

[Разбор связанной реализации](symbols-0230.md#sym-229953)

<a id="sym-229960"></a>

## ControlRigPhysicsDebugWidgetPrivate::MakeSectionHeader

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/SControlRigPhysicsDebugWidget.cpp, строка 48 · function

```
TSharedRef<SWidget> ControlRigPhysicsDebugWidgetPrivate::MakeSectionHeader(const FText & InText)
```

AST · строки 48–58

```
50 Возвращает SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("ToolPanel.GroupBorder")) .Padding(FMargin(6.0f, 4.0f)) [ SNew(STextBlock) .Text(InText) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 10)) ]
```

<a id="sym-229961"></a>

## ControlRigPhysicsDebugWidgetPrivate::MakeLabelCell

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/SControlRigPhysicsDebugWidget.cpp, строка 61 · function

```
TSharedRef<SWidget> ControlRigPhysicsDebugWidgetPrivate::MakeLabelCell(const FText & InText,const FText & InTooltip)
```

AST · строки 61–66

```
63 Возвращает SNew(STextBlock) .Text(InText) .ToolTipText(InTooltip)
```

<a id="sym-229962"></a>

## SControlRigPhysicsDebugWidget::Construct

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/SControlRigPhysicsDebugWidget.cpp, строка 70 · function

```
void SControlRigPhysicsDebugWidget::Construct(const FArguments &)
```

AST · строки 70–362

```
72 Объявляет — using namespace ControlRigPhysicsDebugWidgetPrivate;
76 Объявляет — const FText EnableStepSolverTooltip = LOCTEXT("EnableStepSolverTooltip", "When disabled, every Step Physics Solver call is skipped. Useful for pausing the simulation while debugging (though visualization will be disabled too).");
78 Объявляет — const FText FixedTimeStepTooltip = LOCTEXT("FixedTimeStepOverrideTooltip", "When applied, overrides the solver's fixed time step (seconds). 0 forces a variable timestep; a positive value forces a fixed timestep.");
80 Объявляет — const FText MaxTimeStepsTooltip = LOCTEXT("MaxTimeStepsOverrideTooltip", "When applied, overrides the maximum number of substeps the solver may run per frame.");
82 Объявляет — const FText MaxDeltaTimeTooltip = LOCTEXT("MaxDeltaTimeOverrideTooltip", "When applied, overrides the maximum delta time (seconds) the solver will integrate in a single frame. Set to zero to effectively pause the simulation.");
85 Объявляет — const FText AllowVisualizationTooltip = LOCTEXT("AllowVisualizationTooltip", "Master allow-switch for physics debug visualization. When off, all debug drawing is suppressed regardless of the rig's settings (useful for profiling). When on, drawing is gated by the rig's individual show flags.");
87 Объявляет — const FText ShowBodiesTooltip = LOCTEXT("ShowBodiesTooltip", "Overrides whether physics body collision shapes are drawn.");
89 Объявляет — const FText ShowCentreOfMassTooltip = LOCTEXT("ShowCentreOfMassTooltip", "Overrides whether per-body centre-of-mass markers are drawn.");
91 Объявляет — const FText ShowJointsTooltip = LOCTEXT("ShowJointsTooltip", "Overrides whether joint constraints between bodies are drawn.");
93 Объявляет — const FText ShowControlsTooltip = LOCTEXT("ShowControlsTooltip", "Overrides whether physics controls are drawn.");
95 Объявляет — const FText ShowActiveContactsTooltip = LOCTEXT("ShowActiveContactsTooltip", "Overrides whether active contact points are drawn (red).");
97 Объявляет — const FText ShowInactiveContactsTooltip = LOCTEXT("ShowInactiveContactsTooltip", "Overrides whether inactive contact points are drawn (silver).");
99 Объявляет — const FText ShowWorldObjectsTooltip = LOCTEXT("ShowWorldObjectsTooltip", "Overrides whether kinematic mirrors of world primitives queried for collision are drawn.");
101 Объявляет — const FText ShowWorldOverlapBoxTooltip = LOCTEXT("ShowWorldOverlapBoxTooltip", "Overrides whether the bounding box used to query world primitives is drawn.");
103 Объявляет — const FText ShowSimulationSpaceInfoTooltip = LOCTEXT("ShowSimulationSpaceInfoTooltip", "Shows on-screen text with simulation timing and the simulation-space transform/velocity.");
106 Объявляет — const FText EnableDrawInterfaceInGameTooltip = LOCTEXT("EnableDrawInterfaceInGameTooltip", "Enables/disables general Control Rig debug drawing during PIE and in-game. " "Required to be on for any of the Visualization toggles above to take effect at runtime.");
109 Объявляет — const FText AnimNodeControlRigDebugTooltip = LOCTEXT("AnimNodeControlRigDebugTooltip", "Enables/disables debug drawing for AnimNode_ControlRigBase. Required for the Visualization toggles above to take effect " "when the rig is driven by an AnimGraph node. Only registered in builds with ENABLE_ANIM_DEBUG.");
115 Записывает в EnableStepSolverBinding значение MakeShared<FCVarSimpleToggleBinding>( TEXT("ControlRig.Physics.EnableStepSolver"), EnableStepSolverTooltip)
117 Записывает в FixedTimeStepBinding значение MakeShared<FCVarOverrideNumericBinding<float>>( TEXT("ControlRig.Physics.FixedTimeStepOverride"), FixedTimeStepTooltip, 1.0f / 60.0f, 0.0f)
119 Записывает в MaxTimeStepsBinding значение MakeShared<FCVarOverrideNumericBinding<int32>>( TEXT("ControlRig.Physics.MaxTimeStepsOverride"), MaxTimeStepsTooltip, 4, 0)
121 Записывает в MaxDeltaTimeBinding значение MakeShared<FCVarOverrideNumericBinding<float>>( TEXT("ControlRig.Physics.MaxDeltaTimeOverride"), MaxDeltaTimeTooltip, 1.0f / 30.0f, 0.0f)
124 Записывает в AllowVisualizationBinding значение MakeShared<FCVarSimpleToggleBinding>( TEXT("ControlRig.Physics.AllowVisualization"), AllowVisualizationTooltip)
126 Записывает в ShowBodiesBinding значение MakeShared<FCVarOverrideToggleBinding>( TEXT("ControlRig.Physics.ShowBodiesOverride"), ShowBodiesTooltip)
128 Записывает в ShowCentreOfMassBinding значение MakeShared<FCVarOverrideToggleBinding>( TEXT("ControlRig.Physics.ShowCentreOfMassOverride"), ShowCentreOfMassTooltip)
130 Записывает в ShowJointsBinding значение MakeShared<FCVarOverrideToggleBinding>( TEXT("ControlRig.Physics.ShowJointsOverride"), ShowJointsTooltip)
132 Записывает в ShowControlsBinding значение MakeShared<FCVarOverrideToggleBinding>( TEXT("ControlRig.Physics.ShowControlsOverride"), ShowControlsTooltip)
134 Записывает в ShowActiveContactsBinding значение MakeShared<FCVarOverrideToggleBinding>( TEXT("ControlRig.Physics.ShowActiveContactsOverride"), ShowActiveContactsTooltip)
136 Записывает в ShowInactiveContactsBinding значение MakeShared<FCVarOverrideToggleBinding>( TEXT("ControlRig.Physics.ShowInactiveContactsOverride"), ShowInactiveContactsTooltip)
138 Записывает в ShowWorldObjectsBinding значение MakeShared<FCVarOverrideToggleBinding>( TEXT("ControlRig.Physics.ShowWorldObjectsOverride"), ShowWorldObjectsTooltip)
140 Записывает в ShowWorldOverlapBoxBinding значение MakeShared<FCVarOverrideToggleBinding>( TEXT("ControlRig.Physics.ShowWorldOverlapBoxOverride"), ShowWorldOverlapBoxTooltip)
142 Записывает в ShowSimulationSpaceInfoBinding значение MakeShared<FCVarSimpleToggleBinding>( TEXT("ControlRig.Physics.ShowSimulationSpaceInfo"), ShowSimulationSpaceInfoTooltip)
145 Записывает в EnableDrawInterfaceInGameBinding значение MakeShared<FCVarSimpleToggleBinding>( TEXT("ControlRig.EnableDrawInterfaceInGame"), EnableDrawInterfaceInGameTooltip)
147 Записывает в AnimNodeControlRigDebugBinding значение MakeShared<FCVarSimpleToggleBinding>( TEXT("a.AnimNode.ControlRig.Debug"), AnimNodeControlRigDebugTooltip)
152 Объявляет — TSharedRef<SGridPanel> Grid = SNew(SGridPanel).FillColumn(ColName, 1.0f);
154 Объявляет — const FMargin CellPadding(4.0f, 3.0f);
155 Объявляет — int32 Row = 0;
157 Объявляет — auto AddSectionHeader = [&Grid, &Row](const FText& InText) { Grid->AddSlot(ColOverride, Row) .ColumnSpan(NumColumns) .Padding(FMargin(0.0f, 6.0f, 0.0f, 2.0f)) [ MakeSectionHeader(InText) ]; ++Row; };
168 Объявляет — auto AddBindingRow = [&Grid, &Row, CellPadding]( const TSharedRef<SWidget>& OverrideCell, const FText& Label, const FText& Tooltip, const TSharedRef<SWidget>& ValueCell) { Grid->AddSlot(ColOverride, Row) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(CellPadding) [ OverrideCell ]; Grid->AddSlot(ColName, Row) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(CellPadding) [ MakeLabelCell(Label, Tooltip) ]; Grid->AddSlot(ColValue, Row) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(CellPadding) [ ValueCell ]; ++Row; };
200 Вызывает AddSectionHeader(LOCTEXT("SimulationSection", "Simulation"))
202 Вызывает AddBindingRow( EnableStepSolverBinding->BuildOverrideCell(), LOCTEXT("EnableStepSolverLabel", "Enable Step Solver"), EnableStepSolverTooltip, EnableStepSolverBinding->BuildValueCell())
207 Вызывает AddBindingRow( FixedTimeStepBinding->BuildOverrideCell(), LOCTEXT("FixedTimeStepOverrideLabel", "Fixed Time Step"), FixedTimeStepTooltip, FixedTimeStepBinding->BuildValueCell())
212 Вызывает AddBindingRow( MaxTimeStepsBinding->BuildOverrideCell(), LOCTEXT("MaxTimeStepsOverrideLabel", "Max Time Steps"), MaxTimeStepsTooltip, MaxTimeStepsBinding->BuildValueCell())
217 Вызывает AddBindingRow( MaxDeltaTimeBinding->BuildOverrideCell(), LOCTEXT("MaxDeltaTimeOverrideLabel", "Max Delta Time"), MaxDeltaTimeTooltip, MaxDeltaTimeBinding->BuildValueCell())
224 Вызывает AddSectionHeader(LOCTEXT("VisualizationSection", "Visualization"))
226 Вызывает AddBindingRow( AllowVisualizationBinding->BuildOverrideCell(), LOCTEXT("AllowVisualizationLabel", "Allow Visualization"), AllowVisualizationTooltip, AllowVisualizationBinding->BuildValueCell())
231 Вызывает AddBindingRow( ShowBodiesBinding->BuildOverrideCell(), LOCTEXT("ShowBodiesLabel", "Show Bodies"), ShowBodiesTooltip, ShowBodiesBinding->BuildValueCell())
236 Вызывает AddBindingRow( ShowCentreOfMassBinding->BuildOverrideCell(), LOCTEXT("ShowCentreOfMassLabel", "Show Centre of Mass"), ShowCentreOfMassTooltip, ShowCentreOfMassBinding->BuildValueCell())
241 Вызывает AddBindingRow( ShowJointsBinding->BuildOverrideCell(), LOCTEXT("ShowJointsLabel", "Show Joints"), ShowJointsTooltip, ShowJointsBinding->BuildValueCell())
246 Вызывает AddBindingRow( ShowControlsBinding->BuildOverrideCell(), LOCTEXT("ShowControlsLabel", "Show Controls"), ShowControlsTooltip, ShowControlsBinding->BuildValueCell())
251 Вызывает AddBindingRow( ShowActiveContactsBinding->BuildOverrideCell(), LOCTEXT("ShowActiveContactsLabel", "Show Active Contacts"), ShowActiveContactsTooltip, ShowActiveContactsBinding->BuildValueCell())
256 Вызывает AddBindingRow( ShowInactiveContactsBinding->BuildOverrideCell(), LOCTEXT("ShowInactiveContactsLabel", "Show Inactive Contacts"), ShowInactiveContactsTooltip, ShowInactiveContactsBinding->BuildValueCell())
261 Вызывает AddBindingRow( ShowWorldObjectsBinding->BuildOverrideCell(), LOCTEXT("ShowWorldObjectsLabel", "Show World Objects"), ShowWorldObjectsTooltip, ShowWorldObjectsBinding->BuildValueCell())
266 Вызывает AddBindingRow( ShowWorldOverlapBoxBinding->BuildOverrideCell(), LOCTEXT("ShowWorldOverlapBoxLabel", "Show World Overlap Box"), ShowWorldOverlapBoxTooltip, ShowWorldOverlapBoxBinding->BuildValueCell())
275 Вызывает AddSectionHeader(LOCTEXT("InGameSection", "In-Game"))
277 Вызывает AddBindingRow( EnableDrawInterfaceInGameBinding->BuildOverrideCell(), LOCTEXT("EnableDrawInterfaceInGameLabel", "ControlRig.EnableDrawInterfaceInGame"), EnableDrawInterfaceInGameTooltip, EnableDrawInterfaceInGameBinding->BuildValueCell())
282 Вызывает AddBindingRow( AnimNodeControlRigDebugBinding->BuildOverrideCell(), LOCTEXT("AnimNodeControlRigDebugLabel", "a.AnimNode.ControlRig.Debug"), AnimNodeControlRigDebugTooltip, AnimNodeControlRigDebugBinding->BuildValueCell())
291 Вызывает AddSectionHeader(LOCTEXT("DebugInfoSection", "Debug Info"))
293 Вызывает AddBindingRow( ShowSimulationSpaceInfoBinding->BuildOverrideCell(), LOCTEXT("ShowSimulationSpaceInfoLabel", "Show Simulation Space Info"), ShowSimulationSpaceInfoTooltip, ShowSimulationSpaceInfoBinding->BuildValueCell())
300 Операция — ChildSlot .Padding(4.0f) [ SNew(SBox) .MinDesiredWidth(460.0f) [ SNew(SVerticalBox) // Scrollable area: the grid. Takes all remaining vertical space and scrolls when squished. + SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SScrollBox) + SScrollBox::Slot() [ Grid ] ] // Separator and Clear Overrides button stay pinned at the bottom, outside the scroll area. + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 8.0f) [ SNew(SSeparator) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(4.0f) [ SNew(SButton) .Text(LOCTEXT("ClearOverridesButton", "Clear Overrides")) .ToolTipText(LOCTEXT("ClearOverridesTooltip", "Clears the override checkboxes, and resets only the values that don't have an override checkbox to their defaults. " "Values guarded by an override checkbox are preserved, so re-enabling the checkbox restores what you had.")) .OnClicked(this, &SControlRigPhysicsDebugWidget::OnClearOverridesClicked) ] ] ]
344 Объявляет — const TWeakPtr<SWidget> WeakSelf = SharedThis(this);
346 Вызывает EnableStepSolverBinding->Initialize(WeakSelf)
347 Вызывает FixedTimeStepBinding->Initialize(WeakSelf)
348 Вызывает MaxTimeStepsBinding->Initialize(WeakSelf)
349 Вызывает MaxDeltaTimeBinding->Initialize(WeakSelf)
350 Вызывает AllowVisualizationBinding->Initialize(WeakSelf)
351 Вызывает ShowBodiesBinding->Initialize(WeakSelf)
352 Вызывает ShowCentreOfMassBinding->Initialize(WeakSelf)
353 Вызывает ShowJointsBinding->Initialize(WeakSelf)
354 Вызывает ShowControlsBinding->Initialize(WeakSelf)
355 Вызывает ShowActiveContactsBinding->Initialize(WeakSelf)
356 Вызывает ShowInactiveContactsBinding->Initialize(WeakSelf)
357 Вызывает ShowWorldObjectsBinding->Initialize(WeakSelf)
358 Вызывает ShowWorldOverlapBoxBinding->Initialize(WeakSelf)
359 Вызывает ShowSimulationSpaceInfoBinding->Initialize(WeakSelf)
360 Вызывает EnableDrawInterfaceInGameBinding->Initialize(WeakSelf)
361 Вызывает AnimNodeControlRigDebugBinding->Initialize(WeakSelf)
```

<a id="sym-229963"></a>

## SControlRigPhysicsDebugWidget::Construct::__anon601aba230102

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/SControlRigPhysicsDebugWidget.cpp, строка 158 · function

```
SControlRigPhysicsDebugWidget::Construct::__anon601aba230102(const FText& InText)
```

Лямбда AST · строки 158–166

```
157 Захват лямбды — [&Grid, &Row]
159 Операция — Grid->AddSlot(ColOverride, Row) .ColumnSpan(NumColumns) .Padding(FMargin(0.0f, 6.0f, 0.0f, 2.0f)) [ MakeSectionHeader(InText) ]
165 Операция — ++Row
```

<a id="sym-229964"></a>

## SControlRigPhysicsDebugWidget::Construct::__anon601aba230202

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/SControlRigPhysicsDebugWidget.cpp, строка 173 · function

```
SControlRigPhysicsDebugWidget::Construct::__anon601aba230202( const TSharedRef<SWidget>& OverrideCell, const FText& Label, const FText& Tooltip, const TSharedRef<SWidget>& ValueCell)
```

Лямбда AST · строки 173–196

```
168 Захват лямбды — [&Grid, &Row, CellPadding]
174 Операция — Grid->AddSlot(ColOverride, Row) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(CellPadding) [ OverrideCell ]
181 Операция — Grid->AddSlot(ColName, Row) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(CellPadding) [ MakeLabelCell(Label, Tooltip) ]
188 Операция — Grid->AddSlot(ColValue, Row) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(CellPadding) [ ValueCell ]
195 Операция — ++Row
```

<a id="sym-229965"></a>

## SControlRigPhysicsDebugWidget::OnClearOverridesClicked

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/SControlRigPhysicsDebugWidget.cpp, строка 365 · function

```
FReply SControlRigPhysicsDebugWidget::OnClearOverridesClicked()
```

AST · строки 365–405

```
367 Объявляет — using namespace ControlRigPhysicsDebugWidgetPrivate;
369 Объявляет — IConsoleManager& ConsoleManager = IConsoleManager::Get();
371 Перебор — for (const TCHAR* CVarName : AllOverrideCVarNames)
373   Если (IConsoleVariable* CVar = ConsoleManager.FindConsoleVariable(CVarName))
375     Вызывает CVar->Set(TEXT("-1"), ECVF_SetByConsole)
379 Если (IConsoleVariable* EnableStepSolver = ConsoleManager.FindConsoleVariable(TEXT("ControlRig.Physics.EnableStepSolver")))
381   Вызывает EnableStepSolver->Set(TEXT("1"), ECVF_SetByConsole)
384 Если (IConsoleVariable* AllowVisualization = ConsoleManager.FindConsoleVariable(TEXT("ControlRig.Physics.AllowVisualization")))
386   Вызывает AllowVisualization->Set(TEXT("1"), ECVF_SetByConsole)
389 Если (IConsoleVariable* ShowSimSpace = ConsoleManager.FindConsoleVariable(TEXT("ControlRig.Physics.ShowSimulationSpaceInfo")))
391   Вызывает ShowSimSpace->Set(TEXT("0"), ECVF_SetByConsole)
394 Если (IConsoleVariable* EnableDrawInGame = ConsoleManager.FindConsoleVariable(TEXT("ControlRig.EnableDrawInterfaceInGame")))
396   Вызывает EnableDrawInGame->Set(TEXT("0"), ECVF_SetByConsole)
399 Если (IConsoleVariable* AnimNodeDebug = ConsoleManager.FindConsoleVariable(TEXT("a.AnimNode.ControlRig.Debug")))
401   Вызывает AnimNodeDebug->Set(TEXT("0"), ECVF_SetByConsole)
404 Возвращает FReply::Handled()
```

<a id="sym-229966"></a>

## SControlRigPhysicsDebugWidget::SLATE_BEGIN_ARGS

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/SControlRigPhysicsDebugWidget.h, строка 18 · function

```
SControlRigPhysicsDebugWidget::SLATE_BEGIN_ARGS(SControlRigPhysicsDebugWidget)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-229967"></a>

## SControlRigPhysicsDebugWidget::SLATE_END_ARGS

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/SControlRigPhysicsDebugWidget.h, строка 19 · prototype

```
SControlRigPhysicsDebugWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-229968"></a>

## SControlRigPhysicsDebugWidget::OnClearOverridesClicked

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/Private/SControlRigPhysicsDebugWidget.h, строка 24 · prototype

```
FReply SControlRigPhysicsDebugWidget::OnClearOverridesClicked()
```

[Разбор связанной реализации](symbols-0230.md#sym-229965)

<a id="sym-229969"></a>

## ABaseDaySequenceActor::ABaseDaySequenceActor

Plugins/Experimental/DaySequence/Source/DaySequence/Private/Actors/BaseDaySequenceActor.cpp, строка 21 · function

```
ABaseDaySequenceActor::ABaseDaySequenceActor(const FObjectInitializer & Init)
```

AST · строки 21–61

```
22 Инициализирует — : Super(Init)
24 Записывает в SunRootComponent значение CreateDefaultSubobject<USceneComponent>(TEXT("SunRoot"))
25 Вызывает SunRootComponent->SetupAttachment(RootComponent)
27 Записывает в SunComponent значение CreateDefaultSubobject<UDirectionalLightComponent>(TEXT("Sun"))
28 Вызывает SunComponent->SetupAttachment(SunRootComponent)
30 Записывает в ExponentialHeightFogComponent значение CreateOptionalDefaultSubobject<UExponentialHeightFogComponent>(TEXT("ExponentialHeightFog"))
31 Если (ExponentialHeightFogComponent)
33   Вызывает ExponentialHeightFogComponent->SetupAttachment(RootComponent)
34   Записывает в ExponentialHeightFogComponent->bEnableVolumetricFog значение true
37 Записывает в SkyAtmosphereComponent значение CreateDefaultSubobject<USkyAtmosphereComponent>(TEXT("SkyAtmosphere"))
38 Вызывает SkyAtmosphereComponent->SetupAttachment(RootComponent)
40 Записывает в SkyLightComponent значение CreateDefaultSubobject<USkyLightComponent>(TEXT("SkyLight"))
41 Вызывает SkyLightComponent->SetupAttachment(RootComponent)
42 Записывает в SkyLightComponent->bRealTimeCapture значение true
43 Записывает в SkyLightComponent->bLowerHemisphereIsBlack значение false
45 Записывает в VolumetricCloudComponent значение CreateOptionalDefaultSubobject<UVolumetricCloudComponent>(TEXT("VolumetricCloud"))
46 Если (VolumetricCloudComponent)
48   Вызывает VolumetricCloudComponent->SetupAttachment(RootComponent)
51 Объявляет — static ConstructorHelpers::FObjectFinder<UStaticMesh> SkySphereDefaultMesh(TEXT("/Engine/EngineSky/SM_SkySphere.SM_SkySphere"));
52 Объявляет — static ConstructorHelpers::FObjectFinder<UMaterialInterface> SkySphereDefaultMaterial(TEXT("/Engine/EngineSky/M_SimpleSkyDome.M_SimpleSkyDome"));
53 Записывает в SkySphereComponent значение CreateOptionalDefaultSubobject<UStaticMeshComponent>(TEXT("SkySphere"))
54 Если (SkySphereComponent)
56   Вызывает SkySphereComponent->SetupAttachment(RootComponent)
57   Вызывает SkySphereComponent->SetStaticMesh(SkySphereDefaultMesh.Object)
58   Вызывает SkySphereComponent->SetMaterial(0, SkySphereDefaultMaterial.Object.Get())
59   Вызывает SkySphereComponent->SetRelativeScale3D(FVector(400.f))
```

<a id="sym-229970"></a>

## ABaseDaySequenceActor::BeginPlay

Plugins/Experimental/DaySequence/Source/DaySequence/Private/Actors/BaseDaySequenceActor.cpp, строка 63 · function

```
void ABaseDaySequenceActor::BeginPlay()
```

AST · строки 63–74

```
65 Вызывает Super::BeginPlay()
67 Если (const UWorld* World = GetWorld())
69   Если (UDaySequenceSubsystem* DaySequenceSubsystem = World->GetSubsystem<UDaySequenceSubsystem>())
71     Вызывает DaySequenceSubsystem->SetDaySequenceActor(this)
```

<a id="sym-229971"></a>

## ABaseDaySequenceActor::OnConstruction

Plugins/Experimental/DaySequence/Source/DaySequence/Private/Actors/BaseDaySequenceActor.cpp, строка 76 · function

```
void ABaseDaySequenceActor::OnConstruction(const FTransform & Transform)
```

AST · строки 76–90

```
78 Вызывает Super::OnConstruction(Transform)
80 Если (const UWorld* World = GetWorld())
82   Если (UDaySequenceSubsystem* DaySequenceSubsystem = World->GetSubsystem<UDaySequenceSubsystem>())
84     Если (DaySequenceSubsystem->GetDaySequenceActor(/* bFindFallbackOnNull */ false) != this)
86       Вызывает DaySequenceSubsystem->SetDaySequenceActor(this)
```

<a id="sym-229972"></a>

## ADaySequenceModifierVolume::ADaySequenceModifierVolume

Plugins/Experimental/DaySequence/Source/DaySequence/Private/Actors/DaySequenceModifierVolume.cpp, строка 40 · function

```
ADaySequenceModifierVolume::ADaySequenceModifierVolume(const FObjectInitializer & Init)
```

AST · строки 40–66

```
41 Инициализирует — : Super(Init) , bEnableSplitscreenSupport(false)
44 Записывает в PrimaryActorTick.bCanEverTick значение false
46 Ветка препроцессора — #if WITH_EDITORONLY_DATA
49   Записывает в bIsSpatiallyLoaded значение false
52 Записывает в DaySequenceModifier значение CreateDefaultSubobject<UDaySequenceModifierComponent>(TEXT("DaySequenceModifier"))
53 Вызывает SetRootComponent(DaySequenceModifier)
55 Записывает в DefaultBox значение CreateDefaultSubobject<UBoxComponent>(TEXT("Box"))
56 Вызывает DefaultBox->SetupAttachment(DaySequenceModifier)
57 Вызывает DefaultBox->SetLineThickness(10.f)
58 Вызывает DefaultBox->SetBoxExtent(FVector(500.f))
59 Вызывает DefaultBox->SetGenerateOverlapEvents(false)
60 Вызывает DefaultBox->SetCollisionProfileName(TEXT("NoCollision"))
61 Записывает в DefaultBox->CanCharacterStepUpOn значение ECB_No
63 Объявляет — FComponentReference DefaultBoxReference;
64 Записывает в DefaultBoxReference.ComponentProperty значение TEXT("DefaultBox")
65 Вызывает DaySequenceModifier->AddVolumeShapeComponent(DefaultBoxReference)
```

<a id="sym-229973"></a>

## ADaySequenceModifierVolume::BeginPlay

Plugins/Experimental/DaySequence/Source/DaySequence/Private/Actors/DaySequenceModifierVolume.cpp, строка 68 · function

```
void ADaySequenceModifierVolume::BeginPlay()
```

AST · строки 68–73

```
70 Вызывает Super::BeginPlay()
72 Вызывает Initialize()
```

<a id="sym-229974"></a>

## ADaySequenceModifierVolume::EndPlay

Plugins/Experimental/DaySequence/Source/DaySequence/Private/Actors/DaySequenceModifierVolume.cpp, строка 75 · function

```
void ADaySequenceModifierVolume::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 75–80

```
77 Вызывает Deinitialize()
79 Вызывает Super::EndPlay(EndPlayReason)
```

<a id="sym-229975"></a>

## ADaySequenceModifierVolume::OnConstruction

Plugins/Experimental/DaySequence/Source/DaySequence/Private/Actors/DaySequenceModifierVolume.cpp, строка 82 · function

```
void ADaySequenceModifierVolume::OnConstruction(const FTransform & Transform)
```

AST · строки 82–87

```
84 Вызывает Super::OnConstruction(Transform)
86 Вызывает Initialize()
```

<a id="sym-229976"></a>

## ADaySequenceModifierVolume::Initialize

Plugins/Experimental/DaySequence/Source/DaySequence/Private/Actors/DaySequenceModifierVolume.cpp, строка 89 · function

```
void ADaySequenceModifierVolume::Initialize()
```

AST · строки 89–168

```
91 Если (IsTemplate())
93   Завершает вызов без значения
97 Если (GetNetMode() == NM_DedicatedServer)
99   Вызывает SetActorEnableCollision(false)
100   Завершает вызов без значения
103 Если (DaySequenceModifier)
105   Вызывает DaySequenceModifier->GetOnPostEnableModifier().AddUniqueDynamic(this, &ADaySequenceModifierVolume::OnPostEnableModifier)
108 Если (const UWorld* World = GetWorld())
110   Ветка препроцессора — #if WITH_EDITOR
111     Если (World->WorldType == EWorldType::Editor)
113       Записывает в DaySequenceActor значение nullptr
114       Если (IsValid(DaySequenceModifier))
116         Вызывает DaySequenceModifier->UnbindFromDaySequenceActor()
121   Вызывает DaySequenceActorSetup()
123   Если (World->IsGameWorld())
125     Объявляет — auto HandleNewPlayerController = [](ADaySequenceModifierVolume* DSMV, APlayerController* PlayerController) { if (DSMV && PlayerController->IsLocalController()) { DSMV->CreatePlayer(PlayerController); } };
134     Цикл — for (FConstPlayerControllerIterator Iterator = World->GetPlayerControllerIterator(); Iterator; ++Iterator)
136       Если (APlayerController* PlayerController = Iterator->Get())
138         Вызывает HandleNewPlayerController(this, PlayerController)
142     Записывает в ActorSpawnedHandle значение World->AddOnActorSpawnedHandler(FOnActorSpawned::FDelegate::CreateWeakLambda(this, [this, HandleNewPlayerController, World](AActor* SpawnedActor) { if (APlayerController* PlayerController = Cast<APlayerController>(SpawnedActor)) { World->GetTimerManager().SetTimerForNextTick([WeakThis = TWeakObjectPtr(this), HandleNewPlayerController, PlayerController]() { if (TStrongObjectPtr<ADaySequenceModifierVolume> PinnedThis = WeakThis.Pin()) { HandleNewPlayerController(PinnedThis.Get(), PlayerController); } }); } }))
157   Если (World->IsPlayingReplay())
159     Записывает в ReplayScrubbedHandle значение FNetworkReplayDelegates::OnReplayScrubComplete.AddWeakLambda(this, [this](const UWorld* InWorld) { if (InWorld == GetWorld()) { DaySequenceActorSetup(); } })
```

<a id="sym-229977"></a>

## ADaySequenceModifierVolume::Initialize::__anon6930ca330102

Plugins/Experimental/DaySequence/Source/DaySequence/Private/Actors/DaySequenceModifierVolume.cpp, строка 126 · function

```
ADaySequenceModifierVolume::Initialize::__anon6930ca330102(ADaySequenceModifierVolume* DSMV, APlayerController* PlayerController)
```

Лямбда AST · строки 126–131

```
125 Захват лямбды — []
127 Если (DSMV && PlayerController->IsLocalController())
129   Вызывает DSMV->CreatePlayer(PlayerController)
```

<a id="sym-229978"></a>

## ADaySequenceModifierVolume::Initialize::__anon6930ca330202

Plugins/Experimental/DaySequence/Source/DaySequence/Private/Actors/DaySequenceModifierVolume.cpp, строка 143 · function

```
ADaySequenceModifierVolume::Initialize::__anon6930ca330202(AActor* SpawnedActor)
```

Лямбда AST · строки 143–154

```
142 Захват лямбды — [this, HandleNewPlayerController, World]
144 Если (APlayerController* PlayerController = Cast<APlayerController>(SpawnedActor))
146   Вызывает World->GetTimerManager().SetTimerForNextTick([WeakThis = TWeakObjectPtr(this), HandleNewPlayerController, PlayerController]() { if (TStrongObjectPtr<ADaySequenceModifierVolume> PinnedThis = WeakThis.Pin()) { HandleNewPlayerController(PinnedThis.Get(), PlayerController); } })
```

<a id="sym-229979"></a>

## ADaySequenceModifierVolume::Initialize::__anon6930ca330202::__anon6930ca330302

Plugins/Experimental/DaySequence/Source/DaySequence/Private/Actors/DaySequenceModifierVolume.cpp, строка 147 · function

```
ADaySequenceModifierVolume::Initialize::__anon6930ca330202::__anon6930ca330302()
```

Лямбда AST · строки 147–152

```
146 Захват лямбды — [WeakThis = TWeakObjectPtr(this), HandleNewPlayerController, PlayerController]
148 Если (TStrongObjectPtr<ADaySequenceModifierVolume> PinnedThis = WeakThis.Pin())
150   Вызывает HandleNewPlayerController(PinnedThis.Get(), PlayerController)
```

<a id="sym-229980"></a>

## ADaySequenceModifierVolume::Initialize::__anon6930ca330402

Plugins/Experimental/DaySequence/Source/DaySequence/Private/Actors/DaySequenceModifierVolume.cpp, строка 160 · function

```
ADaySequenceModifierVolume::Initialize::__anon6930ca330402(const UWorld* InWorld)
```

Лямбда AST · строки 160–165

```
159 Захват лямбды — [this]
161 Если (InWorld == GetWorld())
163   Вызывает DaySequenceActorSetup()
```

<a id="sym-229981"></a>

## ADaySequenceModifierVolume::Deinitialize

Plugins/Experimental/DaySequence/Source/DaySequence/Private/Actors/DaySequenceModifierVolume.cpp, строка 170 · function

```
void ADaySequenceModifierVolume::Deinitialize()
```

AST · строки 170–191

```
172 Если (const UWorld* World = GetWorld())
174   Если (ActorSpawnedHandle.IsValid())
176     Вызывает World->RemoveOnActorSpawnedHandler(ActorSpawnedHandle)
177     Вызывает ActorSpawnedHandle.Reset()
180   Если (ReplayScrubbedHandle.IsValid())
182     Вызывает FNetworkReplayDelegates::OnReplayScrubComplete.Remove(ReplayScrubbedHandle)
183     Вызывает ReplayScrubbedHandle.Reset()
187 Если (DaySequenceModifier)
189   Вызывает DaySequenceModifier->GetOnPostEnableModifier().RemoveAll(this)
```

<a id="sym-229982"></a>

## ADaySequenceModifierVolume::DaySequenceActorSetup

Plugins/Experimental/DaySequence/Source/DaySequence/Private/Actors/DaySequenceModifierVolume.cpp, строка 193 · function

```
void ADaySequenceModifierVolume::DaySequenceActorSetup()
```

AST · строки 193–197

```
195 Вызывает SetupDaySequenceSubsystemCallbacks()
196 Вызывает BindToDaySequenceActor()
```

<a id="sym-229983"></a>

## ADaySequenceModifierVolume::BindToDaySequenceActor

Plugins/Experimental/DaySequence/Source/DaySequence/Private/Actors/DaySequenceModifierVolume.cpp, строка 199 · function

```
void ADaySequenceModifierVolume::BindToDaySequenceActor()
```

AST · строки 199–229

```
201 Объявляет — auto RebindAllModifiers = [this]() { DaySequenceModifier->BindToDaySequenceActor(DaySequenceActor); for (auto AdditionalPlayerIterator = AdditionalPlayers.CreateIterator(); AdditionalPlayerIterator; ++AdditionalPlayerIterator) { if(UDaySequenceModifierComponent* ModifierComponent = AdditionalPlayerIterator->Value) { ModifierComponent->BindToDaySequenceActor(DaySequenceActor); } } OnDaySequenceActorBound(DaySequenceActor); };
215 Если (const UWorld* World = GetWorld())
217   Если (const UDaySequenceSubsystem* DaySequenceSubsystem = World->GetSubsystem<UDaySequenceSubsystem>())
219     Если (ADaySequenceActor* NewActor = DaySequenceSubsystem->GetDaySequenceActor())
221       Если (NewActor != DaySequenceActor)
223         Записывает в DaySequenceActor значение NewActor
224         Вызывает RebindAllModifiers()
```

<a id="sym-229984"></a>

## ADaySequenceModifierVolume::BindToDaySequenceActor::__anon6930ca330502

Plugins/Experimental/DaySequence/Source/DaySequence/Private/Actors/DaySequenceModifierVolume.cpp, строка 202 · function

```
ADaySequenceModifierVolume::BindToDaySequenceActor::__anon6930ca330502()
```

Лямбда AST · строки 202–213

```
201 Захват лямбды — [this]
203 Вызывает DaySequenceModifier->BindToDaySequenceActor(DaySequenceActor)
204 Цикл — for (auto AdditionalPlayerIterator = AdditionalPlayers.CreateIterator(); AdditionalPlayerIterator; ++AdditionalPlayerIterator)
206   Если (UDaySequenceModifierComponent* ModifierComponent = AdditionalPlayerIterator->Value)
208     Вызывает ModifierComponent->BindToDaySequenceActor(DaySequenceActor)
212 Вызывает OnDaySequenceActorBound(DaySequenceActor)
```

<a id="sym-229985"></a>

## ADaySequenceModifierVolume::SetupDaySequenceSubsystemCallbacks

Plugins/Experimental/DaySequence/Source/DaySequence/Private/Actors/DaySequenceModifierVolume.cpp, строка 231 · function

```
void ADaySequenceModifierVolume::SetupDaySequenceSubsystemCallbacks()
```

AST · строки 231–247

```
233 Если (const UWorld* World = GetWorld())
235   Если (UDaySequenceSubsystem* DaySequenceSubsystem = World->GetSubsystem<UDaySequenceSubsystem>())
238     Если (!DaySequenceSubsystem->OnDaySequenceActorSetEvent.IsBoundToObject(this))
240       Вызывает DaySequenceSubsystem->OnDaySequenceActorSetEvent.AddWeakLambda(this, [this](ADaySequenceActor* InActor) { BindToDaySequenceActor(); })
```

<a id="sym-229986"></a>

## ADaySequenceModifierVolume::SetupDaySequenceSubsystemCallbacks::__anon6930ca330602

Plugins/Experimental/DaySequence/Source/DaySequence/Private/Actors/DaySequenceModifierVolume.cpp, строка 241 · function

```
ADaySequenceModifierVolume::SetupDaySequenceSubsystemCallbacks::__anon6930ca330602(ADaySequenceActor* InActor)
```

Лямбда AST · строки 241–243

```
240 Захват лямбды — [this]
242 Вызывает BindToDaySequenceActor()
```

<a id="sym-229987"></a>

## ADaySequenceModifierVolume::CreatePlayer

Plugins/Experimental/DaySequence/Source/DaySequence/Private/Actors/DaySequenceModifierVolume.cpp, строка 249 · function

```
void ADaySequenceModifierVolume::CreatePlayer(APlayerController * InPC)
```

AST · строки 249–325

```
251 Если (!InPC || !InPC->GetLocalPlayer())
253   Завершает вызов без значения
256 Если (UE::DaySequence::CVarModifierVolumeCanReplaceBlendTargets.GetValueOnAnyThread())
259   Если (CachedPlayer == InPC->Player)
261     Вызывает DaySequenceModifier->SetBlendTarget(InPC)
262     Завершает вызов без значения
266   Перебор — for (TPair<TObjectPtr<UPlayer>, TObjectPtr<UDaySequenceModifierComponent>> AdditionalPlayer : AdditionalPlayers)
268     Если (AdditionalPlayer.Key == InPC->Player)
270       Если (AdditionalPlayer.Value)
270         Вызывает AdditionalPlayer.Value->SetBlendTarget(InPC)
271       Завершает вызов без значения
276 Объявляет — UDaySequenceModifierComponent* PlayerModifier = nullptr;
278 Если (CachedPlayer == nullptr)
280   Записывает в CachedPlayer значение InPC->Player
281   Записывает в PlayerModifier значение DaySequenceModifier
283 Иначе
283   Если (IsSplitscreenSupported())
285     Записывает в PlayerModifier значение DuplicateObject<UDaySequenceModifierComponent>(DaySequenceModifier, this, TEXT("AdditionalPlayerModifier"))
286     Записывает в AdditionalPlayers.FindOrAdd(InPC->Player) значение PlayerModifier
288   Иначе
291     Записывает в AdditionalPlayers.FindOrAdd(InPC->Player) значение nullptr
294 Если (PlayerModifier)
296   Если (!PlayerModifier->IsRegistered())
299     Вызывает PlayerModifier->RegisterComponent()
300     Вызывает PlayerModifier->AttachToComponent(RootComponent, FAttachmentTransformRules::KeepRelativeTransform)
301     Вызывает PlayerModifier->SetBias(DaySequenceModifier->GetBias() + AdditionalPlayers.Num())
304   Вызывает PlayerModifier->SetBlendTarget(InPC)
305   Вызывает PlayerModifier->BindToDaySequenceActor(DaySequenceActor)
307 Иначе
307   Если (!IsSplitscreenSupported() && UE::DaySequence::CVarModifierVolumeCanDisableModifiersDuringSplitscreen.GetValueOnAnyThread())
312     Перебор — for (TPair<TObjectPtr<UPlayer>, TObjectPtr<UDaySequenceModifierComponent>> AdditionalPlayer : AdditionalPlayers)
314       Если (AdditionalPlayer.Value)
316         Вызывает AdditionalPlayer.Value->DisableComponent()
320     Если (DaySequenceModifier)
322       Вызывает DaySequenceModifier->DisableComponent()
```

<a id="sym-229988"></a>

## ADaySequenceModifierVolume::IsSplitscreenSupported

Plugins/Experimental/DaySequence/Source/DaySequence/Private/Actors/DaySequenceModifierVolume.cpp, строка 327 · function

```
bool ADaySequenceModifierVolume::IsSplitscreenSupported() const
```

AST · строки 327–330

```
329 Возвращает bEnableSplitscreenSupport && UE::DaySequence::CVarModifierVolumeEnableSplitscreenSupport.GetValueOnAnyThread()
```

<a id="sym-229989"></a>

## ASunMoonDaySequenceActor::ASunMoonDaySequenceActor

Plugins/Experimental/DaySequence/Source/DaySequence/Private/Actors/SunMoonDaySequenceActor.cpp, строка 14 · function

```
ASunMoonDaySequenceActor::ASunMoonDaySequenceActor(const FObjectInitializer & Init)
```

AST · строки 14–38

```
15 Инициализирует — : Super(Init)
17 Записывает в MoonComponent значение CreateDefaultSubobject<UDirectionalLightComponent>(TEXT("Moon"))
18 Вызывает MoonComponent->SetupAttachment(SunRootComponent)
21 Вызывает SunComponent->SetForwardShadingPriority(1)
22 Вызывает MoonComponent->SetForwardShadingPriority(0)
25 Вызывает MoonComponent->SetAtmosphereSunLightIndex(1)
26 Вызывает MoonComponent->SetIntensity(0.05f)
27 Вызывает MoonComponent->SetUseTemperature(true)
28 Вызывает MoonComponent->SetTemperature(9000.f)
29 Вызывает MoonComponent->SetWorldRotation(FRotator(-45.f, 0.f, 0.f))
32 Объявляет — static ConstructorHelpers::FObjectFinder<UMaterialInterface> SkySphereDefaultMaterial(TEXT("/DaySequence/MI_24hrSky.MI_24hrSky"));
33 Вызывает SkySphereComponent->SetMaterial(0, SkySphereDefaultMaterial.Object.Get())
36 Объявляет — static ConstructorHelpers::FObjectFinder<UDaySequenceCollectionAsset> DefaultCollection(TEXT("/DaySequence/DSCA_24hr.DSCA_24hr"));
37 Вызывает DaySequenceCollections.Add(DefaultCollection.Object.Get())
```

<a id="sym-229990"></a>

## UDaySequence::UDaySequence

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequence.cpp, строка 70 · function

```
UDaySequence::UDaySequence(const FObjectInitializer & ObjectInitializer)
```

AST · строки 70–75

```
71 Инициализирует — : Super(ObjectInitializer) , MovieScene(nullptr)
74 Записывает в bParentContextsAreSignificant значение true
```

<a id="sym-229991"></a>

## UDaySequence::Initialize

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequence.cpp, строка 77 · function

```
void UDaySequence::Initialize()
```

Передаёт управление Initialize с аргументами RF_Transactional. Сам вызов записан как отдельная инструкция.

AST · строки 77–80

```
79 Вызывает Initialize(RF_Transactional)
```

<a id="sym-229992"></a>

## UDaySequence::Initialize

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequence.cpp, строка 82 · function

```
void UDaySequence::Initialize(EObjectFlags Flags)
```

AST · строки 82–106

```
84 Записывает в MovieScene значение NewObject<UMovieScene>(this, NAME_None, Flags)
85 Если (!(Flags & RF_Transactional))
90   Вызывает MovieScene->ClearFlags(RF_Transactional)
93 Объявляет — const bool bFrameLocked = CVarDefaultLockEngineToDisplayRate.GetValueOnGameThread() != 0;
94 Вызывает MovieScene->SetEvaluationType( bFrameLocked ? EMovieSceneEvaluationType::FrameLocked : EMovieSceneEvaluationType::WithSubFrames )
96 Объявляет — FFrameRate TickResolution(60000, 1);
97 Вызывает TryParseString(TickResolution, *CVarDefaultTickResolution.GetValueOnGameThread())
98 Вызывает MovieScene->SetTickResolutionDirectly(TickResolution)
100 Объявляет — FFrameRate DisplayRate(30, 1);
101 Вызывает TryParseString(DisplayRate, *CVarDefaultDisplayRate.GetValueOnGameThread())
102 Вызывает MovieScene->SetDisplayRate(DisplayRate)
104 Объявляет — int32 ClockSource = CVarDefaultClockSource.GetValueOnGameThread();
105 Вызывает MovieScene->SetClockSource((EUpdateClockSource)ClockSource)
```

<a id="sym-229993"></a>

## UDaySequence::AddDefaultBinding

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequence.cpp, строка 108 · function

```
void UDaySequence::AddDefaultBinding(const FGuid & PossessableGuid)
```

Передаёт управление BindingReferences.AddDefaultBinding с аргументами PossessableGuid. Сам вызов записан как отдельная инструкция.

AST · строки 108–111

```
110 Вызывает BindingReferences.AddDefaultBinding(PossessableGuid)
```

<a id="sym-229994"></a>

## UDaySequence::AddSpecializedBinding

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequence.cpp, строка 113 · function

```
void UDaySequence::AddSpecializedBinding(EDaySequenceBindingReferenceSpecialization Specialization)
```

AST · строки 113–166

```
115 Если (Specialization == EDaySequenceBindingReferenceSpecialization::None)
117   Завершает вызов без значения
120 Объявляет — auto GetBindingName = [Specialization]() -> FString { static const FString RootBindingName = LOCTEXT("RootBindingName", "Root Day Sequence Actor").ToString(); static const FString CameraModifierBindingName = LOCTEXT("CameraModifierBindingName", "Day Sequence Camera Modifier").ToString(); switch (Specialization) { case EDaySequenceBindingReferenceSpecialization::Root: return RootBindingName; case EDaySequenceBindingReferenceSpecialization::CameraModifier: return CameraModifierBindingName; case EDaySequenceBindingReferenceSpecialization::None: default: ensureMsgf(true, TEXT("Invalid specialization provided, assuming Root specialization!")); return RootBindingName; } };
140 Объявляет — auto GetClass = [Specialization]() -> UClass* { switch (Specialization) { case EDaySequenceBindingReferenceSpecialization::Root: return ADaySequenceActor::StaticClass(); case EDaySequenceBindingReferenceSpecialization::CameraModifier: return UDaySequenceCameraModifier::StaticClass(); case EDaySequenceBindingReferenceSpecialization::None: default: ensureMsgf(true, TEXT("Invalid specialization provided, assuming Root specialization!")); return ADaySequenceActor::StaticClass(); } };
158 Если (BindingReferences.FindSpecializedBinding(Specialization).IsValid())
160   Завершает вызов без значения
164 Объявляет — FGuid PossessableGuid = MovieScene->AddPossessable(GetBindingName(), GetClass());
165 Вызывает BindingReferences.AddSpecializedBinding(PossessableGuid, Specialization)
```

<a id="sym-229995"></a>

## UDaySequence::AddSpecializedBinding::__anonb567a8f10102

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequence.cpp, строка 121 · function

```
FString UDaySequence::AddSpecializedBinding::__anonb567a8f10102()
```

Лямбда AST · строки 121–138

```
120 Захват лямбды — [Specialization]
122 Объявляет — static const FString RootBindingName = LOCTEXT("RootBindingName", "Root Day Sequence Actor").ToString();
123 Объявляет — static const FString CameraModifierBindingName = LOCTEXT("CameraModifierBindingName", "Day Sequence Camera Modifier").ToString();
125 Выбор ветви — switch (Specialization)
127   Ветка EDaySequenceBindingReferenceSpecialization::Root
128     Возвращает RootBindingName
130   Ветка EDaySequenceBindingReferenceSpecialization::CameraModifier
131     Возвращает CameraModifierBindingName
133   Ветка EDaySequenceBindingReferenceSpecialization::None
134   Ветка default
135     Вызывает ensureMsgf(true, TEXT("Invalid specialization provided, assuming Root specialization!"))
136     Возвращает RootBindingName
```

<a id="sym-229996"></a>

## UDaySequence::AddSpecializedBinding::__anonb567a8f10202

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequence.cpp, строка 141 · function

```
UClass * UDaySequence::AddSpecializedBinding::__anonb567a8f10202()
```

Лямбда AST · строки 141–155

```
140 Захват лямбды — [Specialization]
142 Выбор ветви — switch (Specialization)
144   Ветка EDaySequenceBindingReferenceSpecialization::Root
145     Возвращает ADaySequenceActor::StaticClass()
147   Ветка EDaySequenceBindingReferenceSpecialization::CameraModifier
148     Возвращает UDaySequenceCameraModifier::StaticClass()
150   Ветка EDaySequenceBindingReferenceSpecialization::None
151   Ветка default
152     Вызывает ensureMsgf(true, TEXT("Invalid specialization provided, assuming Root specialization!"))
153     Возвращает ADaySequenceActor::StaticClass()
```

<a id="sym-229997"></a>

## UDaySequence::GetSpecializedBinding

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequence.cpp, строка 168 · function

```
FGuid UDaySequence::GetSpecializedBinding(EDaySequenceBindingReferenceSpecialization Specialization) const
```

Возвращает результат BindingReferences.FindSpecializedBinding с аргументами Specialization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–171

```
170 Возвращает BindingReferences.FindSpecializedBinding(Specialization)
```

<a id="sym-229998"></a>

## UDaySequence::MakeSpawnableTemplateFromInstance

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequence.cpp, строка 173 · function

```
UObject * UDaySequence::MakeSpawnableTemplateFromInstance(UObject & InSourceObject,FName ObjectName)
```

Возвращает результат MovieSceneHelpers::MakeSpawnableTemplateFromInstance с аргументами InSourceObject, MovieScene, ObjectName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–176

```
175 Возвращает MovieSceneHelpers::MakeSpawnableTemplateFromInstance(InSourceObject, MovieScene, ObjectName)
```

<a id="sym-229999"></a>

## UDaySequence::CanAnimateObject

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequence.cpp, строка 178 · function

```
bool UDaySequence::CanAnimateObject(UObject & InObject) const
```

AST · строки 178–181

```
180 Возвращает InObject.IsA<AActor>() || InObject.IsA<UActorComponent>() || InObject.IsA<UAnimInstance>()
```

<a id="sym-230000"></a>

## UDaySequence::IsTrackSupportedImpl

Plugins/Experimental/DaySequence/Source/DaySequence/Private/DaySequence.cpp, строка 185 · function

```
ETrackSupport UDaySequence::IsTrackSupportedImpl(TSubclassOf<class UMovieSceneTrack> InTrackClass) const
```

AST · строки 185–204

```
187 Если (InTrackClass == UMovieScene3DAttachTrack::StaticClass() || InTrackClass == UMovieScene3DPathTrack::StaticClass() || InTrackClass == UMovieSceneAudioTrack::StaticClass() || InTrackClass == UMovieSceneEventTrack::StaticClass() || InTrackClass == UMovieSceneLevelVisibilityTrack::StaticClass() || InTrackClass == UMovieSceneDataLayerTrack::StaticClass() || InTrackClass == UMovieSceneMaterialParameterCollectionTrack::StaticClass() || InTrackClass == UMovieSceneSlomoTrack::StaticClass() || InTrackClass == UMovieSceneSpawnTrack::StaticClass() || InTrackClass == UMovieSceneTimeWarpTrack::StaticClass() || InTrackClass == UMovieSceneCVarTrack::StaticClass() || InTrackClass == UDaySequenceTrack::StaticClass())
200   Возвращает ETrackSupport::Supported
203 Возвращает Super::IsTrackSupportedImpl(InTrackClass)
```

