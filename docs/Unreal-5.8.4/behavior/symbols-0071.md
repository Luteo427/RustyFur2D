# Записи 70001–71000

[По модулям](README.md) · [Предыдущий том](symbols-0070.md) · [Следующий том](symbols-0072.md)

<a id="sym-70001"></a>

## FIKRigFullBodyIKSolver::IsBoneAffectedBySolver

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigFullBodyIK.h, строка 260 · prototype

```
UE_API bool FIKRigFullBodyIKSolver::IsBoneAffectedBySolver(const FName & InBoneName,const FIKRigSkeleton & InIKRigSkeleton) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68723)

<a id="sym-70002"></a>

## FIKRigFullBodyIKSolver::GetIndexOfGoal

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigFullBodyIK.h, строка 267 · prototype

```
int32 FIKRigFullBodyIKSolver::GetIndexOfGoal(const FName & InGoalName) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68724)

<a id="sym-70003"></a>

## UIKRigFBIKController::GetSolverSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigFullBodyIK.h, строка 283 · prototype

```
UE_API FIKRigFBIKSettings UIKRigFBIKController::GetSolverSettings()
```

[Разбор связанной реализации](symbols-0069.md#sym-68726)

Комментарий исходника

```
Get the current solver settings as a struct.
@return FIKRigFBIKSettings struct with the current settings used by the solver.
```

<a id="sym-70004"></a>

## UIKRigFBIKController::SetSolverSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigFullBodyIK.h, строка 288 · prototype

```
UE_API void UIKRigFBIKController::SetSolverSettings(FIKRigFBIKSettings InSettings)
```

[Разбор связанной реализации](symbols-0069.md#sym-68727)

Комментарий исходника

```
Set the solver settings. Input is a custom struct type for this solver.
@param InSettings a FIKRigFBIKSettings struct containing all the settings to apply to this solver
```

<a id="sym-70005"></a>

## UIKRigFBIKController::GetGoalSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigFullBodyIK.h, строка 294 · prototype

```
UE_API FIKRigFBIKGoalSettings UIKRigFBIKController::GetGoalSettings(const FName InGoalName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68728)

Комментарий исходника

```
Get the settings for the specified goal.
@param InGoalName the name of the goal to get settings for
@return FIKRigFBIKGoalSettings struct (empty if the specified goal does not belong to this solver)
```

<a id="sym-70006"></a>

## UIKRigFBIKController::SetGoalSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigFullBodyIK.h, строка 300 · prototype

```
UE_API void UIKRigFBIKController::SetGoalSettings(const FName InGoalName,FIKRigFBIKGoalSettings InSettings)
```

[Разбор связанной реализации](symbols-0069.md#sym-68729)

Комментарий исходника

```
Set the settings for the specified goal.
@param InGoalName: the name of the goal to assign the settings to.
@param InSettings: a custom struct type with all the settings for an FBIK goal
```

<a id="sym-70007"></a>

## UIKRigFBIKController::GetBoneSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigFullBodyIK.h, строка 307 · prototype

```
UE_API FIKRigFBIKBoneSettings UIKRigFBIKController::GetBoneSettings(const FName InBoneName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68730)

Комментарий исходника

```
Get the settings associated with a particular bone.
Note that you must AddBoneSettings() using the IK Rig controller before a bone will have settings on it.
@param InBoneName the name of the bone to get settings for
@return FIKRigFBIKBoneSettings struct holding all the settings for the specified bone (or empty if the bone did not have settings)
```

<a id="sym-70008"></a>

## UIKRigFBIKController::SetBoneSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigFullBodyIK.h, строка 313 · prototype

```
UE_API void UIKRigFBIKController::SetBoneSettings(const FName InBoneName,FIKRigFBIKBoneSettings InSettings)
```

[Разбор связанной реализации](symbols-0069.md#sym-68731)

Комментарий исходника

```
Apply settings to a given bone
@param InBoneName the name of the bone to apply the settings to
@param InSettings a FIKRigFBIKBoneSettings struct containing the settings
```

<a id="sym-70009"></a>

## UIKRigFBIKSolver::ConvertToInstancedStruct

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigFullBodyIK.h, строка 389 · function

```
void UIKRigFBIKSolver::ConvertToInstancedStruct(FInstancedStruct & OutInstancedStruct)
```

AST с фрагментами · строки 389–450

```
391 Вызывает OutInstancedStruct.InitializeAs(FIKRigFullBodyIKSolver::StaticStruct())
394 Объявляет — FIKRigFullBodyIKSolver& NewSolver = OutInstancedStruct.GetMutable<FIKRigFullBodyIKSolver>();
395 Вызывает NewSolver.SetEnabled(IsEnabled())
396 Записывает в NewSolver.Settings.RootBone значение RootBone
397 Записывает в NewSolver.Settings.Iterations значение Iterations
398 Записывает в NewSolver.Settings.SubIterations значение SubIterations
399 Записывает в NewSolver.Settings.MassMultiplier значение MassMultiplier
400 Записывает в NewSolver.Settings.bAllowStretch значение bAllowStretch
401 Записывает в NewSolver.Settings.RootBehavior значение RootBehavior
402 Записывает в NewSolver.Settings.PrePullRootSettings значение PrePullRootSettings
403 Записывает в NewSolver.Settings.GlobalPullChainAlpha значение PullChainAlpha
404 Записывает в NewSolver.Settings.MaxAngle значение MaxAngle
405 Записывает в NewSolver.Settings.OverRelaxation значение OverRelaxation
407 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // load effectors into solver for (UIKRig_FBIKEffector* OldEffector : Effectors_DEPRECATED)
411 Если (!OldEffector)
413   Переходит к следующей итерации — continue;
415 Объявляет — FIKRigFBIKGoalSettings NewEffector;
416 Записывает в NewEffector.Goal значение OldEffector->GoalName
417 Записывает в NewEffector.BoneName значение OldEffector->BoneName
418 Записывает в NewEffector.ChainDepth значение OldEffector->ChainDepth
419 Записывает в NewEffector.StrengthAlpha значение OldEffector->StrengthAlpha
420 Записывает в NewEffector.PullChainAlpha значение OldEffector->PullChainAlpha
421 Записывает в NewEffector.PinRotation значение OldEffector->PinRotation
422 Вызывает NewSolver.AllGoalSettings.Add(NewEffector)
426 Перебор — for (UIKRig_FBIKBoneSettings* OldBoneSetting : BoneSettings_DEPRECATED)
428   Если (!OldBoneSetting)
430     Переходит к следующей итерации — continue;
432   Объявляет — FIKRigFBIKBoneSettings NewBoneSetting;
433   Записывает в NewBoneSetting.Bone значение OldBoneSetting->Bone
434   Записывает в NewBoneSetting.RotationStiffness значение OldBoneSetting->RotationStiffness
435   Записывает в NewBoneSetting.PositionStiffness значение OldBoneSetting->PositionStiffness
436   Записывает в NewBoneSetting.X значение OldBoneSetting->X
437   Записывает в NewBoneSetting.MinX значение OldBoneSetting->MinX
438   Записывает в NewBoneSetting.MaxX значение OldBoneSetting->MaxX
439   Записывает в NewBoneSetting.Y значение OldBoneSetting->Y
440   Записывает в NewBoneSetting.MinY значение OldBoneSetting->MinY
441   Записывает в NewBoneSetting.MaxY значение OldBoneSetting->MaxY
442   Записывает в NewBoneSetting.Z значение OldBoneSetting->Z
443   Записывает в NewBoneSetting.MinZ значение OldBoneSetting->MinZ
444   Записывает в NewBoneSetting.MaxZ значение OldBoneSetting->MaxZ
445   Записывает в NewBoneSetting.bUsePreferredAngles значение OldBoneSetting->bUsePreferredAngles
446   Записывает в NewBoneSetting.PreferredAngles значение OldBoneSetting->PreferredAngles
447   Вызывает NewSolver.AllBoneSettings.Add(NewBoneSetting)
449 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-70010"></a>

## UIKRigFBIKSolver::GetEffectors

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigFullBodyIK.h, строка 475 · function

```
TArray<UIKRig_FBIKEffector * > UIKRigFBIKSolver::GetEffectors()
```

AST с фрагментами · строки 475–480

```
477 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return Effectors_DEPRECATED;
479 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-70011"></a>

## UIKRigFBIKSolver::GetBoneSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigFullBodyIK.h, строка 484 · function

```
TArray<UIKRig_FBIKBoneSettings * > UIKRigFBIKSolver::GetBoneSettings()
```

AST с фрагментами · строки 484–489

```
486 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return BoneSettings_DEPRECATED;
488 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-70012"></a>

## FIKRigLimbSolver::Initialize

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigLimbSolver.h, строка 42 · prototype

```
UE_API void FIKRigLimbSolver::Initialize(const FIKRigSkeleton & InIKRigSkeleton)
```

[Разбор связанной реализации](symbols-0069.md#sym-68732)

Комментарий исходника

```
runtime
```

<a id="sym-70013"></a>

## FIKRigLimbSolver::Solve

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigLimbSolver.h, строка 43 · prototype

```
UE_API void FIKRigLimbSolver::Solve(FIKRigSkeleton & InIKRigSkeleton,const FIKRigGoalContainer & InGoals)
```

[Разбор связанной реализации](symbols-0069.md#sym-68733)

<a id="sym-70014"></a>

## FIKRigLimbSolver::GetRequiredBones

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigLimbSolver.h, строка 44 · prototype

```
UE_API void FIKRigLimbSolver::GetRequiredBones(TSet<FName> & OutRequiredBones) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68734)

<a id="sym-70015"></a>

## FIKRigLimbSolver::GetRequiredGoals

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigLimbSolver.h, строка 45 · prototype

```
UE_API void FIKRigLimbSolver::GetRequiredGoals(TSet<FName> & OutRequiredGoals) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68735)

<a id="sym-70016"></a>

## FIKRigLimbSolver::GetSolverSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigLimbSolver.h, строка 48 · prototype

```
UE_API FIKRigSolverSettingsBase * FIKRigLimbSolver::GetSolverSettings()
```

[Разбор связанной реализации](symbols-0069.md#sym-68736)

Комментарий исходника

```
solver settings
```

<a id="sym-70017"></a>

## FIKRigLimbSolver::GetSolverSettingsType

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigLimbSolver.h, строка 49 · prototype

```
UE_API const UScriptStruct * FIKRigLimbSolver::GetSolverSettingsType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68737)

<a id="sym-70018"></a>

## FIKRigLimbSolver::AddGoal

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigLimbSolver.h, строка 52 · prototype

```
UE_API void FIKRigLimbSolver::AddGoal(const UIKRigEffectorGoal & InNewGoal)
```

[Разбор связанной реализации](symbols-0069.md#sym-68738)

Комментарий исходника

```
goals
```

<a id="sym-70019"></a>

## FIKRigLimbSolver::OnGoalRenamed

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigLimbSolver.h, строка 53 · prototype

```
UE_API void FIKRigLimbSolver::OnGoalRenamed(const FName & InOldName,const FName & InNewName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68739)

<a id="sym-70020"></a>

## FIKRigLimbSolver::OnGoalMovedToDifferentBone

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigLimbSolver.h, строка 54 · prototype

```
UE_API void FIKRigLimbSolver::OnGoalMovedToDifferentBone(const FName & InGoalName,const FName & InNewBoneName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68740)

<a id="sym-70021"></a>

## FIKRigLimbSolver::OnGoalRemoved

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigLimbSolver.h, строка 55 · prototype

```
UE_API void FIKRigLimbSolver::OnGoalRemoved(const FName & InGoalName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68741)

<a id="sym-70022"></a>

## FIKRigLimbSolver::UsesStartBone

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigLimbSolver.h, строка 58 · prototype

```
UE_API bool FIKRigLimbSolver::UsesStartBone() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68742)

Комментарий исходника

```
start bone
```

<a id="sym-70023"></a>

## FIKRigLimbSolver::SetStartBone

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigLimbSolver.h, строка 59 · prototype

```
UE_API void FIKRigLimbSolver::SetStartBone(const FName & InStartBoneName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68743)

<a id="sym-70024"></a>

## FIKRigLimbSolver::GetStartBone

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigLimbSolver.h, строка 60 · prototype

```
UE_API FName FIKRigLimbSolver::GetStartBone() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68744)

<a id="sym-70025"></a>

## FIKRigLimbSolver::GetSolverController

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigLimbSolver.h, строка 64 · prototype

```
UE_API UIKRigSolverControllerBase * FIKRigLimbSolver::GetSolverController(UObject * Outer)
```

[Разбор связанной реализации](symbols-0069.md#sym-68747)

Комментарий исходника

```
return custom controller for scripting this solver
```

<a id="sym-70026"></a>

## FIKRigLimbSolver::GetNiceName

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigLimbSolver.h, строка 67 · prototype

```
UE_API FText FIKRigLimbSolver::GetNiceName() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68748)

Комментарий исходника

```
general UI
```

<a id="sym-70027"></a>

## FIKRigLimbSolver::GetWarningMessage

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigLimbSolver.h, строка 68 · prototype

```
UE_API bool FIKRigLimbSolver::GetWarningMessage(FText & OutWarningMessage) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68749)

<a id="sym-70028"></a>

## FIKRigLimbSolver::IsBoneAffectedBySolver

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigLimbSolver.h, строка 69 · prototype

```
UE_API bool FIKRigLimbSolver::IsBoneAffectedBySolver(const FName & InBoneName,const FIKRigSkeleton & InIKRigSkeleton) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68750)

<a id="sym-70029"></a>

## FIKRigLimbSolver::GatherChildren

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigLimbSolver.h, строка 74 · prototype

```
void FIKRigLimbSolver::GatherChildren(const int32 BoneIndex,const FIKRigSkeleton & InSkeleton,TArray<int32> & OutChildren)
```

[Разбор связанной реализации](symbols-0069.md#sym-68751)

<a id="sym-70030"></a>

## UIKRigLimbSolverController::GetSolverSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigLimbSolver.h, строка 93 · prototype

```
UE_API FIKRigLimbSolverSettings UIKRigLimbSolverController::GetSolverSettings()
```

[Разбор связанной реализации](symbols-0069.md#sym-68745)

Комментарий исходника

```
Get the current solver settings as a struct.
@return FIKRigLimbSolverSettings struct with the current settings used by the solver.
```

<a id="sym-70031"></a>

## UIKRigLimbSolverController::SetSolverSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigLimbSolver.h, строка 98 · prototype

```
UE_API void UIKRigLimbSolverController::SetSolverSettings(FIKRigLimbSolverSettings InSettings)
```

[Разбор связанной реализации](symbols-0069.md#sym-68746)

Комментарий исходника

```
Set the solver settings. Input is a custom struct type for this solver.
@param InSettings a FIKRigLimbSolverSettings struct containing all the settings to apply to this solver
```

<a id="sym-70032"></a>

## UIKRig_LimbEffector::UIKRig_LimbEffector

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigLimbSolver.h, строка 112 · function

```
UIKRig_LimbEffector::UIKRig_LimbEffector()
```

Передаёт управление SetFlags с аргументами RF_Transactional. Сам вызов записан как отдельная инструкция.

AST · строки 112–112

```
112 Вызывает SetFlags(RF_Transactional)
```

<a id="sym-70033"></a>

## UIKRig_LimbSolver::UIKRig_LimbSolver

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigLimbSolver.h, строка 128 · function

```
UIKRig_LimbSolver::UIKRig_LimbSolver()
```

AST · строки 128–131

```
130 Записывает в Effector_DEPRECATED значение CreateDefaultSubobject<UIKRig_LimbEffector>(TEXT("Effector"))
```

<a id="sym-70034"></a>

## UIKRig_LimbSolver::ConvertToInstancedStruct

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigLimbSolver.h, строка 134 · function

```
void UIKRig_LimbSolver::ConvertToInstancedStruct(FInstancedStruct & OutInstancedStruct)
```

AST · строки 134–152

```
136 Вызывает OutInstancedStruct.InitializeAs(FIKRigLimbSolver::StaticStruct())
137 Объявляет — FIKRigLimbSolver& NewSolver = OutInstancedStruct.GetMutable<FIKRigLimbSolver>();
138 Вызывает NewSolver.SetEnabled(IsEnabled())
139 Записывает в NewSolver.Settings.StartBone значение RootName
140 Записывает в NewSolver.Settings.GoalName значение Effector_DEPRECATED->GoalName
141 Записывает в NewSolver.Settings.EndBone значение Effector_DEPRECATED->BoneName
142 Записывает в NewSolver.Settings.ReachPrecision значение ReachPrecision
143 Записывает в NewSolver.Settings.HingeRotationAxis значение HingeRotationAxis
144 Записывает в NewSolver.Settings.MaxIterations значение MaxIterations
145 Записывает в NewSolver.Settings.bEnableLimit значение bEnableLimit
146 Записывает в NewSolver.Settings.MinRotationAngle значение MinRotationAngle
147 Записывает в NewSolver.Settings.bAveragePull значение bAveragePull
148 Записывает в NewSolver.Settings.PullDistribution значение PullDistribution
149 Записывает в NewSolver.Settings.ReachStepAlpha значение ReachStepAlpha
150 Записывает в NewSolver.Settings.bEnableTwistCorrection значение bEnableTwistCorrection
151 Записывает в NewSolver.Settings.EndBoneForwardAxis значение EndBoneForwardAxis
```

<a id="sym-70035"></a>

## FIKRigPoleSolver::Initialize

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigPoleSolver.h, строка 40 · prototype

```
UE_API void FIKRigPoleSolver::Initialize(const FIKRigSkeleton & InIKRigSkeleton)
```

[Разбор связанной реализации](symbols-0069.md#sym-68752)

Комментарий исходника

```
runtime FIKRigSolverBase interface
```

<a id="sym-70036"></a>

## FIKRigPoleSolver::Solve

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigPoleSolver.h, строка 41 · prototype

```
UE_API void FIKRigPoleSolver::Solve(FIKRigSkeleton & InIKRigSkeleton,const FIKRigGoalContainer & InGoals)
```

[Разбор связанной реализации](symbols-0069.md#sym-68753)

<a id="sym-70037"></a>

## FIKRigPoleSolver::GetRequiredBones

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigPoleSolver.h, строка 42 · prototype

```
UE_API void FIKRigPoleSolver::GetRequiredBones(TSet<FName> & OutRequiredBones) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68754)

<a id="sym-70038"></a>

## FIKRigPoleSolver::GetRequiredGoals

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigPoleSolver.h, строка 43 · prototype

```
UE_API void FIKRigPoleSolver::GetRequiredGoals(TSet<FName> & OutRequiredGoals) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68755)

<a id="sym-70039"></a>

## FIKRigPoleSolver::GetSolverSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigPoleSolver.h, строка 46 · prototype

```
UE_API FIKRigSolverSettingsBase * FIKRigPoleSolver::GetSolverSettings()
```

[Разбор связанной реализации](symbols-0069.md#sym-68756)

Комментарий исходника

```
solver settings
```

<a id="sym-70040"></a>

## FIKRigPoleSolver::GetSolverSettingsType

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigPoleSolver.h, строка 47 · prototype

```
UE_API const UScriptStruct * FIKRigPoleSolver::GetSolverSettingsType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68757)

<a id="sym-70041"></a>

## FIKRigPoleSolver::AddGoal

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigPoleSolver.h, строка 50 · prototype

```
UE_API void FIKRigPoleSolver::AddGoal(const UIKRigEffectorGoal & NewGoal)
```

[Разбор связанной реализации](symbols-0069.md#sym-68758)

Комментарий исходника

```
goals
```

<a id="sym-70042"></a>

## FIKRigPoleSolver::OnGoalRenamed

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigPoleSolver.h, строка 51 · prototype

```
UE_API void FIKRigPoleSolver::OnGoalRenamed(const FName & InOldName,const FName & InNewName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68759)

<a id="sym-70043"></a>

## FIKRigPoleSolver::OnGoalRemoved

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigPoleSolver.h, строка 52 · prototype

```
UE_API void FIKRigPoleSolver::OnGoalRemoved(const FName & InName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68760)

<a id="sym-70044"></a>

## FIKRigPoleSolver::OnGoalMovedToDifferentBone

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigPoleSolver.h, строка 53 · prototype

```
UE_API void FIKRigPoleSolver::OnGoalMovedToDifferentBone(const FName & InGoalName,const FName & InNewBoneName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68761)

<a id="sym-70045"></a>

## FIKRigPoleSolver::UsesStartBone

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigPoleSolver.h, строка 56 · function

```
bool FIKRigPoleSolver::UsesStartBone() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 56–56

```
56 Возвращает true
```

<a id="sym-70046"></a>

## FIKRigPoleSolver::SetStartBone

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigPoleSolver.h, строка 57 · prototype

```
UE_API void FIKRigPoleSolver::SetStartBone(const FName & InRootBoneName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68762)

<a id="sym-70047"></a>

## FIKRigPoleSolver::GetStartBone

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigPoleSolver.h, строка 58 · prototype

```
UE_API FName FIKRigPoleSolver::GetStartBone() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68763)

<a id="sym-70048"></a>

## FIKRigPoleSolver::UsesEndBone

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigPoleSolver.h, строка 61 · function

```
bool FIKRigPoleSolver::UsesEndBone() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 61–61

```
61 Возвращает true
```

<a id="sym-70049"></a>

## FIKRigPoleSolver::SetEndBone

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigPoleSolver.h, строка 62 · prototype

```
UE_API void FIKRigPoleSolver::SetEndBone(const FName & InEndBoneName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68764)

<a id="sym-70050"></a>

## FIKRigPoleSolver::GetEndBone

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigPoleSolver.h, строка 63 · prototype

```
UE_API FName FIKRigPoleSolver::GetEndBone() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68765)

<a id="sym-70051"></a>

## FIKRigPoleSolver::GetSolverController

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigPoleSolver.h, строка 67 · prototype

```
UE_API UIKRigSolverControllerBase * FIKRigPoleSolver::GetSolverController(UObject * Outer)
```

[Разбор связанной реализации](symbols-0069.md#sym-68768)

Комментарий исходника

```
return custom controller for scripting this solver
```

<a id="sym-70052"></a>

## FIKRigPoleSolver::GetNiceName

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigPoleSolver.h, строка 70 · prototype

```
UE_API FText FIKRigPoleSolver::GetNiceName() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68769)

Комментарий исходника

```
UI
```

<a id="sym-70053"></a>

## FIKRigPoleSolver::GetWarningMessage

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigPoleSolver.h, строка 71 · prototype

```
UE_API bool FIKRigPoleSolver::GetWarningMessage(FText & OutWarningMessage) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68770)

<a id="sym-70054"></a>

## FIKRigPoleSolver::IsBoneAffectedBySolver

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigPoleSolver.h, строка 72 · prototype

```
UE_API bool FIKRigPoleSolver::IsBoneAffectedBySolver(const FName & InBoneName,const FIKRigSkeleton & InIKRigSkeleton) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68771)

<a id="sym-70055"></a>

## FIKRigPoleSolver::GatherChildren

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigPoleSolver.h, строка 80 · prototype

```
UE_API void FIKRigPoleSolver::GatherChildren(const int32 BoneIndex,const FIKRigSkeleton & InSkeleton,TArray<int32> & OutChildren)
```

[Разбор связанной реализации](symbols-0069.md#sym-68772)

<a id="sym-70056"></a>

## UIKRigPoleSolverController::GetSolverSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigPoleSolver.h, строка 94 · prototype

```
UE_API FIKRigPoleSolverSettings UIKRigPoleSolverController::GetSolverSettings()
```

[Разбор связанной реализации](symbols-0069.md#sym-68766)

Комментарий исходника

```
Get the current solver settings as a struct.
@return FIKRigPoleSolverSettings struct with the current settings used by the solver.
```

<a id="sym-70057"></a>

## UIKRigPoleSolverController::SetSolverSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigPoleSolver.h, строка 99 · prototype

```
UE_API void UIKRigPoleSolverController::SetSolverSettings(FIKRigPoleSolverSettings InSettings)
```

[Разбор связанной реализации](symbols-0069.md#sym-68767)

Комментарий исходника

```
Set the solver settings. Input is a custom struct type for this solver.
@param InSettings a FIKRigPoleSolverSettings struct containing all the settings to apply to this solver
```

<a id="sym-70058"></a>

## UIKRig_PoleSolver::UIKRig_PoleSolver

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigPoleSolver.h, строка 130 · function

```
UIKRig_PoleSolver::UIKRig_PoleSolver()
```

AST с фрагментами · строки 130–135

```
132 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Effector_DEPRECATED = CreateDefaultSubobject<UIKRig_PoleSolverEffector>(TEXT("Effector"));
134 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-70059"></a>

## UIKRig_PoleSolver::ConvertToInstancedStruct

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigPoleSolver.h, строка 146 · function

```
void UIKRig_PoleSolver::ConvertToInstancedStruct(FInstancedStruct & OutInstancedStruct)
```

AST с фрагментами · строки 146–159

```
148 Вызывает OutInstancedStruct.InitializeAs(FIKRigPoleSolver::StaticStruct())
149 Объявляет — FIKRigPoleSolver& NewSolver = OutInstancedStruct.GetMutable<FIKRigPoleSolver>();
152 Вызывает NewSolver.SetEnabled(IsEnabled())
153 Записывает в NewSolver.Settings.StartBone значение RootName
154 Записывает в NewSolver.Settings.EndBone значение EndName
155 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS NewSolver.Settings.AimAtGoal = Effector_DEPRECATED->GoalName;
157 Записывает в NewSolver.Settings.Alpha значение Effector_DEPRECATED->Alpha
158 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-70060"></a>

## FIKRigSetTransform::Initialize

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSetTransform.h, строка 51 · prototype

```
UE_API void FIKRigSetTransform::Initialize(const FIKRigSkeleton & IKRigSkeleton)
```

[Разбор связанной реализации](symbols-0069.md#sym-68773)

Комментарий исходника

```
runtime
```

<a id="sym-70061"></a>

## FIKRigSetTransform::Solve

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSetTransform.h, строка 52 · prototype

```
UE_API void FIKRigSetTransform::Solve(FIKRigSkeleton & InIKRigSkeleton,const FIKRigGoalContainer & InGoals)
```

[Разбор связанной реализации](symbols-0069.md#sym-68774)

<a id="sym-70062"></a>

## FIKRigSetTransform::GetRequiredBones

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSetTransform.h, строка 53 · prototype

```
UE_API void FIKRigSetTransform::GetRequiredBones(TSet<FName> & OutRequiredBones) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68775)

<a id="sym-70063"></a>

## FIKRigSetTransform::GetRequiredGoals

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSetTransform.h, строка 54 · prototype

```
UE_API void FIKRigSetTransform::GetRequiredGoals(TSet<FName> & OutRequiredGoals) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68776)

<a id="sym-70064"></a>

## FIKRigSetTransform::GetSolverSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSetTransform.h, строка 57 · prototype

```
UE_API FIKRigSolverSettingsBase * FIKRigSetTransform::GetSolverSettings()
```

[Разбор связанной реализации](symbols-0069.md#sym-68777)

Комментарий исходника

```
settings
```

<a id="sym-70065"></a>

## FIKRigSetTransform::GetSolverSettingsType

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSetTransform.h, строка 58 · prototype

```
UE_API const UScriptStruct * FIKRigSetTransform::GetSolverSettingsType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68778)

<a id="sym-70066"></a>

## FIKRigSetTransform::AddGoal

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSetTransform.h, строка 61 · prototype

```
UE_API void FIKRigSetTransform::AddGoal(const UIKRigEffectorGoal & InNewGoal)
```

[Разбор связанной реализации](symbols-0069.md#sym-68780)

Комментарий исходника

```
goals
```

<a id="sym-70067"></a>

## FIKRigSetTransform::OnGoalRemoved

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSetTransform.h, строка 62 · prototype

```
UE_API void FIKRigSetTransform::OnGoalRemoved(const FName & InGoalName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68779)

<a id="sym-70068"></a>

## FIKRigSetTransform::OnGoalRenamed

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSetTransform.h, строка 63 · prototype

```
UE_API void FIKRigSetTransform::OnGoalRenamed(const FName & InOldName,const FName & InNewName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68781)

<a id="sym-70069"></a>

## FIKRigSetTransform::OnGoalMovedToDifferentBone

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSetTransform.h, строка 64 · prototype

```
UE_API void FIKRigSetTransform::OnGoalMovedToDifferentBone(const FName & InGoalName,const FName & InNewBoneName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68782)

<a id="sym-70070"></a>

## FIKRigSetTransform::GetSolverController

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSetTransform.h, строка 68 · prototype

```
UE_API UIKRigSolverControllerBase * FIKRigSetTransform::GetSolverController(UObject * Outer)
```

[Разбор связанной реализации](symbols-0069.md#sym-68785)

Комментарий исходника

```
return custom controller for scripting this solver
```

<a id="sym-70071"></a>

## FIKRigSetTransform::GetNiceName

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSetTransform.h, строка 70 · prototype

```
UE_API FText FIKRigSetTransform::GetNiceName() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68786)

Комментарий исходника

```
ui
```

<a id="sym-70072"></a>

## FIKRigSetTransform::GetWarningMessage

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSetTransform.h, строка 71 · prototype

```
UE_API bool FIKRigSetTransform::GetWarningMessage(FText & OutWarningMessage) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68787)

<a id="sym-70073"></a>

## FIKRigSetTransform::IsBoneAffectedBySolver

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSetTransform.h, строка 72 · prototype

```
UE_API bool FIKRigSetTransform::IsBoneAffectedBySolver(const FName & InBoneName,const FIKRigSkeleton & InIKRigSkeleton) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68788)

<a id="sym-70074"></a>

## UIKRigSetTransformController::GetSolverSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSetTransform.h, строка 91 · prototype

```
UE_API FIKRigSetTransformSettings UIKRigSetTransformController::GetSolverSettings()
```

[Разбор связанной реализации](symbols-0069.md#sym-68783)

Комментарий исходника

```
Get the current solver settings as a struct.
@return FIKRigSetTransformSettings struct with the current settings used by the solver.
```

<a id="sym-70075"></a>

## UIKRigSetTransformController::SetSolverSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSetTransform.h, строка 96 · prototype

```
UE_API void UIKRigSetTransformController::SetSolverSettings(FIKRigSetTransformSettings InSettings)
```

[Разбор связанной реализации](symbols-0069.md#sym-68784)

Комментарий исходника

```
Set the solver settings. Input is a custom struct type for this solver.
@param InSettings a FIKRigSetTransformSettings struct containing all the settings to apply to this solver
```

<a id="sym-70076"></a>

## UIKRig_SetTransform::UIKRig_SetTransform

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSetTransform.h, строка 127 · function

```
UIKRig_SetTransform::UIKRig_SetTransform()
```

AST · строки 127–130

```
129 Записывает в Effector_DEPRECATED значение CreateDefaultSubobject<UIKRig_SetTransformEffector>(TEXT("Effector"))
```

<a id="sym-70077"></a>

## UIKRig_SetTransform::ConvertToInstancedStruct

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSetTransform.h, строка 133 · function

```
void UIKRig_SetTransform::ConvertToInstancedStruct(FInstancedStruct & OutInstancedStruct)
```

AST · строки 133–143

```
135 Вызывает OutInstancedStruct.InitializeAs(FIKRigSetTransform::StaticStruct())
136 Объявляет — FIKRigSetTransform& NewSolver = OutInstancedStruct.GetMutable<FIKRigSetTransform>();
137 Вызывает NewSolver.SetEnabled(IsEnabled())
138 Записывает в NewSolver.Settings.Goal значение Goal
139 Записывает в NewSolver.Settings.BoneToAffect значение RootBone
140 Записывает в NewSolver.Settings.Alpha значение Effector_DEPRECATED->Alpha
141 Записывает в NewSolver.Settings.PositionAlpha значение Effector_DEPRECATED->bEnablePosition ? 1.0f : 0.0f
142 Записывает в NewSolver.Settings.RotationAlpha значение Effector_DEPRECATED->bEnableRotation ? 1.0f : 0.0f
```

<a id="sym-70078"></a>

## FIKRigSettingsBase::~FIKRigSettingsBase

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 24 · prototype

```
FIKRigSettingsBase::~FIKRigSettingsBase()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-70079"></a>

## FIKRigGoalSettingsBase::~FIKRigGoalSettingsBase

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 39 · prototype

```
FIKRigGoalSettingsBase::~FIKRigGoalSettingsBase()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-70080"></a>

## FIKRigBoneSettingsBase::~FIKRigBoneSettingsBase

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 54 · prototype

```
FIKRigBoneSettingsBase::~FIKRigBoneSettingsBase()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-70081"></a>

## FIKRigSolverSettingsBase::~FIKRigSolverSettingsBase

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 65 · prototype

```
FIKRigSolverSettingsBase::~FIKRigSolverSettingsBase()
```

Явное объявление · строки 65–65

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-70082"></a>

## FIKRigSolverBase::~FIKRigSolverBase

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 74 · prototype

```
FIKRigSolverBase::~FIKRigSolverBase()
```

Явное объявление · строки 74–74

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-70083"></a>

## FIKRigSolverBase::IsEnabled

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 77 · function

```
bool FIKRigSolverBase::IsEnabled() const
```

AST · строки 77–77

```
77 Возвращает bIsEnabled
```

<a id="sym-70084"></a>

## FIKRigSolverBase::SetEnabled

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 79 · function

```
void FIKRigSolverBase::SetEnabled(const bool bEnabled)
```

Выполняет присваивание bIsEnabled из bEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 79–79

```
79 Записывает в bIsEnabled значение bEnabled
```

<a id="sym-70085"></a>

## FIKRigSolverBase::Initialize

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 83 · function

```
void FIKRigSolverBase::Initialize(const FIKRigSkeleton & InIKRigSkeleton)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 83–83

```
83 Вызывает checkNoEntry()
```

<a id="sym-70086"></a>

## FIKRigSolverBase::Solve

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 85 · function

```
void FIKRigSolverBase::Solve(FIKRigSkeleton & InIKRigSkeleton,const FIKRigGoalContainer & InGoals)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 85–85

```
85 Вызывает checkNoEntry()
```

<a id="sym-70087"></a>

## FIKRigSolverBase::GetRequiredBones

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 87 · function

```
void FIKRigSolverBase::GetRequiredBones(TSet<FName> & OutRequiredBones) const
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 87–87

```
87 Вызывает checkNoEntry()
```

<a id="sym-70088"></a>

## FIKRigSolverBase::GetRequiredGoals

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 89 · function

```
void FIKRigSolverBase::GetRequiredGoals(TSet<FName> & OutRequiredGoals) const
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 89–89

```
89 Вызывает checkNoEntry()
```

<a id="sym-70089"></a>

## FIKRigSolverBase::UpdateSettingsFromAsset

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 97 · prototype

```
UE_API void FIKRigSolverBase::UpdateSettingsFromAsset(const FIKRigSolverBase & InAssetSolver)
```

[Разбор связанной реализации](symbols-0069.md#sym-68789)

Комментарий исходника

```
(optional) override to add custom logic when updating settings from the source asset at runtime
NOTE: you can safely cast this to your own solver type and copy any relevant settings at runtime
This is necessary because at runtime, the IKRigProcessor creates a copy of your solver struct
and the copy must be notified of changes made to the editor instance so that users can see their edits update in PIE.
NOTE: the default implementation will copy solver, goal and bone settings if your solver has them
```

<a id="sym-70090"></a>

## FIKRigSolverBase::GetSolverSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 101 · function

```
FIKRigSolverSettingsBase * FIKRigSolverBase::GetSolverSettings()
```

AST · строки 101–101

```
101 Вызывает checkNoEntry()
101 Возвращает nullptr
```

<a id="sym-70091"></a>

## FIKRigSolverBase::GetSolverSettingsType

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 103 · function

```
const UScriptStruct * FIKRigSolverBase::GetSolverSettingsType() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 103–103

```
103 Возвращает nullptr
```

<a id="sym-70092"></a>

## FIKRigSolverBase::SetSolverSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 105 · prototype

```
UE_API void FIKRigSolverBase::SetSolverSettings(const FIKRigSolverSettingsBase * InSettings)
```

[Разбор связанной реализации](symbols-0069.md#sym-68790)

Комментарий исходника

```
(optional) override to add custom logic if needed when outside systems set solver settings.
```

<a id="sym-70093"></a>

## FIKRigSolverBase::AddGoal

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 110 · function

```
void FIKRigSolverBase::AddGoal(const UIKRigEffectorGoal & InNewGoal)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 110–110

```
110 Вызывает checkNoEntry()
```

<a id="sym-70094"></a>

## FIKRigSolverBase::OnGoalRenamed

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 112 · function

```
void FIKRigSolverBase::OnGoalRenamed(const FName & InOldName,const FName & InNewName)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 112–112

```
112 Вызывает checkNoEntry()
```

<a id="sym-70095"></a>

## FIKRigSolverBase::OnGoalMovedToDifferentBone

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 114 · function

```
void FIKRigSolverBase::OnGoalMovedToDifferentBone(const FName & InGoalName,const FName & InNewBoneName)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 114–114

```
114 Вызывает checkNoEntry()
```

<a id="sym-70096"></a>

## FIKRigSolverBase::OnGoalRemoved

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 116 · function

```
void FIKRigSolverBase::OnGoalRemoved(const FName & InGoalName)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 116–116

```
116 Вызывает checkNoEntry()
```

<a id="sym-70097"></a>

## FIKRigSolverBase::UsesCustomGoalSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 121 · function

```
bool FIKRigSolverBase::UsesCustomGoalSettings() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 121–121

```
121 Возвращает false
```

<a id="sym-70098"></a>

## FIKRigSolverBase::GetGoalSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 125 · function

```
FIKRigGoalSettingsBase * FIKRigSolverBase::GetGoalSettings(const FName & InGoalName)
```

AST · строки 125–125

```
125 Вызывает ensure(!UsesCustomGoalSettings())
125 Возвращает nullptr
```

<a id="sym-70099"></a>

## FIKRigSolverBase::SetGoalSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 127 · prototype

```
UE_API void FIKRigSolverBase::SetGoalSettings(const FName & InGoalName,FIKRigGoalSettingsBase * InSettings)
```

[Разбор связанной реализации](symbols-0069.md#sym-68791)

Комментарий исходника

```
(optional) override if you need custom logic when setting goal settings from outside systems.
```

<a id="sym-70100"></a>

## FIKRigSolverBase::GetGoalSettingsType

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 129 · function

```
const UScriptStruct * FIKRigSolverBase::GetGoalSettingsType() const
```

AST · строки 129–129

```
129 Вызывает ensure(!UsesCustomGoalSettings())
129 Возвращает nullptr
```

<a id="sym-70101"></a>

## FIKRigSolverBase::GetGoalsWithSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 131 · function

```
void FIKRigSolverBase::GetGoalsWithSettings(TSet<FName> & OutGoalsWithSettings) const
```

AST · строки 131–131

```
131 Вызывает ensure(!UsesCustomGoalSettings())
```

<a id="sym-70102"></a>

## FIKRigSolverBase::UsesStartBone

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 137 · function

```
bool FIKRigSolverBase::UsesStartBone() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 137–137

```
137 Возвращает false
```

<a id="sym-70103"></a>

## FIKRigSolverBase::GetStartBone

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 139 · function

```
FName FIKRigSolverBase::GetStartBone() const
```

AST · строки 139–139

```
139 Вызывает ensure(!UsesStartBone())
139 Возвращает NAME_None
```

<a id="sym-70104"></a>

## FIKRigSolverBase::SetStartBone

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 141 · function

```
void FIKRigSolverBase::SetStartBone(const FName & InRootBoneName)
```

AST · строки 141–141

```
141 Вызывает ensure(!UsesStartBone())
```

<a id="sym-70105"></a>

## FIKRigSolverBase::UsesEndBone

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 147 · function

```
bool FIKRigSolverBase::UsesEndBone() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 147–147

```
147 Возвращает false
```

<a id="sym-70106"></a>

## FIKRigSolverBase::GetEndBone

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 149 · function

```
FName FIKRigSolverBase::GetEndBone() const
```

AST · строки 149–149

```
149 Вызывает ensure(!UsesEndBone())
149 Возвращает NAME_None
```

<a id="sym-70107"></a>

## FIKRigSolverBase::SetEndBone

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 151 · function

```
void FIKRigSolverBase::SetEndBone(const FName & InEndBoneName)
```

AST · строки 151–151

```
151 Вызывает ensure(!UsesEndBone())
```

<a id="sym-70108"></a>

## FIKRigSolverBase::UsesCustomBoneSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 157 · function

```
bool FIKRigSolverBase::UsesCustomBoneSettings() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 157–157

```
157 Возвращает false
```

<a id="sym-70109"></a>

## FIKRigSolverBase::AddSettingsToBone

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 159 · function

```
void FIKRigSolverBase::AddSettingsToBone(const FName & InBoneName)
```

AST · строки 159–159

```
159 Вызывает ensure(!UsesCustomBoneSettings())
```

<a id="sym-70110"></a>

## FIKRigSolverBase::RemoveSettingsOnBone

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 161 · function

```
void FIKRigSolverBase::RemoveSettingsOnBone(const FName & InBoneName)
```

AST · строки 161–161

```
161 Вызывает ensure(!UsesCustomBoneSettings())
```

<a id="sym-70111"></a>

## FIKRigSolverBase::GetBoneSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 164 · function

```
FIKRigBoneSettingsBase * FIKRigSolverBase::GetBoneSettings(const FName & InBoneName)
```

AST · строки 164–164

```
164 Вызывает ensure(!UsesCustomBoneSettings())
164 Возвращает nullptr
```

<a id="sym-70112"></a>

## FIKRigSolverBase::SetBoneSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 166 · prototype

```
UE_API void FIKRigSolverBase::SetBoneSettings(const FName & InBoneName,FIKRigBoneSettingsBase * InSettings)
```

[Разбор связанной реализации](symbols-0069.md#sym-68792)

Комментарий исходника

```
(optional) override if you need custom logic when per-bone settings are applied from outside systems
```

<a id="sym-70113"></a>

## FIKRigSolverBase::GetBoneSettingsType

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 168 · function

```
const UScriptStruct * FIKRigSolverBase::GetBoneSettingsType() const
```

AST · строки 168–168

```
168 Вызывает ensure(!UsesCustomBoneSettings())
168 Возвращает nullptr
```

<a id="sym-70114"></a>

## FIKRigSolverBase::HasSettingsOnBone

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 170 · function

```
bool FIKRigSolverBase::HasSettingsOnBone(const FName & InBoneName) const
```

AST · строки 170–170

```
170 Вызывает ensure(!UsesCustomBoneSettings())
170 Возвращает false
```

<a id="sym-70115"></a>

## FIKRigSolverBase::GetBonesWithSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 173 · function

```
void FIKRigSolverBase::GetBonesWithSettings(TSet<FName> & OutBonesWithSettings) const
```

AST · строки 173–173

```
173 Вызывает ensure(!UsesCustomBoneSettings())
```

<a id="sym-70116"></a>

## FIKRigSolverBase::GetSolverController

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 180 · prototype

```
UE_API UIKRigSolverControllerBase * FIKRigSolverBase::GetSolverController(UObject * Outer)
```

[Разбор связанной реализации](symbols-0069.md#sym-68794)

Комментарий исходника

```
SCRIPTING API
(optional, but recommended) provide a scripting object to edit your custom solver type in the editor via BP/Python
```

<a id="sym-70117"></a>

## FIKRigSolverBase::GetNiceName

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 185 · function

```
FText FIKRigSolverBase::GetNiceName() const
```

AST с фрагментами · строки 185–185

```
185 Вызывает checkNoEntry()
185 Возвращает FText::GetEmpty()
```

<a id="sym-70118"></a>

## FIKRigSolverBase::GetWarningMessage

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 187 · function

```
bool FIKRigSolverBase::GetWarningMessage(FText & OutWarningMessage) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 187–187

```
187 Возвращает false
```

<a id="sym-70119"></a>

## FIKRigSolverBase::IsBoneAffectedBySolver

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 189 · function

```
bool FIKRigSolverBase::IsBoneAffectedBySolver(const FName & InBoneName,const FIKRigSkeleton & InIKRigSkeleton) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 189–189

```
189 Возвращает false
```

<a id="sym-70120"></a>

## FIKRigSolverBase::DrawBoneSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 194 · function

```
void FIKRigSolverBase::DrawBoneSettings(const FName & InBoneName,const FIKRigSkeleton & InIKRigSkeleton,FPrimitiveDrawInterface * PDI) const
```

Границы Ctags · строки 194–194

```
194 Пустое тело функции.
```

<a id="sym-70121"></a>

## FIKRigSolverBase::CreateControllerIfNeeded

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 199 · prototype

```
UE_API UIKRigSolverControllerBase * FIKRigSolverBase::CreateControllerIfNeeded(UObject * Outer,const UClass * ClassType)
```

[Разбор связанной реализации](symbols-0069.md#sym-68795)

Комментарий исходника

```
helper function for solvers to instantiate their own controller
```

<a id="sym-70122"></a>

## FIKRigSolverBase::CopyAllEditableProperties

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 209 · prototype

```
UE_API void FIKRigSolverBase::CopyAllEditableProperties(const UScriptStruct * SettingsType,const FIKRigSettingsBase * CopyFrom,FIKRigSettingsBase * CopyTo)
```

[Разбор связанной реализации](symbols-0069.md#sym-68793)

Комментарий исходника

```
generic function to set all types of solver settings
```

<a id="sym-70123"></a>

## UIKRigSolverControllerBase::SetEnabled

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 226 · function

```
void UIKRigSolverControllerBase::SetEnabled(bool bIsEnabled)
```

Передаёт управление SolverToControl->SetEnabled с аргументами bIsEnabled. Сам вызов записан как отдельная инструкция.

AST · строки 226–226

```
226 Вызывает SolverToControl->SetEnabled(bIsEnabled)
```

<a id="sym-70124"></a>

## UIKRigSolverControllerBase::GetEnabled

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 231 · function

```
bool UIKRigSolverControllerBase::GetEnabled()
```

Возвращает результат SolverToControl->IsEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 231–231

```
231 Возвращает SolverToControl->IsEnabled()
```

<a id="sym-70125"></a>

## UIKRigSolver::ConvertToInstancedStruct

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 258 · function

```
void UIKRigSolver::ConvertToInstancedStruct(FInstancedStruct & OutInstancedStruct)
```

Границы Ctags · строки 258–258

```
258 Пустое тело функции.
```

<a id="sym-70126"></a>

## UIKRigSolver::Initialize

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 261 · function

```
void UIKRigSolver::Initialize(const FIKRigSkeleton & IKRigSkeleton)
```

Границы Ctags · строки 261–261

```
261 Пустое тело функции.
```

<a id="sym-70127"></a>

## UIKRigSolver::Solve

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 262 · function

```
void UIKRigSolver::Solve(FIKRigSkeleton & IKRigSkeleton,const FIKRigGoalContainer & Goals)
```

Границы Ctags · строки 262–262

```
262 Пустое тело функции.
```

<a id="sym-70128"></a>

## UIKRigSolver::GetRootBone

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 263 · function

```
FName UIKRigSolver::GetRootBone() const
```

AST · строки 263–263

```
263 Возвращает NAME_None
```

<a id="sym-70129"></a>

## UIKRigSolver::GetBonesWithSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 264 · function

```
void UIKRigSolver::GetBonesWithSettings(TSet<FName> & OutBonesWithSettings) const
```

Границы Ctags · строки 264–264

```
264 Пустое тело функции.
```

<a id="sym-70130"></a>

## UIKRigSolver::IsEnabled

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 265 · function

```
bool UIKRigSolver::IsEnabled() const
```

AST · строки 265–265

```
265 Возвращает bIsEnabled
```

<a id="sym-70131"></a>

## UIKRigSolver::SetEnabled

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 266 · function

```
void UIKRigSolver::SetEnabled(const bool bEnabled)
```

Выполняет присваивание bIsEnabled из bEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 266–266

```
266 Записывает в bIsEnabled значение bEnabled
```

<a id="sym-70132"></a>

## UIKRigSolver::UpdateSolverSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 267 · function

```
void UIKRigSolver::UpdateSolverSettings(UIKRigSolver * InSettings)
```

Границы Ctags · строки 267–267

```
267 Пустое тело функции.
```

<a id="sym-70133"></a>

## UIKRigSolver::RemoveGoal

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 268 · function

```
void UIKRigSolver::RemoveGoal(const FName & GoalName)
```

Границы Ctags · строки 268–268

```
268 Пустое тело функции.
```

<a id="sym-70134"></a>

## UIKRigSolver::IsGoalConnected

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 269 · function

```
bool UIKRigSolver::IsGoalConnected(const FName & GoalName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 269–269

```
269 Возвращает false
```

<a id="sym-70135"></a>

## UIKRigSolver::GetNiceName

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 271 · function

```
FText UIKRigSolver::GetNiceName() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 271–271

```
271 Возвращает FText::GetEmpty()
```

<a id="sym-70136"></a>

## UIKRigSolver::GetWarningMessage

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 272 · function

```
bool UIKRigSolver::GetWarningMessage(FText & OutWarningMessage) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 272–272

```
272 Возвращает false
```

<a id="sym-70137"></a>

## UIKRigSolver::AddGoal

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 273 · function

```
void UIKRigSolver::AddGoal(const UIKRigEffectorGoal & NewGoal)
```

Границы Ctags · строки 273–273

```
273 Пустое тело функции.
```

<a id="sym-70138"></a>

## UIKRigSolver::RenameGoal

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 274 · function

```
void UIKRigSolver::RenameGoal(const FName & OldName,const FName & NewName)
```

Границы Ctags · строки 274–274

```
274 Пустое тело функции.
```

<a id="sym-70139"></a>

## UIKRigSolver::SetGoalBone

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 275 · function

```
void UIKRigSolver::SetGoalBone(const FName & GoalName,const FName & NewBoneName)
```

Границы Ctags · строки 275–275

```
275 Пустое тело функции.
```

<a id="sym-70140"></a>

## UIKRigSolver::GetGoalSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 276 · function

```
UObject * UIKRigSolver::GetGoalSettings(const FName & GoalName) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 276–276

```
276 Возвращает nullptr
```

<a id="sym-70141"></a>

## UIKRigSolver::SetRootBone

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 277 · function

```
void UIKRigSolver::SetRootBone(const FName & RootBoneName)
```

Границы Ctags · строки 277–277

```
277 Пустое тело функции.
```

<a id="sym-70142"></a>

## UIKRigSolver::RequiresRootBone

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 278 · function

```
bool UIKRigSolver::RequiresRootBone() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 278–278

```
278 Возвращает false
```

<a id="sym-70143"></a>

## UIKRigSolver::SetEndBone

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 279 · function

```
void UIKRigSolver::SetEndBone(const FName & EndBoneName)
```

Границы Ctags · строки 279–279

```
279 Пустое тело функции.
```

<a id="sym-70144"></a>

## UIKRigSolver::GetEndBone

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 280 · function

```
FName UIKRigSolver::GetEndBone() const
```

AST · строки 280–280

```
280 Возвращает NAME_None
```

<a id="sym-70145"></a>

## UIKRigSolver::RequiresEndBone

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 281 · function

```
bool UIKRigSolver::RequiresEndBone() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 281–281

```
281 Возвращает false
```

<a id="sym-70146"></a>

## UIKRigSolver::AddBoneSetting

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 282 · function

```
void UIKRigSolver::AddBoneSetting(const FName & BoneName)
```

Границы Ctags · строки 282–282

```
282 Пустое тело функции.
```

<a id="sym-70147"></a>

## UIKRigSolver::RemoveBoneSetting

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 283 · function

```
void UIKRigSolver::RemoveBoneSetting(const FName & BoneName)
```

Границы Ctags · строки 283–283

```
283 Пустое тело функции.
```

<a id="sym-70148"></a>

## UIKRigSolver::GetBoneSetting

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 284 · function

```
UObject * UIKRigSolver::GetBoneSetting(const FName & BoneName) const
```

AST · строки 284–284

```
284 Вызывает ensure(!UsesBoneSettings())
284 Возвращает nullptr
```

<a id="sym-70149"></a>

## UIKRigSolver::UsesBoneSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 285 · function

```
bool UIKRigSolver::UsesBoneSettings() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 285–285

```
285 Возвращает false
```

<a id="sym-70150"></a>

## UIKRigSolver::DrawBoneSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 286 · function

```
void UIKRigSolver::DrawBoneSettings(const FName & BoneName,const FIKRigSkeleton & IKRigSkeleton,FPrimitiveDrawInterface * PDI) const
```

Границы Ctags · строки 286–286

```
286 Пустое тело функции.
```

<a id="sym-70151"></a>

## UIKRigSolver::IsBoneAffectedBySolver

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigSolverBase.h, строка 287 · function

```
bool UIKRigSolver::IsBoneAffectedBySolver(const FName & BoneName,const FIKRigSkeleton & IKRigSkeleton) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 287–287

```
287 Возвращает false
```

<a id="sym-70152"></a>

## FIKRigStretchLimbBoneSettings::FIKRigStretchLimbBoneSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigStretchLimb.h, строка 19 · prototype

```
FIKRigStretchLimbBoneSettings::FIKRigStretchLimbBoneSettings()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-70153"></a>

## FIKRigStretchLimbBoneSettings::FIKRigStretchLimbBoneSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigStretchLimb.h, строка 20 · function

```
FIKRigStretchLimbBoneSettings::FIKRigStretchLimbBoneSettings(FName InBoneName)
```

Выполняет присваивание Bone из InBoneName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 20–20

```
20 Записывает в Bone значение InBoneName
```

<a id="sym-70154"></a>

## FIKRigStretchLimbSolver::Initialize

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigStretchLimb.h, строка 107 · prototype

```
UE_API void FIKRigStretchLimbSolver::Initialize(const FIKRigSkeleton & InIKRigSkeleton)
```

[Разбор связанной реализации](symbols-0069.md#sym-68796)

Комментарий исходника

```
FIKRigSolverBase interface
```

<a id="sym-70155"></a>

## FIKRigStretchLimbSolver::Solve

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigStretchLimb.h, строка 108 · prototype

```
UE_API void FIKRigStretchLimbSolver::Solve(FIKRigSkeleton & InIKRigSkeleton,const FIKRigGoalContainer & InGoals)
```

[Разбор связанной реализации](symbols-0069.md#sym-68797)

<a id="sym-70156"></a>

## FIKRigStretchLimbSolver::GetRequiredBones

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigStretchLimb.h, строка 109 · prototype

```
UE_API void FIKRigStretchLimbSolver::GetRequiredBones(TSet<FName> & OutRequiredBones) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68813)

<a id="sym-70157"></a>

## FIKRigStretchLimbSolver::GetRequiredGoals

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigStretchLimb.h, строка 110 · prototype

```
UE_API void FIKRigStretchLimbSolver::GetRequiredGoals(TSet<FName> & OutRequiredGoals) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68814)

<a id="sym-70158"></a>

## FIKRigStretchLimbSolver::GetSolverSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigStretchLimb.h, строка 113 · prototype

```
UE_API FIKRigSolverSettingsBase * FIKRigStretchLimbSolver::GetSolverSettings()
```

[Разбор связанной реализации](symbols-0069.md#sym-68815)

Комментарий исходника

```
solver settings
```

<a id="sym-70159"></a>

## FIKRigStretchLimbSolver::GetSolverSettingsType

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigStretchLimb.h, строка 114 · prototype

```
UE_API const UScriptStruct * FIKRigStretchLimbSolver::GetSolverSettingsType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68816)

<a id="sym-70160"></a>

## FIKRigStretchLimbSolver::AddGoal

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigStretchLimb.h, строка 117 · prototype

```
UE_API void FIKRigStretchLimbSolver::AddGoal(const UIKRigEffectorGoal & InNewGoal)
```

[Разбор связанной реализации](symbols-0069.md#sym-68817)

Комментарий исходника

```
goals
```

<a id="sym-70161"></a>

## FIKRigStretchLimbSolver::OnGoalRemoved

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigStretchLimb.h, строка 118 · prototype

```
UE_API void FIKRigStretchLimbSolver::OnGoalRemoved(const FName & InGoalName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68818)

<a id="sym-70162"></a>

## FIKRigStretchLimbSolver::OnGoalRenamed

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigStretchLimb.h, строка 119 · prototype

```
UE_API void FIKRigStretchLimbSolver::OnGoalRenamed(const FName & InOldName,const FName & InNewName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68819)

<a id="sym-70163"></a>

## FIKRigStretchLimbSolver::OnGoalMovedToDifferentBone

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigStretchLimb.h, строка 120 · prototype

```
UE_API void FIKRigStretchLimbSolver::OnGoalMovedToDifferentBone(const FName & InGoalName,const FName & InNewBoneName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68820)

<a id="sym-70164"></a>

## FIKRigStretchLimbSolver::UsesCustomGoalSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigStretchLimb.h, строка 123 · function

```
bool FIKRigStretchLimbSolver::UsesCustomGoalSettings() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 123–123

```
123 Возвращает false
```

<a id="sym-70165"></a>

## FIKRigStretchLimbSolver::UsesCustomBoneSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigStretchLimb.h, строка 126 · prototype

```
UE_API bool FIKRigStretchLimbSolver::UsesCustomBoneSettings() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68822)

Комментарий исходника

```
bone settings
```

<a id="sym-70166"></a>

## FIKRigStretchLimbSolver::AddSettingsToBone

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigStretchLimb.h, строка 127 · prototype

```
UE_API void FIKRigStretchLimbSolver::AddSettingsToBone(const FName & InBoneName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68823)

<a id="sym-70167"></a>

## FIKRigStretchLimbSolver::RemoveSettingsOnBone

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigStretchLimb.h, строка 128 · prototype

```
UE_API void FIKRigStretchLimbSolver::RemoveSettingsOnBone(const FName & InBoneName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68825)

<a id="sym-70168"></a>

## FIKRigStretchLimbSolver::GetBoneSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigStretchLimb.h, строка 129 · prototype

```
UE_API FIKRigBoneSettingsBase * FIKRigStretchLimbSolver::GetBoneSettings(const FName & InBoneName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68827)

<a id="sym-70169"></a>

## FIKRigStretchLimbSolver::GetBoneSettingsType

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigStretchLimb.h, строка 130 · prototype

```
UE_API const UScriptStruct * FIKRigStretchLimbSolver::GetBoneSettingsType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68828)

<a id="sym-70170"></a>

## FIKRigStretchLimbSolver::HasSettingsOnBone

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigStretchLimb.h, строка 131 · prototype

```
UE_API bool FIKRigStretchLimbSolver::HasSettingsOnBone(const FName & InBoneName) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68829)

<a id="sym-70171"></a>

## FIKRigStretchLimbSolver::GetBonesWithSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigStretchLimb.h, строка 132 · prototype

```
UE_API void FIKRigStretchLimbSolver::GetBonesWithSettings(TSet<FName> & OutBonesWithSettings) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68830)

<a id="sym-70172"></a>

## FIKRigStretchLimbSolver::UsesStartBone

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigStretchLimb.h, строка 136 · function

```
bool FIKRigStretchLimbSolver::UsesStartBone() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 136–136

```
136 Возвращает true
```

<a id="sym-70173"></a>

## FIKRigStretchLimbSolver::GetStartBone

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigStretchLimb.h, строка 137 · function

```
FName FIKRigStretchLimbSolver::GetStartBone() const
```

AST · строки 137–137

```
137 Возвращает Settings.StartBone
```

<a id="sym-70174"></a>

## FIKRigStretchLimbSolver::SetStartBone

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigStretchLimb.h, строка 138 · prototype

```
UE_API void FIKRigStretchLimbSolver::SetStartBone(const FName & InRootBoneName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68821)

<a id="sym-70175"></a>

## FIKRigStretchLimbSolver::GetSolverController

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigStretchLimb.h, строка 142 · prototype

```
UIKRigSolverControllerBase * FIKRigStretchLimbSolver::GetSolverController(UObject * Outer)
```

[Разбор связанной реализации](symbols-0069.md#sym-68831)

Комментарий исходника

```
return custom controller for scripting this solver
```

<a id="sym-70176"></a>

## FIKRigStretchLimbSolver::GetNiceName

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigStretchLimb.h, строка 144 · prototype

```
FText FIKRigStretchLimbSolver::GetNiceName() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68832)

Комментарий исходника

```
UI stuff
```

<a id="sym-70177"></a>

## FIKRigStretchLimbSolver::GetWarningMessage

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigStretchLimb.h, строка 145 · prototype

```
bool FIKRigStretchLimbSolver::GetWarningMessage(FText & OutWarningMessage) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68833)

<a id="sym-70178"></a>

## FIKRigStretchLimbSolver::IsBoneAffectedBySolver

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigStretchLimb.h, строка 146 · prototype

```
bool FIKRigStretchLimbSolver::IsBoneAffectedBySolver(const FName & InBoneName,const FIKRigSkeleton & InIKRigSkeleton) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68834)

<a id="sym-70179"></a>

## FIKRigStretchLimbSolver::AimChainAtGoal

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigStretchLimb.h, строка 157 · prototype

```
void FIKRigStretchLimbSolver::AimChainAtGoal(FIKRigSkeleton & InIKRigSkeleton,const FVector & GoalLocation) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68798)

<a id="sym-70180"></a>

## FIKRigStretchLimbSolver::StoreBonePositions

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigStretchLimb.h, строка 159 · prototype

```
void FIKRigStretchLimbSolver::StoreBonePositions(FIKRigSkeleton & InIKRigSkeleton)
```

[Разбор связанной реализации](symbols-0069.md#sym-68805)

<a id="sym-70181"></a>

## FIKRigStretchLimbSolver::UpdateBoneOrientations

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigStretchLimb.h, строка 160 · prototype

```
void FIKRigStretchLimbSolver::UpdateBoneOrientations(FIKRigSkeleton & InIKRigSkeleton)
```

[Разбор связанной реализации](symbols-0069.md#sym-68806)

<a id="sym-70182"></a>

## FIKRigStretchLimbSolver::SquashOrStretchChainParallel

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigStretchLimb.h, строка 162 · prototype

```
void FIKRigStretchLimbSolver::SquashOrStretchChainParallel(FIKRigSkeleton & InIKRigSkeleton,const FVector & GoalLocation) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68799)

<a id="sym-70183"></a>

## FIKRigStretchLimbSolver::SquashChainPerpendicular

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigStretchLimb.h, строка 163 · prototype

```
void FIKRigStretchLimbSolver::SquashChainPerpendicular(FIKRigSkeleton & InIKRigSkeleton)
```

[Разбор связанной реализации](symbols-0069.md#sym-68801)

<a id="sym-70184"></a>

## FIKRigStretchLimbSolver::StretchChainFinal

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigStretchLimb.h, строка 164 · prototype

```
void FIKRigStretchLimbSolver::StretchChainFinal(FIKRigSkeleton & InIKRigSkeleton,const FVector & GoalLocation) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68803)

<a id="sym-70185"></a>

## FIKRigStretchLimbSolver::ApplyParallelOffsetToChain

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigStretchLimb.h, строка 165 · prototype

```
void FIKRigStretchLimbSolver::ApplyParallelOffsetToChain(FIKRigSkeleton & InIKRigSkeleton,const FVector & ChainStart,const FVector & NewPoleVector,const FVector & CurrentPoleVector) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68800)

<a id="sym-70186"></a>

## FIKRigStretchLimbSolver::RunFABRIK

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigStretchLimb.h, строка 167 · prototype

```
void FIKRigStretchLimbSolver::RunFABRIK(FIKRigSkeleton & InIKRigSkeleton,const FVector & GoalLocation)
```

[Разбор связанной реализации](symbols-0069.md#sym-68804)

<a id="sym-70187"></a>

## FIKRigStretchLimbSolver::RunFABRIKBackwardPass

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigStretchLimb.h, строка 168 · prototype

```
void FIKRigStretchLimbSolver::RunFABRIKBackwardPass(const FVector & Goal,TArray<FVector> & BonePositions)
```

[Разбор связанной реализации](symbols-0069.md#sym-68807)

<a id="sym-70188"></a>

## FIKRigStretchLimbSolver::RunFABRIKForwardPass

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigStretchLimb.h, строка 169 · prototype

```
void FIKRigStretchLimbSolver::RunFABRIKForwardPass(const FVector & Start,TArray<FVector> & BonePositions)
```

[Разбор связанной реализации](symbols-0069.md#sym-68808)

<a id="sym-70189"></a>

## FIKRigStretchLimbSolver::UpdateFKChildren

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigStretchLimb.h, строка 171 · prototype

```
void FIKRigStretchLimbSolver::UpdateFKChildren(FIKRigSkeleton & InIKRigSkeleton)
```

[Разбор связанной реализации](symbols-0069.md#sym-68811)

<a id="sym-70190"></a>

## FIKRigStretchLimbSolver::RotateEndBoneWithGoal

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigStretchLimb.h, строка 173 · prototype

```
void FIKRigStretchLimbSolver::RotateEndBoneWithGoal(FIKRigSkeleton & InIKRigSkeleton,const FIKRigGoal * Goal)
```

[Разбор связанной реализации](symbols-0069.md#sym-68812)

<a id="sym-70191"></a>

## FIKRigStretchLimbSolver::CalculateCurrentChainLength

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigStretchLimb.h, строка 175 · prototype

```
double FIKRigStretchLimbSolver::CalculateCurrentChainLength(FIKRigSkeleton & InIKRigSkeleton) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68809)

<a id="sym-70192"></a>

## FIKRigStretchLimbSolver::UpdateRestLengths

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigStretchLimb.h, строка 177 · prototype

```
void FIKRigStretchLimbSolver::UpdateRestLengths(FIKRigSkeleton & InIKRigSkeleton)
```

[Разбор связанной реализации](symbols-0069.md#sym-68810)

<a id="sym-70193"></a>

## FLimbSolverSettings::~FLimbSolverSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/LimbSolver.h, строка 15 · prototype

```
FLimbSolverSettings::~FLimbSolverSettings()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-70194"></a>

## FLimbLink::GENERATED_USTRUCT_BODY

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/LimbSolver.h, строка 68 · prototype

```
FLimbLink::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-70195"></a>

## FLimbLink::FLimbLink

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/LimbSolver.h, строка 84 · function

```
FLimbLink::FLimbLink()
```

AST · строки 84–91

```
85 Инициализирует — : Location(FVector::ZeroVector) , Length(0.f) , BoneIndex( INDEX_NONE ) , LinkAxisZ(FVector::ZeroVector) , RealBendDir(FVector::ZeroVector) , BaseBendDir(FVector::ZeroVector)
91 Пустое тело функции.
```

<a id="sym-70196"></a>

## FLimbLink::FLimbLink

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/LimbSolver.h, строка 93 · function

```
FLimbLink::FLimbLink(const FVector & InLocation,int32 InBoneIndex)
```

AST · строки 93–100

```
94 Инициализирует — : Location(InLocation) , Length(0.f) , BoneIndex(InBoneIndex) , LinkAxisZ(FVector::ZeroVector) , RealBendDir(FVector::ZeroVector) , BaseBendDir(FVector::ZeroVector)
100 Пустое тело функции.
```

<a id="sym-70197"></a>

## FLimbSolver::GENERATED_USTRUCT_BODY

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/LimbSolver.h, строка 106 · prototype

```
FLimbSolver::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-70198"></a>

## FLimbSolver::Initialize

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/LimbSolver.h, строка 109 · prototype

```
bool FLimbSolver::Initialize()
```

[Разбор связанной реализации](symbols-0069.md#sym-68836)

<a id="sym-70199"></a>

## FLimbSolver::Solve

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/LimbSolver.h, строка 110 · prototype

```
bool FLimbSolver::Solve(TArray<FTransform> & InOutTransforms,const FVector & InGoalLocation,const FQuat & InGoalRotation,const FLimbSolverSettings & InSettings)
```

[Разбор связанной реализации](symbols-0069.md#sym-68837)

<a id="sym-70200"></a>

## FLimbSolver::AddLink

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/LimbSolver.h, строка 116 · prototype

```
int32 FLimbSolver::AddLink(const FVector & InLocation,int32 InBoneIndex)
```

[Разбор связанной реализации](symbols-0069.md#sym-68839)

<a id="sym-70201"></a>

## FLimbSolver::GetBoneIndex

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/LimbSolver.h, строка 117 · prototype

```
int32 FLimbSolver::GetBoneIndex(const int32 Index) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68840)

<a id="sym-70202"></a>

## FLimbSolver::NumLinks

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/LimbSolver.h, строка 118 · prototype

```
int32 FLimbSolver::NumLinks() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68838)

<a id="sym-70203"></a>

## FLimbSolver::UpdateTransforms

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/LimbSolver.h, строка 122 · prototype

```
void FLimbSolver::UpdateTransforms(TArray<FTransform> & InOutTransforms)
```

[Разбор связанной реализации](symbols-0069.md#sym-68842)

<a id="sym-70204"></a>

## FLimbSolver::OrientTransformsTowardsGoal

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/LimbSolver.h, строка 123 · prototype

```
bool FLimbSolver::OrientTransformsTowardsGoal(TArray<FTransform> & InOutTransforms,const FVector & InGoalLocation) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68841)

<a id="sym-70205"></a>

## FLimbSolver::AdjustKneeTwist

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/LimbSolver.h, строка 124 · prototype

```
bool FLimbSolver::AdjustKneeTwist(TArray<FTransform> & InOutTransforms,const FTransform & InGoalTransform,const EAxis::Type FootBoneForwardAxis)
```

[Разбор связанной реализации](symbols-0069.md#sym-68843)

<a id="sym-70206"></a>

## AnimationCore::SolveLimb

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/LimbSolver.h, строка 151 · prototype

```
bool AnimationCore::SolveLimb(TArray<FLimbLink> & InOutLinks,float LimbLength,const FVector & GoalLocation,float Precision,int32 InMaxIterations,const FVector & HingeRotationAxis,bool bUseAngleLimit,float MinRotationAngle,float ReachStepAlpha,bool bAveragePull,float PullDistribution)
```

[Разбор связанной реализации](symbols-0069.md#sym-68852)

Комментарий исходника

```
Limb solver

This solves a hybrid TwoBoneIK / FABRIK based on the number of links within the chain

@param	InOutLinks			Array of chain links
@param	LimbLength			The full length on the limb (sum of all links' length)
@param	GoalLocation		The location of the IK target
@param	Precision			Precision 
@param	InMaxIterations		Number of Max Iteration (used for FABRIK only)
@param	HingeRotationAxis	Hinge Bones Rotation Axis. This is essentially the plane normal for (hip - knee - foot). (used for TwoBones only)
@param	bUseAngleLimit		Enable/Disable rotational limits (used for FABRIK only)
@param	MinRotationAngle	Prevents the leg from folding onto itself, and forces at least this angle between Parent and Child bone (used for FABRIK only)
@param	ReachStepAlpha		Move end effector towards target. If we are compressing the chain, limit displacement. (used for FABRIK only)
* @param	bAveragePull		Pull averaging only has a visual impact when we have more than 2 bones (3 links). (used for FABRIK only)
@param	PullDistribution	Re-position limb to distribute pull: 0 = foot, 0.5 = balanced, 1.f = hip. (used for FABRIK only)
@return  true if modified. False if not.
```

<a id="sym-70207"></a>

## GetRotationFromDeformedPoints

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/PointsToRotation.h, строка 11 · function

```
FQuat GetRotationFromDeformedPoints(const TArray<FVector> & InInitialPoints,const TArray<FVector> & InCurrentPoints,FVector & OutInitialCentroid,FVector & OutCurrentCentroid)
```

AST · строки 11–85

```
17 Вызывает check(InInitialPoints.Num() == InCurrentPoints.Num())
20 Если (InInitialPoints.Num() <= 1)
22   Записывает в OutInitialCentroid значение InInitialPoints.Num() > 0 ? InInitialPoints[0] : FVector::ZeroVector
23   Записывает в OutCurrentCentroid значение InCurrentPoints.Num() > 0 ? InCurrentPoints[0] : FVector::ZeroVector
24   Возвращает FQuat::Identity
28 Записывает в OutInitialCentroid значение FVector::ZeroVector
29 Записывает в OutCurrentCentroid значение FVector::ZeroVector
30 Цикл — for (int32 PointIndex=0; PointIndex<InInitialPoints.Num(); ++PointIndex)
32   Обновляет OutInitialCentroid операцией += с InInitialPoints[PointIndex]
33   Обновляет OutCurrentCentroid операцией += с InCurrentPoints[PointIndex]
37 Объявляет — const double InvNumEffectors = 1.0f / static_cast<double>(InInitialPoints.Num());
38 Обновляет OutInitialCentroid операцией *= с InvNumEffectors
39 Обновляет OutCurrentCentroid операцией *= с InvNumEffectors
42 Объявляет — FVector DX = FVector::ZeroVector;
43 Объявляет — FVector DY = FVector::ZeroVector;
44 Объявляет — FVector DZ = FVector::ZeroVector;
45 Цикл — for (int32 PointIndex=0; PointIndex<InInitialPoints.Num(); ++PointIndex)
53   Объявляет — FVector P = (InInitialPoints[PointIndex] - OutInitialCentroid).GetSafeNormal();
54   Объявляет — FVector Q = (InCurrentPoints[PointIndex] - OutCurrentCentroid).GetSafeNormal();
57   Обновляет DX операцией += с FVector(P[0]*Q[0], P[0]*Q[1], P[0]*Q[2])
58   Обновляет DY операцией += с FVector(P[1]*Q[0], P[1]*Q[1], P[1]*Q[2])
59   Обновляет DZ операцией += с FVector(P[2]*Q[0], P[2]*Q[1], P[2]*Q[2])
63 Объявляет — FQuat Q = FQuat::Identity;
64 Объявляет — constexpr int32 MaxIter = 50;
67 Цикл — for (unsigned int Iter = 0; Iter < MaxIter; Iter++)
69   Объявляет — FMatrix R = FRotationMatrix::Make(Q);
70   Объявляет — FVector RCol0(R.M[0][0], R.M[0][1], R.M[0][2]);
71   Объявляет — FVector RCol1(R.M[1][0], R.M[1][1], R.M[1][2]);
72   Объявляет — FVector RCol2(R.M[2][0], R.M[2][1], R.M[2][2]);
73   Объявляет — FVector Omega = RCol0.Cross(DX) + RCol1.Cross(DY) + RCol2.Cross(DZ);
74   Обновляет Omega операцией *= с 1.0 / (fabs(RCol0.Dot(DX) + RCol1.Dot(DY) + RCol2.Dot(DZ)) + UE_SMALL_NUMBER)
75   Объявляет — const double W = Omega.Size();
76   Если (W < UE_SMALL_NUMBER)
78     Выходит из ближайшего цикла или switch — break;
80   Записывает в Q значение FQuat(FQuat((1.0 / W) * Omega, W)) * Q
81   Вызывает Q.Normalize()
84 Возвращает Q
```

<a id="sym-70208"></a>

## FIKRigGoalLayout::CreatePropertyWidget

Plugins/Animation/IKRig/Source/IKRigDeveloper/Private/AnimGraphNode_IKRig.cpp, строка 28 · function

```
TSharedRef<SWidget> FIKRigGoalLayout::CreatePropertyWidget() const
```

AST · строки 28–41

```
30 Объявляет — const TSharedPtr<IPropertyHandle> TransformSourceHandle = GoalPropHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FIKRigGoal, TransformSource));
33 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Left) [ TransformSourceHandle->CreatePropertyValueWidget() ]
```

<a id="sym-70209"></a>

## FIKRigGoalLayout::CreateBoneValueWidget

Plugins/Animation/IKRig/Source/IKRigDeveloper/Private/AnimGraphNode_IKRig.cpp, строка 43 · function

```
TSharedRef<SWidget> FIKRigGoalLayout::CreateBoneValueWidget() const
```

AST · строки 43–68

```
45 Объявляет — const TSharedPtr<IPropertyHandle> TransformSourceHandle = GoalPropHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FIKRigGoal, TransformSource));
47 Возвращает SNew(SHorizontalBox) // transform source combo box + SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Left) [ TransformSourceHandle->CreatePropertyValueWidget() ] // bone selector + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .Padding(3.f, 0.f) [ SNew(SBoneSelectionWidget) .OnBoneSelectionChanged(this, &FIKRigGoalLayout::OnBoneSelectionChanged) .OnGetSelectedBone(this, &FIKRigGoalLayout::GetSelectedBone) .OnGetReferenceSkeleton(this, &FIKRigGoalLayout::GetReferenceSkeleton) ]
```

<a id="sym-70210"></a>

## FIKRigGoalLayout::CreateValueWidget

Plugins/Animation/IKRig/Source/IKRigDeveloper/Private/AnimGraphNode_IKRig.cpp, строка 70 · function

```
TSharedRef<SWidget> FIKRigGoalLayout::CreateValueWidget() const
```

AST · строки 70–79

```
72 Объявляет — const EIKRigGoalTransformSource TransformSource = GetTransformSource();
73 Если (TransformSource == EIKRigGoalTransformSource::Bone)
75   Возвращает CreateBoneValueWidget()
78 Возвращает CreatePropertyWidget()
```

<a id="sym-70211"></a>

## FIKRigGoalLayout::GenerateHeaderRowContent

Plugins/Animation/IKRig/Source/IKRigDeveloper/Private/AnimGraphNode_IKRig.cpp, строка 81 · function

```
void FIKRigGoalLayout::GenerateHeaderRowContent(FDetailWidgetRow & InOutGoalRow)
```

AST · строки 81–94

```
83 Операция — InOutGoalRow .NameContent() [ SNew(STextBlock) .Text(FText::FromName(GetName())) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ CreateValueWidget() ]
```

<a id="sym-70212"></a>

## FIKRigGoalLayout::GenerateChildContent

Plugins/Animation/IKRig/Source/IKRigDeveloper/Private/AnimGraphNode_IKRig.cpp, строка 96 · function

```
void FIKRigGoalLayout::GenerateChildContent(IDetailChildrenBuilder & InOutChildrenBuilder)
```

AST · строки 96–121

```
98 Объявляет — const EIKRigGoalTransformSource TransformSource = GetTransformSource();
99 Если (TransformSource == EIKRigGoalTransformSource::Manual)
101   Если (bExposePosition)
103     Объявляет — const TSharedPtr<IPropertyHandle> PosSpaceHandle = GoalPropHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FIKRigGoal, PositionSpace));
104     Объявляет — IDetailPropertyRow& PropertyRow = InOutChildrenBuilder.AddProperty(PosSpaceHandle.ToSharedRef());
107     Объявляет — const FResetToDefaultOverride ResetDefaultOverride = FResetToDefaultOverride::Create(TAttribute<bool>(false));
108     Вызывает PropertyRow.OverrideResetToDefault(ResetDefaultOverride)
111   Если (bExposeRotation)
113     Объявляет — const TSharedPtr<IPropertyHandle> RotSpaceHandle = GoalPropHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FIKRigGoal, RotationSpace));
114     Объявляет — IDetailPropertyRow& PropertyRow = InOutChildrenBuilder.AddProperty(RotSpaceHandle.ToSharedRef());
117     Объявляет — const FResetToDefaultOverride ResetDefaultOverride = FResetToDefaultOverride::Create(TAttribute<bool>(false));
118     Вызывает PropertyRow.OverrideResetToDefault(ResetDefaultOverride)
```

<a id="sym-70213"></a>

## FIKRigGoalLayout::GetGoalName

Plugins/Animation/IKRig/Source/IKRigDeveloper/Private/AnimGraphNode_IKRig.cpp, строка 123 · function

```
FName FIKRigGoalLayout::GetGoalName(TSharedPtr<IPropertyHandle> InGoalHandle)
```

AST · строки 123–139

```
125 Если (!InGoalHandle.IsValid() || !InGoalHandle->IsValidHandle())
127   Возвращает NAME_None
130 Объявляет — const TSharedPtr<IPropertyHandle> NameHandle = InGoalHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FIKRigGoal, Name));
131 Если (!NameHandle.IsValid() || !NameHandle->IsValidHandle())
133   Возвращает NAME_None
136 Объявляет — FName GoalName;
137 Вызывает NameHandle->GetValue(GoalName)
138 Возвращает GoalName
```

<a id="sym-70214"></a>

## FIKRigGoalLayout::GetName

Plugins/Animation/IKRig/Source/IKRigDeveloper/Private/AnimGraphNode_IKRig.cpp, строка 141 · function

```
FName FIKRigGoalLayout::GetName() const
```

Возвращает результат GetGoalName с аргументами GoalPropHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–144

```
143 Возвращает GetGoalName(GoalPropHandle)
```

<a id="sym-70215"></a>

## FIKRigGoalLayout::GetTransformSource

Plugins/Animation/IKRig/Source/IKRigDeveloper/Private/AnimGraphNode_IKRig.cpp, строка 146 · function

```
EIKRigGoalTransformSource FIKRigGoalLayout::GetTransformSource() const
```

AST · строки 146–162

```
148 Если (!GoalPropHandle->IsValidHandle())
150   Возвращает EIKRigGoalTransformSource::Manual
153 Объявляет — const TSharedPtr<IPropertyHandle> TransformSourceHandle = GoalPropHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FIKRigGoal, TransformSource));
154 Если (!TransformSourceHandle->IsValidHandle())
156   Возвращает EIKRigGoalTransformSource::Manual
159 Объявляет — uint8 Source;
160 Вызывает TransformSourceHandle->GetValue(Source)
161 Возвращает static_cast<EIKRigGoalTransformSource>(Source)
```

<a id="sym-70216"></a>

## FIKRigGoalLayout::GetBoneNameHandle

Plugins/Animation/IKRig/Source/IKRigDeveloper/Private/AnimGraphNode_IKRig.cpp, строка 164 · function

```
TSharedPtr<IPropertyHandle> FIKRigGoalLayout::GetBoneNameHandle() const
```

AST · строки 164–178

```
166 Если (!GoalPropHandle->IsValidHandle())
168   Возвращает nullptr
171 Объявляет — const TSharedPtr<IPropertyHandle> SourceBoneHandle = GoalPropHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FIKRigGoal, SourceBone));
172 Если (!SourceBoneHandle->IsValidHandle())
174   Возвращает nullptr
177 Возвращает SourceBoneHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FBoneReference, BoneName))
```

<a id="sym-70217"></a>

## FIKRigGoalLayout::OnBoneSelectionChanged

Plugins/Animation/IKRig/Source/IKRigDeveloper/Private/AnimGraphNode_IKRig.cpp, строка 180 · function

```
void FIKRigGoalLayout::OnBoneSelectionChanged(FName Name) const
```

AST · строки 180–187

```
182 Объявляет — const TSharedPtr<IPropertyHandle> BoneNameProperty = GetBoneNameHandle();
183 Если (BoneNameProperty.IsValid() && BoneNameProperty->IsValidHandle())
185   Вызывает BoneNameProperty->SetValue(Name)
```

<a id="sym-70218"></a>

## FIKRigGoalLayout::GetSelectedBone

Plugins/Animation/IKRig/Source/IKRigDeveloper/Private/AnimGraphNode_IKRig.cpp, строка 189 · function

```
FName FIKRigGoalLayout::GetSelectedBone(bool & bMultipleValues) const
```

AST · строки 189–202

```
191 Объявляет — const TSharedPtr<IPropertyHandle> BoneNameProperty = GetBoneNameHandle();
192 Если (!BoneNameProperty.IsValid() || !BoneNameProperty->IsValidHandle())
194   Возвращает NAME_None
197 Объявляет — FString OutName;
198 Объявляет — const FPropertyAccess::Result Result = BoneNameProperty->GetValueAsFormattedString(OutName);
199 Записывает в bMultipleValues значение (Result == FPropertyAccess::MultipleValues)
201 Возвращает FName(*OutName)
```

<a id="sym-70219"></a>

## FIKRigGoalLayout::GetReferenceSkeleton

Plugins/Animation/IKRig/Source/IKRigDeveloper/Private/AnimGraphNode_IKRig.cpp, строка 204 · function

```
const struct FReferenceSkeleton & FIKRigGoalLayout::GetReferenceSkeleton() const
```

Границы Ctags · строки 204–247

```
206 Объявляет — static const FReferenceSkeleton DummySkeleton;
208 Если (!GoalPropHandle->IsValidHandle())
210   Возвращает DummySkeleton
213 Объявляет — const TSharedPtr<IPropertyHandle> SourceBoneHandle = GoalPropHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FIKRigGoal, SourceBone));
214 Если (!SourceBoneHandle->IsValidHandle())
216   Возвращает DummySkeleton
219 Объявляет — TArray<UObject*> Objects;
220 Вызывает SourceBoneHandle->GetOuterObjects(Objects)
222 Объявляет — USkeleton* TargetSkeleton = nullptr;
224 Объявляет — auto FindSkeletonForObject = [&TargetSkeleton](UObject* InObject) { for( ; InObject; InObject = InObject->GetOuter()) { if (UAnimGraphNode_Base* AnimGraphNode = Cast<UAnimGraphNode_Base>(InObject)) { TargetSkeleton = AnimGraphNode->GetAnimBlueprint()->TargetSkeleton; break; } } return TargetSkeleton != nullptr; };
238 Перебор — for (UObject* Object : Objects)
240   Если (FindSkeletonForObject(Object))
242     Выходит из ближайшего цикла или switch — break;
246 Возвращает TargetSkeleton ? TargetSkeleton->GetReferenceSkeleton() : DummySkeleton
```

<a id="sym-70220"></a>

## FIKRigGoalLayout::GetReferenceSkeleton::__anonb3afcaa20102

Plugins/Animation/IKRig/Source/IKRigDeveloper/Private/AnimGraphNode_IKRig.cpp, строка 225 · function

```
FIKRigGoalLayout::GetReferenceSkeleton::__anonb3afcaa20102(UObject* InObject)
```

Лямбда AST · строки 225–236

```
224 Захват лямбды — [&TargetSkeleton]
226 Цикл — for( ; InObject; InObject = InObject->GetOuter())
228   Если (UAnimGraphNode_Base* AnimGraphNode = Cast<UAnimGraphNode_Base>(InObject))
230     Записывает в TargetSkeleton значение AnimGraphNode->GetAnimBlueprint()->TargetSkeleton
231     Выходит из ближайшего цикла или switch — break;
235 Возвращает TargetSkeleton != nullptr
```

<a id="sym-70221"></a>

## FIKRigGoalArrayLayout::GenerateChildContent

Plugins/Animation/IKRig/Source/IKRigDeveloper/Private/AnimGraphNode_IKRig.cpp, строка 252 · function

```
void FIKRigGoalArrayLayout::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 252–298

```
254 Если (NodePropHandle.IsValid())
256   Объявляет — const UObject* Object = nullptr;
257   Объявляет — const TSharedPtr<IPropertyHandle> RigDefAssetHandle = NodePropHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNode_IKRig, RigDefinitionAsset));
258   Если (RigDefAssetHandle->GetValue(Object) == FPropertyAccess::Fail || Object == nullptr)
260     Завершает вызов без значения
263   Объявляет — const UIKRigDefinition* IKRigDefinition = CastChecked<const UIKRigDefinition>(Object);
264   Если (!IKRigDefinition)
266     Завершает вызов без значения
269   Объявляет — const TSharedPtr<IPropertyHandle> GoalsHandle = NodePropHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNode_IKRig, Goals));
270   Объявляет — const TArray<UIKRigEffectorGoal*>& AssetGoals = IKRigDefinition->GetGoalArray();
273   Объявляет — uint32 NumGoals = 0;
274   Вызывает GoalsHandle->GetNumChildren(NumGoals)
275   Цикл — for (uint32 Index = 0; Index < NumGoals; Index++)
277     Объявляет — TSharedPtr<IPropertyHandle> GoalHandle = GoalsHandle->GetChildHandle(Index);
278     Если (GoalHandle.IsValid())
280       Объявляет — const int32 AssetGoalIndex = AssetGoals.IndexOfByPredicate([&GoalHandle](const UIKRigEffectorGoal* InAssetGoal) { return FIKRigGoalLayout::GetGoalName(GoalHandle) == InAssetGoal->GoalName; });
285       Если (AssetGoalIndex != INDEX_NONE)
287         Объявляет — const UIKRigEffectorGoal* AssetGoal = AssetGoals[AssetGoalIndex];
288         Если (AssetGoal->bExposePosition || AssetGoal->bExposeRotation)
290           Объявляет — TSharedRef<FIKRigGoalLayout> ControlRigArgumentLayout = MakeShareable( new FIKRigGoalLayout(GoalHandle, AssetGoal->bExposePosition, AssetGoal->bExposeRotation));
292           Вызывает ChildrenBuilder.AddCustomBuilder(ControlRigArgumentLayout)
```

<a id="sym-70222"></a>

## FIKRigGoalArrayLayout::GenerateChildContent::__anonb3afcaa20202

Plugins/Animation/IKRig/Source/IKRigDeveloper/Private/AnimGraphNode_IKRig.cpp, строка 281 · function

```
FIKRigGoalArrayLayout::GenerateChildContent::__anonb3afcaa20202(const UIKRigEffectorGoal* InAssetGoal)
```

Лямбда AST · строки 281–283

```
280 Захват лямбды — [&GoalHandle]
282 Возвращает FIKRigGoalLayout::GetGoalName(GoalHandle) == InAssetGoal->GoalName
```

<a id="sym-70223"></a>

## UAnimGraphNode_IKRig::~UAnimGraphNode_IKRig

Plugins/Animation/IKRig/Source/IKRigDeveloper/Private/AnimGraphNode_IKRig.cpp, строка 300 · function

```
UAnimGraphNode_IKRig::~UAnimGraphNode_IKRig()
```

AST · строки 300–307

```
302 Если (OnAssetPropertyChangedHandle.IsValid())
304   Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Remove(OnAssetPropertyChangedHandle)
305   Вызывает OnAssetPropertyChangedHandle.Reset()
```

<a id="sym-70224"></a>

## UAnimGraphNode_IKRig::Serialize

Plugins/Animation/IKRig/Source/IKRigDeveloper/Private/AnimGraphNode_IKRig.cpp, строка 309 · function

```
void UAnimGraphNode_IKRig::Serialize(FArchive & Ar)
```

AST · строки 309–325

```
312 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
313 Если (Ar.IsLoading())
315   Объявляет — const int32 CustomVersion = Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID);
316   Если (CustomVersion < FFortniteMainBranchObjectVersion::ChangeDefaultAlphaBlendType)
320     Записывает в Node.AlphaBoolBlend.BlendOption значение EAlphaBlendOption::Linear
324 Вызывает Super::Serialize(Ar)
```

<a id="sym-70225"></a>

## UAnimGraphNode_IKRig::Draw

Plugins/Animation/IKRig/Source/IKRigDeveloper/Private/AnimGraphNode_IKRig.cpp, строка 327 · function

```
void UAnimGraphNode_IKRig::Draw(FPrimitiveDrawInterface * PDI,USkeletalMeshComponent * PreviewSkelMeshComp) const
```

AST · строки 327–336

```
329 Если (PreviewSkelMeshComp)
331   Если (FAnimNode_IKRig* ActiveNode = GetActiveInstanceNode<FAnimNode_IKRig>(PreviewSkelMeshComp->GetAnimInstance()))
333     Вызывает ActiveNode->ConditionalDebugDraw(PDI, PreviewSkelMeshComp)
```

<a id="sym-70226"></a>

## UAnimGraphNode_IKRig::GetNodeTitle

Plugins/Animation/IKRig/Source/IKRigDeveloper/Private/AnimGraphNode_IKRig.cpp, строка 338 · function

```
FText UAnimGraphNode_IKRig::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNode_IKRig_Title", "IK Rig". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 338–341

```
340 Возвращает LOCTEXT("AnimGraphNode_IKRig_Title", "IK Rig")
```

<a id="sym-70227"></a>

## UAnimGraphNode_IKRig::CopyNodeDataToPreviewNode

Plugins/Animation/IKRig/Source/IKRigDeveloper/Private/AnimGraphNode_IKRig.cpp, строка 343 · function

```
void UAnimGraphNode_IKRig::CopyNodeDataToPreviewNode(FAnimNode_Base * InPreviewNode)
```

AST · строки 343–346

```
345 Объявляет — FAnimNode_IKRig* IKRigNode = static_cast<FAnimNode_IKRig*>(InPreviewNode);
```

<a id="sym-70228"></a>

## UAnimGraphNode_IKRig::ValidateAnimNodeDuringCompilation

Plugins/Animation/IKRig/Source/IKRigDeveloper/Private/AnimGraphNode_IKRig.cpp, строка 348 · function

```
void UAnimGraphNode_IKRig::ValidateAnimNodeDuringCompilation(USkeleton * ForSkeleton,FCompilerResultsLog & MessageLog)
```

AST · строки 348–356

```
350 Вызывает Super::ValidateAnimNodeDuringCompilation(ForSkeleton, MessageLog)
352 Если (!IsValid(Node.RigDefinitionAsset))
354   Вызывает MessageLog.Warning(*LOCTEXT("NoRigDefinitionAsset", "@@ - Please select a Rig Definition Asset.").ToString(), this)
```

<a id="sym-70229"></a>

## UAnimGraphNode_IKRig::GetJumpTargetForDoubleClick

Plugins/Animation/IKRig/Source/IKRigDeveloper/Private/AnimGraphNode_IKRig.cpp, строка 358 · function

```
UObject * UAnimGraphNode_IKRig::GetJumpTargetForDoubleClick() const
```

AST · строки 358–361

```
360 Возвращает Node.RigDefinitionAsset
```

<a id="sym-70230"></a>

## UAnimGraphNode_IKRig::PostEditChangeProperty

Plugins/Animation/IKRig/Source/IKRigDeveloper/Private/AnimGraphNode_IKRig.cpp, строка 363 · function

```
void UAnimGraphNode_IKRig::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 363–437

```
365 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
367 Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_IKRig, RigDefinitionAsset))
369   Вызывает Node.Goals.Empty()
370   Если (IsValid(Node.RigDefinitionAsset))
373     Объявляет — const TArray<UIKRigEffectorGoal*>& AssetGoals = Node.RigDefinitionAsset->GetGoalArray();
374     Перебор — for (const UIKRigEffectorGoal* AssetGoal: AssetGoals)
376       Объявляет — const int32 GoalIndex = Node.Goals.Emplace(AssetGoal->GoalName, AssetGoal->BoneName);
377       Вызывает SetupGoal(AssetGoal, Node.Goals[GoalIndex])
380     Вызывает BindPropertyChanges()
382   Вызывает ReconstructNode()
383   Завершает вызов без значения
386 Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_IKRig, Goals))
388   Вызывает ReconstructNode()
389   Завершает вызов без значения
392 Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_IKRig, AlphaInputType))
394   Объявляет — FScopedTransaction Transaction(LOCTEXT("ChangeAlphaInputType", "Change Alpha Input Type"));
395   Вызывает Modify()
398   Цикл — for (int32 PinIndex = 0; PinIndex < Pins.Num(); ++PinIndex)
400     Объявляет — UEdGraphPin* Pin = Pins[PinIndex];
401     Если (Pin->PinName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_IKRig, Alpha))
403       Если (Node.AlphaInputType != EAnimAlphaInputType::Float)
405         Вызывает Pin->BreakAllPinLinks()
406         Вызывает RemoveBindings(Pin->PinName)
409     Иначе
409       Если (Pin->PinName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_IKRig, bAlphaBoolEnabled))
411         Если (Node.AlphaInputType != EAnimAlphaInputType::Bool)
413           Вызывает Pin->BreakAllPinLinks()
414           Вызывает RemoveBindings(Pin->PinName)
417       Иначе
417         Если (Pin->PinName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_IKRig, AlphaCurveName))
419           Если (Node.AlphaInputType != EAnimAlphaInputType::Curve)
421             Вызывает Pin->BreakAllPinLinks()
422             Вызывает RemoveBindings(Pin->PinName)
427   Вызывает ReconstructNode()
430 Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FIKRigGoal, TransformSource))
432   Вызывает ReconstructNode()
433   Завершает вызов без значения
436 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-70231"></a>

## GetGoalSubPropertyPinPrettyName

Plugins/Animation/IKRig/Source/IKRigDeveloper/Private/AnimGraphNode_IKRig.cpp, строка 439 · function

```
FName GetGoalSubPropertyPinPrettyName(const FName & InGoalName,const FName & InPropertyName)
```

AST · строки 439–442

```
441 Возвращает *FString::Printf(TEXT("%s_%s"), *InGoalName.ToString(), *InPropertyName.ToString())
```

<a id="sym-70232"></a>

## GetGoalSubPropertyPinName

Plugins/Animation/IKRig/Source/IKRigDeveloper/Private/AnimGraphNode_IKRig.cpp, строка 444 · function

```
FName GetGoalSubPropertyPinName(const FName & InGoalName,const FName & InPropertyName)
```

AST · строки 444–447

```
446 Возвращает *FString::Printf(TEXT("%s_%s"), *InPropertyName.ToString(), *InGoalName.ToString())
```

<a id="sym-70233"></a>

## UAnimGraphNode_IKRig::CreateCustomPins

Plugins/Animation/IKRig/Source/IKRigDeveloper/Private/AnimGraphNode_IKRig.cpp, строка 449 · function

```
void UAnimGraphNode_IKRig::CreateCustomPins(TArray<UEdGraphPin * > * InOldPins)
```

AST · строки 449–465

```
451 Если (!IsValid(Node.RigDefinitionAsset))
453   Завершает вызов без значения
457 Если (Node.RigDefinitionAsset->HasAllFlags(RF_NeedPostLoad))
459   Вызывает CreateCustomPinsFromUnloadedAsset(InOldPins)
460   Завершает вызов без значения
464 Вызывает CreateCustomPinsFromValidAsset()
```

<a id="sym-70234"></a>

## UAnimGraphNode_IKRig::SetPinDefaultValue

Plugins/Animation/IKRig/Source/IKRigDeveloper/Private/AnimGraphNode_IKRig.cpp, строка 467 · function

```
void UAnimGraphNode_IKRig::SetPinDefaultValue(UEdGraphPin * InPin,const FName & InPropertyName)
```

AST · строки 467–519

```
469 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/IKRig"))
472 Объявляет — static FIKRigGoal DefaultGoal;
473 Объявляет — static const TSharedPtr<FStructOnScope> StructOnScope = MakeShareable(new FStructOnScope(FIKRigGoal::StaticStruct(), (uint8*)&DefaultGoal));
481 Объявляет — auto GetDefaultValue = [](const FProperty* InProperty) { const uint8* Memory = InProperty->ContainerPtrToValuePtr<uint8>(StructOnScope->GetStructMemory()); if (Memory) { if (const FStructProperty* StructProp = CastField<FStructProperty>(InProperty)) { if (StructProp->Struct == TBaseStructure<FVector>::Get()) { const FVector& Vector = *(FVector*)Memory; return FString::Printf(TEXT("%3.3f,%3.3f,%3.3f"), Vector.X, Vector.Y, Vector.Z); } if (StructProp->Struct == TBaseStructure<FRotator>::Get()) { const FRotator& Rotator = *(FRotator*)Memory; return FString::Printf(TEXT("%3.3f,%3.3f,%3.3f"), Rotator.Pitch, Rotator.Yaw, Rotator.Roll); } } } // fallback to default behaviour FString DefaultValue; InProperty->ExportTextItem_Direct(DefaultValue, Memory, nullptr, nullptr, PPF_None); return DefaultValue; };
509 Объявляет — const UAnimationGraphSchema* AnimGraphDefaultSchema = GetDefault<UAnimationGraphSchema>();
510 Вызывает AnimGraphDefaultSchema->SetPinAutogeneratedDefaultValueBasedOnType(InPin)
511 Если (const FProperty* Property = FIKRigGoal::StaticStruct()->FindPropertyByName(InPropertyName))
513   Объявляет — const FString DefaultValue = GetDefaultValue(Property);
514   Если (!DefaultValue.IsEmpty())
516     Вызывает AnimGraphDefaultSchema->TrySetDefaultValue(*InPin, DefaultValue)
```

<a id="sym-70235"></a>

## UAnimGraphNode_IKRig::SetPinDefaultValue::__anonb3afcaa20302

Plugins/Animation/IKRig/Source/IKRigDeveloper/Private/AnimGraphNode_IKRig.cpp, строка 482 · function

```
UAnimGraphNode_IKRig::SetPinDefaultValue::__anonb3afcaa20302(const FProperty* InProperty)
```

Лямбда AST · строки 482–506

```
481 Захват лямбды — []
483 Объявляет — const uint8* Memory = InProperty->ContainerPtrToValuePtr<uint8>(StructOnScope->GetStructMemory());
484 Если (Memory)
486   Если (const FStructProperty* StructProp = CastField<FStructProperty>(InProperty))
488     Если (StructProp->Struct == TBaseStructure<FVector>::Get())
490       Объявляет — const FVector& Vector = *(FVector*)Memory;
491       Возвращает FString::Printf(TEXT("%3.3f,%3.3f,%3.3f"), Vector.X, Vector.Y, Vector.Z)
494     Если (StructProp->Struct == TBaseStructure<FRotator>::Get())
496       Объявляет — const FRotator& Rotator = *(FRotator*)Memory;
497       Возвращает FString::Printf(TEXT("%3.3f,%3.3f,%3.3f"), Rotator.Pitch, Rotator.Yaw, Rotator.Roll)
503 Объявляет — FString DefaultValue;
504 Вызывает InProperty->ExportTextItem_Direct(DefaultValue, Memory, nullptr, nullptr, PPF_None)
505 Возвращает DefaultValue
```

<a id="sym-70236"></a>

## UAnimGraphNode_IKRig::CreateCustomPinsFromUnloadedAsset

Plugins/Animation/IKRig/Source/IKRigDeveloper/Private/AnimGraphNode_IKRig.cpp, строка 521 · function

```
void UAnimGraphNode_IKRig::CreateCustomPinsFromUnloadedAsset(TArray<UEdGraphPin * > * InOldPins)
```

AST · строки 521–573

```
524 Объявляет — auto RecreateGoalPin = [this](const UEdGraphPin* InOldPin) { // pin's name is based on the property name within the FIKRigGoal structure + the index within the Goals array
		const FName PropertyName = InOldPin->GetFName();
		
		UEdGraphPin* NewPin = CreatePin(EEdGraphPinDirection::EGPD_Input, InOldPin->PinType, PropertyName);

		// pin's pretty name is the "GoalName_InPropertyName" NewPin->PinFriendlyName = InOldPin->PinFriendlyName; // default value SetPinDefaultValue(NewPin, PropertyName); };
539 Объявляет — auto bNeedsCreation = [&](const UEdGraphPin* InOldPin) { // in our case, custom pins are all inputs if (InOldPin->Direction != EEdGraphPinDirection::EGPD_Input) { return false; } // do not rebuild sub pins as they will be treated after in UK2Node::RestoreSplitPins if (InOldPin->ParentPin && InOldPin->ParentPin->bHidden) { return false; } // look for old pin's name-type into current pins. At this stage, the default pins have already been created const int32 PinIndex = Pins.IndexOfByPredicate([&](const UEdGraphPin* Pin) { return Pin->GetFName() == InOldPin->GetFName() && Pin->PinType == InOldPin->PinType; }); return PinIndex == INDEX_NONE; };
563 Если (InOldPins)
565   Перебор — for (const UEdGraphPin* OldPin : *InOldPins)
567     Если (bNeedsCreation(OldPin))
569       Вызывает RecreateGoalPin(OldPin)
```

<a id="sym-70237"></a>

## UAnimGraphNode_IKRig::CreateCustomPinsFromUnloadedAsset::__anonb3afcaa20402

Plugins/Animation/IKRig/Source/IKRigDeveloper/Private/AnimGraphNode_IKRig.cpp, строка 525 · function

```
UAnimGraphNode_IKRig::CreateCustomPinsFromUnloadedAsset::__anonb3afcaa20402(const UEdGraphPin* InOldPin)
```

Лямбда AST · строки 525–536

```
524 Захват лямбды — [this]
527 Объявляет — const FName PropertyName = InOldPin->GetFName();
529 Объявляет — UEdGraphPin* NewPin = CreatePin(EEdGraphPinDirection::EGPD_Input, InOldPin->PinType, PropertyName);
532 Записывает в NewPin->PinFriendlyName значение InOldPin->PinFriendlyName
535 Вызывает SetPinDefaultValue(NewPin, PropertyName)
```

<a id="sym-70238"></a>

## UAnimGraphNode_IKRig::CreateCustomPinsFromUnloadedAsset::__anonb3afcaa20502

Plugins/Animation/IKRig/Source/IKRigDeveloper/Private/AnimGraphNode_IKRig.cpp, строка 540 · function

```
UAnimGraphNode_IKRig::CreateCustomPinsFromUnloadedAsset::__anonb3afcaa20502(const UEdGraphPin* InOldPin)
```

Лямбда AST · строки 540–560

```
539 Захват лямбды — [&]
542 Если (InOldPin->Direction != EEdGraphPinDirection::EGPD_Input)
544   Возвращает false
548 Если (InOldPin->ParentPin && InOldPin->ParentPin->bHidden)
550   Возвращает false
554 Объявляет — const int32 PinIndex = Pins.IndexOfByPredicate([&](const UEdGraphPin* Pin) { return Pin->GetFName() == InOldPin->GetFName() && Pin->PinType == InOldPin->PinType; });
559 Возвращает PinIndex == INDEX_NONE
```

<a id="sym-70239"></a>

## UAnimGraphNode_IKRig::CreateCustomPinsFromUnloadedAsset::__anonb3afcaa20502::__anonb3afcaa20602

Plugins/Animation/IKRig/Source/IKRigDeveloper/Private/AnimGraphNode_IKRig.cpp, строка 555 · function

```
UAnimGraphNode_IKRig::CreateCustomPinsFromUnloadedAsset::__anonb3afcaa20502::__anonb3afcaa20602(const UEdGraphPin* Pin)
```

Лямбда AST · строки 555–557

```
554 Захват лямбды — [&]
556 Возвращает Pin->GetFName() == InOldPin->GetFName() && Pin->PinType == InOldPin->PinType
```

<a id="sym-70240"></a>

## UAnimGraphNode_IKRig::CreateCustomPinsFromValidAsset

Plugins/Animation/IKRig/Source/IKRigDeveloper/Private/AnimGraphNode_IKRig.cpp, строка 575 · function

```
void UAnimGraphNode_IKRig::CreateCustomPinsFromValidAsset()
```

AST · строки 575–662

```
578 Объявляет — auto CreateGoalPin = [this]( const uint32 InGoalIndex, const FName& InPropertyName, const FEdGraphPinType InPinType) { const FName& GoalName = Node.Goals[InGoalIndex].Name; UEdGraphPin* NewPin = CreatePin(EEdGraphPinDirection::EGPD_Input, InPinType, GetGoalSubPropertyPinName(GoalName, InPropertyName)); // pin's pretty name is the "GoalName_InPropertyName" NewPin->PinFriendlyName = FText::FromName(GetGoalSubPropertyPinPrettyName(GoalName, InPropertyName)); // default value SetPinDefaultValue(NewPin, InPropertyName); };
593 Объявляет — static const FName PC_Struct(TEXT("struct"));
596 Объявляет — static FEdGraphPinType PositionPinType;
597 Записывает в PositionPinType.PinCategory значение PC_Struct
598 Записывает в PositionPinType.PinSubCategoryObject значение TBaseStructure<FVector>::Get()
601 Объявляет — static FEdGraphPinType RotationPinType;
602 Записывает в RotationPinType.PinCategory значение PC_Struct
603 Записывает в RotationPinType.PinSubCategoryObject значение TBaseStructure<FRotator>::Get()
606 Объявляет — static const FName PC_Real(TEXT("real"));
607 Объявляет — static const FName PC_Float(TEXT("float"));
608 Объявляет — static const FName PC_Double(TEXT("double"));
609 Объявляет — static FEdGraphPinType AlphaPinType;
610 Записывает в AlphaPinType.PinCategory значение PC_Real
611 Записывает в AlphaPinType.PinSubCategory значение PC_Double
614 Объявляет — const TArray<UIKRigEffectorGoal*>& AssetGoals = Node.RigDefinitionAsset->GetGoalArray();
615 Объявляет — const TArray<FIKRigGoal>& Goals = Node.Goals;
616 Цикл — for (int32 GoalIndex = 0; GoalIndex < Goals.Num(); GoalIndex++)
618   Объявляет — const FIKRigGoal& Goal = Node.Goals[GoalIndex];
620   Объявляет — const int32 AssetGoalIndex = AssetGoals.IndexOfByPredicate([&Goal](const UIKRigEffectorGoal* InAssetGoal) { return Goal.Name == InAssetGoal->GoalName; });
625   Если (AssetGoalIndex == INDEX_NONE)
627     Переходит к следующей итерации — continue;
630   Объявляет — const UIKRigEffectorGoal* AssetGoal = AssetGoals[AssetGoalIndex];
631   Если (Goal.TransformSource == EIKRigGoalTransformSource::Manual)
634     Если (AssetGoal->bExposePosition)
636       Вызывает CreateGoalPin(GoalIndex, GET_MEMBER_NAME_CHECKED(FIKRigGoal, Position), PositionPinType)
637       Вызывает CreateGoalPin(GoalIndex, GET_MEMBER_NAME_CHECKED(FIKRigGoal, PositionAlpha), AlphaPinType)
641     Если (AssetGoal->bExposeRotation)
643       Вызывает CreateGoalPin(GoalIndex, GET_MEMBER_NAME_CHECKED(FIKRigGoal, Rotation), RotationPinType)
644       Вызывает CreateGoalPin(GoalIndex, GET_MEMBER_NAME_CHECKED(FIKRigGoal, RotationAlpha), AlphaPinType)
647   Иначе
647     Если (Goal.TransformSource == EIKRigGoalTransformSource::Bone)
650       Если (AssetGoal->bExposePosition)
652         Вызывает CreateGoalPin(GoalIndex, GET_MEMBER_NAME_CHECKED(FIKRigGoal, PositionAlpha), AlphaPinType)
656       Если (AssetGoal->bExposeRotation)
658         Вызывает CreateGoalPin(GoalIndex, GET_MEMBER_NAME_CHECKED(FIKRigGoal, RotationAlpha), AlphaPinType)
```

<a id="sym-70241"></a>

## UAnimGraphNode_IKRig::CreateCustomPinsFromValidAsset::__anonb3afcaa20702

Plugins/Animation/IKRig/Source/IKRigDeveloper/Private/AnimGraphNode_IKRig.cpp, строка 581 · function

```
UAnimGraphNode_IKRig::CreateCustomPinsFromValidAsset::__anonb3afcaa20702( const uint32 InGoalIndex, const FName& InPropertyName, const FEdGraphPinType InPinType)
```

Лямбда AST · строки 581–591

```
578 Захват лямбды — [this]
582 Объявляет — const FName& GoalName = Node.Goals[InGoalIndex].Name;
584 Объявляет — UEdGraphPin* NewPin = CreatePin(EEdGraphPinDirection::EGPD_Input, InPinType, GetGoalSubPropertyPinName(GoalName, InPropertyName));
587 Записывает в NewPin->PinFriendlyName значение FText::FromName(GetGoalSubPropertyPinPrettyName(GoalName, InPropertyName))
590 Вызывает SetPinDefaultValue(NewPin, InPropertyName)
```

<a id="sym-70242"></a>

## UAnimGraphNode_IKRig::CreateCustomPinsFromValidAsset::__anonb3afcaa20802

Plugins/Animation/IKRig/Source/IKRigDeveloper/Private/AnimGraphNode_IKRig.cpp, строка 621 · function

```
UAnimGraphNode_IKRig::CreateCustomPinsFromValidAsset::__anonb3afcaa20802(const UIKRigEffectorGoal* InAssetGoal)
```

Лямбда AST · строки 621–623

```
620 Захват лямбды — [&Goal]
622 Возвращает Goal.Name == InAssetGoal->GoalName
```

<a id="sym-70243"></a>

## UAnimGraphNode_IKRig::PostLoad

Plugins/Animation/IKRig/Source/IKRigDeveloper/Private/AnimGraphNode_IKRig.cpp, строка 664 · function

```
void UAnimGraphNode_IKRig::PostLoad()
```

AST · строки 664–692

```
666 Вызывает Super::PostLoad()
669 Если (IsValid(Node.RigDefinitionAsset))
672   Объявляет — const TArray<UIKRigEffectorGoal*>& AssetGoals = Node.RigDefinitionAsset->GetGoalArray();
674   Объявляет — const int32 NumAssetGoals = AssetGoals.Num();
675   Объявляет — const int32 NumNodeGoals = Node.Goals.Num();
676   Если (NumAssetGoals == NumNodeGoals)
678     Цикл — for (int32 Index = 0; Index < NumNodeGoals; Index++)
680       Объявляет — FName& GoalName = Node.Goals[Index].Name;
681       Если (GoalName.IsNone())
683         Записывает в GoalName значение AssetGoals[Index]->GoalName
685       Вызывает SetupGoal(AssetGoals[Index], Node.Goals[Index])
690   Вызывает BindPropertyChanges()
```

<a id="sym-70244"></a>

## UAnimGraphNode_IKRig::PostEditUndo

Plugins/Animation/IKRig/Source/IKRigDeveloper/Private/AnimGraphNode_IKRig.cpp, строка 694 · function

```
void UAnimGraphNode_IKRig::PostEditUndo()
```

AST · строки 694–699

```
696 Вызывает Super::PostEditUndo()
698 Вызывает UpdateGoalsFromAsset()
```

<a id="sym-70245"></a>

## UAnimGraphNode_IKRig::CustomizeDetails

Plugins/Animation/IKRig/Source/IKRigDeveloper/Private/AnimGraphNode_IKRig.cpp, строка 701 · function

```
void UAnimGraphNode_IKRig::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 701–763

```
703 Вызывает Super::CustomizeDetails(DetailBuilder)
706 Если (DetailBuilder.GetSelectedObjects().Num() > 1)
708   Завершает вызов без значения
712 Объявляет — const TSharedRef<IPropertyHandle> NodePropHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UAnimGraphNode_IKRig, Node), GetClass());
713 Если (NodePropHandle->IsValidHandle())
715   Объявляет — TSharedRef<FIKRigGoalArrayLayout> InputArgumentGroup = MakeShareable(new FIKRigGoalArrayLayout(NodePropHandle));
717   Объявляет — IDetailCategoryBuilder& GoalsCategoryBuilder = DetailBuilder.EditCategory(GET_MEMBER_NAME_CHECKED(FAnimNode_IKRig, Goals));
718   Вызывает GoalsCategoryBuilder.AddCustomBuilder(InputArgumentGroup)
721 Вызывает DetailBuilder.HideCategory("Goal")
724 Объявляет — const FSimpleDelegate OnValueChanged = FSimpleDelegate::CreateLambda([&DetailBuilder]() { DetailBuilder.ForceRefreshDetails(); });
729 Объявляет — const TSharedRef<IPropertyHandle> AssetHandle = DetailBuilder.GetProperty(TEXT("Node.RigDefinitionAsset"), GetClass());
730 Если (AssetHandle->IsValidHandle())
732   Вызывает AssetHandle->SetOnPropertyValueChanged(OnValueChanged)
735 Объявляет — const TSharedRef<IPropertyHandle> GoalHandle = DetailBuilder.GetProperty(TEXT("Node.Goals"), GetClass());
736 Если (AssetHandle->IsValidHandle())
738   Вызывает GoalHandle->SetOnChildPropertyValueChanged(OnValueChanged)
742 Если (Node.AlphaInputType != EAnimAlphaInputType::Bool)
744   Вызывает DetailBuilder.HideProperty(NodePropHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNode_IKRig, bAlphaBoolEnabled)))
745   Вызывает DetailBuilder.HideProperty(NodePropHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNode_IKRig, AlphaBoolBlend)))
748 Если (Node.AlphaInputType != EAnimAlphaInputType::Float)
750   Вызывает DetailBuilder.HideProperty(NodePropHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNode_IKRig, Alpha)))
751   Вызывает DetailBuilder.HideProperty(NodePropHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNode_IKRig, AlphaScaleBias)))
754 Если (Node.AlphaInputType != EAnimAlphaInputType::Curve)
756   Вызывает DetailBuilder.HideProperty(NodePropHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNode_IKRig, AlphaCurveName)))
759 Если (Node.AlphaInputType != EAnimAlphaInputType::Float && (Node.AlphaInputType != EAnimAlphaInputType::Curve))
761   Вызывает DetailBuilder.HideProperty(NodePropHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNode_IKRig, AlphaScaleBiasClamp)))
```

<a id="sym-70246"></a>

## UAnimGraphNode_IKRig::CustomizeDetails::__anonb3afcaa20902

Plugins/Animation/IKRig/Source/IKRigDeveloper/Private/AnimGraphNode_IKRig.cpp, строка 725 · function

```
UAnimGraphNode_IKRig::CustomizeDetails::__anonb3afcaa20902()
```

Лямбда AST · строки 725–727

```
724 Захват лямбды — [&DetailBuilder]
726 Вызывает DetailBuilder.ForceRefreshDetails()
```

<a id="sym-70247"></a>

## UAnimGraphNode_IKRig::CustomizePinData

Plugins/Animation/IKRig/Source/IKRigDeveloper/Private/AnimGraphNode_IKRig.cpp, строка 765 · function

```
void UAnimGraphNode_IKRig::CustomizePinData(UEdGraphPin * Pin,FName SourcePropertyName,int32 ArrayIndex) const
```

AST · строки 765–793

```
767 Вызывает Super::CustomizePinData(Pin, SourcePropertyName, ArrayIndex)
769 Если (Pin->PinName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_IKRig, Alpha))
771   Записывает в Pin->bHidden значение (Node.AlphaInputType != EAnimAlphaInputType::Float)
773   Если (!Pin->bHidden)
775     Записывает в Pin->PinFriendlyName значение Node.AlphaScaleBias.GetFriendlyName(Node.AlphaScaleBiasClamp.GetFriendlyName(Pin->PinFriendlyName))
779 Если (Pin->PinName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_IKRig, bAlphaBoolEnabled))
781   Записывает в Pin->bHidden значение (Node.AlphaInputType != EAnimAlphaInputType::Bool)
784 Если (Pin->PinName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_IKRig, AlphaCurveName))
786   Записывает в Pin->bHidden значение (Node.AlphaInputType != EAnimAlphaInputType::Curve)
788   Если (!Pin->bHidden)
790     Записывает в Pin->PinFriendlyName значение Node.AlphaScaleBiasClamp.GetFriendlyName(Pin->PinFriendlyName)
```

<a id="sym-70248"></a>

## UAnimGraphNode_IKRig::BindPropertyChanges

Plugins/Animation/IKRig/Source/IKRigDeveloper/Private/AnimGraphNode_IKRig.cpp, строка 795 · function

```
void UAnimGraphNode_IKRig::BindPropertyChanges()
```

AST · строки 795–811

```
797 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/IKRig"))
800 Если (OnAssetPropertyChangedHandle.IsValid())
802   Завершает вызов без значения
806 Операция — using FPropertyChangedDelegate = FCoreUObjectDelegates::FOnObjectPropertyChanged::FDelegate;
807 Объявляет — const FPropertyChangedDelegate OnPropertyChangedDelegate = FPropertyChangedDelegate::CreateUObject(this, &UAnimGraphNode_IKRig::OnPropertyChanged);
810 Записывает в OnAssetPropertyChangedHandle значение FCoreUObjectDelegates::OnObjectPropertyChanged.Add(OnPropertyChangedDelegate)
```

<a id="sym-70249"></a>

## UAnimGraphNode_IKRig::OnPropertyChanged

Plugins/Animation/IKRig/Source/IKRigDeveloper/Private/AnimGraphNode_IKRig.cpp, строка 813 · function

```
void UAnimGraphNode_IKRig::OnPropertyChanged(UObject * ObjectBeingModified,FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 813–819

```
815 Если (NeedsUpdate(ObjectBeingModified, PropertyChangedEvent))
817   Вызывает UpdateGoalsFromAsset()
```

<a id="sym-70250"></a>

## UAnimGraphNode_IKRig::NeedsUpdate

Plugins/Animation/IKRig/Source/IKRigDeveloper/Private/AnimGraphNode_IKRig.cpp, строка 821 · function

```
bool UAnimGraphNode_IKRig::NeedsUpdate(UObject * ObjectBeingModified,FPropertyChangedEvent & PropertyChangedEvent) const
```

AST · строки 821–862

```
823 Если (!ObjectBeingModified)
825   Возвращает false
828 Если (!IsValid(Node.RigDefinitionAsset))
830   Возвращает false
833 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
834 Если (PropertyName == NAME_None)
836   Возвращает false
840 Если (ObjectBeingModified == Node.RigDefinitionAsset)
843   Объявляет — static const TArray<FName> AssetWatchedProperties({ TEXT("Goals") } );
845   Объявляет — const bool bNeedsUpdate = AssetWatchedProperties.Contains(PropertyName);
846   Возвращает bNeedsUpdate
850 Если (UIKRigEffectorGoal* GoalBeingModified = Cast<UIKRigEffectorGoal>(ObjectBeingModified))
852   Объявляет — static const TArray<FName> GoalWatchedProperties({ GET_MEMBER_NAME_CHECKED(UIKRigEffectorGoal, GoalName), GET_MEMBER_NAME_CHECKED(UIKRigEffectorGoal, bExposePosition), GET_MEMBER_NAME_CHECKED(UIKRigEffectorGoal, bExposeRotation)} );
856   Объявляет — const TArray<UIKRigEffectorGoal*>& AssetGoals = Node.RigDefinitionAsset->GetGoalArray();
857   Объявляет — const bool bNeedsUpdate = AssetGoals.Contains(GoalBeingModified) && GoalWatchedProperties.Contains(PropertyName);
858   Возвращает bNeedsUpdate
861 Возвращает false
```

<a id="sym-70251"></a>

## UAnimGraphNode_IKRig::UpdateGoalsFromAsset

Plugins/Animation/IKRig/Source/IKRigDeveloper/Private/AnimGraphNode_IKRig.cpp, строка 864 · function

```
void UAnimGraphNode_IKRig::UpdateGoalsFromAsset()
```

AST · строки 864–893

```
866 Объявляет — TArray<FIKRigGoal> OldGoals = Node.Goals;
867 Вызывает Node.Goals.Empty()
869 Если (IsValid(Node.RigDefinitionAsset))
871   Объявляет — const TArray<UIKRigEffectorGoal*>& AssetGoals = Node.RigDefinitionAsset->GetGoalArray();
872   Перебор — for (const UIKRigEffectorGoal* AssetGoal: AssetGoals)
874     Объявляет — const int32 OldGoalIndex = OldGoals.IndexOfByPredicate([&AssetGoal](const FIKRigGoal& OldGoal) { return AssetGoal->GoalName == OldGoal.Name; });
879     Если (OldGoalIndex != INDEX_NONE)
881       Вызывает Node.Goals.Add(OldGoals[OldGoalIndex])
883     Иначе
885       Вызывает Node.Goals.Emplace(AssetGoal->GoalName, AssetGoal->BoneName)
888     Вызывает SetupGoal(AssetGoal, Node.Goals.Last())
892 Вызывает ReconstructNode()
```

<a id="sym-70252"></a>

## UAnimGraphNode_IKRig::UpdateGoalsFromAsset::__anonb3afcaa20a02

Plugins/Animation/IKRig/Source/IKRigDeveloper/Private/AnimGraphNode_IKRig.cpp, строка 875 · function

```
UAnimGraphNode_IKRig::UpdateGoalsFromAsset::__anonb3afcaa20a02(const FIKRigGoal& OldGoal)
```

Лямбда AST · строки 875–877

```
874 Захват лямбды — [&AssetGoal]
876 Возвращает AssetGoal->GoalName == OldGoal.Name
```

<a id="sym-70253"></a>

## UAnimGraphNode_IKRig::SetupGoal

Plugins/Animation/IKRig/Source/IKRigDeveloper/Private/AnimGraphNode_IKRig.cpp, строка 895 · function

```
void UAnimGraphNode_IKRig::SetupGoal(const UIKRigEffectorGoal * InAssetGoal,FIKRigGoal & OutGoal)
```

AST · строки 895–914

```
898 Если (InAssetGoal->GoalName == OutGoal.Name)
900   Если (!InAssetGoal->bExposePosition)
902     Записывает в OutGoal.Position значение FVector::Zero()
903     Записывает в OutGoal.PositionAlpha значение 0.f
904     Записывает в OutGoal.PositionSpace значение EIKRigGoalSpace::Additive
907   Если (!InAssetGoal->bExposeRotation)
909     Записывает в OutGoal.Rotation значение FQuat::Identity.Rotator()
910     Записывает в OutGoal.RotationAlpha значение 0.f
911     Записывает в OutGoal.RotationSpace значение EIKRigGoalSpace::Additive
```

<a id="sym-70254"></a>

## UAnimGraphNode_RetargetPoseFromMesh::Draw

Plugins/Animation/IKRig/Source/IKRigDeveloper/Private/AnimGraphNode_RetargetPoseFromMesh.cpp, строка 14 · function

```
void UAnimGraphNode_RetargetPoseFromMesh::Draw(FPrimitiveDrawInterface * PDI,USkeletalMeshComponent * PreviewSkelMeshComp) const
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-70255"></a>

## UAnimGraphNode_RetargetPoseFromMesh::GetNodeTitle

Plugins/Animation/IKRig/Source/IKRigDeveloper/Private/AnimGraphNode_RetargetPoseFromMesh.cpp, строка 18 · function

```
FText UAnimGraphNode_RetargetPoseFromMesh::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 18–26

```
20 Если (Node.RetargetFrom == ERetargetSourceMode::SourcePosePin)
22   Возвращает LOCTEXT("AnimGraphNode_IKRetargeter_Title_FromInput", "Retarget Input Pose")
25 Возвращает LOCTEXT("AnimGraphNode_IKRetargeter_Title", "Retarget Pose From Mesh")
```

<a id="sym-70256"></a>

## UAnimGraphNode_RetargetPoseFromMesh::CopyNodeDataToPreviewNode

Plugins/Animation/IKRig/Source/IKRigDeveloper/Private/AnimGraphNode_RetargetPoseFromMesh.cpp, строка 28 · function

```
void UAnimGraphNode_RetargetPoseFromMesh::CopyNodeDataToPreviewNode(FAnimNode_Base * InPreviewNode)
```

AST · строки 28–31

```
30 Объявляет — FAnimNode_RetargetPoseFromMesh* IKRetargeterNode = static_cast<FAnimNode_RetargetPoseFromMesh*>(InPreviewNode);
```

<a id="sym-70257"></a>

## UAnimGraphNode_RetargetPoseFromMesh::GetEditorMode

Plugins/Animation/IKRig/Source/IKRigDeveloper/Private/AnimGraphNode_RetargetPoseFromMesh.cpp, строка 33 · function

```
FEditorModeID UAnimGraphNode_RetargetPoseFromMesh::GetEditorMode() const
```

AST · строки 33–36

```
35 Возвращает AnimModeName
```

<a id="sym-70258"></a>

## UAnimGraphNode_RetargetPoseFromMesh::CustomizePinData

Plugins/Animation/IKRig/Source/IKRigDeveloper/Private/AnimGraphNode_RetargetPoseFromMesh.cpp, строка 38 · function

```
void UAnimGraphNode_RetargetPoseFromMesh::CustomizePinData(UEdGraphPin * Pin,FName SourcePropertyName,int32 ArrayIndex) const
```

AST · строки 38–53

```
40 Вызывает Super::CustomizePinData(Pin, SourcePropertyName, ArrayIndex)
42 Если (Pin->PinName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_RetargetPoseFromMesh, SourceMeshComponent))
44   Записывает в Pin->bHidden значение Node.RetargetFrom != ERetargetSourceMode::CustomSkeletalMeshComponent
47 Если (Pin->PinName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_RetargetPoseFromMesh, Source))
49   Объявляет — const bool bCopyingFromOtherComponent = Node.RetargetFrom != ERetargetSourceMode::SourcePosePin;
50   Записывает в Pin->bHidden значение bCopyingFromOtherComponent
51   Записывает в Pin->bNotConnectable значение bCopyingFromOtherComponent
```

<a id="sym-70259"></a>

## UAnimGraphNode_RetargetPoseFromMesh::CreateCustomPins

Plugins/Animation/IKRig/Source/IKRigDeveloper/Private/AnimGraphNode_RetargetPoseFromMesh.cpp, строка 55 · function

```
void UAnimGraphNode_RetargetPoseFromMesh::CreateCustomPins(TArray<UEdGraphPin * > * InOldPins)
```

AST · строки 55–74

```
57 Вызывает Super::CreateCustomPins(InOldPins)
60 Если (!IsValid(Node.IKRetargeterAsset))
62   Завершает вызов без значения
66 Если (Node.IKRetargeterAsset->HasAllFlags(RF_NeedPostLoad))
68   Вызывает CreateCustomPinsFromUnloadedAsset(InOldPins)
69   Завершает вызов без значения
73 Вызывает CreateCustomPinsFromValidAsset()
```

<a id="sym-70260"></a>

## UAnimGraphNode_RetargetPoseFromMesh::AddVariablesToDetailsPanel

Plugins/Animation/IKRig/Source/IKRigDeveloper/Private/AnimGraphNode_RetargetPoseFromMesh.cpp, строка 76 · function

```
void UAnimGraphNode_RetargetPoseFromMesh::AddVariablesToDetailsPanel(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 76–142

```
82 Объявляет — UIKRetargeter* RetargeterAsset = Node.IKRetargeterAsset;
83 Если (!RetargeterAsset)
85   Завершает вызов без значения
88 Объявляет — const FInstancedPropertyBag& Bag = RetargeterAsset->GetVariables().Bag;
89 Объявляет — const UPropertyBag* BagStruct = Bag.GetPropertyBagStruct();
90 Если (!BagStruct)
92   Завершает вызов без значения
96 Объявляет — IDetailCategoryBuilder& PinCategory = DetailBuilder.EditCategory("Variable Pins", LOCTEXT("VariablePins", "Variable Pins"));
98 Перебор — for (const FPropertyBagPropertyDesc& Desc : BagStruct->GetPropertyDescs())
100   Объявляет — const FName VarName = Desc.Name;
102   Операция — PinCategory.AddCustomRow(FText::FromName(VarName)) .NameContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromName(VarName)) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] .ValueContent() [ SNew(SCheckBox) .IsChecked_Lambda([this, VarName]() { return ExposedVariableNames.Contains(VarName) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this, VarName](ECheckBoxState NewState) { if (NewState == ECheckBoxState::Checked) { ExposedVariableNames.Add(VarName); } else { ExposedVariableNames.Remove(VarName); } // force the node to recreate pins to show/hide the change immediately ReconstructNode(); }) [ SNew(STextBlock) .Text(LOCTEXT("ExposePinLabel", "Expose as Pin")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
```

<a id="sym-70261"></a>

## UAnimGraphNode_RetargetPoseFromMesh::AddVariablesToDetailsPanel::__anon52a85e220102

Plugins/Animation/IKRig/Source/IKRigDeveloper/Private/AnimGraphNode_RetargetPoseFromMesh.cpp, строка 118 · function

```
UAnimGraphNode_RetargetPoseFromMesh::AddVariablesToDetailsPanel::__anon52a85e220102()
```

Лямбда AST · строки 118–120

```
117 Захват лямбды — [this, VarName]
119 Возвращает ExposedVariableNames.Contains(VarName) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-70262"></a>

## UAnimGraphNode_RetargetPoseFromMesh::AddVariablesToDetailsPanel::__anon52a85e220202

Plugins/Animation/IKRig/Source/IKRigDeveloper/Private/AnimGraphNode_RetargetPoseFromMesh.cpp, строка 122 · function

```
UAnimGraphNode_RetargetPoseFromMesh::AddVariablesToDetailsPanel::__anon52a85e220202(ECheckBoxState NewState)
```

Лямбда AST · строки 122–134

```
121 Захват лямбды — [this, VarName]
123 Если (NewState == ECheckBoxState::Checked)
125   Вызывает ExposedVariableNames.Add(VarName)
127 Иначе
129   Вызывает ExposedVariableNames.Remove(VarName)
133 Вызывает ReconstructNode()
```

<a id="sym-70263"></a>

## UAnimGraphNode_RetargetPoseFromMesh::CreateCustomPinsFromValidAsset

Plugins/Animation/IKRig/Source/IKRigDeveloper/Private/AnimGraphNode_RetargetPoseFromMesh.cpp, строка 144 · function

```
void UAnimGraphNode_RetargetPoseFromMesh::CreateCustomPinsFromValidAsset()
```

AST · строки 144–178

```
146 Объявляет — const FInstancedPropertyBag& Bag = Node.IKRetargeterAsset->GetVariables().Bag;
147 Объявляет — const UPropertyBag* BagStruct = Bag.GetPropertyBagStruct();
148 Объявляет — const uint8* BagMemory = Bag.GetValue().GetMemory();
150 Если (!BagStruct || !BagMemory)
152   Завершает вызов без значения
155 Перебор — for (const FName& VarName : ExposedVariableNames)
157   Объявляет — const FPropertyBagPropertyDesc* Desc = BagStruct->FindPropertyDescByName(VarName);
158   Если (!Desc)
160     Переходит к следующей итерации — continue;
163   Объявляет — FEdGraphPinType PinType = UE::StructUtils::GetPropertyDescAsPin(*Desc);
164   Объявляет — UEdGraphPin* NewPin = CreatePin(EGPD_Input, PinType, VarName);
165   Записывает в NewPin->PinFriendlyName значение FText::FromName(VarName)
169   Если (FProperty* BagProp = BagStruct->FindPropertyByName(VarName))
171     Объявляет — const void* ValuePtr = BagProp->ContainerPtrToValuePtr<void>(BagMemory);
173     Объявляет — FString DefaultString;
174     Вызывает BagProp->ExportTextItem_Direct(DefaultString, ValuePtr, nullptr, nullptr, PPF_None)
175     Записывает в NewPin->DefaultValue значение DefaultString
```

<a id="sym-70264"></a>

## UAnimGraphNode_RetargetPoseFromMesh::CreateCustomPinsFromUnloadedAsset

Plugins/Animation/IKRig/Source/IKRigDeveloper/Private/AnimGraphNode_RetargetPoseFromMesh.cpp, строка 180 · function

```
void UAnimGraphNode_RetargetPoseFromMesh::CreateCustomPinsFromUnloadedAsset(TArray<UEdGraphPin * > * InOldPins)
```

AST · строки 180–199

```
182 Если (!InOldPins)
184   Завершает вызов без значения
187 Перебор — for (UEdGraphPin* OldPin : *InOldPins)
190   Если (OldPin->Direction == EGPD_Input && ExposedVariableNames.Contains(OldPin->GetFName()))
193     Если (!FindPin(OldPin->GetFName(), EGPD_Input))
195       Вызывает CreatePin(EGPD_Input, OldPin->PinType, OldPin->GetFName())
```

<a id="sym-70265"></a>

## UAnimGraphNode_RetargetPoseFromMesh::GetJumpTargetForDoubleClick

Plugins/Animation/IKRig/Source/IKRigDeveloper/Private/AnimGraphNode_RetargetPoseFromMesh.cpp, строка 201 · function

```
UObject * UAnimGraphNode_RetargetPoseFromMesh::GetJumpTargetForDoubleClick() const
```

AST · строки 201–204

```
203 Возвращает Node.IKRetargeterAsset
```

<a id="sym-70266"></a>

## UAnimGraphNode_RetargetPoseFromMesh::PostEditChangeProperty

Plugins/Animation/IKRig/Source/IKRigDeveloper/Private/AnimGraphNode_RetargetPoseFromMesh.cpp, строка 206 · function

```
void UAnimGraphNode_RetargetPoseFromMesh::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 206–219

```
208 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
210 Объявляет — const FName PropertyName = (PropertyChangedEvent.Property ? PropertyChangedEvent.Property->GetFName() : NAME_None);
211 Если ((PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_RetargetPoseFromMesh, RetargetFrom)))
213   Вызывает ReconstructNode()
215 Иначе
215   Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_RetargetPoseFromMesh, IKRetargeterAsset))
217     Вызывает ReconstructNode()
```

<a id="sym-70267"></a>

## UAnimGraphNode_RetargetPoseFromMesh::ValidateAnimNodeDuringCompilation

Plugins/Animation/IKRig/Source/IKRigDeveloper/Private/AnimGraphNode_RetargetPoseFromMesh.cpp, строка 221 · function

```
void UAnimGraphNode_RetargetPoseFromMesh::ValidateAnimNodeDuringCompilation(USkeleton * ForSkeleton,FCompilerResultsLog & MessageLog)
```

AST · строки 221–305

```
223 Вызывает Super::ValidateAnimNodeDuringCompilation(ForSkeleton, MessageLog)
226 Если (Node.RetargetFrom == ERetargetSourceMode::CustomSkeletalMeshComponent)
228   Объявляет — const bool bIsLinked = IsPinExposedAndLinked(GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_RetargetPoseFromMesh, SourceMeshComponent));
229   Объявляет — const bool bIsBound = IsPinExposedAndBound(GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_RetargetPoseFromMesh, SourceMeshComponent));
230   Если (!(bIsLinked || bIsBound))
232     Вызывает MessageLog.Error(TEXT("@@ requires a source Skeletal Mesh Component to be plugged in."), this)
233     Завершает вызов без значения
238 Если (!Node.IKRetargeterAsset)
240   Объявляет — UEdGraphPin* Pin = FindPin(GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_RetargetPoseFromMesh, IKRetargeterAsset));
241   Если (Pin == nullptr)
244     Вызывает MessageLog.Error(TEXT("@@ does not have an IK Retargeter asset assigned."), this)
246   Завершает вызов без значения
250 Объявляет — const UIKRigDefinition* SourceIKRig = Node.IKRetargeterAsset->GetIKRig(ERetargetSourceOrTarget::Source);
251 Если (!SourceIKRig)
253   Вызывает MessageLog.Warning(TEXT("@@ has an IK Retargeter that is missing a source IK Rig asset."), this)
257 Объявляет — const UIKRigDefinition* TargetIKRig = Node.IKRetargeterAsset->GetIKRig(ERetargetSourceOrTarget::Target);
258 Если (!TargetIKRig)
260   Вызывает MessageLog.Warning(TEXT("@@ has an IK Retargeter that is missing a target IK Rig asset."), this)
263 Если (!(SourceIKRig && TargetIKRig))
265   Завершает вызов без значения
269 Если (!Node.bSuppressWarnings)
271   Если (const FIKRetargetProcessor* Processor = Node.GetRetargetProcessor())
273     Объявляет — const TArray<FText>& Warnings = Processor->Log.GetWarnings();
274     Перебор — for (const FText& Warning : Warnings)
276       Вызывает MessageLog.Warning(*Warning.ToString())
279     Объявляет — const TArray<FText>& Errors = Processor->Log.GetErrors();
280     Перебор — for (const FText& Error : Errors)
282       Вызывает MessageLog.Error(*Error.ToString())
287 Если (ForSkeleton && !Node.bSuppressWarnings)
290   Объявляет — const FReferenceSkeleton &RefSkel = ForSkeleton->GetReferenceSkeleton();
291   Объявляет — const TArray<FBoneChain> &TargetBoneChains = TargetIKRig->GetRetargetChains();
292   Перебор — for (const FBoneChain &Chain : TargetBoneChains)
294     Если (RefSkel.FindBoneIndex(Chain.StartBone.BoneName) == INDEX_NONE)
296       Вызывает MessageLog.Warning(*FText::Format(LOCTEXT("StartBoneNotFound", "@@ - Start Bone '{0}' in target IK Rig Bone Chain not found."), FText::FromName(Chain.StartBone.BoneName)).ToString(), this)
299     Если (RefSkel.FindBoneIndex(Chain.EndBone.BoneName) == INDEX_NONE)
301       Вызывает MessageLog.Warning(*FText::Format(LOCTEXT("EndBoneNotFound", "@@ - End Bone '{0}' in target IK Rig Bone Chain not found."), FText::FromName(Chain.EndBone.BoneName)).ToString(), this)
```

<a id="sym-70268"></a>

## UAnimGraphNode_RetargetPoseFromMesh::CustomizeDetails

Plugins/Animation/IKRig/Source/IKRigDeveloper/Private/AnimGraphNode_RetargetPoseFromMesh.cpp, строка 307 · function

```
void UAnimGraphNode_RetargetPoseFromMesh::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 307–312

```
309 Вызывает Super::CustomizeDetails(DetailBuilder)
311 Вызывает AddVariablesToDetailsPanel(DetailBuilder)
```

<a id="sym-70269"></a>

## UAnimGraphNode_RetargetPoseFromMesh::PreloadRequiredAssets

Plugins/Animation/IKRig/Source/IKRigDeveloper/Private/AnimGraphNode_RetargetPoseFromMesh.cpp, строка 314 · function

```
void UAnimGraphNode_RetargetPoseFromMesh::PreloadRequiredAssets()
```

AST · строки 314–324

```
316 Вызывает Super::PreloadRequiredAssets()
318 Если (Node.IKRetargeterAsset)
320   Вызывает PreloadObject(Node.IKRetargeterAsset)
321   Вызывает PreloadObject(Node.IKRetargeterAsset->GetIKRigWriteable(ERetargetSourceOrTarget::Source))
322   Вызывает PreloadObject(Node.IKRetargeterAsset->GetIKRigWriteable(ERetargetSourceOrTarget::Target))
```

<a id="sym-70270"></a>

## IMPLEMENT_MODULE

Plugins/Animation/IKRig/Source/IKRigDeveloper/Private/IKRigDeveloper.cpp, строка 8 · function

```
IMPLEMENT_MODULE(FIKRigDeveloperModule,IKRigDeveloper)
```

Границы Ctags · строки 8–12

```
11 Пустое тело функции.
```

<a id="sym-70271"></a>

## FIKRigDeveloperModule::ShutdownModule

Plugins/Animation/IKRig/Source/IKRigDeveloper/Private/IKRigDeveloper.cpp, строка 14 · function

```
void FIKRigDeveloperModule::ShutdownModule()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-70272"></a>

## FIKRigGoalLayout::FIKRigGoalLayout

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_IKRig.h, строка 24 · function

```
FIKRigGoalLayout::FIKRigGoalLayout(TSharedPtr<IPropertyHandle> InGoalPropHandle,const bool InExposePosition,const bool InExposeRotation)
```

AST · строки 24–30

```
27 Инициализирует — : GoalPropHandle(InGoalPropHandle) , bExposePosition(InExposePosition) , bExposeRotation(InExposeRotation)
30 Пустое тело функции.
```

<a id="sym-70273"></a>

## FIKRigGoalLayout::GenerateHeaderRowContent

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_IKRig.h, строка 33 · prototype

```
void FIKRigGoalLayout::GenerateHeaderRowContent(FDetailWidgetRow & InOutGoalRow)
```

[Разбор связанной реализации](symbols-0071.md#sym-70211)

Комментарий исходника

```
IDetailCustomNodeBuilder Interface
```

<a id="sym-70274"></a>

## FIKRigGoalLayout::GenerateChildContent

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_IKRig.h, строка 34 · prototype

```
void FIKRigGoalLayout::GenerateChildContent(IDetailChildrenBuilder & InOutChildrenBuilder)
```

[Разбор связанной реализации](symbols-0071.md#sym-70212)

<a id="sym-70275"></a>

## FIKRigGoalLayout::Tick

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_IKRig.h, строка 35 · function

```
void FIKRigGoalLayout::Tick(float DeltaTime)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-70276"></a>

## FIKRigGoalLayout::RequiresTick

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_IKRig.h, строка 36 · function

```
bool FIKRigGoalLayout::RequiresTick() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 36–36

```
36 Возвращает false
```

<a id="sym-70277"></a>

## FIKRigGoalLayout::GetName

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_IKRig.h, строка 37 · prototype

```
FName FIKRigGoalLayout::GetName() const
```

[Разбор связанной реализации](symbols-0071.md#sym-70214)

<a id="sym-70278"></a>

## FIKRigGoalLayout::InitiallyCollapsed

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_IKRig.h, строка 38 · function

```
bool FIKRigGoalLayout::InitiallyCollapsed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 38–38

```
38 Возвращает true
```

<a id="sym-70279"></a>

## FIKRigGoalLayout::GetGoalName

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_IKRig.h, строка 40 · prototype

```
FName FIKRigGoalLayout::GetGoalName(TSharedPtr<IPropertyHandle> InGoalHandle)
```

[Разбор связанной реализации](symbols-0071.md#sym-70213)

<a id="sym-70280"></a>

## FIKRigGoalLayout::GetTransformSource

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_IKRig.h, строка 44 · prototype

```
EIKRigGoalTransformSource FIKRigGoalLayout::GetTransformSource() const
```

[Разбор связанной реализации](symbols-0071.md#sym-70215)

<a id="sym-70281"></a>

## FIKRigGoalLayout::GetReferenceSkeleton

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_IKRig.h, строка 46 · prototype

```
const struct FReferenceSkeleton & FIKRigGoalLayout::GetReferenceSkeleton() const
```

[Разбор связанной реализации](symbols-0071.md#sym-70219)

<a id="sym-70282"></a>

## FIKRigGoalLayout::GetBoneNameHandle

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_IKRig.h, строка 47 · prototype

```
TSharedPtr<IPropertyHandle> FIKRigGoalLayout::GetBoneNameHandle() const
```

[Разбор связанной реализации](symbols-0071.md#sym-70216)

<a id="sym-70283"></a>

## FIKRigGoalLayout::OnBoneSelectionChanged

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_IKRig.h, строка 48 · prototype

```
void FIKRigGoalLayout::OnBoneSelectionChanged(FName Name) const
```

[Разбор связанной реализации](symbols-0071.md#sym-70217)

<a id="sym-70284"></a>

## FIKRigGoalLayout::GetSelectedBone

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_IKRig.h, строка 49 · prototype

```
FName FIKRigGoalLayout::GetSelectedBone(bool & bMultipleValues) const
```

[Разбор связанной реализации](symbols-0071.md#sym-70218)

<a id="sym-70285"></a>

## FIKRigGoalLayout::CreatePropertyWidget

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_IKRig.h, строка 51 · prototype

```
TSharedRef<SWidget> FIKRigGoalLayout::CreatePropertyWidget() const
```

[Разбор связанной реализации](symbols-0071.md#sym-70208)

<a id="sym-70286"></a>

## FIKRigGoalLayout::CreateBoneValueWidget

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_IKRig.h, строка 52 · prototype

```
TSharedRef<SWidget> FIKRigGoalLayout::CreateBoneValueWidget() const
```

[Разбор связанной реализации](symbols-0071.md#sym-70209)

<a id="sym-70287"></a>

## FIKRigGoalLayout::CreateValueWidget

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_IKRig.h, строка 53 · prototype

```
TSharedRef<SWidget> FIKRigGoalLayout::CreateValueWidget() const
```

[Разбор связанной реализации](symbols-0071.md#sym-70210)

<a id="sym-70288"></a>

## FIKRigGoalArrayLayout::FIKRigGoalArrayLayout

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_IKRig.h, строка 67 · function

```
FIKRigGoalArrayLayout::FIKRigGoalArrayLayout(TSharedPtr<IPropertyHandle> InNodePropHandle)
```

AST · строки 67–69

```
68 Инициализирует — : NodePropHandle(InNodePropHandle)
69 Пустое тело функции.
```

<a id="sym-70289"></a>

## FIKRigGoalArrayLayout::~FIKRigGoalArrayLayout

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_IKRig.h, строка 71 · prototype

```
FIKRigGoalArrayLayout::~FIKRigGoalArrayLayout()
```

Явное объявление · строки 71–71

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-70290"></a>

## FIKRigGoalArrayLayout::SetOnRebuildChildren

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_IKRig.h, строка 74 · function

```
void FIKRigGoalArrayLayout::SetOnRebuildChildren(FSimpleDelegate InOnRegenerateChildren)
```

AST · строки 74–74

```
74 Пустое тело функции.
```

<a id="sym-70291"></a>

## FIKRigGoalArrayLayout::GenerateHeaderRowContent

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_IKRig.h, строка 75 · function

```
void FIKRigGoalArrayLayout::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

AST · строки 75–75

```
75 Пустое тело функции.
```

<a id="sym-70292"></a>

## FIKRigGoalArrayLayout::GenerateChildContent

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_IKRig.h, строка 76 · prototype

```
void FIKRigGoalArrayLayout::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-0071.md#sym-70221)

<a id="sym-70293"></a>

## FIKRigGoalArrayLayout::Tick

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_IKRig.h, строка 77 · function

```
void FIKRigGoalArrayLayout::Tick(float DeltaTime)
```

AST · строки 77–77

```
77 Пустое тело функции.
```

<a id="sym-70294"></a>

## FIKRigGoalArrayLayout::RequiresTick

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_IKRig.h, строка 78 · function

```
bool FIKRigGoalArrayLayout::RequiresTick() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 78–78

```
78 Возвращает false
```

<a id="sym-70295"></a>

## FIKRigGoalArrayLayout::GetName

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_IKRig.h, строка 79 · function

```
FName FIKRigGoalArrayLayout::GetName() const
```

AST · строки 79–79

```
79 Возвращает NAME_None
```

<a id="sym-70296"></a>

## FIKRigGoalArrayLayout::InitiallyCollapsed

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_IKRig.h, строка 80 · function

```
bool FIKRigGoalArrayLayout::InitiallyCollapsed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 80–80

```
80 Возвращает false
```

<a id="sym-70297"></a>

## UAnimGraphNode_IKRig::UAnimGraphNode_IKRig

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_IKRig.h, строка 98 · prototype

```
UAnimGraphNode_IKRig::UAnimGraphNode_IKRig()
```

Явное объявление · строки 98–98

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-70298"></a>

## UAnimGraphNode_IKRig::~UAnimGraphNode_IKRig

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_IKRig.h, строка 99 · prototype

```
UE_API UAnimGraphNode_IKRig::~UAnimGraphNode_IKRig()
```

[Разбор связанной реализации](symbols-0071.md#sym-70223)

<a id="sym-70299"></a>

## UAnimGraphNode_IKRig::Serialize

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_IKRig.h, строка 102 · prototype

```
void UAnimGraphNode_IKRig::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0071.md#sym-70224)

Комментарий исходника

```
UObject interface
```

<a id="sym-70300"></a>

## UAnimGraphNode_IKRig::GetNodeTitle

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_IKRig.h, строка 106 · prototype

```
UE_API FText UAnimGraphNode_IKRig::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0071.md#sym-70226)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-70301"></a>

## UAnimGraphNode_IKRig::PostEditChangeProperty

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_IKRig.h, строка 107 · prototype

```
UE_API void UAnimGraphNode_IKRig::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0071.md#sym-70230)

<a id="sym-70302"></a>

## UAnimGraphNode_IKRig::CreateCustomPins

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_IKRig.h, строка 108 · prototype

```
UE_API void UAnimGraphNode_IKRig::CreateCustomPins(TArray<UEdGraphPin * > * InOldPins)
```

[Разбор связанной реализации](symbols-0071.md#sym-70233)

<a id="sym-70303"></a>

## UAnimGraphNode_IKRig::CustomizeDetails

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_IKRig.h, строка 109 · prototype

```
UE_API void UAnimGraphNode_IKRig::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0071.md#sym-70245)

<a id="sym-70304"></a>

## UAnimGraphNode_IKRig::CustomizePinData

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_IKRig.h, строка 110 · prototype

```
UE_API void UAnimGraphNode_IKRig::CustomizePinData(UEdGraphPin * Pin,FName SourcePropertyName,int32 ArrayIndex) const
```

[Разбор связанной реализации](symbols-0071.md#sym-70247)

<a id="sym-70305"></a>

## UAnimGraphNode_IKRig::CopyNodeDataToPreviewNode

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_IKRig.h, строка 114 · prototype

```
UE_API void UAnimGraphNode_IKRig::CopyNodeDataToPreviewNode(FAnimNode_Base * AnimNode)
```

[Разбор связанной реализации](symbols-0071.md#sym-70227)

Комментарий исходника

```
UAnimGraphNode_Base interface
```

<a id="sym-70306"></a>

## UAnimGraphNode_IKRig::Draw

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_IKRig.h, строка 115 · prototype

```
UE_API void UAnimGraphNode_IKRig::Draw(FPrimitiveDrawInterface * PDI,USkeletalMeshComponent * PreviewSkelMeshComp) const
```

[Разбор связанной реализации](symbols-0071.md#sym-70225)

<a id="sym-70307"></a>

## UAnimGraphNode_IKRig::ValidateAnimNodeDuringCompilation

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_IKRig.h, строка 116 · prototype

```
UE_API void UAnimGraphNode_IKRig::ValidateAnimNodeDuringCompilation(USkeleton * ForSkeleton,FCompilerResultsLog & MessageLog)
```

[Разбор связанной реализации](symbols-0071.md#sym-70228)

<a id="sym-70308"></a>

## UAnimGraphNode_IKRig::GetJumpTargetForDoubleClick

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_IKRig.h, строка 120 · prototype

```
UE_API UObject * UAnimGraphNode_IKRig::GetJumpTargetForDoubleClick() const
```

[Разбор связанной реализации](symbols-0071.md#sym-70229)

Комментарий исходника

```
UK2Node interface
```

<a id="sym-70309"></a>

## UAnimGraphNode_IKRig::PostLoad

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_IKRig.h, строка 124 · prototype

```
UE_API void UAnimGraphNode_IKRig::PostLoad()
```

[Разбор связанной реализации](symbols-0071.md#sym-70243)

Комментарий исходника

```
Begin UObject Interface.
```

<a id="sym-70310"></a>

## UAnimGraphNode_IKRig::PostEditUndo

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_IKRig.h, строка 125 · prototype

```
UE_API void UAnimGraphNode_IKRig::PostEditUndo()
```

[Разбор связанной реализации](symbols-0071.md#sym-70244)

<a id="sym-70311"></a>

## UAnimGraphNode_IKRig::NeedsToSpecifyValidTargetClass

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_IKRig.h, строка 128 · function

```
bool UAnimGraphNode_IKRig::NeedsToSpecifyValidTargetClass() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 128–128

```
128 Возвращает false
```

<a id="sym-70312"></a>

## UAnimGraphNode_IKRig::GetCustomPropertyNode

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_IKRig.h, строка 132 · function

```
FAnimNode_CustomProperty * UAnimGraphNode_IKRig::GetCustomPropertyNode()
```

Применяет унарный оператор & к Node и возвращает результат.

AST · строки 132–132

```
132 Возвращает &Node
```

<a id="sym-70313"></a>

## UAnimGraphNode_IKRig::GetCustomPropertyNode

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_IKRig.h, строка 133 · function

```
const FAnimNode_CustomProperty * UAnimGraphNode_IKRig::GetCustomPropertyNode() const
```

Применяет унарный оператор & к Node и возвращает результат.

AST · строки 133–133

```
133 Возвращает &Node
```

<a id="sym-70314"></a>

## UAnimGraphNode_IKRig::SetPinDefaultValue

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_IKRig.h, строка 138 · prototype

```
UE_API void UAnimGraphNode_IKRig::SetPinDefaultValue(UEdGraphPin * InPin,const FName & InPropertyName)
```

[Разбор связанной реализации](symbols-0071.md#sym-70234)

Комментарий исходника

```
set pin's default value based on the FIKRigGoal default struct
```

<a id="sym-70315"></a>

## UAnimGraphNode_IKRig::CreateCustomPinsFromValidAsset

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_IKRig.h, строка 141 · prototype

```
UE_API void UAnimGraphNode_IKRig::CreateCustomPinsFromValidAsset()
```

[Разбор связанной реализации](symbols-0071.md#sym-70240)

Комментарий исходника

```
create custom pins from exposed goals as defined in the rig definition asset
```

<a id="sym-70316"></a>

## UAnimGraphNode_IKRig::CreateCustomPinsFromUnloadedAsset

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_IKRig.h, строка 144 · prototype

```
UE_API void UAnimGraphNode_IKRig::CreateCustomPinsFromUnloadedAsset(TArray<UEdGraphPin * > * InOldPins)
```

[Разбор связанной реализации](symbols-0071.md#sym-70236)

Комментарий исходника

```
recreate custom pins from old pins if the rig definition asset is not completely loaded
```

<a id="sym-70317"></a>

## UAnimGraphNode_IKRig::NeedsUpdate

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_IKRig.h, строка 150 · prototype

```
UE_API bool UAnimGraphNode_IKRig::NeedsUpdate(UObject * ObjectBeingModified,FPropertyChangedEvent & PropertyChangedEvent) const
```

[Разбор связанной реализации](symbols-0071.md#sym-70250)

Комментарий исходника

```
Global callback to anticipate on changes to the asset / goals
```

<a id="sym-70318"></a>

## UAnimGraphNode_IKRig::OnPropertyChanged

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_IKRig.h, строка 151 · prototype

```
UE_API void UAnimGraphNode_IKRig::OnPropertyChanged(UObject * ObjectBeingModified,FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0071.md#sym-70249)

<a id="sym-70319"></a>

## UAnimGraphNode_IKRig::BindPropertyChanges

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_IKRig.h, строка 152 · prototype

```
UE_API void UAnimGraphNode_IKRig::BindPropertyChanges()
```

[Разбор связанной реализации](symbols-0071.md#sym-70248)

<a id="sym-70320"></a>

## UAnimGraphNode_IKRig::UpdateGoalsFromAsset

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_IKRig.h, строка 155 · prototype

```
UE_API void UAnimGraphNode_IKRig::UpdateGoalsFromAsset()
```

[Разбор связанной реализации](symbols-0071.md#sym-70251)

Комментарий исходника

```
update the goals' array within the anim node based on the asset
```

<a id="sym-70321"></a>

## UAnimGraphNode_IKRig::SetupGoal

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_IKRig.h, строка 158 · prototype

```
UE_API void UAnimGraphNode_IKRig::SetupGoal(const UIKRigEffectorGoal * InAssetGoal,FIKRigGoal & OutGoal)
```

[Разбор связанной реализации](symbols-0071.md#sym-70253)

Комментарий исходника

```
setup goal based on it's asset definition
```

<a id="sym-70322"></a>

## UAnimGraphNode_RetargetPoseFromMesh::GetNodeTitle

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_RetargetPoseFromMesh.h, строка 27 · prototype

```
UE_API FText UAnimGraphNode_RetargetPoseFromMesh::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0071.md#sym-70255)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-70323"></a>

## UAnimGraphNode_RetargetPoseFromMesh::PostEditChangeProperty

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_RetargetPoseFromMesh.h, строка 28 · prototype

```
UE_API void UAnimGraphNode_RetargetPoseFromMesh::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0071.md#sym-70266)

<a id="sym-70324"></a>

## UAnimGraphNode_RetargetPoseFromMesh::ValidateAnimNodeDuringCompilation

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_RetargetPoseFromMesh.h, строка 29 · prototype

```
UE_API void UAnimGraphNode_RetargetPoseFromMesh::ValidateAnimNodeDuringCompilation(USkeleton * ForSkeleton,FCompilerResultsLog & MessageLog)
```

[Разбор связанной реализации](symbols-0071.md#sym-70267)

<a id="sym-70325"></a>

## UAnimGraphNode_RetargetPoseFromMesh::CustomizeDetails

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_RetargetPoseFromMesh.h, строка 33 · prototype

```
void UAnimGraphNode_RetargetPoseFromMesh::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0071.md#sym-70268)

Комментарий исходника

```
UAnimGraphNode_Base interface
```

<a id="sym-70326"></a>

## UAnimGraphNode_RetargetPoseFromMesh::PreloadRequiredAssets

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_RetargetPoseFromMesh.h, строка 34 · prototype

```
UE_API void UAnimGraphNode_RetargetPoseFromMesh::PreloadRequiredAssets()
```

[Разбор связанной реализации](symbols-0071.md#sym-70269)

<a id="sym-70327"></a>

## UAnimGraphNode_RetargetPoseFromMesh::CopyNodeDataToPreviewNode

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_RetargetPoseFromMesh.h, строка 35 · prototype

```
UE_API void UAnimGraphNode_RetargetPoseFromMesh::CopyNodeDataToPreviewNode(FAnimNode_Base * AnimNode)
```

[Разбор связанной реализации](symbols-0071.md#sym-70256)

<a id="sym-70328"></a>

## UAnimGraphNode_RetargetPoseFromMesh::GetEditorMode

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_RetargetPoseFromMesh.h, строка 36 · prototype

```
UE_API FEditorModeID UAnimGraphNode_RetargetPoseFromMesh::GetEditorMode() const
```

[Разбор связанной реализации](symbols-0071.md#sym-70257)

<a id="sym-70329"></a>

## UAnimGraphNode_RetargetPoseFromMesh::Draw

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_RetargetPoseFromMesh.h, строка 37 · prototype

```
UE_API void UAnimGraphNode_RetargetPoseFromMesh::Draw(FPrimitiveDrawInterface * PDI,USkeletalMeshComponent * PreviewSkelMeshComp) const
```

[Разбор связанной реализации](symbols-0071.md#sym-70254)

<a id="sym-70330"></a>

## UAnimGraphNode_RetargetPoseFromMesh::CustomizePinData

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_RetargetPoseFromMesh.h, строка 38 · prototype

```
UE_API void UAnimGraphNode_RetargetPoseFromMesh::CustomizePinData(UEdGraphPin * Pin,FName SourcePropertyName,int32 ArrayIndex) const
```

[Разбор связанной реализации](symbols-0071.md#sym-70258)

<a id="sym-70331"></a>

## UAnimGraphNode_RetargetPoseFromMesh::CreateCustomPins

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_RetargetPoseFromMesh.h, строка 39 · prototype

```
void UAnimGraphNode_RetargetPoseFromMesh::CreateCustomPins(TArray<UEdGraphPin * > * OldPins)
```

[Разбор связанной реализации](symbols-0071.md#sym-70259)

<a id="sym-70332"></a>

## UAnimGraphNode_RetargetPoseFromMesh::UsingCopyPoseFromMesh

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_RetargetPoseFromMesh.h, строка 40 · function

```
bool UAnimGraphNode_RetargetPoseFromMesh::UsingCopyPoseFromMesh() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 40–40

```
40 Возвращает true
```

<a id="sym-70333"></a>

## UAnimGraphNode_RetargetPoseFromMesh::GetJumpTargetForDoubleClick

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_RetargetPoseFromMesh.h, строка 44 · prototype

```
UE_API UObject * UAnimGraphNode_RetargetPoseFromMesh::GetJumpTargetForDoubleClick() const
```

[Разбор связанной реализации](symbols-0071.md#sym-70265)

Комментарий исходника

```
UK2Node interface
```

<a id="sym-70334"></a>

## UAnimGraphNode_RetargetPoseFromMesh::GetCustomPropertyNode

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_RetargetPoseFromMesh.h, строка 51 · function

```
FAnimNode_CustomProperty * UAnimGraphNode_RetargetPoseFromMesh::GetCustomPropertyNode()
```

Применяет унарный оператор & к Node и возвращает результат.

AST · строки 51–51

```
51 Возвращает &Node
```

<a id="sym-70335"></a>

## UAnimGraphNode_RetargetPoseFromMesh::GetCustomPropertyNode

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_RetargetPoseFromMesh.h, строка 52 · function

```
const FAnimNode_CustomProperty * UAnimGraphNode_RetargetPoseFromMesh::GetCustomPropertyNode() const
```

Применяет унарный оператор & к Node и возвращает результат.

AST · строки 52–52

```
52 Возвращает &Node
```

<a id="sym-70336"></a>

## UAnimGraphNode_RetargetPoseFromMesh::GetTargetStruct

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_RetargetPoseFromMesh.h, строка 55 · function

```
UStruct * UAnimGraphNode_RetargetPoseFromMesh::GetTargetStruct() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 55–55

```
55 Возвращает nullptr
```

<a id="sym-70337"></a>

## UAnimGraphNode_RetargetPoseFromMesh::GetTargetSkeletonStruct

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_RetargetPoseFromMesh.h, строка 56 · function

```
UStruct * UAnimGraphNode_RetargetPoseFromMesh::GetTargetSkeletonStruct() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 56–56

```
56 Возвращает nullptr
```

<a id="sym-70338"></a>

## UAnimGraphNode_RetargetPoseFromMesh::NeedsToSpecifyValidTargetClass

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_RetargetPoseFromMesh.h, строка 57 · function

```
bool UAnimGraphNode_RetargetPoseFromMesh::NeedsToSpecifyValidTargetClass() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 57–57

```
57 Возвращает false
```

<a id="sym-70339"></a>

## UAnimGraphNode_RetargetPoseFromMesh::AddVariablesToDetailsPanel

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_RetargetPoseFromMesh.h, строка 60 · prototype

```
void UAnimGraphNode_RetargetPoseFromMesh::AddVariablesToDetailsPanel(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0071.md#sym-70260)

<a id="sym-70340"></a>

## UAnimGraphNode_RetargetPoseFromMesh::CreateCustomPinsFromValidAsset

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_RetargetPoseFromMesh.h, строка 61 · prototype

```
void UAnimGraphNode_RetargetPoseFromMesh::CreateCustomPinsFromValidAsset()
```

[Разбор связанной реализации](symbols-0071.md#sym-70263)

<a id="sym-70341"></a>

## UAnimGraphNode_RetargetPoseFromMesh::CreateCustomPinsFromUnloadedAsset

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/AnimGraphNode_RetargetPoseFromMesh.h, строка 62 · prototype

```
void UAnimGraphNode_RetargetPoseFromMesh::CreateCustomPinsFromUnloadedAsset(TArray<UEdGraphPin * > * InOldPins)
```

[Разбор связанной реализации](symbols-0071.md#sym-70264)

<a id="sym-70342"></a>

## FIKRigDeveloperModule::StartupModule

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/IKRigDeveloper.h, строка 13 · prototype

```
UE_API void FIKRigDeveloperModule::StartupModule()
```

Реализация для этой записи пока не установлена.

<a id="sym-70343"></a>

## FIKRigDeveloperModule::ShutdownModule

Plugins/Animation/IKRig/Source/IKRigDeveloper/Public/IKRigDeveloper.h, строка 14 · prototype

```
UE_API void FIKRigDeveloperModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0071.md#sym-70271)

<a id="sym-70344"></a>

## DEFINE_LOG_CATEGORY

Plugins/Animation/IKRig/Source/IKRigEditor/Private/IKRigEditor.cpp, строка 28 · prototype

```
DEFINE_LOG_CATEGORY(LogIKRigEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-70345"></a>

## IMPLEMENT_MODULE

Plugins/Animation/IKRig/Source/IKRigEditor/Private/IKRigEditor.cpp, строка 30 · function

```
IMPLEMENT_MODULE(FIKRigEditor,IKRigEditor)
```

Границы Ctags · строки 30–131

```
37 Вызывает FIKRigCommands::Register()
38 Вызывает FIKRigSkeletonCommands::Register()
39 Вызывает FIKRetargetCommands::Register()
42 Объявляет — IAssetTools& ToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
44 Записывает в IKRigDefinitionAssetAction значение MakeShareable(new FAssetTypeActions_IKRigDefinition)
45 Вызывает ToolsModule.RegisterAssetTypeActions(IKRigDefinitionAssetAction.ToSharedRef())
47 Записывает в IKRetargeterAssetAction значение MakeShareable(new FAssetTypeActions_IKRetargeter)
48 Вызывает ToolsModule.RegisterAssetTypeActions(IKRetargeterAssetAction.ToSharedRef())
51 Вызывает FAssetTypeActions_IKRetargeter::ExtendAnimAssetMenusForBatchRetargeting()
52 Вызывает FAssetTypeActions_IKRetargeter::ExtendIKRigMenuToMakeRetargeter()
53 Вызывает FAssetTypeActions_IKRigDefinition::ExtendSkeletalMeshMenuToMakeIKRig()
56 Вызывает FEditorModeRegistry::Get().RegisterMode<FIKRigEditMode>(FIKRigEditMode::ModeName, LOCTEXT("IKRigEditMode", "IKRig"), FSlateIcon(), false)
57 Вызывает FEditorModeRegistry::Get().RegisterMode<FIKRetargetDefaultMode>(FIKRetargetDefaultMode::ModeName, LOCTEXT("IKRetargetDefaultMode", "IKRetargetDefault"), FSlateIcon(), false)
58 Вызывает FEditorModeRegistry::Get().RegisterMode<FIKRetargetEditPoseMode>(FIKRetargetEditPoseMode::ModeName, LOCTEXT("IKRetargetEditMode", "IKRetargetEditPose"), FSlateIcon(), false)
61 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
63 Вызывает PropertyEditorModule.RegisterCustomClassLayout( UIKRigStructViewer::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FIKRigStructViewerCustomization::MakeInstance))
66 Вызывает ClassesToUnregisterOnShutdown.Add(UIKRigStructViewer::StaticClass()->GetFName())
67 Вызывает PropertyEditorModule.RegisterCustomClassLayout( UIKRigStructWrapperBase::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FIKRigStructWrapperCustomization::MakeInstance))
70 Вызывает ClassesToUnregisterOnShutdown.Add(UIKRigStructWrapperBase::StaticClass()->GetFName())
72 Вызывает PropertyEditorModule.RegisterCustomClassLayout( UIKRigBoneDetails::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FIKRigGenericDetailCustomization::MakeInstance))
75 Вызывает ClassesToUnregisterOnShutdown.Add(UIKRigBoneDetails::StaticClass()->GetFName())
77 Вызывает PropertyEditorModule.RegisterCustomClassLayout( UIKRigEffectorGoal::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FIKRigGenericDetailCustomization::MakeInstance))
80 Вызывает ClassesToUnregisterOnShutdown.Add(UIKRigEffectorGoal::StaticClass()->GetFName())
82 Вызывает PropertyEditorModule.RegisterCustomClassLayout( UIKRetargetBoneDetails::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FIKRetargetBoneDetailCustomization::MakeInstance))
85 Вызывает ClassesToUnregisterOnShutdown.Add(UIKRetargetBoneDetails::StaticClass()->GetFName())
87 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout( "IKRetargetFKChainsOpSettings", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FChainsFKOpCustomization::MakeInstance))
90 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout( "IKRetargetRunIKRigOpSettings", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FRunIKRigOpCustomization::MakeInstance))
93 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout( "IKRetargetIKChainsOpSettings", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FIKChainOpCustomization::MakeInstance))
96 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout( "IKRetargetStrideWarpingOpSettings", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FStrideWarpOpCustomization::MakeInstance))
99 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout( "IKRetargetSpeedPlantingOpSettings", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FSpeedPlantOpCustomization::MakeInstance))
102 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout( "IKRetargetAlignPoleVectorOpSettings", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FPoleVectorOpCustomization::MakeInstance))
105 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout( "IKRetargetAdditivePoseOpSettings", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FAdditivePoseOpCustomization::MakeInstance))
108 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout( "IKRetargetStretchChainOpSettings", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FStretchChainOpCustomization::MakeInstance))
111 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout( "IKRetargetFloorConstraintOpSettings", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FFloorConstraintOpCustomization::MakeInstance))
114 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout( "IKRetargetBlendToSourceOpSettings", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FBlendToSourceOpCustomization::MakeInstance))
117 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout( "IKRetargetOffsetGoalsOpSettings", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FOffsetGoalsOpCustomization::MakeInstance))
120 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout( "IKRetargetScaleGoalsOpSettings", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FScaleGoalsOpCustomization::MakeInstance))
124 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout( "RetargetOverrideSet", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FRetargetOverrideCustomization::MakeInstance))
129 Вызывает UThumbnailManager::Get().RegisterCustomRenderer(UIKRigDefinition::StaticClass(), UIKRigThumbnailRenderer::StaticClass())
130 Вызывает UThumbnailManager::Get().RegisterCustomRenderer(UIKRetargeter::StaticClass(), UIKRetargeterThumbnailRenderer::StaticClass())
```

<a id="sym-70346"></a>

## FIKRigEditor::ShutdownModule

Plugins/Animation/IKRig/Source/IKRigEditor/Private/IKRigEditor.cpp, строка 133 · function

```
void FIKRigEditor::ShutdownModule()
```

AST · строки 133–164

```
135 Вызывает FIKRigCommands::Unregister()
136 Вызывает FIKRigSkeletonCommands::Unregister()
137 Вызывает FIKRetargetCommands::Unregister()
139 Вызывает FEditorModeRegistry::Get().UnregisterMode(FIKRigEditMode::ModeName)
140 Вызывает FEditorModeRegistry::Get().UnregisterMode(FIKRetargetDefaultMode::ModeName)
141 Вызывает FEditorModeRegistry::Get().UnregisterMode(FIKRetargetEditPoseMode::ModeName)
144 Если (FModuleManager::Get().IsModuleLoaded("AssetTools"))
146   Объявляет — IAssetTools& ToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
148   Если (IKRigDefinitionAssetAction.IsValid())
150     Вызывает ToolsModule.UnregisterAssetTypeActions(IKRigDefinitionAssetAction.ToSharedRef())
153   Если (IKRetargeterAssetAction.IsValid())
155     Вызывает ToolsModule.UnregisterAssetTypeActions(IKRetargeterAssetAction.ToSharedRef())
159 Если (UObjectInitialized())
161   Вызывает UThumbnailManager::Get().UnregisterCustomRenderer(UIKRigDefinition::StaticClass())
162   Вызывает UThumbnailManager::Get().UnregisterCustomRenderer(UIKRetargeter::StaticClass())
```

<a id="sym-70347"></a>

## FAssetTypeActions_IKRetargeter::GetSupportedClass

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/AssetTypeActions_IKRetargeter.cpp, строка 18 · function

```
UClass * FAssetTypeActions_IKRetargeter::GetSupportedClass() const
```

Возвращает результат UIKRetargeter::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает UIKRetargeter::StaticClass()
```

<a id="sym-70348"></a>

## FAssetTypeActions_IKRetargeter::OpenAssetEditor

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/AssetTypeActions_IKRetargeter.cpp, строка 23 · function

```
void FAssetTypeActions_IKRetargeter::OpenAssetEditor(const TArray<UObject * > & InObjects,TSharedPtr<IToolkitHost> EditWithinLevelEditor)
```

AST · строки 23–37

```
27 Объявляет — const EToolkitMode::Type Mode = EditWithinLevelEditor.IsValid() ? EToolkitMode::WorldCentric : EToolkitMode::Standalone;
29 Цикл — for (auto ObjIt = InObjects.CreateConstIterator(); ObjIt; ++ObjIt)
31   Если (UIKRetargeter* Asset = Cast<UIKRetargeter>(*ObjIt))
33     Объявляет — TSharedRef<FIKRetargetEditor> NewEditor(new FIKRetargetEditor());
34     Вызывает NewEditor->InitAssetEditor(Mode, EditWithinLevelEditor, Asset)
```

<a id="sym-70349"></a>

## FAssetTypeActions_IKRetargeter::GetThumbnailInfo

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/AssetTypeActions_IKRetargeter.cpp, строка 39 · function

```
UThumbnailInfo * FAssetTypeActions_IKRetargeter::GetThumbnailInfo(UObject * Asset) const
```

AST · строки 39–43

```
41 Объявляет — UIKRetargeter* IKRetargeter = CastChecked<UIKRetargeter>(Asset);
42 Возвращает NewObject<USceneThumbnailInfo>(IKRetargeter, NAME_None, RF_Transactional)
```

<a id="sym-70350"></a>

## FAssetTypeActions_IKRetargeter::ExtendIKRigMenuToMakeRetargeter

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/AssetTypeActions_IKRetargeter.cpp, строка 45 · function

```
void FAssetTypeActions_IKRetargeter::ExtendIKRigMenuToMakeRetargeter()
```

AST · строки 45–88

```
47 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("ContentBrowser.AssetContextMenu.IKRigDefinition");
48 Если (Menu == nullptr)
50   Завершает вызов без значения
53 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
54 Вызывает Section.AddDynamicEntry("CreateIKRetargeter", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { UContentBrowserAssetContextMenuContext* Context = InSection.FindContext<UContentBrowserAssetContextMenuContext>(); if (Context) { if (Context->SelectedAssets.Num() > 0) { InSection.AddMenuEntry( "CreateRetargeter", LOCTEXT("CreateIKRetargeter", "Create IK Retargeter"), LOCTEXT("CreateIKRetargeter_ToolTip", "Creates an IK Retargeter using this IK Rig as the source and target."), FSlateIcon(FIKRigEditorStyle::Get().GetStyleSetName(), "IKRig", "ClassIcon.IKRigDefinition"), FExecuteAction::CreateLambda([InSelectedAssets = Context->SelectedAssets]() { TArray<UObject*> SelectedObjects; SelectedObjects.Reserve(InSelectedAssets.Num()); for (const FAssetData& Asset : InSelectedAssets) { if (UObject* LoadedAsset = Asset.GetAsset()) { SelectedObjects.Add(LoadedAsset); } } for (UObject* SelectedObject : SelectedObjects) { CreateNewIKRetargeterFromIKRig(SelectedObject); } }) ); } } }))
```

<a id="sym-70351"></a>

## FAssetTypeActions_IKRetargeter::ExtendIKRigMenuToMakeRetargeter::__anon8a7e42200102

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/AssetTypeActions_IKRetargeter.cpp, строка 55 · function

```
FAssetTypeActions_IKRetargeter::ExtendIKRigMenuToMakeRetargeter::__anon8a7e42200102(FToolMenuSection& InSection)
```

Лямбда AST · строки 55–87

```
54 Захват лямбды — []
56 Объявляет — UContentBrowserAssetContextMenuContext* Context = InSection.FindContext<UContentBrowserAssetContextMenuContext>();
57 Если (Context)
59   Если (Context->SelectedAssets.Num() > 0)
61     Вызывает InSection.AddMenuEntry( "CreateRetargeter", LOCTEXT("CreateIKRetargeter", "Create IK Retargeter"), LOCTEXT("CreateIKRetargeter_ToolTip", "Creates an IK Retargeter using this IK Rig as the source and target."), FSlateIcon(FIKRigEditorStyle::Get().GetStyleSetName(), "IKRig", "ClassIcon.IKRigDefinition"), FExecuteAction::CreateLambda([InSelectedAssets = Context->SelectedAssets]() { TArray<UObject*> SelectedObjects; SelectedObjects.Reserve(InSelectedAssets.Num()); for (const FAssetData& Asset : InSelectedAssets) { if (UObject* LoadedAsset = Asset.GetAsset()) { SelectedObjects.Add(LoadedAsset); } } for (UObject* SelectedObject : SelectedObjects) { CreateNewIKRetargeterFromIKRig(SelectedObject); } }) )
```

<a id="sym-70352"></a>

## FAssetTypeActions_IKRetargeter::ExtendIKRigMenuToMakeRetargeter::__anon8a7e42200102::__anon8a7e42200202

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/AssetTypeActions_IKRetargeter.cpp, строка 67 · function

```
FAssetTypeActions_IKRetargeter::ExtendIKRigMenuToMakeRetargeter::__anon8a7e42200102::__anon8a7e42200202()
```

Лямбда AST · строки 67–83

```
66 Захват лямбды — [InSelectedAssets = Context->SelectedAssets]
68 Объявляет — TArray<UObject*> SelectedObjects;
69 Вызывает SelectedObjects.Reserve(InSelectedAssets.Num())
71 Перебор — for (const FAssetData& Asset : InSelectedAssets)
73   Если (UObject* LoadedAsset = Asset.GetAsset())
75     Вызывает SelectedObjects.Add(LoadedAsset)
79 Перебор — for (UObject* SelectedObject : SelectedObjects)
81   Вызывает CreateNewIKRetargeterFromIKRig(SelectedObject)
```

<a id="sym-70353"></a>

## FAssetTypeActions_IKRetargeter::CreateNewIKRetargeterFromIKRig

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/AssetTypeActions_IKRetargeter.cpp, строка 90 · function

```
void FAssetTypeActions_IKRetargeter::CreateNewIKRetargeterFromIKRig(UObject * InSelectedObject)
```

AST · строки 90–135

```
93 Объявляет — UIKRigDefinition* IKRigAsset = Cast<UIKRigDefinition>(InSelectedObject);
94 Если (!IKRigAsset)
96   Вызывает UE_LOGF(LogTemp, Error, "CreateNewIKRetargeterFromIKRig: Provided object has to be an IK Rig.")
97   Завершает вызов без значения
101 Объявляет — FString AssetName = InSelectedObject->GetName();
102 Если (AssetName.Len() > 3)
104   Вызывает AssetName.RemoveFromStart("IK_")
108 Объявляет — FString UniquePackageName;
109 Объявляет — FString UniqueAssetName = FString::Printf(TEXT("RTG_%s"), *AssetName);
111 Объявляет — FString PackagePath = InSelectedObject->GetPathName();
112 Объявляет — int32 LastSlashPos = INDEX_NONE;
113 Если (PackagePath.FindLastChar('/', LastSlashPos))
115   Записывает в PackagePath значение PackagePath.Left(LastSlashPos)
118 Записывает в PackagePath значение PackagePath / UniqueAssetName
119 Объявляет — const FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
120 Вызывает AssetToolsModule.Get().CreateUniqueAssetName(PackagePath, TEXT(""), UniquePackageName, UniqueAssetName)
121 Если (UniquePackageName.EndsWith(UniqueAssetName))
123   Записывает в UniquePackageName значение UniquePackageName.LeftChop(UniqueAssetName.Len() + 1)
127 Объявляет — UIKRetargetFactory* Factory = NewObject<UIKRetargetFactory>();
128 Объявляет — UObject* NewAsset = AssetToolsModule.Get().CreateAsset(*UniqueAssetName, *UniquePackageName, nullptr, Factory);
129 Объявляет — const UIKRetargeter* RetargetAsset = Cast<UIKRetargeter>(NewAsset);
132 Объявляет — const UIKRetargeterController* Controller = UIKRetargeterController::GetController(RetargetAsset);
133 Вызывает Controller->SetIKRig(ERetargetSourceOrTarget::Source, IKRigAsset)
134 Вызывает Controller->SetIKRig(ERetargetSourceOrTarget::Target, IKRigAsset)
```

<a id="sym-70354"></a>

## FAssetTypeActions_IKRetargeter::ExtendAnimAssetMenusForBatchRetargeting

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/AssetTypeActions_IKRetargeter.cpp, строка 137 · function

```
void FAssetTypeActions_IKRetargeter::ExtendAnimAssetMenusForBatchRetargeting()
```

AST · строки 137–168

```
139 Объявляет — static const TArray<FName> MenusToExtend { "ContentBrowser.AssetContextMenu.AnimSequence", "ContentBrowser.AssetContextMenu.BlendSpace", "ContentBrowser.AssetContextMenu.PoseAsset", "ContentBrowser.AssetContextMenu.AnimBlueprint", "ContentBrowser.AssetContextMenu.AnimMontage" };
148 Перебор — for (const FName& MenuName : MenusToExtend)
150   Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu(MenuName);
151   Вызывает check(Menu)
153   Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
154   Вызывает Section.AddMenuEntry( "IKRetargetToDifferentSkeleton", LOCTEXT("RetargetAnimation_Label", "Retarget Animations"), LOCTEXT("RetargetAnimation_ToolTip", "Duplicate and retarget animation assets to a different skeleton. Works on sequences, blendspaces, pose assets, montages and animation blueprints."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCurveEditor.TabIcon"), FToolMenuExecuteAction::CreateLambda([](const FToolMenuContext& InContext) { if (const UContentBrowserAssetContextMenuContext* Context = InContext.FindContext<UContentBrowserAssetContextMenuContext>()) { SRetargetAnimAssetsWindow::ShowWindow(Context->LoadSelectedObjects<UObject>()); } }) )
```

<a id="sym-70355"></a>

## FAssetTypeActions_IKRetargeter::ExtendAnimAssetMenusForBatchRetargeting::__anon8a7e42200302

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/AssetTypeActions_IKRetargeter.cpp, строка 160 · function

```
FAssetTypeActions_IKRetargeter::ExtendAnimAssetMenusForBatchRetargeting::__anon8a7e42200302(const FToolMenuContext& InContext)
```

Лямбда AST · строки 160–165

```
159 Захват лямбды — []
161 Если (const UContentBrowserAssetContextMenuContext* Context = InContext.FindContext<UContentBrowserAssetContextMenuContext>())
163   Вызывает SRetargetAnimAssetsWindow::ShowWindow(Context->LoadSelectedObjects<UObject>())
```

<a id="sym-70356"></a>

## FAssetTypeActions_IKRetargeter::GetSubMenus

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/AssetTypeActions_IKRetargeter.cpp, строка 170 · function

```
const TArray<FText> & FAssetTypeActions_IKRetargeter::GetSubMenus() const
```

Границы Ctags · строки 170–177

```
172 Объявляет — static const TArray<FText> SubMenus { LOCTEXT("AnimRetargetingSubMenu", "Retargeting") };
176 Возвращает SubMenus
```

<a id="sym-70357"></a>

## FCurveUtils::LoadCurveValuesFromAnimSequence

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/CurveUtils.cpp, строка 8 · function

```
bool FCurveUtils::LoadCurveValuesFromAnimSequence(const UAnimSequence * InSource,const USkeleton * InSourceSkeleton,TArray<FName> & OutCurveNames,TArray<FFrameTime> & OutFrameTimes,FCurveUtils::FFrameValues & OutCurveValuesPerFrame,TArray<int32> & OutCurveFlags,TArray<FLinearColor> & OutCurveColors)
```

AST · строки 8–45

```
11 Объявляет — TArray<FString> CurveNames;
12 Если (LoadCurveValuesFromAnimSequence(InSource, CurveNames, OutFrameTimes, OutCurveValuesPerFrame))
14   Вызывает OutCurveNames.Reserve(CurveNames.Num())
15   Вызывает OutCurveFlags.Reserve(CurveNames.Num())
16   Вызывает OutCurveColors.Reserve(CurveNames.Num())
18   Объявляет — const IAnimationDataModel* SourceDataModel = InSource->GetDataModel();
20   Перебор — for (const FString& CurveName : CurveNames)
22     Объявляет — const FName CurCurveName(*CurveName);
23     Объявляет — const FAnimationCurveIdentifier CurCurveId = UAnimationCurveIdentifierExtensions::FindCurveIdentifier(InSourceSkeleton, CurCurveName, ERawCurveTrackTypes::RCT_Float);
25     Объявляет — const FFloatCurve* SourceCurve = SourceDataModel->FindFloatCurve(CurCurveId);
26     Если (SourceCurve)
28       Вызывает OutCurveFlags.Add(SourceCurve->GetCurveTypeFlags())
29       Вызывает OutCurveColors.Add(SourceCurve->Color)
31     Иначе
33       Возвращает false
36     Вызывает OutCurveNames.Add(CurCurveName)
39 Иначе
41   Возвращает false
44 Возвращает true
```

<a id="sym-70358"></a>

## FCurveUtils::GetAnimSequenceRate

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/CurveUtils.cpp, строка 47 · function

```
FFrameRate FCurveUtils::GetAnimSequenceRate(const UAnimSequence * InAnimSequence)
```

AST · строки 47–50

```
49 Возвращает InAnimSequence ? InAnimSequence->GetTargetSamplingFrameRate(GetTargetPlatformManager()->GetRunningTargetPlatform()) : FFrameRate()
```

<a id="sym-70359"></a>

## FCurveUtils::LoadCurveValuesFromAnimSequence

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/CurveUtils.cpp, строка 52 · function

```
bool FCurveUtils::LoadCurveValuesFromAnimSequence(const UAnimSequence * InSource,TArray<FString> & OutCurveNames,TArray<FFrameTime> & OutFrameTimes,FFrameValues & OutCurveValuesPerFrame)
```

AST · строки 52–88

```
54 Объявляет — FFramePoses Poses;
56 Объявляет — const TArray<FFloatCurve>& FloatCurves = InSource->GetDataModel()->GetFloatCurves();
58 Если (!FloatCurves.IsEmpty())
60   Вызывает OutFrameTimes.Reserve(FloatCurves[0].FloatCurve.GetNumKeys())
62   Перебор — for (const FFloatCurve& Curve : FloatCurves)
64     Объявляет — const FString CurveName = Curve.GetName().ToString();
66     Если (!Curve.FloatCurve.Keys.IsEmpty())
68       Вызывает OutCurveNames.AddUnique(CurveName)
70       Перебор — for (const FRichCurveKey& Key : Curve.FloatCurve.Keys)
72         Объявляет — const FFrameTime FrameNumber = GetAnimSequenceRate(InSource).AsFrameTime(Key.Time);
73         Объявляет — int32 PoseIndex = OutFrameTimes.Find(FrameNumber);
75         Если (PoseIndex == INDEX_NONE)
77           Записывает в PoseIndex значение OutFrameTimes.Add(FrameNumber)
78           Вызывает Poses.AddDefaulted_GetRef().Reserve(FloatCurves.Num())
81         Вызывает Poses[PoseIndex].Add(CurveName, Key.Value)
87 Возвращает BakeSparseKeys(Poses, OutCurveNames, OutFrameTimes, OutCurveValuesPerFrame)
```

<a id="sym-70360"></a>

## FCurveUtils::BakeSparseKeys

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/CurveUtils.cpp, строка 90 · function

```
bool FCurveUtils::BakeSparseKeys(const FFramePoses & InPoses,const TArray<FString> & InCurveNames,TArray<FFrameTime> & OutFrameTimes,FFrameValues & OutCurveValuesPerFrame)
```

AST · строки 90–160

```
92 Если (InPoses.IsEmpty())
94   Возвращает false
96 Если (InCurveNames.IsEmpty())
98   Возвращает false
100 Если (InPoses.Num() != OutFrameTimes.Num())
102   Возвращает false
106 Объявляет — TArray<FFrameTime> FrameTimesInOrder = OutFrameTimes;
107 Вызывает FrameTimesInOrder.Sort()
109 Вызывает OutCurveValuesPerFrame.Reset(FrameTimesInOrder.Num())
110 Цикл — for (int32 FrameIndex = 0; FrameIndex < OutFrameTimes.Num(); FrameIndex += 1)
112   Вызывает OutCurveValuesPerFrame.AddDefaulted_GetRef().AddZeroed(InCurveNames.Num())
115 Объявляет — TArray<FString> BakedCurves;
116 Вызывает BakedCurves.Reserve(InCurveNames.Num())
119 Цикл — for (int32 FrameIndex = 0; FrameIndex < OutFrameTimes.Num() && BakedCurves.Num() < InCurveNames.Num(); FrameIndex += 1)
121   Объявляет — const int32 ActualFrameIndex = OutFrameTimes.Find(FrameTimesInOrder[FrameIndex]);
123   Перебор — for (const TPair<FString, float>& Keyframe : InPoses[ActualFrameIndex])
125     Объявляет — const FString& CurveName = Keyframe.Key;
127     Если (BakedCurves.Contains(CurveName))
129       Переходит к следующей итерации — continue;
131     Вызывает BakedCurves.Add(CurveName)
133     Объявляет — const float CurveValue = Keyframe.Value;
134     Объявляет — const int32 CurveIndex = InCurveNames.Find(CurveName);
136     Вызывает SparseBakeCurve(CurveName, CurveIndex, CurveValue, OutCurveValuesPerFrame, FrameTimesInOrder, FrameIndex, InPoses, OutFrameTimes, ActualFrameIndex)
138     Если (BakedCurves.Num() == InCurveNames.Num())
140       Выходит из ближайшего цикла или switch — break;
145 Записывает в OutFrameTimes значение FrameTimesInOrder
147 Если (OutCurveValuesPerFrame.Num() != OutFrameTimes.Num())
149   Возвращает false
151 Если (OutCurveValuesPerFrame[0].Num() != InCurveNames.Num())
153   Возвращает false
155 Если (OutCurveValuesPerFrame.Last().Num() != InCurveNames.Num())
157   Возвращает false
159 Возвращает true
```

<a id="sym-70361"></a>

## FCurveUtils::SparseBakeCurve

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/CurveUtils.cpp, строка 162 · function

```
void FCurveUtils::SparseBakeCurve(const FString & InCurveName,int32 InCurveIndex,float InCurveValue,FFrameValues & OutCurveValuesPerFrame,const TArray<FFrameTime> & InFrameTimesInOrder,int32 InFrameIndex,const FFramePoses & InPoses,const TArray<FFrameTime> & InFrameTimes,const int32 InActualFrameIndex)
```

AST · строки 162–209

```
166 Цикл — for (int32 BakeFrameIndex = 0; BakeFrameIndex <= InFrameIndex; BakeFrameIndex += 1)
168   Записывает в OutCurveValuesPerFrame[BakeFrameIndex][InCurveIndex] значение InCurveValue
171 Объявляет — float LastKeyedValue = InCurveValue;
172 Объявляет — int32 LastKeyedFrameIndex = InFrameIndex;
173 Объявляет — int32 ActualLastKeyedFrameIndex = InActualFrameIndex;
176 Цикл — for (int32 BakeFrameIndex = InFrameIndex + 1; BakeFrameIndex < InFrameTimes.Num(); BakeFrameIndex += 1)
178   Объявляет — const int32 ActualBakeFrameIndex = InFrameTimes.Find(InFrameTimesInOrder[BakeFrameIndex]);
181   Если (InPoses[ActualBakeFrameIndex].Contains(InCurveName))
184     Записывает в OutCurveValuesPerFrame[BakeFrameIndex][InCurveIndex] значение InPoses[ActualBakeFrameIndex][InCurveName]
185     Записывает в LastKeyedValue значение OutCurveValuesPerFrame[BakeFrameIndex][InCurveIndex].Get(0)
188     Если (BakeFrameIndex > LastKeyedFrameIndex + 1)
191       Цикл — for (int32 LerpFrameIndex = LastKeyedFrameIndex + 1; LerpFrameIndex < BakeFrameIndex; LerpFrameIndex += 1)
193         Объявляет — const double LerpAlpha = (InFrameTimesInOrder[LerpFrameIndex].AsDecimal() - InFrameTimesInOrder[LastKeyedFrameIndex].AsDecimal()) / (InFrameTimesInOrder[BakeFrameIndex].AsDecimal() - InFrameTimesInOrder[LastKeyedFrameIndex].AsDecimal());
194         Объявляет — const double LerpValue = FMath::Lerp(InPoses[ActualLastKeyedFrameIndex][InCurveName], InPoses[ActualBakeFrameIndex][InCurveName], LerpAlpha);
196         Записывает в OutCurveValuesPerFrame[LerpFrameIndex][InCurveIndex] значение static_cast<float>(LerpValue)
199     Записывает в LastKeyedFrameIndex значение BakeFrameIndex
200     Записывает в ActualLastKeyedFrameIndex значение ActualBakeFrameIndex
202   Иначе
206     Записывает в OutCurveValuesPerFrame[BakeFrameIndex][InCurveIndex] значение LastKeyedValue
```

<a id="sym-70362"></a>

## FCurveUtils::LoadCurveValuesFromAnimSequence

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/CurveUtils.h, строка 29 · prototype

```
bool FCurveUtils::LoadCurveValuesFromAnimSequence(const UAnimSequence * InSource,const USkeleton * InSourceSkeleton,TArray<FName> & OutCurveNames,TArray<FFrameTime> & OutFrameTimes,FCurveUtils::FFrameValues & OutCurveValuesPerFrame,TArray<int32> & OutCurveFlags,TArray<FLinearColor> & OutCurveColors)
```

[Разбор связанной реализации](symbols-0071.md#sym-70357)

Комментарий исходника

```
Load curve values from animation sequence
```

<a id="sym-70363"></a>

## FCurveUtils::GetAnimSequenceRate

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/CurveUtils.h, строка 34 · prototype

```
FFrameRate FCurveUtils::GetAnimSequenceRate(const UAnimSequence * AnimSequence)
```

[Разбор связанной реализации](symbols-0071.md#sym-70358)

Комментарий исходника

```
Get the frame rate for the animation sequence
```

<a id="sym-70364"></a>

## FCurveUtils::LoadCurveValuesFromAnimSequence

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/CurveUtils.h, строка 38 · prototype

```
bool FCurveUtils::LoadCurveValuesFromAnimSequence(const UAnimSequence * InSource,TArray<FString> & OutCurveNames,TArray<FFrameTime> & OutFrameTimes,FFrameValues & OutCurveValuesPerFrame)
```

[Разбор связанной реализации](symbols-0071.md#sym-70359)

<a id="sym-70365"></a>

## FCurveUtils::BakeSparseKeys

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/CurveUtils.h, строка 41 · prototype

```
bool FCurveUtils::BakeSparseKeys(const FFramePoses & InPoses,const TArray<FString> & InCurveNames,TArray<FFrameTime> & OutFrameTimes,FFrameValues & OutCurveValuesPerFrame)
```

[Разбор связанной реализации](symbols-0071.md#sym-70360)

<a id="sym-70366"></a>

## FCurveUtils::SparseBakeCurve

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/CurveUtils.h, строка 42 · prototype

```
void FCurveUtils::SparseBakeCurve(const FString & InCurveName,int32 InCurveIndex,float InCurveValue,FFrameValues & OutCurveValuesPerFrame,const TArray<FFrameTime> & InFrameTimesInOrder,int32 InFrameIndex,const FFramePoses & InPoses,const TArray<FFrameTime> & InFrameTimes,const int32 InActualFrameIndex)
```

[Разбор связанной реализации](symbols-0071.md#sym-70361)

<a id="sym-70367"></a>

## FAnimNode_PreviewRetargetPose::CacheBones_AnyThread

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetAnimInstance.cpp, строка 12 · function

```
void FAnimNode_PreviewRetargetPose::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

AST с фрагментами · строки 12–51

```
14 Фрагмент с неоднозначным синтаксисом — DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(CacheBones_AnyThread) const
16 Объявляет — FBoneContainer& RequiredBones = Context.AnimInstanceProxy->GetRequiredBones();
17 Если (!RequiredBones.IsValid())
19   Завершает вызов без значения
22 Если (!Context.AnimInstanceProxy->GetSkelMeshComponent()->GetSkeletalMeshAsset())
24   Завершает вызов без значения
28 Вызывает RequiredBoneToMeshBoneMap.Reset()
30 Объявляет — const FReferenceSkeleton& RefSkeleton = RequiredBones.GetReferenceSkeleton();
31 Объявляет — const FReferenceSkeleton& TargetSkeleton = Context.AnimInstanceProxy->GetSkelMeshComponent()->GetSkeletalMeshAsset()->GetRefSkeleton();
32 Объявляет — const TArray<FBoneIndexType>& RequiredBonesArray = RequiredBones.GetBoneIndicesArray();
33 Цикл — for (int32 RequiredBoneIndex = 0; RequiredBoneIndex < RequiredBonesArray.Num(); ++RequiredBoneIndex)
35   Объявляет — const FBoneIndexType ReqBoneIndex = RequiredBonesArray[RequiredBoneIndex];
36   Если (ReqBoneIndex == INDEX_NONE)
38     Переходит к следующей итерации — continue;
41   Объявляет — const FName BoneName = RefSkeleton.GetBoneName(ReqBoneIndex);
42   Объявляет — const int32 TargetBoneIndex = TargetSkeleton.FindBoneIndex(BoneName);
43   Если (TargetBoneIndex == INDEX_NONE)
45     Переходит к следующей итерации — continue;
49   Вызывает RequiredBoneToMeshBoneMap.Emplace(TargetBoneIndex)
```

<a id="sym-70368"></a>

## FAnimNode_PreviewRetargetPose::Evaluate_AnyThread

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetAnimInstance.cpp, строка 53 · function

```
void FAnimNode_PreviewRetargetPose::Evaluate_AnyThread(FPoseContext & Output)
```

AST с фрагментами · строки 53–126

```
55 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Evaluate_AnyThread)
56 Вызывает ANIM_MT_SCOPE_CYCLE_COUNTER_VERBOSE(PreviewRetargetPose, !IsInGameThread())
58 Вызывает Output.Pose.ResetToRefPose()
60 Если (!IKRetargeterAsset)
62   Завершает вызов без значения
65 Объявляет — const FIKRetargetPose* RetargetPose = IKRetargeterAsset->GetCurrentRetargetPose(SourceOrTarget);
66 Если (!RetargetPose)
68   Завершает вызов без значения
73 Объявляет — const FReferenceSkeleton& RefSkeleton = Output.AnimInstanceProxy->GetSkelMeshComponent()->GetSkeletalMeshAsset()->GetRefSkeleton();
74 Объявляет — const TArray<FTransform>& RefPose = RefSkeleton.GetRefBonePose();
75 Записывает в RetargetLocalPose значение RefPose
76 Перебор — for (const TTuple<FName, FQuat>& BoneDelta : RetargetPose->GetAllDeltaRotations())
78   Объявляет — const int32 BoneIndex = RefSkeleton.FindBoneIndex(BoneDelta.Key);
79   Если (BoneIndex != INDEX_NONE)
81     Объявляет — FTransform& LocalBoneTransform = RetargetLocalPose[BoneIndex];
82     Вызывает LocalBoneTransform.SetRotation(LocalBoneTransform.GetRotation() * BoneDelta.Value)
87 Вызывает FAnimationRuntime::FillUpComponentSpaceTransforms(RefSkeleton, RetargetLocalPose, RetargetGlobalPose)
90 Объявляет — const UIKRetargeterController* Controller = UIKRetargeterController::GetController(IKRetargeterAsset);
91 Объявляет — const FName PelvisBoneName = Controller->GetPelvisBone(SourceOrTarget);
92 Объявляет — const int32 PelvisBoneIndex = RefSkeleton.FindBoneIndex(PelvisBoneName);
93 Если (PelvisBoneIndex != INDEX_NONE)
95   Объявляет — FTransform& RootTransform = RetargetGlobalPose[PelvisBoneIndex];
96   Вызывает RootTransform.AddToTranslation(RetargetPose->GetRootTranslationDelta())
99   Объявляет — const int32 ParentIndex = RefSkeleton.GetParentIndex(PelvisBoneIndex);
100   Если (ParentIndex == INDEX_NONE)
102     Записывает в RetargetLocalPose[PelvisBoneIndex] значение RootTransform
104   Иначе
106     Объявляет — const FTransform& ChildGlobalTransform = RetargetGlobalPose[PelvisBoneIndex];
107     Объявляет — const FTransform& ParentGlobalTransform = RetargetGlobalPose[ParentIndex];
108     Записывает в RetargetLocalPose[PelvisBoneIndex] значение ChildGlobalTransform.GetRelativeTransform(ParentGlobalTransform)
113 Вызывает FAnimationRuntime::FillUpComponentSpaceTransforms(RefSkeleton, RetargetLocalPose, RetargetGlobalPose)
116 Объявляет — const int32 NumBones = Output.Pose.GetNumBones();
117 Цикл — for (int32 Index = 0; Index<NumBones; ++Index)
119   Объявляет — FCompactPoseBoneIndex BoneIndex(Index);
120   Объявляет — const int32 MeshBoneIndex = RequiredBoneToMeshBoneMap[Index];
122   Вызывает BlendTransform<ETransformBlendMode::Overwrite>(RefPose[MeshBoneIndex], Output.Pose[BoneIndex], 1.f - RetargetPoseBlend)
123   Вызывает BlendTransform<ETransformBlendMode::Accumulate>(RetargetLocalPose[MeshBoneIndex], Output.Pose[BoneIndex], RetargetPoseBlend)
124   Вызывает Output.Pose.NormalizeRotations()
```

<a id="sym-70369"></a>

## UIKRetargetAnimInstance::UIKRetargetAnimInstance

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetAnimInstance.cpp, строка 128 · function

```
UIKRetargetAnimInstance::UIKRetargetAnimInstance(const FObjectInitializer & ObjectInitializer)
```

AST · строки 128–132

```
129 Инициализирует — : Super(ObjectInitializer)
131 Записывает в bUseMultiThreadedAnimationUpdate значение false
```

<a id="sym-70370"></a>

## UIKRetargetAnimInstance::SetRetargetMode

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetAnimInstance.cpp, строка 134 · function

```
void UIKRetargetAnimInstance::SetRetargetMode(const ERetargeterOutputMode & InOutputMode)
```

AST · строки 134–138

```
136 Объявляет — FIKRetargetAnimInstanceProxy& Proxy = GetProxyOnGameThread<FIKRetargetAnimInstanceProxy>();
137 Вызывает Proxy.SetRetargetMode(InOutputMode)
```

<a id="sym-70371"></a>

## UIKRetargetAnimInstance::SetRetargetPoseBlend

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetAnimInstance.cpp, строка 140 · function

```
void UIKRetargetAnimInstance::SetRetargetPoseBlend(const float & RetargetPoseBlend)
```

AST · строки 140–144

```
142 Объявляет — FIKRetargetAnimInstanceProxy& Proxy = GetProxyOnGameThread<FIKRetargetAnimInstanceProxy>();
143 Вызывает Proxy.SetRetargetPoseBlend(RetargetPoseBlend)
```

<a id="sym-70372"></a>

## UIKRetargetAnimInstance::ConfigureAnimInstance

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetAnimInstance.cpp, строка 146 · function

```
void UIKRetargetAnimInstance::ConfigureAnimInstance(const ERetargetSourceOrTarget & InSourceOrTarget,UIKRetargeter * InAsset,TWeakObjectPtr<USkeletalMeshComponent> InSourceMeshComponent)
```

AST · строки 146–153

```
151 Объявляет — FIKRetargetAnimInstanceProxy& Proxy = GetProxyOnGameThread<FIKRetargetAnimInstanceProxy>();
152 Вызывает Proxy.ConfigureAnimInstance(InSourceOrTarget, InAsset, InSourceMeshComponent)
```

<a id="sym-70373"></a>

## UIKRetargetAnimInstance::SetOverrideSets

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetAnimInstance.cpp, строка 155 · function

```
void UIKRetargetAnimInstance::SetOverrideSets(const TArray<FName> & InOverrideSets)
```

AST · строки 155–159

```
157 Записывает в RetargetNode.bUseCustomOverrideSets значение !InOverrideSets.IsEmpty()
158 Записывает в RetargetNode.OverrideSetsToApply значение InOverrideSets
```

<a id="sym-70374"></a>

## UIKRetargetAnimInstance::GetRetargetProcessor

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetAnimInstance.cpp, строка 161 · function

```
FIKRetargetProcessor * UIKRetargetAnimInstance::GetRetargetProcessor()
```

Возвращает результат RetargetNode.GetRetargetProcessor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–164

```
163 Возвращает RetargetNode.GetRetargetProcessor()
```

<a id="sym-70375"></a>

## UIKRetargetAnimInstance::GetRetargetAnimNode

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetAnimInstance.cpp, строка 166 · function

```
const FAnimNode_RetargetPoseFromMesh & UIKRetargetAnimInstance::GetRetargetAnimNode()
```

Границы Ctags · строки 166–169

```
168 Возвращает RetargetNode
```

<a id="sym-70376"></a>

## UIKRetargetAnimInstance::ForceInitializeProcessor

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetAnimInstance.cpp, строка 171 · function

```
void UIKRetargetAnimInstance::ForceInitializeProcessor(USkeletalMeshComponent * TargetComponent)
```

AST · строки 171–175

```
173 Вызывает RetargetNode.IKRetargeterAsset->IncrementVersion()
174 Вызывает RetargetNode.EnsureProcessorIsInitialized(TargetComponent)
```

<a id="sym-70377"></a>

## UIKRetargetAnimInstance::CreateAnimInstanceProxy

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetAnimInstance.cpp, строка 177 · function

```
FAnimInstanceProxy * UIKRetargetAnimInstance::CreateAnimInstanceProxy()
```

AST · строки 177–181

```
179 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/IKRig"))
180 Возвращает new FIKRetargetAnimInstanceProxy(this, &PreviewPoseNode, &RetargetNode)
```

<a id="sym-70378"></a>

## FIKRetargetAnimInstanceProxy::FIKRetargetAnimInstanceProxy

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetAnimInstanceProxy.cpp, строка 10 · function

```
FIKRetargetAnimInstanceProxy::FIKRetargetAnimInstanceProxy(UAnimInstance * InAnimInstance,FAnimNode_PreviewRetargetPose * InPreviewPoseNode,FAnimNode_RetargetPoseFromMesh * InRetargetNode)
```

AST · строки 10–21

```
14 Инициализирует — : FAnimPreviewInstanceProxy(InAnimInstance), PreviewPoseNode(InPreviewPoseNode), RetargetNode(InRetargetNode), OutputMode(ERetargeterOutputMode::EditRetargetPose)
20 Записывает в bIgnoreRootMotion значение true
```

<a id="sym-70379"></a>

## FIKRetargetAnimInstanceProxy::Initialize

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetAnimInstanceProxy.cpp, строка 23 · function

```
void FIKRetargetAnimInstanceProxy::Initialize(UAnimInstance * InAnimInstance)
```

AST · строки 23–31

```
25 Вызывает FAnimPreviewInstanceProxy::Initialize(InAnimInstance)
26 Вызывает PreviewPoseNode->InputPose.SetLinkNode(RetargetNode)
28 Объявляет — FAnimationInitializeContext InitContext(this);
29 Вызывает PreviewPoseNode->Initialize_AnyThread(InitContext)
30 Вызывает RetargetNode->Initialize_AnyThread(InitContext)
```

<a id="sym-70380"></a>

## FIKRetargetAnimInstanceProxy::CacheBones

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetAnimInstanceProxy.cpp, строка 33 · function

```
void FIKRetargetAnimInstanceProxy::CacheBones()
```

AST · строки 33–43

```
35 Если (bBoneCachesInvalidated)
37   Объявляет — FAnimationCacheBonesContext Context(this);
38   Вызывает SingleNode.CacheBones_AnyThread(Context)
39   Вызывает RetargetNode->CacheBones_AnyThread(Context)
40   Вызывает PreviewPoseNode->CacheBones_AnyThread(Context)
41   Записывает в bBoneCachesInvalidated значение false
```

<a id="sym-70381"></a>

## FIKRetargetAnimInstanceProxy::Evaluate

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetAnimInstanceProxy.cpp, строка 45 · function

```
bool FIKRetargetAnimInstanceProxy::Evaluate(FPoseContext & Output)
```

AST · строки 45–76

```
47 Если (PreviewPoseNode->IKRetargeterAsset)
49   Записывает в bIgnoreRootLock значение PreviewPoseNode->IKRetargeterAsset->bIgnoreRootLockInPreview
52 Выбор ветви — switch (OutputMode)
54   Ветка ERetargeterOutputMode::RunRetarget
56     Если (SourceOrTarget == ERetargetSourceOrTarget::Source)
58       Вызывает FAnimPreviewInstanceProxy::Evaluate(Output)
60     Иначе
62       Вызывает RetargetNode->Evaluate_AnyThread(Output)
64     Выходит из ближайшего цикла или switch — break;
66   Ветка ERetargeterOutputMode::EditRetargetPose
68     Вызывает PreviewPoseNode->Evaluate_AnyThread(Output)
69     Выходит из ближайшего цикла или switch — break;
71   Ветка default
72     Вызывает checkNoEntry()
75 Возвращает true
```

<a id="sym-70382"></a>

## FIKRetargetAnimInstanceProxy::GetCustomRootNode

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetAnimInstanceProxy.cpp, строка 78 · function

```
FAnimNode_Base * FIKRetargetAnimInstanceProxy::GetCustomRootNode()
```

AST · строки 78–81

```
80 Возвращает PreviewPoseNode
```

<a id="sym-70383"></a>

## FIKRetargetAnimInstanceProxy::GetCustomNodes

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetAnimInstanceProxy.cpp, строка 83 · function

```
void FIKRetargetAnimInstanceProxy::GetCustomNodes(TArray<FAnimNode_Base * > & OutNodes)
```

AST · строки 83–87

```
85 Вызывает OutNodes.Add(RetargetNode)
86 Вызывает OutNodes.Add(PreviewPoseNode)
```

<a id="sym-70384"></a>

## FIKRetargetAnimInstanceProxy::UpdateAnimationNode

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetAnimInstanceProxy.cpp, строка 89 · function

```
void FIKRetargetAnimInstanceProxy::UpdateAnimationNode(const FAnimationUpdateContext & InContext)
```

AST · строки 89–100

```
91 Если (CurrentAsset != nullptr)
93   Вызывает FAnimPreviewInstanceProxy::UpdateAnimationNode(InContext)
95 Иначе
97   Вызывает PreviewPoseNode->Update_AnyThread(InContext)
98   Вызывает RetargetNode->Update_AnyThread(InContext)
```

<a id="sym-70385"></a>

## FIKRetargetAnimInstanceProxy::ConfigureAnimInstance

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetAnimInstanceProxy.cpp, строка 102 · function

```
void FIKRetargetAnimInstanceProxy::ConfigureAnimInstance(const ERetargetSourceOrTarget & InSourceOrTarget,UIKRetargeter * InIKRetargetAsset,TWeakObjectPtr<USkeletalMeshComponent> InSourceMeshComponent)
```

AST · строки 102–122

```
107 Записывает в SourceOrTarget значение InSourceOrTarget
109 Записывает в PreviewPoseNode->SourceOrTarget значение InSourceOrTarget
110 Записывает в PreviewPoseNode->IKRetargeterAsset значение InIKRetargetAsset
112 Если (SourceOrTarget == ERetargetSourceOrTarget::Target)
114   Записывает в RetargetNode->IKRetargeterAsset значение InIKRetargetAsset
115   Записывает в RetargetNode->RetargetFrom значение ERetargetSourceMode::CustomSkeletalMeshComponent
116   Записывает в RetargetNode->SourceMeshComponent значение InSourceMeshComponent
117   Если (FIKRetargetProcessor* Processor = RetargetNode->GetRetargetProcessor())
119     Вызывает Processor->SetNeedsInitialized()
```

<a id="sym-70386"></a>

## FIKRetargetAnimInstanceProxy::SetRetargetMode

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetAnimInstanceProxy.cpp, строка 124 · function

```
void FIKRetargetAnimInstanceProxy::SetRetargetMode(const ERetargeterOutputMode & InOutputMode)
```

AST · строки 124–132

```
126 Записывает в OutputMode значение InOutputMode
128 Если (FIKRetargetProcessor* Processor = RetargetNode->GetRetargetProcessor())
130   Вызывает Processor->SetNeedsInitialized()
```

<a id="sym-70387"></a>

## FIKRetargetAnimInstanceProxy::SetRetargetPoseBlend

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetAnimInstanceProxy.cpp, строка 134 · function

```
void FIKRetargetAnimInstanceProxy::SetRetargetPoseBlend(const float & InRetargetPoseBlend) const
```

Выполняет присваивание PreviewPoseNode->RetargetPoseBlend из InRetargetPoseBlend. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 134–137

```
136 Записывает в PreviewPoseNode->RetargetPoseBlend значение InRetargetPoseBlend
```

<a id="sym-70388"></a>

## FIKRetargetApplicationMode::FIKRetargetApplicationMode

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetApplicationMode.cpp, строка 21 · function

```
FIKRetargetApplicationMode::FIKRetargetApplicationMode(TSharedRef<FWorkflowCentricApplication> InHostingApp,TSharedRef<IPersonaPreviewScene> InPreviewScene)
```

AST · строки 21–123

```
24 Инициализирует — : FApplicationMode(IKRetargetApplicationModes::IKRetargetApplicationMode)
26 Записывает в IKRetargetEditorPtr значение StaticCastSharedRef<FIKRetargetEditor>(InHostingApp)
27 Объявляет — TSharedRef<FIKRetargetEditor> IKRetargetEditor = StaticCastSharedRef<FIKRetargetEditor>(InHostingApp);
29 Объявляет — FPersonaViewportArgs ViewportArgs(InPreviewScene);
30 Записывает в ViewportArgs.bAlwaysShowTransformToolbar значение true
31 Записывает в ViewportArgs.bShowStats значение false
32 Записывает в ViewportArgs.bShowTurnTable значение false
33 Записывает в ViewportArgs.ContextName значение TEXT("IKRetargetEditor.Viewport")
34 Записывает в ViewportArgs.OnViewportCreated значение FOnViewportCreated::CreateSP(IKRetargetEditor, &FIKRetargetEditor::HandleViewportCreated)
37 Объявляет — FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona");
38 Вызывает TabFactories.RegisterFactory(PersonaModule.CreatePersonaViewportTabFactory(InHostingApp, ViewportArgs))
39 Вызывает TabFactories.RegisterFactory(PersonaModule.CreateDetailsTabFactory(InHostingApp, FOnDetailsCreated::CreateSP(&IKRetargetEditor.Get(), &FIKRetargetEditor::HandleDetailsCreated)))
40 Вызывает TabFactories.RegisterFactory(PersonaModule.CreateAdvancedPreviewSceneTabFactory(InHostingApp, IKRetargetEditor->GetPersonaToolkit()->GetPreviewScene()))
43 Вызывает TabFactories.RegisterFactory(MakeShared<FIKRetargetAssetBrowserTabSummoner>(IKRetargetEditor))
44 Вызывает TabFactories.RegisterFactory(MakeShared<FIKRetargetOutputLogTabSummoner>(IKRetargetEditor))
45 Вызывает TabFactories.RegisterFactory(MakeShared<FIKRetargetHierarchyTabSummoner>(IKRetargetEditor))
46 Вызывает TabFactories.RegisterFactory(MakeShared<FIKRetargetOpStackTabSummoner>(IKRetargetEditor))
47 Вызывает TabFactories.RegisterFactory(MakeShared<FIKRetargetOverridesTabSummoner>(IKRetargetEditor))
48 Вызывает TabFactories.RegisterFactory(MakeShared<FIKRetargetVariablesTabSummoner>(IKRetargetEditor))
51 Записывает в TabLayout значение FTabManager::NewLayout("Standalone_IKRetargetEditor_Layout_v1.022") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter() ->SetSizeCoefficient(0.8f) ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewSplitter() //->SetSizeCoefficient(0.8f) ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewSplitter() ->SetSizeCoefficient(0.2f) ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.6f) ->AddTab(FIKRetargetOpStackTabSummoner::TabID, ETabState::OpenedTab) ->AddTab(FIKRetargetHierarchyTabSummoner::TabID, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.4f) ->AddTab(FIKRetargetAssetBrowserTabSummoner::TabID, ETabState::OpenedTab) ->AddTab(FIKRetargetOverridesTabSummoner::TabID, ETabState::OpenedTab) ->AddTab(FIKRetargetVariablesTabSummoner::TabID, ETabState::OpenedTab) ) ) ->Split ( FTabManager::NewSplitter() ->SetSizeCoefficient(0.8f) ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.9f) ->SetHideTabWell(true) ->AddTab(FPersonaTabs::PreviewViewportID, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.1f) ->AddTab(FIKRetargetOutputLogTabSummoner::TabID, ETabState::OpenedTab) ) ) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.2f) ->AddTab(FPersonaTabs::DetailsID, ETabState::OpenedTab) ->AddTab(FPersonaTabs::AdvancedPreviewSceneSettingsID, ETabState::OpenedTab) ->SetForegroundTab(FPersonaTabs::DetailsID) ) ) )
119 Вызывает PersonaModule.OnRegisterTabs().Broadcast(TabFactories, InHostingApp)
120 Записывает в LayoutExtender значение MakeShared<FLayoutExtender>()
121 Вызывает PersonaModule.OnRegisterLayoutExtensions().Broadcast(*LayoutExtender.Get())
122 Вызывает TabLayout->ProcessExtensions(*LayoutExtender.Get())
```

<a id="sym-70389"></a>

## FIKRetargetApplicationMode::RegisterTabFactories

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetApplicationMode.cpp, строка 125 · function

```
void FIKRetargetApplicationMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

AST · строки 125–130

```
127 Объявляет — TSharedPtr<FIKRetargetEditor> IKRigEditor = IKRetargetEditorPtr.Pin();
128 Вызывает IKRigEditor->RegisterTabSpawners(InTabManager.ToSharedRef())
129 Вызывает IKRigEditor->PushTabFactories(TabFactories)
```

<a id="sym-70390"></a>

## FIKRetargetAssetBrowserTabSummoner::FIKRetargetAssetBrowserTabSummoner

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetAssetBrowserTabSummoner.cpp, строка 13 · function

```
FIKRetargetAssetBrowserTabSummoner::FIKRetargetAssetBrowserTabSummoner(const TSharedRef<FIKRetargetEditor> & InRetargetEditor)
```

AST · строки 13–24

```
14 Инициализирует — : FWorkflowTabFactory(TabID, InRetargetEditor), IKRetargetEditor(InRetargetEditor)
17 Записывает в bIsSingleton значение true
19 Записывает в TabLabel значение LOCTEXT("IKRetargetAssetBrowserTabLabel", "Asset Browser")
20 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.TabIcon")
22 Записывает в ViewMenuDescription значение LOCTEXT("IKRetargetAssetBrowser_ViewMenu_Desc", "Asset Browser")
23 Записывает в ViewMenuTooltip значение LOCTEXT("IKRetargetAssetBrowser_ViewMenu_ToolTip", "Show the Asset Browser Tab")
```

<a id="sym-70391"></a>

## FIKRetargetAssetBrowserTabSummoner::CreateTabToolTipWidget

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetAssetBrowserTabSummoner.cpp, строка 26 · function

```
TSharedPtr<SToolTip> FIKRetargetAssetBrowserTabSummoner::CreateTabToolTipWidget(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 26–29

```
28 Возвращает IDocumentation::Get()->CreateToolTip(LOCTEXT("IKRetargetAssetBrowserTooltip", "Select an animation asset to preview the retarget results."), NULL, TEXT("Shared/Editors/Persona"), TEXT("IKRetargetAssetBrowser_Window"))
```

<a id="sym-70392"></a>

## FIKRetargetAssetBrowserTabSummoner::CreateTabBody

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetAssetBrowserTabSummoner.cpp, строка 31 · function

```
TSharedRef<SWidget> FIKRetargetAssetBrowserTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 31–34

```
33 Возвращает SNew(SIKRetargetAssetBrowser, IKRetargetEditor.Pin()->GetController())
```

<a id="sym-70393"></a>

## UIKRetargetBatchOperation::GenerateAssetLists

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetBatchOperation.cpp, строка 35 · function

```
int32 UIKRetargetBatchOperation::GenerateAssetLists(const FIKRetargetBatchOperationContext & Context)
```

AST · строки 35–117

```
38 Вызывает AnimationAssetsToRetarget.Reset()
39 Вызывает AnimBlueprintsToRetarget.Reset()
41 Перебор — for (TWeakObjectPtr<UObject> AssetPtr : Context.AssetsToRetarget)
43   Если (!AssetPtr.IsValid())
45     Переходит к следующей итерации — continue;
47   Объявляет — UObject* Asset = AssetPtr.Get();
48   Если (UAnimationAsset* AnimAsset = Cast<UAnimationAsset>(Asset))
50     Вызывает AnimationAssetsToRetarget.AddUnique(AnimAsset)
54     Если (UAnimMontage* AnimMontage = Cast<UAnimMontage>(AnimAsset))
57       Перебор — for (const FSlotAnimationTrack& Track: AnimMontage->SlotAnimTracks)
59         Перебор — for (const FAnimSegment& Segment: Track.AnimTrack.AnimSegments)
61           Если (Segment.IsValid() && Segment.GetAnimReference())
63             Вызывает AnimationAssetsToRetarget.AddUnique(Segment.GetAnimReference())
69       Если (AnimMontage->PreviewBasePose)
71         Вызывает AnimationAssetsToRetarget.AddUnique(AnimMontage->PreviewBasePose)
75   Иначе
75     Если (UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(Asset))
78       Объявляет — UAnimBlueprint* ParentBP = (AnimBlueprint->ParentClass && AnimBlueprint->ParentClass->ClassGeneratedBy) ? Cast<UAnimBlueprint>(AnimBlueprint->ParentClass->ClassGeneratedBy) : nullptr;
81       Цикл с условием — while (ParentBP)
83         Вызывает AnimBlueprintsToRetarget.AddUnique(ParentBP)
84         Записывает в ParentBP значение (ParentBP->ParentClass && ParentBP->ParentClass->ClassGeneratedBy) ? Cast<UAnimBlueprint>(ParentBP->ParentClass->ClassGeneratedBy) : nullptr
89       Вызывает AnimBlueprintsToRetarget.AddUnique(AnimBlueprint)
93 Если (Context.bIncludeReferencedAssets)
97   Перебор — for (UAnimBlueprint* AnimBlueprint : AnimBlueprintsToRetarget)
99     Если (IsValid(AnimBlueprint) && AnimBlueprint->GetAnimBlueprintGeneratedClass() != nullptr)
101       Вызывает GetAllAnimationSequencesReferredInBlueprint(AnimBlueprint, AnimationAssetsToRetarget)
105   Объявляет — int32 AssetIndex = 0;
106   Цикл с условием — while (AssetIndex < AnimationAssetsToRetarget.Num())
108     Объявляет — UAnimationAsset* AnimAsset = AnimationAssetsToRetarget[AssetIndex++];
109     Если (IsValid(AnimAsset))
111       Вызывает AnimAsset->HandleAnimReferenceCollection(AnimationAssetsToRetarget, true)
116 Возвращает AnimationAssetsToRetarget.Num() + AnimBlueprintsToRetarget.Num()
```

<a id="sym-70394"></a>

## UIKRetargetBatchOperation::DuplicateRetargetAssets

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetBatchOperation.cpp, строка 119 · function

```
void UIKRetargetBatchOperation::DuplicateRetargetAssets(const FIKRetargetBatchOperationContext & Context,FScopedSlowTask & Progress)
```

AST · строки 119–220

```
123 Вызывает Progress.EnterProgressFrame(1.f, FText(LOCTEXT("DuplicatingBatchRetarget", "Duplicating animation assets...")))
125 Объявляет — UPackage* DestinationPackage = Context.TargetMesh->GetOutermost();
127 Объявляет — TArray<UAnimationAsset*> AnimationAssetsToDuplicate = AnimationAssetsToRetarget;
128 Объявляет — TArray<UAnimBlueprint*> AnimBlueprintsToDuplicate = AnimBlueprintsToRetarget;
131 Перебор — for (TPair<UAnimationAsset*, UAnimationAsset*>& Pair : RemappedAnimAssets)
133   Вызывает AnimationAssetsToDuplicate.Remove(Pair.Key)
137 Перебор — for (UAnimationAsset* Asset : AnimationAssetsToDuplicate)
139   Если (Progress.ShouldCancel())
141     Завершает вызов без значения
144   Объявляет — FString AssetName = Asset->GetName();
145   Вызывает Progress.EnterProgressFrame(1.f, FText::Format(LOCTEXT("DuplicatingAnimation", "Duplicating animation: {0}"), FText::FromString(AssetName)))
148   Объявляет — FNameDuplicationRule NameRule = Context.NameRule;
149   Если (Context.bUseSourcePath)
151     Записывает в NameRule.FolderPath значение FPackageName::GetLongPackagePath(Asset->GetPathName()) / TEXT("")
154   Объявляет — TMap<UAnimationAsset*, UAnimationAsset*> DuplicateMap = DuplicateAssets<UAnimationAsset>({Asset}, DestinationPackage, &NameRule);
155   Вызывает DuplicatedAnimAssets.Append(DuplicateMap)
157 Перебор — for (UAnimBlueprint* Asset : AnimBlueprintsToDuplicate)
159   Если (Progress.ShouldCancel())
161     Завершает вызов без значения
164   Объявляет — FString AssetName = Asset->GetName();
165   Вызывает Progress.EnterProgressFrame(1.f, FText::Format(LOCTEXT("DuplicatingBlueprint", "Duplicating blueprint: {0}"), FText::FromString(AssetName)))
168   Объявляет — FNameDuplicationRule NameRule = Context.NameRule;
169   Если (Context.bUseSourcePath)
171     Записывает в NameRule.FolderPath значение FPackageName::GetLongPackagePath(Asset->GetPathName()) / TEXT("")
174   Объявляет — TMap<UAnimBlueprint*, UAnimBlueprint*> DuplicateMap = DuplicateAssets<UAnimBlueprint>({Asset}, DestinationPackage, &NameRule);
175   Вызывает DuplicatedBlueprints.Append(DuplicateMap)
180 Если (!Context.NameRule.FolderPath.IsEmpty())
182   Перебор — for (TPair<UAnimationAsset*, UAnimationAsset*>& Pair : DuplicatedAnimAssets)
184     Объявляет — UAnimSequence* SourceSequence = Cast<UAnimSequence>(Pair.Key);
185     Объявляет — UAnimSequence* DestinationSequence = Cast<UAnimSequence>(Pair.Value);
186     Если (!(SourceSequence && DestinationSequence))
188       Переходит к следующей итерации — continue;
191     Цикл — for (int index = 0; index < SourceSequence->AssetImportData->SourceData.SourceFiles.Num(); index++)
193       Объявляет — const FString& RelativeFilename = SourceSequence->AssetImportData->SourceData.SourceFiles[index].RelativeFilename;
194       Объявляет — const FString OldPackagePath = FPackageName::GetLongPackagePath(SourceSequence->GetPathName()) / TEXT("");
195       Объявляет — const FString NewPackagePath = FPackageName::GetLongPackagePath(DestinationSequence->GetPathName()) / TEXT("");
196       Объявляет — const FString AbsoluteSrcPath = FPaths::ConvertRelativePathToFull(FPackageName::LongPackageNameToFilename(OldPackagePath));
197       Объявляет — const FString SrcFile = AbsoluteSrcPath / RelativeFilename;
198       Объявляет — const bool bSrcFileExists = FPlatformFileManager::Get().GetPlatformFile().FileExists(*SrcFile);
199       Если (!bSrcFileExists || (NewPackagePath == OldPackagePath))
201         Переходит к следующей итерации — continue;
204       Объявляет — FString BasePath = FPackageName::LongPackageNameToFilename(OldPackagePath);
205       Объявляет — FString OldSourceFilePath = FPaths::ConvertRelativePathToFull(BasePath, RelativeFilename);
206       Объявляет — TArray<FString> Paths;
207       Вызывает Paths.Add(OldSourceFilePath)
210       Вызывает FReimportManager::Instance()->UpdateReimportPaths(DestinationSequence, Paths)
216 Вызывает RemappedAnimAssets.Append(DuplicatedAnimAssets)
218 Вызывает DuplicatedAnimAssets.GenerateValueArray(AnimationAssetsToRetarget)
219 Вызывает DuplicatedBlueprints.GenerateValueArray(AnimBlueprintsToRetarget)
```

<a id="sym-70395"></a>

## UIKRetargetBatchOperation::RetargetAssets

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetBatchOperation.cpp, строка 222 · function

```
void UIKRetargetBatchOperation::RetargetAssets(const FIKRetargetBatchOperationContext & Context,FScopedSlowTask & Progress)
```

AST · строки 222–363

```
226 Объявляет — USkeleton* OldSkeleton = Context.SourceMesh->GetSkeleton();
227 Объявляет — USkeleton* NewSkeleton = Context.TargetMesh->GetSkeleton();
229 Объявляет — TArray<FAdditiveRetargetSettings> SettingsToRestoreAfterRetarget;
232 Перебор — for (UAnimationAsset* AssetToRetarget : AnimationAssetsToRetarget)
234   Если (Progress.ShouldCancel())
236     Завершает вызов без значения
240   Если (UAnimSequence* AnimSequenceToRetarget = Cast<UAnimSequence>(AssetToRetarget))
242     Объявляет — FString AssetName = AnimSequenceToRetarget->GetName();
243     Вызывает Progress.EnterProgressFrame(1.f, FText::Format(LOCTEXT("PreparingAsset", "Preparing asset: {0}"), FText::FromString(AssetName)))
246     Объявляет — IAnimationDataController& Controller = AnimSequenceToRetarget->GetController();
247     Объявляет — constexpr bool bShouldTransact = false;
248     Вызывает Controller.OpenBracket(FText::FromString("Preparing for retargeted animation."), bShouldTransact)
249     Вызывает Controller.RemoveAllCurvesOfType(ERawCurveTrackTypes::RCT_Transform, bShouldTransact)
252     Объявляет — FAdditiveRetargetSettings SequenceSettings;
253     Вызывает SequenceSettings.PrepareForRetarget(AnimSequenceToRetarget)
254     Вызывает SettingsToRestoreAfterRetarget.Add(SequenceSettings)
257     Записывает в AnimSequenceToRetarget->RetargetSource значение NAME_None
258     Вызывает AnimSequenceToRetarget->SetRetargetSourceAsset(Context.TargetMesh)
261     Вызывает Controller.RemoveAllBoneTracks(bShouldTransact)
262     Вызывает Controller.UpdateWithSkeleton(NewSkeleton, bShouldTransact)
265     Вызывает Controller.CloseBracket(bShouldTransact)
269   Вызывает AssetToRetarget->ReplaceReferredAnimations(RemappedAnimAssets)
270   Вызывает AssetToRetarget->SetSkeleton(NewSkeleton)
271   Вызывает AssetToRetarget->SetPreviewMesh(Context.TargetMesh)
277 Перебор — for (UAnimationAsset* AssetToRetarget : AnimationAssetsToRetarget)
279   Если (Progress.ShouldCancel())
281     Завершает вызов без значения
285   Если (UAnimSequence* AnimSequenceToRetarget = Cast<UAnimSequence>(AssetToRetarget))
287     Вызывает AnimSequenceToRetarget->UpdateRetargetSourceAssetData()
290   Вызывает AssetToRetarget->PostEditChange()
291   Вызывает AssetToRetarget->MarkPackageDirty()
295 Объявляет — FIKRetargetProcessor Processor;
296 Объявляет — FRetargetProfile RetargetProfile;
297 Вызывает RetargetProfile.FillProfileWithAssetSettings(Context.IKRetargetAsset)
299 Объявляет — FRetargetInitParameters Params;
300 Записывает в Params.SourceSkeletalMesh значение Context.SourceMesh
301 Записывает в Params.TargetSkeletalMesh значение Context.TargetMesh
302 Записывает в Params.RetargeterAsset значение Context.IKRetargetAsset
303 Записывает в Params.CustomProfile значение &RetargetProfile
304 Записывает в Params.bSuppressWarnings значение false
305 Вызывает Processor.Initialize(Params)
306 Если (!Processor.IsInitialized())
308   Вызывает UE_LOGF(LogTemp, Warning, "Unable to initialize the IK Retargeter. Newly created animations were not retargeted!")
309   Завершает вызов без значения
312 Вызывает ConvertAnimation(Context, Processor, Progress)
316 Если (Context.bRetainAdditiveFlags)
318   Перебор — for (FAdditiveRetargetSettings SettingsToRestore : SettingsToRestoreAfterRetarget)
320     Вызывает SettingsToRestore.RestoreOnAsset()
325 Перебор — for (UAnimBlueprint* AnimBlueprint : AnimBlueprintsToRetarget)
327   Если (Progress.ShouldCancel())
329     Завершает вызов без значения
333   Записывает в AnimBlueprint->TargetSkeleton значение NewSkeleton
335   Вызывает AnimBlueprint->SetPreviewMesh(Context.TargetMesh)
338   Объявляет — UAnimBlueprint* CurrentParentBP = AnimBlueprint->ParentClass ? Cast<UAnimBlueprint>(AnimBlueprint->ParentClass->ClassGeneratedBy) : nullptr;
341   Если (CurrentParentBP)
343     Объявляет — UAnimBlueprint* const * ParentBP = DuplicatedBlueprints.Find(CurrentParentBP);
344     Если (ParentBP)
346       Записывает в AnimBlueprint->ParentClass значение (*ParentBP)->GeneratedClass
350   Если (RemappedAnimAssets.Num() > 0)
352     Вызывает ReplaceReferredAnimationsInBlueprint(AnimBlueprint, RemappedAnimAssets)
355   Вызывает FBlueprintEditorUtils::RefreshAllNodes(AnimBlueprint)
356   Вызывает FKismetEditorUtilities::CompileBlueprint(AnimBlueprint, EBlueprintCompileOptions::SkipGarbageCollection)
357   Вызывает AnimBlueprint->PostEditChange()
358   Вызывает AnimBlueprint->MarkPackageDirty()
362 Вызывает ApplyCurveOps(Context, Processor, Progress)
```

<a id="sym-70396"></a>

## UIKRetargetBatchOperation::ConvertAnimation

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetBatchOperation.cpp, строка 365 · function

```
void UIKRetargetBatchOperation::ConvertAnimation(const FIKRetargetBatchOperationContext & Context,FIKRetargetProcessor & OutProcessor,FScopedSlowTask & Progress)
```

AST · строки 365–583

```
371 Объявляет — const FRetargetSkeleton& TargetSkeleton = OutProcessor.GetSkeleton(ERetargetSourceOrTarget::Target);
372 Объявляет — const TArray<FName>& TargetBoneNames = TargetSkeleton.BoneNames;
373 Объявляет — const int32 NumTargetBones = TargetBoneNames.Num();
376 Объявляет — TArray<FRawAnimSequenceTrack> BoneTracks;
377 Вызывает BoneTracks.SetNumZeroed(NumTargetBones)
380 Объявляет — const FRetargetSkeleton& SourceSkeleton = OutProcessor.GetSkeleton(ERetargetSourceOrTarget::Source);
381 Объявляет — const TArray<FName>& SourceBoneNames = SourceSkeleton.BoneNames;
382 Объявляет — const int32 NumSourceBones = SourceBoneNames.Num();
384 Объявляет — TArray<FTransform> SourceComponentPose;
385 Вызывает SourceComponentPose.SetNum(NumSourceBones)
388 Объявляет — TArray<FName> SpeedCurveNames;
389 Объявляет — const TArray<FIKRetargetSpeedPlantingOp*> SpeedPlantingOps = Context.IKRetargetAsset->GetAllRetargetOpsOfType<FIKRetargetSpeedPlantingOp>();
390 Перебор — for (FIKRetargetSpeedPlantingOp* SpeedPlantingOp : SpeedPlantingOps)
392   Вызывает SpeedCurveNames.Append(SpeedPlantingOp->GetRequiredSpeedCurves())
397 Объявляет — TMap<FName, float> BoundCurveValues;
398 Перебор — for (const TTuple<FName, FRetargetOverrideSet>& OverrideSet : Context.IKRetargetAsset->GetOverrideSets())
400   Перебор — for (const FRetargetOpOverrides& OpOverrides : OverrideSet.Value.OpOverrides)
402     Перебор — for (const FRetargetOpPropertyOverride& PropertyOverride : OpOverrides.PropertyOverrides)
404       Объявляет — const FName BoundCurveName = PropertyOverride.GetBoundCurveName();
405       Если (!BoundCurveName.IsNone())
407         Вызывает BoundCurveValues.Emplace(BoundCurveName, 0.0f)
414 Объявляет — TMap<FString, TSet<FName>> MissingSpeedCurves;
417 Перебор — for (TPair<UAnimationAsset*, UAnimationAsset*>& Pair : DuplicatedAnimAssets)
419   Если (Progress.ShouldCancel())
421     Завершает вызов без значения
424   Объявляет — UAnimSequence* SourceSequence = Cast<UAnimSequence>(Pair.Key);
425   Объявляет — UAnimSequence* TargetSequence = Cast<UAnimSequence>(Pair.Value);
426   Если (!(SourceSequence && TargetSequence))
428     Переходит к следующей итерации — continue;
432   Объявляет — FString AssetName = TargetSequence->GetName();
433   Вызывает Progress.EnterProgressFrame(1.f, FText::Format(LOCTEXT("RunningBatchRetarget", "Retargeting animation asset: {0}"), FText::FromString(AssetName)))
436   Объявляет — IAnimationDataController& TargetSeqController = TargetSequence->GetController();
437   Объявляет — constexpr bool bShouldTransact = false;
438   Вызывает TargetSeqController.OpenBracket(FText::FromString("Generating Retargeted Animation Data"), bShouldTransact)
439   Вызывает TargetSeqController.NotifyPopulated()
442   Вызывает TargetSeqController.RemoveAllBoneTracks(bShouldTransact)
443   Вызывает TargetSeqController.UpdateWithSkeleton(const_cast<USkeleton*>(TargetSkeleton.SkeletalMesh->GetSkeleton()), bShouldTransact)
446   Объявляет — const int32 NumFrames = SourceSequence->GetNumberOfSampledKeys();
449   Цикл — for (int32 TargetBoneIndex=0; TargetBoneIndex<NumTargetBones; ++TargetBoneIndex)
451     Вызывает BoneTracks[TargetBoneIndex].PosKeys.SetNum(NumFrames)
452     Вызывает BoneTracks[TargetBoneIndex].RotKeys.SetNum(NumFrames)
453     Вызывает BoneTracks[TargetBoneIndex].ScaleKeys.SetNum(NumFrames)
457   Объявляет — FAnimPoseEvaluationOptions EvaluationOptions = FAnimPoseEvaluationOptions();
458   Записывает в EvaluationOptions.OptionalSkeletalMesh значение const_cast<USkeletalMesh*>(SourceSkeleton.SkeletalMesh)
460   Записывает в EvaluationOptions.bExtractRootMotion значение false
461   Записывает в EvaluationOptions.bIncorporateRootMotionIntoPose значение true
464   Вызывает OutProcessor.OnPlaybackReset()
467   Цикл — for (int32 FrameIndex=0; FrameIndex<NumFrames; ++FrameIndex)
469     Если (Progress.ShouldCancel())
471       Вызывает TargetSeqController.CloseBracket(bShouldTransact)
472       Завершает вызов без значения
476     Объявляет — FAnimPose SourcePoseAtFrame;
477     Вызывает UAnimPoseExtensions::GetAnimPoseAtFrame(SourceSequence, FrameIndex, EvaluationOptions, SourcePoseAtFrame)
481     Цикл — for (int32 BoneIndex = 0; BoneIndex < NumSourceBones; BoneIndex++)
483       Объявляет — const FName& BoneName = SourceBoneNames[BoneIndex];
484       Записывает в SourceComponentPose[BoneIndex] значение UAnimPoseExtensions::GetBonePose(SourcePoseAtFrame, BoneName, EAnimPoseSpaces::World)
488     Перебор — for (FTransform& Transform : SourceComponentPose)
490       Вызывает Transform.SetScale3D(FVector::OneVector)
494     Объявляет — const float TimeAtCurrentFrame = SourceSequence->GetTimeAtFrame(FrameIndex);
495     Объявляет — float DeltaTime = TimeAtCurrentFrame;
496     Если (FrameIndex > 0)
498       Объявляет — const float TimeAtPrevFrame = SourceSequence->GetTimeAtFrame(FrameIndex-1);
499       Записывает в DeltaTime значение TimeAtCurrentFrame - TimeAtPrevFrame
503     Объявляет — TMap<FName, float> SpeedCurveValues;
504     Объявляет — constexpr bool bForceUseRawData = false;
505     Перебор — for (const FName& SpeedCurveName : SpeedCurveNames)
507       Если (!SourceSequence->HasCurveData(SpeedCurveName, bForceUseRawData))
509         Объявляет — TSet<FName>& MissingCurves = MissingSpeedCurves.FindOrAdd(SourceSequence->GetName());
510         Вызывает MissingCurves.Add(SpeedCurveName)
511         Переходит к следующей итерации — continue;
514       Вызывает SpeedCurveValues.Add(SpeedCurveName, SourceSequence->EvaluateCurveData(SpeedCurveName, FAnimExtractContext(static_cast<double>(TimeAtCurrentFrame))))
518     Объявляет — FRetargetProfile SettingsProfile;
519     Вызывает SettingsProfile.FillProfileWithAssetSettings(Context.IKRetargetAsset)
522     Вызывает OutProcessor.ApplySourceScaleToPose(SourceComponentPose)
525     Вызывает OutProcessor.UpdateOpsFromAnimSequence(SourceSequence, TimeAtCurrentFrame)
528     Перебор — for (TTuple<FName, float>& BoundCurve : BoundCurveValues)
530       Записывает в BoundCurve.Value значение SourceSequence->HasCurveData(BoundCurve.Key, bForceUseRawData) ? SourceSequence->EvaluateCurveData(BoundCurve.Key, FAnimExtractContext(static_cast<double>(TimeAtCurrentFrame))) : 0.0f
536     Объявляет — FRetargetRunParameters Params;
537     Записывает в Params.SourceGlobalPose значение &SourceComponentPose
538     Записывает в Params.Profile значение &SettingsProfile
539     Записывает в Params.OverrideSetsToApply значение Context.OverrideSetNames
540     Записывает в Params.BoundCurveValues значение BoundCurveValues.IsEmpty() ? nullptr : &BoundCurveValues
541     Записывает в Params.DeltaTime значение DeltaTime
542     Объявляет — const TArray<FTransform>& TargetComponentPose = OutProcessor.RunRetargeter(Params);
545     Объявляет — TArray<FTransform> TargetLocalPose = TargetComponentPose;
546     Вызывает TargetSkeleton.UpdateLocalTransformsBelowBone(0,TargetLocalPose, TargetComponentPose)
549     Цикл — for (int32 TargetBoneIndex=0; TargetBoneIndex<NumTargetBones; ++TargetBoneIndex)
551       Объявляет — const FTransform& LocalPose = TargetLocalPose[TargetBoneIndex];
553       Объявляет — FRawAnimSequenceTrack& BoneTrack = BoneTracks[TargetBoneIndex];
555       Записывает в BoneTrack.PosKeys[FrameIndex] значение FVector3f(LocalPose.GetLocation())
556       Записывает в BoneTrack.RotKeys[FrameIndex] значение FQuat4f(LocalPose.GetRotation().GetNormalized())
557       Записывает в BoneTrack.ScaleKeys[FrameIndex] значение FVector3f(LocalPose.GetScale3D())
563   Цикл — for (int32 TargetBoneIndex=0; TargetBoneIndex<NumTargetBones; ++TargetBoneIndex)
565     Объявляет — const FName& TargetBoneName = TargetBoneNames[TargetBoneIndex];
567     Объявляет — const FRawAnimSequenceTrack& RawTrack = BoneTracks[TargetBoneIndex];
568     Вызывает TargetSeqController.AddBoneCurve(TargetBoneName, bShouldTransact)
569     Вызывает TargetSeqController.SetBoneTrackKeys(TargetBoneName, RawTrack.PosKeys, RawTrack.RotKeys, RawTrack.ScaleKeys, bShouldTransact)
572   Вызывает TargetSeqController.CloseBracket(bShouldTransact)
576 Перебор — for (const TPair<FString, TSet<FName>>& Pair : MissingSpeedCurves)
578   Перебор — for (const FName& MissingCurve : Pair.Value)
580     Вызывает UE_LOGF(LogTemp, Warning, "IK Retarget Batch Operation: Missing speed curve, %ls on sequence %ls.", *MissingCurve.ToString(), *Pair.Key)
```

<a id="sym-70397"></a>

## UIKRetargetBatchOperation::ApplyCurveOps

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetBatchOperation.cpp, строка 585 · function

```
void UIKRetargetBatchOperation::ApplyCurveOps(const FIKRetargetBatchOperationContext & Context,const FIKRetargetProcessor & InProcessor,FScopedSlowTask & Progress)
```

AST · строки 585–681

```
587 Объявляет — USkeleton* SourceSkeleton = Context.SourceMesh->GetSkeleton();
588 Объявляет — USkeleton* TargetSkeleton = Context.TargetMesh->GetSkeleton();
591 Вызывает Progress.EnterProgressFrame(1.f, FText(LOCTEXT("ApplyCurveOps", "Applying Curve Operations")))
593 Объявляет — auto NoCurveOps = [](const TArray<FInstancedStruct>&InOpStack) { for (const FInstancedStruct& OpStruct : InOpStack) { const UStruct* StructType = OpStruct.GetScriptStruct(); if (StructType && StructType->IsChildOf(FIKRetargetCurvesOpBase::StaticStruct()) && OpStruct.Get<FIKRetargetCurvesOpBase>().HasCurveProcessing()) { return false; } } return true; };
608 Объявляет — const TArray<FInstancedStruct>& OpStack = Context.IKRetargetAsset->GetRetargetOps();
611 Если (NoCurveOps(OpStack))
613   Завершает вызов без значения
616 Перебор — for (TPair<UAnimationAsset*, UAnimationAsset*>& Pair : DuplicatedAnimAssets)
618   Объявляет — UAnimSequence* SourceSequence = Cast<UAnimSequence>(Pair.Key);
619   Объявляет — UAnimSequence* TargetSequence = Cast<UAnimSequence>(Pair.Value);
620   Если (!(SourceSequence && TargetSequence))
622     Переходит к следующей итерации — continue;
626   Если (Progress.ShouldCancel())
628     Завершает вызов без значения
632   Объявляет — IAnimationDataController& TargetSeqController = TargetSequence->GetController();
633   Объявляет — constexpr bool bShouldTransact = false;
634   Вызывает TargetSeqController.OpenBracket(FText::FromString("Applying Curve Operations"), bShouldTransact)
636   Объявляет — FIKRetargetCurvesOpBase::FFrameValues InputCurveFrameValues;
637   Объявляет — FIKRetargetCurvesOpBase::FCurveData InputCurveMetaData;
639   Объявляет — TArray<FFrameTime> InputFrameTimes;
640   Объявляет — bool bLoadedData = FCurveUtils::LoadCurveValuesFromAnimSequence(SourceSequence, SourceSkeleton, InputCurveMetaData.Names, InputFrameTimes, InputCurveFrameValues, InputCurveMetaData.Flags, InputCurveMetaData.Colors);
641   Если (bLoadedData)
646     Объявляет — const FIKRetargetCurvesOpBase::FFrameValues OriginalCurveFrameValues = InputCurveFrameValues;
648     Объявляет — FIKRetargetCurvesOpBase::FFrameValues OutputCurveFrameValues;
649     Объявляет — FIKRetargetCurvesOpBase::FCurveData OutputCurveMetaData;
651     Перебор — for (const FInstancedStruct& OpStruct : InProcessor.GetRetargetOps())
653       Объявляет — const UStruct* StructType = OpStruct.GetScriptStruct();
654       Если (StructType && StructType->IsChildOf(FIKRetargetCurvesOpBase::StaticStruct()))
656         Объявляет — const FIKRetargetCurvesOpBase& Op = OpStruct.Get<FIKRetargetCurvesOpBase>();
657         Если (Op.IsEnabled())
659           Вызывает Op.ProcessAnimSequenceCurves(InputCurveMetaData, InputCurveFrameValues, OutputCurveMetaData, OutputCurveFrameValues)
662           Записывает в InputCurveMetaData значение MoveTemp(OutputCurveMetaData)
663           Записывает в InputCurveFrameValues значение MoveTemp(OutputCurveFrameValues)
670     Объявляет — const FFrameRate InputFrameRate = FCurveUtils::GetAnimSequenceRate(SourceSequence);
671     Вызывает AddCurveValuesToAnimSequence(SourceSequence, SourceSkeleton, TargetSkeleton, InputCurveMetaData, InputCurveFrameValues, OriginalCurveFrameValues, InputFrameRate, InputFrameTimes, bShouldTransact, TargetSeqController)
674   Если (!bLoadedData)
676     Вызывает UE_LOGF(LogTemp, Warning, "No animation curves found for retargeting in Anim Sequence: %ls", *SourceSequence->GetName())
679   Вызывает TargetSeqController.CloseBracket(bShouldTransact)
```

<a id="sym-70398"></a>

## UIKRetargetBatchOperation::ApplyCurveOps::__anon2d0dd2aa0102

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetBatchOperation.cpp, строка 594 · function

```
UIKRetargetBatchOperation::ApplyCurveOps::__anon2d0dd2aa0102(const TArray<FInstancedStruct>&InOpStack)
```

Лямбда AST · строки 594–606

```
593 Захват лямбды — []
595 Перебор — for (const FInstancedStruct& OpStruct : InOpStack)
597   Объявляет — const UStruct* StructType = OpStruct.GetScriptStruct();
598   Если (StructType && StructType->IsChildOf(FIKRetargetCurvesOpBase::StaticStruct()) && OpStruct.Get<FIKRetargetCurvesOpBase>().HasCurveProcessing())
601     Возвращает false
605 Возвращает true
```

<a id="sym-70399"></a>

## UIKRetargetBatchOperation::AddCurveValuesToAnimSequence

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetBatchOperation.cpp, строка 684 · function

```
void UIKRetargetBatchOperation::AddCurveValuesToAnimSequence(const UAnimSequence * InSourceSequence,USkeleton * InSourceSkeleton,USkeleton * InTargetSkeleton,const FIKRetargetCurvesOpBase::FCurveData & InCurveMetaData,const FIKRetargetCurvesOpBase::FFrameValues & InCurveValuesPerFrame,const FIKRetargetCurvesOpBase::FFrameValues & InOriginalCurveValuesPerFrame,const FFrameRate & InFrameRate,const TArray<FFrameTime> & InFrameTimes,bool bInShouldTransact,IAnimationDataController & OutTargetSeqController) const
```

AST · строки 684–760

```
697 Вызывает OutTargetSeqController.RemoveAllCurvesOfType(ERawCurveTrackTypes::RCT_Float, bInShouldTransact)
699 Объявляет — const IAnimationDataModel* SourceDataModel = InSourceSequence->GetDataModel();
701 Цикл — for (int32 CurveIndex = 0; CurveIndex < InCurveMetaData.Names.Num(); CurveIndex++)
703   Объявляет — const FName& CurveName = InCurveMetaData.Names[CurveIndex];
704   Объявляет — FAnimationCurveIdentifier CurveId = UAnimationCurveIdentifierExtensions::GetCurveIdentifier(InTargetSkeleton, CurveName, ERawCurveTrackTypes::RCT_Float);
706   Если (!CurveId.IsValid())
708     Переходит к следующей итерации — continue;
711   Вызывает OutTargetSeqController.AddCurve(CurveId, InCurveMetaData.Flags[CurveIndex], bInShouldTransact)
715   Объявляет — bool bCurveWasModified = InCurveValuesPerFrame.Num() != InOriginalCurveValuesPerFrame.Num();
716   Если (!bCurveWasModified)
718     Цикл — for (int32 FrameIndex = 0; FrameIndex < InCurveValuesPerFrame.Num() && !bCurveWasModified; FrameIndex++)
720       Объявляет — const TOptional<float> Original = InOriginalCurveValuesPerFrame[FrameIndex].IsValidIndex(CurveIndex) ? InOriginalCurveValuesPerFrame[FrameIndex][CurveIndex] : TOptional<float>();
721       Объявляет — const TOptional<float> Modified = InCurveValuesPerFrame[FrameIndex].IsValidIndex(CurveIndex) ? InCurveValuesPerFrame[FrameIndex][CurveIndex] : TOptional<float>();
722       Если (Original.IsSet() != Modified.IsSet() || (Original.IsSet() && !FMath::IsNearlyEqual(Original.GetValue(), Modified.GetValue())))
724         Записывает в bCurveWasModified значение true
729   Если (!bCurveWasModified)
733     Объявляет — const FAnimationCurveIdentifier SourceCurveId = UAnimationCurveIdentifierExtensions::FindCurveIdentifier(InSourceSkeleton, CurveName, ERawCurveTrackTypes::RCT_Float);
734     Если (const FFloatCurve* SourceCurve = SourceDataModel->FindFloatCurve(SourceCurveId))
736       Перебор — for (const FRichCurveKey& Key : SourceCurve->FloatCurve.Keys)
738         Вызывает OutTargetSeqController.SetCurveKey(CurveId, Key, bInShouldTransact)
742   Иначе
747     Цикл — for (int32 FrameIndex = 0; FrameIndex < InFrameTimes.Num(); FrameIndex++)
749       Объявляет — const double Time = InFrameRate.AsSeconds(InFrameTimes[FrameIndex]);
750       Объявляет — const TOptional<float> Value = InCurveValuesPerFrame[FrameIndex][CurveIndex];
751       Если (Value.IsSet())
753         Вызывает OutTargetSeqController.SetCurveKey(CurveId, FRichCurveKey(static_cast<float>(Time), Value.GetValue()), bInShouldTransact)
758   Вызывает OutTargetSeqController.SetCurveColor(CurveId, InCurveMetaData.Colors[CurveIndex], bInShouldTransact)
```

<a id="sym-70400"></a>

## UIKRetargetBatchOperation::OverwriteExistingAssets

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetBatchOperation.cpp, строка 763 · function

```
void UIKRetargetBatchOperation::OverwriteExistingAssets(const FIKRetargetBatchOperationContext & Context,FScopedSlowTask & Progress)
```

AST · строки 763–812

```
765 Если (!Context.bOverwriteExistingFiles)
767   Завершает вызов без значения
770 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::Get().LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
771 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
774 Перебор — for (TPair<UAnimationAsset*, UAnimationAsset*>& Pair : DuplicatedAnimAssets)
776   Объявляет — UAnimationAsset* OldAsset = Pair.Key;
777   Объявляет — UAnimationAsset* NewAsset = Pair.Value;
780   Объявляет — FString DesiredObjectName = Context.NameRule.Rename(OldAsset);
781   Если (NewAsset->GetName() == DesiredObjectName)
784     Переходит к следующей итерации — continue;
788   Объявляет — FString PathName = FPackageName::GetLongPackagePath(NewAsset->GetPathName());
789   Объявляет — FString DesiredPackageName = PathName + "/" + DesiredObjectName;
790   Объявляет — FString DesiredObjectPath = DesiredPackageName + "." + DesiredObjectName;
791   Объявляет — FAssetData AssetDataToReplace = AssetRegistryModule.Get().GetAssetByObjectPath(FSoftObjectPath(DesiredObjectPath));
792   Объявляет — const bool bHasDuplicateToReplace = AssetDataToReplace.IsValid() && AssetDataToReplace.GetAsset()->GetClass() == OldAsset->GetClass();
793   Если (!bHasDuplicateToReplace)
796     Переходит к следующей итерации — continue;
800   Объявляет — UObject* AssetToReplace = AssetDataToReplace.GetAsset();
801   Объявляет — TArray<UObject*> AssetsToReplace = {AssetToReplace};
802   Вызывает ObjectTools::ForceReplaceReferences(NewAsset, AssetsToReplace)
805   Вызывает ObjectTools::ForceDeleteObjects({AssetToReplace}, false /*bShowConfirmation*/)
808   Объявляет — FString CurrentAssetPath = NewAsset->GetPathName();
809   Объявляет — TArray<FAssetRenameData> AssetsToRename = { FAssetRenameData(CurrentAssetPath, DesiredObjectPath) };
810   Вызывает AssetToolsModule.Get().RenameAssets(AssetsToRename)
```

<a id="sym-70401"></a>

## UIKRetargetBatchOperation::NotifyUserOfResults

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetBatchOperation.cpp, строка 814 · function

```
void UIKRetargetBatchOperation::NotifyUserOfResults(const FIKRetargetBatchOperationContext & Context,FScopedSlowTask & Progress) const
```

AST · строки 814–879

```
819 Если (IsRunningCommandlet() || FApp::IsUnattended() )
821   Завершает вызов без значения
825 Объявляет — TArray<UObject*> NewAssets;
826 Вызывает GetNewAssets(NewAssets)
829 Объявляет — TArray<FAssetData> CurrentSelection;
830 Перебор — for(UObject* NewObject : NewAssets)
832   Если (NewObject)
834     Вызывает CurrentSelection.Add(FAssetData(NewObject))
837 Объявляет — const FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
838 Вызывает ContentBrowserModule.Get().SyncBrowserToAssets(CurrentSelection)
841 Объявляет — constexpr float NotificationDuration = 5.0f;
842 Если (Progress.ShouldCancel())
844   Вызывает Progress.EnterProgressFrame(1.f, FText(LOCTEXT("CancelledBatchRetarget", "Cancelled.")))
847   Объявляет — FNotificationInfo Notification(FText::GetEmpty());
848   Записывает в Notification.ExpireDuration значение NotificationDuration
849   Записывает в Notification.Text значение FText(LOCTEXT("BatchRetargetCancelled", "Batch retarget cancelled."))
850   Вызывает FSlateNotificationManager::Get().AddNotification(Notification)
852 Иначе
854   Вызывает Progress.EnterProgressFrame(1.f, FText(LOCTEXT("DoneBatchRetarget", "Duplicate and retarget complete!")))
857   Перебор — for (const UObject* NewAsset : NewAssets)
859     Если (NewAsset)
861       Вызывает UE_LOGF(LogTemp, Display, "Duplicate and Retarget - New Asset Created: %ls", *NewAsset->GetName())
868   Объявляет — const FString TargetMeshName = Context.TargetMesh ? Context.TargetMesh->GetName() : FString(TEXT("Unknown"));
871   Объявляет — FNotificationInfo Notification(FText::GetEmpty());
872   Записывает в Notification.ExpireDuration значение NotificationDuration
873   Записывает в Notification.Text значение FText::Format( LOCTEXT("MultiNonDuplicatedAsset", "{0} assets were retargeted to new skeleton {1}. See Output for details."), FText::AsNumber(NewAssets.Num()), FText::FromString(TargetMeshName))
877   Вызывает FSlateNotificationManager::Get().AddNotification(Notification)
```

<a id="sym-70402"></a>

## UIKRetargetBatchOperation::GetNewAssets

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetBatchOperation.cpp, строка 881 · function

```
void UIKRetargetBatchOperation::GetNewAssets(TArray<UObject * > & NewAssets) const
```

AST · строки 881–910

```
891 Объявляет — TArray<UAnimationAsset*> NewAnims;
892 Вызывает DuplicatedAnimAssets.GenerateValueArray(NewAnims)
893 Перебор — for (UAnimationAsset* NewAnim : NewAnims)
895   Если (NewAnim)
897     Вызывает NewAssets.Add(NewAnim)
901 Объявляет — TArray<UAnimBlueprint*> NewBlueprints;
902 Вызывает DuplicatedBlueprints.GenerateValueArray(NewBlueprints)
903 Перебор — for (UAnimBlueprint* NewBlueprint : NewBlueprints)
905   Если (NewBlueprint)
907     Вызывает NewAssets.Add(NewBlueprint)
```

<a id="sym-70403"></a>

## UIKRetargetBatchOperation::CleanupIfCancelled

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetBatchOperation.cpp, строка 912 · function

```
void UIKRetargetBatchOperation::CleanupIfCancelled(const FScopedSlowTask & Progress) const
```

AST · строки 912–927

```
914 Если (!Progress.ShouldCancel())
916   Завершает вызов без значения
921 Объявляет — TArray<UObject*> NewAssets;
922 Вызывает GetNewAssets(NewAssets)
925 Объявляет — constexpr bool bShowConfirmation = true;
926 Вызывает ObjectTools::DeleteObjects(NewAssets, bShowConfirmation)
```

<a id="sym-70404"></a>

## FAdditiveRetargetSettings::PrepareForRetarget

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetBatchOperation.cpp, строка 929 · function

```
void FAdditiveRetargetSettings::PrepareForRetarget(UAnimSequence * InSequenceAsset)
```

AST · строки 929–949

```
931 Если (!ensure(InSequenceAsset))
933   Завершает вызов без значения
936 Записывает в SequenceAsset значение InSequenceAsset
939 Записывает в AdditiveAnimType значение SequenceAsset->AdditiveAnimType
940 Записывает в RefPoseType значение SequenceAsset->RefPoseType
941 Записывает в RefFrameIndex значение SequenceAsset->RefFrameIndex
942 Записывает в RefPoseSeq значение SequenceAsset->RefPoseSeq
945 Записывает в SequenceAsset->AdditiveAnimType значение EAdditiveAnimationType::AAT_None
946 Записывает в SequenceAsset->RefPoseType значение EAdditiveBasePoseType::ABPT_None
947 Записывает в SequenceAsset->RefFrameIndex значение 0
948 Записывает в SequenceAsset->RefPoseSeq значение nullptr
```

<a id="sym-70405"></a>

## FAdditiveRetargetSettings::RestoreOnAsset

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetBatchOperation.cpp, строка 951 · function

```
void FAdditiveRetargetSettings::RestoreOnAsset() const
```

AST · строки 951–962

```
953 Если (!ensure(SequenceAsset))
955   Завершает вызов без значения
958 Записывает в SequenceAsset->AdditiveAnimType значение AdditiveAnimType
959 Записывает в SequenceAsset->RefPoseType значение RefPoseType
960 Записывает в SequenceAsset->RefFrameIndex значение RefFrameIndex
961 Записывает в SequenceAsset->RefPoseSeq значение RefPoseSeq
```

<a id="sym-70406"></a>

## UIKRetargetBatchOperation::RunBatchRetarget

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetBatchOperation.cpp, строка 964 · function

```
TArray<FAssetData> UIKRetargetBatchOperation::RunBatchRetarget(const FIKRetargetBatchOperationInputs & Inputs)
```

AST · строки 964–1010

```
967 Объявляет — FIKRetargetBatchOperationContext Context;
968 Перебор — for (const FAssetData& Asset : Inputs.AssetsToRetarget)
970   Если (UObject* Object = Asset.GetAsset())
972     Вызывает Context.AssetsToRetarget.Add(Object)
976 Записывает в Context.SourceMesh значение Inputs.SourceMesh
977 Записывает в Context.TargetMesh значение Inputs.TargetMesh
978 Записывает в Context.IKRetargetAsset значение Inputs.IKRetargetAsset
980 Записывает в Context.NameRule.Prefix значение Inputs.Prefix
981 Записывает в Context.NameRule.Suffix значение Inputs.Suffix
982 Записывает в Context.NameRule.ReplaceFrom значение Inputs.Search
983 Записывает в Context.NameRule.ReplaceTo значение Inputs.Replace
985 Если (!Inputs.TargetPath.IsEmpty())
987   Записывает в Context.NameRule.FolderPath значение Inputs.TargetPath
990 Записывает в Context.bUseSourcePath значение Inputs.bUseSourcePath
991 Записывает в Context.bIncludeReferencedAssets значение Inputs.bIncludeReferencedAssets
992 Записывает в Context.bOverwriteExistingFiles значение Inputs.bOverwriteExistingFiles
993 Записывает в Context.bRetainAdditiveFlags значение Inputs.bRetainAdditiveFlags
994 Записывает в Context.OverrideSetNames значение Inputs.InOverrideSetNames
997 Объявляет — UIKRetargetBatchOperation* BatchOperation = NewObject<UIKRetargetBatchOperation>();
998 Вызывает BatchOperation->AddToRoot()
999 Вызывает BatchOperation->RunRetarget(Context)
1002 Объявляет — TArray<FAssetData> Results;
1003 Перебор — for (const UAnimationAsset* RetargetedAsset : BatchOperation->AnimationAssetsToRetarget)
1005   Вызывает Results.Add(FAssetData(RetargetedAsset))
1008 Вызывает BatchOperation->RemoveFromRoot()
1009 Возвращает Results
```

<a id="sym-70407"></a>

## UIKRetargetBatchOperation::DuplicateAndRetarget

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetBatchOperation.cpp, строка 1012 · function

```
TArray<FAssetData> UIKRetargetBatchOperation::DuplicateAndRetarget(const TArray<FAssetData> & AssetsToRetarget,USkeletalMesh * SourceMesh,USkeletalMesh * TargetMesh,UIKRetargeter * IKRetargetAsset,const FString & Search,const FString & Replace,const FString & Prefix,const FString & Suffix,const FString & TargetPath,const bool bUseSourcePath,const bool bIncludeReferencedAssets,const bool bOverwriteExistingFiles)
```

AST · строки 1012–1043

```
1027 Объявляет — FIKRetargetBatchOperationInputs Inputs;
1028 Записывает в Inputs.AssetsToRetarget значение AssetsToRetarget
1029 Записывает в Inputs.SourceMesh значение SourceMesh
1030 Записывает в Inputs.TargetMesh значение TargetMesh
1031 Записывает в Inputs.IKRetargetAsset значение IKRetargetAsset
1032 Записывает в Inputs.Search значение Search
1033 Записывает в Inputs.Replace значение Replace
1034 Записывает в Inputs.Prefix значение Prefix
1035 Записывает в Inputs.Suffix значение Suffix
1036 Записывает в Inputs.TargetPath значение TargetPath
1037 Записывает в Inputs.bUseSourcePath значение bUseSourcePath
1038 Записывает в Inputs.bIncludeReferencedAssets значение bIncludeReferencedAssets
1039 Записывает в Inputs.bOverwriteExistingFiles значение bOverwriteExistingFiles
1042 Возвращает RunBatchRetarget(Inputs)
```

<a id="sym-70408"></a>

## UIKRetargetBatchOperation::RunRetarget

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetBatchOperation.cpp, строка 1045 · function

```
void UIKRetargetBatchOperation::RunRetarget(FIKRetargetBatchOperationContext & Context)
```

AST · строки 1045–1112

```
1047 Вызывает Reset()
1050 Объявляет — const int32 NumAssets = GenerateAssetLists(Context);
1051 Если (NumAssets == 0)
1053   Вызывает UE_LOGF(LogTemp, Warning, "Batch retarget aborted. No animation assets were specified.")
1054   Завершает вызов без значения
1058 Если (!Context.IKRetargetAsset)
1060   Вызывает UE_LOGF(LogTemp, Warning, "Batch retarget aborted. No IK Retargeter asset was specified.")
1061   Завершает вызов без значения
1066 Если (!Context.SourceMesh)
1069   Объявляет — const UIKRigDefinition* SrcIKRig = Context.IKRetargetAsset->GetIKRig(ERetargetSourceOrTarget::Source);
1070   Если (SrcIKRig)
1072     Записывает в Context.SourceMesh значение SrcIKRig->GetPreviewMesh()
1075   Если (!Context.SourceMesh)
1077     Вызывает UE_LOGF(LogTemp, Warning, "Batch retarget aborted. No source mesh was specified and the source IK Rig did not have one. ")
1078     Завершает вызов без значения
1083 Если (!Context.TargetMesh)
1086   Объявляет — const UIKRigDefinition* TgtIKRig = Context.IKRetargetAsset->GetIKRig(ERetargetSourceOrTarget::Target);
1087   Если (TgtIKRig)
1089     Записывает в Context.TargetMesh значение TgtIKRig->GetPreviewMesh()
1092   Если (!Context.TargetMesh)
1094     Вызывает UE_LOGF(LogTemp, Warning, "Batch retarget aborted. No target mesh was specified and the target IK Rig did not have one. ")
1095     Завершает вызов без значения
1100 Объявляет — constexpr int32 NumAdditionalProgressFrames = 4;
1101 Объявляет — constexpr int32 NumPassesOverAssets = 3;
1102 Объявляет — const int32 NumProgressSteps = (NumAssets * NumPassesOverAssets) + NumAdditionalProgressFrames;
1103 Объявляет — FScopedSlowTask Progress(static_cast<float>(NumProgressSteps), LOCTEXT("GatheringBatchRetarget", "Gathering animation assets..."));
1104 Объявляет — constexpr bool bShowCancelButton = true;
1105 Вызывает Progress.MakeDialog(bShowCancelButton)
1107 Вызывает DuplicateRetargetAssets(Context, Progress)
1108 Вызывает RetargetAssets(Context, Progress)
1109 Вызывает OverwriteExistingAssets(Context, Progress)
1110 Вызывает NotifyUserOfResults(Context, Progress)
1111 Вызывает CleanupIfCancelled(Progress)
```

<a id="sym-70409"></a>

## UIKRetargetBatchOperation::Reset

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetBatchOperation.cpp, строка 1114 · function

```
void UIKRetargetBatchOperation::Reset()
```

AST · строки 1114–1121

```
1116 Вызывает AnimationAssetsToRetarget.Reset()
1117 Вызывает AnimBlueprintsToRetarget.Reset()
1118 Вызывает DuplicatedAnimAssets.Reset()
1119 Вызывает DuplicatedBlueprints.Reset()
1120 Вызывает RemappedAnimAssets.Reset()
```

<a id="sym-70410"></a>

## FIKRetargetCommands::RegisterCommands

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetCommands.cpp, строка 7 · function

```
void FIKRetargetCommands::RegisterCommands()
```

AST · строки 7–33

```
9 Вызывает UI_COMMAND(RunRetargeter, "Run Retargeter", "Resume playback of animation and retarget to the target skeleton.", EUserInterfaceActionType::Button, FInputChord())
10 Вызывает UI_COMMAND(EditRetargetPose, "Edit Retarget Pose", "Enter into mode allowing manual editing of the target skeleton pose in the viewport.", EUserInterfaceActionType::Button, FInputChord())
11 Вызывает UI_COMMAND(ShowRetargetPose, "Show Retarget Pose", "Display the retarget pose and retarget to the target skeleton.", EUserInterfaceActionType::Button, FInputChord())
13 Вызывает UI_COMMAND(ShowAssetSettings, "Asset Settings", "Set the source or target IK Rigs, preview meshes. Adjust debug settings.", EUserInterfaceActionType::ToggleButton, FInputChord())
14 Вызывает UI_COMMAND(ShowOverrideSets, "Override Sets", "Open the Override Sets tab to create / edit sets of op property overrides.", EUserInterfaceActionType::ToggleButton, FInputChord())
15 Вызывает UI_COMMAND(ShowVariables, "Variables", "Open the Variables tab to create / edit variables to drive property overrides.", EUserInterfaceActionType::ToggleButton, FInputChord())
17 Вызывает UI_COMMAND(ResetAllBones, "Reset All", "Sets the selected bones to the mesh reference pose.", EUserInterfaceActionType::Button, FInputChord())
18 Вызывает UI_COMMAND(ResetSelectedBones, "Reset Selected Bones", "Sets the selected bones to the mesh reference pose.", EUserInterfaceActionType::Button, FInputChord())
19 Вызывает UI_COMMAND(ResetSelectedAndChildrenBones, "Reset Selected and Children Bones", "Sets the selected bones (and all children recursively) to the mesh reference pose.", EUserInterfaceActionType::Button, FInputChord())
21 Вызывает UI_COMMAND(AlignAllBones, "Align All Bones", "Resets the retarget pose and then auto-aligns ALL retargeted bones using the specified method.", EUserInterfaceActionType::Button, FInputChord())
22 Вызывает UI_COMMAND(AlignSelected, "Align Selected", "Auto-aligns only selected bones using the specified method.", EUserInterfaceActionType::Button, FInputChord())
23 Вызывает UI_COMMAND(AlignSelectedAndChildren, "Align Selected and Children", "Auto-aligns selected bones and their children (recursive) using the specified method.", EUserInterfaceActionType::Button, FInputChord())
24 Вызывает UI_COMMAND(SnapCharacterToGround, "Snap Character to Ground", "Translates the whole skeleton vertically to restore original height from the ground. Uses the selected bone as the reference point for a grounded limb. Otherwise searches the skeleton for the lowest retargeted bone.", EUserInterfaceActionType::Button, FInputChord())
26 Вызывает UI_COMMAND(NewRetargetPose, "Create", "Create a new retarget pose.", EUserInterfaceActionType::Button, FInputChord())
27 Вызывает UI_COMMAND(DuplicateRetargetPose, "Duplicate Current", "Duplicate the current retarget pose.", EUserInterfaceActionType::Button, FInputChord())
28 Вызывает UI_COMMAND(DeleteRetargetPose, "Delete", "Delete current retarget pose.", EUserInterfaceActionType::Button, FInputChord())
29 Вызывает UI_COMMAND(RenameRetargetPose, "Rename", "Rename current retarget pose.", EUserInterfaceActionType::Button, FInputChord())
30 Вызывает UI_COMMAND(ImportRetargetPose, "Import Pose Asset", "Import a retarget pose asset.", EUserInterfaceActionType::Button, FInputChord())
31 Вызывает UI_COMMAND(ImportRetargetPoseFromAnim, "Import from Animation Sequence", "Import a retarget pose from an animation sequence.", EUserInterfaceActionType::Button, FInputChord())
32 Вызывает UI_COMMAND(ExportRetargetPose, "Export Pose Asset", "Export current retarget pose as a Pose Asset.", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-70411"></a>

## FIKRetargetDefaultMode::GetCameraTarget

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetDefaultMode.cpp, строка 20 · function

```
bool FIKRetargetDefaultMode::GetCameraTarget(FSphere & OutTarget) const
```

AST · строки 20–28

```
22 Объявляет — const TSharedPtr<FIKRetargetEditorController> Controller = EditorController.Pin();
23 Если (!Controller.IsValid())
25   Возвращает false
27 Возвращает Controller->GetCameraTargetForSelection(OutTarget)
```

<a id="sym-70412"></a>

## FIKRetargetDefaultMode::GetAnimPreviewScene

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetDefaultMode.cpp, строка 30 · function

```
IPersonaPreviewScene & FIKRetargetDefaultMode::GetAnimPreviewScene() const
```

Границы Ctags · строки 30–33

```
32 Возвращает *static_cast<IPersonaPreviewScene*>(static_cast<FAssetEditorModeManager*>(Owner)->GetPreviewScene())
```

<a id="sym-70413"></a>

## FIKRetargetDefaultMode::Initialize

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetDefaultMode.cpp, строка 35 · function

```
void FIKRetargetDefaultMode::Initialize()
```

AST · строки 35–44

```
37 Объявляет — const TSharedPtr<FIKRetargetEditorController> Controller = EditorController.Pin();
38 Если (!Controller.IsValid())
40   Завершает вызов без значения
43 Записывает в bIsInitialized значение true
```

<a id="sym-70414"></a>

## FIKRetargetDefaultMode::Render

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetDefaultMode.cpp, строка 46 · function

```
void FIKRetargetDefaultMode::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 46–63

```
48 Вызывает FEdMode::Render(View, Viewport, PDI)
50 Если (!EditorController.IsValid())
52   Завершает вызов без значения
55 Объявляет — const FIKRetargetEditorController* Controller = EditorController.Pin().Get();
58 Вызывает Controller->RenderSkeleton(PDI, ERetargetSourceOrTarget::Source)
59 Вызывает Controller->RenderSkeleton(PDI, ERetargetSourceOrTarget::Target)
62 Вызывает RenderDebugProxies(PDI, Controller)
```

<a id="sym-70415"></a>

## FIKRetargetDefaultMode::RenderDebugProxies

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetDefaultMode.cpp, строка 65 · function

```
void FIKRetargetDefaultMode::RenderDebugProxies(FPrimitiveDrawInterface * PDI,const FIKRetargetEditorController * Controller)
```

AST · строки 65–83

```
68 Объявляет — const UIKRetargeter* Asset = Controller->AssetController->GetAsset();
69 Если (!Asset->bDebugDraw)
71   Завершает вызов без значения
75 Объявляет — const FIKRetargetProcessor* RetargetProcessor = Controller->GetRetargetProcessor();
76 Если (!(RetargetProcessor && RetargetProcessor->IsInitialized()))
78   Завершает вызов без значения
82 Вызывает RetargetProcessor->DebugDrawAllOps(PDI, Controller->GetSelectionState())
```

<a id="sym-70416"></a>

## FIKRetargetDefaultMode::HandleClick

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetDefaultMode.cpp, строка 85 · function

```
bool FIKRetargetDefaultMode::HandleClick(FEditorViewportClient * InViewportClient,HHitProxy * HitProxy,const FViewportClick & Click)
```

AST · строки 85–130

```
87 Объявляет — const TSharedPtr<FIKRetargetEditorController> Controller = EditorController.Pin();
88 Если (!Controller.IsValid())
90   Возвращает false
93 Объявляет — const bool bLeftButtonClicked = Click.GetKey() == EKeys::LeftMouseButton;
94 Объявляет — const bool bCtrlOrShiftHeld = Click.IsControlDown() || Click.IsShiftDown();
95 Объявляет — const ESelectionEdit EditMode = bCtrlOrShiftHeld ? ESelectionEdit::Add : ESelectionEdit::Replace;
98 Объявляет — const bool bHitBone = HitProxy && HitProxy->IsA(HIKRetargetEditorBoneProxy::StaticGetType());
99 Если (bLeftButtonClicked && bHitBone)
101   Объявляет — const HIKRetargetEditorBoneProxy* BoneProxy = static_cast<HIKRetargetEditorBoneProxy*>(HitProxy);
102   Объявляет — const TArray BoneNames{BoneProxy->BoneName};
103   Объявляет — constexpr bool bFromHierarchy = false;
104   Вызывает Controller->EditBoneSelection(BoneNames, EditMode, bFromHierarchy)
105   Возвращает true
109 Объявляет — const bool bHitChain = HitProxy && HitProxy->IsA(HIKRetargetEditorChainProxy::StaticGetType());
110 Если (bLeftButtonClicked && bHitChain)
112   Объявляет — const HIKRetargetEditorChainProxy* ChainProxy = static_cast<HIKRetargetEditorChainProxy*>(HitProxy);
113   Объявляет — const TArray ChainNames{ChainProxy->TargetChainName};
114   Объявляет — constexpr bool bFromChainView = false;
115   Вызывает Controller->EditChainSelection(ChainNames, EditMode, bFromChainView)
116   Возвращает true
120 Объявляет — const bool bHitRoot = HitProxy && HitProxy->IsA(HIKRetargetEditorRootProxy::StaticGetType());
121 Если (bLeftButtonClicked && bHitRoot)
123   Вызывает Controller->SetRootSelected(true)
124   Возвращает true
128 Вызывает Controller->ClearSelection()
129 Возвращает true
```

<a id="sym-70417"></a>

## FIKRetargetDefaultMode::Enter

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetDefaultMode.cpp, строка 132 · function

```
void FIKRetargetDefaultMode::Enter()
```

AST · строки 132–144

```
134 Вызывает IPersonaEditMode::Enter()
136 Объявляет — const TSharedPtr<FIKRetargetEditorController> Controller = EditorController.Pin();
137 Если (!Controller.IsValid())
139   Завершает вызов без значения
143 Записывает в SkeletonMode значение Controller->GetSourceOrTarget()
```

<a id="sym-70418"></a>

## FIKRetargetDefaultMode::Exit

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetDefaultMode.cpp, строка 146 · function

```
void FIKRetargetDefaultMode::Exit()
```

AST · строки 146–155

```
148 Объявляет — const TSharedPtr<FIKRetargetEditorController> Controller = EditorController.Pin();
149 Если (!Controller.IsValid())
151   Завершает вызов без значения
154 Вызывает IPersonaEditMode::Exit()
```

<a id="sym-70419"></a>

## FIKRetargetDefaultMode::Tick

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetDefaultMode.cpp, строка 157 · function

```
void FIKRetargetDefaultMode::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

AST · строки 157–168

```
159 Вызывает FEdMode::Tick(ViewportClient, DeltaTime)
161 Записывает в CurrentWidgetMode значение ViewportClient->GetWidgetMode()
164 Если (!bIsInitialized)
166   Вызывает Initialize()
```

<a id="sym-70420"></a>

## UIKRetargetBoneDetails::GetTransform

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetDetails.cpp, строка 30 · function

```
FEulerTransform UIKRetargetBoneDetails::GetTransform(EIKRetargetTransformType TransformType,const bool bLocalSpace) const
```

AST · строки 30–157

```
33 Если (!EditorController.IsValid())
35   Возвращает FEulerTransform::Identity
39 Объявляет — const FIKRetargetEditorController* Controller = EditorController.Pin().Get();
42 Объявляет — const bool bEditingSource = Controller->GetSourceOrTarget() == ERetargetSourceOrTarget::Source;
43 Объявляет — UDebugSkelMeshComponent* Mesh = bEditingSource ? Controller->SourceSkelMeshComponent : Controller->TargetSkelMeshComponent;
44 Если (!(Mesh && Mesh->GetSkeletalMeshAsset()))
46   Возвращает FEulerTransform::Identity
50 Объявляет — const FReferenceSkeleton& RefSkeleton = Mesh->GetSkeletalMeshAsset()->GetRefSkeleton();
51 Объявляет — const int32 BoneIndex = RefSkeleton.FindBoneIndex(SelectedBone);
52 Если (BoneIndex == INDEX_NONE)
54   Возвращает FEulerTransform::Identity
57 Выбор ветви — switch(TransformType)
59   Ветка EIKRetargetTransformType::Current
61     Если (bLocalSpace)
63       Объявляет — const TArray<FTransform>& LocalTransforms = Mesh->GetBoneSpaceTransforms();
64       Возвращает LocalTransforms.IsValidIndex(BoneIndex) ? FEulerTransform(LocalTransforms[BoneIndex]) : FEulerTransform::Identity
66     Иначе
68       Возвращает FEulerTransform(Mesh->GetBoneTransform(BoneIndex, FTransform::Identity))
72   Ветка EIKRetargetTransformType::Reference
74     Если (bLocalSpace)
76       Возвращает FEulerTransform(RefSkeleton.GetRefBonePose()[BoneIndex])
78     Иначе
80       Возвращает FEulerTransform(FAnimationRuntime::GetComponentSpaceTransform(RefSkeleton, RefSkeleton.GetRefBonePose(), BoneIndex))
84   Ветка EIKRetargetTransformType::RelativeOffset
87     Объявляет — const ERetargetSourceOrTarget SourceOrTarget = Controller->GetSourceOrTarget();
88     Объявляет — const FRotator LocalRotationDelta = Controller->AssetController->GetRotationOffsetForRetargetPoseBone(SelectedBone, SourceOrTarget).Rotator();
89     Объявляет — const FVector GlobalTranslationDelta = IsRootBone() ? Controller->AssetController->GetCurrentRetargetPose(SourceOrTarget).GetRootTranslationDelta() : FVector::Zero();
90     Объявляет — const int32 ParentIndex = RefSkeleton.GetParentIndex(BoneIndex);
92     Если (bLocalSpace)
95       Объявляет — FEulerTransform LocalDeltaTransform = FEulerTransform::Identity;
96       Записывает в LocalDeltaTransform.Rotation значение LocalRotationDelta
98       Объявляет — FTransform ParentRefGlobalTransform = FTransform::Identity;
99       Если (ParentIndex != INDEX_NONE)
101         Записывает в ParentRefGlobalTransform значение FAnimationRuntime::GetComponentSpaceTransform(RefSkeleton, RefSkeleton.GetRefBonePose(), ParentIndex)
104       Вызывает LocalDeltaTransform.SetLocation(ParentRefGlobalTransform.InverseTransformVector(GlobalTranslationDelta))
105       Возвращает LocalDeltaTransform
107     Иначе
111       Объявляет — FTransform ParentGlobalTransform = FTransform::Identity;
112       Если (ParentIndex != INDEX_NONE)
114         Записывает в ParentGlobalTransform значение Mesh->GetBoneTransform(ParentIndex, FTransform::Identity)
116       Объявляет — FTransform LocalRefTransform = RefSkeleton.GetRefBonePose()[BoneIndex];
117       Объявляет — FTransform GlobalTransformNoOffset = LocalRefTransform * ParentGlobalTransform;
119       Объявляет — FQuat GlobalRotationPlusDelta = GlobalTransformNoOffset.GetRotation() * LocalRotationDelta.Quaternion();
121       Объявляет — FQuat GlobalDeltaRotation = GlobalRotationPlusDelta * GlobalTransformNoOffset.GetRotation().Inverse();
123       Возвращает FEulerTransform(GlobalTranslationDelta, GlobalDeltaRotation.Rotator(), FVector::OneVector)
127   Ветка EIKRetargetTransformType::Bone
130     Объявляет — const ERetargetSourceOrTarget SourceOrTarget = Controller->GetSourceOrTarget();
131     Объявляет — const FQuat LocalRotationOffset = Controller->AssetController->GetRotationOffsetForRetargetPoseBone(SelectedBone, SourceOrTarget);
132     Объявляет — const FVector GlobalTranslationDelta = IsRootBone() ? Controller->AssetController->GetCurrentRetargetPose(SourceOrTarget).GetRootTranslationDelta() : FVector::Zero();
133     Объявляет — const int32 ParentIndex = RefSkeleton.GetParentIndex(BoneIndex);
136     Объявляет — FTransform LocalRefTransform = RefSkeleton.GetRefBonePose()[BoneIndex];
137     Объявляет — FQuat CombinedLocalRotation = LocalRefTransform.GetRotation() * LocalRotationOffset;
140     Объявляет — FTransform ParentRefGlobalTransform = FTransform::Identity;
141     Если (ParentIndex != INDEX_NONE)
143       Записывает в ParentRefGlobalTransform значение FAnimationRuntime::GetComponentSpaceTransform(RefSkeleton, RefSkeleton.GetRefBonePose(), ParentIndex)
146     Объявляет — FVector LocalTranslation = ParentRefGlobalTransform.InverseTransformVector(GlobalTranslationDelta);
149     Возвращает FEulerTransform(LocalTranslation, CombinedLocalRotation.Rotator(), FVector::OneVector)
152   Ветка default
153     Вызывает checkNoEntry()
156 Возвращает FEulerTransform::Identity
```

<a id="sym-70421"></a>

## UIKRetargetBoneDetails::IsComponentRelative

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetDetails.cpp, строка 159 · function

```
bool UIKRetargetBoneDetails::IsComponentRelative(ESlateTransformComponent::Type Component,EIKRetargetTransformType TransformType) const
```

AST · строки 159–185

```
163 Выбор ветви — switch(TransformType)
165   Ветка EIKRetargetTransformType::Current
167     Возвращает CurrentTransformRelative[(int32)Component]
169   Ветка EIKRetargetTransformType::Reference
171     Возвращает ReferenceTransformRelative[(int32)Component]
173   Ветка EIKRetargetTransformType::RelativeOffset
175     Возвращает RelativeOffsetTransformRelative[(int32)Component]
177   Ветка EIKRetargetTransformType::Bone
179     Возвращает BoneRelative[(int32)Component]
181   Ветка default
182     Вызывает checkNoEntry()
184 Возвращает true
```

<a id="sym-70422"></a>

## UIKRetargetBoneDetails::OnComponentRelativeChanged

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetDetails.cpp, строка 187 · function

```
void UIKRetargetBoneDetails::OnComponentRelativeChanged(ESlateTransformComponent::Type Component,bool bIsRelative,EIKRetargetTransformType TransformType)
```

AST · строки 187–217

```
192 Выбор ветви — switch(TransformType)
194   Ветка EIKRetargetTransformType::Current
196     Записывает в CurrentTransformRelative[(int32)Component] значение bIsRelative
197     Выходит из ближайшего цикла или switch — break;
199   Ветка EIKRetargetTransformType::Reference
201     Записывает в ReferenceTransformRelative[(int32)Component] значение bIsRelative
202     Выходит из ближайшего цикла или switch — break;
204   Ветка EIKRetargetTransformType::RelativeOffset
206     Записывает в RelativeOffsetTransformRelative[(int32)Component] значение bIsRelative
207     Выходит из ближайшего цикла или switch — break;
209   Ветка EIKRetargetTransformType::Bone
211     Записывает в BoneRelative[(int32)Component] значение true
212     Выходит из ближайшего цикла или switch — break;
214   Ветка default
215     Вызывает checkNoEntry()
```

<a id="sym-70423"></a>

## UIKRetargetBoneDetails::OnCopyToClipboard

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetDetails.cpp, строка 219 · function

```
void UIKRetargetBoneDetails::OnCopyToClipboard(ESlateTransformComponent::Type Component,EIKRetargetTransformType TransformType) const
```

AST · строки 219–285

```
224 Объявляет — bool bIsRelative = false;
225 Выбор ветви — switch(TransformType)
227   Ветка EIKRetargetTransformType::Current
229     Записывает в bIsRelative значение CurrentTransformRelative[(int32)Component]
230     Выходит из ближайшего цикла или switch — break;
232   Ветка EIKRetargetTransformType::Reference
234     Записывает в bIsRelative значение ReferenceTransformRelative[(int32)Component]
235     Выходит из ближайшего цикла или switch — break;
237   Ветка EIKRetargetTransformType::RelativeOffset
239     Записывает в bIsRelative значение RelativeOffsetTransformRelative[(int32)Component]
240     Выходит из ближайшего цикла или switch — break;
242   Ветка EIKRetargetTransformType::Bone
244     Записывает в bIsRelative значение BoneRelative[(int32)Component]
245     Выходит из ближайшего цикла или switch — break;
247   Ветка default
248     Вызывает checkNoEntry()
252 Объявляет — const FEulerTransform Transform = GetTransform(TransformType, bIsRelative);
254 Объявляет — FString Content;
255 Выбор ветви — switch(Component)
257   Ветка ESlateTransformComponent::Location
259     Вызывает GetContentFromData(Transform.GetLocation(), Content)
260     Выходит из ближайшего цикла или switch — break;
262   Ветка ESlateTransformComponent::Rotation
264     Вызывает GetContentFromData(Transform.Rotator(), Content)
265     Выходит из ближайшего цикла или switch — break;
267   Ветка ESlateTransformComponent::Scale
269     Вызывает GetContentFromData(Transform.GetScale3D(), Content)
270     Выходит из ближайшего цикла или switch — break;
272   Ветка ESlateTransformComponent::Max
273   Ветка default
275     Вызывает GetContentFromData(Transform, Content)
276     Вызывает TBaseStructure<FTransform>::Get()->ExportText(Content, &Transform, &Transform, nullptr, PPF_None, nullptr)
277     Выходит из ближайшего цикла или switch — break;
281 Если (!Content.IsEmpty())
283   Вызывает FPlatformApplicationMisc::ClipboardCopy(*Content)
```

<a id="sym-70424"></a>

## UIKRetargetBoneDetails::OnPasteFromClipboard

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetDetails.cpp, строка 287 · function

```
void UIKRetargetBoneDetails::OnPasteFromClipboard(ESlateTransformComponent::Type Component,EIKRetargetTransformType TransformType)
```

AST · строки 287–386

```
292 Если (TransformType != EIKRetargetTransformType::RelativeOffset)
294   Завершает вызов без значения
297 Объявляет — const FIKRetargetEditorController* Controller = EditorController.Pin().Get();
298 Если (!Controller)
300   Завершает вызов без значения
304 Объявляет — UIKRetargeterController* AssetController = Controller->AssetController;
305 Если (!AssetController)
307   Завершает вызов без значения
311 Объявляет — FString Content;
312 Вызывает FPlatformApplicationMisc::ClipboardPaste(Content)
313 Если (Content.IsEmpty())
315   Завершает вызов без значения
318 Операция — class FRetargetPasteTransformWidgetErrorPipe : public FOutputDevice { public: int32 NumErrors; FRetargetPasteTransformWidgetErrorPipe(FIKRigLogger* InLog) : FOutputDevice(), NumErrors(0), Log(InLog) {} virtual void Serialize(const TCHAR* V, ELogVerbosity::Type Verbosity, const class FName& Category) override { if (Log) { Log->LogError(LOCTEXT("RetargetPasteError", "Error pasting transform data to bone.")); } NumErrors++; } FIKRigLogger* Log; }
339 Объявляет — FIKRigLogger* Log = nullptr;
340 Если (FIKRetargetProcessor* Processor = Controller->GetRetargetProcessor())
342   Записывает в Log значение &Processor->Log
344 Объявляет — FRetargetPasteTransformWidgetErrorPipe ErrorPipe(Log);
347 Объявляет — const bool bIsRelative = IsComponentRelative(Component, TransformType);
348 Объявляет — FEulerTransform Transform = GetTransform(TransformType, bIsRelative);
350 Объявляет — const ERetargetSourceOrTarget SourceOrTarget = Controller->GetSourceOrTarget();
353 Объявляет — FScopedTransaction Transaction(LOCTEXT("PasteTransform", "Paste Transform"));
354 Вызывает Controller->AssetController->GetAsset()->Modify()
356 Выбор ветви — switch(Component)
358   Ветка ESlateTransformComponent::Location
360     Объявляет — FVector Data = Transform.GetLocation();
361     Объявляет — const TCHAR* Result = TBaseStructure<FVector>::Get()->ImportText(*Content, &Data, nullptr, PPF_None, &ErrorPipe, TBaseStructure<FVector>::Get()->GetName(), true);
362     Если (Result && ErrorPipe.NumErrors == 0)
364       Вызывает Transform.SetLocation(Data)
365       Вызывает Controller->AssetController->GetCurrentRetargetPose(SourceOrTarget).SetRootTranslationDelta(Transform.GetLocation())
367     Выходит из ближайшего цикла или switch — break;
369   Ветка ESlateTransformComponent::Rotation
370   Ветка ESlateTransformComponent::Max
372     Объявляет — FRotator Data = Transform.Rotator();
373     Объявляет — const TCHAR* Result = TBaseStructure<FRotator>::Get()->ImportText(*Content, &Data, nullptr, PPF_None, &ErrorPipe, TBaseStructure<FRotator>::Get()->GetName(), true);
374     Если (Result && ErrorPipe.NumErrors == 0)
376       Вызывает Transform.SetRotator(Data)
377       Вызывает Controller->AssetController->SetRotationOffsetForRetargetPoseBone(SelectedBone, Transform.GetRotation(), SourceOrTarget)
379     Выходит из ближайшего цикла или switch — break;
382   Ветка default
384     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-70425"></a>

## UIKRetargetBoneDetails::OnPasteFromClipboard::FRetargetPasteTransformWidgetErrorPipe::FRetargetPasteTransformWidgetErrorPipe

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetDetails.cpp, строка 324 · function

```
UIKRetargetBoneDetails::OnPasteFromClipboard::FRetargetPasteTransformWidgetErrorPipe::FRetargetPasteTransformWidgetErrorPipe(FIKRigLogger * InLog)
```

AST · строки 324–324

```
324 Инициализирует — : FOutputDevice(), NumErrors(0), Log(InLog)
324 Пустое тело функции.
```

<a id="sym-70426"></a>

## UIKRetargetBoneDetails::OnPasteFromClipboard::FRetargetPasteTransformWidgetErrorPipe::Serialize

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetDetails.cpp, строка 326 · function

```
void UIKRetargetBoneDetails::OnPasteFromClipboard::FRetargetPasteTransformWidgetErrorPipe::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const class FName & Category)
```

AST · строки 326–334

```
328 Если (Log)
330   Вызывает Log->LogError(LOCTEXT("RetargetPasteError", "Error pasting transform data to bone."))
333 Операция — NumErrors++
```

<a id="sym-70427"></a>

## UIKRetargetBoneDetails::GetNumericValue

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetDetails.cpp, строка 388 · function

```
TOptional<FVector::FReal> UIKRetargetBoneDetails::GetNumericValue(EIKRetargetTransformType TransformType,ESlateTransformComponent::Type Component,ESlateRotationRepresentation::Type Representation,ESlateTransformSubComponent::Type SubComponent)
```

AST · строки 388–425

```
394 Объявляет — FEulerTransform Transform = FEulerTransform::Identity;
396 Выбор ветви — switch(TransformType)
398   Ветка EIKRetargetTransformType::Current
400     Записывает в Transform значение GetTransform(TransformType, CurrentTransformRelative[(int32)Component])
401     Выходит из ближайшего цикла или switch — break;
404   Ветка EIKRetargetTransformType::Reference
406     Записывает в Transform значение GetTransform(TransformType, ReferenceTransformRelative[(int32)Component])
407     Выходит из ближайшего цикла или switch — break;
410   Ветка EIKRetargetTransformType::RelativeOffset
412     Записывает в Transform значение GetTransform(TransformType, RelativeOffsetTransformRelative[(int32)Component])
413     Выходит из ближайшего цикла или switch — break;
415   Ветка EIKRetargetTransformType::Bone
417     Записывает в Transform значение GetTransform(TransformType, BoneRelative[(int32)Component])
418     Выходит из ближайшего цикла или switch — break;
420   Ветка default
421     Вызывает checkNoEntry()
424 Возвращает CleanRealValue(SAdvancedTransformInputBox<FEulerTransform>::GetNumericValueFromTransform(Transform, Component, Representation, SubComponent))
```

<a id="sym-70428"></a>

## UIKRetargetBoneDetails::OnNumericValueCommitted

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetDetails.cpp, строка 427 · function

```
void UIKRetargetBoneDetails::OnNumericValueCommitted(ESlateTransformComponent::Type Component,ESlateRotationRepresentation::Type Representation,ESlateTransformSubComponent::Type SubComponent,FVector::FReal Value,ETextCommit::Type CommitType,EIKRetargetTransformType TransformType,bool bIsCommit)
```

AST · строки 427–509

```
436 Объявляет — const bool bIsRelativeOffset = TransformType == EIKRetargetTransformType::RelativeOffset;
437 Объявляет — const bool bIsLocal = TransformType == EIKRetargetTransformType::Bone;
438 Если (!(bIsRelativeOffset || bIsLocal))
440   Завершает вызов без значения
443 Объявляет — const FIKRetargetEditorController* Controller = EditorController.Pin().Get();
444 Если (!Controller)
446   Завершает вызов без значения
449 Объявляет — UIKRetargeterController* AssetController = Controller->AssetController;
450 Если (!AssetController)
452   Завершает вызов без значения
456 Объявляет — const bool bEditingSource = Controller->GetSourceOrTarget() == ERetargetSourceOrTarget::Source;
457 Объявляет — UDebugSkelMeshComponent* Mesh = bEditingSource ? Controller->SourceSkelMeshComponent : Controller->TargetSkelMeshComponent;
458 Если (!(Mesh && Mesh->GetSkeletalMeshAsset()))
460   Завершает вызов без значения
464 Объявляет — const FReferenceSkeleton& RefSkeleton = Mesh->GetSkeletalMeshAsset()->GetRefSkeleton();
465 Объявляет — const int32 BoneIndex = RefSkeleton.FindBoneIndex(SelectedBone);
466 Если (BoneIndex == INDEX_NONE)
468   Завершает вызов без значения
471 Объявляет — const ERetargetSourceOrTarget SourceOrTarget = Controller->GetSourceOrTarget();
473 Выбор ветви — switch (TransformType)
475   Ветка EIKRetargetTransformType::RelativeOffset
477     Вызывает CommitValueAsRelativeOffset( AssetController, RefSkeleton, SourceOrTarget, BoneIndex, Mesh, Component, Representation, SubComponent, Value, bIsCommit)
488     Выходит из ближайшего цикла или switch — break;
490   Ветка EIKRetargetTransformType::Bone
492     Вызывает CommitValueAsBoneSpace( AssetController, RefSkeleton, SourceOrTarget, BoneIndex, Mesh, Component, Representation, SubComponent, Value, bIsCommit)
503     Выходит из ближайшего цикла или switch — break;
505   Ветка default
507     Вызывает checkNoEntry()
```

<a id="sym-70429"></a>

## UIKRetargetBoneDetails::CommitValueAsRelativeOffset

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetDetails.cpp, строка 511 · function

```
void UIKRetargetBoneDetails::CommitValueAsRelativeOffset(UIKRetargeterController * AssetController,const FReferenceSkeleton & RefSkeleton,const ERetargetSourceOrTarget SourceOrTarget,const int32 BoneIndex,UDebugSkelMeshComponent * Mesh,ESlateTransformComponent::Type Component,ESlateRotationRepresentation::Type Representation,ESlateTransformSubComponent::Type SubComponent,FVector::FReal Value,bool bShouldTransact)
```

AST · строки 511–619

```
523 Объявляет — const FIKRetargetEditorController* Controller = EditorController.Pin().Get();
524 Если (!Controller)
526   Завершает вызов без значения
529 Выбор ветви — switch(Component)
531   Ветка ESlateTransformComponent::Location
533     Объявляет — const bool bIsTranslationLocal = RelativeOffsetTransformRelative[0];
534     Объявляет — FTransform CurrentGlobalOffset = FTransform::Identity;
535     Вызывает CurrentGlobalOffset.SetTranslation(AssetController->GetCurrentRetargetPose(SourceOrTarget).GetRootTranslationDelta())
537     Если (bIsTranslationLocal)
540       Объявляет — FTransform CurrentLocalOffset = CurrentGlobalOffset;
541       Объявляет — FTransform ParentGlobalRefTransform = FTransform::Identity;
542       Объявляет — const int32 ParentIndex = RefSkeleton.GetParentIndex(BoneIndex);
543       Если (ParentIndex != INDEX_NONE)
545         Записывает в ParentGlobalRefTransform значение FAnimationRuntime::GetComponentSpaceTransform(RefSkeleton, RefSkeleton.GetRefBonePose(), ParentIndex)
547       Записывает в CurrentLocalOffset значение CurrentLocalOffset.GetRelativeTransform(ParentGlobalRefTransform)
550       Вызывает SAdvancedTransformInputBox<FTransform>::ApplyNumericValueChange(CurrentLocalOffset, Value, Component, Representation, SubComponent)
553       Записывает в CurrentGlobalOffset значение CurrentLocalOffset * ParentGlobalRefTransform
555     Иначе
558       Вызывает SAdvancedTransformInputBox<FTransform>::ApplyNumericValueChange(CurrentGlobalOffset, Value, Component, Representation, SubComponent)
562     Объявляет — FScopedTransaction Transaction(LOCTEXT("EditPelvisTranslation", "Edit Pelvis Pose Translation"), bShouldTransact);
563     Вызывает Controller->AssetController->GetAsset()->Modify()
564     Вызывает Controller->AssetController->GetCurrentRetargetPose(SourceOrTarget).SetRootTranslationDelta(CurrentGlobalOffset.GetTranslation())
566     Выходит из ближайшего цикла или switch — break;
568   Ветка ESlateTransformComponent::Rotation
570     Объявляет — const bool bIsRotationLocal = RelativeOffsetTransformRelative[1];
571     Объявляет — FQuat NewLocalRotationDelta;
573     Если (bIsRotationLocal)
575       Объявляет — const FQuat LocalRotationDelta = AssetController->GetRotationOffsetForRetargetPoseBone(SelectedBone, SourceOrTarget);
576       Объявляет — FEulerTransform LocalDeltaTransform = FEulerTransform(FVector::ZeroVector, LocalRotationDelta.Rotator(), FVector::OneVector);
579       Вызывает SAdvancedTransformInputBox<FEulerTransform>::ApplyNumericValueChange(LocalDeltaTransform, Value, Component, Representation, SubComponent)
580       Записывает в NewLocalRotationDelta значение LocalDeltaTransform.GetRotation()
582     Иначе
584       Объявляет — FTransform ParentGlobalTransform = FTransform::Identity;
585       Объявляет — const int32 ParentIndex = RefSkeleton.GetParentIndex(BoneIndex);
586       Если (ParentIndex != INDEX_NONE)
588         Записывает в ParentGlobalTransform значение Mesh->GetBoneTransform(ParentIndex, FTransform::Identity)
590       Объявляет — FTransform LocalRefTransform = RefSkeleton.GetRefBonePose()[BoneIndex];
591       Объявляет — FTransform CurrentGlobalTransformNoDelta = LocalRefTransform * ParentGlobalTransform;
595       Объявляет — const FQuat LocalRotationDelta = AssetController->GetRotationOffsetForRetargetPoseBone(SelectedBone, SourceOrTarget);
596       Объявляет — FQuat GlobalRefRotationPlusDelta = CurrentGlobalTransformNoDelta.GetRotation() * LocalRotationDelta;
598       Объявляет — FQuat GlobalRotationOffset = GlobalRefRotationPlusDelta * CurrentGlobalTransformNoDelta.GetRotation().Inverse();
600       Объявляет — FEulerTransform GlobalDeltaTransform = FEulerTransform(FVector::ZeroVector, GlobalRotationOffset.Rotator(), FVector::OneVector);
601       Вызывает SAdvancedTransformInputBox<FEulerTransform>::ApplyNumericValueChange(GlobalDeltaTransform, Value, Component, Representation, SubComponent)
604       Объявляет — FQuat NewGlobalDeltaRotation = GlobalDeltaTransform.GetRotation();
605       Объявляет — const FVector RotationAxis = NewGlobalDeltaRotation.GetRotationAxis();
606       Объявляет — const FVector UnRotatedAxis = CurrentGlobalTransformNoDelta.InverseTransformVector(RotationAxis);
607       Записывает в NewLocalRotationDelta значение FQuat(UnRotatedAxis, NewGlobalDeltaRotation.GetAngle())
611     Объявляет — FScopedTransaction Transaction(LOCTEXT("EditRootRotation", "Edit Retarget Pose Rotation"), bShouldTransact);
612     Вызывает Controller->AssetController->GetAsset()->Modify()
613     Вызывает Controller->AssetController->SetRotationOffsetForRetargetPoseBone(SelectedBone, NewLocalRotationDelta, SourceOrTarget)
614     Выходит из ближайшего цикла или switch — break;
616   Ветка default
617     Вызывает checkNoEntry()
```

<a id="sym-70430"></a>

## UIKRetargetBoneDetails::CommitValueAsBoneSpace

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetDetails.cpp, строка 621 · function

```
void UIKRetargetBoneDetails::CommitValueAsBoneSpace(UIKRetargeterController * AssetController,const FReferenceSkeleton & RefSkeleton,const ERetargetSourceOrTarget SourceOrTarget,const int32 BoneIndex,UDebugSkelMeshComponent * Mesh,ESlateTransformComponent::Type Component,ESlateRotationRepresentation::Type Representation,ESlateTransformSubComponent::Type SubComponent,FVector::FReal Value,bool bShouldTransact)
```

AST · строки 621–702

```
633 Объявляет — const FIKRetargetEditorController* Controller = EditorController.Pin().Get();
634 Если (!Controller)
636   Завершает вызов без значения
639 Выбор ветви — switch(Component)
641   Ветка ESlateTransformComponent::Location
643     Объявляет — const bool bIsTranslationLocal = BoneRelative[0];
644     Объявляет — FTransform CurrentGlobalOffset = FTransform::Identity;
645     Вызывает CurrentGlobalOffset.SetTranslation(AssetController->GetCurrentRetargetPose(SourceOrTarget).GetRootTranslationDelta())
647     Если (bIsTranslationLocal)
650       Объявляет — FTransform CurrentLocalOffset = CurrentGlobalOffset;
651       Объявляет — FTransform ParentGlobalRefTransform = FTransform::Identity;
652       Объявляет — const int32 ParentIndex = RefSkeleton.GetParentIndex(BoneIndex);
653       Если (ParentIndex != INDEX_NONE)
655         Записывает в ParentGlobalRefTransform значение FAnimationRuntime::GetComponentSpaceTransform(RefSkeleton, RefSkeleton.GetRefBonePose(), ParentIndex)
657       Записывает в CurrentLocalOffset значение CurrentLocalOffset.GetRelativeTransform(ParentGlobalRefTransform)
660       Вызывает SAdvancedTransformInputBox<FTransform>::ApplyNumericValueChange(CurrentLocalOffset, Value, Component, Representation, SubComponent)
663       Записывает в CurrentGlobalOffset значение CurrentLocalOffset * ParentGlobalRefTransform
665     Иначе
668       Вызывает SAdvancedTransformInputBox<FTransform>::ApplyNumericValueChange(CurrentGlobalOffset, Value, Component, Representation, SubComponent)
672     Объявляет — FScopedTransaction Transaction(LOCTEXT("EditPelvisTranslation", "Edit Pelvis Pose Translation"), bShouldTransact);
673     Вызывает Controller->AssetController->GetAsset()->Modify()
674     Вызывает Controller->AssetController->GetCurrentRetargetPose(SourceOrTarget).SetRootTranslationDelta(CurrentGlobalOffset.GetTranslation())
676     Выходит из ближайшего цикла или switch — break;
678   Ветка ESlateTransformComponent::Rotation
681     Объявляет — FTransform LocalRefTransform = RefSkeleton.GetRefBonePose()[BoneIndex];
682     Объявляет — const FQuat LocalRotationOffset = AssetController->GetRotationOffsetForRetargetPoseBone(SelectedBone, SourceOrTarget);
683     Объявляет — FQuat CombinedLocalRotation = LocalRefTransform.GetRotation() * LocalRotationOffset;
684     Объявляет — FEulerTransform CombinedLocalDeltaTransform = FEulerTransform(FVector::ZeroVector, CombinedLocalRotation.Rotator(), FVector::OneVector);
687     Вызывает SAdvancedTransformInputBox<FEulerTransform>::ApplyNumericValueChange(CombinedLocalDeltaTransform, Value, Component, Representation, SubComponent)
690     Объявляет — FQuat NewLocalRotationDelta = LocalRefTransform.GetRotation().Inverse() * CombinedLocalDeltaTransform.GetRotation();
693     Объявляет — FScopedTransaction Transaction(LOCTEXT("EditRootRotation", "Edit Retarget Pose Rotation"), bShouldTransact);
694     Вызывает Controller->AssetController->GetAsset()->Modify()
695     Вызывает Controller->AssetController->SetRotationOffsetForRetargetPoseBone(SelectedBone, NewLocalRotationDelta, SourceOrTarget)
697     Выходит из ближайшего цикла или switch — break;
699   Ветка default
700     Вызывает checkNoEntry()
```

<a id="sym-70431"></a>

## UIKRetargetBoneDetails::IsRootBone

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetDetails.cpp, строка 704 · function

```
bool UIKRetargetBoneDetails::IsRootBone() const
```

AST · строки 704–714

```
706 Объявляет — const FIKRetargetEditorController* Controller = EditorController.Pin().Get();
707 Если (!Controller)
709   Возвращает false
712 Объявляет — const FName RootBone = Controller->AssetController->GetPelvisBone(Controller->GetSourceOrTarget());
713 Возвращает SelectedBone == RootBone
```

<a id="sym-70432"></a>

## UIKRetargetBoneDetails::OnMultiNumericValueCommitted

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetDetails.cpp, строка 716 · function

```
void UIKRetargetBoneDetails::OnMultiNumericValueCommitted(ESlateTransformComponent::Type Component,ESlateRotationRepresentation::Type Representation,ESlateTransformSubComponent::Type SubComponent,FVector::FReal Value,ETextCommit::Type CommitType,EIKRetargetTransformType TransformType,TArrayView<TObjectPtr<UIKRetargetBoneDetails>> Bones,bool bIsCommit)
```

AST · строки 716–730

```
726 Перебор — for(TObjectPtr<UIKRetargetBoneDetails> Bone : Bones)
728   Вызывает Bone->OnNumericValueCommitted(Component, Representation, SubComponent, Value, CommitType, TransformType, bIsCommit)
```

<a id="sym-70433"></a>

## UIKRetargetBoneDetails::GetContentFromData

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetDetails.cpp, строка 733 · function

```
void UIKRetargetBoneDetails::GetContentFromData(const DataType & InData,FString & Content) const
```

AST · строки 733–736

```
735 Вызывает TBaseStructure<DataType>::Get()->ExportText(Content, &InData, &InData, nullptr, PPF_None, nullptr)
```

<a id="sym-70434"></a>

## UIKRetargetBoneDetails::CleanRealValue

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetDetails.cpp, строка 738 · function

```
TOptional<FVector::FReal> UIKRetargetBoneDetails::CleanRealValue(TOptional<FVector::FReal> InValue)
```

AST · строки 738–747

```
741 Если (InValue.IsSet() && FMath::IsNearlyZero(InValue.GetValue(), UE_KINDA_SMALL_NUMBER))
743   Записывает в InValue значение 0.0f
746 Возвращает InValue
```

<a id="sym-70435"></a>

## FIKRetargetBoneDetailCustomization::CustomizeDetails

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetDetails.cpp, строка 751 · function

```
void FIKRetargetBoneDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 751–931

```
753 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized = DetailBuilder.GetSelectedObjects();
754 Вызывает Bones.Reset()
755 Перебор — for (const TWeakObjectPtr<UObject>& Object : ObjectsBeingCustomized)
757   Если (UIKRetargetBoneDetails* Bone = Cast<UIKRetargetBoneDetails>(Object.Get()))
759     Вызывает Bones.Add(Bone)
763 Если (Bones.IsEmpty())
765   Завершает вызов без значения
768 Если (!Bones[0]->EditorController.IsValid())
770   Завершает вызов без значения
773 Объявляет — const FIKRetargetEditorController& Controller = *Bones[0]->EditorController.Pin().Get();
774 Объявляет — const UIKRetargeterController* AssetController = Controller.AssetController;
776 Объявляет — const bool bIsEditingPose = Controller.IsEditingPose();
778 Объявляет — const FName CurrentRootName = AssetController->GetPelvisBone(Controller.GetSourceOrTarget());
779 Объявляет — const bool bIsRootSelected = Bones[0]->SelectedBone == CurrentRootName;
781 Объявляет — FIKRetargetTransformUIData UIData;
782 Вызывает GetTransformUIData( bIsEditingPose, DetailBuilder, UIData)
784 Объявляет — TSharedPtr<SSegmentedControl<EIKRetargetTransformType>> TransformChoiceWidget = SSegmentedControl<EIKRetargetTransformType>::Create( UIData.TransformTypes, UIData.ButtonLabels, UIData.ButtonTooltips, UIData.VisibleTransforms );
792 Вызывает DetailBuilder.EditCategory(TEXT("Selection")).SetSortOrder(1)
794 Объявляет — IDetailCategoryBuilder& CategoryBuilder = DetailBuilder.EditCategory(TEXT("Transforms"));
795 Вызывает CategoryBuilder.SetSortOrder(2)
796 Операция — CategoryBuilder.AddCustomRow(FText::FromString(TEXT("TransformType"))) .ValueContent() .MinDesiredWidth(375.f) .MaxDesiredWidth(375.f) .HAlign(HAlign_Left) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ TransformChoiceWidget.ToSharedRef() ] ]
812 Объявляет — SAdvancedTransformInputBox<FTransform>::FArguments TransformWidgetArgs = SAdvancedTransformInputBox<FTransform>::FArguments() .ConstructLocation(!bIsEditingPose || (bIsEditingPose && bIsRootSelected)) .ConstructRotation(true) .ConstructScale(!bIsEditingPose) .DisplayRelativeWorld(true) .DisplayScaleLock(false) .AllowEditRotationRepresentation(true) .Font(IDetailLayoutBuilder::GetDetailFont()) .UseQuaternionForRotation(true);
822 Объявляет — TArrayView< TObjectPtr<UIKRetargetBoneDetails> > BonesView = TArrayView< TObjectPtr<UIKRetargetBoneDetails> >(Bones);
824 Цикл — for(int32 PropertyIndex=0;PropertyIndex<UIData.Properties.Num();PropertyIndex++)
826   Объявляет — const EIKRetargetTransformType TransformType = UIData.TransformTypes[PropertyIndex];
829   Объявляет — const bool bIsRelativeOffset = TransformType == EIKRetargetTransformType::RelativeOffset;
830   Объявляет — const bool bIsBoneOffset = TransformType == EIKRetargetTransformType::Bone;
831   Объявляет — const bool bIsEditable = bIsEditingPose && (bIsRelativeOffset || bIsBoneOffset);
833   Вызывает TransformWidgetArgs.IsEnabled(bIsEditable)
835   Если (bIsEditable)
837     Вызывает TransformWidgetArgs.OnNumericValueCommitted_Static( &UIKRetargetBoneDetails::OnMultiNumericValueCommitted, TransformType, BonesView, true)
843     Вызывает TransformWidgetArgs.OnNumericValueChanged_Static( &UIKRetargetBoneDetails::OnMultiNumericValueCommitted, ETextCommit::Default, TransformType, BonesView, false)
850     Вызывает TransformWidgetArgs.OnBeginSliderMovement_Lambda([]( ESlateTransformComponent::Type Component, ESlateRotationRepresentation::Type Representation, ESlateTransformSubComponent::Type SubComponent) { GEditor->BeginTransaction(LOCTEXT("EditRetargetPoseSlider", "Edit Retarget Pose Transform Slider")); })
858     Вызывает TransformWidgetArgs.OnEndSliderMovement_Lambda([]( ESlateTransformComponent::Type Component, ESlateRotationRepresentation::Type Representation, ESlateTransformSubComponent::Type SubComponent, double) { GEditor->EndTransaction(); })
869   Вызывает TransformWidgetArgs.OnGetIsComponentRelative_Lambda( [bIsEditable, BonesView, TransformType](ESlateTransformComponent::Type InComponent) { return BonesView.ContainsByPredicate( [&](const TObjectPtr<UIKRetargetBoneDetails> Bone) { return Bone->IsComponentRelative(InComponent, TransformType); } ); }) .OnIsComponentRelativeChanged_Lambda( [bIsEditable, BonesView, TransformType](ESlateTransformComponent::Type InComponent, bool bIsRelative) { for (const TObjectPtr<UIKRetargetBoneDetails>& Bone: BonesView) { Bone->OnComponentRelativeChanged(InComponent, bIsRelative, TransformType); } } )
884   Вызывает TransformWidgetArgs.OnGetNumericValue_Lambda([BonesView, TransformType]( ESlateTransformComponent::Type Component, ESlateRotationRepresentation::Type Representation, ESlateTransformSubComponent::Type SubComponent) -> TOptional<FVector::FReal> { if (BonesView.IsEmpty() || !BonesView[0]->IsValidLowLevel()) { return TOptional<FVector::FReal>(); } TOptional<FVector::FReal> FirstValue = BonesView[0]->GetNumericValue(TransformType, Component, Representation, SubComponent); if (FirstValue) { for (int32 Index = 1; Index < BonesView.Num(); Index++) { const TOptional<FVector::FReal> CurrentValue = BonesView[Index]->GetNumericValue(TransformType, Component, Representation, SubComponent); if (CurrentValue.IsSet()) { // using a more permissive precision to avoid "Multiple Values" in details panel caused // by floating point noise introduced by normal rotation calculations constexpr double EDITING_PRECISION = 1.e-2; if(! FMath::IsNearlyEqual(FirstValue.GetValue(), CurrentValue.GetValue(), EDITING_PRECISION)) { return TOptional<FVector::FReal>(); } } } } return FirstValue; })
917   Вызывает TransformWidgetArgs.OnCopyToClipboard_UObject(Bones[0].Get(), &UIKRetargetBoneDetails::OnCopyToClipboard, TransformType)
918   Вызывает TransformWidgetArgs.OnPasteFromClipboard_UObject(Bones[0].Get(), &UIKRetargetBoneDetails::OnPasteFromClipboard, TransformType)
920   Вызывает TransformWidgetArgs.Visibility_Lambda([TransformChoiceWidget, TransformType]() -> EVisibility { return TransformChoiceWidget->HasValue(TransformType) ? EVisibility::Visible : EVisibility::Collapsed; })
925   Вызывает SAdvancedTransformInputBox<FTransform>::ConstructGroupedTransformRows( CategoryBuilder, UIData.ButtonLabels[PropertyIndex], UIData.ButtonTooltips[PropertyIndex], TransformWidgetArgs)
```

<a id="sym-70436"></a>

## FIKRetargetBoneDetailCustomization::CustomizeDetails::__anon2958ab3d0102

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetDetails.cpp, строка 854 · function

```
FIKRetargetBoneDetailCustomization::CustomizeDetails::__anon2958ab3d0102( ESlateTransformComponent::Type Component, ESlateRotationRepresentation::Type Representation, ESlateTransformSubComponent::Type SubComponent)
```

Лямбда AST · строки 854–856

```
850 Захват лямбды — []
855 Вызывает GEditor->BeginTransaction(LOCTEXT("EditRetargetPoseSlider", "Edit Retarget Pose Transform Slider"))
```

<a id="sym-70437"></a>

## FIKRetargetBoneDetailCustomization::CustomizeDetails::__anon2958ab3d0202

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetDetails.cpp, строка 863 · function

```
FIKRetargetBoneDetailCustomization::CustomizeDetails::__anon2958ab3d0202( ESlateTransformComponent::Type Component, ESlateRotationRepresentation::Type Representation, ESlateTransformSubComponent::Type SubComponent, double)
```

Лямбда AST · строки 863–865

```
858 Захват лямбды — []
864 Вызывает GEditor->EndTransaction()
```

<a id="sym-70438"></a>

## FIKRetargetBoneDetailCustomization::CustomizeDetails::__anon2958ab3d0302

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetDetails.cpp, строка 870 · function

```
FIKRetargetBoneDetailCustomization::CustomizeDetails::__anon2958ab3d0302(ESlateTransformComponent::Type InComponent)
```

Лямбда AST · строки 870–875

```
869 Захват лямбды — [bIsEditable, BonesView, TransformType]
871 Возвращает BonesView.ContainsByPredicate( [&](const TObjectPtr<UIKRetargetBoneDetails> Bone) { return Bone->IsComponentRelative(InComponent, TransformType); } )
```

<a id="sym-70439"></a>

## FIKRetargetBoneDetailCustomization::CustomizeDetails::__anon2958ab3d0302::__anon2958ab3d0402

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetDetails.cpp, строка 872 · function

```
FIKRetargetBoneDetailCustomization::CustomizeDetails::__anon2958ab3d0302::__anon2958ab3d0402(const TObjectPtr<UIKRetargetBoneDetails> Bone)
```

Лямбда AST · строки 872–874

```
871 Захват лямбды — [&]
873 Возвращает Bone->IsComponentRelative(InComponent, TransformType)
```

<a id="sym-70440"></a>

## FIKRetargetBoneDetailCustomization::CustomizeDetails::__anon2958ab3d0502

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetDetails.cpp, строка 877 · function

```
FIKRetargetBoneDetailCustomization::CustomizeDetails::__anon2958ab3d0502(ESlateTransformComponent::Type InComponent, bool bIsRelative)
```

Лямбда AST · строки 877–882

```
876 Захват лямбды — [bIsEditable, BonesView, TransformType]
878 Перебор — for (const TObjectPtr<UIKRetargetBoneDetails>& Bone: BonesView)
880   Вызывает Bone->OnComponentRelativeChanged(InComponent, bIsRelative, TransformType)
```

<a id="sym-70441"></a>

## FIKRetargetBoneDetailCustomization::CustomizeDetails::__anon2958ab3d0602

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetDetails.cpp, строка 888 · function

```
TOptional<FVector::FReal> FIKRetargetBoneDetailCustomization::CustomizeDetails::__anon2958ab3d0602( ESlateTransformComponent::Type Component, ESlateRotationRepresentation::Type Representation, ESlateTransformSubComponent::Type SubComponent)
```

Лямбда AST · строки 888–914

```
884 Захват лямбды — [BonesView, TransformType]
889 Если (BonesView.IsEmpty() || !BonesView[0]->IsValidLowLevel())
891   Возвращает TOptional<FVector::FReal>()
894 Объявляет — TOptional<FVector::FReal> FirstValue = BonesView[0]->GetNumericValue(TransformType, Component, Representation, SubComponent);
896 Если (FirstValue)
898   Цикл — for (int32 Index = 1; Index < BonesView.Num(); Index++)
900     Объявляет — const TOptional<FVector::FReal> CurrentValue = BonesView[Index]->GetNumericValue(TransformType, Component, Representation, SubComponent);
901     Если (CurrentValue.IsSet())
905       Объявляет — constexpr double EDITING_PRECISION = 1.e-2;
906       Если (! FMath::IsNearlyEqual(FirstValue.GetValue(), CurrentValue.GetValue(), EDITING_PRECISION))
908         Возвращает TOptional<FVector::FReal>()
913 Возвращает FirstValue
```

<a id="sym-70442"></a>

## FIKRetargetBoneDetailCustomization::CustomizeDetails::__anon2958ab3d0702

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetDetails.cpp, строка 921 · function

```
EVisibility FIKRetargetBoneDetailCustomization::CustomizeDetails::__anon2958ab3d0702()
```

Лямбда AST · строки 921–923

```
920 Захват лямбды — [TransformChoiceWidget, TransformType]
922 Возвращает TransformChoiceWidget->HasValue(TransformType) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-70443"></a>

## FIKRetargetBoneDetailCustomization::AddReferencedObjects

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetDetails.cpp, строка 933 · function

```
void FIKRetargetBoneDetailCustomization::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObjects с аргументами Bones. Сам вызов записан как отдельная инструкция.

AST · строки 933–936

```
935 Вызывает Collector.AddReferencedObjects(Bones)
```

<a id="sym-70444"></a>

## FIKRetargetBoneDetailCustomization::GetReferencerName

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetDetails.cpp, строка 938 · function

```
FString FIKRetargetBoneDetailCustomization::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FIKRetargetBoneDetailCustomization". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 938–941

```
940 Возвращает TEXT("FIKRetargetBoneDetailCustomization")
```

<a id="sym-70445"></a>

## FIKRetargetBoneDetailCustomization::GetTransformUIData

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetDetails.cpp, строка 943 · function

```
void FIKRetargetBoneDetailCustomization::GetTransformUIData(const bool bIsEditingPose,const IDetailLayoutBuilder & DetailBuilder,FIKRetargetTransformUIData & OutData) const
```

AST · строки 943–1016

```
949 Объявляет — static TArray<FIKRetargetTransformWidgetData> ReadOnlyTransformMetaData = { FIKRetargetTransformWidgetData( EIKRetargetTransformType::Current, LOCTEXT("CurrentTransform", "Current"), LOCTEXT("CurrentBoneTransformTooltip", "The current transform of the bone.")), FIKRetargetTransformWidgetData( EIKRetargetTransformType::Reference, LOCTEXT("ReferenceTransform", "Reference"), LOCTEXT("ReferenceBoneTransformTooltip", "The reference transform of the bone.")) };
960 Объявляет — static TAttribute<TArray<EIKRetargetTransformType>> ReadOnlyVisibleTransforms = TArray<EIKRetargetTransformType>({EIKRetargetTransformType::Current});
964 Объявляет — static TArray<FIKRetargetTransformWidgetData> EditableTransformMetaData = { FIKRetargetTransformWidgetData( EIKRetargetTransformType::RelativeOffset, LOCTEXT("EditableRelativeOffsetTransform", "Relative Offset"), LOCTEXT("RelativeOffsetBoneTransformTooltip", "The offset transform in the current retarget pose, relative to the reference pose.")), FIKRetargetTransformWidgetData( EIKRetargetTransformType::Bone, LOCTEXT("EditableBoneTransform", "Bone"), LOCTEXT("EditableBoneTransformTooltip", "The offset transform in the current retarget pose, relative to the parent bone.")), FIKRetargetTransformWidgetData( EIKRetargetTransformType::Reference, LOCTEXT("EditableReferenceTransform", "Reference"), LOCTEXT("EditableReferenceBoneTransformTooltip", "The transform of the bone in the reference pose.")) };
979 Объявляет — static TAttribute<TArray<EIKRetargetTransformType>> EditableVisibleTransforms = TArray<EIKRetargetTransformType>({EIKRetargetTransformType::RelativeOffset});
982 Если (bIsEditingPose)
984   Перебор — for (const FIKRetargetTransformWidgetData& TransformData : EditableTransformMetaData)
986     Вызывает OutData.TransformTypes.Add(TransformData.TransformType)
987     Вызывает OutData.ButtonLabels.Add(TransformData.ButtonLabel)
988     Вызывает OutData.ButtonTooltips.Add(TransformData.ButtonTooltip)
991   Записывает в OutData.VisibleTransforms значение EditableVisibleTransforms
993   Вызывает OutData.Properties.Append( { DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UIKRetargetBoneDetails, OffsetTransform)), DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UIKRetargetBoneDetails, LocalTransform)), DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UIKRetargetBoneDetails, ReferenceTransform)) })
1000 Иначе
1002   Перебор — for (const FIKRetargetTransformWidgetData& TransformData : ReadOnlyTransformMetaData)
1004     Вызывает OutData.TransformTypes.Add(TransformData.TransformType)
1005     Вызывает OutData.ButtonLabels.Add(TransformData.ButtonLabel)
1006     Вызывает OutData.ButtonTooltips.Add(TransformData.ButtonTooltip)
1008   Записывает в OutData.VisibleTransforms значение ReadOnlyVisibleTransforms
1010   Вызывает OutData.Properties.Append( { DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UIKRetargetBoneDetails, CurrentTransform)), DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UIKRetargetBoneDetails, ReferenceTransform)) })
```

<a id="sym-70446"></a>

## FIKRetargetEditPoseMode::GetCameraTarget

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditPoseMode.cpp, строка 23 · function

```
bool FIKRetargetEditPoseMode::GetCameraTarget(FSphere & OutTarget) const
```

AST · строки 23–31

```
25 Объявляет — const TSharedPtr<FIKRetargetEditorController> Controller = EditorController.Pin();
26 Если (!Controller.IsValid())
28   Возвращает false
30 Возвращает Controller->GetCameraTargetForSelection(OutTarget)
```

<a id="sym-70447"></a>

## FIKRetargetEditPoseMode::GetAnimPreviewScene

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditPoseMode.cpp, строка 33 · function

```
IPersonaPreviewScene & FIKRetargetEditPoseMode::GetAnimPreviewScene() const
```

Границы Ctags · строки 33–36

```
35 Возвращает *static_cast<IPersonaPreviewScene*>(static_cast<FAssetEditorModeManager*>(Owner)->GetPreviewScene())
```

<a id="sym-70448"></a>

## FIKRetargetEditPoseMode::GetOnScreenDebugInfo

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditPoseMode.cpp, строка 38 · function

```
void FIKRetargetEditPoseMode::GetOnScreenDebugInfo(TArray<FText> & OutDebugInfo) const
```

AST · строки 38–41

```
39 Пустое тело функции.
```

<a id="sym-70449"></a>

## FIKRetargetEditPoseMode::Render

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditPoseMode.cpp, строка 43 · function

```
void FIKRetargetEditPoseMode::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 43–55

```
45 Вызывает FEdMode::Render(View, Viewport, PDI)
47 Объявляет — const FIKRetargetEditorController* Controller = EditorController.Pin().Get();
48 Если (!Controller)
50   Завершает вызов без значения
53 Вызывает Controller->RenderSkeleton(PDI, ERetargetSourceOrTarget::Source)
54 Вызывает Controller->RenderSkeleton(PDI, ERetargetSourceOrTarget::Target)
```

<a id="sym-70450"></a>

## FIKRetargetEditPoseMode::AllowWidgetMove

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditPoseMode.cpp, строка 57 · function

```
bool FIKRetargetEditPoseMode::AllowWidgetMove()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 57–60

```
59 Возвращает false
```

<a id="sym-70451"></a>

## FIKRetargetEditPoseMode::ShouldDrawWidget

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditPoseMode.cpp, строка 62 · function

```
bool FIKRetargetEditPoseMode::ShouldDrawWidget() const
```

Возвращает результат UsesTransformWidget с аргументами CurrentWidgetMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает UsesTransformWidget(CurrentWidgetMode)
```

<a id="sym-70452"></a>

## FIKRetargetEditPoseMode::UsesTransformWidget

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditPoseMode.cpp, строка 67 · function

```
bool FIKRetargetEditPoseMode::UsesTransformWidget() const
```

Возвращает результат UsesTransformWidget с аргументами CurrentWidgetMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает UsesTransformWidget(CurrentWidgetMode)
```

<a id="sym-70453"></a>

## FIKRetargetEditPoseMode::UsesTransformWidget

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditPoseMode.cpp, строка 72 · function

```
bool FIKRetargetEditPoseMode::UsesTransformWidget(UE::Widget::EWidgetMode CheckMode) const
```

AST · строки 72–99

```
74 Объявляет — const TSharedPtr<FIKRetargetEditorController> Controller = EditorController.Pin();
75 Если (!Controller.IsValid())
77   Возвращает false
80 Объявляет — const bool bIsOnlyRootSelected = IsOnlyRootSelected();
81 Объявляет — const bool bIsAnyBoneSelected = !Controller->GetSelectedBones().IsEmpty();
83 Если (!bIsAnyBoneSelected)
85   Возвращает false
88 Если (bIsOnlyRootSelected && CheckMode == UE::Widget::EWidgetMode::WM_Translate)
90   Возвращает true
93 Если (bIsAnyBoneSelected && CheckMode == UE::Widget::EWidgetMode::WM_Rotate)
95   Возвращает true
98 Возвращает false
```

<a id="sym-70454"></a>

## FIKRetargetEditPoseMode::GetWidgetLocation

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditPoseMode.cpp, строка 101 · function

```
FVector FIKRetargetEditPoseMode::GetWidgetLocation() const
```

AST · строки 101–133

```
103 Объявляет — const TSharedPtr<FIKRetargetEditorController> Controller = EditorController.Pin();
104 Если (!Controller.IsValid())
106   Возвращает FVector::ZeroVector
109 Объявляет — const TArray<FName>& SelectedBones = Controller->GetSelectedBones();
110 Если (SelectedBones.IsEmpty())
112   Возвращает FVector::ZeroVector
115 Объявляет — const USkeletalMesh* SkeletalMesh = Controller->GetSkeletalMesh(SourceOrTarget);
116 Если (!SkeletalMesh)
118   Возвращает FVector::ZeroVector
121 Объявляет — const FReferenceSkeleton& RefSkeleton = SkeletalMesh->GetRefSkeleton();
122 Объявляет — const int32 BoneIndex = RefSkeleton.FindBoneIndex(SelectedBones.Last());
123 Если (BoneIndex == INDEX_NONE)
125   Возвращает FVector::ZeroVector
128 Объявляет — float Scale;
129 Объявляет — FVector Offset;
130 Вызывает GetEditedComponentScaleAndOffset(Scale,Offset)
132 Возвращает Controller->GetGlobalRetargetPoseOfBone(SourceOrTarget, BoneIndex, Scale, Offset).GetTranslation()
```

<a id="sym-70455"></a>

## FIKRetargetEditPoseMode::HandleClick

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditPoseMode.cpp, строка 135 · function

```
bool FIKRetargetEditPoseMode::HandleClick(FEditorViewportClient * InViewportClient,HHitProxy * HitProxy,const FViewportClick & Click)
```

AST · строки 135–163

```
137 Объявляет — const TSharedPtr<FIKRetargetEditorController> Controller = EditorController.Pin();
138 Если (!Controller.IsValid())
140   Возвращает false
144 Если (Click.GetKey() != EKeys::LeftMouseButton)
146   Возвращает false
150 Если (HitProxy && HitProxy->IsA(HIKRetargetEditorBoneProxy::StaticGetType()))
152   Объявляет — HIKRetargetEditorBoneProxy* BoneProxy = static_cast<HIKRetargetEditorBoneProxy*>(HitProxy);
153   Объявляет — const TArray<FName> BoneNames{BoneProxy->BoneName};
154   Объявляет — constexpr bool bFromHierarchy = false;
155   Объявляет — const ESelectionEdit EditMode = Click.IsControlDown() || Click.IsShiftDown() ? ESelectionEdit::Add : ESelectionEdit::Replace;
156   Вызывает Controller->EditBoneSelection(BoneNames, EditMode, bFromHierarchy)
157   Возвращает true
161 Вызывает Controller->ClearSelection()
162 Возвращает true
```

<a id="sym-70456"></a>

## FIKRetargetEditPoseMode::StartTracking

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditPoseMode.cpp, строка 165 · function

```
bool FIKRetargetEditPoseMode::StartTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

AST · строки 165–177

```
167 Записывает в TrackingState значение FIKRetargetTrackingState::None
170 Объявляет — const EAxisList::Type CurrentAxis = InViewportClient->GetCurrentWidgetAxis();
171 Если (CurrentAxis == EAxisList::None)
173   Возвращает false
176 Возвращает HandleBeginTransform(InViewportClient)
```

<a id="sym-70457"></a>

## FIKRetargetEditPoseMode::EndTracking

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditPoseMode.cpp, строка 179 · function

```
bool FIKRetargetEditPoseMode::EndTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

Возвращает результат HandleEndTransform с аргументами InViewportClient. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–182

```
181 Возвращает HandleEndTransform(InViewportClient)
```

<a id="sym-70458"></a>

## FIKRetargetEditPoseMode::BeginTransform

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditPoseMode.cpp, строка 184 · function

```
bool FIKRetargetEditPoseMode::BeginTransform(const FGizmoState & InState)
```

AST · строки 184–188

```
186 Записывает в TrackingState значение FIKRetargetTrackingState::None
187 Возвращает HandleBeginTransform(Owner->GetFocusedViewportClient())
```

<a id="sym-70459"></a>

## FIKRetargetEditPoseMode::EndTransform

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditPoseMode.cpp, строка 190 · function

```
bool FIKRetargetEditPoseMode::EndTransform(const FGizmoState & InState)
```

AST · строки 190–193

```
192 Возвращает HandleEndTransform(Owner->GetFocusedViewportClient())
```

<a id="sym-70460"></a>

## FIKRetargetEditPoseMode::HandleBeginTransform

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditPoseMode.cpp, строка 195 · function

```
bool FIKRetargetEditPoseMode::HandleBeginTransform(const FEditorViewportClient * InViewportClient)
```

AST · строки 195–238

```
197 Если (!InViewportClient)
199   Возвращает false
202 Объявляет — const TSharedPtr<FIKRetargetEditorController> Controller = EditorController.Pin();
203 Если (!Controller.IsValid())
205   Возвращает false
209 Объявляет — const bool bTranslating = InViewportClient->GetWidgetMode() == UE::Widget::EWidgetMode::WM_Translate;
210 Объявляет — const bool bRotating = InViewportClient->GetWidgetMode() == UE::Widget::EWidgetMode::WM_Rotate;
211 Объявляет — const bool bAnyBoneSelected = !Controller->GetSelectedBones().IsEmpty();
212 Объявляет — const bool bOnlyRootSelected = IsOnlyRootSelected();
215 Если (bRotating && bAnyBoneSelected)
218   Вызывает GEditor->BeginTransaction(LOCTEXT("RotateRetargetPoseBone", "Rotate Retarget Pose Bone"))
219   Вызывает Controller->AssetController->GetAsset()->Modify()
220   Записывает в TrackingState значение FIKRetargetTrackingState::RotatingBone
221   Вызывает UpdateWidgetTransform()
222   Возвращает true
226 Если (bTranslating && bOnlyRootSelected)
229   Вызывает GEditor->BeginTransaction(LOCTEXT("TranslateRetargetPoseBone", "Translate Retarget Pose Bone"))
230   Вызывает Controller->AssetController->GetAsset()->Modify()
231   Записывает в TrackingState значение FIKRetargetTrackingState::TranslatingRoot
232   Вызывает UpdateWidgetTransform()
233   Записывает в BoneEdit.AccumulatedPositionOffset значение Controller->AssetController->GetCurrentRetargetPose(SourceOrTarget).GetRootTranslationDelta()
234   Возвращает true
237 Возвращает false
```

<a id="sym-70461"></a>

## FIKRetargetEditPoseMode::HandleEndTransform

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditPoseMode.cpp, строка 240 · function

```
bool FIKRetargetEditPoseMode::HandleEndTransform(FEditorViewportClient * InViewportClient)
```

AST · строки 240–263

```
242 Если (!InViewportClient)
244   Возвращает false
247 Если (TrackingState == FIKRetargetTrackingState::None)
249   Объявляет — const bool bIsRootSelected = IsRootSelected();
250   Объявляет — const bool bTranslating = InViewportClient->GetWidgetMode() == UE::Widget::EWidgetMode::WM_Translate;
252   Если (!bIsRootSelected && bTranslating)
254     Вызывает InViewportClient->SetWidgetMode(UE::Widget::EWidgetMode::WM_Rotate)
257   Возвращает true
260 Вызывает GEditor->EndTransaction()
261 Записывает в TrackingState значение FIKRetargetTrackingState::None
262 Возвращает true
```

<a id="sym-70462"></a>

## FIKRetargetEditPoseMode::InputDelta

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditPoseMode.cpp, строка 265 · function

```
bool FIKRetargetEditPoseMode::InputDelta(FEditorViewportClient * InViewportClient,FViewport * InViewport,FVector & InDrag,FRotator & InRot,FVector & InScale)
```

AST · строки 265–340

```
272 Если (TrackingState == FIKRetargetTrackingState::None)
274   Возвращает false
277 Объявляет — const TSharedPtr<FIKRetargetEditorController> Controller = EditorController.Pin();
278 Если (!Controller.IsValid())
280   Возвращает false
283 Объявляет — const TObjectPtr<UIKRetargeterController> AssetController = Controller->AssetController;
284 Если (!AssetController)
286   Возвращает false
290 Если (TrackingState == FIKRetargetTrackingState::RotatingBone)
292   Если (InViewportClient->GetWidgetMode() != UE::Widget::WM_Rotate)
294     Возвращает false
298   Записывает в BoneEdit.AccumulatedGlobalOffset значение InRot.Quaternion() * BoneEdit.AccumulatedGlobalOffset
301   Объявляет — const FVector RotationAxis = BoneEdit.AccumulatedGlobalOffset.GetRotationAxis();
302   Объявляет — const FVector UnRotatedAxis = BoneEdit.GlobalTransform.InverseTransformVector(RotationAxis);
303   Объявляет — const FQuat BoneLocalDelta = FQuat(UnRotatedAxis, BoneEdit.AccumulatedGlobalOffset.GetAngle());
306   Объявляет — const TArray<FName>& SelectedBones = Controller->GetSelectedBones();
307   Цикл — for (int32 SelectionIndex=0; SelectionIndex<SelectedBones.Num(); ++SelectionIndex)
309     Объявляет — const FName& BoneName = SelectedBones[SelectionIndex];
312     Объявляет — const FQuat TotalDeltaRotation = BoneEdit.PreviousDeltaRotation[SelectionIndex] * BoneLocalDelta;
313     Вызывает AssetController->SetRotationOffsetForRetargetPoseBone(BoneName, TotalDeltaRotation, Controller->GetSourceOrTarget())
316   Возвращает true
320 Если (TrackingState == FIKRetargetTrackingState::TranslatingRoot)
322   Если (InViewportClient->GetWidgetMode() != UE::Widget::WM_Translate)
324     Возвращает false
328   Объявляет — float Scale;
329   Объявляет — FVector Offset;
330   Вызывает GetEditedComponentScaleAndOffset(Scale,Offset)
331   Записывает в Scale значение FMath::Max(Scale, UE_KINDA_SMALL_NUMBER)
332   Обновляет BoneEdit.AccumulatedPositionOffset операцией += с InDrag * (1.0f / Scale)
335   Вызывает AssetController->GetCurrentRetargetPose(SourceOrTarget).SetRootTranslationDelta(BoneEdit.AccumulatedPositionOffset)
336   Возвращает true
339 Возвращает false
```

<a id="sym-70463"></a>

## FIKRetargetEditPoseMode::GetCustomDrawingCoordinateSystem

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditPoseMode.cpp, строка 342 · function

```
bool FIKRetargetEditPoseMode::GetCustomDrawingCoordinateSystem(FMatrix & InMatrix,void * InData)
```

AST · строки 342–362

```
344 Объявляет — const TSharedPtr<FIKRetargetEditorController> Controller = EditorController.Pin();
345 Если (!Controller.IsValid())
347   Возвращает false
350 Если (Controller->GetSelectedBones().IsEmpty())
352   Возвращает false
355 Если (TrackingState == FIKRetargetTrackingState::None)
357   Вызывает UpdateWidgetTransform()
360 Записывает в InMatrix значение BoneEdit.GlobalTransform.ToMatrixNoScale().RemoveTranslation()
361 Возвращает true
```

<a id="sym-70464"></a>

## FIKRetargetEditPoseMode::GetCustomInputCoordinateSystem

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditPoseMode.cpp, строка 364 · function

```
bool FIKRetargetEditPoseMode::GetCustomInputCoordinateSystem(FMatrix & InMatrix,void * InData)
```

Возвращает результат GetCustomDrawingCoordinateSystem с аргументами InMatrix, InData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 364–367

```
366 Возвращает GetCustomDrawingCoordinateSystem(InMatrix, InData)
```

<a id="sym-70465"></a>

## FIKRetargetEditPoseMode::Enter

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditPoseMode.cpp, строка 369 · function

```
void FIKRetargetEditPoseMode::Enter()
```

AST · строки 369–388

```
371 Вызывает IPersonaEditMode::Enter()
373 Объявляет — const TSharedPtr<FIKRetargetEditorController> Controller = EditorController.Pin();
374 Если (!Controller.IsValid())
376   Завершает вызов без значения
380 Вызывает BoneEdit.Reset()
383 Объявляет — constexpr bool bKeepBoneSelection = true;
384 Вызывает Controller->ClearSelection(bKeepBoneSelection)
387 Записывает в SourceOrTarget значение Controller->GetSourceOrTarget()
```

<a id="sym-70466"></a>

## FIKRetargetEditPoseMode::Exit

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditPoseMode.cpp, строка 390 · function

```
void FIKRetargetEditPoseMode::Exit()
```

AST · строки 390–399

```
392 Объявляет — const TSharedPtr<FIKRetargetEditorController> Controller = EditorController.Pin();
393 Если (!Controller.IsValid())
395   Завершает вызов без значения
398 Вызывает IPersonaEditMode::Exit()
```

<a id="sym-70467"></a>

## FIKRetargetEditPoseMode::GetEditedComponentScaleAndOffset

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditPoseMode.cpp, строка 401 · function

```
void FIKRetargetEditPoseMode::GetEditedComponentScaleAndOffset(float & OutScale,FVector & OutOffset) const
```

AST · строки 401–415

```
403 Записывает в OutScale значение 1.0f
404 Записывает в OutOffset значение FVector::Zero()
406 Объявляет — const bool bIsSource = EditorController.Pin()->GetSourceOrTarget() == ERetargetSourceOrTarget::Source;
407 Объявляет — const UIKRetargeter* Asset = EditorController.Pin()->AssetController->GetAsset();
408 Если (!Asset)
410   Завершает вызов без значения
413 Записывает в OutScale значение bIsSource ? 1.0f : Asset->TargetMeshScale
414 Записывает в OutOffset значение bIsSource ? Asset->SourceMeshOffset : Asset->TargetMeshOffset
```

<a id="sym-70468"></a>

## FIKRetargetEditPoseMode::UpdateWidgetTransform

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditPoseMode.cpp, строка 417 · function

```
void FIKRetargetEditPoseMode::UpdateWidgetTransform()
```

AST · строки 417–467

```
419 Объявляет — const TSharedPtr<FIKRetargetEditorController> Controller = EditorController.Pin();
420 Если (!Controller.IsValid())
422   Записывает в BoneEdit.GlobalTransform значение FTransform::Identity
423   Завершает вызов без значения
426 Объявляет — const TArray<FName>& SelectedBones = Controller->GetSelectedBones();
427 Если (SelectedBones.IsEmpty())
429   Записывает в BoneEdit.GlobalTransform значение FTransform::Identity
430   Завершает вызов без значения
433 Объявляет — const USkeletalMesh* SkeletalMesh = Controller->GetSkeletalMesh(SourceOrTarget);
434 Если (!SkeletalMesh)
436   Записывает в BoneEdit.GlobalTransform значение FTransform::Identity
437   Завершает вызов без значения
440 Объявляет — const FReferenceSkeleton& RefSkeleton = SkeletalMesh->GetRefSkeleton();
441 Объявляет — const int32 BoneIndex = RefSkeleton.FindBoneIndex(SelectedBones.Last());
442 Если (BoneIndex == INDEX_NONE)
444   Записывает в BoneEdit.GlobalTransform значение FTransform::Identity
445   Завершает вызов без значения
448 Объявляет — float Scale;
449 Объявляет — FVector Offset;
450 Вызывает GetEditedComponentScaleAndOffset(Scale,Offset)
452 Записывает в BoneEdit.Name значение SelectedBones.Last()
453 Записывает в BoneEdit.Index значение BoneIndex
454 Записывает в BoneEdit.GlobalTransform значение Controller->GetGlobalRetargetPoseOfBone(SourceOrTarget, BoneEdit.Index, Scale, Offset)
455 Записывает в BoneEdit.AccumulatedGlobalOffset значение FQuat::Identity
457 Вызывает BoneEdit.PreviousDeltaRotation.Reset()
458 Объявляет — const FIKRetargetPose& RetargetPose = Controller->AssetController->GetCurrentRetargetPose(SourceOrTarget);
459 Цикл — for (int32 SelectionIndex=0; SelectionIndex<SelectedBones.Num(); ++SelectionIndex)
461   Объявляет — FQuat PrevDeltaRotation = RetargetPose.GetDeltaRotationForBone(SelectedBones[SelectionIndex]);
462   Вызывает BoneEdit.PreviousDeltaRotation.Add(PrevDeltaRotation)
465 Объявляет — const int32 ParentIndex = RefSkeleton.GetParentIndex(BoneEdit.Index);
466 Записывает в BoneEdit.ParentGlobalTransform значение Controller->GetGlobalRetargetPoseOfBone(SourceOrTarget, ParentIndex, Scale, Offset)
```

<a id="sym-70469"></a>

## FIKRetargetEditPoseMode::IsRootSelected

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditPoseMode.cpp, строка 469 · function

```
bool FIKRetargetEditPoseMode::IsRootSelected() const
```

AST · строки 469–480

```
471 Объявляет — const TSharedPtr<FIKRetargetEditorController> Controller = EditorController.Pin();
472 Если (!Controller.IsValid())
474   Возвращает false
477 Объявляет — const TArray<FName>& SelectedBones = Controller->GetSelectedBones();
478 Объявляет — const FName& RootName = Controller->AssetController->GetPelvisBone(SourceOrTarget);
479 Возвращает SelectedBones.Contains(RootName)
```

<a id="sym-70470"></a>

## FIKRetargetEditPoseMode::IsOnlyRootSelected

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditPoseMode.cpp, строка 482 · function

```
bool FIKRetargetEditPoseMode::IsOnlyRootSelected() const
```

AST · строки 482–497

```
484 Объявляет — const TSharedPtr<FIKRetargetEditorController> Controller = EditorController.Pin();
485 Если (!Controller.IsValid())
487   Возвращает false
490 Объявляет — const TArray<FName>& SelectedBones = Controller->GetSelectedBones();
491 Если (SelectedBones.Num() != 1)
493   Возвращает false
496 Возвращает Controller->AssetController->GetPelvisBone(SourceOrTarget) == SelectedBones[0]
```

<a id="sym-70471"></a>

## FIKRetargetEditPoseMode::Tick

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditPoseMode.cpp, строка 499 · function

```
void FIKRetargetEditPoseMode::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

AST · строки 499–504

```
501 Вызывает FEdMode::Tick(ViewportClient, DeltaTime)
503 Записывает в CurrentWidgetMode значение ViewportClient->GetWidgetMode()
```

<a id="sym-70472"></a>

## FIKRetargetEditPoseMode::DrawHUD

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditPoseMode.cpp, строка 506 · function

```
void FIKRetargetEditPoseMode::DrawHUD(FEditorViewportClient * ViewportClient,FViewport * Viewport,const FSceneView * View,FCanvas * Canvas)
```

Передаёт управление FEdMode::DrawHUD с аргументами ViewportClient, Viewport, View, Canvas. Сам вызов записан как отдельная инструкция.

AST · строки 506–509

```
508 Вызывает FEdMode::DrawHUD(ViewportClient, Viewport, View, Canvas)
```

<a id="sym-70473"></a>

## FIKRetargetEditor::FIKRetargetEditor

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditor.cpp, строка 38 · function

```
FIKRetargetEditor::FIKRetargetEditor()
```

AST · строки 38–42

```
39 Инициализирует — : EditorController(MakeShared<FIKRetargetEditorController>()) , PreviousTime(-1.0f)
41 Пустое тело функции.
```

<a id="sym-70474"></a>

## FIKRetargetEditor::InitAssetEditor

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditor.cpp, строка 44 · function

```
void FIKRetargetEditor::InitAssetEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UIKRetargeter * InAsset)
```

AST · строки 44–97

```
49 Вызывает EditorController->Initialize(SharedThis(this), InAsset)
51 Вызывает BindCommands()
53 Объявляет — FPersonaToolkitArgs PersonaToolkitArgs;
54 Записывает в PersonaToolkitArgs.OnPreviewSceneCreated значение FOnPreviewSceneCreated::FDelegate::CreateSP(this, &FIKRetargetEditor::HandlePreviewSceneCreated)
55 Записывает в PersonaToolkitArgs.OnPreviewSceneSettingsCustomized значение FOnPreviewSceneSettingsCustomized::FDelegate::CreateSP(this, &FIKRetargetEditor::HandleOnPreviewSceneSettingsCustomized)
57 Объявляет — FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona");
58 Записывает в PersonaToolkit значение PersonaModule.CreatePersonaToolkit(InAsset, PersonaToolkitArgs)
60 Объявляет — constexpr bool bCreateDefaultStandaloneMenu = true;
61 Объявляет — constexpr bool bCreateDefaultToolbar = true;
62 Вызывает FAssetEditorToolkit::InitAssetEditor( Mode, InitToolkitHost, IKRetargetEditorAppName, FTabManager::FLayout::NullLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, InAsset)
72 Вызывает AddApplicationMode( IKRetargetApplicationModes::IKRetargetApplicationMode, MakeShareable(new FIKRetargetApplicationMode(SharedThis(this), PersonaToolkit->GetPreviewScene())))
75 Вызывает SetCurrentMode(IKRetargetApplicationModes::IKRetargetApplicationMode)
78 Вызывает GetEditorModeManager().SetDefaultMode(FIKRetargetDefaultMode::ModeName)
81 Вызывает GetEditorModeManager().ActivateMode(FIKRetargetDefaultMode::ModeName)
82 Объявляет — FIKRetargetDefaultMode* DefaultMode = GetEditorModeManager().GetActiveModeTyped<FIKRetargetDefaultMode>(FIKRetargetDefaultMode::ModeName);
83 Вызывает DefaultMode->SetEditorController(EditorController)
84 Вызывает GetEditorModeManager().DeactivateMode(FIKRetargetDefaultMode::ModeName)
87 Вызывает GetEditorModeManager().ActivateMode(FIKRetargetEditPoseMode::ModeName)
88 Объявляет — FIKRetargetEditPoseMode* EditPoseMode = GetEditorModeManager().GetActiveModeTyped<FIKRetargetEditPoseMode>(FIKRetargetEditPoseMode::ModeName);
89 Вызывает EditPoseMode->SetEditorController(EditorController)
90 Вызывает GetEditorModeManager().DeactivateMode(FIKRetargetEditPoseMode::ModeName)
92 Вызывает ExtendToolbar()
93 Вызывает RegenerateMenusAndToolbars()
96 Вызывает EditorController->SetRetargeterMode(ERetargeterOutputMode::RunRetarget)
```

<a id="sym-70475"></a>

## FIKRetargetEditor::OnClose

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditor.cpp, строка 99 · function

```
void FIKRetargetEditor::OnClose()
```

AST · строки 99–103

```
101 Вызывает FPersonaAssetEditorToolkit::OnClose()
102 Вызывает EditorController->Close()
```

<a id="sym-70476"></a>

## FIKRetargetEditor::RegisterTabSpawners

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditor.cpp, строка 105 · function

```
void FIKRetargetEditor::RegisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 105–111

```
107 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_IKRigEditor", "IK Rig Editor"))
108 Объявляет — TSharedRef<FWorkspaceItem> WorkspaceMenuCategoryRef = WorkspaceMenuCategory.ToSharedRef();
110 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
```

<a id="sym-70477"></a>

## FIKRetargetEditor::UnregisterTabSpawners

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditor.cpp, строка 113 · function

```
void FIKRetargetEditor::UnregisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

Передаёт управление FAssetEditorToolkit::UnregisterTabSpawners с аргументами InTabManager. Сам вызов записан как отдельная инструкция.

AST · строки 113–116

```
115 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
```

<a id="sym-70478"></a>

## FIKRetargetEditor::BindCommands

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditor.cpp, строка 118 · function

```
void FIKRetargetEditor::BindCommands()
```

AST · строки 118–292

```
120 Объявляет — const FIKRetargetCommands& Commands = FIKRetargetCommands::Get();
125 Вызывает ToolkitCommands->MapAction( Commands.RunRetargeter, FExecuteAction::CreateSP(EditorController, &FIKRetargetEditorController::SetRetargeterMode, ERetargeterOutputMode::RunRetarget), FCanExecuteAction::CreateSP(EditorController, &FIKRetargetEditorController::IsReadyToRetarget))
130 Вызывает ToolkitCommands->MapAction( Commands.EditRetargetPose, FExecuteAction::CreateSP(EditorController, &FIKRetargetEditorController::SetRetargeterMode, ERetargeterOutputMode::EditRetargetPose), FCanExecuteAction::CreateSP(EditorController, &FIKRetargetEditorController::IsCurrentMeshLoaded), FIsActionChecked())
137 Вызывает ToolkitCommands->MapAction( Commands.ShowAssetSettings, FExecuteAction::CreateLambda([this]() { UIKRetargeter* Asset = EditorController->AssetController->GetAsset(); return EditorController->SetDetailsObject(Asset); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() ->bool { const UIKRetargeter* Asset = EditorController->AssetController->GetAsset(); return EditorController->IsObjectInDetailsView(Asset); }))
151 Вызывает ToolkitCommands->MapAction( Commands.ShowOverrideSets, FExecuteAction::CreateLambda([this]() { TSharedPtr<SDockTab> Tab = TabManager->TryInvokeTab(FIKRetargetOverridesTabSummoner::TabID); if (Tab.IsValid()) { Tab->ActivateInParent(ETabActivationCause::SetDirectly); if (TSharedPtr<SWindow> ParentWindow = Tab->GetParentWindow()) { ParentWindow->BringToFront(); } } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() ->bool { TSharedPtr<SDockTab> ExistingTab = TabManager->FindExistingLiveTab(FIKRetargetOverridesTabSummoner::TabID); return ExistingTab.IsValid() && ExistingTab->IsForeground(); }))
173 Вызывает ToolkitCommands->MapAction( Commands.ShowVariables, FExecuteAction::CreateLambda([this]() { TSharedPtr<SDockTab> Tab = TabManager->TryInvokeTab(FIKRetargetVariablesTabSummoner::TabID); if (Tab.IsValid()) { Tab->ActivateInParent(ETabActivationCause::SetDirectly); if (TSharedPtr<SWindow> ParentWindow = Tab->GetParentWindow()) { ParentWindow->BringToFront(); } } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() ->bool { TSharedPtr<SDockTab> ExistingTab = TabManager->FindExistingLiveTab(FIKRetargetVariablesTabSummoner::TabID); return ExistingTab.IsValid() && ExistingTab->IsForeground(); }))
199 Вызывает ToolkitCommands->MapAction( Commands.ResetAllBones, FExecuteAction::CreateSP(EditorController, &FIKRetargetEditorController::HandleResetAllBones), FCanExecuteAction::CreateSP(EditorController, &FIKRetargetEditorController::IsEditingPose), EUIActionRepeatMode::RepeatDisabled)
205 Вызывает ToolkitCommands->MapAction( Commands.ResetSelectedBones, FExecuteAction::CreateSP(EditorController, &FIKRetargetEditorController::HandleResetSelectedBones), FCanExecuteAction::CreateSP(EditorController, &FIKRetargetEditorController::IsEditingPoseWithAnyBoneSelected), EUIActionRepeatMode::RepeatDisabled)
211 Вызывает ToolkitCommands->MapAction( Commands.ResetSelectedAndChildrenBones, FExecuteAction::CreateSP(EditorController, &FIKRetargetEditorController::HandleResetSelectedAndChildrenBones), FCanExecuteAction::CreateSP(EditorController, &FIKRetargetEditorController::IsEditingPoseWithAnyBoneSelected), EUIActionRepeatMode::RepeatDisabled)
217 Вызывает ToolkitCommands->MapAction( Commands.NewRetargetPose, FExecuteAction::CreateSP(EditorController, &FIKRetargetEditorController::HandleNewPose), FCanExecuteAction(), EUIActionRepeatMode::RepeatDisabled)
223 Вызывает ToolkitCommands->MapAction( Commands.DuplicateRetargetPose, FExecuteAction::CreateSP(EditorController, &FIKRetargetEditorController::HandleDuplicatePose), FCanExecuteAction(), EUIActionRepeatMode::RepeatDisabled)
229 Вызывает ToolkitCommands->MapAction( Commands.DeleteRetargetPose, FExecuteAction::CreateSP(EditorController, &FIKRetargetEditorController::HandleDeletePose), FCanExecuteAction::CreateSP(EditorController, &FIKRetargetEditorController::CanDeletePose), EUIActionRepeatMode::RepeatDisabled)
235 Вызывает ToolkitCommands->MapAction( Commands.RenameRetargetPose, FExecuteAction::CreateSP(EditorController, &FIKRetargetEditorController::HandleRenamePose), FCanExecuteAction::CreateSP(EditorController, &FIKRetargetEditorController::CanRenamePose), EUIActionRepeatMode::RepeatDisabled)
245 Вызывает ToolkitCommands->MapAction( Commands.AlignAllBones, FExecuteAction::CreateSP(EditorController, &FIKRetargetEditorController::HandleAlignBones, false /* include children*/, true /*all bones*/), FCanExecuteAction::CreateSP(EditorController, &FIKRetargetEditorController::IsEditingPose), EUIActionRepeatMode::RepeatDisabled)
251 Вызывает ToolkitCommands->MapAction( Commands.AlignSelected, FExecuteAction::CreateSP(EditorController, &FIKRetargetEditorController::HandleAlignBones, false /* include children*/, false /*all bones*/), FCanExecuteAction::CreateSP(EditorController, &FIKRetargetEditorController::IsEditingPoseWithAnyBoneSelected), EUIActionRepeatMode::RepeatDisabled)
257 Вызывает ToolkitCommands->MapAction( Commands.AlignSelectedAndChildren, FExecuteAction::CreateSP(EditorController, &FIKRetargetEditorController::HandleAlignBones, true /* include children*/, false /*all bones*/), FCanExecuteAction::CreateSP(EditorController, &FIKRetargetEditorController::IsEditingPoseWithAnyBoneSelected), EUIActionRepeatMode::RepeatDisabled)
263 Вызывает ToolkitCommands->MapAction( Commands.SnapCharacterToGround, FExecuteAction::CreateSP(EditorController, &FIKRetargetEditorController::HandleSnapToGround), FCanExecuteAction::CreateSP(EditorController, &FIKRetargetEditorController::IsEditingPose), EUIActionRepeatMode::RepeatDisabled)
273 Объявляет — const TSharedRef<FIKRetargetPoseExporter> PoseExporterRef = EditorController->PoseExporter.ToSharedRef();
275 Вызывает ToolkitCommands->MapAction( Commands.ImportRetargetPose, FExecuteAction::CreateSP(PoseExporterRef, &FIKRetargetPoseExporter::HandleImportFromPoseAsset), FCanExecuteAction(), EUIActionRepeatMode::RepeatDisabled)
281 Вызывает ToolkitCommands->MapAction( Commands.ImportRetargetPoseFromAnim, FExecuteAction::CreateSP(PoseExporterRef, &FIKRetargetPoseExporter::HandleImportFromSequenceAsset), FCanExecuteAction(), EUIActionRepeatMode::RepeatDisabled)
287 Вызывает ToolkitCommands->MapAction( Commands.ExportRetargetPose, FExecuteAction::CreateSP(PoseExporterRef, &FIKRetargetPoseExporter::HandleExportPoseAsset), FCanExecuteAction(), EUIActionRepeatMode::RepeatDisabled)
```

<a id="sym-70479"></a>

## FIKRetargetEditor::BindCommands::__anon8beb15be0102

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditor.cpp, строка 140 · function

```
FIKRetargetEditor::BindCommands::__anon8beb15be0102()
```

Лямбда AST · строки 140–143

```
139 Захват лямбды — [this]
141 Объявляет — UIKRetargeter* Asset = EditorController->AssetController->GetAsset();
142 Возвращает EditorController->SetDetailsObject(Asset)
```

<a id="sym-70480"></a>

## FIKRetargetEditor::BindCommands::__anon8beb15be0202

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditor.cpp, строка 146 · function

```
bool FIKRetargetEditor::BindCommands::__anon8beb15be0202()
```

Лямбда AST · строки 146–149

```
145 Захват лямбды — [this]
147 Объявляет — const UIKRetargeter* Asset = EditorController->AssetController->GetAsset();
148 Возвращает EditorController->IsObjectInDetailsView(Asset)
```

<a id="sym-70481"></a>

## FIKRetargetEditor::BindCommands::__anon8beb15be0302

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditor.cpp, строка 154 · function

```
FIKRetargetEditor::BindCommands::__anon8beb15be0302()
```

Лямбда AST · строки 154–165

```
153 Захват лямбды — [this]
155 Объявляет — TSharedPtr<SDockTab> Tab = TabManager->TryInvokeTab(FIKRetargetOverridesTabSummoner::TabID);
156 Если (Tab.IsValid())
158   Вызывает Tab->ActivateInParent(ETabActivationCause::SetDirectly)
160   Если (TSharedPtr<SWindow> ParentWindow = Tab->GetParentWindow())
162     Вызывает ParentWindow->BringToFront()
```

<a id="sym-70482"></a>

## FIKRetargetEditor::BindCommands::__anon8beb15be0402

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditor.cpp, строка 168 · function

```
bool FIKRetargetEditor::BindCommands::__anon8beb15be0402()
```

Лямбда AST · строки 168–171

```
167 Захват лямбды — [this]
169 Объявляет — TSharedPtr<SDockTab> ExistingTab = TabManager->FindExistingLiveTab(FIKRetargetOverridesTabSummoner::TabID);
170 Возвращает ExistingTab.IsValid() && ExistingTab->IsForeground()
```

<a id="sym-70483"></a>

## FIKRetargetEditor::BindCommands::__anon8beb15be0502

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditor.cpp, строка 176 · function

```
FIKRetargetEditor::BindCommands::__anon8beb15be0502()
```

Лямбда AST · строки 176–187

```
175 Захват лямбды — [this]
177 Объявляет — TSharedPtr<SDockTab> Tab = TabManager->TryInvokeTab(FIKRetargetVariablesTabSummoner::TabID);
178 Если (Tab.IsValid())
180   Вызывает Tab->ActivateInParent(ETabActivationCause::SetDirectly)
182   Если (TSharedPtr<SWindow> ParentWindow = Tab->GetParentWindow())
184     Вызывает ParentWindow->BringToFront()
```

<a id="sym-70484"></a>

## FIKRetargetEditor::BindCommands::__anon8beb15be0602

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditor.cpp, строка 190 · function

```
bool FIKRetargetEditor::BindCommands::__anon8beb15be0602()
```

Лямбда AST · строки 190–193

```
189 Захват лямбды — [this]
191 Объявляет — TSharedPtr<SDockTab> ExistingTab = TabManager->FindExistingLiveTab(FIKRetargetVariablesTabSummoner::TabID);
192 Возвращает ExistingTab.IsValid() && ExistingTab->IsForeground()
```

<a id="sym-70485"></a>

## FIKRetargetEditor::ExtendToolbar

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditor.cpp, строка 294 · function

```
void FIKRetargetEditor::ExtendToolbar()
```

AST · строки 294–306

```
296 Объявляет — TSharedPtr<FExtender> ToolbarExtender = MakeShareable(new FExtender);
298 Вызывает AddToolbarExtender(ToolbarExtender)
300 Вызывает ToolbarExtender->AddToolBarExtension( "Asset", EExtensionHook::After, GetToolkitCommands(), FToolBarExtensionDelegate::CreateSP(this, &FIKRetargetEditor::FillToolbar) )
```

<a id="sym-70486"></a>

## FIKRetargetEditor::FillToolbar

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditor.cpp, строка 308 · function

```
void FIKRetargetEditor::FillToolbar(FToolBarBuilder & ToolbarBuilder)
```

AST · строки 308–348

```
310 Вызывает ToolbarBuilder.BeginSection("Retarget Modes")
312 Вызывает ToolbarBuilder.AddToolBarButton( FExecuteAction::CreateLambda([this]{ EditorController->SetRetargetModeToPreviousMode(); }), NAME_None, TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateSP(EditorController, &FIKRetargetEditorController::GetRetargeterModeLabel)), TAttribute<FText>(), TAttribute<FSlateIcon>::Create(TAttribute<FSlateIcon>::FGetter::CreateSP(EditorController, &FIKRetargetEditorController::GetCurrentRetargetModeIcon)) )
320 Вызывает ToolbarBuilder.EndSection()
322 Вызывает ToolbarBuilder.AddWidget(SNew(SSpacer), NAME_None, true, HAlign_Right)
324 Вызывает ToolbarBuilder.BeginSection("Show Settings")
326 Вызывает ToolbarBuilder.AddToolBarButton( FIKRetargetCommands::Get().ShowAssetSettings, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FIKRetargetEditorStyle::Get().GetStyleSetName(),"IKRetarget.AssetSettings"))
333 Вызывает ToolbarBuilder.AddToolBarButton( FIKRetargetCommands::Get().ShowOverrideSets, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FIKRetargetEditorStyle::Get().GetStyleSetName(),"IKRetarget.AssetSettings"))
340 Вызывает ToolbarBuilder.AddToolBarButton( FIKRetargetCommands::Get().ShowVariables, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FIKRetargetEditorStyle::Get().GetStyleSetName(),"IKRetarget.AssetSettings"))
347 Вызывает ToolbarBuilder.EndSection()
```

<a id="sym-70487"></a>

## FIKRetargetEditor::FillToolbar::__anon8beb15be0702

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditor.cpp, строка 313 · function

```
FIKRetargetEditor::FillToolbar::__anon8beb15be0702
```

Лямбда AST · строки 313–313

```
313 Захват лямбды — [this]
313 Вызывает EditorController->SetRetargetModeToPreviousMode()
```

<a id="sym-70488"></a>

## FIKRetargetEditor::GetToolkitFName

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditor.cpp, строка 350 · function

```
FName FIKRetargetEditor::GetToolkitFName() const
```

Возвращает результат FName с аргументами "IKRetargetEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 350–353

```
352 Возвращает FName("IKRetargetEditor")
```

<a id="sym-70489"></a>

## FIKRetargetEditor::GetBaseToolkitName

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditor.cpp, строка 355 · function

```
FText FIKRetargetEditor::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "IKRetargetEditorAppLabel", "IK Retarget Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 355–358

```
357 Возвращает LOCTEXT("IKRetargetEditorAppLabel", "IK Retarget Editor")
```

<a id="sym-70490"></a>

## FIKRetargetEditor::GetToolkitName

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditor.cpp, строка 360 · function

```
FText FIKRetargetEditor::GetToolkitName() const
```

AST · строки 360–363

```
362 Возвращает FText::FromString(EditorController->AssetController->GetAsset()->GetName())
```

<a id="sym-70491"></a>

## FIKRetargetEditor::GetWorldCentricTabColorScale

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditor.cpp, строка 365 · function

```
FLinearColor FIKRetargetEditor::GetWorldCentricTabColorScale() const
```

AST · строки 365–368

```
367 Возвращает FLinearColor::White
```

<a id="sym-70492"></a>

## FIKRetargetEditor::GetWorldCentricTabPrefix

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditor.cpp, строка 370 · function

```
FString FIKRetargetEditor::GetWorldCentricTabPrefix() const
```

Возвращает результат TEXT с аргументами "IKRetargetEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 370–373

```
372 Возвращает TEXT("IKRetargetEditor")
```

<a id="sym-70493"></a>

## FIKRetargetEditor::Tick

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditor.cpp, строка 375 · function

```
void FIKRetargetEditor::Tick(float DeltaTime)
```

AST · строки 375–396

```
378 Вызывает EditorController->UpdateSkeletalMeshComponents()
381 Объявляет — const float CurrentTime = EditorController->SourceAnimInstance->GetCurrentTime();
382 Объявляет — constexpr float MaxSkipTimeBeforeReset = 0.25f;
383 Если (CurrentTime < PreviousTime || CurrentTime > PreviousTime + MaxSkipTimeBeforeReset)
385   Вызывает EditorController->OnPlaybackReset()
387 Записывает в PreviousTime значение CurrentTime
390 Вызывает GetPersonaToolkit()->GetPreviewScene()->InvalidateViews()
393 Объявляет — const int32 SourceLOD = EditorController->SourceSkelMeshComponent->GetForcedLOD();
394 Вызывает EditorController->TargetSkelMeshComponent->SetDebugForcedLOD(SourceLOD)
395 Записывает в EditorController->TargetSkelMeshComponent->bTrackAttachedInstanceLOD значение false
```

<a id="sym-70494"></a>

## FIKRetargetEditor::GetStatId

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditor.cpp, строка 398 · function

```
TStatId FIKRetargetEditor::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FIKRetargetEditor, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 398–401

```
400 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FIKRetargetEditor, STATGROUP_Tickables)
```

<a id="sym-70495"></a>

## FIKRetargetEditor::HandleViewportCreated

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditor.cpp, строка 403 · function

```
void FIKRetargetEditor::HandleViewportCreated(const TSharedRef<class IPersonaViewport> & InViewport)
```

AST · строки 403–455

```
406 Объявляет — FEditorViewportClient& ViewportClient = InViewport->GetViewportClient();
407 Если (FAnimationViewportClient* AnimViewportClient = static_cast<FAnimationViewportClient*>(&ViewportClient))
409   Вызывает AnimViewportClient->OnSetBoneSize.BindLambda([this](float InBoneSize) { if (UIKRetargeter* Asset = EditorController->AssetController->GetAsset()) { Asset->Modify(); Asset->BoneDrawSize = InBoneSize; } })
418   Вызывает AnimViewportClient->OnGetBoneSize.BindLambda([this]() -> float { if (const UIKRetargeter* Asset = EditorController->AssetController->GetAsset()) { return Asset->BoneDrawSize; } return 1.0f; })
429 Объявляет — auto GetBorderColorAndOpacity = [this]() { // no processor or processor not initialized const FIKRetargetProcessor* Processor = EditorController.Get().GetRetargetProcessor(); if (!Processor || !Processor->IsInitialized() ) { return FLinearColor::Red; } const ERetargeterOutputMode OutputMode = EditorController.Get().GetRetargeterMode(); if (OutputMode == ERetargeterOutputMode::RunRetarget) { return FLinearColor::Transparent; } return FLinearColor::Blue; };
447 Вызывает InViewport->AddOverlayWidget( SNew(SBorder) .BorderImage(FIKRetargetEditorStyle::Get().GetBrush( "IKRetarget.Viewport.Border")) .BorderBackgroundColor_Lambda(GetBorderColorAndOpacity) .Visibility(EVisibility::HitTestInvisible) .Padding(0.0f) .ShowEffectWhenDisabled(false) )
```

<a id="sym-70496"></a>

## FIKRetargetEditor::HandleViewportCreated::__anon8beb15be0802

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditor.cpp, строка 410 · function

```
FIKRetargetEditor::HandleViewportCreated::__anon8beb15be0802(float InBoneSize)
```

Лямбда AST · строки 410–416

```
409 Захват лямбды — [this]
411 Если (UIKRetargeter* Asset = EditorController->AssetController->GetAsset())
413   Вызывает Asset->Modify()
414   Записывает в Asset->BoneDrawSize значение InBoneSize
```

<a id="sym-70497"></a>

## FIKRetargetEditor::HandleViewportCreated::__anon8beb15be0902

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditor.cpp, строка 419 · function

```
float FIKRetargetEditor::HandleViewportCreated::__anon8beb15be0902()
```

Лямбда AST · строки 419–426

```
418 Захват лямбды — [this]
420 Если (const UIKRetargeter* Asset = EditorController->AssetController->GetAsset())
422   Возвращает Asset->BoneDrawSize
425 Возвращает 1.0f
```

<a id="sym-70498"></a>

## FIKRetargetEditor::HandleViewportCreated::__anon8beb15be0a02

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditor.cpp, строка 430 · function

```
FIKRetargetEditor::HandleViewportCreated::__anon8beb15be0a02()
```

Лямбда AST · строки 430–445

```
429 Захват лямбды — [this]
432 Объявляет — const FIKRetargetProcessor* Processor = EditorController.Get().GetRetargetProcessor();
433 Если (!Processor || !Processor->IsInitialized() )
435   Возвращает FLinearColor::Red
438 Объявляет — const ERetargeterOutputMode OutputMode = EditorController.Get().GetRetargeterMode();
439 Если (OutputMode == ERetargeterOutputMode::RunRetarget)
441   Возвращает FLinearColor::Transparent
444 Возвращает FLinearColor::Blue
```

<a id="sym-70499"></a>

## FIKRetargetEditor::HandlePreviewSceneCreated

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditor.cpp, строка 457 · function

```
void FIKRetargetEditor::HandlePreviewSceneCreated(const TSharedRef<IPersonaPreviewScene> & InPersonaPreviewScene)
```

AST · строки 457–519

```
459 Объявляет — AAnimationEditorPreviewActor* Actor = InPersonaPreviewScene->GetWorld()->SpawnActor<AAnimationEditorPreviewActor>(AAnimationEditorPreviewActor::StaticClass(), FTransform::Identity);
460 Вызывает Actor->SetFlags(RF_Transient)
461 Вызывает InPersonaPreviewScene->SetActor(Actor)
464 Записывает в EditorController->SourceSkelMeshComponent значение NewObject<UDebugSkelMeshComponent>(Actor)
465 Записывает в EditorController->TargetSkelMeshComponent значение NewObject<UDebugSkelMeshComponent>(Actor)
468 Вызывает EditorController->SourceSkelMeshComponent->SetProcessRootMotionMode(EProcessRootMotionMode::Ignore)
469 Вызывает EditorController->TargetSkelMeshComponent->SetProcessRootMotionMode(EProcessRootMotionMode::Ignore)
472 Вызывает EditorController->TargetSkelMeshComponent->SetVisualizeRootMotionMode(EVisualizeRootMotionMode::None)
475 Записывает в EditorController->SourceSkelMeshComponent->SkeletonDrawMode значение ESkeletonDrawMode::Hidden
476 Записывает в EditorController->TargetSkelMeshComponent->SkeletonDrawMode значение ESkeletonDrawMode::Hidden
479 Записывает в EditorController->SourceSkelMeshComponent->bSelectable значение false
480 Записывает в EditorController->TargetSkelMeshComponent->bSelectable значение false
483 Записывает в EditorController->SourceAnimInstance значение NewObject<UIKRetargetAnimInstance>(EditorController->SourceSkelMeshComponent, TEXT("IKRetargetSourceAnimScriptInstance"))
484 Записывает в EditorController->TargetAnimInstance значение NewObject<UIKRetargetAnimInstance>(EditorController->TargetSkelMeshComponent, TEXT("IKRetargetTargetAnimScriptInstance"))
485 Вызывает SetupAnimInstance()
488 Вызывает EditorController->SourceSkelMeshComponent->SetAnimationMode(EAnimationMode::AnimationCustomMode)
489 Вызывает EditorController->TargetSkelMeshComponent->SetAnimationMode(EAnimationMode::AnimationCustomMode)
492 Записывает в EditorController->SourceRootComponent значение NewObject<USceneComponent>(Actor)
493 Вызывает EditorController->SourceSkelMeshComponent->AttachToComponent(EditorController->SourceRootComponent, FAttachmentTransformRules::KeepRelativeTransform)
494 Вызывает InPersonaPreviewScene->AddComponent(EditorController->SourceRootComponent, FTransform::Identity)
495 Вызывает InPersonaPreviewScene->AddComponent(EditorController->SourceSkelMeshComponent, FTransform::Identity)
496 Вызывает InPersonaPreviewScene->AddComponent(EditorController->TargetSkelMeshComponent, FTransform::Identity)
499 Вызывает InPersonaPreviewScene->SetPreviewMeshComponent(EditorController->SourceSkelMeshComponent)
500 Вызывает InPersonaPreviewScene->SetAdditionalMeshesSelectable(false)
504 Объявляет — USkeletalMesh* SourceMesh = EditorController->GetSkeletalMesh(ERetargetSourceOrTarget::Source);
505 Вызывает InPersonaPreviewScene->SetPreviewMesh(SourceMesh)
508 Объявляет — USkeletalMesh* TargetMesh = EditorController->GetSkeletalMesh(ERetargetSourceOrTarget::Target);
509 Вызывает EditorController->TargetSkelMeshComponent->SetSkeletalMesh(TargetMesh)
511 Вызывает EditorController->FixZeroHeightRetargetRoot(ERetargetSourceOrTarget::Source)
512 Вызывает EditorController->FixZeroHeightRetargetRoot(ERetargetSourceOrTarget::Target)
515 Записывает в EditorController->RetargeterInitializedDelegateHandle значение EditorController->GetRetargetProcessor()->OnRetargeterInitialized().AddLambda([this]() { EditorController->RefreshHierarchyView(); })
```

<a id="sym-70500"></a>

## FIKRetargetEditor::HandlePreviewSceneCreated::__anon8beb15be0b02

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditor.cpp, строка 516 · function

```
FIKRetargetEditor::HandlePreviewSceneCreated::__anon8beb15be0b02()
```

Лямбда AST · строки 516–518

```
515 Захват лямбды — [this]
517 Вызывает EditorController->RefreshHierarchyView()
```

<a id="sym-70501"></a>

## FIKRetargetEditor::SetupAnimInstance

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditor.cpp, строка 521 · function

```
void FIKRetargetEditor::SetupAnimInstance()
```

AST · строки 521–532

```
523 Объявляет — UIKRetargeter* Asset = EditorController->AssetController->GetAsset();
526 Вызывает EditorController->SourceAnimInstance->ConfigureAnimInstance(ERetargetSourceOrTarget::Source, Asset, nullptr)
528 Вызывает EditorController->TargetAnimInstance->ConfigureAnimInstance(ERetargetSourceOrTarget::Target, Asset, EditorController->SourceSkelMeshComponent)
530 Записывает в EditorController->SourceSkelMeshComponent->PreviewInstance значение EditorController->SourceAnimInstance.Get()
531 Записывает в EditorController->TargetSkelMeshComponent->PreviewInstance значение EditorController->TargetAnimInstance.Get()
```

<a id="sym-70502"></a>

## FIKRetargetEditor::HandleOnPreviewSceneSettingsCustomized

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditor.cpp, строка 534 · function

```
void FIKRetargetEditor::HandleOnPreviewSceneSettingsCustomized(IDetailLayoutBuilder & DetailBuilder) const
```

AST · строки 534–540

```
536 Вызывает DetailBuilder.HideCategory("Additional Meshes")
537 Вызывает DetailBuilder.HideCategory("Physics")
538 Вызывает DetailBuilder.HideCategory("Mesh")
539 Вызывает DetailBuilder.HideCategory("Animation Blueprint")
```

<a id="sym-70503"></a>

## FIKRetargetEditor::HandleDetailsCreated

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditor.cpp, строка 542 · function

```
void FIKRetargetEditor::HandleDetailsCreated(const TSharedRef<class IDetailsView> & InDetailsView)
```

AST · строки 542–547

```
544 Вызывает InDetailsView->OnFinishedChangingProperties().AddSP(this, &FIKRetargetEditor::OnFinishedChangingDetails)
545 Вызывает InDetailsView->SetObject(EditorController->AssetController->GetAsset())
546 Вызывает EditorController->SetDetailsView(InDetailsView)
```

<a id="sym-70504"></a>

## FIKRetargetEditor::OnFinishedChangingDetails

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditor.cpp, строка 549 · function

```
void FIKRetargetEditor::OnFinishedChangingDetails(const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 549–585

```
551 Объявляет — UIKRetargeterController* AssetController = EditorController->AssetController;
554 Объявляет — const bool bSourceIKRigChanged = PropertyChangedEvent.GetPropertyName() == UIKRetargeter::GetSourceIKRigPropertyName();
555 Объявляет — const bool bTargetIKRigChanged = PropertyChangedEvent.GetPropertyName() == UIKRetargeter::GetTargetIKRigPropertyName();
556 Объявляет — const bool bSourcePreviewChanged = PropertyChangedEvent.GetPropertyName() == UIKRetargeter::GetSourcePreviewMeshPropertyName();
557 Объявляет — const bool bTargetPreviewChanged = PropertyChangedEvent.GetPropertyName() == UIKRetargeter::GetTargetPreviewMeshPropertyName();
560 Если (bTargetIKRigChanged)
562   Объявляет — UIKRigDefinition* NewIKRig = AssetController->GetIKRigWriteable(ERetargetSourceOrTarget::Target);
563   Вызывает AssetController->SetIKRig(ERetargetSourceOrTarget::Target, NewIKRig)
567 Если (bSourceIKRigChanged)
569   Объявляет — UIKRigDefinition* NewIKRig = AssetController->GetIKRigWriteable(ERetargetSourceOrTarget::Source);
570   Вызывает AssetController->SetIKRig(ERetargetSourceOrTarget::Source, NewIKRig)
574 Если (bSourcePreviewChanged)
576   Объявляет — USkeletalMesh* Mesh = AssetController->GetPreviewMesh(ERetargetSourceOrTarget::Source);
577   Вызывает AssetController->SetPreviewMesh(ERetargetSourceOrTarget::Source, Mesh)
580 Если (bTargetPreviewChanged)
582   Объявляет — USkeletalMesh* Mesh = AssetController->GetPreviewMesh(ERetargetSourceOrTarget::Target);
583   Вызывает AssetController->SetPreviewMesh(ERetargetSourceOrTarget::Target, Mesh)
```

<a id="sym-70505"></a>

## FBoundIKRig::FBoundIKRig

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 45 · function

```
FBoundIKRig::FBoundIKRig(UIKRigDefinition * InIKRig,const FIKRetargetEditorController & InController)
```

AST · строки 45–54

```
47 Вызывает check(InIKRig)
48 Записывает в IKRig значение InIKRig
49 Объявляет — UIKRigController* IKRigController = UIKRigController::GetController(InIKRig);
50 Записывает в ReInitIKDelegateHandle значение IKRigController->OnIKRigNeedsInitialized().AddSP(&InController, &FIKRetargetEditorController::HandleIKRigNeedsInitialized)
51 Записывает в AddedChainDelegateHandle значение IKRigController->OnRetargetChainAdded().AddSP(&InController, &FIKRetargetEditorController::HandleRetargetChainAdded)
52 Записывает в RemoveChainDelegateHandle значение IKRigController->OnRetargetChainRemoved().AddSP(&InController, &FIKRetargetEditorController::HandleRetargetChainRemoved)
53 Записывает в RenameChainDelegateHandle значение IKRigController->OnRetargetChainRenamed().AddSP(&InController, &FIKRetargetEditorController::HandleRetargetChainRenamed)
```

<a id="sym-70506"></a>

## FBoundIKRig::UnBind

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 56 · function

```
void FBoundIKRig::UnBind() const
```

AST · строки 56–68

```
58 Если (!IKRig.IsValid())
60   Завершает вызов без значения
63 Объявляет — UIKRigController* IKRigController = UIKRigController::GetController(IKRig.Get());
64 Вызывает IKRigController->OnIKRigNeedsInitialized().Remove(ReInitIKDelegateHandle)
65 Вызывает IKRigController->OnRetargetChainAdded().Remove(AddedChainDelegateHandle)
66 Вызывает IKRigController->OnRetargetChainRemoved().Remove(RemoveChainDelegateHandle)
67 Вызывает IKRigController->OnRetargetChainRenamed().Remove(RenameChainDelegateHandle)
```

<a id="sym-70507"></a>

## FRetargetPlaybackManager::FRetargetPlaybackManager

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 70 · function

```
FRetargetPlaybackManager::FRetargetPlaybackManager(const TWeakPtr<FIKRetargetEditorController> & InEditorController)
```

AST с фрагментами · строки 70–74

```
72 Вызывает check(InEditorController.Pin())
73 Записывает в EditorController значение InEditorController
```

<a id="sym-70508"></a>

## FRetargetPlaybackManager::PlayAnimationAsset

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 76 · function

```
void FRetargetPlaybackManager::PlayAnimationAsset(UAnimationAsset * AssetToPlay)
```

AST · строки 76–112

```
78 Объявляет — UIKRetargetAnimInstance* AnimInstance = EditorController.Pin()->SourceAnimInstance.Get();
79 Если (!AnimInstance)
81   Завершает вызов без значения
84 Если (AssetToPlay)
86   Вызывает AnimInstance->SetAnimationAsset(AssetToPlay)
87   Вызывает AnimInstance->SetPlaying(true)
88   Записывает в AnimThatWasPlaying значение AssetToPlay
90   Если (FIKRetargetEditorController* Controller = EditorController.Pin().Get())
92     Если (UDebugSkelMeshComponent* SourceMesh = Controller->SourceSkelMeshComponent)
95       Записывает в SourceMesh->ConsumeRootMotionPreviousPlaybackTime значение 0.0f
96       Вызывает SourceMesh->SetProcessRootMotionMode(EProcessRootMotionMode::Ignore)
99       Если (!SourceMesh->DoesCurrentAssetHaveRootMotion())
101         Вызывает SourceMesh->SetVisualizeRootMotionMode(EVisualizeRootMotionMode::None)
107   Если (FIKRetargetEditorController* Controller = EditorController.Pin().Get())
109     Вызывает Controller->SetRetargeterMode(ERetargeterOutputMode::RunRetarget)
```

<a id="sym-70509"></a>

## FRetargetPlaybackManager::StopPlayback

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 114 · function

```
void FRetargetPlaybackManager::StopPlayback()
```

AST · строки 114–125

```
116 Объявляет — UIKRetargetAnimInstance* AnimInstance = EditorController.Pin()->SourceAnimInstance.Get();
117 Если (!AnimInstance)
119   Завершает вызов без значения
122 Записывает в AnimThatWasPlaying значение AnimInstance->GetAnimationAsset()
123 Вызывает AnimInstance->SetPlaying(false)
124 Вызывает AnimInstance->SetAnimationAsset(nullptr)
```

<a id="sym-70510"></a>

## FRetargetPlaybackManager::PausePlayback

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 127 · function

```
void FRetargetPlaybackManager::PausePlayback()
```

AST · строки 127–142

```
129 Объявляет — UIKRetargetAnimInstance* AnimInstance = EditorController.Pin()->SourceAnimInstance.Get();
130 Если (!AnimInstance)
132   Завершает вызов без значения
135 Если (AnimThatWasPlaying)
137   Записывает в TimeWhenPaused значение AnimInstance->GetCurrentTime()
140 Записывает в AnimThatWasPlaying значение AnimInstance->GetAnimationAsset()
141 Вызывает AnimInstance->SetPlaying(false)
```

<a id="sym-70511"></a>

## FRetargetPlaybackManager::ResumePlayback

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 144 · function

```
void FRetargetPlaybackManager::ResumePlayback() const
```

AST · строки 144–158

```
146 Объявляет — UIKRetargetAnimInstance* AnimInstance = EditorController.Pin()->SourceAnimInstance.Get();
147 Если (!AnimInstance)
149   Завершает вызов без значения
152 Если (AnimThatWasPlaying)
154   Вызывает AnimInstance->SetAnimationAsset(AnimThatWasPlaying)
155   Вызывает AnimInstance->SetPosition(TimeWhenPaused)
156   Вызывает AnimInstance->SetPlaying(true)
```

<a id="sym-70512"></a>

## FRetargetPlaybackManager::IsStopped

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 160 · function

```
bool FRetargetPlaybackManager::IsStopped() const
```

AST · строки 160–169

```
162 Объявляет — const UIKRetargetAnimInstance* AnimInstance = EditorController.Pin()->SourceAnimInstance.Get();
163 Если (!AnimInstance)
165   Возвращает true
168 Возвращает !AnimInstance->GetAnimationAsset()
```

<a id="sym-70513"></a>

## FIKRetargetEditorController::Initialize

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 171 · function

```
void FIKRetargetEditorController::Initialize(TSharedPtr<FIKRetargetEditor> InEditor,UIKRetargeter * InAsset)
```

AST · строки 171–216

```
173 Записывает в Editor значение InEditor
174 Записывает в AssetController значение UIKRetargeterController::GetController(InAsset)
175 Записывает в CurrentlyEditingSourceOrTarget значение ERetargetSourceOrTarget::Target
176 Записывает в OutputMode значение ERetargeterOutputMode::EditRetargetPose
177 Записывает в PreviousMode значение ERetargeterOutputMode::EditRetargetPose
178 Записывает в PoseExporter значение MakeShared<FIKRetargetPoseExporter>()
179 Вызывает PoseExporter->Initialize(SharedThis(this))
180 Вызывает RefreshPoseList()
182 Записывает в PlaybackManager значение MakeUnique<FRetargetPlaybackManager>(SharedThis(this))
184 Вызывает Selection.SelectedBoneNames.Add(ERetargetSourceOrTarget::Source)
185 Вызывает Selection.SelectedBoneNames.Add(ERetargetSourceOrTarget::Target)
186 Записывает в Selection.LastSelectedType значение ERetargetSelectionType::NONE
189 Вызывает AssetController->CleanAsset()
192 Вызывает BindToIKRigAssets()
195 Записывает в RetargeterReInitDelegateHandle значение AssetController->OnRetargeterNeedsInitialized().AddSP(this, &FIKRetargetEditorController::HandleRetargeterNeedsInitialized)
197 Записывает в OpStackModifiedDelegateHandle значение AssetController->OnOpStackModified().AddLambda([this]() { RefreshOpStackView(); })
202 Записывает в OverrideSetsModifiedDelegateHandle значение AssetController->OnOverrideSetsModified().AddLambda([this]() { RefreshOverrideSetView(); })
207 Записывает в VariablesModifiedDelegateHandle значение AssetController->OnVariablesModified().AddLambda([this]() { RefreshVariablesView(); })
213 Записывает в IKRigReplacedDelegateHandle значение AssetController->OnIKRigReplaced().AddSP(this, &FIKRetargetEditorController::HandleIKRigReplaced)
215 Записывает в PreviewMeshReplacedDelegateHandle значение AssetController->OnPreviewMeshReplaced().AddSP(this, &FIKRetargetEditorController::HandlePreviewMeshReplaced)
```

<a id="sym-70514"></a>

## FIKRetargetEditorController::Initialize::__anonf36110a20102

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 198 · function

```
FIKRetargetEditorController::Initialize::__anonf36110a20102()
```

Лямбда AST · строки 198–200

```
197 Захват лямбды — [this]
199 Вызывает RefreshOpStackView()
```

<a id="sym-70515"></a>

## FIKRetargetEditorController::Initialize::__anonf36110a20202

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 203 · function

```
FIKRetargetEditorController::Initialize::__anonf36110a20202()
```

Лямбда AST · строки 203–205

```
202 Захват лямбды — [this]
204 Вызывает RefreshOverrideSetView()
```

<a id="sym-70516"></a>

## FIKRetargetEditorController::Initialize::__anonf36110a20302

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 208 · function

```
FIKRetargetEditorController::Initialize::__anonf36110a20302()
```

Лямбда AST · строки 208–210

```
207 Захват лямбды — [this]
209 Вызывает RefreshVariablesView()
```

<a id="sym-70517"></a>

## FIKRetargetEditorController::Close

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 218 · function

```
void FIKRetargetEditorController::Close()
```

AST · строки 218–232

```
220 Вызывает AssetController->OnRetargeterNeedsInitialized().Remove(RetargeterReInitDelegateHandle)
221 Вызывает AssetController->OnOverrideSetsModified().Remove(OverrideSetsModifiedDelegateHandle)
222 Вызывает AssetController->OnVariablesModified().Remove(VariablesModifiedDelegateHandle)
223 Вызывает AssetController->OnOpStackModified().Remove(OpStackModifiedDelegateHandle)
224 Вызывает AssetController->OnIKRigReplaced().Remove(IKRigReplacedDelegateHandle)
225 Вызывает AssetController->OnPreviewMeshReplaced().Remove(PreviewMeshReplacedDelegateHandle)
226 Вызывает GetRetargetProcessor()->OnRetargeterInitialized().Remove(RetargeterInitializedDelegateHandle)
228 Перебор — for (const FBoundIKRig& BoundIKRig : BoundIKRigs)
230   Вызывает BoundIKRig.UnBind()
```

<a id="sym-70518"></a>

## FIKRetargetEditorController::MatchesContext

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 234 · function

```
bool FIKRetargetEditorController::MatchesContext(const FTransactionContext & InContext,const TArray<TPair<UObject *,FTransactionObjectEvent>> & TransactionObjectContexts) const
```

AST · строки 234–263

```
236 Объявляет — auto TransactionIncludesObject = [&InContext, &TransactionObjectContexts](UObject * Object) { if (InContext.PrimaryObject == Object) { return true; } for (const TPair<UObject*, FTransactionObjectEvent>& ObjectTransactionPair : TransactionObjectContexts) { if (ObjectTransactionPair.Get<0>() == Object) { return true; } } return false; };
252 Объявляет — const UIKRetargeter* Asset = AssetController->GetAsset();
253 Если (Asset)
255   Объявляет — const bool bIncludesAssetControllerObject = TransactionIncludesObject(AssetController) || TransactionIncludesObject(AssetController->GetAsset());
256   Объявляет — const bool bIncludesSourceRig = TransactionIncludesObject(Asset->GetIKRigWriteable(ERetargetSourceOrTarget::Source));
257   Объявляет — const bool bIncludesTargetRig = TransactionIncludesObject(Asset->GetIKRigWriteable(ERetargetSourceOrTarget::Target));
259   Возвращает bIncludesAssetControllerObject || bIncludesSourceRig || bIncludesTargetRig
262 Возвращает false
```

<a id="sym-70519"></a>

## FIKRetargetEditorController::MatchesContext::__anonf36110a20402

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 237 · function

```
FIKRetargetEditorController::MatchesContext::__anonf36110a20402(UObject * Object)
```

Лямбда AST · строки 237–250

```
236 Захват лямбды — [&InContext, &TransactionObjectContexts]
238 Если (InContext.PrimaryObject == Object)
240   Возвращает true
242 Перебор — for (const TPair<UObject*, FTransactionObjectEvent>& ObjectTransactionPair : TransactionObjectContexts)
244   Если (ObjectTransactionPair.Get<0>() == Object)
246     Возвращает true
249 Возвращает false
```

<a id="sym-70520"></a>

## FIKRetargetEditorController::PostUndo

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 265 · function

```
void FIKRetargetEditorController::PostUndo(bool bSuccess)
```

AST · строки 265–271

```
267 Вызывает AssetController->CleanAsset()
268 Вызывает HandlePreviewMeshReplaced(ERetargetSourceOrTarget::Source)
269 Вызывает HandleRetargeterNeedsInitialized()
270 Вызывает RefreshAllViews()
```

<a id="sym-70521"></a>

## FIKRetargetEditorController::PostRedo

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 273 · function

```
void FIKRetargetEditorController::PostRedo(bool bSuccess)
```

AST · строки 273–279

```
275 Вызывает AssetController->CleanAsset()
276 Вызывает HandlePreviewMeshReplaced(ERetargetSourceOrTarget::Source)
277 Вызывает HandleRetargeterNeedsInitialized()
278 Вызывает RefreshAllViews()
```

<a id="sym-70522"></a>

## FIKRetargetEditorController::BindToIKRigAssets

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 281 · function

```
void FIKRetargetEditorController::BindToIKRigAssets()
```

AST · строки 281–306

```
283 Объявляет — const UIKRetargeter* Asset = AssetController->GetAsset();
284 Если (!Asset)
286   Завершает вызов без значения
290 Перебор — for (const FBoundIKRig& BoundIKRig : BoundIKRigs)
292   Вызывает BoundIKRig.UnBind()
295 Вызывает BoundIKRigs.Empty()
297 Если (UIKRigDefinition* SourceIKRig = Asset->GetIKRigWriteable(ERetargetSourceOrTarget::Source))
299   Вызывает BoundIKRigs.Emplace(FBoundIKRig(SourceIKRig, *this))
302 Если (UIKRigDefinition* TargetIKRig = Asset->GetIKRigWriteable(ERetargetSourceOrTarget::Target))
304   Вызывает BoundIKRigs.Emplace(FBoundIKRig(TargetIKRig, *this))
```

<a id="sym-70523"></a>

## FIKRetargetEditorController::HandleIKRigNeedsInitialized

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 308 · function

```
void FIKRetargetEditorController::HandleIKRigNeedsInitialized(UIKRigDefinition * ModifiedIKRig) const
```

AST с фрагментами · строки 308–313

```
310 Объявляет — const UIKRetargeter* Retargeter = AssetController->GetAsset();
311 Вызывает check(Retargeter)
312 Вызывает HandleRetargeterNeedsInitialized()
```

<a id="sym-70524"></a>

## FIKRetargetEditorController::HandleRetargetChainAdded

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 315 · function

```
void FIKRetargetEditorController::HandleRetargetChainAdded(UIKRigDefinition * ModifiedIKRig) const
```

AST с фрагментами · строки 315–320

```
317 Вызывает check(ModifiedIKRig)
318 Вызывает AssetController->HandleRetargetChainAdded(ModifiedIKRig)
319 Вызывает RefreshAllViews()
```

<a id="sym-70525"></a>

## FIKRetargetEditorController::HandleRetargetChainRenamed

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 322 · function

```
void FIKRetargetEditorController::HandleRetargetChainRenamed(UIKRigDefinition * ModifiedIKRig,FName OldName,FName NewName) const
```

AST с фрагментами · строки 322–326

```
324 Вызывает check(ModifiedIKRig)
325 Вызывает AssetController->HandleRetargetChainRenamed(ModifiedIKRig, OldName, NewName)
```

<a id="sym-70526"></a>

## FIKRetargetEditorController::HandleRetargetChainRemoved

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 328 · function

```
void FIKRetargetEditorController::HandleRetargetChainRemoved(UIKRigDefinition * ModifiedIKRig,const FName InChainRemoved) const
```

AST с фрагментами · строки 328–333

```
330 Вызывает check(ModifiedIKRig)
331 Вызывает AssetController->HandleRetargetChainRemoved(ModifiedIKRig, InChainRemoved)
332 Вызывает RefreshAllViews()
```

<a id="sym-70527"></a>

## FIKRetargetEditorController::HandleRetargeterNeedsInitialized

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 335 · function

```
void FIKRetargetEditorController::HandleRetargeterNeedsInitialized() const
```

AST · строки 335–342

```
338 Вызывает FixZeroHeightRetargetRoot(ERetargetSourceOrTarget::Source)
339 Вызывает FixZeroHeightRetargetRoot(ERetargetSourceOrTarget::Target)
341 Вызывает ReinitializeRetargeterNoUIRefresh()
```

<a id="sym-70528"></a>

## FIKRetargetEditorController::ReinitializeRetargeterNoUIRefresh

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 344 · function

```
void FIKRetargetEditorController::ReinitializeRetargeterNoUIRefresh() const
```

AST · строки 344–353

```
347 Вызывает ClearOutputLog()
349 Если (UIKRetargetAnimInstance* AnimInstance = TargetAnimInstance.Get())
351   Возвращает AnimInstance->ForceInitializeProcessor(GetSkeletalMeshComponent(ERetargetSourceOrTarget::Target))
```

<a id="sym-70529"></a>

## FIKRetargetEditorController::HandleIKRigReplaced

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 355 · function

```
void FIKRetargetEditorController::HandleIKRigReplaced(ERetargetSourceOrTarget SourceOrTarget)
```

AST · строки 355–379

```
357 Объявляет — const FText SourceOrTargetText = SourceOrTarget == ERetargetSourceOrTarget::Source ? FText::FromString("Source") : FText::FromString("Target");
359 Объявляет — TSharedRef<SCustomDialog> Dialog = SNew(SCustomDialog) .Title(FText(LOCTEXT("AssignIKRigTitle", "Assign IK Rig to All Ops?"))) .Content() [ SNew(STextBlock) .Text(FText::Format(LOCTEXT("AssignToAllOpsLabel", "Assign new {0} IK Rig to all Ops?"), SourceOrTargetText)) ] .Buttons({ SCustomDialog::FButton(LOCTEXT("AssignLabel", "Assign")), SCustomDialog::FButton(LOCTEXT("NoLabel", "No")) });
371 Если (Dialog->ShowModal() == 0)
373   Объявляет — const UIKRigDefinition* IKRig = AssetController->GetIKRig(SourceOrTarget);
374   Вызывает AssetController->AssignIKRigToAllOps(SourceOrTarget, IKRig)
377 Вызывает BindToIKRigAssets()
378 Вызывает RefreshAllViews()
```

<a id="sym-70530"></a>

## FIKRetargetEditorController::HandlePreviewMeshReplaced

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 381 · function

```
void FIKRetargetEditorController::HandlePreviewMeshReplaced(ERetargetSourceOrTarget SourceOrTarget)
```

AST · строки 381–414

```
384 Вызывает PlaybackManager->PausePlayback()
388 Объявляет — USkeletalMesh* SourceMesh = GetSkeletalMesh(ERetargetSourceOrTarget::Source);
389 Объявляет — USkeletalMesh* TargetMesh = GetSkeletalMesh(ERetargetSourceOrTarget::Target);
390 Вызывает SourceSkelMeshComponent->SetSkeletalMesh(SourceMesh)
391 Вызывает TargetSkelMeshComponent->SetSkeletalMesh(TargetMesh)
394 Вызывает CleanSelection(ERetargetSourceOrTarget::Source)
395 Вызывает CleanSelection(ERetargetSourceOrTarget::Target)
398 Объявляет — TSharedRef<IPersonaPreviewScene> PreviewScene = Editor.Pin()->GetPersonaToolkit()->GetPreviewScene();
399 Если (PreviewScene->GetPreviewMesh() != SourceMesh)
401   Вызывает PreviewScene->SetPreviewMeshComponent(SourceSkelMeshComponent)
402   Вызывает PreviewScene->SetPreviewMesh(SourceMesh)
403   Записывает в SourceSkelMeshComponent->bCanHighlightSelectedSections значение false
407 Если (SourceAnimInstance)
409   Вызывает Editor.Pin()->SetupAnimInstance()
413 Вызывает PlaybackManager->ResumePlayback()
```

<a id="sym-70531"></a>

## FIKRetargetEditorController::GetSkeletalMeshComponent

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 416 · function

```
UDebugSkelMeshComponent * FIKRetargetEditorController::GetSkeletalMeshComponent(const ERetargetSourceOrTarget SourceOrTarget) const
```

AST · строки 416–420

```
419 Возвращает SourceOrTarget == ERetargetSourceOrTarget::Source ? SourceSkelMeshComponent : TargetSkelMeshComponent
```

<a id="sym-70532"></a>

## FIKRetargetEditorController::GetAnimInstance

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 422 · function

```
UIKRetargetAnimInstance * FIKRetargetEditorController::GetAnimInstance(const ERetargetSourceOrTarget SourceOrTarget) const
```

AST · строки 422–426

```
425 Возвращает SourceOrTarget == ERetargetSourceOrTarget::Source ? SourceAnimInstance.Get() : TargetAnimInstance.Get()
```

<a id="sym-70533"></a>

## FIKRetargetEditorController::UpdateSkeletalMeshComponents

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 428 · function

```
void FIKRetargetEditorController::UpdateSkeletalMeshComponents() const
```

AST · строки 428–479

```
430 Объявляет — auto UpdateMeshComponent = [this](ERetargetSourceOrTarget SourceOrTarget) { const UIKRetargeter* Asset = AssetController->GetAsset(); if (!Asset) { return; } UDebugSkelMeshComponent* SkelMeshComponent = GetSkeletalMeshComponent(SourceOrTarget); if (!SkelMeshComponent) { return; } // generate component transform FTransform ComponentTransform = FTransform::Identity; if (SourceOrTarget == ERetargetSourceOrTarget::Source) { // compose a delta FTransform that scales the source component about the scale pivot FIKRetargetProcessor* Processor = GetRetargetProcessor(); const FRetargetPoseScaleWithPivot& PoseScale = Processor->GetPoseScale(ERetargetSourceOrTarget::Source); const FVector TranslationDelta = (1.0 - PoseScale.Factor) * PoseScale.Pivot; const FVector Scale(PoseScale.Factor,PoseScale.Factor,PoseScale.Factor); FTransform Delta(FQuat::Identity, TranslationDelta, Scale); // apply delta to the source component ComponentTransform = FTransform(FQuat::Identity, Asset->SourceMeshOffset, FVector::OneVector); ComponentTransform = Delta * ComponentTransform; } else { const double Scale = Asset->TargetMeshScale; ComponentTransform.SetTranslation(Asset->TargetMeshOffset); ComponentTransform.SetScale3D(FVector(Scale,Scale,Scale)); } // apply component transform constexpr bool bSweep = false; constexpr FHitResult* OutSweepHitResult = nullptr; constexpr ETeleportType Teleport = ETeleportType::TeleportPhysics; SkelMeshComponent->SetWorldTransform(ComponentTransform, bSweep, OutSweepHitResult, Teleport); // toggle mesh visibility const bool bIsVisible = SourceOrTarget == ERetargetSourceOrTarget::Source ? Asset->bShowSourceMesh : Asset->bShowTargetMesh; SkelMeshComponent->SetVisibility(bIsVisible); };
477 Вызывает UpdateMeshComponent(ERetargetSourceOrTarget::Source)
478 Вызывает UpdateMeshComponent(ERetargetSourceOrTarget::Target)
```

<a id="sym-70534"></a>

## FIKRetargetEditorController::UpdateSkeletalMeshComponents::__anonf36110a20502

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 431 · function

```
FIKRetargetEditorController::UpdateSkeletalMeshComponents::__anonf36110a20502(ERetargetSourceOrTarget SourceOrTarget)
```

Лямбда AST · строки 431–475

```
430 Захват лямбды — [this]
432 Объявляет — const UIKRetargeter* Asset = AssetController->GetAsset();
433 Если (!Asset)
435   Завершает вызов без значения
438 Объявляет — UDebugSkelMeshComponent* SkelMeshComponent = GetSkeletalMeshComponent(SourceOrTarget);
439 Если (!SkelMeshComponent)
441   Завершает вызов без значения
445 Объявляет — FTransform ComponentTransform = FTransform::Identity;
446 Если (SourceOrTarget == ERetargetSourceOrTarget::Source)
449   Объявляет — FIKRetargetProcessor* Processor = GetRetargetProcessor();
450   Объявляет — const FRetargetPoseScaleWithPivot& PoseScale = Processor->GetPoseScale(ERetargetSourceOrTarget::Source);
451   Объявляет — const FVector TranslationDelta = (1.0 - PoseScale.Factor) * PoseScale.Pivot;
452   Объявляет — const FVector Scale(PoseScale.Factor,PoseScale.Factor,PoseScale.Factor);
453   Объявляет — FTransform Delta(FQuat::Identity, TranslationDelta, Scale);
456   Записывает в ComponentTransform значение FTransform(FQuat::Identity, Asset->SourceMeshOffset, FVector::OneVector)
457   Записывает в ComponentTransform значение Delta * ComponentTransform
459 Иначе
461   Объявляет — const double Scale = Asset->TargetMeshScale;
462   Вызывает ComponentTransform.SetTranslation(Asset->TargetMeshOffset)
463   Вызывает ComponentTransform.SetScale3D(FVector(Scale,Scale,Scale))
467 Объявляет — constexpr bool bSweep = false;
468 Объявляет — constexpr FHitResult* OutSweepHitResult = nullptr;
469 Объявляет — constexpr ETeleportType Teleport = ETeleportType::TeleportPhysics;
470 Вызывает SkelMeshComponent->SetWorldTransform(ComponentTransform, bSweep, OutSweepHitResult, Teleport)
473 Объявляет — const bool bIsVisible = SourceOrTarget == ERetargetSourceOrTarget::Source ? Asset->bShowSourceMesh : Asset->bShowTargetMesh;
474 Вызывает SkelMeshComponent->SetVisibility(bIsVisible)
```

<a id="sym-70535"></a>

## FIKRetargetEditorController::GetCameraTargetForSelection

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 481 · function

```
bool FIKRetargetEditorController::GetCameraTargetForSelection(FSphere & OutTarget) const
```

AST · строки 481–599

```
484 Выбор ветви — switch (Selection.LastSelectedType)
486   Ветка ERetargetSelectionType::BONE
489     Объявляет — const TArray<FName>& SelectedBones = GetSelectedBones();
490     Если (SelectedBones.IsEmpty())
492       Возвращает false
495     Объявляет — TArray<FVector> TargetPoints;
496     Объявляет — const UDebugSkelMeshComponent* SkeletalMeshComponent = GetSkeletalMeshComponent(GetSourceOrTarget());
497     Объявляет — const FReferenceSkeleton& RefSkeleton = SkeletalMeshComponent->GetReferenceSkeleton();
498     Объявляет — TArray<int32> ChildrenIndices;
499     Перебор — for (const FName& SelectedBoneName : SelectedBones)
501       Объявляет — const int32 BoneIndex = RefSkeleton.FindBoneIndex(SelectedBoneName);
502       Если (BoneIndex == INDEX_NONE)
504         Переходит к следующей итерации — continue;
507       Вызывает TargetPoints.Add(SkeletalMeshComponent->GetBoneTransform(BoneIndex).GetLocation())
508       Вызывает ChildrenIndices.Reset()
509       Вызывает RefSkeleton.GetDirectChildBones(BoneIndex, ChildrenIndices)
510       Перебор — for (const int32 ChildIndex : ChildrenIndices)
512         Вызывает TargetPoints.Add(SkeletalMeshComponent->GetBoneTransform(ChildIndex).GetLocation())
517     Если (TargetPoints.Num() == 0)
519       Вызывает TargetPoints.Add(FVector::ZeroVector)
521     Записывает в OutTarget значение FSphere(&TargetPoints[0], TargetPoints.Num())
522     Возвращает true
525   Ветка ERetargetSelectionType::CHAIN
527     Объявляет — const ERetargetSourceOrTarget SourceOrTarget = GetSourceOrTarget();
528     Объявляет — const UIKRigDefinition* IKRig = AssetController->GetIKRig(SourceOrTarget);
529     Если (!IKRig)
531       Возвращает false
534     Объявляет — const UDebugSkelMeshComponent* SkeletalMeshComponent = GetSkeletalMeshComponent(GetSourceOrTarget());
535     Объявляет — const FReferenceSkeleton& RefSkeleton = SkeletalMeshComponent->GetReferenceSkeleton();
538     Объявляет — TArray<FVector> TargetPoints;
539     Объявляет — const TArray<FName>& SelectedChainNames = GetSelectedChains();
540     Перебор — for (const FName SelectedChainName : SelectedChainNames)
542       Объявляет — const FName SourceChain = AssetController->GetSourceChain(SelectedChainName);
543       Если (SourceChain == NAME_None)
545         Переходит к следующей итерации — continue;
548       Объявляет — const FName& ChainName = SourceOrTarget == ERetargetSourceOrTarget::Target ? SelectedChainName : SourceChain;
549       Если (ChainName == NAME_None)
551         Переходит к следующей итерации — continue;
554       Объявляет — const UIKRigController* RigController = UIKRigController::GetController(IKRig);
555       Объявляет — const FBoneChain* BoneChain = RigController->GetRetargetChainByName(ChainName);
556       Если (!BoneChain)
558         Переходит к следующей итерации — continue;
561       Объявляет — const int32 StartBoneIndex = RefSkeleton.FindBoneIndex(BoneChain->StartBone.BoneName);
562       Если (StartBoneIndex != INDEX_NONE)
564         Вызывает TargetPoints.Add(SkeletalMeshComponent->GetBoneTransform(StartBoneIndex).GetLocation())
567       Объявляет — const int32 EndBoneIndex = RefSkeleton.FindBoneIndex(BoneChain->EndBone.BoneName);
568       Если (EndBoneIndex != INDEX_NONE)
570         Вызывает TargetPoints.Add(SkeletalMeshComponent->GetBoneTransform(EndBoneIndex).GetLocation())
575     Если (TargetPoints.Num() == 0)
577       Вызывает TargetPoints.Add(FVector::ZeroVector)
579     Записывает в OutTarget значение FSphere(&TargetPoints[0], TargetPoints.Num())
580     Возвращает true
582   Ветка ERetargetSelectionType::ROOT
583   Ветка ERetargetSelectionType::MESH
584   Ветка ERetargetSelectionType::OP
585   Ветка ERetargetSelectionType::NONE
586   Ветка default
588     Записывает в OutTarget значение FSphere(0)
589     Если (const UPrimitiveComponent* SourceComponent = GetSkeletalMeshComponent(ERetargetSourceOrTarget::Source))
591       Обновляет OutTarget операцией += с SourceComponent->Bounds.GetSphere()
593     Если (const UPrimitiveComponent* TargetComponent = GetSkeletalMeshComponent(ERetargetSourceOrTarget::Target))
595       Обновляет OutTarget операцией += с TargetComponent->Bounds.GetSphere()
597     Возвращает true
```

<a id="sym-70536"></a>

## FIKRetargetEditorController::IsEditingPoseWithAnyBoneSelected

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 601 · function

```
bool FIKRetargetEditorController::IsEditingPoseWithAnyBoneSelected() const
```

AST · строки 601–604

```
603 Возвращает IsEditingPose() && !GetSelectedBones().IsEmpty()
```

<a id="sym-70537"></a>

## FIKRetargetEditorController::IsBoneRetargeted

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 606 · function

```
bool FIKRetargetEditorController::IsBoneRetargeted(const FName & BoneName,ERetargetSourceOrTarget SourceOrTarget) const
```

AST · строки 606–617

```
609 Объявляет — const FIKRetargetProcessor* Processor = GetRetargetProcessor();
610 Если (!(Processor && Processor->IsInitialized()))
612   Возвращает false
616 Возвращает Processor->IsBoneMapped(BoneName, SourceOrTarget)
```

<a id="sym-70538"></a>

## FIKRetargetEditorController::GetChainDisplayNameForBone

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 619 · function

```
FName FIKRetargetEditorController::GetChainDisplayNameForBone(const FName & BoneName,ERetargetSourceOrTarget SourceOrTarget) const
```

AST · строки 619–665

```
622 Объявляет — const FIKRetargetProcessor* Processor = GetRetargetProcessor();
623 Если (!Processor)
625   Возвращает NAME_None
629 Объявляет — const FName RootBoneName = Processor->GetPelvisBone(SourceOrTarget, ERetargetOpsToSearch::AssetOps);
630 Если (BoneName == RootBoneName)
632   Возвращает FName("Retarget Pelvis")
635 Объявляет — auto GetCombinedName = [](const TSet<FName>& Names) -> FName { if (Names.IsEmpty()) { return NAME_None; } if (Names.Num() == 1) { return *Names.begin(); } FString Result; bool bFirst = true; for (const FName& Name : Names) { if (!bFirst) { Result += TEXT(", "); } Result += Name.ToString(); bFirst = false; } return FName(Result); };
663 Объявляет — const TSet<FName> ChainsThatContainBone = Processor->GetAllChainNamesForBone(BoneName, SourceOrTarget);
664 Возвращает GetCombinedName(ChainsThatContainBone)
```

<a id="sym-70539"></a>

## FIKRetargetEditorController::GetChainDisplayNameForBone::__anonf36110a20602

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 636 · function

```
FName FIKRetargetEditorController::GetChainDisplayNameForBone::__anonf36110a20602(const TSet<FName>& Names)
```

Лямбда AST · строки 636–661

```
635 Захват лямбды — []
637 Если (Names.IsEmpty())
639   Возвращает NAME_None
642 Если (Names.Num() == 1)
644   Возвращает *Names.begin()
647 Объявляет — FString Result;
648 Объявляет — bool bFirst = true;
650 Перебор — for (const FName& Name : Names)
652   Если (!bFirst)
654     Обновляет Result операцией += с TEXT(", ")
656   Обновляет Result операцией += с Name.ToString()
657   Записывает в bFirst значение false
660 Возвращает FName(Result)
```

<a id="sym-70540"></a>

## FIKRetargetEditorController::GetOrCreateBoneDetailsObject

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 667 · function

```
TObjectPtr<UIKRetargetBoneDetails> FIKRetargetEditorController::GetOrCreateBoneDetailsObject(const FName & BoneName)
```

AST · строки 667–683

```
669 Если (AllBoneDetails.Contains(BoneName))
671   Возвращает AllBoneDetails[BoneName]
675 Объявляет — UIKRetargetBoneDetails* NewBoneDetails = NewObject<UIKRetargetBoneDetails>(AssetController->GetAsset(), FName(BoneName), RF_Transient );
676 Записывает в NewBoneDetails->SelectedBone значение BoneName
677 Записывает в NewBoneDetails->EditorController значение SharedThis(this)
680 Вызывает AllBoneDetails.Add(BoneName, NewBoneDetails)
682 Возвращает NewBoneDetails
```

<a id="sym-70541"></a>

## FIKRetargetEditorController::GetSkeletalMesh

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 685 · function

```
USkeletalMesh * FIKRetargetEditorController::GetSkeletalMesh(const ERetargetSourceOrTarget SourceOrTarget) const
```

AST · строки 685–688

```
687 Возвращает AssetController ? AssetController->GetPreviewMesh(SourceOrTarget) : nullptr
```

<a id="sym-70542"></a>

## FIKRetargetEditorController::GetSkeleton

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 690 · function

```
const USkeleton * FIKRetargetEditorController::GetSkeleton(const ERetargetSourceOrTarget SourceOrTarget) const
```

AST · строки 690–698

```
692 Если (const USkeletalMesh* Mesh = GetSkeletalMesh(SourceOrTarget))
694   Возвращает Mesh->GetSkeleton()
697 Возвращает nullptr
```

<a id="sym-70543"></a>

## FIKRetargetEditorController::GetEditedSkeletalMesh

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 700 · function

```
UDebugSkelMeshComponent * FIKRetargetEditorController::GetEditedSkeletalMesh() const
```

AST · строки 700–703

```
702 Возвращает CurrentlyEditingSourceOrTarget == ERetargetSourceOrTarget::Source ? SourceSkelMeshComponent : TargetSkelMeshComponent
```

<a id="sym-70544"></a>

## FIKRetargetEditorController::GetCurrentlyEditedSkeleton

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 705 · function

```
const FRetargetSkeleton & FIKRetargetEditorController::GetCurrentlyEditedSkeleton(const FIKRetargetProcessor & Processor) const
```

Возвращает результат Processor.GetSkeleton с аргументами CurrentlyEditingSourceOrTarget. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 705–708

```
707 Возвращает Processor.GetSkeleton(CurrentlyEditingSourceOrTarget)
```

<a id="sym-70545"></a>

## FIKRetargetEditorController::GetGlobalRetargetPoseOfBone

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 710 · function

```
FTransform FIKRetargetEditorController::GetGlobalRetargetPoseOfBone(const ERetargetSourceOrTarget SourceOrTarget,const int32 & BoneIndex,const float & Scale,const FVector & Offset) const
```

AST · строки 710–737

```
716 Объявляет — const UIKRetargetAnimInstance* AnimInstance = GetAnimInstance(SourceOrTarget);
717 Если (!AnimInstance)
719   Возвращает FTransform::Identity
722 Объявляет — const TArray<FTransform>& GlobalRetargetPose = AnimInstance->GetGlobalRetargetPose();
723 Если (!GlobalRetargetPose.IsValidIndex(BoneIndex))
725   Возвращает FTransform::Identity
729 Объявляет — FTransform BoneTransform = GlobalRetargetPose[BoneIndex];
732 Вызывает BoneTransform.ScaleTranslation(Scale)
733 Вызывает BoneTransform.AddToTranslation(Offset)
734 Вызывает BoneTransform.NormalizeRotation()
736 Возвращает BoneTransform
```

<a id="sym-70546"></a>

## FIKRetargetEditorController::GetGlobalRetargetPoseOfImmediateChildren

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 739 · function

```
void FIKRetargetEditorController::GetGlobalRetargetPoseOfImmediateChildren(const FRetargetSkeleton & RetargetSkeleton,const int32 & BoneIndex,const float & Scale,const FVector & Offset,TArray<int32> & OutChildrenIndices,TArray<FVector> & OutChildrenPositions)
```

AST с фрагментами · строки 739–768

```
747 Вызывает OutChildrenIndices.Reset()
748 Вызывает OutChildrenPositions.Reset()
750 Вызывает check(RetargetSkeleton.BoneNames.IsValidIndex(BoneIndex))
753 Вызывает RetargetSkeleton.GetChildrenIndices(BoneIndex, OutChildrenIndices)
756 Объявляет — const TArray<FTransform>& RetargetPose = RetargetSkeleton.RetargetPoses.GetGlobalRetargetPose();
757 Перебор — for (const int32& ChildIndex : OutChildrenIndices)
759   Вызывает OutChildrenPositions.Emplace(RetargetPose[ChildIndex].GetTranslation())
763 Перебор — for (FVector& ChildPosition : OutChildrenPositions)
765   Обновляет ChildPosition операцией *= с Scale
766   Обновляет ChildPosition операцией += с Offset
```

<a id="sym-70547"></a>

## FIKRetargetEditorController::GetRetargetProcessor

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 770 · function

```
FIKRetargetProcessor * FIKRetargetEditorController::GetRetargetProcessor() const
```

AST · строки 770–778

```
772 Если (UIKRetargetAnimInstance* AnimInstance = TargetAnimInstance.Get())
774   Возвращает AnimInstance->GetRetargetProcessor()
777 Возвращает nullptr
```

<a id="sym-70548"></a>

## FIKRetargetEditorController::OnPlaybackReset

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 780 · function

```
void FIKRetargetEditorController::OnPlaybackReset() const
```

AST · строки 780–786

```
782 Если (FIKRetargetProcessor* Processor = GetRetargetProcessor())
784   Вызывает Processor->OnPlaybackReset()
```

<a id="sym-70549"></a>

## FIKRetargetEditorController::ClearOutputLog

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 788 · function

```
void FIKRetargetEditorController::ClearOutputLog() const
```

AST · строки 788–798

```
790 Если (OutputLogView.IsValid())
792   Вызывает OutputLogView.Get()->ClearLog()
793   Если (const FIKRetargetProcessor* Processor = GetRetargetProcessor())
795     Вызывает Processor->Log.Clear()
```

<a id="sym-70550"></a>

## FIKRetargetEditorController::IsObjectInDetailsView

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 800 · function

```
bool FIKRetargetEditorController::IsObjectInDetailsView(const UObject * Object)
```

AST · строки 800–822

```
802 Если (!DetailsView.IsValid())
804   Возвращает false
807 Если (!Object)
809   Возвращает false
812 Объявляет — TArray<TWeakObjectPtr<UObject>> SelectedObjects = DetailsView->GetSelectedObjects();
813 Перебор — for (TWeakObjectPtr<UObject> SelectedObject : SelectedObjects)
815   Если (SelectedObject.Get() == Object)
817     Возвращает true
821 Возвращает false
```

<a id="sym-70551"></a>

## FIKRetargetEditorController::RefreshAllViews

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 824 · function

```
void FIKRetargetEditorController::RefreshAllViews() const
```

AST · строки 824–833

```
826 Вызывает Editor.Pin()->RegenerateMenusAndToolbars()
827 Вызывает RefreshOpStackView()
828 Вызывает RefreshDetailsView()
829 Вызывает RefreshAssetBrowserView()
830 Вызывает RefreshHierarchyView()
831 Вызывает RefreshOverrideSetView()
832 Вызывает RefreshVariablesView()
```

<a id="sym-70552"></a>

## FIKRetargetEditorController::RefreshDetailsView

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 835 · function

```
void FIKRetargetEditorController::RefreshDetailsView() const
```

AST · строки 835–842

```
838 Если (DetailsView.IsValid())
840   Вызывает DetailsView->ForceRefresh()
```

<a id="sym-70553"></a>

## FIKRetargetEditorController::RefreshAssetBrowserView

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 844 · function

```
void FIKRetargetEditorController::RefreshAssetBrowserView() const
```

AST · строки 844–851

```
847 Если (AssetBrowserView.IsValid())
849   Вызывает AssetBrowserView.Get()->RefreshView()
```

<a id="sym-70554"></a>

## FIKRetargetEditorController::RefreshHierarchyView

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 853 · function

```
void FIKRetargetEditorController::RefreshHierarchyView() const
```

AST · строки 853–859

```
855 Если (HierarchyView.IsValid())
857   Вызывает HierarchyView.Get()->RefreshTreeView()
```

<a id="sym-70555"></a>

## FIKRetargetEditorController::RefreshOpStackView

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 861 · function

```
void FIKRetargetEditorController::RefreshOpStackView() const
```

AST · строки 861–867

```
863 Если (OpStackView.IsValid())
865   Вызывает OpStackView->RefreshStackView()
```

<a id="sym-70556"></a>

## FIKRetargetEditorController::RefreshOverrideSetView

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 869 · function

```
void FIKRetargetEditorController::RefreshOverrideSetView() const
```

AST · строки 869–875

```
871 Если (OverrideSetView.IsValid())
873   Вызывает OverrideSetView->RefreshTreeView()
```

<a id="sym-70557"></a>

## FIKRetargetEditorController::RefreshVariablesView

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 877 · function

```
void FIKRetargetEditorController::RefreshVariablesView() const
```

AST · строки 877–883

```
879 Если (VariablesView.IsValid())
881   Вызывает VariablesView->RefreshList()
```

<a id="sym-70558"></a>

## FIKRetargetEditorController::RefreshPoseList

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 885 · function

```
void FIKRetargetEditorController::RefreshPoseList() const
```

AST · строки 885–891

```
887 Если (HierarchyView.IsValid())
889   Вызывает HierarchyView.Get()->RefreshPoseList()
```

<a id="sym-70559"></a>

## FIKRetargetEditorController::SetDetailsObject

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 893 · function

```
void FIKRetargetEditorController::SetDetailsObject(UObject * DetailsObject) const
```

AST · строки 893–899

```
895 Если (DetailsView.IsValid())
897   Вызывает DetailsView->SetObject(DetailsObject, true /*forceRefresh*/)
```

<a id="sym-70560"></a>

## FIKRetargetEditorController::SetDetailsObjects

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 901 · function

```
void FIKRetargetEditorController::SetDetailsObjects(const TArray<UObject * > & DetailsObjects) const
```

AST · строки 901–907

```
903 Если (DetailsView.IsValid())
905   Вызывает DetailsView->SetObjects(DetailsObjects)
```

<a id="sym-70561"></a>

## FIKRetargetEditorController::ShowDetailsForOp

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 909 · function

```
void FIKRetargetEditorController::ShowDetailsForOp(const int32 OpIndex) const
```

AST · строки 909–947

```
911 Если (AssetController->GetRetargetOpByIndex(OpIndex) == nullptr)
913   Вызывает DetailsView->SetObject(AssetController->GetAsset())
914   Завершает вызов без значения
917 Объявляет — UIKRetargeter* Asset = AssetController->GetAsset();
918 Объявляет — auto MemoryProvider = [Asset, OpIndex]() -> uint8* { UIKRetargeterController* Controller = UIKRetargeterController::GetController(Asset); if (!Controller) { return nullptr; } if (FIKRetargetOpBase* OpToEdit = Controller->GetRetargetOpByIndex(OpIndex)) { return reinterpret_cast<uint8*>(OpToEdit->GetSettings()); } return nullptr; };
934 Объявляет — FIKRetargetOpBase* Op = AssetController->GetRetargetOpByIndex(OpIndex);
936 Объявляет — FIKRigStructToView StructToView;
937 Записывает в StructToView.Type значение Op->GetSettingsType()
938 Записывает в StructToView.MemoryProvider значение MemoryProvider
939 Записывает в StructToView.Owner значение AssetController->GetAsset()
940 Записывает в StructToView.UniqueName значение Op->GetName()
942 Объявляет — UIKRigStructViewer* StructViewer = AssetController->GetStructViewer(ERetargetStructViewerMode::Settings);
943 Вызывает StructViewer->SetStructToView(StructToView)
945 Объявляет — constexpr bool bForceRefresh = true;
946 Вызывает DetailsView->SetObject(StructViewer, bForceRefresh)
```

<a id="sym-70562"></a>

## FIKRetargetEditorController::ShowDetailsForOp::__anonf36110a20702

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 919 · function

```
uint8 * FIKRetargetEditorController::ShowDetailsForOp::__anonf36110a20702()
```

Лямбда AST · строки 919–932

```
918 Захват лямбды — [Asset, OpIndex]
920 Объявляет — UIKRetargeterController* Controller = UIKRetargeterController::GetController(Asset);
921 Если (!Controller)
923   Возвращает nullptr
926 Если (FIKRetargetOpBase* OpToEdit = Controller->GetRetargetOpByIndex(OpIndex))
928   Возвращает reinterpret_cast<uint8*>(OpToEdit->GetSettings())
931 Возвращает nullptr
```

<a id="sym-70563"></a>

## FIKRetargetEditorController::GetRetargetPoseAmount

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 949 · function

```
float FIKRetargetEditorController::GetRetargetPoseAmount() const
```

AST · строки 949–952

```
951 Возвращает RetargetPosePreviewBlend
```

<a id="sym-70564"></a>

## FIKRetargetEditorController::SetRetargetPoseAmount

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 954 · function

```
void FIKRetargetEditorController::SetRetargetPoseAmount(float InValue)
```

AST · строки 954–964

```
956 Если (OutputMode==ERetargeterOutputMode::RunRetarget)
958   Вызывает SetRetargeterMode(ERetargeterOutputMode::EditRetargetPose)
961 Записывает в RetargetPosePreviewBlend значение InValue
962 Вызывает SourceAnimInstance->SetRetargetPoseBlend(RetargetPosePreviewBlend)
963 Вызывает TargetAnimInstance->SetRetargetPoseBlend(RetargetPosePreviewBlend)
```

<a id="sym-70565"></a>

## FIKRetargetEditorController::SetSourceOrTargetMode

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 966 · function

```
void FIKRetargetEditorController::SetSourceOrTargetMode(ERetargetSourceOrTarget NewMode)
```

AST · строки 966–999

```
969 Если (NewMode == CurrentlyEditingSourceOrTarget)
971   Завершает вызов без значения
975 Записывает в CurrentlyEditingSourceOrTarget значение NewMode
978 Если (GetRetargeterMode() == ERetargeterOutputMode::EditRetargetPose)
980   Объявляет — FEditorModeTools& EditorModeManager = Editor.Pin()->GetEditorModeManager();
981   Объявляет — FIKRetargetEditPoseMode* EditMode = EditorModeManager.GetActiveModeTyped<FIKRetargetEditPoseMode>(FIKRetargetEditPoseMode::ModeName);
982   Если (EditMode)
986     Вызывает EditMode->Enter()
991 Если (Selection.LastSelectedType == ERetargetSelectionType::BONE)
993   Объявляет — const TArray<FName>& SelectedBones = GetSelectedBones();
994   Вызывает EditBoneSelection(SelectedBones, ESelectionEdit::Replace)
997 Вызывает RefreshAllViews()
998 Вызывает RefreshPoseList()
```

<a id="sym-70566"></a>

## FIKRetargetEditorController::EditBoneSelection

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 1001 · function

```
void FIKRetargetEditorController::EditBoneSelection(const TArray<FName> & InBoneNames,ESelectionEdit EditMode,const bool bFromHierarchyView)
```

AST · строки 1001–1072

```
1007 Объявляет — UDebugSkelMeshComponent* DebugComponent = GetEditedSkeletalMesh();
1008 Если (!DebugComponent->GetSkeletalMeshAsset())
1010   Завершает вызов без значения
1013 Записывает в Selection.LastSelectedType значение ERetargetSelectionType::BONE
1015 Вызывает SetRootSelected(false)
1017 Выбор ветви — switch (EditMode)
1019   Ветка ESelectionEdit::Add
1021     Перебор — for (const FName& BoneName : InBoneNames)
1023       Вызывает Selection.SelectedBoneNames[CurrentlyEditingSourceOrTarget].AddUnique(BoneName)
1026     Выходит из ближайшего цикла или switch — break;
1028   Ветка ESelectionEdit::Remove
1030     Перебор — for (const FName& BoneName : InBoneNames)
1032       Вызывает Selection.SelectedBoneNames[CurrentlyEditingSourceOrTarget].Remove(BoneName)
1034     Выходит из ближайшего цикла или switch — break;
1036   Ветка ESelectionEdit::Replace
1038     Записывает в Selection.SelectedBoneNames[CurrentlyEditingSourceOrTarget] значение InBoneNames
1039     Выходит из ближайшего цикла или switch — break;
1041   Ветка default
1042     Вызывает checkNoEntry()
1046 Если (!bFromHierarchyView)
1048   Вызывает RefreshHierarchyView()
1050 Иначе
1054   Вызывает Editor.Pin()->GetPersonaToolkit()->GetPreviewScene()->InvalidateViews()
1058 Если (Selection.SelectedBoneNames[CurrentlyEditingSourceOrTarget].IsEmpty())
1060   Вызывает SetDetailsObject(AssetController->GetAsset())
1062 Иначе
1064   Объявляет — TArray<UObject*> SelectedBoneDetails;
1065   Перебор — for (const FName& SelectedBone : Selection.SelectedBoneNames[CurrentlyEditingSourceOrTarget])
1067     Объявляет — TObjectPtr<UIKRetargetBoneDetails> BoneDetails = GetOrCreateBoneDetailsObject(SelectedBone);
1068     Вызывает SelectedBoneDetails.Add(BoneDetails)
1070   Вызывает SetDetailsObjects(SelectedBoneDetails)
```

<a id="sym-70567"></a>

## FIKRetargetEditorController::EditChainSelection

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 1074 · function

```
void FIKRetargetEditorController::EditChainSelection(const TArray<FName> & InChainNames,ESelectionEdit EditMode,const bool bFromChainsView)
```

AST · строки 1074–1112

```
1080 Вызывает SetRootSelected(false)
1082 Записывает в Selection.LastSelectedType значение ERetargetSelectionType::CHAIN
1085 Выбор ветви — switch (EditMode)
1087   Ветка ESelectionEdit::Add
1089     Перебор — for (const FName& ChainName : InChainNames)
1091       Вызывает Selection.SelectedChains.AddUnique(ChainName)
1094     Выходит из ближайшего цикла или switch — break;
1096   Ветка ESelectionEdit::Remove
1098     Перебор — for (const FName& ChainName : InChainNames)
1100       Вызывает Selection.SelectedChains.Remove(ChainName)
1102     Выходит из ближайшего цикла или switch — break;
1104   Ветка ESelectionEdit::Replace
1106     Записывает в Selection.SelectedChains значение InChainNames
1107     Выходит из ближайшего цикла или switch — break;
1109   Ветка default
1110     Вызывает checkNoEntry()
```

<a id="sym-70568"></a>

## FIKRetargetEditorController::SetRootSelected

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 1114 · function

```
void FIKRetargetEditorController::SetRootSelected(const bool bIsSelected)
```

AST · строки 1114–1123

```
1116 Записывает в Selection.bIsRootSelected значение bIsSelected
1117 Если (!bIsSelected)
1119   Завершает вызов без значения
1122 Записывает в Selection.LastSelectedType значение ERetargetSelectionType::ROOT
```

<a id="sym-70569"></a>

## FIKRetargetEditorController::CleanSelection

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 1125 · function

```
void FIKRetargetEditorController::CleanSelection(ERetargetSourceOrTarget SourceOrTarget)
```

AST · строки 1125–1145

```
1127 Объявляет — USkeletalMesh* SkeletalMesh = GetSkeletalMesh(SourceOrTarget);
1128 Если (!SkeletalMesh)
1130   Вызывает Selection.SelectedBoneNames[SourceOrTarget].Empty()
1131   Завершает вызов без значения
1134 Объявляет — TArray<FName> CleanedSelection;
1135 Объявляет — const FReferenceSkeleton& RefSkeleton = SkeletalMesh->GetRefSkeleton();
1136 Перебор — for (const FName& SelectedBone : Selection.SelectedBoneNames[SourceOrTarget])
1138   Если (RefSkeleton.FindBoneIndex(SelectedBone))
1140     Вызывает CleanedSelection.Add(SelectedBone)
1144 Записывает в Selection.SelectedBoneNames[SourceOrTarget] значение CleanedSelection
```

<a id="sym-70570"></a>

## FIKRetargetEditorController::ClearSelection

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 1147 · function

```
void FIKRetargetEditorController::ClearSelection(const bool bKeepBoneSelection)
```

AST · строки 1147–1166

```
1150 Вызывает SetRootSelected(false)
1153 Вызывает Selection.SelectedChains.Empty()
1156 Если (!bKeepBoneSelection)
1158   Вызывает SetRootSelected(false)
1159   Вызывает Selection.SelectedBoneNames[ERetargetSourceOrTarget::Source].Reset()
1160   Вызывает Selection.SelectedBoneNames[ERetargetSourceOrTarget::Target].Reset()
1163 Записывает в Selection.LastSelectedType значение ERetargetSelectionType::NONE
1165 Вызывает SetDetailsObject(AssetController->GetAsset())
```

<a id="sym-70571"></a>

## FIKRetargetEditorController::SetOpSelected

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 1168 · function

```
void FIKRetargetEditorController::SetOpSelected(const int32 InOpIndex)
```

AST · строки 1168–1178

```
1170 Объявляет — const FName NameOfOp = AssetController->GetOpName(InOpIndex);
1171 Если (!ensureAlways(NameOfOp != NAME_None))
1173   Завершает вызов без значения
1175 Записывает в Selection.LastSelectedType значение ERetargetSelectionType::OP
1176 Записывает в Selection.LastSelectedOpName значение NameOfOp
1177 Вызывает ShowDetailsForOp(InOpIndex)
```

<a id="sym-70572"></a>

## FIKRetargetEditorController::GetSelectedOpName

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 1180 · function

```
FName FIKRetargetEditorController::GetSelectedOpName() const
```

AST · строки 1180–1187

```
1182 Если (Selection.LastSelectedType == ERetargetSelectionType::OP)
1184   Возвращает Selection.LastSelectedOpName
1186 Возвращает NAME_None
```

<a id="sym-70573"></a>

## FIKRetargetEditorController::GetSelectedOp

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 1189 · function

```
FIKRetargetOpBase * FIKRetargetEditorController::GetSelectedOp() const
```

AST · строки 1189–1197

```
1191 Если (!OpStackView.IsValid())
1193   Возвращает nullptr
1196 Возвращает AssetController->GetRetargetOpByName(Selection.LastSelectedOpName)
```

<a id="sym-70574"></a>

## FIKRetargetEditorController::GetSelectedOpIndex

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 1199 · function

```
int32 FIKRetargetEditorController::GetSelectedOpIndex() const
```

AST · строки 1199–1212

```
1201 Если (!OpStackView.IsValid())
1203   Возвращает INDEX_NONE
1206 Если (Selection.LastSelectedType != ERetargetSelectionType::OP)
1208   Возвращает INDEX_NONE
1211 Возвращает AssetController->GetIndexOfOpByName(Selection.LastSelectedOpName)
```

<a id="sym-70575"></a>

## FIKRetargetEditorController::GetSelectedOverrideSet

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 1214 · function

```
FName FIKRetargetEditorController::GetSelectedOverrideSet() const
```

AST · строки 1214–1222

```
1216 Если (!OverrideSetView.IsValid())
1218   Возвращает NAME_None
1221 Возвращает OverrideSetView.Get()->GetSelectedOverrideSetName()
```

<a id="sym-70576"></a>

## FIKRetargetEditorController::SetRetargeterMode

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 1224 · function

```
void FIKRetargetEditorController::SetRetargeterMode(ERetargeterOutputMode Mode)
```

AST · строки 1224–1263

```
1226 Если (OutputMode == Mode)
1228   Завершает вызов без значения
1231 Записывает в PreviousMode значение OutputMode
1233 Объявляет — FEditorModeTools& EditorModeManager = Editor.Pin()->GetEditorModeManager();
1235 Выбор ветви — switch (Mode)
1237   Ветка ERetargeterOutputMode::EditRetargetPose
1239     Вызывает EditorModeManager.DeactivateMode(FIKRetargetDefaultMode::ModeName)
1240     Вызывает EditorModeManager.ActivateMode(FIKRetargetEditPoseMode::ModeName)
1241     Записывает в OutputMode значение ERetargeterOutputMode::EditRetargetPose
1242     Вызывает SourceAnimInstance->SetRetargetMode(ERetargeterOutputMode::EditRetargetPose)
1243     Вызывает TargetAnimInstance->SetRetargetMode(ERetargeterOutputMode::EditRetargetPose)
1244     Вызывает PlaybackManager->PausePlayback()
1245     Вызывает SetRetargetPoseAmount(1.0f)
1246     Выходит из ближайшего цикла или switch — break;
1248   Ветка ERetargeterOutputMode::RunRetarget
1249     Вызывает EditorModeManager.DeactivateMode(FIKRetargetEditPoseMode::ModeName)
1250     Вызывает EditorModeManager.ActivateMode(FIKRetargetDefaultMode::ModeName)
1251     Записывает в OutputMode значение ERetargeterOutputMode::RunRetarget
1252     Вызывает SourceAnimInstance->SetRetargetMode(ERetargeterOutputMode::RunRetarget)
1253     Вызывает TargetAnimInstance->SetRetargetMode(ERetargeterOutputMode::RunRetarget)
1254     Вызывает PlaybackManager->ResumePlayback()
1255     Выходит из ближайшего цикла или switch — break;
1257   Ветка default
1258     Вызывает checkNoEntry()
1262 Вызывает RefreshDetailsView()
```

<a id="sym-70577"></a>

## FIKRetargetEditorController::GetRetargeterModeLabel

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 1265 · function

```
FText FIKRetargetEditorController::GetRetargeterModeLabel()
```

AST · строки 1265–1277

```
1267 Выбор ветви — switch (GetRetargeterMode())
1269   Ветка ERetargeterOutputMode::RunRetarget
1270     Возвращает FText::FromString("Running Retarget")
1271   Ветка ERetargeterOutputMode::EditRetargetPose
1272     Возвращает FText::FromString("Editing Retarget Pose")
1273   Ветка default
1274     Вызывает checkNoEntry()
1275     Возвращает FText::FromString("Unknown Mode.")
```

<a id="sym-70578"></a>

## FIKRetargetEditorController::GetCurrentRetargetModeIcon

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 1279 · function

```
FSlateIcon FIKRetargetEditorController::GetCurrentRetargetModeIcon() const
```

AST · строки 1279–1282

```
1281 Возвращает GetRetargeterModeIcon(GetRetargeterMode())
```

<a id="sym-70579"></a>

## FIKRetargetEditorController::GetRetargeterModeIcon

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 1284 · function

```
FSlateIcon FIKRetargetEditorController::GetRetargeterModeIcon(ERetargeterOutputMode Mode) const
```

AST · строки 1284–1296

```
1286 Выбор ветви — switch (Mode)
1288   Ветка ERetargeterOutputMode::RunRetarget
1289     Возвращает FSlateIcon(FIKRetargetEditorStyle::Get().GetStyleSetName(), "IKRetarget.RunRetargeter")
1290   Ветка ERetargeterOutputMode::EditRetargetPose
1291     Возвращает FSlateIcon(FIKRetargetEditorStyle::Get().GetStyleSetName(), "IKRetarget.EditRetargetPose")
1292   Ветка default
1293     Вызывает checkNoEntry()
1294     Возвращает FSlateIcon(FIKRetargetEditorStyle::Get().GetStyleSetName(), "IKRetarget.ShowRetargetPose")
```

<a id="sym-70580"></a>

## FIKRetargetEditorController::IsReadyToRetarget

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 1298 · function

```
bool FIKRetargetEditorController::IsReadyToRetarget() const
```

AST · строки 1298–1301

```
1300 Возвращает GetRetargetProcessor()->IsInitialized()
```

<a id="sym-70581"></a>

## FIKRetargetEditorController::IsCurrentMeshLoaded

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 1303 · function

```
bool FIKRetargetEditorController::IsCurrentMeshLoaded() const
```

AST · строки 1303–1306

```
1305 Возвращает GetSkeletalMesh(GetSourceOrTarget()) != nullptr
```

<a id="sym-70582"></a>

## FIKRetargetEditorController::IsEditingPose

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 1308 · function

```
bool FIKRetargetEditorController::IsEditingPose() const
```

AST · строки 1308–1311

```
1310 Возвращает GetRetargeterMode() == ERetargeterOutputMode::EditRetargetPose
```

<a id="sym-70583"></a>

## FIKRetargetEditorController::HandleNewPose

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 1313 · function

```
void FIKRetargetEditorController::HandleNewPose()
```

AST · строки 1313–1379

```
1315 Вызывает SetRetargeterMode(ERetargeterOutputMode::EditRetargetPose)
1318 Объявляет — const FString DefaultNewPoseName = LOCTEXT("NewRetargetPoseName", "CustomRetargetPose").ToString();
1319 Объявляет — const FName UniqueNewPoseName = AssetController->MakePoseNameUnique(DefaultNewPoseName, GetSourceOrTarget());
1321 Операция — SAssignNew(NewPoseWindow, SWindow) .Title(LOCTEXT("NewRetargetPoseOptions", "Create New Retarget Pose")) .ClientSize(FVector2D(300, 80)) .HasCloseButton(true) .SupportsMinimize(false) .SupportsMaximize(false) [ SNew(SBorder) .BorderImage( FAppStyle::GetBrush("Menu.Background") ) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(4) .AutoHeight() [ SAssignNew(NewPoseEditableText, SEditableTextBox) .MinDesiredWidth(275) .Text(FText::FromName(UniqueNewPoseName)) ] + SVerticalBox::Slot() .Padding(4) .HAlign(HAlign_Right) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(4) .HAlign(HAlign_Right) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "Button") .TextStyle( FAppStyle::Get(), "DialogButtonText" ) .Text(LOCTEXT("OkButtonLabel", "Ok")) .OnClicked(this, &FIKRetargetEditorController::CreateNewPose) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4) .HAlign(HAlign_Right) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "Button") .TextStyle( FAppStyle::Get(), "DialogButtonText" ) .Text(LOCTEXT("CancelButtonLabel", "Cancel")) .OnClicked_Lambda( [this]() { NewPoseWindow->RequestDestroyWindow(); return FReply::Handled(); }) ] ] ] ]
1377 Вызывает GEditor->EditorAddModalWindow(NewPoseWindow.ToSharedRef())
1378 Вызывает NewPoseWindow.Reset()
```

<a id="sym-70584"></a>

## FIKRetargetEditorController::HandleNewPose::__anonf36110a20802

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 1368 · function

```
FIKRetargetEditorController::HandleNewPose::__anonf36110a20802()
```

Лямбда AST · строки 1368–1371

```
1367 Захват лямбды — [this]
1369 Вызывает NewPoseWindow->RequestDestroyWindow()
1370 Возвращает FReply::Handled()
```

<a id="sym-70585"></a>

## FIKRetargetEditorController::CanCreatePose

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 1381 · function

```
bool FIKRetargetEditorController::CanCreatePose() const
```

AST · строки 1381–1384

```
1383 Возвращает !IsEditingPose()
```

<a id="sym-70586"></a>

## FIKRetargetEditorController::CreateNewPose

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 1386 · function

```
FReply FIKRetargetEditorController::CreateNewPose() const
```

AST · строки 1386–1393

```
1388 Объявляет — const FName NewPoseName = FName(NewPoseEditableText.Get()->GetText().ToString());
1389 Вызывает AssetController->CreateRetargetPose(NewPoseName, GetSourceOrTarget())
1390 Вызывает NewPoseWindow->RequestDestroyWindow()
1391 Вызывает RefreshPoseList()
1392 Возвращает FReply::Handled()
```

<a id="sym-70587"></a>

## FIKRetargetEditorController::HandleDuplicatePose

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 1395 · function

```
void FIKRetargetEditorController::HandleDuplicatePose()
```

AST · строки 1395–1464

```
1397 Вызывает SetRetargeterMode(ERetargeterOutputMode::EditRetargetPose)
1400 Объявляет — const FString DuplicateSuffix = LOCTEXT("DuplicateSuffix", "_Copy").ToString();
1401 Объявляет — FString CurrentPoseName = GetCurrentPoseName().ToString();
1402 Объявляет — const FString DefaultDuplicatePoseName = CurrentPoseName.Append(*DuplicateSuffix);
1403 Объявляет — const FName UniqueNewPoseName = AssetController->MakePoseNameUnique(DefaultDuplicatePoseName, GetSourceOrTarget());
1405 Операция — SAssignNew(NewPoseWindow, SWindow) .Title(LOCTEXT("DuplicateRetargetPoseOptions", "Duplicate Retarget Pose")) .ClientSize(FVector2D(300, 80)) .HasCloseButton(true) .SupportsMinimize(false) .SupportsMaximize(false) [ SNew(SBorder) .BorderImage( FAppStyle::GetBrush("Menu.Background") ) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(4) .HAlign(HAlign_Right) .AutoHeight() [ SAssignNew(NewPoseEditableText, SEditableTextBox) .MinDesiredWidth(275) .Text(FText::FromName(UniqueNewPoseName)) ] + SVerticalBox::Slot() .Padding(4) .HAlign(HAlign_Right) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(4) .HAlign(HAlign_Right) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "Button") .TextStyle( FAppStyle::Get(), "DialogButtonText" ) .Text(LOCTEXT("OkButtonLabel", "Ok")) .OnClicked(this, &FIKRetargetEditorController::CreateDuplicatePose) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4) .HAlign(HAlign_Right) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "Button") .TextStyle( FAppStyle::Get(), "DialogButtonText" ) .Text(LOCTEXT("CancelButtonLabel", "Cancel")) .OnClicked_Lambda( [this]() { NewPoseWindow->RequestDestroyWindow(); return FReply::Handled(); }) ] ] ] ]
1462 Вызывает GEditor->EditorAddModalWindow(NewPoseWindow.ToSharedRef())
1463 Вызывает NewPoseWindow.Reset()
```

<a id="sym-70588"></a>

## FIKRetargetEditorController::HandleDuplicatePose::__anonf36110a20902

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 1453 · function

```
FIKRetargetEditorController::HandleDuplicatePose::__anonf36110a20902()
```

Лямбда AST · строки 1453–1456

```
1452 Захват лямбды — [this]
1454 Вызывает NewPoseWindow->RequestDestroyWindow()
1455 Возвращает FReply::Handled()
```

<a id="sym-70589"></a>

## FIKRetargetEditorController::CreateDuplicatePose

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 1466 · function

```
FReply FIKRetargetEditorController::CreateDuplicatePose() const
```

AST · строки 1466–1474

```
1468 Объявляет — const FName PoseToDuplicate = AssetController->GetCurrentRetargetPoseName(CurrentlyEditingSourceOrTarget);
1469 Объявляет — const FName NewPoseName = FName(NewPoseEditableText.Get()->GetText().ToString());
1470 Вызывает AssetController->DuplicateRetargetPose(PoseToDuplicate, NewPoseName, GetSourceOrTarget())
1471 Вызывает NewPoseWindow->RequestDestroyWindow()
1472 Вызывает RefreshPoseList()
1473 Возвращает FReply::Handled()
```

<a id="sym-70590"></a>

## FIKRetargetEditorController::HandleDeletePose

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 1476 · function

```
void FIKRetargetEditorController::HandleDeletePose()
```

AST · строки 1476–1484

```
1478 Вызывает SetRetargeterMode(ERetargeterOutputMode::EditRetargetPose)
1480 Объявляет — const ERetargetSourceOrTarget SourceOrTarget = GetSourceOrTarget();
1481 Объявляет — const FName CurrentPose = AssetController->GetCurrentRetargetPoseName(SourceOrTarget);
1482 Вызывает AssetController->RemoveRetargetPose(CurrentPose, SourceOrTarget)
1483 Вызывает RefreshPoseList()
```

<a id="sym-70591"></a>

## FIKRetargetEditorController::CanDeletePose

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 1486 · function

```
bool FIKRetargetEditorController::CanDeletePose() const
```

AST · строки 1486–1490

```
1489 Возвращает AssetController->GetCurrentRetargetPoseName(GetSourceOrTarget()) != UIKRetargeter::GetDefaultPoseName()
```

<a id="sym-70592"></a>

## FIKRetargetEditorController::HandleResetAllBones

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 1492 · function

```
void FIKRetargetEditorController::HandleResetAllBones() const
```

AST · строки 1492–1497

```
1494 Объявляет — const FName CurrentPose = AssetController->GetCurrentRetargetPoseName(CurrentlyEditingSourceOrTarget);
1495 Объявляет — static TArray<FName> Empty;
1496 Вызывает AssetController->ResetRetargetPose(CurrentPose, Empty, GetSourceOrTarget())
```

<a id="sym-70593"></a>

## FIKRetargetEditorController::HandleResetSelectedBones

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 1499 · function

```
void FIKRetargetEditorController::HandleResetSelectedBones() const
```

AST · строки 1499–1503

```
1501 Объявляет — const FName CurrentPose = AssetController->GetCurrentRetargetPoseName(CurrentlyEditingSourceOrTarget);
1502 Вызывает AssetController->ResetRetargetPose(CurrentPose, GetSelectedBones(), CurrentlyEditingSourceOrTarget)
```

<a id="sym-70594"></a>

## FIKRetargetEditorController::HandleResetSelectedAndChildrenBones

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 1505 · function

```
void FIKRetargetEditorController::HandleResetSelectedAndChildrenBones() const
```

AST · строки 1505–1513

```
1508 Объявляет — const TArray<FName> BonesToReset = GetSelectedBonesAndChildren();
1511 Объявляет — const FName CurrentPose = AssetController->GetCurrentRetargetPoseName(CurrentlyEditingSourceOrTarget);
1512 Вызывает AssetController->ResetRetargetPose(CurrentPose, BonesToReset, GetSourceOrTarget())
```

<a id="sym-70595"></a>

## FIKRetargetEditorController::HandleAlignBones

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 1515 · function

```
void FIKRetargetEditorController::HandleAlignBones(const bool bIncludeChildren,const bool bIncludeAllBones) const
```

AST · строки 1515–1527

```
1519 Если (bIncludeAllBones)
1521   Вызывает AssetController->AutoAlignAllBones(GetSourceOrTarget(), CurrentPoseAlignmentMode)
1522   Завершает вызов без значения
1525 Объявляет — const TArray<FName> BonesToAlign = bIncludeChildren ? GetSelectedBonesAndChildren() : GetSelectedBones();
1526 Вызывает AssetController->AutoAlignBones(BonesToAlign, CurrentPoseAlignmentMode, GetSourceOrTarget())
```

<a id="sym-70596"></a>

## FIKRetargetEditorController::HandleSnapToGround

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 1529 · function

```
void FIKRetargetEditorController::HandleSnapToGround() const
```

AST · строки 1529–1534

```
1531 Объявляет — const TArray<FName> SelectedBones = GetSelectedBones();
1532 Объявляет — const FName FirstSelectedBone = SelectedBones.IsEmpty() ? NAME_None : SelectedBones[0];
1533 Вызывает AssetController->SnapBoneToGround(FirstSelectedBone, GetSourceOrTarget())
```

<a id="sym-70597"></a>

## FIKRetargetEditorController::HandleRenamePose

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 1536 · function

```
void FIKRetargetEditorController::HandleRenamePose()
```

AST · строки 1536–1599

```
1538 Операция — SAssignNew(RenamePoseWindow, SWindow) .Title(LOCTEXT("RenameRetargetPoseOptions", "Rename Retarget Pose")) .ClientSize(FVector2D(250, 80)) .HasCloseButton(true) .SupportsMinimize(false) .SupportsMaximize(false) [ SNew(SBorder) .BorderImage( FAppStyle::GetBrush("Menu.Background") ) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(4) .AutoHeight() [ SAssignNew(NewNameEditableText, SEditableTextBox) .Text(GetCurrentPoseName()) ] + SVerticalBox::Slot() .Padding(4) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Center) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "Button") .TextStyle( FAppStyle::Get(), "DialogButtonText" ) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Text(LOCTEXT("OkButtonLabel", "Ok")) .IsEnabled_Lambda([this]() { return !GetCurrentPoseName().EqualTo(NewNameEditableText.Get()->GetText()); }) .OnClicked(this, &FIKRetargetEditorController::RenamePose) ] + SHorizontalBox::Slot() .HAlign(HAlign_Center) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "Button") .TextStyle( FAppStyle::Get(), "DialogButtonText" ) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Text(LOCTEXT("CancelButtonLabel", "Cancel")) .OnClicked_Lambda( [this]() { RenamePoseWindow->RequestDestroyWindow(); return FReply::Handled(); }) ] ] ] ]
1597 Вызывает GEditor->EditorAddModalWindow(RenamePoseWindow.ToSharedRef())
1598 Вызывает RenamePoseWindow.Reset()
```

<a id="sym-70598"></a>

## FIKRetargetEditorController::HandleRenamePose::__anonf36110a20a02

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 1572 · function

```
FIKRetargetEditorController::HandleRenamePose::__anonf36110a20a02()
```

Лямбда AST · строки 1572–1574

```
1571 Захват лямбды — [this]
1573 Возвращает !GetCurrentPoseName().EqualTo(NewNameEditableText.Get()->GetText())
```

<a id="sym-70599"></a>

## FIKRetargetEditorController::HandleRenamePose::__anonf36110a20b02

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 1588 · function

```
FIKRetargetEditorController::HandleRenamePose::__anonf36110a20b02()
```

Лямбда AST · строки 1588–1591

```
1587 Захват лямбды — [this]
1589 Вызывает RenamePoseWindow->RequestDestroyWindow()
1590 Возвращает FReply::Handled()
```

<a id="sym-70600"></a>

## FIKRetargetEditorController::RenamePose

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 1601 · function

```
FReply FIKRetargetEditorController::RenamePose() const
```

AST · строки 1601–1610

```
1603 Объявляет — const FName NewPoseName = FName(NewNameEditableText.Get()->GetText().ToString());
1604 Вызывает RenamePoseWindow->RequestDestroyWindow()
1606 Объявляет — const FName CurrentPoseName = AssetController->GetCurrentRetargetPoseName(GetSourceOrTarget());
1607 Вызывает AssetController->RenameRetargetPose(CurrentPoseName, NewPoseName, GetSourceOrTarget())
1608 Вызывает RefreshPoseList()
1609 Возвращает FReply::Handled()
```

<a id="sym-70601"></a>

## FIKRetargetEditorController::CanRenamePose

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 1612 · function

```
bool FIKRetargetEditorController::CanRenamePose() const
```

AST · строки 1612–1617

```
1615 Объявляет — const bool bNotUsingDefaultPose = AssetController->GetCurrentRetargetPoseName(GetSourceOrTarget()) != UIKRetargeter::GetDefaultPoseName();
1616 Возвращает bNotUsingDefaultPose
```

<a id="sym-70602"></a>

## FIKRetargetEditorController::AddReferencedObjects

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 1619 · function

```
void FIKRetargetEditorController::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 1619–1628

```
1621 Перебор — for (TTuple<FName, TObjectPtr<UIKRetargetBoneDetails>> Pair : AllBoneDetails)
1623   Вызывает Collector.AddReferencedObject(Pair.Value)
1626 Вызывает Collector.AddReferencedObject(SourceAnimInstance)
1627 Вызывает Collector.AddReferencedObject(TargetAnimInstance)
```

<a id="sym-70603"></a>

## FIKRetargetEditorController::RenderSkeleton

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 1630 · function

```
void FIKRetargetEditorController::RenderSkeleton(FPrimitiveDrawInterface * PDI,ERetargetSourceOrTarget InSourceOrTarget) const
```

AST · строки 1630–1776

```
1632 Объявляет — const UDebugSkelMeshComponent* MeshComponent = GetSkeletalMeshComponent(InSourceOrTarget);
1633 Если (!MeshComponent->GetSkeletalMeshAsset())
1635   Завершает вызов без значения
1638 Объявляет — const UIKRetargeter* Asset = AssetController->GetAsset();
1641 Объявляет — const bool bIsSource = InSourceOrTarget == ERetargetSourceOrTarget::Source;
1642 Объявляет — const bool bIsSkeletonVisible = bIsSource ? Asset->bShowSourceSkeleton : Asset->bShowTargetSkeleton;
1643 Если (!bIsSkeletonVisible)
1645   Завершает вызов без значения
1648 Объявляет — const FTransform ComponentTransform = MeshComponent->GetComponentTransform();
1649 Объявляет — const FReferenceSkeleton& RefSkeleton = MeshComponent->GetReferenceSkeleton();
1650 Объявляет — const int32 NumBones = RefSkeleton.GetNum();
1653 Объявляет — TArray<FBoneIndexType> RequiredBones;
1654 Вызывает RequiredBones.AddUninitialized(NumBones)
1655 Объявляет — TArray<FTransform> WorldTransforms;
1656 Вызывает WorldTransforms.AddUninitialized(NumBones)
1657 Цикл — for (int32 Index=0; Index<NumBones; ++Index)
1659   Записывает в RequiredBones[Index] значение static_cast<FBoneIndexType>(Index)
1660   Записывает в WorldTransforms[Index] значение MeshComponent->GetBoneTransform(Index, ComponentTransform)
1664 Объявляет — const float BoneDrawSize = Asset->BoneDrawSize;
1665 Объявляет — const float MaxDrawRadius = static_cast<float>(MeshComponent->Bounds.SphereRadius * 0.01f);
1666 Объявляет — const float BoneRadius = FMath::Min(1.0f, MaxDrawRadius) * BoneDrawSize;
1667 Объявляет — const bool bIsSelectable = InSourceOrTarget == GetSourceOrTarget();
1668 Объявляет — const FLinearColor DefaultColor = bIsSelectable ? GetMutableDefault<UPersonaOptions>()->DefaultBoneColor : GetMutableDefault<UPersonaOptions>()->DisabledBoneColor;
1670 Объявляет — UPersonaOptions* ConfigOption = UPersonaOptions::StaticClass()->GetDefaultObject<UPersonaOptions>();
1672 Объявляет — FSkelDebugDrawConfig DrawConfig;
1673 Записывает в DrawConfig.BoneDrawMode значение (EBoneDrawMode::Type)ConfigOption->DefaultBoneDrawSelection
1674 Записывает в DrawConfig.BoneDrawSize значение BoneRadius
1675 Записывает в DrawConfig.bAddHitProxy значение bIsSelectable
1676 Записывает в DrawConfig.bForceDraw значение false
1677 Записывает в DrawConfig.DefaultBoneColor значение DefaultColor
1678 Записывает в DrawConfig.AffectedBoneColor значение GetMutableDefault<UPersonaOptions>()->AffectedBoneColor
1679 Записывает в DrawConfig.SelectedBoneColor значение GetMutableDefault<UPersonaOptions>()->SelectedBoneColor
1680 Записывает в DrawConfig.ParentOfSelectedBoneColor значение GetMutableDefault<UPersonaOptions>()->ParentOfSelectedBoneColor
1682 Объявляет — TArray<TRefCountPtr<HHitProxy>> HitProxies;
1683 Объявляет — TArray<int32> SelectedBones;
1686 Если (bIsSelectable)
1688   Вызывает HitProxies.Reserve(NumBones)
1689   Цикл — for (int32 Index = 0; Index < NumBones; ++Index)
1691     Вызывает HitProxies.Add(new HIKRetargetEditorBoneProxy(RefSkeleton.GetBoneName(Index), Index, InSourceOrTarget))
1695   Перебор — for (const FName& SelectedBoneName : Selection.SelectedBoneNames[InSourceOrTarget])
1697     Объявляет — int32 SelectedBoneIndex = RefSkeleton.FindBoneIndex(SelectedBoneName);
1698     Вызывает SelectedBones.Add(SelectedBoneIndex)
1703 Объявляет — TArray<FLinearColor> BoneColors;
1706 Если (GetDefault<UPersonaOptions>()->bShowBoneColors)
1708   Вызывает SkeletalDebugRendering::FillWithMultiColors(BoneColors, RefSkeleton.GetNum())
1710 Иначе
1712   Вызывает BoneColors.Init(DefaultColor, RefSkeleton.GetNum())
1715 Объявляет — auto AddBoneColorsForBonesInChain = [&BoneColors]( const TArray<FName>& InChainsToFind, const TArray<FResolvedBoneChain>& InBoneChains, const FLinearColor& InHighlightedColor) { for (const FResolvedBoneChain& BoneChain : InBoneChains) { if (!InChainsToFind.Contains(BoneChain.ChainName)) { continue; } for (const int32& BoneIndex : BoneChain.BoneIndices) { BoneColors[BoneIndex] = InHighlightedColor; } } };
1735 Объявляет — const TArray<FName>& SelectedChainNames = GetSelectedChains();
1736 Объявляет — const FLinearColor HighlightedColor = FLinearColor::Blue;
1737 Если (const FIKRetargetProcessor* Processor = GetRetargetProcessor())
1739   Объявляет — const FRetargeterBoneChains& AllBoneChains = Processor->GetBoneChains();
1741   Если (InSourceOrTarget == ERetargetSourceOrTarget::Source)
1743     Объявляет — const TArray<FResolvedBoneChain>* BoneChains = AllBoneChains.GetResolvedBoneChains(ERetargetSourceOrTarget::Source);
1744     Вызывает AddBoneColorsForBonesInChain(SelectedChainNames, *BoneChains, HighlightedColor)
1746   Иначе
1748     Объявляет — const TMap<const UIKRigDefinition*, TArray<FResolvedBoneChain>>& TargetBoneChainMap = AllBoneChains.GetAllResolvedTargetBoneChains();
1749     Перебор — for (const TPair<const UIKRigDefinition*, TArray<FResolvedBoneChain>>& TargetBoneChainPair : TargetBoneChainMap)
1751       Вызывает AddBoneColorsForBonesInChain(SelectedChainNames, TargetBoneChainPair.Value, HighlightedColor)
1758 Объявляет — const bool bOverrideSkeletonColor = bIsSource ? Asset->bOverrideSourceSkeletonColor : Asset->bOverrideTargetSkeletonColor;
1759 Если (bOverrideSkeletonColor)
1761   Объявляет — const FLinearColor OverrideColor = bIsSource ? Asset->SourceOverideColor : Asset->TargetOverideColor;
1762   Вызывает BoneColors.Init(OverrideColor, RefSkeleton.GetNum())
1765 Вызывает SkeletalDebugRendering::DrawBones( PDI, ComponentTransform.GetLocation(), RequiredBones, RefSkeleton, WorldTransforms, SelectedBones, BoneColors, HitProxies, DrawConfig )
```

<a id="sym-70604"></a>

## FIKRetargetEditorController::RenderSkeleton::__anonf36110a20c02

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 1719 · function

```
FIKRetargetEditorController::RenderSkeleton::__anonf36110a20c02( const TArray<FName>& InChainsToFind, const TArray<FResolvedBoneChain>& InBoneChains, const FLinearColor& InHighlightedColor)
```

Лямбда AST · строки 1719–1732

```
1715 Захват лямбды — [&BoneColors]
1720 Перебор — for (const FResolvedBoneChain& BoneChain : InBoneChains)
1722   Если (!InChainsToFind.Contains(BoneChain.ChainName))
1724     Переходит к следующей итерации — continue;
1727   Перебор — for (const int32& BoneIndex : BoneChain.BoneIndices)
1729     Записывает в BoneColors[BoneIndex] значение InHighlightedColor
```

<a id="sym-70605"></a>

## FIKRetargetEditorController::GetSelectedBonesAndChildren

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 1778 · function

```
TArray<FName> FIKRetargetEditorController::GetSelectedBonesAndChildren() const
```

AST · строки 1778–1813

```
1781 Объявляет — const USkeletalMesh* SkeletalMesh = GetSkeletalMesh(GetSourceOrTarget());
1782 Если (!SkeletalMesh)
1784   Возвращает {}
1786 Объявляет — const FReferenceSkeleton RefSkeleton = SkeletalMesh->GetRefSkeleton();
1789 Объявляет — TArray<int32> AllChildrenIndices;
1790 Перебор — for (const FName& SelectedBone : Selection.SelectedBoneNames[CurrentlyEditingSourceOrTarget])
1792   Объявляет — const int32 SelectedBoneIndex = RefSkeleton.FindBoneIndex(SelectedBone);
1793   Вызывает AllChildrenIndices.Add(SelectedBoneIndex)
1795   Цикл — for (int32 ChildIndex = 0; ChildIndex < RefSkeleton.GetNum(); ++ChildIndex)
1797     Объявляет — const int32 ParentIndex = RefSkeleton.GetParentIndex(ChildIndex);
1798     Если (ParentIndex != INDEX_NONE && AllChildrenIndices.Contains(ParentIndex))
1800       Вызывает AllChildrenIndices.Add(ChildIndex)
1806 Объявляет — TArray<FName> BonesToReturn = Selection.SelectedBoneNames[CurrentlyEditingSourceOrTarget];
1807 Перебор — for (const int32 ChildIndex : AllChildrenIndices)
1809   Вызывает BonesToReturn.AddUnique(RefSkeleton.GetBoneName(ChildIndex))
1812 Возвращает BonesToReturn
```

<a id="sym-70606"></a>

## FIKRetargetEditorController::FixZeroHeightRetargetRoot

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 1815 · function

```
void FIKRetargetEditorController::FixZeroHeightRetargetRoot(ERetargetSourceOrTarget SourceOrTarget) const
```

AST · строки 1815–1865

```
1818 Объявляет — USkeletalMesh* SkeletalMesh = GetSkeletalMesh(SourceOrTarget);
1819 Если (!SkeletalMesh)
1821   Завершает вызов без значения
1825 Если (AssetController->GetAskedToFixRootHeightForMesh(SkeletalMesh))
1827   Завершает вызов без значения
1830 Объявляет — FIKRetargetPose& CurrentRetargetPose = AssetController->GetCurrentRetargetPose(SourceOrTarget);
1831 Объявляет — const FName RetargetRootBoneName = AssetController->GetPelvisBone(SourceOrTarget);
1832 Если (RetargetRootBoneName == NAME_None)
1834   Завершает вызов без значения
1837 Объявляет — const FRetargetPoseScaleWithPivot& PoseScale = GetRetargetProcessor()->GetPoseScale(SourceOrTarget);
1838 Объявляет — FRetargetSkeleton DummySkeleton;
1839 Вызывает DummySkeleton.Initialize( SkeletalMesh, SourceOrTarget, AssetController->GetAsset(), RetargetRootBoneName, PoseScale)
1846 Объявляет — const int32 RootBoneIndex = DummySkeleton.FindBoneIndexByName(RetargetRootBoneName);
1847 Если (RootBoneIndex == INDEX_NONE)
1849   Завершает вызов без значения
1852 Объявляет — const FTransform& RootTransform = DummySkeleton.RetargetPoses.GetGlobalRetargetPose()[RootBoneIndex];
1853 Если (RootTransform.GetLocation().Z < 1.0f)
1855   Если (PromptToFixPelvisHeight(SourceOrTarget))
1858     Объявляет — const double FixedHeight = FMath::Abs(SkeletalMesh->GetBounds().GetBoxExtrema(-1).Z);
1860     Вызывает CurrentRetargetPose.SetRootTranslationDelta(FVector(0.f, 0.f,FixedHeight))
1864 Вызывает AssetController->SetAskedToFixRootHeightForMesh(SkeletalMesh, true)
```

<a id="sym-70607"></a>

## FIKRetargetEditorController::PromptToFixPelvisHeight

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 1867 · function

```
bool FIKRetargetEditorController::PromptToFixPelvisHeight(ERetargetSourceOrTarget SourceOrTarget) const
```

AST · строки 1867–1889

```
1869 Объявляет — const FText SourceOrTargetText = SourceOrTarget == ERetargetSourceOrTarget::Source ? FText::FromString("Source") : FText::FromString("Target");
1871 Объявляет — TSharedRef<SCustomDialog> Dialog = SNew(SCustomDialog) .Title(FText(LOCTEXT("FixRootHeightTitle", "Add Height to Pelvis Pose"))) .Content() [ SNew(STextBlock) .Text(FText::Format(LOCTEXT("FixRootHeightLabel", "The {0} skeleton has a pelvis bone on the ground. Apply a vertical offset to pelvis in the current retarget pose?"), SourceOrTargetText)) ] .Buttons({ SCustomDialog::FButton(LOCTEXT("ApplyOffset", "Apply Offset")), SCustomDialog::FButton(LOCTEXT("No", "No")) });
1883 Если (Dialog->ShowModal() != 0)
1885   Возвращает false
1888 Возвращает true
```

<a id="sym-70608"></a>

## FIKRetargetEditorController::GetCurrentPoseName

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 1891 · function

```
FText FIKRetargetEditorController::GetCurrentPoseName() const
```

AST · строки 1891–1894

```
1893 Возвращает FText::FromName(AssetController->GetCurrentRetargetPoseName(GetSourceOrTarget()))
```

<a id="sym-70609"></a>

## FIKRetargetEditorController::OnPoseSelected

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetEditorController.cpp, строка 1896 · function

```
void FIKRetargetEditorController::OnPoseSelected(TSharedPtr<FName> InPose,ESelectInfo::Type SelectInfo) const
```

AST · строки 1896–1902

```
1898 Если (InPose.IsValid())
1900   Вызывает AssetController->SetCurrentRetargetPose(*InPose.Get(), GetSourceOrTarget())
```

<a id="sym-70610"></a>

## UIKRetargetFactory::UIKRetargetFactory

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetFactory.cpp, строка 15 · function

```
UIKRetargetFactory::UIKRetargetFactory()
```

AST · строки 15–20

```
17 Записывает в bCreateNew значение true
18 Записывает в bEditAfterNew значение true
19 Записывает в SupportedClass значение UIKRetargeter::StaticClass()
```

<a id="sym-70611"></a>

## UIKRetargetFactory::FactoryCreateNew

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetFactory.cpp, строка 22 · function

```
UObject * UIKRetargetFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 22–31

```
30 Возвращает NewObject<UIKRetargeter>(InParent, Class, Name, Flags)
```

<a id="sym-70612"></a>

## UIKRetargetFactory::ShouldShowInNewMenu

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetFactory.cpp, строка 33 · function

```
bool UIKRetargetFactory::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–36

```
35 Возвращает true
```

<a id="sym-70613"></a>

## UIKRetargetFactory::GetDisplayName

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetFactory.cpp, строка 38 · function

```
FText UIKRetargetFactory::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "IKRetargeter_DisplayName", "IK Retargeter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает LOCTEXT("IKRetargeter_DisplayName", "IK Retargeter")
```

<a id="sym-70614"></a>

## UIKRetargetFactory::GetMenuCategories

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetFactory.cpp, строка 43 · function

```
uint32 UIKRetargetFactory::GetMenuCategories() const
```

AST · строки 43–46

```
45 Возвращает EAssetTypeCategories::Animation
```

<a id="sym-70615"></a>

## UIKRetargetFactory::GetToolTip

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetFactory.cpp, строка 48 · function

```
FText UIKRetargetFactory::GetToolTip() const
```

Возвращает результат LOCTEXT с аргументами "IKRetargeter_Tooltip", "Defines a pair of Source/Target Retarget Rigs and the mapping between them.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает LOCTEXT("IKRetargeter_Tooltip", "Defines a pair of Source/Target Retarget Rigs and the mapping between them.")
```

<a id="sym-70616"></a>

## UIKRetargetFactory::GetDefaultNewAssetName

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetFactory.cpp, строка 53 · function

```
FString UIKRetargetFactory::GetDefaultNewAssetName() const
```

AST · строки 53–56

```
55 Возвращает FString(TEXT("RTG_NewRetargeter"))
```

<a id="sym-70617"></a>

## FIKRetargetHierarchyTabSummoner::FIKRetargetHierarchyTabSummoner

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetHierarchyTabSummoner.cpp, строка 15 · function

```
FIKRetargetHierarchyTabSummoner::FIKRetargetHierarchyTabSummoner(const TSharedRef<FIKRetargetEditor> & InEditor)
```

AST · строки 15–26

```
16 Инициализирует — : FWorkflowTabFactory(TabID, InEditor) , RetargetEditor(InEditor)
19 Записывает в bIsSingleton значение true
21 Записывает в TabLabel значение LOCTEXT("IKRetargetHierarchy_TabLabel", "Hierarchy")
22 Записывает в TabIcon значение FSlateIcon(FIKRigEditorStyle::Get().GetStyleSetName(), "IKRig.Hierarchy")
24 Записывает в ViewMenuDescription значение LOCTEXT("IKRetargetHierarchy_ViewMenu_Desc", "Hierarchy")
25 Записывает в ViewMenuTooltip значение LOCTEXT("IKRetargetHierarchy_ViewMenu_ToolTip", "Show the Retarget Hierarchy Tab")
```

<a id="sym-70618"></a>

## FIKRetargetHierarchyTabSummoner::CreateTabToolTipWidget

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetHierarchyTabSummoner.cpp, строка 28 · function

```
TSharedPtr<SToolTip> FIKRetargetHierarchyTabSummoner::CreateTabToolTipWidget(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 28–31

```
30 Возвращает IDocumentation::Get()->CreateToolTip(LOCTEXT("IKRetargetHierarchyTooltip", "The IK Retargeting Hierarchy tab lets you view the skeleton hierarchy."), NULL, TEXT("Shared/Editors/Persona"), TEXT("IKRigSkeleton_Window"))
```

<a id="sym-70619"></a>

## FIKRetargetHierarchyTabSummoner::CreateTabBody

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetHierarchyTabSummoner.cpp, строка 33 · function

```
TSharedRef<SWidget> FIKRetargetHierarchyTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 33–36

```
35 Возвращает SNew(SIKRetargetHierarchy, RetargetEditor.Pin()->GetController())
```

<a id="sym-70620"></a>

## IMPLEMENT_HIT_PROXY

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetHitProxies.cpp, строка 5 · prototype

```
IMPLEMENT_HIT_PROXY(HIKRetargetEditorBoneProxy,HHitProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-70621"></a>

## FIKRetargetOpBaseSettingsCustomization::LoadAndValidateStructToCustomize

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetOpDetails.cpp, строка 22 · function

```
bool FIKRetargetOpBaseSettingsCustomization::LoadAndValidateStructToCustomize(const TSharedRef<IPropertyHandle> & InStructPropertyHandle,const IPropertyTypeCustomizationUtils & InStructCustomizationUtils)
```

AST · строки 22–55

```
26 Записывает в SelectedObjects значение InStructCustomizationUtils.GetPropertyUtilities().Get()->GetSelectedObjects()
27 Если (!ensure(!SelectedObjects.IsEmpty()))
29   Возвращает false
32 Объявляет — void* StructMemory = nullptr;
33 Объявляет — FPropertyAccess::Result Result = InStructPropertyHandle->GetValueData(StructMemory);
34 Если (!ensure(Result == FPropertyAccess::Success && StructMemory))
36   Возвращает false
39 Объявляет — FIKRetargetOpSettingsBase* SettingsBeingCustomized = static_cast<FIKRetargetOpSettingsBase*>(StructMemory);
40 Записывает в OpName значение SettingsBeingCustomized->OwningOpName
41 Если (OpName == NAME_None)
43   Возвращает false
46 Записывает в StructViewer значение Cast<UIKRigStructViewer>(SelectedObjects[0].Get())
47 Если (StructViewer == nullptr)
49   Возвращает false
51 Записывает в RetargetAsset значение CastChecked<UIKRetargeter>(StructViewer->GetStructOwner())
52 Записывает в AssetController значение UIKRetargeterController::GetController(RetargetAsset)
54 Возвращает true
```

<a id="sym-70622"></a>

## FIKRetargetOpBaseSettingsCustomization::AddPropertyToGroup

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetOpDetails.cpp, строка 57 · function

```
void FIKRetargetOpBaseSettingsCustomization::AddPropertyToGroup(const TSharedRef<IPropertyHandle> & InPropertyHandle,IDetailChildrenBuilder & ChildBuilder)
```

AST · строки 57–83

```
62 Объявляет — FString CategoryName = InPropertyHandle->GetMetaData(TEXT("Category"));
63 Если (CategoryName.IsEmpty())
66   Вызывает ChildBuilder.AddProperty(InPropertyHandle)
67   Завершает вызов без значения
71 Объявляет — FName CategoryFName(*CategoryName);
72 Если (IDetailGroup* Group = ChildBuilder.GetGroup(CategoryFName))
74   Вызывает Group->AddPropertyRow(InPropertyHandle)
75   Завершает вызов без значения
79 Объявляет — FText CategoryText = FText::FromString(CategoryName);
80 Объявляет — IDetailGroup& Group = ChildBuilder.AddGroup(CategoryFName, CategoryText);
82 Вызывает Group.AddPropertyRow(InPropertyHandle)
```

<a id="sym-70623"></a>

## FIKRetargetOpBaseSettingsCustomization::AddChildPropertiesToCategoryGroups

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetOpDetails.cpp, строка 85 · function

```
void FIKRetargetOpBaseSettingsCustomization::AddChildPropertiesToCategoryGroups(const TSharedRef<IPropertyHandle> & InParentPropertyHandle,IDetailChildrenBuilder & ChildBuilder)
```

AST · строки 85–137

```
89 Объявляет — uint32 NumChildren;
90 Вызывает InParentPropertyHandle->GetNumChildren(NumChildren)
93 Объявляет — TMap<FName, IDetailGroup*> CategoryGroups;
94 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
96   Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = InParentPropertyHandle->GetChildHandle(ChildIndex);
97   Если (!ChildHandle.IsValid())
99     Переходит к следующей итерации — continue;
102   Объявляет — FProperty* ChildProperty = ChildHandle->GetProperty();
103   Если (!ChildProperty)
105     Переходит к следующей итерации — continue;
109   Объявляет — FString CategoryName = ChildProperty->GetMetaData(TEXT("Category"));
110   Если (CategoryName.IsEmpty())
113     Вызывает ChildBuilder.AddProperty(ChildHandle.ToSharedRef())
114     Переходит к следующей итерации — continue;
118   Объявляет — FName CategoryFName(*CategoryName);
121   Объявляет — IDetailGroup* Group;
122   Если (IDetailGroup** ExistingGroup = CategoryGroups.Find(CategoryFName))
124     Записывает в Group значение *ExistingGroup
126   Иначе
129     Объявляет — FText CategoryText = FText::FromString(CategoryName);
130     Записывает в Group значение &ChildBuilder.AddGroup(CategoryFName, CategoryText)
131     Вызывает CategoryGroups.Add(CategoryFName, Group)
135   Вызывает Group->AddPropertyRow(ChildHandle.ToSharedRef())
```

<a id="sym-70624"></a>

## FIKRetargetOpBaseSettingsCustomization::AddChildPropertiesInCategory

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetOpDetails.cpp, строка 139 · function

```
void FIKRetargetOpBaseSettingsCustomization::AddChildPropertiesInCategory(const TSharedRef<IPropertyHandle> & InParentPropertyHandle,IDetailChildrenBuilder & InChildBuilder,const FName & InCategoryName,const TArray<FName> & InPropertiesToIgnore)
```

AST · строки 139–190

```
145 Объявляет — uint32 NumChildren;
146 Вызывает InParentPropertyHandle->GetNumChildren(NumChildren)
148 Объявляет — IDetailGroup* CategoryGroup = nullptr;
149 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
151   Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = InParentPropertyHandle->GetChildHandle(ChildIndex);
152   Если (!ChildHandle.IsValid())
154     Переходит к следующей итерации — continue;
157   Объявляет — FProperty* ChildProperty = ChildHandle->GetProperty();
158   Если (!ChildProperty)
160     Переходит к следующей итерации — continue;
163   Если (InPropertiesToIgnore.Contains(ChildProperty->GetName()))
165     Переходит к следующей итерации — continue;
168   Объявляет — FString CategoryName = ChildProperty->GetMetaData(TEXT("Category"));
169   Если (CategoryName.IsEmpty() || InCategoryName != CategoryName)
171     Переходит к следующей итерации — continue;
175   Если (!CategoryGroup)
177     Объявляет — static bool bStartExpanded = true;
178     Записывает в CategoryGroup значение &InChildBuilder.AddGroup(InCategoryName, FText::FromName(InCategoryName), bStartExpanded)
182   Объявляет — IDetailPropertyRow& NewRow = CategoryGroup->AddPropertyRow(ChildHandle.ToSharedRef());
183   Вызывает NewRow.ShouldAutoExpand(true)
186 Если (CategoryGroup)
188   Вызывает CategoryGroup->ToggleExpansion(true)
```

<a id="sym-70625"></a>

## FIKRetargetOpBaseSettingsCustomization::AddBaseOpProperties

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetOpDetails.cpp, строка 192 · function

```
void FIKRetargetOpBaseSettingsCustomization::AddBaseOpProperties(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & ChildBuilder)
```

AST · строки 192–214

```
196 Объявляет — UScriptStruct* OpBaseStructType = FIKRetargetOpSettingsBase::StaticStruct();
198 Цикл — for (TFieldIterator<FProperty> It(OpBaseStructType); It; ++It)
200   Объявляет — FProperty* BaseProp = *It;
203   Если (BaseProp->GetFName() == GET_MEMBER_NAME_CHECKED(FIKRetargetOpSettingsBase, bEnabled))
205     Переходит к следующей итерации — continue;
208   Объявляет — TSharedPtr<IPropertyHandle> BasePropHandle = StructPropertyHandle->GetChildHandle(BaseProp->GetFName());
209   Если (BasePropHandle.IsValid())
211     Вызывает AddPropertyToGroup(BasePropHandle.ToSharedRef(), ChildBuilder)
```

<a id="sym-70626"></a>

## FChainsFKOpCustomization::CustomizeChildren

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetOpDetails.cpp, строка 216 · function

```
void FChainsFKOpCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 216–255

```
221 Если (!LoadAndValidateStructToCustomize(StructPropertyHandle, StructCustomizationUtils))
223   Завершает вызов без значения
227 Объявляет — TSharedPtr<IPropertyHandle> IKRigHandle = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FIKRetargetFKChainsOpSettings, IKRigAsset));
228 Вызывает ChildBuilder.AddProperty(IKRigHandle.ToSharedRef())
231 Объявляет — FChainMapListConfig ChainListConfig;
232 Записывает в ChainListConfig.OpWithChainSettings значение OpName
233 Записывает в ChainListConfig.OpWithChainMapping значение OpName
234 Записывает в ChainListConfig.Controller значение AssetController
235 Записывает в ChainListConfig.bEnableGoalColumn значение false
236 Записывает в ChainListConfig.bEnableChainMapping значение true
237 Объявляет — const FName SettingsPropertyName = GET_MEMBER_NAME_CHECKED(URetargetFKChainSettingsWrapper, Settings);
238 Объявляет — const TArray<FName> HiddenSettings = {GET_MEMBER_NAME_CHECKED(FRetargetFKChainSettings, TargetChainName)};
239 Записывает в ChainListConfig.ChainSettingsGetterFunc значение TMakeChainSettingsGetter<FRetargetFKChainSettings,URetargetFKChainSettingsWrapper>(OpName, SettingsPropertyName, HiddenSettings)
243 Объявляет — const FText ChainMapRowName = FText::FromString("Chain Map");
244 Операция — ChildBuilder.AddCustomRow(ChainMapRowName) .WholeRowContent() [ SNew(SIKRetargetChainMapList).InChainMapListConfig(ChainListConfig) ]
251 Вызывает AddChildPropertiesInCategory(StructPropertyHandle, ChildBuilder, FName("Debug"))
254 Вызывает AddBaseOpProperties(StructPropertyHandle, ChildBuilder)
```

<a id="sym-70627"></a>

## FRunIKRigOpCustomization::CustomizeChildren

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetOpDetails.cpp, строка 257 · function

```
void FRunIKRigOpCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 257–301

```
262 Если (!LoadAndValidateStructToCustomize(StructPropertyHandle, StructCustomizationUtils))
264   Завершает вызов без значения
268 Объявляет — TSharedPtr<IPropertyHandle> IKRigHandle = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FIKRetargetFKChainsOpSettings, IKRigAsset));
269 Вызывает ChildBuilder.AddProperty(IKRigHandle.ToSharedRef())
272 Объявляет — FChainMapFilterOptions ShowOnlyIKFilter;
273 Записывает в ShowOnlyIKFilter.bNeverShowChainsWithoutIK значение true
276 Объявляет — FChainMapListConfig ChainListConfig;
277 Записывает в ChainListConfig.OpWithChainSettings значение OpName
278 Записывает в ChainListConfig.OpWithChainMapping значение OpName
279 Записывает в ChainListConfig.Controller значение AssetController
280 Записывает в ChainListConfig.bEnableGoalColumn значение true
281 Записывает в ChainListConfig.bEnableChainMapping значение true
282 Записывает в ChainListConfig.Filter значение ShowOnlyIKFilter
283 Объявляет — const FName SettingsPropertyName = GET_MEMBER_NAME_CHECKED(URunIKRigSettingsWrapper, Settings);
284 Объявляет — const TArray<FName> HiddenSettings = {GET_MEMBER_NAME_CHECKED(FIKRetargetRunIKRigChainSettings, TargetChainName)};
285 Записывает в ChainListConfig.ChainSettingsGetterFunc значение TMakeChainSettingsGetter<FIKRetargetRunIKRigChainSettings,URunIKRigSettingsWrapper>(OpName, SettingsPropertyName, HiddenSettings)
289 Объявляет — FText ChainMapRowName = FText::FromString("Chain Map");
290 Операция — ChildBuilder.AddCustomRow(ChainMapRowName) .WholeRowContent() [ SNew(SIKRetargetChainMapList).InChainMapListConfig(ChainListConfig) ]
297 Вызывает AddChildPropertiesInCategory(StructPropertyHandle, ChildBuilder, FName("Debug"))
300 Вызывает AddBaseOpProperties(StructPropertyHandle, ChildBuilder)
```

<a id="sym-70628"></a>

## FIKChainOpCustomization::CustomizeChildren

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetOpDetails.cpp, строка 303 · function

```
void FIKChainOpCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 303–343

```
308 Если (!LoadAndValidateStructToCustomize(StructPropertyHandle, StructCustomizationUtils))
310   Завершает вызов без значения
314 Объявляет — FChainMapFilterOptions ShowOnlyIKFilter;
315 Записывает в ShowOnlyIKFilter.bNeverShowChainsWithoutIK значение true
318 Объявляет — FChainMapListConfig ChainListConfig;
319 Записывает в ChainListConfig.OpWithChainSettings значение OpName
320 Записывает в ChainListConfig.OpWithChainMapping значение AssetController->GetParentOpByName(OpName)
321 Записывает в ChainListConfig.Controller значение AssetController
322 Записывает в ChainListConfig.bEnableGoalColumn значение true
323 Записывает в ChainListConfig.bEnableChainMapping значение false
324 Записывает в ChainListConfig.Filter значение ShowOnlyIKFilter
325 Объявляет — const FName SettingsPropertyName = GET_MEMBER_NAME_CHECKED(URetargetIKChainSettingsWrapper, Settings);
326 Объявляет — const TArray<FName> HiddenSettings = {GET_MEMBER_NAME_CHECKED(FRetargetIKChainSettings, TargetChainName)};
327 Записывает в ChainListConfig.ChainSettingsGetterFunc значение TMakeChainSettingsGetter<FRetargetIKChainSettings,URetargetIKChainSettingsWrapper>(OpName, SettingsPropertyName, HiddenSettings)
331 Объявляет — FText ChainMapRowName = FText::FromString("Chain Map");
332 Операция — ChildBuilder.AddCustomRow(ChainMapRowName) .WholeRowContent() [ SNew(SIKRetargetChainMapList).InChainMapListConfig(ChainListConfig) ]
339 Вызывает AddChildPropertiesInCategory(StructPropertyHandle, ChildBuilder, FName("Debug"))
342 Вызывает AddBaseOpProperties(StructPropertyHandle, ChildBuilder)
```

<a id="sym-70629"></a>

## FStrideWarpOpCustomization::CustomizeChildren

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetOpDetails.cpp, строка 345 · function

```
void FStrideWarpOpCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 345–383

```
350 Если (!LoadAndValidateStructToCustomize(StructPropertyHandle, StructCustomizationUtils))
352   Завершает вызов без значения
356 Объявляет — FChainMapFilterOptions ShowOnlyIKFilter;
357 Записывает в ShowOnlyIKFilter.bNeverShowChainsWithoutIK значение true
360 Объявляет — FChainMapListConfig ChainListConfig;
361 Записывает в ChainListConfig.OpWithChainSettings значение OpName
362 Записывает в ChainListConfig.OpWithChainMapping значение AssetController->GetParentOpByName(OpName)
363 Записывает в ChainListConfig.Controller значение AssetController
364 Записывает в ChainListConfig.bEnableGoalColumn значение true
365 Записывает в ChainListConfig.bEnableChainMapping значение false
366 Записывает в ChainListConfig.Filter значение ShowOnlyIKFilter
367 Объявляет — const FName SettingsPropertyName = GET_MEMBER_NAME_CHECKED(URetargetStrideWarpSettingsWrapper, Settings);
368 Объявляет — const TArray<FName> HiddenSettings = {GET_MEMBER_NAME_CHECKED(FRetargetStrideWarpChainSettings, TargetChainName)};
369 Записывает в ChainListConfig.ChainSettingsGetterFunc значение TMakeChainSettingsGetter<FRetargetStrideWarpChainSettings,URetargetStrideWarpSettingsWrapper>(OpName, SettingsPropertyName, HiddenSettings)
373 Объявляет — FText ChainMapRowName = FText::FromString("Chain Map");
374 Операция — ChildBuilder.AddCustomRow(ChainMapRowName) .WholeRowContent() [ SNew(SIKRetargetChainMapList).InChainMapListConfig(ChainListConfig) ]
380 Вызывает AddChildPropertiesInCategory(StructPropertyHandle, ChildBuilder, FName("Op Settings"))
381 Вызывает AddChildPropertiesInCategory(StructPropertyHandle, ChildBuilder, FName("Debug"))
382 Вызывает AddBaseOpProperties(StructPropertyHandle, ChildBuilder)
```

<a id="sym-70630"></a>

## FSpeedPlantOpCustomization::CustomizeChildren

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetOpDetails.cpp, строка 385 · function

```
void FSpeedPlantOpCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 385–422

```
390 Если (!LoadAndValidateStructToCustomize(StructPropertyHandle, StructCustomizationUtils))
392   Завершает вызов без значения
396 Объявляет — FChainMapFilterOptions ShowOnlyIKFilter;
397 Записывает в ShowOnlyIKFilter.bNeverShowChainsWithoutIK значение true
400 Объявляет — FChainMapListConfig ChainListConfig;
401 Записывает в ChainListConfig.OpWithChainSettings значение OpName
402 Записывает в ChainListConfig.OpWithChainMapping значение AssetController->GetParentOpByName(OpName)
403 Записывает в ChainListConfig.Controller значение AssetController
404 Записывает в ChainListConfig.bEnableGoalColumn значение true
405 Записывает в ChainListConfig.bEnableChainMapping значение false
406 Записывает в ChainListConfig.Filter значение ShowOnlyIKFilter
407 Объявляет — const FName SettingsPropertyName = GET_MEMBER_NAME_CHECKED(URetargetSpeedPlantSettingsWrapper, Settings);
408 Объявляет — const TArray<FName> HiddenSettings = {GET_MEMBER_NAME_CHECKED(FRetargetSpeedPlantingSettings, TargetChainName)};
409 Записывает в ChainListConfig.ChainSettingsGetterFunc значение TMakeChainSettingsGetter<FRetargetSpeedPlantingSettings,URetargetSpeedPlantSettingsWrapper>(OpName, SettingsPropertyName, HiddenSettings)
413 Объявляет — FText ChainMapRowName = FText::FromString("Chain Map");
414 Операция — ChildBuilder.AddCustomRow(ChainMapRowName) .WholeRowContent() [ SNew(SIKRetargetChainMapList).InChainMapListConfig(ChainListConfig) ]
420 Вызывает AddChildPropertiesInCategory(StructPropertyHandle, ChildBuilder, FName("Op Settings"))
421 Вызывает AddBaseOpProperties(StructPropertyHandle, ChildBuilder)
```

<a id="sym-70631"></a>

## FPoleVectorOpCustomization::CustomizeChildren

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetOpDetails.cpp, строка 424 · function

```
void FPoleVectorOpCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 424–460

```
429 Если (!LoadAndValidateStructToCustomize(StructPropertyHandle, StructCustomizationUtils))
431   Завершает вызов без значения
435 Объявляет — TSharedPtr<IPropertyHandle> IKRigHandle = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FIKRetargetAlignPoleVectorOpSettings, IKRigAsset));
436 Вызывает ChildBuilder.AddProperty(IKRigHandle.ToSharedRef())
439 Объявляет — FChainMapListConfig ChainListConfig;
440 Записывает в ChainListConfig.OpWithChainSettings значение OpName
441 Записывает в ChainListConfig.OpWithChainMapping значение OpName
442 Записывает в ChainListConfig.Controller значение AssetController
443 Записывает в ChainListConfig.bEnableGoalColumn значение true
444 Записывает в ChainListConfig.bEnableChainMapping значение false
445 Объявляет — const FName SettingsPropertyName = GET_MEMBER_NAME_CHECKED(UPoleVectorSettingsWrapper, Settings);
446 Объявляет — const TArray<FName> HiddenSettings = {GET_MEMBER_NAME_CHECKED(FRetargetPoleVectorSettings, TargetChainName)};
447 Записывает в ChainListConfig.ChainSettingsGetterFunc значение TMakeChainSettingsGetter<FRetargetPoleVectorSettings,UPoleVectorSettingsWrapper>(OpName, SettingsPropertyName, HiddenSettings)
451 Объявляет — FText ChainMapRowName = FText::FromString("Chain Map");
452 Операция — ChildBuilder.AddCustomRow(ChainMapRowName) .WholeRowContent() [ SNew(SIKRetargetChainMapList).InChainMapListConfig(ChainListConfig) ]
458 Вызывает AddChildPropertiesInCategory(StructPropertyHandle, ChildBuilder, FName("Op Settings"))
459 Вызывает AddBaseOpProperties(StructPropertyHandle, ChildBuilder)
```

<a id="sym-70632"></a>

## FAdditivePoseOpCustomization::CustomizeChildren

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetOpDetails.cpp, строка 462 · function

```
void FAdditivePoseOpCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 462–516

```
467 Если (!LoadAndValidateStructToCustomize(StructPropertyHandle, StructCustomizationUtils))
469   Завершает вызов без значения
473 Записывает в PoseToApplyProperty значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FIKRetargetAdditivePoseOpSettings, PoseToApply))
475 Вызывает UpdatePoseNameOptions()
478 Операция — ChildBuilder.AddCustomRow(LOCTEXT("CurrentPoseLabel", "Pose To Apply")) .NameContent() [ PoseToApplyProperty->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(200) [ SNew(SComboBox<TSharedPtr<FName>>) .OptionsSource(&PoseNameOptions) .InitiallySelectedItem(CurrentPoseOption) .OnGenerateWidget_Lambda([](TSharedPtr<FName> InItem) { return SNew(STextBlock).Text(FText::FromName(*InItem)); }) .OnSelectionChanged_Lambda([this](TSharedPtr<FName> NewSelection, ESelectInfo::Type) { if (NewSelection.IsValid()) { PoseToApplyProperty->SetValue(*NewSelection); } }) [ SNew(STextBlock) .Text_Lambda([this]() { FName Value; PoseToApplyProperty->GetValue(Value); return FText::FromName(Value); }) ] ]
511 Объявляет — TSharedPtr<IPropertyHandle> AlphaProperty = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FIKRetargetAdditivePoseOpSettings, Alpha));
512 Вызывает ChildBuilder.AddProperty(AlphaProperty.ToSharedRef())
515 Вызывает AddBaseOpProperties(StructPropertyHandle, ChildBuilder)
```

<a id="sym-70633"></a>

## FAdditivePoseOpCustomization::CustomizeChildren::__anondede7dfc0102

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetOpDetails.cpp, строка 490 · function

```
FAdditivePoseOpCustomization::CustomizeChildren::__anondede7dfc0102(TSharedPtr<FName> InItem)
```

Лямбда AST · строки 490–492

```
489 Захват лямбды — []
491 Возвращает SNew(STextBlock).Text(FText::FromName(*InItem))
```

<a id="sym-70634"></a>

## FAdditivePoseOpCustomization::CustomizeChildren::__anondede7dfc0202

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetOpDetails.cpp, строка 494 · function

```
FAdditivePoseOpCustomization::CustomizeChildren::__anondede7dfc0202(TSharedPtr<FName> NewSelection, ESelectInfo::Type)
```

Лямбда AST · строки 494–499

```
493 Захват лямбды — [this]
495 Если (NewSelection.IsValid())
497   Вызывает PoseToApplyProperty->SetValue(*NewSelection)
```

<a id="sym-70635"></a>

## FAdditivePoseOpCustomization::CustomizeChildren::__anondede7dfc0302

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetOpDetails.cpp, строка 502 · function

```
FAdditivePoseOpCustomization::CustomizeChildren::__anondede7dfc0302()
```

Лямбда AST · строки 502–506

```
502 Захват лямбды — [this]
503 Объявляет — FName Value;
504 Вызывает PoseToApplyProperty->GetValue(Value)
505 Возвращает FText::FromName(Value)
```

<a id="sym-70636"></a>

## FAdditivePoseOpCustomization::UpdatePoseNameOptions

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetOpDetails.cpp, строка 518 · function

```
void FAdditivePoseOpCustomization::UpdatePoseNameOptions()
```

AST · строки 518–548

```
521 Объявляет — FName CurrentPoseName;
522 Вызывает PoseToApplyProperty->GetValue(CurrentPoseName)
525 Объявляет — const TMap<FName, FIKRetargetPose>& RetargetPoses = AssetController->GetRetargetPoses(ERetargetSourceOrTarget::Target);
526 Объявляет — TArray<FName> PoseNames;
527 Вызывает RetargetPoses.GetKeys(PoseNames)
530 Вызывает PoseNameOptions.Reset(PoseNames.Num())
533 Перебор — for (const FName& PoseName : PoseNames)
535   Объявляет — TSharedPtr<FName> PostNameOption = MakeShared<FName>(PoseName);
536   Если (PoseName == CurrentPoseName)
538     Записывает в CurrentPoseOption значение PostNameOption
540   Вызывает PoseNameOptions.Emplace(PostNameOption)
544 Если (!CurrentPoseOption.IsValid())
546   Записывает в CurrentPoseOption значение PoseNameOptions[0]
```

<a id="sym-70637"></a>

## FStretchChainOpCustomization::CustomizeChildren

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetOpDetails.cpp, строка 550 · function

```
void FStretchChainOpCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 550–586

```
555 Если (!LoadAndValidateStructToCustomize(StructPropertyHandle, StructCustomizationUtils))
557   Завершает вызов без значения
561 Объявляет — TSharedPtr<IPropertyHandle> IKRigHandle = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FIKRetargetStretchChainOpSettings, IKRigAsset));
562 Вызывает ChildBuilder.AddProperty(IKRigHandle.ToSharedRef())
565 Объявляет — FChainMapListConfig ChainListConfig;
566 Записывает в ChainListConfig.OpWithChainSettings значение OpName
567 Записывает в ChainListConfig.OpWithChainMapping значение OpName
568 Записывает в ChainListConfig.Controller значение AssetController
569 Записывает в ChainListConfig.bEnableGoalColumn значение true
570 Записывает в ChainListConfig.bEnableChainMapping значение true
571 Объявляет — const FName SettingsPropertyName = GET_MEMBER_NAME_CHECKED(UStretchChainSettingsWrapper, Settings);
572 Объявляет — const TArray<FName> HiddenSettings = {GET_MEMBER_NAME_CHECKED(FRetargetStretchChainSettings, TargetChainName)};
573 Записывает в ChainListConfig.ChainSettingsGetterFunc значение TMakeChainSettingsGetter<FRetargetStretchChainSettings,UStretchChainSettingsWrapper>(OpName, SettingsPropertyName, HiddenSettings)
577 Объявляет — FText ChainMapRowName = FText::FromString("Chain Map");
578 Операция — ChildBuilder.AddCustomRow(ChainMapRowName) .WholeRowContent() [ SNew(SIKRetargetChainMapList).InChainMapListConfig(ChainListConfig) ]
584 Вызывает AddChildPropertiesInCategory(StructPropertyHandle, ChildBuilder, FName("Op Settings"))
585 Вызывает AddBaseOpProperties(StructPropertyHandle, ChildBuilder)
```

<a id="sym-70638"></a>

## FFloorConstraintOpCustomization::CustomizeChildren

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetOpDetails.cpp, строка 588 · function

```
void FFloorConstraintOpCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 588–625

```
593 Если (!LoadAndValidateStructToCustomize(StructPropertyHandle, StructCustomizationUtils))
595   Завершает вызов без значения
599 Объявляет — FChainMapFilterOptions ShowOnlyIKFilter;
600 Записывает в ShowOnlyIKFilter.bNeverShowChainsWithoutIK значение true
603 Объявляет — FChainMapListConfig ChainListConfig;
604 Записывает в ChainListConfig.OpWithChainSettings значение OpName
605 Записывает в ChainListConfig.OpWithChainMapping значение AssetController->GetParentOpByName(OpName)
606 Записывает в ChainListConfig.Controller значение AssetController
607 Записывает в ChainListConfig.bEnableGoalColumn значение true
608 Записывает в ChainListConfig.bEnableChainMapping значение false
609 Записывает в ChainListConfig.Filter значение ShowOnlyIKFilter
610 Объявляет — const FName SettingsPropertyName = GET_MEMBER_NAME_CHECKED(UFloorConstraintSettingsWrapper, Settings);
611 Объявляет — const TArray<FName> HiddenSettings = {GET_MEMBER_NAME_CHECKED(FFloorConstraintChainSettings, TargetChainName)};
612 Записывает в ChainListConfig.ChainSettingsGetterFunc значение TMakeChainSettingsGetter<FFloorConstraintChainSettings,UFloorConstraintSettingsWrapper>(OpName, SettingsPropertyName, HiddenSettings)
616 Объявляет — FText ChainMapRowName = FText::FromString("Chain Map");
617 Операция — ChildBuilder.AddCustomRow(ChainMapRowName) .WholeRowContent() [ SNew(SIKRetargetChainMapList).InChainMapListConfig(ChainListConfig) ]
623 Вызывает AddChildPropertiesInCategory(StructPropertyHandle, ChildBuilder, FName("Op Settings"))
624 Вызывает AddBaseOpProperties(StructPropertyHandle, ChildBuilder)
```

<a id="sym-70639"></a>

## FBlendToSourceOpCustomization::CustomizeChildren

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetOpDetails.cpp, строка 627 · function

```
void FBlendToSourceOpCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 627–668

```
632 Если (!LoadAndValidateStructToCustomize(StructPropertyHandle, StructCustomizationUtils))
634   Завершает вызов без значения
638 Объявляет — FChainMapFilterOptions ShowOnlyIKFilter;
639 Записывает в ShowOnlyIKFilter.bNeverShowChainsWithoutIK значение true
642 Объявляет — FChainMapListConfig ChainListConfig;
643 Записывает в ChainListConfig.OpWithChainSettings значение OpName
644 Записывает в ChainListConfig.OpWithChainMapping значение AssetController->GetParentOpByName(OpName)
645 Записывает в ChainListConfig.Controller значение AssetController
646 Записывает в ChainListConfig.bEnableGoalColumn значение true
647 Записывает в ChainListConfig.bEnableChainMapping значение false
648 Записывает в ChainListConfig.Filter значение ShowOnlyIKFilter
649 Объявляет — const FName SettingsPropertyName = GET_MEMBER_NAME_CHECKED(UBlendToSourceSettingsWrapper, Settings);
650 Объявляет — const TArray<FName> HiddenSettings = {GET_MEMBER_NAME_CHECKED(FIKRetargetBlendToSourceChainSettings, TargetChainName)};
651 Записывает в ChainListConfig.ChainSettingsGetterFunc значение TMakeChainSettingsGetter<FIKRetargetBlendToSourceChainSettings,UBlendToSourceSettingsWrapper>(OpName, SettingsPropertyName, HiddenSettings)
655 Объявляет — FText ChainMapRowName = FText::FromString("Chain Map");
656 Операция — ChildBuilder.AddCustomRow(ChainMapRowName) .WholeRowContent() [ SNew(SIKRetargetChainMapList).InChainMapListConfig(ChainListConfig) ]
663 Вызывает AddChildPropertiesInCategory(StructPropertyHandle, ChildBuilder, FName("Op Settings"))
664 Вызывает AddChildPropertiesInCategory(StructPropertyHandle, ChildBuilder, FName("Debug"))
667 Вызывает AddBaseOpProperties(StructPropertyHandle, ChildBuilder)
```

<a id="sym-70640"></a>

## FOffsetGoalsOpCustomization::CustomizeChildren

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetOpDetails.cpp, строка 670 · function

```
void FOffsetGoalsOpCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 670–707

```
675 Если (!LoadAndValidateStructToCustomize(StructPropertyHandle, StructCustomizationUtils))
677   Завершает вызов без значения
681 Объявляет — FChainMapFilterOptions ShowOnlyIKFilter;
682 Записывает в ShowOnlyIKFilter.bNeverShowChainsWithoutIK значение true
685 Объявляет — FChainMapListConfig ChainListConfig;
686 Записывает в ChainListConfig.OpWithChainSettings значение OpName
687 Записывает в ChainListConfig.OpWithChainMapping значение AssetController->GetParentOpByName(OpName)
688 Записывает в ChainListConfig.Controller значение AssetController
689 Записывает в ChainListConfig.bEnableGoalColumn значение true
690 Записывает в ChainListConfig.bEnableChainMapping значение false
691 Записывает в ChainListConfig.Filter значение ShowOnlyIKFilter
692 Объявляет — const FName SettingsPropertyName = GET_MEMBER_NAME_CHECKED(UOffsetGoalsSettingsWrapper, Settings);
693 Объявляет — const TArray<FName> HiddenSettings = {GET_MEMBER_NAME_CHECKED(FIKRetargetOffsetGoalsChainSettings, TargetChainName)};
694 Записывает в ChainListConfig.ChainSettingsGetterFunc значение TMakeChainSettingsGetter<FIKRetargetOffsetGoalsChainSettings,UOffsetGoalsSettingsWrapper>(OpName, SettingsPropertyName, HiddenSettings)
698 Объявляет — FText ChainMapRowName = FText::FromString("Chain Map");
699 Операция — ChildBuilder.AddCustomRow(ChainMapRowName) .WholeRowContent() [ SNew(SIKRetargetChainMapList).InChainMapListConfig(ChainListConfig) ]
705 Вызывает AddChildPropertiesInCategory(StructPropertyHandle, ChildBuilder, FName("Op Settings"))
706 Вызывает AddBaseOpProperties(StructPropertyHandle, ChildBuilder)
```

<a id="sym-70641"></a>

## FScaleGoalsOpCustomization::CustomizeChildren

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetOpDetails.cpp, строка 709 · function

```
void FScaleGoalsOpCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 709–746

```
714 Если (!LoadAndValidateStructToCustomize(StructPropertyHandle, StructCustomizationUtils))
716   Завершает вызов без значения
720 Объявляет — FChainMapFilterOptions ShowOnlyIKFilter;
721 Записывает в ShowOnlyIKFilter.bNeverShowChainsWithoutIK значение true
724 Объявляет — FChainMapListConfig ChainListConfig;
725 Записывает в ChainListConfig.OpWithChainSettings значение OpName
726 Записывает в ChainListConfig.OpWithChainMapping значение AssetController->GetParentOpByName(OpName)
727 Записывает в ChainListConfig.Controller значение AssetController
728 Записывает в ChainListConfig.bEnableGoalColumn значение true
729 Записывает в ChainListConfig.bEnableChainMapping значение false
730 Записывает в ChainListConfig.Filter значение ShowOnlyIKFilter
731 Объявляет — const FName SettingsPropertyName = GET_MEMBER_NAME_CHECKED(UScaleGoalsSettingsWrapper, Settings);
732 Объявляет — const TArray<FName> HiddenSettings = {GET_MEMBER_NAME_CHECKED(FIKRetargetScaleGoalsChainSettings, TargetChainName)};
733 Записывает в ChainListConfig.ChainSettingsGetterFunc значение TMakeChainSettingsGetter<FIKRetargetScaleGoalsChainSettings,UScaleGoalsSettingsWrapper>(OpName, SettingsPropertyName, HiddenSettings)
737 Объявляет — FText ChainMapRowName = FText::FromString("Chain Map");
738 Операция — ChildBuilder.AddCustomRow(ChainMapRowName) .WholeRowContent() [ SNew(SIKRetargetChainMapList).InChainMapListConfig(ChainListConfig) ]
744 Вызывает AddChildPropertiesInCategory(StructPropertyHandle, ChildBuilder, FName("Op Settings"))
745 Вызывает AddBaseOpProperties(StructPropertyHandle, ChildBuilder)
```

<a id="sym-70642"></a>

## FIKRetargetOpStackTabSummoner::FIKRetargetOpStackTabSummoner

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetOpStackTabSummoner.cpp, строка 14 · function

```
FIKRetargetOpStackTabSummoner::FIKRetargetOpStackTabSummoner(const TSharedRef<FIKRetargetEditor> & InIKRetargetEditor)
```

AST · строки 14–25

```
15 Инициализирует — : FWorkflowTabFactory(TabID, InIKRetargetEditor) , RetargetEditor(InIKRetargetEditor)
18 Записывает в bIsSingleton значение true
20 Записывает в TabLabel значение LOCTEXT("IKRetargetOpStackTabLabel", "Op Stack")
21 Записывает в TabIcon значение FSlateIcon(FIKRigEditorStyle::Get().GetStyleSetName(), "IKRig.SolverStack")
23 Записывает в ViewMenuDescription значение LOCTEXT("IKRetargetOpStack_ViewMenu_Desc", "Retargeting Op Stack")
24 Записывает в ViewMenuTooltip значение LOCTEXT("IKRetargetOpStack_ViewMenu_ToolTip", "Show the Retargeting Op Stack Tab")
```

<a id="sym-70643"></a>

## FIKRetargetOpStackTabSummoner::CreateTabToolTipWidget

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetOpStackTabSummoner.cpp, строка 27 · function

```
TSharedPtr<SToolTip> FIKRetargetOpStackTabSummoner::CreateTabToolTipWidget(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 27–30

```
29 Возвращает IDocumentation::Get()->CreateToolTip(LOCTEXT("RetargetOpStackTooltip", "A stack of operations executed from top to bottom to transfer animation from the source to the target."), NULL, TEXT("Shared/Editors/Persona"), TEXT("RetargetOpStack_Window"))
```

<a id="sym-70644"></a>

## FIKRetargetOpStackTabSummoner::CreateTabBody

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetOpStackTabSummoner.cpp, строка 32 · function

```
TSharedRef<SWidget> FIKRetargetOpStackTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 32–35

```
34 Возвращает SNew(SRetargetOpStack, RetargetEditor.Pin()->GetController())
```

<a id="sym-70645"></a>

## FIKRetargetOutputLogTabSummoner::FIKRetargetOutputLogTabSummoner

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetOutputLogTabSummoner.cpp, строка 13 · function

```
FIKRetargetOutputLogTabSummoner::FIKRetargetOutputLogTabSummoner(const TSharedRef<FIKRetargetEditor> & InRetargetEditor)
```

AST · строки 13–25

```
15 Инициализирует — : FWorkflowTabFactory(TabID, InRetargetEditor), IKRetargetEditor(InRetargetEditor)
18 Записывает в bIsSingleton значение true
20 Записывает в TabLabel значение LOCTEXT("IKRetargetOutputLogTabLabel", "Retarget Output Log")
21 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "Kismet.Tabs.CompilerResults")
23 Записывает в ViewMenuDescription значение LOCTEXT("IKRetargetOutputLog_ViewMenu_Desc", "Retarget Output Log")
24 Записывает в ViewMenuTooltip значение LOCTEXT("IKRetargetOutputLog_ViewMenu_ToolTip", "Show the Retargeting Output Log Tab")
```

<a id="sym-70646"></a>

## FIKRetargetOutputLogTabSummoner::CreateTabToolTipWidget

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetOutputLogTabSummoner.cpp, строка 27 · function

```
TSharedPtr<SToolTip> FIKRetargetOutputLogTabSummoner::CreateTabToolTipWidget(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 27–30

```
29 Возвращает IDocumentation::Get()->CreateToolTip(LOCTEXT("IKRetargetOutputLogTooltip", "View warnings and errors while retargeting."), NULL, TEXT("Shared/Editors/Persona"), TEXT("IKRetargetOutputLog_Window"))
```

<a id="sym-70647"></a>

## FIKRetargetOutputLogTabSummoner::CreateTabBody

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetOutputLogTabSummoner.cpp, строка 32 · function

```
TSharedRef<SWidget> FIKRetargetOutputLogTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 32–43

```
35 Объявляет — const TSharedRef<FIKRetargetEditorController>& Controller = IKRetargetEditor.Pin()->GetController();
36 Объявляет — FIKRetargetProcessor* Processor = Controller->GetRetargetProcessor();
37 Вызывает Processor->Log.SetLogTarget(Controller->AssetController->GetAsset())
39 Объявляет — const FName LogName = Processor->Log.GetLogTarget();
40 Объявляет — TSharedRef<SIKRigOutputLog> LogView = SNew(SIKRigOutputLog, LogName);
41 Вызывает Controller->SetOutputLogView(LogView)
42 Возвращает LogView
```

<a id="sym-70648"></a>

## FRetargetOverrideCustomization::CustomizeHeader

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetOverrideCustomization.cpp, строка 21 · function

```
void FRetargetOverrideCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 21–26

```
25 Пустое тело функции.
```

<a id="sym-70649"></a>

## FRetargetOverrideCustomization::CustomizeChildren

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetOverrideCustomization.cpp, строка 28 · function

```
void FRetargetOverrideCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> RetargetOverrideSetHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 28–269

```
37 Записывает в AssetController значение GetAssetController(CustomizationUtils)
38 Если (!AssetController.IsValid())
41   Объявляет — uint32 NumChildren;
42   Вызывает RetargetOverrideSetHandle->GetNumChildren(NumChildren)
43   Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
45     Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = RetargetOverrideSetHandle->GetChildHandle(ChildIndex);
46     Если (!ChildHandle.IsValid())
48       Переходит к следующей итерации — continue;
51     Объявляет — const FProperty* Property = ChildHandle->GetProperty();
52     Если (!Property)
54       Переходит к следующей итерации — continue;
57     Объявляет — FString Category = Property->GetMetaData(TEXT("Category"));
58     Если (Category.Equals(TEXT("Deprecated")))
60       Переходит к следующей итерации — continue;
63     Вызывает ChildBuilder.AddProperty(ChildHandle.ToSharedRef())
67   Завершает вызов без значения
71 Объявляет — FRetargetOverrideSet* SetPtr = nullptr;
72 Объявляет — void* RawData = nullptr;
73 Если (RetargetOverrideSetHandle->GetValueData(RawData) == FPropertyAccess::Success)
75   Записывает в SetPtr значение static_cast<FRetargetOverrideSet*>(RawData)
77 Объявляет — const FName SetName = AssetController->GetOverrideSetName(SetPtr);
78 Если (!ensure(SetName != NAME_None))
80   Завершает вызов без значения
84 Объявляет — TSharedPtr<IPropertyHandle> OpOverridesArrayHandle = RetargetOverrideSetHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FRetargetOverrideSet, OpOverrides));
85 Если (!OpOverridesArrayHandle.IsValid())
87   Завершает вызов без значения
91 Объявляет — uint32 NumOpOverrides = 0;
92 Вызывает OpOverridesArrayHandle->GetNumChildren(NumOpOverrides)
95 Объявляет — TWeakObjectPtr<UIKRetargeterController> LocalController = AssetController;
98 Цикл — for (uint32 OpIdx = 0; OpIdx < NumOpOverrides; ++OpIdx)
100   Объявляет — TSharedPtr<IPropertyHandle> OpOverridesHandle = OpOverridesArrayHandle->GetChildHandle(OpIdx);
103   Объявляет — const UScriptStruct* OpSettingsType = GetSettingsStruct(OpOverridesHandle);
104   Если (!ensure(OpSettingsType))
106     Переходит к следующей итерации — continue;
110   Объявляет — TSharedPtr<IPropertyHandle> OpNameHandle = OpOverridesHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FRetargetOpOverrides, OpName));
111   Если (!ensure(OpNameHandle.IsValid()))
113     Переходит к следующей итерации — continue;
115   Объявляет — FName OpName;
116   Вызывает OpNameHandle->GetValue(OpName)
119   Объявляет — TSharedPtr<FStructOnScope> OpSettingsScopedStruct = GetCachedScopedStruct(OpName, OpSettingsType);
120   Если (!ensure(OpSettingsScopedStruct.IsValid()))
122     Переходит к следующей итерации — continue;
126   Объявляет — IDetailGroup& OpGroup = ChildBuilder.AddGroup(OpName, FText::FromName(OpName));
129   Объявляет — TSharedPtr<IPropertyHandle> OverridesArrayHandle = OpOverridesHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FRetargetOpOverrides, PropertyOverrides));
130   Объявляет — uint32 NumOverrides = 0;
131   Вызывает OverridesArrayHandle->GetNumChildren(NumOverrides)
135   Цикл — for (uint32 OverrideIndex = 0; OverrideIndex < NumOverrides; ++OverrideIndex)
137     Объявляет — FString PropertyPath;
138     Вызывает GetOverridePropertyPath(OpOverridesHandle, OverrideIndex, PropertyPath)
139     Объявляет — TSharedPtr<IPropertyHandle> ValueHandle = GetOverrideValueHandle(OpOverridesHandle, OverrideIndex);
140     Вызывает CopyStoredValueToScopedStruct(OpSettingsScopedStruct, OpSettingsType, PropertyPath, ValueHandle)
144   Объявляет — IDetailPropertyRow* ExternalRoot = ChildBuilder.AddExternalStructure(OpSettingsScopedStruct.ToSharedRef());
145   Если (!ensure(ExternalRoot))
147     Переходит к следующей итерации — continue;
151   Вызывает ExternalRoot->Visibility(EVisibility::Hidden)
154   Объявляет — TMap<FString, TArray<int32>> PropertyGroups = MapOverridesToGroups(OpOverridesHandle);
156   Перебор — for (TTuple<FString, TArray<int>>& Group : PropertyGroups)
158     Объявляет — const FString& GroupName = Group.Key;
159     Объявляет — const TArray<int32>& OverrideIndices = Group.Value;
165     Объявляет — FText GroupDisplayLabel = FText::FromString(GroupName);
167     Объявляет — int32 BracketOpen = INDEX_NONE;
168     Объявляет — int32 BracketClose = INDEX_NONE;
169     Если (GroupName.FindLastChar(TEXT('['), BracketOpen) && GroupName.FindLastChar(TEXT(']'), BracketClose) && BracketClose > BracketOpen + 1)
173       Объявляет — const FString ArrayName = GroupName.Left(BracketOpen);
174       Объявляет — const FString IndexStr = GroupName.Mid(BracketOpen + 1, BracketClose - BracketOpen - 1);
175       Объявляет — int32 ElementIndex = INDEX_NONE;
176       Если (LexTryParseString(ElementIndex, *IndexStr) && ElementIndex >= 0)
178         Если (FArrayProperty* ArrayProp = FindFProperty<FArrayProperty>(OpSettingsType, FName(*ArrayName)))
180           Объявляет — const FString TitleMeta = ArrayProp->GetMetaData(TEXT("TitleProperty"));
181           Объявляет — FStructProperty* InnerStructProp = !TitleMeta.IsEmpty() ? CastField<FStructProperty>(ArrayProp->Inner) : nullptr;
182           Если (InnerStructProp && LocalController.IsValid())
184             Если (const FIKRetargetOpBase* Op = LocalController->GetRetargetOpByName(OpName))
186               Если (const uint8* OpSettingsData = reinterpret_cast<const uint8*>(Op->GetSettingsConst()))
188                 Объявляет — FScriptArrayHelper ArrayHelper(ArrayProp, ArrayProp->ContainerPtrToValuePtr<void>(OpSettingsData));
189                 Если (ElementIndex < ArrayHelper.Num())
191                   Если (FProperty* TitleProp = FindFProperty<FProperty>(InnerStructProp->Struct, FName(*TitleMeta)))
193                     Объявляет — FString Exported;
194                     Вызывает TitleProp->ExportTextItem_Direct( Exported, TitleProp->ContainerPtrToValuePtr<void>(ArrayHelper.GetRawPtr(ElementIndex)), nullptr, nullptr, PPF_None)
198                     Если (!Exported.IsEmpty() && Exported != TEXT("None"))
200                       Записывает в GroupDisplayLabel значение FText::FromString(Exported)
213     Объявляет — IDetailGroup& PropertyGroup = OpGroup.AddGroup(FName(GroupName), GroupDisplayLabel);
216     Перебор — for (int32 OverrideIndex : OverrideIndices)
219       Объявляет — FString PropertyPath;
220       Вызывает GetOverridePropertyPath(OpOverridesHandle, OverrideIndex, PropertyPath)
223       Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = ResolveHandleFromPath(ExternalRoot->GetPropertyHandle(), PropertyPath);
224       Если (!ensure(PropertyHandle.IsValid()))
226         Переходит к следующей итерации — continue;
230       Объявляет — auto PreChangeAction = [LocalController]() { if (LocalController.IsValid()) { if (UIKRetargeter* Asset = LocalController->GetAsset()) { Asset->Modify(); } } };
242       Объявляет — auto PostChangeAction = [LocalController, SetName, OpName, PropertyPath, OpSettingsScopedStruct]() { if (LocalController.IsValid()) { constexpr bool bShouldTransact = false; LocalController->UpdateOverrideValue( SetName, OpName, PropertyPath, *OpSettingsScopedStruct.Get(), bShouldTransact); } };
257       Вызывает PropertyHandle->SetOnPropertyValuePreChange(FSimpleDelegate::CreateLambda(PreChangeAction))
258       Вызывает PropertyHandle->SetOnChildPropertyValuePreChange(FSimpleDelegate::CreateLambda(PreChangeAction))
261       Вызывает PropertyHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateLambda(PostChangeAction))
262       Вызывает PropertyHandle->SetOnChildPropertyValueChanged(FSimpleDelegate::CreateLambda(PostChangeAction))
265       Вызывает AddRowForPropertyOverride(PropertyHandle, PropertyGroup, SetName, OpName, PropertyPath)
```

<a id="sym-70650"></a>

## FRetargetOverrideCustomization::CustomizeChildren::__anonda8855500102

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetOverrideCustomization.cpp, строка 231 · function

```
FRetargetOverrideCustomization::CustomizeChildren::__anonda8855500102()
```

Лямбда AST · строки 231–239

```
230 Захват лямбды — [LocalController]
232 Если (LocalController.IsValid())
234   Если (UIKRetargeter* Asset = LocalController->GetAsset())
236     Вызывает Asset->Modify()
```

<a id="sym-70651"></a>

## FRetargetOverrideCustomization::CustomizeChildren::__anonda8855500202

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetOverrideCustomization.cpp, строка 243 · function

```
FRetargetOverrideCustomization::CustomizeChildren::__anonda8855500202()
```

Лямбда AST · строки 243–254

```
242 Захват лямбды — [LocalController, SetName, OpName, PropertyPath, OpSettingsScopedStruct]
244 Если (LocalController.IsValid())
246   Объявляет — constexpr bool bShouldTransact = false;
247   Вызывает LocalController->UpdateOverrideValue( SetName, OpName, PropertyPath, *OpSettingsScopedStruct.Get(), bShouldTransact)
```

<a id="sym-70652"></a>

## FRetargetOverrideCustomization::GetAssetController

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetOverrideCustomization.cpp, строка 271 · function

```
TObjectPtr<UIKRetargeterController> FRetargetOverrideCustomization::GetAssetController(const IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 271–299

```
274 Объявляет — TArray<TWeakObjectPtr<UObject>> SelectedObjects = CustomizationUtils.GetPropertyUtilities()->GetSelectedObjects();
275 Если (!ensure(!SelectedObjects.IsEmpty()))
277   Возвращает nullptr
280 Объявляет — UIKRigStructViewer* StructViewer = Cast<UIKRigStructViewer>(SelectedObjects[0].Get());
281 Если (!StructViewer)
283   Возвращает nullptr
286 Объявляет — UObject* StructOwner = StructViewer->GetStructOwner();
287 Если (!ensure(StructOwner))
289   Возвращает nullptr
292 Объявляет — UIKRetargeter* Retargeter = Cast<UIKRetargeter>(StructOwner);
293 Если (!ensure(Retargeter))
295   Возвращает nullptr
298 Возвращает UIKRetargeterController::GetController(Retargeter)
```

<a id="sym-70653"></a>

## FRetargetOverrideCustomization::AddRowForPropertyOverride

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetOverrideCustomization.cpp, строка 301 · function

```
void FRetargetOverrideCustomization::AddRowForPropertyOverride(TSharedPtr<IPropertyHandle> InPropertyHandle,IDetailGroup & InPropertyGroup,const FName & InOverrideSetName,const FName & InOpName,const FString & InPropertyPath)
```

AST · строки 301–410

```
310 Объявляет — IDetailPropertyRow& PropertyRow = InPropertyGroup.AddPropertyRow(InPropertyHandle.ToSharedRef());
311 Объявляет — TSharedPtr<SWidget> DefaultNameWidget;
312 Объявляет — TSharedPtr<SWidget> DefaultValueWidget;
313 Вызывает PropertyRow.GetDefaultWidgets(DefaultNameWidget, DefaultValueWidget)
316 Объявляет — TWeakObjectPtr<UIKRetargeterController> LocalController = AssetController;
318 Операция — PropertyRow.CustomWidget() .NameContent() [ DefaultNameWidget.ToSharedRef() ] .ValueContent() [ SNew(SBox) // wraps the default value widget so we can dynamically control its enabled state .IsEnabled_Lambda([LocalController, InOverrideSetName, InOpName, InPropertyPath]() { if (LocalController.IsValid()) { // enable the widget only if it does NOT have a binding return !LocalController->GetPropertyOverrideHasBinding(InOverrideSetName, InOpName, InPropertyPath); } return false; }) [ DefaultValueWidget.ToSharedRef() ] ] .ExtensionContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0.0f, 2.0f) [ SNew(SComboButton) .ComboButtonStyle(FAppStyle::Get(), "ComboButton") .OnGetMenuContent(this, &FRetargetOverrideCustomization::GetBindingMenuContent, InPropertyHandle, InOverrideSetName, InOpName, InPropertyPath) .HasDownArrow(true) .ContentPadding(FMargin(6.0f, 2.0f)) .ButtonContent() [ SNew(SHorizontalBox) .Clipping(EWidgetClipping::ClipToBounds) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(8.0f, 0.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text_Lambda([LocalController, InOverrideSetName, InOpName, InPropertyPath]() { if (!LocalController.IsValid()) { return FText::GetEmpty(); } const FName BoundCurve = LocalController->GetCurveBoundToPropertyOverride(InOverrideSetName, InOpName, InPropertyPath); if (!BoundCurve.IsNone()) { return FText::FromName(BoundCurve); } const FName BoundVariable = LocalController->GetVariableBoundToPropertyOverride(InOverrideSetName, InOpName, InPropertyPath); if (!BoundVariable.IsNone()) { return FText::FromName(BoundVariable); } return LOCTEXT("NotBoundLabel", "Not Bound"); }) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked_Lambda([LocalController, InOverrideSetName, InOpName, InPropertyPath]() { if (LocalController.IsValid()) { LocalController->RemovePropertyOverrideFromOp(InOverrideSetName, InOpName, InPropertyPath); } return FReply::Handled(); }) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Delete")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ]
```

<a id="sym-70654"></a>

## FRetargetOverrideCustomization::AddRowForPropertyOverride::__anonda8855500302

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetOverrideCustomization.cpp, строка 327 · function

```
FRetargetOverrideCustomization::AddRowForPropertyOverride::__anonda8855500302()
```

Лямбда AST · строки 327–334

```
326 Захват лямбды — [LocalController, InOverrideSetName, InOpName, InPropertyPath]
328 Если (LocalController.IsValid())
331   Возвращает !LocalController->GetPropertyOverrideHasBinding(InOverrideSetName, InOpName, InPropertyPath)
333 Возвращает false
```

<a id="sym-70655"></a>

## FRetargetOverrideCustomization::AddRowForPropertyOverride::__anonda8855500402

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetOverrideCustomization.cpp, строка 364 · function

```
FRetargetOverrideCustomization::AddRowForPropertyOverride::__anonda8855500402()
```

Лямбда AST · строки 364–383

```
363 Захват лямбды — [LocalController, InOverrideSetName, InOpName, InPropertyPath]
365 Если (!LocalController.IsValid())
367   Возвращает FText::GetEmpty()
370 Объявляет — const FName BoundCurve = LocalController->GetCurveBoundToPropertyOverride(InOverrideSetName, InOpName, InPropertyPath);
371 Если (!BoundCurve.IsNone())
373   Возвращает FText::FromName(BoundCurve)
376 Объявляет — const FName BoundVariable = LocalController->GetVariableBoundToPropertyOverride(InOverrideSetName, InOpName, InPropertyPath);
377 Если (!BoundVariable.IsNone())
379   Возвращает FText::FromName(BoundVariable)
382 Возвращает LOCTEXT("NotBoundLabel", "Not Bound")
```

<a id="sym-70656"></a>

## FRetargetOverrideCustomization::AddRowForPropertyOverride::__anonda8855500502

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetOverrideCustomization.cpp, строка 396 · function

```
FRetargetOverrideCustomization::AddRowForPropertyOverride::__anonda8855500502()
```

Лямбда AST · строки 396–402

```
395 Захват лямбды — [LocalController, InOverrideSetName, InOpName, InPropertyPath]
397 Если (LocalController.IsValid())
399   Вызывает LocalController->RemovePropertyOverrideFromOp(InOverrideSetName, InOpName, InPropertyPath)
401 Возвращает FReply::Handled()
```

<a id="sym-70657"></a>

## FRetargetOverrideCustomization::GetBindingMenuContent

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetOverrideCustomization.cpp, строка 412 · function

```
TSharedRef<SWidget> FRetargetOverrideCustomization::GetBindingMenuContent(TSharedPtr<IPropertyHandle> InPropertyHandle,FName InOverrideSetName,FName InOpName,FString InPropertyPath)
```

AST · строки 412–555

```
418 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
420 Объявляет — TWeakObjectPtr<UIKRetargeterController> LocalController = AssetController;
421 Если (!LocalController.IsValid())
423   Возвращает MenuBuilder.MakeWidget()
427 Вызывает MenuBuilder.BeginSection("UnbindSection", FText::FromString("Unbind"))
429 Вызывает MenuBuilder.AddMenuEntry( FText::FromString("None"), FText::FromString("Clear the current variable binding"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Cross"), FUIAction(FExecuteAction::CreateLambda([LocalController, InOverrideSetName, InOpName, InPropertyPath]() { if (LocalController.IsValid()) { LocalController->ClearPropertyOverrideBinding(InOverrideSetName, InOpName, InPropertyPath); } })) )
442 Вызывает MenuBuilder.EndSection()
445 Вызывает MenuBuilder.BeginSection("CurveSection", LOCTEXT("CurveBindHeaderLabel", "Bind to Curve"))
447 Объявляет — TSharedRef<SWidget> CurveEntryWidget = SNew(SBox) .Padding(FMargin(16.0f, 4.0f, 16.0f, 4.0f)) .MinDesiredWidth(150.0f) [ SNew(SEditableTextBox) .HintText(LOCTEXT("EnterCurveNameLabel", "Enter Curve Name...")) .IsEnabled_Lambda([LocalController, InOpName, InPropertyPath]() { if (!LocalController.IsValid()) { return false; } return LocalController->CanPropertyOverrideBindToCurve(InOpName, InPropertyPath); }) .Text_Lambda([LocalController, InOverrideSetName, InOpName, InPropertyPath]() { if (!LocalController.IsValid()) { return FText::FromString(""); } if (!LocalController->CanPropertyOverrideBindToCurve(InOpName, InPropertyPath)) { return LOCTEXT("CannotBindToCurveLabel", "Type incompatible with curves."); } return FText::FromName(LocalController->GetCurveBoundToPropertyOverride(InOverrideSetName, InOpName, InPropertyPath)); }) .OnTextCommitted_Lambda([LocalController, InOverrideSetName, InOpName, InPropertyPath](const FText& NewText, ETextCommit::Type CommitInfo) { if (CommitInfo == ETextCommit::OnEnter && LocalController.IsValid()) { FName CurveName = FName(*NewText.ToString()); LocalController->BindPropertyOverrideToCurve(CurveName, InOverrideSetName, InOpName, InPropertyPath); FSlateApplication::Get().DismissAllMenus(); } }) ];
485 Вызывает MenuBuilder.AddWidget(CurveEntryWidget, FText::GetEmpty(), false, false)
487 Вызывает MenuBuilder.EndSection()
490 Вызывает MenuBuilder.BeginSection("VariableSection", LOCTEXT("VariableBindHeaderLabel", "Bind to Variable"))
492 Объявляет — const FProperty* PropertyToBind = InPropertyHandle->GetProperty();
493 Объявляет — const FInstancedPropertyBag& VariablePropertyBag = AssetController->GetVariables().Bag;
494 Объявляет — const UPropertyBag* VariablePropertyBagStruct = VariablePropertyBag.GetPropertyBagStruct();
496 Если (VariablePropertyBagStruct)
498   Объявляет — int32 NumAddedProperties = 0;
499   Объявляет — const UEnum* PropertyTypeEnum = StaticEnum<EPropertyBagPropertyType>();
501   Перебор — for (const FPropertyBagPropertyDesc& VariablePropDesc : VariablePropertyBagStruct->GetPropertyDescs())
503     Если (!VariablePropDesc.CachedProperty)
505       Переходит к следующей итерации — continue;
507     Если (!AssetController->IsPropertyCompatibleForBinding(VariablePropDesc.CachedProperty, PropertyToBind))
509       Переходит к следующей итерации — continue;
512     Операция — NumAddedProperties++
514     Объявляет — const FName VariableName = VariablePropDesc.Name;
515     Объявляет — FString TypeString = PropertyTypeEnum->GetNameStringByValue((int64)VariablePropDesc.ValueType).ToLower();
516     Объявляет — FText ItemLabel = FText::Format( FText::FromString("{0} ({1})"), FText::FromName(VariableName), FText::FromString(TypeString) );
522     Вызывает MenuBuilder.AddMenuEntry( ItemLabel, FText::Format(LOCTEXT("BindToVariableTooltip", "Bind to variable: {0}"), FText::FromName(VariableName)), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([LocalController, VariableName, InOverrideSetName, InOpName, InPropertyPath]() { if (LocalController.IsValid()) { LocalController->BindPropertyOverrideToVariable(VariableName, InOverrideSetName, InOpName, InPropertyPath); } })) )
536   Если (NumAddedProperties == 0)
538     Вызывает MenuBuilder.AddWidget( SNew(SBox) .Padding(FMargin(16.0f, 4.0f)) [ SNew(STextBlock) .Text(LOCTEXT("NoCompatibleVariablesLabel", "No compatible variables found.")) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Font(IDetailLayoutBuilder::GetDetailFont()) ], FText::GetEmpty(), false, false )
552 Вызывает MenuBuilder.EndSection()
554 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-70658"></a>

## FRetargetOverrideCustomization::GetBindingMenuContent::__anonda8855500602

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetOverrideCustomization.cpp, строка 434 · function

```
FRetargetOverrideCustomization::GetBindingMenuContent::__anonda8855500602()
```

Лямбда AST · строки 434–439

```
433 Захват лямбды — [LocalController, InOverrideSetName, InOpName, InPropertyPath]
435 Если (LocalController.IsValid())
437   Вызывает LocalController->ClearPropertyOverrideBinding(InOverrideSetName, InOpName, InPropertyPath)
```

<a id="sym-70659"></a>

## FRetargetOverrideCustomization::GetBindingMenuContent::__anonda8855500702

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetOverrideCustomization.cpp, строка 454 · function

```
FRetargetOverrideCustomization::GetBindingMenuContent::__anonda8855500702()
```

Лямбда AST · строки 454–460

```
453 Захват лямбды — [LocalController, InOpName, InPropertyPath]
455 Если (!LocalController.IsValid())
457   Возвращает false
459 Возвращает LocalController->CanPropertyOverrideBindToCurve(InOpName, InPropertyPath)
```

<a id="sym-70660"></a>

## FRetargetOverrideCustomization::GetBindingMenuContent::__anonda8855500802

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetOverrideCustomization.cpp, строка 462 · function

```
FRetargetOverrideCustomization::GetBindingMenuContent::__anonda8855500802()
```

Лямбда AST · строки 462–473

```
461 Захват лямбды — [LocalController, InOverrideSetName, InOpName, InPropertyPath]
463 Если (!LocalController.IsValid())
465   Возвращает FText::FromString("")
468 Если (!LocalController->CanPropertyOverrideBindToCurve(InOpName, InPropertyPath))
470   Возвращает LOCTEXT("CannotBindToCurveLabel", "Type incompatible with curves.")
472 Возвращает FText::FromName(LocalController->GetCurveBoundToPropertyOverride(InOverrideSetName, InOpName, InPropertyPath))
```

<a id="sym-70661"></a>

## FRetargetOverrideCustomization::GetBindingMenuContent::__anonda8855500902

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetOverrideCustomization.cpp, строка 475 · function

```
FRetargetOverrideCustomization::GetBindingMenuContent::__anonda8855500902(const FText& NewText, ETextCommit::Type CommitInfo)
```

Лямбда AST · строки 475–482

```
474 Захват лямбды — [LocalController, InOverrideSetName, InOpName, InPropertyPath]
476 Если (CommitInfo == ETextCommit::OnEnter && LocalController.IsValid())
478   Объявляет — FName CurveName = FName(*NewText.ToString());
479   Вызывает LocalController->BindPropertyOverrideToCurve(CurveName, InOverrideSetName, InOpName, InPropertyPath)
480   Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-70662"></a>

## FRetargetOverrideCustomization::GetBindingMenuContent::__anonda8855500a02

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetOverrideCustomization.cpp, строка 527 · function

```
FRetargetOverrideCustomization::GetBindingMenuContent::__anonda8855500a02()
```

Лямбда AST · строки 527–532

```
526 Захват лямбды — [LocalController, VariableName, InOverrideSetName, InOpName, InPropertyPath]
528 Если (LocalController.IsValid())
530   Вызывает LocalController->BindPropertyOverrideToVariable(VariableName, InOverrideSetName, InOpName, InPropertyPath)
```

<a id="sym-70663"></a>

## FRetargetOverrideCustomization::MapOverridesToGroups

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetOverrideCustomization.cpp, строка 557 · function

```
TMap<FString,TArray<int32>> FRetargetOverrideCustomization::MapOverridesToGroups(const TSharedPtr<IPropertyHandle> & OpOverridesHandle) const
```

AST · строки 557–602

```
559 Объявляет — TMap<FString, TArray<int32>> GroupMap;
561 Если (!ensure(OpOverridesHandle.IsValid()))
563   Возвращает GroupMap
567 Объявляет — TSharedPtr<IPropertyHandle> OverridesArrayHandle = OpOverridesHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FRetargetOpOverrides, PropertyOverrides));
568 Если (!ensure(OverridesArrayHandle.IsValid()))
570   Возвращает GroupMap
574 Объявляет — uint32 NumOverrides = 0;
575 Вызывает OverridesArrayHandle->GetNumChildren(NumOverrides)
576 Цикл — for (uint32 OverrideIndex = 0; OverrideIndex < NumOverrides; ++OverrideIndex)
578   Объявляет — FString FullPath;
579   Вызывает GetOverridePropertyPath(OpOverridesHandle, OverrideIndex, FullPath)
581   Объявляет — FString GroupLabel;
582   Объявляет — FString RemainingPath;
586   Если (FullPath.Split(TEXT("]->"), &GroupLabel, &RemainingPath, ESearchCase::IgnoreCase, ESearchDir::FromEnd))
589     Обновляет GroupLabel операцией += с TEXT("]")
591   Иначе
594     Записывает в GroupLabel значение TEXT("Op Settings")
598   Вызывает GroupMap.FindOrAdd(GroupLabel).Add(static_cast<int32>(OverrideIndex))
601 Возвращает MoveTemp(GroupMap)
```

<a id="sym-70664"></a>

## FRetargetOverrideCustomization::GetOverridePropertyPath

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetOverrideCustomization.cpp, строка 604 · function

```
void FRetargetOverrideCustomization::GetOverridePropertyPath(const TSharedPtr<IPropertyHandle> & InOpOverridesHandle,const int32 InOverrideIndex,FString & OutPath) const
```

AST · строки 604–613

```
609 Объявляет — TSharedPtr<IPropertyHandle> OverridesArrayHandle = InOpOverridesHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FRetargetOpOverrides, PropertyOverrides));
610 Объявляет — TSharedPtr<IPropertyHandle> OverrideHandle = OverridesArrayHandle->GetChildHandle(InOverrideIndex);
611 Объявляет — TSharedPtr<IPropertyHandle> PathHandle = OverrideHandle->GetChildHandle(FRetargetOpPropertyOverride::GetPropertyPathName());
612 Вызывает PathHandle->GetValue(OutPath)
```

<a id="sym-70665"></a>

## FRetargetOverrideCustomization::GetOverrideValueHandle

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetOverrideCustomization.cpp, строка 615 · function

```
TSharedPtr<IPropertyHandle> FRetargetOverrideCustomization::GetOverrideValueHandle(const TSharedPtr<IPropertyHandle> & InOpOverridesHandle,const int32 InOverrideIndex) const
```

AST · строки 615–622

```
619 Объявляет — TSharedPtr<IPropertyHandle> OverridesArrayHandle = InOpOverridesHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FRetargetOpOverrides, PropertyOverrides));
620 Объявляет — TSharedPtr<IPropertyHandle> OverrideHandle = OverridesArrayHandle->GetChildHandle(InOverrideIndex);
621 Возвращает OverrideHandle->GetChildHandle(FRetargetOpPropertyOverride::GetValeAsStringName())
```

<a id="sym-70666"></a>

## FRetargetOverrideCustomization::GetCachedScopedStruct

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetOverrideCustomization.cpp, строка 624 · function

```
TSharedPtr<FStructOnScope> & FRetargetOverrideCustomization::GetCachedScopedStruct(const FName & InOpName,const UScriptStruct * OpSettingsType)
```

Границы Ctags · строки 624–635

```
626 Объявляет — TSharedPtr<FStructOnScope>& ScopedStruct = ScopedInstances.FindOrAdd(InOpName);
628 Если (!ScopedStruct.IsValid())
631   Записывает в ScopedStruct значение MakeShared<FStructOnScope>(OpSettingsType)
634 Возвращает ScopedStruct
```

<a id="sym-70667"></a>

## FRetargetOverrideCustomization::CopyStoredValueToScopedStruct

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetOverrideCustomization.cpp, строка 637 · function

```
bool FRetargetOverrideCustomization::CopyStoredValueToScopedStruct(const TSharedPtr<FStructOnScope> & InScopedStruct,const UScriptStruct * OpSettingsType,const FString & InPropertyPath,const TSharedPtr<IPropertyHandle> & InRawValueHandle)
```

AST · строки 637–666

```
643 Если (!ensure(InScopedStruct.IsValid()))
645   Возвращает false
648 Объявляет — TArray<FRetargetOpPropertyOverride::FPropertySegment> Segments;
649 Если (!ensure(FRetargetOpPropertyOverride::GetSegmentsFromProperyPath(InPropertyPath, OpSettingsType, Segments)))
651   Возвращает false
654 Объявляет — uint8* ValuePtr = FRetargetOpPropertyOverride::GetDataPointerFromPathSegments(InScopedStruct->GetStructMemory(), Segments, true);
655 Объявляет — FProperty* LeafProp = FRetargetOpPropertyOverride::GetLeafProperty(Segments);
656 Объявляет — FString CurrentValue;
657 Вызывает InRawValueHandle->GetValue(CurrentValue)
658 Если (!ensure(ValuePtr && LeafProp && !CurrentValue.IsEmpty()))
660   Возвращает false
663 Вызывает LeafProp->ImportText_Direct(*CurrentValue, ValuePtr, nullptr, PPF_None)
665 Возвращает true
```

<a id="sym-70668"></a>

## FRetargetOverrideCustomization::GetSettingsStruct

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetOverrideCustomization.cpp, строка 668 · function

```
const UScriptStruct * FRetargetOverrideCustomization::GetSettingsStruct(TSharedPtr<IPropertyHandle> & OpOverridesHandle) const
```

AST · строки 668–683

```
670 Объявляет — TSharedPtr<IPropertyHandle> SettingsHandle = OpOverridesHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FRetargetOpOverrides, ScriptStruct));
672 Объявляет — const UScriptStruct* SettingsStruct = nullptr;
673 Объявляет — void* StructData = nullptr;
674 Если (SettingsHandle->GetValueData(StructData) == FPropertyAccess::Success)
676   Если (TObjectPtr<UScriptStruct>* StructPtr = static_cast<TObjectPtr<UScriptStruct>*>(StructData))
678     Записывает в SettingsStruct значение StructPtr->Get()
682 Возвращает SettingsStruct
```

<a id="sym-70669"></a>

## FRetargetOverrideCustomization::ResolveHandleFromPath

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetOverrideCustomization.cpp, строка 685 · function

```
TSharedPtr<IPropertyHandle> FRetargetOverrideCustomization::ResolveHandleFromPath(TSharedPtr<IPropertyHandle> InRootHandle,const FString & InPath)
```

AST · строки 685–717

```
688 Если (!InRootHandle.IsValid() || InPath.IsEmpty())
690   Возвращает nullptr
694 Объявляет — TArray<FPropertyPathParser::FPropertyPathStep> Steps = FPropertyPathParser::ParsePath(InPath);
697 Объявляет — TSharedPtr<IPropertyHandle> CurrentHandle = InRootHandle;
698 Перебор — for (const FPropertyPathParser::FPropertyPathStep& Step : Steps)
701   Записывает в CurrentHandle значение CurrentHandle->GetChildHandle(*Step.PropertyName)
704   Если (CurrentHandle.IsValid() && Step.IsArray())
706     Записывает в CurrentHandle значение CurrentHandle->GetChildHandle(Step.ArrayIndex)
710   Если (!CurrentHandle.IsValid())
712     Возвращает nullptr
716 Возвращает CurrentHandle
```

<a id="sym-70670"></a>

## FIKRetargetOverridesTabSummoner::FIKRetargetOverridesTabSummoner

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetOverridesTabSummoner.cpp, строка 12 · function

```
FIKRetargetOverridesTabSummoner::FIKRetargetOverridesTabSummoner(const TSharedRef<FIKRetargetEditor> & InRetargetEditor)
```

AST · строки 12–24

```
14 Инициализирует — : FWorkflowTabFactory(TabID, InRetargetEditor), IKRetargetEditor(InRetargetEditor)
17 Записывает в bIsSingleton значение true
19 Записывает в TabLabel значение LOCTEXT("IKRetargetOverridesTabLabel", "Override Sets")
20 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "Kismet.Tabs.CompilerResults")
22 Записывает в ViewMenuDescription значение LOCTEXT("IKRetargetOverrides_ViewMenu_Desc", "Override Sets")
23 Записывает в ViewMenuTooltip значение LOCTEXT("IKRetargetOverrides_ViewMenu_ToolTip", "Show the Retargeting Overrides Tab")
```

<a id="sym-70671"></a>

## FIKRetargetOverridesTabSummoner::CreateTabToolTipWidget

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetOverridesTabSummoner.cpp, строка 26 · function

```
TSharedPtr<SToolTip> FIKRetargetOverridesTabSummoner::CreateTabToolTipWidget(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 26–29

```
28 Возвращает IDocumentation::Get()->CreateToolTip(LOCTEXT("IKRetargetOverridesTooltip", "Create and edit property override sets."), NULL, TEXT("Shared/Editors/Persona"), TEXT("IKRetargetProfiles_Window"))
```

<a id="sym-70672"></a>

## FIKRetargetOverridesTabSummoner::CreateTabBody

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetOverridesTabSummoner.cpp, строка 31 · function

```
TSharedRef<SWidget> FIKRetargetOverridesTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 31–34

```
33 Возвращает SNew(SIKRetargetOverrideManager, IKRetargetEditor.Pin()->GetController())
```

<a id="sym-70673"></a>

## FIKRetargetPoseExporter::Initialize

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetPoseExporter.cpp, строка 24 · function

```
void FIKRetargetPoseExporter::Initialize(TSharedPtr<FIKRetargetEditorController> InController)
```

Выполняет присваивание Controller из InController. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 24–27

```
26 Записывает в Controller значение InController
```

<a id="sym-70674"></a>

## FIKRetargetPoseExporter::HandleImportFromPoseAsset

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetPoseExporter.cpp, строка 29 · function

```
void FIKRetargetPoseExporter::HandleImportFromPoseAsset()
```

AST · строки 29–158

```
31 Объявляет — FIKRetargetEditorController* ControllerPtr = Controller.Pin().Get();
33 Вызывает ControllerPtr->SetRetargeterMode(ERetargeterOutputMode::EditRetargetPose)
35 Записывает в RetargetPoseToImport значение nullptr
36 Вызывает PosesInSelectedAsset.Empty()
37 Вызывает SelectedPose.Reset()
40 Объявляет — const FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
43 Объявляет — FAssetPickerConfig AssetPickerConfig;
44 Записывает в AssetPickerConfig.SelectionMode значение ESelectionMode::Single
45 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(UPoseAsset::StaticClass()->GetClassPathName())
46 Записывает в AssetPickerConfig.Filter.bRecursiveClasses значение true
47 Записывает в AssetPickerConfig.OnShouldFilterAsset значение FOnShouldFilterAsset::CreateSP(this, &FIKRetargetPoseExporter::OnShouldFilterPoseToImport)
48 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateSP(this, &FIKRetargetPoseExporter::OnPoseAssetSelected)
49 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::Column
50 Записывает в AssetPickerConfig.bAddFilterUI значение true
51 Записывает в AssetPickerConfig.bShowPathInColumnView значение true
52 Записывает в AssetPickerConfig.bShowTypeInColumnView значение true
53 Записывает в AssetPickerConfig.DefaultFilterMenuExpansion значение EAssetTypeCategories::Animation
54 Записывает в AssetPickerConfig.bAllowNullSelection значение false
57 Объявляет — UObject* PoseAssetDefaultObject = UPoseAsset::StaticClass()->GetDefaultObject();
58 Объявляет — FAssetRegistryTagsContextData TagsContext(PoseAssetDefaultObject, EAssetRegistryTagsCaller::Uncategorized);
59 Вызывает PoseAssetDefaultObject->GetAssetRegistryTags(TagsContext)
60 Объявляет — const FName ColumnToKeep = FName("Number of Frames");
61 Перебор — for (const TPair<FName, UObject::FAssetRegistryTag>& TagPair : TagsContext.Tags)
63   Если (TagPair.Key != ColumnToKeep)
65     Вызывает AssetPickerConfig.HiddenColumnNames.Add(TagPair.Key.ToString())
70 Вызывает AssetPickerConfig.HiddenColumnNames.Add(TEXT("Class"))
71 Вызывает AssetPickerConfig.HiddenColumnNames.Add(TEXT("HasVirtualizedData"))
72 Вызывает AssetPickerConfig.HiddenColumnNames.Add(TEXT("Disk Size"))
74 Записывает в ImportPoseWindow значение SNew(SWindow) .Title(LOCTEXT("ImportRetargetPose_Label", "Import Retarget Pose")) .ClientSize(FVector2D(500, 600)) .SupportsMinimize(false) .SupportsMaximize(false) [ SNew(SBorder) .BorderImage( FAppStyle::GetBrush("Menu.Background") ) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(4) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ] + SVerticalBox::Slot() .AutoHeight() .Padding(4) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Right) [ SNew(SComboBox<TSharedPtr<FName> >) // pose list combo .OptionsSource(&PosesInSelectedAsset) .OnGenerateWidget(this, &FIKRetargetPoseExporter::OnGeneratePoseComboWidget) .OnSelectionChanged(this, &FIKRetargetPoseExporter::OnSelectPoseFromPoseAsset) .OnComboBoxOpening(this, &FIKRetargetPoseExporter::RefreshPoseList) [ SNew(STextBlock).Text_Lambda([this]() { if (SelectedPose.IsValid()) { return FText::FromName(*SelectedPose.Get()); } return FText::FromString("No Pose Selected"); }) ] ] ] + SVerticalBox::Slot() .Padding(4) .AutoHeight() .HAlign(HAlign_Right) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(4) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "Button") .TextStyle( FAppStyle::Get(), "DialogButtonText" ) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Text(LOCTEXT("ImportNewRetargetPoseButtonLabel", "Import New Retarget Pose")) .OnClicked(this, &FIKRetargetPoseExporter::ImportPoseAsset) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "Button") .TextStyle( FAppStyle::Get(), "DialogButtonText" ) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Text(LOCTEXT("CancelButtonLabel", "Cancel")) .OnClicked_Lambda( [this]() { ImportPoseWindow->RequestDestroyWindow(); return FReply::Handled(); }) ] ] ] ]
156 Вызывает GEditor->EditorAddModalWindow(ImportPoseWindow.ToSharedRef())
157 Вызывает ImportPoseWindow.Reset()
```

<a id="sym-70675"></a>

## FIKRetargetPoseExporter::HandleImportFromPoseAsset::__anon062815470102

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetPoseExporter.cpp, строка 105 · function

```
FIKRetargetPoseExporter::HandleImportFromPoseAsset::__anon062815470102()
```

Лямбда AST · строки 105–112

```
104 Захват лямбды — [this]
106 Если (SelectedPose.IsValid())
108   Возвращает FText::FromName(*SelectedPose.Get())
111 Возвращает FText::FromString("No Pose Selected")
```

<a id="sym-70676"></a>

## FIKRetargetPoseExporter::HandleImportFromPoseAsset::__anon062815470202

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetPoseExporter.cpp, строка 147 · function

```
FIKRetargetPoseExporter::HandleImportFromPoseAsset::__anon062815470202()
```

Лямбда AST · строки 147–150

```
146 Захват лямбды — [this]
148 Вызывает ImportPoseWindow->RequestDestroyWindow()
149 Возвращает FReply::Handled()
```

<a id="sym-70677"></a>

## FIKRetargetPoseExporter::OnPoseAssetSelected

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetPoseExporter.cpp, строка 160 · function

```
void FIKRetargetPoseExporter::OnPoseAssetSelected(const FAssetData & SelectedAsset)
```

AST · строки 160–175

```
162 Записывает в RetargetPoseToImport значение SelectedAsset.ToSoftObjectPath()
164 Вызывает RefreshPoseList()
167 Если (PosesInSelectedAsset.IsEmpty())
169   Записывает в SelectedPose значение nullptr
171 Иначе
173   Записывает в SelectedPose значение PosesInSelectedAsset[0]
```

<a id="sym-70678"></a>

## FIKRetargetPoseExporter::OnGeneratePoseComboWidget

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetPoseExporter.cpp, строка 177 · function

```
TSharedRef<SWidget> FIKRetargetPoseExporter::OnGeneratePoseComboWidget(TSharedPtr<FName> Item) const
```

AST · строки 177–180

```
179 Возвращает SNew(STextBlock).Text(FText::FromName(*Item.Get()))
```

<a id="sym-70679"></a>

## FIKRetargetPoseExporter::OnSelectPoseFromPoseAsset

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetPoseExporter.cpp, строка 182 · function

```
void FIKRetargetPoseExporter::OnSelectPoseFromPoseAsset(TSharedPtr<FName> Item,ESelectInfo::Type SelectInfo)
```

AST · строки 182–188

```
184 Если (Item.IsValid())
186   Записывает в SelectedPose значение Item
```

<a id="sym-70680"></a>

## FIKRetargetPoseExporter::RefreshPoseList

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetPoseExporter.cpp, строка 190 · function

```
void FIKRetargetPoseExporter::RefreshPoseList()
```

AST · строки 190–205

```
193 Вызывает PosesInSelectedAsset.Empty()
194 Объявляет — const TObjectPtr<UPoseAsset> PoseAsset = Cast<UPoseAsset>(RetargetPoseToImport.TryLoad());
195 Если (!PoseAsset)
197   Завершает вызов без значения
201 Перебор — for (const FName& PoseName : PoseAsset->GetPoseFNames())
203   Вызывает PosesInSelectedAsset.Add(MakeShared<FName>(PoseName))
```

<a id="sym-70681"></a>

## FIKRetargetPoseExporter::ImportPoseAsset

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetPoseExporter.cpp, строка 207 · function

```
FReply FIKRetargetPoseExporter::ImportPoseAsset() const
```

AST · строки 207–315

```
210 Вызывает ImportPoseWindow->RequestDestroyWindow()
213 Если (RetargetPoseToImport.IsNull())
215   Объявляет — const FText Message = LOCTEXT("NoPoseToImport", "No pose asset specified. Import aborted.");
216   Вызывает NotifyUser(Message, SNotificationItem::CS_Fail)
217   Возвращает FReply::Handled()
221 Объявляет — const TObjectPtr<UPoseAsset> PoseAsset = Cast<UPoseAsset>(RetargetPoseToImport.TryLoad());
222 Если (!PoseAsset)
224   Объявляет — const FText Message = LOCTEXT("PoseLoadFailed", "Pose asset could not be loaded. Import aborted.");
225   Вызывает NotifyUser(Message, SNotificationItem::CS_Fail)
226   Возвращает FReply::Handled()
230 Если (!SelectedPose.IsValid())
232   Объявляет — const FText Message = LOCTEXT("PoseNotSelected", "No pose was specified to load. Import aborted.");
233   Вызывает NotifyUser(Message, SNotificationItem::CS_Fail)
234   Возвращает FReply::Handled()
238 Объявляет — const FName NameOfPoseToImport = *SelectedPose.Get();
239 Объявляет — const int32 IndexOfPoseToImport = PoseAsset->GetPoseIndexByName(NameOfPoseToImport);
240 Если (IndexOfPoseToImport == INDEX_NONE)
242   Объявляет — const FText Message = LOCTEXT("PoseNotInAsset", "Specified pose not found in the pose asset. Import aborted.");
243   Вызывает NotifyUser(Message, SNotificationItem::CS_Fail)
244   Возвращает FReply::Handled()
248 Объявляет — FIKRetargetEditorController* ControllerPtr = Controller.Pin().Get();
249 Объявляет — ERetargetSourceOrTarget SourceOrTarget = ControllerPtr->GetSourceOrTarget();
250 Объявляет — USkeletalMesh* Mesh = ControllerPtr->GetSkeletalMesh(SourceOrTarget);
251 Если (!Mesh)
253   Объявляет — const FText Message = LOCTEXT("ImportFailedNoMesh", "Skeletal Mesh not found. Import aborted.");
254   Вызывает NotifyUser(Message, SNotificationItem::CS_Fail)
255   Возвращает FReply::Handled()
259 Объявляет — const UIKRigDefinition* IKRig = ControllerPtr->AssetController->GetIKRig(SourceOrTarget);
260 Если (!IKRig)
262   Объявляет — const FText Message = LOCTEXT("ImportFailedNoIKRig", "IK Rig not found. Import aborted.");
263   Вызывает NotifyUser(Message, SNotificationItem::CS_Fail)
264   Возвращает FReply::Handled()
268 Объявляет — const FName PelvisBoneName = IKRig->GetPelvis();
271 Объявляет — TArray<FTransform> LocalBoneTransformFromPose;
272 Вызывает PoseAsset->GetFullPose(IndexOfPoseToImport, LocalBoneTransformFromPose)
275 Объявляет — const FName NewPoseName = ControllerPtr->AssetController->CreateRetargetPose(FName(PoseAsset->GetName()), SourceOrTarget);
276 Объявляет — FIKRetargetPose& NewPose = ControllerPtr->AssetController->GetRetargetPoses(SourceOrTarget)[NewPoseName];
280 Объявляет — FReferenceSkeleton& RefSkeleton = Mesh->GetRefSkeleton();
281 Объявляет — const TArray<FTransform>& RefPose = RefSkeleton.GetRefBonePose();
282 Цикл — for (int32 BoneIndex=0; BoneIndex<RefSkeleton.GetNum(); ++BoneIndex)
284   Объявляет — const FName BoneName = RefSkeleton.GetBoneName(BoneIndex);
285   Объявляет — const int32 PoseTrackIndex = PoseAsset->GetTrackIndexByName(BoneName);
286   Если (PoseTrackIndex == INDEX_NONE)
288     Переходит к следующей итерации — continue;
292   Если (BoneName == PelvisBoneName)
294     Объявляет — FTransform GlobalRefTransform = FAnimationRuntime::GetComponentSpaceTransform(RefSkeleton, RefPose, BoneIndex);
295     Объявляет — FTransform GlobalImportedTransform = PoseAsset->GetComponentSpaceTransform(BoneName, LocalBoneTransformFromPose);
296     Вызывает NewPose.SetRootTranslationDelta(GlobalImportedTransform.GetLocation() - GlobalRefTransform.GetLocation())
300   Объявляет — const FTransform& LocalRefTransform = RefPose[BoneIndex];
301   Объявляет — const FTransform& LocalImportedTransform = LocalBoneTransformFromPose[PoseTrackIndex];
302   Объявляет — const FQuat DeltaRotation = LocalRefTransform.GetRotation().Inverse() * LocalImportedTransform.GetRotation();
303   Объявляет — const double DeltaAngle = FMath::RadiansToDegrees(DeltaRotation.GetAngle());
304   Объявляет — constexpr double MinAngleThreshold = 0.05;
305   Если (DeltaAngle >= MinAngleThreshold)
307     Вызывает NewPose.SetDeltaRotationForBone(BoneName, DeltaRotation)
312 Вызывает ControllerPtr->RefreshAllViews()
314 Возвращает FReply::Unhandled()
```

<a id="sym-70682"></a>

## FIKRetargetPoseExporter::OnShouldFilterPoseToImport

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetPoseExporter.cpp, строка 317 · function

```
bool FIKRetargetPoseExporter::OnShouldFilterPoseToImport(const FAssetData & AssetData) const
```

AST · строки 317–333

```
320 Если (!AssetData.IsInstanceOf(UPoseAsset::StaticClass()))
322   Возвращает true
326 Объявляет — const USkeleton* DesiredSkeleton = Controller.Pin()->GetSkeleton(Controller.Pin()->GetSourceOrTarget());
327 Если (!DesiredSkeleton)
329   Возвращает true
332 Возвращает !DesiredSkeleton->IsCompatibleForEditor(AssetData)
```

<a id="sym-70683"></a>

## FIKRetargetPoseExporter::HandleImportFromSequenceAsset

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetPoseExporter.cpp, строка 335 · function

```
void FIKRetargetPoseExporter::HandleImportFromSequenceAsset()
```

AST · строки 335–502

```
337 Объявляет — FIKRetargetEditorController* ControllerPtr = Controller.Pin().Get();
339 Вызывает ControllerPtr->SetRetargeterMode(ERetargeterOutputMode::EditRetargetPose)
341 Записывает в SequenceToImportAsPose значение nullptr
344 Объявляет — const FString DefaultImportedPoseName = LOCTEXT("ImportedRetargetPoseName", "ImportedRetargetPose").ToString();
345 Объявляет — const FName UniqueNewPoseName = ControllerPtr->AssetController->MakePoseNameUnique(DefaultImportedPoseName, ControllerPtr->GetSourceOrTarget());
346 Записывает в ImportedPoseName значение FText::FromName(UniqueNewPoseName)
349 Объявляет — const FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
352 Объявляет — FAssetPickerConfig AssetPickerConfig;
353 Записывает в AssetPickerConfig.SelectionMode значение ESelectionMode::Single
354 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(UAnimSequence::StaticClass()->GetClassPathName())
355 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::Column
356 Записывает в AssetPickerConfig.bAddFilterUI значение true
357 Записывает в AssetPickerConfig.bShowPathInColumnView значение true
358 Записывает в AssetPickerConfig.bShowTypeInColumnView значение true
359 Записывает в AssetPickerConfig.DefaultFilterMenuExpansion значение EAssetTypeCategories::Animation
360 Записывает в AssetPickerConfig.OnShouldFilterAsset значение FOnShouldFilterAsset::CreateSP(this, &FIKRetargetPoseExporter::OnShouldFilterSequenceToImport)
361 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateSP(this, &FIKRetargetPoseExporter::OnSequenceSelectedForPose)
362 Записывает в AssetPickerConfig.bAllowNullSelection значение false
365 Объявляет — UObject* AnimSequenceDefaultObject = UAnimSequence::StaticClass()->GetDefaultObject();
366 Объявляет — FAssetRegistryTagsContextData TagsContext(AnimSequenceDefaultObject, EAssetRegistryTagsCaller::Uncategorized);
367 Вызывает AnimSequenceDefaultObject->GetAssetRegistryTags(TagsContext)
368 Объявляет — FName ColumnToKeep = FName("Number of Frames");
369 Перебор — for (const TPair<FName, UObject::FAssetRegistryTag>& TagPair : TagsContext.Tags)
371   Если (TagPair.Key != ColumnToKeep)
373     Вызывает AssetPickerConfig.HiddenColumnNames.Add(TagPair.Key.ToString())
378 Вызывает AssetPickerConfig.HiddenColumnNames.Add(TEXT("Class"))
379 Вызывает AssetPickerConfig.HiddenColumnNames.Add(TEXT("HasVirtualizedData"))
380 Вызывает AssetPickerConfig.HiddenColumnNames.Add(TEXT("Disk Size"))
383 Записывает в ImportPoseFromSequenceWindow значение SNew(SWindow) .Title(LOCTEXT("ImportRetargetPoseFromSequenceAsset_Label", "Import Retarget Pose from Sequence Asset")) .ClientSize(FVector2D(500, 600)) .SupportsMinimize(false) .SupportsMaximize(false) [ SNew(SBorder) .BorderImage( FAppStyle::GetBrush("Menu.Background") ) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(4) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ] + SVerticalBox::Slot() .Padding(4) .AutoHeight() .HAlign(HAlign_Right) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("ImportFrame_Label", "Sequence Frame: ")) ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .Padding(2.0f, 0.0f) [ SNew(SNumericEntryBox<int32>) .ToolTipText(LOCTEXT("ArrayIndex", "Frame of sequence to import pose from.")) .AllowSpin(true) .Font(IDetailLayoutBuilder::GetDetailFont()) .MinValue(0) .Value_Lambda([this] { return FrameOfSequenceToImport; }) .OnValueChanged(SNumericEntryBox<int32>::FOnValueChanged::CreateLambda([this](int32 Value) { FrameOfSequenceToImport = Value; })) ] ] + SVerticalBox::Slot() .Padding(4) .AutoHeight() .HAlign(HAlign_Right) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("ImportName_Label", "Pose Name: ")) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SEditableTextBox) .Text(FText::FromName(UniqueNewPoseName)) .OnTextChanged(FOnTextChanged::CreateLambda([this](const FText InText) { ImportedPoseName = InText; })) ] ] + SVerticalBox::Slot() .Padding(4) .AutoHeight() .HAlign(HAlign_Right) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(4) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "Button") .TextStyle( FAppStyle::Get(), "DialogButtonText" ) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Text(LOCTEXT("ImportAsRetargetPoseButtonLabel", "Import New Retarget Pose")) .OnClicked(this, &FIKRetargetPoseExporter::OnImportPoseFromSequence) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "Button") .TextStyle( FAppStyle::Get(), "DialogButtonText" ) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Text(LOCTEXT("CancelButtonLabel", "Cancel")) .OnClicked_Lambda( [this]() { ImportPoseFromSequenceWindow->RequestDestroyWindow(); return FReply::Handled(); }) ] ] ] ]
500 Вызывает GEditor->EditorAddModalWindow(ImportPoseFromSequenceWindow.ToSharedRef())
501 Вызывает ImportPoseFromSequenceWindow.Reset()
```

<a id="sym-70684"></a>

## FIKRetargetPoseExporter::HandleImportFromSequenceAsset::__anon062815470302

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetPoseExporter.cpp, строка 424 · function

```
FIKRetargetPoseExporter::HandleImportFromSequenceAsset::__anon062815470302
```

Лямбда AST · строки 424–426

```
423 Захват лямбды — [this]
425 Возвращает FrameOfSequenceToImport
```

<a id="sym-70685"></a>

## FIKRetargetPoseExporter::HandleImportFromSequenceAsset::__anon062815470402

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetPoseExporter.cpp, строка 428 · function

```
FIKRetargetPoseExporter::HandleImportFromSequenceAsset::__anon062815470402(int32 Value)
```

Лямбда AST · строки 428–430

```
427 Захват лямбды — [this]
429 Записывает в FrameOfSequenceToImport значение Value
```

<a id="sym-70686"></a>

## FIKRetargetPoseExporter::HandleImportFromSequenceAsset::__anon062815470502

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetPoseExporter.cpp, строка 455 · function

```
FIKRetargetPoseExporter::HandleImportFromSequenceAsset::__anon062815470502(const FText InText)
```

Лямбда AST · строки 455–457

```
454 Захват лямбды — [this]
456 Записывает в ImportedPoseName значение InText
```

<a id="sym-70687"></a>

## FIKRetargetPoseExporter::HandleImportFromSequenceAsset::__anon062815470602

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetPoseExporter.cpp, строка 491 · function

```
FIKRetargetPoseExporter::HandleImportFromSequenceAsset::__anon062815470602()
```

Лямбда AST · строки 491–494

```
490 Захват лямбды — [this]
492 Вызывает ImportPoseFromSequenceWindow->RequestDestroyWindow()
493 Возвращает FReply::Handled()
```

<a id="sym-70688"></a>

## FIKRetargetPoseExporter::OnShouldFilterSequenceToImport

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetPoseExporter.cpp, строка 504 · function

```
bool FIKRetargetPoseExporter::OnShouldFilterSequenceToImport(const FAssetData & AssetData) const
```

AST · строки 504–520

```
507 Если (!AssetData.IsInstanceOf(UAnimSequence::StaticClass()))
509   Возвращает true
513 Объявляет — const USkeleton* DesiredSkeleton = Controller.Pin()->GetSkeleton(Controller.Pin()->GetSourceOrTarget());
514 Если (!DesiredSkeleton)
516   Возвращает true
519 Возвращает !DesiredSkeleton->IsCompatibleForEditor(AssetData)
```

<a id="sym-70689"></a>

## FIKRetargetPoseExporter::OnImportPoseFromSequence

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetPoseExporter.cpp, строка 522 · function

```
FReply FIKRetargetPoseExporter::OnImportPoseFromSequence()
```

AST · строки 522–631

```
525 Вызывает ImportPoseFromSequenceWindow->RequestDestroyWindow()
528 Если (SequenceToImportAsPose.IsNull())
530   Объявляет — const FText Message = LOCTEXT("ImportFailedNoSequence", "No sequence selected. Import aborted.");
531   Вызывает NotifyUser(Message, SNotificationItem::CS_Fail)
532   Возвращает FReply::Handled()
536 Объявляет — const TObjectPtr<UAnimSequence> AnimSequence = Cast<UAnimSequence>(SequenceToImportAsPose.TryLoad());
537 Если (!AnimSequence)
539   Объявляет — const FText Message = LOCTEXT("ImportFailedSeqNotLoaded", "Sequence could not be loaded. Import aborted.");
540   Вызывает NotifyUser(Message, SNotificationItem::CS_Fail)
541   Возвращает FReply::Handled()
545 Объявляет — FIKRetargetEditorController* ControllerPtr = Controller.Pin().Get();
546 Объявляет — ERetargetSourceOrTarget SourceOrTarget = ControllerPtr->GetSourceOrTarget();
547 Объявляет — USkeletalMesh* Mesh = ControllerPtr->GetSkeletalMesh(SourceOrTarget);
548 Если (!Mesh)
550   Объявляет — const FText Message = LOCTEXT("ImportFailedNoMesh", "Skeletal Mesh not found. Import aborted.");
551   Вызывает NotifyUser(Message, SNotificationItem::CS_Fail)
552   Возвращает FReply::Handled()
556 Объявляет — FAnimPoseEvaluationOptions EvaluationOptions = FAnimPoseEvaluationOptions();
557 Записывает в EvaluationOptions.OptionalSkeletalMesh значение Mesh
560 Объявляет — FAnimPose ImportedPose;
561 Записывает в FrameOfSequenceToImport значение FMath::Clamp(FrameOfSequenceToImport, 0, AnimSequence->GetNumberOfSampledKeys())
562 Вызывает UAnimPoseExtensions::GetAnimPoseAtFrame(AnimSequence, FrameOfSequenceToImport, EvaluationOptions, ImportedPose)
565 Объявляет — const FName NewPose = ControllerPtr->AssetController->CreateRetargetPose(FName(ImportedPoseName.ToString()), SourceOrTarget);
568 Объявляет — FIKRetargetPose& ImportedRetargetPose = ControllerPtr->AssetController->GetRetargetPoses(SourceOrTarget)[NewPose];
571 Объявляет — const FReferenceSkeleton& RefSkeleton = Mesh->GetRefSkeleton();
572 Объявляет — const TArray<FTransform>& RefPose = RefSkeleton.GetRefBonePose();
573 Объявляет — int32 NumBones = RefSkeleton.GetNum();
574 Объявляет — const FName PelvisBoneName = ControllerPtr->AssetController->GetPelvisBone(ControllerPtr->GetSourceOrTarget());
575 Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; BoneIndex++)
577   Объявляет — const FName& BoneName = RefSkeleton.GetBoneName(BoneIndex);
580   Если (BoneName == PelvisBoneName)
582     Объявляет — const FTransform GlobalTransformImported = UAnimPoseExtensions::GetBonePose(ImportedPose, BoneName, EAnimPoseSpaces::World);
583     Объявляет — const FTransform GlobalTransformReference = UAnimPoseExtensions::GetRefBonePose(ImportedPose, BoneName, EAnimPoseSpaces::World);
584     Объявляет — const FVector TranslationDelta = GlobalTransformImported.GetLocation() - GlobalTransformReference.GetLocation();
585     Вызывает ImportedRetargetPose.SetRootTranslationDelta(TranslationDelta)
590     Объявляет — FTransform GlobalParentTransformInRefPose = FTransform::Identity;
591     Объявляет — const int32 ParentIndex = RefSkeleton.GetParentIndex(BoneIndex);
592     Если (ParentIndex != INDEX_NONE)
594       Объявляет — const FName& ParentBoneName = RefSkeleton.GetBoneName(ParentIndex);
595       Записывает в GlobalParentTransformInRefPose значение UAnimPoseExtensions::GetRefBonePose(ImportedPose, ParentBoneName, EAnimPoseSpaces::World)
601     Объявляет — const FQuat GlobalDeltaRotation = GlobalTransformImported.GetRotation() * GlobalTransformReference.GetRotation().Inverse();
602     Объявляет — const FQuat BoneGlobalOrig = GlobalTransformReference.GetRotation();
603     Объявляет — const FQuat BoneGlobalPlusOffset = GlobalDeltaRotation * BoneGlobalOrig;
604     Объявляет — const FQuat ParentInv = GlobalParentTransformInRefPose.GetRotation().Inverse();
605     Объявляет — const FQuat BoneLocal = ParentInv * BoneGlobalOrig;
606     Объявляет — const FQuat BoneLocalPlusOffset = ParentInv * BoneGlobalPlusOffset;
607     Объявляет — const FQuat BoneLocalOffset = BoneLocal * BoneLocalPlusOffset.Inverse();
609     Вызывает ImportedRetargetPose.SetDeltaRotationForBone(BoneName, BoneLocalOffset.Inverse())
611   Иначе
614     Объявляет — const FTransform LocalTransformImported = UAnimPoseExtensions::GetBonePose(ImportedPose, BoneName, EAnimPoseSpaces::Local);
615     Объявляет — const FTransform LocalTransformReference = RefPose[BoneIndex];
616     Объявляет — const FQuat DeltaRotation = LocalTransformReference.GetRotation().Inverse() * LocalTransformImported.GetRotation();
618     Объявляет — const double DeltaAngle = FMath::RadiansToDegrees(DeltaRotation.GetAngle());
619     Объявляет — constexpr double MinAngleThreshold = 0.05;
620     Если (DeltaAngle >= MinAngleThreshold)
622       Вызывает ImportedRetargetPose.SetDeltaRotationForBone(BoneName, DeltaRotation)
628 Объявляет — const FText Message = FText::Format(LOCTEXT("ImportSuccess", "Imported new retarget pose: {0}"), FText::FromName(NewPose));
629 Вызывает NotifyUser(Message, SNotificationItem::CS_Success)
630 Возвращает FReply::Unhandled()
```

<a id="sym-70690"></a>

## FIKRetargetPoseExporter::OnSequenceSelectedForPose

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetPoseExporter.cpp, строка 633 · function

```
void FIKRetargetPoseExporter::OnSequenceSelectedForPose(const FAssetData & SelectedAsset)
```

AST · строки 633–636

```
635 Записывает в SequenceToImportAsPose значение SelectedAsset.ToSoftObjectPath()
```

<a id="sym-70691"></a>

## FIKRetargetPoseExporter::HandleExportPoseAsset

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetPoseExporter.cpp, строка 638 · function

```
void FIKRetargetPoseExporter::HandleExportPoseAsset()
```

AST · строки 638–695

```
640 Объявляет — const FIKRetargetEditorController* ControllerPtr = Controller.Pin().Get();
643 Объявляет — const ERetargetSourceOrTarget SourceOrTarget = ControllerPtr->GetSourceOrTarget();
644 Объявляет — USkeletalMesh* Mesh = ControllerPtr->GetSkeletalMesh(SourceOrTarget);
645 Объявляет — UDebugSkelMeshComponent* MeshComponent = ControllerPtr->GetSkeletalMeshComponent(SourceOrTarget);
646 Если (!(Mesh && MeshComponent))
648   Объявляет — const FText Message = LOCTEXT("IKRigExportPoseFailed", "Export pose failed. No mesh found.");
649   Вызывает NotifyUser(Message, SNotificationItem::CS_Fail)
650   Завершает вызов без значения
653 Объявляет — FString PoseName = ControllerPtr->GetCurrentPoseName().ToString();
654 Вызывает PoseName.RemoveSpacesInline()
656 Объявляет — FSaveAssetDialogConfig SaveAssetDialogConfig;
657 Записывает в SaveAssetDialogConfig.DefaultPath значение ControllerPtr->AssetController->GetAsset()->GetPackage()->GetPathName()
658 Записывает в SaveAssetDialogConfig.DefaultAssetName значение PoseName
659 Вызывает SaveAssetDialogConfig.AssetClassNames.Add(UPoseAsset::StaticClass()->GetClassPathName())
660 Записывает в SaveAssetDialogConfig.ExistingAssetPolicy значение ESaveAssetDialogExistingAssetPolicy::AllowButWarn
661 Записывает в SaveAssetDialogConfig.DialogTitleOverride значение LOCTEXT("ExportRetargetPoseDialogTitle", "Export Retarget Pose")
663 Объявляет — const FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
664 Объявляет — const FString SaveObjectPath = ContentBrowserModule.Get().CreateModalSaveAssetDialog(SaveAssetDialogConfig);
665 Если (SaveObjectPath.IsEmpty())
667   Объявляет — const FText Message = LOCTEXT("IKRigExportPoseCancelled", "Export pose cancelled.");
668   Вызывает NotifyUser(Message, SNotificationItem::CS_Fail)
669   Завершает вызов без значения
673 Объявляет — const FString PackagePath = FPackageName::ObjectPathToPackageName(SaveObjectPath);
674 Объявляет — const FString AssetName = FPaths::GetBaseFilename(PackagePath, true);
675 Объявляет — UPackage *Package = CreatePackage(*PackagePath);
676 Объявляет — UPoseAsset* NewPoseAsset = NewObject<UPoseAsset>(Package, UPoseAsset::StaticClass(), FName(AssetName), RF_Public | RF_Standalone);
679 Вызывает NewPoseAsset->SetSkeleton(const_cast<USkeleton*>(Mesh->GetSkeleton()))
680 Вызывает NewPoseAsset->SetPreviewMesh(Mesh)
681 Объявляет — const FName NewPoseName = NewPoseAsset->AddPoseWithUniqueName(MeshComponent);
684 Вызывает FAssetRegistryModule::AssetCreated(NewPoseAsset)
685 Вызывает NewPoseAsset->MarkPackageDirty()
688 Объявляет — TArray<UObject*> ObjectsToSync;
689 Вызывает ObjectsToSync.Add(NewPoseAsset)
690 Вызывает GEditor->SyncBrowserToObjects(ObjectsToSync)
693 Объявляет — const FText Message = FText::Format(LOCTEXT("IKRigExportPoseSuccess", "Exported Pose Asset: {0} with pose, '{1}'."), FText::FromString(AssetName), FText::FromName(NewPoseName));
694 Вызывает NotifyUser(Message, SNotificationItem::CS_Success)
```

<a id="sym-70692"></a>

## FIKRetargetPoseExporter::NotifyUser

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetPoseExporter.cpp, строка 697 · function

```
void FIKRetargetPoseExporter::NotifyUser(const FText & Message,SNotificationItem::ECompletionState NotificationType)
```

AST · строки 697–702

```
699 Объявляет — FNotificationInfo NotifyInfo(Message);
700 Записывает в NotifyInfo.ExpireDuration значение 5.0f
701 Вызывает FSlateNotificationManager::Get().AddNotification(NotifyInfo)->SetCompletionState(NotificationType)
```

<a id="sym-70693"></a>

## FIKRetargetVariablesTabSummoner::FIKRetargetVariablesTabSummoner

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetVariablesTabSummoner.cpp, строка 12 · function

```
FIKRetargetVariablesTabSummoner::FIKRetargetVariablesTabSummoner(const TSharedRef<FIKRetargetEditor> & InRetargetEditor)
```

AST · строки 12–24

```
14 Инициализирует — : FWorkflowTabFactory(TabID, InRetargetEditor), IKRetargetEditor(InRetargetEditor)
17 Записывает в bIsSingleton значение true
19 Записывает в TabLabel значение LOCTEXT("IKRetargetVariablesTabLabel", "Variables")
20 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "Kismet.Tabs.CompilerResults")
22 Записывает в ViewMenuDescription значение LOCTEXT("IKRetargetVariables_ViewMenu_Desc", "Variables")
23 Записывает в ViewMenuTooltip значение LOCTEXT("IKRetargetVariables_ViewMenu_ToolTip", "Show the Retargeting Variables Tab")
```

<a id="sym-70694"></a>

## FIKRetargetVariablesTabSummoner::CreateTabToolTipWidget

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetVariablesTabSummoner.cpp, строка 26 · function

```
TSharedPtr<SToolTip> FIKRetargetVariablesTabSummoner::CreateTabToolTipWidget(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 26–29

```
28 Возвращает IDocumentation::Get()->CreateToolTip(LOCTEXT("IKRetargetVariablesTooltip", "Create and edit variables to drive overrides."), NULL, TEXT("Shared/Editors/Persona"), TEXT("IKRetargetVariables_Window"))
```

<a id="sym-70695"></a>

## FIKRetargetVariablesTabSummoner::CreateTabBody

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargetVariablesTabSummoner.cpp, строка 31 · function

```
TSharedRef<SWidget> FIKRetargetVariablesTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 31–34

```
33 Возвращает SNew(SIKRetargetVariablesEditor, IKRetargetEditor.Pin()->GetController())
```

<a id="sym-70696"></a>

## UIKRetargeterController::GetController

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 26 · function

```
UIKRetargeterController * UIKRetargeterController::GetController(const UIKRetargeter * InRetargeterAsset)
```

AST · строки 26–41

```
28 Если (!InRetargeterAsset)
30   Возвращает nullptr
33 Если (!InRetargeterAsset->Controller)
35   Объявляет — UIKRetargeterController* Controller = NewObject<UIKRetargeterController>();
36   Записывает в Controller->Asset значение const_cast<UIKRetargeter*>(InRetargeterAsset)
37   Записывает в Controller->Asset->Controller значение Controller
40 Возвращает Cast<UIKRetargeterController>(InRetargeterAsset->Controller)
```

<a id="sym-70697"></a>

## UIKRetargeterController::UIKRetargeterController

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 43 · function

```
UIKRetargeterController::UIKRetargeterController()
```

AST · строки 43–54

```
46 Объявляет — UIKRigStructViewer* SettingsViewer = CreateDefaultSubobject<UIKRigStructViewer>(TEXT("RetargetSettingsViewer"));
47 Вызывает SettingsViewer->OnNeedsReinitialized().AddUObject(this, &UIKRetargeterController::OnOpPropertyChanged)
48 Вызывает StructViewers.Add(ERetargetStructViewerMode::Settings, SettingsViewer)
51 Объявляет — UIKRigStructViewer* OverrideViewer = CreateDefaultSubobject<UIKRigStructViewer>(TEXT("RetargetOverrideSetsViewer"));
52 Вызывает OverrideViewer->OnNeedsReinitialized().AddUObject(this, &UIKRetargeterController::OnOpPropertyChanged)
53 Вызывает StructViewers.Add(ERetargetStructViewerMode::OverrideSets, OverrideViewer)
```

<a id="sym-70698"></a>

## UIKRetargeterController::PostInitProperties

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 56 · function

```
void UIKRetargeterController::PostInitProperties()
```

AST · строки 56–60

```
58 Вызывает Super::PostInitProperties()
59 Записывает в AutoPoseGenerator значение MakeUnique<FRetargetAutoPoseGenerator>(this)
```

<a id="sym-70699"></a>

## UIKRetargeterController::GetAsset

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 62 · function

```
UIKRetargeter * UIKRetargeterController::GetAsset() const
```

AST · строки 62–65

```
64 Возвращает Asset
```

<a id="sym-70700"></a>

## UIKRetargeterController::CleanAsset

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 67 · function

```
void UIKRetargeterController::CleanAsset() const
```

AST · строки 67–74

```
69 Объявляет — FScopeLock Lock(&ControllerLock);
71 Вызывает CleanChainMaps()
72 Вызывает CleanPoseList(ERetargetSourceOrTarget::Source)
73 Вызывает CleanPoseList(ERetargetSourceOrTarget::Target)
```

<a id="sym-70701"></a>

## UIKRetargeterController::SetIKRig

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 76 · function

```
void UIKRetargeterController::SetIKRig(const ERetargetSourceOrTarget SourceOrTarget,UIKRigDefinition * IKRig) const
```

AST · строки 76–121

```
78 Объявляет — FScopeLock Lock(&ControllerLock);
80 Объявляет — FScopedReinitializeIKRetargeter Reinitialize(this);
82 Если (SourceOrTarget == ERetargetSourceOrTarget::Source)
84   Записывает в Asset->SourceIKRigAsset значение IKRig
85   Записывает в Asset->SourcePreviewMesh значение IKRig ? IKRig->GetPreviewMesh() : Asset->SourcePreviewMesh
87 Иначе
89   Записывает в Asset->TargetIKRigAsset значение IKRig
90   Записывает в Asset->TargetPreviewMesh значение IKRig ? IKRig->GetPreviewMesh() : Asset->TargetPreviewMesh
94 Если (IKRig)
96   Вызывает SetAskedToFixRootHeightForMesh(GetPreviewMesh(SourceOrTarget), false)
101 Если (SourceOrTarget == ERetargetSourceOrTarget::Source)
103   Объявляет — const int32 NumOps = GetNumRetargetOps();
104   Цикл — for (int32 OpIndex = 0; OpIndex < NumOps; ++OpIndex)
106     Объявляет — FIKRetargetOpBase* Op = GetRetargetOpByIndex(OpIndex);
107     Объявляет — FRetargetChainMapping* ChainMapping = Op->GetChainMapping();
108     Если (!ChainMapping)
110       Переходит к следующей итерации — continue;
113     Объявляет — const UIKRigDefinition* TargetIKRig = GetTargetIKRigForOp(Op->GetName());
114     Вызывает ChainMapping->ReinitializeWithIKRigs(Asset->SourceIKRigAsset, TargetIKRig)
119 Вызывает IKRigReplaced.Broadcast(SourceOrTarget)
120 Вызывает PreviewMeshReplaced.Broadcast(SourceOrTarget)
```

<a id="sym-70702"></a>

## UIKRetargeterController::GetIKRig

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 123 · function

```
const UIKRigDefinition * UIKRetargeterController::GetIKRig(const ERetargetSourceOrTarget SourceOrTarget) const
```

AST · строки 123–127

```
125 Объявляет — FScopeLock Lock(&ControllerLock);
126 Возвращает Asset->GetIKRig(SourceOrTarget)
```

<a id="sym-70703"></a>

## UIKRetargeterController::GetAllTargetIKRigs

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 129 · function

```
TArray<UIKRigDefinition * > UIKRetargeterController::GetAllTargetIKRigs() const
```

AST · строки 129–144

```
131 Объявляет — TArray<UIKRigDefinition*> AllTargetIKRigs;
133 Объявляет — const int32 NumOps = GetNumRetargetOps();
134 Цикл — for (int32 OpIndex = 0; OpIndex < NumOps; ++OpIndex)
136   Объявляет — FIKRetargetOpBase* Op = GetRetargetOpByIndex(OpIndex);
137   Если (UIKRigDefinition* TargetIKRig = const_cast<UIKRigDefinition*>(Op->GetCustomTargetIKRig()))
139     Вызывает AllTargetIKRigs.AddUnique(TargetIKRig)
143 Возвращает MoveTemp(AllTargetIKRigs)
```

<a id="sym-70704"></a>

## UIKRetargeterController::GetIKRigWriteable

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 146 · function

```
UIKRigDefinition * UIKRetargeterController::GetIKRigWriteable(const ERetargetSourceOrTarget SourceOrTarget) const
```

AST · строки 146–150

```
148 Объявляет — FScopeLock Lock(&ControllerLock);
149 Возвращает Asset->GetIKRigWriteable(SourceOrTarget)
```

<a id="sym-70705"></a>

## UIKRetargeterController::SetPreviewMesh

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 152 · function

```
void UIKRetargeterController::SetPreviewMesh(const ERetargetSourceOrTarget SourceOrTarget,USkeletalMesh * PreviewMesh) const
```

AST · строки 152–175

```
156 Объявляет — FScopeLock Lock(&ControllerLock);
158 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetPreviewMesh_Transaction", "Set Preview Mesh"));
159 Объявляет — FScopedReinitializeIKRetargeter Reinitialize(this);
161 Если (SourceOrTarget == ERetargetSourceOrTarget::Source)
163   Записывает в Asset->SourcePreviewMesh значение PreviewMesh
165 Иначе
167   Записывает в Asset->TargetPreviewMesh значение PreviewMesh
171 Вызывает SetAskedToFixRootHeightForMesh(PreviewMesh, false)
174 Вызывает PreviewMeshReplaced.Broadcast(SourceOrTarget)
```

<a id="sym-70706"></a>

## UIKRetargeterController::GetPreviewMesh

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 177 · function

```
USkeletalMesh * UIKRetargeterController::GetPreviewMesh(const ERetargetSourceOrTarget SourceOrTarget) const
```

AST · строки 177–195

```
179 Объявляет — FScopeLock Lock(&ControllerLock);
182 Объявляет — const TSoftObjectPtr<USkeletalMesh> PreviewMesh = SourceOrTarget == ERetargetSourceOrTarget::Source ? Asset->SourcePreviewMesh : Asset->TargetPreviewMesh;
183 Если (!PreviewMesh.IsNull())
185   Возвращает PreviewMesh.LoadSynchronous()
189 Если (const UIKRigDefinition* IKRig = GetIKRig(SourceOrTarget))
191   Возвращает IKRig->GetPreviewMesh()
194 Возвращает nullptr
```

<a id="sym-70707"></a>

## UIKRetargeterController::AddRetargetOp

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 197 · function

```
int32 UIKRetargeterController::AddRetargetOp(const FString InIKRetargetOpType) const
```

AST · строки 197–207

```
199 Объявляет — UScriptStruct* OpType = FindObject<UScriptStruct>(nullptr, *InIKRetargetOpType);
200 Если (!OpType)
202   Вызывает UE_LOGF(LogIKRigEditor, Warning, "Specified retarget op type was not found, %ls.", *InIKRetargetOpType)
203   Возвращает INDEX_NONE
206 Возвращает AddRetargetOp(OpType)
```

<a id="sym-70708"></a>

## UIKRetargeterController::RemoveRetargetOp

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 209 · function

```
bool UIKRetargeterController::RemoveRetargetOp(const int32 InOpIndex) const
```

AST · строки 209–254

```
211 Объявляет — FIKRetargetOpBase* Op = GetRetargetOpByIndex(InOpIndex);
212 Если (!Op)
214   Вызывает UE_LOGF(LogIKRigEditor, Warning, "Retarget Op not removed. Invalid index, %d.", InOpIndex)
215   Возвращает false
218 Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveRetargetOp_Label", "Remove Retarget Op"));
219 Объявляет — FScopedReinitializeIKRetargeter Reinitialize(this, ERetargetRefreshMode::ProcessorAndOpStack);
220 Вызывает Asset->Modify()
223 Объявляет — const TArray<int32> ChildrenOpIndices = GetChildOpIndices(InOpIndex);
224 Объявляет — TArray<int32> IndicesToRemove = {InOpIndex};
225 Вызывает IndicesToRemove.Append(ChildrenOpIndices)
226 Объявляет — TSet<FName> NamesToRemove;
227 Перебор — for (int32 OpIndex : IndicesToRemove)
229   Объявляет — const FName OpNameToRemove = GetRetargetOpByIndex(OpIndex)->GetName();
230   Вызывает NamesToRemove.Add(OpNameToRemove)
234 Объявляет — TMap<FName, FRetargetOverrideSet>& OverrideSets = Asset->GetOverrideSetsWriteable();
235 Перебор — for (TTuple<FName, FRetargetOverrideSet>& OverrideSetPair : OverrideSets)
237   Объявляет — FRetargetOverrideSet& OverrideSet = OverrideSetPair.Value;
238   Вызывает OverrideSet.OpOverrides.RemoveAll([&NamesToRemove](const FRetargetOpOverrides& Element) { return NamesToRemove.Contains(Element.OpName); })
245 Вызывает Algo::Sort(IndicesToRemove)
246 Вызывает Algo::Reverse(IndicesToRemove)
247 Перебор — for (const int32 OpToRemove : IndicesToRemove)
249   Вызывает Asset->RetargetOps.RemoveAt(OpToRemove)
252 Вызывает OverrideSetsModified.Broadcast()
253 Возвращает true
```

<a id="sym-70709"></a>

## UIKRetargeterController::RemoveRetargetOp::__anonc64569520102

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 239 · function

```
UIKRetargeterController::RemoveRetargetOp::__anonc64569520102(const FRetargetOpOverrides& Element)
```

Лямбда AST · строки 239–241

```
238 Захват лямбды — [&NamesToRemove]
240 Возвращает NamesToRemove.Contains(Element.OpName)
```

<a id="sym-70710"></a>

## UIKRetargeterController::RemoveAllOps

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 256 · function

```
bool UIKRetargeterController::RemoveAllOps() const
```

AST · строки 256–268

```
258 Если (Asset->RetargetOps.IsEmpty())
260   Возвращает false
263 Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveAllRetargetOps_Label", "Remove All Retarget Ops"));
264 Объявляет — FScopedReinitializeIKRetargeter Reinitialize(this, ERetargetRefreshMode::ProcessorAndOpStack);
265 Вызывает Asset->Modify()
266 Вызывает Asset->RetargetOps.Empty()
267 Возвращает true
```

<a id="sym-70711"></a>

## UIKRetargeterController::SetOpName

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 270 · function

```
FName UIKRetargeterController::SetOpName(const FName InName,const int32 InOpIndex) const
```

AST · строки 270–318

```
272 Объявляет — FIKRetargetOpBase* Op = GetRetargetOpByIndex(InOpIndex);
273 Если (!Op)
275   Возвращает NAME_None
278 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetOpName_Label", "Rename Retarget Op"));
279 Объявляет — FScopedReinitializeIKRetargeter Reinitialize(this, ERetargetRefreshMode::ProcessorAndOpStack);
280 Вызывает Asset->Modify()
282 Объявляет — const FName OldOpName = GetOpName(InOpIndex);
283 Объявляет — FName UniqueName = GetUniqueOpName(InName, InOpIndex);
284 Вызывает Op->SetName(UniqueName)
287 Если (OldOpName != NAME_None)
289   Перебор — for (FInstancedStruct& OpStruct : Asset->RetargetOps)
291     Объявляет — FIKRetargetOpBase& OtherOp = OpStruct.GetMutable<FIKRetargetOpBase>();
292     Если (OtherOp.GetParentOpName() == OldOpName)
294       Вызывает OtherOp.SetParentOpName(UniqueName)
300 Перебор — for (TTuple<FName, FRetargetProfile>& ProfilePair : Asset->Profiles)
302   Если (FRetargetOpProfile* OpProfile = ProfilePair.Value.GetOpProfileByName(OldOpName))
304     Записывает в OpProfile->OpToApplySettingsTo значение UniqueName
309 Перебор — for (TTuple<FName, FRetargetOverrideSet>& OverrideSetPair : Asset->OverrideSets)
311   Если (FRetargetOpOverrides* OpOverride = OverrideSetPair.Value.FindOpOverrideByOpName(OldOpName))
313     Записывает в OpOverride->OpName значение UniqueName
317 Возвращает UniqueName
```

<a id="sym-70712"></a>

## UIKRetargeterController::GetOpName

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 320 · function

```
FName UIKRetargeterController::GetOpName(const int32 InOpIndex) const
```

AST · строки 320–329

```
322 Объявляет — const FIKRetargetOpBase* Op = GetRetargetOpByIndex(InOpIndex);
323 Если (!Op)
325   Возвращает NAME_None
328 Возвращает Op->GetName()
```

<a id="sym-70713"></a>

## UIKRetargeterController::SetParentOpByName

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 331 · function

```
bool UIKRetargeterController::SetParentOpByName(const FName InChildOpName,const FName InParentOpName) const
```

AST · строки 331–361

```
335 Объявляет — FIKRetargetOpBase* ChildOp = GetRetargetOpByName(InChildOpName);
336 Если (!ChildOp)
338   Возвращает false
341 Объявляет — FIKRetargetOpBase* ParentOp = GetRetargetOpByName(InParentOpName);
342 Если (!ParentOp)
344   Возвращает false
347 Если (ChildOp->GetParentOpType() != ParentOp->GetType())
349   Возвращает false
352 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetOpParent_Label", "Set Op Parent"));
353 Объявляет — FScopedReinitializeIKRetargeter Reinitialize(this, ERetargetRefreshMode::ProcessorAndOpStack);
354 Вызывает Asset->Modify()
356 Вызывает ChildOp->SetParentOpName(InParentOpName)
358 Вызывает Asset->CleanOpStack()
360 Возвращает true
```

<a id="sym-70714"></a>

## UIKRetargeterController::GetParentOpByName

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 363 · function

```
FName UIKRetargeterController::GetParentOpByName(const FName InOpName) const
```

AST · строки 363–372

```
365 Объявляет — FIKRetargetOpBase* Op = GetRetargetOpByName(InOpName);
366 Если (!Op)
368   Возвращает NAME_None
371 Возвращает Op->GetParentOpName()
```

<a id="sym-70715"></a>

## UIKRetargeterController::GetIndexOfOpByName

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 374 · function

```
int32 UIKRetargeterController::GetIndexOfOpByName(const FName InOpName) const
```

AST · строки 374–381

```
376 Возвращает Asset->RetargetOps.IndexOfByPredicate([&](const FInstancedStruct& InOpStruct) { const FIKRetargetOpBase* Op = InOpStruct.GetPtr<FIKRetargetOpBase>(); return Op->GetName().IsEqual(InOpName, ENameCase::IgnoreCase); })
```

<a id="sym-70716"></a>

## UIKRetargeterController::GetIndexOfOpByName::__anonc64569520202

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 377 · function

```
UIKRetargeterController::GetIndexOfOpByName::__anonc64569520202(const FInstancedStruct& InOpStruct)
```

Лямбда AST · строки 377–380

```
376 Захват лямбды — [&]
378 Объявляет — const FIKRetargetOpBase* Op = InOpStruct.GetPtr<FIKRetargetOpBase>();
379 Возвращает Op->GetName().IsEqual(InOpName, ENameCase::IgnoreCase)
```

<a id="sym-70717"></a>

## UIKRetargeterController::AddDefaultOps

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 383 · function

```
void UIKRetargeterController::AddDefaultOps() const
```

AST · строки 383–396

```
385 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddDefaultOps_Label", "Add Default Ops"));
386 Объявляет — FScopedReinitializeIKRetargeter Reinitialize(this, ERetargetRefreshMode::ProcessorAndOpStack);
387 Вызывает Asset->Modify()
390 Вызывает AddRetargetOp(FIKRetargetPelvisMotionOp::StaticStruct())
391 Вызывает AddRetargetOp(FIKRetargetFKChainsOp::StaticStruct())
392 Объявляет — const int32 RunIKIndex = AddRetargetOp(FIKRetargetRunIKRigOp::StaticStruct());
393 Объявляет — const FName RunIKOpName = GetOpName(RunIKIndex);
394 Вызывает AddRetargetOp(FIKRetargetRootMotionOp::StaticStruct())
395 Вызывает AddRetargetOp(FIKRetargetCurveRemapOp::StaticStruct())
```

<a id="sym-70718"></a>

## UIKRetargeterController::RunOpInitialSetup

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 398 · function

```
void UIKRetargeterController::RunOpInitialSetup(const int32 InOpIndex) const
```

AST · строки 398–413

```
400 Объявляет — FIKRetargetOpBase* Op = GetRetargetOpByIndex(InOpIndex);
401 Если (!Op)
403   Вызывает UE_LOGF(LogIKRigEditor, Warning, "Retarget Op initial setup skipped. Invalid index, %d.", InOpIndex)
404   Завершает вызов без значения
407 Объявляет — FScopedTransaction Transaction(LOCTEXT("RunOpInitialSetup_Label", "Run Op Initial Setup"));
408 Объявляет — FScopedReinitializeIKRetargeter Reinitialize(this, ERetargetRefreshMode::ProcessorAndOpStack);
409 Вызывает Asset->Modify()
411 Объявляет — FIKRetargetOpBase* ParentOp = GetRetargetOpByIndex(GetParentOpIndex(InOpIndex));
412 Вызывает Op->OnAddedToStack(GetAsset(), ParentOp)
```

<a id="sym-70719"></a>

## UIKRetargeterController::AssignIKRigToAllOps

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 415 · function

```
void UIKRetargeterController::AssignIKRigToAllOps(const ERetargetSourceOrTarget InSourceOrTarget,const UIKRigDefinition * InIKRig) const
```

AST · строки 415–429

```
417 Объявляет — FScopedTransaction Transaction(LOCTEXT("RunOpInitialSetup_Label", "Run Op Initial Setup"));
418 Объявляет — FScopedReinitializeIKRetargeter Reinitialize(this, ERetargetRefreshMode::ProcessorAndOpStack);
419 Вызывает Asset->Modify()
422 Цикл — for (int32 OpIndex = Asset->RetargetOps.Num() - 1; OpIndex >= 0; --OpIndex)
424   Объявляет — FInstancedStruct& OpStruct = Asset->RetargetOps[OpIndex];
425   Объявляет — FIKRetargetOpBase& Op = OpStruct.GetMutable<FIKRetargetOpBase>();
426   Объявляет — FIKRetargetOpBase* ParentOp = GetRetargetOpByName(GetParentOpByName(Op.GetName()));
427   Вызывает Op.OnAssignIKRig(InSourceOrTarget, InIKRig, ParentOp)
```

<a id="sym-70720"></a>

## UIKRetargeterController::GetRetargetOpByIndex

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 431 · function

```
FIKRetargetOpBase * UIKRetargeterController::GetRetargetOpByIndex(const int32 InOpIndex) const
```

AST · строки 431–439

```
433 Если (Asset->RetargetOps.IsValidIndex(InOpIndex))
435   Возвращает Asset->RetargetOps[InOpIndex].GetMutablePtr<FIKRetargetOpBase>()
438 Возвращает nullptr
```

<a id="sym-70721"></a>

## UIKRetargeterController::GetRetargetOpByName

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 441 · function

```
FIKRetargetOpBase * UIKRetargeterController::GetRetargetOpByName(const FName InOpName) const
```

AST · строки 441–444

```
443 Возвращает GetRetargetOpByIndex(GetIndexOfOpByName(InOpName))
```

<a id="sym-70722"></a>

## UIKRetargeterController::GetChildOpIndices

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 446 · function

```
TArray<int32> UIKRetargeterController::GetChildOpIndices(const int32 InOpIndex) const
```

AST · строки 446–466

```
448 Если (!Asset->RetargetOps.IsValidIndex(InOpIndex))
450   Возвращает TArray<int32>{}
453 Объявляет — const FName InOpName = GetOpName(InOpIndex);
455 Объявляет — TArray<int32> ChildrenOpIndices;
456 Цикл — for (int32 OtherOpIndex = 0; OtherOpIndex < Asset->RetargetOps.Num(); OtherOpIndex++)
458   Объявляет — const FIKRetargetOpBase* OtherOp = Asset->RetargetOps[OtherOpIndex].GetPtr<FIKRetargetOpBase>();
459   Если (OtherOp->GetParentOpName() == InOpName)
461     Вызывает ChildrenOpIndices.Add(OtherOpIndex)
465 Возвращает MoveTemp(ChildrenOpIndices)
```

<a id="sym-70723"></a>

## UIKRetargeterController::GetCanOpHaveChildren

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 468 · function

```
bool UIKRetargeterController::GetCanOpHaveChildren(const int32 InOpIndex) const
```

AST · строки 468–475

```
470 Если (FIKRetargetOpBase* Op = GetRetargetOpByIndex(InOpIndex))
472   Возвращает Op->CanHaveChildOps()
474 Возвращает false
```

<a id="sym-70724"></a>

## UIKRetargeterController::GetParentOpIndex

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 477 · function

```
int32 UIKRetargeterController::GetParentOpIndex(const int32 InOpIndex) const
```

AST · строки 477–485

```
479 Если (FIKRetargetOpBase* Op = GetRetargetOpByIndex(InOpIndex))
481   Возвращает GetIndexOfOpByName(Op->GetParentOpName())
484 Возвращает INDEX_NONE
```

<a id="sym-70725"></a>

## UIKRetargeterController::GetUniqueOpName

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 487 · function

```
FName UIKRetargeterController::GetUniqueOpName(const FName InNameToMakeUnique,int32 InOpIndexToIgnore) const
```

AST · строки 487–525

```
490 Объявляет — const FName BaseName = InNameToMakeUnique.IsNone() ? FName(TEXT("NewOp")) : InNameToMakeUnique;
493 Объявляет — auto OpNameInUse = [this, InOpIndexToIgnore](const FName InOpNameToCheck) { for (int32 OpIndex=0; OpIndex<Asset->RetargetOps.Num(); ++OpIndex) { if (OpIndex == InOpIndexToIgnore) { continue; } const FIKRetargetOpBase* Op = Asset->RetargetOps[OpIndex].GetPtr<FIKRetargetOpBase>(); if (Op && Op->GetName() == InOpNameToCheck) { return true; } } return false; };
512 Если (!OpNameInUse(BaseName))
514   Возвращает BaseName
518 Объявляет — int32 Number = BaseName.GetNumber() + 1;
519 Цикл с условием — while(OpNameInUse(FName(BaseName, Number)))
521   Операция — Number++
524 Возвращает FName(BaseName, Number)
```

<a id="sym-70726"></a>

## UIKRetargeterController::GetUniqueOpName::__anonc64569520302

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 494 · function

```
UIKRetargeterController::GetUniqueOpName::__anonc64569520302(const FName InOpNameToCheck)
```

Лямбда AST · строки 494–509

```
493 Захват лямбды — [this, InOpIndexToIgnore]
495 Цикл — for (int32 OpIndex=0; OpIndex<Asset->RetargetOps.Num(); ++OpIndex)
497   Если (OpIndex == InOpIndexToIgnore)
499     Переходит к следующей итерации — continue;
502   Объявляет — const FIKRetargetOpBase* Op = Asset->RetargetOps[OpIndex].GetPtr<FIKRetargetOpBase>();
503   Если (Op && Op->GetName() == InOpNameToCheck)
505     Возвращает true
508 Возвращает false
```

<a id="sym-70727"></a>

## UIKRetargeterController::GetIndexOfRetargetOp

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 527 · function

```
int32 UIKRetargeterController::GetIndexOfRetargetOp(FIKRetargetOpBase * RetargetOp) const
```

AST · строки 527–544

```
529 Если (!RetargetOp)
531   Возвращает INDEX_NONE
534 Цикл — for (int32 OpIndex=0; OpIndex<Asset->RetargetOps.Num(); ++OpIndex)
536   Объявляет — const FIKRetargetOpBase* Op = Asset->RetargetOps[OpIndex].GetPtr<FIKRetargetOpBase>();
537   Если (Op == RetargetOp)
539     Возвращает OpIndex
543 Возвращает INDEX_NONE
```

<a id="sym-70728"></a>

## UIKRetargeterController::OnOpPropertyChanged

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 546 · function

```
void UIKRetargeterController::OnOpPropertyChanged(const FName & InOpName,const FPropertyChangedEvent & InPropertyChangedEvent) const
```

AST · строки 546–570

```
548 Объявляет — const int32 OpIndex = GetIndexOfOpByName(InOpName);
549 Если (!ensure(OpIndex != INDEX_NONE))
551   Завершает вызов без значения
555 Объявляет — FIKRetargetOpBase* Op = GetRetargetOpByIndex(OpIndex);
556 Вызывает Op->OnReinitPropertyEdited(&InPropertyChangedEvent)
559 Объявляет — TArray<int32> ChildOps = GetChildOpIndices(OpIndex);
560 Перебор — for (int32 ChildOpIndex : ChildOps)
562   Если (FIKRetargetOpBase* ChildOp = GetRetargetOpByIndex(ChildOpIndex))
564     Вызывает ChildOp->OnParentReinitPropertyEdited(*Op, &InPropertyChangedEvent)
569 Вызывает RetargeterNeedsInitialized.Broadcast()
```

<a id="sym-70729"></a>

## UIKRetargeterController::GetChainSettingsMemory

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 572 · function

```
uint8 * UIKRetargeterController::GetChainSettingsMemory(const FName & InOpName,const FName InChainName) const
```

AST · строки 572–581

```
574 Объявляет — FIKRetargetOpBase* Op = GetRetargetOpByName(InOpName);
575 Если (!Op)
577   Возвращает nullptr
580 Возвращает Op->GetChainSettingsMemory(InChainName)
```

<a id="sym-70730"></a>

## UIKRetargeterController::GetRetargetOpStructAtIndex

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 583 · function

```
FInstancedStruct * UIKRetargeterController::GetRetargetOpStructAtIndex(int32 Index) const
```

AST · строки 583–591

```
585 Если (Asset->RetargetOps.IsValidIndex(Index))
587   Возвращает &Asset->RetargetOps[Index]
590 Возвращает nullptr
```

<a id="sym-70731"></a>

## UIKRetargeterController::GetNumRetargetOps

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 593 · function

```
int32 UIKRetargeterController::GetNumRetargetOps() const
```

Возвращает результат Asset->RetargetOps.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 593–596

```
595 Возвращает Asset->RetargetOps.Num()
```

<a id="sym-70732"></a>

## UIKRetargeterController::MoveRetargetOpInStack

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 598 · function

```
bool UIKRetargeterController::MoveRetargetOpInStack(int32 OpToMoveIndex,int32 TargetIndex) const
```

AST · строки 598–636

```
601 Записывает в TargetIndex значение FMath::Clamp(TargetIndex, 0, Asset->RetargetOps.Num() - 1)
603 Если (!Asset->RetargetOps.IsValidIndex(OpToMoveIndex))
605   Вызывает UE_LOGF(LogIKRigEditor, Warning, "Retarget Op not moved. Invalid source index, %d.", OpToMoveIndex)
606   Возвращает false
609 Если (!Asset->RetargetOps.IsValidIndex(TargetIndex))
611   Вызывает UE_LOGF(LogIKRigEditor, Warning, "Retarget Op not moved. Invalid target index, %d.", TargetIndex)
612   Возвращает false
615 Если (OpToMoveIndex == TargetIndex)
617   Вызывает UE_LOGF(LogIKRigEditor, Warning, "Retarget Op not moved. Source and target index cannot be the same.")
618   Возвращает false
621 Объявляет — FScopedTransaction Transaction(LOCTEXT("ReorderRetargetOps_Label", "Reorder Retarget Ops"));
622 Объявляет — FScopedReinitializeIKRetargeter Reinitialize(this, ERetargetRefreshMode::ProcessorAndOpStack);
623 Вызывает Asset->Modify()
626 Объявляет — FInstancedStruct MovedOp = MoveTemp(Asset->RetargetOps[OpToMoveIndex]);
628 Вызывает Asset->RetargetOps.RemoveAt(OpToMoveIndex, 1, EAllowShrinking::No)
630 Вызывает Asset->RetargetOps.Insert(MoveTemp(MovedOp), TargetIndex)
633 Вызывает Asset->CleanOpStack()
635 Возвращает true
```

<a id="sym-70733"></a>

## UIKRetargeterController::SetRetargetOpEnabled

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 638 · function

```
bool UIKRetargeterController::SetRetargetOpEnabled(int32 RetargetOpIndex,bool bIsEnabled) const
```

AST · строки 638–651

```
640 Если (!Asset->RetargetOps.IsValidIndex(RetargetOpIndex))
642   Вызывает UE_LOGF(LogIKRigEditor, Warning, "Retarget op not found. Invalid index, %d.", RetargetOpIndex)
643   Возвращает false
646 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetRetargetOpEnabled_Label", "Enable/Disable Op"));
647 Объявляет — FScopedReinitializeIKRetargeter Reinitialize(this);
648 Вызывает Asset->Modify()
649 Вызывает GetRetargetOpByIndex(RetargetOpIndex)->SetEnabled(bIsEnabled)
650 Возвращает true
```

<a id="sym-70734"></a>

## UIKRetargeterController::GetRetargetOpEnabled

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 653 · function

```
bool UIKRetargeterController::GetRetargetOpEnabled(int32 RetargetOpIndex) const
```

AST · строки 653–662

```
655 Если (!Asset->RetargetOps.IsValidIndex(RetargetOpIndex))
657   Вызывает UE_LOGF(LogIKRigEditor, Warning, "Invalid retarget op index, %d.", RetargetOpIndex)
658   Возвращает false
661 Возвращает GetRetargetOpByIndex(RetargetOpIndex)->IsEnabled()
```

<a id="sym-70735"></a>

## UIKRetargeterController::GetOpController

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 664 · function

```
UIKRetargetOpControllerBase * UIKRetargeterController::GetOpController(int32 OpIndex)
```

AST · строки 664–672

```
666 Если (FIKRetargetOpBase* OpAtIndex = GetRetargetOpByIndex(OpIndex))
668   Возвращает OpAtIndex->GetSettings()->GetController(this)
671 Возвращает nullptr
```

<a id="sym-70736"></a>

## UIKRetargeterController::ResetChainSettingsInAllOps

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 674 · function

```
void UIKRetargeterController::ResetChainSettingsInAllOps(const FName InTargetChainName) const
```

AST · строки 674–684

```
676 Объявляет — FScopedTransaction Transaction(LOCTEXT("ResetChainSettings_Label", "Reset Settings for Chain"));
677 Объявляет — FScopedReinitializeIKRetargeter Reinitialize(this);
678 Вызывает Asset->Modify()
679 Цикл — for (int32 OpIndex=0; OpIndex<Asset->RetargetOps.Num(); ++OpIndex)
681   Объявляет — FIKRetargetOpBase& Op = Asset->RetargetOps[OpIndex].GetMutable<FIKRetargetOpBase>();
682   Вызывает Op.ResetChainSettingsToDefault(InTargetChainName)
```

<a id="sym-70737"></a>

## UIKRetargeterController::GetChainMapping

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 686 · function

```
const FRetargetChainMapping & UIKRetargeterController::GetChainMapping() const
```

Границы Ctags с фрагментами · строки 686–691

```
688 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return Asset->GetChainMapping();
690 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-70738"></a>

## UIKRetargeterController::CleanChainMaps

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 693 · function

```
void UIKRetargeterController::CleanChainMaps(const FName InOpName) const
```

AST · строки 693–730

```
695 Объявляет — const UIKRigDefinition* SourceIKRig = GetIKRig(ERetargetSourceOrTarget::Source);
697 Объявляет — auto CleanChainMapInOp = [SourceIKRig](FIKRetargetOpBase* InOp) { if (!ensure(InOp)) { return; } FRetargetChainMapping* ChainMapping = InOp->GetChainMapping(); if (!ChainMapping) { return; // not all ops maintain their own chain mapping } // clean the mapping ChainMapping->ReinitializeWithIKRigs(SourceIKRig, InOp->GetCustomTargetIKRig()); // force the op to regenerate chain settings if needed InOp->OnReinitPropertyEdited(nullptr); };
718 Если (InOpName != NAME_None)
720   Вызывает CleanChainMapInOp(GetRetargetOpByName(InOpName))
721   Завершает вызов без значения
725 Объявляет — const int32 NumOps = GetNumRetargetOps();
726 Цикл — for (int32 OpIndex = 0; OpIndex < NumOps; ++OpIndex)
728   Вызывает CleanChainMapInOp(GetRetargetOpByIndex(OpIndex))
```

<a id="sym-70739"></a>

## UIKRetargeterController::CleanChainMaps::__anonc64569520402

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 698 · function

```
UIKRetargeterController::CleanChainMaps::__anonc64569520402(FIKRetargetOpBase* InOp)
```

Лямбда AST · строки 698–715

```
697 Захват лямбды — [SourceIKRig]
699 Если (!ensure(InOp))
701   Завершает вызов без значения
704 Объявляет — FRetargetChainMapping* ChainMapping = InOp->GetChainMapping();
705 Если (!ChainMapping)
707   Завершает вызов без значения
711 Вызывает ChainMapping->ReinitializeWithIKRigs(SourceIKRig, InOp->GetCustomTargetIKRig())
714 Вызывает InOp->OnReinitPropertyEdited(nullptr)
```

<a id="sym-70740"></a>

## UIKRetargeterController::AreChainSettingsAtDefault

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 732 · function

```
bool UIKRetargeterController::AreChainSettingsAtDefault(const FName InTargetChainName,const FName InOpName) const
```

AST · строки 732–741

```
734 Объявляет — FIKRetargetOpBase* Op = GetRetargetOpByName(InOpName);
735 Если (!Op)
737   Возвращает false
740 Возвращает Op->AreChainSettingsAtDefault(InTargetChainName)
```

<a id="sym-70741"></a>

## UIKRetargeterController::ResetChainSettingsToDefault

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 743 · function

```
void UIKRetargeterController::ResetChainSettingsToDefault(const FName InTargetChainName,const FName InOpName) const
```

AST · строки 743–757

```
745 Объявляет — FIKRetargetOpBase* Op = GetRetargetOpByName(InOpName);
746 Если (!Op)
748   Завершает вызов без значения
751 Объявляет — FScopeLock Lock(&ControllerLock);
752 Объявляет — FScopedTransaction Transaction(LOCTEXT("ResetChainSettings", "Reset Chain Settings"));
753 Объявляет — FScopedReinitializeIKRetargeter Reinitialize(this);
754 Вызывает Asset->Modify()
756 Вызывает Op->ResetChainSettingsToDefault(InTargetChainName)
```

<a id="sym-70742"></a>

## UIKRetargeterController::GetTargetIKRigForOp

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 759 · function

```
const UIKRigDefinition * UIKRetargeterController::GetTargetIKRigForOp(const FName InOpName) const
```

AST · строки 759–778

```
761 Объявляет — FIKRetargetOpBase* Op = GetRetargetOpByName(InOpName);
762 Если (!Op)
764   Возвращает nullptr
767 Если (const UIKRigDefinition* TargetIKRig = Op->GetCustomTargetIKRig())
769   Возвращает TargetIKRig
772 Если (FIKRetargetOpBase* ParentOp = GetRetargetOpByName(Op->GetParentOpName()))
774   Возвращает ParentOp->GetCustomTargetIKRig()
777 Возвращает nullptr
```

<a id="sym-70743"></a>

## UIKRetargeterController::AddRetargetOp

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 780 · function

```
int32 UIKRetargeterController::AddRetargetOp(const UScriptStruct * InRetargetOpType,const FName InParentOpName) const
```

AST · строки 780–835

```
782 Если (!InRetargetOpType)
784   Вызывает UE_LOGF(LogIKRigEditor, Warning, "Could not add retarget operation. No type specified.")
785   Возвращает INDEX_NONE
788 Если (!InRetargetOpType->IsChildOf(FIKRetargetOpBase::StaticStruct()))
790   Вызывает UE_LOGF(LogIKRigEditor, Warning, "Could not add retarget operations. Invalid op-type specified. Must be child of FIKRetargetOpBase.")
791   Возвращает INDEX_NONE
795 Объявляет — FInstancedStruct NewOpStruct = FInstancedStruct(InRetargetOpType);
796 Если (NewOpStruct.GetPtr<FIKRetargetOpBase>()->IsSingleton())
798   Цикл — for (int32 OpIndex=0; OpIndex<Asset->RetargetOps.Num(); ++OpIndex)
800     Объявляет — const FInstancedStruct& Op = Asset->RetargetOps[OpIndex];
801     Если (Op.GetScriptStruct() == InRetargetOpType)
803       Вызывает UE_LOGF(LogIKRigEditor, Warning, "Op not added. It is a singleton and the stack already contains an op of that type.")
804       Возвращает INDEX_NONE
809 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddRetargetOp_Label", "Add Retarget Op"));
810 Объявляет — FScopedReinitializeIKRetargeter Reinitialize(this, ERetargetRefreshMode::ProcessorAndOpStack);
811 Вызывает Asset->Modify()
814 Объявляет — int32 NewOpIndex = Asset->RetargetOps.Emplace(MoveTemp(NewOpStruct));
817 Объявляет — FIKRetargetOpBase* NewOp = GetRetargetOpByIndex(NewOpIndex);
818 Объявляет — const FName NewOpName = GetUniqueOpName(NewOp->GetDefaultName(), NewOpIndex);
819 Вызывает NewOp->SetName(NewOpName)
822 Вызывает NewOp->SetParentOpName(InParentOpName)
825 Вызывает Asset->CleanOpStack()
828 Записывает в NewOpIndex значение GetIndexOfOpByName(NewOpName)
831 Объявляет — FIKRetargetOpBase* ParentOp = GetRetargetOpByIndex(GetParentOpIndex(NewOpIndex));
832 Вызывает NewOp->OnAddedToStack(GetAsset(), ParentOp)
834 Возвращает NewOpIndex
```

<a id="sym-70744"></a>

## UIKRetargeterController::GetAskedToFixRootHeightForMesh

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 837 · function

```
bool UIKRetargeterController::GetAskedToFixRootHeightForMesh(USkeletalMesh * Mesh) const
```

AST · строки 837–840

```
839 Возвращает GetAsset()->MeshesAskedToFixRootHeightFor.Contains(Mesh)
```

<a id="sym-70745"></a>

## UIKRetargeterController::SetAskedToFixRootHeightForMesh

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 842 · function

```
void UIKRetargeterController::SetAskedToFixRootHeightForMesh(USkeletalMesh * Mesh,bool InAsked) const
```

AST · строки 842–853

```
844 Объявляет — FScopeLock Lock(&ControllerLock);
845 Если (InAsked)
847   Вызывает GetAsset()->MeshesAskedToFixRootHeightFor.Add(Mesh)
849 Иначе
851   Вызывает GetAsset()->MeshesAskedToFixRootHeightFor.Remove(Mesh)
```

<a id="sym-70746"></a>

## UIKRetargeterController::GetPelvisBone

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 855 · function

```
FName UIKRetargeterController::GetPelvisBone(const ERetargetSourceOrTarget SourceOrTarget) const
```

AST · строки 855–860

```
857 Объявляет — FScopeLock Lock(&ControllerLock);
858 Объявляет — const UIKRigDefinition* IKRig = GetIKRig(SourceOrTarget);
859 Возвращает IKRig ? IKRig->GetPelvis() : FName("None")
```

<a id="sym-70747"></a>

## UIKRetargeterController::CleanPoseList

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 862 · function

```
void UIKRetargeterController::CleanPoseList(const ERetargetSourceOrTarget SourceOrTarget) const
```

AST · строки 862–899

```
864 Объявляет — USkeletalMesh* SkeletalMesh = GetPreviewMesh(SourceOrTarget);
865 Если (!SkeletalMesh)
867   Завершает вызов без значения
870 Объявляет — const TWeakPtr<const FIKRigSkeleton> IKRigSkeleton = GetCachedIKRigSkeleton(SkeletalMesh);
871 Если (!IKRigSkeleton.IsValid())
873   Завершает вызов без значения
877 Объявляет — TMap<FName, FIKRetargetPose>& RetargetPoses = GetRetargetPoses(SourceOrTarget);
878 Перебор — for (TTuple<FName, FIKRetargetPose>& Pose : RetargetPoses)
881   Объявляет — TArray<FName> BonesToRemove;
882   Перебор — for (TTuple<FName, FQuat>& BoneOffset : Pose.Value.BoneRotationOffsets)
884     Если (!IKRigSkeleton.Pin()->BoneNames.Contains(BoneOffset.Key))
886       Вызывает BonesToRemove.Add(BoneOffset.Key)
891   Перебор — for (const FName& BoneToRemove : BonesToRemove)
893     Вызывает Pose.Value.BoneRotationOffsets.Remove(BoneToRemove)
897   Вызывает Pose.Value.SortHierarchically(*IKRigSkeleton.Pin().Get())
```

<a id="sym-70748"></a>

## UIKRetargeterController::GetStructViewer

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 901 · function

```
UIKRigStructViewer * UIKRetargeterController::GetStructViewer(ERetargetStructViewerMode InMode)
```

AST · строки 901–906

```
903 Объявляет — TObjectPtr<UIKRigStructViewer> StructViewer = StructViewers[InMode];
904 Вызывает StructViewer->Reset()
905 Возвращает StructViewer
```

<a id="sym-70749"></a>

## UIKRetargeterController::AutoMapChains

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 908 · function

```
void UIKRetargeterController::AutoMapChains(const EAutoMapChainType AutoMapType,const bool bForceRemap,const FName InOpName) const
```

AST · строки 908–939

```
910 Объявляет — FScopeLock Lock(&ControllerLock);
911 Объявляет — FScopedTransaction Transaction(LOCTEXT("AutoMapRetargetChains", "Auto-Map Retarget Chains"));
912 Объявляет — FScopedReinitializeIKRetargeter Reinitialize(this);
913 Вызывает Asset->Modify()
915 Объявляет — auto AutoMapChainsInOp = [AutoMapType, bForceRemap](FIKRetargetOpBase* InRetargetOp) { if (InRetargetOp) { if (FRetargetChainMapping* ChainMapping = InRetargetOp->GetChainMapping()) { ChainMapping->AutoMapChains(AutoMapType, bForceRemap); } } };
927 Если (InOpName != NAME_None)
929   Вызывает AutoMapChainsInOp(GetRetargetOpByName(InOpName))
930   Завершает вызов без значения
934 Объявляет — const int32 NumOps = GetNumRetargetOps();
935 Цикл — for (int32 OpIndex = 0; OpIndex < NumOps; ++OpIndex)
937   Вызывает AutoMapChainsInOp(GetRetargetOpByIndex(OpIndex))
```

<a id="sym-70750"></a>

## UIKRetargeterController::AutoMapChains::__anonc64569520502

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 916 · function

```
UIKRetargeterController::AutoMapChains::__anonc64569520502(FIKRetargetOpBase* InRetargetOp)
```

Лямбда AST · строки 916–924

```
915 Захват лямбды — [AutoMapType, bForceRemap]
917 Если (InRetargetOp)
919   Если (FRetargetChainMapping* ChainMapping = InRetargetOp->GetChainMapping())
921     Вызывает ChainMapping->AutoMapChains(AutoMapType, bForceRemap)
```

<a id="sym-70751"></a>

## UIKRetargeterController::HandleRetargetChainAdded

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 941 · function

```
void UIKRetargeterController::HandleRetargetChainAdded(UIKRigDefinition * IKRig) const
```

AST · строки 941–954

```
943 Объявляет — const bool bIsTargetRig = IKRig == Asset->GetIKRig(ERetargetSourceOrTarget::Target);
944 Если (!bIsTargetRig)
947   Завершает вызов без значения
950 Объявляет — FScopedReinitializeIKRetargeter Reinitialize(this);
953 Вызывает CleanChainMaps()
```

<a id="sym-70752"></a>

## UIKRetargeterController::HandleRetargetChainRenamed

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 956 · function

```
void UIKRetargeterController::HandleRetargetChainRenamed(UIKRigDefinition * InIKRig,FName OldChainName,FName NewChainName) const
```

AST · строки 956–997

```
958 Объявляет — FScopedTransaction Transaction(LOCTEXT("RetargetChainRenamed_Label", "Retarget Chain Renamed"));
959 Объявляет — FScopedReinitializeIKRetargeter Reinitialize(this);
960 Вызывает Asset->Modify()
962 Объявляет — int32 NumOps = GetNumRetargetOps();
963 Цикл — for (int32 OpIndex = 0; OpIndex < NumOps; ++OpIndex)
965   Объявляет — FIKRetargetOpBase* Op = GetRetargetOpByIndex(OpIndex);
966   Объявляет — FRetargetChainMapping* ChainMapping = Op->GetChainMapping();
967   Если (!ChainMapping)
969     Переходит к следующей итерации — continue;
972   Объявляет — const bool bIsSourceRig = InIKRig == ChainMapping->GetIKRig(ERetargetSourceOrTarget::Source);
973   Объявляет — const bool bIsTargetRig = InIKRig == GetTargetIKRigForOp(Op->GetName());
974   Если (!(bIsSourceRig || bIsTargetRig))
976     Переходит к следующей итерации — continue;
980   Перебор — for (FRetargetChainPair& ChainPair : ChainMapping->GetChainPairs())
982     Объявляет — FName& ChainNameToUpdate = bIsSourceRig ? ChainPair.SourceChainName : ChainPair.TargetChainName;
983     Если (ChainNameToUpdate == OldChainName)
985       Записывает в ChainNameToUpdate значение NewChainName
986       Выходит из ближайшего цикла или switch — break;
992   Если (bIsTargetRig)
994     Вызывает Op->OnTargetChainRenamed(OldChainName, NewChainName)
```

<a id="sym-70753"></a>

## UIKRetargeterController::HandleRetargetChainRemoved

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 999 · function

```
void UIKRetargeterController::HandleRetargetChainRemoved(UIKRigDefinition * IKRig,const FName & InChainRemoved) const
```

AST · строки 999–1052

```
1001 Объявляет — FScopedTransaction Transaction(LOCTEXT("RetargetChainRemoved_Label", "Retarget Chain Removed"));
1002 Объявляет — FScopedReinitializeIKRetargeter Reinitialize(this);
1003 Вызывает Asset->Modify()
1005 Объявляет — int32 NumOps = GetNumRetargetOps();
1006 Цикл — for (int32 OpIndex = 0; OpIndex < NumOps; ++OpIndex)
1008   Объявляет — FIKRetargetOpBase* Op = GetRetargetOpByIndex(OpIndex);
1009   Объявляет — FRetargetChainMapping* ChainMapping = Op->GetChainMapping();
1010   Если (!ChainMapping)
1012     Переходит к следующей итерации — continue;
1015   Объявляет — const bool bIsSourceRig = IKRig == ChainMapping->GetIKRig(ERetargetSourceOrTarget::Source);
1016   Объявляет — const bool bIsTargetRig = IKRig == Op->GetCustomTargetIKRig();
1017   Если (!(bIsSourceRig || bIsTargetRig))
1019     Переходит к следующей итерации — continue;
1022   Объявляет — TArray<FRetargetChainPair>& ChainPairs = ChainMapping->GetChainPairs();
1025   Если (bIsSourceRig)
1027     Перебор — for (FRetargetChainPair& ChainPair : ChainPairs)
1029       Если (ChainPair.SourceChainName == InChainRemoved)
1031         Записывает в ChainPair.SourceChainName значение NAME_None
1032         Завершает вызов без значения
1035     Завершает вызов без значения
1039   Объявляет — const int32 ChainIndex = ChainPairs.IndexOfByPredicate([&InChainRemoved](const FRetargetChainPair& ChainPair) { return ChainPair.TargetChainName == InChainRemoved; });
1044   Если (ChainIndex != INDEX_NONE)
1046     Вызывает ChainPairs.RemoveAt(ChainIndex)
1050   Вызывает Op->OnReinitPropertyEdited(nullptr)
```

<a id="sym-70754"></a>

## UIKRetargeterController::HandleRetargetChainRemoved::__anonc64569520602

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 1040 · function

```
UIKRetargeterController::HandleRetargetChainRemoved::__anonc64569520602(const FRetargetChainPair& ChainPair)
```

Лямбда AST · строки 1040–1042

```
1039 Захват лямбды — [&InChainRemoved]
1041 Возвращает ChainPair.TargetChainName == InChainRemoved
```

<a id="sym-70755"></a>

## UIKRetargeterController::SetSourceChain

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 1054 · function

```
bool UIKRetargeterController::SetSourceChain(FName SourceChainName,FName TargetChainName,const FName InOpName) const
```

AST · строки 1054–1087

```
1056 Объявляет — FScopeLock Lock(&ControllerLock);
1057 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetRetargetChainSource", "Set Retarget Chain Source"));
1058 Объявляет — FScopedReinitializeIKRetargeter Reinitialize(this);
1059 Вызывает Asset->Modify()
1061 Объявляет — bool bModifiedChainMap = false;
1062 Объявляет — const int32 NumOps = GetNumRetargetOps();
1063 Цикл — for (int32 OpIndex = 0; OpIndex < NumOps; ++OpIndex)
1065   Объявляет — FIKRetargetOpBase* Op = GetRetargetOpByIndex(OpIndex);
1066   Если (InOpName != NAME_None && Op->GetName() != InOpName)
1068     Переходит к следующей итерации — continue;
1071   Объявляет — FRetargetChainMapping* ChainMapping = Op->GetChainMapping();
1072   Если (!ChainMapping)
1074     Переходит к следующей итерации — continue;
1077   Если (!ChainMapping->HasChain(TargetChainName, ERetargetSourceOrTarget::Target))
1079     Переходит к следующей итерации — continue;
1082   Вызывает ChainMapping->SetChainMapping(TargetChainName, SourceChainName)
1083   Записывает в bModifiedChainMap значение true
1086 Возвращает bModifiedChainMap
```

<a id="sym-70756"></a>

## UIKRetargeterController::GetSourceChain

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 1089 · function

```
FName UIKRetargeterController::GetSourceChain(const FName & TargetChainName,const FName InOpName) const
```

AST · строки 1089–1115

```
1091 Объявляет — const int32 NumOps = GetNumRetargetOps();
1092 Цикл — for (int32 OpIndex = 0; OpIndex < NumOps; ++OpIndex)
1094   Объявляет — FIKRetargetOpBase* Op = GetRetargetOpByIndex(OpIndex);
1095   Если (InOpName != NAME_None && Op->GetName() != InOpName)
1097     Переходит к следующей итерации — continue;
1100   Объявляет — FRetargetChainMapping* ChainMapping = Op->GetChainMapping();
1101   Если (!ChainMapping)
1103     Переходит к следующей итерации — continue;
1106   Если (!ChainMapping->HasChain(TargetChainName, ERetargetSourceOrTarget::Target))
1108     Переходит к следующей итерации — continue;
1111   Возвращает ChainMapping->GetChainMappedTo(TargetChainName, ERetargetSourceOrTarget::Target)
1114 Возвращает NAME_None
```

<a id="sym-70757"></a>

## UIKRetargeterController::GetChainMapping

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 1117 · function

```
const FRetargetChainMapping * UIKRetargeterController::GetChainMapping(const FName InOpName) const
```

AST · строки 1117–1132

```
1119 Объявляет — const int32 NumOps = GetNumRetargetOps();
1120 Цикл — for (int32 OpIndex = 0; OpIndex < NumOps; ++OpIndex)
1122   Объявляет — FIKRetargetOpBase* Op = GetRetargetOpByIndex(OpIndex);
1123   Если (InOpName != NAME_None && Op->GetName() != InOpName)
1125     Переходит к следующей итерации — continue;
1128   Возвращает Op->GetChainMapping()
1131 Возвращает nullptr
```

<a id="sym-70758"></a>

## UIKRetargeterController::IsChainGoalConnectedToASolver

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 1134 · function

```
bool UIKRetargeterController::IsChainGoalConnectedToASolver(const FName & GoalName) const
```

AST · строки 1134–1157

```
1136 Объявляет — TArray<UIKRigDefinition*> AllTargetIKRigs = GetAllTargetIKRigs();
1137 Если (AllTargetIKRigs.IsEmpty())
1139   Возвращает false
1142 Перебор — for (const UIKRigDefinition* TargetIKRig : AllTargetIKRigs)
1144   Объявляет — const UIKRigController* RigController = UIKRigController::GetController(TargetIKRig);
1145   Если (!RigController)
1147     Переходит к следующей итерации — continue;
1150   Если (RigController->IsGoalConnectedToAnySolver(GoalName))
1152     Возвращает true
1156 Возвращает false
```

<a id="sym-70759"></a>

## UIKRetargeterController::CreateRetargetPose

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 1159 · function

```
FName UIKRetargeterController::CreateRetargetPose(const FName & NewPoseName,const ERetargetSourceOrTarget SourceOrTarget) const
```

AST · строки 1159–1175

```
1161 Объявляет — FScopeLock Lock(&ControllerLock);
1162 Объявляет — FScopedTransaction Transaction(LOCTEXT("CreateRetargetPose", "Create Retarget Pose"));
1163 Объявляет — FScopedReinitializeIKRetargeter Reinitialize(this);
1164 Вызывает Asset->Modify()
1167 Объявляет — const FName UniqueNewPoseName = MakePoseNameUnique(NewPoseName.ToString(), SourceOrTarget);
1168 Вызывает GetRetargetPoses(SourceOrTarget).Add(UniqueNewPoseName)
1171 Объявляет — FName& CurrentRetargetPoseName = SourceOrTarget == ERetargetSourceOrTarget::Source ? Asset->CurrentSourceRetargetPose : Asset->CurrentTargetRetargetPose;
1172 Записывает в CurrentRetargetPoseName значение UniqueNewPoseName
1174 Возвращает UniqueNewPoseName
```

<a id="sym-70760"></a>

## UIKRetargeterController::RemoveRetargetPose

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 1177 · function

```
bool UIKRetargeterController::RemoveRetargetPose(const FName & PoseToRemove,const ERetargetSourceOrTarget SourceOrTarget) const
```

AST · строки 1177–1204

```
1179 Если (PoseToRemove == Asset->GetDefaultPoseName())
1181   Возвращает false
1184 Объявляет — TMap<FName, FIKRetargetPose>& Poses = GetRetargetPoses(SourceOrTarget);
1185 Если (!Poses.Contains(PoseToRemove))
1187   Возвращает false
1190 Объявляет — FScopeLock Lock(&ControllerLock);
1191 Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveRetargetPose", "Remove Retarget Pose"));
1192 Объявляет — FScopedReinitializeIKRetargeter Reinitialize(this);
1193 Вызывает Asset->Modify()
1195 Вызывает Poses.Remove(PoseToRemove)
1198 Если (GetCurrentRetargetPoseName(SourceOrTarget) == PoseToRemove)
1200   Вызывает SetCurrentRetargetPose(UIKRetargeter::GetDefaultPoseName(), SourceOrTarget)
1203 Возвращает true
```

<a id="sym-70761"></a>

## UIKRetargeterController::DuplicateRetargetPose

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 1206 · function

```
FName UIKRetargeterController::DuplicateRetargetPose(const FName PoseToDuplicate,const FName NewPoseName,const ERetargetSourceOrTarget SourceOrTarget) const
```

AST · строки 1206–1231

```
1208 Объявляет — TMap<FName, FIKRetargetPose>& Poses = GetRetargetPoses(SourceOrTarget);
1209 Если (!Poses.Contains(PoseToDuplicate))
1211   Вызывает UE_LOGF(LogIKRigEditor, Warning, "Trying to duplicate pose that does not exist, %ls.", *PoseToDuplicate.ToString())
1212   Возвращает NAME_None
1215 Объявляет — FScopeLock Lock(&ControllerLock);
1216 Объявляет — FScopedTransaction Transaction(LOCTEXT("DuplicateRetargetPose", "Duplicate Retarget Pose"));
1217 Объявляет — FScopedReinitializeIKRetargeter Reinitialize(this);
1218 Вызывает Asset->Modify()
1221 Объявляет — const FName UniqueNewPoseName = MakePoseNameUnique(NewPoseName.ToString(), SourceOrTarget);
1222 Объявляет — FIKRetargetPose& NewPose = Poses.Add(UniqueNewPoseName);
1224 Записывает в NewPose.RootTranslationOffset значение Poses[PoseToDuplicate].RootTranslationOffset
1225 Записывает в NewPose.BoneRotationOffsets значение Poses[PoseToDuplicate].BoneRotationOffsets
1228 Объявляет — FName& CurrentRetargetPoseName = SourceOrTarget == ERetargetSourceOrTarget::Source ? Asset->CurrentSourceRetargetPose : Asset->CurrentTargetRetargetPose;
1229 Записывает в CurrentRetargetPoseName значение UniqueNewPoseName
1230 Возвращает UniqueNewPoseName
```

<a id="sym-70762"></a>

## UIKRetargeterController::RenameRetargetPose

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 1233 · function

```
bool UIKRetargeterController::RenameRetargetPose(const FName OldPoseName,const FName NewPoseName,const ERetargetSourceOrTarget SourceOrTarget) const
```

AST · строки 1233–1274

```
1235 Объявляет — FScopeLock Lock(&ControllerLock);
1238 Если (!GetRetargetPoses(SourceOrTarget).Contains(OldPoseName))
1240   Вызывает UE_LOGF(LogIKRigEditor, Warning, "Trying to rename pose that does not exist, %ls.", *OldPoseName.ToString())
1241   Возвращает false
1245 Если (OldPoseName == UIKRetargeter::GetDefaultPoseName())
1247   Вызывает UE_LOGF(LogIKRigEditor, Warning, "Trying to rename the default pose. This is not allowed.")
1248   Возвращает false
1252 Объявляет — const bool bWasCurrentPose = GetCurrentRetargetPoseName(SourceOrTarget) == OldPoseName;
1254 Объявляет — FScopedTransaction Transaction(LOCTEXT("RenameRetargetPose", "Rename Retarget Pose"));
1255 Объявляет — FScopedReinitializeIKRetargeter Reinitialize(this);
1256 Вызывает Asset->Modify()
1259 Объявляет — const FName UniqueNewPoseName = MakePoseNameUnique(NewPoseName.ToString(), SourceOrTarget);
1262 Объявляет — TMap<FName, FIKRetargetPose>& Poses = GetRetargetPoses(SourceOrTarget);
1263 Объявляет — const FIKRetargetPose OldPoseData = Poses[OldPoseName];
1264 Вызывает Poses.Remove(OldPoseName)
1265 Вызывает Poses.Shrink()
1266 Вызывает Poses.Add(UniqueNewPoseName, OldPoseData)
1269 Если (bWasCurrentPose)
1271   Вызывает SetCurrentRetargetPose(UniqueNewPoseName, SourceOrTarget)
1273 Возвращает true
```

<a id="sym-70763"></a>

## UIKRetargeterController::ResetRetargetPose

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 1276 · function

```
void UIKRetargeterController::ResetRetargetPose(const FName & PoseToReset,const TArray<FName> & BonesToReset,const ERetargetSourceOrTarget SourceOrTarget) const
```

AST · строки 1276–1320

```
1281 Объявляет — FScopeLock Lock(&ControllerLock);
1283 Объявляет — TMap<FName, FIKRetargetPose>& Poses = GetRetargetPoses(SourceOrTarget);
1284 Если (!Poses.Contains(PoseToReset))
1286   Завершает вызов без значения
1289 Объявляет — FIKRetargetPose& PoseToEdit = Poses[PoseToReset];
1291 Объявляет — FScopedReinitializeIKRetargeter Reinitialize(this);
1293 Если (BonesToReset.IsEmpty())
1295   Объявляет — FScopedTransaction Transaction(LOCTEXT("ResetRetargetPose", "Reset Retarget Pose"));
1296   Вызывает Asset->Modify()
1298   Вызывает PoseToEdit.BoneRotationOffsets.Reset()
1299   Записывает в PoseToEdit.RootTranslationOffset значение FVector::ZeroVector
1301 Иначе
1303   Объявляет — FScopedTransaction Transaction(LOCTEXT("ResetRetargetBonePose", "Reset Bone Pose"));
1304   Вызывает Asset->Modify()
1306   Объявляет — const FName RootBoneName = GetPelvisBone(SourceOrTarget);
1307   Перебор — for (const FName& BoneToReset : BonesToReset)
1309     Если (PoseToEdit.BoneRotationOffsets.Contains(BoneToReset))
1311       Вызывает PoseToEdit.BoneRotationOffsets.Remove(BoneToReset)
1314     Если (BoneToReset == RootBoneName)
1316       Записывает в PoseToEdit.RootTranslationOffset значение FVector::ZeroVector
```

<a id="sym-70764"></a>

## UIKRetargeterController::GetCurrentRetargetPoseName

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 1322 · function

```
FName UIKRetargeterController::GetCurrentRetargetPoseName(const ERetargetSourceOrTarget SourceOrTarget) const
```

AST · строки 1322–1326

```
1324 Объявляет — FScopeLock Lock(&ControllerLock);
1325 Возвращает SourceOrTarget == ERetargetSourceOrTarget::Source ? GetAsset()->CurrentSourceRetargetPose : GetAsset()->CurrentTargetRetargetPose
```

<a id="sym-70765"></a>

## UIKRetargeterController::SetCurrentRetargetPose

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 1328 · function

```
bool UIKRetargeterController::SetCurrentRetargetPose(FName NewCurrentPose,const ERetargetSourceOrTarget SourceOrTarget) const
```

AST · строки 1328–1345

```
1330 Объявляет — FScopeLock Lock(&ControllerLock);
1332 Объявляет — const TMap<FName, FIKRetargetPose>& Poses = GetRetargetPoses(SourceOrTarget);
1333 Если (!Poses.Contains(NewCurrentPose))
1335   Вызывает UE_LOGF(LogIKRigEditor, Warning, "Trying to set current pose to a pose that does not exist, %ls.", *NewCurrentPose.ToString())
1336   Возвращает false
1339 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetCurrentPose", "Set Current Pose"));
1340 Объявляет — FScopedReinitializeIKRetargeter Reinitialize(this);
1341 Вызывает Asset->Modify()
1342 Объявляет — FName& CurrentPose = SourceOrTarget == ERetargetSourceOrTarget::Source ? Asset->CurrentSourceRetargetPose : Asset->CurrentTargetRetargetPose;
1343 Записывает в CurrentPose значение NewCurrentPose
1344 Возвращает true
```

<a id="sym-70766"></a>

## UIKRetargeterController::GetRetargetPoses

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 1347 · function

```
TMap<FName,FIKRetargetPose> & UIKRetargeterController::GetRetargetPoses(const ERetargetSourceOrTarget SourceOrTarget) const
```

Границы Ctags · строки 1347–1351

```
1349 Объявляет — FScopeLock Lock(&ControllerLock);
1350 Возвращает SourceOrTarget == ERetargetSourceOrTarget::Source ? GetAsset()->SourceRetargetPoses : GetAsset()->TargetRetargetPoses
```

<a id="sym-70767"></a>

## UIKRetargeterController::GetCurrentRetargetPose

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 1353 · function

```
FIKRetargetPose & UIKRetargeterController::GetCurrentRetargetPose(const ERetargetSourceOrTarget SourceOrTarget) const
```

Границы Ctags · строки 1353–1357

```
1355 Объявляет — FScopeLock Lock(&ControllerLock);
1356 Возвращает GetRetargetPoses(SourceOrTarget)[GetCurrentRetargetPoseName(SourceOrTarget)]
```

<a id="sym-70768"></a>

## UIKRetargeterController::SetRotationOffsetForRetargetPoseBone

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 1359 · function

```
void UIKRetargeterController::SetRotationOffsetForRetargetPoseBone(const FName & BoneName,const FQuat & RotationOffset,const ERetargetSourceOrTarget SourceOrTarget) const
```

AST · строки 1359–1379

```
1364 Объявляет — FScopeLock Lock(&ControllerLock);
1367 Объявляет — FIKRetargetPose& Pose = GetCurrentRetargetPose(SourceOrTarget);
1368 Вызывает Pose.SetDeltaRotationForBone(BoneName, RotationOffset)
1371 Если (USkeletalMesh* SkeletalMesh = GetAsset()->GetPreviewMesh(SourceOrTarget))
1373   Объявляет — TWeakPtr<const FIKRigSkeleton> IKRigSkeleton = GetCachedIKRigSkeleton(SkeletalMesh);
1374   Если (IKRigSkeleton.IsValid())
1376     Вызывает Pose.SortHierarchically(*IKRigSkeleton.Pin().Get())
```

<a id="sym-70769"></a>

## UIKRetargeterController::GetRotationOffsetForRetargetPoseBone

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 1381 · function

```
FQuat UIKRetargeterController::GetRotationOffsetForRetargetPoseBone(const FName & BoneName,const ERetargetSourceOrTarget SourceOrTarget) const
```

AST · строки 1381–1394

```
1385 Объявляет — FScopeLock Lock(&ControllerLock);
1387 Объявляет — TMap<FName, FQuat>& BoneOffsets = GetCurrentRetargetPose(SourceOrTarget).BoneRotationOffsets;
1388 Если (!BoneOffsets.Contains(BoneName))
1390   Возвращает FQuat::Identity
1393 Возвращает BoneOffsets[BoneName]
```

<a id="sym-70770"></a>

## UIKRetargeterController::SetRootOffsetInRetargetPose

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 1396 · function

```
void UIKRetargeterController::SetRootOffsetInRetargetPose(const FVector & TranslationOffset,const ERetargetSourceOrTarget SourceOrTarget) const
```

AST · строки 1396–1402

```
1400 Объявляет — FScopeLock Lock(&ControllerLock);
1401 Вызывает GetCurrentRetargetPose(SourceOrTarget).AddToRootTranslationDelta(TranslationOffset)
```

<a id="sym-70771"></a>

## UIKRetargeterController::GetRootOffsetInRetargetPose

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 1404 · function

```
FVector UIKRetargeterController::GetRootOffsetInRetargetPose(const ERetargetSourceOrTarget SourceOrTarget) const
```

AST · строки 1404–1409

```
1407 Объявляет — FScopeLock Lock(&ControllerLock);
1408 Возвращает GetCurrentRetargetPose(SourceOrTarget).GetRootTranslationDelta()
```

<a id="sym-70772"></a>

## UIKRetargeterController::AutoAlignAllBones

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 1411 · function

```
void UIKRetargeterController::AutoAlignAllBones(ERetargetSourceOrTarget SourceOrTarget,const ERetargetAutoAlignMethod Method) const
```

AST · строки 1411–1430

```
1414 Объявляет — constexpr bool bShouldTransact = true;
1415 Объявляет — FScopedTransaction Transaction(LOCTEXT("AutoAlignAllBones", "Auto Align All Bones"), bShouldTransact);
1416 Вызывает Asset->Modify()
1418 Объявляет — FScopedReinitializeIKRetargeter Reinitialize(this);
1421 Вызывает ResetRetargetPose(GetCurrentRetargetPoseName(SourceOrTarget), TArray<FName>(), SourceOrTarget)
1424 Объявляет — constexpr bool bSuppressWarnings = true;
1425 Вызывает AutoPoseGenerator.Get()->AlignBones( TArray<FName>(), // empty list means "all bones" Method, SourceOrTarget, bSuppressWarnings)
```

<a id="sym-70773"></a>

## UIKRetargeterController::AutoAlignBones

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 1432 · function

```
void UIKRetargeterController::AutoAlignBones(const TArray<FName> & BonesToAlign,const ERetargetAutoAlignMethod Method,ERetargetSourceOrTarget SourceOrTarget) const
```

AST · строки 1432–1451

```
1438 Объявляет — constexpr bool bShouldTransact = true;
1439 Объявляет — FScopedTransaction Transaction(LOCTEXT("AutoAlignBones", "Auto Align Bones"), bShouldTransact);
1440 Вызывает Asset->Modify()
1442 Объявляет — FScopedReinitializeIKRetargeter Reinitialize(this);
1445 Объявляет — constexpr bool bSuppressWarnings = false;
1446 Вызывает AutoPoseGenerator.Get()->AlignBones( BonesToAlign, Method, SourceOrTarget, bSuppressWarnings)
```

<a id="sym-70774"></a>

## UIKRetargeterController::SnapBoneToGround

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 1453 · function

```
void UIKRetargeterController::SnapBoneToGround(FName ReferenceBone,ERetargetSourceOrTarget SourceOrTarget)
```

AST · строки 1453–1461

```
1456 Объявляет — constexpr bool bShouldTransact = true;
1457 Объявляет — FScopedTransaction Transaction(LOCTEXT("SnapBoneToGround", "Snap Bone to Ground"), bShouldTransact);
1458 Вызывает Asset->Modify()
1460 Вызывает AutoPoseGenerator.Get()->SnapToGround(ReferenceBone, SourceOrTarget)
```

<a id="sym-70775"></a>

## UIKRetargeterController::MakePoseNameUnique

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 1463 · function

```
FName UIKRetargeterController::MakePoseNameUnique(const FString & PoseName,const ERetargetSourceOrTarget SourceOrTarget) const
```

AST · строки 1463–1480

```
1465 Объявляет — FString UniqueName = PoseName;
1467 Если (UniqueName.IsEmpty())
1469   Записывает в UniqueName значение Asset->GetDefaultPoseName().ToString()
1472 Объявляет — int32 Suffix = 1;
1473 Объявляет — const TMap<FName, FIKRetargetPose>& Poses = GetRetargetPoses(SourceOrTarget);
1474 Цикл с условием — while (Poses.Contains(FName(UniqueName)))
1476   Записывает в UniqueName значение PoseName + "_" + FString::FromInt(Suffix)
1477   Операция — ++Suffix
1479 Возвращает FName(UniqueName)
```

<a id="sym-70776"></a>

## UIKRetargeterController::GetCachedIKRigSkeleton

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 1482 · function

```
TWeakPtr<const FIKRigSkeleton> UIKRetargeterController::GetCachedIKRigSkeleton(const USkeletalMesh * InSkeletalMesh) const
```

AST · строки 1482–1498

```
1484 Если (!InSkeletalMesh)
1486   Возвращает nullptr
1489 Если (TSharedPtr<FIKRigSkeleton>* IKRigSkeleton = CachedSkeletons.Find(InSkeletalMesh))
1491   Возвращает IKRigSkeleton->ToWeakPtr()
1494 Объявляет — TSharedPtr<FIKRigSkeleton>& NewIKRigSkeleton = CachedSkeletons.Add(InSkeletalMesh);
1495 Записывает в NewIKRigSkeleton значение MakeShared<FIKRigSkeleton>()
1496 Вызывает NewIKRigSkeleton->SetInputSkeleton(InSkeletalMesh, TArray<FName>() /*ExcludedBones*/)
1497 Возвращает NewIKRigSkeleton.ToWeakPtr()
```

<a id="sym-70777"></a>

## UIKRetargeterController::AddNewRetargetOverrideSet

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 1500 · function

```
FName UIKRetargeterController::AddNewRetargetOverrideSet(FName InOverrideSetName)
```

AST · строки 1500–1524

```
1502 Объявляет — constexpr bool bShouldTransact = true;
1503 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddNewRetargetOverrideSet", "Add New Retarget Override Set"), bShouldTransact);
1504 Вызывает Asset->Modify()
1506 Объявляет — const FName UniqueName = GetUniqueOverrideSetName(InOverrideSetName);
1507 Объявляет — FRetargetOverrideSet& NewSet = Asset->OverrideSets.Add(UniqueName);
1508 Записывает в NewSet.Name значение UniqueName
1511 Объявляет — int32 MaxDisplayOrder = -1;
1512 Перебор — for (const TTuple<FName, FRetargetOverrideSet>& Entry : Asset->GetOverrideSets())
1514   Если (Entry.Value.ParentName == NAME_None && Entry.Value.DisplayOrder > MaxDisplayOrder)
1516     Записывает в MaxDisplayOrder значение Entry.Value.DisplayOrder
1519 Записывает в NewSet.DisplayOrder значение MaxDisplayOrder + 1
1521 Вызывает PostEditOverrideSets()
1523 Возвращает UniqueName
```

<a id="sym-70778"></a>

## UIKRetargeterController::DuplicateRetargetOverrideSet

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 1526 · function

```
FName UIKRetargeterController::DuplicateRetargetOverrideSet(FName InOverrideSetName)
```

AST · строки 1526–1564

```
1528 Объявляет — const FRetargetOverrideSet* SourceSet = FindOverrideSet(InOverrideSetName);
1529 Если (!SourceSet)
1531   Возвращает NAME_None
1535 Объявляет — const FName SourceParentName = SourceSet->ParentName;
1536 Объявляет — const bool bSourceActiveByDefault = SourceSet->bActiveByDefault;
1537 Объявляет — const TArray<FRetargetOpOverrides> SourceOpOverrides = SourceSet->OpOverrides;
1539 Объявляет — constexpr bool bShouldTransact = true;
1540 Объявляет — FScopedTransaction Transaction(LOCTEXT("DuplicateRetargetOverrideSet", "Duplicate Retarget Override Set"), bShouldTransact);
1541 Вызывает Asset->Modify()
1543 Объявляет — const FName UniqueName = GetUniqueOverrideSetName(InOverrideSetName);
1544 Объявляет — FRetargetOverrideSet& NewSet = Asset->OverrideSets.Add(UniqueName);
1545 Записывает в NewSet.Name значение UniqueName
1546 Записывает в NewSet.ParentName значение SourceParentName
1547 Записывает в NewSet.bActiveByDefault значение bSourceActiveByDefault
1548 Записывает в NewSet.OpOverrides значение SourceOpOverrides
1551 Объявляет — int32 MaxDisplayOrder = -1;
1552 Перебор — for (const TTuple<FName, FRetargetOverrideSet>& Entry : Asset->GetOverrideSets())
1554   Если (Entry.Value.ParentName == SourceParentName && Entry.Value.DisplayOrder > MaxDisplayOrder)
1556     Записывает в MaxDisplayOrder значение Entry.Value.DisplayOrder
1559 Записывает в NewSet.DisplayOrder значение MaxDisplayOrder + 1
1561 Вызывает PostEditOverrideSets()
1563 Возвращает UniqueName
```

<a id="sym-70779"></a>

## UIKRetargeterController::ReorderOverrideSet

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 1566 · function

```
void UIKRetargeterController::ReorderOverrideSet(FName InSetToMove,FName InTargetSet,bool bInsertAfter)
```

AST · строки 1566–1619

```
1568 Если (InSetToMove == InTargetSet)
1570   Завершает вызов без значения
1573 Объявляет — FRetargetOverrideSet* SetToMove = FindOverrideSet(InSetToMove);
1574 Объявляет — FRetargetOverrideSet* TargetSet = FindOverrideSet(InTargetSet);
1575 Если (!SetToMove || !TargetSet)
1577   Завершает вызов без значения
1580 Объявляет — constexpr bool bShouldTransact = true;
1581 Объявляет — FScopedTransaction Transaction(LOCTEXT("ReorderOverrideSet", "Reorder Override Set"), bShouldTransact);
1582 Вызывает Asset->Modify()
1585 Объявляет — const FName TargetParent = TargetSet->ParentName;
1586 Записывает в SetToMove->ParentName значение TargetParent
1589 Объявляет — TArray<FName> SiblingOrder;
1590 Перебор — for (const TTuple<FName, FRetargetOverrideSet>& Entry : Asset->GetOverrideSets())
1592   Если (Entry.Value.ParentName == TargetParent && Entry.Key != InSetToMove)
1594     Вызывает SiblingOrder.Add(Entry.Key)
1597 Вызывает SiblingOrder.Sort([this](const FName& A, const FName& B) { const FRetargetOverrideSet* SetA = FindOverrideSet(A); const FRetargetOverrideSet* SetB = FindOverrideSet(B); return SetA && SetB && SetA->DisplayOrder < SetB->DisplayOrder; })
1605 Объявляет — const int32 TargetIdx = SiblingOrder.IndexOfByKey(InTargetSet);
1606 Объявляет — const int32 InsertIdx = bInsertAfter ? TargetIdx + 1 : TargetIdx;
1607 Вызывает SiblingOrder.Insert(InSetToMove, FMath::Clamp(InsertIdx, 0, SiblingOrder.Num()))
1610 Цикл — for (int32 Index = 0; Index < SiblingOrder.Num(); ++Index)
1612   Если (FRetargetOverrideSet* Set = FindOverrideSet(SiblingOrder[Index]))
1614     Записывает в Set->DisplayOrder значение Index
1618 Вызывает PostEditOverrideSets()
```

<a id="sym-70780"></a>

## UIKRetargeterController::ReorderOverrideSet::__anonc64569520702

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 1598 · function

```
UIKRetargeterController::ReorderOverrideSet::__anonc64569520702(const FName& A, const FName& B)
```

Лямбда AST · строки 1598–1602

```
1597 Захват лямбды — [this]
1599 Объявляет — const FRetargetOverrideSet* SetA = FindOverrideSet(A);
1600 Объявляет — const FRetargetOverrideSet* SetB = FindOverrideSet(B);
1601 Возвращает SetA && SetB && SetA->DisplayOrder < SetB->DisplayOrder
```

<a id="sym-70781"></a>

## UIKRetargeterController::RemoveRetargetOverrideSet

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 1621 · function

```
bool UIKRetargeterController::RemoveRetargetOverrideSet(FName InOverrideSetName)
```

AST · строки 1621–1637

```
1623 Если (!Asset->OverrideSets.Contains(InOverrideSetName))
1625   Возвращает false
1628 Объявляет — constexpr bool bShouldTransact = true;
1629 Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveRetargetOverrideSet", "Remove Retarget Override Set"), bShouldTransact);
1630 Вызывает Asset->Modify()
1632 Вызывает Asset->OverrideSets.Remove(InOverrideSetName)
1634 Вызывает PostEditOverrideSets()
1636 Возвращает true
```

<a id="sym-70782"></a>

## UIKRetargeterController::RenameRetargetOverrideSet

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 1639 · function

```
bool UIKRetargeterController::RenameRetargetOverrideSet(FName InOverrideSetName,FName InNewName)
```

AST · строки 1639–1678

```
1641 Объявляет — FString CleanString = InNewName.ToString().TrimStartAndEnd();
1642 Записывает в CleanString значение SlugStringForValidName(CleanString)
1643 Записывает в InNewName значение FName(CleanString)
1645 Если (InOverrideSetName == InNewName || InNewName == NAME_None)
1647   Возвращает false
1650 Объявляет — FRetargetOverrideSet* SetToRename = Asset->OverrideSets.Find(InOverrideSetName);
1651 Если (!SetToRename || Asset->OverrideSets.Contains(InNewName))
1653   Возвращает false
1656 Объявляет — constexpr bool bShouldTransact = true;
1657 Объявляет — FScopedTransaction Transaction(LOCTEXT("RenameRetargetOverrideSet", "Rename Retarget Override Set"), bShouldTransact);
1658 Вызывает Asset->Modify()
1660 Объявляет — FRetargetOverrideSet TempValue = MoveTemp(*SetToRename);
1661 Вызывает Asset->OverrideSets.Remove(InOverrideSetName)
1663 Объявляет — const FName NewName = GetUniqueOverrideSetName(InNewName);
1664 Записывает в TempValue.Name значение NewName
1665 Вызывает Asset->OverrideSets.Add(NewName, MoveTemp(TempValue))
1668 Перебор — for (TTuple<FName, FRetargetOverrideSet>& It : Asset->OverrideSets)
1670   Если (It.Value.ParentName == InOverrideSetName)
1672     Записывает в It.Value.ParentName значение NewName
1676 Вызывает PostEditOverrideSets()
1677 Возвращает true
```

<a id="sym-70783"></a>

## UIKRetargeterController::SetParentOverrideSet

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 1680 · function

```
bool UIKRetargeterController::SetParentOverrideSet(FName InOverrideSetName,FName InParentName)
```

AST · строки 1680–1718

```
1682 Если (InOverrideSetName == InParentName)
1684   Возвращает false
1687 Объявляет — FRetargetOverrideSet* SetToReparent = Asset->OverrideSets.Find(InOverrideSetName);
1688 Если (!SetToReparent)
1690   Возвращает false
1693 Если (InParentName != NAME_None && !Asset->OverrideSets.Contains(InParentName))
1695   Возвращает false
1698 Объявляет — constexpr bool bShouldTransact = true;
1699 Объявляет — FScopedTransaction Transaction(LOCTEXT("ReparentRetargetOverrideSet", "Reparent Retarget Override Set"), bShouldTransact);
1700 Вызывает Asset->Modify()
1703 Объявляет — const TArray<FName> AllChildren = GetAllChildrenOverrideSets(InOverrideSetName);
1704 Если (AllChildren.Contains(InParentName))
1706   Объявляет — const TArray<FName> ChildrenToMove = GetDirectChildrenOverrideSets(InOverrideSetName);
1707   Объявляет — const FName GrandParent = GetParentOverrideSet(InOverrideSetName);
1708   Перебор — for (const FName& ChildName : ChildrenToMove)
1710     Записывает в Asset->OverrideSets[ChildName].ParentName значение GrandParent
1714 Записывает в SetToReparent->ParentName значение InParentName
1715 Вызывает PostEditOverrideSets()
1717 Возвращает true
```

<a id="sym-70784"></a>

## UIKRetargeterController::GetParentOverrideSet

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 1720 · function

```
FName UIKRetargeterController::GetParentOverrideSet(FName InOverrideSetName)
```

AST · строки 1720–1724

```
1722 Объявляет — const FRetargetOverrideSet* OverrideSet = Asset->OverrideSets.Find(InOverrideSetName);
1723 Возвращает OverrideSet ? OverrideSet->ParentName : NAME_None
```

<a id="sym-70785"></a>

## UIKRetargeterController::GetUniqueOverrideSetName

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 1726 · function

```
FName UIKRetargeterController::GetUniqueOverrideSetName(const FName InNameToMakeUnique) const
```

AST · строки 1726–1742

```
1728 Объявляет — auto NameInUse = [this](const FName& Name) { return Asset->OverrideSets.Contains(Name); };
1730 Если (!NameInUse(InNameToMakeUnique))
1732   Возвращает InNameToMakeUnique
1735 Объявляет — int32 Number = InNameToMakeUnique.GetNumber() + 1;
1736 Цикл с условием — while(NameInUse(FName(InNameToMakeUnique, Number)))
1738   Операция — Number++
1741 Возвращает FName(InNameToMakeUnique, Number)
```

<a id="sym-70786"></a>

## UIKRetargeterController::GetUniqueOverrideSetName::__anonc64569520802

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 1728 · function

```
UIKRetargeterController::GetUniqueOverrideSetName::__anonc64569520802(const FName& Name)
```

Лямбда AST · строки 1728–1728

```
1728 Захват лямбды — [this]
1728 Возвращает Asset->OverrideSets.Contains(Name)
```

<a id="sym-70787"></a>

## UIKRetargeterController::GetAllOverrideSets

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 1744 · function

```
const TMap<FName,FRetargetOverrideSet> & UIKRetargeterController::GetAllOverrideSets() const
```

Границы Ctags · строки 1744–1747

```
1746 Возвращает Asset->OverrideSets
```

<a id="sym-70788"></a>

## UIKRetargeterController::FindOverrideSet

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 1749 · function

```
FRetargetOverrideSet * UIKRetargeterController::FindOverrideSet(const FName InOverrideSetName) const
```

Возвращает результат Asset->OverrideSets.Find с аргументами InOverrideSetName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1749–1752

```
1751 Возвращает Asset->OverrideSets.Find(InOverrideSetName)
```

<a id="sym-70789"></a>

## UIKRetargeterController::GetAllChildrenOverrideSets

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 1754 · function

```
const TArray<FName> UIKRetargeterController::GetAllChildrenOverrideSets(const FName InOverrideSetName) const
```

AST · строки 1754–1774

```
1756 Объявляет — TArray<FName> AllChildren;
1758 Объявляет — TArray<FName> Stack;
1759 Вызывает Stack.Push(InOverrideSetName)
1760 Цикл с условием — while (!Stack.IsEmpty())
1762   Объявляет — FName CurrentParent = Stack.Pop(EAllowShrinking::No);
1763   Перебор — for (const TTuple<FName, FRetargetOverrideSet>& OverrideSetPair : Asset->OverrideSets)
1765     Если (OverrideSetPair.Value.ParentName == CurrentParent)
1767       Вызывает AllChildren.Add(OverrideSetPair.Key)
1768       Вызывает Stack.Push(OverrideSetPair.Key)
1773 Возвращает AllChildren
```

<a id="sym-70790"></a>

## UIKRetargeterController::GetDirectChildrenOverrideSets

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 1776 · function

```
const TArray<FName> UIKRetargeterController::GetDirectChildrenOverrideSets(const FName InOverrideSetName) const
```

AST · строки 1776–1787

```
1778 Объявляет — TArray<FName> Children;
1779 Перебор — for (const TTuple<FName, FRetargetOverrideSet>& OverrideSetPair : Asset->OverrideSets)
1781   Если (OverrideSetPair.Value.ParentName == InOverrideSetName)
1783     Вызывает Children.Add(OverrideSetPair.Key)
1786 Возвращает Children
```

<a id="sym-70791"></a>

## UIKRetargeterController::FindOpOverrides

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 1789 · function

```
FRetargetOpOverrides * UIKRetargeterController::FindOpOverrides(const FName InOverrideSetName,const FName InOpName) const
```

AST · строки 1789–1805

```
1791 Объявляет — FRetargetOverrideSet* OverrideSet = FindOverrideSet(InOverrideSetName);
1792 Если (!OverrideSet)
1794   Возвращает nullptr
1797 Перебор — for (FRetargetOpOverrides& OpOverrides : OverrideSet->OpOverrides)
1799   Если (OpOverrides.OpName == InOpName)
1801     Возвращает &OpOverrides
1804 Возвращает nullptr
```

<a id="sym-70792"></a>

## UIKRetargeterController::FindPropertyOverride

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 1807 · function

```
FRetargetOpPropertyOverride * UIKRetargeterController::FindPropertyOverride(const FName InOverrideSetName,const FName InOpName,const FString & InPropertyPath) const
```

AST · строки 1807–1819

```
1812 Объявляет — FRetargetOpOverrides* OpOverrides = FindOpOverrides(InOverrideSetName, InOpName);
1813 Если (!OpOverrides)
1815   Возвращает nullptr
1818 Возвращает OpOverrides->FindPropertyOverride(InPropertyPath)
```

<a id="sym-70793"></a>

## UIKRetargeterController::AddOpOverrides

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 1821 · function

```
FRetargetOpOverrides * UIKRetargeterController::AddOpOverrides(const FName InOverrideSetName,const FName InOpName) const
```

AST · строки 1821–1850

```
1823 Объявляет — FRetargetOverrideSet* OverrideSet = FindOverrideSet(InOverrideSetName);
1824 Если (!OverrideSet)
1826   Возвращает nullptr
1829 Если (FRetargetOpOverrides* Existing = FindOpOverrides(InOverrideSetName, InOpName))
1831   Возвращает Existing
1834 Объявляет — FIKRetargetOpBase* Op = GetRetargetOpByName(InOpName);
1835 Если (!Op)
1837   Возвращает nullptr
1840 Объявляет — constexpr bool bShouldTransact = true;
1841 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddOpOverrides", "Added Op Overrides to Set"), bShouldTransact);
1842 Вызывает Asset->Modify()
1844 Объявляет — FRetargetOpOverrides& NewOpOverrides = OverrideSet->OpOverrides.AddDefaulted_GetRef();
1845 Записывает в NewOpOverrides.OpName значение InOpName
1846 Записывает в NewOpOverrides.ScriptStruct значение const_cast<UScriptStruct*>(Op->GetSettingsType())
1848 Вызывает PostEditOverrideSets()
1849 Возвращает &NewOpOverrides
```

<a id="sym-70794"></a>

## UIKRetargeterController::RemoveOpOverrides

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 1852 · function

```
bool UIKRetargeterController::RemoveOpOverrides(const FName InOverrideSetName,const FName InOpName) const
```

AST · строки 1852–1874

```
1854 Объявляет — FRetargetOverrideSet* OverrideSet = FindOverrideSet(InOverrideSetName);
1855 Если (!OverrideSet)
1857   Возвращает false
1860 Объявляет — int32 Index = OverrideSet->OpOverrides.IndexOfByPredicate([&](const FRetargetOpOverrides& O) { return O.OpName == InOpName; });
1861 Если (Index == INDEX_NONE)
1863   Возвращает false
1866 Объявляет — constexpr bool bShouldTransact = true;
1867 Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveOpOverrides", "Removed Op Overrides from Set"), bShouldTransact);
1868 Вызывает Asset->Modify()
1870 Вызывает OverrideSet->OpOverrides.RemoveAt(Index)
1872 Вызывает PostEditOverrideSets()
1873 Возвращает true
```

<a id="sym-70795"></a>

## UIKRetargeterController::RemoveOpOverrides::__anonc64569520902

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 1860 · function

```
UIKRetargeterController::RemoveOpOverrides::__anonc64569520902(const FRetargetOpOverrides& O)
```

Лямбда AST · строки 1860–1860

```
1860 Захват лямбды — [&]
1860 Возвращает O.OpName == InOpName
```

<a id="sym-70796"></a>

## UIKRetargeterController::UpdateOverrideValue

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 1876 · function

```
bool UIKRetargeterController::UpdateOverrideValue(const FName InOverrideSetName,const FName InOpName,const FString & InPropertyPath,const FStructOnScope & InNewValue,const bool bShouldTransact) const
```

AST · строки 1876–1911

```
1883 Объявляет — FRetargetOpOverrides* OpOverrides = FindOpOverrides(InOverrideSetName, InOpName);
1884 Если (!OpOverrides)
1886   Возвращает false
1889 Объявляет — FRetargetOpPropertyOverride* PropertyOverride = OpOverrides->FindPropertyOverride(InPropertyPath);
1890 Если (!PropertyOverride)
1892   Возвращает false
1895 Если (bShouldTransact)
1897   Объявляет — FScopedTransaction Transaction(LOCTEXT("UpdateOverrideValue", "Edit Override Value"), bShouldTransact);
1898   Вызывает Asset->Modify()
1901 Объявляет — const UStruct* BaseStruct = InNewValue.GetStruct();
1902 Объявляет — const UScriptStruct* ScriptStruct = CastChecked<UScriptStruct>(BaseStruct);
1903 Вызывает OpOverrides->UpdateOverrideValue(*PropertyOverride, InNewValue.GetStructMemory(), ScriptStruct)
1905 Если (bShouldTransact)
1907   Вызывает PostEditOverrideSets()
1910 Возвращает true
```

<a id="sym-70797"></a>

## UIKRetargeterController::BindPropertyOverrideToCurve

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 1913 · function

```
bool UIKRetargeterController::BindPropertyOverrideToCurve(const FName & InCurveName,const FName InOverrideSetName,const FName InOpName,const FString & InPropertyPath) const
```

AST · строки 1913–1939

```
1919 Объявляет — FRetargetOpPropertyOverride* PropertyOverride = FindPropertyOverride(InOverrideSetName, InOpName, InPropertyPath);
1920 Если (!PropertyOverride)
1922   Возвращает false
1925 Если (!CanPropertyOverrideBindToCurve(InOpName, InPropertyPath))
1927   Возвращает false
1930 Объявляет — constexpr bool bShouldTransact = true;
1931 Объявляет — FScopedTransaction Transaction(LOCTEXT("BindCurveToProperty", "Edited Property Override Curve Binding"), bShouldTransact);
1932 Вызывает Asset->Modify()
1934 Вызывает PropertyOverride->SetBoundCurveName(InCurveName)
1935 Вызывает PropertyOverride->SetBoundVariableName(NAME_None)
1937 Вызывает PostEditOverrideSets()
1938 Возвращает true
```

<a id="sym-70798"></a>

## UIKRetargeterController::BindPropertyOverrideToVariable

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 1941 · function

```
bool UIKRetargeterController::BindPropertyOverrideToVariable(const FName InVariableName,const FName InOverrideSetName,const FName InOpName,const FString & InPropertyPath) const
```

AST · строки 1941–1984

```
1947 Объявляет — FProperty* OverrideProperty = GetPropertyForOverride(InOpName, InPropertyPath);
1948 Если (!OverrideProperty)
1950   Возвращает false
1955 Если (InVariableName != NAME_None)
1957   Объявляет — const FProperty* VariableProperty = GetVariableProperty(InVariableName);
1958   Если (!VariableProperty)
1960     Возвращает false
1963   Если (!IsPropertyCompatibleForBinding(OverrideProperty, VariableProperty))
1965     Возвращает false
1969 Объявляет — FRetargetOpPropertyOverride* PropertyOverride = FindPropertyOverride(InOverrideSetName, InOpName, InPropertyPath);
1970 Если (!PropertyOverride)
1972   Возвращает false
1975 Объявляет — constexpr bool bShouldTransact = true;
1976 Объявляет — FScopedTransaction Transaction(LOCTEXT("BindVariableToProperty", "Edited Property Override Variable Binding"), bShouldTransact);
1977 Вызывает Asset->Modify()
1979 Вызывает PropertyOverride->SetBoundVariableName(InVariableName)
1980 Вызывает PropertyOverride->SetBoundCurveName(NAME_None)
1982 Вызывает PostEditOverrideSets()
1983 Возвращает true
```

<a id="sym-70799"></a>

## UIKRetargeterController::ClearPropertyOverrideBinding

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 1986 · function

```
bool UIKRetargeterController::ClearPropertyOverrideBinding(const FName InOverrideSetName,const FName InOpName,const FString & InPropertyPath) const
```

AST · строки 1986–2008

```
1988 Объявляет — FRetargetOpPropertyOverride* PropertyOverride = FindPropertyOverride(InOverrideSetName, InOpName, InPropertyPath);
1989 Если (!PropertyOverride)
1991   Возвращает false
1994 Если (PropertyOverride->GetBoundCurveName() == NAME_None && PropertyOverride->GetBoundVariableName() == NAME_None)
1996   Возвращает false
1999 Объявляет — constexpr bool bShouldTransact = true;
2000 Объявляет — FScopedTransaction Transaction(LOCTEXT("ClearPropertyBinding", "Clear Override Binding"), bShouldTransact);
2001 Вызывает Asset->Modify()
2003 Вызывает PropertyOverride->SetBoundVariableName(NAME_None)
2004 Вызывает PropertyOverride->SetBoundCurveName(NAME_None)
2006 Вызывает PostEditOverrideSets()
2007 Возвращает true
```

<a id="sym-70800"></a>

## UIKRetargeterController::CanPropertyOverrideBindToCurve

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 2010 · function

```
bool UIKRetargeterController::CanPropertyOverrideBindToCurve(const FName InOpName,const FString & InPropertyPath) const
```

AST · строки 2010–2021

```
2014 Объявляет — FProperty* OverrideProperty = GetPropertyForOverride(InOpName, InPropertyPath);
2015 Если (!OverrideProperty)
2017   Возвращает false
2020 Возвращает OverrideProperty->IsA<FNumericProperty>()
```

<a id="sym-70801"></a>

## UIKRetargeterController::AddPropertyOverrideToOp

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 2023 · function

```
bool UIKRetargeterController::AddPropertyOverrideToOp(const FName InOverrideSetName,const FName InOpName,const FString & InPropertyPath) const
```

AST · строки 2023–2048

```
2025 Объявляет — FIKRetargetOpBase* Op = GetRetargetOpByName(InOpName);
2026 Если (!Op)
2028   Возвращает false
2031 Объявляет — FRetargetOpOverrides* OpOverrides = AddOpOverrides(InOverrideSetName, InOpName);
2032 Если (!OpOverrides)
2034   Возвращает false
2037 Объявляет — const uint8* SettingsPtr = reinterpret_cast<const uint8*>(Op->GetSettings());
2038 Объявляет — const UScriptStruct* SettingsStruct = Op->GetSettingsType();
2040 Объявляет — constexpr bool bShouldTransact = true;
2041 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddPropertyOverride", "Added Property Override"), bShouldTransact);
2042 Вызывает Asset->Modify()
2044 Объявляет — const bool bWasAdded = OpOverrides->AddPropertyOverride(InPropertyPath, SettingsPtr, SettingsStruct, false);
2046 Вызывает PostEditOverrideSets()
2047 Возвращает bWasAdded
```

<a id="sym-70802"></a>

## UIKRetargeterController::RemovePropertyOverrideFromOp

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 2050 · function

```
bool UIKRetargeterController::RemovePropertyOverrideFromOp(const FName InOverrideSetName,const FName InOpName,const FString & InPropertyPath) const
```

AST · строки 2050–2072

```
2052 Объявляет — FRetargetOpOverrides* OpOverrides = FindOpOverrides(InOverrideSetName, InOpName);
2053 Если (!OpOverrides)
2055   Возвращает false
2058 Объявляет — constexpr bool bShouldTransact = true;
2059 Объявляет — FScopedTransaction Transaction(LOCTEXT("RemovePropertyOverride", "Removed Property Override"), bShouldTransact);
2060 Вызывает Asset->Modify()
2062 Объявляет — const bool bWasRemoved = OpOverrides->RemovePropertyOverride(InPropertyPath);
2065 Если (OpOverrides->GetNumPropertyOverrides() == 0)
2067   Вызывает RemoveOpOverrides(InOverrideSetName, InOpName)
2070 Вызывает PostEditOverrideSets()
2071 Возвращает bWasRemoved
```

<a id="sym-70803"></a>

## UIKRetargeterController::RemoveAllPropertyOverridesFromSet

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 2074 · function

```
bool UIKRetargeterController::RemoveAllPropertyOverridesFromSet(const FName InOverrideSetName) const
```

AST · строки 2074–2090

```
2076 Объявляет — FRetargetOverrideSet* OverrideSet = FindOverrideSet(InOverrideSetName);
2077 Если (!OverrideSet)
2079   Возвращает false
2082 Объявляет — constexpr bool bShouldTransact = true;
2083 Объявляет — FScopedTransaction Transaction(LOCTEXT("ClearOverrideSet", "Clear Override Set"), bShouldTransact);
2084 Вызывает Asset->Modify()
2086 Вызывает OverrideSet->OpOverrides.Empty()
2088 Вызывает PostEditOverrideSets()
2089 Возвращает true
```

<a id="sym-70804"></a>

## UIKRetargeterController::SetOverrideSetActiveByDefault

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 2092 · function

```
bool UIKRetargeterController::SetOverrideSetActiveByDefault(const FName InOverrideSetName,const bool bActiveByDefault) const
```

AST · строки 2092–2108

```
2094 Объявляет — FRetargetOverrideSet* OverrideSet = FindOverrideSet(InOverrideSetName);
2095 Если (!OverrideSet)
2097   Возвращает false
2100 Объявляет — constexpr bool bShouldTransact = true;
2101 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetOverrideSetActive", "Set Override Set Active By Default"), bShouldTransact);
2102 Вызывает Asset->Modify()
2104 Записывает в OverrideSet->bActiveByDefault значение bActiveByDefault
2106 Вызывает PostEditOverrideSets()
2107 Возвращает true
```

<a id="sym-70805"></a>

## UIKRetargeterController::GetOverrideSetActiveByDefault

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 2110 · function

```
bool UIKRetargeterController::GetOverrideSetActiveByDefault(const FName InOverrideSetName) const
```

AST · строки 2110–2114

```
2112 Объявляет — FRetargetOverrideSet* OverrideSet = FindOverrideSet(InOverrideSetName);
2113 Возвращает OverrideSet ? OverrideSet->bActiveByDefault : false
```

<a id="sym-70806"></a>

## UIKRetargeterController::OverrideAllProperties

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 2116 · function

```
bool UIKRetargeterController::OverrideAllProperties(const FName InOverrideSetName,const FName InOpName) const
```

AST · строки 2116–2152

```
2118 Объявляет — FIKRetargetOpBase* Op = GetRetargetOpByName(InOpName);
2119 Если (!Op)
2121   Возвращает false
2124 Объявляет — TSharedPtr<FRetargetPropertyOverrideNode> RootNode;
2125 Вызывает Op->GetOverrideableProperties(RootNode)
2126 Если (!RootNode.IsValid())
2128   Возвращает false
2131 Объявляет — constexpr bool bShouldTransact = true;
2132 Объявляет — FScopedTransaction Transaction(LOCTEXT("OverrideAllProperties", "Override All Properties"), bShouldTransact);
2133 Вызывает Asset->Modify()
2135 Объявляет — TArray<TSharedPtr<FRetargetPropertyOverrideNode>> NodeStack;
2136 Вызывает NodeStack.Push(RootNode)
2137 Цикл с условием — while (!NodeStack.IsEmpty())
2139   Объявляет — TSharedPtr<FRetargetPropertyOverrideNode> CurrentNode = NodeStack.Pop();
2140   Перебор — for (const FRetargetPropertyOverrideNode::FRetargetPropertyOverrideEntry& Leaf : CurrentNode->LeafProperties)
2142     Вызывает AddPropertyOverrideToOp(InOverrideSetName, InOpName, Leaf.PropertyPath)
2144   Перебор — for (TTuple<FName, TSharedPtr<FRetargetPropertyOverrideNode>>& It : CurrentNode->SubNodes)
2146     Вызывает NodeStack.Push(It.Value)
2150 Вызывает PostEditOverrideSets()
2151 Возвращает true
```

<a id="sym-70807"></a>

## UIKRetargeterController::OverrideAllEditedProperties

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 2154 · function

```
bool UIKRetargeterController::OverrideAllEditedProperties(const FName InOverrideSetName,const FName InOpName) const
```

AST · строки 2154–2196

```
2156 Объявляет — FIKRetargetOpBase* Op = GetRetargetOpByName(InOpName);
2157 Если (!Op)
2159   Возвращает false
2162 Объявляет — TSharedPtr<FRetargetPropertyOverrideNode> RootNode;
2163 Вызывает Op->GetOverrideableProperties(RootNode)
2164 Если (!RootNode.IsValid())
2166   Возвращает false
2169 Объявляет — const UScriptStruct* SettingsStruct = Op->GetSettingsType();
2170 Объявляет — uint8* SettingsData = reinterpret_cast<uint8*>(Op->GetSettings());
2172 Объявляет — constexpr bool bShouldTransact = true;
2173 Объявляет — FScopedTransaction Transaction(LOCTEXT("OverrideAllEditedProperties", "Override All Edited Properties"), bShouldTransact);
2174 Вызывает Asset->Modify()
2176 Объявляет — TArray<TSharedPtr<FRetargetPropertyOverrideNode>> NodeStack;
2177 Вызывает NodeStack.Push(RootNode)
2178 Цикл с условием — while (!NodeStack.IsEmpty())
2180   Объявляет — TSharedPtr<FRetargetPropertyOverrideNode> CurrentNode = NodeStack.Pop();
2181   Перебор — for (const FRetargetPropertyOverrideNode::FRetargetPropertyOverrideEntry& Leaf : CurrentNode->LeafProperties)
2183     Если (!FRetargetOpPropertyOverride::IsStructPropertyAtDefault(SettingsStruct, SettingsData, Leaf.PropertyPath))
2185       Вызывает AddPropertyOverrideToOp(InOverrideSetName, InOpName, Leaf.PropertyPath)
2188   Перебор — for (TTuple<FName, TSharedPtr<FRetargetPropertyOverrideNode>>& It : CurrentNode->SubNodes)
2190     Вызывает NodeStack.Push(It.Value)
2194 Вызывает PostEditOverrideSets()
2195 Возвращает true
```

<a id="sym-70808"></a>

## UIKRetargeterController::HasPropertyOverride

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 2198 · function

```
bool UIKRetargeterController::HasPropertyOverride(const FName InOverrideSetName,const FName InOpName,const FString & InPropertyPath) const
```

AST · строки 2198–2202

```
2200 Объявляет — FRetargetOpOverrides* OpOverrides = FindOpOverrides(InOverrideSetName, InOpName);
2201 Возвращает OpOverrides ? OpOverrides->HasPropertyOverride(InPropertyPath) : false
```

<a id="sym-70809"></a>

## UIKRetargeterController::GetOverrideSetName

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 2204 · function

```
FName UIKRetargeterController::GetOverrideSetName(const FRetargetOverrideSet * InOverrideSet) const
```

AST · строки 2204–2219

```
2206 Если (!InOverrideSet)
2208   Возвращает NAME_None
2211 Перебор — for (const TTuple<FName, FRetargetOverrideSet>& It : Asset->OverrideSets)
2213   Если (&It.Value == InOverrideSet)
2215     Возвращает It.Key
2218 Возвращает NAME_None
```

<a id="sym-70810"></a>

## UIKRetargeterController::GetPropertyForOverride

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 2221 · function

```
FProperty * UIKRetargeterController::GetPropertyForOverride(const FName InOpName,const FString & InPropertyPath) const
```

AST · строки 2221–2239

```
2223 Объявляет — const FIKRetargetOpBase* Op = GetRetargetOpByName(InOpName);
2224 Если (!Op)
2226   Возвращает nullptr
2230 Объявляет — const UScriptStruct* SettingsStruct = Op->GetSettingsType();
2231 Объявляет — TArray<FRetargetOpPropertyOverride::FPropertySegment> Segments;
2232 Если (!FRetargetOpPropertyOverride::GetSegmentsFromProperyPath(InPropertyPath, SettingsStruct, Segments))
2234   Возвращает nullptr
2238 Возвращает FRetargetOpPropertyOverride::GetLeafProperty(Segments)
```

<a id="sym-70811"></a>

## UIKRetargeterController::GetVariables

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 2241 · function

```
const FRetargetVariableContainer & UIKRetargeterController::GetVariables() const
```

Возвращает результат Asset->GetVariables без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2241–2244

```
2243 Возвращает Asset->GetVariables()
```

<a id="sym-70812"></a>

## UIKRetargeterController::GetVariableProperty

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 2246 · function

```
const FProperty * UIKRetargeterController::GetVariableProperty(const FName InVariableName) const
```

AST · строки 2246–2256

```
2248 Объявляет — const FRetargetVariableContainer& Variables = Asset->GetVariables();
2249 Объявляет — const FPropertyBagPropertyDesc* PropertyDesc = Variables.Bag.FindPropertyDescByName(InVariableName);
2250 Если (!PropertyDesc)
2252   Возвращает nullptr
2255 Возвращает PropertyDesc->CachedProperty
```

<a id="sym-70813"></a>

## UIKRetargeterController::IsPropertyCompatibleForBinding

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 2258 · function

```
bool UIKRetargeterController::IsPropertyCompatibleForBinding(const FProperty * Source,const FProperty * Target)
```

AST · строки 2258–2291

```
2260 Если (!Source || !Target)
2262   Возвращает false
2266 Если (Source->SameType(Target))
2268   Возвращает true
2272 Если (Source->IsA<FNumericProperty>() && Target->IsA<FNumericProperty>())
2274   Объявляет — const FNumericProperty* SourceNumeric = CastField<FNumericProperty>(Source);
2275   Объявляет — const FNumericProperty* TargetNumeric = CastField<FNumericProperty>(Target);
2278   Если (SourceNumeric->IsFloatingPoint() && TargetNumeric->IsFloatingPoint())
2280     Возвращает true
2284   Если (SourceNumeric->IsInteger() && TargetNumeric->IsInteger())
2286     Возвращает true
2290 Возвращает false
```

<a id="sym-70814"></a>

## UIKRetargeterController::GetVariableBoundToPropertyOverride

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 2293 · function

```
FName UIKRetargeterController::GetVariableBoundToPropertyOverride(const FName InOverrideSetName,const FName InOpName,const FString & InPropertyPath) const
```

AST · строки 2293–2305

```
2298 Объявляет — FRetargetOpPropertyOverride* PropertyOverride = FindPropertyOverride(InOverrideSetName, InOpName, InPropertyPath);
2299 Если (!PropertyOverride)
2301   Возвращает NAME_None
2304 Возвращает PropertyOverride->GetBoundVariableName()
```

<a id="sym-70815"></a>

## UIKRetargeterController::GetCurveBoundToPropertyOverride

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 2307 · function

```
FName UIKRetargeterController::GetCurveBoundToPropertyOverride(const FName InOverrideSetName,const FName InOpName,const FString & InPropertyPath) const
```

AST · строки 2307–2319

```
2312 Объявляет — FRetargetOpPropertyOverride* PropertyOverride = FindPropertyOverride(InOverrideSetName, InOpName, InPropertyPath);
2313 Если (!PropertyOverride)
2315   Возвращает NAME_None
2318 Возвращает PropertyOverride->GetBoundCurveName()
```

<a id="sym-70816"></a>

## UIKRetargeterController::GetPropertyOverrideHasBinding

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 2321 · function

```
bool UIKRetargeterController::GetPropertyOverrideHasBinding(const FName InOverrideSetName,const FName InOpName,const FString & InPropertyPath) const
```

AST · строки 2321–2333

```
2326 Объявляет — FRetargetOpPropertyOverride* PropertyOverride = FindPropertyOverride(InOverrideSetName, InOpName, InPropertyPath);
2327 Если (!PropertyOverride)
2329   Возвращает false
2332 Возвращает PropertyOverride->GetBoundVariableName() != NAME_None || PropertyOverride->GetBoundCurveName() != NAME_None
```

<a id="sym-70817"></a>

## UIKRetargeterController::AddNewVariable

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 2335 · function

```
FName UIKRetargeterController::AddNewVariable(const FName InVariableName) const
```

AST · строки 2335–2371

```
2337 Объявляет — FRetargetVariableContainer& Container = GetAsset()->GetVariables();
2339 Объявляет — auto GetSafeNewVariableName = [Container, InVariableName]() -> FName { // sanitize FName SanitizedBase = FInstancedPropertyBag::SanitizePropertyName(InVariableName); if (SanitizedBase == NAME_None) { SanitizedBase = TEXT("NewVar"); } // make unique FName NewName = SanitizedBase; int32 Suffix = 0; while (Container.Bag.FindPropertyDescByName(NewName) != nullptr) { Suffix++; NewName = FName(*FString::Printf(TEXT("%s_%d"), *SanitizedBase.ToString(), Suffix)); } return NewName; };
2360 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddVariable", "Add Retarget Variable"));
2361 Вызывает Asset->Modify()
2364 Объявляет — FName NewName = GetSafeNewVariableName();
2366 Вызывает Container.Bag.AddProperty(NewName, EPropertyBagPropertyType::Float)
2368 Операция — Asset->OverridesVersion++
2369 Вызывает VariablesModified.Broadcast()
2370 Возвращает NewName
```

<a id="sym-70818"></a>

## UIKRetargeterController::AddNewVariable::__anonc64569520a02

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 2340 · function

```
FName UIKRetargeterController::AddNewVariable::__anonc64569520a02()
```

Лямбда AST · строки 2340–2358

```
2339 Захват лямбды — [Container, InVariableName]
2342 Объявляет — FName SanitizedBase = FInstancedPropertyBag::SanitizePropertyName(InVariableName);
2343 Если (SanitizedBase == NAME_None)
2345   Записывает в SanitizedBase значение TEXT("NewVar")
2349 Объявляет — FName NewName = SanitizedBase;
2350 Объявляет — int32 Suffix = 0;
2351 Цикл с условием — while (Container.Bag.FindPropertyDescByName(NewName) != nullptr)
2353   Операция — Suffix++
2354   Записывает в NewName значение FName(*FString::Printf(TEXT("%s_%d"), *SanitizedBase.ToString(), Suffix))
2357 Возвращает NewName
```

<a id="sym-70819"></a>

## UIKRetargeterController::DeleteVariable

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 2373 · function

```
bool UIKRetargeterController::DeleteVariable(const FName InVariableName) const
```

AST · строки 2373–2397

```
2375 Если (!GetVariableExists(InVariableName))
2377   Возвращает false
2380 Объявляет — FScopedTransaction Transaction(LOCTEXT("DeleteVar", "Delete Variable"));
2381 Вызывает Asset->Modify()
2383 Объявляет — EPropertyBagAlterationResult Result = Asset->GetVariables().Bag.RemovePropertyByName(InVariableName);
2386 Вызывает IterateAllOverrides([InVariableName](FRetargetOpPropertyOverride& PropertyOverride) { if (PropertyOverride.GetBoundVariableName() == InVariableName) { PropertyOverride.SetBoundVariableName(NAME_None); } })
2394 Операция — Asset->OverridesVersion++
2395 Вызывает VariablesModified.Broadcast()
2396 Возвращает Result == EPropertyBagAlterationResult::Success
```

<a id="sym-70820"></a>

## UIKRetargeterController::DeleteVariable::__anonc64569520b02

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 2387 · function

```
UIKRetargeterController::DeleteVariable::__anonc64569520b02(FRetargetOpPropertyOverride& PropertyOverride)
```

Лямбда AST · строки 2387–2392

```
2386 Захват лямбды — [InVariableName]
2388 Если (PropertyOverride.GetBoundVariableName() == InVariableName)
2390   Вызывает PropertyOverride.SetBoundVariableName(NAME_None)
```

<a id="sym-70821"></a>

## UIKRetargeterController::RenameVariable

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 2399 · function

```
bool UIKRetargeterController::RenameVariable(const FName InVariableName,const FName InNewName) const
```

AST · строки 2399–2423

```
2401 Если (!GetVariableExists(InVariableName))
2403   Возвращает false
2406 Объявляет — FScopedTransaction Transaction(LOCTEXT("RenameVar", "Rename Variable"));
2407 Вызывает Asset->Modify()
2409 Объявляет — EPropertyBagAlterationResult Result = Asset->GetVariables().Bag.RenameProperty(InVariableName, InNewName);
2412 Вызывает IterateAllOverrides([InVariableName, InNewName](FRetargetOpPropertyOverride& PropertyOverride) { if (PropertyOverride.GetBoundVariableName() == InVariableName) { PropertyOverride.SetBoundVariableName(InNewName); } })
2420 Операция — Asset->OverridesVersion++
2421 Вызывает VariablesModified.Broadcast()
2422 Возвращает Result == EPropertyBagAlterationResult::Success
```

<a id="sym-70822"></a>

## UIKRetargeterController::RenameVariable::__anonc64569520c02

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 2413 · function

```
UIKRetargeterController::RenameVariable::__anonc64569520c02(FRetargetOpPropertyOverride& PropertyOverride)
```

Лямбда AST · строки 2413–2418

```
2412 Захват лямбды — [InVariableName, InNewName]
2414 Если (PropertyOverride.GetBoundVariableName() == InVariableName)
2416   Вызывает PropertyOverride.SetBoundVariableName(InNewName)
```

<a id="sym-70823"></a>

## UIKRetargeterController::SetVariableType

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 2425 · function

```
bool UIKRetargeterController::SetVariableType(const FName InVariableName,const FEdGraphPinType & InNewPinType) const
```

AST · строки 2425–2474

```
2427 Если (!GetVariableExists(InVariableName))
2429   Возвращает false
2432 Объявляет — const FProperty* VariableProperty = GetVariableProperty(InVariableName);
2433 Если (!ensure(VariableProperty))
2435   Возвращает false
2438 Объявляет — FScopedTransaction Transaction(LOCTEXT("ChangeType", "Change Variable Type"));
2439 Вызывает Asset->Modify()
2442 Объявляет — FRetargetVariableContainer& Container = Asset->GetVariables();
2443 Объявляет — const FPropertyBagPropertyDesc* PropertyDesc = Container.Bag.FindPropertyDescByName(InVariableName);
2444 Объявляет — FPropertyBagPropertyDesc NewDesc = *PropertyDesc;
2445 Вызывает UE::StructUtils::SetPropertyDescFromPin(NewDesc, InNewPinType)
2446 Вызывает Container.Bag.AddProperties({ NewDesc })
2449 Объявляет — const FProperty* NewVariableProperty = GetVariableProperty(InVariableName);
2450 Перебор — for (TTuple<FName, FRetargetOverrideSet>& OverrideSetPair : Asset->OverrideSets)
2452   Перебор — for (FRetargetOpOverrides& OpOverrides : OverrideSetPair.Value.OpOverrides)
2454     Перебор — for (FRetargetOpPropertyOverride& PropertyOverride : OpOverrides.PropertyOverrides)
2456       Если (PropertyOverride.GetBoundVariableName() != InVariableName)
2458         Переходит к следующей итерации — continue;
2461       Объявляет — FProperty* OverrideProperty = GetPropertyForOverride(OpOverrides.OpName, PropertyOverride.GetPropertyPath());
2462       Если (!IsPropertyCompatibleForBinding(NewVariableProperty, OverrideProperty))
2465         Вызывает PropertyOverride.SetBoundVariableName(NAME_None)
2471 Операция — Asset->OverridesVersion++
2472 Вызывает VariablesModified.Broadcast()
2473 Возвращает true
```

<a id="sym-70824"></a>

## UIKRetargeterController::GetVariableExists

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 2476 · function

```
bool UIKRetargeterController::GetVariableExists(const FName InVariableName) const
```

AST · строки 2476–2481

```
2478 Объявляет — const FRetargetVariableContainer& Variables = Asset->GetVariables();
2479 Объявляет — const FPropertyBagPropertyDesc* PropertyDesc = Variables.Bag.FindPropertyDescByName(InVariableName);
2480 Возвращает PropertyDesc != nullptr
```

<a id="sym-70825"></a>

## UIKRetargeterController::IterateAllOverrides

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 2483 · function

```
void UIKRetargeterController::IterateAllOverrides(const TFunctionRef<void (FRetargetOpPropertyOverride &)> & InVisitor) const
```

AST · строки 2483–2495

```
2485 Перебор — for (TTuple<FName, FRetargetOverrideSet>& OverrideSetPair : Asset->OverrideSets)
2487   Перебор — for (FRetargetOpOverrides& OpOverrides : OverrideSetPair.Value.OpOverrides)
2489     Перебор — for (FRetargetOpPropertyOverride& PropertyOverride : OpOverrides.PropertyOverrides)
2491       Вызывает InVisitor(PropertyOverride)
```

<a id="sym-70826"></a>

## UIKRetargeterController::PostEditOverrideSets

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 2497 · function

```
void UIKRetargeterController::PostEditOverrideSets() const
```

AST · строки 2497–2556

```
2503 Объявляет — TMap<FName, TArray<FName>> SiblingGroups;
2504 Перебор — for (const TTuple<FName, FRetargetOverrideSet>& Entry : Asset->GetOverrideSets())
2506   Вызывает SiblingGroups.FindOrAdd(Entry.Value.ParentName).Add(Entry.Key)
2509 Перебор — for (TTuple<FName, TArray<FName>>& Group : SiblingGroups)
2511   Объявляет — TSet<int32> SeenOrders;
2512   Объявляет — bool bHasDuplicates = false;
2513   Перебор — for (const FName& SetName : Group.Value)
2515     Если (const FRetargetOverrideSet* Set = FindOverrideSet(SetName))
2517       Если (SeenOrders.Contains(Set->DisplayOrder))
2519         Записывает в bHasDuplicates значение true
2520         Выходит из ближайшего цикла или switch — break;
2522       Вызывает SeenOrders.Add(Set->DisplayOrder)
2526   Если (bHasDuplicates)
2530     Вызывает Group.Value.Sort([this](const FName& A, const FName& B) { const FRetargetOverrideSet* SetA = FindOverrideSet(A); const FRetargetOverrideSet* SetB = FindOverrideSet(B); if (SetA && SetB && SetA->DisplayOrder != SetB->DisplayOrder) { return SetA->DisplayOrder < SetB->DisplayOrder; } return A.LexicalLess(B); })
2541     Цикл — for (int32 Index = 0; Index < Group.Value.Num(); ++Index)
2543       Если (FRetargetOverrideSet* Set = const_cast<FRetargetOverrideSet*>(FindOverrideSet(Group.Value[Index])))
2545         Записывает в Set->DisplayOrder значение Index
2553 Операция — Asset->OverridesVersion++
2555 Вызывает OverrideSetsModified.Broadcast()
```

<a id="sym-70827"></a>

## UIKRetargeterController::PostEditOverrideSets::__anonc64569520d02

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 2531 · function

```
UIKRetargeterController::PostEditOverrideSets::__anonc64569520d02(const FName& A, const FName& B)
```

Лямбда AST · строки 2531–2539

```
2530 Захват лямбды — [this]
2532 Объявляет — const FRetargetOverrideSet* SetA = FindOverrideSet(A);
2533 Объявляет — const FRetargetOverrideSet* SetB = FindOverrideSet(B);
2534 Если (SetA && SetB && SetA->DisplayOrder != SetB->DisplayOrder)
2536   Возвращает SetA->DisplayOrder < SetB->DisplayOrder
2538 Возвращает A.LexicalLess(B)
```

<a id="sym-70828"></a>

## UIKRetargeterController::GetRootSettings

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 2563 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FTargetRootSettings UIKRetargeterController::GetRootSettings() const
```

AST · строки 2563–2567

```
2565 Объявляет — FScopeLock Lock(&ControllerLock);
2566 Возвращает GetAsset()->GetRootSettingsUObject()->Settings
```

<a id="sym-70829"></a>

## UIKRetargeterController::SetRootSettings

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 2569 · function

```
void UIKRetargeterController::SetRootSettings(const FTargetRootSettings & RootSettings) const
```

AST · строки 2569–2576

```
2571 Объявляет — FScopeLock Lock(&ControllerLock);
2572 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetRootSettings_Transaction", "Set Root Settings"));
2573 Объявляет — FScopedReinitializeIKRetargeter Reinitialize(this);
2574 Вызывает GetAsset()->Modify()
2575 Записывает в GetAsset()->GetRootSettingsUObject()->Settings значение RootSettings
```

<a id="sym-70830"></a>

## UIKRetargeterController::GetGlobalSettings

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 2578 · function

```
FRetargetGlobalSettings UIKRetargeterController::GetGlobalSettings() const
```

AST · строки 2578–2582

```
2580 Объявляет — FScopeLock Lock(&ControllerLock);
2581 Возвращает GetAsset()->GetGlobalSettingsUObject()->Settings
```

<a id="sym-70831"></a>

## UIKRetargeterController::SetGlobalSettings

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 2584 · function

```
void UIKRetargeterController::SetGlobalSettings(const FRetargetGlobalSettings & GlobalSettings) const
```

AST · строки 2584–2591

```
2586 Объявляет — FScopeLock Lock(&ControllerLock);
2587 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetGlobalSettings_Transaction", "Set Global Settings"));
2588 Объявляет — FScopedReinitializeIKRetargeter Reinitialize(this);
2589 Вызывает GetAsset()->Modify()
2590 Записывает в GetAsset()->GetGlobalSettingsUObject()->Settings значение GlobalSettings
```

<a id="sym-70832"></a>

## UIKRetargeterController::GetRetargetChainSettings

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 2593 · function

```
FTargetChainSettings UIKRetargeterController::GetRetargetChainSettings(const FName & TargetChainName) const
```

AST · строки 2593–2604

```
2595 Объявляет — FScopeLock Lock(&ControllerLock);
2597 Объявляет — const URetargetChainSettings* ChainSettings = GetChainSettings(TargetChainName);
2598 Если (!ChainSettings)
2600   Возвращает FTargetChainSettings()
2603 Возвращает ChainSettings->Settings
```

<a id="sym-70833"></a>

## UIKRetargeterController::SetRetargetChainSettings

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 2606 · function

```
bool UIKRetargeterController::SetRetargetChainSettings(const FName & TargetChainName,const FTargetChainSettings & Settings) const
```

AST · строки 2606–2621

```
2608 Объявляет — FScopeLock Lock(&ControllerLock);
2610 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetChainSettings_Transaction", "Set Chain Settings"));
2611 Объявляет — FScopedReinitializeIKRetargeter Reinitialize(this);
2613 Если (URetargetChainSettings* ChainSettings = GetChainSettings(TargetChainName))
2615   Вызывает ChainSettings->Modify()
2616   Записывает в ChainSettings->Settings значение Settings
2617   Возвращает true
2620 Возвращает false
```

<a id="sym-70834"></a>

## UIKRetargeterController::GetAllChainSettings

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 2623 · function

```
const TArray<URetargetChainSettings * > & UIKRetargeterController::GetAllChainSettings() const
```

Границы Ctags · строки 2623–2626

```
2625 Возвращает Asset->ChainSettings_DEPRECATED
```

<a id="sym-70835"></a>

## UIKRetargeterController::GetChainSettings

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterController.cpp, строка 2628 · function

```
URetargetChainSettings * UIKRetargeterController::GetChainSettings(const FName & TargetChainName) const
```

AST · строки 2628–2639

```
2630 Перебор — for (URetargetChainSettings* ChainMap : Asset->ChainSettings_DEPRECATED)
2632   Если (ChainMap->TargetChain == TargetChainName)
2634     Возвращает ChainMap
2638 Возвращает nullptr
```

<a id="sym-70836"></a>

## FRetargetAutoPoseGenerator::FRetargetAutoPoseGenerator

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterPoseGenerator.cpp, строка 22 · function

```
FRetargetAutoPoseGenerator::FRetargetAutoPoseGenerator(const TWeakObjectPtr<UIKRetargeterController> InController)
```

AST · строки 22–28

```
24 Записывает в Controller значение InController
27 Записывает в Processor значение MakeShared<FIKRetargetProcessor>()
```

<a id="sym-70837"></a>

## FRetargetAutoPoseGenerator::AlignBones

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterPoseGenerator.cpp, строка 30 · function

```
void FRetargetAutoPoseGenerator::AlignBones(const TArray<FName> & BonesToAlign,const ERetargetAutoAlignMethod Method,const ERetargetSourceOrTarget SourceOrTarget,const bool bSuppressWarnings) const
```

AST · строки 30–81

```
37 Если (!CheckReadyToAlignBones())
39   Завершает вызов без значения
43 Объявляет — TArray<FName> SortedBones = BonesToAlign;
46 Если (SortedBones.IsEmpty())
48   Записывает в SortedBones значение Processor->GetSkeleton(SourceOrTarget).BoneNames
51 Объявляет — const FRetargetSkeleton& Skeleton = Processor->GetSkeleton(SourceOrTarget);
52 Вызывает SortedBones.Sort([Skeleton](FName A, FName B) -> bool { return Skeleton.FindBoneIndexByName(A) < Skeleton.FindBoneIndexByName(B); })
58 Перебор — for (const FName BoneToAlign : SortedBones)
60   Вызывает AlignBone(BoneToAlign, Method, SourceOrTarget)
64 Если (!bSuppressWarnings)
67   Если (BonesToAlign.Contains(Processor->GetPelvisBone(SourceOrTarget, ERetargetOpsToSearch::AssetOps)))
69     Вызывает Processor->Log.LogWarning(LOCTEXT("AutoAlignPelvisNotSupported", "Skipped aligning the pelvis. This is not supported."))
73   Перебор — for (const FName Bone : BonesToAlign)
75     Если (!Processor->IsBoneMapped(Bone, SourceOrTarget))
77       Вызывает Processor->Log.LogWarning(FText::Format(LOCTEXT("SkipAutoAlignNonRetargeted", "Skipped aligning {0}. The bone is not retargeted and therefore has no 'matching' equivalent on other skeleton."), FText::FromName(Bone)))
```

<a id="sym-70838"></a>

## FRetargetAutoPoseGenerator::AlignBones::__anon54ee050c0102

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterPoseGenerator.cpp, строка 53 · function

```
bool FRetargetAutoPoseGenerator::AlignBones::__anon54ee050c0102(FName A, FName B)
```

Лямбда AST · строки 53–55

```
52 Захват лямбды — [Skeleton]
54 Возвращает Skeleton.FindBoneIndexByName(A) < Skeleton.FindBoneIndexByName(B)
```

<a id="sym-70839"></a>

## FRetargetAutoPoseGenerator::AlignBone

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterPoseGenerator.cpp, строка 83 · function

```
void FRetargetAutoPoseGenerator::AlignBone(const FName BoneToAlign,const ERetargetAutoAlignMethod Method,const ERetargetSourceOrTarget SourceOrTarget) const
```

AST · строки 83–258

```
89 Если (!CheckReadyToAlignBones())
91   Завершает вызов без значения
95 Если (!Processor->IsBoneMapped(BoneToAlign, SourceOrTarget))
97   Завершает вызов без значения
101 Объявляет — const FName CurrentPoseName = Controller->GetCurrentRetargetPoseName(SourceOrTarget);
102 Вызывает Processor->UpdateRetargetPoseAtRuntime(CurrentPoseName, SourceOrTarget)
105 Если (BoneToAlign == Processor->GetPelvisBone(SourceOrTarget, ERetargetOpsToSearch::AssetOps))
107   Вызывает AlignPelvisBone(SourceOrTarget)
108   Завершает вызов без значения
112 Объявляет — const ERetargetSourceOrTarget SideToAlign = SourceOrTarget;
113 Объявляет — const ERetargetSourceOrTarget SideToMatch = SideToAlign == ERetargetSourceOrTarget::Source ? ERetargetSourceOrTarget::Target : ERetargetSourceOrTarget::Source;
116 Объявляет — FName ChainToAlign;
117 Объявляет — FName ChainToMatch;
118 Если (!Processor->GetFirstChainMappingForBone(BoneToAlign, SideToAlign, ChainToAlign, ChainToMatch))
120   Вызывает ensureMsgf(false, TEXT("Bone should never pass IsBoneMapped but not have both chains."))
121   Завершает вызов без значения
125 Объявляет — const float Param = Processor->GetParamOfBoneInChain(BoneToAlign, SideToAlign, ChainToAlign);
126 Если (Param < 0.f)
131   Завершает вызов без значения
135 Объявляет — FVector DirectionToAlign;
136 Объявляет — FVector DirectionToMatch;
137 Объявляет — bool bFoundAlignVector = false;
138 Объявляет — bool bFoundMatchVector = false;
139 Выбор ветви — switch (Method)
141   Ветка ERetargetAutoAlignMethod::ChainToChain
143     Записывает в bFoundAlignVector значение GetChainTangent(ChainToAlign, Param, SideToAlign, DirectionToAlign)
144     Записывает в bFoundMatchVector значение GetChainTangent(ChainToMatch, Param, SideToMatch, DirectionToMatch)
145     Выходит из ближайшего цикла или switch — break;
148   Ветка ERetargetAutoAlignMethod::MeshToMesh
150     Записывает в bFoundAlignVector значение GetChainTangentFromMesh(ChainToAlign, Param, SideToAlign, DirectionToAlign)
151     Записывает в bFoundMatchVector значение GetChainTangentFromMesh(ChainToMatch, Param, SideToMatch, DirectionToMatch)
152     Выходит из ближайшего цикла или switch — break;
155   Ветка ERetargetAutoAlignMethod::LocalRotationAxes
158     Объявляет — FName BoneToMatch = Processor->GetClosestBoneToParam(ChainToMatch, Param, SideToMatch);
159     Если (BoneToMatch == NAME_None)
161       Завершает вызов без значения
163     Объявляет — FTransform LocalRtgPoseBoneToMatch = Processor->GetRetargetPoseBoneTransform(BoneToMatch, SideToMatch, ERetargetBoneSpace::Local);
166     Объявляет — const FRetargetSkeleton& SkeletonToAlign = Processor->GetSkeleton(SideToAlign);
167     Объявляет — const FReferenceSkeleton& RefSkeletonToAlign = SkeletonToAlign.SkeletalMesh->GetRefSkeleton();
168     Объявляет — const int32 BoneToAlignIndex = SkeletonToAlign.FindBoneIndexByName(BoneToAlign);
169     Объявляет — FTransform LocalRefBoneToAlign = RefSkeletonToAlign.GetRefBonePose()[BoneToAlignIndex];
172     Объявляет — const FQuat LocalRotationOffset = LocalRefBoneToAlign.GetRotation() * LocalRtgPoseBoneToMatch.GetRotation().Inverse();
173     Вызывает Controller->SetRotationOffsetForRetargetPoseBone(BoneToAlign, LocalRotationOffset, SideToAlign)
174     Вызывает Processor->UpdateRetargetPoseAtRuntime(CurrentPoseName, SideToAlign)
175     Завершает вызов без значения
178   Ветка ERetargetAutoAlignMethod::GlobalRotationAxes
181     Объявляет — const FRetargetSkeleton& SkeletonToAlign = Processor->GetSkeleton(SideToAlign);
182     Объявляет — const FReferenceSkeleton& RefSkeletonToAlign = SkeletonToAlign.SkeletalMesh->GetRefSkeleton();
183     Объявляет — const int32 BoneToAlignIndex = SkeletonToAlign.FindBoneIndexByName(BoneToAlign);
184     Объявляет — FTransform ParentOfToAlignGlobal = FTransform::Identity;
185     Объявляет — const int32 ParentOfToAlignIndex = RefSkeletonToAlign.GetParentIndex(BoneToAlignIndex);
186     Если (ParentOfToAlignIndex != INDEX_NONE)
188       Объявляет — const FName ParentOfToAlignName = RefSkeletonToAlign.GetBoneName(ParentOfToAlignIndex);
189       Записывает в ParentOfToAlignGlobal значение Processor->GetRetargetPoseBoneTransform(ParentOfToAlignName, SideToAlign, ERetargetBoneSpace::Global)
191     Объявляет — FTransform BoneToAlignLocalRefPose = RefSkeletonToAlign.GetRefBonePose()[BoneToAlignIndex];
192     Объявляет — FTransform BoneToAlignGlobalCurrentNoDelta = BoneToAlignLocalRefPose * ParentOfToAlignGlobal;
195     Объявляет — FName BoneToMatch = Processor->GetClosestBoneToParam(ChainToMatch, Param, SideToMatch);
196     Если (BoneToMatch == NAME_None)
198       Завершает вызов без значения
200     Объявляет — FTransform BoneToMatchGlobalCurrentRtgPose = Processor->GetRetargetPoseBoneTransform(BoneToMatch, SideToMatch, ERetargetBoneSpace::Global);
203     Объявляет — FTransform ParentOfToAlignInv = ParentOfToAlignGlobal.Inverse();
204     Объявляет — FTransform LocalToAlign = BoneToAlignGlobalCurrentNoDelta * ParentOfToAlignInv;
205     Объявляет — FTransform LocalToMatch = BoneToMatchGlobalCurrentRtgPose * ParentOfToAlignInv;
208     Объявляет — FTransform LocalDeltaTransform = LocalToMatch * LocalToAlign.Inverse();
210     Вызывает Controller->SetRotationOffsetForRetargetPoseBone(BoneToAlign, LocalDeltaTransform.GetRotation().GetNormalized(), SideToAlign)
211     Вызывает Processor->UpdateRetargetPoseAtRuntime(CurrentPoseName, SideToAlign)
213     Завершает вызов без значения
216   Ветка default
218     Вызывает checkNoEntry()
219     Выходит из ближайшего цикла или switch — break;
224 Если (!(bFoundAlignVector && bFoundMatchVector))
227   Если (!bFoundAlignVector && Method == ERetargetAutoAlignMethod::MeshToMesh)
229     Вызывает Processor->Log.LogWarning( FText::Format(LOCTEXT("AutoAlignMeshNoTarget", "Could not determine the direction of bone to align {0} from the mesh. Likely because no vertices are skinned to the target bone."), FText::FromName(BoneToAlign)))
235   Если (!bFoundMatchVector && Method == ERetargetAutoAlignMethod::MeshToMesh)
237     Вызывает Processor->Log.LogWarning( FText::Format(LOCTEXT("AutoAlignMeshNoSource", "Could not determine the direction of bone to match from it's mesh for {0}. Likely because no vertices are skinned to the source bone."), FText::FromName(BoneToAlign)))
243   Если (!bFoundAlignVector || !bFoundMatchVector)
245     Вызывает Processor->Log.LogWarning( FText::Format(LOCTEXT("AutoAlignFailed", "Could not determine the direction align the bone: "), FText::FromName(BoneToAlign)))
250   Завершает вызов без значения
254 Объявляет — const FQuat WorldRotationOffset = FQuat::FindBetweenNormals(DirectionToAlign, DirectionToMatch);
257 Вызывает ApplyWorldRotationToRetargetPose(WorldRotationOffset, BoneToAlign, SideToAlign)
```

<a id="sym-70840"></a>

## FRetargetAutoPoseGenerator::AlignPelvisBone

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterPoseGenerator.cpp, строка 260 · function

```
void FRetargetAutoPoseGenerator::AlignPelvisBone(const ERetargetSourceOrTarget SourceOrTarget) const
```

AST · строки 260–292

```
264 Объявляет — FName SourceSpineChainName;
265 Объявляет — FName TargetSpineChainName;
266 Объявляет — const bool bFoundSourceSpine = GetSpineChain(ERetargetSourceOrTarget::Source, SourceSpineChainName);
267 Объявляет — const bool bFoundTargetSpine = GetSpineChain(ERetargetSourceOrTarget::Target, TargetSpineChainName);
270 Если (!(bFoundSourceSpine && bFoundTargetSpine))
272   Вызывает Processor->Log.LogWarning( LOCTEXT("MissingSpine", "Could not auto align the pelvis because a Spine chain was not found. Expects a retarget chain named 'Spine' or similar."))
274   Завершает вызов без значения
278 Объявляет — const FVector SourceSpineDirection = GetChainDirection(SourceSpineChainName, ERetargetSourceOrTarget::Source);
279 Объявляет — const FVector TargetSpineDirection = GetChainDirection(TargetSpineChainName, ERetargetSourceOrTarget::Target);
282 Объявляет — const bool bAlignSource = SourceOrTarget == ERetargetSourceOrTarget::Source;
283 Объявляет — const FVector DirectionToAlign = bAlignSource ? SourceSpineDirection : TargetSpineDirection;
284 Объявляет — const FVector DirectionToMatch = bAlignSource ? TargetSpineDirection : SourceSpineDirection;
287 Объявляет — const FQuat WorldRotationOffset = FQuat::FindBetweenNormals(DirectionToAlign, DirectionToMatch);
290 Объявляет — const FName BoneToAlign = Processor->GetPelvisBone(SourceOrTarget, ERetargetOpsToSearch::AssetOps);
291 Вызывает ApplyWorldRotationToRetargetPose(WorldRotationOffset, BoneToAlign, SourceOrTarget)
```

<a id="sym-70841"></a>

## FRetargetAutoPoseGenerator::SnapToGround

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterPoseGenerator.cpp, строка 294 · function

```
void FRetargetAutoPoseGenerator::SnapToGround(const FName BoneToPutOnGround,const ERetargetSourceOrTarget SourceOrTarget) const
```

AST · строки 294–350

```
297 Если (!CheckReadyToAlignBones())
299   Завершает вызов без значения
302 Объявляет — const FRetargetSkeleton& Skeleton = Processor->GetSkeleton(SourceOrTarget);
305 Объявляет — const FName CurrentPoseName = Controller->GetCurrentRetargetPoseName(SourceOrTarget);
306 Вызывает Processor->UpdateRetargetPoseAtRuntime(CurrentPoseName, SourceOrTarget)
309 Объявляет — float HeightOfBoneInRetargetPose = std::numeric_limits<float>::max();
310 Объявляет — int32 BoneToSnapIndex = INDEX_NONE;
311 Если (BoneToPutOnGround == NAME_None)
314   Цикл — for (int32 BoneIndex=0; BoneIndex<Skeleton.BoneNames.Num(); ++BoneIndex)
316     Если (!Processor->IsBoneMapped(Skeleton.BoneNames[BoneIndex], SourceOrTarget))
318       Переходит к следующей итерации — continue;
320     Объявляет — const FTransform& BoneTransform = Skeleton.RetargetPoses.GetGlobalRetargetPose()[BoneIndex];
321     Объявляет — const float BoneHeight = static_cast<float>(BoneTransform.GetLocation().Z);
322     Если (BoneHeight < HeightOfBoneInRetargetPose)
324       Записывает в HeightOfBoneInRetargetPose значение BoneHeight
325       Записывает в BoneToSnapIndex значение BoneIndex
329 Иначе
332   Записывает в BoneToSnapIndex значение Skeleton.FindBoneIndexByName(BoneToPutOnGround)
333   Записывает в HeightOfBoneInRetargetPose значение static_cast<float>(Skeleton.RetargetPoses.GetGlobalRetargetPose()[BoneToSnapIndex].GetLocation().Z)
336 Если (BoneToSnapIndex == INDEX_NONE)
339   Завершает вызов без значения
343 Объявляет — const FReferenceSkeleton& RefSkeleton = Skeleton.SkeletalMesh->GetRefSkeleton();
344 Объявляет — const FTransform& RefPoseOfBone = FAnimationRuntime::GetComponentSpaceTransformRefPose(RefSkeleton, BoneToSnapIndex);
345 Объявляет — const double HeightInRefPose = RefPoseOfBone.GetLocation().Z;
348 Объявляет — const double DeltaHeight = HeightInRefPose - HeightOfBoneInRetargetPose;
349 Вызывает Controller->SetRootOffsetInRetargetPose(FVector(0,0,DeltaHeight), SourceOrTarget)
```

<a id="sym-70842"></a>

## FRetargetAutoPoseGenerator::GetSpineChain

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterPoseGenerator.cpp, строка 352 · function

```
bool FRetargetAutoPoseGenerator::GetSpineChain(const ERetargetSourceOrTarget SourceOrTarget,FName & OutChainName) const
```

AST · строки 352–379

```
354 Записывает в OutChainName значение NAME_None
355 Объявляет — const FString ChainNameToFind = "spine";
356 Объявляет — float HighestScore = -1.f;
357 Объявляет — const UIKRigDefinition* IKRig = Processor->GetRetargetAsset()->GetIKRig(SourceOrTarget);
358 Объявляет — const TArray<FResolvedBoneChain>* BoneChains = Processor->GetBoneChains().GetResolvedBoneChains(SourceOrTarget, IKRig);
359 Если (!BoneChains)
361   Возвращает false
364 Перебор — for (const FResolvedBoneChain& BoneChain : *BoneChains)
366   Объявляет — FName ChainNameToTest = BoneChain.ChainName;
367   Объявляет — FString ChainNameStr = ChainNameToTest.ToString().ToLower();
368   Объявляет — float WorstCase = static_cast<float>(ChainNameToFind.Len() + ChainNameStr.Len());
369   Записывает в WorstCase значение WorstCase < 1.0f ? 1.0f : WorstCase
370   Объявляет — const float Score = 1.0f - (static_cast<float>(Algo::LevenshteinDistance(ChainNameToFind, ChainNameStr)) / WorstCase);
371   Если (Score > HighestScore && Score > 0.5f)
373     Записывает в HighestScore значение Score
374     Записывает в OutChainName значение ChainNameToTest
378 Возвращает OutChainName != NAME_None
```

<a id="sym-70843"></a>

## FRetargetAutoPoseGenerator::GetChainDirection

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterPoseGenerator.cpp, строка 381 · function

```
FVector FRetargetAutoPoseGenerator::GetChainDirection(const FName ChainName,const ERetargetSourceOrTarget SourceOrTarget) const
```

AST · строки 381–386

```
383 Объявляет — const FTransform ChainStart = Processor->GetGlobalRetargetPoseAtParam(ChainName, 0.f, SourceOrTarget);
384 Объявляет — const FTransform ChainEnd = Processor->GetGlobalRetargetPoseAtParam(ChainName, 1.f, SourceOrTarget);
385 Возвращает (ChainEnd.GetLocation() - ChainStart.GetLocation()).GetSafeNormal()
```

<a id="sym-70844"></a>

## FRetargetAutoPoseGenerator::GetChainTangent

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterPoseGenerator.cpp, строка 388 · function

```
bool FRetargetAutoPoseGenerator::GetChainTangent(const FName ChainName,const float Param,const ERetargetSourceOrTarget SourceOrTarget,FVector & OutDirection) const
```

AST · строки 388–419

```
394 Вызывает check(Param >= 0.f)
401 Если (!Processor->GetBoneChains().GetResolvedBoneChainByName(ChainName, SourceOrTarget))
403   Возвращает false
407 Если (Param + ParamStepSize >= 1.0f)
409   Возвращает false
413 Объявляет — const float ParamA = Param;
414 Объявляет — const float ParamB = Param + ParamStepSize;
415 Объявляет — const FTransform SampleA = Processor->GetGlobalRetargetPoseAtParam(ChainName, ParamA, SourceOrTarget);
416 Объявляет — const FTransform SampleB = Processor->GetGlobalRetargetPoseAtParam(ChainName, ParamB, SourceOrTarget);
417 Записывает в OutDirection значение (SampleB.GetLocation() - SampleA.GetLocation()).GetSafeNormal()
418 Возвращает true
```

<a id="sym-70845"></a>

## FRetargetAutoPoseGenerator::GetChainTangentFromMesh

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterPoseGenerator.cpp, строка 421 · function

```
bool FRetargetAutoPoseGenerator::GetChainTangentFromMesh(const FName ChainName,const float Param,const ERetargetSourceOrTarget SourceOrTarget,FVector & OutDirection) const
```

AST · строки 421–459

```
428 Объявляет — const FName BoneName = Processor->GetClosestBoneToParam(ChainName, Param, SourceOrTarget);
431 Объявляет — TArray<FName> BonesToConsider = {BoneName};
432 Вызывает GetAllChildrenOfBone(BoneName, SourceOrTarget, BonesToConsider)
435 Объявляет — TArray<FVector> Points;
436 Вызывает GetPointsWeightedToBones(BonesToConsider, SourceOrTarget, Points)
439 Если (Points.IsEmpty())
441   Записывает в OutDirection значение FVector::ZeroVector
442   Возвращает false
446 Объявляет — FVector Centroid(0, 0, 0);
447 Перебор — for (const FVector& Point : Points)
449   Обновляет Centroid операцией += с Point
451 Обновляет Centroid операцией /= с static_cast<float>(Points.Num())
454 Объявляет — const FRetargetSkeleton& Skeleton = Processor->GetSkeleton(SourceOrTarget);
455 Объявляет — const int32 BoneIndex = Skeleton.FindBoneIndexByName(BoneName);
456 Объявляет — const FVector BonePosition = Skeleton.RetargetPoses.GetGlobalRetargetPose()[BoneIndex].GetLocation();
457 Записывает в OutDirection значение (Centroid - BonePosition).GetSafeNormal()
458 Возвращает true
```

<a id="sym-70846"></a>

## FRetargetAutoPoseGenerator::GetPointsWeightedToBones

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterPoseGenerator.cpp, строка 461 · function

```
void FRetargetAutoPoseGenerator::GetPointsWeightedToBones(const TArray<FName> & BonesToConsider,const ERetargetSourceOrTarget SourceOrTarget,TArray<FVector> & OutPoints) const
```

AST · строки 461–514

```
467 Объявляет — TArray<TMap<FName, float>> SkinWeights;
468 Объявляет — TArray<FVector> VertexRefPose;
469 Вызывает GetRefPoseVerticesAndWeights(SourceOrTarget, SkinWeights, VertexRefPose)
472 Объявляет — TArray<int32> VerticesToConsider;
473 Цикл — for (int32 VertexIndex = 0; VertexIndex < SkinWeights.Num(); ++VertexIndex)
475   Объявляет — const TMap<FName, float>& VertexWeights = SkinWeights[VertexIndex];
478   Объявляет — FName MaxBone;
479   Объявляет — float MaxWeight = -1.0f;
480   Перебор — for (const TTuple<FName, float>& Pair : VertexWeights)
482     Если (Pair.Value > MaxWeight)
484       Записывает в MaxBone значение Pair.Key
485       Записывает в MaxWeight значение Pair.Value
490   Если (BonesToConsider.Contains(MaxBone))
492     Вызывает VerticesToConsider.Add(VertexIndex)
497 Объявляет — const FRetargetSkeleton& Skeleton = Processor->GetSkeleton(SourceOrTarget);
498 Объявляет — const TArray<FTransform>& RefPoseLocal = Skeleton.SkeletalMesh->GetRefSkeleton().GetRefBonePose();
499 Объявляет — TArray<FTransform> ComponentSpaceRefPoseBoneTransforms;
500 Вызывает FAnimationRuntime::FillUpComponentSpaceTransforms( Skeleton.SkeletalMesh->GetRefSkeleton(), RefPoseLocal, ComponentSpaceRefPoseBoneTransforms)
506 Вызывает GetDeformedVertexPositions( VerticesToConsider, VertexRefPose, ComponentSpaceRefPoseBoneTransforms, Skeleton.RetargetPoses.GetGlobalRetargetPose(), SkinWeights, SourceOrTarget, OutPoints)
```

<a id="sym-70847"></a>

## FRetargetAutoPoseGenerator::GetAllChildrenOfBone

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterPoseGenerator.cpp, строка 516 · function

```
void FRetargetAutoPoseGenerator::GetAllChildrenOfBone(const FName BoneName,const ERetargetSourceOrTarget SourceOrTarget,TArray<FName> & OutAllChildren) const
```

AST · строки 516–529

```
521 Объявляет — const FRetargetSkeleton& Skeleton = Processor->GetSkeleton(SourceOrTarget);
522 Объявляет — const int32 BoneIndex = Skeleton.FindBoneIndexByName(BoneName);
523 Объявляет — TArray<int32> ChildIndices;
524 Вызывает Skeleton.GetChildrenIndicesRecursive(BoneIndex, ChildIndices)
525 Перебор — for (const int32 ChildBoneIndex : ChildIndices)
527   Вызывает OutAllChildren.Add(Skeleton.BoneNames[ChildBoneIndex])
```

<a id="sym-70848"></a>

## FRetargetAutoPoseGenerator::GetRefPoseVerticesAndWeights

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterPoseGenerator.cpp, строка 531 · function

```
void FRetargetAutoPoseGenerator::GetRefPoseVerticesAndWeights(const ERetargetSourceOrTarget SourceOrTarget,TArray<TMap<FName,float>> & OutWeights,TArray<FVector> & OutPositions) const
```

AST · строки 531–573

```
536 Вызывает OutWeights.Reset()
537 Вызывает OutPositions.Reset()
539 Объявляет — const FRetargetSkeleton& Skeleton = Processor->GetSkeleton(SourceOrTarget);
540 Объявляет — const USkeletalMesh* Mesh = Skeleton.SkeletalMesh;
541 Объявляет — constexpr int32 LODIndex = 0;
542 Объявляет — const FMeshDescription *MeshDescription = Mesh->GetMeshDescription(LODIndex);
543 Если (!MeshDescription || MeshDescription->IsEmpty())
545   Завершает вызов без значения
548 Объявляет — const FSkeletalMeshConstAttributes MeshAttribs(*MeshDescription);
549 Объявляет — const FSkinWeightsVertexAttributesConstRef VertexSkinWeights = MeshAttribs.GetVertexSkinWeights();
550 Объявляет — const int32 NumVertices = MeshDescription->Vertices().Num();
551 Вызывает OutWeights.SetNum(NumVertices)
552 Вызывает OutPositions.SetNum(NumVertices)
553 Объявляет — const FReferenceSkeleton& RefSkeleton = Mesh->GetRefSkeleton();
554 Вызывает ParallelFor(NumVertices,[RefSkeleton, &VertexSkinWeights, &OutWeights, &MeshDescription, &OutPositions](int32 VertexIndex) { const FVertexID VertexID(VertexIndex); // get weights of vertex int32 InfluenceIndex = 0; for (UE::AnimationCore::FBoneWeight BoneWeight: VertexSkinWeights.Get(VertexID)) { const int32 BoneIndex = BoneWeight.GetBoneIndex(); const FName BoneName = RefSkeleton.GetBoneName(BoneIndex); const float Weight = BoneWeight.GetWeight(); OutWeights[VertexIndex].Add(BoneName, Weight); ++InfluenceIndex; } // get position of vertex const FVector Position = static_cast<FVector>(MeshDescription->GetVertexPosition(VertexID)); OutPositions[VertexIndex] = Position; })
```

<a id="sym-70849"></a>

## FRetargetAutoPoseGenerator::GetRefPoseVerticesAndWeights::__anon54ee050c0202

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterPoseGenerator.cpp, строка 555 · function

```
FRetargetAutoPoseGenerator::GetRefPoseVerticesAndWeights::__anon54ee050c0202(int32 VertexIndex)
```

Лямбда AST · строки 555–572

```
554 Захват лямбды — [RefSkeleton, &VertexSkinWeights, &OutWeights, &MeshDescription, &OutPositions]
556 Объявляет — const FVertexID VertexID(VertexIndex);
559 Объявляет — int32 InfluenceIndex = 0;
560 Перебор — for (UE::AnimationCore::FBoneWeight BoneWeight: VertexSkinWeights.Get(VertexID))
562   Объявляет — const int32 BoneIndex = BoneWeight.GetBoneIndex();
563   Объявляет — const FName BoneName = RefSkeleton.GetBoneName(BoneIndex);
564   Объявляет — const float Weight = BoneWeight.GetWeight();
565   Вызывает OutWeights[VertexIndex].Add(BoneName, Weight)
566   Операция — ++InfluenceIndex
570 Объявляет — const FVector Position = static_cast<FVector>(MeshDescription->GetVertexPosition(VertexID));
571 Записывает в OutPositions[VertexIndex] значение Position
```

<a id="sym-70850"></a>

## FRetargetAutoPoseGenerator::GetDeformedVertexPositions

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterPoseGenerator.cpp, строка 575 · function

```
void FRetargetAutoPoseGenerator::GetDeformedVertexPositions(const TArray<int32> & VerticesToDeform,const TArray<FVector> & VertexRefPose,const TArray<FTransform> & RefPoseBoneTransforms,const TArray<FTransform> & CurrentBoneTransforms,const TArray<TMap<FName,float>> & SkinWeights,const ERetargetSourceOrTarget SourceOrTarget,TArray<FVector> & OutDeformedPositions) const
```

AST · строки 575–612

```
584 Вызывает OutDeformedPositions.Reset(VerticesToDeform.Num())
587 Объявляет — TMap<FName, int32> BoneNameToIndex;
588 Объявляет — const FRetargetSkeleton& Skeleton = Processor->GetSkeleton(SourceOrTarget);
589 Цикл — for (int32 BoneIndex=0; BoneIndex<Skeleton.BoneNames.Num(); ++BoneIndex)
591   Вызывает BoneNameToIndex.Add(Skeleton.BoneNames[BoneIndex], BoneIndex)
595 Перебор — for (const int32 VertexIndex : VerticesToDeform)
597   Объявляет — const FVector& RefVertexPosition = VertexRefPose[VertexIndex];
598   Объявляет — FVector DeformedPosition = FVector::ZeroVector;
600   Объявляет — const TMap<FName, float>& VertexWeights = SkinWeights[VertexIndex];
601   Перебор — for (const TTuple<FName, float>& Pair : VertexWeights)
603     Объявляет — const int32 BoneIndex = BoneNameToIndex[Pair.Key];
604     Объявляет — const float Weight = Pair.Value;
605     Объявляет — FVector VertexInBoneSpace = RefPoseBoneTransforms[BoneIndex].Inverse().TransformPosition(RefVertexPosition);
606     Объявляет — FVector BoneDeformedVertex = CurrentBoneTransforms[BoneIndex].TransformPosition(VertexInBoneSpace);
607     Обновляет DeformedPosition операцией += с BoneDeformedVertex * Weight
610   Вызывает OutDeformedPositions.Add(DeformedPosition)
```

<a id="sym-70851"></a>

## FRetargetAutoPoseGenerator::IsARetargetLeaf

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterPoseGenerator.cpp, строка 614 · function

```
bool FRetargetAutoPoseGenerator::IsARetargetLeaf(const FName ChainName,const float Param,ERetargetSourceOrTarget SourceOrTarget) const
```

AST · строки 614–630

```
619 Объявляет — const FName BoneName = Processor->GetClosestBoneToParam(ChainName, Param, SourceOrTarget);
620 Объявляет — TArray<FName> AllChildren;
621 Вызывает GetAllChildrenOfBone(BoneName, SourceOrTarget, AllChildren)
622 Перебор — for (const FName Child : AllChildren)
624   Если (Processor->IsBoneMapped(Child, SourceOrTarget))
626     Возвращает false
629 Возвращает true
```

<a id="sym-70852"></a>

## FRetargetAutoPoseGenerator::CheckReadyToAlignBones

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterPoseGenerator.cpp, строка 632 · function

```
bool FRetargetAutoPoseGenerator::CheckReadyToAlignBones() const
```

AST · строки 632–665

```
635 Если (!Controller.IsValid())
637   Возвращает false
640 Если (!Processor)
642   Возвращает false
647 Объявляет — FRetargetProfile RetargetProfile;
648 Вызывает RetargetProfile.FillProfileWithAssetSettings(Controller->GetAsset())
649 Объявляет — FRetargetInitParameters Params;
650 Записывает в Params.SourceSkeletalMesh значение Controller->GetPreviewMesh(ERetargetSourceOrTarget::Source)
651 Записывает в Params.TargetSkeletalMesh значение Controller->GetPreviewMesh(ERetargetSourceOrTarget::Target)
652 Записывает в Params.RetargeterAsset значение Controller->GetAsset()
653 Записывает в Params.CustomProfile значение &RetargetProfile
654 Записывает в Params.bSuppressWarnings значение true
655 Вызывает Processor->Initialize(Params)
659 Если (!Processor->IsInitialized())
661   Возвращает false
664 Возвращает true
```

<a id="sym-70853"></a>

## FRetargetAutoPoseGenerator::ApplyWorldRotationToRetargetPose

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterPoseGenerator.cpp, строка 667 · function

```
void FRetargetAutoPoseGenerator::ApplyWorldRotationToRetargetPose(const FQuat & GlobalDeltaRotation,const FName BoneToAffect,const ERetargetSourceOrTarget SourceOrTarget) const
```

AST · строки 667–709

```
672 Объявляет — const FRetargetSkeleton& Skeleton = Processor->GetSkeleton(SourceOrTarget);
673 Объявляет — const FReferenceSkeleton& RefSkeleton = Skeleton.SkeletalMesh->GetRefSkeleton();
674 Объявляет — const int32 BoneIndex = Skeleton.FindBoneIndexByName(BoneToAffect);
677 Объявляет — FTransform ParentGlobalTransform = FTransform::Identity;
678 Объявляет — const int32 ParentIndex = RefSkeleton.GetParentIndex(BoneIndex);
679 Если (ParentIndex != INDEX_NONE)
681   Записывает в ParentGlobalTransform значение Skeleton.RetargetPoses.GetGlobalRetargetPose()[ParentIndex]
685 Объявляет — FTransform LocalRefTransform = RefSkeleton.GetRefBonePose()[BoneIndex];
686 Объявляет — FTransform CurrentGlobalTransformNoDelta = LocalRefTransform * ParentGlobalTransform;
689 Объявляет — const FQuat LocalRotationDeltaFromPose = Controller->GetRotationOffsetForRetargetPoseBone(BoneToAffect, SourceOrTarget);
692 Объявляет — FQuat GlobalRetargetPoseRotation = CurrentGlobalTransformNoDelta.GetRotation() * LocalRotationDeltaFromPose;
694 Объявляет — FQuat GlobalDeltaRotationFromRetargetPose = GlobalRetargetPoseRotation * CurrentGlobalTransformNoDelta.GetRotation().Inverse();
696 Объявляет — FQuat NewGlobalDeltaRotation = GlobalDeltaRotation * GlobalDeltaRotationFromRetargetPose;
699 Объявляет — const FVector RotationAxis = NewGlobalDeltaRotation.GetRotationAxis();
700 Объявляет — const FVector UnRotatedAxis = CurrentGlobalTransformNoDelta.InverseTransformVector(RotationAxis);
701 Объявляет — FQuat FinalLocalDeltaRotation = FQuat(UnRotatedAxis, NewGlobalDeltaRotation.GetAngle());
704 Вызывает Controller->SetRotationOffsetForRetargetPoseBone(BoneToAffect, FinalLocalDeltaRotation, SourceOrTarget)
707 Объявляет — const FName CurrentPoseName = Controller->GetCurrentRetargetPoseName(SourceOrTarget);
708 Вызывает Processor->UpdateRetargetPoseAtRuntime(CurrentPoseName, SourceOrTarget)
```

<a id="sym-70854"></a>

## FIKRetargeterThumbnailScene::FIKRetargeterThumbnailScene

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterThumbnailRenderer.cpp, строка 15 · function

```
FIKRetargeterThumbnailScene::FIKRetargeterThumbnailScene()
```

AST · строки 15–29

```
17 Записывает в bForceAllUsedMipsResident значение false
19 Объявляет — FActorSpawnParameters SpawnInfo;
20 Записывает в SpawnInfo.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
21 Записывает в SpawnInfo.bNoFail значение true
22 Записывает в SpawnInfo.ObjectFlags значение RF_Transient
24 Записывает в SourceActor значение GetWorld()->SpawnActor<ASkeletalMeshActor>(SpawnInfo)
25 Вызывает SourceActor->SetActorEnableCollision(false)
27 Записывает в TargetActor значение GetWorld()->SpawnActor<ASkeletalMeshActor>(SpawnInfo)
28 Вызывает TargetActor->SetActorEnableCollision(false)
```

<a id="sym-70855"></a>

## FIKRetargeterThumbnailScene::SetSkeletalMeshes

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterThumbnailRenderer.cpp, строка 31 · function

```
void FIKRetargeterThumbnailScene::SetSkeletalMeshes(USkeletalMesh * SourceMesh,USkeletalMesh * TargetMesh) const
```

AST · строки 31–71

```
33 Объявляет — auto AssignMeshToActor = [this](USkeletalMesh* InMesh, ERetargetSourceOrTarget SourceOrTarget, bool bApplyOffset) { const bool bIsSourceMesh = SourceOrTarget == ERetargetSourceOrTarget::Source; ASkeletalMeshActor* PreviewActor = bIsSourceMesh ? SourceActor : TargetActor; PreviewActor->GetSkeletalMeshComponent()->OverrideMaterials.Empty(); PreviewActor->GetSkeletalMeshComponent()->SetSkeletalMesh(InMesh, false); if (InMesh) { // center the mesh at the world origin PreviewActor->SetActorLocation(FVector(0,0,0), false); PreviewActor->GetSkeletalMeshComponent()->UpdateBounds(); // X offset it sideways to put source/target side-by-side FVector Offset = FVector::ZeroVector; if (bApplyOffset) { const FBoxSphereBounds Bounds = InMesh->GetImportedBounds(); const double HalfWidth = (Bounds.BoxExtent.X - Bounds.Origin.X) * 0.5; Offset.X = bIsSourceMesh ? -HalfWidth : HalfWidth; } // Z offset to put it on top of the plane Offset.Z = GetBoundsZOffset(PreviewActor->GetSkeletalMeshComponent()->Bounds); const FVector MoveToOrigin = -PreviewActor->GetSkeletalMeshComponent()->Bounds.Origin; PreviewActor->SetActorLocation(MoveToOrigin + Offset, false); PreviewActor->GetSkeletalMeshComponent()->UpdateBounds(); PreviewActor->GetSkeletalMeshComponent()->RecreateRenderState_Concurrent(); } else { PreviewActor->GetSkeletalMeshComponent()->ClearAnimScriptInstance(); } };
68 Объявляет — const bool bApplyOffset = SourceMesh && TargetMesh;
69 Вызывает AssignMeshToActor(SourceMesh, ERetargetSourceOrTarget::Source, bApplyOffset)
70 Вызывает AssignMeshToActor(TargetMesh, ERetargetSourceOrTarget::Target, bApplyOffset)
```

<a id="sym-70856"></a>

## FIKRetargeterThumbnailScene::SetSkeletalMeshes::__anonc3a348290102

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterThumbnailRenderer.cpp, строка 34 · function

```
FIKRetargeterThumbnailScene::SetSkeletalMeshes::__anonc3a348290102(USkeletalMesh* InMesh, ERetargetSourceOrTarget SourceOrTarget, bool bApplyOffset)
```

Лямбда AST · строки 34–66

```
33 Захват лямбды — [this]
35 Объявляет — const bool bIsSourceMesh = SourceOrTarget == ERetargetSourceOrTarget::Source;
36 Объявляет — ASkeletalMeshActor* PreviewActor = bIsSourceMesh ? SourceActor : TargetActor;
37 Вызывает PreviewActor->GetSkeletalMeshComponent()->OverrideMaterials.Empty()
38 Вызывает PreviewActor->GetSkeletalMeshComponent()->SetSkeletalMesh(InMesh, false)
40 Если (InMesh)
43   Вызывает PreviewActor->SetActorLocation(FVector(0,0,0), false)
44   Вызывает PreviewActor->GetSkeletalMeshComponent()->UpdateBounds()
47   Объявляет — FVector Offset = FVector::ZeroVector;
48   Если (bApplyOffset)
50     Объявляет — const FBoxSphereBounds Bounds = InMesh->GetImportedBounds();
51     Объявляет — const double HalfWidth = (Bounds.BoxExtent.X - Bounds.Origin.X) * 0.5;
52     Записывает в Offset.X значение bIsSourceMesh ? -HalfWidth : HalfWidth
56   Записывает в Offset.Z значение GetBoundsZOffset(PreviewActor->GetSkeletalMeshComponent()->Bounds)
57   Объявляет — const FVector MoveToOrigin = -PreviewActor->GetSkeletalMeshComponent()->Bounds.Origin;
58   Вызывает PreviewActor->SetActorLocation(MoveToOrigin + Offset, false)
59   Вызывает PreviewActor->GetSkeletalMeshComponent()->UpdateBounds()
60   Вызывает PreviewActor->GetSkeletalMeshComponent()->RecreateRenderState_Concurrent()
62 Иначе
64   Вызывает PreviewActor->GetSkeletalMeshComponent()->ClearAnimScriptInstance()
```

<a id="sym-70857"></a>

## FIKRetargeterThumbnailScene::GetViewMatrixParameters

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterThumbnailRenderer.cpp, строка 73 · function

```
void FIKRetargeterThumbnailScene::GetViewMatrixParameters(const float InFOVDegrees,FVector & OutOrigin,float & OutOrbitPitch,float & OutOrbitYaw,float & OutOrbitZoom) const
```

AST · строки 73–117

```
80 Объявляет — const USkeletalMeshComponent* SourceComponent = SourceActor->GetSkeletalMeshComponent();
81 Объявляет — const USkeletalMeshComponent* TargetComponent = TargetActor->GetSkeletalMeshComponent();
82 Вызывает check(SourceComponent)
83 Вызывает check(TargetComponent)
86 Объявляет — const FBoxSphereBounds SourceBounds = SourceComponent->Bounds;
87 Объявляет — const FBoxSphereBounds TargetBounds = TargetComponent->Bounds;
88 Объявляет — const FBoxSphereBounds TotalBounds = TargetBounds + SourceBounds;
91 Объявляет — const float HalfBoundSize = static_cast<float>(TotalBounds.GetBox().GetSize().Size()) * 0.5f;
92 Объявляет — const float HalfFOVRadians = FMath::DegreesToRadians<float>(InFOVDegrees) * 0.5f;
93 Объявляет — const float TargetDistance = HalfBoundSize / FMath::Tan(HalfFOVRadians);
96 Объявляет — const USceneThumbnailInfo* ThumbnailInfo = nullptr;
97 Если (const USkeletalMesh* TargetMesh = TargetComponent->GetSkeletalMeshAsset())
99   Записывает в ThumbnailInfo значение Cast<USceneThumbnailInfo>(TargetMesh->GetThumbnailInfo())
101 Иначе
101   Если (const USkeletalMesh* SourceMesh = SourceComponent->GetSkeletalMeshAsset())
103     Записывает в ThumbnailInfo значение Cast<USceneThumbnailInfo>(SourceMesh->GetThumbnailInfo())
105   Иначе
107     Записывает в ThumbnailInfo значение USceneThumbnailInfo::StaticClass()->GetDefaultObject<USceneThumbnailInfo>()
110 Если (ThumbnailInfo)
112   Записывает в OutOrigin значение -TotalBounds.GetBox().GetCenter()
113   Записывает в OutOrbitPitch значение ThumbnailInfo->OrbitPitch
114   Записывает в OutOrbitYaw значение ThumbnailInfo->OrbitYaw
115   Записывает в OutOrbitZoom значение TargetDistance + ThumbnailInfo->OrbitZoom
```

<a id="sym-70858"></a>

## UIKRetargeterThumbnailRenderer::BeginDestroy

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterThumbnailRenderer.cpp, строка 119 · function

```
void UIKRetargeterThumbnailRenderer::BeginDestroy()
```

AST · строки 119–124

```
121 Вызывает ThumbnailSceneCache.Clear()
123 Вызывает Super::BeginDestroy()
```

<a id="sym-70859"></a>

## UIKRetargeterThumbnailRenderer::CanVisualizeAsset

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterThumbnailRenderer.cpp, строка 126 · function

```
bool UIKRetargeterThumbnailRenderer::CanVisualizeAsset(UObject * Object)
```

Возвращает результат HasSourceOrTargetMesh с аргументами Object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает HasSourceOrTargetMesh(Object)
```

<a id="sym-70860"></a>

## UIKRetargeterThumbnailRenderer::Draw

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterThumbnailRenderer.cpp, строка 131 · function

```
void UIKRetargeterThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget * RenderTarget,FCanvas * Canvas,bool bAdditionalViewFamily)
```

AST · строки 131–151

```
133 Объявляет — TSharedRef<FIKRetargeterThumbnailScene> ThumbnailScene = ThumbnailSceneCache.EnsureThumbnailScene(Object);
135 Объявляет — USkeletalMesh* SourceMesh = GetPreviewMeshFromAsset(Object, ERetargetSourceOrTarget::Source);
136 Объявляет — USkeletalMesh* TargetMesh = GetPreviewMeshFromAsset(Object, ERetargetSourceOrTarget::Target);
138 Вызывает ThumbnailScene->SetSkeletalMeshes(SourceMesh, TargetMesh)
140 Объявляет — FSceneViewFamilyContext ViewFamily( FSceneViewFamily::ConstructionValues( RenderTarget, ThumbnailScene->GetScene(), FEngineShowFlags(ESFIM_Game) ) .SetTime(UThumbnailRenderer::GetTime()) .SetAdditionalViewFamily(bAdditionalViewFamily));
144 Вызывает ViewFamily.EngineShowFlags.DisableAdvancedFeatures()
145 Записывает в ViewFamily.EngineShowFlags.MotionBlur значение 0
146 Записывает в ViewFamily.EngineShowFlags.LOD значение 0
148 Вызывает RenderViewFamily(Canvas, &ViewFamily, ThumbnailScene->CreateView(&ViewFamily, X, Y, Width, Height))
150 Вызывает ThumbnailScene->SetSkeletalMeshes(nullptr, nullptr)
```

<a id="sym-70861"></a>

## UIKRetargeterThumbnailRenderer::GetThumbnailRenderFrequency

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterThumbnailRenderer.cpp, строка 153 · function

```
EThumbnailRenderFrequency UIKRetargeterThumbnailRenderer::GetThumbnailRenderFrequency(UObject * Object) const
```

AST · строки 153–157

```
155 Объявляет — const bool bHasSourceOrTarget = HasSourceOrTargetMesh(Object);
156 Возвращает bHasSourceOrTarget ? EThumbnailRenderFrequency::Realtime : EThumbnailRenderFrequency::OnPropertyChange
```

<a id="sym-70862"></a>

## UIKRetargeterThumbnailRenderer::GetPreviewMeshFromAsset

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterThumbnailRenderer.cpp, строка 159 · function

```
USkeletalMesh * UIKRetargeterThumbnailRenderer::GetPreviewMeshFromAsset(UObject * Object,ERetargetSourceOrTarget SourceOrTarget) const
```

AST · строки 159–169

```
161 Объявляет — const UIKRetargeter* InRetargeter = Cast<UIKRetargeter>(Object);
162 Если (!InRetargeter)
164   Возвращает nullptr
167 Объявляет — const UIKRetargeterController* Controller = UIKRetargeterController::GetController(InRetargeter);
168 Возвращает Controller->GetPreviewMesh(SourceOrTarget)
```

<a id="sym-70863"></a>

## UIKRetargeterThumbnailRenderer::HasSourceOrTargetMesh

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/IKRetargeterThumbnailRenderer.cpp, строка 171 · function

```
bool UIKRetargeterThumbnailRenderer::HasSourceOrTargetMesh(UObject * Object) const
```

AST · строки 171–176

```
173 Объявляет — const USkeletalMesh* SourceMesh = GetPreviewMeshFromAsset(Object, ERetargetSourceOrTarget::Source);
174 Объявляет — const USkeletalMesh* TargetMesh = GetPreviewMeshFromAsset(Object, ERetargetSourceOrTarget::Target);
175 Возвращает SourceMesh || TargetMesh
```

<a id="sym-70864"></a>

## SIKRetargetAssetBrowser::Construct

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetAssetBrowser.cpp, строка 25 · function

```
void SIKRetargetAssetBrowser::Construct(const FArguments & InArgs,TSharedRef<FIKRetargetEditorController> InEditorController)
```

AST · строки 25–72

```
29 Записывает в EditorController значение InEditorController
30 Вызывает EditorController.Pin()->SetAssetBrowserView(SharedThis(this))
31 Записывает в CommandList значение MakeShared<FUICommandList>()
33 Объявляет — const FGlobalEditorCommonCommands& GlobalCommands = FGlobalEditorCommonCommands::Get();
34 Вызывает CommandList->MapAction( GlobalCommands.FindInContentBrowser, FExecuteAction::CreateSP(this, &SIKRetargetAssetBrowser::ExecuteFindInContentBrowserAction), FCanExecuteAction::CreateSP(this, &SIKRetargetAssetBrowser::CanExecuteFindInContentBrowserAction) )
40 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SPositiveActionButton) .IsEnabled(this, &SIKRetargetAssetBrowser::IsExportButtonEnabled) .Icon(FAppStyle::Get().GetBrush("Icons.Save")) .Text(LOCTEXT("ExportButtonLabel", "Export Selected Animations")) .ToolTipText(LOCTEXT("ExportButtonToolTip", "Generate new retargeted sequence assets on target skeletal mesh (uses current retargeting configuration).")) .OnClicked(this, &SIKRetargetAssetBrowser::OnExportButtonClicked) ] +SVerticalBox::Slot() [ SAssignNew(AssetBrowserBox, SBox) ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SPositiveActionButton) .IsEnabled(this, &SIKRetargetAssetBrowser::IsPlayRefPoseEnabled) .Icon(FAppStyle::Get().GetBrush("GenericStop")) .Text(LOCTEXT("PlayRefPoseLabel", "Play Ref Pose")) .ToolTipText(LOCTEXT("PlayRefPoseTooltip", "Stop playback and set source to reference pose.")) .OnClicked(this, &SIKRetargetAssetBrowser::OnPlayRefPoseClicked) ] ]
71 Вызывает RefreshView()
```

<a id="sym-70865"></a>

## SIKRetargetAssetBrowser::RefreshView

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetAssetBrowser.cpp, строка 74 · function

```
void SIKRetargetAssetBrowser::RefreshView()
```

AST · строки 74–113

```
77 Объявляет — FAssetPickerConfig AssetPickerConfig;
78 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(UAnimSequence::StaticClass()->GetClassPathName())
79 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(UAnimMontage::StaticClass()->GetClassPathName())
80 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(UPoseAsset::StaticClass()->GetClassPathName())
81 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(UAnimComposite::StaticClass()->GetClassPathName())
82 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::Column
83 Записывает в AssetPickerConfig.bAddFilterUI значение true
84 Записывает в AssetPickerConfig.bShowPathInColumnView значение true
85 Записывает в AssetPickerConfig.bShowTypeInColumnView значение true
86 Вызывает AssetPickerConfig.HiddenColumnNames.Add(ContentBrowserItemAttributes::ItemDiskSize.ToString())
87 Вызывает AssetPickerConfig.HiddenColumnNames.Add(ContentBrowserItemAttributes::VirtualizedData.ToString())
88 Вызывает AssetPickerConfig.HiddenColumnNames.Add(TEXT("Class"))
89 Вызывает AssetPickerConfig.HiddenColumnNames.Add(TEXT("RevisionControl"))
90 Записывает в AssetPickerConfig.OnShouldFilterAsset значение FOnShouldFilterAsset::CreateSP(this, &SIKRetargetAssetBrowser::OnShouldFilterAsset)
91 Записывает в AssetPickerConfig.DefaultFilterMenuExpansion значение EAssetTypeCategories::Animation
92 Записывает в AssetPickerConfig.OnAssetDoubleClicked значение FOnAssetSelected::CreateSP(this, &SIKRetargetAssetBrowser::OnAssetDoubleClicked)
93 Записывает в AssetPickerConfig.OnGetAssetContextMenu значение FOnGetAssetContextMenu::CreateSP(this, &SIKRetargetAssetBrowser::OnGetAssetContextMenu)
94 Вызывает AssetPickerConfig.GetCurrentSelectionDelegates.Add(&GetCurrentSelectionDelegate)
95 Записывает в AssetPickerConfig.bAllowNullSelection значение false
96 Записывает в AssetPickerConfig.bFocusSearchBoxWhenOpened значение false
99 Объявляет — UObject* AnimSequenceDefaultObject = UAnimSequence::StaticClass()->GetDefaultObject();
100 Объявляет — FAssetRegistryTagsContextData TagsContext(AnimSequenceDefaultObject, EAssetRegistryTagsCaller::Uncategorized);
101 Вызывает AnimSequenceDefaultObject->GetAssetRegistryTags(TagsContext)
102 Перебор — for (const TPair<FName, UObject::FAssetRegistryTag>& TagPair : TagsContext.Tags)
104   Вызывает AssetPickerConfig.HiddenColumnNames.Add(TagPair.Key.ToString())
108 Вызывает AssetPickerConfig.HiddenColumnNames.Add(TEXT("Class"))
109 Вызывает AssetPickerConfig.HiddenColumnNames.Add(TEXT("Has Virtualized Data"))
111 Объявляет — const FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
112 Вызывает AssetBrowserBox->SetContent(ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig))
```

<a id="sym-70866"></a>

## SIKRetargetAssetBrowser::OnKeyDown

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetAssetBrowser.cpp, строка 115 · function

```
FReply SIKRetargetAssetBrowser::OnKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 115–122

```
117 Если (CommandList && CommandList->ProcessCommandBindings(InKeyEvent))
119   Возвращает FReply::Handled()
121 Возвращает SBox::OnKeyDown(InGeometry, InKeyEvent)
```

<a id="sym-70867"></a>

## SIKRetargetAssetBrowser::ExecuteFindInContentBrowserAction

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetAssetBrowser.cpp, строка 124 · function

```
void SIKRetargetAssetBrowser::ExecuteFindInContentBrowserAction()
```

AST · строки 124–134

```
126 Если (!GetCurrentSelectionDelegate.IsBound())
128   Завершает вызов без значения
131 Объявляет — const TArray<FAssetData> SelectedAssets = GetCurrentSelectionDelegate.Execute();
132 Объявляет — const FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
133 Вызывает ContentBrowserModule.Get().SyncBrowserToAssets(SelectedAssets)
```

<a id="sym-70868"></a>

## SIKRetargetAssetBrowser::CanExecuteFindInContentBrowserAction

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetAssetBrowser.cpp, строка 136 · function

```
bool SIKRetargetAssetBrowser::CanExecuteFindInContentBrowserAction()
```

AST · строки 136–139

```
138 Возвращает GetCurrentSelectionDelegate.IsBound() && !GetCurrentSelectionDelegate.Execute().IsEmpty()
```

<a id="sym-70869"></a>

## SIKRetargetAssetBrowser::OnGetAssetContextMenu

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetAssetBrowser.cpp, строка 141 · function

```
TSharedPtr<SWidget> SIKRetargetAssetBrowser::OnGetAssetContextMenu(const TArray<FAssetData> & SelectedAssets) const
```

AST · строки 141–158

```
143 Если (SelectedAssets.IsEmpty())
145   Возвращает nullptr
148 Объявляет — FMenuBuilder MenuBuilder(true, CommandList);
149 Вызывает MenuBuilder.BeginSection(TEXT("Asset"), LOCTEXT("AssetSectionLabel", "Asset"))
151 Объявляет — const TSharedPtr<FUICommandInfo> FindInContentBrowserCommand = FGlobalEditorCommonCommands::Get().FindInContentBrowser;
152 Вызывает checkf(FindInContentBrowserCommand.IsValid(), TEXT("FGlobalEditorCommonCommands::FindInContentBrowser command not found!"))
153 Вызывает MenuBuilder.AddMenuEntry(FindInContentBrowserCommand)
155 Вызывает MenuBuilder.EndSection()
157 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-70870"></a>

## SIKRetargetAssetBrowser::OnExportButtonClicked

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetAssetBrowser.cpp, строка 160 · function

```
FReply SIKRetargetAssetBrowser::OnExportButtonClicked()
```

AST · строки 160–214

```
162 Объявляет — const FIKRetargetEditorController* Controller = EditorController.Pin().Get();
163 Если (!Controller)
165   Вызывает checkNoEntry()
166   Возвращает FReply::Handled()
170 Объявляет — FIKRetargetBatchOperationContext BatchContext;
171 Записывает в BatchContext.NameRule.FolderPath значение PrevBatchOutputPath
172 Записывает в BatchContext.SourceMesh значение Controller->GetSkeletalMesh(ERetargetSourceOrTarget::Source)
173 Записывает в BatchContext.TargetMesh значение Controller->GetSkeletalMesh(ERetargetSourceOrTarget::Target)
174 Записывает в BatchContext.IKRetargetAsset значение Controller->AssetController->GetAsset()
177 Объявляет — const TSharedRef<SBatchExportPathDialog> PathDialog = SNew(SBatchExportPathDialog).BatchContext(&BatchContext).ExportRetargetAssets(false);
178 Если (PathDialog->ShowModal() == EAppReturnType::Cancel)
180   Возвращает FReply::Handled()
184 Записывает в PrevBatchOutputPath значение BatchContext.NameRule.FolderPath
187 Объявляет — const TSharedRef<SBatchExportOptionsDialog> OptionsDialog = SNew(SBatchExportOptionsDialog).BatchContext(&BatchContext);
188 Если (OptionsDialog->ShowModal() == EAppReturnType::Cancel)
190   Возвращает FReply::Handled()
194 Объявляет — TArray<FAssetData> SelectedAssets = GetCurrentSelectionDelegate.Execute();
195 Перебор — for (const FAssetData& Asset : SelectedAssets)
197   Если (UObject* Object = Asset.GetAsset())
199     Вызывает BatchContext.AssetsToRetarget.Add(Object)
204 Если (IsValid(BatchContext.IKRetargetAsset))
206   Записывает в BatchContext.OverrideSetNames значение BatchContext.IKRetargetAsset->GetOverrideSetsToApply()
210 Объявляет — const TStrongObjectPtr<UIKRetargetBatchOperation> BatchOperation(NewObject<UIKRetargetBatchOperation>());
211 Вызывает BatchOperation->RunRetarget(BatchContext)
213 Возвращает FReply::Handled()
```

<a id="sym-70871"></a>

## SIKRetargetAssetBrowser::IsExportButtonEnabled

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetAssetBrowser.cpp, строка 216 · function

```
bool SIKRetargetAssetBrowser::IsExportButtonEnabled() const
```

AST · строки 216–241

```
218 Если (!EditorController.Pin().IsValid())
220   Возвращает false
223 Объявляет — const FIKRetargetProcessor* Processor = EditorController.Pin()->GetRetargetProcessor();
224 Если (!Processor)
226   Возвращает false
229 Если (!Processor->IsInitialized())
231   Возвращает false
234 Объявляет — TArray<FAssetData> SelectedAssets = GetCurrentSelectionDelegate.Execute();
235 Если (SelectedAssets.IsEmpty())
237   Возвращает false
240 Возвращает true
```

<a id="sym-70872"></a>

## SIKRetargetAssetBrowser::OnPlayRefPoseClicked

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetAssetBrowser.cpp, строка 243 · function

```
FReply SIKRetargetAssetBrowser::OnPlayRefPoseClicked()
```

AST · строки 243–255

```
245 Объявляет — FIKRetargetEditorController* Controller = EditorController.Pin().Get();
246 Если (!Controller)
248   Вызывает checkNoEntry()
249   Возвращает FReply::Handled()
252 Вызывает Controller->SetRetargeterMode(ERetargeterOutputMode::RunRetarget)
253 Вызывает Controller->PlaybackManager->StopPlayback()
254 Возвращает FReply::Handled()
```

<a id="sym-70873"></a>

## SIKRetargetAssetBrowser::IsPlayRefPoseEnabled

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetAssetBrowser.cpp, строка 257 · function

```
bool SIKRetargetAssetBrowser::IsPlayRefPoseEnabled() const
```

AST · строки 257–267

```
259 Объявляет — FIKRetargetEditorController* Controller = EditorController.Pin().Get();
260 Если (!Controller)
262   Вызывает checkNoEntry()
263   Возвращает false
266 Возвращает Controller->GetSkeletalMesh(ERetargetSourceOrTarget::Source) != nullptr
```

<a id="sym-70874"></a>

## SIKRetargetAssetBrowser::OnAssetDoubleClicked

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetAssetBrowser.cpp, строка 269 · function

```
void SIKRetargetAssetBrowser::OnAssetDoubleClicked(const FAssetData & AssetData)
```

AST · строки 269–281

```
271 Если (!AssetData.GetAsset())
273   Завершает вызов без значения
276 Объявляет — UAnimationAsset* NewAnimationAsset = Cast<UAnimationAsset>(AssetData.GetAsset());
277 Если (NewAnimationAsset && EditorController.Pin().IsValid())
279   Вызывает EditorController.Pin()->PlaybackManager->PlayAnimationAsset(NewAnimationAsset)
```

<a id="sym-70875"></a>

## SIKRetargetAssetBrowser::OnShouldFilterAsset

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetAssetBrowser.cpp, строка 283 · function

```
bool SIKRetargetAssetBrowser::OnShouldFilterAsset(const struct FAssetData & AssetData)
```

AST · строки 283–306

```
286 Если (!AssetData.IsInstanceOf(UAnimationAsset::StaticClass()))
288   Возвращает true
292 Объявляет — const FIKRetargetEditorController* Controller = EditorController.Pin().Get();
293 Если (!Controller)
295   Возвращает true
299 Объявляет — const USkeleton* DesiredSkeleton = Controller->GetSkeleton(ERetargetSourceOrTarget::Source);
300 Если (!DesiredSkeleton)
302   Возвращает true
305 Возвращает !DesiredSkeleton->IsCompatibleForEditor(AssetData)
```

<a id="sym-70876"></a>

## FRetargetChainMapElement::MakeListRowWidget

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetChainMapList.cpp, строка 24 · function

```
TSharedRef<ITableRow> FRetargetChainMapElement::MakeListRowWidget(const TSharedRef<STableViewBase> & InOwnerTable,TSharedRef<FRetargetChainMapElement> InChainElement,TSharedPtr<SIKRetargetChainMapList> InChainList)
```

Возвращает результат SNew с аргументами SIKRetargetChainMapRow, InOwnerTable, InChainElement, InChainList. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–30

```
29 Возвращает SNew(SIKRetargetChainMapRow, InOwnerTable, InChainElement, InChainList)
```

<a id="sym-70877"></a>

## SIKRetargetChainMapRow::Construct

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetChainMapList.cpp, строка 32 · function

```
void SIKRetargetChainMapRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,TSharedRef<FRetargetChainMapElement> InChainElement,TSharedPtr<SIKRetargetChainMapList> InChainList)
```

AST · строки 32–56

```
38 Записывает в ChainMapElement значение InChainElement
39 Записывает в ChainMapList значение InChainList
43 Вызывает SourceChainOptions.Reset()
44 Вызывает SourceChainOptions.Add(MakeShareable(new FString(TEXT("None"))))
45 Объявляет — const UIKRigDefinition* SourceIKRig = ChainMapList.Pin()->Config.Controller->GetIKRig(ERetargetSourceOrTarget::Source);
46 Если (SourceIKRig)
48   Объявляет — const TArray<FBoneChain>& Chains = SourceIKRig->GetRetargetChains();
49   Перебор — for (const FBoneChain& BoneChain : Chains)
51     Вызывает SourceChainOptions.Add(MakeShareable(new FString(BoneChain.ChainName.ToString())))
55 Вызывает SMultiColumnTableRow< FRetargetChainMapElementPtr >::Construct( FSuperRowType::FArguments(), InOwnerTableView )
```

<a id="sym-70878"></a>

## SIKRetargetChainMapRow::GenerateWidgetForColumn

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetChainMapList.cpp, строка 58 · function

```
TSharedRef<SWidget> SIKRetargetChainMapRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 58–148

```
60 Если (ColumnName == ColumnId_TargetChainLabel)
62   Объявляет — TSharedRef<SWidget> NewWidget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(3.0f, 1.0f) [ SNew(STextBlock) .Text(FText::FromName(ChainMapElement.Pin()->TargetChainName)) .Font(FAppStyle::GetFontStyle(TEXT("BoldFont"))) ];
74   Возвращает NewWidget
77 Если (ColumnName == ColumnId_SourceChainLabel)
79   Объявляет — TSharedRef<SWidget> NewWidget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(3.0f, 1.0f) [ SNew(SSearchableComboBox) .OptionsSource(&SourceChainOptions) .IsEnabled_Lambda([this]() { return ChainMapList.Pin()->Config.bEnableChainMapping; }) .OnGenerateWidget_Lambda([](TSharedPtr<FString> InItem) { return SNew(STextBlock).Text(FText::FromString(*InItem.Get())); }) .OnSelectionChanged(this, &SIKRetargetChainMapRow::OnSourceChainComboSelectionChanged) [ SNew(STextBlock) .Text(this, &SIKRetargetChainMapRow::GetSourceChainName) ] ];
102   Возвращает NewWidget
105 Если (ColumnName == ColumnId_IKGoalNameLabel)
107   Объявляет — TSharedRef<SWidget> NewWidget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(3.0f, 1.0f) [ SNew(STextBlock) .Text(GetTargetIKGoalName()) .Font(FAppStyle::GetFontStyle(TEXT("BoldFont"))) ];
119   Возвращает NewWidget
122 Если (ColumnName == ColumnId_ResetLabel)
124   Объявляет — TSharedRef<SWidget> NewWidget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(3.0f, 1.0f) [ SNew(SButton) .OnClicked(this, &SIKRetargetChainMapRow::OnResetToDefaultClicked) .Visibility(this, &SIKRetargetChainMapRow::GetResetToDefaultVisibility) .ToolTipText(LOCTEXT("ResetChainToDefaultToolTip", "Reset Chain Settings to Default")) .ButtonStyle(FAppStyle::Get(), "NoBorder") .Content() [ SNew(SImage) .Image(FAppStyle::GetBrush("PropertyWindow.DiffersFromDefault")) ] ];
143   Возвращает NewWidget
146 Вызывает checkNoEntry()
147 Возвращает SNullWidget::NullWidget
```

<a id="sym-70879"></a>

## SIKRetargetChainMapRow::GenerateWidgetForColumn::__anon895d90a70102

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetChainMapList.cpp, строка 89 · function

```
SIKRetargetChainMapRow::GenerateWidgetForColumn::__anon895d90a70102()
```

Лямбда AST · строки 89–91

```
88 Захват лямбды — [this]
90 Возвращает ChainMapList.Pin()->Config.bEnableChainMapping
```

<a id="sym-70880"></a>

## SIKRetargetChainMapRow::GenerateWidgetForColumn::__anon895d90a70202

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetChainMapList.cpp, строка 93 · function

```
SIKRetargetChainMapRow::GenerateWidgetForColumn::__anon895d90a70202(TSharedPtr<FString> InItem)
```

Лямбда AST · строки 93–95

```
92 Захват лямбды — []
94 Возвращает SNew(STextBlock).Text(FText::FromString(*InItem.Get()))
```

<a id="sym-70881"></a>

## SIKRetargetChainMapRow::OnResetToDefaultClicked

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetChainMapList.cpp, строка 150 · function

```
FReply SIKRetargetChainMapRow::OnResetToDefaultClicked()
```

AST · строки 150–154

```
152 Вызывает ChainMapList.Pin()->ResetChainSettings(ChainMapElement.Pin()->TargetChainName)
153 Возвращает FReply::Handled()
```

<a id="sym-70882"></a>

## SIKRetargetChainMapRow::GetResetToDefaultVisibility

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetChainMapList.cpp, строка 156 · function

```
EVisibility SIKRetargetChainMapRow::GetResetToDefaultVisibility() const
```

AST · строки 156–168

```
158 Объявляет — UIKRetargeterController* RetargeterController = ChainMapList.Pin()->Config.Controller.Get();
159 Если (!RetargeterController)
161   Возвращает EVisibility::Hidden
164 Объявляет — const FName TargetChainName = ChainMapElement.Pin()->TargetChainName;
165 Объявляет — const FName OpName = ChainMapList.Pin()->Config.OpWithChainSettings;
166 Объявляет — bool bAreSettingsAtDefault = RetargeterController->AreChainSettingsAtDefault(TargetChainName, OpName);
167 Возвращает bAreSettingsAtDefault ? EVisibility::Hidden : EVisibility::Visible
```

<a id="sym-70883"></a>

## SIKRetargetChainMapRow::OnSourceChainComboSelectionChanged

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetChainMapList.cpp, строка 170 · function

```
void SIKRetargetChainMapRow::OnSourceChainComboSelectionChanged(TSharedPtr<FString> InName,ESelectInfo::Type SelectInfo)
```

AST · строки 170–182

```
172 Объявляет — UIKRetargeterController* RetargeterController = ChainMapList.Pin()->Config.Controller.Get();
173 Если (!RetargeterController)
175   Завершает вызов без значения
178 Объявляет — const FName SourceChainName = FName(*InName.Get());
179 Объявляет — const FName TargetChainName = ChainMapElement.Pin()->TargetChainName;
180 Объявляет — const FName OpWithMappingName = ChainMapList.Pin()->Config.OpWithChainMapping;
181 Вызывает RetargeterController->SetSourceChain(SourceChainName, TargetChainName, OpWithMappingName)
```

<a id="sym-70884"></a>

## SIKRetargetChainMapRow::GetSourceChainName

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetChainMapList.cpp, строка 184 · function

```
FText SIKRetargetChainMapRow::GetSourceChainName() const
```

AST · строки 184–196

```
186 Объявляет — UIKRetargeterController* RetargeterController = ChainMapList.Pin()->Config.Controller.Get();
187 Если (!RetargeterController)
189   Возвращает FText::FromName(NAME_None)
192 Объявляет — const FName TargetChainName = ChainMapElement.Pin()->TargetChainName;
193 Объявляет — const FName OpName = ChainMapList.Pin()->Config.OpWithChainMapping;
194 Объявляет — const FName SourceChainName = RetargeterController->GetSourceChain(TargetChainName, OpName);
195 Возвращает FText::FromName(SourceChainName)
```

<a id="sym-70885"></a>

## SIKRetargetChainMapRow::GetTargetIKGoalName

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetChainMapList.cpp, строка 198 · function

```
FText SIKRetargetChainMapRow::GetTargetIKGoalName() const
```

AST · строки 198–226

```
200 Объявляет — UIKRetargeterController* RetargeterController = ChainMapList.Pin()->Config.Controller.Get();
201 Если (!RetargeterController)
203   Возвращает FText()
206 Объявляет — const FName OpName = ChainMapList.Pin()->Config.OpWithChainMapping;
207 Объявляет — const UIKRigDefinition* IKRig = RetargeterController->GetTargetIKRigForOp(OpName);
208 Если (!IKRig)
210   Возвращает FText()
213 Объявляет — const UIKRigController* RigController = UIKRigController::GetController(IKRig);
214 Объявляет — const FBoneChain* Chain = RigController->GetRetargetChainByName(ChainMapElement.Pin()->TargetChainName);
215 Если (!Chain)
217   Возвращает FText()
220 Если (Chain->IKGoalName == NAME_None)
222   Возвращает FText::FromString("")
225 Возвращает FText::FromName(Chain->IKGoalName)
```

<a id="sym-70886"></a>

## SIKRetargetChainMapList::Construct

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetChainMapList.cpp, строка 228 · function

```
void SIKRetargetChainMapList::Construct(const FArguments & InArgs)
```

AST · строки 228–393

```
230 Записывает в Config значение InArgs._InChainMapListConfig
231 Если (!ensure(Config.IsValid()))
233   Завершает вызов без значения
237 Объявляет — TWeakPtr<SIKRetargetChainMapList> WeakSelf = StaticCastWeakPtr<SIKRetargetChainMapList>(AsWeak());
238 Вызывает Config.Controller->OnRetargeterNeedsInitialized().AddLambda([WeakSelf]() { if (WeakSelf.IsValid()) { WeakSelf.Pin()->RefreshView(); } })
246 Записывает в TextFilter значение MakeShareable(new FTextFilterExpressionEvaluator(ETextFilterExpressionEvaluatorMode::BasicString))
249 Объявляет — FDetailsViewArgs DetailsViewArgs;
250 Записывает в DetailsViewArgs.bAllowSearch значение false
251 Записывает в DetailsViewArgs.bLockable значение false
252 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
253 Записывает в DetailsViewArgs.bAllowMultipleTopLevelObjects значение false
254 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::ENameAreaSettings::HideNameArea
256 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
257 Записывает в DetailsView значение PropertyModule.CreateDetailView(DetailsViewArgs)
259 Объявляет — auto GenerateHeaderRow = [this]() -> TSharedPtr<SHeaderRow> { TSharedRef<SHeaderRow> HeaderRowWidget = SNew(SHeaderRow); HeaderRowWidget->AddColumn(SHeaderRow::Column(ColumnId_TargetChainLabel) .HAlignHeader(HAlign_Center) .DefaultLabel(LOCTEXT("TargetColumnLabel", "Target Chain")) .DefaultTooltip(LOCTEXT("TargetChainToolTip", "The chain on the target skeleton to copy animation TO."))); HeaderRowWidget->AddColumn(SHeaderRow::Column(ColumnId_IKGoalNameLabel) .HAlignHeader(HAlign_Center) .Visibility_Lambda([this]() { return Config.bEnableGoalColumn ? EVisibility::Visible : EVisibility::Collapsed; }) .DefaultLabel(LOCTEXT("IKColumnLabel", "Target IK Goal")) .DefaultTooltip(LOCTEXT("IKGoalToolTip", "The IK Goal assigned to the target chain (if any). Note, this goal should be on the LAST bone in the chain."))); HeaderRowWidget->AddColumn(SHeaderRow::Column(ColumnId_SourceChainLabel) .HAlignHeader(HAlign_Center) .DefaultLabel(LOCTEXT("SourceColumnLabel", "Source Chain")) .DefaultTooltip(LOCTEXT("SourceChainToolTip", "The chain on the source skeleton to copy animation FROM."))); if (Config.ChainSettingsGetterFunc.IsSet()) { HeaderRowWidget->AddColumn(SHeaderRow::Column(ColumnId_ResetLabel) .HAlignHeader(HAlign_Center) .FixedWidth(50.0f) .DefaultLabel(LOCTEXT("ResetColumnLabel", "Reset")) .DefaultTooltip(LOCTEXT("ResetChainToolTip", "Reset the settings for this chain on this op."))); } return HeaderRowWidget; };
295 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(2.0f) .AutoHeight() [ SNew(SHorizontalBox) // filter list text field +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SSearchBox) .IsEnabled(this, &SIKRetargetChainMapList::IsListEnabled) .SelectAllTextWhenFocused(true) .OnTextChanged( this, &SIKRetargetChainMapList::OnFilterTextChanged ) .HintText( LOCTEXT( "SearchBoxHint", "Filter Chain List...") ) ] // filter list options +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(6.f, 0.0)) .VAlign(VAlign_Center) [ SNew(SComboButton) .ComboButtonStyle(&FAppStyle::Get().GetWidgetStyle<FComboButtonStyle>("SimpleComboButton")) .ForegroundColor(FSlateColor::UseStyle()) .ContentPadding(2.0f) .IsEnabled(this, &SIKRetargetChainMapList::IsListEnabled) .OnGetMenuContent( this, &SIKRetargetChainMapList::CreateFilterMenuWidget ) .ToolTipText( LOCTEXT("ChainMapFilterToolTip", "Filter list of chain mappings.")) .HasDownArrow(true) .ButtonContent() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Settings")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] // chain mapping menu +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(6.f, 0.0)) [ SNew(SComboButton) .ComboButtonStyle(&FAppStyle::Get().GetWidgetStyle<FComboButtonStyle>("SimpleComboButton")) .ForegroundColor(FSlateColor::UseStyle()) .ContentPadding(2.0f) .Visibility_Lambda([this]() { const bool bIsVisible = IsChainMappingEnabled(); return bIsVisible ? EVisibility::Visible : EVisibility::Collapsed; }) .ToolTipText(LOCTEXT("AutoMapButtonToolTip", "Automatically assign source chains based on matching rule.")) .OnGetMenuContent( this, &SIKRetargetChainMapList::CreateChainMapMenuWidget ) .HasDownArrow(true) .ButtonContent() [ SNew(STextBlock).Text(LOCTEXT("AutoMapButtonLabel", "Auto-Map Chains")) ] ] ] // chain list view +SVerticalBox::Slot() [ SNew(SBox) .MaxDesiredHeight(300.0f) [ SAssignNew(ListView, SRetargetChainMapListViewType ) .ScrollbarVisibility(EVisibility::Visible) .SelectionMode(ESelectionMode::Multi) .IsEnabled(this, &SIKRetargetChainMapList::IsListEnabled) .ListItemsSource( &ListViewItems ) .OnGenerateRow( this, &SIKRetargetChainMapList::MakeListRowWidget ) .OnMouseButtonClick_Lambda([this](TSharedPtr<FRetargetChainMapElement> Item) { OnItemClicked(Item); }) .HeaderRow ( GenerateHeaderRow() ) ] ] + SVerticalBox::Slot() .AutoHeight() [ DetailsView.ToSharedRef() ] ]
392 Вызывает RefreshView()
```

<a id="sym-70887"></a>

## SIKRetargetChainMapList::Construct::__anon895d90a70302

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetChainMapList.cpp, строка 239 · function

```
SIKRetargetChainMapList::Construct::__anon895d90a70302()
```

Лямбда AST · строки 239–244

```
238 Захват лямбды — [WeakSelf]
240 Если (WeakSelf.IsValid())
242   Вызывает WeakSelf.Pin()->RefreshView()
```

<a id="sym-70888"></a>

## SIKRetargetChainMapList::Construct::__anon895d90a70402

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetChainMapList.cpp, строка 260 · function

```
TSharedPtr<SHeaderRow> SIKRetargetChainMapList::Construct::__anon895d90a70402()
```

Лямбда AST · строки 260–293

```
259 Захват лямбды — [this]
261 Объявляет — TSharedRef<SHeaderRow> HeaderRowWidget = SNew(SHeaderRow);
263 Вызывает HeaderRowWidget->AddColumn(SHeaderRow::Column(ColumnId_TargetChainLabel) .HAlignHeader(HAlign_Center) .DefaultLabel(LOCTEXT("TargetColumnLabel", "Target Chain")) .DefaultTooltip(LOCTEXT("TargetChainToolTip", "The chain on the target skeleton to copy animation TO.")))
268 Вызывает HeaderRowWidget->AddColumn(SHeaderRow::Column(ColumnId_IKGoalNameLabel) .HAlignHeader(HAlign_Center) .Visibility_Lambda([this]() { return Config.bEnableGoalColumn ? EVisibility::Visible : EVisibility::Collapsed; }) .DefaultLabel(LOCTEXT("IKColumnLabel", "Target IK Goal")) .DefaultTooltip(LOCTEXT("IKGoalToolTip", "The IK Goal assigned to the target chain (if any). Note, this goal should be on the LAST bone in the chain.")))
278 Вызывает HeaderRowWidget->AddColumn(SHeaderRow::Column(ColumnId_SourceChainLabel) .HAlignHeader(HAlign_Center) .DefaultLabel(LOCTEXT("SourceColumnLabel", "Source Chain")) .DefaultTooltip(LOCTEXT("SourceChainToolTip", "The chain on the source skeleton to copy animation FROM.")))
283 Если (Config.ChainSettingsGetterFunc.IsSet())
285   Вызывает HeaderRowWidget->AddColumn(SHeaderRow::Column(ColumnId_ResetLabel) .HAlignHeader(HAlign_Center) .FixedWidth(50.0f) .DefaultLabel(LOCTEXT("ResetColumnLabel", "Reset")) .DefaultTooltip(LOCTEXT("ResetChainToolTip", "Reset the settings for this chain on this op.")))
292 Возвращает HeaderRowWidget
```

<a id="sym-70889"></a>

## SIKRetargetChainMapList::Construct::__anon895d90a70402::__anon895d90a70502

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetChainMapList.cpp, строка 271 · function

```
SIKRetargetChainMapList::Construct::__anon895d90a70402::__anon895d90a70502()
```

Лямбда AST · строки 271–273

```
270 Захват лямбды — [this]
272 Возвращает Config.bEnableGoalColumn ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-70890"></a>

## SIKRetargetChainMapList::Construct::__anon895d90a70602

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetChainMapList.cpp, строка 349 · function

```
SIKRetargetChainMapList::Construct::__anon895d90a70602()
```

Лямбда AST · строки 349–352

```
348 Захват лямбды — [this]
350 Объявляет — const bool bIsVisible = IsChainMappingEnabled();
351 Возвращает bIsVisible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-70891"></a>

## SIKRetargetChainMapList::Construct::__anon895d90a70702

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetChainMapList.cpp, строка 376 · function

```
SIKRetargetChainMapList::Construct::__anon895d90a70702(TSharedPtr<FRetargetChainMapElement> Item)
```

Лямбда AST · строки 376–378

```
375 Захват лямбды — [this]
377 Вызывает OnItemClicked(Item)
```

<a id="sym-70892"></a>

## SIKRetargetChainMapList::ClearSelection

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetChainMapList.cpp, строка 395 · function

```
void SIKRetargetChainMapList::ClearSelection() const
```

Передаёт управление ListView->ClearSelection без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 395–398

```
397 Вызывает ListView->ClearSelection()
```

<a id="sym-70893"></a>

## SIKRetargetChainMapList::ResetChainSettings

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetChainMapList.cpp, строка 400 · function

```
void SIKRetargetChainMapList::ResetChainSettings(const FName InTargetChainName) const
```

AST · строки 400–414

```
402 Вызывает Config.Controller->ResetChainSettingsToDefault(InTargetChainName, Config.OpWithChainSettings)
405 Перебор — for (TObjectPtr<UObject> Wrapper : AllStructWrappers)
407   Если (UIKRigStructWrapperBase* WrapperBase = Cast<UIKRigStructWrapperBase>(Wrapper))
409     Вызывает WrapperBase->UpdateWrapperStructWithLatestValues()
413 Вызывает DetailsView->ForceRefresh()
```

<a id="sym-70894"></a>

## SIKRetargetChainMapList::AddReferencedObjects

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetChainMapList.cpp, строка 416 · function

```
void SIKRetargetChainMapList::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObjects с аргументами AllStructWrappers. Сам вызов записан как отдельная инструкция.

AST · строки 416–419

```
418 Вызывает Collector.AddReferencedObjects(AllStructWrappers)
```

<a id="sym-70895"></a>

## SIKRetargetChainMapList::IsListEnabled

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetChainMapList.cpp, строка 421 · function

```
bool SIKRetargetChainMapList::IsListEnabled() const
```

Возвращает результат Config.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 421–424

```
423 Возвращает Config.IsValid()
```

<a id="sym-70896"></a>

## SIKRetargetChainMapList::IsChainMappingEnabled

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetChainMapList.cpp, строка 426 · function

```
bool SIKRetargetChainMapList::IsChainMappingEnabled() const
```

AST · строки 426–445

```
428 Если (!Config.IsValid())
430   Возвращает false
433 Если (!Config.bEnableChainMapping)
435   Возвращает false
438 Объявляет — const FRetargetChainMapping* ChainMapping = Config.Controller->GetChainMapping(Config.OpWithChainMapping);
439 Если (!ChainMapping)
441   Возвращает false
444 Возвращает ChainMapping->IsReady()
```

<a id="sym-70897"></a>

## SIKRetargetChainMapList::RefreshView

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetChainMapList.cpp, строка 447 · function

```
void SIKRetargetChainMapList::RefreshView()
```

AST · строки 447–548

```
449 Если (!Config.Controller.IsValid())
451   Завершает вызов без значения
454 Объявляет — auto FilterString = [this](const FString& StringToTest) ->bool { return TextFilter->TestTextFilter(FBasicStringFilterExpressionContext(StringToTest)); };
459 Объявляет — auto DoesChainHaveIK = [this](const FName TargetChainName) ->bool { const UIKRigDefinition* IKRig = Config.Controller->GetTargetIKRigForOp(Config.OpWithChainMapping); if (!IKRig) { return false; } const UIKRigController* RigController = UIKRigController::GetController(IKRig); const FBoneChain* Chain = RigController->GetRetargetChainByName(TargetChainName); if (!Chain) { return false; } return Chain->IKGoalName != NAME_None; };
478 Объявляет — FName SelectedChainName = NAME_None;
479 Объявляет — TArray<TSharedPtr<FRetargetChainMapElement>> SelectedItems = ListView->GetSelectedItems();
480 Если (!SelectedItems.IsEmpty())
482   Записывает в SelectedChainName значение SelectedItems[0].Get()->TargetChainName
486 Вызывает ListViewItems.Reset()
489 Объявляет — const FRetargetChainMapping* ChainMapping = Config.Controller->GetChainMapping(Config.OpWithChainMapping);
490 Если (!ChainMapping)
492   Завершает вызов без значения
495 Если (!ChainMapping->HasAnyChains())
498   Завершает вызов без значения
502 Объявляет — static FName LiteralNone = FName("None");
503 Объявляет — const TArray<FRetargetChainPair>& ChainMap = ChainMapping->GetChainPairs();
504 Перебор — for (const FRetargetChainPair& ChainPair : ChainMap)
506   Объявляет — const FName TargetChainName = ChainPair.TargetChainName;
507   Объявляет — const FName SourceChainName = ChainPair.SourceChainName;
510   Если (!(TextFilter->GetFilterText().IsEmpty() || FilterString(SourceChainName.ToString()) || FilterString(TargetChainName.ToString())))
514     Переходит к следующей итерации — continue;
518   Объявляет — const bool bFilterNonIKChains = Config.Filter.bHideChainsWithoutIK || Config.Filter.bNeverShowChainsWithoutIK;
519   Если (bFilterNonIKChains && !DoesChainHaveIK(TargetChainName))
521     Переходит к следующей итерации — continue;
525   Если (Config.Filter.bHideMappedChains && SourceChainName != LiteralNone)
527     Переходит к следующей итерации — continue;
531   Если (Config.Filter.bHideUnmappedChains && SourceChainName == LiteralNone)
533     Переходит к следующей итерации — continue;
537   Объявляет — TSharedPtr<FRetargetChainMapElement> ChainItem = FRetargetChainMapElement::Make(TargetChainName);
538   Вызывает ListViewItems.Add(ChainItem)
541   Если (ChainItem.Get()->TargetChainName == SelectedChainName)
543     Вызывает ListView->SetSelection(ChainItem)
547 Вызывает ListView->RequestListRefresh()
```

<a id="sym-70898"></a>

## SIKRetargetChainMapList::RefreshView::__anon895d90a70802

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetChainMapList.cpp, строка 455 · function

```
bool SIKRetargetChainMapList::RefreshView::__anon895d90a70802(const FString& StringToTest)
```

Лямбда AST · строки 455–457

```
454 Захват лямбды — [this]
456 Возвращает TextFilter->TestTextFilter(FBasicStringFilterExpressionContext(StringToTest))
```

<a id="sym-70899"></a>

## SIKRetargetChainMapList::RefreshView::__anon895d90a70902

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetChainMapList.cpp, строка 460 · function

```
bool SIKRetargetChainMapList::RefreshView::__anon895d90a70902(const FName TargetChainName)
```

Лямбда AST · строки 460–475

```
459 Захват лямбды — [this]
461 Объявляет — const UIKRigDefinition* IKRig = Config.Controller->GetTargetIKRigForOp(Config.OpWithChainMapping);
462 Если (!IKRig)
464   Возвращает false
467 Объявляет — const UIKRigController* RigController = UIKRigController::GetController(IKRig);
468 Объявляет — const FBoneChain* Chain = RigController->GetRetargetChainByName(TargetChainName);
469 Если (!Chain)
471   Возвращает false
474 Возвращает Chain->IKGoalName != NAME_None
```

<a id="sym-70900"></a>

## SIKRetargetChainMapList::CreateFilterMenuWidget

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetChainMapList.cpp, строка 550 · function

```
TSharedRef<SWidget> SIKRetargetChainMapList::CreateFilterMenuWidget()
```

AST · строки 550–637

```
552 Объявляет — const FUIAction FilterHideMappedAction = FUIAction( FExecuteAction::CreateLambda([this] { Config.Filter.bHideMappedChains = !Config.Filter.bHideMappedChains; RefreshView(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return Config.Filter.bHideMappedChains; }));
564 Объявляет — const FUIAction FilterOnlyUnMappedAction = FUIAction( FExecuteAction::CreateLambda([this] { Config.Filter.bHideUnmappedChains = !Config.Filter.bHideUnmappedChains; RefreshView(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return Config.Filter.bHideUnmappedChains; }));
576 Объявляет — const FUIAction FilterIKChainAction = FUIAction( FExecuteAction::CreateLambda([this] { Config.Filter.bHideChainsWithoutIK = !Config.Filter.bHideChainsWithoutIK; RefreshView(); }), FCanExecuteAction::CreateLambda([this]() { return !Config.Filter.bNeverShowChainsWithoutIK; }), FIsActionChecked::CreateLambda([this]() { return Config.Filter.bHideChainsWithoutIK; }));
591 Объявляет — static constexpr bool CloseAfterSelection = true;
592 Объявляет — FMenuBuilder MenuBuilder(CloseAfterSelection, MenuCommandList);
594 Вызывает MenuBuilder.BeginSection("Chain Map Filters", LOCTEXT("ChainMapFiltersSection", "Filter Chain Mappings"))
596 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("HideMappedLabel", "Hide Mapped Chains"), LOCTEXT("HideMappedTooltip", "Hide chains mapped to a source chain."), FSlateIcon(), FilterHideMappedAction, NAME_None, EUserInterfaceActionType::Check)
604 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("HideUnMappedLabel", "Hide Unmapped Chains"), LOCTEXT("HideUnMappedTooltip", "Hide chains not mapped to a source chain."), FSlateIcon(), FilterOnlyUnMappedAction, NAME_None, EUserInterfaceActionType::Check)
612 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("HideNonIKLabel", "Hide Chains Without IK"), LOCTEXT("HideNonIKTooltip", "Hide chains not using IK."), FSlateIcon(), FilterIKChainAction, NAME_None, EUserInterfaceActionType::Check)
620 Вызывает MenuBuilder.EndSection()
622 Вызывает MenuBuilder.BeginSection("Clear", LOCTEXT("ClearMapFiltersSection", "Clear"))
624 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ClearMapFilterLabel", "Clear Filters"), LOCTEXT("ClearMapFilterTooltip", "Clear all filters to show all chain mappings."), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this] { Config.Filter.Reset(); RefreshView(); })))
634 Вызывает MenuBuilder.EndSection()
636 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-70901"></a>

## SIKRetargetChainMapList::CreateFilterMenuWidget::__anon895d90a70a02

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetChainMapList.cpp, строка 554 · function

```
SIKRetargetChainMapList::CreateFilterMenuWidget::__anon895d90a70a02
```

Лямбда AST · строки 554–557

```
553 Захват лямбды — [this]
555 Записывает в Config.Filter.bHideMappedChains значение !Config.Filter.bHideMappedChains
556 Вызывает RefreshView()
```

<a id="sym-70902"></a>

## SIKRetargetChainMapList::CreateFilterMenuWidget::__anon895d90a70b02

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetChainMapList.cpp, строка 560 · function

```
SIKRetargetChainMapList::CreateFilterMenuWidget::__anon895d90a70b02()
```

Лямбда AST · строки 560–562

```
559 Захват лямбды — [this]
561 Возвращает Config.Filter.bHideMappedChains
```

<a id="sym-70903"></a>

## SIKRetargetChainMapList::CreateFilterMenuWidget::__anon895d90a70c02

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetChainMapList.cpp, строка 566 · function

```
SIKRetargetChainMapList::CreateFilterMenuWidget::__anon895d90a70c02
```

Лямбда AST · строки 566–569

```
565 Захват лямбды — [this]
567 Записывает в Config.Filter.bHideUnmappedChains значение !Config.Filter.bHideUnmappedChains
568 Вызывает RefreshView()
```

<a id="sym-70904"></a>

## SIKRetargetChainMapList::CreateFilterMenuWidget::__anon895d90a70d02

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetChainMapList.cpp, строка 572 · function

```
SIKRetargetChainMapList::CreateFilterMenuWidget::__anon895d90a70d02()
```

Лямбда AST · строки 572–574

```
571 Захват лямбды — [this]
573 Возвращает Config.Filter.bHideUnmappedChains
```

<a id="sym-70905"></a>

## SIKRetargetChainMapList::CreateFilterMenuWidget::__anon895d90a70e02

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetChainMapList.cpp, строка 578 · function

```
SIKRetargetChainMapList::CreateFilterMenuWidget::__anon895d90a70e02
```

Лямбда AST · строки 578–581

```
577 Захват лямбды — [this]
579 Записывает в Config.Filter.bHideChainsWithoutIK значение !Config.Filter.bHideChainsWithoutIK
580 Вызывает RefreshView()
```

<a id="sym-70906"></a>

## SIKRetargetChainMapList::CreateFilterMenuWidget::__anon895d90a70f02

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetChainMapList.cpp, строка 583 · function

```
SIKRetargetChainMapList::CreateFilterMenuWidget::__anon895d90a70f02()
```

Лямбда AST · строки 583–585

```
582 Захват лямбды — [this]
584 Возвращает !Config.Filter.bNeverShowChainsWithoutIK
```

<a id="sym-70907"></a>

## SIKRetargetChainMapList::CreateFilterMenuWidget::__anon895d90a71002

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetChainMapList.cpp, строка 587 · function

```
SIKRetargetChainMapList::CreateFilterMenuWidget::__anon895d90a71002()
```

Лямбда AST · строки 587–589

```
586 Захват лямбды — [this]
588 Возвращает Config.Filter.bHideChainsWithoutIK
```

<a id="sym-70908"></a>

## SIKRetargetChainMapList::CreateFilterMenuWidget::__anon895d90a71102

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetChainMapList.cpp, строка 629 · function

```
SIKRetargetChainMapList::CreateFilterMenuWidget::__anon895d90a71102
```

Лямбда AST · строки 629–632

```
628 Захват лямбды — [this]
630 Вызывает Config.Filter.Reset()
631 Вызывает RefreshView()
```

<a id="sym-70909"></a>

## SIKRetargetChainMapList::OnFilterTextChanged

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetChainMapList.cpp, строка 639 · function

```
void SIKRetargetChainMapList::OnFilterTextChanged(const FText & SearchText)
```

AST · строки 639–643

```
641 Вызывает TextFilter->SetFilterText(SearchText)
642 Вызывает RefreshView()
```

<a id="sym-70910"></a>

## SIKRetargetChainMapList::MakeListRowWidget

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetChainMapList.cpp, строка 645 · function

```
TSharedRef<ITableRow> SIKRetargetChainMapList::MakeListRowWidget(TSharedPtr<FRetargetChainMapElement> InElement,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 645–653

```
649 Возвращает InElement->MakeListRowWidget( OwnerTable, InElement.ToSharedRef(), SharedThis(this))
```

<a id="sym-70911"></a>

## SIKRetargetChainMapList::OnItemClicked

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetChainMapList.cpp, строка 655 · function

```
void SIKRetargetChainMapList::OnItemClicked(TSharedPtr<FRetargetChainMapElement> InItem)
```

AST · строки 655–680

```
658 Объявляет — TArray<FName> SelectedChains;
659 Объявляет — TArray<TSharedPtr<FRetargetChainMapElement>> SelectedItems = ListView.Get()->GetSelectedItems();
660 Перебор — for (const TSharedPtr<FRetargetChainMapElement>& Item : SelectedItems)
662   Вызывает SelectedChains.Add(Item.Get()->TargetChainName)
666 Вызывает AllStructWrappers.Reset()
667 Если (Config.ChainSettingsGetterFunc.IsSet())
669   Перебор — for (const FName SelectedChainName : SelectedChains)
671     Объявляет — UObject* StructWrapper = Config.ChainSettingsGetterFunc(SelectedChainName);
672     Если (IsValid(StructWrapper))
674       Вызывает AllStructWrappers.Add(StructWrapper)
679 Вызывает DetailsView->SetObjects(AllStructWrappers)
```

<a id="sym-70912"></a>

## SIKRetargetChainMapList::CreateChainMapMenuWidget

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetChainMapList.cpp, строка 682 · function

```
TSharedRef<SWidget> SIKRetargetChainMapList::CreateChainMapMenuWidget()
```

AST · строки 682–778

```
684 Объявляет — const FUIAction MapAllByFuzzyNameAction = FUIAction( FExecuteAction::CreateLambda([this] { constexpr bool bForceRemap = true; AutoMapChains(EAutoMapChainType::Fuzzy, bForceRemap); }), FCanExecuteAction(), FIsActionChecked());
692 Объявляет — const FUIAction MapAllByExactNameAction = FUIAction( FExecuteAction::CreateLambda([this] { constexpr bool bForceRemap = true; AutoMapChains(EAutoMapChainType::Exact, bForceRemap); }), FCanExecuteAction(), FIsActionChecked());
700 Объявляет — const FUIAction MapUnmappedByExactNameAction = FUIAction( FExecuteAction::CreateLambda([this] { constexpr bool bForceRemap = false; AutoMapChains(EAutoMapChainType::Exact, bForceRemap); }), FCanExecuteAction(), FIsActionChecked());
708 Объявляет — const FUIAction MapUnmappedByFuzzyNameAction = FUIAction( FExecuteAction::CreateLambda([this] { constexpr bool bForceRemap = false; AutoMapChains(EAutoMapChainType::Fuzzy, bForceRemap); }), FCanExecuteAction(), FIsActionChecked());
716 Объявляет — const FUIAction ClearAllMappingsAction = FUIAction( FExecuteAction::CreateLambda([this] { constexpr bool bForceRemap = true; AutoMapChains(EAutoMapChainType::Clear, bForceRemap); }), FCanExecuteAction(), FIsActionChecked());
724 Объявляет — static constexpr bool CloseAfterSelection = true;
725 Объявляет — FMenuBuilder MenuBuilder(CloseAfterSelection, MenuCommandList);
727 Вызывает MenuBuilder.BeginSection("Auto-Map Chains Fuzzy", LOCTEXT("FuzzyNameSection", "Fuzzy Name Matching"))
729 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("MapAllByNameFuzzyLabel", "Map All (Fuzzy)"), LOCTEXT("MapAllByNameFuzzyTooltip", "Map all chains to the source chain with the closest name (not necessarily exact)."), FSlateIcon(), MapAllByFuzzyNameAction, NAME_None, EUserInterfaceActionType::Button)
737 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("MapMissingByNameFuzzyLabel", "Map Only Empty (Fuzzy)"), LOCTEXT("MapMissingByNameFuzzyTooltip", "Map all unmapped chains to the source chain with the closest name (not necessarily exact)."), FSlateIcon(), MapUnmappedByFuzzyNameAction, NAME_None, EUserInterfaceActionType::Button)
745 Вызывает MenuBuilder.EndSection()
746 Вызывает MenuBuilder.BeginSection("Auto-Map Chains Exact", LOCTEXT("ExactNameSection", "Exact Name Matching"))
748 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("MapAllByNameExactLabel", "Map All (Exact)"), LOCTEXT("MapAllByNameExactTooltip", "Map all chains with identical name. If no match found, does not change mapping."), FSlateIcon(), MapAllByExactNameAction, NAME_None, EUserInterfaceActionType::Button)
756 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("MapMissingByNameExactLabel", "Map Only Empty (Exact)"), LOCTEXT("MapMissingByNameExactTooltip", "Map unmapped chains using identical name. If no match found, does not change mapping."), FSlateIcon(), MapUnmappedByExactNameAction, NAME_None, EUserInterfaceActionType::Button)
764 Вызывает MenuBuilder.EndSection()
765 Вызывает MenuBuilder.BeginSection("Clear", LOCTEXT("ClearMapSection", "Clear All"))
767 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ClearMapLabel", "Clear All Mappings"), LOCTEXT("ClearMapTooltip", "Map all chains to None."), FSlateIcon(), ClearAllMappingsAction, NAME_None, EUserInterfaceActionType::Button)
775 Вызывает MenuBuilder.EndSection()
777 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-70913"></a>

## SIKRetargetChainMapList::CreateChainMapMenuWidget::__anon895d90a71202

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetChainMapList.cpp, строка 686 · function

```
SIKRetargetChainMapList::CreateChainMapMenuWidget::__anon895d90a71202
```

Лямбда AST · строки 686–689

```
685 Захват лямбды — [this]
687 Объявляет — constexpr bool bForceRemap = true;
688 Вызывает AutoMapChains(EAutoMapChainType::Fuzzy, bForceRemap)
```

<a id="sym-70914"></a>

## SIKRetargetChainMapList::CreateChainMapMenuWidget::__anon895d90a71302

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetChainMapList.cpp, строка 694 · function

```
SIKRetargetChainMapList::CreateChainMapMenuWidget::__anon895d90a71302
```

Лямбда AST · строки 694–697

```
693 Захват лямбды — [this]
695 Объявляет — constexpr bool bForceRemap = true;
696 Вызывает AutoMapChains(EAutoMapChainType::Exact, bForceRemap)
```

<a id="sym-70915"></a>

## SIKRetargetChainMapList::CreateChainMapMenuWidget::__anon895d90a71402

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetChainMapList.cpp, строка 702 · function

```
SIKRetargetChainMapList::CreateChainMapMenuWidget::__anon895d90a71402
```

Лямбда AST · строки 702–705

```
701 Захват лямбды — [this]
703 Объявляет — constexpr bool bForceRemap = false;
704 Вызывает AutoMapChains(EAutoMapChainType::Exact, bForceRemap)
```

<a id="sym-70916"></a>

## SIKRetargetChainMapList::CreateChainMapMenuWidget::__anon895d90a71502

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetChainMapList.cpp, строка 710 · function

```
SIKRetargetChainMapList::CreateChainMapMenuWidget::__anon895d90a71502
```

Лямбда AST · строки 710–713

```
709 Захват лямбды — [this]
711 Объявляет — constexpr bool bForceRemap = false;
712 Вызывает AutoMapChains(EAutoMapChainType::Fuzzy, bForceRemap)
```

<a id="sym-70917"></a>

## SIKRetargetChainMapList::CreateChainMapMenuWidget::__anon895d90a71602

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetChainMapList.cpp, строка 718 · function

```
SIKRetargetChainMapList::CreateChainMapMenuWidget::__anon895d90a71602
```

Лямбда AST · строки 718–721

```
717 Захват лямбды — [this]
719 Объявляет — constexpr bool bForceRemap = true;
720 Вызывает AutoMapChains(EAutoMapChainType::Clear, bForceRemap)
```

<a id="sym-70918"></a>

## SIKRetargetChainMapList::AutoMapChains

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetChainMapList.cpp, строка 780 · function

```
void SIKRetargetChainMapList::AutoMapChains(const EAutoMapChainType AutoMapType,const bool bForceRemap)
```

Передаёт управление Config.Controller->AutoMapChains с аргументами AutoMapType, bForceRemap. Сам вызов записан как отдельная инструкция.

AST · строки 780–784

```
783 Вызывает Config.Controller->AutoMapChains(AutoMapType, bForceRemap)
```

<a id="sym-70919"></a>

## FIKRetargetHierarchyElement::FIKRetargetHierarchyElement

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetHierarchy.cpp, строка 22 · function

```
FIKRetargetHierarchyElement::FIKRetargetHierarchyElement(const FName & InName,const TSharedRef<FIKRetargetEditorController> & InEditorController)
```

AST · строки 22–28

```
25 Инициализирует — : Key(FText::FromName(InName)), Name(InName), EditorController(InEditorController)
28 Пустое тело функции.
```

<a id="sym-70920"></a>

## FIKRetargetHierarchyElement::GetChainName

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetHierarchy.cpp, строка 30 · function

```
FName FIKRetargetHierarchyElement::GetChainName() const
```

AST · строки 30–39

```
32 Объявляет — TSharedPtr<FIKRetargetEditorController> Controller = EditorController.Pin();
33 Если (!Controller)
35   Возвращает NAME_None
38 Возвращает Controller->GetChainDisplayNameForBone(Name, Controller->GetSourceOrTarget())
```

<a id="sym-70921"></a>

## SIKRetargetHierarchyRow::GenerateWidgetForColumn

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetHierarchy.cpp, строка 41 · function

```
TSharedRef<SWidget> SIKRetargetHierarchyRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 41–126

```
43 Объявляет — const FName BoneName = WeakTreeElement.Pin()->Name;
44 Объявляет — ERetargetSourceOrTarget CurrentSkeleton = EditorController.Pin()->GetSourceOrTarget();
45 Объявляет — const bool bIsBoneRetargeted = EditorController.Pin()->IsBoneRetargeted(BoneName, CurrentSkeleton);
48 Объявляет — const FSlateBrush* Brush;
49 Если (bIsBoneRetargeted)
51   Записывает в Brush значение FAppStyle::Get().GetBrush("SkeletonTree.Bone")
53 Иначе
55   Записывает в Brush значение FAppStyle::Get().GetBrush("SkeletonTree.BoneNonWeighted")
59 Объявляет — FTextBlockStyle NormalText = FIKRigEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("IKRig.Tree.NormalText");
60 Объявляет — FTextBlockStyle ItalicText = FIKRigEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("IKRig.Tree.ItalicText");
61 Объявляет — FSlateFontInfo TextFont;
62 Объявляет — FSlateColor TextColor;
63 Если (bIsBoneRetargeted)
66   Записывает в TextFont значение ItalicText.Font
67   Записывает в TextColor значение NormalText.ColorAndOpacity
69 Иначе
71   Записывает в TextFont значение NormalText.Font
72   Записывает в TextColor значение FLinearColor(0.2f, 0.2f, 0.2f, 0.5f)
75 Если (ColumnName == BoneColumnName)
77   Объявляет — TSharedPtr< SHorizontalBox > RowBox;
78   Операция — SAssignNew(RowBox, SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew( SExpanderArrow, SharedThis(this) ) .ShouldDrawWires(true) ]
86   Операция — RowBox->AddSlot() .MaxWidth(18) .FillWidth(1.0) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SImage) .Image(Brush) ]
96   Операция — RowBox->AddSlot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromName(BoneName)) .Font(TextFont) .ColorAndOpacity(TextColor) ]
106   Возвращает RowBox.ToSharedRef()
109 Если (ColumnName == ChainColumnName)
111   Объявляет — TSharedPtr< SHorizontalBox > RowBox;
112   Операция — SAssignNew(RowBox, SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text_Lambda([this](){ return FText::FromName(WeakTreeElement.Pin()->GetChainName()); }) .Font(TextFont) .ColorAndOpacity(TextColor) ]
122   Возвращает RowBox.ToSharedRef()
125 Возвращает SNullWidget::NullWidget
```

<a id="sym-70922"></a>

## SIKRetargetHierarchyRow::GenerateWidgetForColumn::__anon034fe7290102

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetHierarchy.cpp, строка 117 · function

```
SIKRetargetHierarchyRow::GenerateWidgetForColumn::__anon034fe7290102()
```

Лямбда AST · строки 117–117

```
117 Захват лямбды — [this]
117 Возвращает FText::FromName(WeakTreeElement.Pin()->GetChainName())
```

<a id="sym-70923"></a>

## SIKRetargetHierarchy::Construct

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetHierarchy.cpp, строка 128 · function

```
void SIKRetargetHierarchy::Construct(const FArguments & InArgs,TSharedRef<FIKRetargetEditorController> InEditorController)
```

AST · строки 128–263

```
132 Записывает в EditorController значение InEditorController
133 Вызывает EditorController.Pin()->SetHierarchyView(SharedThis(this))
134 Записывает в CommandList значение MakeShared<FUICommandList>()
136 Записывает в TextFilter значение MakeShareable(new FTextFilterExpressionEvaluator(ETextFilterExpressionEvaluatorMode::BasicString))
138 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(2.0f) .AutoHeight() [ SNew(SBox) .Padding(2.0f) .HAlign(HAlign_Center) [ SNew(SSegmentedControl<ERetargetSourceOrTarget>) .Value_Lambda([this]() { return EditorController.Pin()->GetSourceOrTarget(); }) .OnValueChanged_Lambda([this](ERetargetSourceOrTarget Mode) { EditorController.Pin()->SetSourceOrTargetMode(Mode); }) +SSegmentedControl<ERetargetSourceOrTarget>::Slot(ERetargetSourceOrTarget::Source) .Text(LOCTEXT("SourceSkeleton", "Source")) + SSegmentedControl<ERetargetSourceOrTarget>::Slot(ERetargetSourceOrTarget::Target) .Text(LOCTEXT("TargetSkeleton", "Target")) ] ] +SVerticalBox::Slot() .Padding(2.0f) .AutoHeight() [ SNew(SSeparator) ] +SVerticalBox::Slot() .Padding(2.0f) .AutoHeight() [ SAssignNew(EditPoseView, SIKRetargetPoseEditor, InEditorController) ] +SVerticalBox::Slot() .Padding(2.0f) .AutoHeight() [ SNew(SSeparator) ] +SVerticalBox::Slot() .Padding(2.0f) .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SSearchBox) .SelectAllTextWhenFocused(true) .OnTextChanged( this, &SIKRetargetHierarchy::OnFilterTextChanged ) .HintText( LOCTEXT( "SearchBoxHint", "Filter Hierarchy Tree...") ) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(6.f, 0.0)) .VAlign(VAlign_Center) [ SNew(SComboButton) .ComboButtonStyle(&FAppStyle::Get().GetWidgetStyle<FComboButtonStyle>("SimpleComboButton")) .ForegroundColor(FSlateColor::UseStyle()) .ContentPadding(2.0f) .OnGetMenuContent( this, &SIKRetargetHierarchy::CreateFilterMenuWidget ) .ToolTipText( LOCTEXT( "HierarchyFilterToolTip", "Options to filter the hierarchy tree.") ) .HasDownArrow(true) .ButtonContent() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Settings")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] +SVerticalBox::Slot() .Padding(2.0f) [ SNew(SBorder) .Padding(2.0f) .BorderImage(FAppStyle::GetBrush("SCSEditor.TreePanel")) [ SAssignNew(TreeView, SIKRetargetHierarchyTreeView) .TreeItemsSource(&RootElements) .SelectionMode(ESelectionMode::Multi) .OnGenerateRow_Lambda( [this]( TSharedPtr<FIKRetargetHierarchyElement> InItem, const TSharedRef<STableViewBase>& OwnerTable) -> TSharedRef<ITableRow> { return SNew(SIKRetargetHierarchyRow, OwnerTable) .EditorController(EditorController.Pin()) .TreeElement(InItem); }) .OnGetChildren(this, &SIKRetargetHierarchy::HandleGetChildrenForTree) .OnSelectionChanged(this, &SIKRetargetHierarchy::OnSelectionChanged) .OnMouseButtonDoubleClick(this, &SIKRetargetHierarchy::OnItemDoubleClicked) .OnSetExpansionRecursive(this, &SIKRetargetHierarchy::OnSetExpansionRecursive) .HighlightParentNodesForSelection(false) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column(BoneColumnName) .DefaultLabel(LOCTEXT("RetargetBoneNameLabel", "Bone Name")) .FillWidth(0.7f) + SHeaderRow::Column(ChainColumnName) .DefaultLabel(LOCTEXT("RetargetChainNameLabel", "Retarget Chain")) .FillWidth(0.3f) ) ] ] ]
261 Объявляет — constexpr bool IsInitialSetup = true;
262 Вызывает RefreshTreeView(IsInitialSetup)
```

<a id="sym-70924"></a>

## SIKRetargetHierarchy::Construct::__anon034fe7290202

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetHierarchy.cpp, строка 152 · function

```
SIKRetargetHierarchy::Construct::__anon034fe7290202()
```

Лямбда AST · строки 152–154

```
151 Захват лямбды — [this]
153 Возвращает EditorController.Pin()->GetSourceOrTarget()
```

<a id="sym-70925"></a>

## SIKRetargetHierarchy::Construct::__anon034fe7290302

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetHierarchy.cpp, строка 156 · function

```
SIKRetargetHierarchy::Construct::__anon034fe7290302(ERetargetSourceOrTarget Mode)
```

Лямбда AST · строки 156–158

```
155 Захват лямбды — [this]
157 Вызывает EditorController.Pin()->SetSourceOrTargetMode(Mode)
```

<a id="sym-70926"></a>

## SIKRetargetHierarchy::Construct::__anon034fe7290402

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetHierarchy.cpp, строка 235 · function

```
TSharedRef<ITableRow> SIKRetargetHierarchy::Construct::__anon034fe7290402( TSharedPtr<FIKRetargetHierarchyElement> InItem, const TSharedRef<STableViewBase>& OwnerTable)
```

Лямбда AST · строки 235–239

```
232 Захват лямбды — [this]
236 Возвращает SNew(SIKRetargetHierarchyRow, OwnerTable) .EditorController(EditorController.Pin()) .TreeElement(InItem)
```

<a id="sym-70927"></a>

## SIKRetargetHierarchy::ShowItemAfterSelection

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetHierarchy.cpp, строка 265 · function

```
void SIKRetargetHierarchy::ShowItemAfterSelection(FName ItemName)
```

AST · строки 265–292

```
267 Объявляет — TSharedPtr<FIKRetargetHierarchyElement> ItemToShow;
268 Перебор — for (const TSharedPtr<FIKRetargetHierarchyElement>& Element : AllElements)
270   Если (Element.Get()->Name == ItemName)
272     Записывает в ItemToShow значение Element
276 Если (!ItemToShow.IsValid())
278   Завершает вызов без значения
281 Если (GetDefault<UPersonaOptions>()->bExpandTreeOnSelection)
283   Объявляет — TWeakPtr<FIKRetargetHierarchyElement> ItemToExpand = ItemToShow->Parent;
284   Цикл с условием — while(ItemToExpand.IsValid())
286     Вызывает TreeView->SetItemExpansion(ItemToExpand.Pin(), true)
287     Записывает в ItemToExpand значение ItemToExpand.Pin()->Parent
291 Вызывает TreeView->RequestScrollIntoView(ItemToShow)
```

<a id="sym-70928"></a>

## SIKRetargetHierarchy::CreateFilterMenuWidget

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetHierarchy.cpp, строка 294 · function

```
TSharedRef<SWidget> SIKRetargetHierarchy::CreateFilterMenuWidget()
```

AST · строки 294–378

```
296 Объявляет — const FUIAction FilterHideNotInChainAction = FUIAction( FExecuteAction::CreateLambda([this] { FilterOptions.bHideBonesNotInChain = !FilterOptions.bHideBonesNotInChain; RefreshTreeView(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return FilterOptions.bHideBonesNotInChain; }));
308 Объявляет — const FUIAction FilterHideNotRetargetedAction = FUIAction( FExecuteAction::CreateLambda([this] { FilterOptions.bHideNotRetargetedBones = !FilterOptions.bHideNotRetargetedBones; RefreshTreeView(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return FilterOptions.bHideNotRetargetedBones; }));
320 Объявляет — const FUIAction FilterHideRetargetedAction = FUIAction( FExecuteAction::CreateLambda([this] { FilterOptions.bHideRetargetedBones = !FilterOptions.bHideRetargetedBones; RefreshTreeView(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return FilterOptions.bHideRetargetedBones; }));
332 Объявляет — static constexpr bool CloseAfterSelection = true;
333 Объявляет — FMenuBuilder MenuBuilder(CloseAfterSelection, CommandList);
335 Вызывает MenuBuilder.BeginSection("Hierarchy Filters", LOCTEXT("HierarchyFiltersSection", "Hierarchy Filters"))
337 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("HideNotInChainLabel", "Hide Bones Not in a Chain"), LOCTEXT("HideNotInChainTooltip", "Hide bones that are not part of a retarget chain."), FSlateIcon(), FilterHideNotInChainAction, NAME_None, EUserInterfaceActionType::Check)
345 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("HideUnMappedLabel", "Hide Bones Not Retargeted"), LOCTEXT("HideUnMappedTooltip", "Hide bones that are not being affected by the retargeting; either by not being in a retarget chain or being in a chain that is not mapped to anything on the source."), FSlateIcon(), FilterHideNotRetargetedAction, NAME_None, EUserInterfaceActionType::Check)
353 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("HideNonIKLabel", "Hide Retargeted Bones"), LOCTEXT("HideNonIKTooltip", "Hide all bones that are part of a mapped retarget chain."), FSlateIcon(), FilterHideRetargetedAction, NAME_None, EUserInterfaceActionType::Check)
361 Вызывает MenuBuilder.EndSection()
363 Вызывает MenuBuilder.BeginSection("Clear", LOCTEXT("ClearMapFiltersSection", "Clear"))
365 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ClearIKRigHierarchyFilterLabel", "Clear Filters"), LOCTEXT("ClearIKRigHierarchyFilterTooltip", "Clear all filters to show all bones."), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this] { FilterOptions = FRetargetHierarchyFilterOptions(); RefreshTreeView(); })))
375 Вызывает MenuBuilder.EndSection()
377 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-70929"></a>

## SIKRetargetHierarchy::CreateFilterMenuWidget::__anon034fe7290502

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetHierarchy.cpp, строка 298 · function

```
SIKRetargetHierarchy::CreateFilterMenuWidget::__anon034fe7290502
```

Лямбда AST · строки 298–301

```
297 Захват лямбды — [this]
299 Записывает в FilterOptions.bHideBonesNotInChain значение !FilterOptions.bHideBonesNotInChain
300 Вызывает RefreshTreeView()
```

<a id="sym-70930"></a>

## SIKRetargetHierarchy::CreateFilterMenuWidget::__anon034fe7290602

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetHierarchy.cpp, строка 304 · function

```
SIKRetargetHierarchy::CreateFilterMenuWidget::__anon034fe7290602()
```

Лямбда AST · строки 304–306

```
303 Захват лямбды — [this]
305 Возвращает FilterOptions.bHideBonesNotInChain
```

<a id="sym-70931"></a>

## SIKRetargetHierarchy::CreateFilterMenuWidget::__anon034fe7290702

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetHierarchy.cpp, строка 310 · function

```
SIKRetargetHierarchy::CreateFilterMenuWidget::__anon034fe7290702
```

Лямбда AST · строки 310–313

```
309 Захват лямбды — [this]
311 Записывает в FilterOptions.bHideNotRetargetedBones значение !FilterOptions.bHideNotRetargetedBones
312 Вызывает RefreshTreeView()
```

<a id="sym-70932"></a>

## SIKRetargetHierarchy::CreateFilterMenuWidget::__anon034fe7290802

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetHierarchy.cpp, строка 316 · function

```
SIKRetargetHierarchy::CreateFilterMenuWidget::__anon034fe7290802()
```

Лямбда AST · строки 316–318

```
315 Захват лямбды — [this]
317 Возвращает FilterOptions.bHideNotRetargetedBones
```

<a id="sym-70933"></a>

## SIKRetargetHierarchy::CreateFilterMenuWidget::__anon034fe7290902

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetHierarchy.cpp, строка 322 · function

```
SIKRetargetHierarchy::CreateFilterMenuWidget::__anon034fe7290902
```

Лямбда AST · строки 322–325

```
321 Захват лямбды — [this]
323 Записывает в FilterOptions.bHideRetargetedBones значение !FilterOptions.bHideRetargetedBones
324 Вызывает RefreshTreeView()
```

<a id="sym-70934"></a>

## SIKRetargetHierarchy::CreateFilterMenuWidget::__anon034fe7290a02

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetHierarchy.cpp, строка 328 · function

```
SIKRetargetHierarchy::CreateFilterMenuWidget::__anon034fe7290a02()
```

Лямбда AST · строки 328–330

```
327 Захват лямбды — [this]
329 Возвращает FilterOptions.bHideRetargetedBones
```

<a id="sym-70935"></a>

## SIKRetargetHierarchy::CreateFilterMenuWidget::__anon034fe7290b02

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetHierarchy.cpp, строка 370 · function

```
SIKRetargetHierarchy::CreateFilterMenuWidget::__anon034fe7290b02
```

Лямбда AST · строки 370–373

```
369 Захват лямбды — [this]
371 Записывает в FilterOptions значение FRetargetHierarchyFilterOptions()
372 Вызывает RefreshTreeView()
```

<a id="sym-70936"></a>

## SIKRetargetHierarchy::OnFilterTextChanged

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetHierarchy.cpp, строка 380 · function

```
void SIKRetargetHierarchy::OnFilterTextChanged(const FText & SearchText)
```

AST · строки 380–384

```
382 Вызывает TextFilter->SetFilterText(SearchText)
383 Вызывает RefreshTreeView(false)
```

<a id="sym-70937"></a>

## SIKRetargetHierarchy::RefreshTreeView

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetHierarchy.cpp, строка 386 · function

```
void SIKRetargetHierarchy::RefreshTreeView(bool IsInitialSetup)
```

AST · строки 386–547

```
388 Объявляет — const TSharedPtr<FIKRetargetEditorController> Controller = EditorController.Pin();
389 Если (!Controller.IsValid())
391   Завершает вызов без значения
394 Объявляет — const TSharedRef<FIKRetargetEditorController> ControllerRef = Controller.ToSharedRef();
397 Объявляет — const TArray<FName> SelectedBones = Controller->GetSelectedBones();
398 Перебор — for (auto Element : AllElements)
400   Объявляет — const bool bIsSelected = SelectedBones.Contains(Element.Get()->Name);
401   Вызывает TreeView->SetItemSelection(Element, bIsSelected, ESelectInfo::Direct)
405 Вызывает TreeView->SaveAndClearState()
408 Вызывает RootElements.Reset()
409 Вызывает AllElements.Reset()
412 Объявляет — const ERetargetSourceOrTarget SourceOrTarget = Controller->GetSourceOrTarget();
413 Объявляет — const USkeletalMesh* Mesh = Controller->GetSkeletalMesh(SourceOrTarget);
414 Если (!Mesh)
416   Вызывает TreeView->RequestTreeRefresh()
417   Завершает вызов без значения
421 Объявляет — const FReferenceSkeleton& Skeleton = Mesh->GetRefSkeleton();
422 Объявляет — TArray<FName> BoneNames;
423 Объявляет — TArray<int32> ParentIndices;
424 Вызывает BoneNames.AddUninitialized(Skeleton.GetNum())
425 Вызывает ParentIndices.AddUninitialized(Skeleton.GetNum())
426 Цикл — for (int32 BoneIndex=0; BoneIndex<Skeleton.GetNum(); ++BoneIndex)
428   Записывает в BoneNames[BoneIndex] значение Skeleton.GetBoneName(BoneIndex)
429   Записывает в ParentIndices[BoneIndex] значение Skeleton.GetParentIndex(BoneIndex)
432 Объявляет — auto FilterString = [this](const FString& StringToTest) ->bool { return TextFilter->TestTextFilter(FBasicStringFilterExpressionContext(StringToTest)); };
438 Объявляет — TMap<FName, int32> BoneTreeElementIndices;
441 Перебор — for (const FName BoneName : BoneNames)
444   Объявляет — TSharedPtr<FIKRetargetHierarchyElement> BoneElement = MakeShared<FIKRetargetHierarchyElement>(BoneName, ControllerRef);
445   Объявляет — const int32 BoneElementIndex = AllElements.Add(BoneElement);
446   Вызывает BoneTreeElementIndices.Add(BoneName, BoneElementIndex)
449   Объявляет — FName ChainName = Controller->GetChainDisplayNameForBone(BoneName, Controller->GetSourceOrTarget());
452   Если (!(TextFilter->GetFilterText().IsEmpty() || FilterString(BoneName.ToString()) || FilterString(ChainName.ToString())) )
457     Записывает в BoneElement->bIsHidden значение true
461   Если (FilterOptions.bHideBonesNotInChain && ChainName == NAME_None)
463     Записывает в BoneElement->bIsHidden значение true
467   Если (FilterOptions.bHideNotRetargetedBones || FilterOptions.bHideRetargetedBones)
469     Объявляет — const bool bIsRetargeted = Controller->IsBoneRetargeted(BoneName, Controller->GetSourceOrTarget());
471     Если (FilterOptions.bHideRetargetedBones && bIsRetargeted)
473       Записывает в BoneElement->bIsHidden значение true
476     Если (FilterOptions.bHideNotRetargetedBones && !bIsRetargeted)
478       Записывает в BoneElement->bIsHidden значение true
484 Цикл — for (int32 BoneIndex=0; BoneIndex<BoneNames.Num(); ++BoneIndex)
486   Объявляет — const FName BoneName = BoneNames[BoneIndex];
487   Объявляет — TWeakPtr<FIKRetargetHierarchyElement> BoneTreeElement = AllElements[BoneTreeElementIndices[BoneName]];
489   Если (BoneTreeElement.IsValid() && BoneTreeElement.Pin()->bIsHidden)
491     Переходит к следующей итерации — continue;
495   Объявляет — TWeakPtr<FIKRetargetHierarchyElement> FirstNonHiddenParentElement;
496   Объявляет — int32 ParentBoneIndex = ParentIndices[BoneIndex];
497   Цикл с условием — while (true)
499     Если (ParentBoneIndex < 0)
501       Выходит из ближайшего цикла или switch — break;
504     Объявляет — const FName ParentBoneName = BoneNames[ParentBoneIndex];
505     Объявляет — TSharedPtr<FIKRetargetHierarchyElement>& ParentBoneTreeElement = AllElements[BoneTreeElementIndices[ParentBoneName]];
506     Если (!ParentBoneTreeElement->bIsHidden)
508       Записывает в FirstNonHiddenParentElement значение ParentBoneTreeElement
509       Выходит из ближайшего цикла или switch — break;
512     Записывает в ParentBoneIndex значение ParentIndices[ParentBoneIndex]
515   Если (FirstNonHiddenParentElement.IsValid())
518     Вызывает FirstNonHiddenParentElement.Pin()->Children.Add(BoneTreeElement)
520     Записывает в BoneTreeElement.Pin()->Parent значение FirstNonHiddenParentElement
522   Иначе
525     Вызывает RootElements.Add(BoneTreeElement.Pin())
530 Если (IsInitialSetup)
532   Перебор — for (TSharedPtr<FIKRetargetHierarchyElement> RootElement : RootElements)
534     Вызывает SetExpansionRecursive(RootElement, false, true)
537 Иначе
540   Перебор — for (const TSharedPtr<FIKRetargetHierarchyElement>& Element : AllElements)
542     Вызывает TreeView->RestoreState(Element)
546 Вызывает TreeView->RequestTreeRefresh()
```

<a id="sym-70938"></a>

## SIKRetargetHierarchy::RefreshTreeView::__anon034fe7290c02

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetHierarchy.cpp, строка 433 · function

```
bool SIKRetargetHierarchy::RefreshTreeView::__anon034fe7290c02(const FString& StringToTest)
```

Лямбда AST · строки 433–435

```
432 Захват лямбды — [this]
434 Возвращает TextFilter->TestTextFilter(FBasicStringFilterExpressionContext(StringToTest))
```

<a id="sym-70939"></a>

## SIKRetargetHierarchy::HandleGetChildrenForTree

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetHierarchy.cpp, строка 549 · function

```
void SIKRetargetHierarchy::HandleGetChildrenForTree(TSharedPtr<FIKRetargetHierarchyElement> InItem,TArray<TSharedPtr<FIKRetargetHierarchyElement>> & OutChildren)
```

AST · строки 549–557

```
553 Перебор — for (TWeakPtr<FIKRetargetHierarchyElement>& Child : InItem->Children)
555   Вызывает OutChildren.Add(Child.Pin())
```

<a id="sym-70940"></a>

## SIKRetargetHierarchy::OnSelectionChanged

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetHierarchy.cpp, строка 559 · function

```
void SIKRetargetHierarchy::OnSelectionChanged(TSharedPtr<FIKRetargetHierarchyElement> Selection,ESelectInfo::Type SelectInfo)
```

AST · строки 559–583

```
563 Если (SelectInfo == ESelectInfo::Direct)
565   Завершает вызов без значения
568 Объявляет — const TSharedPtr<FIKRetargetEditorController> Controller = EditorController.Pin();
569 Если (!Controller.IsValid())
571   Завершает вызов без значения
574 Объявляет — TArray<FName> SelectedBoneNames;
575 Объявляет — TArray<TSharedPtr<FIKRetargetHierarchyElement>> SelectedItems = TreeView->GetSelectedItems();
576 Перебор — for (auto SelectedItem : SelectedItems)
578   Вызывает SelectedBoneNames.Add(SelectedItem.Get()->Name)
581 Объявляет — constexpr bool bFromHierarchy = true;
582 Вызывает Controller->EditBoneSelection(SelectedBoneNames, ESelectionEdit::Replace, bFromHierarchy)
```

<a id="sym-70941"></a>

## SIKRetargetHierarchy::OnItemDoubleClicked

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetHierarchy.cpp, строка 585 · function

```
void SIKRetargetHierarchy::OnItemDoubleClicked(TSharedPtr<FIKRetargetHierarchyElement> InItem)
```

AST · строки 585–595

```
587 Если (TreeView->IsItemExpanded(InItem))
589   Вызывает SetExpansionRecursive(InItem, false, false)
591 Иначе
593   Вызывает SetExpansionRecursive(InItem, false, true)
```

<a id="sym-70942"></a>

## SIKRetargetHierarchy::OnSetExpansionRecursive

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetHierarchy.cpp, строка 597 · function

```
void SIKRetargetHierarchy::OnSetExpansionRecursive(TSharedPtr<FIKRetargetHierarchyElement> InItem,bool bShouldBeExpanded)
```

Передаёт управление SetExpansionRecursive с аргументами InItem, false, bShouldBeExpanded. Сам вызов записан как отдельная инструкция.

AST · строки 597–600

```
599 Вызывает SetExpansionRecursive(InItem, false, bShouldBeExpanded)
```

<a id="sym-70943"></a>

## SIKRetargetHierarchy::SetExpansionRecursive

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetHierarchy.cpp, строка 602 · function

```
void SIKRetargetHierarchy::SetExpansionRecursive(TSharedPtr<FIKRetargetHierarchyElement> InElement,bool bTowardsParent,bool bShouldBeExpanded)
```

AST · строки 602–623

```
607 Вызывает TreeView->SetItemExpansion(InElement, bShouldBeExpanded)
609 Если (bTowardsParent)
611   Если (InElement->Parent.IsValid())
613     Вызывает SetExpansionRecursive(InElement->Parent.Pin(), bTowardsParent, bShouldBeExpanded)
616 Иначе
618   Цикл — for (int32 ChildIndex = 0; ChildIndex < InElement->Children.Num(); ++ChildIndex)
620     Вызывает SetExpansionRecursive(InElement->Children[ChildIndex].Pin(), bTowardsParent, bShouldBeExpanded)
```

<a id="sym-70944"></a>

## FIKRetargetOverrideSetElement::FIKRetargetOverrideSetElement

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetOverrideManager.cpp, строка 27 · function

```
FIKRetargetOverrideSetElement::FIKRetargetOverrideSetElement(const FName & InName,const TSharedRef<FIKRetargetEditorController> & InEditorController)
```

AST · строки 27–31

```
30 Инициализирует — : Key(FText::FromName(InName)), Name(InName), EditorController(InEditorController)
31 Пустое тело функции.
```

<a id="sym-70945"></a>

## FIKRetargetOverrideSetElement::GetNumOpsLabel

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetOverrideManager.cpp, строка 33 · function

```
FText FIKRetargetOverrideSetElement::GetNumOpsLabel() const
```

AST · строки 33–48

```
35 Объявляет — TSharedPtr<FIKRetargetEditorController> Controller = EditorController.Pin();
36 Если (!Controller)
38   Возвращает FText::AsNumber(0)
41 Объявляет — FRetargetOverrideSet* OverrideSet = Controller->AssetController->FindOverrideSet(Name);
42 Если (!ensure(OverrideSet))
44   Возвращает FText::AsNumber(0)
47 Возвращает FText::AsNumber(OverrideSet->OpOverrides.Num())
```

<a id="sym-70946"></a>

## FIKRetargetOverrideSetElement::GetNumOverridesLabel

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetOverrideManager.cpp, строка 50 · function

```
FText FIKRetargetOverrideSetElement::GetNumOverridesLabel() const
```

AST · строки 50–71

```
52 Объявляет — TSharedPtr<FIKRetargetEditorController> Controller = EditorController.Pin();
53 Если (!Controller)
55   Возвращает FText::AsNumber(0)
58 Объявляет — FRetargetOverrideSet* OverrideSet = Controller->AssetController->FindOverrideSet(Name);
59 Если (!ensure(OverrideSet))
61   Возвращает FText::AsNumber(0)
64 Объявляет — int32 NumOverrides = 0;
65 Перебор — for (const FRetargetOpOverrides& OpOverrides : OverrideSet->OpOverrides)
67   Обновляет NumOverrides операцией += с OpOverrides.GetNumPropertyOverrides()
70 Возвращает FText::AsNumber(NumOverrides)
```

<a id="sym-70947"></a>

## SIKRetargetOverrideSetRow::Construct

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetOverrideManager.cpp, строка 73 · function

```
void SIKRetargetOverrideSetRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTable)
```

AST · строки 73–87

```
77 Записывает в OwnerTable значение InOwnerTable
78 Записывает в WeakTreeElement значение InArgs._TreeElement
79 Записывает в EditorController значение InArgs._EditorController
80 Записывает в OverrideManager значение InArgs._OverrideManager
82 Вызывает SMultiColumnTableRow<TSharedPtr<FIKRetargetOverrideSetElement>>::Construct( FSuperRowType::FArguments() .OnDragDetected(OverrideManager.Pin().Get(), &SIKRetargetOverrideManager::OnDragDetected) .OnCanAcceptDrop(OverrideManager.Pin().Get(), &SIKRetargetOverrideManager::OnCanAcceptDrop) .OnAcceptDrop(OverrideManager.Pin().Get(), &SIKRetargetOverrideManager::OnAcceptDrop), InOwnerTable)
```

<a id="sym-70948"></a>

## SIKRetargetOverrideSetRow::GenerateWidgetForColumn

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetOverrideManager.cpp, строка 89 · function

```
TSharedRef<SWidget> SIKRetargetOverrideSetRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 89–195

```
91 Объявляет — const FSlateBrush* Brush = FIKRetargetEditorStyle::Get().GetBrush("IKRetarget.PostSettingsSmall");
93 Объявляет — FTextBlockStyle NormalText = FIKRigEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("IKRig.Tree.NormalText");
94 Объявляет — FSlateFontInfo TextFont = NormalText.Font;
95 Объявляет — FSlateColor TextColor = NormalText.ColorAndOpacity;
97 Если (ColumnName == OverrideSetActiveColumn)
99   Возвращает SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SCheckBox) .IsChecked(this, &SIKRetargetOverrideSetRow::IsOverrideSetActive) .OnCheckStateChanged(this, &SIKRetargetOverrideSetRow::OnOverrideSetActiveChanged) .ToolTipText(LOCTEXT("OverrideSetActiveTooltip", "Toggle if this override set is active in the current stack.")) ]
110 Если (ColumnName == OverrideSetNameColumn)
112   Объявляет — TSharedPtr< SHorizontalBox > RowBox;
113   Операция — SAssignNew(RowBox, SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew( SExpanderArrow, SharedThis(this) ) .ShouldDrawWires(true) ]
121   Операция — RowBox->AddSlot() .MaxWidth(18) .FillWidth(1.0) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SImage) .Image(Brush) ]
131   Операция — RowBox->AddSlot() .AutoWidth() .VAlign(VAlign_Center) [ SAssignNew(InlineTextBlock, SInlineEditableTextBlock) .Text(this, &SIKRetargetOverrideSetRow::GetItemText) .OnVerifyTextChanged(this, &SIKRetargetOverrideSetRow::OnVerifyTextChanged) .OnTextCommitted(this, &SIKRetargetOverrideSetRow::OnTextCommitted) ]
141   Возвращает RowBox.ToSharedRef()
144 Если (ColumnName == OverrideSetOpsColumn)
146   Объявляет — TWeakPtr<FIKRetargetOverrideSetElement> TreeElementPtr = WeakTreeElement;
148   Объявляет — TSharedPtr< SHorizontalBox > RowBox;
149   Операция — SAssignNew(RowBox, SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text_Lambda([TreeElementPtr]() { if (TreeElementPtr.IsValid()) { return TreeElementPtr.Pin()->GetNumOpsLabel(); } return FText::GetEmpty(); }) .Font(TextFont) .ColorAndOpacity(TextColor) ]
166   Возвращает RowBox.ToSharedRef()
169 Если (ColumnName == OverrideSetOverridesColumn)
171   Объявляет — TWeakPtr<FIKRetargetOverrideSetElement> TreeElementPtr = WeakTreeElement;
173   Объявляет — TSharedPtr< SHorizontalBox > RowBox;
174   Операция — SAssignNew(RowBox, SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text_Lambda([TreeElementPtr]() { if (TreeElementPtr.IsValid()) { return TreeElementPtr.Pin()->GetNumOverridesLabel(); } return FText::GetEmpty(); }) .Font(TextFont) .ColorAndOpacity(TextColor) ]
191   Возвращает RowBox.ToSharedRef()
194 Возвращает SNullWidget::NullWidget
```

<a id="sym-70949"></a>

## SIKRetargetOverrideSetRow::GenerateWidgetForColumn::__anonda2e7dc50102

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetOverrideManager.cpp, строка 155 · function

```
SIKRetargetOverrideSetRow::GenerateWidgetForColumn::__anonda2e7dc50102()
```

Лямбда AST · строки 155–161

```
154 Захват лямбды — [TreeElementPtr]
156 Если (TreeElementPtr.IsValid())
158   Возвращает TreeElementPtr.Pin()->GetNumOpsLabel()
160 Возвращает FText::GetEmpty()
```

<a id="sym-70950"></a>

## SIKRetargetOverrideSetRow::GenerateWidgetForColumn::__anonda2e7dc50202

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetOverrideManager.cpp, строка 180 · function

```
SIKRetargetOverrideSetRow::GenerateWidgetForColumn::__anonda2e7dc50202()
```

Лямбда AST · строки 180–186

```
179 Захват лямбды — [TreeElementPtr]
181 Если (TreeElementPtr.IsValid())
183   Возвращает TreeElementPtr.Pin()->GetNumOverridesLabel()
185 Возвращает FText::GetEmpty()
```

<a id="sym-70951"></a>

## SIKRetargetOverrideSetRow::OnRequestRename

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetOverrideManager.cpp, строка 197 · function

```
void SIKRetargetOverrideSetRow::OnRequestRename()
```

AST · строки 197–203

```
199 Если (InlineTextBlock.IsValid())
201   Вызывает InlineTextBlock.Get()->EnterEditingMode()
```

<a id="sym-70952"></a>

## SIKRetargetOverrideSetRow::GetItemText

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetOverrideManager.cpp, строка 205 · function

```
FText SIKRetargetOverrideSetRow::GetItemText() const
```

AST · строки 205–213

```
207 Если (WeakTreeElement.IsValid())
209   Возвращает FText::FromName(WeakTreeElement.Pin()->Name)
212 Возвращает FText::GetEmpty()
```

<a id="sym-70953"></a>

## SIKRetargetOverrideSetRow::OnVerifyTextChanged

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetOverrideManager.cpp, строка 215 · function

```
bool SIKRetargetOverrideSetRow::OnVerifyTextChanged(const FText & InNewText,FText & OutErrorMessage)
```

AST · строки 215–232

```
217 Если (InNewText.IsEmpty())
219   Записывает в OutErrorMessage значение LOCTEXT("OverrideSetNameEmpty", "New override set name cannot be empty.")
220   Возвращает false
223 Объявляет — FName NewName = FName(*InNewText.ToString());
224 Объявляет — FRetargetOverrideSet* ExistingSet = EditorController.Pin()->AssetController->FindOverrideSet(NewName);
225 Если (ExistingSet)
227   Записывает в OutErrorMessage значение LOCTEXT("OverrideSetNameNotUnique", "New override set name already in use.")
228   Возвращает false
231 Возвращает true
```

<a id="sym-70954"></a>

## SIKRetargetOverrideSetRow::OnTextCommitted

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetOverrideManager.cpp, строка 234 · function

```
void SIKRetargetOverrideSetRow::OnTextCommitted(const FText & InText,ETextCommit::Type CommitInfo)
```

AST · строки 234–242

```
236 Если (WeakTreeElement.IsValid())
238   Объявляет — const FName OldName = WeakTreeElement.Pin()->Name;
239   Объявляет — const FName NewName = FName(*InText.ToString());
240   Вызывает EditorController.Pin()->AssetController->RenameRetargetOverrideSet(OldName, NewName)
```

<a id="sym-70955"></a>

## SIKRetargetOverrideSetRow::IsOverrideSetActive

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetOverrideManager.cpp, строка 244 · function

```
ECheckBoxState SIKRetargetOverrideSetRow::IsOverrideSetActive() const
```

AST · строки 244–253

```
246 Если (TSharedPtr<FIKRetargetOverrideSetElement> Item = WeakTreeElement.Pin())
248   Объявляет — TObjectPtr<UIKRetargeterController> Controller = EditorController.Pin()->AssetController;
249   Объявляет — const bool bIsActiveByDefault = Controller->GetOverrideSetActiveByDefault(Item->Name);
250   Возвращает bIsActiveByDefault ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
252 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-70956"></a>

## SIKRetargetOverrideSetRow::OnOverrideSetActiveChanged

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetOverrideManager.cpp, строка 255 · function

```
void SIKRetargetOverrideSetRow::OnOverrideSetActiveChanged(ECheckBoxState NewState) const
```

AST · строки 255–263

```
257 Если (TSharedPtr<FIKRetargetOverrideSetElement> Item = WeakTreeElement.Pin())
259   Объявляет — TObjectPtr<UIKRetargeterController> Controller = EditorController.Pin()->AssetController;
260   Объявляет — const bool bNewState = NewState == ECheckBoxState::Checked;
261   Вызывает Controller->SetOverrideSetActiveByDefault(Item->Name, bNewState)
```

<a id="sym-70957"></a>

## FRetargetOverrideSetDragDropOp::New

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetOverrideManager.cpp, строка 265 · function

```
TSharedRef<FRetargetOverrideSetDragDropOp> FRetargetOverrideSetDragDropOp::New(TWeakPtr<FIKRetargetOverrideSetElement> InElement)
```

AST · строки 265–271

```
267 Объявляет — TSharedRef<FRetargetOverrideSetDragDropOp> Operation = MakeShared<FRetargetOverrideSetDragDropOp>();
268 Записывает в Operation->Element значение InElement
269 Вызывает Operation->Construct()
270 Возвращает Operation
```

<a id="sym-70958"></a>

## FRetargetOverrideSetDragDropOp::GetDefaultDecorator

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetOverrideManager.cpp, строка 273 · function

```
TSharedPtr<SWidget> FRetargetOverrideSetDragDropOp::GetDefaultDecorator() const
```

Возвращает результат FDecoratedDragDropOp::GetDefaultDecorator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 273–276

```
275 Возвращает FDecoratedDragDropOp::GetDefaultDecorator()
```

<a id="sym-70959"></a>

## SIKRetargetOverrideManager::Construct

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetOverrideManager.cpp, строка 278 · function

```
void SIKRetargetOverrideManager::Construct(const FArguments & InArgs,TSharedRef<FIKRetargetEditorController> InEditorController)
```

AST · строки 278–402

```
282 Записывает в EditorController значение InEditorController
283 Вызывает EditorController.Pin()->SetOverrideSetsView(SharedThis(this))
285 Записывает в TextFilter значение MakeShareable(new FTextFilterExpressionEvaluator(ETextFilterExpressionEvaluatorMode::BasicString))
287 Вызывает BindCommands()
289 Объявляет — FDetailsViewArgs DetailsViewArgs;
290 Записывает в DetailsViewArgs.bAllowSearch значение true
291 Записывает в DetailsViewArgs.bLockable значение false
292 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
293 Записывает в DetailsViewArgs.bAllowMultipleTopLevelObjects значение false
294 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::ENameAreaSettings::HideNameArea
295 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
296 Записывает в DetailsView значение PropertyModule.CreateDetailView(DetailsViewArgs)
298 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Top) .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SNew(SPositiveActionButton) .Icon(FAppStyle::Get().GetBrush("Icons.Plus")) .Text(LOCTEXT("AddRetargetOverrideSetLabel", "Add Override Set")) .ToolTipText(LOCTEXT("AddOverrideSetToolTip", "Create a new retarget override set.")) .OnClicked_Lambda([this]() { const FName NewOverrideSet = FName("NewRetargetOverrideSet"); EditorController.Pin()->AssetController->AddNewRetargetOverrideSet(NewOverrideSet); return FReply::Handled(); }) ] +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SSearchBox) .SelectAllTextWhenFocused(true) .OnTextChanged( this, &SIKRetargetOverrideManager::OnFilterTextChanged ) .HintText( LOCTEXT( "SearchBoxHint", "Filter Hierarchy Tree...") ) ] ] +SVerticalBox::Slot() .Padding(2.0f) [ SNew(SSplitter) .Orientation(Orient_Vertical) + SSplitter::Slot() .Value(0.3) [ SNew(SBorder) .Padding(2.0f) .BorderImage(FAppStyle::GetBrush("SCSEditor.TreePanel")) [ SAssignNew(TreeView, SIKRetargetOverrideSetTreeView) .TreeItemsSource(&RootElements) .SelectionMode(ESelectionMode::Multi) .OnGenerateRow_Lambda( [this]( TSharedPtr<FIKRetargetOverrideSetElement> InItem, const TSharedRef<STableViewBase>& OwnerTable) -> TSharedRef<ITableRow> { return SNew(SIKRetargetOverrideSetRow, OwnerTable) .EditorController(EditorController.Pin()) .TreeElement(InItem) .OverrideManager(SharedThis(this)); }) .OnGetChildren(this, &SIKRetargetOverrideManager::HandleGetChildrenForTree) .OnSelectionChanged(this, &SIKRetargetOverrideManager::OnSelectionChanged) .OnMouseButtonDoubleClick(this, &SIKRetargetOverrideManager::OnItemDoubleClicked) .OnSetExpansionRecursive(this, &SIKRetargetOverrideManager::OnSetExpansionRecursive) .OnContextMenuOpening(this, &SIKRetargetOverrideManager::OnGenerateContextMenu) .HighlightParentNodesForSelection(false) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column(OverrideSetActiveColumn) .DefaultLabel(LOCTEXT("OverrideSetActiveLabel", "Active")) .FillWidth(0.1f) + SHeaderRow::Column(OverrideSetNameColumn) .DefaultLabel(LOCTEXT("OverrideSetNameLabel", "Override Set Name")) .FillWidth(0.7f) + SHeaderRow::Column(OverrideSetOpsColumn) .DefaultLabel(LOCTEXT("NumOpsLabel", "Ops")) .FillWidth(0.1f) + SHeaderRow::Column(OverrideSetOverridesColumn) .DefaultLabel(LOCTEXT("NumOverridesLabel", "Properties")) .FillWidth(0.1f) ) ] ] + SSplitter::Slot() .Value(0.7f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0f) [ DetailsView.ToSharedRef() ] ] ] ]
400 Объявляет — constexpr bool IsInitialSetup = true;
401 Вызывает RefreshTreeView(IsInitialSetup)
```

<a id="sym-70960"></a>

## SIKRetargetOverrideManager::Construct::__anonda2e7dc50302

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetOverrideManager.cpp, строка 316 · function

```
SIKRetargetOverrideManager::Construct::__anonda2e7dc50302()
```

Лямбда AST · строки 316–320

```
315 Захват лямбды — [this]
317 Объявляет — const FName NewOverrideSet = FName("NewRetargetOverrideSet");
318 Вызывает EditorController.Pin()->AssetController->AddNewRetargetOverrideSet(NewOverrideSet)
319 Возвращает FReply::Handled()
```

<a id="sym-70961"></a>

## SIKRetargetOverrideManager::Construct::__anonda2e7dc50402

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetOverrideManager.cpp, строка 352 · function

```
TSharedRef<ITableRow> SIKRetargetOverrideManager::Construct::__anonda2e7dc50402( TSharedPtr<FIKRetargetOverrideSetElement> InItem, const TSharedRef<STableViewBase>& OwnerTable)
```

Лямбда AST · строки 352–357

```
349 Захват лямбды — [this]
353 Возвращает SNew(SIKRetargetOverrideSetRow, OwnerTable) .EditorController(EditorController.Pin()) .TreeElement(InItem) .OverrideManager(SharedThis(this))
```

<a id="sym-70962"></a>

## SIKRetargetOverrideManager::GetSelectedOverrideSetName

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetOverrideManager.cpp, строка 404 · function

```
FName SIKRetargetOverrideManager::GetSelectedOverrideSetName() const
```

AST · строки 404–413

```
406 Объявляет — TArray<TSharedPtr<FIKRetargetOverrideSetElement>> SelectedItems = TreeView->GetSelectedItems();
407 Если (SelectedItems.IsEmpty())
409   Возвращает NAME_None
412 Возвращает SelectedItems[0]->Name
```

<a id="sym-70963"></a>

## SIKRetargetOverrideManager::OnFilterTextChanged

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetOverrideManager.cpp, строка 415 · function

```
void SIKRetargetOverrideManager::OnFilterTextChanged(const FText & SearchText)
```

AST · строки 415–419

```
417 Вызывает TextFilter->SetFilterText(SearchText)
418 Вызывает RefreshTreeView(false)
```

<a id="sym-70964"></a>

## SIKRetargetOverrideManager::RefreshTreeView

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetOverrideManager.cpp, строка 421 · function

```
void SIKRetargetOverrideManager::RefreshTreeView(bool IsInitialSetup)
```

AST · строки 421–551

```
423 Объявляет — const TSharedPtr<FIKRetargetEditorController> Controller = EditorController.Pin();
424 Если (!Controller.IsValid())
426   Завершает вызов без значения
429 Вызывает TreeView->SaveAndClearState()
431 Вызывает RootElements.Reset()
432 Вызывает AllElements.Reset()
434 Объявляет — const TMap<FName, FRetargetOverrideSet>& AllOverrideSets = Controller->AssetController->GetAllOverrideSets();
436 Объявляет — TMap<FName, TSharedPtr<FIKRetargetOverrideSetElement>> SetToElementMap;
438 Объявляет — const bool bHasTextFilter = !TextFilter->GetFilterText().IsEmpty();
439 Объявляет — auto PassesTextFilter = [&](const FName& NameToCheck) -> bool { return TextFilter->TestTextFilter(FBasicStringFilterExpressionContext(NameToCheck.ToString())); };
444 Перебор — for (const TTuple<FName, FRetargetOverrideSet>& Pair : AllOverrideSets)
446   Объявляет — const FName& SetName = Pair.Key;
447   Объявляет — const FRetargetOverrideSet& SetData = Pair.Value;
449   Объявляет — TSharedPtr<FIKRetargetOverrideSetElement> NewElement = MakeShared<FIKRetargetOverrideSetElement>(SetName, Controller.ToSharedRef());
451   Вызывает AllElements.Add(NewElement)
452   Вызывает SetToElementMap.Add(SetName, NewElement)
454   Записывает в NewElement->bIsHidden значение false
455   Если (FilterOptions.bHideEmptySets && SetData.OpOverrides.IsEmpty())
457     Записывает в NewElement->bIsHidden значение true
459   Иначе
459     Если (bHasTextFilter && !PassesTextFilter(SetName))
461       Записывает в NewElement->bIsHidden значение true
465 Перебор — for (TSharedPtr<FIKRetargetOverrideSetElement>& CurrentElement : AllElements)
467   Если (CurrentElement->bIsHidden)
469     Переходит к следующей итерации — continue;
472   Объявляет — const FRetargetOverrideSet* SetData = AllOverrideSets.Find(CurrentElement->Name);
473   Если (!ensure(SetData))
475     Переходит к следующей итерации — continue;
478   Объявляет — TSharedPtr<FIKRetargetOverrideSetElement> ValidParent = nullptr;
479   Объявляет — FName NextParentName = SetData->ParentName;
481   Цикл с условием — while (NextParentName != NAME_None)
483     Объявляет — TSharedPtr<FIKRetargetOverrideSetElement>* ParentPtr = SetToElementMap.Find(NextParentName);
484     Если (!ParentPtr)
486       Выходит из ближайшего цикла или switch — break;
488     Объявляет — TSharedPtr<FIKRetargetOverrideSetElement> Parent = *ParentPtr;
490     Если (!Parent->bIsHidden)
492       Записывает в ValidParent значение Parent
493       Выходит из ближайшего цикла или switch — break;
496     Объявляет — const FRetargetOverrideSet* ParentSet = AllOverrideSets.Find(NextParentName);
497     Записывает в NextParentName значение ParentSet ? ParentSet->ParentName : NAME_None
500   Если (ValidParent.IsValid())
502     Вызывает ValidParent->Children.Add(CurrentElement)
503     Записывает в CurrentElement->Parent значение ValidParent
505   Иначе
507     Вызывает RootElements.Add(CurrentElement)
512 Объявляет — auto SortByDisplayOrder = [&AllOverrideSets](const TSharedPtr<FIKRetargetOverrideSetElement>& A, const TSharedPtr<FIKRetargetOverrideSetElement>& B) { if (!A || !B) { return false; } const FRetargetOverrideSet* SetA = AllOverrideSets.Find(A->Name); const FRetargetOverrideSet* SetB = AllOverrideSets.Find(B->Name); if (SetA && SetB) { return SetA->DisplayOrder < SetB->DisplayOrder; } return false; };
526 Вызывает RootElements.Sort(SortByDisplayOrder)
527 Перебор — for (const TSharedPtr<FIKRetargetOverrideSetElement>& Element : AllElements)
529   Вызывает Element->Children.Sort([&SortByDisplayOrder](const TWeakPtr<FIKRetargetOverrideSetElement>& A, const TWeakPtr<FIKRetargetOverrideSetElement>& B) { return SortByDisplayOrder(A.Pin(), B.Pin()); })
535 Если (IsInitialSetup)
537   Перебор — for (const TSharedPtr<FIKRetargetOverrideSetElement>& Root : RootElements)
539     Вызывает SetExpansionRecursive(Root, false, true)
542 Иначе
544   Перебор — for (const TSharedPtr<FIKRetargetOverrideSetElement>& Element : AllElements)
546     Вызывает TreeView->RestoreState(Element)
550 Вызывает TreeView->RequestTreeRefresh()
```

<a id="sym-70965"></a>

## SIKRetargetOverrideManager::RefreshTreeView::__anonda2e7dc50502

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetOverrideManager.cpp, строка 440 · function

```
bool SIKRetargetOverrideManager::RefreshTreeView::__anonda2e7dc50502(const FName& NameToCheck)
```

Лямбда AST · строки 440–442

```
439 Захват лямбды — [&]
441 Возвращает TextFilter->TestTextFilter(FBasicStringFilterExpressionContext(NameToCheck.ToString()))
```

<a id="sym-70966"></a>

## SIKRetargetOverrideManager::RefreshTreeView::__anonda2e7dc50602

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetOverrideManager.cpp, строка 513 · function

```
SIKRetargetOverrideManager::RefreshTreeView::__anonda2e7dc50602(const TSharedPtr<FIKRetargetOverrideSetElement>& A, const TSharedPtr<FIKRetargetOverrideSetElement>& B)
```

Лямбда AST · строки 513–525

```
512 Захват лямбды — [&AllOverrideSets]
514 Если (!A || !B)
516   Возвращает false
518 Объявляет — const FRetargetOverrideSet* SetA = AllOverrideSets.Find(A->Name);
519 Объявляет — const FRetargetOverrideSet* SetB = AllOverrideSets.Find(B->Name);
520 Если (SetA && SetB)
522   Возвращает SetA->DisplayOrder < SetB->DisplayOrder
524 Возвращает false
```

<a id="sym-70967"></a>

## SIKRetargetOverrideManager::RefreshTreeView::__anonda2e7dc50702

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetOverrideManager.cpp, строка 530 · function

```
SIKRetargetOverrideManager::RefreshTreeView::__anonda2e7dc50702(const TWeakPtr<FIKRetargetOverrideSetElement>& A, const TWeakPtr<FIKRetargetOverrideSetElement>& B)
```

Лямбда AST · строки 530–532

```
529 Захват лямбды — [&SortByDisplayOrder]
531 Возвращает SortByDisplayOrder(A.Pin(), B.Pin())
```

<a id="sym-70968"></a>

## SIKRetargetOverrideManager::HandleGetChildrenForTree

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetOverrideManager.cpp, строка 553 · function

```
void SIKRetargetOverrideManager::HandleGetChildrenForTree(TSharedPtr<FIKRetargetOverrideSetElement> InItem,TArray<TSharedPtr<FIKRetargetOverrideSetElement>> & OutChildren)
```

AST · строки 553–567

```
557 Если (InItem.IsValid())
559   Перебор — for (TWeakPtr<FIKRetargetOverrideSetElement>& Child : InItem->Children)
561     Если (Child.IsValid())
563       Вызывает OutChildren.Add(Child.Pin())
```

<a id="sym-70969"></a>

## SIKRetargetOverrideManager::OnSelectionChanged

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetOverrideManager.cpp, строка 569 · function

```
void SIKRetargetOverrideManager::OnSelectionChanged(TSharedPtr<FIKRetargetOverrideSetElement> Selection,ESelectInfo::Type SelectInfo)
```

AST · строки 569–613

```
573 Объявляет — TArray<TSharedPtr<FIKRetargetOverrideSetElement>> SelectedItems = TreeView->GetSelectedItems();
574 Если (SelectedItems.IsEmpty())
576   Вызывает DetailsView->SetObject(nullptr, true /*bForceRefresh*/)
577   Завершает вызов без значения
580 Объявляет — const TObjectPtr<UIKRetargeterController> AssetController = EditorController.Pin()->AssetController;
582 Объявляет — const FName SetToViewName = SelectedItems[0].Get()->Name;
583 Объявляет — FRetargetOverrideSet* SetToView = AssetController->FindOverrideSet(SetToViewName);
584 Если (!SetToView)
586   Вызывает DetailsView->SetObject(nullptr, true /*bForceRefresh*/)
587   Завершает вызов без значения
590 Объявляет — UIKRetargeter* Asset = AssetController->GetAsset();
591 Объявляет — auto MemoryProvider = [Asset, SetToViewName]() -> uint8* { UIKRetargeterController* Controller = UIKRetargeterController::GetController(Asset); if (FRetargetOverrideSet* SetToEdit = Controller->FindOverrideSet(SetToViewName)) { return reinterpret_cast<uint8*>(SetToEdit); } return nullptr; };
602 Объявляет — FIKRigStructToView StructToView;
603 Записывает в StructToView.Type значение FRetargetOverrideSet::StaticStruct()
604 Записывает в StructToView.MemoryProvider значение MemoryProvider
605 Записывает в StructToView.Owner значение AssetController->GetAsset()
606 Записывает в StructToView.UniqueName значение SetToViewName
608 Объявляет — UIKRigStructViewer* StructViewer = AssetController->GetStructViewer(ERetargetStructViewerMode::OverrideSets);
609 Вызывает StructViewer->SetStructToView(StructToView)
611 Объявляет — constexpr bool bForceRefresh = true;
612 Вызывает DetailsView->SetObject(StructViewer, bForceRefresh)
```

<a id="sym-70970"></a>

## SIKRetargetOverrideManager::OnSelectionChanged::__anonda2e7dc50802

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetOverrideManager.cpp, строка 592 · function

```
uint8 * SIKRetargetOverrideManager::OnSelectionChanged::__anonda2e7dc50802()
```

Лямбда AST · строки 592–600

```
591 Захват лямбды — [Asset, SetToViewName]
593 Объявляет — UIKRetargeterController* Controller = UIKRetargeterController::GetController(Asset);
594 Если (FRetargetOverrideSet* SetToEdit = Controller->FindOverrideSet(SetToViewName))
596   Возвращает reinterpret_cast<uint8*>(SetToEdit)
599 Возвращает nullptr
```

<a id="sym-70971"></a>

## SIKRetargetOverrideManager::OnItemDoubleClicked

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetOverrideManager.cpp, строка 615 · function

```
void SIKRetargetOverrideManager::OnItemDoubleClicked(TSharedPtr<FIKRetargetOverrideSetElement> InItem)
```

AST · строки 615–625

```
617 Если (TreeView->IsItemExpanded(InItem))
619   Вызывает SetExpansionRecursive(InItem, false, false)
621 Иначе
623   Вызывает SetExpansionRecursive(InItem, false, true)
```

<a id="sym-70972"></a>

## SIKRetargetOverrideManager::OnSetExpansionRecursive

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetOverrideManager.cpp, строка 627 · function

```
void SIKRetargetOverrideManager::OnSetExpansionRecursive(TSharedPtr<FIKRetargetOverrideSetElement> InItem,bool bShouldBeExpanded)
```

Передаёт управление SetExpansionRecursive с аргументами InItem, false, bShouldBeExpanded. Сам вызов записан как отдельная инструкция.

AST · строки 627–630

```
629 Вызывает SetExpansionRecursive(InItem, false, bShouldBeExpanded)
```

<a id="sym-70973"></a>

## SIKRetargetOverrideManager::SetExpansionRecursive

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetOverrideManager.cpp, строка 632 · function

```
void SIKRetargetOverrideManager::SetExpansionRecursive(TSharedPtr<FIKRetargetOverrideSetElement> InElement,bool bTowardsParent,bool bShouldBeExpanded)
```

AST · строки 632–653

```
637 Вызывает TreeView->SetItemExpansion(InElement, bShouldBeExpanded)
639 Если (bTowardsParent)
641   Если (InElement->Parent.IsValid())
643     Вызывает SetExpansionRecursive(InElement->Parent.Pin(), bTowardsParent, bShouldBeExpanded)
646 Иначе
648   Цикл — for (int32 ChildIndex = 0; ChildIndex < InElement->Children.Num(); ++ChildIndex)
650     Вызывает SetExpansionRecursive(InElement->Children[ChildIndex].Pin(), bTowardsParent, bShouldBeExpanded)
```

<a id="sym-70974"></a>

## SIKRetargetOverrideManager::OnGenerateContextMenu

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetOverrideManager.cpp, строка 655 · function

```
TSharedPtr<SWidget> SIKRetargetOverrideManager::OnGenerateContextMenu()
```

AST · строки 655–809

```
657 Объявляет — constexpr bool bShouldCloseWindowAfterMenuSelection = true;
658 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, nullptr);
660 Вызывает MenuBuilder.BeginSection("ItemActions", INVTEXT("Override Set Actions"))
662 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("RenameItem", "Rename"), LOCTEXT("RenameLabel", "Rename the selected override set."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Rename"), FUIAction( FExecuteAction::CreateLambda([this]() { TArray<TSharedPtr<FIKRetargetOverrideSetElement>> Selection = TreeView->GetSelectedItems(); if (Selection.IsEmpty()) { return; } TSharedPtr<ITableRow> RowWidget = TreeView->WidgetFromItem(Selection[0]); if (RowWidget.IsValid()) { TSharedRef<SWidget> Widget = RowWidget->AsWidget(); SIKRetargetOverrideSetRow* SetRow = static_cast<SIKRetargetOverrideSetRow*>(&Widget.Get()); if (SetRow) { SetRow->OnRequestRename(); } } }), FCanExecuteAction::CreateLambda([this]() { return TreeView.IsValid() && TreeView->GetNumItemsSelected() == 1; })))
691 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DuplicateItem", "Duplicate"), LOCTEXT("DuplicateLabel", "Duplicate the selected override set."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Duplicate"), FUIAction(FExecuteAction::CreateLambda([this]() { TArray<TSharedPtr<FIKRetargetOverrideSetElement>> Selection = TreeView->GetSelectedItems(); if (Selection.IsEmpty()) { return; } EditorController.Pin()->AssetController->DuplicateRetargetOverrideSet(Selection[0]->Name); }), FCanExecuteAction::CreateLambda([this]() { return TreeView.IsValid() && TreeView->GetNumItemsSelected() == 1; })))
710 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AddChildItem", "Add Child"), LOCTEXT("AddChildLabel", "Create a new override set parented under the selected set."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Plus"), FUIAction(FExecuteAction::CreateLambda([this]() { TArray<TSharedPtr<FIKRetargetOverrideSetElement>> Selection = TreeView->GetSelectedItems(); if (Selection.IsEmpty()) { return; } const FName ParentName = Selection[0]->Name; const FName ChildName = EditorController.Pin()->AssetController->AddNewRetargetOverrideSet(FName("NewChildOverrideSet")); if (ChildName != NAME_None) { EditorController.Pin()->AssetController->SetParentOverrideSet(ChildName, ParentName); } }), FCanExecuteAction::CreateLambda([this]() { return TreeView.IsValid() && TreeView->GetNumItemsSelected() == 1; })))
734 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("UnparentItem", "Unparent"), LOCTEXT("UnparentLabel", "Unparent the selected override set."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Rename"), FUIAction(FExecuteAction::CreateLambda([this]() { TArray<TSharedPtr<FIKRetargetOverrideSetElement>> Selection = TreeView->GetSelectedItems(); if (Selection.IsEmpty()) { return; } TSharedPtr<FIKRetargetOverrideSetElement>& SetElement = Selection[0]; EditorController.Pin()->AssetController->SetParentOverrideSet(SetElement->Name, NAME_None); }), FCanExecuteAction::CreateLambda([this]() { return TreeView.IsValid() && TreeView->GetNumItemsSelected() == 1; })))
754 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("RemoveAllLabel", "Remove All Overrides"), LOCTEXT("RemoveAllTip", "Remove all overrides from the selected override set."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.SelectAll"), FUIAction(FExecuteAction::CreateLambda([this]() { TArray<TSharedPtr<FIKRetargetOverrideSetElement>> Selection = TreeView->GetSelectedItems(); if (Selection.IsEmpty()) { return; } TSharedPtr<FIKRetargetOverrideSetElement> SelectedSetElement = Selection[0]; if (!SelectedSetElement.IsValid()) { return; } const FName SetToClear = SelectedSetElement.Get()->Name; EditorController.Pin()->AssetController->RemoveAllPropertyOverridesFromSet(SetToClear); }), FCanExecuteAction::CreateLambda([this]() { return TreeView.IsValid() && TreeView->GetNumItemsSelected() > 0; })))
780 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DeleteItem", "Delete"), LOCTEXT("DeleteLabel", "Delete the selected override set."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Delete"), FUIAction(FExecuteAction::CreateLambda([this]() { TArray<TSharedPtr<FIKRetargetOverrideSetElement>> Selection = TreeView->GetSelectedItems(); if (Selection.IsEmpty()) { return; } TSharedPtr<FIKRetargetOverrideSetElement> SelectedSetElement = Selection[0]; if (!SelectedSetElement.IsValid()) { return; } const FName SetToDelete = SelectedSetElement.Get()->Name; EditorController.Pin()->AssetController->RemoveRetargetOverrideSet(SetToDelete); }), FCanExecuteAction::CreateLambda([this]() { return TreeView.IsValid() && TreeView->GetNumItemsSelected() > 0; })))
806 Вызывает MenuBuilder.EndSection()
808 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-70975"></a>

## SIKRetargetOverrideManager::OnGenerateContextMenu::__anonda2e7dc50902

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetOverrideManager.cpp, строка 668 · function

```
SIKRetargetOverrideManager::OnGenerateContextMenu::__anonda2e7dc50902()
```

Лямбда AST · строки 668–685

```
667 Захват лямбды — [this]
669 Объявляет — TArray<TSharedPtr<FIKRetargetOverrideSetElement>> Selection = TreeView->GetSelectedItems();
670 Если (Selection.IsEmpty())
672   Завершает вызов без значения
675 Объявляет — TSharedPtr<ITableRow> RowWidget = TreeView->WidgetFromItem(Selection[0]);
676 Если (RowWidget.IsValid())
678   Объявляет — TSharedRef<SWidget> Widget = RowWidget->AsWidget();
679   Объявляет — SIKRetargetOverrideSetRow* SetRow = static_cast<SIKRetargetOverrideSetRow*>(&Widget.Get());
680   Если (SetRow)
682     Вызывает SetRow->OnRequestRename()
```

<a id="sym-70976"></a>

## SIKRetargetOverrideManager::OnGenerateContextMenu::__anonda2e7dc50a02

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetOverrideManager.cpp, строка 687 · function

```
SIKRetargetOverrideManager::OnGenerateContextMenu::__anonda2e7dc50a02()
```

Лямбда AST · строки 687–689

```
686 Захват лямбды — [this]
688 Возвращает TreeView.IsValid() && TreeView->GetNumItemsSelected() == 1
```

<a id="sym-70977"></a>

## SIKRetargetOverrideManager::OnGenerateContextMenu::__anonda2e7dc50b02

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetOverrideManager.cpp, строка 696 · function

```
SIKRetargetOverrideManager::OnGenerateContextMenu::__anonda2e7dc50b02()
```

Лямбда AST · строки 696–704

```
695 Захват лямбды — [this]
697 Объявляет — TArray<TSharedPtr<FIKRetargetOverrideSetElement>> Selection = TreeView->GetSelectedItems();
698 Если (Selection.IsEmpty())
700   Завершает вызов без значения
703 Вызывает EditorController.Pin()->AssetController->DuplicateRetargetOverrideSet(Selection[0]->Name)
```

<a id="sym-70978"></a>

## SIKRetargetOverrideManager::OnGenerateContextMenu::__anonda2e7dc50c02

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetOverrideManager.cpp, строка 706 · function

```
SIKRetargetOverrideManager::OnGenerateContextMenu::__anonda2e7dc50c02()
```

Лямбда AST · строки 706–708

```
705 Захват лямбды — [this]
707 Возвращает TreeView.IsValid() && TreeView->GetNumItemsSelected() == 1
```

<a id="sym-70979"></a>

## SIKRetargetOverrideManager::OnGenerateContextMenu::__anonda2e7dc50d02

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetOverrideManager.cpp, строка 715 · function

```
SIKRetargetOverrideManager::OnGenerateContextMenu::__anonda2e7dc50d02()
```

Лямбда AST · строки 715–728

```
714 Захват лямбды — [this]
716 Объявляет — TArray<TSharedPtr<FIKRetargetOverrideSetElement>> Selection = TreeView->GetSelectedItems();
717 Если (Selection.IsEmpty())
719   Завершает вызов без значения
722 Объявляет — const FName ParentName = Selection[0]->Name;
723 Объявляет — const FName ChildName = EditorController.Pin()->AssetController->AddNewRetargetOverrideSet(FName("NewChildOverrideSet"));
724 Если (ChildName != NAME_None)
726   Вызывает EditorController.Pin()->AssetController->SetParentOverrideSet(ChildName, ParentName)
```

<a id="sym-70980"></a>

## SIKRetargetOverrideManager::OnGenerateContextMenu::__anonda2e7dc50e02

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetOverrideManager.cpp, строка 730 · function

```
SIKRetargetOverrideManager::OnGenerateContextMenu::__anonda2e7dc50e02()
```

Лямбда AST · строки 730–732

```
729 Захват лямбды — [this]
731 Возвращает TreeView.IsValid() && TreeView->GetNumItemsSelected() == 1
```

<a id="sym-70981"></a>

## SIKRetargetOverrideManager::OnGenerateContextMenu::__anonda2e7dc50f02

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetOverrideManager.cpp, строка 739 · function

```
SIKRetargetOverrideManager::OnGenerateContextMenu::__anonda2e7dc50f02()
```

Лямбда AST · строки 739–748

```
738 Захват лямбды — [this]
740 Объявляет — TArray<TSharedPtr<FIKRetargetOverrideSetElement>> Selection = TreeView->GetSelectedItems();
741 Если (Selection.IsEmpty())
743   Завершает вызов без значения
746 Объявляет — TSharedPtr<FIKRetargetOverrideSetElement>& SetElement = Selection[0];
747 Вызывает EditorController.Pin()->AssetController->SetParentOverrideSet(SetElement->Name, NAME_None)
```

<a id="sym-70982"></a>

## SIKRetargetOverrideManager::OnGenerateContextMenu::__anonda2e7dc51002

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetOverrideManager.cpp, строка 750 · function

```
SIKRetargetOverrideManager::OnGenerateContextMenu::__anonda2e7dc51002()
```

Лямбда AST · строки 750–752

```
749 Захват лямбды — [this]
751 Возвращает TreeView.IsValid() && TreeView->GetNumItemsSelected() == 1
```

<a id="sym-70983"></a>

## SIKRetargetOverrideManager::OnGenerateContextMenu::__anonda2e7dc51102

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetOverrideManager.cpp, строка 759 · function

```
SIKRetargetOverrideManager::OnGenerateContextMenu::__anonda2e7dc51102()
```

Лямбда AST · строки 759–774

```
758 Захват лямбды — [this]
760 Объявляет — TArray<TSharedPtr<FIKRetargetOverrideSetElement>> Selection = TreeView->GetSelectedItems();
761 Если (Selection.IsEmpty())
763   Завершает вызов без значения
766 Объявляет — TSharedPtr<FIKRetargetOverrideSetElement> SelectedSetElement = Selection[0];
767 Если (!SelectedSetElement.IsValid())
769   Завершает вызов без значения
772 Объявляет — const FName SetToClear = SelectedSetElement.Get()->Name;
773 Вызывает EditorController.Pin()->AssetController->RemoveAllPropertyOverridesFromSet(SetToClear)
```

<a id="sym-70984"></a>

## SIKRetargetOverrideManager::OnGenerateContextMenu::__anonda2e7dc51202

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetOverrideManager.cpp, строка 776 · function

```
SIKRetargetOverrideManager::OnGenerateContextMenu::__anonda2e7dc51202()
```

Лямбда AST · строки 776–778

```
775 Захват лямбды — [this]
777 Возвращает TreeView.IsValid() && TreeView->GetNumItemsSelected() > 0
```

<a id="sym-70985"></a>

## SIKRetargetOverrideManager::OnGenerateContextMenu::__anonda2e7dc51302

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetOverrideManager.cpp, строка 785 · function

```
SIKRetargetOverrideManager::OnGenerateContextMenu::__anonda2e7dc51302()
```

Лямбда AST · строки 785–800

```
784 Захват лямбды — [this]
786 Объявляет — TArray<TSharedPtr<FIKRetargetOverrideSetElement>> Selection = TreeView->GetSelectedItems();
787 Если (Selection.IsEmpty())
789   Завершает вызов без значения
792 Объявляет — TSharedPtr<FIKRetargetOverrideSetElement> SelectedSetElement = Selection[0];
793 Если (!SelectedSetElement.IsValid())
795   Завершает вызов без значения
798 Объявляет — const FName SetToDelete = SelectedSetElement.Get()->Name;
799 Вызывает EditorController.Pin()->AssetController->RemoveRetargetOverrideSet(SetToDelete)
```

<a id="sym-70986"></a>

## SIKRetargetOverrideManager::OnGenerateContextMenu::__anonda2e7dc51402

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetOverrideManager.cpp, строка 802 · function

```
SIKRetargetOverrideManager::OnGenerateContextMenu::__anonda2e7dc51402()
```

Лямбда AST · строки 802–804

```
801 Захват лямбды — [this]
803 Возвращает TreeView.IsValid() && TreeView->GetNumItemsSelected() > 0
```

<a id="sym-70987"></a>

## SIKRetargetOverrideManager::BindCommands

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetOverrideManager.cpp, строка 811 · function

```
void SIKRetargetOverrideManager::BindCommands()
```

AST · строки 811–824

```
813 Записывает в CommandList значение MakeShared<FUICommandList>()
815 Вызывает CommandList->MapAction( FGenericCommands::Get().Delete, FExecuteAction::CreateSP(this, &SIKRetargetOverrideManager::DeleteSelectedOverrideSet), FCanExecuteAction::CreateSP(this, &SIKRetargetOverrideManager::HasSelectedOverrideSet))
820 Вызывает CommandList->MapAction( FGenericCommands::Get().Rename, FExecuteAction::CreateSP(this, &SIKRetargetOverrideManager::RenameSelectedOverrideSet), FCanExecuteAction::CreateSP(this, &SIKRetargetOverrideManager::HasSelectedOverrideSet))
```

<a id="sym-70988"></a>

## SIKRetargetOverrideManager::OnKeyDown

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetOverrideManager.cpp, строка 826 · function

```
FReply SIKRetargetOverrideManager::OnKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 826–833

```
828 Если (CommandList.IsValid() && CommandList->ProcessCommandBindings(InKeyEvent))
830   Возвращает FReply::Handled()
832 Возвращает SCompoundWidget::OnKeyDown(InGeometry, InKeyEvent)
```

<a id="sym-70989"></a>

## SIKRetargetOverrideManager::DeleteSelectedOverrideSet

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetOverrideManager.cpp, строка 835 · function

```
void SIKRetargetOverrideManager::DeleteSelectedOverrideSet()
```

AST · строки 835–845

```
837 Объявляет — TArray<TSharedPtr<FIKRetargetOverrideSetElement>> Selection = TreeView->GetSelectedItems();
838 Если (Selection.IsEmpty())
840   Завершает вызов без значения
843 Объявляет — const FName SetToDelete = Selection[0]->Name;
844 Вызывает EditorController.Pin()->AssetController->RemoveRetargetOverrideSet(SetToDelete)
```

<a id="sym-70990"></a>

## SIKRetargetOverrideManager::RenameSelectedOverrideSet

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetOverrideManager.cpp, строка 847 · function

```
void SIKRetargetOverrideManager::RenameSelectedOverrideSet()
```

AST · строки 847–865

```
849 Объявляет — TArray<TSharedPtr<FIKRetargetOverrideSetElement>> Selection = TreeView->GetSelectedItems();
850 Если (Selection.IsEmpty())
852   Завершает вызов без значения
855 Объявляет — TSharedPtr<ITableRow> RowWidget = TreeView->WidgetFromItem(Selection[0]);
856 Если (RowWidget.IsValid())
858   Объявляет — TSharedRef<SWidget> Widget = RowWidget->AsWidget();
859   Объявляет — SIKRetargetOverrideSetRow* SetRow = static_cast<SIKRetargetOverrideSetRow*>(&Widget.Get());
860   Если (SetRow)
862     Вызывает SetRow->OnRequestRename()
```

<a id="sym-70991"></a>

## SIKRetargetOverrideManager::HasSelectedOverrideSet

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetOverrideManager.cpp, строка 867 · function

```
bool SIKRetargetOverrideManager::HasSelectedOverrideSet() const
```

AST · строки 867–870

```
869 Возвращает TreeView.IsValid() && TreeView->GetNumItemsSelected() > 0
```

<a id="sym-70992"></a>

## SIKRetargetOverrideManager::OnDragDetected

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetOverrideManager.cpp, строка 872 · function

```
FReply SIKRetargetOverrideManager::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 872–890

```
876 Объявляет — const TArray<TSharedPtr<FIKRetargetOverrideSetElement>> CurrentSelectedItems = TreeView->GetSelectedItems();
877 Если (CurrentSelectedItems.Num() != 1)
879   Возвращает FReply::Unhandled()
882 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
884   Объявляет — const TSharedPtr<FIKRetargetOverrideSetElement> DraggedElement = CurrentSelectedItems[0];
885   Объявляет — const TSharedRef<FRetargetOverrideSetDragDropOp> DragDropOp = FRetargetOverrideSetDragDropOp::New(DraggedElement);
886   Возвращает FReply::Handled().BeginDragDrop(DragDropOp)
889 Возвращает FReply::Unhandled()
```

<a id="sym-70993"></a>

## SIKRetargetOverrideManager::OnCanAcceptDrop

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetOverrideManager.cpp, строка 892 · function

```
TOptional<EItemDropZone> SIKRetargetOverrideManager::OnCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<FIKRetargetOverrideSetElement> TargetElement)
```

AST · строки 892–917

```
897 Объявляет — TOptional<EItemDropZone> ReturnedDropZone;
898 Объявляет — const TSharedPtr<FRetargetOverrideSetDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FRetargetOverrideSetDragDropOp>();
899 Если (!DragDropOp.IsValid())
901   Возвращает ReturnedDropZone
904 Объявляет — const TSharedPtr<FIKRetargetOverrideSetElement>& DraggedElement = DragDropOp.Get()->Element.Pin();
905 Если (!ensure(DraggedElement))
907   Возвращает ReturnedDropZone
910 Если (TargetElement == DraggedElement)
912   Возвращает ReturnedDropZone
915 Записывает в ReturnedDropZone значение DropZone
916 Возвращает ReturnedDropZone
```

<a id="sym-70994"></a>

## SIKRetargetOverrideManager::OnAcceptDrop

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetOverrideManager.cpp, строка 919 · function

```
FReply SIKRetargetOverrideManager::OnAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<FIKRetargetOverrideSetElement> TargetElement)
```

AST · строки 919–949

```
924 Объявляет — const TSharedPtr<FRetargetOverrideSetDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FRetargetOverrideSetDragDropOp>();
925 Если (!ensure(DragDropOp.IsValid()))
927   Возвращает FReply::Unhandled()
930 Объявляет — const TSharedPtr<FIKRetargetOverrideSetElement>& DraggedElement = DragDropOp.Get()->Element.Pin();
931 Если (!ensure(DraggedElement))
933   Возвращает FReply::Unhandled()
936 Если (DropZone == EItemDropZone::OntoItem)
939   Вызывает EditorController.Pin()->AssetController->SetParentOverrideSet(DraggedElement.Get()->Name, TargetElement.Get()->Name)
941 Иначе
944   Объявляет — const bool bInsertAfter = (DropZone == EItemDropZone::BelowItem);
945   Вызывает EditorController.Pin()->AssetController->ReorderOverrideSet(DraggedElement.Get()->Name, TargetElement.Get()->Name, bInsertAfter)
948 Возвращает FReply::Handled()
```

<a id="sym-70995"></a>

## SIKRetargetPoseEditor::Construct

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetPoseEditor.cpp, строка 14 · function

```
void SIKRetargetPoseEditor::Construct(const FArguments & InArgs,TSharedRef<FIKRetargetEditorController> InEditorController)
```

AST · строки 14–96

```
18 Записывает в EditorController значение InEditorController
21 Объявляет — FIKRetargetEditorController* Controller = EditorController.Pin().Get();
24 Объявляет — TSharedPtr<FUICommandList> Commands = Controller->Editor.Pin()->GetToolkitCommands();
26 Вызывает RefreshPoseNames()
28 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(2.0f) .AutoHeight() .HAlign(HAlign_Center) [ SNew(SHorizontalBox) // pose selection label +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4,0) [ SNew(STextBlock).Text(LOCTEXT("CurrentPose", "Current Retarget Pose:")) ] // pose selection combobox +SHorizontalBox::Slot() .AutoWidth() [ SNew(SComboBox<TSharedPtr<FName>>) .OptionsSource(&PoseNames) .OnComboBoxOpening_Lambda([this]() { RefreshPoseNames(); }) .OnGenerateWidget_Lambda([](TSharedPtr<FName> InItem) { return SNew(STextBlock).Text(FText::FromName(*InItem.Get())); }) .OnSelectionChanged(Controller, &FIKRetargetEditorController::OnPoseSelected) [ SNew(STextBlock).Text(Controller, &FIKRetargetEditorController::GetCurrentPoseName) ] ] // pose blending slider +SHorizontalBox::Slot() .AutoWidth() [ SNew(SSpinBox<float>) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.NormalFont")) .MinDesiredWidth(100) .MinValue(0.0f) .MaxValue(1.0f) .Value(Controller, &FIKRetargetEditorController::GetRetargetPoseAmount) .OnValueChanged(Controller, &FIKRetargetEditorController::SetRetargetPoseAmount) ] ] // pose editing toolbar +SVerticalBox::Slot() .Padding(2.0f) .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Center) [ MakeToolbar(Commands) ] ] ]
```

<a id="sym-70996"></a>

## SIKRetargetPoseEditor::Construct::__anon4dd027080102

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetPoseEditor.cpp, строка 55 · function

```
SIKRetargetPoseEditor::Construct::__anon4dd027080102()
```

Лямбда AST · строки 55–57

```
54 Захват лямбды — [this]
56 Вызывает RefreshPoseNames()
```

<a id="sym-70997"></a>

## SIKRetargetPoseEditor::Construct::__anon4dd027080202

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetPoseEditor.cpp, строка 59 · function

```
SIKRetargetPoseEditor::Construct::__anon4dd027080202(TSharedPtr<FName> InItem)
```

Лямбда AST · строки 59–61

```
58 Захват лямбды — []
60 Возвращает SNew(STextBlock).Text(FText::FromName(*InItem.Get()))
```

<a id="sym-70998"></a>

## SIKRetargetPoseEditor::RefreshPoseNames

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetPoseEditor.cpp, строка 98 · function

```
void SIKRetargetPoseEditor::RefreshPoseNames()
```

AST · строки 98–110

```
101 Объявляет — const FIKRetargetEditorController* Controller = EditorController.Pin().Get();
102 Объявляет — const TMap<FName, FIKRetargetPose>& RetargetPoses = Controller->AssetController->GetRetargetPoses(Controller->GetSourceOrTarget());
105 Вызывает PoseNames.Reset()
106 Перебор — for (const TTuple<FName, FIKRetargetPose>& Pose : RetargetPoses)
108   Вызывает PoseNames.Add(MakeShareable(new FName(Pose.Key)))
```

<a id="sym-70999"></a>

## SIKRetargetPoseEditor::MakeToolbar

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetPoseEditor.cpp, строка 112 · function

```
TSharedRef<SWidget> SIKRetargetPoseEditor::MakeToolbar(TSharedPtr<FUICommandList> Commands)
```

AST · строки 112–160

```
114 Объявляет — FToolBarBuilder ToolbarBuilder(Commands, FMultiBoxCustomization::None);
116 Вызывает ToolbarBuilder.BeginSection("Edit Current Pose")
118 Вызывает ToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(this, &SIKRetargetPoseEditor::GenerateResetMenuContent, Commands), LOCTEXT("ResetPose_Label", "Reset"), LOCTEXT("ResetPoseToolTip_Label", "Reset bones to reference pose."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Refresh"))
125 Вызывает ToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(this, &SIKRetargetPoseEditor::GenerateEditMenuContent, Commands), LOCTEXT("AutoAlign_Label", "Auto Align"), LOCTEXT("AutoAlignTip_Label", "Automatically aligns bones on source skeleton to target (or vice versa)."), FSlateIcon(FIKRetargetEditorStyle::Get().GetStyleSetName(),"IKRetarget.AutoAlign"))
132 Вызывает ToolbarBuilder.EndSection()
134 Вызывает ToolbarBuilder.BeginSection("Create Poses")
136 Вызывает ToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(this, &SIKRetargetPoseEditor::GenerateNewMenuContent, Commands), LOCTEXT("CreatePose_Label", "Create"), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Plus"))
143 Вызывает ToolbarBuilder.AddToolBarButton( FIKRetargetCommands::Get().DeleteRetargetPose, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::Get().GetStyleSetName(),"Icons.Delete"))
150 Вызывает ToolbarBuilder.AddToolBarButton( FIKRetargetCommands::Get().RenameRetargetPose, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::Get().GetStyleSetName(),"Icons.Settings"))
157 Вызывает ToolbarBuilder.EndSection()
159 Возвращает ToolbarBuilder.MakeWidget()
```

<a id="sym-71000"></a>

## SIKRetargetPoseEditor::GenerateResetMenuContent

Plugins/Animation/IKRig/Source/IKRigEditor/Private/RetargetEditor/SIKRetargetPoseEditor.cpp, строка 162 · function

```
TSharedRef<SWidget> SIKRetargetPoseEditor::GenerateResetMenuContent(TSharedPtr<FUICommandList> Commands)
```

AST · строки 162–169

```
164 Объявляет — FMenuBuilder MenuBuilder(true, Commands);
165 Вызывает MenuBuilder.AddMenuEntry(FIKRetargetCommands::Get().ResetSelectedBones)
166 Вызывает MenuBuilder.AddMenuEntry(FIKRetargetCommands::Get().ResetSelectedAndChildrenBones)
167 Вызывает MenuBuilder.AddMenuEntry(FIKRetargetCommands::Get().ResetAllBones)
168 Возвращает MenuBuilder.MakeWidget()
```

