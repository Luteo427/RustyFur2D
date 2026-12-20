# Записи 34001–35000

[По модулям](README.md) · [Предыдущий том](symbols-0034.md) · [Следующий том](symbols-0036.md)

<a id="sym-34001"></a>

## FAnimNode_FootPlacement::DeterminePlantType

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_FootPlacement.cpp, строка 601 · function

```
void FAnimNode_FootPlacement::DeterminePlantType(const UE::Anim::FootPlacement::FEvaluationContext & Context,const FTransform & FKTransformWS,const FTransform & CurrentBoneTransformWS,UE::Anim::FootPlacement::FLegRuntimeData::FPlantData & InOutPlantData,const UE::Anim::FootPlacement::FLegRuntimeData::FInputPoseData & LegInputPose) const
```

AST · строки 601–667

```
608 Объявляет — using namespace UE::Anim::FootPlacement;
610 Объявляет — const bool bWasPlanted = InOutPlantData.PlantType != EPlantType::Unplanted;
611 Объявляет — const bool bWantedToPlant = InOutPlantData.bWantsToPlant;
613 Записывает в InOutPlantData.bWantsToPlant значение WantsToPlant(Context, LegInputPose)
614 Записывает в InOutPlantData.PlantType значение EPlantType::Unplanted
616 Если (!InOutPlantData.bWantsToPlant)
618   Завершает вызов без значения
622 Если (bWasPlanted)
624   Объявляет — const FVector PlantTranslationWS = CurrentBoneTransformWS.GetLocation() - FKTransformWS.GetLocation();
629   Объявляет — const bool bPlantTranslationExceeded = PlantSettings.ReplantRadiusRatio < 1.0f && PlantTranslationWS.SizeSquared2D() > PlantRuntimeSettings.UnplantRadiusSqrd;
632   Объявляет — const bool bPlantRotationExceeded = PlantSettings.ReplantAngleRatio < 1.0f && FMath::Abs(InOutPlantData.TwistCorrection.W) < PlantRuntimeSettings.CosHalfUnplantAngle;
637   Если (!bPlantTranslationExceeded && !bPlantRotationExceeded)
640     Записывает в InOutPlantData.PlantType значение InOutPlantData.LastPlantType
643 Иначе
643   Если (!bWantedToPlant)
646     Записывает в InOutPlantData.PlantType значение UE::Anim::FootPlacement::EPlantType::Planted
648   Иначе
650     Объявляет — const FVector PlantLocationDelta = CurrentBoneTransformWS.GetLocation() - FKTransformWS.GetLocation();
654     Объявляет — const float LocationDeltaSizeSqrd = PlantLocationDelta.SizeSquared2D();
656     Объявляет — const bool bLocationWithinBounds = LocationDeltaSizeSqrd <= PlantRuntimeSettings.ReplantRadiusSqrd;
658     Объявляет — const bool bTwistWithinBounds = FMath::Abs(InOutPlantData.TwistCorrection.W) >= PlantRuntimeSettings.CosHalfReplantAngle;
662     Если (bLocationWithinBounds && bTwistWithinBounds)
664       Записывает в InOutPlantData.PlantType значение UE::Anim::FootPlacement::EPlantType::Replanted
```

<a id="sym-34002"></a>

## FAnimNode_FootPlacement::GetMaxLimbExtension

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_FootPlacement.cpp, строка 669 · function

```
float FAnimNode_FootPlacement::GetMaxLimbExtension(const float DesiredExtension,const float LimbLength) const
```

AST · строки 669–678

```
671 Если (DesiredExtension > LimbLength)
673   Возвращает DesiredExtension
676 Объявляет — const float RemainingLength = LimbLength - DesiredExtension;
677 Возвращает DesiredExtension + RemainingLength * PlantSettings.MaxExtensionRatio
```

<a id="sym-34003"></a>

## FAnimNode_FootPlacement::GetMinLimbExtension

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_FootPlacement.cpp, строка 680 · function

```
float FAnimNode_FootPlacement::GetMinLimbExtension(const float DesiredExtension,const float LimbLength) const
```

Возвращает результат FMath::Min с аргументами DesiredExtension, LimbLength * PlantSettings.MinExtensionRatio. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 680–683

```
682 Возвращает FMath::Min(DesiredExtension, LimbLength * PlantSettings.MinExtensionRatio)
```

<a id="sym-34004"></a>

## FAnimNode_FootPlacement::ResetRuntimeData

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_FootPlacement.cpp, строка 685 · function

```
void FAnimNode_FootPlacement::ResetRuntimeData()
```

AST · строки 685–704

```
687 Записывает в PelvisData.Interpolation значение UE::Anim::FootPlacement::FPelvisRuntimeData::FInterpolationData()
689 Вызывает LegsData.Reset()
690 Вызывает LegsData.SetNumUninitialized(LegDefinitions.Num())
692 Цикл — for (int32 LegIndex = 0; LegIndex < LegsData.Num(); ++LegIndex)
694   Объявляет — UE::Anim::FootPlacement::FLegRuntimeData& LegData = LegsData[LegIndex];
695   Записывает в LegData.Idx значение LegIndex
696   Записывает в LegData.Interpolation значение UE::Anim::FootPlacement::FLegRuntimeData::FInterpolationData()
699 Ветка препроцессора — #if ENABLE_FOOTPLACEMENT_DEBUG
700   Вызывает DebugData.Init(LegDefinitions.Num())
703 Записывает в bIsFirstUpdate значение true
```

<a id="sym-34005"></a>

## FAnimNode_FootPlacement::WantsToPlant

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_FootPlacement.cpp, строка 706 · function

```
bool FAnimNode_FootPlacement::WantsToPlant(const UE::Anim::FootPlacement::FEvaluationContext & Context,const UE::Anim::FootPlacement::FLegRuntimeData::FInputPoseData & LegInputPose) const
```

AST · строки 706–725

```
710 Ветка препроцессора — #if ENABLE_FOOTPLACEMENT_DEBUG
711   Если (!CVarAnimNodeFootPlacementEnableLock.GetValueOnAnyThread())
713     Возвращает false
717 Если ((PlantSettings.LockType == EFootPlacementLockType::Unlocked) || FMath::IsNearlyZero(LegInputPose.LockAlpha))
719   Возвращает false
722 Объявляет — const bool bPassesPlantDistanceCheck = LegInputPose.DistanceToPlant < PlantSettings.DistanceToGround;
723 Объявляет — const bool bPassesSpeedCheck = LegInputPose.Speed < PlantSettings.SpeedThreshold;
724 Возвращает bPassesPlantDistanceCheck && bPassesSpeedCheck
```

<a id="sym-34006"></a>

## FAnimNode_FootPlacement::GetAlignmentAlpha

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_FootPlacement.cpp, строка 727 · function

```
float FAnimNode_FootPlacement::GetAlignmentAlpha(const UE::Anim::FootPlacement::FEvaluationContext & Context,const UE::Anim::FootPlacement::FLegRuntimeData::FInputPoseData & LegInputPose) const
```

AST · строки 727–736

```
731 Возвращает FMath::Clamp( FMath::GetRangePct(FVector2D(PlantSettings.UnalignmentSpeedThreshold, PlantSettings.SpeedThreshold), LegInputPose.Speed), 0.0f, 1.0f)
```

<a id="sym-34007"></a>

## FAnimNode_FootPlacement::GetFootPivotAroundBallWS

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_FootPlacement.cpp, строка 738 · function

```
FTransform FAnimNode_FootPlacement::GetFootPivotAroundBallWS(const UE::Anim::FootPlacement::FEvaluationContext & Context,const UE::Anim::FootPlacement::FLegRuntimeData::FInputPoseData & LegInputPose,const FTransform & LastPlantTransformWS) const
```

AST · строки 738–752

```
743 Объявляет — const FTransform BallTransformWS = LegInputPose.BallTransformCS * Context.OwningComponentToWorld;
745 Объявляет — const FTransform PinnedBallTransformWS = FTransform( BallTransformWS.GetRotation(), (LegInputPose.FootToBall * LastPlantTransformWS).GetLocation(), BallTransformWS.GetScale3D());
750 Возвращает LegInputPose.BallToFoot * PinnedBallTransformWS
```

<a id="sym-34008"></a>

## FAnimNode_FootPlacement::FinalizeFootAlignment

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_FootPlacement.cpp, строка 754 · function

```
UE::Anim::FootPlacement::FPlantResult FAnimNode_FootPlacement::FinalizeFootAlignment(const UE::Anim::FootPlacement::FEvaluationContext & Context,UE::Anim::FootPlacement::FLegRuntimeData & LegData,const FFootPlacemenLegDefinition & LegDef,const FTransform & PelvisTransformCS)
```

AST · строки 754–914

```
761 Объявляет — const FTransform& FKPelvisToHipCS = LegData.InputPose.HipTransformCS.GetRelativeTransform(PelvisData.InputPose.FKTransformCS);
763 Объявляет — const FTransform FinalHipTransformCS = FKPelvisToHipCS * PelvisTransformCS;
764 Объявляет — FTransform CorrectedFootTransformCS = LegData.AlignedFootTransformRS * GetRootToComponent();
765 Объявляет — const FVector CorrectedBallLocationCS = (LegData.InputPose.FootToBall * CorrectedFootTransformCS).GetLocation();
768 Объявляет — const FVector InputPoseHipToFoot = LegData.InputPose.FootTransformCS.GetLocation() - LegData.InputPose.HipTransformCS.GetLocation();
770 Объявляет — const FVector InputPoseHipToFootDir = InputPoseHipToFoot.GetSafeNormal();
771 Объявляет — const FVector CorrectedHipToFootDir = (CorrectedFootTransformCS.GetLocation() - FinalHipTransformCS.GetLocation()).GetSafeNormal();
774 Если (!InputPoseHipToFoot.IsNearlyZero() && !CorrectedHipToFootDir.IsNearlyZero())
777   Объявляет — const float DesiredExtension = InputPoseHipToFoot.Size();
778   Объявляет — const float MaxExtension = GetMaxLimbExtension(DesiredExtension, LegData.Bones.LimbLength);
779   Объявляет — const float CurrentExtension = FVector::Dist(CorrectedFootTransformCS.GetLocation(), FinalHipTransformCS.GetLocation());
782   Объявляет — const float HyperExtensionAmount = CurrentExtension - MaxExtension;
783   Объявляет — float HyperExtensionRemaining = HyperExtensionAmount;
785   Если (CurrentExtension > MaxExtension)
787     Объявляет — const bool bIsPlanted = LegData.Plant.PlantType != UE::Anim::FootPlacement::EPlantType::Unplanted;
788     Объявляет — const bool bWasPlanted = LegData.Plant.LastPlantType != UE::Anim::FootPlacement::EPlantType::Unplanted;
789     Объявляет — const bool bPlantedThisFrame = bIsPlanted && !bWasPlanted;
791     Если (!bIsPlanted)
795       Записывает в LegData.Plant.bCanReachTarget значение false
798     Объявляет — const bool bRecentlyUnplanted = !bIsPlanted && LegData.Plant.TimeSinceFullyUnaligned == 0.0f;
801     Объявляет — const bool bCanLiftHeel = bRecentlyUnplanted || (bIsPlanted && LegData.Plant.bCanReachTarget) || PlantSettings.bAdjustHeelBeforePlanting;
802     Если (bCanLiftHeel)
805       Объявляет — const float MaxPullTowardsHip = FMath::Min(LegData.Bones.FootLength, HyperExtensionRemaining) * LegData.InputPose.AlignmentAlpha;
806       Обновляет HyperExtensionRemaining операцией -= с MaxPullTowardsHip
809       Объявляет — const FVector CorrectedFootLocationCS = CorrectedFootTransformCS.GetLocation() - MaxPullTowardsHip * CorrectedHipToFootDir;
812       Объявляет — const FVector InitialFootToToe = CorrectedBallLocationCS - CorrectedFootTransformCS.GetLocation();
813       Объявляет — const FVector CorrectedFootToToe = CorrectedBallLocationCS - CorrectedFootLocationCS;
814       Объявляет — FQuat DeltaSlopeRotation = FQuat::FindBetweenVectors(InitialFootToToe, CorrectedFootToToe);
816       Ветка препроцессора — #if ENABLE_FOOTPLACEMENT_DEBUG
817         Объявляет — FRotator DeltaSlopeRotator = DeltaSlopeRotation.Rotator();
821       Вызывает CorrectedFootTransformCS.SetRotation(DeltaSlopeRotation * CorrectedFootTransformCS.GetRotation())
822       Вызывает CorrectedFootTransformCS.NormalizeRotation()
825       Вызывает CorrectedFootTransformCS.SetLocation(CorrectedFootLocationCS)
826       Вызывает check(!CorrectedFootTransformCS.ContainsNaN())
830     Если (HyperExtensionRemaining > 0.0f)
835       Объявляет — FVector NotHyperextendedPlantLocation;
836       Вызывает FMath::SphereDistToLine(FinalHipTransformCS.GetLocation(), MaxExtension, CorrectedFootTransformCS.GetLocation(), CorrectedHipToFootDir, NotHyperextendedPlantLocation)
837       Вызывает CorrectedFootTransformCS.SetLocation(NotHyperextendedPlantLocation)
838       Вызывает check(!CorrectedFootTransformCS.ContainsNaN())
841   Иначе
844     Записывает в LegData.Plant.bCanReachTarget значение true
847   Ветка препроцессора — #if ENABLE_FOOTPLACEMENT_DEBUG
848     Записывает в DebugData.LegsInfo[LegData.Idx].HyperExtensionAmount значение HyperExtensionAmount
849     Записывает в DebugData.LegsInfo[LegData.Idx].RollAmount значение HyperExtensionAmount - HyperExtensionRemaining
850     Записывает в DebugData.LegsInfo[LegData.Idx].PullAmount значение FMath::Max(0.0f, HyperExtensionRemaining)
859 Объявляет — const FPlane PlantPlaneCS = LegData.Plant.GetPlantPlaneCS(GetRootToComponent());
860 Объявляет — const TOptional<float> FootDistance = UE::Anim::FootPlacement::GetDistanceToPlaneAlongDirection( CorrectedBallLocationCS, PlantPlaneCS, Context.ApproachDirCS);
864 Объявляет — const TOptional<float> BallDistance = UE::Anim::FootPlacement::GetDistanceToPlaneAlongDirection( CorrectedFootTransformCS.GetLocation(), PlantPlaneCS, Context.ApproachDirCS);
868 Объявляет — float MinDistance = FMath::Min(FootDistance.Get(0.0f), BallDistance.Get(0.0f));
870 Обновляет MinDistance операцией -= с FMath::Min(0.0f, LegData.InputPose.DistanceToPlant)
872 Если (MinDistance < 0.0f)
874   Вызывает CorrectedFootTransformCS.AddToTranslation(MinDistance * Context.ApproachDirCS)
876 Вызывает check(!CorrectedFootTransformCS.ContainsNaN())
881 Объявляет — FVector NotHyperextendedPlantLocation;
882 Объявляет — const float MinExtension = GetMinLimbExtension(FMath::Abs(InputPoseHipToFoot | Context.ApproachDirCS), LegData.Bones.LimbLength);
885 Объявляет — FPlane HipPlane = FPlane(FinalHipTransformCS.GetLocation() + Context.ApproachDirCS * MinExtension, Context.ApproachDirCS);
886 Объявляет — const float DistanceToHipPlane = HipPlane.PlaneDot(CorrectedFootTransformCS.GetLocation());
888 Если (DistanceToHipPlane < 0.0f)
891   Записывает в NotHyperextendedPlantLocation значение CorrectedFootTransformCS.GetLocation() - Context.ApproachDirCS * DistanceToHipPlane
892   Вызывает CorrectedFootTransformCS.SetLocation(NotHyperextendedPlantLocation)
896 Если (LegData.InputPose.DisableLeg > 0.0f)
898   Объявляет — FTransform DisabledLegTransform = LegData.InputPose.FootFKTransformCS;
899   Вызывает DisabledLegTransform.SetTranslation(DisabledLegTransform.GetTranslation() + PelvisData.Interpolation.PelvisTranslationOffset * (1.0-PelvisData.DisablePelvis))
900   Вызывает CorrectedFootTransformCS.BlendWith(DisabledLegTransform, LegData.InputPose.DisableLeg)
903 Вызывает check(!CorrectedFootTransformCS.ContainsNaN())
906 Объявляет — UE::Anim::FootPlacement::FPlantResult Result = { { LegData.Bones.IKIndex, CorrectedFootTransformCS }, // { LegData.Bones.BallIndex, CorrectedBallTransformCS }, //{ LegData.Bones.HipIndex, CorrectedHipTransformCS } };
913 Возвращает Result
```

<a id="sym-34009"></a>

## FAnimNode_FootPlacement::DrawVLog

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_FootPlacement.cpp, строка 917 · function

```
void FAnimNode_FootPlacement::DrawVLog(const UE::Anim::FootPlacement::FEvaluationContext & Context,const UE::Anim::FootPlacement::FLegRuntimeData & LegData,const UE::Anim::FootPlacement::FPlantResult & PlantResult) const
```

AST · строки 917–1024

```
922 Объявляет — using namespace UE::Anim::FootPlacement;
924 Объявляет — const FColor FKColor = FColor::Blue;
925 Объявляет — const FColor PlantedColor = FColor::Red;
926 Объявляет — const FColor UnplantedColor = FColor::Green;
927 Объявляет — const FColor ReplantedColor = FColor::Orange;
929 Объявляет — FColor CurrentPlantColor;
930 Выбор ветви — switch (LegData.Plant.PlantType)
932   Ветка UE::Anim::FootPlacement::EPlantType::Planted
932     Записывает в CurrentPlantColor значение PlantedColor
932     Выходит из ближайшего цикла или switch — break;
933   Ветка UE::Anim::FootPlacement::EPlantType::Unplanted
933     Записывает в CurrentPlantColor значение UnplantedColor
933     Выходит из ближайшего цикла или switch — break;
934   Ветка UE::Anim::FootPlacement::EPlantType::Replanted
934     Записывает в CurrentPlantColor значение ReplantedColor
934     Выходит из ближайшего цикла или switch — break;
935   Ветка default
935     Вызывает check(false)
935     Выходит из ближайшего цикла или switch — break;
938 Объявляет — const FTransform FKBoneTransformWS = LegData.InputPose.FootToGround * LegData.InputPose.FootTransformCS * Context.OwningComponentToWorld;
943 Объявляет — const FTransform IKBoneTransformWS = LegData.InputPose.FootToGround * LegData.AlignedFootTransformWS;
947 Объявляет — const FPlane PlantPlaneWS = LegData.Plant.GetPlantPlaneWS(GetRootToComponent(), Context.OwningComponentToWorld);
949 Объявляет — const FVector FKBoneLocationProjectedWS = UE::Anim::FootPlacement::PointDirectionPlaneIntersection( FKBoneTransformWS.GetLocation(), Context.ApproachDirWS, PlantPlaneWS);
954 Объявляет — UObject* LogOwner = Context.CSPContext.AnimInstanceProxy->GetAnimInstanceObject();
955 Объявляет — FName LogCategory = "FootPlacement";
957 Вызывает UE_VLOG_SPHERE(LogOwner, LogCategory, Display, FKBoneTransformWS.GetLocation(), 0, FKColor, TEXT(""))
959 Вызывает UE_VLOG_SPHERE(LogOwner, LogCategory, Display, FKBoneLocationProjectedWS, 0, FKColor, TEXT(""))
961 Вызывает UE_VLOG_SPHERE(LogOwner, LogCategory, Display, IKBoneTransformWS.GetLocation(), 0, CurrentPlantColor, TEXT(""))
963 Объявляет — const FVector IKBoneLocationProjectedWS = UE::Anim::FootPlacement::PointDirectionPlaneIntersection( IKBoneTransformWS.GetLocation(), Context.ApproachDirWS, PlantPlaneWS);
968 Вызывает UE_VLOG_SPHERE(LogOwner, LogCategory, Display, IKBoneLocationProjectedWS, 0, CurrentPlantColor, TEXT(""))
969 Вызывает UE_VLOG_SEGMENT_THICK(LogOwner, LogCategory, Display, IKBoneTransformWS.GetLocation(), IKBoneLocationProjectedWS, CurrentPlantColor, 2, TEXT(""))
971 Объявляет — const float UnplantRadius = PlantSettings.UnplantRadius;
972 Объявляет — const FVector PlantCenter = UE::Anim::FootPlacement::PointDirectionPlaneIntersection( IKBoneTransformWS.GetLocation(), Context.ApproachDirWS, PlantPlaneWS);
977 Вызывает UE_VLOG_CIRCLE(LogOwner, LogCategory, Display, PlantCenter, PlantPlaneWS.GetNormal(), UnplantRadius, PlantedColor, TEXT(""))
979 Если (PlantSettings.ReplantRadiusRatio < 1.0f)
981   Объявляет — const float ReplantRadius = PlantSettings.UnplantRadius * PlantSettings.ReplantRadiusRatio;
985   Вызывает UE_VLOG_CIRCLE(LogOwner, LogCategory, Display, PlantCenter, PlantPlaneWS.GetNormal(), ReplantRadius, ReplantedColor, TEXT(""))
1004 Если (PlantSettings.SeparatingDistance > 0.0f)
1012   Вызывает TRACE_ANIM_NODE_VALUE(Context.CSPContext, TEXT("DistanceToSeparatingPlane"), DebugData.LegsInfo[LegData.Idx].DistanceToSeparatingPlane)
1015 Вызывает TRACE_ANIM_NODE_VALUE(Context.CSPContext, TStringBuilder<256>().Append("HyperExtension - ").Append(FString::FromInt(LegData.Idx)).ToString(), DebugData.LegsInfo[LegData.Idx].HyperExtensionAmount)
1016 Вызывает TRACE_ANIM_NODE_VALUE(Context.CSPContext, TStringBuilder<256>().Append("Roll - ").Append(FString::FromInt(LegData.Idx)).ToString(), DebugData.LegsInfo[LegData.Idx].RollAmount)
1017 Вызывает TRACE_ANIM_NODE_VALUE(Context.CSPContext, TStringBuilder<256>().Append("Pull - ").Append(FString::FromInt(LegData.Idx)).ToString(), DebugData.LegsInfo[LegData.Idx].PullAmount)
1018 Вызывает TRACE_ANIM_NODE_VALUE(Context.CSPContext, TStringBuilder<256>().Append("AlignmentAlpha - ").Append(FString::FromInt(LegData.Idx)).ToString(), LegData.InputPose.AlignmentAlpha)
1020 Вызывает TRACE_ANIM_NODE_VALUE(Context.CSPContext, TStringBuilder<256>().Append("FootSpeed - ").Append(FString::FromInt(LegData.Idx)).ToString(), LegData.InputPose.Speed)
1021 Вызывает TRACE_ANIM_NODE_VALUE(Context.CSPContext, TStringBuilder<256>().Append("DistanceToPlant - ").Append(FString::FromInt(LegData.Idx)).ToString(), LegData.InputPose.DistanceToPlant)
1022 Вызывает TRACE_ANIM_NODE_VALUE(Context.CSPContext, TStringBuilder<256>().Append("DisableLeg - ").Append(FString::FromInt(LegData.Idx)).ToString(), LegData.InputPose.DisableLeg)
```

<a id="sym-34010"></a>

## FAnimNode_FootPlacement::DrawDebug

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_FootPlacement.cpp, строка 1029 · function

```
void FAnimNode_FootPlacement::DrawDebug(const UE::Anim::FootPlacement::FEvaluationContext & Context,const UE::Anim::FootPlacement::FLegRuntimeData & LegData,const UE::Anim::FootPlacement::FPlantResult & PlantResult) const
```

AST · строки 1029–1133

```
1034 Объявляет — using namespace UE::Anim::FootPlacement;
1036 Объявляет — const FColor FKColor = FColor::Blue;
1037 Объявляет — const FColor PlantedColor = FColor::Red;
1038 Объявляет — const FColor UnplantedColor = FColor::Green;
1039 Объявляет — const FColor ReplantedColor = FColor::Orange;
1041 Объявляет — FColor CurrentPlantColor;
1042 Выбор ветви — switch (LegData.Plant.PlantType)
1044   Ветка UE::Anim::FootPlacement::EPlantType::Planted
1044     Записывает в CurrentPlantColor значение PlantedColor
1044     Выходит из ближайшего цикла или switch — break;
1045   Ветка UE::Anim::FootPlacement::EPlantType::Unplanted
1045     Записывает в CurrentPlantColor значение UnplantedColor
1045     Выходит из ближайшего цикла или switch — break;
1046   Ветка UE::Anim::FootPlacement::EPlantType::Replanted
1046     Записывает в CurrentPlantColor значение ReplantedColor
1046     Выходит из ближайшего цикла или switch — break;
1047   Ветка default
1047     Вызывает check(false)
1047     Выходит из ближайшего цикла или switch — break;
1050 Объявляет — const FTransform FKBoneTransformWS = LegData.InputPose.FootToGround * LegData.InputPose.FootTransformCS * Context.OwningComponentToWorld;
1055 Объявляет — const FTransform IKBoneTransformWS = LegData.InputPose.FootToGround * LegData.AlignedFootTransformWS;
1059 Объявляет — const FPlane PlantPlaneWS = LegData.Plant.GetPlantPlaneWS(GetRootToComponent(), Context.OwningComponentToWorld);
1061 Объявляет — const FVector FKBoneLocationProjectedWS = UE::Anim::FootPlacement::PointDirectionPlaneIntersection( FKBoneTransformWS.GetLocation(), Context.ApproachDirWS, PlantPlaneWS);
1066 Вызывает Context.CSPContext.AnimInstanceProxy->AnimDrawDebugPoint( FKBoneTransformWS.GetLocation(), 10.0f, FKColor, false, -1.0f, SDPG_Foreground)
1068 Вызывает Context.CSPContext.AnimInstanceProxy->AnimDrawDebugPoint( FKBoneLocationProjectedWS, 15.0f, FKColor, false, -1.0f, SDPG_Foreground)
1070 Вызывает Context.CSPContext.AnimInstanceProxy->AnimDrawDebugLine( FKBoneTransformWS.GetLocation(), FKBoneLocationProjectedWS, FKColor, false, -1.0f, 1.0f, SDPG_Foreground)
1074 Вызывает Context.CSPContext.AnimInstanceProxy->AnimDrawDebugPoint( IKBoneTransformWS.GetLocation(), 10.0f, CurrentPlantColor, false, -1.0f, SDPG_Foreground)
1077 Объявляет — const FVector IKBoneLocationProjectedWS = UE::Anim::FootPlacement::PointDirectionPlaneIntersection( IKBoneTransformWS.GetLocation(), Context.ApproachDirWS, PlantPlaneWS);
1082 Вызывает Context.CSPContext.AnimInstanceProxy->AnimDrawDebugPoint( IKBoneLocationProjectedWS, 15.0f, CurrentPlantColor, false, -1.0f, SDPG_Foreground)
1084 Вызывает Context.CSPContext.AnimInstanceProxy->AnimDrawDebugLine( IKBoneTransformWS.GetLocation(), IKBoneLocationProjectedWS, CurrentPlantColor, false, -1.0f, 1.0f, SDPG_Foreground)
1089 Объявляет — const float UnplantRadius = PlantSettings.UnplantRadius;
1090 Объявляет — const FVector PlantCenter = UE::Anim::FootPlacement::PointDirectionPlaneIntersection( IKBoneTransformWS.GetLocation(), Context.ApproachDirWS, PlantPlaneWS);
1094 Вызывает Context.CSPContext.AnimInstanceProxy->AnimDrawDebugCircle( PlantCenter, UnplantRadius, 24, PlantedColor, PlantPlaneWS.GetNormal(), false, -1.0f, SDPG_Foreground, 0.5f)
1098 Если (PlantSettings.ReplantRadiusRatio < 1.0f)
1100   Объявляет — const float ReplantRadius = PlantSettings.UnplantRadius * PlantSettings.ReplantRadiusRatio;
1103   Вызывает Context.CSPContext.AnimInstanceProxy->AnimDrawDebugCircle( PlantCenter, ReplantRadius, 24, ReplantedColor, PlantPlaneWS.GetNormal(), false, -1.0f, SDPG_Foreground, 0.5f)
1108 Объявляет — FString InputPoseMessage = FString::Printf( TEXT("%s\n\t - InputPose [ AlignmentAlpha = %.2f, Speed = %.2f, DistanceToPlant = %.2f]"), *LegDefinitions[LegData.Idx].FKFootBone.BoneName.ToString(), LegData.InputPose.AlignmentAlpha, LegData.InputPose.Speed, LegData.InputPose.DistanceToPlant );
1114 Вызывает Context.CSPContext.AnimInstanceProxy->AnimDrawDebugOnScreenMessage(InputPoseMessage, FColor::White)
1116 Объявляет — FString ExtensionMessage = FString::Printf( TEXT("\t - HyperExtension[ Amount = %.2f, Roll = %.2f, Pull %.2f]"), DebugData.LegsInfo[LegData.Idx].HyperExtensionAmount, DebugData.LegsInfo[LegData.Idx].RollAmount, DebugData.LegsInfo[LegData.Idx].PullAmount);
1121 Вызывает Context.CSPContext.AnimInstanceProxy->AnimDrawDebugOnScreenMessage(ExtensionMessage, (DebugData.LegsInfo[LegData.Idx].HyperExtensionAmount <= 0.0f) ? FColor::Green : FColor::Red)
1124 Если (PlantSettings.SeparatingDistance > 0.0f)
1126   Объявляет — FString SeparationPlaneMessage = FString::Printf( TEXT("\t - Distance To Separating Plane = %.2f"), DebugData.LegsInfo[LegData.Idx].DistanceToSeparatingPlane);
1129   Вызывает Context.CSPContext.AnimInstanceProxy->AnimDrawDebugOnScreenMessage(SeparationPlaneMessage, (DebugData.LegsInfo[LegData.Idx].DistanceToSeparatingPlane < 0.0f) ? FColor::Red : FColor::Green)
```

<a id="sym-34011"></a>

## FAnimNode_FootPlacement::FAnimNode_FootPlacement

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_FootPlacement.cpp, строка 1136 · function

```
FAnimNode_FootPlacement::FAnimNode_FootPlacement()
```

AST · строки 1136–1138

```
1137 Пустое тело функции.
```

<a id="sym-34012"></a>

## FAnimNode_FootPlacement::GatherDebugData

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_FootPlacement.cpp, строка 1141 · function

```
void FAnimNode_FootPlacement::GatherDebugData(FNodeDebugData & NodeDebugData)
```

Передаёт управление ComponentPose.GatherDebugData с аргументами NodeDebugData. Сам вызов записан как отдельная инструкция.

AST · строки 1141–1144

```
1143 Вызывает ComponentPose.GatherDebugData(NodeDebugData)
```

<a id="sym-34013"></a>

## FAnimNode_FootPlacement::Initialize_AnyThread

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_FootPlacement.cpp, строка 1146 · function

```
void FAnimNode_FootPlacement::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

AST · строки 1146–1150

```
1148 Вызывает FAnimNode_SkeletalControlBase::Initialize_AnyThread(Context)
1149 Вызывает ResetRuntimeData()
```

<a id="sym-34014"></a>

## FAnimNode_FootPlacement::UpdateInternal

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_FootPlacement.cpp, строка 1152 · function

```
void FAnimNode_FootPlacement::UpdateInternal(const FAnimationUpdateContext & Context)
```

AST · строки 1152–1164

```
1154 Вызывает FAnimNode_SkeletalControlBase::UpdateInternal(Context)
1157 Если (!bIsFirstUpdate && UpdateCounter.HasEverBeenUpdated() && !UpdateCounter.WasSynchronizedCounter(Context.AnimInstanceProxy->GetUpdateCounter()))
1159   Вызывает ResetRuntimeData()
1161 Вызывает UpdateCounter.SynchronizeWith(Context.AnimInstanceProxy->GetUpdateCounter())
1163 Обновляет CachedDeltaTime операцией += с Context.GetDeltaTime()
```

<a id="sym-34015"></a>

## FAnimNode_FootPlacement::EvaluateSkeletalControl_AnyThread

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_FootPlacement.cpp, строка 1166 · function

```
void FAnimNode_FootPlacement::EvaluateSkeletalControl_AnyThread(FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

AST · строки 1166–1384

```
1169 Вызывает SCOPE_CYCLE_COUNTER(STAT_FootPlacement_Eval)
1171 Вызывает check(OutBoneTransforms.Num() == 0)
1173 Ветка препроцессора — #if WITH_EDITOR
1175   Объявляет — USkeletalMeshComponent* SMC = Output.AnimInstanceProxy->GetSkelMeshComponent();
1176   Объявляет — bool bIsGameOrEditorPreviewWorld = SMC->GetWorld()->IsGameWorld() || SMC->GetWorld()->WorldType == EWorldType::EditorPreview;
1177   Если (!bIsGameOrEditorPreviewWorld && !SMC->GetUpdateAnimationInEditor())
1179     Завершает вызов без значения
1186 Объявляет — const float TeleportDistanceThreshold = Output.AnimInstanceProxy->GetSkelMeshComponent()->GetTeleportDistanceThreshold();
1187 Если (!bIsFirstUpdate && (TeleportDistanceThreshold > 0.0f))
1189   Объявляет — const FTransform ComponentTransform = Output.AnimInstanceProxy->GetComponentTransform();
1190   Объявляет — const FVector RootWorldSpaceLocation = ComponentTransform.TransformPosition( Output.Pose.GetComponentSpaceTransform(FCompactPoseBoneIndex(0)).GetTranslation());
1192   Объявляет — const FVector PrevRootWorldSpaceLocation = CharacterData.ComponentTransformWS.TransformPosition(GetRootToComponent().GetTranslation());
1193   Если (FVector::DistSquared(RootWorldSpaceLocation, PrevRootWorldSpaceLocation) > FMath::Square(TeleportDistanceThreshold))
1195     Вызывает ResetRuntimeData()
1199 Ветка препроцессора — #if ENABLE_FOOTPLACEMENT_DEBUG
1200   Объявляет — UE::Anim::FootPlacement::FDebugData LastDebugData = DebugData;
1204 Объявляет — const FVector ApproachDirCS = -FVector::UpVector;
1205 Объявляет — UE::Anim::FootPlacement::FEvaluationContext FootPlacementContext(Output, ApproachDirCS, CachedDeltaTime);
1208 Вызывает GatherPelvisDataFromInputs(FootPlacementContext)
1210 Цикл — for (int32 FootIndex = 0; FootIndex < LegsData.Num(); ++FootIndex)
1212   Объявляет — UE::Anim::FootPlacement::FLegRuntimeData& LegData = LegsData[FootIndex];
1213   Объявляет — const FFootPlacemenLegDefinition& LegDef = LegDefinitions[FootIndex];
1214   Вызывает GatherLegDataFromInputs(FootPlacementContext, LegData, LegDef)
1218   Записывает в PlantRuntimeSettings.UnplantRadiusSqrd значение PlantSettings.UnplantRadius * PlantSettings.UnplantRadius
1219   Записывает в PlantRuntimeSettings.ReplantRadiusSqrd значение PlantRuntimeSettings.UnplantRadiusSqrd * PlantSettings.ReplantRadiusRatio * PlantSettings.ReplantRadiusRatio
1222   Записывает в PlantRuntimeSettings.CosHalfUnplantAngle значение FMath::Cos(FMath::DegreesToRadians(PlantSettings.UnplantAngle / 2.0f))
1223   Записывает в PlantRuntimeSettings.CosHalfReplantAngle значение FMath::Cos(FMath::DegreesToRadians( (PlantSettings.UnplantAngle * PlantSettings.ReplantAngleRatio) / 2.0f))
1228 Вызывает ProcessCharacterState(FootPlacementContext)
1229 Вызывает CalculateFootMidpoint(FootPlacementContext, LegsData, PelvisData.InputPose.FootMidpointCS)
1230 Перебор — for (UE::Anim::FootPlacement::FLegRuntimeData& LegData : LegsData)
1232   Вызывает ProcessFootAlignment(FootPlacementContext, LegData)
1236 Объявляет — FTransform PelvisTransformCS = SolvePelvis(FootPlacementContext);
1238 Ветка препроцессора — #if ENABLE_FOOTPLACEMENT_DEBUG
1239   Объявляет — const FTransform PelvisTargetTransformCS = PelvisTransformCS;
1240   Если (CVarAnimNodeFootPlacementDebug.GetValueOnAnyThread())
1243     Объявляет — FString HeaderMessage = FString::Printf(TEXT("FOOT PLACEMENT DEBUG"));
1244     Вызывает FootPlacementContext.CSPContext.AnimInstanceProxy->AnimDrawDebugOnScreenMessage(HeaderMessage, FColor::Cyan)
1247 Если (PelvisSettings.bEnableInterpolation)
1249   Объявляет — const FTransform& RootToComponent = GetRootToComponent();
1250   Объявляет — const FTransform TargetPelvisTransformRS = PelvisTransformCS.GetRelativeTransform(RootToComponent);
1251   Объявляет — const FTransform PelvisTransformRS = UpdatePelvisInterpolationRootSpace(FootPlacementContext, TargetPelvisTransformRS);
1252   Записывает в PelvisTransformCS значение PelvisTransformRS * RootToComponent
1255 Записывает в PelvisData.DisablePelvis значение Output.Curve.Get(PelvisSettings.DisablePelvisCurveName)
1256 Вызывает PelvisTransformCS.BlendWith(PelvisData.InputPose.FKTransformCS, PelvisData.DisablePelvis)
1258 Вызывает check(!PelvisTransformCS.ContainsNaN())
1259 Вызывает OutBoneTransforms.Add(FBoneTransform(PelvisData.Bones.FkBoneIndex, PelvisTransformCS))
1261 Если (InterpolationSettings.bSmoothRootBone)
1264   Объявляет — FTransform RootBoneTransform = Output.Pose.GetComponentSpaceTransform(FCompactPoseBoneIndex(0));
1265   Объявляет — const FVector TranslationDelta = PelvisTransformCS.GetTranslation() - PelvisData.InputPose.FKTransformCS.GetTranslation();
1267   Вызывает RootBoneTransform.AddToTranslation(TranslationDelta)
1268   Вызывает check(!RootBoneTransform.ContainsNaN())
1269   Вызывает OutBoneTransforms.Add(FBoneTransform(FCompactPoseBoneIndex(0), RootBoneTransform))
1272 Цикл — for (int32 FootIndex = 0; FootIndex < LegsData.Num(); ++FootIndex)
1274   Объявляет — UE::Anim::FootPlacement::FLegRuntimeData& LegData = LegsData[FootIndex];
1275   Объявляет — const FFootPlacemenLegDefinition& LegDef = LegDefinitions[FootIndex];
1277   Объявляет — const UE::Anim::FootPlacement::FPlantResult PlantResult = FinalizeFootAlignment(FootPlacementContext, LegData, LegDef, PelvisTransformCS);
1282   Вызывает OutBoneTransforms.Add(PlantResult.FootTranformCS)
1286   Ветка препроцессора — #if ENABLE_FOOTPLACEMENT_DEBUG
1287     Если (FVisualLogger::IsRecording())
1289       Вызывает DrawVLog(FootPlacementContext, LegData, PlantResult)
1293   Ветка препроцессора — #if ENABLE_FOOTPLACEMENT_DEBUG
1294     Если (CVarAnimNodeFootPlacementDebug.GetValueOnAnyThread())
1296       Вызывает DrawDebug(FootPlacementContext, LegData, PlantResult)
1299       Записывает в DebugData.OutputFootLocationsWS[FootIndex] значение FootPlacementContext.OwningComponentToWorld.TransformPosition(PlantResult.FootTranformCS.Transform.GetLocation())
1301       Записывает в DebugData.InputFootLocationsWS[FootIndex] значение FootPlacementContext.OwningComponentToWorld.TransformPosition(LegData.InputPose.FootTransformCS.GetLocation())
1302       Операция — ;
1307 Вызывает OutBoneTransforms.Sort(FCompareBoneTransformIndex())
1309 Записывает в CachedDeltaTime значение 0.0f
1311 Ветка препроцессора — #if ENABLE_FOOTPLACEMENT_DEBUG
1313   Объявляет — FAnimInstanceProxy* AnimInstanceProxy = Output.AnimInstanceProxy;
1314   Объявляет — const FTransform ComponentTransform = AnimInstanceProxy->GetSkelMeshComponent()->GetComponentTransform();
1317   Объявляет — const FVector InputPelvisLocationWS = ComponentTransform.TransformPosition(PelvisData.InputPose.FKTransformCS.GetLocation());
1318   Объявляет — const FVector OutputPelvisLocationWS = ComponentTransform.TransformPosition(PelvisTransformCS.GetLocation());
1320   Записывает в DebugData.InputPelvisLocationWS значение InputPelvisLocationWS
1321   Записывает в DebugData.OutputPelvisLocationWS значение OutputPelvisLocationWS
1323   Если (CVarAnimNodeFootPlacementDebug.GetValueOnAnyThread())
1325     Объявляет — const int32 DrawIndex = CVarAnimNodeFootPlacementDebugDrawHistory.GetValueOnAnyThread();
1326     Если ((DrawIndex != 0) && !bIsFirstUpdate)
1328       Если (DrawIndex == -1)
1330         Вызывает AnimInstanceProxy->AnimDrawDebugLine(LastDebugData.OutputPelvisLocationWS, DebugData.OutputPelvisLocationWS, FColor::Magenta, true, -1.0f, 0.5f)
1331         Вызывает AnimInstanceProxy->AnimDrawDebugLine(LastDebugData.InputPelvisLocationWS, DebugData.InputPelvisLocationWS, FColor::Blue, true, -1.0f, 0.5f)
1333       Если (DrawIndex > 0 && DebugData.OutputFootLocationsWS.IsValidIndex(DrawIndex - 1))
1335         Объявляет — const int32 FootIndex = DrawIndex - 1;
1336         Вызывает AnimInstanceProxy->AnimDrawDebugLine(DebugData.OutputFootLocationsWS[FootIndex], LastDebugData.OutputFootLocationsWS[FootIndex], FColor::Magenta, true, -1.0f, 0.5f)
1337         Вызывает AnimInstanceProxy->AnimDrawDebugLine(DebugData.InputFootLocationsWS[FootIndex], LastDebugData.InputFootLocationsWS[FootIndex], FColor::Blue, true, -1.0f, 0.5f)
1341     Объявляет — const FTransform PelvisTransformWS = PelvisTransformCS * ComponentTransform;
1342     Объявляет — const FTransform BasePelvisTransformWS = PelvisData.InputPose.FKTransformCS * ComponentTransform;
1343     Объявляет — const FTransform PelvisTargetTransformWS = PelvisTargetTransformCS * ComponentTransform;
1345     Вызывает AnimInstanceProxy->AnimDrawDebugPoint( PelvisTransformWS.GetLocation(), 20.0f, FColor::Green, false, -1.0f, SDPG_Foreground)
1348     Вызывает AnimInstanceProxy->AnimDrawDebugPoint( BasePelvisTransformWS.GetLocation(), 20.0f, FColor::Blue, false, -1.0f, SDPG_Foreground)
1352     Вызывает AnimInstanceProxy->AnimDrawDebugPoint( PelvisTargetTransformWS.GetLocation(), 10.0f, FColor::Purple, false, -1.0f, SDPG_Foreground)
1355     Объявляет — const FVector IKFootRootLocationWS = ComponentTransform.TransformPosition(PelvisData.InputPose.IKRootTransformCS.GetLocation());
1356     Вызывает AnimInstanceProxy->AnimDrawDebugCircle( IKFootRootLocationWS, 100.0f, 24, FColor::Cyan, CharacterData.SmoothCapsuleGroundNormalWS, false, -1.0f, SDPG_Foreground, 0.5f)
1361   Ветка препроцессора — #if ENABLE_FOOTPLACEMENT_DEBUG
1362     Если (FVisualLogger::IsRecording())
1365       Объявляет — const FTransform PelvisTransformWS = PelvisTransformCS * ComponentTransform;
1366       Объявляет — const FTransform BasePelvisTransformWS = PelvisData.InputPose.FKTransformCS * ComponentTransform;
1367       Объявляет — const FTransform PelvisTargetTransformWS = PelvisTargetTransformCS * ComponentTransform;
1369       Объявляет — UObject* AnimInstance = AnimInstanceProxy->GetAnimInstanceObject();
1370       Вызывает UE_VLOG_SPHERE(AnimInstance, "FootPlacement", Display, PelvisTransformWS.GetTranslation(), 0, FColor::Green, TEXT(""))
1371       Вызывает UE_VLOG_SPHERE(AnimInstance, "FootPlacement", Display, BasePelvisTransformWS.GetTranslation(), 0, FColor::Blue, TEXT(""))
1372       Вызывает UE_VLOG_SPHERE(AnimInstance, "FootPlacement", Display, PelvisTargetTransformWS.GetTranslation(), 0, FColor::Purple, TEXT(""))
1374       Объявляет — const FVector IKFootRootLocationWS = ComponentTransform.TransformPosition(PelvisData.InputPose.IKRootTransformCS.GetLocation());
1375       Вызывает UE_VLOG_CIRCLE_THICK(AnimInstance, "FootPlacement", Display, IKFootRootLocationWS, CharacterData.SmoothCapsuleGroundNormalWS, 50, FColor::Cyan, 1, TEXT(""))
1381 Записывает в LastComponentLocation значение FootPlacementContext.OwningComponentToWorld.GetLocation()
1383 Записывает в bIsFirstUpdate значение false
```

<a id="sym-34016"></a>

## FAnimNode_FootPlacement::IsValidToEvaluate

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_FootPlacement.cpp, строка 1386 · function

```
bool FAnimNode_FootPlacement::IsValidToEvaluate(const USkeleton * Skeleton,const FBoneContainer & RequiredBones)
```

AST · строки 1386–1413

```
1388 Ветка препроцессора — #if ENABLE_FOOTPLACEMENT_DEBUG
1389   Если (!CVarAnimNodeFootPlacementEnable.GetValueOnAnyThread())
1391     Возвращает false
1395 Перебор — for (const UE::Anim::FootPlacement::FLegRuntimeData& LegData : LegsData)
1397   Если (!LegData.Bones.HipIndex.IsValid() || !LegData.Bones.FKIndex.IsValid() || !LegData.Bones.IKIndex.IsValid() || !LegData.Bones.BallIndex.IsValid())
1402     Возвращает false
1406 Если (!PelvisData.Bones.IkBoneIndex.IsValid() || !PelvisData.Bones.FkBoneIndex.IsValid())
1409   Возвращает false
1412 Возвращает true
```

<a id="sym-34017"></a>

## FAnimNode_FootPlacement::InitializeBoneReferences

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_FootPlacement.cpp, строка 1415 · function

```
void FAnimNode_FootPlacement::InitializeBoneReferences(const FBoneContainer & RequiredBones)
```

AST · строки 1415–1471

```
1417 Цикл — for (int32 FootIndex = 0; FootIndex < LegsData.Num(); ++FootIndex)
1419   Объявляет — FFootPlacemenLegDefinition& LegDef = LegDefinitions[FootIndex];
1420   Объявляет — UE::Anim::FootPlacement::FLegRuntimeData& LegData = LegsData[FootIndex];
1421   Вызывает LegDef.IKFootBone.Initialize(RequiredBones)
1422   Вызывает LegDef.FKFootBone.Initialize(RequiredBones)
1423   Вызывает LegDef.BallBone.Initialize(RequiredBones)
1425   Записывает в LegData.Bones.IKIndex значение LegDef.IKFootBone.GetCompactPoseIndex(RequiredBones)
1426   Записывает в LegData.Bones.FKIndex значение LegDef.FKFootBone.GetCompactPoseIndex(RequiredBones)
1427   Записывает в LegData.Bones.BallIndex значение LegDef.BallBone.GetCompactPoseIndex(RequiredBones)
1429   Если ((!LegData.Bones.IKIndex.IsValid()) || (!LegData.Bones.FKIndex.IsValid()) || (!LegData.Bones.BallIndex.IsValid()))
1433     Выходит из ближайшего цикла или switch — break;
1436   Вызывает UE::Anim::FootPlacement::FindChainLengthRootBoneIndex( LegData.Bones.FKIndex, FMath::Max(LegDef.NumBonesInLimb, 1), RequiredBones, LegData.Bones.HipIndex, LegData.Bones.LimbLength)
1440   Объявляет — const FTransform BallTransformLS = RequiredBones.GetRefPoseTransform(LegData.Bones.BallIndex);
1441   Записывает в LegData.Bones.FootLength значение BallTransformLS.GetLocation().Size()
1443   Ветка препроцессора — #if ENABLE_FOOTPLACEMENT_DEBUG
1445     Объявляет — const FVector RefPoseGroundNormalCS = FVector::UpVector;
1446     Объявляет — const FTransform BallRefTransformCS = FAnimationRuntime::GetComponentSpaceRefPose( LegData.Bones.BallIndex, RequiredBones);
1449     Объявляет — const FVector BallAlignmentDeltaCS = -BallRefTransformCS.GetLocation();
1450     Объявляет — const FVector BallAlignmenfOffsetCS = (BallAlignmentDeltaCS | RefPoseGroundNormalCS) * RefPoseGroundNormalCS;
1451     Записывает в LegData.InputPose.BallToGround значение FTransform(BallRefTransformCS.GetRotation().UnrotateVector(BallAlignmenfOffsetCS))
1453     Объявляет — const FTransform FKFootTransformCS = FAnimationRuntime::GetComponentSpaceRefPose( LegData.Bones.FKIndex, RequiredBones);
1456     Объявляет — const FVector FootAlignmentDeltaCS = -FKFootTransformCS.GetLocation();
1457     Объявляет — const FVector FootAlignmentOffsetCS = (FootAlignmentDeltaCS | RefPoseGroundNormalCS) * RefPoseGroundNormalCS;
1458     Записывает в LegData.InputPose.FootToGround значение FTransform(FKFootTransformCS.GetRotation().UnrotateVector(FootAlignmentOffsetCS))
1461   Записывает в LegData.SpeedCurveName значение LegDef.SpeedCurveName
1462   Записывает в LegData.DisableLockCurveName значение LegDef.DisableLockCurveName
1463   Записывает в LegData.DisableLegCurveName значение LegDef.DisableLegCurveName
1466 Вызывает PelvisBone.Initialize(RequiredBones)
1467 Вызывает IKFootRootBone.Initialize(RequiredBones)
1469 Записывает в PelvisData.Bones.FkBoneIndex значение PelvisBone.GetCompactPoseIndex(RequiredBones)
1470 Записывает в PelvisData.Bones.IkBoneIndex значение IKFootRootBone.GetCompactPoseIndex(RequiredBones)
```

<a id="sym-34018"></a>

## FAnimNode_FootPlacement::GatherPelvisDataFromInputs

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_FootPlacement.cpp, строка 1473 · function

```
void FAnimNode_FootPlacement::GatherPelvisDataFromInputs(const UE::Anim::FootPlacement::FEvaluationContext & Context)
```

AST · строки 1473–1486

```
1475 Записывает в PelvisData.InputPose.FKTransformCS значение Context.CSPContext.Pose.GetComponentSpaceTransform(PelvisData.Bones.FkBoneIndex)
1477 Записывает в PelvisData.InputPose.IKRootTransformCS значение Context.CSPContext.Pose.GetComponentSpaceTransform(PelvisData.Bones.IkBoneIndex)
1480 Записывает в PelvisData.InputPose.RootTransformCS значение Context.CSPContext.Pose.GetComponentSpaceTransform(FCompactPoseBoneIndex(0))
1485 Записывает в PelvisData.MaxOffsetSqrd значение PelvisSettings.MaxOffset * PelvisSettings.MaxOffset
```

<a id="sym-34019"></a>

## FAnimNode_FootPlacement::GatherLegDataFromInputs

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_FootPlacement.cpp, строка 1488 · function

```
void FAnimNode_FootPlacement::GatherLegDataFromInputs(const UE::Anim::FootPlacement::FEvaluationContext & Context,UE::Anim::FootPlacement::FLegRuntimeData & LegData,const FFootPlacemenLegDefinition & LegDef)
```

AST · строки 1488–1564

```
1493 Объявляет — FVector LastBallLocation = LegData.InputPose.BallTransformCS.GetLocation();
1495 Записывает в LegData.InputPose.FootFKTransformCS значение Context.CSPContext.Pose.GetComponentSpaceTransform(LegData.Bones.FKIndex)
1497 Объявляет — const FTransform BallTransformCS = Context.CSPContext.Pose.GetComponentSpaceTransform(LegData.Bones.BallIndex);
1500 Записывает в LegData.InputPose.FootTransformCS значение Context.CSPContext.Pose.GetComponentSpaceTransform(LegData.Bones.IKIndex)
1502 Записывает в LegData.InputPose.HipTransformCS значение Context.CSPContext.Pose.GetComponentSpaceTransform(LegData.Bones.HipIndex)
1505 Записывает в LegData.InputPose.BallToFoot значение LegData.InputPose.FootFKTransformCS.GetRelativeTransform(BallTransformCS)
1507 Записывает в LegData.InputPose.FootToBall значение BallTransformCS.GetRelativeTransform(LegData.InputPose.FootFKTransformCS)
1512 Записывает в LegData.InputPose.BallTransformCS значение LegData.InputPose.FootToBall * LegData.InputPose.FootTransformCS
1515 Если (bIsFirstUpdate)
1517   Объявляет — const FTransform& RootToComponent = GetRootToComponent();
1519   Записывает в LegData.AlignedFootTransformRS значение LegData.InputPose.FootTransformCS.GetRelativeTransform(RootToComponent)
1520   Записывает в LegData.AlignedFootTransformWS значение LegData.InputPose.FootTransformCS * Context.OwningComponentToWorld
1521   Записывает в LegData.UnalignedFootTransformRS значение LegData.AlignedFootTransformRS
1522   Записывает в LegData.UnalignedFootTransformWS значение LegData.AlignedFootTransformWS
1524   Объявляет — const FVector IKFootRootLocationWS = Context.OwningComponentToWorld.TransformPosition(PelvisData.InputPose.IKRootTransformCS.GetLocation());
1527   Объявляет — const FVector IKFootRootLocationRS = RootToComponent.InverseTransformPosition(PelvisData.InputPose.IKRootTransformCS.GetLocation());
1528   Записывает в LegData.Plant.PlantPlaneRS значение FPlane(IKFootRootLocationRS, -Context.ApproachDirCS)
1530   Записывает в LegData.Plant.PlantType значение UE::Anim::FootPlacement::EPlantType::Unplanted
1531   Записывает в LegData.Plant.LastPlantType значение UE::Anim::FootPlacement::EPlantType::Unplanted
1532   Записывает в LastBallLocation значение LegData.InputPose.BallTransformCS.GetLocation()
1535 Если (PlantSpeedMode == EWarpingEvaluationMode::Graph)
1537   Объявляет — FVector BallTranslationDelta = LegData.InputPose.BallTransformCS.GetLocation() - LastBallLocation;
1540   Объявляет — const FQuat RootRotation = Context.CSPContext.Pose.GetComponentSpaceTransform(FCompactPoseBoneIndex(0)).GetRotation();
1541   Объявляет — const FVector CorrectedRootMotionTranslationDelta = RootRotation.RotateVector(Context.RootMotionTransformDelta.GetTranslation());
1542   Обновляет BallTranslationDelta операцией += с CorrectedRootMotionTranslationDelta
1544   Объявляет — const float BallDeltaDistance = BallTranslationDelta.Size();
1545   Записывает в LegData.InputPose.Speed значение BallDeltaDistance / Context.UpdateDeltaTime
1547 Иначе
1549   Объявляет — bool bValidSpeedCurve;
1551   Объявляет — const float DefaultSpeedCurveValue = PlantSettings.SpeedThreshold;
1552   Записывает в LegData.InputPose.Speed значение Context.CSPContext.Curve.Get(LegData.SpeedCurveName, bValidSpeedCurve, DefaultSpeedCurveValue)
1556 Записывает в LegData.InputPose.DisableLeg значение Context.CSPContext.Curve.Get(LegData.DisableLegCurveName)
1559 Записывает в LegData.InputPose.LockAlpha значение 1.0f - Context.CSPContext.Curve.Get(LegData.DisableLockCurveName)
1561 Записывает в LegData.InputPose.DistanceToPlant значение CalcTargetPlantPlaneDistance(Context, LegData.InputPose)
1562 Объявляет — const float FKAlignmentAlpha = GetAlignmentAlpha(Context, LegData.InputPose);
1563 Записывает в LegData.InputPose.AlignmentAlpha значение FKAlignmentAlpha
```

<a id="sym-34020"></a>

## FAnimNode_FootPlacement::CalculateFootMidpoint

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_FootPlacement.cpp, строка 1566 · function

```
void FAnimNode_FootPlacement::CalculateFootMidpoint(const UE::Anim::FootPlacement::FEvaluationContext & Context,TConstArrayView<UE::Anim::FootPlacement::FLegRuntimeData> InLegsData,FVector & OutMidpoint) const
```

AST · строки 1566–1574

```
1568 Объявляет — int32 NumLegs = LegsData.Num();
1569 Записывает в OutMidpoint значение FVector::ZeroVector
1570 Перебор — for (const UE::Anim::FootPlacement::FLegRuntimeData& LegData : InLegsData)
1572   Обновляет OutMidpoint операцией += с LegData.InputPose.FootTransformCS.GetLocation() / NumLegs
```

<a id="sym-34021"></a>

## FAnimNode_FootPlacement::ProcessCharacterState

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_FootPlacement.cpp, строка 1576 · function

```
void FAnimNode_FootPlacement::ProcessCharacterState(const UE::Anim::FootPlacement::FEvaluationContext & Context)
```

AST · строки 1576–1665

```
1578 Объявляет — const FVector LastComponentLocationWS = bIsFirstUpdate ? Context.OwningComponentToWorld.GetLocation() : CharacterData.ComponentTransformWS.GetLocation();
1582 Если (bIsFirstUpdate)
1584   Записывает в CharacterData.SmoothCapsuleGroundNormalWS значение -Context.ApproachDirWS
1585   Вызывает CharacterData.SmoothCapsuleGroundNormalSpringState.Reset()
1588 Записывает в CharacterData.ComponentTransformWS значение Context.OwningComponentToWorld
1589 Объявляет — const FVector ComponentLocationWS = CharacterData.ComponentTransformWS.GetLocation();
1591 Объявляет — const bool bWasOnGround = CharacterData.bIsOnGround;
1592 Записывает в CharacterData.bIsOnGround значение !Context.MovementComponent ? true : ((Context.MovementComponent->MovementMode == MOVE_Walking) || (Context.MovementComponent->MovementMode == MOVE_NavWalking)) && Context.MovementComponent->CurrentFloor.bBlockingHit
1598 Записывает в CharacterData.ComponentMoveDeltaWS значение FVector::ZeroVector
1599 Объявляет — bool bOnGround = !PelvisSettings.bDisablePelvisOffsetInAir || (CharacterData.bIsOnGround && bWasOnGround);
1600 Если (bOnGround && PelvisSettings.ActorMovementCompensationMode != EActorMovementCompensationMode::ComponentSpace)
1602   Объявляет — FVector OwningComponentAdjustedLastLocationWS;
1603   Если (PelvisSettings.ActorMovementCompensationMode == EActorMovementCompensationMode::SuddenMotionOnly)
1605     Объявляет — FQuat SlopeDelta = FQuat::FindBetweenNormals(CharacterData.SmoothCapsuleGroundNormalWS, Context.GetMovementComponentFloorNormal());
1606     Записывает в SlopeDelta значение UKismetMathLibrary::QuaternionSpringInterp( FQuat::Identity, SlopeDelta, CharacterData.SmoothCapsuleGroundNormalSpringState, InterpolationSettings.FloorAngularStiffness, 1.0f, Context.UpdateDeltaTime, 1.0f, 0.0f)
1615     Записывает в CharacterData.SmoothCapsuleGroundNormalWS значение SlopeDelta.RotateVector(CharacterData.SmoothCapsuleGroundNormalWS)
1618     Объявляет — const FVector CapsuleFloorNormalWS = CharacterData.SmoothCapsuleGroundNormalWS;
1619     Записывает в OwningComponentAdjustedLastLocationWS значение (FMath::Abs(Context.ApproachDirWS | CapsuleFloorNormalWS) > DELTA) ? UE::Anim::FootPlacement::PointDirectionPlaneIntersection( ComponentLocationWS, Context.ApproachDirWS, FPlane(LastComponentLocationWS, CapsuleFloorNormalWS)) : ComponentLocationWS
1627   Иначе
1630     Записывает в OwningComponentAdjustedLastLocationWS значение LastComponentLocationWS
1634   Объявляет — const FVector CapsuleMoveOffsetWS = (ComponentLocationWS - OwningComponentAdjustedLastLocationWS - BaseTranslationDelta) * -Context.ApproachDirWS;
1637   Обновляет CharacterData.ComponentMoveDeltaWS операцией -= с CapsuleMoveOffsetWS
1638   Если (!CapsuleMoveOffsetWS.IsNearlyZero(KINDA_SMALL_NUMBER))
1640     Объявляет — const FVector CapsuleMoveOffsetCS = Context.OwningComponentToWorld.InverseTransformVectorNoScale(CapsuleMoveOffsetWS);
1644     Обновляет PelvisData.Interpolation.PelvisTranslationOffset операцией -= с CapsuleMoveOffsetCS
1646     Перебор — for (UE::Anim::FootPlacement::FLegRuntimeData& LegData : LegsData)
1650       Записывает в LegData.Plant.PlantPlaneRS значение LegData.Plant.PlantPlaneRS.TranslateBy(-CapsuleMoveOffsetCS)
1656 Записывает в CharacterData.CharacterVelocityWS значение Context.GetCharacterVelocity()
1659 Объявляет — const FVector CapsuleMoveOffsetWS = (ComponentLocationWS - LastComponentLocationWS);
1661 Объявляет — const FVector CapsuleMoveOffsetCS = Context.OwningComponentToWorld.InverseTransformVectorNoScale(CapsuleMoveOffsetWS);
1663 Обновляет CharacterData.ComponentMoveDeltaWS операцией += с CapsuleMoveOffsetWS
```

<a id="sym-34022"></a>

## FAnimNode_FootPlacement::ProcessFootAlignment

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_FootPlacement.cpp, строка 1667 · function

```
void FAnimNode_FootPlacement::ProcessFootAlignment(const UE::Anim::FootPlacement::FEvaluationContext & Context,UE::Anim::FootPlacement::FLegRuntimeData & LegData)
```

AST · строки 1667–1898

```
1671 Объявляет — UE::Anim::FootPlacement::FLegRuntimeData::FInputPoseData& InputPose = LegData.InputPose;
1672 Объявляет — UE::Anim::FootPlacement::FLegRuntimeData::FInterpolationData& Interpolation = LegData.Interpolation;
1673 Объявляет — UE::Anim::FootPlacement::FLegRuntimeData::FBoneData& Bones = LegData.Bones;
1674 Объявляет — UE::Anim::FootPlacement::FLegRuntimeData::FPlantData& Plant = LegData.Plant;
1676 Объявляет — const FTransform& RootToComponent = GetRootToComponent();
1677 Если (PlantSettings.bReconstructWorldPlantFromVelocity)
1680   Записывает в LegData.AlignedFootTransformWS значение LegData.AlignedFootTransformRS * RootToComponent * Context.OwningComponentToWorld
1681   Вызывает LegData.AlignedFootTransformWS.AddToTranslation(-CharacterData.CharacterVelocityWS * Context.UpdateDeltaTime)
1683   Записывает в LegData.UnalignedFootTransformWS значение LegData.UnalignedFootTransformRS * RootToComponent * Context.OwningComponentToWorld
1684   Вызывает LegData.UnalignedFootTransformWS.AddToTranslation(-CharacterData.CharacterVelocityWS * Context.UpdateDeltaTime)
1686 Иначе
1688   Вызывает LegData.AlignedFootTransformWS.AddToTranslation(-BaseTranslationDelta)
1689   Вызывает LegData.UnalignedFootTransformWS.AddToTranslation(-BaseTranslationDelta)
1692 Объявляет — const FTransform InputPoseFootTransformWS = InputPose.FootTransformCS * Context.OwningComponentToWorld;
1693 Объявляет — const FTransform LastAlignedFootTransformWS = LegData.AlignedFootTransformWS;
1694 Объявляет — const FTransform LastUnalignedFootTransformWS = LegData.UnalignedFootTransformWS;
1695 Объявляет — const FTransform InputPoseFootTransformRS = InputPose.FootTransformCS.GetRelativeTransform(RootToComponent);
1697 Записывает в Plant.LastPlantType значение Plant.PlantType
1698 Вызывает DeterminePlantType( Context, InputPoseFootTransformWS, LastAlignedFootTransformWS, Plant, InputPose)
1705 Объявляет — const bool bIsPlanted = Plant.PlantType != UE::Anim::FootPlacement::EPlantType::Unplanted;
1706 Объявляет — const bool bWasPlanted = Plant.LastPlantType != UE::Anim::FootPlacement::EPlantType::Unplanted;
1708 Если (bIsPlanted)
1710   Объявляет — FTransform CurrentPlantedTransformWS;
1712   Выбор ветви — switch (PlantSettings.LockType)
1714     Ветка EFootPlacementLockType::Unlocked
1715       Выходит из ближайшего цикла или switch — break;
1716     Ветка EFootPlacementLockType::PivotAroundBall
1719       Записывает в CurrentPlantedTransformWS значение GetFootPivotAroundBallWS(Context, InputPose, LastUnalignedFootTransformWS)
1719       Операция — ;
1721       Выходит из ближайшего цикла или switch — break;
1722     Ветка EFootPlacementLockType::PivotAroundAnkle
1725       Записывает в CurrentPlantedTransformWS значение InputPoseFootTransformWS
1726       Вызывает CurrentPlantedTransformWS.SetLocation(LastUnalignedFootTransformWS.GetLocation())
1728       Выходит из ближайшего цикла или switch — break;
1729     Ветка EFootPlacementLockType::LockRotation
1733       Записывает в CurrentPlantedTransformWS значение LastUnalignedFootTransformWS
1735       Выходит из ближайшего цикла или switch — break;
1736     Ветка default
1736       Вызывает check(false)
1736       Выходит из ближайшего цикла или switch — break;
1739   Объявляет — const FTransform PlantedFootTransformCS = CurrentPlantedTransformWS * Context.OwningComponentToWorld.Inverse();
1741   Объявляет — FTransform PlantedFootTransformRS = PlantedFootTransformCS.GetRelativeTransform(RootToComponent);
1744   Объявляет — const FVector AlignedBoneLocationRS = PlantedFootTransformRS.GetLocation();
1745   Объявляет — const FPlane InputPosePlantPlane = FPlane(InputPoseFootTransformRS.GetLocation(), Context.ApproachDirWS);
1746   Объявляет — const FVector UnalignedBoneLocationRS = FVector::PointPlaneProject(AlignedBoneLocationRS, InputPosePlantPlane);
1748   Вызывает PlantedFootTransformRS.SetLocation(UnalignedBoneLocationRS)
1752   Записывает в Interpolation.UnalignedFootOffset значение InputPoseFootTransformRS.GetRelativeTransformReverse(PlantedFootTransformRS)
1754   Вызывает Interpolation.PlantOffsetTranslationSpringState.Reset()
1755   Вызывает Interpolation.PlantOffsetRotationSpringState.Reset()
1758   Записывает в Plant.TimeSinceFullyUnaligned значение 0.0f
1760 Иначе
1763   Записывает в Interpolation.UnalignedFootOffset значение UpdatePlantOffsetInterpolation(Context, Interpolation)
1767   Если (Plant.TimeSinceFullyUnaligned > 0.0f || FMath::IsNearlyZero(InputPose.AlignmentAlpha))
1769     Обновляет Plant.TimeSinceFullyUnaligned операцией += с Context.UpdateDeltaTime
1774 Если (PlantSettings.ReplantRadiusRatio >= 1.0f)
1776   Объявляет — const FVector ClampedTransltionOffset = Interpolation.UnalignedFootOffset.GetLocation().GetClampedToMaxSize(PlantSettings.UnplantRadius);
1777   Вызывает Interpolation.UnalignedFootOffset.SetLocation(ClampedTransltionOffset)
1781 Если (PlantSettings.ReplantAngleRatio >= 1.0f)
1783   Объявляет — FQuat ClampedRotationOffset = Interpolation.UnalignedFootOffset.GetRotation();
1784   Вызывает ClampedRotationOffset.Normalize()
1785   Записывает в ClampedRotationOffset значение ClampedRotationOffset.W < 0.0 ? -ClampedRotationOffset : ClampedRotationOffset
1787   Объявляет — FVector OffsetAxis;
1788   Объявляет — float OffsetAngle;
1789   Вызывает ClampedRotationOffset.ToAxisAndAngle(OffsetAxis, OffsetAngle)
1791   Объявляет — const float MaxAngle = FMath::DegreesToRadians(PlantSettings.UnplantAngle);
1792   Если (FMath::Abs(OffsetAngle) > MaxAngle)
1794     Записывает в ClampedRotationOffset значение FQuat(OffsetAxis, MaxAngle)
1796   Вызывает Interpolation.UnalignedFootOffset.SetRotation(ClampedRotationOffset)
1799 Объявляет — FTransform FootUnalignedTransformRS = InputPose.FootTransformCS.GetRelativeTransform(RootToComponent) * Interpolation.UnalignedFootOffset;
1801 Если (PlantSettings.SeparatingDistance > 0.0f)
1804   Объявляет — FVector FootUnalignedLocationRS = FootUnalignedTransformRS.GetLocation();
1805   Объявляет — const FVector MidPointToFoot = (InputPose.FootTransformCS.GetLocation() - PelvisData.InputPose.FootMidpointCS);
1806   Объявляет — const FVector PlaneNormal = MidPointToFoot.GetSafeNormal2D();
1807   Объявляет — const FVector PlaneCenter = PelvisData.InputPose.FootMidpointCS + PlaneNormal * PlantSettings.SeparatingDistance;
1808   Объявляет — const FPlane SeparatingPlane = FPlane(PlaneCenter, PlaneNormal);
1810   Объявляет — const TOptional<float> DistanceToSeparatingPlane = UE::Anim::FootPlacement::GetDistanceToPlaneAlongDirection(FootUnalignedLocationRS, SeparatingPlane, -PlaneNormal);
1813   Если (Plant.PlantType == UE::Anim::FootPlacement::EPlantType::Unplanted)
1815     Объявляет — FVector SeparatingPlaneOffset(FVector::ZeroVector);
1816     Если (DistanceToSeparatingPlane.Get(0.0f) < 0.0f)
1818       Записывает в SeparatingPlaneOffset значение -PlaneNormal * DistanceToSeparatingPlane.GetValue()
1821     Если (InterpolationSettings.bEnableSeparationInterpolation)
1823       Записывает в Interpolation.SeparatingPlaneOffset значение UKismetMathLibrary::VectorSpringInterp( Interpolation.SeparatingPlaneOffset, SeparatingPlaneOffset, Interpolation.SeparatingPlaneOffsetSpringState, InterpolationSettings.FloorLinearStiffness, InterpolationSettings.FloorLinearDamping, Context.UpdateDeltaTime, 1.0f, 0.0f)
1829     Иначе
1831       Записывает в Interpolation.SeparatingPlaneOffset значение SeparatingPlaneOffset
1834     Обновляет FootUnalignedLocationRS операцией += с Interpolation.SeparatingPlaneOffset
1835     Вызывает FootUnalignedTransformRS.SetLocation(FootUnalignedLocationRS)
1837   Иначе
1839     Записывает в Interpolation.SeparatingPlaneOffset значение FVector::ZeroVector
1840     Вызывает Interpolation.SeparatingPlaneOffsetSpringState.Reset()
1843   Ветка препроцессора — #if ENABLE_FOOTPLACEMENT_DEBUG
1844     Если (CVarAnimNodeFootPlacementDebug.GetValueOnAnyThread())
1846       Объявляет — const FVector PlaneNormalWS = Context.OwningComponentToWorld.TransformVector(PlaneNormal);
1846       Операция — ;
1847       Объявляет — const FVector PlaneCenterWS = Context.OwningComponentToWorld.TransformPosition(PlaneCenter);
1847       Операция — ;
1848       Вызывает Context.CSPContext.AnimInstanceProxy->AnimDrawDebugCircle( PlaneCenterWS, 25.0f, 24, FColor::Red, PlaneNormalWS, false, -1.0f, SDPG_Foreground, 0.5f)
1852       Записывает в DebugData.LegsInfo[LegData.Idx].DistanceToSeparatingPlane значение DistanceToSeparatingPlane.Get(0.0f)
1856   Ветка препроцессора — #if ENABLE_FOOTPLACEMENT_DEBUG
1857     Если (FVisualLogger::IsRecording())
1859       Объявляет — const FVector PlaneNormalWS = Context.OwningComponentToWorld.TransformVector(PlaneNormal);
1859       Операция — ;
1860       Объявляет — const FVector PlaneCenterWS = Context.OwningComponentToWorld.TransformPosition(PlaneCenter);
1860       Операция — ;
1862       Вызывает UE_VLOG_CIRCLE_THICK(Context.CSPContext.AnimInstanceProxy->GetAnimInstanceObject(), "FootPlacement", Display, PlaneCenterWS, PlaneNormalWS, 25, FColor::Red, 1, TEXT(""))
1867 Объявляет — FTransform BlendedUnalignedTransformRS;
1872 Вызывает BlendedUnalignedTransformRS.Blend(InputPoseFootTransformRS, FootUnalignedTransformRS, InputPose.LockAlpha)
1873 Записывает в LegData.UnalignedFootTransformRS значение BlendedUnalignedTransformRS
1874 Записывает в LegData.UnalignedFootTransformWS значение BlendedUnalignedTransformRS * RootToComponent * Context.OwningComponentToWorld
1877 Объявляет — const FTransform ComponentToWorldInv = Context.OwningComponentToWorld.Inverse();
1880 Объявляет — FPlane PlantPlaneWS = Plant.GetPlantPlaneWS(RootToComponent, Context.OwningComponentToWorld);
1881 Вызывает UpdatePlantingPlaneInterpolation(Context, LegData.UnalignedFootTransformWS, LastAlignedFootTransformWS, InputPose.AlignmentAlpha, PlantPlaneWS, InputPose, Interpolation)
1887 Объявляет — const FPlane PlantPlaneCS = PlantPlaneWS.TransformBy(ComponentToWorldInv.ToMatrixWithScale());
1888 Записывает в Plant.PlantPlaneRS значение PlantPlaneCS.TransformBy(RootToComponent.Inverse().ToMatrixWithScale())
1892 Записывает в LegData.AlignedFootTransformWS значение LegData.UnalignedFootTransformWS
1893 Вызывает AlignPlantToGround(Context, PlantPlaneWS, InputPose, LegData.AlignedFootTransformWS, Plant.TwistCorrection)
1895 Объявляет — const FTransform AlignedFootTransformCS = LegData.AlignedFootTransformWS * ComponentToWorldInv;
1896 Записывает в LegData.AlignedFootTransformRS значение AlignedFootTransformCS.GetRelativeTransform(RootToComponent)
1897 Записывает в LegData.AlignedFootTransformWS значение AlignedFootTransformCS * Context.OwningComponentToWorld
```

<a id="sym-34023"></a>

## FAnimNode_FootPlacement::GetApproachDirWS

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_FootPlacement.cpp, строка 1900 · function

```
FVector FAnimNode_FootPlacement::GetApproachDirWS(const FAnimationBaseContext & Context) const
```

AST · строки 1900–1904

```
1902 Объявляет — const USkeletalMeshComponent* OwningComponent = Context.AnimInstanceProxy->GetSkelMeshComponent();
1903 Возвращает -(OwningComponent->GetComponentTransform().GetRotation().GetUpVector())
```

<a id="sym-34024"></a>

## FAnimNode_FootPlacement::GetRootToComponent

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_FootPlacement.cpp, строка 1906 · function

```
const FTransform & FAnimNode_FootPlacement::GetRootToComponent() const
```

Границы Ctags · строки 1906–1909

```
1908 Возвращает PelvisData.InputPose.RootTransformCS
```

<a id="sym-34025"></a>

## FAnimNode_FootPlacement::SolvePelvis

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_FootPlacement.cpp, строка 1911 · function

```
FTransform FAnimNode_FootPlacement::SolvePelvis(const UE::Anim::FootPlacement::FEvaluationContext & Context)
```

AST · строки 1911–1981

```
1913 Объявляет — using namespace UE::Anim::FootPlacement;
1916 Объявляет — FTransform RebalancedPelvisTransform = PelvisData.InputPose.FKTransformCS;
1917 Объявляет — FVector PelvisOffsetDelta;
1918 Если (PelvisSettings.HorizontalRebalancingWeight)
1920   Объявляет — const int32 NumLegs = LegsData.Num();
1921   Объявляет — FVector OffsetAverage = FVector::ZeroVector;
1922   Перебор — for (const FLegRuntimeData& LegData : LegsData)
1924     Объявляет — const FVector LegTranslationOffset = GetRootToComponent().TransformPosition(LegData.AlignedFootTransformRS.GetLocation()) - LegData.InputPose.FootTransformCS.GetLocation();
1925     Обновляет OffsetAverage операцией += с LegTranslationOffset / NumLegs
1929   Записывает в PelvisOffsetDelta значение (OffsetAverage - Context.ApproachDirCS.Dot(OffsetAverage) * Context.ApproachDirCS) * PelvisSettings.HorizontalRebalancingWeight
1930   Вызывает RebalancedPelvisTransform.SetLocation(RebalancedPelvisTransform.GetLocation() + PelvisOffsetDelta)
1936 Объявляет — float MaxOffsetMin = BIG_NUMBER;
1937 Объявляет — float DesiredOffsetMin = BIG_NUMBER;
1938 Объявляет — float DesiredOffsetAvg = 0.0f;
1939 Объявляет — float MinOffsetMax = -BIG_NUMBER;
1941 Объявляет — const int32 FootNum = LegsData.Num();
1942 Перебор — for (const FLegRuntimeData& LegData : LegsData)
1944   Объявляет — FPelvisOffsetRangeForLimb PelvisOffsetRangeCS;
1945   Вызывает FindPelvisOffsetRangeForLimb( Context, LegData, GetRootToComponent().TransformPosition(LegData.AlignedFootTransformRS.GetLocation()), RebalancedPelvisTransform, PelvisOffsetRangeCS)
1952   Объявляет — const float DesiredOffset = PelvisOffsetRangeCS.DesiredExtension;
1953   Объявляет — const float MaxOffset = PelvisOffsetRangeCS.MaxExtension;
1954   Объявляет — const float MinOffset = PelvisOffsetRangeCS.MinExtension;
1956   Обновляет DesiredOffsetAvg операцией += с DesiredOffset / FootNum
1957   Записывает в DesiredOffsetMin значение FMath::Min(DesiredOffsetMin, DesiredOffset)
1958   Записывает в MaxOffsetMin значение FMath::Min(MaxOffsetMin, MaxOffset)
1959   Записывает в MinOffsetMax значение FMath::Max(MinOffsetMax, MinOffset)
1961 Объявляет — const float MinToAvg = DesiredOffsetAvg - DesiredOffsetMin;
1962 Объявляет — const float MinToMax = MaxOffsetMin - DesiredOffsetMin;
1964 Обновляет DesiredOffsetMin операцией -= с 0.05f
1968 Объявляет — const float Divisor = MinToAvg + MinToMax;
1969 Объявляет — float PelvisOffsetZ = FMath::IsNearlyZero(Divisor) ? DesiredOffsetMin : DesiredOffsetMin + ((MinToAvg * MinToMax) / Divisor);
1974 Записывает в PelvisOffsetZ значение FMath::Clamp(PelvisOffsetZ, MinOffsetMax, MaxOffsetMin)
1975 Обновляет PelvisOffsetDelta операцией += с -PelvisOffsetZ * Context.ApproachDirCS
1977 Объявляет — FTransform PelvisTransformCS = PelvisData.InputPose.FKTransformCS;
1978 Вызывает PelvisTransformCS.AddToTranslation(PelvisOffsetDelta)
1980 Возвращает PelvisTransformCS
```

<a id="sym-34026"></a>

## FAnimNode_FootPlacement::UpdatePelvisInterpolationRootSpace

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_FootPlacement.cpp, строка 1983 · function

```
FTransform FAnimNode_FootPlacement::UpdatePelvisInterpolationRootSpace(const UE::Anim::FootPlacement::FEvaluationContext & Context,const FTransform & TargetPelvisTransformRS)
```

AST · строки 1983–2017

```
1987 Объявляет — const FTransform& RootTransformCS = GetRootToComponent();
1988 Объявляет — const FVector PelvisLocationRS = RootTransformCS.InverseTransformPosition(PelvisData.InputPose.FKTransformCS.GetLocation());
1990 Объявляет — FTransform OutPelvisTransform = TargetPelvisTransformRS;
1992 Объявляет — FVector DesiredPelvisOffset = TargetPelvisTransformRS.GetLocation() - PelvisLocationRS;
1998 Объявляет — const float MaxOffsetSqrd = PelvisData.MaxOffsetSqrd;
1999 Объявляет — const float MaxOffset = PelvisSettings.MaxOffset;
2000 Если (DesiredPelvisOffset.SizeSquared() > MaxOffsetSqrd)
2002   Записывает в DesiredPelvisOffset значение DesiredPelvisOffset.GetClampedToMaxSize(MaxOffset)
2006 Объявляет — const FVector NewTranslationOffset = UKismetMathLibrary::VectorSpringInterp( PelvisData.Interpolation.PelvisTranslationOffset, DesiredPelvisOffset, PelvisData.Interpolation.PelvisTranslationSpringState, PelvisSettings.LinearStiffness, PelvisSettings.LinearDamping, Context.UpdateDeltaTime, 1.0f, 0.0f);
2011 Записывает в PelvisData.Interpolation.PelvisTranslationOffset значение NewTranslationOffset
2013 Вызывает OutPelvisTransform.SetLocation( PelvisLocationRS + PelvisData.Interpolation.PelvisTranslationOffset)
2016 Возвращает OutPelvisTransform
```

<a id="sym-34027"></a>

## IMPLEMENT_ANIMGRAPH_MESSAGE

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_OffsetRootBone.cpp, строка 23 · prototype

```
IMPLEMENT_ANIMGRAPH_MESSAGE(UE::AnimationWarping::FRootOffsetProvider)
```

[Одноимённые определения макроса](macros.md#macro-628)

<a id="sym-34028"></a>

## UE::Anim::OffsetRootBone::DamperImplicit

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_OffsetRootBone.cpp, строка 28 · function

```
float UE::Anim::OffsetRootBone::DamperImplicit(float Halflife,float DeltaTime,float Epsilon=1e-8f)
```

AST · строки 28–34

```
32 Записывает в Halflife значение FMath::Max(Halflife, DeltaTime)
33 Возвращает FMath::Clamp((1.0f - FMath::InvExpApprox((0.69314718056f * DeltaTime) / (Halflife + Epsilon))), 0.0f, 1.0f)
```

<a id="sym-34029"></a>

## UE::Anim::OffsetRootBone::ShouldExtractRootMotion

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_OffsetRootBone.cpp, строка 36 · function

```
bool UE::Anim::OffsetRootBone::ShouldExtractRootMotion(const EOffsetRootBoneMode OffsetMode)
```

AST · строки 36–50

```
38 Выбор ветви — switch (OffsetMode)
40   Ветка EOffsetRootBoneMode::Accumulate
41   Ветка EOffsetRootBoneMode::Interpolate
42   Ветка EOffsetRootBoneMode::LockOffsetAndConsumeAnimation
43   Ветка EOffsetRootBoneMode::LockOffsetIncreaseAndConsumeAnimation
44     Возвращает true
45   Ветка EOffsetRootBoneMode::LockOffsetAndIgnoreAnimation
46   Ветка EOffsetRootBoneMode::Release
47   Ветка default
48     Возвращает false
```

<a id="sym-34030"></a>

## UE::Anim::OffsetRootBone::ShouldCounterComponentDelta

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_OffsetRootBone.cpp, строка 52 · function

```
bool UE::Anim::OffsetRootBone::ShouldCounterComponentDelta(const EOffsetRootBoneMode OffsetMode)
```

AST · строки 52–66

```
54 Выбор ветви — switch (OffsetMode)
56   Ветка EOffsetRootBoneMode::Accumulate
57   Ветка EOffsetRootBoneMode::Interpolate
58     Возвращает false
59   Ветка EOffsetRootBoneMode::LockOffsetAndConsumeAnimation
60   Ветка EOffsetRootBoneMode::LockOffsetIncreaseAndConsumeAnimation
61   Ветка EOffsetRootBoneMode::LockOffsetAndIgnoreAnimation
62   Ветка EOffsetRootBoneMode::Release
63   Ветка default
64     Возвращает true
```

<a id="sym-34031"></a>

## FAnimNode_OffsetRootBone::GatherDebugData

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_OffsetRootBone.cpp, строка 69 · function

```
void FAnimNode_OffsetRootBone::GatherDebugData(FNodeDebugData & DebugData)
```

AST · строки 69–86

```
71 Вызывает Super::GatherDebugData(DebugData)
73 Объявляет — FString DebugLine = DebugData.GetNodeName(this);
74 Ветка препроцессора — #if ENABLE_ANIM_DEBUG
75   Если (const UEnum* ModeEnum = StaticEnum<EOffsetRootBoneMode>())
77     Обновляет DebugLine операцией += с FString::Printf(TEXT("\n - Translation Mode: (%s)"), *(ModeEnum->GetNameStringByIndex(static_cast<int32>(GetTranslationMode()))))
78     Обновляет DebugLine операцией += с FString::Printf(TEXT("\n - Rotation Mode: (%s)"), *(ModeEnum->GetNameStringByIndex(static_cast<int32>(GetRotationMode()))))
80   Обновляет DebugLine операцией += с FString::Printf(TEXT("\n - Translation Halflife: (%.3fd)"), GetTranslationHalflife())
81   Обновляет DebugLine операцией += с FString::Printf(TEXT("\n - Rotation Halflife: (%.3fd)"), GetRotationHalfLife())
83 Вызывает DebugData.AddDebugItem(DebugLine)
85 Вызывает Source.GatherDebugData(DebugData)
```

<a id="sym-34032"></a>

## FAnimNode_OffsetRootBone::Initialize_AnyThread

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_OffsetRootBone.cpp, строка 88 · function

```
void FAnimNode_OffsetRootBone::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

AST · строки 88–94

```
90 Вызывает Super::Initialize_AnyThread(Context)
91 Записывает в AnimInstanceProxy значение Context.AnimInstanceProxy
92 Вызывает Source.Initialize(Context)
93 Вызывает Reset(Context)
```

<a id="sym-34033"></a>

## FAnimNode_OffsetRootBone::CacheBones_AnyThread

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_OffsetRootBone.cpp, строка 96 · function

```
void FAnimNode_OffsetRootBone::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

AST · строки 96–100

```
98 Вызывает Super::CacheBones_AnyThread(Context)
99 Вызывает Source.CacheBones(Context)
```

<a id="sym-34034"></a>

## FAnimNode_OffsetRootBone::Update_AnyThread

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_OffsetRootBone.cpp, строка 102 · function

```
void FAnimNode_OffsetRootBone::Update_AnyThread(const FAnimationUpdateContext & Context)
```

AST · строки 102–120

```
104 Вызывает Super::Update_AnyThread(Context)
105 Записывает в CachedDeltaTime значение Context.GetDeltaTime()
107 Вызывает GetEvaluateGraphExposedInputs().Execute(Context)
110 Если (GetResetEveryFrame() || (!bIsFirstUpdate && UpdateCounter.HasEverBeenUpdated() && !UpdateCounter.WasSynchronizedCounter(Context.AnimInstanceProxy->GetUpdateCounter())))
113   Вызывает Reset(Context)
115 Вызывает UpdateCounter.SynchronizeWith(Context.AnimInstanceProxy->GetUpdateCounter())
117 Объявляет — UE::Anim::TScopedGraphMessage<UE::AnimationWarping::FRootOffsetProvider> ScopedMessage(Context, FTransform(SimulatedRotation, SimulatedTranslation));
119 Вызывает Source.Update(Context)
```

<a id="sym-34035"></a>

## FAnimNode_OffsetRootBone::Evaluate_AnyThread

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_OffsetRootBone.cpp, строка 122 · function

```
void FAnimNode_OffsetRootBone::Evaluate_AnyThread(FPoseContext & Output)
```

AST · строки 122–525

```
124 Вызывает SCOPE_CYCLE_COUNTER(STAT_OffsetRootBone_Eval)
126 Вызывает Super::Evaluate_AnyThread(Output)
127 Вызывает Source.Evaluate(Output)
129 Ветка препроцессора — #if ENABLE_ANIM_DEBUG
130   Если (CVarAnimNodeOffsetRootBoneEnable.GetValueOnAnyThread() == 0)
132     Завершает вызов без значения
136 Объявляет — bool bGraphDriven = false;
137 Объявляет — const UE::Anim::IAnimRootMotionProvider* RootMotionProvider = UE::Anim::IAnimRootMotionProvider::Get();
139 Если (GetEvaluationMode() == EWarpingEvaluationMode::Graph)
141   Записывает в bGraphDriven значение RootMotionProvider != nullptr
142   Вызывает ensureMsgf(bGraphDriven, TEXT("Graph driven Offset Root Bone expected a valid root motion delta provider interface."))
145 Объявляет — const FCompactPoseBoneIndex TargetBoneIndex(0);
146 Объявляет — const FTransform InputBoneTransform = Output.Pose[TargetBoneIndex];
148 Объявляет — FTransform LastComponentTransform = ComponentTransform;
149 Записывает в ComponentTransform значение AnimInstanceProxy->GetComponentTransform()
155 Объявляет — const float TeleportDistanceThreshold = Output.AnimInstanceProxy->GetSkelMeshComponent()->GetTeleportDistanceThreshold();
156 Если (FVector::Distance(LastComponentTransform.GetLocation(), ComponentTransform.GetLocation()) > TeleportDistanceThreshold)
158   Если (GetResetOnTeleport())
160     Записывает в SimulatedTranslation значение ComponentTransform.GetTranslation()
161     Записывает в SimulatedRotation значение ComponentTransform.GetRotation()
163   Иначе
165     Объявляет — const FTransform OffsetTransform = FTransform(SimulatedRotation, SimulatedTranslation).GetRelativeTransformReverse(LastComponentTransform);
166     Объявляет — const FTransform TeleportedTransform = OffsetTransform * ComponentTransform;
167     Записывает в SimulatedTranslation значение TeleportedTransform.GetLocation()
168     Записывает в SimulatedRotation значение TeleportedTransform.GetRotation()
171   Записывает в LastComponentTransform значение ComponentTransform
174 Объявляет — const EOffsetRootBoneMode CurrentTranslationMode = GetTranslationMode();
175 Объявляет — const EOffsetRootBoneMode CurrentRotationMode = GetRotationMode();
177 Объявляет — bool bShouldConsumeTranslationOffset = UE::Anim::OffsetRootBone::ShouldExtractRootMotion(CurrentTranslationMode);
178 Объявляет — bool bShouldConsumeRotationOffset = UE::Anim::OffsetRootBone::ShouldExtractRootMotion(CurrentRotationMode);
180 Объявляет — FTransform RootMotionTransformDelta = FTransform::Identity;
181 Если (bGraphDriven)
185   Записывает в bGraphDriven значение RootMotionProvider->ExtractRootMotion(Output.CustomAttributes, RootMotionTransformDelta)
187 Иначе
190   Записывает в RootMotionTransformDelta значение FTransform(GetRotationDelta(), GetTranslationDelta())
193 Вызывает RootMotionTransformDelta.NormalizeRotation()
195 Объявляет — float MaxTranslationOffset = GetMaxTranslationError();
197 Объявляет — bool bCollisionDetected = false;
198 Объявляет — FVector CollisionPoint;
199 Объявляет — FVector CollisionNormal;
201 Если (GetCollisionTestingMode() != EOffsetRootBone_CollisionTestingMode::Disabled && MaxTranslationOffset > 0)
203   Объявляет — const FCollisionShape CollisionShape = FCollisionShape::MakeSphere(GetCollisionTestShapeRadius());
205   Объявляет — FVector TraceDirectionCS = FVector(0,1,0);
206   Если (RootMotionTransformDelta.GetTranslation().Length() > 0.1f)
208     Записывает в TraceDirectionCS значение LastNonZeroRootMotionDirection = RootMotionTransformDelta.GetTranslation().GetUnsafeNormal()
210   Иначе
210     Если (LastNonZeroRootMotionDirection.SquaredLength() > UE_SMALL_NUMBER)
212       Записывает в TraceDirectionCS значение LastNonZeroRootMotionDirection
214   Объявляет — const FVector TraceDirectionWS = SimulatedRotation.RotateVector(TraceDirectionCS);
216   Объявляет — const FVector TraceStart = ComponentTransform.GetTranslation() + GetCollisionTestShapeOffset();
217   Объявляет — const FVector TraceEnd = TraceStart + (MaxTranslationOffset * TraceDirectionWS);
219   Объявляет — FCollisionQueryParams QueryParams;
221   Вызывает QueryParams.AddIgnoredActor(AnimInstanceProxy->GetSkelMeshComponent()->GetOwner())
223   Объявляет — const ECollisionChannel CollisionChannel = UEngineTypes::ConvertToCollisionChannel(TraceTypeQuery1);
225   Объявляет — FHitResult HitResult;
226   Объявляет — const bool bHit = AnimInstanceProxy->GetSkelMeshComponent()->GetWorld()->SweepSingleByChannel( HitResult, TraceStart, TraceEnd, FQuat::Identity, CollisionChannel, CollisionShape, QueryParams);
229   Если (bHit && HitResult.Distance < MaxTranslationOffset)
231     Если (GetCollisionTestingMode() == EOffsetRootBone_CollisionTestingMode::ShrinkMaxTranslation)
233       Записывает в MaxTranslationOffset значение HitResult.Distance
236     Записывает в bCollisionDetected значение true
237     Записывает в CollisionPoint значение HitResult.ImpactPoint
238     Записывает в CollisionNormal значение HitResult.ImpactNormal
243 Объявляет — FTransform ConsumedRootMotionDelta;
245 Если (bShouldConsumeTranslationOffset)
248   Вызывает ConsumedRootMotionDelta.SetTranslation(RootMotionTransformDelta.GetTranslation())
250 Если (bShouldConsumeRotationOffset)
253   Вызывает ConsumedRootMotionDelta.SetRotation(RootMotionTransformDelta.GetRotation())
256 Если (UE::Anim::OffsetRootBone::ShouldCounterComponentDelta(CurrentRotationMode))
259   Объявляет — const FQuat ComponentRotationDelta = LastComponentTransform.GetRotation().Inverse() * ComponentTransform.GetRotation();
260   Записывает в SimulatedRotation значение ComponentRotationDelta * SimulatedRotation
262 Если (UE::Anim::OffsetRootBone::ShouldCounterComponentDelta(CurrentTranslationMode))
265   Объявляет — const FVector ComponentTranslationDelta = ComponentTransform.GetLocation() - LastComponentTransform.GetLocation();
266   Обновляет SimulatedTranslation операцией += с ComponentTranslationDelta
269 Если (CurrentTranslationMode == EOffsetRootBoneMode::LockOffsetIncreaseAndConsumeAnimation)
271   Объявляет — FVector DeltaDir = (SimulatedTranslation - ComponentTransform.GetLocation()).GetSafeNormal();
272   Записывает в DeltaDir значение SimulatedRotation.UnrotateVector(DeltaDir).GetSafeNormal()
274   Вызывает ConsumedRootMotionDelta.SetTranslation(DeltaDir * ConsumedRootMotionDelta.GetTranslation().Dot(DeltaDir))
277 Если (CurrentRotationMode == EOffsetRootBoneMode::LockOffsetIncreaseAndConsumeAnimation)
279   Объявляет — FQuat DeltaRot = ComponentTransform.GetRotation() * SimulatedRotation.Inverse();
281   Объявляет — FVector DeltaAxis;
282   Объявляет — float DeltaAngle;
283   Вызывает DeltaRot.ToAxisAndAngle(DeltaAxis, DeltaAngle)
285   Объявляет — float RootMotionAngle = ConsumedRootMotionDelta.GetRotation().GetTwistAngle(DeltaAxis);
286   Если (DeltaAngle >= 0.0f)
288     Записывает в RootMotionAngle значение FMath::Clamp(RootMotionAngle, 0.0f, DeltaAngle)
290   Иначе
292     Записывает в RootMotionAngle значение FMath::Clamp(RootMotionAngle, DeltaAngle, 0.0f)
296   Вызывает ConsumedRootMotionDelta.SetRotation(FQuat(DeltaAxis, RootMotionAngle))
299 Объявляет — FTransform SimulatedTransform(SimulatedRotation, SimulatedTranslation);
301 Записывает в SimulatedTransform значение ConsumedRootMotionDelta * SimulatedTransform
303 Записывает в SimulatedTranslation значение SimulatedTransform.GetLocation()
304 Записывает в SimulatedRotation значение SimulatedTransform.GetRotation()
306 Если (GetOnGround())
308   Записывает в SimulatedTranslation значение FVector::PointPlaneProject(SimulatedTranslation, ComponentTransform.GetLocation(), GetGroundNormal())
311 Объявляет — const FBoneContainer& RequiredBones = Output.Pose.GetBoneContainer();
313 Объявляет — bool bModifyBone = true;
314 Ветка препроцессора — #if ENABLE_ANIM_DEBUG
315   Записывает в bModifyBone значение CVarAnimNodeOffsetRootBoneModifyBone.GetValueOnAnyThread() == 1
318 Если (GetTranslationMode() == EOffsetRootBoneMode::Release || GetTranslationMode() == EOffsetRootBoneMode::Interpolate)
321   Объявляет — FVector TranslationOffset = ComponentTransform.GetLocation() - SimulatedTranslation;
323   Объявляет — const float DampenAlpha = UE::Anim::OffsetRootBone::DamperImplicit(GetTranslationHalflife(), CachedDeltaTime);
324   Объявляет — FVector TranslationOffsetDelta = FMath::Lerp(FVector::ZeroVector, TranslationOffset, DampenAlpha);
326   Если (GetClampToTranslationVelocity())
328     Объявляет — const float RootMotionDelta = RootMotionTransformDelta.GetLocation().Size();
329     Объявляет — const float MaxDelta = GetTranslationSpeedRatio() * RootMotionDelta;
331     Объявляет — const float AdjustmentDelta = TranslationOffsetDelta.Size();
332     Если (AdjustmentDelta > MaxDelta)
334       Записывает в TranslationOffsetDelta значение MaxDelta * TranslationOffsetDelta.GetSafeNormal2D()
338   Если (bCollisionDetected && GetCollisionTestingMode() == EOffsetRootBone_CollisionTestingMode::PlanarCollision)
340     Объявляет — float B = FVector::DotProduct(TranslationOffsetDelta, CollisionNormal);
341     Если (B > UE_KINDA_SMALL_NUMBER)
343       Объявляет — FVector OffsetCollisionPoint = CollisionPoint + CollisionNormal * GetCollisionTestShapeRadius();
344       Объявляет — float CollisionParam = FVector::DotProduct((OffsetCollisionPoint - SimulatedTranslation), CollisionNormal) / B;
345       Если (CollisionParam >=0 && CollisionParam < 1)
347         Объявляет — FVector TranslationToPlane = TranslationOffsetDelta * CollisionParam;
348         Объявляет — FVector TranslationAlongPlane = TranslationOffsetDelta - TranslationToPlane;
349         Записывает в TranslationAlongPlane значение TranslationAlongPlane - FVector::DotProduct(TranslationAlongPlane, CollisionNormal)
351         Записывает в TranslationOffsetDelta значение TranslationToPlane + TranslationAlongPlane
357   Записывает в SimulatedTranslation значение SimulatedTranslation + TranslationOffsetDelta
360 Если (GetRotationMode() == EOffsetRootBoneMode::Release || GetRotationMode() == EOffsetRootBoneMode::Interpolate)
363   Объявляет — FQuat RotationOffset = ComponentTransform.GetRotation() * SimulatedRotation.Inverse();
364   Вызывает RotationOffset.Normalize()
365   Записывает в RotationOffset значение RotationOffset.W < 0.0 ? -RotationOffset : RotationOffset
367   Объявляет — const float DampenAlpha = UE::Anim::OffsetRootBone::DamperImplicit(GetRotationHalfLife(), CachedDeltaTime);
368   Объявляет — FQuat RotationOffsetDelta = FQuat::Slerp(FQuat::Identity, RotationOffset, DampenAlpha);
370   Если (GetClampToRotationVelocity())
372     Объявляет — float RotationMotionAngleDelta;
373     Объявляет — FVector RootMotionRotationAxis;
374     Вызывает RootMotionTransformDelta.GetRotation().ToAxisAndAngle(RootMotionRotationAxis, RotationMotionAngleDelta)
376     Объявляет — float MaxRotationAngle = GetRotationSpeedRatio() * RotationMotionAngleDelta;
378     Объявляет — FVector DeltaAxis;
379     Объявляет — float DeltaAngle;
380     Вызывает RotationOffsetDelta.ToAxisAndAngle(DeltaAxis, DeltaAngle)
382     Если (DeltaAngle > MaxRotationAngle)
384       Записывает в RotationOffsetDelta значение FQuat(DeltaAxis, MaxRotationAngle)
388   Записывает в SimulatedRotation значение RotationOffsetDelta * SimulatedRotation
391 Если (MaxTranslationOffset >= 0.0f)
393   Объявляет — FVector TranslationOffset = ComponentTransform.GetLocation() - SimulatedTranslation;
394   Объявляет — const float TranslationOffsetSize = TranslationOffset.Size();
395   Если (TranslationOffsetSize > MaxTranslationOffset)
397     Записывает в TranslationOffset значение TranslationOffset.GetClampedToMaxSize(MaxTranslationOffset)
398     Записывает в SimulatedTranslation значение ComponentTransform.GetLocation() - TranslationOffset
402 Объявляет — const float MaxAngleRadians = FMath::DegreesToRadians(GetMaxRotationError());
403 Если (GetMaxRotationError() >= 0.0f)
405   Объявляет — FQuat RotationOffset = ComponentTransform.GetRotation().Inverse() * SimulatedRotation;
406   Вызывает RotationOffset.Normalize()
407   Записывает в RotationOffset значение RotationOffset.W < 0.0 ? -RotationOffset : RotationOffset
409   Объявляет — FVector OffsetAxis;
410   Объявляет — float OffsetAngle;
411   Вызывает RotationOffset.ToAxisAndAngle(OffsetAxis, OffsetAngle)
413   Если (FMath::Abs(OffsetAngle) > MaxAngleRadians)
415     Записывает в RotationOffset значение FQuat(OffsetAxis, MaxAngleRadians)
416     Записывает в SimulatedRotation значение RotationOffset * ComponentTransform.GetRotation()
417     Вызывает SimulatedRotation.Normalize()
422 Вызывает SimulatedTransform.SetLocation(SimulatedTranslation)
423 Вызывает SimulatedTransform.SetRotation(SimulatedRotation)
426 Объявляет — FTransform TargetBoneTransform = InputBoneTransform;
428 Вызывает TargetBoneTransform.Accumulate(SimulatedTransform * ComponentTransform.Inverse())
431 Вызывает TargetBoneTransform.SetScale3D(InputBoneTransform.GetScale3D())
433 Вызывает TargetBoneTransform.NormalizeRotation()
435 Записывает в Output.Pose[TargetBoneIndex] значение TargetBoneTransform
437 Ветка препроцессора — #if ENABLE_VISUAL_LOG
438   Если (FVisualLogger::IsRecording())
440     Объявляет — static const TCHAR* LogName = TEXT("OffsetRootBone");
441     Объявляет — const float InnerCircleRadius = 40.0f;
442     Объявляет — const uint16 CircleThickness = 2;
443     Объявляет — const FVector CircleOffset(0,0,1);
445     Объявляет — const FTransform TargetBoneInitialTransformWorld = InputBoneTransform * ComponentTransform;
446     Объявляет — const FTransform TargetBoneTransformWorld = TargetBoneTransform * ComponentTransform;
447     Объявляет — UObject* LogOwner = AnimInstanceProxy->GetAnimInstanceObject();
449     Если (MaxTranslationOffset >= 0.0f)
451       Объявляет — const float OuterCircleRadius = MaxTranslationOffset + InnerCircleRadius;
452       Вызывает UE_VLOG_CIRCLE_THICK(AnimInstanceProxy->GetAnimInstanceObject(), TEXT("OffsetRootBone"), Display, ComponentTransform.GetLocation() + CircleOffset, FVector::UpVector, OuterCircleRadius, FColor::Red, CircleThickness, TEXT(""))
454       Если (bCollisionDetected)
456         Вызывает UE_VLOG_CIRCLE_THICK(LogOwner, LogName, Display, CollisionPoint, CollisionNormal, GetCollisionTestShapeRadius(), FColor::Red, CircleThickness, TEXT(""))
460     Вызывает UE_VLOG_CIRCLE_THICK(LogOwner, LogName, Display, ComponentTransform.GetLocation() + CircleOffset, FVector::UpVector, InnerCircleRadius, FColor::Blue, CircleThickness, TEXT(""))
461     Вызывает UE_VLOG_ARROW(LogOwner, LogName, Display, ComponentTransform.GetLocation() + CircleOffset, ComponentTransform.GetLocation() + InnerCircleRadius * ComponentTransform.GetRotation().GetRightVector() + CircleOffset, FColor::Blue, TEXT(""))
466     Вызывает UE_VLOG_CIRCLE_THICK(LogOwner, LogName, Display, TargetBoneTransformWorld.GetLocation() + CircleOffset, FVector::UpVector, InnerCircleRadius, FColor::Green, CircleThickness, TEXT(""))
467     Вызывает UE_VLOG_ARROW(LogOwner, LogName, Display, TargetBoneTransformWorld.GetLocation() + CircleOffset, TargetBoneTransformWorld.GetLocation() + InnerCircleRadius * TargetBoneTransformWorld.GetRotation().GetRightVector() + CircleOffset, FColor::Green, TEXT(""))
474 Ветка препроцессора — #if ENABLE_ANIM_DEBUG
475   Объявляет — bool bDebugging = CVarAnimNodeOffsetRootBoneDebug.GetValueOnAnyThread() == 1;
476   Если (bDebugging)
478     Объявляет — const float InnerCircleRadius = 40.0f;
479     Объявляет — const float CircleThickness = 1.5f;
480     Объявляет — const float ConeThickness = 0.3f;
482     Объявляет — const FTransform TargetBoneInitialTransformWorld = InputBoneTransform * ComponentTransform;
483     Объявляет — const FTransform TargetBoneTransformWorld = TargetBoneTransform * ComponentTransform;
485     Если (MaxTranslationOffset >= 0.0f)
487       Объявляет — const float OuterCircleRadius = MaxTranslationOffset + InnerCircleRadius;
488       Вызывает AnimInstanceProxy->AnimDrawDebugCircle(ComponentTransform.GetLocation(), OuterCircleRadius, 36, FColor::Red, FVector::UpVector, false, -1.0f, SDPG_World, CircleThickness)
492     Вызывает AnimInstanceProxy->AnimDrawDebugCircle(ComponentTransform.GetLocation(), InnerCircleRadius, 36, FColor::Blue, FVector::UpVector, false, -1.0f, SDPG_World, CircleThickness)
495     Вызывает AnimInstanceProxy->AnimDrawDebugCircle(TargetBoneTransformWorld.GetLocation(), InnerCircleRadius, 36, FColor::Green, FVector::UpVector, false, -1.0f, SDPG_World, CircleThickness)
498     Объявляет — const int32 ConeSegments = FMath::RoundUpToPowerOfTwo((GetMaxRotationError() / 180.0f) * 12 );
499     Объявляет — const FVector ArcDirection = ComponentTransform.GetRotation().GetRightVector();
500     Вызывает AnimInstanceProxy->AnimDrawDebugCone(TargetBoneTransformWorld.GetLocation(), 0.9f * InnerCircleRadius, ArcDirection, MaxAngleRadians, 0.0f, ConeSegments, FColor::Red, false, -1.0f, SDPG_World, ConeThickness)
503     Вызывает AnimInstanceProxy->AnimDrawDebugDirectionalArrow( TargetBoneTransformWorld.GetLocation() + InnerCircleRadius * TargetBoneInitialTransformWorld.GetRotation().GetRightVector(), TargetBoneTransformWorld.GetLocation() + 1.5f * InnerCircleRadius * TargetBoneInitialTransformWorld.GetRotation().GetRightVector(), 40.f, FColor::Red, false, 0.f, CircleThickness)
508     Вызывает AnimInstanceProxy->AnimDrawDebugDirectionalArrow( TargetBoneTransformWorld.GetLocation() + InnerCircleRadius * TargetBoneTransformWorld.GetRotation().GetRightVector(), TargetBoneTransformWorld.GetLocation() + 1.3f * InnerCircleRadius * TargetBoneTransformWorld.GetRotation().GetRightVector(), 40.f, FColor::Blue, false, 0.f, CircleThickness)
516 Если (bGraphDriven && bModifyBone)
518   Объявляет — const FTransform RemainingRootMotionDelta = ConsumedRootMotionDelta * RootMotionTransformDelta.Inverse();
519   Объявляет — FTransform TargetRootMotionTransformDelta(RemainingRootMotionDelta.GetRotation(), RemainingRootMotionDelta.GetTranslation(), RootMotionTransformDelta.GetScale3D());
520   Объявляет — const bool bRootMotionOverridden = RootMotionProvider->OverrideRootMotion(RootMotionTransformDelta, Output.CustomAttributes);
521   Вызывает ensure(bRootMotionOverridden)
524 Записывает в bIsFirstUpdate значение false
```

<a id="sym-34036"></a>

## FAnimNode_OffsetRootBone::GetEvaluationMode

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_OffsetRootBone.cpp, строка 527 · function

```
EWarpingEvaluationMode FAnimNode_OffsetRootBone::GetEvaluationMode() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами EWarpingEvaluationMode, EvaluationMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 527–530

```
529 Возвращает GET_ANIM_NODE_DATA(EWarpingEvaluationMode, EvaluationMode)
```

<a id="sym-34037"></a>

## FAnimNode_OffsetRootBone::GetResetEveryFrame

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_OffsetRootBone.cpp, строка 532 · function

```
bool FAnimNode_OffsetRootBone::GetResetEveryFrame() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами bool, bResetEveryFrame. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST с фрагментами · строки 532–535

```
534 Возвращает GET_ANIM_NODE_DATA(bool, bResetEveryFrame)
```

<a id="sym-34038"></a>

## FAnimNode_OffsetRootBone::GetOnGround

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_OffsetRootBone.cpp, строка 537 · function

```
bool FAnimNode_OffsetRootBone::GetOnGround() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами bool, bOnGround. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST с фрагментами · строки 537–540

```
539 Возвращает GET_ANIM_NODE_DATA(bool, bOnGround)
```

<a id="sym-34039"></a>

## FAnimNode_OffsetRootBone::GetGroundNormal

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_OffsetRootBone.cpp, строка 542 · function

```
const FVector & FAnimNode_OffsetRootBone::GetGroundNormal() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами FVector, GroundNormal. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 542–545

```
544 Возвращает GET_ANIM_NODE_DATA(FVector, GroundNormal)
```

<a id="sym-34040"></a>

## FAnimNode_OffsetRootBone::GetTranslationDelta

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_OffsetRootBone.cpp, строка 547 · function

```
const FVector & FAnimNode_OffsetRootBone::GetTranslationDelta() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами FVector, TranslationDelta. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 547–550

```
549 Возвращает GET_ANIM_NODE_DATA(FVector, TranslationDelta)
```

<a id="sym-34041"></a>

## FAnimNode_OffsetRootBone::GetRotationDelta

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_OffsetRootBone.cpp, строка 552 · function

```
const FRotator & FAnimNode_OffsetRootBone::GetRotationDelta() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами FRotator, RotationDelta. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 552–555

```
554 Возвращает GET_ANIM_NODE_DATA(FRotator, RotationDelta)
```

<a id="sym-34042"></a>

## FAnimNode_OffsetRootBone::GetTranslationMode

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_OffsetRootBone.cpp, строка 557 · function

```
EOffsetRootBoneMode FAnimNode_OffsetRootBone::GetTranslationMode() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами EOffsetRootBoneMode, TranslationMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 557–560

```
559 Возвращает GET_ANIM_NODE_DATA(EOffsetRootBoneMode, TranslationMode)
```

<a id="sym-34043"></a>

## FAnimNode_OffsetRootBone::GetRotationMode

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_OffsetRootBone.cpp, строка 562 · function

```
EOffsetRootBoneMode FAnimNode_OffsetRootBone::GetRotationMode() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами EOffsetRootBoneMode, RotationMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 562–565

```
564 Возвращает GET_ANIM_NODE_DATA(EOffsetRootBoneMode, RotationMode)
```

<a id="sym-34044"></a>

## FAnimNode_OffsetRootBone::GetTranslationHalflife

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_OffsetRootBone.cpp, строка 567 · function

```
float FAnimNode_OffsetRootBone::GetTranslationHalflife() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами float, TranslationHalflife. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST с фрагментами · строки 567–570

```
569 Возвращает GET_ANIM_NODE_DATA(float, TranslationHalflife)
```

<a id="sym-34045"></a>

## FAnimNode_OffsetRootBone::GetRotationHalfLife

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_OffsetRootBone.cpp, строка 572 · function

```
float FAnimNode_OffsetRootBone::GetRotationHalfLife() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами float, RotationHalfLife. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST с фрагментами · строки 572–575

```
574 Возвращает GET_ANIM_NODE_DATA(float, RotationHalfLife)
```

<a id="sym-34046"></a>

## FAnimNode_OffsetRootBone::GetMaxTranslationError

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_OffsetRootBone.cpp, строка 577 · function

```
float FAnimNode_OffsetRootBone::GetMaxTranslationError() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами float, MaxTranslationError. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST с фрагментами · строки 577–580

```
579 Возвращает GET_ANIM_NODE_DATA(float, MaxTranslationError)
```

<a id="sym-34047"></a>

## FAnimNode_OffsetRootBone::GetMaxRotationError

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_OffsetRootBone.cpp, строка 582 · function

```
float FAnimNode_OffsetRootBone::GetMaxRotationError() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами float, MaxRotationError. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST с фрагментами · строки 582–585

```
584 Возвращает GET_ANIM_NODE_DATA(float, MaxRotationError)
```

<a id="sym-34048"></a>

## FAnimNode_OffsetRootBone::GetClampToTranslationVelocity

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_OffsetRootBone.cpp, строка 587 · function

```
bool FAnimNode_OffsetRootBone::GetClampToTranslationVelocity() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами bool, bClampToTranslationVelocity. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST с фрагментами · строки 587–590

```
589 Возвращает GET_ANIM_NODE_DATA(bool, bClampToTranslationVelocity)
```

<a id="sym-34049"></a>

## FAnimNode_OffsetRootBone::GetClampToRotationVelocity

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_OffsetRootBone.cpp, строка 592 · function

```
bool FAnimNode_OffsetRootBone::GetClampToRotationVelocity() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами bool, bClampToRotationVelocity. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST с фрагментами · строки 592–595

```
594 Возвращает GET_ANIM_NODE_DATA(bool, bClampToRotationVelocity)
```

<a id="sym-34050"></a>

## FAnimNode_OffsetRootBone::GetTranslationSpeedRatio

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_OffsetRootBone.cpp, строка 597 · function

```
float FAnimNode_OffsetRootBone::GetTranslationSpeedRatio() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами float, TranslationSpeedRatio. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST с фрагментами · строки 597–600

```
599 Возвращает GET_ANIM_NODE_DATA(float, TranslationSpeedRatio)
```

<a id="sym-34051"></a>

## FAnimNode_OffsetRootBone::GetRotationSpeedRatio

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_OffsetRootBone.cpp, строка 602 · function

```
float FAnimNode_OffsetRootBone::GetRotationSpeedRatio() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами float, RotationSpeedRatio. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST с фрагментами · строки 602–605

```
604 Возвращает GET_ANIM_NODE_DATA(float, RotationSpeedRatio)
```

<a id="sym-34052"></a>

## FAnimNode_OffsetRootBone::GetCollisionTestingMode

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_OffsetRootBone.cpp, строка 607 · function

```
EOffsetRootBone_CollisionTestingMode FAnimNode_OffsetRootBone::GetCollisionTestingMode() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами EOffsetRootBone_CollisionTestingMode, CollisionTestingMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 607–610

```
609 Возвращает GET_ANIM_NODE_DATA(EOffsetRootBone_CollisionTestingMode, CollisionTestingMode)
```

<a id="sym-34053"></a>

## FAnimNode_OffsetRootBone::GetCollisionTestShapeRadius

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_OffsetRootBone.cpp, строка 612 · function

```
float FAnimNode_OffsetRootBone::GetCollisionTestShapeRadius() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами float, CollisionTestShapeRadius. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST с фрагментами · строки 612–615

```
614 Возвращает GET_ANIM_NODE_DATA(float, CollisionTestShapeRadius)
```

<a id="sym-34054"></a>

## FAnimNode_OffsetRootBone::GetCollisionTestShapeOffset

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_OffsetRootBone.cpp, строка 617 · function

```
const FVector & FAnimNode_OffsetRootBone::GetCollisionTestShapeOffset() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами FVector, CollisionTestShapeOffset. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 617–620

```
619 Возвращает GET_ANIM_NODE_DATA(FVector, CollisionTestShapeOffset)
```

<a id="sym-34055"></a>

## FAnimNode_OffsetRootBone::GetResetOnTeleport

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_OffsetRootBone.cpp, строка 622 · function

```
bool FAnimNode_OffsetRootBone::GetResetOnTeleport() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами bool, bResetOnTeleport. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST с фрагментами · строки 622–625

```
624 Возвращает GET_ANIM_NODE_DATA(bool, bResetOnTeleport)
```

<a id="sym-34056"></a>

## FAnimNode_OffsetRootBone::Reset

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_OffsetRootBone.cpp, строка 627 · function

```
void FAnimNode_OffsetRootBone::Reset(const FAnimationBaseContext & Context)
```

AST · строки 627–633

```
629 Записывает в ComponentTransform значение Context.AnimInstanceProxy->GetComponentTransform()
630 Записывает в SimulatedTranslation значение ComponentTransform.GetLocation()
631 Записывает в SimulatedRotation значение ComponentTransform.GetRotation()
632 Записывает в bIsFirstUpdate значение true
```

<a id="sym-34057"></a>

## UE::Anim::GetAxisVector

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_OrientationWarping.cpp, строка 37 · function

```
FVector UE::Anim::GetAxisVector(const EAxis::Type & InAxis)
```

AST · строки 37–48

```
39 Выбор ветви — switch (InAxis)
41   Ветка EAxis::X
42     Возвращает FVector::ForwardVector
43   Ветка EAxis::Y
44     Возвращает FVector::RightVector
45   Ветка default
46     Возвращает FVector::UpVector
47 Операция — ;
```

<a id="sym-34058"></a>

## UE::Anim::IsInvalidWarpingAngleDegrees

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_OrientationWarping.cpp, строка 50 · function

```
bool UE::Anim::IsInvalidWarpingAngleDegrees(float Angle,float Tolerance)
```

AST · строки 50–54

```
52 Записывает в Angle значение FRotator::NormalizeAxis(Angle)
53 Возвращает FMath::IsNearlyZero(Angle, Tolerance) || FMath::IsNearlyEqual(FMath::Abs(Angle), 180.f, Tolerance)
```

<a id="sym-34059"></a>

## UE::Anim::SignedAngleRadBetweenNormals

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_OrientationWarping.cpp, строка 56 · function

```
float UE::Anim::SignedAngleRadBetweenNormals(const FVector & From,const FVector & To,const FVector & Axis)
```

AST · строки 56–63

```
58 Объявляет — const float FromDotTo = FVector::DotProduct(From, To);
59 Объявляет — const float Angle = FMath::Acos(FromDotTo);
60 Объявляет — const FVector Cross = FVector::CrossProduct(From, To);
61 Объявляет — const float Dot = FVector::DotProduct(Cross, Axis);
62 Возвращает Dot >= 0 ? Angle : -Angle
```

<a id="sym-34060"></a>

## FAnimNode_OrientationWarping::GatherDebugData

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_OrientationWarping.cpp, строка 66 · function

```
void FAnimNode_OrientationWarping::GatherDebugData(FNodeDebugData & DebugData)
```

AST с фрагментами · строки 66–102

```
68 Объявляет — FString DebugLine = DebugData.GetNodeName(this);
69 Ветка препроцессора — #if ENABLE_ANIM_DEBUG
70   Если (AnimNodeOrientationWarpingVerbose == 1)
72     Если (Mode == EWarpingEvaluationMode::Manual)
74       Обновляет DebugLine операцией += с TEXT("\n - Evaluation Mode: (Manual)")
75       Обновляет DebugLine операцией += с FString::Printf(TEXT("\n - Orientation Angle: (%.3fd)"), FMath::RadiansToDegrees(ActualOrientationAngleRad))
77     Иначе
79       Обновляет DebugLine операцией += с TEXT("\n - Evaluation Mode: (Graph)")
80       Обновляет DebugLine операцией += с FString::Printf(TEXT("\n - Orientation Angle: (%.3fd)"), FMath::RadiansToDegrees(ActualOrientationAngleRad))
82       Обновляет DebugLine операцией += с FString::Printf(TEXT("\n - Locomotion Angle: (%.3fd)"), LocomotionAngle)
83       Обновляет DebugLine операцией += с FString::Printf(TEXT("\n - Locomotion Delta Angle Threshold: (%.3fd)"), LocomotionAngleDeltaThreshold)
84       Ветка препроцессора — #if WITH_EDITORONLY_DATA
85         Обновляет DebugLine операцией += с FString::Printf(TEXT("\n - Root Motion Delta Attribute Found: %s)"), (bFoundRootMotionAttribute) ? TEXT("true") : TEXT("false"))
88     Если (const UEnum* TypeEnum = FindObject<UEnum>(nullptr, TEXT("/Script/CoreUObject.EAxis")))
90       Обновляет DebugLine операцией += с FString::Printf(TEXT("\n - Rotation Axis: (%s)"), *(TypeEnum->GetNameStringByIndex(static_cast<int32>(RotationAxis))))
92     Обновляет DebugLine операцией += с FString::Printf(TEXT("\n - Rotation Interpolation Speed: (%.3fd)"), RotationInterpSpeed)
94   Фрагмент с неоднозначным синтаксисом — else
97 Объявляет — const float ActualOrientationAngleDegrees = FMath::RadiansToDegrees(ActualOrientationAngleRad);
98 Обновляет DebugLine операцией += с FString::Printf(TEXT("(Orientation Angle: %.3fd)"), ActualOrientationAngleDegrees)
100 Вызывает DebugData.AddDebugItem(DebugLine)
101 Вызывает ComponentPose.GatherDebugData(DebugData)
```

<a id="sym-34061"></a>

## FAnimNode_OrientationWarping::Initialize_AnyThread

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_OrientationWarping.cpp, строка 104 · function

```
void FAnimNode_OrientationWarping::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

AST · строки 104–109

```
106 Вызывает FAnimNode_SkeletalControlBase::Initialize_AnyThread(Context)
108 Вызывает Reset(Context)
```

<a id="sym-34062"></a>

## FAnimNode_OrientationWarping::UpdateInternal

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_OrientationWarping.cpp, строка 111 · function

```
void FAnimNode_OrientationWarping::UpdateInternal(const FAnimationUpdateContext & Context)
```

AST · строки 111–142

```
113 Вызывает FAnimNode_SkeletalControlBase::UpdateInternal(Context)
116 Если (!bIsFirstUpdate && UpdateCounter.HasEverBeenUpdated() && !UpdateCounter.WasSynchronizedCounter(Context.AnimInstanceProxy->GetUpdateCounter()))
118   Вызывает Reset(Context)
120 Вызывает UpdateCounter.SynchronizeWith(Context.AnimInstanceProxy->GetUpdateCounter())
121 Записывает в BlendWeight значение Context.GetFinalBlendWeight()
123 Ветка препроцессора — #if ENABLE_ANIM_DEBUG || ENABLE_VISUAL_LOG
124   Объявляет — UE::Anim::FAnimBlendDebugScope* BlendDebugMessage = Context.GetMessage<UE::Anim::FAnimBlendDebugScope>();
125   Если (BlendDebugMessage)
127     Записывает в DebugColor значение BlendDebugMessage->DebugColor
131 Если (WarpingSpace == EOrientationWarpingSpace::RootBoneTransform)
133   Если (UE::AnimationWarping::FRootOffsetProvider* RootOffsetProvider = Context.GetMessage<UE::AnimationWarping::FRootOffsetProvider>())
135     Записывает в WarpingSpaceTransform значение RootOffsetProvider->GetRootTransform()
137   Иначе
139     Записывает в WarpingSpaceTransform значение Context.AnimInstanceProxy->GetComponentTransform()
```

<a id="sym-34063"></a>

## FAnimNode_OrientationWarping::EvaluateSkeletalControl_AnyThread

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_OrientationWarping.cpp, строка 144 · function

```
void FAnimNode_OrientationWarping::EvaluateSkeletalControl_AnyThread(FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

AST · строки 144–676

```
146 Вызывает SCOPE_CYCLE_COUNTER(STAT_OrientationWarping_Eval)
147 Вызывает check(OutBoneTransforms.Num() == 0)
149 Объявляет — float TargetOrientationAngleRad;
151 Объявляет — const float DeltaSeconds = Output.AnimInstanceProxy->GetDeltaSeconds();
152 Объявляет — const float MaxAngleCorrectionRad = FMath::DegreesToRadians(MaxCorrectionDegrees);
153 Объявляет — const FVector RotationAxisVector = UE::Anim::GetAxisVector(RotationAxis);
154 Объявляет — FVector LocomotionForward = FVector::ZeroVector;
156 Объявляет — bool bGraphDrivenWarping = false;
157 Объявляет — const UE::Anim::IAnimRootMotionProvider* RootMotionProvider = UE::Anim::IAnimRootMotionProvider::Get();
159 Если (Mode == EWarpingEvaluationMode::Graph)
161   Записывает в bGraphDrivenWarping значение !!RootMotionProvider
162   Если (!bGraphDrivenWarping)
164     Вызывает UE_LOGF(LogAnimation, Error, "FAnimNode_OrientationWarping, Graph-driven mode expected a valid root motion delta provider interface")
165     Завершает вызов без значения
169 Ветка препроцессора — #if WITH_EDITORONLY_DATA
170   Записывает в bFoundRootMotionAttribute значение false
173 Ветка препроцессора — #if ENABLE_ANIM_DEBUG || ANIM_TRACE_ENABLED
174   Объявляет — FTransform RootMotionTransformDelta = FTransform::Identity;
175   Объявляет — float RootMotionDeltaAngleRad = 0.0;
176   Объявляет — const float PreviousOrientationAngleRad = ActualOrientationAngleRad;
179 Ветка препроцессора — #if ENABLE_ANIM_DEBUG || ENABLE_VISUAL_LOG
180   Если (DeltaSeconds > 0)
182     Записывает в bUsedFutureRootMotion значение false
200 Если (WarpingSpace == EOrientationWarpingSpace::ComponentTransform)
202   Записывает в WarpingSpaceTransform значение Output.AnimInstanceProxy->GetComponentTransform()
205 Если (bGraphDrivenWarping)
207   Ветка препроцессора — #if !ENABLE_ANIM_DEBUG && !ANIM_TRACE_ENABLED
208     Объявляет — FTransform RootMotionTransformDelta = FTransform::Identity;
211   Записывает в bGraphDrivenWarping значение RootMotionProvider->ExtractRootMotion(Output.CustomAttributes, RootMotionTransformDelta)
214   Если (bGraphDrivenWarping)
216     Ветка препроцессора — #if WITH_EDITORONLY_DATA
218       Записывает в bFoundRootMotionAttribute значение true
230     Если (LocomotionDirection.SquaredLength() > UE_SMALL_NUMBER)
233       Записывает в LocomotionForward значение WarpingSpaceTransform.InverseTransformVector(LocomotionDirection)
234       Вызывает LocomotionForward.Normalize()
236     Иначе
238       Записывает в LocomotionAngle значение FRotator::NormalizeAxis(LocomotionAngle)
240       Объявляет — const float LocomotionAngleRadians = FMath::DegreesToRadians(LocomotionAngle);
241       Объявляет — const FQuat LocomotionRotation = FQuat(RotationAxisVector, LocomotionAngleRadians);
242       Объявляет — const FTransform SkeletalMeshRelativeTransform = Output.AnimInstanceProxy->GetComponentRelativeTransform();
243       Объявляет — const FQuat SkeletalMeshRelativeRotation = SkeletalMeshRelativeTransform.GetRotation();
244       Записывает в LocomotionForward значение SkeletalMeshRelativeRotation.UnrotateVector(LocomotionRotation.GetForwardVector()).GetSafeNormal()
248     Записывает в LocomotionForward значение (LocomotionForward - RotationAxisVector.Dot(LocomotionForward) * RotationAxisVector).GetSafeNormal()
251     Если (bUseManualRootMotionVelocity)
253       Вызывает RootMotionTransformDelta.SetTranslation(ManualRootMotionVelocity * DeltaSeconds)
256     Объявляет — FVector RootMotionDeltaTranslation = RootMotionTransformDelta.GetTranslation();
257     Объявляет — const FQuat PreviousRootMotionDeltaRotation = RootMotionDeltaRotation;
258     Записывает в RootMotionDeltaRotation значение RootMotionTransformDelta.GetRotation()
261     Записывает в RootMotionDeltaTranslation значение RootMotionDeltaTranslation - RotationAxisVector.Dot(RootMotionDeltaTranslation) * RotationAxisVector
264     Объявляет — FVector PredictedRootMotionDeltaTranslation = RootMotionDeltaTranslation;
265     Если (TargetTime > 0 && CurrentAnimAsset)
267       Если (UAnimSequenceBase* AnimSequence = Cast<UAnimSequenceBase>(CurrentAnimAsset))
269         Объявляет — const FAnimExtractContext Context(static_cast<double>(CurrentAnimAssetTime), true, FDeltaTimeRecord(TargetTime), false);
270         Объявляет — FTransform PredictedRootMotionTransform = AnimSequence->ExtractRootMotion(Context);
271         Записывает в PredictedRootMotionDeltaTranslation значение PredictedRootMotionTransform.GetTranslation()
272         Записывает в PredictedRootMotionDeltaTranslation значение PredictedRootMotionDeltaTranslation - RotationAxisVector.Dot(PredictedRootMotionDeltaTranslation) * RotationAxisVector
276     Объявляет — const float RootMotionDeltaSpeed = RootMotionDeltaTranslation.Size() / DeltaSeconds;
277     Если (RootMotionDeltaSpeed < MinRootMotionSpeedThreshold)
280       Записывает в TargetOrientationAngleRad значение 0.0f
282     Иначе
284       Объявляет — const FVector PreviousRootMotionDeltaDirection = RootMotionDeltaDirection;
286       Записывает в RootMotionDeltaDirection значение RootMotionDeltaTranslation.GetSafeNormal(UE_SMALL_NUMBER, PreviousRootMotionDeltaDirection)
287       Записывает в TargetOrientationAngleRad значение UE::Anim::SignedAngleRadBetweenNormals(RootMotionDeltaDirection, LocomotionForward, RotationAxisVector)
293       Если (LocomotionAngleDeltaThreshold > 0.f)
295         Если (FMath::Abs(FMath::RadiansToDegrees(TargetOrientationAngleRad)) > LocomotionAngleDeltaThreshold)
297           Записывает в TargetOrientationAngleRad значение FMath::UnwindRadians(TargetOrientationAngleRad + FMath::DegreesToRadians(180.0f))
298           Записывает в RootMotionDeltaDirection значение -RootMotionDeltaDirection
303       Если (TargetTime > 0 && CurrentAnimAsset && !PredictedRootMotionDeltaTranslation.IsNearlyZero(UE_SMALL_NUMBER))
305         Вызывает PredictedRootMotionDeltaTranslation.Normalize()
306         Объявляет — float PredictedOrientationErrorAngleRad = UE::Anim::SignedAngleRadBetweenNormals(PredictedRootMotionDeltaTranslation, LocomotionForward, RotationAxisVector);
309         Если (FMath::Abs(PredictedOrientationErrorAngleRad) + UE_KINDA_SMALL_NUMBER < FMath::Abs(TargetOrientationAngleRad))
314           Ветка препроцессора — #if ENABLE_ANIM_DEBUG || ENABLE_VISUAL_LOG
315             Записывает в FutureRootMotionDeltaDirection значение PredictedRootMotionDeltaTranslation
316             Записывает в bUsedFutureRootMotion значение true
318           Записывает в TargetOrientationAngleRad значение PredictedOrientationErrorAngleRad
323       Если (bCounterCompenstateInterpolationByRootMotion && !PreviousRootMotionDeltaDirection.IsNearlyZero(UE_SMALL_NUMBER))
325         Ветка препроцессора — #if !ENABLE_ANIM_DEBUG && !ANIM_TRACE_ENABLED
326           Объявляет — float RootMotionDeltaAngleRad;
332         Записывает в RootMotionDeltaAngleRad значение UE::Anim::SignedAngleRadBetweenNormals(RootMotionDeltaDirection, PreviousRootMotionDeltaRotation.UnrotateVector(PreviousRootMotionDeltaDirection), RotationAxisVector)
336         Объявляет — const float MaxRootMotionDeltaToCompensateRad = FMath::DegreesToRadians(MaxRootMotionDeltaToCompensateDegrees);
337         Если (FMath::Abs(RootMotionDeltaAngleRad) < MaxRootMotionDeltaToCompensateRad)
339           Обновляет CounterCompensateTargetAngleRad операцией += с RootMotionDeltaAngleRad
340           Объявляет — float CounterCompensateAngle = FMath::FInterpTo(0, CounterCompensateTargetAngleRad, DeltaSeconds, CounterCompensateInterpSpeed);
341           Записывает в ActualOrientationAngleRad значение FMath::UnwindRadians(ActualOrientationAngleRad + CounterCompensateAngle)
342           Обновляет CounterCompensateTargetAngleRad операцией -= с CounterCompensateAngle
347       Объявляет — const FVector WarpedRootMotionTranslationDelta = FQuat(RotationAxisVector, TargetOrientationAngleRad).RotateVector(RootMotionDeltaTranslation);
348       Вызывает RootMotionTransformDelta.SetTranslation(WarpedRootMotionTranslationDelta)
352     Объявляет — const bool bRootMotionOverridden = RootMotionProvider->OverrideRootMotion(RootMotionTransformDelta, Output.CustomAttributes);
353     Если (!bRootMotionOverridden)
355       Вызывает UE_LOGF(LogAnimation, Error, "FAnimNode_OrientationWarping, Graph-driven mode expected a root motion delta to be present in the attribute stream prior to warping/overriding it")
356       Завершает вызов без значения
359   Иначе
362     Завершает вызов без значения
365 Иначе
368   Записывает в TargetOrientationAngleRad значение FRotator::NormalizeAxis(OrientationAngle)
369   Записывает в TargetOrientationAngleRad значение FMath::DegreesToRadians(TargetOrientationAngleRad)
375 Если ((RotationInterpSpeed > 0.f) && !bIsFirstUpdate)
377   Объявляет — const float SmoothOrientationAngleRad = FMath::FInterpTo(ActualOrientationAngleRad, TargetOrientationAngleRad, DeltaSeconds, RotationInterpSpeed);
380   Записывает в ActualOrientationAngleRad значение FMath::Clamp(SmoothOrientationAngleRad, ActualOrientationAngleRad - MaxAngleCorrectionRad, ActualOrientationAngleRad + MaxAngleCorrectionRad)
382 Иначе
384   Записывает в ActualOrientationAngleRad значение TargetOrientationAngleRad
387 Записывает в ActualOrientationAngleRad значение FMath::Clamp(ActualOrientationAngleRad, -MaxAngleCorrectionRad, MaxAngleCorrectionRad)
389 Обновляет ActualOrientationAngleRad операцией *= с ActualAlpha
391 Если (bScaleByGlobalBlendWeight)
393   Обновляет ActualOrientationAngleRad операцией *= с BlendWeight
396 Ветка препроцессора — #if ENABLE_ANIM_DEBUG
397   Объявляет — bool bDebugging = false;
398   Ветка препроцессора — #if WITH_EDITORONLY_DATA
399     Записывает в bDebugging значение bDebugging || bEnableDebugDraw
400     Ветка препроцессора — #else
401       Объявляет — constexpr float DebugDrawScale = 1.f;
403   Объявляет — const int32 DebugIndex = AnimNodeOrientationWarpingDebug;
404   Записывает в bDebugging значение bDebugging || (DebugIndex > 0)
406   Если (bDebugging)
408     Объявляет — const FTransform ComponentTransform = Output.AnimInstanceProxy->GetComponentTransform();
409     Объявляет — const FVector ActorForwardDirection = Output.AnimInstanceProxy->GetActorTransform().GetRotation().GetForwardVector();
410     Объявляет — FVector DebugArrowOffset = FVector::ZAxisVector * DebugDrawScale;
411     Объявляет — uint8 DebugAlpha = AnimNodeOrientationWarpingDebugTransparency ? 255 * BlendWeight : 255;
415     Объявляет — const FVector ForwardDirection = bGraphDrivenWarping ? ComponentTransform.GetRotation().RotateVector(LocomotionForward) : ActorForwardDirection;
419     Вызывает Output.AnimInstanceProxy->AnimDrawDebugCircle( ComponentTransform.GetLocation() + DebugArrowOffset + ForwardDirection * 100.f * DebugDrawScale, 4.f * DebugDrawScale, 8, DebugColor.WithAlpha(DebugAlpha), FVector::UpVector, false, 0.f, SDPG_World, 1.f)
422     Вызывает Output.AnimInstanceProxy->AnimDrawDebugDirectionalArrow( ComponentTransform.GetLocation() + DebugArrowOffset, ComponentTransform.GetLocation() + DebugArrowOffset + ForwardDirection * 100.f * DebugDrawScale, 40.f * DebugDrawScale, FColor::Red, false, 0.f, 2.f * DebugDrawScale)
427     Объявляет — const FVector RotationDirection = bGraphDrivenWarping ? ComponentTransform.GetRotation().RotateVector(RootMotionDeltaDirection) : ActorForwardDirection.RotateAngleAxis(OrientationAngle, RotationAxisVector);
431     Обновляет DebugArrowOffset операцией += с FVector::ZAxisVector * DebugDrawScale
433     Вызывает Output.AnimInstanceProxy->AnimDrawDebugCircle( ComponentTransform.GetLocation() + DebugArrowOffset + RotationDirection * 100.f * DebugDrawScale, 4.f * DebugDrawScale, 8, DebugColor.WithAlpha(DebugAlpha), FVector::UpVector, false, 0.f, SDPG_World, 1.f)
436     Вызывает Output.AnimInstanceProxy->AnimDrawDebugDirectionalArrow( ComponentTransform.GetLocation() + DebugArrowOffset, ComponentTransform.GetLocation() + DebugArrowOffset + RotationDirection * 100.f * DebugDrawScale, 40.f * DebugDrawScale, FColor::Blue.WithAlpha(DebugAlpha), false, 0.f, 2.f * DebugDrawScale)
441     Если (bUsedFutureRootMotion && bGraphDrivenWarping)
443       Объявляет — const FVector FutureRotationDirection = ComponentTransform.GetRotation().RotateVector(FutureRootMotionDeltaDirection);
445       Вызывает Output.AnimInstanceProxy->AnimDrawDebugCircle( ComponentTransform.GetLocation() + DebugArrowOffset + FutureRotationDirection * 100.f * DebugDrawScale, 4.f * DebugDrawScale, 8, DebugColor.WithAlpha(DebugAlpha), FVector::UpVector, false, 0.f, SDPG_World, 1.f)
448       Вызывает Output.AnimInstanceProxy->AnimDrawDebugDirectionalArrow( ComponentTransform.GetLocation() + DebugArrowOffset, ComponentTransform.GetLocation() + DebugArrowOffset + FutureRotationDirection * 100.f * DebugDrawScale, 40.f * DebugDrawScale, FColor::Yellow.WithAlpha(DebugAlpha), false, 0.f, 2.f * DebugDrawScale)
454     Объявляет — const float ActualOrientationAngleDegrees = FMath::RadiansToDegrees(ActualOrientationAngleRad);
455     Объявляет — const FVector WarpedRotationDirection = bGraphDrivenWarping ? RotationDirection.RotateAngleAxis(ActualOrientationAngleDegrees, RotationAxisVector) : ActorForwardDirection.RotateAngleAxis(ActualOrientationAngleDegrees, RotationAxisVector);
459     Обновляет DebugArrowOffset операцией += с FVector::ZAxisVector * DebugDrawScale
460     Вызывает Output.AnimInstanceProxy->AnimDrawDebugCircle( ComponentTransform.GetLocation() + DebugArrowOffset + WarpedRotationDirection * 100.f * DebugDrawScale, 4.f * DebugDrawScale, 8, DebugColor.WithAlpha(DebugAlpha), FVector::UpVector, false, 0.f, SDPG_World, 1.f)
463     Вызывает Output.AnimInstanceProxy->AnimDrawDebugDirectionalArrow( ComponentTransform.GetLocation() + DebugArrowOffset, ComponentTransform.GetLocation() + DebugArrowOffset + WarpedRotationDirection * 100.f * DebugDrawScale, 40.f * DebugDrawScale, FColor::Green.WithAlpha(DebugAlpha), false, 0.f, 2.f * DebugDrawScale)
471     Объявляет — TStringBuilder<1024> DebugLine;
473     Объявляет — const float PreviousOrientationAngleDegrees = FMath::RadiansToDegrees(PreviousOrientationAngleRad);
474     Объявляет — const float ActualOrientationAngleDegrees = FMath::RadiansToDegrees(ActualOrientationAngleRad);
475     Объявляет — const float TargetOrientationAngleDegrees = FMath::RadiansToDegrees(TargetOrientationAngleRad);
476     Если (Mode == EWarpingEvaluationMode::Manual)
478       Вызывает DebugLine.Appendf(TEXT("\n - Previous Orientation Angle: (%.3fd)"), PreviousOrientationAngleDegrees)
479       Вызывает DebugLine.Appendf(TEXT("\n - Orientation Angle: (%.3fd)"), ActualOrientationAngleDegrees)
480       Вызывает DebugLine.Appendf(TEXT("\n - Target Orientation Angle: (%.3fd)"), TargetOrientationAngleRad)
482     Иначе
484       Если (RotationInterpSpeed > 0.0f)
486         Вызывает DebugLine.Appendf(TEXT("\n - Previous Orientation Angle: (%.3fd)"), FMath::RadiansToDegrees(PreviousOrientationAngleRad))
487         Вызывает DebugLine.Appendf(TEXT("\n - Root Motion Frame Delta Angle: (%.3fd)"), FMath::RadiansToDegrees(RootMotionDeltaAngleRad))
489       Вызывает DebugLine.Appendf(TEXT("\n - Actual Orientation Angle: (%.3fd)"), FMath::RadiansToDegrees(ActualOrientationAngleRad))
490       Вызывает DebugLine.Appendf(TEXT("\n - Target Orientation Angle: (%.3fd)"), FMath::RadiansToDegrees(TargetOrientationAngleRad))
492       Вызывает DebugLine.Appendf(TEXT("\n - Locomotion Angle: (%.3fd)"), LocomotionAngle)
493       Вызывает DebugLine.Appendf(TEXT("\n - Root Motion Delta: %s)"), *RootMotionTransformDelta.GetTranslation().ToString())
494       Вызывает DebugLine.Appendf(TEXT("\n - Root Motion Speed: %.3fd)"), RootMotionTransformDelta.GetTranslation().Size() / DeltaSeconds)
496     Вызывает Output.AnimInstanceProxy->AnimDrawDebugInWorldMessage(DebugLine.ToString(), FVector::UpVector * 50.0f, FColor::Yellow, 1.f /*TextScale*/)
501 Ветка препроцессора — #if ANIM_TRACE_ENABLED
503   Объявляет — const float PreviousOrientationAngleDegrees = FMath::RadiansToDegrees(PreviousOrientationAngleRad);
504   Объявляет — const float ActualOrientationAngleDegrees = FMath::RadiansToDegrees(ActualOrientationAngleRad);
505   Объявляет — const float TargetOrientationAngleDegrees = FMath::RadiansToDegrees(TargetOrientationAngleRad);
507   Вызывает TRACE_ANIM_NODE_VALUE(Output, TEXT("Previous OrientationAngle Degrees"), PreviousOrientationAngleDegrees)
508   Вызывает TRACE_ANIM_NODE_VALUE(Output, TEXT("Actual Orientation Angle Degrees"), ActualOrientationAngleDegrees)
509   Вызывает TRACE_ANIM_NODE_VALUE(Output, TEXT("Target Orientation Angle Degrees"), TargetOrientationAngleDegrees)
511   Если (Mode == EWarpingEvaluationMode::Graph)
513     Объявляет — const float RootMotionDeltaAngleDegrees = FMath::RadiansToDegrees(RootMotionDeltaAngleRad);
514     Вызывает TRACE_ANIM_NODE_VALUE(Output, TEXT("Root Motion Delta Angle Degrees"), RootMotionDeltaAngleDegrees)
515     Вызывает TRACE_ANIM_NODE_VALUE(Output, TEXT("Locomotion Angle"), LocomotionAngle)
516     Вызывает TRACE_ANIM_NODE_VALUE(Output, TEXT("Root Motion Translation Delta"), RootMotionTransformDelta.GetTranslation())
518     Объявляет — const float RootMotionSpeed = RootMotionTransformDelta.GetTranslation().Size() / DeltaSeconds;
519     Вызывает TRACE_ANIM_NODE_VALUE(Output, TEXT("Root Motion Speed"), RootMotionSpeed)
525 Ветка препроцессора — #if ENABLE_VISUAL_LOG
526   Если (FVisualLogger::IsRecording())
528     Объявляет — const FTransform ComponentTransform = Output.AnimInstanceProxy->GetComponentTransform();
529     Объявляет — const FVector ActorForwardDirection = Output.AnimInstanceProxy->GetActorTransform().GetRotation().GetForwardVector();
530     Объявляет — FVector DebugArrowOffset = FVector::ZAxisVector * DebugDrawScale;
531     Объявляет — uint8 DebugAlpha = AnimNodeOrientationWarpingDebugTransparency ? 255 * BlendWeight : 255;
535     Объявляет — const FVector ForwardDirection = bGraphDrivenWarping ? ComponentTransform.GetRotation().RotateVector(LocomotionForward) : ActorForwardDirection;
539     Вызывает UE_VLOG_CIRCLE_THICK(Output.AnimInstanceProxy->GetAnimInstanceObject(), "OrientationWarping", Display, ComponentTransform.GetLocation() + DebugArrowOffset + ForwardDirection * 100.f * DebugDrawScale, FVector::UpVector, 4.f * DebugDrawScale, DebugColor.WithAlpha(DebugAlpha), 1.0f, TEXT(""))
542     Вызывает UE_VLOG_ARROW(Output.AnimInstanceProxy->GetAnimInstanceObject(), "OrientationWarping", Display, ComponentTransform.GetLocation() + DebugArrowOffset, ComponentTransform.GetLocation() + DebugArrowOffset + ForwardDirection * 100.f * DebugDrawScale, FColor::Red.WithAlpha(DebugAlpha), TEXT(""))
547     Объявляет — const FVector RotationDirection = bGraphDrivenWarping ? ComponentTransform.GetRotation().RotateVector(RootMotionDeltaDirection) : ActorForwardDirection.RotateAngleAxis(OrientationAngle, RotationAxisVector);
551     Обновляет DebugArrowOffset операцией += с FVector::ZAxisVector * DebugDrawScale
553     Вызывает UE_VLOG_CIRCLE_THICK(Output.AnimInstanceProxy->GetAnimInstanceObject(), "OrientationWarping", Display, ComponentTransform.GetLocation() + DebugArrowOffset + RotationDirection * 100.f * DebugDrawScale, FVector::UpVector, 4.f * DebugDrawScale, DebugColor.WithAlpha(DebugAlpha), 1.0f, TEXT(""))
556     Вызывает UE_VLOG_ARROW(Output.AnimInstanceProxy->GetAnimInstanceObject(), "OrientationWarping", Display, ComponentTransform.GetLocation() + DebugArrowOffset, ComponentTransform.GetLocation() + DebugArrowOffset + RotationDirection * 100.f * DebugDrawScale, FColor::Blue.WithAlpha(DebugAlpha), TEXT(""))
561     Если (bUsedFutureRootMotion && bGraphDrivenWarping)
563       Объявляет — const FVector FutureRotationDirection = ComponentTransform.GetRotation().RotateVector(FutureRootMotionDeltaDirection);
565       Вызывает UE_VLOG_CIRCLE_THICK(Output.AnimInstanceProxy->GetAnimInstanceObject(), "OrientationWarping", Display, ComponentTransform.GetLocation() + DebugArrowOffset + FutureRotationDirection * 100.f * DebugDrawScale, FVector::UpVector, 4.f * DebugDrawScale, DebugColor.WithAlpha(DebugAlpha), 1.0f, TEXT(""))
568       Вызывает UE_VLOG_ARROW(Output.AnimInstanceProxy->GetAnimInstanceObject(), "OrientationWarping", Display, ComponentTransform.GetLocation() + DebugArrowOffset, ComponentTransform.GetLocation() + DebugArrowOffset + FutureRotationDirection * 100.f * DebugDrawScale, FColor::Yellow.WithAlpha(DebugAlpha), TEXT(""))
574     Объявляет — const float ActualOrientationAngleDegrees = FMath::RadiansToDegrees(ActualOrientationAngleRad);
575     Объявляет — const FVector WarpedRotationDirection = bGraphDrivenWarping ? RotationDirection.RotateAngleAxis(ActualOrientationAngleDegrees, RotationAxisVector) : ActorForwardDirection.RotateAngleAxis(ActualOrientationAngleDegrees, RotationAxisVector);
579     Обновляет DebugArrowOffset операцией += с FVector::ZAxisVector * DebugDrawScale
581     Вызывает UE_VLOG_CIRCLE_THICK(Output.AnimInstanceProxy->GetAnimInstanceObject(), "OrientationWarping", Display, ComponentTransform.GetLocation() + DebugArrowOffset + WarpedRotationDirection * 100.f * DebugDrawScale, FVector::UpVector, 4.f * DebugDrawScale, DebugColor.WithAlpha(DebugAlpha), 1.0f, TEXT(""))
584     Вызывает UE_VLOG_ARROW(Output.AnimInstanceProxy->GetAnimInstanceObject(), "OrientationWarping", Display, ComponentTransform.GetLocation() + DebugArrowOffset, ComponentTransform.GetLocation() + DebugArrowOffset + WarpedRotationDirection * 100.f * DebugDrawScale, FColor::Green.WithAlpha(DebugAlpha), TEXT(""))
593 Если (!FMath::IsFinite(ActualOrientationAngleRad))
595   Вызывает UE_LOGF(LogAnimation, Error, "FAnimNode_OrientationWarping, ActualOrientationAngleRad is non-finite (%f); falling back to 0", ActualOrientationAngleRad)
596   Записывает в ActualOrientationAngleRad значение 0.f
598 Если (!FMath::IsFinite(DistributedBoneOrientationAlpha))
600   Вызывает UE_LOGF(LogAnimation, Error, "FAnimNode_OrientationWarping, DistributedBoneOrientationAlpha is non-finite (%f); clamping to [0,1]", DistributedBoneOrientationAlpha)
601   Записывает в DistributedBoneOrientationAlpha значение 0.5f
603 Записывает в DistributedBoneOrientationAlpha значение FMath::Clamp(DistributedBoneOrientationAlpha, 0.f, 1.f)
605 Объявляет — const float RootOffset = FMath::UnwindRadians(ActualOrientationAngleRad * DistributedBoneOrientationAlpha);
608 Если (!FMath::IsNearlyZero(RootOffset, KINDA_SMALL_NUMBER))
610   Объявляет — const FQuat RootRotation = FQuat(RotationAxisVector, RootOffset);
611   Объявляет — const FCompactPoseBoneIndex RootBoneIndex(0);
613   Объявляет — FTransform RootBoneTransform(Output.Pose.GetComponentSpaceTransform(RootBoneIndex));
614   Вызывает RootBoneTransform.SetRotation(RootRotation * RootBoneTransform.GetRotation())
615   Вызывает RootBoneTransform.NormalizeRotation()
616   Вызывает Output.Pose.SetComponentSpaceTransform(RootBoneIndex, RootBoneTransform)
619 Объявляет — const int32 NumSpineBones = SpineBoneDataArray.Num();
620 Объявляет — const bool bSpineOrientationAlpha = !FMath::IsNearlyZero(DistributedBoneOrientationAlpha, KINDA_SMALL_NUMBER);
621 Объявляет — const bool bUpdateSpineBones = (NumSpineBones > 0) && bSpineOrientationAlpha;
623 Если (bUpdateSpineBones)
626   Цикл — for (int32 ArrayIndex = 0; ArrayIndex < NumSpineBones; ArrayIndex++)
628     Объявляет — const FOrientationWarpingSpineBoneData& BoneData = SpineBoneDataArray[ArrayIndex];
629     Объявляет — const FQuat SpineBoneCounterRotation = FQuat(RotationAxisVector, -ActualOrientationAngleRad * DistributedBoneOrientationAlpha * BoneData.Weight);
630     Вызывает check(BoneData.Weight > 0.f)
632     Объявляет — FTransform SpineBoneTransform(Output.Pose.GetComponentSpaceTransform(BoneData.BoneIndex));
633     Вызывает SpineBoneTransform.SetRotation((SpineBoneCounterRotation * SpineBoneTransform.GetRotation()))
634     Вызывает SpineBoneTransform.NormalizeRotation()
635     Вызывает Output.Pose.SetComponentSpaceTransform(BoneData.BoneIndex, SpineBoneTransform)
639 Объявляет — const float IKFootRootOrientationAlpha = 1.f - DistributedBoneOrientationAlpha;
640 Объявляет — const bool bUpdateIKFootRoot = (IKFootData.IKFootRootBoneIndex != FCompactPoseBoneIndex(INDEX_NONE)) && !FMath::IsNearlyZero(IKFootRootOrientationAlpha, KINDA_SMALL_NUMBER);
643 Если (bUpdateIKFootRoot)
645   Объявляет — const FQuat BoneRotation = FQuat(RotationAxisVector, ActualOrientationAngleRad * IKFootRootOrientationAlpha);
647   Объявляет — FTransform IKFootRootTransform(Output.Pose.GetComponentSpaceTransform(IKFootData.IKFootRootBoneIndex));
648   Вызывает IKFootRootTransform.SetRotation(BoneRotation * IKFootRootTransform.GetRotation())
649   Вызывает IKFootRootTransform.NormalizeRotation()
650   Вызывает Output.Pose.SetComponentSpaceTransform(IKFootData.IKFootRootBoneIndex, IKFootRootTransform)
655   Объявляет — const int32 NumIKFootBones = IKFootData.IKFootBoneIndexArray.Num();
656   Объявляет — const bool bUpdateIKFootBones = bUpdateIKFootRoot && (NumIKFootBones > 0);
658   Если (bUpdateIKFootBones)
660     Объявляет — const FQuat IKFootRotation = FQuat(RotationAxisVector, -ActualOrientationAngleRad * IKFootRootOrientationAlpha);
662     Цикл — for (int32 ArrayIndex = 0; ArrayIndex < NumIKFootBones; ArrayIndex++)
664       Объявляет — const FCompactPoseBoneIndex& IKFootBoneIndex = IKFootData.IKFootBoneIndexArray[ArrayIndex];
666       Объявляет — FTransform IKFootBoneTransform(Output.Pose.GetComponentSpaceTransform(IKFootBoneIndex));
667       Вызывает IKFootBoneTransform.SetRotation(IKFootRotation * IKFootBoneTransform.GetRotation())
668       Вызывает IKFootBoneTransform.NormalizeRotation()
669       Вызывает Output.Pose.SetComponentSpaceTransform(IKFootBoneIndex, IKFootBoneTransform)
674 Вызывает OutBoneTransforms.Sort(FCompareBoneTransformIndex())
675 Записывает в bIsFirstUpdate значение false
```

<a id="sym-34064"></a>

## FAnimNode_OrientationWarping::IsValidToEvaluate

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_OrientationWarping.cpp, строка 678 · function

```
bool FAnimNode_OrientationWarping::IsValidToEvaluate(const USkeleton * Skeleton,const FBoneContainer & RequiredBones)
```

AST · строки 678–731

```
680 Ветка препроцессора — #if ENABLE_ANIM_DEBUG
681   Если (AnimNodeOrientationWarpingEnable == 0)
683     Возвращает false
686 Если (RotationAxis == EAxis::None)
688   Возвращает false
691 Если (Mode == EWarpingEvaluationMode::Manual && UE::Anim::IsInvalidWarpingAngleDegrees(OrientationAngle, KINDA_SMALL_NUMBER))
693   Возвращает false
696 Если (SpineBoneDataArray.IsEmpty())
698   Возвращает false
700 Иначе
702   Перебор — for (const auto& Spine : SpineBoneDataArray)
704     Если (Spine.BoneIndex == INDEX_NONE)
706       Возвращает false
711 Если (IKFootData.IKFootRootBoneIndex == INDEX_NONE)
713   Возвращает false
716 Если (IKFootData.IKFootBoneIndexArray.IsEmpty())
718   Возвращает false
720 Иначе
722   Перебор — for (const auto& IKFootBoneIndex : IKFootData.IKFootBoneIndexArray)
724     Если (IKFootBoneIndex == INDEX_NONE)
726       Возвращает false
730 Возвращает true
```

<a id="sym-34065"></a>

## FAnimNode_OrientationWarping::InitializeBoneReferences

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_OrientationWarping.cpp, строка 733 · function

```
void FAnimNode_OrientationWarping::InitializeBoneReferences(const FBoneContainer & RequiredBones)
```

AST · строки 733–798

```
735 Вызывает IKFootRootBone.Initialize(RequiredBones)
736 Записывает в IKFootData.IKFootRootBoneIndex значение IKFootRootBone.GetCompactPoseIndex(RequiredBones)
738 Вызывает IKFootData.IKFootBoneIndexArray.Reset()
739 Перебор — for (auto& Bone : IKFootBones)
741   Вызывает Bone.Initialize(RequiredBones)
742   Вызывает IKFootData.IKFootBoneIndexArray.Add(Bone.GetCompactPoseIndex(RequiredBones))
745 Вызывает SpineBoneDataArray.Reset()
746 Перебор — for (auto& Bone : SpineBones)
748   Вызывает Bone.Initialize(RequiredBones)
749   Вызывает SpineBoneDataArray.Add(FOrientationWarpingSpineBoneData(Bone.GetCompactPoseIndex(RequiredBones)))
752 Если (SpineBoneDataArray.Num() > 0)
755   Вызывает SpineBoneDataArray.Sort(FOrientationWarpingSpineBoneData::FCompareBoneIndex())
758   Объявляет — TArray<int32, TInlineAllocator<20>> IndicesToUpdate;
760   Цикл — for (int32 Index = SpineBoneDataArray.Num() - 1; Index >= 0; Index--)
765     Если (SpineBoneDataArray[Index].Weight == 0.f)
767       Вызывает IndicesToUpdate.Reset(SpineBoneDataArray.Num())
768       Объявляет — float ExistingWeight = 0.f;
769       Вызывает IndicesToUpdate.Add(Index)
771       Объявляет — const FCompactPoseBoneIndex CompactBoneIndex = SpineBoneDataArray[Index].BoneIndex;
772       Цикл — for (int32 ParentIndex = Index - 1; ParentIndex >= 0; ParentIndex--)
774         Если (RequiredBones.BoneIsChildOf(CompactBoneIndex, SpineBoneDataArray[ParentIndex].BoneIndex))
776           Если (SpineBoneDataArray[ParentIndex].Weight > 0.f)
778             Обновляет ExistingWeight операцией += с SpineBoneDataArray[ParentIndex].Weight
780           Иначе
782             Вызывает IndicesToUpdate.Add(ParentIndex)
787       Вызывает check(IndicesToUpdate.Num() > 0)
788       Объявляет — const float WeightToShare = 1.f - ExistingWeight;
789       Объявляет — const float IndividualWeight = WeightToShare / float(IndicesToUpdate.Num());
791       Цикл — for (int32 UpdateListIndex = 0; UpdateListIndex < IndicesToUpdate.Num(); UpdateListIndex++)
793         Записывает в SpineBoneDataArray[IndicesToUpdate[UpdateListIndex]].Weight значение IndividualWeight
```

<a id="sym-34066"></a>

## FAnimNode_OrientationWarping::Reset

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_OrientationWarping.cpp, строка 800 · function

```
void FAnimNode_OrientationWarping::Reset(const FAnimationBaseContext & Context)
```

AST · строки 800–806

```
802 Записывает в bIsFirstUpdate значение true
803 Записывает в RootMotionDeltaDirection значение FVector::ZeroVector
804 Записывает в ManualRootMotionVelocity значение FVector::ZeroVector
805 Записывает в ActualOrientationAngleRad значение 0.f
```

<a id="sym-34067"></a>

## FAnimNode_OverrideRootMotion::Initialize_AnyThread

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_OverrideRootMotion.cpp, строка 15 · function

```
void FAnimNode_OverrideRootMotion::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

AST · строки 15–20

```
17 Вызывает Super::Initialize_AnyThread(Context)
18 Записывает в AnimInstanceProxy значение Context.AnimInstanceProxy
19 Вызывает Source.Initialize(Context)
```

<a id="sym-34068"></a>

## FAnimNode_OverrideRootMotion::CacheBones_AnyThread

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_OverrideRootMotion.cpp, строка 22 · function

```
void FAnimNode_OverrideRootMotion::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

AST · строки 22–26

```
24 Вызывает Super::CacheBones_AnyThread(Context)
25 Вызывает Source.CacheBones(Context)
```

<a id="sym-34069"></a>

## FAnimNode_OverrideRootMotion::GatherDebugData

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_OverrideRootMotion.cpp, строка 28 · function

```
void FAnimNode_OverrideRootMotion::GatherDebugData(FNodeDebugData & DebugData)
```

AST с фрагментами · строки 28–43

```
30 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(GatherDebugData)
33 Объявляет — FVector StaticOverrideVelocity = GetOverrideVelocity();
34 Объявляет — float StaticAlpha = GetAlpha();
36 Объявляет — FString DebugLine = DebugData.GetNodeName(this);
37 Обновляет DebugLine операцией += с FString::Printf(TEXT("(Override Velocity: %s, Alpha: %.3f"), *StaticOverrideVelocity.ToString(), StaticAlpha )
42 Вызывает Source.GatherDebugData(DebugData)
```

<a id="sym-34070"></a>

## FAnimNode_OverrideRootMotion::Update_AnyThread

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_OverrideRootMotion.cpp, строка 45 · function

```
void FAnimNode_OverrideRootMotion::Update_AnyThread(const FAnimationUpdateContext & Context)
```

AST · строки 45–54

```
47 Вызывает Super::Update_AnyThread(Context)
49 Вызывает GetEvaluateGraphExposedInputs().Execute(Context)
51 Записывает в DeltaTime значение Context.GetDeltaTime()
53 Вызывает Source.Update(Context)
```

<a id="sym-34071"></a>

## FAnimNode_OverrideRootMotion::Evaluate_AnyThread

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_OverrideRootMotion.cpp, строка 56 · function

```
void FAnimNode_OverrideRootMotion::Evaluate_AnyThread(FPoseContext & Output)
```

AST · строки 56–75

```
58 Вызывает SCOPE_CYCLE_COUNTER(STAT_OverrideRootMotion_Eval)
60 Вызывает Super::Evaluate_AnyThread(Output)
61 Вызывает Source.Evaluate(Output)
63 Объявляет — const UE::Anim::IAnimRootMotionProvider* RootMotionProvider = UE::Anim::IAnimRootMotionProvider::Get();
65 Объявляет — FTransform RootMotionTransform(FTransform::Identity);
66 Вызывает RootMotionProvider->ExtractRootMotion(Output.CustomAttributes, RootMotionTransform)
68 Объявляет — FVector Velocity = GetOverrideVelocity();
69 Объявляет — FVector Delta = Velocity * DeltaTime;
70 Объявляет — FTransform Transform(Output.AnimInstanceProxy->GetComponentTransform().InverseTransformVector(Delta));
72 Вызывает RootMotionTransform.BlendWith(Transform, GetAlpha())
74 Вызывает RootMotionProvider->OverrideRootMotion(RootMotionTransform, Output.CustomAttributes)
```

<a id="sym-34072"></a>

## FAnimNode_OverrideRootMotion::GetOverrideVelocity

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_OverrideRootMotion.cpp, строка 77 · function

```
const FVector & FAnimNode_OverrideRootMotion::GetOverrideVelocity() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами FVector, OverrideVelocity. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 77–80

```
79 Возвращает GET_ANIM_NODE_DATA(FVector, OverrideVelocity)
```

<a id="sym-34073"></a>

## FAnimNode_OverrideRootMotion::GetAlpha

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_OverrideRootMotion.cpp, строка 82 · function

```
float FAnimNode_OverrideRootMotion::GetAlpha() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами float, Alpha. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST с фрагментами · строки 82–85

```
84 Возвращает GET_ANIM_NODE_DATA(float, Alpha)
```

<a id="sym-34074"></a>

## FAnimNode_SlopeWarping::FAnimNode_SlopeWarping

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_SlopeWarping.cpp, строка 22 · function

```
FAnimNode_SlopeWarping::FAnimNode_SlopeWarping()
```

AST · строки 22–45

```
23 Инициализирует — : MySkelMeshComponent(nullptr) , MyMovementComponent(nullptr) , MyAnimInstanceProxy(nullptr) , GravityDir(-FVector::UpVector) , CustomFloorOffset(FVector::ZeroVector) , CachedDeltaTime(0.f) , TargetFloorNormalWorldSpace(ForceInitToZero) , TargetFloorOffsetLocalSpace(ForceInitToZero) , MaxStepHeight(50.f) , bKeepMeshInsideOfCapsule(true) , bPullPelvisDown(true) , bUseCustomFloorOffset(false) , bWasOnGround(false) , bShowDebug(false) , bFloorSmoothingInitialized(false) , ActorLocation(ForceInitToZero) , GravityDirCompSpace(ForceInitToZero)
42 Вызывает PelvisOffsetInterpolator.SetDefaultSpringConstants(250.f)
43 Вызывает FloorNormalInterpolator.SetDefaultSpringConstants(1000.f)
44 Вызывает FloorOffsetInterpolator.SetDefaultSpringConstants(1000.f)
```

<a id="sym-34075"></a>

## FAnimNode_SlopeWarping::GatherDebugData

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_SlopeWarping.cpp, строка 47 · function

```
void FAnimNode_SlopeWarping::GatherDebugData(FNodeDebugData & DebugData)
```

AST · строки 47–58

```
49 Объявляет — FString DebugLine = DebugData.GetNodeName(this);
55 Вызывает DebugData.AddDebugItem(DebugLine)
57 Вызывает ComponentPose.GatherDebugData(DebugData)
```

<a id="sym-34076"></a>

## FAnimNode_SlopeWarping::Initialize_AnyThread

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_SlopeWarping.cpp, строка 60 · function

```
void FAnimNode_SlopeWarping::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

AST · строки 60–70

```
62 Вызывает FAnimNode_SkeletalControlBase::Initialize_AnyThread(Context)
64 Записывает в MyAnimInstanceProxy значение Context.AnimInstanceProxy
65 Записывает в MySkelMeshComponent значение Context.AnimInstanceProxy ? Context.AnimInstanceProxy->GetSkelMeshComponent() : nullptr
66 Объявляет — ACharacter* CharacterOwner = MySkelMeshComponent ? Cast<ACharacter>(MySkelMeshComponent->GetOwner()) : nullptr;
67 Записывает в MyMovementComponent значение CharacterOwner ? CharacterOwner->GetCharacterMovement() : nullptr
69 Вызывает FloorNormalInterpolator.SetPosition(-GravityDir)
```

<a id="sym-34077"></a>

## FAnimNode_SlopeWarping::UpdateInternal

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_SlopeWarping.cpp, строка 72 · function

```
void FAnimNode_SlopeWarping::UpdateInternal(const FAnimationUpdateContext & Context)
```

AST · строки 72–77

```
74 Вызывает FAnimNode_SkeletalControlBase::UpdateInternal(Context)
76 Обновляет CachedDeltaTime операцией += с Context.GetDeltaTime()
```

<a id="sym-34078"></a>

## GetFootIKCentroid

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_SlopeWarping.cpp, строка 79 · function

```
FVector GetFootIKCentroid(const TArray<FSlopeWarpingFootData> & FeetData)
```

AST · строки 79–91

```
81 Вызывает check(FeetData.Num() > 0)
83 Объявляет — FVector Centroid = FVector::ZeroVector;
84 Перебор — for (auto& FootData : FeetData)
86   Обновляет Centroid операцией += с FootData.IKFootTransform.GetLocation()
89 Обновляет Centroid операцией /= с float(FeetData.Num())
90 Возвращает Centroid
```

<a id="sym-34079"></a>

## ReOrientNormal

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_SlopeWarping.cpp, строка 93 · function

```
FVector ReOrientNormal(const FVector & InNormal,FVector & PointA,const FVector & PointB)
```

AST · строки 93–108

```
95 Объявляет — const FVector AxisX = (PointA - PointB).GetSafeNormal();
96 Если (!AxisX.IsNearlyZero() && !InNormal.IsNearlyZero() && (FMath::Abs(AxisX | InNormal) > DELTA))
98   Объявляет — const FVector AxisY = AxisX ^ InNormal;
99   Объявляет — const FVector AxisZ = AxisX ^ AxisY;
102   Возвращает ((AxisZ | FVector::UpVector) > 0.f) ? AxisZ : -AxisZ
104 Иначе
106   Возвращает InNormal
```

<a id="sym-34080"></a>

## FAnimNode_SlopeWarping::GetFloorNormalFromMovementComponent

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_SlopeWarping.cpp, строка 110 · function

```
FVector FAnimNode_SlopeWarping::GetFloorNormalFromMovementComponent() const
```

AST · строки 110–114

```
112 Вызывает check(MyMovementComponent)
113 Возвращает (MyMovementComponent->CurrentFloor.bBlockingHit) ? MyMovementComponent->CurrentFloor.HitResult.ImpactNormal : -GravityDir
```

<a id="sym-34081"></a>

## FAnimNode_SlopeWarping::SetWorldSpaceTargetFloorInfoFromMovementComponent

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_SlopeWarping.cpp, строка 116 · function

```
void FAnimNode_SlopeWarping::SetWorldSpaceTargetFloorInfoFromMovementComponent()
```

AST · строки 116–165

```
118 Записывает в TargetFloorNormalWorldSpace значение GetFloorNormalFromMovementComponent()
120 Вызывает check(MySkelMeshComponent)
121 Вызывает check(MyMovementComponent)
123 Объявляет — FVector WorldSpaceFloorOffset(FVector::ZeroVector);
126 Если (ACharacter* CharacterOwner = Cast<ACharacter>(MySkelMeshComponent->GetOwner()))
128   Объявляет — UCapsuleComponent* Capsule = Cast<UCapsuleComponent>(CharacterOwner->GetRootComponent());
129   Если (Capsule)
132     Объявляет — const FVector MovementComponentFloorDistOffset = MyMovementComponent->CurrentFloor.bBlockingHit ? MyMovementComponent->CurrentFloor.GetDistanceToFloor() * GravityDir : FVector::ZeroVector;
133     Обновляет WorldSpaceFloorOffset операцией += с MovementComponentFloorDistOffset
136     Объявляет — FVector MeshToCapsuleBaseOffset = FVector::ZeroVector;
137     Если (MyMovementComponent->CurrentFloor.bBlockingHit)
139       Объявляет — const FVector CapsuleBaseLoc = Capsule->GetComponentLocation() + GravityDir * Capsule->GetScaledCapsuleHalfHeight();
140       Объявляет — const FVector MeshLoc = MySkelMeshComponent->GetComponentLocation();
141       Объявляет — const FVector ProjectedMeshLoc = (FMath::Abs(GravityDir | TargetFloorNormalWorldSpace) > DELTA) ? FMath::LinePlaneIntersection(MeshLoc, MeshLoc + GravityDir, CapsuleBaseLoc, TargetFloorNormalWorldSpace) : MeshLoc;
143       Записывает в MeshToCapsuleBaseOffset значение (MeshLoc - ProjectedMeshLoc)
144       Обновляет WorldSpaceFloorOffset операцией += с MeshToCapsuleBaseOffset
148     Объявляет — const float CapsuleRadius = Capsule->GetScaledCapsuleRadius();
149     Объявляет — const FVector CapsuleRadiusAgainstSlopeOffset = GravityDir * CapsuleRadius * (1.f - (TargetFloorNormalWorldSpace | -GravityDir));
150     Обновляет WorldSpaceFloorOffset операцией += с CapsuleRadiusAgainstSlopeOffset
152     Ветка препроцессора — #if ENABLE_ANIM_DEBUG
153       Если (bShowDebug)
155         Объявляет — FString DebugString = FString::Printf(TEXT("DistToFloorOffset: %s, MeshToCapsuleBaseOffset: %s, CapsuleRadiusAgainstSlopeOffset: %s, WorldSpaceFloorOffset: %s"), *MovementComponentFloorDistOffset.ToCompactString(), *MeshToCapsuleBaseOffset.ToCompactString(), *CapsuleRadiusAgainstSlopeOffset.ToCompactString(), *WorldSpaceFloorOffset.ToCompactString());
157         Вызывает MyAnimInstanceProxy->AnimDrawDebugOnScreenMessage(DebugString, FColor::Red)
164 Записывает в TargetFloorOffsetLocalSpace значение MySkelMeshComponent->GetComponentTransform().InverseTransformVectorNoScale(WorldSpaceFloorOffset)
```

<a id="sym-34082"></a>

## HasCharacterTeleported

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_SlopeWarping.cpp, строка 167 · function

```
bool HasCharacterTeleported(const FVector & InPreviousLoc,const FVector & CurrentLoc,const UCharacterMovementComponent & InCharacterMovementComponent)
```

AST · строки 167–170

```
169 Возвращает (CurrentLoc - InPreviousLoc).SizeSquared2D() > FMath::Square(InCharacterMovementComponent.NetworkNoSmoothUpdateDistance)
```

<a id="sym-34083"></a>

## FAnimNode_SlopeWarping::GetSmoothedFloorInfo

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_SlopeWarping.cpp, строка 172 · function

```
void FAnimNode_SlopeWarping::GetSmoothedFloorInfo(FCSPose<FCompactPose> & MeshBases,FVector & OutFloorNormal,FVector & OutFloorOffset)
```

AST · строки 172–275

```
174 Вызывает check(MyMovementComponent)
175 Вызывает check(MySkelMeshComponent)
177 Объявляет — AActor* OwnerActor = MySkelMeshComponent->GetOwner();
179 Объявляет — const FVector NewActorLocation = MySkelMeshComponent->GetComponentLocation();
182 Объявляет — const bool bJustTeleported = !bFloorSmoothingInitialized || HasCharacterTeleported(ActorLocation, NewActorLocation, *MyMovementComponent);
183 Объявляет — const bool bIsOnGround = ((MyMovementComponent->MovementMode == MOVE_Walking) || (MyMovementComponent->MovementMode == MOVE_NavWalking)) && MyMovementComponent->CurrentFloor.bBlockingHit;
185 Объявляет — const FVector ActorLocationLastFrame = ActorLocation;
186 Записывает в ActorLocation значение NewActorLocation
189 Вызывает check(bFloorSmoothingInitialized || (bFloorSmoothingInitialized != bJustTeleported))
190 Если (bJustTeleported)
192   Записывает в bFloorSmoothingInitialized значение true
194   Записывает в TargetFloorOffsetLocalSpace значение FVector::ZeroVector
195   Вызывает FloorOffsetInterpolator.Reset(TargetFloorOffsetLocalSpace)
197   Записывает в TargetFloorNormalWorldSpace значение -GravityDir
198   Вызывает FloorNormalInterpolator.Reset(TargetFloorNormalWorldSpace)
200 Иначе
202   Если (bIsOnGround)
205     Если (bWasOnGround)
207       Объявляет — const FVector CapsuleFloorNormal = GetFloorNormalFromMovementComponent();
208       Объявляет — const FVector AdjustedActorLocationLastFrame = (FMath::Abs(GravityDir | CapsuleFloorNormal) > DELTA) ? FMath::LinePlaneIntersection(ActorLocation, ActorLocation + GravityDir, ActorLocationLastFrame, CapsuleFloorNormal) : ActorLocation;
211       Объявляет — const FVector CapsuleMoveOffsetWorldSpace = (ActorLocation - AdjustedActorLocationLastFrame);
212       Если (!CapsuleMoveOffsetWorldSpace.IsNearlyZero(KINDA_SMALL_NUMBER))
214         Объявляет — const FVector CapsuleMoveOffsetLocalSpace = MySkelMeshComponent->GetComponentTransform().InverseTransformVectorNoScale(CapsuleMoveOffsetWorldSpace);
215         Вызывает FloorOffsetInterpolator.OffsetPosition(-CapsuleMoveOffsetLocalSpace)
216         Обновляет TargetFloorOffsetLocalSpace операцией -= с CapsuleMoveOffsetLocalSpace
218         Ветка препроцессора — #if ENABLE_ANIM_DEBUG
219           Если (bShowDebug)
221             Объявляет — FString DebugString = FString::Printf(TEXT("CapsuleMoveOffset: %s"), *CapsuleMoveOffsetLocalSpace.ToCompactString());
222             Вызывает MyAnimInstanceProxy->AnimDrawDebugOnScreenMessage(DebugString, FColor::Red)
228     Вызывает SetWorldSpaceTargetFloorInfoFromMovementComponent()
230   Иначе
232     Ветка препроцессора — #if ENABLE_ANIM_DEBUG
233       Если (bShowDebug)
235         Объявляет — FString DebugString = FString::Printf(TEXT("SlopeWarping NOT ON GROUND"));
236         Вызывает MyAnimInstanceProxy->AnimDrawDebugOnScreenMessage(DebugString, FColor::Red)
239     Записывает в TargetFloorOffsetLocalSpace значение FVector::ZeroVector
240     Записывает в TargetFloorNormalWorldSpace значение -GravityDir
244 Записывает в bWasOnGround значение bIsOnGround
247 Если (!FloorNormalInterpolator.IsPositionEqualTo(TargetFloorNormalWorldSpace))
249   Объявляет — const FVector SmoothedFloorNormalWorldSpace = FloorNormalInterpolator.Update(TargetFloorNormalWorldSpace, CachedDeltaTime).GetSafeNormal();
250   Вызывает FloorNormalInterpolator.SetPosition(SmoothedFloorNormalWorldSpace)
252 Записывает в OutFloorNormal значение MySkelMeshComponent->GetComponentTransform().InverseTransformVectorNoScale(FloorNormalInterpolator.GetPosition())
254 Если (bUseCustomFloorOffset)
256   Записывает в OutFloorOffset значение CustomFloorOffset
257   Вызывает FloorOffsetInterpolator.SetPosition(CustomFloorOffset)
259 Иначе
262   Объявляет — const FVector MaxStep = -GravityDir * MaxStepHeight;
263   Записывает в TargetFloorOffsetLocalSpace значение ClampVector(TargetFloorOffsetLocalSpace, -MaxStep, MaxStep)
264   Записывает в OutFloorOffset значение FloorOffsetInterpolator.Update(TargetFloorOffsetLocalSpace, CachedDeltaTime)
266   Ветка препроцессора — #if ENABLE_ANIM_DEBUG
267     Если (bShowDebug)
269       Объявляет — FString DebugString = FString::Printf(TEXT("OutFloorOffset: %s, TargetFloorOffsetLocalSpace: %s") , *OutFloorOffset.ToCompactString(), *TargetFloorOffsetLocalSpace.ToCompactString());
271       Вызывает MyAnimInstanceProxy->AnimDrawDebugOnScreenMessage(DebugString, FColor::Red)
```

<a id="sym-34084"></a>

## FAnimNode_SlopeWarping::EvaluateSkeletalControl_AnyThread

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_SlopeWarping.cpp, строка 277 · function

```
void FAnimNode_SlopeWarping::EvaluateSkeletalControl_AnyThread(FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

AST · строки 277–665

```
279 Вызывает SCOPE_CYCLE_COUNTER(STAT_SlopeWarping_Eval)
281 Вызывает check(OutBoneTransforms.Num() == 0)
283 Объявляет — const FBoneContainer& RequiredBones = Output.Pose.GetPose().GetBoneContainer();
285 Ветка препроцессора — #if ENABLE_ANIM_DEBUG
286   Записывает в bShowDebug значение (CVarAnimNodeSlopeWarpingDebug.GetValueOnAnyThread() == 1)
289 Объявляет — const FCompactPoseBoneIndex IKFootRootBoneIndex = IKFootRootBone.GetCompactPoseIndex(RequiredBones);
290 Объявляет — FTransform IKFootRootTransform = Output.Pose.GetComponentSpaceTransform(IKFootRootBoneIndex);
291 Если (!ensureMsgf(IKFootRootTransform.ContainsNaN() == false, TEXT("FAnimNode_SlopeWarping, Incoming IKFootRootTransform contains NaN (%s)"), *IKFootRootTransform.ToString()))
293   Записывает в IKFootRootTransform значение FTransform::Identity
296 Объявляет — const FVector IKFootRootLoc = IKFootRootTransform.GetLocation();
297 Объявляет — const FVector IKFootFloorNormal = IKFootRootTransform.GetUnitAxis(EAxis::Z);
299 Если (!ensureMsgf(GravityDir.ContainsNaN() == false, TEXT("FAnimNode_SlopeWarping, Incoming GravityDir contains NaN (%s)"), *GravityDir.ToCompactString()))
301   Записывает в GravityDir значение -FVector::UpVector
303 Записывает в GravityDirCompSpace значение MyAnimInstanceProxy->GetComponentTransform().InverseTransformVectorNoScale(GravityDir).GetSafeNormal()
307 Перебор — for (auto& FootData : FeetData)
309   Записывает в FootData.IKFootTransform значение Output.Pose.GetComponentSpaceTransform(FootData.IKFootBoneIndex)
310   Если (!ensureMsgf(FootData.IKFootTransform.ContainsNaN() == false, TEXT("FAnimNode_SlopeWarping, Incoming IKFootTransform contains NaN (%s)"), *FootData.IKFootTransform.ToString()))
312     Записывает в FootData.IKFootTransform значение FTransform::Identity
315   Объявляет — const FVector FootIKLoc = FootData.IKFootTransform.GetLocation();
317   Ветка препроцессора — #if ENABLE_ANIM_DEBUG
318     Если (bShowDebug)
320       Объявляет — const FVector FootIKWorldLoc = MyAnimInstanceProxy->GetComponentTransform().TransformPosition(FootIKLoc);
321       Вызывает MyAnimInstanceProxy->AnimDrawDebugSphere(FootIKWorldLoc, 5.f, 16, FColor::Red)
328 Объявляет — const FVector InitialCentroidLoc = GetFootIKCentroid(FeetData);
330 Ветка препроцессора — #if ENABLE_ANIM_DEBUG
331   Если (bShowDebug)
333     Объявляет — FVector CentroidWorldLoc = MyAnimInstanceProxy->GetComponentTransform().TransformPosition(InitialCentroidLoc);
334     Вызывает MyAnimInstanceProxy->AnimDrawDebugSphere(CentroidWorldLoc, 5.f, 4, FColor::Red)
338 Объявляет — FVector FloorNormal, FloorOffset;
339 Вызывает GetSmoothedFloorInfo(Output.Pose, FloorNormal, FloorOffset)
341 Если (!ensureMsgf(FloorNormal.ContainsNaN() == false, TEXT("FAnimNode_SlopeWarping, Incoming FloorNormal contains NaN (%s)"), *FloorNormal.ToCompactString()))
343   Записывает в FloorNormal значение FVector::UpVector
346 Если (!ensureMsgf(FloorOffset.ContainsNaN() == false, TEXT("FAnimNode_SlopeWarping, Incoming FloorOffset contains NaN (%s)"), *FloorOffset.ToCompactString()))
348   Записывает в FloorOffset значение FVector::ZeroVector
351 Объявляет — const bool bHasFloorOffset = !FloorOffset.IsNearlyZero(KINDA_SMALL_NUMBER);
353 Ветка препроцессора — #if ENABLE_ANIM_DEBUG
354   Если (bShowDebug)
356     Объявляет — const FVector FloorOriginWorldSpace = MyAnimInstanceProxy->GetComponentTransform().TransformPosition(FloorOffset);
357     Объявляет — const FVector FloorNormalWorldSpace = MyAnimInstanceProxy->GetComponentTransform().TransformVectorNoScale(FloorNormal);
358     Вызывает MyAnimInstanceProxy->AnimDrawDebugSphere(FloorOriginWorldSpace, 3.f, 8, FColor::Yellow)
359     Вызывает MyAnimInstanceProxy->AnimDrawDebugDirectionalArrow(FloorOriginWorldSpace, FloorOriginWorldSpace + FloorNormalWorldSpace * 100.f, 10.f, FColor::Yellow)
361     Объявляет — FString DebugString = FString::Printf(TEXT("FloorOffset: %s"), *FloorOffset.ToCompactString());
362     Вызывает MyAnimInstanceProxy->AnimDrawDebugOnScreenMessage(DebugString, FColor::Red)
369 Объявляет — FQuat DeltaSlopeRotation = FQuat::FindBetweenNormals(IKFootFloorNormal, FloorNormal);
370 Если (!ensureMsgf(DeltaSlopeRotation.ContainsNaN() == false, TEXT("FAnimNode_SlopeWarping, Incoming DeltaSlopeRotation contains NaN (%s)"), *DeltaSlopeRotation.ToString()))
372   Записывает в DeltaSlopeRotation значение FQuat::Identity
376 Объявляет — const bool bPoseNeedsToBeRotated = !DeltaSlopeRotation.IsIdentity();
377 Если (bPoseNeedsToBeRotated)
379   Вызывает IKFootRootTransform.SetRotation(DeltaSlopeRotation * IKFootRootTransform.GetRotation())
380   Вызывает IKFootRootTransform.NormalizeRotation()
382 Вызывает IKFootRootTransform.AddToTranslation(FloorOffset)
385 Если (bPoseNeedsToBeRotated)
387   Перебор — for (auto& FootData : FeetData)
390     Объявляет — const FVector WarpedFootIKLoc = DeltaSlopeRotation.RotateVector(FootData.IKFootTransform.GetLocation());
391     Вызывает FootData.IKFootTransform.SetTranslation(WarpedFootIKLoc + FloorOffset)
394     Вызывает FootData.IKFootTransform.SetRotation(DeltaSlopeRotation * FootData.IKFootTransform.GetRotation())
395     Вызывает FootData.IKFootTransform.NormalizeRotation()
397     Ветка препроцессора — #if ENABLE_ANIM_DEBUG
398       Если (bShowDebug)
400         Объявляет — const FVector FootIKWorldLoc = MyAnimInstanceProxy->GetComponentTransform().TransformPosition(FootData.IKFootTransform.GetLocation());
401         Вызывает MyAnimInstanceProxy->AnimDrawDebugSphere(FootIKWorldLoc, 5.f, 16, FColor::Green)
406 Иначе
406   Если (bHasFloorOffset)
408     Перебор — for (auto& FootData : FeetData)
410       Вызывает FootData.IKFootTransform.AddToTranslation(FloorOffset)
415 Объявляет — const FCompactPoseBoneIndex PelvisBoneIndex = PelvisBone.GetCompactPoseIndex(RequiredBones);
416 Объявляет — FTransform PelvisTransform = Output.Pose.GetComponentSpaceTransform(PelvisBoneIndex);
417 Если (!ensureMsgf(PelvisTransform.ContainsNaN() == false, TEXT("FAnimNode_SlopeWarping, Incoming PelvisTransform contains NaN (%s)"), *PelvisTransform.ToString()))
419   Записывает в PelvisTransform значение FTransform::Identity
422 Объявляет — const FVector InitialPelvisLocation = PelvisTransform.GetLocation();
424 Ветка препроцессора — #if ENABLE_ANIM_DEBUG
425   Если (bShowDebug)
427     Объявляет — const FVector PelvisWorldLoc = MyAnimInstanceProxy->GetComponentTransform().TransformPosition(PelvisTransform.GetLocation());
428     Вызывает MyAnimInstanceProxy->AnimDrawDebugSphere(PelvisWorldLoc, 5.f, 16, FColor::Red)
432 Вызывает PelvisTransform.AddToTranslation(FloorOffset)
433 Объявляет — const FVector PelvisLocationBeforeInterp = PelvisTransform.GetLocation();
436 Если (bPoseNeedsToBeRotated)
438   Объявляет — const FVector PostRotationFeetCentroid = GetFootIKCentroid(FeetData);
439   Объявляет — const FVector CentroidOffset = (PostRotationFeetCentroid - InitialCentroidLoc) - FloorOffset;
441   Вызывает PelvisTransform.AddToTranslation(CentroidOffset)
443   Ветка препроцессора — #if ENABLE_ANIM_DEBUG
444     Если (bShowDebug)
446       Вызывает MyAnimInstanceProxy->AnimDrawDebugSphere(MyAnimInstanceProxy->GetComponentTransform().TransformPosition(PostRotationFeetCentroid), 5.f, 4, FColor::Orange)
447       Вызывает MyAnimInstanceProxy->AnimDrawDebugSphere(MyAnimInstanceProxy->GetComponentTransform().TransformPosition(PelvisTransform.GetLocation()), 5.f, 16, FColor::Orange)
453 Если (bPoseNeedsToBeRotated && bPullPelvisDown)
456   Объявляет — FVector PelvisOffset = PelvisTransform.GetLocation() - InitialPelvisLocation;
458   Объявляет — bool bCheckForLegOverextension = true;
459   Объявляет — int32 NumIterations = 0;
460   Цикл с условием — while (bCheckForLegOverextension && (NumIterations++ < 4))
462     Записывает в bCheckForLegOverextension значение false
463     Перебор — for (auto& FootData : FeetData)
465       Объявляет — const FVector HipLocation = Output.Pose.GetComponentSpaceTransform(FootData.HipBoneIndex).GetLocation();
466       Объявляет — const FVector FKFootLocation = Output.Pose.GetComponentSpaceTransform(FootData.FKFootBoneIndex).GetLocation();
468       Объявляет — const float OriginalLegLength = (HipLocation - FKFootLocation).Size();
469       Объявляет — const FVector IKFootToAdjustedHip = HipLocation + PelvisOffset - FootData.IKFootTransform.GetLocation();
470       Объявляет — const float DistanceToIKTarget = IKFootToAdjustedHip.Size();
473       Если (DistanceToIKTarget > OriginalLegLength)
475         Объявляет — FVector NewHipLocation = FootData.IKFootTransform.GetLocation() + IKFootToAdjustedHip.GetSafeNormal() * OriginalLegLength;
477         Записывает в PelvisOffset значение NewHipLocation - HipLocation
482         Записывает в bCheckForLegOverextension значение true
488   Вызывает PelvisTransform.SetLocation(InitialPelvisLocation + PelvisOffset)
490   Ветка препроцессора — #if ENABLE_ANIM_DEBUG
491     Если (bShowDebug)
493       Объявляет — const FVector PelvisWorldLoc = MyAnimInstanceProxy->GetComponentTransform().TransformPosition(PelvisTransform.GetLocation());
494       Вызывает MyAnimInstanceProxy->AnimDrawDebugSphere(PelvisWorldLoc, 5.f, 16, FColor::Emerald)
500 Если (bKeepMeshInsideOfCapsule)
503   Объявляет — FVector PelvisOffset = PelvisTransform.GetLocation() - PelvisLocationBeforeInterp;
504   Если (!PelvisOffset.IsNearlyZero())
506     Объявляет — FVector ProjectedPelvisOffset = FVector::VectorPlaneProject(PelvisOffset, FloorNormal);
509     Вызывает PelvisTransform.AddToTranslation(-ProjectedPelvisOffset)
511     Перебор — for (FSlopeWarpingFootData& FootData : FeetData)
513       Вызывает FootData.IKFootTransform.AddToTranslation(-ProjectedPelvisOffset)
516     Вызывает IKFootRootTransform.AddToTranslation(-ProjectedPelvisOffset)
521 Если (true)
523   Объявляет — FVector PelvisOffset = PelvisTransform.GetLocation() - PelvisLocationBeforeInterp;
524   Вызывает PelvisOffsetInterpolator.Update(PelvisOffset, CachedDeltaTime)
525   Вызывает PelvisTransform.SetLocation(PelvisLocationBeforeInterp + PelvisOffsetInterpolator.GetPosition())
527   Ветка препроцессора — #if ENABLE_ANIM_DEBUG
528     Если (bShowDebug)
530       Объявляет — const FVector PelvisWorldLoc = MyAnimInstanceProxy->GetComponentTransform().TransformPosition(PelvisTransform.GetLocation());
531       Вызывает MyAnimInstanceProxy->AnimDrawDebugSphere(PelvisWorldLoc, 5.f, 16, FColor::Purple)
536 Объявляет — const bool bPelvisInterpolated = !PelvisOffsetInterpolator.GetPosition().IsNearlyZero(KINDA_SMALL_NUMBER);
539 Объявляет — const bool bNeedsToAdjustHips = (bPelvisInterpolated || bPoseNeedsToBeRotated);
540 Если (bNeedsToAdjustHips)
542   Объявляет — const FVector PelvisOffset = (PelvisTransform.GetLocation() - InitialPelvisLocation);
543   Перебор — for (auto& FootData : FeetData)
545     Объявляет — const FTransform HipTransform = Output.Pose.GetComponentSpaceTransform(FootData.HipBoneIndex);
546     Объявляет — const FTransform FKFootTransform = Output.Pose.GetComponentSpaceTransform(FootData.FKFootBoneIndex);
547     Объявляет — FTransform AdjustedHipTransform = HipTransform;
549     Вызывает AdjustedHipTransform.AddToTranslation(PelvisOffset)
551     Объявляет — const FVector InitialDir = (FKFootTransform.GetLocation() - HipTransform.GetLocation()).GetSafeNormal();
552     Объявляет — const FVector TargetDir = (FootData.IKFootTransform.GetLocation() - AdjustedHipTransform.GetLocation()).GetSafeNormal();
554     Ветка препроцессора — #if ENABLE_ANIM_DEBUG
555       Если (bShowDebug)
557         Объявляет — const FTransform SkelTM = MyAnimInstanceProxy->GetComponentTransform();
558         Вызывает MyAnimInstanceProxy->AnimDrawDebugLine(SkelTM.TransformPosition(HipTransform.GetLocation()), SkelTM.TransformPosition(FKFootTransform.GetLocation()), FColor::Red)
559         Вызывает MyAnimInstanceProxy->AnimDrawDebugLine(SkelTM.TransformPosition(AdjustedHipTransform.GetLocation()), SkelTM.TransformPosition(FootData.IKFootTransform.GetLocation()), FColor::Green)
563     Если (!InitialDir.IsNearlyZero() && !TargetDir.IsNearlyZero())
566       Объявляет — const FQuat DeltaRotation = FQuat::FindBetweenNormals(InitialDir, TargetDir);
569       Вызывает AdjustedHipTransform.SetRotation(DeltaRotation * AdjustedHipTransform.GetRotation())
570       Вызывает AdjustedHipTransform.NormalizeRotation()
573       Если (ensureMsgf(AdjustedHipTransform.ContainsNaN() == false, TEXT("FAnimNode_SlopeWarping, Outgoing AdjustedHipTransform contains NaN (%s)"), *AdjustedHipTransform.ToString()))
575         Вызывает OutBoneTransforms.Add(FBoneTransform(FootData.HipBoneIndex, AdjustedHipTransform))
580       Объявляет — const float FKLength = FVector::Dist(FKFootTransform.GetLocation(), HipTransform.GetLocation());
581       Объявляет — const float IKLength = FVector::Dist(FootData.IKFootTransform.GetLocation(), AdjustedHipTransform.GetLocation());
582       Если (IKLength > FKLength)
584         Вызывает FootData.IKFootTransform.SetLocation(AdjustedHipTransform.GetLocation() + TargetDir * FKLength)
594 Если (bPoseNeedsToBeRotated)
596   Если (ensureMsgf(IKFootRootTransform.ContainsNaN() == false, TEXT("FAnimNode_SlopeWarping, Outgoing IKFootRootTransform contains NaN (%s)"), *IKFootRootTransform.ToString()))
598     Вызывает OutBoneTransforms.Add(FBoneTransform(IKFootRootBoneIndex, IKFootRootTransform))
602 Если (bHasFloorOffset)
604   Объявляет — const FCompactPoseBoneIndex RootBoneIndex(0);
605   Объявляет — FTransform RootBoneTransform(Output.Pose.GetComponentSpaceTransform(RootBoneIndex));
606   Вызывает RootBoneTransform.AddToTranslation(FloorOffset)
608   Если (ensureMsgf(RootBoneTransform.ContainsNaN() == false, TEXT("FAnimNode_SlopeWarping, Outgoing RootBoneTransform contains NaN (%s)"), *RootBoneTransform.ToString()))
610     Вызывает OutBoneTransforms.Add(FBoneTransform(RootBoneIndex, RootBoneTransform))
614 Если (bPoseNeedsToBeRotated || bPelvisInterpolated)
616   Если (ensureMsgf(PelvisTransform.ContainsNaN() == false, TEXT("FAnimNode_SlopeWarping, Outgoing PelvisTransform contains NaN (%s)"), *PelvisTransform.ToString()))
618     Вызывает OutBoneTransforms.Add(FBoneTransform(PelvisBoneIndex, PelvisTransform))
622 Ветка препроцессора — #if ENABLE_ANIM_DEBUG
623   Если (bShowDebug)
625     Объявляет — FVector PelvisWorldLoc = MyAnimInstanceProxy->GetComponentTransform().TransformPosition(PelvisTransform.GetLocation());
626     Вызывает MyAnimInstanceProxy->AnimDrawDebugSphere(PelvisWorldLoc, 5.f, 16, FColor::Blue)
630 Если (bPoseNeedsToBeRotated)
632   Перебор — for (auto& FootData : FeetData)
634     Если (ensureMsgf(FootData.IKFootTransform.ContainsNaN() == false, TEXT("FAnimNode_SlopeWarping, Outgoing FootData.IKFootTransform contains NaN (%s)"), *FootData.IKFootTransform.ToString()))
636       Вызывает OutBoneTransforms.Add(FBoneTransform(FootData.IKFootBoneIndex, FootData.IKFootTransform))
639     Ветка препроцессора — #if ENABLE_ANIM_DEBUG
640       Если (bShowDebug)
642         Объявляет — FVector IKFootWorldLocation = MyAnimInstanceProxy->GetComponentTransform().TransformPosition(FootData.IKFootTransform.GetLocation());
643         Вызывает MyAnimInstanceProxy->AnimDrawDebugSphere(IKFootWorldLocation, 5.f, 16, FColor::Blue)
649 Ветка препроцессора — #if ENABLE_ANIM_DEBUG
650   Если (bShowDebug)
652     Объявляет — FVector FinalCentroidLoc = GetFootIKCentroid(FeetData);
653     Объявляет — FVector CentroidWorldLoc = MyAnimInstanceProxy->GetComponentTransform().TransformPosition(FinalCentroidLoc);
654     Вызывает MyAnimInstanceProxy->AnimDrawDebugSphere(CentroidWorldLoc, 5.f, 4, FColor::Blue)
661 Вызывает OutBoneTransforms.Sort(FCompareBoneTransformIndex())
664 Записывает в CachedDeltaTime значение 0.f
```

<a id="sym-34085"></a>

## FAnimNode_SlopeWarping::IsValidToEvaluate

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_SlopeWarping.cpp, строка 667 · function

```
bool FAnimNode_SlopeWarping::IsValidToEvaluate(const USkeleton * Skeleton,const FBoneContainer & RequiredBones)
```

AST · строки 667–671

```
669 Объявляет — const bool bIsEnabled = (CVarSlopeWarpingEnable.GetValueOnAnyThread() == 1);
670 Возвращает MyMovementComponent && bIsEnabled && (IKFootRootBone.GetCompactPoseIndex(RequiredBones) != INDEX_NONE) && (PelvisBone.GetCompactPoseIndex(RequiredBones) != INDEX_NONE) && (FeetData.Num() > 0)
```

<a id="sym-34086"></a>

## FindHipBoneIndex

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_SlopeWarping.cpp, строка 673 · function

```
FCompactPoseBoneIndex FindHipBoneIndex(const FCompactPoseBoneIndex & InFootBoneIndex,const int32 & NumBonesInLimb,const FBoneContainer & RequiredBones)
```

AST · строки 673–689

```
675 Объявляет — FCompactPoseBoneIndex BoneIndex = InFootBoneIndex;
676 Если (BoneIndex != INDEX_NONE)
678   Объявляет — FCompactPoseBoneIndex ParentBoneIndex = RequiredBones.GetParentBoneIndex(BoneIndex);
680   Объявляет — int32 NumIterations = NumBonesInLimb;
681   Цикл с условием — while ((NumIterations-- > 0) && (ParentBoneIndex != INDEX_NONE))
683     Записывает в BoneIndex значение ParentBoneIndex
684     Записывает в ParentBoneIndex значение RequiredBones.GetParentBoneIndex(BoneIndex)
685   Операция — ;
688 Возвращает BoneIndex
```

<a id="sym-34087"></a>

## SetBoneIndexAndLocalTransformFromSocket

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_SlopeWarping.cpp, строка 692 · function

```
void SetBoneIndexAndLocalTransformFromSocket(const FName & InSocketName,const USkeletalMeshComponent & SkelMeshComp,const FBoneContainer & RequiredBones,FCompactPoseBoneIndex & OutBoneIndex,FTransform & OutLocalTransform)
```

AST · строки 692–703

```
694 Если (InSocketName != NAME_None)
696   Объявляет — const USkeletalMeshSocket* SkelMeshSocket = SkelMeshComp.GetSocketByName(InSocketName);
697   Если (SkelMeshSocket)
699     Записывает в OutBoneIndex значение RequiredBones.MakeCompactPoseIndex(FMeshPoseBoneIndex(RequiredBones.GetPoseBoneIndexForBoneName(SkelMeshSocket->BoneName)))
700     Записывает в OutLocalTransform значение SkelMeshSocket->GetSocketLocalTransform()
```

<a id="sym-34088"></a>

## FAnimNode_SlopeWarping::InitializeBoneReferences

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_SlopeWarping.cpp, строка 705 · function

```
void FAnimNode_SlopeWarping::InitializeBoneReferences(const FBoneContainer & RequiredBones)
```

AST · строки 705–731

```
707 Вызывает IKFootRootBone.Initialize(RequiredBones)
709 Вызывает PelvisBone.Initialize(RequiredBones)
711 Вызывает FeetData.Reset()
712 Вызывает check(MySkelMeshComponent)
713 Перебор — for (auto& FootDef : FeetDefinitions)
715   Вызывает FootDef.IKFootBone.Initialize(RequiredBones)
716   Вызывает FootDef.FKFootBone.Initialize(RequiredBones)
718   Объявляет — FSlopeWarpingFootData FootData;
719   Записывает в FootData.IKFootBoneIndex значение FootDef.IKFootBone.GetCompactPoseIndex(RequiredBones)
720   Записывает в FootData.FKFootBoneIndex значение FootDef.FKFootBone.GetCompactPoseIndex(RequiredBones)
721   Записывает в FootData.HipBoneIndex значение FindHipBoneIndex(FootData.FKFootBoneIndex, FMath::Max(FootDef.NumBonesInLimb, 1), RequiredBones)
723   Если ((FootData.IKFootBoneIndex != INDEX_NONE) && (FootData.FKFootBoneIndex != INDEX_NONE) && (FootData.HipBoneIndex != INDEX_NONE))
727     Записывает в FootData.FootDefinitionPtr значение &FootDef
728     Вызывает FeetData.Add(FootData)
```

<a id="sym-34089"></a>

## FAnimNode_Steering::UpdateInternal

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_Steering.cpp, строка 24 · function

```
void FAnimNode_Steering::UpdateInternal(const FAnimationUpdateContext & Context)
```

AST · строки 24–36

```
26 Вызывает FAnimNode_SkeletalControlBase::UpdateInternal(Context)
28 Если (UE::AnimationWarping::FRootOffsetProvider* RootOffsetProvider = Context.GetMessage<UE::AnimationWarping::FRootOffsetProvider>())
30   Записывает в RootBoneTransform значение RootOffsetProvider->GetRootTransform()
32 Иначе
34   Записывает в RootBoneTransform значение Context.AnimInstanceProxy->GetComponentTransform()
```

<a id="sym-34090"></a>

## FAnimNode_Steering::Initialize_AnyThread

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_Steering.cpp, строка 38 · function

```
void FAnimNode_Steering::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

AST · строки 38–42

```
40 Вызывает FAnimNode_SkeletalControlBase::Initialize_AnyThread(Context)
41 Записывает в AngularVelocity значение FVector::ZeroVector
```

<a id="sym-34091"></a>

## FAnimNode_Steering::GatherDebugData

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_Steering.cpp, строка 44 · function

```
void FAnimNode_Steering::GatherDebugData(FNodeDebugData & DebugData)
```

AST с фрагментами · строки 44–55

```
46 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(GatherDebugData)
48 Объявляет — FString DebugLine = DebugData.GetNodeName(this);
50 Обновляет DebugLine операцией += с FString::Printf(TEXT("Alpha:%.3f"), Alpha )
54 Вызывает ComponentPose.GatherDebugData(DebugData)
```

<a id="sym-34092"></a>

## FAnimNode_Steering::EvaluateSkeletalControl_AnyThread

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_Steering.cpp, строка 57 · function

```
void FAnimNode_Steering::EvaluateSkeletalControl_AnyThread(FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

AST с фрагментами · строки 57–174

```
59 Объявляет — const float DeltaSeconds = Output.AnimInstanceProxy->GetDeltaSeconds();
61 Если (DeltaSeconds > 0.f)
63   Если (Alpha > 0.0f && bAnimNodeSteeringEnabled)
65     Объявляет — const UE::Anim::IAnimRootMotionProvider* RootMotionProvider = UE::Anim::IAnimRootMotionProvider::Get();
66     Вызывает ensureMsgf(RootMotionProvider, TEXT("Steering expected a valid root motion delta provider interface."))
68     Если (RootMotionProvider)
70       Объявляет — FTransform ThisFrameRootMotionTransform = FTransform::Identity;
71       Если (RootMotionProvider->ExtractRootMotion(Output.CustomAttributes, ThisFrameRootMotionTransform))
73         Объявляет — float CurrentSpeed = ThisFrameRootMotionTransform.GetTranslation().Length() / DeltaSeconds;
74         Если (CurrentSpeed > DisableSteeringBelowSpeed)
76           Объявляет — FQuat RootBoneRotation = RootBoneTransform.GetRotation();
78           Вызывает UE_VLOG_ARROW(Output.AnimInstanceProxy->GetAnimInstanceObject(), "Steering", Display, RootBoneTransform.GetLocation(), RootBoneTransform.GetLocation() + RootBoneRotation.GetRightVector() * 90, FColor::Green, TEXT(""))
83           Вызывает UE_VLOG_ARROW(Output.AnimInstanceProxy->GetAnimInstanceObject(), "Steering", Display, RootBoneTransform.GetLocation(), RootBoneTransform.GetLocation() + TargetOrientation.GetRightVector() * 100, FColor::Blue, TEXT(""))
88           Объявляет — FQuat DeltaToTargetOrientation = RootBoneRotation.Inverse() * TargetOrientation;
90           Если (AnimatedTargetTime > 0)
92             Если (UAnimSequenceBase* AnimSequence = Cast<UAnimSequenceBase>(CurrentAnimAsset))
94               Объявляет — FTransform PredictedRootMotionTransform;
95               Если (bMirrored && MirrorDataTable)
97                 Записывает в PredictedRootMotionTransform значение UE::Anim::ExtractRootMotionFromAnimationAsset(AnimSequence, MirrorDataTable, CurrentAnimAssetTime, AnimatedTargetTime, AnimSequence->bLoop)
99               Иначе
101                 Объявляет — const FAnimExtractContext Context(static_cast<double>(CurrentAnimAssetTime), true, FDeltaTimeRecord(AnimatedTargetTime), AnimSequence->bLoop);
102                 Записывает в PredictedRootMotionTransform значение AnimSequence->ExtractRootMotion(Context)
105               Объявляет — FQuat PredictedRootMotionQuat = PredictedRootMotionTransform.GetRotation();
106               Объявляет — FRotator PredictedRootMotionRot = FRotator(PredictedRootMotionQuat);
107               Объявляет — float PredictedRootMotionYaw = PredictedRootMotionRot.Yaw;
109               Если (fabs(PredictedRootMotionYaw) > RootMotionThreshold)
111                 Вызывает UE_VLOG_ARROW(Output.AnimInstanceProxy->GetAnimInstanceObject(), "Steering", Display, RootBoneTransform.GetLocation(), RootBoneTransform.GetLocation() + (PredictedRootMotionQuat * RootBoneRotation).GetRightVector() * 100, FColor::Orange, TEXT(""))
116                 Объявляет — float YawToTargetOrientation = FRotator(DeltaToTargetOrientation).Yaw;
119                 Если (PredictedRootMotionYaw - YawToTargetOrientation > 180)
121                   Обновляет YawToTargetOrientation операцией += с 360
123                 Иначе
123                   Если (YawToTargetOrientation - PredictedRootMotionYaw > 180)
125                     Обновляет YawToTargetOrientation операцией -= с 360
128                 Объявляет — float Ratio = YawToTargetOrientation / PredictedRootMotionYaw ;
129                 Записывает в Ratio значение FMath::Clamp(Ratio, MinScaleRatio, MaxScaleRatio)
132                 Записывает в Ratio значение FMath::Lerp(1.0f, Ratio, Alpha)
134                 Объявляет — FRotator ThisFrameRootMotionRotator(ThisFrameRootMotionTransform.GetRotation());
135                 Обновляет ThisFrameRootMotionRotator.Yaw операцией *= с Ratio
136                 Вызывает ThisFrameRootMotionTransform.SetRotation(FQuat(ThisFrameRootMotionRotator))
139                 Обновляет PredictedRootMotionRot.Yaw операцией *= с Ratio
140                 Записывает в PredictedRootMotionQuat значение PredictedRootMotionRot.Quaternion()
142                 Записывает в DeltaToTargetOrientation значение PredictedRootMotionQuat.Inverse() * RootBoneRotation.Inverse() * TargetOrientation
147           Если (CurrentSpeed > DisableAdditiveBelowSpeed)
150             Объявляет — FQuat LinearCorrection = FQuat::Identity;
151             Фрагмент с неоднозначным синтаксисом — SpringMath::CriticalSpringDamperQuat(IN OUT LinearCorrection, IN OUT AngularVelocity, DeltaToTargetOrientation, SpringMath::HalfLifeToSmoothingTime(ProceduralTargetTime), DeltaSeconds)
151             Операция — ;
153             Вызывает UE_VLOG_ARROW(Output.AnimInstanceProxy->GetAnimInstanceObject(), "Steering", Display, RootBoneTransform.GetLocation(), RootBoneTransform.GetLocation() + (RootBoneTransform.GetRotation() * LinearCorrection).GetRightVector() * 120, FColor::Magenta, TEXT(""))
158             Объявляет — FQuat ThisFrameRotation = ThisFrameRootMotionTransform.GetRotation() * LinearCorrection;
160             Вызывает UE_VLOG_ARROW(Output.AnimInstanceProxy->GetAnimInstanceObject(), "Steering", Display, RootBoneTransform.GetLocation(), RootBoneTransform.GetLocation() + (RootBoneTransform.GetRotation() * ThisFrameRotation).GetRightVector() * 140, FColor::Red, TEXT(""))
165             Вызывает ThisFrameRootMotionTransform.SetRotation(FQuat::Slerp(ThisFrameRootMotionTransform.GetRotation(), ThisFrameRotation, Alpha))
168           Вызывает RootMotionProvider->OverrideRootMotion(ThisFrameRootMotionTransform, Output.CustomAttributes)
```

<a id="sym-34093"></a>

## FAnimNode_StrideWarping::GatherDebugData

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_StrideWarping.cpp, строка 19 · function

```
void FAnimNode_StrideWarping::GatherDebugData(FNodeDebugData & DebugData)
```

AST с фрагментами · строки 19–48

```
21 Объявляет — FString DebugLine = DebugData.GetNodeName(this);
22 Ветка препроцессора — #if ENABLE_ANIM_DEBUG
23   Если (CVarAnimNodeStrideWarpingVerbose.GetValueOnAnyThread() == 1)
25     Обновляет DebugLine операцией += с FString::Printf(TEXT("\n - Evaluation Mode: (%s)"), Mode == EWarpingEvaluationMode::Graph ? TEXT("Graph") : TEXT("Manual"))
26     Обновляет DebugLine операцией += с FString::Printf(TEXT("\n - Stride Scale: (%.3fd)"), ActualStrideScale)
27     Обновляет DebugLine операцией += с FString::Printf(TEXT("\n - Stride Direction: (%s)"), *(ActualStrideDirection.ToCompactString()))
28     Если (Mode == EWarpingEvaluationMode::Graph)
30       Обновляет DebugLine операцией += с FString::Printf(TEXT("\n - Locomotion Speed: (%.3fd)"), LocomotionSpeed)
31       Ветка препроцессора — #if WITH_EDITORONLY_DATA
32         Обновляет DebugLine операцией += с FString::Printf(TEXT("\n - Root Motion Delta Attribute Found: %s)"), (bFoundRootMotionAttribute) ? TEXT("true") : TEXT("false"))
33         Обновляет DebugLine операцией += с FString::Printf(TEXT("\n - Root Motion Direction: (%s)"), *(CachedRootMotionDeltaTranslation.GetSafeNormal().ToCompactString()))
34         Обновляет DebugLine операцией += с FString::Printf(TEXT("\n - Root Motion Speed: (%.3fd)"), CachedRootMotionDeltaSpeed)
36       Обновляет DebugLine операцией += с FString::Printf(TEXT("\n - Min Root Motion Speed Threshold: (%.3fd)"), MinRootMotionSpeedThreshold)
38     Обновляет DebugLine операцией += с FString::Printf(TEXT("\n - Floor Normal: (%s)"), *(FloorNormalDirection.Value.ToCompactString()))
39     Обновляет DebugLine операцией += с FString::Printf(TEXT("\n - Gravity Direction: (%s)"), *(GravityDirection.Value.ToCompactString()))
41   Фрагмент с неоднозначным синтаксисом — else
44 Обновляет DebugLine операцией += с FString::Printf(TEXT("(Stride Scale: %.3fd, Direction: %s)"), ActualStrideScale, *(ActualStrideDirection.ToCompactString()))
46 Вызывает DebugData.AddDebugItem(DebugLine)
47 Вызывает ComponentPose.GatherDebugData(DebugData)
```

<a id="sym-34094"></a>

## FAnimNode_StrideWarping::Initialize_AnyThread

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_StrideWarping.cpp, строка 50 · function

```
void FAnimNode_StrideWarping::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

AST · строки 50–62

```
52 Вызывает FAnimNode_SkeletalControlBase::Initialize_AnyThread(Context)
54 Записывает в AnimInstanceProxy значение Context.AnimInstanceProxy
55 Вызывает StrideScaleModifierState.Reinitialize()
56 Записывает в ActualStrideDirection значение FVector::ForwardVector
57 Записывает в ActualStrideScale значение 1.f
58 Ветка препроцессора — #if WITH_EDITORONLY_DATA
59   Записывает в CachedRootMotionDeltaTranslation значение FVector::ZeroVector
60   Записывает в CachedRootMotionDeltaSpeed значение 0.f
```

<a id="sym-34095"></a>

## FAnimNode_StrideWarping::UpdateInternal

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_StrideWarping.cpp, строка 64 · function

```
void FAnimNode_StrideWarping::UpdateInternal(const FAnimationUpdateContext & Context)
```

AST · строки 64–68

```
66 Вызывает FAnimNode_SkeletalControlBase::UpdateInternal(Context)
67 Записывает в CachedDeltaTime значение Context.GetDeltaTime()
```

<a id="sym-34096"></a>

## FAnimNode_StrideWarping::EvaluateSkeletalControl_AnyThread

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_StrideWarping.cpp, строка 70 · function

```
void FAnimNode_StrideWarping::EvaluateSkeletalControl_AnyThread(FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

Текст тела в диапазоне Ctags · строки 70–422

```
72 Строка реализации — SCOPE_CYCLE_COUNTER(STAT_StrideWarping_Eval);
73 Строка реализации — check(OutBoneTransforms.IsEmpty());
75 Строка реализации — const FVector PreviousStrideDirection = ActualStrideDirection;
76 Строка реализации — ActualStrideDirection = StrideDirection;
77 Строка реализации — ActualStrideScale = StrideScale;
79 Строка реализации — bool bGraphDrivenWarping = false;
80 Строка реализации — const UE::Anim::IAnimRootMotionProvider* RootMotionProvider = UE::Anim::IAnimRootMotionProvider::Get();
82 Условие в исходнике — if (Mode == EWarpingEvaluationMode::Graph)
84 Строка реализации — bGraphDrivenWarping = !!RootMotionProvider;
85 Условие в исходнике — if (!bGraphDrivenWarping)
87 Строка реализации — UE_LOGF(LogAnimation, Error, "FAnimNode_StrideWarping, Graph-driven mode expected a valid root motion delta provider interface");
88 Возвращает — return;
92 Условие в исходнике — if (!bGraphDrivenWarping)
95 Условие в исходнике — if (StrideDirection.ContainsNaN())
97 Строка реализации — UE_LOGF(LogAnimation, Error, "Invalid stride direction in FAnimNode_StrideWarping");
98 Возвращает — return;
101 Условие в исходнике — if (!FMath::IsFinite(StrideScale))
103 Строка реализации — UE_LOGF(LogAnimation, Error, "Invalid stride scale in FAnimNode_StrideWarping");
104 Возвращает — return;
108 Строка реализации — FTransform RootMotionTransformDelta = FTransform::Identity;
109 Директива препроцессора — #if WITH_EDITORONLY_DATA
110 Строка реализации — bFoundRootMotionAttribute = false;
111 Директива препроцессора — #else
112 Строка реализации — FVector CachedRootMotionDeltaTranslation = FVector::ZeroVector;
113 Директива препроцессора — #endif
114 Условие в исходнике — if (bGraphDrivenWarping)
117 Строка реализации — bGraphDrivenWarping = RootMotionProvider->ExtractRootMotion(Output.CustomAttributes, RootMotionTransformDelta);
118 Условие в исходнике — if (bGraphDrivenWarping)
120 Строка реализации — CachedRootMotionDeltaTranslation = RootMotionTransformDelta.GetTranslation();
122 Строка реализации — ActualStrideDirection = CachedRootMotionDeltaTranslation.GetSafeNormal(UE_SMALL_NUMBER, PreviousStrideDirection);
123 Директива препроцессора — #if WITH_EDITORONLY_DATA
125 Строка реализации — bFoundRootMotionAttribute = true;
126 Директива препроцессора — #endif
129 Альтернативная ветвь — else if (bDisableIfMissingRootMotion)
131 Возвращает — return;
135 Строка реализации — const FBoneContainer& RequiredBones = Output.Pose.GetPose().GetBoneContainer();
136 Строка реализации — const FTransform IKFootRootTransform = Output.Pose.GetComponentSpaceTransform(IKFootRootBone.GetCompactPoseIndex(RequiredBones));
137 Строка реализации — FVector ResolvedFloorNormal = FloorNormalDirection.AsComponentSpaceDirection(AnimInstanceProxy, IKFootRootTransform);
138 Условие в исходнике — if (ResolvedFloorNormal.ContainsNaN())
140 Строка реализации — UE_LOGF(LogAnimation, Error, "FAnimNode_StrideWarping, Resolved FloorNormal contains NaN (%ls); falling back to UpVector", *ResolvedFloorNormal.ToCompactString());
141 Строка реализации — ResolvedFloorNormal = FVector::UpVector;
143 Строка реализации — FVector ResolvedGravityDirection = GravityDirection.AsComponentSpaceDirection(AnimInstanceProxy, IKFootRootTransform);
144 Условие в исходнике — if (ResolvedGravityDirection.ContainsNaN())
146 Строка реализации — UE_LOGF(LogAnimation, Error, "FAnimNode_StrideWarping, Resolved GravityDirection contains NaN (%ls); falling back to DownVector", *ResolvedGravityDirection.ToCompactString());
147 Строка реализации — ResolvedGravityDirection = FVector::DownVector;
150 Условие в исходнике — if (bOrientStrideDirectionUsingFloorNormal)
152 Строка реализации — const FVector StrideWarpingAxis = ResolvedFloorNormal ^ ActualStrideDirection;
153 Строка реализации — ActualStrideDirection = StrideWarpingAxis ^ ResolvedFloorNormal;
156 Директива препроцессора — #if ENABLE_ANIM_DEBUG
157 Строка реализации — bool bDebugging = false;
158 Директива препроцессора — #if WITH_EDITORONLY_DATA
159 Строка реализации — bDebugging = bDebugging || bEnableDebugDraw;
160 Директива препроцессора — #else
161 Строка реализации — constexpr float DebugDrawScale = 1.f;
162 Директива препроцессора — #endif
163 Строка реализации — bDebugging = bDebugging || CVarAnimNodeStrideWarpingDebug.GetValueOnAnyThread() == 1;
164 Условие в исходнике — if (bDebugging)
167 Строка реализации — AnimInstanceProxy->AnimDrawDebugDirectionalArrow(
168 Строка реализации — AnimInstanceProxy->GetComponentTransform().TransformPosition(IKFootRootTransform.GetLocation()),
169 Строка реализации — AnimInstanceProxy->GetComponentTransform().TransformPosition(IKFootRootTransform.GetLocation() + ResolvedFloorNormal * 25.f * DebugDrawScale),
170 Строка реализации — 40.f * DebugDrawScale, FColor::Blue, false, 0.f, 2.f * DebugDrawScale);
172 Директива препроцессора — #endif
175 Цикл — for (auto& Foot : FootData)
177 Строка реализации — Foot.IKFootBoneTransform = Output.Pose.GetComponentSpaceTransform(Foot.IKFootBoneIndex);
178 Директива препроцессора — #if ENABLE_ANIM_DEBUG
179 Условие в исходнике — if (bDebugging
180 Директива препроцессора — #if WITH_EDITORONLY_DATA
181 Строка реализации — && bDebugDrawIKFootOrigin
182 Директива препроцессора — #endif
183 Строка реализации — )
185 Строка реализации — const FVector FootWorldLocation = AnimInstanceProxy->GetComponentTransform().TransformPosition(Foot.IKFootBoneTransform.GetLocation());
186 Строка реализации — AnimInstanceProxy->AnimDrawDebugSphere(FootWorldLocation, 8.f * DebugDrawScale, 16, FColor::Red);
188 Директива препроцессора — #endif
191 Условие в исходнике — if (bGraphDrivenWarping)
193 Директива препроцессора — #if WITH_EDITORONLY_DATA
194 Строка реализации — CachedRootMotionDeltaSpeed = !FMath::IsNearlyZero(CachedDeltaTime) ? (CachedRootMotionDeltaTranslation.Size() / CachedDeltaTime) : 0.f;
195 Директива препроцессора — #else
196 Строка реализации — const float CachedRootMotionDeltaSpeed = !FMath::IsNearlyZero(CachedDeltaTime) ? (CachedRootMotionDeltaTranslation.Size() / CachedDeltaTime) : 0.f;
197 Директива препроцессора — #endif
199 Условие в исходнике — if (CachedRootMotionDeltaSpeed <= MinRootMotionSpeedThreshold || FMath::IsNearlyZero(CachedRootMotionDeltaSpeed))
203 Строка реализации — ActualStrideScale = 1.0f;
205 Альтернативная ветвь — else
209 Строка реализации — ActualStrideScale = LocomotionSpeed / CachedRootMotionDeltaSpeed;
214 Строка реализации — ActualStrideScale = StrideScaleModifierState.ApplyTo(StrideScaleModifier, ActualStrideScale, CachedDeltaTime);
215 Условие в исходнике — if (!FMath::IsFinite(ActualStrideScale))
217 Строка реализации — UE_LOGF(LogAnimation, Error, "FAnimNode_StrideWarping, ActualStrideScale is non-finite (%f); falling back to 1.0", ActualStrideScale);
218 Строка реализации — ActualStrideScale = 1.0f;
221 Условие в исходнике — if (bGraphDrivenWarping)
224 Строка реализации — RootMotionTransformDelta.ScaleTranslation(ActualStrideScale);
225 Строка реализации — const bool bRootMotionOverridden = RootMotionProvider->OverrideRootMotion(RootMotionTransformDelta, Output.CustomAttributes);
226 Условие в исходнике — if (!bRootMotionOverridden)
228 Строка реализации — UE_LOGF(LogAnimation, Error, "FAnimNode_StrideWarping, Graph-driven mode expected a root motion delta to be present in the attribute stream prior to warping/overriding it");
229 Возвращает — return;
234 Цикл — for (auto& Foot : FootData)
237 Строка реализации — const FVector IKFootLocation = Foot.IKFootBoneTransform.GetLocation();
238 Строка реализации — const FVector ThighBoneLocation = Output.Pose.GetComponentSpaceTransform(Foot.ThighBoneIndex).GetLocation();
242 Строка реализации — const FVector StrideWarpingPlaneOrigin = (FMath::Abs(ResolvedGravityDirection | ResolvedFloorNormal) > DELTA) ? FMath::LinePlaneIntersection(ThighBoneLocation, ThighBoneLocation + ResolvedGravityDirection, IKFootLocation, ResolvedFloorNormal) : IKFootLocation;
245 Строка реализации — const FVector ScaleOrigin = FVector::PointPlaneProject(IKFootLocation, StrideWarpingPlaneOrigin, ActualStrideDirection);
248 Строка реализации — const FVector WarpedLocation = ScaleOrigin + (IKFootLocation - ScaleOrigin) * ActualStrideScale;
249 Строка реализации — check(!WarpedLocation.ContainsNaN());
250 Строка реализации — Foot.IKFootBoneTransform.SetLocation(WarpedLocation);
252 Директива препроцессора — #if ENABLE_ANIM_DEBUG
253 Условие в исходнике — if (bDebugging
254 Директива препроцессора — #if WITH_EDITORONLY_DATA
255 Строка реализации — && bDebugDrawIKFootAdjustment
256 Директива препроцессора — #endif
257 Строка реализации — )
259 Строка реализации — const FVector FootWorldLocation = AnimInstanceProxy->GetComponentTransform().TransformPosition(Foot.IKFootBoneTransform.GetLocation());
260 Строка реализации — AnimInstanceProxy->AnimDrawDebugSphere(FootWorldLocation, 8.f * DebugDrawScale, 16, FColor::Green);
262 Строка реализации — const FVector ScaleOriginWorldLoc = AnimInstanceProxy->GetComponentTransform().TransformPosition(ScaleOrigin);
263 Строка реализации — AnimInstanceProxy->AnimDrawDebugSphere(ScaleOriginWorldLoc, 8.f * DebugDrawScale, 16, FColor::Yellow);
265 Директива препроцессора — #endif
268 Строка реализации — FVector PelvisOffset = FVector::ZeroVector;
269 Строка реализации — const FCompactPoseBoneIndex PelvisBoneIndex = PelvisBone.GetCompactPoseIndex(RequiredBones);
271 Строка реализации — FTransform PelvisTransform = Output.Pose.GetComponentSpaceTransform(PelvisBoneIndex);
272 Строка реализации — const FVector InitialPelvisLocation = PelvisTransform.GetLocation();
274 Строка реализации — TArray<float, TInlineAllocator<10>> FKFootDistancesToPelvis;
275 Строка реализации — FKFootDistancesToPelvis.Reserve(FootData.Num());
277 Строка реализации — TArray<FVector, TInlineAllocator<10>> IKFootLocations;
278 Строка реализации — IKFootLocations.Reserve(FootData.Num());
280 Цикл — for (auto& Foot : FootData)
282 Строка реализации — const FVector FKFootLocation = Output.Pose.GetComponentSpaceTransform(Foot.FKFootBoneIndex).GetLocation();
283 Строка реализации — FKFootDistancesToPelvis.Add(FVector::Dist(FKFootLocation, InitialPelvisLocation));
285 Строка реализации — const FVector IKFootLocation = Foot.IKFootBoneTransform.GetLocation();
286 Строка реализации — IKFootLocations.Add(IKFootLocation);
290 Строка реализации — PelvisTransform = PelvisIKFootSolver.Solve(PelvisTransform, FKFootDistancesToPelvis, IKFootLocations, CachedDeltaTime);
292 Директива препроцессора — #if ENABLE_ANIM_DEBUG
293 Условие в исходнике — if (bDebugging
294 Директива препроцессора — #if WITH_EDITORONLY_DATA
295 Строка реализации — && bDebugDrawPelvisAdjustment
296 Директива препроцессора — #endif
297 Строка реализации — )
300 Строка реализации — AnimInstanceProxy->AnimDrawDebugSphere(AnimInstanceProxy->GetComponentTransform().TransformPosition(InitialPelvisLocation), 8.f * DebugDrawScale, 16, FColor::Red);
301 Строка реализации — AnimInstanceProxy->AnimDrawDebugSphere(AnimInstanceProxy->GetComponentTransform().TransformPosition(PelvisTransform.GetLocation()), 8.f * DebugDrawScale, 16, FColor::Blue);
304 Условие в исходнике — if (bDebugging)
307 Строка реализации — AnimInstanceProxy->AnimDrawDebugDirectionalArrow(
308 Строка реализации — AnimInstanceProxy->GetComponentTransform().TransformPosition(InitialPelvisLocation),
309 Строка реализации — AnimInstanceProxy->GetComponentTransform().TransformPosition(InitialPelvisLocation + ActualStrideDirection * ActualStrideScale * 100.f * DebugDrawScale),
310 Строка реализации — 40.f * DebugDrawScale, FColor::Red, false, 0.f, 2.f * DebugDrawScale);
314 Строка реализации — TStringBuilder<1024> DebugLine;
316 Строка реализации — DebugLine.Appendf(TEXT("\n - Stride Scale: (%.3fd)"), ActualStrideScale);
317 Строка реализации — DebugLine.Appendf(TEXT("\n - Stride Direction: (%s)"), *(ActualStrideDirection.ToCompactString()));
319 Условие в исходнике — if (Mode == EWarpingEvaluationMode::Graph)
321 Строка реализации — DebugLine.Appendf(TEXT("\n - Locomotion Speed: (%.3fd)"), LocomotionSpeed);
323 Директива препроцессора — #if WITH_EDITORONLY_DATA
324 Условие в исходнике — if (bFoundRootMotionAttribute)
326 Строка реализации — DebugLine.Appendf(TEXT("\n - Root Motion: Direction(%s), Speed(%.3fd)"), *(CachedRootMotionDeltaTranslation.GetSafeNormal().ToCompactString()), CachedRootMotionDeltaSpeed);
328 Альтернативная ветвь — else
330 Строка реализации — DebugLine.Appendf(TEXT("\n - Root Motion: NO ATTRIBUTE FOUND"), *(ActualStrideDirection.ToCompactString()));
332 Директива препроцессора — #endif
334 Строка реализации — DebugLine.Appendf(TEXT("\n - Min Root Motion Speed Threshold: (%.3fd)"), MinRootMotionSpeedThreshold);
337 Строка реализации — AnimInstanceProxy->AnimDrawDebugInWorldMessage(DebugLine.ToString(), FVector::UpVector * 50.0f, FColor::Yellow, 1.f /*TextScale*/);
340 Директива препроцессора — #endif
342 Строка реализации — check(!PelvisTransform.ContainsNaN());
343 Строка реализации — OutBoneTransforms.Add(FBoneTransform(PelvisBoneIndex, PelvisTransform));
346 Строка реализации — PelvisOffset = (PelvisTransform.GetLocation() - InitialPelvisLocation);
349 Условие в исходнике — if (bCompensateIKUsingFKThighRotation)
351 Цикл — for (auto& Foot : FootData)
353 Строка реализации — const FTransform ThighTransform = Output.Pose.GetComponentSpaceTransform(Foot.ThighBoneIndex);
354 Строка реализации — const FTransform FKFootTransform = Output.Pose.GetComponentSpaceTransform(Foot.FKFootBoneIndex);
356 Строка реализации — FTransform AdjustedThighTransform = ThighTransform;
357 Строка реализации — AdjustedThighTransform.AddToTranslation(PelvisOffset);
359 Строка реализации — const FVector InitialDir = (FKFootTransform.GetLocation() - ThighTransform.GetLocation()).GetSafeNormal();
360 Строка реализации — const FVector TargetDir = (Foot.IKFootBoneTransform.GetLocation() - AdjustedThighTransform.GetLocation()).GetSafeNormal();
362 Директива препроцессора — #if ENABLE_ANIM_DEBUG
363 Условие в исходнике — if (bDebugging
364 Директива препроцессора — #if WITH_EDITORONLY_DATA
365 Строка реализации — && bDebugDrawThighAdjustment
366 Директива препроцессора — #endif
367 Строка реализации — )
369 Строка реализации — AnimInstanceProxy->AnimDrawDebugLine(
370 Строка реализации — AnimInstanceProxy->GetComponentTransform().TransformPosition(ThighTransform.GetLocation()),
371 Строка реализации — AnimInstanceProxy->GetComponentTransform().TransformPosition(FKFootTransform.GetLocation()),
372 Строка реализации — FColor::Red, false, 0.f, 2.f * DebugDrawScale);
374 Строка реализации — AnimInstanceProxy->AnimDrawDebugLine(
375 Строка реализации — AnimInstanceProxy->GetComponentTransform().TransformPosition(AdjustedThighTransform.GetLocation()),
376 Строка реализации — AnimInstanceProxy->GetComponentTransform().TransformPosition(Foot.IKFootBoneTransform.GetLocation()),
377 Строка реализации — FColor::Green, false, 0.f, 2.f * DebugDrawScale);
379 Директива препроцессора — #endif
381 Строка реализации — const FQuat DeltaRotation = FQuat::FindBetweenNormals(InitialDir, TargetDir);
384 Строка реализации — AdjustedThighTransform.SetRotation(DeltaRotation * AdjustedThighTransform.GetRotation());
387 Строка реализации — check(!AdjustedThighTransform.ContainsNaN());
388 Строка реализации — OutBoneTransforms.Add(FBoneTransform(Foot.ThighBoneIndex, AdjustedThighTransform));
391 Условие в исходнике — if (bClampIKUsingFKLimits)
393 Строка реализации — const float FKLength = FVector::Dist(FKFootTransform.GetLocation(), ThighTransform.GetLocation());
394 Строка реализации — const float IKLength = FVector::Dist(Foot.IKFootBoneTransform.GetLocation(), AdjustedThighTransform.GetLocation());
395 Условие в исходнике — if (IKLength > FKLength)
397 Строка реализации — const FVector ClampedFootLocation = AdjustedThighTransform.GetLocation() + TargetDir * FKLength;
398 Строка реализации — Foot.IKFootBoneTransform.SetLocation(ClampedFootLocation);
405 Цикл — for (auto& Foot : FootData)
407 Директива препроцессора — #if ENABLE_ANIM_DEBUG
408 Условие в исходнике — if (bDebugging
409 Директива препроцессора — #if WITH_EDITORONLY_DATA
410 Строка реализации — && bDebugDrawIKFootFinal
411 Директива препроцессора — #endif
412 Строка реализации — )
414 Строка реализации — AnimInstanceProxy->AnimDrawDebugSphere(AnimInstanceProxy->GetComponentTransform().TransformPosition(Foot.IKFootBoneTransform.GetLocation()), 8.f * DebugDrawScale, 16, FColor::Blue);
416 Директива препроцессора — #endif
417 Строка реализации — OutBoneTransforms.Add(FBoneTransform(Foot.IKFootBoneIndex, Foot.IKFootBoneTransform));
421 Строка реализации — OutBoneTransforms.Sort(FCompareBoneTransformIndex());
```

<a id="sym-34097"></a>

## FAnimNode_StrideWarping::IsValidToEvaluate

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_StrideWarping.cpp, строка 424 · function

```
bool FAnimNode_StrideWarping::IsValidToEvaluate(const USkeleton * Skeleton,const FBoneContainer & RequiredBones)
```

AST · строки 424–458

```
426 Ветка препроцессора — #if ENABLE_ANIM_DEBUG
427   Если (CVarAnimNodeStrideWarpingEnable.GetValueOnAnyThread() == 0)
429     Возвращает false
432 Если (!PelvisBone.IsValidToEvaluate(RequiredBones))
434   Возвращает false
437 Если (!IKFootRootBone.IsValidToEvaluate(RequiredBones))
439   Возвращает false
442 Если (FootData.IsEmpty())
444   Возвращает false
446 Иначе
448   Перебор — for (const auto& Foot : FootData)
450     Если (Foot.IKFootBoneIndex == INDEX_NONE || Foot.FKFootBoneIndex == INDEX_NONE || Foot.ThighBoneIndex == INDEX_NONE)
452       Возвращает false
457 Возвращает true
```

<a id="sym-34098"></a>

## FAnimNode_StrideWarping::InitializeBoneReferences

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_StrideWarping.cpp, строка 460 · function

```
void FAnimNode_StrideWarping::InitializeBoneReferences(const FBoneContainer & RequiredBones)
```

AST · строки 460–482

```
462 Вызывает IKFootRootBone.Initialize(RequiredBones)
463 Вызывает PelvisBone.Initialize(RequiredBones)
464 Вызывает FootData.Empty()
466 Перебор — for (auto& Foot : FootDefinitions)
468   Вызывает Foot.IKFootBone.Initialize(RequiredBones)
469   Вызывает Foot.FKFootBone.Initialize(RequiredBones)
470   Вызывает Foot.ThighBone.Initialize(RequiredBones)
472   Объявляет — FStrideWarpingFootData StrideFootData;
473   Записывает в StrideFootData.IKFootBoneIndex значение Foot.IKFootBone.GetCompactPoseIndex(RequiredBones)
474   Записывает в StrideFootData.FKFootBoneIndex значение Foot.FKFootBone.GetCompactPoseIndex(RequiredBones)
475   Записывает в StrideFootData.ThighBoneIndex значение Foot.ThighBone.GetCompactPoseIndex(RequiredBones)
477   Если ((StrideFootData.IKFootBoneIndex != INDEX_NONE) && (StrideFootData.FKFootBoneIndex != INDEX_NONE) && (StrideFootData.ThighBoneIndex != INDEX_NONE))
479     Вызывает FootData.Add(StrideFootData)
```

<a id="sym-34099"></a>

## FAnimNode_WarpTest::Initialize_AnyThread

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_WarpTest.cpp, строка 11 · function

```
void FAnimNode_WarpTest::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

AST · строки 11–15

```
13 Вызывает Super::Initialize_AnyThread(Context)
14 Вызывает Source.Initialize(Context)
```

<a id="sym-34100"></a>

## FAnimNode_WarpTest::CacheBones_AnyThread

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_WarpTest.cpp, строка 17 · function

```
void FAnimNode_WarpTest::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

AST · строки 17–21

```
19 Вызывает Super::CacheBones_AnyThread(Context)
20 Вызывает Source.CacheBones(Context)
```

<a id="sym-34101"></a>

## FAnimNode_WarpTest::Update_AnyThread

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_WarpTest.cpp, строка 23 · function

```
void FAnimNode_WarpTest::Update_AnyThread(const FAnimationUpdateContext & Context)
```

AST · строки 23–57

```
25 Вызывает Super::Update_AnyThread(Context)
26 Вызывает GetEvaluateGraphExposedInputs().Execute(Context)
27 Вызывает Source.Update(Context)
29 Если (Transforms.IsEmpty())
31   Записывает в CurrentTransformIndex значение 0
32   Записывает в CurrentTime значение 0.f
34 Иначе
36   Если (CurrentTransformIndex >= Transforms.Num())
38     Записывает в CurrentTransformIndex значение 0
41   Обновляет CurrentTime операцией += с Context.GetDeltaTime()
42   Если (CurrentTime > SecondsToWait)
44     Обновляет CurrentTime операцией -= с SecondsToWait
45     Записывает в CurrentTransformIndex значение (CurrentTransformIndex + 1) % Transforms.Num()
49 Если (UE::AnimationWarping::FRootOffsetProvider* RootOffsetProvider = Context.GetMessage<UE::AnimationWarping::FRootOffsetProvider>())
51   Записывает в ComponentTransform значение RootOffsetProvider->GetRootTransform()
53 Иначе
55   Записывает в ComponentTransform значение Context.AnimInstanceProxy->GetComponentTransform()
```

<a id="sym-34102"></a>

## FAnimNode_WarpTest::Evaluate_AnyThread

Plugins/Animation/AnimationWarping/Source/Runtime/Private/BoneControllers/AnimNode_WarpTest.cpp, строка 59 · function

```
void FAnimNode_WarpTest::Evaluate_AnyThread(FPoseContext & Output)
```

AST · строки 59–86

```
61 Вызывает Super::Evaluate_AnyThread(Output)
62 Вызывает Source.Evaluate(Output)
64 Если (!Transforms.IsEmpty())
66   Объявляет — const FTransform& WarpTo = Transforms[CurrentTransformIndex];
67   Объявляет — const FTransform RootMotion = WarpTo.GetRelativeTransform(ComponentTransform);
69   Объявляет — const UE::Anim::IAnimRootMotionProvider* RootMotionProvider = UE::Anim::IAnimRootMotionProvider::Get();
70   Вызывает RootMotionProvider->OverrideRootMotion(RootMotion, Output.CustomAttributes)
72   Ветка препроцессора — #if ENABLE_VISUAL_LOG
73     Если (FVisualLogger::IsRecording())
75       Объявляет — UObject* AnimInstanceObject = Output.AnimInstanceProxy->GetAnimInstanceObject();
77       Объявляет — static const TCHAR* LogName = TEXT("WarpTestNode");
78       Вызывает UE_VLOG_SEGMENT_THICK(AnimInstanceObject, LogName, Display, WarpTo.GetLocation(), WarpTo.GetRotation().GetAxisX() * 100.f + WarpTo.GetLocation(), FColor::Red, 1, TEXT(""))
79       Вызывает UE_VLOG_SEGMENT_THICK(AnimInstanceObject, LogName, Display, WarpTo.GetLocation(), WarpTo.GetRotation().GetAxisY() * 100.f + WarpTo.GetLocation(), FColor::Blue, 1, TEXT(""))
81       Вызывает UE_VLOG_SEGMENT_THICK(AnimInstanceObject, LogName, Display, ComponentTransform.GetLocation(), ComponentTransform.GetRotation().GetAxisX() * 80.f + ComponentTransform.GetLocation(), FColor::Black, 1, TEXT(""))
82       Вызывает UE_VLOG_SEGMENT_THICK(AnimInstanceObject, LogName, Display, ComponentTransform.GetLocation(), ComponentTransform.GetRotation().GetAxisY() * 80.f + ComponentTransform.GetLocation(), FColor::Green, 1, TEXT(""))
```

<a id="sym-34103"></a>

## UAnimationWarpingLibrary::GetOffsetRootTransform

Plugins/Animation/AnimationWarping/Source/Runtime/Public/AnimationWarpingLibrary.h, строка 33 · prototype

```
UE_API FTransform UAnimationWarpingLibrary::GetOffsetRootTransform(const FAnimNodeReference & Node)
```

[Разбор связанной реализации](symbols-0034.md#sym-33960)

Комментарий исходника

```
Get the current world space transform from the offset root bone animgraph node
```

<a id="sym-34104"></a>

## UAnimationWarpingLibrary::GetCurveValueFromAnimation

Plugins/Animation/AnimationWarping/Source/Runtime/Public/AnimationWarpingLibrary.h, строка 37 · prototype

```
UE_API bool UAnimationWarpingLibrary::GetCurveValueFromAnimation(const UAnimSequenceBase * Animation,FName CurveName,float Time,float & OutValue)
```

[Разбор связанной реализации](symbols-0034.md#sym-33961)

Комментарий исходника

```
Helper function to extract the value of a curve in an animation at a given time
```

<a id="sym-34105"></a>

## UAnimationWarpingLibrary::GetFloatValueFromCurve

Plugins/Animation/AnimationWarping/Source/Runtime/Public/AnimationWarpingLibrary.h, строка 41 · prototype

```
bool UAnimationWarpingLibrary::GetFloatValueFromCurve(const UCurveFloat * InCurve,float Time,float & OutValue)
```

[Разбор связанной реализации](symbols-0034.md#sym-33962)

Комментарий исходника

```
Helper function to extract the float value from a curve asset at a given time. To be used inside AnimationBlueprint and assumes AnimBP holds reference to CurveAsset for it to be valid.
```

<a id="sym-34106"></a>

## UAnimationWarpingLibrary::GetVectorValueFromCurve

Plugins/Animation/AnimationWarping/Source/Runtime/Public/AnimationWarpingLibrary.h, строка 45 · prototype

```
bool UAnimationWarpingLibrary::GetVectorValueFromCurve(const UCurveVector * InCurve,float Time,FVector & OutValue)
```

[Разбор связанной реализации](symbols-0034.md#sym-33963)

Комментарий исходника

```
Helper function to extract the vector value from a curve asset at a given time. To be used inside AnimationBlueprint and assumes AnimBP holds reference to CurveAsset for it to be valid.
```

<a id="sym-34107"></a>

## UAnimationWarpingLibrary::ConvertToOffsetRootBoneNodePure

Plugins/Animation/AnimationWarping/Source/Runtime/Public/AnimationWarpingLibrary.h, строка 49 · prototype

```
UE_API void UAnimationWarpingLibrary::ConvertToOffsetRootBoneNodePure(const FAnimNodeReference & Node,FOffsetRootBoneAnimNodeReference & OffsetRootBoneNode,bool & Result)
```

[Разбор связанной реализации](symbols-0034.md#sym-33964)

Комментарий исходника

```
Get a root bone offset node context from an anim node context
```

<a id="sym-34108"></a>

## UAnimationWarpingLibrary::ApplyDeltaToOffsetRootBone

Plugins/Animation/AnimationWarping/Source/Runtime/Public/AnimationWarpingLibrary.h, строка 54 · prototype

```
void UAnimationWarpingLibrary::ApplyDeltaToOffsetRootBone(const FOffsetRootBoneAnimNodeReference & OffsetRootBoneNode,FVector TranslationWorld,FQuat RotationWorld)
```

[Разбор связанной реализации](symbols-0034.md#sym-33965)

Комментарий исходника

```
Apply a delta translation and rotation to the simulated transform inside a offset root bone node. This is useful for moving the
root bone offset, e.g. when standing on a moving platform
```

<a id="sym-34109"></a>

## UE::Anim::FootPlacement::FLegRuntimeData::FPlantData::GetPlantPlaneCS

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_FootPlacement.h, строка 92 · function

```
FPlane UE::Anim::FootPlacement::FLegRuntimeData::FPlantData::GetPlantPlaneCS(const FTransform & RootToComponent) const
```

AST · строки 92–92

```
92 Возвращает PlantPlaneRS.TransformBy(RootToComponent.ToMatrixWithScale())
```

<a id="sym-34110"></a>

## UE::Anim::FootPlacement::FLegRuntimeData::FPlantData::GetPlantPlaneWS

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_FootPlacement.h, строка 93 · function

```
FPlane UE::Anim::FootPlacement::FLegRuntimeData::FPlantData::GetPlantPlaneWS(const FTransform & RootToComponent,const FTransform & ComponentToWorld) const
```

AST · строки 93–96

```
95 Возвращает GetPlantPlaneCS(RootToComponent).TransformBy(ComponentToWorld.ToMatrixWithScale())
```

<a id="sym-34111"></a>

## UE::Anim::FootPlacement::FDebugData::Init

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_FootPlacement.h, строка 204 · function

```
void UE::Anim::FootPlacement::FDebugData::Init(const int32 InSize)
```

AST · строки 204–209

```
206 Вызывает OutputFootLocationsWS.SetNumUninitialized(InSize)
207 Вызывает InputFootLocationsWS.SetNumUninitialized(InSize)
208 Вызывает LegsInfo.SetNumUninitialized(InSize)
```

<a id="sym-34112"></a>

## FFootPlacementRootDefinition::Initialize

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_FootPlacement.h, строка 331 · prototype

```
void FFootPlacementRootDefinition::Initialize(const FAnimationInitializeContext & Context)
```

Реализация для этой записи пока не установлена.

<a id="sym-34113"></a>

## FFootPlacemenLegDefinition::InitializeBoneReferences

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_FootPlacement.h, строка 450 · prototype

```
void FFootPlacemenLegDefinition::InitializeBoneReferences(const FBoneContainer & RequiredBones)
```

Реализация для этой записи пока не установлена.

<a id="sym-34114"></a>

## FFootPlacementPlantSettings::Initialize

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_FootPlacement.h, строка 518 · prototype

```
void FFootPlacementPlantSettings::Initialize(const FAnimationInitializeContext & Context)
```

Реализация для этой записи пока не установлена.

<a id="sym-34115"></a>

## FAnimNode_FootPlacement::FAnimNode_FootPlacement

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_FootPlacement.h, строка 560 · prototype

```
UE_API FAnimNode_FootPlacement::FAnimNode_FootPlacement()
```

[Разбор связанной реализации](symbols-0035.md#sym-34011)

<a id="sym-34116"></a>

## FAnimNode_FootPlacement::GatherDebugData

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_FootPlacement.h, строка 563 · prototype

```
UE_API void FAnimNode_FootPlacement::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-0035.md#sym-34012)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-34117"></a>

## FAnimNode_FootPlacement::Initialize_AnyThread

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_FootPlacement.h, строка 567 · prototype

```
UE_API void FAnimNode_FootPlacement::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-0035.md#sym-34013)

Комментарий исходника

```
FAnimNode_SkeletalControlBase interface
```

<a id="sym-34118"></a>

## FAnimNode_FootPlacement::UpdateInternal

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_FootPlacement.h, строка 568 · prototype

```
UE_API void FAnimNode_FootPlacement::UpdateInternal(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0035.md#sym-34014)

<a id="sym-34119"></a>

## FAnimNode_FootPlacement::EvaluateSkeletalControl_AnyThread

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_FootPlacement.h, строка 569 · prototype

```
UE_API void FAnimNode_FootPlacement::EvaluateSkeletalControl_AnyThread(FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

[Разбор связанной реализации](symbols-0035.md#sym-34015)

<a id="sym-34120"></a>

## FAnimNode_FootPlacement::IsValidToEvaluate

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_FootPlacement.h, строка 572 · prototype

```
UE_API bool FAnimNode_FootPlacement::IsValidToEvaluate(const USkeleton * Skeleton,const FBoneContainer & RequiredBones)
```

[Разбор связанной реализации](symbols-0035.md#sym-34016)

<a id="sym-34121"></a>

## FAnimNode_FootPlacement::InitializeBoneReferences

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_FootPlacement.h, строка 577 · prototype

```
UE_API void FAnimNode_FootPlacement::InitializeBoneReferences(const FBoneContainer & RequiredBones)
```

[Разбор связанной реализации](symbols-0035.md#sym-34017)

Комментарий исходника

```
FAnimNode_SkeletalControlBase interface
```

<a id="sym-34122"></a>

## FAnimNode_FootPlacement::GatherPelvisDataFromInputs

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_FootPlacement.h, строка 581 · prototype

```
void FAnimNode_FootPlacement::GatherPelvisDataFromInputs(const UE::Anim::FootPlacement::FEvaluationContext & Context)
```

[Разбор связанной реализации](symbols-0035.md#sym-34018)

Комментарий исходника

```
Gather raw or trivially calculated values from input pose
```

<a id="sym-34123"></a>

## FAnimNode_FootPlacement::GatherLegDataFromInputs

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_FootPlacement.h, строка 582 · prototype

```
void FAnimNode_FootPlacement::GatherLegDataFromInputs(const UE::Anim::FootPlacement::FEvaluationContext & Context,UE::Anim::FootPlacement::FLegRuntimeData & LegData,const FFootPlacemenLegDefinition & LegDef)
```

[Разбор связанной реализации](symbols-0035.md#sym-34019)

<a id="sym-34124"></a>

## FAnimNode_FootPlacement::CalculateFootMidpoint

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_FootPlacement.h, строка 587 · prototype

```
void FAnimNode_FootPlacement::CalculateFootMidpoint(const UE::Anim::FootPlacement::FEvaluationContext & Context,TConstArrayView<UE::Anim::FootPlacement::FLegRuntimeData> LegData,FVector & OutMidpoint) const
```

[Разбор связанной реализации](symbols-0035.md#sym-34020)

<a id="sym-34125"></a>

## FAnimNode_FootPlacement::ProcessCharacterState

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_FootPlacement.h, строка 593 · prototype

```
void FAnimNode_FootPlacement::ProcessCharacterState(const UE::Anim::FootPlacement::FEvaluationContext & Context)
```

[Разбор связанной реализации](symbols-0035.md#sym-34021)

Комментарий исходника

```
Calculate procedural adjustments before solving the desired pelvis position
```

<a id="sym-34126"></a>

## FAnimNode_FootPlacement::ProcessFootAlignment

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_FootPlacement.h, строка 594 · prototype

```
void FAnimNode_FootPlacement::ProcessFootAlignment(const UE::Anim::FootPlacement::FEvaluationContext & Context,UE::Anim::FootPlacement::FLegRuntimeData & LegData)
```

[Разбор связанной реализации](symbols-0035.md#sym-34022)

<a id="sym-34127"></a>

## FAnimNode_FootPlacement::SolvePelvis

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_FootPlacement.h, строка 599 · prototype

```
FTransform FAnimNode_FootPlacement::SolvePelvis(const UE::Anim::FootPlacement::FEvaluationContext & Context)
```

[Разбор связанной реализации](symbols-0035.md#sym-34025)

Комментарий исходника

```
Calculate the desired pelvis offset, based on procedural character/foot adjustments
```

<a id="sym-34128"></a>

## FAnimNode_FootPlacement::UpdatePelvisInterpolationRootSpace

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_FootPlacement.h, строка 601 · prototype

```
FTransform FAnimNode_FootPlacement::UpdatePelvisInterpolationRootSpace(const UE::Anim::FootPlacement::FEvaluationContext & Context,const FTransform & TargetPelvisTransform)
```

[Разбор связанной реализации](symbols-0035.md#sym-34026)

<a id="sym-34129"></a>

## FAnimNode_FootPlacement::FinalizeFootAlignment

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_FootPlacement.h, строка 606 · prototype

```
UE::Anim::FootPlacement::FPlantResult FAnimNode_FootPlacement::FinalizeFootAlignment(const UE::Anim::FootPlacement::FEvaluationContext & Context,UE::Anim::FootPlacement::FLegRuntimeData & LegData,const FFootPlacemenLegDefinition & LegDef,const FTransform & PelvisTransformCS)
```

[Разбор связанной реализации](symbols-0035.md#sym-34008)

Комментарий исходника

```
Post-processing adjustments + fix hyper-extension/compression
```

<a id="sym-34130"></a>

## FAnimNode_FootPlacement::GetApproachDirWS

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_FootPlacement.h, строка 612 · prototype

```
FVector FAnimNode_FootPlacement::GetApproachDirWS(const FAnimationBaseContext & Context) const
```

[Разбор связанной реализации](symbols-0035.md#sym-34023)

<a id="sym-34131"></a>

## FAnimNode_FootPlacement::GetRootToComponent

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_FootPlacement.h, строка 614 · prototype

```
const FTransform & FAnimNode_FootPlacement::GetRootToComponent() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34024)

<a id="sym-34132"></a>

## FAnimNode_FootPlacement::WantsToPlant

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_FootPlacement.h, строка 626 · prototype

```
bool FAnimNode_FootPlacement::WantsToPlant(const UE::Anim::FootPlacement::FEvaluationContext & Context,const UE::Anim::FootPlacement::FLegRuntimeData::FInputPoseData & LegInputPose) const
```

[Разбор связанной реализации](symbols-0035.md#sym-34005)

Комментарий исходника

```
Whether we want to plant, independently from any dynamic pose adjustments we may do
```

<a id="sym-34133"></a>

## FAnimNode_FootPlacement::GetAlignmentAlpha

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_FootPlacement.h, строка 633 · prototype

```
float FAnimNode_FootPlacement::GetAlignmentAlpha(const UE::Anim::FootPlacement::FEvaluationContext & Context,const UE::Anim::FootPlacement::FLegRuntimeData::FInputPoseData & LegInputPose) const
```

[Разбор связанной реализации](symbols-0035.md#sym-34006)

Комментарий исходника

```
Get Alignment Alpha based on current foot speed
0.0 is fully unaligned and the foot is in flight.
1.0 is fully aligned and the foot is planted.
```

<a id="sym-34134"></a>

## FAnimNode_FootPlacement::CalcTargetPlantPlaneDistance

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_FootPlacement.h, строка 639 · prototype

```
float FAnimNode_FootPlacement::CalcTargetPlantPlaneDistance(const UE::Anim::FootPlacement::FEvaluationContext & Context,const UE::Anim::FootPlacement::FLegRuntimeData::FInputPoseData & LegInputPose) const
```

[Разбор связанной реализации](symbols-0034.md#sym-33997)

Комментарий исходника

```
This function looks at both the foot bone and the ball bone, returning the smallest distance to the
planting plane. Note this distance can be negative, meaning it's penetrating.
```

<a id="sym-34135"></a>

## FAnimNode_FootPlacement::FindPelvisOffsetRangeForLimb

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_FootPlacement.h, строка 651 · prototype

```
void FAnimNode_FootPlacement::FindPelvisOffsetRangeForLimb(const UE::Anim::FootPlacement::FEvaluationContext & Context,const UE::Anim::FootPlacement::FLegRuntimeData & LegData,const FVector & PlantTargetLocationCS,const FTransform & PelvisTransformCS,FPelvisOffsetRangeForLimb & OutPelvisOffsetRangeCS) const
```

[Разбор связанной реализации](symbols-0034.md#sym-33995)

Комментарий исходника

```
Find the horizontal pelvis offset range for the foot to reach:
```

<a id="sym-34136"></a>

## FAnimNode_FootPlacement::GetFootPivotAroundBallWS

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_FootPlacement.h, строка 659 · prototype

```
FTransform FAnimNode_FootPlacement::GetFootPivotAroundBallWS(const UE::Anim::FootPlacement::FEvaluationContext & Context,const UE::Anim::FootPlacement::FLegRuntimeData::FInputPoseData & LegInputPose,const FTransform & LastPlantTransformWS) const
```

[Разбор связанной реализации](symbols-0035.md#sym-34007)

Комментарий исходника

```
Adjust LastPlantTransformWS to current, to have the foot pivot around the ball instead of the ankle
```

<a id="sym-34137"></a>

## FAnimNode_FootPlacement::AlignPlantToGround

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_FootPlacement.h, строка 666 · prototype

```
void FAnimNode_FootPlacement::AlignPlantToGround(const UE::Anim::FootPlacement::FEvaluationContext & Context,const FPlane & PlantPlaneWS,const UE::Anim::FootPlacement::FLegRuntimeData::FInputPoseData & LegInputPose,FTransform & InOutFootTransformWS,FQuat & OutTwistCorrection) const
```

[Разбор связанной реализации](symbols-0034.md#sym-33998)

Комментарий исходника

```
Align the transform the provided world space ground plant plane.
Also outputs the twist along the ground plane needed to get there
```

<a id="sym-34138"></a>

## FAnimNode_FootPlacement::UpdatePlantOffsetInterpolation

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_FootPlacement.h, строка 674 · prototype

```
FTransform FAnimNode_FootPlacement::UpdatePlantOffsetInterpolation(const UE::Anim::FootPlacement::FEvaluationContext & Context,UE::Anim::FootPlacement::FLegRuntimeData::FInterpolationData & InOutInterpData) const
```

[Разбор связанной реализации](symbols-0034.md#sym-33999)

Комментарий исходника

```
Handles horizontal interpolation when unlocking the plant
```

<a id="sym-34139"></a>

## FAnimNode_FootPlacement::UpdatePlantingPlaneInterpolation

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_FootPlacement.h, строка 680 · prototype

```
void FAnimNode_FootPlacement::UpdatePlantingPlaneInterpolation(const UE::Anim::FootPlacement::FEvaluationContext & Context,const FTransform & FootTransformWS,const FTransform & LastAlignedFootTransform,const float AlignmentAlpha,FPlane & InOutPlantPlane,const UE::Anim::FootPlacement::FLegRuntimeData::FInputPoseData & LegInputPose,UE::Anim::FootPlacement::FLegRuntimeData::FInterpolationData & InOutInterpData) const
```

[Разбор связанной реализации](symbols-0034.md#sym-34000)

Комментарий исходника

```
Handles the interpolation of the planting plane. Because the plant transform is specified with respect to the
planting plane, it cannot change abruptly without causing an animation pop. It must be interpolated instead.
```

<a id="sym-34140"></a>

## FAnimNode_FootPlacement::DeterminePlantType

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_FootPlacement.h, строка 690 · prototype

```
void FAnimNode_FootPlacement::DeterminePlantType(const UE::Anim::FootPlacement::FEvaluationContext & Context,const FTransform & FKTransformWS,const FTransform & CurrentBoneTransformWS,UE::Anim::FootPlacement::FLegRuntimeData::FPlantData & InOutPlantData,const UE::Anim::FootPlacement::FLegRuntimeData::FInputPoseData & LegInputPose) const
```

[Разбор связанной реализации](symbols-0035.md#sym-34001)

Комментарий исходника

```
Checks unplanting and replanting conditions to determine if the foot is planted
```

<a id="sym-34141"></a>

## FAnimNode_FootPlacement::GetMaxLimbExtension

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_FootPlacement.h, строка 697 · prototype

```
float FAnimNode_FootPlacement::GetMaxLimbExtension(const float DesiredExtension,const float LimbLength) const
```

[Разбор связанной реализации](symbols-0035.md#sym-34002)

<a id="sym-34142"></a>

## FAnimNode_FootPlacement::GetMinLimbExtension

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_FootPlacement.h, строка 698 · prototype

```
float FAnimNode_FootPlacement::GetMinLimbExtension(const float DesiredExtension,const float LimbLength) const
```

[Разбор связанной реализации](symbols-0035.md#sym-34003)

<a id="sym-34143"></a>

## FAnimNode_FootPlacement::ResetRuntimeData

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_FootPlacement.h, строка 700 · prototype

```
void FAnimNode_FootPlacement::ResetRuntimeData()
```

[Разбор связанной реализации](symbols-0035.md#sym-34004)

<a id="sym-34144"></a>

## FAnimNode_FootPlacement::DrawDebug

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_FootPlacement.h, строка 706 · prototype

```
void FAnimNode_FootPlacement::DrawDebug(const UE::Anim::FootPlacement::FEvaluationContext & Context,const UE::Anim::FootPlacement::FLegRuntimeData & LegData,const UE::Anim::FootPlacement::FPlantResult & PlantResult) const
```

[Разбор связанной реализации](symbols-0035.md#sym-34010)

<a id="sym-34145"></a>

## FAnimNode_FootPlacement::DrawVLog

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_FootPlacement.h, строка 711 · prototype

```
void FAnimNode_FootPlacement::DrawVLog(const UE::Anim::FootPlacement::FEvaluationContext & Context,const UE::Anim::FootPlacement::FLegRuntimeData & LegData,const UE::Anim::FootPlacement::FPlantResult & PlantResult) const
```

[Разбор связанной реализации](symbols-0035.md#sym-34009)

<a id="sym-34146"></a>

## UE::AnimationWarping::FRootOffsetProvider::DECLARE_ANIMGRAPH_MESSAGE_API

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_OffsetRootBone.h, строка 20 · prototype

```
UE::AnimationWarping::FRootOffsetProvider::DECLARE_ANIMGRAPH_MESSAGE_API(FRootOffsetProvider,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-228)

<a id="sym-34147"></a>

## UE::AnimationWarping::FRootOffsetProvider::FRootOffsetProvider

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_OffsetRootBone.h, строка 24 · function

```
UE::AnimationWarping::FRootOffsetProvider::FRootOffsetProvider(const FTransform & InRootTransform)
```

AST · строки 24–27

```
25 Инициализирует — : RootTransform(InRootTransform)
26 Пустое тело функции.
```

<a id="sym-34148"></a>

## UE::AnimationWarping::FRootOffsetProvider::GetRootTransform

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_OffsetRootBone.h, строка 29 · function

```
const FTransform & UE::AnimationWarping::FRootOffsetProvider::GetRootTransform() const
```

Границы Ctags · строки 29–29

```
29 Возвращает RootTransform
```

<a id="sym-34149"></a>

## FAnimNode_OffsetRootBone::GatherDebugData

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_OffsetRootBone.h, строка 143 · prototype

```
UE_API void FAnimNode_OffsetRootBone::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-0035.md#sym-34031)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-34150"></a>

## FAnimNode_OffsetRootBone::Update_AnyThread

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_OffsetRootBone.h, строка 144 · prototype

```
UE_API void FAnimNode_OffsetRootBone::Update_AnyThread(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0035.md#sym-34034)

<a id="sym-34151"></a>

## FAnimNode_OffsetRootBone::Evaluate_AnyThread

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_OffsetRootBone.h, строка 145 · prototype

```
UE_API void FAnimNode_OffsetRootBone::Evaluate_AnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-0035.md#sym-34035)

<a id="sym-34152"></a>

## FAnimNode_OffsetRootBone::Initialize_AnyThread

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_OffsetRootBone.h, строка 146 · prototype

```
UE_API void FAnimNode_OffsetRootBone::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-0035.md#sym-34032)

<a id="sym-34153"></a>

## FAnimNode_OffsetRootBone::CacheBones_AnyThread

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_OffsetRootBone.h, строка 147 · prototype

```
UE_API void FAnimNode_OffsetRootBone::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

[Разбор связанной реализации](symbols-0035.md#sym-34033)

<a id="sym-34154"></a>

## FAnimNode_OffsetRootBone::GetEvaluationMode

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_OffsetRootBone.h, строка 151 · prototype

```
UE_API EWarpingEvaluationMode FAnimNode_OffsetRootBone::GetEvaluationMode() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34036)

Комментарий исходника

```
Folded property accesors
```

<a id="sym-34155"></a>

## FAnimNode_OffsetRootBone::GetResetEveryFrame

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_OffsetRootBone.h, строка 152 · prototype

```
UE_API bool FAnimNode_OffsetRootBone::GetResetEveryFrame() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34037)

<a id="sym-34156"></a>

## FAnimNode_OffsetRootBone::GetOnGround

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_OffsetRootBone.h, строка 153 · prototype

```
UE_API bool FAnimNode_OffsetRootBone::GetOnGround() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34038)

<a id="sym-34157"></a>

## FAnimNode_OffsetRootBone::GetGroundNormal

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_OffsetRootBone.h, строка 154 · prototype

```
UE_API const FVector & FAnimNode_OffsetRootBone::GetGroundNormal() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34039)

<a id="sym-34158"></a>

## FAnimNode_OffsetRootBone::GetTranslationDelta

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_OffsetRootBone.h, строка 155 · prototype

```
UE_API const FVector & FAnimNode_OffsetRootBone::GetTranslationDelta() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34040)

<a id="sym-34159"></a>

## FAnimNode_OffsetRootBone::GetRotationDelta

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_OffsetRootBone.h, строка 156 · prototype

```
UE_API const FRotator & FAnimNode_OffsetRootBone::GetRotationDelta() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34041)

<a id="sym-34160"></a>

## FAnimNode_OffsetRootBone::GetTranslationMode

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_OffsetRootBone.h, строка 157 · prototype

```
UE_API EOffsetRootBoneMode FAnimNode_OffsetRootBone::GetTranslationMode() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34042)

<a id="sym-34161"></a>

## FAnimNode_OffsetRootBone::GetRotationMode

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_OffsetRootBone.h, строка 158 · prototype

```
UE_API EOffsetRootBoneMode FAnimNode_OffsetRootBone::GetRotationMode() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34043)

<a id="sym-34162"></a>

## FAnimNode_OffsetRootBone::GetTranslationHalflife

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_OffsetRootBone.h, строка 159 · prototype

```
UE_API float FAnimNode_OffsetRootBone::GetTranslationHalflife() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34044)

<a id="sym-34163"></a>

## FAnimNode_OffsetRootBone::GetRotationHalfLife

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_OffsetRootBone.h, строка 160 · prototype

```
UE_API float FAnimNode_OffsetRootBone::GetRotationHalfLife() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34045)

<a id="sym-34164"></a>

## FAnimNode_OffsetRootBone::GetMaxTranslationError

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_OffsetRootBone.h, строка 161 · prototype

```
UE_API float FAnimNode_OffsetRootBone::GetMaxTranslationError() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34046)

<a id="sym-34165"></a>

## FAnimNode_OffsetRootBone::GetMaxRotationError

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_OffsetRootBone.h, строка 162 · prototype

```
UE_API float FAnimNode_OffsetRootBone::GetMaxRotationError() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34047)

<a id="sym-34166"></a>

## FAnimNode_OffsetRootBone::GetClampToTranslationVelocity

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_OffsetRootBone.h, строка 163 · prototype

```
UE_API bool FAnimNode_OffsetRootBone::GetClampToTranslationVelocity() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34048)

<a id="sym-34167"></a>

## FAnimNode_OffsetRootBone::GetClampToRotationVelocity

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_OffsetRootBone.h, строка 164 · prototype

```
UE_API bool FAnimNode_OffsetRootBone::GetClampToRotationVelocity() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34049)

<a id="sym-34168"></a>

## FAnimNode_OffsetRootBone::GetTranslationSpeedRatio

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_OffsetRootBone.h, строка 165 · prototype

```
UE_API float FAnimNode_OffsetRootBone::GetTranslationSpeedRatio() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34050)

<a id="sym-34169"></a>

## FAnimNode_OffsetRootBone::GetRotationSpeedRatio

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_OffsetRootBone.h, строка 166 · prototype

```
UE_API float FAnimNode_OffsetRootBone::GetRotationSpeedRatio() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34051)

<a id="sym-34170"></a>

## FAnimNode_OffsetRootBone::GetCollisionTestingMode

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_OffsetRootBone.h, строка 167 · prototype

```
UE_API EOffsetRootBone_CollisionTestingMode FAnimNode_OffsetRootBone::GetCollisionTestingMode() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34052)

<a id="sym-34171"></a>

## FAnimNode_OffsetRootBone::GetCollisionTestShapeRadius

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_OffsetRootBone.h, строка 168 · prototype

```
UE_API float FAnimNode_OffsetRootBone::GetCollisionTestShapeRadius() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34053)

<a id="sym-34172"></a>

## FAnimNode_OffsetRootBone::GetCollisionTestShapeOffset

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_OffsetRootBone.h, строка 169 · prototype

```
UE_API const FVector & FAnimNode_OffsetRootBone::GetCollisionTestShapeOffset() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34054)

<a id="sym-34173"></a>

## FAnimNode_OffsetRootBone::GetResetOnTeleport

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_OffsetRootBone.h, строка 170 · prototype

```
UE_API bool FAnimNode_OffsetRootBone::GetResetOnTeleport() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34055)

<a id="sym-34174"></a>

## FAnimNode_OffsetRootBone::GetOffsetRootTransform

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_OffsetRootBone.h, строка 173 · function

```
void FAnimNode_OffsetRootBone::GetOffsetRootTransform(FTransform & OutTransform)
```

AST · строки 173–177

```
175 Вызывает OutTransform.SetRotation(SimulatedRotation)
176 Вызывает OutTransform.SetTranslation(SimulatedTranslation)
```

<a id="sym-34175"></a>

## FAnimNode_OffsetRootBone::GetOffsetRootTranslation

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_OffsetRootBone.h, строка 179 · function

```
const FVector & FAnimNode_OffsetRootBone::GetOffsetRootTranslation() const
```

Границы Ctags · строки 179–179

```
179 Возвращает SimulatedTranslation
```

<a id="sym-34176"></a>

## FAnimNode_OffsetRootBone::SetOffsetRootTranslation

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_OffsetRootBone.h, строка 180 · function

```
void FAnimNode_OffsetRootBone::SetOffsetRootTranslation(const FVector & InTranslation)
```

Выполняет присваивание SimulatedTranslation из InTranslation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 180–180

```
180 Записывает в SimulatedTranslation значение InTranslation
```

<a id="sym-34177"></a>

## FAnimNode_OffsetRootBone::GetOffsetRootRotation

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_OffsetRootBone.h, строка 182 · function

```
const FQuat & FAnimNode_OffsetRootBone::GetOffsetRootRotation() const
```

Границы Ctags · строки 182–182

```
182 Возвращает SimulatedRotation
```

<a id="sym-34178"></a>

## FAnimNode_OffsetRootBone::SetOffsetRootRotation

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_OffsetRootBone.h, строка 183 · function

```
void FAnimNode_OffsetRootBone::SetOffsetRootRotation(const FQuat & InRotation)
```

Выполняет присваивание SimulatedRotation из InRotation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 183–183

```
183 Записывает в SimulatedRotation значение InRotation
```

<a id="sym-34179"></a>

## FAnimNode_OffsetRootBone::Reset

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_OffsetRootBone.h, строка 187 · prototype

```
UE_API void FAnimNode_OffsetRootBone::Reset(const FAnimationBaseContext & Context)
```

[Разбор связанной реализации](symbols-0035.md#sym-34056)

<a id="sym-34180"></a>

## FAnimNode_OrientationWarping::GatherDebugData

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_OrientationWarping.h, строка 164 · prototype

```
UE_API void FAnimNode_OrientationWarping::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-0035.md#sym-34060)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-34181"></a>

## FAnimNode_OrientationWarping::UpdateInternal

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_OrientationWarping.h, строка 165 · prototype

```
UE_API void FAnimNode_OrientationWarping::UpdateInternal(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0035.md#sym-34062)

<a id="sym-34182"></a>

## FAnimNode_OrientationWarping::Initialize_AnyThread

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_OrientationWarping.h, строка 169 · prototype

```
UE_API void FAnimNode_OrientationWarping::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-0035.md#sym-34061)

Комментарий исходника

```
FAnimNode_SkeletalControlBase interface
```

<a id="sym-34183"></a>

## FAnimNode_OrientationWarping::EvaluateSkeletalControl_AnyThread

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_OrientationWarping.h, строка 170 · prototype

```
UE_API void FAnimNode_OrientationWarping::EvaluateSkeletalControl_AnyThread(FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

[Разбор связанной реализации](symbols-0035.md#sym-34063)

<a id="sym-34184"></a>

## FAnimNode_OrientationWarping::IsValidToEvaluate

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_OrientationWarping.h, строка 171 · prototype

```
UE_API bool FAnimNode_OrientationWarping::IsValidToEvaluate(const USkeleton * Skeleton,const FBoneContainer & RequiredBones)
```

[Разбор связанной реализации](symbols-0035.md#sym-34064)

<a id="sym-34185"></a>

## FAnimNode_OrientationWarping::InitializeBoneReferences

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_OrientationWarping.h, строка 176 · prototype

```
UE_API void FAnimNode_OrientationWarping::InitializeBoneReferences(const FBoneContainer & RequiredBones)
```

[Разбор связанной реализации](symbols-0035.md#sym-34065)

Комментарий исходника

```
FAnimNode_SkeletalControlBase interface
```

<a id="sym-34186"></a>

## FAnimNode_OrientationWarping::FOrientationWarpingSpineBoneData::FOrientationWarpingSpineBoneData

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_OrientationWarping.h, строка 184 · function

```
FAnimNode_OrientationWarping::FOrientationWarpingSpineBoneData::FOrientationWarpingSpineBoneData()
```

AST · строки 184–188

```
185 Инициализирует — : BoneIndex(INDEX_NONE) , Weight(0.f)
187 Пустое тело функции.
```

<a id="sym-34187"></a>

## FAnimNode_OrientationWarping::FOrientationWarpingSpineBoneData::FOrientationWarpingSpineBoneData

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_OrientationWarping.h, строка 190 · function

```
FAnimNode_OrientationWarping::FOrientationWarpingSpineBoneData::FOrientationWarpingSpineBoneData(FCompactPoseBoneIndex InBoneIndex)
```

AST · строки 190–194

```
191 Инициализирует — : BoneIndex(InBoneIndex) , Weight(0.f)
193 Пустое тело функции.
```

<a id="sym-34188"></a>

## FAnimNode_OrientationWarping::FOrientationWarpingSpineBoneData::FCompareBoneIndex::operator ()

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_OrientationWarping.h, строка 199 · function

```
bool FAnimNode_OrientationWarping::FOrientationWarpingSpineBoneData::FCompareBoneIndex::operator ()(const FOrientationWarpingSpineBoneData & A,const FOrientationWarpingSpineBoneData & B) const
```

Результат определяет оператор < для левого операнда A.BoneIndex и правого операнда B.BoneIndex.

AST · строки 199–202

```
201 Возвращает A.BoneIndex < B.BoneIndex
```

<a id="sym-34189"></a>

## FAnimNode_OrientationWarping::FOrientationWarpingFootData::FOrientationWarpingFootData

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_OrientationWarping.h, строка 211 · function

```
FAnimNode_OrientationWarping::FOrientationWarpingFootData::FOrientationWarpingFootData()
```

AST · строки 211–215

```
212 Инициализирует — : IKFootBoneIndexArray() , IKFootRootBoneIndex(INDEX_NONE)
214 Пустое тело функции.
```

<a id="sym-34190"></a>

## FAnimNode_OrientationWarping::Reset

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_OrientationWarping.h, строка 248 · prototype

```
void FAnimNode_OrientationWarping::Reset(const FAnimationBaseContext & Context)
```

[Разбор связанной реализации](symbols-0035.md#sym-34066)

<a id="sym-34191"></a>

## FAnimNode_OverrideRootMotion::Update_AnyThread

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_OverrideRootMotion.h, строка 35 · prototype

```
UE_API void FAnimNode_OverrideRootMotion::Update_AnyThread(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0035.md#sym-34070)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-34192"></a>

## FAnimNode_OverrideRootMotion::Evaluate_AnyThread

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_OverrideRootMotion.h, строка 36 · prototype

```
UE_API void FAnimNode_OverrideRootMotion::Evaluate_AnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-0035.md#sym-34071)

<a id="sym-34193"></a>

## FAnimNode_OverrideRootMotion::Initialize_AnyThread

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_OverrideRootMotion.h, строка 37 · prototype

```
UE_API void FAnimNode_OverrideRootMotion::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-0035.md#sym-34067)

<a id="sym-34194"></a>

## FAnimNode_OverrideRootMotion::CacheBones_AnyThread

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_OverrideRootMotion.h, строка 38 · prototype

```
UE_API void FAnimNode_OverrideRootMotion::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

[Разбор связанной реализации](symbols-0035.md#sym-34068)

<a id="sym-34195"></a>

## FAnimNode_OverrideRootMotion::GatherDebugData

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_OverrideRootMotion.h, строка 39 · prototype

```
UE_API void FAnimNode_OverrideRootMotion::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-0035.md#sym-34069)

<a id="sym-34196"></a>

## FAnimNode_OverrideRootMotion::GetAlpha

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_OverrideRootMotion.h, строка 43 · prototype

```
UE_API float FAnimNode_OverrideRootMotion::GetAlpha() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34073)

Комментарий исходника

```
Folded property accesors
```

<a id="sym-34197"></a>

## FAnimNode_OverrideRootMotion::GetOverrideVelocity

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_OverrideRootMotion.h, строка 44 · prototype

```
UE_API const FVector & FAnimNode_OverrideRootMotion::GetOverrideVelocity() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34072)

<a id="sym-34198"></a>

## FSlopeWarpingFootDefinition::GENERATED_USTRUCT_BODY

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_SlopeWarping.h, строка 19 · prototype

```
FSlopeWarpingFootDefinition::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-34199"></a>

## FSlopeWarpingFootDefinition::FSlopeWarpingFootDefinition

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_SlopeWarping.h, строка 33 · function

```
FSlopeWarpingFootDefinition::FSlopeWarpingFootDefinition()
```

AST · строки 33–36

```
34 Инициализирует — : NumBonesInLimb(2) , FootSize(4.f)
36 Пустое тело функции.
```

<a id="sym-34200"></a>

## FSlopeWarpingFootData::GENERATED_USTRUCT_BODY

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_SlopeWarping.h, строка 43 · prototype

```
FSlopeWarpingFootData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-34201"></a>

## FSlopeWarpingFootData::FSlopeWarpingFootData

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_SlopeWarping.h, строка 58 · function

```
FSlopeWarpingFootData::FSlopeWarpingFootData()
```

AST · строки 58–63

```
59 Инициализирует — : IKFootBoneIndex(INDEX_NONE) , FKFootBoneIndex(INDEX_NONE) , HipBoneIndex(INDEX_NONE) , FootDefinitionPtr(nullptr)
63 Пустое тело функции.
```

<a id="sym-34202"></a>

## FAnimNode_SlopeWarping::GENERATED_USTRUCT_BODY

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_SlopeWarping.h, строка 72 · prototype

```
FAnimNode_SlopeWarping::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-34203"></a>

## FAnimNode_SlopeWarping::GetFloorNormalFromMovementComponent

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_SlopeWarping.h, строка 148 · prototype

```
UE_API FVector FAnimNode_SlopeWarping::GetFloorNormalFromMovementComponent() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34080)

<a id="sym-34204"></a>

## FAnimNode_SlopeWarping::SetWorldSpaceTargetFloorInfoFromMovementComponent

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_SlopeWarping.h, строка 149 · prototype

```
UE_API void FAnimNode_SlopeWarping::SetWorldSpaceTargetFloorInfoFromMovementComponent()
```

[Разбор связанной реализации](symbols-0035.md#sym-34081)

<a id="sym-34205"></a>

## FAnimNode_SlopeWarping::GetSmoothedFloorInfo

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_SlopeWarping.h, строка 151 · prototype

```
UE_API void FAnimNode_SlopeWarping::GetSmoothedFloorInfo(FCSPose<FCompactPose> & MeshBases,FVector & OutFloorNormal,FVector & OutFloorOffset)
```

[Разбор связанной реализации](symbols-0035.md#sym-34083)

<a id="sym-34206"></a>

## FAnimNode_SlopeWarping::GatherDebugData

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_SlopeWarping.h, строка 154 · prototype

```
UE_API void FAnimNode_SlopeWarping::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-0035.md#sym-34075)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-34207"></a>

## FAnimNode_SlopeWarping::UpdateInternal

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_SlopeWarping.h, строка 155 · prototype

```
UE_API void FAnimNode_SlopeWarping::UpdateInternal(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0035.md#sym-34077)

<a id="sym-34208"></a>

## FAnimNode_SlopeWarping::Initialize_AnyThread

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_SlopeWarping.h, строка 159 · prototype

```
UE_API void FAnimNode_SlopeWarping::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-0035.md#sym-34076)

Комментарий исходника

```
FAnimNode_SkeletalControlBase interface
```

<a id="sym-34209"></a>

## FAnimNode_SlopeWarping::EvaluateSkeletalControl_AnyThread

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_SlopeWarping.h, строка 160 · prototype

```
UE_API void FAnimNode_SlopeWarping::EvaluateSkeletalControl_AnyThread(FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

[Разбор связанной реализации](symbols-0035.md#sym-34084)

<a id="sym-34210"></a>

## FAnimNode_SlopeWarping::IsValidToEvaluate

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_SlopeWarping.h, строка 161 · prototype

```
UE_API bool FAnimNode_SlopeWarping::IsValidToEvaluate(const USkeleton * Skeleton,const FBoneContainer & RequiredBones)
```

[Разбор связанной реализации](symbols-0035.md#sym-34085)

<a id="sym-34211"></a>

## FAnimNode_SlopeWarping::InitializeBoneReferences

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_SlopeWarping.h, строка 166 · prototype

```
UE_API void FAnimNode_SlopeWarping::InitializeBoneReferences(const FBoneContainer & RequiredBones)
```

[Разбор связанной реализации](symbols-0035.md#sym-34088)

Комментарий исходника

```
FAnimNode_SkeletalControlBase interface
```

<a id="sym-34212"></a>

## FAnimNode_Steering::FAnimNode_Steering

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_Steering.h, строка 29 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FAnimNode_Steering::FAnimNode_Steering()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-34213"></a>

## FAnimNode_Steering::~FAnimNode_Steering

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_Steering.h, строка 30 · prototype

```
FAnimNode_Steering::~FAnimNode_Steering()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-34214"></a>

## FAnimNode_Steering::FAnimNode_Steering

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_Steering.h, строка 31 · prototype

```
FAnimNode_Steering::FAnimNode_Steering(const FAnimNode_Steering &)
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-34215"></a>

## FAnimNode_Steering::FAnimNode_Steering

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_Steering.h, строка 32 · prototype

```
FAnimNode_Steering::FAnimNode_Steering(FAnimNode_Steering &&)
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-34216"></a>

## FAnimNode_Steering::operator =

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_Steering.h, строка 33 · prototype

```
FAnimNode_Steering & FAnimNode_Steering::operator =(const FAnimNode_Steering &)
```

Явное объявление · строки 33–33

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-34217"></a>

## FAnimNode_Steering::operator =

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_Steering.h, строка 34 · prototype

```
FAnimNode_Steering & FAnimNode_Steering::operator =(FAnimNode_Steering &&)
```

Явное объявление · строки 34–34

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-34218"></a>

## FAnimNode_Steering::Initialize_AnyThread

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_Steering.h, строка 92 · prototype

```
UE_API void FAnimNode_Steering::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-0035.md#sym-34090)

Комментарий исходника

```
FAnimNodeBase interface
```

<a id="sym-34219"></a>

## FAnimNode_Steering::GatherDebugData

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_Steering.h, строка 93 · prototype

```
UE_API void FAnimNode_Steering::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-0035.md#sym-34091)

<a id="sym-34220"></a>

## FAnimNode_Steering::UpdateInternal

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_Steering.h, строка 97 · prototype

```
UE_API void FAnimNode_Steering::UpdateInternal(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0035.md#sym-34089)

Комментарий исходника

```
FAnimNode_SkeletalControlBase interface
```

<a id="sym-34221"></a>

## FAnimNode_Steering::EvaluateSkeletalControl_AnyThread

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_Steering.h, строка 98 · prototype

```
UE_API void FAnimNode_Steering::EvaluateSkeletalControl_AnyThread(FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

[Разбор связанной реализации](symbols-0035.md#sym-34092)

<a id="sym-34222"></a>

## FAnimNode_Steering::IsValidToEvaluate

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_Steering.h, строка 99 · function

```
bool FAnimNode_Steering::IsValidToEvaluate(const USkeleton * Skeleton,const FBoneContainer & RequiredBones)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 99–99

```
99 Возвращает true
```

<a id="sym-34223"></a>

## FAnimNode_StrideWarping::GatherDebugData

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_StrideWarping.h, строка 148 · prototype

```
UE_API void FAnimNode_StrideWarping::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-0035.md#sym-34093)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-34224"></a>

## FAnimNode_StrideWarping::UpdateInternal

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_StrideWarping.h, строка 149 · prototype

```
UE_API void FAnimNode_StrideWarping::UpdateInternal(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0035.md#sym-34095)

<a id="sym-34225"></a>

## FAnimNode_StrideWarping::Initialize_AnyThread

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_StrideWarping.h, строка 153 · prototype

```
UE_API void FAnimNode_StrideWarping::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-0035.md#sym-34094)

Комментарий исходника

```
FAnimNode_SkeletalControlBase interface
```

<a id="sym-34226"></a>

## FAnimNode_StrideWarping::EvaluateSkeletalControl_AnyThread

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_StrideWarping.h, строка 154 · prototype

```
UE_API void FAnimNode_StrideWarping::EvaluateSkeletalControl_AnyThread(FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

[Разбор связанной реализации](symbols-0035.md#sym-34096)

<a id="sym-34227"></a>

## FAnimNode_StrideWarping::IsValidToEvaluate

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_StrideWarping.h, строка 155 · prototype

```
UE_API bool FAnimNode_StrideWarping::IsValidToEvaluate(const USkeleton * Skeleton,const FBoneContainer & RequiredBones)
```

[Разбор связанной реализации](symbols-0035.md#sym-34097)

<a id="sym-34228"></a>

## FAnimNode_StrideWarping::InitializeBoneReferences

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_StrideWarping.h, строка 160 · prototype

```
UE_API void FAnimNode_StrideWarping::InitializeBoneReferences(const FBoneContainer & RequiredBones)
```

[Разбор связанной реализации](symbols-0035.md#sym-34098)

Комментарий исходника

```
FAnimNode_SkeletalControlBase interface
```

<a id="sym-34229"></a>

## FAnimNode_StrideWarping::FStrideWarpingFootData::FStrideWarpingFootData

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_StrideWarping.h, строка 170 · function

```
FAnimNode_StrideWarping::FStrideWarpingFootData::FStrideWarpingFootData()
```

AST · строки 170–176

```
171 Инициализирует — : IKFootBoneIndex(INDEX_NONE) , FKFootBoneIndex(INDEX_NONE) , ThighBoneIndex(INDEX_NONE) , IKFootBoneTransform(FTransform::Identity)
175 Пустое тело функции.
```

<a id="sym-34230"></a>

## FAnimNode_WarpTest::Update_AnyThread

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_WarpTest.h, строка 28 · prototype

```
UE_API void FAnimNode_WarpTest::Update_AnyThread(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0035.md#sym-34101)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-34231"></a>

## FAnimNode_WarpTest::Evaluate_AnyThread

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_WarpTest.h, строка 29 · prototype

```
UE_API void FAnimNode_WarpTest::Evaluate_AnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-0035.md#sym-34102)

<a id="sym-34232"></a>

## FAnimNode_WarpTest::Initialize_AnyThread

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_WarpTest.h, строка 30 · prototype

```
UE_API void FAnimNode_WarpTest::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-0035.md#sym-34099)

<a id="sym-34233"></a>

## FAnimNode_WarpTest::CacheBones_AnyThread

Plugins/Animation/AnimationWarping/Source/Runtime/Public/BoneControllers/AnimNode_WarpTest.h, строка 31 · prototype

```
UE_API void FAnimNode_WarpTest::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

[Разбор связанной реализации](symbols-0035.md#sym-34100)

<a id="sym-34234"></a>

## UAnimatorKitSettings::UAnimatorKitSettings

Plugins/Animation/AnimatorKit/Source/AnimatorKitSettings/Private/AnimatorKitSettings.cpp, строка 9 · function

```
UAnimatorKitSettings::UAnimatorKitSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–11

```
10 Инициализирует — : UDeveloperSettings(ObjectInitializer)
11 Пустое тело функции.
```

<a id="sym-34235"></a>

## UAnimatorKitSettings::PostInitProperties

Plugins/Animation/AnimatorKit/Source/AnimatorKitSettings/Private/AnimatorKitSettings.cpp, строка 15 · function

```
void UAnimatorKitSettings::PostInitProperties()
```

AST · строки 15–39

```
17 Вызывает Super::PostInitProperties()
19 Если (IsTemplate())
24   Объявляет — const TCHAR* FocusModeName = TEXT("AnimMode.PendingFocusMode");
25   Объявляет — FProperty* FocusModeProp = GetClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UAnimatorKitSettings, bEnableFocusMode));
26   Объявляет — IConsoleVariable* FocusModeCVar = IConsoleManager::Get().FindConsoleVariable(FocusModeName);
27   Если (FocusModeProp && FocusModeCVar)
29     Если ((FocusModeCVar->GetFlags() & ECVF_SetByMask) < ECVF_SetByProjectSetting)
31       Вызывает FocusModeCVar->Set(static_cast<int32>(bEnableFocusMode), ECVF_SetByProjectSetting)
33     Иначе
35       Вызывает FocusModeProp->ImportText_InContainer(*FocusModeCVar->GetString(), this, this, PPF_ConsoleVariable)
```

<a id="sym-34236"></a>

## UAnimatorKitSettings::PostEditChangeProperty

Plugins/Animation/AnimatorKit/Source/AnimatorKitSettings/Private/AnimatorKitSettings.cpp, строка 41 · function

```
void UAnimatorKitSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 41–51

```
43 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
45 Если (PropertyChangedEvent.Property)
47   Вызывает ExportValuesToConsoleVariables(PropertyChangedEvent.Property)
50 Вызывает OnSettingsChange.Broadcast(this)
```

<a id="sym-34237"></a>

## FAnimatorKitSettingsModule::StartupModule

Plugins/Animation/AnimatorKit/Source/AnimatorKitSettings/Private/AnimatorKitSettingsModule.cpp, строка 8 · function

```
void FAnimatorKitSettingsModule::StartupModule()
```

AST · строки 8–12

```
10 Вызывает UAnimatorKitSettings::OnSettingsChange.AddRaw(this, &FAnimatorKitSettingsModule::UpdateSettings)
11 Вызывает UpdateSettings(GetDefault<UAnimatorKitSettings>())
```

<a id="sym-34238"></a>

## FAnimatorKitSettingsModule::ShutdownModule

Plugins/Animation/AnimatorKit/Source/AnimatorKitSettings/Private/AnimatorKitSettingsModule.cpp, строка 14 · function

```
void FAnimatorKitSettingsModule::ShutdownModule()
```

Передаёт управление UAnimatorKitSettings::OnSettingsChange.RemoveAll с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает UAnimatorKitSettings::OnSettingsChange.RemoveAll(this)
```

<a id="sym-34239"></a>

## FAnimatorKitSettingsModule::UpdateSettings

Plugins/Animation/AnimatorKit/Source/AnimatorKitSettings/Private/AnimatorKitSettingsModule.cpp, строка 19 · function

```
void FAnimatorKitSettingsModule::UpdateSettings(const UAnimatorKitSettings * InSettings)
```

AST · строки 19–22

```
20 Пустое тело функции.
```

<a id="sym-34240"></a>

## UAnimatorKitSettings::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Animation/AnimatorKit/Source/AnimatorKitSettings/Public/AnimatorKitSettings.h, строка 22 · prototype

```
UAnimatorKitSettings::DECLARE_MULTICAST_DELEGATE_OneParam(FOnUpdateSettings,const UAnimatorKitSettings *)
```

Явное объявление · строки 22–22

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnUpdateSettings,const UAnimatorKitSettings *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-34241"></a>

## UAnimatorKitSettings::PostInitProperties

Plugins/Animation/AnimatorKit/Source/AnimatorKitSettings/Public/AnimatorKitSettings.h, строка 25 · prototype

```
UE_API void UAnimatorKitSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-0035.md#sym-34235)

<a id="sym-34242"></a>

## UAnimatorKitSettings::PostEditChangeProperty

Plugins/Animation/AnimatorKit/Source/AnimatorKitSettings/Public/AnimatorKitSettings.h, строка 26 · prototype

```
UE_API void UAnimatorKitSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0035.md#sym-34236)

<a id="sym-34243"></a>

## FAnimatorKitSettingsModule::StartupModule

Plugins/Animation/AnimatorKit/Source/AnimatorKitSettings/Public/AnimatorKitSettingsModule.h, строка 12 · prototype

```
void FAnimatorKitSettingsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0035.md#sym-34237)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-34244"></a>

## FAnimatorKitSettingsModule::ShutdownModule

Plugins/Animation/AnimatorKit/Source/AnimatorKitSettings/Public/AnimatorKitSettingsModule.h, строка 13 · prototype

```
void FAnimatorKitSettingsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0035.md#sym-34238)

<a id="sym-34245"></a>

## FAnimatorKitSettingsModule::UpdateSettings

Plugins/Animation/AnimatorKit/Source/AnimatorKitSettings/Public/AnimatorKitSettingsModule.h, строка 15 · prototype

```
void FAnimatorKitSettingsModule::UpdateSettings(const UAnimatorKitSettings * InSettings)
```

[Разбор связанной реализации](symbols-0035.md#sym-34239)

<a id="sym-34246"></a>

## ISpeechAnimationSolver::GetLatestModelAssetPath

Plugins/Animation/AudioDrivenAnimation/StreamingADA/Source/SpeechAnimationSolver/Private/ISpeechAnimationSolver.cpp, строка 7 · function

```
FString ISpeechAnimationSolver::GetLatestModelAssetPath()
```

AST · строки 7–10

```
9 Возвращает "/StreamingADA/xsada_face_base_fp32_v2_0_0.xsada_face_base_fp32_v2_0_0"
```

<a id="sym-34247"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Animation/AudioDrivenAnimation/StreamingADA/Source/SpeechAnimationSolver/Private/SpeechAnimationSolverV3.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogSpeechAnimationSolverV3,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-34248"></a>

## FSpeechAnimationSolverV3::FSpeechAnimationSolverV3

Plugins/Animation/AudioDrivenAnimation/StreamingADA/Source/SpeechAnimationSolver/Private/SpeechAnimationSolverV3.cpp, строка 98 · function

```
FSpeechAnimationSolverV3::FSpeechAnimationSolverV3(const TObjectPtr<UNNEModelData> InModelData,const FString & InNNEBackend)
```

AST · строки 98–104

```
100 Вызывает check(CurveNames.Num() == 81)
102 Записывает в ModelData значение InModelData
103 Записывает в NNEBackend значение InNNEBackend
```

<a id="sym-34249"></a>

## FSpeechAnimationSolverV3::Initialize

Plugins/Animation/AudioDrivenAnimation/StreamingADA/Source/SpeechAnimationSolver/Private/SpeechAnimationSolverV3.cpp, строка 106 · function

```
bool FSpeechAnimationSolverV3::Initialize()
```

AST · строки 106–177

```
108 Объявляет — using namespace UE::NNE;
110 Если (!ModelData)
112   Вызывает UE_LOGF(LogSpeechAnimationSolverV3, Warning, "Failed to load streaming speech to animation model")
113   Возвращает false
116 Если (NNEBackend == "NNERuntimeORTDml")
118   Объявляет — TWeakInterfacePtr<INNERuntimeGPU> Runtime = GetRuntime<INNERuntimeGPU>(NNEBackend);
119   Если (!Runtime.IsValid())
121     Вызывает UE_LOGF(LogSpeechAnimationSolverV3, Warning, "Failed to get %ls runtime", *NNEBackend)
122     Возвращает false
125   Объявляет — TSharedPtr<IModelGPU> GPUModel = Runtime->CreateModelGPU(ModelData);
126   Если (!GPUModel)
128     Вызывает UE_LOGF(LogSpeechAnimationSolverV3, Warning, "Failed to create GPU model")
129     Возвращает false
132   Записывает в Model значение GPUModel->CreateModelInstanceGPU()
134 Иначе
136   Объявляет — TWeakInterfacePtr<INNERuntimeCPU> Runtime = GetRuntime<INNERuntimeCPU>(NNEBackend);
137   Если (!Runtime.IsValid())
139     Вызывает UE_LOGF(LogSpeechAnimationSolverV3, Warning, "Failed to get %ls runtime", *NNEBackend)
140     Возвращает false
143   Объявляет — TSharedPtr<IModelCPU> CPUModel = Runtime->CreateModelCPU(ModelData);
144   Если (!CPUModel)
146     Вызывает UE_LOGF(LogSpeechAnimationSolverV3, Warning, "Failed to create CPU model")
147     Возвращает false
150   Записывает в Model значение CPUModel->CreateModelInstanceCPU()
153 Если (!Model)
155   Вызывает UE_LOGF(LogSpeechAnimationSolverV3, Warning, "Failed to create streaming speech to animation model")
156   Возвращает false
159 Объявляет — constexpr int32 BatchSize = 1;
161 Объявляет — FTensorShape TensorShape1 = FTensorShape::Make({ BatchSize, 16000 });
162 Объявляет — FTensorShape TensorShape2 = FTensorShape::Make({ BatchSize, 81 });
163 Объявляет — FTensorShape TensorShape3 = FTensorShape::Make({ BatchSize, 21 });
164 Объявляет — FTensorShape TensorShape4 = FTensorShape::Make({ BatchSize });
165 Объявляет — FTensorShape TensorShape5 = FTensorShape::Make({ BatchSize });
167 Если (Model->SetInputTensorShapes({ TensorShape1, TensorShape2, TensorShape3, TensorShape4, TensorShape5 }) != UE::NNE::EResultStatus::Ok)
169   Вызывает UE_LOGF(LogSpeechAnimationSolverV3, Warning, "Failed to set model input")
170   Вызывает Model.Reset()
171   Возвращает false
174 Вызывает ClearCache()
176 Возвращает true
```

<a id="sym-34250"></a>

## FSpeechAnimationSolverV3::ClearCache

Plugins/Animation/AudioDrivenAnimation/StreamingADA/Source/SpeechAnimationSolver/Private/SpeechAnimationSolverV3.cpp, строка 179 · function

```
void FSpeechAnimationSolverV3::ClearCache()
```

AST · строки 179–188

```
181 Вызывает InputBuffer.Reset()
182 Вызывает AudioBuffer.SetNumZeroed(16000)
183 Вызывает CurveValues.SetNumZeroed(81)
184 Вызывает Step.SetNumZeroed(1)
185 Вызывает FrameBuffer.SetNumUninitialized(320)
187 Записывает в AnimOut значение FSpeechAnimationFrameData()
```

<a id="sym-34251"></a>

## FSpeechAnimationSolverV3::SolveAudioFrame

Plugins/Animation/AudioDrivenAnimation/StreamingADA/Source/SpeechAnimationSolver/Private/SpeechAnimationSolverV3.cpp, строка 190 · function

```
bool FSpeechAnimationSolverV3::SolveAudioFrame(const FSpeechAnimationAudioFrame & InAudioFrame,FSpeechAnimationFrameData & OutFrameData)
```

AST · строки 190–260

```
192 Объявляет — const FSpeechAnimationAudioFrame* AudioFramePtr = nullptr;
194 Если (!ReformatAudio(InAudioFrame, AudioFramePtr))
196   Возвращает false
199 Если (!AudioFramePtr->bContiguous)
201   Вызывает InputBuffer.Reset()
202   Вызывает AudioBuffer.SetNumZeroed(16000)
203   Вызывает CurveValues.SetNumZeroed(81)
204   Вызывает Step.SetNumZeroed(1)
205   Вызывает FrameBuffer.SetNumUninitialized(320)
208 Вызывает InputBuffer.Append(AudioFramePtr->AudioSamples)
210 Цикл с условием — while (InputBuffer.Num() >= 320) // Do we have enough data to pass to the speech solve
212   Вызывает FMemory::Memcpy(FrameBuffer.GetData(), InputBuffer.GetData(), 320 * sizeof(float))
214   Записывает в InputBuffer значение TArray<float>(&InputBuffer.GetData()[320], InputBuffer.Num() - 320)
216   Если (AudioBuffer.Num() == 16000)
219     Вызывает FMemory::Memmove(AudioBuffer.GetData(), &AudioBuffer.GetData()[320], (16000 - 320) * sizeof(float))
220     Вызывает FMemory::Memcpy(&AudioBuffer.GetData()[16000 - 320], FrameBuffer.GetData(), 320 * sizeof(float))
223     Объявляет — TArray<float, TAlignedHeapAllocator<64>> MoodArray;
224     Вызывает MoodArray.SetNumZeroed(21)
225     Записывает в MoodArray[(uint8) AudioFramePtr->Mood] значение AudioFramePtr->MoodIntensity
228     Объявляет — TArray<int64, TAlignedHeapAllocator<64>> LookaheadArray;
229     Вызывает LookaheadArray.SetNumZeroed(1)
230     Записывает в LookaheadArray[0] значение AudioFramePtr->Lookahead / 20
233     Объявляет — TArray<UE::NNE::FTensorBindingCPU> Inputs, Outputs;
234     Записывает в Inputs значение { {(void*)AudioBuffer.GetData(), AudioBuffer.Num() * sizeof(float)}, {(void*)CurveValues.GetData(), CurveValues.Num() * sizeof(float)}, {(void*)MoodArray.GetData(), MoodArray.Num() * sizeof(float)}, {(void*)LookaheadArray.GetData(), LookaheadArray.Num() * sizeof(int64)}, {(void*)Step.GetData(), Step.Num() * sizeof(int64)} }
235     Записывает в Outputs значение { {(void*)CurveValues.GetData(), CurveValues.Num() * sizeof(float)}, {(void*)Step.GetData(), Step.Num() * sizeof(int64)} }
237     Если (Model->RunSync(Inputs, Outputs) != UE::NNE::EResultStatus::Ok)
239       Вызывает UE_LOGF(LogSpeechAnimationSolverV3, Warning, "Failed to run")
240       Возвращает false
243     Вызывает check(CurveNames.Num() == CurveValues.Num())
245     Записывает в AnimOut.AudioFrame значение InAudioFrame
246     Записывает в AnimOut.CurveNames значение CurveNames
247     Записывает в AnimOut.CurveValues значение CurveValues
248     Записывает в AnimOut.SolvedTime значение FPlatformTime::Seconds()
250   Иначе
253     Вызывает AudioBuffer.Append(FrameBuffer)
257 Записывает в OutFrameData значение AnimOut
259 Возвращает true
```

<a id="sym-34252"></a>

## FSpeechAnimationSolverV3::GetNumCurves

Plugins/Animation/AudioDrivenAnimation/StreamingADA/Source/SpeechAnimationSolver/Private/SpeechAnimationSolverV3.cpp, строка 262 · function

```
int32 FSpeechAnimationSolverV3::GetNumCurves()
```

Возвращает результат CurveNames.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 262–265

```
264 Возвращает CurveNames.Num()
```

<a id="sym-34253"></a>

## FSpeechAnimationSolverV3::GetCurveNames

Plugins/Animation/AudioDrivenAnimation/StreamingADA/Source/SpeechAnimationSolver/Private/SpeechAnimationSolverV3.cpp, строка 267 · function

```
const TArray<FName> & FSpeechAnimationSolverV3::GetCurveNames() const
```

Границы Ctags · строки 267–270

```
269 Возвращает CurveNames
```

<a id="sym-34254"></a>

## FSpeechAnimationSolverV3::ReformatAudio

Plugins/Animation/AudioDrivenAnimation/StreamingADA/Source/SpeechAnimationSolver/Private/SpeechAnimationSolverV3.cpp, строка 272 · function

```
bool FSpeechAnimationSolverV3::ReformatAudio(const FSpeechAnimationAudioFrame & InAudioFrame,const FSpeechAnimationAudioFrame * & OutAudioFramePtr)
```

AST · строки 272–344

```
274 Объявляет — const int32 NumChannels = 1;
275 Объявляет — const int32 SampleRate = 16000;
277 Если (InAudioFrame.NumChannels == NumChannels && InAudioFrame.SampleRate == SampleRate)
279   Записывает в OutAudioFramePtr значение &InAudioFrame
280   Возвращает true
283 Записывает в AudioFrameReformatted значение InAudioFrame
284 Записывает в OutAudioFramePtr значение &AudioFrameReformatted
286 Если (AudioFrameReformatted.NumChannels != NumChannels)
288   Если (AudioFrameReformatted.NumChannels == 2 && NumChannels == 1)
290     Объявляет — TArray<float> Mono;
291     Вызывает Mono.SetNumUninitialized(AudioFrameReformatted.SamplesCount)
293     Объявляет — const float* StereoData = AudioFrameReformatted.AudioSamples.GetData();
294     Объявляет — float* MonoData = Mono.GetData();
296     Цикл — for (int32 Index = 0; Index < AudioFrameReformatted.SamplesCount; ++Index, StereoData += 2, ++MonoData)
298       Записывает в *MonoData значение (StereoData[0] + StereoData[1]) / 2
301     Записывает в AudioFrameReformatted.NumChannels значение 1
302     Записывает в AudioFrameReformatted.AudioSamples значение Mono
304   Иначе
306     Вызывает UE_LOGF(LogSpeechAnimationSolverV3, Warning, "Unsupported channel mix - have %i want %i", AudioFrameReformatted.NumChannels, NumChannels)
307     Возвращает false
311 Если (AudioFrameReformatted.SampleRate != SampleRate)
313   Если (AudioFrameReformatted.SampleRate <= 0)
315     Вызывает UE_LOGF(LogSpeechAnimationSolverV3, Warning, "Sample rate too low")
316     Возвращает false
319   Если (!bResamplerInitialized)
321     Вызывает Resampler.Init(Audio::EResamplingMethod::ZeroOrderHold, float(SampleRate) / AudioFrameReformatted.SampleRate, 1)
322     Записывает в bResamplerInitialized значение true
325   Объявляет — TArray<float> ResampledBuffer;
326   Объявляет — const int32 ResampledSamplesCount = (float)AudioFrameReformatted.SamplesCount / (float)AudioFrameReformatted.SampleRate * SampleRate;
327   Вызывает ResampledBuffer.SetNumZeroed(ResampledSamplesCount)
329   Объявляет — int32 ResampledNumFrames = 0;
330   Если (Resampler.ProcessAudio(AudioFrameReformatted.AudioSamples.GetData(), AudioFrameReformatted.SamplesCount, true, ResampledBuffer.GetData(), ResampledSamplesCount, ResampledNumFrames) == 0)
332     Записывает в AudioFrameReformatted.SampleRate значение SampleRate
333     Записывает в AudioFrameReformatted.SamplesCount значение ResampledSamplesCount
334     Записывает в AudioFrameReformatted.AudioSamples значение ResampledBuffer
336   Иначе
338     Вызывает UE_LOGF(LogSpeechAnimationSolverV3, Warning, "Resampling failed")
339     Возвращает false
343 Возвращает true
```

<a id="sym-34255"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Animation/AudioDrivenAnimation/StreamingADA/Source/SpeechAnimationSolver/Private/SpeechAnimationSolverV4.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogSpeechAnimationSolverV4,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-34256"></a>

## FSpeechAnimationSolverV4::FSpeechAnimationSolverV4

Plugins/Animation/AudioDrivenAnimation/StreamingADA/Source/SpeechAnimationSolver/Private/SpeechAnimationSolverV4.cpp, строка 97 · function

```
FSpeechAnimationSolverV4::FSpeechAnimationSolverV4(const TObjectPtr<UNNEModelData> InModelData,const FString & InNNEBackend)
```

AST · строки 97–103

```
99 Вызывает check(CurveNamesV4.Num() == 81)
101 Записывает в ModelData значение InModelData
102 Записывает в NNEBackend значение InNNEBackend
```

<a id="sym-34257"></a>

## FSpeechAnimationSolverV4::Initialize

Plugins/Animation/AudioDrivenAnimation/StreamingADA/Source/SpeechAnimationSolver/Private/SpeechAnimationSolverV4.cpp, строка 105 · function

```
bool FSpeechAnimationSolverV4::Initialize()
```

AST · строки 105–179

```
107 Объявляет — using namespace UE::NNE;
109 Если (!ModelData)
111   Вызывает UE_LOGF(LogSpeechAnimationSolverV4, Warning, "Failed to load streaming speech to animation model")
112   Возвращает false
115 Если (NNEBackend == "NNERuntimeORTDml")
117   Объявляет — TWeakInterfacePtr<INNERuntimeGPU> Runtime = GetRuntime<INNERuntimeGPU>(NNEBackend);
118   Если (!Runtime.IsValid())
120     Вызывает UE_LOGF(LogSpeechAnimationSolverV4, Warning, "Failed to get %ls runtime", *NNEBackend)
121     Возвращает false
124   Объявляет — TSharedPtr<IModelGPU> GPUModel = Runtime->CreateModelGPU(ModelData);
125   Если (!GPUModel)
127     Вызывает UE_LOGF(LogSpeechAnimationSolverV4, Warning, "Failed to create GPU model")
128     Возвращает false
131   Записывает в Model значение GPUModel->CreateModelInstanceGPU()
133 Иначе
135   Объявляет — TWeakInterfacePtr<INNERuntimeCPU> Runtime = GetRuntime<INNERuntimeCPU>(NNEBackend);
136   Если (!Runtime.IsValid())
138     Вызывает UE_LOGF(LogSpeechAnimationSolverV4, Warning, "Failed to get %ls runtime", *NNEBackend)
139     Возвращает false
142   Объявляет — TSharedPtr<IModelCPU> CPUModel = Runtime->CreateModelCPU(ModelData);
143   Если (!CPUModel)
145     Вызывает UE_LOGF(LogSpeechAnimationSolverV4, Warning, "Failed to create CPU model")
146     Возвращает false
149   Записывает в Model значение CPUModel->CreateModelInstanceCPU()
152 Если (!Model)
154   Вызывает UE_LOGF(LogSpeechAnimationSolverV4, Warning, "Failed to create streaming speech to animation model")
155   Возвращает false
158 Объявляет — constexpr int32 BatchSize = 1;
160 Объявляет — FTensorShape TensorShape1 = FTensorShape::Make({ BatchSize, 16000 });
161 Объявляет — FTensorShape TensorShape2 = FTensorShape::Make({ BatchSize, 81 });
162 Объявляет — FTensorShape TensorShape3 = FTensorShape::Make({ BatchSize, 21 });
163 Объявляет — FTensorShape TensorShape4 = FTensorShape::Make({ BatchSize, 50, 21 });
164 Объявляет — FTensorShape TensorShape5 = FTensorShape::Make({ 3 });
165 Объявляет — FTensorShape TensorShape6 = FTensorShape::Make({ 2 });
166 Объявляет — FTensorShape TensorShape7 = FTensorShape::Make({ BatchSize });
167 Объявляет — FTensorShape TensorShape8 = FTensorShape::Make({ BatchSize });
169 Если (Model->SetInputTensorShapes({ TensorShape1, TensorShape2, TensorShape3, TensorShape4, TensorShape5, TensorShape6, TensorShape7, TensorShape8 }) != UE::NNE::EResultStatus::Ok)
171   Вызывает UE_LOGF(LogSpeechAnimationSolverV4, Warning, "Failed to set model input")
172   Вызывает Model.Reset()
173   Возвращает false
176 Вызывает ClearCache()
178 Возвращает true
```

<a id="sym-34258"></a>

## FSpeechAnimationSolverV4::ClearCache

Plugins/Animation/AudioDrivenAnimation/StreamingADA/Source/SpeechAnimationSolver/Private/SpeechAnimationSolverV4.cpp, строка 181 · function

```
void FSpeechAnimationSolverV4::ClearCache()
```

AST · строки 181–194

```
183 Вызывает InputBuffer.Reset()
184 Вызывает AudioBuffer.SetNumZeroed(16000)
185 Вызывает CurveValues.SetNumZeroed(81)
186 Вызывает MoodState.SetNumZeroed(50 * 21)
187 Вызывает BlinkBound.SetNumZeroed(3)
188 Записывает в BlinkBound[2] значение FMath::RandRange(3.0, 5.0) * 50
189 Вызывает BlinkSel.SetNumZeroed(2)
190 Вызывает Step.SetNumZeroed(1)
191 Вызывает FrameBuffer.SetNumUninitialized(320)
193 Записывает в AnimOut значение FSpeechAnimationFrameData()
```

<a id="sym-34259"></a>

## FSpeechAnimationSolverV4::SolveAudioFrame

Plugins/Animation/AudioDrivenAnimation/StreamingADA/Source/SpeechAnimationSolver/Private/SpeechAnimationSolverV4.cpp, строка 196 · function

```
bool FSpeechAnimationSolverV4::SolveAudioFrame(const FSpeechAnimationAudioFrame & InAudioFrame,FSpeechAnimationFrameData & OutFrameData)
```

AST · строки 196–289

```
198 Объявляет — const FSpeechAnimationAudioFrame* AudioFramePtr = nullptr;
200 Если (!ReformatAudio(InAudioFrame, AudioFramePtr))
202   Возвращает false
205 Если (!AudioFramePtr->bContiguous)
207   Вызывает InputBuffer.Reset()
208   Вызывает AudioBuffer.SetNumZeroed(16000)
209   Вызывает CurveValues.SetNumZeroed(81)
210   Вызывает MoodState.SetNumZeroed(50 * 21)
211   Вызывает BlinkBound.SetNumZeroed(3)
212   Записывает в BlinkBound[2] значение FMath::RandRange(3.0, 5.0) * 50
213   Вызывает BlinkSel.SetNumZeroed(2)
214   Вызывает Step.SetNumZeroed(1)
215   Вызывает FrameBuffer.SetNumUninitialized(320)
218 Вызывает InputBuffer.Append(AudioFramePtr->AudioSamples)
220 Цикл с условием — while (InputBuffer.Num() >= 320) // Do we have enough data to pass to the speech solve
222   Вызывает FMemory::Memcpy(FrameBuffer.GetData(), InputBuffer.GetData(), 320 * sizeof(float))
224   Записывает в InputBuffer значение TArray<float>(&InputBuffer.GetData()[320], InputBuffer.Num() - 320)
226   Если (AudioBuffer.Num() == 16000)
229     Вызывает FMemory::Memmove(AudioBuffer.GetData(), &AudioBuffer.GetData()[320], (16000 - 320) * sizeof(float))
230     Вызывает FMemory::Memcpy(&AudioBuffer.GetData()[16000 - 320], FrameBuffer.GetData(), 320 * sizeof(float))
233     Объявляет — TArray<float, TAlignedHeapAllocator<64>> MoodArray;
234     Вызывает MoodArray.SetNumZeroed(21)
235     Если (AudioFramePtr->Mood != EAudioDrivenAnimationMood::AutoDetect)
237       Записывает в MoodArray[(uint8)AudioFramePtr->Mood] значение AudioFramePtr->MoodIntensity
241     Объявляет — TArray<int64, TAlignedHeapAllocator<64>> LookaheadArray;
242     Вызывает LookaheadArray.SetNumZeroed(1)
243     Записывает в LookaheadArray[0] значение AudioFramePtr->Lookahead / 20
246     Объявляет — TArray<UE::NNE::FTensorBindingCPU> Inputs, Outputs;
247     Записывает в Inputs значение { {(void*)AudioBuffer.GetData(), AudioBuffer.Num() * sizeof(float)}, {(void*)CurveValues.GetData(), CurveValues.Num() * sizeof(float)}, {(void*)MoodArray.GetData(), MoodArray.Num() * sizeof(float)}, {(void*)MoodState.GetData(), MoodState.Num() * sizeof(float)}, {(void*)BlinkBound.GetData(), BlinkBound.Num() * sizeof(int64)}, {(void*)BlinkSel.GetData(), BlinkSel.Num() * sizeof(int64)}, {(void*)LookaheadArray.GetData(), LookaheadArray.Num() * sizeof(int64)}, {(void*)Step.GetData(), Step.Num() * sizeof(int64)} }
258     Записывает в Outputs значение { {(void*)CurveValues.GetData(), CurveValues.Num() * sizeof(float)}, {(void*)MoodState.GetData(), MoodState.Num() * sizeof(float)}, {(void*)BlinkBound.GetData(), BlinkBound.Num() * sizeof(int64)}, {(void*)BlinkSel.GetData(), BlinkSel.Num() * sizeof(int64)}, {(void*)Step.GetData(), Step.Num() * sizeof(int64)} }
266     Если (Model->RunSync(Inputs, Outputs) != UE::NNE::EResultStatus::Ok)
268       Вызывает UE_LOGF(LogSpeechAnimationSolverV4, Warning, "Failed to run")
269       Возвращает false
272     Вызывает check(CurveNamesV4.Num() == CurveValues.Num())
274     Записывает в AnimOut.AudioFrame значение InAudioFrame
275     Записывает в AnimOut.CurveNames значение CurveNamesV4
276     Записывает в AnimOut.CurveValues значение CurveValues
277     Записывает в AnimOut.SolvedTime значение FPlatformTime::Seconds()
279   Иначе
282     Вызывает AudioBuffer.Append(FrameBuffer)
286 Записывает в OutFrameData значение AnimOut
288 Возвращает true
```

<a id="sym-34260"></a>

## FSpeechAnimationSolverV4::GetNumCurves

Plugins/Animation/AudioDrivenAnimation/StreamingADA/Source/SpeechAnimationSolver/Private/SpeechAnimationSolverV4.cpp, строка 291 · function

```
int32 FSpeechAnimationSolverV4::GetNumCurves()
```

Возвращает результат CurveNamesV4.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 291–294

```
293 Возвращает CurveNamesV4.Num()
```

<a id="sym-34261"></a>

## FSpeechAnimationSolverV4::GetCurveNames

Plugins/Animation/AudioDrivenAnimation/StreamingADA/Source/SpeechAnimationSolver/Private/SpeechAnimationSolverV4.cpp, строка 296 · function

```
const TArray<FName> & FSpeechAnimationSolverV4::GetCurveNames() const
```

Границы Ctags · строки 296–299

```
298 Возвращает CurveNamesV4
```

<a id="sym-34262"></a>

## FSpeechAnimationSolverV4::ReformatAudio

Plugins/Animation/AudioDrivenAnimation/StreamingADA/Source/SpeechAnimationSolver/Private/SpeechAnimationSolverV4.cpp, строка 301 · function

```
bool FSpeechAnimationSolverV4::ReformatAudio(const FSpeechAnimationAudioFrame & InAudioFrame,const FSpeechAnimationAudioFrame * & OutAudioFramePtr)
```

AST · строки 301–373

```
303 Объявляет — const int32 NumChannels = 1;
304 Объявляет — const int32 SampleRate = 16000;
306 Если (InAudioFrame.NumChannels == NumChannels && InAudioFrame.SampleRate == SampleRate)
308   Записывает в OutAudioFramePtr значение &InAudioFrame
309   Возвращает true
312 Записывает в AudioFrameReformatted значение InAudioFrame
313 Записывает в OutAudioFramePtr значение &AudioFrameReformatted
315 Если (AudioFrameReformatted.NumChannels != NumChannels)
317   Если (AudioFrameReformatted.NumChannels == 2 && NumChannels == 1)
319     Объявляет — TArray<float> Mono;
320     Вызывает Mono.SetNumUninitialized(AudioFrameReformatted.SamplesCount)
322     Объявляет — const float* StereoData = AudioFrameReformatted.AudioSamples.GetData();
323     Объявляет — float* MonoData = Mono.GetData();
325     Цикл — for (int32 Index = 0; Index < AudioFrameReformatted.SamplesCount; ++Index, StereoData += 2, ++MonoData)
327       Записывает в *MonoData значение (StereoData[0] + StereoData[1]) / 2
330     Записывает в AudioFrameReformatted.NumChannels значение 1
331     Записывает в AudioFrameReformatted.AudioSamples значение Mono
333   Иначе
335     Вызывает UE_LOGF(LogSpeechAnimationSolverV4, Warning, "Unsupported channel mix - have %i want %i", AudioFrameReformatted.NumChannels, NumChannels)
336     Возвращает false
340 Если (AudioFrameReformatted.SampleRate != SampleRate)
342   Если (AudioFrameReformatted.SampleRate <= 0)
344     Вызывает UE_LOGF(LogSpeechAnimationSolverV4, Warning, "Sample rate too low")
345     Возвращает false
348   Если (!bResamplerInitialized)
350     Вызывает Resampler.Init(Audio::EResamplingMethod::ZeroOrderHold, float(SampleRate) / AudioFrameReformatted.SampleRate, 1)
351     Записывает в bResamplerInitialized значение true
354   Объявляет — TArray<float> ResampledBuffer;
355   Объявляет — const int32 ResampledSamplesCount = (float)AudioFrameReformatted.SamplesCount / (float)AudioFrameReformatted.SampleRate * SampleRate;
356   Вызывает ResampledBuffer.SetNumZeroed(ResampledSamplesCount)
358   Объявляет — int32 ResampledNumFrames = 0;
359   Если (Resampler.ProcessAudio(AudioFrameReformatted.AudioSamples.GetData(), AudioFrameReformatted.SamplesCount, true, ResampledBuffer.GetData(), ResampledSamplesCount, ResampledNumFrames) == 0)
361     Записывает в AudioFrameReformatted.SampleRate значение SampleRate
362     Записывает в AudioFrameReformatted.SamplesCount значение ResampledSamplesCount
363     Записывает в AudioFrameReformatted.AudioSamples значение ResampledBuffer
365   Иначе
367     Вызывает UE_LOGF(LogSpeechAnimationSolverV4, Warning, "Resampling failed")
368     Возвращает false
372 Возвращает true
```

<a id="sym-34263"></a>

## ISpeechAnimationSolver::~ISpeechAnimationSolver

Plugins/Animation/AudioDrivenAnimation/StreamingADA/Source/SpeechAnimationSolver/Public/ISpeechAnimationSolver.h, строка 21 · prototype

```
ISpeechAnimationSolver::~ISpeechAnimationSolver()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-34264"></a>

## ISpeechAnimationSolver::Initialize

Plugins/Animation/AudioDrivenAnimation/StreamingADA/Source/SpeechAnimationSolver/Public/ISpeechAnimationSolver.h, строка 24 · prototype

```
bool ISpeechAnimationSolver::Initialize()
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-34265"></a>

## ISpeechAnimationSolver::ClearCache

Plugins/Animation/AudioDrivenAnimation/StreamingADA/Source/SpeechAnimationSolver/Public/ISpeechAnimationSolver.h, строка 27 · prototype

```
void ISpeechAnimationSolver::ClearCache()
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-34266"></a>

## ISpeechAnimationSolver::SolveAudioFrame

Plugins/Animation/AudioDrivenAnimation/StreamingADA/Source/SpeechAnimationSolver/Public/ISpeechAnimationSolver.h, строка 30 · prototype

```
bool ISpeechAnimationSolver::SolveAudioFrame(const FSpeechAnimationAudioFrame & InAudioFrame,FSpeechAnimationFrameData & OutFrameData)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-34267"></a>

## ISpeechAnimationSolver::GetNumCurves

Plugins/Animation/AudioDrivenAnimation/StreamingADA/Source/SpeechAnimationSolver/Public/ISpeechAnimationSolver.h, строка 33 · prototype

```
int32 ISpeechAnimationSolver::GetNumCurves()
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-34268"></a>

## ISpeechAnimationSolver::GetCurveNames

Plugins/Animation/AudioDrivenAnimation/StreamingADA/Source/SpeechAnimationSolver/Public/ISpeechAnimationSolver.h, строка 36 · prototype

```
const TArray<FName> & ISpeechAnimationSolver::GetCurveNames() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-34269"></a>

## ISpeechAnimationSolver::GetLatestModelAssetPath

Plugins/Animation/AudioDrivenAnimation/StreamingADA/Source/SpeechAnimationSolver/Public/ISpeechAnimationSolver.h, строка 39 · prototype

```
UE_API FString ISpeechAnimationSolver::GetLatestModelAssetPath()
```

[Разбор связанной реализации](symbols-0035.md#sym-34246)

Комментарий исходника

```
@returns the asset path of the most up to date model
```

<a id="sym-34270"></a>

## FSpeechAnimationSolverV3::FSpeechAnimationSolverV3

Plugins/Animation/AudioDrivenAnimation/StreamingADA/Source/SpeechAnimationSolver/Public/SpeechAnimationSolverV3.h, строка 22 · prototype

```
UE_API FSpeechAnimationSolverV3::FSpeechAnimationSolverV3(const TObjectPtr<class UNNEModelData> InModelData,const FString & InNNEBackend)
```

[Разбор связанной реализации](symbols-0035.md#sym-34248)

<a id="sym-34271"></a>

## FSpeechAnimationSolverV3::Initialize

Plugins/Animation/AudioDrivenAnimation/StreamingADA/Source/SpeechAnimationSolver/Public/SpeechAnimationSolverV3.h, строка 25 · prototype

```
UE_API bool FSpeechAnimationSolverV3::Initialize()
```

[Разбор связанной реализации](symbols-0035.md#sym-34249)

Комментарий исходника

```
ISpeechAnimationSolver
```

<a id="sym-34272"></a>

## FSpeechAnimationSolverV3::ClearCache

Plugins/Animation/AudioDrivenAnimation/StreamingADA/Source/SpeechAnimationSolver/Public/SpeechAnimationSolverV3.h, строка 26 · prototype

```
UE_API void FSpeechAnimationSolverV3::ClearCache()
```

[Разбор связанной реализации](symbols-0035.md#sym-34250)

<a id="sym-34273"></a>

## FSpeechAnimationSolverV3::SolveAudioFrame

Plugins/Animation/AudioDrivenAnimation/StreamingADA/Source/SpeechAnimationSolver/Public/SpeechAnimationSolverV3.h, строка 27 · prototype

```
UE_API bool FSpeechAnimationSolverV3::SolveAudioFrame(const FSpeechAnimationAudioFrame & InAudioFrame,FSpeechAnimationFrameData & OutFrameData)
```

[Разбор связанной реализации](symbols-0035.md#sym-34251)

<a id="sym-34274"></a>

## FSpeechAnimationSolverV3::GetNumCurves

Plugins/Animation/AudioDrivenAnimation/StreamingADA/Source/SpeechAnimationSolver/Public/SpeechAnimationSolverV3.h, строка 28 · prototype

```
UE_API int32 FSpeechAnimationSolverV3::GetNumCurves()
```

[Разбор связанной реализации](symbols-0035.md#sym-34252)

<a id="sym-34275"></a>

## FSpeechAnimationSolverV3::GetCurveNames

Plugins/Animation/AudioDrivenAnimation/StreamingADA/Source/SpeechAnimationSolver/Public/SpeechAnimationSolverV3.h, строка 29 · prototype

```
UE_API const TArray<FName> & FSpeechAnimationSolverV3::GetCurveNames() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34253)

<a id="sym-34276"></a>

## FSpeechAnimationSolverV3::ReformatAudio

Plugins/Animation/AudioDrivenAnimation/StreamingADA/Source/SpeechAnimationSolver/Public/SpeechAnimationSolverV3.h, строка 48 · prototype

```
bool FSpeechAnimationSolverV3::ReformatAudio(const FSpeechAnimationAudioFrame & InAudioFrame,const FSpeechAnimationAudioFrame * & OutAudioFramePtr)
```

[Разбор связанной реализации](symbols-0035.md#sym-34254)

<a id="sym-34277"></a>

## FSpeechAnimationSolverV4::FSpeechAnimationSolverV4

Plugins/Animation/AudioDrivenAnimation/StreamingADA/Source/SpeechAnimationSolver/Public/SpeechAnimationSolverV4.h, строка 22 · prototype

```
UE_API FSpeechAnimationSolverV4::FSpeechAnimationSolverV4(const TObjectPtr<class UNNEModelData> InModelData,const FString & InNNEBackend)
```

[Разбор связанной реализации](symbols-0035.md#sym-34256)

<a id="sym-34278"></a>

## FSpeechAnimationSolverV4::Initialize

Plugins/Animation/AudioDrivenAnimation/StreamingADA/Source/SpeechAnimationSolver/Public/SpeechAnimationSolverV4.h, строка 25 · prototype

```
UE_API bool FSpeechAnimationSolverV4::Initialize()
```

[Разбор связанной реализации](symbols-0035.md#sym-34257)

Комментарий исходника

```
ISpeechAnimationSolver
```

<a id="sym-34279"></a>

## FSpeechAnimationSolverV4::ClearCache

Plugins/Animation/AudioDrivenAnimation/StreamingADA/Source/SpeechAnimationSolver/Public/SpeechAnimationSolverV4.h, строка 26 · prototype

```
UE_API void FSpeechAnimationSolverV4::ClearCache()
```

[Разбор связанной реализации](symbols-0035.md#sym-34258)

<a id="sym-34280"></a>

## FSpeechAnimationSolverV4::SolveAudioFrame

Plugins/Animation/AudioDrivenAnimation/StreamingADA/Source/SpeechAnimationSolver/Public/SpeechAnimationSolverV4.h, строка 27 · prototype

```
UE_API bool FSpeechAnimationSolverV4::SolveAudioFrame(const FSpeechAnimationAudioFrame & InAudioFrame,FSpeechAnimationFrameData & OutFrameData)
```

[Разбор связанной реализации](symbols-0035.md#sym-34259)

<a id="sym-34281"></a>

## FSpeechAnimationSolverV4::GetNumCurves

Plugins/Animation/AudioDrivenAnimation/StreamingADA/Source/SpeechAnimationSolver/Public/SpeechAnimationSolverV4.h, строка 28 · prototype

```
UE_API int32 FSpeechAnimationSolverV4::GetNumCurves()
```

[Разбор связанной реализации](symbols-0035.md#sym-34260)

<a id="sym-34282"></a>

## FSpeechAnimationSolverV4::GetCurveNames

Plugins/Animation/AudioDrivenAnimation/StreamingADA/Source/SpeechAnimationSolver/Public/SpeechAnimationSolverV4.h, строка 29 · prototype

```
UE_API const TArray<FName> & FSpeechAnimationSolverV4::GetCurveNames() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34261)

<a id="sym-34283"></a>

## FSpeechAnimationSolverV4::ReformatAudio

Plugins/Animation/AudioDrivenAnimation/StreamingADA/Source/SpeechAnimationSolver/Public/SpeechAnimationSolverV4.h, строка 51 · prototype

```
bool FSpeechAnimationSolverV4::ReformatAudio(const FSpeechAnimationAudioFrame & InAudioFrame,const FSpeechAnimationAudioFrame * & OutAudioFramePtr)
```

[Разбор связанной реализации](symbols-0035.md#sym-34262)

<a id="sym-34284"></a>

## IMPLEMENT_MODULE

Plugins/Animation/BlendSpaceMotionAnalysis/Source/BlendSpaceMotionAnalysis/Private/BlendSpaceMotionAnalysis.cpp, строка 9 · prototype

```
IMPLEMENT_MODULE(FBlendSpaceMotionAnalysis,BlendSpaceMotionAnalysis)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-34285"></a>

## FBlendSpaceMotionAnalysisFeature::CalculateSampleValue

Plugins/Animation/BlendSpaceMotionAnalysis/Source/BlendSpaceMotionAnalysis/Private/BlendSpaceMotionAnalysis.cpp, строка 20 · prototype

```
bool FBlendSpaceMotionAnalysisFeature::CalculateSampleValue(float & Result,const UBlendSpace & BlendSpace,const UAnalysisProperties * AnalysisProperties,const UAnimSequence & Animation,const float RateScale) const
```

[Разбор связанной реализации](symbols-0035.md#sym-34290)

Комментарий исходника

```
This should process the animation according to the analysis properties, or return false if that is not possible.
```

<a id="sym-34286"></a>

## FBlendSpaceMotionAnalysisFeature::MakeAnalysisProperties

Plugins/Animation/BlendSpaceMotionAnalysis/Source/BlendSpaceMotionAnalysis/Private/BlendSpaceMotionAnalysis.cpp, строка 29 · prototype

```
UAnalysisProperties * FBlendSpaceMotionAnalysisFeature::MakeAnalysisProperties(UObject * Outer,const FString & FunctionName) const
```

[Разбор связанной реализации](symbols-0035.md#sym-34289)

Комментарий исходника

```
This should return an instance derived from UAnalysisProperties that is suitable for the Function. The caller
will pass in a suitable owning object, outer, that the implementation should assign as owner of the newly created
object.
```

<a id="sym-34287"></a>

## FBlendSpaceMotionAnalysisFeature::GetAnalysisFunctions

Plugins/Animation/BlendSpaceMotionAnalysis/Source/BlendSpaceMotionAnalysis/Private/BlendSpaceMotionAnalysis.cpp, строка 32 · prototype

```
TArray<FString> FBlendSpaceMotionAnalysisFeature::GetAnalysisFunctions() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34288)

Комментарий исходника

```
This should return the names of the functions handled
```

<a id="sym-34288"></a>

## FBlendSpaceMotionAnalysisFeature::GetAnalysisFunctions

Plugins/Animation/BlendSpaceMotionAnalysis/Source/BlendSpaceMotionAnalysis/Private/BlendSpaceMotionAnalysis.cpp, строка 38 · function

```
TArray<FString> FBlendSpaceMotionAnalysisFeature::GetAnalysisFunctions() const
```

AST · строки 38–46

```
40 Объявляет — TArray<FString> Functions = { TEXT("Locomotion"), TEXT("RootMotion") };
45 Возвращает Functions
```

<a id="sym-34289"></a>

## FBlendSpaceMotionAnalysisFeature::MakeAnalysisProperties

Plugins/Animation/BlendSpaceMotionAnalysis/Source/BlendSpaceMotionAnalysis/Private/BlendSpaceMotionAnalysis.cpp, строка 49 · function

```
UAnalysisProperties * FBlendSpaceMotionAnalysisFeature::MakeAnalysisProperties(UObject * Outer,const FString & FunctionName) const
```

AST · строки 49–66

```
51 Объявляет — UAnalysisProperties* Result = nullptr;
52 Если (FunctionName.Equals(TEXT("RootMotion")))
54   Записывает в Result значение NewObject<URootMotionAnalysisProperties>(Outer)
56 Иначе
56   Если (FunctionName.Equals(TEXT("Locomotion")))
58     Записывает в Result значение NewObject<ULocomotionAnalysisProperties>(Outer)
61 Если (Result)
63   Записывает в Result->Function значение FunctionName
65 Возвращает Result
```

<a id="sym-34290"></a>

## FBlendSpaceMotionAnalysisFeature::CalculateSampleValue

Plugins/Animation/BlendSpaceMotionAnalysis/Source/BlendSpaceMotionAnalysis/Private/BlendSpaceMotionAnalysis.cpp, строка 69 · function

```
bool FBlendSpaceMotionAnalysisFeature::CalculateSampleValue(float & Result,const UBlendSpace & BlendSpace,const UAnalysisProperties * AnalysisProperties,const UAnimSequence & Animation,const float RateScale) const
```

AST · строки 69–91

```
75 Если (!AnalysisProperties)
77   Возвращает false
79 Объявляет — const FString& FunctionName = AnalysisProperties->Function;
80 Если (FunctionName.Equals(TEXT("RootMotion")))
82   Возвращает CalculateRootMotion( Result, BlendSpace, Cast<URootMotionAnalysisProperties>(AnalysisProperties), Animation, RateScale)
85 Иначе
85   Если (FunctionName.Equals(TEXT("Locomotion")))
87     Возвращает CalculateLocomotion( Result, BlendSpace, Cast<ULocomotionAnalysisProperties>(AnalysisProperties), Animation, RateScale)
90 Возвращает false
```

<a id="sym-34291"></a>

## FBlendSpaceMotionAnalysis::StartupModule

Plugins/Animation/BlendSpaceMotionAnalysis/Source/BlendSpaceMotionAnalysis/Private/BlendSpaceMotionAnalysis.cpp, строка 94 · function

```
void FBlendSpaceMotionAnalysis::StartupModule()
```

AST · строки 94–97

```
96 Вызывает IModularFeatures::Get().RegisterModularFeature(IBlendSpaceAnalysisFeature::GetModuleFeatureName(), &BlendSpaceMotionAnalysisFeature)
```

<a id="sym-34292"></a>

## FBlendSpaceMotionAnalysis::ShutdownModule

Plugins/Animation/BlendSpaceMotionAnalysis/Source/BlendSpaceMotionAnalysis/Private/BlendSpaceMotionAnalysis.cpp, строка 99 · function

```
void FBlendSpaceMotionAnalysis::ShutdownModule()
```

AST · строки 99–102

```
101 Вызывает IModularFeatures::Get().UnregisterModularFeature(IBlendSpaceAnalysisFeature::GetModuleFeatureName(), &BlendSpaceMotionAnalysisFeature)
```

<a id="sym-34293"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Animation/BlendSpaceMotionAnalysis/Source/BlendSpaceMotionAnalysis/Private/LocomotionAnalysis.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogLocomotionAnalysis,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-34294"></a>

## ULocomotionAnalysisProperties::InitializeFromCache

Plugins/Animation/BlendSpaceMotionAnalysis/Source/BlendSpaceMotionAnalysis/Private/LocomotionAnalysis.cpp, строка 13 · function

```
void ULocomotionAnalysisProperties::InitializeFromCache(TObjectPtr<UCachedAnalysisProperties> Cache)
```

AST · строки 13–32

```
15 Если (Cache)
17   Объявляет — UCachedAnalysisProperties* CachePtr = Cache.Get();
18   Объявляет — UCachedMotionAnalysisProperties* CachedMotionAnalysisPropertiesPtr = Cast<UCachedMotionAnalysisProperties>(CachePtr);
19   Если (!CachedMotionAnalysisPropertiesPtr)
22     Записывает в CachedMotionAnalysisPropertiesPtr значение NewObject<UCachedMotionAnalysisProperties>(CachePtr->GetOuter())
23     Вызывает CachedMotionAnalysisPropertiesPtr->CopyFrom(*CachePtr)
24     Записывает в Cache значение CachedMotionAnalysisPropertiesPtr
26   Записывает в FunctionAxis значение CachedMotionAnalysisPropertiesPtr->LocomotionFunctionAxis
27   Записывает в PrimaryBoneSocket значение CachedMotionAnalysisPropertiesPtr->BoneSocket1
28   Записывает в SecondaryBoneSocket значение CachedMotionAnalysisPropertiesPtr->BoneSocket2
29   Записывает в CharacterFacingAxis значение CachedMotionAnalysisPropertiesPtr->CharacterFacingAxis
30   Записывает в CharacterUpAxis значение CachedMotionAnalysisPropertiesPtr->CharacterUpAxis
```

<a id="sym-34295"></a>

## ULocomotionAnalysisProperties::MakeCache

Plugins/Animation/BlendSpaceMotionAnalysis/Source/BlendSpaceMotionAnalysis/Private/LocomotionAnalysis.cpp, строка 35 · function

```
void ULocomotionAnalysisProperties::MakeCache(TObjectPtr<UCachedAnalysisProperties> & Cache,UBlendSpace * BlendSpace)
```

AST · строки 35–53

```
37 Объявляет — UCachedMotionAnalysisProperties* CachedMotionAnalysisPropertiesPtr = Cast<UCachedMotionAnalysisProperties>(Cache.Get());
38 Если (!CachedMotionAnalysisPropertiesPtr)
41   Записывает в CachedMotionAnalysisPropertiesPtr значение NewObject<UCachedMotionAnalysisProperties>(BlendSpace)
42   Если (Cache.Get())
44     Вызывает CachedMotionAnalysisPropertiesPtr->CopyFrom(*Cache.Get())
46   Записывает в Cache значение CachedMotionAnalysisPropertiesPtr
48 Записывает в CachedMotionAnalysisPropertiesPtr->LocomotionFunctionAxis значение FunctionAxis
49 Записывает в CachedMotionAnalysisPropertiesPtr->BoneSocket1 значение PrimaryBoneSocket
50 Записывает в CachedMotionAnalysisPropertiesPtr->BoneSocket2 значение SecondaryBoneSocket
51 Записывает в CachedMotionAnalysisPropertiesPtr->CharacterFacingAxis значение CharacterFacingAxis
52 Записывает в CachedMotionAnalysisPropertiesPtr->CharacterUpAxis значение CharacterUpAxis
```

<a id="sym-34296"></a>

## CalculateLocomotionVelocity

Plugins/Animation/BlendSpaceMotionAnalysis/Source/BlendSpaceMotionAnalysis/Private/LocomotionAnalysis.cpp, строка 58 · function

```
bool CalculateLocomotionVelocity(FVector & Result,const UBlendSpace & BlendSpace,const ULocomotionAnalysisProperties * AnalysisProperties,const FBoneSocketTarget & BoneSocket,const UAnimSequence & Animation,const float RateScale)
```

AST · строки 58–262

```
66 Объявляет — const int32 NumSampledKeys = Animation.GetNumberOfSampledKeys();
67 Если (!AnalysisProperties || NumSampledKeys <= 0)
69   Возвращает false
71 Если (NumSampledKeys == 1)
73   Вызывает Result.Set(0, 0, 0)
74   Возвращает true
77 Объявляет — FTransform BoneOffset;
78 Объявляет — FName BoneName;
79 Если (!BlendSpaceAnalysis::GetBoneInfo(Animation, BoneSocket, BoneOffset, BoneName))
81   Возвращает false
85 Объявляет — FTransform FrameTM = FTransform::Identity;
86 Объявляет — FVector FrameFacingDir, FrameUpDir, FrameRightDir;
87 Вызывает BlendSpaceAnalysis::GetFrameDirs(FrameFacingDir, FrameUpDir, FrameRightDir, FrameTM, AnalysisProperties)
90 Объявляет — double DeltaTime = Animation.GetPlayLength() / double(NumSampledKeys);
95 Объявляет — double MinHeight = DBL_MAX;
96 Объявляет — double MaxHeight = -DBL_MAX;
97 Объявляет — FVector AveragePos(0);
98 Объявляет — TArray<FVector> Positions;
99 Вызывает Positions.SetNum(NumSampledKeys)
100 Цикл — for (int32 Key = 0; Key != NumSampledKeys; ++Key)
102   Объявляет — FTransform BoneTM = BlendSpaceAnalysis::GetBoneTransform(Animation, Key, BoneName);
103   Объявляет — FTransform TM = BoneOffset * BoneTM;
104   Объявляет — FVector Pos = TM.GetTranslation();
105   Записывает в Positions[Key] значение Pos
106   Объявляет — double Height = Pos | FrameUpDir;
107   Записывает в MinHeight значение FMath::Min(MinHeight, Height)
108   Записывает в MaxHeight значение FMath::Max(MaxHeight, Height)
109   Обновляет AveragePos операцией += с Pos
110   Ветка препроцессора — #ifdef ANALYSIS_VERBOSE_LOG
111     Вызывает UE_LOGF(LogAnimation, Log, "Pos %f %f %f", Pos.X, Pos.Y, Pos.Z)
114 Обновляет AveragePos операцией /= с NumSampledKeys
117 Объявляет — TArray<FVector> Velocities;
118 Вызывает Velocities.SetNum(NumSampledKeys)
119 Цикл — for (int32 Key = 0; Key != NumSampledKeys; ++Key)
121   Объявляет — int32 PrevKey = (Key + NumSampledKeys - 1) % NumSampledKeys;
122   Объявляет — int32 NextKey = (Key + 1) % NumSampledKeys;
123   Записывает в Velocities[Key] значение (Positions[NextKey] - Positions[PrevKey]) / (2.0 * DeltaTime)
126 Объявляет — FVector BiasedFootVel(0);
127 Объявляет — double TotalWeight = 0;
128 Цикл — for (int32 Key = 0 ; Key != NumSampledKeys ; ++Key)
130   Объявляет — double Height = Positions[Key] | FrameUpDir;
131   Объявляет — double Weight = 1.0 - (Height - MinHeight) / (MaxHeight - MinHeight);
132   Обновляет BiasedFootVel операцией += с Velocities[Key] * Weight
133   Обновляет TotalWeight операцией += с Weight
135 Обновляет BiasedFootVel операцией /= с TotalWeight
137 Если (BiasedFootVel.IsNearlyZero())
139   Вызывает Result.Set(0, 0, 0)
140   Возвращает true
143 Объявляет — FVector ApproxLocoDir = -BiasedFootVel.GetSafeNormal();
147 Объявляет — TArray<int32> Mask;
148 Вызывает Mask.SetNum(NumSampledKeys)
149 Цикл — for (int32 Key = 0 ; Key != NumSampledKeys ; ++Key)
151   Записывает в Mask[Key] значение (Velocities[Key] | ApproxLocoDir) >= 0 ? 0 : 1
154 Объявляет — int32 StartKey = -1;
155 Объявляет — TArray<int32> Mask1 = Mask;
156 Объявляет — bool bRepeat = true;
157 Объявляет — int32 MaxMask = 0;
158 Объявляет — int32 PrevNumFound = NumSampledKeys + 1;
159 Цикл с условием — while (bRepeat)
161   Записывает в bRepeat значение false
162   Объявляет — int32 NumFound = 0;
163   Цикл — for (int32 Key = 0 ; Key != NumSampledKeys ; ++Key)
165     Если (Mask[Key] > 0)
167       Объявляет — int32 PrevKey = (Key + NumSampledKeys - 1) % NumSampledKeys;
168       Объявляет — int32 NextKey = (Key + 1) % NumSampledKeys;
169       Если (Mask[PrevKey] == Mask[Key] && Mask[NextKey] == Mask[Key])
171         Операция — ++Mask1[Key]
172         Записывает в MaxMask значение FMath::Max(MaxMask, Mask1[Key])
173         Записывает в bRepeat значение true
174         Операция — ++NumFound
178   Записывает в Mask значение Mask1
181   Если (NumFound >= PrevNumFound)
183     Записывает в bRepeat значение false
185   Иначе
187     Записывает в PrevNumFound значение NumFound
192 Объявляет — int32 AZeroKey = 0;
193 Цикл — for (int32 Key = 0 ; Key != NumSampledKeys ; ++Key)
195   Если (Mask[Key] == 0)
197     Записывает в AZeroKey значение Key
206 Объявляет — int32 Threshold = FMath::Max(MaxMask / 2, 1);
207 Объявляет — int32 Num = 0;
208 Объявляет — FVector AverageFootVel(0);
209 Объявляет — double BestSpeed = 0;
210 Объявляет — int32 BestSpeedKey = 0;
211 Цикл — for (int32 K = AZeroKey ; K != AZeroKey + NumSampledKeys ; ++K)
213   Объявляет — int32 Key = K % NumSampledKeys;
214   Если (Mask[Key] >= Threshold)
216     Объявляет — double Speed = Velocities[Key].Size();
217     Ветка препроцессора — #ifdef ANALYSIS_VERBOSE_LOG
218       Вызывает UE_LOGF(LogAnimation, Log, "Candidate %d Mask %d vel = %f %f %f, speed = %f", Key, Mask[Key], Velocities[Key].X, Velocities[Key].Y, Velocities[Key].Z, Speed)
221     Если (Speed > BestSpeed)
223       Записывает в BestSpeed значение Speed
224       Записывает в BestSpeedKey значение Key
227   Иначе
229     Если (BestSpeed > 0)
231       Ветка препроцессора — #ifdef ANALYSIS_VERBOSE_LOG
232         Вызывает UE_LOGF(LogAnimation, Log, "Picked Candidate %d vel = %f %f %f, speed = %f", BestSpeedKey, Velocities[BestSpeedKey].X, Velocities[BestSpeedKey].Y, Velocities[BestSpeedKey].Z, BestSpeed)
235       Обновляет AverageFootVel операцией += с Velocities[BestSpeedKey]
236       Операция — ++Num
237       Записывает в BestSpeed значение 0
242 Если (BestSpeed > 0)
244   Ветка препроцессора — #ifdef ANALYSIS_VERBOSE_LOG
245     Вызывает UE_LOGF(LogAnimation, Log, "Picked Candidate %d vel = %f %f %f, speed = %f", BestSpeedKey, Velocities[BestSpeedKey].X, Velocities[BestSpeedKey].Y, Velocities[BestSpeedKey].Z, BestSpeed)
248   Обновляет AverageFootVel операцией += с Velocities[BestSpeedKey]
249   Операция — ++Num
250   Записывает в BestSpeed значение 0
253 Обновляет AverageFootVel операцией /= с Num
254 Объявляет — double FacingVel = -AverageFootVel | FrameFacingDir;
255 Объявляет — double RightVel = -AverageFootVel | FrameRightDir;
256 Объявляет — double UpVel = -AverageFootVel | FrameUpDir;
258 Вызывает Result.Set(FacingVel, RightVel, UpVel)
259 Обновляет Result операцией *= с Animation.RateScale * RateScale
260 Вызывает UE_LOGF(LogAnimation, Log, "%ls Locomotion vel = %f %f %f", *BoneName.ToString(), Result.X, Result.Y, Result.Z)
261 Возвращает true
```

<a id="sym-34297"></a>

## CalculateLocomotionVelocity

Plugins/Animation/BlendSpaceMotionAnalysis/Source/BlendSpaceMotionAnalysis/Private/LocomotionAnalysis.cpp, строка 265 · function

```
bool CalculateLocomotionVelocity(FVector & Result,const UBlendSpace & BlendSpace,const ULocomotionAnalysisProperties * AnalysisProperties,const UAnimSequence & Animation,const float RateScale)
```

AST · строки 265–305

```
272 Если (!AnalysisProperties)
274   Возвращает false
277 Объявляет — FVector Result1, Result2;
278 Объявляет — int32 Num = 0;
279 Вызывает Result.Set(0, 0, 0)
280 Если (CalculateLocomotionVelocity(Result1, BlendSpace, AnalysisProperties, AnalysisProperties->PrimaryBoneSocket, Animation, RateScale))
283   Ветка препроцессора — #ifdef ANALYSIS_VERBOSE_LOG
284     Вызывает UE_LOGF(LogAnimation, Log, "Loco vel from primary = %f %f %f", Result1.X, Result1.Y, Result1.Z)
286   Обновляет Result операцией += с Result1
287   Операция — ++Num
289 Если (CalculateLocomotionVelocity(Result2, BlendSpace, AnalysisProperties, AnalysisProperties->SecondaryBoneSocket, Animation, RateScale))
292   Ветка препроцессора — #ifdef ANALYSIS_VERBOSE_LOG
293     Вызывает UE_LOGF(LogAnimation, Log, "Loco vel from secondary = %f %f %f", Result2.X, Result2.Y, Result2.Z)
295   Обновляет Result операцией += с Result2
296   Операция — ++Num
298 Если (Num)
300   Обновляет Result операцией /= с Num
301   Вызывает UE_LOGF(LogAnimation, Log, "Loco vel = %f %f %f", Result.X, Result.Y, Result.Z)
302   Возвращает true
304 Возвращает false
```

<a id="sym-34298"></a>

## CalculateLocomotionSpeed

Plugins/Animation/BlendSpaceMotionAnalysis/Source/BlendSpaceMotionAnalysis/Private/LocomotionAnalysis.cpp, строка 309 · function

```
bool CalculateLocomotionSpeed(double & Result,const UBlendSpace & BlendSpace,const ULocomotionAnalysisProperties * AnalysisProperties,const UAnimSequence & Animation,const float RateScale)
```

AST · строки 309–323

```
316 Объявляет — FVector Movement;
317 Если (CalculateLocomotionVelocity(Movement, BlendSpace, AnalysisProperties, Animation, RateScale))
319   Записывает в Result значение Movement.Size()
320   Возвращает true
322 Возвращает false
```

<a id="sym-34299"></a>

## CalculateLocomotionDirection

Plugins/Animation/BlendSpaceMotionAnalysis/Source/BlendSpaceMotionAnalysis/Private/LocomotionAnalysis.cpp, строка 327 · function

```
bool CalculateLocomotionDirection(double & Result,const UBlendSpace & BlendSpace,const ULocomotionAnalysisProperties * AnalysisProperties,const UAnimSequence & Animation,const float RateScale)
```

AST · строки 327–341

```
334 Объявляет — FVector Movement;
335 Если (CalculateLocomotionVelocity(Movement, BlendSpace, AnalysisProperties, Animation, RateScale))
337   Записывает в Result значение FMath::RadiansToDegrees(FMath::Atan2(Movement.Y, Movement.X))
338   Возвращает true
340 Возвращает false
```

<a id="sym-34300"></a>

## CalculateLocomotionForwardSpeed

Plugins/Animation/BlendSpaceMotionAnalysis/Source/BlendSpaceMotionAnalysis/Private/LocomotionAnalysis.cpp, строка 345 · function

```
bool CalculateLocomotionForwardSpeed(double & Result,const UBlendSpace & BlendSpace,const ULocomotionAnalysisProperties * AnalysisProperties,const UAnimSequence & Animation,const float RateScale)
```

AST · строки 345–359

```
352 Объявляет — FVector Movement;
353 Если (CalculateLocomotionVelocity(Movement, BlendSpace, AnalysisProperties, Animation, RateScale))
355   Записывает в Result значение Movement.X
356   Возвращает true
358 Возвращает false
```

<a id="sym-34301"></a>

## CalculateLocomotionUpwardSpeed

Plugins/Animation/BlendSpaceMotionAnalysis/Source/BlendSpaceMotionAnalysis/Private/LocomotionAnalysis.cpp, строка 363 · function

```
bool CalculateLocomotionUpwardSpeed(double & Result,const UBlendSpace & BlendSpace,const ULocomotionAnalysisProperties * AnalysisProperties,const UAnimSequence & Animation,const float RateScale)
```

AST · строки 363–377

```
370 Объявляет — FVector Movement;
371 Если (CalculateLocomotionVelocity(Movement, BlendSpace, AnalysisProperties, Animation, RateScale))
373   Записывает в Result значение Movement.Z
374   Возвращает true
376 Возвращает false
```

<a id="sym-34302"></a>

## CalculateLocomotionRightwardSpeed

Plugins/Animation/BlendSpaceMotionAnalysis/Source/BlendSpaceMotionAnalysis/Private/LocomotionAnalysis.cpp, строка 381 · function

```
bool CalculateLocomotionRightwardSpeed(double & Result,const UBlendSpace & BlendSpace,const ULocomotionAnalysisProperties * AnalysisProperties,const UAnimSequence & Animation,const float RateScale)
```

AST · строки 381–395

```
388 Объявляет — FVector Movement;
389 Если (CalculateLocomotionVelocity(Movement, BlendSpace, AnalysisProperties, Animation, RateScale))
391   Записывает в Result значение Movement.Y
392   Возвращает true
394 Возвращает false
```

<a id="sym-34303"></a>

## CalculateLocomotionForwardSlope

Plugins/Animation/BlendSpaceMotionAnalysis/Source/BlendSpaceMotionAnalysis/Private/LocomotionAnalysis.cpp, строка 399 · function

```
bool CalculateLocomotionForwardSlope(double & Result,const UBlendSpace & BlendSpace,const ULocomotionAnalysisProperties * AnalysisProperties,const UAnimSequence & Animation,const float RateScale)
```

AST · строки 399–421

```
406 Объявляет — FVector Movement;
407 Если (CalculateLocomotionVelocity(Movement, BlendSpace, AnalysisProperties, Animation, RateScale))
409   Если (Movement.X >= 0)
411     Записывает в Result значение FMath::RadiansToDegrees(FMath::Atan2(Movement.Z, Movement.X))
413   Иначе
415     Записывает в Result значение FMath::RadiansToDegrees(FMath::Atan2(-Movement.Z, -Movement.X))
418   Возвращает true
420 Возвращает false
```

<a id="sym-34304"></a>

## CalculateLocomotionRightwardSlope

Plugins/Animation/BlendSpaceMotionAnalysis/Source/BlendSpaceMotionAnalysis/Private/LocomotionAnalysis.cpp, строка 425 · function

```
bool CalculateLocomotionRightwardSlope(double & Result,const UBlendSpace & BlendSpace,const ULocomotionAnalysisProperties * AnalysisProperties,const UAnimSequence & Animation,const float RateScale)
```

AST · строки 425–446

```
432 Объявляет — FVector Movement;
433 Если (CalculateLocomotionVelocity(Movement, BlendSpace, AnalysisProperties, Animation, RateScale))
435   Если (Movement.Y > 0)
437     Записывает в Result значение FMath::RadiansToDegrees(FMath::Atan2(Movement.Z, Movement.Y))
439   Иначе
441     Записывает в Result значение FMath::RadiansToDegrees(FMath::Atan2(-Movement.Z, -Movement.Y))
443   Возвращает true
445 Возвращает false
```

<a id="sym-34305"></a>

## CalculateLocomotion

Plugins/Animation/BlendSpaceMotionAnalysis/Source/BlendSpaceMotionAnalysis/Private/LocomotionAnalysis.cpp, строка 449 · function

```
bool CalculateLocomotion(double & Result,const UBlendSpace & BlendSpace,const ULocomotionAnalysisProperties * AnalysisProperties,const UAnimSequence & Animation,const float RateScale)
```

AST · строки 449–480

```
456 Если (!AnalysisProperties)
458   Возвращает false
461 Выбор ветви — switch (AnalysisProperties->FunctionAxis)
463   Ветка EAnalysisLocomotionAxis::Speed
464     Возвращает CalculateLocomotionSpeed(Result, BlendSpace, AnalysisProperties, Animation, RateScale)
465   Ветка EAnalysisLocomotionAxis::Direction
466     Возвращает CalculateLocomotionDirection(Result, BlendSpace, AnalysisProperties, Animation, RateScale)
467   Ветка EAnalysisLocomotionAxis::ForwardSpeed
468     Возвращает CalculateLocomotionForwardSpeed(Result, BlendSpace, AnalysisProperties, Animation, RateScale)
469   Ветка EAnalysisLocomotionAxis::RightwardSpeed
470     Возвращает CalculateLocomotionRightwardSpeed(Result, BlendSpace, AnalysisProperties, Animation, RateScale)
471   Ветка EAnalysisLocomotionAxis::UpwardSpeed
472     Возвращает CalculateLocomotionUpwardSpeed(Result, BlendSpace, AnalysisProperties, Animation, RateScale)
473   Ветка EAnalysisLocomotionAxis::ForwardSlope
474     Возвращает CalculateLocomotionForwardSlope(Result, BlendSpace, AnalysisProperties, Animation, RateScale)
475   Ветка EAnalysisLocomotionAxis::RightwardSlope
476     Возвращает CalculateLocomotionRightwardSlope(Result, BlendSpace, AnalysisProperties, Animation, RateScale)
477   Ветка default
478     Возвращает false
```

<a id="sym-34306"></a>

## CalculateLocomotion

Plugins/Animation/BlendSpaceMotionAnalysis/Source/BlendSpaceMotionAnalysis/Private/LocomotionAnalysis.cpp, строка 485 · function

```
bool CalculateLocomotion(float & Result,const UBlendSpace & BlendSpace,const ULocomotionAnalysisProperties * AnalysisProperties,const UAnimSequence & Animation,const float RateScale)
```

AST · строки 485–496

```
492 Объявляет — double ResultDouble = Result;
493 Объявляет — bool bResult = CalculateLocomotion(ResultDouble, BlendSpace, AnalysisProperties, Animation, RateScale);
494 Записывает в Result значение FloatCastChecked<float>(ResultDouble, UE::LWC::DefaultFloatPrecision)
495 Возвращает bResult
```

<a id="sym-34307"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Animation/BlendSpaceMotionAnalysis/Source/BlendSpaceMotionAnalysis/Private/RootMotionAnalysis.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogRootMotionAnalysis,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-34308"></a>

## URootMotionAnalysisProperties::InitializeFromCache

Plugins/Animation/BlendSpaceMotionAnalysis/Source/BlendSpaceMotionAnalysis/Private/RootMotionAnalysis.cpp, строка 13 · function

```
void URootMotionAnalysisProperties::InitializeFromCache(TObjectPtr<UCachedAnalysisProperties> Cache)
```

AST · строки 13–35

```
15 Если (Cache)
17   Объявляет — UCachedAnalysisProperties* CachePtr = Cache.Get();
18   Объявляет — UCachedMotionAnalysisProperties* CachedMotionAnalysisPropertiesPtr = Cast<UCachedMotionAnalysisProperties>(CachePtr);
19   Если (!CachedMotionAnalysisPropertiesPtr)
22     Записывает в CachedMotionAnalysisPropertiesPtr значение NewObject<UCachedMotionAnalysisProperties>(CachePtr->GetOuter())
23     Вызывает CachedMotionAnalysisPropertiesPtr->CopyFrom(*CachePtr)
24     Записывает в Cache значение CachedMotionAnalysisPropertiesPtr
26   Записывает в FunctionAxis значение CachedMotionAnalysisPropertiesPtr->RootMotionFunctionAxis
27   Записывает в BoneSocket значение CachedMotionAnalysisPropertiesPtr->BoneSocket1
28   Записывает в Space значение CachedMotionAnalysisPropertiesPtr->Space
29   Записывает в SpaceBoneSocket значение CachedMotionAnalysisPropertiesPtr->SpaceBoneSocket
30   Записывает в CharacterFacingAxis значение CachedMotionAnalysisPropertiesPtr->CharacterFacingAxis
31   Записывает в CharacterUpAxis значение CachedMotionAnalysisPropertiesPtr->CharacterUpAxis
32   Записывает в StartTimeFraction значение CachedMotionAnalysisPropertiesPtr->StartTimeFraction
33   Записывает в EndTimeFraction значение CachedMotionAnalysisPropertiesPtr->EndTimeFraction
```

<a id="sym-34309"></a>

## URootMotionAnalysisProperties::MakeCache

Plugins/Animation/BlendSpaceMotionAnalysis/Source/BlendSpaceMotionAnalysis/Private/RootMotionAnalysis.cpp, строка 38 · function

```
void URootMotionAnalysisProperties::MakeCache(TObjectPtr<UCachedAnalysisProperties> & Cache,UBlendSpace * BlendSpace)
```

AST · строки 38–59

```
40 Объявляет — UCachedMotionAnalysisProperties* CachedMotionAnalysisPropertiesPtr = Cast<UCachedMotionAnalysisProperties>(Cache.Get());
41 Если (!CachedMotionAnalysisPropertiesPtr)
44   Записывает в CachedMotionAnalysisPropertiesPtr значение NewObject<UCachedMotionAnalysisProperties>(BlendSpace)
45   Если (Cache.Get())
47     Вызывает CachedMotionAnalysisPropertiesPtr->CopyFrom(*Cache.Get())
49   Записывает в Cache значение CachedMotionAnalysisPropertiesPtr
51 Записывает в CachedMotionAnalysisPropertiesPtr->RootMotionFunctionAxis значение FunctionAxis
52 Записывает в CachedMotionAnalysisPropertiesPtr->BoneSocket1 значение BoneSocket
53 Записывает в CachedMotionAnalysisPropertiesPtr->Space значение Space
54 Записывает в CachedMotionAnalysisPropertiesPtr->SpaceBoneSocket значение SpaceBoneSocket
55 Записывает в CachedMotionAnalysisPropertiesPtr->CharacterFacingAxis значение CharacterFacingAxis
56 Записывает в CachedMotionAnalysisPropertiesPtr->CharacterUpAxis значение CharacterUpAxis
57 Записывает в CachedMotionAnalysisPropertiesPtr->StartTimeFraction значение StartTimeFraction
58 Записывает в CachedMotionAnalysisPropertiesPtr->EndTimeFraction значение EndTimeFraction
```

<a id="sym-34310"></a>

## CalculateRootMotionVelocity

Plugins/Animation/BlendSpaceMotionAnalysis/Source/BlendSpaceMotionAnalysis/Private/RootMotionAnalysis.cpp, строка 63 · function

```
bool CalculateRootMotionVelocity(FVector & Result,const UBlendSpace & BlendSpace,const URootMotionAnalysisProperties * AnalysisProperties,const UAnimSequence & Animation,const float RateScale)
```

AST · строки 63–85

```
70 Объявляет — FVector Velocity;
72 Если (BlendSpaceAnalysis::CalculateVelocity(Velocity, BlendSpace, static_cast<const ULinearAnalysisPropertiesBase*>(AnalysisProperties), Animation, RateScale))
74   Объявляет — FTransform FrameTM;
75   Объявляет — FVector FrameFacingDir = BlendSpaceAnalysis::GetAxisFromTM(FrameTM, AnalysisProperties->CharacterFacingAxis);
76   Объявляет — FVector FrameUpDir = BlendSpaceAnalysis::GetAxisFromTM(FrameTM, AnalysisProperties->CharacterUpAxis);
77   Объявляет — FVector FrameRightDir = FVector::CrossProduct(FrameUpDir, FrameFacingDir);
78   Объявляет — double ForwardVel = Velocity | FrameFacingDir;
79   Объявляет — double RightVel = Velocity | FrameRightDir;
80   Объявляет — double UpVel = Velocity | FrameUpDir;
81   Вызывает Result.Set(ForwardVel, RightVel, UpVel)
82   Возвращает true
84 Возвращает false
```

<a id="sym-34311"></a>

## CalculateRootMotionSpeed

Plugins/Animation/BlendSpaceMotionAnalysis/Source/BlendSpaceMotionAnalysis/Private/RootMotionAnalysis.cpp, строка 89 · function

```
bool CalculateRootMotionSpeed(double & Result,const UBlendSpace & BlendSpace,const URootMotionAnalysisProperties * AnalysisProperties,const UAnimSequence & Animation,const float RateScale)
```

AST · строки 89–103

```
96 Объявляет — FVector Movement;
97 Если (CalculateRootMotionVelocity(Movement, BlendSpace, AnalysisProperties, Animation, RateScale))
99   Записывает в Result значение Movement.Size()
100   Возвращает true
102 Возвращает false
```

<a id="sym-34312"></a>

## CalculateRootMotionDirection

Plugins/Animation/BlendSpaceMotionAnalysis/Source/BlendSpaceMotionAnalysis/Private/RootMotionAnalysis.cpp, строка 107 · function

```
bool CalculateRootMotionDirection(double & Result,const UBlendSpace & BlendSpace,const URootMotionAnalysisProperties * AnalysisProperties,const UAnimSequence & Animation,const float RateScale)
```

AST · строки 107–121

```
114 Объявляет — FVector Movement;
115 Если (CalculateRootMotionVelocity(Movement, BlendSpace, AnalysisProperties, Animation, RateScale))
117   Записывает в Result значение FMath::RadiansToDegrees(FMath::Atan2(Movement.Y, Movement.X))
118   Возвращает true
120 Возвращает false
```

<a id="sym-34313"></a>

## CalculateRootMotionForwardSpeed

Plugins/Animation/BlendSpaceMotionAnalysis/Source/BlendSpaceMotionAnalysis/Private/RootMotionAnalysis.cpp, строка 125 · function

```
bool CalculateRootMotionForwardSpeed(double & Result,const UBlendSpace & BlendSpace,const URootMotionAnalysisProperties * AnalysisProperties,const UAnimSequence & Animation,const float RateScale)
```

AST · строки 125–139

```
132 Объявляет — FVector Movement;
133 Если (CalculateRootMotionVelocity(Movement, BlendSpace, AnalysisProperties, Animation, RateScale))
135   Записывает в Result значение Movement.X
136   Возвращает true
138 Возвращает false
```

<a id="sym-34314"></a>

## CalculateRootMotionUpwardSpeed

Plugins/Animation/BlendSpaceMotionAnalysis/Source/BlendSpaceMotionAnalysis/Private/RootMotionAnalysis.cpp, строка 143 · function

```
bool CalculateRootMotionUpwardSpeed(double & Result,const UBlendSpace & BlendSpace,const URootMotionAnalysisProperties * AnalysisProperties,const UAnimSequence & Animation,const float RateScale)
```

AST · строки 143–157

```
150 Объявляет — FVector Movement;
151 Если (CalculateRootMotionVelocity(Movement, BlendSpace, AnalysisProperties, Animation, RateScale))
153   Записывает в Result значение Movement.Z
154   Возвращает true
156 Возвращает false
```

<a id="sym-34315"></a>

## CalculateRootMotionRightwardSpeed

Plugins/Animation/BlendSpaceMotionAnalysis/Source/BlendSpaceMotionAnalysis/Private/RootMotionAnalysis.cpp, строка 161 · function

```
bool CalculateRootMotionRightwardSpeed(double & Result,const UBlendSpace & BlendSpace,const URootMotionAnalysisProperties * AnalysisProperties,const UAnimSequence & Animation,const float RateScale)
```

AST · строки 161–175

```
168 Объявляет — FVector Movement;
169 Если (CalculateRootMotionVelocity(Movement, BlendSpace, AnalysisProperties, Animation, RateScale))
171   Записывает в Result значение Movement.Y
172   Возвращает true
174 Возвращает false
```

<a id="sym-34316"></a>

## CalculateRootMotionForwardSlope

Plugins/Animation/BlendSpaceMotionAnalysis/Source/BlendSpaceMotionAnalysis/Private/RootMotionAnalysis.cpp, строка 179 · function

```
bool CalculateRootMotionForwardSlope(double & Result,const UBlendSpace & BlendSpace,const URootMotionAnalysisProperties * AnalysisProperties,const UAnimSequence & Animation,const float RateScale)
```

AST · строки 179–201

```
186 Объявляет — FVector Movement;
187 Если (CalculateRootMotionVelocity(Movement, BlendSpace, AnalysisProperties, Animation, RateScale))
189   Если (Movement.X >= 0)
191     Записывает в Result значение FMath::RadiansToDegrees(FMath::Atan2(Movement.Z, Movement.X))
193   Иначе
195     Записывает в Result значение FMath::RadiansToDegrees(FMath::Atan2(-Movement.Z, -Movement.X))
198   Возвращает true
200 Возвращает false
```

<a id="sym-34317"></a>

## CalculateRootMotionRightwardSlope

Plugins/Animation/BlendSpaceMotionAnalysis/Source/BlendSpaceMotionAnalysis/Private/RootMotionAnalysis.cpp, строка 205 · function

```
bool CalculateRootMotionRightwardSlope(double & Result,const UBlendSpace & BlendSpace,const URootMotionAnalysisProperties * AnalysisProperties,const UAnimSequence & Animation,const float RateScale)
```

AST · строки 205–226

```
212 Объявляет — FVector Movement;
213 Если (CalculateRootMotionVelocity(Movement, BlendSpace, AnalysisProperties, Animation, RateScale))
215   Если (Movement.Y > 0)
217     Записывает в Result значение FMath::RadiansToDegrees(FMath::Atan2(Movement.Z, Movement.Y))
219   Иначе
221     Записывает в Result значение FMath::RadiansToDegrees(FMath::Atan2(-Movement.Z, -Movement.Y))
223   Возвращает true
225 Возвращает false
```

<a id="sym-34318"></a>

## CalculateRootMotion

Plugins/Animation/BlendSpaceMotionAnalysis/Source/BlendSpaceMotionAnalysis/Private/RootMotionAnalysis.cpp, строка 230 · function

```
bool CalculateRootMotion(double & Result,const UBlendSpace & BlendSpace,const URootMotionAnalysisProperties * AnalysisProperties,const UAnimSequence & Animation,const float RateScale)
```

AST · строки 230–261

```
237 Если (!AnalysisProperties)
239   Возвращает false
242 Выбор ветви — switch (AnalysisProperties->FunctionAxis)
244   Ветка EAnalysisRootMotionAxis::Speed
245     Возвращает CalculateRootMotionSpeed(Result, BlendSpace, AnalysisProperties, Animation, RateScale)
246   Ветка EAnalysisRootMotionAxis::Direction
247     Возвращает CalculateRootMotionDirection(Result, BlendSpace, AnalysisProperties, Animation, RateScale)
248   Ветка EAnalysisRootMotionAxis::ForwardSpeed
249     Возвращает CalculateRootMotionForwardSpeed(Result, BlendSpace, AnalysisProperties, Animation, RateScale)
250   Ветка EAnalysisRootMotionAxis::RightwardSpeed
251     Возвращает CalculateRootMotionRightwardSpeed(Result, BlendSpace, AnalysisProperties, Animation, RateScale)
252   Ветка EAnalysisRootMotionAxis::UpwardSpeed
253     Возвращает CalculateRootMotionUpwardSpeed(Result, BlendSpace, AnalysisProperties, Animation, RateScale)
254   Ветка EAnalysisRootMotionAxis::ForwardSlope
255     Возвращает CalculateRootMotionForwardSlope(Result, BlendSpace, AnalysisProperties, Animation, RateScale)
256   Ветка EAnalysisRootMotionAxis::RightwardSlope
257     Возвращает CalculateRootMotionRightwardSlope(Result, BlendSpace, AnalysisProperties, Animation, RateScale)
258   Ветка default
259     Возвращает false
```

<a id="sym-34319"></a>

## CalculateRootMotion

Plugins/Animation/BlendSpaceMotionAnalysis/Source/BlendSpaceMotionAnalysis/Private/RootMotionAnalysis.cpp, строка 266 · function

```
bool CalculateRootMotion(float & Result,const UBlendSpace & BlendSpace,const URootMotionAnalysisProperties * AnalysisProperties,const UAnimSequence & Animation,const float RateScale)
```

AST · строки 266–277

```
273 Объявляет — double DoubleResult = Result;
274 Объявляет — bool bResult = CalculateRootMotion(DoubleResult, BlendSpace, AnalysisProperties, Animation, RateScale);
275 Записывает в Result значение FloatCastChecked<float>(DoubleResult, UE::LWC::DefaultFloatPrecision)
276 Возвращает bResult
```

<a id="sym-34320"></a>

## FBlendSpaceMotionAnalysis::StartupModule

Plugins/Animation/BlendSpaceMotionAnalysis/Source/BlendSpaceMotionAnalysis/Public/BlendSpaceMotionAnalysis.h, строка 26 · prototype

```
UE_API void FBlendSpaceMotionAnalysis::StartupModule()
```

[Разбор связанной реализации](symbols-0035.md#sym-34291)

<a id="sym-34321"></a>

## FBlendSpaceMotionAnalysis::ShutdownModule

Plugins/Animation/BlendSpaceMotionAnalysis/Source/BlendSpaceMotionAnalysis/Public/BlendSpaceMotionAnalysis.h, строка 27 · prototype

```
UE_API void FBlendSpaceMotionAnalysis::ShutdownModule()
```

[Разбор связанной реализации](symbols-0035.md#sym-34292)

<a id="sym-34322"></a>

## ULocomotionAnalysisProperties::InitializeFromCache

Plugins/Animation/BlendSpaceMotionAnalysis/Source/BlendSpaceMotionAnalysis/Public/LocomotionAnalysis.h, строка 27 · prototype

```
void ULocomotionAnalysisProperties::InitializeFromCache(TObjectPtr<UCachedAnalysisProperties> Cache)
```

[Разбор связанной реализации](symbols-0035.md#sym-34294)

<a id="sym-34323"></a>

## ULocomotionAnalysisProperties::MakeCache

Plugins/Animation/BlendSpaceMotionAnalysis/Source/BlendSpaceMotionAnalysis/Public/LocomotionAnalysis.h, строка 28 · prototype

```
void ULocomotionAnalysisProperties::MakeCache(TObjectPtr<UCachedAnalysisProperties> & Cache,UBlendSpace * BlendSpace)
```

[Разбор связанной реализации](symbols-0035.md#sym-34295)

<a id="sym-34324"></a>

## CalculateLocomotion

Plugins/Animation/BlendSpaceMotionAnalysis/Source/BlendSpaceMotionAnalysis/Public/LocomotionAnalysis.h, строка 55 · prototype

```
bool CalculateLocomotion(float & Result,const UBlendSpace & BlendSpace,const ULocomotionAnalysisProperties * AnalysisProperties,const UAnimSequence & Animation,const float RateScale)
```

[Разбор связанной реализации](symbols-0035.md#sym-34306)

Комментарий исходника

```
Calculates the locomotion speed from the animation (which may be playrate scaled), 
according to the analysis properties.
```

<a id="sym-34325"></a>

## URootMotionAnalysisProperties::InitializeFromCache

Plugins/Animation/BlendSpaceMotionAnalysis/Source/BlendSpaceMotionAnalysis/Public/RootMotionAnalysis.h, строка 27 · prototype

```
void URootMotionAnalysisProperties::InitializeFromCache(TObjectPtr<UCachedAnalysisProperties> Cache)
```

[Разбор связанной реализации](symbols-0035.md#sym-34308)

<a id="sym-34326"></a>

## URootMotionAnalysisProperties::MakeCache

Plugins/Animation/BlendSpaceMotionAnalysis/Source/BlendSpaceMotionAnalysis/Public/RootMotionAnalysis.h, строка 28 · prototype

```
void URootMotionAnalysisProperties::MakeCache(TObjectPtr<UCachedAnalysisProperties> & Cache,UBlendSpace * BlendSpace)
```

[Разбор связанной реализации](symbols-0035.md#sym-34309)

<a id="sym-34327"></a>

## CalculateRootMotion

Plugins/Animation/BlendSpaceMotionAnalysis/Source/BlendSpaceMotionAnalysis/Public/RootMotionAnalysis.h, строка 47 · prototype

```
bool CalculateRootMotion(float & Result,const UBlendSpace & BlendSpace,const URootMotionAnalysisProperties * AnalysisProperties,const UAnimSequence & Animation,const float RateScale)
```

[Разбор связанной реализации](symbols-0035.md#sym-34319)

Комментарий исходника

```
Calculates the root motion movement speed from the animation (which may be playrate scaled), 
according to the analysis properties.
```

<a id="sym-34328"></a>

## UAnimGraphNode_BlendStack::Serialize

Plugins/Animation/BlendStack/Source/Editor/Private/AnimGraphNode_BlendStack.cpp, строка 20 · function

```
void UAnimGraphNode_BlendStack::Serialize(FArchive & Ar)
```

AST · строки 20–36

```
23 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
24 Если (Ar.IsLoading())
26   Объявляет — const int32 CustomVersion = Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID);
27   Если (CustomVersion < FFortniteMainBranchObjectVersion::ChangeDefaultAlphaBlendType)
31     Записывает в Node.BlendOption значение EAlphaBlendOption::Linear
35 Вызывает Super::Serialize(Ar)
```

<a id="sym-34329"></a>

## UAnimGraphNode_BlendStack::GetNodeTitleColor

Plugins/Animation/BlendStack/Source/Editor/Private/AnimGraphNode_BlendStack.cpp, строка 38 · function

```
FLinearColor UAnimGraphNode_BlendStack::GetNodeTitleColor() const
```

Возвращает результат FColor с аргументами 86, 182, 194. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает FColor(86, 182, 194)
```

<a id="sym-34330"></a>

## UAnimGraphNode_BlendStack::GetTooltipText

Plugins/Animation/BlendStack/Source/Editor/Private/AnimGraphNode_BlendStack.cpp, строка 43 · function

```
FText UAnimGraphNode_BlendStack::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeToolTip", "Blend Stack". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает LOCTEXT("NodeToolTip", "Blend Stack")
```

<a id="sym-34331"></a>

## UAnimGraphNode_BlendStack::GetNodeTitle

Plugins/Animation/BlendStack/Source/Editor/Private/AnimGraphNode_BlendStack.cpp, строка 48 · function

```
FText UAnimGraphNode_BlendStack::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Blend Stack". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает LOCTEXT("NodeTitle", "Blend Stack")
```

<a id="sym-34332"></a>

## UAnimGraphNode_BlendStack::GetMenuCategory

Plugins/Animation/BlendStack/Source/Editor/Private/AnimGraphNode_BlendStack.cpp, строка 53 · function

```
FText UAnimGraphNode_BlendStack::GetMenuCategory() const
```

Возвращает результат LOCTEXT с аргументами "NodeCategory", "Animation|Blend Stack". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает LOCTEXT("NodeCategory", "Animation|Blend Stack")
```

<a id="sym-34333"></a>

## UAnimGraphNode_BlendStack_Base::GetOutputLinkAttributes

Plugins/Animation/BlendStack/Source/Editor/Private/AnimGraphNode_BlendStack.cpp, строка 58 · function

```
void UAnimGraphNode_BlendStack_Base::GetOutputLinkAttributes(FNodeAttributeArray & OutAttributes) const
```

AST · строки 58–64

```
60 Если (UE::Anim::IAnimRootMotionProvider::Get())
62   Вызывает OutAttributes.Add(UE::Anim::IAnimRootMotionProvider::AttributeName)
```

<a id="sym-34334"></a>

## UAnimGraphNode_BlendStack_Base::BakeDataDuringCompilation

Plugins/Animation/BlendStack/Source/Editor/Private/AnimGraphNode_BlendStack.cpp, строка 66 · function

```
void UAnimGraphNode_BlendStack_Base::BakeDataDuringCompilation(class FCompilerResultsLog & MessageLog)
```

AST · строки 66–72

```
68 Объявляет — const FAnimNode_BlendStack_Standalone* BlendStackNode = GetBlendStackNode();
69 Вызывает check(BlendStackNode)
70 Объявляет — UAnimBlueprint* AnimBlueprint = GetAnimBlueprint();
71 Вызывает AnimBlueprint->FindOrAddGroup(BlendStackNode->GetGroupName())
```

<a id="sym-34335"></a>

## UAnimGraphNode_BlendStack_Base::ExpandGraphAndProcessNodes

Plugins/Animation/BlendStack/Source/Editor/Private/AnimGraphNode_BlendStack.cpp, строка 74 · function

```
void UAnimGraphNode_BlendStack_Base::ExpandGraphAndProcessNodes(int GraphIndex,UEdGraph * SourceGraph,UAnimGraphNode_Base * SourceRootNode,TArrayView<UAnimGraphNode_BlendStackInput * > InputNodes,IAnimBlueprintCompilationContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData,UAnimGraphNode_Base * & OutRootNode,TArrayView<UAnimGraphNode_BlendStackInput * > OutInputNodes)
```

AST · строки 74–168

```
86 Объявляет — UEdGraph* ClonedGraph = FEdGraphUtilities::CloneGraph(SourceGraph, InCompilationContext.GetConsolidatedEventGraph(), &InCompilationContext.GetMessageLog(), true);
90 Объявляет — TArray<UAnimGraphNode_Base*> AnimNodeList;
92 Объявляет — const UObject* SourceRootObject = InCompilationContext.GetMessageLog().FindSourceObject(SourceRootNode);
93 Объявляет — TArray<UObject*> SourceInputObjects;
94 Вызывает SourceInputObjects.SetNum(InputNodes.Num())
95 Цикл — for (int32 Index = 0; Index < InputNodes.Num(); ++Index)
97   Записывает в SourceInputObjects[Index] значение InCompilationContext.GetMessageLog().FindSourceObject(InputNodes[Index])
100 Объявляет — TSet<FName> TagsToRemap;
102 Цикл — for (auto NodeIt = ClonedGraph->Nodes.CreateIterator(); NodeIt; ++NodeIt)
104   Объявляет — UEdGraphNode* ClonedNode = *NodeIt;
105   Если (UAnimGraphNode_Base* TestNode = Cast<UAnimGraphNode_Base>(ClonedNode))
107     Вызывает AnimNodeList.Add(TestNode)
109     Объявляет — FName NodeTag = TestNode->GetTag();
110     Если (!NodeTag.IsNone())
112       Вызывает TagsToRemap.Add(NodeTag)
113       Вызывает NodeTag.SetNumber(GraphIndex + 1)
114       Вызывает TestNode->SetTag(NodeTag)
118     Объявляет — UObject* TestObject = InCompilationContext.GetMessageLog().FindSourceObject(TestNode);
119     Если (TestObject == SourceRootObject)
121       Записывает в OutRootNode значение TestNode
124     Объявляет — int32 FoundIndex;
125     Если (SourceInputObjects.Find(TestObject, FoundIndex))
127       Записывает в OutInputNodes[FoundIndex] значение (UAnimGraphNode_BlendStackInput*)TestNode
132 Вызывает check(OutRootNode && !OutInputNodes.Contains(nullptr))
134 Цикл — for (auto NodeIt = ClonedGraph->Nodes.CreateIterator(); NodeIt; ++NodeIt)
136   Объявляет — UEdGraphNode* ClonedNode = *NodeIt;
138   Если (UK2Node_AnimNodeReference* ReferenceNode = Cast<UK2Node_AnimNodeReference>(ClonedNode))
140     Объявляет — FName NodeTag = ReferenceNode->GetTag();
141     Если (TagsToRemap.Contains(NodeTag))
143       Вызывает NodeTag.SetNumber(GraphIndex + 1)
144       Вызывает ReferenceNode->SetTag(NodeTag)
150 Объявляет — const bool bIsLoading = InCompilationContext.GetBlueprint()->bIsRegeneratingOnLoad || IsAsyncLoading();
151 Объявляет — const bool bIsCompiling = InCompilationContext.GetBlueprint()->bBeingCompiled;
152 Вызывает ClonedGraph->MoveNodesToAnotherGraph(InCompilationContext.GetConsolidatedEventGraph(), bIsLoading, bIsCompiling)
156 Объявляет — TArray<UAnimGraphNode_Base*> RootSet;
157 Вызывает RootSet.Add(OutRootNode)
159 Вызывает InCompilationContext.PruneIsolatedAnimationNodes(RootSet, AnimNodeList)
160 Вызывает InCompilationContext.ProcessAnimationNodes(AnimNodeList)
164 Вызывает InCompilationContext.ExpansionStep(ClonedGraph, false)
167 Вызывает InCompilationContext.ValidateGraphIsWellFormed(ClonedGraph)
```

<a id="sym-34336"></a>

## UAnimGraphNode_BlendStack_Base::OnProcessDuringCompilation

Plugins/Animation/BlendStack/Source/Editor/Private/AnimGraphNode_BlendStack.cpp, строка 170 · function

```
void UAnimGraphNode_BlendStack_Base::OnProcessDuringCompilation(IAnimBlueprintCompilationContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

AST · строки 170–222

```
172 Вызывает Super::OnProcessDuringCompilation(InCompilationContext, OutCompiledData)
174 Объявляет — FAnimNode_BlendStack_Standalone* AnimNode = GetBlendStackNode();
175 Вызывает check(AnimNode)
177 Объявляет — const int32 MaxBlendsNum = GetMaxActiveBlends();
180 Вызывает AnimNode->SetMaxActiveBlends(MaxBlendsNum)
182 Объявляет — UAnimationBlendStackGraph* SampleGraph = CastChecked<UAnimationBlendStackGraph>(BoundGraph);
183 Если (!SampleGraph->ResultNode->IsNodeRootSet())
187   Вызывает AnimNode->PerSampleGraphPoseLinks.Reset()
188   Завершает вызов без значения
192 Объявляет — const int32 NumSampleGraphs = MaxBlendsNum + 1;
193 Вызывает AnimNode->PerSampleGraphPoseLinks.SetNum(NumSampleGraphs)
195 Объявляет — TArray<UAnimGraphNode_BlendStackInput*> InputNodes;
196 Вызывает BoundGraph->GetNodesOfClass<UAnimGraphNode_BlendStackInput>(InputNodes)
198 Объявляет — int32 BlendStackAllocationIndex = InCompilationContext.GetAllocationIndexOfNode(this);
200 Объявляет — FStructProperty* NodeProperty = GetFNodeProperty();
201 Вызывает check(NodeProperty)
202 Объявляет — FArrayProperty* PoseLinksProperty = CastFieldChecked<FArrayProperty>(NodeProperty->Struct->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FAnimNode_BlendStack_Standalone, PerSampleGraphPoseLinks)));
203 Вызывает check(PoseLinksProperty)
205 Цикл — for(int32 Index = 0; Index < NumSampleGraphs; ++Index)
207   Объявляет — UAnimGraphNode_Base* ClonedRootNode;
208   Объявляет — TArray<UAnimGraphNode_BlendStackInput*> ClonedInputNodes;
209   Вызывает ClonedInputNodes.SetNum(InputNodes.Num())
211   Вызывает ExpandGraphAndProcessNodes(Index, SampleGraph, SampleGraph->ResultNode, InputNodes, InCompilationContext, OutCompiledData, ClonedRootNode, ClonedInputNodes)
214   Перебор — for (UAnimGraphNode_BlendStackInput* InputNode : ClonedInputNodes)
216     Записывает в InputNode->Node.BlendStackAllocationIndex значение BlendStackAllocationIndex
217     Записывает в InputNode->Node.SampleIndex значение Index
220   Вызывает InCompilationContext.AddPoseLinkMappingRecord(FPoseLinkMappingRecord::MakeFromArrayEntry(this, ClonedRootNode, PoseLinksProperty, Index))
```

<a id="sym-34337"></a>

## UAnimGraphNode_BlendStack_Base::DoesSupportTimeForTransitionGetter

Plugins/Animation/BlendStack/Source/Editor/Private/AnimGraphNode_BlendStack.cpp, строка 224 · function

```
bool UAnimGraphNode_BlendStack_Base::DoesSupportTimeForTransitionGetter() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 224–227

```
226 Возвращает true
```

<a id="sym-34338"></a>

## UAnimGraphNode_BlendStack_Base::GetAnimationAsset

Plugins/Animation/BlendStack/Source/Editor/Private/AnimGraphNode_BlendStack.cpp, строка 229 · function

```
UAnimationAsset * UAnimGraphNode_BlendStack_Base::GetAnimationAsset() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 229–232

```
231 Возвращает nullptr
```

<a id="sym-34339"></a>

## UAnimGraphNode_BlendStack_Base::GetTimePropertyName

Plugins/Animation/BlendStack/Source/Editor/Private/AnimGraphNode_BlendStack.cpp, строка 234 · function

```
const TCHAR * UAnimGraphNode_BlendStack_Base::GetTimePropertyName() const
```

Возвращает результат TEXT с аргументами "InternalTimeAccumulator". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–237

```
236 Возвращает TEXT("InternalTimeAccumulator")
```

<a id="sym-34340"></a>

## UAnimGraphNode_BlendStack_Base::GetTimePropertyStruct

Plugins/Animation/BlendStack/Source/Editor/Private/AnimGraphNode_BlendStack.cpp, строка 239 · function

```
UScriptStruct * UAnimGraphNode_BlendStack_Base::GetTimePropertyStruct() const
```

Возвращает результат FAnimNode_BlendStack::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–242

```
241 Возвращает FAnimNode_BlendStack::StaticStruct()
```

<a id="sym-34341"></a>

## UAnimGraphNode_BlendStack_Base::Serialize

Plugins/Animation/BlendStack/Source/Editor/Private/AnimGraphNode_BlendStack.cpp, строка 244 · function

```
void UAnimGraphNode_BlendStack_Base::Serialize(FArchive & Ar)
```

AST · строки 244–253

```
246 Вызывает Super::Serialize(Ar)
248 Если (Ar.IsLoading() && (BoundGraph == nullptr))
251   Вызывает CreateGraph()
```

<a id="sym-34342"></a>

## UAnimGraphNode_BlendStack_Base::GetMaxActiveBlends

Plugins/Animation/BlendStack/Source/Editor/Private/AnimGraphNode_BlendStack.cpp, строка 255 · function

```
int32 UAnimGraphNode_BlendStack_Base::GetMaxActiveBlends() const
```

AST · строки 255–260

```
257 Объявляет — FAnimNode_BlendStack_Standalone* AnimNode = GetBlendStackNode();
258 Вызывает check(AnimNode)
259 Возвращает AnimNode->GetMaxActiveBlends()
```

<a id="sym-34343"></a>

## UAnimGraphNode_BlendStack_Base::CreateGraph

Plugins/Animation/BlendStack/Source/Editor/Private/AnimGraphNode_BlendStack.cpp, строка 262 · function

```
void UAnimGraphNode_BlendStack_Base::CreateGraph()
```

AST · строки 262–284

```
265 Вызывает check(BoundGraph == nullptr)
266 Записывает в BoundGraph значение FBlueprintEditorUtils::CreateNewGraph( this, NAME_None, UAnimationBlendStackGraph::StaticClass(), UAnimationBlendStackGraphSchema::StaticClass())
271 Вызывает check(BoundGraph)
274 Объявляет — const UEdGraphSchema* Schema = BoundGraph->GetSchema();
275 Вызывает Schema->CreateDefaultNodesForGraph(*BoundGraph)
278 Объявляет — UEdGraph* ParentGraph = GetGraph();
279 Если (ParentGraph->SubGraphs.Find(BoundGraph) == INDEX_NONE)
281   Вызывает ParentGraph->Modify()
282   Вызывает ParentGraph->SubGraphs.Add(BoundGraph)
```

<a id="sym-34344"></a>

## UAnimGraphNode_BlendStack_Base::PostPlacedNewNode

Plugins/Animation/BlendStack/Source/Editor/Private/AnimGraphNode_BlendStack.cpp, строка 286 · function

```
void UAnimGraphNode_BlendStack_Base::PostPlacedNewNode()
```

AST · строки 286–290

```
288 Вызывает Super::PostPlacedNewNode()
289 Вызывает CreateGraph()
```

<a id="sym-34345"></a>

## UAnimGraphNode_BlendStack_Base::GetSubGraphs

Plugins/Animation/BlendStack/Source/Editor/Private/AnimGraphNode_BlendStack.cpp, строка 292 · function

```
TArray<UEdGraph * > UAnimGraphNode_BlendStack_Base::GetSubGraphs() const
```

AST · строки 292–295

```
294 Возвращает TArray<UEdGraph*>({BoundGraph})
```

<a id="sym-34346"></a>

## UAnimGraphNode_BlendStack_Base::GetJumpTargetForDoubleClick

Plugins/Animation/BlendStack/Source/Editor/Private/AnimGraphNode_BlendStack.cpp, строка 297 · function

```
UObject * UAnimGraphNode_BlendStack_Base::GetJumpTargetForDoubleClick() const
```

AST · строки 297–301

```
300 Возвращает BoundGraph
```

<a id="sym-34347"></a>

## UAnimGraphNode_BlendStack_Base::JumpToDefinition

Plugins/Animation/BlendStack/Source/Editor/Private/AnimGraphNode_BlendStack.cpp, строка 303 · function

```
void UAnimGraphNode_BlendStack_Base::JumpToDefinition() const
```

AST · строки 303–309

```
305 Если (UObject* HyperlinkTarget = GetJumpTargetForDoubleClick())
307   Вызывает FKismetEditorUtilities::BringKismetToFocusAttentionOnObject(HyperlinkTarget)
```

<a id="sym-34348"></a>

## UAnimGraphNode_BlendStack_Base::DestroyNode

Plugins/Animation/BlendStack/Source/Editor/Private/AnimGraphNode_BlendStack.cpp, строка 311 · function

```
void UAnimGraphNode_BlendStack_Base::DestroyNode()
```

AST · строки 311–323

```
313 Объявляет — UBlueprint* Blueprint = GetBlueprint();
314 Объявляет — UEdGraph* GraphToRemove = BoundGraph;
315 Записывает в BoundGraph значение nullptr
316 Вызывает Super::DestroyNode()
318 Если (GraphToRemove)
320   Вызывает GraphToRemove->Modify()
321   Вызывает FBlueprintEditorUtils::RemoveGraph(Blueprint, GraphToRemove, EGraphRemoveFlags::Recompile)
```

<a id="sym-34349"></a>

## UAnimGraphNode_BlendStack_Base::PostPasteNode

Plugins/Animation/BlendStack/Source/Editor/Private/AnimGraphNode_BlendStack.cpp, строка 325 · function

```
void UAnimGraphNode_BlendStack_Base::PostPasteNode()
```

AST · строки 325–349

```
327 Вызывает Super::PostPasteNode()
329 Если (BoundGraph)
332   Объявляет — UEdGraph* ParentGraph = GetGraph();
334   Если (ParentGraph->SubGraphs.Find(BoundGraph) == INDEX_NONE)
336     Вызывает ParentGraph->SubGraphs.Add(BoundGraph)
339   Перебор — for (UEdGraphNode* GraphNode : BoundGraph->Nodes)
341     Вызывает GraphNode->CreateNewGuid()
342     Вызывает GraphNode->PostPasteNode()
343     Вызывает GraphNode->ReconstructNode()
347   Вызывает BoundGraph->SetFlags(RF_Transactional)
```

<a id="sym-34350"></a>

## UAnimGraphNode_BlendStackInput::GetNodeTitle

Plugins/Animation/BlendStack/Source/Editor/Private/AnimGraphNode_BlendStackInput.cpp, строка 11 · function

```
FText UAnimGraphNode_BlendStackInput::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 11–15

```
13 Объявляет — FText DefaultTitle = LOCTEXT("Title", "Blend Stack Input");
14 Возвращает DefaultTitle
```

<a id="sym-34351"></a>

## UAnimGraphNode_BlendStackInput::GetMenuCategory

Plugins/Animation/BlendStack/Source/Editor/Private/AnimGraphNode_BlendStackInput.cpp, строка 17 · function

```
FText UAnimGraphNode_BlendStackInput::GetMenuCategory() const
```

Возвращает результат LOCTEXT с аргументами "BlendStackInputCategory", "Animation|Blend Stack". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает LOCTEXT("BlendStackInputCategory", "Animation|Blend Stack")
```

<a id="sym-34352"></a>

## UAnimGraphNode_BlendStackInput::CanUserDeleteNode

Plugins/Animation/BlendStack/Source/Editor/Private/AnimGraphNode_BlendStackInput.cpp, строка 22 · function

```
bool UAnimGraphNode_BlendStackInput::CanUserDeleteNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 22–25

```
24 Возвращает true
```

<a id="sym-34353"></a>

## UAnimGraphNode_BlendStackInput::CanDuplicateNode

Plugins/Animation/BlendStack/Source/Editor/Private/AnimGraphNode_BlendStackInput.cpp, строка 27 · function

```
bool UAnimGraphNode_BlendStackInput::CanDuplicateNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 27–30

```
29 Возвращает true
```

<a id="sym-34354"></a>

## UAnimGraphNode_BlendStackInput::IsCompatibleWithGraph

Plugins/Animation/BlendStack/Source/Editor/Private/AnimGraphNode_BlendStackInput.cpp, строка 32 · function

```
bool UAnimGraphNode_BlendStackInput::IsCompatibleWithGraph(UEdGraph const * Graph) const
```

AST · строки 32–35

```
34 Возвращает Graph->IsA(UAnimationBlendStackGraph::StaticClass())
```

<a id="sym-34355"></a>

## UAnimGraphNode_BlendStackResult::IsNodeRootSet

Plugins/Animation/BlendStack/Source/Editor/Private/AnimGraphNode_BlendStackResult.cpp, строка 8 · function

```
bool UAnimGraphNode_BlendStackResult::IsNodeRootSet() const
```

AST · строки 8–20

```
10 Если (!Pins.IsEmpty() && !Pins[0]->LinkedTo.IsEmpty())
12   Если (UAnimGraphNode_BlendStackInput* InputNode = Cast<UAnimGraphNode_BlendStackInput>(Pins[0]->LinkedTo[0]->GetOuter()))
15     Возвращает InputNode->Node.bOverridePlayRate
19 Возвращает true
```

<a id="sym-34356"></a>

## UAnimationBlendStackGraphSchema::CreateDefaultNodesForGraph

Plugins/Animation/BlendStack/Source/Editor/Private/AnimationBlendStackGraphSchema.cpp, строка 13 · function

```
void UAnimationBlendStackGraphSchema::CreateDefaultNodesForGraph(UEdGraph & Graph) const
```

AST · строки 13–42

```
15 Объявляет — UAnimationBlendStackGraph* TypedGraph = CastChecked<UAnimationBlendStackGraph>(&Graph);
17 Объявляет — UAnimGraphNode_BlendStackResult* ResultNode;
18 Объявляет — UAnimGraphNode_BlendStackInput* InputNode;
22 Объявляет — FGraphNodeCreator<UAnimGraphNode_BlendStackResult> NodeCreator(Graph);
23 Записывает в ResultNode значение NodeCreator.CreateNode()
24 Вызывает NodeCreator.Finalize()
25 Вызывает SetNodeMetaData(ResultNode, FNodeMetadata::DefaultGraphNode)
26 Записывает в TypedGraph->ResultNode значение ResultNode
31 Объявляет — FGraphNodeCreator<UAnimGraphNode_BlendStackInput> NodeCreator(Graph);
32 Записывает в InputNode значение NodeCreator.CreateNode()
33 Вызывает NodeCreator.Finalize()
34 Вызывает SetNodeMetaData(InputNode, FNodeMetadata::DefaultGraphNode)
37 Обновляет InputNode->NodePosX операцией -= с 200
41 Вызывает InputNode->Pins[0]->MakeLinkTo(ResultNode->Pins[0])
```

<a id="sym-34357"></a>

## DEFINE_LOG_CATEGORY

Plugins/Animation/BlendStack/Source/Editor/Private/BlendStackEditor.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogBlendStackEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-34358"></a>

## UE::BlendStack::FEditorModule::StartupModule

Plugins/Animation/BlendStack/Source/Editor/Private/BlendStackEditor.cpp, строка 19 · prototype

```
void UE::BlendStack::FEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0035.md#sym-34360)

<a id="sym-34359"></a>

## UE::BlendStack::FEditorModule::ShutdownModule

Plugins/Animation/BlendStack/Source/Editor/Private/BlendStackEditor.cpp, строка 20 · prototype

```
void UE::BlendStack::FEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0035.md#sym-34361)

<a id="sym-34360"></a>

## UE::BlendStack::FEditorModule::StartupModule

Plugins/Animation/BlendStack/Source/Editor/Private/BlendStackEditor.cpp, строка 23 · function

```
void UE::BlendStack::FEditorModule::StartupModule()
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-34361"></a>

## UE::BlendStack::FEditorModule::ShutdownModule

Plugins/Animation/BlendStack/Source/Editor/Private/BlendStackEditor.cpp, строка 27 · function

```
void UE::BlendStack::FEditorModule::ShutdownModule()
```

AST · строки 27–30

```
28 Пустое тело функции.
```

<a id="sym-34362"></a>

## IMPLEMENT_MODULE

Plugins/Animation/BlendStack/Source/Editor/Private/BlendStackEditor.cpp, строка 35 · prototype

```
IMPLEMENT_MODULE(UE::BlendStack::FEditorModule,BlendStackEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-34363"></a>

## UAnimGraphNode_BlendStack_Base::GetOutputLinkAttributes

Plugins/Animation/BlendStack/Source/Editor/Public/AnimGraphNode_BlendStack.h, строка 19 · prototype

```
UE_API void UAnimGraphNode_BlendStack_Base::GetOutputLinkAttributes(FNodeAttributeArray & OutAttributes) const
```

[Разбор связанной реализации](symbols-0035.md#sym-34333)

<a id="sym-34364"></a>

## UAnimGraphNode_BlendStack_Base::OnProcessDuringCompilation

Plugins/Animation/BlendStack/Source/Editor/Public/AnimGraphNode_BlendStack.h, строка 20 · prototype

```
UE_API void UAnimGraphNode_BlendStack_Base::OnProcessDuringCompilation(IAnimBlueprintCompilationContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

[Разбор связанной реализации](symbols-0035.md#sym-34336)

<a id="sym-34365"></a>

## UAnimGraphNode_BlendStack_Base::DoesSupportTimeForTransitionGetter

Plugins/Animation/BlendStack/Source/Editor/Public/AnimGraphNode_BlendStack.h, строка 22 · prototype

```
UE_API bool UAnimGraphNode_BlendStack_Base::DoesSupportTimeForTransitionGetter() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34337)

<a id="sym-34366"></a>

## UAnimGraphNode_BlendStack_Base::GetAnimationAsset

Plugins/Animation/BlendStack/Source/Editor/Public/AnimGraphNode_BlendStack.h, строка 23 · prototype

```
UE_API UAnimationAsset * UAnimGraphNode_BlendStack_Base::GetAnimationAsset() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34338)

<a id="sym-34367"></a>

## UAnimGraphNode_BlendStack_Base::GetTimePropertyName

Plugins/Animation/BlendStack/Source/Editor/Public/AnimGraphNode_BlendStack.h, строка 24 · prototype

```
UE_API const TCHAR * UAnimGraphNode_BlendStack_Base::GetTimePropertyName() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34339)

<a id="sym-34368"></a>

## UAnimGraphNode_BlendStack_Base::GetTimePropertyStruct

Plugins/Animation/BlendStack/Source/Editor/Public/AnimGraphNode_BlendStack.h, строка 25 · prototype

```
UE_API UScriptStruct * UAnimGraphNode_BlendStack_Base::GetTimePropertyStruct() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34340)

<a id="sym-34369"></a>

## UAnimGraphNode_BlendStack_Base::PostPlacedNewNode

Plugins/Animation/BlendStack/Source/Editor/Public/AnimGraphNode_BlendStack.h, строка 27 · prototype

```
UE_API void UAnimGraphNode_BlendStack_Base::PostPlacedNewNode()
```

[Разбор связанной реализации](symbols-0035.md#sym-34344)

<a id="sym-34370"></a>

## UAnimGraphNode_BlendStack_Base::GetJumpTargetForDoubleClick

Plugins/Animation/BlendStack/Source/Editor/Public/AnimGraphNode_BlendStack.h, строка 28 · prototype

```
UE_API UObject * UAnimGraphNode_BlendStack_Base::GetJumpTargetForDoubleClick() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34346)

<a id="sym-34371"></a>

## UAnimGraphNode_BlendStack_Base::JumpToDefinition

Plugins/Animation/BlendStack/Source/Editor/Public/AnimGraphNode_BlendStack.h, строка 29 · prototype

```
UE_API void UAnimGraphNode_BlendStack_Base::JumpToDefinition() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34347)

<a id="sym-34372"></a>

## UAnimGraphNode_BlendStack_Base::DestroyNode

Plugins/Animation/BlendStack/Source/Editor/Public/AnimGraphNode_BlendStack.h, строка 30 · prototype

```
UE_API void UAnimGraphNode_BlendStack_Base::DestroyNode()
```

[Разбор связанной реализации](symbols-0035.md#sym-34348)

<a id="sym-34373"></a>

## UAnimGraphNode_BlendStack_Base::PostPasteNode

Plugins/Animation/BlendStack/Source/Editor/Public/AnimGraphNode_BlendStack.h, строка 31 · prototype

```
UE_API void UAnimGraphNode_BlendStack_Base::PostPasteNode()
```

[Разбор связанной реализации](symbols-0035.md#sym-34349)

<a id="sym-34374"></a>

## UAnimGraphNode_BlendStack_Base::Serialize

Plugins/Animation/BlendStack/Source/Editor/Public/AnimGraphNode_BlendStack.h, строка 32 · prototype

```
UE_API void UAnimGraphNode_BlendStack_Base::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0035.md#sym-34341)

<a id="sym-34375"></a>

## UAnimGraphNode_BlendStack_Base::GetSubGraphs

Plugins/Animation/BlendStack/Source/Editor/Public/AnimGraphNode_BlendStack.h, строка 34 · prototype

```
UE_API TArray<UEdGraph * > UAnimGraphNode_BlendStack_Base::GetSubGraphs() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34345)

<a id="sym-34376"></a>

## UAnimGraphNode_BlendStack_Base::BakeDataDuringCompilation

Plugins/Animation/BlendStack/Source/Editor/Public/AnimGraphNode_BlendStack.h, строка 35 · prototype

```
UE_API void UAnimGraphNode_BlendStack_Base::BakeDataDuringCompilation(class FCompilerResultsLog & MessageLog)
```

[Разбор связанной реализации](symbols-0035.md#sym-34334)

<a id="sym-34377"></a>

## UAnimGraphNode_BlendStack_Base::ExpandGraphAndProcessNodes

Plugins/Animation/BlendStack/Source/Editor/Public/AnimGraphNode_BlendStack.h, строка 39 · prototype

```
UE_API void UAnimGraphNode_BlendStack_Base::ExpandGraphAndProcessNodes(int GraphIndex,UEdGraph * SourceGraph,UAnimGraphNode_Base * SourceRootNode,TArrayView<UAnimGraphNode_BlendStackInput * > SourceInputNode,IAnimBlueprintCompilationContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData,UAnimGraphNode_Base * & OutRootNode,TArrayView<UAnimGraphNode_BlendStackInput * > OutInputNodes)
```

[Разбор связанной реализации](symbols-0035.md#sym-34335)

Комментарий исходника

```
Helper function for compilation
```

<a id="sym-34378"></a>

## UAnimGraphNode_BlendStack_Base::GetBlendStackNode

Plugins/Animation/BlendStack/Source/Editor/Public/AnimGraphNode_BlendStack.h, строка 46 · prototype

```
FAnimNode_BlendStack_Standalone * UAnimGraphNode_BlendStack_Base::GetBlendStackNode() const
```

Явное объявление · строки 46–46

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-34379"></a>

## UAnimGraphNode_BlendStack_Base::GetMaxActiveBlends

Plugins/Animation/BlendStack/Source/Editor/Public/AnimGraphNode_BlendStack.h, строка 47 · prototype

```
UE_API int32 UAnimGraphNode_BlendStack_Base::GetMaxActiveBlends() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34342)

<a id="sym-34380"></a>

## UAnimGraphNode_BlendStack_Base::CreateGraph

Plugins/Animation/BlendStack/Source/Editor/Public/AnimGraphNode_BlendStack.h, строка 51 · prototype

```
UE_API void UAnimGraphNode_BlendStack_Base::CreateGraph()
```

[Разбор связанной реализации](symbols-0035.md#sym-34343)

<a id="sym-34381"></a>

## UAnimGraphNode_BlendStack::Serialize

Plugins/Animation/BlendStack/Source/Editor/Public/AnimGraphNode_BlendStack.h, строка 65 · prototype

```
void UAnimGraphNode_BlendStack::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0035.md#sym-34328)

<a id="sym-34382"></a>

## UAnimGraphNode_BlendStack::GetNodeTitleColor

Plugins/Animation/BlendStack/Source/Editor/Public/AnimGraphNode_BlendStack.h, строка 66 · prototype

```
FLinearColor UAnimGraphNode_BlendStack::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34329)

<a id="sym-34383"></a>

## UAnimGraphNode_BlendStack::GetTooltipText

Plugins/Animation/BlendStack/Source/Editor/Public/AnimGraphNode_BlendStack.h, строка 67 · prototype

```
FText UAnimGraphNode_BlendStack::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34330)

<a id="sym-34384"></a>

## UAnimGraphNode_BlendStack::GetNodeTitle

Plugins/Animation/BlendStack/Source/Editor/Public/AnimGraphNode_BlendStack.h, строка 68 · prototype

```
FText UAnimGraphNode_BlendStack::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0035.md#sym-34331)

<a id="sym-34385"></a>

## UAnimGraphNode_BlendStack::GetMenuCategory

Plugins/Animation/BlendStack/Source/Editor/Public/AnimGraphNode_BlendStack.h, строка 69 · prototype

```
FText UAnimGraphNode_BlendStack::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34332)

<a id="sym-34386"></a>

## UAnimGraphNode_BlendStack::GetBlendStackNode

Plugins/Animation/BlendStack/Source/Editor/Public/AnimGraphNode_BlendStack.h, строка 72 · function

```
FAnimNode_BlendStack_Standalone * UAnimGraphNode_BlendStack::GetBlendStackNode() const
```

AST · строки 72–72

```
72 Возвращает (FAnimNode_BlendStack_Standalone*)(&Node)
```

<a id="sym-34387"></a>

## UAnimGraphNode_BlendStackInput::GetNodeTitle

Plugins/Animation/BlendStack/Source/Editor/Public/AnimGraphNode_BlendStackInput.h, строка 19 · prototype

```
FText UAnimGraphNode_BlendStackInput::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0035.md#sym-34350)

<a id="sym-34388"></a>

## UAnimGraphNode_BlendStackInput::GetMenuCategory

Plugins/Animation/BlendStack/Source/Editor/Public/AnimGraphNode_BlendStackInput.h, строка 20 · prototype

```
FText UAnimGraphNode_BlendStackInput::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34351)

<a id="sym-34389"></a>

## UAnimGraphNode_BlendStackInput::CanUserDeleteNode

Plugins/Animation/BlendStack/Source/Editor/Public/AnimGraphNode_BlendStackInput.h, строка 22 · prototype

```
bool UAnimGraphNode_BlendStackInput::CanUserDeleteNode() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34352)

<a id="sym-34390"></a>

## UAnimGraphNode_BlendStackInput::CanDuplicateNode

Plugins/Animation/BlendStack/Source/Editor/Public/AnimGraphNode_BlendStackInput.h, строка 23 · prototype

```
bool UAnimGraphNode_BlendStackInput::CanDuplicateNode() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34353)

<a id="sym-34391"></a>

## UAnimGraphNode_BlendStackInput::IsCompatibleWithGraph

Plugins/Animation/BlendStack/Source/Editor/Public/AnimGraphNode_BlendStackInput.h, строка 24 · prototype

```
bool UAnimGraphNode_BlendStackInput::IsCompatibleWithGraph(UEdGraph const * Graph) const
```

[Разбор связанной реализации](symbols-0035.md#sym-34354)

<a id="sym-34392"></a>

## UAnimGraphNode_BlendStackInput::IsEditable

Plugins/Animation/BlendStack/Source/Editor/Public/AnimGraphNode_BlendStackInput.h, строка 27 · function

```
bool UAnimGraphNode_BlendStackInput::IsEditable() const
```

Возвращает результат CanUserDeleteNode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает CanUserDeleteNode()
```

<a id="sym-34393"></a>

## UAnimGraphNode_BlendStackResult::IsNodeRootSet

Plugins/Animation/BlendStack/Source/Editor/Public/AnimGraphNode_BlendStackResult.h, строка 14 · prototype

```
bool UAnimGraphNode_BlendStackResult::IsNodeRootSet() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34355)

<a id="sym-34394"></a>

## UAnimationBlendStackGraphSchema::CreateDefaultNodesForGraph

Plugins/Animation/BlendStack/Source/Editor/Public/AnimationBlendStackGraphSchema.h, строка 14 · prototype

```
void UAnimationBlendStackGraphSchema::CreateDefaultNodesForGraph(UEdGraph & Graph) const
```

[Разбор связанной реализации](symbols-0035.md#sym-34356)

Комментарий исходника

```
~ Begin UEdGraphSchema Interface.
```

<a id="sym-34395"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Animation/BlendStack/Source/Editor/Public/BlendStackEditor.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogBlendStackEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-34396"></a>

## FBlendStackAnimPlayer::Initialize

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 35 · function

```
void FBlendStackAnimPlayer::Initialize(const FAnimationInitializeContext & Context,UAnimationAsset * AnimationAsset,float AccumulatedTime,bool bLoop,bool bMirrored,UMirrorDataTable * MirrorDataTable,float BlendTime,const UBlendProfile * InBlendProfile,EAlphaBlendOption InBlendOption,const FVector & BlendParameters,float PlayRate,float ActivationDelay,int32 InPoseLinkIdx,FName GroupName,EAnimGroupRole::Type GroupRole,EAnimSyncMethod GroupMethod,bool bOverridePositionWhenJoiningSyncGroupAsLeader)
```

AST · строки 35–141

```
39 Если (bMirrored && !MirrorDataTable)
41   Вызывает UE_LOGF(LogBlendStack, Error, "FBlendStackAnimPlayer::Initialize failed for '%ls'. Mirroring will not work because MirrorDataTable is missing", *GetNameSafe(AnimationAsset))
44 Вызывает check(Context.AnimInstanceProxy)
45 Объявляет — USkeleton* Skeleton = Context.AnimInstanceProxy->GetSkeleton();
46 Вызывает check(Skeleton)
48 Объявляет — const FReferenceSkeleton& RefSkeleton = Skeleton->GetReferenceSkeleton();
49 Объявляет — const int32 NumSkeletonBones = RefSkeleton.GetNum();
50 Если (NumSkeletonBones <= 0)
52   Вызывает UE_LOGF(LogBlendStack, Error, "FBlendStackAnimPlayer::Initialize failed for '%ls'. Skeleton has no bones?!", *GetNameSafe(AnimationAsset))
54 Иначе
54   Если (BlendTime > UE_KINDA_SMALL_NUMBER)
57     Если (InBlendProfile != nullptr)
59       Вызывает TotalBlendInTimePerBone.SetNumUninitialized(NumSkeletonBones)
60       Вызывает InBlendProfile->FillSkeletonBoneDurationsArray(TotalBlendInTimePerBone, BlendTime, Skeleton)
64 Записывает в BlendOption значение InBlendOption
65 Записывает в BlendProfile значение InBlendProfile
67 Записывает в TotalBlendInTime значение BlendTime
68 Записывает в CurrentBlendInTime значение 0.f
69 Записывает в TimeToActivation значение ActivationDelay
71 Вызывает MirrorNode.SetMirrorDataTable(MirrorDataTable)
72 Вызывает MirrorNode.SetMirror(bMirrored)
74 Объявляет — bool bUnsupportedAnimAsset = false;
75 Если (Cast<UAnimMontage>(AnimationAsset))
77   Записывает в bUnsupportedAnimAsset значение true
79 Иначе
79   Если (UAnimSequenceBase* SequenceBase = Cast<UAnimSequenceBase>(AnimationAsset))
81     Вызывает BlendSpacePlayerNode.SetBlendSpace(nullptr)
83     Вызывает SequencePlayerNode.SetAccumulatedTime(AccumulatedTime)
84     Вызывает SequencePlayerNode.SetSequence(SequenceBase)
85     Вызывает SequencePlayerNode.SetLoopAnimation(bLoop)
86     Вызывает SequencePlayerNode.SetPlayRate(PlayRate)
87     Вызывает SequencePlayerNode.SetGroupMethod(GroupMethod)
88     Вызывает SequencePlayerNode.SetGroupName(GroupName)
89     Вызывает SequencePlayerNode.SetGroupRole(GroupRole)
90     Вызывает SequencePlayerNode.SetOverridePositionWhenJoiningSyncGroupAsLeader(bOverridePositionWhenJoiningSyncGroupAsLeader)
92   Иначе
92     Если (UBlendSpace* BlendSpace = Cast<UBlendSpace>(AnimationAsset))
94       Вызывает SequencePlayerNode.SetSequence(nullptr)
97       Записывает в AccumulatedTime значение FMath::Clamp(AccumulatedTime, 0.f, 1.f)
99       Вызывает BlendSpacePlayerNode.SetResetPlayTimeWhenBlendSpaceChanges(false /*!bReset*/)
100       Вызывает BlendSpacePlayerNode.SetAccumulatedTime(AccumulatedTime)
101       Вызывает BlendSpacePlayerNode.SetBlendSpace(BlendSpace)
102       Вызывает BlendSpacePlayerNode.SetLoop(bLoop)
103       Вызывает BlendSpacePlayerNode.SetPlayRate(PlayRate)
104       Вызывает BlendSpacePlayerNode.SetPosition(BlendParameters)
105       Вызывает BlendSpacePlayerNode.SetGroupMethod(GroupMethod)
106       Вызывает BlendSpacePlayerNode.SetGroupName(GroupName)
107       Вызывает BlendSpacePlayerNode.SetGroupRole(GroupRole)
108       Вызывает BlendSpacePlayerNode.SetOverridePositionWhenJoiningSyncGroupAsLeader(bOverridePositionWhenJoiningSyncGroupAsLeader)
110     Иначе
110       Если (AnimationAsset)
112         Записывает в bUnsupportedAnimAsset значение true
115 Если (bUnsupportedAnimAsset)
117   Вызывает BlendSpacePlayerNode.SetBlendSpace(nullptr)
118   Вызывает SequencePlayerNode.SetSequence(nullptr)
120   Вызывает UE_LOGF(LogBlendStack, Error, "FBlendStackAnimPlayer::Initialize unsupported AnimationAsset %ls", *GetNameSafe(AnimationAsset))
123 Вызывает UpdateSourceLinkNode()
124 Записывает в PoseLinkIndex значение InPoseLinkIdx
126 Вызывает OverrideCurve.Empty()
128 Ветка препроцессора — #if OBJECT_TRACE_ENABLED && (ENABLE_ANIM_DEBUG || ENABLE_VISUAL_LOG)
130   Объявляет — auto MakeDebugColor = [](uint32 InSeed) { FRandomStream Stream(InSeed); const uint8 Hue = (uint8)(Stream.FRand() * 255.0f); const uint8 SatVal = 196; return FLinearColor::MakeFromHSV8(Hue, SatVal, SatVal); };
138   Объявляет — uint64 AssetId = FObjectTrace::GetObjectId(AnimationAsset);
139   Записывает в DebugColor значение MakeDebugColor(CityHash32(reinterpret_cast<char*>(&AssetId), 8)).ToFColor(true)
```

<a id="sym-34397"></a>

## FBlendStackAnimPlayer::Initialize::__anon043423a20102

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 131 · function

```
FBlendStackAnimPlayer::Initialize::__anon043423a20102(uint32 InSeed)
```

Лямбда AST · строки 131–136

```
130 Захват лямбды — []
132 Объявляет — FRandomStream Stream(InSeed);
133 Объявляет — const uint8 Hue = (uint8)(Stream.FRand() * 255.0f);
134 Объявляет — const uint8 SatVal = 196;
135 Возвращает FLinearColor::MakeFromHSV8(Hue, SatVal, SatVal)
```

<a id="sym-34398"></a>

## FBlendStackAnimPlayer::GetSecondsFromEnd

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 143 · function

```
float FBlendStackAnimPlayer::GetSecondsFromEnd() const
```

AST · строки 143–164

```
145 Объявляет — float TimeFromEndInSeconds = 0.f;
147 Если (SequencePlayerNode.GetSequence())
149   Объявляет — const float AccumulatedTime = SequencePlayerNode.GetAccumulatedTime();
150   Записывает в TimeFromEndInSeconds значение SequencePlayerNode.GetTimeFromEnd(AccumulatedTime)
152 Иначе
152   Если (const UBlendSpace* BlendSpace = BlendSpacePlayerNode.GetBlendSpace())
154     Объявляет — int32 TriangulationIndex = 0;
155     Объявляет — TArray<FBlendSampleData> BlendSamples;
156     Объявляет — const FVector BlendParameters = BlendSpacePlayerNode.GetPosition();
157     Вызывает BlendSpace->GetSamplesFromBlendInput(BlendParameters, BlendSamples, TriangulationIndex, true)
158     Объявляет — const float PlayLength = BlendSpace->GetAnimationLengthFromSampleData(BlendSamples);
159     Объявляет — const float AccumulatedTime = BlendSpacePlayerNode.GetAccumulatedTime();
160     Записывает в TimeFromEndInSeconds значение BlendSpacePlayerNode.GetTimeFromEnd(AccumulatedTime) * PlayLength
163 Возвращает TimeFromEndInSeconds
```

<a id="sym-34399"></a>

## FBlendStackAnimPlayer::UpdatePlayRate

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 166 · function

```
void FBlendStackAnimPlayer::UpdatePlayRate(float PlayRate)
```

AST · строки 166–176

```
168 Если (SequencePlayerNode.GetSequence())
170   Вызывает SequencePlayerNode.SetPlayRate(PlayRate)
172 Иначе
172   Если (BlendSpacePlayerNode.GetBlendSpace())
174     Вызывает BlendSpacePlayerNode.SetPlayRate(PlayRate)
```

<a id="sym-34400"></a>

## FBlendStackAnimPlayer::StorePoseContext

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 178 · function

```
void FBlendStackAnimPlayer::StorePoseContext(const FPoseContext & PoseContext)
```

AST · строки 178–192

```
180 Вызывает SequencePlayerNode.SetSequence(nullptr)
181 Вызывает BlendSpacePlayerNode.SetBlendSpace(nullptr)
182 Вызывает MirrorNode.SetSourceLinkNode(nullptr)
184 Если (PoseContext.Pose.IsValid())
186   Записывает в StoredBones значение PoseContext.Pose.GetBones()
187   Записывает в StoredBoneContainer значение PoseContext.Pose.GetBoneContainer()
190 Вызывает StoredCurve.CopyFrom(PoseContext.Curve)
191 Вызывает StoredAttributes.CopyFrom(PoseContext.CustomAttributes, PoseContext.Pose.GetBoneContainer())
```

<a id="sym-34401"></a>

## FBlendStackAnimPlayer::HasValidPoseContext

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 194 · function

```
bool FBlendStackAnimPlayer::HasValidPoseContext() const
```

AST · строки 194–197

```
196 Возвращает !StoredBones.IsEmpty() && StoredBoneContainer.IsValid()
```

<a id="sym-34402"></a>

## FBlendStackAnimPlayer::MovePoseContextTo

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 199 · function

```
void FBlendStackAnimPlayer::MovePoseContextTo(FBlendStackAnimPlayer & Other)
```

AST · строки 199–209

```
202 Записывает в Other.StoredBones значение MoveTemp(StoredBones)
203 Записывает в Other.StoredCurve значение MoveTemp(StoredCurve)
204 Записывает в Other.StoredAttributes значение MoveTemp(StoredAttributes)
205 Записывает в Other.StoredBoneContainer значение MoveTemp(StoredBoneContainer)
208 Вызывает Other.StoredBones.Reset()
```

<a id="sym-34403"></a>

## FBlendStackAnimPlayer::RestorePoseContext

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 211 · function

```
void FBlendStackAnimPlayer::RestorePoseContext(FPoseContext & PoseContext) const
```

AST · строки 211–258

```
213 Вызывает check(!SequencePlayerNode.GetSequence() && !BlendSpacePlayerNode.GetBlendSpace())
215 Если (StoredBoneContainer.IsValid())
219   Если (PoseContext.Pose.GetBoneContainer().GetSerialNumber() == StoredBoneContainer.GetSerialNumber())
221     Если (StoredBones.IsEmpty())
223       Вызывает PoseContext.ResetToRefPose()
225     Иначе
227       Вызывает check(PoseContext.Pose.GetNumBones() == StoredBones.Num())
228       Вызывает FMemory::Memcpy(PoseContext.Pose.GetMutableBones().GetData(), StoredBones.GetData(), sizeof(FTransform) * PoseContext.Pose.GetNumBones())
231   Иначе
233     Объявляет — const FBoneContainer CurrentBoneContainer = PoseContext.Pose.GetBoneContainer();
234     Перебор — for (FCompactPoseBoneIndex CompactPoseIndex : PoseContext.Pose.ForEachBoneIndex())
237       Объявляет — const FSkeletonPoseBoneIndex SkeletonPoseIndex = CurrentBoneContainer.GetSkeletonPoseIndexFromCompactPoseIndex(CompactPoseIndex);
238       Объявляет — const FCompactPoseBoneIndex StoredCompactPoseIndex = StoredBoneContainer.GetCompactPoseIndexFromSkeletonPoseIndex(SkeletonPoseIndex);
239       Если (StoredCompactPoseIndex == INDEX_NONE)
242         Записывает в PoseContext.Pose[CompactPoseIndex] значение CurrentBoneContainer.GetRefPoseTransform(CompactPoseIndex)
244       Иначе
246         Записывает в PoseContext.Pose[CompactPoseIndex] значение StoredBones[StoredCompactPoseIndex.GetInt()]
251 Иначе
253   Вызывает PoseContext.ResetToRefPose()
256 Вызывает PoseContext.Curve.CopyFrom(StoredCurve)
257 Вызывает PoseContext.CustomAttributes.CopyFrom(StoredAttributes, PoseContext.Pose.GetBoneContainer())
```

<a id="sym-34404"></a>

## FBlendStackAnimPlayer::UpdateSourceLinkNode

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 262 · function

```
void FBlendStackAnimPlayer::UpdateSourceLinkNode()
```

AST · строки 262–276

```
264 Если (SequencePlayerNode.GetSequence())
266   Вызывает MirrorNode.SetSourceLinkNode(&SequencePlayerNode)
268 Иначе
268   Если (BlendSpacePlayerNode.GetBlendSpace())
270     Вызывает MirrorNode.SetSourceLinkNode(&BlendSpacePlayerNode)
272   Иначе
274     Вызывает MirrorNode.SetSourceLinkNode(nullptr)
```

<a id="sym-34405"></a>

## FBlendStackAnimPlayer::IsLooping

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 278 · function

```
bool FBlendStackAnimPlayer::IsLooping() const
```

AST · строки 278–291

```
280 Если (SequencePlayerNode.GetSequence())
282   Возвращает SequencePlayerNode.IsLooping()
285 Если (BlendSpacePlayerNode.GetBlendSpace())
287   Возвращает BlendSpacePlayerNode.IsLooping()
290 Возвращает false
```

<a id="sym-34406"></a>

## FBlendStackAnimPlayer::Evaluate_AnyThread

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 293 · function

```
void FBlendStackAnimPlayer::Evaluate_AnyThread(FPoseContext & Output)
```

AST · строки 293–309

```
295 Если (SequencePlayerNode.GetSequence() || BlendSpacePlayerNode.GetBlendSpace())
297   Вызывает UpdateSourceLinkNode()
298   Вызывает MirrorNode.Evaluate_AnyThread(Output)
300   Если (OverrideCurve.Num() != 0)
302     Вызывает UE::Anim::FNamedValueArrayUtils::Union(Output.Curve, OverrideCurve)
305 Иначе
307   Вызывает RestorePoseContext(Output)
```

<a id="sym-34407"></a>

## FBlendStackAnimPlayer::Update_AnyThread

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 311 · function

```
void FBlendStackAnimPlayer::Update_AnyThread(const FAnimationUpdateContext & Context)
```

AST · строки 311–315

```
313 Вызывает UpdateSourceLinkNode()
314 Вызывает MirrorNode.Update_AnyThread(Context)
```

<a id="sym-34408"></a>

## FBlendStackAnimPlayer::GetAccumulatedTime

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 317 · function

```
float FBlendStackAnimPlayer::GetAccumulatedTime() const
```

AST · строки 317–332

```
319 Если (SequencePlayerNode.GetSequence())
321   Возвращает SequencePlayerNode.GetAccumulatedTime()
324 Если (BlendSpacePlayerNode.GetBlendSpace())
327   Вызывает check(BlendSpacePlayerNode.GetAccumulatedTime() >= 0.f && BlendSpacePlayerNode.GetAccumulatedTime() <= 1.f)
328   Возвращает BlendSpacePlayerNode.GetAccumulatedTime()
331 Возвращает 0.f
```

<a id="sym-34409"></a>

## FBlendStackAnimPlayer::GetGroupMethod

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 334 · function

```
EAnimSyncMethod FBlendStackAnimPlayer::GetGroupMethod() const
```

AST · строки 334–347

```
336 Если (SequencePlayerNode.GetSequence())
338   Возвращает SequencePlayerNode.GetGroupMethod()
341 Если (BlendSpacePlayerNode.GetBlendSpace())
343   Возвращает BlendSpacePlayerNode.GetGroupMethod()
346 Возвращает EAnimSyncMethod::DoNotSync
```

<a id="sym-34410"></a>

## FBlendStackAnimPlayer::GetGroupName

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 349 · function

```
FName FBlendStackAnimPlayer::GetGroupName() const
```

AST · строки 349–362

```
351 Если (SequencePlayerNode.GetSequence())
353   Возвращает SequencePlayerNode.GetGroupName()
356 Если (BlendSpacePlayerNode.GetBlendSpace())
358   Возвращает BlendSpacePlayerNode.GetGroupName()
361 Возвращает FName()
```

<a id="sym-34411"></a>

## FBlendStackAnimPlayer::GetGroupRole

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 364 · function

```
EAnimGroupRole::Type FBlendStackAnimPlayer::GetGroupRole() const
```

AST · строки 364–377

```
366 Если (SequencePlayerNode.GetSequence())
368   Возвращает SequencePlayerNode.GetGroupRole()
371 Если (BlendSpacePlayerNode.GetBlendSpace())
373   Возвращает BlendSpacePlayerNode.GetGroupRole()
376 Возвращает EAnimGroupRole::Type::CanBeLeader
```

<a id="sym-34412"></a>

## FBlendStackAnimPlayer::GetOverridePositionWhenJoiningSyncGroupAsLeader

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 379 · function

```
bool FBlendStackAnimPlayer::GetOverridePositionWhenJoiningSyncGroupAsLeader() const
```

AST · строки 379–392

```
381 Если (SequencePlayerNode.GetSequence())
383   Возвращает SequencePlayerNode.GetOverridePositionWhenJoiningSyncGroupAsLeader()
386 Если (BlendSpacePlayerNode.GetBlendSpace())
388   Возвращает BlendSpacePlayerNode.GetOverridePositionWhenJoiningSyncGroupAsLeader()
391 Возвращает false
```

<a id="sym-34413"></a>

## FBlendStackAnimPlayer::GetBlendProfile

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 394 · function

```
const UBlendProfile * FBlendStackAnimPlayer::GetBlendProfile() const
```

Возвращает результат BlendProfile.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 394–397

```
396 Возвращает BlendProfile.Get()
```

<a id="sym-34414"></a>

## FBlendStackAnimPlayer::GetMirrorDataTable

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 399 · function

```
UMirrorDataTable * FBlendStackAnimPlayer::GetMirrorDataTable() const
```

Возвращает результат MirrorNode.GetMirrorDataTable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 399–402

```
401 Возвращает MirrorNode.GetMirrorDataTable()
```

<a id="sym-34415"></a>

## FBlendStackAnimPlayer::GetCurrentAssetTime

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 404 · function

```
float FBlendStackAnimPlayer::GetCurrentAssetTime() const
```

AST · строки 404–417

```
406 Если (SequencePlayerNode.GetSequence())
408   Возвращает SequencePlayerNode.GetCurrentAssetTime()
411 Если (BlendSpacePlayerNode.GetBlendSpace())
413   Возвращает BlendSpacePlayerNode.GetCurrentAssetTime()
416 Возвращает 0.f
```

<a id="sym-34416"></a>

## FBlendStackAnimPlayer::GetCurrentAssetLength

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 419 · function

```
float FBlendStackAnimPlayer::GetCurrentAssetLength() const
```

AST · строки 419–432

```
421 Если (SequencePlayerNode.GetSequence())
423   Возвращает SequencePlayerNode.GetCurrentAssetLength()
426 Если (BlendSpacePlayerNode.GetBlendSpace())
428   Возвращает BlendSpacePlayerNode.GetCurrentAssetLength()
431 Возвращает 0.f
```

<a id="sym-34417"></a>

## FBlendStackAnimPlayer::GetPlayRate

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 434 · function

```
float FBlendStackAnimPlayer::GetPlayRate() const
```

AST · строки 434–447

```
436 Если (SequencePlayerNode.GetSequence())
438   Возвращает SequencePlayerNode.GetPlayRate()
441 Если (BlendSpacePlayerNode.GetBlendSpace())
443   Возвращает BlendSpacePlayerNode.GetPlayRate()
446 Возвращает 0.f
```

<a id="sym-34418"></a>

## FBlendStackAnimPlayer::GetAssetPlayerNode

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 449 · function

```
FAnimNode_AssetPlayerBase * FBlendStackAnimPlayer::GetAssetPlayerNode()
```

AST · строки 449–462

```
451 Если (SequencePlayerNode.GetSequence())
453   Возвращает &SequencePlayerNode
455 Иначе
455   Если (BlendSpacePlayerNode.GetBlendSpace())
457     Возвращает &BlendSpacePlayerNode
461 Возвращает nullptr
```

<a id="sym-34419"></a>

## FBlendStackAnimPlayer::GetDebugColor

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 465 · function

```
FColor FBlendStackAnimPlayer::GetDebugColor() const
```

AST · строки 465–468

```
467 Возвращает DebugColor
```

<a id="sym-34420"></a>

## FBlendStackAnimPlayer::UpdateWithDeltaTime

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 471 · function

```
void FBlendStackAnimPlayer::UpdateWithDeltaTime(float DeltaTime,int32 PlayerDepth,float PlayerDepthBlendInTimeMultiplier)
```

AST · строки 471–499

```
473 Объявляет — const bool bIsMainPlayer = PlayerDepth == 0;
475 Если (TimeToActivation > 0.f)
477   Обновляет TimeToActivation операцией -= с DeltaTime
479   Если (TimeToActivation < 0.f)
481     Записывает в DeltaTime значение -TimeToActivation
482     Записывает в TimeToActivation значение 0.f
484   Иначе
486     Записывает в DeltaTime значение 0.f
490 Если (bIsMainPlayer)
492   Обновляет CurrentBlendInTime операцией += с DeltaTime
494 Иначе
496   Объявляет — const float ScaledDeltaTime = DeltaTime * FMath::Pow(PlayerDepthBlendInTimeMultiplier, PlayerDepth + 1);
497   Обновляет CurrentBlendInTime операцией += с ScaledDeltaTime
```

<a id="sym-34421"></a>

## FBlendStackAnimPlayer::GetBlendParameters

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 501 · function

```
FVector FBlendStackAnimPlayer::GetBlendParameters() const
```

AST · строки 501–509

```
503 Если (BlendSpacePlayerNode.GetBlendSpace())
505   Возвращает BlendSpacePlayerNode.GetPosition()
508 Возвращает FVector::ZeroVector
```

<a id="sym-34422"></a>

## FBlendStackAnimPlayer::SetBlendParameters

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 511 · function

```
void FBlendStackAnimPlayer::SetBlendParameters(const FVector & BlendParameters)
```

AST · строки 511–517

```
513 Если (BlendSpacePlayerNode.GetBlendSpace())
515   Вызывает BlendSpacePlayerNode.SetPosition(BlendParameters)
```

<a id="sym-34423"></a>

## FBlendStackAnimPlayer::GetAnimationName

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 519 · function

```
FString FBlendStackAnimPlayer::GetAnimationName() const
```

AST · строки 519–534

```
521 Если (SequencePlayerNode.GetSequence())
523   Вызывает check(SequencePlayerNode.GetSequence())
524   Возвращает SequencePlayerNode.GetSequence()->GetName()
527 Если (BlendSpacePlayerNode.GetBlendSpace())
529   Вызывает check(BlendSpacePlayerNode.GetBlendSpace())
530   Возвращает BlendSpacePlayerNode.GetBlendSpace()->GetName()
533 Возвращает FString("StoredPose")
```

<a id="sym-34424"></a>

## FBlendStackAnimPlayer::GetAnimationAsset

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 536 · function

```
UAnimationAsset * FBlendStackAnimPlayer::GetAnimationAsset() const
```

AST · строки 536–549

```
538 Если (SequencePlayerNode.GetSequence())
540   Возвращает SequencePlayerNode.GetSequence()
543 Если (BlendSpacePlayerNode.GetBlendSpace())
545   Возвращает BlendSpacePlayerNode.GetBlendSpace()
548 Возвращает nullptr
```

<a id="sym-34425"></a>

## FBlendStackAnimPlayer::GetBlendInPercentage

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 551 · function

```
float FBlendStackAnimPlayer::GetBlendInPercentage() const
```

AST · строки 551–564

```
553 Если (TotalBlendInTime < UE_SMALL_NUMBER)
555   Если (TimeToActivation > 0.f)
557     Возвращает 0.f
559   Возвращает 1.f
562 Вызывает check(CurrentBlendInTime >= 0.f)
563 Возвращает FMath::Min(CurrentBlendInTime / TotalBlendInTime, 1.f)
```

<a id="sym-34426"></a>

## FBlendStackAnimPlayer::GetBlendInWeightsNum

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 566 · function

```
int32 FBlendStackAnimPlayer::GetBlendInWeightsNum() const
```

Возвращает результат TotalBlendInTimePerBone.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 566–569

```
568 Возвращает TotalBlendInTimePerBone.Num()
```

<a id="sym-34427"></a>

## FBlendStackAnimPlayer::GetBlendInWeight

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 571 · function

```
float FBlendStackAnimPlayer::GetBlendInWeight() const
```

AST · строки 571–576

```
573 Объявляет — const float BlendInPercentage = GetBlendInPercentage();
574 Объявляет — const float BlendInWeight = FAlphaBlend::AlphaToBlendOption(BlendInPercentage, GetBlendOption());
575 Возвращает BlendInWeight
```

<a id="sym-34428"></a>

## FBlendStackAnimPlayer::GetBlendInWeights

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 578 · function

```
void FBlendStackAnimPlayer::GetBlendInWeights(TArrayView<float> Weights) const
```

AST · строки 578–597

```
580 Вызывает check(Weights.Num() == GetBlendInWeightsNum())
582 Объявляет — const float WeightForZeroBlendInTime = TimeToActivation > 0.f ? 0.f : 1.f;
583 Цикл — for (int32 BoneIdx = 0; BoneIdx < Weights.Num(); ++BoneIdx)
585   Объявляет — const float TotalBlendInTimeBoneIdx = TotalBlendInTimePerBone[BoneIdx];
586   Если (TotalBlendInTimeBoneIdx < UE_SMALL_NUMBER)
588     Записывает в Weights[BoneIdx] значение WeightForZeroBlendInTime
590   Иначе
592     Вызывает check(CurrentBlendInTime >= 0.f)
593     Объявляет — const float LinearWeight = FMath::Min(CurrentBlendInTime / TotalBlendInTimeBoneIdx, 1.f);
594     Записывает в Weights[BoneIdx] значение FAlphaBlend::AlphaToBlendOption(LinearWeight, BlendOption)
```

<a id="sym-34429"></a>

## GetBlendInWeightsCompactPose

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 602 · function

```
void GetBlendInWeightsCompactPose(const FBlendStackAnimPlayer & AnimPlayer,const TCustomBoneIndexArray<float,FSkeletonPoseBoneIndex> & TotalBlendInTimePerBone,TArrayView<float> Weights,const FBoneContainer & BoneContainer)
```

AST · строки 602–629

```
604 Объявляет — const int32 CompactPoseNumBones = BoneContainer.GetCompactPoseNumBones();
605 Вызывает check(Weights.Num() == CompactPoseNumBones)
607 Объявляет — const float WeightForZeroBlendInTime = AnimPlayer.GetTimeToActivation() > 0.f ? 0.f : 1.f;
608 Цикл — for (int32 CompactPoseBoneIdx = 0; CompactPoseBoneIdx < CompactPoseNumBones; ++CompactPoseBoneIdx)
610   Объявляет — const FSkeletonPoseBoneIndex SkeletonBoneIdx = BoneContainer.GetSkeletonPoseIndexFromCompactPoseIndex(FCompactPoseBoneIndex(CompactPoseBoneIdx));
611   Если (!SkeletonBoneIdx.IsValid())
613     Записывает в Weights[CompactPoseBoneIdx] значение 0.0f
614     Переходит к следующей итерации — continue;
617   Объявляет — const float TotalBlendInTimeBoneIdx = TotalBlendInTimePerBone[SkeletonBoneIdx];
618   Если (TotalBlendInTimeBoneIdx < UE_SMALL_NUMBER)
620     Записывает в Weights[CompactPoseBoneIdx] значение WeightForZeroBlendInTime
622   Иначе
624     Вызывает check(AnimPlayer.GetCurrentBlendInTime() >= 0.f)
625     Объявляет — const float LinearWeight = FMath::Min(AnimPlayer.GetCurrentBlendInTime() / TotalBlendInTimeBoneIdx, 1.f);
626     Записывает в Weights[CompactPoseBoneIdx] значение FAlphaBlend::AlphaToBlendOption(LinearWeight, AnimPlayer.GetBlendOption())
```

<a id="sym-34430"></a>

## FAnimNode_BlendStack_Standalone::UpdateBlendspaceParameters

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 635 · function

```
void FAnimNode_BlendStack_Standalone::UpdateBlendspaceParameters(const EBlendStack_BlendspaceUpdateMode UpdateMode,const FVector & BlendParameters)
```

AST · строки 635–654

```
638 Если (UpdateMode == EBlendStack_BlendspaceUpdateMode::UpdateAll)
641   Перебор — for (FBlendStackAnimPlayer& Player : AnimPlayers)
643     Вызывает Player.SetBlendParameters(BlendParameters)
646 Иначе
646   Если (UpdateMode == EBlendStack_BlendspaceUpdateMode::UpdateActiveOnly)
649     Если (!AnimPlayers.IsEmpty())
651       Вызывает AnimPlayers[0].SetBlendParameters(BlendParameters)
```

<a id="sym-34431"></a>

## FAnimNode_BlendStack_Standalone::PopLastAnimPlayer

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 656 · function

```
void FAnimNode_BlendStack_Standalone::PopLastAnimPlayer()
```

AST · строки 656–675

```
658 Объявляет — const int32 LastAnimPlayerIndex = AnimPlayers.Num() - 1;
660 Ветка препроцессора — #if DO_CHECK
661   Цикл — for (int32 AnimPlayerIndex = 0; AnimPlayerIndex < LastAnimPlayerIndex; ++AnimPlayerIndex)
664     Вызывает check(!AnimPlayers[AnimPlayerIndex].HasValidPoseContext())
668 Если (LastAnimPlayerIndex > 0 && AnimPlayers[LastAnimPlayerIndex].HasValidPoseContext())
670   Вызывает AnimPlayers[LastAnimPlayerIndex].MovePoseContextTo(AnimPlayers[LastAnimPlayerIndex - 1])
674 Вызывает AnimPlayers.SetNum(LastAnimPlayerIndex)
```

<a id="sym-34432"></a>

## FAnimNode_BlendStack_Standalone::Evaluate_AnyThread

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 677 · function

```
void FAnimNode_BlendStack_Standalone::Evaluate_AnyThread(FPoseContext & Output)
```

AST с фрагментами · строки 677–803

```
679 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Evaluate_AnyThread)
680 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_BlendStack_Evaluate_AnyThread)
682 Вызывает Super::Evaluate_AnyThread(Output)
684 Объявляет — bool bDisableBlendStack = false;
685 Ветка препроцессора — #if ENABLE_ANIM_DEBUG
686   Записывает в bDisableBlendStack значение !UE::BlendStack::GVarAnimBlendStackEnable
688   Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(AnimationChannel))
691     Вызывает TRACE_ANIM_NODE_VALUE(Output, TEXT("Asset"), GetAnimAsset())
693     Цикл — for (int32 i = 0; i < AnimPlayers.Num(); ++i)
695       Если (!AnimPlayers[i].IsPostponed())
697         Объявляет — FString IndexString = FString("[" + FString::FromInt(i) + FString("]"));
698         Объявляет — FString Asset = FString("Asset") + IndexString;
699         Объявляет — FString ElapsedTime = FString("ElapsedTime") + IndexString;
700         Объявляет — FString CurrentBlendInTime = FString("CurrentBlendInTime") + IndexString;
701         Объявляет — FString TotalBlendInTime = FString("TotalBlendInTime") + IndexString;
702         Объявляет — FString TimeToActivation = FString("TimeToActivation") + IndexString;
703         Объявляет — FString Mirror = FString("Mirror") + IndexString;
705         Объявляет — const FBlendStackAnimPlayer& AnimPlayer = AnimPlayers[i];
706         Вызывает TRACE_ANIM_NODE_VALUE(Output, *Asset, AnimPlayer.GetAnimationAsset())
707         Вызывает TRACE_ANIM_NODE_VALUE(Output, *ElapsedTime, AnimPlayer.GetAccumulatedTime())
708         Вызывает TRACE_ANIM_NODE_VALUE(Output, *CurrentBlendInTime, AnimPlayer.GetCurrentBlendInTime())
709         Вызывает TRACE_ANIM_NODE_VALUE(Output, *TotalBlendInTime, AnimPlayer.GetTotalBlendInTime())
710         Вызывает TRACE_ANIM_NODE_VALUE(Output, *TimeToActivation, AnimPlayer.GetTimeToActivation())
717 Объявляет — const int32 BlendStackSize = AnimPlayers.Num();
718 Если (BlendStackSize <= 0)
720   Вызывает Output.ResetToRefPose()
722 Иначе
722   Если (BlendStackSize == 1 || bDisableBlendStack)
724     Если (!EvaluateSample(Output, 0))
726       Вызывает Output.ResetToRefPose()
729   Иначе
732     Если (!EvaluateSample(Output, BlendStackSize - 1))
734       Вызывает UE_LOGF(LogBlendStack, Error, "FAnimNode_BlendStack_Standalone::Evaluate_AnyThread couldn't evaluate its last sample. Defaulting to RefPose")
735       Вызывает Output.ResetToRefPose()
738     Объявляет — FPoseContext EvaluationPoseContext(Output);
740     Объявляет — const FBoneContainer& BoneContainer = Output.Pose.GetBoneContainer();
741     Объявляет — const int32 NumCompactPoseBones = BoneContainer.GetCompactPoseNumBones();
743     Объявляет — auto EvaluateAndBlendPlayerByIndex = [this, &EvaluationPoseContext, &Output, &BoneContainer, NumCompactPoseBones](int32 PlayerIndex) { FAnimationPoseData OutputAnimationPoseData(Output); FAnimationPoseData EvaluationAnimationPoseData(EvaluationPoseContext); // Evaluate into EvaluationPoseContext and then blend it with the Output (initialized with the last AnimPlayer evaluation) if (EvaluateSample(EvaluationPoseContext, PlayerIndex)) { const int32 BlendInWeightsNum = AnimPlayers[PlayerIndex].GetBlendInWeightsNum(); if (BlendInWeightsNum > 0) { TArrayView<float> EvaluationAnimationPoseDataWeights((float*)FMemory_Alloca(NumCompactPoseBones * sizeof(float)), NumCompactPoseBones); GetBlendInWeightsCompactPose(AnimPlayers[PlayerIndex], AnimPlayers[PlayerIndex].TotalBlendInTimePerBone, EvaluationAnimationPoseDataWeights, BoneContainer); BlendWithPosePerBone(OutputAnimationPoseData, EvaluationAnimationPoseData, EvaluationAnimationPoseDataWeights); } else { const float OutputAnimationPoseDataWeight = 1.f - AnimPlayers[PlayerIndex].GetBlendInWeight(); BlendWithPose(OutputAnimationPoseData, EvaluationAnimationPoseData, OutputAnimationPoseDataWeight); } } };
768     Объявляет — int32 PlayerIndex = BlendStackSize - 2;
770     Цикл — for (; PlayerIndex >= MaxActiveBlends; --PlayerIndex)
772       Вызывает EvaluateAndBlendPlayerByIndex(PlayerIndex)
775       Вызывает PopLastAnimPlayer()
779     Если (PlayerIndex == (MaxActiveBlends - 1))
781       Вызывает check(AnimPlayers.Num() == MaxActiveBlends + 1)
783       Если (bStoreBlendedPose)
786         Вызывает AnimPlayers.Last().StorePoseContext(Output)
788       Ветка препроцессора — #if !NO_LOGGING
790         Объявляет — else if (AnimPlayers.Last().GetBlendInPercentage() < (1.f - MaxBlendInTimeToOverrideAnimation))
792         Вызывает UE_LOGF(LogBlendStack, Warning, "FAnimNode_BlendStack_Standalone::Evaluate_AnyThread dropping animplayer with blend in at %.2f", AnimPlayers.Last().GetBlendInPercentage())
798     Цикл — for (; PlayerIndex >= 0; --PlayerIndex)
800       Вызывает EvaluateAndBlendPlayerByIndex(PlayerIndex)
```

<a id="sym-34433"></a>

## FAnimNode_BlendStack_Standalone::Evaluate_AnyThread::__anon043423a20202

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 744 · function

```
FAnimNode_BlendStack_Standalone::Evaluate_AnyThread::__anon043423a20202(int32 PlayerIndex)
```

Лямбда AST · строки 744–764

```
743 Захват лямбды — [this, &EvaluationPoseContext, &Output, &BoneContainer, NumCompactPoseBones]
745 Объявляет — FAnimationPoseData OutputAnimationPoseData(Output);
746 Объявляет — FAnimationPoseData EvaluationAnimationPoseData(EvaluationPoseContext);
749 Если (EvaluateSample(EvaluationPoseContext, PlayerIndex))
751   Объявляет — const int32 BlendInWeightsNum = AnimPlayers[PlayerIndex].GetBlendInWeightsNum();
752   Если (BlendInWeightsNum > 0)
754     Объявляет — TArrayView<float> EvaluationAnimationPoseDataWeights((float*)FMemory_Alloca(NumCompactPoseBones * sizeof(float)), NumCompactPoseBones);
755     Вызывает GetBlendInWeightsCompactPose(AnimPlayers[PlayerIndex], AnimPlayers[PlayerIndex].TotalBlendInTimePerBone, EvaluationAnimationPoseDataWeights, BoneContainer)
756     Вызывает BlendWithPosePerBone(OutputAnimationPoseData, EvaluationAnimationPoseData, EvaluationAnimationPoseDataWeights)
758   Иначе
760     Объявляет — const float OutputAnimationPoseDataWeight = 1.f - AnimPlayers[PlayerIndex].GetBlendInWeight();
761     Вызывает BlendWithPose(OutputAnimationPoseData, EvaluationAnimationPoseData, OutputAnimationPoseDataWeight)
```

<a id="sym-34434"></a>

## FAnimNode_BlendStack_Standalone::Initialize_AnyThread

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 805 · function

```
void FAnimNode_BlendStack_Standalone::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

AST · строки 805–825

```
807 Вызывает Super::Initialize_AnyThread(Context)
809 Если (bShouldFilterNotifies)
811   Записывает в NotifiesFiredLastTick значение MakeShared<TArray<FName>>()
812   Записывает в NotifyRecencyMap значение MakeShared<TMap<FName, float>>()
815 Вызывает Reset()
817 Если (PerSampleGraphPoseLinks.IsEmpty() == false)
819   Вызывает SampleGraphExecutionHelpers.SetNum(PerSampleGraphPoseLinks.Num())
820   Перебор — for (UE::BlendStack::FBlendStack_SampleGraphExecutionHelper& ExecutionHelper : SampleGraphExecutionHelpers)
822     Вызывает ExecutionHelper.CacheBoneCounter.Reset()
```

<a id="sym-34435"></a>

## FAnimNode_BlendStack_Standalone::CacheBones_AnyThread

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 827 · function

```
void FAnimNode_BlendStack_Standalone::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

AST · строки 827–837

```
829 Объявляет — const int32 BlendStackSize = AnimPlayers.Num();
830 Цикл — for (int32 AnimPlayerIndex = 0; AnimPlayerIndex < BlendStackSize; ++AnimPlayerIndex)
835   Вызывает CacheBonesForSample(Context, AnimPlayerIndex)
```

<a id="sym-34436"></a>

## FAnimNode_BlendStack_Standalone::UpdateAssetPlayer

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 839 · function

```
void FAnimNode_BlendStack_Standalone::UpdateAssetPlayer(const FAnimationUpdateContext & Context)
```

AST · строки 839–919

```
841 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_BlendStack_UpdateAssetPlayer)
843 Вызывает Super::UpdateAssetPlayer(Context)
845 Если (bShouldFilterNotifies)
847   Если (const UWorld* World = Context.GetAnimInstanceObject()->GetWorld())
849     Объявляет — const double CurrentGameTime = World->GetTimeSeconds();
852     Перебор — for (const FName & NotifyName : *NotifiesFiredLastTick)
854       Записывает в NotifyRecencyMap->FindOrAdd(NotifyName) значение CurrentGameTime + NotifyRecencyTimeOut
856     Вызывает NotifiesFiredLastTick->Reset()
859     Цикл — for (auto It = NotifyRecencyMap->CreateIterator(); It; ++It)
861       Если (CurrentGameTime >= It->Value)
863         Вызывает It.RemoveCurrent()
869 Объявляет — UE::Anim::TOptionalScopedGraphMessage<UE::Anim::FBlendStackAnimEventsFilterScope> BlendStackInfoScope(bShouldFilterNotifies, Context, NotifiesFiredLastTick, NotifyRecencyMap);
874 Объявляет — float CurrentWeightMultiplier = 1.f;
875 Объявляет — const int32 BlendStackSize = AnimPlayers.Num();
876 Объявляет — int32 AnimPlayerIndex = 0;
877 Объявляет — bool bLocalIsContextActive = true;
878 Цикл с условием — while (AnimPlayerIndex < BlendStackSize)
880   Объявляет — FBlendStackAnimPlayer& AnimPlayer = AnimPlayers[AnimPlayerIndex];
881   Объявляет — const bool bIsLastAnimPlayers = AnimPlayerIndex == BlendStackSize - 1;
882   Объявляет — const float BlendInPercentage = bIsLastAnimPlayers ? 1.f : AnimPlayer.GetBlendInWeight();
883   Объявляет — const float AnimPlayerBlendWeight = CurrentWeightMultiplier * BlendInPercentage;
885   Объявляет — FAnimationUpdateContext AnimPlayerContext = Context.FractionalWeight(AnimPlayerBlendWeight);
888   Ветка препроцессора — #if ENABLE_ANIM_DEBUG || ENABLE_VISUAL_LOG
889     Объявляет — UE::Anim::TScopedGraphMessage<UE::Anim::FAnimBlendDebugScope> BlendDebugMessage(Context, Context, AnimPlayerIndex, BlendStackSize, AnimPlayer.GetDebugColor());
893   Объявляет — const bool bIsPlayerContextActive = bLocalIsContextActive && Context.IsActive() && !AnimPlayer.IsPostponed();
894   Записывает в AnimPlayer.bIsActive значение bIsPlayerContextActive
895   Вызывает UpdateSample(bIsPlayerContextActive ? AnimPlayerContext : AnimPlayerContext.AsInactive(), AnimPlayerIndex)
898   Обновляет bLocalIsContextActive операцией &= с !bIsPlayerContextActive
900   Обновляет CurrentWeightMultiplier операцией *= с (1.f - BlendInPercentage)
902   Операция — ++AnimPlayerIndex
904   Если (CurrentWeightMultiplier < UE_KINDA_SMALL_NUMBER)
906     Выходит из ближайшего цикла или switch — break;
914 Объявляет — const int32 WantedAnimPlayersNum = FMath::Max(1, AnimPlayerIndex);
915 Цикл с условием — while (AnimPlayers.Num() > WantedAnimPlayersNum)
917   Вызывает PopLastAnimPlayer()
```

<a id="sym-34437"></a>

## FAnimNode_BlendStack_Standalone::IsSampleGraphAvailableForPlayer

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 921 · function

```
bool FAnimNode_BlendStack_Standalone::IsSampleGraphAvailableForPlayer(const int32 PlayerIndex)
```

AST · строки 921–930

```
927 Возвращает !PerSampleGraphPoseLinks.IsEmpty() && AnimPlayers[PlayerIndex].GetPoseLinkIndex() != INDEX_NONE && !AnimPlayers[PlayerIndex].HasValidPoseContext()
```

<a id="sym-34438"></a>

## FAnimNode_BlendStack_Standalone::EvaluateSample

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 932 · function

```
bool FAnimNode_BlendStack_Standalone::EvaluateSample(FPoseContext & Output,const int32 PlayerIndex)
```

AST · строки 932–955

```
934 Объявляет — FBlendStackAnimPlayer& SamplePlayer = AnimPlayers[PlayerIndex];
936 Если (SamplePlayer.IsPostponed())
938   Возвращает false
942 Объявляет — const bool bIsSampleGraphAvailable = IsSampleGraphAvailableForPlayer(PlayerIndex);
943 Если (!bIsSampleGraphAvailable)
946   Вызывает SamplePlayer.Evaluate_AnyThread(Output)
947   Возвращает true
950 Объявляет — const int32 SampleIndex = SamplePlayer.GetPoseLinkIndex();
951 Объявляет — UE::BlendStack::FBlendStack_SampleGraphExecutionHelper& PoseLink = SampleGraphExecutionHelpers[SampleIndex];
952 Вызывает PoseLink.EvaluatePlayer(Output, SamplePlayer, PerSampleGraphPoseLinks[SampleIndex])
954 Возвращает true
```

<a id="sym-34439"></a>

## UE::BlendStack::FBlendStack_SampleGraphExecutionHelper::EvaluatePlayer

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 957 · function

```
void UE::BlendStack::FBlendStack_SampleGraphExecutionHelper::EvaluatePlayer(FPoseContext & Output,FBlendStackAnimPlayer & SamplePlayer,FPoseLink & SamplePoseLink)
```

Границы Ctags · строки 957–965

```
959 Вызывает SetInputPosePlayer(SamplePlayer)
962 Вызывает ConditionalCacheBones(Output, SamplePoseLink)
964 Вызывает SamplePoseLink.Evaluate(Output)
```

<a id="sym-34440"></a>

## UE::BlendStack::FBlendStack_SampleGraphExecutionHelper::ConditionalCacheBones

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 967 · function

```
void UE::BlendStack::FBlendStack_SampleGraphExecutionHelper::ConditionalCacheBones(const FAnimationBaseContext & Context,FPoseLink & SamplePoseLink)
```

Границы Ctags · строки 967–978

```
970 Если (!CacheBoneCounter.IsSynchronized_All(Context.AnimInstanceProxy->GetCachedBonesCounter()))
973   Вызывает CacheBoneCounter.SynchronizeWith(Context.AnimInstanceProxy->GetCachedBonesCounter())
975   Объявляет — FAnimationCacheBonesContext CacheBoneContext(Context.AnimInstanceProxy);
976   Вызывает SamplePoseLink.CacheBones(CacheBoneContext)
```

<a id="sym-34441"></a>

## FAnimNode_BlendStack_Standalone::UpdateSample

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 980 · function

```
void FAnimNode_BlendStack_Standalone::UpdateSample(const FAnimationUpdateContext & Context,const int32 PlayerIndex)
```

AST · строки 980–1004

```
982 Объявляет — FBlendStackAnimPlayer& SamplePlayer = AnimPlayers[PlayerIndex];
985 Вызывает SamplePlayer.UpdateWithDeltaTime(Context.GetDeltaTime(), PlayerIndex, PlayerDepthBlendInTimeMultiplier)
987 Если (!SamplePlayer.IsPostponed())
989   Объявляет — const bool bHasSampleGraph = IsSampleGraphAvailableForPlayer(PlayerIndex);
990   Если (bHasSampleGraph)
992     Объявляет — const int32 SampleIndex = SamplePlayer.GetPoseLinkIndex();
993     Объявляет — UE::BlendStack::FBlendStack_SampleGraphExecutionHelper& ExecutionHelper = SampleGraphExecutionHelpers[SampleIndex];
994     Вызывает ExecutionHelper.SetInputPosePlayer(SamplePlayer)
996     Вызывает PerSampleGraphPoseLinks[SampleIndex].Update(Context)
998   Иначе
1001     Вызывает SamplePlayer.Update_AnyThread(Context)
```

<a id="sym-34442"></a>

## FAnimNode_BlendStack_Standalone::CacheBonesForSample

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 1006 · function

```
void FAnimNode_BlendStack_Standalone::CacheBonesForSample(const FAnimationCacheBonesContext & Context,const int32 PlayerIndex)
```

AST · строки 1006–1016

```
1008 Объявляет — FBlendStackAnimPlayer& SamplePlayer = AnimPlayers[PlayerIndex];
1009 Объявляет — const bool bHasSampleGraph = IsSampleGraphAvailableForPlayer(PlayerIndex);
1010 Если (bHasSampleGraph)
1012   Объявляет — const int32 SampleIndex = SamplePlayer.GetPoseLinkIndex();
1013   Объявляет — UE::BlendStack::FBlendStack_SampleGraphExecutionHelper& ExecutionHelper = SampleGraphExecutionHelpers[SampleIndex];
1014   Вызывает ExecutionHelper.ConditionalCacheBones(Context, PerSampleGraphPoseLinks[SampleIndex])
```

<a id="sym-34443"></a>

## FAnimNode_BlendStack_Standalone::InitializeSample

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 1018 · function

```
void FAnimNode_BlendStack_Standalone::InitializeSample(const FAnimationInitializeContext & Context,FBlendStackAnimPlayer & SamplePlayer)
```

AST · строки 1018–1029

```
1020 Если (SamplePlayer.GetPoseLinkIndex() != INDEX_NONE)
1022   Объявляет — const int32 SampleIndex = SamplePlayer.GetPoseLinkIndex();
1023   Объявляет — FPoseLink& PoseLink = PerSampleGraphPoseLinks[SampleIndex];
1024   Объявляет — UE::BlendStack::FBlendStack_SampleGraphExecutionHelper& ExecutionHelper = SampleGraphExecutionHelpers[SampleIndex];
1025   Вызывает ExecutionHelper.SetInputPosePlayer(SamplePlayer)
1026   Вызывает PoseLink.Initialize(Context)
1027   Вызывает ExecutionHelper.ConditionalCacheBones(Context, PoseLink)
```

<a id="sym-34444"></a>

## FAnimNode_BlendStack_Standalone::GetCurrentAssetLength

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 1031 · function

```
float FAnimNode_BlendStack_Standalone::GetCurrentAssetLength() const
```

AST · строки 1031–1034

```
1033 Возвращает AnimPlayers.IsEmpty() ? 0.0f : AnimPlayers[0].GetCurrentAssetLength()
```

<a id="sym-34445"></a>

## FAnimNode_BlendStack_Standalone::GetCurrentAssetTime

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 1036 · function

```
float FAnimNode_BlendStack_Standalone::GetCurrentAssetTime() const
```

AST · строки 1036–1039

```
1038 Возвращает AnimPlayers.IsEmpty() ? 0.0f : AnimPlayers[0].GetCurrentAssetTime()
```

<a id="sym-34446"></a>

## FAnimNode_BlendStack_Standalone::GetAnimAsset

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 1041 · function

```
UAnimationAsset * FAnimNode_BlendStack_Standalone::GetAnimAsset() const
```

AST · строки 1041–1044

```
1043 Возвращает AnimPlayers.IsEmpty() ? nullptr : AnimPlayers[0].GetAnimationAsset()
```

<a id="sym-34447"></a>

## FAnimNode_BlendStack_Standalone::GetAccumulatedTime

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 1046 · function

```
float FAnimNode_BlendStack_Standalone::GetAccumulatedTime() const
```

AST · строки 1046–1049

```
1048 Возвращает AnimPlayers.IsEmpty() ? 0.f : AnimPlayers[0].GetAccumulatedTime()
```

<a id="sym-34448"></a>

## FAnimNode_BlendStack_Standalone::GetMirror

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 1051 · function

```
bool FAnimNode_BlendStack_Standalone::GetMirror() const
```

AST · строки 1051–1054

```
1053 Возвращает AnimPlayers.IsEmpty() ? false : AnimPlayers[0].GetMirror()
```

<a id="sym-34449"></a>

## FAnimNode_BlendStack_Standalone::GetBlendParameters

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 1056 · function

```
FVector FAnimNode_BlendStack_Standalone::GetBlendParameters() const
```

AST · строки 1056–1059

```
1058 Возвращает AnimPlayers.IsEmpty() ? FVector::ZeroVector : AnimPlayers[0].GetBlendParameters()
```

<a id="sym-34450"></a>

## RequestInertialBlend

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 1061 · function

```
void RequestInertialBlend(const FAnimationUpdateContext & Context,float BlendTime,const UBlendProfile * BlendProfile,EAlphaBlendOption BlendOption,FName InertialBlendNodeTag)
```

AST · строки 1061–1093

```
1063 Ветка препроцессора — #if ENABLE_ANIM_DEBUG
1064   Если (!UE::BlendStack::GVarAnimBlendStackEnable)
1066     Завершает вызов без значения
1070 Если (BlendTime > 0.0f)
1072   Объявляет — UE::Anim::IInertializationRequester* InertializationRequester = Context.GetMessage<UE::Anim::IInertializationRequester>();
1073   Если (InertializationRequester)
1075     Объявляет — FInertializationRequest Request;
1076     Записывает в Request.Duration значение BlendTime
1077     Записывает в Request.BlendProfile значение BlendProfile
1078     Записывает в Request.bUseBlendMode значение true
1079     Записывает в Request.BlendMode значение BlendOption
1080     Записывает в Request.Tag значение InertialBlendNodeTag
1081     Ветка препроцессора — #if ANIM_TRACE_ENABLED
1082       Записывает в Request.NodeId значение Context.GetCurrentNodeId()
1083       Записывает в Request.AnimInstance значение Context.AnimInstanceProxy->GetAnimInstanceObject()
1086     Вызывает InertializationRequester->RequestInertialization(Request)
1088   Иначе
1090     Вызывает FAnimNode_Inertialization::LogRequestError(Context, Context.GetCurrentNodeId())
```

<a id="sym-34451"></a>

## FAnimNode_BlendStack_Standalone::StitchTo

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 1095 · function

```
bool FAnimNode_BlendStack_Standalone::StitchTo(const FAnimationUpdateContext & Context,UAnimationAsset * AnimationAsset,float AccumulatedTime,bool bLoop,bool bMirrored,UMirrorDataTable * MirrorDataTable,float BlendTime,const UBlendProfile * BlendProfile,EAlphaBlendOption BlendOption,bool bUseInertialBlend,FName InertialBlendNodeTag,const FVector & BlendParameters,float PlayRate,float ActivationDelay)
```

AST · строки 1095–1161

```
1099 Объявляет — using namespace UE::Anim;
1101 Если (!StitchDatabase)
1103   Возвращает false
1106 Если (MaxActiveBlends <= 0)
1108   Вызывает UE_LOGF(LogBlendStack, Error, "FAnimNode_BlendStack_Standalone::BlendTo cannot use StitchDatabase '%ls', since MaxActiveBlends should be at least 1. Defaulting to regular blend", *GetNameSafe(StitchDatabase))
1109   Возвращает false
1112 Объявляет — IPoseSearchProvider* PoseSearchProvider = IPoseSearchProvider::Get();
1113 Если (!PoseSearchProvider)
1115   Вызывает UE_LOGF(LogBlendStack, Error, "FAnimNode_BlendStack_Standalone::BlendTo cannot use StitchDatabase '%ls', because of missing IPoseSearchProvider (is PoseSearch plugin enabled?). Defaulting to regular blend", *GetNameSafe(StitchDatabase))
1116   Возвращает false
1121 Объявляет — const UObject* AssetToSearch = StitchDatabase.Get();
1123 Объявляет — IPoseSearchProvider::FSearchPlayingAsset PlayingAsset;
1124 Записывает в PlayingAsset.Asset значение GetAnimAsset()
1125 Записывает в PlayingAsset.AccumulatedTime значение GetAccumulatedTime()
1126 Записывает в PlayingAsset.bMirrored значение GetMirror()
1127 Записывает в PlayingAsset.BlendParameters значение GetBlendParameters()
1129 Объявляет — IPoseSearchProvider::FSearchFutureAsset FutureAsset;
1130 Записывает в FutureAsset.Asset значение AnimationAsset
1131 Записывает в FutureAsset.AccumulatedTime значение AccumulatedTime + BlendTime
1132 Записывает в FutureAsset.IntervalTime значение BlendTime
1134 Объявляет — const IPoseSearchProvider::FSearchResult SearchResult = PoseSearchProvider->Search(Context, MakeArrayView(&AssetToSearch, 1), PlayingAsset, FutureAsset);
1135 Объявляет — UAnimationAsset* StitchAnimationAsset = Cast<UAnimationAsset>(SearchResult.SelectedAsset);
1136 Если (!StitchAnimationAsset)
1138   Вызывает UE_LOGF(LogBlendStack, Error, "FAnimNode_BlendStack_Standalone::BlendTo cannot use StitchDatabase '%ls', because of missing IPoseSearchProvider::Search couldn't select a StitchAnimationAsset. Defaulting to regular blend", *GetNameSafe(StitchDatabase))
1139   Возвращает false
1142 Если (SearchResult.Dissimilarity > StitchBlendMaxCost)
1144   Вызывает UE_LOGF(LogBlendStack, Display, "FAnimNode_BlendStack_Standalone::BlendTo StitchDatabase '%ls' search cost is %f, above StitchBlendMaxCost %f. Defaulting to regular blend", *GetNameSafe(StitchDatabase), SearchResult.Dissimilarity, StitchBlendMaxCost)
1145   Возвращает false
1149 Вызывает InternalBlendTo(Context, StitchAnimationAsset, SearchResult.TimeOffsetSeconds, false, SearchResult.bMirrored, MirrorDataTable, StitchBlendTime, BlendProfile, BlendOption, bUseInertialBlend, InertialBlendNodeTag, BlendParameters, SearchResult.WantedPlayRate, ActivationDelay, NAME_None, EAnimGroupRole::CanBeLeader, EAnimSyncMethod::DoNotSync, false, NAME_None, EAnimGroupRole::CanBeLeader, EAnimSyncMethod::DoNotSync)
1156 Вызывает InternalBlendTo(Context, AnimationAsset, AccumulatedTime + BlendTime - StitchBlendTime, bLoop, bMirrored, MirrorDataTable, StitchBlendTime, BlendProfile, BlendOption, bUseInertialBlend, InertialBlendNodeTag, BlendParameters, PlayRate, BlendTime - StitchBlendTime + ActivationDelay, NAME_None, EAnimGroupRole::CanBeLeader, EAnimSyncMethod::DoNotSync, false, NAME_None, EAnimGroupRole::CanBeLeader, EAnimSyncMethod::DoNotSync)
1160 Возвращает true
```

<a id="sym-34452"></a>

## FAnimNode_BlendStack_Standalone::BlendTo

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 1163 · function

```
void FAnimNode_BlendStack_Standalone::BlendTo(const FAnimationUpdateContext & Context,UAnimationAsset * AnimationAsset,float AccumulatedTime,bool bLoop,bool bMirrored,UMirrorDataTable * MirrorDataTable,float BlendTime,const UBlendProfile * BlendProfile,EAlphaBlendOption BlendOption,bool bUseInertialBlend,FName InertialBlendNodeTag,const FVector & BlendParameters,float PlayRate,float ActivationDelay,FName GroupName,EAnimGroupRole::Type GroupRole,EAnimSyncMethod GroupMethod,bool bOverridePositionWhenJoiningSyncGroupAsLeader,FName PrevGroupName,EAnimGroupRole::Type PrevGroupRole,EAnimSyncMethod PrevMethod)
```

AST · строки 1163–1175

```
1168 Если (!StitchTo(Context, AnimationAsset, AccumulatedTime, bLoop, bMirrored, MirrorDataTable, BlendTime, BlendProfile, BlendOption, bUseInertialBlend, InertialBlendNodeTag, BlendParameters, PlayRate, ActivationDelay))
1171   Вызывает InternalBlendTo(Context, AnimationAsset, AccumulatedTime, bLoop, bMirrored, MirrorDataTable, BlendTime, BlendProfile, BlendOption, bUseInertialBlend, InertialBlendNodeTag, BlendParameters, PlayRate, ActivationDelay, GroupName, GroupRole, GroupMethod, bOverridePositionWhenJoiningSyncGroupAsLeader, PrevGroupName, PrevGroupRole, PrevMethod)
```

<a id="sym-34453"></a>

## FAnimNode_BlendStack_Standalone::InternalBlendTo

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 1177 · function

```
void FAnimNode_BlendStack_Standalone::InternalBlendTo(const FAnimationUpdateContext & Context,UAnimationAsset * AnimationAsset,float AccumulatedTime,bool bLoop,bool bMirrored,UMirrorDataTable * MirrorDataTable,float BlendTime,const UBlendProfile * BlendProfile,EAlphaBlendOption BlendOption,bool bUseInertialBlend,FName InertialBlendNodeTag,const FVector & BlendParameters,float PlayRate,float ActivationDelay,FName GroupName,EAnimGroupRole::Type GroupRole,EAnimSyncMethod GroupMethod,bool bOverridePositionWhenJoiningSyncGroupAsLeader,FName PrevGroupName,EAnimGroupRole::Type PrevGroupRole,EAnimSyncMethod PrevGroupMethod)
```

AST с фрагментами · строки 1177–1312

```
1182 Объявляет — const bool bBlendStackIsEmpty = AnimPlayers.IsEmpty();
1185 Если (bBlendStackIsEmpty)
1187   Записывает в BlendTime значение 0.0f
1189 Ветка препроцессора — #if WITH_EDITOR
1190   Операция — else { // returns AnimationAsset EAdditiveAnimationType. AAT_MAX if AnimationAsset is a UBlendSpace with inconsistent EAdditiveAnimationType auto GetAdditiveAnimType = [](UAnimationAsset* AnimationAsset) -> EAdditiveAnimationType { EAdditiveAnimationType AdditiveAnimationType = AAT_None; if (const UAnimSequenceBase* AnimSequenceBase = Cast<UAnimSequenceBase>(AnimationAsset)) { AdditiveAnimationType = AnimSequenceBase->GetAdditiveAnimType(); } else if (const UBlendSpace* BlendSpace = Cast<UBlendSpace>(AnimationAsset)) { AdditiveAnimationType = AAT_MAX; for (const FBlendSample& BlendSample : BlendSpace->GetBlendSamples()) { if (AdditiveAnimationType == AAT_MAX) { AdditiveAnimationType = BlendSample.Animation->GetAdditiveAnimType(); } else if (AdditiveAnimationType != BlendSample.Animation->GetAdditiveAnimType()) { AdditiveAnimationType = AAT_MAX; break; } } } return AdditiveAnimationType; }
1220   Объявляет — const EAdditiveAnimationType OldAdditiveAnimationType = GetAdditiveAnimType(AnimPlayers[0].GetAnimationAsset());
1221   Объявляет — const EAdditiveAnimationType NewAdditiveAnimationType = GetAdditiveAnimType(AnimationAsset);
1222   Если (NewAdditiveAnimationType != OldAdditiveAnimationType)
1224     Вызывает UE_LOGF(LogBlendStack, Error, "FAnimNode_BlendStack_Standalone::InternalBlendTo AdditiveAnimType mismatch between input animation '%ls' and currently playing animation '%ls'", *GetNameSafe(AnimationAsset), *GetNameSafe(AnimPlayers[0].GetAnimationAsset()))
1226   Фрагмент с неоднозначным синтаксисом — }
1229 Если (bUseInertialBlend)
1231   Вызывает RequestInertialBlend(Context, BlendTime, BlendProfile, BlendOption, InertialBlendNodeTag)
1232   Записывает в BlendTime значение 0.0f
1235 Объявляет — int32 NewSamplePoseLinkIndex = CurrentSamplePoseLink;
1236 Если (!bBlendStackIsEmpty && AnimPlayers[0].IsPostponed())
1242 Иначе
1242   Если (!bBlendStackIsEmpty && AnimPlayers[0].GetBlendInPercentage() < 1.f && AnimPlayers[0].GetCurrentBlendInTime() < MaxBlendInTimeToOverrideAnimation)
1246     Вызывает UE_LOGF(LogBlendStack, Verbose, "FAnimNode_BlendStack_Standalone::InternalBlendTo '%ls' replaced by '%ls' because blend time in is less than MaxBlendInTimeToOverrideAnimation (%.2f / %.2f)", *AnimPlayers[0].GetAnimationName(), *GetNameSafe(AnimationAsset), AnimPlayers[0].GetCurrentBlendInTime(), MaxBlendInTimeToOverrideAnimation)
1248   Иначе
1248     Если (AnimPlayers.Num() <= MaxActiveBlends + 2)
1250       Ветка препроцессора — #if !NO_LOGGING
1251         Если (!bBlendStackIsEmpty)
1253           Объявляет — const float SecondsFromEnd = AnimPlayers[0].GetSecondsFromEnd();
1254           Если (SecondsFromEnd < BlendTime)
1256             Вызывает UE_LOGF(LogBlendStack, Verbose, "FAnimNode_BlendStack_Standalone::InternalBlendTo remaining playback time for '%ls' is only %f sec, while the requested blend time is %f sec. This will result in a poor quality blend, since the currently playing asset will end and freeze its pose, curves, and attributes before the new animation is fully relevant", *AnimPlayers[0].GetAnimationName(), SecondsFromEnd, BlendTime)
1261       Вызывает AnimPlayers.Insert(FBlendStackAnimPlayer(), 0)
1263       Записывает в NewSamplePoseLinkIndex значение GetNextPoseLinkIndex()
1265     Иначе
1267       Ветка препроцессора — #if !NO_LOGGING
1268         Если (AnimPlayers.Num() > 1)
1270           Объявляет — const float SecondsFromEnd = AnimPlayers[1].GetSecondsFromEnd();
1271           Если (SecondsFromEnd < BlendTime)
1273             Вызывает UE_LOGF(LogBlendStack, Verbose, "FAnimNode_BlendStack_Standalone::InternalBlendTo remaining playback time for '%ls' is only %f sec, while the requested blend time is %f sec. This will result in a poor quality blend, since the currently playing asset will end and freeze its pose, curves, and attributes before the new animation is fully relevant", *AnimPlayers[0].GetAnimationName(), SecondsFromEnd, BlendTime)
1279       Вызывает UE_LOGF(LogBlendStack, Warning, "FAnimNode_BlendStack_Standalone::InternalBlendTo multiple BlendTo requests during the same frame: only the last request will be put on this BlendStack")
1282 Если (AnimPlayers.Num() > 1)
1284   Объявляет — FBlendStackAnimPlayer& PrevMainAnimPlayer = AnimPlayers[1];
1285   Если (FAnimNode_AssetPlayerBase* PrevAssetPlayerNode = PrevMainAnimPlayer.GetAssetPlayerNode())
1287     Вызывает PrevAssetPlayerNode->SetGroupMethod(PrevGroupMethod)
1288     Вызывает PrevAssetPlayerNode->SetGroupRole(PrevGroupRole)
1289     Вызывает PrevAssetPlayerNode->SetGroupName(PrevGroupName)
1293   Цикл — for (int32 i = 2; i < AnimPlayers.Num(); ++i)
1295     Объявляет — FBlendStackAnimPlayer& AnimPlayer = AnimPlayers[i];
1296     Если (FAnimNode_AssetPlayerBase* AssetPlayerNode = AnimPlayer.GetAssetPlayerNode())
1298       Вызывает AssetPlayerNode->SetGroupMethod(EAnimSyncMethod::DoNotSync)
1299       Вызывает AssetPlayerNode->SetGroupRole(EAnimGroupRole::CanBeLeader)
1300       Вызывает AssetPlayerNode->SetGroupName(NAME_None)
1305 Объявляет — FBlendStackAnimPlayer& MainAnimPlayer = AnimPlayers[0];
1307 Объявляет — FAnimationInitializeContext InitContext(Context.AnimInstanceProxy, Context.SharedContext);
1308 Вызывает MainAnimPlayer.Initialize(InitContext, AnimationAsset, AccumulatedTime, bLoop, bMirrored, MirrorDataTable, BlendTime, BlendProfile, BlendOption, BlendParameters, PlayRate, ActivationDelay, NewSamplePoseLinkIndex, GroupName, GroupRole, GroupMethod, bOverridePositionWhenJoiningSyncGroupAsLeader)
1309 Вызывает InitializeSample(InitContext, MainAnimPlayer)
1311 Записывает в LastBlendToFrameCounter значение GFrameCounter
```

<a id="sym-34454"></a>

## FAnimNode_BlendStack_Standalone::InternalBlendTo::__anon043423a20302

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 1194 · function

```
EAdditiveAnimationType FAnimNode_BlendStack_Standalone::InternalBlendTo::__anon043423a20302(UAnimationAsset* AnimationAsset)
```

Лямбда AST · строки 1194–1218

```
1193 Захват лямбды — []
1195 Объявляет — EAdditiveAnimationType AdditiveAnimationType = AAT_None;
1196 Если (const UAnimSequenceBase* AnimSequenceBase = Cast<UAnimSequenceBase>(AnimationAsset))
1198   Записывает в AdditiveAnimationType значение AnimSequenceBase->GetAdditiveAnimType()
1200 Иначе
1200   Если (const UBlendSpace* BlendSpace = Cast<UBlendSpace>(AnimationAsset))
1202     Записывает в AdditiveAnimationType значение AAT_MAX
1203     Перебор — for (const FBlendSample& BlendSample : BlendSpace->GetBlendSamples())
1205       Если (AdditiveAnimationType == AAT_MAX)
1207         Записывает в AdditiveAnimationType значение BlendSample.Animation->GetAdditiveAnimType()
1209       Иначе
1209         Если (AdditiveAnimationType != BlendSample.Animation->GetAdditiveAnimType())
1211           Записывает в AdditiveAnimationType значение AAT_MAX
1212           Выходит из ближайшего цикла или switch — break;
1217 Возвращает AdditiveAnimationType
```

<a id="sym-34455"></a>

## FAnimNode_BlendStack_Standalone::Reset

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 1314 · function

```
void FAnimNode_BlendStack_Standalone::Reset()
```

AST · строки 1314–1327

```
1316 Записывает в LastBlendToFrameCounter значение GFrameCounter
1319 Вызывает AnimPlayers.Reserve(MaxActiveBlends + 2)
1320 Вызывает AnimPlayers.Reset()
1322 Если (bShouldFilterNotifies)
1324   Вызывает NotifiesFiredLastTick->Reset()
1325   Вызывает NotifyRecencyMap->Reset()
```

<a id="sym-34456"></a>

## FAnimNode_BlendStack_Standalone::GetNextPoseLinkIndex

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 1329 · function

```
int32 FAnimNode_BlendStack_Standalone::GetNextPoseLinkIndex()
```

AST · строки 1329–1341

```
1331 Если (PerSampleGraphPoseLinks.IsEmpty())
1333   Возвращает INDEX_NONE
1336 Объявляет — const int32 NumPoseLinks = PerSampleGraphPoseLinks.Num();
1337 Операция — ++CurrentSamplePoseLink
1338 Если (CurrentSamplePoseLink == NumPoseLinks)
1338   Записывает в CurrentSamplePoseLink значение 0
1340 Возвращает CurrentSamplePoseLink
```

<a id="sym-34457"></a>

## FAnimNode_BlendStack_Standalone::AnyNewBlendToThisFrame

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 1343 · function

```
bool FAnimNode_BlendStack_Standalone::AnyNewBlendToThisFrame() const
```

Результат определяет оператор == для левого операнда LastBlendToFrameCounter и правого операнда GFrameCounter.

AST · строки 1343–1346

```
1345 Возвращает LastBlendToFrameCounter == GFrameCounter
```

<a id="sym-34458"></a>

## FAnimNode_BlendStack_Standalone::UpdatePlayRate

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 1348 · function

```
void FAnimNode_BlendStack_Standalone::UpdatePlayRate(float PlayRate)
```

AST · строки 1348–1354

```
1350 Если (!AnimPlayers.IsEmpty())
1352   Вызывает AnimPlayers[0].UpdatePlayRate(PlayRate)
```

<a id="sym-34459"></a>

## FAnimNode_BlendStack_Standalone::GatherDebugData

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 1356 · function

```
void FAnimNode_BlendStack_Standalone::GatherDebugData(FNodeDebugData & DebugData)
```

AST · строки 1356–1374

```
1358 Ветка препроцессора — #if ENABLE_ANIM_DEBUG
1359   Вызывает DebugData.AddDebugItem(FString::Printf(TEXT("%s"), *DebugData.GetNodeName(this)))
1360   Цикл — for (int32 i = 0; i < AnimPlayers.Num(); ++i)
1362     Объявляет — const FBlendStackAnimPlayer& AnimPlayer = AnimPlayers[i];
1363     Вызывает DebugData.AddDebugItem(FString::Printf(TEXT("%d) t:%.2f/%.2f a:%.2f m:%d %s"), i, AnimPlayer.GetCurrentBlendInTime(), AnimPlayer.GetTotalBlendInTime(), AnimPlayer.GetTimeToActivation(), AnimPlayer.GetMirror() ? 1 : 0, *AnimPlayer.GetAnimationName()))
1370 Перебор — for (FBlendStackAnimPlayer& AnimPlayer : AnimPlayers)
1372   Вызывает AnimPlayer.GetMirrorNode().GatherDebugData(DebugData)
```

<a id="sym-34460"></a>

## FAnimNode_BlendStack_Standalone::BlendWithPosePerBone

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 1378 · function

```
void FAnimNode_BlendStack_Standalone::BlendWithPosePerBone(FAnimationPoseData & InOutPoseData,const FAnimationPoseData & OtherPoseData,TConstArrayView<float> OtherPoseWeights)
```

AST · строки 1378–1416

```
1380 Объявляет — using namespace UE::Anim;
1381 Объявляет — using namespace UE::BlendStack;
1383 Объявляет — FCompactPose& InOutPose = InOutPoseData.GetPose();
1384 Объявляет — FBlendedCurve& InOutCurve = InOutPoseData.GetCurve();
1385 Объявляет — FStackAttributeContainer& InOutAttributes = InOutPoseData.GetAttributes();
1387 Объявляет — const FCompactPose& OtherPose = OtherPoseData.GetPose();
1389 Перебор — for (FCompactPoseBoneIndex BoneIndex : InOutPose.ForEachBoneIndex())
1391   Объявляет — const float OtherPoseBoneWeight = OtherPoseWeights[BoneIndex.GetInt()];
1392   Если (FAnimationRuntime::IsFullWeight(OtherPoseBoneWeight))
1394     Записывает в InOutPose[BoneIndex] значение OtherPose[BoneIndex]
1396   Иначе
1396     Если (FAnimationRuntime::HasWeight(OtherPoseBoneWeight))
1398       Объявляет — const ScalarRegister VInOutPoseBoneWeight(1.f - OtherPoseBoneWeight);
1399       Объявляет — const ScalarRegister VOtherPoseBoneWeight(OtherPoseBoneWeight);
1401       Обновляет InOutPose[BoneIndex] операцией *= с VInOutPoseBoneWeight
1402       Вызывает InOutPose[BoneIndex].AccumulateWithShortestRotation(OtherPose[BoneIndex], VOtherPoseBoneWeight)
1408 Вызывает InOutPose.NormalizeRotations()
1410 Вызывает FBlendedCurveUtils::LerpToPerBoneEx(InOutCurve, OtherPoseData.GetCurve(), InOutPoseData.GetPose().GetBoneContainer(), OtherPoseWeights)
1413 Объявляет — FStackAttributeContainer CustomAttributes;
1414 Вызывает Attributes::BlendAttributesPerBone(InOutAttributes, OtherPoseData.GetAttributes(), OtherPoseWeights, CustomAttributes)
1415 Записывает в InOutAttributes значение CustomAttributes
```

<a id="sym-34461"></a>

## FAnimNode_BlendStack_Standalone::BlendWithPose

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 1420 · function

```
void FAnimNode_BlendStack_Standalone::BlendWithPose(FAnimationPoseData & InOutPoseData,const FAnimationPoseData & OtherPoseData,const float InOutPoseWeight)
```

AST · строки 1420–1452

```
1422 Объявляет — using namespace UE::Anim;
1423 Объявляет — using namespace UE::BlendStack;
1425 Объявляет — FCompactPose& InOutPose = InOutPoseData.GetPose();
1426 Объявляет — FBlendedCurve& InOutCurve = InOutPoseData.GetCurve();
1427 Объявляет — FStackAttributeContainer& InOutAttributes = InOutPoseData.GetAttributes();
1429 Объявляет — const FCompactPose& OtherPose = OtherPoseData.GetPose();
1431 Объявляет — const float OtherPoseWeight = 1.f - InOutPoseWeight;
1434 Объявляет — const ScalarRegister VInOutPoseWeight(InOutPoseWeight);
1435 Объявляет — const ScalarRegister VOtherPoseWeight(OtherPoseWeight);
1437 Перебор — for (FCompactPoseBoneIndex BoneIndex : InOutPose.ForEachBoneIndex())
1439   Обновляет InOutPose[BoneIndex] операцией *= с VInOutPoseWeight
1440   Вызывает InOutPose[BoneIndex].AccumulateWithShortestRotation(OtherPose[BoneIndex], VOtherPoseWeight)
1444 Вызывает InOutPose.NormalizeRotations()
1446 Вызывает FBlendedCurveUtils::LerpToEx(InOutCurve, OtherPoseData.GetCurve(), OtherPoseWeight)
1449 Объявляет — FStackAttributeContainer CustomAttributes;
1450 Вызывает Attributes::BlendAttributes({ InOutAttributes, OtherPoseData.GetAttributes() }, { InOutPoseWeight, OtherPoseWeight }, { 0, 1 }, CustomAttributes)
1451 Записывает в InOutAttributes значение CustomAttributes
```

<a id="sym-34462"></a>

## FAnimNode_BlendStack::NeedsReset

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 1457 · function

```
bool FAnimNode_BlendStack::NeedsReset(const FAnimationUpdateContext & Context) const
```

AST · строки 1457–1464

```
1459 Объявляет — const bool bNeedsReset = bResetOnBecomingRelevant && UpdateCounter.HasEverBeenUpdated() && !UpdateCounter.WasSynchronizedCounter(Context.AnimInstanceProxy->GetUpdateCounter());
1463 Возвращает bNeedsReset
```

<a id="sym-34463"></a>

## FAnimNode_BlendStack::ConditionalBlendTo

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 1466 · function

```
bool FAnimNode_BlendStack::ConditionalBlendTo(const FAnimationUpdateContext & Context)
```

AST · строки 1466–1513

```
1468 Объявляет — bool bExecuteBlendTo = false;
1469 Если (AnimationAsset == nullptr && !bForceBlendNextUpdate)
1471   Записывает в bExecuteBlendTo значение false
1473 Иначе
1473   Если (AnimPlayers.IsEmpty())
1475     Записывает в bExecuteBlendTo значение true
1477   Иначе
1479     Объявляет — const FBlendStackAnimPlayer& MainAnimPlayer = AnimPlayers[0];
1480     Объявляет — const UAnimationAsset* PlayingAnimationAsset = MainAnimPlayer.GetAnimationAsset();
1482     Если (bForceBlendNextUpdate)
1484       Записывает в bForceBlendNextUpdate значение false
1485       Записывает в bExecuteBlendTo значение true
1487     Иначе
1487       Если (AnimationAsset != PlayingAnimationAsset)
1489         Записывает в bExecuteBlendTo значение true
1491       Иначе
1491         Если (bMirrored != MainAnimPlayer.GetMirror())
1493           Записывает в bExecuteBlendTo значение true
1495         Иначе
1495           Если ((BlendParameters - MainAnimPlayer.GetBlendParameters()).SizeSquared() > FMath::Square(BlendParametersDeltaThreshold))
1497             Записывает в bExecuteBlendTo значение true
1499           Иначе
1499             Если (MaxAnimationDeltaTime >= 0.f && FMath::Abs(AnimationTime - MainAnimPlayer.GetAccumulatedTime()) > MaxAnimationDeltaTime)
1501               Записывает в bExecuteBlendTo значение true
1505 Если (bExecuteBlendTo)
1507   Вызывает BlendTo(Context, AnimationAsset, AnimationTime, bLoop, bMirrored, MirrorDataTable.Get(), BlendTime, BlendProfile, BlendOption, bUseInertialBlend, InertialBlendNodeTag, BlendParameters, WantedPlayRate, ActivationDelayTime, GetGroupName(), GetGroupRole(), GetGroupMethod())
1512 Возвращает bExecuteBlendTo
```

<a id="sym-34464"></a>

## FAnimNode_BlendStack::Reset

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 1515 · function

```
void FAnimNode_BlendStack::Reset()
```

AST · строки 1515–1519

```
1517 Вызывает Super::Reset()
1518 Записывает в bForceBlendNextUpdate значение false
```

<a id="sym-34465"></a>

## FAnimNode_BlendStack::UpdateAssetPlayer

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 1521 · function

```
void FAnimNode_BlendStack::UpdateAssetPlayer(const FAnimationUpdateContext & Context)
```

AST · строки 1521–1554

```
1523 Если (NeedsReset(Context))
1525   Вызывает Reset()
1528 Вызывает UpdateCounter.SynchronizeWith(Context.AnimInstanceProxy->GetUpdateCounter())
1530 Вызывает GetEvaluateGraphExposedInputs().Execute(Context)
1532 Объявляет — const bool bExecuteBlendTo = ConditionalBlendTo(Context);
1533 Объявляет — const bool bDidBlendToRequestAnInertialBlend = bExecuteBlendTo && bUseInertialBlend;
1534 Объявляет — UE::Anim::TOptionalScopedGraphMessage<UE::Anim::FAnimInertializationSyncScope> InertializationSync(bDidBlendToRequestAnInertialBlend, Context);
1536 Вызывает UpdatePlayRate(WantedPlayRate)
1537 Вызывает UpdateBlendspaceParameters(BlendspaceUpdateMode, BlendParameters)
1539 Если (bForceBlendTo && !AnyNewBlendToThisFrame())
1541   Вызывает check(!AnimPlayers.IsEmpty())
1542   Объявляет — const FBlendStackAnimPlayer& MainAnimPlayer = AnimPlayers[0];
1545   Вызывает InternalBlendTo(Context, MainAnimPlayer.GetAnimationAsset(), MainAnimPlayer.GetAccumulatedTime(), MainAnimPlayer.IsLooping(), MainAnimPlayer.GetMirror(), MainAnimPlayer.GetMirrorDataTable(), BlendTime, MainAnimPlayer.GetBlendProfile(), MainAnimPlayer.GetBlendOption(), bUseInertialBlend, InertialBlendNodeTag, MainAnimPlayer.GetBlendParameters(), MainAnimPlayer.GetPlayRate(), 0.f, GetGroupName(), GetGroupRole(), GetGroupMethod(), GetOverridePositionWhenJoiningSyncGroupAsLeader(), GetPrevGroupName(), GetPrevGroupRole(), GetPrevGroupMethod())
1553 Вызывает Super::UpdateAssetPlayer(Context)
```

<a id="sym-34466"></a>

## FAnimNode_BlendStack::ForceBlendNextUpdate

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 1556 · function

```
void FAnimNode_BlendStack::ForceBlendNextUpdate()
```

Выполняет присваивание bForceBlendNextUpdate из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1556–1559

```
1558 Записывает в bForceBlendNextUpdate значение true
```

<a id="sym-34467"></a>

## UE::BlendStack::FBlendStack_SampleGraphExecutionHelper::SetInputPosePlayer

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 1561 · function

```
void UE::BlendStack::FBlendStack_SampleGraphExecutionHelper::SetInputPosePlayer(FBlendStackAnimPlayer & InPlayer)
```

Границы Ctags · строки 1561–1566

```
1565 Записывает в Player значение &InPlayer
```

<a id="sym-34468"></a>

## FAnimNode_BlendStack::GetGroupName

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 1568 · function

```
FName FAnimNode_BlendStack::GetGroupName() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами FName, GroupName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1568–1571

```
1570 Возвращает GET_ANIM_NODE_DATA(FName, GroupName)
```

<a id="sym-34469"></a>

## FAnimNode_BlendStack::GetGroupRole

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 1573 · function

```
EAnimGroupRole::Type FAnimNode_BlendStack::GetGroupRole() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами TEnumAsByte<EAnimGroupRole::Type>, GroupRole. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1573–1576

```
1575 Возвращает GET_ANIM_NODE_DATA(TEnumAsByte<EAnimGroupRole::Type>, GroupRole)
```

<a id="sym-34470"></a>

## FAnimNode_BlendStack::GetGroupMethod

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 1578 · function

```
EAnimSyncMethod FAnimNode_BlendStack::GetGroupMethod() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами EAnimSyncMethod, Method. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1578–1581

```
1580 Возвращает GET_ANIM_NODE_DATA(EAnimSyncMethod, Method)
```

<a id="sym-34471"></a>

## FAnimNode_BlendStack::GetPrevGroupName

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 1583 · function

```
FName FAnimNode_BlendStack::GetPrevGroupName() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами FName, PrevGroupName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1583–1586

```
1585 Возвращает GET_ANIM_NODE_DATA(FName, PrevGroupName)
```

<a id="sym-34472"></a>

## FAnimNode_BlendStack::GetPrevGroupRole

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 1588 · function

```
EAnimGroupRole::Type FAnimNode_BlendStack::GetPrevGroupRole() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами TEnumAsByte<EAnimGroupRole::Type>, PrevGroupRole. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1588–1591

```
1590 Возвращает GET_ANIM_NODE_DATA(TEnumAsByte<EAnimGroupRole::Type>, PrevGroupRole)
```

<a id="sym-34473"></a>

## FAnimNode_BlendStack::GetPrevGroupMethod

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 1593 · function

```
EAnimSyncMethod FAnimNode_BlendStack::GetPrevGroupMethod() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами EAnimSyncMethod, PrevMethod. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1593–1596

```
1595 Возвращает GET_ANIM_NODE_DATA(EAnimSyncMethod, PrevMethod)
```

<a id="sym-34474"></a>

## FAnimNode_BlendStack::GetIgnoreForRelevancyTest

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 1598 · function

```
bool FAnimNode_BlendStack::GetIgnoreForRelevancyTest() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами bool, bIgnoreForRelevancyTest. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST с фрагментами · строки 1598–1601

```
1600 Возвращает GET_ANIM_NODE_DATA(bool, bIgnoreForRelevancyTest)
```

<a id="sym-34475"></a>

## FAnimNode_BlendStack::SetGroupName

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 1603 · function

```
bool FAnimNode_BlendStack::SetGroupName(FName InGroupName)
```

AST · строки 1603–1616

```
1605 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1606   Записывает в GroupName значение InGroupName
1609 Если (FName* GroupNamePtr = GET_INSTANCE_ANIM_NODE_DATA_PTR(FName, GroupName))
1611   Записывает в *GroupNamePtr значение InGroupName
1612   Возвращает true
1615 Возвращает false
```

<a id="sym-34476"></a>

## FAnimNode_BlendStack::SetGroupRole

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 1618 · function

```
bool FAnimNode_BlendStack::SetGroupRole(EAnimGroupRole::Type InRole)
```

AST · строки 1618–1631

```
1620 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1621   Записывает в GroupRole значение InRole
1624 Если (TEnumAsByte<EAnimGroupRole::Type>* GroupRolePtr = GET_INSTANCE_ANIM_NODE_DATA_PTR(TEnumAsByte<EAnimGroupRole::Type>, GroupRole))
1626   Записывает в *GroupRolePtr значение InRole
1627   Возвращает true
1630 Возвращает false
```

<a id="sym-34477"></a>

## FAnimNode_BlendStack::SetGroupMethod

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 1633 · function

```
bool FAnimNode_BlendStack::SetGroupMethod(EAnimSyncMethod InMethod)
```

AST · строки 1633–1646

```
1635 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1636   Записывает в Method значение InMethod
1639 Если (EAnimSyncMethod* MethodPtr = GET_INSTANCE_ANIM_NODE_DATA_PTR(EAnimSyncMethod, Method))
1641   Записывает в *MethodPtr значение InMethod
1642   Возвращает true
1645 Возвращает false
```

<a id="sym-34478"></a>

## FAnimNode_BlendStack::IsLooping

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 1648 · function

```
bool FAnimNode_BlendStack::IsLooping() const
```

AST · строки 1648–1655

```
1650 Если (!AnimPlayers.IsEmpty())
1652   Возвращает AnimPlayers[0].IsLooping()
1654 Возвращает false
```

<a id="sym-34479"></a>

## FAnimNode_BlendStack::SetIgnoreForRelevancyTest

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStack.cpp, строка 1658 · function

```
bool FAnimNode_BlendStack::SetIgnoreForRelevancyTest(bool bInIgnoreForRelevancyTest)
```

AST с фрагментами · строки 1658–1671

```
1660 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1661   Записывает в bIgnoreForRelevancyTest значение bInIgnoreForRelevancyTest
1664 Если (bool* bIgnoreForRelevancyTestPtr = GET_INSTANCE_ANIM_NODE_DATA_PTR(bool, bIgnoreForRelevancyTest))
1666   Записывает в *bIgnoreForRelevancyTestPtr значение bInIgnoreForRelevancyTest
1667   Возвращает true
1670 Возвращает false
```

<a id="sym-34480"></a>

## FAnimNode_BlendStackInput::Evaluate_AnyThread

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStackInput.cpp, строка 9 · function

```
void FAnimNode_BlendStackInput::Evaluate_AnyThread(FPoseContext & Output)
```

AST · строки 9–13

```
11 Вызывает check(Player && *Player)
12 Вызывает (*Player)->Evaluate_AnyThread(Output)
```

<a id="sym-34481"></a>

## GetBlendStackNodeFromIndex

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStackInput.cpp, строка 15 · function

```
FAnimNode_BlendStack_Standalone * GetBlendStackNodeFromIndex(const FAnimationBaseContext & Context,IAnimClassInterface * AnimBlueprintClass,int32 NodeIndex)
```

AST · строки 15–22

```
17 Объявляет — const TArray<FStructProperty*>& AnimNodeProperties = AnimBlueprintClass->GetAnimNodeProperties();
18 Вызывает check(AnimNodeProperties.IsValidIndex(NodeIndex))
20 Объявляет — FStructProperty* LinkedProperty = AnimNodeProperties[NodeIndex];
21 Возвращает LinkedProperty->ContainerPtrToValuePtr<FAnimNode_BlendStack_Standalone>(Context.AnimInstanceProxy->GetAnimInstanceObject())
```

<a id="sym-34482"></a>

## FAnimNode_BlendStackInput::Update_AnyThread

Plugins/Animation/BlendStack/Source/Runtime/Private/AnimNode_BlendStackInput.cpp, строка 25 · function

```
void FAnimNode_BlendStackInput::Update_AnyThread(const FAnimationUpdateContext & Context)
```

AST с фрагментами · строки 25–50

```
27 Вызывает GetEvaluateGraphExposedInputs().Execute(Context)
31 Если (Player == nullptr)
33   Объявляет — IAnimClassInterface* AnimBlueprintClass = Context.GetAnimClass();
34   Вызывает check(AnimBlueprintClass)
36   Объявляет — const int32 BlendStackNodeIndex = AnimBlueprintClass->GetAnimNodeProperties().Num() - 1 - BlendStackAllocationIndex;
37   Вызывает check(Context.AnimInstanceProxy)
38   Объявляет — FAnimNode_BlendStack_Standalone* BlendStackNode = GetBlendStackNodeFromIndex(Context, AnimBlueprintClass, BlendStackNodeIndex);
39   Записывает в Player значение &BlendStackNode->SampleGraphExecutionHelpers[SampleIndex].Player
42 Вложенное определение — check(Player && *Player)
49 Вызывает (*Player)->Update_AnyThread(Context)
```

<a id="sym-34483"></a>

## UE::Anim::FBlendStackAnimEventsFilterContext::FBlendStackAnimEventsFilterContext

Plugins/Animation/BlendStack/Source/Runtime/Private/BlendStackAnimEventsFilterScope.cpp, строка 9 · function

```
UE::Anim::FBlendStackAnimEventsFilterContext::FBlendStackAnimEventsFilterContext(const TSharedRef<TArray<FName>> & InFiredNotifies,const TSharedRef<TMap<FName,float>> & InNotifyBanList)
```

AST · строки 9–12

```
10 Инициализирует — : FiredNotifies(InFiredNotifies), NotifyBanList(InNotifyBanList)
11 Пустое тело функции.
```

<a id="sym-34484"></a>

## UE::Anim::FBlendStackAnimEventsFilterContext::ShouldFilterNotify

Plugins/Animation/BlendStack/Source/Runtime/Private/BlendStackAnimEventsFilterScope.cpp, строка 14 · function

```
bool UE::Anim::FBlendStackAnimEventsFilterContext::ShouldFilterNotify(const FAnimNotifyEventReference & InNotifyEventRef) const
```

AST · строки 14–35

```
16 Объявляет — const FAnimNotifyEvent* Notify = InNotifyEventRef.GetNotify();
19 Если (!Notify || Notify->NotifyStateClass)
21   Возвращает false
24 Объявляет — const FName NotifyName = Notify->NotifyName;
25 Объявляет — const bool bWasRecentlyFired = NotifyBanList->Contains(NotifyName);
26 Объявляет — const bool bWasAlreadyFiredThisTick = FiredNotifies->Contains(NotifyName);
28 Если (!bWasAlreadyFiredThisTick && !bWasRecentlyFired)
30   Вызывает FiredNotifies->Push(NotifyName)
31   Возвращает false
34 Возвращает true
```

<a id="sym-34485"></a>

## UE::Anim::FBlendStackAnimEventsFilterScope::FBlendStackAnimEventsFilterScope

Plugins/Animation/BlendStack/Source/Runtime/Private/BlendStackAnimEventsFilterScope.cpp, строка 37 · function

```
UE::Anim::FBlendStackAnimEventsFilterScope::FBlendStackAnimEventsFilterScope(const TSharedRef<TArray<FName>> & InFiredNotifies,const TSharedRef<TMap<FName,float>> & InNotifyBanList)
```

AST · строки 37–40

```
38 Инициализирует — : FiredNotifies(InFiredNotifies), NotifyBanList(InNotifyBanList)
39 Пустое тело функции.
```

<a id="sym-34486"></a>

## UE::Anim::FBlendStackAnimEventsFilterScope::FBlendStackAnimEventsFilterScope

Plugins/Animation/BlendStack/Source/Runtime/Private/BlendStackAnimEventsFilterScope.cpp, строка 42 · function

```
UE::Anim::FBlendStackAnimEventsFilterScope::FBlendStackAnimEventsFilterScope(const TSharedPtr<TArray<FName>> & InFiredNotifies,const TSharedPtr<TMap<FName,float>> & InNotifyBanList)
```

AST · строки 42–45

```
43 Инициализирует — : FiredNotifies(InFiredNotifies.ToSharedRef()), NotifyBanList(InNotifyBanList.ToSharedRef())
44 Пустое тело функции.
```

<a id="sym-34487"></a>

## UE::Anim::FBlendStackAnimEventsFilterScope::MakeUniqueEventContextData

Plugins/Animation/BlendStack/Source/Runtime/Private/BlendStackAnimEventsFilterScope.cpp, строка 47 · function

```
TUniquePtr<const IAnimNotifyEventContextDataInterface> UE::Anim::FBlendStackAnimEventsFilterScope::MakeUniqueEventContextData() const
```

AST · строки 47–50

```
49 Возвращает MakeUnique<const FBlendStackAnimEventsFilterContext>(FiredNotifies, NotifyBanList)
```

<a id="sym-34488"></a>

## UE::Anim::FBlendStackAnimEventsFilterContext::FBlendStackAnimEventsFilterContext

Plugins/Animation/BlendStack/Source/Runtime/Private/BlendStackAnimEventsFilterScope.h, строка 15 · function

```
UE::Anim::FBlendStackAnimEventsFilterContext::FBlendStackAnimEventsFilterContext()
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-34489"></a>

## UE::Anim::FBlendStackAnimEventsFilterContext::FBlendStackAnimEventsFilterContext

Plugins/Animation/BlendStack/Source/Runtime/Private/BlendStackAnimEventsFilterScope.h, строка 16 · prototype

```
UE::Anim::FBlendStackAnimEventsFilterContext::FBlendStackAnimEventsFilterContext(const TSharedRef<TArray<FName>> & InFiredNotifies,const TSharedRef<TMap<FName,float>> & InNotifyBanList)
```

[Разбор связанной реализации](symbols-0035.md#sym-34483)

<a id="sym-34490"></a>

## UE::Anim::FBlendStackAnimEventsFilterContext::ShouldFilterNotify

Plugins/Animation/BlendStack/Source/Runtime/Private/BlendStackAnimEventsFilterScope.h, строка 18 · prototype

```
bool UE::Anim::FBlendStackAnimEventsFilterContext::ShouldFilterNotify(const FAnimNotifyEventReference & InNotifyEventRef) const
```

[Разбор связанной реализации](symbols-0035.md#sym-34484)

<a id="sym-34491"></a>

## UE::Anim::FBlendStackAnimEventsFilterScope::DECLARE_ANIMGRAPH_MESSAGE

Plugins/Animation/BlendStack/Source/Runtime/Private/BlendStackAnimEventsFilterScope.h, строка 29 · prototype

```
UE::Anim::FBlendStackAnimEventsFilterScope::DECLARE_ANIMGRAPH_MESSAGE(FBlendStackAnimEventsFilterScope)
```

[Одноимённые определения макроса](macros.md#macro-227)

<a id="sym-34492"></a>

## UE::Anim::FBlendStackAnimEventsFilterScope::FBlendStackAnimEventsFilterScope

Plugins/Animation/BlendStack/Source/Runtime/Private/BlendStackAnimEventsFilterScope.h, строка 32 · prototype

```
UE::Anim::FBlendStackAnimEventsFilterScope::FBlendStackAnimEventsFilterScope(const TSharedRef<TArray<FName>> & InFiredNotifies,const TSharedRef<TMap<FName,float>> & InNotifyBanList)
```

[Разбор связанной реализации](symbols-0035.md#sym-34485)

<a id="sym-34493"></a>

## UE::Anim::FBlendStackAnimEventsFilterScope::FBlendStackAnimEventsFilterScope

Plugins/Animation/BlendStack/Source/Runtime/Private/BlendStackAnimEventsFilterScope.h, строка 33 · prototype

```
UE::Anim::FBlendStackAnimEventsFilterScope::FBlendStackAnimEventsFilterScope(const TSharedPtr<TArray<FName>> & InFiredNotifies,const TSharedPtr<TMap<FName,float>> & InNotifyBanList)
```

[Разбор связанной реализации](symbols-0035.md#sym-34486)

<a id="sym-34494"></a>

## UE::Anim::FBlendStackAnimEventsFilterScope::MakeUniqueEventContextData

Plugins/Animation/BlendStack/Source/Runtime/Private/BlendStackAnimEventsFilterScope.h, строка 35 · prototype

```
TUniquePtr<const IAnimNotifyEventContextDataInterface> UE::Anim::FBlendStackAnimEventsFilterScope::MakeUniqueEventContextData() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34487)

<a id="sym-34495"></a>

## UBlendStackAnimNodeLibrary::ConvertToBlendStackNode

Plugins/Animation/BlendStack/Source/Runtime/Private/BlendStackAnimNodeLibrary.cpp, строка 10 · function

```
FBlendStackAnimNodeReference UBlendStackAnimNodeLibrary::ConvertToBlendStackNode(const FAnimNodeReference & Node,EAnimNodeReferenceConversionResult & Result)
```

AST · строки 10–13

```
12 Возвращает FAnimNodeReference::ConvertToType<FBlendStackAnimNodeReference>(Node, Result)
```

<a id="sym-34496"></a>

## UBlendStackAnimNodeLibrary::GetCurrentBlendStackAnimAsset

Plugins/Animation/BlendStack/Source/Runtime/Private/BlendStackAnimNodeLibrary.cpp, строка 15 · function

```
UAnimationAsset * UBlendStackAnimNodeLibrary::GetCurrentBlendStackAnimAsset(const FAnimNodeReference & Node)
```

AST · строки 15–25

```
17 Если (FAnimNode_BlendStackInput* BlendStackInput = Node.GetAnimNodePtr<FAnimNode_BlendStackInput>())
19   Если (BlendStackInput->Player && *BlendStackInput->Player )
21     Возвращает (*BlendStackInput->Player)->GetAnimationAsset()
24 Возвращает nullptr
```

<a id="sym-34497"></a>

## UBlendStackAnimNodeLibrary::GetCurrentBlendStackAnimAssetTime

Plugins/Animation/BlendStack/Source/Runtime/Private/BlendStackAnimNodeLibrary.cpp, строка 27 · function

```
float UBlendStackAnimNodeLibrary::GetCurrentBlendStackAnimAssetTime(const FAnimNodeReference & Node)
```

AST · строки 27–37

```
29 Если (FAnimNode_BlendStackInput* BlendStackInput = Node.GetAnimNodePtr<FAnimNode_BlendStackInput>())
31   Если (BlendStackInput->Player && *BlendStackInput->Player )
33     Возвращает (*BlendStackInput->Player)->GetAccumulatedTime()
36 Возвращает 0.f
```

<a id="sym-34498"></a>

## UBlendStackAnimNodeLibrary::GetCurrentBlendStackAnimIsActive

Plugins/Animation/BlendStack/Source/Runtime/Private/BlendStackAnimNodeLibrary.cpp, строка 39 · function

```
bool UBlendStackAnimNodeLibrary::GetCurrentBlendStackAnimIsActive(const FAnimNodeReference & Node)
```

AST · строки 39–49

```
41 Если (FAnimNode_BlendStackInput* BlendStackInput = Node.GetAnimNodePtr<FAnimNode_BlendStackInput>())
43   Если (BlendStackInput->Player && *BlendStackInput->Player)
45     Возвращает (*BlendStackInput->Player)->IsActive()
48 Возвращает false
```

<a id="sym-34499"></a>

## UBlendStackAnimNodeLibrary::GetCurrentBlendStackAnimAssetMirrored

Plugins/Animation/BlendStack/Source/Runtime/Private/BlendStackAnimNodeLibrary.cpp, строка 51 · function

```
bool UBlendStackAnimNodeLibrary::GetCurrentBlendStackAnimAssetMirrored(const FAnimNodeReference & Node)
```

AST · строки 51–61

```
53 Если (FAnimNode_BlendStackInput* BlendStackInput = Node.GetAnimNodePtr<FAnimNode_BlendStackInput>())
55   Если (BlendStackInput->Player && *BlendStackInput->Player)
57     Возвращает (*BlendStackInput->Player)->GetMirror()
60 Возвращает false
```

<a id="sym-34500"></a>

## UBlendStackAnimNodeLibrary::GetCurrentBlendStackAnimAssetMirrorTable

Plugins/Animation/BlendStack/Source/Runtime/Private/BlendStackAnimNodeLibrary.cpp, строка 63 · function

```
UMirrorDataTable * UBlendStackAnimNodeLibrary::GetCurrentBlendStackAnimAssetMirrorTable(const FAnimNodeReference & Node)
```

AST · строки 63–73

```
65 Если (FAnimNode_BlendStackInput* BlendStackInput = Node.GetAnimNodePtr<FAnimNode_BlendStackInput>())
67   Если (BlendStackInput->Player && *BlendStackInput->Player)
69     Возвращает (*BlendStackInput->Player)->GetMirrorNode().GetMirrorDataTable()
72 Возвращает nullptr
```

<a id="sym-34501"></a>

## UBlendStackAnimNodeLibrary::BlendTo

Plugins/Animation/BlendStack/Source/Runtime/Private/BlendStackAnimNodeLibrary.cpp, строка 75 · function

```
void UBlendStackAnimNodeLibrary::BlendTo(const FAnimUpdateContext & Context,const FBlendStackAnimNodeReference & BlendStackNode,UAnimationAsset * AnimationAsset,float AnimationTime,bool bLoop,bool bMirrored,float BlendTime,FVector BlendParameters,float WantedPlayRate,float ActivationDelay)
```

AST · строки 75–119

```
86 Если (AnimationAsset != nullptr)
88   Если (FAnimNode_BlendStack* BlendStackNodePtr = BlendStackNode.GetAnimNodePtr<FAnimNode_BlendStack>())
90     Если (const FAnimationUpdateContext* AnimationUpdateContext = Context.GetContext())
92       Вызывает BlendStackNodePtr->BlendTo( *AnimationUpdateContext, AnimationAsset, AnimationTime, bLoop, bMirrored, BlendStackNodePtr->MirrorDataTable, BlendTime, BlendStackNodePtr->BlendProfile, BlendStackNodePtr->BlendOption, BlendStackNodePtr->bUseInertialBlend, BlendStackNodePtr->InertialBlendNodeTag, BlendParameters, WantedPlayRate, ActivationDelay, BlendStackNodePtr->GetGroupName(), BlendStackNodePtr->GetGroupRole(), BlendStackNodePtr->GetGroupMethod())
109     Иначе
111       Вызывает UE_LOGF(LogBlendStack, Warning, "UBlendStackAnimNodeLibrary::BlendTo called with an invalid context.")
114   Иначе
116     Вызывает UE_LOGF(LogBlendStack, Warning, "UBlendStackAnimNodeLibrary::BlendTo called with an invalid type.")
```

<a id="sym-34502"></a>

## UBlendStackAnimNodeLibrary::BlendToWithSettings

Plugins/Animation/BlendStack/Source/Runtime/Private/BlendStackAnimNodeLibrary.cpp, строка 121 · function

```
void UBlendStackAnimNodeLibrary::BlendToWithSettings(const FAnimUpdateContext & Context,const FBlendStackAnimNodeReference & BlendStackNode,UAnimationAsset * AnimationAsset,float AnimationTime,bool bLoop,bool bMirrored,float BlendTime,UBlendProfile * BlendProfile,EAlphaBlendOption BlendOption,bool bInertialBlend,FVector BlendParameters,float WantedPlayRate,float ActivationDelay)
```

AST · строки 121–168

```
135 Если (AnimationAsset != nullptr)
137   Если (FAnimNode_BlendStack* BlendStackNodePtr = BlendStackNode.GetAnimNodePtr<FAnimNode_BlendStack>())
139     Если (const FAnimationUpdateContext* AnimationUpdateContext = Context.GetContext())
141       Вызывает BlendStackNodePtr->BlendTo( *AnimationUpdateContext, AnimationAsset, AnimationTime, bLoop, bMirrored, BlendStackNodePtr->MirrorDataTable, BlendTime, BlendProfile, BlendOption, bInertialBlend, BlendStackNodePtr->InertialBlendNodeTag, BlendParameters, WantedPlayRate, ActivationDelay, BlendStackNodePtr->GetGroupName(), BlendStackNodePtr->GetGroupRole(), BlendStackNodePtr->GetGroupMethod())
158     Иначе
160       Вызывает UE_LOGF(LogBlendStack, Warning, "UBlendStackAnimNodeLibrary::BlendToWithSettings called with an invalid context.")
163   Иначе
165     Вызывает UE_LOGF(LogBlendStack, Warning, "UBlendStackAnimNodeLibrary::BlendToWithSettings called with an invalid type.")
```

<a id="sym-34503"></a>

## UBlendStackAnimNodeLibrary::GetCurrentAsset

Plugins/Animation/BlendStack/Source/Runtime/Private/BlendStackAnimNodeLibrary.cpp, строка 170 · function

```
UAnimationAsset * UBlendStackAnimNodeLibrary::GetCurrentAsset(const FBlendStackAnimNodeReference & BlendStackNode)
```

AST · строки 170–179

```
172 Если (FAnimNode_BlendStack* BlendStackNodePtr = BlendStackNode.GetAnimNodePtr<FAnimNode_BlendStack>())
174   Возвращает BlendStackNodePtr->GetAnimAsset()
177 Вызывает UE_LOGF(LogBlendStack, Warning, "UBlendStackAnimNodeLibrary::GetCurrentAsset called with an invalid type.")
178 Возвращает nullptr
```

<a id="sym-34504"></a>

## UBlendStackAnimNodeLibrary::GetCurrentAssetTime

Plugins/Animation/BlendStack/Source/Runtime/Private/BlendStackAnimNodeLibrary.cpp, строка 181 · function

```
float UBlendStackAnimNodeLibrary::GetCurrentAssetTime(const FBlendStackAnimNodeReference & BlendStackNode)
```

AST · строки 181–190

```
183 Если (FAnimNode_BlendStack* BlendStackNodePtr = BlendStackNode.GetAnimNodePtr<FAnimNode_BlendStack>())
185   Возвращает BlendStackNodePtr->GetCurrentAssetTime()
188 Вызывает UE_LOGF(LogBlendStack, Warning, "UBlendStackAnimNodeLibrary::GetCurrentAssetTime called with an invalid type.")
189 Возвращает 0.0f
```

<a id="sym-34505"></a>

## UBlendStackAnimNodeLibrary::GetCurrentAssetTimeRemaining

Plugins/Animation/BlendStack/Source/Runtime/Private/BlendStackAnimNodeLibrary.cpp, строка 192 · function

```
float UBlendStackAnimNodeLibrary::GetCurrentAssetTimeRemaining(const FBlendStackAnimNodeReference & BlendStackNode)
```

AST · строки 192–201

```
194 Если (FAnimNode_BlendStack* BlendStackNodePtr = BlendStackNode.GetAnimNodePtr<FAnimNode_BlendStack>())
196   Возвращает BlendStackNodePtr->GetCurrentAssetLength() - BlendStackNodePtr->GetCurrentAssetTimePlayRateAdjusted()
199 Вызывает UE_LOGF(LogBlendStack, Warning, "UBlendStackAnimNodeLibrary::GetCurrentAssetTimeRemaining called with an invalid type.")
200 Возвращает 0.0f
```

<a id="sym-34506"></a>

## UBlendStackAnimNodeLibrary::IsCurrentAssetLooping

Plugins/Animation/BlendStack/Source/Runtime/Private/BlendStackAnimNodeLibrary.cpp, строка 203 · function

```
bool UBlendStackAnimNodeLibrary::IsCurrentAssetLooping(const FBlendStackAnimNodeReference & BlendStackNode)
```

AST · строки 203–212

```
205 Если (FAnimNode_BlendStack* BlendStackNodePtr = BlendStackNode.GetAnimNodePtr<FAnimNode_BlendStack>())
207   Возвращает BlendStackNodePtr->IsLooping()
210 Вызывает UE_LOGF(LogBlendStack, Warning, "UBlendStackAnimNodeLibrary::IsCurrentAssetLooping called with an invalid type.")
211 Возвращает false
```

<a id="sym-34507"></a>

## UBlendStackAnimNodeLibrary::ForceBlendNextUpdate

Plugins/Animation/BlendStack/Source/Runtime/Private/BlendStackAnimNodeLibrary.cpp, строка 214 · function

```
void UBlendStackAnimNodeLibrary::ForceBlendNextUpdate(const FBlendStackAnimNodeReference & BlendStackNode)
```

AST · строки 214–224

```
216 Если (FAnimNode_BlendStack* BlendStackNodePtr = BlendStackNode.GetAnimNodePtr<FAnimNode_BlendStack>())
218   Вызывает BlendStackNodePtr->ForceBlendNextUpdate()
220 Иначе
222   Вызывает UE_LOGF(LogBlendStack, Warning, "UBlendStackAnimNodeLibrary::ForceBlendNextUpdate called with an invalid type.")
```

<a id="sym-34508"></a>

## IMPLEMENT_MODULE

Plugins/Animation/BlendStack/Source/Runtime/Private/BlendStackDefines.cpp, строка 6 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,BlendStack)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-34509"></a>

## DEFINE_LOG_CATEGORY

Plugins/Animation/BlendStack/Source/Runtime/Private/BlendStackDefines.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(LogBlendStack)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-34510"></a>

## UBlendStackInputAnimNodeLibrary::ConvertToBlendStackInputNode

Plugins/Animation/BlendStack/Source/Runtime/Private/BlendStackInputAnimNodeLibrary.cpp, строка 9 · function

```
FBlendStackInputAnimNodeReference UBlendStackInputAnimNodeLibrary::ConvertToBlendStackInputNode(const FAnimNodeReference & Node,EAnimNodeReferenceConversionResult & Result)
```

AST · строки 9–12

```
11 Возвращает FAnimNodeReference::ConvertToType<FBlendStackInputAnimNodeReference>(Node, Result)
```

<a id="sym-34511"></a>

## UBlendStackInputAnimNodeLibrary::GetProperties

Plugins/Animation/BlendStack/Source/Runtime/Private/BlendStackInputAnimNodeLibrary.cpp, строка 14 · function

```
void UBlendStackInputAnimNodeLibrary::GetProperties(const FBlendStackInputAnimNodeReference & BlendStackInputNode,UAnimationAsset * & AnimationAsset,float & AccumulatedTime)
```

AST · строки 14–30

```
16 Записывает в AnimationAsset значение nullptr
17 Записывает в AccumulatedTime значение 0.f
19 Если (const FAnimNode_BlendStackInput* BlendStackInputNodePtr = BlendStackInputNode.GetAnimNodePtr<FAnimNode_BlendStackInput>())
21   Если (BlendStackInputNodePtr->Player)
23     Если (const FBlendStackAnimPlayer* Player = *BlendStackInputNodePtr->Player)
25       Записывает в AnimationAsset значение Player->GetAnimationAsset()
26       Записывает в AccumulatedTime значение Player->GetAccumulatedTime()
```

<a id="sym-34512"></a>

## UE::BlendStack::FBlendedCurveUtils::LerpToEx

Plugins/Animation/BlendStack/Source/Runtime/Private/BlendedCurveUtils.cpp, строка 15 · function

```
void UE::BlendStack::FBlendedCurveUtils::LerpToEx(FBlendedCurve & InOutCurve,const FBlendedCurve & OtherCurve,float Alpha)
```

AST · строки 15–34

```
17 Если (!FAnimWeight::IsRelevant(FMath::Abs(Alpha)))
20 Иначе
20   Если (!FAnimWeight::IsRelevant(FMath::Abs(Alpha - 1.0f)))
23     Вызывает InOutCurve.Override(OtherCurve)
25   Иначе
28     Вызывает UnionEx(InOutCurve, OtherCurve, [&Alpha](FBlendedCurve::ElementType& InOutThisElement, const FBlendedCurve::ElementType& InOtherElement, UE::Anim::ENamedValueUnionFlags InFlags) { InOutThisElement.Value = FMath::Lerp(InOutThisElement.Value, InOtherElement.Value, Alpha); InOutThisElement.Flags |= InOtherElement.Flags; })
```

<a id="sym-34513"></a>

## UE::BlendStack::FBlendedCurveUtils::LerpToEx::__anon722f9ce10102

Plugins/Animation/BlendStack/Source/Runtime/Private/BlendedCurveUtils.cpp, строка 29 · function

```
UE::BlendStack::FBlendedCurveUtils::LerpToEx::__anon722f9ce10102(FBlendedCurve::ElementType& InOutThisElement, const FBlendedCurve::ElementType& InOtherElement, UE::Anim::ENamedValueUnionFlags InFlags)
```

Лямбда AST · строки 29–32

```
28 Захват лямбды — [&Alpha]
30 Записывает в InOutThisElement.Value значение FMath::Lerp(InOutThisElement.Value, InOtherElement.Value, Alpha)
31 Обновляет InOutThisElement.Flags операцией |= с InOtherElement.Flags
```

<a id="sym-34514"></a>

## UE::BlendStack::FBlendedCurveUtils::LerpToPerBoneEx

Plugins/Animation/BlendStack/Source/Runtime/Private/BlendedCurveUtils.cpp, строка 37 · function

```
void UE::BlendStack::FBlendedCurveUtils::LerpToPerBoneEx(FBlendedCurve & InOutCurve,const FBlendedCurve & OtherCurve,const FBoneContainer & BoneContainer,TConstArrayView<float> OtherCurveBoneWeights)
```

AST · строки 37–77

```
41 Если (GVarUseBlendCurveFixes)
43   Объявляет — const USkeleton* Skeleton = BoneContainer.GetSkeletonAsset();
45   Вызывает UnionEx(InOutCurve, OtherCurve, [Skeleton, &BoneContainer, &OtherCurveBoneWeights](FBlendedCurve::ElementType& InOutThisElement, const FBlendedCurve::ElementType& InOtherElement, UE::Anim::ENamedValueUnionFlags InFlags) { check(InOutThisElement.Name == InOtherElement.Name); float Weight = OtherCurveBoneWeights[0]; if (const FCurveMetaData* CurveMetaData = Skeleton->GetCurveMetaData(InOutThisElement.Name)) { for (const FBoneReference& LinkedBone : CurveMetaData->LinkedBones) { const FCompactPoseBoneIndex CompactPoseIndex = LinkedBone.GetCompactPoseIndex(BoneContainer); if (CompactPoseIndex != INDEX_NONE) { Weight = OtherCurveBoneWeights[CompactPoseIndex.GetInt()]; break; } } } InOutThisElement.Value = FMath::Lerp(InOutThisElement.Value, InOtherElement.Value, Weight); InOutThisElement.Flags |= InOtherElement.Flags; })
69 Иначе
75   Вызывает InOutCurve.Combine(OtherCurve)
```

<a id="sym-34515"></a>

## UE::BlendStack::FBlendedCurveUtils::LerpToPerBoneEx::__anon722f9ce10202

Plugins/Animation/BlendStack/Source/Runtime/Private/BlendedCurveUtils.cpp, строка 47 · function

```
UE::BlendStack::FBlendedCurveUtils::LerpToPerBoneEx::__anon722f9ce10202(FBlendedCurve::ElementType& InOutThisElement, const FBlendedCurve::ElementType& InOtherElement, UE::Anim::ENamedValueUnionFlags InFlags)
```

Лямбда AST · строки 47–66

```
46 Захват лямбды — [Skeleton, &BoneContainer, &OtherCurveBoneWeights]
48 Вызывает check(InOutThisElement.Name == InOtherElement.Name)
50 Объявляет — float Weight = OtherCurveBoneWeights[0];
51 Если (const FCurveMetaData* CurveMetaData = Skeleton->GetCurveMetaData(InOutThisElement.Name))
53   Перебор — for (const FBoneReference& LinkedBone : CurveMetaData->LinkedBones)
55     Объявляет — const FCompactPoseBoneIndex CompactPoseIndex = LinkedBone.GetCompactPoseIndex(BoneContainer);
56     Если (CompactPoseIndex != INDEX_NONE)
58       Записывает в Weight значение OtherCurveBoneWeights[CompactPoseIndex.GetInt()]
59       Выходит из ближайшего цикла или switch — break;
64 Записывает в InOutThisElement.Value значение FMath::Lerp(InOutThisElement.Value, InOtherElement.Value, Weight)
65 Обновляет InOutThisElement.Flags операцией |= с InOtherElement.Flags
```

<a id="sym-34516"></a>

## UE::BlendStack::FBlendedCurveUtils::UnionEx

Plugins/Animation/BlendStack/Source/Runtime/Private/BlendedCurveUtils.h, строка 19 · function

```
void UE::BlendStack::FBlendedCurveUtils::UnionEx(FBlendedCurve & BlendedCurve0,const FBlendedCurve & BlendedCurve1,PredicateType InPredicate)
```

AST с фрагментами · строки 19–164

```
22 Объявляет — FBlendedCurveUtils& InOutValueArray0 = reinterpret_cast<FBlendedCurveUtils&>(BlendedCurve0);
23 Объявляет — const FBlendedCurveUtils& InValueArray1 = reinterpret_cast<const FBlendedCurveUtils&>(BlendedCurve1);
26 Вызывает check((void*)&InOutValueArray0 != (void*)&InValueArray1)
28 Объявляет — const int32 NumElements0 = InOutValueArray0.Num();
29 Объявляет — const int32 NumElements1 = InValueArray1.Num();
32 Объявляет — FBlendedCurve::ElementType DefaultElement;
35 Если (NumElements1 == 0)
37   Если (GVarUseBlendCurveFixes)
42     Объявляет — FBlendedCurve::ElementType* RESTRICT ElementPtr0 = InOutValueArray0.Elements.GetData();
43     Объявляет — const FBlendedCurve::ElementType* RESTRICT ElementEndPtr0 = ElementPtr0 + NumElements0;
45     Цикл с условием — while (ElementPtr0 != ElementEndPtr0)
47       Записывает в DefaultElement.Name значение ElementPtr0->Name
49       Вызывает InPredicate(*ElementPtr0, DefaultElement, UE::Anim::ENamedValueUnionFlags::ValidArg0)
51       Операция — ++ElementPtr0
56 Иначе
59   Вызывает InOutValueArray0.SortElementsIfRequired()
60   Вызывает InValueArray1.SortElementsIfRequired()
66   Объявляет — int32 ReserveSize = FMath::Max(NumElements0, NumElements1);
67   Обновляет ReserveSize операцией += с ReserveSize / 2
68   Вызывает InOutValueArray0.Reserve(ReserveSize)
71   Объявляет — FBlendedCurve::ElementType* RESTRICT ElementPtr0 = InOutValueArray0.Elements.GetData();
72   Объявляет — const FBlendedCurve::ElementType* RESTRICT ElementPtr1 = InValueArray1.Elements.GetData();
74   Объявляет — const FBlendedCurve::ElementType* RESTRICT ElementEndPtr0 = ElementPtr0 + NumElements0;
75   Объявляет — const FBlendedCurve::ElementType* RESTRICT ElementEndPtr1 = ElementPtr1 + NumElements1;
78   Объявляет — bool bIsDone = ElementPtr0 == ElementEndPtr0 || ElementPtr1 == ElementEndPtr1;
81   Цикл с условием — while (!bIsDone)
83     Если (ElementPtr0->Name == ElementPtr1->Name)
86       Вызывает InPredicate(*ElementPtr0, *ElementPtr1, UE::Anim::ENamedValueUnionFlags::BothArgsValid)
88       Операция — ++ElementPtr0
89       Операция — ++ElementPtr1
91       Записывает в bIsDone значение ElementPtr0 == ElementEndPtr0 || ElementPtr1 == ElementEndPtr1
93     Иначе
93       Если (ElementPtr0->Name.FastLess(ElementPtr1->Name))
96         Записывает в DefaultElement.Name значение ElementPtr0->Name
98         Вызывает InPredicate(*ElementPtr0, DefaultElement, UE::Anim::ENamedValueUnionFlags::ValidArg0)
100         Операция — ++ElementPtr0
102         Записывает в bIsDone значение ElementPtr0 == ElementEndPtr0
104       Иначе
107         Объявляет — const int32 ElementIndex0 = UE_PTRDIFF_TO_INT32(ElementPtr0 - InOutValueArray0.Elements.GetData());
108         Вызывает InOutValueArray0.Elements.InsertUninitialized(ElementIndex0)
111         Записывает в ElementPtr0 значение InOutValueArray0.Elements.GetData() + ElementIndex0
112         Записывает в ElementEndPtr0 значение InOutValueArray0.Elements.GetData() + InOutValueArray0.Elements.Num()
115         Операция — new(ElementPtr0) FBlendedCurve::ElementType()
116         Записывает в ElementPtr0->Name значение ElementPtr1->Name
118         Вызывает InPredicate(*ElementPtr0, *ElementPtr1, UE::Anim::ENamedValueUnionFlags::ValidArg1)
120         Операция — ++ElementPtr0
121         Операция — ++ElementPtr1
123         Записывает в bIsDone значение ElementPtr1 == ElementEndPtr1
128   Если (ElementPtr1 < ElementEndPtr1)
131     Объявляет — const int32 NumResults = InOutValueArray0.Elements.Num();
132     Объявляет — const int32 NumNewElements = (ElementEndPtr1 - ElementPtr1);
133     Вызывает InOutValueArray0.Elements.Reserve(NumResults + NumNewElements)
134     Вызывает InOutValueArray0.Elements.AddUninitialized(NumNewElements)
137     Записывает в ElementPtr0 значение InOutValueArray0.Elements.GetData() + NumResults
138     Записывает в ElementEndPtr0 значение ElementPtr0 + NumNewElements
140     Цикл — for (; ElementPtr1 < ElementEndPtr1; ++ElementPtr0, ++ElementPtr1)
143       Операция — new(ElementPtr0) FBlendedCurve::ElementType()
144       Записывает в ElementPtr0->Name значение ElementPtr1->Name
146       Вызывает InPredicate(*ElementPtr0, *ElementPtr1, UE::Anim::ENamedValueUnionFlags::ValidArg1)
151   Если (GVarUseBlendCurveFixes && ElementPtr0 < ElementEndPtr0)
153     Цикл — for (; ElementPtr0 < ElementEndPtr0; ++ElementPtr0)
155       Записывает в DefaultElement.Name значение ElementPtr0->Name
157       Вызывает InPredicate(*ElementPtr0, DefaultElement, UE::Anim::ENamedValueUnionFlags::ValidArg0)
163 Вызывает InOutValueArray0.CheckSorted()
```

<a id="sym-34517"></a>

## UE::BlendStack::FBlendedCurveUtils::LerpToEx

Plugins/Animation/BlendStack/Source/Runtime/Private/BlendedCurveUtils.h, строка 167 · prototype

```
void UE::BlendStack::FBlendedCurveUtils::LerpToEx(FBlendedCurve & InOutCurve,const FBlendedCurve & OtherCurve,float Alpha)
```

[Разбор связанной реализации](symbols-0035.md#sym-34512)

Комментарий исходника

```
function adapted from TBaseBlendedCurve::LerpTo, that uses UnionEx instead of UE::Anim::FNamedValueArrayUtils::Union
```

<a id="sym-34518"></a>

## UE::BlendStack::FBlendedCurveUtils::LerpToPerBoneEx

Plugins/Animation/BlendStack/Source/Runtime/Private/BlendedCurveUtils.h, строка 170 · prototype

```
void UE::BlendStack::FBlendedCurveUtils::LerpToPerBoneEx(FBlendedCurve & InOutCurve,const FBlendedCurve & OtherCurve,const FBoneContainer & BoneContainer,TConstArrayView<float> OtherCurveBoneWeights)
```

[Разбор связанной реализации](symbols-0035.md#sym-34514)

Комментарий исходника

```
LerpToEx with per linked bone weighting blend
```

<a id="sym-34519"></a>

## FBlendStackAnimPlayer::Initialize

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 31 · prototype

```
UE_API void FBlendStackAnimPlayer::Initialize(const FAnimationInitializeContext & Context,UAnimationAsset * AnimationAsset,float AccumulatedTime,bool bLoop,bool bMirrored,UMirrorDataTable * MirrorDataTable,float BlendTime,const UBlendProfile * InBlendProfile,EAlphaBlendOption InBlendOption,const FVector & BlendParameters,float PlayRate,float ActivationDelay,int32 InPoseLinkIdx,FName GroupName,EAnimGroupRole::Type GroupRole,EAnimSyncMethod Method,bool bOverridePositionWhenJoiningSyncGroupAsLeader)
```

[Разбор связанной реализации](symbols-0035.md#sym-34396)

<a id="sym-34520"></a>

## FBlendStackAnimPlayer::UpdatePlayRate

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 35 · prototype

```
UE_API void FBlendStackAnimPlayer::UpdatePlayRate(float PlayRate)
```

[Разбор связанной реализации](symbols-0035.md#sym-34399)

<a id="sym-34521"></a>

## FBlendStackAnimPlayer::Evaluate_AnyThread

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 36 · prototype

```
UE_API void FBlendStackAnimPlayer::Evaluate_AnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-0035.md#sym-34406)

<a id="sym-34522"></a>

## FBlendStackAnimPlayer::Update_AnyThread

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 37 · prototype

```
UE_API void FBlendStackAnimPlayer::Update_AnyThread(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0035.md#sym-34407)

<a id="sym-34523"></a>

## FBlendStackAnimPlayer::GetAccumulatedTime

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 38 · prototype

```
UE_API float FBlendStackAnimPlayer::GetAccumulatedTime() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34408)

<a id="sym-34524"></a>

## FBlendStackAnimPlayer::GetCurrentAssetTime

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 39 · prototype

```
UE_API float FBlendStackAnimPlayer::GetCurrentAssetTime() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34415)

<a id="sym-34525"></a>

## FBlendStackAnimPlayer::GetCurrentAssetLength

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 40 · prototype

```
UE_API float FBlendStackAnimPlayer::GetCurrentAssetLength() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34416)

<a id="sym-34526"></a>

## FBlendStackAnimPlayer::GetPlayRate

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 41 · prototype

```
UE_API float FBlendStackAnimPlayer::GetPlayRate() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34417)

<a id="sym-34527"></a>

## FBlendStackAnimPlayer::GetBlendInPercentage

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 43 · prototype

```
UE_API float FBlendStackAnimPlayer::GetBlendInPercentage() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34425)

<a id="sym-34528"></a>

## FBlendStackAnimPlayer::GetBlendInWeightsNum

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 45 · prototype

```
UE_API int32 FBlendStackAnimPlayer::GetBlendInWeightsNum() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34426)

<a id="sym-34529"></a>

## FBlendStackAnimPlayer::GetBlendInWeights

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 47 · prototype

```
UE_API void FBlendStackAnimPlayer::GetBlendInWeights(TArrayView<float> Weights) const
```

[Разбор связанной реализации](symbols-0035.md#sym-34428)

Комментарий исходника

```
Important: this method fills weight array indexed with the full skeleton indices, not the compact pose!
```

<a id="sym-34530"></a>

## FBlendStackAnimPlayer::GetBlendInWeight

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 48 · prototype

```
UE_API float FBlendStackAnimPlayer::GetBlendInWeight() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34427)

<a id="sym-34531"></a>

## FBlendStackAnimPlayer::GetBlendOption

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 50 · function

```
EAlphaBlendOption FBlendStackAnimPlayer::GetBlendOption() const
```

AST · строки 50–50

```
50 Возвращает BlendOption
```

<a id="sym-34532"></a>

## FBlendStackAnimPlayer::GetMirrorDataTable

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 51 · prototype

```
UMirrorDataTable * FBlendStackAnimPlayer::GetMirrorDataTable() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34414)

<a id="sym-34533"></a>

## FBlendStackAnimPlayer::GetGroupMethod

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 52 · prototype

```
EAnimSyncMethod FBlendStackAnimPlayer::GetGroupMethod() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34409)

<a id="sym-34534"></a>

## FBlendStackAnimPlayer::GetGroupName

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 53 · prototype

```
FName FBlendStackAnimPlayer::GetGroupName() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34410)

<a id="sym-34535"></a>

## FBlendStackAnimPlayer::GetGroupRole

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 54 · prototype

```
EAnimGroupRole::Type FBlendStackAnimPlayer::GetGroupRole() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34411)

<a id="sym-34536"></a>

## FBlendStackAnimPlayer::GetOverridePositionWhenJoiningSyncGroupAsLeader

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 55 · prototype

```
bool FBlendStackAnimPlayer::GetOverridePositionWhenJoiningSyncGroupAsLeader() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34412)

<a id="sym-34537"></a>

## FBlendStackAnimPlayer::GetBlendProfile

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 56 · prototype

```
const UBlendProfile * FBlendStackAnimPlayer::GetBlendProfile() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34413)

<a id="sym-34538"></a>

## FBlendStackAnimPlayer::StorePoseContext

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 58 · prototype

```
UE_API void FBlendStackAnimPlayer::StorePoseContext(const FPoseContext & PoseContext)
```

[Разбор связанной реализации](symbols-0035.md#sym-34400)

<a id="sym-34539"></a>

## FBlendStackAnimPlayer::HasValidPoseContext

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 59 · prototype

```
UE_API bool FBlendStackAnimPlayer::HasValidPoseContext() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34401)

<a id="sym-34540"></a>

## FBlendStackAnimPlayer::MovePoseContextTo

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 60 · prototype

```
UE_API void FBlendStackAnimPlayer::MovePoseContextTo(FBlendStackAnimPlayer & Other)
```

[Разбор связанной реализации](symbols-0035.md#sym-34402)

<a id="sym-34541"></a>

## FBlendStackAnimPlayer::GetTotalBlendInTime

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 62 · function

```
float FBlendStackAnimPlayer::GetTotalBlendInTime() const
```

AST · строки 62–62

```
62 Возвращает TotalBlendInTime
```

<a id="sym-34542"></a>

## FBlendStackAnimPlayer::GetCurrentBlendInTime

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 63 · function

```
float FBlendStackAnimPlayer::GetCurrentBlendInTime() const
```

AST · строки 63–63

```
63 Возвращает CurrentBlendInTime
```

<a id="sym-34543"></a>

## FBlendStackAnimPlayer::GetTimeToActivation

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 64 · function

```
float FBlendStackAnimPlayer::GetTimeToActivation() const
```

AST · строки 64–64

```
64 Возвращает TimeToActivation
```

<a id="sym-34544"></a>

## FBlendStackAnimPlayer::UpdateWithDeltaTime

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 66 · prototype

```
UE_API void FBlendStackAnimPlayer::UpdateWithDeltaTime(float DeltaTime,int32 PlayerDepth,float PlayerDepthBlendInTimeMultiplier)
```

[Разбор связанной реализации](symbols-0035.md#sym-34420)

<a id="sym-34545"></a>

## FBlendStackAnimPlayer::GetMirror

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 67 · function

```
bool FBlendStackAnimPlayer::GetMirror() const
```

Возвращает результат MirrorNode.GetMirror без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–67

```
67 Возвращает MirrorNode.GetMirror()
```

<a id="sym-34546"></a>

## FBlendStackAnimPlayer::GetBlendParameters

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 68 · prototype

```
UE_API FVector FBlendStackAnimPlayer::GetBlendParameters() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34421)

<a id="sym-34547"></a>

## FBlendStackAnimPlayer::SetBlendParameters

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 69 · prototype

```
UE_API void FBlendStackAnimPlayer::SetBlendParameters(const FVector & BlendParameters)
```

[Разбор связанной реализации](symbols-0035.md#sym-34422)

<a id="sym-34548"></a>

## FBlendStackAnimPlayer::GetAnimationName

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 70 · prototype

```
UE_API FString FBlendStackAnimPlayer::GetAnimationName() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34423)

<a id="sym-34549"></a>

## FBlendStackAnimPlayer::GetAnimationAsset

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 71 · prototype

```
UE_API UAnimationAsset * FBlendStackAnimPlayer::GetAnimationAsset() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34424)

<a id="sym-34550"></a>

## FBlendStackAnimPlayer::GetMirrorNode

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 73 · function

```
FAnimNode_Mirror_Standalone & FBlendStackAnimPlayer::GetMirrorNode()
```

Границы Ctags · строки 73–73

```
73 Возвращает MirrorNode
```

<a id="sym-34551"></a>

## FBlendStackAnimPlayer::GetPoseLinkIndex

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 74 · function

```
int32 FBlendStackAnimPlayer::GetPoseLinkIndex() const
```

AST · строки 74–74

```
74 Возвращает PoseLinkIndex
```

<a id="sym-34552"></a>

## FBlendStackAnimPlayer::RestorePoseContext

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 76 · prototype

```
UE_API void FBlendStackAnimPlayer::RestorePoseContext(FPoseContext & PoseContext) const
```

[Разбор связанной реализации](symbols-0035.md#sym-34403)

<a id="sym-34553"></a>

## FBlendStackAnimPlayer::UpdateSourceLinkNode

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 77 · prototype

```
UE_API void FBlendStackAnimPlayer::UpdateSourceLinkNode()
```

[Разбор связанной реализации](symbols-0035.md#sym-34404)

<a id="sym-34554"></a>

## FBlendStackAnimPlayer::IsLooping

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 78 · prototype

```
UE_API bool FBlendStackAnimPlayer::IsLooping() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34405)

<a id="sym-34555"></a>

## FBlendStackAnimPlayer::IsPostponed

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 79 · function

```
bool FBlendStackAnimPlayer::IsPostponed() const
```

AST · строки 79–79

```
79 Возвращает TimeToActivation > 0.f
```

<a id="sym-34556"></a>

## FBlendStackAnimPlayer::IsActive

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 83 · function

```
bool FBlendStackAnimPlayer::IsActive() const
```

AST · строки 83–83

```
83 Возвращает bIsActive
```

<a id="sym-34557"></a>

## FBlendStackAnimPlayer::GetAssetPlayerNode

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 85 · prototype

```
UE_API FAnimNode_AssetPlayerBase * FBlendStackAnimPlayer::GetAssetPlayerNode()
```

[Разбор связанной реализации](symbols-0035.md#sym-34418)

<a id="sym-34558"></a>

## FBlendStackAnimPlayer::GetSecondsFromEnd

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 87 · prototype

```
float FBlendStackAnimPlayer::GetSecondsFromEnd() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34398)

<a id="sym-34559"></a>

## FBlendStackAnimPlayer::GetDebugColor

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 90 · prototype

```
UE_API FColor FBlendStackAnimPlayer::GetDebugColor() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34419)

<a id="sym-34560"></a>

## UE::BlendStack::FBlendStack_SampleGraphExecutionHelper::SetInputPosePlayer

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 143 · prototype

```
void UE::BlendStack::FBlendStack_SampleGraphExecutionHelper::SetInputPosePlayer(FBlendStackAnimPlayer & InPlayer)
```

[Разбор связанной реализации](symbols-0035.md#sym-34467)

<a id="sym-34561"></a>

## UE::BlendStack::FBlendStack_SampleGraphExecutionHelper::EvaluatePlayer

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 144 · prototype

```
void UE::BlendStack::FBlendStack_SampleGraphExecutionHelper::EvaluatePlayer(FPoseContext & Output,FBlendStackAnimPlayer & SamplePlayer,FPoseLink & SamplePoseLink)
```

[Разбор связанной реализации](symbols-0035.md#sym-34439)

<a id="sym-34562"></a>

## UE::BlendStack::FBlendStack_SampleGraphExecutionHelper::ConditionalCacheBones

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 145 · prototype

```
void UE::BlendStack::FBlendStack_SampleGraphExecutionHelper::ConditionalCacheBones(const FAnimationBaseContext & Output,FPoseLink & SamplePoseLink)
```

[Разбор связанной реализации](symbols-0035.md#sym-34440)

<a id="sym-34563"></a>

## FAnimNode_BlendStack_Standalone::Evaluate_AnyThread

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 182 · prototype

```
UE_API void FAnimNode_BlendStack_Standalone::Evaluate_AnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-0035.md#sym-34432)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-34564"></a>

## FAnimNode_BlendStack_Standalone::Initialize_AnyThread

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 183 · prototype

```
UE_API void FAnimNode_BlendStack_Standalone::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-0035.md#sym-34434)

<a id="sym-34565"></a>

## FAnimNode_BlendStack_Standalone::CacheBones_AnyThread

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 184 · prototype

```
UE_API void FAnimNode_BlendStack_Standalone::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

[Разбор связанной реализации](symbols-0035.md#sym-34435)

<a id="sym-34566"></a>

## FAnimNode_BlendStack_Standalone::GatherDebugData

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 185 · prototype

```
UE_API void FAnimNode_BlendStack_Standalone::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-0035.md#sym-34459)

<a id="sym-34567"></a>

## FAnimNode_BlendStack_Standalone::BlendTo

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 188 · prototype

```
UE_API void FAnimNode_BlendStack_Standalone::BlendTo(const FAnimationUpdateContext & Context,UAnimationAsset * AnimationAsset,float AccumulatedTime=0.f,bool bLoop=false,bool bMirrored=false,UMirrorDataTable * MirrorDataTable=nullptr,float BlendTime=0.2f,const UBlendProfile * BlendProfile=nullptr,EAlphaBlendOption BlendOption=EAlphaBlendOption::Linear,bool bUseInertialBlend=false,FName InertialBlendNodeTag=NAME_None,const FVector & BlendParameters=FVector::Zero (),float PlayRate=1.f,float ActivationDelay=0.f,FName GroupName=NAME_None,EAnimGroupRole::Type GroupRole=EAnimGroupRole::CanBeLeader,EAnimSyncMethod Method=EAnimSyncMethod::DoNotSync,bool bOverridePositionWhenJoiningSyncGroupAsLeader=false,FName PrevGroupName=NAME_None,EAnimGroupRole::Type PrevGroupRole=EAnimGroupRole::CanBeLeader,EAnimSyncMethod PrevMethod=EAnimSyncMethod::DoNotSync)
```

[Разбор связанной реализации](symbols-0035.md#sym-34452)

<a id="sym-34568"></a>

## FAnimNode_BlendStack_Standalone::UpdatePlayRate

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 194 · prototype

```
UE_API void FAnimNode_BlendStack_Standalone::UpdatePlayRate(float PlayRate)
```

[Разбор связанной реализации](symbols-0035.md#sym-34458)

<a id="sym-34569"></a>

## FAnimNode_BlendStack_Standalone::Reset

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 195 · prototype

```
UE_API void FAnimNode_BlendStack_Standalone::Reset()
```

[Разбор связанной реализации](symbols-0035.md#sym-34455)

<a id="sym-34570"></a>

## FAnimNode_BlendStack_Standalone::GetAnimAsset

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 198 · prototype

```
UE_API UAnimationAsset * FAnimNode_BlendStack_Standalone::GetAnimAsset() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34446)

Комментарий исходника

```
FAnimNode_AssetPlayerBase interface
```

<a id="sym-34571"></a>

## FAnimNode_BlendStack_Standalone::GetAccumulatedTime

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 199 · prototype

```
UE_API float FAnimNode_BlendStack_Standalone::GetAccumulatedTime() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34447)

<a id="sym-34572"></a>

## FAnimNode_BlendStack_Standalone::UpdateAssetPlayer

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 200 · prototype

```
UE_API void FAnimNode_BlendStack_Standalone::UpdateAssetPlayer(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0035.md#sym-34436)

<a id="sym-34573"></a>

## FAnimNode_BlendStack_Standalone::GetCurrentAssetTime

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 201 · prototype

```
UE_API float FAnimNode_BlendStack_Standalone::GetCurrentAssetTime() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34445)

<a id="sym-34574"></a>

## FAnimNode_BlendStack_Standalone::GetCurrentAssetLength

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 202 · prototype

```
UE_API float FAnimNode_BlendStack_Standalone::GetCurrentAssetLength() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34444)

<a id="sym-34575"></a>

## FAnimNode_BlendStack_Standalone::GetMirror

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 205 · prototype

```
UE_API bool FAnimNode_BlendStack_Standalone::GetMirror() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34448)

<a id="sym-34576"></a>

## FAnimNode_BlendStack_Standalone::GetBlendParameters

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 206 · prototype

```
UE_API FVector FAnimNode_BlendStack_Standalone::GetBlendParameters() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34449)

<a id="sym-34577"></a>

## FAnimNode_BlendStack_Standalone::GetNextPoseLinkIndex

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 208 · prototype

```
UE_API int32 FAnimNode_BlendStack_Standalone::GetNextPoseLinkIndex()
```

[Разбор связанной реализации](symbols-0035.md#sym-34456)

<a id="sym-34578"></a>

## FAnimNode_BlendStack_Standalone::GetMaxActiveBlends

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 210 · function

```
int32 FAnimNode_BlendStack_Standalone::GetMaxActiveBlends() const
```

AST · строки 210–210

```
210 Возвращает MaxActiveBlends
```

<a id="sym-34579"></a>

## FAnimNode_BlendStack_Standalone::SetMaxActiveBlends

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 211 · function

```
void FAnimNode_BlendStack_Standalone::SetMaxActiveBlends(int32 InMaxActiveBlends)
```

Выполняет присваивание MaxActiveBlends из InMaxActiveBlends. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 211–211

```
211 Записывает в MaxActiveBlends значение InMaxActiveBlends
```

<a id="sym-34580"></a>

## FAnimNode_BlendStack_Standalone::AnyNewBlendToThisFrame

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 214 · prototype

```
UE_API bool FAnimNode_BlendStack_Standalone::AnyNewBlendToThisFrame() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34457)

Комментарий исходника

```
Experimental, this feature might be removed without warning, not for production use
```

<a id="sym-34581"></a>

## FAnimNode_BlendStack_Standalone::InternalBlendTo

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 217 · prototype

```
UE_API void FAnimNode_BlendStack_Standalone::InternalBlendTo(const FAnimationUpdateContext & Context,UAnimationAsset * AnimationAsset,float AccumulatedTime,bool bLoop,bool bMirrored,UMirrorDataTable * MirrorDataTable,float BlendTime,const UBlendProfile * BlendProfile,EAlphaBlendOption BlendOption,bool bUseInertialBlend,FName InertialBlendNodeTag,const FVector & BlendParameters,float PlayRate,float ActivationDelay,FName GroupName,EAnimGroupRole::Type GroupRole,EAnimSyncMethod GroupMethod,bool bOverridePositionWhenJoiningSyncGroupAsLeader,FName PrevGroupName,EAnimGroupRole::Type PrevGroupRole,EAnimSyncMethod PrevGroupMethod)
```

[Разбор связанной реализации](symbols-0035.md#sym-34453)

<a id="sym-34582"></a>

## FAnimNode_BlendStack_Standalone::UpdateBlendspaceParameters

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 225 · prototype

```
UE_API void FAnimNode_BlendStack_Standalone::UpdateBlendspaceParameters(const EBlendStack_BlendspaceUpdateMode UpdateMode,const FVector & BlendParameters)
```

[Разбор связанной реализации](symbols-0035.md#sym-34430)

Комментарий исходника

```
Call this to update current blendspace player xy blend parameters. By default, we only update them on initial BlendTo.
```

<a id="sym-34583"></a>

## FAnimNode_BlendStack_Standalone::BlendWithPose

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 227 · prototype

```
UE_API void FAnimNode_BlendStack_Standalone::BlendWithPose(FAnimationPoseData & InOutPoseData,const FAnimationPoseData & OtherPoseData,const float InOutPoseWeight)
```

[Разбор связанной реализации](symbols-0035.md#sym-34461)

<a id="sym-34584"></a>

## FAnimNode_BlendStack_Standalone::BlendWithPosePerBone

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 228 · prototype

```
UE_API void FAnimNode_BlendStack_Standalone::BlendWithPosePerBone(FAnimationPoseData & InOutPoseData,const FAnimationPoseData & OtherPoseData,TConstArrayView<float> OtherPoseWeights)
```

[Разбор связанной реализации](symbols-0035.md#sym-34460)

<a id="sym-34585"></a>

## FAnimNode_BlendStack_Standalone::StitchTo

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 257 · prototype

```
bool FAnimNode_BlendStack_Standalone::StitchTo(const FAnimationUpdateContext & Context,UAnimationAsset * AnimationAsset,float AccumulatedTime,bool bLoop,bool bMirrored,UMirrorDataTable * MirrorDataTable,float BlendTime,const UBlendProfile * BlendProfile,EAlphaBlendOption BlendOption,bool bUseInertialBlend,FName InertialBlendNodeTag,const FVector & BlendParameters,float PlayRate,float ActivationDelay)
```

[Разбор связанной реализации](symbols-0035.md#sym-34451)

<a id="sym-34586"></a>

## FAnimNode_BlendStack_Standalone::PopLastAnimPlayer

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 261 · prototype

```
void FAnimNode_BlendStack_Standalone::PopLastAnimPlayer()
```

[Разбор связанной реализации](symbols-0035.md#sym-34431)

<a id="sym-34587"></a>

## FAnimNode_BlendStack_Standalone::InitializeSample

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 262 · prototype

```
void FAnimNode_BlendStack_Standalone::InitializeSample(const FAnimationInitializeContext & Context,FBlendStackAnimPlayer & SamplePlayer)
```

[Разбор связанной реализации](symbols-0035.md#sym-34443)

<a id="sym-34588"></a>

## FAnimNode_BlendStack_Standalone::EvaluateSample

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 263 · prototype

```
bool FAnimNode_BlendStack_Standalone::EvaluateSample(FPoseContext & Output,const int32 PlayerIndex)
```

[Разбор связанной реализации](symbols-0035.md#sym-34438)

<a id="sym-34589"></a>

## FAnimNode_BlendStack_Standalone::UpdateSample

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 264 · prototype

```
void FAnimNode_BlendStack_Standalone::UpdateSample(const FAnimationUpdateContext & Context,const int32 PlayerIndex)
```

[Разбор связанной реализации](symbols-0035.md#sym-34441)

<a id="sym-34590"></a>

## FAnimNode_BlendStack_Standalone::CacheBonesForSample

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 265 · prototype

```
void FAnimNode_BlendStack_Standalone::CacheBonesForSample(const FAnimationCacheBonesContext & Context,const int32 PlayerIndex)
```

[Разбор связанной реализации](symbols-0035.md#sym-34442)

<a id="sym-34591"></a>

## FAnimNode_BlendStack_Standalone::IsSampleGraphAvailableForPlayer

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 266 · prototype

```
bool FAnimNode_BlendStack_Standalone::IsSampleGraphAvailableForPlayer(const int32 PlayerIndex)
```

[Разбор связанной реализации](symbols-0035.md#sym-34437)

<a id="sym-34592"></a>

## FAnimNode_BlendStack::UpdateAssetPlayer

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 383 · prototype

```
UE_API void FAnimNode_BlendStack::UpdateAssetPlayer(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0035.md#sym-34465)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-34593"></a>

## FAnimNode_BlendStack::GetGroupName

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 384 · prototype

```
UE_API FName FAnimNode_BlendStack::GetGroupName() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34468)

<a id="sym-34594"></a>

## FAnimNode_BlendStack::GetGroupRole

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 385 · prototype

```
UE_API EAnimGroupRole::Type FAnimNode_BlendStack::GetGroupRole() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34469)

<a id="sym-34595"></a>

## FAnimNode_BlendStack::GetGroupMethod

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 386 · prototype

```
UE_API EAnimSyncMethod FAnimNode_BlendStack::GetGroupMethod() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34470)

<a id="sym-34596"></a>

## FAnimNode_BlendStack::GetPrevGroupName

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 388 · prototype

```
UE_API FName FAnimNode_BlendStack::GetPrevGroupName() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34471)

<a id="sym-34597"></a>

## FAnimNode_BlendStack::GetPrevGroupRole

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 389 · prototype

```
UE_API EAnimGroupRole::Type FAnimNode_BlendStack::GetPrevGroupRole() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34472)

<a id="sym-34598"></a>

## FAnimNode_BlendStack::GetPrevGroupMethod

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 390 · prototype

```
UE_API EAnimSyncMethod FAnimNode_BlendStack::GetPrevGroupMethod() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34473)

<a id="sym-34599"></a>

## FAnimNode_BlendStack::GetIgnoreForRelevancyTest

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 392 · prototype

```
UE_API bool FAnimNode_BlendStack::GetIgnoreForRelevancyTest() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34474)

<a id="sym-34600"></a>

## FAnimNode_BlendStack::IsLooping

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 393 · prototype

```
UE_API bool FAnimNode_BlendStack::IsLooping() const
```

[Разбор связанной реализации](symbols-0035.md#sym-34478)

<a id="sym-34601"></a>

## FAnimNode_BlendStack::SetGroupName

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 394 · prototype

```
UE_API bool FAnimNode_BlendStack::SetGroupName(FName InGroupName)
```

[Разбор связанной реализации](symbols-0035.md#sym-34475)

<a id="sym-34602"></a>

## FAnimNode_BlendStack::SetGroupRole

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 395 · prototype

```
UE_API bool FAnimNode_BlendStack::SetGroupRole(EAnimGroupRole::Type InRole)
```

[Разбор связанной реализации](symbols-0035.md#sym-34476)

<a id="sym-34603"></a>

## FAnimNode_BlendStack::SetGroupMethod

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 396 · prototype

```
UE_API bool FAnimNode_BlendStack::SetGroupMethod(EAnimSyncMethod InMethod)
```

[Разбор связанной реализации](symbols-0035.md#sym-34477)

<a id="sym-34604"></a>

## FAnimNode_BlendStack::SetIgnoreForRelevancyTest

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 397 · prototype

```
UE_API bool FAnimNode_BlendStack::SetIgnoreForRelevancyTest(bool bInIgnoreForRelevancyTest)
```

[Разбор связанной реализации](symbols-0035.md#sym-34479)

<a id="sym-34605"></a>

## FAnimNode_BlendStack::ForceBlendNextUpdate

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 401 · prototype

```
UE_API void FAnimNode_BlendStack::ForceBlendNextUpdate()
```

[Разбор связанной реализации](symbols-0035.md#sym-34466)

Комментарий исходника

```
Force a blend on the next update, even if the anim sequence has not changed.
```

<a id="sym-34606"></a>

## FAnimNode_BlendStack::Reset

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 402 · prototype

```
UE_API void FAnimNode_BlendStack::Reset()
```

[Разбор связанной реализации](symbols-0035.md#sym-34464)

<a id="sym-34607"></a>

## FAnimNode_BlendStack::NeedsReset

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 405 · prototype

```
UE_API bool FAnimNode_BlendStack::NeedsReset(const FAnimationUpdateContext & Context) const
```

[Разбор связанной реализации](symbols-0035.md#sym-34462)

<a id="sym-34608"></a>

## FAnimNode_BlendStack::ConditionalBlendTo

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStack.h, строка 406 · prototype

```
UE_API bool FAnimNode_BlendStack::ConditionalBlendTo(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0035.md#sym-34463)

<a id="sym-34609"></a>

## FAnimNode_BlendStackInput::Update_AnyThread

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStackInput.h, строка 20 · prototype

```
UE_API void FAnimNode_BlendStackInput::Update_AnyThread(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0035.md#sym-34482)

<a id="sym-34610"></a>

## FAnimNode_BlendStackInput::Evaluate_AnyThread

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/AnimNode_BlendStackInput.h, строка 21 · prototype

```
UE_API void FAnimNode_BlendStackInput::Evaluate_AnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-0035.md#sym-34480)

<a id="sym-34611"></a>

## UBlendStackAnimNodeLibrary::ConvertToBlendStackNode

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/BlendStackAnimNodeLibrary.h, строка 33 · prototype

```
UE_API FBlendStackAnimNodeReference UBlendStackAnimNodeLibrary::ConvertToBlendStackNode(const FAnimNodeReference & Node,EAnimNodeReferenceConversionResult & Result)
```

[Разбор связанной реализации](symbols-0035.md#sym-34495)

Комментарий исходника

```
Get a blend stack node context from an anim node context
```

<a id="sym-34612"></a>

## UBlendStackAnimNodeLibrary::GetCurrentBlendStackAnimAsset

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/BlendStackAnimNodeLibrary.h, строка 37 · prototype

```
UE_API UAnimationAsset * UBlendStackAnimNodeLibrary::GetCurrentBlendStackAnimAsset(const FAnimNodeReference & Node)
```

[Разбор связанной реализации](symbols-0035.md#sym-34496)

Комментарий исходника

```
Get the current AnimationAsset that is playing from a Blend Stack Input node
```

<a id="sym-34613"></a>

## UBlendStackAnimNodeLibrary::GetCurrentBlendStackAnimAssetTime

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/BlendStackAnimNodeLibrary.h, строка 41 · prototype

```
UE_API float UBlendStackAnimNodeLibrary::GetCurrentBlendStackAnimAssetTime(const FAnimNodeReference & Node)
```

[Разбор связанной реализации](symbols-0035.md#sym-34497)

Комментарий исходника

```
Get the current elapsed time of the animation that is playing from a Blend Stack Input node
```

<a id="sym-34614"></a>

## UBlendStackAnimNodeLibrary::GetCurrentBlendStackAnimIsActive

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/BlendStackAnimNodeLibrary.h, строка 45 · prototype

```
UE_API bool UBlendStackAnimNodeLibrary::GetCurrentBlendStackAnimIsActive(const FAnimNodeReference & Node)
```

[Разбор связанной реализации](symbols-0035.md#sym-34498)

Комментарий исходника

```
Get if current anim is active
```

<a id="sym-34615"></a>

## UBlendStackAnimNodeLibrary::GetCurrentBlendStackAnimAssetMirrored

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/BlendStackAnimNodeLibrary.h, строка 49 · prototype

```
UE_API bool UBlendStackAnimNodeLibrary::GetCurrentBlendStackAnimAssetMirrored(const FAnimNodeReference & Node)
```

[Разбор связанной реализации](symbols-0035.md#sym-34499)

Комментарий исходника

```
Get if we are currently mirrored from a Blend Stack Input node
```

<a id="sym-34616"></a>

## UBlendStackAnimNodeLibrary::GetCurrentBlendStackAnimAssetMirrorTable

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/BlendStackAnimNodeLibrary.h, строка 53 · prototype

```
UE_API UMirrorDataTable * UBlendStackAnimNodeLibrary::GetCurrentBlendStackAnimAssetMirrorTable(const FAnimNodeReference & Node)
```

[Разбор связанной реализации](symbols-0035.md#sym-34500)

Комментарий исходника

```
Get current AssetMirrorTable from a Blend Stack Input node
```

<a id="sym-34617"></a>

## UBlendStackAnimNodeLibrary::ConvertToBlendStackNodePure

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/BlendStackAnimNodeLibrary.h, строка 57 · function

```
void UBlendStackAnimNodeLibrary::ConvertToBlendStackNodePure(const FAnimNodeReference & Node,FBlendStackAnimNodeReference & BlendStackNode,bool & Result)
```

AST · строки 57–62

```
59 Объявляет — EAnimNodeReferenceConversionResult ConversionResult;
60 Записывает в BlendStackNode значение ConvertToBlendStackNode(Node, ConversionResult)
61 Записывает в Result значение (ConversionResult == EAnimNodeReferenceConversionResult::Succeeded)
```

<a id="sym-34618"></a>

## UBlendStackAnimNodeLibrary::ForceBlendNextUpdate

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/BlendStackAnimNodeLibrary.h, строка 65 · prototype

```
UE_API void UBlendStackAnimNodeLibrary::ForceBlendNextUpdate(const FBlendStackAnimNodeReference & BlendStackNode)
```

[Разбор связанной реализации](symbols-0035.md#sym-34507)

<a id="sym-34619"></a>

## UBlendStackAnimNodeLibrary::BlendTo

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/BlendStackAnimNodeLibrary.h, строка 68 · prototype

```
UE_API void UBlendStackAnimNodeLibrary::BlendTo(const FAnimUpdateContext & Context,const FBlendStackAnimNodeReference & BlendStackNode,UAnimationAsset * AnimationAsset=nullptr,float AnimationTime=0.f,bool bLoop=false,bool bMirrored=false,float BlendTime=0.2f,FVector BlendParameters=FVector::ZeroVector,float WantedPlayRate=1.f,float ActivationDelay=0.f)
```

[Разбор связанной реализации](symbols-0035.md#sym-34501)

<a id="sym-34620"></a>

## UBlendStackAnimNodeLibrary::BlendToWithSettings

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/BlendStackAnimNodeLibrary.h, строка 81 · prototype

```
UE_API void UBlendStackAnimNodeLibrary::BlendToWithSettings(const FAnimUpdateContext & Context,const FBlendStackAnimNodeReference & BlendStackNode,UAnimationAsset * AnimationAsset=nullptr,float AnimationTime=0.f,bool bLoop=false,bool bMirrored=false,float BlendTime=0.2f,UBlendProfile * BlendProfile=nullptr,EAlphaBlendOption BlendOption=EAlphaBlendOption::HermiteCubic,bool bInertialBlend=false,FVector BlendParameters=FVector::ZeroVector,float WantedPlayRate=1.f,float ActivationDelay=0.f)
```

[Разбор связанной реализации](symbols-0035.md#sym-34502)

Комментарий исходника

```
Note: Experimental and subject to change!
```

<a id="sym-34621"></a>

## UBlendStackAnimNodeLibrary::GetCurrentAsset

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/BlendStackAnimNodeLibrary.h, строка 96 · prototype

```
UE_API UAnimationAsset * UBlendStackAnimNodeLibrary::GetCurrentAsset(const FBlendStackAnimNodeReference & BlendStackNode)
```

[Разбор связанной реализации](symbols-0035.md#sym-34503)

<a id="sym-34622"></a>

## UBlendStackAnimNodeLibrary::GetCurrentAssetTime

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/BlendStackAnimNodeLibrary.h, строка 99 · prototype

```
UE_API float UBlendStackAnimNodeLibrary::GetCurrentAssetTime(const FBlendStackAnimNodeReference & BlendStackNode)
```

[Разбор связанной реализации](symbols-0035.md#sym-34504)

<a id="sym-34623"></a>

## UBlendStackAnimNodeLibrary::GetCurrentAssetTimeRemaining

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/BlendStackAnimNodeLibrary.h, строка 102 · prototype

```
UE_API float UBlendStackAnimNodeLibrary::GetCurrentAssetTimeRemaining(const FBlendStackAnimNodeReference & BlendStackNode)
```

[Разбор связанной реализации](symbols-0035.md#sym-34505)

<a id="sym-34624"></a>

## UBlendStackAnimNodeLibrary::IsCurrentAssetLooping

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/BlendStackAnimNodeLibrary.h, строка 105 · prototype

```
UE_API bool UBlendStackAnimNodeLibrary::IsCurrentAssetLooping(const FBlendStackAnimNodeReference & BlendStackNode)
```

[Разбор связанной реализации](symbols-0035.md#sym-34506)

<a id="sym-34625"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/BlendStackDefines.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogBlendStack,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-34626"></a>

## UBlendStackInputAnimNodeLibrary::ConvertToBlendStackInputNode

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/BlendStackInputAnimNodeLibrary.h, строка 31 · prototype

```
UE_API FBlendStackInputAnimNodeReference UBlendStackInputAnimNodeLibrary::ConvertToBlendStackInputNode(const FAnimNodeReference & Node,EAnimNodeReferenceConversionResult & Result)
```

[Разбор связанной реализации](symbols-0035.md#sym-34510)

Комментарий исходника

```
Get a blend stack input node context from an anim node context
```

<a id="sym-34627"></a>

## UBlendStackInputAnimNodeLibrary::ConvertToBlendStackInputNodePure

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/BlendStackInputAnimNodeLibrary.h, строка 35 · function

```
void UBlendStackInputAnimNodeLibrary::ConvertToBlendStackInputNodePure(const FAnimNodeReference & Node,FBlendStackInputAnimNodeReference & BlendStackInputNode,bool & Result)
```

AST · строки 35–40

```
37 Объявляет — EAnimNodeReferenceConversionResult ConversionResult;
38 Записывает в BlendStackInputNode значение ConvertToBlendStackInputNode(Node, ConversionResult)
39 Записывает в Result значение (ConversionResult == EAnimNodeReferenceConversionResult::Succeeded)
```

<a id="sym-34628"></a>

## UBlendStackInputAnimNodeLibrary::GetProperties

Plugins/Animation/BlendStack/Source/Runtime/Public/BlendStack/BlendStackInputAnimNodeLibrary.h, строка 43 · prototype

```
UE_API void UBlendStackInputAnimNodeLibrary::GetProperties(const FBlendStackInputAnimNodeReference & BlendStackInputNode,UAnimationAsset * & AnimationAsset,float & AccumulatedTime)
```

[Разбор связанной реализации](symbols-0035.md#sym-34511)

<a id="sym-34629"></a>

## FAnimNode_ControlRig::FAnimNode_ControlRig

Plugins/Animation/ControlRig/Source/ControlRig/Private/AnimNode_ControlRig.cpp, строка 25 · function

```
FAnimNode_ControlRig::FAnimNode_ControlRig()
```

AST · строки 25–35

```
26 Инициализирует — : FAnimNode_ControlRigBase() , ControlRig(nullptr) , Alpha(1.f) , AlphaInputType(EAnimAlphaInputType::Float) , bAlphaBoolEnabled(true) , bSetRefPoseFromSkeleton(false) , AlphaCurveName(NAME_None) , LODThreshold(INDEX_NONE)
34 Пустое тело функции.
```

<a id="sym-34630"></a>

## FAnimNode_ControlRig::~FAnimNode_ControlRig

Plugins/Animation/ControlRig/Source/ControlRig/Private/AnimNode_ControlRig.cpp, строка 37 · function

```
FAnimNode_ControlRig::~FAnimNode_ControlRig()
```

AST · строки 37–43

```
39 Если (ControlRig && ControlRig.IsResolved())
41   Вызывает ControlRig->OnInitialized_AnyThread().RemoveAll(this)
```

<a id="sym-34631"></a>

## FAnimNode_ControlRig::HandleOnInitialized_AnyThread

Plugins/Animation/ControlRig/Source/ControlRig/Private/AnimNode_ControlRig.cpp, строка 45 · function

```
void FAnimNode_ControlRig::HandleOnInitialized_AnyThread(URigVMHost *,const FName &)
```

Передаёт управление ControlRigHierarchyMappings.ResetRefPoseSetterHash без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает ControlRigHierarchyMappings.ResetRefPoseSetterHash()
```

<a id="sym-34632"></a>

## FAnimNode_ControlRig::OnInitializeAnimInstance

Plugins/Animation/ControlRig/Source/ControlRig/Private/AnimNode_ControlRig.cpp, строка 50 · function

```
void FAnimNode_ControlRig::OnInitializeAnimInstance(const FAnimInstanceProxy * InProxy,const UAnimInstance * InAnimInstance)
```

AST с фрагментами · строки 50–73

```
52 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
54 Вызывает ControlRigPerClass.Reset()
55 Если (DefaultControlRigAssetReference.IsValid())
57   Записывает в ControlRigAssetReference значение FControlRigAssetStrongReference()
60 Если (UpdateControlRigIfNeeded(InAnimInstance, InAnimInstance->GetRequiredBones()))
62   Вызывает ControlRigHierarchyMappings.UpdateControlRigRefPoseIfNeeded(ControlRig , InProxy->GetAnimInstanceObject() , InProxy->GetSkelMeshComponent() , InProxy->GetRequiredBones() , bSetRefPoseFromSkeleton , /*bIncludePoseInHash*/ false)
70 Вызывает FAnimNode_ControlRigBase::OnInitializeAnimInstance(InProxy, InAnimInstance)
72 Вызывает InitializeProperties(InAnimInstance, GetTargetAssetReference())
```

<a id="sym-34633"></a>

## FAnimNode_ControlRig::GatherDebugData

Plugins/Animation/ControlRig/Source/ControlRig/Private/AnimNode_ControlRig.cpp, строка 75 · function

```
void FAnimNode_ControlRig::GatherDebugData(FNodeDebugData & DebugData)
```

AST с фрагментами · строки 75–83

```
77 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
79 Объявляет — FString DebugLine = DebugData.GetNodeName(this);
80 Обновляет DebugLine операцией += с FString::Printf(TEXT("(%s)"), *GetNameSafe(ControlRigAssetReference.Get()))
81 Вызывает DebugData.AddDebugItem(DebugLine)
82 Вызывает Source.GatherDebugData(DebugData.BranchFlow(1.f))
```

<a id="sym-34634"></a>

## FAnimNode_ControlRig::Update_AnyThread

Plugins/Animation/ControlRig/Source/ControlRig/Private/AnimNode_ControlRig.cpp, строка 85 · function

```
void FAnimNode_ControlRig::Update_AnyThread(const FAnimationUpdateContext & Context)
```

AST с фрагментами · строки 85–140

```
87 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
88 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_AnimNode_ControlRig_Update_AnyThread)
90 Если (IsLODEnabled(Context.AnimInstanceProxy))
92   Вызывает GetEvaluateGraphExposedInputs().Execute(Context)
95   Записывает в InternalBlendAlpha значение 0.f
96   Выбор ветви — switch (AlphaInputType)
98     Ветка EAnimAlphaInputType::Float
99       Записывает в InternalBlendAlpha значение AlphaScaleBias.ApplyTo(AlphaScaleBiasClamp.ApplyTo(Alpha, Context.GetDeltaTime()))
100       Выходит из ближайшего цикла или switch — break;
101     Ветка EAnimAlphaInputType::Bool
102       Записывает в InternalBlendAlpha значение AlphaBoolBlend.ApplyTo(bAlphaBoolEnabled, Context.GetDeltaTime())
103       Выходит из ближайшего цикла или switch — break;
104     Ветка EAnimAlphaInputType::Curve
105       Если (UAnimInstance* AnimInstance = Cast<UAnimInstance>(Context.AnimInstanceProxy->GetAnimInstanceObject()))
107         Записывает в InternalBlendAlpha значение AlphaScaleBiasClamp.ApplyTo(AnimInstance->GetCurveValue(AlphaCurveName), Context.GetDeltaTime())
109       Выходит из ближайшего цикла или switch — break;
110   Операция — ;
113   Записывает в InternalBlendAlpha значение FMath::Clamp<float>(InternalBlendAlpha, 0.f, 1.f)
115   Вызывает PropagateInputProperties(Context.AnimInstanceProxy->GetAnimInstanceObject())
117 Иначе
119   Записывает в InternalBlendAlpha значение 0.f
122 Если (const UAnimInstance* AnimInstance = Cast<UAnimInstance>(Context.GetAnimInstanceObject()))
124   Операция — (void)UpdateControlRigIfNeeded(AnimInstance, Context.AnimInstanceProxy->GetRequiredBones())
127 Если (ControlRig)
129   Вызывает ControlRigHierarchyMappings.UpdateControlRigRefPoseIfNeeded(ControlRig , Context.AnimInstanceProxy->GetAnimInstanceObject() , Context.AnimInstanceProxy->GetSkelMeshComponent() , Context.AnimInstanceProxy->GetRequiredBones() , bSetRefPoseFromSkeleton , /*bIncludePoseInHash*/ false)
137 Вызывает FAnimNode_ControlRigBase::Update_AnyThread(Context)
139 Вызывает TRACE_ANIM_NODE_VALUE(Context, TEXT("Class"), *GetNameSafe(ControlRigAssetReference.Get()))
```

<a id="sym-34635"></a>

## FAnimNode_ControlRig::Initialize_AnyThread

Plugins/Animation/ControlRig/Source/ControlRig/Private/AnimNode_ControlRig.cpp, строка 142 · function

```
void FAnimNode_ControlRig::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

AST с фрагментами · строки 142–163

```
144 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
146 Вызывает FAnimNode_ControlRigBase::Initialize_AnyThread(Context)
148 Если (ControlRig)
151   Вызывает SetTargetInstance(ControlRig)
152   Вызывает ControlRig->RequestInit()
153   Записывает в bControlRigRequiresInitialization значение true
154   Записывает в LastBonesSerialNumberForCacheBones значение 0
156 Иначе
158   Вызывает SetTargetInstance(nullptr)
161 Вызывает AlphaBoolBlend.Reinitialize()
162 Вызывает AlphaScaleBiasClamp.Reinitialize()
```

<a id="sym-34636"></a>

## FAnimNode_ControlRig::CacheBones_AnyThread

Plugins/Animation/ControlRig/Source/ControlRig/Private/AnimNode_ControlRig.cpp, строка 165 · function

```
void FAnimNode_ControlRig::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

AST с фрагментами · строки 165–206

```
167 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
170 Вызывает GetEvaluateGraphExposedInputs().Execute(Context)
173 Вызывает PropagateInputProperties(Context.AnimInstanceProxy->GetAnimInstanceObject())
176 Объявляет — const UAnimInstance* AnimInstance = Cast<UAnimInstance>(Context.GetAnimInstanceObject());
177 Если (AnimInstance != nullptr)
179   Операция — (void)UpdateControlRigIfNeeded(AnimInstance, Context.AnimInstanceProxy->GetRequiredBones())
182 Вызывает FAnimNode_ControlRigBase::CacheBones_AnyThread(Context)
186 Если (AnimInstance != nullptr && ControlRigVariableMappings.RequiresInitAfterConstruction())
188   Вызывает ControlRigVariableMappings.InitializeProperties(AnimInstance->GetClass(), TargetInstance, GetTargetAssetReference(), SourcePropertyNames, DestPropertyNames)
191 Вызывает ControlRigVariableMappings.ResetCurvesInputToControlCache()
193 Объявляет — FBoneContainer& RequiredBones = Context.AnimInstanceProxy->GetRequiredBones();
194 Если (RequiredBones.IsValid())
196   Вызывает ControlRigHierarchyMappings.ResetRefPoseSetterHash()
198   Объявляет — URigHierarchy* Hierarchy = nullptr;
199   Если (UControlRig* CurrentControlRig = GetControlRig())
201     Записывает в Hierarchy значение CurrentControlRig->GetHierarchy()
204   Вызывает ControlRigVariableMappings.CacheCurveMappings(InputMapping, OutputMapping, Hierarchy)
```

<a id="sym-34637"></a>

## FAnimNode_ControlRig::Evaluate_AnyThread

Plugins/Animation/ControlRig/Source/ControlRig/Private/AnimNode_ControlRig.cpp, строка 208 · function

```
void FAnimNode_ControlRig::Evaluate_AnyThread(FPoseContext & Output)
```

AST с фрагментами · строки 208–215

```
210 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
211 Вызывает ANIM_MT_SCOPE_CYCLE_COUNTER_VERBOSE(ControlRig, !IsInGameThread())
214 Вызывает FAnimNode_ControlRigBase::Evaluate_AnyThread(Output)
```

<a id="sym-34638"></a>

## FAnimNode_ControlRig::PostSerialize

Plugins/Animation/ControlRig/Source/ControlRig/Private/AnimNode_ControlRig.cpp, строка 217 · function

```
void FAnimNode_ControlRig::PostSerialize(const FArchive & Ar)
```

AST с фрагментами · строки 217–232

```
219 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
221 Если (ControlRigClass_DEPRECATED)
223   Вызывает ControlRigAssetReference.Set(ControlRigClass_DEPRECATED)
224   Записывает в ControlRigClass_DEPRECATED значение nullptr
227 Если (DefaultControlRigClass_DEPRECATED)
229   Вызывает DefaultControlRigAssetReference.Set(DefaultControlRigClass_DEPRECATED)
230   Записывает в DefaultControlRigClass_DEPRECATED значение nullptr
```

<a id="sym-34639"></a>

## FAnimNode_ControlRig::GetTargetClass

Plugins/Animation/ControlRig/Source/ControlRig/Private/AnimNode_ControlRig.cpp, строка 234 · function

```
UClass * FAnimNode_ControlRig::GetTargetClass() const
```

AST · строки 234–238

```
236 Объявляет — FControlRigAssetStrongReference RigSource = GetTargetAssetReference();
237 Возвращает RigSource.GetRigClass()
```

<a id="sym-34640"></a>

## FAnimNode_ControlRig::GetTargetAssetReference

Plugins/Animation/ControlRig/Source/ControlRig/Private/AnimNode_ControlRig.cpp, строка 240 · function

```
FControlRigAssetStrongReference FAnimNode_ControlRig::GetTargetAssetReference() const
```

AST · строки 240–247

```
242 Если (ControlRigAssetReference.IsValid())
244   Возвращает ControlRigAssetReference
246 Возвращает DefaultControlRigAssetReference
```

<a id="sym-34641"></a>

## FAnimNode_ControlRig::UpdateInput

Plugins/Animation/ControlRig/Source/ControlRig/Private/AnimNode_ControlRig.cpp, строка 249 · function

```
void FAnimNode_ControlRig::UpdateInput(UControlRig * InControlRig,FPoseContext & InOutput)
```

AST с фрагментами · строки 249–256

```
251 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
253 Вызывает FAnimNode_ControlRigBase::UpdateInput(InControlRig, InOutput)
255 Вызывает ControlRigVariableMappings.UpdateCurveInputs(InControlRig, InputMapping, InOutput.Curve)
```

<a id="sym-34642"></a>

## FAnimNode_ControlRig::UpdateOutput

Plugins/Animation/ControlRig/Source/ControlRig/Private/AnimNode_ControlRig.cpp, строка 258 · function

```
void FAnimNode_ControlRig::UpdateOutput(UControlRig * InControlRig,FPoseContext & InOutput)
```

AST с фрагментами · строки 258–265

```
260 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
262 Вызывает FAnimNode_ControlRigBase::UpdateOutput(InControlRig, InOutput)
264 Вызывает ControlRigVariableMappings.UpdateCurveOutputs(InControlRig, OutputMapping, InOutput.Curve)
```

<a id="sym-34643"></a>

## FAnimNode_ControlRig::SetControlRigClass

Plugins/Animation/ControlRig/Source/ControlRig/Private/AnimNode_ControlRig.cpp, строка 267 · function

```
void FAnimNode_ControlRig::SetControlRigClass(TSubclassOf<UControlRig> InControlRigClass)
```

AST · строки 267–277

```
269 Если (DefaultControlRigAssetReference == nullptr)
271   Записывает в DefaultControlRigAssetReference значение ControlRigAssetReference
276 Записывает в ControlRigAssetReference значение InControlRigClass
```

<a id="sym-34644"></a>

## FAnimNode_ControlRig::UpdateControlRigIfNeeded

Plugins/Animation/ControlRig/Source/ControlRig/Private/AnimNode_ControlRig.cpp, строка 279 · function

```
bool FAnimNode_ControlRig::UpdateControlRigIfNeeded(const UAnimInstance * InAnimInstance,const FBoneContainer & InRequiredBones)
```

AST · строки 279–494

```
281 Объявляет — FControlRigAssetStrongReference RigSource = GetTargetAssetReference();
282 Если (RigSource.IsValid() && RigSource.Get() != nullptr)
284   Если (ControlRig != nullptr)
286     Если (!RigSource.IsSourceOf(ControlRig))
288       Объявляет — UControlRig* NewControlRig = nullptr;
290       Объявляет — auto ReportErrorAndSwitchToDefaultRig = [this, InAnimInstance, InRequiredBones, RigSource](const FString& InMessage) -> bool { static constexpr TCHAR Format[] = TEXT("[%s] Cannot switch to runtime rig class '%s' - reverting to default. %s"); UE_LOG(LogControlRig, Warning, Format, *InAnimInstance->GetPathName(), *RigSource.GetPathName(), *InMessage); // mark the class to be known - and nullptr - indicating that it is not supported. ControlRigPerClass.FindOrAdd(RigSource, nullptr); // fall back to the default control rig and switch to that ControlRigAssetReference = nullptr; return UpdateControlRigIfNeeded(InAnimInstance, InRequiredBones); };
306       Если ((ControlRigAssetReference == RigSource) && DefaultControlRigAssetReference.IsValid() && (RigSource != DefaultControlRigAssetReference))
311         Если (const TObjectPtr<UControlRig>* ExistingControlRig = ControlRigPerClass.Find(ControlRigAssetReference))
313           Записывает в NewControlRig значение *ExistingControlRig
317           Если (NewControlRig == nullptr)
320             Записывает в ControlRigAssetReference значение nullptr
321             Возвращает UpdateControlRigIfNeeded(InAnimInstance, InRequiredBones)
324         Иначе
326           Если (RigSource.IsNative())
328             Объявляет — static constexpr TCHAR Format[] = TEXT("Class '%s' is not supported (is it native).");
329             Возвращает ReportErrorAndSwitchToDefaultRig(FString::Printf(Format, *RigSource.GetPathName()))
334           Вызывает ControlRigAssetReference.ForEachVariableProperty([RigSource, ReportErrorAndSwitchToDefaultRig](const FProperty* OldProperty) -> bool { if(OldProperty->IsNative()) { return true; } const FProperty* NewProperty = RigSource.FindVariablePropertyByName(OldProperty->GetFName()); if(NewProperty == nullptr) { static constexpr TCHAR Format[] = TEXT("Property / Variable '%s' is missing."); return ReportErrorAndSwitchToDefaultRig(FString::Printf(Format, *OldProperty->GetName())); } if(!NewProperty->SameType(OldProperty)) { const FString OldCPPType = RigVMTypeUtils::GetCPPTypeFromProperty(OldProperty); const FString NewCPPType = RigVMTypeUtils::GetCPPTypeFromProperty(NewProperty); static constexpr TCHAR Format[] = TEXT("Property / Variable '%s' has incorrect type (is '%s', expected '%s')."); return ReportErrorAndSwitchToDefaultRig(FString::Printf(Format, *NewProperty->GetName(), *NewCPPType, *OldCPPType)); } return true; })
361           Объявляет — FGCScopeGuard GCGuard;
363           Записывает в NewControlRig значение RigSource.CreateInstance(InAnimInstance->GetOwningComponent())
367           Операция — (void)NewControlRig->AtomicallyClearInternalFlags(EInternalObjectFlags::Async)
369           Вызывает NewControlRig->SetObjectBinding(MakeShared<FControlRigObjectBinding>())
370           Вызывает NewControlRig->GetObjectBinding()->BindToObject(InAnimInstance->GetOwningComponent())
371           Вызывает NewControlRig->Initialize(true)
372           Вызывает NewControlRig->RequestInit()
376           Объявляет — TGuardValue<TObjectPtr<UObject>> TargetInstanceGuard(TargetInstance, NewControlRig);
379           Вызывает PropagateInputProperties(InAnimInstance)
382           Вызывает NewControlRig->Execute(FRigUnit_PrepareForExecution::EventName)
384           Объявляет — const URigHierarchy* OldHierarchy = ControlRig->GetHierarchy();
385           Объявляет — const URigHierarchy* NewHierarchy = NewControlRig->GetHierarchy();
388           Объявляет — const TArray<FRigElementKey> OldBoneKeys = OldHierarchy->GetBoneKeys(false);
389           Объявляет — const TArray<FRigElementKey> NewBoneKeys = NewHierarchy->GetBoneKeys(false);
390           Перебор — for(const FRigElementKey& BoneKey : OldBoneKeys)
392             Если (!NewBoneKeys.Contains(BoneKey))
394               Объявляет — static constexpr TCHAR Format[] = TEXT("Bone '%s' is missing from the rig.");
395               Возвращает ReportErrorAndSwitchToDefaultRig(FString::Printf(Format, *BoneKey.Name.ToString()))
400           Объявляет — const TArray<FRigElementKey> OldCurveKeys = OldHierarchy->GetCurveKeys();
401           Объявляет — const TArray<FRigElementKey> NewCurveKeys = NewHierarchy->GetCurveKeys();
402           Перебор — for(const FRigElementKey& CurveKey : OldCurveKeys)
404             Если (!NewCurveKeys.Contains(CurveKey))
406               Объявляет — static constexpr TCHAR Format[] = TEXT("Curve '%s' is missing from the rig.");
407               Возвращает ReportErrorAndSwitchToDefaultRig(FString::Printf(Format, *CurveKey.Name.ToString()))
412           Цикл — for (int32 PropIdx = 0; PropIdx < DestPropertyNames.Num(); ++PropIdx)
414             Если (const FRigControlElement* OldControlElement = ControlRig->FindControl(DestPropertyNames[PropIdx]))
416               Объявляет — const FRigControlElement* NewControlElement = NewControlRig->FindControl(DestPropertyNames[PropIdx]);
417               Если (NewControlElement == nullptr)
419                 Объявляет — static constexpr TCHAR Format[] = TEXT("Control '%s' is missing from the rig.");
420                 Возвращает ReportErrorAndSwitchToDefaultRig(FString::Printf(Format, *DestPropertyNames[PropIdx].ToString()))
423               Если (NewControlElement->Settings.ControlType != OldControlElement->Settings.ControlType)
425                 Объявляет — static const UEnum* ControlTypeEnum = StaticEnum<ERigControlType>();
426                 Объявляет — const FString OldType = ControlTypeEnum->GetDisplayNameTextByValue((int64)OldControlElement->Settings.ControlType).ToString();
427                 Объявляет — const FString NewType = ControlTypeEnum->GetDisplayNameTextByValue((int64)NewControlElement->Settings.ControlType).ToString();
428                 Объявляет — static constexpr TCHAR Format[] = TEXT("Control '%s' has the incorrect type (is '%s', expected '%s').");
429                 Возвращает ReportErrorAndSwitchToDefaultRig(FString::Printf(Format, *DestPropertyNames[PropIdx].ToString(), *NewType, *OldType))
435           Объявляет — FControlRigAssetStrongReference NewSource = NewControlRig->GetAssetReference();
436           Вызывает ControlRigPerClass.FindOrAdd(NewSource, NewControlRig)
441       Вызывает ControlRig->OnInitialized_AnyThread().RemoveAll(this)
442       Объявляет — FControlRigAssetStrongReference NewSource = ControlRig->GetAssetReference();
443       Вызывает ControlRigPerClass.FindOrAdd(NewSource, ControlRig)
444       Записывает в ControlRig значение nullptr
446       Если (NewControlRig)
448         Вызывает Swap(NewControlRig, ControlRig)
449         Вызывает SetTargetInstance(ControlRig)
452     Иначе
455       Возвращает false
459   Если (ControlRig == nullptr)
462     Объявляет — FGCScopeGuard GCGuard;
464     Записывает в ControlRig значение RigSource.CreateInstance(InAnimInstance->GetOwningComponent())
465     Если (!ControlRig)
467       Возвращает false
469     Операция — (void)ControlRig->AtomicallyClearInternalFlags(EInternalObjectFlags::Async)
471     Вызывает ControlRig->SetObjectBinding(MakeShared<FControlRigObjectBinding>())
472     Вызывает ControlRig->GetObjectBinding()->BindToObject(InAnimInstance->GetOwningComponent())
473     Вызывает ControlRig->Initialize(true)
474     Вызывает ControlRig->RequestInit()
475     Вызывает SetTargetInstance(ControlRig)
478   Вызывает ControlRigHierarchyMappings.ResetRefPoseSetterHash()
480   Вызывает ControlRig->OnInitialized_AnyThread().AddRaw(this, &FAnimNode_ControlRig::HandleOnInitialized_AnyThread)
482   Вызывает ControlRigHierarchyMappings.UpdateInputOutputMappingIfRequired(ControlRig , ControlRig->GetHierarchy() , InRequiredBones , InputBonesToTransfer , OutputBonesToTransfer , NodeMappingContainer , bTransferPoseInGlobalSpace , bResetInputPoseToInitial)
491   Возвращает true
493 Возвращает false
```

<a id="sym-34645"></a>

## FAnimNode_ControlRig::UpdateControlRigIfNeeded::__anonb3a884b10102

Plugins/Animation/ControlRig/Source/ControlRig/Private/AnimNode_ControlRig.cpp, строка 291 · function

```
bool FAnimNode_ControlRig::UpdateControlRigIfNeeded::__anonb3a884b10102(const FString& InMessage)
```

Лямбда AST · строки 291–302

```
290 Захват лямбды — [this, InAnimInstance, InRequiredBones, RigSource]
292 Объявляет — static constexpr TCHAR Format[] = TEXT("[%s] Cannot switch to runtime rig class '%s' - reverting to default. %s");
293 Вызывает UE_LOG(LogControlRig, Warning, Format, *InAnimInstance->GetPathName(), *RigSource.GetPathName(), *InMessage)
296 Вызывает ControlRigPerClass.FindOrAdd(RigSource, nullptr)
299 Записывает в ControlRigAssetReference значение nullptr
301 Возвращает UpdateControlRigIfNeeded(InAnimInstance, InRequiredBones)
```

<a id="sym-34646"></a>

## FAnimNode_ControlRig::UpdateControlRigIfNeeded::__anonb3a884b10202

Plugins/Animation/ControlRig/Source/ControlRig/Private/AnimNode_ControlRig.cpp, строка 335 · function

```
bool FAnimNode_ControlRig::UpdateControlRigIfNeeded::__anonb3a884b10202(const FProperty* OldProperty)
```

Лямбда AST · строки 335–356

```
334 Захват лямбды — [RigSource, ReportErrorAndSwitchToDefaultRig]
336 Если (OldProperty->IsNative())
338   Возвращает true
341 Объявляет — const FProperty* NewProperty = RigSource.FindVariablePropertyByName(OldProperty->GetFName());
342 Если (NewProperty == nullptr)
344   Объявляет — static constexpr TCHAR Format[] = TEXT("Property / Variable '%s' is missing.");
345   Возвращает ReportErrorAndSwitchToDefaultRig(FString::Printf(Format, *OldProperty->GetName()))
348 Если (!NewProperty->SameType(OldProperty))
350   Объявляет — const FString OldCPPType = RigVMTypeUtils::GetCPPTypeFromProperty(OldProperty);
351   Объявляет — const FString NewCPPType = RigVMTypeUtils::GetCPPTypeFromProperty(NewProperty);
352   Объявляет — static constexpr TCHAR Format[] = TEXT("Property / Variable '%s' has incorrect type (is '%s', expected '%s').");
353   Возвращает ReportErrorAndSwitchToDefaultRig(FString::Printf(Format, *NewProperty->GetName(), *NewCPPType, *OldCPPType))
355 Возвращает true
```

<a id="sym-34647"></a>

## FAnimNode_ControlRig::InitializeProperties

Plugins/Animation/ControlRig/Source/ControlRig/Private/AnimNode_ControlRig.cpp, строка 496 · function

```
void FAnimNode_ControlRig::InitializeProperties(const UObject * InSourceInstance,UClass * InTargetClass)
```

AST · строки 496–500

```
498 Объявляет — FControlRigAssetStrongReference Reference(InTargetClass);
499 Вызывает InitializeProperties(InSourceInstance, Reference)
```

<a id="sym-34648"></a>

## FAnimNode_ControlRig::InitializeProperties

Plugins/Animation/ControlRig/Source/ControlRig/Private/AnimNode_ControlRig.cpp, строка 502 · function

```
void FAnimNode_ControlRig::InitializeProperties(const UObject * InSourceInstance,FControlRigAssetStrongReference InTargetClass)
```

AST · строки 502–509

```
507 Объявляет — const UClass* SourceClass = InSourceInstance->GetClass();
508 Вызывает ControlRigVariableMappings.InitializeProperties(SourceClass, TargetInstance, InTargetClass, SourcePropertyNames, DestPropertyNames)
```

<a id="sym-34649"></a>

## FAnimNode_ControlRig::PropagateInputProperties

Plugins/Animation/ControlRig/Source/ControlRig/Private/AnimNode_ControlRig.cpp, строка 511 · function

```
void FAnimNode_ControlRig::PropagateInputProperties(const UObject * InSourceInstance)
```

AST с фрагментами · строки 511–529

```
513 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
514 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_AnimNode_ControlRig_PropagateInputProperties)
517 Если (!InSourceInstance)
519   Завершает вызов без значения
522 Объявляет — UControlRig* TargetControlRig = Cast<UControlRig>(TargetInstance);
523 Если (!TargetControlRig)
525   Завершает вызов без значения
528 Вызывает ControlRigVariableMappings.PropagateInputProperties(InSourceInstance, TargetControlRig, DestPropertyNames)
```

<a id="sym-34650"></a>

## FAnimNode_ControlRig::HandleObjectsReinstanced_Impl

Plugins/Animation/ControlRig/Source/ControlRig/Private/AnimNode_ControlRig.cpp, строка 533 · function

```
void FAnimNode_ControlRig::HandleObjectsReinstanced_Impl(UObject * InSourceObject,UObject * InTargetObject,const TMap<UObject *,UObject * > & OldToNewInstanceMap)
```

AST · строки 533–542

```
535 Вызывает Super::HandleObjectsReinstanced_Impl(InSourceObject, InTargetObject, OldToNewInstanceMap)
537 Если (ControlRig)
539   Вызывает ControlRig->OnInitialized_AnyThread().RemoveAll(this)
540   Вызывает ControlRig->OnInitialized_AnyThread().AddRaw(this, &FAnimNode_ControlRig::HandleOnInitialized_AnyThread)
```

<a id="sym-34651"></a>

## FAnimNode_ControlRigBase::FAnimNode_ControlRigBase

Plugins/Animation/ControlRig/Source/ControlRig/Private/AnimNode_ControlRigBase.cpp, строка 33 · function

```
FAnimNode_ControlRigBase::FAnimNode_ControlRigBase()
```

AST · строки 33–46

```
34 Инициализирует — : FAnimNode_CustomProperty() , bResetInputPoseToInitial(true) , bTransferInputPose(true) , bTransferInputCurves(true) , bTransferPoseInGlobalSpace(CVarControlRigEnableAnimNodePerformanceOptimizations->GetInt() == 0) // default to local in optimized mode , InputSettings(FControlRigIOSettings()) , OutputSettings(FControlRigIOSettings()) , bExecute(true) , InternalBlendAlpha (1.f) , bControlRigRequiresInitialization(true) , LastBonesSerialNumberForCacheBones(0)
45 Пустое тело функции.
```

<a id="sym-34652"></a>

## FAnimNode_ControlRigBase::OnInitializeAnimInstance

Plugins/Animation/ControlRig/Source/ControlRig/Private/AnimNode_ControlRigBase.cpp, строка 48 · function

```
void FAnimNode_ControlRigBase::OnInitializeAnimInstance(const FAnimInstanceProxy * InProxy,const UAnimInstance * InAnimInstance)
```

AST с фрагментами · строки 48–76

```
50 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
52 Вызывает FAnimNode_CustomProperty::OnInitializeAnimInstance(InProxy, InAnimInstance)
54 Вызывает ControlRigHierarchyMappings.InitializeInstance()
56 Записывает в WeakAnimInstanceObject значение TWeakObjectPtr<const UAnimInstance>(InAnimInstance)
58 Объявляет — USkeletalMeshComponent* Component = InAnimInstance->GetOwningComponent();
59 Объявляет — UControlRig* ControlRig = GetControlRig();
60 Если (Component && Component->GetSkeletalMeshAsset() && ControlRig)
62   Ветка препроцессора — #if WITH_EDITORONLY_DATA
63     Объявляет — UBlueprintGeneratedClass* BlueprintClass = Cast<UBlueprintGeneratedClass>(ControlRig->GetClass());
64     Если (BlueprintClass)
66       Объявляет — UBlueprint* Blueprint = Cast<UBlueprint>(BlueprintClass->ClassGeneratedBy);
68       Записывает в NodeMappingContainer значение Component->GetSkeletalMeshAsset()->GetNodeMappingContainer(Blueprint)
73   Вызывает ControlRig->GetDataSourceRegistry()->RegisterDataSource(UControlRig::OwnerComponent, InAnimInstance->GetOwningComponent())
74   Вызывает UpdateGetAssetUserDataDelegate(ControlRig)
```

<a id="sym-34653"></a>

## FAnimNode_ControlRigBase::Initialize_AnyThread

Plugins/Animation/ControlRig/Source/ControlRig/Private/AnimNode_ControlRigBase.cpp, строка 78 · function

```
void FAnimNode_ControlRigBase::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

AST с фрагментами · строки 78–84

```
80 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
82 Вызывает FAnimNode_CustomProperty::Initialize_AnyThread(Context)
83 Вызывает Source.Initialize(Context)
```

<a id="sym-34654"></a>

## FAnimNode_ControlRigBase::GatherDebugData

Plugins/Animation/ControlRig/Source/ControlRig/Private/AnimNode_ControlRigBase.cpp, строка 86 · function

```
void FAnimNode_ControlRigBase::GatherDebugData(FNodeDebugData & DebugData)
```

AST · строки 86–89

```
88 Вызывает Source.GatherDebugData(DebugData.BranchFlow(1.f))
```

<a id="sym-34655"></a>

## FAnimNode_ControlRigBase::Update_AnyThread

Plugins/Animation/ControlRig/Source/ControlRig/Private/AnimNode_ControlRigBase.cpp, строка 91 · function

```
void FAnimNode_ControlRigBase::Update_AnyThread(const FAnimationUpdateContext & Context)
```

AST с фрагментами · строки 91–108

```
93 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
95 Вызывает FAnimNode_CustomProperty::Update_AnyThread(Context)
96 Вызывает Source.Update(Context)
98 Если (bExecute)
100   Если (UControlRig* ControlRig = GetControlRig())
105     Вызывает ControlRig->SetDeltaTime(Context.GetDeltaTime())
```

<a id="sym-34656"></a>

## FAnimNode_ControlRigBase::CanExecute

Plugins/Animation/ControlRig/Source/ControlRig/Private/AnimNode_ControlRigBase.cpp, строка 110 · function

```
bool FAnimNode_ControlRigBase::CanExecute()
```

AST · строки 110–128

```
112 Если (CVarControlRigDisableExecutionAnimNode->GetInt() != 0)
114   Возвращает false
117 Если (!ControlRigHierarchyMappings.CanExecute())
119   Возвращает false
122 Если (UControlRig* ControlRig = GetControlRig())
124   Возвращает ControlRig->CanExecute()
127 Возвращает false
```

<a id="sym-34657"></a>

## FAnimNode_ControlRigBase::UpdateInput

Plugins/Animation/ControlRig/Source/ControlRig/Private/AnimNode_ControlRigBase.cpp, строка 130 · function

```
void FAnimNode_ControlRigBase::UpdateInput(UControlRig * ControlRig,FPoseContext & InOutput)
```

AST с фрагментами · строки 130–151

```
132 Вызывает SCOPE_CYCLE_COUNTER(STAT_ControlRig_UpdateInput)
134 Если (!CanExecute())
136   Завершает вызов без значения
139 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
141 Вызывает ControlRigHierarchyMappings.UpdateInput(ControlRig , InOutput , InputSettings , OutputSettings , NodeMappingContainer , bExecute , bTransferInputPose , bResetInputPoseToInitial , bTransferPoseInGlobalSpace , bTransferInputCurves)
```

<a id="sym-34658"></a>

## FAnimNode_ControlRigBase::UpdateOutput

Plugins/Animation/ControlRig/Source/ControlRig/Private/AnimNode_ControlRigBase.cpp, строка 153 · function

```
void FAnimNode_ControlRigBase::UpdateOutput(UControlRig * ControlRig,FPoseContext & InOutput)
```

AST с фрагментами · строки 153–170

```
155 Вызывает SCOPE_CYCLE_COUNTER(STAT_ControlRig_UpdateOutput)
157 Если (!CanExecute())
159   Завершает вызов без значения
162 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
164 Вызывает ControlRigHierarchyMappings.UpdateOutput(ControlRig , InOutput , OutputSettings , NodeMappingContainer , bExecute , bTransferPoseInGlobalSpace)
```

<a id="sym-34659"></a>

## FAnimNode_ControlRigBase::Evaluate_AnyThread

Plugins/Animation/ControlRig/Source/ControlRig/Private/AnimNode_ControlRigBase.cpp, строка 172 · function

```
void FAnimNode_ControlRigBase::Evaluate_AnyThread(FPoseContext & Output)
```

AST с фрагментами · строки 172–229

```
174 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
176 Объявляет — FPoseContext SourcePose(Output);
178 Если (Source.GetLinkNode())
180   Вызывает Source.Evaluate(SourcePose)
182 Иначе
185   Вызывает SourcePose.ResetToRefPose()
188 Вызывает ExecuteConstructionIfNeeded()
190 Если (!ControlRigHierarchyMappings.CheckPoseAdapter())
192   Записывает в Output значение SourcePose
193   Вызывает ensureMsgf(false, TEXT("At this point the pose adapter needs to be set!"))
194   Завершает вызов без значения
197 Если (CanExecute() && FAnimWeight::IsRelevant(InternalBlendAlpha) && GetControlRig())
199   Если (FAnimWeight::IsFullWeight(InternalBlendAlpha))
201     Вызывает ExecuteControlRig(SourcePose)
202     Записывает в Output значение SourcePose
204   Иначе
207     Объявляет — FPoseContext ControlRigPose(SourcePose);
208     Записывает в ControlRigPose значение SourcePose
209     Вызывает ExecuteControlRig(ControlRigPose)
211     Объявляет — FPoseContext AdditivePose(ControlRigPose);
212     Записывает в AdditivePose значение ControlRigPose
213     Вызывает FAnimationRuntime::ConvertPoseToAdditive(AdditivePose.Pose, SourcePose.Pose)
214     Вызывает AdditivePose.Curve.ConvertToAdditive(SourcePose.Curve)
215     Записывает в Output значение SourcePose
217     Вызывает UE::Anim::Attributes::ConvertToAdditive(SourcePose.CustomAttributes, AdditivePose.CustomAttributes)
219     Объявляет — FAnimationPoseData BaseAnimationPoseData(Output);
220     Объявляет — const FAnimationPoseData AdditiveAnimationPoseData(AdditivePose);
221     Вызывает FAnimationRuntime::AccumulateAdditivePose(BaseAnimationPoseData, AdditiveAnimationPoseData, InternalBlendAlpha, AAT_LocalSpaceBase)
224 Иначе
227   Записывает в Output значение SourcePose
```

<a id="sym-34660"></a>

## FAnimNode_ControlRigBase::ExecuteControlRig

Plugins/Animation/ControlRig/Source/ControlRig/Private/AnimNode_ControlRigBase.cpp, строка 231 · function

```
void FAnimNode_ControlRigBase::ExecuteControlRig(FPoseContext & InOutput)
```

AST · строки 231–331

```
233 Вызывает SCOPE_CYCLE_COUNTER(STAT_ControlRig_Evaluate)
235 Если (UControlRig* ControlRig = GetControlRig())
239   Объявляет — UE::TScopeLock LockRig(ControlRig->GetEvaluateMutex());
241   Объявляет — UE::Anim::FMeshAttributeContainer MeshAttributeContainer;
242   Вызывает MeshAttributeContainer.CopyFrom(InOutput.CustomAttributes, InOutput.Pose.GetBoneContainer())
245   Объявляет — UControlRig::FAnimAttributeContainerPtrScope AttributeScope(ControlRig, MeshAttributeContainer);
247   Объявляет — URigHierarchy* Hierarchy = ControlRig->GetHierarchy();
248   Если (Hierarchy == nullptr)
250     Завершает вызов без значения
253   Если (ControlRigHierarchyMappings.IsPoseAdapterEnabled())
255     Если (!ControlRigHierarchyMappings.IsUpdateToDate(Hierarchy))
257       Вызывает ControlRigHierarchyMappings.PerformUpdateToDate(ControlRig , Hierarchy , InOutput.Pose.GetBoneContainer() , NodeMappingContainer , bTransferPoseInGlobalSpace , bResetInputPoseToInitial)
267   Вызывает UpdateInput(ControlRig, InOutput)
269   Если (bExecute)
271     Объявляет — TGuardValue<bool> ResetCurrentTransfromsAfterConstructionGuard(ControlRig->bResetCurrentTransformsAfterConstruction, true);
273     Ветка препроцессора — #if WITH_EDITOR
274       Если (Hierarchy->IsTracingChanges())
276         Вызывает Hierarchy->StorePoseForTrace(TEXT("FAnimNode_ControlRigBase::BeforeEvaluate"))
281     Если (EventQueue.IsEmpty())
283       Если (bClearEventQueueRequired)
285         Вызывает ControlRig->SetEventQueue({FRigUnit_BeginExecution::EventName})
286         Записывает в bClearEventQueueRequired значение false
289     Иначе
291       Объявляет — TArray<FName> EventNames;
292       Вызывает Algo::Transform(EventQueue, EventNames, [](const FControlRigAnimNodeEventName& InEventName) { return InEventName.EventName; })
296       Вызывает ControlRig->SetEventQueue(EventNames)
297       Записывает в bClearEventQueueRequired значение true
300     Если (ControlRig->IsAdditive())
302       Вызывает ControlRig->ClearPoseBeforeBackwardsSolve()
306     Вызывает UpdateGetAssetUserDataDelegate(ControlRig)
307     Вызывает ControlRig->Evaluate_AnyThread()
309     Ветка препроцессора — #if ENABLE_ANIM_DEBUG
311       Объявляет — bool bShowDebug = (CVarAnimNodeControlRigDebug.GetValueOnAnyThread() == 1 && ControlRig->ExecutionType != ERigExecutionType::Editing);
313       Если (bShowDebug)
315         Вызывает QueueControlRigDrawInstructions(ControlRig, InOutput.AnimInstanceProxy)
319     Ветка препроцессора — #if WITH_EDITOR
320       Если (Hierarchy->IsTracingChanges())
322         Вызывает Hierarchy->StorePoseForTrace(TEXT("FAnimNode_ControlRigBase::AfterEvaluate"))
328   Вызывает UpdateOutput(ControlRig, InOutput)
329   Вызывает InOutput.CustomAttributes.CopyFrom(MeshAttributeContainer, InOutput.Pose.GetBoneContainer())
```

<a id="sym-34661"></a>

## FAnimNode_ControlRigBase::ExecuteControlRig::__anon8a50f70c0102

Plugins/Animation/ControlRig/Source/ControlRig/Private/AnimNode_ControlRigBase.cpp, строка 293 · function

```
FAnimNode_ControlRigBase::ExecuteControlRig::__anon8a50f70c0102(const FControlRigAnimNodeEventName& InEventName)
```

Лямбда AST · строки 293–295

```
292 Захват лямбды — []
294 Возвращает InEventName.EventName
```

<a id="sym-34662"></a>

## FAnimNode_ControlRigBase::ExecuteConstructionIfNeeded

Plugins/Animation/ControlRig/Source/ControlRig/Private/AnimNode_ControlRigBase.cpp, строка 333 · function

```
void FAnimNode_ControlRigBase::ExecuteConstructionIfNeeded()
```

AST · строки 333–384

```
335 Вызывает SCOPE_CYCLE_COUNTER(STAT_ControlRig_Evaluate_Construction)
337 Если (UControlRig* ControlRig = GetControlRig())
339   Если (!ControlRig->IsConstructionRequired())
341     Завершает вызов без значения
346   Объявляет — UE::TScopeLock LockRig(ControlRig->GetEvaluateMutex());
348   Объявляет — URigHierarchy* Hierarchy = ControlRig->GetHierarchy();
349   Если (Hierarchy == nullptr)
351     Завершает вызов без значения
354   Если (bExecute)
356     Объявляет — TGuardValue<bool> ResetCurrentTransfromsAfterConstructionGuard(ControlRig->bResetCurrentTransformsAfterConstruction, true);
358     Ветка препроцессора — #if WITH_EDITOR
359       Если (Hierarchy->IsTracingChanges())
361         Вызывает Hierarchy->StorePoseForTrace(TEXT("FAnimNode_ControlRigBase::BeforeEvaluate"))
366     Объявляет — const TArray<FName> CurrentEventQueue = ControlRig->GetEventQueue();
367     Вызывает ControlRig->SetEventQueue({})
368     Объявляет — TGuardValue<bool> OnlyRunConstruction(ControlRig->bOnlyRunConstruction, true);
371     Вызывает UpdateGetAssetUserDataDelegate(ControlRig)
372     Вызывает ControlRig->Evaluate_AnyThread()
374     Ветка препроцессора — #if WITH_EDITOR
375       Если (Hierarchy->IsTracingChanges())
377         Вызывает Hierarchy->StorePoseForTrace(TEXT("FAnimNode_ControlRigBase::AfterEvaluate"))
381     Вызывает ControlRig->SetEventQueue(CurrentEventQueue)
```

<a id="sym-34663"></a>

## FControlRigControlScope::FControlRigControlScope

Plugins/Animation/ControlRig/Source/ControlRig/Private/AnimNode_ControlRigBase.cpp, строка 388 · function

```
FControlRigControlScope::FControlRigControlScope(UControlRig * InControlRig)
```

AST · строки 388–400

```
389 Инициализирует — : ControlRig(InControlRig)
391 Если (ControlRig.IsValid())
393   Объявляет — URigHierarchy* Hierarchy = ControlRig->GetHierarchy();
394   Вызывает Hierarchy->ForEach<FRigControlElement>([this, Hierarchy](FRigControlElement* ControlElement) -> bool { ControlValues.Add(ControlElement->GetKey(), Hierarchy->GetControlValueByIndex(ControlElement->GetIndex())); return true; // continue })
```

<a id="sym-34664"></a>

## FControlRigControlScope::FControlRigControlScope::__anon8a50f70c0202

Plugins/Animation/ControlRig/Source/ControlRig/Private/AnimNode_ControlRigBase.cpp, строка 395 · function

```
bool FControlRigControlScope::FControlRigControlScope::__anon8a50f70c0202(FRigControlElement* ControlElement)
```

Лямбда AST · строки 395–398

```
394 Захват лямбды — [this, Hierarchy]
396 Вызывает ControlValues.Add(ControlElement->GetKey(), Hierarchy->GetControlValueByIndex(ControlElement->GetIndex()))
397 Возвращает true
```

<a id="sym-34665"></a>

## FControlRigControlScope::~FControlRigControlScope

Plugins/Animation/ControlRig/Source/ControlRig/Private/AnimNode_ControlRigBase.cpp, строка 402 · function

```
FControlRigControlScope::~FControlRigControlScope()
```

AST · строки 402–412

```
404 Если (ControlRig.IsValid())
406   Объявляет — URigHierarchy* Hierarchy = ControlRig->GetHierarchy();
407   Перебор — for (const TPair<FRigElementKey, FRigControlValue>& Pair: ControlValues)
409     Вызывает Hierarchy->SetControlValue(Pair.Key, Pair.Value)
```

<a id="sym-34666"></a>

## FAnimNode_ControlRigBase::CacheBones_AnyThread

Plugins/Animation/ControlRig/Source/ControlRig/Private/AnimNode_ControlRigBase.cpp, строка 418 · function

```
void FAnimNode_ControlRigBase::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

AST с фрагментами · строки 418–478

```
420 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
422 Вызывает FAnimNode_CustomProperty::CacheBones_AnyThread(Context)
423 Вызывает Source.CacheBones(Context)
425 Если (UControlRig* ControlRig = GetControlRig())
428   Объявляет — const FBoneContainer& RequiredBones = Context.AnimInstanceProxy->GetRequiredBones();
430   Объявляет — const uint16 BonesSerialNumber = RequiredBones.GetSerialNumber();
435   Объявляет — UE::TScopeLock EvaluateLock(ControlRig->GetEvaluateMutex());
438   Если (bExecute)
440     Объявляет — const bool bIsLODChange = !bControlRigRequiresInitialization && (BonesSerialNumber != LastBonesSerialNumberForCacheBones);
442     Если (ControlRig->IsConstructionModeEnabled() || (ControlRig->IsConstructionRequired() && (bControlRigRequiresInitialization || bIsLODChange)))
445       Вызывает UpdateGetAssetUserDataDelegate(ControlRig)
446       Вызывает ControlRig->Execute(FRigUnit_PrepareForExecution::EventName)
447       Записывает в bControlRigRequiresInitialization значение false
451   Объявляет — URigHierarchy* Hierarchy = ControlRig->GetHierarchy();
453   Вызывает ControlRigHierarchyMappings.UpdateInputOutputMappingIfRequired(ControlRig , Hierarchy , RequiredBones , InputBonesToTransfer , OutputBonesToTransfer , NodeMappingContainer , bTransferPoseInGlobalSpace , bResetInputPoseToInitial)
462   Если (bControlRigRequiresInitialization)
464     Если (bExecute)
468       Вызывает ControlRig->RequestInit()
469       Записывает в bControlRigRequiresInitialization значение false
473   Записывает в LastBonesSerialNumberForCacheBones значение BonesSerialNumber
475   Вызывает ControlRigHierarchyMappings.LinkToHierarchy(Hierarchy)
```

<a id="sym-34667"></a>

## FAnimNode_ControlRigBase::GetTargetClass

Plugins/Animation/ControlRig/Source/ControlRig/Private/AnimNode_ControlRigBase.cpp, строка 480 · function

```
UClass * FAnimNode_ControlRigBase::GetTargetClass() const
```

AST · строки 480–488

```
482 Если (UControlRig* ControlRig = GetControlRig())
484   Возвращает ControlRig->GetClass()
487 Возвращает nullptr
```

<a id="sym-34668"></a>

## FAnimNode_ControlRigBase::GetTargetAssetReference

Plugins/Animation/ControlRig/Source/ControlRig/Private/AnimNode_ControlRigBase.cpp, строка 490 · function

```
FControlRigAssetStrongReference FAnimNode_ControlRigBase::GetTargetAssetReference() const
```

AST · строки 490–498

```
492 Если (UControlRig* ControlRig = GetControlRig())
494   Возвращает ControlRig->GetAssetReference()
497 Возвращает nullptr
```

<a id="sym-34669"></a>

## FAnimNode_ControlRigBase::QueueControlRigDrawInstructions

Plugins/Animation/ControlRig/Source/ControlRig/Private/AnimNode_ControlRigBase.cpp, строка 500 · function

```
void FAnimNode_ControlRigBase::QueueControlRigDrawInstructions(UControlRig * ControlRig,FAnimInstanceProxy * Proxy) const
```

AST · строки 500–558

```
502 Вызывает ensure(ControlRig)
503 Вызывает ensure(Proxy)
505 Если (ControlRig && Proxy)
507   Перебор — for (const FRigVMDrawInstruction& Instruction : ControlRig->GetDrawInterface())
509     Если (!Instruction.IsValid())
511       Переходит к следующей итерации — continue;
514     Объявляет — FTransform InstructionTransform = Instruction.Transform * Proxy->GetComponentTransform();
515     Выбор ветви — switch (Instruction.PrimitiveType)
517       Ветка ERigVMDrawSettings::Points
519         Перебор — for (const FVector& Point : Instruction.Positions)
521           Вызывает Proxy->AnimDrawDebugPoint(InstructionTransform.TransformPosition(Point), Instruction.Thickness, Instruction.Color.ToFColor(true), false, Instruction.Lifetime, Instruction.DepthPriority)
523         Выходит из ближайшего цикла или switch — break;
525       Ветка ERigVMDrawSettings::Lines
527         Объявляет — const TArray<FVector>& Points = Instruction.Positions;
529         Цикл — for (int32 PointIndex = 0; PointIndex < Points.Num() - 1; PointIndex += 2)
531           Вызывает Proxy->AnimDrawDebugLine(InstructionTransform.TransformPosition(Points[PointIndex]), InstructionTransform.TransformPosition(Points[PointIndex + 1]), Instruction.Color.ToFColor(true), false, Instruction.Lifetime, Instruction.Thickness, Instruction.DepthPriority)
533         Выходит из ближайшего цикла или switch — break;
535       Ветка ERigVMDrawSettings::LineStrip
537         Объявляет — const TArray<FVector>& Points = Instruction.Positions;
539         Цикл — for (int32 PointIndex = 0; PointIndex < Points.Num() - 1; PointIndex++)
541           Вызывает Proxy->AnimDrawDebugLine(InstructionTransform.TransformPosition(Points[PointIndex]), InstructionTransform.TransformPosition(Points[PointIndex + 1]), Instruction.Color.ToFColor(true), false, Instruction.Lifetime, Instruction.Thickness, Instruction.DepthPriority)
543         Выходит из ближайшего цикла или switch — break;
546       Ветка ERigVMDrawSettings::DynamicMesh
549         Выходит из ближайшего цикла или switch — break;
551       Ветка default
553         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-34670"></a>

## FAnimNode_ControlRigBase::UpdateGetAssetUserDataDelegate

Plugins/Animation/ControlRig/Source/ControlRig/Private/AnimNode_ControlRigBase.cpp, строка 560 · function

```
void FAnimNode_ControlRigBase::UpdateGetAssetUserDataDelegate(UControlRig * InControlRig) const
```

AST · строки 560–589

```
562 Если (!IsInGameThread())
564   Завершает вызов без значения
567 Если (GetAssetUserData().IsEmpty() || !WeakAnimInstanceObject.IsValid())
569   Вызывает InControlRig->GetExternalAssetUserDataDelegate.Unbind()
570   Завершает вызов без значения
576 Объявляет — TWeakObjectPtr<const UAnimInstance> LocalWeakAnimInstance = WeakAnimInstanceObject;
577 Записывает в InControlRig->GetExternalAssetUserDataDelegate значение UControlRig::FGetExternalAssetUserData::CreateLambda([InControlRig, LocalWeakAnimInstance, this] { if(LocalWeakAnimInstance.IsValid()) { return this->GetAssetUserData(); } if(IsValid(InControlRig)) { InControlRig->GetExternalAssetUserDataDelegate.Unbind(); } return TArray<TObjectPtr<UAssetUserData>>(); })
```

<a id="sym-34671"></a>

## FAnimNode_ControlRigBase::UpdateGetAssetUserDataDelegate::__anon8a50f70c0302

Plugins/Animation/ControlRig/Source/ControlRig/Private/AnimNode_ControlRigBase.cpp, строка 578 · function

```
FAnimNode_ControlRigBase::UpdateGetAssetUserDataDelegate::__anon8a50f70c0302
```

Лямбда AST · строки 578–588

```
577 Захват лямбды — [InControlRig, LocalWeakAnimInstance, this]
579 Если (LocalWeakAnimInstance.IsValid())
581   Возвращает this->GetAssetUserData()
583 Если (IsValid(InControlRig))
585   Вызывает InControlRig->GetExternalAssetUserDataDelegate.Unbind()
587 Возвращает TArray<TObjectPtr<UAssetUserData>>()
```

<a id="sym-34672"></a>

## FAnimNode_ControlRig_ExternalSource::FAnimNode_ControlRig_ExternalSource

Plugins/Animation/ControlRig/Source/ControlRig/Private/AnimNode_ControlRig_ExternalSource.cpp, строка 8 · function

```
FAnimNode_ControlRig_ExternalSource::FAnimNode_ControlRig_ExternalSource()
```

Выполняет присваивание bControlRigRequiresInitialization из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 8–11

```
10 Записывает в bControlRigRequiresInitialization значение false
```

<a id="sym-34673"></a>

## FAnimNode_ControlRig_ExternalSource::SetControlRig

Plugins/Animation/ControlRig/Source/ControlRig/Private/AnimNode_ControlRig_ExternalSource.cpp, строка 13 · function

```
void FAnimNode_ControlRig_ExternalSource::SetControlRig(UControlRig * InControlRig)
```

Выполняет присваивание ControlRig из InControlRig. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 13–17

```
15 Записывает в ControlRig значение InControlRig
```

<a id="sym-34674"></a>

## FAnimNode_ControlRig_ExternalSource::GetControlRig

Plugins/Animation/ControlRig/Source/ControlRig/Private/AnimNode_ControlRig_ExternalSource.cpp, строка 19 · function

```
UControlRig * FAnimNode_ControlRig_ExternalSource::GetControlRig() const
```

AST · строки 19–22

```
21 Возвращает (ControlRig.IsValid()? ControlRig.Get() : nullptr)
```

<a id="sym-34675"></a>

## FAnimNode_ControlRig_ExternalSource::GetControlRigClass

Plugins/Animation/ControlRig/Source/ControlRig/Private/AnimNode_ControlRig_ExternalSource.cpp, строка 24 · function

```
TSubclassOf<UControlRig> FAnimNode_ControlRig_ExternalSource::GetControlRigClass() const
```

AST · строки 24–31

```
26 Если (UControlRig* CR = GetControlRig())
28   Возвращает CR->GetClass()
30 Возвращает nullptr
```

<a id="sym-34676"></a>

## FAnimNode_ControlRig_ExternalSource::GetControlRigAssetReference

Plugins/Animation/ControlRig/Source/ControlRig/Private/AnimNode_ControlRig_ExternalSource.cpp, строка 33 · function

```
FControlRigAssetStrongReference FAnimNode_ControlRig_ExternalSource::GetControlRigAssetReference() const
```

AST · строки 33–40

```
35 Если (UControlRig* CR = GetControlRig())
37   Возвращает CR->GetAssetReference()
39 Возвращает FControlRigAssetStrongReference()
```

<a id="sym-34677"></a>

## FAnimNode_ControlRig_ExternalSource::Initialize_AnyThread

Plugins/Animation/ControlRig/Source/ControlRig/Private/AnimNode_ControlRig_ExternalSource.cpp, строка 42 · function

```
void FAnimNode_ControlRig_ExternalSource::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

AST · строки 42–55

```
44 Вызывает FAnimNode_ControlRigBase::Initialize_AnyThread(Context)
46 Если (ControlRig.IsValid())
49   Вызывает SetTargetInstance(ControlRig.Get())
51 Иначе
53   Вызывает SetTargetInstance(nullptr)
```

<a id="sym-34678"></a>

## UAnimNodeControlRigLibrary::ConvertToControlRig

Plugins/Animation/ControlRig/Source/ControlRig/Private/AnimNode_ControlRig_Library.cpp, строка 7 · function

```
FControlRigReference UAnimNodeControlRigLibrary::ConvertToControlRig(const FAnimNodeReference & Node,EAnimNodeReferenceConversionResult & Result)
```

AST · строки 7–10

```
9 Возвращает FAnimNodeReference::ConvertToType<FControlRigReference>(Node, Result)
```

<a id="sym-34679"></a>

## UAnimNodeControlRigLibrary::SetControlRigClass

Plugins/Animation/ControlRig/Source/ControlRig/Private/AnimNode_ControlRig_Library.cpp, строка 12 · function

```
FControlRigReference UAnimNodeControlRigLibrary::SetControlRigClass(const FControlRigReference & Node,TSubclassOf<UControlRig> ControlRigClass)
```

AST · строки 12–22

```
14 Вызывает Node.CallAnimNodeFunction<FAnimNode_ControlRig>( TEXT("SetSequence"), [ControlRigClass](FAnimNode_ControlRig& InControlRigNode) { InControlRigNode.SetControlRigClass(ControlRigClass); })
21 Возвращает Node
```

<a id="sym-34680"></a>

## UAnimNodeControlRigLibrary::SetControlRigClass::__anonead581e50102

Plugins/Animation/ControlRig/Source/ControlRig/Private/AnimNode_ControlRig_Library.cpp, строка 17 · function

```
UAnimNodeControlRigLibrary::SetControlRigClass::__anonead581e50102(FAnimNode_ControlRig& InControlRigNode)
```

Лямбда AST · строки 17–19

```
16 Захват лямбды — [ControlRigClass]
18 Вызывает InControlRigNode.SetControlRigClass(ControlRigClass)
```

<a id="sym-34681"></a>

## UE::ControlRig::FControlRigCommandChange::StoreUndo

Plugins/Animation/ControlRig/Source/ControlRig/Private/Commands/ControlRigCommandChange.cpp, строка 13 · function

```
void UE::ControlRig::FControlRigCommandChange::StoreUndo(UObject * Object,TUniquePtr<FControlRigCommandChange> Change,const FText & Description)
```

AST · строки 13–22

```
15 Ветка препроцессора — #if WITH_EDITOR
16   Если (GUndo && Object && Change)
18     Объявляет — const FScopedTransaction Transaction(Description);
19     Вызывает GUndo->StoreUndo(Object, MoveTemp(Change))
```

<a id="sym-34682"></a>

## UE::ControlRig::FControlRigCommandChange::ToString

Plugins/Animation/ControlRig/Source/ControlRig/Private/Commands/ControlRigCommandChange.h, строка 17 · function

```
FString UE::ControlRig::FControlRigCommandChange::ToString() const
```

Возвращает результат TEXT с аргументами "ControlRigCommand". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает TEXT("ControlRigCommand")
```

<a id="sym-34683"></a>

## UE::ControlRig::FControlRigCommandChange::StoreUndo

Plugins/Animation/ControlRig/Source/ControlRig/Private/Commands/ControlRigCommandChange.h, строка 20 · prototype

```
void UE::ControlRig::FControlRigCommandChange::StoreUndo(UObject * Object,TUniquePtr<FControlRigCommandChange> Change,const FText & Description=FText::GetEmpty ())
```

[Разбор связанной реализации](symbols-0035.md#sym-34681)

Комментарий исходника

```
Adds the command to the undo buffer.
```

<a id="sym-34684"></a>

## UE::ControlRig::ElementSelectionDetail::CombineData

Plugins/Animation/ControlRig/Source/ControlRig/Private/Commands/ElementSelectionCommand.cpp, строка 15 · function

```
requires std::is_invocable_r_v<bool,TConvertSelectionState,bool> void UE::ControlRig::ElementSelectionDetail::CombineData(const FElementSelectionArray & InChanges,URigHierarchyController & InController,TConvertSelectionState && InConvertSelectionState)
```

AST · строки 15–26

```
20 Перебор — for (const FElementSelectionData& ChangeData : InChanges)
22   Объявляет — const bool bIsSelected = InConvertSelectionState(ChangeData.bSelect);
23   Объявляет — constexpr bool bClearSelection = false, bSetupUndo = false;
24   Вызывает InController.SelectHierarchyKey(ChangeData.Key, bIsSelected, bClearSelection, bSetupUndo)
```

<a id="sym-34685"></a>

## UE::ControlRig::ElementSelectionDetail::GetController

Plugins/Animation/ControlRig/Source/ControlRig/Private/Commands/ElementSelectionCommand.cpp, строка 28 · function

```
URigHierarchyController * UE::ControlRig::ElementSelectionDetail::GetController(UObject * InUndoObject)
```

AST · строки 28–33

```
30 Объявляет — URigHierarchy* Hierarchy = Cast<URigHierarchy>(InUndoObject);
31 Объявляет — URigHierarchyController* Controller = Hierarchy ? Hierarchy->GetController() : nullptr;
32 Возвращает Controller
```

<a id="sym-34686"></a>

## UE::ControlRig::FElementSelectionCommand::Apply

Plugins/Animation/ControlRig/Source/ControlRig/Private/Commands/ElementSelectionCommand.cpp, строка 36 · function

```
void UE::ControlRig::FElementSelectionCommand::Apply(UObject * Object)
```

AST · строки 36–44

```
38 Если (URigHierarchyController* Controller = ElementSelectionDetail::GetController(Object))
40   Вызывает ElementSelectionDetail::CombineData(Changes, *Controller, [](bool bSelectionStateWhenApplying) { return bSelectionStateWhenApplying; } )
```

<a id="sym-34687"></a>

## UE::ControlRig::FElementSelectionCommand::Apply::__anon0ccf07540102

Plugins/Animation/ControlRig/Source/ControlRig/Private/Commands/ElementSelectionCommand.cpp, строка 41 · function

```
UE::ControlRig::FElementSelectionCommand::Apply::__anon0ccf07540102(bool bSelectionStateWhenApplying)
```

Лямбда AST · строки 41–41

```
41 Захват лямбды — []
41 Возвращает bSelectionStateWhenApplying
```

<a id="sym-34688"></a>

## UE::ControlRig::FElementSelectionCommand::Revert

Plugins/Animation/ControlRig/Source/ControlRig/Private/Commands/ElementSelectionCommand.cpp, строка 46 · function

```
void UE::ControlRig::FElementSelectionCommand::Revert(UObject * Object)
```

AST · строки 46–54

```
48 Если (URigHierarchyController* Controller = ElementSelectionDetail::GetController(Object))
50   Вызывает ElementSelectionDetail::CombineData(Changes, *Controller, [](bool bSelectionStateWhenApplying) { return !bSelectionStateWhenApplying; } )
```

<a id="sym-34689"></a>

## UE::ControlRig::FElementSelectionCommand::Revert::__anon0ccf07540202

Plugins/Animation/ControlRig/Source/ControlRig/Private/Commands/ElementSelectionCommand.cpp, строка 51 · function

```
UE::ControlRig::FElementSelectionCommand::Revert::__anon0ccf07540202(bool bSelectionStateWhenApplying)
```

Лямбда AST · строки 51–51

```
51 Захват лямбды — []
51 Возвращает !bSelectionStateWhenApplying
```

<a id="sym-34690"></a>

## UE::ControlRig::FElementSelectionData::FElementSelectionData

Plugins/Animation/ControlRig/Source/ControlRig/Private/Commands/ElementSelectionCommand.h, строка 20 · function

```
UE::ControlRig::FElementSelectionData::FElementSelectionData(const FRigHierarchyKey & Key,bool bSelect)
```

AST · строки 20–20

```
20 Инициализирует — : Key(Key) , bSelect(bSelect)
20 Пустое тело функции.
```

<a id="sym-34691"></a>

## UE::ControlRig::FElementSelectionCommand::FElementSelectionCommand

Plugins/Animation/ControlRig/Source/ControlRig/Private/Commands/ElementSelectionCommand.h, строка 31 · function

```
UE::ControlRig::FElementSelectionCommand::FElementSelectionCommand(FElementSelectionArray InChanges)
```

AST · строки 31–31

```
31 Инициализирует — : Changes(MoveTemp(InChanges))
31 Пустое тело функции.
```

<a id="sym-34692"></a>

## UE::ControlRig::FElementSelectionCommand::FElementSelectionCommand

Plugins/Animation/ControlRig/Source/ControlRig/Private/Commands/ElementSelectionCommand.h, строка 32 · function

```
UE::ControlRig::FElementSelectionCommand::FElementSelectionCommand(const FElementSelectionData & InSingleData)
```

AST · строки 32–34

```
33 Инициализирует — : FElementSelectionCommand(FElementSelectionArray( { InSingleData }))
34 Пустое тело функции.
```

<a id="sym-34693"></a>

## UE::ControlRig::FElementSelectionCommand::Apply

Plugins/Animation/ControlRig/Source/ControlRig/Private/Commands/ElementSelectionCommand.h, строка 37 · prototype

```
void UE::ControlRig::FElementSelectionCommand::Apply(UObject * Object)
```

[Разбор связанной реализации](symbols-0035.md#sym-34686)

Комментарий исходника

```
~ Begin FChange Interface
```

<a id="sym-34694"></a>

## UE::ControlRig::FElementSelectionCommand::Revert

Plugins/Animation/ControlRig/Source/ControlRig/Private/Commands/ElementSelectionCommand.h, строка 38 · prototype

```
void UE::ControlRig::FElementSelectionCommand::Revert(UObject * Object)
```

[Разбор связанной реализации](symbols-0035.md#sym-34688)

<a id="sym-34695"></a>

## UE::Private::IsRigNotifying

Plugins/Animation/ControlRig/Source/ControlRig/Private/Constraints/ControlRigTransformableHandle.cpp, строка 29 · function

```
bool UE::Private::IsRigNotifying(const UControlRig * InControlRig)
```

AST · строки 29–32

```
31 Возвращает InControlRig ? NotifyingRigs.Contains(InControlRig) : false
```

<a id="sym-34696"></a>

## UE::Private::FControlPoseChangedNotifier::FControlPoseChangedNotifier

Plugins/Animation/ControlRig/Source/ControlRig/Private/Constraints/ControlRigTransformableHandle.cpp, строка 39 · function

```
UE::Private::FControlPoseChangedNotifier::FControlPoseChangedNotifier(const URigHierarchy * InHierarchy,const FRigControlElement * InControl,const USceneComponent * InComponent)
```

AST · строки 39–48

```
40 Инициализирует — : Hierarchy(InHierarchy) , Control(InControl) , Component(InComponent)
44 Если (IsValid())
46   Записывает в PoseVersion значение Hierarchy->GetPoseVersion(Control)
```

<a id="sym-34697"></a>

## UE::Private::FControlPoseChangedNotifier::~FControlPoseChangedNotifier

Plugins/Animation/ControlRig/Source/ControlRig/Private/Constraints/ControlRigTransformableHandle.cpp, строка 50 · function

```
UE::Private::FControlPoseChangedNotifier::~FControlPoseChangedNotifier()
```

AST · строки 50–56

```
52 Если (IsValid() && Hierarchy->GetPoseVersion(Control) != PoseVersion)
54   Вызывает TransformableHandleUtils::MarkComponentForEvaluation(Component)
```

<a id="sym-34698"></a>

## UE::Private::FControlPoseChangedNotifier::IsValid

Plugins/Animation/ControlRig/Source/ControlRig/Private/Constraints/ControlRigTransformableHandle.cpp, строка 60 · function

```
bool UE::Private::FControlPoseChangedNotifier::IsValid() const
```

AST · строки 60–63

```
62 Возвращает Hierarchy && Control && Component && TransformableHandleUtils::SkipTicking()
```

<a id="sym-34699"></a>

## UE::Private::FixModularRigControlName

Plugins/Animation/ControlRig/Source/ControlRig/Private/Constraints/ControlRigTransformableHandle.cpp, строка 71 · function

```
void UE::Private::FixModularRigControlName(UControlRig * InControlRig,UTransformableControlHandle * InOutHandle)
```

AST · строки 71–84

```
73 Если (UModularRig* ModularRig = Cast<UModularRig>(InControlRig))
75   Если (const FRigControlElement* Control = ModularRig->FindControl(InOutHandle->ControlName))
77     Объявляет — const FName& ControlName = Control->GetFName();
78     Если (ControlName != InOutHandle->ControlName)
80       Записывает в InOutHandle->ControlName значение ControlName
```

<a id="sym-34700"></a>

## UTransformableControlHandle::~UTransformableControlHandle

Plugins/Animation/ControlRig/Source/ControlRig/Private/Constraints/ControlRigTransformableHandle.cpp, строка 91 · function

```
UTransformableControlHandle::~UTransformableControlHandle()
```

Передаёт управление UnregisterDelegates без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 91–94

```
93 Вызывает UnregisterDelegates()
```

<a id="sym-34701"></a>

## UTransformableControlHandle::PostLoad

Plugins/Animation/ControlRig/Source/ControlRig/Private/Constraints/ControlRigTransformableHandle.cpp, строка 96 · function

```
void UTransformableControlHandle::PostLoad()
```

AST · строки 96–100

```
98 Вызывает Super::PostLoad()
99 Вызывает RegisterDelegates()
```

<a id="sym-34702"></a>

## UTransformableControlHandle::IsValid

Plugins/Animation/ControlRig/Source/ControlRig/Private/Constraints/ControlRigTransformableHandle.cpp, строка 102 · function

```
bool UTransformableControlHandle::IsValid(const bool bDeepCheck) const
```

AST · строки 102–125

```
104 Если (!ControlRig.IsValid() || ControlName == NAME_None)
106   Возвращает false
109 Объявляет — const FRigControlElement* ControlElement = ControlRig->FindControl(ControlName);
110 Если (!ControlElement)
112   Возвращает false
115 Если (bDeepCheck)
117   Объявляет — const USceneComponent* BoundComponent = GetBoundComponent();
118   Если (!BoundComponent)
120     Возвращает false
124 Возвращает true
```

<a id="sym-34703"></a>

## UTransformableControlHandle::PreEvaluate

Plugins/Animation/ControlRig/Source/ControlRig/Private/Constraints/ControlRigTransformableHandle.cpp, строка 127 · function

```
void UTransformableControlHandle::PreEvaluate(const bool bTick) const
```

AST · строки 127–164

```
129 Если (!ControlRig.IsValid() || ControlRig->IsEvaluating())
131   Завершает вызов без значения
134 Если (ControlRig->IsAdditive())
136   Если (UE::Private::IsRigNotifying(ControlRig.Get()))
138     Завершает вызов без значения
141   Если (const USkeletalMeshComponent* SkeletalMeshComponent = GetSkeletalMesh())
143     Если (!SkeletalMeshComponent->PoseTickedThisFrame())
145       Возвращает TickTarget()
150 Если (TransformableHandleUtils::SkipTicking())
153   Вызывает TransformableHandleUtils::EvaluateComponent(GetSkeletalMesh(), GetEvaluationTask())
154   Завершает вызов без значения
157 Если (!bTick)
159   Возвращает ControlRig->Evaluate_AnyThread()
163 Вызывает TickTarget()
```

<a id="sym-34704"></a>

## UTransformableControlHandle::TickTarget

Plugins/Animation/ControlRig/Source/ControlRig/Private/Constraints/ControlRigTransformableHandle.cpp, строка 166 · function

```
void UTransformableControlHandle::TickTarget() const
```

AST · строки 166–194

```
168 Если (!ControlRig.IsValid())
170   Завершает вызов без значения
173 Если (ControlRig->IsAdditive() && UE::Private::IsRigNotifying(ControlRig.Get()))
175   Завершает вызов без значения
178 Если (USkeletalMeshComponent* SkeletalMeshComponent = GetSkeletalMesh())
180   Если (TransformableHandleUtils::SkipTicking())
182     Вызывает TransformableHandleUtils::EvaluateComponent( GetSkeletalMesh() )
183     Завершает вызов без значения
186   Возвращает TransformableHandleUtils::TickDependantComponents(SkeletalMeshComponent)
189 Если (UControlRigComponent* ControlRigComponent = GetControlRigComponent())
192   Вызывает ControlRigComponent->Update()
```

<a id="sym-34705"></a>

## UTransformableControlHandle::SetGlobalTransform

Plugins/Animation/ControlRig/Source/ControlRig/Private/Constraints/ControlRigTransformableHandle.cpp, строка 198 · function

```
void UTransformableControlHandle::SetGlobalTransform(const FTransform & InGlobal) const
```

AST · строки 198–227

```
200 Объявляет — const FRigControlElement* ControlElement = GetControlElement();
201 Если (!ControlElement)
203   Завершает вызов без значения
206 Объявляет — const USceneComponent* BoundComponent = GetBoundComponent();
207 Если (!BoundComponent)
209   Завершает вызов без значения
212 Объявляет — const FTransform ComponentTransform = TransformableHandleUtils::SkipTicking() ? TransformableHandleUtils::GetGlobalTransform(BoundComponent, NAME_None) : BoundComponent->GetComponentTransform();
216 Объявляет — static const FRigControlModifiedContext Context(EControlRigSetKey::Never);
217 Объявляет — static constexpr bool bNotify = false, bSetupUndo = false, bPrintPython = false, bFixEulerFlips = false;
220 Объявляет — UE::Private::FControlPoseChangedNotifier Notifier(ControlRig->GetHierarchy(), ControlElement, BoundComponent);
223 Объявляет — const FRigElementKey& ControlKey = ControlElement->GetKey();
224 Вызывает ControlRig->SetControlGlobalTransform(ControlKey.Name, InGlobal.GetRelativeTransform(ComponentTransform), bNotify, Context, bSetupUndo, bPrintPython, bFixEulerFlips)
```

<a id="sym-34706"></a>

## UTransformableControlHandle::SetLocalTransform

Plugins/Animation/ControlRig/Source/ControlRig/Private/Constraints/ControlRigTransformableHandle.cpp, строка 229 · function

```
void UTransformableControlHandle::SetLocalTransform(const FTransform & InLocal) const
```

AST · строки 229–245

```
231 Объявляет — const FRigControlElement* ControlElement = GetControlElement();
232 Если (!ControlElement)
234   Завершает вызов без значения
237 Объявляет — URigHierarchy* Hierarchy = ControlRig->GetHierarchy();
238 Объявляет — const FRigElementKey& ControlKey = ControlElement->GetKey();
239 Объявляет — const int32 CtrlIndex = Hierarchy->GetIndex(ControlKey);
242 Объявляет — UE::Private::FControlPoseChangedNotifier Notifier(ControlRig->GetHierarchy(), ControlElement, GetSkeletalMesh());
243 Вызывает Hierarchy->SetLocalTransform(CtrlIndex, InLocal)
```

<a id="sym-34707"></a>

## UTransformableControlHandle::GetGlobalTransform

Plugins/Animation/ControlRig/Source/ControlRig/Private/Constraints/ControlRigTransformableHandle.cpp, строка 249 · function

```
FTransform UTransformableControlHandle::GetGlobalTransform() const
```

AST · строки 249–284

```
251 Объявляет — const FRigControlElement* ControlElement = GetControlElement();
252 Если (!ControlElement)
254   Возвращает FTransform::Identity
257 Объявляет — USceneComponent* BoundComponent = GetBoundComponent();
258 Если (!BoundComponent)
260   Возвращает FTransform::Identity
263 Объявляет — const FTransform& ComponentTransform = BoundComponent->GetComponentTransform();
264 Если (TransformableHandleUtils::SkipTicking())
266   Если (USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(BoundComponent))
268     Если (!ControlRig->IsEvaluating())
270       Объявляет — const UE::Anim::FAnimationEvaluator& Evaluator = TransformableHandleUtils::EvaluateComponent( SkeletalMeshComponent, GetEvaluationTask() );
271       Если (BoundComponent->GetAttachParent())
273         Возвращает Cache * Evaluator.GetGlobalTransform(NAME_None)
276     Возвращает Cache * ComponentTransform
280 Объявляет — const FRigElementKey& ControlKey = ControlElement->GetKey();
281 Объявляет — const URigHierarchy* Hierarchy = ControlRig->GetHierarchy();
282 Объявляет — const int32 CtrlIndex = Hierarchy->GetIndex(ControlKey);
283 Возвращает Hierarchy->GetGlobalTransform(CtrlIndex) * ComponentTransform
```

<a id="sym-34708"></a>

## UTransformableControlHandle::GetLocalTransform

Plugins/Animation/ControlRig/Source/ControlRig/Private/Constraints/ControlRigTransformableHandle.cpp, строка 286 · function

```
FTransform UTransformableControlHandle::GetLocalTransform() const
```

AST · строки 286–304

```
288 Объявляет — const FRigControlElement* ControlElement = GetControlElement();
289 Если (!ControlElement)
291   Возвращает FTransform::Identity
294 Если (ControlRig->IsAdditive())
296   Возвращает ControlRig->GetControlLocalTransform(ControlName)
299 Объявляет — const FRigElementKey& ControlKey = ControlElement->GetKey();
300 Объявляет — const URigHierarchy* Hierarchy = ControlRig->GetHierarchy();
301 Объявляет — const int32 CtrlIndex = Hierarchy->GetIndex(ControlKey);
303 Возвращает Hierarchy->GetLocalTransform(CtrlIndex)
```

<a id="sym-34709"></a>

## UTransformableControlHandle::GetPrerequisiteObject

Plugins/Animation/ControlRig/Source/ControlRig/Private/Constraints/ControlRigTransformableHandle.cpp, строка 306 · function

```
UObject * UTransformableControlHandle::GetPrerequisiteObject() const
```

Возвращает результат GetBoundComponent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 306–309

```
308 Возвращает GetBoundComponent()
```

<a id="sym-34710"></a>

## UTransformableControlHandle::GetTickFunction

Plugins/Animation/ControlRig/Source/ControlRig/Private/Constraints/ControlRigTransformableHandle.cpp, строка 311 · function

```
FTickFunction * UTransformableControlHandle::GetTickFunction() const
```

AST · строки 311–315

```
313 Объявляет — USceneComponent* BoundComponent = GetBoundComponent();
314 Возвращает BoundComponent ? &BoundComponent->PrimaryComponentTick : nullptr
```

<a id="sym-34711"></a>

## UTransformableControlHandle::ComputeHash

Plugins/Animation/ControlRig/Source/ControlRig/Private/Constraints/ControlRigTransformableHandle.cpp, строка 317 · function

```
uint32 UTransformableControlHandle::ComputeHash(const UControlRig * InControlRig,const FName & InControlName)
```

AST · строки 317–320

```
319 Возвращает HashCombine(GetTypeHash(InControlRig), GetTypeHash(InControlName))
```

<a id="sym-34712"></a>

## UTransformableControlHandle::GetHash

Plugins/Animation/ControlRig/Source/ControlRig/Private/Constraints/ControlRigTransformableHandle.cpp, строка 322 · function

```
uint32 UTransformableControlHandle::GetHash() const
```

AST · строки 322–329

```
324 Если (ControlRig.IsValid() && ControlName != NAME_None)
326   Возвращает ComputeHash(ControlRig.Get(), ControlName)
328 Возвращает 0
```

<a id="sym-34713"></a>

## UTransformableControlHandle::GetTarget

Plugins/Animation/ControlRig/Source/ControlRig/Private/Constraints/ControlRigTransformableHandle.cpp, строка 331 · function

```
TWeakObjectPtr<UObject> UTransformableControlHandle::GetTarget() const
```

Возвращает результат GetBoundComponent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 331–334

```
333 Возвращает GetBoundComponent()
```

<a id="sym-34714"></a>

## UTransformableControlHandle::GetBoundComponent

Plugins/Animation/ControlRig/Source/ControlRig/Private/Constraints/ControlRigTransformableHandle.cpp, строка 336 · function

```
USceneComponent * UTransformableControlHandle::GetBoundComponent() const
```

AST · строки 336–343

```
338 Если (USkeletalMeshComponent* SkeletalMeshComponent = GetSkeletalMesh())
340   Возвращает SkeletalMeshComponent
342 Возвращает GetControlRigComponent()
```

<a id="sym-34715"></a>

## UTransformableControlHandle::GetSkeletalMesh

Plugins/Animation/ControlRig/Source/ControlRig/Private/Constraints/ControlRigTransformableHandle.cpp, строка 345 · function

```
USkeletalMeshComponent * UTransformableControlHandle::GetSkeletalMesh() const
```

AST · строки 345–349

```
347 Объявляет — const TSharedPtr<IControlRigObjectBinding> ObjectBinding = ControlRig.IsValid() ? ControlRig->GetObjectBinding() : nullptr;
348 Возвращает ObjectBinding ? Cast<USkeletalMeshComponent>(ObjectBinding->GetBoundObject()) : nullptr
```

<a id="sym-34716"></a>

## UTransformableControlHandle::GetControlRigComponent

Plugins/Animation/ControlRig/Source/ControlRig/Private/Constraints/ControlRigTransformableHandle.cpp, строка 351 · function

```
UControlRigComponent * UTransformableControlHandle::GetControlRigComponent() const
```

AST · строки 351–355

```
353 Объявляет — const TSharedPtr<IControlRigObjectBinding> ObjectBinding = ControlRig.IsValid() ? ControlRig->GetObjectBinding() : nullptr;
354 Возвращает ObjectBinding ? Cast<UControlRigComponent>(ObjectBinding->GetBoundObject()) : nullptr
```

<a id="sym-34717"></a>

## UTransformableControlHandle::HasIndirectDependencyWith

Plugins/Animation/ControlRig/Source/ControlRig/Private/Constraints/ControlRigTransformableHandle.cpp, строка 357 · function

```
bool UTransformableControlHandle::HasIndirectDependencyWith(const UTransformableHandle & InOther) const
```

AST · строки 357–414

```
359 Объявляет — const uint32 OtherHash = InOther.GetHash();
360 Если (OtherHash == 0 || OtherHash == GetHash())
362   Возвращает false
365 Объявляет — FRigControlElement* ControlElement = GetControlElement();
366 Если (!ControlElement)
368   Возвращает false
371 Объявляет — const UTransformableControlHandle* OtherCtrlHandle = InOther.IsValid() ? Cast<UTransformableControlHandle>(&InOther) : nullptr;
372 Объявляет — const FRigControlElement* OtherControlElement = OtherCtrlHandle ? OtherCtrlHandle->GetControlElement() : nullptr;
373 Если (!OtherCtrlHandle || !OtherControlElement || OtherCtrlHandle->ControlRig != ControlRig)
375   Возвращает false
379 Объявляет — const URigHierarchy* Hierarchy = ControlRig->GetHierarchy();
380 Объявляет — static constexpr bool bRecursive = true;
381 Объявляет — const FRigBaseElementParentArray& Parents = Hierarchy->GetParents(ControlElement, bRecursive);
382 Объявляет — const FRigBaseElementParentArray& OtherParents = Hierarchy->GetParents(OtherControlElement, bRecursive);
384 Объявляет — int32 Index = Parents.Num(), OtherIndex = OtherParents.Num();
385 Объявляет — auto HasCommonAncestor = [&Index, &Parents, &OtherIndex, &OtherParents, OtherControlElement, ControlElement]() { if (!Parents.IsEmpty() && !OtherParents.IsEmpty()) { FRigBaseElement* CommonAncestor = nullptr; while (Index > 0 && OtherIndex > 0 && Parents[Index-1] == OtherParents[OtherIndex-1]) { CommonAncestor = Parents[Index-1]; --Index; --OtherIndex; } return CommonAncestor != nullptr; } return false; };
402 Если (HasCommonAncestor() && Index != OtherIndex)
404   Возвращает OtherIndex < Index
408 Если (OtherControlElement->GetIndex() < ControlElement->GetIndex())
410   Возвращает true
413 Возвращает false
```

<a id="sym-34718"></a>

## UTransformableControlHandle::HasIndirectDependencyWith::__anon6b24b70a0102

Plugins/Animation/ControlRig/Source/ControlRig/Private/Constraints/ControlRigTransformableHandle.cpp, строка 386 · function

```
UTransformableControlHandle::HasIndirectDependencyWith::__anon6b24b70a0102()
```

Лямбда AST · строки 386–399

```
385 Захват лямбды — [&Index, &Parents, &OtherIndex, &OtherParents, OtherControlElement, ControlElement]
387 Если (!Parents.IsEmpty() && !OtherParents.IsEmpty())
389   Объявляет — FRigBaseElement* CommonAncestor = nullptr;
390   Цикл с условием — while (Index > 0 && OtherIndex > 0 && Parents[Index-1] == OtherParents[OtherIndex-1])
392     Записывает в CommonAncestor значение Parents[Index-1]
393     Операция — --Index
394     Операция — --OtherIndex
396   Возвращает CommonAncestor != nullptr
398 Возвращает false
```

<a id="sym-34719"></a>

## UTransformableControlHandle::HasDirectDependencyWith

Plugins/Animation/ControlRig/Source/ControlRig/Private/Constraints/ControlRigTransformableHandle.cpp, строка 416 · function

```
bool UTransformableControlHandle::HasDirectDependencyWith(const UTransformableHandle & InOther) const
```

AST · строки 416–547

```
418 Объявляет — const uint32 OtherHash = InOther.GetHash();
419 Если (OtherHash == 0)
421   Возвращает false
425 Если (const USceneComponent* BoundComponent = GetBoundComponent())
427   Если (GetTypeHash(BoundComponent) == OtherHash)
430     Возвращает true
433   Цикл — for (const USceneComponent* Comp=BoundComponent->GetAttachParent(); Comp!=nullptr; Comp=Comp->GetAttachParent() )
435     Объявляет — const uint32 AttachParentHash = GetTypeHash(Comp);
436     Если (AttachParentHash == OtherHash)
438       Возвращает true
443 Объявляет — FRigControlElement* ControlElement = GetControlElement();
444 Если (!ControlElement)
446   Возвращает false
449 Объявляет — UControlRig* ControlRigPtr = ControlRig.Get();
452 Объявляет — static constexpr bool bRecursive = true;
453 Объявляет — const URigHierarchy* Hierarchy = ControlRig->GetHierarchy();
454 Объявляет — const FRigBaseElementParentArray AllParents = Hierarchy->GetParents(ControlElement, bRecursive);
455 Объявляет — const bool bIsParent = AllParents.ContainsByPredicate([ControlRigPtr, OtherHash](const FRigBaseElement* Parent) { const uint32 ParentHash = ComputeHash(ControlRigPtr, Parent->GetFName()); return ParentHash == OtherHash; });
461 Если (bIsParent)
463   Возвращает true
467 Объявляет — const TArray<FRigControlElement*> AllControls = Hierarchy->GetControls();
468 Объявляет — const int32 IndexOfPossibleParent = AllControls.IndexOfByPredicate([ControlRigPtr, OtherHash](const FRigBaseElement* Parent) { const uint32 ChildHash = ComputeHash(ControlRigPtr, Parent->GetFName()); return ChildHash == OtherHash; });
474 Если (IndexOfPossibleParent != INDEX_NONE)
477   Объявляет — FRigControlElement* PossibleParent = AllControls[IndexOfPossibleParent];
479   Объявляет — auto CanCauseCycle = [ControlElement, PossibleParent](UControlRig* InControlRig, const URigHierarchy* InRigHierarchy) { if (InControlRig && InRigHierarchy) { #if WITH_EDITOR FRigDependenciesProviderForControlRig DependencyProvider(InControlRig); DependencyProvider.SetInteractiveDialogEnabled(true); return InRigHierarchy->CanCauseCycle(PossibleParent, ControlElement, DependencyProvider); #else return InRigHierarchy->CanCauseCycle(PossibleParent, ControlElement); #endif } return false; };
495   Если (UModularRig* ModularRig = Cast<UModularRig>(ControlRigPtr))
497     Объявляет — const FName ModuleName = Hierarchy->GetModuleFName(ControlElement->GetKey());
498     Объявляет — const FRigModuleInstance* ModuleInstance = ModuleName != NAME_None ? ModularRig->FindModule(ModuleName) : nullptr;
500     Объявляет — const FName ParentModuleName = Hierarchy->GetModuleFName(PossibleParent->GetKey());
501     Объявляет — const FRigModuleInstance* ParentModuleInstance = ParentModuleName != NAME_None ? ModularRig->FindModule(ParentModuleName) : nullptr;
503     Если (ModuleInstance && ParentModuleInstance)
505       Если (ModuleInstance == ParentModuleInstance)
508         Объявляет — UControlRig* ModuleRig = ModuleInstance->GetRig();
509         Объявляет — const URigHierarchy* ModuleHierarchy = ModuleRig ? ModuleRig->GetHierarchy() : nullptr;
511         Объявляет — const FRigBaseElementParentArray ParentParents = ModuleHierarchy->GetParents(PossibleParent, bRecursive);
512         Если (ParentParents.Contains(ControlElement))
515           Возвращает false
524       Иначе
526         Объявляет — FRigModuleInstance* ParentModule = ModuleInstance->CachedParentModule;
527         Цикл с условием — while (ParentModule)
529           Если (ParentModule == ParentModuleInstance)
531             Возвращает true
533           Записывает в ParentModule значение ParentModule->CachedParentModule
540   Если (CanCauseCycle(ControlRigPtr, Hierarchy))
542     Возвращает true
546 Возвращает false
```

<a id="sym-34720"></a>

## UTransformableControlHandle::HasDirectDependencyWith::__anon6b24b70a0202

Plugins/Animation/ControlRig/Source/ControlRig/Private/Constraints/ControlRigTransformableHandle.cpp, строка 456 · function

```
UTransformableControlHandle::HasDirectDependencyWith::__anon6b24b70a0202(const FRigBaseElement* Parent)
```

Лямбда AST · строки 456–459

```
455 Захват лямбды — [ControlRigPtr, OtherHash]
457 Объявляет — const uint32 ParentHash = ComputeHash(ControlRigPtr, Parent->GetFName());
458 Возвращает ParentHash == OtherHash
```

<a id="sym-34721"></a>

## UTransformableControlHandle::HasDirectDependencyWith::__anon6b24b70a0302

Plugins/Animation/ControlRig/Source/ControlRig/Private/Constraints/ControlRigTransformableHandle.cpp, строка 469 · function

```
UTransformableControlHandle::HasDirectDependencyWith::__anon6b24b70a0302(const FRigBaseElement* Parent)
```

Лямбда AST · строки 469–472

```
468 Захват лямбды — [ControlRigPtr, OtherHash]
470 Объявляет — const uint32 ChildHash = ComputeHash(ControlRigPtr, Parent->GetFName());
471 Возвращает ChildHash == OtherHash
```

<a id="sym-34722"></a>

## UTransformableControlHandle::HasDirectDependencyWith::__anon6b24b70a0402

Plugins/Animation/ControlRig/Source/ControlRig/Private/Constraints/ControlRigTransformableHandle.cpp, строка 480 · function

```
UTransformableControlHandle::HasDirectDependencyWith::__anon6b24b70a0402(UControlRig* InControlRig, const URigHierarchy* InRigHierarchy)
```

Лямбда AST · строки 480–492

```
479 Захват лямбды — [ControlElement, PossibleParent]
481 Если (InControlRig && InRigHierarchy)
483   Ветка препроцессора — #if WITH_EDITOR
484     Объявляет — FRigDependenciesProviderForControlRig DependencyProvider(InControlRig);
485     Вызывает DependencyProvider.SetInteractiveDialogEnabled(true)
486     Возвращает InRigHierarchy->CanCauseCycle(PossibleParent, ControlElement, DependencyProvider)
487     Ветка препроцессора — #else
488       Возвращает InRigHierarchy->CanCauseCycle(PossibleParent, ControlElement)
491 Возвращает false
```

<a id="sym-34723"></a>

## UTransformableControlHandle::GetPrimaryPrerequisite

Plugins/Animation/ControlRig/Source/ControlRig/Private/Constraints/ControlRigTransformableHandle.cpp, строка 550 · function

```
FTickPrerequisite UTransformableControlHandle::GetPrimaryPrerequisite(const bool bAllowThis) const
```

AST · строки 550–562

```
552 Если (bAllowThis)
554   Если (FTickFunction* TickFunction = GetTickFunction())
556     Возвращает FTickPrerequisite(GetBoundComponent(), *TickFunction)
560 Объявляет — static const FTickPrerequisite DummyPrerex;
561 Возвращает DummyPrerex
```

<a id="sym-34724"></a>

## UTransformableControlHandle::GetControlElement

Plugins/Animation/ControlRig/Source/ControlRig/Private/Constraints/ControlRigTransformableHandle.cpp, строка 564 · function

```
FRigControlElement * UTransformableControlHandle::GetControlElement() const
```

AST · строки 564–572

```
566 Если (!ControlRig.IsValid() || ControlName == NAME_None)
568   Возвращает nullptr
571 Возвращает ControlRig->FindControl(ControlName)
```

<a id="sym-34725"></a>

## UTransformableControlHandle::GetEvaluationTask

Plugins/Animation/ControlRig/Source/ControlRig/Private/Constraints/ControlRigTransformableHandle.cpp, строка 574 · function

```
const UE::Anim::FAnimationEvaluationTask & UTransformableControlHandle::GetEvaluationTask() const
```

Границы Ctags · строки 574–612

```
576 Объявляет — const FRigControlElement* Control = GetControlElement();
577 Если (!Control)
579   Записывает в EvaluationTask значение UE::Anim::FAnimationEvaluationTask()
580   Возвращает EvaluationTask
583 Объявляет — USkeletalMeshComponent* SkeletalMeshComponent = GetSkeletalMesh();
584 Если (!SkeletalMeshComponent)
586   Записывает в EvaluationTask значение UE::Anim::FAnimationEvaluationTask()
587   Возвращает EvaluationTask
590 Если (!EvaluationTask.Guid.IsValid())
592   Записывает в EvaluationTask.Guid значение FGuid::NewGuid()
595 Если (EvaluationTask.SkeletalMeshComponent != SkeletalMeshComponent)
597   Записывает в EvaluationTask.SkeletalMeshComponent значение SkeletalMeshComponent
599   Объявляет — URigHierarchy* Hierarchy = ControlRig->GetHierarchy();
600   Объявляет — const int32 CtrlIndex = Hierarchy->GetIndex(Control->GetKey());
601   Записывает в EvaluationTask.PostEvaluationFunction значение [&CacheRef = Cache, CtrlIndex, WeakHierarchy = TWeakObjectPtr<URigHierarchy>(Hierarchy)]() { const URigHierarchy* Hierarchy = WeakHierarchy.IsValid() ? WeakHierarchy.Get() : nullptr; if (Hierarchy && CtrlIndex > INDEX_NONE) { CacheRef = Hierarchy->GetGlobalTransform(CtrlIndex); } }
611 Возвращает EvaluationTask
```

<a id="sym-34726"></a>

## UTransformableControlHandle::GetEvaluationTask::__anon6b24b70a0502

Plugins/Animation/ControlRig/Source/ControlRig/Private/Constraints/ControlRigTransformableHandle.cpp, строка 602 · function

```
UTransformableControlHandle::GetEvaluationTask::__anon6b24b70a0502()
```

Лямбда AST · строки 602–608

```
601 Захват лямбды — [&CacheRef = Cache, CtrlIndex, WeakHierarchy = TWeakObjectPtr<URigHierarchy>(Hierarchy)]
603 Объявляет — const URigHierarchy* Hierarchy = WeakHierarchy.IsValid() ? WeakHierarchy.Get() : nullptr;
604 Если (Hierarchy && CtrlIndex > INDEX_NONE)
606   Записывает в CacheRef значение Hierarchy->GetGlobalTransform(CtrlIndex)
```

<a id="sym-34727"></a>

## UTransformableControlHandle::UnregisterDelegates

Plugins/Animation/ControlRig/Source/ControlRig/Private/Constraints/ControlRigTransformableHandle.cpp, строка 614 · function

```
void UTransformableControlHandle::UnregisterDelegates() const
```

AST · строки 614–634

```
616 Ветка препроцессора — #if WITH_EDITOR
617   Вызывает FCoreUObjectDelegates::OnObjectsReplaced.RemoveAll(this)
620 Если (ControlRig.IsValid())
622   Если (URigHierarchy* Hierarchy = ControlRig->GetHierarchy())
624     Вызывает Hierarchy->OnModified().RemoveAll(this)
626   Вызывает ControlRig->ControlModified().RemoveAll(this)
628   Если (const TSharedPtr<IControlRigObjectBinding> Binding = ControlRig->GetObjectBinding())
630     Вызывает Binding->OnControlRigBind().RemoveAll(this)
632   Вызывает ControlRig->ControlRigBound().RemoveAll(this)
```

<a id="sym-34728"></a>

## UTransformableControlHandle::RegisterDelegates

Plugins/Animation/ControlRig/Source/ControlRig/Private/Constraints/ControlRigTransformableHandle.cpp, строка 636 · function

```
void UTransformableControlHandle::RegisterDelegates()
```

AST · строки 636–672

```
638 Вызывает UnregisterDelegates()
640 Ветка препроцессора — #if WITH_EDITOR
641   Вызывает FCoreUObjectDelegates::OnObjectsReplaced.AddUObject(this, &UTransformableControlHandle::OnObjectsReplaced)
645 Если (ControlRig.IsPending())
647   Вызывает ControlRig.LoadSynchronous()
650 Если (ControlRig.IsValid())
652   Вызывает UE::Private::FixModularRigControlName(ControlRig.Get(), this)
654   Если (URigHierarchy* Hierarchy = ControlRig->GetHierarchy())
656     Вызывает Hierarchy->OnModified().AddUObject(this, &UTransformableControlHandle::OnHierarchyModified)
660   Если (!ControlRig->ControlModified().IsBoundToObject(&GetEvaluationBinding()))
662     Вызывает ControlRig->ControlModified().AddRaw(&GetEvaluationBinding(), &FControlEvaluationGraphBinding::HandleControlModified)
665   Вызывает ControlRig->ControlModified().AddUObject(this, &UTransformableControlHandle::OnControlModified)
666   Если (!ControlRig->ControlRigBound().IsBoundToObject(this))
668     Вызывает ControlRig->ControlRigBound().AddUObject(this, &UTransformableControlHandle::OnControlRigBound)
670   Вызывает OnControlRigBound(ControlRig.Get())
```

<a id="sym-34729"></a>

## UTransformableControlHandle::OnHierarchyModified

Plugins/Animation/ControlRig/Source/ControlRig/Private/Constraints/ControlRigTransformableHandle.cpp, строка 674 · function

```
void UTransformableControlHandle::OnHierarchyModified(ERigHierarchyNotification InNotif,URigHierarchy * InHierarchy,const FRigNotificationSubject & InSubject)
```

AST · строки 674–717

```
679 Если (!ControlRig.IsValid())
681   Завершает вызов без значения
684 Объявляет — const URigHierarchy* Hierarchy = ControlRig->GetHierarchy();
685 Если (!Hierarchy || InHierarchy != Hierarchy)
687   Завершает вызов без значения
690 Объявляет — const FRigBaseElement* InElement = InSubject.Element;
692 Выбор ветви — switch (InNotif)
694   Ветка ERigHierarchyNotification::ElementAdded
696     Вызывает UE::Private::FixModularRigControlName(ControlRig.Get(), this)
697     Выходит из ближайшего цикла или switch — break;
699   Ветка ERigHierarchyNotification::ElementRemoved
703     Выходит из ближайшего цикла или switch — break;
705   Ветка ERigHierarchyNotification::ElementRenamed
707     Объявляет — const FName OldName = Hierarchy->GetPreviousName(InElement->GetKey());
708     Если (OldName == ControlName)
710       Записывает в ControlName значение InElement->GetFName()
712     Выходит из ближайшего цикла или switch — break;
714   Ветка default
715     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-34730"></a>

## UTransformableControlHandle::OnControlModified

Plugins/Animation/ControlRig/Source/ControlRig/Private/Constraints/ControlRigTransformableHandle.cpp, строка 719 · function

```
void UTransformableControlHandle::OnControlModified(UControlRig * InControlRig,FRigControlElement * InControl,const FRigControlModifiedContext & InContext)
```

AST · строки 719–804

```
724 Если (!InControlRig || !InControl || ControlName == NAME_None)
726   Завершает вызов без значения
729 Если (bNotifying)
731   Завершает вызов без значения
734 Объявляет — const bool bThisControl = InControl->GetFName() == ControlName;
735 Объявляет — const EHandleEvent Event = InContext.bConstraintUpdate ? EHandleEvent::GlobalTransformUpdated : EHandleEvent::LocalTransformUpdated;
736 Если (Event == EHandleEvent::LocalTransformUpdated && !bThisControl)
738   Завершает вызов без значения
741 Объявляет — UControlRig* Rig = ControlRig.Get();
742 Если (!Rig || Rig != InControlRig)
744   Завершает вызов без значения
747 Если (HandleModified().IsBound())
749   Если (bThisControl)
751     Объявляет — UE::TScopeLock ScopeLock(UE::Private::NotificationLock);
754     Если (InContext.bConstraintUpdate)
756       Записывает в GetEvaluationBinding().bPendingFlush значение true
760     Объявляет — const UE::Private::RigGuard NotificationGuard([Rig]() { UE::Private::NotifyingRigs.Remove(Rig); });
764     Вызывает UE::Private::NotifyingRigs.Add(Rig)
766     Вызывает Notify(Event)
768     Если (TransformableHandleUtils::SkipTicking())
770       Вызывает TransformableHandleUtils::MarkComponentForEvaluation(GetSkeletalMesh())
773   Иначе
773     Если (Event == EHandleEvent::GlobalTransformUpdated)
776       Если (const FRigControlElement* Control = ControlRig->FindControl(ControlName))
778         Объявляет — UE::TScopeLock ScopeLock(UE::Private::NotificationLock);
780         Если (InContext.bConstraintUpdate)
782           Записывает в GetEvaluationBinding().bPendingFlush значение true
786         Объявляет — const UE::Private::RigGuard NotificationGuard([Rig]() { UE::Private::NotifyingRigs.Remove(Rig); });
790         Вызывает UE::Private::NotifyingRigs.Add(Rig)
792         Объявляет — const UTickableConstraint* TickableConstraint = GetTypedOuter<UTickableConstraint>();
793         Объявляет — const bool bIsConstraintActive = TickableConstraint && TickableConstraint->IsFullyActive();
794         Объявляет — const bool bPreTick = !ControlRig->IsAdditive() && bIsConstraintActive;
795         Вызывает Notify(EHandleEvent::UpperDependencyUpdated, bPreTick)
797         Если (TransformableHandleUtils::SkipTicking())
799           Вызывает TransformableHandleUtils::MarkComponentForEvaluation(GetSkeletalMesh())
```

<a id="sym-34731"></a>

## UTransformableControlHandle::OnControlModified::__anon6b24b70a0602

Plugins/Animation/ControlRig/Source/ControlRig/Private/Constraints/ControlRigTransformableHandle.cpp, строка 761 · function

```
UTransformableControlHandle::OnControlModified::__anon6b24b70a0602()
```

Лямбда AST · строки 761–763

```
760 Захват лямбды — [Rig]
762 Вызывает UE::Private::NotifyingRigs.Remove(Rig)
```

<a id="sym-34732"></a>

## UTransformableControlHandle::OnControlModified::__anon6b24b70a0702

Plugins/Animation/ControlRig/Source/ControlRig/Private/Constraints/ControlRigTransformableHandle.cpp, строка 787 · function

```
UTransformableControlHandle::OnControlModified::__anon6b24b70a0702()
```

Лямбда AST · строки 787–789

```
786 Захват лямбды — [Rig]
788 Вызывает UE::Private::NotifyingRigs.Remove(Rig)
```

<a id="sym-34733"></a>

## UTransformableControlHandle::UpdateControlRig

Plugins/Animation/ControlRig/Source/ControlRig/Private/Constraints/ControlRigTransformableHandle.cpp, строка 806 · function

```
void UTransformableControlHandle::UpdateControlRig(UControlRig * InControlRig)
```

AST · строки 806–814

```
808 Если (InControlRig && InControlRig != ControlRig)
810   Вызывает UnregisterDelegates()
811   Записывает в ControlRig значение InControlRig
812   Вызывает RegisterDelegates()
```

<a id="sym-34734"></a>

## UTransformableControlHandle::OnControlRigBound

Plugins/Animation/ControlRig/Source/ControlRig/Private/Constraints/ControlRigTransformableHandle.cpp, строка 816 · function

```
void UTransformableControlHandle::OnControlRigBound(UControlRig * InControlRig)
```

AST · строки 816–835

```
818 Если (!InControlRig)
820   Завершает вызов без значения
823 Если (!ControlRig.IsValid() || ControlRig != InControlRig)
825   Завершает вызов без значения
828 Если (const TSharedPtr<IControlRigObjectBinding> Binding = ControlRig->GetObjectBinding())
830   Если (!Binding->OnControlRigBind().IsBoundToObject(this))
832     Вызывает Binding->OnControlRigBind().AddUObject(this, &UTransformableControlHandle::OnObjectBoundToControlRig)
```

<a id="sym-34735"></a>

## UTransformableControlHandle::OnObjectBoundToControlRig

Plugins/Animation/ControlRig/Source/ControlRig/Private/Constraints/ControlRigTransformableHandle.cpp, строка 837 · function

```
void UTransformableControlHandle::OnObjectBoundToControlRig(UObject * InObject)
```

AST · строки 837–862

```
839 Если (!ControlRig.IsValid() || !InObject)
841   Завершает вызов без значения
844 Объявляет — const TSharedPtr<IControlRigObjectBinding> Binding = ControlRig->GetObjectBinding();
845 Объявляет — const UObject* CurrentObject = Binding ? Binding->GetBoundObject() : nullptr;
846 Если (CurrentObject == InObject)
848   Объявляет — const UWorld* World = GetWorld();
849   Если (!World)
851     Если (const USceneComponent* BoundComponent = GetBoundComponent())
853       Записывает в World значение BoundComponent->GetWorld()
857   Если (World && InObject->GetWorld() == World)
859     Вызывает Notify(EHandleEvent::ComponentUpdated)
```

<a id="sym-34736"></a>

## UTransformableControlHandle::GetFloatChannels

Plugins/Animation/ControlRig/Source/ControlRig/Private/Constraints/ControlRigTransformableHandle.cpp, строка 864 · function

```
TArrayView<FMovieSceneFloatChannel * > UTransformableControlHandle::GetFloatChannels(const UMovieSceneSection * InSection) const
```

AST · строки 864–868

```
866 Возвращает FControlRigSequencerHelpers::GetFloatChannels(ControlRig.Get(), ControlName, InSection)
```

<a id="sym-34737"></a>

## UTransformableControlHandle::GetDoubleChannels

Plugins/Animation/ControlRig/Source/ControlRig/Private/Constraints/ControlRigTransformableHandle.cpp, строка 870 · function

```
TArrayView<FMovieSceneDoubleChannel * > UTransformableControlHandle::GetDoubleChannels(const UMovieSceneSection * InSection) const
```

AST · строки 870–874

```
872 Объявляет — static const TArrayView<FMovieSceneDoubleChannel*> EmptyChannelsView;
873 Возвращает EmptyChannelsView
```

<a id="sym-34738"></a>

## UTransformableControlHandle::AddTransformKeys

Plugins/Animation/ControlRig/Source/ControlRig/Private/Constraints/ControlRigTransformableHandle.cpp, строка 876 · function

```
bool UTransformableControlHandle::AddTransformKeys(const TArray<FFrameNumber> & InFrames,const TArray<FTransform> & InTransforms,const EMovieSceneTransformChannel & InChannels,const FFrameRate & InTickResolution,UMovieSceneSection * InSection,const bool bLocal) const
```

AST · строки 876–961

```
883 Если (!ControlRig.IsValid() || ControlName == NAME_None || !ControlRig->GetHierarchy())
885   Возвращает false
888 Объявляет — FRigControlElement* ControlElement = ControlRig.Get()->FindControl(ControlName);
889 Если (!ControlElement)
891   Возвращает false
894 Объявляет — const int32 NumFrames = InFrames.Num();
895 Объявляет — const int32 NumTransforms = InTransforms.Num();
896 Объявляет — const bool bUpdateDefault = NumFrames == 0 && NumTransforms == 1;
897 Если (NumFrames == 0)
899   Если (!bUpdateDefault)
901     Возвращает false
904 Иначе
904   Если (NumTransforms != NumFrames)
906     Возвращает false
909 Объявляет — auto KeyframeFunc = [this, bLocal](const FTransform& InTransform, const FRigControlModifiedContext& InKeyframeContext, FRigControlElement* InControlElement) { UControlRig* InControlRig = ControlRig.Get(); static constexpr bool bNotify = true; static constexpr bool bUndo = false; static constexpr bool bFixEuler = true; if (bLocal) { const FVector EulerAngle = InTransform.GetRotation().Rotator().Euler(); InControlRig->GetHierarchy()->SetControlSpecifiedEulerAngle(InControlElement, EulerAngle); InControlRig->SetControlLocalTransform(ControlName, InTransform, bNotify, InKeyframeContext, bUndo, bFixEuler); if (InControlRig->IsAdditive()) { InControlRig->Evaluate_AnyThread(); } return; } InControlRig->SetControlGlobalTransform(ControlName, InTransform, bNotify, InKeyframeContext, bUndo, bFixEuler); if (InControlRig->IsAdditive()) { InControlRig->Evaluate_AnyThread(); } };
937 Объявляет — FRigControlModifiedContext KeyframeContext;
938 Записывает в KeyframeContext.KeyMask значение static_cast<uint32>(InChannels)
940 Объявляет — const FScopedLegacyEvaluationTrack ScopedLegacyEvaluationTrack(InSection);
942 Если (bUpdateDefault)
944   Вызывает KeyframeFunc(InTransforms[0], KeyframeContext, ControlElement)
946 Иначе
948   Записывает в KeyframeContext.SetKey значение EControlRigSetKey::Always
950   Цикл — for (int32 Index = 0; Index < InFrames.Num(); ++Index)
952     Объявляет — const FFrameNumber& Frame = InFrames[Index];
953     Записывает в KeyframeContext.LocalTime значение InTickResolution.AsSeconds(FFrameTime(Frame))
955     Вызывает KeyframeFunc(InTransforms[Index], KeyframeContext, ControlElement)
960 Возвращает true
```

<a id="sym-34739"></a>

## UTransformableControlHandle::AddTransformKeys::__anon6b24b70a0802

Plugins/Animation/ControlRig/Source/ControlRig/Private/Constraints/ControlRigTransformableHandle.cpp, строка 910 · function

```
UTransformableControlHandle::AddTransformKeys::__anon6b24b70a0802(const FTransform& InTransform, const FRigControlModifiedContext& InKeyframeContext, FRigControlElement* InControlElement)
```

Лямбда AST · строки 910–935

```
909 Захват лямбды — [this, bLocal]
911 Объявляет — UControlRig* InControlRig = ControlRig.Get();
912 Объявляет — static constexpr bool bNotify = true;
913 Объявляет — static constexpr bool bUndo = false;
914 Объявляет — static constexpr bool bFixEuler = true;
916 Если (bLocal)
918   Объявляет — const FVector EulerAngle = InTransform.GetRotation().Rotator().Euler();
920   Вызывает InControlRig->GetHierarchy()->SetControlSpecifiedEulerAngle(InControlElement, EulerAngle)
922   Вызывает InControlRig->SetControlLocalTransform(ControlName, InTransform, bNotify, InKeyframeContext, bUndo, bFixEuler)
923   Если (InControlRig->IsAdditive())
925     Вызывает InControlRig->Evaluate_AnyThread()
927   Завершает вызов без значения
930 Вызывает InControlRig->SetControlGlobalTransform(ControlName, InTransform, bNotify, InKeyframeContext, bUndo, bFixEuler)
931 Если (InControlRig->IsAdditive())
933   Вызывает InControlRig->Evaluate_AnyThread()
```

<a id="sym-34740"></a>

## UTransformableControlHandle::ResolveBoundObjects

Plugins/Animation/ControlRig/Source/ControlRig/Private/Constraints/ControlRigTransformableHandle.cpp, строка 964 · function

```
void UTransformableControlHandle::ResolveBoundObjects(FMovieSceneSequenceID LocalSequenceID,TSharedRef<UE::MovieScene::FSharedPlaybackState> SharedPlaybackState,UObject * SubObject)
```

AST · строки 964–991

```
966 Если (UControlRig* InControlRig = Cast<UControlRig>(SubObject))
969   Если (ControlRig == InControlRig)
971     Завершает вызов без значения
975   Если (ControlRig && ControlRig->GetAssetReference() != InControlRig->GetAssetReference())
977     Завершает вызов без значения
981   Если (auto BoundObjectsView = ConstraintBindingID.ResolveBoundObjects(LocalSequenceID, SharedPlaybackState); BoundObjectsView.Num() > 0)
983     Объявляет — const TWeakObjectPtr<> ParentObject = BoundObjectsView[0];
984     Объявляет — const UObject* Bindable = FControlRigObjectBinding::GetBindableObject(ParentObject.Get());
985     Если (InControlRig->GetObjectBinding() && InControlRig->GetObjectBinding()->GetBoundObject() == Bindable)
987       Вызывает UpdateControlRig(InControlRig)
```

<a id="sym-34741"></a>

## UTransformableControlHandle::Duplicate

Plugins/Animation/ControlRig/Source/ControlRig/Private/Constraints/ControlRigTransformableHandle.cpp, строка 993 · function

```
UTransformableHandle * UTransformableControlHandle::Duplicate(UObject * NewOuter) const
```

AST · строки 993–999

```
995 Объявляет — UTransformableControlHandle* HandleCopy = DuplicateObject<UTransformableControlHandle>(this, NewOuter, GetFName());
996 Записывает в HandleCopy->ControlRig значение ControlRig
997 Записывает в HandleCopy->ControlName значение ControlName
998 Возвращает HandleCopy
```

<a id="sym-34742"></a>

## UTransformableControlHandle::GetLabel

Plugins/Animation/ControlRig/Source/ControlRig/Private/Constraints/ControlRigTransformableHandle.cpp, строка 1002 · function

```
FString UTransformableControlHandle::GetLabel() const
```

AST · строки 1002–1022

```
1004 Объявляет — const USceneComponent* BoundComponent = GetBoundComponent();
1005 Если (!BoundComponent)
1007   Если (ControlRig.IsValid())
1009     Объявляет — const FString ControlRigLabel = ControlRig->GetName();
1010     Если (const FRigControlElement* Control = ControlRig->FindControl(ControlName))
1012       Возвращает FString::Printf(TEXT("%s(unbound)/%s"), *ControlRigLabel, *Control->GetName() )
1014     Возвращает FString::Printf(TEXT("%s(unbound)/%s(not found)"), *ControlRigLabel, *ControlName.ToString() )
1017   Объявляет — static const FString DummyLabel;
1018   Возвращает DummyLabel
1021 Возвращает ControlName.ToString()
```

<a id="sym-34743"></a>

## UTransformableControlHandle::GetFullLabel

Plugins/Animation/ControlRig/Source/ControlRig/Private/Constraints/ControlRigTransformableHandle.cpp, строка 1024 · function

```
FString UTransformableControlHandle::GetFullLabel() const
```

AST · строки 1024–1053

```
1026 Объявляет — const USceneComponent* BoundComponent = GetBoundComponent();
1027 Если (!BoundComponent)
1029   Если (ControlRig.IsValid())
1031     Объявляет — const FString ControlRigLabel = ControlRig->GetName();
1032     Если (const FRigControlElement* Control = ControlRig->FindControl(ControlName))
1034       Возвращает FString::Printf(TEXT("%s(unbound)/%s"), *ControlRigLabel, *Control->GetName() )
1036     Возвращает FString::Printf(TEXT("%s(unbound)/%s(not found)"), *ControlRigLabel, *ControlName.ToString() )
1039   Объявляет — static const FString DummyLabel;
1040   Возвращает DummyLabel
1043 Если (ControlRig.IsValid())
1045   Объявляет — const AActor* Actor = BoundComponent->GetOwner();
1046   Объявляет — const FString BoundLabel = Actor ? Actor->GetActorLabel() : BoundComponent->GetName();
1047   Возвращает FString::Printf(TEXT("%s/%s/%s"), *BoundLabel, *ControlRig->GetName(), *ControlName.ToString() )
1050 Объявляет — const AActor* Actor = BoundComponent->GetOwner();
1051 Объявляет — const FString BoundLabel = Actor ? Actor->GetActorLabel() : BoundComponent->GetName();
1052 Возвращает FString::Printf(TEXT("%s/%s"), *BoundLabel, *ControlName.ToString() )
```

<a id="sym-34744"></a>

## UTransformableControlHandle::OnObjectsReplaced

Plugins/Animation/ControlRig/Source/ControlRig/Private/Constraints/ControlRigTransformableHandle.cpp, строка 1055 · function

```
void UTransformableControlHandle::OnObjectsReplaced(const TMap<UObject *,UObject * > & InOldToNewInstances)
```

AST · строки 1055–1064

```
1057 Если (UObject* NewObject = InOldToNewInstances.FindRef(ControlRig.Get()))
1059   Если (UControlRig* NewControlRig = Cast<UControlRig>(NewObject))
1061     Вызывает UpdateControlRig(NewControlRig)
```

<a id="sym-34745"></a>

## UTransformableControlHandle::GetEvaluationBinding

Plugins/Animation/ControlRig/Source/ControlRig/Private/Constraints/ControlRigTransformableHandle.cpp, строка 1068 · function

```
FControlEvaluationGraphBinding & UTransformableControlHandle::GetEvaluationBinding()
```

Границы Ctags · строки 1068–1072

```
1070 Объявляет — static FControlEvaluationGraphBinding EvaluationBinding;
1071 Возвращает EvaluationBinding
```

<a id="sym-34746"></a>

## FControlEvaluationGraphBinding::HandleControlModified

Plugins/Animation/ControlRig/Source/ControlRig/Private/Constraints/ControlRigTransformableHandle.cpp, строка 1074 · function

```
void FControlEvaluationGraphBinding::HandleControlModified(UControlRig * InControlRig,FRigControlElement * InControl,const FRigControlModifiedContext & InContext)
```

AST · строки 1074–1093

```
1076 Если (!bPendingFlush || !InContext.bConstraintUpdate)
1078   Завершает вызов без значения
1081 Если (!InControlRig || !InControl)
1083   Завершает вызов без значения
1087 Если (UWorld* World = InControlRig->GetWorld())
1089   Объявляет — const FConstraintsManagerController& Controller = FConstraintsManagerController::Get(World);
1090   Вызывает Controller.FlushEvaluationGraph()
1092 Записывает в bPendingFlush значение false
```

<a id="sym-34747"></a>

## DEFINE_LOG_CATEGORY

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 52 · prototype

```
DEFINE_LOG_CATEGORY(LogControlRig)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-34748"></a>

## DEFINE_STAT

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 56 · prototype

```
DEFINE_STAT(STAT_RigExecution)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-34749"></a>

## UControlRig::UControlRig

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 77 · function

```
UControlRig::UControlRig(const FObjectInitializer & ObjectInitializer)
```

AST · строки 77–112

```
78 Инициализирует — : Super(ObjectInitializer) #if WITH_EDITOR , bIsRunningInPIE(false) , bEnableAnimAttributeTrace(false) #endif , DataSourceRegistry(nullptr) #if WITH_EDITOR , PreviewInstance(nullptr) #endif , bCopyHierarchyBeforeConstruction(true) , bResetInitialTransformsBeforeConstruction(true) , bHierarchyInitializedThisFrame(false) , bResetCurrentTransformsAfterConstruction(false) , bManipulationEnabled(false) , PreConstructionBracket(0) , PostConstructionBracket(0) , InteractionBracket(0) , InterRigSyncBracket(0) , ControlUndoBracketIndex(0) , InteractionType((uint8)EControlRigInteractionType::None) , bEvaluationTriggeredFromInteraction(false) , bInteractionJustBegan(false) , bIsAdditive(false) , bOnlyRunConstruction(false) , DebugBoneRadiusMultiplier(1.f) #if WITH_EDITOR , bRecordSelectionPoseForConstructionMode(true) , bIsClearingTransientControls(false) #endif , ReplayTimeIndex(INDEX_NONE)
109 Вызывает EventQueue.Add(FRigUnit_BeginExecution::EventName)
111 Вызывает SetRigVMExtendedExecuteContext(&RigVMExtendedExecuteContext)
```

<a id="sym-34750"></a>

## UControlRig::ResetRecordedTransforms

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 116 · function

```
void UControlRig::ResetRecordedTransforms(const FName & InEventName)
```

AST · строки 116–126

```
118 Если (const URigHierarchy* Hierarchy = GetHierarchy())
120   Если (Hierarchy->bRecordInstructionsAtRuntime)
122     Объявляет — FControlRigExecuteContext& PublicData = GetRigVMExtendedExecuteContext().GetPublicData<FControlRigExecuteContext>();
123     Вызывает PublicData.ResetInstructionRecords()
```

<a id="sym-34751"></a>

## UControlRig::BeginDestroy

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 130 · function

```
void UControlRig::BeginDestroy()
```

AST · строки 130–177

```
132 Вызывает BeginDestroyEvent.Broadcast(this)
133 Вызывает BeginDestroyEvent.Clear()
135 Вызывает Super::BeginDestroy()
136 Вызывает SetRigVMExtendedExecuteContext(nullptr)
138 Вызывает PreConstructionEvent.Clear()
139 Вызывает PostConstructionEvent.Clear()
140 Вызывает PreForwardsSolveEvent.Clear()
141 Вызывает PostForwardsSolveEvent.Clear()
142 Вызывает PreAdditiveValuesApplicationEvent.Clear()
144 Ветка препроцессора — #if WITH_EDITOR
145   Если (!HasAnyFlags(RF_ClassDefaultObject) && !IsEngineExitRequested())
147     Если (const UClass* Class = GetClass())
149       Если (IsValid(Class))
151         Объявляет — URigHierarchy* DefaultHierarchy = nullptr;
152         Если (TScriptInterface<IControlRigRuntimeAssetInterface> RuntimeAsset = GeneratedBy.GetObject())
154           Если (!IsGarbageOrDestroyed(RuntimeAsset.GetObject()))
156             Записывает в DefaultHierarchy значение RuntimeAsset->GetHierarchy()
159         Иначе
159           Если (UControlRig* CDO = Class->GetDefaultObject<UControlRig>())
161             Если (!IsGarbageOrDestroyed(CDO))
163               Записывает в DefaultHierarchy значение CDO->GetHierarchy()
167         Если (DefaultHierarchy)
169           Вызывает DefaultHierarchy->UnregisterListeningHierarchy(GetHierarchy())
176 Вызывает TRACE_OBJECT_LIFETIME_END(this)
```

<a id="sym-34752"></a>

## UControlRig::NumOverrideAssets

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 179 · function

```
int32 UControlRig::NumOverrideAssets() const
```

Возвращает результат OverrideAssets.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–182

```
181 Возвращает OverrideAssets.Num()
```

<a id="sym-34753"></a>

## UControlRig::GetLastOverrideAsset

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 184 · function

```
const UControlRigOverrideAsset * UControlRig::GetLastOverrideAsset() const
```

AST · строки 184–187

```
186 Возвращает OverrideAssets.IsEmpty() ? nullptr : OverrideAssets.Last()
```

<a id="sym-34754"></a>

## UControlRig::GetLastOverrideAsset

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 189 · function

```
UControlRigOverrideAsset * UControlRig::GetLastOverrideAsset()
```

AST · строки 189–192

```
191 Возвращает OverrideAssets.IsEmpty() ? nullptr : OverrideAssets.Last()
```

<a id="sym-34755"></a>

## UControlRig::GetOverrideAsset

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 194 · function

```
const UControlRigOverrideAsset * UControlRig::GetOverrideAsset(int32 InIndex) const
```

AST · строки 194–197

```
196 Возвращает OverrideAssets.IsValidIndex(InIndex) ? OverrideAssets[InIndex] : nullptr
```

<a id="sym-34756"></a>

## UControlRig::GetOverrideAsset

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 199 · function

```
UControlRigOverrideAsset * UControlRig::GetOverrideAsset(int32 InIndex)
```

AST · строки 199–202

```
201 Возвращает OverrideAssets.IsValidIndex(InIndex) ? OverrideAssets[InIndex] : nullptr
```

<a id="sym-34757"></a>

## UControlRig::LinkOverrideAsset

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 204 · function

```
int32 UControlRig::LinkOverrideAsset(UControlRigOverrideAsset * InAsset)
```

AST · строки 204–221

```
206 Если (!InAsset)
208   Возвращает INDEX_NONE
211 Если (OverrideAssets.Contains(InAsset))
213   Возвращает INDEX_NONE
216 Объявляет — const int32 Index = OverrideAssets.Add(InAsset);
217 Вызывает InAsset->OnChanged().AddUObject(this, &UControlRig::HandleOverrideChanged)
218 Вызывает OverrideAssetsChangedDelegate.Broadcast(this)
219 Вызывает RequestConstruction()
220 Возвращает Index
```

<a id="sym-34758"></a>

## UControlRig::UnlinkOverrideAsset

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 223 · function

```
bool UControlRig::UnlinkOverrideAsset(UControlRigOverrideAsset * InAsset)
```

AST · строки 223–240

```
225 Объявляет — const int32 NumRemoved = OverrideAssets.Remove(const_cast<UControlRigOverrideAsset*>(InAsset));
226 Если (NumRemoved == 0)
228   Возвращает false
231 Если (InAsset)
233   Вызывает InAsset->OnChanged().RemoveAll(this)
236 Вызывает OverrideAssetsChangedDelegate.Broadcast(this)
237 Вызывает RequestConstruction()
239 Возвращает true
```

<a id="sym-34759"></a>

## UControlRig::UnlinkAllOverrideAssets

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 242 · function

```
bool UControlRig::UnlinkAllOverrideAssets()
```

AST · строки 242–258

```
244 Если (OverrideAssets.IsEmpty())
246   Возвращает false
249 Перебор — for (const TObjectPtr<UControlRigOverrideAsset>& OverrideAsset : OverrideAssets)
251   Вызывает OverrideAsset->OnChanged().RemoveAll(this)
253 Вызывает OverrideAssets.Reset()
254 Вызывает OverrideAssetsChangedDelegate.Broadcast(this)
255 Вызывает RequestConstruction()
257 Возвращает true
```

<a id="sym-34760"></a>

## UControlRig::IsLinkedToOverrideAsset

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 260 · function

```
bool UControlRig::IsLinkedToOverrideAsset(const UControlRigOverrideAsset * InOverrideAsset) const
```

Возвращает результат OverrideAssets.Contains с аргументами InOverrideAsset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–263

```
262 Возвращает OverrideAssets.Contains(InOverrideAsset)
```

<a id="sym-34761"></a>

## UControlRig::ApplyElementOverrides

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 265 · function

```
void UControlRig::ApplyElementOverrides()
```

AST · строки 265–324

```
267 Если (!CVarControlRigEnableOverrides.GetValueOnAnyThread())
269   Завершает вызов без значения
272 Если (IsReadOnly())
274   Завершает вызов без значения
277 Объявляет — URigHierarchy* Hierarchy = GetHierarchy();
278 Если (!Hierarchy)
280   Завершает вызов без значения
283 Объявляет — TSet<FRigControlElement*> ControlsChanged;
285 Перебор — for (const UControlRigOverrideAsset* OverrideAsset : OverrideAssets)
287   Если (!OverrideAsset)
289     Переходит к следующей итерации — continue;
292   Перебор — for (const FControlRigOverrideValue& Override : OverrideAsset->Overrides)
294     Объявляет — const FRigElementKey Key(Override.GetSubjectKey(), ERigElementType::Control);
295     Объявляет — FRigControlElement* ControlElement = Hierarchy->Find<FRigControlElement>(Key);
296     Если (!ControlElement)
298       Переходит к следующей итерации — continue;
301     Объявляет — const FProperty* ShapeTransformProperty = FRigControlSettings::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FRigControlSettings, ShapeTransform));
303     Объявляет — const bool bIsTransformShapeOverride = Override.ContainsProperty(ShapeTransformProperty);
304     Если (bIsTransformShapeOverride)
306       Записывает в ControlElement->Settings.ShapeTransform значение Hierarchy->GetControlShapeTransform(ControlElement, ERigTransformType::InitialLocal)
311     Если (!Override.CopyToSubject(ControlElement, FRigControlElement::StaticStruct()))
313       Переходит к следующей итерации — continue;
315     Вызывает ControlsChanged.Add(ControlElement)
317     Если (bIsTransformShapeOverride)
319       Вызывает Hierarchy->SetControlShapeTransformByIndex(ControlElement->GetIndex(), ControlElement->Settings.ShapeTransform, true)
320       Вызывает Hierarchy->SetControlShapeTransformByIndex(ControlElement->GetIndex(), ControlElement->Settings.ShapeTransform, false)
```

<a id="sym-34762"></a>

## UControlRig::HandleOverrideChanged

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 326 · function

```
void UControlRig::HandleOverrideChanged(const UControlRigOverrideAsset * InOverrideAsset)
```

AST · строки 326–332

```
328 Если (!bSuspendOverrideAssetChangedDelegate&& InOverrideAsset && OverrideAssets.Contains(InOverrideAsset))
330   Вызывает RequestConstruction()
```

<a id="sym-34763"></a>

## UControlRig::GetWorld

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 334 · function

```
UWorld * UControlRig::GetWorld() const
```

AST · строки 334–351

```
336 Если (ObjectBinding.IsValid())
338   Объявляет — AActor* HostingActor = ObjectBinding->GetHostingActor();
339   Если (HostingActor)
341     Возвращает HostingActor->GetWorld()
344   Объявляет — UObject* Owner = ObjectBinding->GetBoundObject();
345   Если (Owner)
347     Возвращает Owner->GetWorld()
350 Возвращает Super::GetWorld()
```

<a id="sym-34764"></a>

## UControlRig::Initialize

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 353 · function

```
void UControlRig::Initialize(bool bRequestInit)
```

AST с фрагментами · строки 353–398

```
355 Вызывает TRACE_OBJECT_LIFETIME_BEGIN_WITH_OUTER(this, GetBoundOuterForTrace())
357 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
358 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_ControlRig_Initialize)
365 Вызывает PostInitInstanceIfRequired()
367 Если (!IsConstructionRequired())
369   Записывает в SelectionBeforeInit значение GetHierarchy()->GetSelectedHierarchyKeys()
372 Вызывает InitializeVMs(bRequestInit)
375 Вызывает GetDataSourceRegistry()
378 Если (!IsRigModuleInstance())
380   Вызывает GetHierarchy()->GetController(true)
383 Ветка препроцессора — #if WITH_EDITOR
384   Записывает в bIsRunningInPIE значение GEditor && GEditor->IsPlaySessionInProgress()
388 Вызывает RequestConstruction()
390 Если (!IsRigModuleInstance())
392   Вызывает GetHierarchy()->OnModified().RemoveAll(this)
393   Вызывает GetHierarchy()->OnModified().AddUObject(this, &UControlRig::HandleHierarchyModified)
394   Вызывает GetHierarchy()->OnEventReceived().RemoveAll(this)
395   Вызывает GetHierarchy()->OnEventReceived().AddUObject(this, &UControlRig::HandleHierarchyEvent)
396   Вызывает GetHierarchy()->UpdateVisibilityOnProxyControls()
```

<a id="sym-34765"></a>

## UControlRig::RestoreShapeLibrariesFromCDO

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 400 · function

```
void UControlRig::RestoreShapeLibrariesFromCDO()
```

AST · строки 400–414

```
402 Если (!HasAnyFlags(RF_ClassDefaultObject))
404   Вызывает ShapeLibraryNameMap.Reset()
405   Если (TScriptInterface<IControlRigRuntimeAssetInterface> RuntimeAsset = GeneratedBy.GetObject())
407     Записывает в ShapeLibraries значение RuntimeAsset->GetShapeLibraries()
409   Иначе
409     Если (UControlRig* CDO = GetClass()->GetDefaultObject<UControlRig>())
411       Записывает в ShapeLibraries значение CDO->ShapeLibraries
```

<a id="sym-34766"></a>

## UControlRig::OnAddShapeLibrary

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 416 · function

```
void UControlRig::OnAddShapeLibrary(const FControlRigExecuteContext * InContext,const FString & InLibraryName,UControlRigShapeLibrary * InShapeLibrary,bool bLogResults)
```

AST · строки 416–506

```
419 Если (HasAnyFlags(RF_ClassDefaultObject))
421   Завершает вызов без значения
424 Если (InShapeLibrary == nullptr)
426   Если (InContext)
428     Объявляет — static constexpr TCHAR Message[] = TEXT("No shape library provided.");
429     Вызывает InContext->Log(EMessageSeverity::Error, Message)
431   Завершает вызов без значения
435 Вызывает ShapeLibraryNameMap.Remove(InShapeLibrary->GetName())
436 Вызывает ShapeLibraries.Remove(InShapeLibrary)
439 Если (ShapeLibraries.IsEmpty())
441   Вызывает RestoreShapeLibrariesFromCDO()
445 Объявляет — FString LibraryName = InLibraryName;
446 Если (LibraryName.IsEmpty())
448   Записывает в LibraryName значение InShapeLibrary->GetName()
451 Если (LibraryName != InShapeLibrary->GetName())
453   Записывает в ShapeLibraryNameMap.FindOrAdd(InShapeLibrary->GetName()) значение LibraryName
455 Вызывает ShapeLibraries.AddUnique(InShapeLibrary)
457 Ветка препроцессора — #if WITH_EDITOR
458   Если (bLogResults)
460     Объявляет — static constexpr TCHAR MapFormat[] = TEXT("Control Rig '%s': Shape Library Name Map: '%s' -> '%s'");
461     Объявляет — static constexpr TCHAR LibraryFormat[] = TEXT("Control Rig '%s': Shape Library '%s' uses asset '%s'");
462     Объявляет — static constexpr TCHAR DefaultShapeFormat[] = TEXT("Control Rig '%s': Shape Library '%s' has default shape '%s'");
463     Объявляет — static constexpr TCHAR ShapeFormat[] = TEXT("Control Rig '%s': Shape Library '%s' contains shape %03d: '%s'");
464     Объявляет — static constexpr TCHAR ResolvedShapeFormat[] = TEXT("Control Rig '%s': ShapeName '%s' resolved to '%s.%s'");
466     Объявляет — const FString PathName = GetPathName();
468     Перебор — for(const TPair<FString, FString>& Pair: ShapeLibraryNameMap)
470       Вызывает UE_LOG(LogControlRig, Display, MapFormat, *PathName, *Pair.Key, *Pair.Value)
473     Объявляет — const int32 NumShapeLibraries = ShapeLibraries.Num();
475     Объявляет — TMap<FString, const UControlRigShapeLibrary*> ShapeNameToShapeLibrary;
476     Цикл — for(int32 Index = 0; Index <NumShapeLibraries; Index++)
478       Объявляет — const TSoftObjectPtr<UControlRigShapeLibrary>& ShapeLibrary = ShapeLibraries[Index];
479       Если (ShapeLibrary.IsNull())
481         Переходит к следующей итерации — continue;
484       Вызывает UE_LOG(LogControlRig, Display, LibraryFormat, *PathName, *ShapeLibrary->GetName(), *ShapeLibrary->GetPathName())
486       Объявляет — const bool bUseNameSpace = ShapeLibraries.Num() > 1;
487       Объявляет — const FString DefaultShapeName = UControlRigShapeLibrary::GetShapeName(ShapeLibrary.Get(), bUseNameSpace, ShapeLibraryNameMap, ShapeLibrary->DefaultShape);
488       Вызывает UE_LOG(LogControlRig, Display, DefaultShapeFormat, *PathName, *ShapeLibrary->GetName(), *DefaultShapeName)
490       Цикл — for(int32 ShapeIndex = 0; ShapeIndex < ShapeLibrary->Shapes.Num(); ShapeIndex++)
492         Объявляет — const FString ShapeName = UControlRigShapeLibrary::GetShapeName(ShapeLibrary.Get(), bUseNameSpace, ShapeLibraryNameMap, ShapeLibrary->Shapes[ShapeIndex]);
493         Вызывает UE_LOG(LogControlRig, Display, ShapeFormat, *PathName, *ShapeLibrary->GetName(), ShapeIndex, *ShapeName)
494         Записывает в ShapeNameToShapeLibrary.FindOrAdd(ShapeName, nullptr) значение ShapeLibrary.Get()
498     Перебор — for(const TPair<FString, const UControlRigShapeLibrary*>& Pair : ShapeNameToShapeLibrary)
500       Объявляет — FString Left, Right = Pair.Key;
501       Операция — (void)Pair.Key.Split(TEXT("."), &Left, &Right, ESearchCase::CaseSensitive, ESearchDir::FromEnd)
502       Вызывает UE_LOG(LogControlRig, Display, ResolvedShapeFormat, *PathName, *Pair.Key, *Pair.Value->GetName(), *Right)
```

<a id="sym-34767"></a>

## UControlRig::OnShapeExists

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 508 · function

```
bool UControlRig::OnShapeExists(const FName & InShapeName) const
```

AST · строки 508–517

```
510 Объявляет — const TArray<TSoftObjectPtr<UControlRigShapeLibrary>>& Libraries = GetShapeLibraries();
511 Если (UControlRigShapeLibrary::GetShapeByName(InShapeName, GetShapeLibraries(), ShapeLibraryNameMap, false))
513   Возвращает true
516 Возвращает false
```

<a id="sym-34768"></a>

## UControlRig::InitializeVM

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 519 · function

```
bool UControlRig::InitializeVM(const FName & InEventName)
```

AST · строки 519–548

```
521 Если (!InitializeVMs(InEventName))
523   Возвращает false
526 Вызывает RequestConstruction()
528 Ветка препроцессора — #if WITH_EDITOR
530   Если (URigHierarchyController* HierarchyController = GetHierarchy()->GetController(true))
532     Записывает в HierarchyController->LogFunction значение [this](EMessageSeverity::Type InSeverity, const FString& Message) { const FRigVMExecuteContext& PublicContext = GetRigVMExtendedExecuteContext().GetPublicData<>(); if(RigVMLog) { RigVMLog->Report(InSeverity,PublicContext.GetFunctionName(),PublicContext.GetInstructionIndex(), Message); } else { LogOnce(InSeverity,PublicContext.GetInstructionIndex(), Message); } }
547 Возвращает true
```

<a id="sym-34769"></a>

## UControlRig::InitializeVM::__anoned1128070102

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 533 · function

```
UControlRig::InitializeVM::__anoned1128070102(EMessageSeverity::Type InSeverity, const FString& Message)
```

Лямбда AST · строки 533–543

```
532 Захват лямбды — [this]
534 Объявляет — const FRigVMExecuteContext& PublicContext = GetRigVMExtendedExecuteContext().GetPublicData<>();
535 Если (RigVMLog)
537   Вызывает RigVMLog->Report(InSeverity,PublicContext.GetFunctionName(),PublicContext.GetInstructionIndex(), Message)
539 Иначе
541   Вызывает LogOnce(InSeverity,PublicContext.GetInstructionIndex(), Message)
```

<a id="sym-34770"></a>

## UControlRig::Evaluate_AnyThread

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 550 · function

```
void UControlRig::Evaluate_AnyThread()
```

AST · строки 550–719

```
552 Если (bIsAdditive)
554   Если (bRequiresInitExecution)
556     Вызывает Super::Evaluate_AnyThread()
559   Если (bOnlyRunConstruction)
561     Завершает вызов без значения
571   Объявляет — UE::TScopeLock EvaluateLock(GetEvaluateMutex());
573   Объявляет — URigHierarchy* Hierarchy = GetHierarchy();
576   Если (!IsReadOnly())
578     Вызывает Hierarchy->ForEach([Hierarchy](FRigBaseElement* Element) -> bool { if (FRigControlElement* Control = Cast<FRigControlElement>(Element)) { if (Control->CanTreatAsAdditive()) { if (Hierarchy->GetActiveParent(Control->GetKey()) != URigHierarchy::GetDefaultParentKey()) { Hierarchy->SwitchToDefaultParent(Control); } Hierarchy->SetTransform(Control, Hierarchy->GetTransform(Control, ERigTransformType::InitialLocal), ERigTransformType::CurrentLocal, true); } } else if (FRigNullElement* NullElement = Cast<FRigNullElement>(Element)) { Hierarchy->SetTransform(NullElement, Hierarchy->GetTransform(NullElement, ERigTransformType::InitialLocal), ERigTransformType::CurrentLocal, true); } return true; })
599   Если (PoseBeforeBackwardsSolve.Num() == 0)
602     Объявляет — uint8 Types = (uint8)ERigElementType::Bone | (uint8)ERigElementType::Curve;
603     Записывает в PoseBeforeBackwardsSolve значение Hierarchy->GetPose(false, (ERigElementType)Types, TArrayView<const FRigElementKey>())
605   Иначе
605     Если (!IsReadOnly())
608       Вызывает Hierarchy->SetPose(PoseBeforeBackwardsSolve)
616   Объявляет — static const TArray<FName> AdditiveControlRigQueue = { FRigUnit_InverseExecution::EventName, FRigUnit_InteractionExecution::EventName, FRigUnit_PreBeginExecution::EventName, FRigUnit_BeginExecution::EventName, FRigUnit_PostBeginExecution::EventName };
623   Объявляет — const TGuardValue<TArray<FName>> EventQueueGuard(EventQueueToRun, AdditiveControlRigQueue);
627   Вызывает Execute(FRigUnit_InverseExecution::EventName)
631   Если (!IsReadOnly())
633     Перебор — for (TPair<FRigElementKey, FRigSwitchParentInfo>& Pair : SwitchParentValues)
635       Если (FRigBaseElement* Element = Hierarchy->Find(Pair.Key))
637         Если (FRigBaseElement* NewParent = Hierarchy->Find(Pair.Value.NewParent))
639           Вызывает Hierarchy->SwitchToParent(Element, NewParent, Pair.Value.bInitial, Pair.Value.bAffectChildren)
647   Записывает в ControlsAfterBackwardsSolve значение Hierarchy->GetPose(false, ERigElementType::Control, TArrayView<const FRigElementKey>())
649   Если (PreAdditiveValuesApplicationEvent.IsBound())
651     Вызывает PreAdditiveValuesApplicationEvent.Broadcast(this, TEXT("Additive"))
654   Если (!IsReadOnly())
657     Перебор — for (TPair<FRigElementKey, FRigSetControlValueInfo>& Value : ControlValues)
659       Если (FRigBaseElement* Element = Hierarchy->Find(Value.Key))
661         Если (FRigControlElement* Control = Cast<FRigControlElement>(Element))
663           Объявляет — FRigSetControlValueInfo& Info = Value.Value;
666           Если (!Control->CanTreatAsAdditive())
668             Объявляет — const bool bSetupUndo = false;
669             Вызывает Hierarchy->SetControlValue(Control, Info.Value, ERigControlValueType::Current, bSetupUndo, false, Info.bPrintPythonCommnds, false)
671           Иначе
674             Объявляет — const FRigControlValue PreviousValue = Hierarchy->GetControlValue(Control, ERigControlValueType::Current, false);
675             Объявляет — const FTransform PreviousTransform = PreviousValue.GetAsTransform(Control->Settings.ControlType, Control->Settings.PrimaryAxis);
678             Объявляет — const FRigControlValue& AdditiveValue = Info.Value;
679             Объявляет — const FTransform AdditiveTransform = AdditiveValue.GetAsTransform(Control->Settings.ControlType, Control->Settings.PrimaryAxis);
682             Объявляет — FTransform FinalTransform = AdditiveTransform * PreviousTransform;
683             Вызывает FinalTransform.SetRotation(FinalTransform.GetRotation().GetNormalized())
685             Объявляет — FRigControlValue FinalValue;
686             Вызывает FinalValue.SetFromTransform(FinalTransform, Control->Settings.ControlType, Control->Settings.PrimaryAxis)
688             Объявляет — const bool bSetupUndo = false;
689             Вызывает Hierarchy->SetControlValue(Control, FinalValue, ERigControlValueType::Current, bSetupUndo, false, Info.bPrintPythonCommnds, false)
692           Если (Info.bNotify && OnControlModified.IsBound())
694             Вызывает OnControlModified.Broadcast(this, Control, Info.Context)
695             Записывает в Info.bNotify значение false
703   Если (InteractionType != (uint8)EControlRigInteractionType::None)
705     Вызывает Execute(FRigUnit_InteractionExecution::EventName)
710   Вызывает Execute(FRigUnit_PreBeginExecution::EventName)
711   Вызывает Execute(FRigUnit_BeginExecution::EventName)
712   Вызывает Execute(FRigUnit_PostBeginExecution::EventName)
715 Иначе
717   Вызывает Super::Evaluate_AnyThread()
```

<a id="sym-34771"></a>

## UControlRig::Evaluate_AnyThread::__anoned1128070202

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 579 · function

```
bool UControlRig::Evaluate_AnyThread::__anoned1128070202(FRigBaseElement* Element)
```

Лямбда AST · строки 579–596

```
578 Захват лямбды — [Hierarchy]
580 Если (FRigControlElement* Control = Cast<FRigControlElement>(Element))
582   Если (Control->CanTreatAsAdditive())
584     Если (Hierarchy->GetActiveParent(Control->GetKey()) != URigHierarchy::GetDefaultParentKey())
586       Вызывает Hierarchy->SwitchToDefaultParent(Control)
588     Вызывает Hierarchy->SetTransform(Control, Hierarchy->GetTransform(Control, ERigTransformType::InitialLocal), ERigTransformType::CurrentLocal, true)
591 Иначе
591   Если (FRigNullElement* NullElement = Cast<FRigNullElement>(Element))
593     Вызывает Hierarchy->SetTransform(NullElement, Hierarchy->GetTransform(NullElement, ERigTransformType::InitialLocal), ERigTransformType::CurrentLocal, true)
595 Возвращает true
```

<a id="sym-34772"></a>

## UControlRig::EvaluateSkeletalMeshComponent

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 721 · function

```
bool UControlRig::EvaluateSkeletalMeshComponent(double InDeltaTime)
```

AST · строки 721–736

```
723 Если (USkeletalMeshComponent* SkelMeshComp = Cast<USkeletalMeshComponent>(GetObjectBinding()->GetBoundObject()))
725   Вызывает SkelMeshComp->TickAnimation(InDeltaTime, false)
727   Вызывает SkelMeshComp->RefreshBoneTransforms()
728   Вызывает SkelMeshComp->RefreshFollowerComponents()
729   Вызывает SkelMeshComp->UpdateComponentToWorld()
730   Вызывает SkelMeshComp->FinalizeBoneTransform()
731   Вызывает SkelMeshComp->MarkRenderTransformDirty()
732   Вызывает SkelMeshComp->MarkRenderDynamicDataDirty()
733   Возвращает true
735 Возвращает false
```

<a id="sym-34773"></a>

## UControlRig::ResetControlValues

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 738 · function

```
void UControlRig::ResetControlValues()
```

Передаёт управление ControlValues.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 738–741

```
740 Вызывает ControlValues.Reset()
```

<a id="sym-34774"></a>

## UControlRig::ClearPoseBeforeBackwardsSolve

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 743 · function

```
void UControlRig::ClearPoseBeforeBackwardsSolve()
```

Передаёт управление PoseBeforeBackwardsSolve.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 743–746

```
745 Вызывает PoseBeforeBackwardsSolve.Reset()
```

<a id="sym-34775"></a>

## UControlRig::InvertInputPose

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 748 · function

```
TArray<FRigControlElement * > UControlRig::InvertInputPose(const TArray<FRigElementKey> & InElements,EControlRigSetKey InSetKey)
```

AST · строки 748–772

```
750 Объявляет — TArray<FRigControlElement*> ModifiedElements;
751 Вызывает ModifiedElements.Reserve(ControlsAfterBackwardsSolve.Num())
752 Перебор — for (const FRigPoseElement& PoseElement : ControlsAfterBackwardsSolve)
754   Если (FRigControlElement* ControlElement = Cast<FRigControlElement>(DynamicHierarchy->Get(PoseElement.Index)))
756     Если (IsAdditive() && !ControlElement->CanTreatAsAdditive())
758       Переходит к следующей итерации — continue;
761     Если (InElements.IsEmpty() || InElements.Contains(ControlElement->GetKey()))
763       Объявляет — FRigControlValue Value;
764       Вызывает Value.SetFromTransform(PoseElement.LocalTransform.Inverse(), ControlElement->Settings.ControlType, ControlElement->Settings.PrimaryAxis)
765       Объявляет — FRigSetControlValueInfo Info = {Value, true, FRigControlModifiedContext(InSetKey), false, false, false};
766       Вызывает ControlValues.Add(ControlElement->GetKey(), Info)
767       Вызывает ModifiedElements.Add(ControlElement)
771 Возвращает ModifiedElements
```

<a id="sym-34776"></a>

## UControlRig::InitializeFromCDO

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 774 · function

```
void UControlRig::InitializeFromCDO()
```

AST с фрагментами · строки 774–859

```
780 Если (!HasAnyFlags(RF_ClassDefaultObject) && GetGeneratedByAsset().GetObject() != nullptr)
782   Записывает в bNeedsInstanceInitialization значение true
785 Вызывает InitializeVMsFromCDO()
787 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
790 Если (!HasAnyFlags(RF_ClassDefaultObject))
792   Если (!IsRigModuleInstance())
797     Объявляет — URigHierarchy* DefaultHierarchy = nullptr;
798     Объявляет — FRigHierarchySettings* DefaultHierarchySettings = nullptr;
799     Объявляет — FRigElementKeyRedirector* DefaultElementKeyRedirector = nullptr;
800     Объявляет — FRigModuleSettings* DefaultRigModuleSettings = nullptr;
801     Если (TScriptInterface<IControlRigRuntimeAssetInterface> RuntimeAsset = GeneratedBy.GetObject())
803       Записывает в DefaultHierarchy значение RuntimeAsset->GetHierarchy()
804       Записывает в DefaultHierarchySettings значение &RuntimeAsset->GetHierarchySettings()
805       Записывает в DefaultElementKeyRedirector значение &RuntimeAsset->GetElementKeyRedirector()
806       Записывает в DefaultRigModuleSettings значение &RuntimeAsset->GetRigModuleSettings()
808     Иначе
808       Если (UControlRig* CDO = GetClass()->GetDefaultObject<UControlRig>())
810         Записывает в DefaultHierarchy значение CDO->GetHierarchy()
811         Записывает в DefaultHierarchySettings значение &CDO->HierarchySettings
812         Записывает в DefaultElementKeyRedirector значение &CDO->ElementKeyRedirector
813         Записывает в DefaultRigModuleSettings значение &CDO->RigModuleSettings
815     Объявляет — URigHierarchy* Hierarchy = GetHierarchy();
819     Объявляет — FRigHierarchyValidityBracket ValidityBracketA(Hierarchy);
820     Объявляет — FRigHierarchyValidityBracket ValidityBracketB(DefaultHierarchy);
822     Объявляет — TGuardValue<bool> Guard(Hierarchy->GetSuspendNotificationsFlag(), true);
823     Вызывает Hierarchy->CopyHierarchy(DefaultHierarchy)
824     Вызывает Hierarchy->ResetPoseToInitial(ERigElementType::All)
825     Записывает в bHierarchyInitializedThisFrame значение true
828     Ветка препроцессора — #if WITH_EDITOR
830       Вызывает DefaultHierarchy->RegisterListeningHierarchy(Hierarchy)
834     Вызывает Hierarchy->Notify(ERigHierarchyNotification::HierarchyReset, {})
837     Если (DefaultHierarchySettings)
839       Записывает в HierarchySettings значение *DefaultHierarchySettings
841     Если (DefaultElementKeyRedirector)
843       Записывает в ElementKeyRedirector значение FRigElementKeyRedirector(*DefaultElementKeyRedirector, Hierarchy)
845     Если (DefaultRigModuleSettings)
847       Записывает в RigModuleSettings значение *DefaultRigModuleSettings
851     Если (const URigHierarchy* CDOHierarchy = DefaultHierarchy)
853       Обновляет HierarchySettings.ProceduralElementLimit операцией += с CDOHierarchy->Num()
857   Вызывает ExternalVariableDataAssetLinks.Reset()
```

<a id="sym-34777"></a>

## UControlRig::FAnimAttributeContainerPtrScope::FAnimAttributeContainerPtrScope

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 861 · function

```
UControlRig::FAnimAttributeContainerPtrScope::FAnimAttributeContainerPtrScope(UControlRig * InControlRig,UE::Anim::FMeshAttributeContainer & InExternalContainer)
```

Границы Ctags · строки 861–866

```
864 Записывает в ControlRig значение InControlRig
865 Записывает в ControlRig->ExternalAnimAttributeContainer значение &InExternalContainer
```

<a id="sym-34778"></a>

## UControlRig::FAnimAttributeContainerPtrScope::~FAnimAttributeContainerPtrScope

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 868 · function

```
UControlRig::FAnimAttributeContainerPtrScope::~FAnimAttributeContainerPtrScope()
```

Выполняет присваивание ControlRig->ExternalAnimAttributeContainer из nullptr. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 868–873

```
872 Записывает в ControlRig->ExternalAnimAttributeContainer значение nullptr
```

<a id="sym-34779"></a>

## UControlRig::GetHostingActor

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 875 · function

```
AActor * UControlRig::GetHostingActor() const
```

AST · строки 875–878

```
877 Возвращает ObjectBinding ? ObjectBinding->GetHostingActor() : nullptr
```

<a id="sym-34780"></a>

## UControlRig::GetCategory

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 881 · function

```
FText UControlRig::GetCategory() const
```

Возвращает результат LOCTEXT с аргументами "DefaultControlRigCategory", "Animation|ControlRigs". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 881–884

```
883 Возвращает LOCTEXT("DefaultControlRigCategory", "Animation|ControlRigs")
```

<a id="sym-34781"></a>

## UControlRig::GetToolTipText

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 886 · function

```
FText UControlRig::GetToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "DefaultControlRigTooltip", "ControlRig". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 886–889

```
888 Возвращает LOCTEXT("DefaultControlRigTooltip", "ControlRig")
```

<a id="sym-34782"></a>

## UControlRig::AllConnectorsAreResolved

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 892 · function

```
bool UControlRig::AllConnectorsAreResolved(FString * OutFailureReason,FRigElementKey * OutConnector) const
```

AST · строки 892–943

```
894 Если (const URigHierarchy* Hierarchy = GetHierarchy())
899   Перебор — for(const FRigModuleConnector& Connector : GetRigModuleSettings().ExposedConnectors)
901     Если (Connector.Settings.bOptional)
903       Переходит к следующей итерации — continue;
906     Объявляет — const FRigElementKey ConnectorKey(*Connector.Name, ERigElementType::Connector);
907     Если (const FRigElementKeyRedirector::FCachedKeyArray* Cache = ElementKeyRedirector.Find(ConnectorKey))
909       Перебор — for(const FCachedRigElement& CachedRigElement : *Cache)
911         Объявляет — const bool bIsConnectorValid = const_cast<FCachedRigElement*>(&CachedRigElement)->UpdateCache(Hierarchy);
912         Если (!bIsConnectorValid)
914           Если (OutFailureReason)
916             Объявляет — static constexpr TCHAR Format[] = TEXT("Connector '%s%s' has invalid target '%s'.");
917             Записывает в *OutFailureReason значение FString::Printf(Format, *GetRigModulePrefix(), *Connector.Name, *CachedRigElement.GetKey().ToString())
919           Если (OutConnector)
921             Записывает в *OutConnector значение ConnectorKey
923           Возвращает false
927     Иначе
929       Если (OutFailureReason)
931         Объявляет — static constexpr TCHAR Format[] = TEXT("Connector '%s' is not resolved.");
932         Записывает в *OutFailureReason значение FString::Printf(Format, *Connector.Name)
934       Если (OutConnector)
936         Записывает в *OutConnector значение ConnectorKey
938       Возвращает false
942 Возвращает true
```

<a id="sym-34783"></a>

## UControlRig::CanExecute

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 945 · function

```
bool UControlRig::CanExecute() const
```

AST · строки 945–948

```
947 Возвращает Super::CanExecute() && GetHierarchy() != nullptr
```

<a id="sym-34784"></a>

## UControlRig::Execute

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 950 · function

```
bool UControlRig::Execute(const FName & InEventName)
```

AST с фрагментами · строки 950–1747

```
952 Если (!CanExecute())
954   Возвращает false
959 Если (InEventName != FRigUnit_PrepareForExecution::EventName)
961   Вызывает ensureMsgf(GetTypedOuter<UControlRig>() == nullptr, TEXT("UControlRig::Execute running from a nested rig in %s"), *GetPackage()->GetPathName())
966 Объявляет — bool bJustRanInit = false;
967 Если (bRequiresInitExecution && !IsReadOnly())
969   Объявляет — const TGuardValue<float> AbsoluteTimeGuard(AbsoluteTime, AbsoluteTime);
970   Объявляет — const TGuardValue<float> DeltaTimeGuard(DeltaTime, DeltaTime);
971   Если (!InitializeVM(InEventName))
973     Возвращает false
975   Записывает в bJustRanInit значение true
980 Объявляет — TConstArrayView<FName> LocalEventQueueToRun = EventQueueToRun.IsEmpty() ? EventQueue : EventQueueToRun;
982 Объявляет — const bool bIsEventInQueue = LocalEventQueueToRun.Contains(InEventName);
983 Объявляет — const bool bIsEventFirstInQueue = !LocalEventQueueToRun.IsEmpty() && LocalEventQueueToRun[0] == InEventName;
984 Объявляет — const bool bIsEventLastInQueue = !LocalEventQueueToRun.IsEmpty() && LocalEventQueueToRun.Last() == InEventName;
985 Объявляет — const bool bIsConstructionEvent = InEventName == FRigUnit_PrepareForExecution::EventName;
986 Объявляет — const bool bIsPostConstructionEvent = InEventName == FRigUnit_PostPrepareForExecution::EventName;
987 Объявляет — const bool bPostConstructionEventInQueue = LocalEventQueueToRun.Contains(FRigUnit_PostPrepareForExecution::EventName) && SupportsEvent(FRigUnit_PostPrepareForExecution::EventName);
988 Объявляет — const bool bPreForwardSolveInQueue = LocalEventQueueToRun.Contains(FRigUnit_PreBeginExecution::EventName);
989 Объявляет — const bool bPostForwardSolveInQueue = LocalEventQueueToRun.Contains(FRigUnit_PostBeginExecution::EventName);
990 Объявляет — const bool bIsPreForwardSolve = InEventName == FRigUnit_PreBeginExecution::EventName;
991 Объявляет — const bool bIsForwardSolve = InEventName == FRigUnit_BeginExecution::EventName;
992 Объявляет — const bool bIsPostForwardSolve = InEventName == FRigUnit_PostBeginExecution::EventName;
993 Объявляет — const bool bIsInteractionEvent = InEventName == FRigUnit_InteractionExecution::EventName;
995 Вызывает ensure(!HasAnyFlags(RF_ClassDefaultObject))
997 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
998 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_ControlRig_Execute)
1000 Объявляет — FRigVMExtendedExecuteContext& ExtendedExecuteContext = GetRigVMExtendedExecuteContext();
1002 Объявляет — TGuardValue<TFunction<void(const FName& InEventName)>> OnExecutionReachedExitCallback(ExtendedExecuteContext.OnExecutionReachedExitCallback, TFunction<void(const FName & InEventName)>([this](const FName& InEventName) { HandleExecutionReachedExit(InEventName); }));
1007 Объявляет — FControlRigExecuteContext& PublicContext = ExtendedExecuteContext.GetPublicDataSafe<FControlRigExecuteContext>();
1009 Ветка препроцессора — #if WITH_EDITOR
1010   Вызывает PublicContext.SetLog(RigVMLog)
1013 Вызывает PublicContext.SetEventName(InEventName)
1014 Вызывает PublicContext.SetDeltaTime(DeltaTime)
1015 Вызывает PublicContext.SetAbsoluteTime(AbsoluteTime)
1016 Вызывает PublicContext.SetFramesPerSecond(GetCurrentFramesPerSecond())
1017 Ветка препроцессора — #if WITH_EDITOR
1018   Вызывает PublicContext.SetHostBeingDebugged(bIsBeingDebugged)
1020 Ветка препроцессора — #if RIGVM_TRACE_ENABLED
1021   Вызывает PublicContext.SetHostPlayingRewindDebugTrace(bIsPlayingRewindDebugTrace)
1024 Ветка препроцессора — #if UE_RIGVM_DEBUG_EXECUTION
1025   Записывает в PublicContext.bDebugExecution значение bDebugExecutionEnabled
1028 Ветка препроцессора — #if WITH_EDITOR
1029   Если (!IsReadOnly())
1031     Вызывает ExtendedExecuteContext.SetInstructionVisitInfo(&InstructionVisitInfo)
1032     Вызывает ExtendedExecuteContext.SetDebugInfo(DebugInfo, false)
1034     Если (IsProfilingEnabled())
1036       Вызывает ExtendedExecuteContext.SetProfilingInfo(&ProfilingInfo)
1038     Иначе
1040       Вызывает ExtendedExecuteContext.SetProfilingInfo(nullptr)
1045 Объявляет — FRigUnitContext& Context = PublicContext.UnitContext;
1047 Объявляет — bool bEnableDrawInterface = false;
1048 Ветка препроцессора — #if WITH_EDITOR
1049   Объявляет — const bool bEnabledDuringGame = CVarControlRigEnableDrawInterfaceInGame->GetInt() != 0;
1050   Если (bEnabledDuringGame || !bIsRunningInPIE || UE_TRACE_CHANNELEXPR_IS_ENABLED(RigVMChannel))
1052     Записывает в bEnableDrawInterface значение true
1057 Если (!bIsEventInQueue || bIsEventFirstInQueue)
1060   Если (InEventName != FRigUnit_InteractionExecution::EventName || !bEvaluationTriggeredFromInteraction || !ContainsSimulation())
1062     Если (!IsReadOnly())
1064       Вызывает DrawInterface.Reset()
1069 Если (bEnableDrawInterface)
1071   Вызывает PublicContext.SetDrawInterface(&DrawInterface)
1073 Иначе
1075   Вызывает PublicContext.SetDrawInterface(nullptr)
1079 Записывает в Context.AnimAttributeContainer значение ExternalAnimAttributeContainer
1084 Если (GeneratedBy)
1086   Записывает в DrawContainer значение GeneratedBy->GetDrawContainer()
1088 Иначе
1088   Если (UControlRig* CDO = GetClass()->GetDefaultObject<UControlRig>())
1090     Записывает в DrawContainer значение CDO->DrawContainer
1092 Вызывает PublicContext.SetDrawContainer(&DrawContainer)
1095 Записывает в Context.DataSourceRegistry значение GetDataSourceRegistry()
1098 Записывает в Context.InteractionType значение InteractionType
1099 Записывает в Context.ElementsBeingInteracted значение ElementsBeingInteracted
1100 Записывает в PublicContext.Hierarchy значение GetHierarchy()
1101 Записывает в PublicContext.ControlRig значение this
1104 Записывает в Context.HierarchySettings значение HierarchySettings
1105 Вызывает check(PublicContext.Hierarchy)
1108 Вызывает PublicContext.OnAddShapeLibraryDelegate.BindUObject(this, &UControlRig::OnAddShapeLibrary)
1109 Вызывает PublicContext.OnShapeExistsDelegate.BindUObject(this, &UControlRig::OnShapeExists)
1112 Если (!HasAnyFlags(RF_ClassDefaultObject))
1114   Если (PublicContext.Hierarchy)
1116     Если (TScriptInterface<IControlRigRuntimeAssetInterface> RuntimeAsset = GeneratedBy.GetObject())
1118       Если (URigHierarchy* DefaultHierarchy = RuntimeAsset->GetHierarchy())
1120         Записывает в PublicContext.Hierarchy->DefaultHierarchyPtr значение DefaultHierarchy
1123     Иначе
1123       Если (UControlRig* CDO = Cast<UControlRig>(GetClass()->GetDefaultObject()))
1125         Если (URigHierarchy* DefaultHierarchy = CDO->GetHierarchy())
1127           Записывает в PublicContext.Hierarchy->DefaultHierarchyPtr значение DefaultHierarchy
1134 Объявляет — FRigHierarchyEnableControllerBracket DisableHierarchyController(PublicContext.Hierarchy, bIsConstructionEvent || bIsPostConstructionEvent);
1138 Если (USceneComponent* SceneComponent = GetOwningSceneComponent())
1140   Вызывает PublicContext.SetOwningComponent(SceneComponent)
1142 Иначе
1144   Вызывает PublicContext.SetOwningComponent(nullptr)
1146   Если (ObjectBinding.IsValid())
1148     Объявляет — AActor* HostingActor = ObjectBinding->GetHostingActor();
1149     Если (HostingActor)
1151       Вызывает PublicContext.SetOwningActor(HostingActor)
1153     Иначе
1153       Если (UObject* Owner = ObjectBinding->GetBoundObject())
1155         Вызывает PublicContext.SetWorld(Owner->GetWorld())
1159   Если (PublicContext.GetWorld() == nullptr)
1161     Если (UObject* Outer = GetOuter())
1163       Вызывает PublicContext.SetWorld(Outer->GetWorld())
1173 Если (PublicContext.IsRunningAConstructionEvent())
1175   Вызывает PublicContext.AssetUserData.Reset()
1176   Если (const TArray<UAssetUserData*>* ControlRigUserDataArray = GetAssetUserDataArray())
1178     Вызывает PublicContext.AssetUserData.Reserve(ControlRigUserDataArray->Num())
1179     Перебор — for(const UAssetUserData* ControlRigUserData : *ControlRigUserDataArray)
1181       Если (ControlRigUserData)
1183         Вызывает PublicContext.AssetUserData.Add(ControlRigUserData)
1191 Ветка препроцессора — #if WITH_EDITOR
1192   Объявляет — TSharedPtr<TGuardValue<bool>> RecordTransformsPerInstructionGuard;
1195 Объявляет — URigHierarchy* Hierarchy = GetHierarchy();
1196 Если (Hierarchy && !IsReadOnly())
1198   Вызывает Hierarchy->UpdateReferences(&PublicContext)
1200   Ветка препроцессора — #if WITH_EDITOR
1201     Объявляет — bool bRecordInstructionsAtRuntime = true;
1202     Если (const UObject* Outer = GetOuter())
1204       Если (Outer->IsA<UControlRigComponent>())
1206         Записывает в bRecordInstructionsAtRuntime значение false
1210     Если (IsNativeRig())
1212       Записывает в bRecordInstructionsAtRuntime значение false
1216     Если (!bIsPreForwardSolve && !bIsForwardSolve && !bIsPostForwardSolve)
1218       Записывает в bRecordInstructionsAtRuntime значение false
1221     Объявляет — bool bShouldResetRecords = !bIsEventInQueue || bIsEventFirstInQueue;
1222     Если (!bShouldResetRecords && bIsAdditive)
1226       Записывает в bShouldResetRecords значение InEventName == FRigUnit_PreBeginExecution::EventName
1229     Записывает в RecordTransformsPerInstructionGuard значение MakeShared<TGuardValue<bool>>(Hierarchy->bRecordInstructionsAtRuntime, bRecordInstructionsAtRuntime)
1230     Если (bShouldResetRecords)
1232       Вызывает ResetRecordedTransforms(InEventName)
1238 Если (IsExecuting())
1240   Вызывает UE_LOGF(LogControlRig, Warning, "%ls: Execute is being called recursively.", *GetPathName())
1241   Возвращает false
1243 Если (bIsConstructionEvent || bIsPostConstructionEvent)
1245   Если (IsRunningPreConstruction() || IsRunningPostConstruction())
1247     Вызывает UE_LOGF(LogControlRig, Warning, "%ls: Construction is being called recursively.", *GetPathName())
1248     Возвращает false
1252 Объявляет — bool bSuccess = true;
1255 Если (bIsConstructionEvent)
1257   Вызывает check(Hierarchy)
1261   Записывает в bContainsSimulation значение false
1265   Объявляет — const bool bConstructionModeEnabled = IsConstructionModeEnabled();
1267   Если (PreConstructionForUIEvent.IsBound())
1269     Объявляет — FControlRigBracketScope BracketScope(PreConstructionBracket);
1270     Вызывает PreConstructionForUIEvent.Broadcast(this, FRigUnit_PrepareForExecution::EventName)
1273   Ветка препроцессора — #if WITH_EDITOR
1276     Если (bConstructionModeEnabled)
1278       Вызывает ApplySelectionPoseForConstructionMode(InEventName)
1283   Объявляет — TGuardValue<bool> DisableSelectionNotifications(Hierarchy->GetController(true)->bSuspendSelectionNotifications, true);
1285   Объявляет — FRigPose CurrentPose;
1287   Если (bResetCurrentTransformsAfterConstruction && !IsReadOnly())
1289     Записывает в CurrentPose значение Hierarchy->GetPose(false, ERigElementType::ToResetAfterConstructionEvent, FRigElementKeyCollection())
1294   Ветка препроцессора — #if WITH_EDITOR
1295     Объявляет — FTransientControlScope TransientControlScope(Hierarchy);
1297   Если (!bHierarchyInitializedThisFrame && !IsReadOnly())
1299     Если ((bCopyHierarchyBeforeConstruction || bResetInitialTransformsBeforeConstruction))
1302       Объявляет — FRigPose InitialPose;
1303       Если (!bResetInitialTransformsBeforeConstruction)
1305         Записывает в InitialPose значение Hierarchy->GetPose(true, ERigElementType::ToResetAfterConstructionEvent, FRigElementKeyCollection())
1308       Если (bCopyHierarchyBeforeConstruction)
1310         Вызывает Hierarchy->ResetToDefault()
1313       Если (InitialPose.Num() > 0)
1315         Объявляет — const TGuardValue<bool> DisableRecordingCurveChanges(Hierarchy->GetRecordCurveChangesFlag(), false);
1316         Вызывает Hierarchy->SetPose(InitialPose, ERigTransformType::InitialLocal)
1321     Ветка препроцессора — #if WITH_EDITOR
1322       Объявляет — TUniquePtr<FTransientControlPoseScope> TransientControlPoseScope;
1323       Если (bConstructionModeEnabled)
1326         Записывает в TransientControlPoseScope значение MakeUnique<FTransientControlPoseScope>(this)
1330     Вызывает Hierarchy->ResetPoseToInitial(ERigElementType::All)
1333   Иначе
1335     Записывает в bHierarchyInitializedThisFrame значение false
1338   Вызывает RestoreShapeLibrariesFromCDO()
1340   Если (PreConstructionEvent.IsBound())
1342     Объявляет — FControlRigBracketScope BracketScope(PreConstructionBracket);
1343     Вызывает PreConstructionEvent.Broadcast(this, FRigUnit_PrepareForExecution::EventName)
1346   Записывает в bSuccess значение Execute_Internal(FRigUnit_PrepareForExecution::EventName)
1350   Если (!bPostConstructionEventInQueue)
1352     Вызывает Hierarchy->GetController()->SetHierarchySelection(SelectionBeforeInit)
1353     Вызывает ApplyElementOverrides()
1354     Вызывает EmitPostConstructionEventFinished()
1358   Если (CurrentPose.Num() > 0 && !IsReadOnly())
1360     Объявляет — const TGuardValue<bool> DisableRecordingCurveChanges(Hierarchy->GetRecordCurveChangesFlag(), false);
1361     Вызывает Hierarchy->SetPose(CurrentPose, ERigTransformType::CurrentLocal)
1366   Если (bConstructionModeEnabled && !IsReadOnly())
1368     Ветка препроцессора — #if WITH_EDITOR
1369       Объявляет — TUniquePtr<FTransientControlPoseScope> TransientControlPoseScope;
1370       Если (bConstructionModeEnabled)
1373         Записывает в TransientControlPoseScope значение MakeUnique<FTransientControlPoseScope>(this)
1376     Вызывает Hierarchy->ResetPoseToInitial(ERigElementType::Bone)
1380   Вызывает SendSelectionBeforeInitNotifications()
1382 Иначе
1384   Ветка препроцессора — #if WITH_EDITOR
1386     Если (InstructionVisitInfo.GetFirstEntryEventInEventQueue() == NAME_None && !LocalEventQueueToRun.IsEmpty() && VM)
1388       Вызывает InstructionVisitInfo.SetFirstEntryEventInEventQueue(LocalEventQueueToRun[0])
1392     Вызывает ApplyTransformOverrideForUserCreatedBones()
1394     Если (bEnableAnimAttributeTrace && ExternalAnimAttributeContainer != nullptr)
1396       Вызывает InputAnimAttributeSnapshot.CopyFrom(*ExternalAnimAttributeContainer)
1400   Если (PreExecutedEvent.IsBound())
1402     Объявляет — FControlRigBracketScope BracketScope(ExecuteBracket);
1403     Вызывает PreExecutedEvent.Broadcast(this, InEventName)
1406   Если (bIsPreForwardSolve || (bIsForwardSolve && !bPreForwardSolveInQueue))
1408     Если (PreForwardsSolveEvent.IsBound())
1410       Объявляет — FControlRigBracketScope BracketScope(PreForwardsSolveBracket);
1411       Вызывает PreForwardsSolveEvent.Broadcast(this, FRigUnit_BeginExecution::EventName)
1416   Записывает в bSuccess значение Execute_Internal(InEventName)
1418   Если (bIsPostConstructionEvent)
1421     Объявляет — TGuardValue<bool> DisableSelectionNotifications(Hierarchy->GetController(true)->bSuspendSelectionNotifications, true);
1422     Вызывает Hierarchy->GetController()->SetHierarchySelection(SelectionBeforeInit)
1424     Вызывает SendSelectionBeforeInitNotifications()
1425     Вызывает ApplyElementOverrides()
1426     Вызывает EmitPostConstructionEventFinished()
1429   Ветка препроцессора — #if WITH_EDITOR
1430     Если (bEnableAnimAttributeTrace && ExternalAnimAttributeContainer != nullptr)
1432       Вызывает OutputAnimAttributeSnapshot.CopyFrom(*ExternalAnimAttributeContainer)
1436   Если (bIsPostForwardSolve || (bIsForwardSolve && !bPostForwardSolveInQueue))
1438     Если (PostForwardsSolveEvent.IsBound())
1440       Объявляет — FControlRigBracketScope BracketScope(PostForwardsSolveBracket);
1441       Вызывает PostForwardsSolveEvent.Broadcast(this, FRigUnit_BeginExecution::EventName)
1446 Если (!bIsEventInQueue || bIsEventLastInQueue)
1448   Записывает в DeltaTime значение 0.f
1451 Если (ExecutedEvent.IsBound())
1453   Если (!IsAdditive() || InEventName != FRigUnit_InverseExecution::EventName)
1455     Объявляет — FControlRigBracketScope BracketScope(ExecuteBracket);
1456     Вызывает ExecutedEvent.Broadcast(this, InEventName)
1460 Ветка препроцессора — #if WITH_EDITOR
1463   Если (RigVMLog != nullptr && bEnableLogging)
1465     Если (bJustRanInit)
1467       Вызывает RigVMLog->KnownMessages.Reset()
1468       Вызывает LoggedMessages.Reset()
1470     Иначе
1470       Если (bIsEventLastInQueue)
1472         Перебор — for (const FRigVMLog::FLogEntry& Entry : RigVMLog->Entries)
1474           Если (Entry.FunctionName == NAME_None || Entry.InstructionIndex == INDEX_NONE || Entry.Message.IsEmpty())
1476             Переходит к следующей итерации — continue;
1479           Объявляет — FString PerInstructionMessage = FString::Printf( TEXT("Instruction[%d] '%s': '%s'"), Entry.InstructionIndex, *Entry.FunctionName.ToString(), *Entry.Message );
1487           Вызывает LogOnce(Entry.Severity, Entry.InstructionIndex, PerInstructionMessage)
1494 Цикл с условием — while(ControlUndoBracketIndex > 0)
1496   Объявляет — FRigEventContext EventContext;
1497   Записывает в EventContext.Event значение ERigEvent::CloseUndoBracket
1498   Записывает в EventContext.SourceEventName значение InEventName
1499   Записывает в EventContext.LocalTime значение PublicContext.GetAbsoluteTime()
1500   Вызывает HandleHierarchyEvent(Hierarchy, EventContext)
1503 Если (PublicContext.GetDrawInterface() && PublicContext.GetDrawContainer() && bIsEventLastInQueue)
1505   Если (!IsReadOnly())
1507     Вызывает PublicContext.GetDrawInterface()->Instructions.Append(PublicContext.GetDrawContainer()->Instructions)
1510   Объявляет — FRigHierarchyValidityBracket ValidityBracket(Hierarchy);
1512   Вызывает Hierarchy->ForEach<FRigControlElement>([this, Hierarchy](FRigControlElement* ControlElement) -> bool { const FRigControlSettings& Settings = ControlElement->Settings; if (Settings.IsVisible() && !Settings.bIsTransientControl && Settings.bDrawLimits && Settings.LimitEnabled.Contains(FRigControlLimitEnabled(true, true))) { FTransform Transform = Hierarchy->GetGlobalControlOffsetTransformByIndex(ControlElement->GetIndex()); FRigVMDrawInstruction Instruction(ERigVMDrawSettings::Lines, Settings.ShapeColor, 0.f, Transform); switch (Settings.ControlType) { case ERigControlType::Float: case ERigControlType::ScaleFloat: { if(Settings.LimitEnabled[0].IsOff()) { break; } FVector MinPos = FVector::ZeroVector; FVector MaxPos = FVector::ZeroVector; switch (Settings.PrimaryAxis) { case ERigControlAxis::X: { MinPos.X = Settings.MinimumValue.Get<float>(); MaxPos.X = Settings.MaximumValue.Get<float>(); break; } case ERigControlAxis::Y: { MinPos.Y = Settings.MinimumValue.Get<float>(); MaxPos.Y = Settings.MaximumValue.Get<float>(); break; } case ERigControlAxis::Z: { MinPos.Z = Settings.MinimumValue.Get<float>(); MaxPos.Z = Settings.MaximumValue.Get<float>(); break; } } Instruction.Positions.Add(MinPos); Instruction.Positions.Add(MaxPos); break; } case ERigControlType::Integer: { if(Settings.LimitEnabled[0].IsOff()) { break; } FVector MinPos = FVector::ZeroVector; FVector MaxPos = FVector::ZeroVector; switch (Settings.PrimaryAxis) { case ERigControlAxis::X: { MinPos.X = (float)Settings.MinimumValue.Get<int32>(); MaxPos.X = (float)Settings.MaximumValue.Get<int32>(); break; } case ERigControlAxis::Y: { MinPos.Y = (float)Settings.MinimumValue.Get<int32>(); MaxPos.Y = (float)Settings.MaximumValue.Get<int32>(); break; } case ERigControlAxis::Z: { MinPos.Z = (float)Settings.MinimumValue.Get<int32>(); MaxPos.Z = (float)Settings.MaximumValue.Get<int32>(); break; } } Instruction.Positions.Add(MinPos); Instruction.Positions.Add(MaxPos); break; } case ERigControlType::Vector2D: { if(Settings.LimitEnabled.Num() < 2) { break; } if(Settings.LimitEnabled[0].IsOff() && Settings.LimitEnabled[1].IsOff()) { break; } Instruction.PrimitiveType = ERigVMDrawSettings::LineStrip; FVector3f MinPos = Settings.MinimumValue.Get<FVector3f>(); FVector3f MaxPos = Settings.MaximumValue.Get<FVector3f>(); switch (Settings.PrimaryAxis) { case ERigControlAxis::X: { Instruction.Positions.Add(FVector(0.f, MinPos.X, MinPos.Y)); Instruction.Positions.Add(FVector(0.f, MaxPos.X, MinPos.Y)); Instruction.Positions.Add(FVector(0.f, MaxPos.X, MaxPos.Y)); Instruction.Positions.Add(FVector(0.f, MinPos.X, MaxPos.Y)); Instruction.Positions.Add(FVector(0.f, MinPos.X, MinPos.Y)); break; } case ERigControlAxis::Y: { Instruction.Positions.Add(FVector(MinPos.X, 0.f, MinPos.Y)); Instruction.Positions.Add(FVector(MaxPos.X, 0.f, MinPos.Y)); Instruction.Positions.Add(FVector(MaxPos.X, 0.f, MaxPos.Y)); Instruction.Positions.Add(FVector(MinPos.X, 0.f, MaxPos.Y)); Instruction.Positions.Add(FVector(MinPos.X, 0.f, MinPos.Y)); break; } case ERigControlAxis::Z: { Instruction.Positions.Add(FVector(MinPos.X, MinPos.Y, 0.f)); Instruction.Positions.Add(FVector(MaxPos.X, MinPos.Y, 0.f)); Instruction.Positions.Add(FVector(MaxPos.X, MaxPos.Y, 0.f)); Instruction.Positions.Add(FVector(MinPos.X, MaxPos.Y, 0.f)); Instruction.Positions.Add(FVector(MinPos.X, MinPos.Y, 0.f)); break; } } break; } case ERigControlType::Position: case ERigControlType::Scale: case ERigControlType::Transform: case ERigControlType::TransformNoScale: case ERigControlType::EulerTransform: { FVector3f MinPos = FVector3f::ZeroVector; FVector3f MaxPos = FVector3f::ZeroVector; // we only check the first three here // since we only consider translation anyway // for scale it's also the first three if(Settings.LimitEnabled.Num() < 3) { break; } if(!Settings.LimitEnabled[0].IsOn() && !Settings.LimitEnabled[1].IsOn() && !Settings.LimitEnabled[2].IsOn()) { break; } switch (Settings.ControlType) { case ERigControlType::Position: case ERigControlType::Scale: { MinPos = Settings.MinimumValue.Get<FVector3f>(); MaxPos = Settings.MaximumValue.Get<FVector3f>(); break; } case ERigControlType::Transform: { MinPos = Settings.MinimumValue.Get<FRigControlValue::FTransform_Float>().GetTranslation(); MaxPos = Settings.MaximumValue.Get<FRigControlValue::FTransform_Float>().GetTranslation(); break; } case ERigControlType::TransformNoScale: { MinPos = Settings.MinimumValue.Get<FRigControlValue::FTransformNoScale_Float>().GetTranslation(); MaxPos = Settings.MaximumValue.Get<FRigControlValue::FTransformNoScale_Float>().GetTranslation(); break; } case ERigControlType::EulerTransform: { MinPos = Settings.MinimumValue.Get<FRigControlValue::FEulerTransform_Float>().GetTranslation(); MaxPos = Settings.MaximumValue.Get<FRigControlValue::FEulerTransform_Float>().GetTranslation(); break; } } Instruction.Positions.Add(FVector(MinPos.X, MinPos.Y, MinPos.Z)); Instruction.Positions.Add(FVector(MaxPos.X, MinPos.Y, MinPos.Z)); Instruction.Positions.Add(FVector(MinPos.X, MaxPos.Y, MinPos.Z)); Instruction.Positions.Add(FVector(MaxPos.X, MaxPos.Y, MinPos.Z)); Instruction.Positions.Add(FVector(MinPos.X, MinPos.Y, MaxPos.Z)); Instruction.Positions.Add(FVector(MaxPos.X, MinPos.Y, MaxPos.Z)); Instruction.Positions.Add(FVector(MinPos.X, MaxPos.Y, MaxPos.Z)); Instruction.Positions.Add(FVector(MaxPos.X, MaxPos.Y, MaxPos.Z)); Instruction.Positions.Add(FVector(MinPos.X, MinPos.Y, MinPos.Z)); Instruction.Positions.Add(FVector(MinPos.X, MaxPos.Y, MinPos.Z)); Instruction.Positions.Add(FVector(MaxPos.X, MinPos.Y, MinPos.Z)); Instruction.Positions.Add(FVector(MaxPos.X, MaxPos.Y, MinPos.Z)); Instruction.Positions.Add(FVector(MinPos.X, MinPos.Y, MaxPos.Z)); Instruction.Positions.Add(FVector(MinPos.X, MaxPos.Y, MaxPos.Z)); Instruction.Positions.Add(FVector(MaxPos.X, MinPos.Y, MaxPos.Z)); Instruction.Positions.Add(FVector(MaxPos.X, MaxPos.Y, MaxPos.Z)); Instruction.Positions.Add(FVector(MinPos.X, MinPos.Y, MinPos.Z)); Instruction.Positions.Add(FVector(MinPos.X, MinPos.Y, MaxPos.Z)); Instruction.Positions.Add(FVector(MaxPos.X, MinPos.Y, MinPos.Z)); Instruction.Positions.Add(FVector(MaxPos.X, MinPos.Y, MaxPos.Z)); Instruction.Positions.Add(FVector(MinPos.X, MaxPos.Y, MinPos.Z)); Instruction.Positions.Add(FVector(MinPos.X, MaxPos.Y, MaxPos.Z)); Instruction.Positions.Add(FVector(MaxPos.X, MaxPos.Y, MinPos.Z)); Instruction.Positions.Add(FVector(MaxPos.X, MaxPos.Y, MaxPos.Z)); break; } } if (Instruction.Positions.Num() > 0) { DrawInterface.DrawInstruction(Instruction); } } return true; })
1736 Если (bIsInteractionEvent)
1738   Записывает в bInteractionJustBegan значение false
1741 Если (IsRunOnceEvent(InEventName))
1743   Вызывает RemoveRunOnceEvent(InEventName)
1746 Возвращает bSuccess
```

<a id="sym-34785"></a>

## UControlRig::Execute::__anoned1128070302

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 1003 · function

```
UControlRig::Execute::__anoned1128070302(const FName& InEventName)
```

Лямбда AST · строки 1003–1005

```
1002 Захват лямбды — [this]
1004 Вызывает HandleExecutionReachedExit(InEventName)
```

<a id="sym-34786"></a>

## UControlRig::Execute::__anoned1128070402

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 1513 · function

```
bool UControlRig::Execute::__anoned1128070402(FRigControlElement* ControlElement)
```

Лямбда AST · строки 1513–1733

```
1512 Захват лямбды — [this, Hierarchy]
1514 Объявляет — const FRigControlSettings& Settings = ControlElement->Settings;
1516 Если (Settings.IsVisible() && !Settings.bIsTransientControl && Settings.bDrawLimits && Settings.LimitEnabled.Contains(FRigControlLimitEnabled(true, true)))
1521   Объявляет — FTransform Transform = Hierarchy->GetGlobalControlOffsetTransformByIndex(ControlElement->GetIndex());
1522   Объявляет — FRigVMDrawInstruction Instruction(ERigVMDrawSettings::Lines, Settings.ShapeColor, 0.f, Transform);
1524   Выбор ветви — switch (Settings.ControlType)
1526     Ветка ERigControlType::Float
1527     Ветка ERigControlType::ScaleFloat
1529       Если (Settings.LimitEnabled[0].IsOff())
1531         Выходит из ближайшего цикла или switch — break;
1534       Объявляет — FVector MinPos = FVector::ZeroVector;
1535       Объявляет — FVector MaxPos = FVector::ZeroVector;
1537       Выбор ветви — switch (Settings.PrimaryAxis)
1539         Ветка ERigControlAxis::X
1541           Записывает в MinPos.X значение Settings.MinimumValue.Get<float>()
1542           Записывает в MaxPos.X значение Settings.MaximumValue.Get<float>()
1543           Выходит из ближайшего цикла или switch — break;
1545         Ветка ERigControlAxis::Y
1547           Записывает в MinPos.Y значение Settings.MinimumValue.Get<float>()
1548           Записывает в MaxPos.Y значение Settings.MaximumValue.Get<float>()
1549           Выходит из ближайшего цикла или switch — break;
1551         Ветка ERigControlAxis::Z
1553           Записывает в MinPos.Z значение Settings.MinimumValue.Get<float>()
1554           Записывает в MaxPos.Z значение Settings.MaximumValue.Get<float>()
1555           Выходит из ближайшего цикла или switch — break;
1559       Вызывает Instruction.Positions.Add(MinPos)
1560       Вызывает Instruction.Positions.Add(MaxPos)
1561       Выходит из ближайшего цикла или switch — break;
1563     Ветка ERigControlType::Integer
1565       Если (Settings.LimitEnabled[0].IsOff())
1567         Выходит из ближайшего цикла или switch — break;
1570       Объявляет — FVector MinPos = FVector::ZeroVector;
1571       Объявляет — FVector MaxPos = FVector::ZeroVector;
1573       Выбор ветви — switch (Settings.PrimaryAxis)
1575         Ветка ERigControlAxis::X
1577           Записывает в MinPos.X значение (float)Settings.MinimumValue.Get<int32>()
1578           Записывает в MaxPos.X значение (float)Settings.MaximumValue.Get<int32>()
1579           Выходит из ближайшего цикла или switch — break;
1581         Ветка ERigControlAxis::Y
1583           Записывает в MinPos.Y значение (float)Settings.MinimumValue.Get<int32>()
1584           Записывает в MaxPos.Y значение (float)Settings.MaximumValue.Get<int32>()
1585           Выходит из ближайшего цикла или switch — break;
1587         Ветка ERigControlAxis::Z
1589           Записывает в MinPos.Z значение (float)Settings.MinimumValue.Get<int32>()
1590           Записывает в MaxPos.Z значение (float)Settings.MaximumValue.Get<int32>()
1591           Выходит из ближайшего цикла или switch — break;
1595       Вызывает Instruction.Positions.Add(MinPos)
1596       Вызывает Instruction.Positions.Add(MaxPos)
1597       Выходит из ближайшего цикла или switch — break;
1599     Ветка ERigControlType::Vector2D
1601       Если (Settings.LimitEnabled.Num() < 2)
1603         Выходит из ближайшего цикла или switch — break;
1605       Если (Settings.LimitEnabled[0].IsOff() && Settings.LimitEnabled[1].IsOff())
1607         Выходит из ближайшего цикла или switch — break;
1610       Записывает в Instruction.PrimitiveType значение ERigVMDrawSettings::LineStrip
1611       Объявляет — FVector3f MinPos = Settings.MinimumValue.Get<FVector3f>();
1612       Объявляет — FVector3f MaxPos = Settings.MaximumValue.Get<FVector3f>();
1614       Выбор ветви — switch (Settings.PrimaryAxis)
1616         Ветка ERigControlAxis::X
1618           Вызывает Instruction.Positions.Add(FVector(0.f, MinPos.X, MinPos.Y))
1619           Вызывает Instruction.Positions.Add(FVector(0.f, MaxPos.X, MinPos.Y))
1620           Вызывает Instruction.Positions.Add(FVector(0.f, MaxPos.X, MaxPos.Y))
1621           Вызывает Instruction.Positions.Add(FVector(0.f, MinPos.X, MaxPos.Y))
1622           Вызывает Instruction.Positions.Add(FVector(0.f, MinPos.X, MinPos.Y))
1623           Выходит из ближайшего цикла или switch — break;
1625         Ветка ERigControlAxis::Y
1627           Вызывает Instruction.Positions.Add(FVector(MinPos.X, 0.f, MinPos.Y))
1628           Вызывает Instruction.Positions.Add(FVector(MaxPos.X, 0.f, MinPos.Y))
1629           Вызывает Instruction.Positions.Add(FVector(MaxPos.X, 0.f, MaxPos.Y))
1630           Вызывает Instruction.Positions.Add(FVector(MinPos.X, 0.f, MaxPos.Y))
1631           Вызывает Instruction.Positions.Add(FVector(MinPos.X, 0.f, MinPos.Y))
1632           Выходит из ближайшего цикла или switch — break;
1634         Ветка ERigControlAxis::Z
1636           Вызывает Instruction.Positions.Add(FVector(MinPos.X, MinPos.Y, 0.f))
1637           Вызывает Instruction.Positions.Add(FVector(MaxPos.X, MinPos.Y, 0.f))
1638           Вызывает Instruction.Positions.Add(FVector(MaxPos.X, MaxPos.Y, 0.f))
1639           Вызывает Instruction.Positions.Add(FVector(MinPos.X, MaxPos.Y, 0.f))
1640           Вызывает Instruction.Positions.Add(FVector(MinPos.X, MinPos.Y, 0.f))
1641           Выходит из ближайшего цикла или switch — break;
1644       Выходит из ближайшего цикла или switch — break;
1646     Ветка ERigControlType::Position
1647     Ветка ERigControlType::Scale
1648     Ветка ERigControlType::Transform
1649     Ветка ERigControlType::TransformNoScale
1650     Ветка ERigControlType::EulerTransform
1652       Объявляет — FVector3f MinPos = FVector3f::ZeroVector;
1653       Объявляет — FVector3f MaxPos = FVector3f::ZeroVector;
1658       Если (Settings.LimitEnabled.Num() < 3)
1660         Выходит из ближайшего цикла или switch — break;
1662       Если (!Settings.LimitEnabled[0].IsOn() && !Settings.LimitEnabled[1].IsOn() && !Settings.LimitEnabled[2].IsOn())
1664         Выходит из ближайшего цикла или switch — break;
1667       Выбор ветви — switch (Settings.ControlType)
1669         Ветка ERigControlType::Position
1670         Ветка ERigControlType::Scale
1672           Записывает в MinPos значение Settings.MinimumValue.Get<FVector3f>()
1673           Записывает в MaxPos значение Settings.MaximumValue.Get<FVector3f>()
1674           Выходит из ближайшего цикла или switch — break;
1676         Ветка ERigControlType::Transform
1678           Записывает в MinPos значение Settings.MinimumValue.Get<FRigControlValue::FTransform_Float>().GetTranslation()
1679           Записывает в MaxPos значение Settings.MaximumValue.Get<FRigControlValue::FTransform_Float>().GetTranslation()
1680           Выходит из ближайшего цикла или switch — break;
1682         Ветка ERigControlType::TransformNoScale
1684           Записывает в MinPos значение Settings.MinimumValue.Get<FRigControlValue::FTransformNoScale_Float>().GetTranslation()
1685           Записывает в MaxPos значение Settings.MaximumValue.Get<FRigControlValue::FTransformNoScale_Float>().GetTranslation()
1686           Выходит из ближайшего цикла или switch — break;
1688         Ветка ERigControlType::EulerTransform
1690           Записывает в MinPos значение Settings.MinimumValue.Get<FRigControlValue::FEulerTransform_Float>().GetTranslation()
1691           Записывает в MaxPos значение Settings.MaximumValue.Get<FRigControlValue::FEulerTransform_Float>().GetTranslation()
1692           Выходит из ближайшего цикла или switch — break;
1696       Вызывает Instruction.Positions.Add(FVector(MinPos.X, MinPos.Y, MinPos.Z))
1697       Вызывает Instruction.Positions.Add(FVector(MaxPos.X, MinPos.Y, MinPos.Z))
1698       Вызывает Instruction.Positions.Add(FVector(MinPos.X, MaxPos.Y, MinPos.Z))
1699       Вызывает Instruction.Positions.Add(FVector(MaxPos.X, MaxPos.Y, MinPos.Z))
1700       Вызывает Instruction.Positions.Add(FVector(MinPos.X, MinPos.Y, MaxPos.Z))
1701       Вызывает Instruction.Positions.Add(FVector(MaxPos.X, MinPos.Y, MaxPos.Z))
1702       Вызывает Instruction.Positions.Add(FVector(MinPos.X, MaxPos.Y, MaxPos.Z))
1703       Вызывает Instruction.Positions.Add(FVector(MaxPos.X, MaxPos.Y, MaxPos.Z))
1705       Вызывает Instruction.Positions.Add(FVector(MinPos.X, MinPos.Y, MinPos.Z))
1706       Вызывает Instruction.Positions.Add(FVector(MinPos.X, MaxPos.Y, MinPos.Z))
1707       Вызывает Instruction.Positions.Add(FVector(MaxPos.X, MinPos.Y, MinPos.Z))
1708       Вызывает Instruction.Positions.Add(FVector(MaxPos.X, MaxPos.Y, MinPos.Z))
1709       Вызывает Instruction.Positions.Add(FVector(MinPos.X, MinPos.Y, MaxPos.Z))
1710       Вызывает Instruction.Positions.Add(FVector(MinPos.X, MaxPos.Y, MaxPos.Z))
1711       Вызывает Instruction.Positions.Add(FVector(MaxPos.X, MinPos.Y, MaxPos.Z))
1712       Вызывает Instruction.Positions.Add(FVector(MaxPos.X, MaxPos.Y, MaxPos.Z))
1714       Вызывает Instruction.Positions.Add(FVector(MinPos.X, MinPos.Y, MinPos.Z))
1715       Вызывает Instruction.Positions.Add(FVector(MinPos.X, MinPos.Y, MaxPos.Z))
1716       Вызывает Instruction.Positions.Add(FVector(MaxPos.X, MinPos.Y, MinPos.Z))
1717       Вызывает Instruction.Positions.Add(FVector(MaxPos.X, MinPos.Y, MaxPos.Z))
1718       Вызывает Instruction.Positions.Add(FVector(MinPos.X, MaxPos.Y, MinPos.Z))
1719       Вызывает Instruction.Positions.Add(FVector(MinPos.X, MaxPos.Y, MaxPos.Z))
1720       Вызывает Instruction.Positions.Add(FVector(MaxPos.X, MaxPos.Y, MinPos.Z))
1721       Вызывает Instruction.Positions.Add(FVector(MaxPos.X, MaxPos.Y, MaxPos.Z))
1722       Выходит из ближайшего цикла или switch — break;
1726   Если (Instruction.Positions.Num() > 0)
1728     Вызывает DrawInterface.DrawInstruction(Instruction)
1732 Возвращает true
```

<a id="sym-34787"></a>

## UControlRig::Execute_Internal

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 1749 · function

```
bool UControlRig::Execute_Internal(const FName & InEventName)
```

AST · строки 1749–1852

```
1751 Если (!SupportsEvent(InEventName))
1753   Возвращает false
1758 Объявляет — TConstArrayView<FName> LocalEventQueueToRun = EventQueueToRun.IsEmpty() ? EventQueue : EventQueueToRun;
1764 Если (bRequiresInitExecution && !IsReadOnly())
1766   Объявляет — const TGuardValue<float> AbsoluteTimeGuard(AbsoluteTime, AbsoluteTime);
1767   Объявляет — const TGuardValue<float> DeltaTimeGuard(DeltaTime, DeltaTime);
1768   Если (!InitializeVM(InEventName))
1770     Возвращает false
1774 Если (IsRigModule() && InEventName != FRigUnit_ConnectorExecution::EventName)
1776   Объявляет — FString ConnectorWarning;
1777   Если (!AllConnectorsAreResolved(&ConnectorWarning))
1779     Ветка препроцессора — #if WITH_EDITOR
1780       Вызывает LogOnce(EMessageSeverity::Warning, INDEX_NONE, ConnectorWarning)
1782     Возвращает false
1786 Если (IsReadOnly())
1788   Возвращает true
1791 Если (VM)
1793   Объявляет — FRigVMExtendedExecuteContext& Context = GetRigVMExtendedExecuteContext();
1795   Объявляет — static constexpr TCHAR InvalidatedVMFormat[] = TEXT("%s: Invalidated VM - aborting execution.");
1796   Если (VM->IsNativized())
1798     Если (!IsValidLowLevel() || !VM->IsValidLowLevel())
1801       Вызывает UE_LOG(LogControlRig, Warning, InvalidatedVMFormat, *GetClass()->GetName())
1802       Возвращает false
1805   Иначе
1808     Если (!VM->IsContextValidForExecution(Context) || !IsValidLowLevel() || !VM->IsValidLowLevel() )
1813       Вызывает UE_LOG(LogControlRig, Warning, InvalidatedVMFormat, *GetClass()->GetName())
1814       Возвращает false
1818   Ветка препроцессора — #if UE_RIGVM_PROFILE_EXECUTE_UNITS_NUM
1819     Объявляет — const uint64 StartCycles = FPlatformTime::Cycles64();
1820     Если (ProfilingRunsLeft <= 0)
1822       Записывает в ProfilingRunsLeft значение UE_RIGVM_PROFILE_EXECUTE_UNITS_NUM
1823       Записывает в AccumulatedCycles значение 0
1827   Объявляет — URigHierarchy* Hierarchy = GetHierarchy();
1828   Объявляет — FRigHierarchyExecuteContextBracket HierarchyContextGuard(Hierarchy, &Context);
1831   Объявляет — FControlRigExecuteContext& PublicContext = Context.GetPublicDataSafe<FControlRigExecuteContext>();
1832   Объявляет — FControlRigExecuteContextRigModuleGuard RigModuleGuard(PublicContext, this);
1833   Объявляет — FRigHierarchyRedirectorGuard ElementRedirectorGuard(this);
1835   Объявляет — const bool bSuccess = VM->ExecuteVM(Context, InEventName) != ERigVMExecuteResult::Failed;
1837   Ветка препроцессора — #if UE_RIGVM_PROFILE_EXECUTE_UNITS_NUM
1838     Объявляет — const uint64 EndCycles = FPlatformTime::Cycles64();
1839     Объявляет — const uint64 Cycles = EndCycles - StartCycles;
1840     Обновляет AccumulatedCycles операцией += с Cycles
1841     Операция — ProfilingRunsLeft--
1842     Если (ProfilingRunsLeft == 0)
1844       Объявляет — const double Milliseconds = FPlatformTime::ToMilliseconds64(AccumulatedCycles);
1845       Вызывает UE_LOGF(LogControlRig, Display, "%ls: %d runs took %.03lfms.", *GetClass()->GetName(), UE_RIGVM_PROFILE_EXECUTE_UNITS_NUM, Milliseconds)
1849   Возвращает bSuccess
1851 Возвращает false
```

<a id="sym-34788"></a>

## UControlRig::RequestInit

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 1854 · function

```
void UControlRig::RequestInit()
```

AST · строки 1854–1858

```
1856 Вызывает RequestInitVMs()
1857 Вызывает RequestConstruction()
```

<a id="sym-34789"></a>

## UControlRig::RequestConstruction

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 1860 · function

```
void UControlRig::RequestConstruction()
```

AST · строки 1860–1864

```
1862 Вызывает RequestRunOnceEvent(FRigUnit_PrepareForExecution::EventName)
1863 Вызывает RequestRunOnceEvent(FRigUnit_PostPrepareForExecution::EventName)
```

<a id="sym-34790"></a>

## UControlRig::IsConstructionRequired

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 1866 · function

```
bool UControlRig::IsConstructionRequired() const
```

Возвращает результат IsRunOnceEvent с аргументами FRigUnit_PrepareForExecution::EventName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1866–1869

```
1868 Возвращает IsRunOnceEvent(FRigUnit_PrepareForExecution::EventName)
```

<a id="sym-34791"></a>

## UControlRig::SupportsBackwardsSolve

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 1871 · function

```
bool UControlRig::SupportsBackwardsSolve() const
```

Возвращает результат SupportsEvent с аргументами FRigUnit_InverseExecution::EventName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1871–1874

```
1873 Возвращает SupportsEvent(FRigUnit_InverseExecution::EventName)
```

<a id="sym-34792"></a>

## UControlRig::AdaptEventQueueForEvaluate

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 1876 · function

```
void UControlRig::AdaptEventQueueForEvaluate(TArray<FName> & InOutEventQueueToRun)
```

AST · строки 1876–1963

```
1878 Если (IsReplayEnabled())
1880   Вызывает check(Replay)
1883   Объявляет — const int32 NumTimes = Replay->InputTracks.GetNumTimes();
1885   Объявляет — int32 TimeIndex = GetReplayTimeIndex();
1886   Если (TimeIndex >= NumTimes || TimeIndex < 0)
1888     Записывает в TimeIndex значение 0
1889     Вызывает SetReplayTimeIndex(TimeIndex)
1891   Объявляет — const double TimeAtIndex = Replay->InputTracks.GetAbsoluteTime(TimeIndex);
1893   Вызывает InOutEventQueueToRun.Reset()
1894   Цикл с условием — while(TimeIndex < NumTimes)
1896     Объявляет — const FName EventFromReplay = Replay->InputTracks.GetRigVMEvent(TimeIndex);
1897     Вызывает InOutEventQueueToRun.Add(EventFromReplay)
1900     Если (TimeIndex != NumTimes - 1)
1902       Если (FMath::IsNearlyEqual(TimeAtIndex, Replay->InputTracks.GetAbsoluteTime(++TimeIndex)))
1904         Переходит к следующей итерации — continue;
1907     Выходит из ближайшего цикла или switch — break;
1909   Завершает вызов без значения
1912 Вызывает Super::AdaptEventQueueForEvaluate(InOutEventQueueToRun)
1914 Цикл — for (int32 i=0; i<InOutEventQueueToRun.Num(); ++i)
1916   Если (InOutEventQueueToRun[i] == FRigUnit_PrepareForExecution::EventName)
1918     Если (SupportsEvent(FRigUnit_PostPrepareForExecution::EventName))
1920       Операция — i++
1921       Вызывает InOutEventQueueToRun.Insert(FRigUnit_PostPrepareForExecution::EventName, i)
1924   Если (InOutEventQueueToRun[i] == FRigUnit_BeginExecution::EventName)
1926     Если (SupportsEvent(FRigUnit_PreBeginExecution::EventName))
1928       Вызывает InOutEventQueueToRun.Insert(FRigUnit_PreBeginExecution::EventName, i)
1929       Операция — i++
1931     Если (SupportsEvent(FRigUnit_PostBeginExecution::EventName))
1933       Операция — i++
1934       Вызывает InOutEventQueueToRun.Insert(FRigUnit_PostBeginExecution::EventName, i)
1939 Если (InteractionType != (uint8)EControlRigInteractionType::None)
1941   Объявляет — static const FName& InteractionEvent = FRigUnit_InteractionExecution::EventName;
1942   Если (SupportsEvent(InteractionEvent))
1944     Если (InOutEventQueueToRun.IsEmpty())
1946       Вызывает InOutEventQueueToRun.Add(InteractionEvent)
1948     Иначе
1948       Если (!InOutEventQueueToRun.Contains(FRigUnit_PrepareForExecution::EventName))
1952         Вызывает InOutEventQueueToRun.Insert(InteractionEvent, InOutEventQueueToRun.Num() - 1)
1956   Если (ContainsSimulation() && bEvaluationTriggeredFromInteraction)
1958     Вызывает InOutEventQueueToRun.Remove(FRigUnit_BeginExecution::EventName)
1959     Вызывает InOutEventQueueToRun.Remove(FRigUnit_PreBeginExecution::EventName)
1960     Вызывает InOutEventQueueToRun.Remove(FRigUnit_PostBeginExecution::EventName)
```

<a id="sym-34793"></a>

## UControlRig::GetMappableNodeData

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 1965 · function

```
void UControlRig::GetMappableNodeData(TArray<FName> & OutNames,TArray<FNodeItem> & OutNodeItems) const
```

AST с фрагментами · строки 1965–1988

```
1967 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC() OutNames.Reset()
1970 Вызывает OutNodeItems.Reset()
1972 Вызывает check(DynamicHierarchy)
1975 Вызывает DynamicHierarchy->ForEach<FRigBoneElement>([&OutNames, &OutNodeItems, this](FRigBoneElement* BoneElement) -> bool { OutNames.Add(BoneElement->GetFName()); FRigElementKey ParentKey = DynamicHierarchy->GetFirstParent(BoneElement->GetKey()); if(ParentKey.Type != ERigElementType::Bone) { ParentKey.Name = NAME_None; } const FTransform GlobalInitial = DynamicHierarchy->GetGlobalTransformByIndex(BoneElement->GetIndex(), true); OutNodeItems.Add(FNodeItem(ParentKey.Name, GlobalInitial)); return true; })
```

<a id="sym-34794"></a>

## UControlRig::GetMappableNodeData::__anoned1128070502

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 1976 · function

```
bool UControlRig::GetMappableNodeData::__anoned1128070502(FRigBoneElement* BoneElement)
```

Лямбда AST · строки 1976–1987

```
1975 Захват лямбды — [&OutNames, &OutNodeItems, this]
1977 Вызывает OutNames.Add(BoneElement->GetFName())
1978 Объявляет — FRigElementKey ParentKey = DynamicHierarchy->GetFirstParent(BoneElement->GetKey());
1979 Если (ParentKey.Type != ERigElementType::Bone)
1981   Записывает в ParentKey.Name значение NAME_None
1984 Объявляет — const FTransform GlobalInitial = DynamicHierarchy->GetGlobalTransformByIndex(BoneElement->GetIndex(), true);
1985 Вызывает OutNodeItems.Add(FNodeItem(ParentKey.Name, GlobalInitial))
1986 Возвращает true
```

<a id="sym-34795"></a>

## UControlRig::GetDataSourceRegistry

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 1990 · function

```
UAnimationDataSourceRegistry * UControlRig::GetDataSourceRegistry()
```

AST · строки 1990–2017

```
1992 Если (DataSourceRegistry)
1994   Если (DataSourceRegistry->GetOuter() != this)
1996     Записывает в DataSourceRegistry значение nullptr
1999 Если (DataSourceRegistry == nullptr)
2001   Записывает в DataSourceRegistry значение NewObject<UAnimationDataSourceRegistry>(this, NAME_None, RF_Transient)
2003   Если (!IsInGameThread())
2007     Операция — (void)DataSourceRegistry->AtomicallyClearInternalFlags(EInternalObjectFlags::Async)
2010   Если (HasAnyFlags(RF_ClassDefaultObject) && GetClass()->IsNative())
2012     Вызывает DataSourceRegistry->AddToRoot()
2016 Возвращает DataSourceRegistry
```

<a id="sym-34796"></a>

## UControlRig::PostReinstanceCallback

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 2021 · function

```
void UControlRig::PostReinstanceCallback(const UControlRig * Old)
```

AST с фрагментами · строки 2021–2027

```
2023 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
2025 Записывает в ObjectBinding значение Old->ObjectBinding
2026 Вызывает Initialize()
```

<a id="sym-34797"></a>

## UControlRig::FindControlRigs

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 2031 · function

```
TArray<UControlRig * > UControlRig::FindControlRigs(UObject * Outer,TSubclassOf<UControlRig> OptionalClass)
```

AST · строки 2031–2081

```
2033 Объявляет — TArray<UControlRig*> Result;
2035 Если (Outer == nullptr)
2037   Возвращает Result
2040 Объявляет — AActor* OuterActor = Cast<AActor>(Outer);
2041 Если (OuterActor == nullptr)
2043   Записывает в OuterActor значение Outer->GetTypedOuter<AActor>()
2046 Цикл — for (TObjectIterator<UControlRig> Itr; Itr; ++Itr)
2048   Объявляет — UControlRig* RigInstance = *Itr;
2049   Если (OptionalClass == nullptr || RigInstance->GetClass()->IsChildOf(OptionalClass))
2051     Если (RigInstance->IsInOuter(Outer))
2053       Вызывает Result.Add(RigInstance)
2054       Переходит к следующей итерации — continue;
2057     Если (OuterActor)
2059       Если (RigInstance->IsInOuter(OuterActor))
2061         Вызывает Result.Add(RigInstance)
2062         Переходит к следующей итерации — continue;
2065       Если (TSharedPtr<IControlRigObjectBinding> Binding = RigInstance->GetObjectBinding())
2067         Если (AActor* Actor = Binding->GetHostingActor())
2069           Если (Actor == OuterActor)
2071             Вызывает Result.Add(RigInstance)
2072             Переходит к следующей итерации — continue;
2080 Возвращает Result
```

<a id="sym-34798"></a>

## UControlRig::Serialize

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 2083 · function

```
void UControlRig::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 2083–2107

```
2085 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
2086 Вызывает UE_RIGVM_ARCHIVETRACE_SCOPE(Ar, FString::Printf(TEXT("UControlRig(%s)"), *GetName()))
2088 Вызывает Super::Serialize(Ar)
2089 Вызывает UE_RIGVM_ARCHIVETRACE_ENTRY(Ar, TEXT("Super::Serialize"))
2091 Вызывает Ar.UsingCustomVersion(FControlRigObjectVersion::GUID)
2096 Если (Ar.CustomVer(FControlRigObjectVersion::GUID) >= FControlRigObjectVersion::ControlRigStoresPhysicsSolvers)
2098   Объявляет — TArray<FRigPhysicsSolverDescription> TempSolvers;
2099   Операция — Ar << TempSolvers
2100   Вызывает UE_RIGVM_ARCHIVETRACE_ENTRY(Ar, TEXT("PhysicsSolvers"))
2103 Если (Ar.IsObjectReferenceCollector())
2105   Операция — Ar << OverrideAssets
```

<a id="sym-34799"></a>

## UControlRig::PostLoad

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 2109 · function

```
void UControlRig::PostLoad()
```

AST · строки 2109–2146

```
2111 Вызывает Super::PostLoad()
2113 Если (HasAnyFlags(RF_ClassDefaultObject))
2115   Если (DynamicHierarchy)
2119     Вызывает DynamicHierarchy->SetFlags(DynamicHierarchy->GetFlags() | RF_Public | RF_DefaultSubObject)
2123 Объявляет — FRigInfluenceMapPerEvent NewInfluences;
2124 Цикл — for(int32 MapIndex = 0; MapIndex < Influences.Num(); MapIndex++)
2126   Объявляет — FRigInfluenceMap Map = Influences[MapIndex];
2127   Объявляет — FName EventName = Map.GetEventName();
2129   Если (EventName == TEXT("Update"))
2131     Записывает в EventName значение FRigUnit_BeginExecution::EventName
2133   Иначе
2133     Если (EventName == TEXT("Inverse"))
2135       Записывает в EventName значение FRigUnit_InverseExecution::EventName
2138   Вызывает NewInfluences.FindOrAdd(EventName).Merge(Map, true)
2140 Записывает в Influences значение NewInfluences
2142 Если (DynamicHierarchy)
2144   Записывает в DynamicHierarchy->bUsePreferredEulerAngles значение !bIsAdditive
```

<a id="sym-34800"></a>

## UControlRig::GetAssetReference

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 2148 · function

```
FControlRigAssetStrongReference UControlRig::GetAssetReference() const
```

AST · строки 2148–2168

```
2150 Объявляет — FControlRigAssetStrongReference Result;
2151 Если (GeneratedBy)
2153   Если (UControlRigRuntimeAsset* RuntimeAsset = Cast<UControlRigRuntimeAsset>(GeneratedBy.GetObject()))
2155     Вызывает Result.Set(RuntimeAsset)
2159 Иначе
2159   Если (URigVMBlueprintGeneratedClass* GeneratedClass = Cast<URigVMBlueprintGeneratedClass>(GetClass()))
2161     Вызывает Result.Set(TSubclassOf<UControlRig>(GeneratedClass))
2163   Иначе
2163     Если (GetClass() == UFKControlRig::StaticClass())
2165       Вызывает Result.Set(TSubclassOf<UControlRig>(UFKControlRig::StaticClass()))
2167 Возвращает Result
```

<a id="sym-34801"></a>

## UControlRig::GetRigModuleSettings

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 2170 · function

```
const FRigModuleSettings & UControlRig::GetRigModuleSettings() const
```

Границы Ctags · строки 2170–2185

```
2172 Если (HasAnyFlags(RF_ClassDefaultObject))
2174   Возвращает RigModuleSettings
2176 Если (TScriptInterface<IControlRigRuntimeAssetInterface> RuntimeAsset = GeneratedBy.GetObject())
2178   Возвращает RuntimeAsset->GetRigModuleSettings()
2180 Иначе
2180   Если (const UControlRig* CDO = Cast<UControlRig>(GetClass()->GetDefaultObject()))
2182     Возвращает CDO->GetRigModuleSettings()
2184 Возвращает RigModuleSettings
```

<a id="sym-34802"></a>

## UControlRig::IsRigModule

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 2187 · function

```
bool UControlRig::IsRigModule() const
```

AST · строки 2187–2190

```
2189 Возвращает GetRigModuleSettings().IsValidModule(false)
```

<a id="sym-34803"></a>

## UControlRig::IsRigModuleInstance

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 2192 · function

```
bool UControlRig::IsRigModuleInstance() const
```

AST · строки 2192–2199

```
2194 Если (IsRigModule())
2196   Возвращает GetParentRig() != nullptr
2198 Возвращает false
```

<a id="sym-34804"></a>

## UControlRig::IsModularRig

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 2201 · function

```
bool UControlRig::IsModularRig() const
```

AST · строки 2201–2208

```
2203 Если (const UClass* Class = GetClass())
2205   Возвращает Class->IsChildOf(UModularRig::StaticClass())
2207 Возвращает false
```

<a id="sym-34805"></a>

## UControlRig::IsStandaloneRig

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 2210 · function

```
bool UControlRig::IsStandaloneRig() const
```

AST · строки 2210–2213

```
2212 Возвращает !IsModularRig()
```

<a id="sym-34806"></a>

## UControlRig::IsNativeRig

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 2215 · function

```
bool UControlRig::IsNativeRig() const
```

AST · строки 2215–2222

```
2217 Если (const UClass* Class = GetClass())
2219   Возвращает Class->IsNative()
2221 Возвращает false
```

<a id="sym-34807"></a>

## UControlRig::GetParentRig

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 2224 · function

```
UControlRig * UControlRig::GetParentRig() const
```

AST · строки 2224–2227

```
2226 Возвращает GetTypedOuter<UControlRig>()
```

<a id="sym-34808"></a>

## UControlRig::GetRigModulePrefix

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 2229 · function

```
const FString & UControlRig::GetRigModulePrefix() const
```

Границы Ctags · строки 2229–2251

```
2231 Если (IsRigModule())
2233   Объявляет — auto& [CachedPrefixName, CachedPrefixString] = RigModulePrefix;
2234   Если (IsRigModuleInstance() || GetRigModuleSettings().Identifier.Name.IsEmpty())
2236     Если (!CachedPrefixName.IsEqual(GetFName(), ENameCase::CaseSensitive) || CachedPrefixString.IsEmpty())
2238       Записывает в CachedPrefixString значение GetFName().ToString() + FRigHierarchyModulePath::ModuleNameSuffix
2239       Записывает в CachedPrefixName значение GetFName()
2242   Иначе
2244     Записывает в CachedPrefixString значение GetRigModuleSettings().Identifier.Name + FRigHierarchyModulePath::ModuleNameSuffix
2246   Возвращает CachedPrefixString
2249 Объявляет — static const FString EmptyPrefix;
2250 Возвращает EmptyPrefix
```

<a id="sym-34809"></a>

## UControlRig::GetElementKeyRedirector

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 2253 · function

```
FRigElementKeyRedirector & UControlRig::GetElementKeyRedirector()
```

Границы Ctags · строки 2253–2269

```
2256 Если (IsRigModuleInstance())
2258   Возвращает ElementKeyRedirector
2262 Если (IsRigModule())
2264   Возвращает ElementKeyRedirector
2267 Объявляет — static FRigElementKeyRedirector EmptyRedirector = FRigElementKeyRedirector();
2268 Возвращает EmptyRedirector
```

<a id="sym-34810"></a>

## UControlRig::SetElementKeyRedirector

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 2271 · function

```
void UControlRig::SetElementKeyRedirector(const FRigElementKeyRedirector InElementRedirector)
```

Выполняет присваивание ElementKeyRedirector из InElementRedirector. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2271–2274

```
2273 Записывает в ElementKeyRedirector значение InElementRedirector
```

<a id="sym-34811"></a>

## UControlRig::AvailableControls

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 2276 · function

```
TArray<FRigControlElement * > UControlRig::AvailableControls() const
```

AST · строки 2276–2283

```
2278 Если (DynamicHierarchy)
2280   Возвращает DynamicHierarchy->GetElementsOfType<FRigControlElement>()
2282 Возвращает TArray<FRigControlElement*>()
```

<a id="sym-34812"></a>

## UControlRig::FindControl

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 2285 · function

```
FRigControlElement * UControlRig::FindControl(const FName & InControlName) const
```

AST · строки 2285–2300

```
2287 Если (DynamicHierarchy == nullptr)
2289   Возвращает nullptr
2293 Объявляет — const FRigElementKey ControlKey(InControlName, ERigElementType::Control);
2294 Если (FRigControlElement* Control = DynamicHierarchy->Find<FRigControlElement>(ControlKey))
2296   Возвращает Control
2299 Возвращает nullptr
```

<a id="sym-34813"></a>

## UControlRig::IsConstructionModeEnabled

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 2302 · function

```
bool UControlRig::IsConstructionModeEnabled() const
```

AST · строки 2302–2305

```
2304 Возвращает EventQueueToRun.Num() == 1 && EventQueueToRun.Contains(FRigUnit_PrepareForExecution::EventName)
```

<a id="sym-34814"></a>

## UControlRig::SetupControlFromGlobalTransform

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 2307 · function

```
FTransform UControlRig::SetupControlFromGlobalTransform(const FName & InControlName,const FTransform & InGlobalTransform)
```

AST · строки 2307–2330

```
2309 Если (IsConstructionModeEnabled())
2311   Объявляет — FRigControlElement* ControlElement = FindControl(InControlName);
2312   Если (ControlElement && !ControlElement->Settings.bIsTransientControl)
2314     Объявляет — const FTransform ParentTransform = GetHierarchy()->GetParentTransform(ControlElement, ERigTransformType::CurrentGlobal);
2315     Объявляет — const FTransform OffsetTransform = InGlobalTransform.GetRelativeTransform(ParentTransform);
2316     Вызывает GetHierarchy()->SetControlOffsetTransform(ControlElement, OffsetTransform, ERigTransformType::InitialLocal, true, false)
2317     Вызывает GetHierarchy()->SetControlOffsetTransform(ControlElement, OffsetTransform, ERigTransformType::CurrentLocal, true, false)
2319     Если (URigHierarchy* DefaultHierarchy = GetHierarchy()->GetDefaultHierarchy())
2321       Если (FRigControlElement* DefaultControlElement = DefaultHierarchy->Find<FRigControlElement>(ControlElement->GetKey()))
2323         Вызывает DefaultHierarchy->SetControlOffsetTransform(DefaultControlElement, OffsetTransform, ERigTransformType::InitialLocal, true, true)
2324         Вызывает DefaultHierarchy->SetControlOffsetTransform(DefaultControlElement, OffsetTransform, ERigTransformType::CurrentLocal, true, true)
2329 Возвращает InGlobalTransform
```

<a id="sym-34815"></a>

## UControlRig::CreateRigControlsForCurveContainer

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 2332 · function

```
void UControlRig::CreateRigControlsForCurveContainer()
```

AST · строки 2332–2367

```
2334 Объявляет — const bool bCreateFloatControls = CVarControlRigCreateFloatControlsForCurves->GetInt() == 0 ? false : true;
2335 Если (bCreateFloatControls && DynamicHierarchy)
2337   Объявляет — URigHierarchyController* Controller = DynamicHierarchy->GetController(true);
2338   Если (Controller == nullptr)
2340     Завершает вызов без значения
2342   Объявляет — static const FString CtrlPrefix(TEXT("CTRL_"));
2344   Вызывает DynamicHierarchy->ForEach<FRigCurveElement>([this, Controller](FRigCurveElement* CurveElement) -> bool { const FString Name = CurveElement->GetFName().ToString(); if (Name.Contains(CtrlPrefix) && !DynamicHierarchy->Contains(FRigElementKey(*Name, ERigElementType::Curve))) { FRigControlSettings Settings; Settings.AnimationType = ERigControlAnimationType::AnimationChannel; Settings.ControlType = ERigControlType::Float; Settings.bIsCurve = true; Settings.bDrawLimits = false; FRigControlValue Value; Value.Set<float>(CurveElement->Get()); Controller->AddControl(CurveElement->GetFName(), FRigElementKey(), Settings, Value, FTransform::Identity, FTransform::Identity); } return true; })
2365   Вызывает ControlModified().AddUObject(this, &UControlRig::HandleOnControlModified)
```

<a id="sym-34816"></a>

## UControlRig::CreateRigControlsForCurveContainer::__anoned1128070602

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 2345 · function

```
bool UControlRig::CreateRigControlsForCurveContainer::__anoned1128070602(FRigCurveElement* CurveElement)
```

Лямбда AST · строки 2345–2363

```
2344 Захват лямбды — [this, Controller]
2346 Объявляет — const FString Name = CurveElement->GetFName().ToString();
2348 Если (Name.Contains(CtrlPrefix) && !DynamicHierarchy->Contains(FRigElementKey(*Name, ERigElementType::Curve)))
2350   Объявляет — FRigControlSettings Settings;
2351   Записывает в Settings.AnimationType значение ERigControlAnimationType::AnimationChannel
2352   Записывает в Settings.ControlType значение ERigControlType::Float
2353   Записывает в Settings.bIsCurve значение true
2354   Записывает в Settings.bDrawLimits значение false
2356   Объявляет — FRigControlValue Value;
2357   Вызывает Value.Set<float>(CurveElement->Get())
2359   Вызывает Controller->AddControl(CurveElement->GetFName(), FRigElementKey(), Settings, Value, FTransform::Identity, FTransform::Identity)
2362 Возвращает true
```

<a id="sym-34817"></a>

## UControlRig::HandleOnControlModified

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 2369 · function

```
void UControlRig::HandleOnControlModified(UControlRig * Subject,FRigControlElement * Control,const FRigControlModifiedContext & Context)
```

AST · строки 2369–2376

```
2371 Если (Control->Settings.bIsCurve && DynamicHierarchy)
2373   Объявляет — const FRigControlValue Value = DynamicHierarchy->GetControlValue(Control, IsConstructionModeEnabled() ? ERigControlValueType::Initial : ERigControlValueType::Current);
2374   Вызывает DynamicHierarchy->SetCurveValue(FRigElementKey(Control->GetFName(), ERigElementType::Curve), Value.Get<float>())
```

<a id="sym-34818"></a>

## UControlRig::IsCurveControl

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 2378 · function

```
bool UControlRig::IsCurveControl(const FRigControlElement * InControlElement) const
```

AST · строки 2378–2381

```
2380 Возвращает InControlElement->Settings.bIsCurve
```

<a id="sym-34819"></a>

## UControlRig::GetControlGlobalTransform

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 2383 · function

```
FTransform UControlRig::GetControlGlobalTransform(const FName & InControlName) const
```

AST · строки 2383–2390

```
2385 Если (DynamicHierarchy == nullptr)
2387   Возвращает FTransform::Identity
2389 Возвращает DynamicHierarchy->GetGlobalTransform(FRigElementKey(InControlName, ERigElementType::Control), false)
```

<a id="sym-34820"></a>

## UControlRig::GetControlValue

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 2392 · function

```
FRigControlValue UControlRig::GetControlValue(FRigControlElement * InControl,const ERigControlValueType & InValueType) const
```

AST · строки 2392–2417

```
2394 Если (bIsAdditive && InValueType == ERigControlValueType::Current)
2396   Объявляет — const int32 ControlIndex = ControlsAfterBackwardsSolve.GetIndex(InControl->GetKey());
2397   Если (ControlIndex != INDEX_NONE)
2400     Если (!InControl->CanTreatAsAdditive())
2402       Возвращает GetHierarchy()->GetControlValue(InControl, InValueType)
2406     Объявляет — const FRigPoseElement& AnimPose = ControlsAfterBackwardsSolve[ControlIndex];
2407     Объявляет — const FRigControlValue& CurrentValue = GetHierarchy()->GetControlValue(InControl, InValueType, false);
2408     Объявляет — const FTransform FinalTransform = CurrentValue.GetAsTransform(InControl->Settings.ControlType, InControl->Settings.PrimaryAxis);
2409     Объявляет — FTransform AdditiveTransform = FinalTransform * AnimPose.LocalTransform.Inverse();
2410     Вызывает AdditiveTransform.SetRotation(AdditiveTransform.GetRotation().GetNormalized())
2411     Объявляет — FRigControlValue AdditiveValue;
2412     Вызывает AdditiveValue.SetFromTransform(AdditiveTransform, InControl->Settings.ControlType, InControl->Settings.PrimaryAxis)
2413     Возвращает AdditiveValue
2416 Возвращает GetHierarchy()->GetControlValue(InControl, InValueType)
```

<a id="sym-34821"></a>

## UControlRig::SetControlValueImpl

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 2419 · function

```
void UControlRig::SetControlValueImpl(const FName & InControlName,const FRigControlValue & InValue,bool bNotify,const FRigControlModifiedContext & Context,bool bSetupUndo,bool bPrintPythonCommnds,bool bFixEulerFlips)
```

AST · строки 2419–2452

```
2423 Вызывает ResetEvaluationsLeft()
2425 Объявляет — const FRigElementKey Key(InControlName, ERigElementType::Control);
2427 Объявляет — FRigControlElement* ControlElement = DynamicHierarchy->Find<FRigControlElement>(Key);
2428 Если (ControlElement == nullptr)
2430   Завершает вызов без значения
2432 Если (bIsAdditive)
2435   Объявляет — FRigSetControlValueInfo Info = {InValue, bNotify, Context, bSetupUndo, bPrintPythonCommnds, bFixEulerFlips};
2436   Вызывает ControlValues.Add(ControlElement->GetKey(), Info)
2437   Если (Context.SetKey == EControlRigSetKey::Always && IsInGameThread())
2440     Вызывает Evaluate_AnyThread()
2443 Иначе
2445   Вызывает DynamicHierarchy->SetControlValue(ControlElement, InValue, ERigControlValueType::Current, bSetupUndo, false, bPrintPythonCommnds, bFixEulerFlips)
2447   Если (bNotify && OnControlModified.IsBound())
2449     Вызывает OnControlModified.Broadcast(this, ControlElement, Context)
```

<a id="sym-34822"></a>

## UControlRig::SwitchToParent

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 2454 · function

```
void UControlRig::SwitchToParent(const FRigElementKey & InElementKey,const FRigElementKey & InNewParentKey,bool bInitial,bool bAffectChildren)
```

AST · строки 2454–2484

```
2456 Объявляет — FRigBaseElement* Element = DynamicHierarchy->Find<FRigBaseElement>(InElementKey);
2457 Если (Element == nullptr)
2459   Завершает вызов без значения
2461 Если (InNewParentKey.Type != ERigElementType::Reference)
2463   Объявляет — FRigBaseElement* Parent = DynamicHierarchy->Find<FRigBaseElement>(InNewParentKey);
2464   Если (Parent == nullptr)
2466     Завершает вызов без значения
2469 Если (bIsAdditive)
2471   Объявляет — FRigSwitchParentInfo Info;
2472   Записывает в Info.NewParent значение InNewParentKey
2473   Записывает в Info.bInitial значение bInitial
2474   Записывает в Info.bAffectChildren значение bAffectChildren
2475   Вызывает SwitchParentValues.Add(InElementKey, Info)
2477 Иначе
2481   Объявляет — static const FEmptyRigDependenciesProvider EmptyRigDependenciesProvider;
2482   Вызывает DynamicHierarchy->SwitchToParent(InElementKey, InNewParentKey, bInitial, bAffectChildren, EmptyRigDependenciesProvider, nullptr)
```

<a id="sym-34823"></a>

## UControlRig::SetControlGlobalTransform

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 2486 · function

```
bool UControlRig::SetControlGlobalTransform(const FName & InControlName,const FTransform & InGlobalTransform,bool bNotify,const FRigControlModifiedContext & Context,bool bSetupUndo,bool bPrintPythonCommands,bool bFixEulerFlips)
```

AST · строки 2486–2529

```
2488 Объявляет — FTransform GlobalTransform = InGlobalTransform;
2489 Объявляет — ERigTransformType::Type TransformType = ERigTransformType::CurrentGlobal;
2490 Если (IsConstructionModeEnabled())
2492   Ветка препроцессора — #if WITH_EDITOR
2493     Если (bRecordSelectionPoseForConstructionMode)
2495       Записывает в SelectionPoseForConstructionMode.FindOrAdd(FRigElementKey(InControlName, ERigElementType::Control)) значение GlobalTransform
2498   Записывает в TransformType значение ERigTransformType::InitialGlobal
2499   Записывает в GlobalTransform значение SetupControlFromGlobalTransform(InControlName, GlobalTransform)
2502 Объявляет — FRigControlElement* Control = FindControl(InControlName);
2503 Если (IsAdditive())
2505   Если (Control)
2509     Если (Control->Settings.AnimationType == ERigControlAnimationType::ProxyControl)
2511       Вызывает DynamicHierarchy->SetTransform(Control, GlobalTransform, ERigTransformType::CurrentGlobal, true)
2512       Вызывает Execute(FRigUnit_BeginExecution::EventName)
2513       Возвращает true
2518 Объявляет — FRigControlValue Value = GetControlValueFromGlobalTransform(InControlName, GlobalTransform, TransformType);
2519 Если (OnFilterControl.IsBound())
2521   Если (Control)
2523     Вызывает OnFilterControl.Broadcast(this, Control, Value)
2527 Вызывает SetControlValue(InControlName, Value, bNotify, Context, bSetupUndo, bPrintPythonCommands, bFixEulerFlips)
2528 Возвращает true
```

<a id="sym-34824"></a>

## UControlRig::GetControlValueFromGlobalTransform

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 2531 · function

```
FRigControlValue UControlRig::GetControlValueFromGlobalTransform(const FName & InControlName,const FTransform & InGlobalTransform,ERigTransformType::Type InTransformType)
```

AST · строки 2531–2573

```
2533 Объявляет — FRigControlValue Value;
2535 Если (FRigControlElement* ControlElement = FindControl(InControlName))
2537   Если (DynamicHierarchy)
2539     Если (bIsAdditive)
2541       Объявляет — const int32 ControlIndex = ControlsAfterBackwardsSolve.GetIndex(ControlElement->GetKey());
2542       Если (ControlIndex != INDEX_NONE)
2545         Объявляет — const FTransform& ParentGlobalTransform = DynamicHierarchy->GetParentTransform(ControlElement, ERigTransformType::CurrentGlobal);
2548         Объявляет — const FTransform OffsetLocalTransform = InGlobalTransform.GetRelativeTransform(ParentGlobalTransform);
2549         Объявляет — const FTransform OffsetTransform = DynamicHierarchy->GetControlOffsetTransform(ControlElement, ERigTransformType::CurrentLocal);
2550         Объявляет — const FTransform LocalTransform = OffsetLocalTransform.GetRelativeTransform(OffsetTransform);
2553         Объявляет — const FTransform& AnimLocalTransform = ControlsAfterBackwardsSolve[ControlIndex].LocalTransform;
2554         Объявляет — const FTransform AdditiveTransform = LocalTransform.GetRelativeTransform(AnimLocalTransform);
2556         Вызывает Value.SetFromTransform(AdditiveTransform, ControlElement->Settings.ControlType, ControlElement->Settings.PrimaryAxis)
2559     Иначе
2561       Объявляет — FTransform Transform = DynamicHierarchy->ComputeLocalControlValue(ControlElement, InGlobalTransform, InTransformType);
2562       Вызывает Value.SetFromTransform(Transform, ControlElement->Settings.ControlType, ControlElement->Settings.PrimaryAxis)
2565     Если (ShouldApplyLimits())
2567       Вызывает ControlElement->Settings.ApplyLimits(Value)
2572 Возвращает Value
```

<a id="sym-34825"></a>

## UControlRig::SetControlLocalTransform

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 2575 · function

```
void UControlRig::SetControlLocalTransform(const FName & InControlName,const FTransform & InLocalTransform,bool bNotify,const FRigControlModifiedContext & Context,bool bSetupUndo,bool bFixEulerFlips)
```

AST · строки 2575–2589

```
2577 Если (FRigControlElement* ControlElement = FindControl(InControlName))
2579   Объявляет — FRigControlValue Value;
2580   Вызывает Value.SetFromTransform(InLocalTransform, ControlElement->Settings.ControlType, ControlElement->Settings.PrimaryAxis)
2582   Если (OnFilterControl.IsBound())
2584     Вызывает OnFilterControl.Broadcast(this, ControlElement, Value)
2587   Вызывает SetControlValue(InControlName, Value, bNotify, Context, bSetupUndo, false /*bPrintPython not defined!*/, bFixEulerFlips)
```

<a id="sym-34826"></a>

## UControlRig::GetControlLocalTransform

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 2591 · function

```
FTransform UControlRig::GetControlLocalTransform(const FName & InControlName)
```

AST · строки 2591–2609

```
2593 Если (DynamicHierarchy == nullptr)
2595   Возвращает FTransform::Identity
2597 Если (bIsAdditive)
2599   Объявляет — FRigElementKey ControlKey (InControlName, ERigElementType::Control);
2600   Если (FRigBaseElement* Element = DynamicHierarchy->Find(ControlKey))
2602     Если (FRigControlElement* ControlElement = Cast<FRigControlElement>(Element))
2604       Возвращает GetControlValue(ControlElement, ERigControlValueType::Current).GetAsTransform(ControlElement->Settings.ControlType, ControlElement->Settings.PrimaryAxis)
2608 Возвращает DynamicHierarchy->GetLocalTransform(FRigElementKey(InControlName, ERigElementType::Control))
```

<a id="sym-34827"></a>

## UControlRig::GetControlSpecifiedEulerAngle

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 2611 · function

```
FVector UControlRig::GetControlSpecifiedEulerAngle(const FRigControlElement * InControlElement,bool bIsInitial) const
```

AST · строки 2611–2624

```
2613 Если (bIsAdditive)
2615   Объявляет — const ERigControlValueType Type = bIsInitial ? ERigControlValueType::Initial : ERigControlValueType::Current;
2616   Объявляет — const FRigControlValue Value = GetControlValue(InControlElement->GetKey().Name);
2617   Объявляет — FRotator Rotator = Value.GetAsTransform(InControlElement->Settings.ControlType, InControlElement->Settings.PrimaryAxis).Rotator();
2618   Возвращает FVector(Rotator.Roll, Rotator.Pitch, Rotator.Yaw)
2620 Иначе
2622   Возвращает DynamicHierarchy->GetControlSpecifiedEulerAngle(InControlElement, bIsInitial)
```

<a id="sym-34828"></a>

## UControlRig::GetShapeLibraries

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 2626 · function

```
const TArray<TSoftObjectPtr<UControlRigShapeLibrary>> & UControlRig::GetShapeLibraries() const
```

Границы Ctags · строки 2626–2655

```
2628 Объявляет — const TArray<TSoftObjectPtr<UControlRigShapeLibrary>>* LibrariesPtr = &ShapeLibraries;
2630 Если (ShapeLibraries.IsEmpty())
2632   Если (TScriptInterface<IControlRigRuntimeAssetInterface> RuntimeAsset = GeneratedBy.GetObject())
2634     Записывает в LibrariesPtr значение &RuntimeAsset->GetShapeLibraries()
2636   Иначе
2636     Если (!GetClass()->IsNative())
2638       Если (UControlRig* CDO = Cast<UControlRig>(GetClass()->GetDefaultObject()))
2640         Записывает в LibrariesPtr значение &CDO->ShapeLibraries
2645 Объявляет — const TArray<TSoftObjectPtr<UControlRigShapeLibrary>>& Libraries = *LibrariesPtr;
2646 Перебор — for(const TSoftObjectPtr<UControlRigShapeLibrary>& ShapeLibrary : Libraries)
2648   Если (!ShapeLibrary.IsValid())
2650     Вызывает ShapeLibrary.LoadSynchronous()
2654 Возвращает Libraries
```

<a id="sym-34829"></a>

## UControlRig::SelectControl

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 2657 · function

```
void UControlRig::SelectControl(const FName & InControlName,bool bSelect,bool bSetupUndo)
```

AST · строки 2657–2666

```
2659 Если (DynamicHierarchy)
2661   Если (URigHierarchyController* Controller = DynamicHierarchy->GetController(true))
2663     Вызывает Controller->SelectElement(FRigElementKey(InControlName, ERigElementType::Control), bSelect, false, bSetupUndo)
```

<a id="sym-34830"></a>

## UControlRig::ClearControlSelection

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 2668 · function

```
bool UControlRig::ClearControlSelection(bool bSetupUndo)
```

AST · строки 2668–2678

```
2670 Если (DynamicHierarchy)
2672   Если (URigHierarchyController* Controller = DynamicHierarchy->GetController(true))
2674     Возвращает Controller->ClearSelection(bSetupUndo)
2677 Возвращает false
```

<a id="sym-34831"></a>

## UControlRig::GetSortedControls

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 2680 · function

```
TArray<FName> UControlRig::GetSortedControls() const
```

AST · строки 2680–2694

```
2682 Объявляет — TArray<FRigControlElement*> SortedControls;
2683 Вызывает GetControlsInOrder(SortedControls)
2684 Объявляет — TArray<FName> ControlNames;
2685 Вызывает ControlNames.Reserve(SortedControls.Num())
2686 Перебор — for (const FRigControlElement* ControlElement : SortedControls)
2688   Если (ControlElement)
2690     Вызывает ControlNames.Add(ControlElement->GetFName())
2693 Возвращает ControlNames
```

<a id="sym-34832"></a>

## UControlRig::CurrentControlSelection

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 2696 · function

```
TArray<FName> UControlRig::CurrentControlSelection() const
```

AST · строки 2696–2715

```
2698 Объявляет — TArray<FName> SelectedControlNames;
2700 Если (DynamicHierarchy)
2702   Объявляет — TArray<const FRigBaseElement*> SelectedControls = DynamicHierarchy->GetSelectedElements(ERigElementType::Control);
2703   Перебор — for (const FRigBaseElement* SelectedControl : SelectedControls)
2705     Вызывает SelectedControlNames.Add(SelectedControl->GetFName())
2707   Ветка препроцессора — #if WITH_EDITOR
2708     Перебор — for(const TSharedPtr<FRigDirectManipulationInfo>& ManipulationInfo : RigUnitManipulationInfos)
2710       Вызывает SelectedControlNames.Add(ManipulationInfo->ControlKey.Name)
2714 Возвращает SelectedControlNames
```

<a id="sym-34833"></a>

## UControlRig::IsControlSelected

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 2717 · function

```
bool UControlRig::IsControlSelected(const FName & InControlName) const
```

AST · строки 2717–2727

```
2719 Если (DynamicHierarchy)
2721   Если (FRigControlElement* ControlElement = FindControl(InControlName))
2723     Возвращает DynamicHierarchy->IsSelected(ControlElement)
2726 Возвращает false
```

<a id="sym-34834"></a>

## UControlRig::EmitPostConstructionEventFinished

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 2729 · function

```
void UControlRig::EmitPostConstructionEventFinished()
```

AST · строки 2729–2736

```
2731 Если (PostConstructionEvent.IsBound())
2733   Объявляет — FControlRigBracketScope BracketScope(PostConstructionBracket);
2734   Вызывает PostConstructionEvent.Broadcast(this, FRigUnit_PrepareForExecution::EventName)
```

<a id="sym-34835"></a>

## UControlRig::SendSelectionBeforeInitNotifications

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 2738 · function

```
void UControlRig::SendSelectionBeforeInitNotifications()
```

AST · строки 2738–2782

```
2740 Объявляет — URigHierarchy* Hierarchy = GetHierarchy();
2741 Объявляет — const TArray<FRigHierarchyKey>& CurrentSelection = Hierarchy->GetSelectedHierarchyKeys();
2742 Перебор — for(const FRigHierarchyKey& SelectedHierarchyKey : CurrentSelection)
2744   Если (!SelectionBeforeInit.Contains(SelectedHierarchyKey))
2746     Если (SelectedHierarchyKey.IsElement())
2748       Если (const FRigBaseElement* SelectedElement = Hierarchy->Find(SelectedHierarchyKey.GetElement()))
2750         Вызывает Hierarchy->Notify(ERigHierarchyNotification::ElementSelected, SelectedElement)
2753     Если (SelectedHierarchyKey.IsComponent())
2755       Если (const FRigBaseComponent* SelectedComponent = Hierarchy->FindComponent(SelectedHierarchyKey.GetComponent()))
2757         Вызывает Hierarchy->Notify(ERigHierarchyNotification::ComponentSelected, SelectedComponent)
2762 Перебор — for(const FRigHierarchyKey& PreviouslySelectedKey : SelectionBeforeInit)
2764   Если (!CurrentSelection.Contains(PreviouslySelectedKey))
2766     Если (PreviouslySelectedKey.IsElement())
2768       Если (const FRigBaseElement* SelectedElement = Hierarchy->Find(PreviouslySelectedKey.GetElement()))
2770         Вызывает Hierarchy->Notify(ERigHierarchyNotification::ElementDeselected, SelectedElement)
2773     Если (PreviouslySelectedKey.IsComponent())
2775       Если (const FRigBaseComponent* SelectedComponent = Hierarchy->FindComponent(PreviouslySelectedKey.GetComponent()))
2777         Вызывает Hierarchy->Notify(ERigHierarchyNotification::ComponentDeselected, SelectedComponent)
```

<a id="sym-34836"></a>

## UControlRig::GetBoundOuterForTrace

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 2786 · function

```
UObject * UControlRig::GetBoundOuterForTrace() const
```

AST · строки 2786–2796

```
2788 Если (ObjectBinding.IsValid())
2790   Если (UObject* Owner = ObjectBinding->GetBoundObject())
2792     Возвращает Owner
2795 Возвращает Super::GetBoundOuterForTrace()
```

<a id="sym-34837"></a>

## UControlRig::TraceExecuteData

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 2798 · function

```
void UControlRig::TraceExecuteData(FRigVMTraceArchiveWriter & InArchive) const
```

AST · строки 2798–2820

```
2800 Вызывает InArchive.UsingCustomVersion(FControlRigObjectVersion::GUID)
2802 Вызывает Super::TraceExecuteData(InArchive)
2804 Объявляет — URigHierarchy* Hierarchy = GetHierarchy();
2805 Объявляет — bool bHasHierarchy = Hierarchy != nullptr;
2806 Операция — InArchive << bHasHierarchy
2807 Если (bHasHierarchy)
2809   Объявляет — int64 PosBeforeHierarchy = InArchive.Tell();
2810   Объявляет — int64 PosAfterHierarchy = 0;
2811   Операция — InArchive << PosAfterHierarchy
2813   Вызывает Hierarchy->Serialize(InArchive)
2815   Записывает в PosAfterHierarchy значение InArchive.Tell()
2816   Вызывает InArchive.Seek(PosBeforeHierarchy)
2817   Операция — InArchive << PosAfterHierarchy
2818   Вызывает InArchive.Seek(PosAfterHierarchy)
```

<a id="sym-34838"></a>

## UControlRig::LoadTracedExecuteData

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 2822 · function

```
void UControlRig::LoadTracedExecuteData(FRigVMTraceArchiveReader & InArchive)
```

AST · строки 2822–2842

```
2824 Вызывает Super::LoadTracedExecuteData(InArchive)
2826 Объявляет — bool bHasHierarchy = false;
2827 Операция — InArchive << bHasHierarchy
2828 Если (bHasHierarchy)
2830   Объявляет — int64 PosAfterHierarchy = 0;
2831   Операция — InArchive << PosAfterHierarchy
2833   Если (URigHierarchy* Hierarchy = GetHierarchy())
2835     Вызывает Hierarchy->Serialize(InArchive)
2837   Иначе
2839     Вызывает InArchive.Seek(PosAfterHierarchy)
```

<a id="sym-34839"></a>

## UControlRig::HandleHierarchyModified

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 2846 · function

```
void UControlRig::HandleHierarchyModified(ERigHierarchyNotification InNotification,URigHierarchy * InHierarchy,const FRigNotificationSubject & InSubject)
```

AST · строки 2846–2903

```
2849 Объявляет — const FRigBaseElement* InElement = InSubject.Element;
2850 Объявляет — const FRigBaseComponent* InComponent = InSubject.Component;
2852 Выбор ветви — switch(InNotification)
2854   Ветка ERigHierarchyNotification::ElementSelected
2855   Ветка ERigHierarchyNotification::ElementDeselected
2857     Объявляет — bool bClearTransientControls = true;
2858     Если (FRigControlElement* ControlElement = Cast<FRigControlElement>((FRigBaseElement*)InElement))
2860       Объявляет — const bool bSelected = InNotification == ERigHierarchyNotification::ElementSelected;
2861       Вызывает ControlSelected().Broadcast(this, ControlElement, bSelected)
2863       Вызывает OnControlSelected_BP.Broadcast(this, *ControlElement, bSelected)
2864       Записывает в bClearTransientControls значение !ControlElement->Settings.bIsTransientControl
2867     Ветка препроцессора — #if WITH_EDITOR
2868       Если (IsConstructionModeEnabled())
2870         Если (InElement->GetType() == ERigElementType::Control)
2872           Если (InNotification == ERigHierarchyNotification::ElementSelected)
2874             Записывает в SelectionPoseForConstructionMode.FindOrAdd(InElement->GetKey()) значение GetHierarchy()->GetGlobalTransform(InElement->GetKey())
2876           Иначе
2878             Вызывает SelectionPoseForConstructionMode.Remove(InElement->GetKey())
2882       Если (bClearTransientControls)
2884         Вызывает ClearTransientControls()
2887     Выходит из ближайшего цикла или switch — break;
2889   Ветка ERigHierarchyNotification::ControlSettingChanged
2890   Ветка ERigHierarchyNotification::ControlShapeTransformChanged
2892     Если (FRigControlElement* ControlElement = Cast<FRigControlElement>((FRigBaseElement*)InElement))
2894       Вызывает ControlModified().Broadcast(this, ControlElement, FRigControlModifiedContext(EControlRigSetKey::Never))
2896     Выходит из ближайшего цикла или switch — break;
2898   Ветка default
2900     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-34840"></a>

## UControlRig::CanAddTransientControl

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 2907 · function

```
bool UControlRig::CanAddTransientControl(const URigVMUnitNode * InNode,const FRigDirectManipulationTarget & InTarget,FString * OutFailureReason)
```

AST · строки 2907–2959

```
2909 Если (InNode == nullptr)
2911   Если (OutFailureReason)
2913     Объявляет — static const FString Reason = TEXT("Provided node is nullptr.");
2914     Записывает в *OutFailureReason значение Reason
2916   Возвращает false
2918 Если (DynamicHierarchy == nullptr)
2920   Если (OutFailureReason)
2922     Объявляет — static const FString Reason = TEXT("The rig does not contain a hierarchy.");
2923     Записывает в *OutFailureReason значение Reason
2925   Возвращает false
2928 Объявляет — const UScriptStruct* UnitStruct = InNode->GetScriptStruct();
2929 Если (UnitStruct == nullptr)
2931   Если (OutFailureReason)
2933     Объявляет — static const FString Reason = TEXT("The node is not resolved.");
2934     Записывает в *OutFailureReason значение Reason
2936   Возвращает false
2939 Объявляет — const TSharedPtr<FStructOnScope> NodeInstance = InNode->ConstructLiveStructInstance(this);
2940 Если (!NodeInstance.IsValid() || !NodeInstance->IsValid())
2942   Если (OutFailureReason)
2944     Объявляет — static const FString Reason = TEXT("Unexpected error: Node instance could not be constructed.");
2945     Записывает в *OutFailureReason значение Reason
2947   Возвращает false
2950 Объявляет — const FRigUnit* UnitInstance = GetRigUnitInstanceFromScope(NodeInstance);
2951 Вызывает check(UnitInstance)
2953 Объявляет — TArray<FRigDirectManipulationTarget> Targets;
2954 Если (UnitInstance->GetDirectManipulationTargets(InNode, NodeInstance, DynamicHierarchy, Targets, OutFailureReason))
2956   Возвращает Targets.Contains(InTarget)
2958 Возвращает false
```

<a id="sym-34841"></a>

## UControlRig::AddTransientControl

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 2961 · function

```
FName UControlRig::AddTransientControl(const URigVMUnitNode * InNode,const FRigDirectManipulationTarget & InTarget)
```

AST · строки 2961–3015

```
2963 Если (!CanAddTransientControl(InNode, InTarget, nullptr))
2965   Возвращает NAME_None
2967 Вызывает RemoveTransientControl(InNode, InTarget)
2969 Объявляет — URigHierarchyController* Controller = DynamicHierarchy->GetController(true);
2970 Если (Controller == nullptr)
2972   Возвращает NAME_None
2975 Объявляет — const UScriptStruct* UnitStruct = InNode->GetScriptStruct();
2976 Вызывает check(UnitStruct)
2978 Объявляет — const TSharedPtr<FStructOnScope> NodeInstance = InNode->ConstructLiveStructInstance(this);
2979 Вызывает check(NodeInstance.IsValid() && NodeInstance->IsValid())
2981 Объявляет — const FRigUnit* UnitInstance = GetRigUnitInstanceFromScope(NodeInstance);
2982 Вызывает check(UnitInstance)
2984 Объявляет — const FName ControlName = GetNameForTransientControl(InNode, InTarget);
2985 Объявляет — FTransform ShapeTransform = FTransform::Identity;
2986 Вызывает ShapeTransform.SetScale3D(FVector::ZeroVector)
2988 Объявляет — FRigControlSettings Settings;
2989 Записывает в Settings.ControlType значение ERigControlType::Transform
2990 Записывает в Settings.bIsTransientControl значение true
2991 Записывает в Settings.DisplayName значение TEXT("Temporary Control")
2993 Объявляет — TSharedPtr<FRigDirectManipulationInfo> Info = MakeShareable(new FRigDirectManipulationInfo());
2994 Записывает в Info->Target значение InTarget
2995 Записывает в Info->Node значение TWeakObjectPtr<const URigVMUnitNode>(InNode)
2997 Объявляет — FRigControlValue Value = FRigControlValue::Make(FTransform::Identity);
2998 Вызывает UnitInstance->ConfigureDirectManipulationControl(InNode, Info, Settings, Value)
3000 Вызывает Controller->ClearSelection()
3002 Объявляет — const FRigElementKey ControlKey = Controller->AddControl( ControlName, FRigElementKey(), Settings, Value, FTransform::Identity, ShapeTransform, false);
3010 Записывает в Info->ControlKey значение ControlKey
3011 Вызывает RigUnitManipulationInfos.Add(Info)
3012 Вызывает SetTransientControlValue(InNode, Info)
3014 Возвращает Info->ControlKey.Name
```

<a id="sym-34842"></a>

## UControlRig::SetTransientControlValue

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 3017 · function

```
bool UControlRig::SetTransientControlValue(const URigVMUnitNode * InNode,TSharedPtr<FRigDirectManipulationInfo> InInfo)
```

AST · строки 3017–3043

```
3019 Вызывает check(InNode)
3020 Вызывает check(DynamicHierarchy)
3022 Объявляет — const TSharedPtr<FStructOnScope> NodeInstance = InNode->ConstructLiveStructInstance(this);
3023 Вызывает check(NodeInstance.IsValid())
3024 Вызывает check(NodeInstance->IsValid())
3026 Объявляет — const UScriptStruct* UnitStruct = InNode->GetScriptStruct();
3027 Вызывает check(UnitStruct)
3029 Объявляет — FRigUnit* UnitInstance = GetRigUnitInstanceFromScope(NodeInstance);
3030 Вызывает check(UnitInstance)
3032 Объявляет — const FName ControlName = GetNameForTransientControl(InNode, InInfo->Target);
3033 Объявляет — const FRigControlElement* ControlElement = DynamicHierarchy->Find<FRigControlElement>({ ControlName, ERigElementType::Control });
3034 Если (ControlElement == nullptr)
3036   Возвращает false
3039 Объявляет — FControlRigExecuteContext& PublicContext = GetRigVMExtendedExecuteContext().GetPublicDataSafe<FControlRigExecuteContext>();
3040 Объявляет — const bool bResult = UnitInstance->UpdateHierarchyForDirectManipulation(InNode, NodeInstance, PublicContext, InInfo);
3041 Записывает в InInfo->bInitialized значение true
3042 Возвращает bResult
```

<a id="sym-34843"></a>

## UControlRig::RemoveTransientControl

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 3045 · function

```
FName UControlRig::RemoveTransientControl(const URigVMUnitNode * InNode,const FRigDirectManipulationTarget & InTarget)
```

AST · строки 3045–3077

```
3047 Если ((InNode == nullptr) || (DynamicHierarchy == nullptr))
3049   Возвращает NAME_None
3052 Вызывает RigUnitManipulationInfos.RemoveAll([InTarget](const TSharedPtr<FRigDirectManipulationInfo>& Info) -> bool { return Info->Target == InTarget; })
3057 Объявляет — URigHierarchyController* Controller = DynamicHierarchy->GetController(true);
3058 Если (Controller == nullptr)
3060   Возвращает NAME_None
3063 Объявляет — const FName ControlName = GetNameForTransientControl(InNode, InTarget);
3064 Если (FRigControlElement* ControlElement = FindControl(ControlName))
3066   Вызывает DynamicHierarchy->Notify(ERigHierarchyNotification::ElementDeselected, ControlElement)
3067   Если (Controller->RemoveElement(ControlElement))
3069     Ветка препроцессора — #if WITH_EDITOR
3070       Вызывает SelectionPoseForConstructionMode.Remove(FRigElementKey(ControlName, ERigElementType::Control))
3072     Возвращает ControlName
3076 Возвращает NAME_None
```

<a id="sym-34844"></a>

## UControlRig::RemoveTransientControl::__anoned1128070702

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 3053 · function

```
bool UControlRig::RemoveTransientControl::__anoned1128070702(const TSharedPtr<FRigDirectManipulationInfo>& Info)
```

Лямбда AST · строки 3053–3055

```
3052 Захват лямбды — [InTarget]
3054 Возвращает Info->Target == InTarget
```

<a id="sym-34845"></a>

## UControlRig::AddTransientControl

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 3079 · function

```
FName UControlRig::AddTransientControl(const FRigElementKey & InElement)
```

AST · строки 3079–3175

```
3081 Если (!InElement.IsValid())
3083   Возвращает NAME_None
3086 Если (DynamicHierarchy == nullptr)
3088   Возвращает NAME_None
3091 Объявляет — URigHierarchyController* Controller = DynamicHierarchy->GetController(true);
3092 Если (Controller == nullptr)
3094   Возвращает NAME_None
3097 Объявляет — const FName ControlName = GetNameForTransientControl(InElement);
3098 Если (DynamicHierarchy->Contains(FRigElementKey(ControlName, ERigElementType::Control)))
3100   Вызывает SetTransientControlValue(InElement)
3101   Возвращает ControlName
3104 Объявляет — const int32 ElementIndex = DynamicHierarchy->GetIndex(InElement);
3105 Если (ElementIndex == INDEX_NONE)
3107   Возвращает NAME_None
3110 Объявляет — FTransform ShapeTransform = FTransform::Identity;
3111 Вызывает ShapeTransform.SetScale3D(FVector::ZeroVector)
3113 Объявляет — FRigControlSettings Settings;
3114 Записывает в Settings.ControlType значение ERigControlType::Transform
3115 Записывает в Settings.bIsTransientControl значение true
3116 Записывает в Settings.DisplayName значение TEXT("Temporary Control")
3118 Объявляет — FRigElementKey Parent;
3119 Выбор ветви — switch (InElement.Type)
3121   Ветка ERigElementType::Bone
3123     Записывает в Parent значение DynamicHierarchy->GetFirstParent(InElement)
3124     Выходит из ближайшего цикла или switch — break;
3126   Ветка ERigElementType::Null
3128     Записывает в Parent значение InElement
3129     Выходит из ближайшего цикла или switch — break;
3131   Ветка default
3133     Выходит из ближайшего цикла или switch — break;
3137 Объявляет — const FRigElementKey ControlKey = Controller->AddControl( ControlName, Parent, Settings, FRigControlValue::Make(FTransform::Identity), FTransform::Identity, ShapeTransform, false);
3145 Если (InElement.Type == ERigElementType::Bone)
3149   Если (!IsConstructionModeEnabled())
3151     Если (FRigBoneElement* BoneElement = DynamicHierarchy->Find<FRigBoneElement>(InElement))
3155       Если (BoneElement->BoneType == ERigBoneType::Imported)
3157         Если (PreviewInstance)
3159           Вызывает PreviewInstance->ModifyBone(InElement.Name)
3162       Иначе
3162         Если (BoneElement->BoneType == ERigBoneType::User)
3166           Вызывает TransformOverrideForUserCreatedBones.FindOrAdd(InElement.Name)
3172 Вызывает SetTransientControlValue(InElement)
3174 Возвращает ControlKey.Name
```

<a id="sym-34846"></a>

## UControlRig::SetTransientControlValue

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 3177 · function

```
bool UControlRig::SetTransientControlValue(const FRigElementKey & InElement)
```

AST · строки 3177–3244

```
3179 Если (!InElement.IsValid())
3181   Возвращает false
3184 Если (DynamicHierarchy == nullptr)
3186   Возвращает false
3189 Объявляет — const FName ControlName = GetNameForTransientControl(InElement);
3190 Если (FRigControlElement* ControlElement = FindControl(ControlName))
3192   Если (InElement.Type == ERigElementType::Bone)
3194     Если (IsConstructionModeEnabled())
3199       Объявляет — const FTransform InitialLocalTransform = DynamicHierarchy->GetInitialLocalTransform(InElement);
3200       Вызывает DynamicHierarchy->SetTransform(ControlElement, InitialLocalTransform, ERigTransformType::InitialLocal, true, false)
3201       Вызывает DynamicHierarchy->SetTransform(ControlElement, InitialLocalTransform, ERigTransformType::CurrentLocal, true, false)
3203     Иначе
3205       Объявляет — const FTransform LocalTransform = DynamicHierarchy->GetLocalTransform(InElement);
3206       Вызывает DynamicHierarchy->SetTransform(ControlElement, LocalTransform, ERigTransformType::InitialLocal, true, false)
3207       Вызывает DynamicHierarchy->SetTransform(ControlElement, LocalTransform, ERigTransformType::CurrentLocal, true, false)
3209       Если (FRigBoneElement* BoneElement = DynamicHierarchy->Find<FRigBoneElement>(InElement))
3211         Если (BoneElement->BoneType == ERigBoneType::Imported)
3213           Если (PreviewInstance)
3215             Если (FAnimNode_ModifyBone* Modify = PreviewInstance->FindModifiedBone(InElement.Name))
3217               Записывает в Modify->Translation значение LocalTransform.GetTranslation()
3218               Записывает в Modify->Rotation значение LocalTransform.GetRotation().Rotator()
3219               Записывает в Modify->TranslationSpace значение EBoneControlSpace::BCS_ParentBoneSpace
3220               Записывает в Modify->RotationSpace значение EBoneControlSpace::BCS_ParentBoneSpace
3224         Иначе
3224           Если (BoneElement->BoneType == ERigBoneType::User)
3226             Если (FTransform* TransformOverride = TransformOverrideForUserCreatedBones.Find(InElement.Name))
3228               Записывает в *TransformOverride значение LocalTransform
3234   Иначе
3234     Если (InElement.Type == ERigElementType::Null)
3236       Объявляет — const FTransform GlobalTransform = DynamicHierarchy->GetGlobalTransform(InElement);
3237       Вызывает DynamicHierarchy->SetTransform(ControlElement, GlobalTransform, ERigTransformType::InitialGlobal, true, false)
3238       Вызывает DynamicHierarchy->SetTransform(ControlElement, GlobalTransform, ERigTransformType::CurrentGlobal, true, false)
3241   Возвращает true
3243 Возвращает false
```

<a id="sym-34847"></a>

## UControlRig::RemoveTransientControl

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 3246 · function

```
FName UControlRig::RemoveTransientControl(const FRigElementKey & InElement)
```

AST · строки 3246–3278

```
3248 Если (!InElement.IsValid())
3250   Возвращает NAME_None
3253 Если (DynamicHierarchy == nullptr)
3255   Возвращает NAME_None
3258 Объявляет — URigHierarchyController* Controller = DynamicHierarchy->GetController(true);
3259 Если (Controller == nullptr)
3261   Возвращает NAME_None
3264 Объявляет — const FName ControlName = GetNameForTransientControl(InElement);
3265 Если (FRigControlElement* ControlElement = FindControl(ControlName))
3267   Вызывает DynamicHierarchy->Notify(ERigHierarchyNotification::ElementDeselected, ControlElement)
3268   Если (Controller->RemoveElement(ControlElement))
3270     Ветка препроцессора — #if WITH_EDITOR
3271       Вызывает SelectionPoseForConstructionMode.Remove(FRigElementKey(ControlName, ERigElementType::Control))
3273     Возвращает ControlName
3277 Возвращает NAME_None
```

<a id="sym-34848"></a>

## UControlRig::GetNameForTransientControl

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 3280 · function

```
FName UControlRig::GetNameForTransientControl(const URigVMUnitNode * InNode,const FRigDirectManipulationTarget & InTarget) const
```

AST · строки 3280–3287

```
3282 Вызывает check(InNode)
3283 Вызывает check(DynamicHierarchy)
3285 Объявляет — const FString NodeName = InNode->GetName();
3286 Возвращает DynamicHierarchy->GetSanitizedName(FRigName(FString::Printf(TEXT("ControlForNode|%s|%s"), *NodeName, *InTarget.Name)))
```

<a id="sym-34849"></a>

## UControlRig::GetNodeNameFromTransientControl

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 3289 · function

```
FString UControlRig::GetNodeNameFromTransientControl(const FRigElementKey & InKey)
```

AST · строки 3289–3302

```
3291 Объявляет — FString Name = InKey.Name.ToString();
3292 Если (Name.StartsWith(TEXT("ControlForNode|")))
3294   Вызывает Name.RightChopInline(15)
3295   Вызывает Name.LeftInline(Name.Find(TEXT("|")))
3297 Иначе
3299   Возвращает FString()
3301 Возвращает Name
```

<a id="sym-34850"></a>

## UControlRig::GetTargetFromTransientControl

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 3304 · function

```
FString UControlRig::GetTargetFromTransientControl(const FRigElementKey & InKey)
```

AST · строки 3304–3317

```
3306 Объявляет — FString Name = InKey.Name.ToString();
3307 Если (Name.StartsWith(TEXT("ControlForNode|")))
3309   Вызывает Name.RightChopInline(15)
3310   Вызывает Name.RightChopInline(Name.Find(TEXT("|")) + 1)
3312 Иначе
3314   Возвращает FString()
3316 Возвращает Name
```

<a id="sym-34851"></a>

## UControlRig::GetRigUnitManipulationInfoForTransientControl

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 3319 · function

```
TSharedPtr<FRigDirectManipulationInfo> UControlRig::GetRigUnitManipulationInfoForTransientControl(const FRigElementKey & InKey)
```

AST · строки 3319–3334

```
3322 Объявляет — const TSharedPtr<FRigDirectManipulationInfo>* InfoPtr = RigUnitManipulationInfos.FindByPredicate( [InKey](const TSharedPtr<FRigDirectManipulationInfo>& Info) -> bool { return Info->ControlKey == InKey; }) ;
3328 Если (InfoPtr)
3330   Возвращает *InfoPtr
3333 Возвращает TSharedPtr<FRigDirectManipulationInfo>()
```

<a id="sym-34852"></a>

## UControlRig::GetRigUnitManipulationInfoForTransientControl::__anoned1128070802

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 3324 · function

```
bool UControlRig::GetRigUnitManipulationInfoForTransientControl::__anoned1128070802(const TSharedPtr<FRigDirectManipulationInfo>& Info)
```

Лямбда AST · строки 3324–3326

```
3323 Захват лямбды — [InKey]
3325 Возвращает Info->ControlKey == InKey
```

<a id="sym-34853"></a>

## UControlRig::GetNameForTransientControl

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 3336 · function

```
FName UControlRig::GetNameForTransientControl(const FRigElementKey & InElement)
```

AST · строки 3336–3345

```
3338 Если (InElement.Type == ERigElementType::Control)
3340   Возвращает InElement.Name
3343 Объявляет — const FName EnumName = *StaticEnum<ERigElementType>()->GetDisplayNameTextByValue((int64)InElement.Type).ToString();
3344 Возвращает *FString::Printf(TEXT("ControlForRigElement_%s_%s"), *EnumName.ToString(), *InElement.Name.ToString())
```

<a id="sym-34854"></a>

## UControlRig::GetElementKeyFromTransientControl

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 3347 · function

```
FRigElementKey UControlRig::GetElementKeyFromTransientControl(const FRigElementKey & InKey)
```

AST · строки 3347–3378

```
3349 Если (InKey.Type != ERigElementType::Control)
3351   Возвращает FRigElementKey()
3354 Объявляет — static FString ControlRigForElementBoneName;
3355 Объявляет — static FString ControlRigForElementNullName;
3357 Если (ControlRigForElementBoneName.IsEmpty())
3359   Записывает в ControlRigForElementBoneName значение FString::Printf(TEXT("ControlForRigElement_%s_"), *StaticEnum<ERigElementType>()->GetDisplayNameTextByValue((int64)ERigElementType::Bone).ToString())
3361   Записывает в ControlRigForElementNullName значение FString::Printf(TEXT("ControlForRigElement_%s_"), *StaticEnum<ERigElementType>()->GetDisplayNameTextByValue((int64)ERigElementType::Null).ToString())
3365 Объявляет — FString Name = InKey.Name.ToString();
3366 Если (Name.StartsWith(ControlRigForElementBoneName))
3368   Вызывает Name.RightChopInline(ControlRigForElementBoneName.Len())
3369   Возвращает FRigElementKey(*Name, ERigElementType::Bone)
3371 Если (Name.StartsWith(ControlRigForElementNullName))
3373   Вызывает Name.RightChopInline(ControlRigForElementNullName.Len())
3374   Возвращает FRigElementKey(*Name, ERigElementType::Null)
3377 Возвращает FRigElementKey()
3377 Операция — ;
```

<a id="sym-34855"></a>

## UControlRig::ClearTransientControls

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 3380 · function

```
void UControlRig::ClearTransientControls()
```

AST · строки 3380–3410

```
3382 Если (DynamicHierarchy == nullptr)
3384   Завершает вызов без значения
3387 Объявляет — URigHierarchyController* Controller = DynamicHierarchy->GetController(true);
3388 Если (Controller == nullptr)
3390   Завершает вызов без значения
3393 Если (bIsClearingTransientControls)
3395   Завершает вызов без значения
3397 Объявляет — TGuardValue<bool> ReEntryGuard(bIsClearingTransientControls, true);
3399 Вызывает RigUnitManipulationInfos.Reset()
3401 Объявляет — const TArray<FRigControlElement*> ControlsToRemove = DynamicHierarchy->GetTransientControls();
3402 Перебор — for (FRigControlElement* ControlToRemove : ControlsToRemove)
3404   Объявляет — const FRigElementKey KeyToRemove = ControlToRemove->GetKey();
3405   Если (Controller->RemoveElement(ControlToRemove))
3407     Вызывает SelectionPoseForConstructionMode.Remove(KeyToRemove)
```

<a id="sym-34856"></a>

## UControlRig::ApplyTransformOverrideForUserCreatedBones

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 3412 · function

```
void UControlRig::ApplyTransformOverrideForUserCreatedBones()
```

AST · строки 3412–3428

```
3414 Если (DynamicHierarchy == nullptr)
3416   Завершает вызов без значения
3419 Если (IsReadOnly())
3421   Завершает вызов без значения
3424 Перебор — for (const auto& Entry : TransformOverrideForUserCreatedBones)
3426   Вызывает DynamicHierarchy->SetLocalTransform(FRigElementKey(Entry.Key, ERigElementType::Bone), Entry.Value, false)
```

<a id="sym-34857"></a>

## UControlRig::ApplySelectionPoseForConstructionMode

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 3430 · function

```
void UControlRig::ApplySelectionPoseForConstructionMode(const FName & InEventName)
```

AST · строки 3430–3447

```
3432 Если (IsReadOnly())
3434   Завершает вызов без значения
3437 Объявляет — FRigControlModifiedContext ControlValueContext;
3438 Записывает в ControlValueContext.EventName значение InEventName
3440 Объявляет — TGuardValue<bool> DisableRecording(bRecordSelectionPoseForConstructionMode, false);
3441 Перебор — for(const TPair<FRigElementKey, FTransform>& Pair : SelectionPoseForConstructionMode)
3443   Объявляет — const FName ControlName = Pair.Key.Name;
3444   Объявляет — const FRigControlValue Value = GetControlValueFromGlobalTransform(ControlName, Pair.Value, ERigTransformType::InitialGlobal);
3445   Вызывает SetControlValue(ControlName, Value, true, ControlValueContext, false, false, false)
```

<a id="sym-34858"></a>

## UControlRig::HandleHierarchyEvent

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 3451 · function

```
void UControlRig::HandleHierarchyEvent(URigHierarchy * InHierarchy,const FRigEventContext & InEvent)
```

AST · строки 3451–3489

```
3453 Если (RigEventDelegate.IsBound())
3455   Вызывает RigEventDelegate.Broadcast(InHierarchy, InEvent)
3458 Выбор ветви — switch (InEvent.Event)
3460   Ветка ERigEvent::RequestAutoKey
3462     Объявляет — int32 Index = InHierarchy->GetIndex(InEvent.Key);
3463     Если (Index != INDEX_NONE && InEvent.Key.Type == ERigElementType::Control)
3465       Если (FRigControlElement* ControlElement = InHierarchy->GetChecked<FRigControlElement>(Index))
3467         Объявляет — FRigControlModifiedContext Context;
3468         Записывает в Context.SetKey значение EControlRigSetKey::Always
3469         Записывает в Context.LocalTime значение InEvent.LocalTime
3470         Записывает в Context.EventName значение InEvent.SourceEventName
3471         Вызывает ControlModified().Broadcast(this, ControlElement, Context)
3474     Выходит из ближайшего цикла или switch — break;
3476   Ветка ERigEvent::OpenUndoBracket
3477   Ветка ERigEvent::CloseUndoBracket
3479     Объявляет — const bool bOpenUndoBracket = InEvent.Event == ERigEvent::OpenUndoBracket;
3480     Записывает в ControlUndoBracketIndex значение FMath::Max<int32>(0, ControlUndoBracketIndex + (bOpenUndoBracket ? 1 : -1))
3481     Вызывает ControlUndoBracket().Broadcast(this, bOpenUndoBracket)
3482     Выходит из ближайшего цикла или switch — break;
3484   Ветка default
3486     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-34859"></a>

## UControlRig::GetControlsInOrder

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 3491 · function

```
void UControlRig::GetControlsInOrder(TArray<FRigControlElement * > & SortedControls) const
```

AST · строки 3491–3501

```
3493 Вызывает SortedControls.Reset()
3495 Если (DynamicHierarchy == nullptr)
3497   Завершает вызов без значения
3500 Записывает в SortedControls значение DynamicHierarchy->GetElementsOfType<FRigControlElement>(true, true)
```

<a id="sym-34860"></a>

## UControlRig::FindInfluenceMap

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 3503 · function

```
const FRigInfluenceMap * UControlRig::FindInfluenceMap(const FName & InEventName)
```

AST · строки 3503–3514

```
3505 Если (TScriptInterface<IControlRigRuntimeAssetInterface> RuntimeAsset = GeneratedBy.GetObject())
3507   Возвращает RuntimeAsset->GetInfluences().Find(InEventName)
3509 Иначе
3509   Если (UControlRig* CDO = GetClass()->GetDefaultObject<UControlRig>())
3511     Возвращает CDO->Influences.Find(InEventName)
3513 Возвращает nullptr
```

<a id="sym-34861"></a>

## UControlRig::PreEditChange

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 3518 · function

```
void UControlRig::PreEditChange(FProperty * PropertyAboutToChange)
```

AST · строки 3518–3541

```
3522 Если (PropertyAboutToChange && !PropertyAboutToChange->IsNative())
3524   Если (const UBlueprint* Blueprint = Cast<UBlueprint>(GetClass()->ClassGeneratedBy))
3526     Объявляет — const struct FBPVariableDescription* FoundVariable = Blueprint->NewVariables.FindByPredicate( [PropertyAboutToChange](const struct FBPVariableDescription& NewVariable) { return NewVariable.VarName == PropertyAboutToChange->GetFName(); } );
3533     Если (FoundVariable)
3535       Завершает вызов без значения
3540 Вызывает Super::PreEditChange(PropertyAboutToChange)
```

<a id="sym-34862"></a>

## UControlRig::PreEditChange::__anoned1128070902

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 3528 · function

```
UControlRig::PreEditChange::__anoned1128070902(const struct FBPVariableDescription& NewVariable)
```

Лямбда AST · строки 3528–3530

```
3527 Захват лямбды — [PropertyAboutToChange]
3529 Возвращает NewVariable.VarName == PropertyAboutToChange->GetFName()
```

<a id="sym-34863"></a>

## UControlRig::PostEditChangeProperty

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 3543 · function

```
void UControlRig::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

Передаёт управление Super::PostEditChangeProperty с аргументами PropertyChangedEvent. Сам вызов записан как отдельная инструкция.

AST · строки 3543–3546

```
3545 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-34864"></a>

## UControlRig::GetRigUnitInstanceFromScope

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 3549 · function

```
FRigUnit * UControlRig::GetRigUnitInstanceFromScope(TSharedPtr<FStructOnScope> InScope)
```

AST · строки 3549–3563

```
3551 Если (InScope.IsValid())
3553   Если (InScope->IsValid())
3555     Если (InScope->GetStruct()->IsChildOf(FRigUnit::StaticStruct()))
3557       Возвращает (FRigUnit*)InScope->GetStructMemory()
3561 Объявляет — static FStructOnScope DefaultRigUnitInstance(FRigUnit::StaticStruct());
3562 Возвращает (FRigUnit*)DefaultRigUnitInstance.GetStructMemory()
```

<a id="sym-34865"></a>

## UControlRig::GetAssetUserDataArray

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 3565 · function

```
const TArray<UAssetUserData * > * UControlRig::GetAssetUserDataArray() const
```

AST · строки 3565–3699

```
3567 Если (HasAnyFlags(RF_ClassDefaultObject))
3569   Ветка препроцессора — #if WITH_EDITOR
3570     Если (IsRunningCookCommandlet())
3572       Возвращает &ToRawPtrTArrayUnsafe(AssetUserData)
3574     Иначе
3576       Объявляет — static thread_local TArray<TObjectPtr<UAssetUserData>> CachedAssetUserData;
3577       Вызывает CachedAssetUserData.Reset()
3578       Вызывает CachedAssetUserData.Append(AssetUserData)
3579       Вызывает CachedAssetUserData.Append(AssetUserDataEditorOnly)
3580       Возвращает &ToRawPtrTArrayUnsafe(CachedAssetUserData)
3582     Ветка препроцессора — #else
3583       Возвращает &ToRawPtrTArrayUnsafe(AssetUserData)
3587 Вызывает CombinedAssetUserData.Reset()
3589 Если (GeneratedBy)
3591   Вызывает CombinedAssetUserData.Append(*GeneratedBy->GetAssetUserDataArray())
3593 Иначе
3593   Если (UControlRig* CDO = Cast<UControlRig>(GetClass()->GetDefaultObject(false)))
3595     Вызывает CombinedAssetUserData.Append(*CDO->GetAssetUserDataArray())
3597   Иначе
3599     Вызывает CombinedAssetUserData.Append(AssetUserData)
3600     Ветка препроцессора — #if WITH_EDITOR
3601       Если (!IsRunningCookCommandlet())
3603         Вызывает CombinedAssetUserData.Append(AssetUserDataEditorOnly)
3608 Если (GetExternalAssetUserDataDelegate.IsBound())
3610   Вызывает CombinedAssetUserData.Append(GetExternalAssetUserDataDelegate.Execute())
3614 Объявляет — TArray<FRigVMExternalVariable> ExternalVariables = GetExternalVariablesImpl(false);
3615 Перебор — for(const FRigVMExternalVariable& ExternalVariable : ExternalVariables)
3617   Если (ExternalVariable.GetMemory() != nullptr)
3619     Если (const UClass* Class = Cast<UClass>(ExternalVariable.GetCPPTypeObject()))
3621       Если (Class->IsChildOf(UDataAsset::StaticClass()))
3623         Объявляет — TObjectPtr<UDataAsset>& DataAsset = *(TObjectPtr<UDataAsset>*)ExternalVariable.GetMemory();
3624         Если (IsValid(DataAsset) && !DataAsset->GetFName().IsNone())
3626           Если (const TObjectPtr<UDataAssetLink>* ExistingDataAssetLink = ExternalVariableDataAssetLinks.Find(ExternalVariable.GetName()))
3629             Если (!IsValid(*ExistingDataAssetLink) || (*ExistingDataAssetLink)->HasAnyFlags(EObjectFlags::RF_BeginDestroyed))
3632               Вызывает ExternalVariableDataAssetLinks.Remove(ExternalVariable.GetName())
3635           Если (!ExternalVariableDataAssetLinks.Contains(ExternalVariable.GetName()))
3637             Вызывает ExternalVariableDataAssetLinks.Add( ExternalVariable.GetName(), NewObject<UDataAssetLink>(GetTransientPackage(), UDataAssetLink::StaticClass(), NAME_None, RF_Transient))
3642           Объявляет — TObjectPtr<UDataAssetLink>& DataAssetLink = ExternalVariableDataAssetLinks.FindChecked(ExternalVariable.GetName());
3643           Записывает в DataAssetLink->NameSpace значение ExternalVariable.GetName().ToString()
3644           Вызывает DataAssetLink->SetDataAsset(DataAsset)
3645           Вызывает CombinedAssetUserData.Add(DataAssetLink)
3653 Если (UControlRig* OuterCR = GetTypedOuter<UControlRig>())
3655   Если (const TArray<UAssetUserData*>* OuterUserDataArray = OuterCR->GetAssetUserDataArray())
3657     Перебор — for(UAssetUserData* OuterUserData : *OuterUserDataArray)
3659       Вызывает CombinedAssetUserData.Add(OuterUserData)
3664 Если (OuterSceneComponent.IsValid())
3666   Если (const USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(OuterSceneComponent))
3668     Если (USkeletalMesh* SkeletalMesh = SkeletalMeshComponent->GetSkeletalMeshAsset())
3670       Если (const USkeleton* Skeleton = SkeletalMesh->GetSkeleton())
3672         Если (const TArray<UAssetUserData*>* SkeletonUserDataArray = Skeleton->GetAssetUserDataArray())
3674           Перебор — for(UAssetUserData* SkeletonUserData : *SkeletonUserDataArray)
3676             Вызывает CombinedAssetUserData.Add(SkeletonUserData)
3680       Если (const TArray<UAssetUserData*>* SkeletalMeshUserDataArray = SkeletalMesh->GetAssetUserDataArray())
3682         Перебор — for(UAssetUserData* SkeletalMeshUserData : *SkeletalMeshUserDataArray)
3684           Вызывает CombinedAssetUserData.Add(SkeletalMeshUserData)
3688     Если (const TArray<UAssetUserData*>* ActorComponentUserDataArray = SkeletalMeshComponent->GetAssetUserDataArray())
3690       Перебор — for(UAssetUserData* ActorComponentUserData : *ActorComponentUserDataArray)
3692         Вызывает CombinedAssetUserData.Add(ActorComponentUserData)
3698 Возвращает &ToRawPtrTArrayUnsafe(CombinedAssetUserData)
```

<a id="sym-34866"></a>

## UControlRig::CopyPoseFromOtherRig

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 3701 · function

```
void UControlRig::CopyPoseFromOtherRig(UControlRig * Subject)
```

AST · строки 3701–3739

```
3703 Если (IsReadOnly())
3705   Завершает вызов без значения
3708 Вызывает check(DynamicHierarchy)
3709 Вызывает check(Subject)
3710 Объявляет — URigHierarchy* OtherHierarchy = Subject->GetHierarchy();
3711 Вызывает check(OtherHierarchy)
3713 Перебор — for (FRigBaseElement* Element : *DynamicHierarchy)
3715   Объявляет — FRigBaseElement* OtherElement = OtherHierarchy->Find(Element->GetKey());
3716   Если (OtherElement == nullptr)
3718     Переходит к следующей итерации — continue;
3721   Если (OtherElement->GetType() != Element->GetType())
3723     Переходит к следующей итерации — continue;
3726   Если (FRigBoneElement* BoneElement = Cast<FRigBoneElement>(Element))
3728     Объявляет — FRigBoneElement* OtherBoneElement = CastChecked<FRigBoneElement>(OtherElement);
3729     Объявляет — const FTransform Transform = OtherHierarchy->GetTransform(OtherBoneElement, ERigTransformType::CurrentLocal);
3730     Вызывает DynamicHierarchy->SetTransform(BoneElement, Transform, ERigTransformType::CurrentLocal, true, false)
3732   Иначе
3732     Если (FRigCurveElement* CurveElement = Cast<FRigCurveElement>(Element))
3734       Объявляет — FRigCurveElement* OtherCurveElement = CastChecked<FRigCurveElement>(OtherElement);
3735       Объявляет — const float Value = OtherHierarchy->GetCurveValue(OtherCurveElement);
3736       Вызывает DynamicHierarchy->SetCurveValue(CurveElement, Value, false)
```

<a id="sym-34867"></a>

## UControlRig::SetBoneInitialTransformsFromAnimInstance

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 3741 · function

```
void UControlRig::SetBoneInitialTransformsFromAnimInstance(UAnimInstance * InAnimInstance)
```

AST · строки 3741–3752

```
3743 Если (IsReadOnly())
3745   Завершает вызов без значения
3748 Объявляет — FMemMark Mark(FMemStack::Get());
3749 Объявляет — FCompactPose OutPose;
3750 Вызывает OutPose.ResetToRefPose(InAnimInstance->GetRequiredBones())
3751 Вызывает SetBoneInitialTransformsFromCompactPose(&OutPose)
```

<a id="sym-34868"></a>

## UControlRig::SetBoneInitialTransformsFromAnimInstanceProxy

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 3754 · function

```
void UControlRig::SetBoneInitialTransformsFromAnimInstanceProxy(const FAnimInstanceProxy * InAnimInstanceProxy)
```

AST · строки 3754–3765

```
3756 Если (IsReadOnly())
3758   Завершает вызов без значения
3761 Объявляет — FMemMark Mark(FMemStack::Get());
3762 Объявляет — FCompactPose OutPose;
3763 Вызывает OutPose.ResetToRefPose(InAnimInstanceProxy->GetRequiredBones())
3764 Вызывает SetBoneInitialTransformsFromCompactPose(&OutPose)
```

<a id="sym-34869"></a>

## UControlRig::SetBoneInitialTransformsFromSkeletalMeshComponent

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 3767 · function

```
void UControlRig::SetBoneInitialTransformsFromSkeletalMeshComponent(USkeletalMeshComponent * InSkelMeshComp,bool bUseAnimInstance)
```

AST · строки 3767–3785

```
3769 Если (IsReadOnly())
3771   Завершает вызов без значения
3774 Вызывает check(InSkelMeshComp)
3775 Вызывает check(DynamicHierarchy)
3777 Если (!bUseAnimInstance && (InSkelMeshComp->GetAnimInstance() != nullptr))
3779   Вызывает SetBoneInitialTransformsFromAnimInstance(InSkelMeshComp->GetAnimInstance())
3781 Иначе
3781   Если (InSkelMeshComp->GetSkeletalMeshAsset())
3783     Вызывает SetBoneInitialTransformsFromSkeletalMesh(InSkelMeshComp->GetSkeletalMeshAsset())
```

<a id="sym-34870"></a>

## UControlRig::SetBoneInitialTransformsFromSkeletalMesh

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 3788 · function

```
void UControlRig::SetBoneInitialTransformsFromSkeletalMesh(USkeletalMesh * InSkeletalMesh)
```

AST · строки 3788–3799

```
3790 Если (IsReadOnly())
3792   Завершает вызов без значения
3795 Если (ensure(InSkeletalMesh))
3797   Вызывает SetBoneInitialTransformsFromRefSkeleton(InSkeletalMesh->GetRefSkeleton())
```

<a id="sym-34871"></a>

## UControlRig::SetBoneInitialTransformsFromRefSkeleton

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 3801 · function

```
void UControlRig::SetBoneInitialTransformsFromRefSkeleton(const FReferenceSkeleton & InReferenceSkeleton)
```

AST · строки 3801–3826

```
3803 Если (IsReadOnly())
3805   Завершает вызов без значения
3808 Вызывает check(DynamicHierarchy)
3810 Вызывает DynamicHierarchy->ForEach<FRigBoneElement>([this, InReferenceSkeleton](FRigBoneElement* BoneElement) -> bool { if(BoneElement->BoneType == ERigBoneType::Imported) { const int32 BoneIndex = InReferenceSkeleton.FindBoneIndex(BoneElement->GetFName()); if (BoneIndex != INDEX_NONE) { const FTransform LocalInitialTransform = InReferenceSkeleton.GetRefBonePose()[BoneIndex]; DynamicHierarchy->SetTransform(BoneElement, LocalInitialTransform, ERigTransformType::InitialLocal, true, false); DynamicHierarchy->SetTransform(BoneElement, LocalInitialTransform, ERigTransformType::CurrentLocal, true, false); } } return true; })
3824 Записывает в bResetInitialTransformsBeforeConstruction значение false
3825 Вызывает RequestConstruction()
```

<a id="sym-34872"></a>

## UControlRig::SetBoneInitialTransformsFromRefSkeleton::__anoned1128070a02

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 3811 · function

```
bool UControlRig::SetBoneInitialTransformsFromRefSkeleton::__anoned1128070a02(FRigBoneElement* BoneElement)
```

Лямбда AST · строки 3811–3823

```
3810 Захват лямбды — [this, InReferenceSkeleton]
3812 Если (BoneElement->BoneType == ERigBoneType::Imported)
3814   Объявляет — const int32 BoneIndex = InReferenceSkeleton.FindBoneIndex(BoneElement->GetFName());
3815   Если (BoneIndex != INDEX_NONE)
3817     Объявляет — const FTransform LocalInitialTransform = InReferenceSkeleton.GetRefBonePose()[BoneIndex];
3818     Вызывает DynamicHierarchy->SetTransform(BoneElement, LocalInitialTransform, ERigTransformType::InitialLocal, true, false)
3819     Вызывает DynamicHierarchy->SetTransform(BoneElement, LocalInitialTransform, ERigTransformType::CurrentLocal, true, false)
3822 Возвращает true
```

<a id="sym-34873"></a>

## UControlRig::SetBoneInitialTransformsFromCompactPose

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 3828 · function

```
void UControlRig::SetBoneInitialTransformsFromCompactPose(FCompactPose * InCompactPose)
```

AST · строки 3828–3868

```
3830 Если (IsReadOnly())
3832   Завершает вызов без значения
3835 Вызывает check(InCompactPose)
3837 Если (!InCompactPose->IsValid())
3839   Завершает вызов без значения
3841 Если (!InCompactPose->GetBoneContainer().IsValid())
3843   Завершает вызов без значения
3846 Объявляет — FMemMark Mark(FMemStack::Get());
3848 Вызывает DynamicHierarchy->ForEach<FRigBoneElement>([this, InCompactPose](FRigBoneElement* BoneElement) -> bool { if (BoneElement->BoneType == ERigBoneType::Imported) { int32 MeshIndex = InCompactPose->GetBoneContainer().GetPoseBoneIndexForBoneName(BoneElement->GetFName()); if (MeshIndex != INDEX_NONE) { FCompactPoseBoneIndex CPIndex = InCompactPose->GetBoneContainer().MakeCompactPoseIndex(FMeshPoseBoneIndex(MeshIndex)); if (CPIndex != INDEX_NONE) { FTransform LocalInitialTransform = InCompactPose->GetRefPose(CPIndex); DynamicHierarchy->SetTransform(BoneElement, LocalInitialTransform, ERigTransformType::InitialLocal, true, false); } } } return true; })
3866 Записывает в bResetInitialTransformsBeforeConstruction значение false
3867 Вызывает RequestConstruction()
```

<a id="sym-34874"></a>

## UControlRig::SetBoneInitialTransformsFromCompactPose::__anoned1128070b02

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 3849 · function

```
bool UControlRig::SetBoneInitialTransformsFromCompactPose::__anoned1128070b02(FRigBoneElement* BoneElement)
```

Лямбда AST · строки 3849–3864

```
3848 Захват лямбды — [this, InCompactPose]
3850 Если (BoneElement->BoneType == ERigBoneType::Imported)
3852   Объявляет — int32 MeshIndex = InCompactPose->GetBoneContainer().GetPoseBoneIndexForBoneName(BoneElement->GetFName());
3853   Если (MeshIndex != INDEX_NONE)
3855     Объявляет — FCompactPoseBoneIndex CPIndex = InCompactPose->GetBoneContainer().MakeCompactPoseIndex(FMeshPoseBoneIndex(MeshIndex));
3856     Если (CPIndex != INDEX_NONE)
3858       Объявляет — FTransform LocalInitialTransform = InCompactPose->GetRefPose(CPIndex);
3859       Вызывает DynamicHierarchy->SetTransform(BoneElement, LocalInitialTransform, ERigTransformType::InitialLocal, true, false)
3863 Возвращает true
```

<a id="sym-34875"></a>

## UControlRig::GetControlCustomization

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 3870 · function

```
const FRigControlElementCustomization * UControlRig::GetControlCustomization(const FRigElementKey & InControl) const
```

AST · строки 3870–3888

```
3872 Вызывает check(InControl.Type == ERigElementType::Control)
3874 Если (const FRigControlElementCustomization* Customization = ControlCustomizations.Find(InControl))
3876   Возвращает Customization
3879 Если (DynamicHierarchy)
3881   Если (const FRigControlElement* ControlElement = DynamicHierarchy->Find<FRigControlElement>(InControl))
3883     Возвращает &ControlElement->Settings.Customization
3887 Возвращает nullptr
```

<a id="sym-34876"></a>

## UControlRig::SetControlCustomization

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 3890 · function

```
void UControlRig::SetControlCustomization(const FRigElementKey & InControl,const FRigControlElementCustomization & InCustomization)
```

AST · строки 3890–3900

```
3892 Если (IsReadOnly())
3894   Завершает вызов без значения
3897 Вызывает check(InControl.Type == ERigElementType::Control)
3899 Записывает в ControlCustomizations.FindOrAdd(InControl) значение InCustomization
```

<a id="sym-34877"></a>

## UControlRig::PostInitInstanceIfRequired

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 3902 · function

```
void UControlRig::PostInitInstanceIfRequired()
```

AST · строки 3902–3925

```
3904 Если (GetHierarchy() == nullptr || VM == nullptr)
3906   Если (HasAnyFlags(RF_ClassDefaultObject))
3908     Вызывает PostInitInstance(nullptr)
3910   Иначе
3912     Если (GeneratedBy)
3914       Вызывает ensure(VM == nullptr || VM == GeneratedBy->GetVM())
3915       Вызывает PostInitInstance(nullptr)
3917     Иначе
3919       Объявляет — UControlRig* CDO = GetClass()->GetDefaultObject<UControlRig>();
3920       Вызывает ensure(VM == nullptr || VM == CDO->VM)
3921       Вызывает PostInitInstance(CDO)
```

<a id="sym-34878"></a>

## UControlRig::DeclareConstructClasses

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 3928 · function

```
void UControlRig::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

AST · строки 3928–3933

```
3930 Вызывает Super::DeclareConstructClasses(OutConstructClasses, SpecificSubclass)
3931 Вызывает OutConstructClasses.Add(FTopLevelAssetPath(URigHierarchy::StaticClass()))
3932 Вызывает OutConstructClasses.Add(FTopLevelAssetPath(UAnimationDataSourceRegistry::StaticClass()))
```

<a id="sym-34879"></a>

## UControlRig::GetOwningSceneComponent

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 3937 · function

```
USceneComponent * UControlRig::GetOwningSceneComponent()
```

AST · строки 3937–3959

```
3939 Если (OuterSceneComponent == nullptr)
3941   Объявляет — const FControlRigExecuteContext& PublicContext = GetRigVMExtendedExecuteContext().GetPublicDataSafe<FControlRigExecuteContext>();
3942   Объявляет — const FRigUnitContext& Context = PublicContext.UnitContext;
3944   Если (Context.DataSourceRegistry)
3946     Объявляет — USceneComponent* SceneComponentFromRegistry = Context.DataSourceRegistry->RequestSource<USceneComponent>(UControlRig::OwnerComponent);
3947     Если (SceneComponentFromRegistry)
3949       Записывает в OuterSceneComponent значение SceneComponentFromRegistry
3953   Если (OuterSceneComponent == nullptr)
3955     Записывает в OuterSceneComponent значение Super::GetOwningSceneComponent()
3958 Возвращает OuterSceneComponent.Get()
```

<a id="sym-34880"></a>

## UControlRig::PostInitInstance

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 3961 · function

```
void UControlRig::PostInitInstance(URigVMHost * InCDO)
```

AST · строки 3961–4077

```
3963 Объявляет — const EObjectFlags SubObjectFlags = HasAnyFlags(RF_ClassDefaultObject) ? RF_Public | RF_DefaultSubObject : RF_Transient | RF_Transactional;
3968 Объявляет — FRigVMExtendedExecuteContext& Context = GetRigVMExtendedExecuteContext();
3970 Вызывает Context.SetContextPublicDataStruct(FControlRigExecuteContext::StaticStruct())
3972 Вызывает UpdateVMSettings()
3978 Если (!HasAnyFlags(RF_ClassDefaultObject))
3980   Объявляет — FGCScopeGuard Guard;
3982   Объявляет — URigHierarchy* ObjectFound = Cast<URigHierarchy>(StaticFindObjectFast(URigHierarchy::StaticClass(), this, TEXT("DynamicHierarchy"), EFindObjectFlags::ExactClass, RF_DefaultSubObject, EInternalObjectFlags::Remote | EInternalObjectFlags::LocalNotReady));
3983   Если (ObjectFound)
3985     Объявляет — FName NewName = MakeUniqueObjectName(GetTransientPackage(), URigHierarchy::StaticClass(), TEXT("DynamicHierarchy_Deleted"));
3986     Вызывает ObjectFound->Rename(*NewName.ToString(), GetTransientPackage(), REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional | REN_AllowPackageLinkerMismatch)
3987     Вызывает ObjectFound->MarkAsGarbage()
3991 Если (!IsRigModuleInstance())
3993   Записывает в DynamicHierarchy значение NewObject<URigHierarchy>(this, TEXT("DynamicHierarchy"), SubObjectFlags)
3995   Если (!IsInGameThread())
3999     Операция — (void)DynamicHierarchy->AtomicallyClearInternalFlags(EInternalObjectFlags::Async)
4004 Ветка препроцессора — #if WITH_EDITOR
4005   Если (!IsRigModuleInstance())
4007     Объявляет — const TWeakObjectPtr<UControlRig> WeakThis = this;
4008     Вызывает DynamicHierarchy->OnUndoRedo().AddStatic(&UControlRig::OnHierarchyTransformUndoRedoWeak, WeakThis)
4012 Если (!HasAnyFlags(RF_ClassDefaultObject))
4014   Объявляет — URigVM* SourceVM = nullptr;
4015   Если (InCDO)
4017     Записывает в SourceVM значение InCDO->GetVM()
4019   Иначе
4019     Если (GeneratedBy)
4021       Записывает в SourceVM значение GeneratedBy->GetVM()
4024   Если (SourceVM)
4026     Вызывает ensure(VM == nullptr || VM == SourceVM)
4027     Если (VM == nullptr)
4029       Записывает в VM значение SourceVM
4033 Иначе
4035   Вызывает check(InCDO == nullptr)
4037   Если (VM == nullptr)
4039     Записывает в VM значение NewObject<URigVM>(this, TEXT("ControlRig_VM"), SubObjectFlags)
4041     Если (!IsInGameThread())
4045       Операция — (void)VM->AtomicallyClearInternalFlags(EInternalObjectFlags::Async)
4057   Если (GetClass()->IsNative())
4059     Вызывает VM->AddToRoot()
4061     Если (!IsRigModuleInstance())
4063       Вызывает DynamicHierarchy->AddToRoot()
4068 Если (UControlRig* CDOControlRig = Cast<UControlRig>(InCDO))
4070   Если (DynamicHierarchy)
4072     Записывает в ElementKeyRedirector значение FRigElementKeyRedirector(CDOControlRig->ElementKeyRedirector, DynamicHierarchy)
4076 Вызывает RequestInit()
```

<a id="sym-34881"></a>

## UControlRig::SetDynamicHierarchy

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 4079 · function

```
void UControlRig::SetDynamicHierarchy(TObjectPtr<URigHierarchy> InHierarchy)
```

AST · строки 4079–4089

```
4082 Если (DynamicHierarchy && DynamicHierarchy->GetOuter() == this)
4084   Вызывает DynamicHierarchy->OnUndoRedo().RemoveAll(this)
4085   Вызывает DynamicHierarchy->Rename(nullptr, GetTransientPackage(), REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional)
4086   Вызывает DynamicHierarchy->MarkAsGarbage()
4088 Записывает в DynamicHierarchy значение InHierarchy
```

<a id="sym-34882"></a>

## UControlRig::CreateTransformableControlHandle

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 4091 · function

```
UTransformableControlHandle * UControlRig::CreateTransformableControlHandle(const FName & InControlName) const
```

AST · строки 4091–4146

```
4094 Объявляет — const FRigControlElement* ControlElement = FindControl(InControlName);
4095 Объявляет — auto IsConstrainable = [ControlElement]() { if (!ControlElement) { return false; } const FRigControlSettings& ControlSettings = ControlElement->Settings; if (ControlSettings.ControlType == ERigControlType::Bool || ControlSettings.ControlType == ERigControlType::Float || ControlSettings.ControlType == ERigControlType::ScaleFloat || ControlSettings.ControlType == ERigControlType::Integer) { return false; } return true; };
4114 Если (!IsConstrainable())
4116   Возвращает nullptr
4119 Объявляет — UTransformableControlHandle* CtrlHandle = NewObject<UTransformableControlHandle>(GetTransientPackage(), NAME_None, RF_Transactional);
4120 Вызывает check(CtrlHandle)
4121 Записывает в CtrlHandle->ControlRig значение const_cast<UControlRig*>(this)
4122 Записывает в CtrlHandle->ControlName значение InControlName
4124 Если (ControlElement->GetFName() != InControlName)
4126   Записывает в CtrlHandle->ControlName значение ControlElement->GetFName()
4128   Ветка препроцессора — #if WITH_EDITOR
4129     Объявляет — const FRigElementKey ControlKey(InControlName, ERigElementType::Control);
4130     Если (DynamicHierarchy->ReceivedNameSpaceBasedKeys.Contains(ControlKey))
4132       Вызывает UE_LOGF( LogControlRig, Warning, "%ls: control '%ls' has been accessed using a namespace based key ('%ls') when creating the control handle. Please consider updating your code.", *GetName(), *ControlElement->GetName(), *InControlName.ToString() )
4144 Вызывает CtrlHandle->RegisterDelegates()
4145 Возвращает CtrlHandle
```

<a id="sym-34883"></a>

## UControlRig::CreateTransformableControlHandle::__anoned1128070c02

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 4096 · function

```
UControlRig::CreateTransformableControlHandle::__anoned1128070c02()
```

Лямбда AST · строки 4096–4112

```
4095 Захват лямбды — [ControlElement]
4097 Если (!ControlElement)
4099   Возвращает false
4102 Объявляет — const FRigControlSettings& ControlSettings = ControlElement->Settings;
4103 Если (ControlSettings.ControlType == ERigControlType::Bool || ControlSettings.ControlType == ERigControlType::Float || ControlSettings.ControlType == ERigControlType::ScaleFloat || ControlSettings.ControlType == ERigControlType::Integer)
4108   Возвращает false
4111 Возвращает true
```

<a id="sym-34884"></a>

## UControlRig::OnHierarchyTransformUndoRedo

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 4148 · function

```
void UControlRig::OnHierarchyTransformUndoRedo(URigHierarchy * InHierarchy,const FRigElementKey & InKey,ERigTransformType::Type InTransformType,const FTransform & InTransform,bool bIsUndo)
```

AST · строки 4148–4157

```
4150 Если (InKey.Type == ERigElementType::Control)
4152   Если (FRigControlElement* ControlElement = InHierarchy->Find<FRigControlElement>(InKey))
4154     Вызывает ControlModified().Broadcast(this, ControlElement, FRigControlModifiedContext(EControlRigSetKey::Never))
```

<a id="sym-34885"></a>

## UControlRig::GenerateRequiredPluginsData

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 4159 · function

```
void UControlRig::GenerateRequiredPluginsData(FRigVMExtendedExecuteContext & Context)
```

AST · строки 4159–4178

```
4161 Вызывает Super::GenerateRequiredPluginsData(Context)
4163 Если (const URigHierarchy* Hierarchy = GetHierarchy())
4165   Цикл — for (int32 Index = 0; Index < Hierarchy->ElementComponents.Num(); Index++)
4167     Если (Hierarchy->ElementComponents[Index].IsValid())
4169       Объявляет — const FRigBaseComponent* Component = Hierarchy->ElementComponents[Index].GetPtr<FRigBaseComponent>();
4170       Объявляет — const FString PluginName = RigVMTypeUtils::GetPluginName(Component->GetScriptStruct());
4171       Если (!PluginName.IsEmpty())
4173         Вызывает RequiredPlugins.AddUnique(PluginName)
```

<a id="sym-34886"></a>

## UControlRig::FPoseScope::FPoseScope

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 4180 · function

```
UControlRig::FPoseScope::FPoseScope(UControlRig * InControlRig,ERigElementType InFilter,const TArray<FRigElementKey> & InElements,const ERigTransformType::Type InTransformType)
```

Границы Ctags · строки 4180–4188

```
4185 Вызывает check(InControlRig)
4186 Объявляет — const TArrayView<const FRigElementKey> ElementView(InElements.GetData(), InElements.Num());
4187 Записывает в CachedPose значение InControlRig->GetHierarchy()->GetPose(IsInitial(InTransformType), InFilter, ElementView)
```

<a id="sym-34887"></a>

## UControlRig::FPoseScope::~FPoseScope

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 4190 · function

```
UControlRig::FPoseScope::~FPoseScope()
```

Границы Ctags · строки 4190–4195

```
4192 Вызывает check(ControlRig)
4194 Вызывает ControlRig->GetHierarchy()->SetPose(CachedPose, TransformType)
```

<a id="sym-34888"></a>

## UControlRig::FTransientControlScope::FTransientControlScope

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 4199 · function

```
UControlRig::FTransientControlScope::FTransientControlScope(TObjectPtr<URigHierarchy> InHierarchy)
```

Границы Ctags · строки 4199–4215

```
4202 Перебор — for (FRigControlElement* Control : Hierarchy->GetTransientControls())
4204   Объявляет — FTransientControlInfo Info;
4205   Записывает в Info.Name значение Control->GetFName()
4206   Записывает в Info.Parent значение Hierarchy->GetFirstParent(Control->GetKey())
4207   Записывает в Info.Settings значение Control->Settings
4209   Записывает в Info.Value значение Hierarchy->GetControlValue(Control->GetKey(),ERigControlValueType::Current)
4210   Записывает в Info.OffsetTransform значение Hierarchy->GetControlOffsetTransform(Control, ERigTransformType::CurrentLocal)
4211   Записывает в Info.ShapeTransform значение Hierarchy->GetControlShapeTransform(Control, ERigTransformType::CurrentLocal)
4213   Вызывает SavedTransientControls.Add(Info)
```

<a id="sym-34889"></a>

## UControlRig::FTransientControlScope::~FTransientControlScope

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 4217 · function

```
UControlRig::FTransientControlScope::~FTransientControlScope()
```

Границы Ctags · строки 4217–4235

```
4219 Если (URigHierarchyController* Controller = Hierarchy->GetController())
4221   Перебор — for (const FTransientControlInfo& Info : SavedTransientControls)
4223     Вызывает Controller->AddControl( Info.Name, Info.Parent, Info.Settings, Info.Value, Info.OffsetTransform, Info.ShapeTransform, false, false )
```

<a id="sym-34890"></a>

## UControlRig::GetShapeLibraryHash

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 4239 · function

```
uint32 UControlRig::GetShapeLibraryHash() const
```

AST · строки 4239–4251

```
4241 Объявляет — uint32 Hash = 0;
4242 Перебор — for(const TPair<FString, FString>& Pair : ShapeLibraryNameMap)
4244   Записывает в Hash значение HashCombine(Hash, HashCombine(GetTypeHash(Pair.Key), GetTypeHash(Pair.Value)))
4246 Перебор — for(const TSoftObjectPtr<UControlRigShapeLibrary>& ShapeLibrary : ShapeLibraries)
4248   Записывает в Hash значение HashCombine(Hash, GetTypeHash(ShapeLibrary.GetUniqueID()))
4250 Возвращает Hash
```

<a id="sym-34891"></a>

## UControlRig::GetReplayTimeIndex

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 4253 · function

```
int32 UControlRig::GetReplayTimeIndex() const
```

AST · строки 4253–4256

```
4255 Возвращает ReplayTimeIndex
```

<a id="sym-34892"></a>

## UControlRig::SetReplayTimeIndex

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 4258 · function

```
void UControlRig::SetReplayTimeIndex(int32 InReplayTimeIndex)
```

Выполняет присваивание ReplayTimeIndex из InReplayTimeIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4258–4261

```
4260 Записывает в ReplayTimeIndex значение InReplayTimeIndex
```

<a id="sym-34893"></a>

## UControlRig::DisableReplay

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 4263 · function

```
void UControlRig::DisableReplay()
```

Выполняет присваивание Replay из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4263–4266

```
4265 Записывает в Replay значение nullptr
```

<a id="sym-34894"></a>

## UControlRig::IsReplayEnabled

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 4268 · function

```
bool UControlRig::IsReplayEnabled() const
```

AST · строки 4268–4271

```
4270 Возвращает GetReplayTimeIndex() != INDEX_NONE && Replay != nullptr
```

<a id="sym-34895"></a>

## UControlRig::SetReplay

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRig.cpp, строка 4273 · function

```
void UControlRig::SetReplay(UControlRigReplay * InReplay)
```

AST · строки 4273–4286

```
4275 Если (IsReadOnly())
4277   Завершает вызов без значения
4280 Если (InReplay == nullptr)
4282   Вызывает DisableReplay()
4283   Завершает вызов без значения
4285 Записывает в Replay значение InReplay
```

<a id="sym-34896"></a>

## FControlRigAnimInstanceProxy::Initialize

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigAnimInstance.cpp, строка 11 · function

```
void FControlRigAnimInstanceProxy::Initialize(UAnimInstance * InAnimInstance)
```

Передаёт управление FAnimInstanceProxy::Initialize с аргументами InAnimInstance. Сам вызов записан как отдельная инструкция.

AST · строки 11–14

```
13 Вызывает FAnimInstanceProxy::Initialize(InAnimInstance)
```

<a id="sym-34897"></a>

## FControlRigAnimInstanceProxy::Evaluate

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigAnimInstance.cpp, строка 16 · function

```
bool FControlRigAnimInstanceProxy::Evaluate(FPoseContext & Output)
```

AST · строки 16–61

```
18 Если (StoredTransforms.Num() == 0 && StoredCurves.Num() == 0 && !StoredAttributes.ContainsData())
20   Возвращает false
23 Объявляет — FComponentSpacePoseContext CSContext(this);
24 Вызывает CSContext.Pose.InitPose(Output.Pose)
26 Объявляет — TArray<FCompactPoseBoneIndex> ModifiedBones;
28 Объявляет — const FBoneContainer& BoneContainer = Output.Pose.GetBoneContainer();
30 Перебор — for (TPair<FMeshPoseBoneIndex, FTransform>& StoredTransform : StoredTransforms)
32   Объявляет — const FMeshPoseBoneIndex& MeshPoseBoneIndexToModify = StoredTransform.Key;
33   Объявляет — FSkeletonPoseBoneIndex SkeletonPoseBoneIndex = BoneContainer.GetSkeletonPoseIndexFromMeshPoseIndex(MeshPoseBoneIndexToModify);
34   Объявляет — FCompactPoseBoneIndex CompactIndex = BoneContainer.GetCompactPoseIndexFromSkeletonPoseIndex(SkeletonPoseBoneIndex);
36   Если (CompactIndex.GetInt() != INDEX_NONE)
38     Вызывает CSContext.Pose.SetComponentSpaceTransform(CompactIndex, StoredTransform.Value)
39     Вызывает ModifiedBones.Add(CompactIndex)
43 Объявляет — FCompactPose CompactPose(Output.Pose);
44 Вызывает FCSPose<FCompactPose>::ConvertComponentPosesToLocalPosesSafe(CSContext.Pose, CompactPose)
47 Вызывает Output.ResetToRefPose()
49 Перебор — for (const FCompactPoseBoneIndex& ModifiedBone : ModifiedBones)
51   Записывает в Output.Pose[ModifiedBone] значение CompactPose[ModifiedBone]
54 Объявляет — FBlendedCurve Curve;
55 Вызывает UE::Anim::FCurveUtils::BuildUnsorted(Curve, StoredCurves)
56 Вызывает Output.Curve.Combine(Curve)
58 Вызывает Output.CustomAttributes.CopyFrom(StoredAttributes, Output.Pose.GetBoneContainer())
60 Возвращает true
```

<a id="sym-34898"></a>

## FControlRigAnimInstanceProxy::UpdateAnimationNode

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigAnimInstance.cpp, строка 63 · function

```
void FControlRigAnimInstanceProxy::UpdateAnimationNode(const FAnimationUpdateContext & InContext)
```

Передаёт управление UpdateCounter.Increment без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 63–67

```
66 Вызывает UpdateCounter.Increment()
```

<a id="sym-34899"></a>

## FControlRigAnimInstanceProxy::~FControlRigAnimInstanceProxy

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigAnimInstance.cpp, строка 69 · function

```
FControlRigAnimInstanceProxy::~FControlRigAnimInstanceProxy()
```

AST · строки 69–71

```
70 Пустое тело функции.
```

<a id="sym-34900"></a>

## UControlRigAnimInstance::UControlRigAnimInstance

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigAnimInstance.cpp, строка 75 · function

```
UControlRigAnimInstance::UControlRigAnimInstance(const FObjectInitializer & ObjectInitializer)
```

AST · строки 75–79

```
76 Инициализирует — : Super(ObjectInitializer)
78 Записывает в bUseMultiThreadedAnimationUpdate значение false
```

<a id="sym-34901"></a>

## UControlRigAnimInstance::CreateAnimInstanceProxy

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigAnimInstance.cpp, строка 81 · function

```
FAnimInstanceProxy * UControlRigAnimInstance::CreateAnimInstanceProxy()
```

AST · строки 81–84

```
83 Возвращает new FControlRigAnimInstanceProxy(this)
```

<a id="sym-34902"></a>

## FControlRigAssetStrongReference::FControlRigAssetStrongReference

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigAssetReference.cpp, строка 11 · function

```
FControlRigAssetStrongReference::FControlRigAssetStrongReference(UObject * InAsset)
```

AST · строки 11–33

```
13 Если (!InAsset)
15   Завершает вызов без значения
17 Если (UBlueprint* Blueprint = Cast<UBlueprint>(InAsset))
19   Записывает в BlueprintRigClass значение Blueprint->GeneratedClass.Get()
21 Иначе
21   Если (UBlueprintGeneratedClass* GeneratedClass = Cast<UBlueprintGeneratedClass>(InAsset))
23     Записывает в BlueprintRigClass значение GeneratedClass
25   Иначе
25     Если (UControlRigRuntimeAsset* RuntimeAsset = Cast<UControlRigRuntimeAsset>(InAsset))
27       Записывает в ControlRigAsset значение RuntimeAsset
29     Иначе
29       Если (TSubclassOf<UControlRig> ControlRigClass = Cast<UClass>(InAsset))
31         Записывает в BlueprintRigClass значение ControlRigClass.Get()
```

<a id="sym-34903"></a>

## FControlRigAssetStrongReference::FControlRigAssetStrongReference

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigAssetReference.cpp, строка 35 · function

```
FControlRigAssetStrongReference::FControlRigAssetStrongReference(TSubclassOf<UControlRig> InClass)
```

AST · строки 35–37

```
36 Инициализирует — : BlueprintRigClass(InClass), ControlRigAsset(nullptr)
37 Пустое тело функции.
```

<a id="sym-34904"></a>

## FControlRigAssetStrongReference::FControlRigAssetStrongReference

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigAssetReference.cpp, строка 39 · function

```
FControlRigAssetStrongReference::FControlRigAssetStrongReference(TObjectPtr<UControlRigRuntimeAsset> InRuntimeAsset)
```

AST · строки 39–41

```
40 Инициализирует — : BlueprintRigClass(nullptr), ControlRigAsset(InRuntimeAsset)
41 Пустое тело функции.
```

<a id="sym-34905"></a>

## FControlRigAssetStrongReference::Reset

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigAssetReference.cpp, строка 43 · function

```
void FControlRigAssetStrongReference::Reset()
```

AST · строки 43–47

```
45 Записывает в BlueprintRigClass значение nullptr
46 Записывает в ControlRigAsset значение nullptr
```

<a id="sym-34906"></a>

## FControlRigAssetStrongReference::operator ==

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigAssetReference.cpp, строка 49 · function

```
bool FControlRigAssetStrongReference::operator ==(const FControlRigAssetStrongReference & InOtherValue) const
```

AST · строки 49–52

```
51 Возвращает BlueprintRigClass == InOtherValue.BlueprintRigClass && ControlRigAsset == InOtherValue.ControlRigAsset
```

<a id="sym-34907"></a>

## FControlRigAssetStrongReference::IsValid

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigAssetReference.cpp, строка 54 · function

```
bool FControlRigAssetStrongReference::IsValid() const
```

AST · строки 54–57

```
56 Возвращает BlueprintRigClass != nullptr || ControlRigAsset != nullptr
```

<a id="sym-34908"></a>

## FControlRigAssetStrongReference::GetName

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigAssetReference.cpp, строка 59 · function

```
FString FControlRigAssetStrongReference::GetName() const
```

AST · строки 59–70

```
61 Если (BlueprintRigClass)
63   Возвращает BlueprintRigClass->GetName()
65 Если (ControlRigAsset)
67   Возвращает ControlRigAsset->GetName()
69 Возвращает FString()
```

<a id="sym-34909"></a>

## FControlRigAssetStrongReference::GetPathName

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigAssetReference.cpp, строка 72 · function

```
FString FControlRigAssetStrongReference::GetPathName() const
```

AST · строки 72–83

```
74 Если (BlueprintRigClass)
76   Возвращает BlueprintRigClass->GetPathName()
78 Если (ControlRigAsset)
80   Возвращает ControlRigAsset.GetPathName()
82 Возвращает FString()
```

<a id="sym-34910"></a>

## FControlRigAssetStrongReference::Get

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigAssetReference.cpp, строка 85 · function

```
UObject * FControlRigAssetStrongReference::Get() const
```

AST · строки 85–96

```
87 Если (BlueprintRigClass)
89   Возвращает BlueprintRigClass
91 Если (ControlRigAsset)
93   Возвращает ControlRigAsset
95 Возвращает nullptr
```

<a id="sym-34911"></a>

## FControlRigAssetStrongReference::IsRigModule

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigAssetReference.cpp, строка 98 · function

```
bool FControlRigAssetStrongReference::IsRigModule() const
```

AST · строки 98–110

```
100 Если (BlueprintRigClass)
102   Объявляет — UControlRig* ClassDefaultObject = BlueprintRigClass->GetDefaultObject<UControlRig>();
103   Возвращает ClassDefaultObject->IsRigModule()
105 Если (ControlRigAsset)
107   Возвращает ControlRigAsset->IsRigModule()
109 Возвращает false
```

<a id="sym-34912"></a>

## FControlRigAssetStrongReference::IsModularRig

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigAssetReference.cpp, строка 112 · function

```
bool FControlRigAssetStrongReference::IsModularRig() const
```

AST · строки 112–124

```
114 Если (BlueprintRigClass)
116   Объявляет — UControlRig* ClassDefaultObject = BlueprintRigClass->GetDefaultObject<UControlRig>();
117   Возвращает ClassDefaultObject->IsModularRig()
119 Если (ControlRigAsset)
121   Возвращает ControlRigAsset->IsModularRig()
123 Возвращает false
```

<a id="sym-34913"></a>

## FControlRigAssetStrongReference::GetRigClass

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigAssetReference.cpp, строка 126 · function

```
UClass * FControlRigAssetStrongReference::GetRigClass() const
```

AST · строки 126–137

```
128 Если (BlueprintRigClass)
130   Возвращает BlueprintRigClass.Get()
132 Если (ControlRigAsset)
134   Возвращает ControlRigAsset->GetRigVMHostClass()
136 Возвращает nullptr
```

<a id="sym-34914"></a>

## FControlRigAssetStrongReference::GetRigModuleSettings

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigAssetReference.cpp, строка 139 · function

```
const FRigModuleSettings & FControlRigAssetStrongReference::GetRigModuleSettings() const
```

Границы Ctags · строки 139–152

```
141 Если (BlueprintRigClass)
143   Объявляет — UControlRig* ClassDefaultObject = BlueprintRigClass->GetDefaultObject<UControlRig>();
144   Возвращает ClassDefaultObject->GetRigModuleSettings()
146 Если (ControlRigAsset)
148   Возвращает ControlRigAsset->GetRigModuleSettings()
150 Объявляет — static FRigModuleSettings EmptySettings;
151 Возвращает EmptySettings
```

<a id="sym-34915"></a>

## FControlRigAssetStrongReference::GetSupportedEvents

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigAssetReference.cpp, строка 154 · function

```
const TArray<FName> & FControlRigAssetStrongReference::GetSupportedEvents() const
```

Границы Ctags · строки 154–168

```
156 Если (BlueprintRigClass)
158   Объявляет — UControlRig* ClassDefaultObject = BlueprintRigClass->GetDefaultObject<UControlRig>();
159   Возвращает ClassDefaultObject->GetSupportedEvents()
161 Если (ControlRigAsset)
163   Возвращает ControlRigAsset->GetSupportedEventNames()
166 Объявляет — static TArray<FName> EmptySupportedEvents;
167 Возвращает EmptySupportedEvents
```

<a id="sym-34916"></a>

## FControlRigAssetStrongReference::GetExternalVariables

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigAssetReference.cpp, строка 170 · function

```
TArray<FRigVMExternalVariable> FControlRigAssetStrongReference::GetExternalVariables() const
```

AST · строки 170–183

```
172 Если (BlueprintRigClass)
174   Объявляет — UControlRig* ClassDefaultObject = BlueprintRigClass->GetDefaultObject<UControlRig>();
175   Возвращает ClassDefaultObject->GetExternalVariables()
177 Если (ControlRigAsset)
179   Возвращает ControlRigAsset->GetExternalVariables()
181 Объявляет — static TArray<FRigVMExternalVariable> EmptyExternalVariables;
182 Возвращает EmptyExternalVariables
```

<a id="sym-34917"></a>

## FControlRigAssetStrongReference::GetRigVMExtendedExecuteContext

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigAssetReference.cpp, строка 185 · function

```
FRigVMExtendedExecuteContext & FControlRigAssetStrongReference::GetRigVMExtendedExecuteContext() const
```

Границы Ctags · строки 185–198

```
187 Если (BlueprintRigClass)
189   Объявляет — UControlRig* ClassDefaultObject = BlueprintRigClass->GetDefaultObject<UControlRig>();
190   Возвращает ClassDefaultObject->GetRigVMExtendedExecuteContext()
192 Если (ControlRigAsset)
194   Возвращает *ControlRigAsset->GetRigVMExtendedExecuteContext()
196 Объявляет — static FRigVMExtendedExecuteContext EmptyContext;
197 Возвращает EmptyContext
```

<a id="sym-34918"></a>

## FControlRigAssetStrongReference::GetModularRigModel

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigAssetReference.cpp, строка 200 · function

```
const FModularRigModel & FControlRigAssetStrongReference::GetModularRigModel() const
```

Границы Ctags · строки 200–218

```
202 Если (IsModularRig())
204   Если (BlueprintRigClass)
206     Если (UModularRig* ClassDefaultObject = BlueprintRigClass->GetDefaultObject<UModularRig>())
208       Возвращает ClassDefaultObject->GetModularRigModel()
211   Если (ControlRigAsset)
213     Возвращает ControlRigAsset->GetModularRigModel()
216 Объявляет — static FModularRigModel EmptyModel;
217 Возвращает EmptyModel
```

<a id="sym-34919"></a>

## FControlRigAssetStrongReference::GetDefaultHierarchy

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigAssetReference.cpp, строка 220 · function

```
URigHierarchy * FControlRigAssetStrongReference::GetDefaultHierarchy() const
```

AST · строки 220–236

```
222 Если (BlueprintRigClass)
224   Если (UControlRig* ClassDefaultObject = BlueprintRigClass->GetDefaultObject<UControlRig>())
226     Возвращает ClassDefaultObject->GetHierarchy()
230 Если (ControlRigAsset)
232   Возвращает ControlRigAsset->GetHierarchy()
235 Возвращает nullptr
```

<a id="sym-34920"></a>

## FControlRigAssetStrongReference::IsNative

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigAssetReference.cpp, строка 238 · function

```
bool FControlRigAssetStrongReference::IsNative() const
```

AST · строки 238–251

```
240 Если (BlueprintRigClass)
242   Возвращает BlueprintRigClass->IsNative()
245 Если (ControlRigAsset)
247   Возвращает ControlRigAsset->IsNative()
250 Возвращает false
```

<a id="sym-34921"></a>

## FControlRigAssetStrongReference::ForEachVariableProperty

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigAssetReference.cpp, строка 253 · function

```
void FControlRigAssetStrongReference::ForEachVariableProperty(TFunction<bool (const FProperty *)> PerVariableProperty)
```

AST · строки 253–276

```
255 Если (BlueprintRigClass)
257   Цикл — for (TFieldIterator<FProperty> PropertyIt(BlueprintRigClass.Get()); PropertyIt; ++PropertyIt)
259     Если (!PerVariableProperty(*PropertyIt))
261       Выходит из ближайшего цикла или switch — break;
265 Иначе
265   Если (ControlRigAsset)
267     Объявляет — FRigVMPropertyBag* PropertyBag = &ControlRigAsset->Variables;
268     Цикл — for (int32 PropertyIndex = 0; PropertyIndex < PropertyBag->Num(); PropertyIndex++)
270       Если (!PerVariableProperty(PropertyBag->GetProperty(PropertyIndex)))
272         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-34922"></a>

## FControlRigAssetStrongReference::FindVariablePropertyByName

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigAssetReference.cpp, строка 278 · function

```
const FProperty * FControlRigAssetStrongReference::FindVariablePropertyByName(const FName & InName) const
```

AST · строки 278–291

```
280 Если (BlueprintRigClass)
282   Возвращает BlueprintRigClass->FindPropertyByName(InName)
284 Иначе
284   Если (ControlRigAsset)
286     Объявляет — FRigVMPropertyBag* PropertyBag = &ControlRigAsset->Variables;
287     Возвращает PropertyBag->FindPropertyByName(InName)
290 Возвращает nullptr
```

<a id="sym-34923"></a>

## FControlRigAssetStrongReference::GetVariant

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigAssetReference.cpp, строка 293 · function

```
FRigVMVariant FControlRigAssetStrongReference::GetVariant() const
```

AST · строки 293–300

```
295 Если (TScriptInterface<IRigVMRuntimeAssetInterface> RuntimeAsset = Get())
297   Возвращает RuntimeAsset->GetAssetVariant()
299 Возвращает FRigVMVariant()
```

<a id="sym-34924"></a>

## FControlRigAssetStrongReference::GetVariablesStruct

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigAssetReference.cpp, строка 302 · function

```
UStruct * FControlRigAssetStrongReference::GetVariablesStruct() const
```

AST · строки 302–314

```
304 Если (BlueprintRigClass)
306   Возвращает BlueprintRigClass.Get()
308 Если (ControlRigAsset)
310   Возвращает const_cast<UPropertyBag*>(ControlRigAsset->GetVariablesPropertyBag()->GetPropertyBagStruct())
313 Возвращает nullptr
```

<a id="sym-34925"></a>

## FControlRigAssetStrongReference::GetVariablesMemory

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigAssetReference.cpp, строка 316 · function

```
uint8 * FControlRigAssetStrongReference::GetVariablesMemory() const
```

AST · строки 316–328

```
318 Если (BlueprintRigClass)
320   Возвращает reinterpret_cast<uint8*>(BlueprintRigClass->GetDefaultObject<UControlRig>())
322 Если (ControlRigAsset)
324   Возвращает ControlRigAsset->Variables.GetMutableValue().GetMemory()
327 Возвращает nullptr
```

<a id="sym-34926"></a>

## FControlRigAssetStrongReference::GetEditorAsset

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigAssetReference.cpp, строка 331 · function

```
UObject * FControlRigAssetStrongReference::GetEditorAsset() const
```

AST · строки 331–346

```
333 Если (BlueprintRigClass)
335   Если (URigVMBlueprintGeneratedClass* GeneratedClass = Cast<URigVMBlueprintGeneratedClass>(BlueprintRigClass.Get()))
337     Возвращает GeneratedClass->ClassGeneratedBy
340 Если (ControlRigAsset)
342   Возвращает ControlRigAsset->GetEditorOnlyData()
345 Возвращает nullptr
```

<a id="sym-34927"></a>

## FControlRigAssetStrongReference::IsSourceOf

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigAssetReference.cpp, строка 349 · function

```
bool FControlRigAssetStrongReference::IsSourceOf(UObject * InObject) const
```

AST · строки 349–364

```
351 Если (BlueprintRigClass)
353   Возвращает InObject->GetClass() == BlueprintRigClass.Get()
355 Если (ControlRigAsset)
357   Если (URigVMHost* RigVMHost = Cast<URigVMHost>(InObject))
359     Возвращает RigVMHost->GetGeneratedByAsset() == ControlRigAsset.Get()
363 Возвращает false
```

<a id="sym-34928"></a>

## FControlRigAssetStrongReference::CreateInstance

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigAssetReference.cpp, строка 366 · function

```
UControlRig * FControlRigAssetStrongReference::CreateInstance(UObject * InOuter,const FName InName,EObjectFlags InFlags) const
```

AST · строки 366–378

```
368 Если (BlueprintRigClass)
370   Возвращает NewObject<UControlRig>(InOuter, BlueprintRigClass.Get(), InName, InFlags)
372 Если (ControlRigAsset)
374   Возвращает Cast<UControlRig>(ControlRigAsset->InstantiateObject(InOuter, InName, InFlags))
377 Возвращает nullptr
```

<a id="sym-34929"></a>

## GetTypeHash

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigAssetReference.cpp, строка 380 · function

```
uint32 GetTypeHash(const FControlRigAssetStrongReference & InSource)
```

AST · строки 380–383

```
382 Возвращает HashCombine(GetTypeHash(InSource.BlueprintRigClass), GetTypeHash(InSource.ControlRigAsset))
```

<a id="sym-34930"></a>

## FControlRigAssetSoftReference::FControlRigAssetSoftReference

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigAssetReference.cpp, строка 385 · function

```
FControlRigAssetSoftReference::FControlRigAssetSoftReference(UObject * InAsset)
```

AST · строки 385–407

```
387 Если (!InAsset)
389   Завершает вызов без значения
391 Если (UBlueprint* Blueprint = Cast<UBlueprint>(InAsset))
393   Записывает в BlueprintRigClass значение Blueprint->GeneratedClass.Get()
395 Иначе
395   Если (UBlueprintGeneratedClass* GeneratedClass = Cast<UBlueprintGeneratedClass>(InAsset))
397     Записывает в BlueprintRigClass значение GeneratedClass
399   Иначе
399     Если (UControlRigRuntimeAsset* RuntimeAsset = Cast<UControlRigRuntimeAsset>(InAsset))
401       Записывает в ControlRigAsset значение RuntimeAsset
403     Иначе
403       Если (TSubclassOf<UControlRig> ControlRigClass = Cast<UClass>(InAsset))
405         Записывает в BlueprintRigClass значение ControlRigClass.Get()
```

<a id="sym-34931"></a>

## FControlRigAssetSoftReference::FControlRigAssetSoftReference

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigAssetReference.cpp, строка 409 · function

```
FControlRigAssetSoftReference::FControlRigAssetSoftReference(TSoftClassPtr<UControlRig> InClass)
```

AST · строки 409–411

```
410 Инициализирует — : BlueprintRigClass(InClass)
411 Пустое тело функции.
```

<a id="sym-34932"></a>

## FControlRigAssetSoftReference::FControlRigAssetSoftReference

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigAssetReference.cpp, строка 413 · function

```
FControlRigAssetSoftReference::FControlRigAssetSoftReference(TSoftObjectPtr<UControlRigRuntimeAsset> InRuntimeAsset)
```

AST · строки 413–415

```
414 Инициализирует — : ControlRigAsset(InRuntimeAsset)
415 Пустое тело функции.
```

<a id="sym-34933"></a>

## FControlRigAssetSoftReference::operator ==

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigAssetReference.cpp, строка 417 · function

```
bool FControlRigAssetSoftReference::operator ==(const FControlRigAssetSoftReference & InOtherValue) const
```

AST · строки 417–420

```
419 Возвращает BlueprintRigClass == InOtherValue.BlueprintRigClass && ControlRigAsset == InOtherValue.ControlRigAsset
```

<a id="sym-34934"></a>

## FControlRigAssetSoftReference::IsValid

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigAssetReference.cpp, строка 422 · function

```
bool FControlRigAssetSoftReference::IsValid() const
```

AST · строки 422–427

```
424 Объявляет — const bool bBlueprintIsValid = BlueprintRigClass.IsValid() || BlueprintRigClass.IsPending();
425 Объявляет — const bool bAssetIsValid = ControlRigAsset.IsValid() || ControlRigAsset.IsPending();
426 Возвращает bBlueprintIsValid || bAssetIsValid
```

<a id="sym-34935"></a>

## FControlRigAssetSoftReference::GetName

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigAssetReference.cpp, строка 429 · function

```
FString FControlRigAssetSoftReference::GetName() const
```

AST · строки 429–440

```
431 Если (BlueprintRigClass.IsValid() || BlueprintRigClass.IsPending())
433   Возвращает BlueprintRigClass.GetAssetName()
435 Если (ControlRigAsset.IsValid() || ControlRigAsset.IsPending())
437   Возвращает ControlRigAsset.GetAssetName()
439 Возвращает FString()
```

<a id="sym-34936"></a>

## FControlRigAssetSoftReference::GetPathName

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigAssetReference.cpp, строка 442 · function

```
FString FControlRigAssetSoftReference::GetPathName() const
```

AST · строки 442–453

```
444 Если (BlueprintRigClass.IsValid() || BlueprintRigClass.IsPending())
446   Возвращает BlueprintRigClass.ToSoftObjectPath().GetAssetPath().ToString()
448 Если (ControlRigAsset.IsValid() || ControlRigAsset.IsPending())
450   Возвращает ControlRigAsset.ToSoftObjectPath().GetAssetPath().ToString()
452 Возвращает FString()
```

<a id="sym-34937"></a>

## FControlRigAssetSoftReference::GetVariant

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigAssetReference.cpp, строка 455 · function

```
FRigVMVariant FControlRigAssetSoftReference::GetVariant() const
```

AST · строки 455–462

```
457 Если (TScriptInterface<IRigVMRuntimeAssetInterface> RuntimeAsset = Get())
459   Возвращает RuntimeAsset->GetAssetVariant()
461 Возвращает FRigVMVariant()
```

<a id="sym-34938"></a>

## FControlRigAssetSoftReference::LoadStrongReference

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigAssetReference.cpp, строка 464 · function

```
FControlRigAssetStrongReference FControlRigAssetSoftReference::LoadStrongReference(bool bForceLoad) const
```

Возвращает результат LoadSynchronous с аргументами bForceLoad. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 464–467

```
466 Возвращает LoadSynchronous(bForceLoad)
```

<a id="sym-34939"></a>

## FControlRigAssetSoftReference::ToSoftObjectPath

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigAssetReference.cpp, строка 469 · function

```
FSoftObjectPath FControlRigAssetSoftReference::ToSoftObjectPath() const
```

AST · строки 469–480

```
471 Если (BlueprintRigClass.IsValid() || BlueprintRigClass.IsPending())
473   Возвращает BlueprintRigClass.ToSoftObjectPath()
475 Если (ControlRigAsset.IsValid() || ControlRigAsset.IsPending())
477   Возвращает ControlRigAsset.ToSoftObjectPath()
479 Возвращает FSoftObjectPath()
```

<a id="sym-34940"></a>

## FControlRigAssetSoftReference::Get

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigAssetReference.cpp, строка 484 · function

```
UObject * FControlRigAssetSoftReference::Get() const
```

AST · строки 484–495

```
486 Если (BlueprintRigClass.IsValid())
488   Возвращает BlueprintRigClass.Get()
490 Если (ControlRigAsset.IsValid())
492   Возвращает ControlRigAsset.Get()
494 Возвращает nullptr
```

<a id="sym-34941"></a>

## FControlRigAssetSoftReference::LoadSynchronous

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigAssetReference.cpp, строка 497 · function

```
UObject * FControlRigAssetSoftReference::LoadSynchronous(bool bForceLoad) const
```

AST · строки 497–520

```
499 Объявляет — UObject* Result = nullptr;
500 Если (bForceLoad || !IsAsyncLoading())
502   Если (BlueprintRigClass.IsValid() || BlueprintRigClass.IsPending())
504     Записывает в Result значение BlueprintRigClass.LoadSynchronous()
506   Если (!Result)
508     Если (ControlRigAsset.IsValid() || ControlRigAsset.IsPending())
510       Записывает в Result значение ControlRigAsset.LoadSynchronous()
514 Иначе
517   Записывает в Result значение Get()
519 Возвращает Result
```

<a id="sym-34942"></a>

## GetTypeHash

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigAssetReference.cpp, строка 522 · function

```
uint32 GetTypeHash(const FControlRigAssetSoftReference & InSource)
```

AST · строки 522–525

```
524 Возвращает HashCombine(GetTypeHash(InSource.BlueprintRigClass), GetTypeHash(InSource.ControlRigAsset))
```

<a id="sym-34943"></a>

## UControlRigShapeLibraryLink::SetShapeLibrary

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigAssetUserData.cpp, строка 8 · function

```
void UControlRigShapeLibraryLink::SetShapeLibrary(TSoftObjectPtr<UControlRigShapeLibrary> InShapeLibrary)
```

AST · строки 8–21

```
10 Вызывает InvalidateCache()
11 Записывает в ShapeLibrary значение InShapeLibrary
12 Записывает в ShapeLibraryCached значение InShapeLibrary.Get()
13 Вызывает ShapeNames.Reset()
14 Если (ShapeLibraryCached)
16   Перебор — for(const FControlRigShapeDefinition& Shape : ShapeLibraryCached->Shapes)
18     Вызывает ShapeNames.Add(Shape.ShapeName)
```

<a id="sym-34944"></a>

## UControlRigShapeLibraryLink::GetUserData

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigAssetUserData.cpp, строка 23 · function

```
const UNameSpacedUserData::FUserData * UControlRigShapeLibraryLink::GetUserData(const FString & InPath,FString * OutErrorMessage) const
```

AST · строки 23–62

```
26 Если (const FUserData* ResultFromSuper = Super::GetUserData(InPath))
28   Возвращает ResultFromSuper
31 Если (ShapeLibrary)
33   Если (InPath.Equals(GET_MEMBER_NAME_STRING_CHECKED(UControlRigShapeLibraryLink, ShapeLibrary), ESearchCase::CaseSensitive))
35     Вызывает UpdateShapeLibraryCache()
36     Объявляет — static const FProperty* ShapeLibraryProperty = FindPropertyByName(StaticClass(), GET_MEMBER_NAME_CHECKED(UControlRigShapeLibraryLink, ShapeLibraryCached));
37     Объявляет — const FUserData UserData(InPath, ShapeLibraryProperty, static_cast<const uint8*>(ShapeLibraryCached));
38     Возвращает StoreCacheForUserData(UserData)
40   Если (InPath.Equals(DefaultShapePath, ESearchCase::CaseSensitive))
42     Объявляет — static const FProperty* DefaultShapeProperty = FindPropertyByName(FControlRigShapeDefinition::StaticStruct(), GET_MEMBER_NAME_CHECKED(FControlRigShapeDefinition, ShapeName));
43     Возвращает StoreCacheForUserData({InPath, DefaultShapeProperty, reinterpret_cast<const uint8*>(&ShapeLibrary->DefaultShape.ShapeName)})
45   Если (InPath.Equals(ShapeNamesPath, ESearchCase::CaseSensitive))
47     Объявляет — static const FProperty* ShapeNamesProperty = FindPropertyByName(StaticClass(), GET_MEMBER_NAME_CHECKED(UControlRigShapeLibraryLink, ShapeNames));
48     Возвращает StoreCacheForUserData({InPath, ShapeNamesProperty, reinterpret_cast<const uint8*>(&ShapeNames)})
50   Если (OutErrorMessage && OutErrorMessage->IsEmpty())
52     Записывает в (*OutErrorMessage) значение FString::Printf(PathNotFoundFormat, *InPath)
54   Возвращает nullptr
57 Если (OutErrorMessage && OutErrorMessage->IsEmpty())
59   Записывает в (*OutErrorMessage) значение FString::Printf(ShapeLibraryNullFormat, *InPath)
61 Возвращает nullptr
```

<a id="sym-34945"></a>

## UControlRigShapeLibraryLink::GetUserDataArray

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigAssetUserData.cpp, строка 64 · function

```
const TArray<const UNameSpacedUserData::FUserData * > & UControlRigShapeLibraryLink::GetUserDataArray(const FString & InParentPath,FString * OutErrorMessage) const
```

Границы Ctags · строки 64–93

```
66 Объявляет — const TArray<const FUserData*>& ResultFromSuper = Super::GetUserDataArray(InParentPath);
67 Если (!ResultFromSuper.IsEmpty())
69   Возвращает ResultFromSuper
72 Если (ShapeLibrary)
75   Если (InParentPath.IsEmpty())
77     Объявляет — const FUserData* ShapeLibraryUserData = GetUserData(GET_MEMBER_NAME_STRING_CHECKED(UControlRigShapeLibraryLink, ShapeLibrary), OutErrorMessage);
78     Объявляет — const FUserData* DefaultShapeUserData = GetUserData(DefaultShapePath, OutErrorMessage);
79     Объявляет — const FUserData* ShapeNamesUserData = GetUserData(ShapeNamesPath, OutErrorMessage);
80     Вызывает check(ShapeLibraryUserData)
81     Вызывает check(DefaultShapeUserData)
82     Вызывает check(ShapeNamesUserData)
83     Возвращает StoreCacheForUserDataArray(InParentPath, {ShapeLibraryUserData, DefaultShapeUserData, ShapeNamesUserData})
85   Возвращает EmptyUserDatas
88 Если (OutErrorMessage && OutErrorMessage->IsEmpty())
90   Записывает в (*OutErrorMessage) значение FString::Printf(ShapeLibraryNullFormat, *InParentPath)
92 Возвращает EmptyUserDatas
```

<a id="sym-34946"></a>

## UControlRigShapeLibraryLink::Serialize

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigAssetUserData.cpp, строка 95 · function

```
void UControlRigShapeLibraryLink::Serialize(FArchive & Ar)
```

AST · строки 95–111

```
98 Объявляет — const bool bIsSavingAssetToStorage = Ar.IsSaving() && Ar.IsPersistent() && !Ar.IsCooking();
99 Объявляет — UControlRigShapeLibrary* SavedShapeLibrary = ShapeLibraryCached;
100 Если (bIsSavingAssetToStorage)
102   Записывает в ShapeLibraryCached значение nullptr
105 Вызывает Super::Serialize(Ar)
107 Если (bIsSavingAssetToStorage)
109   Записывает в ShapeLibraryCached значение SavedShapeLibrary
```

<a id="sym-34947"></a>

## UControlRigShapeLibraryLink::PostLoad

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigAssetUserData.cpp, строка 115 · function

```
void UControlRigShapeLibraryLink::PostLoad()
```

AST · строки 115–122

```
117 Вызывает Super::PostLoad()
119 Записывает в ShapeLibraryCached значение ShapeLibrary.Get()
120 Вызывает UpdateShapeLibraryCache()
121 Вызывает SetShapeLibrary(ShapeLibrary)
```

<a id="sym-34948"></a>

## UControlRigShapeLibraryLink::PostEditChangeProperty

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigAssetUserData.cpp, строка 124 · function

```
void UControlRigShapeLibraryLink::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 124–134

```
126 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
128 Объявляет — static const FProperty* ShapeLibraryProperty= FindPropertyByName(GetClass(), GET_MEMBER_NAME_CHECKED(UControlRigShapeLibraryLink, ShapeLibrary));
129 Если (PropertyChangedEvent.Property == ShapeLibraryProperty || PropertyChangedEvent.MemberProperty == ShapeLibraryProperty)
132   Вызывает SetShapeLibrary(ShapeLibrary)
```

<a id="sym-34949"></a>

## UControlRigShapeLibraryLink::UpdateShapeLibraryCache

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigAssetUserData.cpp, строка 138 · function

```
void UControlRigShapeLibraryLink::UpdateShapeLibraryCache() const
```

AST · строки 138–154

```
140 Если (ShapeLibraryCached != ShapeLibrary && !ShapeLibrary.IsNull())
144   Объявляет — const FString PackagePath = ShapeLibrary.GetLongPackageName();
145   Объявляет — const FName PluginMountPoint = FPackageName::GetPackageMountPoint(PackagePath, false);
146   Если (FPackageName::MountPointExists(PluginMountPoint.ToString()))
148     Объявляет — const FString ObjectPath = ShapeLibrary.ToString();
151     Записывает в ShapeLibraryCached значение LoadObject<UControlRigShapeLibrary>(nullptr, *ObjectPath, nullptr, LOAD_Quiet | LOAD_NoWarn)
```

<a id="sym-34950"></a>

## UControlRigBlueprintGeneratedClass::UControlRigBlueprintGeneratedClass

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigBlueprintGeneratedClass.cpp, строка 12 · function

```
UControlRigBlueprintGeneratedClass::UControlRigBlueprintGeneratedClass(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–15

```
13 Инициализирует — : Super(ObjectInitializer)
14 Пустое тело функции.
```

<a id="sym-34951"></a>

## UControlRigBlueprintGeneratedClass::Serialize

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigBlueprintGeneratedClass.cpp, строка 17 · function

```
void UControlRigBlueprintGeneratedClass::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 17–69

```
19 Вызывает UE_RIGVM_ARCHIVETRACE_SCOPE(Ar, FString::Printf(TEXT("UControlRigBlueprintGeneratedClass(%s)"), *GetName()))
21 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
22 Вызывает UE_RIGVM_ARCHIVETRACE_ENTRY(Ar, TEXT("Super::Serialize"))
26 Вызывает UBlueprintGeneratedClass::Serialize(Ar)
28 Вызывает Ar.UsingCustomVersion(FControlRigObjectVersion::GUID)
30 Если (Ar.CustomVer(FControlRigObjectVersion::GUID) < FControlRigObjectVersion::SwitchedToRigVM)
32   Завершает вызов без значения
36 Объявляет — static TAtomic<uint32> NumVMs{ 0 };
37 Объявляет — static constexpr TCHAR Format[] = TEXT("%s_VM_%u");
38 Объявляет — const FString VMDebugName = FString::Printf(Format, *GetName(), uint32(++NumVMs));
39 Объявляет — URigVM* VM = NewObject<URigVM>(GetTransientPackage(), *VMDebugName);
41 Если (UControlRig* CDO = Cast<UControlRig>(GetDefaultObject(true)))
43   Объявляет — const bool bIsSerializingToDisk = URigVM::IsSerializingToDisk(Ar);
44   Если (Ar.IsSaving() && bIsSerializingToDisk && CDO->VM)
46     Вызывает VM->CopyDataForSerialization(CDO->VM)
47     Вызывает VM->CreateLocalizedRegistryIfRequired()
51 Вызывает VM->Serialize(Ar)
52 Вызывает UE_RIGVM_ARCHIVETRACE_ENTRY(Ar, TEXT("VM"))
54 Если (UControlRig* CDO = Cast<UControlRig>(GetDefaultObject(false)))
56   Если (Ar.IsLoading() && CDO->VM)
58     Вызывает CDO->VM->CopyDataForSerialization(VM)
62 Если (Ar.CustomVer(FControlRigObjectVersion::GUID) < FControlRigObjectVersion::StoreFunctionsInGeneratedClass)
64   Завершает вызов без значения
67 Операция — Ar << GraphFunctionStore
68 Вызывает UE_RIGVM_ARCHIVETRACE_ENTRY(Ar, TEXT("GraphFunctionStore"))
```

<a id="sym-34952"></a>

## UControlRigBlueprintGeneratedClass::IsControlRigModule

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigBlueprintGeneratedClass.cpp, строка 71 · function

```
bool UControlRigBlueprintGeneratedClass::IsControlRigModule() const
```

Возвращает результат RigModuleSettings.IsValidModule без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает RigModuleSettings.IsValidModule()
```

<a id="sym-34953"></a>

## UControlRigBlueprintGeneratedClass::GetControlRigAssetReference

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigBlueprintGeneratedClass.cpp, строка 76 · function

```
FControlRigAssetStrongReference UControlRigBlueprintGeneratedClass::GetControlRigAssetReference()
```

AST · строки 76–81

```
78 Объявляет — FControlRigAssetStrongReference AssetReference;
79 Вызывает AssetReference.Set(TSubclassOf<UControlRig>(this))
80 Возвращает AssetReference
```

<a id="sym-34954"></a>

## UControlRigBlueprintGeneratedClass::GetRigVMHostClass

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigBlueprintGeneratedClass.cpp, строка 83 · function

```
UClass * UControlRigBlueprintGeneratedClass::GetRigVMHostClass() const
```

AST · строки 83–90

```
85 Если (UControlRig* CDO = GetCDO())
87   Возвращает CDO->GetClass()
89 Возвращает UControlRig::StaticClass()
```

<a id="sym-34955"></a>

## UControlRigBlueprintGeneratedClass::GetElementKeyRedirector

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigBlueprintGeneratedClass.cpp, строка 92 · function

```
FRigElementKeyRedirector & UControlRigBlueprintGeneratedClass::GetElementKeyRedirector()
```

Границы Ctags · строки 92–100

```
94 Если (UControlRig* CDO = GetCDO())
96   Возвращает CDO->ElementKeyRedirector
98 Объявляет — static FRigElementKeyRedirector EmptyRedirector;
99 Возвращает EmptyRedirector
```

<a id="sym-34956"></a>

## UControlRigBlueprintGeneratedClass::GetShapeLibraries

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigBlueprintGeneratedClass.cpp, строка 102 · function

```
TArray<TSoftObjectPtr<UControlRigShapeLibrary>> & UControlRigBlueprintGeneratedClass::GetShapeLibraries()
```

Границы Ctags · строки 102–110

```
104 Если (UControlRig* CDO = GetCDO())
106   Возвращает CDO->ShapeLibraries
108 Объявляет — static TArray<TSoftObjectPtr<UControlRigShapeLibrary>> Empty;
109 Возвращает Empty
```

<a id="sym-34957"></a>

## UControlRigBlueprintGeneratedClass::GetArrayConnectionMap

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigBlueprintGeneratedClass.cpp, строка 112 · function

```
TMap<FRigElementKey,FRigElementKeyCollection> & UControlRigBlueprintGeneratedClass::GetArrayConnectionMap()
```

Границы Ctags · строки 112–116

```
114 Объявляет — static TMap<FRigElementKey, FRigElementKeyCollection> Empty;
115 Возвращает Empty
```

<a id="sym-34958"></a>

## UControlRigBlueprintGeneratedClass::GetSourceCurveImport

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigBlueprintGeneratedClass.cpp, строка 118 · function

```
TSoftObjectPtr<UObject> & UControlRigBlueprintGeneratedClass::GetSourceCurveImport()
```

Границы Ctags · строки 118–122

```
120 Объявляет — static TSoftObjectPtr<UObject> Empty;
121 Возвращает Empty
```

<a id="sym-34959"></a>

## UControlRigBlueprintGeneratedClass::GetSourceHierarchyImport

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigBlueprintGeneratedClass.cpp, строка 124 · function

```
TSoftObjectPtr<UObject> & UControlRigBlueprintGeneratedClass::GetSourceHierarchyImport()
```

Границы Ctags · строки 124–128

```
126 Объявляет — static TSoftObjectPtr<UObject> Empty;
127 Возвращает Empty
```

<a id="sym-34960"></a>

## UControlRigBlueprintGeneratedClass::GetCDO

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigBlueprintGeneratedClass.cpp, строка 130 · function

```
UControlRig * UControlRigBlueprintGeneratedClass::GetCDO() const
```

AST · строки 130–133

```
132 Возвращает Cast<UControlRig>(GetDefaultObject(false))
```

<a id="sym-34961"></a>

## UControlRigBlueprintGeneratedClass::GetHierarchy

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigBlueprintGeneratedClass.cpp, строка 135 · function

```
URigHierarchy * UControlRigBlueprintGeneratedClass::GetHierarchy()
```

AST · строки 135–142

```
137 Если (UControlRig* CDO = GetCDO())
139   Возвращает CDO->GetHierarchy()
141 Возвращает nullptr
```

<a id="sym-34962"></a>

## UControlRigBlueprintGeneratedClass::SetHierarchy

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigBlueprintGeneratedClass.cpp, строка 144 · function

```
void UControlRigBlueprintGeneratedClass::SetHierarchy(TObjectPtr<URigHierarchy> InHierarchy)
```

AST · строки 144–150

```
146 Если (UControlRig* CDO = GetCDO())
148   Вызывает CDO->SetDynamicHierarchy(InHierarchy)
```

<a id="sym-34963"></a>

## UControlRigBlueprintGeneratedClass::GetModularRigSettings

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigBlueprintGeneratedClass.cpp, строка 152 · function

```
FModularRigSettings & UControlRigBlueprintGeneratedClass::GetModularRigSettings()
```

Границы Ctags · строки 152–162

```
154 Если (UModularRig* ModularRigCDO = Cast<UModularRig>(GetCDO()))
157   Возвращает ModularRigCDO->ModularRigSettings
160 Объявляет — static FModularRigSettings DefaultSettings;
161 Возвращает DefaultSettings
```

<a id="sym-34964"></a>

## UControlRigBlueprintGeneratedClass::GetHierarchySettings

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigBlueprintGeneratedClass.cpp, строка 164 · function

```
FRigHierarchySettings & UControlRigBlueprintGeneratedClass::GetHierarchySettings()
```

Границы Ctags · строки 164–173

```
166 Если (UControlRig* CDO = GetCDO())
168   Возвращает CDO->HierarchySettings
171 Объявляет — static FRigHierarchySettings DefaultSettings;
172 Возвращает DefaultSettings
```

<a id="sym-34965"></a>

## UControlRigBlueprintGeneratedClass::GetInfluences

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigBlueprintGeneratedClass.cpp, строка 175 · function

```
FRigInfluenceMapPerEvent & UControlRigBlueprintGeneratedClass::GetInfluences()
```

Границы Ctags · строки 175–185

```
177 Если (UControlRig* CDO = GetCDO())
180   Возвращает CDO->Influences
183 Объявляет — static FRigInfluenceMapPerEvent DefaultInfluences;
184 Возвращает DefaultInfluences
```

<a id="sym-34966"></a>

## UControlRigBlueprintGeneratedClass::GetModularRigModel

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigBlueprintGeneratedClass.cpp, строка 187 · function

```
FModularRigModel & UControlRigBlueprintGeneratedClass::GetModularRigModel()
```

Границы Ctags · строки 187–198

```
189 Если (UModularRig* ModularRigCDO = Cast<UModularRig>(GetCDO()))
193   Возвращает const_cast<FModularRigModel&>(ModularRigCDO->GetModularRigModel())
196 Объявляет — static FModularRigModel DefaultModel;
197 Возвращает DefaultModel
```

<a id="sym-34967"></a>

## FControlRigComponentMappedElement::GetAnimProxyOnGameThread

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigComponent.cpp, строка 25 · function

```
FControlRigAnimInstanceProxy * FControlRigComponentMappedElement::GetAnimProxyOnGameThread() const
```

AST · строки 25–36

```
27 Если (USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(SceneComponent))
29   Если (UControlRigAnimInstance* AnimInstance = Cast<UControlRigAnimInstance>(SkeletalMeshComponent->GetAnimInstance()))
31     Возвращает AnimInstance->GetControlRigProxyOnGameThread()
35 Возвращает nullptr
```

<a id="sym-34968"></a>

## UControlRigComponent::UControlRigComponent

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigComponent.cpp, строка 62 · function

```
UControlRigComponent::UControlRigComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 62–89

```
63 Инициализирует — : Super(ObjectInitializer)
65 Записывает в PrimaryComponentTick.TickGroup значение TG_PrePhysics
66 Записывает в PrimaryComponentTick.bStartWithTickEnabled значение true
67 Записывает в PrimaryComponentTick.bCanEverTick значение true
68 Записывает в PrimaryComponentTick.bTickEvenWhenPaused значение true
69 Записывает в bTickInEditor значение true
70 Записывает в bAutoActivate значение true
72 Записывает в ControlRig значение nullptr
73 Записывает в bResetTransformBeforeTick значение true
74 Записывает в bResetInitialsBeforeConstruction значение true
75 Записывает в bUpdateRigOnTick значение true
76 Записывает в bUpdateInEditor значение true
77 Записывает в bDrawBones значение true
78 Записывает в bShowDebugDrawing значение false
79 Записывает в bIsInsideInitializeBracket значение false
80 Записывает в bWantsInitializeComponent значение true
82 Записывает в bEnableLazyEvaluation значение false
83 Записывает в LazyEvaluationPositionThreshold значение 0.1f
84 Записывает в LazyEvaluationRotationThreshold значение 0.5f
85 Записывает в LazyEvaluationScaleThreshold значение 0.01f
86 Записывает в bNeedsEvaluation значение true
88 Записывает в bNeedToInitialize значение false
```

<a id="sym-34969"></a>

## UControlRigComponent::PostEditChangeProperty

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigComponent.cpp, строка 92 · function

```
void UControlRigComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 92–105

```
94 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
96 Если (PropertyChangedEvent.MemberProperty && PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UControlRigComponent, ControlRigAssetReference))
98   Записывает в ControlRig значение nullptr
99   Вызывает SetupControlRigIfRequired()
101 Иначе
101   Если (PropertyChangedEvent.MemberProperty && PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UControlRigComponent, MappedElements))
103     Вызывает ValidateMappingData()
```

<a id="sym-34970"></a>

## UControlRigComponent::PostLoad

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigComponent.cpp, строка 107 · function

```
void UControlRigComponent::PostLoad()
```

Передаёт управление Super::PostLoad без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 107–110

```
109 Вызывает Super::PostLoad()
```

<a id="sym-34971"></a>

## UControlRigComponent::BeginDestroy

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigComponent.cpp, строка 113 · function

```
void UControlRigComponent::BeginDestroy()
```

AST · строки 113–119

```
115 Вызывает Super::BeginDestroy()
117 Объявляет — UE::TScopeLock Lock(gPendingSkeletalMeshesLock);
118 Вызывает gPendingSkeletalMeshes.Remove(this)
```

<a id="sym-34972"></a>

## UControlRigComponent::Serialize

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigComponent.cpp, строка 121 · function

```
void UControlRigComponent::Serialize(FArchive & Ar)
```

AST · строки 121–144

```
123 Вызывает Super::Serialize(Ar)
125 Если (Ar.IsLoading())
127   Если (ControlRigClass_DEPRECATED)
129     Вызывает ControlRigAssetReference.Set(ControlRigClass_DEPRECATED)
130     Записывает в ControlRigClass_DEPRECATED значение nullptr
137 Если (Ar.IsObjectReferenceCollector())
139   Если (ControlRig)
141     Вызывает ControlRig->Initialize()
```

<a id="sym-34973"></a>

## UControlRigComponent::OnRegister

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigComponent.cpp, строка 146 · function

```
void UControlRigComponent::OnRegister()
```

AST · строки 146–177

```
148 Вызывает Super::OnRegister()
150 Записывает в ControlRig значение nullptr
153 Объявляет — UE::TScopeLock Lock(gPendingSkeletalMeshesLock);
154 Вызывает gPendingSkeletalMeshes.FindOrAdd(this)
169 Записывает в bNeedToInitialize значение true
171 Если (AActor* Actor = GetOwner())
173   Записывает в Actor->PrimaryActorTick.bStartWithTickEnabled значение true
174   Записывает в Actor->PrimaryActorTick.bCanEverTick значение true
175   Записывает в Actor->PrimaryActorTick.bTickEvenWhenPaused значение true
```

<a id="sym-34974"></a>

## UControlRigComponent::OnUnregister

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigComponent.cpp, строка 179 · function

```
void UControlRigComponent::OnUnregister()
```

AST · строки 179–215

```
181 Вызывает Super::OnUnregister()
183 Объявляет — bool bBeginDestroyed = URigVMHost::IsGarbageOrDestroyed(this);
184 Если (!bBeginDestroyed)
186   Если (AActor* Actor = GetOwner())
188     Записывает в bBeginDestroyed значение URigVMHost::IsGarbageOrDestroyed(Actor) || Actor->IsActorBeingDestroyed()
192 Если (!bBeginDestroyed)
194   Перебор — for (TPair<USkeletalMeshComponent*, FCachedSkeletalMeshComponentSettings>& Pair : CachedSkeletalMeshComponentSettings)
196     Если (Pair.Key)
198       Если (Pair.Key->IsValidLowLevel() && !URigVMHost::IsGarbageOrDestroyed(Pair.Key) && IsValid(Pair.Key) && !Pair.Key->IsUnreachable())
203         Вызывает Pair.Value.Apply(Pair.Key)
208 Иначе
210   Объявляет — UE::TScopeLock Lock(gPendingSkeletalMeshesLock);
211   Вызывает gPendingSkeletalMeshes.Remove(this)
214 Вызывает CachedSkeletalMeshComponentSettings.Reset()
```

<a id="sym-34975"></a>

## UControlRigComponent::TickComponent

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigComponent.cpp, строка 217 · function

```
void UControlRigComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 217–251

```
219 Если (bNeedToInitialize)
221   Вызывает Initialize()
222   Записывает в bNeedToInitialize значение false
225 Если (!bUpdateRigOnTick)
227   Завершает вызов без значения
230 Если (UControlRig* CR = SetupControlRigIfRequired())
232   Объявляет — UE::TScopeLock Lock(gPendingSkeletalMeshesLock);
233   Объявляет — TArray<FSkeletalMeshToMap>* PendingSkeletalMeshes = gPendingSkeletalMeshes.Find(this);
235   Если (PendingSkeletalMeshes != nullptr && PendingSkeletalMeshes->Num() > 0)
237     Перебор — for (const FSkeletalMeshToMap& SkeletalMeshToMap : *PendingSkeletalMeshes)
239       Вызывает AddMappedSkeletalMesh( SkeletalMeshToMap.SkeletalMeshComponent.Get(), SkeletalMeshToMap.Bones, SkeletalMeshToMap.Curves )
246     Вызывает PendingSkeletalMeshes->Reset()
250 Вызывает Update(DeltaTime)
```

<a id="sym-34976"></a>

## UControlRigComponent::CreateSceneProxy

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigComponent.cpp, строка 253 · function

```
FPrimitiveSceneProxy * UControlRigComponent::CreateSceneProxy()
```

AST · строки 253–256

```
255 Возвращает new FControlRigSceneProxy(this)
```

<a id="sym-34977"></a>

## UControlRigComponent::CalcBounds

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigComponent.cpp, строка 258 · function

```
FBoxSphereBounds UControlRigComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 258–304

```
260 Объявляет — FBox BBox(ForceInit);
262 Если (ControlRig)
265   Если (bShowDebugDrawing)
267     Объявляет — const FRigVMDrawInterface& DrawInterface = ControlRig->GetDrawInterface();
269     Цикл — for (int32 InstructionIndex = 0; InstructionIndex < DrawInterface.Num(); InstructionIndex++)
271       Объявляет — const FRigVMDrawInstruction& Instruction = DrawInterface[InstructionIndex];
273       Объявляет — FTransform Transform = Instruction.Transform * GetComponentToWorld();
274       Перебор — for (const FVector& Position : Instruction.Positions)
276         Обновляет BBox операцией += с Transform.TransformPosition(Position)
281   Объявляет — const FTransform Transform = GetComponentToWorld();
284   Если (URigHierarchy* Hierarchy = ControlRig->GetHierarchy())
286     Вызывает Hierarchy->ForEach<FRigTransformElement>([&BBox, Transform, Hierarchy](FRigTransformElement* TransformElement) -> bool { BBox += Transform.TransformPosition(Hierarchy->GetTransform(TransformElement, ERigTransformType::CurrentGlobal).GetLocation()); return true; })
294 Если (BBox.IsValid)
297   Возвращает FBoxSphereBounds(BBox)
299 Иначе
301   Объявляет — const FVector BoxExtent(1.f);
302   Возвращает FBoxSphereBounds(LocalToWorld.GetLocation(), BoxExtent, 1.f)
```

<a id="sym-34978"></a>

## UControlRigComponent::CalcBounds::__anon9f24159a0102

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigComponent.cpp, строка 287 · function

```
bool UControlRigComponent::CalcBounds::__anon9f24159a0102(FRigTransformElement* TransformElement)
```

Лямбда AST · строки 287–290

```
286 Захват лямбды — [&BBox, Transform, Hierarchy]
288 Обновляет BBox операцией += с Transform.TransformPosition(Hierarchy->GetTransform(TransformElement, ERigTransformType::CurrentGlobal).GetLocation())
289 Возвращает true
```

<a id="sym-34979"></a>

## UControlRigComponent::GetControlRig

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigComponent.cpp, строка 307 · function

```
UControlRig * UControlRigComponent::GetControlRig()
```

Возвращает результат SetupControlRigIfRequired без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 307–310

```
309 Возвращает SetupControlRigIfRequired()
```

<a id="sym-34980"></a>

## UControlRigComponent::CanExecute

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigComponent.cpp, строка 312 · function

```
bool UControlRigComponent::CanExecute()
```

AST · строки 312–325

```
314 Если (CVarControlRigDisableExecutionComponent->GetInt() != 0)
316   Возвращает false
319 Если (UControlRig* CR = GetControlRig())
321   Возвращает CR->CanExecute()
324 Возвращает false
```

<a id="sym-34981"></a>

## UControlRigComponent::GetAbsoluteTime

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigComponent.cpp, строка 327 · function

```
float UControlRigComponent::GetAbsoluteTime() const
```

AST · строки 327–334

```
329 Если (ControlRig)
331   Возвращает ControlRig->AbsoluteTime
333 Возвращает 0.f
```

<a id="sym-34982"></a>

## UControlRigComponent::OnPreInitialize_Implementation

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigComponent.cpp, строка 336 · function

```
void UControlRigComponent::OnPreInitialize_Implementation(UControlRigComponent * Component)
```

Передаёт управление OnPreInitializeDelegate.Broadcast с аргументами Component. Сам вызов записан как отдельная инструкция.

AST · строки 336–339

```
338 Вызывает OnPreInitializeDelegate.Broadcast(Component)
```

<a id="sym-34983"></a>

## UControlRigComponent::OnPostInitialize_Implementation

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigComponent.cpp, строка 341 · function

```
void UControlRigComponent::OnPostInitialize_Implementation(UControlRigComponent * Component)
```

AST · строки 341–345

```
343 Вызывает ValidateMappingData()
344 Вызывает OnPostInitializeDelegate.Broadcast(Component)
```

<a id="sym-34984"></a>

## UControlRigComponent::OnPreConstruction_Implementation

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigComponent.cpp, строка 347 · function

```
void UControlRigComponent::OnPreConstruction_Implementation(UControlRigComponent * Component)
```

Передаёт управление OnPreConstructionDelegate.Broadcast с аргументами Component. Сам вызов записан как отдельная инструкция.

AST · строки 347–350

```
349 Вызывает OnPreConstructionDelegate.Broadcast(Component)
```

<a id="sym-34985"></a>

## UControlRigComponent::OnPostConstruction_Implementation

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigComponent.cpp, строка 352 · function

```
void UControlRigComponent::OnPostConstruction_Implementation(UControlRigComponent * Component)
```

Передаёт управление OnPostConstructionDelegate.Broadcast с аргументами Component. Сам вызов записан как отдельная инструкция.

AST · строки 352–355

```
354 Вызывает OnPostConstructionDelegate.Broadcast(Component)
```

<a id="sym-34986"></a>

## UControlRigComponent::OnPreForwardsSolve_Implementation

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigComponent.cpp, строка 357 · function

```
void UControlRigComponent::OnPreForwardsSolve_Implementation(UControlRigComponent * Component)
```

Передаёт управление OnPreForwardsSolveDelegate.Broadcast с аргументами Component. Сам вызов записан как отдельная инструкция.

AST · строки 357–360

```
359 Вызывает OnPreForwardsSolveDelegate.Broadcast(Component)
```

<a id="sym-34987"></a>

## UControlRigComponent::OnPostForwardsSolve_Implementation

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigComponent.cpp, строка 362 · function

```
void UControlRigComponent::OnPostForwardsSolve_Implementation(UControlRigComponent * Component)
```

Передаёт управление OnPostForwardsSolveDelegate.Broadcast с аргументами Component. Сам вызов записан как отдельная инструкция.

AST · строки 362–365

```
364 Вызывает OnPostForwardsSolveDelegate.Broadcast(Component)
```

<a id="sym-34988"></a>

## UControlRigComponent::Initialize

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigComponent.cpp, строка 367 · function

```
void UControlRigComponent::Initialize()
```

AST с фрагментами · строки 367–493

```
369 Если (bIsInsideInitializeBracket)
371   Завершает вызов без значения
374 Объявляет — TGuardValue<bool> InitializeBracket(bIsInsideInitializeBracket, true);
376 Если (!UserDefinedElements.IsEmpty())
378   Записывает в MappedElements значение UserDefinedElements
380 Вызывает ValidateMappingData()
382 Ветка препроцессора — #if WITH_EDITOR
383   Вызывает TickDependencyErrorMessages.Reset()
385   Если (bUpdateInEditor)
387     Объявляет — FEditorScriptExecutionGuard AllowScripts;
388     Вызывает OnPreInitialize(this)
390   Фрагмент с неоднозначным синтаксисом — else
393 Вызывает OnPreInitialize(this)
396 Если (UControlRig* CR = SetupControlRigIfRequired())
398   Если (CR->IsInitializing())
400     Вызывает ReportError(TEXT("Initialize is being called recursively."))
402   Иначе
404     Вызывает CR->DrawInterface.Reset()
405     Вызывает CR->GetHierarchy()->ResetPoseToInitial(ERigElementType::All)
406     Вызывает CR->RequestInit()
415 Объявляет — TMap<TObjectPtr<USceneComponent>, EControlRigComponentMapDirection> MappedComponents;
416 Ветка препроцессора — #if WITH_EDITOR
417   Объявляет — TSet<TObjectPtr<USceneComponent>> MappedComponentsWithErrors;
419 Перебор — for (const FControlRigComponentMappedElement& MappedElement : MappedElements)
421   Если (MappedElement.SceneComponent)
423     Если (EControlRigComponentMapDirection* Direction = MappedComponents.Find(MappedElement.SceneComponent))
425       Если (*Direction != MappedElement.Direction)
428         Ветка препроцессора — #if WITH_EDITOR
429           Вызывает MappedComponentsWithErrors.Add(MappedElement.SceneComponent)
431         Переходит к следующей итерации — continue;
437     Ветка препроцессора — #if WITH_EDITOR
438       Объявляет — FString TickDependencyErrorMessage;
439       Объявляет — FString* TickDependencyErrorMessagePtr = &TickDependencyErrorMessage;
440       Ветка препроцессора — #else
441         Объявляет — static FString* TickDependencyErrorMessagePtr = nullptr;
443     Если (MappedElement.Direction == EControlRigComponentMapDirection::Output)
445       Если (AllowsTickDependency(MappedElement.SceneComponent, this, TickDependencyErrorMessagePtr))
447         Вызывает MappedElement.SceneComponent->AddTickPrerequisiteComponent(this)
450     Иначе
452       Если (AllowsTickDependency(this, MappedElement.SceneComponent, TickDependencyErrorMessagePtr))
454         Вызывает AddTickPrerequisiteComponent(MappedElement.SceneComponent)
458     Ветка препроцессора — #if WITH_EDITOR
459       Если (!TickDependencyErrorMessage.IsEmpty())
462         Если (!MappedElement.ComponentReference.ComponentProperty.IsNone() || MappedElement.ComponentReference.OtherActor.IsValid())
464           Если (!TickDependencyErrorMessages.Contains(TickDependencyErrorMessage))
466             Вызывает UE_LOGF(LogControlRig, Warning, "%ls", *TickDependencyErrorMessage)
467             Вызывает TickDependencyErrorMessages.Add(TickDependencyErrorMessage)
473     Записывает в MappedComponents.Add(MappedElement.SceneComponent) значение MappedElement.Direction
477     Если (USkeletalMeshComponent* Component = Cast<USkeletalMeshComponent>(MappedElement.SceneComponent))
479       Вызывает Component->SetUpdateAnimationInEditor(bUpdateInEditor)
484 Ветка препроцессора — #if WITH_EDITOR
485   Перебор — for (const TObjectPtr<USceneComponent>& ErrorComponent : MappedComponentsWithErrors)
487     Объявляет — FString Message = FString::Printf( TEXT("Elements from the same component (%s) should not be mapped to both input and output," " because it creates ambiguity when inferring tick order."), *ErrorComponent.GetName());
490     Вызывает UE_LOGF(LogControlRig, Warning, "%ls: %ls", *GetPathName(), *Message)
```

<a id="sym-34989"></a>

## UControlRigComponent::Update

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigComponent.cpp, строка 495 · function

```
void UControlRigComponent::Update(float DeltaTime)
```

AST · строки 495–592

```
497 Если (UControlRig* CR = SetupControlRigIfRequired())
499   Если (!CanExecute())
501     Завершает вызов без значения
504   Если (CR->IsExecuting() || CR->IsInitializing())
506     Вызывает ReportError(TEXT("Update is being called recursively."))
508   Иначе
510     Вызывает CR->SetDeltaTime(DeltaTime)
511     Записывает в CR->bResetInitialTransformsBeforeConstruction значение bResetInitialsBeforeConstruction
516     Если (bResetTransformBeforeTick)
518       Вызывает CR->GetHierarchy()->ResetPoseToInitial(ERigElementType::Bone)
521     Ветка препроцессора — #if WITH_EDITOR
523       Если (URigHierarchy* Hierarchy = CR->GetHierarchy())
525         Если (Hierarchy->IsTracingChanges())
527           Вызывает Hierarchy->ResetTransformStack()
532     Вызывает TransferInputs()
534     Если (bNeedsEvaluation)
536       Ветка препроцессора — #if WITH_EDITOR
537         Если (URigHierarchy* Hierarchy = CR->GetHierarchy())
539           Если (Hierarchy->IsTracingChanges())
541             Вызывает Hierarchy->StorePoseForTrace(TEXT("UControlRigComponent::BeforeEvaluate"))
547       Если (CR->IsAdditive() && DeltaTime > 0)
549         Вызывает CR->ClearPoseBeforeBackwardsSolve()
555       Вызывает TempAttributeContainer.Empty()
556       Объявляет — UControlRig::FAnimAttributeContainerPtrScope AttributeScope(CR, TempAttributeContainer);
558       Вызывает CR->Evaluate_AnyThread()
561       Ветка препроцессора — #if WITH_EDITOR
562         Если (URigHierarchy* Hierarchy = CR->GetHierarchy())
564           Если (Hierarchy->IsTracingChanges())
566             Вызывает Hierarchy->StorePoseForTrace(TEXT("UControlRigComponent::AfterEvaluate"))
573   Если (bShowDebugDrawing)
575     Если (CR->DrawInterface.Instructions.Num() > 0)
577       Вызывает MarkRenderStateDirty()
581   Ветка препроцессора — #if WITH_EDITOR
583     Если (URigHierarchy* Hierarchy = CR->GetHierarchy())
585       Если (Hierarchy->IsTracingChanges())
587         Вызывает Hierarchy->DumpTransformStackToFile()
```

<a id="sym-34990"></a>

## UControlRigComponent::GetElementNames

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigComponent.cpp, строка 594 · function

```
TArray<FName> UControlRigComponent::GetElementNames(ERigElementType ElementType)
```

AST · строки 594–610

```
596 Объявляет — TArray<FName> Names;
598 Если (UControlRig* CR = SetupControlRigIfRequired())
600   Перебор — for (FRigBaseElement* Element : *CR->GetHierarchy())
602     Если (Element->IsTypeOf(ElementType))
604       Вызывает Names.Add(Element->GetFName())
609 Возвращает Names
```

<a id="sym-34991"></a>

## UControlRigComponent::DoesElementExist

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigComponent.cpp, строка 612 · function

```
bool UControlRigComponent::DoesElementExist(FName Name,ERigElementType ElementType)
```

AST · строки 612–619

```
614 Если (UControlRig* CR = SetupControlRigIfRequired())
616   Возвращает CR->GetHierarchy()->GetIndex(FRigElementKey(Name, ElementType)) != INDEX_NONE
618 Возвращает false
```

<a id="sym-34992"></a>

## UControlRigComponent::ClearMappedElements

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigComponent.cpp, строка 621 · function

```
void UControlRigComponent::ClearMappedElements()
```

AST · строки 621–632

```
623 Если (!EnsureCalledOutsideOfBracket(TEXT("ClearMappedElements")))
625   Завершает вызов без значения
628 Вызывает MappedElements.Reset()
629 Записывает в MappedElements значение UserDefinedElements
630 Вызывает ValidateMappingData()
631 Вызывает Initialize()
```

<a id="sym-34993"></a>

## UControlRigComponent::SetMappedElements

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigComponent.cpp, строка 634 · function

```
void UControlRigComponent::SetMappedElements(TArray<FControlRigComponentMappedElement> NewMappedElements)
```

AST · строки 634–644

```
636 Если (!EnsureCalledOutsideOfBracket(TEXT("SetMappedElements")))
638   Завершает вызов без значения
641 Записывает в MappedElements значение NewMappedElements
642 Вызывает ValidateMappingData()
643 Вызывает Initialize()
```

<a id="sym-34994"></a>

## UControlRigComponent::AddMappedElements

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigComponent.cpp, строка 646 · function

```
void UControlRigComponent::AddMappedElements(TArray<FControlRigComponentMappedElement> NewMappedElements)
```

AST · строки 646–656

```
648 Если (!EnsureCalledOutsideOfBracket(TEXT("AddMappedElements")))
650   Завершает вызов без значения
653 Вызывает MappedElements.Append(NewMappedElements)
654 Вызывает ValidateMappingData()
655 Вызывает Initialize()
```

<a id="sym-34995"></a>

## UControlRigComponent::AddMappedComponents

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigComponent.cpp, строка 658 · function

```
void UControlRigComponent::AddMappedComponents(TArray<FControlRigComponentMappedComponent> Components)
```

AST · строки 658–689

```
660 Если (!EnsureCalledOutsideOfBracket(TEXT("AddMappedComponents")))
662   Завершает вызов без значения
665 Объявляет — TArray<FControlRigComponentMappedElement> ElementsToMap;
667 Перебор — for (const FControlRigComponentMappedComponent& ComponentToMap : Components)
669   Если (ComponentToMap.Component == nullptr || ComponentToMap.ElementName.IsNone())
672     Переходит к следующей итерации — continue;
675   Объявляет — USceneComponent* Component = ComponentToMap.Component;
677   Объявляет — FControlRigComponentMappedElement ElementToMap;
678   Записывает в ElementToMap.ComponentReference.OtherActor значение Component->GetOwner() != GetOwner() ? Component->GetOwner() : nullptr
679   Записывает в ElementToMap.ComponentReference.ComponentProperty значение GetComponentNameWithinActor(Component)
681   Записывает в ElementToMap.ElementName значение ComponentToMap.ElementName
682   Записывает в ElementToMap.ElementType значение ComponentToMap.ElementType
683   Записывает в ElementToMap.Direction значение ComponentToMap.Direction
685   Вызывает ElementsToMap.Add(ElementToMap)
688 Вызывает AddMappedElements(ElementsToMap)
```

<a id="sym-34996"></a>

## UControlRigComponent::AddMappedSkeletalMesh

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigComponent.cpp, строка 691 · function

```
void UControlRigComponent::AddMappedSkeletalMesh(USkeletalMeshComponent * SkeletalMeshComponent,TArray<FControlRigComponentMappedBone> Bones,TArray<FControlRigComponentMappedCurve> Curves,const EControlRigComponentMapDirection InDirection)
```

AST · строки 691–809

```
694 Если (SkeletalMeshComponent == nullptr)
696   Завершает вызов без значения
699 Если (!EnsureCalledOutsideOfBracket(TEXT("AddMappedSkeletalMesh")))
701   Завершает вызов без значения
704 Объявляет — UControlRig* CR = SetupControlRigIfRequired();
705 Если (CR == nullptr)
708   Объявляет — FSkeletalMeshToMap PendingMesh;
709   Записывает в PendingMesh.SkeletalMeshComponent значение SkeletalMeshComponent
710   Записывает в PendingMesh.Bones значение Bones
711   Записывает в PendingMesh.Curves значение Curves
713   Объявляет — UE::TScopeLock Lock(gPendingSkeletalMeshesLock);
714   Объявляет — TArray<FSkeletalMeshToMap>& PendingSkeletalMeshes = gPendingSkeletalMeshes.FindOrAdd(this);
715   Вызывает PendingSkeletalMeshes.Add(PendingMesh)
716   Завершает вызов без значения
719 Объявляет — TArray<FControlRigComponentMappedElement> ElementsToMap;
720 Объявляет — TArray<FControlRigComponentMappedBone> BonesToMap = Bones;
721 Если (BonesToMap.Num() == 0)
723   Если (const USkeletalMesh* SkeletalMesh = SkeletalMeshComponent->GetSkeletalMeshAsset())
725     Если (const USkeleton* Skeleton = SkeletalMesh->GetSkeleton())
727       Вызывает CR->GetHierarchy()->ForEach<FRigBoneElement>([SkeletalMeshComponent, &BonesToMap](FRigBoneElement* BoneElement) -> bool { if (SkeletalMeshComponent->GetBoneIndex(BoneElement->GetFName()) != INDEX_NONE) { FControlRigComponentMappedBone BoneToMap; BoneToMap.Source = BoneElement->GetFName(); BoneToMap.Target = BoneElement->GetFName(); BonesToMap.Add(BoneToMap); } return true; })
739     Иначе
741       Вызывает ReportError(FString::Printf(TEXT("%s does not have a Skeleton set."), *SkeletalMesh->GetPathName()))
746 Объявляет — TArray<FControlRigComponentMappedCurve> CurvesToMap = Curves;
747 Если (CurvesToMap.Num() == 0)
749   Если (USkeletalMesh* SkeletalMesh = SkeletalMeshComponent->GetSkeletalMeshAsset())
751     Если (USkeleton* Skeleton = SkeletalMesh->GetSkeleton())
753       Вызывает CR->GetHierarchy()->ForEach<FRigCurveElement>([Skeleton, &CurvesToMap](FRigCurveElement* CurveElement) -> bool { FControlRigComponentMappedCurve CurveToMap; CurveToMap.Source = CurveElement->GetFName(); CurveToMap.Target = CurveElement->GetFName(); CurvesToMap.Add(CurveToMap); return true; })
762     Иначе
764       Вызывает ReportError(FString::Printf(TEXT("%s does not have a Skeleton set."), *SkeletalMesh->GetPathName()))
769 Перебор — for (const FControlRigComponentMappedBone& BoneToMap : BonesToMap)
771   Если (BoneToMap.Source.IsNone() || BoneToMap.Target.IsNone())
774     Переходит к следующей итерации — continue;
777   Объявляет — FControlRigComponentMappedElement ElementToMap;
778   Записывает в ElementToMap.ComponentReference.OtherActor значение SkeletalMeshComponent->GetOwner() != GetOwner() ? SkeletalMeshComponent->GetOwner() : nullptr
779   Записывает в ElementToMap.ComponentReference.ComponentProperty значение GetComponentNameWithinActor(SkeletalMeshComponent)
781   Записывает в ElementToMap.ElementName значение BoneToMap.Source
782   Записывает в ElementToMap.ElementType значение ERigElementType::Bone
783   Записывает в ElementToMap.TransformName значение BoneToMap.Target
784   Записывает в ElementToMap.Direction значение InDirection
786   Вызывает ElementsToMap.Add(ElementToMap)
789 Перебор — for (const FControlRigComponentMappedCurve& CurveToMap : CurvesToMap)
791   Если (CurveToMap.Source.IsNone() || CurveToMap.Target.IsNone())
794     Переходит к следующей итерации — continue;
797   Объявляет — FControlRigComponentMappedElement ElementToMap;
798   Записывает в ElementToMap.ComponentReference.OtherActor значение SkeletalMeshComponent->GetOwner() != GetOwner() ? SkeletalMeshComponent->GetOwner() : nullptr
799   Записывает в ElementToMap.ComponentReference.ComponentProperty значение GetComponentNameWithinActor(SkeletalMeshComponent)
801   Записывает в ElementToMap.ElementName значение CurveToMap.Source
802   Записывает в ElementToMap.ElementType значение ERigElementType::Curve
803   Записывает в ElementToMap.TransformName значение CurveToMap.Target
805   Вызывает ElementsToMap.Add(ElementToMap)
808 Вызывает AddMappedElements(ElementsToMap)
```

<a id="sym-34997"></a>

## UControlRigComponent::AddMappedSkeletalMesh::__anon9f24159a0202

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigComponent.cpp, строка 728 · function

```
bool UControlRigComponent::AddMappedSkeletalMesh::__anon9f24159a0202(FRigBoneElement* BoneElement)
```

Лямбда AST · строки 728–737

```
727 Захват лямбды — [SkeletalMeshComponent, &BonesToMap]
729 Если (SkeletalMeshComponent->GetBoneIndex(BoneElement->GetFName()) != INDEX_NONE)
731   Объявляет — FControlRigComponentMappedBone BoneToMap;
732   Записывает в BoneToMap.Source значение BoneElement->GetFName()
733   Записывает в BoneToMap.Target значение BoneElement->GetFName()
734   Вызывает BonesToMap.Add(BoneToMap)
736 Возвращает true
```

<a id="sym-34998"></a>

## UControlRigComponent::AddMappedSkeletalMesh::__anon9f24159a0302

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigComponent.cpp, строка 754 · function

```
bool UControlRigComponent::AddMappedSkeletalMesh::__anon9f24159a0302(FRigCurveElement* CurveElement)
```

Лямбда AST · строки 754–760

```
753 Захват лямбды — [Skeleton, &CurvesToMap]
755 Объявляет — FControlRigComponentMappedCurve CurveToMap;
756 Записывает в CurveToMap.Source значение CurveElement->GetFName()
757 Записывает в CurveToMap.Target значение CurveElement->GetFName()
758 Вызывает CurvesToMap.Add(CurveToMap)
759 Возвращает true
```

<a id="sym-34999"></a>

## UControlRigComponent::AddMappedCompleteSkeletalMesh

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigComponent.cpp, строка 811 · function

```
void UControlRigComponent::AddMappedCompleteSkeletalMesh(USkeletalMeshComponent * SkeletalMeshComponent,const EControlRigComponentMapDirection InDirection)
```

AST · строки 811–814

```
813 Вызывает AddMappedSkeletalMesh(SkeletalMeshComponent, TArray<FControlRigComponentMappedBone>(), TArray<FControlRigComponentMappedCurve>(), InDirection)
```

<a id="sym-35000"></a>

## UControlRigComponent::SetBoneInitialTransformsFromSkeletalMesh

Plugins/Animation/ControlRig/Source/ControlRig/Private/ControlRigComponent.cpp, строка 816 · function

```
void UControlRigComponent::SetBoneInitialTransformsFromSkeletalMesh(USkeletalMesh * InSkeletalMesh)
```

AST · строки 816–826

```
818 Если (InSkeletalMesh)
820   Если (UControlRig* CR = SetupControlRigIfRequired())
822     Вызывает CR->SetBoneInitialTransformsFromSkeletalMesh(InSkeletalMesh)
823     Записывает в bResetInitialsBeforeConstruction значение false
```

