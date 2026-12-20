# Записи 83001–84000

[По модулям](README.md) · [Предыдущий том](symbols-0083.md) · [Следующий том](symbols-0085.md)

<a id="sym-83001"></a>

## UPhysicsControlComponent::GetCachedBonePosition

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 3627 · function

```
FVector UPhysicsControlComponent::GetCachedBonePosition(const USkeletalMeshComponent * SkeletalMeshComponent,const FName BoneName)
```

AST · строки 3627–3644

```
3631 Объявляет — UE::PhysicsControl::FBoneData BoneData;
3632 Объявляет — const UE::PhysicsControl::FPhysicsControlPoseData* PoseData;
3633 Если (GetBoneData(BoneData, PoseData, SkeletalMeshComponent, BoneName))
3635   Возвращает BoneData.CurrentTM.GetTranslation()
3637 Если (bWarnAboutInvalidNames)
3639   Вызывает UE_LOGF(LogPhysicsControl, Warning, "GetCachedBonePosition - invalid bone name %ls for %ls", *BoneName.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
3643 Возвращает FVector::ZeroVector
```

<a id="sym-83002"></a>

## UPhysicsControlComponent::GetCachedBoneOrientation

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 3647 · function

```
FRotator UPhysicsControlComponent::GetCachedBoneOrientation(const USkeletalMeshComponent * SkeletalMeshComponent,const FName BoneName)
```

AST · строки 3647–3664

```
3651 Объявляет — UE::PhysicsControl::FBoneData BoneData;
3652 Объявляет — const UE::PhysicsControl::FPhysicsControlPoseData* PoseData;
3653 Если (GetBoneData(BoneData, PoseData, SkeletalMeshComponent, BoneName))
3655   Возвращает BoneData.CurrentTM.GetRotation().Rotator()
3657 Если (bWarnAboutInvalidNames)
3659   Вызывает UE_LOGF(LogPhysicsControl, Warning, "GetCachedBoneOrientation - invalid bone name %ls for %ls", *BoneName.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
3663 Возвращает FRotator::ZeroRotator
```

<a id="sym-83003"></a>

## UPhysicsControlComponent::SetCachedBoneData

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 3667 · function

```
bool UPhysicsControlComponent::SetCachedBoneData(const USkeletalMeshComponent * SkeletalMeshComponent,const FName BoneName,const FTransform & TM)
```

AST · строки 3667–3685

```
3672 Объявляет — UE::PhysicsControl::FBoneData* BoneData;
3673 Если (GetModifiableBoneData(BoneData, SkeletalMeshComponent, BoneName))
3675   Записывает в BoneData->CurrentTM значение TM
3676   Возвращает true
3678 Если (bWarnAboutInvalidNames)
3680   Вызывает UE_LOGF(LogPhysicsControl, Warning, "SetCachedBoneData - invalid bone name %ls for %ls", *BoneName.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
3684 Возвращает false
```

<a id="sym-83004"></a>

## UPhysicsControlComponent::SetCachedBoneVelocitiesToZero

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 3688 · function

```
void UPhysicsControlComponent::SetCachedBoneVelocitiesToZero()
```

AST · строки 3688–3696

```
3690 Перебор — for (TPair<TWeakObjectPtr<USkeletalMeshComponent>, UE::PhysicsControl::FPhysicsControlPoseData>& CachedSkeletalMeshDataPair : CachedPoseDatas)
3693   Объявляет — UE::PhysicsControl::FPhysicsControlPoseData& CachedSkeletalMeshData = CachedSkeletalMeshDataPair.Value;
3694   Вызывает CachedSkeletalMeshData.BoneDatas.Reset()
```

<a id="sym-83005"></a>

## UPhysicsControlComponent::ResetBodyModifierToCachedBoneTransform

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 3699 · function

```
void UPhysicsControlComponent::ResetBodyModifierToCachedBoneTransform(const FName Name,const EResetToCachedTargetBehavior Behavior,const bool bApplyToModifiersWithName,const bool bApplyToSetsWithName)
```

AST · строки 3699–3724

```
3705 Если (bApplyToModifiersWithName)
3707   Объявляет — FPhysicsBodyModifierRecord* Record = FindBodyModifierRecord(Name);
3708   Если (Record)
3710     Если (Behavior == EResetToCachedTargetBehavior::ResetImmediately)
3712       Вызывает ResetToCachedTarget(*Record)
3714     Иначе
3716       Записывает в Record->bResetToCachedTarget значение true
3720 Если (bApplyToSetsWithName)
3722   Вызывает ResetBodyModifiersInSetToCachedBoneTransforms(Name, Behavior)
```

<a id="sym-83006"></a>

## UPhysicsControlComponent::ResetBodyModifiersToCachedBoneTransforms

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 3727 · function

```
void UPhysicsControlComponent::ResetBodyModifiersToCachedBoneTransforms(const TArray<FName> & Names,const EResetToCachedTargetBehavior Behavior,const bool bApplyToModifiersWithName,const bool bApplyToSetsWithName)
```

AST · строки 3727–3737

```
3733 Перебор — for (FName Name : Names)
3735   Вызывает ResetBodyModifierToCachedBoneTransform(Name, Behavior, bApplyToModifiersWithName, bApplyToSetsWithName)
```

<a id="sym-83007"></a>

## UPhysicsControlComponent::ResetBodyModifiersInSetToCachedBoneTransforms

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 3740 · function

```
void UPhysicsControlComponent::ResetBodyModifiersInSetToCachedBoneTransforms(const FName SetName,const EResetToCachedTargetBehavior Behavior)
```

AST · строки 3740–3745

```
3744 Вызывает ResetBodyModifiersToCachedBoneTransforms(GetBodyModifierNamesInSet(SetName), Behavior, true, false)
```

<a id="sym-83008"></a>

## UPhysicsControlComponent::GetControlExists

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 3748 · function

```
bool UPhysicsControlComponent::GetControlExists(const FName Name) const
```

AST · строки 3748–3751

```
3750 Возвращает FindControlRecord(Name) != nullptr
```

<a id="sym-83009"></a>

## UPhysicsControlComponent::GetBodyModifierExists

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 3754 · function

```
bool UPhysicsControlComponent::GetBodyModifierExists(const FName Name) const
```

AST · строки 3754–3757

```
3756 Возвращает FindBodyModifierRecord(Name) != nullptr
```

<a id="sym-83010"></a>

## GetComponentName

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 3761 · function

```
FString GetComponentName(TWeakObjectPtr<UPrimitiveComponent> Component)
```

AST · строки 3761–3768

```
3763 Если (Component.Get())
3765   Возвращает Component.Get()->GetName()
3767 Возвращает TEXT("None")
```

<a id="sym-83011"></a>

## UPhysicsControlComponent::LogControls

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 3771 · function

```
void UPhysicsControlComponent::LogControls() const
```

AST · строки 3771–3809

```
3773 Ветка препроцессора — #if !UE_BUILD_TEST && !UE_BUILD_SHIPPING
3775   Вызывает UE_LOGF(LogPhysicsControl, PCC_LOG_LEVEL, "Controls for %ls:", GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
3777   Перебор — for (const TPair<FName, FPhysicsControlRecord>& RecordPair : ControlRecords)
3779     Вызывает UE_LOGF(LogPhysicsControl, PCC_LOG_LEVEL, "  %ls:", *RecordPair.Key.ToString())
3780     Объявляет — const FPhysicsControlRecord& Record = RecordPair.Value;
3781     Вызывает UE_LOGF(LogPhysicsControl, PCC_LOG_LEVEL, "    Parent: %ls (%ls) -> Child: %ls (%ls)", *GetComponentName(Record.ParentComponent), *Record.PhysicsControl.ParentBoneName.ToString(), *GetComponentName(Record.ChildComponent), *Record.PhysicsControl.ChildBoneName.ToString())
3786     Вызывает UE_LOGF(LogPhysicsControl, PCC_LOG_LEVEL, "    Enabled %d", Record.PhysicsControl.IsEnabled())
3788     Вызывает UE_LOGF(LogPhysicsControl, PCC_LOG_LEVEL, "    Linear: Strength %f DampingRatio %f ExtraDamping %f", Record.PhysicsControl.ControlData.LinearStrength, Record.PhysicsControl.ControlData.LinearDampingRatio, Record.PhysicsControl.ControlData.LinearExtraDamping)
3792     Вызывает UE_LOGF(LogPhysicsControl, PCC_LOG_LEVEL, "    Angular: Strength %f DampingRatio %f ExtraDamping %f", Record.PhysicsControl.ControlData.AngularStrength, Record.PhysicsControl.ControlData.AngularDampingRatio, Record.PhysicsControl.ControlData.AngularExtraDamping)
3798   Вызывает UE_LOGF(LogPhysicsControl, PCC_LOG_LEVEL, "Control sets:")
3799   Перебор — for (const TMap<FName, TArray<FName>>::ElementType& Pair : NameRecords.ControlSets)
3801     Вызывает UE_LOGF(LogPhysicsControl, PCC_LOG_LEVEL, "  %ls:", *Pair.Key.ToString())
3802     Объявляет — const TArray<FName>& Names = Pair.Value;
3803     Перебор — for (FName Name : Names)
3805       Вызывает UE_LOGF(LogPhysicsControl, PCC_LOG_LEVEL, "    %ls", *Name.ToString())
```

<a id="sym-83012"></a>

## UPhysicsControlComponent::LogBodyModifiers

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 3812 · function

```
void UPhysicsControlComponent::LogBodyModifiers() const
```

AST · строки 3812–3841

```
3814 Ветка препроцессора — #if !UE_BUILD_TEST && !UE_BUILD_SHIPPING
3816   Вызывает UE_LOGF(LogPhysicsControl, PCC_LOG_LEVEL, "Body Modifiers for %ls:", GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
3818   Перебор — for (const TPair<FName, FPhysicsBodyModifierRecord>& RecordPair : BodyModifierRecords)
3820     Вызывает UE_LOGF(LogPhysicsControl, PCC_LOG_LEVEL, "  %ls:", *RecordPair.Key.ToString())
3821     Объявляет — const FPhysicsBodyModifierRecord& Record = RecordPair.Value;
3822     Вызывает UE_LOGF(LogPhysicsControl, PCC_LOG_LEVEL, "    Body: %ls (%ls)", *GetComponentName(Record.Component), *Record.BodyModifier.BoneName.ToString())
3825     Вызывает UE_LOGF(LogPhysicsControl, PCC_LOG_LEVEL, "    Movement: %ls GravityMultiplier %f", *GetPhysicsMovementTypeName(Record.BodyModifier.ModifierData.MovementType).ToString(), Record.BodyModifier.ModifierData.GravityMultiplier)
3830   Вызывает UE_LOGF(LogPhysicsControl, PCC_LOG_LEVEL, "Body Modifier sets:")
3831   Перебор — for (const TMap<FName, TArray<FName>>::ElementType& Pair : NameRecords.BodyModifierSets)
3833     Вызывает UE_LOGF(LogPhysicsControl, PCC_LOG_LEVEL, "  %ls:", *Pair.Key.ToString())
3834     Объявляет — const TArray<FName>& Names = Pair.Value;
3835     Перебор — for (FName Name : Names)
3837       Вызывает UE_LOGF(LogPhysicsControl, PCC_LOG_LEVEL, "    %ls", *Name.ToString())
```

<a id="sym-83013"></a>

## UPhysicsControlComponent::LogControlsAndBodyModifiers

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 3846 · function

```
void UPhysicsControlComponent::LogControlsAndBodyModifiers() const
```

AST · строки 3846–3850

```
3848 Вызывает LogControls()
3849 Вызывает LogBodyModifiers()
```

<a id="sym-83014"></a>

## UPhysicsControlComponent::ShouldCreatePhysicsState

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 3853 · function

```
bool UPhysicsControlComponent::ShouldCreatePhysicsState() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3853–3857

```
3856 Возвращает true
```

<a id="sym-83015"></a>

## UPhysicsControlComponent::OnCreatePhysicsState

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 3860 · function

```
void UPhysicsControlComponent::OnCreatePhysicsState()
```

Передаёт управление Super::OnCreatePhysicsState без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3860–3863

```
3862 Вызывает Super::OnCreatePhysicsState()
```

<a id="sym-83016"></a>

## UPhysicsControlComponent::DestroyPhysicsState

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 3866 · function

```
void UPhysicsControlComponent::DestroyPhysicsState()
```

AST · строки 3866–3879

```
3868 Перебор — for (TPair<FName, FPhysicsControlRecord>& ControlRecordPair : ControlRecords)
3870   Вызывает DestroyControl(ControlRecordPair.Key, EDestroyBehavior::KeepRecord)
3872 Вызывает ControlRecords.Empty()
3874 Перебор — for (TPair<FName, FPhysicsBodyModifierRecord>& BodyModifierPair : BodyModifierRecords)
3876   Вызывает DestroyBodyModifier(BodyModifierPair.Key, EDestroyBehavior::KeepRecord)
3878 Вызывает BodyModifierRecords.Empty()
```

<a id="sym-83017"></a>

## UPhysicsControlComponent::OnDestroyPhysicsState

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 3882 · function

```
void UPhysicsControlComponent::OnDestroyPhysicsState()
```

AST · строки 3882–3886

```
3884 Вызывает DestroyPhysicsState()
3885 Вызывает Super::OnDestroyPhysicsState()
```

<a id="sym-83018"></a>

## UPhysicsControlComponent::OnRegister

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 3889 · function

```
void UPhysicsControlComponent::OnRegister()
```

AST · строки 3889–3901

```
3891 Вызывает Super::OnRegister()
3892 Ветка препроцессора — #if WITH_EDITOR
3894   Если (SpriteComponent)
3896     Вызывает SpriteComponent->SetSprite(LoadObject<UTexture2D>(NULL, TEXT("/Engine/EditorResources/S_KBSJoint.S_KBSJoint")))
3897     Записывает в SpriteComponent->SpriteInfo.Category значение TEXT("Physics")
3898     Записывает в SpriteComponent->SpriteInfo.DisplayName значение NSLOCTEXT("SpriteCategory", "Physics", "Physics")
```

<a id="sym-83019"></a>

## UPhysicsControlComponent::DebugDraw

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 3905 · function

```
void UPhysicsControlComponent::DebugDraw(FPrimitiveDrawInterface * PDI) const
```

AST · строки 3905–4018

```
3908 Если (bShowDebugVisualization && VisualizationSizeScale > 0)
3910   Перебор — for (const TPair<FName, FPhysicsControlRecord>& ControlRecordPair : ControlRecords)
3912     Объявляет — const FName Name = ControlRecordPair.Key;
3913     Объявляет — const FPhysicsControlRecord& Record = ControlRecordPair.Value;
3914     Вызывает DebugDrawControl(PDI, Record, Name)
3919 Если (!DebugControlDetailFilter.IsEmpty())
3921   Перебор — for (const TPair<FName, FPhysicsControlRecord>& ControlRecordPair : ControlRecords)
3923     Объявляет — const FName Name = ControlRecordPair.Key;
3925     Если (Name.ToString().Contains(DebugControlDetailFilter))
3927       Объявляет — const FPhysicsControlRecord& Record = ControlRecordPair.Value;
3929       Объявляет — const FString ParentComponentName = Record.ParentComponent.IsValid() ? Record.ParentComponent->GetName() : TEXT("NoParent");
3931       Объявляет — const FString ChildComponentName = Record.ChildComponent.IsValid() ? Record.ChildComponent->GetName() : TEXT("NoChild");
3934       Объявляет — const FString Text = FString::Printf( TEXT("%s: Parent %s (%s) Child %s (%s): Linear strength %f Angular strength %f"), *Name.ToString(), *ParentComponentName, *Record.PhysicsControl.ParentBoneName.ToString(), *ChildComponentName, *Record.PhysicsControl.ChildBoneName.ToString(), Record.PhysicsControl.ControlData.LinearStrength, Record.PhysicsControl.ControlData.AngularStrength);
3944       Вызывает GEngine->AddOnScreenDebugMessage( -1, 0.0f, Record.PhysicsControl.IsEnabled() ? FColor::Green : FColor::Red, Text)
3952 Если (bShowDebugControlList)
3954   Объявляет — FString AllNames;
3955   Перебор — for (const TPair<FName, FPhysicsControlRecord>& ControlRecordPair : ControlRecords)
3957     Объявляет — const FName Name = ControlRecordPair.Key;
3958     Обновляет AllNames операцией += с Name.ToString() + TEXT(" ")
3959     Если (AllNames.Len() > 256)
3961       Вызывает GEngine->AddOnScreenDebugMessage(-1, 0.0f, FColor::White, *AllNames)
3962       Вызывает AllNames.Reset()
3965   Вызывает GEngine->AddOnScreenDebugMessage( -1, 0.0f, FColor::White, FString::Printf(TEXT("%d Controls: %s"), ControlRecords.Num(), *AllNames))
3970 Если (!DebugBodyModifierDetailFilter.IsEmpty())
3972   Перебор — for (const TPair<FName, FPhysicsBodyModifierRecord>& BodyModifierPair : BodyModifierRecords)
3974     Объявляет — const FName Name = BodyModifierPair.Key;
3976     Если (Name.ToString().Contains(DebugBodyModifierDetailFilter))
3978       Объявляет — const FPhysicsBodyModifierRecord& Record = BodyModifierPair.Value;
3980       Объявляет — FString ComponentName = Record.Component.IsValid() ? Record.Component->GetName() : TEXT("None");
3982       Объявляет — FString Text = FString::Printf( TEXT("%s: %s: %s %s GravityMultiplier %f BlendWeight %f"), *Name.ToString(), *ComponentName, *UEnum::GetValueAsString(Record.BodyModifier.ModifierData.MovementType), *UEnum::GetValueAsString(Record.BodyModifier.ModifierData.CollisionType), Record.BodyModifier.ModifierData.GravityMultiplier, Record.BodyModifier.ModifierData.PhysicsBlendWeight);
3991       Вызывает GEngine->AddOnScreenDebugMessage(-1, 0.0f, Record.BodyModifier.ModifierData.MovementType == EPhysicsMovementType::Simulated ? FColor::Green : FColor::Red, Text)
3999 Если (bShowDebugBodyModifierList)
4001   Объявляет — FString AllNames;
4003   Перебор — for (const TPair<FName, FPhysicsBodyModifierRecord>& BodyModifierPair : BodyModifierRecords)
4005     Объявляет — const FName Name = BodyModifierPair.Key;
4006     Обновляет AllNames операцией += с Name.ToString() + TEXT(" ")
4007     Если (AllNames.Len() > 256)
4009       Вызывает GEngine->AddOnScreenDebugMessage(-1, 0.0f, FColor::White, *AllNames)
4010       Вызывает AllNames.Reset()
4013   Вызывает GEngine->AddOnScreenDebugMessage( -1, 0.0f, FColor::White, FString::Printf(TEXT("%d Body modifiers: %s"), BodyModifierRecords.Num(), *AllNames))
```

<a id="sym-83020"></a>

## UPhysicsControlComponent::DebugDrawControl

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponent.cpp, строка 4021 · function

```
void UPhysicsControlComponent::DebugDrawControl(FPrimitiveDrawInterface * PDI,const FPhysicsControlRecord & Record,FName ControlName) const
```

AST · строки 4021–4129

```
4024 Объявляет — const float GizmoWidthScale = 0.02f * VisualizationSizeScale;
4025 Объявляет — const FColor CurrentToTargetColor(255, 0, 0);
4026 Объявляет — const FColor TargetColor(0, 255, 0);
4027 Объявляет — const FColor CurrentColor(0, 0, 255);
4029 Объявляет — const FConstraintInstance* ConstraintInstance = Record.ConstraintInstance.Get();
4031 Объявляет — const bool bHaveLinear = Record.PhysicsControl.ControlData.LinearStrength > 0;
4032 Объявляет — const bool bHaveAngular = Record.PhysicsControl.ControlData.AngularStrength > 0;
4034 Если (Record.PhysicsControl.IsEnabled() && ConstraintInstance)
4036   Объявляет — FBodyInstance* ChildBodyInstance = UE::PhysicsControl::GetBodyInstance( Record.ChildComponent.Get(), Record.PhysicsControl.ChildBoneName);
4038   Если (!ChildBodyInstance)
4040     Завершает вызов без значения
4042   Объявляет — FTransform ChildBodyTM = ChildBodyInstance->GetUnrealWorldTransform();
4044   Объявляет — FBodyInstance* ParentBodyInstance = UE::PhysicsControl::GetBodyInstance( Record.ParentComponent.Get(), Record.PhysicsControl.ParentBoneName);
4046   Объявляет — const FTransform ParentBodyTM = ParentBodyInstance ? ParentBodyInstance->GetUnrealWorldTransform() : FTransform();
4048   Объявляет — FTransform TargetTM, SkeletalTargetTM;
4049   Объявляет — FVector TargetVelocity;
4050   Объявляет — FVector TargetAngularVelocity;
4052   Вызывает CalculateControlTargetData(TargetTM, SkeletalTargetTM, TargetVelocity, TargetAngularVelocity, Record, true)
4055   Объявляет — const FTransform WorldChildFrameTM = ConstraintInstance->GetRefFrame(EConstraintFrame::Frame1) * ChildBodyTM;
4058   Объявляет — const FTransform WorldParentFrameTM = ConstraintInstance->GetRefFrame(EConstraintFrame::Frame2) * ParentBodyTM;
4060   Объявляет — const FTransform WorldCurrentTM = WorldChildFrameTM;
4062   Объявляет — FTransform WorldTargetTM = TargetTM * WorldParentFrameTM;
4063   Если (!bHaveLinear)
4065     Вызывает WorldTargetTM.SetTranslation(WorldCurrentTM.GetTranslation())
4067   Если (!bHaveAngular)
4069     Вызывает WorldTargetTM.SetRotation(WorldCurrentTM.GetRotation())
4072   Объявляет — FVector WorldTargetVelocity = WorldParentFrameTM.GetRotation() * TargetVelocity;
4073   Объявляет — FVector WorldTargetAngularVelocity = WorldParentFrameTM.GetRotation() * TargetAngularVelocity;
4076   Объявляет — FTransform PredictedTargetTM = WorldTargetTM;
4077   Вызывает PredictedTargetTM.AddToTranslation(WorldTargetVelocity * VelocityPredictionTime)
4080   Если (bHaveAngular)
4082     Объявляет — FQuat AngularVelocityQ = FQuat::MakeFromRotationVector(WorldTargetAngularVelocity * VelocityPredictionTime);
4083     Вызывает PredictedTargetTM.SetRotation(AngularVelocityQ * WorldTargetTM.GetRotation())
4085     Вызывает DrawCoordinateSystem( PDI, WorldCurrentTM.GetTranslation(), WorldCurrentTM.Rotator(), VisualizationSizeScale, SDPG_Foreground, 1.0f * GizmoWidthScale)
4088     Вызывает DrawCoordinateSystem( PDI, WorldTargetTM.GetTranslation(), WorldTargetTM.Rotator(), VisualizationSizeScale, SDPG_Foreground, 4.0f * GizmoWidthScale)
4091     Если (VelocityPredictionTime != 0)
4093       Вызывает DrawCoordinateSystem( PDI, PredictedTargetTM.GetTranslation(), PredictedTargetTM.Rotator(), VisualizationSizeScale * 0.5f, SDPG_Foreground, 4.0f * GizmoWidthScale)
4098   Иначе
4100     Вызывает DrawWireSphere( PDI, WorldCurrentTM, CurrentColor, VisualizationSizeScale, 8, SDPG_Foreground, 1.0f * GizmoWidthScale)
4103     Вызывает DrawWireSphere( PDI, WorldTargetTM, TargetColor, VisualizationSizeScale, 8, SDPG_Foreground, 3.0f * GizmoWidthScale)
4106     Если (VelocityPredictionTime != 0)
4108       Вызывает DrawWireSphere( PDI, PredictedTargetTM, TargetColor, VisualizationSizeScale * 0.5f, 8, SDPG_Foreground, 3.0f * GizmoWidthScale)
4115   Если (VelocityPredictionTime != 0)
4117     Вызывает PDI->DrawLine( WorldTargetTM.GetTranslation(), WorldTargetTM.GetTranslation() + WorldTargetVelocity * VelocityPredictionTime, TargetColor, SDPG_Foreground)
4124   Вызывает DrawDashedLine( PDI, WorldTargetTM.GetTranslation(), WorldCurrentTM.GetTranslation(), CurrentToTargetColor, VisualizationSizeScale * 0.2f, SDPG_Foreground)
```

<a id="sym-83021"></a>

## GetValidSkeletalMeshComponentFromControlParent

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponentImpl.cpp, строка 39 · function

```
USkeletalMeshComponent * GetValidSkeletalMeshComponentFromControlParent(const FPhysicsControlRecord & Record)
```

AST · строки 39–43

```
42 Возвращает Cast<USkeletalMeshComponent>(Record.ParentComponent.Get())
```

<a id="sym-83022"></a>

## GetValidSkeletalMeshComponentFromControlChild

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponentImpl.cpp, строка 47 · function

```
USkeletalMeshComponent * GetValidSkeletalMeshComponentFromControlChild(const FPhysicsControlRecord & Record)
```

AST · строки 47–51

```
50 Возвращает Cast<USkeletalMeshComponent>(Record.ChildComponent.Get())
```

<a id="sym-83023"></a>

## GetValidSkeletalMeshComponentFromBodyModifier

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponentImpl.cpp, строка 55 · function

```
USkeletalMeshComponent * GetValidSkeletalMeshComponentFromBodyModifier(const FPhysicsBodyModifierRecord & PhysicsBodyModifier)
```

AST · строки 55–59

```
58 Возвращает Cast<USkeletalMeshComponent>(PhysicsBodyModifier.Component.Get())
```

<a id="sym-83024"></a>

## UPhysicsControlComponent::GetBoneData

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponentImpl.cpp, строка 62 · function

```
bool UPhysicsControlComponent::GetBoneData(UE::PhysicsControl::FBoneData & OutBoneData,const UE::PhysicsControl::FPhysicsControlPoseData * & OutPoseData,const USkeletalMeshComponent * InSkeletalMeshComponent,const FName InBoneName) const
```

AST · строки 62–106

```
68 Если (!ensure(InSkeletalMeshComponent))
70   Возвращает false
72 Записывает в OutPoseData значение nullptr
73 Объявляет — const USkeletalMesh* SkeletalMesh = InSkeletalMeshComponent->GetSkeletalMeshAsset();
74 Если (!SkeletalMesh)
76   Возвращает false
78 Объявляет — const FReferenceSkeleton& RefSkeleton = SkeletalMesh->GetRefSkeleton();
79 Объявляет — const int32 BoneIndex = RefSkeleton.FindBoneIndex(InBoneName);
81 Если (BoneIndex == INDEX_NONE)
83   Вызывает UE_LOGF(LogPhysicsControl, Warning, "Failed to find BoneIndex for %ls in %ls", *InBoneName.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
85   Возвращает false
88 Объявляет — const UE::PhysicsControl::FPhysicsControlPoseData* CachedSkeletalMeshData = CachedPoseDatas.Find(InSkeletalMeshComponent);
90 Если (CachedSkeletalMeshData && CachedSkeletalMeshData->ReferenceCount > 0 && !CachedSkeletalMeshData->BoneDatas.IsEmpty())
93   Если (BoneIndex < CachedSkeletalMeshData->BoneDatas.Num())
95     Записывает в OutBoneData значение CachedSkeletalMeshData->BoneDatas[BoneIndex]
96     Записывает в OutPoseData значение CachedSkeletalMeshData
97     Возвращает true
99   Вызывает UE_LOGF(LogPhysicsControl, Warning, "BoneIndex is out of range in %ls", GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
103 Вызывает UE_LOGF(LogPhysicsControl, Warning, "Failed to find bone data for %ls in %ls", *InBoneName.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
105 Возвращает false
```

<a id="sym-83025"></a>

## UPhysicsControlComponent::GetModifiableBoneData

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponentImpl.cpp, строка 109 · function

```
bool UPhysicsControlComponent::GetModifiableBoneData(UE::PhysicsControl::FBoneData * & OutBoneData,const USkeletalMeshComponent * InSkeletalMeshComponent,const FName InBoneName)
```

AST · строки 109–151

```
114 Если (!ensure(InSkeletalMeshComponent))
116   Возвращает false
118 Объявляет — const USkeletalMesh* SkeletalMesh = InSkeletalMeshComponent->GetSkeletalMeshAsset();
119 Если (!SkeletalMesh)
121   Возвращает false
123 Объявляет — const FReferenceSkeleton& RefSkeleton = SkeletalMesh->GetRefSkeleton();
124 Объявляет — const int32 BoneIndex = RefSkeleton.FindBoneIndex(InBoneName);
126 Если (BoneIndex == INDEX_NONE)
128   Вызывает UE_LOGF(LogPhysicsControl, Warning, "Failed to find BoneIndex for %ls in %ls", *InBoneName.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
130   Возвращает false
133 Объявляет — UE::PhysicsControl::FPhysicsControlPoseData* CachedSkeletalMeshData = CachedPoseDatas.Find(InSkeletalMeshComponent);
135 Если (CachedSkeletalMeshData && CachedSkeletalMeshData->ReferenceCount > 0 && !CachedSkeletalMeshData->BoneDatas.IsEmpty())
139   Если (BoneIndex < CachedSkeletalMeshData->BoneDatas.Num())
141     Записывает в OutBoneData значение &CachedSkeletalMeshData->BoneDatas[BoneIndex]
142     Возвращает true
144   Вызывает UE_LOGF(LogPhysicsControl, Warning, "BoneIndex is out of range in %ls", GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
148 Вызывает UE_LOGF(LogPhysicsControl, Warning, "Failed to find bone data for %ls in %ls", *InBoneName.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
150 Возвращает false
```

<a id="sym-83026"></a>

## UPhysicsControlComponent::FindControlRecord

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponentImpl.cpp, строка 154 · function

```
FPhysicsControlRecord * UPhysicsControlComponent::FindControlRecord(const FName Name)
```

AST · строки 154–161

```
156 Если (FPhysicsControlRecord* Record = ControlRecords.Find(Name))
158   Возвращает Record
160 Возвращает nullptr
```

<a id="sym-83027"></a>

## UPhysicsControlComponent::FindControlRecord

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponentImpl.cpp, строка 164 · function

```
const FPhysicsControlRecord * UPhysicsControlComponent::FindControlRecord(const FName Name) const
```

AST · строки 164–171

```
166 Если (const FPhysicsControlRecord* Record = ControlRecords.Find(Name))
168   Возвращает Record
170 Возвращает nullptr
```

<a id="sym-83028"></a>

## UPhysicsControlComponent::FindControl

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponentImpl.cpp, строка 174 · function

```
FPhysicsControl * UPhysicsControlComponent::FindControl(const FName Name)
```

AST · строки 174–181

```
176 Если (FPhysicsControlRecord* Record = FindControlRecord(Name))
178   Возвращает &Record->PhysicsControl
180 Возвращает nullptr
```

<a id="sym-83029"></a>

## UPhysicsControlComponent::FindControl

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponentImpl.cpp, строка 184 · function

```
const FPhysicsControl * UPhysicsControlComponent::FindControl(const FName Name) const
```

AST · строки 184–191

```
186 Если (const FPhysicsControlRecord* Record = FindControlRecord(Name))
188   Возвращает &Record->PhysicsControl
190 Возвращает nullptr
```

<a id="sym-83030"></a>

## UPhysicsControlComponent::UpdateCachedSkeletalBoneData

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponentImpl.cpp, строка 194 · function

```
void UPhysicsControlComponent::UpdateCachedSkeletalBoneData(float DeltaTime)
```

AST · строки 194–226

```
196 Вызывает CurrentUpdateCounter.Increment()
198 Перебор — for (TPair<TWeakObjectPtr<USkeletalMeshComponent>, UE::PhysicsControl::FPhysicsControlPoseData>& CachedSkeletalMeshDataPair : CachedPoseDatas)
201   Объявляет — UE::PhysicsControl::FPhysicsControlPoseData& CachedSkeletalMeshData = CachedSkeletalMeshDataPair.Value;
202   Если (!CachedSkeletalMeshData.ReferenceCount)
204     Переходит к следующей итерации — continue;
207   Объявляет — TWeakObjectPtr<USkeletalMeshComponent> SkeletalMeshComponent = CachedSkeletalMeshDataPair.Key;
208   Если (USkeletalMeshComponent* SkeletalMesh = SkeletalMeshComponent.Get())
217     Вызывает SkeletalMesh->HandleExistingParallelEvaluationTask(true, true)
218     Вызывает CachedSkeletalMeshData.Update( SkeletalMesh, DeltaTime, TeleportDistanceThreshold, TeleportRotationThreshold)
221   Иначе
223     Вызывает CachedSkeletalMeshData.Reset()
```

<a id="sym-83031"></a>

## UPhysicsControlComponent::ResetControls

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponentImpl.cpp, строка 229 · function

```
void UPhysicsControlComponent::ResetControls(bool bKeepControlRecords)
```

AST · строки 229–241

```
231 Перебор — for (TPair<FName, FPhysicsControlRecord>& PhysicsControlRecordPair : ControlRecords)
233   Объявляет — FPhysicsControlRecord& Record = PhysicsControlRecordPair.Value;
234   Вызывает Record.ResetConstraint()
237 Если (!bKeepControlRecords)
239   Вызывает ControlRecords.Empty()
```

<a id="sym-83032"></a>

## UPhysicsControlComponent::ApplyKinematicTarget

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponentImpl.cpp, строка 244 · function

```
void UPhysicsControlComponent::ApplyKinematicTarget(const FPhysicsBodyModifierRecord & Record) const
```

AST · строки 244–354

```
247 Если (USkeletalMeshComponent* SkeletalMeshComponent = GetValidSkeletalMeshComponentFromBodyModifier(Record))
249   Объявляет — FBodyInstance* BodyInstance = UE::PhysicsControl::GetBodyInstance( Record.Component.Get(), Record.BodyModifier.BoneName);
251   Если (!BodyInstance)
253     Завершает вызов без значения
256   Объявляет — const FTransform CurrentBodyTM = BodyInstance->GetUnrealWorldTransform();
257   Объявляет — const FTransform MeshTM = SkeletalMeshComponent->GetComponentTransform();
258   Объявляет — FTransform KinematicTargetWS = CurrentBodyTM;
259   Объявляет — FTransform KinematicTargetOffset = Record.KinematicTarget.ToTransform();
261   Выбор ветви — switch (Record.BodyModifier.ModifierData.KinematicTargetSpace)
263     Ветка EPhysicsControlKinematicTargetSpace::World
264       Записывает в KinematicTargetWS значение KinematicTargetOffset
265       Выходит из ближайшего цикла или switch — break;
266     Ветка EPhysicsControlKinematicTargetSpace::Component
267       Записывает в KinematicTargetWS значение KinematicTargetOffset * MeshTM
268       Выходит из ближайшего цикла или switch — break;
269     Ветка EPhysicsControlKinematicTargetSpace::IgnoreTarget
270       Выходит из ближайшего цикла или switch — break;
271     Ветка default
274       Объявляет — UE::PhysicsControl::FBoneData BoneData;
275       Объявляет — const UE::PhysicsControl::FPhysicsControlPoseData* PoseData;
276       Если (GetBoneData(BoneData, PoseData, SkeletalMeshComponent, Record.BodyModifier.BoneName))
278         Объявляет — FTransform BoneTM = BoneData.CurrentTM.ToTransform();
279         Выбор ветви — switch (Record.BodyModifier.ModifierData.KinematicTargetSpace)
281           Ветка EPhysicsControlKinematicTargetSpace::OffsetInBoneSpace
282             Записывает в KinematicTargetWS значение KinematicTargetOffset * BoneTM
283             Выходит из ближайшего цикла или switch — break;
284           Ветка EPhysicsControlKinematicTargetSpace::OffsetInWorldSpace
286             Записывает в KinematicTargetWS значение BoneTM
289             Вызывает KinematicTargetWS.AddToTranslation(KinematicTargetOffset.GetTranslation())
290             Вызывает KinematicTargetWS.SetRotation( KinematicTargetOffset.GetRotation() * KinematicTargetWS.GetRotation())
292             Выходит из ближайшего цикла или switch — break;
294           Ветка EPhysicsControlKinematicTargetSpace::OffsetInComponentSpace
296             Объявляет — FTransform KinematicTargetCS = BoneTM.GetRelativeTransform(MeshTM);
297             Вызывает KinematicTargetCS.AddToTranslation(KinematicTargetOffset.GetTranslation())
298             Вызывает KinematicTargetCS.SetRotation( KinematicTargetOffset.GetRotation() * KinematicTargetCS.GetRotation())
300             Записывает в KinematicTargetWS значение KinematicTargetCS * MeshTM
301             Выходит из ближайшего цикла или switch — break;
303           Ветка default
304             Выходит из ближайшего цикла или switch — break;
307       Выходит из ближайшего цикла или switch — break;
311   Объявляет — ETeleportType TT = UE::PhysicsControl::DetectTeleport( CurrentBodyTM, KinematicTargetWS, TeleportDistanceThreshold, TeleportRotationThreshold) ? ETeleportType::ResetPhysics : ETeleportType::None;
314   Вызывает BodyInstance->SetBodyTransform(KinematicTargetWS, TT)
316 Иначе
318   Объявляет — UPrimitiveComponent* Component = Record.Component.Get();
319   Если (!Component)
321     Завершает вызов без значения
324   Объявляет — const FTransform CurrentBodyTM = Component->GetComponentToWorld();
325   Объявляет — FTransform KinematicTargetWS = CurrentBodyTM;
327   Объявляет — FTransform KinematicTargetOffset = Record.KinematicTarget.ToTransform();
329   Выбор ветви — switch (Record.BodyModifier.ModifierData.KinematicTargetSpace)
331     Ветка EPhysicsControlKinematicTargetSpace::World
332     Ветка EPhysicsControlKinematicTargetSpace::OffsetInWorldSpace
333     Ветка EPhysicsControlKinematicTargetSpace::OffsetInBoneSpace
334     Ветка default
335       Записывает в KinematicTargetWS значение KinematicTargetOffset
336       Выходит из ближайшего цикла или switch — break;
337     Ветка EPhysicsControlKinematicTargetSpace::Component
338     Ветка EPhysicsControlKinematicTargetSpace::OffsetInComponentSpace
339       Записывает в KinematicTargetWS значение KinematicTargetOffset * this->GetComponentTransform()
340       Выходит из ближайшего цикла или switch — break;
341     Ветка EPhysicsControlKinematicTargetSpace::IgnoreTarget
342       Записывает в KinematicTargetWS значение this->GetComponentTransform()
343       Выходит из ближайшего цикла или switch — break;
346   Объявляет — const ETeleportType TT = UE::PhysicsControl::DetectTeleport( CurrentBodyTM, KinematicTargetWS, TeleportDistanceThreshold, TeleportRotationThreshold) ? ETeleportType::ResetPhysics : ETeleportType::None;
351   Вызывает Component->SetWorldLocationAndRotation( KinematicTargetWS.GetTranslation(), KinematicTargetWS.GetRotation(), false, nullptr, TT)
```

<a id="sym-83033"></a>

## UPhysicsControlComponent::ResetToCachedTarget

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponentImpl.cpp, строка 357 · function

```
void UPhysicsControlComponent::ResetToCachedTarget(const FPhysicsBodyModifierRecord & Record) const
```

AST · строки 357–381

```
359 Объявляет — FBodyInstance* BodyInstance = UE::PhysicsControl::GetBodyInstance( Record.Component.Get(), Record.BodyModifier.BoneName);
361 Если (!BodyInstance)
363   Завершает вызов без значения
366 Если (USkeletalMeshComponent* SkeletalMeshComponent = GetValidSkeletalMeshComponentFromBodyModifier(Record))
368   Объявляет — UE::PhysicsControl::FBoneData BoneData;
369   Объявляет — const UE::PhysicsControl::FPhysicsControlPoseData* PoseData;
370   Если (GetBoneData(BoneData, PoseData, SkeletalMeshComponent, Record.BodyModifier.BoneName))
372     Объявляет — FTransform BoneTM = BodyInstance->GetUnrealWorldTransform();
373     Вызывает BoneTM.SetLocation(BoneData.CurrentTM.GetTranslation())
374     Вызывает BoneTM.SetRotation(BoneData.CurrentTM.GetRotation())
376     Вызывает BodyInstance->SetBodyTransform(BoneTM, ETeleportType::TeleportPhysics)
377     Вызывает BodyInstance->SetLinearVelocity(BoneData.CalculateLinearVelocity(PoseData->DeltaTime), false)
378     Вызывает BodyInstance->SetAngularVelocityInRadians(BoneData.CalculateAngularVelocity(PoseData->DeltaTime), false)
```

<a id="sym-83034"></a>

## UPhysicsControlComponent::AddSkeletalMeshReferenceForCaching

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponentImpl.cpp, строка 384 · function

```
void UPhysicsControlComponent::AddSkeletalMeshReferenceForCaching(USkeletalMeshComponent * InSkeletalMeshComponent)
```

AST · строки 384–402

```
387 Вызывает check(InSkeletalMeshComponent)
388 Перебор — for (TPair<TWeakObjectPtr<USkeletalMeshComponent>, UE::PhysicsControl::FPhysicsControlPoseData>& CachedSkeletalMeshDataPair : CachedPoseDatas)
391   Объявляет — TWeakObjectPtr<USkeletalMeshComponent> SkeletalMeshComponent = CachedSkeletalMeshDataPair.Key;
392   Если (SkeletalMeshComponent.Get() == InSkeletalMeshComponent)
394     Объявляет — UE::PhysicsControl::FPhysicsControlPoseData& CachedSkeletalMeshData = CachedSkeletalMeshDataPair.Value;
395     Операция — ++CachedSkeletalMeshData.ReferenceCount
396     Завершает вызов без значения
399 Объявляет — UE::PhysicsControl::FPhysicsControlPoseData& Data = CachedPoseDatas.Add(InSkeletalMeshComponent);
400 Записывает в Data.ReferenceCount значение 1
401 Вызывает PrimaryComponentTick.AddPrerequisite(InSkeletalMeshComponent, InSkeletalMeshComponent->PrimaryComponentTick)
```

<a id="sym-83035"></a>

## UPhysicsControlComponent::RemoveSkeletalMeshReferenceForCaching

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponentImpl.cpp, строка 405 · function

```
bool UPhysicsControlComponent::RemoveSkeletalMeshReferenceForCaching(USkeletalMeshComponent * InSkeletalMeshComponent)
```

AST · строки 405–434

```
408 Вызывает check(InSkeletalMeshComponent)
409 Если (!InSkeletalMeshComponent)
411   Вызывает UE_LOGF(LogPhysicsControl, Warning, "Invalid skeletal mesh component in %ls", GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
413   Возвращает false
416 Цикл — for (auto It = CachedPoseDatas.CreateIterator(); It; ++It)
418   Объявляет — TWeakObjectPtr<USkeletalMeshComponent> SkeletalMeshComponent = It.Key();
419   Объявляет — UE::PhysicsControl::FPhysicsControlPoseData& Data = It.Value();
420   Если (SkeletalMeshComponent.Get() == InSkeletalMeshComponent)
422     Если (--Data.ReferenceCount == 0)
424       Вызывает PrimaryComponentTick.RemovePrerequisite( InSkeletalMeshComponent, InSkeletalMeshComponent->PrimaryComponentTick)
426       Вызывает It.RemoveCurrent()
427       Возвращает true
429     Возвращает false
432 Вызывает UE_LOGF(LogPhysicsControl, Warning, "Failed to remove skeletal mesh component reference for caching")
433 Возвращает false
```

<a id="sym-83036"></a>

## UPhysicsControlComponent::AddSkeletalMeshReferenceForModifier

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponentImpl.cpp, строка 437 · function

```
void UPhysicsControlComponent::AddSkeletalMeshReferenceForModifier(USkeletalMeshComponent * InSkeletalMeshComponent)
```

AST · строки 437–468

```
440 Вызывает check(InSkeletalMeshComponent)
441 Перебор — for (TPair<TWeakObjectPtr<USkeletalMeshComponent>, FModifiedSkeletalMeshData>& ModifiedSkeletalMeshDataPair : ModifiedSkeletalMeshDatas)
444   Объявляет — TWeakObjectPtr<USkeletalMeshComponent> SkeletalMeshComponent = ModifiedSkeletalMeshDataPair.Key;
445   Если (SkeletalMeshComponent.Get() == InSkeletalMeshComponent)
447     Объявляет — FModifiedSkeletalMeshData& ModifiedSkeletalMeshData = ModifiedSkeletalMeshDataPair.Value;
448     Операция — ++ModifiedSkeletalMeshData.ReferenceCount
449     Завершает вызов без значения
452 Объявляет — FModifiedSkeletalMeshData& Data = ModifiedSkeletalMeshDatas.Add(InSkeletalMeshComponent);
453 Записывает в Data.ReferenceCount значение 1
454 Записывает в Data.bOriginalUpdateMeshWhenKinematic значение InSkeletalMeshComponent->bUpdateMeshWhenKinematic
455 Записывает в Data.OriginalKinematicBonesUpdateType значение InSkeletalMeshComponent->KinematicBonesUpdateType
456 Записывает в InSkeletalMeshComponent->bUpdateMeshWhenKinematic значение true
467 Вызывает InSkeletalMeshComponent->SetAllBodiesPhysicsBlendWeight(1.0f)
```

<a id="sym-83037"></a>

## UPhysicsControlComponent::RemoveSkeletalMeshReferenceForModifier

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponentImpl.cpp, строка 471 · function

```
bool UPhysicsControlComponent::RemoveSkeletalMeshReferenceForModifier(USkeletalMeshComponent * InSkeletalMeshComponent)
```

AST · строки 471–499

```
474 Вызывает check(InSkeletalMeshComponent)
475 Если (!InSkeletalMeshComponent)
477   Вызывает UE_LOGF(LogPhysicsControl, Warning, "Invalid skeletal mesh component")
478   Возвращает false
481 Цикл — for (auto It = ModifiedSkeletalMeshDatas.CreateIterator(); It; ++It)
483   Объявляет — TWeakObjectPtr<USkeletalMeshComponent> SkeletalMeshComponent = It.Key();
484   Объявляет — FModifiedSkeletalMeshData& Data = It.Value();
485   Если (SkeletalMeshComponent.Get() == InSkeletalMeshComponent)
487     Если (--Data.ReferenceCount == 0)
489       Записывает в InSkeletalMeshComponent->bUpdateMeshWhenKinematic значение Data.bOriginalUpdateMeshWhenKinematic
490       Записывает в InSkeletalMeshComponent->KinematicBonesUpdateType значение Data.OriginalKinematicBonesUpdateType
491       Вызывает It.RemoveCurrent()
492       Возвращает true
494     Возвращает false
497 Вызывает UE_LOGF(LogPhysicsControl, Warning, "Failed to remove skeletal mesh component reference for modifier")
498 Возвращает false
```

<a id="sym-83038"></a>

## UPhysicsControlComponent::CalculateControlTargetData

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponentImpl.cpp, строка 502 · function

```
void UPhysicsControlComponent::CalculateControlTargetData(FTransform & OutTargetTM,FTransform & OutSkeletalTargetTM,FVector & OutTargetVelocity,FVector & OutTargetAngularVelocity,const FPhysicsControlRecord & Record,bool bUsePreviousSkeletalTargetTM) const
```

AST · строки 502–615

```
510 Записывает в OutTargetTM значение FTransform()
511 Записывает в OutSkeletalTargetTM значение FTransform()
512 Вызывает OutTargetVelocity.Set(0, 0, 0)
513 Вызывает OutTargetAngularVelocity.Set(0, 0, 0)
514 Объявляет — float SkeletalDeltaTime = 0.0f;
516 Объявляет — bool bUsedSkeletalAnimation = false;
517 Объявляет — bool bHasJustTeleported = false;
521 Если (Record.PhysicsControl.ControlData.bUseSkeletalAnimation)
523   Объявляет — UE::PhysicsControl::FBoneData ChildBoneData, ParentBoneData;
524   Объявляет — const UE::PhysicsControl::FPhysicsControlPoseData* ChildPoseData = nullptr;
525   Объявляет — const UE::PhysicsControl::FPhysicsControlPoseData* ParentPoseData = nullptr;
526   Объявляет — bool bHaveChildBoneData = false;
527   Объявляет — bool bHaveParentBoneData = false;
529   Если (USkeletalMeshComponent* ChildSkeletalMeshComponent = GetValidSkeletalMeshComponentFromControlChild(Record))
531     Записывает в bHaveChildBoneData значение GetBoneData( ChildBoneData, ChildPoseData, ChildSkeletalMeshComponent, Record.PhysicsControl.ChildBoneName)
535   Если (USkeletalMeshComponent* ParentSkeletalMeshComponent = GetValidSkeletalMeshComponentFromControlParent(Record))
537     Записывает в bHaveParentBoneData значение GetBoneData( ParentBoneData, ParentPoseData, ParentSkeletalMeshComponent, Record.PhysicsControl.ParentBoneName)
540   Иначе
540     Если (Record.ParentComponent.IsValid())
542       Объявляет — const FTransform ParentTM = Record.ParentComponent->GetComponentTransform();
543       Записывает в ParentBoneData.CurrentTM значение ParentTM
544       Записывает в bHaveParentBoneData значение true
549   Если (bHaveChildBoneData)
551     Записывает в bUsedSkeletalAnimation значение true
552     Записывает в bHasJustTeleported значение ChildPoseData->bHasJustTeleported
553     Записывает в SkeletalDeltaTime значение ChildPoseData->DeltaTime
554     Объявляет — const UE::PhysicsControl::FPosQuat ChildBoneTM = ChildBoneData.CurrentTM;
555     Если (bHaveParentBoneData)
557       Объявляет — const UE::PhysicsControl::FPosQuat ParentBoneTM = ParentBoneData.CurrentTM;
558       Объявляет — const UE::PhysicsControl::FPosQuat SkeletalDeltaTM = ParentBoneTM.Inverse() * ChildBoneTM;
560       Записывает в OutSkeletalTargetTM значение SkeletalDeltaTM.ToTransform()
562     Иначе
564       Записывает в OutSkeletalTargetTM значение ChildBoneTM.ToTransform()
567     Вызывает OutSkeletalTargetTM.AddToTranslation(OutSkeletalTargetTM.GetRotation() * Record.GetControlPoint())
572 Если (bUsePreviousSkeletalTargetTM && !bHasJustTeleported)
574   Если (SkeletalDeltaTime * Record.PhysicsControl.ControlData.LinearTargetVelocityMultiplier != 0)
576     Записывает в OutTargetVelocity значение (OutSkeletalTargetTM.GetTranslation() - Record.PreviousSkeletalTargetTM.GetTranslation()) * (Record.PhysicsControl.ControlData.LinearTargetVelocityMultiplier / SkeletalDeltaTime)
579   Если (SkeletalDeltaTime * Record.PhysicsControl.ControlData.AngularTargetVelocityMultiplier != 0)
581     Объявляет — const FQuat Q = OutSkeletalTargetTM.GetRotation();
582     Объявляет — const FQuat PrevQ = Record.PreviousSkeletalTargetTM.GetRotation();
583     Объявляет — const FQuat DeltaQ = (Q * PrevQ.Inverse()).GetShortestArcWith(FQuat::Identity);
584     Записывает в OutTargetAngularVelocity значение DeltaQ.ToRotationVector() * ( Record.PhysicsControl.ControlData.AngularTargetVelocityMultiplier / SkeletalDeltaTime)
591 Объявляет — const FPhysicsControlTarget& Target = Record.ControlTarget;
594 Объявляет — FQuat TargetOrientationQ = Target.TargetOrientation.Quaternion();
595 Объявляет — const FVector TargetPosition = Target.TargetPosition;
597 Объявляет — FVector ExtraTargetPosition(0);
600 Если (!bUsedSkeletalAnimation && Record.ControlTarget.bApplyControlPointToTarget)
603   Записывает в ExtraTargetPosition значение TargetOrientationQ * Record.GetControlPoint()
608 Объявляет — const FVector TargetAngularVelocity = Target.TargetAngularVelocity * UE_TWO_PI;
609 Обновляет OutTargetAngularVelocity операцией += с OutSkeletalTargetTM.GetRotation() * TargetAngularVelocity
610 Объявляет — const FVector ExtraVelocity = TargetAngularVelocity.Cross(ExtraTargetPosition);
611 Обновляет OutTargetVelocity операцией += с ExtraVelocity + OutSkeletalTargetTM.GetRotation() * Target.TargetVelocity
614 Записывает в OutTargetTM значение FTransform(TargetOrientationQ, TargetPosition + ExtraTargetPosition) * OutSkeletalTargetTM
```

<a id="sym-83039"></a>

## UPhysicsControlComponent::ApplyControlStrengths

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponentImpl.cpp, строка 618 · function

```
bool UPhysicsControlComponent::ApplyControlStrengths(FPhysicsControlRecord & Record,FConstraintInstance * ConstraintInstance)
```

AST · строки 618–675

```
621 Объявляет — const FPhysicsControlData& Data = Record.PhysicsControl.ControlData;
622 Объявляет — const FPhysicsControlMultiplier& Multiplier = Record.PhysicsControl.ControlMultiplier;
624 Объявляет — float AngularSpring;
625 Объявляет — float AngularDamping;
626 Объявляет — const float MaxTorque = Data.MaxTorque * Multiplier.MaxTorqueMultiplier;
628 Объявляет — FVector LinearSpring;
629 Объявляет — FVector LinearDamping;
630 Объявляет — const FVector MaxForce = Data.MaxForce * Multiplier.MaxForceMultiplier;
632 Вызывает UE::PhysicsControl::ConvertStrengthToSpringParams( AngularSpring, AngularDamping, Data.AngularStrength * Multiplier.AngularStrengthMultiplier, Data.AngularDampingRatio * Multiplier.AngularDampingRatioMultiplier, Data.AngularExtraDamping * Multiplier.AngularExtraDampingMultiplier)
637 Вызывает UE::PhysicsControl::ConvertStrengthToSpringParams( LinearSpring, LinearDamping, Data.LinearStrength * Multiplier.LinearStrengthMultiplier, Data.LinearDampingRatio * Multiplier.LinearDampingRatioMultiplier, Data.LinearExtraDamping * Multiplier.LinearExtraDampingMultiplier)
643 Если (Multiplier.MaxTorqueMultiplier <= 0)
645   Записывает в AngularSpring значение 0
646   Записывает в AngularDamping значение 0
648 Если (Multiplier.MaxForceMultiplier.X <= 0)
650   Записывает в LinearSpring.X значение 0
651   Записывает в LinearDamping.X значение 0
653 Если (Multiplier.MaxForceMultiplier.Y <= 0)
655   Записывает в LinearSpring.Y значение 0
656   Записывает в LinearDamping.Y значение 0
658 Если (Multiplier.MaxForceMultiplier.Z <= 0)
660   Записывает в LinearSpring.Z значение 0
661   Записывает в LinearDamping.Z значение 0
664 Вызывает ConstraintInstance->SetLinearDriveAccelerationMode(Data.bUseAccelerationDriveMode)
665 Вызывает ConstraintInstance->SetAngularDriveAccelerationMode(Data.bUseAccelerationDriveMode)
667 Вызывает ConstraintInstance->SetDriveParams( LinearSpring, LinearDamping, MaxForce, FVector(0, 0, AngularSpring), FVector(0, 0, AngularDamping), FVector(0, 0, MaxTorque), EAngularDriveMode::SLERP)
672 Объявляет — const bool bHaveAngular = (AngularSpring + AngularDamping) > 0;
673 Объявляет — const bool bHaveLinear = (LinearSpring + LinearDamping).GetMax() > 0;
674 Возвращает bHaveLinear || bHaveAngular
```

<a id="sym-83040"></a>

## UPhysicsControlComponent::ApplyControl

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponentImpl.cpp, строка 678 · function

```
void UPhysicsControlComponent::ApplyControl(FPhysicsControlRecord & Record,FConstraintInstance * PhysicsAssetConstraintInstance,const FConstraintInstance * DefaultConstraintInstance)
```

AST · строки 678–791

```
683 Объявляет — FConstraintInstance* ConstraintInstance = Record.ConstraintInstance.Get();
685 Если (!ConstraintInstance)
687   Завершает вызов без значения
690 Если (!Record.PhysicsControl.IsEnabled())
693   Вызывает ConstraintInstance->SetDriveParams( FVector::ZeroVector, FVector::ZeroVector, FVector::ZeroVector, FVector::ZeroVector, FVector::ZeroVector, FVector::ZeroVector, EAngularDriveMode::SLERP)
697   Завершает вызов без значения
702 Вызывает ConstraintInstance->SetDisableCollision(Record.PhysicsControl.ControlData.bDisableCollision)
704 Объявляет — FBodyInstance* ParentBodyInstance = UE::PhysicsControl::GetBodyInstance( Record.ParentComponent.Get(), Record.PhysicsControl.ParentBoneName);
707 Объявляет — FBodyInstance* ChildBodyInstance = UE::PhysicsControl::GetBodyInstance( Record.ChildComponent.Get(), Record.PhysicsControl.ChildBoneName);
710 Если (!ParentBodyInstance && !ChildBodyInstance)
712   Завершает вызов без значения
716 Если (ApplyControlStrengths(Record, ConstraintInstance))
723   Объявляет — EAngularDriveLimitViolationResponse Response = EAngularDriveLimitViolationResponse::None;
724   Если (PhysicsAssetConstraintInstance)
726     Записывает в Response значение PhysicsAssetConstraintInstance->ProfileInstance.AngularDrive.LimitViolationResponse
727     Объявляет — const int32 Override = CVarPhysicsControlLimitViolationResponseOverride.GetValueOnGameThread();
728     Если (Override >= 0 && Override <= (int32)EAngularDriveLimitViolationResponse::WidenLimits)
730       Записывает в Response значение (EAngularDriveLimitViolationResponse)Override
732     Если (Record.bJointLimitsWidened && DefaultConstraintInstance && (Response == EAngularDriveLimitViolationResponse::ClampLinear || Response == EAngularDriveLimitViolationResponse::ClampExact))
736       Вызывает PhysicsAssetConstraintInstance->RestoreAngularLimitsToDefault(*DefaultConstraintInstance)
737       Записывает в Record.bJointLimitsWidened значение false
741   Объявляет — FTransform TargetTM, SkeletalTargetTM;
742   Объявляет — FVector TargetVelocity;
743   Объявляет — FVector TargetAngularVelocity;
744   Объявляет — bool bUsePreviousSkeletalTargetTM = CurrentUpdateCounter.HasEverBeenUpdated() && (CurrentUpdateCounter.Get() == Record.ExpectedUpdateCounter.Get());
745   Вызывает CalculateControlTargetData(TargetTM, SkeletalTargetTM, TargetVelocity, TargetAngularVelocity, Record, bUsePreviousSkeletalTargetTM)
746   Записывает в Record.PreviousSkeletalTargetTM значение SkeletalTargetTM
747   Записывает в Record.ExpectedUpdateCounter значение CurrentUpdateCounter
748   Вызывает Record.ExpectedUpdateCounter.Increment()
753   Если (PhysicsAssetConstraintInstance && DefaultConstraintInstance)
755     Если (Response == EAngularDriveLimitViolationResponse::ClampLinear || Response == EAngularDriveLimitViolationResponse::ClampExact)
758       Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_PhysicsControl_ClampDriveTarget)
759       Объявляет — const bool bUseExact = (Response == EAngularDriveLimitViolationResponse::ClampExact);
760       Вызывает TargetTM.SetRotation(PhysicsAssetConstraintInstance->ClampDriveTargetToLimits(TargetTM.GetRotation(), bUseExact))
762     Иначе
762       Если (Response == EAngularDriveLimitViolationResponse::WidenLimits)
764         Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_PhysicsControl_WidenLimits)
765         Записывает в Record.bJointLimitsWidened значение PhysicsAssetConstraintInstance->WidenLimitsForDriveTarget( TargetTM.GetRotation(), *DefaultConstraintInstance)
768       Иначе
768         Если (Record.bJointLimitsWidened)
771           Вызывает PhysicsAssetConstraintInstance->RestoreAngularLimitsToDefault(*DefaultConstraintInstance)
772           Записывает в Record.bJointLimitsWidened значение false
776   Вызывает ConstraintInstance->SetLinearPositionTarget(TargetTM.GetTranslation())
777   Вызывает ConstraintInstance->SetAngularOrientationTarget(TargetTM.GetRotation())
778   Вызывает ConstraintInstance->SetLinearVelocityTarget(TargetVelocity)
779   Вызывает ConstraintInstance->SetAngularVelocityTarget(TargetAngularVelocity / UE_TWO_PI)
780   Вызывает ConstraintInstance->SetParentDominates(Record.PhysicsControl.ControlData.bOnlyControlChildObject)
782   Если (ParentBodyInstance)
784     Вызывает ParentBodyInstance->WakeInstance()
786   Если (ChildBodyInstance)
788     Вызывает ChildBodyInstance->WakeInstance()
```

<a id="sym-83041"></a>

## UPhysicsControlComponent::ApplyBodyModifier

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponentImpl.cpp, строка 794 · function

```
void UPhysicsControlComponent::ApplyBodyModifier(FPhysicsBodyModifierRecord & Record)
```

AST · строки 794–856

```
796 Объявляет — USkeletalMeshComponent* SKM = GetValidSkeletalMeshComponentFromBodyModifier(Record);
797 Объявляет — FBodyInstance* BodyInstance = UE::PhysicsControl::GetBodyInstance( Record.Component.Get(), Record.BodyModifier.BoneName);
799 Если (BodyInstance)
801   Выбор ветви — switch (Record.BodyModifier.ModifierData.MovementType)
803     Ветка EPhysicsMovementType::Static
804       Вызывает BodyInstance->SetInstanceSimulatePhysics(false, false, true)
805       Выходит из ближайшего цикла или switch — break;
806     Ветка EPhysicsMovementType::Kinematic
807       Вызывает BodyInstance->SetInstanceSimulatePhysics(false, false, true)
808       Вызывает ApplyKinematicTarget(Record)
809       Выходит из ближайшего цикла или switch — break;
810     Ветка EPhysicsMovementType::Simulated
811       Вызывает BodyInstance->SetInstanceSimulatePhysics(true, false, true)
812       Выходит из ближайшего цикла или switch — break;
813     Ветка EPhysicsMovementType::Default
815       Выходит из ближайшего цикла или switch — break;
816     Ветка default
817       Вызывает UE_LOGF(LogPhysicsControl, Warning, "Invalid movement type %d in %ls", int(Record.BodyModifier.ModifierData.MovementType), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
820       Выходит из ближайшего цикла или switch — break;
826   Записывает в BodyInstance->PhysicsBlendWeight значение Record.BodyModifier.ModifierData.PhysicsBlendWeight
827   Вызывает BodyInstance->SetUpdateKinematicFromSimulation(Record.BodyModifier.ModifierData.bUpdateKinematicFromSimulation)
832   Объявляет — UBodySetup* BodySetup = BodyInstance->GetBodySetup();
833   Если (BodySetup)
835     Объявляет — int32 NumShapes = BodySetup->AggGeom.GetElementCount();
836     Цикл — for (int32 ShapeIndex = 0; ShapeIndex != NumShapes; ++ShapeIndex)
838       Вызывает BodyInstance->SetShapeCollisionEnabled(ShapeIndex, Record.BodyModifier.ModifierData.CollisionType)
842   Если (BodyInstance->IsInstanceSimulatingPhysics())
844     Объявляет — const float GravityZ = BodyInstance->GetPhysicsScene()->GetOwningWorld()->GetGravityZ();
845     Объявляет — const float AppliedGravityZ = BodyInstance->bEnableGravity ? GravityZ : 0.0f;
846     Объявляет — const float DesiredGravityZ = GravityZ * Record.BodyModifier.ModifierData.GravityMultiplier;
847     Объявляет — const float GravityZToApply = DesiredGravityZ - AppliedGravityZ;
848     Вызывает BodyInstance->AddForce(FVector(0, 0, GravityZToApply), true, true)
851 Если (Record.bResetToCachedTarget)
853   Записывает в Record.bResetToCachedTarget значение false
854   Вызывает ResetToCachedTarget(Record)
```

<a id="sym-83042"></a>

## UPhysicsControlComponent::FindBodyModifierRecord

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponentImpl.cpp, строка 859 · function

```
FPhysicsBodyModifierRecord * UPhysicsControlComponent::FindBodyModifierRecord(const FName Name)
```

Возвращает результат BodyModifierRecords.Find с аргументами Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 859–862

```
861 Возвращает BodyModifierRecords.Find(Name)
```

<a id="sym-83043"></a>

## UPhysicsControlComponent::FindBodyModifierRecord

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponentImpl.cpp, строка 865 · function

```
const FPhysicsBodyModifierRecord * UPhysicsControlComponent::FindBodyModifierRecord(const FName Name) const
```

Возвращает результат BodyModifierRecords.Find с аргументами Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 865–868

```
867 Возвращает BodyModifierRecords.Find(Name)
```

<a id="sym-83044"></a>

## UPhysicsControlComponent::DestroyControl

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponentImpl.cpp, строка 871 · function

```
bool UPhysicsControlComponent::DestroyControl(const FName Name,const EDestroyBehavior DestroyBehavior)
```

AST · строки 871–899

```
873 Объявляет — FPhysicsControlRecord* Record = FindControlRecord(Name);
874 Если (Record)
876   Если (USkeletalMeshComponent* SkeletalMeshComponent = GetValidSkeletalMeshComponentFromControlParent(*Record))
878     Вызывает RemoveSkeletalMeshReferenceForCaching(SkeletalMeshComponent)
880   Если (USkeletalMeshComponent* SkeletalMeshComponent = GetValidSkeletalMeshComponentFromControlChild(*Record))
882     Вызывает RemoveSkeletalMeshReferenceForCaching(SkeletalMeshComponent)
885   Вызывает Record->ResetConstraint()
886   Вызывает NameRecords.RemoveControl(Name)
887   Если (DestroyBehavior == EDestroyBehavior::RemoveRecord)
889     Вызывает ensure(ControlRecords.Remove(Name) == 1)
891   Возвращает true
893 Если (bWarnAboutInvalidNames)
895   Вызывает UE_LOGF(LogPhysicsControl, Warning, "DestroyControl - invalid control name %ls for %ls", *Name.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
898 Возвращает false
```

<a id="sym-83045"></a>

## UPhysicsControlComponent::DestroyBodyModifier

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlComponentImpl.cpp, строка 902 · function

```
bool UPhysicsControlComponent::DestroyBodyModifier(const FName Name,const EDestroyBehavior DestroyBehavior)
```

AST · строки 902–925

```
904 Объявляет — FPhysicsBodyModifierRecord* BodyModifier = FindBodyModifierRecord(Name);
905 Если (BodyModifier)
907   Если (USkeletalMeshComponent* SkeletalMeshComponent = GetValidSkeletalMeshComponentFromBodyModifier(*BodyModifier))
909     Вызывает RemoveSkeletalMeshReferenceForCaching(SkeletalMeshComponent)
910     Вызывает RemoveSkeletalMeshReferenceForModifier(SkeletalMeshComponent)
912   Вызывает NameRecords.RemoveBodyModifier(Name)
913   Если (DestroyBehavior == EDestroyBehavior::RemoveRecord)
915     Вызывает ensure(BodyModifierRecords.Remove(Name) == 1)
917   Возвращает true
919 Если (bWarnAboutInvalidNames)
921   Вызывает UE_LOGF(LogPhysicsControl, Warning, "DestroyBodyModifier - invalid modifier name %ls for %ls", *Name.ToString(), GetOwner() ? *GetOwner()->GetName() : TEXT("Unknown"))
924 Возвращает false
```

<a id="sym-83046"></a>

## ConvertForceType

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlData.cpp, строка 16 · function

```
EPhysicsControlForceType ConvertForceType(ImmediatePhysics_Shared::EForceType InForceType)
```

AST · строки 16–27

```
18 Выбор ветви — switch (InForceType)
20   Ветка ImmediatePhysics_Shared::EForceType::AddForce
20     Возвращает EPhysicsControlForceType::Force
21   Ветка ImmediatePhysics_Shared::EForceType::AddAcceleration
21     Возвращает EPhysicsControlForceType::Acceleration
22   Ветка ImmediatePhysics_Shared::EForceType::AddImpulse
22     Возвращает EPhysicsControlForceType::Impulse
23   Ветка ImmediatePhysics_Shared::EForceType::AddVelocity
23     Возвращает EPhysicsControlForceType::VelocityChange
24   Ветка default
25     Возвращает EPhysicsControlForceType::Force
```

<a id="sym-83047"></a>

## ConvertForceType

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlData.cpp, строка 30 · function

```
ImmediatePhysics_Shared::EForceType ConvertForceType(EPhysicsControlForceType InForceType)
```

AST · строки 30–41

```
32 Выбор ветви — switch (InForceType)
34   Ветка EPhysicsControlForceType::Force
34     Возвращает ImmediatePhysics_Shared::EForceType::AddForce
35   Ветка EPhysicsControlForceType::Acceleration
35     Возвращает ImmediatePhysics_Shared::EForceType::AddAcceleration
36   Ветка EPhysicsControlForceType::Impulse
36     Возвращает ImmediatePhysics_Shared::EForceType::AddImpulse
37   Ветка EPhysicsControlForceType::VelocityChange
37     Возвращает ImmediatePhysics_Shared::EForceType::AddVelocity
38   Ветка default
39     Возвращает ImmediatePhysics_Shared::EForceType::AddForce
```

<a id="sym-83048"></a>

## FPhysicsControlSetUpdates::operator +=

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlData.cpp, строка 44 · function

```
FPhysicsControlSetUpdates & FPhysicsControlSetUpdates::operator +=(const FPhysicsControlSetUpdates & Other)
```

Границы Ctags · строки 44–49

```
46 Вызывает ControlSetUpdates.Append(Other.ControlSetUpdates)
47 Вызывает ModifierSetUpdates.Append(Other.ModifierSetUpdates)
48 Возвращает *this
```

<a id="sym-83049"></a>

## FPhysicsControlAndBodyModifierCreationDatas::operator +=

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlData.cpp, строка 52 · function

```
FPhysicsControlAndBodyModifierCreationDatas & FPhysicsControlAndBodyModifierCreationDatas::operator +=(const FPhysicsControlAndBodyModifierCreationDatas & Other)
```

Границы Ctags · строки 52–58

```
55 Вызывает Controls.Append(Other.Controls)
56 Вызывает Modifiers.Append(Other.Modifiers)
57 Возвращает *this
```

<a id="sym-83050"></a>

## FPhysicsControlAndBodyModifierCreationDatas::operator ==

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlData.cpp, строка 61 · function

```
bool FPhysicsControlAndBodyModifierCreationDatas::operator ==(const FPhysicsControlAndBodyModifierCreationDatas & other) const
```

AST · строки 61–69

```
63 Если (Controls.OrderIndependentCompareEqual(other.Controls) && Modifiers.OrderIndependentCompareEqual(other.Modifiers))
66   Возвращает true
68 Возвращает false
```

<a id="sym-83051"></a>

## FPhysicsControlData::GetControlPoint

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlData.cpp, строка 72 · function

```
FVector FPhysicsControlData::GetControlPoint(const ImmediatePhysics::FActorHandle * ChildActorHandle) const
```

AST · строки 72–79

```
74 Если (bUseCustomControlPoint)
76   Возвращает CustomControlPoint
78 Возвращает ChildActorHandle->GetLocalCoMLocation()
```

<a id="sym-83052"></a>

## Interpolate

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlData.cpp, строка 82 · function

```
FPhysicsControlData Interpolate(const FPhysicsControlData & A,const FPhysicsControlData & B,const float Weight)
```

AST · строки 82–102

```
85 Объявляет — FPhysicsControlData Output;
86 Вызывает INTERPOLATE_PARAM(LinearStrength)
87 Вызывает INTERPOLATE_PARAM(LinearDampingRatio)
88 Вызывает INTERPOLATE_PARAM(LinearExtraDamping)
89 Вызывает INTERPOLATE_PARAM(AngularStrength)
90 Вызывает INTERPOLATE_PARAM(AngularDampingRatio)
91 Вызывает INTERPOLATE_PARAM(AngularExtraDamping)
92 Вызывает INTERPOLATE_PARAM(LinearTargetVelocityMultiplier)
93 Вызывает INTERPOLATE_PARAM(AngularTargetVelocityMultiplier)
94 Вызывает INTERPOLATE_PARAM(CustomControlPoint)
95 Вызывает SELECT_PARAM(bEnabled)
96 Вызывает SELECT_PARAM(bUseCustomControlPoint)
97 Вызывает SELECT_PARAM(bUseSkeletalAnimation)
98 Вызывает SELECT_PARAM(bDisableCollision)
99 Вызывает SELECT_PARAM(bOnlyControlChildObject)
100 Вызывает SELECT_PARAM(bUseAccelerationDriveMode)
101 Возвращает Output
```

<a id="sym-83053"></a>

## Interpolate

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlData.cpp, строка 105 · function

```
FPhysicsControlSparseData Interpolate(const FPhysicsControlSparseData & A,const FPhysicsControlSparseData & B,const float Weight)
```

AST · строки 105–142

```
108 Объявляет — FPhysicsControlSparseData Output;
109 Вызывает INTERPOLATE_PARAM(LinearStrength)
110 Вызывает INTERPOLATE_PARAM(LinearDampingRatio)
111 Вызывает INTERPOLATE_PARAM(LinearExtraDamping)
112 Вызывает INTERPOLATE_PARAM(AngularStrength)
113 Вызывает INTERPOLATE_PARAM(AngularDampingRatio)
114 Вызывает INTERPOLATE_PARAM(AngularExtraDamping)
115 Вызывает INTERPOLATE_PARAM(LinearTargetVelocityMultiplier)
116 Вызывает INTERPOLATE_PARAM(AngularTargetVelocityMultiplier)
117 Вызывает INTERPOLATE_PARAM(CustomControlPoint)
118 Вызывает SELECT_PARAM(bEnabled)
119 Вызывает SELECT_PARAM(bUseCustomControlPoint)
120 Вызывает SELECT_PARAM(bUseSkeletalAnimation)
121 Вызывает SELECT_PARAM(bDisableCollision)
122 Вызывает SELECT_PARAM(bOnlyControlChildObject)
123 Вызывает SELECT_PARAM(bUseAccelerationDriveMode)
125 Вызывает SET_ENABLED_PARAM(LinearStrength)
126 Вызывает SET_ENABLED_PARAM(LinearDampingRatio)
127 Вызывает SET_ENABLED_PARAM(LinearExtraDamping)
128 Вызывает SET_ENABLED_PARAM(AngularStrength)
129 Вызывает SET_ENABLED_PARAM(AngularDampingRatio)
130 Вызывает SET_ENABLED_PARAM(AngularExtraDamping)
131 Вызывает SET_ENABLED_PARAM(LinearTargetVelocityMultiplier)
132 Вызывает SET_ENABLED_PARAM(AngularTargetVelocityMultiplier)
133 Вызывает SET_ENABLED_PARAM(CustomControlPoint)
134 Вызывает SET_ENABLED_PARAM(bEnabled)
135 Вызывает SET_ENABLED_PARAM(bUseCustomControlPoint)
136 Вызывает SET_ENABLED_PARAM(bUseSkeletalAnimation)
137 Вызывает SET_ENABLED_PARAM(bDisableCollision)
138 Вызывает SET_ENABLED_PARAM(bOnlyControlChildObject)
139 Вызывает SET_ENABLED_PARAM(bUseAccelerationDriveMode)
141 Возвращает Output
```

<a id="sym-83054"></a>

## Interpolate

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlData.cpp, строка 145 · function

```
FPhysicsControlModifierData Interpolate(const FPhysicsControlModifierData & A,const FPhysicsControlModifierData & B,const float Weight)
```

AST · строки 145–157

```
148 Объявляет — FPhysicsControlModifierData Output;
149 Вызывает SELECT_PARAM(MovementType)
150 Вызывает SELECT_PARAM(CollisionType)
151 Вызывает INTERPOLATE_PARAM(GravityMultiplier)
152 Вызывает INTERPOLATE_PARAM(PhysicsBlendWeight)
153 Вызывает SELECT_PARAM(KinematicTargetSpace)
154 Вызывает SELECT_PARAM(bUpdateKinematicFromSimulation)
155 Вызывает SELECT_PARAM(bEnableCCD)
156 Возвращает Output
```

<a id="sym-83055"></a>

## Interpolate

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlData.cpp, строка 160 · function

```
FPhysicsControlModifierSparseData Interpolate(const FPhysicsControlModifierSparseData & A,const FPhysicsControlModifierSparseData & B,const float Weight)
```

AST · строки 160–180

```
163 Объявляет — FPhysicsControlModifierSparseData Output;
164 Вызывает SELECT_PARAM(MovementType)
165 Вызывает SELECT_PARAM(CollisionType)
166 Вызывает INTERPOLATE_PARAM(GravityMultiplier)
167 Вызывает INTERPOLATE_PARAM(PhysicsBlendWeight)
168 Вызывает SELECT_PARAM(KinematicTargetSpace)
169 Вызывает SELECT_PARAM(bUpdateKinematicFromSimulation)
170 Вызывает SELECT_PARAM(bEnableCCD)
172 Вызывает SET_ENABLED_PARAM(MovementType)
173 Вызывает SET_ENABLED_PARAM(CollisionType)
174 Вызывает SET_ENABLED_PARAM(GravityMultiplier)
175 Вызывает SET_ENABLED_PARAM(PhysicsBlendWeight)
176 Вызывает SET_ENABLED_PARAM(KinematicTargetSpace)
177 Вызывает SET_ENABLED_PARAM(bUpdateKinematicFromSimulation)
178 Вызывает SET_ENABLED_PARAM(bEnableCCD)
179 Возвращает Output
```

<a id="sym-83056"></a>

## FPhysicsControlData::UpdateFromSparseData

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlData.cpp, строка 183 · function

```
void FPhysicsControlData::UpdateFromSparseData(const FPhysicsControlSparseData & SparseData)
```

AST · строки 183–202

```
185 Вызывает SET_SPARSE_DATA(LinearStrength)
186 Вызывает SET_SPARSE_DATA(LinearDampingRatio)
187 Вызывает SET_SPARSE_DATA(LinearExtraDamping)
188 Вызывает SET_SPARSE_DATA(MaxForce)
189 Вызывает SET_SPARSE_DATA(AngularStrength)
190 Вызывает SET_SPARSE_DATA(AngularDampingRatio)
191 Вызывает SET_SPARSE_DATA(AngularExtraDamping)
192 Вызывает SET_SPARSE_DATA(MaxTorque)
193 Вызывает SET_SPARSE_DATA(LinearTargetVelocityMultiplier)
194 Вызывает SET_SPARSE_DATA(AngularTargetVelocityMultiplier)
195 Вызывает SET_SPARSE_DATA(CustomControlPoint)
196 Вызывает SET_SPARSE_DATA(bEnabled)
197 Вызывает SET_SPARSE_DATA(bUseCustomControlPoint)
198 Вызывает SET_SPARSE_DATA(bUseSkeletalAnimation)
199 Вызывает SET_SPARSE_DATA(bDisableCollision)
200 Вызывает SET_SPARSE_DATA(bOnlyControlChildObject)
201 Вызывает SET_SPARSE_DATA(bUseAccelerationDriveMode)
```

<a id="sym-83057"></a>

## FPhysicsControlMultiplier::UpdateFromSparseData

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlData.cpp, строка 205 · function

```
void FPhysicsControlMultiplier::UpdateFromSparseData(const FPhysicsControlSparseMultiplier & SparseData)
```

AST · строки 205–215

```
207 Вызывает SET_SPARSE_DATA(LinearStrengthMultiplier)
208 Вызывает SET_SPARSE_DATA(LinearDampingRatioMultiplier)
209 Вызывает SET_SPARSE_DATA(LinearExtraDampingMultiplier)
210 Вызывает SET_SPARSE_DATA(MaxForceMultiplier)
211 Вызывает SET_SPARSE_DATA(AngularStrengthMultiplier)
212 Вызывает SET_SPARSE_DATA(AngularDampingRatioMultiplier)
213 Вызывает SET_SPARSE_DATA(AngularExtraDampingMultiplier)
214 Вызывает SET_SPARSE_DATA(MaxTorqueMultiplier)
```

<a id="sym-83058"></a>

## FPhysicsControlModifierData::UpdateFromSparseData

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlData.cpp, строка 218 · function

```
void FPhysicsControlModifierData::UpdateFromSparseData(const FPhysicsControlModifierSparseData & SparseData)
```

AST · строки 218–227

```
220 Вызывает SET_SPARSE_DATA(MovementType)
221 Вызывает SET_SPARSE_DATA(CollisionType)
222 Вызывает SET_SPARSE_DATA(GravityMultiplier)
223 Вызывает SET_SPARSE_DATA(PhysicsBlendWeight)
224 Вызывает SET_SPARSE_DATA(KinematicTargetSpace)
225 Вызывает SET_SPARSE_DATA(bUpdateKinematicFromSimulation)
226 Вызывает SET_SPARSE_DATA(bEnableCCD)
```

<a id="sym-83059"></a>

## operator <<

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlData.cpp, строка 230 · function

```
FArchive & operator <<(FArchive & Ar,FPhysicsControlData & Data)
```

Границы Ctags · строки 230–258

```
232 Операция — Ar << Data.LinearStrength
233 Операция — Ar << Data.LinearDampingRatio
234 Операция — Ar << Data.LinearExtraDamping
235 Операция — Ar << Data.MaxForce
236 Операция — Ar << Data.AngularStrength
237 Операция — Ar << Data.AngularDampingRatio
238 Операция — Ar << Data.AngularExtraDamping
239 Операция — Ar << Data.MaxTorque
240 Операция — Ar << Data.LinearTargetVelocityMultiplier
241 Операция — Ar << Data.AngularTargetVelocityMultiplier
242 Если (Ar.CustomVer(FPhysicsControlObjectVersion::GUID) < FPhysicsControlObjectVersion::RemoveSkeletalAnimationVelocityMultiplier)
244   Объявляет — float SkeletalAnimationVelocityMultiplier = 0.0f;
245   Операция — Ar << SkeletalAnimationVelocityMultiplier
247 Операция — Ar << Data.CustomControlPoint
248 Операция — Ar << Data.bEnabled
249 Операция — Ar << Data.bUseCustomControlPoint
250 Операция — Ar << Data.bUseSkeletalAnimation
251 Операция — Ar << Data.bDisableCollision
252 Операция — Ar << Data.bOnlyControlChildObject
253 Если (Ar.CustomVer(FPhysicsControlObjectVersion::GUID) >= FPhysicsControlObjectVersion::ControlDataDriveForceMode)
255   Операция — Ar << Data.bUseAccelerationDriveMode
257 Возвращает Ar
```

<a id="sym-83060"></a>

## operator <<

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlData.cpp, строка 260 · function

```
FArchive & operator <<(FArchive & Ar,FPhysicsControlModifierData & Data)
```

Границы Ctags · строки 260–281

```
262 Операция — Ar << Data.MovementType
263 Операция — Ar << Data.CollisionType
264 Операция — Ar << Data.GravityMultiplier
265 Операция — Ar << Data.PhysicsBlendWeight
266 Если (Ar.CustomVer(FPhysicsControlObjectVersion::GUID) < FPhysicsControlObjectVersion::RemoveUseSkeletalAnimation)
268   Объявляет — bool bUseSkeletalAnimation = false;
269   Операция — Ar << bUseSkeletalAnimation
271 Иначе
273   Операция — Ar << Data.KinematicTargetSpace
275 Операция — Ar << Data.bUpdateKinematicFromSimulation
276 Если (Ar.CustomVer(FPhysicsControlObjectVersion::GUID) >= FPhysicsControlObjectVersion::EnableCCD)
278   Операция — Ar << Data.bEnableCCD
280 Возвращает Ar
```

<a id="sym-83061"></a>

## UE::PhysicsControl::ConvertStrengthToSpringParams

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlHelpers.cpp, строка 16 · function

```
void UE::PhysicsControl::ConvertStrengthToSpringParams(FVector & OutSpring,FVector & OutDamping,const FVector & InStrength,const FVector & InDampingRatio,const FVector & InExtraDamping)
```

AST · строки 16–23

```
20 Вызывает ConvertStrengthToSpringParams(OutSpring.X, OutDamping.X, InStrength.X, InDampingRatio.X, InExtraDamping.X)
21 Вызывает ConvertStrengthToSpringParams(OutSpring.Y, OutDamping.Y, InStrength.Y, InDampingRatio.Y, InExtraDamping.Y)
22 Вызывает ConvertStrengthToSpringParams(OutSpring.Z, OutDamping.Z, InStrength.Z, InDampingRatio.Z, InExtraDamping.Z)
```

<a id="sym-83062"></a>

## UE::PhysicsControl::GetLinearDriveStiffness

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlHelpers.cpp, строка 25 · function

```
double UE::PhysicsControl::GetLinearDriveStiffness(const FLinearDriveConstraint & InDrive)
```

AST · строки 25–32

```
27 Возвращает ( (InDrive.XDrive.bEnablePositionDrive ? InDrive.XDrive.Stiffness : 0.0) + (InDrive.YDrive.bEnablePositionDrive ? InDrive.YDrive.Stiffness : 0.0) + (InDrive.ZDrive.bEnablePositionDrive ? InDrive.ZDrive.Stiffness : 0.0) ) / 3.0
```

<a id="sym-83063"></a>

## UE::PhysicsControl::GetLinearDriveDamping

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlHelpers.cpp, строка 33 · function

```
double UE::PhysicsControl::GetLinearDriveDamping(const FLinearDriveConstraint & InDrive)
```

AST · строки 33–40

```
35 Возвращает ( (InDrive.XDrive.bEnableVelocityDrive ? InDrive.XDrive.Damping : 0.0) + (InDrive.YDrive.bEnableVelocityDrive ? InDrive.YDrive.Damping : 0.0) + (InDrive.ZDrive.bEnableVelocityDrive ? InDrive.ZDrive.Damping : 0.0) ) / 3.0
```

<a id="sym-83064"></a>

## UE::PhysicsControl::GetLinearDriveMaxForce

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlHelpers.cpp, строка 41 · function

```
double UE::PhysicsControl::GetLinearDriveMaxForce(const FLinearDriveConstraint & InDrive)
```

AST · строки 41–44

```
43 Возвращает FVector(InDrive.XDrive.MaxForce, InDrive.YDrive.MaxForce, InDrive.ZDrive.MaxForce).Length()
```

<a id="sym-83065"></a>

## UE::PhysicsControl::GetAngularDriveStiffness

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlHelpers.cpp, строка 46 · function

```
double UE::PhysicsControl::GetAngularDriveStiffness(const FAngularDriveConstraint & InDrive)
```

AST · строки 46–59

```
48 Если (InDrive.AngularDriveMode == EAngularDriveMode::SLERP)
50   Возвращает InDrive.SlerpDrive.bEnablePositionDrive ? InDrive.SlerpDrive.Stiffness : 0.0
52 Иначе
54   Возвращает ( (InDrive.TwistDrive.bEnablePositionDrive ? InDrive.TwistDrive.Stiffness : 0.0) + (InDrive.SwingDrive.bEnablePositionDrive ? InDrive.SwingDrive.Stiffness : 0.0) ) / 2.0
```

<a id="sym-83066"></a>

## UE::PhysicsControl::GetAngularDriveDamping

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlHelpers.cpp, строка 60 · function

```
double UE::PhysicsControl::GetAngularDriveDamping(const FAngularDriveConstraint & InDrive)
```

AST · строки 60–73

```
62 Если (InDrive.AngularDriveMode == EAngularDriveMode::SLERP)
64   Возвращает InDrive.SlerpDrive.bEnableVelocityDrive ? InDrive.SlerpDrive.Damping : 0.0
66 Иначе
68   Возвращает ( (InDrive.TwistDrive.bEnableVelocityDrive ? InDrive.TwistDrive.Damping : 0.0) + (InDrive.SwingDrive.bEnableVelocityDrive ? InDrive.SwingDrive.Damping : 0.0) ) / 2.0
```

<a id="sym-83067"></a>

## UE::PhysicsControl::GetAngularDriveMaxTorque

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlHelpers.cpp, строка 74 · function

```
double UE::PhysicsControl::GetAngularDriveMaxTorque(const FAngularDriveConstraint & InDrive)
```

AST · строки 74–84

```
76 Если (InDrive.AngularDriveMode == EAngularDriveMode::SLERP)
78   Возвращает InDrive.SlerpDrive.MaxForce
80 Иначе
82   Возвращает FVector2D(InDrive.TwistDrive.MaxForce, InDrive.SwingDrive.MaxForce).Length()
```

<a id="sym-83068"></a>

## UE::PhysicsControl::ConvertConstraintProfileToControlData

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlHelpers.cpp, строка 87 · function

```
void UE::PhysicsControl::ConvertConstraintProfileToControlData(FPhysicsControlData & OutControlData,const FConstraintProfileProperties & InProfileProperties)
```

AST · строки 87–109

```
90 Вызывает ConvertSpringToStrengthParams( OutControlData.LinearStrength, OutControlData.LinearDampingRatio, OutControlData.LinearExtraDamping, GetLinearDriveStiffness(InProfileProperties.LinearDrive), GetLinearDriveDamping(InProfileProperties.LinearDrive))
97 Записывает в OutControlData.MaxForce значение float(GetLinearDriveMaxForce(InProfileProperties.LinearDrive))
99 Вызывает ConvertSpringToStrengthParams( OutControlData.AngularStrength, OutControlData.AngularDampingRatio, OutControlData.AngularExtraDamping, GetAngularDriveStiffness(InProfileProperties.AngularDrive), GetAngularDriveDamping(InProfileProperties.AngularDrive))
106 Записывает в OutControlData.MaxTorque значение float(GetAngularDriveMaxTorque(InProfileProperties.AngularDrive))
108 Записывает в OutControlData.bEnabled значение true
```

<a id="sym-83069"></a>

## UE::PhysicsControl::GetBodyInstance

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlHelpers.cpp, строка 112 · function

```
FBodyInstance * UE::PhysicsControl::GetBodyInstance(UPrimitiveComponent * Component,const FName BoneName)
```

AST · строки 112–123

```
114 Если (USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(Component))
116   Возвращает SkeletalMeshComponent->GetBodyInstance(BoneName)
118 Если (Component)
120   Возвращает Component->GetBodyInstance()
122 Возвращает nullptr
```

<a id="sym-83070"></a>

## UE::PhysicsControl::GetPhysicalParentBone

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlHelpers.cpp, строка 126 · function

```
FName UE::PhysicsControl::GetPhysicalParentBone(USkeletalMeshComponent * SkeletalMeshComponent,FName BoneName)
```

AST · строки 126–141

```
128 Цикл с условием — while (true)
130   Объявляет — FName ParentBoneName = SkeletalMeshComponent->GetParentBone(BoneName);
131   Если (ParentBoneName.IsNone() || ParentBoneName == BoneName)
133     Возвращает FName()
135   Если (const FBodyInstance* ParentBodyInstance = GetBodyInstance(SkeletalMeshComponent, ParentBoneName))
137     Возвращает ParentBoneName
139   Записывает в BoneName значение ParentBoneName
```

<a id="sym-83071"></a>

## FPhysicsControlCharacterSetupData::operator +=

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlLimbData.cpp, строка 8 · function

```
FPhysicsControlCharacterSetupData & FPhysicsControlCharacterSetupData::operator +=(const FPhysicsControlCharacterSetupData & Other)
```

Границы Ctags · строки 8–16

```
11 Обновляет LimbSetupData операцией += с Other.LimbSetupData
12 Записывает в DefaultWorldSpaceControlData значение Other.DefaultWorldSpaceControlData
13 Записывает в DefaultParentSpaceControlData значение Other.DefaultParentSpaceControlData
14 Записывает в DefaultBodyModifierData значение Other.DefaultBodyModifierData
15 Возвращает *this
```

<a id="sym-83072"></a>

## DEFINE_LOG_CATEGORY

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlLog.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogPhysicsControl)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-83073"></a>

## FPhysicsControlModule::StartupModule

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlModule.cpp, строка 15 · function

```
void FPhysicsControlModule::StartupModule()
```

AST · строки 15–17

```
16 Пустое тело функции.
```

<a id="sym-83074"></a>

## FPhysicsControlModule::ShutdownModule

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlModule.cpp, строка 19 · function

```
void FPhysicsControlModule::ShutdownModule()
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-83075"></a>

## AddUniqueNamesToSet

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlNameRecords.cpp, строка 5 · function

```
void AddUniqueNamesToSet(TConstArrayView<FName> Names,const FName SetName,TMap<FName,TArray<FName>> & SetCollection)
```

AST · строки 5–15

```
7 Если (!SetName.IsNone())
9   Объявляет — TArray<FName>& SetElementNames = SetCollection.FindOrAdd(SetName);
10   Перебор — for (const FName Name : Names)
12     Вызывает SetElementNames.AddUnique(Name)
```

<a id="sym-83076"></a>

## FPhysicsControlNameRecords::AddControl

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlNameRecords.cpp, строка 18 · function

```
void FPhysicsControlNameRecords::AddControl(FName Name,FName SetName,bool bAddToAll)
```

AST · строки 18–28

```
20 Если (!SetName.IsNone())
22   Вызывает ControlSets.FindOrAdd(SetName).AddUnique(Name)
24 Если (bAddToAll)
26   Вызывает ControlSets.FindOrAdd(TEXT("All")).AddUnique(Name)
```

<a id="sym-83077"></a>

## FPhysicsControlNameRecords::AddControl

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlNameRecords.cpp, строка 31 · function

```
void FPhysicsControlNameRecords::AddControl(FName Name,TConstArrayView<FName> SetNames,bool bAddToAll)
```

AST · строки 31–44

```
33 Перебор — for (const FName SetName : SetNames)
35   Если (!SetName.IsNone())
37     Вызывает ControlSets.FindOrAdd(SetName).AddUnique(Name)
40 Если (bAddToAll)
42   Вызывает ControlSets.FindOrAdd(TEXT("All")).AddUnique(Name)
```

<a id="sym-83078"></a>

## FPhysicsControlNameRecords::AddControls

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlNameRecords.cpp, строка 48 · function

```
void FPhysicsControlNameRecords::AddControls(TConstArrayView<FName> ControlNames,const FName SetName,bool bAddToAll)
```

AST · строки 48–55

```
50 Вызывает AddUniqueNamesToSet(ControlNames, SetName, ControlSets)
51 Если (bAddToAll)
53   Вызывает AddUniqueNamesToSet(ControlNames, "All", ControlSets)
```

<a id="sym-83079"></a>

## FPhysicsControlNameRecords::RemoveControl

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlNameRecords.cpp, строка 58 · function

```
void FPhysicsControlNameRecords::RemoveControl(FName Name)
```

AST · строки 58–64

```
60 Перебор — for (TPair<FName, TArray<FName>>& Set : ControlSets)
62   Вызывает Set.Value.Remove(Name)
```

<a id="sym-83080"></a>

## FPhysicsControlNameRecords::GetControlNamesInSet

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlNameRecords.cpp, строка 67 · function

```
const TArray<FName> & FPhysicsControlNameRecords::GetControlNamesInSet(FName SetName) const
```

Границы Ctags · строки 67–76

```
69 Объявляет — const TArray<FName>* Names = ControlSets.Find(SetName);
70 Если (Names)
72   Возвращает *Names
74 Объявляет — static TArray<FName> FailureResult;
75 Возвращает FailureResult
```

<a id="sym-83081"></a>

## FPhysicsControlNameRecords::AddBodyModifier

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlNameRecords.cpp, строка 79 · function

```
void FPhysicsControlNameRecords::AddBodyModifier(FName Name,FName SetName,bool bAddToAll)
```

AST · строки 79–89

```
81 Если (!SetName.IsNone())
83   Вызывает BodyModifierSets.FindOrAdd(SetName).AddUnique(Name)
85 Если (bAddToAll)
87   Вызывает BodyModifierSets.FindOrAdd(TEXT("All")).AddUnique(Name)
```

<a id="sym-83082"></a>

## FPhysicsControlNameRecords::AddBodyModifier

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlNameRecords.cpp, строка 92 · function

```
void FPhysicsControlNameRecords::AddBodyModifier(FName Name,TConstArrayView<FName> SetNames,bool bAddToAll)
```

AST · строки 92–105

```
94 Перебор — for (FName SetName : SetNames)
96   Если (!SetName.IsNone())
98     Вызывает BodyModifierSets.FindOrAdd(SetName).AddUnique(Name)
101 Если (bAddToAll)
103   Вызывает BodyModifierSets.FindOrAdd(TEXT("All")).AddUnique(Name)
```

<a id="sym-83083"></a>

## FPhysicsControlNameRecords::AddBodyModifiers

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlNameRecords.cpp, строка 108 · function

```
void FPhysicsControlNameRecords::AddBodyModifiers(TConstArrayView<FName> BodyModifierNames,const FName SetName,bool bAddToAll)
```

AST · строки 108–116

```
111 Вызывает AddUniqueNamesToSet(BodyModifierNames, SetName, BodyModifierSets)
112 Если (bAddToAll)
114   Вызывает AddUniqueNamesToSet(BodyModifierNames, TEXT("All"), BodyModifierSets)
```

<a id="sym-83084"></a>

## FPhysicsControlNameRecords::RemoveBodyModifier

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlNameRecords.cpp, строка 119 · function

```
void FPhysicsControlNameRecords::RemoveBodyModifier(FName Name)
```

AST · строки 119–125

```
121 Перебор — for (TPair<FName, TArray<FName>>& Set : BodyModifierSets)
123   Вызывает Set.Value.Remove(Name)
```

<a id="sym-83085"></a>

## FPhysicsControlNameRecords::GetBodyModifierNamesInSet

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlNameRecords.cpp, строка 128 · function

```
const TArray<FName> & FPhysicsControlNameRecords::GetBodyModifierNamesInSet(FName SetName) const
```

Границы Ctags · строки 128–137

```
130 Объявляет — const TArray<FName>* Names = BodyModifierSets.Find(SetName);
131 Если (Names)
133   Возвращает *Names
135 Объявляет — static TArray<FName> FailureResult;
136 Возвращает FailureResult
```

<a id="sym-83086"></a>

## FPhysicsControlNameRecords::Reset

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlNameRecords.cpp, строка 140 · function

```
void FPhysicsControlNameRecords::Reset()
```

AST · строки 140–144

```
142 Вызывает ControlSets.Reset()
143 Вызывает BodyModifierSets.Reset()
```

<a id="sym-83087"></a>

## ExpandName

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlNameRecords.cpp, строка 147 · function

```
TArray<FName> ExpandName(const FName InName,const TMap<FName,TArray<FName>> & SetNames)
```

AST · строки 147–159

```
149 Объявляет — TArray<FName> OutputNames;
150 Если (const TArray<FName>* const FoundSet = SetNames.Find(InName))
152   Вызывает OutputNames.Append(*FoundSet)
154 Иначе
156   Вызывает OutputNames.Add(InName)
158 Возвращает OutputNames
```

<a id="sym-83088"></a>

## ExpandNames

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlNameRecords.cpp, строка 162 · function

```
TArray<FName> ExpandNames(const TArray<FName> & InNames,const TMap<FName,TArray<FName>> & SetNames)
```

AST · строки 162–170

```
164 Объявляет — TArray<FName> OutputNames;
165 Перебор — for (const FName Name : InNames)
167   Вызывает OutputNames.Append(ExpandName(Name, SetNames))
169 Возвращает OutputNames
```

<a id="sym-83089"></a>

## UE::PhysicsControl::FindParentBodyBoneName

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlOperatorNameGeneration.cpp, строка 19 · function

```
FName UE::PhysicsControl::FindParentBodyBoneName(const FName BoneName,const FReferenceSkeleton & RefSkeleton,const UPhysicsAsset * PhysicsAsset)
```

AST · строки 19–41

```
22 Объявляет — FName ParentBoneName;
24 Если (PhysicsAsset)
26   Объявляет — const int32 StartBoneIndex = RefSkeleton.FindBoneIndex(BoneName);
28   Если (StartBoneIndex != INDEX_NONE)
30     Объявляет — const int32 ParentBodyIndex = PhysicsAsset->FindParentBodyIndex(RefSkeleton, StartBoneIndex);
32     Если (PhysicsAsset->SkeletalBodySetups.IsValidIndex(ParentBodyIndex) && PhysicsAsset->SkeletalBodySetups[ParentBodyIndex])
35       Записывает в ParentBoneName значение PhysicsAsset->SkeletalBodySetups[ParentBodyIndex]->BoneName
40 Возвращает ParentBoneName
```

<a id="sym-83090"></a>

## UE::PhysicsControl::CreateAdditionalBodyModifiers

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlOperatorNameGeneration.cpp, строка 44 · function

```
void UE::PhysicsControl::CreateAdditionalBodyModifiers(const TMap<FName,FPhysicsBodyModifierCreationData> & CreationSpecifiers,FPhysicsControlNameRecords & NameRecords,TOperatorFunctorType & OperatorFunctor)
```

AST · строки 44–69

```
49 Перебор — for (TMap<FName, FPhysicsBodyModifierCreationData>::ElementType CreationPair : CreationSpecifiers)
51   Объявляет — const FName Name = CreationPair.Key;
52   Объявляет — const FPhysicsBodyModifierCreationData& Specifier = CreationPair.Value;
53   Если (Name.IsNone())
55     Вызывает UE_LOGF(LogPhysicsControl, Warning, "CreateAdditionalBodyModifiers: Failed to make body modifier for %ls", *Specifier.Modifier.BoneName.ToString())
59   Иначе
61     Вызывает UE_LOGF(LogPhysicsControl, Verbose, "Made modifier %ls for %ls", *Name.ToString(), *Specifier.Modifier.BoneName.ToString())
66     Вызывает NameRecords.AddBodyModifier(Name, Specifier.Sets)
```

<a id="sym-83091"></a>

## UE::PhysicsControl::CreateAdditionalControls

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlOperatorNameGeneration.cpp, строка 72 · function

```
void UE::PhysicsControl::CreateAdditionalControls(const TMap<FName,FPhysicsControlCreationData> & CreationSpecifiers,FPhysicsControlNameRecords & NameRecords,TOperatorFunctorType & OperatorFunctor)
```

AST · строки 72–97

```
77 Перебор — for (TMap<FName, FPhysicsControlCreationData>::ElementType CreationPair : CreationSpecifiers)
79   Объявляет — const FName Name = CreationPair.Key;
80   Объявляет — const FPhysicsControlCreationData& Specifier = CreationPair.Value;
81   Если (Name.IsNone())
83     Вызывает UE_LOGF(LogPhysicsControl, Warning, "CreateAdditionalControls: Failed to make control between %ls and %ls", *Specifier.Control.ParentBoneName.ToString(), *Specifier.Control.ChildBoneName.ToString())
87   Иначе
89     Вызывает UE_LOGF(LogPhysicsControl, Verbose, "Made control %ls between %ls and %ls", *Name.ToString(), *Specifier.Control.ParentBoneName.ToString(), *Specifier.Control.ChildBoneName.ToString())
94     Вызывает NameRecords.AddControl(Name, Specifier.Sets)
```

<a id="sym-83092"></a>

## UE::PhysicsControl::CreateControlsFromLimbBones

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlOperatorNameGeneration.cpp, строка 100 · function

```
void UE::PhysicsControl::CreateControlsFromLimbBones(const FName LimbName,const FPhysicsControlLimbBones & LimbBones,const EPhysicsControlType ControlType,const FReferenceSkeleton & RefSkeleton,const UPhysicsAsset * PhysicsAsset,const FPhysicsControlData & ControlData,FPhysicsControlNameRecords & NameRecords,TFunctor & CreateOperationLambda)
```

AST · строки 100–150

```
110 Перебор — for (const FName ChildBoneName : LimbBones.BoneNames)
112   Объявляет — FName ParentBoneName;
114   Если (ControlType == EPhysicsControlType::ParentSpace)
116     Записывает в ParentBoneName значение FindParentBodyBoneName(ChildBoneName, RefSkeleton, PhysicsAsset)
118     Если (ParentBoneName.IsNone())
122       Переходит к следующей итерации — continue;
126   Объявляет — const FName ControlName = UE::PhysicsControl::GetUniqueControlName( ParentBoneName, ChildBoneName, NameRecords.GetControlNamesInSet(TEXT("All")), TEXT(""));
128   Если (ControlName.IsNone())
130     Вызывает UE_LOGF(LogPhysicsControl, Warning, "Unable to find a suitable Control name for bones %ls and %ls", *ParentBoneName.ToString(), *ChildBoneName.ToString())
132     Завершает вызов без значения
135   Объявляет — bool result = CreateOperationLambda(ControlName, ParentBoneName, ChildBoneName, ControlData);
137   Если (result)
139     Вызывает NameRecords.AddControl(ControlName, LimbName)
140     Вызывает NameRecords.AddControl(ControlName, GetPhysicsControlTypeName(ControlType))
141     Вызывает NameRecords.AddControl(ControlName, FName( GetPhysicsControlTypeName(ControlType).ToString().Append("_").Append(LimbName.ToString())))
144   Иначе
146     Вызывает UE_LOGF(LogPhysicsControl, Warning, "Failed to create control for %ls", *ChildBoneName.ToString())
```

<a id="sym-83093"></a>

## UE::PhysicsControl::CreateBodyModifiersFromLimbBones

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlOperatorNameGeneration.cpp, строка 153 · function

```
void UE::PhysicsControl::CreateBodyModifiersFromLimbBones(const FName LimbName,const FPhysicsControlLimbBones & LimbBones,const FPhysicsControlModifierData & ModifierData,FPhysicsControlNameRecords & NameRecords,TFunctor & CreateOperationLambda)
```

AST · строки 153–183

```
160 Перебор — for (const FName BoneName : LimbBones.BoneNames)
162   Объявляет — const FName BodyModifierName = UE::PhysicsControl::GetUniqueBodyModifierName( BoneName, NameRecords.GetBodyModifierNamesInSet(TEXT("All")), TEXT(""));
164   Если (BodyModifierName.IsNone())
166     Вызывает UE_LOGF(LogPhysicsControl, Warning, "Unable to find a suitable Body Modifier name for bone %ls", *BoneName.ToString())
168     Завершает вызов без значения
171   Объявляет — bool result = CreateOperationLambda(BodyModifierName, BoneName, ModifierData);
173   Если (result)
175     Вызывает NameRecords.AddBodyModifier(BodyModifierName, LimbName)
177   Иначе
179     Вызывает UE_LOGF(LogPhysicsControl, Warning, "Failed to create body modifier %ls", *BodyModifierName.ToString())
```

<a id="sym-83094"></a>

## UE::PhysicsControl::ForEachPotentialOperator

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlOperatorNameGeneration.cpp, строка 187 · function

```
void UE::PhysicsControl::ForEachPotentialOperator(const FPhysicsControlCharacterSetupData & CharacterSetupData,const FPhysicsControlAndBodyModifierCreationDatas & AdditionalControlsAndBodyModifiers,const TMap<FName,FPhysicsControlLimbBones> AllLimbBones,const FReferenceSkeleton & RefSkeleton,const UPhysicsAsset * PhysicsAsset,FPhysicsControlNameRecords & NameRecords,TControlFunctorType & ControlFunctor,TBodyModifierFunctorType & BodyModifierFunctor)
```

AST · строки 187–223

```
197 Перебор — for (const TMap<FName, FPhysicsControlLimbBones>::ElementType& LimbBoneEntry : AllLimbBones)
199   Объявляет — const FName LimbName = LimbBoneEntry.Key;
200   Объявляет — const FPhysicsControlLimbBones& LimbBones = LimbBoneEntry.Value;
201   Если (LimbBones.bCreateWorldSpaceControls)
203     Вызывает CreateControlsFromLimbBones( LimbName, LimbBones, EPhysicsControlType::WorldSpace, RefSkeleton, PhysicsAsset, CharacterSetupData.DefaultWorldSpaceControlData, NameRecords, ControlFunctor)
207   Если (LimbBones.bCreateParentSpaceControls)
209     Вызывает CreateControlsFromLimbBones( LimbName, LimbBones, EPhysicsControlType::ParentSpace, RefSkeleton, PhysicsAsset, CharacterSetupData.DefaultParentSpaceControlData, NameRecords, ControlFunctor)
213   Если (LimbBones.bCreateBodyModifiers)
215     Вызывает CreateBodyModifiersFromLimbBones( LimbName, LimbBones, CharacterSetupData.DefaultBodyModifierData, NameRecords, BodyModifierFunctor)
221 Вызывает CreateAdditionalBodyModifiers(AdditionalControlsAndBodyModifiers.Modifiers, NameRecords, BodyModifierFunctor)
222 Вызывает CreateAdditionalControls(AdditionalControlsAndBodyModifiers.Controls, NameRecords, ControlFunctor)
```

<a id="sym-83095"></a>

## UE::PhysicsControl::CreateAdditionalSets_Implementation

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlOperatorNameGeneration.cpp, строка 228 · function

```
void UE::PhysicsControl::CreateAdditionalSets_Implementation(const FPhysicsControlSetUpdates & AdditionalSets,const TBodyModifierNameContainerType & BodyModifierNames,const TControlNameContainerType & ControlNames,FPhysicsControlNameRecords & NameRecords)
```

AST · строки 228–271

```
234 Перебор — for (const FPhysicsControlSetUpdate& Set : AdditionalSets.ControlSetUpdates)
236   Объявляет — TArray<FName> Names = ExpandNames(Set.Names, NameRecords.ControlSets);
238   Перебор — for (FName Name : Names)
240     Если (ControlNames.Contains(Name))
242       Вызывает NameRecords.AddControl(Name, Set.SetName)
244     Иначе
246       Вызывает UE_LOGF(LogPhysicsControl, Warning, "CreateAdditionalSets: Failed to find control with name %ls to add to set %ls", *Name.ToString(), *Set.SetName.ToString())
253 Перебор — for (const FPhysicsControlSetUpdate& Set : AdditionalSets.ModifierSetUpdates)
255   Объявляет — TArray<FName> Names = ExpandNames(Set.Names, NameRecords.BodyModifierSets);
257   Перебор — for (FName Name : Names)
259     Если (BodyModifierNames.Contains(Name))
261       Вызывает NameRecords.AddBodyModifier(Name, Set.SetName)
263     Иначе
265       Вызывает UE_LOGF(LogPhysicsControl, Warning, "CreateAdditionalSets: Failed to find body modifier with name %ls to add to set %ls", *Name.ToString(), *Set.SetName.ToString())
```

<a id="sym-83096"></a>

## UE::PhysicsControl::GetLimbBones

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlOperatorNameGeneration.cpp, строка 275 · function

```
TMap<FName,FPhysicsControlLimbBones> UE::PhysicsControl::GetLimbBones(const TArray<FPhysicsControlLimbSetupData> & LimbSetupDatas,const FReferenceSkeleton & RefSkeleton,const UPhysicsAsset * PhysicsAsset)
```

AST · строки 275–327

```
280 Объявляет — TMap<FName, FPhysicsControlLimbBones> Result;
282 Если (!PhysicsAsset)
284   Вызывает UE_LOGF(LogPhysicsControl, Warning, "Physics asset missing")
285   Возвращает Result
288 Объявляет — TSet<FName> AllBones;
290 Перебор — for (const FPhysicsControlLimbSetupData& LimbSetup : LimbSetupDatas)
292   Объявляет — FPhysicsControlLimbBones& LimbBones = Result.Add(LimbSetup.LimbName);
294   Записывает в LimbBones.bFirstBoneIsAdditional значение false
295   Записывает в LimbBones.bCreateWorldSpaceControls значение LimbSetup.bCreateWorldSpaceControls
296   Записывает в LimbBones.bCreateParentSpaceControls значение LimbSetup.bCreateParentSpaceControls
297   Записывает в LimbBones.bCreateBodyModifiers значение LimbSetup.bCreateBodyModifiers
299   Если (LimbSetup.bIncludeParentBone)
301     Объявляет — const FName ParentBoneName = FindParentBodyBoneName(LimbSetup.StartBone, RefSkeleton, PhysicsAsset);
303     Если (!ParentBoneName.IsNone())
305       Вызывает LimbBones.BoneNames.Add(ParentBoneName)
306       Вызывает AllBones.Add(ParentBoneName)
307       Записывает в LimbBones.bFirstBoneIsAdditional значение true
311   Объявляет — TArray<int32> ChildBodyIndices;
312   Вызывает PhysicsAsset->GetBodyIndicesBelow(ChildBodyIndices, LimbSetup.StartBone, RefSkeleton)
314   Перебор — for (int32 ChildBodyIndex : ChildBodyIndices)
316     Объявляет — const FName BoneName = PhysicsAsset->SkeletalBodySetups[ChildBodyIndex]->BoneName;
318     Если (!AllBones.Find(BoneName))
320       Вызывает LimbBones.BoneNames.Add(BoneName)
321       Вызывает AllBones.Add(BoneName)
326 Возвращает Result
```

<a id="sym-83097"></a>

## UE::PhysicsControl::CollectOperatorNames

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlOperatorNameGeneration.cpp, строка 330 · function

```
void UE::PhysicsControl::CollectOperatorNames(const FPhysicsControlCharacterSetupData & CharacterSetupData,const FPhysicsControlAndBodyModifierCreationDatas & AdditionalControlsAndBodyModifiers,const TMap<FName,FPhysicsControlLimbBones> AllLimbBones,const FReferenceSkeleton & RefSkeleton,const UPhysicsAsset * PhysicsAsset,TSet<FName> & BodyModifierNames,TSet<FName> & ControlNames,FPhysicsControlNameRecords & NameRecords)
```

AST · строки 330–357

```
340 Объявляет — auto CollectControlName = [&ControlNames]( const FName ControlName, const FName ParentBoneName, const FName ChildBoneName, const FPhysicsControlData& Data) -> bool { ControlNames.Add(ControlName); return true; };
347 Объявляет — auto CollectBodyModifierName = [&BodyModifierNames]( const FName BodyModifierName, const FName BoneName, const FPhysicsControlModifierData& Data) -> bool { BodyModifierNames.Add(BodyModifierName); return true; };
354 Вызывает ForEachPotentialOperator( CharacterSetupData, AdditionalControlsAndBodyModifiers, AllLimbBones, RefSkeleton, PhysicsAsset, NameRecords, CollectControlName, CollectBodyModifierName)
```

<a id="sym-83098"></a>

## UE::PhysicsControl::CollectOperatorNames::__anon413f32a30102

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlOperatorNameGeneration.cpp, строка 343 · function

```
bool UE::PhysicsControl::CollectOperatorNames::__anon413f32a30102( const FName ControlName, const FName ParentBoneName, const FName ChildBoneName, const FPhysicsControlData& Data)
```

Лямбда AST · строки 343–346

```
340 Захват лямбды — [&ControlNames]
344 Вызывает ControlNames.Add(ControlName)
345 Возвращает true
```

<a id="sym-83099"></a>

## UE::PhysicsControl::CollectOperatorNames::__anon413f32a30202

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlOperatorNameGeneration.cpp, строка 349 · function

```
bool UE::PhysicsControl::CollectOperatorNames::__anon413f32a30202( const FName BodyModifierName, const FName BoneName, const FPhysicsControlModifierData& Data)
```

Лямбда AST · строки 349–352

```
347 Захват лямбды — [&BodyModifierNames]
350 Вызывает BodyModifierNames.Add(BodyModifierName)
351 Возвращает true
```

<a id="sym-83100"></a>

## UE::PhysicsControl::CreateOperatorsForNode

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlOperatorNameGeneration.cpp, строка 360 · function

```
void UE::PhysicsControl::CreateOperatorsForNode(FAnimNode_RigidBodyWithControl * Node,const FPhysicsControlCharacterSetupData & CharacterSetupData,const FPhysicsControlAndBodyModifierCreationDatas & AdditionalControlsAndBodyModifiers,const TMap<FName,FPhysicsControlLimbBones> AllLimbBones,const FReferenceSkeleton & RefSkeleton,const UPhysicsAsset * PhysicsAsset,FPhysicsControlNameRecords & NameRecords)
```

AST · строки 360–384

```
369 Объявляет — auto CreateControl = [Node]( const FName ControlName, const FName ParentBoneName, const FName ChildBoneName, const FPhysicsControlData& Data) -> bool { return Node->CreateNamedControl(ControlName, ParentBoneName, ChildBoneName, Data); };
375 Объявляет — auto CreateBodyModifier = [Node]( const FName BodyModifierName, const FName BoneName, const FPhysicsControlModifierData& Data) -> bool { return Node->CreateNamedBodyModifier(BodyModifierName, BoneName, Data); };
381 Вызывает ForEachPotentialOperator( CharacterSetupData, AdditionalControlsAndBodyModifiers, AllLimbBones, RefSkeleton, PhysicsAsset, NameRecords, CreateControl, CreateBodyModifier)
```

<a id="sym-83101"></a>

## UE::PhysicsControl::CreateOperatorsForNode::__anon413f32a30302

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlOperatorNameGeneration.cpp, строка 372 · function

```
bool UE::PhysicsControl::CreateOperatorsForNode::__anon413f32a30302( const FName ControlName, const FName ParentBoneName, const FName ChildBoneName, const FPhysicsControlData& Data)
```

Лямбда AST · строки 372–374

```
369 Захват лямбды — [Node]
373 Возвращает Node->CreateNamedControl(ControlName, ParentBoneName, ChildBoneName, Data)
```

<a id="sym-83102"></a>

## UE::PhysicsControl::CreateOperatorsForNode::__anon413f32a30402

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlOperatorNameGeneration.cpp, строка 377 · function

```
bool UE::PhysicsControl::CreateOperatorsForNode::__anon413f32a30402( const FName BodyModifierName, const FName BoneName, const FPhysicsControlModifierData& Data)
```

Лямбда AST · строки 377–379

```
375 Захват лямбды — [Node]
378 Возвращает Node->CreateNamedBodyModifier(BodyModifierName, BoneName, Data)
```

<a id="sym-83103"></a>

## UE::PhysicsControl::CreateAdditionalSets

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlOperatorNameGeneration.cpp, строка 387 · function

```
void UE::PhysicsControl::CreateAdditionalSets(const FPhysicsControlSetUpdates & AdditionalSets,const TSet<FName> & BodyModifierNames,const TSet<FName> & ControlNames,FPhysicsControlNameRecords & NameRecords)
```

Передаёт управление CreateAdditionalSets_Implementation с аргументами AdditionalSets, BodyModifierNames, ControlNames, NameRecords. Сам вызов записан как отдельная инструкция.

AST · строки 387–394

```
393 Вызывает CreateAdditionalSets_Implementation(AdditionalSets, BodyModifierNames, ControlNames, NameRecords)
```

<a id="sym-83104"></a>

## UE::PhysicsControl::CreateAdditionalSets

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlOperatorNameGeneration.cpp, строка 397 · function

```
void UE::PhysicsControl::CreateAdditionalSets(const FPhysicsControlSetUpdates & AdditionalSets,const TMap<FName,FRigidBodyModifierRecord> & BodyModifierRecords,const TMap<FName,FRigidBodyControlRecord> & Controls,FPhysicsControlNameRecords & NameRecords)
```

Передаёт управление CreateAdditionalSets_Implementation с аргументами AdditionalSets, BodyModifierRecords, Controls, NameRecords. Сам вызов записан как отдельная инструкция.

AST · строки 397–404

```
403 Вызывает CreateAdditionalSets_Implementation(AdditionalSets, BodyModifierRecords, Controls, NameRecords)
```

<a id="sym-83105"></a>

## UE::PhysicsControl::CreateAdditionalSets

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlOperatorNameGeneration.cpp, строка 407 · function

```
void UE::PhysicsControl::CreateAdditionalSets(const FPhysicsControlSetUpdates & AdditionalSets,const TMap<FName,FPhysicsBodyModifierRecord> & BodyModifierRecords,const TMap<FName,FPhysicsControlRecord> & Controls,FPhysicsControlNameRecords & NameRecords)
```

Передаёт управление CreateAdditionalSets_Implementation с аргументами AdditionalSets, BodyModifierRecords, Controls, NameRecords. Сам вызов записан как отдельная инструкция.

AST · строки 407–414

```
413 Вызывает CreateAdditionalSets_Implementation(AdditionalSets, BodyModifierRecords, Controls, NameRecords)
```

<a id="sym-83106"></a>

## UE::PhysicsControl::DetectTeleport

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlPoseData.cpp, строка 12 · function

```
bool UE::PhysicsControl::DetectTeleport(const FVector & OldPosition,const FQuat & OldOrientation,const FVector & NewPosition,const FQuat & NewOrientation,float DistanceThreshold,float RotationThreshold)
```

AST · строки 12–34

```
17 Если (DistanceThreshold > 0)
19   Объявляет — const double Distance = FVector::Distance(OldPosition, NewPosition);
20   Если (Distance > DistanceThreshold)
22     Возвращает true
25 Если (RotationThreshold > 0)
27   Объявляет — const double Radians = OldOrientation.AngularDistance(NewOrientation);
28   Если (FMath::RadiansToDegrees(Radians) > RotationThreshold)
30     Возвращает true
33 Возвращает false
```

<a id="sym-83107"></a>

## UE::PhysicsControl::DetectTeleport

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlPoseData.cpp, строка 37 · function

```
bool UE::PhysicsControl::DetectTeleport(const FTransform & OldTM,const FTransform & NewTM,float DistanceThreshold,float RotationThreshold)
```

AST · строки 37–42

```
40 Возвращает DetectTeleport(OldTM.GetTranslation(), OldTM.GetRotation(), NewTM.GetTranslation(), NewTM.GetRotation(), DistanceThreshold, RotationThreshold)
```

<a id="sym-83108"></a>

## UE::PhysicsControl::FPhysicsControlPoseData::Update

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlPoseData.cpp, строка 45 · function

```
void UE::PhysicsControl::FPhysicsControlPoseData::Update(USkeletalMeshComponent * SkeletalMesh,const float Dt,const float TeleportDistanceThreshold,const float TeleportRotationThreshold)
```

AST · строки 45–77

```
51 Записывает в DeltaTime значение Dt
52 Объявляет — const FTransform SkeletalMeshComponentTM = SkeletalMesh->GetComponentTransform();
53 Объявляет — const TArray<FTransform>& TMs = SkeletalMesh->GetEditableComponentSpaceTransforms();
54 Объявляет — const int32 NumTMs = TMs.Num();
55 Если (NumTMs == BoneDatas.Num())
57   Цикл — for (int32 Index = 0; Index != NumTMs; ++Index)
59     Записывает в BoneDatas[Index].PreviousTM значение BoneDatas[Index].CurrentTM
60     Объявляет — FTransform TM = TMs[Index] * SkeletalMeshComponentTM;
61     Записывает в BoneDatas[Index].CurrentTM значение TM
63   Записывает в bHasJustTeleported значение DetectTeleport( ComponentTM, SkeletalMeshComponentTM, TeleportDistanceThreshold, TeleportRotationThreshold)
66 Иначе
68   Вызывает BoneDatas.Empty(NumTMs)
69   Перебор — for (const FTransform& BoneTM : TMs)
71     Объявляет — FTransform TM = BoneTM * SkeletalMeshComponentTM;
72     Вызывает BoneDatas.Emplace(TM, TM)
74   Записывает в bHasJustTeleported значение true
76 Записывает в ComponentTM значение SkeletalMeshComponentTM
```

<a id="sym-83109"></a>

## UE::PhysicsControl::FBoneData::CalculateLinearVelocity

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlPoseData.cpp, строка 80 · function

```
FVector UE::PhysicsControl::FBoneData::CalculateLinearVelocity(float Dt) const
```

AST · строки 80–88

```
82 Если (Dt <= 0)
84   Возвращает FVector::ZeroVector
87 Возвращает (CurrentTM.GetTranslation() - PreviousTM.GetTranslation()) / Dt
```

<a id="sym-83110"></a>

## UE::PhysicsControl::FBoneData::CalculateAngularVelocity

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlPoseData.cpp, строка 91 · function

```
FVector UE::PhysicsControl::FBoneData::CalculateAngularVelocity(float Dt) const
```

AST · строки 91–101

```
93 Если (Dt <= 0)
95   Возвращает FVector::ZeroVector
99 Объявляет — const FQuat DeltaQ = (CurrentTM.GetRotation() * PreviousTM.GetRotation().Inverse()).GetShortestArcWith(FQuat::Identity);
100 Возвращает DeltaQ.ToRotationVector() / Dt
```

<a id="sym-83111"></a>

## FPhysicsControlRecord::ResetConstraint

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlRecord.cpp, строка 12 · function

```
void FPhysicsControlRecord::ResetConstraint()
```

AST · строки 12–19

```
14 Если (ConstraintInstance.IsValid())
16   Вызывает ConstraintInstance->TermConstraint()
18 Вызывает ConstraintInstance.Reset()
```

<a id="sym-83112"></a>

## FPhysicsControlRecord::GetControlPoint

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlRecord.cpp, строка 22 · function

```
FVector FPhysicsControlRecord::GetControlPoint() const
```

AST · строки 22–33

```
24 Если (PhysicsControl.ControlData.bUseCustomControlPoint)
26   Возвращает PhysicsControl.ControlData.CustomControlPoint
29 Объявляет — const FBodyInstance* ChildBodyInstance = UE::PhysicsControl::GetBodyInstance( ChildComponent.Get(), PhysicsControl.ChildBoneName);
32 Возвращает ChildBodyInstance ? ChildBodyInstance->GetMassSpaceLocal().GetTranslation() : FVector::ZeroVector
```

<a id="sym-83113"></a>

## FPhysicsControlRecord::InitConstraint

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlRecord.cpp, строка 36 · function

```
bool FPhysicsControlRecord::InitConstraint(UObject * ConstraintDebugOwner,FName ControlName,bool bWarnAboutInvalidNames)
```

AST · строки 36–117

```
39 Если (!ConstraintInstance.IsValid())
41   Записывает в ConstraintInstance значение MakeShared<FConstraintInstance>()
43 Вызывает check(ConstraintInstance.IsValid())
45 Объявляет — FBodyInstance* ParentBody = UE::PhysicsControl::GetBodyInstance( ParentComponent.Get(), PhysicsControl.ParentBoneName);
47 Объявляет — FBodyInstance* ChildBody = UE::PhysicsControl::GetBodyInstance( ChildComponent.Get(), PhysicsControl.ChildBoneName);
50 Если (ParentComponent.IsValid() && !PhysicsControl.ParentBoneName.IsNone() && !ParentBody)
52   Если (bWarnAboutInvalidNames)
54     Вызывает UE_LOGF(LogPhysicsControl, Warning, "Failed to find expected parent body %ls when making constraint for control %ls", *PhysicsControl.ParentBoneName.ToString(), *ControlName.ToString())
59   Возвращает false
61 Если (ChildComponent.IsValid() && !PhysicsControl.ChildBoneName.IsNone() && !ChildBody)
63   Если (bWarnAboutInvalidNames)
65     Вызывает UE_LOGF(LogPhysicsControl, Warning, "Failed to find expected child body %ls when making constraint for control %ls", *PhysicsControl.ChildBoneName.ToString(), *ControlName.ToString())
70   Возвращает false
73 Вызывает ConstraintInstance->InitConstraint(ChildBody, ParentBody, 1.0f, ConstraintDebugOwner)
74 Вызывает ConstraintInstance->SetDisableCollision(PhysicsControl.ControlData.bDisableCollision)
76 Вызывает ConstraintInstance->SetLinearXMotion(ELinearConstraintMotion::LCM_Free)
77 Вызывает ConstraintInstance->SetLinearYMotion(ELinearConstraintMotion::LCM_Free)
78 Вызывает ConstraintInstance->SetLinearZMotion(ELinearConstraintMotion::LCM_Free)
79 Вызывает ConstraintInstance->SetAngularSwing1Motion(EAngularConstraintMotion::ACM_Free)
80 Вызывает ConstraintInstance->SetAngularSwing2Motion(EAngularConstraintMotion::ACM_Free)
81 Вызывает ConstraintInstance->SetAngularTwistMotion(EAngularConstraintMotion::ACM_Free)
82 Вызывает ConstraintInstance->SetAngularDriveMode(EAngularDriveMode::SLERP)
84 Вызывает ConstraintInstance->SetOrientationDriveSLERP(true)
85 Вызывает ConstraintInstance->SetAngularVelocityDriveSLERP(true)
86 Вызывает ConstraintInstance->SetLinearPositionDrive(true, true, true)
87 Вызывает ConstraintInstance->SetLinearVelocityDrive(true, true, true)
89 Вызывает UpdateConstraintControlPoint()
92 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_PhysicsControl_InitJointConstraint)
97 Записывает в JointConstraintIndex значение INDEX_NONE
98 Записывает в JointConstraintPhysAsset значение nullptr
99 Если (USkeletalMeshComponent* ChildSKM = Cast<USkeletalMeshComponent>(ChildComponent.Get()))
104   Объявляет — USkeletalMeshComponent* ParentSKM = Cast<USkeletalMeshComponent>(ParentComponent.Get());
105   Если (ParentSKM == nullptr || ParentSKM == ChildSKM)
107     Если (UPhysicsAsset* PhysAsset = ChildSKM->GetPhysicsAsset())
109       Записывает в JointConstraintIndex значение PhysAsset->FindConstraintIndex(PhysicsControl.ChildBoneName, PhysicsControl.ParentBoneName)
110       Записывает в JointConstraintPhysAsset значение PhysAsset
116 Возвращает true
```

<a id="sym-83114"></a>

## FPhysicsControlRecord::RefreshJointConstraintIndex

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlRecord.cpp, строка 120 · function

```
bool FPhysicsControlRecord::RefreshJointConstraintIndex(USkeletalMeshComponent * ChildSKM,UPhysicsAsset * PhysAsset)
```

AST · строки 120–138

```
123 Если (PhysAsset != JointConstraintPhysAsset.Get())
129   Объявляет — USkeletalMeshComponent* ParentSKM = Cast<USkeletalMeshComponent>(ParentComponent.Get());
130   Записывает в JointConstraintIndex значение (ParentSKM == nullptr || ParentSKM == ChildSKM) ? PhysAsset->FindConstraintIndex( PhysicsControl.ChildBoneName, PhysicsControl.ParentBoneName) : INDEX_NONE
135   Записывает в JointConstraintPhysAsset значение PhysAsset
137 Возвращает JointConstraintIndex != INDEX_NONE
```

<a id="sym-83115"></a>

## FPhysicsControlRecord::UpdateConstraintControlPoint

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlRecord.cpp, строка 143 · function

```
void FPhysicsControlRecord::UpdateConstraintControlPoint()
```

AST · строки 143–152

```
145 Если (ConstraintInstance.IsValid())
148   Объявляет — FTransform Frame1 = ConstraintInstance->GetRefFrame(EConstraintFrame::Frame1);
149   Вызывает Frame1.SetTranslation(GetControlPoint())
150   Вызывает ConstraintInstance->SetRefFrame(EConstraintFrame::Frame1, Frame1)
```

<a id="sym-83116"></a>

## FPhysicsControlRecord::ResetControlPoint

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/PhysicsControlRecord.cpp, строка 155 · function

```
void FPhysicsControlRecord::ResetControlPoint()
```

AST · строки 155–159

```
157 Записывает в PhysicsControl.ControlData.bUseCustomControlPoint значение false
158 Вызывает UpdateConstraintControlPoint()
```

<a id="sym-83117"></a>

## FRigidBodyControlRecord::FRigidBodyControlRecord

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/RigidBodyControlData.cpp, строка 9 · function

```
FRigidBodyControlRecord::FRigidBodyControlRecord(const FPhysicsControl & InControl,ImmediatePhysics::FJointHandle * InJointHandle)
```

AST · строки 9–17

```
11 Инициализирует — : Control(InControl) , ControlData(Control.ControlData) , ChildBodyIndex(-1) , ParentBodyIndex(-1) , JointHandle(InJointHandle)
16 Пустое тело функции.
```

<a id="sym-83118"></a>

## FRigidBodyControlRecord::ResetCurrent

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/RigidBodyControlData.cpp, строка 20 · function

```
void FRigidBodyControlRecord::ResetCurrent(bool bResetTarget)
```

AST · строки 20–29

```
22 Записывает в ControlData значение Control.ControlData
23 Записывает в ControlMultiplier значение Control.ControlMultiplier
25 Если (bResetTarget)
27   Записывает в ControlTarget значение FRigidBodyControlTarget()
```

<a id="sym-83119"></a>

## FRigidBodyControlRecord::GetControlPoint

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/RigidBodyControlData.cpp, строка 32 · function

```
FVector FRigidBodyControlRecord::GetControlPoint(const ImmediatePhysics::FActorHandle * ChildActorHandle) const
```

AST · строки 32–39

```
34 Если (ControlData.bUseCustomControlPoint)
36   Возвращает ControlData.CustomControlPoint
38 Возвращает ChildActorHandle->GetLocalCoMLocation()
```

<a id="sym-83120"></a>

## FRigidBodyModifierRecord::FRigidBodyModifierRecord

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/RigidBodyControlData.cpp, строка 42 · function

```
FRigidBodyModifierRecord::FRigidBodyModifierRecord(const FPhysicsBodyModifier & InModifier,ImmediatePhysics::FActorHandle * InActorHandle)
```

AST · строки 42–48

```
44 Инициализирует — : Modifier(InModifier) , ModifierData(Modifier.ModifierData) , ActorHandle(InActorHandle)
47 Пустое тело функции.
```

<a id="sym-83121"></a>

## FRigidBodyModifierRecord::ResetCurrent

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/RigidBodyControlData.cpp, строка 51 · function

```
void FRigidBodyModifierRecord::ResetCurrent()
```

Выполняет присваивание ModifierData из Modifier.ModifierData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 51–54

```
53 Записывает в ModifierData значение Modifier.ModifierData
```

<a id="sym-83122"></a>

## UE::PhysicsControl::FRigidBodyPoseData::Update

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/RigidBodyPoseData.cpp, строка 13 · function

```
void UE::PhysicsControl::FRigidBodyPoseData::Update(FComponentSpacePoseContext & ComponentSpacePoseContext,const TArray<FOutputBoneData> & OutputBoneData,const ESimulationSpace SimulationSpace,const FBoneReference & BaseBoneRef,const FGraphTraversalCounter & InUpdateCounter)
```

AST · строки 13–52

```
20 Записывает в ExpectedUpdateCounter значение UpdateCounter
21 Вызывает ExpectedUpdateCounter.Increment()
22 Записывает в UpdateCounter значение InUpdateCounter
24 Объявляет — const FTransform CompWorldSpaceTM = ComponentSpacePoseContext.AnimInstanceProxy->GetComponentTransform();
25 Объявляет — const FBoneContainer& BoneContainer = ComponentSpacePoseContext.Pose.GetPose().GetBoneContainer();
26 Объявляет — const FTransform BaseBoneTM = ComponentSpacePoseContext.Pose.GetComponentSpaceTransform( BaseBoneRef.GetCompactPoseIndex(BoneContainer));
29 Перебор — for (const FOutputBoneData& OutputData : OutputBoneData)
35   Объявляет — const int32 BodyIndex = OutputData.BodyIndex;
36   Если (BodyIndex >= 0)
38     Если (BodyIndex >= BoneTMs.Num())
43       Вызывает BoneTMs.SetNumUninitialized(BodyIndex + 1)
45     Объявляет — const FTransform& ComponentSpaceTM = ComponentSpacePoseContext.Pose.GetComponentSpaceTransform(OutputData.CompactPoseBoneIndex);
47     Объявляет — const FTransform BodyTM = ConvertCSTransformToSimSpace( SimulationSpace, ComponentSpaceTM, CompWorldSpaceTM, BaseBoneTM);
49     Записывает в BoneTMs[BodyIndex] значение BodyTM
```

<a id="sym-83123"></a>

## SetPhysicsJointEnabled

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/RigidBodyWithControl.cpp, строка 40 · function

```
void SetPhysicsJointEnabled(ImmediatePhysics::FJointHandle & JointHandle,const bool bIsEnabled)
```

AST · строки 40–56

```
42 Если (ImmediatePhysics::FJointHandle::FChaosConstraintHandle* ConstraintHandle = JointHandle.GetConstraint())
44   Вызывает ConstraintHandle->SetConstraintEnabled(bIsEnabled)
46   Если (!bIsEnabled)
51     Вызывает ConstraintHandle->SetDriveParams( Chaos::FVec3::ZeroVector, Chaos::FVec3::ZeroVector, Chaos::FVec3::ZeroVector, Chaos::FVec3::ZeroVector, Chaos::FVec3::ZeroVector, Chaos::FVec3::ZeroVector)
```

<a id="sym-83124"></a>

## SetRecordParameters

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/RigidBodyWithControl.cpp, строка 59 · function

```
void SetRecordParameters(const FName Name,const FPhysicsControlModifierSparseData & Data,TMap<FName,FRigidBodyModifierRecord> & Records)
```

AST · строки 59–71

```
62 Если (FRigidBodyModifierRecord* const RecordSearchResult = Records.Find(Name))
64   Вызывает RecordSearchResult->ModifierData.UpdateFromSparseData(Data)
66 Иначе
68   Вызывает UE_LOGF(LogPhysicsControl, Warning, "SetRecordParameters: Failed to find modifier with name %ls", *Name.ToString())
```

<a id="sym-83125"></a>

## SetRecordParameters

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/RigidBodyWithControl.cpp, строка 74 · function

```
void SetRecordParameters(const FName Name,const FPhysicsControlSparseData & Data,TMap<FName,FRigidBodyControlRecord> & Records)
```

AST · строки 74–86

```
77 Если (FRigidBodyControlRecord* const RecordSearchResult = Records.Find(Name))
79   Вызывает RecordSearchResult->ControlData.UpdateFromSparseData(Data)
81 Иначе
83   Вызывает UE_LOGF(LogPhysicsControl, Warning, "SetRecordParameters: Failed to find control with name %ls", *Name.ToString())
```

<a id="sym-83126"></a>

## SetRecordParameters

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/RigidBodyWithControl.cpp, строка 89 · function

```
void SetRecordParameters(const FName Name,const FPhysicsControlSparseMultiplier & Data,TMap<FName,FRigidBodyControlRecord> & Records)
```

AST · строки 89–101

```
92 Если (FRigidBodyControlRecord* const RecordSearchResult = Records.Find(Name))
94   Вызывает RecordSearchResult->ControlMultiplier.UpdateFromSparseData(Data)
96 Иначе
98   Вызывает UE_LOGF(LogPhysicsControl, Warning, "SetRecordParameters: Failed to find control with name %ls", *Name.ToString())
```

<a id="sym-83127"></a>

## ApplyControlAndModifierParametersToRecords

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/RigidBodyWithControl.cpp, строка 104 · function

```
void ApplyControlAndModifierParametersToRecords(TMap<FName,TRecord> & Records,const TArray<TParameters> & AllParameters,const TMap<FName,TArray<FName>> & Sets)
```

AST · строки 104–125

```
107 Перебор — for (const TParameters& Parameters : AllParameters)
110   Объявляет — const TArray<FName>* const SetSearchResult = Sets.Find(Parameters.Name);
112   Если (SetSearchResult)
114     Перебор — for (const FName& Name : *SetSearchResult)
116       Вызывает SetRecordParameters(Name, Parameters.Data, Records)
119   Иначе
122     Вызывает SetRecordParameters(Parameters.Name, Parameters.Data, Records)
```

<a id="sym-83128"></a>

## MapConstraintsBehaviorTypeToString

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/RigidBodyWithControl.cpp, строка 128 · function

```
FName MapConstraintsBehaviorTypeToString(const MapConstraintsBehaviorType InType)
```

AST · строки 128–134

```
130 Если (InType == MapConstraintsBehaviorType::AuthoredSkeleton)
130   Возвращает FName("AuthoredSkeleton")
131 Если (InType == MapConstraintsBehaviorType::DefaultTransform)
131   Возвращает FName("DefaultTransform")
133 Возвращает FName("None")
```

<a id="sym-83129"></a>

## UpdateBodyFromModifierData

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/RigidBodyWithControl.cpp, строка 137 · function

```
void UpdateBodyFromModifierData(ImmediatePhysics::FActorHandle & ActorHandle,ImmediatePhysics::FSimulation & PhysicsSimulation,const FPhysicsControlModifierData & ModifierData,const FVector & SimSpaceGravity)
```

AST · строки 137–171

```
143 Если (ModifierData.MovementType != EPhysicsMovementType::Default)
146   Вызывает PhysicsSimulation.SetIsKinematic( &ActorHandle, ModifierData.MovementType != EPhysicsMovementType::Simulated)
151 Вызывает ActorHandle.SetCCDEnabled(ModifierData.bEnableCCD)
157 Объявляет — const float GravityMultiplier = ModifierData.GravityMultiplier;
158 Если (GravityMultiplier != 1 && ActorHandle.IsGravityEnabled())
160   Объявляет — const float Mass = (float)ActorHandle.GetMass();
161   Объявляет — const FVector AntiGravityForce = SimSpaceGravity * (Mass * (GravityMultiplier - 1.0f));
162   Вызывает ActorHandle.AddForce(AntiGravityForce)
166 Вызывает PhysicsSimulation.SetHasCollision( &ActorHandle, CollisionEnabledHasPhysics(ModifierData.CollisionType))
170 Вызывает ActorHandle.SetUpdateKinematicFromSimulation(ModifierData.bUpdateKinematicFromSimulation)
```

<a id="sym-83130"></a>

## CreatePhysicsJoint

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/RigidBodyWithControl.cpp, строка 174 · function

```
ImmediatePhysics::FJointHandle * CreatePhysicsJoint(ImmediatePhysics::FSimulation & Simulation,ImmediatePhysics::FActorHandle & ChildActorHandle,ImmediatePhysics::FActorHandle & ParentActorHandle)
```

AST · строки 174–222

```
179 Объявляет — ImmediatePhysics::FJointHandle* JointHandle = nullptr;
181 Объявляет — Chaos::FPBDJointSettings Settings;
183 Записывает в Settings.LinearMotionTypes значение { Chaos::EJointMotionType::Free, Chaos::EJointMotionType::Free, Chaos::EJointMotionType::Free }
185 Записывает в Settings.AngularMotionTypes значение { Chaos::EJointMotionType::Free, Chaos::EJointMotionType::Free, Chaos::EJointMotionType::Free }
188 Записывает в Settings.bLinearPositionDriveEnabled значение { true, true, true }
189 Записывает в Settings.bLinearVelocityDriveEnabled значение { true, true, true }
190 Записывает в Settings.LinearDriveForceMode значение Chaos::EJointForceMode::Acceleration
192 Записывает в Settings.bAngularSLerpPositionDriveEnabled значение true
193 Записывает в Settings.bAngularSLerpVelocityDriveEnabled значение true
195 Записывает в Settings.bAngularTwistPositionDriveEnabled значение false
196 Записывает в Settings.bAngularTwistVelocityDriveEnabled значение false
197 Записывает в Settings.bAngularSwingPositionDriveEnabled значение false
198 Записывает в Settings.bAngularSwingVelocityDriveEnabled значение false
199 Записывает в Settings.AngularDriveForceMode значение Chaos::EJointForceMode::Acceleration
202 Записывает в Settings.bMassConditioningEnabled значение false
204 Записывает в Settings.bUseLinearSolver значение true
208 Записывает в Settings.bCollisionEnabled значение true
210 Объявляет — FVector ChildCoMPositionOffset = ChildActorHandle.GetLocalCoMTransform().GetLocation();
211 Вызывает Settings.ConnectorTransforms[ConstraintChildIndex].SetLocation(ChildCoMPositionOffset)
213 Вызывает Settings.Sanitize()
214 Записывает в JointHandle значение Simulation.CreateJoint(ImmediatePhysics::FJointSetup(Settings, &ChildActorHandle, &ParentActorHandle))
216 Если (JointHandle)
218   Вызывает SetPhysicsJointEnabled(*JointHandle, false)
221 Возвращает JointHandle
```

<a id="sym-83131"></a>

## FAnimNode_RigidBodyWithControl::GetBodyTransform

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/RigidBodyWithControl.cpp, строка 225 · function

```
const FTransform FAnimNode_RigidBodyWithControl::GetBodyTransform(const int32 BodyIndex) const
```

AST · строки 225–232

```
227 Если (Bodies.IsValidIndex(BodyIndex))
229   Возвращает Bodies[BodyIndex]->GetWorldTransform()
231 Возвращает FTransform::Identity
```

<a id="sym-83132"></a>

## FAnimNode_RigidBodyWithControl::CreateWorldSpaceControlRootBody

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/RigidBodyWithControl.cpp, строка 235 · function

```
void FAnimNode_RigidBodyWithControl::CreateWorldSpaceControlRootBody(UPhysicsAsset * const PhysicsAsset)
```

AST · строки 235–249

```
238 Записывает в WorldSpaceControlActorHandle значение Simulation->CreateActor( ImmediatePhysics::MakeStaticActorSetup(nullptr, FTransform()))
240 Если (WorldSpaceControlActorHandle)
242   Вызывает WorldSpaceControlActorHandle->SetName(FName("WorldSpaceControlHandle"))
243   Вызывает Simulation->SetHasCollision(WorldSpaceControlActorHandle, false)
245 Иначе
247   Вызывает UE_LOGF(LogPhysicsControl, Error, "Failed to create world space control root actor")
```

<a id="sym-83133"></a>

## FAnimNode_RigidBodyWithControl::AddBody

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/RigidBodyWithControl.cpp, строка 252 · function

```
int32 FAnimNode_RigidBodyWithControl::AddBody(ImmediatePhysics::FActorHandle * const BodyHandle)
```

AST · строки 252–262

```
254 Объявляет — const int32 BodyIndex = Bodies.Add(BodyHandle);
256 Если (BodyHandle != nullptr)
258   Вызывает BodyNameToIndexMap.Add(BodyHandle->GetName(), BodyIndex)
261 Возвращает BodyIndex
```

<a id="sym-83134"></a>

## FAnimNode_RigidBodyWithControl::FindBodyIndexFromBoneName

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/RigidBodyWithControl.cpp, строка 265 · function

```
int32 FAnimNode_RigidBodyWithControl::FindBodyIndexFromBoneName(const FName BoneName) const
```

AST · строки 265–270

```
267 Объявляет — const int32* const FoundIndex = BodyNameToIndexMap.Find(BoneName);
269 Возвращает (FoundIndex != nullptr) ? *FoundIndex : INDEX_NONE
```

<a id="sym-83135"></a>

## FAnimNode_RigidBodyWithControl::FindBodyFromBoneName

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/RigidBodyWithControl.cpp, строка 273 · function

```
ImmediatePhysics::FActorHandle * FAnimNode_RigidBodyWithControl::FindBodyFromBoneName(const FName BoneName) const
```

AST · строки 273–282

```
275 Объявляет — ImmediatePhysics::FActorHandle* BodyHandle = nullptr;
276 Объявляет — const int32 BodyIndex = FindBodyIndexFromBoneName(BoneName);
277 Если (BodyIndex != INDEX_NONE)
279   Записывает в BodyHandle значение Bodies[BodyIndex]
281 Возвращает BodyHandle
```

<a id="sym-83136"></a>

## FAnimNode_RigidBodyWithControl::UpdateBodyIndicesInControlRecord

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/RigidBodyWithControl.cpp, строка 285 · function

```
void FAnimNode_RigidBodyWithControl::UpdateBodyIndicesInControlRecord(FRigidBodyControlRecord & ControlRecord)
```

AST · строки 285–290

```
287 Записывает в ControlRecord.ChildBodyIndex значение FindBodyIndexFromBoneName(ControlRecord.Control.ChildBoneName)
288 Записывает в ControlRecord.ParentBodyIndex значение ControlRecord.Control.ParentBoneName.IsNone() ? -1 : FindBodyIndexFromBoneName(ControlRecord.Control.ParentBoneName)
```

<a id="sym-83137"></a>

## FAnimNode_RigidBodyWithControl::CreateNamedControl

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/RigidBodyWithControl.cpp, строка 293 · function

```
bool FAnimNode_RigidBodyWithControl::CreateNamedControl(const FName ControlName,const FName ParentBoneName,const FName ChildBoneName,const FPhysicsControlData & ControlData)
```

AST · строки 293–331

```
299 Объявляет — FPhysicsControl Control;
300 Записывает в Control.ParentBoneName значение ParentBoneName
301 Записывает в Control.ChildBoneName значение ChildBoneName
302 Записывает в Control.ControlData значение ControlData
304 Объявляет — ImmediatePhysics::FJointHandle* JointHandle = nullptr;
305 Объявляет — ImmediatePhysics::FActorHandle* ParentBodyHandle = nullptr;
307 Если (ParentBoneName.IsNone())
310   Записывает в ParentBodyHandle значение WorldSpaceControlActorHandle
312 Иначе
314   Записывает в ParentBodyHandle значение FindBodyFromBoneName(ParentBoneName)
316 Объявляет — ImmediatePhysics::FActorHandle* const ChildBodyHandle = FindBodyFromBoneName(ChildBoneName);
317 Если (Simulation && ChildBodyHandle && ParentBodyHandle)
319   Записывает в JointHandle значение CreatePhysicsJoint(*Simulation, *ChildBodyHandle, *ParentBodyHandle)
322 Если (!JointHandle)
324   Вызывает UE_LOGF(LogPhysicsControl, Warning, "Unable to create world space control constraint for bone %ls", *ChildBoneName.ToString())
326   Возвращает false
329 Вызывает ControlRecords.Add(ControlName, FRigidBodyControlRecord(Control, JointHandle))
330 Возвращает true
```

<a id="sym-83138"></a>

## FAnimNode_RigidBodyWithControl::CreateControl

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/RigidBodyWithControl.cpp, строка 335 · function

```
FName FAnimNode_RigidBodyWithControl::CreateControl(const FName ParentBoneName,const FName ChildBoneName,const FPhysicsControlData & ControlData)
```

AST · строки 335–344

```
338 Объявляет — FName ControlName = GetUniqueControlName(ParentBoneName, ChildBoneName);
339 Если (CreateNamedControl(ControlName, ParentBoneName, ChildBoneName, ControlData))
341   Возвращает ControlName
343 Возвращает FName()
```

<a id="sym-83139"></a>

## FAnimNode_RigidBodyWithControl::GetBodyFromBoneName

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/RigidBodyWithControl.cpp, строка 347 · function

```
FName FAnimNode_RigidBodyWithControl::GetBodyFromBoneName(const FName BoneName) const
```

AST · строки 347–354

```
349 Если (const FName* Name = BoneToBodyNameMap.Find(BoneName))
351   Возвращает *Name
353 Возвращает BoneName
```

<a id="sym-83140"></a>

## FAnimNode_RigidBodyWithControl::GetUniqueBodyModifierName

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/RigidBodyWithControl.cpp, строка 357 · function

```
FName FAnimNode_RigidBodyWithControl::GetUniqueBodyModifierName(const FName BoneName) const
```

AST · строки 357–368

```
359 Объявляет — const FName UniqueName = UE::PhysicsControl::GetUniqueBodyModifierName( GetBodyFromBoneName(BoneName), ModifierRecords, TEXT(""));
362 Если (UniqueName.IsNone())
364   Вызывает UE_LOGF(LogPhysicsControl, Warning, "Unable to find a suitable Body Modifier name")
367 Возвращает UniqueName
```

<a id="sym-83141"></a>

## FAnimNode_RigidBodyWithControl::GetUniqueControlName

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/RigidBodyWithControl.cpp, строка 371 · function

```
FName FAnimNode_RigidBodyWithControl::GetUniqueControlName(const FName ParentBoneName,const FName ChildBoneName) const
```

AST · строки 371–382

```
373 Объявляет — const FName UniqueName = UE::PhysicsControl::GetUniqueControlName( GetBodyFromBoneName(ParentBoneName), GetBodyFromBoneName(ChildBoneName), ControlRecords, TEXT(""));
376 Если (UniqueName.IsNone())
378   Вызывает UE_LOGF(LogPhysicsControl, Warning, "Unable to find a suitable Control name")
381 Возвращает UniqueName
```

<a id="sym-83142"></a>

## FAnimNode_RigidBodyWithControl::CreateNamedBodyModifier

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/RigidBodyWithControl.cpp, строка 385 · function

```
bool FAnimNode_RigidBodyWithControl::CreateNamedBodyModifier(const FName ModifierName,const FName BoneName,const FPhysicsControlModifierData & ModifierData)
```

AST · строки 385–397

```
388 Объявляет — ImmediatePhysics::FActorHandle* const ActorHandle = FindBodyFromBoneName(BoneName);
389 Если (ActorHandle)
391   Объявляет — FPhysicsBodyModifier BodyModifier(BoneName, ModifierData);
392   Объявляет — FRigidBodyModifierRecord& Modifier = ModifierRecords.Add( ModifierName, FRigidBodyModifierRecord(BodyModifier, ActorHandle));
394   Возвращает true
396 Возвращает false
```

<a id="sym-83143"></a>

## FAnimNode_RigidBodyWithControl::CreateBodyModifier

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/RigidBodyWithControl.cpp, строка 400 · function

```
FName FAnimNode_RigidBodyWithControl::CreateBodyModifier(FName BoneName,const FPhysicsControlModifierData & ModifierData)
```

AST · строки 400–408

```
402 Объявляет — FName ModifierName = GetUniqueBodyModifierName(BoneName);
403 Если (CreateNamedBodyModifier(ModifierName, BoneName, ModifierData))
405   Возвращает ModifierName
407 Возвращает FName()
```

<a id="sym-83144"></a>

## FAnimNode_RigidBodyWithControl::InitControlsAndBodyModifiers

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/RigidBodyWithControl.cpp, строка 411 · function

```
void FAnimNode_RigidBodyWithControl::InitControlsAndBodyModifiers(const FReferenceSkeleton & RefSkeleton)
```

AST · строки 411–465

```
413 Вызывает SCOPE_CYCLE_COUNTER(STAT_RigidBodyNodeWithControl_InitControlsAndBodyModifiers)
415 Вызывает check(ControlRecords.IsEmpty())
417 Объявляет — FPhysicsControlCharacterSetupData SetupData;
418 Если (IsValid(PhysicsControlAsset))
420   Записывает в SetupData значение PhysicsControlAsset->CharacterSetupData
422 Если (bEnableCharacterSetupData)
424   Обновляет SetupData операцией += с CharacterSetupData
428 Объявляет — TMap<FName, FPhysicsControlLimbBones> AllLimbBones = UE::PhysicsControl::GetLimbBones(SetupData.LimbSetupData, RefSkeleton, GetPhysicsAsset());
431 Объявляет — FPhysicsControlAndBodyModifierCreationDatas AdditionalControlAndBodyModifierCreationDatas;
432 Если (IsValid(PhysicsControlAsset))
434   Записывает в AdditionalControlAndBodyModifierCreationDatas значение PhysicsControlAsset->AdditionalControlsAndModifiers
436 Обновляет AdditionalControlAndBodyModifierCreationDatas операцией += с AdditionalControlsAndBodyModifiers
439 Вызывает UE::PhysicsControl::CreateOperatorsForNode( this, SetupData, AdditionalControlAndBodyModifierCreationDatas, AllLimbBones, RefSkeleton, GetPhysicsAsset(), NameRecords)
443 Перебор — for (TMap<FName, FRigidBodyControlRecord>::ElementType& NameRecordPair : ControlRecords)
445   Объявляет — FRigidBodyControlRecord& ControlRecord = NameRecordPair.Value;
446   Вызывает UpdateBodyIndicesInControlRecord(ControlRecord)
450 Если (IsValid(PhysicsControlAsset))
452   Вызывает UE::PhysicsControl::CreateAdditionalSets( PhysicsControlAsset->AdditionalSets, ModifierRecords, ControlRecords, NameRecords)
455 Вызывает UE::PhysicsControl::CreateAdditionalSets(AdditionalSets, ModifierRecords, ControlRecords, NameRecords)
458 Вызывает ApplyControlAndBodyModifierDatas( InitialControlAndBodyModifierUpdates.ControlParameters, InitialControlAndBodyModifierUpdates.ControlMultiplierParameters, InitialControlAndBodyModifierUpdates.ModifierParameters)
464 Вызывает LogControlsModifiersAndSets()
```

<a id="sym-83145"></a>

## FAnimNode_RigidBodyWithControl::DestroyControlsAndBodyModifiers

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/RigidBodyWithControl.cpp, строка 468 · function

```
void FAnimNode_RigidBodyWithControl::DestroyControlsAndBodyModifiers()
```

AST · строки 468–486

```
472 Перебор — for (TMap<FName, FRigidBodyControlRecord>::ElementType& NameRecordPair : ControlRecords)
474   Объявляет — ImmediatePhysics::FJointHandle* JointHandle = NameRecordPair.Value.JointHandle;
475   Если (JointHandle)
477     Вызывает Simulation->DestroyJoint(JointHandle)
481 Вызывает ControlRecords.Reset()
482 Вызывает ModifierRecords.Reset()
483 Вызывает NameRecords.Reset()
484 Записывает в bHaveSetupControls значение false
485 Записывает в CurrentControlProfile значение FName()
```

<a id="sym-83146"></a>

## FAnimNode_RigidBodyWithControl::LogControlsModifiersAndSets

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/RigidBodyWithControl.cpp, строка 490 · function

```
void FAnimNode_RigidBodyWithControl::LogControlsModifiersAndSets()
```

AST · строки 490–552

```
492 Ветка препроцессора — #if !UE_BUILD_TEST && !UE_BUILD_SHIPPING
493   Вызывает SCOPE_CYCLE_COUNTER(STAT_RigidBodyNodeWithControl_LogControlsModifiersAndSets)
495   Операция — #define RBWC_LOG_LEVEL Verbose
497   Вызывает UE_LOGF(LogPhysicsControl, RBWC_LOG_LEVEL, "Controls:")
498   Перебор — for (const TMap<FName, FRigidBodyControlRecord>::ElementType& NameRecordPair : ControlRecords)
500     Вызывает UE_LOGF(LogPhysicsControl, RBWC_LOG_LEVEL, "  %ls:", *NameRecordPair.Key.ToString())
501     Объявляет — const FRigidBodyControlRecord& Record = NameRecordPair.Value;
502     Вызывает UE_LOGF(LogPhysicsControl, RBWC_LOG_LEVEL, "    Parent bone: %ls -> Child bone: %ls", *Record.Control.ParentBoneName.ToString(), *Record.Control.ChildBoneName.ToString())
504     Вызывает UE_LOGF(LogPhysicsControl, RBWC_LOG_LEVEL, "    Enabled %d", Record.IsEnabled())
506     Вызывает UE_LOGF(LogPhysicsControl, RBWC_LOG_LEVEL, "    Linear: Strength %f DampingRatio %f ExtraDamping %f", Record.Control.ControlData.LinearStrength, Record.Control.ControlData.LinearDampingRatio, Record.Control.ControlData.LinearExtraDamping)
510     Вызывает UE_LOGF(LogPhysicsControl, RBWC_LOG_LEVEL, "    Angular: Strength %f DampingRatio %f ExtraDamping %f", Record.Control.ControlData.AngularStrength, Record.Control.ControlData.AngularDampingRatio, Record.Control.ControlData.AngularExtraDamping)
516   Вызывает UE_LOGF(LogPhysicsControl, RBWC_LOG_LEVEL, "Body Modifiers:")
517   Перебор — for (const TMap<FName, FRigidBodyModifierRecord>::ElementType& NameRecordPair : ModifierRecords)
519     Вызывает UE_LOGF(LogPhysicsControl, RBWC_LOG_LEVEL, "  %ls:", *NameRecordPair.Key.ToString())
520     Объявляет — const FRigidBodyModifierRecord& Record = NameRecordPair.Value;
521     Вызывает UE_LOGF(LogPhysicsControl, RBWC_LOG_LEVEL, "    Bone: %ls Body: %ls", *Record.Modifier.BoneName.ToString(), *GetBodyFromBoneName(Record.Modifier.BoneName).ToString())
523     Вызывает UE_LOGF(LogPhysicsControl, RBWC_LOG_LEVEL, "    Movement: %ls GravityMultiplier: %f", *GetPhysicsMovementTypeName(Record.Modifier.ModifierData.MovementType).ToString(), Record.Modifier.ModifierData.GravityMultiplier)
528   Вызывает UE_LOGF(LogPhysicsControl, RBWC_LOG_LEVEL, "Control sets:")
529   Перебор — for (const TMap<FName, TArray<FName>>::ElementType& Pair : NameRecords.ControlSets)
531     Вызывает UE_LOGF(LogPhysicsControl, RBWC_LOG_LEVEL, "  %ls:", *Pair.Key.ToString())
532     Объявляет — const TArray<FName>& Names = Pair.Value;
533     Перебор — for (FName Name : Names)
535       Вызывает UE_LOGF(LogPhysicsControl, RBWC_LOG_LEVEL, "    %ls", *Name.ToString())
539   Вызывает UE_LOGF(LogPhysicsControl, RBWC_LOG_LEVEL, "Body Modifier sets:")
540   Перебор — for (const TMap<FName, TArray<FName>>::ElementType& Pair : NameRecords.BodyModifierSets)
542     Вызывает UE_LOGF(LogPhysicsControl, RBWC_LOG_LEVEL, "  %ls:", *Pair.Key.ToString())
543     Объявляет — const TArray<FName>& Names = Pair.Value;
544     Перебор — for (FName Name : Names)
546       Вызывает UE_LOGF(LogPhysicsControl, RBWC_LOG_LEVEL, "    %ls", *Name.ToString())
549   Операция — #undef RBWC_LOG_LEVEL
```

<a id="sym-83147"></a>

## ConvertStrengthToSpringParams

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/RigidBodyWithControl.cpp, строка 556 · function

```
void ConvertStrengthToSpringParams(TOut & OutSpring,TOut & OutDamping,double InStrength,double InDampingRatio,double InExtraDamping)
```

AST · строки 556–565

```
560 Объявляет — const double ClampedStrength = FMath::Max(InStrength, 0.0);
561 Объявляет — TOut AngularFrequency = TOut(ClampedStrength * UE_DOUBLE_TWO_PI);
562 Объявляет — TOut Stiffness = AngularFrequency * AngularFrequency;
563 Записывает в OutSpring значение Stiffness
564 Записывает в OutDamping значение TOut(InExtraDamping + 2 * InDampingRatio * AngularFrequency)
```

<a id="sym-83148"></a>

## UpdateDriveSpringDamperSettings

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/RigidBodyWithControl.cpp, строка 568 · function

```
bool UpdateDriveSpringDamperSettings(ImmediatePhysics::FJointHandle & JointHandle,const Chaos::FPBDJointSettings & Settings,const FPhysicsControlData & Data,const FPhysicsControlMultiplier & Multiplier)
```

AST · строки 568–634

```
574 Объявляет — Chaos::FPBDJointConstraintHandle* Constraint = JointHandle.GetConstraint();
575 Если (!Constraint)
577   Возвращает false
579 Объявляет — float AngularSpring;
580 Объявляет — float AngularDamping;
581 Объявляет — const float MaxTorque = Data.MaxTorque * Multiplier.MaxTorqueMultiplier;
583 Объявляет — FVector LinearSpring;
584 Объявляет — FVector LinearDamping;
585 Объявляет — const FVector MaxForce = Data.MaxForce * Multiplier.MaxForceMultiplier;
587 Вызывает UE::PhysicsControl::ConvertStrengthToSpringParams( AngularSpring, AngularDamping, Data.AngularStrength * Multiplier.AngularStrengthMultiplier, Data.AngularDampingRatio * Multiplier.AngularDampingRatioMultiplier, Data.AngularExtraDamping * Multiplier.AngularExtraDampingMultiplier)
592 Вызывает UE::PhysicsControl::ConvertStrengthToSpringParams( LinearSpring, LinearDamping, Data.LinearStrength * Multiplier.LinearStrengthMultiplier, Data.LinearDampingRatio * Multiplier.LinearDampingRatioMultiplier, Data.LinearExtraDamping * Multiplier.LinearExtraDampingMultiplier)
598 Если (Multiplier.MaxTorqueMultiplier <= 0)
600   Записывает в AngularSpring значение 0
601   Записывает в AngularDamping значение 0
603 Если (Multiplier.MaxForceMultiplier.X <= 0)
605   Записывает в LinearSpring.X значение 0
606   Записывает в LinearDamping.X значение 0
608 Если (Multiplier.MaxForceMultiplier.Y <= 0)
610   Записывает в LinearSpring.Y значение 0
611   Записывает в LinearDamping.Y значение 0
613 Если (Multiplier.MaxForceMultiplier.Z <= 0)
615   Записывает в LinearSpring.Z значение 0
616   Записывает в LinearDamping.Z значение 0
619 Объявляет — const Chaos::EJointForceMode DriveForceMode = Data.bUseAccelerationDriveMode ? Chaos::EJointForceMode::Acceleration : Chaos::EJointForceMode::Force;
621 Вызывает Constraint->SetLinearDriveForceMode(DriveForceMode)
622 Вызывает Constraint->SetAngularDriveForceMode(DriveForceMode)
624 Вызывает Constraint->SetDriveParams( LinearSpring, LinearDamping, MaxForce, Chaos::FVec3(AngularSpring), Chaos::FVec3(AngularDamping), Chaos::FVec3(MaxTorque))
628 Объявляет — bool bHaveAngular = (AngularSpring + AngularDamping) > 0;
629 Объявляет — bool bHaveLinear = (LinearSpring + LinearDamping).GetMax() > 0;
630 Объявляет — bool bHaveAnything = bHaveLinear || bHaveAngular;
632 Вызывает SetPhysicsJointEnabled(JointHandle, bHaveAnything)
633 Возвращает bHaveAnything
```

<a id="sym-83149"></a>

## CalculateTargetTM

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/RigidBodyWithControl.cpp, строка 637 · function

```
UE::PhysicsControl::FPosQuat CalculateTargetTM(const Chaos::FPBDJointSettings & JointSettings,const UE::PhysicsControl::FRigidBodyPoseData & PoseData,const int32 ParentBodyIndex,const int32 ChildBodyIndex)
```

AST · строки 637–665

```
643 Если (!ensure(PoseData.IsValidIndex(ChildBodyIndex)))
645   Возвращает UE::PhysicsControl::FPosQuat(JointSettings.ConnectorTransforms[ConstraintChildIndex])
648 Объявляет — const UE::PhysicsControl::FPosQuat ChildTargetTM = PoseData.GetTM(ChildBodyIndex) * UE::PhysicsControl::FPosQuat(JointSettings.ConnectorTransforms[ConstraintChildIndex]);
652 Если (ParentBodyIndex >= 0)
654   Если (!ensure(PoseData.IsValidIndex(ParentBodyIndex)))
656     Возвращает ChildTargetTM
659   Объявляет — const UE::PhysicsControl::FPosQuat ParentTargetTM = PoseData.GetTM(ParentBodyIndex) * UE::PhysicsControl::FPosQuat(JointSettings.ConnectorTransforms[ConstraintParentIndex]);
662   Возвращает ParentTargetTM.Inverse() * ChildTargetTM
664 Возвращает ChildTargetTM
```

<a id="sym-83150"></a>

## FAnimNode_RigidBodyWithControl::ApplyControl

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/RigidBodyWithControl.cpp, строка 668 · function

```
void FAnimNode_RigidBodyWithControl::ApplyControl(FRigidBodyControlRecord & ControlRecord,float DeltaTime)
```

AST · строки 668–768

```
670 Объявляет — using namespace ImmediatePhysics;
671 Объявляет — FJointHandle* JointHandle = ControlRecord.JointHandle;
673 Если (JointHandle)
675   Объявляет — Chaos::FPBDJointConstraintHandle* Constraint = JointHandle->GetConstraint();
676   Если (Constraint)
678     Если (!PoseData.UpdateCounter.HasEverBeenUpdated() || ControlRecord.ExpectedUpdateCounter.Get() != PoseData.UpdateCounter.Get())
684       Записывает в DeltaTime значение 0.0f
687     Вызывает Constraint->SetCollisionEnabled(!ControlRecord.Control.ControlData.bDisableCollision)
688     Вызывает Constraint->SetParentInvMassScale(ControlRecord.Control.ControlData.bOnlyControlChildObject ? 0 : 1)
690     Объявляет — const Chaos::FPBDJointSettings& JointSettings = Constraint->GetSettings();
691     Если (UpdateDriveSpringDamperSettings( *JointHandle, JointSettings, ControlRecord.ControlData, ControlRecord.ControlMultiplier))
694       Объявляет — const FActorHandle* ChildActorHandle = JointHandle->GetActorHandles()[ConstraintChildIndex];
695       Объявляет — const FActorHandle* ParentActorHandle = JointHandle->GetActorHandles()[ConstraintParentIndex];
697       Если (ChildActorHandle && ParentActorHandle)
705         Вызывает Constraint->SetChildConnectorLocation(ControlRecord.GetControlPoint(ChildActorHandle))
707         Вызывает checkSlow(FindBodyIndexFromBoneName(ControlRecord.Control.ChildBoneName) == ControlRecord.ChildBodyIndex)
708         Вызывает checkSlow((ControlRecord.Control.ParentBoneName.IsNone() ? -1 : FindBodyIndexFromBoneName(ControlRecord.Control.ParentBoneName)) == ControlRecord.ParentBodyIndex)
711         Объявляет — UE::PhysicsControl::FPosQuat TargetTM( ControlRecord.ControlTarget.TargetOrientation, ControlRecord.ControlTarget.TargetPosition);
715         Если (ControlRecord.ControlData.bUseSkeletalAnimation)
717           Объявляет — UE::PhysicsControl::FPosQuat AnimTargetTM = CalculateTargetTM( JointSettings, PoseData, ControlRecord.ParentBodyIndex, ControlRecord.ChildBodyIndex);
719           Записывает в TargetTM значение AnimTargetTM * TargetTM
722         Вызывает Constraint->SetLinearDrivePositionTarget(TargetTM.GetTranslation())
723         Вызывает Constraint->SetAngularDrivePositionTarget(TargetTM.GetRotation())
725         Если ((DeltaTime * ControlRecord.ControlData.LinearTargetVelocityMultiplier) != 0)
727           Объявляет — FVector Velocity = (TargetTM.GetTranslation() - ControlRecord.PreviousTargetTM.GetTranslation()) / DeltaTime;
729           Вызывает Constraint->SetLinearDriveVelocityTarget( Velocity * ControlRecord.ControlData.LinearTargetVelocityMultiplier)
732         Иначе
734           Вызывает Constraint->SetLinearDriveVelocityTarget(Chaos::FVec3(0))
737         Если ((DeltaTime * ControlRecord.ControlData.AngularTargetVelocityMultiplier) != 0)
740           Объявляет — const FQuat Q = TargetTM.GetRotation();
741           Объявляет — FQuat PrevQ = ControlRecord.PreviousTargetTM.GetRotation();
742           Вызывает PrevQ.EnforceShortestArcWith(Q)
743           Объявляет — const FQuat DeltaQ = Q * PrevQ.Inverse();
744           Объявляет — const FVector AngularVelocity = DeltaQ.ToRotationVector() / DeltaTime;
746           Вызывает Constraint->SetAngularDriveVelocityTarget( AngularVelocity * ControlRecord.ControlData.AngularTargetVelocityMultiplier)
749         Иначе
751           Вызывает Constraint->SetAngularDriveVelocityTarget(Chaos::FVec3(0))
755         Записывает в ControlRecord.PreviousTargetTM значение TargetTM
756         Записывает в ControlRecord.ExpectedUpdateCounter значение PoseData.UpdateCounter
757         Вызывает ControlRecord.ExpectedUpdateCounter.Increment()
759       Иначе
```

<a id="sym-83151"></a>

## FAnimNode_RigidBodyWithControl::ApplyModifier

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/RigidBodyWithControl.cpp, строка 771 · function

```
void FAnimNode_RigidBodyWithControl::ApplyModifier(const FRigidBodyModifierRecord & BodyModifierRecord,const FVector & SimSpaceGravity)
```

AST · строки 771–780

```
775 Если (BodyModifierRecord.ActorHandle && Simulation)
777   Вызывает UpdateBodyFromModifierData( *BodyModifierRecord.ActorHandle, *Simulation, BodyModifierRecord.ModifierData, SimSpaceGravity)
```

<a id="sym-83152"></a>

## FAnimNode_RigidBodyWithControl::ApplyControlAndModifierUpdatesAndParametersToRecords

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/RigidBodyWithControl.cpp, строка 783 · function

```
void FAnimNode_RigidBodyWithControl::ApplyControlAndModifierUpdatesAndParametersToRecords(const FPhysicsControlControlAndModifierUpdates & Updates,const FPhysicsControlControlAndModifierParameters & Parameters)
```

AST · строки 783–820

```
787 Вызывает SCOPE_CYCLE_COUNTER(STAT_RigidBodyNodeWithControl_ApplyControlAndModifierUpdatesAndParametersToRecords)
790 Вызывает ApplyControlAndBodyModifierDatas(Updates.ControlUpdates, Updates.ControlMultiplierUpdates, Updates.ModifierUpdates)
795 Перебор — for (TMap<FName, FRigidBodyControlRecord>::ElementType& NameRecordPair : ControlRecords)
797   Объявляет — FName ControlName = NameRecordPair.Key;
798   Если (const FRigidBodyControlTarget* ControlTarget = ControlTargets.Targets.Find(ControlName))
800     Записывает в NameRecordPair.Value.ControlTarget значение *ControlTarget
801     Вызывает NameRecordPair.Value.ResetCurrent(false)
803   Иначе
805     Вызывает NameRecordPair.Value.ResetCurrent(true)
809 Перебор — for (TMap<FName, FRigidBodyModifierRecord>::ElementType& NameRecordPair : ModifierRecords)
811   Вызывает NameRecordPair.Value.ResetCurrent()
814 Вызывает ::ApplyControlAndModifierParametersToRecords( ControlRecords, Parameters.ControlParameters, NameRecords.ControlSets)
816 Вызывает ::ApplyControlAndModifierParametersToRecords( ControlRecords, Parameters.ControlMultiplierParameters, NameRecords.ControlSets)
818 Вызывает ::ApplyControlAndModifierParametersToRecords( ModifierRecords, Parameters.ModifierParameters, NameRecords.BodyModifierSets)
```

<a id="sym-83153"></a>

## FAnimNode_RigidBodyWithControl::ApplyControlAndBodyModifierDatas

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/RigidBodyWithControl.cpp, строка 823 · function

```
void FAnimNode_RigidBodyWithControl::ApplyControlAndBodyModifierDatas(const TArray<FPhysicsControlNamedControlParameters> & InControlParameters,const TArray<FPhysicsControlNamedControlMultiplierParameters> & InControlMultiplierParameters,const TArray<FPhysicsControlNamedModifierParameters> & InModifierParameters)
```

AST · строки 823–884

```
828 Вызывает SCOPE_CYCLE_COUNTER(STAT_RigidBodyNodeWithControl_ApplyControlsAndModifierDatas)
831 Перебор — for (const FPhysicsControlNamedControlParameters& ControlParameters : InControlParameters)
833   Объявляет — const FPhysicsControlSparseData& ControlData = ControlParameters.Data;
834   Объявляет — TArray<FName> Names = ExpandName(ControlParameters.Name, NameRecords.ControlSets);
835   Перебор — for (FName Name : Names)
837     Если (FRigidBodyControlRecord* ControlRecord = ControlRecords.Find(Name))
839       Вызывает ControlRecord->Control.ControlData.UpdateFromSparseData(ControlData)
841     Иначе
843       Вызывает UE_LOGF(LogPhysicsControl, Warning, "ApplyControlAndBodyModifierDatas: Failed to find control with name %ls", *Name.ToString())
849 Перебор — for (const FPhysicsControlNamedControlMultiplierParameters& MultiplierParameters : InControlMultiplierParameters)
851   Объявляет — const FPhysicsControlSparseMultiplier& MultiplierData = MultiplierParameters.Data;
852   Объявляет — TArray<FName> Names = ExpandName(MultiplierParameters.Name, NameRecords.ControlSets);
853   Перебор — for (FName Name : Names)
855     Если (FRigidBodyControlRecord* ControlRecord = ControlRecords.Find(Name))
857       Вызывает ControlRecord->Control.ControlMultiplier.UpdateFromSparseData(MultiplierData)
859     Иначе
861       Вызывает UE_LOGF(LogPhysicsControl, Warning, "ApplyControlAndBodyModifierDatas: Failed to find control with name %ls", *Name.ToString())
867 Перебор — for (const FPhysicsControlNamedModifierParameters& ModifierParameters : InModifierParameters)
869   Объявляет — const FPhysicsControlModifierSparseData& ModifierData = ModifierParameters.Data;
870   Объявляет — TArray<FName> Names = ExpandName(ModifierParameters.Name, NameRecords.BodyModifierSets);
871   Перебор — for (FName Name : Names)
873     Если (FRigidBodyModifierRecord* ModifierRecord = ModifierRecords.Find(Name))
875       Вызывает ModifierRecord->Modifier.ModifierData.UpdateFromSparseData(ModifierData)
877     Иначе
879       Вызывает UE_LOGF(LogPhysicsControl, Warning, "ApplyControlAndBodyModifierDatas: Failed to find modifier with name %ls", *Name.ToString())
```

<a id="sym-83154"></a>

## FAnimNode_RigidBodyWithControl::ApplyControlsAndModifiers

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/RigidBodyWithControl.cpp, строка 887 · function

```
void FAnimNode_RigidBodyWithControl::ApplyControlsAndModifiers(const FVector & SimSpaceGravity,float DeltaTime)
```

AST · строки 887–935

```
889 Вызывает SCOPE_CYCLE_COUNTER(STAT_RigidBodyNodeWithControl_ApplyControlsAndModifiers)
894 Если (!PoseData.UpdateCounter.HasEverBeenUpdated() || PoseData.UpdateCounter.Get() != PoseData.ExpectedUpdateCounter.Get())
897   Записывает в DeltaTime значение 0.0f
901 Если (!PoseData.IsEmpty())
905   Вызывает SCOPE_CYCLE_COUNTER(STAT_RigidBodyNodeWithControl_ApplyControls)
907   Перебор — for (TMap<FName, FRigidBodyControlRecord>::ElementType& NameRecordPair : ControlRecords)
909     Объявляет — FRigidBodyControlRecord& ControlRecord = NameRecordPair.Value;
910     Если (ControlRecord.IsEnabled())
912       Вызывает ApplyControl(ControlRecord, DeltaTime)
914     Иначе
916       Если (ControlRecord.JointHandle)
918         Вызывает SetPhysicsJointEnabled(*ControlRecord.JointHandle, false)
921       Вызывает ControlRecord.ExpectedUpdateCounter.Reset()
928   Вызывает SCOPE_CYCLE_COUNTER(STAT_RigidBodyNodeWithControl_ApplyModifiers)
929   Перебор — for (const TMap<FName, FRigidBodyModifierRecord>::ElementType& NameRecordPair : ModifierRecords)
931     Вызывает ApplyModifier(NameRecordPair.Value, SimSpaceGravity)
```

<a id="sym-83155"></a>

## FAnimNode_RigidBodyWithControl::ApplyForceAndTorque

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/RigidBodyWithControl.cpp, строка 938 · function

```
void FAnimNode_RigidBodyWithControl::ApplyForceAndTorque(const FPhysicsControlForceAndTorqueData & ForceAndTorqueData,const FRigidBodyModifierRecord & ModifierRecord,const FTransform & ComponentToWorld,const FTransform & BaseBoneTM)
```

AST · строки 938–1007

```
944 Если (ModifierRecord.ActorHandle && ModifierRecord.ActorHandle->IsSimulated())
946   Объявляет — ImmediatePhysics::FActorHandle* ActorHandle = ModifierRecord.ActorHandle;
949   Объявляет — FVector LinearSS;
950   Объявляет — FVector AngularSS;
952   Выбор ветви — switch (ForceAndTorqueData.ForceAndTorqueSpace)
954     Ветка EPhysicsControlSpace::World
955       Записывает в LinearSS значение WorldVectorToSpaceNoScale( SimulationSpace, ForceAndTorqueData.Linear, ComponentToWorld, BaseBoneTM)
957       Записывает в AngularSS значение WorldVectorToSpaceNoScale( SimulationSpace, ForceAndTorqueData.Angular, ComponentToWorld, BaseBoneTM)
959       Выходит из ближайшего цикла или switch — break;
960     Ветка EPhysicsControlSpace::Component
961       Записывает в LinearSS значение ConvertCSVectorToSimSpace( SimulationSpace, ForceAndTorqueData.Linear, ComponentToWorld, BaseBoneTM)
963       Записывает в AngularSS значение ConvertCSVectorToSimSpace (SimulationSpace, ForceAndTorqueData.Angular, ComponentToWorld, BaseBoneTM)
965       Выходит из ближайшего цикла или switch — break;
966     Ветка EPhysicsControlSpace::Body
967       Записывает в LinearSS значение ActorHandle->GetWorldTransform().GetRotation() * ForceAndTorqueData.Linear
968       Записывает в AngularSS значение ActorHandle->GetWorldTransform().GetRotation() * ForceAndTorqueData.Angular
969       Выходит из ближайшего цикла или switch — break;
970     Ветка default
971       Записывает в LinearSS значение FVector::ZeroVector
972       Записывает в AngularSS значение FVector::ZeroVector
973       Выходит из ближайшего цикла или switch — break;
977   Объявляет — ImmediatePhysics_Shared::EForceType FT = ConvertForceType(ForceAndTorqueData.Type);
978   Выбор ветви — switch (ForceAndTorqueData.LocationSpace)
980     Ветка EPhysicsControlSpace::World
982       Объявляет — FVector SimSpaceLocation = WorldPositionToSpace( SimulationSpace, ForceAndTorqueData.Location, ComponentToWorld, BaseBoneTM);
984       Вызывает ActorHandle->AddForceAtLocation(LinearSS, SimSpaceLocation, FT)
986       Выходит из ближайшего цикла или switch — break;
987     Ветка EPhysicsControlSpace::Component
989       Объявляет — FVector SimSpaceLocation = ConvertCSPositionToSimSpace( SimulationSpace, ForceAndTorqueData.Location, ComponentToWorld, BaseBoneTM);
991       Вызывает ActorHandle->AddForceAtLocation(LinearSS, SimSpaceLocation, FT)
993       Выходит из ближайшего цикла или switch — break;
994     Ветка EPhysicsControlSpace::Body
996       Объявляет — FVector SimSpaceLocation = ActorHandle->GetWorldTransform().TransformPositionNoScale( ActorHandle->GetLocalCoMLocation() + ForceAndTorqueData.Location);
998       Вызывает ActorHandle->AddForceAtLocation(LinearSS, SimSpaceLocation, FT)
1000       Выходит из ближайшего цикла или switch — break;
1001     Ветка default
1002       Выходит из ближайшего цикла или switch — break;
1005   Вызывает ActorHandle->AddTorque(AngularSS, FT)
```

<a id="sym-83156"></a>

## FAnimNode_RigidBodyWithControl::ApplyForcesAndTorques

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/RigidBodyWithControl.cpp, строка 1010 · function

```
void FAnimNode_RigidBodyWithControl::ApplyForcesAndTorques(const FTransform & ComponentToWorld,const FTransform & BaseBoneTM)
```

AST · строки 1010–1038

```
1013 Вызывает SCOPE_CYCLE_COUNTER(STAT_RigidBodyNodeWithControl_ApplyForcesAndTorques)
1014 Перебор — for (TMap<FName, FPhysicsControlForceAndTorqueData>::ElementType& ForceAndTorquePair : ForcesAndTorques.ForcesAndTorques)
1016   Объявляет — FName Name = ForceAndTorquePair.Key;
1017   Объявляет — const FPhysicsControlForceAndTorqueData& ForceAndTorqueData = ForceAndTorquePair.Value;
1019   Объявляет — const TArray<FName>& Names = NameRecords.GetBodyModifierNamesInSet(Name);
1020   Если (Names.IsEmpty())
1022     Если (FRigidBodyModifierRecord* ModifierRecord = ModifierRecords.Find(Name))
1024       Вызывает ApplyForceAndTorque(ForceAndTorqueData, *ModifierRecord, ComponentToWorld, BaseBoneTM)
1027   Иначе
1029     Перебор — for (const FName& ModifierName : Names)
1031       Если (FRigidBodyModifierRecord* ModifierRecord = ModifierRecords.Find(ModifierName))
1033         Вызывает ApplyForceAndTorque(ForceAndTorqueData, *ModifierRecord, ComponentToWorld, BaseBoneTM)
```

<a id="sym-83157"></a>

## FAnimNode_RigidBodyWithControl::ApplyKinematicTargets

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/RigidBodyWithControl.cpp, строка 1042 · function

```
void FAnimNode_RigidBodyWithControl::ApplyKinematicTargets(const FTransform & CompWorldSpaceTM,const FTransform & BaseBoneTM)
```

AST · строки 1042–1147

```
1045 Вызывает SCOPE_CYCLE_COUNTER(STAT_RigidBodyNodeWithControl_ApplyKinematicTargets)
1047 Если (PoseData.IsEmpty())
1049   Завершает вызов без значения
1053 Перебор — for (TMap<FName, FRigidBodyKinematicTarget>::ElementType& KinematicTargetPair : KinematicTargets.Targets)
1055   Объявляет — FName BodyModifierName = KinematicTargetPair.Key;
1056   Объявляет — FRigidBodyKinematicTarget& Target = KinematicTargetPair.Value;
1057   Объявляет — FRigidBodyModifierRecord* ModifierRecord = ModifierRecords.Find(BodyModifierName);
1058   Если (!ModifierRecord || !ModifierRecord->ActorHandle)
1060     Переходит к следующей итерации — continue;
1063   Объявляет — ImmediatePhysics::FActorHandle* ActorHandle = ModifierRecord->ActorHandle;
1065   Объявляет — const int32 BodyIndex = FindBodyIndexFromBoneName(ModifierRecord->Modifier.BoneName);
1066   Если (!ActorHandle->GetIsKinematic() || BodyIndex == INDEX_NONE)
1068     Переходит к следующей итерации — continue;
1070   Если (!ensure(PoseData.IsValidIndex(BodyIndex)))
1072     Переходит к следующей итерации — continue;
1076   Объявляет — const FTransform BoneRelSimTM = PoseData.GetTM(BodyIndex).ToTransform();
1077   Объявляет — const FTransform OffsetTM(Target.TargetOrientation, Target.TargetPosition);
1079   Объявляет — FTransform TargetRelSimTM;
1080   Объявляет — bool bApplyTarget = true;
1082   Выбор ветви — switch (ModifierRecord->ModifierData.KinematicTargetSpace)
1084     Ветка EPhysicsControlKinematicTargetSpace::OffsetInBoneSpace
1087       Записывает в TargetRelSimTM значение OffsetTM * BoneRelSimTM
1088       Выходит из ближайшего цикла или switch — break;
1090     Ветка EPhysicsControlKinematicTargetSpace::OffsetInWorldSpace
1094       Объявляет — const FTransform SimRelWorldTM = SpaceToWorldTransform(SimulationSpace, CompWorldSpaceTM, BaseBoneTM);
1095       Объявляет — const FTransform BoneRelWorldTM = BoneRelSimTM * SimRelWorldTM;
1096       Объявляет — FTransform TargetRelWorldTM = BoneRelWorldTM;
1097       Вызывает TargetRelWorldTM.AddToTranslation(OffsetTM.GetTranslation())
1098       Вызывает TargetRelWorldTM.SetRotation(OffsetTM.GetRotation() * BoneRelWorldTM.GetRotation())
1099       Записывает в TargetRelSimTM значение TargetRelWorldTM.GetRelativeTransform(SimRelWorldTM)
1100       Выходит из ближайшего цикла или switch — break;
1102     Ветка EPhysicsControlKinematicTargetSpace::OffsetInComponentSpace
1105       Объявляет — const FTransform SimRelWorldTM = SpaceToWorldTransform(SimulationSpace, CompWorldSpaceTM, BaseBoneTM);
1106       Объявляет — const FTransform BoneRelWorldTM = BoneRelSimTM * SimRelWorldTM;
1107       Объявляет — const FTransform BoneRelCompTM = BoneRelWorldTM.GetRelativeTransform(CompWorldSpaceTM);
1108       Объявляет — FTransform TargetRelCompTM = BoneRelCompTM;
1109       Вызывает TargetRelCompTM.AddToTranslation(OffsetTM.GetTranslation())
1110       Вызывает TargetRelCompTM.SetRotation(OffsetTM.GetRotation() * BoneRelCompTM.GetRotation())
1111       Записывает в TargetRelSimTM значение ConvertCSTransformToSimSpace(SimulationSpace, TargetRelCompTM, CompWorldSpaceTM, BaseBoneTM)
1112       Выходит из ближайшего цикла или switch — break;
1114     Ветка EPhysicsControlKinematicTargetSpace::World
1117       Объявляет — const FTransform TargetRelCompTM = OffsetTM.GetRelativeTransform(CompWorldSpaceTM);
1118       Записывает в TargetRelSimTM значение ConvertCSTransformToSimSpace(SimulationSpace, TargetRelCompTM, CompWorldSpaceTM, BaseBoneTM)
1119       Выходит из ближайшего цикла или switch — break;
1121     Ветка EPhysicsControlKinematicTargetSpace::Component
1124       Записывает в TargetRelSimTM значение ConvertCSTransformToSimSpace(SimulationSpace, OffsetTM, CompWorldSpaceTM, BaseBoneTM)
1125       Выходит из ближайшего цикла или switch — break;
1127     Ветка EPhysicsControlKinematicTargetSpace::IgnoreTarget
1130       Записывает в TargetRelSimTM значение BoneRelSimTM
1131       Выходит из ближайшего цикла или switch — break;
1133     Ветка default
1135       Вызывает UE_LOGF(LogPhysicsControl, Warning, "RigidBodyWithControl: unknown kinematic target space (%d) for modifier %ls", (int32)ModifierRecord->ModifierData.KinematicTargetSpace, *BodyModifierName.ToString())
1138       Записывает в bApplyTarget значение false
1139       Выходит из ближайшего цикла или switch — break;
1142   Если (bApplyTarget)
1144     Вызывает ActorHandle->SetKinematicTarget(TargetRelSimTM)
```

<a id="sym-83158"></a>

## FAnimNode_RigidBodyWithControl::ApplyCurrentConstraintProfile

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/RigidBodyWithControl.cpp, строка 1150 · function

```
void FAnimNode_RigidBodyWithControl::ApplyCurrentConstraintProfile()
```

AST · строки 1150–1190

```
1152 Объявляет — using namespace Chaos;
1154 Вызывает SCOPE_CYCLE_COUNTER(STAT_RigidBodyNodeWithControl_ApplyCurrentConstraintProfile)
1157 Цикл — for (int32 JointIndex = 0; JointIndex != Joints.Num(); ++JointIndex)
1159   Если (ImmediatePhysics::FJointHandle* JointHandle = Joints[JointIndex])
1161     Объявляет — ImmediatePhysics::FActorHandle* ParentActorHandle = JointHandle->GetActorHandles()[ConstraintParentIndex];
1162     Объявляет — ImmediatePhysics::FActorHandle* ChildActorHandle = JointHandle->GetActorHandles()[ConstraintChildIndex];
1167     Объявляет — FName ParentActorName = ParentActorHandle ? ParentActorHandle->GetName() : FName();
1168     Объявляет — FName ChildActorName = ChildActorHandle ? ChildActorHandle->GetName() : FName();
1170     Перебор — for (UPhysicsConstraintTemplate* ConstraintSetup : PhysicsAssetToUse->ConstraintSetup)
1173       Если (ConstraintSetup->DefaultInstance.GetParentBoneName() == ParentActorName && ConstraintSetup->DefaultInstance.GetChildBoneName() == ChildActorName)
1176         Объявляет — FPBDJointConstraintHandle* ConstraintHandle = JointHandle->GetConstraint();
1178         Объявляет — const FConstraintProfileProperties& Profile = ConstraintSetup->GetConstraintProfilePropertiesOrDefault(ConstraintProfile);
1181         Объявляет — FPBDJointSettings JointSettings = ConstraintHandle->GetSettings();
1183         Вызывает ImmediatePhysics::UpdateJointSettingsFromConstraintProfile(Profile, JointSettings)
1185         Вызывает ConstraintHandle->SetSettings(JointSettings)
```

<a id="sym-83159"></a>

## FAnimNode_RigidBodyWithControl::InvokeControlProfile

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/RigidBodyWithControl.cpp, строка 1193 · function

```
void FAnimNode_RigidBodyWithControl::InvokeControlProfile(FName ControlProfileName)
```

AST · строки 1193–1197

```
1195 Записывает в CurrentControlProfile значение ControlProfileName
1196 Вызывает ApplyCurrentControlProfile()
```

<a id="sym-83160"></a>

## FAnimNode_RigidBodyWithControl::ApplyCurrentControlProfile

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/RigidBodyWithControl.cpp, строка 1200 · function

```
void FAnimNode_RigidBodyWithControl::ApplyCurrentControlProfile()
```

AST · строки 1200–1223

```
1203 Если (IsValid(PhysicsControlAsset))
1205   Объявляет — const FPhysicsControlControlAndModifierUpdates* Updates = PhysicsControlAsset->Profiles.Find(CurrentControlProfile);
1207   Если (Updates)
1209     Вызывает ApplyControlAndBodyModifierDatas( Updates->ControlUpdates, Updates->ControlMultiplierUpdates, Updates->ModifierUpdates)
1212   Иначе
1214     Вызывает UE_LOGF(LogPhysicsControl, Warning, "ApplyCurrentControlProfile: Profile %ls not found", *CurrentControlProfile.ToString())
1218 Иначе
1220   Вызывает UE_LOGF(LogPhysicsControl, Warning, "ApplyCurrentControlProfile: No control profile asset loaded")
```

<a id="sym-83161"></a>

## FAnimNode_RigidBodyWithControl::TransformConstraintsToMatchSkeletalMesh

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Private/RigidBodyWithControl.cpp, строка 1226 · function

```
void FAnimNode_RigidBodyWithControl::TransformConstraintsToMatchSkeletalMesh(const USkeletalMesh * SkeletalMeshAsset,const MapConstraintsBehaviorType PositionBehavior,const MapConstraintsBehaviorType OrientationBehavior,TArray<FConstraintInstance * > & ConstraintInstances)
```

AST · строки 1226–1321

```
1235 Если (SkeletalMeshAsset != nullptr)
1237   Объявляет — const bool bAuthoredTransformRequired = ((PositionBehavior == MapConstraintsBehaviorType::AuthoredSkeleton) || (OrientationBehavior == MapConstraintsBehaviorType::AuthoredSkeleton)) && (PhysicsAssetAuthoredSkeletalMesh != nullptr) && (SkeletalMeshAsset != PhysicsAssetAuthoredSkeletalMesh);
1242   Объявляет — const bool bDefaultTransformRequired = (PositionBehavior == MapConstraintsBehaviorType::DefaultTransform) || (OrientationBehavior == MapConstraintsBehaviorType::DefaultTransform);
1246   Если (bAuthoredTransformRequired || bDefaultTransformRequired)
1248     Ветка препроцессора — #if !NO_LOGGING
1249       Объявляет — const FString AuthoredSkeletalMeshName = (PhysicsAssetAuthoredSkeletalMesh) ? PhysicsAssetAuthoredSkeletalMesh->GetName() : FString("UNDEFINED");
1251       Вызывает UE_LOGFMT(LogPhysicsControl, Log, "Modify Constraint parent transforms to match the current skeleton \"{0}\". Settings: Authored Skeleton {1}, Position set from {2}, Orientation set from {3}", SkeletalMeshAsset->GetName(), AuthoredSkeletalMeshName, MapConstraintsBehaviorTypeToString(PositionBehavior), MapConstraintsBehaviorTypeToString(OrientationBehavior))
1256     Перебор — for (FConstraintInstance* ConstraintInstance : ConstraintInstances)
1258       Объявляет — const FReferenceSkeleton& SkeletalMeshReferenceSkeleton = SkeletalMeshAsset->GetRefSkeleton();
1259       Объявляет — const FName ChildBoneName = ConstraintInstance->ConstraintBone1;
1260       Объявляет — const FName ParentBoneName = ConstraintInstance->ConstraintBone2;
1264       Объявляет — const FTransform CurrentChildRelParentTM = CalculateRelativeBoneTransform( ChildBoneName, ParentBoneName, SkeletalMeshReferenceSkeleton);
1267       Объявляет — FTransform AuthoredCurrentRefFrame;
1268       Если (bAuthoredTransformRequired)
1270         Объявляет — const FTransform OriginalChildRelParentTM = CalculateRelativeBoneTransform( ChildBoneName, ParentBoneName, PhysicsAssetAuthoredSkeletalMesh->GetRefSkeleton());
1278         Объявляет — const FTransform OriginalToCurrentParentRelChildTM = CurrentChildRelParentTM.GetRelativeTransform(OriginalChildRelParentTM);
1282         Объявляет — const FTransform OriginalRefFrame = ConstraintInstance->GetRefFrame(EConstraintFrame::Frame2);
1283         Записывает в AuthoredCurrentRefFrame значение OriginalToCurrentParentRelChildTM * OriginalRefFrame
1286       Ветка препроцессора — #if !NO_LOGGING
1287         Объявляет — const FTransform LogPreviousConstraintTransformRelParent = ConstraintInstance->GetRefFrame(EConstraintFrame::Frame2);
1290       Если (PositionBehavior == MapConstraintsBehaviorType::AuthoredSkeleton)
1292         Вызывает ConstraintInstance->SetRefPosition(EConstraintFrame::Frame2, AuthoredCurrentRefFrame.GetTranslation())
1294       Иначе
1294         Если (PositionBehavior == MapConstraintsBehaviorType::DefaultTransform)
1296           Вызывает ConstraintInstance->SetRefPosition(EConstraintFrame::Frame2, CurrentChildRelParentTM.GetTranslation())
1299       Если (OrientationBehavior == MapConstraintsBehaviorType::AuthoredSkeleton)
1301         Вызывает ConstraintInstance->SetRefOrientation(EConstraintFrame::Frame2, AuthoredCurrentRefFrame.GetUnitAxis(EAxis::X), AuthoredCurrentRefFrame.GetUnitAxis(EAxis::Y))
1304       Иначе
1304         Если (OrientationBehavior == MapConstraintsBehaviorType::DefaultTransform)
1306           Вызывает ConstraintInstance->SetRefOrientation(EConstraintFrame::Frame2, CurrentChildRelParentTM.GetUnitAxis(EAxis::X), CurrentChildRelParentTM.GetUnitAxis(EAxis::Y))
1310       Ветка препроцессора — #if !NO_LOGGING
1311         Вызывает UE_LOGFMT(LogPhysicsControl, Log, "Constraint {0} - {1}  - transform relative to parent was {2} now {3}.", ChildBoneName.ToString(), ParentBoneName.ToString(), LogPreviousConstraintTransformRelParent.ToString(), ConstraintInstance->GetRefFrame(EConstraintFrame::Frame2).ToString())
```

<a id="sym-83162"></a>

## UpdateBodyFromModifierData

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 55 · prototype

```
void UpdateBodyFromModifierData(ImmediatePhysics::FActorHandle & ActorHandle,ImmediatePhysics::FSimulation & PhysicsSimulation,const FPhysicsControlModifierData & ModifierData,const FVector & SimSpaceGravity)
```

[Разбор связанной реализации](symbols-0084.md#sym-83129)

Комментарий исходника

```
A helper function that lets any immediate simulation user update their bodies in the same way that
RigidBodyWithControl does.
```

<a id="sym-83163"></a>

## UpdateDriveSpringDamperSettings

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 64 · prototype

```
bool UpdateDriveSpringDamperSettings(ImmediatePhysics::FJointHandle & JointHandle,const Chaos::FPBDJointSettings & Settings,const FPhysicsControlData & Data,const FPhysicsControlMultiplier & Multiplier)
```

[Разбор связанной реализации](symbols-0084.md#sym-83148)

Комментарий исходника

```
Adjusts the constraint spring drive settings to reflect the control data. Also enabled or
disables the underlying constraint based on whether there is any strength/damping. Returns true
if there is some control, false if the drive has no effect
```

<a id="sym-83164"></a>

## CreatePhysicsJoint

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 71 · prototype

```
ImmediatePhysics::FJointHandle * CreatePhysicsJoint(ImmediatePhysics::FSimulation & Simulation,ImmediatePhysics::FActorHandle & ChildActorHandle,ImmediatePhysics::FActorHandle & ParentActorHandle)
```

[Разбор связанной реализации](symbols-0084.md#sym-83130)

Комментарий исходника

```
Creates a physics joint in the form that's useful for controls.
```

<a id="sym-83165"></a>

## SetPhysicsJointEnabled

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 76 · prototype

```
void SetPhysicsJointEnabled(ImmediatePhysics::FJointHandle & JointHandle,const bool bIsEnabled)
```

[Разбор связанной реализации](symbols-0084.md#sym-83123)

<a id="sym-83166"></a>

## UpdateBodyFromModifierData

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 82 · function

```
void UpdateBodyFromModifierData(ImmediatePhysics::FActorHandle * ActorHandle,ImmediatePhysics::FSimulation * PhysicsSimulation,const FPhysicsControlModifierData & ModifierData,const FVector & SimSpaceGravity)
```

AST · строки 82–92

```
88 Если (ActorHandle && PhysicsSimulation)
90   Вызывает UpdateBodyFromModifierData(*ActorHandle, *PhysicsSimulation, ModifierData, SimSpaceGravity)
```

<a id="sym-83167"></a>

## UpdateDriveSpringDamperSettings

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 95 · function

```
bool UpdateDriveSpringDamperSettings(ImmediatePhysics::FJointHandle * JointHandle,const Chaos::FPBDJointSettings & Settings,const FPhysicsControlData & Data,const FPhysicsControlMultiplier & Multiplier)
```

AST · строки 95–106

```
101 Если (JointHandle)
103   Возвращает UpdateDriveSpringDamperSettings(*JointHandle, Settings, Data, Multiplier)
105 Возвращает false
```

<a id="sym-83168"></a>

## CreatePhysicsJoint

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 109 · function

```
ImmediatePhysics::FJointHandle * CreatePhysicsJoint(ImmediatePhysics::FSimulation * Simulation,ImmediatePhysics::FActorHandle * ChildActorHandle,ImmediatePhysics::FActorHandle * ParentActorHandle)
```

Границы Ctags · строки 109–119

```
114 Если (Simulation && ChildActorHandle && ParentActorHandle)
116   Возвращает CreatePhysicsJoint(*Simulation, *ChildActorHandle, *ParentActorHandle)
118 Возвращает nullptr
```

<a id="sym-83169"></a>

## SetPhysicsJointEnabled

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 122 · function

```
void SetPhysicsJointEnabled(ImmediatePhysics::FJointHandle * JointHandle,const bool bIsEnabled)
```

AST · строки 122–128

```
124 Если (JointHandle)
126   Вызывает SetPhysicsJointEnabled(*JointHandle, bIsEnabled)
```

<a id="sym-83170"></a>

## FAnimNode_RigidBodyWithControl::FAnimNode_RigidBodyWithControl

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 138 · prototype

```
UE_API FAnimNode_RigidBodyWithControl::FAnimNode_RigidBodyWithControl()
```

[Разбор связанной реализации](symbols-0083.md#sym-82777)

<a id="sym-83171"></a>

## FAnimNode_RigidBodyWithControl::~FAnimNode_RigidBodyWithControl

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 139 · prototype

```
UE_API FAnimNode_RigidBodyWithControl::~FAnimNode_RigidBodyWithControl()
```

[Разбор связанной реализации](symbols-0083.md#sym-82778)

<a id="sym-83172"></a>

## FAnimNode_RigidBodyWithControl::GatherDebugData

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 142 · prototype

```
UE_API void FAnimNode_RigidBodyWithControl::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-0083.md#sym-82779)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-83173"></a>

## FAnimNode_RigidBodyWithControl::Initialize_AnyThread

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 143 · prototype

```
UE_API void FAnimNode_RigidBodyWithControl::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-0083.md#sym-82780)

<a id="sym-83174"></a>

## FAnimNode_RigidBodyWithControl::UpdateComponentPose_AnyThread

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 147 · prototype

```
UE_API void FAnimNode_RigidBodyWithControl::UpdateComponentPose_AnyThread(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0083.md#sym-82781)

Комментарий исходника

```
FAnimNode_SkeletalControlBase interface
```

<a id="sym-83175"></a>

## FAnimNode_RigidBodyWithControl::EvaluateComponentPose_AnyThread

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 148 · prototype

```
UE_API void FAnimNode_RigidBodyWithControl::EvaluateComponentPose_AnyThread(FComponentSpacePoseContext & Output)
```

[Разбор связанной реализации](symbols-0083.md#sym-82782)

<a id="sym-83176"></a>

## FAnimNode_RigidBodyWithControl::EvaluateSkeletalControl_AnyThread

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 149 · prototype

```
UE_API void FAnimNode_RigidBodyWithControl::EvaluateSkeletalControl_AnyThread(FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

[Разбор связанной реализации](symbols-0083.md#sym-82791)

<a id="sym-83177"></a>

## FAnimNode_RigidBodyWithControl::OnInitializeAnimInstance

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 150 · prototype

```
UE_API void FAnimNode_RigidBodyWithControl::OnInitializeAnimInstance(const FAnimInstanceProxy * InProxy,const UAnimInstance * InAnimInstance)
```

[Разбор связанной реализации](symbols-0083.md#sym-82817)

<a id="sym-83178"></a>

## FAnimNode_RigidBodyWithControl::NeedsOnInitializeAnimInstance

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 151 · function

```
bool FAnimNode_RigidBodyWithControl::NeedsOnInitializeAnimInstance() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 151–151

```
151 Возвращает true
```

<a id="sym-83179"></a>

## FAnimNode_RigidBodyWithControl::PreUpdate

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 152 · prototype

```
UE_API void FAnimNode_RigidBodyWithControl::PreUpdate(const UAnimInstance * InAnimInstance)
```

[Разбор связанной реализации](symbols-0083.md#sym-82803)

<a id="sym-83180"></a>

## FAnimNode_RigidBodyWithControl::UpdateInternal

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 153 · prototype

```
UE_API void FAnimNode_RigidBodyWithControl::UpdateInternal(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0083.md#sym-82805)

<a id="sym-83181"></a>

## FAnimNode_RigidBodyWithControl::HasPreUpdate

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 154 · function

```
bool FAnimNode_RigidBodyWithControl::HasPreUpdate() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 154–154

```
154 Возвращает true
```

<a id="sym-83182"></a>

## FAnimNode_RigidBodyWithControl::IsValidToEvaluate

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 155 · prototype

```
UE_API bool FAnimNode_RigidBodyWithControl::IsValidToEvaluate(const USkeleton * Skeleton,const FBoneContainer & RequiredBones)
```

[Разбор связанной реализации](symbols-0083.md#sym-82819)

<a id="sym-83183"></a>

## FAnimNode_RigidBodyWithControl::NeedsDynamicReset

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 156 · prototype

```
UE_API bool FAnimNode_RigidBodyWithControl::NeedsDynamicReset() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82800)

<a id="sym-83184"></a>

## FAnimNode_RigidBodyWithControl::ResetDynamics

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 157 · prototype

```
UE_API void FAnimNode_RigidBodyWithControl::ResetDynamics(ETeleportType InTeleportType)
```

[Разбор связанной реализации](symbols-0083.md#sym-82801)

<a id="sym-83185"></a>

## FAnimNode_RigidBodyWithControl::GetLODThreshold

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 158 · prototype

```
UE_API int32 FAnimNode_RigidBodyWithControl::GetLODThreshold() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82804)

<a id="sym-83186"></a>

## FAnimNode_RigidBodyWithControl::AddImpulseAtLocation

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 161 · prototype

```
UE_API void FAnimNode_RigidBodyWithControl::AddImpulseAtLocation(FVector Impulse,FVector Location,FName BoneName=NAME_None)
```

[Разбор связанной реализации](symbols-0083.md#sym-82816)

<a id="sym-83187"></a>

## FAnimNode_RigidBodyWithControl::GetSimulation

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 164 · function

```
ImmediatePhysics::FSimulation * FAnimNode_RigidBodyWithControl::GetSimulation()
```

AST · строки 164–164

```
164 Возвращает Simulation
```

<a id="sym-83188"></a>

## FAnimNode_RigidBodyWithControl::SetOverridePhysicsAsset

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 171 · prototype

```
UE_API void FAnimNode_RigidBodyWithControl::SetOverridePhysicsAsset(UPhysicsAsset * PhysicsAsset)
```

[Разбор связанной реализации](symbols-0083.md#sym-82802)

Комментарий исходника

```
Set the override physics asset. This will automatically trigger a physics re-init if the 
override physics asset changes. Users can get access to this in the Animation Blueprint 
via the Animation Node Functions.
```

<a id="sym-83189"></a>

## FAnimNode_RigidBodyWithControl::InvokeControlProfile

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 177 · prototype

```
UE_API void FAnimNode_RigidBodyWithControl::InvokeControlProfile(FName ControlProfileName)
```

[Разбор связанной реализации](symbols-0084.md#sym-83159)

Комментарий исходника

```
Invoke the profile stored in the control profile asset, and sets the current profile. Note that 
this produces permanent changes to the control and modifier values.
```

<a id="sym-83190"></a>

## FAnimNode_RigidBodyWithControl::GetPhysicsAsset

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 179 · function

```
UPhysicsAsset * FAnimNode_RigidBodyWithControl::GetPhysicsAsset() const
```

AST · строки 179–179

```
179 Возвращает PhysicsAssetToUse
```

<a id="sym-83191"></a>

## FAnimNode_RigidBodyWithControl::GetPhysicsAssetToBeUsed

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 201 · prototype

```
UE_API UPhysicsAsset * FAnimNode_RigidBodyWithControl::GetPhysicsAssetToBeUsed(const UAnimInstance * InAnimInstance) const
```

[Разбор связанной реализации](symbols-0083.md#sym-82795)

Комментарий исходника

```
Get the physics asset candidate to be used while respecting the bDefaultToSkeletalMeshPhysicsAsset 
and the priority to the override physics asset.
```

<a id="sym-83192"></a>

## FAnimNode_RigidBodyWithControl::PostSerialize

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 516 · prototype

```
UE_API void FAnimNode_RigidBodyWithControl::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0083.md#sym-82818)

<a id="sym-83193"></a>

## FAnimNode_RigidBodyWithControl::GetNumBodies

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 518 · prototype

```
UE_API const int32 FAnimNode_RigidBodyWithControl::GetNumBodies() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82820)

<a id="sym-83194"></a>

## FAnimNode_RigidBodyWithControl::GetNameRecords

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 520 · function

```
const FPhysicsControlNameRecords & FAnimNode_RigidBodyWithControl::GetNameRecords() const
```

Границы Ctags · строки 520–520

```
520 Возвращает NameRecords
```

<a id="sym-83195"></a>

## FAnimNode_RigidBodyWithControl::InitializeBoneReferences

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 525 · prototype

```
UE_API void FAnimNode_RigidBodyWithControl::InitializeBoneReferences(const FBoneContainer & RequiredBones)
```

[Разбор связанной реализации](symbols-0083.md#sym-82815)

Комментарий исходника

```
FAnimNode_SkeletalControlBase interface
```

<a id="sym-83196"></a>

## FAnimNode_RigidBodyWithControl::InitPhysics

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 528 · prototype

```
UE_API void FAnimNode_RigidBodyWithControl::InitPhysics(const UAnimInstance * InAnimInstance)
```

[Разбор связанной реализации](symbols-0083.md#sym-82796)

<a id="sym-83197"></a>

## FAnimNode_RigidBodyWithControl::UpdateWorldGeometry

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 529 · prototype

```
UE_API void FAnimNode_RigidBodyWithControl::UpdateWorldGeometry(const UWorld & World,const USkeletalMeshComponent & SKC)
```

[Разбор связанной реализации](symbols-0083.md#sym-82798)

<a id="sym-83198"></a>

## FAnimNode_RigidBodyWithControl::UpdateWorldForces

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 530 · prototype

```
UE_API void FAnimNode_RigidBodyWithControl::UpdateWorldForces(const FTransform & ComponentToWorld,const FTransform & BaseBoneTM,const float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0083.md#sym-82799)

<a id="sym-83199"></a>

## FAnimNode_RigidBodyWithControl::GetBodyTransform

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 533 · prototype

```
UE_API const FTransform FAnimNode_RigidBodyWithControl::GetBodyTransform(const int32 BodyIndex) const
```

[Разбор связанной реализации](symbols-0084.md#sym-83131)

<a id="sym-83200"></a>

## FAnimNode_RigidBodyWithControl::CreateNamedControl

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 535 · prototype

```
UE_API bool FAnimNode_RigidBodyWithControl::CreateNamedControl(const FName ControlName,const FName ParentBoneName,const FName ChildBoneName,const FPhysicsControlData & ControlData)
```

[Разбор связанной реализации](symbols-0084.md#sym-83137)

<a id="sym-83201"></a>

## FAnimNode_RigidBodyWithControl::CreateControl

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 537 · prototype

```
UE_API FName FAnimNode_RigidBodyWithControl::CreateControl(const FName ParentBoneName,const FName ChildBoneName,const FPhysicsControlData & ControlData)
```

[Разбор связанной реализации](symbols-0084.md#sym-83138)

<a id="sym-83202"></a>

## FAnimNode_RigidBodyWithControl::CreateNamedBodyModifier

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 539 · prototype

```
UE_API bool FAnimNode_RigidBodyWithControl::CreateNamedBodyModifier(const FName ModifierName,const FName BoneName,const FPhysicsControlModifierData & ModifierData)
```

[Разбор связанной реализации](symbols-0084.md#sym-83142)

<a id="sym-83203"></a>

## FAnimNode_RigidBodyWithControl::CreateBodyModifier

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 541 · prototype

```
UE_API FName FAnimNode_RigidBodyWithControl::CreateBodyModifier(const FName BoneName,const FPhysicsControlModifierData & ModifierData)
```

[Разбор связанной реализации](symbols-0084.md#sym-83143)

<a id="sym-83204"></a>

## FAnimNode_RigidBodyWithControl::AddBody

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 546 · prototype

```
UE_API int32 FAnimNode_RigidBodyWithControl::AddBody(ImmediatePhysics::FActorHandle * const BodyHandle)
```

[Разбор связанной реализации](symbols-0084.md#sym-83133)

Комментарий исходника

```
Add a new physics body and update the body name to index map
```

<a id="sym-83205"></a>

## FAnimNode_RigidBodyWithControl::FindBodyIndexFromBoneName

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 547 · prototype

```
UE_API int32 FAnimNode_RigidBodyWithControl::FindBodyIndexFromBoneName(const FName BoneName) const
```

[Разбор связанной реализации](symbols-0084.md#sym-83134)

<a id="sym-83206"></a>

## FAnimNode_RigidBodyWithControl::FindBodyFromBoneName

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 548 · prototype

```
UE_API ImmediatePhysics::FActorHandle * FAnimNode_RigidBodyWithControl::FindBodyFromBoneName(const FName BoneName) const
```

[Разбор связанной реализации](symbols-0084.md#sym-83135)

<a id="sym-83207"></a>

## FAnimNode_RigidBodyWithControl::UpdateBodyIndicesInControlRecord

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 549 · prototype

```
UE_API void FAnimNode_RigidBodyWithControl::UpdateBodyIndicesInControlRecord(FRigidBodyControlRecord & ControlRecord)
```

[Разбор связанной реализации](symbols-0084.md#sym-83136)

<a id="sym-83208"></a>

## FAnimNode_RigidBodyWithControl::CreateConstraint

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 551 · prototype

```
UE_API ImmediatePhysics::FJointHandle * FAnimNode_RigidBodyWithControl::CreateConstraint(ImmediatePhysics::FActorHandle * const ChildBodyHandle,ImmediatePhysics::FActorHandle * const ParentBodyHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-83209"></a>

## FAnimNode_RigidBodyWithControl::CreateWorldSpaceControlRootBody

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 553 · prototype

```
UE_API void FAnimNode_RigidBodyWithControl::CreateWorldSpaceControlRootBody(UPhysicsAsset * const PhysicsAsset)
```

[Разбор связанной реализации](symbols-0084.md#sym-83132)

<a id="sym-83210"></a>

## FAnimNode_RigidBodyWithControl::ApplyControl

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 555 · prototype

```
UE_API void FAnimNode_RigidBodyWithControl::ApplyControl(FRigidBodyControlRecord & ControlRecord,float DeltaTime)
```

[Разбор связанной реализации](symbols-0084.md#sym-83150)

<a id="sym-83211"></a>

## FAnimNode_RigidBodyWithControl::ApplyModifier

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 556 · prototype

```
UE_API void FAnimNode_RigidBodyWithControl::ApplyModifier(const FRigidBodyModifierRecord & BodyModifierRecord,const FVector & SimSpaceGravity)
```

[Разбор связанной реализации](symbols-0084.md#sym-83151)

<a id="sym-83212"></a>

## FAnimNode_RigidBodyWithControl::ApplyControlsAndModifiers

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 558 · prototype

```
UE_API void FAnimNode_RigidBodyWithControl::ApplyControlsAndModifiers(const FVector & SimSpaceGravity,float DeltaTime)
```

[Разбор связанной реализации](symbols-0084.md#sym-83154)

<a id="sym-83213"></a>

## FAnimNode_RigidBodyWithControl::ApplyForcesAndTorques

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 560 · prototype

```
UE_API void FAnimNode_RigidBodyWithControl::ApplyForcesAndTorques(const FTransform & ComponentToWorld,const FTransform & BaseBoneTM)
```

[Разбор связанной реализации](symbols-0084.md#sym-83156)

<a id="sym-83214"></a>

## FAnimNode_RigidBodyWithControl::ApplyForceAndTorque

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 563 · prototype

```
UE_API void FAnimNode_RigidBodyWithControl::ApplyForceAndTorque(const FPhysicsControlForceAndTorqueData & ForceAndTorqueData,const FRigidBodyModifierRecord & ModifierRecord,const FTransform & ComponentToWorld,const FTransform & BaseBoneTM)
```

[Разбор связанной реализации](symbols-0084.md#sym-83155)

<a id="sym-83215"></a>

## FAnimNode_RigidBodyWithControl::ApplyKinematicTargets

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 570 · prototype

```
UE_API void FAnimNode_RigidBodyWithControl::ApplyKinematicTargets(const FTransform & CompWorldSpaceTM,const FTransform & BaseBoneTM)
```

[Разбор связанной реализации](symbols-0084.md#sym-83157)

Комментарий исходника

```
This applies kinematic targets to any that have been set through the body modifiers
```

<a id="sym-83216"></a>

## FAnimNode_RigidBodyWithControl::ApplyCurrentConstraintProfile

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 573 · prototype

```
UE_API void FAnimNode_RigidBodyWithControl::ApplyCurrentConstraintProfile()
```

[Разбор связанной реализации](symbols-0084.md#sym-83158)

Комментарий исходника

```
This applies the desired constraint profile, if necessary
```

<a id="sym-83217"></a>

## FAnimNode_RigidBodyWithControl::ApplyCurrentControlProfile

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 576 · prototype

```
UE_API void FAnimNode_RigidBodyWithControl::ApplyCurrentControlProfile()
```

[Разбор связанной реализации](symbols-0084.md#sym-83160)

Комментарий исходника

```
This applies the desired control profile, if necessary
```

<a id="sym-83218"></a>

## FAnimNode_RigidBodyWithControl::GetBodyFromBoneName

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 578 · prototype

```
UE_API FName FAnimNode_RigidBodyWithControl::GetBodyFromBoneName(const FName BoneName) const
```

[Разбор связанной реализации](symbols-0084.md#sym-83139)

<a id="sym-83219"></a>

## FAnimNode_RigidBodyWithControl::GetUniqueBodyModifierName

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 580 · prototype

```
UE_API FName FAnimNode_RigidBodyWithControl::GetUniqueBodyModifierName(const FName BoneName) const
```

[Разбор связанной реализации](symbols-0084.md#sym-83140)

<a id="sym-83220"></a>

## FAnimNode_RigidBodyWithControl::GetUniqueControlName

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 582 · prototype

```
UE_API FName FAnimNode_RigidBodyWithControl::GetUniqueControlName(const FName ParentBoneName,const FName ChildBoneName) const
```

[Разбор связанной реализации](symbols-0084.md#sym-83141)

<a id="sym-83221"></a>

## FAnimNode_RigidBodyWithControl::SetupControls

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 584 · prototype

```
UE_API void FAnimNode_RigidBodyWithControl::SetupControls(USkeletalMeshComponent * const SkeletalMeshComponent)
```

[Разбор связанной реализации](symbols-0083.md#sym-82790)

<a id="sym-83222"></a>

## FAnimNode_RigidBodyWithControl::InitControlsAndBodyModifiers

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 587 · prototype

```
UE_API void FAnimNode_RigidBodyWithControl::InitControlsAndBodyModifiers(const FReferenceSkeleton & RefSkeleton)
```

[Разбор связанной реализации](symbols-0084.md#sym-83144)

Комментарий исходника

```
This will walk through the skeleton, create controls and body modifiers, and create the sets.
```

<a id="sym-83223"></a>

## FAnimNode_RigidBodyWithControl::DestroyControlsAndBodyModifiers

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 589 · prototype

```
UE_API void FAnimNode_RigidBodyWithControl::DestroyControlsAndBodyModifiers()
```

[Разбор связанной реализации](symbols-0084.md#sym-83145)

<a id="sym-83224"></a>

## FAnimNode_RigidBodyWithControl::LogControlsModifiersAndSets

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 592 · prototype

```
UE_API void FAnimNode_RigidBodyWithControl::LogControlsModifiersAndSets()
```

[Разбор связанной реализации](symbols-0084.md#sym-83146)

Комментарий исходника

```
Helper to log overything that has been created to help the user
```

<a id="sym-83225"></a>

## FAnimNode_RigidBodyWithControl::ApplyControlAndBodyModifierDatas

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 595 · prototype

```
UE_API void FAnimNode_RigidBodyWithControl::ApplyControlAndBodyModifierDatas(const TArray<FPhysicsControlNamedControlParameters> & InControlParameters,const TArray<FPhysicsControlNamedControlMultiplierParameters> & InControlMultiplierParameters,const TArray<FPhysicsControlNamedModifierParameters> & InModifierParameters)
```

[Разбор связанной реализации](symbols-0084.md#sym-83153)

Комментарий исходника

```
Applies the overrides to the underlying controls and modifiers
```

<a id="sym-83226"></a>

## FAnimNode_RigidBodyWithControl::ApplyControlAndModifierUpdatesAndParametersToRecords

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 601 · prototype

```
UE_API void FAnimNode_RigidBodyWithControl::ApplyControlAndModifierUpdatesAndParametersToRecords(const FPhysicsControlControlAndModifierUpdates & Updates,const FPhysicsControlControlAndModifierParameters & Parameters)
```

[Разбор связанной реализации](symbols-0084.md#sym-83152)

Комментарий исходника

```
Applies the parameters to control and modifier records
```

<a id="sym-83227"></a>

## FAnimNode_RigidBodyWithControl::InitializeNewBodyTransformsDuringSimulation

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 605 · prototype

```
UE_API void FAnimNode_RigidBodyWithControl::InitializeNewBodyTransformsDuringSimulation(FComponentSpacePoseContext & Output,const FTransform & ComponentTransform,const FTransform & BaseBoneTM)
```

[Разбор связанной реализации](symbols-0083.md#sym-82783)

<a id="sym-83228"></a>

## FAnimNode_RigidBodyWithControl::InitSimulationSpace

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 608 · prototype

```
UE_API void FAnimNode_RigidBodyWithControl::InitSimulationSpace(const FTransform & ComponentToWorld,const FTransform & BoneToComponent)
```

[Разбор связанной реализации](symbols-0083.md#sym-82784)

<a id="sym-83229"></a>

## FAnimNode_RigidBodyWithControl::CalculateSimulationSpaceMotion

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 611 · prototype

```
UE_API void FAnimNode_RigidBodyWithControl::CalculateSimulationSpaceMotion(const float Dt,const FSimSpaceSettings & Settings,FVector & SpaceLinearVel,FVector & SpaceAngularVel,FVector & SpaceLinearAcc,FVector & SpaceAngularAcc)
```

[Разбор связанной реализации](symbols-0083.md#sym-82785)

Комментарий исходника

```
Calculate simulation space transform, velocity etc to pass into the solver
```

<a id="sym-83230"></a>

## FAnimNode_RigidBodyWithControl::ShouldApplyPhysicsAssetConditioning

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 620 · prototype

```
UE_API bool FAnimNode_RigidBodyWithControl::ShouldApplyPhysicsAssetConditioning() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82786)

Комментарий исходника

```
Returns true if constraint transforms in the physics asset should be modified to match the current skeleton.
```

<a id="sym-83231"></a>

## FAnimNode_RigidBodyWithControl::TransformConstraintsToMatchSkeletalMesh

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 624 · prototype

```
UE_API void FAnimNode_RigidBodyWithControl::TransformConstraintsToMatchSkeletalMesh(const USkeletalMesh * const SkeletalMeshAsset,const MapConstraintsBehaviorType PositionBehavior,const MapConstraintsBehaviorType OrientationBehavior,TArray<FConstraintInstance * > & ConstraintInstances)
```

Комментарий исходника

```
Modify Constraint transforms relative to the parent bone to correct for the difference
between the Skeleton used to create the Physics asset and the current skeleton.
```

<a id="sym-83232"></a>

## FAnimNode_RigidBodyWithControl::CollectClothColliderObjects

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 632 · prototype

```
UE_API void FAnimNode_RigidBodyWithControl::CollectClothColliderObjects(const USkeletalMeshComponent * SkeletalMeshComp)
```

[Разбор связанной реализации](symbols-0083.md#sym-82806)

Комментарий исходника

```
Gather cloth collision sources from the supplied Skeletal Mesh and add a kinematic actor
representing each one of them to the sim.
```

<a id="sym-83233"></a>

## FAnimNode_RigidBodyWithControl::RemoveClothColliderObjects

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 635 · prototype

```
UE_API void FAnimNode_RigidBodyWithControl::RemoveClothColliderObjects()
```

[Разбор связанной реализации](symbols-0083.md#sym-82807)

Комментарий исходника

```
Remove all cloth collider objects from the sim.
```

<a id="sym-83234"></a>

## FAnimNode_RigidBodyWithControl::UpdateClothColliderObjects

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 638 · prototype

```
UE_API void FAnimNode_RigidBodyWithControl::UpdateClothColliderObjects()
```

[Разбор связанной реализации](symbols-0083.md#sym-82808)

Комментарий исходника

```
Update the sim-space transforms of all cloth collider objects.
```

<a id="sym-83235"></a>

## FAnimNode_RigidBodyWithControl::CollectWorldObjects

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 641 · prototype

```
UE_API void FAnimNode_RigidBodyWithControl::CollectWorldObjects()
```

[Разбор связанной реализации](symbols-0083.md#sym-82811)

Комментарий исходника

```
Gather nearby world objects and add them to the sim
```

<a id="sym-83236"></a>

## FAnimNode_RigidBodyWithControl::ExpireWorldObjects

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 644 · prototype

```
UE_API void FAnimNode_RigidBodyWithControl::ExpireWorldObjects()
```

[Разбор связанной реализации](symbols-0083.md#sym-82812)

Комментарий исходника

```
Flag invalid world objects to be removed from the sim
```

<a id="sym-83237"></a>

## FAnimNode_RigidBodyWithControl::PurgeExpiredWorldObjects

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 647 · prototype

```
UE_API void FAnimNode_RigidBodyWithControl::PurgeExpiredWorldObjects()
```

[Разбор связанной реализации](symbols-0083.md#sym-82813)

Комментарий исходника

```
Remove simulation objects that are flagged as expired
```

<a id="sym-83238"></a>

## FAnimNode_RigidBodyWithControl::UpdateWorldObjects

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 650 · prototype

```
UE_API void FAnimNode_RigidBodyWithControl::UpdateWorldObjects(const FVector & LinearVel,const FVector & AngularVel,const float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0083.md#sym-82814)

Комментарий исходника

```
Update sim-space transforms of world objects
```

<a id="sym-83239"></a>

## FAnimNode_RigidBodyWithControl::RunPhysicsSimulation

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 653 · prototype

```
UE_API void FAnimNode_RigidBodyWithControl::RunPhysicsSimulation(float DeltaSeconds,const FVector & SimSpaceGravity)
```

[Разбор связанной реализации](symbols-0083.md#sym-82787)

Комментарий исходника

```
Advances the simulation by a given timestep
```

<a id="sym-83240"></a>

## FAnimNode_RigidBodyWithControl::FlushDeferredSimulationTask

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 656 · prototype

```
UE_API void FAnimNode_RigidBodyWithControl::FlushDeferredSimulationTask()
```

[Разбор связанной реализации](symbols-0083.md#sym-82788)

Комментарий исходника

```
Waits for the deferred simulation task to complete if it's not already finished
```

<a id="sym-83241"></a>

## FAnimNode_RigidBodyWithControl::DestroyPhysicsSimulation

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 659 · prototype

```
UE_API void FAnimNode_RigidBodyWithControl::DestroyPhysicsSimulation()
```

[Разбор связанной реализации](symbols-0083.md#sym-82789)

Комментарий исходника

```
Destroy the simulation and free related structures
```

<a id="sym-83242"></a>

## FAnimNode_RigidBodyWithControl::FBodyAnimData::FBodyAnimData

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 695 · function

```
FAnimNode_RigidBodyWithControl::FBodyAnimData::FBodyAnimData()
```

AST · строки 695–700

```
696 Инициализирует — : TransferedBoneAngularVelocity(ForceInit) , TransferedBoneLinearVelocity(ForceInitToZero) , bIsSimulated(false) , bBodyTransformInitialized(false)
700 Пустое тело функции.
```

<a id="sym-83243"></a>

## FAnimNode_RigidBodyWithControl::FWorldObject::FWorldObject

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 711 · function

```
FAnimNode_RigidBodyWithControl::FWorldObject::FWorldObject()
```

AST · строки 711–711

```
711 Инициализирует — : ActorHandle(nullptr), LastSeenTick(0), bExpired(false)
711 Пустое тело функции.
```

<a id="sym-83244"></a>

## FAnimNode_RigidBodyWithControl::FWorldObject::FWorldObject

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 712 · function

```
FAnimNode_RigidBodyWithControl::FWorldObject::FWorldObject(ImmediatePhysics::FActorHandle * InActorHandle,int32 InLastSeenTick,TWeakObjectPtr<UPrimitiveComponent> InComponent)
```

AST · строки 712–716

```
716 Инициализирует — : Component(InComponent), ActorHandle(InActorHandle), LastSeenTick(InLastSeenTick), bExpired(false)
716 Пустое тело функции.
```

<a id="sym-83245"></a>

## FAnimNode_RigidBodyWithControl::FClothCollider::FClothCollider

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/AnimNode_RigidBodyWithControl.h, строка 758 · function

```
FAnimNode_RigidBodyWithControl::FClothCollider::FClothCollider(ImmediatePhysics::FActorHandle * const InActorHandle,const USkeletalMeshComponent * const InSkeletalMeshComponent,const uint32 InBoneIndex)
```

AST · строки 758–765

```
762 Инициализирует — : ActorHandle(InActorHandle) , SkeletalMeshComponent(InSkeletalMeshComponent) , BoneIndex(InBoneIndex)
765 Пустое тело функции.
```

<a id="sym-83246"></a>

## FInitialPhysicsControl::FInitialPhysicsControl

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlActor.h, строка 19 · function

```
FInitialPhysicsControl::FInitialPhysicsControl()
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-83247"></a>

## FInitialBodyModifier::FInitialBodyModifier

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlActor.h, строка 72 · function

```
FInitialBodyModifier::FInitialBodyModifier()
```

AST · строки 72–72

```
72 Пустое тело функции.
```

<a id="sym-83248"></a>

## FInitialCharacterControls::FInitialCharacterControls

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlActor.h, строка 108 · prototype

```
FInitialCharacterControls::FInitialCharacterControls()
```

[Разбор связанной реализации](symbols-0083.md#sym-82821)

<a id="sym-83249"></a>

## FInitialCharacterControls::~FInitialCharacterControls

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlActor.h, строка 109 · prototype

```
FInitialCharacterControls::~FInitialCharacterControls()
```

[Разбор связанной реализации](symbols-0083.md#sym-82822)

<a id="sym-83250"></a>

## UPhysicsControlInitializerComponent::BeginPlay

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlActor.h, строка 140 · prototype

```
void UPhysicsControlInitializerComponent::BeginPlay()
```

[Разбор связанной реализации](symbols-0083.md#sym-82827)

<a id="sym-83251"></a>

## UPhysicsControlInitializerComponent::CreateControls

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlActor.h, строка 146 · prototype

```
void UPhysicsControlInitializerComponent::CreateControls(UPhysicsControlComponent * PhysicsControlComponent)
```

[Разбор связанной реализации](symbols-0083.md#sym-82826)

Комментарий исходника

```
This creates all the controls specified in the Initial properties. You can call it explicitly,
or you can opt to have it called at BeginPlay using CreateControlsAtBeginPlay.
```

<a id="sym-83252"></a>

## UPhysicsControlInitializerComponent::CreateInitialCharacterControls

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlActor.h, строка 169 · prototype

```
void UPhysicsControlInitializerComponent::CreateInitialCharacterControls(UPhysicsControlComponent * ControlComponent)
```

[Разбор связанной реализации](symbols-0083.md#sym-82823)

<a id="sym-83253"></a>

## UPhysicsControlInitializerComponent::CreateOrUpdateInitialControls

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlActor.h, строка 170 · prototype

```
void UPhysicsControlInitializerComponent::CreateOrUpdateInitialControls(UPhysicsControlComponent * ControlComponent)
```

[Разбор связанной реализации](symbols-0083.md#sym-82824)

<a id="sym-83254"></a>

## UPhysicsControlInitializerComponent::CreateOrUpdateInitialBodyModifiers

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlActor.h, строка 171 · prototype

```
void UPhysicsControlInitializerComponent::CreateOrUpdateInitialBodyModifiers(UPhysicsControlComponent * ControlComponent)
```

[Разбор связанной реализации](symbols-0083.md#sym-82825)

<a id="sym-83255"></a>

## UPhysicsControlAsset::UPhysicsControlAsset

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlAsset.h, строка 30 · prototype

```
UE_API UPhysicsControlAsset::UPhysicsControlAsset()
```

[Разбор связанной реализации](symbols-0083.md#sym-82831)

<a id="sym-83256"></a>

## UPhysicsControlAsset::DECLARE_EVENT_OneParam

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlAsset.h, строка 124 · prototype

```
UPhysicsControlAsset::DECLARE_EVENT_OneParam(FPhysicsControlAssetEditor,FOnControlAssetCompiled,bool)
```

Явное объявление · строки 124–124

```
Объявляет событие. Аргументы объявления — (FPhysicsControlAssetEditor,FOnControlAssetCompiled,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-83257"></a>

## UPhysicsControlAsset::OnControlAssetCompiled

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlAsset.h, строка 125 · function

```
FOnControlAssetCompiled & UPhysicsControlAsset::OnControlAssetCompiled()
```

Границы Ctags · строки 125–125

```
125 Возвращает OnControlAssetCompiledDelegate
```

<a id="sym-83258"></a>

## UPhysicsControlAsset::ShowCompiledData

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlAsset.h, строка 129 · prototype

```
UE_API void UPhysicsControlAsset::ShowCompiledData() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82832)

Комментарий исходника

```
Shows all the controls etc that would be made
```

<a id="sym-83259"></a>

## UPhysicsControlAsset::Compile

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlAsset.h, строка 134 · prototype

```
UE_API void UPhysicsControlAsset::Compile()
```

[Разбор связанной реализации](symbols-0083.md#sym-82833)

Комментарий исходника

```
Collapses inherited and authored profiles etc to make a profile asset that can be read without
need for subsequent processing.
```

<a id="sym-83260"></a>

## UPhysicsControlAsset::IsCompilationNeeded

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlAsset.h, строка 139 · prototype

```
UE_API bool UPhysicsControlAsset::IsCompilationNeeded() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82834)

Комментарий исходника

```
Returns true if compilation would change any of our compiled data. Note that this is potentially slow as
it simply compiles and compares the result with the data we already have.
```

<a id="sym-83261"></a>

## UPhysicsControlAsset::GetDirtyProfiles

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlAsset.h, строка 143 · prototype

```
UE_API TArray<FName> UPhysicsControlAsset::GetDirtyProfiles() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82836)

Комментарий исходника

```
Returns a list of all the profiles that need compilation
```

<a id="sym-83262"></a>

## UPhysicsControlAsset::IsSetupDirty

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlAsset.h, строка 147 · prototype

```
UE_API bool UPhysicsControlAsset::IsSetupDirty() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82835)

Комментарий исходника

```
Returns true if the setup data need compilation such that the controls etc need to be re-initialized.
```

<a id="sym-83263"></a>

## UPhysicsControlAsset::GetCharacterSetupData

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlAsset.h, строка 151 · prototype

```
UE_API FPhysicsControlCharacterSetupData UPhysicsControlAsset::GetCharacterSetupData() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82837)

Комментарий исходника

```
Combines and returns data from our parent and ourself
```

<a id="sym-83264"></a>

## UPhysicsControlAsset::GetAdditionalControlsAndModifiers

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlAsset.h, строка 154 · prototype

```
UE_API FPhysicsControlAndBodyModifierCreationDatas UPhysicsControlAsset::GetAdditionalControlsAndModifiers() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82838)

Комментарий исходника

```
Combines and returns data from our parent and ourself
```

<a id="sym-83265"></a>

## UPhysicsControlAsset::GetAdditionalSets

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlAsset.h, строка 157 · prototype

```
UE_API FPhysicsControlSetUpdates UPhysicsControlAsset::GetAdditionalSets() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82839)

Комментарий исходника

```
Combines and returns data from our parent and ourself
```

<a id="sym-83266"></a>

## UPhysicsControlAsset::GetInitialControlAndModifierUpdates

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlAsset.h, строка 160 · prototype

```
UE_API TArray<FPhysicsControlControlAndModifierUpdates> UPhysicsControlAsset::GetInitialControlAndModifierUpdates() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82840)

Комментарий исходника

```
Combines and returns data from our parent and ourself
```

<a id="sym-83267"></a>

## UPhysicsControlAsset::GetProfiles

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlAsset.h, строка 163 · prototype

```
UE_API TMap<FName,FPhysicsControlControlAndModifierUpdates> UPhysicsControlAsset::GetProfiles() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82841)

Комментарий исходника

```
Combines and returns data from our parent and ourself
```

<a id="sym-83268"></a>

## UPhysicsControlAsset::SetPreviewMesh

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlAsset.h, строка 173 · prototype

```
UE_API void UPhysicsControlAsset::SetPreviewMesh(USkeletalMesh * PreviewMesh,bool bMarkAsDirty=true)
```

[Разбор связанной реализации](symbols-0083.md#sym-82845)

Комментарий исходника

```
IInterface_PreviewMeshProvider interface
```

<a id="sym-83269"></a>

## UPhysicsControlAsset::GetPreviewMesh

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlAsset.h, строка 174 · prototype

```
UE_API USkeletalMesh * UPhysicsControlAsset::GetPreviewMesh() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82846)

<a id="sym-83270"></a>

## UPhysicsControlAsset::GetPhysicsAsset

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlAsset.h, строка 179 · prototype

```
UE_API UPhysicsAsset * UPhysicsControlAsset::GetPhysicsAsset() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82842)

Комментарий исходника

```
This loads the asset if necessary
```

<a id="sym-83271"></a>

## UPhysicsControlAsset::SetPhysicsAsset

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlAsset.h, строка 180 · prototype

```
UE_API void UPhysicsControlAsset::SetPhysicsAsset(UPhysicsAsset * InPhysicsAsset)
```

[Разбор связанной реализации](symbols-0083.md#sym-82843)

<a id="sym-83272"></a>

## UPhysicsControlAsset::GetPreviewMeshPropertyName

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlAsset.h, строка 182 · prototype

```
UE_API const FName UPhysicsControlAsset::GetPreviewMeshPropertyName()
```

[Разбор связанной реализации](symbols-0083.md#sym-82844)

<a id="sym-83273"></a>

## UPhysicsControlBPLibrary::AddControlParameters

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlBPLibrary.h, строка 32 · prototype

```
void UPhysicsControlBPLibrary::AddControlParameters(FPhysicsControlControlAndModifierParameters & InParameters,FPhysicsControlControlAndModifierParameters & OutParameters,const FName Name,const FPhysicsControlSparseData & ControlData)
```

[Разбор связанной реализации](symbols-0083.md#sym-82855)

Комментарий исходника

```
Add a single control parameter to a container of parameters.
```

<a id="sym-83274"></a>

## UPhysicsControlBPLibrary::AddMultipleControlParameters

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlBPLibrary.h, строка 40 · prototype

```
void UPhysicsControlBPLibrary::AddMultipleControlParameters(FPhysicsControlControlAndModifierParameters & InParameters,FPhysicsControlControlAndModifierParameters & OutParameters,const TArray<FName> & Names,const FPhysicsControlSparseData & ControlData)
```

[Разбор связанной реализации](symbols-0083.md#sym-82856)

Комментарий исходника

```
Add an array of control parameters (all with the same data) to a container of parameters.
```

<a id="sym-83275"></a>

## UPhysicsControlBPLibrary::AddModifierParameters

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlBPLibrary.h, строка 48 · prototype

```
void UPhysicsControlBPLibrary::AddModifierParameters(FPhysicsControlControlAndModifierParameters & InParameters,FPhysicsControlControlAndModifierParameters & OutParameters,const FName Name,const FPhysicsControlModifierSparseData & ModifierData)
```

[Разбор связанной реализации](symbols-0083.md#sym-82857)

Комментарий исходника

```
Add a single body modifier parameter to a container of parameters.
```

<a id="sym-83276"></a>

## UPhysicsControlBPLibrary::AddMultipleModifierParameters

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlBPLibrary.h, строка 56 · prototype

```
void UPhysicsControlBPLibrary::AddMultipleModifierParameters(FPhysicsControlControlAndModifierParameters & InParameters,FPhysicsControlControlAndModifierParameters & OutParameters,const TArray<FName> & Names,const FPhysicsControlModifierSparseData & ModifierData)
```

[Разбор связанной реализации](symbols-0083.md#sym-82858)

Комментарий исходника

```
Add an array of body modifier parameters to a container of parameter.
```

<a id="sym-83277"></a>

## UPhysicsControlBPLibrary::BlendParameters

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlBPLibrary.h, строка 65 · prototype

```
void UPhysicsControlBPLibrary::BlendParameters(FPhysicsControlControlAndModifierParameters & InParametersA,FPhysicsControlControlAndModifierParameters & InParametersB,const float InInterpolationWeight,FPhysicsControlControlAndModifierParameters & OutParameters)
```

[Разбор связанной реализации](symbols-0083.md#sym-82859)

Комментарий исходника

```
Returns the linear interpolation of two sets of parameters. Any parameters that exist in one
of the input sets but not the other will be added to the output with a weight of 1.
```

<a id="sym-83278"></a>

## UPhysicsControlBPLibrary::BlendControlParametersThroughSet

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlBPLibrary.h, строка 77 · prototype

```
void UPhysicsControlBPLibrary::BlendControlParametersThroughSet(FPhysicsControlControlAndModifierParameters & InParameters,const FPhysicsControlNamedControlParameters & InStartControlParameters,const FPhysicsControlNamedControlParameters & InEndControlParameters,const TArray<FName> & ControlNames,FPhysicsControlControlAndModifierParameters & OutParameters)
```

[Разбор связанной реализации](symbols-0083.md#sym-82860)

Комментарий исходника

```
Adds control parameters to the output parameters for each control name in the supplied array.
The values in each control parameters added will be a linear interpolation of the two
supplied Parameters, blending from the start parameters to the end parameters across the
elements in the array. Note that this is most likely only useful when the control names are
in order - for example going down a limb.
```

<a id="sym-83279"></a>

## UPhysicsControlBPLibrary::BlendModifierParametersThroughSet

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlBPLibrary.h, строка 90 · prototype

```
void UPhysicsControlBPLibrary::BlendModifierParametersThroughSet(FPhysicsControlControlAndModifierParameters & InParameters,const FPhysicsControlNamedModifierParameters & InStartModifierParameters,const FPhysicsControlNamedModifierParameters & InEndModifierParameters,const TArray<FName> & ModifierNames,FPhysicsControlControlAndModifierParameters & OutParameters)
```

[Разбор связанной реализации](symbols-0083.md#sym-82861)

Комментарий исходника

```
Adds body modifier parameters to the output parameters for each modifier name in the supplied
array. The values in each modifier parameters added will be a linear interpolation of the two
supplied parameters, blending from the start parameters to the end parameters across the
elements in the array. Note that this is most likely only useful when the modifier names are
in order - for example going down a limb.
```

<a id="sym-83280"></a>

## UPhysicsControlBPLibrary::ConvertToRigidBodyWithControl

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlBPLibrary.h, строка 99 · prototype

```
FRigidBodyWithControlReference UPhysicsControlBPLibrary::ConvertToRigidBodyWithControl(const FAnimNodeReference & Node,EAnimNodeReferenceConversionResult & Result)
```

[Разбор связанной реализации](symbols-0083.md#sym-82862)

Комментарий исходника

```
Get a Rigid Body With Control node reference from an anim node reference
```

<a id="sym-83281"></a>

## UPhysicsControlBPLibrary::ConvertToRigidBodyWithControlPure

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlBPLibrary.h, строка 105 · function

```
void UPhysicsControlBPLibrary::ConvertToRigidBodyWithControlPure(const FAnimNodeReference & Node,FRigidBodyWithControlReference & RigidBodyWithControl,bool & Result)
```

AST · строки 105–113

```
110 Объявляет — EAnimNodeReferenceConversionResult ConversionResult;
111 Записывает в RigidBodyWithControl значение ConvertToRigidBodyWithControl(Node, ConversionResult)
112 Записывает в Result значение (ConversionResult == EAnimNodeReferenceConversionResult::Succeeded)
```

<a id="sym-83282"></a>

## UPhysicsControlBPLibrary::SetOverridePhysicsAsset

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlBPLibrary.h, строка 117 · prototype

```
FRigidBodyWithControlReference UPhysicsControlBPLibrary::SetOverridePhysicsAsset(const FRigidBodyWithControlReference & Node,UPhysicsAsset * PhysicsAsset)
```

[Разбор связанной реализации](symbols-0083.md#sym-82863)

Комментарий исходника

```
Set the physics asset on the Rigid Body With Control anim graph node.
```

<a id="sym-83283"></a>

## UPhysicsControlBPLibrary::GetControlNamesInSet

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlBPLibrary.h, строка 121 · prototype

```
TArray<FName> UPhysicsControlBPLibrary::GetControlNamesInSet(const FRigidBodyWithControlReference & RigidBodyWithControl,const FName SetName)
```

[Разбор связанной реализации](symbols-0083.md#sym-82865)

Комментарий исходника

```
Get the names of all the controls in a specified set managed by this Rigid Body With Control node.
```

<a id="sym-83284"></a>

## UPhysicsControlBPLibrary::GetBodyModifierNamesInSet

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlBPLibrary.h, строка 128 · prototype

```
TArray<FName> UPhysicsControlBPLibrary::GetBodyModifierNamesInSet(const FRigidBodyWithControlReference & RigidBodyWithControl,const FName SetName)
```

[Разбор связанной реализации](symbols-0083.md#sym-82866)

Комментарий исходника

```
Get the names of all the body modifiers in a specified set managed by this Rigid Body With
Control node.
```

<a id="sym-83285"></a>

## UPhysicsControlBPLibrary::DisableCollisionBetweenBodies

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlBPLibrary.h, строка 146 · prototype

```
bool UPhysicsControlBPLibrary::DisableCollisionBetweenBodies(UPrimitiveComponent * FirstComponent,const FName FirstBoneName,UPrimitiveComponent * SecondComponent,const FName SecondBoneName)
```

[Разбор связанной реализации](symbols-0083.md#sym-82869)

Комментарий исходника

```
Disables collision between two physics bodies at runtime. Works for two bones on the same
skeletal mesh, a skeletal-mesh bone vs. a separate primitive, or two unrelated primitives.

Notes:
- Both bodies must be in the same physics scene / solver.
- Both bodies must be dynamic or kinematic; static particles are not supported by the
underlying Chaos ignore-collision manager.
- The effect is transient: it does not survive body re-creation (LOD swap, SetSkeletalMesh,
SetPhysicsAsset, physics-state teardown). To restore the disable after such an event, call
the function again.

Returns true on success; false on validation failure (null component, missing bone,
mismatched solvers, static body, etc.) - a warning is logged in that case.
```

<a id="sym-83286"></a>

## UPhysicsControlBPLibrary::EnableCollisionBetweenBodies

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlBPLibrary.h, строка 166 · prototype

```
bool UPhysicsControlBPLibrary::EnableCollisionBetweenBodies(UPrimitiveComponent * FirstComponent,const FName FirstBoneName,UPrimitiveComponent * SecondComponent,const FName SecondBoneName)
```

[Разбор связанной реализации](symbols-0083.md#sym-82871)

Комментарий исходника

```
Re-enables collision between two physics bodies that was previously suppressed by
DisableCollisionBetweenBodies. Works for two bones on the same skeletal mesh, a
skeletal-mesh bone vs. a separate primitive, or two unrelated primitives. Calling this for
a pair that is not currently disabled is a no-op.

Notes:
- Both bodies must be in the same physics scene / solver.
- Both bodies must be dynamic or kinematic; static particles are not supported by the
underlying Chaos ignore-collision manager.
- Body re-creation (LOD swap, SetSkeletalMesh, SetPhysicsAsset, physics-state teardown)
already restores default collision, so this call is only needed to undo a still-live
DisableCollisionBetweenBodies.

Returns true on success; false on validation failure (null component, missing bone,
mismatched solvers, static body, etc.) - a warning is logged in that case.
```

<a id="sym-83287"></a>

## UPhysicsControlBPLibrary::DisableCollisionBetweenBodyArrays

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlBPLibrary.h, строка 181 · prototype

```
bool UPhysicsControlBPLibrary::DisableCollisionBetweenBodyArrays(UPrimitiveComponent * FirstComponent,const TArray<FName> & FirstBoneNames,UPrimitiveComponent * SecondComponent,const TArray<FName> & SecondBoneNames)
```

[Разбор связанной реализации](symbols-0083.md#sym-82873)

Комментарий исходника

```
Bulk variant of DisableCollisionBetweenBodies. Disables collision for every
(FirstBoneNames[i], SecondBoneNames[j]) combination in a single call. An empty bone array, or
if the bone name is blank/None, means "use the component's single body" (e.g. for a
static-mesh component) and is treated as a one-element array of NAME_None. Self-pairs (the
same body on both sides) are skipped. See DisableCollisionBetweenBodies for the constraints
that apply per pair.

Returns true only when every pair was applied successfully. Per-pair validation failures log
a warning and are skipped. The remaining valid pairs are still applied, and the return value
is false to signal partial application.
```

<a id="sym-83288"></a>

## UPhysicsControlBPLibrary::EnableCollisionBetweenBodyArrays

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlBPLibrary.h, строка 196 · prototype

```
bool UPhysicsControlBPLibrary::EnableCollisionBetweenBodyArrays(UPrimitiveComponent * FirstComponent,const TArray<FName> & FirstBoneNames,UPrimitiveComponent * SecondComponent,const TArray<FName> & SecondBoneNames)
```

[Разбор связанной реализации](symbols-0083.md#sym-82875)

Комментарий исходника

```
Bulk variant of EnableCollisionBetweenBodies. Re-enables collision for every
(FirstBoneNames[i], SecondBoneNames[j]) combination in a single call. An empty bone array, or
if the bone name is blank/None, means "use the component's single body" (e.g. for a
static-mesh component) and is treated as a one-element array of NAME_None. Self-pairs and
pairs that aren't currently disabled are no-ops. See EnableCollisionBetweenBodies for the
constraints that apply per pair.

Returns true only when every pair was applied successfully. Per-pair validation failures log
a warning and are skipped. The remaining valid pairs are still applied, and the return value
is false to signal partial application.
```

<a id="sym-83289"></a>

## UPhysicsControlComponent::UpdateTargetCaches

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 70 · prototype

```
UE_API void UPhysicsControlComponent::UpdateTargetCaches(float DeltaTime)
```

[Разбор связанной реализации](symbols-0083.md#sym-82883)

Комментарий исходника

```
Allows manual ticking so that your code can run in between updating the target caches and updating
the controls. This allows you to read the targets coming from animation and use those values to
create your own controls etc.

To use this function, you should disable ticking of the Physics Control Component, and ensure that the
relevant Skeletal Mesh Component (if being used) has ticked, using a tick prerequisite. Then explicitly
call (in order) UpdateTargetCaches and UpdateControls as you process your tick.
```

<a id="sym-83290"></a>

## UPhysicsControlComponent::UpdateControls

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 80 · prototype

```
UE_API void UPhysicsControlComponent::UpdateControls(float DeltaTime)
```

[Разбор связанной реализации](symbols-0083.md#sym-82884)

Комментарий исходника

```
Allows manual ticking so that your code can run in between updating the target caches and updating
the controls and body modifiers. This allows you to read the targets coming from animation and use
those values to create your own controls etc.

To use this function, you should disable ticking of the Physics Control Component, and ensure that the
relevant Skeletal Mesh Component (if being used) has ticked, using a tick prerequisite. Then explicitly
call (in order) UpdateTargetCaches and UpdateControls as you process your tick.
```

<a id="sym-83291"></a>

## UPhysicsControlComponent::CreateControl

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 91 · prototype

```
UE_API FName UPhysicsControlComponent::CreateControl(UPrimitiveComponent * ParentComponent,FName ParentBoneName,UPrimitiveComponent * ChildComponent,const FName ChildBoneName,const FPhysicsControlData ControlData,const FPhysicsControlTarget ControlTarget,FName Set,FString NamePrefix=TEXT (""))
```

[Разбор связанной реализации](symbols-0083.md#sym-82887)

Комментарий исходника

```
Creates a new control for mesh components

@param ControlData   Describes the initial strength etc of the new control
@param ControlTarget Describes the initial target for the new control
@param Set Which set to include the control in (optional). Note that it automatically
gets added to the set "All"
@param NamePrefix Optional string that is prefixed to the control that is created.
@return The name of the new control
```

<a id="sym-83292"></a>

## UPhysicsControlComponent::CreateNamedControl

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 111 · prototype

```
UE_API bool UPhysicsControlComponent::CreateNamedControl(FName Name,UPrimitiveComponent * ParentComponent,const FName ParentBoneName,UPrimitiveComponent * ChildComponent,const FName ChildBoneName,const FPhysicsControlData ControlData,const FPhysicsControlTarget ControlTarget,const FName Set)
```

[Разбор связанной реализации](symbols-0083.md#sym-82888)

Комментарий исходника

```
Creates a new control for mesh components

@param Name The name of the control that will be created. Creation will fail if this name is already in use.
@param ControlData   Describes the initial strength etc of the new control
@param ControlTarget Describes the initial target for the new control
@param Set Which set to include the control in (optional). Note that it automatically
gets added to the set "All"
@return True if a new control was created, false if a control of the specified name already exists
```

<a id="sym-83293"></a>

## UPhysicsControlComponent::CreateControlsFromSkeletalMeshBelow

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 132 · prototype

```
UE_API TArray<FName> UPhysicsControlComponent::CreateControlsFromSkeletalMeshBelow(USkeletalMeshComponent * SkeletalMeshComponent,const FName BoneName,const bool bIncludeSelf,const EPhysicsControlType ControlType,const FPhysicsControlData ControlData,const FName Set)
```

[Разбор связанной реализации](symbols-0083.md#sym-82889)

Комментарий исходника

```
Creates a collection of controls controlling a skeletal mesh

@param SkeletalMeshComponent The skeletal mesh which will have controls
@param BoneName The name of the bone below which controls should be created. Each bone will be the child in a control
@param bIncludeSelf Whether or not to include BoneName when creating controls
@param ControlType What type of control to create. This determines what the parent will be for each control
@param ControlData   Describes the initial strength etc of the new control
@param Set Which set to include the control in (optional). Note that it automatically
gets added to the set "All"
@return An array of the controls that have been created
```

<a id="sym-83294"></a>

## UPhysicsControlComponent::CreateControlsFromSkeletalMeshAndConstraintProfileBelow

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 161 · prototype

```
UE_API TArray<FName> UPhysicsControlComponent::CreateControlsFromSkeletalMeshAndConstraintProfileBelow(USkeletalMeshComponent * SkeletalMeshComponent,const FName BoneName,const bool bIncludeSelf,const FName ConstraintProfile,const FName Set,const bool bEnabled=true)
```

[Разбор связанной реализации](symbols-0083.md#sym-82891)

Комментарий исходника

```
Creates a collection of ParentSpace controls controlling a skeletal mesh, initializing
them with a constraint profile

@param SkeletalMeshComponent The skeletal mesh which will have controls
@param BoneName The name of the bone below which controls should be created. Each bone will be the child in a control
@param bIncludeSelf Whether or not to include BoneName when creating controls
@param ConstraintProfile The constraint profile to use for initializing the control strength and
damping (etc) parameters. Note that the controls will all be created in "parent space"
- i.e. with each part controlled relative to its parent. The strength and damping will
be taken from the values that the relevant joint in the physics asset would have given
the constraint profile (or the default profile if it can't be found) - though they will
not match exactly if the linear drive and different x/y/z values, or if the angular drive
was using twist/swing instead of slerp. Note also that the joint constraints do not use
the animation velocity as a target, so when creating controls in this way the control
will set the skeletal animation velocity multiplier to zero.
@param Set Which set to include the control in (optional). Note that it automatically
gets added to the set "All"
@param bEnabled If true then the control will be enabled immediately. If false you will need to call
SetControlEnabled(true) in order to enable it.
@return An array of the controls that have been created
```

<a id="sym-83295"></a>

## UPhysicsControlComponent::CreateControlsFromSkeletalMesh

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 179 · prototype

```
UE_API TArray<FName> UPhysicsControlComponent::CreateControlsFromSkeletalMesh(USkeletalMeshComponent * SkeletalMeshComponent,const TArray<FName> & BoneNames,const EPhysicsControlType ControlType,const FPhysicsControlData ControlData,const FName Set)
```

[Разбор связанной реализации](symbols-0083.md#sym-82893)

Комментарий исходника

```
Creates a collection of controls controlling a skeletal mesh

@param SkeletalMeshComponent The skeletal mesh which will have controls
@param BoneNames The names of bones for which controls should be created. Each bone will be the child in a control
@param ControlType What type of control to create. This determines what the parent will be for each control
@param ControlData   Describes the initial strength etc of the new control
@param Set Which set to include the control in (optional). Note that it automatically
gets added to the set "All"
@return An array of the controls that have been created
```

<a id="sym-83296"></a>

## UPhysicsControlComponent::CreateControlsFromSkeletalMeshAndConstraintProfile

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 206 · prototype

```
UE_API TArray<FName> UPhysicsControlComponent::CreateControlsFromSkeletalMeshAndConstraintProfile(USkeletalMeshComponent * SkeletalMeshComponent,const TArray<FName> & BoneNames,const FName ConstraintProfile,const FName Set,const bool bEnabled=true)
```

[Разбор связанной реализации](symbols-0083.md#sym-82894)

Комментарий исходника

```
Creates a collection of ParentSpace controls controlling a skeletal mesh, initializing them
with a constraint profile

@param SkeletalMeshComponent The skeletal mesh which will have controls
@param BoneNames The names of bones for which controls should be created. Each bone will be the child in a control
@param ConstraintProfile The constraint profile to use for initializing the control strength and
damping (etc) parameters. Note that the controls will all be created in "parent space"
- i.e. with each part controlled relative to its parent. The strength and damping will
be taken from the values that the relevant joint in the physics asset would have given
the constraint profile (or the default profile if it can't be found) - though they will
not match exactly if the linear drive and different x/y/z values, or if the angular drive
was using twist/swing instead of slerp. Note also that the joint constraints do not use
the animation velocity as a target, so when creating controls in this way the control
will set the skeletal animation velocity multiplier to zero.
@param Set Which set to include the control in (optional). Note that it automatically
gets added to the set "All"
@param bEnabled If true then the control will be enabled immediately. If false you will need to call
SetControlEnabled(true) in order to enable it.
@return An array of the controls that have been created
```

<a id="sym-83297"></a>

## UPhysicsControlComponent::GetLimbBonesFromSkeletalMesh

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 223 · prototype

```
UE_API TMap<FName,FPhysicsControlLimbBones> UPhysicsControlComponent::GetLimbBonesFromSkeletalMesh(USkeletalMeshComponent * SkeletalMeshComponent,const TArray<FPhysicsControlLimbSetupData> & LimbSetupData) const
```

[Разбор связанной реализации](symbols-0083.md#sym-82886)

Комментарий исходника

```
Calculates which bones belong to which limb in a skeletal mesh

@param SkeletalMeshComponent The skeletal mesh which will be analyzed
@param LimbSetupData This needs to be filled in with the list of limbs to "discover". Note that the
limbs should be listed starting at the "leaf" (i.e. outer) parts of the skeleton
first, typically finishing with the spine. In addition, the spine limb is typically
specified using the first spine bone, but flagging it to include its parent
(normally the pelvis).
@return A map of limb names to bones
```

<a id="sym-83298"></a>

## UPhysicsControlComponent::CreateControlsFromLimbBones

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 241 · prototype

```
UE_API TMap<FName,FPhysicsControlNames> UPhysicsControlComponent::CreateControlsFromLimbBones(FPhysicsControlNames & AllControls,const TMap<FName,FPhysicsControlLimbBones> & LimbBones,const EPhysicsControlType ControlType,const FPhysicsControlData ControlData,UPrimitiveComponent * WorldComponent=nullptr,FName WorldBoneName=NAME_None,FString NamePrefix=TEXT (""))
```

[Разбор связанной реализации](symbols-0083.md#sym-82895)

Комментарий исходника

```
Creates a collection of controls controlling a skeletal mesh, grouped together in limbs

@param AllControls A single container for all the controls that have been created
@param LimbBones A map relating the limbs and the bones that they contain. Typically create this
using GetLimbBonesFromSkeletalMesh
@param ControlType What type of control to create. This determines what the parent will be for each control
@param ControlData Describes the initial strength etc of the new control
@param WorldComponent Optional component to use as the parent object for any "world-space" controls
that are created. Will be ignored if the controls being created are not world-space.
@param WorldBoneName Additional bone name to identify the world object if the WorldComponent is actually
a skeletal mesh component.
@param NamePrefix Optional string that is prefixed to each control that is created.
@return A map containing the controls for each limb
```

<a id="sym-83299"></a>

## UPhysicsControlComponent::CreateControlsFromLimbBonesAndConstraintProfile

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 269 · prototype

```
UE_API TMap<FName,FPhysicsControlNames> UPhysicsControlComponent::CreateControlsFromLimbBonesAndConstraintProfile(FPhysicsControlNames & AllControls,const TMap<FName,FPhysicsControlLimbBones> & LimbBones,const FName ConstraintProfile,const bool bEnabled=true)
```

[Разбор связанной реализации](symbols-0083.md#sym-82896)

Комментарий исходника

```
Creates a collection of ParentSpace controls controlling a skeletal mesh, grouped together in limbs, initializing
them with a constraint profile

@param AllControls A single container for all the controls that have been created
@param LimbBones A map relating the limbs and the bones that they contain. Typically create this
using GetLimbBonesFromSkeletalMesh
@param ConstraintProfile The constraint profile to use for initializing the control strength and
damping (etc) parameters. Note that the controls will all be created in "parent space"
- i.e. with each part controlled relative to its parent. The strength and damping will
be taken from the values that the relevant joint in the physics asset would have given
the constraint profile (or the default profile if it can't be found) - though they will
not match exactly if the linear drive and different x/y/z values, or if the angular drive
was using twist/swing instead of slerp. Note also that the joint constraints do not use
the animation velocity as a target, so when creating controls in this way the control
will set the skeletal animation velocity multiplier to zero.
@param bEnabled If true then the control will be enabled immediately. If false you will need to call
SetControlEnabled(true) in order to enable it.
@return A map containing the controls for each limb
```

<a id="sym-83300"></a>

## UPhysicsControlComponent::DestroyAllControlsAndBodyModifiers

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 277 · prototype

```
UE_API void UPhysicsControlComponent::DestroyAllControlsAndBodyModifiers()
```

[Разбор связанной реализации](symbols-0083.md#sym-82897)

Комментарий исходника

```
Destroys all controls and body modifiers
```

<a id="sym-83301"></a>

## UPhysicsControlComponent::DestroyControl

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 287 · prototype

```
UE_API bool UPhysicsControlComponent::DestroyControl(const FName Name,const bool bApplyToControlsWithName=true,const bool bApplyToSetsWithName=true)
```

[Разбор связанной реализации](symbols-0083.md#sym-82898)

Комментарий исходника

```
Destroys a control or controls in a set
Standard set names will include "All", "WorldSpace", "ParentSpace" and things like "WorldSpace_ArmLeft",
depending on how controls have been created.

@param Name The name of the control or set of controls to destroy.
@param bApplyToControlsWithName If true, then controls with the name will be modified
@param bApplyToSetsWithName If true, then controls in sets with the name will be modified
```

<a id="sym-83302"></a>

## UPhysicsControlComponent::DestroyControls

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 299 · prototype

```
UE_API bool UPhysicsControlComponent::DestroyControls(const TArray<FName> & Names,const bool bApplyToControlsWithName=true,const bool bApplyToSetsWithName=true)
```

[Разбор связанной реализации](symbols-0083.md#sym-82899)

Комментарий исходника

```
Destroys all controls or sets of controls
Standard set names will include "All", "WorldSpace", "ParentSpace" and things like "WorldSpace_ArmLeft",
depending on how controls have been created.

@param Names The names of the controls or sets of controls to destroy. Note that if you have these
in a FPhysicsControlNameArray then it can be split.
@param bApplyToControlsWithName If true, then controls with the name will be modified
@param bApplyToSetsWithName If true, then controls in sets with the name will be modified
```

<a id="sym-83303"></a>

## UPhysicsControlComponent::DestroyControlsInSet

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 307 · prototype

```
UE_API bool UPhysicsControlComponent::DestroyControlsInSet(const FName Set)
```

[Разбор связанной реализации](symbols-0083.md#sym-82900)

Комментарий исходника

```
Destroys all controls in a set

@param Set The set of controls to use to destroy. Standard sets will include "All", "WorldSpace",
"ParentSpace" and things like "WorldSpace_ArmLeft", depending on how controls have been created.
```

<a id="sym-83304"></a>

## UPhysicsControlComponent::SetControlParent

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 317 · prototype

```
UE_API bool UPhysicsControlComponent::SetControlParent(const FName Name,UPrimitiveComponent * ParentComponent,const FName ParentBoneName,const bool bApplyToControlsWithName=true,const bool bApplyToSetsWithName=true)
```

[Разбор связанной реализации](symbols-0083.md#sym-82904)

Комментарий исходника

```
Updates the parent object part of a control or controls in a set. Note that this won't change
the name of the control (which may subsequently be misleading), or any set it is included in, etc.
Standard set names will include "All", "WorldSpace", "ParentSpace" and things like "WorldSpace_ArmLeft",
depending on how controls have been created.

@param bApplyToControlsWithName If true, then controls with the name will be modified
@param bApplyToSetsWithName If true, then controls in sets with the name will be modified
```

<a id="sym-83305"></a>

## UPhysicsControlComponent::SetControlParents

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 329 · prototype

```
UE_API bool UPhysicsControlComponent::SetControlParents(const TArray<FName> & Names,UPrimitiveComponent * ParentComponent,const FName ParentBoneName,const bool bApplyToControlsWithName=true,const bool bApplyToSetsWithName=true)
```

[Разбор связанной реализации](symbols-0083.md#sym-82905)

Комментарий исходника

```
Updates the parent object part of controls or controls in a set. Note that this won't change
the name of the controls (which may subsequently be misleading), or any set they are included in, etc.
Standard set names will include "All", "WorldSpace", "ParentSpace" and things like "WorldSpace_ArmLeft",
depending on how controls have been created.

@param bApplyToControlsWithName If true, then controls with the name will be modified
@param bApplyToSetsWithName If true, then controls in sets with the name will be modified
```

<a id="sym-83306"></a>

## UPhysicsControlComponent::SetControlParentsInSet

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 334 · prototype

```
UE_API bool UPhysicsControlComponent::SetControlParentsInSet(const FName Set,UPrimitiveComponent * ParentComponent,const FName ParentBoneName)
```

[Разбор связанной реализации](symbols-0083.md#sym-82906)

<a id="sym-83307"></a>

## UPhysicsControlComponent::SetControlData

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 349 · prototype

```
UE_API bool UPhysicsControlComponent::SetControlData(const FName Name,const FPhysicsControlData ControlData,const bool bApplyToControlsWithName=true,const bool bApplyToSetsWithName=true)
```

[Разбор связанной реализации](symbols-0083.md#sym-82907)

Комментарий исходника

```
Modifies an existing control data in a control or controls in a set - i.e. the strengths
etc of the control driving towards the target
Standard set names will include "All", "WorldSpace", "ParentSpace" and things like "WorldSpace_ArmLeft",
depending on how controls have been created.

@param Name The name of the control or set of controls to update.
@param ControlData The new control data
@param bApplyToControlsWithName If true, then controls with the name will be modified
@param bApplyToSetsWithName If true, then controls in sets with the name will be modified
```

<a id="sym-83308"></a>

## UPhysicsControlComponent::SetControlDatas

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 364 · prototype

```
UE_API bool UPhysicsControlComponent::SetControlDatas(const TArray<FName> & Names,const FPhysicsControlData ControlData,const bool bApplyToControlsWithName=true,const bool bApplyToSetsWithName=true)
```

[Разбор связанной реализации](symbols-0083.md#sym-82908)

Комментарий исходника

```
Modifies existing control data in controls or controls in sets - i.e. the strengths
etc of the controls driving towards the targets
Standard set names will include "All", "WorldSpace", "ParentSpace" and things like "WorldSpace_ArmLeft",
depending on how controls have been created.

@param Names The names of the controls or sets of controls to update. Note that if you have
these in a FPhysicsControlNameArray then it can be split.
@param ControlData The new control data
@param bApplyToControlsWithName If true, then controls with the name will be modified
@param bApplyToSetsWithName If true, then controls in sets with the name will be modified
```

<a id="sym-83309"></a>

## UPhysicsControlComponent::SetControlDatasInSet

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 374 · prototype

```
UE_API bool UPhysicsControlComponent::SetControlDatasInSet(const FName Set,const FPhysicsControlData ControlData)
```

[Разбор связанной реализации](symbols-0083.md#sym-82909)

Комментарий исходника

```
Modifies existing control data - i.e. the strengths etc of the controls driving towards the targets

@param Set The set of controls to update. Standard sets will include "All", "WorldSpace",
"ParentSpace" and things like "WorldSpace_ArmLeft", depending on how controls have been created.
@param ControlData The new control data
```

<a id="sym-83310"></a>

## UPhysicsControlComponent::SetControlSparseData

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 386 · prototype

```
UE_API bool UPhysicsControlComponent::SetControlSparseData(const FName Name,const FPhysicsControlSparseData ControlData,const bool bApplyToControlsWithName=true,const bool bApplyToSetsWithName=true)
```

[Разбор связанной реализации](symbols-0083.md#sym-82910)

Комментарий исходника

```
Modifies an existing control data in a control or controls in a set - i.e. the strengths
etc of the control driving towards the target
Standard set names will include "All", "WorldSpace", "ParentSpace" and things like "WorldSpace_ArmLeft",
depending on how controls have been created.

@param Name The name of the control or set of controls to update.
@param ControlData The new control data
@param bApplyToControlsWithName If true, then controls with the name will be modified
@param bApplyToSetsWithName If true, then controls in sets with the name will be modified
```

<a id="sym-83311"></a>

## UPhysicsControlComponent::SetControlSparseDatas

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 401 · prototype

```
UE_API bool UPhysicsControlComponent::SetControlSparseDatas(const TArray<FName> & Names,const FPhysicsControlSparseData ControlData,const bool bApplyToControlsWithName=true,const bool bApplyToSetsWithName=true)
```

[Разбор связанной реализации](symbols-0083.md#sym-82911)

Комментарий исходника

```
Modifies existing control data in controls or controls in sets - i.e. the strengths
etc of the controls driving towards the targets
Standard set names will include "All", "WorldSpace", "ParentSpace" and things like "WorldSpace_ArmLeft",
depending on how controls have been created.

@param Names The names of the controls or sets of controls to update. Note that if you have
these in a FPhysicsControlNameArray then it can be split.
@param ControlData The new control data
@param bApplyToControlsWithName If true, then controls with the name will be modified
@param bApplyToSetsWithName If true, then controls in sets with the name will be modified
```

<a id="sym-83312"></a>

## UPhysicsControlComponent::SetControlSparseDatasInSet

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 411 · prototype

```
UE_API bool UPhysicsControlComponent::SetControlSparseDatasInSet(const FName Set,const FPhysicsControlSparseData ControlData)
```

[Разбор связанной реализации](symbols-0083.md#sym-82912)

Комментарий исходника

```
Modifies existing control data - i.e. the strengths etc of the controls driving towards the targets

@param Set The set of controls to update. Standard sets will include "All", "WorldSpace",
"ParentSpace" and things like "WorldSpace_ArmLeft", depending on how controls have been created.
@param ControlData The new control data
```

<a id="sym-83313"></a>

## UPhysicsControlComponent::SetControlMultiplier

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 423 · prototype

```
UE_API bool UPhysicsControlComponent::SetControlMultiplier(const FName Name,const FPhysicsControlMultiplier ControlMultiplier,const bool bEnableControl=true,const bool bApplyToControlsWithName=true,const bool bApplyToSetsWithName=true)
```

[Разбор связанной реализации](symbols-0083.md#sym-82913)

Комментарий исходника

```
Modifies existing control data in a control or controls in a set using the multipliers
Standard set names will include "All", "WorldSpace", "ParentSpace" and things like "WorldSpace_ArmLeft",
depending on how controls have been created.

@param Name The name of the control or set of controls to update.
@param ControlMultipliers The new control multipliers
@param bEnableControl Enables the control if it is currently disabled
@param bApplyToControlsWithName If true, then controls with the name will be modified
@param bApplyToSetsWithName If true, then controls in sets with the name will be modified
```

<a id="sym-83314"></a>

## UPhysicsControlComponent::SetControlMultipliers

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 438 · prototype

```
UE_API bool UPhysicsControlComponent::SetControlMultipliers(const TArray<FName> & Names,const FPhysicsControlMultiplier ControlMultiplier,const bool bEnableControl=true,const bool bApplyToControlsWithName=true,const bool bApplyToSetsWithName=true)
```

[Разбор связанной реализации](symbols-0083.md#sym-82914)

Комментарий исходника

```
Modifies existing control data in controls or controls in sets using the multipliers
Standard set names will include "All", "WorldSpace", "ParentSpace" and things like "WorldSpace_ArmLeft",
depending on how controls have been created.

@param Names The names of the controls or sets of controls to update. Note that if you have
these in a FPhysicsControlNameArray then it can be split.
@param ControlMultiplier The new control multiplier
@param bEnableControl Enables the controls if currently disabled
@param bApplyToControlsWithName If true, then controls with the name will be modified
@param bApplyToSetsWithName If true, then controls in sets with the name will be modified
```

<a id="sym-83315"></a>

## UPhysicsControlComponent::SetControlMultipliersInSet

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 449 · prototype

```
UE_API bool UPhysicsControlComponent::SetControlMultipliersInSet(const FName Set,const FPhysicsControlMultiplier ControlMultiplier,const bool bEnableControl=true)
```

[Разбор связанной реализации](symbols-0083.md#sym-82915)

Комментарий исходника

```
Modifies existing control data using the multipliers

@param Set The set of controls to update. Standard sets will include "All", "WorldSpace",
"ParentSpace" and things like "WorldSpace_ArmLeft", depending on how controls have been created.
@param ControlMultiplier The new control multiplier
@param bEnableControl Enables the controls if currently disabled
```

<a id="sym-83316"></a>

## UPhysicsControlComponent::SetControlSparseMultiplier

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 462 · prototype

```
UE_API bool UPhysicsControlComponent::SetControlSparseMultiplier(const FName Name,const FPhysicsControlSparseMultiplier ControlMultiplier,const bool bEnableControl=true,const bool bApplyToControlsWithName=true,const bool bApplyToSetsWithName=true)
```

[Разбор связанной реализации](symbols-0083.md#sym-82916)

Комментарий исходника

```
Modifies existing control data in a control or controls in a set using the multipliers
Standard set names will include "All", "WorldSpace", "ParentSpace" and things like "WorldSpace_ArmLeft",
depending on how controls have been created.

@param Name The name of the control or set of controls to update.
@param ControlMultipliers The new control multipliers
@param bEnableControl Enables the control if it is currently disabled
@param bApplyToControlsWithName If true, then controls with the name will be modified
@param bApplyToSetsWithName If true, then controls in sets with the name will be modified
```

<a id="sym-83317"></a>

## UPhysicsControlComponent::SetControlSparseMultipliers

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 477 · prototype

```
UE_API bool UPhysicsControlComponent::SetControlSparseMultipliers(const TArray<FName> & Names,const FPhysicsControlSparseMultiplier ControlMultiplier,const bool bEnableControl=true,const bool bApplyToControlsWithName=true,const bool bApplyToSetsWithName=true)
```

[Разбор связанной реализации](symbols-0083.md#sym-82917)

Комментарий исходника

```
Modifies existing control data in controls or controls in sets using the multipliers
Standard set names will include "All", "WorldSpace", "ParentSpace" and things like "WorldSpace_ArmLeft",
depending on how controls have been created.

@param Names The names of the controls or sets of controls to update. Note that if you have these in a
FPhysicsControlNameArray then it can be split.
@param ControlMultiplier The new control multiplier
@param bEnableControl Enables the controls if currently disabled
@param bApplyToControlsWithName If true, then controls with the name will be modified
@param bApplyToSetsWithName If true, then controls in sets with the name will be modified
```

<a id="sym-83318"></a>

## UPhysicsControlComponent::SetControlSparseMultipliersInSet

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 488 · prototype

```
UE_API bool UPhysicsControlComponent::SetControlSparseMultipliersInSet(const FName Set,const FPhysicsControlSparseMultiplier ControlMultiplier,const bool bEnableControl=true)
```

[Разбор связанной реализации](symbols-0083.md#sym-82918)

Комментарий исходника

```
Modifies existing control data using the multipliers

@param Set The set of controls to update. Standard sets will include "All", "WorldSpace",
"ParentSpace" and things like "WorldSpace_ArmLeft", depending on how controls have been created.
@param ControlMultiplier The new control multiplier
@param bEnableControl Enables the controls if currently disabled
```

<a id="sym-83319"></a>

## UPhysicsControlComponent::SetControlLinearData

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 507 · prototype

```
UE_API bool UPhysicsControlComponent::SetControlLinearData(const FName Name,const float Strength=1.0f,const float DampingRatio=1.0f,const float ExtraDamping=0.0f,const float MaxForce=0.0f,const bool bEnableControl=true,const bool bApplyToControlsWithName=true,const bool bApplyToSetsWithName=true)
```

[Разбор связанной реализации](symbols-0083.md#sym-82919)

Комментарий исходника

```
Modifies existing control's linear data in a control or controls in a set - i.e. the strengths
etc of the control driving towards the target
Standard set names will include "All", "WorldSpace", "ParentSpace" and things like "WorldSpace_ArmLeft",
depending on how controls have been created.

@param Name The name of the control or set of controls to update.
@param Strength The strength used to drive linear motion
@param DampingRatio The amount of damping associated with the linear strength. 1 Results in critically damped motion
@param ExtraDamping The amount of additional linear damping
@param MaxForce The maximum force used to drive the linear motion. Zero indicates no limit.
@param bEnableControl Enables the control if it is currently disabled
@param bApplyToControlsWithName If true, then controls with the name will be modified
@param bApplyToSetsWithName If true, then controls in sets with the name will be modified
```

<a id="sym-83320"></a>

## UPhysicsControlComponent::SetControlAngularData

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 531 · prototype

```
UE_API bool UPhysicsControlComponent::SetControlAngularData(const FName Name,const float Strength=1.0f,const float DampingRatio=1.0f,const float ExtraDamping=0.0f,const float MaxTorque=0.0f,const bool bEnableControl=true,const bool bApplyToControlsWithName=true,const bool bApplyToSetsWithName=true)
```

[Разбор связанной реализации](symbols-0083.md#sym-82920)

Комментарий исходника

```
Modifies existing control's angular data in a control or controls in a set - i.e. the strengths
etc of the control driving towards the target
Standard set names will include "All", "WorldSpace", "ParentSpace" and things like "WorldSpace_ArmLeft",
depending on how controls have been created.

@param Name The name of the control or set of controls to update.
@param Strength The strength used to drive angular motion
@param DampingRatio The amount of damping associated with the angular strength. 1 Results in critically damped motion
@param ExtraDamping The amount of additional angular damping
@param MaxTorque The maximum torque used to drive the angular motion. Zero indicates no limit.
@param bEnableControl Enables the control if it is currently disabled
@param bApplyToControlsWithName If true, then controls with the name will be modified
@param bApplyToSetsWithName If true, then controls in sets with the name will be modified
```

<a id="sym-83321"></a>

## UPhysicsControlComponent::SetControlPoint

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 547 · prototype

```
UE_API bool UPhysicsControlComponent::SetControlPoint(const FName Name,const FVector Position)
```

[Разбор связанной реализации](symbols-0083.md#sym-82921)

Комментарий исходника

```
Sets the point at which controls will "push" the child object.

@param Name The name of the control to update.
@param Position The position of the control point on the child mesh object (only relevant if that
object is in use and is being simulated)
```

<a id="sym-83322"></a>

## UPhysicsControlComponent::ResetControlPoint

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 553 · prototype

```
UE_API bool UPhysicsControlComponent::ResetControlPoint(const FName Name)
```

[Разбор связанной реализации](symbols-0083.md#sym-82922)

Комментарий исходника

```
Resets the control point to the center of mass of the mesh

@param Name The name of the control to update.
```

<a id="sym-83323"></a>

## UPhysicsControlComponent::SetControlTarget

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 566 · prototype

```
UE_API bool UPhysicsControlComponent::SetControlTarget(const FName Name,const FPhysicsControlTarget ControlTarget,const bool bEnableControl=true,const bool bApplyToControlsWithName=true,const bool bApplyToSetsWithName=true)
```

[Разбор связанной реализации](symbols-0083.md#sym-82923)

Комментарий исходника

```
Modifies an existing control target in a control or controls in a set - i.e. what it is driving
towards, relative to the parent object
Standard set names will include "All", "WorldSpace", "ParentSpace" and things like "WorldSpace_ArmLeft",
depending on how controls have been created.

@param Name The name of the control or set of controls to update.
@param ControlTarget The new target for the control
@param bEnableControl Enables the control if it is currently disabled
@param bApplyToControlsWithName If true, then controls with the name will be modified
@param bApplyToSetsWithName If true, then controls in sets with the name will be modified
```

<a id="sym-83324"></a>

## UPhysicsControlComponent::SetControlTargets

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 583 · prototype

```
UE_API bool UPhysicsControlComponent::SetControlTargets(const TArray<FName> & Names,const FPhysicsControlTarget ControlTarget,const bool bEnableControl=true,const bool bApplyToControlsWithName=true,const bool bApplyToSetsWithName=true)
```

[Разбор связанной реализации](symbols-0083.md#sym-82924)

Комментарий исходника

```
Modifies existing control targets in controls or controls in sets - i.e. what they are driving
towards, relative to the parent objects
Standard set names will include "All", "WorldSpace", "ParentSpace" and things like "WorldSpace_ArmLeft",
depending on how controls have been created.

@param Names The names of the controls or sets of controls to update. Note that if you have these in a
FPhysicsControlNameArray then it can be split.
@param ControlTarget The new target for the controls

@param bEnableControl Enables the controls if currently disabled
@param bApplyToControlsWithName If true, then controls with the name will be modified
@param bApplyToSetsWithName If true, then controls in sets with the name will be modified
```

<a id="sym-83325"></a>

## UPhysicsControlComponent::SetControlTargetsInSet

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 594 · prototype

```
UE_API bool UPhysicsControlComponent::SetControlTargetsInSet(const FName Set,const FPhysicsControlTarget ControlTarget,const bool bEnableControl=true)
```

[Разбор связанной реализации](symbols-0083.md#sym-82925)

Комментарий исходника

```
Modifies existing control targets - i.e. what they are driving towards, relative to the parent objects

@param Set The set of controls to update. Standard sets will include "All", "WorldSpace",
"ParentSpace" and things like "WorldSpace_ArmLeft", depending on how controls have been created.
@param ControlTarget The new target for the controls
@param bEnableControl Enables the controls if currently disabled
```

<a id="sym-83326"></a>

## UPhysicsControlComponent::SetControlTargetPositionAndOrientation

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 620 · prototype

```
UE_API bool UPhysicsControlComponent::SetControlTargetPositionAndOrientation(const FName Name,const FVector Position,const FRotator Orientation,const float VelocityDeltaTime,const bool bEnableControl=true,const bool bApplyControlPointToTarget=false,const bool bApplyToControlsWithName=true,const bool bApplyToSetsWithName=true)
```

[Разбор связанной реализации](symbols-0083.md#sym-82926)

Комментарий исходника

```
Modifies an existing control target in a control or controls in a set - i.e. what it is driving
towards, relative to the parent object
Standard set names will include "All", "WorldSpace", "ParentSpace" and things like "WorldSpace_ArmLeft",
depending on how controls have been created.

@param Name The name of the control or set of controls to update.
@param Position The new position target for the control
@param Orientation The new orientation target for the control
@param VelocityDeltaTime If non-zero, the target velocity will be calculated using the current target
position. If zero, the target velocity will be set to zero.
@param bEnableControl Enables the control if it is currently disabled
@param bApplyControlPointToTarget If true, then the target position/orientation is treated as
a "virtual" object, where the system attempts to move the object to match the pose of
this "virtual" object that has been placed at the target transform. Use this when you
want to specify the target transform for the object as a whole. If false, then the
target transform is used as is, and the system drives the control point towards this
transform.
@param bApplyToControlsWithName If true, then controls with the name will be modified
@param bApplyToSetsWithName If true, then controls in sets with the name will be modified
@return Returns true if the control/set could be found
```

<a id="sym-83327"></a>

## UPhysicsControlComponent::SetControlTargetPositionsAndOrientations

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 651 · prototype

```
UE_API bool UPhysicsControlComponent::SetControlTargetPositionsAndOrientations(const TArray<FName> & Names,const FVector Position,const FRotator Orientation,const float VelocityDeltaTime,const bool bEnableControl=true,const bool bApplyControlPointToTarget=false,const bool bApplyToControlsWithName=true,const bool bApplyToSetsWithName=true)
```

[Разбор связанной реализации](symbols-0083.md#sym-82927)

Комментарий исходника

```
Modifies existing control targets in controls or controls in sets - i.e. what it is driving
towards, relative to the parent object
Standard set names will include "All", "WorldSpace", "ParentSpace" and things like "WorldSpace_ArmLeft",
depending on how controls have been created.

@param Names The name of the controls or sets of controls to update.
@param Position The new position target for the control
@param Orientation The new orientation target for the control
@param VelocityDeltaTime If non-zero, the target velocity will be calculated using the current target
position. If zero, the target velocity will be set to zero.
@param bEnableControl Enables the control if it is currently disabled
@param bApplyControlPointToTarget If true, then the target position/orientation is treated as
a "virtual" object, where the system attempts to move the object to match the pose of
this "virtual" object that has been placed at the target transform. Use this when you
want to specify the target transform for the object as a whole. If false, then the
target transform is used as is, and the system drives the control point towards this
transform.
@param bApplyToControlsWithName If true, then controls with the name will be modified
@param bApplyToSetsWithName If true, then controls in sets with the name will be modified
@return Returns true if all the control names were found
```

<a id="sym-83328"></a>

## UPhysicsControlComponent::SetControlTargetPositionsAndOrientationsInSet

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 664 · prototype

```
UE_API bool UPhysicsControlComponent::SetControlTargetPositionsAndOrientationsInSet(const FName SetName,const FVector Position,const FRotator Orientation,const float VelocityDeltaTime,const bool bEnableControl=true,const bool bApplyControlPointToTarget=false)
```

[Разбор связанной реализации](symbols-0083.md#sym-82928)

Комментарий исходника

```
Calls SetControlTargetPositionAndOrientation for each control in the set
@return Returns true if the set was be found
```

<a id="sym-83329"></a>

## UPhysicsControlComponent::SetControlTargetPosition

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 693 · prototype

```
UE_API bool UPhysicsControlComponent::SetControlTargetPosition(const FName Name,const FVector Position,const float VelocityDeltaTime,const bool bEnableControl=true,const bool bApplyControlPointToTarget=false,const bool bApplyToControlsWithName=true,const bool bApplyToSetsWithName=true)
```

[Разбор связанной реализации](symbols-0083.md#sym-82929)

Комментарий исходника

```
Modifies an existing control target of a control or controls in a set - i.e. what it is driving
towards, relative to the parent object
Standard set names will include "All", "WorldSpace", "ParentSpace" and things like "WorldSpace_ArmLeft",
depending on how controls have been created.

@param Name The name of the control or set of controls to update.
@param Position          The new position target for the control
@param VelocityDeltaTime If non-zero, the target velocity will be calculated using the current target
position. If zero, the target velocity will be set to zero.
@param bEnableControl Enables the control if it is currently disabled
@param bApplyControlPointToTarget If true, then the target position/orientation is treated as
a "virtual" object, where the system attempts to move the object
to match the pose of this "virtual" object that has been placed at
the target transform. Use this when you want to specify the target
transform for the object as a whole. If false, then the target transform
is used as is, and the system drives the control point towards this
transform.
@param bApplyToControlsWithName If true, then controls with the name will be modified
@param bApplyToSetsWithName If true, then controls in sets with the name will be modified
@return Returns true if the control/set can be found
```

<a id="sym-83330"></a>

## UPhysicsControlComponent::SetControlTargetPositions

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 722 · prototype

```
UE_API bool UPhysicsControlComponent::SetControlTargetPositions(const TArray<FName> & Names,const FVector Position,const float VelocityDeltaTime,const bool bEnableControl=true,const bool bApplyControlPointToTarget=false,const bool bApplyToControlsWithName=true,const bool bApplyToSetsWithName=true)
```

[Разбор связанной реализации](symbols-0083.md#sym-82930)

Комментарий исходника

```
Modifies existing control targets in controls or controls in sets - i.e. what it is driving
towards, relative to the parent object
Standard set names will include "All", "WorldSpace", "ParentSpace" and things like "WorldSpace_ArmLeft",
depending on how controls have been created.

@param Names The name of the controls or sets of controls to update.
@param Position The new position target for the control
@param VelocityDeltaTime If non-zero, the target velocity will be calculated using the current target
position. If zero, the target velocity will be set to zero.
@param bEnableControl Enables the control if it is currently disabled
@param bApplyControlPointToTarget If true, then the target position/orientation is treated as
a "virtual" object, where the system attempts to move the object to match the pose of
this "virtual" object that has been placed at the target transform. Use this when you
want to specify the target transform for the object as a whole. If false, then the
target transform is used as is, and the system drives the control point towards this
transform.
@param bApplyToControlsWithName If true, then controls with the name will be modified
@param bApplyToSetsWithName If true, then controls in sets with the name will be modified
@return Returns true if all the controls/sets can be found
```

<a id="sym-83331"></a>

## UPhysicsControlComponent::SetControlTargetPositionsInSet

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 734 · prototype

```
UE_API bool UPhysicsControlComponent::SetControlTargetPositionsInSet(const FName SetName,const FVector Position,const float VelocityDeltaTime,const bool bEnableControl=true,const bool bApplyControlPointToTarget=false)
```

[Разбор связанной реализации](symbols-0083.md#sym-82931)

Комментарий исходника

```
Calls SetControlTargetPosition for each of the controls in the set
@return Returns true if the set name and its controls can be found
```

<a id="sym-83332"></a>

## UPhysicsControlComponent::SetControlTargetOrientation

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 762 · prototype

```
UE_API bool UPhysicsControlComponent::SetControlTargetOrientation(const FName Name,const FRotator Orientation,const float AngularVelocityDeltaTime,const bool bEnableControl=true,const bool bApplyControlPointToTarget=false,const bool bApplyToControlsWithName=true,const bool bApplyToSetsWithName=true)
```

[Разбор связанной реализации](symbols-0083.md#sym-82932)

Комментарий исходника

```
Modifies an existing control target in a control or controls in a set - i.e. what it is driving
towards, relative to the parent object
Standard set names will include "All", "WorldSpace", "ParentSpace" and things like "WorldSpace_ArmLeft",
depending on how controls have been created.

@param Name The name of the control or set of controls to update.
@param Orientation The new orientation target for the control
@param AngularVelocityDeltaTime If non-zero, the target angular velocity will be calculated using the current
target position. If zero, the target velocity will be set to zero.
@param bEnableControl Enables the control if it is currently disabled
@param bApplyControlPointToTarget If true, then the target position/orientation is treated as
a "virtual" object, where the system attempts to move the object
to match the pose of this "virtual" object that has been placed at
the target transform. Use this when you want to specify the target
transform for the object as a whole. If false, then the target transform
is used as is, and the system drives the control point towards this
transform.
@param bApplyToControlsWithName If true, then controls with the name will be modified
@param bApplyToSetsWithName If true, then controls in sets with the name will be modified
@return Returns true if the control/set can be found
```

<a id="sym-83333"></a>

## UPhysicsControlComponent::SetControlTargetOrientations

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 792 · prototype

```
UE_API bool UPhysicsControlComponent::SetControlTargetOrientations(const TArray<FName> & Names,const FRotator Orientation,const float AngularVelocityDeltaTime,const bool bEnableControl=true,const bool bApplyControlPointToTarget=false,const bool bApplyToControlsWithName=true,const bool bApplyToSetsWithName=true)
```

[Разбор связанной реализации](symbols-0083.md#sym-82933)

Комментарий исходника

```
Modifies existing control targets in controls or controls in sets - i.e. what it is driving
towards, relative to the parent object
Standard set names will include "All", "WorldSpace", "ParentSpace" and things like "WorldSpace_ArmLeft",
depending on how controls have been created.

@param Name The name of the control or set of controls to update.
@param Orientation The new orientation target for the control
@param AngularVelocityDeltaTime If non-zero, the target angular velocity will be calculated using the current
target position. If zero, the target velocity will be set to zero.
@param bEnableControl Enables the control if it is currently disabled
@param bApplyControlPointToTarget If true, then the target position/orientation is treated as
a "virtual" object, where the system attempts to move the object
to match the pose of this "virtual" object that has been placed at
the target transform. Use this when you want to specify the target
transform for the object as a whole. If false, then the target transform
is used as is, and the system drives the control point towards this
transform.
@param bApplyToControlsWithName If true, then controls with the name will be modified
@param bApplyToSetsWithName If true, then controls in sets with the name will be modified
@return Returns true if all the controls can be found
```

<a id="sym-83334"></a>

## UPhysicsControlComponent::SetControlTargetOrientationsInSet

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 804 · prototype

```
UE_API bool UPhysicsControlComponent::SetControlTargetOrientationsInSet(const FName SetName,const FRotator Orientation,const float AngularVelocityDeltaTime,const bool bEnableControl=true,const bool bApplyControlPointToTarget=false)
```

[Разбор связанной реализации](symbols-0083.md#sym-82934)

Комментарий исходника

```
Calls SetControlTargetOrientation for each of the controls in the set
@return Returns true if the set and all the controls can be found
```

<a id="sym-83335"></a>

## UPhysicsControlComponent::SetControlTargetPositionsFromArray

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 815 · prototype

```
UE_API bool UPhysicsControlComponent::SetControlTargetPositionsFromArray(const TArray<FName> & Names,const TArray<FVector> & Positions,const float VelocityDeltaTime,const bool bEnableControl=true,const bool bApplyControlPointToTarget=false)
```

[Разбор связанной реализации](symbols-0083.md#sym-82935)

Комментарий исходника

```
Calls SetControlTargetPosition for each element of the control names and positions. These array should match
in size.
@return true if the control/position arrays match, false if they don't.
```

<a id="sym-83336"></a>

## UPhysicsControlComponent::SetControlTargetOrientationsFromArray

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 826 · prototype

```
UE_API bool UPhysicsControlComponent::SetControlTargetOrientationsFromArray(const TArray<FName> & Names,const TArray<FRotator> & Orientations,const float VelocityDeltaTime,const bool bEnableControl=true,const bool bApplyControlPointToTarget=false)
```

[Разбор связанной реализации](symbols-0083.md#sym-82936)

Комментарий исходника

```
Calls SetControlTargetPosition for each element of the control names and positions. These array should match
in size.
@return true if the control/position arrays match, false if they don't.
```

<a id="sym-83337"></a>

## UPhysicsControlComponent::SetControlTargetPositionsAndOrientationsFromArray

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 837 · prototype

```
UE_API bool UPhysicsControlComponent::SetControlTargetPositionsAndOrientationsFromArray(const TArray<FName> & Names,const TArray<FVector> & Positions,const TArray<FRotator> & Orientations,const float VelocityDeltaTime,const bool bEnableControl=true,const bool bApplyControlPointToTarget=false)
```

[Разбор связанной реализации](symbols-0083.md#sym-82937)

Комментарий исходника

```
Calls SetControlTargetPositionAndOrientation for each element of the control names, positions and orientations.
These array should match in size.
@return true if the control/position/orientation arrays match, false if they don't.
```

<a id="sym-83338"></a>

## UPhysicsControlComponent::SetControlTargetPoses

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 858 · prototype

```
UE_API bool UPhysicsControlComponent::SetControlTargetPoses(const FName Name,const FVector ParentPosition,const FRotator ParentOrientation,const FVector ChildPosition,const FRotator ChildOrientation,const float VelocityDeltaTime,const bool bEnableControl=true)
```

[Разбор связанной реализации](symbols-0083.md#sym-82938)

Комментарий исходника

```
Calculates and sets an existing control target. This takes the "virtual" position/orientation of the parent
and child and calculates the relative control. Note that this will set bApplyControlPointToTarget to true.

@param Name              The name of the control to update.
@param ParentPosition    The virtual/target parent position
@param ParentOrientation The virtual/target parent orientation
@param ChildPosition     The virtual/target child position
@param ChildOrientation  The virtual/target child orientation
@param VelocityDeltaTime If non-zero, the target velocity will be calculated using the current target
position. If zero, the target velocity will be set to zero.
@param bEnableControl    Enables the control if it is currently disabled
@return                  Returns true if the control was found and modified, false if not
```

<a id="sym-83339"></a>

## UPhysicsControlComponent::SetControlUseSkeletalAnimation

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 881 · prototype

```
UE_API bool UPhysicsControlComponent::SetControlUseSkeletalAnimation(const FName Name,const bool bUseSkeletalAnimation=true,const float AngularTargetVelocityMultiplier=1.0f,const float LinearTargetVelocityMultiplier=1.0f,const bool bApplyToControlsWithName=true,const bool bApplyToSetsWithName=true)
```

[Разбор связанной реализации](symbols-0083.md#sym-82939)

Комментарий исходника

```
Sets whether or not the control or controls in a set should use skeletal animation for the targets
Standard set names will include "All", "WorldSpace", "ParentSpace" and things like "WorldSpace_ArmLeft",
depending on how controls have been created.

@param Name The name of the control or set of controls to update.
@param bUseSkeletalAnimation If true then the targets will be a combination of the skeletal animation (if
there is any) and the control target that has been set
@param AngularTargetVelocityMultiplier If skeletal animation is being used, then this determines the amount of
angular velocity extracted from the animation that is used as targets for the controls
@param LinearTargetVelocityMultiplier If skeletal animation is being used, then this determines the amount of
linear velocity extracted from the animation that is used as targets for the controls
@param bApplyToControlsWithName If true, then controls with the name will be modified
@param bApplyToSetsWithName If true, then controls in sets with the name will be modified
```

<a id="sym-83340"></a>

## UPhysicsControlComponent::SetControlsUseSkeletalAnimation

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 904 · prototype

```
UE_API bool UPhysicsControlComponent::SetControlsUseSkeletalAnimation(const TArray<FName> & Names,const bool bUseSkeletalAnimation=true,const float AngularTargetVelocityMultiplier=1.0f,const float LinearTargetVelocityMultiplier=1.0f,const bool bApplyToControlsWithName=true,const bool bApplyToSetsWithName=true)
```

[Разбор связанной реализации](symbols-0083.md#sym-82940)

Комментарий исходника

```
Sets whether or not the controls or controls in sets should use skeletal animation for the targets
Standard set names will include "All", "WorldSpace", "ParentSpace" and things like "WorldSpace_ArmLeft",
depending on how controls have been created.

@param Names The names of the controls or sets of controls to update. Note that if you have
these in a FPhysicsControlNameArray then it can be split.
@param bUseSkeletalAnimation If true then the targets will be a combination of the skeletal animation (if
there is any) and the control target that has been set
@param AngularTargetVelocityMultiplier If skeletal animation is being used, then this determines the amount of
angular velocity extracted from the animation that is used as targets for the controls
@param LinearTargetVelocityMultiplier If skeletal animation is being used, then this determines the amount of
linear velocity extracted from the animation that is used as targets for the controls
@param bApplyToControlsWithName If true, then controls with the name will be modified
@param bApplyToSetsWithName If true, then controls in sets with the name will be modified
```

<a id="sym-83341"></a>

## UPhysicsControlComponent::SetControlsInSetUseSkeletalAnimation

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 923 · prototype

```
UE_API bool UPhysicsControlComponent::SetControlsInSetUseSkeletalAnimation(const FName Set,const bool bUseSkeletalAnimation=true,const float AngularTargetVelocityMultiplier=1.0f,const float LinearTargetVelocityMultiplier=1.0f)
```

[Разбор связанной реализации](symbols-0083.md#sym-82941)

Комментарий исходника

```
Sets whether or not the controls should use skeletal animation for the targets

@param Set The set of controls to update. Standard sets will include "All", "WorldSpace",
"ParentSpace" and things like "WorldSpace_ArmLeft", depending on how controls have been created.
@param bUseSkeletalAnimation If true then the targets will be a combination of the skeletal animation (if
there is any) and the control target that has been set
@param AngularTargetVelocityMultiplier If skeletal animation is being used, then this determines the amount of
angular velocity extracted from the animation that is used as targets for the controls
@param LinearTargetVelocityMultiplier If skeletal animation is being used, then this determines the amount of
linear velocity extracted from the animation that is used as targets for the controls
```

<a id="sym-83342"></a>

## UPhysicsControlComponent::SetControlEnabled

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 938 · prototype

```
UE_API bool UPhysicsControlComponent::SetControlEnabled(const FName Name,const bool bEnable=true,const bool bApplyToControlsWithName=true,const bool bApplyToSetsWithName=true)
```

[Разбор связанной реализации](symbols-0083.md#sym-82901)

Комментарий исходника

```
Activates or deactivates a control or controls in a set.
Standard set names will include "All", "WorldSpace", "ParentSpace" and things like "WorldSpace_ArmLeft",
depending on how controls have been created.

@param Name     The name of the control or set of controls to update.
@param bEnable  Whether to enable/disable the control
@param bApplyToControlsWithName If true, then controls with the name will be modified
@param bApplyToSetsWithName If true, then controls in sets with the name will be modified
```

<a id="sym-83343"></a>

## UPhysicsControlComponent::SetControlsEnabled

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 952 · prototype

```
UE_API bool UPhysicsControlComponent::SetControlsEnabled(const TArray<FName> & Names,const bool bEnable=true,const bool bApplyToControlsWithName=true,const bool bApplyToSetsWithName=true)
```

[Разбор связанной реализации](symbols-0083.md#sym-82902)

Комментарий исходника

```
Activates or deactivates controls or sets of controls
Standard set names will include "All", "WorldSpace", "ParentSpace" and things like "WorldSpace_ArmLeft",
depending on how controls have been created.

@param Names The names of the controls or sets of controls to update. Note that if you have
these in a FPhysicsControlNameArray then it can be split.
@param bEnable  Whether to enable/disable the controls
@param bApplyToControlsWithName If true, then controls with the name will be modified
@param bApplyToSetsWithName If true, then controls in sets with the name will be modified
```

<a id="sym-83344"></a>

## UPhysicsControlComponent::SetControlsInSetEnabled

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 963 · prototype

```
UE_API bool UPhysicsControlComponent::SetControlsInSetEnabled(const FName Set,const bool bEnable=true)
```

[Разбор связанной реализации](symbols-0083.md#sym-82903)

<a id="sym-83345"></a>

## UPhysicsControlComponent::SetControlDisableCollision

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 971 · prototype

```
UE_API bool UPhysicsControlComponent::SetControlDisableCollision(const FName Name,const bool bDisableCollision,const bool bApplyToControlsWithName=true,const bool bApplyToSetsWithName=true)
```

[Разбор связанной реализации](symbols-0083.md#sym-82942)

Комментарий исходника

```
@param Name The name of the control or set of controls to update. Standard sets will include "All", "WorldSpace",
"ParentSpace" and things like "WorldSpace_ArmLeft", depending on how controls have been created.
@param bDisableCollision If set then the control will disable collision between the bodies it connects.
@param bApplyToControlsWithName If true, then controls with the name will be modified
@param bApplyToSetsWithName If true, then controls in sets with the name will be modified
```

<a id="sym-83346"></a>

## UPhysicsControlComponent::SetControlsDisableCollision

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 981 · prototype

```
UE_API bool UPhysicsControlComponent::SetControlsDisableCollision(const TArray<FName> & Names,const bool bDisableCollision,const bool bApplyToControlsWithName=true,const bool bApplyToSetsWithName=true)
```

[Разбор связанной реализации](symbols-0083.md#sym-82943)

Комментарий исходника

```
@param Names The names of the controls or sets of controls to update. Standard sets will include "All", "WorldSpace",
"ParentSpace" and things like "WorldSpace_ArmLeft", depending on how controls have been created.
@param bDisableCollision If set then the control will disable collision between the bodies it connects.
@param bApplyToControlsWithName If true, then controls with the name will be modified
@param bApplyToSetsWithName If true, then controls in sets with the name will be modified
```

<a id="sym-83347"></a>

## UPhysicsControlComponent::SetControlsInSetDisableCollision

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 989 · prototype

```
UE_API bool UPhysicsControlComponent::SetControlsInSetDisableCollision(const FName Set,const bool bDisableCollision)
```

[Разбор связанной реализации](symbols-0083.md#sym-82944)

Комментарий исходника

```
@param Set The set of controls to update. Standard sets will include "All", "WorldSpace",
"ParentSpace" and things like "WorldSpace_ArmLeft", depending on how controls have been created.
@param bDisableCollision If set then the control will disable collision between the bodies it connects.
```

<a id="sym-83348"></a>

## UPhysicsControlComponent::SetControlsInSetDriveLimitViolationResponse

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 999 · prototype

```
UE_API bool UPhysicsControlComponent::SetControlsInSetDriveLimitViolationResponse(const FName Set,const EAngularDriveLimitViolationResponse Response)
```

[Разбор связанной реализации](symbols-0083.md#sym-82945)

Комментарий исходника

```
Sets the angular drive limit violation response on the live physics asset constraint for each
control in the set. This controls how the drive target rotation is adjusted when it would
violate the joint's angular limits, preventing the drive and the limit constraint from competing.
Only has an effect when the control is using a skeletal mesh with a physics asset constraint.

@param Set      The set of controls to update.
@param Response The response to apply when the drive target violates a joint limit.
```

<a id="sym-83349"></a>

## UPhysicsControlComponent::GetControlData

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1005 · prototype

```
UE_API bool UPhysicsControlComponent::GetControlData(const FName Name,FPhysicsControlData & ControlData) const
```

[Разбор связанной реализации](symbols-0083.md#sym-82946)

Комментарий исходника

```
@param Name     The name of the control to access.
@param Control  The control data that will be filled in if found
@return         Returns true if the control was found, false if not
```

<a id="sym-83350"></a>

## UPhysicsControlComponent::GetControlMultiplier

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1011 · prototype

```
UE_API bool UPhysicsControlComponent::GetControlMultiplier(const FName Name,FPhysicsControlMultiplier & ControlMultiplier) const
```

[Разбор связанной реализации](symbols-0083.md#sym-82947)

Комментарий исходника

```
@param Name     The name of the control to access.
@param Control  The control multipliers that will be filled in if found
@return         Returns true if the control was found, false if not
```

<a id="sym-83351"></a>

## UPhysicsControlComponent::GetControlTarget

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1017 · prototype

```
UE_API bool UPhysicsControlComponent::GetControlTarget(const FName Name,FPhysicsControlTarget & ControlTarget) const
```

[Разбор связанной реализации](symbols-0083.md#sym-82948)

Комментарий исходника

```
@param Name     The name of the control to access.
@param Control  The control target, if found
@return         Returns true if the control was found, false if not
```

<a id="sym-83352"></a>

## UPhysicsControlComponent::GetControlEnabled

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1022 · prototype

```
UE_API bool UPhysicsControlComponent::GetControlEnabled(const FName Name) const
```

[Разбор связанной реализации](symbols-0083.md#sym-82949)

Комментарий исходника

```
@param Name        The name of the control to access.
@return            Returns true if the control is enabled
```

<a id="sym-83353"></a>

## UPhysicsControlComponent::CreateBodyModifier

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1032 · prototype

```
UE_API FName UPhysicsControlComponent::CreateBodyModifier(UPrimitiveComponent * Component,const FName BoneName,const FName Set,const FPhysicsControlModifierData BodyModifierData)
```

[Разбор связанной реализации](symbols-0083.md#sym-82950)

Комментарий исходника

```
Creates a new body modifier for mesh components

@param Component The Mesh Component used as a target for the modifier
@param BoneName The bone name, if a skeletal mesh is used
@param Set Which set to include the body modifier in (optional). Note that it automatically
gets added to the set "All"
@param BodyModifierData The initial properties of the modifier
```

<a id="sym-83354"></a>

## UPhysicsControlComponent::CreateNamedBodyModifier

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1047 · prototype

```
UE_API bool UPhysicsControlComponent::CreateNamedBodyModifier(const FName Name,UPrimitiveComponent * Component,const FName BoneName,const FName Set,const FPhysicsControlModifierData BodyModifierData)
```

[Разбор связанной реализации](symbols-0083.md#sym-82951)

Комментарий исходника

```
Creates a new body modifier for mesh components

@param The name of the body modifier that will be created. Creation will fail if this name is already in use.
@param Component The Mesh Component used as a target for the modifier
@param BoneName The bone name, if a skeletal mesh is used
@param Set Which set to include the body modifier in (optional). Note that it automatically
gets added to the set "All"
@param BodyModifierData The initial properties of the modifier
```

<a id="sym-83355"></a>

## UPhysicsControlComponent::CreateBodyModifiersFromSkeletalMeshBelow

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1063 · prototype

```
UE_API TArray<FName> UPhysicsControlComponent::CreateBodyModifiersFromSkeletalMeshBelow(USkeletalMeshComponent * SkeletalMeshComponent,const FName BoneName,const bool bIncludeSelf,const FName Set,const FPhysicsControlModifierData BodyModifierData)
```

[Разбор связанной реализации](symbols-0083.md#sym-82952)

Комментарий исходника

```
Creates new body modifiers for skeletal mesh components

@param SkeletalMeshComponent The skeletal mesh which will have body modifiers
@param BoneName The bone name below which modifiers should be created
@param bIncludeSelf Whether or not to include BoneName when creating modifiers
@param Set Which set to include the body modifier in (optional). Note that it automatically
gets added to the set "All"
@param BodyModifierData The initial properties of the modifier
```

<a id="sym-83356"></a>

## UPhysicsControlComponent::CreateBodyModifiersFromLimbBones

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1079 · prototype

```
UE_API TMap<FName,FPhysicsControlNames> UPhysicsControlComponent::CreateBodyModifiersFromLimbBones(FPhysicsControlNames & AllBodyModifiers,const TMap<FName,FPhysicsControlLimbBones> & LimbBones,const FPhysicsControlModifierData BodyModifierData)
```

[Разбор связанной реализации](symbols-0083.md#sym-82954)

Комментарий исходника

```
Creates a collection of controls controlling a skeletal mesh, grouped together in limbs

@param AllControls A single container for all the controls that have been created
@param LimbBones A map relating the limbs and the bones that they contain. Typically create this
using GetLimbBonesFromSkeletalMesh
@param BodyModifierData The initial properties of the modifier

@return A map containing the modifiers for each limb
```

<a id="sym-83357"></a>

## UPhysicsControlComponent::DestroyBodyModifier

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1092 · prototype

```
UE_API bool UPhysicsControlComponent::DestroyBodyModifier(const FName Name,const bool bApplyToModifiersWithName=true,const bool bApplyToSetsWithName=true)
```

[Разбор связанной реализации](symbols-0083.md#sym-82955)

Комментарий исходника

```
Destroys a body modifier or body modifiers in a set
Standard sets will include "All" and things like "ArmLeft", depending on how body modifiers have been created.

@param Name The name of the body modifier or set of body modifiers to destroy.
@param bApplyToModifiersWithName If true, then body modifiers with the name will be modified
@param bApplyToSetsWithName If true, then body modifiers in sets with the name will be modified
@return Returns true if the body modifier or set can found/destroyed
```

<a id="sym-83358"></a>

## UPhysicsControlComponent::DestroyBodyModifiers

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1104 · prototype

```
UE_API bool UPhysicsControlComponent::DestroyBodyModifiers(const TArray<FName> & Names,const bool bApplyToModifiersWithName=true,const bool bApplyToSetsWithName=true)
```

[Разбор связанной реализации](symbols-0083.md#sym-82956)

Комментарий исходника

```
Destroys body modifiers or body modifiers in sets
Standard sets will include "All" and things like "ArmLeft", depending on how body modifiers have been created.

@param Names The names of the body modifiers or sets of body modifiers to destroy. Note that if you
have these in a FPhysicsControlNameArray then it can be split.
@param bApplyToModifiersWithName If true, then body modifiers with the name will be modified
@param bApplyToSetsWithName If true, then body modifiers in sets with the name will be modified
@return Returns true if all the body modifiers can be found/destroyed
```

<a id="sym-83359"></a>

## UPhysicsControlComponent::DestroyBodyModifiersInSet

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1113 · prototype

```
UE_API bool UPhysicsControlComponent::DestroyBodyModifiersInSet(const FName Set)
```

[Разбор связанной реализации](symbols-0083.md#sym-82957)

Комментарий исходника

```
Destroys body modifiers

@param Set The set of body modifiers to destroy. Standard sets will include "All" and things like
"ArmLeft", depending on how body modifiers have been created.
@return Returns true if the set and all its modifiers can be found/destroyed
```

<a id="sym-83360"></a>

## UPhysicsControlComponent::SetBodyModifierData

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1123 · prototype

```
UE_API bool UPhysicsControlComponent::SetBodyModifierData(const FName Name,const FPhysicsControlModifierData ModifierData,const bool bApplyToModifiersWithName=true,const bool bApplyToSetsWithName=true)
```

[Разбор связанной реализации](symbols-0083.md#sym-82958)

Комментарий исходника

```
Modifies an existing Body Modifier Data in a body modifier or body modifiers in a set
Standard sets will include "All" and things like "ArmLeft", depending on how body modifiers have been created.

@param Name The name of the modifier or set to update.
@param ModifierData The new data
@param bApplyToModifiersWithName If true, then body modifiers with the name will be modified
@param bApplyToSetsWithName If true, then body modifiers in sets with the name will be modified
```

<a id="sym-83361"></a>

## UPhysicsControlComponent::SetBodyModifierDatas

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1136 · prototype

```
UE_API bool UPhysicsControlComponent::SetBodyModifierDatas(const TArray<FName> & Names,const FPhysicsControlModifierData ModifierData,const bool bApplyToModifiersWithName=true,const bool bApplyToSetsWithName=true)
```

[Разбор связанной реализации](symbols-0083.md#sym-82959)

Комментарий исходника

```
Modifies existing body modifier data in body modifiers or body modifiers in sets
Standard sets will include "All" and things like "ArmLeft", depending on how body modifiers have been created.

@param Names The names of the modifiers or sets to update. Note that if you have these
in a FPhysicsControlNameArray then it can be split.
@param ModifierData The new data
@param bApplyToModifiersWithName If true, then body modifiers with the name will be modified
@param bApplyToSetsWithName If true, then body modifiers in sets with the name will be modified
```

<a id="sym-83362"></a>

## UPhysicsControlComponent::SetBodyModifierDatasInSet

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1146 · prototype

```
UE_API bool UPhysicsControlComponent::SetBodyModifierDatasInSet(const FName Set,const FPhysicsControlModifierData ModifierData)
```

[Разбор связанной реализации](symbols-0083.md#sym-82960)

Комментарий исходника

```
Modifies existing Body Modifier Data

@param Set The set of modifiers to update. Standard sets will include "All" and things like "ArmLeft",
depending on how body modifiers have been created.
@param ModifierData The new data
```

<a id="sym-83363"></a>

## UPhysicsControlComponent::SetBodyModifierSparseData

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1155 · prototype

```
UE_API bool UPhysicsControlComponent::SetBodyModifierSparseData(const FName Name,const FPhysicsControlModifierSparseData ModifierData,const bool bApplyToModifiersWithName=true,const bool bApplyToSetsWithName=true)
```

[Разбор связанной реализации](symbols-0083.md#sym-82961)

Комментарий исходника

```
Modifies an existing Body Modifier Data in a body modifier or body modifiers in a set

@param Name The name of the modifier or set to update.
@param ModifierData The new data
@param bApplyToModifiersWithName If true, then body modifiers with the name will be modified
@param bApplyToSetsWithName If true, then body modifiers in sets with the name will be modified
```

<a id="sym-83364"></a>

## UPhysicsControlComponent::SetBodyModifierSparseDatas

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1168 · prototype

```
UE_API bool UPhysicsControlComponent::SetBodyModifierSparseDatas(const TArray<FName> & Names,const FPhysicsControlModifierSparseData ModifierData,const bool bApplyToModifiersWithName=true,const bool bApplyToSetsWithName=true)
```

[Разбор связанной реализации](symbols-0083.md#sym-82962)

Комментарий исходника

```
Modifies existing Body Modifier Data in body modifiers or body modifiers in sets
Standard sets will include "All" and things like "ArmLeft", depending on how body modifiers have been created.

@param Names The names of the modifiers or sets to update. Note that if you have these in a FPhysicsControlNameArray
then it can be split.
@param ModifierData The new data
@param bApplyToModifiersWithName If true, then body modifiers with the name will be modified
@param bApplyToSetsWithName If true, then body modifiers in sets with the name will be modified
```

<a id="sym-83365"></a>

## UPhysicsControlComponent::SetBodyModifierSparseDatasInSet

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1178 · prototype

```
UE_API bool UPhysicsControlComponent::SetBodyModifierSparseDatasInSet(const FName Set,const FPhysicsControlModifierSparseData ModifierData)
```

[Разбор связанной реализации](symbols-0083.md#sym-82963)

Комментарий исходника

```
Modifies existing Body Modifier Data

@param Set The set of modifiers to update. Standard sets will include "All" and things like "ArmLeft",
depending on how body modifiers have been created.
@param ModifierData The new data
```

<a id="sym-83366"></a>

## UPhysicsControlComponent::SetBodyModifierKinematicTarget

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1190 · prototype

```
UE_API bool UPhysicsControlComponent::SetBodyModifierKinematicTarget(const FName Name,const FVector KinematicTargetPosition,const FRotator KinematicTargetOrienation,const bool bMakeKinematic)
```

[Разбор связанной реализации](symbols-0083.md#sym-82964)

Комментарий исходника

```
Sets the kinematic target transform for a body modifier.

@param Name The name of the body modifier or set to update.
@param KinematicTargetPosition The position to use as the kinematic target of the associated body,
if it is kinematic
@param KinematicTargetOrientation The orientation to use as the kinematic target of the associated body,
if it is kinematic
@param bMakeKinematic If set then the body will be made kinematic. If not set, then it won't be changed.
@return true if the body modifier was found, false if not
```

<a id="sym-83367"></a>

## UPhysicsControlComponent::SetBodyModifierMovementType

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1203 · prototype

```
UE_API bool UPhysicsControlComponent::SetBodyModifierMovementType(const FName Name,const EPhysicsMovementType MovementType=EPhysicsMovementType::Simulated,const bool bApplyToModifiersWithName=true,const bool bApplyToSetsWithName=true)
```

[Разбор связанной реализации](symbols-0083.md#sym-82965)

Комментарий исходника

```
Sets the movement type for a body modifier or body modifiers in a set

@param Name The name of the body modifier or set to update.
@param MovementType Whether to enable/disable simulation on the body
@param bApplyToModifiersWithName If true, then body modifiers with the name will be modified
@param bApplyToSetsWithName If true, then body modifiers in sets with the name will be modified
```

<a id="sym-83368"></a>

## UPhysicsControlComponent::SetBodyModifiersMovementType

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1215 · prototype

```
UE_API bool UPhysicsControlComponent::SetBodyModifiersMovementType(const TArray<FName> & Names,const EPhysicsMovementType MovementType=EPhysicsMovementType::Simulated,const bool bApplyToModifiersWithName=true,const bool bApplyToSetsWithName=true)
```

[Разбор связанной реализации](symbols-0083.md#sym-82966)

Комментарий исходника

```
Sets the movement type for body modifiers or body modifiers in sets

@param Names The names of the body modifiers or sets to update. Note that if you have
these in a FPhysicsControlNameArray then it can be split.
@param bApplyToModifiersWithName If true, then body modifiers with the name will be modified
@param bApplyToSetsWithName If true, then body modifiers in sets with the name will be modified
@param MovementType Whether to enable/disable simulation on the bodies
```

<a id="sym-83369"></a>

## UPhysicsControlComponent::SetBodyModifiersInSetMovementType

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1225 · prototype

```
UE_API bool UPhysicsControlComponent::SetBodyModifiersInSetMovementType(const FName Set,const EPhysicsMovementType MovementType=EPhysicsMovementType::Simulated)
```

[Разбор связанной реализации](symbols-0083.md#sym-82967)

Комментарий исходника

```
Sets the movement type for body modifiers

@param Set The set of body modifiers to update. Standard sets will include "All" and things like
"ArmLeft", depending on how body modifiers have been created.
@param MovementType Whether to enable/disable simulation on the bodies
```

<a id="sym-83370"></a>

## UPhysicsControlComponent::SetBodyModifierCollisionType

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1237 · prototype

```
UE_API bool UPhysicsControlComponent::SetBodyModifierCollisionType(const FName Name,const ECollisionEnabled::Type CollisionType=ECollisionEnabled::QueryAndPhysics,const bool bApplyToModifiersWithName=true,const bool bApplyToSetsWithName=true)
```

[Разбор связанной реализации](symbols-0083.md#sym-82968)

Комментарий исходника

```
Sets the collision type for a body modifier or body modifiers in a set
Standard sets will include "All" and things like "ArmLeft", depending on how body modifiers have been created.

@param Name The name of the body modifier or set to update.
@param CollisionType Collision type to set on the body
@param bApplyToModifiersWithName If true, then body modifiers with the name will be modified
@param bApplyToSetsWithName If true, then body modifiers in sets with the name will be modified
```

<a id="sym-83371"></a>

## UPhysicsControlComponent::SetBodyModifiersCollisionType

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1250 · prototype

```
UE_API bool UPhysicsControlComponent::SetBodyModifiersCollisionType(const TArray<FName> & Names,const ECollisionEnabled::Type CollisionType=ECollisionEnabled::QueryAndPhysics,const bool bApplyToModifiersWithName=true,const bool bApplyToSetsWithName=true)
```

[Разбор связанной реализации](symbols-0083.md#sym-82969)

Комментарий исходника

```
Sets the collision type for body modifiers or body modifiers in sets
Standard sets will include "All" and things like "ArmLeft", depending on how body modifiers have been created.

@param Names The names of the body modifiers or sets to update. Note that if you have
these in a FPhysicsControlNameArray then it can be split.
@param CollisionType Collision type to set on the bodies
@param bApplyToModifiersWithName If true, then body modifiers with the name will be modified
@param bApplyToSetsWithName If true, then body modifiers in sets with the name will be modified
```

<a id="sym-83372"></a>

## UPhysicsControlComponent::SetBodyModifiersInSetCollisionType

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1260 · prototype

```
UE_API bool UPhysicsControlComponent::SetBodyModifiersInSetCollisionType(const FName Set,const ECollisionEnabled::Type CollisionType=ECollisionEnabled::QueryAndPhysics)
```

[Разбор связанной реализации](symbols-0083.md#sym-82970)

Комментарий исходника

```
Sets the collision type for body modifiers

@param Set The set of body modifiers to update. Standard sets will include "All" and things like
"ArmLeft", depending on how body modifiers have been created.
@param CollisionType Collision type to set on the bodies
```

<a id="sym-83373"></a>

## UPhysicsControlComponent::SetBodyModifierGravityMultiplier

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1272 · prototype

```
UE_API bool UPhysicsControlComponent::SetBodyModifierGravityMultiplier(const FName Name,const float GravityMultiplier=1.0f,const bool bApplyToModifiersWithName=true,const bool bApplyToSetsWithName=true)
```

[Разбор связанной реализации](symbols-0083.md#sym-82971)

Комментарий исходника

```
Sets the gravity multiplier for a body modifier or body modifiers in a set
Standard sets will include "All" and things like "ArmLeft", depending on how body modifiers have been created.

@param Name The name of the body modifier or set to update.
@param GravityMultiplier The amount of gravity to apply when simulating
@param bApplyToModifiersWithName If true, then body modifiers with the name will be modified
@param bApplyToSetsWithName If true, then body modifiers in sets with the name will be modified
```

<a id="sym-83374"></a>

## UPhysicsControlComponent::SetBodyModifiersGravityMultiplier

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1285 · prototype

```
UE_API bool UPhysicsControlComponent::SetBodyModifiersGravityMultiplier(const TArray<FName> & Names,const float GravityMultiplier=1.0f,const bool bApplyToModifiersWithName=true,const bool bApplyToSetsWithName=true)
```

[Разбор связанной реализации](symbols-0083.md#sym-82972)

Комментарий исходника

```
Sets the gravity multiplier for body modifiers or body modifiers in sets
Standard sets will include "All" and things like "ArmLeft", depending on how body modifiers have been created.

@param Names The names of the body modifiers or sets to update. Note that if you have
these in a FPhysicsControlNameArray then it can be split.
@param GravityMultiplier The amount of gravity to apply when simulating
@param bApplyToModifiersWithName If true, then body modifiers with the name will be modified
@param bApplyToSetsWithName If true, then body modifiers in sets with the name will be modified
```

<a id="sym-83375"></a>

## UPhysicsControlComponent::SetBodyModifiersInSetGravityMultiplier

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1295 · prototype

```
UE_API bool UPhysicsControlComponent::SetBodyModifiersInSetGravityMultiplier(const FName Set,const float GravityMultiplier=1.0f)
```

[Разбор связанной реализации](symbols-0083.md#sym-82973)

Комментарий исходника

```
Sets the gravity multiplier for body modifiers

@param Set The set of body modifiers to update. Standard sets will include "All" and things like
"ArmLeft", depending on how body modifiers have been created.
@param GravityMultiplier The amount of gravity to apply when simulating
```

<a id="sym-83376"></a>

## UPhysicsControlComponent::SetBodyModifierPhysicsBlendWeight

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1308 · prototype

```
UE_API bool UPhysicsControlComponent::SetBodyModifierPhysicsBlendWeight(const FName Name,const float PhysicsBlendWeight=1.0f,const bool bApplyToModifiersWithName=true,const bool bApplyToSetsWithName=true)
```

[Разбор связанной реализации](symbols-0083.md#sym-82974)

Комментарий исходника

```
Sets the physics blend weight for a body modifier or body modifiers in a set
Standard sets will include "All" and things like "ArmLeft", depending on how body modifiers have been created.

@param Name The name of the body modifier or set to update.
@param PhysicsBlendWeight The blend weight between the body transform coming from
animation and that coming from simulation.
@param bApplyToModifiersWithName If true, then body modifiers with the name will be modified
@param bApplyToSetsWithName If true, then body modifiers in sets with the name will be modified
```

<a id="sym-83377"></a>

## UPhysicsControlComponent::SetBodyModifiersPhysicsBlendWeight

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1322 · prototype

```
UE_API bool UPhysicsControlComponent::SetBodyModifiersPhysicsBlendWeight(const TArray<FName> & Names,const float PhysicsBlendWeight=1.0f,const bool bApplyToModifiersWithName=true,const bool bApplyToSetsWithName=true)
```

[Разбор связанной реализации](symbols-0083.md#sym-82975)

Комментарий исходника

```
Sets the physics blend weight for body modifiers or body modifiers in sets
Standard sets will include "All" and things like "ArmLeft", depending on how body modifiers have been created.

@param Names The names of the body modifiers or sets to update. Note that if you have
these in a FPhysicsControlNameArray then it can be split.
@param PhysicsBlendWeight The blend weight between the body transform coming from
animation and that coming from simulation.
@param bApplyToModifiersWithName If true, then body modifiers with the name will be modified
@param bApplyToSetsWithName If true, then body modifiers in sets with the name will be modified
```

<a id="sym-83378"></a>

## UPhysicsControlComponent::SetBodyModifiersInSetPhysicsBlendWeight

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1333 · prototype

```
UE_API bool UPhysicsControlComponent::SetBodyModifiersInSetPhysicsBlendWeight(const FName Set,const float PhysicsBlendWeight=1.0f)
```

[Разбор связанной реализации](symbols-0083.md#sym-82976)

Комментарий исходника

```
Sets the physics blend weight for body modifiers

@param Set The set of body modifiers to update. Standard sets will include "All" and things like
"ArmLeft", depending on how body modifiers have been created.
@param PhysicsBlendWeight The blend weight between the body transform coming from
animation and that coming from simulation.
```

<a id="sym-83379"></a>

## UPhysicsControlComponent::SetBodyModifierKinematicTargetSpace

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1345 · prototype

```
UE_API bool UPhysicsControlComponent::SetBodyModifierKinematicTargetSpace(const FName Name,const EPhysicsControlKinematicTargetSpace KinematicTargetSpace,const bool bApplyToModifiersWithName=true,const bool bApplyToSetsWithName=true)
```

[Разбор связанной реализации](symbols-0083.md#sym-82977)

Комментарий исходника

```
Sets what space kinematic targets should be applied in for a body modifier or body modifiers in a set
Standard sets will include "All" and things like "ArmLeft", depending on how body modifiers have been created.

@param Name The name of the body modifier or set to update.
@param KinematicTargetSpace The space in which the kinematic target should be applied.
@param bApplyToModifiersWithName If true, then body modifiers with the name will be modified
@param bApplyToSetsWithName If true, then body modifiers in sets with the name will be modified
```

<a id="sym-83380"></a>

## UPhysicsControlComponent::SetBodyModifiersKinematicTargetSpace

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1358 · prototype

```
UE_API bool UPhysicsControlComponent::SetBodyModifiersKinematicTargetSpace(const TArray<FName> & Names,const EPhysicsControlKinematicTargetSpace KinematicTargetSpace,const bool bApplyToModifiersWithName=true,const bool bApplyToSetsWithName=true)
```

[Разбор связанной реализации](symbols-0083.md#sym-82978)

Комментарий исходника

```
Sets what space kinematic targets should be applied in for body modifiers or body modifiers in sets
Standard sets will include "All" and things like "ArmLeft", depending on how body modifiers have been created.

@param Names The names of the body modifiers or sets to update. Note that if you have
these in a FPhysicsControlNameArray then it can be split.
@param KinematicTargetSpace The space in which the kinematic target should be applied.
@param bApplyToModifiersWithName If true, then body modifiers with the name will be modified
@param bApplyToSetsWithName If true, then body modifiers in sets with the name will be modified
```

<a id="sym-83381"></a>

## UPhysicsControlComponent::SetBodyModifiersInSetKinematicTargetSpace

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1368 · prototype

```
UE_API bool UPhysicsControlComponent::SetBodyModifiersInSetKinematicTargetSpace(const FName Set,const EPhysicsControlKinematicTargetSpace KinematicTargetSpace)
```

[Разбор связанной реализации](symbols-0083.md#sym-82979)

Комментарий исходника

```
Sets what space kinematic targets should be applied in

@param Set The set of body modifiers to update. Standard sets will include "All" and things like
"ArmLeft", depending on how body modifiers have been created.
@param KinematicTargetSpace The space in which the kinematic target should be applied.
```

<a id="sym-83382"></a>

## UPhysicsControlComponent::SetBodyModifierUpdateKinematicFromSimulation

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1384 · prototype

```
UE_API bool UPhysicsControlComponent::SetBodyModifierUpdateKinematicFromSimulation(const FName Name,const bool bUpdateKinematicFromSimulation,const bool bApplyToModifiersWithName=true,const bool bApplyToSetsWithName=true)
```

[Разбор связанной реализации](symbols-0083.md#sym-82980)

Комментарий исходника

```
Sets whether a body modifier should update kinematics from the simulation results, for a
body modifier or body modifiers in a set
Standard sets will include "All" and things like "ArmLeft", depending on how body modifiers have been created.

@param Name The name of the body modifier or set to update.
@param bUpdateKinematicFromSimulation Whether the body should be updated from the simulation when
it is kinematic, or whether it should track the kinematic target directly. This will be most
likely useful when using async physics, in order to make kinematic parts behave the same as
dynamic ones.
@param bApplyToModifiersWithName If true, then body modifiers with the name will be modified
@param bApplyToSetsWithName If true, then body modifiers in sets with the name will be modified
```

<a id="sym-83383"></a>

## UPhysicsControlComponent::SetBodyModifiersUpdateKinematicFromSimulation

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1401 · prototype

```
UE_API bool UPhysicsControlComponent::SetBodyModifiersUpdateKinematicFromSimulation(const TArray<FName> & Names,const bool bUpdateKinematicFromSimulation,const bool bApplyToModifiersWithName=true,const bool bApplyToSetsWithName=true)
```

[Разбор связанной реализации](symbols-0083.md#sym-82981)

Комментарий исходника

```
Sets whether body modifiers should update kinematics from the simulation results for body
modifiers or body modifiers in sets
Standard sets will include "All" and things like "ArmLeft", depending on how body modifiers have been created.

@param Names The names of the body modifiers or sets to update. Note that if you have
these in a FPhysicsControlNameArray then it can be split.
@param bUpdateKinematicFromSimulation Whether the body should be updated from the simulation when
it is kinematic, or whether it should track the kinematic target directly. This will be most
likely useful when using async physics, in order to make kinematic parts behave the same as
dynamic ones.
@param bApplyToModifiersWithName If true, then body modifiers with the name will be modified
@param bApplyToSetsWithName If true, then body modifiers in sets with the name will be modified
```

<a id="sym-83384"></a>

## UPhysicsControlComponent::SetBodyModifiersInSetUpdateKinematicFromSimulation

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1414 · prototype

```
UE_API bool UPhysicsControlComponent::SetBodyModifiersInSetUpdateKinematicFromSimulation(const FName Set,const bool bUpdateKinematicFromSimulation)
```

[Разбор связанной реализации](symbols-0083.md#sym-82982)

Комментарий исходника

```
Sets whether body modifiers should update kinematics from the simulation results

@param Set The set of body modifiers to update. Standard sets will include "All" and things like
"ArmLeft", depending on how body modifiers have been created.
@param bUpdateKinematicFromSimulation Whether the body should be updated from the simulation when
it is kinematic, or whether it should track the kinematic target directly. This will be most
likely useful when using async physics, in order to make kinematic parts behave the same as
dynamic ones.
```

<a id="sym-83385"></a>

## UPhysicsControlComponent::CreateControlsAndBodyModifiersFromLimbBones

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1432 · prototype

```
UE_API bool UPhysicsControlComponent::CreateControlsAndBodyModifiersFromLimbBones(FPhysicsControlNames & AllWorldSpaceControls,TMap<FName,FPhysicsControlNames> & LimbWorldSpaceControls,FPhysicsControlNames & AllParentSpaceControls,TMap<FName,FPhysicsControlNames> & LimbParentSpaceControls,FPhysicsControlNames & AllBodyModifiers,TMap<FName,FPhysicsControlNames> & LimbBodyModifiers,USkeletalMeshComponent * SkeletalMeshComponent,const TArray<FPhysicsControlLimbSetupData> & LimbSetupData,const FPhysicsControlData WorldSpaceControlData,const FPhysicsControlData ParentSpaceControlData,const FPhysicsControlModifierData BodyModifierData,UPrimitiveComponent * WorldComponent=nullptr,FName WorldBoneName=NAME_None)
```

[Разбор связанной реализации](symbols-0083.md#sym-82984)

Комментарий исходника

```
Creates a collections of controls and body modifiers for a character, based on the description passed in.
This makes:
- World-space controls
- Parent-space controls
- Body modifiers
for all the body parts. In addition, they get added to sets, so they can be referenced later. Each control
is added to three sets:
- "All"
- "ControlType - i.e. "WorldSpace" or "ParentSpace", each of which will end up containing all controls of that type
- "ControlType_LimbName" - e.g. "WorldSpace_ArmLeft" or "ParentSpace_Head"
Each body modifier is added to "All" and a set named after the limb - e.g. "Spine" or "LegRight".
It is also possible to specify a mesh component to use for the "world" object - so that the world controls can
be made to work in the space of another object (or a bone if that is a skeletal mesh component)
```

<a id="sym-83386"></a>

## UPhysicsControlComponent::CreateControlsAndBodyModifiersFromPhysicsControlAsset

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1452 · prototype

```
UE_API bool UPhysicsControlComponent::CreateControlsAndBodyModifiersFromPhysicsControlAsset(USkeletalMeshComponent * SkeletalMeshComponent,UPrimitiveComponent * WorldComponent,FName WorldBoneName)
```

[Разбор связанной реализации](symbols-0083.md#sym-82985)

Комментарий исходника

```
This uses the control profile asset (that should have already been assigned in our data) to create
controls and body modifiers.
It is also possible to specify a mesh component to use for the "world" object - so that the world controls can
be made to work in the space of another object (or a bone if that is a skeletal mesh component)
```

<a id="sym-83387"></a>

## UPhysicsControlComponent::InvokeControlProfile

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1470 · prototype

```
UE_API bool UPhysicsControlComponent::InvokeControlProfile(const FName ProfileName,const FName ControlSetMask=TEXT (""),const FName BodyModifierSetMask=TEXT (""))
```

[Разбор связанной реализации](symbols-0083.md#sym-82986)

Комментарий исходника

```
Looks up the profile which should exist in the registered control profile asset, and invokes it.

@param ProfileName The name of the control profile to apply
@param ControlSetMask The optional name of a control set to use as a mask, so only controls
within that set will be modified. Standard control set names will include "All",
"WorldSpace", "ParentSpace" and things like "WorldSpace_ArmLeft", depending on how
controls have been created. If unset or invalid, no mask will be applied.
@param BodyModifierSetMask The optional name of a body modifier set to use as a mask, so only
body modifiers within that set will be modified. Standard body modifier sets will
include "All" and things like "ArmLeft", depending on how body modifiers have been
created. If unset or invalid, no mask will be applied.
@return true if successful, and false if the profile cannot be found.
```

<a id="sym-83388"></a>

## UPhysicsControlComponent::AddControlToSet

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1481 · prototype

```
UE_API void UPhysicsControlComponent::AddControlToSet(FPhysicsControlNames & NewSet,const FName Control,const FName Set)
```

[Разбор связанной реализации](symbols-0083.md#sym-82988)

Комментарий исходника

```
Adds a Control to a Set. This will add a new set if necessary. For example, you might
make a set of Controls called "ParentSpace_Feet" by calling this twice, passing in the left and right
foot ParentSpace controls.

@return The new/updated set of controls, in case you want to store it
```

<a id="sym-83389"></a>

## UPhysicsControlComponent::AddControlsToSet

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1489 · prototype

```
UE_API void UPhysicsControlComponent::AddControlsToSet(FPhysicsControlNames & NewSet,const TArray<FName> & Controls,const FName Set)
```

[Разбор связанной реализации](symbols-0083.md#sym-82989)

Комментарий исходника

```
Adds Controls to a Set. This will add a new set if necessary. For example, you might
make a set of ParentSpace Arm controls by calling this twice, passing in the left and right
arm ParentSpace controls.

@return The new/updated set of controls, in case you want to store it
```

<a id="sym-83390"></a>

## UPhysicsControlComponent::GetAllControlNames

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1493 · prototype

```
UE_API const TArray<FName> & UPhysicsControlComponent::GetAllControlNames() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82983)

Комментарий исходника

```
Returns a reference to all the control names that have been created.
```

<a id="sym-83391"></a>

## UPhysicsControlComponent::GetControlNamesInSet

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1499 · prototype

```
UE_API const TArray<FName> & UPhysicsControlComponent::GetControlNamesInSet(const FName Set) const
```

[Разбор связанной реализации](symbols-0083.md#sym-82990)

Комментарий исходника

```
Returns a reference to all the control names that have been created and are in the specified
set, which could be a limb, or a subsequently created set. Standard sets will include "All", "WorldSpace",
"ParentSpace" and things like "WorldSpace_ArmLeft", depending on how controls have been created.
```

<a id="sym-83392"></a>

## UPhysicsControlComponent::GetAllBodyModifierNames

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1503 · prototype

```
UE_API const TArray<FName> & UPhysicsControlComponent::GetAllBodyModifierNames() const
```

[Разбор связанной реализации](symbols-0083.md#sym-82991)

Комментарий исходника

```
Returns a reference to all the body modifier names that have been created.
```

<a id="sym-83393"></a>

## UPhysicsControlComponent::GetBodyModifierNamesInSet

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1509 · prototype

```
UE_API const TArray<FName> & UPhysicsControlComponent::GetBodyModifierNamesInSet(const FName Set) const
```

[Разбор связанной реализации](symbols-0083.md#sym-82992)

Комментарий исходника

```
Returns a reference to all the body modifier names that have been created and are in the specified
set, which could be a limb, or a subsequently created set. Standard sets will include "All" and things like
"ArmLeft", depending on how body modifiers have been created.
```

<a id="sym-83394"></a>

## UPhysicsControlComponent::AddBodyModifierToSet

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1515 · prototype

```
UE_API void UPhysicsControlComponent::AddBodyModifierToSet(FPhysicsControlNames & NewSet,const FName BodyModifier,const FName Set)
```

[Разбор связанной реализации](symbols-0083.md#sym-82993)

Комментарий исходника

```
Adds a body modifier to a Set. This will add a new set if necessary. For example, you might
make a set of body modifiers called "Feet" by calling this twice, passing in the left and right
foot body modifiers.
```

<a id="sym-83395"></a>

## UPhysicsControlComponent::AddBodyModifiersToSet

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1521 · prototype

```
UE_API void UPhysicsControlComponent::AddBodyModifiersToSet(FPhysicsControlNames & NewSet,const TArray<FName> & BodyModifiers,const FName Set)
```

[Разбор связанной реализации](symbols-0083.md#sym-82994)

Комментарий исходника

```
Adds body modifiers to a Set. This will add a new set if necessary. For example, you might
make a set of Arm body modifiers by calling this twice, passing in the left and right
arm body modifiers.
```

<a id="sym-83396"></a>

## UPhysicsControlComponent::GetSetsContainingControl

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1525 · prototype

```
UE_API TArray<FName> UPhysicsControlComponent::GetSetsContainingControl(const FName Control) const
```

[Разбор связанной реализации](symbols-0083.md#sym-82995)

Комментарий исходника

```
Returns the names of all sets containing the control (may be empty - e.g. if it doesn't exist)
```

<a id="sym-83397"></a>

## UPhysicsControlComponent::GetSetsContainingBodyModifier

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1529 · prototype

```
UE_API TArray<FName> UPhysicsControlComponent::GetSetsContainingBodyModifier(const FName Control) const
```

[Разбор связанной реализации](symbols-0083.md#sym-82996)

Комментарий исходника

```
Returns the names of all sets containing the body modifier (may be empty - e.g. if it doesn't exist)
```

<a id="sym-83398"></a>

## UPhysicsControlComponent::GetCachedBoneTransforms

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1537 · prototype

```
UE_API TArray<FTransform> UPhysicsControlComponent::GetCachedBoneTransforms(const USkeletalMeshComponent * SkeletalMeshComponent,const TArray<FName> & BoneNames)
```

[Разбор связанной реализации](symbols-0083.md#sym-82997)

Комментарий исходника

```
Gets the transforms of the requested bones that will be used as targets (in world space). Targets for bones
that are not found will be set to Identity. Note that these targets will have been calculated and cached
at the start of the Physics Control Component, so if using the built in tick, may be too old to be useful.
If you manually update the component then you can access these target transforms prior to applying your
own targets.
```

<a id="sym-83399"></a>

## UPhysicsControlComponent::GetCachedBonePositions

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1547 · prototype

```
UE_API TArray<FVector> UPhysicsControlComponent::GetCachedBonePositions(const USkeletalMeshComponent * SkeletalMeshComponent,const TArray<FName> & BoneNames)
```

[Разбор связанной реализации](symbols-0083.md#sym-82998)

Комментарий исходника

```
Gets the positions of the requested bones that will be used as targets (in world space). Targets for bones
that are not found will be set to zero. Note that these targets will have been calculated and cached
at the start of the Physics Control Component, so if using the built in tick, may be too old to be useful.
If you manually update the component then you can access these target transforms prior to applying your
own targets.
```

<a id="sym-83400"></a>

## UPhysicsControlComponent::GetCachedBoneOrientations

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1557 · prototype

```
UE_API TArray<FRotator> UPhysicsControlComponent::GetCachedBoneOrientations(const USkeletalMeshComponent * SkeletalMeshComponent,const TArray<FName> & BoneNames)
```

[Разбор связанной реализации](symbols-0083.md#sym-82999)

Комментарий исходника

```
Gets the orientations of the requested bones that will be used as targets (in world space). Targets for bones
that are not found will be set to identity. Note that these targets will have been calculated and cached
at the start of the Physics Control Component, so if using the built in tick, may be too old to be useful.
If you manually update the component then you can access these target transforms prior to applying your
own targets.
```

<a id="sym-83401"></a>

## UPhysicsControlComponent::GetCachedBoneTransform

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1567 · prototype

```
UE_API FTransform UPhysicsControlComponent::GetCachedBoneTransform(const USkeletalMeshComponent * SkeletalMeshComponent,const FName BoneName)
```

[Разбор связанной реализации](symbols-0083.md#sym-83000)

Комментарий исходника

```
Gets the transforms of the requested bone that will be used as a target (in world space). Targets for bones
that are not found will be set to Identity. Note that these targets will have been calculated and cached
at the start of the Physics Control Component, so if using the built in tick, may be too old to be useful.
If you manually update the component then you can access these target transforms prior to applying your
own targets.
```

<a id="sym-83402"></a>

## UPhysicsControlComponent::GetCachedBonePosition

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1577 · prototype

```
UE_API FVector UPhysicsControlComponent::GetCachedBonePosition(const USkeletalMeshComponent * SkeletalMeshComponent,const FName BoneName)
```

[Разбор связанной реализации](symbols-0084.md#sym-83001)

Комментарий исходника

```
Gets the position of the requested bone that will be used as a target (in world space). Targets for bones
that are not found will be set to zero. Note that these targets will have been calculated and cached
at the start of the Physics Control Component, so if using the built in tick, may be too old to be useful.
If you manually update the component then you can access these target transforms prior to applying your
own targets.
```

<a id="sym-83403"></a>

## UPhysicsControlComponent::GetCachedBoneOrientation

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1587 · prototype

```
UE_API FRotator UPhysicsControlComponent::GetCachedBoneOrientation(const USkeletalMeshComponent * SkeletalMeshComponent,const FName BoneName)
```

[Разбор связанной реализации](symbols-0084.md#sym-83002)

Комментарий исходника

```
Gets the orientation of the requested bone that will be used as a target (in world space). Targets for bones
that are not found will be set to Identity. Note that these targets will have been calculated and cached
at the start of the Physics Control Component, so if using the built in tick, may be too old to be useful.
If you manually update the component then you can access these target transforms prior to applying your
own targets.
```

<a id="sym-83404"></a>

## UPhysicsControlComponent::SetCachedBoneData

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1598 · prototype

```
UE_API bool UPhysicsControlComponent::SetCachedBoneData(const USkeletalMeshComponent * SkeletalMeshComponent,const FName BoneName,const FTransform & TM)
```

[Разбор связанной реализации](symbols-0084.md#sym-83003)

Комментарий исходника

```
This allows the caller to override the target that will have been calculated and cached at the start of
the Physics Control Component update. This is unlikely to be useful when using the built in tick,
but if you are manually updating the component then you may wish to call this after UpdateTargetCaches
but before UpdateControls.

@return true if successful, and false if no cached target can be found for the bone.
```

<a id="sym-83405"></a>

## UPhysicsControlComponent::SetCachedBoneVelocitiesToZero

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1606 · prototype

```
UE_API void UPhysicsControlComponent::SetCachedBoneVelocitiesToZero()
```

[Разбор связанной реализации](symbols-0084.md#sym-83004)

Комментарий исходника

```
This sets cached bone velocities to zero, by forgetting any previously used transform. This may be useful if
the pose is changed suddenly and you don't want this change to show up in the simulated velocities.
```

<a id="sym-83406"></a>

## UPhysicsControlComponent::ResetBodyModifierToCachedBoneTransform

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1618 · prototype

```
UE_API void UPhysicsControlComponent::ResetBodyModifierToCachedBoneTransform(const FName Name,const EResetToCachedTargetBehavior Behavior=EResetToCachedTargetBehavior::ResetImmediately,const bool bApplyToModifiersWithName=true,const bool bApplyToSetsWithName=true)
```

[Разбор связанной реализации](symbols-0084.md#sym-83005)

Комментарий исходника

```
This flags the body associated with the modifier, or modifiers in a set, to set (using
teleport) its position and velocity to the cached animation target. This will only affect
skeletal mesh component bodies.
Standard sets will include "All" and things like "ArmLeft", depending on how body modifiers have been created.

@param Name The name of the body modifier or set of body modifiers to use to identify the body/bodies to reset.
@param Behavior When the reset should happen.
@param bApplyToModifiersWithName If true, then body modifiers with the name will be modified
@param bApplyToSetsWithName If true, then body modifiers in sets with the name will be modified
```

<a id="sym-83407"></a>

## UPhysicsControlComponent::ResetBodyModifiersToCachedBoneTransforms

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1627 · prototype

```
UE_API void UPhysicsControlComponent::ResetBodyModifiersToCachedBoneTransforms(const TArray<FName> & Names,const EResetToCachedTargetBehavior Behavior=EResetToCachedTargetBehavior::ResetImmediately,const bool bApplyToModifiersWithName=true,const bool bApplyToSetsWithName=true)
```

[Разбор связанной реализации](symbols-0084.md#sym-83006)

Комментарий исходника

```
Calls ResetBodyModifierToCachedTarget for each of the body modifiers or body modifiers in the sets
Standard sets will include "All" and things like "ArmLeft", depending on how body modifiers have been created.
@param bApplyToModifiersWithName If true, then body modifiers with the name will be modified
@param bApplyToSetsWithName If true, then body modifiers in sets with the name will be modified
```

<a id="sym-83408"></a>

## UPhysicsControlComponent::ResetBodyModifiersInSetToCachedBoneTransforms

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1633 · prototype

```
UE_API void UPhysicsControlComponent::ResetBodyModifiersInSetToCachedBoneTransforms(const FName SetName,const EResetToCachedTargetBehavior Behavior=EResetToCachedTargetBehavior::ResetImmediately)
```

[Разбор связанной реализации](symbols-0084.md#sym-83007)

Комментарий исходника

```
Calls ResetBodyModifierToCachedTarget for each of the body modifiers in the set
```

<a id="sym-83409"></a>

## UPhysicsControlComponent::GetControlExists

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1639 · prototype

```
UE_API bool UPhysicsControlComponent::GetControlExists(const FName Name) const
```

[Разбор связанной реализации](symbols-0084.md#sym-83008)

Комментарий исходника

```
Indicates if a control with the name exists (doesn't produce a warning if it doesn't)
```

<a id="sym-83410"></a>

## UPhysicsControlComponent::GetBodyModifierExists

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1643 · prototype

```
UE_API bool UPhysicsControlComponent::GetBodyModifierExists(const FName Name) const
```

[Разбор связанной реализации](symbols-0084.md#sym-83009)

Комментарий исходника

```
Indicates if a body modifier with the name exists (doesn't produce a warning if it doesn't)
```

<a id="sym-83411"></a>

## UPhysicsControlComponent::LogControls

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1647 · prototype

```
UE_API void UPhysicsControlComponent::LogControls() const
```

[Разбор связанной реализации](symbols-0084.md#sym-83011)

Комментарий исходника

```
Logs all controls and control sets to console and log file
```

<a id="sym-83412"></a>

## UPhysicsControlComponent::LogBodyModifiers

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1651 · prototype

```
UE_API void UPhysicsControlComponent::LogBodyModifiers() const
```

[Разбор связанной реализации](symbols-0084.md#sym-83012)

Комментарий исходника

```
Logs all body modifiers and body modifier sets to console and log file
```

<a id="sym-83413"></a>

## UPhysicsControlComponent::LogControlsAndBodyModifiers

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1655 · prototype

```
UE_API void UPhysicsControlComponent::LogControlsAndBodyModifiers() const
```

[Разбор связанной реализации](symbols-0084.md#sym-83013)

Комментарий исходника

```
Logs all controls and body modifiers and their sets to console and log file
```

<a id="sym-83414"></a>

## UPhysicsControlComponent::OnRegister

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1727 · prototype

```
UE_API void UPhysicsControlComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0084.md#sym-83018)

Комментарий исходника

```
Begin ActorComponent interface
```

<a id="sym-83415"></a>

## UPhysicsControlComponent::ShouldCreatePhysicsState

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1728 · prototype

```
UE_API bool UPhysicsControlComponent::ShouldCreatePhysicsState() const
```

[Разбор связанной реализации](symbols-0084.md#sym-83014)

<a id="sym-83416"></a>

## UPhysicsControlComponent::OnCreatePhysicsState

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1729 · prototype

```
UE_API void UPhysicsControlComponent::OnCreatePhysicsState()
```

[Разбор связанной реализации](symbols-0084.md#sym-83015)

<a id="sym-83417"></a>

## UPhysicsControlComponent::OnDestroyPhysicsState

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1730 · prototype

```
UE_API void UPhysicsControlComponent::OnDestroyPhysicsState()
```

[Разбор связанной реализации](symbols-0084.md#sym-83017)

<a id="sym-83418"></a>

## UPhysicsControlComponent::DebugDraw

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1735 · prototype

```
UE_API void UPhysicsControlComponent::DebugDraw(FPrimitiveDrawInterface * PDI) const
```

[Разбор связанной реализации](symbols-0084.md#sym-83019)

Комментарий исходника

```
Used by the component visualizer
```

<a id="sym-83419"></a>

## UPhysicsControlComponent::DebugDrawControl

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1736 · prototype

```
UE_API void UPhysicsControlComponent::DebugDrawControl(FPrimitiveDrawInterface * PDI,const FPhysicsControlRecord & Record,const FName ControlName) const
```

[Разбор связанной реализации](symbols-0084.md#sym-83020)

<a id="sym-83420"></a>

## UPhysicsControlComponent::InitializeComponent

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1742 · prototype

```
UE_API void UPhysicsControlComponent::InitializeComponent()
```

[Разбор связанной реализации](symbols-0083.md#sym-82881)

Комментарий исходника

```
Begin UActorComponent Interface
```

<a id="sym-83421"></a>

## UPhysicsControlComponent::BeginDestroy

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1743 · prototype

```
UE_API void UPhysicsControlComponent::BeginDestroy()
```

[Разбор связанной реализации](symbols-0083.md#sym-82882)

<a id="sym-83422"></a>

## UPhysicsControlComponent::TickComponent

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1744 · prototype

```
UE_API void UPhysicsControlComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0083.md#sym-82885)

<a id="sym-83423"></a>

## UPhysicsControlComponent::DestroyPhysicsState

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1748 · prototype

```
UE_API void UPhysicsControlComponent::DestroyPhysicsState()
```

[Разбор связанной реализации](symbols-0084.md#sym-83016)

Комментарий исходника

```
Terminates everything we have made in physics
```

<a id="sym-83424"></a>

## UPhysicsControlComponent::GetBoneData

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1757 · prototype

```
UE_API bool UPhysicsControlComponent::GetBoneData(UE::PhysicsControl::FBoneData & OutBoneData,const UE::PhysicsControl::FPhysicsControlPoseData * & OutPoseData,const USkeletalMeshComponent * InSkeletalMeshComponent,const FName InBoneName) const
```

[Разбор связанной реализации](symbols-0084.md#sym-83024)

Комментарий исходника

```
Retrieves the bone data for the specified bone given the skeletal mesh component.

@param OutBoneData If successful, this will contain the output bone data.
@param OutPoseData If successful, this will contain the pose data structure, in case more info is required
@param InSkeletalMeshComponent Required to be a valid pointer to a skeletal mesh component
@param InBoneName The name of the bone to retrieve data for
@return true if the bone and data were found, false if not (in which case warnings will be logged)
```

<a id="sym-83425"></a>

## UPhysicsControlComponent::GetModifiableBoneData

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1769 · prototype

```
UE_API bool UPhysicsControlComponent::GetModifiableBoneData(UE::PhysicsControl::FBoneData * & OutBoneData,const USkeletalMeshComponent * InSkeletalMeshComponent,const FName InBoneName)
```

[Разбор связанной реализации](symbols-0084.md#sym-83025)

Комментарий исходника

```
Retrieves the bone data for the specified bone given the skeletal mesh component, for modification

@param OutBoneData If successful, this will point to the bone data.
@param InSkeletalMeshComponent Required to be a valid pointer to a skeletal mesh component
@param InBoneName The name of the bone to retrieve data for
@return true if the bone and data were found, false if not (in which case warnings will be logged)
```

<a id="sym-83426"></a>

## UPhysicsControlComponent::FindControl

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1775 · prototype

```
UE_API FPhysicsControl * UPhysicsControlComponent::FindControl(const FName Name)
```

[Разбор связанной реализации](symbols-0084.md#sym-83028)

Комментарий исходника

```
Retrieves the control for the name. Returns a null pointer if the name cannot be found
```

<a id="sym-83427"></a>

## UPhysicsControlComponent::FindControl

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1776 · prototype

```
UE_API const FPhysicsControl * UPhysicsControlComponent::FindControl(const FName Name) const
```

[Разбор связанной реализации](symbols-0084.md#sym-83029)

<a id="sym-83428"></a>

## UPhysicsControlComponent::FindControlRecord

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1779 · prototype

```
UE_API FPhysicsControlRecord * UPhysicsControlComponent::FindControlRecord(const FName Name)
```

[Разбор связанной реализации](symbols-0084.md#sym-83026)

Комментарий исходника

```
Retrieves the control record for the name. Returns a null pointer if the name cannot be found
```

<a id="sym-83429"></a>

## UPhysicsControlComponent::FindControlRecord

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1780 · prototype

```
UE_API const FPhysicsControlRecord * UPhysicsControlComponent::FindControlRecord(const FName Name) const
```

[Разбор связанной реализации](symbols-0084.md#sym-83027)

<a id="sym-83430"></a>

## UPhysicsControlComponent::UpdateCachedSkeletalBoneData

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1783 · prototype

```
UE_API void UPhysicsControlComponent::UpdateCachedSkeletalBoneData(float DeltaTime)
```

[Разбор связанной реализации](symbols-0084.md#sym-83030)

Комментарий исходника

```
Updates the world-space bone positions etc for each skeleton we're tracking
```

<a id="sym-83431"></a>

## UPhysicsControlComponent::ResetControls

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1787 · prototype

```
UE_API void UPhysicsControlComponent::ResetControls(bool bKeepControlRecords)
```

[Разбор связанной реализации](symbols-0084.md#sym-83031)

Комментарий исходника

```
Terminates the underlying physical constraints, resets our internal stored state for each control,
and optionally deletes all record of the controls.
```

<a id="sym-83432"></a>

## UPhysicsControlComponent::AddSkeletalMeshReferenceForCaching

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1790 · prototype

```
UE_API void UPhysicsControlComponent::AddSkeletalMeshReferenceForCaching(USkeletalMeshComponent * SkeletalMeshComponent)
```

[Разбор связанной реализации](symbols-0084.md#sym-83034)

Комментарий исходника

```
Starts caching skeletal mesh poses, and registers for a tick pre-requisite
```

<a id="sym-83433"></a>

## UPhysicsControlComponent::RemoveSkeletalMeshReferenceForCaching

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1794 · prototype

```
UE_API bool UPhysicsControlComponent::RemoveSkeletalMeshReferenceForCaching(USkeletalMeshComponent * SkeletalMeshComponent)
```

[Разбор связанной реализации](symbols-0084.md#sym-83035)

Комментарий исходника

```
Stops caching skeletal mesh poses (if this is the last one), and deregisters for a tick pre-requisite.
Returns true if this was the last reference, false otherwise.
```

<a id="sym-83434"></a>

## UPhysicsControlComponent::AddSkeletalMeshReferenceForModifier

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1797 · prototype

```
UE_API void UPhysicsControlComponent::AddSkeletalMeshReferenceForModifier(USkeletalMeshComponent * SkeletalMeshComponent)
```

[Разбор связанной реализации](symbols-0084.md#sym-83036)

Комментарий исходника

```
Records that a modifier is working with the skeletal mesh and stores original data if necessary
```

<a id="sym-83435"></a>

## UPhysicsControlComponent::RemoveSkeletalMeshReferenceForModifier

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1801 · prototype

```
UE_API bool UPhysicsControlComponent::RemoveSkeletalMeshReferenceForModifier(USkeletalMeshComponent * SkeletalMeshComponent)
```

[Разбор связанной реализации](symbols-0084.md#sym-83037)

Комментарий исходника

```
Records that a modifier has stopped working with the skeletal mesh and restores original data if necessary.
Returns true if this was the last reference, false otherwise.
```

<a id="sym-83436"></a>

## UPhysicsControlComponent::ApplyControl

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1807 · prototype

```
UE_API void UPhysicsControlComponent::ApplyControl(FPhysicsControlRecord & Record,FConstraintInstance * PhysicsAssetConstraintInstance,const FConstraintInstance * DefaultConstraintInstance)
```

[Разбор связанной реализации](symbols-0084.md#sym-83040)

Комментарий исходника

```
Update the constraint based on the record. PhysicsAssetConstraintInstance and
DefaultConstraintInstance are the live and authored constraint instances for this bone pair;
both are null when the control does not use skeletal animation or no matching constraint was
found in the physics asset.
```

<a id="sym-83437"></a>

## UPhysicsControlComponent::ApplyControlStrengths

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1814 · prototype

```
UE_API bool UPhysicsControlComponent::ApplyControlStrengths(FPhysicsControlRecord & Record,FConstraintInstance * ConstraintInstance)
```

[Разбор связанной реализации](symbols-0084.md#sym-83039)

Комментарий исходника

```
Updates the constraint strengths. Returns true if there is some strength,
false otherwise (e.g. to skip setting targets)
```

<a id="sym-83438"></a>

## UPhysicsControlComponent::CalculateControlTargetData

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1818 · prototype

```
UE_API void UPhysicsControlComponent::CalculateControlTargetData(FTransform & OutTargetTM,FTransform & OutSkeletalTargetTM,FVector & OutTargetVelocity,FVector & OutTargetAngularVelocity,const FPhysicsControlRecord & Record,bool bUsePreviousSkeletalTargetTM) const
```

[Разбор связанной реализации](symbols-0084.md#sym-83038)

Комментарий исходника

```
Calculates the Target TM and velocities that will get passed to the constraint - so this
is a target that is defined in the space of the parent body (or in world space, if it doesn't exist).
```

<a id="sym-83439"></a>

## UPhysicsControlComponent::ApplyBodyModifier

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1827 · prototype

```
UE_API void UPhysicsControlComponent::ApplyBodyModifier(FPhysicsBodyModifierRecord & BodyModifier)
```

[Разбор связанной реализации](symbols-0084.md#sym-83041)

Комментарий исходника

```
Updates the body based on the modifier
```

<a id="sym-83440"></a>

## UPhysicsControlComponent::ApplyKinematicTarget

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1831 · prototype

```
UE_API void UPhysicsControlComponent::ApplyKinematicTarget(const FPhysicsBodyModifierRecord & BodyModifier) const
```

[Разбор связанной реализации](symbols-0084.md#sym-83032)

Комментарий исходника

```
This will set the kinematic target for the appropriate body based on the weighted target position and
orientation (and whether any were found) for any controls that are related to the body modifier.
```

<a id="sym-83441"></a>

## UPhysicsControlComponent::ResetToCachedTarget

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1835 · prototype

```
UE_API void UPhysicsControlComponent::ResetToCachedTarget(const FPhysicsBodyModifierRecord & BodyModifier) const
```

[Разбор связанной реализации](symbols-0084.md#sym-83033)

Комментарий исходника

```
Sets the body (simulated or kinematic) to have the position/velocity etc state that has been cached.
Has no effect if there is no cached target data.
```

<a id="sym-83442"></a>

## UPhysicsControlComponent::FindBodyModifierRecord

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1839 · prototype

```
UE_API FPhysicsBodyModifierRecord * UPhysicsControlComponent::FindBodyModifierRecord(const FName Name)
```

[Разбор связанной реализации](symbols-0084.md#sym-83042)

Комментарий исходника

```
Retrieves the body modifier for the name. Note that if Name is blank then the first modifier will be returned,
assuming there is one.
```

<a id="sym-83443"></a>

## UPhysicsControlComponent::FindBodyModifierRecord

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1840 · prototype

```
UE_API const FPhysicsBodyModifierRecord * UPhysicsControlComponent::FindBodyModifierRecord(const FName Name) const
```

[Разбор связанной реализации](symbols-0084.md#sym-83043)

<a id="sym-83444"></a>

## UPhysicsControlComponent::DestroyControl

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1851 · prototype

```
UE_API bool UPhysicsControlComponent::DestroyControl(const FName Name,const EDestroyBehavior DestroyBehavior)
```

[Разбор связанной реализации](symbols-0084.md#sym-83044)

Комментарий исходника

```
Destroys the control. It will optionally be removed from the array of records too
```

<a id="sym-83445"></a>

## UPhysicsControlComponent::DestroyBodyModifier

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1854 · prototype

```
UE_API bool UPhysicsControlComponent::DestroyBodyModifier(const FName Name,const EDestroyBehavior DestroyBehavior)
```

[Разбор связанной реализации](symbols-0084.md#sym-83045)

Комментарий исходника

```
Destroys the modifier. It will optionally be removed from the array of records too
```

<a id="sym-83446"></a>

## UPhysicsControlComponent::ApplyControlAndModifierUpdates

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlComponent.h, строка 1867 · prototype

```
UE_API void UPhysicsControlComponent::ApplyControlAndModifierUpdates(const FPhysicsControlControlAndModifierUpdates & ControlAndModifierUpdates,const FName ControlSetMask=TEXT (""),const FName BodyModifierSetMask=TEXT (""))
```

[Разбор связанной реализации](symbols-0083.md#sym-82987)

Комментарий исходника

```
Applies the updates to controls and body modifiers

@param ControlAndModifierUpdates The updates to apply
@param ControlSetMask The optional name of a control set to use as a mask, so only controls
within that set will be modified. Standard control set names will include "All",
"WorldSpace", "ParentSpace" and things like "WorldSpace_ArmLeft", depending on how
controls have been created. If unset or invalid, no mask will be applied.
@param BodyModifierSetMask The optional name of a body modifier set to use as a mask, so only
body modifiers within that set will be modified. Standard body modifier sets will
include "All" and things like "ArmLeft", depending on how body modifiers have been
created. If unset or invalid, no mask will be applied.
```

<a id="sym-83447"></a>

## GetPhysicsMovementTypeName

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlData.h, строка 34 · function

```
FName GetPhysicsMovementTypeName(const EPhysicsMovementType MovementType)
```

AST · строки 34–48

```
36 Выбор ветви — switch (MovementType)
38   Ветка EPhysicsMovementType::Static
39     Возвращает "Static"
40   Ветка EPhysicsMovementType::Kinematic
41     Возвращает "Kinematic"
42   Ветка EPhysicsMovementType::Simulated
43     Возвращает "Simulated"
44   Ветка EPhysicsMovementType::Default
45     Возвращает "Default"
47 Возвращает "None"
```

<a id="sym-83448"></a>

## GetPhysicsControlTypeName

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlData.h, строка 62 · function

```
FName GetPhysicsControlTypeName(const EPhysicsControlType ControlType)
```

AST · строки 62–72

```
64 Выбор ветви — switch (ControlType)
66   Ветка EPhysicsControlType::WorldSpace
67     Возвращает "WorldSpace"
68   Ветка EPhysicsControlType::ParentSpace
69     Возвращает "ParentSpace"
71 Возвращает "None"
```

<a id="sym-83449"></a>

## FPhysicsControlSetUpdate::operator ==

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlData.h, строка 80 · prototype

```
bool FPhysicsControlSetUpdate::operator ==(const FPhysicsControlSetUpdate & other) const
```

Явное объявление · строки 80–80

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-83450"></a>

## FPhysicsControlSetUpdates::operator +=

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlData.h, строка 96 · prototype

```
UE_API FPhysicsControlSetUpdates & FPhysicsControlSetUpdates::operator +=(const FPhysicsControlSetUpdates & Other)
```

[Разбор связанной реализации](symbols-0084.md#sym-83048)

<a id="sym-83451"></a>

## FPhysicsControlSetUpdates::operator ==

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlData.h, строка 98 · prototype

```
bool FPhysicsControlSetUpdates::operator ==(const FPhysicsControlSetUpdates & other) const
```

Явное объявление · строки 98–98

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-83452"></a>

## FPhysicsControlModifierSparseData::FPhysicsControlModifierSparseData

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlData.h, строка 140 · function

```
FPhysicsControlModifierSparseData::FPhysicsControlModifierSparseData(const EPhysicsMovementType InMovementType=EPhysicsMovementType::Simulated,const ECollisionEnabled::Type InCollisionType=ECollisionEnabled::QueryAndPhysics,const float InGravityMultiplier=1.0f,const float InPhysicsBlendWeight=1.0f,const EPhysicsControlKinematicTargetSpace InKinematicTargetSpace=EPhysicsControlKinematicTargetSpace::OffsetInBoneSpace,const bool InUpdateKinematicFromSimulation=true,const bool InEnableCCD=false)
```

AST · строки 140–164

```
148 Инициализирует — : MovementType(InMovementType) , CollisionType(InCollisionType) , GravityMultiplier(InGravityMultiplier) , PhysicsBlendWeight(InPhysicsBlendWeight) , KinematicTargetSpace(InKinematicTargetSpace) , bUpdateKinematicFromSimulation(InUpdateKinematicFromSimulation) , bEnableCCD(InEnableCCD) // The flags , bEnableMovementType(true) , bEnableCollisionType(true) , bEnableGravityMultiplier(true) , bEnablePhysicsBlendWeight(true) , bEnableKinematicTargetSpace(true) , bEnablebUpdateKinematicFromSimulation(true) , bEnablebEnableCCD(true)
163 Пустое тело функции.
```

<a id="sym-83453"></a>

## FPhysicsControlModifierSparseData::operator ==

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlData.h, строка 166 · prototype

```
bool FPhysicsControlModifierSparseData::operator ==(const FPhysicsControlModifierSparseData & other) const
```

Явное объявление · строки 166–166

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-83454"></a>

## FPhysicsControlModifierData::FPhysicsControlModifierData

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlData.h, строка 244 · function

```
FPhysicsControlModifierData::FPhysicsControlModifierData(const EPhysicsMovementType InMovementType=EPhysicsMovementType::Simulated,const ECollisionEnabled::Type InCollisionType=ECollisionEnabled::QueryAndPhysics,const float InGravityMultiplier=1.0f,const float InPhysicsBlendWeight=1.0f,const EPhysicsControlKinematicTargetSpace InKinematicTargetSpace=EPhysicsControlKinematicTargetSpace::OffsetInBoneSpace,const bool InUpdateKinematicFromSimulation=true,const bool InEnableCCD=false)
```

AST · строки 244–260

```
252 Инициализирует — : MovementType(InMovementType) , CollisionType(InCollisionType) , KinematicTargetSpace(InKinematicTargetSpace) , GravityMultiplier(InGravityMultiplier) , PhysicsBlendWeight(InPhysicsBlendWeight) , bUpdateKinematicFromSimulation(InUpdateKinematicFromSimulation) , bEnableCCD(InEnableCCD)
259 Пустое тело функции.
```

<a id="sym-83455"></a>

## FPhysicsControlModifierData::operator ==

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlData.h, строка 262 · prototype

```
bool FPhysicsControlModifierData::operator ==(const FPhysicsControlModifierData & other) const
```

Явное объявление · строки 262–262

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-83456"></a>

## FPhysicsControlModifierData::UpdateFromSparseData

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlData.h, строка 266 · prototype

```
UE_API void FPhysicsControlModifierData::UpdateFromSparseData(const FPhysicsControlModifierSparseData & SparseData)
```

[Разбор связанной реализации](symbols-0084.md#sym-83058)

<a id="sym-83457"></a>

## FPhysicsBodyModifier::FPhysicsBodyModifier

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlData.h, строка 311 · function

```
FPhysicsBodyModifier::FPhysicsBodyModifier()
```

AST · строки 311–311

```
311 Пустое тело функции.
```

<a id="sym-83458"></a>

## FPhysicsBodyModifier::FPhysicsBodyModifier

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlData.h, строка 313 · function

```
FPhysicsBodyModifier::FPhysicsBodyModifier(FName InBoneName,const FPhysicsControlModifierData & InModifierData)
```

AST · строки 313–314

```
314 Инициализирует — : BoneName(InBoneName), ModifierData(InModifierData)
314 Пустое тело функции.
```

<a id="sym-83459"></a>

## FPhysicsBodyModifier::operator ==

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlData.h, строка 316 · prototype

```
bool FPhysicsBodyModifier::operator ==(const FPhysicsBodyModifier & other) const
```

Явное объявление · строки 316–316

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-83460"></a>

## FPhysicsBodyModifierCreationData::operator ==

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlData.h, строка 331 · prototype

```
bool FPhysicsBodyModifierCreationData::operator ==(const FPhysicsBodyModifierCreationData & other) const
```

Явное объявление · строки 331–331

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-83461"></a>

## FPhysicsControlSparseData::FPhysicsControlSparseData

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlData.h, строка 347 · function

```
FPhysicsControlSparseData::FPhysicsControlSparseData()
```

AST · строки 347–384

```
348 Инициализирует — : LinearStrength(0) , LinearDampingRatio(1) , LinearExtraDamping(0) , MaxForce(0) , AngularStrength(0) , AngularDampingRatio(1) , AngularExtraDamping(0) , MaxTorque(0) , LinearTargetVelocityMultiplier(1) , AngularTargetVelocityMultiplier(1) , CustomControlPoint(FVector::ZeroVector) , bEnabled(true) , bUseCustomControlPoint(false) , bUseSkeletalAnimation(true) , bDisableCollision(false) , bOnlyControlChildObject(false) , bUseAccelerationDriveMode(true) // the flags , bEnableLinearStrength(true) , bEnableLinearDampingRatio(true) , bEnableLinearExtraDamping(true) , bEnableMaxForce(true) , bEnableAngularStrength(true) , bEnableAngularDampingRatio(true) , bEnableAngularExtraDamping(true) , bEnableMaxTorque(true) , bEnableLinearTargetVelocityMultiplier(true) , bEnableAngularTargetVelocityMultiplier(true) , bEnableCustomControlPoint(true) , bEnablebEnabled(true) , bEnablebUseCustomControlPoint(true) , bEnablebUseSkeletalAnimation(true) , bEnablebDisableCollision(true) , bEnablebOnlyControlChildObject(true) , bEnablebUseAccelerationDriveMode(true)
383 Пустое тело функции.
```

<a id="sym-83462"></a>

## FPhysicsControlSparseData::operator ==

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlData.h, строка 386 · prototype

```
bool FPhysicsControlSparseData::operator ==(const FPhysicsControlSparseData & other) const
```

Явное объявление · строки 386–386

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-83463"></a>

## FPhysicsControlData::FPhysicsControlData

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlData.h, строка 533 · function

```
FPhysicsControlData::FPhysicsControlData()
```

AST · строки 533–552

```
534 Инициализирует — : bEnabled(true) , LinearStrength(0.0f) , LinearDampingRatio(1.0f) , LinearExtraDamping(0.0f) , MaxForce(0.0f) , AngularStrength(0.0f) , AngularDampingRatio(1.0f) , AngularExtraDamping(0.0f) , MaxTorque(0.0f) , LinearTargetVelocityMultiplier(1.0f) , AngularTargetVelocityMultiplier(1.0f) , CustomControlPoint(FVector::ZeroVector) , bUseCustomControlPoint(false) , bUseSkeletalAnimation(true) , bDisableCollision(false) , bOnlyControlChildObject(false) , bUseAccelerationDriveMode(true)
551 Пустое тело функции.
```

<a id="sym-83464"></a>

## FPhysicsControlData::operator ==

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlData.h, строка 554 · prototype

```
bool FPhysicsControlData::operator ==(const FPhysicsControlData & other) const
```

Явное объявление · строки 554–554

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-83465"></a>

## FPhysicsControlData::UpdateFromSparseData

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlData.h, строка 559 · prototype

```
UE_API void FPhysicsControlData::UpdateFromSparseData(const FPhysicsControlSparseData & SparseData)
```

[Разбор связанной реализации](symbols-0084.md#sym-83056)

Комментарий исходника

```
Applies the values that have been flagged as enabled from the sparse data
```

<a id="sym-83466"></a>

## FPhysicsControlData::GetControlPoint

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlData.h, строка 644 · prototype

```
UE_API FVector FPhysicsControlData::GetControlPoint(const ImmediatePhysics::FActorHandle * ChildActorHandle) const
```

[Разбор связанной реализации](symbols-0084.md#sym-83051)

Комментарий исходника

```
Returns the control point, which may be custom or automatic (centre of mass)
```

<a id="sym-83467"></a>

## FPhysicsControlSparseMultiplier::FPhysicsControlSparseMultiplier

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlData.h, строка 658 · function

```
FPhysicsControlSparseMultiplier::FPhysicsControlSparseMultiplier()
```

AST · строки 658–677

```
659 Инициализирует — : LinearStrengthMultiplier(1.0) , LinearDampingRatioMultiplier(1.0) , LinearExtraDampingMultiplier(1.0) , MaxForceMultiplier(1.0) , AngularStrengthMultiplier(1.0) , AngularDampingRatioMultiplier(1.0) , AngularExtraDampingMultiplier(1.0) , MaxTorqueMultiplier(1.0) // the flags , bEnableLinearStrengthMultiplier(true) , bEnableLinearDampingRatioMultiplier(true) , bEnableLinearExtraDampingMultiplier(true) , bEnableMaxForceMultiplier(true) , bEnableAngularStrengthMultiplier(true) , bEnableAngularDampingRatioMultiplier(true) , bEnableAngularExtraDampingMultiplier(true) , bEnableMaxTorqueMultiplier(true)
676 Пустое тело функции.
```

<a id="sym-83468"></a>

## FPhysicsControlSparseMultiplier::operator ==

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlData.h, строка 679 · prototype

```
bool FPhysicsControlSparseMultiplier::operator ==(const FPhysicsControlSparseMultiplier & other) const
```

Явное объявление · строки 679–679

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-83469"></a>

## FPhysicsControlMultiplier::FPhysicsControlMultiplier

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlData.h, строка 753 · function

```
FPhysicsControlMultiplier::FPhysicsControlMultiplier()
```

AST · строки 753–763

```
754 Инициализирует — : LinearStrengthMultiplier(1.0) , LinearDampingRatioMultiplier(1.0) , LinearExtraDampingMultiplier(1.0) , MaxForceMultiplier(1.0) , AngularStrengthMultiplier(1.0) , AngularDampingRatioMultiplier(1.0) , AngularExtraDampingMultiplier(1.0) , MaxTorqueMultiplier(1.0)
762 Пустое тело функции.
```

<a id="sym-83470"></a>

## operator <<

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlData.h, строка 765 · function

```
FArchive & operator <<(FArchive & Ar,FPhysicsControlMultiplier & Data)
```

Границы Ctags · строки 765–776

```
767 Операция — Ar << Data.LinearStrengthMultiplier
768 Операция — Ar << Data.LinearDampingRatioMultiplier
769 Операция — Ar << Data.LinearExtraDampingMultiplier
770 Операция — Ar << Data.MaxForceMultiplier
771 Операция — Ar << Data.AngularStrengthMultiplier
772 Операция — Ar << Data.AngularDampingRatioMultiplier
773 Операция — Ar << Data.AngularExtraDampingMultiplier
774 Операция — Ar << Data.MaxTorqueMultiplier
775 Возвращает Ar
```

<a id="sym-83471"></a>

## FPhysicsControlMultiplier::operator ==

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlData.h, строка 778 · prototype

```
bool FPhysicsControlMultiplier::operator ==(const FPhysicsControlMultiplier & other) const
```

Явное объявление · строки 778–778

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-83472"></a>

## FPhysicsControlMultiplier::UpdateFromSparseData

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlData.h, строка 781 · prototype

```
UE_API void FPhysicsControlMultiplier::UpdateFromSparseData(const FPhysicsControlSparseMultiplier & SparseData)
```

[Разбор связанной реализации](symbols-0084.md#sym-83057)

Комментарий исходника

```
Applies the values that have been flagged as enabled from the sparse data
```

<a id="sym-83473"></a>

## FPhysicsControlTarget::FPhysicsControlTarget

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlData.h, строка 826 · function

```
FPhysicsControlTarget::FPhysicsControlTarget()
```

AST · строки 826–833

```
827 Инициализирует — : TargetPosition(ForceInitToZero) , TargetVelocity(ForceInitToZero) , TargetOrientation(ForceInitToZero) , TargetAngularVelocity(ForceInitToZero) , bApplyControlPointToTarget(false)
832 Пустое тело функции.
```

<a id="sym-83474"></a>

## operator <<

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlData.h, строка 835 · function

```
FArchive & operator <<(FArchive & Ar,FPhysicsControlTarget & Data)
```

Границы Ctags · строки 835–843

```
837 Операция — Ar << Data.TargetPosition
838 Операция — Ar << Data.TargetVelocity
839 Операция — Ar << Data.TargetOrientation
840 Операция — Ar << Data.TargetAngularVelocity
841 Операция — Ar << Data.bApplyControlPointToTarget
842 Возвращает Ar
```

<a id="sym-83475"></a>

## FPhysicsControl::FPhysicsControl

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlData.h, строка 877 · function

```
FPhysicsControl::FPhysicsControl()
```

AST · строки 877–877

```
877 Пустое тело функции.
```

<a id="sym-83476"></a>

## FPhysicsControl::FPhysicsControl

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlData.h, строка 879 · function

```
FPhysicsControl::FPhysicsControl(const FName & InParentBoneName,const FName & InChildBoneName,const FPhysicsControlData & InControlData)
```

AST · строки 879–887

```
883 Инициализирует — : ParentBoneName(InParentBoneName) , ChildBoneName(InChildBoneName) , ControlData(InControlData)
886 Пустое тело функции.
```

<a id="sym-83477"></a>

## FPhysicsControl::operator ==

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlData.h, строка 889 · prototype

```
bool FPhysicsControl::operator ==(const FPhysicsControl & other) const
```

Явное объявление · строки 889–889

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-83478"></a>

## FPhysicsControl::IsEnabled

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlData.h, строка 892 · function

```
bool FPhysicsControl::IsEnabled() const
```

AST · строки 892–892

```
892 Возвращает ControlData.bEnabled
```

<a id="sym-83479"></a>

## FPhysicsControlCreationData::operator ==

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlData.h, строка 920 · prototype

```
bool FPhysicsControlCreationData::operator ==(const FPhysicsControlCreationData & other) const
```

Явное объявление · строки 920–920

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-83480"></a>

## FPhysicsControlNamedControlParameters::FPhysicsControlNamedControlParameters

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlData.h, строка 935 · function

```
FPhysicsControlNamedControlParameters::FPhysicsControlNamedControlParameters()
```

AST · строки 935–935

```
935 Пустое тело функции.
```

<a id="sym-83481"></a>

## FPhysicsControlNamedControlParameters::FPhysicsControlNamedControlParameters

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlData.h, строка 937 · function

```
FPhysicsControlNamedControlParameters::FPhysicsControlNamedControlParameters(FName InName,const FPhysicsControlSparseData & InData)
```

AST · строки 937–938

```
938 Инициализирует — : Name(InName), Data(InData)
938 Пустое тело функции.
```

<a id="sym-83482"></a>

## FPhysicsControlNamedControlParameters::operator ==

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlData.h, строка 940 · prototype

```
bool FPhysicsControlNamedControlParameters::operator ==(const FPhysicsControlNamedControlParameters & other) const
```

Явное объявление · строки 940–940

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-83483"></a>

## FPhysicsControlNamedControlMultiplierParameters::FPhysicsControlNamedControlMultiplierParameters

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlData.h, строка 956 · function

```
FPhysicsControlNamedControlMultiplierParameters::FPhysicsControlNamedControlMultiplierParameters()
```

AST · строки 956–956

```
956 Пустое тело функции.
```

<a id="sym-83484"></a>

## FPhysicsControlNamedControlMultiplierParameters::FPhysicsControlNamedControlMultiplierParameters

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlData.h, строка 958 · function

```
FPhysicsControlNamedControlMultiplierParameters::FPhysicsControlNamedControlMultiplierParameters(FName InName,const FPhysicsControlSparseMultiplier & InData)
```

AST · строки 958–959

```
959 Инициализирует — : Name(InName), Data(InData)
959 Пустое тело функции.
```

<a id="sym-83485"></a>

## FPhysicsControlNamedControlMultiplierParameters::operator ==

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlData.h, строка 961 · prototype

```
bool FPhysicsControlNamedControlMultiplierParameters::operator ==(const FPhysicsControlNamedControlMultiplierParameters & other) const
```

Явное объявление · строки 961–961

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-83486"></a>

## FPhysicsControlNamedModifierParameters::FPhysicsControlNamedModifierParameters

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlData.h, строка 978 · function

```
FPhysicsControlNamedModifierParameters::FPhysicsControlNamedModifierParameters()
```

AST · строки 978–978

```
978 Пустое тело функции.
```

<a id="sym-83487"></a>

## FPhysicsControlNamedModifierParameters::FPhysicsControlNamedModifierParameters

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlData.h, строка 980 · function

```
FPhysicsControlNamedModifierParameters::FPhysicsControlNamedModifierParameters(FName InName,const FPhysicsControlModifierSparseData & InData)
```

AST · строки 980–981

```
981 Инициализирует — : Name(InName), Data(InData)
981 Пустое тело функции.
```

<a id="sym-83488"></a>

## FPhysicsControlNamedModifierParameters::operator ==

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlData.h, строка 983 · prototype

```
bool FPhysicsControlNamedModifierParameters::operator ==(const FPhysicsControlNamedModifierParameters & other) const
```

Явное объявление · строки 983–983

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-83489"></a>

## FPhysicsControlControlAndModifierParameters::Add

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlData.h, строка 1016 · function

```
void FPhysicsControlControlAndModifierParameters::Add(const FPhysicsControlNamedControlParameters & InParameters)
```

Передаёт управление ControlParameters.Add с аргументами InParameters. Сам вызов записан как отдельная инструкция.

AST · строки 1016–1016

```
1016 Вызывает ControlParameters.Add(InParameters)
```

<a id="sym-83490"></a>

## FPhysicsControlControlAndModifierParameters::Add

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlData.h, строка 1017 · function

```
void FPhysicsControlControlAndModifierParameters::Add(const FPhysicsControlNamedControlMultiplierParameters & InParameters)
```

Передаёт управление ControlMultiplierParameters.Add с аргументами InParameters. Сам вызов записан как отдельная инструкция.

AST · строки 1017–1017

```
1017 Вызывает ControlMultiplierParameters.Add(InParameters)
```

<a id="sym-83491"></a>

## FPhysicsControlControlAndModifierParameters::Add

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlData.h, строка 1018 · function

```
void FPhysicsControlControlAndModifierParameters::Add(const FPhysicsControlNamedModifierParameters & InParameters)
```

Передаёт управление ModifierParameters.Add с аргументами InParameters. Сам вызов записан как отдельная инструкция.

AST · строки 1018–1018

```
1018 Вызывает ModifierParameters.Add(InParameters)
```

<a id="sym-83492"></a>

## FPhysicsControlControlAndModifierUpdates::operator ==

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlData.h, строка 1028 · prototype

```
bool FPhysicsControlControlAndModifierUpdates::operator ==(const FPhysicsControlControlAndModifierUpdates & other) const
```

Явное объявление · строки 1028–1028

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-83493"></a>

## FPhysicsControlAndBodyModifierCreationDatas::operator +=

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlData.h, строка 1049 · prototype

```
UE_API FPhysicsControlAndBodyModifierCreationDatas & FPhysicsControlAndBodyModifierCreationDatas::operator +=(const FPhysicsControlAndBodyModifierCreationDatas & other)
```

[Разбор связанной реализации](symbols-0084.md#sym-83049)

<a id="sym-83494"></a>

## FPhysicsControlAndBodyModifierCreationDatas::operator ==

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlData.h, строка 1051 · prototype

```
UE_API bool FPhysicsControlAndBodyModifierCreationDatas::operator ==(const FPhysicsControlAndBodyModifierCreationDatas & other) const
```

[Разбор связанной реализации](symbols-0084.md#sym-83050)

<a id="sym-83495"></a>

## ConvertForceType

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlData.h, строка 1069 · prototype

```
UE_API EPhysicsControlForceType ConvertForceType(ImmediatePhysics_Shared::EForceType InForceType)
```

[Разбор связанной реализации](symbols-0084.md#sym-83046)

<a id="sym-83496"></a>

## ConvertForceType

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlData.h, строка 1070 · prototype

```
UE_API ImmediatePhysics_Shared::EForceType ConvertForceType(EPhysicsControlForceType InForceType)
```

[Разбор связанной реализации](symbols-0084.md#sym-83047)

<a id="sym-83497"></a>

## FPhysicsControlNamedForceAndTorqueData::FPhysicsControlNamedForceAndTorqueData

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlData.h, строка 1104 · function

```
FPhysicsControlNamedForceAndTorqueData::FPhysicsControlNamedForceAndTorqueData()
```

AST · строки 1104–1104

```
1104 Пустое тело функции.
```

<a id="sym-83498"></a>

## FPhysicsControlNamedForceAndTorqueData::FPhysicsControlNamedForceAndTorqueData

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlData.h, строка 1106 · function

```
FPhysicsControlNamedForceAndTorqueData::FPhysicsControlNamedForceAndTorqueData(const FName InName,const FPhysicsControlForceAndTorqueData & InData)
```

AST · строки 1106–1107

```
1107 Инициализирует — : Name(InName), ForceAndTorqueData(InData)
1107 Пустое тело функции.
```

<a id="sym-83499"></a>

## Interpolate

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlData.h, строка 1117 · prototype

```
FPhysicsControlData Interpolate(const FPhysicsControlData & A,const FPhysicsControlData & B,const float Weight)
```

[Разбор связанной реализации](symbols-0084.md#sym-83052)

Комментарий исходника

```
Functions to interpolate between various control/modifier datas
```

<a id="sym-83500"></a>

## Interpolate

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlData.h, строка 1119 · prototype

```
FPhysicsControlSparseData Interpolate(const FPhysicsControlSparseData & A,const FPhysicsControlSparseData & B,const float Weight)
```

[Разбор связанной реализации](symbols-0084.md#sym-83053)

<a id="sym-83501"></a>

## Interpolate

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlData.h, строка 1122 · prototype

```
FPhysicsControlModifierData Interpolate(const FPhysicsControlModifierData & A,const FPhysicsControlModifierData & B,const float Weight)
```

[Разбор связанной реализации](symbols-0084.md#sym-83054)

<a id="sym-83502"></a>

## Interpolate

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlData.h, строка 1124 · prototype

```
FPhysicsControlModifierSparseData Interpolate(const FPhysicsControlModifierSparseData & A,const FPhysicsControlModifierSparseData & B,const float Weight)
```

[Разбор связанной реализации](symbols-0084.md#sym-83055)

<a id="sym-83503"></a>

## UE::PhysicsControl::ConvertStrengthToSpringParams

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlHelpers.h, строка 22 · prototype

```
void UE::PhysicsControl::ConvertStrengthToSpringParams(FVector & OutSpring,FVector & OutDamping,const FVector & InStrength,const FVector & InDampingRatio,const FVector & InExtraDamping)
```

[Разбор связанной реализации](symbols-0084.md#sym-83061)

Комментарий исходника

```
Converts strength/damping ratio/extra damping into spring stiffness/damping
```

<a id="sym-83504"></a>

## UE::PhysicsControl::ConvertConstraintProfileToControlData

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlHelpers.h, строка 29 · prototype

```
void UE::PhysicsControl::ConvertConstraintProfileToControlData(FPhysicsControlData & OutControlData,const FConstraintProfileProperties & InProfileProperties)
```

[Разбор связанной реализации](symbols-0084.md#sym-83068)

Комментарий исходника

```
Converts the drive settings from the constraint profile into the control data strength/damping etc.
Approximations will be made if (a) the linear drive has different values for the x/y/z axes, or (b)
the constraint profile is set to use twist/swing instead of slerp for the angular drive.
```

<a id="sym-83505"></a>

## UE::PhysicsControl::GetBodyInstance

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlHelpers.h, строка 36 · prototype

```
FBodyInstance * UE::PhysicsControl::GetBodyInstance(UPrimitiveComponent * Component,const FName BoneName)
```

[Разбор связанной реализации](symbols-0084.md#sym-83069)

Комментарий исходника

```
Attempts to find a BodyInstance from the component. If it is a primitive or static mesh component the
single body instance will be returned. If it is a skeletal mesh then if BoneName can be found, the
body instance corresponding to that bone will be returned. Otherwise it will return nullptr if
the bone can't be found.
```

<a id="sym-83506"></a>

## UE::PhysicsControl::GetPhysicalParentBone

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlHelpers.h, строка 41 · prototype

```
FName UE::PhysicsControl::GetPhysicalParentBone(USkeletalMeshComponent * SkeletalComponent,FName BoneName)
```

[Разбор связанной реализации](symbols-0084.md#sym-83070)

Комментарий исходника

```
Attempts to find the parent physical bone given a skeletal mesh and starting bone. This walks up
the hierarchy, ignoring non-physical bones, until either a physical bone is found, or it has reached
the root without finding a physical bone.
```

<a id="sym-83507"></a>

## UE::PhysicsControl::CalculateAngularVelocity

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlHelpers.h, строка 44 · function

```
FVector UE::PhysicsControl::CalculateAngularVelocity(const FQuat & PrevQ,const FQuat & CurrentQ,float Dt)
```

AST · строки 44–48

```
46 Объявляет — const FQuat DeltaQ = (CurrentQ * PrevQ.Inverse()).GetShortestArcWith(FQuat::Identity);
47 Возвращает (Dt > UE_SMALL_NUMBER) ? DeltaQ.ToRotationVector() / Dt : FVector::ZeroVector
```

<a id="sym-83508"></a>

## UE::PhysicsControl::CalculateLinearVelocity

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlHelpers.h, строка 51 · function

```
FVector UE::PhysicsControl::CalculateLinearVelocity(const FVector & PrevP,const FVector & CurrentP,float Dt)
```

AST · строки 51–54

```
53 Возвращает (Dt > UE_SMALL_NUMBER) ? (CurrentP - PrevP) / Dt : FVector::ZeroVector
```

<a id="sym-83509"></a>

## UE::PhysicsControl::ConvertStrengthToSpringParams

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlHelpers.h, строка 58 · function

```
void UE::PhysicsControl::ConvertStrengthToSpringParams(TOut & OutSpring,TOut & OutDamping,double InStrength,double InDampingRatio,double InExtraDamping)
```

AST · строки 58–68

```
62 Объявляет — const double ClampedStrength = FMath::Max(InStrength, 0.0);
63 Объявляет — TOut AngularFrequency = TOut(ClampedStrength * UE_DOUBLE_TWO_PI);
64 Объявляет — TOut Stiffness = AngularFrequency * AngularFrequency;
66 Записывает в OutSpring значение Stiffness
67 Записывает в OutDamping значение TOut(InExtraDamping + 2 * InDampingRatio * AngularFrequency)
```

<a id="sym-83510"></a>

## UE::PhysicsControl::ConvertSpringToStrengthParams

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlHelpers.h, строка 73 · function

```
void UE::PhysicsControl::ConvertSpringToStrengthParams(TOut & OutStrength,TOut & OutDampingRatio,TOut & OutExtraDamping,const double InSpring,const double InDamping)
```

AST · строки 73–100

```
78 Объявляет — TOut AngularFrequency = TOut(FMath::Sqrt(InSpring));
79 Записывает в OutStrength значение AngularFrequency / UE_TWO_PI
83 Записывает в OutDampingRatio значение 1
84 Объявляет — TOut ImpliedDamping = TOut(2.0 * OutDampingRatio * AngularFrequency);
86 Если (ImpliedDamping < InDamping)
88   Записывает в OutExtraDamping значение TOut(InDamping) - ImpliedDamping
90 Иначе
90   Если (AngularFrequency > 0)
92     Записывает в OutExtraDamping значение 0
93     Записывает в OutDampingRatio значение TOut(InDamping) / (2 * AngularFrequency)
95   Иначе
97     Записывает в OutDampingRatio значение 1
98     Записывает в OutExtraDamping значение TOut(InDamping)
```

<a id="sym-83511"></a>

## FPhysicsControlLimbSetupData::FPhysicsControlLimbSetupData

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlLimbData.h, строка 25 · function

```
FPhysicsControlLimbSetupData::FPhysicsControlLimbSetupData()
```

AST · строки 25–28

```
26 Инициализирует — : bIncludeParentBone(false), bCreateWorldSpaceControls(true) , bCreateParentSpaceControls(true), bCreateBodyModifiers(true)
28 Пустое тело функции.
```

<a id="sym-83512"></a>

## FPhysicsControlLimbSetupData::operator ==

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlLimbData.h, строка 30 · prototype

```
bool FPhysicsControlLimbSetupData::operator ==(const FPhysicsControlLimbSetupData & other) const
```

Явное объявление · строки 30–30

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-83513"></a>

## FPhysicsControlLimbBones::FPhysicsControlLimbBones

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlLimbData.h, строка 66 · function

```
FPhysicsControlLimbBones::FPhysicsControlLimbBones()
```

AST · строки 66–69

```
67 Инициализирует — : bFirstBoneIsAdditional(false), bCreateWorldSpaceControls(true) , bCreateParentSpaceControls(true), bCreateBodyModifiers(true)
69 Пустое тело функции.
```

<a id="sym-83514"></a>

## FPhysicsControlCharacterSetupData::operator +=

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlLimbData.h, строка 102 · prototype

```
UE_API FPhysicsControlCharacterSetupData & FPhysicsControlCharacterSetupData::operator +=(const FPhysicsControlCharacterSetupData & other)
```

[Разбор связанной реализации](symbols-0084.md#sym-83071)

<a id="sym-83515"></a>

## FPhysicsControlCharacterSetupData::operator ==

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlLimbData.h, строка 104 · prototype

```
bool FPhysicsControlCharacterSetupData::operator ==(const FPhysicsControlCharacterSetupData & other) const
```

Явное объявление · строки 104–104

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-83516"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlLog.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPhysicsControl,Warning,Warning)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-83517"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlLog.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPhysicsControl,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-83518"></a>

## FPhysicsControlModule::StartupModule

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlModule.h, строка 12 · prototype

```
void FPhysicsControlModule::StartupModule()
```

[Разбор связанной реализации](symbols-0084.md#sym-83073)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-83519"></a>

## FPhysicsControlModule::ShutdownModule

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlModule.h, строка 13 · prototype

```
void FPhysicsControlModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0084.md#sym-83074)

<a id="sym-83520"></a>

## FPhysicsControlNameRecords::AddControl

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlNameRecords.h, строка 16 · prototype

```
void FPhysicsControlNameRecords::AddControl(FName Name,FName SetName,bool bAddToAll=true)
```

[Разбор связанной реализации](symbols-0084.md#sym-83076)

Комментарий исходника

```
Adds Name to SetName as well as optionally adding it to the set "All"
```

<a id="sym-83521"></a>

## FPhysicsControlNameRecords::AddControl

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlNameRecords.h, строка 18 · prototype

```
void FPhysicsControlNameRecords::AddControl(FName Name,TConstArrayView<FName> SetNames,bool bAddToAll=true)
```

[Разбор связанной реализации](symbols-0084.md#sym-83077)

Комментарий исходника

```
Adds Name to SetNames as well as optionally adding it to the set "All"
```

<a id="sym-83522"></a>

## FPhysicsControlNameRecords::AddControls

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlNameRecords.h, строка 20 · prototype

```
void FPhysicsControlNameRecords::AddControls(TConstArrayView<FName> ControlNames,const FName SetName,bool bAddToAll=true)
```

[Разбор связанной реализации](symbols-0084.md#sym-83078)

Комментарий исходника

```
Adds a collection of Names to SetName as well as optionally adding them to the set "All"
```

<a id="sym-83523"></a>

## FPhysicsControlNameRecords::RemoveControl

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlNameRecords.h, строка 22 · prototype

```
void FPhysicsControlNameRecords::RemoveControl(FName Name)
```

[Разбор связанной реализации](symbols-0084.md#sym-83079)

Комментарий исходника

```
Removes Name from all Sets
```

<a id="sym-83524"></a>

## FPhysicsControlNameRecords::GetControlNamesInSet

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlNameRecords.h, строка 23 · prototype

```
const TArray<FName> & FPhysicsControlNameRecords::GetControlNamesInSet(FName SetName) const
```

[Разбор связанной реализации](symbols-0084.md#sym-83080)

<a id="sym-83525"></a>

## FPhysicsControlNameRecords::AddBodyModifier

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlNameRecords.h, строка 26 · prototype

```
void FPhysicsControlNameRecords::AddBodyModifier(FName Name,FName SetName,bool bAddToAll=true)
```

[Разбор связанной реализации](symbols-0084.md#sym-83081)

Комментарий исходника

```
Adds Name to SetName as well as optionally adding it to the set "All"
```

<a id="sym-83526"></a>

## FPhysicsControlNameRecords::AddBodyModifier

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlNameRecords.h, строка 28 · prototype

```
void FPhysicsControlNameRecords::AddBodyModifier(FName Name,TConstArrayView<FName> SetNames,bool bAddToAll=true)
```

[Разбор связанной реализации](symbols-0084.md#sym-83082)

Комментарий исходника

```
Adds Name to SetNames as well as optionally adding it to the set "All"
```

<a id="sym-83527"></a>

## FPhysicsControlNameRecords::AddBodyModifiers

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlNameRecords.h, строка 30 · prototype

```
void FPhysicsControlNameRecords::AddBodyModifiers(TConstArrayView<FName> BodyModifierNames,const FName SetName,bool bAddToAll=true)
```

[Разбор связанной реализации](symbols-0084.md#sym-83083)

Комментарий исходника

```
Adds a collection of Names to SetName as well as optionally adding them to the set "All"
```

<a id="sym-83528"></a>

## FPhysicsControlNameRecords::RemoveBodyModifier

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlNameRecords.h, строка 32 · prototype

```
void FPhysicsControlNameRecords::RemoveBodyModifier(FName Name)
```

[Разбор связанной реализации](symbols-0084.md#sym-83084)

Комментарий исходника

```
Removes Name from all Sets
```

<a id="sym-83529"></a>

## FPhysicsControlNameRecords::GetBodyModifierNamesInSet

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlNameRecords.h, строка 33 · prototype

```
const TArray<FName> & FPhysicsControlNameRecords::GetBodyModifierNamesInSet(FName SetName) const
```

[Разбор связанной реализации](symbols-0084.md#sym-83085)

<a id="sym-83530"></a>

## FPhysicsControlNameRecords::Reset

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlNameRecords.h, строка 36 · prototype

```
void FPhysicsControlNameRecords::Reset()
```

[Разбор связанной реализации](symbols-0084.md#sym-83086)

Комментарий исходника

```
Remove all control and modifier sets.
```

<a id="sym-83531"></a>

## ExpandName

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlNameRecords.h, строка 49 · prototype

```
TArray<FName> ExpandName(const FName InName,const TMap<FName,TArray<FName>> & Sets)
```

[Разбор связанной реализации](symbols-0084.md#sym-83087)

Комментарий исходника

```
Returns a copy of the supplied list of names in which any names that match keys in the
supplied 'Sets' map are replaced with all the names in the array associated with that key.
```

<a id="sym-83532"></a>

## ExpandNames

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlNameRecords.h, строка 50 · prototype

```
TArray<FName> ExpandNames(const TArray<FName> & InNames,const TMap<FName,TArray<FName>> & Sets)
```

[Разбор связанной реализации](symbols-0084.md#sym-83088)

<a id="sym-83533"></a>

## FPhysicsControlObjectVersion::FPhysicsControlObjectVersion

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlObjectVersion.h, строка 57 · function

```
FPhysicsControlObjectVersion::FPhysicsControlObjectVersion()
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-83534"></a>

## UE::PhysicsControl::GetLimbBones

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlOperatorNameGeneration.h, строка 29 · prototype

```
TMap<FName,FPhysicsControlLimbBones> UE::PhysicsControl::GetLimbBones(const TArray<FPhysicsControlLimbSetupData> & LimbSetupDatas,const FReferenceSkeleton & RefSkeleton,const UPhysicsAsset * PhysicsAsset)
```

[Разбор связанной реализации](symbols-0084.md#sym-83096)

Комментарий исходника

```
Parse the skeleton tree to figure out which bones are associated with which limbs.
```

<a id="sym-83535"></a>

## UE::PhysicsControl::CollectOperatorNames

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlOperatorNameGeneration.h, строка 36 · prototype

```
void UE::PhysicsControl::CollectOperatorNames(const FPhysicsControlCharacterSetupData & CharacterSetupData,const FPhysicsControlAndBodyModifierCreationDatas & AdditionalControlsAndBodyModifiers,const TMap<FName,FPhysicsControlLimbBones> AllLimbBones,const FReferenceSkeleton & RefSkeleton,const UPhysicsAsset * PhysicsAsset,TSet<FName> & BodyModifierNames,TSet<FName> & ControlNames,FPhysicsControlNameRecords & NameRecords)
```

[Разбор связанной реализации](symbols-0084.md#sym-83097)

Комментарий исходника

```
Populates the supplied body modifier names, control names and name records structures with the
names and sets that would be created for the supplied limb bones, skeleton and physics asset.
```

<a id="sym-83536"></a>

## UE::PhysicsControl::CreateOperatorsForNode

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlOperatorNameGeneration.h, строка 47 · prototype

```
void UE::PhysicsControl::CreateOperatorsForNode(FAnimNode_RigidBodyWithControl * Node,const FPhysicsControlCharacterSetupData & CharacterSetupData,const FPhysicsControlAndBodyModifierCreationDatas & AdditionalControlsAndBodyModifiers,const TMap<FName,FPhysicsControlLimbBones> AllLimbBones,const FReferenceSkeleton & RefSkeleton,const UPhysicsAsset * PhysicsAsset,FPhysicsControlNameRecords & NameRecords)
```

[Разбор связанной реализации](symbols-0084.md#sym-83100)

Комментарий исходника

```
Creates the body modifiers, controls and sets for the supplied node, limb bones, skeleton and physics asset.
```

<a id="sym-83537"></a>

## UE::PhysicsControl::CreateAdditionalSets

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlOperatorNameGeneration.h, строка 57 · prototype

```
void UE::PhysicsControl::CreateAdditionalSets(const FPhysicsControlSetUpdates & AdditionalSets,const TSet<FName> & BodyModifierNames,const TSet<FName> & ControlNames,FPhysicsControlNameRecords & NameRecords)
```

[Разбор связанной реализации](symbols-0084.md#sym-83103)

Комментарий исходника

```
Adds the specified additional sets to the supplied Name Records structure.
```

<a id="sym-83538"></a>

## UE::PhysicsControl::CreateAdditionalSets

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlOperatorNameGeneration.h, строка 64 · prototype

```
void UE::PhysicsControl::CreateAdditionalSets(const FPhysicsControlSetUpdates & AdditionalSets,const TMap<FName,FRigidBodyModifierRecord> & BodyModifierRecords,const TMap<FName,FRigidBodyControlRecord> & Controls,FPhysicsControlNameRecords & NameRecords)
```

[Разбор связанной реализации](symbols-0084.md#sym-83104)

Комментарий исходника

```
Adds the specified additional sets to the supplied Name Records structure.
```

<a id="sym-83539"></a>

## UE::PhysicsControl::CreateAdditionalSets

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlOperatorNameGeneration.h, строка 71 · prototype

```
void UE::PhysicsControl::CreateAdditionalSets(const FPhysicsControlSetUpdates & AdditionalSets,const TMap<FName,FPhysicsBodyModifierRecord> & BodyModifierRecords,const TMap<FName,FPhysicsControlRecord> & Controls,FPhysicsControlNameRecords & NameRecords)
```

[Разбор связанной реализации](symbols-0084.md#sym-83105)

Комментарий исходника

```
Adds the specified additional sets to the supplied Name Records structure.
```

<a id="sym-83540"></a>

## UE::PhysicsControl::DoesNameExist

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlOperatorNameGeneration.h, строка 79 · function

```
bool UE::PhysicsControl::DoesNameExist(const FName Name,const TArray<FName> & ExistingNames)
```

AST · строки 79–82

```
81 Возвращает ExistingNames.Find(Name) != INDEX_NONE
```

<a id="sym-83541"></a>

## UE::PhysicsControl::DoesNameExist

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlOperatorNameGeneration.h, строка 87 · function

```
bool UE::PhysicsControl::DoesNameExist(const FName Name,const TMap<FName,T> & ExistingNames)
```

AST · строки 87–90

```
89 Возвращает ExistingNames.Find(Name) != nullptr
```

<a id="sym-83542"></a>

## UE::PhysicsControl::DoesNameExist

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlOperatorNameGeneration.h, строка 94 · function

```
bool UE::PhysicsControl::DoesNameExist(const FName Name,const TSet<FName> & ExistingNames)
```

AST · строки 94–97

```
96 Возвращает ExistingNames.Find(Name) != nullptr
```

<a id="sym-83543"></a>

## UE::PhysicsControl::GetUniqueName

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlOperatorNameGeneration.h, строка 106 · function

```
FName UE::PhysicsControl::GetUniqueName(const FString & OriginalName,const CollectionType & ExistingNames,const int32 MaxNameIndex)
```

AST · строки 106–136

```
108 Если (!OriginalName.IsEmpty())
110   Объявляет — const FName Name(OriginalName);
111   Если (!DoesNameExist(Name, ExistingNames))
113     Возвращает Name
120 Цикл — for (int32 Index = 2; Index < MaxNameIndex; ++Index)
122   Объявляет — FString NameStr = OriginalName.IsEmpty() ? FString::Format(TEXT("Unnamed_{0}"), { Index }) : FString::Format(TEXT("{0}_{1}"), { OriginalName, Index });
125   Объявляет — const FName Name(NameStr);
126   Если (!DoesNameExist(Name, ExistingNames))
128     Возвращает Name
131 Вызывает UE_LOGF(LogPhysicsControl, Warning, "Unable to find a suitable Control/Modifier name for %ls - the limit of (%d) has been exceeded", *OriginalName, MaxNameIndex)
135 Возвращает NAME_None
```

<a id="sym-83544"></a>

## UE::PhysicsControl::GetUniqueBodyModifierName

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlOperatorNameGeneration.h, строка 140 · function

```
FName UE::PhysicsControl::GetUniqueBodyModifierName(const FName BodyName,const CollectionType & ExistingNames,const FString & NamePrefix)
```

AST · строки 140–153

```
142 Объявляет — FString Name = NamePrefix;
143 Если (!BodyName.IsNone())
145   Обновляет Name операцией += с BodyName.ToString()
147 Иначе
149   Обновляет Name операцией += с TEXT("Body")
152 Возвращает GetUniqueName(Name, ExistingNames, MaxNumControlsOrModifiersPerName)
```

<a id="sym-83545"></a>

## UE::PhysicsControl::GetUniqueBodyModifierName

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlOperatorNameGeneration.h, строка 157 · function

```
FName UE::PhysicsControl::GetUniqueBodyModifierName(const UPrimitiveComponent * Component,const FName BoneName,const CollectionType & ExistingNames,const FString & NamePrefix)
```

AST · строки 157–177

```
161 Если (!BoneName.IsNone())
163   Возвращает GetUniqueBodyModifierName(BoneName, ExistingNames, NamePrefix)
166 Объявляет — FString Name = NamePrefix;
167 Если (Component)
169   Обновляет Name операцией += с Component->GetName()
171 Иначе
173   Обновляет Name операцией += с TEXT("Body")
176 Возвращает GetUniqueName(Name, ExistingNames, MaxNumControlsOrModifiersPerName)
```

<a id="sym-83546"></a>

## UE::PhysicsControl::GetUniqueControlName

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlOperatorNameGeneration.h, строка 181 · function

```
FName UE::PhysicsControl::GetUniqueControlName(const FName ParentName,const FName ChildName,const CollectionType & ExistingNames,const FString & NamePrefix)
```

AST · строки 181–207

```
184 Объявляет — FString Name;
185 Если (!ParentName.IsNone())
187   Записывает в Name значение ParentName.ToString()
190 Если (!ChildName.IsNone())
192   Если (!Name.IsEmpty())
194     Обновляет Name операцией += с TEXT("_")
196   Обновляет Name операцией += с ChildName.ToString()
199 Если (Name.IsEmpty())
201   Записывает в Name значение TEXT("Control")
204 Записывает в Name значение NamePrefix + Name
206 Возвращает GetUniqueName(Name, ExistingNames, MaxNumControlsOrModifiersPerName)
```

<a id="sym-83547"></a>

## UE::PhysicsControl::GetUniqueControlName

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlOperatorNameGeneration.h, строка 211 · function

```
FName UE::PhysicsControl::GetUniqueControlName(const UPrimitiveComponent * ParentComponent,const FName ParentBoneName,const UPrimitiveComponent * ChildComponent,const FName ChildBoneName,const CollectionType & ExistingNames,const FString & NamePrefix)
```

AST · строки 211–245

```
217 Если (!ParentBoneName.IsNone() || !ChildBoneName.IsNone())
219   Возвращает GetUniqueControlName(ParentBoneName, ChildBoneName, ExistingNames, NamePrefix)
222 Объявляет — FString Name;
223 Если (ParentComponent)
225   Записывает в Name значение ParentComponent->GetName()
228 Если (ChildComponent)
230   Если (!Name.IsEmpty())
232     Обновляет Name операцией += с TEXT("_")
234   Обновляет Name операцией += с ChildComponent->GetName()
237 Если (Name.IsEmpty())
239   Записывает в Name значение TEXT("Control")
242 Записывает в Name значение NamePrefix + Name
244 Возвращает GetUniqueName(Name, ExistingNames, MaxNumControlsOrModifiersPerName)
```

<a id="sym-83548"></a>

## UE::PhysicsControl::DetectTeleport

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlPoseData.h, строка 14 · prototype

```
bool UE::PhysicsControl::DetectTeleport(const FVector & OldPosition,const FQuat & OldOrientation,const FVector & NewPosition,const FQuat & NewOrientation,float DistanceThreshold,float RotationThreshold)
```

[Разбор связанной реализации](symbols-0084.md#sym-83106)

Комментарий исходника

```
@return true if the difference between the old and new TMs exceeds the teleport
translation/rotation thresholds
```

<a id="sym-83549"></a>

## UE::PhysicsControl::DetectTeleport

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlPoseData.h, строка 21 · prototype

```
bool UE::PhysicsControl::DetectTeleport(const FTransform & OldTM,const FTransform & NewTM,float DistanceThreshold,float RotationThreshold)
```

[Разбор связанной реализации](symbols-0084.md#sym-83107)

Комментарий исходника

```
@return true if the difference between the old and new TMs exceeds the teleport
translation/rotation thresholds
```

<a id="sym-83550"></a>

## UE::PhysicsControl::FPosQuat::FPosQuat

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlPoseData.h, строка 28 · function

```
UE::PhysicsControl::FPosQuat::FPosQuat(const FVector & Pos,const FQuat & Quat)
```

AST · строки 28–28

```
28 Инициализирует — : Translation(Pos), Rotation(Quat)
28 Пустое тело функции.
```

<a id="sym-83551"></a>

## UE::PhysicsControl::FPosQuat::FPosQuat

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlPoseData.h, строка 29 · function

```
UE::PhysicsControl::FPosQuat::FPosQuat(const FQuat & Quat,const FVector & Pos)
```

AST · строки 29–29

```
29 Инициализирует — : Translation(Pos), Rotation(Quat)
29 Пустое тело функции.
```

<a id="sym-83552"></a>

## UE::PhysicsControl::FPosQuat::FPosQuat

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlPoseData.h, строка 30 · function

```
UE::PhysicsControl::FPosQuat::FPosQuat(const FRotator & Rotator,const FVector & Pos)
```

AST · строки 30–30

```
30 Инициализирует — : Translation(Pos), Rotation(Rotator)
30 Пустое тело функции.
```

<a id="sym-83553"></a>

## UE::PhysicsControl::FPosQuat::FPosQuat

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlPoseData.h, строка 31 · function

```
UE::PhysicsControl::FPosQuat::FPosQuat()
```

AST · строки 31–31

```
31 Инициализирует — : Translation(EForceInit::ForceInitToZero), Rotation(EForceInit::ForceInit)
31 Пустое тело функции.
```

<a id="sym-83554"></a>

## UE::PhysicsControl::FPosQuat::FPosQuat

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlPoseData.h, строка 32 · function

```
UE::PhysicsControl::FPosQuat::FPosQuat(const FTransform & TM)
```

AST · строки 32–32

```
32 Инициализирует — : Translation(TM.GetTranslation()), Rotation(TM.GetRotation())
32 Пустое тело функции.
```

<a id="sym-83555"></a>

## UE::PhysicsControl::FPosQuat::FPosQuat

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlPoseData.h, строка 33 · function

```
UE::PhysicsControl::FPosQuat::FPosQuat(ENoInit)
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-83556"></a>

## UE::PhysicsControl::FPosQuat::GetTranslation

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlPoseData.h, строка 35 · function

```
FVector UE::PhysicsControl::FPosQuat::GetTranslation() const
```

AST · строки 35–35

```
35 Возвращает Translation
```

<a id="sym-83557"></a>

## UE::PhysicsControl::FPosQuat::GetRotation

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlPoseData.h, строка 36 · function

```
FQuat UE::PhysicsControl::FPosQuat::GetRotation() const
```

AST · строки 36–36

```
36 Возвращает Rotation
```

<a id="sym-83558"></a>

## UE::PhysicsControl::FPosQuat::SetTranslation

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlPoseData.h, строка 38 · function

```
void UE::PhysicsControl::FPosQuat::SetTranslation(const FVector & T)
```

Выполняет присваивание Translation из T. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 38–38

```
38 Записывает в Translation значение T
```

<a id="sym-83559"></a>

## UE::PhysicsControl::FPosQuat::SetRotation

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlPoseData.h, строка 39 · function

```
void UE::PhysicsControl::FPosQuat::SetRotation(const FQuat & Q)
```

Выполняет присваивание Rotation из Q. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 39–39

```
39 Записывает в Rotation значение Q
```

<a id="sym-83560"></a>

## UE::PhysicsControl::FPosQuat::ToTransform

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlPoseData.h, строка 41 · function

```
FTransform UE::PhysicsControl::FPosQuat::ToTransform() const
```

Возвращает результат FTransform с аргументами Rotation, Translation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает FTransform(Rotation, Translation)
```

<a id="sym-83561"></a>

## UE::PhysicsControl::FPosQuat::operator *

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlPoseData.h, строка 48 · function

```
FPosQuat UE::PhysicsControl::FPosQuat::operator *(const FPosQuat & Other) const
```

AST · строки 48–53

```
50 Объявляет — FQuat OutRotation = Rotation * Other.Rotation;
51 Объявляет — FVector OutTranslation = (Rotation * Other.Translation) + Translation;
52 Возвращает FPosQuat(OutTranslation, OutRotation)
```

<a id="sym-83562"></a>

## UE::PhysicsControl::FPosQuat::operator *

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlPoseData.h, строка 55 · function

```
FVector UE::PhysicsControl::FPosQuat::operator *(const FVector & Position) const
```

AST · строки 55–58

```
57 Возвращает Translation + Rotation * Position
```

<a id="sym-83563"></a>

## UE::PhysicsControl::FPosQuat::Inverse

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlPoseData.h, строка 60 · function

```
FPosQuat UE::PhysicsControl::FPosQuat::Inverse() const
```

AST · строки 60–64

```
62 Объявляет — const FQuat OutRotation = Rotation.Inverse();
63 Возвращает FPosQuat(OutRotation * -Translation, OutRotation)
```

<a id="sym-83564"></a>

## UE::PhysicsControl::FPosQuat::ContainsNaN

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlPoseData.h, строка 66 · function

```
bool UE::PhysicsControl::FPosQuat::ContainsNaN() const
```

AST · строки 66–69

```
68 Возвращает Translation.ContainsNaN() || Rotation.ContainsNaN()
```

<a id="sym-83565"></a>

## UE::PhysicsControl::FBoneData::FBoneData

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlPoseData.h, строка 78 · function

```
UE::PhysicsControl::FBoneData::FBoneData()
```

AST · строки 78–78

```
78 Пустое тело функции.
```

<a id="sym-83566"></a>

## UE::PhysicsControl::FBoneData::FBoneData

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlPoseData.h, строка 79 · function

```
UE::PhysicsControl::FBoneData::FBoneData(const FPosQuat & InCurrentTM,const FPosQuat & InPreviousTM)
```

AST · строки 79–80

```
80 Инициализирует — : CurrentTM(InCurrentTM), PreviousTM(InPreviousTM)
80 Пустое тело функции.
```

<a id="sym-83567"></a>

## UE::PhysicsControl::FBoneData::CalculateLinearVelocity

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlPoseData.h, строка 82 · prototype

```
FVector UE::PhysicsControl::FBoneData::CalculateLinearVelocity(float Dt) const
```

[Разбор связанной реализации](symbols-0084.md#sym-83109)

<a id="sym-83568"></a>

## UE::PhysicsControl::FBoneData::CalculateAngularVelocity

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlPoseData.h, строка 83 · prototype

```
FVector UE::PhysicsControl::FBoneData::CalculateAngularVelocity(float Dt) const
```

[Разбор связанной реализации](symbols-0084.md#sym-83110)

<a id="sym-83569"></a>

## UE::PhysicsControl::FPhysicsControlPoseData::FPhysicsControlPoseData

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlPoseData.h, строка 94 · function

```
UE::PhysicsControl::FPhysicsControlPoseData::FPhysicsControlPoseData()
```

AST · строки 94–94

```
94 Инициализирует — : ReferenceCount(0), bHasJustTeleported(true), DeltaTime(0)
94 Пустое тело функции.
```

<a id="sym-83570"></a>

## UE::PhysicsControl::FPhysicsControlPoseData::Update

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlPoseData.h, строка 97 · prototype

```
void UE::PhysicsControl::FPhysicsControlPoseData::Update(USkeletalMeshComponent * SkeletalMesh,const float Dt,const float TeleportDistanceThreshold,const float TeleportRotationThreshold)
```

[Разбор связанной реализации](symbols-0084.md#sym-83108)

<a id="sym-83571"></a>

## UE::PhysicsControl::FPhysicsControlPoseData::Reset

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlPoseData.h, строка 102 · function

```
void UE::PhysicsControl::FPhysicsControlPoseData::Reset()
```

AST · строки 102–102

```
102 Вызывает BoneDatas.Empty()
102 Записывает в bHasJustTeleported значение true
```

<a id="sym-83572"></a>

## UE::PhysicsControl::FPhysicsControlPoseData::GetBoneData

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlPoseData.h, строка 104 · function

```
const FBoneData & UE::PhysicsControl::FPhysicsControlPoseData::GetBoneData(int32 Index) const
```

Возвращает результат индексирования BoneDatas значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа BoneDatas.

Границы Ctags · строки 104–104

```
104 Возвращает BoneDatas[Index]
```

<a id="sym-83573"></a>

## UE::PhysicsControl::FPhysicsControlPoseData::GetCurrentTM

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlPoseData.h, строка 105 · function

```
FPosQuat UE::PhysicsControl::FPhysicsControlPoseData::GetCurrentTM(int32 Index) const
```

AST · строки 105–105

```
105 Возвращает BoneDatas[Index].CurrentTM
```

<a id="sym-83574"></a>

## UE::PhysicsControl::FPhysicsControlPoseData::GetPreviousTM

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlPoseData.h, строка 106 · function

```
FPosQuat UE::PhysicsControl::FPhysicsControlPoseData::GetPreviousTM(int32 Index) const
```

AST · строки 106–106

```
106 Возвращает BoneDatas[Index].PreviousTM
```

<a id="sym-83575"></a>

## UE::PhysicsControl::FPhysicsControlPoseData::IsValidIndex

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlPoseData.h, строка 108 · function

```
bool UE::PhysicsControl::FPhysicsControlPoseData::IsValidIndex(const int32 Index) const
```

Возвращает результат BoneDatas.IsValidIndex с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–108

```
108 Возвращает BoneDatas.IsValidIndex(Index)
```

<a id="sym-83576"></a>

## UE::PhysicsControl::FPhysicsControlPoseData::IsEmpty

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlPoseData.h, строка 109 · function

```
bool UE::PhysicsControl::FPhysicsControlPoseData::IsEmpty() const
```

Возвращает результат BoneDatas.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–109

```
109 Возвращает BoneDatas.IsEmpty()
```

<a id="sym-83577"></a>

## FPhysicsControlRecord::FPhysicsControlRecord

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlRecord.h, строка 18 · function

```
FPhysicsControlRecord::FPhysicsControlRecord(const FPhysicsControl & InControl,const FPhysicsControlTarget & InControlTarget,UPrimitiveComponent * InParentComponent,UPrimitiveComponent * InChildComponent)
```

AST · строки 18–27

```
23 Инициализирует — : PhysicsControl(InControl) , ControlTarget(InControlTarget) , ParentComponent(InParentComponent) , ChildComponent(InChildComponent)
27 Пустое тело функции.
```

<a id="sym-83578"></a>

## FPhysicsControlRecord::ResetConstraint

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlRecord.h, строка 30 · prototype

```
void FPhysicsControlRecord::ResetConstraint()
```

[Разбор связанной реализации](symbols-0084.md#sym-83111)

Комментарий исходника

```
Removes any constraint and resets the state
```

<a id="sym-83579"></a>

## FPhysicsControlRecord::GetControlPoint

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlRecord.h, строка 33 · prototype

```
FVector FPhysicsControlRecord::GetControlPoint() const
```

[Разбор связанной реализации](symbols-0084.md#sym-83112)

Комментарий исходника

```
Returns the control point, which may be custom or automatic (centre of mass)
```

<a id="sym-83580"></a>

## FPhysicsControlRecord::InitConstraint

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlRecord.h, строка 37 · prototype

```
bool FPhysicsControlRecord::InitConstraint(UObject * ConstraintDebugOwner,FName ControlName,bool bWarnAboutInvalidNames)
```

[Разбор связанной реализации](symbols-0084.md#sym-83113)

Комментарий исходника

```
Creates the constraint if necessary and stores it. Then initializes the constraint with the
bodies.
```

<a id="sym-83581"></a>

## FPhysicsControlRecord::UpdateConstraintControlPoint

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlRecord.h, строка 40 · prototype

```
void FPhysicsControlRecord::UpdateConstraintControlPoint()
```

[Разбор связанной реализации](symbols-0084.md#sym-83115)

Комментарий исходника

```
Ensures the constraint frame matches the control point in the record.
```

<a id="sym-83582"></a>

## FPhysicsControlRecord::ResetControlPoint

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlRecord.h, строка 43 · prototype

```
void FPhysicsControlRecord::ResetControlPoint()
```

[Разбор связанной реализации](symbols-0084.md#sym-83116)

Комментарий исходника

```
Sets the control point to the center of mass of the child mesh (or to zero if that fails).
```

<a id="sym-83583"></a>

## FPhysicsControlRecord::RefreshJointConstraintIndex

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlRecord.h, строка 48 · prototype

```
bool FPhysicsControlRecord::RefreshJointConstraintIndex(USkeletalMeshComponent * ChildSKM,UPhysicsAsset * PhysAsset)
```

[Разбор связанной реализации](symbols-0084.md#sym-83114)

Комментарий исходника

```
Ensures JointConstraintIndex is valid for PhysAsset. If the physics asset has changed
since InitConstraint ran, re-resolves the index . Returns true if
JointConstraintIndex is valid (not INDEX_NONE). ChildSKM must be non-null.
```

<a id="sym-83584"></a>

## FPhysicsBodyModifierRecord::FPhysicsBodyModifierRecord

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlRecord.h, строка 98 · function

```
FPhysicsBodyModifierRecord::FPhysicsBodyModifierRecord(TWeakObjectPtr<UPrimitiveComponent> InComponent,const FName & InBoneName,FPhysicsControlModifierData InBodyModifierData)
```

AST · строки 98–105

```
102 Инициализирует — : Component(InComponent) , BodyModifier(InBoneName, InBodyModifierData) , bResetToCachedTarget(false)
105 Пустое тело функции.
```

<a id="sym-83585"></a>

## FModifiedSkeletalMeshData::FModifiedSkeletalMeshData

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/PhysicsControlRecord.h, строка 126 · function

```
FModifiedSkeletalMeshData::FModifiedSkeletalMeshData()
```

AST · строки 126–126

```
126 Инициализирует — : ReferenceCount(0)
126 Пустое тело функции.
```

<a id="sym-83586"></a>

## FRigidBodyControlTarget::FRigidBodyControlTarget

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/RigidBodyControlData.h, строка 25 · function

```
FRigidBodyControlTarget::FRigidBodyControlTarget()
```

AST · строки 25–29

```
26 Инициализирует — : TargetPosition(ForceInitToZero) , TargetOrientation(ForceInitToZero)
28 Пустое тело функции.
```

<a id="sym-83587"></a>

## FRigidBodyKinematicTarget::FRigidBodyKinematicTarget

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/RigidBodyControlData.h, строка 57 · function

```
FRigidBodyKinematicTarget::FRigidBodyKinematicTarget()
```

AST · строки 57–61

```
58 Инициализирует — : TargetPosition(ForceInitToZero) , TargetOrientation(ForceInitToZero)
60 Пустое тело функции.
```

<a id="sym-83588"></a>

## FRigidBodyControlRecord::FRigidBodyControlRecord

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/RigidBodyControlData.h, строка 99 · prototype

```
FRigidBodyControlRecord::FRigidBodyControlRecord(const FPhysicsControl & InControl,ImmediatePhysics::FJointHandle * InJointHandle)
```

[Разбор связанной реализации](symbols-0084.md#sym-83117)

<a id="sym-83589"></a>

## FRigidBodyControlRecord::ResetCurrent

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/RigidBodyControlData.h, строка 101 · prototype

```
void FRigidBodyControlRecord::ResetCurrent(bool bResetTarget)
```

[Разбор связанной реализации](symbols-0084.md#sym-83118)

<a id="sym-83590"></a>

## FRigidBodyControlRecord::IsEnabled

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/RigidBodyControlData.h, строка 104 · function

```
bool FRigidBodyControlRecord::IsEnabled() const
```

AST · строки 104–104

```
104 Возвращает ControlData.bEnabled
```

<a id="sym-83591"></a>

## FRigidBodyControlRecord::GetControlPoint

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/RigidBodyControlData.h, строка 107 · prototype

```
FVector FRigidBodyControlRecord::GetControlPoint(const ImmediatePhysics::FActorHandle * ChildActorHandle) const
```

[Разбор связанной реализации](symbols-0084.md#sym-83119)

Комментарий исходника

```
Returns the control point, which may be custom or automatic (centre of mass)
```

<a id="sym-83592"></a>

## FRigidBodyModifierRecord::FRigidBodyModifierRecord

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/RigidBodyControlData.h, строка 147 · prototype

```
FRigidBodyModifierRecord::FRigidBodyModifierRecord(const FPhysicsBodyModifier & InModifier,ImmediatePhysics::FActorHandle * InActorHandle)
```

[Разбор связанной реализации](symbols-0084.md#sym-83120)

<a id="sym-83593"></a>

## FRigidBodyModifierRecord::ResetCurrent

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/RigidBodyControlData.h, строка 149 · prototype

```
void FRigidBodyModifierRecord::ResetCurrent()
```

[Разбор связанной реализации](symbols-0084.md#sym-83121)

<a id="sym-83594"></a>

## UE::PhysicsControl::FOutputBoneData::FOutputBoneData

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/RigidBodyPoseData.h, строка 20 · function

```
UE::PhysicsControl::FOutputBoneData::FOutputBoneData()
```

AST · строки 20–23

```
21 Инициализирует — : CompactPoseBoneIndex(INDEX_NONE), CompactPoseParentBoneIndex(INDEX_NONE) , BodyIndex(0), ParentBodyIndex(0)
23 Пустое тело функции.
```

<a id="sym-83595"></a>

## UE::PhysicsControl::FRigidBodyPoseData::FRigidBodyPoseData

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/RigidBodyPoseData.h, строка 38 · function

```
UE::PhysicsControl::FRigidBodyPoseData::FRigidBodyPoseData()
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-83596"></a>

## UE::PhysicsControl::FRigidBodyPoseData::Update

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/RigidBodyPoseData.h, строка 41 · prototype

```
void UE::PhysicsControl::FRigidBodyPoseData::Update(FComponentSpacePoseContext & ComponentSpacePoseContext,const TArray<FOutputBoneData> & OutputBoneData,const ESimulationSpace SimulationSpace,const FBoneReference & BaseBoneRef,const FGraphTraversalCounter & InUpdateCounter)
```

[Разбор связанной реализации](symbols-0084.md#sym-83122)

<a id="sym-83597"></a>

## UE::PhysicsControl::FRigidBodyPoseData::GetTM

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/RigidBodyPoseData.h, строка 48 · function

```
UE::PhysicsControl::FPosQuat UE::PhysicsControl::FRigidBodyPoseData::GetTM(int32 Index) const
```

AST · строки 48–49

```
49 Вызывает check(IsValidIndex(Index))
49 Вызывает check(!BoneTMs[Index].ContainsNaN())
49 Возвращает BoneTMs[Index]
```

<a id="sym-83598"></a>

## UE::PhysicsControl::FRigidBodyPoseData::IsValidIndex

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/RigidBodyPoseData.h, строка 50 · function

```
bool UE::PhysicsControl::FRigidBodyPoseData::IsValidIndex(const int32 Index) const
```

Возвращает результат BoneTMs.IsValidIndex с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает BoneTMs.IsValidIndex(Index)
```

<a id="sym-83599"></a>

## UE::PhysicsControl::FRigidBodyPoseData::IsEmpty

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/RigidBodyPoseData.h, строка 51 · function

```
bool UE::PhysicsControl::FRigidBodyPoseData::IsEmpty() const
```

Возвращает результат BoneTMs.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает BoneTMs.IsEmpty()
```

<a id="sym-83600"></a>

## UE::PhysicsControl::FRigidBodyPoseData::SetSize

Plugins/Animation/PhysicsControl/Source/PhysicsControl/Public/RigidBodyPoseData.h, строка 53 · function

```
void UE::PhysicsControl::FRigidBodyPoseData::SetSize(const int32 NumBones)
```

Передаёт управление BoneTMs.SetNum с аргументами NumBones. Сам вызов записан как отдельная инструкция.

AST · строки 53–53

```
53 Вызывает BoneTMs.SetNum(NumBones)
```

<a id="sym-83601"></a>

## UAssetDefinition_PhysicsControlAsset::OpenAssets

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/AssetDefinition_PhysicsControlAsset.cpp, строка 9 · function

```
EAssetCommandResult UAssetDefinition_PhysicsControlAsset::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 9–20

```
11 Объявляет — const EToolkitMode::Type Mode = OpenArgs.ToolkitHost.IsValid() ? EToolkitMode::WorldCentric : EToolkitMode::Standalone;
14 Перебор — for (UPhysicsControlAsset* PhysicsControlAsset : OpenArgs.LoadObjects<UPhysicsControlAsset>())
16   Объявляет — const TSharedRef<FPhysicsControlAssetEditor> NewEditor(new FPhysicsControlAssetEditor());
17   Вызывает NewEditor->InitAssetEditor(Mode, OpenArgs.ToolkitHost, PhysicsControlAsset)
19 Возвращает EAssetCommandResult::Handled
```

<a id="sym-83602"></a>

## UAssetDefinition_PhysicsControlAsset::GetAssetDisplayName

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/AssetDefinition_PhysicsControlAsset.h, строка 14 · function

```
FText UAssetDefinition_PhysicsControlAsset::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "AssetDefinition_PhysicsControlAsset", "Physics Control Asset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает NSLOCTEXT("AssetDefinition", "AssetDefinition_PhysicsControlAsset", "Physics Control Asset")
```

<a id="sym-83603"></a>

## UAssetDefinition_PhysicsControlAsset::GetAssetColor

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/AssetDefinition_PhysicsControlAsset.h, строка 19 · function

```
FLinearColor UAssetDefinition_PhysicsControlAsset::GetAssetColor() const
```

Возвращает результат FColor с аргументами 255, 192, 128. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает FColor(255, 192, 128)
```

<a id="sym-83604"></a>

## UAssetDefinition_PhysicsControlAsset::GetAssetClass

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/AssetDefinition_PhysicsControlAsset.h, строка 24 · function

```
TSoftClassPtr<UObject> UAssetDefinition_PhysicsControlAsset::GetAssetClass() const
```

Возвращает результат UPhysicsControlAsset::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает UPhysicsControlAsset::StaticClass()
```

<a id="sym-83605"></a>

## UAssetDefinition_PhysicsControlAsset::GetAssetCategories

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/AssetDefinition_PhysicsControlAsset.h, строка 29 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_PhysicsControlAsset::GetAssetCategories() const
```

AST · строки 29–36

```
31 Объявляет — static const TArray<FAssetCategoryPath> Categories = { FAssetCategoryPath(EAssetCategoryPaths::Physics, NSLOCTEXT("AssetDefinition", "AssetDefinition_PhysicsControlAssetSubMenu", "Physical Material"), ECategoryMenuType::Section) };
35 Возвращает Categories
```

<a id="sym-83606"></a>

## UAssetDefinition_PhysicsControlAsset::OpenAssets

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/AssetDefinition_PhysicsControlAsset.h, строка 38 · prototype

```
EAssetCommandResult UAssetDefinition_PhysicsControlAsset::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0084.md#sym-83601)

<a id="sym-83607"></a>

## MatchSearchText

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/OperatorViewer/OperatorTreeElements.cpp, строка 29 · function

```
bool MatchSearchText(const FString & TextToSearch,const TArray<TArray<FString>> & StructuredSearchCriteria)
```

AST · строки 29–47

```
31 Перебор — for (const TArray<FString>& AndCriteria : StructuredSearchCriteria)
33   Объявляет — bool bMatchFound = true;
35   Перебор — for (const FString& Token : AndCriteria)
37     Обновляет bMatchFound операцией &= с TextToSearch.Contains(Token)
40   Если (bMatchFound)
42     Возвращает true
46 Возвращает false
```

<a id="sym-83608"></a>

## OperatorTreeItem::OnDoubleClick

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/OperatorViewer/OperatorTreeElements.cpp, строка 50 · function

```
FReply OperatorTreeItem::OnDoubleClick()
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает FReply::Unhandled()
```

<a id="sym-83609"></a>

## OperatorTreeControlItem::Name

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/OperatorViewer/OperatorTreeElements.cpp, строка 58 · function

```
FText OperatorTreeControlItem::Name() const
```

Возвращает результат FText::FromName с аргументами NameAndTags.Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает FText::FromName(NameAndTags.Key)
```

<a id="sym-83610"></a>

## OperatorTreeControlItem::Description

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/OperatorViewer/OperatorTreeElements.cpp, строка 63 · function

```
FText OperatorTreeControlItem::Description() const
```

AST · строки 63–82

```
65 Объявляет — FString DescriptionStr;
67 Обновляет DescriptionStr операцией += с OperatorTypeName().ToString()
68 Обновляет DescriptionStr операцией += с FString(" ")
69 Обновляет DescriptionStr операцией += с NameAndTags.Key.ToString()
71 Перебор — for (const FName TagName : NameAndTags.Value)
73   Если (!HiddenTags.Contains(TagName))
75     Обновляет DescriptionStr операцией += с " " + TagName.ToString()
79 Вызывает DescriptionStr.TrimEndInline()
81 Возвращает FText::FromString(DescriptionStr)
```

<a id="sym-83611"></a>

## OperatorTreeControlItem::OperatorTypeName

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/OperatorViewer/OperatorTreeElements.cpp, строка 84 · function

```
FName OperatorTreeControlItem::OperatorTypeName() const
```

AST · строки 84–97

```
86 Если (HasTag(OperatorTagControl))
88   Возвращает OperatorTagControl
91 Если (HasTag(OperatorTagModifier))
93   Возвращает OperatorTagModifier
96 Возвращает NAME_None
```

<a id="sym-83612"></a>

## OperatorTreeControlItem::GenerateRow

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/OperatorViewer/OperatorTreeElements.cpp, строка 99 · function

```
TSharedRef<ITableRow> OperatorTreeControlItem::GenerateRow(const TSharedRef<STableViewBase> & OwnerTable) const
```

AST · строки 99–177

```
101 Объявляет — TSharedPtr<SHorizontalBox> HorizontalBox = SNew(SHorizontalBox);
105 Объявляет — FText OperatorTypeLabel;
106 Объявляет — FLinearColor OperatorTypeColor;
108 Если (HasTag(OperatorTagControl))
110   Записывает в OperatorTypeLabel значение LOCTEXT("Control", "Control")
111   Записывает в OperatorTypeColor значение FLinearColor::Yellow
114 Если (HasTag(OperatorTagModifier))
116   Записывает в OperatorTypeLabel значение LOCTEXT("Modifier", "Modifier")
117   Записывает в OperatorTypeColor значение FLinearColor::Red
120 Операция — HorizontalBox->AddSlot() .HAlign(HorizontalAlignment) .Padding(HorizontalPadding, VerticalPadding) .AutoWidth() [ SNew(STextBlock) .Text(OperatorTypeLabel) .ColorAndOpacity(OperatorTypeColor) ]
133 Операция — HorizontalBox->AddSlot() .HAlign(HorizontalAlignment) .VAlign(VerticalAlignment) .Padding(HorizontalPadding, VerticalPadding) .FillWidth(0.4) [ SNew(STextBlock) .Text(FText::FromName(NameAndTags.Key)) ]
146 Объявляет — TSharedPtr<SWrapBox> TagBox = SNew(SWrapBox) .UseAllottedSize(true) .InnerSlotPadding(FVector2D(4, 4));
150 Перебор — for (const FName TagName : NameAndTags.Value)
152   Если (!HiddenTags.Contains(TagName))
154     Операция — TagBox->AddSlot() [ SNew(STextBlock) .Text(FText::FromName(TagName)) .ColorAndOpacity(FLinearColor::White) ]
163 Вызывает TagBox->SetVisibility(EVisibility::Visible)
165 Операция — HorizontalBox->AddSlot() .HAlign(HAlign_Fill) .Padding(HorizontalPadding, VerticalPadding) [ TagBox.ToSharedRef() ]
173 Возвращает SNew(STableRow<TSharedPtr<OperatorTreeItem>>, OwnerTable) [ HorizontalBox.ToSharedRef() ]
```

<a id="sym-83613"></a>

## OperatorTreeControlItem::MatchesFilterText

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/OperatorViewer/OperatorTreeElements.cpp, строка 179 · function

```
bool OperatorTreeControlItem::MatchesFilterText(const TArray<TArray<FString>> & FilterStructuredCriteria) const
```

AST · строки 179–194

```
181 Если (FilterStructuredCriteria.IsEmpty())
183   Возвращает true
186 Объявляет — FString TextToSearch = NameAndTags.Key.ToString();
188 Перебор — for (const FName Tag : NameAndTags.Value)
190   Обновляет TextToSearch операцией += с Tag.ToString()
193 Возвращает MatchSearchText(TextToSearch, FilterStructuredCriteria)
```

<a id="sym-83614"></a>

## OperatorTreeControlItem::HasTag

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/OperatorViewer/OperatorTreeElements.cpp, строка 196 · function

```
bool OperatorTreeControlItem::HasTag(const FName Tag) const
```

Возвращает результат NameAndTags.Value.Contains с аргументами Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–199

```
198 Возвращает NameAndTags.Value.Contains(Tag)
```

<a id="sym-83615"></a>

## OperatorTreeNodeItem::OperatorTreeNodeItem

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/OperatorViewer/OperatorTreeElements.cpp, строка 202 · function

```
OperatorTreeNodeItem::OperatorTreeNodeItem(const UEdGraphNode * InNode,const FName & InName,const FString & InBlueprintName)
```

AST · строки 202–207

```
203 Инициализирует — : Node(InNode)
205 Объявляет — const FString Name = Node->GetNodeTitle(ENodeTitleType::FullTitle).ToString() + " [" + InBlueprintName + "]";
206 Записывает в NodeDisplayName значение FText::FromString(Name)
```

<a id="sym-83616"></a>

## OperatorTreeNodeItem::Name

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/OperatorViewer/OperatorTreeElements.cpp, строка 209 · function

```
FText OperatorTreeNodeItem::Name() const
```

AST · строки 209–212

```
211 Возвращает NodeDisplayName
```

<a id="sym-83617"></a>

## OperatorTreeNodeItem::GenerateRow

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/OperatorViewer/OperatorTreeElements.cpp, строка 214 · function

```
TSharedRef<ITableRow> OperatorTreeNodeItem::GenerateRow(const TSharedRef<STableViewBase> & OwnerTable) const
```

AST · строки 214–226

```
216 Возвращает SNew(STableRow<TSharedPtr<OperatorTreeItem>>, OwnerTable) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(STextBlock) .Text(NodeDisplayName) // TODO - update on changes .ColorAndOpacity_Lambda([this]() { return this->ColorAndOpacity(); }) ] ]
```

<a id="sym-83618"></a>

## OperatorTreeNodeItem::GenerateRow::__anon14159f730102

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/OperatorViewer/OperatorTreeElements.cpp, строка 223 · function

```
OperatorTreeNodeItem::GenerateRow::__anon14159f730102()
```

Лямбда AST · строки 223–223

```
223 Захват лямбды — [this]
223 Возвращает this->ColorAndOpacity()
```

<a id="sym-83619"></a>

## OperatorTreeNodeItem::IsSelectedInGraph

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/OperatorViewer/OperatorTreeElements.cpp, строка 228 · function

```
bool OperatorTreeNodeItem::IsSelectedInGraph() const
```

AST · строки 228–231

```
230 Возвращает Node && Node->IsSelected()
```

<a id="sym-83620"></a>

## OperatorTreeNodeItem::ColorAndOpacity

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/OperatorViewer/OperatorTreeElements.cpp, строка 233 · function

```
FSlateColor OperatorTreeNodeItem::ColorAndOpacity() const
```

AST · строки 233–236

```
235 Возвращает IsSelectedInGraph() ? FAppStyle::Get().GetSlateColor("Colors.AccentOrange") : FAppStyle::Get().GetSlateColor("Colors.White")
```

<a id="sym-83621"></a>

## OperatorTreeNodeItem::OnDoubleClick

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/OperatorViewer/OperatorTreeElements.cpp, строка 238 · function

```
FReply OperatorTreeNodeItem::OnDoubleClick()
```

AST · строки 238–250

```
240 Если (UBlueprint* const Blueprint = FBlueprintEditorUtils::FindBlueprintForNode(Node))
242   Если (IBlueprintEditor* BlueprintEditor = static_cast<IBlueprintEditor*>(GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(Blueprint, true)))
244     Вызывает BlueprintEditor->JumpToHyperlink(Node, false)
245     Возвращает FReply::Handled()
249 Возвращает FReply::Unhandled()
```

<a id="sym-83622"></a>

## operator ==

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/OperatorViewer/OperatorTreeElements.cpp, строка 252 · function

```
bool operator ==(const OperatorTreeNodeItem & Lhs,const OperatorTreeNodeItem & Rhs)
```

AST · строки 252–255

```
254 Возвращает Lhs.GraphNode()->GetFName().IsEqual(Rhs.GraphNode()->GetFName())
```

<a id="sym-83623"></a>

## OperatorTreeMessageItem::OperatorTreeMessageItem

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/OperatorViewer/OperatorTreeElements.cpp, строка 258 · function

```
OperatorTreeMessageItem::OperatorTreeMessageItem(const UEdGraphNode * InNode,const MessageType InType,const FText & InText)
```

AST · строки 258–262

```
259 Инициализирует — : Text(InText) , Node(InNode) , Type(InType)
262 Пустое тело функции.
```

<a id="sym-83624"></a>

## OperatorTreeMessageItem::Name

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/OperatorViewer/OperatorTreeElements.cpp, строка 264 · function

```
FText OperatorTreeMessageItem::Name() const
```

AST · строки 264–267

```
266 Возвращает Text
```

<a id="sym-83625"></a>

## OperatorTreeMessageItem::GenerateRow

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/OperatorViewer/OperatorTreeElements.cpp, строка 269 · function

```
TSharedRef<ITableRow> OperatorTreeMessageItem::GenerateRow(const TSharedRef<STableViewBase> & OwnerTable) const
```

AST · строки 269–314

```
271 Объявляет — FText MessageTypeLabel;
272 Объявляет — FLinearColor MessageTypeColor;
274 Если (Type == MessageType::Log)
276   Записывает в MessageTypeLabel значение LOCTEXT("MessageItemLog", "Log")
277   Записывает в MessageTypeColor значение FLinearColor::Gray
280 Если (Type == MessageType::Warning)
282   Записывает в MessageTypeLabel значение LOCTEXT("MessageItemWarning", "Warning")
283   Записывает в MessageTypeColor значение FLinearColor::Yellow
286 Если (Type == MessageType::Error)
288   Записывает в MessageTypeLabel значение LOCTEXT("MessageItemError", "Error")
289   Записывает в MessageTypeColor значение FLinearColor::Red
292 Возвращает SNew(STableRow<TSharedPtr<OperatorTreeItem>>, OwnerTable) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HorizontalAlignment) .Padding(HorizontalPadding, VerticalPadding) .AutoWidth() [ SNew(STextBlock) .Text(MessageTypeLabel) .ColorAndOpacity(MessageTypeColor) ] + SHorizontalBox::Slot() .HAlign(HorizontalAlignment) .Padding(HorizontalPadding, VerticalPadding) .AutoWidth() [ SNew(STextBlock) .Text(Text) .ColorAndOpacity(MessageTypeColor) ] ]
```

<a id="sym-83626"></a>

## IsEqualAfterCast

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/OperatorViewer/OperatorTreeElements.cpp, строка 316 · function

```
bool IsEqualAfterCast(const TSharedPtr<OperatorTreeItem> Lhs,const TSharedPtr<OperatorTreeItem> Rhs)
```

AST · строки 316–322

```
318 Объявляет — TSharedPtr<TDerivedType> LhsDerived = StaticCastSharedPtr<TDerivedType>(Lhs);
319 Объявляет — TSharedPtr<TDerivedType> RhsDerived = StaticCastSharedPtr<TDerivedType>(Rhs);
321 Возвращает LhsDerived && RhsDerived && (*LhsDerived == *RhsDerived)
```

<a id="sym-83627"></a>

## IsEqual

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/OperatorViewer/OperatorTreeElements.cpp, строка 324 · function

```
bool IsEqual(const TSharedPtr<OperatorTreeItem> Lhs,const TSharedPtr<OperatorTreeItem> Rhs)
```

AST · строки 324–347

```
326 Если (Lhs->GetType() == Rhs->GetType())
328   Объявляет — const OperatorTreeItem::OperatorTreeItemType ItemType = Lhs->GetType();
330   Если (ItemType == OperatorTreeControlItem::StaticType())
332     Возвращает IsEqualAfterCast<OperatorTreeControlItem>(Lhs, Rhs)
335   Если (ItemType == OperatorTreeMessageItem::StaticType())
337     Возвращает IsEqualAfterCast<OperatorTreeMessageItem>(Lhs, Rhs)
340   Если (ItemType == OperatorTreeNodeItem::StaticType())
342     Возвращает IsEqualAfterCast<OperatorTreeNodeItem>(Lhs, Rhs)
346 Возвращает false
```

<a id="sym-83628"></a>

## FPhysicsControlOperatorViewer::Startup

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/OperatorViewer/OperatorViewer.cpp, строка 17 · function

```
void FPhysicsControlOperatorViewer::Startup()
```

AST · строки 17–24

```
20 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(PhysicsControlEditorModule_OperatorNamesTabWidget, FOnSpawnTab::CreateRaw(this, &FPhysicsControlOperatorViewer::OnCreateTab)) .SetDisplayName(LOCTEXT("PhysicsAnimationEditor_OperatorNamesTabTitle", "Rigid Body With Control")) .SetMenuType(ETabSpawnerMenuType::Hidden)
```

<a id="sym-83629"></a>

## FPhysicsControlOperatorViewer::Shutdown

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/OperatorViewer/OperatorViewer.cpp, строка 26 · function

```
void FPhysicsControlOperatorViewer::Shutdown()
```

AST · строки 26–29

```
28 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(PhysicsControlEditorModule_OperatorNamesTabWidget)
```

<a id="sym-83630"></a>

## FPhysicsControlOperatorViewer::OpenOperatorNamesTab

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/OperatorViewer/OperatorViewer.cpp, строка 31 · function

```
void FPhysicsControlOperatorViewer::OpenOperatorNamesTab()
```

AST · строки 31–39

```
33 Записывает в OperatorNamesTab значение FGlobalTabmanager::Get()->FindExistingLiveTab(PhysicsControlEditorModule_OperatorNamesTabWidget)
35 Если (!OperatorNamesTab)
37   Записывает в OperatorNamesTab значение FGlobalTabmanager::Get()->TryInvokeTab(PhysicsControlEditorModule_OperatorNamesTabWidget)
```

<a id="sym-83631"></a>

## FPhysicsControlOperatorViewer::CloseOperatorNamesTab

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/OperatorViewer/OperatorViewer.cpp, строка 41 · function

```
void FPhysicsControlOperatorViewer::CloseOperatorNamesTab()
```

AST · строки 41–53

```
43 Если (!OperatorNamesTab)
45   Записывает в OperatorNamesTab значение FGlobalTabmanager::Get()->FindExistingLiveTab(PhysicsControlEditorModule_OperatorNamesTabWidget)
48 Если (OperatorNamesTab)
50   Вызывает OperatorNamesTab->RequestCloseTab()
51   Вызывает OperatorNamesTab.Reset()
```

<a id="sym-83632"></a>

## FPhysicsControlOperatorViewer::ToggleOperatorNamesTab

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/OperatorViewer/OperatorViewer.cpp, строка 55 · function

```
void FPhysicsControlOperatorViewer::ToggleOperatorNamesTab()
```

AST · строки 55–65

```
57 Если (IsOperatorNamesTabOpen())
59   Вызывает CloseOperatorNamesTab()
61 Иначе
63   Вызывает OpenOperatorNamesTab()
```

<a id="sym-83633"></a>

## FPhysicsControlOperatorViewer::IsOperatorNamesTabOpen

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/OperatorViewer/OperatorViewer.cpp, строка 67 · function

```
bool FPhysicsControlOperatorViewer::IsOperatorNamesTabOpen()
```

Возвращает результат OperatorNamesTab.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает OperatorNamesTab.IsValid()
```

<a id="sym-83634"></a>

## FPhysicsControlOperatorViewer::RequestRefresh

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/OperatorViewer/OperatorViewer.cpp, строка 72 · function

```
void FPhysicsControlOperatorViewer::RequestRefresh()
```

AST · строки 72–78

```
74 Если (PersistentTabWidget)
76   Вызывает PersistentTabWidget->RequestRefresh()
```

<a id="sym-83635"></a>

## FPhysicsControlOperatorViewer::OnCreateTab

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/OperatorViewer/OperatorViewer.cpp, строка 80 · function

```
TSharedRef<SDockTab> FPhysicsControlOperatorViewer::OnCreateTab(const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 80–97

```
82 Объявляет — const int TabIndex = 1;
84 Записывает в PersistentTabWidget значение SNew(SOperatorViewerTabWidget, TabIndex)
86 Возвращает SNew(SDockTab) .TabRole(ETabRole::NomadTab) .OnTabClosed_Lambda([this](TSharedRef<class SDockTab> InParentTab) { this->OnTabClosed(InParentTab); }) [ SNew(SBox) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ PersistentTabWidget.ToSharedRef() ] ]
```

<a id="sym-83636"></a>

## FPhysicsControlOperatorViewer::OnCreateTab::__anon480f92d80102

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/OperatorViewer/OperatorViewer.cpp, строка 88 · function

```
FPhysicsControlOperatorViewer::OnCreateTab::__anon480f92d80102(TSharedRef<class SDockTab> InParentTab)
```

Лямбда AST · строки 88–88

```
88 Захват лямбды — [this]
88 Вызывает this->OnTabClosed(InParentTab)
```

<a id="sym-83637"></a>

## FPhysicsControlOperatorViewer::OnTabClosed

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/OperatorViewer/OperatorViewer.cpp, строка 99 · function

```
void FPhysicsControlOperatorViewer::OnTabClosed(TSharedRef<SDockTab> DockTab)
```

AST · строки 99–103

```
101 Вызывает OperatorNamesTab.Reset()
102 Вызывает PersistentTabWidget.Reset()
```

<a id="sym-83638"></a>

## PassesAnyFilters

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/OperatorViewer/SOperatorTreeWidget.cpp, строка 18 · function

```
bool PassesAnyFilters(const TFilterItemType InItem,const TSharedPtr<TFilterCollection<TFilterItemType>> FilterCollection)
```

AST · строки 18–33

```
20 Объявляет — bool bPassesAnyFilter = true;
22 Если (FilterCollection)
24   Записывает в bPassesAnyFilter значение false
26   Цикл — for (int32 FilterIndex = 0, FilterCount = FilterCollection->Num(); !bPassesAnyFilter && (FilterIndex < FilterCount); ++FilterIndex)
28     Записывает в bPassesAnyFilter значение FilterCollection->GetFilterAtIndex(FilterIndex)->PassesFilter(InItem)
32 Возвращает bPassesAnyFilter
```

<a id="sym-83639"></a>

## PassesAllFilters

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/OperatorViewer/SOperatorTreeWidget.cpp, строка 35 · function

```
bool PassesAllFilters(const TFilterItemType InItem,const TSharedPtr<TFilterCollection<TFilterItemType>> FilterCollection)
```

AST · строки 35–38

```
37 Возвращает !FilterCollection || FilterCollection->PassesAllFilters(InItem)
```

<a id="sym-83640"></a>

## BuildStructuredSearchCriteria

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/OperatorViewer/SOperatorTreeWidget.cpp, строка 40 · function

```
TArray<TArray<FString>> BuildStructuredSearchCriteria(const FText & SearchCriteriaText)
```

AST · строки 40–61

```
42 Объявляет — const FString OROperatorChar(TEXT("|"));
43 Объявляет — const FString OROperatorText(TEXT(" OR "));
45 Объявляет — FString SearchCriteriaString = SearchCriteriaText.ToString();
46 Вызывает SearchCriteriaString.ReplaceInline(*OROperatorText, *OROperatorChar)
48 Объявляет — TArray<FString> OrSeparatedCriteria;
49 Вызывает SearchCriteriaString.ParseIntoArray(OrSeparatedCriteria, *OROperatorChar, true)
51 Объявляет — TArray<TArray<FString>> StructuredSearchCriteria;
52 Объявляет — const TCHAR* Delimeters[2] = { TEXT(" "), TEXT("+") };
54 Перебор — for (const FString& CriteriaText : OrSeparatedCriteria)
56   Вызывает StructuredSearchCriteria.Add(TArray<FString>())
57   Вызывает CriteriaText.ParseIntoArray(StructuredSearchCriteria.Last(), Delimeters, 2, true)
60 Возвращает StructuredSearchCriteria
```

<a id="sym-83641"></a>

## FormatStringForClipboard

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/OperatorViewer/SOperatorTreeWidget.cpp, строка 63 · function

```
void FormatStringForClipboard(FString & CopyBfr,const TCHAR * Delimeter)
```

AST · строки 63–69

```
66 Вызывает CopyBfr.ReplaceInline(Delimeter, TEXT("\",\""))
67 Вызывает CopyBfr.InsertAt(0, TEXT("(\""))
68 Вызывает CopyBfr.InsertAt(CopyBfr.Len(), TEXT("\")"))
```

<a id="sym-83642"></a>

## SOperatorTreeWidget::Construct

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/OperatorViewer/SOperatorTreeWidget.cpp, строка 72 · function

```
void SOperatorTreeWidget::Construct(const FArguments & InArgs)
```

AST · строки 72–77

```
74 Вызывает Construct_Internal()
76 Вызывает Refresh()
```

<a id="sym-83643"></a>

## SOperatorTreeWidget::Tick

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/OperatorViewer/SOperatorTreeWidget.cpp, строка 79 · function

```
void SOperatorTreeWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 79–89

```
81 Вызывает Parent::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
83 Объявляет — const bool bIsScrollBarVisible = TreeView->GetScrollbarVisibility() == EVisibility::Visible;
85 Если (bRefreshRequested)
87   Вызывает Refresh()
```

<a id="sym-83644"></a>

## SOperatorTreeWidget::Construct_Internal

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/OperatorViewer/SOperatorTreeWidget.cpp, строка 91 · function

```
void SOperatorTreeWidget::Construct_Internal()
```

AST · строки 91–160

```
93 Вызывает CreateCustomFilters()
95 Вызывает SAssignNew(SearchBox, SSearchBox) .SelectAllTextWhenFocused(true) .OnTextChanged(this, &SOperatorTreeWidget::OnFilterTextChanged) .HintText(LOCTEXT("SearchBoxHint", "Search the list of assets...")) .AddMetaData<FTagMetaData>(TEXT("PerfToolAssetBrowser.Search"))
101 Вызывает SAssignNew(FilterBar, FilterBarType) .OnFilterChanged(this, &SOperatorTreeWidget::OnFilterBarFilterChanged) .CustomFilters(CustomFilters)
105 Объявляет — TSharedPtr<SVerticalBox> VerticalBox = SNew(SVerticalBox);
106 Объявляет — TSharedPtr<SHorizontalBox> Toolbar = SNew(SHorizontalBox);
109 Операция — Toolbar->AddSlot() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 2.0f, 0.0f) .AutoWidth() [ SBasicFilterBar<ItemType>::MakeAddFilterButton(FilterBar.ToSharedRef()) ]
118 Операция — Toolbar->AddSlot() .VAlign(VAlign_Center) [ SearchBox.ToSharedRef() ]
125 Операция — VerticalBox->AddSlot() .AutoHeight() .MaxHeight(24) [ Toolbar.ToSharedRef() ]
133 Операция — VerticalBox->AddSlot() .AutoHeight() .MaxHeight(24) .Padding(0.0f, 0.0f, 0.0f, 4.0f) [ FilterBar.ToSharedRef() ]
141 Вызывает SAssignNew(TreeView, STreeView<ItemType>) .TreeItemsSource(&TreeItems) .OnGetChildren(this, &SOperatorTreeWidget::OnItemGetChildren) .OnGenerateRow(this, &SOperatorTreeWidget::GenerateItemRow) .SelectionMode(ESelectionMode::Multi) .OnContextMenuOpening(this, &SOperatorTreeWidget::CreateContextMenu) .OnKeyDownHandler(this, &SOperatorTreeWidget::OnKeyDown) .OnMouseButtonDoubleClick(this, &SOperatorTreeWidget::OnItemDoubleClicked)
150 Операция — VerticalBox->AddSlot() .VAlign(VAlign_Fill) [ TreeView.ToSharedRef() ]
156 Операция — ChildSlot [ VerticalBox.ToSharedRef() ]
```

<a id="sym-83645"></a>

## SOperatorTreeWidget::CreateContextMenu

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/OperatorViewer/SOperatorTreeWidget.cpp, строка 162 · function

```
TSharedPtr<SWidget> SOperatorTreeWidget::CreateContextMenu()
```

AST · строки 162–182

```
164 Объявляет — FMenuBuilder MenuBuilder(true, nullptr, nullptr);
165 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("ChannelDrawStyle", "Draw Style"))
167 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("OperatorTreeCopyNames", "Copy Names"), LOCTEXT("OperatorTreeCopyNames_Tooltip", "Copy the names of all the selected operators to the clipboard."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Copy"), FUIAction(FExecuteAction::CreateSP(this, &SOperatorTreeWidget::CopySelectedItemsNamesToClipboard)))
173 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("OperatorTreeCopyAll", "Copy All"), LOCTEXT("OperatorTreeCopyAll_Tooltip", "Copy the full description of all the selected operators to the clipboard."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Copy"), FUIAction(FExecuteAction::CreateSP(this, &SOperatorTreeWidget::CopySelectedItemsDescriptionsToClipboard)))
179 Вызывает MenuBuilder.EndSection()
181 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-83646"></a>

## SOperatorTreeWidget::GenerateItemRow

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/OperatorViewer/SOperatorTreeWidget.cpp, строка 184 · function

```
TSharedRef<ITableRow> SOperatorTreeWidget::GenerateItemRow(ItemType InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

Возвращает результат InItem->GenerateRow с аргументами OwnerTable. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–187

```
186 Возвращает InItem->GenerateRow(OwnerTable)
```

<a id="sym-83647"></a>

## SOperatorTreeWidget::CopySelectedItemsNamesToClipboard

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/OperatorViewer/SOperatorTreeWidget.cpp, строка 189 · function

```
void SOperatorTreeWidget::CopySelectedItemsNamesToClipboard() const
```

AST · строки 189–209

```
191 Объявляет — const TCHAR* Delimeter = TEXT("\n");
192 Объявляет — FString CopyBfr;
193 Объявляет — uint32 ItemCount = 0;
195 Перебор — for (ItemType SelectedItem : TreeView->GetSelectedItems())
197   Обновляет CopyBfr операцией += с SelectedItem->Name().ToString() + Delimeter
198   Операция — ++ItemCount
201 Вызывает CopyBfr.RemoveFromEnd(Delimeter)
203 Если (ItemCount > 1)
205   Вызывает FormatStringForClipboard(CopyBfr, Delimeter)
208 Вызывает FPlatformApplicationMisc::ClipboardCopy(*CopyBfr)
```

<a id="sym-83648"></a>

## SOperatorTreeWidget::CopySelectedItemsDescriptionsToClipboard

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/OperatorViewer/SOperatorTreeWidget.cpp, строка 211 · function

```
void SOperatorTreeWidget::CopySelectedItemsDescriptionsToClipboard() const
```

AST · строки 211–224

```
213 Объявляет — constexpr TCHAR Delimeter = '\n';
214 Объявляет — FString CopyBfr;
216 Перебор — for (ItemType SelectedItem : TreeView->GetSelectedItems())
218   Обновляет CopyBfr операцией += с SelectedItem->Description().ToString() + Delimeter
221 Вызывает CopyBfr.TrimEndInline()
223 Вызывает FPlatformApplicationMisc::ClipboardCopy(*CopyBfr)
```

<a id="sym-83649"></a>

## SOperatorTreeWidget::OnKeyDown

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/OperatorViewer/SOperatorTreeWidget.cpp, строка 226 · function

```
FReply SOperatorTreeWidget::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 226–235

```
228 Если (InKeyEvent.IsControlDown() && (InKeyEvent.GetKey() == EKeys::C))
230   Вызывает CopySelectedItemsNamesToClipboard()
231   Возвращает FReply::Handled()
234 Возвращает FReply::Unhandled()
```

<a id="sym-83650"></a>

## SOperatorTreeWidget::OnItemDoubleClicked

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/OperatorViewer/SOperatorTreeWidget.cpp, строка 237 · function

```
void SOperatorTreeWidget::OnItemDoubleClicked(ItemType InItem)
```

AST · строки 237–244

```
239 Если (!InItem->OnDoubleClick().IsEventHandled())
241   Вызывает TreeView->SetItemSelection(InItem, true, ESelectInfo::OnMouseClick)
242   Вызывает CopySelectedItemsNamesToClipboard()
```

<a id="sym-83651"></a>

## SOperatorTreeWidget::OnFilterBarFilterChanged

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/OperatorViewer/SOperatorTreeWidget.cpp, строка 246 · function

```
void SOperatorTreeWidget::OnFilterBarFilterChanged()
```

Передаёт управление Refresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 246–249

```
248 Вызывает Refresh()
```

<a id="sym-83652"></a>

## SOperatorTreeWidget::OnFilterTextChanged

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/OperatorViewer/SOperatorTreeWidget.cpp, строка 251 · function

```
void SOperatorTreeWidget::OnFilterTextChanged(const FText & SearchCriteriaText)
```

AST · строки 251–264

```
253 Записывает в FilterStructuredCriteria значение BuildStructuredSearchCriteria(SearchCriteriaText)
255 Перебор — for (const FName Set : SetNames)
257   Если (MatchSearchText(Set.ToString(), FilterStructuredCriteria))
259     Вызывает FilterSetNames.Add(Set)
263 Вызывает Refresh()
```

<a id="sym-83653"></a>

## SOperatorTreeWidget::RequestRefresh

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/OperatorViewer/SOperatorTreeWidget.cpp, строка 266 · function

```
void SOperatorTreeWidget::RequestRefresh()
```

Выполняет присваивание bRefreshRequested из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 266–269

```
268 Записывает в bRefreshRequested значение true
```

<a id="sym-83654"></a>

## SOperatorTreeWidget::Refresh

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/OperatorViewer/SOperatorTreeWidget.cpp, строка 271 · function

```
void SOperatorTreeWidget::Refresh()
```

AST · строки 271–359

```
273 Операция — using OperatorNameAndTags = OperatorTreeControlItem::OperatorNameAndTags;
275 Вызывает check(FilterBar.IsValid())
277 Объявляет — TSet<ItemType> ExpandedItems;
278 Вызывает TreeView->GetExpandedItems(ExpandedItems)
280 Вызывает TreeItems.Reset()
281 Вызывает SetNames.Reset()
283 Объявляет — TArray<OperatorNameAndTags> OperatorNamesAndTags;
284 Объявляет — TSet<FString> ProcessedNodeNames;
286 Цикл — for (TObjectIterator<UAnimGraphNode_RigidBodyWithControl> Itr; Itr; ++Itr)
288   Объявляет — FString BlueprintName = "[Unknown]";
290   Если (UAnimBlueprint* const AnimBlueprint = Cast<UAnimBlueprint>(FBlueprintEditorUtils::FindBlueprintForNode(*Itr)))
292     Записывает в BlueprintName значение AnimBlueprint->GetFriendlyName()
295   Объявляет — const FString NodeUniqueName = Itr->GetName() + " [" + BlueprintName + "]";
297   Если (!ProcessedNodeNames.Contains(NodeUniqueName))
300     Вызывает ProcessedNodeNames.Add(NodeUniqueName)
302     Вызывает OperatorNamesAndTags.Reset()
303     Записывает в OperatorNamesAndTags значение Itr->GenerateControlsAndBodyModifierNames()
305     Перебор — for (const OperatorNameAndTags& Operator : OperatorNamesAndTags)
309       Перебор — for (const FName SetName : Operator.Value)
311         Вызывает SetNames.Add(SetName)
316     Объявляет — NodeItemPtr Node = MakeShared<OperatorTreeNodeItem>(*Itr, FName(*NodeUniqueName), BlueprintName);
318     Если (!IsValid(Itr->Node.OverridePhysicsAsset))
320       Вызывает Node->AddChild(MakeShared<OperatorTreeMessageItem>(*Itr, OperatorTreeMessageItem::Warning, LOCTEXT("OperatorNoPhysicsAssetDefinedText", "Can't create operators for limbs because no Physics Asset has been defined for this node.")))
324     Перебор — for (const OperatorNameAndTags& Operator : OperatorNamesAndTags)
326       Объявляет — OperatorTreeItemPtr Item = MakeShared<OperatorTreeControlItem>(Operator);
328       Если (MatchesSearchAndFilter(Item))
330         Вызывает Node->AddChild(Item)
334     Если (OperatorNamesAndTags.IsEmpty())
336       Вызывает Node->AddChild(MakeShared<OperatorTreeMessageItem>(*Itr, OperatorTreeMessageItem::Log, LOCTEXT("OperatorNoOperatorsDefinedText", "No operators defined for this node.")))
338     Иначе
338       Если (!Node->HasChildren())
340         Вызывает Node->AddChild(MakeShared<OperatorTreeMessageItem>(*Itr, OperatorTreeMessageItem::Log, LOCTEXT("OperatorNoOperatorsMatchSearchCriteria", "No operators match search criteria.")))
343     Вызывает TreeItems.Add(Node)
347 Вызывает TreeView->RequestTreeRefresh()
350 Перебор — for (ItemType Item : ExpandedItems)
352   Если (ItemType* const MatchingExpandedItem = TreeItems.FindByPredicate([Item](const ItemType InItem) -> bool { return IsEqual(InItem, Item); }))
354     Вызывает TreeView->SetItemExpansion(*MatchingExpandedItem, true)
358 Записывает в bRefreshRequested значение false
```

<a id="sym-83655"></a>

## SOperatorTreeWidget::Refresh::__anon9d13826d0102

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/OperatorViewer/SOperatorTreeWidget.cpp, строка 352 · function

```
bool SOperatorTreeWidget::Refresh::__anon9d13826d0102(const ItemType InItem)
```

Лямбда AST · строки 352–352

```
352 Захват лямбды — [Item]
352 Возвращает IsEqual(InItem, Item)
```

<a id="sym-83656"></a>

## SOperatorTreeWidget::OnItemGetChildren

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/OperatorViewer/SOperatorTreeWidget.cpp, строка 361 · function

```
void SOperatorTreeWidget::OnItemGetChildren(ItemType InItem,TArray<ItemType> & OutChildren)
```

Выполняет присваивание OutChildren из InItem->Children. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 361–364

```
363 Записывает в OutChildren значение InItem->Children
```

<a id="sym-83657"></a>

## SOperatorTreeWidget::CreateCustomFilters

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/OperatorViewer/SOperatorTreeWidget.cpp, строка 366 · function

```
void SOperatorTreeWidget::CreateCustomFilters()
```

AST · строки 366–400

```
368 Операция — using FilterType = FGenericFilter<ItemType>;
370 Объявляет — TSharedPtr<FFilterCategory> OperatorTypeFilterCategory = MakeShared<FFilterCategory>(LOCTEXT("OperatorTypeFilterCategory", "Type"), FText::GetEmpty());
371 Объявляет — TSharedPtr<FFilterCategory> SetFilterCategory = MakeShared<FFilterCategory>(LOCTEXT("SetFilterCategory", "Set"), FText::GetEmpty());
373 Объявляет — auto CreateOperatorTypeFilter = [this, &OperatorTypeFilterCategory](const FName OperatorTypeName) { const FString FilterName = FString("OperatorType") + OperatorTypeName.ToString(); FilterType::FOnItemFiltered FilterDelegate = FilterType::FOnItemFiltered::CreateSP(this, &SOperatorTreeWidget::HasTag, OperatorTypeName); TSharedPtr<FilterType> Filter = MakeShared<FilterType>(OperatorTypeFilterCategory, FilterName, FText::FromName(OperatorTypeName), FilterDelegate); Filter->SetToolTipText(FText::Format(LOCTEXT("OperatorTypeFilterTooltip", "Only show {0}s."), FText::FromName(OperatorTypeName))); this->CustomFilters.Add(Filter.ToSharedRef()); };
383 Объявляет — auto CreateSetFilter = [this, &SetFilterCategory](const FName SetName) { const FString FilterName = FString("Set") + SetName.ToString(); FilterType::FOnItemFiltered FilterDelegate = FilterType::FOnItemFiltered::CreateSP(this, &SOperatorTreeWidget::HasTag, SetName); TSharedPtr<FilterType> Filter = MakeShared<FilterType>(SetFilterCategory, FilterName, FText::FromName(SetName), FilterDelegate); Filter->SetToolTipText(FText::Format(LOCTEXT("SetFilterTooltip", "Only show controls or modifiers in the {0} set."), FText::FromName(SetName))); this->CustomFilters.Add(Filter.ToSharedRef()); };
393 Вызывает this->CustomFilters.Reset()
395 Вызывает CreateOperatorTypeFilter(FName("Control"))
396 Вызывает CreateOperatorTypeFilter(FName("Modifier"))
398 Вызывает CreateSetFilter(FName("ParentSpace"))
399 Вызывает CreateSetFilter(FName("WorldSpace"))
```

<a id="sym-83658"></a>

## SOperatorTreeWidget::CreateCustomFilters::__anon9d13826d0202

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/OperatorViewer/SOperatorTreeWidget.cpp, строка 374 · function

```
SOperatorTreeWidget::CreateCustomFilters::__anon9d13826d0202(const FName OperatorTypeName)
```

Лямбда AST · строки 374–381

```
373 Захват лямбды — [this, &OperatorTypeFilterCategory]
375 Объявляет — const FString FilterName = FString("OperatorType") + OperatorTypeName.ToString();
377 Объявляет — FilterType::FOnItemFiltered FilterDelegate = FilterType::FOnItemFiltered::CreateSP(this, &SOperatorTreeWidget::HasTag, OperatorTypeName);
378 Объявляет — TSharedPtr<FilterType> Filter = MakeShared<FilterType>(OperatorTypeFilterCategory, FilterName, FText::FromName(OperatorTypeName), FilterDelegate);
379 Вызывает Filter->SetToolTipText(FText::Format(LOCTEXT("OperatorTypeFilterTooltip", "Only show {0}s."), FText::FromName(OperatorTypeName)))
380 Вызывает this->CustomFilters.Add(Filter.ToSharedRef())
```

<a id="sym-83659"></a>

## SOperatorTreeWidget::CreateCustomFilters::__anon9d13826d0302

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/OperatorViewer/SOperatorTreeWidget.cpp, строка 384 · function

```
SOperatorTreeWidget::CreateCustomFilters::__anon9d13826d0302(const FName SetName)
```

Лямбда AST · строки 384–391

```
383 Захват лямбды — [this, &SetFilterCategory]
385 Объявляет — const FString FilterName = FString("Set") + SetName.ToString();
387 Объявляет — FilterType::FOnItemFiltered FilterDelegate = FilterType::FOnItemFiltered::CreateSP(this, &SOperatorTreeWidget::HasTag, SetName);
388 Объявляет — TSharedPtr<FilterType> Filter = MakeShared<FilterType>(SetFilterCategory, FilterName, FText::FromName(SetName), FilterDelegate);
389 Вызывает Filter->SetToolTipText(FText::Format(LOCTEXT("SetFilterTooltip", "Only show controls or modifiers in the {0} set."), FText::FromName(SetName)))
390 Вызывает this->CustomFilters.Add(Filter.ToSharedRef())
```

<a id="sym-83660"></a>

## SOperatorTreeWidget::HasTag

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/OperatorViewer/SOperatorTreeWidget.cpp, строка 402 · function

```
bool SOperatorTreeWidget::HasTag(const ItemType Item,const FName InTag)
```

Возвращает результат Item->HasTag с аргументами InTag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 402–405

```
404 Возвращает Item->HasTag(InTag)
```

<a id="sym-83661"></a>

## SOperatorTreeWidget::MatchesSearchAndFilter

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/OperatorViewer/SOperatorTreeWidget.cpp, строка 407 · function

```
bool SOperatorTreeWidget::MatchesSearchAndFilter(const ItemType InItem) const
```

AST · строки 407–413

```
409 Объявляет — TSharedPtr<TFilterCollection<ItemType>> FilterCollection = FilterBar->GetAllActiveFilters();
410 Вызывает check(FilterCollection)
412 Возвращает PassesAllFilters(InItem, FilterCollection) && (FilterStructuredCriteria.IsEmpty() || InItem->MatchesFilterText(FilterStructuredCriteria))
```

<a id="sym-83662"></a>

## SOperatorViewerTabWidget::Construct

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/OperatorViewer/SOperatorViewerTabWidget.cpp, строка 13 · function

```
void SOperatorViewerTabWidget::Construct(const FArguments & InArgs,int32 InTabIndex)
```

AST · строки 13–36

```
15 Объявляет — TSharedPtr<SVerticalBox> TreeViewBox;
17 Операция — ChildSlot.Padding(5, 5, 5, 5) [ SNew(SVerticalBox) + SVerticalBox::Slot() [ SAssignNew(TreeViewBox, SVerticalBox) ] ]
29 Записывает в TreeViewWidget значение SNew(SOperatorTreeWidget)
31 Операция — TreeViewBox->AddSlot() [ TreeViewWidget.ToSharedRef() ]
```

<a id="sym-83663"></a>

## SOperatorViewerTabWidget::RequestRefresh

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/OperatorViewer/SOperatorViewerTabWidget.cpp, строка 38 · function

```
void SOperatorViewerTabWidget::RequestRefresh()
```

AST · строки 38–44

```
40 Если (TreeViewWidget.IsValid())
42   Вызывает TreeViewWidget->RequestRefresh()
```

<a id="sym-83664"></a>

## FPhysicsControlAssetApplicationMode::FPhysicsControlAssetApplicationMode

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetApplicationMode.cpp, строка 18 · function

```
FPhysicsControlAssetApplicationMode::FPhysicsControlAssetApplicationMode(TSharedRef<FWorkflowCentricApplication> InHostingApp,TSharedPtr<ISkeletonTree> SkeletonTree,TSharedRef<IPersonaPreviewScene> InPreviewScene)
```

AST · строки 18–162

```
22 Инициализирует — : FApplicationMode(PhysicsControlAssetEditorModes::PhysicsControlAssetEditorMode)
25 Записывает в PhysicsControlAssetEditor значение StaticCastSharedRef<FPhysicsControlAssetEditor>(InHostingApp)
26 Объявляет — TSharedRef<FPhysicsControlAssetEditor> PhysicsControlAssetEditorSharedRef = StaticCastSharedRef<FPhysicsControlAssetEditor>(InHostingApp);
29 Если (SkeletonTree.IsValid())
31   Объявляет — ISkeletonEditorModule& SkeletonEditorModule = FModuleManager::LoadModuleChecked<ISkeletonEditorModule>("SkeletonEditor");
33   Вызывает TabFactories.RegisterFactory( SkeletonEditorModule.CreateSkeletonTreeTabFactory(InHostingApp, SkeletonTree.ToSharedRef()))
37 Объявляет — TArray<TSharedPtr<FExtender>> ViewportExtenders;
38 Вызывает ViewportExtenders.Add(MakeShared<FExtender>())
40 Объявляет — FPersonaViewportArgs ViewportArgs(InPreviewScene);
41 Записывает в ViewportArgs.bAlwaysShowTransformToolbar значение true
42 Записывает в ViewportArgs.bShowStats значение false
43 Записывает в ViewportArgs.bShowTimeline значение true
44 Записывает в ViewportArgs.bShowLODMenu значение true
45 Записывает в ViewportArgs.bShowPlaySpeedMenu значение true
46 Записывает в ViewportArgs.bShowPhysicsMenu значение true
47 Записывает в ViewportArgs.ContextName значение TEXT("PhysicsControlAssetEditor.Viewport")
48 Записывает в ViewportArgs.Extenders значение ViewportExtenders
49 Записывает в ViewportArgs.OnViewportCreated значение FOnViewportCreated::CreateSP( PhysicsControlAssetEditorSharedRef, &FPhysicsControlAssetEditor::HandleViewportCreated)
53 Объявляет — FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona");
54 Вызывает TabFactories.RegisterFactory(PersonaModule.CreatePersonaViewportTabFactory(InHostingApp, ViewportArgs))
55 Вызывает TabFactories.RegisterFactory(PersonaModule.CreateAdvancedPreviewSceneTabFactory(InHostingApp, InPreviewScene))
57 Вызывает TabFactories.RegisterFactory( MakeShared<FPhysicsControlAssetEditorSetupTabSummoner>( InHostingApp, CastChecked<UPhysicsControlAsset>( (*PhysicsControlAssetEditorSharedRef->GetObjectsCurrentlyBeingEdited())[0])))
63 Вызывает TabFactories.RegisterFactory( MakeShared<FPhysicsControlAssetEditorProfileTabSummoner>( InHostingApp, CastChecked<UPhysicsControlAsset>( (*PhysicsControlAssetEditorSharedRef->GetObjectsCurrentlyBeingEdited())[0])))
69 Вызывает TabFactories.RegisterFactory( MakeShared<FPhysicsControlAssetEditorPreviewTabSummoner>( InHostingApp, CastChecked<UPhysicsControlAsset>( (*PhysicsControlAssetEditorSharedRef->GetObjectsCurrentlyBeingEdited())[0])))
75 Вызывает TabFactories.RegisterFactory( MakeShared<FPhysicsControlAssetEditorControlSetsTabSummoner>( InHostingApp, CastChecked<UPhysicsControlAsset>( (*PhysicsControlAssetEditorSharedRef->GetObjectsCurrentlyBeingEdited())[0])))
81 Вызывает TabFactories.RegisterFactory( MakeShared<FPhysicsControlAssetEditorBodyModifierSetsTabSummoner>( InHostingApp, CastChecked<UPhysicsControlAsset>( (*PhysicsControlAssetEditorSharedRef->GetObjectsCurrentlyBeingEdited())[0])))
92 Записывает в TabLayout значение FTabManager::NewLayout("Standalone_PhysicsControlAssetEditor_Layout_v1.1") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Horizontal) ->Split ( // Control/modifier sets FTabManager::NewSplitter() ->SetSizeCoefficient(0.3f) ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(1.0f) ->AddTab( FPhysicsControlAssetEditorBodyModifierSetsTabSummoner::TabName, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(2.0f) ->AddTab( FPhysicsControlAssetEditorControlSetsTabSummoner::TabName, ETabState::OpenedTab) ) ) ->Split ( // Skeleton FTabManager::NewStack() ->SetSizeCoefficient(0.3f) ->AddTab(FPersonaTabs::SkeletonTreeViewID, ETabState::OpenedTab) ) ->Split ( // Preview window FTabManager::NewStack() ->SetSizeCoefficient(1.0f) ->AddTab(FPersonaTabs::PreviewViewportID, ETabState::OpenedTab) ) ->Split ( // the profile and detail panels FTabManager::NewSplitter() ->SetSizeCoefficient(0.5f) ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(1.0f) ->AddTab(FPersonaTabs::AdvancedPreviewSceneSettingsID, ETabState::OpenedTab) ->AddTab( FPhysicsControlAssetEditorSetupTabSummoner::TabName, ETabState::OpenedTab) ->AddTab( FPhysicsControlAssetEditorProfileTabSummoner::TabName, ETabState::OpenedTab) ->SetForegroundTab(FPhysicsControlAssetEditorSetupTabSummoner::TabName) ) ->Split( FTabManager::NewStack() ->SetSizeCoefficient(0.6f) ->AddTab( FPhysicsControlAssetEditorPreviewTabSummoner::TabName, ETabState::OpenedTab) ) ) )
158 Вызывает PersonaModule.OnRegisterTabs().Broadcast(TabFactories, InHostingApp)
159 Записывает в LayoutExtender значение MakeShared<FLayoutExtender>()
160 Вызывает PersonaModule.OnRegisterLayoutExtensions().Broadcast(*LayoutExtender.Get())
161 Вызывает TabLayout->ProcessExtensions(*LayoutExtender.Get())
```

<a id="sym-83665"></a>

## FPhysicsControlAssetApplicationMode::RegisterTabFactories

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetApplicationMode.cpp, строка 165 · function

```
void FPhysicsControlAssetApplicationMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

AST · строки 165–172

```
167 Если (TSharedPtr<FPhysicsControlAssetEditor> Editor = PhysicsControlAssetEditor.Pin())
169   Вызывает Editor->RegisterTabSpawners(InTabManager.ToSharedRef())
170   Вызывает Editor->PushTabFactories(TabFactories)
```

<a id="sym-83666"></a>

## PhysicsControlAssetEditor::GetPhysicsControlAssetEditorFromToolContext

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 51 · function

```
TSharedPtr<FPhysicsControlAssetEditor> PhysicsControlAssetEditor::GetPhysicsControlAssetEditorFromToolContext(const FToolMenuContext & InMenuContext)
```

AST · строки 51–60

```
54 Если (UPhysicsControlAssetEditorToolMenuContext* Context = InMenuContext.FindContext<UPhysicsControlAssetEditorToolMenuContext>())
57   Возвращает Context->PhysicsControlAssetEditor.Pin()
59 Возвращает TSharedPtr<FPhysicsControlAssetEditor>()
```

<a id="sym-83667"></a>

## FPhysicsControlAssetEditor::InitAssetEditor

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 65 · function

```
void FPhysicsControlAssetEditor::InitAssetEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UPhysicsControlAsset * InPhysicsControlAsset)
```

AST · строки 65–187

```
70 Записывает в bIsInitialized значение false
74 Записывает в EditorData значение MakeShared<FPhysicsControlAssetEditorData>()
75 Записывает в EditorData->PhysicsControlAsset значение InPhysicsControlAsset
76 Вызывает EditorData->CachePreviewMesh()
79 Объявляет — USkeletalMesh* SkeletalMesh = InPhysicsControlAsset->GetPreviewMesh();
80 Объявляет — USkeleton* Skeleton = SkeletalMesh ? SkeletalMesh->GetSkeleton() : nullptr;
83 Объявляет — FPersonaToolkitArgs PersonaToolkitArgs;
84 Записывает в PersonaToolkitArgs.OnPreviewSceneCreated значение FOnPreviewSceneCreated::FDelegate::CreateSP( this, &FPhysicsControlAssetEditor::HandlePreviewSceneCreated)
86 Объявляет — FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona");
87 Записывает в PersonaToolkit значение PersonaModule.CreatePersonaToolkit(InPhysicsControlAsset, PersonaToolkitArgs, Skeleton)
88 Вызывает PersonaModule.RecordAssetOpened(FAssetData(InPhysicsControlAsset))
92 Объявляет — FSkeletonTreeArgs SkeletonTreeArgs;
93 Записывает в SkeletonTreeArgs.OnSelectionChanged значение FOnSkeletonTreeSelectionChanged::CreateSP( this, &FPhysicsControlAssetEditor::HandleSelectionChanged)
95 Записывает в SkeletonTreeArgs.PreviewScene значение PersonaToolkit->GetPreviewScene()
96 Записывает в SkeletonTreeArgs.bShowBlendProfiles значение false
97 Записывает в SkeletonTreeArgs.bShowDebugVisualizationOptions значение true
98 Записывает в SkeletonTreeArgs.bAllowMeshOperations значение false
99 Записывает в SkeletonTreeArgs.bAllowSkeletonOperations значение false
100 Записывает в SkeletonTreeArgs.bHideBonesByDefault значение true
101 Записывает в SkeletonTreeArgs.OnGetFilterText значение FOnGetFilterText::CreateSP( this, &FPhysicsControlAssetEditor::HandleGetFilterLabel)
103 Записывает в SkeletonTreeArgs.Extenders значение MakeShared<FExtender>()
104 Вызывает SkeletonTreeArgs.Extenders->AddMenuExtension( "FilterOptions", EExtensionHook::After, GetToolkitCommands(), FMenuExtensionDelegate::CreateSP(this, &FPhysicsControlAssetEditor::HandleExtendFilterMenu))
107 Вызывает SkeletonTreeArgs.Extenders->AddMenuExtension( "SkeletonTreeContextMenu", EExtensionHook::After, GetToolkitCommands(), FMenuExtensionDelegate::CreateSP(this, &FPhysicsControlAssetEditor::HandleExtendContextMenu))
111 Если (SkeletalMesh)
113   Если (UPhysicsAsset* PhysicsAsset = SkeletalMesh->GetPhysicsAsset())
115     Записывает в SkeletonTreeArgs.Builder значение SkeletonTreeBuilder = MakeShared<FPhysicsControlAssetEditorSkeletonTreeBuilder>(PhysicsAsset)
120 Если (PersonaToolkit->GetSkeleton() && SkeletonTreeArgs.Builder.IsValid())
122   Записывает в SkeletonTreeArgs.ContextName значение GetToolkitFName()
123   Записывает в GetMutableDefault<UPersonaOptions>()->bFlattenSkeletonHierarchyWhenFiltering значение false
124   Записывает в GetMutableDefault<UPersonaOptions>()->bHideParentsWhenFiltering значение true
126   Объявляет — ISkeletonEditorModule& SkeletonEditorModule = FModuleManager::LoadModuleChecked<ISkeletonEditorModule>("SkeletonEditor");
128   Записывает в SkeletonTree значение SkeletonEditorModule.CreateSkeletonTree(PersonaToolkit->GetSkeleton(), SkeletonTreeArgs)
130 Иначе
132   Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT( "Error_PhysicsControlAssetHasNoSkeleton", "Warning: Physics Control Asset has no skeleton assigned.\n" "This is likely to be because there is no valid Physics Asset. " "Fix this by assigning a Preview Physics Asset/Mesh in the Physics Control Asset."))
140 Записывает в bSelecting значение false
142 Вызывает GEditor->RegisterForUndo(this)
145 Вызывает FPhysicsControlAssetEditorCommands::Register()
147 Вызывает BindCommands()
150 Объявляет — const bool bCreateDefaultStandaloneMenu = true;
151 Объявляет — const bool bCreateDefaultToolbar = true;
152 Вызывает FAssetEditorToolkit::InitAssetEditor( Mode, InitToolkitHost, PhysicsControlAssetEditorAppName, FTabManager::FLayout::NullLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, InPhysicsControlAsset)
162 Вызывает AddApplicationMode( PhysicsControlAssetEditorModes::PhysicsControlAssetEditorMode, MakeShareable(new FPhysicsControlAssetApplicationMode( SharedThis(this), SkeletonTree, PersonaToolkit->GetPreviewScene())))
166 Вызывает SetCurrentMode(PhysicsControlAssetEditorModes::PhysicsControlAssetEditorMode)
169 Вызывает GetEditorModeManager().SetDefaultMode(FPhysicsControlAssetEditorEditMode::ModeName)
170 Вызывает GetEditorModeManager().ActivateMode(FPhysicsControlAssetEditorEditMode::ModeName)
171 Вызывает GetEditorModeManager().ActivateMode(FPersonaEditModes::SkeletonSelection)
173 Объявляет — FPhysicsControlAssetEditorEditMode* EditorMode = GetEditorModeManager(). GetActiveModeTyped<FPhysicsControlAssetEditorEditMode>(FPhysicsControlAssetEditorEditMode::ModeName);
175 Вызывает EditorMode->SetEditorData(SharedThis(this), EditorData)
181 Вызывает ExtendMenu()
182 Вызывает ExtendToolbar()
183 Вызывает ExtendViewportMenus()
184 Вызывает RegenerateMenusAndToolbars()
186 Записывает в bIsInitialized значение true
```

<a id="sym-83668"></a>

## FPhysicsControlAssetEditor::GetEditorData

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 190 · function

```
TSharedPtr<FPhysicsControlAssetEditorData> FPhysicsControlAssetEditor::GetEditorData() const
```

AST · строки 190–193

```
192 Возвращает EditorData
```

<a id="sym-83669"></a>

## FPhysicsControlAssetEditor::ExtendMenu

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 197 · function

```
void FPhysicsControlAssetEditor::ExtendMenu()
```

AST · строки 197–201

```
198 Пустое тело функции.
```

<a id="sym-83670"></a>

## FPhysicsControlAssetEditor::InitToolMenuContext

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 204 · function

```
void FPhysicsControlAssetEditor::InitToolMenuContext(FToolMenuContext & MenuContext)
```

AST · строки 204–219

```
206 Вызывает FAssetEditorToolkit::InitToolMenuContext(MenuContext)
208 Объявляет — UPhysicsControlAssetEditorToolMenuContext* PhysicsControlAssetEditorContext = NewObject<UPhysicsControlAssetEditorToolMenuContext>();
210 Записывает в PhysicsControlAssetEditorContext->PhysicsControlAssetEditor значение SharedThis(this)
211 Вызывает MenuContext.AddObject(PhysicsControlAssetEditorContext)
213 Объявляет — UPersonaToolMenuContext* PersonaContext = NewObject<UPersonaToolMenuContext>();
214 Вызывает PersonaContext->SetToolkit(GetPersonaToolkit())
215 Вызывает MenuContext.AddObject(PersonaContext)
218 Вызывает MenuContext.AppendCommandList(ViewportCommandList)
```

<a id="sym-83671"></a>

## FPhysicsControlAssetEditor::GetSimulationToolTip

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 222 · function

```
FText FPhysicsControlAssetEditor::GetSimulationToolTip() const
```

AST · строки 222–232

```
224 Если (EditorData->bNoGravitySimulation)
226   Возвращает FPhysicsControlAssetEditorCommands::Get().SimulationNoGravity->GetDescription()
228 Иначе
230   Возвращает FPhysicsControlAssetEditorCommands::Get().Simulation->GetDescription()
```

<a id="sym-83672"></a>

## FPhysicsControlAssetEditor::GetSimulationIcon

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 235 · function

```
FSlateIcon FPhysicsControlAssetEditor::GetSimulationIcon() const
```

AST · строки 235–245

```
237 Если (EditorData->bNoGravitySimulation)
239   Возвращает FPhysicsControlAssetEditorCommands::Get().SimulationNoGravity->GetIcon()
241 Иначе
243   Возвращает FPhysicsControlAssetEditorCommands::Get().Simulation->GetIcon()
```

<a id="sym-83673"></a>

## FPhysicsControlAssetEditor::ExtendToolbar

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 248 · function

```
void FPhysicsControlAssetEditor::ExtendToolbar()
```

AST · строки 248–331

```
251 Операция — struct Local { static TSharedRef< SWidget > FillSimulateOptions(TSharedRef<FUICommandList> InCommandList) { const bool bShouldCloseWindowAfterMenuSelection = true; FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, InCommandList); const FPhysicsControlAssetEditorCommands& Commands = FPhysicsControlAssetEditorCommands::Get(); //selected simulation MenuBuilder.BeginSection("SimulationOptions", LOCTEXT("SimulationOptionsHeader", "Simulation Options")); { MenuBuilder.AddMenuEntry(Commands.SimulationNoGravity); MenuBuilder.AddMenuEntry(Commands.SimulationFloorCollision); } MenuBuilder.EndSection(); return MenuBuilder.MakeWidget(); } }
273 Объявляет — FName ParentName;
274 Объявляет — static const FName MenuName = GetToolMenuToolbarName(ParentName);
276 Объявляет — UToolMenu* ToolMenu = UToolMenus::Get()->ExtendMenu(MenuName);
277 Объявляет — const FToolMenuInsert SectionInsertLocation("Asset", EToolMenuInsertType::After);
279 Вызывает ToolMenu->AddDynamicSection("Persona", FNewToolMenuDelegate::CreateLambda([](UToolMenu* InToolMenu) { FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona"); FPersonaModule::FCommonToolbarExtensionArgs Args; Args.bReferencePose = true; PersonaModule.AddCommonToolbarExtensions(InToolMenu, Args); }), SectionInsertLocation)
287 Объявляет — const FPhysicsControlAssetEditorCommands& Commands = FPhysicsControlAssetEditorCommands::Get();
290 Объявляет — FToolMenuSection& Section = ToolMenu->AddSection("Compile", FText());
291 Вызывает Section.AddEntry(FToolMenuEntry::InitToolBarButton( Commands.Compile, LOCTEXT("Compile_Label", "Compile"), LOCTEXT("Compile_ToolTip", "Compiles all the data from this and any parent asset into runtime form") ))
298 Вызывает ToolMenu->AddDynamicSection("Simulation", FNewToolMenuDelegate::CreateLambda([&Commands](UToolMenu* InToolMenu) { TSharedPtr<FPhysicsControlAssetEditor> PhysicsControlAssetEditor = PhysicsControlAssetEditor::GetPhysicsControlAssetEditorFromToolContext(InToolMenu->Context); if (PhysicsControlAssetEditor) { FToolMenuSection& Section = InToolMenu->AddSection("Simulation", FText()); // Simulate Section.AddEntry(FToolMenuEntry::InitToolBarButton( Commands.Simulation, LOCTEXT("Simulation", "Simulate"), TAttribute< FText >::Create(TAttribute< FText >::FGetter::CreateSP( PhysicsControlAssetEditor.Get(), &FPhysicsControlAssetEditor::GetSimulationToolTip)), TAttribute< FSlateIcon >::Create(TAttribute< FSlateIcon >::FGetter::CreateSP( PhysicsControlAssetEditor.Get(), &FPhysicsControlAssetEditor::GetSimulationIcon)))); Section.AddEntry(FToolMenuEntry::InitComboButton("SimulationMode", FUIAction(FExecuteAction(), FCanExecuteAction::CreateSP( PhysicsControlAssetEditor.Get(), &FPhysicsControlAssetEditor::IsNotRunningSimulation)), FOnGetContent::CreateLambda([WeakPhysicsControlAssetEditor = PhysicsControlAssetEditor.ToWeakPtr()]() -> TSharedRef<SWidget> { if (TSharedPtr<FPhysicsControlAssetEditor> Editor = WeakPhysicsControlAssetEditor.Pin()) { return Local::FillSimulateOptions(Editor->GetToolkitCommands()); } return SNullWidget::NullWidget; }), LOCTEXT("SimulateCombo_Label", "Simulate Options"), LOCTEXT("SimulateComboToolTip", "Options for Simulation"), FSlateIcon(), true)); } }), SectionInsertLocation)
```

<a id="sym-83674"></a>

## FPhysicsControlAssetEditor::ExtendToolbar::Local::FillSimulateOptions

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 253 · function

```
TSharedRef<SWidget> FPhysicsControlAssetEditor::ExtendToolbar::Local::FillSimulateOptions(TSharedRef<FUICommandList> InCommandList)
```

AST · строки 253–269

```
255 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
256 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, InCommandList);
258 Объявляет — const FPhysicsControlAssetEditorCommands& Commands = FPhysicsControlAssetEditorCommands::Get();
261 Вызывает MenuBuilder.BeginSection("SimulationOptions", LOCTEXT("SimulationOptionsHeader", "Simulation Options"))
263 Вызывает MenuBuilder.AddMenuEntry(Commands.SimulationNoGravity)
264 Вызывает MenuBuilder.AddMenuEntry(Commands.SimulationFloorCollision)
266 Вызывает MenuBuilder.EndSection()
268 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-83675"></a>

## FPhysicsControlAssetEditor::ExtendToolbar::__anon6aecd9180102

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 280 · function

```
FPhysicsControlAssetEditor::ExtendToolbar::__anon6aecd9180102(UToolMenu* InToolMenu)
```

Лямбда AST · строки 280–285

```
279 Захват лямбды — []
281 Объявляет — FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona");
282 Объявляет — FPersonaModule::FCommonToolbarExtensionArgs Args;
283 Записывает в Args.bReferencePose значение true
284 Вызывает PersonaModule.AddCommonToolbarExtensions(InToolMenu, Args)
```

<a id="sym-83676"></a>

## FPhysicsControlAssetEditor::ExtendToolbar::__anon6aecd9180202

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 299 · function

```
FPhysicsControlAssetEditor::ExtendToolbar::__anon6aecd9180202(UToolMenu* InToolMenu)
```

Лямбда AST · строки 299–330

```
298 Захват лямбды — [&Commands]
300 Объявляет — TSharedPtr<FPhysicsControlAssetEditor> PhysicsControlAssetEditor = PhysicsControlAssetEditor::GetPhysicsControlAssetEditorFromToolContext(InToolMenu->Context);
302 Если (PhysicsControlAssetEditor)
304   Объявляет — FToolMenuSection& Section = InToolMenu->AddSection("Simulation", FText());
306   Вызывает Section.AddEntry(FToolMenuEntry::InitToolBarButton( Commands.Simulation, LOCTEXT("Simulation", "Simulate"), TAttribute< FText >::Create(TAttribute< FText >::FGetter::CreateSP( PhysicsControlAssetEditor.Get(), &FPhysicsControlAssetEditor::GetSimulationToolTip)), TAttribute< FSlateIcon >::Create(TAttribute< FSlateIcon >::FGetter::CreateSP( PhysicsControlAssetEditor.Get(), &FPhysicsControlAssetEditor::GetSimulationIcon))))
314   Вызывает Section.AddEntry(FToolMenuEntry::InitComboButton("SimulationMode", FUIAction(FExecuteAction(), FCanExecuteAction::CreateSP( PhysicsControlAssetEditor.Get(), &FPhysicsControlAssetEditor::IsNotRunningSimulation)), FOnGetContent::CreateLambda([WeakPhysicsControlAssetEditor = PhysicsControlAssetEditor.ToWeakPtr()]() -> TSharedRef<SWidget> { if (TSharedPtr<FPhysicsControlAssetEditor> Editor = WeakPhysicsControlAssetEditor.Pin()) { return Local::FillSimulateOptions(Editor->GetToolkitCommands()); } return SNullWidget::NullWidget; }), LOCTEXT("SimulateCombo_Label", "Simulate Options"), LOCTEXT("SimulateComboToolTip", "Options for Simulation"), FSlateIcon(), true))
```

<a id="sym-83677"></a>

## FPhysicsControlAssetEditor::ExtendToolbar::__anon6aecd9180202::__anon6aecd9180302

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 318 · function

```
TSharedRef<SWidget> FPhysicsControlAssetEditor::ExtendToolbar::__anon6aecd9180202::__anon6aecd9180302()
```

Лямбда AST · строки 318–324

```
317 Захват лямбды — [WeakPhysicsControlAssetEditor = PhysicsControlAssetEditor.ToWeakPtr()]
319 Если (TSharedPtr<FPhysicsControlAssetEditor> Editor = WeakPhysicsControlAssetEditor.Pin())
321   Возвращает Local::FillSimulateOptions(Editor->GetToolkitCommands())
323 Возвращает SNullWidget::NullWidget
```

<a id="sym-83678"></a>

## FPhysicsControlAssetEditor::MakeConstraintScaleWidget

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 334 · function

```
TSharedRef<SWidget> FPhysicsControlAssetEditor::MakeConstraintScaleWidget()
```

AST · строки 334–364

```
336 Возвращает SNew(SBox) .HAlign(HAlign_Right) [ SNew(SBox) .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) .WidthOverride(100.0f) [ SNew(SNumericEntryBox<float>) .Font(FAppStyle::GetFontStyle(TEXT("MenuItem.Font"))) .AllowSpin(true) .MinSliderValue(0.0f) .MaxSliderValue(4.0f) .Value_Lambda([this]() { return EditorData->EditorOptions->ConstraintDrawSize; }) .OnValueChanged_Lambda([this](float InValue) { EditorData->EditorOptions->ConstraintDrawSize = InValue; RefreshPreviewViewport(); }) .OnValueCommitted_Lambda([this](float InValue, ETextCommit::Type InCommitType) { EditorData->EditorOptions->ConstraintDrawSize = InValue; EditorData->EditorOptions->SaveConfig(); ViewportCommandList->WidgetInteraction(TEXT("ConstraintScaleWidget")); RefreshPreviewViewport(); }) ] ]
```

<a id="sym-83679"></a>

## FPhysicsControlAssetEditor::MakeConstraintScaleWidget::__anon6aecd9180402

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 349 · function

```
FPhysicsControlAssetEditor::MakeConstraintScaleWidget::__anon6aecd9180402()
```

Лямбда AST · строки 349–349

```
349 Захват лямбды — [this]
349 Возвращает EditorData->EditorOptions->ConstraintDrawSize
```

<a id="sym-83680"></a>

## FPhysicsControlAssetEditor::MakeConstraintScaleWidget::__anon6aecd9180502

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 351 · function

```
FPhysicsControlAssetEditor::MakeConstraintScaleWidget::__anon6aecd9180502(float InValue)
```

Лямбда AST · строки 351–354

```
350 Захват лямбды — [this]
352 Записывает в EditorData->EditorOptions->ConstraintDrawSize значение InValue
353 Вызывает RefreshPreviewViewport()
```

<a id="sym-83681"></a>

## FPhysicsControlAssetEditor::MakeConstraintScaleWidget::__anon6aecd9180602

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 356 · function

```
FPhysicsControlAssetEditor::MakeConstraintScaleWidget::__anon6aecd9180602(float InValue, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 356–361

```
355 Захват лямбды — [this]
357 Записывает в EditorData->EditorOptions->ConstraintDrawSize значение InValue
358 Вызывает EditorData->EditorOptions->SaveConfig()
359 Вызывает ViewportCommandList->WidgetInteraction(TEXT("ConstraintScaleWidget"))
360 Вызывает RefreshPreviewViewport()
```

<a id="sym-83682"></a>

## FPhysicsControlAssetEditor::MakeCollisionOpacityWidget

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 367 · function

```
TSharedRef<SWidget> FPhysicsControlAssetEditor::MakeCollisionOpacityWidget()
```

AST · строки 367–399

```
369 Возвращает SNew(SBox) .HAlign(HAlign_Right) [ SNew(SBox) .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) .WidthOverride(100.0f) [ SNew(SNumericEntryBox<float>) .Font(FAppStyle::GetFontStyle(TEXT("MenuItem.Font"))) .AllowSpin(true) .MinValue(0.0f) .MaxValue(1.0f) .MinSliderValue(0.0f) .MaxSliderValue(1.0f) .Value_Lambda([this]() { return EditorData->EditorOptions->CollisionOpacity; }) .OnValueChanged_Lambda([this](float InValue) { EditorData->EditorOptions->CollisionOpacity = InValue; RefreshPreviewViewport(); }) .OnValueCommitted_Lambda([this](float InValue, ETextCommit::Type InCommitType) { EditorData->EditorOptions->CollisionOpacity = InValue; EditorData->EditorOptions->SaveConfig(); ViewportCommandList->WidgetInteraction(TEXT("CollisionOpacityWidget")); RefreshPreviewViewport(); }) ] ]
```

<a id="sym-83683"></a>

## FPhysicsControlAssetEditor::MakeCollisionOpacityWidget::__anon6aecd9180702

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 384 · function

```
FPhysicsControlAssetEditor::MakeCollisionOpacityWidget::__anon6aecd9180702()
```

Лямбда AST · строки 384–384

```
384 Захват лямбды — [this]
384 Возвращает EditorData->EditorOptions->CollisionOpacity
```

<a id="sym-83684"></a>

## FPhysicsControlAssetEditor::MakeCollisionOpacityWidget::__anon6aecd9180802

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 386 · function

```
FPhysicsControlAssetEditor::MakeCollisionOpacityWidget::__anon6aecd9180802(float InValue)
```

Лямбда AST · строки 386–389

```
385 Захват лямбды — [this]
387 Записывает в EditorData->EditorOptions->CollisionOpacity значение InValue
388 Вызывает RefreshPreviewViewport()
```

<a id="sym-83685"></a>

## FPhysicsControlAssetEditor::MakeCollisionOpacityWidget::__anon6aecd9180902

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 391 · function

```
FPhysicsControlAssetEditor::MakeCollisionOpacityWidget::__anon6aecd9180902(float InValue, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 391–396

```
390 Захват лямбды — [this]
392 Записывает в EditorData->EditorOptions->CollisionOpacity значение InValue
393 Вызывает EditorData->EditorOptions->SaveConfig()
394 Вызывает ViewportCommandList->WidgetInteraction(TEXT("CollisionOpacityWidget"))
395 Вызывает RefreshPreviewViewport()
```

<a id="sym-83686"></a>

## FPhysicsControlAssetEditor::ExtendViewportMenus

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 402 · function

```
void FPhysicsControlAssetEditor::ExtendViewportMenus()
```

AST · строки 402–570

```
406 Объявляет — FToolMenuOwnerScoped OwnerScoped(this);
409 Объявляет — static const FName CharacterMenuName("Persona.AnimViewportCharacterMenu");
410 Объявляет — UToolMenu* ExtendableCharacterMenu = UToolMenus::Get()->ExtendMenu(CharacterMenuName);
411 Вызывает ExtendableCharacterMenu->AddDynamicSection( "PhysicsControlCharacterMenu", FNewToolMenuDelegate::CreateLambda([](UToolMenu* CharacterMenu) { TSharedPtr<FPhysicsControlAssetEditor> PhysicsControlAssetEditor = PhysicsControlAssetEditor::GetPhysicsControlAssetEditorFromToolContext(CharacterMenu->Context); if (PhysicsControlAssetEditor) { FToolMenuSection& Section = CharacterMenu->AddSection( "PhysicsAssetShowCommands", LOCTEXT("PhysicsShowCommands", "Physics Rendering"), FToolMenuInsert("AnimViewportSceneElements", EToolMenuInsertType::Before)); Section.AddSubMenu(TEXT("MeshRenderModeSubMenu"), LOCTEXT("MeshRenderModeSubMenu", "Mesh"), FText::GetEmpty(), FNewToolMenuDelegate::CreateLambda([](UToolMenu* InSubMenu) { const FPhysicsControlAssetEditorCommands& Commands = FPhysicsControlAssetEditorCommands::Get(); { FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsControlAssetEditorRenderingMode", LOCTEXT("MeshRenderModeHeader", "Mesh Drawing (Edit)")); Section.AddMenuEntry(Commands.MeshRenderingMode_Solid); Section.AddMenuEntry(Commands.MeshRenderingMode_Wireframe); Section.AddMenuEntry(Commands.MeshRenderingMode_None); } { FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsControlAssetEditorRenderingModeSim", LOCTEXT("MeshRenderModeSimHeader", "Mesh Drawing (Simulation)")); Section.AddMenuEntry(Commands.MeshRenderingMode_Simulation_Solid); Section.AddMenuEntry(Commands.MeshRenderingMode_Simulation_Wireframe); Section.AddMenuEntry(Commands.MeshRenderingMode_Simulation_None); } })); Section.AddSubMenu(TEXT("CollisionRenderModeSubMenu"), LOCTEXT("CollisionRenderModeSubMenu", "Bodies"), FText::GetEmpty(), FNewToolMenuDelegate::CreateLambda( [WeakPhysicsControlAssetEditor = PhysicsControlAssetEditor.ToWeakPtr()](UToolMenu* InSubMenu) { const FPhysicsControlAssetEditorCommands& Commands = FPhysicsControlAssetEditorCommands::Get(); if (TSharedPtr<FPhysicsControlAssetEditor> Editor = WeakPhysicsControlAssetEditor.Pin()) { FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsControlAssetEditorCollisionRenderSettings", LOCTEXT("CollisionRenderSettingsHeader", "Body Drawing")); Section.AddEntry(FToolMenuEntry::InitWidget(TEXT("CollisionOpacity"), Editor->MakeCollisionOpacityWidget(), LOCTEXT("CollisionOpacityLabel", "Collision Opacity"))); } { FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsControlAssetEditorCollisionMode", LOCTEXT("CollisionRenderModeHeader", "Body Drawing (Edit)")); Section.AddMenuEntry(Commands.CollisionRenderingMode_Solid); Section.AddMenuEntry(Commands.CollisionRenderingMode_Wireframe); Section.AddMenuEntry(Commands.CollisionRenderingMode_SolidWireframe); Section.AddMenuEntry(Commands.CollisionRenderingMode_None); } { FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsControlAssetEditorCollisionModeSim", LOCTEXT("CollisionRenderModeSimHeader", "Body Drawing (Simulation)")); Section.AddMenuEntry(Commands.CollisionRenderingMode_Simulation_Solid); Section.AddMenuEntry(Commands.CollisionRenderingMode_Simulation_Wireframe); Section.AddMenuEntry(Commands.CollisionRenderingMode_Simulation_SolidWireframe); Section.AddMenuEntry(Commands.CollisionRenderingMode_Simulation_None); } })); Section.AddSubMenu(TEXT("ConstraintConstraintModeSubMenu"), LOCTEXT("ConstraintConstraintModeSubMenu", "Constraints"), FText::GetEmpty(), FNewToolMenuDelegate::CreateLambda( [WeakPhysicsControlAssetEditor = PhysicsControlAssetEditor.ToWeakPtr()](UToolMenu* InSubMenu) { const FPhysicsControlAssetEditorCommands& Commands = FPhysicsControlAssetEditorCommands::Get(); if (TSharedPtr<FPhysicsControlAssetEditor> Editor = WeakPhysicsControlAssetEditor.Pin()) { FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsControlAssetEditorConstraints", LOCTEXT("ConstraintHeader", "Constraints")); Section.AddMenuEntry(Commands.DrawViolatedLimits); Section.AddEntry(FToolMenuEntry::InitWidget(TEXT( "ConstraintScale"), Editor->MakeConstraintScaleWidget(), LOCTEXT("ConstraintScaleLabel", "Constraint Scale"))); } { FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsControlAssetEditorConstraintMode", LOCTEXT("ConstraintRenderModeHeader", "Constraint Drawing (Edit)")); Section.AddMenuEntry(Commands.ConstraintRenderingMode_None); Section.AddMenuEntry(Commands.ConstraintRenderingMode_AllPositions); Section.AddMenuEntry(Commands.ConstraintRenderingMode_AllLimits); } { FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsControlAssetEditorConstraintModeSim", LOCTEXT("ConstraintRenderModeSimHeader", "Constraint Drawing (Simulation)")); Section.AddMenuEntry(Commands.ConstraintRenderingMode_Simulation_None); Section.AddMenuEntry(Commands.ConstraintRenderingMode_Simulation_AllPositions); Section.AddMenuEntry(Commands.ConstraintRenderingMode_Simulation_AllLimits); } })); } }))
520 Объявляет — static const FName PhysicsMenuName("Persona.AnimViewportPhysicsMenu");
521 Объявляет — UToolMenu* ExtendablePhysicsMenu = UToolMenus::Get()->ExtendMenu(PhysicsMenuName);
522 Вызывает ExtendablePhysicsMenu->AddDynamicSection( "AnimViewportPhysicsControlMenu", FNewToolMenuDelegate::CreateLambda([](UToolMenu* PhysicsMenu) { TSharedPtr<FPhysicsControlAssetEditor> PhysicsControlAssetEditor = PhysicsControlAssetEditor::GetPhysicsControlAssetEditorFromToolContext(PhysicsMenu->Context); if (PhysicsControlAssetEditor) { FToolMenuSection& Section = PhysicsMenu->AddSection( "AnimViewportPhysicsMenu", LOCTEXT("ViewMenu_AnimViewportPhysicsMenu", "Physics Menu")); FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor"); FDetailsViewArgs DetailsViewArgs; DetailsViewArgs.bAllowSearch = false; DetailsViewArgs.NameAreaSettings = FDetailsViewArgs::HideNameArea; // I'd prefer to do this using SetIsPropertyVisibleDelegate but for some reason // any delegate registered gets cleared by the time the visibilty check call // gets made. DetailsViewArgs.ShouldForceHideProperty.BindLambda([](const TSharedRef<IPropertyHandle>& PropertyNode)->bool { const FName PropertyName = PropertyNode->GetProperty()->GetFName(); if (PropertyName == GET_MEMBER_NAME_CHECKED(UPhysicsAssetEditorOptions, PhysicsBlend) || PropertyName == GET_MEMBER_NAME_CHECKED(UPhysicsAssetEditorOptions, bRenderOnlySelectedConstraints) || PropertyName == GET_MEMBER_NAME_CHECKED(UPhysicsAssetEditorOptions, bUpdateJointsFromAnimation) || PropertyName == GET_MEMBER_NAME_CHECKED(UPhysicsAssetEditorOptions, PhysicsUpdateMode)) { return true; } return false; }); TSharedPtr<IDetailsView> OptionsDetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs); OptionsDetailsView->SetObject(PhysicsControlAssetEditor->GetEditorData()->EditorOptions); OptionsDetailsView->OnFinishedChangingProperties().AddLambda( [WeakPhysicsControlAssetEditor = PhysicsControlAssetEditor.ToWeakPtr()](const FPropertyChangedEvent& InEvent) { if (TSharedPtr<FPhysicsControlAssetEditor> Editor = WeakPhysicsControlAssetEditor.Pin()) { Editor->GetEditorData()->EditorOptions->SaveConfig(); } }); Section.AddEntry(FToolMenuEntry::InitWidget("PhysicsEditorOptions", OptionsDetailsView.ToSharedRef(), FText())); } }))
```

<a id="sym-83687"></a>

## FPhysicsControlAssetEditor::ExtendViewportMenus::__anon6aecd9180a02

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 413 · function

```
FPhysicsControlAssetEditor::ExtendViewportMenus::__anon6aecd9180a02(UToolMenu* CharacterMenu)
```

Лямбда AST · строки 413–517

```
412 Захват лямбды — []
414 Объявляет — TSharedPtr<FPhysicsControlAssetEditor> PhysicsControlAssetEditor = PhysicsControlAssetEditor::GetPhysicsControlAssetEditorFromToolContext(CharacterMenu->Context);
416 Если (PhysicsControlAssetEditor)
418   Объявляет — FToolMenuSection& Section = CharacterMenu->AddSection( "PhysicsAssetShowCommands", LOCTEXT("PhysicsShowCommands", "Physics Rendering"), FToolMenuInsert("AnimViewportSceneElements", EToolMenuInsertType::Before));
422   Вызывает Section.AddSubMenu(TEXT("MeshRenderModeSubMenu"), LOCTEXT("MeshRenderModeSubMenu", "Mesh"), FText::GetEmpty(), FNewToolMenuDelegate::CreateLambda([](UToolMenu* InSubMenu) { const FPhysicsControlAssetEditorCommands& Commands = FPhysicsControlAssetEditorCommands::Get(); { FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsControlAssetEditorRenderingMode", LOCTEXT("MeshRenderModeHeader", "Mesh Drawing (Edit)")); Section.AddMenuEntry(Commands.MeshRenderingMode_Solid); Section.AddMenuEntry(Commands.MeshRenderingMode_Wireframe); Section.AddMenuEntry(Commands.MeshRenderingMode_None); } { FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsControlAssetEditorRenderingModeSim", LOCTEXT("MeshRenderModeSimHeader", "Mesh Drawing (Simulation)")); Section.AddMenuEntry(Commands.MeshRenderingMode_Simulation_Solid); Section.AddMenuEntry(Commands.MeshRenderingMode_Simulation_Wireframe); Section.AddMenuEntry(Commands.MeshRenderingMode_Simulation_None); } }))
445   Вызывает Section.AddSubMenu(TEXT("CollisionRenderModeSubMenu"), LOCTEXT("CollisionRenderModeSubMenu", "Bodies"), FText::GetEmpty(), FNewToolMenuDelegate::CreateLambda( [WeakPhysicsControlAssetEditor = PhysicsControlAssetEditor.ToWeakPtr()](UToolMenu* InSubMenu) { const FPhysicsControlAssetEditorCommands& Commands = FPhysicsControlAssetEditorCommands::Get(); if (TSharedPtr<FPhysicsControlAssetEditor> Editor = WeakPhysicsControlAssetEditor.Pin()) { FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsControlAssetEditorCollisionRenderSettings", LOCTEXT("CollisionRenderSettingsHeader", "Body Drawing")); Section.AddEntry(FToolMenuEntry::InitWidget(TEXT("CollisionOpacity"), Editor->MakeCollisionOpacityWidget(), LOCTEXT("CollisionOpacityLabel", "Collision Opacity"))); } { FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsControlAssetEditorCollisionMode", LOCTEXT("CollisionRenderModeHeader", "Body Drawing (Edit)")); Section.AddMenuEntry(Commands.CollisionRenderingMode_Solid); Section.AddMenuEntry(Commands.CollisionRenderingMode_Wireframe); Section.AddMenuEntry(Commands.CollisionRenderingMode_SolidWireframe); Section.AddMenuEntry(Commands.CollisionRenderingMode_None); } { FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsControlAssetEditorCollisionModeSim", LOCTEXT("CollisionRenderModeSimHeader", "Body Drawing (Simulation)")); Section.AddMenuEntry(Commands.CollisionRenderingMode_Simulation_Solid); Section.AddMenuEntry(Commands.CollisionRenderingMode_Simulation_Wireframe); Section.AddMenuEntry(Commands.CollisionRenderingMode_Simulation_SolidWireframe); Section.AddMenuEntry(Commands.CollisionRenderingMode_Simulation_None); } }))
482   Вызывает Section.AddSubMenu(TEXT("ConstraintConstraintModeSubMenu"), LOCTEXT("ConstraintConstraintModeSubMenu", "Constraints"), FText::GetEmpty(), FNewToolMenuDelegate::CreateLambda( [WeakPhysicsControlAssetEditor = PhysicsControlAssetEditor.ToWeakPtr()](UToolMenu* InSubMenu) { const FPhysicsControlAssetEditorCommands& Commands = FPhysicsControlAssetEditorCommands::Get(); if (TSharedPtr<FPhysicsControlAssetEditor> Editor = WeakPhysicsControlAssetEditor.Pin()) { FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsControlAssetEditorConstraints", LOCTEXT("ConstraintHeader", "Constraints")); Section.AddMenuEntry(Commands.DrawViolatedLimits); Section.AddEntry(FToolMenuEntry::InitWidget(TEXT( "ConstraintScale"), Editor->MakeConstraintScaleWidget(), LOCTEXT("ConstraintScaleLabel", "Constraint Scale"))); } { FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsControlAssetEditorConstraintMode", LOCTEXT("ConstraintRenderModeHeader", "Constraint Drawing (Edit)")); Section.AddMenuEntry(Commands.ConstraintRenderingMode_None); Section.AddMenuEntry(Commands.ConstraintRenderingMode_AllPositions); Section.AddMenuEntry(Commands.ConstraintRenderingMode_AllLimits); } { FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsControlAssetEditorConstraintModeSim", LOCTEXT("ConstraintRenderModeSimHeader", "Constraint Drawing (Simulation)")); Section.AddMenuEntry(Commands.ConstraintRenderingMode_Simulation_None); Section.AddMenuEntry(Commands.ConstraintRenderingMode_Simulation_AllPositions); Section.AddMenuEntry(Commands.ConstraintRenderingMode_Simulation_AllLimits); } }))
```

<a id="sym-83688"></a>

## FPhysicsControlAssetEditor::ExtendViewportMenus::__anon6aecd9180a02::__anon6aecd9180b02

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 424 · function

```
FPhysicsControlAssetEditor::ExtendViewportMenus::__anon6aecd9180a02::__anon6aecd9180b02(UToolMenu* InSubMenu)
```

Лямбда AST · строки 424–443

```
423 Захват лямбды — []
425 Объявляет — const FPhysicsControlAssetEditorCommands& Commands = FPhysicsControlAssetEditorCommands::Get();
427 Объявляет — FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsControlAssetEditorRenderingMode", LOCTEXT("MeshRenderModeHeader", "Mesh Drawing (Edit)"));
430 Вызывает Section.AddMenuEntry(Commands.MeshRenderingMode_Solid)
431 Вызывает Section.AddMenuEntry(Commands.MeshRenderingMode_Wireframe)
432 Вызывает Section.AddMenuEntry(Commands.MeshRenderingMode_None)
436 Объявляет — FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsControlAssetEditorRenderingModeSim", LOCTEXT("MeshRenderModeSimHeader", "Mesh Drawing (Simulation)"));
439 Вызывает Section.AddMenuEntry(Commands.MeshRenderingMode_Simulation_Solid)
440 Вызывает Section.AddMenuEntry(Commands.MeshRenderingMode_Simulation_Wireframe)
441 Вызывает Section.AddMenuEntry(Commands.MeshRenderingMode_Simulation_None)
```

<a id="sym-83689"></a>

## FPhysicsControlAssetEditor::ExtendViewportMenus::__anon6aecd9180a02::__anon6aecd9180c02

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 449 · function

```
FPhysicsControlAssetEditor::ExtendViewportMenus::__anon6aecd9180a02::__anon6aecd9180c02(UToolMenu* InSubMenu)
```

Лямбда AST · строки 449–480

```
448 Захват лямбды — [WeakPhysicsControlAssetEditor = PhysicsControlAssetEditor.ToWeakPtr()]
450 Объявляет — const FPhysicsControlAssetEditorCommands& Commands = FPhysicsControlAssetEditorCommands::Get();
451 Если (TSharedPtr<FPhysicsControlAssetEditor> Editor = WeakPhysicsControlAssetEditor.Pin())
453   Объявляет — FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsControlAssetEditorCollisionRenderSettings", LOCTEXT("CollisionRenderSettingsHeader", "Body Drawing"));
456   Вызывает Section.AddEntry(FToolMenuEntry::InitWidget(TEXT("CollisionOpacity"), Editor->MakeCollisionOpacityWidget(), LOCTEXT("CollisionOpacityLabel", "Collision Opacity")))
462 Объявляет — FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsControlAssetEditorCollisionMode", LOCTEXT("CollisionRenderModeHeader", "Body Drawing (Edit)"));
465 Вызывает Section.AddMenuEntry(Commands.CollisionRenderingMode_Solid)
466 Вызывает Section.AddMenuEntry(Commands.CollisionRenderingMode_Wireframe)
467 Вызывает Section.AddMenuEntry(Commands.CollisionRenderingMode_SolidWireframe)
468 Вызывает Section.AddMenuEntry(Commands.CollisionRenderingMode_None)
472 Объявляет — FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsControlAssetEditorCollisionModeSim", LOCTEXT("CollisionRenderModeSimHeader", "Body Drawing (Simulation)"));
475 Вызывает Section.AddMenuEntry(Commands.CollisionRenderingMode_Simulation_Solid)
476 Вызывает Section.AddMenuEntry(Commands.CollisionRenderingMode_Simulation_Wireframe)
477 Вызывает Section.AddMenuEntry(Commands.CollisionRenderingMode_Simulation_SolidWireframe)
478 Вызывает Section.AddMenuEntry(Commands.CollisionRenderingMode_Simulation_None)
```

<a id="sym-83690"></a>

## FPhysicsControlAssetEditor::ExtendViewportMenus::__anon6aecd9180a02::__anon6aecd9180d02

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 486 · function

```
FPhysicsControlAssetEditor::ExtendViewportMenus::__anon6aecd9180a02::__anon6aecd9180d02(UToolMenu* InSubMenu)
```

Лямбда AST · строки 486–515

```
485 Захват лямбды — [WeakPhysicsControlAssetEditor = PhysicsControlAssetEditor.ToWeakPtr()]
487 Объявляет — const FPhysicsControlAssetEditorCommands& Commands = FPhysicsControlAssetEditorCommands::Get();
488 Если (TSharedPtr<FPhysicsControlAssetEditor> Editor = WeakPhysicsControlAssetEditor.Pin())
490   Объявляет — FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsControlAssetEditorConstraints", LOCTEXT("ConstraintHeader", "Constraints"));
493   Вызывает Section.AddMenuEntry(Commands.DrawViolatedLimits)
494   Вызывает Section.AddEntry(FToolMenuEntry::InitWidget(TEXT( "ConstraintScale"), Editor->MakeConstraintScaleWidget(), LOCTEXT("ConstraintScaleLabel", "Constraint Scale")))
499 Объявляет — FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsControlAssetEditorConstraintMode", LOCTEXT("ConstraintRenderModeHeader", "Constraint Drawing (Edit)"));
502 Вызывает Section.AddMenuEntry(Commands.ConstraintRenderingMode_None)
503 Вызывает Section.AddMenuEntry(Commands.ConstraintRenderingMode_AllPositions)
504 Вызывает Section.AddMenuEntry(Commands.ConstraintRenderingMode_AllLimits)
508 Объявляет — FToolMenuSection& Section = InSubMenu->AddSection( "PhysicsControlAssetEditorConstraintModeSim", LOCTEXT("ConstraintRenderModeSimHeader", "Constraint Drawing (Simulation)"));
511 Вызывает Section.AddMenuEntry(Commands.ConstraintRenderingMode_Simulation_None)
512 Вызывает Section.AddMenuEntry(Commands.ConstraintRenderingMode_Simulation_AllPositions)
513 Вызывает Section.AddMenuEntry(Commands.ConstraintRenderingMode_Simulation_AllLimits)
```

<a id="sym-83691"></a>

## FPhysicsControlAssetEditor::ExtendViewportMenus::__anon6aecd9180e02

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 524 · function

```
FPhysicsControlAssetEditor::ExtendViewportMenus::__anon6aecd9180e02(UToolMenu* PhysicsMenu)
```

Лямбда AST · строки 524–569

```
523 Захват лямбды — []
525 Объявляет — TSharedPtr<FPhysicsControlAssetEditor> PhysicsControlAssetEditor = PhysicsControlAssetEditor::GetPhysicsControlAssetEditorFromToolContext(PhysicsMenu->Context);
527 Если (PhysicsControlAssetEditor)
529   Объявляет — FToolMenuSection& Section = PhysicsMenu->AddSection( "AnimViewportPhysicsMenu", LOCTEXT("ViewMenu_AnimViewportPhysicsMenu", "Physics Menu"));
532   Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
535   Объявляет — FDetailsViewArgs DetailsViewArgs;
536   Записывает в DetailsViewArgs.bAllowSearch значение false
537   Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
542   Вызывает DetailsViewArgs.ShouldForceHideProperty.BindLambda([](const TSharedRef<IPropertyHandle>& PropertyNode)->bool { const FName PropertyName = PropertyNode->GetProperty()->GetFName(); if (PropertyName == GET_MEMBER_NAME_CHECKED(UPhysicsAssetEditorOptions, PhysicsBlend) || PropertyName == GET_MEMBER_NAME_CHECKED(UPhysicsAssetEditorOptions, bRenderOnlySelectedConstraints) || PropertyName == GET_MEMBER_NAME_CHECKED(UPhysicsAssetEditorOptions, bUpdateJointsFromAnimation) || PropertyName == GET_MEMBER_NAME_CHECKED(UPhysicsAssetEditorOptions, PhysicsUpdateMode)) { return true; } return false; })
556   Объявляет — TSharedPtr<IDetailsView> OptionsDetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
557   Вызывает OptionsDetailsView->SetObject(PhysicsControlAssetEditor->GetEditorData()->EditorOptions)
558   Вызывает OptionsDetailsView->OnFinishedChangingProperties().AddLambda( [WeakPhysicsControlAssetEditor = PhysicsControlAssetEditor.ToWeakPtr()](const FPropertyChangedEvent& InEvent) { if (TSharedPtr<FPhysicsControlAssetEditor> Editor = WeakPhysicsControlAssetEditor.Pin()) { Editor->GetEditorData()->EditorOptions->SaveConfig(); } })
567   Вызывает Section.AddEntry(FToolMenuEntry::InitWidget("PhysicsEditorOptions", OptionsDetailsView.ToSharedRef(), FText()))
```

<a id="sym-83692"></a>

## FPhysicsControlAssetEditor::ExtendViewportMenus::__anon6aecd9180e02::__anon6aecd9180f02

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 543 · function

```
bool FPhysicsControlAssetEditor::ExtendViewportMenus::__anon6aecd9180e02::__anon6aecd9180f02(const TSharedRef<IPropertyHandle>& PropertyNode)
```

Лямбда AST · строки 543–553

```
542 Захват лямбды — []
544 Объявляет — const FName PropertyName = PropertyNode->GetProperty()->GetFName();
545 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UPhysicsAssetEditorOptions, PhysicsBlend) || PropertyName == GET_MEMBER_NAME_CHECKED(UPhysicsAssetEditorOptions, bRenderOnlySelectedConstraints) || PropertyName == GET_MEMBER_NAME_CHECKED(UPhysicsAssetEditorOptions, bUpdateJointsFromAnimation) || PropertyName == GET_MEMBER_NAME_CHECKED(UPhysicsAssetEditorOptions, PhysicsUpdateMode))
550   Возвращает true
552 Возвращает false
```

<a id="sym-83693"></a>

## FPhysicsControlAssetEditor::ExtendViewportMenus::__anon6aecd9180e02::__anon6aecd9181002

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 560 · function

```
FPhysicsControlAssetEditor::ExtendViewportMenus::__anon6aecd9180e02::__anon6aecd9181002(const FPropertyChangedEvent& InEvent)
```

Лямбда AST · строки 560–565

```
559 Захват лямбды — [WeakPhysicsControlAssetEditor = PhysicsControlAssetEditor.ToWeakPtr()]
561 Если (TSharedPtr<FPhysicsControlAssetEditor> Editor = WeakPhysicsControlAssetEditor.Pin())
563   Вызывает Editor->GetEditorData()->EditorOptions->SaveConfig()
```

<a id="sym-83694"></a>

## FPhysicsControlAssetEditor::OnCompile

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 573 · function

```
void FPhysicsControlAssetEditor::OnCompile()
```

Передаёт управление EditorData->PhysicsControlAsset->Compile без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 573–576

```
575 Вызывает EditorData->PhysicsControlAsset->Compile()
```

<a id="sym-83695"></a>

## FPhysicsControlAssetEditor::IsCompilationNeeded

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 579 · function

```
bool FPhysicsControlAssetEditor::IsCompilationNeeded()
```

Возвращает результат EditorData->PhysicsControlAsset->IsCompilationNeeded без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 579–582

```
581 Возвращает EditorData->PhysicsControlAsset->IsCompilationNeeded()
```

<a id="sym-83696"></a>

## FPhysicsControlAssetEditor::OnToggleSimulation

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 585 · function

```
void FPhysicsControlAssetEditor::OnToggleSimulation()
```

AST · строки 585–599

```
587 Объявляет — static const float PrevMaxFPS = GEngine->GetMaxFPS();
589 Если (!EditorData->bRunningSimulation)
591   Вызывает GEngine->SetMaxFPS((float)EditorData->EditorOptions->MaxFPS)
593 Иначе
595   Вызывает GEngine->SetMaxFPS(PrevMaxFPS)
598 Вызывает EditorData->ToggleSimulation()
```

<a id="sym-83697"></a>

## FPhysicsControlAssetEditor::RecreateControlsAndModifiers

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 602 · function

```
void FPhysicsControlAssetEditor::RecreateControlsAndModifiers()
```

Передаёт управление EditorData->RecreateControlsAndModifiers без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 602–605

```
604 Вызывает EditorData->RecreateControlsAndModifiers()
```

<a id="sym-83698"></a>

## FPhysicsControlAssetEditor::OnToggleSimulationNoGravity

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 608 · function

```
void FPhysicsControlAssetEditor::OnToggleSimulationNoGravity()
```

AST · строки 608–611

```
610 Записывает в EditorData->bNoGravitySimulation значение !EditorData->bNoGravitySimulation
```

<a id="sym-83699"></a>

## FPhysicsControlAssetEditor::IsNoGravitySimulationEnabled

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 614 · function

```
bool FPhysicsControlAssetEditor::IsNoGravitySimulationEnabled() const
```

AST · строки 614–617

```
616 Возвращает EditorData->bNoGravitySimulation
```

<a id="sym-83700"></a>

## FPhysicsControlAssetEditor::OnToggleSimulationFloorCollision

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 620 · function

```
void FPhysicsControlAssetEditor::OnToggleSimulationFloorCollision()
```

AST · строки 620–645

```
622 Если (EditorData && EditorData->EditorOptions)
624   Записывает в EditorData->EditorOptions->bSimulationFloorCollisionEnabled значение !EditorData->EditorOptions->bSimulationFloorCollisionEnabled
627   Если (PersonaToolkit)
629     Объявляет — TSharedRef<IPersonaPreviewScene> PersonaPreviewScene = PersonaToolkit->GetPreviewScene();
631     Если (UStaticMeshComponent* FloorMeshComponent = const_cast<UStaticMeshComponent*>(PersonaPreviewScene->GetFloorMeshComponent()))
634       Если (EditorData->EditorOptions->bSimulationFloorCollisionEnabled)
636         Вызывает FloorMeshComponent->SetCollisionEnabled(ECollisionEnabled::QueryAndPhysics)
638       Иначе
640         Вызывает FloorMeshComponent->SetCollisionEnabled(ECollisionEnabled::NoCollision)
```

<a id="sym-83701"></a>

## FPhysicsControlAssetEditor::IsSimulationFloorCollisionEnabled

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 648 · function

```
bool FPhysicsControlAssetEditor::IsSimulationFloorCollisionEnabled() const
```

AST · строки 648–651

```
650 Возвращает EditorData && EditorData->EditorOptions && EditorData->EditorOptions->bSimulationFloorCollisionEnabled
```

<a id="sym-83702"></a>

## FPhysicsControlAssetEditor::OnMeshRenderingMode

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 654 · function

```
void FPhysicsControlAssetEditor::OnMeshRenderingMode(EPhysicsAssetEditorMeshViewMode Mode,bool bSimulation)
```

AST · строки 654–671

```
656 Если (bSimulation)
658   Записывает в EditorData->EditorOptions->SimulationMeshViewMode значение Mode
660 Иначе
662   Записывает в EditorData->EditorOptions->MeshViewMode значение Mode
665 Вызывает EditorData->EditorOptions->SaveConfig()
670 Вызывает RefreshPreviewViewport()
```

<a id="sym-83703"></a>

## FPhysicsControlAssetEditor::IsMeshRenderingMode

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 674 · function

```
bool FPhysicsControlAssetEditor::IsMeshRenderingMode(EPhysicsAssetEditorMeshViewMode Mode,bool bSimulation) const
```

AST · строки 674–677

```
676 Возвращает Mode == EditorData->GetCurrentMeshViewMode(bSimulation)
```

<a id="sym-83704"></a>

## FPhysicsControlAssetEditor::OnCollisionRenderingMode

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 680 · function

```
void FPhysicsControlAssetEditor::OnCollisionRenderingMode(EPhysicsAssetEditorCollisionViewMode Mode,bool bSimulation)
```

AST · строки 680–692

```
682 Если (bSimulation)
684   Записывает в EditorData->EditorOptions->SimulationCollisionViewMode значение Mode
686 Иначе
688   Записывает в EditorData->EditorOptions->CollisionViewMode значение Mode
690 Вызывает EditorData->EditorOptions->SaveConfig()
691 Вызывает RefreshPreviewViewport()
```

<a id="sym-83705"></a>

## FPhysicsControlAssetEditor::IsCollisionRenderingMode

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 695 · function

```
bool FPhysicsControlAssetEditor::IsCollisionRenderingMode(EPhysicsAssetEditorCollisionViewMode Mode,bool bSimulation) const
```

AST · строки 695–699

```
698 Возвращает Mode == EditorData->GetCurrentCollisionViewMode(bSimulation)
```

<a id="sym-83706"></a>

## FPhysicsControlAssetEditor::OnConstraintRenderingMode

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 702 · function

```
void FPhysicsControlAssetEditor::OnConstraintRenderingMode(EPhysicsAssetEditorConstraintViewMode Mode,bool bSimulation)
```

AST · строки 702–716

```
704 Если (bSimulation)
706   Записывает в EditorData->EditorOptions->SimulationConstraintViewMode значение Mode
708 Иначе
710   Записывает в EditorData->EditorOptions->ConstraintViewMode значение Mode
713 Вызывает EditorData->EditorOptions->SaveConfig()
715 Вызывает RefreshPreviewViewport()
```

<a id="sym-83707"></a>

## FPhysicsControlAssetEditor::IsConstraintRenderingMode

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 719 · function

```
bool FPhysicsControlAssetEditor::IsConstraintRenderingMode(EPhysicsAssetEditorConstraintViewMode Mode,bool bSimulation) const
```

AST · строки 719–723

```
722 Возвращает Mode == EditorData->GetCurrentConstraintViewMode(bSimulation)
```

<a id="sym-83708"></a>

## FPhysicsControlAssetEditor::ToggleDrawViolatedLimits

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 726 · function

```
void FPhysicsControlAssetEditor::ToggleDrawViolatedLimits()
```

AST · строки 726–731

```
728 Записывает в EditorData->EditorOptions->bDrawViolatedLimits значение !EditorData->EditorOptions->bDrawViolatedLimits
729 Вызывает EditorData->EditorOptions->SaveConfig()
730 Вызывает RefreshPreviewViewport()
```

<a id="sym-83709"></a>

## FPhysicsControlAssetEditor::IsDrawingViolatedLimits

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 734 · function

```
bool FPhysicsControlAssetEditor::IsDrawingViolatedLimits() const
```

AST · строки 734–737

```
736 Возвращает EditorData->EditorOptions->bDrawViolatedLimits
```

<a id="sym-83710"></a>

## FPhysicsControlAssetEditor::IsRunningSimulation

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 740 · function

```
bool FPhysicsControlAssetEditor::IsRunningSimulation() const
```

AST · строки 740–743

```
742 Возвращает EditorData->bRunningSimulation
```

<a id="sym-83711"></a>

## FPhysicsControlAssetEditor::IsNotRunningSimulation

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 746 · function

```
bool FPhysicsControlAssetEditor::IsNotRunningSimulation() const
```

Возвращает результат применения оператора ! к EditorData->bRunningSimulation.

AST · строки 746–749

```
748 Возвращает !EditorData->bRunningSimulation
```

<a id="sym-83712"></a>

## FPhysicsControlAssetEditor::BindCommands

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 752 · function

```
void FPhysicsControlAssetEditor::BindCommands()
```

AST · строки 752–933

```
754 Объявляет — const FPhysicsControlAssetEditorCommands& Commands = FPhysicsControlAssetEditorCommands::Get();
756 Вызывает ToolkitCommands->MapAction( Commands.Compile, FExecuteAction::CreateSP(this, &FPhysicsControlAssetEditor::OnCompile), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPhysicsControlAssetEditor::IsCompilationNeeded))
762 Вызывает ToolkitCommands->MapAction( Commands.Simulation, FExecuteAction::CreateSP(this, &FPhysicsControlAssetEditor::OnToggleSimulation), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPhysicsControlAssetEditor::IsRunningSimulation))
768 Вызывает ToolkitCommands->MapAction( Commands.SimulationNoGravity, FExecuteAction::CreateSP(this, &FPhysicsControlAssetEditor::OnToggleSimulationNoGravity), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPhysicsControlAssetEditor::IsNoGravitySimulationEnabled))
774 Вызывает ToolkitCommands->MapAction( Commands.SimulationFloorCollision, FExecuteAction::CreateSP(this, &FPhysicsControlAssetEditor::OnToggleSimulationFloorCollision), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPhysicsControlAssetEditor::IsSimulationFloorCollisionEnabled))
781 Записывает в ViewportCommandList значение MakeShared<FUICommandList_Pinnable>()
783 Вызывает ViewportCommandList->BeginGroup(TEXT("MeshRenderingMode"))
785 Вызывает ViewportCommandList->MapAction( Commands.MeshRenderingMode_Solid, FExecuteAction::CreateSP(this, &FPhysicsControlAssetEditor::OnMeshRenderingMode, EPhysicsAssetEditorMeshViewMode::Solid, false), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPhysicsControlAssetEditor::IsMeshRenderingMode, EPhysicsAssetEditorMeshViewMode::Solid, false))
791 Вызывает ViewportCommandList->MapAction( Commands.MeshRenderingMode_Wireframe, FExecuteAction::CreateSP(this, &FPhysicsControlAssetEditor::OnMeshRenderingMode, EPhysicsAssetEditorMeshViewMode::Wireframe, false), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPhysicsControlAssetEditor::IsMeshRenderingMode, EPhysicsAssetEditorMeshViewMode::Wireframe, false))
797 Вызывает ViewportCommandList->MapAction( Commands.MeshRenderingMode_None, FExecuteAction::CreateSP(this, &FPhysicsControlAssetEditor::OnMeshRenderingMode, EPhysicsAssetEditorMeshViewMode::None, false), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPhysicsControlAssetEditor::IsMeshRenderingMode, EPhysicsAssetEditorMeshViewMode::None, false))
803 Вызывает ViewportCommandList->EndGroup()
805 Вызывает ViewportCommandList->BeginGroup(TEXT("CollisionRenderingMode"))
807 Вызывает ViewportCommandList->MapAction( Commands.CollisionRenderingMode_Solid, FExecuteAction::CreateSP(this, &FPhysicsControlAssetEditor::OnCollisionRenderingMode, EPhysicsAssetEditorCollisionViewMode::Solid, false), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPhysicsControlAssetEditor::IsCollisionRenderingMode, EPhysicsAssetEditorCollisionViewMode::Solid, false))
813 Вызывает ViewportCommandList->MapAction( Commands.CollisionRenderingMode_Wireframe, FExecuteAction::CreateSP(this, &FPhysicsControlAssetEditor::OnCollisionRenderingMode, EPhysicsAssetEditorCollisionViewMode::Wireframe, false), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPhysicsControlAssetEditor::IsCollisionRenderingMode, EPhysicsAssetEditorCollisionViewMode::Wireframe, false))
819 Вызывает ViewportCommandList->MapAction( Commands.CollisionRenderingMode_SolidWireframe, FExecuteAction::CreateSP(this, &FPhysicsControlAssetEditor::OnCollisionRenderingMode, EPhysicsAssetEditorCollisionViewMode::SolidWireframe, false), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPhysicsControlAssetEditor::IsCollisionRenderingMode, EPhysicsAssetEditorCollisionViewMode::SolidWireframe, false))
825 Вызывает ViewportCommandList->MapAction( Commands.CollisionRenderingMode_None, FExecuteAction::CreateSP(this, &FPhysicsControlAssetEditor::OnCollisionRenderingMode, EPhysicsAssetEditorCollisionViewMode::None, false), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPhysicsControlAssetEditor::IsCollisionRenderingMode, EPhysicsAssetEditorCollisionViewMode::None, false))
831 Вызывает ViewportCommandList->EndGroup()
833 Вызывает ViewportCommandList->BeginGroup(TEXT("ConstraintRenderingMode"))
835 Вызывает ViewportCommandList->MapAction( Commands.ConstraintRenderingMode_None, FExecuteAction::CreateSP(this, &FPhysicsControlAssetEditor::OnConstraintRenderingMode, EPhysicsAssetEditorConstraintViewMode::None, false), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPhysicsControlAssetEditor::IsConstraintRenderingMode, EPhysicsAssetEditorConstraintViewMode::None, false))
841 Вызывает ViewportCommandList->MapAction( Commands.ConstraintRenderingMode_AllPositions, FExecuteAction::CreateSP(this, &FPhysicsControlAssetEditor::OnConstraintRenderingMode, EPhysicsAssetEditorConstraintViewMode::AllPositions, false), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPhysicsControlAssetEditor::IsConstraintRenderingMode, EPhysicsAssetEditorConstraintViewMode::AllPositions, false))
847 Вызывает ViewportCommandList->MapAction( Commands.ConstraintRenderingMode_AllLimits, FExecuteAction::CreateSP(this, &FPhysicsControlAssetEditor::OnConstraintRenderingMode, EPhysicsAssetEditorConstraintViewMode::AllLimits, false), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPhysicsControlAssetEditor::IsConstraintRenderingMode, EPhysicsAssetEditorConstraintViewMode::AllLimits, false))
853 Вызывает ViewportCommandList->EndGroup()
855 Вызывает ViewportCommandList->BeginGroup(TEXT("MeshRenderingMode_Simulation"))
857 Вызывает ViewportCommandList->MapAction( Commands.MeshRenderingMode_Simulation_Solid, FExecuteAction::CreateSP(this, &FPhysicsControlAssetEditor::OnMeshRenderingMode, EPhysicsAssetEditorMeshViewMode::Solid, true), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPhysicsControlAssetEditor::IsMeshRenderingMode, EPhysicsAssetEditorMeshViewMode::Solid, true))
863 Вызывает ViewportCommandList->MapAction( Commands.MeshRenderingMode_Simulation_Wireframe, FExecuteAction::CreateSP(this, &FPhysicsControlAssetEditor::OnMeshRenderingMode, EPhysicsAssetEditorMeshViewMode::Wireframe, true), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPhysicsControlAssetEditor::IsMeshRenderingMode, EPhysicsAssetEditorMeshViewMode::Wireframe, true))
869 Вызывает ViewportCommandList->MapAction( Commands.MeshRenderingMode_Simulation_None, FExecuteAction::CreateSP(this, &FPhysicsControlAssetEditor::OnMeshRenderingMode, EPhysicsAssetEditorMeshViewMode::None, true), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPhysicsControlAssetEditor::IsMeshRenderingMode, EPhysicsAssetEditorMeshViewMode::None, true))
875 Вызывает ViewportCommandList->EndGroup()
877 Вызывает ViewportCommandList->BeginGroup(TEXT("CollisionRenderingMode_Simulation"))
879 Вызывает ViewportCommandList->MapAction( Commands.CollisionRenderingMode_Simulation_Solid, FExecuteAction::CreateSP(this, &FPhysicsControlAssetEditor::OnCollisionRenderingMode, EPhysicsAssetEditorCollisionViewMode::Solid, true), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPhysicsControlAssetEditor::IsCollisionRenderingMode, EPhysicsAssetEditorCollisionViewMode::Solid, true))
885 Вызывает ViewportCommandList->MapAction( Commands.CollisionRenderingMode_Simulation_Wireframe, FExecuteAction::CreateSP(this, &FPhysicsControlAssetEditor::OnCollisionRenderingMode, EPhysicsAssetEditorCollisionViewMode::Wireframe, true), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPhysicsControlAssetEditor::IsCollisionRenderingMode, EPhysicsAssetEditorCollisionViewMode::Wireframe, true))
891 Вызывает ViewportCommandList->MapAction( Commands.CollisionRenderingMode_Simulation_SolidWireframe, FExecuteAction::CreateSP(this, &FPhysicsControlAssetEditor::OnCollisionRenderingMode, EPhysicsAssetEditorCollisionViewMode::SolidWireframe, true), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPhysicsControlAssetEditor::IsCollisionRenderingMode, EPhysicsAssetEditorCollisionViewMode::SolidWireframe, true))
897 Вызывает ViewportCommandList->MapAction( Commands.CollisionRenderingMode_Simulation_None, FExecuteAction::CreateSP(this, &FPhysicsControlAssetEditor::OnCollisionRenderingMode, EPhysicsAssetEditorCollisionViewMode::None, true), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPhysicsControlAssetEditor::IsCollisionRenderingMode, EPhysicsAssetEditorCollisionViewMode::None, true))
903 Вызывает ViewportCommandList->EndGroup()
905 Вызывает ViewportCommandList->BeginGroup(TEXT("ConstraintRenderingMode_Simulation"))
907 Вызывает ViewportCommandList->MapAction( Commands.ConstraintRenderingMode_Simulation_None, FExecuteAction::CreateSP(this, &FPhysicsControlAssetEditor::OnConstraintRenderingMode, EPhysicsAssetEditorConstraintViewMode::None, true), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPhysicsControlAssetEditor::IsConstraintRenderingMode, EPhysicsAssetEditorConstraintViewMode::None, true))
913 Вызывает ViewportCommandList->MapAction( Commands.ConstraintRenderingMode_Simulation_AllPositions, FExecuteAction::CreateSP(this, &FPhysicsControlAssetEditor::OnConstraintRenderingMode, EPhysicsAssetEditorConstraintViewMode::AllPositions, true), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPhysicsControlAssetEditor::IsConstraintRenderingMode, EPhysicsAssetEditorConstraintViewMode::AllPositions, true))
919 Вызывает ViewportCommandList->MapAction( Commands.ConstraintRenderingMode_Simulation_AllLimits, FExecuteAction::CreateSP(this, &FPhysicsControlAssetEditor::OnConstraintRenderingMode, EPhysicsAssetEditorConstraintViewMode::AllLimits, true), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPhysicsControlAssetEditor::IsConstraintRenderingMode, EPhysicsAssetEditorConstraintViewMode::AllLimits, true))
925 Вызывает ViewportCommandList->EndGroup()
927 Вызывает ViewportCommandList->MapAction( Commands.DrawViolatedLimits, FExecuteAction::CreateSP(this, &FPhysicsControlAssetEditor::ToggleDrawViolatedLimits), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPhysicsControlAssetEditor::IsDrawingViolatedLimits))
```

<a id="sym-83713"></a>

## FPhysicsControlAssetEditor::BuildMenuWidgetBody

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 936 · function

```
void FPhysicsControlAssetEditor::BuildMenuWidgetBody(FMenuBuilder & InMenuBuilder)
```

AST · строки 936–939

```
937 Пустое тело функции.
```

<a id="sym-83714"></a>

## FPhysicsControlAssetEditor::BuildMenuWidgetSelection

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 943 · function

```
void FPhysicsControlAssetEditor::BuildMenuWidgetSelection(FMenuBuilder & InMenuBuilder)
```

AST · строки 943–956

```
945 Вызывает InMenuBuilder.PushCommandList(GetToolkitCommands())
947 Объявляет — const FPhysicsControlAssetEditorCommands& Commands = FPhysicsControlAssetEditorCommands::Get();
949 Вызывает InMenuBuilder.BeginSection("Selection", LOCTEXT("Selection", "Selection"))
950 Вызывает InMenuBuilder.AddMenuEntry(Commands.SelectAllBodies)
951 Вызывает InMenuBuilder.AddMenuEntry(Commands.SelectSimulatedBodies)
952 Вызывает InMenuBuilder.AddMenuEntry(Commands.SelectKinematicBodies)
953 Вызывает InMenuBuilder.EndSection()
955 Вызывает InMenuBuilder.PopCommandList()
```

<a id="sym-83715"></a>

## FPhysicsControlAssetEditor::HandleSelectionChanged

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 961 · function

```
void FPhysicsControlAssetEditor::HandleSelectionChanged(const TArrayView<TSharedPtr<ISkeletonTreeItem>> & InSelectedItems,ESelectInfo::Type InSelectInfo)
```

AST · строки 961–983

```
964 Если (!bSelecting)
966   Объявляет — TGuardValue<bool> RecursionGuard(bSelecting, true);
970   Объявляет — TArray<UObject*> Objects;
971   Вызывает Algo::TransformIf(InSelectedItems, Objects, [](const TSharedPtr<ISkeletonTreeItem>& InItem) { return InItem->GetObject() != nullptr; }, [](const TSharedPtr<ISkeletonTreeItem>& InItem) { return InItem->GetObject(); } )
978   Если (DetailsView.IsValid())
980     Вызывает DetailsView->SetObjects(Objects)
```

<a id="sym-83716"></a>

## FPhysicsControlAssetEditor::HandleSelectionChanged::__anon6aecd9181102

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 972 · function

```
FPhysicsControlAssetEditor::HandleSelectionChanged::__anon6aecd9181102(const TSharedPtr<ISkeletonTreeItem>& InItem)
```

Лямбда AST · строки 972–973

```
972 Захват лямбды — []
973 Возвращает InItem->GetObject() != nullptr
```

<a id="sym-83717"></a>

## FPhysicsControlAssetEditor::HandleSelectionChanged::__anon6aecd9181202

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 974 · function

```
FPhysicsControlAssetEditor::HandleSelectionChanged::__anon6aecd9181202(const TSharedPtr<ISkeletonTreeItem>& InItem)
```

Лямбда AST · строки 974–975

```
974 Захват лямбды — []
975 Возвращает InItem->GetObject()
```

<a id="sym-83718"></a>

## FPhysicsControlAssetEditor::HandleGetFilterLabel

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 986 · function

```
void FPhysicsControlAssetEditor::HandleGetFilterLabel(TArray<FText> & InOutItems) const
```

AST · строки 986–1002

```
988 Если (!SkeletonTreeBuilder.IsValid())
990   Завершает вызов без значения
993 Если (SkeletonTreeBuilder->bShowBodies)
995   Вызывает InOutItems.Add(LOCTEXT("BodiesFilterLabel", "Bodies"))
998 Если (SkeletonTreeBuilder->bShowPrimitives)
1000   Вызывает InOutItems.Add(LOCTEXT("PrimitivesFilterLabel", "Primitives"))
```

<a id="sym-83719"></a>

## FPhysicsControlAssetEditor::HandleExtendFilterMenu

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 1006 · function

```
void FPhysicsControlAssetEditor::HandleExtendFilterMenu(FMenuBuilder & InMenuBuilder)
```

AST · строки 1006–1008

```
1007 Пустое тело функции.
```

<a id="sym-83720"></a>

## FPhysicsControlAssetEditor::HandleExtendContextMenu

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 1012 · function

```
void FPhysicsControlAssetEditor::HandleExtendContextMenu(FMenuBuilder & InMenuBuilder)
```

AST · строки 1012–1022

```
1014 Объявляет — TArray<TSharedPtr<ISkeletonTreeItem>> SelectedItems = SkeletonTree->GetSelectedItems();
1015 Объявляет — FSkeletonTreeSelection Selection(SelectedItems);
1017 Объявляет — TArray<TSharedPtr<FSkeletonTreePhysicsControlBodyItem>> SelectedBodies = Selection.GetSelectedItems<FSkeletonTreePhysicsControlBodyItem>();
1019 Объявляет — TArray<TSharedPtr<FSkeletonTreePhysicsControlShapeItem>> SelectedShapes = Selection.GetSelectedItems<FSkeletonTreePhysicsControlShapeItem>();
1021 Объявляет — TArray<TSharedPtr<ISkeletonTreeItem>> SelectedBones = Selection.GetSelectedItemsByTypeId("FSkeletonTreeBoneItem");
```

<a id="sym-83721"></a>

## FPhysicsControlAssetEditor::RegisterTabSpawners

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 1026 · function

```
void FPhysicsControlAssetEditor::RegisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 1026–1031

```
1028 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory( LOCTEXT("WorkspaceMenu_PhysicsControlAssetEditor", "PhysicsControlAssetEditor"))
1030 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
```

<a id="sym-83722"></a>

## FPhysicsControlAssetEditor::UnregisterTabSpawners

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 1034 · function

```
void FPhysicsControlAssetEditor::UnregisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

Передаёт управление FAssetEditorToolkit::UnregisterTabSpawners с аргументами InTabManager. Сам вызов записан как отдельная инструкция.

AST · строки 1034–1037

```
1036 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
```

<a id="sym-83723"></a>

## FPhysicsControlAssetEditor::GetToolkitFName

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 1040 · function

```
FName FPhysicsControlAssetEditor::GetToolkitFName() const
```

Возвращает результат FName с аргументами "PhysicsControlAssetEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1040–1043

```
1042 Возвращает FName("PhysicsControlAssetEditor")
```

<a id="sym-83724"></a>

## FPhysicsControlAssetEditor::GetBaseToolkitName

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 1046 · function

```
FText FPhysicsControlAssetEditor::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "PhysicsControlAssetEditorAppLabel", "Physics Control Asset Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1046–1049

```
1048 Возвращает LOCTEXT("PhysicsControlAssetEditorAppLabel", "Physics Control Asset Editor")
```

<a id="sym-83725"></a>

## FPhysicsControlAssetEditor::GetToolkitName

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 1052 · function

```
FText FPhysicsControlAssetEditor::GetToolkitName() const
```

AST · строки 1052–1057

```
1054 Объявляет — FFormatNamedArguments Args;
1055 Вызывает Args.Add(TEXT("AssetName"), FText::FromString(EditorData->PhysicsControlAsset->GetName()))
1056 Возвращает FText::Format(LOCTEXT("PhysicsControlAssetEditorName", "{AssetName}"), Args)
```

<a id="sym-83726"></a>

## FPhysicsControlAssetEditor::GetWorldCentricTabColorScale

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 1060 · function

```
FLinearColor FPhysicsControlAssetEditor::GetWorldCentricTabColorScale() const
```

AST · строки 1060–1063

```
1062 Возвращает FLinearColor::White
```

<a id="sym-83727"></a>

## FPhysicsControlAssetEditor::GetWorldCentricTabPrefix

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 1066 · function

```
FString FPhysicsControlAssetEditor::GetWorldCentricTabPrefix() const
```

Возвращает результат TEXT с аргументами "PhysicsControlAssetEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1066–1069

```
1068 Возвращает TEXT("PhysicsControlAssetEditor")
```

<a id="sym-83728"></a>

## FPhysicsControlAssetEditor::AddReferencedObjects

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 1072 · function

```
void FPhysicsControlAssetEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление EditorData->AddReferencedObjects с аргументами Collector. Сам вызов записан как отдельная инструкция.

AST · строки 1072–1075

```
1074 Вызывает EditorData->AddReferencedObjects(Collector)
```

<a id="sym-83729"></a>

## FPhysicsControlAssetEditor::Tick

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 1078 · function

```
void FPhysicsControlAssetEditor::Tick(float DeltaTime)
```

AST · строки 1078–1081

```
1080 Вызывает GetPersonaToolkit()->GetPreviewScene()->InvalidateViews()
```

<a id="sym-83730"></a>

## FPhysicsControlAssetEditor::GetStatId

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 1084 · function

```
TStatId FPhysicsControlAssetEditor::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FPhysicsControlAssetEditor, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 1084–1087

```
1086 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FPhysicsControlAssetEditor, STATGROUP_Tickables)
```

<a id="sym-83731"></a>

## FPhysicsControlAssetEditor::GetPersonaToolkit

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 1090 · function

```
TSharedRef<IPersonaToolkit> FPhysicsControlAssetEditor::GetPersonaToolkit() const
```

Возвращает результат PersonaToolkit.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1090–1093

```
1092 Возвращает PersonaToolkit.ToSharedRef()
```

<a id="sym-83732"></a>

## FPhysicsControlAssetEditor::HandlePreviewSceneCreated

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 1101 · function

```
void FPhysicsControlAssetEditor::HandlePreviewSceneCreated(const TSharedRef<IPersonaPreviewScene> & InPersonaPreviewScene)
```

AST · строки 1101–1143

```
1104 Записывает в EditorData->PreviewScene значение InPersonaPreviewScene
1106 Объявляет — AAnimationEditorPreviewActor* Actor = InPersonaPreviewScene->GetWorld()->SpawnActor<AAnimationEditorPreviewActor>( AAnimationEditorPreviewActor::StaticClass(), FTransform::Identity);
1108 Вызывает Actor->SetFlags(RF_Transient)
1109 Вызывает InPersonaPreviewScene->SetActor(Actor)
1112 Записывает в EditorData->EditorSkelComp значение NewObject<UPhysicsControlAssetEditorSkeletalMeshComponent>(Actor)
1113 Вызывает EditorData->EditorSkelComp->SetCollisionEnabled(ECollisionEnabled::QueryAndPhysics)
1114 Записывает в EditorData->EditorSkelComp->EditorData значение EditorData
1115 Вызывает EditorData->EditorSkelComp->SetSkeletalMesh(EditorData->PhysicsControlAsset->GetPreviewMesh())
1116 Вызывает EditorData->EditorSkelComp->SetPhysicsAsset(EditorData->PhysicsControlAsset->GetPhysicsAsset(), true)
1117 Вызывает EditorData->EditorSkelComp->SetDisablePostProcessBlueprint(true)
1118 Вызывает EditorData->EditorSkelComp->Stop()
1120 Записывает в EditorData->EditorSkelComp->bSelectable значение false
1123 Вызывает Actor->SetRootComponent(EditorData->EditorSkelComp)
1127 Объявляет — USkeletalMesh* Mesh = EditorData->PhysicsControlAsset->GetPreviewMesh();
1128 Вызывает EditorData->EditorSkelComp->SetSkeletalMesh(Mesh)
1131 Вызывает InPersonaPreviewScene->SetPreviewMeshComponent(EditorData->EditorSkelComp)
1132 Вызывает InPersonaPreviewScene->SetAllowMeshHitProxies(false)
1133 Вызывает InPersonaPreviewScene->SetAdditionalMeshesSelectable(false)
1134 Вызывает InPersonaPreviewScene->SetPreviewMesh(Mesh)
1135 Вызывает InPersonaPreviewScene->AddComponent(EditorData->EditorSkelComp, FTransform::Identity)
1137 Записывает в EditorData->PhysicsControlComponent значение NewObject<UPhysicsControlComponent>(Actor)
1138 Вызывает InPersonaPreviewScene->AddComponent(EditorData->PhysicsControlComponent, FTransform::Identity)
1141 Вызывает EditorData->MouseHandle->RegisterComponentWithWorld(InPersonaPreviewScene->GetWorld())
1142 Вызывает EditorData->EnableSimulation(false)
```

<a id="sym-83733"></a>

## FPhysicsControlAssetEditor::HandleViewportCreated

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 1146 · function

```
void FPhysicsControlAssetEditor::HandleViewportCreated(const TSharedRef<IPersonaViewport> & InPersonaViewport)
```

AST · строки 1146–1158

```
1148 Записывает в PersonaViewport значение InPersonaViewport
1149 Вызывает InPersonaViewport.Get().GetPinnedCommandList()->BindCommandList(ViewportCommandList.ToSharedRef())
1150 Вызывает InPersonaViewport.Get().GetPinnedCommandList()->RegisterCustomWidget( IPinnedCommandList::FOnGenerateCustomWidget::CreateSP( this, &FPhysicsControlAssetEditor::MakeConstraintScaleWidget), TEXT("ConstraintScaleWidget"), LOCTEXT("ConstraintScaleLabel", "Constraint Scale"))
1154 Вызывает InPersonaViewport.Get().GetPinnedCommandList()->RegisterCustomWidget( IPinnedCommandList::FOnGenerateCustomWidget::CreateSP( this, &FPhysicsControlAssetEditor::MakeCollisionOpacityWidget), TEXT("CollisionOpacityWidget"), LOCTEXT("CollisionOpacityLabel", "Collision Opacity"))
```

<a id="sym-83734"></a>

## FPhysicsControlAssetEditor::ShowEmptyDetails

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 1161 · function

```
void FPhysicsControlAssetEditor::ShowEmptyDetails() const
```

Передаёт управление DetailsView->SetObject с аргументами EditorData->PhysicsControlAsset. Сам вызов записан как отдельная инструкция.

AST · строки 1161–1164

```
1163 Вызывает DetailsView->SetObject(EditorData->PhysicsControlAsset)
```

<a id="sym-83735"></a>

## FPhysicsControlAssetEditor::HandleDetailsCreated

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 1167 · function

```
void FPhysicsControlAssetEditor::HandleDetailsCreated(const TSharedRef<class IDetailsView> & InDetailsView)
```

AST · строки 1167–1173

```
1169 Записывает в DetailsView значение InDetailsView
1170 Вызывает DetailsView->OnFinishedChangingProperties().AddSP( this, &FPhysicsControlAssetEditor::OnFinishedChangingDetails)
1172 Вызывает ShowEmptyDetails()
```

<a id="sym-83736"></a>

## FPhysicsControlAssetEditor::OnFinishedChangingDetails

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 1176 · function

```
void FPhysicsControlAssetEditor::OnFinishedChangingDetails(const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1176–1186

```
1178 Объявляет — const bool bPreviewMeshChanged = PropertyChangedEvent.GetPropertyName() == UPhysicsControlAsset::GetPreviewMeshPropertyName();
1180 Если (bPreviewMeshChanged)
1182   Объявляет — USkeletalMesh* Mesh = EditorData->PhysicsControlAsset->GetPreviewMesh();
1183   Вызывает EditorData->EditorSkelComp->SetSkeletalMesh(Mesh)
1184   Вызывает EditorData->CachePreviewMesh()
```

<a id="sym-83737"></a>

## FPhysicsControlAssetEditor::RefreshHierarchyTree

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 1189 · function

```
void FPhysicsControlAssetEditor::RefreshHierarchyTree()
```

AST · строки 1189–1195

```
1191 Если (SkeletonTree.IsValid())
1193   Вызывает SkeletonTree->Refresh()
```

<a id="sym-83738"></a>

## FPhysicsControlAssetEditor::RefreshPreviewViewport

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 1198 · function

```
void FPhysicsControlAssetEditor::RefreshPreviewViewport()
```

AST · строки 1198–1204

```
1200 Если (PersonaToolkit.IsValid())
1202   Вызывает PersonaToolkit->GetPreviewScene()->InvalidateViews()
```

<a id="sym-83739"></a>

## FPhysicsControlAssetEditor::InvokeControlProfile

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 1207 · function

```
void FPhysicsControlAssetEditor::InvokeControlProfile(FName ProfileName)
```

AST · строки 1207–1216

```
1210 Объявляет — UPhysicsControlComponent* PCC = GetEditorData()->PhysicsControlComponent.Get();
1211 Если (PCC)
1213   Вызывает PCC->InvokeControlProfile(ProfileName)
1215 Записывает в PreviouslyInvokedControlProfile значение ProfileName
```

<a id="sym-83740"></a>

## FPhysicsControlAssetEditor::ReinvokeControlProfile

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditor.cpp, строка 1219 · function

```
void FPhysicsControlAssetEditor::ReinvokeControlProfile()
```

Передаёт управление InvokeControlProfile с аргументами PreviouslyInvokedControlProfile. Сам вызов записан как отдельная инструкция.

AST · строки 1219–1222

```
1221 Вызывает InvokeControlProfile(PreviouslyInvokedControlProfile)
```

<a id="sym-83741"></a>

## UPhysicsControlAssetEditorAnimInstance::UPhysicsControlAssetEditorAnimInstance

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorAnimInstance.cpp, строка 12 · function

```
UPhysicsControlAssetEditorAnimInstance::UPhysicsControlAssetEditorAnimInstance(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–16

```
13 Инициализирует — : Super(ObjectInitializer)
15 Записывает в bUseMultiThreadedAnimationUpdate значение true
```

<a id="sym-83742"></a>

## UPhysicsControlAssetEditorAnimInstance::CreateAnimInstanceProxy

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorAnimInstance.cpp, строка 18 · function

```
FAnimInstanceProxy * UPhysicsControlAssetEditorAnimInstance::CreateAnimInstanceProxy()
```

AST · строки 18–21

```
20 Возвращает new FPhysicsControlAssetEditorAnimInstanceProxy(this)
```

<a id="sym-83743"></a>

## UPhysicsControlAssetEditorAnimInstance::Grab

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorAnimInstance.cpp, строка 23 · function

```
void UPhysicsControlAssetEditorAnimInstance::Grab(FName InBoneName,const FVector & Location,const FRotator & Rotation,bool bRotationConstrained)
```

AST · строки 23–27

```
25 Объявляет — FPhysicsControlAssetEditorAnimInstanceProxy& Proxy = GetProxyOnGameThread<FPhysicsControlAssetEditorAnimInstanceProxy>();
26 Вызывает Proxy.Grab(InBoneName, Location, Rotation, bRotationConstrained)
```

<a id="sym-83744"></a>

## UPhysicsControlAssetEditorAnimInstance::Ungrab

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorAnimInstance.cpp, строка 29 · function

```
void UPhysicsControlAssetEditorAnimInstance::Ungrab()
```

AST · строки 29–33

```
31 Объявляет — FPhysicsControlAssetEditorAnimInstanceProxy& Proxy = GetProxyOnGameThread<FPhysicsControlAssetEditorAnimInstanceProxy>();
32 Вызывает Proxy.Ungrab()
```

<a id="sym-83745"></a>

## UPhysicsControlAssetEditorAnimInstance::UpdateHandleTransform

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorAnimInstance.cpp, строка 35 · function

```
void UPhysicsControlAssetEditorAnimInstance::UpdateHandleTransform(const FTransform & NewTransform)
```

AST · строки 35–39

```
37 Объявляет — FPhysicsControlAssetEditorAnimInstanceProxy& Proxy = GetProxyOnGameThread<FPhysicsControlAssetEditorAnimInstanceProxy>();
38 Вызывает Proxy.UpdateHandleTransform(NewTransform)
```

<a id="sym-83746"></a>

## UPhysicsControlAssetEditorAnimInstance::UpdateDriveSettings

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorAnimInstance.cpp, строка 41 · function

```
void UPhysicsControlAssetEditorAnimInstance::UpdateDriveSettings(bool bLinearSoft,float LinearStiffness,float LinearDamping)
```

AST · строки 41–45

```
43 Объявляет — FPhysicsControlAssetEditorAnimInstanceProxy& Proxy = GetProxyOnGameThread<FPhysicsControlAssetEditorAnimInstanceProxy>();
44 Вызывает Proxy.UpdateDriveSettings(bLinearSoft, LinearStiffness, LinearDamping)
```

<a id="sym-83747"></a>

## UPhysicsControlAssetEditorAnimInstance::CreateSimulationFloor

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorAnimInstance.cpp, строка 47 · function

```
void UPhysicsControlAssetEditorAnimInstance::CreateSimulationFloor(FBodyInstance * FloorBodyInstance,const FTransform & Transform)
```

AST · строки 47–51

```
49 Объявляет — FPhysicsControlAssetEditorAnimInstanceProxy& Proxy = GetProxyOnGameThread<FPhysicsControlAssetEditorAnimInstanceProxy>();
50 Вызывает Proxy.CreateSimulationFloor(FloorBodyInstance, Transform)
```

<a id="sym-83748"></a>

## UPhysicsControlAssetEditorAnimInstance::Grab

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorAnimInstance.h, строка 20 · prototype

```
void UPhysicsControlAssetEditorAnimInstance::Grab(FName InBoneName,const FVector & Location,const FRotator & Rotation,bool bRotationConstrained)
```

[Разбор связанной реализации](symbols-0084.md#sym-83743)

<a id="sym-83749"></a>

## UPhysicsControlAssetEditorAnimInstance::Ungrab

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorAnimInstance.h, строка 21 · prototype

```
void UPhysicsControlAssetEditorAnimInstance::Ungrab()
```

[Разбор связанной реализации](symbols-0084.md#sym-83744)

<a id="sym-83750"></a>

## UPhysicsControlAssetEditorAnimInstance::UpdateHandleTransform

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorAnimInstance.h, строка 22 · prototype

```
void UPhysicsControlAssetEditorAnimInstance::UpdateHandleTransform(const FTransform & NewTransform)
```

[Разбор связанной реализации](symbols-0084.md#sym-83745)

<a id="sym-83751"></a>

## UPhysicsControlAssetEditorAnimInstance::UpdateDriveSettings

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorAnimInstance.h, строка 23 · prototype

```
void UPhysicsControlAssetEditorAnimInstance::UpdateDriveSettings(bool bLinearSoft,float LinearStiffness,float LinearDamping)
```

[Разбор связанной реализации](symbols-0084.md#sym-83746)

<a id="sym-83752"></a>

## UPhysicsControlAssetEditorAnimInstance::CreateSimulationFloor

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorAnimInstance.h, строка 24 · prototype

```
void UPhysicsControlAssetEditorAnimInstance::CreateSimulationFloor(FBodyInstance * FloorBodyInstance,const FTransform & Transform)
```

[Разбор связанной реализации](symbols-0084.md#sym-83747)

<a id="sym-83753"></a>

## UPhysicsControlAssetEditorAnimInstance::CreateAnimInstanceProxy

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorAnimInstance.h, строка 27 · prototype

```
FAnimInstanceProxy * UPhysicsControlAssetEditorAnimInstance::CreateAnimInstanceProxy()
```

[Разбор связанной реализации](symbols-0084.md#sym-83742)

<a id="sym-83754"></a>

## FPhysicsControlAssetEditorAnimInstanceProxy::FPhysicsControlAssetEditorAnimInstanceProxy

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorAnimInstanceProxy.cpp, строка 14 · function

```
FPhysicsControlAssetEditorAnimInstanceProxy::FPhysicsControlAssetEditorAnimInstanceProxy()
```

AST · строки 14–20

```
15 Инициализирует — : TargetActor(nullptr) , HandleActor(nullptr) , HandleJoint(nullptr) , FloorActor(nullptr)
19 Пустое тело функции.
```

<a id="sym-83755"></a>

## FPhysicsControlAssetEditorAnimInstanceProxy::FPhysicsControlAssetEditorAnimInstanceProxy

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorAnimInstanceProxy.cpp, строка 22 · function

```
FPhysicsControlAssetEditorAnimInstanceProxy::FPhysicsControlAssetEditorAnimInstanceProxy(UAnimInstance * InAnimInstance)
```

AST · строки 22–29

```
23 Инициализирует — : FAnimPreviewInstanceProxy(InAnimInstance) , TargetActor(nullptr) , HandleActor(nullptr) , HandleJoint(nullptr) , FloorActor(nullptr)
28 Пустое тело функции.
```

<a id="sym-83756"></a>

## FPhysicsControlAssetEditorAnimInstanceProxy::~FPhysicsControlAssetEditorAnimInstanceProxy

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorAnimInstanceProxy.cpp, строка 31 · function

```
FPhysicsControlAssetEditorAnimInstanceProxy::~FPhysicsControlAssetEditorAnimInstanceProxy()
```

AST · строки 31–33

```
32 Пустое тело функции.
```

<a id="sym-83757"></a>

## FPhysicsControlAssetEditorAnimInstanceProxy::Initialize

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorAnimInstanceProxy.cpp, строка 35 · function

```
void FPhysicsControlAssetEditorAnimInstanceProxy::Initialize(UAnimInstance * InAnimInstance)
```

AST · строки 35–48

```
37 Вызывает FAnimPreviewInstanceProxy::Initialize(InAnimInstance)
38 Вызывает ConstructNodes()
40 Объявляет — UPhysicsAsset* PhysicsAsset = InAnimInstance->GetSkelMeshComponent()->GetPhysicsAsset();
41 Если (PhysicsAsset != nullptr)
43   Записывает в SolverSettings значение PhysicsAsset->SolverSettings
44   Записывает в SolverIterations значение PhysicsAsset->SolverIterations
47 Записывает в FloorActor значение nullptr
```

<a id="sym-83758"></a>

## FPhysicsControlAssetEditorAnimInstanceProxy::ConstructNodes

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorAnimInstanceProxy.cpp, строка 50 · function

```
void FPhysicsControlAssetEditorAnimInstanceProxy::ConstructNodes()
```

AST · строки 50–56

```
52 Вызывает ComponentToLocalSpace.ComponentPose.SetLinkNode(&RagdollNode)
54 Записывает в RagdollNode.SimulationSpace значение ESimulationSpace::WorldSpace
55 Записывает в RagdollNode.ActualAlpha значение 1.0f
```

<a id="sym-83759"></a>

## FPhysicsControlAssetEditorAnimInstanceProxy::GetCustomRootNode

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorAnimInstanceProxy.cpp, строка 58 · function

```
FAnimNode_Base * FPhysicsControlAssetEditorAnimInstanceProxy::GetCustomRootNode()
```

Применяет унарный оператор & к ComponentToLocalSpace и возвращает результат.

AST · строки 58–61

```
60 Возвращает &ComponentToLocalSpace
```

<a id="sym-83760"></a>

## FPhysicsControlAssetEditorAnimInstanceProxy::GetCustomNodes

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorAnimInstanceProxy.cpp, строка 63 · function

```
void FPhysicsControlAssetEditorAnimInstanceProxy::GetCustomNodes(TArray<FAnimNode_Base * > & OutNodes)
```

AST · строки 63–67

```
65 Вызывает OutNodes.Add(&RagdollNode)
66 Вызывает OutNodes.Add(&ComponentToLocalSpace)
```

<a id="sym-83761"></a>

## FPhysicsControlAssetEditorAnimInstanceProxy::UpdateAnimationNode

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorAnimInstanceProxy.cpp, строка 69 · function

```
void FPhysicsControlAssetEditorAnimInstanceProxy::UpdateAnimationNode(const FAnimationUpdateContext & InContext)
```

AST · строки 69–79

```
71 Если (CurrentAsset != nullptr)
73   Вызывает FAnimPreviewInstanceProxy::UpdateAnimationNode(InContext)
75 Иначе
77   Вызывает ComponentToLocalSpace.Update_AnyThread(InContext)
```

<a id="sym-83762"></a>

## FPhysicsControlAssetEditorAnimInstanceProxy::Evaluate_WithRoot

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorAnimInstanceProxy.cpp, строка 81 · function

```
bool FPhysicsControlAssetEditorAnimInstanceProxy::Evaluate_WithRoot(FPoseContext & Output,FAnimNode_Base * InRootNode)
```

AST · строки 81–111

```
83 Объявляет — ImmediatePhysics::FSimulation* Simulation = RagdollNode.GetSimulation();
84 Если (Simulation != nullptr)
86   Вызывает Simulation->SetSolverSettings( SolverSettings.FixedTimeStep, SolverSettings.CullDistance, SolverSettings.MaxDepenetrationVelocity, SolverSettings.bUseLinearJointSolver, SolverSettings.PositionIterations, SolverSettings.VelocityIterations, SolverSettings.ProjectionIterations, SolverSettings.bUseManifolds)
97 Если (CurrentAsset != nullptr)
99   Возвращает FAnimPreviewInstanceProxy::Evaluate_WithRoot(Output, InRootNode)
101 Иначе
103   Если ((InRootNode != NULL) && (InRootNode == GetRootNode()))
105     Вызывает EvaluationCounter.Increment()
108   Вызывает InRootNode->Evaluate_AnyThread(Output)
109   Возвращает true
```

<a id="sym-83763"></a>

## FPhysicsControlAssetEditorAnimInstanceProxy::AddImpulseAtLocation

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorAnimInstanceProxy.cpp, строка 113 · function

```
void FPhysicsControlAssetEditorAnimInstanceProxy::AddImpulseAtLocation(FVector Impulse,FVector Location,FName BoneName)
```

Передаёт управление RagdollNode.AddImpulseAtLocation с аргументами Impulse, Location, BoneName. Сам вызов записан как отдельная инструкция.

AST · строки 113–116

```
115 Вызывает RagdollNode.AddImpulseAtLocation(Impulse, Location, BoneName)
```

<a id="sym-83764"></a>

## FPhysicsControlAssetEditorAnimInstanceProxy::Grab

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorAnimInstanceProxy.cpp, строка 118 · function

```
void FPhysicsControlAssetEditorAnimInstanceProxy::Grab(FName InBoneName,const FVector & Location,const FRotator & Rotation,bool bRotationConstrained)
```

AST · строки 118–149

```
120 Объявляет — ImmediatePhysics::FSimulation* Simulation = RagdollNode.GetSimulation();
121 Если (Simulation == nullptr)
123   Завершает вызов без значения
126 Если (TargetActor != nullptr)
128   Вызывает Ungrab()
131 Цикл — for (int ActorIndex = 0; ActorIndex < Simulation->NumActors(); ++ActorIndex)
133   Если (Simulation->GetActorHandle(ActorIndex)->GetName() == InBoneName)
135     Записывает в TargetActor значение Simulation->GetActorHandle(ActorIndex)
136     Выходит из ближайшего цикла или switch — break;
140 Если (TargetActor != nullptr)
142   Объявляет — FTransform HandleTransform = FTransform(Rotation, Location);
143   Записывает в HandleActor значение Simulation->CreateActor(ImmediatePhysics::MakeKinematicActorSetup(nullptr, HandleTransform))
144   Вызывает HandleActor->SetWorldTransform(HandleTransform)
145   Вызывает HandleActor->SetKinematicTarget(HandleTransform)
147   Записывает в HandleJoint значение Simulation->CreateJoint(ImmediatePhysics::MakeJointSetup(nullptr, TargetActor, HandleActor))
```

<a id="sym-83765"></a>

## FPhysicsControlAssetEditorAnimInstanceProxy::Ungrab

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorAnimInstanceProxy.cpp, строка 151 · function

```
void FPhysicsControlAssetEditorAnimInstanceProxy::Ungrab()
```

AST · строки 151–165

```
153 Если (TargetActor != nullptr)
155   Объявляет — ImmediatePhysics::FSimulation* Simulation = RagdollNode.GetSimulation();
156   Если (Simulation != nullptr)
158     Вызывает Simulation->DestroyJoint(HandleJoint)
159     Вызывает Simulation->DestroyActor(HandleActor)
161   Записывает в TargetActor значение nullptr
162   Записывает в HandleActor значение nullptr
163   Записывает в HandleJoint значение nullptr
```

<a id="sym-83766"></a>

## FPhysicsControlAssetEditorAnimInstanceProxy::UpdateHandleTransform

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorAnimInstanceProxy.cpp, строка 167 · function

```
void FPhysicsControlAssetEditorAnimInstanceProxy::UpdateHandleTransform(const FTransform & NewTransform)
```

AST · строки 167–173

```
169 Если (HandleActor != nullptr)
171   Вызывает HandleActor->SetKinematicTarget(NewTransform)
```

<a id="sym-83767"></a>

## FPhysicsControlAssetEditorAnimInstanceProxy::UpdateDriveSettings

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorAnimInstanceProxy.cpp, строка 175 · function

```
void FPhysicsControlAssetEditorAnimInstanceProxy::UpdateDriveSettings(bool bLinearSoft,float LinearStiffness,float LinearDamping)
```

AST · строки 175–182

```
178 Если (HandleJoint != nullptr)
180   Вызывает HandleJoint->SetSoftLinearSettings(bLinearSoft, LinearStiffness, LinearDamping)
```

<a id="sym-83768"></a>

## FPhysicsControlAssetEditorAnimInstanceProxy::CreateSimulationFloor

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorAnimInstanceProxy.cpp, строка 184 · function

```
void FPhysicsControlAssetEditorAnimInstanceProxy::CreateSimulationFloor(FBodyInstance * FloorBodyInstance,const FTransform & Transform)
```

AST · строки 184–200

```
187 Объявляет — using namespace Chaos;
189 Вызывает DestroySimulationFloor()
191 Объявляет — ImmediatePhysics::FSimulation* Simulation = RagdollNode.GetSimulation();
192 Если (Simulation != nullptr)
194   Записывает в FloorActor значение Simulation->CreateActor(ImmediatePhysics::MakeKinematicActorSetup(FloorBodyInstance, Transform))
195   Если (FloorActor != nullptr)
197     Вызывает Simulation->AddToCollidingPairs(FloorActor)
```

<a id="sym-83769"></a>

## FPhysicsControlAssetEditorAnimInstanceProxy::DestroySimulationFloor

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorAnimInstanceProxy.cpp, строка 202 · function

```
void FPhysicsControlAssetEditorAnimInstanceProxy::DestroySimulationFloor()
```

AST · строки 202–211

```
204 Объявляет — using namespace Chaos;
205 Объявляет — ImmediatePhysics::FSimulation* Simulation = RagdollNode.GetSimulation();
206 Если ((Simulation != nullptr) && (FloorActor != nullptr))
208   Вызывает Simulation->DestroyActor(FloorActor)
209   Записывает в FloorActor значение nullptr
```

<a id="sym-83770"></a>

## FPhysicsControlAssetEditorAnimInstanceProxy::FPhysicsControlAssetEditorAnimInstanceProxy

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorAnimInstanceProxy.h, строка 23 · prototype

```
FPhysicsControlAssetEditorAnimInstanceProxy::FPhysicsControlAssetEditorAnimInstanceProxy()
```

[Разбор связанной реализации](symbols-0084.md#sym-83754)

<a id="sym-83771"></a>

## FPhysicsControlAssetEditorAnimInstanceProxy::FPhysicsControlAssetEditorAnimInstanceProxy

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorAnimInstanceProxy.h, строка 25 · prototype

```
FPhysicsControlAssetEditorAnimInstanceProxy::FPhysicsControlAssetEditorAnimInstanceProxy(UAnimInstance * InAnimInstance)
```

[Разбор связанной реализации](symbols-0084.md#sym-83755)

<a id="sym-83772"></a>

## FPhysicsControlAssetEditorAnimInstanceProxy::~FPhysicsControlAssetEditorAnimInstanceProxy

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorAnimInstanceProxy.h, строка 27 · prototype

```
FPhysicsControlAssetEditorAnimInstanceProxy::~FPhysicsControlAssetEditorAnimInstanceProxy()
```

[Разбор связанной реализации](symbols-0084.md#sym-83756)

<a id="sym-83773"></a>

## FPhysicsControlAssetEditorAnimInstanceProxy::Initialize

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorAnimInstanceProxy.h, строка 29 · prototype

```
void FPhysicsControlAssetEditorAnimInstanceProxy::Initialize(UAnimInstance * InAnimInstance)
```

[Разбор связанной реализации](symbols-0084.md#sym-83757)

<a id="sym-83774"></a>

## FPhysicsControlAssetEditorAnimInstanceProxy::GetCustomRootNode

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorAnimInstanceProxy.h, строка 30 · prototype

```
FAnimNode_Base * FPhysicsControlAssetEditorAnimInstanceProxy::GetCustomRootNode()
```

[Разбор связанной реализации](symbols-0084.md#sym-83759)

<a id="sym-83775"></a>

## FPhysicsControlAssetEditorAnimInstanceProxy::GetCustomNodes

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorAnimInstanceProxy.h, строка 31 · prototype

```
void FPhysicsControlAssetEditorAnimInstanceProxy::GetCustomNodes(TArray<FAnimNode_Base * > & OutNodes)
```

[Разбор связанной реализации](symbols-0084.md#sym-83760)

<a id="sym-83776"></a>

## FPhysicsControlAssetEditorAnimInstanceProxy::UpdateAnimationNode

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorAnimInstanceProxy.h, строка 33 · prototype

```
void FPhysicsControlAssetEditorAnimInstanceProxy::UpdateAnimationNode(const FAnimationUpdateContext & InContext)
```

[Разбор связанной реализации](symbols-0084.md#sym-83761)

<a id="sym-83777"></a>

## FPhysicsControlAssetEditorAnimInstanceProxy::Evaluate_WithRoot

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorAnimInstanceProxy.h, строка 34 · prototype

```
bool FPhysicsControlAssetEditorAnimInstanceProxy::Evaluate_WithRoot(FPoseContext & Output,FAnimNode_Base * InRootNode)
```

[Разбор связанной реализации](symbols-0084.md#sym-83762)

<a id="sym-83778"></a>

## FPhysicsControlAssetEditorAnimInstanceProxy::AddImpulseAtLocation

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorAnimInstanceProxy.h, строка 36 · prototype

```
void FPhysicsControlAssetEditorAnimInstanceProxy::AddImpulseAtLocation(FVector Impulse,FVector Location,FName BoneName=NAME_None)
```

[Разбор связанной реализации](symbols-0084.md#sym-83763)

<a id="sym-83779"></a>

## FPhysicsControlAssetEditorAnimInstanceProxy::Grab

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorAnimInstanceProxy.h, строка 38 · prototype

```
void FPhysicsControlAssetEditorAnimInstanceProxy::Grab(FName InBoneName,const FVector & Location,const FRotator & Rotation,bool bRotationConstrained)
```

[Разбор связанной реализации](symbols-0084.md#sym-83764)

<a id="sym-83780"></a>

## FPhysicsControlAssetEditorAnimInstanceProxy::Ungrab

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorAnimInstanceProxy.h, строка 39 · prototype

```
void FPhysicsControlAssetEditorAnimInstanceProxy::Ungrab()
```

[Разбор связанной реализации](symbols-0084.md#sym-83765)

<a id="sym-83781"></a>

## FPhysicsControlAssetEditorAnimInstanceProxy::UpdateHandleTransform

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorAnimInstanceProxy.h, строка 40 · prototype

```
void FPhysicsControlAssetEditorAnimInstanceProxy::UpdateHandleTransform(const FTransform & NewTransform)
```

[Разбор связанной реализации](symbols-0084.md#sym-83766)

<a id="sym-83782"></a>

## FPhysicsControlAssetEditorAnimInstanceProxy::UpdateDriveSettings

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorAnimInstanceProxy.h, строка 41 · prototype

```
void FPhysicsControlAssetEditorAnimInstanceProxy::UpdateDriveSettings(bool bLinearSoft,float LinearStiffness,float LinearDamping)
```

[Разбор связанной реализации](symbols-0084.md#sym-83767)

<a id="sym-83783"></a>

## FPhysicsControlAssetEditorAnimInstanceProxy::CreateSimulationFloor

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorAnimInstanceProxy.h, строка 43 · prototype

```
void FPhysicsControlAssetEditorAnimInstanceProxy::CreateSimulationFloor(FBodyInstance * FloorBodyInstance,const FTransform & Transform)
```

[Разбор связанной реализации](symbols-0084.md#sym-83768)

<a id="sym-83784"></a>

## FPhysicsControlAssetEditorAnimInstanceProxy::DestroySimulationFloor

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorAnimInstanceProxy.h, строка 44 · prototype

```
void FPhysicsControlAssetEditorAnimInstanceProxy::DestroySimulationFloor()
```

[Разбор связанной реализации](symbols-0084.md#sym-83769)

<a id="sym-83785"></a>

## FPhysicsControlAssetEditorAnimInstanceProxy::ConstructNodes

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorAnimInstanceProxy.h, строка 47 · prototype

```
void FPhysicsControlAssetEditorAnimInstanceProxy::ConstructNodes()
```

[Разбор связанной реализации](symbols-0084.md#sym-83758)

<a id="sym-83786"></a>

## FPhysicsControlAssetEditorCommands::RegisterCommands

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorCommands.cpp, строка 12 · function

```
void FPhysicsControlAssetEditorCommands::RegisterCommands()
```

AST · строки 12–46

```
14 Вызывает UI_COMMAND(Compile, "Compile", "Compiles all the data from this and any parent asset into runtime form", EUserInterfaceActionType::RadioButton, FInputChord())
15 Вызывает UI_COMMAND(Simulation, "Simulate", "Previews Physics Simulation", EUserInterfaceActionType::RadioButton, FInputChord())
16 Вызывает UI_COMMAND(SimulationNoGravity, "No Gravity Simulation", "Run Physics Simulation without gravity.", EUserInterfaceActionType::ToggleButton, FInputChord())
17 Вызывает UI_COMMAND(SimulationFloorCollision, "Enable Floor Collisions", "Run Physics Simulation with collisions between physics bodies and the floor enabled.", EUserInterfaceActionType::ToggleButton, FInputChord())
19 Вызывает UI_COMMAND(SelectAllBodies, "Select All Bodies", "Select All Bodies", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::A))
20 Вызывает UI_COMMAND(SelectSimulatedBodies, "Select Simulated Bodies", "Select Simulated Bodies", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::J))
21 Вызывает UI_COMMAND(SelectKinematicBodies, "Select Kinematic Bodies", "Select Kinematic Bodies", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::K))
23 Вызывает UI_COMMAND(MeshRenderingMode_Solid, "Solid", "Solid Mesh Rendering Mode (Edit)", EUserInterfaceActionType::RadioButton, FInputChord())
24 Вызывает UI_COMMAND(MeshRenderingMode_Wireframe, "Wireframe", "Wireframe Mesh Rendering Mode (Edit)", EUserInterfaceActionType::RadioButton, FInputChord())
25 Вызывает UI_COMMAND(MeshRenderingMode_None, "None", "No Mesh Rendering Mode (Edit)", EUserInterfaceActionType::RadioButton, FInputChord())
26 Вызывает UI_COMMAND(CollisionRenderingMode_Solid, "Solid", "Solid Collision Rendering Mode (Edit)", EUserInterfaceActionType::RadioButton, FInputChord())
27 Вызывает UI_COMMAND(CollisionRenderingMode_Wireframe, "Wireframe", "Wireframe Collision Rendering Mode (Edit)", EUserInterfaceActionType::RadioButton, FInputChord())
28 Вызывает UI_COMMAND(CollisionRenderingMode_SolidWireframe, "Solid + Wireframe", "Solid + Wireframe Collision Rendering Mode (Edit)", EUserInterfaceActionType::RadioButton, FInputChord())
29 Вызывает UI_COMMAND(CollisionRenderingMode_None, "None", "No Collision Rendering Mode (Edit)", EUserInterfaceActionType::RadioButton, FInputChord())
30 Вызывает UI_COMMAND(ConstraintRenderingMode_None, "None", "No Constraint Rendering Mode (Edit)", EUserInterfaceActionType::RadioButton, FInputChord())
31 Вызывает UI_COMMAND(ConstraintRenderingMode_AllPositions, "All Positions", "All Positions Constraint Rendering Mode (Edit)", EUserInterfaceActionType::RadioButton, FInputChord())
32 Вызывает UI_COMMAND(ConstraintRenderingMode_AllLimits, "All Limits", "All Limits Constraint Rendering Mode (Edit)", EUserInterfaceActionType::RadioButton, FInputChord())
34 Вызывает UI_COMMAND(MeshRenderingMode_Simulation_Solid, "Solid", "Solid Mesh Rendering Mode (Simulation)", EUserInterfaceActionType::RadioButton, FInputChord())
35 Вызывает UI_COMMAND(MeshRenderingMode_Simulation_Wireframe, "Wireframe", "Wireframe Mesh Rendering Mode (Simulation)", EUserInterfaceActionType::RadioButton, FInputChord())
36 Вызывает UI_COMMAND(MeshRenderingMode_Simulation_None, "None", "No Mesh Rendering Mode (Simulation)", EUserInterfaceActionType::RadioButton, FInputChord())
37 Вызывает UI_COMMAND(CollisionRenderingMode_Simulation_Solid, "Solid", "Solid Collision Rendering Mode (Simulation)", EUserInterfaceActionType::RadioButton, FInputChord())
38 Вызывает UI_COMMAND(CollisionRenderingMode_Simulation_Wireframe, "Wireframe", "Wireframe Collision Rendering Mode (Simulation)", EUserInterfaceActionType::RadioButton, FInputChord())
39 Вызывает UI_COMMAND(CollisionRenderingMode_Simulation_SolidWireframe, "Solid + Wireframe", "Solid + Wireframe Collision Rendering Mode (Simulation)", EUserInterfaceActionType::RadioButton, FInputChord())
40 Вызывает UI_COMMAND(CollisionRenderingMode_Simulation_None, "None", "No Collision Rendering Mode (Simulation)", EUserInterfaceActionType::RadioButton, FInputChord())
41 Вызывает UI_COMMAND(ConstraintRenderingMode_Simulation_None, "None", "No Constraint Rendering Mode (Simulation)", EUserInterfaceActionType::RadioButton, FInputChord())
42 Вызывает UI_COMMAND(ConstraintRenderingMode_Simulation_AllPositions, "All Positions", "All Positions Constraint Rendering Mode (Simulation)", EUserInterfaceActionType::RadioButton, FInputChord())
43 Вызывает UI_COMMAND(ConstraintRenderingMode_Simulation_AllLimits, "All Limits", "All Limits Constraint Rendering Mode (Simulation)", EUserInterfaceActionType::RadioButton, FInputChord())
45 Вызывает UI_COMMAND(DrawViolatedLimits, "Draw Violated Limits", "Draw Violated Limits", EUserInterfaceActionType::ToggleButton, FInputChord())
```

<a id="sym-83787"></a>

## FPhysicsControlAssetEditorCommands::FPhysicsControlAssetEditorCommands

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorCommands.h, строка 18 · function

```
FPhysicsControlAssetEditorCommands::FPhysicsControlAssetEditorCommands()
```

AST · строки 18–24

```
19 Инициализирует — : TCommands<FPhysicsControlAssetEditorCommands>( "PhysicsControlAssetEditor", NSLOCTEXT("Contexts", "PhysicsControlAssetEditor", "PhysicsControlAssetEditor"), NAME_None, FAppStyle::GetAppStyleSetName())
23 Пустое тело функции.
```

<a id="sym-83788"></a>

## FPhysicsControlAssetEditorCommands::RegisterCommands

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorCommands.h, строка 63 · prototype

```
void FPhysicsControlAssetEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0084.md#sym-83786)

Комментарий исходника

```
Initialize commands
```

<a id="sym-83789"></a>

## FPhysicsControlAssetEditorData::FPhysicsControlAssetEditorData

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorData.cpp, строка 21 · function

```
FPhysicsControlAssetEditorData::FPhysicsControlAssetEditorData()
```

AST · строки 21–46

```
22 Инициализирует — : bSuspendSelectionBroadcast(false) , InsideSelChange(0)
25 Записывает в bRunningSimulation значение false
26 Записывает в bNoGravitySimulation значение false
28 Записывает в bManipulating значение false
31 Записывает в MouseHandle значение NewObject<UPhysicsControlAssetEditorPhysicsHandleComponent>()
34 Записывает в EditorOptions значение NewObject<UPhysicsAssetEditorOptions>( GetTransientPackage(), MakeUniqueObjectName( GetTransientPackage(), UPhysicsAssetEditorOptions::StaticClass(), FName(TEXT("EditorOptions"))), RF_Transactional)
39 Вызывает check(EditorOptions)
41 Вызывает EditorOptions->LoadConfig()
44 Записывает в EditorOptions->bUpdateJointsFromAnimation значение true
45 Записывает в EditorOptions->PhysicsUpdateMode значение EPhysicsTransformUpdateMode::ComponentTransformIsKinematic
```

<a id="sym-83790"></a>

## FPhysicsControlAssetEditorData::Initialize

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorData.cpp, строка 49 · function

```
void FPhysicsControlAssetEditorData::Initialize(const TSharedRef<IPersonaPreviewScene> & InPreviewScene)
```

AST · строки 49–61

```
51 Записывает в PreviewScene значение InPreviewScene
53 Записывает в bRunningSimulation значение false
54 Записывает в bNoGravitySimulation значение false
56 Записывает в EditorSkelComp значение nullptr
57 Записывает в PhysicsControlComponent значение nullptr
60 Вызывает PhysicsControlAsset->SetFlags(RF_Transactional)
```

<a id="sym-83791"></a>

## FPhysicsControlAssetEditorData::CachePreviewMesh

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorData.cpp, строка 64 · function

```
void FPhysicsControlAssetEditorData::CachePreviewMesh()
```

AST · строки 64–105

```
67 Объявляет — USkeletalMesh* PreviewMesh = PhysicsControlAsset->GetPreviewMesh();
69 Если (PreviewMesh == nullptr)
74   Записывает в PreviewMesh значение (USkeletalMesh*)StaticLoadObject( USkeletalMesh::StaticClass(), NULL, TEXT("/Engine/EngineMeshes/SkeletalCube.SkeletalCube"), NULL, LOAD_None, NULL)
77   Вызывает check(PreviewMesh)
79   Вызывает PhysicsControlAsset->SetPreviewMesh(PreviewMesh)
81   Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT( "Error_PhysicsControlAssetHasNoSkelMesh", "Warning: Physics Control Asset has no skeletal mesh assigned.\n" "This is likely to be because there is no valid Physics Asset. " "Fix this by assigning a Preview Physics Asset/Mesh in the Physics Control Asset.") )
88 Иначе
88   Если (PreviewMesh->GetSkeleton() == nullptr)
91     Записывает в PreviewMesh значение (USkeletalMesh*)StaticLoadObject( USkeletalMesh::StaticClass(), NULL, TEXT("/Engine/EngineMeshes/SkeletalCube.SkeletalCube"), NULL, LOAD_None, NULL)
94     Вызывает check(PreviewMesh)
96     Вызывает PhysicsControlAsset->SetPreviewMesh(PreviewMesh)
98     Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT( "Error_PhysicsControlAssetHasNoSkelMeshSkeleton", "Warning: Physics Control Asset has no skeletal mesh skeleton assigned.\n" "This is likely to be because there is no valid Physics Asset. " "Fix this by assigning a Preview Physics Asset/Mesh in the Physics Control Asset.") )
```

<a id="sym-83792"></a>

## FPhysicsControlAssetEditorData::ToggleSimulation

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorData.cpp, строка 108 · function

```
void FPhysicsControlAssetEditorData::ToggleSimulation()
```

AST · строки 108–114

```
110 Если (!bManipulating)
112   Вызывает EnableSimulation(!bRunningSimulation)
```

<a id="sym-83793"></a>

## FPhysicsControlAssetEditorData::EnableSimulation

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorData.cpp, строка 118 · function

```
void FPhysicsControlAssetEditorData::EnableSimulation(bool bEnableSimulation)
```

AST · строки 118–214

```
121 Объявляет — UAnimationAsset* PreviewAnimationAsset = nullptr;
122 Если (EditorSkelComp->PreviewInstance)
124   Записывает в PreviewAnimationAsset значение EditorSkelComp->PreviewInstance->CurrentAsset
127 Объявляет — UPhysicsAsset* PA = PhysicsControlAsset->GetPhysicsAsset();
129 Если (bEnableSimulation && PA)
133   Объявляет — const bool bUseRBANSolver = (PA->SolverType == EPhysicsAssetSolverType::RBAN);
134   Вызывает MouseHandle->SetAnimInstanceMode(bUseRBANSolver)
136   Если (!bUseRBANSolver)
139     Вызывает EditorSkelComp->SetCollisionEnabled(ECollisionEnabled::QueryAndPhysics)
140     Вызывает EditorSkelComp->SetSimulatePhysics(true)
141     Вызывает EditorSkelComp->ResetAllBodiesSimulatePhysics()
142     Вызывает EditorSkelComp->SetPhysicsBlendWeight(EditorOptions->PhysicsBlend)
144     Вызывает EditorSkelComp->WakeAllRigidBodies()
146     Записывает в PhysicsControlComponent->PhysicsControlAsset значение PhysicsControlAsset
147     Вызывает PhysicsControlComponent->CreateControlsAndBodyModifiersFromPhysicsControlAsset( EditorSkelComp, nullptr, FName())
150   Иначе
153     Вызывает EditorSkelComp->SetAnimationMode(EAnimationMode::AnimationCustomMode)
154     Вызывает EditorSkelComp->InitAnim(true)
157     Вызывает EditorSkelComp->SetAllBodiesSimulatePhysics(false)
160     Если (PreviewAnimationAsset && EditorSkelComp->GetSkeletalMeshAsset() && PreviewAnimationAsset->GetSkeleton() == EditorSkelComp->GetSkeletalMeshAsset()->GetSkeleton())
163       Вызывает EditorSkelComp->EnablePreview(true, PreviewAnimationAsset)
164       Вызывает EditorSkelComp->Play(true)
168     Объявляет — TSharedPtr<IPersonaPreviewScene> Scene = PreviewScene.Pin();
169     Если (Scene != nullptr)
171       Объявляет — UStaticMeshComponent* FloorMeshComponent = const_cast<UStaticMeshComponent*>(Scene->GetFloorMeshComponent());
172       Если ((FloorMeshComponent != nullptr) && (FloorMeshComponent->GetBodyInstance() != nullptr))
174         Вызывает EditorSkelComp->CreateSimulationFloor(FloorMeshComponent->GetBodyInstance(), FloorMeshComponent->GetBodyInstance()->GetUnrealWorldTransform())
179   Если (EditorOptions->bResetClothWhenSimulating)
181     Вызывает EditorSkelComp->RecreateClothingActors()
184 Иначе
187   Вызывает EditorSkelComp->SetAnimationMode(EAnimationMode::AnimationSingleNode)
190   Вызывает EditorSkelComp->ClearAnimScriptInstance()
192   Вызывает EditorSkelComp->SetPhysicsBlendWeight(0.f)
193   Вызывает EditorSkelComp->ResetAllBodiesSimulatePhysics()
194   Вызывает EditorSkelComp->SetSimulatePhysics(false)
195   Вызывает ForceDisableSimulation()
198   Вызывает EditorSkelComp->SetWorldTransform(ResetTM)
200   Вызывает EditorSkelComp->RefreshBoneTransforms()
203   Если (PreviewAnimationAsset)
205     Вызывает EditorSkelComp->EnablePreview(true, PreviewAnimationAsset)
208   Вызывает PhysicsControlComponent->DestroyAllControlsAndBodyModifiers()
210   Вызывает BroadcastPreviewChanged()
213 Записывает в bRunningSimulation значение bEnableSimulation
```

<a id="sym-83794"></a>

## FPhysicsControlAssetEditorData::RecreateControlsAndModifiers

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorData.cpp, строка 218 · function

```
void FPhysicsControlAssetEditorData::RecreateControlsAndModifiers()
```

AST · строки 218–227

```
221 Вызывает PhysicsControlComponent->DestroyAllControlsAndBodyModifiers()
224 Записывает в PhysicsControlComponent->PhysicsControlAsset значение PhysicsControlAsset
225 Вызывает PhysicsControlComponent->CreateControlsAndBodyModifiersFromPhysicsControlAsset( EditorSkelComp, nullptr, FName())
```

<a id="sym-83795"></a>

## FPhysicsControlAssetEditorData::GetCurrentMeshViewMode

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorData.cpp, строка 230 · function

```
EPhysicsAssetEditorMeshViewMode FPhysicsControlAssetEditorData::GetCurrentMeshViewMode(bool bSimulation)
```

AST · строки 230–240

```
232 Если (bSimulation)
234   Возвращает EditorOptions->SimulationMeshViewMode
236 Иначе
238   Возвращает EditorOptions->MeshViewMode
```

<a id="sym-83796"></a>

## FPhysicsControlAssetEditorData::GetCurrentCollisionViewMode

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorData.cpp, строка 243 · function

```
EPhysicsAssetEditorCollisionViewMode FPhysicsControlAssetEditorData::GetCurrentCollisionViewMode(bool bSimulation)
```

AST · строки 243–253

```
245 Если (bSimulation)
247   Возвращает EditorOptions->SimulationCollisionViewMode
249 Иначе
251   Возвращает EditorOptions->CollisionViewMode
```

<a id="sym-83797"></a>

## FPhysicsControlAssetEditorData::GetCurrentConstraintViewMode

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorData.cpp, строка 256 · function

```
EPhysicsAssetEditorConstraintViewMode FPhysicsControlAssetEditorData::GetCurrentConstraintViewMode(bool bSimulation)
```

AST · строки 256–266

```
258 Если (bSimulation)
260   Возвращает EditorOptions->SimulationConstraintViewMode
262 Иначе
264   Возвращает EditorOptions->ConstraintViewMode
```

<a id="sym-83798"></a>

## FPhysicsControlAssetEditorData::AddReferencedObjects

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorData.cpp, строка 269 · function

```
void FPhysicsControlAssetEditorData::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 269–281

```
271 Вызывает Collector.AddReferencedObject(PhysicsControlAsset)
272 Вызывает Collector.AddReferencedObject(EditorSkelComp)
273 Вызывает Collector.AddReferencedObject(PhysicsControlComponent)
274 Вызывает Collector.AddReferencedObject(EditorOptions)
275 Вызывает Collector.AddReferencedObject(MouseHandle)
277 Если (PreviewScene != nullptr)
279   Вызывает PreviewScene.Pin()->AddReferencedObjects(Collector)
```

<a id="sym-83799"></a>

## FPhysicsControlAssetEditorData::ForceDisableSimulation

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorData.cpp, строка 284 · function

```
void FPhysicsControlAssetEditorData::ForceDisableSimulation()
```

AST · строки 284–302

```
288 Объявляет — UPhysicsAsset* PA = PhysicsControlAsset->GetPhysicsAsset();
289 Если (PA)
291   Цикл — for (int32 BodyIdx = 0; BodyIdx < EditorSkelComp->Bodies.Num(); ++BodyIdx)
293     Если (FBodyInstance* BodyInst = EditorSkelComp->Bodies[BodyIdx])
295       Если (UBodySetup* PhysAssetBodySetup = PA->SkeletalBodySetups[BodyIdx])
297         Вызывает BodyInst->SetInstanceSimulatePhysics(false)
```

<a id="sym-83800"></a>

## FPhysicsControlAssetEditorData::BroadcastPreviewChanged

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorData.cpp, строка 305 · function

```
void FPhysicsControlAssetEditorData::BroadcastPreviewChanged()
```

Передаёт управление PreviewChangedEvent.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 305–308

```
307 Вызывает PreviewChangedEvent.Broadcast()
```

<a id="sym-83801"></a>

## FPhysicsControlAssetEditorData::BroadcastSelectionChanged

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorData.cpp, строка 311 · function

```
void FPhysicsControlAssetEditorData::BroadcastSelectionChanged()
```

AST · строки 311–317

```
313 Если (!bSuspendSelectionBroadcast)
315   Вызывает SelectionChangedEvent.Broadcast(SelectedBodies)
```

<a id="sym-83802"></a>

## FPhysicsControlAssetEditorData::HitBone

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorData.cpp, строка 320 · function

```
void FPhysicsControlAssetEditorData::HitBone(int32 BodyIndex,EAggCollisionShape::Type PrimType,int32 PrimIndex,bool bGroupSelect)
```

AST · строки 320–342

```
322 Если (!bRunningSimulation)
324   Объявляет — FPhysicsControlAssetEditorData::FSelection Selection(BodyIndex, PrimType, PrimIndex);
325   Если (bGroupSelect)
327     Если (IsBodySelected(Selection))
329       Вызывает SetSelectedBody(Selection, false)
331     Иначе
333       Вызывает SetSelectedBody(Selection, true)
336   Иначе
338     Вызывает ClearSelectedBody()
339     Вызывает SetSelectedBody(Selection, true)
```

<a id="sym-83803"></a>

## FPhysicsControlAssetEditorData::GetSelectedBody

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorData.cpp, строка 346 · function

```
FPhysicsControlAssetEditorData::FSelection * FPhysicsControlAssetEditorData::GetSelectedBody()
```

AST · строки 346–350

```
348 Объявляет — int32 Count = SelectedBodies.Num();
349 Возвращает Count ? &SelectedBodies[Count - 1] : NULL
```

<a id="sym-83804"></a>

## FPhysicsControlAssetEditorData::ClearSelectedBody

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorData.cpp, строка 353 · function

```
void FPhysicsControlAssetEditorData::ClearSelectedBody()
```

AST · строки 353–357

```
355 Вызывает SelectedBodies.Empty()
356 Вызывает BroadcastSelectionChanged()
```

<a id="sym-83805"></a>

## FPhysicsControlAssetEditorData::SetSelectedBody

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorData.cpp, строка 360 · function

```
void FPhysicsControlAssetEditorData::SetSelectedBody(const FSelection & Body,bool bSelected)
```

Передаёт управление SetSelectedBodies с аргументами { Body }, bSelected. Сам вызов записан как отдельная инструкция.

AST · строки 360–363

```
362 Вызывает SetSelectedBodies({ Body }, bSelected)
```

<a id="sym-83806"></a>

## FPhysicsControlAssetEditorData::SetSelectedBodies

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorData.cpp, строка 366 · function

```
void FPhysicsControlAssetEditorData::SetSelectedBodies(const TArray<FSelection> & Bodies,bool bSelected)
```

AST · строки 366–398

```
368 Если (InsideSelChange || Bodies.Num() == 0)
370   Завершает вызов без значения
373 Если (bSelected)
375   Перебор — for (const FSelection& Body : Bodies)
377     Вызывает SelectedBodies.AddUnique(Body)
380 Иначе
382   Перебор — for (const FSelection& Body : Bodies)
384     Вызывает SelectedBodies.Remove(Body)
388 Вызывает BroadcastSelectionChanged()
390 Если (!GetSelectedBody())
392   Завершает вызов без значения
395 Операция — ++InsideSelChange
396 Вызывает BroadcastPreviewChanged()
397 Операция — --InsideSelChange
```

<a id="sym-83807"></a>

## FPhysicsControlAssetEditorData::IsBodySelected

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorData.cpp, строка 401 · function

```
bool FPhysicsControlAssetEditorData::IsBodySelected(const FSelection & Body) const
```

Возвращает результат SelectedBodies.Contains с аргументами Body. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 401–404

```
403 Возвращает SelectedBodies.Contains(Body)
```

<a id="sym-83808"></a>

## FPhysicsControlAssetEditorData::FPhysicsControlAssetEditorData

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorData.h, строка 22 · prototype

```
FPhysicsControlAssetEditorData::FPhysicsControlAssetEditorData()
```

[Разбор связанной реализации](symbols-0084.md#sym-83789)

<a id="sym-83809"></a>

## FPhysicsControlAssetEditorData::FSelection::FSelection

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorData.h, строка 33 · function

```
FPhysicsControlAssetEditorData::FSelection::FSelection(int32 GivenBodyIndex,EAggCollisionShape::Type GivenPrimitiveType,int32 GivenPrimitiveIndex)
```

AST · строки 33–37

```
33 Инициализирует — : Index(GivenBodyIndex), PrimitiveType(GivenPrimitiveType), PrimitiveIndex(GivenPrimitiveIndex), WidgetTM(FTransform::Identity), ManipulateTM(FTransform::Identity)
36 Пустое тело функции.
```

<a id="sym-83810"></a>

## FPhysicsControlAssetEditorData::FSelection::operator ==

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorData.h, строка 39 · function

```
bool FPhysicsControlAssetEditorData::FSelection::operator ==(const FSelection & rhs) const
```

AST · строки 39–42

```
41 Возвращает Index == rhs.Index && PrimitiveType == rhs.PrimitiveType && PrimitiveIndex == rhs.PrimitiveIndex
```

<a id="sym-83811"></a>

## FPhysicsControlAssetEditorData::Initialize

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorData.h, строка 46 · prototype

```
void FPhysicsControlAssetEditorData::Initialize(const TSharedRef<IPersonaPreviewScene> & InPreviewScene)
```

[Разбор связанной реализации](symbols-0084.md#sym-83790)

Комментарий исходника

```
Initializes members
```

<a id="sym-83812"></a>

## FPhysicsControlAssetEditorData::CachePreviewMesh

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorData.h, строка 49 · prototype

```
void FPhysicsControlAssetEditorData::CachePreviewMesh()
```

[Разбор связанной реализации](symbols-0084.md#sym-83791)

Комментарий исходника

```
Caches a preview mesh. Sets us to a default mesh if none is set yet (or if an older one got deleted)
```

<a id="sym-83813"></a>

## FPhysicsControlAssetEditorData::GetCurrentMeshViewMode

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorData.h, строка 52 · prototype

```
EPhysicsAssetEditorMeshViewMode FPhysicsControlAssetEditorData::GetCurrentMeshViewMode(bool bSimulation)
```

[Разбор связанной реализации](symbols-0084.md#sym-83795)

Комментарий исходника

```
Accessor for mesh view mode, allows access for simulation and non-simulation modes
```

<a id="sym-83814"></a>

## FPhysicsControlAssetEditorData::GetCurrentCollisionViewMode

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorData.h, строка 55 · prototype

```
EPhysicsAssetEditorCollisionViewMode FPhysicsControlAssetEditorData::GetCurrentCollisionViewMode(bool bSimulation)
```

[Разбор связанной реализации](symbols-0084.md#sym-83796)

Комментарий исходника

```
Accessor for collision view mode, allows access for simulation and non-simulation modes
```

<a id="sym-83815"></a>

## FPhysicsControlAssetEditorData::GetCurrentConstraintViewMode

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorData.h, строка 58 · prototype

```
EPhysicsAssetEditorConstraintViewMode FPhysicsControlAssetEditorData::GetCurrentConstraintViewMode(bool bSimulation)
```

[Разбор связанной реализации](symbols-0084.md#sym-83797)

Комментарий исходника

```
Accessor for constraint view mode, allows access for simulation and non-simulation modes
```

<a id="sym-83816"></a>

## FPhysicsControlAssetEditorData::AddReferencedObjects

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorData.h, строка 61 · prototype

```
void FPhysicsControlAssetEditorData::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0084.md#sym-83798)

Комментарий исходника

```
Prevents GC from collecting our objects
```

<a id="sym-83817"></a>

## FPhysicsControlAssetEditorData::EnableSimulation

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorData.h, строка 63 · prototype

```
void FPhysicsControlAssetEditorData::EnableSimulation(bool bEnableSimulation)
```

[Разбор связанной реализации](symbols-0084.md#sym-83793)

<a id="sym-83818"></a>

## FPhysicsControlAssetEditorData::ForceDisableSimulation

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorData.h, строка 66 · prototype

```
void FPhysicsControlAssetEditorData::ForceDisableSimulation()
```

[Разбор связанной реализации](symbols-0084.md#sym-83799)

Комментарий исходника

```
Force simulation off for all bodies, regardless of physics type
```

<a id="sym-83819"></a>

## FPhysicsControlAssetEditorData::ToggleSimulation

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorData.h, строка 69 · prototype

```
void FPhysicsControlAssetEditorData::ToggleSimulation()
```

[Разбор связанной реализации](symbols-0084.md#sym-83792)

Комментарий исходника

```
Toggle simulation on and off
```

<a id="sym-83820"></a>

## FPhysicsControlAssetEditorData::RecreateControlsAndModifiers

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorData.h, строка 72 · prototype

```
void FPhysicsControlAssetEditorData::RecreateControlsAndModifiers()
```

[Разбор связанной реализации](symbols-0084.md#sym-83794)

Комментарий исходника

```
Destroys all existing controls modifiers and then recreates them from the control asset
```

<a id="sym-83821"></a>

## FPhysicsControlAssetEditorData::BroadcastPreviewChanged

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorData.h, строка 75 · prototype

```
void FPhysicsControlAssetEditorData::BroadcastPreviewChanged()
```

[Разбор связанной реализации](symbols-0084.md#sym-83800)

Комментарий исходника

```
broadcast a change in the preview
```

<a id="sym-83822"></a>

## FPhysicsControlAssetEditorData::BroadcastSelectionChanged

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorData.h, строка 78 · prototype

```
void FPhysicsControlAssetEditorData::BroadcastSelectionChanged()
```

[Разбор связанной реализации](symbols-0084.md#sym-83801)

Комментарий исходника

```
broadcast a selection change ( if bSuspendSelectionBroadcast is false )
```

<a id="sym-83823"></a>

## FPhysicsControlAssetEditorData::HitBone

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorData.h, строка 81 · prototype

```
void FPhysicsControlAssetEditorData::HitBone(int32 BodyIndex,EAggCollisionShape::Type PrimType,int32 PrimIndex,bool bGroupSelect)
```

[Разбор связанной реализации](symbols-0084.md#sym-83802)

Комментарий исходника

```
Handle clicking on a body
```

<a id="sym-83824"></a>

## FPhysicsControlAssetEditorData::GetSelectedBody

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorData.h, строка 84 · prototype

```
FSelection * FPhysicsControlAssetEditorData::GetSelectedBody()
```

[Разбор связанной реализации](symbols-0084.md#sym-83803)

Комментарий исходника

```
Selection
```

<a id="sym-83825"></a>

## FPhysicsControlAssetEditorData::ClearSelectedBody

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorData.h, строка 85 · prototype

```
void FPhysicsControlAssetEditorData::ClearSelectedBody()
```

[Разбор связанной реализации](symbols-0084.md#sym-83804)

<a id="sym-83826"></a>

## FPhysicsControlAssetEditorData::SetSelectedBody

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorData.h, строка 86 · prototype

```
void FPhysicsControlAssetEditorData::SetSelectedBody(const FSelection & Body,bool bSelected)
```

[Разбор связанной реализации](symbols-0084.md#sym-83805)

<a id="sym-83827"></a>

## FPhysicsControlAssetEditorData::SetSelectedBodies

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorData.h, строка 87 · prototype

```
void FPhysicsControlAssetEditorData::SetSelectedBodies(const TArray<FSelection> & Bodies,bool bSelected)
```

[Разбор связанной реализации](symbols-0084.md#sym-83806)

<a id="sym-83828"></a>

## FPhysicsControlAssetEditorData::IsBodySelected

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorData.h, строка 88 · prototype

```
bool FPhysicsControlAssetEditorData::IsBodySelected(const FSelection & Body) const
```

[Разбор связанной реализации](symbols-0084.md#sym-83807)

<a id="sym-83829"></a>

## FPhysicsControlAssetEditorData::DECLARE_EVENT

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorData.h, строка 113 · prototype

```
FPhysicsControlAssetEditorData::DECLARE_EVENT(FPhysicsControlAssetEditorSharedData,FPreviewChanged)
```

Явное объявление · строки 113–113

```
Объявляет событие. Аргументы объявления — (FPhysicsControlAssetEditorSharedData,FPreviewChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-83830"></a>

## FPhysicsControlAssetEditorData::DECLARE_EVENT_OneParam

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorData.h, строка 117 · prototype

```
FPhysicsControlAssetEditorData::DECLARE_EVENT_OneParam(FPhysicsAssetEditorSharedData,FSelectionChanged,const TArray<FSelection> &)
```

Явное объявление · строки 117–117

```
Объявляет событие. Аргументы объявления — (FPhysicsAssetEditorSharedData,FSelectionChanged,const TArray<FSelection> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-83831"></a>

## FPhysicsControlAssetEditorEditMode::FPhysicsControlAssetEditorEditMode

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorEditMode.cpp, строка 26 · function

```
FPhysicsControlAssetEditorEditMode::FPhysicsControlAssetEditorEditMode()
```

AST · строки 26–43

```
27 Инициализирует — : SimHoldDistanceChangeDelta(20.0f) , SimMinHoldDistance(10.0f) , SimGrabMoveSpeed(1.0f)
32 Записывает в bDrawGrid значение false
34 Записывает в LastClickPos значение FIntPoint::ZeroValue
35 Записывает в LastClickOrigin значение FVector::ZeroVector
36 Записывает в LastClickDirection значение FVector::UpVector
37 Записывает в LastClickHitPos значение FVector::ZeroVector
38 Записывает в LastClickHitNormal значение FVector::UpVector
39 Записывает в bLastClickHit значение false
41 Записывает в PhysicsControlAssetEditorFont значение GEngine->GetSmallFont()
42 Вызывает check(PhysicsControlAssetEditorFont)
```

<a id="sym-83832"></a>

## FPhysicsControlAssetEditorEditMode::SetEditorData

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorEditMode.cpp, строка 47 · function

```
void FPhysicsControlAssetEditorEditMode::SetEditorData(const TSharedRef<FPhysicsControlAssetEditor> InPhysicsControlAssetEditor,TSharedPtr<FPhysicsControlAssetEditorData> InEditorData)
```

AST · строки 47–53

```
51 Записывает в PhysicsControlAssetEditor значение InPhysicsControlAssetEditor
52 Записывает в EditorData значение InEditorData
```

<a id="sym-83833"></a>

## FPhysicsControlAssetEditorEditMode::GetCameraTarget

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorEditMode.cpp, строка 56 · function

```
bool FPhysicsControlAssetEditorEditMode::GetCameraTarget(FSphere & OutTarget) const
```

AST · строки 56–112

```
58 Объявляет — bool bHandled = false;
60 Объявляет — float NumSelected = 0.0f;
61 Объявляет — FBox Bounds(ForceInit);
62 Если (const UPhysicsAsset* PA = EditorData->PhysicsControlAsset->GetPhysicsAsset())
64   Цикл — for (int32 BodyIndex = 0; BodyIndex < EditorData->SelectedBodies.Num(); ++BodyIndex)
66     Объявляет — FPhysicsControlAssetEditorData::FSelection& SelectedObject = EditorData->SelectedBodies[BodyIndex];
67     Объявляет — int32 BoneIndex = EditorData->EditorSkelComp->GetBoneIndex(PA->SkeletalBodySetups[SelectedObject.Index]->BoneName);
68     Объявляет — UBodySetup* BodySetup = PA->SkeletalBodySetups[SelectedObject.Index];
69     Объявляет — const FKAggregateGeom& AggGeom = BodySetup->AggGeom;
71     Объявляет — FTransform BoneTM = EditorData->EditorSkelComp->GetBoneTransform(BoneIndex);
72     Объявляет — const float Scale = (float) BoneTM.GetScale3D().GetAbsMax();
73     Вызывает BoneTM.RemoveScaling()
75     Если (SelectedObject.PrimitiveType == EAggCollisionShape::Sphere)
77       Обновляет Bounds операцией += с AggGeom.SphereElems[SelectedObject.PrimitiveIndex].CalcAABB(BoneTM, Scale)
79     Иначе
79       Если (SelectedObject.PrimitiveType == EAggCollisionShape::Box)
81         Обновляет Bounds операцией += с AggGeom.BoxElems[SelectedObject.PrimitiveIndex].CalcAABB(BoneTM, Scale)
83       Иначе
83         Если (SelectedObject.PrimitiveType == EAggCollisionShape::Sphyl)
85           Обновляет Bounds операцией += с AggGeom.SphylElems[SelectedObject.PrimitiveIndex].CalcAABB(BoneTM, Scale)
87         Иначе
87           Если (SelectedObject.PrimitiveType == EAggCollisionShape::Convex)
89             Обновляет Bounds операцией += с AggGeom.ConvexElems[SelectedObject.PrimitiveIndex].CalcAABB(BoneTM, BoneTM.GetScale3D())
91           Иначе
91             Если (SelectedObject.PrimitiveType == EAggCollisionShape::TaperedCapsule)
93               Обновляет Bounds операцией += с AggGeom.TaperedCapsuleElems[SelectedObject.PrimitiveIndex].CalcAABB(BoneTM, Scale)
95             Иначе
95               Если (SelectedObject.PrimitiveType == EAggCollisionShape::LevelSet)
97                 Обновляет Bounds операцией += с AggGeom.LevelSetElems[SelectedObject.PrimitiveIndex].CalcAABB(BoneTM, BoneTM.GetScale3D())
99               Иначе
99                 Если (SelectedObject.PrimitiveType == EAggCollisionShape::SkinnedLevelSet)
101                   Обновляет Bounds операцией += с AggGeom.SkinnedLevelSetElems[SelectedObject.PrimitiveIndex].CalcAABB(BoneTM, BoneTM.GetScale3D())
104     Записывает в bHandled значение true
108 Записывает в OutTarget.Center значение Bounds.GetCenter()
109 Записывает в OutTarget.W значение Bounds.GetExtent().Size()
111 Возвращает bHandled
```

<a id="sym-83834"></a>

## FPhysicsControlAssetEditorEditMode::GetAnimPreviewScene

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorEditMode.cpp, строка 115 · function

```
IPersonaPreviewScene & FPhysicsControlAssetEditorEditMode::GetAnimPreviewScene() const
```

Границы Ctags · строки 115–118

```
117 Возвращает *static_cast<IPersonaPreviewScene*>(static_cast<FAssetEditorModeManager*>(Owner)->GetPreviewScene())
```

<a id="sym-83835"></a>

## FPhysicsControlAssetEditorEditMode::Exit

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorEditMode.cpp, строка 121 · function

```
void FPhysicsControlAssetEditorEditMode::Exit()
```

Передаёт управление IPersonaEditMode::Exit без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 121–124

```
123 Вызывает IPersonaEditMode::Exit()
```

<a id="sym-83836"></a>

## FPhysicsControlAssetEditorEditMode::Render

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorEditMode.cpp, строка 127 · function

```
void FPhysicsControlAssetEditorEditMode::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 127–153

```
129 Вызывает FEdMode::Render(View, Viewport, PDI)
131 Объявляет — EPhysicsAssetEditorMeshViewMode MeshViewMode = EditorData->GetCurrentMeshViewMode(EditorData->bRunningSimulation);
133 Если (MeshViewMode != EPhysicsAssetEditorMeshViewMode::None)
135   Вызывает EditorData->EditorSkelComp->SetVisibility(true)
137   Если (MeshViewMode == EPhysicsAssetEditorMeshViewMode::Wireframe)
139     Вызывает EditorData->EditorSkelComp->SetForceWireframe(true)
141   Иначе
143     Вызывает EditorData->EditorSkelComp->SetForceWireframe(false)
146 Иначе
148   Вызывает EditorData->EditorSkelComp->SetVisibility(false)
152 Вызывает EditorData->EditorSkelComp->DebugDraw(View, PDI)
```

<a id="sym-83837"></a>

## FPhysicsControlAssetEditorEditMode::Tick

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorEditMode.cpp, строка 156 · function

```
void FPhysicsControlAssetEditorEditMode::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

AST · строки 156–186

```
158 Вызывает FEdMode::Tick(ViewportClient, DeltaTime)
160 Если (EditorData->bRunningSimulation)
163   Если (!ViewportClient->IsRealtime())
165     Вызывает EditorData->ToggleSimulation()
167     Вызывает ViewportClient->Invalidate()
170   Объявляет — UWorld* World = EditorData->PreviewScene.Pin()->GetWorld();
171   Объявляет — AWorldSettings* Setting = World->GetWorldSettings();
172   Записывает в Setting->WorldGravityZ значение EditorData->bNoGravitySimulation ? 0.0f : (EditorData->EditorOptions->bUseGravityOverride ? EditorData->EditorOptions->GravityOverrideZ : (UPhysicsSettings::Get()->DefaultGravityZ * EditorData->EditorOptions->GravScale))
177   Записывает в Setting->bWorldGravitySet значение true
180   Записывает в EditorData->EditorSkelComp->AnimationSpaceBases значение EditorData->EditorSkelComp->GetComponentSpaceTransforms()
183   Записывает в EditorData->EditorSkelComp->bUpdateJointsFromAnimation значение EditorData->EditorOptions->bUpdateJointsFromAnimation
184   Записывает в EditorData->EditorSkelComp->PhysicsTransformUpdateMode значение EditorData->EditorOptions->PhysicsUpdateMode
```

<a id="sym-83838"></a>

## FPhysicsControlAssetEditorEditMode::DrawHUD

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorEditMode.cpp, строка 189 · function

```
void FPhysicsControlAssetEditorEditMode::DrawHUD(FEditorViewportClient * ViewportClient,FViewport * Viewport,const FSceneView * View,FCanvas * Canvas)
```

Передаёт управление FEdMode::DrawHUD с аргументами ViewportClient, Viewport, View, Canvas. Сам вызов записан как отдельная инструкция.

AST · строки 189–192

```
191 Вызывает FEdMode::DrawHUD(ViewportClient, Viewport, View, Canvas)
```

<a id="sym-83839"></a>

## FPhysicsControlAssetEditorEditMode::HitNothing

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorEditMode.cpp, строка 195 · function

```
void FPhysicsControlAssetEditorEditMode::HitNothing(FEditorViewportClient * InViewportClient)
```

AST · строки 195–207

```
197 Если (InViewportClient->IsCtrlPressed() == false)
199   Вызывает EditorData->ClearSelectedBody()
202 Вызывает InViewportClient->Invalidate()
203 Если (TSharedPtr<FPhysicsControlAssetEditor> Editor = PhysicsControlAssetEditor.Pin())
205   Вызывает Editor->RefreshHierarchyTree()
```

<a id="sym-83840"></a>

## FPhysicsControlAssetEditorEditMode::HandleClick

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorEditMode.cpp, строка 210 · function

```
bool FPhysicsControlAssetEditorEditMode::HandleClick(FEditorViewportClient * InViewportClient,HHitProxy * HitProxy,const FViewportClick & Click)
```

AST · строки 210–264

```
212 Если (!EditorData->bRunningSimulation)
214   Если (Click.GetKey() == EKeys::LeftMouseButton)
216     Если (HitProxy && HitProxy->IsA(HPhysicsControlAssetEditorEdBoneProxy::StaticGetType()))
218       Объявляет — HPhysicsControlAssetEditorEdBoneProxy* BoneProxy = (HPhysicsControlAssetEditorEdBoneProxy*)HitProxy;
220       Вызывает EditorData->HitBone(BoneProxy->BodyIndex, BoneProxy->PrimType, BoneProxy->PrimIndex, InViewportClient->IsCtrlPressed() || InViewportClient->IsShiftPressed())
222       Возвращает true
224     Иначе
226       Вызывает HitNothing(InViewportClient)
229   Иначе
229     Если (Click.GetKey() == EKeys::RightMouseButton)
231       Если (HitProxy && HitProxy->IsA(HPhysicsControlAssetEditorEdBoneProxy::StaticGetType()))
233         Объявляет — HPhysicsControlAssetEditorEdBoneProxy* BoneProxy = (HPhysicsControlAssetEditorEdBoneProxy*)HitProxy;
236         Объявляет — FPhysicsControlAssetEditorData::FSelection Selection(BoneProxy->BodyIndex, BoneProxy->PrimType, BoneProxy->PrimIndex);
237         Если (!EditorData->IsBodySelected(Selection))
239           Если (!InViewportClient->IsCtrlPressed())
241             Вызывает EditorData->ClearSelectedBody()
244           Вызывает EditorData->SetSelectedBody(Selection, true)
248         Если (EditorData->GetSelectedBody())
250           Вызывает OpenBodyMenu(InViewportClient)
253         Возвращает true
255       Иначе
257         Вызывает OpenSelectionMenu(InViewportClient)
258         Возвращает true
263 Возвращает false
```

<a id="sym-83841"></a>

## OpenContextMenu

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorEditMode.cpp, строка 268 · function

```
void OpenContextMenu(const TSharedRef<FPhysicsControlAssetEditor> & PhysicsControlAssetEditor,FEditorViewportClient * InViewportClient,TFunctionRef<void (FMenuBuilder &)> InBuildMenu)
```

AST · строки 268–292

```
273 Объявляет — FMenuBuilder MenuBuilder(true, PhysicsControlAssetEditor->GetToolkitCommands());
275 Вызывает InBuildMenu(MenuBuilder)
277 Объявляет — TSharedPtr<SWidget> MenuWidget = MenuBuilder.MakeWidget();
278 Объявляет — TSharedPtr<SWidget> ParentWidget = InViewportClient->GetEditorViewportWidget();
280 Если (MenuWidget.IsValid() && ParentWidget.IsValid())
282   Объявляет — const FVector2D MouseCursorLocation = FSlateApplication::Get().GetCursorPos();
284   Вызывает FSlateApplication::Get().PushMenu( ParentWidget.ToSharedRef(), FWidgetPath(), MenuWidget.ToSharedRef(), MouseCursorLocation, FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) )
```

<a id="sym-83842"></a>

## FPhysicsControlAssetEditorEditMode::OpenBodyMenu

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorEditMode.cpp, строка 295 · function

```
void FPhysicsControlAssetEditorEditMode::OpenBodyMenu(FEditorViewportClient * InViewportClient)
```

AST · строки 295–308

```
297 Объявляет — TSharedPtr<FPhysicsControlAssetEditor> Editor = PhysicsControlAssetEditor.Pin();
298 Если (!Editor)
300   Завершает вызов без значения
302 Вызывает OpenContextMenu(Editor.ToSharedRef(), InViewportClient, [Editor](FMenuBuilder& InMenuBuilder) { Editor->BuildMenuWidgetBody(InMenuBuilder); Editor->BuildMenuWidgetSelection(InMenuBuilder); })
```

<a id="sym-83843"></a>

## FPhysicsControlAssetEditorEditMode::OpenBodyMenu::__anon00122cc30102

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorEditMode.cpp, строка 304 · function

```
FPhysicsControlAssetEditorEditMode::OpenBodyMenu::__anon00122cc30102(FMenuBuilder& InMenuBuilder)
```

Лямбда AST · строки 304–307

```
303 Захват лямбды — [Editor]
305 Вызывает Editor->BuildMenuWidgetBody(InMenuBuilder)
306 Вызывает Editor->BuildMenuWidgetSelection(InMenuBuilder)
```

<a id="sym-83844"></a>

## FPhysicsControlAssetEditorEditMode::OpenSelectionMenu

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorEditMode.cpp, строка 311 · function

```
void FPhysicsControlAssetEditorEditMode::OpenSelectionMenu(FEditorViewportClient * InViewportClient)
```

AST · строки 311–323

```
313 Объявляет — TSharedPtr<FPhysicsControlAssetEditor> Editor = PhysicsControlAssetEditor.Pin();
314 Если (!Editor)
316   Завершает вызов без значения
318 Вызывает OpenContextMenu(Editor.ToSharedRef(), InViewportClient, [Editor](FMenuBuilder& InMenuBuilder) { Editor->BuildMenuWidgetSelection(InMenuBuilder); })
```

<a id="sym-83845"></a>

## FPhysicsControlAssetEditorEditMode::OpenSelectionMenu::__anon00122cc30202

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorEditMode.cpp, строка 320 · function

```
FPhysicsControlAssetEditorEditMode::OpenSelectionMenu::__anon00122cc30202(FMenuBuilder& InMenuBuilder)
```

Лямбда AST · строки 320–322

```
319 Захват лямбды — [Editor]
321 Вызывает Editor->BuildMenuWidgetSelection(InMenuBuilder)
```

<a id="sym-83846"></a>

## FPhysicsControlAssetEditorEditMode::ReceivedFocus

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorEditMode.cpp, строка 327 · function

```
bool FPhysicsControlAssetEditorEditMode::ReceivedFocus(FEditorViewportClient * ViewportClient,FViewport * Viewport)
```

Возвращает результат IPersonaEditMode::ReceivedFocus с аргументами ViewportClient, Viewport. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 327–330

```
329 Возвращает IPersonaEditMode::ReceivedFocus(ViewportClient, Viewport)
```

<a id="sym-83847"></a>

## FPhysicsControlAssetEditorEditMode::LostFocus

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorEditMode.cpp, строка 333 · function

```
bool FPhysicsControlAssetEditorEditMode::LostFocus(FEditorViewportClient * ViewportClient,FViewport * Viewport)
```

Возвращает результат IPersonaEditMode::LostFocus с аргументами ViewportClient, Viewport. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 333–336

```
335 Возвращает IPersonaEditMode::LostFocus(ViewportClient, Viewport)
```

<a id="sym-83848"></a>

## FPhysicsControlAssetEditorEditMode::InputKey

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorEditMode.cpp, строка 339 · function

```
bool FPhysicsControlAssetEditorEditMode::InputKey(FEditorViewportClient * InViewportClient,FViewport * InViewport,FKey Key,EInputEvent Event)
```

AST · строки 339–392

```
341 Объявляет — int32 HitX = InViewport->GetMouseX();
342 Объявляет — int32 HitY = InViewport->GetMouseY();
343 Объявляет — bool bCtrlDown = InViewport->KeyState(EKeys::LeftControl) || InViewport->KeyState(EKeys::RightControl);
344 Объявляет — bool bShiftDown = InViewport->KeyState(EKeys::LeftShift) || InViewport->KeyState(EKeys::RightShift);
346 Объявляет — bool bHandled = false;
347 Если (EditorData->bRunningSimulation)
349   Если (Key == EKeys::RightMouseButton || Key == EKeys::LeftMouseButton)
351     Если (Event == IE_Pressed)
353       Записывает в bHandled значение SimMousePress(InViewportClient, Key)
355     Иначе
355       Если (Event == IE_Released)
357         Записывает в bHandled значение SimMouseRelease()
359       Иначе
362         Записывает в bHandled значение true
365   Иначе
365     Если (Key == EKeys::MouseScrollUp)
367       Записывает в bHandled значение SimMouseWheelUp(InViewportClient)
369     Иначе
369       Если (Key == EKeys::MouseScrollDown)
371         Записывает в bHandled значение SimMouseWheelDown(InViewportClient)
373       Иначе
373         Если (InViewportClient->IsFlightCameraActive())
377           Записывает в bHandled значение true
381 Если (!bHandled)
383   Записывает в bHandled значение IPersonaEditMode::InputKey(InViewportClient, InViewport, Key, Event)
386 Если (bHandled)
388   Вызывает InViewportClient->Invalidate()
391 Возвращает bHandled
```

<a id="sym-83849"></a>

## FPhysicsControlAssetEditorEditMode::InputAxis

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorEditMode.cpp, строка 395 · function

```
bool FPhysicsControlAssetEditorEditMode::InputAxis(FEditorViewportClient * InViewportClient,FViewport * InViewport,int32 ControllerId,FKey Key,float Delta,float DeltaTime)
```

AST · строки 395–425

```
397 Объявляет — bool bHandled = false;
399 Если (EditorData->bManipulating)
401   Объявляет — bool bCtrlDown = InViewport->KeyState(EKeys::LeftControl) || InViewport->KeyState(EKeys::RightControl);
403   Если (EditorData->bRunningSimulation)
405     Если (Key == EKeys::MouseX)
407       Вызывает SimMouseMove(InViewportClient, Delta, 0.0f)
409     Иначе
409       Если (Key == EKeys::MouseY)
411         Вызывает SimMouseMove(InViewportClient, 0.0f, Delta)
413     Записывает в bHandled значение true
417 Если (!bHandled)
419   Записывает в bHandled значение IPersonaEditMode::InputAxis(InViewportClient, InViewport, ControllerId, Key, Delta, DeltaTime)
422 Вызывает InViewportClient->Invalidate()
424 Возвращает bHandled
```

<a id="sym-83850"></a>

## FPhysicsControlAssetEditorEditMode::SimMousePress

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorEditMode.cpp, строка 429 · function

```
bool FPhysicsControlAssetEditorEditMode::SimMousePress(FEditorViewportClient * InViewportClient,FKey Key)
```

AST · строки 429–509

```
431 Объявляет — bool bHandled = false;
433 Объявляет — FViewport* Viewport = InViewportClient->Viewport;
435 Объявляет — bool bCtrlDown = Viewport->KeyState(EKeys::LeftControl) || Viewport->KeyState(EKeys::RightControl);
436 Объявляет — bool bShiftDown = Viewport->KeyState(EKeys::LeftShift) || Viewport->KeyState(EKeys::RightShift);
438 Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues( Viewport, InViewportClient->GetScene(), InViewportClient->EngineShowFlags));
440 Объявляет — FSceneView* View = InViewportClient->CalcSceneView(&ViewFamily);
442 Объявляет — const FViewportClick Click( View, InViewportClient, EKeys::Invalid, IE_Released, Viewport->GetMouseX(), Viewport->GetMouseY());
444 Объявляет — FHitResult Result(1.f);
445 Объявляет — bool bHit = EditorData->EditorSkelComp->LineTraceComponent( Result, Click.GetOrigin(), Click.GetOrigin() + Click.GetDirection() * EditorData->EditorOptions->InteractionDistance, FCollisionQueryParams(NAME_None, true));
448 Записывает в LastClickPos значение Click.GetClickPos()
449 Записывает в LastClickOrigin значение Click.GetOrigin()
450 Записывает в LastClickDirection значение Click.GetDirection()
451 Записывает в bLastClickHit значение bHit
452 Если (bHit)
454   Записывает в LastClickHitPos значение Result.Location
455   Записывает в LastClickHitNormal значение Result.Normal
458 Объявляет — const UPhysicsAsset* PA = EditorData->PhysicsControlAsset->GetPhysicsAsset();
459 Если (bHit && PA)
461   Вызывает check(Result.Item != INDEX_NONE)
462   Объявляет — FName BoneName = PA->SkeletalBodySetups[Result.Item]->BoneName;
464   Вызывает UE_LOGF(LogPhysics, Log, "Physics Asset Editor Click Hit Bone (%ls)", *BoneName.ToString())
466   Если (bCtrlDown || bShiftDown)
469     Если (Key == EKeys::RightMouseButton)
471       Записывает в EditorData->bManipulating значение true
472       Записывает в DragX значение 0.0f
473       Записывает в DragY значение 0.0f
474       Записывает в SimGrabPush значение 0.0f
477       Записывает в EditorData->MouseHandle->LinearDamping значение EditorData->EditorOptions->HandleLinearDamping
478       Записывает в EditorData->MouseHandle->LinearStiffness значение EditorData->EditorOptions->HandleLinearStiffness
479       Записывает в EditorData->MouseHandle->AngularDamping значение EditorData->EditorOptions->HandleAngularDamping
480       Записывает в EditorData->MouseHandle->AngularStiffness значение EditorData->EditorOptions->HandleAngularStiffness
481       Записывает в EditorData->MouseHandle->InterpolationSpeed значение EditorData->EditorOptions->InterpolationSpeed
484       Вызывает EditorData->MouseHandle->GrabComponentAtLocationWithRotation( EditorData->EditorSkelComp, BoneName, Result.Location, FRotator::ZeroRotator)
487       Объявляет — FMatrix InvViewMatrix = View->ViewMatrices.GetViewToWorld();
489       Записывает в SimGrabMinPush значение SimMinHoldDistance - (Result.Time * EditorData->EditorOptions->InteractionDistance)
491       Записывает в SimGrabLocation значение Result.Location
492       Записывает в SimGrabX значение InvViewMatrix.GetUnitAxis(EAxis::X)
493       Записывает в SimGrabY значение InvViewMatrix.GetUnitAxis(EAxis::Y)
494       Записывает в SimGrabZ значение InvViewMatrix.GetUnitAxis(EAxis::Z)
497     Иначе
497       Если (Key == EKeys::LeftMouseButton)
499         Вызывает EditorData->MouseHandle->AddImpulseAtLocation( EditorData->EditorSkelComp, Click.GetDirection() * EditorData->EditorOptions->PokeStrength, Result.Location, BoneName)
504     Записывает в bHandled значение true
508 Возвращает bHandled
```

<a id="sym-83851"></a>

## FPhysicsControlAssetEditorEditMode::SimMouseMove

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorEditMode.cpp, строка 512 · function

```
void FPhysicsControlAssetEditorEditMode::SimMouseMove(FEditorViewportClient * InViewportClient,float DeltaX,float DeltaY)
```

AST · строки 512–547

```
514 Записывает в DragX значение (float) (InViewportClient->Viewport->GetMouseX() - LastClickPos.X)
515 Записывает в DragY значение (float) (InViewportClient->Viewport->GetMouseY() - LastClickPos.Y)
517 Если (!EditorData->MouseHandle->GrabbedComponent)
519   Завершает вызов без значения
523 Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues(InViewportClient->Viewport, EditorData->PreviewScene.Pin()->GetScene(), InViewportClient->EngineShowFlags));
524 Объявляет — FSceneView* View = InViewportClient->CalcSceneView(&ViewFamily);
525 Объявляет — FVector4 ScreenOldPos = View->PixelToScreen((float) LastClickPos.X, (float) LastClickPos.Y, 1.f);
526 Объявляет — FVector4 ScreenNewPos = View->PixelToScreen(DragX + (float) LastClickPos.X, DragY + (float) LastClickPos.Y, 1.f);
527 Объявляет — FVector4 ScreenDelta = ScreenNewPos - ScreenOldPos;
528 Объявляет — FVector4 ProjectedDelta = View->ScreenToWorld(ScreenDelta);
529 Объявляет — FVector4 WorldDelta;
532 Объявляет — FVector LocalOffset = View->ViewMatrices.GetWorldToView().TransformPosition(SimGrabLocation + SimGrabZ * SimGrabPush);
534 Объявляет — double ZDistance = InViewportClient->GetViewportType() == ELevelViewportType::LVT_Perspective ? FMath::Abs(LocalOffset.Z) : 1.0;
535 Записывает в WorldDelta значение ProjectedDelta * ZDistance
538 Объявляет — FVector WorldPos = SimGrabLocation + WorldDelta + SimGrabZ * SimGrabPush;
539 Объявляет — FVector NewLocation = WorldPos;
540 Объявляет — float QuickRadius = 5 - SimGrabPush / SimHoldDistanceChangeDelta;
541 Записывает в QuickRadius значение QuickRadius < 2 ? 2 : QuickRadius
543 Вызывает DrawDebugPoint(GetWorld(), NewLocation, QuickRadius, FColorList::Red, false, 0.3f)
545 Вызывает EditorData->MouseHandle->SetTargetLocation(NewLocation)
546 Вызывает EditorData->MouseHandle->GrabbedComponent->WakeRigidBody(EditorData->MouseHandle->GrabbedBoneName)
```

<a id="sym-83852"></a>

## FPhysicsControlAssetEditorEditMode::SimMouseRelease

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorEditMode.cpp, строка 550 · function

```
bool FPhysicsControlAssetEditorEditMode::SimMouseRelease()
```

AST · строки 550–563

```
552 Записывает в EditorData->bManipulating значение false
554 Если (!EditorData->MouseHandle->GrabbedComponent)
556   Возвращает false
559 Вызывает EditorData->MouseHandle->GrabbedComponent->WakeRigidBody(EditorData->MouseHandle->GrabbedBoneName)
560 Вызывает EditorData->MouseHandle->ReleaseComponent()
562 Возвращает true
```

<a id="sym-83853"></a>

## FPhysicsControlAssetEditorEditMode::SimMouseWheelUp

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorEditMode.cpp, строка 566 · function

```
bool FPhysicsControlAssetEditorEditMode::SimMouseWheelUp(FEditorViewportClient * InViewportClient)
```

AST · строки 566–578

```
568 Если (!EditorData->MouseHandle->GrabbedComponent)
570   Возвращает false
573 Обновляет SimGrabPush операцией += с SimHoldDistanceChangeDelta
575 Вызывает SimMouseMove(InViewportClient, 0.0f, 0.0f)
577 Возвращает true
```

<a id="sym-83854"></a>

## FPhysicsControlAssetEditorEditMode::SimMouseWheelDown

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorEditMode.cpp, строка 581 · function

```
bool FPhysicsControlAssetEditorEditMode::SimMouseWheelDown(FEditorViewportClient * InViewportClient)
```

AST · строки 581–594

```
583 Если (!EditorData->MouseHandle->GrabbedComponent)
585   Возвращает false
588 Обновляет SimGrabPush операцией -= с SimHoldDistanceChangeDelta
589 Записывает в SimGrabPush значение FMath::Max(SimGrabMinPush, SimGrabPush)
591 Вызывает SimMouseMove(InViewportClient, 0.0f, 0.0f)
593 Возвращает true
```

<a id="sym-83855"></a>

## IMPLEMENT_HIT_PROXY

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorHitProxies.cpp, строка 5 · prototype

```
IMPLEMENT_HIT_PROXY(HPhysicsControlAssetEditorEdBoneProxy,HHitProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-83856"></a>

## IMPLEMENT_HIT_PROXY

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorHitProxies.cpp, строка 6 · prototype

```
IMPLEMENT_HIT_PROXY(HPhysicsControlAssetEditorEdBoneNameProxy,HHitProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-83857"></a>

## HPhysicsControlAssetEditorEdBoneProxy::DECLARE_HIT_PROXY

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorHitProxies.h, строка 16 · prototype

```
HPhysicsControlAssetEditorEdBoneProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-83858"></a>

## HPhysicsControlAssetEditorEdBoneProxy::HPhysicsControlAssetEditorEdBoneProxy

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorHitProxies.h, строка 22 · function

```
HPhysicsControlAssetEditorEdBoneProxy::HPhysicsControlAssetEditorEdBoneProxy(int32 InBodyIndex,EAggCollisionShape::Type InPrimType,int32 InPrimIndex)
```

AST · строки 22–26

```
23 Инициализирует — : HHitProxy(HPP_World) , BodyIndex(InBodyIndex) , PrimType(InPrimType) , PrimIndex(InPrimIndex)
26 Пустое тело функции.
```

<a id="sym-83859"></a>

## HPhysicsControlAssetEditorEdBoneProxy::GetMouseCursor

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorHitProxies.h, строка 28 · function

```
EMouseCursor::Type HPhysicsControlAssetEditorEdBoneProxy::GetMouseCursor()
```

AST · строки 28–31

```
30 Возвращает EMouseCursor::Crosshairs
```

<a id="sym-83860"></a>

## HPhysicsControlAssetEditorEdBoneProxy::AlwaysAllowsTranslucentPrimitives

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorHitProxies.h, строка 33 · function

```
bool HPhysicsControlAssetEditorEdBoneProxy::AlwaysAllowsTranslucentPrimitives() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–36

```
35 Возвращает true
```

<a id="sym-83861"></a>

## HPhysicsControlAssetEditorEdBoneNameProxy::DECLARE_HIT_PROXY

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorHitProxies.h, строка 41 · prototype

```
HPhysicsControlAssetEditorEdBoneNameProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-83862"></a>

## HPhysicsControlAssetEditorEdBoneNameProxy::HPhysicsControlAssetEditorEdBoneNameProxy

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorHitProxies.h, строка 45 · function

```
HPhysicsControlAssetEditorEdBoneNameProxy::HPhysicsControlAssetEditorEdBoneNameProxy(int32 InBoneIndex)
```

AST · строки 45–47

```
46 Инициализирует — : HHitProxy(HPP_Foreground) , BoneIndex(InBoneIndex)
47 Пустое тело функции.
```

<a id="sym-83863"></a>

## HPhysicsControlAssetEditorEdBoneNameProxy::AlwaysAllowsTranslucentPrimitives

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorHitProxies.h, строка 49 · function

```
bool HPhysicsControlAssetEditorEdBoneNameProxy::AlwaysAllowsTranslucentPrimitives() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 49–52

```
51 Возвращает true
```

<a id="sym-83864"></a>

## UPhysicsControlAssetEditorPhysicsHandleComponent::UPhysicsControlAssetEditorPhysicsHandleComponent

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorPhysicsHandleComponent.cpp, строка 9 · function

```
UPhysicsControlAssetEditorPhysicsHandleComponent::UPhysicsControlAssetEditorPhysicsHandleComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–14

```
11 Инициализирует — : Super(ObjectInitializer) , bAnimInstanceMode(false)
13 Пустое тело функции.
```

<a id="sym-83865"></a>

## UPhysicsControlAssetEditorPhysicsHandleComponent::UpdateHandleTransform

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorPhysicsHandleComponent.cpp, строка 17 · function

```
void UPhysicsControlAssetEditorPhysicsHandleComponent::UpdateHandleTransform(const FTransform & NewTransform)
```

AST · строки 17–29

```
19 Вызывает Super::UpdateHandleTransform(NewTransform)
20 Если (bAnimInstanceMode)
22   Объявляет — UPhysicsControlAssetEditorSkeletalMeshComponent* PhysicsControlAssetEditorSkeletalMeshComponent = Cast<UPhysicsControlAssetEditorSkeletalMeshComponent>(GrabbedComponent);
24   Если (PhysicsControlAssetEditorSkeletalMeshComponent != nullptr)
26     Вызывает PhysicsControlAssetEditorSkeletalMeshComponent->UpdateHandleTransform(NewTransform)
```

<a id="sym-83866"></a>

## UPhysicsControlAssetEditorPhysicsHandleComponent::UpdateDriveSettings

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorPhysicsHandleComponent.cpp, строка 32 · function

```
void UPhysicsControlAssetEditorPhysicsHandleComponent::UpdateDriveSettings()
```

AST · строки 32–45

```
34 Вызывает Super::UpdateDriveSettings()
35 Если (bAnimInstanceMode)
37   Объявляет — UPhysicsControlAssetEditorSkeletalMeshComponent* PhysicsControlAssetEditorSkeletalMeshComponent = Cast<UPhysicsControlAssetEditorSkeletalMeshComponent>(GrabbedComponent);
39   Если (PhysicsControlAssetEditorSkeletalMeshComponent != nullptr)
41     Вызывает PhysicsControlAssetEditorSkeletalMeshComponent->UpdateDriveSettings( bSoftLinearConstraint, LinearStiffness, LinearDamping)
```

<a id="sym-83867"></a>

## UPhysicsControlAssetEditorPhysicsHandleComponent::SetAnimInstanceMode

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorPhysicsHandleComponent.cpp, строка 48 · function

```
void UPhysicsControlAssetEditorPhysicsHandleComponent::SetAnimInstanceMode(bool bInAnimInstanceMode)
```

Выполняет присваивание bAnimInstanceMode из bInAnimInstanceMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 48–51

```
50 Записывает в bAnimInstanceMode значение bInAnimInstanceMode
```

<a id="sym-83868"></a>

## UPhysicsControlAssetEditorPhysicsHandleComponent::GrabComponentImp

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorPhysicsHandleComponent.cpp, строка 54 · function

```
void UPhysicsControlAssetEditorPhysicsHandleComponent::GrabComponentImp(class UPrimitiveComponent * Component,FName InBoneName,const FVector & Location,const FRotator & Rotation,bool InbRotationConstrained)
```

AST · строки 54–70

```
58 Вызывает Super::GrabComponentImp(Component, InBoneName, Location, Rotation, InbRotationConstrained)
59 Если (bAnimInstanceMode)
61   Записывает в TargetTransform значение CurrentTransform = FTransform(Rotation, Location)
63   Объявляет — UPhysicsControlAssetEditorSkeletalMeshComponent* PhysicsControlAssetEditorSkeletalMeshComponent = Cast<UPhysicsControlAssetEditorSkeletalMeshComponent>(Component);
65   Если (PhysicsControlAssetEditorSkeletalMeshComponent != nullptr)
67     Вызывает PhysicsControlAssetEditorSkeletalMeshComponent->Grab(InBoneName, Location, Rotation, InbRotationConstrained)
```

<a id="sym-83869"></a>

## UPhysicsControlAssetEditorPhysicsHandleComponent::ReleaseComponent

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorPhysicsHandleComponent.cpp, строка 73 · function

```
void UPhysicsControlAssetEditorPhysicsHandleComponent::ReleaseComponent()
```

AST · строки 73–85

```
75 Если (bAnimInstanceMode)
77   Объявляет — UPhysicsControlAssetEditorSkeletalMeshComponent* PhysicsControlAssetEditorSkeletalMeshComponent = Cast<UPhysicsControlAssetEditorSkeletalMeshComponent>(GrabbedComponent);
79   Если (PhysicsControlAssetEditorSkeletalMeshComponent != nullptr)
81     Вызывает PhysicsControlAssetEditorSkeletalMeshComponent->Ungrab()
84 Вызывает Super::ReleaseComponent()
```

<a id="sym-83870"></a>

## UPhysicsControlAssetEditorPhysicsHandleComponent::AddImpulseAtLocation

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorPhysicsHandleComponent.cpp, строка 88 · function

```
void UPhysicsControlAssetEditorPhysicsHandleComponent::AddImpulseAtLocation(UPhysicsControlAssetEditorSkeletalMeshComponent * PhysicsControlAssetEditorSkeletalMeshComponent,FVector Impulse,FVector Location,FName BoneName)
```

AST · строки 88–110

```
92 Если (bAnimInstanceMode)
94   Вызывает PhysicsControlAssetEditorSkeletalMeshComponent->AddImpulseAtLocation(Impulse, Location, BoneName)
96 Иначе
98   Объявляет — FBodyInstance* BodyInstance = PhysicsControlAssetEditorSkeletalMeshComponent->GetBodyInstance(BoneName);
99   Если (!BodyInstance)
101     Завершает вызов без значения
104   Если (BodyInstance->WeldParent != nullptr)
106     Записывает в BodyInstance значение BodyInstance->WeldParent
108   Вызывает BodyInstance->AddImpulseAtPosition(Impulse, Location)
```

<a id="sym-83871"></a>

## UPhysicsControlAssetEditorPhysicsHandleComponent::SetAnimInstanceMode

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorPhysicsHandleComponent.h, строка 22 · prototype

```
void UPhysicsControlAssetEditorPhysicsHandleComponent::SetAnimInstanceMode(bool bInAnimInstanceMode)
```

[Разбор связанной реализации](symbols-0084.md#sym-83867)

<a id="sym-83872"></a>

## UPhysicsControlAssetEditorPhysicsHandleComponent::ReleaseComponent

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorPhysicsHandleComponent.h, строка 24 · prototype

```
void UPhysicsControlAssetEditorPhysicsHandleComponent::ReleaseComponent()
```

[Разбор связанной реализации](symbols-0084.md#sym-83869)

<a id="sym-83873"></a>

## UPhysicsControlAssetEditorPhysicsHandleComponent::AddImpulseAtLocation

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorPhysicsHandleComponent.h, строка 26 · prototype

```
void UPhysicsControlAssetEditorPhysicsHandleComponent::AddImpulseAtLocation(UPhysicsControlAssetEditorSkeletalMeshComponent * PhysicsControlAssetEditorSkeletalMeshComponent,FVector Impulse,FVector Location,FName BoneName)
```

[Разбор связанной реализации](symbols-0084.md#sym-83870)

<a id="sym-83874"></a>

## UPhysicsControlAssetEditorPhysicsHandleComponent::UpdateHandleTransform

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorPhysicsHandleComponent.h, строка 31 · prototype

```
void UPhysicsControlAssetEditorPhysicsHandleComponent::UpdateHandleTransform(const FTransform & NewTransform)
```

[Разбор связанной реализации](symbols-0084.md#sym-83865)

<a id="sym-83875"></a>

## UPhysicsControlAssetEditorPhysicsHandleComponent::UpdateDriveSettings

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorPhysicsHandleComponent.h, строка 32 · prototype

```
void UPhysicsControlAssetEditorPhysicsHandleComponent::UpdateDriveSettings()
```

[Разбор связанной реализации](symbols-0084.md#sym-83866)

<a id="sym-83876"></a>

## UPhysicsControlAssetEditorPhysicsHandleComponent::GrabComponentImp

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorPhysicsHandleComponent.h, строка 33 · prototype

```
void UPhysicsControlAssetEditorPhysicsHandleComponent::GrabComponentImp(class UPrimitiveComponent * Component,FName InBoneName,const FVector & Location,const FRotator & Rotation,bool bRotationConstrained)
```

[Разбор связанной реализации](symbols-0084.md#sym-83868)

<a id="sym-83877"></a>

## UPhysicsControlAssetEditorSkeletalMeshComponent::UPhysicsControlAssetEditorSkeletalMeshComponent

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorSkeletalMeshComponent.cpp, строка 31 · function

```
UPhysicsControlAssetEditorSkeletalMeshComponent::UPhysicsControlAssetEditorSkeletalMeshComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 31–72

```
32 Инициализирует — : Super(ObjectInitializer) , BoneUnselectedColor(170, 155, 225) , NoCollisionColor(200, 200, 200) , FixedColor(125, 125, 0) , ConstraintBone1Color(255, 166, 0) , ConstraintBone2Color(0, 150, 150) , HierarchyDrawColor(220, 255, 220) , AnimSkelDrawColor(255, 64, 64) , COMRenderSize(5.0f) , InfluenceLineLength(2.0f) , InfluenceLineColor(0, 255, 0)
44 Если (!HasAnyFlags(RF_DefaultSubObject | RF_ArchetypeObject | RF_ClassDefaultObject))
47   Объявляет — UMaterialInterface* BaseElemSelectedMaterial = LoadObject<UMaterialInterface>(NULL, TEXT("/Engine/EditorMaterials/PhAT_ElemSelectedMaterial.PhAT_ElemSelectedMaterial"), NULL, LOAD_None, NULL);
48   Записывает в ElemSelectedMaterial значение UMaterialInstanceDynamic::Create(BaseElemSelectedMaterial, GetTransientPackage())
49   Вызывает check(ElemSelectedMaterial)
51   Записывает в BoneMaterialHit значение UMaterial::GetDefaultMaterial(MD_Surface)
52   Вызывает check(BoneMaterialHit)
54   Объявляет — UMaterialInterface* BaseBoneUnselectedMaterial = LoadObject<UMaterialInterface>(NULL, TEXT("/Engine/EditorMaterials/PhAT_UnselectedMaterial.PhAT_UnselectedMaterial"), NULL, LOAD_None, NULL);
55   Записывает в BoneUnselectedMaterial значение UMaterialInstanceDynamic::Create(BaseBoneUnselectedMaterial, GetTransientPackage())
56   Вызывает check(BoneUnselectedMaterial)
58   Объявляет — UMaterialInterface* BaseBoneNoCollisionMaterial = LoadObject<UMaterialInterface>(NULL, TEXT("/Engine/EditorMaterials/PhAT_NoCollisionMaterial.PhAT_NoCollisionMaterial"), NULL, LOAD_None, NULL);
59   Записывает в BoneNoCollisionMaterial значение UMaterialInstanceDynamic::Create(BaseBoneNoCollisionMaterial, GetTransientPackage())
60   Вызывает check(BoneNoCollisionMaterial)
63   Записывает в KinematicBonesUpdateType значение EKinematicBonesUpdateToPhysics::SkipSimulatingBones
64   Записывает в bUpdateJointsFromAnimation значение false
65   Вызывает SetForcedLOD(1)
67   Объявляет — static FName CollisionProfileName(TEXT("PhysicsActor"));
68   Вызывает SetCollisionProfileName(CollisionProfileName)
71 Записывает в bSelectable значение false
```

<a id="sym-83878"></a>

## UPhysicsControlAssetEditorSkeletalMeshComponent::CreatePreviewInstance

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorSkeletalMeshComponent.cpp, строка 74 · function

```
TObjectPtr<UAnimPreviewInstance> UPhysicsControlAssetEditorSkeletalMeshComponent::CreatePreviewInstance()
```

AST · строки 74–77

```
76 Возвращает NewObject<UPhysicsControlAssetEditorAnimInstance>(this, TEXT("PhysicsAssetEditorPreviewInstance"))
```

<a id="sym-83879"></a>

## UPhysicsControlAssetEditorSkeletalMeshComponent::DebugDraw

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorSkeletalMeshComponent.cpp, строка 79 · function

```
void UPhysicsControlAssetEditorSkeletalMeshComponent::DebugDraw(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 79–160

```
81 Если (!EditorData)
84   Завершает вызов без значения
87 Объявляет — UPhysicsAsset* const PhysicsAsset = GetPhysicsAsset();
89 Если (!PhysicsAsset)
92   Завершает вызов без значения
95 Объявляет — EPhysicsAssetEditorCollisionViewMode CollisionViewMode = EditorData->GetCurrentCollisionViewMode(EditorData->bRunningSimulation);
98 Объявляет — static FName OpacityName(TEXT("Opacity"));
99 Вызывает ElemSelectedMaterial->SetScalarParameterValue(OpacityName, EditorData->EditorOptions->CollisionOpacity)
100 Вызывает BoneUnselectedMaterial->SetScalarParameterValue(OpacityName, EditorData->EditorOptions->bSolidRenderingForSelectedOnly ? 0.0f : EditorData->EditorOptions->CollisionOpacity)
101 Вызывает BoneNoCollisionMaterial->SetScalarParameterValue(OpacityName, EditorData->EditorOptions->bSolidRenderingForSelectedOnly ? 0.0f : EditorData->EditorOptions->CollisionOpacity)
103 Объявляет — static FName SelectionColorName(TEXT("SelectionColor"));
104 Объявляет — const FSlateColor SelectionColor = FAppStyle::GetSlateColor(SelectionColorName);
105 Объявляет — const FLinearColor LinearSelectionColor(SelectionColor.IsColorSpecified() ? SelectionColor.GetSpecifiedColor() : FLinearColor::White);
107 Вызывает ElemSelectedMaterial->SetVectorParameterValue(SelectionColorName, LinearSelectionColor)
109 Объявляет — FPhysicsAssetRenderSettings* const RenderSettings = UPhysicsAssetRenderUtilities::GetSettings(PhysicsAsset);
111 Если (RenderSettings)
115   Записывает в RenderSettings->CollisionViewMode значение EditorData->GetCurrentCollisionViewMode(EditorData->bRunningSimulation)
116   Записывает в RenderSettings->ConstraintViewMode значение EditorData->GetCurrentConstraintViewMode(EditorData->bRunningSimulation)
117   Записывает в RenderSettings->ConstraintDrawSize значение EditorData->EditorOptions->ConstraintDrawSize
118   Записывает в RenderSettings->PhysicsBlend значение EditorData->EditorOptions->PhysicsBlend
119   Записывает в RenderSettings->bHideKinematicBodies значение EditorData->EditorOptions->bHideKinematicBodies
120   Записывает в RenderSettings->bHideSimulatedBodies значение EditorData->EditorOptions->bHideSimulatedBodies
121   Записывает в RenderSettings->bDrawViolatedLimits значение EditorData->EditorOptions->bDrawViolatedLimits
125   Объявляет — auto TransformFn = [this]( const UPhysicsAsset* PhysicsAsset, const FTransform& BoneTM, const int32 BodyIndex, const EAggCollisionShape::Type PrimType, const int32 PrimIndex, const float Scale) { return this->GetPrimitiveTransform(BoneTM, BodyIndex, PrimType, PrimIndex, Scale); };
131   Объявляет — auto ColorFn = [this]( const int32 BodyIndex, const EAggCollisionShape::Type PrimitiveType, const int32 PrimitiveIndex, const FPhysicsAssetRenderSettings& Settings) { return this->GetPrimitiveColor(BodyIndex, PrimitiveType, PrimitiveIndex); };
137   Объявляет — auto MaterialFn = [this]( const int32 BodyIndex, const EAggCollisionShape::Type PrimitiveType, const int32 PrimitiveIndex, const FPhysicsAssetRenderSettings& Settings) { return this->GetPrimitiveMaterial(BodyIndex, PrimitiveType, PrimitiveIndex); };
143   Объявляет — auto HitProxyFn = []( const int32 BodyIndex, const EAggCollisionShape::Type PrimitiveType, const int32 PrimitiveIndex) { return new HPhysicsControlAssetEditorEdBoneProxy(BodyIndex, PrimitiveType, PrimitiveIndex); };
149   Вызывает PhysicsAssetRender::DebugDrawBodies(this, PhysicsAsset, PDI, ColorFn, MaterialFn, TransformFn, HitProxyFn)
154   Объявляет — auto HitProxyFn = [](const int32 InConstraintIndex) { return nullptr; };
155   Объявляет — auto IsConstraintSelectedFn = [this](const uint32 InConstraintIndex) { return false; };
157   Вызывает PhysicsAssetRender::DebugDrawConstraints(this, PhysicsAsset, PDI, IsConstraintSelectedFn, EditorData->bRunningSimulation, HitProxyFn)
```

<a id="sym-83880"></a>

## UPhysicsControlAssetEditorSkeletalMeshComponent::DebugDraw::__anon85a7644d0102

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorSkeletalMeshComponent.cpp, строка 128 · function

```
UPhysicsControlAssetEditorSkeletalMeshComponent::DebugDraw::__anon85a7644d0102( const UPhysicsAsset* PhysicsAsset, const FTransform& BoneTM, const int32 BodyIndex, const EAggCollisionShape::Type PrimType, const int32 PrimIndex, const float Scale)
```

Лямбда AST · строки 128–130

```
125 Захват лямбды — [this]
129 Возвращает this->GetPrimitiveTransform(BoneTM, BodyIndex, PrimType, PrimIndex, Scale)
```

<a id="sym-83881"></a>

## UPhysicsControlAssetEditorSkeletalMeshComponent::DebugDraw::__anon85a7644d0202

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorSkeletalMeshComponent.cpp, строка 134 · function

```
UPhysicsControlAssetEditorSkeletalMeshComponent::DebugDraw::__anon85a7644d0202( const int32 BodyIndex, const EAggCollisionShape::Type PrimitiveType, const int32 PrimitiveIndex, const FPhysicsAssetRenderSettings& Settings)
```

Лямбда AST · строки 134–136

```
131 Захват лямбды — [this]
135 Возвращает this->GetPrimitiveColor(BodyIndex, PrimitiveType, PrimitiveIndex)
```

<a id="sym-83882"></a>

## UPhysicsControlAssetEditorSkeletalMeshComponent::DebugDraw::__anon85a7644d0302

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorSkeletalMeshComponent.cpp, строка 140 · function

```
UPhysicsControlAssetEditorSkeletalMeshComponent::DebugDraw::__anon85a7644d0302( const int32 BodyIndex, const EAggCollisionShape::Type PrimitiveType, const int32 PrimitiveIndex, const FPhysicsAssetRenderSettings& Settings)
```

Лямбда AST · строки 140–142

```
137 Захват лямбды — [this]
141 Возвращает this->GetPrimitiveMaterial(BodyIndex, PrimitiveType, PrimitiveIndex)
```

<a id="sym-83883"></a>

## UPhysicsControlAssetEditorSkeletalMeshComponent::DebugDraw::__anon85a7644d0402

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorSkeletalMeshComponent.cpp, строка 145 · function

```
UPhysicsControlAssetEditorSkeletalMeshComponent::DebugDraw::__anon85a7644d0402( const int32 BodyIndex, const EAggCollisionShape::Type PrimitiveType, const int32 PrimitiveIndex)
```

Лямбда AST · строки 145–147

```
143 Захват лямбды — []
146 Возвращает new HPhysicsControlAssetEditorEdBoneProxy(BodyIndex, PrimitiveType, PrimitiveIndex)
```

<a id="sym-83884"></a>

## UPhysicsControlAssetEditorSkeletalMeshComponent::DebugDraw::__anon85a7644d0502

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorSkeletalMeshComponent.cpp, строка 154 · function

```
UPhysicsControlAssetEditorSkeletalMeshComponent::DebugDraw::__anon85a7644d0502(const int32 InConstraintIndex)
```

Лямбда AST · строки 154–154

```
154 Захват лямбды — []
154 Возвращает nullptr
```

<a id="sym-83885"></a>

## UPhysicsControlAssetEditorSkeletalMeshComponent::DebugDraw::__anon85a7644d0602

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorSkeletalMeshComponent.cpp, строка 155 · function

```
UPhysicsControlAssetEditorSkeletalMeshComponent::DebugDraw::__anon85a7644d0602(const uint32 InConstraintIndex)
```

Лямбда AST · строки 155–155

```
155 Захват лямбды — [this]
155 Возвращает false
```

<a id="sym-83886"></a>

## UPhysicsControlAssetEditorSkeletalMeshComponent::CreateSceneProxy

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorSkeletalMeshComponent.cpp, строка 162 · function

```
FPrimitiveSceneProxy * UPhysicsControlAssetEditorSkeletalMeshComponent::CreateSceneProxy()
```

AST · строки 162–179

```
164 Если (!EditorData)
168   Возвращает UDebugSkelMeshComponent::CreateSceneProxy()
171 Объявляет — FPrimitiveSceneProxy* Proxy = NULL;
172 Объявляет — EPhysicsAssetEditorMeshViewMode MeshViewMode = EditorData->GetCurrentMeshViewMode(EditorData->bRunningSimulation);
173 Если (MeshViewMode != EPhysicsAssetEditorMeshViewMode::None)
175   Записывает в Proxy значение UDebugSkelMeshComponent::CreateSceneProxy()
178 Возвращает Proxy
```

<a id="sym-83887"></a>

## UPhysicsControlAssetEditorSkeletalMeshComponent::GetPrimitiveTransform

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorSkeletalMeshComponent.cpp, строка 181 · function

```
FTransform UPhysicsControlAssetEditorSkeletalMeshComponent::GetPrimitiveTransform(const FTransform & BoneTM,const int32 BodyIndex,const EAggCollisionShape::Type PrimType,const int32 PrimIndex,const float Scale) const
```

AST · строки 181–259

```
183 Если (!EditorData)
185   Возвращает FTransform::Identity
188 Объявляет — UPhysicsControlAsset* PhysicsControlAsset = EditorData->PhysicsControlAsset;
189 Объявляет — UPhysicsAsset* PhysicsAsset = PhysicsControlAsset ? PhysicsControlAsset->GetPhysicsAsset() : nullptr;
190 Если (!PhysicsAsset)
192   Вызывает UE_LOGF(LogPhysicsControl, Warning, "GetPrimitiveTransform - no physics asset")
193   Возвращает FTransform::Identity
196 Если (!PhysicsAsset->SkeletalBodySetups.IsValidIndex(BodyIndex))
198   Вызывает UE_LOGF(LogPhysicsControl, Warning, "GetPrimitiveTransform - body index out of range")
199   Возвращает FTransform::Identity
202 Объявляет — UBodySetup* SharedBodySetup = PhysicsAsset->SkeletalBodySetups[BodyIndex];
203 Если (!SharedBodySetup)
205   Вызывает UE_LOGF(LogPhysicsControl, Warning, "GetPrimitiveTransform - no body setup")
206   Возвращает FTransform::Identity
209 Объявляет — FVector Scale3D(Scale);
211 Объявляет — FTransform ManTM = FTransform::Identity;
213 Если (PrimType == EAggCollisionShape::Sphere)
215   Объявляет — FTransform PrimTM = ManTM * SharedBodySetup->AggGeom.SphereElems[PrimIndex].GetTransform();
216   Вызывает PrimTM.ScaleTranslation(Scale3D)
217   Возвращает PrimTM * BoneTM
219 Иначе
219   Если (PrimType == EAggCollisionShape::Box)
221     Объявляет — FTransform PrimTM = ManTM * SharedBodySetup->AggGeom.BoxElems[PrimIndex].GetTransform();
222     Вызывает PrimTM.ScaleTranslation(Scale3D)
223     Возвращает PrimTM * BoneTM
225   Иначе
225     Если (PrimType == EAggCollisionShape::Sphyl)
227       Объявляет — FTransform PrimTM = ManTM * SharedBodySetup->AggGeom.SphylElems[PrimIndex].GetTransform();
228       Вызывает PrimTM.ScaleTranslation(Scale3D)
229       Возвращает PrimTM * BoneTM
231     Иначе
231       Если (PrimType == EAggCollisionShape::Convex)
233         Объявляет — FTransform PrimTM = ManTM * SharedBodySetup->AggGeom.ConvexElems[PrimIndex].GetTransform();
234         Вызывает PrimTM.ScaleTranslation(Scale3D)
235         Возвращает PrimTM * BoneTM
237       Иначе
237         Если (PrimType == EAggCollisionShape::TaperedCapsule)
239           Объявляет — FTransform PrimTM = ManTM * SharedBodySetup->AggGeom.TaperedCapsuleElems[PrimIndex].GetTransform();
240           Вызывает PrimTM.ScaleTranslation(Scale3D)
241           Возвращает PrimTM * BoneTM
243         Иначе
243           Если (PrimType == EAggCollisionShape::LevelSet)
245             Объявляет — FTransform PrimTM = ManTM * SharedBodySetup->AggGeom.LevelSetElems[PrimIndex].GetTransform();
246             Вызывает PrimTM.ScaleTranslation(Scale3D)
247             Возвращает PrimTM * BoneTM
249           Иначе
249             Если (PrimType == EAggCollisionShape::SkinnedLevelSet)
251               Объявляет — FTransform PrimTM = ManTM * SharedBodySetup->AggGeom.SkinnedLevelSetElems[PrimIndex].GetTransform();
252               Вызывает PrimTM.ScaleTranslation(Scale3D)
253               Возвращает PrimTM * BoneTM
257 Вызывает check(0)
258 Возвращает FTransform::Identity
```

<a id="sym-83888"></a>

## UPhysicsControlAssetEditorSkeletalMeshComponent::GetPrimitiveColor

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorSkeletalMeshComponent.cpp, строка 261 · function

```
FColor UPhysicsControlAssetEditorSkeletalMeshComponent::GetPrimitiveColor(const int32 BodyIndex,const EAggCollisionShape::Type PrimitiveType,const int32 PrimitiveIndex) const
```

AST · строки 261–330

```
263 Если (!EditorData)
265   Возвращает BoneUnselectedColor
268 Объявляет — UPhysicsControlAsset* PhysicsControlAsset = EditorData->PhysicsControlAsset;
269 Объявляет — UPhysicsAsset* PhysicsAsset = PhysicsControlAsset ? PhysicsControlAsset->GetPhysicsAsset() : nullptr;
270 Если (!PhysicsAsset)
272   Вызывает UE_LOGF(LogPhysicsControl, Warning, "GetPrimitiveColor - no physics asset")
273   Возвращает BoneUnselectedColor
276 Если (!PhysicsAsset->SkeletalBodySetups.IsValidIndex(BodyIndex))
278   Вызывает UE_LOGF(LogPhysicsControl, Warning, "GetPrimitiveColor - body index out of range")
279   Возвращает BoneUnselectedColor
282 Объявляет — UBodySetup* SharedBodySetup = PhysicsAsset->SkeletalBodySetups[BodyIndex];
283 Если (!SharedBodySetup)
285   Вызывает UE_LOGF(LogPhysicsControl, Warning, "GetPrimitiveColor - no body setup")
286   Возвращает BoneUnselectedColor
289 Объявляет — FPhysicsControlAssetEditorData::FSelection Body(BodyIndex, PrimitiveType, PrimitiveIndex);
291 Объявляет — static FName SelectionColorName(TEXT("SelectionColor"));
292 Объявляет — const FSlateColor SelectionColor = FAppStyle::GetSlateColor(SelectionColorName);
293 Объявляет — const FLinearColor SelectionColorLinear(SelectionColor.IsColorSpecified() ? SelectionColor.GetSpecifiedColor() : FLinearColor::White);
294 Объявляет — const FColor ElemSelectedColor = SelectionColorLinear.ToFColor(true);
295 Объявляет — const FColor ElemSelectedBodyColor = (SelectionColorLinear* 0.5f).ToFColor(true);
297 Объявляет — bool bInBody = false;
298 Цикл — for (int32 i = 0; i<EditorData->SelectedBodies.Num(); ++i)
300   Если (BodyIndex == EditorData->SelectedBodies[i].Index)
302     Записывает в bInBody значение true
305   Если (Body == EditorData->SelectedBodies[i] && !EditorData->bRunningSimulation)
307     Возвращает ElemSelectedColor
311 Если (bInBody && !EditorData->bRunningSimulation)
313   Возвращает ElemSelectedBodyColor
315 Если (PrimitiveType == EAggCollisionShape::TaperedCapsule)
317   Возвращает NoCollisionColor
320 Если (EditorData->bRunningSimulation)
322   Объявляет — const bool bIsSimulatedAtAll = SharedBodySetup->PhysicsType == PhysType_Simulated || (SharedBodySetup->PhysicsType == PhysType_Default && EditorData->EditorOptions->PhysicsBlend > 0.f);
323   Если (!bIsSimulatedAtAll)
325     Возвращает FixedColor
329 Возвращает BoneUnselectedColor
```

<a id="sym-83889"></a>

## UPhysicsControlAssetEditorSkeletalMeshComponent::GetPrimitiveMaterial

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorSkeletalMeshComponent.cpp, строка 332 · function

```
UMaterialInterface * UPhysicsControlAssetEditorSkeletalMeshComponent::GetPrimitiveMaterial(const int32 BodyIndex,const EAggCollisionShape::Type PrimitiveType,const int32 PrimitiveIndex) const
```

AST · строки 332–360

```
334 Если (!EditorData)
336   Возвращает BoneUnselectedMaterial
339 Если (EditorData->bRunningSimulation)
341   Возвращает PrimitiveType == EAggCollisionShape::TaperedCapsule ? BoneNoCollisionMaterial : BoneUnselectedMaterial
344 Объявляет — FPhysicsControlAssetEditorData::FSelection Body(BodyIndex, PrimitiveType, PrimitiveIndex);
346 Цикл — for (int32 i = 0; i < EditorData->SelectedBodies.Num(); ++i)
348   Если (Body == EditorData->SelectedBodies[i] && !EditorData->bRunningSimulation)
350     Возвращает ElemSelectedMaterial
354 Если (PrimitiveType == EAggCollisionShape::TaperedCapsule)
356   Возвращает BoneNoCollisionMaterial
359 Возвращает BoneUnselectedMaterial
```

<a id="sym-83890"></a>

## UPhysicsControlAssetEditorSkeletalMeshComponent::RefreshBoneTransforms

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorSkeletalMeshComponent.cpp, строка 362 · function

```
void UPhysicsControlAssetEditorSkeletalMeshComponent::RefreshBoneTransforms(FActorComponentTickFunction * TickFunction)
```

AST · строки 362–375

```
364 Вызывает Super::RefreshBoneTransforms(TickFunction)
368 Если (ShouldBlendPhysicsBones())
370   Записывает в bNeedToFlipSpaceBaseBuffers значение true
371   Вызывает FinalizeBoneTransform()
372   Записывает в bNeedToFlipSpaceBaseBuffers значение true
374 Вызывает UpdateSkinnedLevelSets()
```

<a id="sym-83891"></a>

## UPhysicsControlAssetEditorSkeletalMeshComponent::AddImpulseAtLocation

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorSkeletalMeshComponent.cpp, строка 377 · function

```
void UPhysicsControlAssetEditorSkeletalMeshComponent::AddImpulseAtLocation(FVector Impulse,FVector Location,FName BoneName)
```

AST · строки 377–383

```
379 Если (PreviewInstance != nullptr)
381   Вызывает PreviewInstance->AddImpulseAtLocation(Impulse, Location, BoneName)
```

<a id="sym-83892"></a>

## UPhysicsControlAssetEditorSkeletalMeshComponent::ShouldCreatePhysicsState

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorSkeletalMeshComponent.cpp, строка 385 · function

```
bool UPhysicsControlAssetEditorSkeletalMeshComponent::ShouldCreatePhysicsState() const
```

Возвращает результат Super::ShouldCreatePhysicsState без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 385–392

```
391 Возвращает Super::ShouldCreatePhysicsState()
```

<a id="sym-83893"></a>

## UPhysicsControlAssetEditorSkeletalMeshComponent::Grab

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorSkeletalMeshComponent.cpp, строка 395 · function

```
void UPhysicsControlAssetEditorSkeletalMeshComponent::Grab(FName InBoneName,const FVector & Location,const FRotator & Rotation,bool bRotationConstrained)
```

AST · строки 395–403

```
397 Объявляет — UPhysicsControlAssetEditorAnimInstance* PhysicsControlAssetEditorAnimInstance = Cast<UPhysicsControlAssetEditorAnimInstance>(PreviewInstance);
399 Если (PhysicsControlAssetEditorAnimInstance != nullptr)
401   Вызывает PhysicsControlAssetEditorAnimInstance->Grab(InBoneName, Location, Rotation, bRotationConstrained)
```

<a id="sym-83894"></a>

## UPhysicsControlAssetEditorSkeletalMeshComponent::Ungrab

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorSkeletalMeshComponent.cpp, строка 405 · function

```
void UPhysicsControlAssetEditorSkeletalMeshComponent::Ungrab()
```

AST · строки 405–413

```
407 Объявляет — UPhysicsControlAssetEditorAnimInstance* PhysicsControlAssetEditorAnimInstance = Cast<UPhysicsControlAssetEditorAnimInstance>(PreviewInstance);
409 Если (PhysicsControlAssetEditorAnimInstance != nullptr)
411   Вызывает PhysicsControlAssetEditorAnimInstance->Ungrab()
```

<a id="sym-83895"></a>

## UPhysicsControlAssetEditorSkeletalMeshComponent::UpdateHandleTransform

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorSkeletalMeshComponent.cpp, строка 415 · function

```
void UPhysicsControlAssetEditorSkeletalMeshComponent::UpdateHandleTransform(const FTransform & NewTransform)
```

AST · строки 415–423

```
417 Объявляет — UPhysicsControlAssetEditorAnimInstance* PhysicsControlAssetEditorAnimInstance = Cast<UPhysicsControlAssetEditorAnimInstance>(PreviewInstance);
419 Если (PhysicsControlAssetEditorAnimInstance != nullptr)
421   Вызывает PhysicsControlAssetEditorAnimInstance->UpdateHandleTransform(NewTransform)
```

<a id="sym-83896"></a>

## UPhysicsControlAssetEditorSkeletalMeshComponent::UpdateDriveSettings

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorSkeletalMeshComponent.cpp, строка 425 · function

```
void UPhysicsControlAssetEditorSkeletalMeshComponent::UpdateDriveSettings(bool bLinearSoft,float LinearStiffness,float LinearDamping)
```

AST · строки 425–434

```
428 Объявляет — UPhysicsControlAssetEditorAnimInstance* PhysicsControlAssetEditorAnimInstance = Cast<UPhysicsControlAssetEditorAnimInstance>(PreviewInstance);
430 Если (PhysicsControlAssetEditorAnimInstance != nullptr)
432   Вызывает PhysicsControlAssetEditorAnimInstance->UpdateDriveSettings(bLinearSoft, LinearStiffness, LinearDamping)
```

<a id="sym-83897"></a>

## UPhysicsControlAssetEditorSkeletalMeshComponent::CreateSimulationFloor

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorSkeletalMeshComponent.cpp, строка 436 · function

```
void UPhysicsControlAssetEditorSkeletalMeshComponent::CreateSimulationFloor(FBodyInstance * FloorBodyInstance,const FTransform & Transform)
```

AST · строки 436–445

```
439 Объявляет — UPhysicsControlAssetEditorAnimInstance* PhysicsControlAssetEditorAnimInstance = Cast<UPhysicsControlAssetEditorAnimInstance>(PreviewInstance);
441 Если (PhysicsControlAssetEditorAnimInstance != nullptr)
443   Вызывает PhysicsControlAssetEditorAnimInstance->CreateSimulationFloor(FloorBodyInstance, Transform)
```

<a id="sym-83898"></a>

## UPhysicsControlAssetEditorSkeletalMeshComponent::UpdateSkinnedLevelSets

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorSkeletalMeshComponent.cpp, строка 447 · function

```
void UPhysicsControlAssetEditorSkeletalMeshComponent::UpdateSkinnedLevelSets()
```

AST · строки 447–492

```
449 Объявляет — UPhysicsAsset* const PhysicsAsset = GetPhysicsAsset();
450 Если (!PhysicsAsset)
452   Завершает вызов без значения
454 Цикл — for (int32 i = 0; i < PhysicsAsset->SkeletalBodySetups.Num(); ++i)
456   Объявляет — const int32 BoneIndex = GetBoneIndex(PhysicsAsset->SkeletalBodySetups[i]->BoneName);
457   Если (BoneIndex != INDEX_NONE)
459     Объявляет — FKAggregateGeom* const AggGeom = &PhysicsAsset->SkeletalBodySetups[i]->AggGeom;
460     Если (AggGeom)
462       Перебор — for (FKSkinnedLevelSetElem& SkinnedLevelSet : AggGeom->SkinnedLevelSetElems)
464         Если (SkinnedLevelSet.WeightedLevelSet().IsValid())
466           Объявляет — const TArray<FName>& UsedBoneNames = SkinnedLevelSet.WeightedLevelSet()->GetUsedBones();
468           Объявляет — const FTransform RootTransformInv = GetBoneTransform(BoneIndex, FTransform::Identity).Inverse();
469           Объявляет — TArray<FTransform> Transforms;
470           Вызывает Transforms.SetNum(UsedBoneNames.Num())
472           Цикл — for (int32 LocalIdx = 0; LocalIdx < UsedBoneNames.Num(); ++LocalIdx)
474             Объявляет — const int32 LocalBoneIndex = GetBoneIndex(UsedBoneNames[LocalIdx]);
475             Если (LocalBoneIndex != INDEX_NONE)
477               Объявляет — const FTransform BoneTransformTimesRootTransformInv = GetBoneTransform(LocalBoneIndex, RootTransformInv);
478               Записывает в Transforms[LocalIdx] значение BoneTransformTimesRootTransformInv
480             Иначе
482               Записывает в Transforms[LocalIdx] значение RootTransformInv
486           Вызывает SkinnedLevelSet.WeightedLevelSet()->DeformPoints(Transforms)
```

<a id="sym-83899"></a>

## UPhysicsControlAssetEditorSkeletalMeshComponent::CreatePreviewInstance

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorSkeletalMeshComponent.h, строка 56 · prototype

```
TObjectPtr<UAnimPreviewInstance> UPhysicsControlAssetEditorSkeletalMeshComponent::CreatePreviewInstance()
```

[Разбор связанной реализации](symbols-0084.md#sym-83878)

Комментарий исходника

```
UDebugSkelMeshComponent interface
```

<a id="sym-83900"></a>

## UPhysicsControlAssetEditorSkeletalMeshComponent::CreateSceneProxy

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorSkeletalMeshComponent.h, строка 59 · prototype

```
FPrimitiveSceneProxy * UPhysicsControlAssetEditorSkeletalMeshComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-0084.md#sym-83886)

Комментарий исходника

```
UPrimitiveComponent interface
```

<a id="sym-83901"></a>

## UPhysicsControlAssetEditorSkeletalMeshComponent::AddImpulseAtLocation

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorSkeletalMeshComponent.h, строка 60 · prototype

```
void UPhysicsControlAssetEditorSkeletalMeshComponent::AddImpulseAtLocation(FVector Impulse,FVector Location,FName BoneName=NAME_None)
```

[Разбор связанной реализации](symbols-0084.md#sym-83891)

<a id="sym-83902"></a>

## UPhysicsControlAssetEditorSkeletalMeshComponent::ShouldCreatePhysicsState

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorSkeletalMeshComponent.h, строка 61 · prototype

```
bool UPhysicsControlAssetEditorSkeletalMeshComponent::ShouldCreatePhysicsState() const
```

[Разбор связанной реализации](symbols-0084.md#sym-83892)

<a id="sym-83903"></a>

## UPhysicsControlAssetEditorSkeletalMeshComponent::RefreshBoneTransforms

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorSkeletalMeshComponent.h, строка 64 · prototype

```
void UPhysicsControlAssetEditorSkeletalMeshComponent::RefreshBoneTransforms(FActorComponentTickFunction * TickFunction=nullptr)
```

[Разбор связанной реализации](symbols-0084.md#sym-83890)

Комментарий исходника

```
USkinnedMeshComponent interface
```

<a id="sym-83904"></a>

## UPhysicsControlAssetEditorSkeletalMeshComponent::DebugDraw

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorSkeletalMeshComponent.h, строка 67 · prototype

```
void UPhysicsControlAssetEditorSkeletalMeshComponent::DebugDraw(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0084.md#sym-83879)

Комментарий исходника

```
Debug drawing
```

<a id="sym-83905"></a>

## UPhysicsControlAssetEditorSkeletalMeshComponent::GetPrimitiveTransform

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorSkeletalMeshComponent.h, строка 70 · prototype

```
FTransform UPhysicsControlAssetEditorSkeletalMeshComponent::GetPrimitiveTransform(const FTransform & BoneTM,const int32 BodyIndex,const EAggCollisionShape::Type PrimType,const int32 PrimIndex,const float Scale) const
```

[Разбор связанной реализации](symbols-0084.md#sym-83887)

Комментарий исходника

```
Accessors/helper methods
```

<a id="sym-83906"></a>

## UPhysicsControlAssetEditorSkeletalMeshComponent::GetPrimitiveColor

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorSkeletalMeshComponent.h, строка 71 · prototype

```
FColor UPhysicsControlAssetEditorSkeletalMeshComponent::GetPrimitiveColor(const int32 BodyIndex,const EAggCollisionShape::Type PrimitiveType,const int32 PrimitiveIndex) const
```

[Разбор связанной реализации](symbols-0084.md#sym-83888)

<a id="sym-83907"></a>

## UPhysicsControlAssetEditorSkeletalMeshComponent::GetPrimitiveMaterial

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorSkeletalMeshComponent.h, строка 72 · prototype

```
UMaterialInterface * UPhysicsControlAssetEditorSkeletalMeshComponent::GetPrimitiveMaterial(const int32 BodyIndex,const EAggCollisionShape::Type PrimitiveType,const int32 PrimitiveIndex) const
```

[Разбор связанной реализации](symbols-0084.md#sym-83889)

<a id="sym-83908"></a>

## UPhysicsControlAssetEditorSkeletalMeshComponent::Grab

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorSkeletalMeshComponent.h, строка 75 · prototype

```
void UPhysicsControlAssetEditorSkeletalMeshComponent::Grab(FName InBoneName,const FVector & Location,const FRotator & Rotation,bool bRotationConstrained)
```

[Разбор связанной реализации](symbols-0084.md#sym-83893)

Комментарий исходника

```
Manipulator methods
```

<a id="sym-83909"></a>

## UPhysicsControlAssetEditorSkeletalMeshComponent::Ungrab

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorSkeletalMeshComponent.h, строка 76 · prototype

```
void UPhysicsControlAssetEditorSkeletalMeshComponent::Ungrab()
```

[Разбор связанной реализации](symbols-0084.md#sym-83894)

<a id="sym-83910"></a>

## UPhysicsControlAssetEditorSkeletalMeshComponent::UpdateHandleTransform

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorSkeletalMeshComponent.h, строка 77 · prototype

```
void UPhysicsControlAssetEditorSkeletalMeshComponent::UpdateHandleTransform(const FTransform & NewTransform)
```

[Разбор связанной реализации](symbols-0084.md#sym-83895)

<a id="sym-83911"></a>

## UPhysicsControlAssetEditorSkeletalMeshComponent::UpdateDriveSettings

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorSkeletalMeshComponent.h, строка 78 · prototype

```
void UPhysicsControlAssetEditorSkeletalMeshComponent::UpdateDriveSettings(bool bLinearSoft,float LinearStiffness,float LinearDamping)
```

[Разбор связанной реализации](symbols-0084.md#sym-83896)

<a id="sym-83912"></a>

## UPhysicsControlAssetEditorSkeletalMeshComponent::CreateSimulationFloor

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorSkeletalMeshComponent.h, строка 81 · prototype

```
void UPhysicsControlAssetEditorSkeletalMeshComponent::CreateSimulationFloor(FBodyInstance * FloorBodyInstance,const FTransform & Transform)
```

[Разбор связанной реализации](symbols-0084.md#sym-83897)

Комментарий исходника

```
Sim setup
```

<a id="sym-83913"></a>

## UPhysicsControlAssetEditorSkeletalMeshComponent::CanOverrideCollisionProfile

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorSkeletalMeshComponent.h, строка 84 · function

```
bool UPhysicsControlAssetEditorSkeletalMeshComponent::CanOverrideCollisionProfile() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 84–84

```
84 Возвращает false
```

<a id="sym-83914"></a>

## UPhysicsControlAssetEditorSkeletalMeshComponent::UpdateSkinnedLevelSets

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorSkeletalMeshComponent.h, строка 87 · prototype

```
void UPhysicsControlAssetEditorSkeletalMeshComponent::UpdateSkinnedLevelSets()
```

[Разбор связанной реализации](symbols-0084.md#sym-83898)

<a id="sym-83915"></a>

## FPhysicsControlAssetEditorSkeletonTreeBuilder::FPhysicsControlAssetEditorSkeletonTreeBuilder

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorSkeletonTreeBuilder.cpp, строка 14 · function

```
FPhysicsControlAssetEditorSkeletonTreeBuilder::FPhysicsControlAssetEditorSkeletonTreeBuilder(UPhysicsAsset * InPhysicsAsset,const FSkeletonTreeBuilderArgs & InSkeletonTreeBuilderArgs)
```

AST · строки 14–24

```
17 Инициализирует — : FSkeletonTreeBuilder(InSkeletonTreeBuilderArgs) , bShowBodies(true) , bShowKinematicBodies(true) , bShowSimulatedBodies(true) , bShowPrimitives(false) , PhysicsAsset(InPhysicsAsset)
23 Пустое тело функции.
```

<a id="sym-83916"></a>

## FPhysicsControlAssetEditorSkeletonTreeBuilder::Build

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorSkeletonTreeBuilder.cpp, строка 26 · function

```
void FPhysicsControlAssetEditorSkeletonTreeBuilder::Build(FSkeletonTreeBuilderOutput & Output)
```

AST · строки 26–39

```
28 Если (BuilderArgs.bShowBones)
30   Вызывает AddBones(Output)
33 Вызывает AddBodies(Output)
35 Если (BuilderArgs.bShowAttachedAssets)
37   Вызывает AddAttachedAssets(Output)
```

<a id="sym-83917"></a>

## FPhysicsControlAssetEditorSkeletonTreeBuilder::FilterItem

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorSkeletonTreeBuilder.cpp, строка 41 · function

```
ESkeletonTreeFilterResult FPhysicsControlAssetEditorSkeletonTreeBuilder::FilterItem(const FSkeletonTreeFilterArgs & InArgs,const TSharedPtr<class ISkeletonTreeItem> & InItem)
```

AST · строки 41–97

```
43 Если (InItem->IsOfType<FSkeletonTreePhysicsControlBodyItem>() || InItem->IsOfType<FSkeletonTreePhysicsControlShapeItem>())
45   Объявляет — ESkeletonTreeFilterResult Result = ESkeletonTreeFilterResult::Shown;
47   Если (InArgs.TextFilter.IsValid())
49     Если (InArgs.TextFilter->TestTextFilter(FBasicStringFilterExpressionContext(InItem->GetRowItemName().ToString())))
51       Записывает в Result значение ESkeletonTreeFilterResult::ShownHighlighted
53     Иначе
55       Записывает в Result значение ESkeletonTreeFilterResult::Hidden
59   Если (InItem->IsOfType<FSkeletonTreePhysicsControlBodyItem>())
61     Объявляет — bool bShouldHideBody = false;
62     Если (!bShowBodies)
64       Записывает в bShouldHideBody значение true
66     Иначе
68       Если (UBodySetup* BodySetup = Cast<UBodySetup>(InItem->GetObject()))
70         Если (BodySetup->PhysicsType == EPhysicsType::PhysType_Simulated && !bShowSimulatedBodies)
72           Записывает в bShouldHideBody значение true
74         Иначе
74           Если (BodySetup->PhysicsType == EPhysicsType::PhysType_Kinematic && !bShowKinematicBodies)
76             Записывает в bShouldHideBody значение true
80     Если (bShouldHideBody)
82       Записывает в Result значение ESkeletonTreeFilterResult::Hidden
85   Иначе
85     Если (InItem->IsOfType<FSkeletonTreePhysicsControlShapeItem>())
87       Если (!bShowPrimitives)
89         Записывает в Result значение ESkeletonTreeFilterResult::Hidden
93   Возвращает Result
96 Возвращает FSkeletonTreeBuilder::FilterItem(InArgs, InItem)
```

<a id="sym-83918"></a>

## FPhysicsControlAssetEditorSkeletonTreeBuilder::AddBodies

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorSkeletonTreeBuilder.cpp, строка 99 · function

```
void FPhysicsControlAssetEditorSkeletonTreeBuilder::AddBodies(FSkeletonTreeBuilderOutput & Output)
```

AST · строки 99–184

```
101 Если (!PreviewScenePtr.IsValid())
103   Завершает вызов без значения
105 Объявляет — UDebugSkelMeshComponent* PreviewMeshComponent = PreviewScenePtr.Pin()->GetPreviewMeshComponent();
106 Если (!PreviewMeshComponent || !PreviewMeshComponent->GetSkeletalMeshAsset())
108   Завершает вызов без значения
110 Объявляет — FReferenceSkeleton& RefSkeleton = PreviewMeshComponent->GetSkeletalMeshAsset()->GetRefSkeleton();
112 Цикл — for (int32 BoneIndex = 0; BoneIndex < RefSkeleton.GetRawBoneNum(); ++BoneIndex)
114   Объявляет — const FName BoneName = RefSkeleton.GetBoneName(BoneIndex);
115   Объявляет — int32 ParentIndex = RefSkeleton.GetParentIndex(BoneIndex);
116   Объявляет — const FName ParentName = ParentIndex == INDEX_NONE ? NAME_None : RefSkeleton.GetBoneName(ParentIndex);
118   Объявляет — bool bHasBodySetup = false;
119   Цикл — for (int32 BodySetupIndex = 0; BodySetupIndex < PhysicsAsset->SkeletalBodySetups.Num(); ++BodySetupIndex)
121     Если (!ensure(PhysicsAsset->SkeletalBodySetups[BodySetupIndex]))
123       Переходит к следующей итерации — continue;
125     Если (BoneName != PhysicsAsset->SkeletalBodySetups[BodySetupIndex]->BoneName)
127       Переходит к следующей итерации — continue;
130     Объявляет — USkeletalBodySetup* BodySetup = PhysicsAsset->SkeletalBodySetups[BodySetupIndex];
132     Записывает в bHasBodySetup значение true
134     Объявляет — const FKAggregateGeom& AggGeom = PhysicsAsset->SkeletalBodySetups[BodySetupIndex]->AggGeom;
136     Объявляет — bool bHasShapes = AggGeom.GetElementCount() > 0;
138     Если (bHasShapes)
140       Вызывает Output.Add(MakeShared<FSkeletonTreePhysicsControlBodyItem>( BodySetup, BodySetupIndex, BoneName, true, bHasShapes, PhysicsAsset, SkeletonTreePtr.Pin().ToSharedRef()), BoneName, "FSkeletonTreeBoneItem", true)
144       Объявляет — int32 ShapeIndex;
145       Цикл — for (ShapeIndex = 0; ShapeIndex < AggGeom.SphereElems.Num(); ++ShapeIndex)
147         Вызывает Output.Add(MakeShared<FSkeletonTreePhysicsControlShapeItem>( BodySetup, BoneName, BodySetupIndex, EAggCollisionShape::Sphere, ShapeIndex, SkeletonTreePtr.Pin().ToSharedRef()), BoneName, FSkeletonTreePhysicsControlBodyItem::GetTypeId())
152       Цикл — for (ShapeIndex = 0; ShapeIndex < AggGeom.BoxElems.Num(); ++ShapeIndex)
154         Вызывает Output.Add(MakeShared<FSkeletonTreePhysicsControlShapeItem>( BodySetup, BoneName, BodySetupIndex, EAggCollisionShape::Box, ShapeIndex, SkeletonTreePtr.Pin().ToSharedRef()), BoneName, FSkeletonTreePhysicsControlBodyItem::GetTypeId())
159       Цикл — for (ShapeIndex = 0; ShapeIndex < AggGeom.SphylElems.Num(); ++ShapeIndex)
161         Вызывает Output.Add(MakeShared<FSkeletonTreePhysicsControlShapeItem>( BodySetup, BoneName, BodySetupIndex, EAggCollisionShape::Sphyl, ShapeIndex, SkeletonTreePtr.Pin().ToSharedRef()), BoneName, FSkeletonTreePhysicsControlBodyItem::GetTypeId())
166       Цикл — for (ShapeIndex = 0; ShapeIndex < AggGeom.ConvexElems.Num(); ++ShapeIndex)
168         Вызывает Output.Add(MakeShared<FSkeletonTreePhysicsControlShapeItem>( BodySetup, BoneName, BodySetupIndex, EAggCollisionShape::Convex, ShapeIndex, SkeletonTreePtr.Pin().ToSharedRef()), BoneName, FSkeletonTreePhysicsControlBodyItem::GetTypeId())
173       Цикл — for (ShapeIndex = 0; ShapeIndex < AggGeom.TaperedCapsuleElems.Num(); ++ShapeIndex)
175         Вызывает Output.Add(MakeShared<FSkeletonTreePhysicsControlShapeItem>( BodySetup, BoneName, BodySetupIndex, EAggCollisionShape::TaperedCapsule, ShapeIndex, SkeletonTreePtr.Pin().ToSharedRef()), BoneName, FSkeletonTreePhysicsControlBodyItem::GetTypeId())
181     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-83919"></a>

## FPhysicsControlAssetEditorSkeletonTreeBuilder::FPhysicsControlAssetEditorSkeletonTreeBuilder

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorSkeletonTreeBuilder.h, строка 13 · prototype

```
FPhysicsControlAssetEditorSkeletonTreeBuilder::FPhysicsControlAssetEditorSkeletonTreeBuilder(UPhysicsAsset * InPhysicsAsset,const FSkeletonTreeBuilderArgs & InSkeletonTreeBuilderArgs=FSkeletonTreeBuilderArgs (true,false,true,false))
```

[Разбор связанной реализации](symbols-0084.md#sym-83915)

<a id="sym-83920"></a>

## FPhysicsControlAssetEditorSkeletonTreeBuilder::Build

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorSkeletonTreeBuilder.h, строка 18 · prototype

```
void FPhysicsControlAssetEditorSkeletonTreeBuilder::Build(FSkeletonTreeBuilderOutput & Output)
```

[Разбор связанной реализации](symbols-0084.md#sym-83916)

Комментарий исходника

```
ISkeletonTreeBuilder interface
```

<a id="sym-83921"></a>

## FPhysicsControlAssetEditorSkeletonTreeBuilder::FilterItem

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorSkeletonTreeBuilder.h, строка 19 · prototype

```
ESkeletonTreeFilterResult FPhysicsControlAssetEditorSkeletonTreeBuilder::FilterItem(const FSkeletonTreeFilterArgs & InArgs,const TSharedPtr<class ISkeletonTreeItem> & InItem)
```

[Разбор связанной реализации](symbols-0084.md#sym-83917)

<a id="sym-83922"></a>

## FPhysicsControlAssetEditorSkeletonTreeBuilder::AddBodies

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorSkeletonTreeBuilder.h, строка 29 · prototype

```
void FPhysicsControlAssetEditorSkeletonTreeBuilder::AddBodies(FSkeletonTreeBuilderOutput & Output)
```

[Разбор связанной реализации](symbols-0084.md#sym-83918)

Комментарий исходника

```
Add bodies & their shapes to the tree
```

<a id="sym-83923"></a>

## FPhysicsControlAssetEditorSetupTabSummoner::FPhysicsControlAssetEditorSetupTabSummoner

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorTabSummoners.cpp, строка 29 · function

```
FPhysicsControlAssetEditorSetupTabSummoner::FPhysicsControlAssetEditorSetupTabSummoner(TSharedPtr<FAssetEditorToolkit> InHostingApp,UPhysicsControlAsset * InPhysicsControlAsset)
```

AST · строки 29–41

```
31 Инициализирует — : FWorkflowTabFactory(FPhysicsControlAssetEditorSetupTabSummoner::TabName, InHostingApp) , PhysicsControlAsset(InPhysicsControlAsset)
34 Записывает в TabLabel значение LOCTEXT("PhysicsControlAssetEditorSetupTabTitle", "Setup")
35 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "PhysicsAssetEditor.Tabs.Profiles")
37 Записывает в bIsSingleton значение true
39 Записывает в ViewMenuDescription значение LOCTEXT("PhysicsControlAssetEditorSetup", "Setup")
40 Записывает в ViewMenuTooltip значение LOCTEXT("PhysicsControlAssetEditorSetup_ToolTip", "Shows the Control Asset Setup tab")
```

<a id="sym-83924"></a>

## FPhysicsControlAssetEditorSetupTabSummoner::CreateTabToolTipWidget

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorTabSummoners.cpp, строка 44 · function

```
TSharedPtr<SToolTip> FPhysicsControlAssetEditorSetupTabSummoner::CreateTabToolTipWidget(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 44–52

```
47 Возвращает IDocumentation::Get()->CreateToolTip(LOCTEXT( "PhysicsControlAssetEditorSetupToolTip", "The Physics Control Asset Setup tab lets you edit the physics control asset relating to setting up controls."), NULL, TEXT("Shared/Editors/PhysicsControlAssetEditor"), TEXT("PhysicsControlAssetProfiles_Window"))
```

<a id="sym-83925"></a>

## FPhysicsControlAssetEditorSetupTabSummoner::CreateTabBody

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorTabSummoners.cpp, строка 55 · function

```
TSharedRef<SWidget> FPhysicsControlAssetEditorSetupTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 55–75

```
58 Объявляет — FDetailsViewArgs DetailsViewArgs;
59 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
60 Записывает в DetailsViewArgs.bHideSelectionTip значение true
61 Записывает в DetailsViewArgs.bAllowSearch значение false
63 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
65 Объявляет — TSharedRef<IDetailsView> DetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
67 Объявляет — TWeakPtr<FPhysicsControlAssetEditor> PhysicsControlAssetEditor = StaticCastSharedPtr<FPhysicsControlAssetEditor>(HostingApp.Pin());
69 Вызывает DetailsView->RegisterInstancedCustomPropertyLayout( UPhysicsControlAsset::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic( &FPhysicsControlAssetSetupDetailsCustomization::MakeInstance, PhysicsControlAssetEditor))
73 Вызывает DetailsView->SetObject(PhysicsControlAsset.Get())
74 Возвращает DetailsView
```

<a id="sym-83926"></a>

## FPhysicsControlAssetEditorProfileTabSummoner::FPhysicsControlAssetEditorProfileTabSummoner

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorTabSummoners.cpp, строка 78 · function

```
FPhysicsControlAssetEditorProfileTabSummoner::FPhysicsControlAssetEditorProfileTabSummoner(TSharedPtr<FAssetEditorToolkit> InHostingApp,UPhysicsControlAsset * InPhysicsControlAsset)
```

AST · строки 78–90

```
80 Инициализирует — : FWorkflowTabFactory(FPhysicsControlAssetEditorProfileTabSummoner::TabName, InHostingApp) , PhysicsControlAsset(InPhysicsControlAsset)
83 Записывает в TabLabel значение LOCTEXT("PhysicsControlAssetEditorProfileTabTitle", "Profiles")
84 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "PhysicsAssetEditor.Tabs.Profiles")
86 Записывает в bIsSingleton значение true
88 Записывает в ViewMenuDescription значение LOCTEXT("PhysicsControlAssetEditorProfile", "Profiles")
89 Записывает в ViewMenuTooltip значение LOCTEXT("PhysicsControlAssetEditorProfile_ToolTip", "Shows the Control Asset Profile Edit tab")
```

<a id="sym-83927"></a>

## FPhysicsControlAssetEditorProfileTabSummoner::CreateTabToolTipWidget

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorTabSummoners.cpp, строка 93 · function

```
TSharedPtr<SToolTip> FPhysicsControlAssetEditorProfileTabSummoner::CreateTabToolTipWidget(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 93–101

```
96 Возвращает IDocumentation::Get()->CreateToolTip(LOCTEXT( "PhysicsControlAssetEditorProfileToolTip", "The Physics Control Asset Profile Edit tab lets you edit the physics control asset relating to setting up profiles."), NULL, TEXT("Shared/Editors/PhysicsControlAssetEditor"), TEXT("PhysicsControlAssetProfiles_Window"))
```

<a id="sym-83928"></a>

## FPhysicsControlAssetEditorProfileTabSummoner::CreateTabBody

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorTabSummoners.cpp, строка 104 · function

```
TSharedRef<SWidget> FPhysicsControlAssetEditorProfileTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 104–124

```
107 Объявляет — FDetailsViewArgs DetailsViewArgs;
108 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
109 Записывает в DetailsViewArgs.bHideSelectionTip значение true
110 Записывает в DetailsViewArgs.bAllowSearch значение false
112 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
114 Объявляет — TSharedRef<IDetailsView> DetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
116 Объявляет — TWeakPtr<FPhysicsControlAssetEditor> PhysicsControlAssetEditor = StaticCastSharedPtr<FPhysicsControlAssetEditor>(HostingApp.Pin());
118 Вызывает DetailsView->RegisterInstancedCustomPropertyLayout( UPhysicsControlAsset::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic( &FPhysicsControlAssetProfileDetailsCustomization::MakeInstance, PhysicsControlAssetEditor))
122 Вызывает DetailsView->SetObject(PhysicsControlAsset.Get())
123 Возвращает DetailsView
```

<a id="sym-83929"></a>

## FPhysicsControlAssetEditorPreviewTabSummoner::FPhysicsControlAssetEditorPreviewTabSummoner

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorTabSummoners.cpp, строка 127 · function

```
FPhysicsControlAssetEditorPreviewTabSummoner::FPhysicsControlAssetEditorPreviewTabSummoner(TSharedPtr<FAssetEditorToolkit> InHostingApp,UPhysicsControlAsset * InPhysicsControlAsset)
```

AST · строки 127–139

```
129 Инициализирует — : FWorkflowTabFactory(FPhysicsControlAssetEditorPreviewTabSummoner::TabName, InHostingApp) , PhysicsControlAsset(InPhysicsControlAsset)
132 Записывает в TabLabel значение LOCTEXT("PhysicsControlAssetEditorPreviewTabTitle", "Preview")
133 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "PhysicsAssetEditor.Tabs.Profiles")
135 Записывает в bIsSingleton значение true
137 Записывает в ViewMenuDescription значение LOCTEXT("PhysicsControlAssetEditorPreview", "Preview")
138 Записывает в ViewMenuTooltip значение LOCTEXT("PhysicsControlAssetEditorPreview_ToolTip", "Shows the Control Asset Preview tab")
```

<a id="sym-83930"></a>

## FPhysicsControlAssetEditorPreviewTabSummoner::CreateTabToolTipWidget

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorTabSummoners.cpp, строка 142 · function

```
TSharedPtr<SToolTip> FPhysicsControlAssetEditorPreviewTabSummoner::CreateTabToolTipWidget(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 142–150

```
145 Возвращает IDocumentation::Get()->CreateToolTip(LOCTEXT( "PhysicsControlAssetEditorPreviewToolTip", "The Physics Control Asset Preview tab lets you preview the physics control asset setup and profiles."), NULL, TEXT("Shared/Editors/PhysicsControlAssetEditor"), TEXT("PhysicsControlAssetProfiles_Window"))
```

<a id="sym-83931"></a>

## FPhysicsControlAssetEditorPreviewTabSummoner::CreateTabBody

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorTabSummoners.cpp, строка 153 · function

```
TSharedRef<SWidget> FPhysicsControlAssetEditorPreviewTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 153–173

```
156 Объявляет — FDetailsViewArgs DetailsViewArgs;
157 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
158 Записывает в DetailsViewArgs.bHideSelectionTip значение true
159 Записывает в DetailsViewArgs.bAllowSearch значение false
161 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
163 Объявляет — TSharedRef<IDetailsView> DetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
165 Объявляет — TWeakPtr<FPhysicsControlAssetEditor> PhysicsControlAssetEditor = StaticCastSharedPtr<FPhysicsControlAssetEditor>(HostingApp.Pin());
167 Вызывает DetailsView->RegisterInstancedCustomPropertyLayout( UPhysicsControlAsset::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic( &FPhysicsControlAssetPreviewDetailsCustomization::MakeInstance, PhysicsControlAssetEditor))
171 Вызывает DetailsView->SetObject(PhysicsControlAsset.Get())
172 Возвращает DetailsView
```

<a id="sym-83932"></a>

## FPhysicsControlAssetEditorControlSetsTabSummoner::FPhysicsControlAssetEditorControlSetsTabSummoner

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorTabSummoners.cpp, строка 176 · function

```
FPhysicsControlAssetEditorControlSetsTabSummoner::FPhysicsControlAssetEditorControlSetsTabSummoner(TSharedPtr<FAssetEditorToolkit> InHostingApp,UPhysicsControlAsset * InPhysicsControlAsset)
```

AST · строки 176–188

```
178 Инициализирует — : FWorkflowTabFactory(FPhysicsControlAssetEditorControlSetsTabSummoner::TabName, InHostingApp) , PhysicsControlAsset(InPhysicsControlAsset)
181 Записывает в TabLabel значение LOCTEXT("PhysicsControlAssetEditorControlSetsTabTitle", "ControlSets")
182 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "PhysicsAssetEditor.Tabs.Profiles")
184 Записывает в bIsSingleton значение true
186 Записывает в ViewMenuDescription значение LOCTEXT("PhysicsControlAssetEditorControlSets", "ControlSets")
187 Записывает в ViewMenuTooltip значение LOCTEXT("PhysicsControlAssetEditorControlSets_ToolTip", "Shows the Control Asset ControlSets tab")
```

<a id="sym-83933"></a>

## FPhysicsControlAssetEditorControlSetsTabSummoner::CreateTabToolTipWidget

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorTabSummoners.cpp, строка 191 · function

```
TSharedPtr<SToolTip> FPhysicsControlAssetEditorControlSetsTabSummoner::CreateTabToolTipWidget(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 191–199

```
194 Возвращает IDocumentation::Get()->CreateToolTip(LOCTEXT( "PhysicsControlAssetEditorControlSetsToolTip", "The Physics Control Asset Control Sets tab lets you see the control sets."), NULL, TEXT("Shared/Editors/PhysicsControlAssetEditor"), TEXT("PhysicsControlAssetProfiles_Window"))
```

<a id="sym-83934"></a>

## FPhysicsControlAssetEditorControlSetsTabSummoner::CreateTabBody

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorTabSummoners.cpp, строка 202 · function

```
TSharedRef<SWidget> FPhysicsControlAssetEditorControlSetsTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 202–224

```
205 Объявляет — FDetailsViewArgs DetailsViewArgs;
206 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
207 Записывает в DetailsViewArgs.bHideSelectionTip значение true
208 Записывает в DetailsViewArgs.bAllowSearch значение false
210 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
212 Объявляет — TSharedRef<IDetailsView> DetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
214 Объявляет — TWeakPtr<FPhysicsControlAssetEditor> PhysicsControlAssetEditor = StaticCastSharedPtr<FPhysicsControlAssetEditor>(HostingApp.Pin());
216 Вызывает DetailsView->RegisterInstancedCustomPropertyLayout( UPhysicsControlAsset::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic( &FPhysicsControlAssetInfoDetailsCustomization::MakeInstance, PhysicsControlAssetEditor, FPhysicsControlAssetInfoDetailsCustomization::EInfoType::Controls))
222 Вызывает DetailsView->SetObject(PhysicsControlAsset.Get())
223 Возвращает DetailsView
```

<a id="sym-83935"></a>

## FPhysicsControlAssetEditorBodyModifierSetsTabSummoner::FPhysicsControlAssetEditorBodyModifierSetsTabSummoner

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorTabSummoners.cpp, строка 227 · function

```
FPhysicsControlAssetEditorBodyModifierSetsTabSummoner::FPhysicsControlAssetEditorBodyModifierSetsTabSummoner(TSharedPtr<FAssetEditorToolkit> InHostingApp,UPhysicsControlAsset * InPhysicsControlAsset)
```

AST · строки 227–239

```
229 Инициализирует — : FWorkflowTabFactory(FPhysicsControlAssetEditorBodyModifierSetsTabSummoner::TabName, InHostingApp) , PhysicsControlAsset(InPhysicsControlAsset)
232 Записывает в TabLabel значение LOCTEXT("PhysicsControlAssetEditorBodyModifierSetsTabTitle", "BodyModifierSets")
233 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "PhysicsAssetEditor.Tabs.Profiles")
235 Записывает в bIsSingleton значение true
237 Записывает в ViewMenuDescription значение LOCTEXT("PhysicsControlAssetEditorBodyModifierSets", "BodyModifierSets")
238 Записывает в ViewMenuTooltip значение LOCTEXT("PhysicsControlAssetEditorBodyModifierSets_ToolTip", "Shows the Control Asset BodyModifierSets tab")
```

<a id="sym-83936"></a>

## FPhysicsControlAssetEditorBodyModifierSetsTabSummoner::CreateTabToolTipWidget

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorTabSummoners.cpp, строка 242 · function

```
TSharedPtr<SToolTip> FPhysicsControlAssetEditorBodyModifierSetsTabSummoner::CreateTabToolTipWidget(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 242–250

```
245 Возвращает IDocumentation::Get()->CreateToolTip(LOCTEXT( "PhysicsControlAssetEditorBodyModifierSetsToolTip", "The Physics Control Asset Control Sets tab lets you see the body modifier sets."), NULL, TEXT("Shared/Editors/PhysicsControlAssetEditor"), TEXT("PhysicsControlAssetProfiles_Window"))
```

<a id="sym-83937"></a>

## FPhysicsControlAssetEditorBodyModifierSetsTabSummoner::CreateTabBody

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorTabSummoners.cpp, строка 253 · function

```
TSharedRef<SWidget> FPhysicsControlAssetEditorBodyModifierSetsTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 253–275

```
256 Объявляет — FDetailsViewArgs DetailsViewArgs;
257 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
258 Записывает в DetailsViewArgs.bHideSelectionTip значение true
259 Записывает в DetailsViewArgs.bAllowSearch значение false
261 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
263 Объявляет — TSharedRef<IDetailsView> DetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
265 Объявляет — TWeakPtr<FPhysicsControlAssetEditor> PhysicsControlAssetEditor = StaticCastSharedPtr<FPhysicsControlAssetEditor>(HostingApp.Pin());
267 Вызывает DetailsView->RegisterInstancedCustomPropertyLayout( UPhysicsControlAsset::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic( &FPhysicsControlAssetInfoDetailsCustomization::MakeInstance, PhysicsControlAssetEditor, FPhysicsControlAssetInfoDetailsCustomization::EInfoType::BodyModifiers))
273 Вызывает DetailsView->SetObject(PhysicsControlAsset.Get())
274 Возвращает DetailsView
```

<a id="sym-83938"></a>

## FPhysicsControlAssetEditorSetupTabSummoner::FPhysicsControlAssetEditorSetupTabSummoner

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorTabSummoners.h, строка 15 · prototype

```
FPhysicsControlAssetEditorSetupTabSummoner::FPhysicsControlAssetEditorSetupTabSummoner(TSharedPtr<FAssetEditorToolkit> InHostingApp,UPhysicsControlAsset * InPhysicsControlAsset)
```

[Разбор связанной реализации](symbols-0084.md#sym-83923)

<a id="sym-83939"></a>

## FPhysicsControlAssetEditorSetupTabSummoner::CreateTabBody

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorTabSummoners.h, строка 19 · prototype

```
TSharedRef<SWidget> FPhysicsControlAssetEditorSetupTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0084.md#sym-83925)

Комментарий исходника

```
FWorkflowTabFactory interface
```

<a id="sym-83940"></a>

## FPhysicsControlAssetEditorSetupTabSummoner::CreateTabToolTipWidget

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorTabSummoners.h, строка 20 · prototype

```
TSharedPtr<SToolTip> FPhysicsControlAssetEditorSetupTabSummoner::CreateTabToolTipWidget(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0084.md#sym-83924)

<a id="sym-83941"></a>

## FPhysicsControlAssetEditorProfileTabSummoner::FPhysicsControlAssetEditorProfileTabSummoner

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorTabSummoners.h, строка 32 · prototype

```
FPhysicsControlAssetEditorProfileTabSummoner::FPhysicsControlAssetEditorProfileTabSummoner(TSharedPtr<FAssetEditorToolkit> InHostingApp,UPhysicsControlAsset * InPhysicsControlAsset)
```

[Разбор связанной реализации](symbols-0084.md#sym-83926)

<a id="sym-83942"></a>

## FPhysicsControlAssetEditorProfileTabSummoner::CreateTabBody

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorTabSummoners.h, строка 36 · prototype

```
TSharedRef<SWidget> FPhysicsControlAssetEditorProfileTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0084.md#sym-83928)

Комментарий исходника

```
FWorkflowTabFactory interface
```

<a id="sym-83943"></a>

## FPhysicsControlAssetEditorProfileTabSummoner::CreateTabToolTipWidget

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorTabSummoners.h, строка 37 · prototype

```
TSharedPtr<SToolTip> FPhysicsControlAssetEditorProfileTabSummoner::CreateTabToolTipWidget(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0084.md#sym-83927)

<a id="sym-83944"></a>

## FPhysicsControlAssetEditorPreviewTabSummoner::FPhysicsControlAssetEditorPreviewTabSummoner

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorTabSummoners.h, строка 49 · prototype

```
FPhysicsControlAssetEditorPreviewTabSummoner::FPhysicsControlAssetEditorPreviewTabSummoner(TSharedPtr<FAssetEditorToolkit> InHostingApp,UPhysicsControlAsset * InPhysicsControlAsset)
```

[Разбор связанной реализации](symbols-0084.md#sym-83929)

<a id="sym-83945"></a>

## FPhysicsControlAssetEditorPreviewTabSummoner::CreateTabBody

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorTabSummoners.h, строка 53 · prototype

```
TSharedRef<SWidget> FPhysicsControlAssetEditorPreviewTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0084.md#sym-83931)

Комментарий исходника

```
FWorkflowTabFactory interface
```

<a id="sym-83946"></a>

## FPhysicsControlAssetEditorPreviewTabSummoner::CreateTabToolTipWidget

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorTabSummoners.h, строка 54 · prototype

```
TSharedPtr<SToolTip> FPhysicsControlAssetEditorPreviewTabSummoner::CreateTabToolTipWidget(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0084.md#sym-83930)

<a id="sym-83947"></a>

## FPhysicsControlAssetEditorControlSetsTabSummoner::FPhysicsControlAssetEditorControlSetsTabSummoner

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorTabSummoners.h, строка 66 · prototype

```
FPhysicsControlAssetEditorControlSetsTabSummoner::FPhysicsControlAssetEditorControlSetsTabSummoner(TSharedPtr<FAssetEditorToolkit> InHostingApp,UPhysicsControlAsset * InPhysicsControlAsset)
```

[Разбор связанной реализации](symbols-0084.md#sym-83932)

<a id="sym-83948"></a>

## FPhysicsControlAssetEditorControlSetsTabSummoner::CreateTabBody

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorTabSummoners.h, строка 70 · prototype

```
TSharedRef<SWidget> FPhysicsControlAssetEditorControlSetsTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0084.md#sym-83934)

Комментарий исходника

```
FWorkflowTabFactory interface
```

<a id="sym-83949"></a>

## FPhysicsControlAssetEditorControlSetsTabSummoner::CreateTabToolTipWidget

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorTabSummoners.h, строка 71 · prototype

```
TSharedPtr<SToolTip> FPhysicsControlAssetEditorControlSetsTabSummoner::CreateTabToolTipWidget(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0084.md#sym-83933)

<a id="sym-83950"></a>

## FPhysicsControlAssetEditorBodyModifierSetsTabSummoner::FPhysicsControlAssetEditorBodyModifierSetsTabSummoner

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorTabSummoners.h, строка 83 · prototype

```
FPhysicsControlAssetEditorBodyModifierSetsTabSummoner::FPhysicsControlAssetEditorBodyModifierSetsTabSummoner(TSharedPtr<FAssetEditorToolkit> InHostingApp,UPhysicsControlAsset * InPhysicsControlAsset)
```

[Разбор связанной реализации](symbols-0084.md#sym-83935)

<a id="sym-83951"></a>

## FPhysicsControlAssetEditorBodyModifierSetsTabSummoner::CreateTabBody

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorTabSummoners.h, строка 87 · prototype

```
TSharedRef<SWidget> FPhysicsControlAssetEditorBodyModifierSetsTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0084.md#sym-83937)

Комментарий исходника

```
FWorkflowTabFactory interface
```

<a id="sym-83952"></a>

## FPhysicsControlAssetEditorBodyModifierSetsTabSummoner::CreateTabToolTipWidget

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetEditorTabSummoners.h, строка 88 · prototype

```
TSharedPtr<SToolTip> FPhysicsControlAssetEditorBodyModifierSetsTabSummoner::CreateTabToolTipWidget(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0084.md#sym-83936)

<a id="sym-83953"></a>

## UPhysicsControlAssetFactory::UPhysicsControlAssetFactory

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetFactory.cpp, строка 9 · function

```
UPhysicsControlAssetFactory::UPhysicsControlAssetFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–15

```
10 Инициализирует — : Super(ObjectInitializer)
12 Записывает в SupportedClass значение UPhysicsControlAsset::StaticClass()
13 Записывает в bCreateNew значение true
14 Записывает в bEditAfterNew значение false
```

<a id="sym-83954"></a>

## UPhysicsControlAssetFactory::FactoryCreateNew

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetFactory.cpp, строка 18 · function

```
UObject * UPhysicsControlAssetFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 18–22

```
21 Возвращает NewObject<UPhysicsControlAsset>(InParent, Class, Name, Flags, Context)
```

<a id="sym-83955"></a>

## UPhysicsControlAssetFactory::UPhysicsControlAssetFactory

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetFactory.h, строка 14 · prototype

```
UPhysicsControlAssetFactory::UPhysicsControlAssetFactory(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0084.md#sym-83953)

<a id="sym-83956"></a>

## UPhysicsControlAssetFactory::FactoryCreateNew

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetFactory.h, строка 15 · prototype

```
UObject * UPhysicsControlAssetFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0084.md#sym-83954)

<a id="sym-83957"></a>

## FPhysicsControlAssetInfoDetailsCustomization::MakeInstance

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetInfoDetailsCustomization.cpp, строка 21 · function

```
TSharedRef<IDetailCustomization> FPhysicsControlAssetInfoDetailsCustomization::MakeInstance(TWeakPtr<FPhysicsControlAssetEditor> InPhysicsControlAssetEditor,EInfoType InfoType)
```

AST · строки 21–25

```
24 Возвращает MakeShared<FPhysicsControlAssetInfoDetailsCustomization>(InPhysicsControlAssetEditor, InfoType)
```

<a id="sym-83958"></a>

## FPhysicsControlAssetInfoDetailsCustomization::CustomizeDetails

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetInfoDetailsCustomization.cpp, строка 28 · function

```
void FPhysicsControlAssetInfoDetailsCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & InDetailBuilder)
```

AST · строки 28–42

```
31 Записывает в DetailLayoutBuilderWeak значение InDetailBuilder
32 Вызывает FPhysicsControlAssetInfoDetailsCustomization::CustomizeDetails(*InDetailBuilder)
34 Если (TSharedPtr<FPhysicsControlAssetEditor> PCAE = PhysicsControlAssetEditor.Pin())
36   Если (UPhysicsControlAsset* PhysicsControlAsset = PCAE->GetEditorData()->PhysicsControlAsset.Get())
38     Вызывает PhysicsControlAsset->OnControlAssetCompiled().AddSP( this, &FPhysicsControlAssetInfoDetailsCustomization::OnControlAssetCompiled)
```

<a id="sym-83959"></a>

## FPhysicsControlAssetInfoDetailsCustomization::CustomizeDetails

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetInfoDetailsCustomization.cpp, строка 45 · function

```
void FPhysicsControlAssetInfoDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayoutBuilder)
```

AST · строки 45–119

```
47 Объявляет — TArray<FName> CategoryNames;
48 Вызывает DetailLayoutBuilder.GetCategoryNames(CategoryNames)
49 Перебор — for (FName Category : CategoryNames)
51   Вызывает DetailLayoutBuilder.HideCategory(Category)
53 Вызывает DetailLayoutBuilder.HideCategory(TEXT("Actions"))
55 Объявляет — TSharedPtr<const FPhysicsControlAssetEditor> PCAE = PhysicsControlAssetEditor.Pin();
56 Если (!PCAE)
58   Завершает вызов без значения
60 Объявляет — TSharedPtr<const FPhysicsControlAssetEditorData> EditorData = PCAE->GetEditorData();
61 Объявляет — const UPhysicsControlAsset* PCA = EditorData->PhysicsControlAsset.Get();
62 Если (!PCA)
64   Завершает вызов без значения
66 Объявляет — const UPhysicsAsset* PA = PCA->GetPhysicsAsset();
67 Объявляет — const USkeletalMeshComponent* SKMC = EditorData->EditorSkelComp.Get();
68 Если (!PA || !SKMC)
70   Завершает вызов без значения
72 Объявляет — const USkeletalMesh* SKM = SKMC->GetSkeletalMeshAsset();
73 Если (!SKM)
75   Завершает вызов без значения
77 Объявляет — const FReferenceSkeleton& RefSkeleton = SKM->GetRefSkeleton();
80 Объявляет — TMap<FName, FPhysicsControlLimbBones> LimbBones = UE::PhysicsControl::GetLimbBones(PCA->CharacterSetupData.LimbSetupData,RefSkeleton, PA);
83 Объявляет — TSet<FName> BodyModifierNames;
84 Объявляет — TSet<FName> ControlNames;
85 Объявляет — FPhysicsControlNameRecords NameRecords;
87 Вызывает UE::PhysicsControl::CollectOperatorNames( PCA->CharacterSetupData, PCA->AdditionalControlsAndModifiers, LimbBones, RefSkeleton, PA, BodyModifierNames, ControlNames, NameRecords)
91 Вызывает UE::PhysicsControl::CreateAdditionalSets( PCA->AdditionalSets, BodyModifierNames, ControlNames, NameRecords)
94 Объявляет — TMap<FName, TArray<FName>>& SetsToShow = (InfoType == EInfoType::Controls) ? NameRecords.ControlSets : NameRecords.BodyModifierSets;
97 Вызывает SetsToShow.KeySort([](FName A, FName B) { return A.ToString() < B.ToString(); })
99 Перебор — for (const TPair<FName, TArray<FName>>& Set : SetsToShow)
101   Объявляет — const FName SetName = Set.Key;
102   Объявляет — const TArray<FName>& Names = Set.Value;
104   Объявляет — FText SectionName = FText::FromName(SetName);
105   Объявляет — IDetailCategoryBuilder& DetailCategoryBuilder = DetailLayoutBuilder.EditCategory(SetName, FText::FromName(SetName));
107   Вызывает DetailCategoryBuilder.InitiallyCollapsed(true)
109   Перебор — for (FName Name : Names)
111     Объявляет — FDetailWidgetRow& Row = DetailCategoryBuilder.AddCustomRow( FText::Format(LOCTEXT("NameRow", "Name_{0}"), FText::FromName(Name)));
113     Операция — Row.WholeRowContent() [ SNew(STextBlock).Text(FText::FromName(Name)) ]
```

<a id="sym-83960"></a>

## FPhysicsControlAssetInfoDetailsCustomization::CustomizeDetails::__anon14b447dc0102

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetInfoDetailsCustomization.cpp, строка 97 · function

```
FPhysicsControlAssetInfoDetailsCustomization::CustomizeDetails::__anon14b447dc0102(FName A, FName B)
```

Лямбда AST · строки 97–97

```
97 Захват лямбды — []
97 Возвращает A.ToString() < B.ToString()
```

<a id="sym-83961"></a>

## FPhysicsControlAssetInfoDetailsCustomization::OnControlAssetCompiled

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetInfoDetailsCustomization.cpp, строка 122 · function

```
void FPhysicsControlAssetInfoDetailsCustomization::OnControlAssetCompiled(bool bProfileListChanged)
```

AST · строки 122–131

```
124 Если (DetailLayoutBuilderWeak.IsValid())
126   Если (IDetailLayoutBuilder* DetailLayoutBuilder = DetailLayoutBuilderWeak.Pin().Get())
128     Вызывает DetailLayoutBuilder->ForceRefreshDetails()
```

<a id="sym-83962"></a>

## FPhysicsControlAssetInfoDetailsCustomization::MakeInstance

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetInfoDetailsCustomization.h, строка 27 · prototype

```
TSharedRef<IDetailCustomization> FPhysicsControlAssetInfoDetailsCustomization::MakeInstance(TWeakPtr<FPhysicsControlAssetEditor> InPhysicsControlAssetEditor,EInfoType InfoType)
```

[Разбор связанной реализации](symbols-0084.md#sym-83957)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-83963"></a>

## FPhysicsControlAssetInfoDetailsCustomization::FPhysicsControlAssetInfoDetailsCustomization

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetInfoDetailsCustomization.h, строка 30 · function

```
FPhysicsControlAssetInfoDetailsCustomization::FPhysicsControlAssetInfoDetailsCustomization(TWeakPtr<FPhysicsControlAssetEditor> InPhysicsControlAssetEditor,EInfoType InInfoType)
```

AST · строки 30–35

```
33 Инициализирует — : PhysicsControlAssetEditor(InPhysicsControlAssetEditor) , InfoType(InInfoType)
35 Пустое тело функции.
```

<a id="sym-83964"></a>

## FPhysicsControlAssetInfoDetailsCustomization::CustomizeDetails

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetInfoDetailsCustomization.h, строка 38 · prototype

```
void FPhysicsControlAssetInfoDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0084.md#sym-83959)

Комментарий исходника

```
~ Begin IDetailCustomization
```

<a id="sym-83965"></a>

## FPhysicsControlAssetInfoDetailsCustomization::CustomizeDetails

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetInfoDetailsCustomization.h, строка 39 · prototype

```
void FPhysicsControlAssetInfoDetailsCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0084.md#sym-83958)

<a id="sym-83966"></a>

## FPhysicsControlAssetInfoDetailsCustomization::OnControlAssetCompiled

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetInfoDetailsCustomization.h, строка 43 · prototype

```
void FPhysicsControlAssetInfoDetailsCustomization::OnControlAssetCompiled(bool bProfileListChanged)
```

[Разбор связанной реализации](symbols-0084.md#sym-83961)

<a id="sym-83967"></a>

## FPhysicsControlAssetPreviewDetailsCustomization::MakeInstance

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetPreviewDetailsCustomization.cpp, строка 22 · function

```
TSharedRef<IDetailCustomization> FPhysicsControlAssetPreviewDetailsCustomization::MakeInstance(TWeakPtr<FPhysicsControlAssetEditor> InPhysicsControlAssetEditor)
```

AST · строки 22–26

```
25 Возвращает MakeShared<FPhysicsControlAssetPreviewDetailsCustomization>(InPhysicsControlAssetEditor)
```

<a id="sym-83968"></a>

## FPhysicsControlAssetPreviewDetailsCustomization::FPhysicsControlAssetPreviewDetailsCustomization

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetPreviewDetailsCustomization.cpp, строка 29 · function

```
FPhysicsControlAssetPreviewDetailsCustomization::FPhysicsControlAssetPreviewDetailsCustomization(TWeakPtr<FPhysicsControlAssetEditor> InPhysicsControlAssetEditor)
```

AST · строки 29–33

```
31 Инициализирует — : PhysicsControlAssetEditor(InPhysicsControlAssetEditor)
32 Пустое тело функции.
```

<a id="sym-83969"></a>

## FPhysicsControlAssetPreviewDetailsCustomization::CustomizeDetails

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetPreviewDetailsCustomization.cpp, строка 36 · function

```
void FPhysicsControlAssetPreviewDetailsCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & InDetailBuilder)
```

AST · строки 36–50

```
39 Записывает в DetailLayoutBuilderWeak значение InDetailBuilder
40 Вызывает FPhysicsControlAssetPreviewDetailsCustomization::CustomizeDetails(*InDetailBuilder)
42 Если (TSharedPtr<FPhysicsControlAssetEditor> PCAE = PhysicsControlAssetEditor.Pin())
44   Если (UPhysicsControlAsset* PhysicsControlAsset = PCAE->GetEditorData()->PhysicsControlAsset.Get())
46     Вызывает PhysicsControlAsset->OnControlAssetCompiled().AddSP( this, &FPhysicsControlAssetPreviewDetailsCustomization::OnControlAssetCompiled)
```

<a id="sym-83970"></a>

## FPhysicsControlAssetPreviewDetailsCustomization::CustomizeDetails

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetPreviewDetailsCustomization.cpp, строка 53 · function

```
void FPhysicsControlAssetPreviewDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayoutBuilder)
```

AST · строки 53–87

```
55 Объявляет — TArray<FName> CategoryNames;
56 Вызывает DetailLayoutBuilder.GetCategoryNames(CategoryNames)
57 Перебор — for (FName Category : CategoryNames)
59   Вызывает DetailLayoutBuilder.HideCategory(Category)
61 Вызывает DetailLayoutBuilder.HideCategory(TEXT("Actions"))
63 Объявляет — TSharedPtr<FPhysicsControlAssetEditor> PCAE = PhysicsControlAssetEditor.Pin();
64 Если (!PCAE)
66   Завершает вызов без значения
69 Объявляет — TSharedPtr<FPhysicsControlAssetEditorData> EditorData = PCAE->GetEditorData();
70 Объявляет — UPhysicsControlAsset* PCA = EditorData->PhysicsControlAsset.Get();
71 Если (PCA)
73   Объявляет — IDetailCategoryBuilder& DetailCategoryBuilder = DetailLayoutBuilder.EditCategory(TEXT("Preview Profiles"));
75   Перебор — for (const TPair<FName, FPhysicsControlControlAndModifierUpdates>& ProfilePair : PCA->Profiles)
77     Объявляет — const FName ProfileName = ProfilePair.Key;
78     Объявляет — FDetailWidgetRow& Row = DetailCategoryBuilder.AddCustomRow(FText::FromName(ProfileName));
79     Операция — Row.WholeRowContent() [ SNew(SButton) .Text(FText::FromName(ProfileName)) .OnClicked(this, &FPhysicsControlAssetPreviewDetailsCustomization::InvokeControlProfile, ProfileName) ]
```

<a id="sym-83971"></a>

## FPhysicsControlAssetPreviewDetailsCustomization::InvokeControlProfile

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetPreviewDetailsCustomization.cpp, строка 90 · function

```
FReply FPhysicsControlAssetPreviewDetailsCustomization::InvokeControlProfile(FName ProfileName)
```

AST · строки 90–97

```
92 Если (TSharedPtr<FPhysicsControlAssetEditor> PCAE = PhysicsControlAssetEditor.Pin())
94   Вызывает PCAE->InvokeControlProfile(ProfileName)
96 Возвращает FReply::Handled()
```

<a id="sym-83972"></a>

## FPhysicsControlAssetPreviewDetailsCustomization::OnControlAssetCompiled

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetPreviewDetailsCustomization.cpp, строка 100 · function

```
void FPhysicsControlAssetPreviewDetailsCustomization::OnControlAssetCompiled(bool bProfileListChanged)
```

AST · строки 100–112

```
102 Если (bProfileListChanged)
104   Если (DetailLayoutBuilderWeak.IsValid())
106     Если (IDetailLayoutBuilder* DetailLayoutBuilder = DetailLayoutBuilderWeak.Pin().Get())
108       Вызывает DetailLayoutBuilder->ForceRefreshDetails()
```

<a id="sym-83973"></a>

## FPhysicsControlAssetPreviewDetailsCustomization::MakeInstance

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetPreviewDetailsCustomization.h, строка 22 · prototype

```
TSharedRef<IDetailCustomization> FPhysicsControlAssetPreviewDetailsCustomization::MakeInstance(TWeakPtr<FPhysicsControlAssetEditor> InPhysicsControlAssetEditor)
```

[Разбор связанной реализации](symbols-0084.md#sym-83967)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-83974"></a>

## FPhysicsControlAssetPreviewDetailsCustomization::FPhysicsControlAssetPreviewDetailsCustomization

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetPreviewDetailsCustomization.h, строка 24 · prototype

```
FPhysicsControlAssetPreviewDetailsCustomization::FPhysicsControlAssetPreviewDetailsCustomization(TWeakPtr<FPhysicsControlAssetEditor> InPhysicsControlAssetEditor)
```

[Разбор связанной реализации](symbols-0084.md#sym-83968)

<a id="sym-83975"></a>

## FPhysicsControlAssetPreviewDetailsCustomization::CustomizeDetails

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetPreviewDetailsCustomization.h, строка 27 · prototype

```
void FPhysicsControlAssetPreviewDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0084.md#sym-83970)

Комментарий исходника

```
~ Begin IDetailCustomization
```

<a id="sym-83976"></a>

## FPhysicsControlAssetPreviewDetailsCustomization::CustomizeDetails

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetPreviewDetailsCustomization.h, строка 28 · prototype

```
void FPhysicsControlAssetPreviewDetailsCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0084.md#sym-83969)

<a id="sym-83977"></a>

## FPhysicsControlAssetPreviewDetailsCustomization::InvokeControlProfile

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetPreviewDetailsCustomization.h, строка 32 · prototype

```
FReply FPhysicsControlAssetPreviewDetailsCustomization::InvokeControlProfile(FName ProfileName)
```

[Разбор связанной реализации](symbols-0084.md#sym-83971)

<a id="sym-83978"></a>

## FPhysicsControlAssetPreviewDetailsCustomization::OnControlAssetCompiled

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetPreviewDetailsCustomization.h, строка 34 · prototype

```
void FPhysicsControlAssetPreviewDetailsCustomization::OnControlAssetCompiled(bool bProfileListChanged)
```

[Разбор связанной реализации](symbols-0084.md#sym-83972)

<a id="sym-83979"></a>

## FPhysicsControlAssetProfileDetailsCustomization::MakeInstance

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetProfileDetailsCustomization.cpp, строка 16 · function

```
TSharedRef<IDetailCustomization> FPhysicsControlAssetProfileDetailsCustomization::MakeInstance(TWeakPtr<FPhysicsControlAssetEditor> InPhysicsControlAssetEditor)
```

AST · строки 16–20

```
19 Возвращает MakeShared<FPhysicsControlAssetProfileDetailsCustomization>(InPhysicsControlAssetEditor)
```

<a id="sym-83980"></a>

## FPhysicsControlAssetProfileDetailsCustomization::CustomizeDetails

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetProfileDetailsCustomization.cpp, строка 23 · function

```
void FPhysicsControlAssetProfileDetailsCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & InDetailBuilder)
```

AST · строки 23–28

```
26 Записывает в DetailLayoutBuilderWeak значение InDetailBuilder
27 Вызывает FPhysicsControlAssetProfileDetailsCustomization::CustomizeDetails(*InDetailBuilder)
```

<a id="sym-83981"></a>

## FPhysicsControlAssetProfileDetailsCustomization::CustomizeDetails

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetProfileDetailsCustomization.cpp, строка 31 · function

```
void FPhysicsControlAssetProfileDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayoutBuilder)
```

AST · строки 31–47

```
33 Вызывает DetailLayoutBuilder.HideCategory(TEXT("PreviewMesh"))
34 Вызывает DetailLayoutBuilder.HideCategory(TEXT("Actions"))
35 Вызывает DetailLayoutBuilder.HideCategory(TEXT("Inheritance"))
36 Вызывает DetailLayoutBuilder.HideCategory(TEXT("Setup"))
37 Вызывает DetailLayoutBuilder.HideCategory(TEXT("SetupEditing"))
39 Объявляет — const TSharedRef<IPropertyHandle> ProfilesProperty = DetailLayoutBuilder.GetProperty( GET_MEMBER_NAME_CHECKED(UPhysicsControlAsset, MyProfiles));
42 Вызывает ProfilesProperty->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP( this, &FPhysicsControlAssetProfileDetailsCustomization::OnProfilesChanged))
45 Вызывает ProfilesProperty->SetOnChildPropertyValueChanged(FSimpleDelegate::CreateSP( this, &FPhysicsControlAssetProfileDetailsCustomization::OnProfileDetailsChanged))
```

<a id="sym-83982"></a>

## FPhysicsControlAssetProfileDetailsCustomization::OnProfileDetailsChanged

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetProfileDetailsCustomization.cpp, строка 51 · function

```
void FPhysicsControlAssetProfileDetailsCustomization::OnProfileDetailsChanged()
```

AST · строки 51–76

```
53 Если (TSharedPtr<FPhysicsControlAssetEditor> PCAE = PhysicsControlAssetEditor.Pin())
55   Объявляет — UPhysicsControlAsset* PhysicsControlAsset = PCAE->GetEditorData()->PhysicsControlAsset.Get();
56   Если (!PhysicsControlAsset)
58     Завершает вызов без значения
60   Если (PhysicsControlAsset->bAutoCompileProfiles)
62     Объявляет — TArray<FName> DirtyProfiles;
63     Если (PhysicsControlAsset->bAutoInvokeProfiles && PCAE->IsRunningSimulation())
65       Записывает в DirtyProfiles значение PhysicsControlAsset->GetDirtyProfiles()
68     Вызывает PhysicsControlAsset->Compile()
70     Перебор — for (FName DirtyProfile : DirtyProfiles)
72       Вызывает InvokeControlProfile(DirtyProfile)
```

<a id="sym-83983"></a>

## FPhysicsControlAssetProfileDetailsCustomization::OnProfilesChanged

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetProfileDetailsCustomization.cpp, строка 80 · function

```
void FPhysicsControlAssetProfileDetailsCustomization::OnProfilesChanged()
```

AST · строки 80–90

```
82 Если (TSharedPtr<FPhysicsControlAssetEditor> PCAE = PhysicsControlAssetEditor.Pin())
84   Объявляет — UPhysicsControlAsset* PhysicsControlAsset = PCAE->GetEditorData()->PhysicsControlAsset.Get();
85   Если (PhysicsControlAsset && PhysicsControlAsset->bAutoCompileProfiles)
87     Вызывает PhysicsControlAsset->Compile()
```

<a id="sym-83984"></a>

## FPhysicsControlAssetProfileDetailsCustomization::InvokeControlProfile

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetProfileDetailsCustomization.cpp, строка 93 · function

```
FReply FPhysicsControlAssetProfileDetailsCustomization::InvokeControlProfile(FName ProfileName)
```

AST · строки 93–105

```
95 Если (TSharedPtr<FPhysicsControlAssetEditor> PCAE = PhysicsControlAssetEditor.Pin())
98   Объявляет — UPhysicsControlComponent* PCC = PCAE->GetEditorData()->PhysicsControlComponent.Get();
99   Если (PCC)
101     Вызывает PCC->InvokeControlProfile(ProfileName)
104 Возвращает FReply::Handled()
```

<a id="sym-83985"></a>

## FPhysicsControlAssetProfileDetailsCustomization::MakeInstance

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetProfileDetailsCustomization.h, строка 26 · prototype

```
TSharedRef<IDetailCustomization> FPhysicsControlAssetProfileDetailsCustomization::MakeInstance(TWeakPtr<FPhysicsControlAssetEditor> InPhysicsControlAssetEditor)
```

[Разбор связанной реализации](symbols-0084.md#sym-83979)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-83986"></a>

## FPhysicsControlAssetProfileDetailsCustomization::FPhysicsControlAssetProfileDetailsCustomization

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetProfileDetailsCustomization.h, строка 28 · function

```
FPhysicsControlAssetProfileDetailsCustomization::FPhysicsControlAssetProfileDetailsCustomization(TWeakPtr<FPhysicsControlAssetEditor> InPhysicsControlAssetEditor)
```

AST · строки 28–30

```
29 Инициализирует — : PhysicsControlAssetEditor(InPhysicsControlAssetEditor)
30 Пустое тело функции.
```

<a id="sym-83987"></a>

## FPhysicsControlAssetProfileDetailsCustomization::CustomizeDetails

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetProfileDetailsCustomization.h, строка 33 · prototype

```
void FPhysicsControlAssetProfileDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0084.md#sym-83981)

Комментарий исходника

```
~ Begin IDetailCustomization
```

<a id="sym-83988"></a>

## FPhysicsControlAssetProfileDetailsCustomization::CustomizeDetails

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetProfileDetailsCustomization.h, строка 34 · prototype

```
void FPhysicsControlAssetProfileDetailsCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0084.md#sym-83980)

<a id="sym-83989"></a>

## FPhysicsControlAssetProfileDetailsCustomization::OnProfilesChanged

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetProfileDetailsCustomization.h, строка 38 · prototype

```
void FPhysicsControlAssetProfileDetailsCustomization::OnProfilesChanged()
```

[Разбор связанной реализации](symbols-0084.md#sym-83983)

<a id="sym-83990"></a>

## FPhysicsControlAssetProfileDetailsCustomization::OnProfileDetailsChanged

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetProfileDetailsCustomization.h, строка 39 · prototype

```
void FPhysicsControlAssetProfileDetailsCustomization::OnProfileDetailsChanged()
```

[Разбор связанной реализации](symbols-0084.md#sym-83982)

<a id="sym-83991"></a>

## FPhysicsControlAssetProfileDetailsCustomization::InvokeControlProfile

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetProfileDetailsCustomization.h, строка 42 · prototype

```
FReply FPhysicsControlAssetProfileDetailsCustomization::InvokeControlProfile(FName ProfileName)
```

[Разбор связанной реализации](symbols-0084.md#sym-83984)

<a id="sym-83992"></a>

## FPhysicsControlAssetSetupDetailsCustomization::MakeInstance

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetSetupDetailsCustomization.cpp, строка 15 · function

```
TSharedRef<IDetailCustomization> FPhysicsControlAssetSetupDetailsCustomization::MakeInstance(TWeakPtr<FPhysicsControlAssetEditor> InPhysicsControlAssetEditor)
```

AST · строки 15–19

```
18 Возвращает MakeShared<FPhysicsControlAssetSetupDetailsCustomization>(InPhysicsControlAssetEditor)
```

<a id="sym-83993"></a>

## FPhysicsControlAssetSetupDetailsCustomization::CustomizeDetails

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetSetupDetailsCustomization.cpp, строка 22 · function

```
void FPhysicsControlAssetSetupDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayoutBuilder)
```

AST · строки 22–48

```
24 Вызывает DetailLayoutBuilder.HideCategory(TEXT("Profiles"))
25 Вызывает DetailLayoutBuilder.HideCategory(TEXT("ProfileEditing"))
27 Объявляет — TArray<TSharedRef<IPropertyHandle>> Properties;
28 Вызывает Properties.Push(DetailLayoutBuilder.GetProperty( GET_MEMBER_NAME_CHECKED(UPhysicsControlAsset, MyCharacterSetupData)))
31 Вызывает Properties.Push(DetailLayoutBuilder.GetProperty( GET_MEMBER_NAME_CHECKED(UPhysicsControlAsset, MyAdditionalControlsAndModifiers)))
34 Вызывает Properties.Push(DetailLayoutBuilder.GetProperty( GET_MEMBER_NAME_CHECKED(UPhysicsControlAsset, MyAdditionalSets)))
37 Вызывает Properties.Push(DetailLayoutBuilder.GetProperty( GET_MEMBER_NAME_CHECKED(UPhysicsControlAsset, MyInitialControlAndModifierUpdates)))
40 Перебор — for (TSharedRef<IPropertyHandle> Property : Properties)
42   Вызывает Property->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP( this, &FPhysicsControlAssetSetupDetailsCustomization::OnSetupChanged))
45   Вызывает Property->SetOnChildPropertyValueChanged(FSimpleDelegate::CreateSP( this, &FPhysicsControlAssetSetupDetailsCustomization::OnSetupDetailsChanged))
```

<a id="sym-83994"></a>

## FPhysicsControlAssetSetupDetailsCustomization::OnSetupDetailsChanged

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetSetupDetailsCustomization.cpp, строка 54 · function

```
void FPhysicsControlAssetSetupDetailsCustomization::OnSetupDetailsChanged()
```

AST · строки 54–84

```
56 Если (TSharedPtr<FPhysicsControlAssetEditor> PCAE = PhysicsControlAssetEditor.Pin())
58   Объявляет — UPhysicsControlAsset* PhysicsControlAsset = PCAE->GetEditorData()->PhysicsControlAsset.Get();
59   Если (!PhysicsControlAsset)
61     Завершает вызов без значения
64   Объявляет — bool bNeedToReinitialize = false;
65   Если (PhysicsControlAsset->bAutoReinitSetup && PCAE->IsRunningSimulation())
67     Записывает в bNeedToReinitialize значение PhysicsControlAsset->IsSetupDirty()
70   Если (PhysicsControlAsset->bAutoCompileSetup)
72     Вызывает PhysicsControlAsset->Compile()
75   Если (bNeedToReinitialize)
77     Вызывает PCAE->RecreateControlsAndModifiers()
78     Если (PhysicsControlAsset->bAutoInvokeProfileAfterSetup)
80       Вызывает PCAE->ReinvokeControlProfile()
```

<a id="sym-83995"></a>

## FPhysicsControlAssetSetupDetailsCustomization::OnSetupChanged

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetSetupDetailsCustomization.cpp, строка 89 · function

```
void FPhysicsControlAssetSetupDetailsCustomization::OnSetupChanged()
```

Передаёт управление OnSetupDetailsChanged без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 89–92

```
91 Вызывает OnSetupDetailsChanged()
```

<a id="sym-83996"></a>

## FPhysicsControlAssetSetupDetailsCustomization::MakeInstance

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetSetupDetailsCustomization.h, строка 21 · prototype

```
TSharedRef<IDetailCustomization> FPhysicsControlAssetSetupDetailsCustomization::MakeInstance(TWeakPtr<FPhysicsControlAssetEditor> InPhysicsControlAssetEditor)
```

[Разбор связанной реализации](symbols-0084.md#sym-83992)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-83997"></a>

## FPhysicsControlAssetSetupDetailsCustomization::FPhysicsControlAssetSetupDetailsCustomization

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetSetupDetailsCustomization.h, строка 23 · function

```
FPhysicsControlAssetSetupDetailsCustomization::FPhysicsControlAssetSetupDetailsCustomization(TWeakPtr<FPhysicsControlAssetEditor> InPhysicsControlAssetEditor)
```

AST · строки 23–25

```
24 Инициализирует — : PhysicsControlAssetEditor(InPhysicsControlAssetEditor)
25 Пустое тело функции.
```

<a id="sym-83998"></a>

## FPhysicsControlAssetSetupDetailsCustomization::CustomizeDetails

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetSetupDetailsCustomization.h, строка 28 · prototype

```
void FPhysicsControlAssetSetupDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0084.md#sym-83993)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-83999"></a>

## FPhysicsControlAssetSetupDetailsCustomization::OnSetupChanged

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetSetupDetailsCustomization.h, строка 31 · prototype

```
void FPhysicsControlAssetSetupDetailsCustomization::OnSetupChanged()
```

[Разбор связанной реализации](symbols-0084.md#sym-83995)

<a id="sym-84000"></a>

## FPhysicsControlAssetSetupDetailsCustomization::OnSetupDetailsChanged

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/Private/PhysicsControlAssetSetupDetailsCustomization.h, строка 32 · prototype

```
void FPhysicsControlAssetSetupDetailsCustomization::OnSetupDetailsChanged()
```

[Разбор связанной реализации](symbols-0084.md#sym-83994)

