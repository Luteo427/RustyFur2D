# Записи 1454001–1455000

[По модулям](README.md) · [Предыдущий том](symbols-1454.md) · [Следующий том](symbols-1456.md)

<a id="sym-1454001"></a>

## ULandscapeSplinesComponent::GetSplineOwner

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 533 · function

```
ILandscapeSplineInterface * ULandscapeSplinesComponent::GetSplineOwner()
```

AST · строки 533–536

```
535 Возвращает Cast<ILandscapeSplineInterface>(GetOwner())
```

<a id="sym-1454002"></a>

## ULandscapeSplinesComponent::CheckSplinesValid

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 538 · function

```
void ULandscapeSplinesComponent::CheckSplinesValid()
```

AST · строки 538–578

```
542 Вызывает ensureMsgf(!ControlPoints.Remove(nullptr), TEXT("Error found and resolved in ULandscapeSplinesComponent in %s, actor: %s"), *GetPathName(), GetOwner() ? *GetOwner()->GetActorNameOrLabel() : TEXT("null"))
543 Вызывает ensureMsgf(!Segments.Remove(nullptr), TEXT("Error found and resolved in ULandscapeSplinesComponent in %s, actor: %s"), *GetPathName(), GetOwner() ? *GetOwner()->GetActorNameOrLabel() : TEXT("null"))
548 Перебор — for (ULandscapeSplineControlPoint* ControlPoint : ControlPoints)
550   Вызывает ensureMsgf(ControlPoint->GetOuterULandscapeSplinesComponent() == this, TEXT("Error in ULandscapeSplinesComponent in %s, actor: %s"), *GetPathName(), GetOwner() ? *GetOwner()->GetActorNameOrLabel() : TEXT("null"))
552   Цикл — for (auto ConnectionIt = ControlPoint->ConnectedSegments.CreateIterator(); ConnectionIt; ++ConnectionIt)
556     Если (ConnectionIt->Segment != nullptr)
558       Вызывает ensureMsgf(ConnectionIt->Segment->GetOuterULandscapeSplinesComponent() == this, TEXT("Error in ULandscapeSplinesComponent in %s, actor: %s"), *GetPathName(), GetOwner() ? *GetOwner()->GetActorNameOrLabel() : TEXT("null"))
560     Иначе
562       Вызывает ConnectionIt.RemoveCurrent()
567 Перебор — for (ULandscapeSplineSegment* Segment : Segments)
569   Вызывает ensureMsgf(Segment->GetOuterULandscapeSplinesComponent() == this, TEXT("Error in ULandscapeSplinesComponent in %s, actor: %s"), *GetPathName(), GetOwner() ? *GetOwner()->GetActorNameOrLabel() : TEXT("null"))
570   Перебор — for (const FLandscapeSplineSegmentConnection& Connection : Segment->Connections)
572     Если (Connection.ControlPoint)
574       Вызывает ensureMsgf(Connection.ControlPoint->GetOuterULandscapeSplinesComponent() == this, TEXT("Error in ULandscapeSplinesComponent in %s, actor: %s"), *GetPathName(), GetOwner() ? *GetOwner()->GetActorNameOrLabel() : TEXT("null"))
```

<a id="sym-1454003"></a>

## ULandscapeSplinesComponent::OnRegister

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 580 · function

```
void ULandscapeSplinesComponent::OnRegister()
```

AST · строки 580–585

```
582 Вызывает CheckSplinesValid()
584 Вызывает Super::OnRegister()
```

<a id="sym-1454004"></a>

## ULandscapeSplinesComponent::CreateSceneProxy

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 588 · function

```
FPrimitiveSceneProxy * ULandscapeSplinesComponent::CreateSceneProxy()
```

AST · строки 588–593

```
590 Вызывает CheckSplinesValid()
592 Возвращает new FLandscapeSplinesSceneProxy(this)
```

<a id="sym-1454005"></a>

## ULandscapeSplinesComponent::CalcBounds

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 596 · function

```
FBoxSphereBounds ULandscapeSplinesComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 596–637

```
598 Объявляет — FBox NewBoundsCalc(ForceInit);
600 Перебор — for (ULandscapeSplineControlPoint* ControlPoint : ControlPoints)
603   Если (ControlPoint)
605     Обновляет NewBoundsCalc операцией += с ControlPoint->GetBounds()
609 Перебор — for (ULandscapeSplineSegment* Segment : Segments)
611   Если (Segment)
613     Обновляет NewBoundsCalc операцией += с Segment->GetBounds()
617 Объявляет — FBoxSphereBounds NewBounds;
618 Если (NewBoundsCalc.IsValid)
620   Записывает в NewBoundsCalc значение NewBoundsCalc.TransformBy(LocalToWorld)
621   Записывает в NewBounds значение FBoxSphereBounds(NewBoundsCalc)
623 Иначе
627   Если (GetAttachParent())
629     Записывает в NewBounds значение FBoxSphereBounds(GetAttachParent()->Bounds.Origin, FVector::ZeroVector, 0.0f)
631   Иначе
633     Записывает в NewBounds значение FBoxSphereBounds(LocalToWorld.GetTranslation(), FVector::ZeroVector, 0.0f)
636 Возвращает NewBounds
```

<a id="sym-1454006"></a>

## ULandscapeSplinesComponent::ModifySplines

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 639 · function

```
bool ULandscapeSplinesComponent::ModifySplines(bool bAlwaysMarkDirty)
```

AST · строки 639–653

```
641 Объявляет — bool bSavedToTransactionBuffer = Modify(bAlwaysMarkDirty);
643 Перебор — for (ULandscapeSplineControlPoint* ControlPoint : ControlPoints)
645   Записывает в bSavedToTransactionBuffer значение ControlPoint->Modify(bAlwaysMarkDirty) || bSavedToTransactionBuffer
647 Перебор — for (ULandscapeSplineSegment* Segment : Segments)
649   Записывает в bSavedToTransactionBuffer значение Segment->Modify(bAlwaysMarkDirty) || bSavedToTransactionBuffer
652 Возвращает bSavedToTransactionBuffer
```

<a id="sym-1454007"></a>

## operator <<

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 657 · function

```
FArchive & operator <<(FArchive & Ar,FForeignSplineSegmentData & Value)
```

Границы Ctags · строки 657–664

```
659 Если (!Ar.IsFilterEditorOnly())
661   Операция — Ar << Value.ModificationKey << Value.MeshComponents
663 Возвращает Ar
```

<a id="sym-1454008"></a>

## operator <<

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 666 · function

```
FArchive & operator <<(FArchive & Ar,FForeignWorldSplineData & Value)
```

Границы Ctags · строки 666–674

```
668 Если (!Ar.IsFilterEditorOnly())
671   Операция — Ar << Value.ForeignSplineSegmentDataMap_DEPRECATED
673 Возвращает Ar
```

<a id="sym-1454009"></a>

## ULandscapeSplinesComponent::Serialize

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 677 · function

```
void ULandscapeSplinesComponent::Serialize(FArchive & Ar)
```

AST · строки 677–744

```
679 Ветка препроцессора — #if WITH_EDITORONLY_DATA
681   Если (Ar.IsCooking())
683     Вызывает CookedForeignMeshComponents.Reset()
685     Перебор — for (const auto& ForeignWorldSplineDataPair : ForeignWorldSplineDataMap)
687       Объявляет — const auto& ForeignWorldSplineData = ForeignWorldSplineDataPair.Value;
689       Перебор — for (const auto& ForeignControlPointData : ForeignWorldSplineData.ForeignControlPointData)
691         Вызывает CookedForeignMeshComponents.Add(ForeignControlPointData.MeshComponent)
694       Перебор — for (const auto& ForeignSplineSegmentData : ForeignWorldSplineData.ForeignSplineSegmentData)
696         Вызывает CookedForeignMeshComponents.Append(ForeignSplineSegmentData.MeshComponents)
702 Вызывает Super::Serialize(Ar)
704 Ветка препроцессора — #if WITH_EDITORONLY_DATA
705   Если (Ar.UEVer() >= VER_UE4_LANDSCAPE_SPLINE_CROSS_LEVEL_MESHES && !Ar.IsFilterEditorOnly())
708     Вызывает Ar.UsingCustomVersion(FLandscapeCustomVersion::GUID)
710     Если (Ar.CustomVer(FLandscapeCustomVersion::GUID) < FLandscapeCustomVersion::NewSplineCrossLevelMeshSerialization)
712       Операция — Ar << ForeignWorldSplineDataMap
715     Если (Ar.IsLoading() && Ar.CustomVer(FLandscapeCustomVersion::GUID) < FLandscapeCustomVersion::SplineForeignDataLazyObjectPtrFix)
717       Перебор — for (auto& SplineData : ForeignWorldSplineDataMap)
719         Перебор — for (auto& ControlPoint : SplineData.Value.ForeignControlPointDataMap_DEPRECATED)
721           Записывает в ControlPoint.Value.Identifier значение ControlPoint.Key
722           Вызывает SplineData.Value.ForeignControlPointData.Add(ControlPoint.Value)
725         Вызывает SplineData.Value.ForeignControlPointDataMap_DEPRECATED.Empty()
727         Перебор — for (auto& SegmentData : SplineData.Value.ForeignSplineSegmentDataMap_DEPRECATED)
729           Записывает в SegmentData.Value.Identifier значение SegmentData.Key
730           Вызывает SplineData.Value.ForeignSplineSegmentData.Add(SegmentData.Value)
733         Вызывает SplineData.Value.ForeignSplineSegmentDataMap_DEPRECATED.Empty()
738   Если (!Ar.IsPersistent())
740     Операция — Ar << MeshComponentLocalOwnersMap
741     Операция — Ar << MeshComponentForeignOwnersMap
```

<a id="sym-1454010"></a>

## ULandscapeSplinesComponent::AutoFixMeshComponentErrors

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 747 · function

```
void ULandscapeSplinesComponent::AutoFixMeshComponentErrors(UWorld * OtherWorld)
```

AST · строки 747–787

```
749 Объявляет — UWorld* ThisOuterWorld = GetTypedOuter<UWorld>();
751 Объявляет — TSoftObjectPtr<UWorld> OtherWorldSoftPtr = OtherWorld;
752 Объявляет — ULandscapeSplinesComponent* StreamingSplinesComponent = GetStreamingSplinesComponentForLevel(OtherWorld->PersistentLevel);
753 Объявляет — auto* ForeignWorldSplineData = StreamingSplinesComponent ? StreamingSplinesComponent->ForeignWorldSplineDataMap.Find(ThisOuterWorld) : nullptr;
756 Перебор — for (ULandscapeSplineControlPoint* ControlPoint : ControlPoints)
758   Если (ControlPoint->GetForeignWorld() == OtherWorld)
760     Объявляет — auto* ForeignControlPointData = ForeignWorldSplineData ? ForeignWorldSplineData->FindControlPoint(ControlPoint) : nullptr;
761     Если (!ForeignControlPointData || ForeignControlPointData->ModificationKey != ControlPoint->GetModificationKey())
764       Вызывает ControlPoint->UpdateSplinePoints(true, false)
770 Перебор — for (ULandscapeSplineSegment* Segment : Segments)
772   Если (Segment->GetForeignWorlds().Contains(OtherWorld))
774     Объявляет — auto* ForeignSplineSegmentData = ForeignWorldSplineData ? ForeignWorldSplineData->FindSegmentData(Segment) : nullptr;
775     Если (!ForeignSplineSegmentData || ForeignSplineSegmentData->ModificationKey != Segment->GetModificationKey())
777       Вызывает Segment->UpdateSplinePoints(true)
782 Если (StreamingSplinesComponent)
784   Вызывает StreamingSplinesComponent->DestroyOrphanedForeignSplineMeshComponents(ThisOuterWorld)
785   Вызывает StreamingSplinesComponent->DestroyOrphanedForeignControlPointMeshComponents(ThisOuterWorld)
```

<a id="sym-1454011"></a>

## ULandscapeSplinesComponent::IsUsingEditorMesh

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 789 · function

```
bool ULandscapeSplinesComponent::IsUsingEditorMesh(const USplineMeshComponent * SplineMeshComponent) const
```

AST · строки 789–792

```
791 Возвращает SplineMeshComponent->GetStaticMesh() == SplineEditorMesh && SplineMeshComponent->bHiddenInGame
```

<a id="sym-1454012"></a>

## ULandscapeSplinesComponent::ForEachControlPoint

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 794 · function

```
void ULandscapeSplinesComponent::ForEachControlPoint(TFunctionRef<void (ULandscapeSplineControlPoint *)> Func)
```

AST · строки 794–802

```
797 Объявляет — TArray<ULandscapeSplineControlPoint*> CopyControlPoints(ControlPoints);
798 Перебор — for (ULandscapeSplineControlPoint* ControlPoint : CopyControlPoints)
800   Вызывает Func(ControlPoint)
```

<a id="sym-1454013"></a>

## ULandscapeSplinesComponent::CopyToSplineComponent

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 804 · function

```
void ULandscapeSplinesComponent::CopyToSplineComponent(USplineComponent * SplineComponent)
```

AST · строки 804–955

```
806 Если (SplineComponent == nullptr)
808   Завершает вызов без значения
811 Если (Segments.IsEmpty())
813   Завершает вызов без значения
816 Вызывает SplineComponent->ClearSplinePoints(false)
819 Объявляет — int32 CurrentPointIndex = 0;
823 Объявляет — const int32 MAX_ITERATIONS = LandscapeSplineToSplineComponentMaxIterations;
824 Объявляет — int32 NumIterations = 0;
827 Объявляет — TSet<ULandscapeSplineSegment*> VisitedSegments;
832 Объявляет — ULandscapeSplineControlPoint* LastControlPoint = nullptr;
835 Объявляет — FVector ArriveTangent(0,0,0);
837 Объявляет — ULandscapeSplineSegment* FirstSegment = Segments[0];
838 Объявляет — ULandscapeSplineSegment* CurrentSegment = FirstSegment;
839 Тело цикла — do
841   Если (!ensure(NumIterations < MAX_ITERATIONS))
843     Вызывает UE_LOGF(LogLandscape, Error, "%ls Reached Max Iterations. Exiting.", ANSI_TO_TCHAR(__FUNCTION__))
844     Выходит из ближайшего цикла или switch — break;
847   Если (!ensure(CurrentSegment != nullptr))
849     Вызывает UE_LOGF(LogLandscape, Error, "%ls Current Segment is nullptr. Exiting.", ANSI_TO_TCHAR(__FUNCTION__))
850     Выходит из ближайшего цикла или switch — break;
853   Если (!ensure(!VisitedSegments.Contains(CurrentSegment)))
855     Вызывает UE_LOGF(LogLandscape, Error, "%ls Current Segment was already visited. Exiting.", ANSI_TO_TCHAR(__FUNCTION__))
856     Выходит из ближайшего цикла или switch — break;
859   Вызывает VisitedSegments.Add(CurrentSegment)
864   Объявляет — const bool bReverseTraversal = CurrentSegment->Connections[1].ControlPoint == LastControlPoint;
865   Объявляет — const FLandscapeSplineSegmentConnection& CurrentConnection = bReverseTraversal ? CurrentSegment->Connections[1] : CurrentSegment->Connections[0];
866   Объявляет — const FLandscapeSplineSegmentConnection& NextConnection = bReverseTraversal ? CurrentSegment->Connections[0] : CurrentSegment->Connections[1];
868   Объявляет — TArray<USplineMeshComponent*> SegmentSplineMeshComponents = CurrentSegment->GetLocalMeshComponents();
872   Объявляет — bool bReverseSplineMeshes = false;
873   Объявляет — const FVector ControlPointWorldLocation = GetComponentTransform().TransformPosition(CurrentConnection.ControlPoint->Location);
874   Если (const USplineMeshComponent* FirstSplineMesh = SegmentSplineMeshComponents[bReverseTraversal ? SegmentSplineMeshComponents.Num() - 1 : 0])
876     Объявляет — const float StartDistanceSqr = FVector::DistSquared(FirstSplineMesh->GetStartPosition() + FirstSplineMesh->GetComponentLocation(), ControlPointWorldLocation);
877     Объявляет — const float EndDistanceSqr = FVector::DistSquared(FirstSplineMesh->GetEndPosition() + FirstSplineMesh->GetComponentLocation(), ControlPointWorldLocation);
878     Записывает в bReverseSplineMeshes значение EndDistanceSqr < StartDistanceSqr
882   Цикл — for (int32 Index = 0; Index < SegmentSplineMeshComponents.Num(); ++Index)
884     Объявляет — const int32 ActualIndex = bReverseTraversal ? SegmentSplineMeshComponents.Num() - (1 + Index) : Index;
886     Объявляет — USplineMeshComponent* SplineMesh = SegmentSplineMeshComponents[ActualIndex];
887     Если (SplineMesh == nullptr)
889       Переходит к следующей итерации — continue;
892     Объявляет — FVector Position = bReverseSplineMeshes ? SplineMesh->GetEndPosition() : SplineMesh->GetStartPosition();
893     Обновляет Position операцией += с SplineMesh->GetComponentLocation()
895     Объявляет — FVector LeaveTangent = bReverseSplineMeshes ? -SplineMesh->GetEndTangent() : SplineMesh->GetStartTangent();
898     Вызывает SplineComponent->AddSplinePoint(Position, ESplineCoordinateSpace::World, false)
899     Вызывает SplineComponent->SetTangentsAtSplinePoint(CurrentPointIndex, ArriveTangent, LeaveTangent, ESplineCoordinateSpace::World, false)
901     Записывает в ArriveTangent значение bReverseSplineMeshes ? SplineMesh->GetStartPosition() : SplineMesh->GetEndTangent()
903     Операция — ++CurrentPointIndex
907   Объявляет — bool bFoundNextSegment = false;
908   Объявляет — bool bLoopingSpline = false;
909   Если (NextConnection.ControlPoint)
911     Перебор — for (FLandscapeSplineConnection& ControlPointConnection : NextConnection.ControlPoint->ConnectedSegments)
913       Если (ControlPointConnection.Segment == nullptr || VisitedSegments.Contains(ControlPointConnection.Segment))
916         Если (ControlPointConnection.Segment == FirstSegment)
918           Записывает в bLoopingSpline значение true
921         Переходит к следующей итерации — continue;
924       Записывает в CurrentSegment значение ControlPointConnection.Segment
925       Записывает в LastControlPoint значение NextConnection.ControlPoint
926       Записывает в bFoundNextSegment значение true
927       Выходит из ближайшего цикла или switch — break;
931   Если (!bFoundNextSegment)
933     Вызывает SplineComponent->SetClosedLoop(bLoopingSpline)
935     Если (bLoopingSpline)
938       Если (SplineComponent->GetNumberOfSplinePoints() > 0)
940         Объявляет — const FVector LeaveTangent = SplineComponent->GetLeaveTangentAtSplinePoint(0, ESplineCoordinateSpace::Local);
941         Вызывает SplineComponent->SetTangentsAtSplinePoint(0, ArriveTangent, LeaveTangent, ESplineCoordinateSpace::World, false)
945     Вызывает UE_LOGF(LogLandscape, Verbose, "%ls Could not find next segment or all segments have been traversed.", ANSI_TO_TCHAR(__FUNCTION__))
946     Выходит из ближайшего цикла или switch — break;
949   Операция — ++NumIterations
839 Условие продолжения — (NumIterations < MAX_ITERATIONS)
954 Вызывает SplineComponent->UpdateSpline()
```

<a id="sym-1454014"></a>

## ULandscapeSplinesComponent::IsUsingLayerInfo

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 957 · function

```
bool ULandscapeSplinesComponent::IsUsingLayerInfo(const ULandscapeLayerInfoObject * LayerInfo) const
```

AST · строки 957–976

```
959 Перебор — for (ULandscapeSplineControlPoint* ControlPoint : ControlPoints)
961   Если (ControlPoint->LayerName == LayerInfo->GetLayerName())
963     Возвращает true
967 Перебор — for (ULandscapeSplineSegment* Segment : Segments)
969   Если (Segment->LayerName == LayerInfo->GetLayerName())
971     Возвращает true
975 Возвращает false
```

<a id="sym-1454015"></a>

## ULandscapeSplinesComponent::CheckForErrors

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 978 · function

```
void ULandscapeSplinesComponent::CheckForErrors()
```

AST · строки 978–1123

```
980 Вызывает Super::CheckForErrors()
982 Объявляет — UWorld* ThisOuterWorld = GetTypedOuter<UWorld>();
983 Вызывает check(IsRunningCommandlet() || ThisOuterWorld->WorldType == EWorldType::Editor)
985 Объявляет — TSet<UWorld*> OutdatedWorlds;
986 Объявляет — TMap<UWorld*, FForeignWorldSplineData*> ForeignWorldSplineDataMapCache;
989 Вызывает CheckSplinesValid()
992 Перебор — for (ULandscapeSplineControlPoint* ControlPoint : ControlPoints)
994   Объявляет — UWorld* ForeignWorld = ControlPoint->GetForeignWorld().Get();
995   Если (ForeignWorld && !OutdatedWorlds.Contains(ForeignWorld))
997     Объявляет — auto** ForeignWorldSplineDataCachedPtr = ForeignWorldSplineDataMapCache.Find(ForeignWorld);
998     Объявляет — auto* ForeignWorldSplineData = ForeignWorldSplineDataCachedPtr ? *ForeignWorldSplineDataCachedPtr : nullptr;
999     Если (!ForeignWorldSplineDataCachedPtr)
1001       Объявляет — ULandscapeSplinesComponent* StreamingSplinesComponent = GetStreamingSplinesComponentForLevel(ForeignWorld->PersistentLevel);
1002       Записывает в ForeignWorldSplineData значение StreamingSplinesComponent ? StreamingSplinesComponent->ForeignWorldSplineDataMap.Find(ThisOuterWorld) : nullptr
1003       Вызывает ForeignWorldSplineDataMapCache.Add(ForeignWorld, ForeignWorldSplineData)
1005     Объявляет — auto* ForeignControlPointData = ForeignWorldSplineData ? ForeignWorldSplineData->FindControlPoint(ControlPoint) : nullptr;
1006     Если (!ForeignControlPointData || ForeignControlPointData->ModificationKey != ControlPoint->GetModificationKey())
1008       Вызывает OutdatedWorlds.Add(ForeignWorld)
1014 Перебор — for (ULandscapeSplineSegment* Segment : Segments)
1016   Перебор — for (auto& ForeignWorldSoftPtr : Segment->GetForeignWorlds())
1018     Объявляет — UWorld* ForeignWorld = ForeignWorldSoftPtr.Get();
1020     Если (ForeignWorld && !OutdatedWorlds.Contains(ForeignWorld))
1022       Объявляет — auto** ForeignWorldSplineDataCachedPtr = ForeignWorldSplineDataMapCache.Find(ForeignWorld);
1023       Объявляет — auto* ForeignWorldSplineData = ForeignWorldSplineDataCachedPtr ? *ForeignWorldSplineDataCachedPtr : nullptr;
1024       Если (!ForeignWorldSplineDataCachedPtr)
1026         Объявляет — ULandscapeSplinesComponent* StreamingSplinesComponent = GetStreamingSplinesComponentForLevel(ForeignWorld->PersistentLevel);
1027         Записывает в ForeignWorldSplineData значение StreamingSplinesComponent ? StreamingSplinesComponent->ForeignWorldSplineDataMap.Find(ThisOuterWorld) : nullptr
1028         Вызывает ForeignWorldSplineDataMapCache.Add(ForeignWorld, ForeignWorldSplineData)
1030       Объявляет — auto* ForeignSplineSegmentData = ForeignWorldSplineData ? ForeignWorldSplineData->FindSegmentData(Segment) : nullptr;
1031       Если (!ForeignSplineSegmentData || ForeignSplineSegmentData->ModificationKey != Segment->GetModificationKey())
1033         Вызывает OutdatedWorlds.Add(ForeignWorld)
1038 Вызывает ForeignWorldSplineDataMapCache.Empty()
1040 Перебор — for (UWorld* OutdatedWorld : OutdatedWorlds)
1042   Объявляет — FFormatNamedArguments Arguments;
1043   Вызывает Arguments.Add(TEXT("MeshMap"), FText::FromName(OutdatedWorld->GetFName()))
1044   Вызывает Arguments.Add(TEXT("SplineMap"), FText::FromName(ThisOuterWorld->GetFName()))
1046   Вызывает FMessageLog("MapCheck").Error() ->AddToken(FUObjectToken::Create(GetOwner())) ->AddToken(FTextToken::Create(FText::Format(LOCTEXT("MapCheck_Message_MeshesOutDated", "Meshes in {MeshMap} out of date compared to landscape spline in {SplineMap}"), Arguments))) ->AddToken(FActionToken::Create(LOCTEXT("MapCheck_ActionName_MeshesOutDated", "Rebuild landscape splines"), FText(), FOnActionTokenExecuted::CreateUObject(this, &ULandscapeSplinesComponent::AutoFixMeshComponentErrors, OutdatedWorld), true))
1054 Перебор — for (auto& ForeignWorldSplineDataPair : ForeignWorldSplineDataMap)
1056   Объявляет — auto& ForeignWorldSoftPtr = ForeignWorldSplineDataPair.Key;
1057   Объявляет — auto& ForeignWorldSplineData = ForeignWorldSplineDataPair.Value;
1060   Если (ForeignWorldSoftPtr.IsPending())
1062     Переходит к следующей итерации — continue;
1065   Объявляет — UWorld* ForeignWorld = ForeignWorldSoftPtr.Get();
1066   Перебор — for (auto& ForeignSplineSegmentData : ForeignWorldSplineData.ForeignSplineSegmentData)
1068     Объявляет — const ULandscapeSplineSegment* ForeignSplineSegment = ForeignSplineSegmentData.Identifier.Get();
1071     Если (!ForeignSplineSegment)
1073       Объявляет — FFormatNamedArguments Arguments;
1074       Вызывает Arguments.Add(TEXT("MeshMap"), FText::FromName(ThisOuterWorld->GetFName()))
1075       Вызывает Arguments.Add(TEXT("SplineMap"), FText::FromName(ForeignWorld->GetFName()))
1077       Вызывает FMessageLog("MapCheck").Error() ->AddToken(FUObjectToken::Create(GetOwner())) ->AddToken(FTextToken::Create(FText::Format(LOCTEXT("MapCheck_Message_OrphanedSplineMeshes", "{MeshMap} contains orphaned spline meshes due to mismatch with landscape splines in {SplineMap}"), Arguments))) ->AddToken(FActionToken::Create(LOCTEXT("MapCheck_ActionName_OrphanedSplineMeshes", "Clean up orphaned spline meshes"), FText(), FOnActionTokenExecuted::CreateUObject(this, &ULandscapeSplinesComponent::DestroyOrphanedForeignSplineMeshComponents, ForeignWorld), true))
1083       Выходит из ближайшего цикла или switch — break;
1087   Перебор — for (auto& ForeignControlPointData : ForeignWorldSplineData.ForeignControlPointData)
1089     Объявляет — const ULandscapeSplineControlPoint* ForeignControlPoint = ForeignControlPointData.Identifier.Get();
1092     Если (!ForeignControlPoint)
1094       Объявляет — FFormatNamedArguments Arguments;
1095       Вызывает Arguments.Add(TEXT("MeshMap"), FText::FromName(ThisOuterWorld->GetFName()))
1096       Вызывает Arguments.Add(TEXT("SplineMap"), FText::FromName(ForeignWorld->GetFName()))
1098       Вызывает FMessageLog("MapCheck").Error() ->AddToken(FUObjectToken::Create(GetOwner())) ->AddToken(FTextToken::Create(FText::Format(LOCTEXT("MapCheck_Message_OrphanedControlPointMeshes", "{MeshMap} contains orphaned control point meshes due to mismatch with landscape control points in {SplineMap}"), Arguments))) ->AddToken(FActionToken::Create(LOCTEXT("MapCheck_ActionName_OrphanedControlPointMeshes", "Clean up orphaned control point meshes"), FText(), FOnActionTokenExecuted::CreateUObject(this, &ULandscapeSplinesComponent::DestroyOrphanedForeignControlPointMeshComponents, ForeignWorld), true))
1104       Выходит из ближайшего цикла или switch — break;
1110 Вызывает ForEachUnreferencedForeignMeshComponent([this, ThisOuterWorld](ULandscapeSplineSegment*, USplineMeshComponent*, ULandscapeSplineControlPoint*, UControlPointMeshComponent*) { FFormatNamedArguments Arguments; Arguments.Add(TEXT("MeshMap"), FText::FromName(ThisOuterWorld->GetFName())); FMessageLog("MapCheck").Error() ->AddToken(FUObjectToken::Create(GetOwner())) ->AddToken(FTextToken::Create(FText::Format(LOCTEXT("MapCheck_Message_UnreferencedMeshes", "{MeshMap} contains meshes with no owners"), Arguments))) ->AddToken(FActionToken::Create(LOCTEXT("MapCheck_ActionName_UnreferencedMeshes", "Clean up meshes that are not referenced by their owner segments/control points"), FText(), FOnActionTokenExecuted::CreateUObject(this, &ULandscapeSplinesComponent::DestroyUnreferencedForeignMeshComponents), true)); return true; })
```

<a id="sym-1454016"></a>

## ULandscapeSplinesComponent::CheckForErrors::__anon40f6fd560202

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 1111 · function

```
ULandscapeSplinesComponent::CheckForErrors::__anon40f6fd560202(ULandscapeSplineSegment*, USplineMeshComponent*, ULandscapeSplineControlPoint*, UControlPointMeshComponent*)
```

Лямбда AST · строки 1111–1122

```
1110 Захват лямбды — [this, ThisOuterWorld]
1112 Объявляет — FFormatNamedArguments Arguments;
1113 Вызывает Arguments.Add(TEXT("MeshMap"), FText::FromName(ThisOuterWorld->GetFName()))
1115 Вызывает FMessageLog("MapCheck").Error() ->AddToken(FUObjectToken::Create(GetOwner())) ->AddToken(FTextToken::Create(FText::Format(LOCTEXT("MapCheck_Message_UnreferencedMeshes", "{MeshMap} contains meshes with no owners"), Arguments))) ->AddToken(FActionToken::Create(LOCTEXT("MapCheck_ActionName_UnreferencedMeshes", "Clean up meshes that are not referenced by their owner segments/control points"), FText(), FOnActionTokenExecuted::CreateUObject(this, &ULandscapeSplinesComponent::DestroyUnreferencedForeignMeshComponents), true))
1121 Возвращает true
```

<a id="sym-1454017"></a>

## ULandscapeSplinesComponent::PostLoad

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 1126 · function

```
void ULandscapeSplinesComponent::PostLoad()
```

AST · строки 1126–1156

```
1128 Вызывает Super::PostLoad()
1130 Ветка препроцессора — #if WITH_EDITOR
1131   Если (GIsEditor && GetWorld() && GetWorld()->WorldType == EWorldType::Editor)
1134     Перебор — for (auto& ForeignWorldSplineDataPair : ForeignWorldSplineDataMap)
1136       Объявляет — auto& ForeignWorld = ForeignWorldSplineDataPair.Key;
1137       Объявляет — auto& ForeignWorldSplineData = ForeignWorldSplineDataPair.Value;
1139       Перебор — for (auto& ForeignControlPointData : ForeignWorldSplineData.ForeignControlPointData)
1141         Вызывает MeshComponentForeignOwnersMap.Add(ForeignControlPointData.MeshComponent, ForeignControlPointData.Identifier)
1144       Перебор — for (auto& ForeignSplineSegmentData : ForeignWorldSplineData.ForeignSplineSegmentData)
1146         Перебор — for (auto& MeshComponent : ForeignSplineSegmentData.MeshComponents)
1148           Вызывает MeshComponentForeignOwnersMap.Add(MeshComponent, ForeignSplineSegmentData.Identifier)
1155 Вызывает CheckSplinesValid()
```

<a id="sym-1454018"></a>

## ULandscapeSplinesComponent::PreSave

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 1158 · function

```
void ULandscapeSplinesComponent::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 1158–1163

```
1160 Вызывает Super::PreSave(ObjectSaveContext)
1162 Вызывает CheckSplinesValid()
```

<a id="sym-1454019"></a>

## ULandscapeSplinesComponent::PostEditChangeProperty

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 1167 · function

```
void ULandscapeSplinesComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1167–1179

```
1169 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
1174 Если (!bHackIsUndoingSplines)
1176   Объявляет — const bool bUpdateCollision = PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive;
1177   Вызывает RebuildAllSplines(bUpdateCollision)
```

<a id="sym-1454020"></a>

## ULandscapeSplinesComponent::PostEditUndo

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 1180 · function

```
void ULandscapeSplinesComponent::PostEditUndo()
```

AST · строки 1180–1189

```
1182 Записывает в bHackIsUndoingSplines значение true
1183 Вызывает Super::PostEditUndo()
1184 Записывает в bHackIsUndoingSplines значение false
1186 Вызывает CheckSplinesValid()
1188 Вызывает MarkRenderStateDirty()
```

<a id="sym-1454021"></a>

## ULandscapeSplinesComponent::RebuildAllSplines

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 1191 · function

```
void ULandscapeSplinesComponent::RebuildAllSplines(bool bUpdateCollision)
```

AST · строки 1191–1202

```
1193 Перебор — for (ULandscapeSplineControlPoint* ControlPoint : ControlPoints)
1195   Вызывает ControlPoint->UpdateSplinePoints(true, false)
1198 Перебор — for (ULandscapeSplineSegment* Segment : Segments)
1200   Вызывает Segment->UpdateSplinePoints(true)
```

<a id="sym-1454022"></a>

## ULandscapeSplinesComponent::RequestSplineLayerUpdate

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 1204 · function

```
void ULandscapeSplinesComponent::RequestSplineLayerUpdate()
```

AST · строки 1204–1215

```
1206 Если (IsValidChecked(this))
1208   Объявляет — ILandscapeSplineInterface* SplineOwner = GetSplineOwner();
1210   Если (SplineOwner)
1212     Вызывает SplineOwner->GetLandscapeInfo()->RequestSplineLayerUpdate()
```

<a id="sym-1454023"></a>

## ULandscapeSplinesComponent::ShowSplineEditorMesh

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 1217 · function

```
void ULandscapeSplinesComponent::ShowSplineEditorMesh(bool bShow)
```

AST · строки 1217–1227

```
1219 Записывает в bShowSplineEditorMesh значение bShow
1221 Перебор — for (ULandscapeSplineSegment* Segment : Segments)
1223   Вызывает Segment->UpdateSplineEditorMesh()
1226 Вызывает MarkRenderStateDirty()
```

<a id="sym-1454024"></a>

## FForeignWorldSplineData::IsEmpty

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 1229 · function

```
bool FForeignWorldSplineData::IsEmpty()
```

AST · строки 1229–1232

```
1231 Возвращает ForeignControlPointData.Num() == 0 && ForeignSplineSegmentData.Num() == 0
```

<a id="sym-1454025"></a>

## FForeignWorldSplineData::FindControlPoint

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 1234 · function

```
FForeignControlPointData * FForeignWorldSplineData::FindControlPoint(ULandscapeSplineControlPoint * InIdentifer)
```

AST · строки 1234–1245

```
1236 Перебор — for (auto& ControlPoint : ForeignControlPointData)
1238   Если (ControlPoint.Identifier == InIdentifer)
1240     Возвращает &ControlPoint
1244 Возвращает nullptr
```

<a id="sym-1454026"></a>

## FForeignWorldSplineData::FindSegmentData

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 1247 · function

```
FForeignSplineSegmentData * FForeignWorldSplineData::FindSegmentData(ULandscapeSplineSegment * InIdentifer)
```

AST · строки 1247–1258

```
1249 Перебор — for (auto& SegmentData : ForeignSplineSegmentData)
1251   Если (SegmentData.Identifier == InIdentifer)
1253     Возвращает &SegmentData
1257 Возвращает nullptr
```

<a id="sym-1454027"></a>

## ULandscapeSplinesComponent::GetStreamingSplinesComponentByLocation

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 1260 · function

```
ULandscapeSplinesComponent * ULandscapeSplinesComponent::GetStreamingSplinesComponentByLocation(const FVector & LocalLocation,bool bCreate)
```

AST · строки 1260–1289

```
1262 Объявляет — ALandscapeProxy* OuterLandscape = Cast<ALandscapeProxy>(GetOwner());
1263 Если (OuterLandscape && // when copy/pasting this can get called with a null guid on the parent landscape // this is fine, we won't have any cross-level meshes in this case anyway OuterLandscape->GetLandscapeGuid().IsValid() && OuterLandscape->GetLandscapeInfo())
1269   Объявляет — FVector LandscapeLocalLocation = GetComponentTransform().GetRelativeTransform(OuterLandscape->LandscapeActorToWorld()).TransformPosition(LocalLocation);
1270   Объявляет — const int32 ComponentIndexX = (LandscapeLocalLocation.X >= 0.0f) ? FMath::FloorToInt32(LandscapeLocalLocation.X / OuterLandscape->ComponentSizeQuads) : FMath::CeilToInt32(LandscapeLocalLocation.X / OuterLandscape->ComponentSizeQuads);
1271   Объявляет — const int32 ComponentIndexY = (LandscapeLocalLocation.Y >= 0.0f) ? FMath::FloorToInt32(LandscapeLocalLocation.Y / OuterLandscape->ComponentSizeQuads) : FMath::CeilToInt32(LandscapeLocalLocation.Y / OuterLandscape->ComponentSizeQuads);
1272   Объявляет — ULandscapeComponent* LandscapeComponent = OuterLandscape->GetLandscapeInfo()->XYtoComponentMap.FindRef(FIntPoint(ComponentIndexX, ComponentIndexY));
1273   Если (LandscapeComponent)
1275     Объявляет — ALandscapeProxy* ComponentLandscapeProxy = LandscapeComponent->GetLandscapeProxy();
1276     Если (!ComponentLandscapeProxy->GetSplinesComponent() && bCreate)
1278       Вызывает ComponentLandscapeProxy->CreateSplineComponent(GetRelativeScale3D())
1281     Если (ULandscapeSplinesComponent* SplineComponent = ComponentLandscapeProxy->GetSplinesComponent())
1283       Возвращает SplineComponent
1288 Возвращает this
```

<a id="sym-1454028"></a>

## ULandscapeSplinesComponent::GetStreamingSplinesComponentForLevel

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 1291 · function

```
ULandscapeSplinesComponent * ULandscapeSplinesComponent::GetStreamingSplinesComponentForLevel(ULevel * Level,bool bCreate)
```

AST · строки 1291–1311

```
1293 Объявляет — ALandscapeProxy* OuterLandscape = Cast<ALandscapeProxy>(GetOwner());
1294 Если (OuterLandscape)
1296   Объявляет — ULandscapeInfo* LandscapeInfo = OuterLandscape->GetLandscapeInfo();
1297   Вызывает check(LandscapeInfo)
1299   Объявляет — ALandscapeProxy* Proxy = LandscapeInfo->GetLandscapeProxyForLevel(Level);
1300   Если (Proxy)
1302     Если (!Proxy->GetSplinesComponent() && bCreate)
1304       Вызывает Proxy->CreateSplineComponent(GetRelativeScale3D())
1306     Возвращает Proxy->GetSplinesComponent()
1310 Возвращает nullptr
```

<a id="sym-1454029"></a>

## ULandscapeSplinesComponent::GetAllStreamingSplinesComponents

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 1313 · function

```
TArray<ULandscapeSplinesComponent * > ULandscapeSplinesComponent::GetAllStreamingSplinesComponents()
```

AST · строки 1313–1338

```
1315 Объявляет — ALandscapeProxy* OuterLandscape = Cast<ALandscapeProxy>(GetOwner());
1316 Если (OuterLandscape && // when copy/pasting this can get called with a null guid on the parent landscape // this is fine, we won't have any cross-level meshes in this case anyway OuterLandscape->GetLandscapeGuid().IsValid())
1321   Объявляет — ULandscapeInfo* LandscapeInfo = OuterLandscape->GetLandscapeInfo();
1323   Если (LandscapeInfo)
1325     Объявляет — TArray<ULandscapeSplinesComponent*> SplinesComponents;
1326     Вызывает LandscapeInfo->ForAllSplineActors([&SplinesComponents](TScriptInterface<ILandscapeSplineInterface> SplineOwner) { if (ULandscapeSplinesComponent* SplineComponent = SplineOwner->GetSplinesComponent()) { SplinesComponents.Add(SplineComponent); } })
1333     Возвращает SplinesComponents
1337 Возвращает {}
```

<a id="sym-1454030"></a>

## ULandscapeSplinesComponent::GetAllStreamingSplinesComponents::__anon40f6fd560302

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 1327 · function

```
ULandscapeSplinesComponent::GetAllStreamingSplinesComponents::__anon40f6fd560302(TScriptInterface<ILandscapeSplineInterface> SplineOwner)
```

Лямбда AST · строки 1327–1332

```
1326 Захват лямбды — [&SplinesComponents]
1328 Если (ULandscapeSplinesComponent* SplineComponent = SplineOwner->GetSplinesComponent())
1330   Вызывает SplinesComponents.Add(SplineComponent)
```

<a id="sym-1454031"></a>

## ULandscapeSplinesComponent::UpdateModificationKey

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 1340 · function

```
void ULandscapeSplinesComponent::UpdateModificationKey(ULandscapeSplineSegment * Owner)
```

AST · строки 1340–1357

```
1342 Объявляет — UWorld* OwnerWorld = Owner->GetTypedOuter<UWorld>();
1343 Вызывает checkSlow(OwnerWorld != GetTypedOuter<UWorld>())
1345 Объявляет — auto* ForeignWorldSplineData = ForeignWorldSplineDataMap.Find(OwnerWorld);
1346 Вызывает checkSlow(ForeignWorldSplineData)
1348 Если (ForeignWorldSplineData)
1350   Объявляет — auto* ForeignSplineSegmentData = ForeignWorldSplineData->FindSegmentData(Owner);
1352   Если (ForeignSplineSegmentData != nullptr)
1354     Записывает в ForeignSplineSegmentData->ModificationKey значение Owner->GetModificationKey()
```

<a id="sym-1454032"></a>

## ULandscapeSplinesComponent::UpdateModificationKey

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 1359 · function

```
void ULandscapeSplinesComponent::UpdateModificationKey(ULandscapeSplineControlPoint * Owner)
```

AST · строки 1359–1376

```
1361 Объявляет — UWorld* OwnerWorld = Owner->GetTypedOuter<UWorld>();
1362 Вызывает checkSlow(OwnerWorld != GetTypedOuter<UWorld>())
1364 Объявляет — auto* ForeignWorldSplineData = ForeignWorldSplineDataMap.Find(OwnerWorld);
1365 Вызывает checkSlow(ForeignWorldSplineData)
1367 Если (ForeignWorldSplineData)
1369   Объявляет — auto* ForeignControlPointData = ForeignWorldSplineData->FindControlPoint(Owner);
1371   Если (ForeignControlPointData != nullptr)
1373     Записывает в ForeignControlPointData->ModificationKey значение Owner->GetModificationKey()
```

<a id="sym-1454033"></a>

## ULandscapeSplinesComponent::AddForeignMeshComponent

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 1378 · function

```
void ULandscapeSplinesComponent::AddForeignMeshComponent(ULandscapeSplineSegment * Owner,USplineMeshComponent * Component)
```

AST · строки 1378–1403

```
1380 Объявляет — UWorld* OwnerWorld = Owner->GetTypedOuter<UWorld>();
1382 Ветка препроцессора — #if DO_GUARD_SLOW
1383   Объявляет — UWorld* ThisOuterWorld = GetTypedOuter<UWorld>();
1384   Объявляет — UWorld* ComponentOuterWorld = Component->GetTypedOuter<UWorld>();
1385   Вызывает checkSlow(ComponentOuterWorld == ThisOuterWorld)
1386   Вызывает checkSlow(OwnerWorld != ThisOuterWorld)
1389 Объявляет — auto& ForeignWorldSplineData = ForeignWorldSplineDataMap.FindOrAdd(OwnerWorld);
1390 Объявляет — FForeignSplineSegmentData* ForeignSplineSegmentData = ForeignWorldSplineData.FindSegmentData(Owner);
1392 Если (ForeignSplineSegmentData == nullptr)
1394   Объявляет — int32 AddedIndex = ForeignWorldSplineData.ForeignSplineSegmentData.Add(FForeignSplineSegmentData());
1395   Записывает в ForeignSplineSegmentData значение &ForeignWorldSplineData.ForeignSplineSegmentData[AddedIndex]
1398 Вызывает ForeignSplineSegmentData->MeshComponents.Add(Component)
1399 Записывает в ForeignSplineSegmentData->ModificationKey значение Owner->GetModificationKey()
1400 Записывает в ForeignSplineSegmentData->Identifier значение Owner
1402 Вызывает MeshComponentForeignOwnersMap.Add(Component, Owner)
```

<a id="sym-1454034"></a>

## ULandscapeSplinesComponent::RemoveForeignMeshComponent

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 1405 · function

```
void ULandscapeSplinesComponent::RemoveForeignMeshComponent(ULandscapeSplineSegment * Owner,USplineMeshComponent * Component)
```

AST · строки 1405–1439

```
1407 Объявляет — UWorld* OwnerWorld = Owner->GetTypedOuter<UWorld>();
1409 Ветка препроцессора — #if DO_GUARD_SLOW
1410   Объявляет — UWorld* ThisOuterWorld = GetTypedOuter<UWorld>();
1411   Объявляет — UWorld* ComponentOuterWorld = Component->GetTypedOuter<UWorld>();
1412   Вызывает checkSlow(ComponentOuterWorld == ThisOuterWorld)
1413   Вызывает checkSlow(OwnerWorld != ThisOuterWorld)
1416 Объявляет — auto* ForeignWorldSplineData = ForeignWorldSplineDataMap.Find(OwnerWorld);
1417 Вызывает checkSlow(ForeignWorldSplineData)
1418 Вызывает checkSlow(MeshComponentForeignOwnersMap.FindRef(Component) == Owner)
1419 Вызывает verifySlow(MeshComponentForeignOwnersMap.Remove(Component) == 1)
1421 Если (ForeignWorldSplineData)
1423   Объявляет — FForeignSplineSegmentData* SegmentData = ForeignWorldSplineData->FindSegmentData(Owner);
1424   Вызывает verifySlow(SegmentData->MeshComponents.RemoveSingle(Component) == 1)
1425   Если (SegmentData->MeshComponents.Num() == 0)
1427     Вызывает verifySlow(ForeignWorldSplineData->ForeignSplineSegmentData.RemoveSingle(*SegmentData) == 1)
1429     Если (ForeignWorldSplineData->IsEmpty())
1431       Вызывает verifySlow(ForeignWorldSplineDataMap.Remove(OwnerWorld) == 1)
1434   Иначе
1436     Записывает в SegmentData->ModificationKey значение Owner->GetModificationKey()
```

<a id="sym-1454035"></a>

## ULandscapeSplinesComponent::RemoveAllForeignMeshComponents

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 1441 · function

```
void ULandscapeSplinesComponent::RemoveAllForeignMeshComponents(ULandscapeSplineSegment * Owner)
```

AST · строки 1441–1468

```
1443 Объявляет — UWorld* OwnerWorld = Owner->GetTypedOuter<UWorld>();
1444 Вызывает checkSlow(OwnerWorld != GetTypedOuter<UWorld>())
1446 Объявляет — auto* ForeignWorldSplineData = ForeignWorldSplineDataMap.Find(OwnerWorld);
1447 Вызывает checkSlow(ForeignWorldSplineData)
1449 Если (ForeignWorldSplineData)
1451   Объявляет — auto* ForeignSplineSegmentData = ForeignWorldSplineData->FindSegmentData(Owner);
1452   Если (ForeignSplineSegmentData)
1454     Перебор — for (auto& MeshComponent : ForeignSplineSegmentData->MeshComponents)
1456       Вызывает checkSlow(MeshComponentForeignOwnersMap.FindRef(MeshComponent) == Owner)
1457       Вызывает verifySlow(MeshComponentForeignOwnersMap.Remove(MeshComponent) == 1)
1459     Вызывает ForeignSplineSegmentData->MeshComponents.Empty()
1460     Вызывает verifySlow(ForeignWorldSplineData->ForeignSplineSegmentData.RemoveSingle(*ForeignSplineSegmentData) == 1)
1463   Если (ForeignWorldSplineData->IsEmpty())
1465     Вызывает verifySlow(ForeignWorldSplineDataMap.Remove(OwnerWorld) == 1)
```

<a id="sym-1454036"></a>

## ULandscapeSplinesComponent::AddForeignMeshComponent

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 1470 · function

```
void ULandscapeSplinesComponent::AddForeignMeshComponent(ULandscapeSplineControlPoint * Owner,UControlPointMeshComponent * Component)
```

AST · строки 1470–1491

```
1472 Объявляет — UWorld* OwnerWorld = Owner->GetTypedOuter<UWorld>();
1474 Ветка препроцессора — #if DO_GUARD_SLOW
1475   Объявляет — UWorld* ThisOuterWorld = GetTypedOuter<UWorld>();
1476   Объявляет — UWorld* ComponentOuterWorld = Component->GetTypedOuter<UWorld>();
1477   Вызывает checkSlow(ComponentOuterWorld == ThisOuterWorld)
1478   Вызывает checkSlow(OwnerWorld != ThisOuterWorld)
1481 Объявляет — auto& ForeignWorldSplineData = ForeignWorldSplineDataMap.FindOrAdd(OwnerWorld);
1482 Вызывает checkSlow(ForeignWorldSplineData.FindControlPoint(Owner) == nullptr)
1483 Объявляет — int32 AddedIndex = ForeignWorldSplineData.ForeignControlPointData.Add(FForeignControlPointData());
1484 Объявляет — auto& ForeignControlPointData = ForeignWorldSplineData.ForeignControlPointData[AddedIndex];
1486 Записывает в ForeignControlPointData.MeshComponent значение Component
1487 Записывает в ForeignControlPointData.ModificationKey значение Owner->GetModificationKey()
1488 Записывает в ForeignControlPointData.Identifier значение Owner
1490 Вызывает MeshComponentForeignOwnersMap.Add(Component, Owner)
```

<a id="sym-1454037"></a>

## ULandscapeSplinesComponent::RemoveForeignMeshComponent

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 1493 · function

```
void ULandscapeSplinesComponent::RemoveForeignMeshComponent(ULandscapeSplineControlPoint * Owner,UControlPointMeshComponent * Component)
```

AST · строки 1493–1521

```
1495 Объявляет — UWorld* OwnerWorld = Owner->GetTypedOuter<UWorld>();
1497 Ветка препроцессора — #if DO_GUARD_SLOW
1498   Объявляет — UWorld* ThisOuterWorld = GetTypedOuter<UWorld>();
1499   Объявляет — UWorld* ComponentOuterWorld = Component->GetTypedOuter<UWorld>();
1500   Вызывает checkSlow(ComponentOuterWorld == ThisOuterWorld)
1501   Вызывает checkSlow(OwnerWorld != ThisOuterWorld)
1504 Объявляет — auto* ForeignWorldSplineData = ForeignWorldSplineDataMap.Find(OwnerWorld);
1505 Вызывает checkSlow(ForeignWorldSplineData)
1506 Вызывает checkSlow(MeshComponentForeignOwnersMap.FindRef(Component) == Owner)
1507 Вызывает verifySlow(MeshComponentForeignOwnersMap.Remove(Component) == 1)
1509 Если (ForeignWorldSplineData)
1511   Объявляет — auto* ForeignControlPointData = ForeignWorldSplineData->FindControlPoint(Owner);
1512   Вызывает checkSlow(ForeignControlPointData)
1513   Вызывает checkSlow(ForeignControlPointData->MeshComponent == Component)
1515   Вызывает verifySlow(ForeignWorldSplineData->ForeignControlPointData.RemoveSingle(*ForeignControlPointData) == 1)
1516   Если (ForeignWorldSplineData->IsEmpty())
1518     Вызывает verifySlow(ForeignWorldSplineDataMap.Remove(OwnerWorld) == 1)
```

<a id="sym-1454038"></a>

## ULandscapeSplinesComponent::ForEachUnreferencedForeignMeshComponent

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 1523 · function

```
void ULandscapeSplinesComponent::ForEachUnreferencedForeignMeshComponent(TFunctionRef<bool (ULandscapeSplineSegment *,USplineMeshComponent *,ULandscapeSplineControlPoint *,UControlPointMeshComponent *)> Func)
```

AST · строки 1523–1567

```
1525 Объявляет — TArray<UObject*> ObjectsWithOuter;
1526 Вызывает GetObjectsWithOuter(GetOwner(), ObjectsWithOuter)
1527 Перебор — for (UObject* Obj : ObjectsWithOuter)
1529   Если (USplineMeshComponent* SplineMeshComponent = Cast<USplineMeshComponent>(Obj))
1532     Если (TLazyObjectPtr<UObject>* ForeignOwner = MeshComponentForeignOwnersMap.Find(SplineMeshComponent))
1534       Если (ULandscapeSplineSegment* OwnerForMesh = Cast<ULandscapeSplineSegment>(ForeignOwner->Get()))
1537         Объявляет — TArray<USplineMeshComponent*> SplineMeshComponents = GetForeignMeshComponents(OwnerForMesh);
1538         Если (!SplineMeshComponents.Contains(SplineMeshComponent))
1541           Если (Func(OwnerForMesh, SplineMeshComponent, nullptr, nullptr))
1543             Выходит из ближайшего цикла или switch — break;
1549   Иначе
1549     Если (UControlPointMeshComponent* ControlPointMeshComponent = Cast<UControlPointMeshComponent>(Obj))
1551       Если (TLazyObjectPtr<UObject>* ForeignOwner = MeshComponentForeignOwnersMap.Find(SplineMeshComponent))
1553         Если (ULandscapeSplineControlPoint* OwnerForMesh = Cast<ULandscapeSplineControlPoint>(ForeignOwner->Get()))
1555           Объявляет — UControlPointMeshComponent* ForeignControlPointMeshComponent = GetForeignMeshComponent(OwnerForMesh);
1556           Если (ControlPointMeshComponent != ForeignControlPointMeshComponent)
1558             Если (Func(nullptr, nullptr, OwnerForMesh, ControlPointMeshComponent))
1560               Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1454039"></a>

## ULandscapeSplinesComponent::DestroyUnreferencedForeignMeshComponents

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 1569 · function

```
void ULandscapeSplinesComponent::DestroyUnreferencedForeignMeshComponents()
```

AST · строки 1569–1640

```
1571 Вызывает ForEachUnreferencedForeignMeshComponent([this](ULandscapeSplineSegment* Segment, USplineMeshComponent* SplineMeshComponent, ULandscapeSplineControlPoint* ControlPoint, UControlPointMeshComponent* ControlPointMeshComponent) { TArray<UWorld*> EmptyWorlds; if (SplineMeshComponent != nullptr) { SplineMeshComponent->DestroyComponent(); // We should be removing something here verify(MeshComponentForeignOwnersMap.Remove(SplineMeshComponent)); for (auto Pair : ForeignWorldSplineDataMap) { for (int32 i = Pair.Value.ForeignSplineSegmentData.Num() - 1; i >= 0; --i) { FForeignSplineSegmentData& SegmentData = Pair.Value.ForeignSplineSegmentData[i]; if (SegmentData.Identifier == Segment) { int32 RemoveCount = SegmentData.MeshComponents.Remove(SplineMeshComponent); // if remove count is not 0, then we are expecting worlds not to match. check(RemoveCount == 0 || Segment->GetTypedOuter<UWorld>() != Pair.Key.Get()); } if (SegmentData.MeshComponents.Num() == 0) { Pair.Value.ForeignSplineSegmentData.RemoveSingle(SegmentData); } if (Pair.Value.IsEmpty()) { EmptyWorlds.Add(Pair.Key.Get()); } } } } if (ControlPointMeshComponent != nullptr) { ControlPointMeshComponent->DestroyComponent(); // We should be removing something here verify(MeshComponentForeignOwnersMap.Remove(ControlPointMeshComponent)); for (auto Pair : ForeignWorldSplineDataMap) { for (int32 i = Pair.Value.ForeignControlPointData.Num() - 1; i >= 0; --i) { FForeignControlPointData& ControlPointData = Pair.Value.ForeignControlPointData[i]; if (ControlPointData.Identifier == ControlPoint && ControlPointData.MeshComponent == ControlPointMeshComponent) { check(ControlPoint->GetTypedOuter<UWorld>() != Pair.Key.Get()); Pair.Value.ForeignControlPointData.RemoveSingle(ControlPointData); } if (Pair.Value.IsEmpty()) { EmptyWorlds.Add(Pair.Key.Get()); } } } } for (UWorld* EmptyWorld : EmptyWorlds) { ForeignWorldSplineDataMap.Remove(EmptyWorld); } return false; })
```

<a id="sym-1454040"></a>

## ULandscapeSplinesComponent::DestroyUnreferencedForeignMeshComponents::__anon40f6fd560402

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 1572 · function

```
ULandscapeSplinesComponent::DestroyUnreferencedForeignMeshComponents::__anon40f6fd560402(ULandscapeSplineSegment* Segment, USplineMeshComponent* SplineMeshComponent, ULandscapeSplineControlPoint* ControlPoint, UControlPointMeshComponent* ControlPointMeshComponent)
```

Лямбда AST · строки 1572–1639

```
1571 Захват лямбды — [this]
1573 Объявляет — TArray<UWorld*> EmptyWorlds;
1575 Если (SplineMeshComponent != nullptr)
1577   Вызывает SplineMeshComponent->DestroyComponent()
1580   Вызывает verify(MeshComponentForeignOwnersMap.Remove(SplineMeshComponent))
1582   Перебор — for (auto Pair : ForeignWorldSplineDataMap)
1584     Цикл — for (int32 i = Pair.Value.ForeignSplineSegmentData.Num() - 1; i >= 0; --i)
1586       Объявляет — FForeignSplineSegmentData& SegmentData = Pair.Value.ForeignSplineSegmentData[i];
1587       Если (SegmentData.Identifier == Segment)
1589         Объявляет — int32 RemoveCount = SegmentData.MeshComponents.Remove(SplineMeshComponent);
1591         Вызывает check(RemoveCount == 0 || Segment->GetTypedOuter<UWorld>() != Pair.Key.Get())
1594       Если (SegmentData.MeshComponents.Num() == 0)
1596         Вызывает Pair.Value.ForeignSplineSegmentData.RemoveSingle(SegmentData)
1599       Если (Pair.Value.IsEmpty())
1601         Вызывает EmptyWorlds.Add(Pair.Key.Get())
1607 Если (ControlPointMeshComponent != nullptr)
1609   Вызывает ControlPointMeshComponent->DestroyComponent()
1612   Вызывает verify(MeshComponentForeignOwnersMap.Remove(ControlPointMeshComponent))
1614   Перебор — for (auto Pair : ForeignWorldSplineDataMap)
1616     Цикл — for (int32 i = Pair.Value.ForeignControlPointData.Num() - 1; i >= 0; --i)
1618       Объявляет — FForeignControlPointData& ControlPointData = Pair.Value.ForeignControlPointData[i];
1619       Если (ControlPointData.Identifier == ControlPoint && ControlPointData.MeshComponent == ControlPointMeshComponent)
1621         Вызывает check(ControlPoint->GetTypedOuter<UWorld>() != Pair.Key.Get())
1622         Вызывает Pair.Value.ForeignControlPointData.RemoveSingle(ControlPointData)
1625       Если (Pair.Value.IsEmpty())
1627         Вызывает EmptyWorlds.Add(Pair.Key.Get())
1633 Перебор — for (UWorld* EmptyWorld : EmptyWorlds)
1635   Вызывает ForeignWorldSplineDataMap.Remove(EmptyWorld)
1638 Возвращает false
```

<a id="sym-1454041"></a>

## ULandscapeSplinesComponent::DestroyOrphanedForeignSplineMeshComponents

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 1642 · function

```
void ULandscapeSplinesComponent::DestroyOrphanedForeignSplineMeshComponents(UWorld * OwnerWorld)
```

AST · строки 1642–1675

```
1644 Объявляет — auto* ForeignWorldSplineData = ForeignWorldSplineDataMap.Find(OwnerWorld);
1646 Если (ForeignWorldSplineData)
1648   Цикл — for (int32 i = ForeignWorldSplineData->ForeignSplineSegmentData.Num() - 1; i >= 0; --i)
1650     Объявляет — FForeignSplineSegmentData& SegmentData = ForeignWorldSplineData->ForeignSplineSegmentData[i];
1651     Объявляет — const auto& ForeignSplineSegment = SegmentData.Identifier;
1653     Если (!ForeignSplineSegment)
1655       Перебор — for (auto& MeshComponent : SegmentData.MeshComponents)
1657         Если (MeshComponent)
1659           Вызывает checkSlow(!MeshComponentForeignOwnersMap.FindRef(MeshComponent).IsValid())
1660           Вызывает verifySlow(MeshComponentForeignOwnersMap.Remove(MeshComponent) == 1)
1661           Вызывает MeshComponent->DestroyComponent()
1664       Вызывает SegmentData.MeshComponents.Empty()
1666       Вызывает ForeignWorldSplineData->ForeignSplineSegmentData.RemoveSingle(SegmentData)
1670   Если (ForeignWorldSplineData->IsEmpty())
1672     Вызывает verifySlow(ForeignWorldSplineDataMap.Remove(OwnerWorld) == 1)
```

<a id="sym-1454042"></a>

## ULandscapeSplinesComponent::DestroyOrphanedForeignControlPointMeshComponents

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 1677 · function

```
void ULandscapeSplinesComponent::DestroyOrphanedForeignControlPointMeshComponents(UWorld * OwnerWorld)
```

AST · строки 1677–1701

```
1679 Объявляет — auto* ForeignWorldSplineData = ForeignWorldSplineDataMap.Find(OwnerWorld);
1681 Если (ForeignWorldSplineData)
1683   Цикл — for (int32 i = ForeignWorldSplineData->ForeignControlPointData.Num() - 1; i >= 0; --i)
1685     Объявляет — FForeignControlPointData& ControlPointData = ForeignWorldSplineData->ForeignControlPointData[i];
1686     Объявляет — const auto& ForeignControlPoint = ControlPointData.Identifier;
1688     Если (!ForeignControlPoint && ControlPointData.MeshComponent)
1690       Вызывает ControlPointData.MeshComponent->DestroyComponent()
1691       Вызывает ForeignWorldSplineData->ForeignControlPointData.RemoveSingle(ControlPointData)
1692       Вызывает MeshComponentForeignOwnersMap.Remove(ControlPointData.MeshComponent)
1696   Если (ForeignWorldSplineData->IsEmpty())
1698     Вызывает verifySlow(ForeignWorldSplineDataMap.Remove(OwnerWorld) == 1)
```

<a id="sym-1454043"></a>

## ULandscapeSplinesComponent::GetForeignMeshComponent

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 1703 · function

```
UControlPointMeshComponent * ULandscapeSplinesComponent::GetForeignMeshComponent(ULandscapeSplineControlPoint * Owner)
```

AST · строки 1703–1719

```
1705 Объявляет — UWorld* OwnerWorld = Owner->GetTypedOuter<UWorld>();
1706 Вызывает checkSlow(OwnerWorld != GetTypedOuter<UWorld>())
1708 Объявляет — FForeignWorldSplineData* ForeignWorldSplineData = ForeignWorldSplineDataMap.Find(OwnerWorld);
1709 Если (ForeignWorldSplineData)
1711   Объявляет — FForeignControlPointData* ForeignControlPointData = ForeignWorldSplineData->FindControlPoint(Owner);
1712   Если (ForeignControlPointData)
1714     Возвращает ForeignControlPointData->MeshComponent
1718 Возвращает nullptr
```

<a id="sym-1454044"></a>

## ULandscapeSplinesComponent::GetForeignMeshComponents

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 1721 · function

```
TArray<USplineMeshComponent * > ULandscapeSplinesComponent::GetForeignMeshComponents(ULandscapeSplineSegment * Owner)
```

AST · строки 1721–1737

```
1723 Объявляет — UWorld* OwnerWorld = Owner->GetTypedOuter<UWorld>();
1724 Вызывает checkSlow(OwnerWorld != GetTypedOuter<UWorld>())
1726 Объявляет — auto* ForeignWorldSplineData = ForeignWorldSplineDataMap.Find(OwnerWorld);
1727 Если (ForeignWorldSplineData)
1729   Объявляет — auto* ForeignSplineSegmentData = ForeignWorldSplineData->FindSegmentData(Owner);
1730   Если (ForeignSplineSegmentData)
1732     Возвращает ForeignSplineSegmentData->MeshComponents
1736 Возвращает {}
```

<a id="sym-1454045"></a>

## ULandscapeSplinesComponent::GetOwnerForMeshComponent

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 1739 · function

```
UObject * ULandscapeSplinesComponent::GetOwnerForMeshComponent(const UMeshComponent * SplineMeshComponent)
```

AST · строки 1739–1755

```
1741 Объявляет — UObject* LocalOwner = MeshComponentLocalOwnersMap.FindRef(SplineMeshComponent);
1742 Если (LocalOwner)
1744   Возвращает LocalOwner
1747 Объявляет — TLazyObjectPtr<UObject>* ForeignOwner = MeshComponentForeignOwnersMap.Find(SplineMeshComponent);
1748 Если (ForeignOwner)
1751   Возвращает ForeignOwner->Get()
1754 Возвращает nullptr
```

<a id="sym-1454046"></a>

## UControlPointMeshComponent::UControlPointMeshComponent

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 1761 · function

```
UControlPointMeshComponent::UControlPointMeshComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1761–1770

```
1762 Инициализирует — : Super(ObjectInitializer)
1764 Вызывает SetCollisionProfileName(UCollisionProfile::BlockAll_ProfileName)
1765 Записывает в Mobility значение EComponentMobility::Static
1767 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1768   Записывает в bSelected значение false
```

<a id="sym-1454047"></a>

## UControlPointMeshComponent::IsRelevantForSplinePartitioning

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 1773 · function

```
bool UControlPointMeshComponent::IsRelevantForSplinePartitioning() const
```

AST · строки 1773–1794

```
1777 Если (Super::IsEditorOnly())
1779   Возвращает false
1782 Если (GetStaticMesh() == nullptr)
1784   Возвращает false
1788 Если (GetStaticMesh() == GetDefault<ULandscapeSplinesComponent>()->SplineEditorMesh)
1790   Возвращает false
1793 Возвращает true
```

<a id="sym-1454048"></a>

## UControlPointMeshComponent::GetHLODLayerForSplinePartitioning

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 1796 · function

```
UHLODLayer * UControlPointMeshComponent::GetHLODLayerForSplinePartitioning() const
```

AST · строки 1796–1809

```
1798 Если (HLODLayerOverrideForSplinePartitioning)
1800   Возвращает HLODLayerOverrideForSplinePartitioning
1803 Если (GetOwner())
1805   Возвращает GetOwner()->GetHLODLayer()
1808 Возвращает nullptr
```

<a id="sym-1454049"></a>

## UControlPointMeshComponent::IsEditorOnly

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 1811 · function

```
bool UControlPointMeshComponent::IsEditorOnly() const
```

AST · строки 1811–1827

```
1813 Если (Super::IsEditorOnly())
1815   Возвращает true
1819 Объявляет — ALandscapeSplineActor* SplineActor = Cast<ALandscapeSplineActor>(GetOwner());
1820 Если (SplineActor && SplineActor->HasGeneratedLandscapeSplineMeshesActors())
1823   Возвращает IsRelevantForSplinePartitioning()
1826 Возвращает false
```

<a id="sym-1454050"></a>

## ULandscapeSplineControlPoint::ULandscapeSplineControlPoint

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 1833 · function

```
ULandscapeSplineControlPoint::ULandscapeSplineControlPoint(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1833–1865

```
1834 Инициализирует — : Super(ObjectInitializer)
1836 Записывает в Width значение 1000
1837 Записывает в SideFalloff значение 1000
1838 Записывает в EndFalloff значение 2000
1840 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1841   Записывает в Mesh значение nullptr
1842   Записывает в MeshScale значение FVector(1)
1843   Записывает в bHiddenInGame значение false
1844   Записывает в LDMaxDrawDistance значение 0
1845   Записывает в TranslucencySortPriority значение 0
1847   Записывает в bEnableCollision_DEPRECATED значение true
1848   Вызывает BodyInstance.SetCollisionProfileName(UCollisionProfile::BlockAll_ProfileName)
1850   Записывает в LayerName значение NAME_None
1851   Записывает в bRaiseTerrain значение true
1852   Записывает в bLowerTerrain значение true
1854   Записывает в LocalMeshComponent значение nullptr
1855   Записывает в bPlaceSplineMeshesInStreamingLevels значение true
1856   Записывает в bCastShadow значение true
1858   Записывает в bRenderCustomDepth значение false
1859   Записывает в CustomDepthStencilWriteMask значение ERendererStencilMask::ERSM_Default
1860   Записывает в CustomDepthStencilValue значение 0
1863   Записывает в bSelected значение false
```

<a id="sym-1454051"></a>

## ULandscapeSplineControlPoint::Serialize

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 1867 · function

```
void ULandscapeSplineControlPoint::Serialize(FArchive & Ar)
```

AST · строки 1867–1908

```
1869 Вызывает Super::Serialize(Ar)
1871 Вызывает Ar.UsingCustomVersion(FLandscapeCustomVersion::GUID)
1872 Вызывает Ar.UsingCustomVersion(FFortniteReleaseBranchCustomObjectVersion::GUID)
1874 Ветка препроцессора — #if WITH_EDITOR
1875   Если (Ar.UEVer() < VER_UE4_LANDSCAPE_SPLINE_CROSS_LEVEL_MESHES)
1877     Записывает в bPlaceSplineMeshesInStreamingLevels значение false
1881 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1882   Если (Ar.IsLoading() && Ar.CustomVer(FLandscapeCustomVersion::GUID) < FLandscapeCustomVersion::AddingBodyInstanceToSplinesElements)
1884     Вызывает BodyInstance.SetCollisionProfileName(bEnableCollision_DEPRECATED ? UCollisionProfile::BlockAll_ProfileName : UCollisionProfile::NoCollision_ProfileName)
1887   Если (Ar.IsLoading() && Ar.CustomVer(FLandscapeCustomVersion::GUID) < FLandscapeCustomVersion::AddSplineLayerFalloff)
1889     Записывает в LeftSideLayerFalloffFactor значение LeftSideFalloffFactor
1890     Записывает в RightSideLayerFalloffFactor значение RightSideFalloffFactor
1892     Перебор — for (FLandscapeSplineInterpPoint& Point : Points)
1894       Записывает в Point.LayerFalloffLeft значение Point.FalloffLeft
1895       Записывает в Point.LayerFalloffRight значение Point.FalloffRight
1899   Если (Ar.IsLoading() && Ar.CustomVer(FLandscapeCustomVersion::GUID) < FLandscapeCustomVersion::AddSplineLayerWidth)
1901     Перебор — for (FLandscapeSplineInterpPoint& Point : Points)
1903       Записывает в Point.LayerLeft значение Point.Left
1904       Записывает в Point.LayerRight значение Point.Right
```

<a id="sym-1454052"></a>

## ULandscapeSplineControlPoint::PostLoad

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 1910 · function

```
void ULandscapeSplineControlPoint::PostLoad()
```

AST · строки 1910–1991

```
1912 Вызывает Super::PostLoad()
1914 Ветка препроцессора — #if WITH_EDITOR
1915   Если (GIsEditor)
1917     Если (LocalMeshComponent != nullptr)
1919       Объявляет — ULandscapeSplinesComponent* OuterSplines = GetOuterULandscapeSplinesComponent();
1920       Вызывает OuterSplines->MeshComponentLocalOwnersMap.Add(LocalMeshComponent, this)
1924   Если (GetLinkerUEVersion() < VER_UE4_LANDSCAPE_SPLINE_CROSS_LEVEL_MESHES)
1927     Если (LocalMeshComponent != nullptr)
1929       Ветка препроцессора — #if WITH_EDITORONLY_DATA
1930         Объявляет — const FName DesiredCollisionProfileName = SplinesAlwaysUseBlockAll ? UCollisionProfile::BlockAll_ProfileName : CollisionProfileName_DEPRECATED;
1931         Объявляет — const FName CollisionProfile = bEnableCollision_DEPRECATED ? DesiredCollisionProfileName : UCollisionProfile::NoCollision_ProfileName;
1932         Ветка препроцессора — #else
1933           Объявляет — const FName CollisionProfile = UCollisionProfile::BlockAll_ProfileName;
1935       Если (LocalMeshComponent->GetCollisionProfileName() != CollisionProfile)
1937         Вызывает LocalMeshComponent->SetCollisionProfileName(CollisionProfile)
1940       Вызывает LocalMeshComponent->SetFlags(RF_TextExportTransient)
1944   Если (GIsEditor && ((GetLinkerCustomVersion(FLandscapeCustomVersion::GUID) < FLandscapeCustomVersion::AddingBodyInstanceToSplinesElements) || (GetLinkerCustomVersion(FFortniteReleaseBranchCustomObjectVersion::GUID) < FFortniteReleaseBranchCustomObjectVersion::RemoveUselessLandscapeMeshesCookedCollisionData)))
1948     Объявляет — auto ForeignMeshComponentsMap = GetForeignMeshComponents();
1950     Перебор — for (auto& ForeignMeshComponentsPair : ForeignMeshComponentsMap)
1952       Объявляет — const bool bUsingEditorMesh = ForeignMeshComponentsPair.Value->bHiddenInGame;
1954       Если (!bUsingEditorMesh)
1956         Записывает в ForeignMeshComponentsPair.Value->BodyInstance значение BodyInstance
1958       Иначе
1960         Вызывает ForeignMeshComponentsPair.Value->SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
1964       Если (UBodySetup* BodySetup = ForeignMeshComponentsPair.Value->GetBodySetup())
1966         Записывает в BodySetup->bNeverNeedsCookedCollisionData значение bUsingEditorMesh
1970     Если (LocalMeshComponent != nullptr)
1972       Объявляет — const bool bUsingEditorMesh = LocalMeshComponent->bHiddenInGame;
1974       Если (!bUsingEditorMesh)
1976         Записывает в LocalMeshComponent->BodyInstance значение BodyInstance
1978       Иначе
1980         Вызывает LocalMeshComponent->SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
1984       Если (UBodySetup* BodySetup = LocalMeshComponent->GetBodySetup())
1986         Записывает в BodySetup->bNeverNeedsCookedCollisionData значение bUsingEditorMesh
```

<a id="sym-1454053"></a>

## FLandscapeSplineConnection::GetNearConnection

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 1993 · function

```
FLandscapeSplineSegmentConnection & FLandscapeSplineConnection::GetNearConnection() const
```

Возвращает результат индексирования Segment->Connections значением End. Проверка допустимости индекса внутри оператора [] зависит от типа Segment->Connections.

Границы Ctags · строки 1993–1996

```
1995 Возвращает Segment->Connections[End]
```

<a id="sym-1454054"></a>

## FLandscapeSplineConnection::GetFarConnection

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 1998 · function

```
FLandscapeSplineSegmentConnection & FLandscapeSplineConnection::GetFarConnection() const
```

Границы Ctags · строки 1998–2001

```
2000 Возвращает Segment->Connections[1 - End]
```

<a id="sym-1454055"></a>

## ULandscapeSplineControlPoint::SupportsForeignSplineMesh

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 2004 · function

```
bool ULandscapeSplineControlPoint::SupportsForeignSplineMesh() const
```

AST · строки 2004–2008

```
2006 Объявляет — ULandscapeSplinesComponent* SplineComponent = GetOuterSafe();
2007 Возвращает bPlaceSplineMeshesInStreamingLevels && SplineComponent && SplineComponent->GetSplineOwner()->SupportsForeignSplineMesh()
```

<a id="sym-1454056"></a>

## ULandscapeSplineControlPoint::GetBestConnectionTo

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 2010 · function

```
FName ULandscapeSplineControlPoint::GetBestConnectionTo(FVector Destination) const
```

AST · строки 2010–2043

```
2012 Объявляет — FName BestSocket = NAME_None;
2013 Объявляет — double BestScore = -DBL_MAX;
2015 Если (Mesh != nullptr)
2017   Перебор — for (const UStaticMeshSocket* Socket : Mesh->Sockets)
2019     Объявляет — FTransform SocketTransform = FTransform(Socket->RelativeRotation, Socket->RelativeLocation) * FTransform(Rotation, Location, MeshScale);
2020     Объявляет — FVector SocketLocation = SocketTransform.GetTranslation();
2021     Объявляет — FRotator SocketRotation = SocketTransform.GetRotation().Rotator();
2023     Объявляет — const double DistanceToCP = (Destination - Location).Size();
2026     Объявляет — const FVector SocketDelta = Destination - SocketLocation;
2027     Объявляет — const double DistanceToSocket = SocketDelta.Size();
2030     Объявляет — const double DirectionWeight = FMath::Abs(FVector::DotProduct(SocketDelta, SocketRotation.Vector()));
2032     Объявляет — const double Score = (DistanceToCP - DistanceToSocket) * DirectionWeight;
2034     Если (Score > BestScore)
2036       Записывает в BestSocket значение Socket->SocketName
2037       Записывает в BestScore значение Score
2042 Возвращает BestSocket
```

<a id="sym-1454057"></a>

## ULandscapeSplineControlPoint::GetConnectionLocalLocationAndRotation

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 2045 · function

```
void ULandscapeSplineControlPoint::GetConnectionLocalLocationAndRotation(FName SocketName,OUT FVector & OutLocation,OUT FRotator & OutRotation) const
```

AST · строки 2045–2059

```
2047 Записывает в OutLocation значение FVector::ZeroVector
2048 Записывает в OutRotation значение FRotator::ZeroRotator
2050 Если (Mesh != nullptr)
2052   Объявляет — const UStaticMeshSocket* Socket = Mesh->FindSocket(SocketName);
2053   Если (Socket != nullptr)
2055     Записывает в OutLocation значение Socket->RelativeLocation
2056     Записывает в OutRotation значение Socket->RelativeRotation
```

<a id="sym-1454058"></a>

## ULandscapeSplineControlPoint::GetConnectionLocationAndRotation

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 2061 · function

```
void ULandscapeSplineControlPoint::GetConnectionLocationAndRotation(FName SocketName,OUT FVector & OutLocation,OUT FRotator & OutRotation) const
```

AST · строки 2061–2076

```
2063 Записывает в OutLocation значение Location
2064 Записывает в OutRotation значение Rotation
2066 Если (Mesh != nullptr)
2068   Объявляет — const UStaticMeshSocket* Socket = Mesh->FindSocket(SocketName);
2069   Если (Socket != nullptr)
2071     Объявляет — FTransform SocketTransform = FTransform(Socket->RelativeRotation, Socket->RelativeLocation) * FTransform(Rotation, Location, MeshScale);
2072     Записывает в OutLocation значение SocketTransform.GetTranslation()
2073     Записывает в OutRotation значение SocketTransform.GetRotation().Rotator().GetNormalized()
```

<a id="sym-1454059"></a>

## ULandscapeSplineControlPoint::SetSplineSelected

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 2078 · function

```
void ULandscapeSplineControlPoint::SetSplineSelected(bool bInSelected)
```

AST · строки 2078–2092

```
2080 Если (bSelected == bInSelected)
2082   Завершает вызов без значения
2084 Записывает в bSelected значение bInSelected
2085 Объявляет — ULandscapeSplinesComponent* SplineComponent = GetOuterSafe();
2086 Если (SplineComponent)
2088   Вызывает SplineComponent->MarkRenderStateDirty()
2091 Вызывает UpdateSplineMeshSelectionState()
```

<a id="sym-1454060"></a>

## ULandscapeSplineControlPoint::AutoCalcRotation

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 2094 · function

```
void ULandscapeSplineControlPoint::AutoCalcRotation(bool bAlwaysRotateForward)
```

AST · строки 2094–2180

```
2096 Вызывает Modify()
2099 Если (bAlwaysRotateForward && ConnectedSegments.Num() == 2)
2101   Объявляет — const FLandscapeSplineSegmentConnection& Near0 = ConnectedSegments[0].GetNearConnection();
2102   Объявляет — const FLandscapeSplineSegmentConnection& Far0 = ConnectedSegments[0].GetFarConnection();
2106   Объявляет — FVector StartLocation0;
2106   Объявляет — FRotator StartRotation0;
2107   Вызывает this->GetConnectionLocationAndRotation(Near0.SocketName, StartLocation0, StartRotation0)
2108   Объявляет — FVector EndLocation0;
2108   Объявляет — FRotator EndRotation0;
2109   Вызывает Far0.ControlPoint->GetConnectionLocationAndRotation(Far0.SocketName, EndLocation0, EndRotation0)
2110   Объявляет — const FVector DesiredDirection0 = (EndLocation0 - StartLocation0);
2112   Объявляет — const FLandscapeSplineSegmentConnection& Near1 = ConnectedSegments[1].GetNearConnection();
2113   Объявляет — const FLandscapeSplineSegmentConnection& Far1 = ConnectedSegments[1].GetFarConnection();
2114   Объявляет — FVector StartLocation1;
2114   Объявляет — FRotator StartRotation1;
2115   Вызывает this->GetConnectionLocationAndRotation(Near1.SocketName, StartLocation1, StartRotation1)
2116   Объявляет — FVector EndLocation1;
2116   Объявляет — FRotator EndRotation1;
2117   Вызывает Far1.ControlPoint->GetConnectionLocationAndRotation(Far1.SocketName, EndLocation1, EndRotation1)
2118   Объявляет — const FVector DesiredDirection1 = (EndLocation1 - StartLocation1);
2121   Объявляет — FRotator Rot0 = DesiredDirection0.Rotation();
2122   Объявляет — FRotator Rot1 = (-DesiredDirection1).Rotation();
2125   Объявляет — FRotator DesiredRot = FQuat::Slerp(Rot0.Quaternion(), Rot1.Quaternion(), 0.5).Rotator();
2128   Записывает в DesiredRot.Pitch значение (Rot0.Pitch + Rot1.Pitch) * 0.5
2131   Объявляет — FVector StartLocalLocation;
2131   Объявляет — FRotator StartLocalRotation;
2132   Вызывает this->GetConnectionLocalLocationAndRotation(Near0.SocketName, StartLocalLocation, StartLocalRotation)
2133   Объявляет — FQuat SocketLocalRotation = StartLocalRotation.Quaternion();
2134   Если (FMath::Sign(Near0.TangentLen) < 0)
2136     Записывает в SocketLocalRotation значение SocketLocalRotation * FRotator(0, 180, 0).Quaternion()
2139   Объявляет — FQuat LocalQuat = DesiredRot.Quaternion() * SocketLocalRotation.Inverse();
2140   Записывает в Rotation значение LocalQuat.Rotator().GetNormalized()
2142   Вызывает AutoFlipTangents()
2144   Завершает вызов без значения
2147 Объявляет — FRotator Delta = FRotator::ZeroRotator;
2150 Перебор — for (const FLandscapeSplineConnection& Connection : ConnectedSegments)
2153   Объявляет — FVector StartLocation;
2153   Объявляет — FRotator StartRotation;
2154   Вызывает this->GetConnectionLocationAndRotation(Connection.GetNearConnection().SocketName, StartLocation, StartRotation)
2155   Объявляет — FVector StartLocalLocation;
2155   Объявляет — FRotator StartLocalRotation;
2156   Вызывает this->GetConnectionLocalLocationAndRotation(Connection.GetNearConnection().SocketName, StartLocalLocation, StartLocalRotation)
2157   Объявляет — FVector EndLocation;
2157   Объявляет — FRotator EndRotation;
2158   Вызывает Connection.GetFarConnection().ControlPoint->GetConnectionLocationAndRotation(Connection.GetFarConnection().SocketName, EndLocation, EndRotation)
2162   Объявляет — FQuat SocketLocalRotation = StartLocalRotation.Quaternion();
2163   Если (FMath::Sign(Connection.GetNearConnection().TangentLen) < 0)
2165     Записывает в SocketLocalRotation значение SocketLocalRotation * FRotator(0, 180, 0).Quaternion()
2167   Объявляет — const FVector DesiredDirection = (EndLocation - StartLocation);
2168   Объявляет — const FQuat DesiredSocketRotation = DesiredDirection.Rotation().Quaternion();
2169   Объявляет — const FRotator DesiredRotation = (DesiredSocketRotation * SocketLocalRotation.Inverse()).Rotator().GetNormalized();
2170   Объявляет — const FRotator DesiredRotationDelta = (DesiredRotation - Rotation).GetNormalized();
2172   Обновляет Delta операцией += с DesiredRotationDelta
2176 Обновляет Delta операцией *= с 1.0f / ConnectedSegments.Num()
2179 Записывает в Rotation значение (Rotation + Delta).GetNormalized()
```

<a id="sym-1454061"></a>

## ULandscapeSplineControlPoint::AutoFlipTangents

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 2182 · function

```
void ULandscapeSplineControlPoint::AutoFlipTangents()
```

AST · строки 2182–2188

```
2184 Перебор — for (const FLandscapeSplineConnection& Connection : ConnectedSegments)
2186   Вызывает Connection.Segment->AutoFlipTangents()
```

<a id="sym-1454062"></a>

## ULandscapeSplineControlPoint::AutoSetConnections

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 2190 · function

```
void ULandscapeSplineControlPoint::AutoSetConnections(bool bIncludingValid)
```

AST · строки 2190–2219

```
2192 Перебор — for (const FLandscapeSplineConnection& Connection : ConnectedSegments)
2194   Объявляет — FLandscapeSplineSegmentConnection& NearConnection = Connection.GetNearConnection();
2195   Если (bIncludingValid || (Mesh != nullptr && Mesh->FindSocket(NearConnection.SocketName) == nullptr) || (Mesh == nullptr && NearConnection.SocketName != NAME_None))
2199     Объявляет — FLandscapeSplineSegmentConnection& FarConnection = Connection.GetFarConnection();
2200     Объявляет — FVector EndLocation;
2200     Объявляет — FRotator EndRotation;
2201     Вызывает FarConnection.ControlPoint->GetConnectionLocationAndRotation(FarConnection.SocketName, EndLocation, EndRotation)
2203     Записывает в NearConnection.SocketName значение GetBestConnectionTo(EndLocation)
2204     Записывает в NearConnection.TangentLen значение FMath::Abs(NearConnection.TangentLen)
2207     Если (NearConnection.SocketName == NAME_None)
2209       Объявляет — FVector StartLocation;
2209       Объявляет — FRotator StartRotation;
2210       Вызывает NearConnection.ControlPoint->GetConnectionLocationAndRotation(NearConnection.SocketName, StartLocation, StartRotation)
2212       Если (FVector::DotProduct((EndLocation - StartLocation).GetSafeNormal(), StartRotation.Vector()) < 0)
2214         Записывает в NearConnection.TangentLen значение -NearConnection.TangentLen
```

<a id="sym-1454063"></a>

## ULandscapeSplineControlPoint::GetForeignMeshComponents

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 2223 · function

```
TMap<ULandscapeSplinesComponent *,UControlPointMeshComponent * > ULandscapeSplineControlPoint::GetForeignMeshComponents()
```

AST · строки 2223–2247

```
2225 Объявляет — TMap<ULandscapeSplinesComponent*, UControlPointMeshComponent*> ForeignMeshComponentsMap;
2227 Объявляет — ULandscapeSplinesComponent* OuterSplines = GetOuterSafe();
2228 Если (OuterSplines)
2230   Объявляет — TArray<ULandscapeSplinesComponent*> SplineComponents = OuterSplines->GetAllStreamingSplinesComponents();
2232   Перебор — for (ULandscapeSplinesComponent* SplineComponent : SplineComponents)
2234     Если (SplineComponent != OuterSplines)
2236       Объявляет — auto* ForeignMeshComponent = SplineComponent->GetForeignMeshComponent(this);
2237       Если (ForeignMeshComponent)
2239         Вызывает ForeignMeshComponent->Modify(false)
2240         Вызывает ForeignMeshComponentsMap.Add(SplineComponent, ForeignMeshComponent)
2246 Возвращает ForeignMeshComponentsMap
```

<a id="sym-1454064"></a>

## ULandscapeSplineControlPoint::UpdateSplinePoints

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 2249 · function

```
void ULandscapeSplineControlPoint::UpdateSplinePoints(bool bUpdateCollision,bool bUpdateAttachedSegments,bool bUpdateMeshLevel)
```

AST · строки 2249–2602

```
2251 Вызывает Modify()
2253 Объявляет — ULandscapeSplinesComponent* OuterSplines = GetOuterChecked();
2255 Объявляет — auto ForeignMeshComponentsMap = GetForeignMeshComponents();
2257 Записывает в ModificationKey значение FGuid::NewGuid()
2259 Записывает в ForeignWorld значение nullptr
2261 Объявляет — UControlPointMeshComponent* MeshComponent = LocalMeshComponent;
2262 Объявляет — ULandscapeSplinesComponent* MeshComponentOuterSplines = OuterSplines;
2264 Если (Mesh != nullptr)
2267   Если (SupportsForeignSplineMesh())
2269     Записывает в MeshComponentOuterSplines значение OuterSplines->GetStreamingSplinesComponentByLocation(Location)
2271     Если (MeshComponentOuterSplines != OuterSplines)
2273       Записывает в MeshComponent значение MeshComponentOuterSplines->GetForeignMeshComponent(this)
2274       Если (MeshComponent)
2276         Вызывает MeshComponentOuterSplines->Modify()
2277         Вызывает MeshComponentOuterSplines->UpdateModificationKey(this)
2283   Объявляет — bool bComponentNeedsRegistering = false;
2284   Объявляет — bool bUpdateLocalForeign = false;
2285   Если (MeshComponent == nullptr)
2287     Объявляет — AActor* MeshComponentOuterActor = MeshComponentOuterSplines->GetOwner();
2288     Вызывает MeshComponentOuterSplines->Modify()
2289     Вызывает MeshComponentOuterActor->Modify()
2290     Записывает в MeshComponent значение NewObject<UControlPointMeshComponent>(MeshComponentOuterActor, NAME_None, RF_Transactional | RF_TextExportTransient)
2291     Записывает в MeshComponent->bSelected значение bSelected
2292     Вызывает MeshComponent->AttachToComponent(MeshComponentOuterSplines, FAttachmentTransformRules::KeepRelativeTransform)
2293     Записывает в bComponentNeedsRegistering значение true
2294     Записывает в bUpdateLocalForeign значение true
2296   Иначе
2296     Если (bUpdateMeshLevel)
2298       Объявляет — AActor* CurrentMeshComponentOuterActor = MeshComponent->GetTypedOuter<AActor>();
2299       Объявляет — AActor* MeshComponentOuterActor = MeshComponentOuterSplines->GetOwner();
2300       Объявляет — ILandscapeSplineInterface* SplineOwner = Cast<ILandscapeSplineInterface>(MeshComponentOuterActor);
2303       Если (MeshComponentOuterActor != CurrentMeshComponentOuterActor)
2305         Вызывает MeshComponentOuterActor->Modify()
2306         Вызывает CurrentMeshComponentOuterActor->Modify()
2308         Вызывает MeshComponent->Modify()
2309         Вызывает MeshComponent->UnregisterComponent()
2310         Вызывает MeshComponent->DetachFromComponent(FDetachmentTransformRules::KeepWorldTransform)
2311         Вызывает MeshComponent->InvalidateLightingCache()
2312         Вызывает MeshComponent->Rename(nullptr, MeshComponentOuterActor)
2313         Вызывает MeshComponent->AttachToComponent(SplineOwner->GetSplinesComponent(), FAttachmentTransformRules::KeepWorldTransform)
2314         Записывает в bComponentNeedsRegistering значение true
2315         Записывает в bUpdateLocalForeign значение true
2320   Если (bUpdateLocalForeign)
2322     Если (MeshComponentOuterSplines == OuterSplines)
2324       Объявляет — UObject*& ValueRef = MeshComponentOuterSplines->MeshComponentLocalOwnersMap.FindOrAdd(MeshComponent);
2325       Записывает в ValueRef значение this
2326       Записывает в LocalMeshComponent значение MeshComponent
2328     Иначе
2330       Вызывает MeshComponentOuterSplines->AddForeignMeshComponent(this, MeshComponent)
2335   Если (MeshComponent && MeshComponentOuterSplines != OuterSplines)
2337     Записывает в ForeignWorld значение MeshComponentOuterSplines->GetTypedOuter<UWorld>()
2340   Объявляет — FVector MeshLocation = Location;
2341   Объявляет — FRotator MeshRotation = Rotation;
2342   Если (MeshComponentOuterSplines != OuterSplines)
2344     Объявляет — const FTransform RelativeTransform = OuterSplines->GetComponentTransform().GetRelativeTransform(MeshComponentOuterSplines->GetComponentTransform());
2345     Записывает в MeshLocation значение RelativeTransform.TransformPosition(MeshLocation)
2348   Объявляет — const float LocationErrorTolerance = 0.01f;
2349   Если (!MeshComponent->GetRelativeLocation().Equals(MeshLocation, LocationErrorTolerance) || !MeshComponent->GetRelativeRotation().Equals(MeshRotation) || !MeshComponent->GetRelativeScale3D().Equals(MeshScale))
2353     Вызывает MeshComponent->Modify()
2354     Вызывает MeshComponent->SetRelativeTransform(FTransform(MeshRotation, MeshLocation, MeshScale))
2355     Вызывает MeshComponent->InvalidateLightingCache()
2358   Если (MeshComponent->GetStaticMesh() != Mesh)
2360     Вызывает MeshComponent->Modify()
2361     Вызывает MeshComponent->UnregisterComponent()
2362     Записывает в bComponentNeedsRegistering значение true
2363     Вызывает MeshComponent->SetStaticMesh(Mesh)
2365     Вызывает AutoSetConnections(false)
2368   Если (MeshComponent->OverrideMaterials != MaterialOverrides)
2370     Вызывает MeshComponent->Modify()
2371     Записывает в MeshComponent->OverrideMaterials значение MaterialOverrides
2372     Вызывает MeshComponent->MarkRenderStateDirty()
2373     Если (MeshComponent->BodyInstance.IsValidBodyInstance())
2375       Вызывает MeshComponent->BodyInstance.UpdatePhysicalMaterials()
2379   Если (MeshComponent->TranslucencySortPriority != TranslucencySortPriority)
2381     Вызывает MeshComponent->Modify()
2382     Записывает в MeshComponent->TranslucencySortPriority значение TranslucencySortPriority
2383     Вызывает MeshComponent->MarkRenderStateDirty()
2386   Если (MeshComponent->bHiddenInGame != bHiddenInGame)
2388     Вызывает MeshComponent->Modify()
2389     Вызывает MeshComponent->SetHiddenInGame(bHiddenInGame)
2392   Если (UBodySetup* BodySetup = MeshComponent->GetBodySetup())
2394     Записывает в BodySetup->bNeverNeedsCookedCollisionData значение bHiddenInGame
2397   Если (MeshComponent->LDMaxDrawDistance != LDMaxDrawDistance)
2399     Вызывает MeshComponent->Modify()
2400     Записывает в MeshComponent->LDMaxDrawDistance значение LDMaxDrawDistance
2401     Записывает в MeshComponent->CachedMaxDrawDistance значение 0
2402     Вызывает MeshComponent->MarkRenderStateDirty()
2405   Ветка препроцессора — #if WITH_EDITORONLY_DATA
2406     Если (MeshComponent->BodyInstance.GetCollisionProfileName() != BodyInstance.GetCollisionProfileName())
2408       Вызывает MeshComponent->Modify()
2409       Записывает в MeshComponent->BodyInstance значение BodyInstance
2410       Вызывает MeshComponent->RecreatePhysicsState()
2411       Вызывает MeshComponent->MarkRenderStateDirty()
2415   Если (MeshComponent->CastShadow != bCastShadow)
2417     Вызывает MeshComponent->Modify()
2418     Вызывает MeshComponent->SetCastShadow(bCastShadow)
2421   Если (MeshComponent->RuntimeVirtualTextures != RuntimeVirtualTextures)
2423     Вызывает MeshComponent->Modify()
2424     Записывает в MeshComponent->RuntimeVirtualTextures значение RuntimeVirtualTextures
2425     Вызывает MeshComponent->MarkRenderStateDirty()
2428   Если (MeshComponent->VirtualTextureLodBias != VirtualTextureLodBias)
2430     Вызывает MeshComponent->Modify()
2431     Записывает в MeshComponent->VirtualTextureLodBias значение static_cast<int8>(VirtualTextureLodBias)
2432     Вызывает MeshComponent->MarkRenderStateDirty()
2435   Если (MeshComponent->VirtualTextureCullMips != VirtualTextureCullMips)
2437     Вызывает MeshComponent->Modify()
2438     Записывает в MeshComponent->VirtualTextureCullMips значение static_cast<int8>(VirtualTextureCullMips)
2439     Вызывает MeshComponent->MarkRenderStateDirty()
2442   Если (MeshComponent->VirtualTextureMainPassMaxDrawDistance != VirtualTextureMainPassMaxDrawDistance)
2444     Вызывает MeshComponent->Modify()
2445     Записывает в MeshComponent->VirtualTextureMainPassMaxDrawDistance значение VirtualTextureMainPassMaxDrawDistance
2446     Вызывает MeshComponent->MarkRenderStateDirty()
2449   Если (MeshComponent->VirtualTextureRenderPassType != VirtualTextureRenderPassType)
2451     Вызывает MeshComponent->Modify()
2452     Записывает в MeshComponent->VirtualTextureRenderPassType значение VirtualTextureRenderPassType
2453     Вызывает MeshComponent->MarkRenderStateDirty()
2456   Если (MeshComponent->bRenderCustomDepth != bRenderCustomDepth)
2458     Вызывает MeshComponent->Modify()
2459     Записывает в MeshComponent->bRenderCustomDepth значение bRenderCustomDepth
2460     Вызывает MeshComponent->MarkRenderStateDirty()
2463   Если (MeshComponent->CustomDepthStencilWriteMask != CustomDepthStencilWriteMask)
2465     Вызывает MeshComponent->Modify()
2466     Записывает в MeshComponent->CustomDepthStencilWriteMask значение CustomDepthStencilWriteMask
2467     Вызывает MeshComponent->MarkRenderStateDirty()
2470   Если (MeshComponent->CustomDepthStencilValue != CustomDepthStencilValue)
2472     Вызывает MeshComponent->Modify()
2473     Записывает в MeshComponent->CustomDepthStencilValue значение CustomDepthStencilValue
2474     Вызывает MeshComponent->MarkRenderStateDirty()
2477   Если (MeshComponent->HLODLayerOverrideForSplinePartitioning != HLODLayerOverrideForSplinePartitioning)
2479     Вызывает MeshComponent->Modify()
2480     Записывает в MeshComponent->HLODLayerOverrideForSplinePartitioning значение HLODLayerOverrideForSplinePartitioning
2483   Если (bComponentNeedsRegistering)
2485     Вызывает MeshComponent->RegisterComponent()
2488 Иначе
2490   Записывает в MeshComponent значение nullptr
2491   Записывает в ForeignWorld значение nullptr
2493   Вызывает AutoSetConnections(false)
2497 Если (LocalMeshComponent && LocalMeshComponent != MeshComponent)
2499   Вызывает OuterSplines->Modify()
2500   Вызывает LocalMeshComponent->Modify()
2501   Вызывает checkSlow(OuterSplines->MeshComponentLocalOwnersMap.FindRef(LocalMeshComponent) == this)
2502   Вызывает verifySlow(OuterSplines->MeshComponentLocalOwnersMap.Remove(LocalMeshComponent) == 1)
2503   Вызывает LocalMeshComponent->DestroyComponent()
2504   Записывает в LocalMeshComponent значение nullptr
2506 Перебор — for (auto& ForeignMeshComponentsPair : ForeignMeshComponentsMap)
2508   Объявляет — ULandscapeSplinesComponent* ForeignMeshComponentOuterSplines = ForeignMeshComponentsPair.Key;
2509   Объявляет — auto* ForeignMeshComponent = ForeignMeshComponentsPair.Value;
2510   Если (ForeignMeshComponent != MeshComponent)
2512     Вызывает ForeignMeshComponentOuterSplines->Modify()
2513     Вызывает ForeignMeshComponent->Modify()
2514     Вызывает ForeignMeshComponentOuterSplines->RemoveForeignMeshComponent(this, ForeignMeshComponent)
2515     Вызывает ForeignMeshComponent->DestroyComponent()
2518 Вызывает ForeignMeshComponentsMap.Empty()
2520 Объявляет — const float LeftSideFalloff = LeftSideFalloffFactor * SideFalloff;
2521 Объявляет — const float RightSideFalloff = RightSideFalloffFactor * SideFalloff;
2522 Объявляет — const float LeftSideLayerFalloff = LeftSideLayerFalloffFactor * SideFalloff;
2523 Объявляет — const float RightSideLayerFalloff = RightSideLayerFalloffFactor * SideFalloff;
2524 Объявляет — const float LayerWidth = Width * LayerWidthRatio;
2527 Если (Mesh != nullptr)
2529   Вызывает Points.Reset(ConnectedSegments.Num())
2531   Перебор — for (const FLandscapeSplineConnection& Connection : ConnectedSegments)
2533     Объявляет — FVector StartLocation;
2533     Объявляет — FRotator StartRotation;
2534     Вызывает GetConnectionLocationAndRotation(Connection.GetNearConnection().SocketName, StartLocation, StartRotation)
2536     Объявляет — const double Roll = FMath::DegreesToRadians(StartRotation.Roll);
2537     Объявляет — const FVector Tangent = StartRotation.Vector();
2538     Объявляет — const FVector BiNormal = FQuat(Tangent, -Roll).RotateVector((Tangent ^ FVector(0, 0, -1)).GetSafeNormal());
2539     Объявляет — const FVector LeftPos = StartLocation - BiNormal * Width;
2540     Объявляет — const FVector RightPos = StartLocation + BiNormal * Width;
2541     Объявляет — const FVector FalloffLeftPos = StartLocation - BiNormal * (Width + LeftSideFalloff);
2542     Объявляет — const FVector FalloffRightPos = StartLocation + BiNormal * (Width + RightSideFalloff);
2544     Объявляет — const FVector LayerLeftPos = StartLocation - BiNormal * LayerWidth;
2545     Объявляет — const FVector LayerRightPos = StartLocation + BiNormal * LayerWidth;
2546     Объявляет — const FVector LayerFalloffLeftPos = StartLocation - BiNormal * (LayerWidth + LeftSideLayerFalloff);
2547     Объявляет — const FVector LayerFalloffRightPos = StartLocation + BiNormal * (LayerWidth + RightSideLayerFalloff);
2549     Вызывает Points.Emplace(StartLocation, LeftPos, RightPos, FalloffLeftPos, FalloffRightPos, LayerLeftPos, LayerRightPos, LayerFalloffLeftPos, LayerFalloffRightPos, 1.0f)
2552   Объявляет — const FVector CPLocation = Location;
2553   Вызывает Points.Sort([&CPLocation](const FLandscapeSplineInterpPoint& x, const FLandscapeSplineInterpPoint& y){return (x.Center - CPLocation).Rotation().Yaw < (y.Center - CPLocation).Rotation().Yaw;})
2555 Иначе
2557   Вызывает Points.Reset(1)
2559   Объявляет — FVector StartLocation;
2559   Объявляет — FRotator StartRotation;
2560   Вызывает GetConnectionLocationAndRotation(NAME_None, StartLocation, StartRotation)
2562   Объявляет — const double Roll = FMath::DegreesToRadians(StartRotation.Roll);
2563   Объявляет — const FVector Tangent = StartRotation.Vector();
2564   Объявляет — const FVector BiNormal = FQuat(Tangent, -Roll).RotateVector((Tangent ^ FVector(0, 0, -1)).GetSafeNormal());
2565   Объявляет — const FVector LeftPos = StartLocation - BiNormal * Width;
2566   Объявляет — const FVector RightPos = StartLocation + BiNormal * Width;
2567   Объявляет — const FVector FalloffLeftPos = StartLocation - BiNormal * (Width + LeftSideFalloff);
2568   Объявляет — const FVector FalloffRightPos = StartLocation + BiNormal * (Width + RightSideFalloff);
2570   Объявляет — const FVector LayerLeftPos = StartLocation - BiNormal * LayerWidth;
2571   Объявляет — const FVector LayerRightPos = StartLocation + BiNormal * LayerWidth;
2572   Объявляет — const FVector LayerFalloffLeftPos = StartLocation - BiNormal * (LayerWidth + LeftSideLayerFalloff);
2573   Объявляет — const FVector LayerFalloffRightPos = StartLocation + BiNormal * (LayerWidth + RightSideLayerFalloff);
2575   Вызывает Points.Emplace(StartLocation, LeftPos, RightPos, FalloffLeftPos, FalloffRightPos, LayerLeftPos, LayerRightPos, LayerFalloffLeftPos, LayerFalloffRightPos, 1.0f)
2579 Записывает в Bounds значение FBox(ForceInit)
2582 Объявляет — float SpriteScale = FMath::Clamp<float>(Width != 0 ? Width / 2 : SideFalloff / 4, 10, 1000);
2583 Обновляет Bounds операцией += с Location + FVector(0, 0, 0.75f * SpriteScale)
2584 Записывает в Bounds значение Bounds.ExpandBy(SpriteScale)
2587 Перебор — for (const FLandscapeSplineInterpPoint& Point : Points)
2589   Обновляет Bounds операцией += с Point.FalloffLeft
2590   Обновляет Bounds операцией += с Point.FalloffRight
2593 Вызывает OuterSplines->MarkRenderStateDirty()
2595 Если (bUpdateAttachedSegments)
2597   Перебор — for (const FLandscapeSplineConnection& Connection : ConnectedSegments)
2599     Вызывает Connection.Segment->UpdateSplinePoints(bUpdateCollision)
```

<a id="sym-1454065"></a>

## ULandscapeSplineControlPoint::UpdateSplinePoints::__anon40f6fd560502

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 2553 · function

```
ULandscapeSplineControlPoint::UpdateSplinePoints::__anon40f6fd560502(const FLandscapeSplineInterpPoint& x, const FLandscapeSplineInterpPoint& y)
```

Лямбда AST · строки 2553–2553

```
2553 Захват лямбды — [&CPLocation]
2553 Возвращает (x.Center - CPLocation).Rotation().Yaw < (y.Center - CPLocation).Rotation().Yaw
```

<a id="sym-1454066"></a>

## ULandscapeSplineControlPoint::UpdateSplineMeshSelectionState

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 2604 · function

```
void ULandscapeSplineControlPoint::UpdateSplineMeshSelectionState()
```

AST · строки 2604–2620

```
2606 Если (LocalMeshComponent != nullptr)
2608   Записывает в LocalMeshComponent->bSelected значение bSelected
2609   Вызывает LocalMeshComponent->PushSelectionToProxy()
2612 Объявляет — auto ForeignMeshComponentsMap = GetForeignMeshComponents();
2613 Перебор — for (auto& ForeignMeshComponentsPair : ForeignMeshComponentsMap)
2615   Объявляет — ULandscapeSplinesComponent* MeshComponentOuterSplines = ForeignMeshComponentsPair.Key;
2616   Объявляет — auto* MeshComponent = ForeignMeshComponentsPair.Value;
2617   Записывает в MeshComponent->bSelected значение bSelected
2618   Вызывает MeshComponent->PushSelectionToProxy()
```

<a id="sym-1454067"></a>

## ULandscapeSplineControlPoint::DeleteSplinePoints

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 2622 · function

```
void ULandscapeSplineControlPoint::DeleteSplinePoints()
```

AST · строки 2622–2659

```
2624 Вызывает Modify()
2626 Объявляет — ULandscapeSplinesComponent* OuterSplines = GetOuterChecked();
2627 Вызывает UE_LOGF(LogLandscape, Verbose, "ULandscapeSplineControlPoint::DeleteSplinePoints removing %ls from spline actor %ls", *GetName(), *OuterSplines->GetOwner()->GetActorNameOrLabel())
2629 Вызывает Points.Reset()
2630 Записывает в Bounds значение FBox(ForceInit)
2635 Вызывает Rename(nullptr, GetTransientPackage())
2637 Вызывает OuterSplines->MarkRenderStateDirty()
2639 Если (LocalMeshComponent != nullptr)
2641   Вызывает OuterSplines->Modify()
2642   Вызывает LocalMeshComponent->Modify()
2643   Вызывает checkSlow(OuterSplines->MeshComponentLocalOwnersMap.FindRef(LocalMeshComponent) == this)
2644   Вызывает verifySlow(OuterSplines->MeshComponentLocalOwnersMap.Remove(LocalMeshComponent) == 1)
2645   Вызывает LocalMeshComponent->DestroyComponent()
2646   Записывает в LocalMeshComponent значение nullptr
2649 Объявляет — auto ForeignMeshComponentsMap = GetForeignMeshComponents();
2650 Перебор — for (auto& ForeignMeshComponentsPair : ForeignMeshComponentsMap)
2652   Объявляет — ULandscapeSplinesComponent* MeshComponentOuterSplines = ForeignMeshComponentsPair.Key;
2653   Вызывает MeshComponentOuterSplines->Modify()
2654   Объявляет — auto* MeshComponent = ForeignMeshComponentsPair.Value;
2655   Вызывает MeshComponent->Modify()
2656   Вызывает MeshComponentOuterSplines->RemoveForeignMeshComponent(this, MeshComponent)
2657   Вызывает MeshComponent->DestroyComponent()
```

<a id="sym-1454068"></a>

## ULandscapeSplineControlPoint::GetCollisionProfileName

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 2661 · function

```
FName ULandscapeSplineControlPoint::GetCollisionProfileName() const
```

AST · строки 2661–2668

```
2663 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2664   Возвращает BodyInstance.GetCollisionProfileName()
2665   Ветка препроцессора — #else
2666     Возвращает UCollisionProfile::BlockAll_ProfileName
```

<a id="sym-1454069"></a>

## ULandscapeSplineControlPoint::PostEditUndo

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 2670 · function

```
void ULandscapeSplineControlPoint::PostEditUndo()
```

AST · строки 2670–2685

```
2672 Записывает в bHackIsUndoingSplines значение true
2673 Вызывает Super::PostEditUndo()
2674 Записывает в bHackIsUndoingSplines значение false
2677 Вызывает UpdateSplineMeshSelectionState()
2679 Объявляет — ULandscapeSplinesComponent* SplineComponent = GetOuterSafe();
2680 Если (SplineComponent)
2682   Вызывает SplineComponent->MarkRenderStateDirty()
2683   Вызывает SplineComponent->RequestSplineLayerUpdate()
```

<a id="sym-1454070"></a>

## ULandscapeSplineControlPoint::PostDuplicate

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 2687 · function

```
void ULandscapeSplineControlPoint::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 2687–2710

```
2689 Если (!bDuplicateForPIE)
2692   Если (LocalMeshComponent != nullptr)
2694     Объявляет — ULandscapeSplinesComponent* OuterSplines = GetOuterChecked();
2695     Если (LocalMeshComponent->GetOuter() != OuterSplines->GetOwner())
2697       Записывает в LocalMeshComponent значение nullptr
2699     Иначе
2702       Вызывает OuterSplines->MeshComponentLocalOwnersMap.Add(LocalMeshComponent, this)
2706   Вызывает UpdateSplinePoints()
2709 Вызывает Super::PostDuplicate(bDuplicateForPIE)
```

<a id="sym-1454071"></a>

## ULandscapeSplineControlPoint::PostEditImport

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 2712 · function

```
void ULandscapeSplineControlPoint::PostEditImport()
```

AST · строки 2712–2717

```
2714 Вызывает Super::PostEditImport()
2716 Вызывает GetOuterULandscapeSplinesComponent()->ControlPoints.AddUnique(this)
```

<a id="sym-1454072"></a>

## ULandscapeSplineControlPoint::PostEditChangeProperty

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 2719 · function

```
void ULandscapeSplineControlPoint::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 2719–2745

```
2721 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
2723 Записывает в Width значение FMath::Max(Width, 0.001f)
2724 Записывает в LayerWidthRatio значение FMath::Max(LayerWidthRatio, 0.01f)
2725 Записывает в SideFalloff значение FMath::Max(SideFalloff, 0.0f)
2726 Записывает в LeftSideFalloffFactor значение FMath::Clamp(LeftSideFalloffFactor, 0.0f, 1.0f)
2727 Записывает в RightSideFalloffFactor значение FMath::Clamp(RightSideFalloffFactor, 0.0f, 1.0f)
2728 Записывает в LeftSideLayerFalloffFactor значение FMath::Clamp(LeftSideLayerFalloffFactor, 0.0f, 1.0f)
2729 Записывает в RightSideLayerFalloffFactor значение FMath::Clamp(RightSideLayerFalloffFactor, 0.0f, 1.0f)
2730 Записывает в EndFalloff значение FMath::Max(EndFalloff, 0.0f)
2735 Если (!bHackIsUndoingSplines)
2737   Объявляет — const bool bUpdateCollision = PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive;
2738   Вызывает UpdateSplinePoints(bUpdateCollision)
2741 Если (PropertyChangedEvent.ChangeType == EPropertyChangeType::ValueSet)
2743   Вызывает GetOuterChecked()->RequestSplineLayerUpdate()
```

<a id="sym-1454073"></a>

## ULandscapeSplineSegment::ULandscapeSplineSegment

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 2751 · function

```
ULandscapeSplineSegment::ULandscapeSplineSegment(const FObjectInitializer & ObjectInitializer)
```

AST · строки 2751–2783

```
2752 Инициализирует — : Super(ObjectInitializer)
2755 Записывает в Connections[0].ControlPoint значение nullptr
2756 Записывает в Connections[0].TangentLen значение 0
2757 Записывает в Connections[1].ControlPoint значение nullptr
2758 Записывает в Connections[1].TangentLen значение 0
2760 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2761   Записывает в LayerName значение NAME_None
2762   Записывает в bRaiseTerrain значение true
2763   Записывает в bLowerTerrain значение true
2766   Вызывает SplineMeshes.Empty()
2767   Записывает в LDMaxDrawDistance значение 0
2768   Записывает в bHiddenInGame значение false
2769   Записывает в TranslucencySortPriority значение 0
2770   Записывает в bPlaceSplineMeshesInStreamingLevels значение true
2771   Записывает в bCastShadow значение true
2773   Записывает в bRenderCustomDepth значение false
2774   Записывает в CustomDepthStencilWriteMask значение ERendererStencilMask::ERSM_Default
2775   Записывает в CustomDepthStencilValue значение 0
2777   Записывает в bEnableCollision_DEPRECATED значение true
2778   Вызывает BodyInstance.SetCollisionProfileName(UCollisionProfile::BlockAll_ProfileName)
2781   Записывает в bSelected значение false
```

<a id="sym-1454074"></a>

## ULandscapeSplineSegment::PostInitProperties

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 2785 · function

```
void ULandscapeSplineSegment::PostInitProperties()
```

AST · строки 2785–2797

```
2787 Вызывает Super::PostInitProperties()
2789 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2790   Если (!HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad) && !HasAnyInternalFlags(EInternalObjectFlags_AsyncLoading))
2794     Записывает в RandomSeed значение FMath::Rand()
```

<a id="sym-1454075"></a>

## ULandscapeSplineSegment::Serialize

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 2799 · function

```
void ULandscapeSplineSegment::Serialize(FArchive & Ar)
```

AST · строки 2799–2855

```
2801 Вызывает Super::Serialize(Ar)
2803 Вызывает Ar.UsingCustomVersion(FLandscapeCustomVersion::GUID)
2804 Вызывает Ar.UsingCustomVersion(FFortniteReleaseBranchCustomObjectVersion::GUID)
2806 Ветка препроцессора — #if WITH_EDITOR
2807   Если (Ar.UEVer() < VER_UE4_SPLINE_MESH_ORIENTATION)
2809     Перебор — for (FLandscapeSplineMeshEntry& MeshEntry : SplineMeshes)
2811       Выбор ветви — switch (MeshEntry.Orientation_DEPRECATED)
2813         Ветка LSMO_XUp
2814           Записывает в MeshEntry.ForwardAxis значение ESplineMeshAxis::Z
2815           Записывает в MeshEntry.UpAxis значение ESplineMeshAxis::X
2816           Выходит из ближайшего цикла или switch — break;
2817         Ветка LSMO_YUp
2818           Записывает в MeshEntry.ForwardAxis значение ESplineMeshAxis::Z
2819           Записывает в MeshEntry.UpAxis значение ESplineMeshAxis::Y
2820           Выходит из ближайшего цикла или switch — break;
2825   Если (Ar.UEVer() < VER_UE4_LANDSCAPE_SPLINE_CROSS_LEVEL_MESHES)
2827     Записывает в bPlaceSplineMeshesInStreamingLevels значение false
2831 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2832   Если (Ar.IsLoading() && Ar.CustomVer(FLandscapeCustomVersion::GUID) < FLandscapeCustomVersion::AddingBodyInstanceToSplinesElements)
2834     Вызывает BodyInstance.SetCollisionProfileName(bEnableCollision_DEPRECATED ? UCollisionProfile::BlockAll_ProfileName : UCollisionProfile::NoCollision_ProfileName)
2837   Если (Ar.IsLoading() && Ar.CustomVer(FLandscapeCustomVersion::GUID) < FLandscapeCustomVersion::AddSplineLayerFalloff)
2839     Перебор — for (FLandscapeSplineInterpPoint& Point : Points)
2841       Записывает в Point.LayerFalloffLeft значение Point.FalloffLeft
2842       Записывает в Point.LayerFalloffRight значение Point.FalloffRight
2846   Если (Ar.IsLoading() && Ar.CustomVer(FLandscapeCustomVersion::GUID) < FLandscapeCustomVersion::AddSplineLayerWidth)
2848     Перебор — for (FLandscapeSplineInterpPoint& Point : Points)
2850       Записывает в Point.LayerLeft значение Point.Left
2851       Записывает в Point.LayerRight значение Point.Right
```

<a id="sym-1454076"></a>

## ULandscapeSplineSegment::PostLoad

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 2857 · function

```
void ULandscapeSplineSegment::PostLoad()
```

AST · строки 2857–2969

```
2859 Вызывает Super::PostLoad()
2861 Ветка препроцессора — #if WITH_EDITOR
2862   Если (GIsEditor)
2864     Если (GetLinkerUEVersion() < VER_UE4_ADDED_LANDSCAPE_SPLINE_EDITOR_MESH && LocalMeshComponents.Num() == 0)
2867       Вызывает UpdateSplinePoints()
2872     Объявляет — ULandscapeSplinesComponent* OuterSplines = GetOuterULandscapeSplinesComponent();
2873     Если (OuterSplines->SplineEditorMesh != nullptr)
2875       Перебор — for (auto& LocalMeshComponent : LocalMeshComponents)
2877         Если (LocalMeshComponent->GetStaticMesh() == nullptr || LocalMeshComponent->GetStaticMesh() == OuterSplines->SplineEditorMesh)
2879           Вызывает LocalMeshComponent->ConditionalPostLoad()
2881           Если (LocalMeshComponent->GetStaticMesh() == nullptr)
2883             Вызывает LocalMeshComponent->SetStaticMesh(OuterSplines->SplineEditorMesh)
2886           Вызывает LocalMeshComponent->SetHiddenInGame(true)
2887           Вызывает LocalMeshComponent->SetVisibility(OuterSplines->bShowSplineEditorMesh)
2888           Вызывает LocalMeshComponent->BodyInstance.SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
2893     Перебор — for (auto& LocalMeshComponent : LocalMeshComponents)
2895       Вызывает OuterSplines->MeshComponentLocalOwnersMap.Add(LocalMeshComponent, this)
2899   Если (GetLinkerUEVersion() < VER_UE4_LANDSCAPE_SPLINE_CROSS_LEVEL_MESHES)
2902     Перебор — for (auto& LocalMeshComponent : LocalMeshComponents) // ForeignMeshComponents didn't exist yet
2904       Вызывает UpdateMeshCollisionProfile(LocalMeshComponent)
2905       Вызывает LocalMeshComponent->SetFlags(RF_TextExportTransient)
2909   Если (GIsEditor && ((GetLinkerCustomVersion(FLandscapeCustomVersion::GUID) < FLandscapeCustomVersion::AddingBodyInstanceToSplinesElements) || (GetLinkerCustomVersion(FFortniteReleaseBranchCustomObjectVersion::GUID) < FFortniteReleaseBranchCustomObjectVersion::RemoveUselessLandscapeMeshesCookedCollisionData)))
2913     Объявляет — ULandscapeSplinesComponent* OuterSplines = GetOuterULandscapeSplinesComponent();
2915     Объявляет — auto ForeignMeshComponentsMap = GetForeignMeshComponents();
2917     Перебор — for (auto& ForeignMeshComponentsPair : ForeignMeshComponentsMap)
2919       Перебор — for (auto* ForeignMeshComponent : ForeignMeshComponentsPair.Value)
2921         Объявляет — const bool bUsingEditorMesh = OuterSplines->IsUsingEditorMesh(ForeignMeshComponent);
2923         Если (!bUsingEditorMesh)
2925           Записывает в ForeignMeshComponent->BodyInstance значение BodyInstance
2927         Иначе
2929           Вызывает ForeignMeshComponent->SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
2933         Вызывает ForeignMeshComponent->SetbNeverNeedsCookedCollisionData(bUsingEditorMesh)
2937     Перебор — for (auto& LocalMeshComponent : LocalMeshComponents)
2939       Если (LocalMeshComponent != nullptr)
2941         Объявляет — const bool bUsingEditorMesh = OuterSplines->IsUsingEditorMesh(LocalMeshComponent);
2943         Если (!bUsingEditorMesh)
2945           Записывает в LocalMeshComponent->BodyInstance значение BodyInstance
2947         Иначе
2949           Вызывает LocalMeshComponent->SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
2953         Вызывает LocalMeshComponent->SetbNeverNeedsCookedCollisionData(bUsingEditorMesh)
2961 Если (SplinesAlwaysUseBlockAll)
2963   Перебор — for (auto& LocalMeshComponent : LocalMeshComponents)
2965     Вызывает UpdateMeshCollisionProfile(LocalMeshComponent)
2966     Вызывает LocalMeshComponent->Modify()
```

<a id="sym-1454077"></a>

## ULandscapeSplineSegment::UpdateMeshCollisionProfile

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 2971 · function

```
void ULandscapeSplineSegment::UpdateMeshCollisionProfile(USplineMeshComponent * MeshComponent)
```

AST · строки 2971–2990

```
2973 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2974   Объявляет — ULandscapeSplinesComponent* OuterSplines = GetOuterChecked();
2975   Объявляет — const bool bUsingEditorMesh = OuterSplines->IsUsingEditorMesh(MeshComponent);
2977   Объявляет — const FName DesiredCollisionProfileName = SplinesAlwaysUseBlockAll ? UCollisionProfile::BlockAll_ProfileName : GetCollisionProfileName();
2978   Объявляет — const FName CollisionProfile = (bEnableCollision_DEPRECATED && !bUsingEditorMesh) ? DesiredCollisionProfileName : UCollisionProfile::NoCollision_ProfileName;
2981   Вызывает MeshComponent->SetbNeverNeedsCookedCollisionData(bUsingEditorMesh)
2982   Ветка препроцессора — #else
2983     Объявляет — const FName CollisionProfile = UCollisionProfile::BlockAll_ProfileName;
2985 Если (MeshComponent->GetCollisionProfileName() != CollisionProfile)
2987   Вызывает MeshComponent->SetCollisionProfileName(CollisionProfile)
2988   Вызывает MeshComponent->Modify()
```

<a id="sym-1454078"></a>

## ULandscapeSplineSegment::SetSplineSelected

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 2994 · function

```
void ULandscapeSplineSegment::SetSplineSelected(bool bInSelected)
```

AST · строки 2994–3009

```
2996 Если (bInSelected == bSelected)
2998   Завершает вызов без значения
3001 Записывает в bSelected значение bInSelected
3002 Объявляет — ULandscapeSplinesComponent* SplineComponent = GetOuterSafe();
3003 Если (SplineComponent)
3005   Вызывает SplineComponent->MarkRenderStateDirty()
3008 Вызывает UpdateSplineMeshSelectionState()
```

<a id="sym-1454079"></a>

## ULandscapeSplineSegment::AutoFlipTangents

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 3011 · function

```
void ULandscapeSplineSegment::AutoFlipTangents()
```

AST · строки 3011–3027

```
3013 Объявляет — FVector StartLocation;
3013 Объявляет — FRotator StartRotation;
3014 Вызывает Connections[0].ControlPoint->GetConnectionLocationAndRotation(Connections[0].SocketName, StartLocation, StartRotation)
3015 Объявляет — FVector EndLocation;
3015 Объявляет — FRotator EndRotation;
3016 Вызывает Connections[1].ControlPoint->GetConnectionLocationAndRotation(Connections[1].SocketName, EndLocation, EndRotation)
3019 Если (Connections[0].SocketName == NAME_None && FVector::DotProduct((EndLocation - StartLocation).GetSafeNormal() * Connections[0].TangentLen, StartRotation.Vector()) < 0)
3021   Записывает в Connections[0].TangentLen значение -Connections[0].TangentLen
3023 Если (Connections[1].SocketName == NAME_None && FVector::DotProduct((StartLocation - EndLocation).GetSafeNormal() * Connections[1].TangentLen, EndRotation.Vector()) < 0)
3025   Записывает в Connections[1].TangentLen значение -Connections[1].TangentLen
```

<a id="sym-1454080"></a>

## ApproxLength

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 3030 · function

```
float ApproxLength(const FInterpCurveVector & SplineInfo,const float Start=0.0f,const float End=1.0f,const int32 ApproxSections=4)
```

AST · строки 3030–3042

```
3032 Объявляет — double SplineLength = 0;
3033 Объявляет — FVector OldPos = SplineInfo.Eval(Start, FVector::ZeroVector);
3034 Цикл — for (int32 i = 1; i <= ApproxSections; i++)
3036   Объявляет — FVector NewPos = SplineInfo.Eval(FMath::Lerp(Start, End, (float)i / (float)ApproxSections), FVector::ZeroVector);
3037   Обновляет SplineLength операцией += с static_cast<float>((NewPos - OldPos).Size())
3038   Записывает в OldPos значение NewPos
3041 Возвращает static_cast<float>(SplineLength)
```

<a id="sym-1454081"></a>

## CrossAxis

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 3044 · function

```
ESplineMeshAxis::Type CrossAxis(ESplineMeshAxis::Type InForwardAxis,ESplineMeshAxis::Type InUpAxis)
```

AST · строки 3044–3048

```
3046 Вызывает check(InForwardAxis != InUpAxis)
3047 Возвращает (ESplineMeshAxis::Type)(3 ^ InForwardAxis ^ InUpAxis)
```

<a id="sym-1454082"></a>

## FLandscapeSplineMeshEntry::IsValid

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 3050 · function

```
bool FLandscapeSplineMeshEntry::IsValid() const
```

AST · строки 3050–3053

```
3052 Возвращает Mesh != nullptr && ForwardAxis != UpAxis && Scale.GetAbsMin() > KINDA_SMALL_NUMBER
```

<a id="sym-1454083"></a>

## ULandscapeSplineSegment::GetForeignMeshComponents

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 3056 · function

```
TMap<ULandscapeSplinesComponent *,TArray<USplineMeshComponent * >> ULandscapeSplineSegment::GetForeignMeshComponents()
```

AST · строки 3056–3083

```
3058 Объявляет — TMap<ULandscapeSplinesComponent*, TArray<USplineMeshComponent*>> ForeignMeshComponentsMap;
3060 Объявляет — ULandscapeSplinesComponent* OuterSplines = GetOuterSafe();
3061 Если (OuterSplines)
3063   Объявляет — TArray<ULandscapeSplinesComponent*> SplineComponents = OuterSplines->GetAllStreamingSplinesComponents();
3065   Перебор — for (ULandscapeSplinesComponent* SplineComponent : SplineComponents)
3067     Если (SplineComponent != OuterSplines)
3069       Объявляет — auto ForeignMeshComponents = SplineComponent->GetForeignMeshComponents(this);
3070       Если (ForeignMeshComponents.Num() > 0)
3072         Перебор — for (auto* ForeignMeshComponent : ForeignMeshComponents)
3074           Вызывает ForeignMeshComponent->Modify(false)
3076         Вызывает ForeignMeshComponentsMap.Add(SplineComponent, MoveTemp(ForeignMeshComponents))
3082 Возвращает ForeignMeshComponentsMap
```

<a id="sym-1454084"></a>

## ULandscapeSplineSegment::GetLocalMeshComponents

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 3085 · function

```
TArray<USplineMeshComponent * > ULandscapeSplineSegment::GetLocalMeshComponents() const
```

AST · строки 3085–3088

```
3087 Возвращает LocalMeshComponents
```

<a id="sym-1454085"></a>

## ULandscapeSplineSegment::SupportsForeignSplineMesh

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 3090 · function

```
bool ULandscapeSplineSegment::SupportsForeignSplineMesh() const
```

AST · строки 3090–3094

```
3092 Объявляет — ULandscapeSplinesComponent* SplineComponent = GetOuterSafe();
3093 Возвращает bPlaceSplineMeshesInStreamingLevels && SplineComponent && SplineComponent->GetSplineOwner()->SupportsForeignSplineMesh()
```

<a id="sym-1454086"></a>

## ULandscapeSplineSegment::UpdateSplinePoints

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 3096 · function

```
void ULandscapeSplineSegment::UpdateSplinePoints(bool bUpdateCollision,bool bUpdateMeshLevel)
```

AST · строки 3096–3620

```
3098 Вызывает Modify()
3100 Объявляет — ULandscapeSplinesComponent* OuterSplines = GetOuterChecked();
3102 Вызывает SplineInfo.Points.Empty(2)
3103 Вызывает Points.Reset()
3105 Если (Connections[0].ControlPoint == nullptr || Connections[1].ControlPoint == nullptr)
3108   Завершает вызов без значения
3112 Объявляет — FVector StartLocation;
3112 Объявляет — FRotator StartRotation;
3113 Вызывает Connections[0].ControlPoint->GetConnectionLocationAndRotation(Connections[0].SocketName, StartLocation, StartRotation)
3114 Вызывает SplineInfo.Points.Emplace(0.0f, StartLocation, StartRotation.Vector() * Connections[0].TangentLen, StartRotation.Vector() * Connections[0].TangentLen, CIM_CurveUser)
3115 Объявляет — FVector EndLocation;
3115 Объявляет — FRotator EndRotation;
3116 Вызывает Connections[1].ControlPoint->GetConnectionLocationAndRotation(Connections[1].SocketName, EndLocation, EndRotation)
3117 Вызывает SplineInfo.Points.Emplace(1.0f, EndLocation, EndRotation.Vector() * -Connections[1].TangentLen, EndRotation.Vector() * -Connections[1].TangentLen, CIM_CurveUser)
3122 Объявляет — const float SplineLength = ApproxLength(SplineInfo, 0.0f, 1.0f, 4);
3124 Объявляет — const float StartFalloffFraction = ((Connections[0].ControlPoint->ConnectedSegments.Num() > 1) ? 0 : (Connections[0].ControlPoint->EndFalloff / SplineLength));
3125 Объявляет — const float EndFalloffFraction = ((Connections[1].ControlPoint->ConnectedSegments.Num() > 1) ? 0 : (Connections[1].ControlPoint->EndFalloff / SplineLength));
3126 Объявляет — const float StartWidth = Connections[0].ControlPoint->Width;
3127 Объявляет — const float EndWidth = Connections[1].ControlPoint->Width;
3128 Объявляет — const float StartLayerWidth = StartWidth * Connections[0].ControlPoint->LayerWidthRatio;
3129 Объявляет — const float EndLayerWidth = EndWidth * Connections[1].ControlPoint->LayerWidthRatio;
3131 Объявляет — LandscapeSplineRaster::FPointifyFalloffs Falloffs;
3132 Записывает в Falloffs.StartLeftSide значение Connections[0].ControlPoint->LeftSideFalloffFactor * Connections[0].ControlPoint->SideFalloff
3133 Записывает в Falloffs.EndLeftSide значение Connections[1].ControlPoint->LeftSideFalloffFactor * Connections[1].ControlPoint->SideFalloff
3134 Записывает в Falloffs.StartRightSide значение Connections[0].ControlPoint->RightSideFalloffFactor * Connections[0].ControlPoint->SideFalloff
3135 Записывает в Falloffs.EndRightSide значение Connections[1].ControlPoint->RightSideFalloffFactor * Connections[1].ControlPoint->SideFalloff
3136 Записывает в Falloffs.StartLeftSideLayer значение Connections[0].ControlPoint->LeftSideLayerFalloffFactor * Connections[0].ControlPoint->SideFalloff
3137 Записывает в Falloffs.EndLeftSideLayer значение Connections[1].ControlPoint->LeftSideLayerFalloffFactor * Connections[1].ControlPoint->SideFalloff
3138 Записывает в Falloffs.StartRightSideLayer значение Connections[0].ControlPoint->RightSideLayerFalloffFactor * Connections[0].ControlPoint->SideFalloff
3139 Записывает в Falloffs.EndRightSideLayer значение Connections[1].ControlPoint->RightSideLayerFalloffFactor * Connections[1].ControlPoint->SideFalloff
3140 Объявляет — const float StartRollDegrees = static_cast<float>(StartRotation.Roll * (Connections[0].TangentLen > 0 ? 1 : -1));
3141 Объявляет — const float EndRollDegrees = static_cast<float>(EndRotation.Roll * (Connections[1].TangentLen > 0 ? -1 : 1));
3142 Объявляет — const float StartRoll = FMath::DegreesToRadians(StartRollDegrees);
3143 Объявляет — const float EndRoll = FMath::DegreesToRadians(EndRollDegrees);
3144 Объявляет — const float StartMeshOffset = Connections[0].ControlPoint->SegmentMeshOffset;
3145 Объявляет — const float EndMeshOffset = Connections[1].ControlPoint->SegmentMeshOffset;
3147 Объявляет — int32 NumPoints = FMath::CeilToInt(SplineLength / OuterSplines->SplineResolution);
3148 Записывает в NumPoints значение FMath::Clamp(NumPoints, 1, 1000)
3150 Вызывает LandscapeSplineRaster::Pointify(SplineInfo, Points, NumPoints, StartFalloffFraction, EndFalloffFraction, StartWidth, EndWidth, StartLayerWidth, EndLayerWidth, Falloffs, StartRollDegrees, EndRollDegrees)
3153 Записывает в Bounds значение FBox(ForceInit)
3154 Перебор — for (const FLandscapeSplineInterpPoint& Point : Points)
3156   Обновляет Bounds операцией += с Point.FalloffLeft
3157   Обновляет Bounds операцией += с Point.FalloffRight
3160 Вызывает OuterSplines->MarkRenderStateDirty()
3163 Объявляет — TArray<const FLandscapeSplineMeshEntry*> UsableMeshes;
3164 Вызывает UsableMeshes.Reserve(SplineMeshes.Num())
3165 Перебор — for (const FLandscapeSplineMeshEntry& MeshEntry : SplineMeshes)
3167   Если (MeshEntry.IsValid())
3169     Вызывает UsableMeshes.Add(&MeshEntry)
3174 Объявляет — bool bUsingEditorMesh = false;
3175 Объявляет — FLandscapeSplineMeshEntry SplineEditorMeshEntry;
3176 Если (UsableMeshes.Num() == 0 && OuterSplines->SplineEditorMesh != nullptr)
3178   Записывает в SplineEditorMeshEntry.Mesh значение OuterSplines->SplineEditorMesh
3179   Записывает в SplineEditorMeshEntry.MaterialOverrides значение {}
3180   Записывает в SplineEditorMeshEntry.bCenterH значение true
3181   Записывает в SplineEditorMeshEntry.CenterAdjust значение {0.0f, 0.5f}
3182   Записывает в SplineEditorMeshEntry.bScaleToWidth значение true
3183   Записывает в SplineEditorMeshEntry.Scale значение {3, 1, 1}
3184   Записывает в SplineEditorMeshEntry.ForwardAxis значение ESplineMeshAxis::X
3185   Записывает в SplineEditorMeshEntry.UpAxis значение ESplineMeshAxis::Z
3186   Вызывает UsableMeshes.Add(&SplineEditorMeshEntry)
3187   Записывает в bUsingEditorMesh значение true
3190 Вызывает OuterSplines->Modify()
3192 Объявляет — TArray<USplineMeshComponent*> MeshComponents;
3194 Объявляет — TArray<TObjectPtr<USplineMeshComponent>> OldLocalMeshComponents;
3195 Вызывает Swap(LocalMeshComponents, OldLocalMeshComponents)
3196 Вызывает LocalMeshComponents.Reserve(20)
3199 Объявляет — TMap<ULandscapeSplinesComponent*, TArray<USplineMeshComponent*>> ForeignMeshComponentsMap = GetForeignMeshComponents();
3202 Перебор — for (TObjectPtr<USplineMeshComponent>& LocalMeshComponent : OldLocalMeshComponents)
3204   Объявляет — USplineMeshComponent* Comp = LocalMeshComponent.Get();
3205   Вызывает checkSlow(OuterSplines->MeshComponentLocalOwnersMap.FindRef(Comp) == this)
3206   Вызывает verifySlow(OuterSplines->MeshComponentLocalOwnersMap.Remove(Comp) == 1)
3207   Вызывает Comp->Modify()
3208   Вызывает Comp->UnregisterComponent()
3210 Перебор — for (auto& ForeignMeshComponentsPair : ForeignMeshComponentsMap)
3212   Вызывает ForeignMeshComponentsPair.Key->Modify()
3213   Вызывает ForeignMeshComponentsPair.Key->GetOwner()->Modify()
3214   Вызывает ForeignMeshComponentsPair.Key->RemoveAllForeignMeshComponents(this)
3215   Перебор — for (auto* ForeignMeshComponent : ForeignMeshComponentsPair.Value)
3217     Вызывает ForeignMeshComponent->Modify()
3218     Вызывает ForeignMeshComponent->UnregisterComponent()
3222 Записывает в ModificationKey значение FGuid::NewGuid()
3223 Вызывает ForeignWorlds.Reset()
3225 Если (SplineLength > 0 && (StartWidth > 0 || EndWidth > 0) && UsableMeshes.Num() > 0)
3227   Объявляет — float T = 0;
3228   Объявляет — int32 iMesh = 0;
3230   Операция — struct FMeshSettings { const float T; const FLandscapeSplineMeshEntry* const MeshEntry; FMeshSettings(float InT, const FLandscapeSplineMeshEntry* const InMeshEntry) : T(InT), MeshEntry(InMeshEntry) { } }
3238   Объявляет — TArray<FMeshSettings> MeshSettings;
3239   Вызывает MeshSettings.Reserve(21)
3241   Объявляет — FRandomStream Random(RandomSeed);
3245   Цикл с условием — while (T < 1.0f && iMesh < 20) // Max 20 meshes per spline segment
3247     Объявляет — const float CosInterp = 0.5f - 0.5f * FMath::Cos(T * PI);
3248     Объявляет — const float Width = FMath::Lerp(StartWidth, EndWidth, CosInterp);
3250     Объявляет — const FLandscapeSplineMeshEntry* MeshEntry = UsableMeshes[Random.RandHelper(UsableMeshes.Num())];
3251     Объявляет — UStaticMesh* Mesh = MeshEntry->Mesh;
3252     Объявляет — const FBoxSphereBounds MeshBounds = Mesh->GetBounds();
3254     Объявляет — FVector Scale = MeshEntry->Scale;
3255     Если (MeshEntry->bScaleToWidth)
3257       Объявляет — float ScaleFactor = Width / USplineMeshComponent::GetAxisValueRef(MeshBounds.BoxExtent, CrossAxis(MeshEntry->ForwardAxis, MeshEntry->UpAxis));
3258       Если (MeshEntry->bNoZScaling)
3260         Обновляет Scale.X операцией *= с ScaleFactor
3261         Обновляет Scale.Y операцией *= с ScaleFactor
3263       Иначе
3265         Обновляет Scale операцией *= с ScaleFactor
3269     Объявляет — const float MeshLength = static_cast<float>(FMath::Abs(USplineMeshComponent::GetAxisValueRef(MeshBounds.BoxExtent, MeshEntry->ForwardAxis) * 2.0 * USplineMeshComponent::GetAxisValueRef(Scale, MeshEntry->ForwardAxis)));
3271     Объявляет — float MeshT = (MeshLength / SplineLength);
3274     Если (T + MeshT <= 1.0f)
3276       Обновляет MeshT операцией *= с (MeshLength / ApproxLength(SplineInfo, T, T + MeshT, 4))
3277       Обновляет MeshT операцией *= с (MeshLength / ApproxLength(SplineInfo, T, T + MeshT, 4))
3281     Если (iMesh != 0 && (1.0f - T) < (T + MeshT - 1.0f))
3283       Выходит из ближайшего цикла или switch — break;
3286     Объявляет — ULandscapeSplinesComponent* MeshComponentOuterSplines = OuterSplines;
3289     Если (SupportsForeignSplineMesh() && !bUsingEditorMesh)
3292       Объявляет — FVector ApproxMeshLocation = SplineInfo.Eval(T + MeshT / 2, FVector::ZeroVector);
3293       Записывает в MeshComponentOuterSplines значение OuterSplines->GetStreamingSplinesComponentByLocation(ApproxMeshLocation)
3294       Вызывает MeshComponentOuterSplines->Modify()
3297     Объявляет — USplineMeshComponent* MeshComponent = nullptr;
3298     Если (MeshComponentOuterSplines == OuterSplines)
3300       Если (OldLocalMeshComponents.Num() > 0)
3302         Записывает в MeshComponent значение OldLocalMeshComponents.Pop(EAllowShrinking::No).Get()
3305     Иначе
3307       Объявляет — TArray<USplineMeshComponent*>* ForeignMeshComponents = ForeignMeshComponentsMap.Find(MeshComponentOuterSplines);
3308       Если (ForeignMeshComponents && ForeignMeshComponents->Num() > 0)
3310         Вызывает MeshComponentOuterSplines->UpdateModificationKey(this)
3311         Записывает в MeshComponent значение ForeignMeshComponents->Pop(EAllowShrinking::No)
3315     Если (MeshComponent == nullptr)
3317       Объявляет — AActor* MeshComponentOuterActor = MeshComponentOuterSplines->GetOwner();
3318       Вызывает MeshComponentOuterActor->Modify()
3319       Записывает в MeshComponent значение NewObject<USplineMeshComponent>(MeshComponentOuterActor, NAME_None, RF_Transactional | RF_TextExportTransient)
3320       Записывает в MeshComponent->bSelected значение bSelected
3321       Вызывает MeshComponent->AttachToComponent(MeshComponentOuterSplines, FAttachmentTransformRules::KeepRelativeTransform)
3323     Иначе
3323       Если (bUpdateMeshLevel)
3325         Объявляет — AActor* CurrentMeshComponentOuterActor = MeshComponent->GetTypedOuter<AActor>();
3326         Объявляет — AActor* MeshComponentOuterActor = MeshComponentOuterSplines->GetOwner();
3327         Объявляет — ILandscapeSplineInterface* SplineOwner = Cast<ILandscapeSplineInterface>(MeshComponentOuterActor);
3330         Если (MeshComponentOuterActor != CurrentMeshComponentOuterActor)
3332           Вызывает MeshComponentOuterActor->Modify()
3333           Вызывает CurrentMeshComponentOuterActor->Modify()
3335           Вызывает MeshComponent->Modify()
3336           Вызывает MeshComponent->DetachFromComponent(FDetachmentTransformRules::KeepWorldTransform)
3337           Вызывает MeshComponent->InvalidateLightingCache()
3338           Вызывает MeshComponent->Rename(nullptr, MeshComponentOuterActor)
3339           Вызывает MeshComponent->AttachToComponent(SplineOwner->GetSplinesComponent(), FAttachmentTransformRules::KeepWorldTransform)
3344     Если (MeshComponentOuterSplines == OuterSplines)
3346       Вызывает LocalMeshComponents.Add(MeshComponent)
3347       Вызывает MeshComponentOuterSplines->MeshComponentLocalOwnersMap.Add(MeshComponent, this)
3349     Иначе
3351       Вызывает MeshComponentOuterSplines->AddForeignMeshComponent(this, MeshComponent)
3352       Вызывает ForeignWorlds.AddUnique(MeshComponentOuterSplines->GetTypedOuter<UWorld>())
3355     Вызывает MeshComponents.Add(MeshComponent)
3357     Вызывает MeshComponent->SetStaticMesh(Mesh)
3359     Записывает в MeshComponent->OverrideMaterials значение MeshEntry->MaterialOverrides
3360     Вызывает MeshComponent->MarkRenderStateDirty()
3361     Если (MeshComponent->BodyInstance.IsValidBodyInstance())
3363       Вызывает MeshComponent->BodyInstance.UpdatePhysicalMaterials()
3366     Вызывает MeshComponent->SetHiddenInGame(bUsingEditorMesh || bHiddenInGame)
3367     Вызывает MeshComponent->SetVisibility(!bUsingEditorMesh || OuterSplines->bShowSplineEditorMesh)
3369     Записывает в MeshComponent->HLODLayerOverrideForSplinePartitioning значение HLODLayerOverrideForSplinePartitioning
3371     Вызывает MeshSettings.Add(FMeshSettings(T, MeshEntry))
3372     Операция — iMesh++
3373     Обновляет T операцией += с MeshT
3376   Вызывает MeshSettings.Add(FMeshSettings(T, nullptr))
3380   Объявляет — const float Rescale = 1.0f / T;
3381   Цикл — for (int32 i = 0; i < MeshComponents.Num(); i++)
3383     Объявляет — USplineMeshComponent* const MeshComponent = MeshComponents[i];
3384     Объявляет — const UStaticMesh* const Mesh = MeshComponent->GetStaticMesh();
3385     Объявляет — const FBoxSphereBounds MeshBounds = Mesh->GetBounds();
3387     Объявляет — const float RescaledT = MeshSettings[i].T * Rescale;
3388     Объявляет — const FLandscapeSplineMeshEntry* MeshEntry = MeshSettings[i].MeshEntry;
3389     Объявляет — const ESplineMeshAxis::Type SideAxis = CrossAxis(MeshEntry->ForwardAxis, MeshEntry->UpAxis);
3391     Объявляет — const float TEnd = MeshSettings[i + 1].T * Rescale;
3393     Объявляет — const float CosInterp = 0.5f - 0.5f * FMath::Cos(RescaledT * PI);
3394     Объявляет — const float Width = FMath::Lerp(StartWidth, EndWidth, CosInterp);
3395     Объявляет — const bool bDoOrientationRoll = (MeshEntry->ForwardAxis == ESplineMeshAxis::X && MeshEntry->UpAxis == ESplineMeshAxis::Y) || (MeshEntry->ForwardAxis == ESplineMeshAxis::Y && MeshEntry->UpAxis == ESplineMeshAxis::Z) || (MeshEntry->ForwardAxis == ESplineMeshAxis::Z && MeshEntry->UpAxis == ESplineMeshAxis::X);
3398     Объявляет — const float Roll = FMath::Lerp(StartRoll, EndRoll, CosInterp) + (bDoOrientationRoll ? -HALF_PI : 0);
3399     Объявляет — const float MeshOffset = FMath::Lerp(StartMeshOffset, EndMeshOffset, CosInterp);
3401     Объявляет — FVector Scale = MeshEntry->Scale;
3402     Если (MeshEntry->bScaleToWidth)
3404       Объявляет — float ScaleFactor = Width / USplineMeshComponent::GetAxisValueRef(MeshBounds.BoxExtent, SideAxis);
3405       Если (MeshEntry->bNoZScaling)
3407         Обновляет Scale.X операцией *= с ScaleFactor
3408         Обновляет Scale.Y операцией *= с ScaleFactor
3410       Иначе
3412         Обновляет Scale операцией *= с ScaleFactor
3416     Объявляет — FVector2D Offset = MeshEntry->CenterAdjust;
3417     Если (MeshEntry->bCenterH)
3419       Если (bDoOrientationRoll)
3421         Обновляет Offset.Y операцией -= с USplineMeshComponent::GetAxisValueRef(MeshBounds.Origin, SideAxis)
3423       Иначе
3425         Обновляет Offset.X операцией -= с USplineMeshComponent::GetAxisValueRef(MeshBounds.Origin, SideAxis)
3429     Объявляет — FVector2D Scale2D;
3430     Выбор ветви — switch (MeshEntry->ForwardAxis)
3432       Ветка ESplineMeshAxis::X
3433         Записывает в Scale2D значение FVector2D(Scale.Y, Scale.Z)
3434         Выходит из ближайшего цикла или switch — break;
3435       Ветка ESplineMeshAxis::Y
3436         Записывает в Scale2D значение FVector2D(Scale.Z, Scale.X)
3437         Выходит из ближайшего цикла или switch — break;
3438       Ветка ESplineMeshAxis::Z
3439         Записывает в Scale2D значение FVector2D(Scale.X, Scale.Y)
3440         Выходит из ближайшего цикла или switch — break;
3441       Ветка default
3442         Вызывает check(0)
3443         Выходит из ближайшего цикла или switch — break;
3445     Обновляет Offset операцией *= с Scale2D
3446     Обновляет Offset.Y операцией += с MeshOffset
3447     Записывает в Offset значение Offset.GetRotated(-Roll)
3449     Записывает в MeshComponent->SplineParams.StartPos значение SplineInfo.Eval(RescaledT, FVector::ZeroVector)
3450     Записывает в MeshComponent->SplineParams.StartTangent значение SplineInfo.EvalDerivative(RescaledT, FVector::ZeroVector) * (TEnd - RescaledT)
3451     Записывает в MeshComponent->SplineParams.StartScale значение Scale2D
3452     Записывает в MeshComponent->SplineParams.StartRoll значение Roll
3453     Записывает в MeshComponent->SplineParams.StartOffset значение Offset
3455     Объявляет — const float CosInterpEnd = 0.5f - 0.5f * FMath::Cos(TEnd * PI);
3456     Объявляет — const float WidthEnd = FMath::Lerp(StartWidth, EndWidth, CosInterpEnd);
3457     Объявляет — const float RollEnd = FMath::Lerp(StartRoll, EndRoll, CosInterpEnd) + (bDoOrientationRoll ? -HALF_PI : 0);
3458     Объявляет — const float MeshOffsetEnd = FMath::Lerp(StartMeshOffset, EndMeshOffset, CosInterpEnd);
3460     Объявляет — FVector ScaleEnd = MeshEntry->Scale;
3461     Если (MeshEntry->bScaleToWidth)
3463       Объявляет — float ScaleFactor = WidthEnd / USplineMeshComponent::GetAxisValueRef(MeshBounds.BoxExtent, SideAxis);
3464       Если (MeshEntry->bNoZScaling)
3466         Обновляет ScaleEnd.X операцией *= с ScaleFactor
3467         Обновляет ScaleEnd.Y операцией *= с ScaleFactor
3469       Иначе
3471         Обновляет ScaleEnd операцией *= с ScaleFactor
3475     Объявляет — FVector2D OffsetEnd = MeshEntry->CenterAdjust;
3476     Если (MeshEntry->bCenterH)
3478       Если (bDoOrientationRoll)
3480         Обновляет OffsetEnd.Y операцией -= с USplineMeshComponent::GetAxisValueRef(MeshBounds.Origin, SideAxis)
3482       Иначе
3484         Обновляет OffsetEnd.X операцией -= с USplineMeshComponent::GetAxisValueRef(MeshBounds.Origin, SideAxis)
3488     Объявляет — FVector2D Scale2DEnd;
3489     Выбор ветви — switch (MeshEntry->ForwardAxis)
3491       Ветка ESplineMeshAxis::X
3492         Записывает в Scale2DEnd значение FVector2D(ScaleEnd.Y, ScaleEnd.Z)
3493         Выходит из ближайшего цикла или switch — break;
3494       Ветка ESplineMeshAxis::Y
3495         Записывает в Scale2DEnd значение FVector2D(ScaleEnd.Z, ScaleEnd.X)
3496         Выходит из ближайшего цикла или switch — break;
3497       Ветка ESplineMeshAxis::Z
3498         Записывает в Scale2DEnd значение FVector2D(ScaleEnd.X, ScaleEnd.Y)
3499         Выходит из ближайшего цикла или switch — break;
3500       Ветка default
3501         Вызывает check(0)
3502         Выходит из ближайшего цикла или switch — break;
3504     Обновляет OffsetEnd операцией *= с Scale2DEnd
3505     Обновляет OffsetEnd.Y операцией += с MeshOffsetEnd
3506     Записывает в OffsetEnd значение OffsetEnd.GetRotated(-RollEnd)
3508     Записывает в MeshComponent->SplineParams.EndPos значение SplineInfo.Eval(TEnd, FVector::ZeroVector)
3509     Записывает в MeshComponent->SplineParams.EndTangent значение SplineInfo.EvalDerivative(TEnd, FVector::ZeroVector) * (TEnd - RescaledT)
3510     Записывает в MeshComponent->SplineParams.EndScale значение Scale2DEnd
3511     Записывает в MeshComponent->SplineParams.EndRoll значение RollEnd
3512     Записывает в MeshComponent->SplineParams.EndOffset значение OffsetEnd
3514     Записывает в MeshComponent->SplineUpDir значение FVector(0,0,1)
3515     Записывает в MeshComponent->ForwardAxis значение MeshEntry->ForwardAxis
3517     Объявляет — auto* const MeshComponentOuterSplines = MeshComponent->GetAttachParent();
3518     Если (MeshComponentOuterSplines != nullptr && MeshComponentOuterSplines != OuterSplines)
3520       Объявляет — const FTransform RelativeTransform = OuterSplines->GetComponentTransform().GetRelativeTransform(MeshComponentOuterSplines->GetComponentTransform());
3521       Записывает в MeshComponent->SplineParams.StartPos значение RelativeTransform.TransformPosition(MeshComponent->SplineParams.StartPos)
3522       Записывает в MeshComponent->SplineParams.EndPos значение RelativeTransform.TransformPosition(MeshComponent->SplineParams.EndPos)
3525     Если (USplineMeshComponent::GetAxisValueRef(MeshEntry->Scale, MeshEntry->ForwardAxis) < 0)
3527       Вызывает Swap(MeshComponent->SplineParams.StartPos, MeshComponent->SplineParams.EndPos)
3528       Вызывает Swap(MeshComponent->SplineParams.StartTangent, MeshComponent->SplineParams.EndTangent)
3529       Вызывает Swap(MeshComponent->SplineParams.StartScale, MeshComponent->SplineParams.EndScale)
3530       Вызывает Swap(MeshComponent->SplineParams.StartRoll, MeshComponent->SplineParams.EndRoll)
3531       Вызывает Swap(MeshComponent->SplineParams.StartOffset, MeshComponent->SplineParams.EndOffset)
3533       Записывает в MeshComponent->SplineParams.StartTangent значение -MeshComponent->SplineParams.StartTangent
3534       Записывает в MeshComponent->SplineParams.EndTangent значение -MeshComponent->SplineParams.EndTangent
3535       Записывает в MeshComponent->SplineParams.StartScale.X значение -MeshComponent->SplineParams.StartScale.X
3536       Записывает в MeshComponent->SplineParams.EndScale.X значение -MeshComponent->SplineParams.EndScale.X
3537       Записывает в MeshComponent->SplineParams.StartRoll значение -MeshComponent->SplineParams.StartRoll
3538       Записывает в MeshComponent->SplineParams.EndRoll значение -MeshComponent->SplineParams.EndRoll
3539       Записывает в MeshComponent->SplineParams.StartOffset.X значение -MeshComponent->SplineParams.StartOffset.X
3540       Записывает в MeshComponent->SplineParams.EndOffset.X значение -MeshComponent->SplineParams.EndOffset.X
3544     Вызывает MeshComponent->SetRelativeLocation_Direct((MeshComponent->SplineParams.StartPos + MeshComponent->SplineParams.EndPos) / 2)
3545     Обновляет MeshComponent->SplineParams.StartPos операцией -= с MeshComponent->GetRelativeLocation()
3546     Обновляет MeshComponent->SplineParams.EndPos операцией -= с MeshComponent->GetRelativeLocation()
3548     Если (MeshComponent->LDMaxDrawDistance != LDMaxDrawDistance)
3550       Записывает в MeshComponent->LDMaxDrawDistance значение LDMaxDrawDistance
3551       Записывает в MeshComponent->CachedMaxDrawDistance значение 0
3553     Записывает в MeshComponent->TranslucencySortPriority значение TranslucencySortPriority
3555     Записывает в MeshComponent->RuntimeVirtualTextures значение RuntimeVirtualTextures
3556     Записывает в MeshComponent->VirtualTextureLodBias значение static_cast<int8>(VirtualTextureLodBias)
3557     Записывает в MeshComponent->VirtualTextureCullMips значение static_cast<int8>(VirtualTextureCullMips)
3558     Записывает в MeshComponent->VirtualTextureMainPassMaxDrawDistance значение VirtualTextureMainPassMaxDrawDistance
3559     Записывает в MeshComponent->VirtualTextureRenderPassType значение VirtualTextureRenderPassType
3561     Вызывает MeshComponent->SetRenderCustomDepth(bRenderCustomDepth)
3562     Вызывает MeshComponent->SetCustomDepthStencilWriteMask(CustomDepthStencilWriteMask)
3563     Вызывает MeshComponent->SetCustomDepthStencilValue(CustomDepthStencilValue)
3565     Вызывает MeshComponent->SetCastShadow(bCastShadow)
3566     Вызывает MeshComponent->InvalidateLightingCache()
3568     Ветка препроцессора — #if WITH_EDITOR
3569       Если (!bUsingEditorMesh)
3571         Записывает в MeshComponent->BodyInstance значение BodyInstance
3573       Иначе
3575         Вызывает MeshComponent->BodyInstance.SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
3578       Вызывает MeshComponent->SetbNeverNeedsCookedCollisionData(bUsingEditorMesh)
3580       Если (bUpdateCollision)
3582         Вызывает MeshComponent->RecreateCollision()
3584       Иначе
3586         Если (MeshComponent->BodySetup)
3588           Вызывает MeshComponent->BodySetup->InvalidatePhysicsData()
3589           Вызывает MeshComponent->BodySetup->AggGeom.EmptyElements()
3596   Объявляет — UWorld* World = GetWorld();
3597   Если (World && World->bIsWorldInitialized)
3599     Перебор — for (USplineMeshComponent* MeshComponent : MeshComponents)
3601       Вызывает MeshComponent->RegisterComponent()
3607 Перебор — for (TObjectPtr<USplineMeshComponent>& LocalMeshComponent : OldLocalMeshComponents)
3609   Вызывает LocalMeshComponent->DestroyComponent()
3611 Вызывает OldLocalMeshComponents.Empty()
3612 Перебор — for (auto& ForeignMeshComponentsPair : ForeignMeshComponentsMap)
3614   Перебор — for (USplineMeshComponent* MeshComponent : ForeignMeshComponentsPair.Value)
3616     Вызывает MeshComponent->DestroyComponent()
3619 Вызывает ForeignMeshComponentsMap.Empty()
```

<a id="sym-1454087"></a>

## ULandscapeSplineSegment::UpdateSplinePoints::FMeshSettings::FMeshSettings

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 3235 · function

```
ULandscapeSplineSegment::UpdateSplinePoints::FMeshSettings::FMeshSettings(float InT,const FLandscapeSplineMeshEntry * const InMeshEntry)
```

AST · строки 3235–3236

```
3235 Инициализирует — : T(InT), MeshEntry(InMeshEntry)
3236 Пустое тело функции.
```

<a id="sym-1454088"></a>

## ULandscapeSplineSegment::UpdateSplineMeshSelectionState

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 3622 · function

```
void ULandscapeSplineSegment::UpdateSplineMeshSelectionState()
```

AST · строки 3622–3643

```
3624 Перебор — for (auto& LocalMeshComponent : LocalMeshComponents)
3626   Если (LocalMeshComponent)
3628     Записывает в LocalMeshComponent->bSelected значение bSelected
3629     Вызывает LocalMeshComponent->PushSelectionToProxy()
3633 Объявляет — auto ForeignMeshComponentsMap = GetForeignMeshComponents();
3634 Перебор — for (auto& ForeignMeshComponentsPair : ForeignMeshComponentsMap)
3636   Объявляет — ULandscapeSplinesComponent* MeshComponentOuterSplines = ForeignMeshComponentsPair.Key;
3637   Перебор — for (auto* ForeignMeshComponent : ForeignMeshComponentsPair.Value)
3639     Записывает в ForeignMeshComponent->bSelected значение bSelected
3640     Вызывает ForeignMeshComponent->PushSelectionToProxy()
```

<a id="sym-1454089"></a>

## ULandscapeSplineSegment::UpdateSplineEditorMesh

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 3645 · function

```
void ULandscapeSplineSegment::UpdateSplineEditorMesh()
```

AST · строки 3645–3668

```
3647 Объявляет — ULandscapeSplinesComponent* OuterSplines = GetOuterChecked();
3649 Перебор — for (auto& LocalMeshComponent : LocalMeshComponents)
3651   Если (OuterSplines->IsUsingEditorMesh(LocalMeshComponent))
3653     Вызывает LocalMeshComponent->SetVisibility(OuterSplines->bShowSplineEditorMesh)
3657 Объявляет — auto ForeignMeshComponentsMap = GetForeignMeshComponents();
3658 Перебор — for (auto& ForeignMeshComponentsPair : ForeignMeshComponentsMap)
3660   Перебор — for (auto* ForeignMeshComponent : ForeignMeshComponentsPair.Value)
3662     Если (OuterSplines->IsUsingEditorMesh(ForeignMeshComponent))
3664       Вызывает ForeignMeshComponent->SetVisibility(OuterSplines->bShowSplineEditorMesh)
```

<a id="sym-1454090"></a>

## ULandscapeSplineSegment::DeleteSplinePoints

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 3670 · function

```
void ULandscapeSplineSegment::DeleteSplinePoints()
```

AST · строки 3670–3718

```
3672 Вызывает Modify()
3674 Объявляет — ULandscapeSplinesComponent* OuterSplines = GetOuterChecked();
3675 Вызывает UE_LOGF(LogLandscape, Verbose, "ULandscapeSplineSegment::DeleteSplinePoints removing %ls from spline actor %ls", *GetName(), *OuterSplines->GetOwner()->GetActorNameOrLabel())
3677 Вызывает SplineInfo.Reset()
3678 Вызывает Points.Reset()
3679 Записывает в Bounds значение FBox(ForceInit)
3684 Вызывает Rename(nullptr, GetTransientPackage())
3686 Вызывает OuterSplines->MarkRenderStateDirty()
3689 Если (LocalMeshComponents.Num() > 0)
3691   Вызывает OuterSplines->Modify()
3692   Перебор — for (auto& LocalMeshComponent : LocalMeshComponents)
3694     Вызывает checkSlow(OuterSplines->MeshComponentLocalOwnersMap.FindRef(LocalMeshComponent) == this)
3695     Вызывает verifySlow(OuterSplines->MeshComponentLocalOwnersMap.Remove(LocalMeshComponent) == 1)
3696     Вызывает LocalMeshComponent->Modify()
3697     Вызывает LocalMeshComponent->DestroyComponent()
3699   Вызывает LocalMeshComponents.Empty()
3702 Объявляет — auto ForeignMeshComponentsMap = GetForeignMeshComponents();
3703 Перебор — for (auto& ForeignMeshComponentsPair : ForeignMeshComponentsMap)
3705   Объявляет — ULandscapeSplinesComponent* MeshComponentOuterSplines = ForeignMeshComponentsPair.Key;
3706   Вызывает MeshComponentOuterSplines->Modify()
3707   Вызывает MeshComponentOuterSplines->GetOwner()->Modify()
3708   Перебор — for (auto* ForeignMeshComponent : ForeignMeshComponentsPair.Value)
3710     Вызывает ForeignMeshComponent->Modify()
3711     Вызывает MeshComponentOuterSplines->RemoveForeignMeshComponent(this, ForeignMeshComponent)
3712     Вызывает ForeignMeshComponent->DestroyComponent()
3716 Вызывает ModificationKey.Invalidate()
3717 Вызывает ForeignWorlds.Empty()
```

<a id="sym-1454091"></a>

## ULandscapeSplineSegment::GetCollisionProfileName

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 3720 · function

```
FName ULandscapeSplineSegment::GetCollisionProfileName() const
```

AST · строки 3720–3727

```
3722 Ветка препроцессора — #if WITH_EDITORONLY_DATA
3723   Возвращает BodyInstance.GetCollisionProfileName()
3724   Ветка препроцессора — #else
3725     Возвращает UCollisionProfile::BlockAll_ProfileName
```

<a id="sym-1454092"></a>

## ULandscapeSplineSegment::FindNearest

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 3731 · function

```
void ULandscapeSplineSegment::FindNearest(const FVector & InLocation,float & t,FVector & OutLocation,FVector & OutTangent)
```

AST · строки 3731–3737

```
3733 Объявляет — float TempOutDistanceSq;
3734 Записывает в t значение SplineInfo.FindNearest(InLocation, TempOutDistanceSq)
3735 Записывает в OutLocation значение SplineInfo.Eval(t, FVector::ZeroVector)
3736 Записывает в OutTangent значение SplineInfo.EvalDerivative(t, FVector::ZeroVector)
```

<a id="sym-1454093"></a>

## ULandscapeSplineSegment::GetKeyInterval

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 3739 · function

```
FFloatInterval ULandscapeSplineSegment::GetKeyInterval() const
```

Возвращает результат SplineInfo.GetKeyInterval без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3739–3742

```
3741 Возвращает SplineInfo.GetKeyInterval()
```

<a id="sym-1454094"></a>

## ULandscapeSplineSegment::Evaluate

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 3744 · function

```
FVector ULandscapeSplineSegment::Evaluate(const float Key,const FVector & Default) const
```

Возвращает результат SplineInfo.Eval с аргументами Key, Default. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3744–3747

```
3746 Возвращает SplineInfo.Eval(Key, Default)
```

<a id="sym-1454095"></a>

## ULandscapeSplineSegment::PostEditUndo

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 3750 · function

```
void ULandscapeSplineSegment::PostEditUndo()
```

AST · строки 3750–3765

```
3752 Записывает в bHackIsUndoingSplines значение true
3753 Вызывает Super::PostEditUndo()
3754 Записывает в bHackIsUndoingSplines значение false
3757 Вызывает UpdateSplineMeshSelectionState()
3759 Объявляет — ULandscapeSplinesComponent* SplineComponent = GetOuterSafe();
3760 Если (SplineComponent)
3762   Вызывает SplineComponent->MarkRenderStateDirty()
3763   Вызывает SplineComponent->RequestSplineLayerUpdate()
```

<a id="sym-1454096"></a>

## ULandscapeSplineSegment::PostDuplicate

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 3767 · function

```
void ULandscapeSplineSegment::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 3767–3793

```
3769 Если (!bDuplicateForPIE)
3772   Если (LocalMeshComponents.Num() > 0)
3774     Объявляет — ULandscapeSplinesComponent* OuterSplines = GetOuterChecked();
3777     Если (LocalMeshComponents[0]->GetOuter() != OuterSplines->GetOwner())
3779       Вызывает LocalMeshComponents.Empty()
3783     Перебор — for (auto& LocalMeshComponent : LocalMeshComponents)
3785       Вызывает OuterSplines->MeshComponentLocalOwnersMap.Add(LocalMeshComponent, this)
3789   Вызывает UpdateSplinePoints()
3792 Вызывает Super::PostDuplicate(bDuplicateForPIE)
```

<a id="sym-1454097"></a>

## ULandscapeSplineSegment::PostEditImport

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 3795 · function

```
void ULandscapeSplineSegment::PostEditImport()
```

AST · строки 3795–3806

```
3797 Вызывает Super::PostEditImport()
3799 Вызывает GetOuterULandscapeSplinesComponent()->Segments.AddUnique(this)
3801 Если (Connections[0].ControlPoint != nullptr)
3803   Вызывает Connections[0].ControlPoint->ConnectedSegments.AddUnique(FLandscapeSplineConnection(this, 0))
3804   Вызывает Connections[1].ControlPoint->ConnectedSegments.AddUnique(FLandscapeSplineConnection(this, 1))
```

<a id="sym-1454098"></a>

## ULandscapeSplineSegment::PostEditChangeProperty

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 3808 · function

```
void ULandscapeSplineSegment::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 3808–3835

```
3810 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
3813 Если (Connections[0].SocketName != NAME_None)
3815   Записывает в Connections[0].TangentLen значение FMath::Abs(Connections[0].TangentLen)
3817 Если (Connections[1].SocketName != NAME_None)
3819   Записывает в Connections[1].TangentLen значение FMath::Abs(Connections[1].TangentLen)
3825 Если (!bHackIsUndoingSplines)
3827   Объявляет — const bool bUpdateCollision = PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive;
3828   Вызывает UpdateSplinePoints(bUpdateCollision)
3831 Если (PropertyChangedEvent.ChangeType == EPropertyChangeType::ValueSet)
3833   Вызывает GetOuterChecked()->RequestSplineLayerUpdate()
```

<a id="sym-1454099"></a>

## ULandscapeSplineSegment::GetOuterSafe

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 3837 · function

```
ULandscapeSplinesComponent * ULandscapeSplineSegment::GetOuterSafe() const
```

AST · строки 3837–3840

```
3839 Возвращает !HasAnyFlags(RF_ClassDefaultObject) ? Cast<ULandscapeSplinesComponent>(GetOuter()) : nullptr
```

<a id="sym-1454100"></a>

## ULandscapeSplineSegment::GetOuterChecked

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 3842 · function

```
ULandscapeSplinesComponent * ULandscapeSplineSegment::GetOuterChecked() const
```

AST · строки 3842–3846

```
3844 Вызывает check(!HasAnyFlags(RF_ClassDefaultObject))
3845 Возвращает CastChecked<ULandscapeSplinesComponent>(GetOuter())
```

<a id="sym-1454101"></a>

## ULandscapeSplineControlPoint::GetOuterSafe

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 3848 · function

```
ULandscapeSplinesComponent * ULandscapeSplineControlPoint::GetOuterSafe() const
```

AST · строки 3848–3851

```
3850 Возвращает !HasAnyFlags(RF_ClassDefaultObject) ? Cast<ULandscapeSplinesComponent>(GetOuter()) : nullptr
```

<a id="sym-1454102"></a>

## ULandscapeSplineControlPoint::GetOuterChecked

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 3853 · function

```
ULandscapeSplinesComponent * ULandscapeSplineControlPoint::GetOuterChecked() const
```

AST · строки 3853–3857

```
3855 Вызывает check(!HasAnyFlags(RF_ClassDefaultObject))
3856 Возвращает CastChecked<ULandscapeSplinesComponent>(GetOuter())
```

<a id="sym-1454103"></a>

## ALandscapeProxy::CreateSplineComponent

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 3859 · function

```
void ALandscapeProxy::CreateSplineComponent()
```

AST · строки 3859–3862

```
3861 Вызывает CreateSplineComponent(FVector(1.0f) / GetRootComponent()->GetRelativeScale3D())
```

<a id="sym-1454104"></a>

## ALandscapeProxy::CreateSplineComponent

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 3864 · function

```
void ALandscapeProxy::CreateSplineComponent(const FVector & Scale3D)
```

AST · строки 3864–3877

```
3866 Вызывает check(SplineComponent == nullptr)
3867 Вызывает Modify()
3868 Записывает в SplineComponent значение NewObject<ULandscapeSplinesComponent>(this, NAME_None, RF_Transactional)
3869 Вызывает SplineComponent->SetRelativeScale3D_Direct(Scale3D)
3870 Вызывает SplineComponent->AttachToComponent(GetRootComponent(), FAttachmentTransformRules::KeepRelativeTransform)
3871 Вызывает SplineComponent->ShowSplineEditorMesh(true)
3873 Если (RootComponent && RootComponent->IsRegistered())
3875   Вызывает SplineComponent->RegisterComponent()
```

<a id="sym-1454105"></a>

## ULandscapeInfo::MoveControlPoint

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 3879 · function

```
void ULandscapeInfo::MoveControlPoint(ULandscapeSplineControlPoint * InControlPoint,TScriptInterface<ILandscapeSplineInterface> From,TScriptInterface<ILandscapeSplineInterface> To)
```

AST · строки 3879–3947

```
3881 Объявляет — ULandscapeSplinesComponent* ToSplineComponent = To->GetSplinesComponent();
3882 Объявляет — ULandscapeSplinesComponent* FromSplineComponent = From->GetSplinesComponent();
3883 Если (ToSplineComponent == nullptr)
3885   Вызывает To->CreateSplineComponent(FromSplineComponent->GetRelativeScale3D())
3886   Записывает в ToSplineComponent значение To->GetSplinesComponent()
3887   Вызывает check(ToSplineComponent)
3890 Если (InControlPoint->GetOuterULandscapeSplinesComponent() == ToSplineComponent)
3892   Завершает вызов без значения
3894 Вызывает check(InControlPoint->GetOuterULandscapeSplinesComponent() == FromSplineComponent)
3896 Вызывает UE_LOGF(LogLandscape, Display, "ULandscapeInfo::MoveControlPoint:  move %ls, from %ls, to %ls.", *InControlPoint->GetName(), *FromSplineComponent->GetOwner()->GetActorNameOrLabel(), *ToSplineComponent->GetOwner()->GetActorNameOrLabel())
3899 Вызывает ToSplineComponent->Modify()
3900 Вызывает InControlPoint->Modify()
3902 Объявляет — const FTransform FromComponentTransform = FromSplineComponent->GetComponentTransform();
3903 Объявляет — const FTransform ToComponentTransform = ToSplineComponent->GetComponentTransform();
3905 Объявляет — const FTransform OldToNewTransform = // (From-->To) == (From-->World) * (World-->To) == From * Inverse(To) FromComponentTransform.GetRelativeTransform(ToComponentTransform);
3909 Если (InControlPoint->LocalMeshComponent)
3911   Вызывает InControlPoint->LocalMeshComponent->Modify()
3912   Вызывает InControlPoint->LocalMeshComponent->UnregisterComponent()
3913   Вызывает InControlPoint->LocalMeshComponent->DestroyComponent()
3914   Вызывает FromSplineComponent->Modify()
3915   Вызывает FromSplineComponent->MeshComponentLocalOwnersMap.Remove(InControlPoint->LocalMeshComponent)
3916   Записывает в InControlPoint->LocalMeshComponent значение nullptr
3919 Объявляет — TMap<ULandscapeSplinesComponent*, UControlPointMeshComponent*> ForeignMeshComponents = InControlPoint->GetForeignMeshComponents();
3920 Перебор — for (auto Pair : ForeignMeshComponents)
3922   Вызывает Pair.Key->RemoveForeignMeshComponent(InControlPoint, Pair.Value)
3923   Вызывает Pair.Value->Modify()
3924   Вызывает Pair.Value->UnregisterComponent()
3925   Вызывает Pair.Value->DestroyComponent()
3929 Вызывает FromSplineComponent->ControlPoints.Remove(InControlPoint)
3930 Вызывает InControlPoint->Rename(nullptr, ToSplineComponent)
3931 Вызывает ToSplineComponent->ControlPoints.Add(InControlPoint)
3933 Записывает в InControlPoint->Location значение OldToNewTransform.TransformPosition(InControlPoint->Location)
3934 Записывает в InControlPoint->Rotation значение FRotator(OldToNewTransform.TransformRotation(InControlPoint->Rotation.Quaternion()))
3936 Объявляет — const bool bUpdateCollision = true;
3937 Объявляет — const bool bUpdateSegments = false;
3938 Объявляет — const bool bUpdateMeshLevel = false;
3939 Вызывает InControlPoint->UpdateSplinePoints(bUpdateCollision, bUpdateSegments, bUpdateMeshLevel)
3942 Перебор — for (const FLandscapeSplineConnection& Connection : InControlPoint->ConnectedSegments)
3945   Вызывает MoveSegment(Connection.Segment, From, To)
```

<a id="sym-1454106"></a>

## ULandscapeInfo::MoveSegment

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 3949 · function

```
void ULandscapeInfo::MoveSegment(ULandscapeSplineSegment * InSegment,TScriptInterface<ILandscapeSplineInterface> From,TScriptInterface<ILandscapeSplineInterface> To)
```

AST · строки 3949–4012

```
3951 Объявляет — AActor* ToActor = CastChecked<AActor>(To.GetObject());
3952 Вызывает ToActor->Modify()
3954 Объявляет — AActor* FromActor = CastChecked<AActor>(From.GetObject());
3955 Объявляет — ULandscapeSplinesComponent* ToSplineComponent = To->GetSplinesComponent();
3956 Объявляет — ULandscapeSplinesComponent* FromSplineComponent = From->GetSplinesComponent();
3958 Если (ToSplineComponent == nullptr)
3960   Вызывает To->CreateSplineComponent(FromSplineComponent->GetRelativeScale3D())
3961   Записывает в ToSplineComponent значение To->GetSplinesComponent()
3962   Вызывает check(ToSplineComponent)
3965 Если (InSegment->GetOuterULandscapeSplinesComponent() == ToSplineComponent)
3967   Завершает вызов без значения
3969 Вызывает check(InSegment->GetOuterULandscapeSplinesComponent() == FromSplineComponent)
3971 Вызывает UE_LOGF(LogLandscape, Display, "ULandscapeInfo::MoveSegment:  move %ls, from %ls, to %ls.", *InSegment->GetName(), *FromSplineComponent->GetOwner()->GetActorNameOrLabel(), *ToSplineComponent->GetOwner()->GetActorNameOrLabel())
3974 Вызывает ToSplineComponent->Modify()
3975 Вызывает InSegment->Modify()
3978 Перебор — for (auto& MeshComponent : InSegment->LocalMeshComponents)
3980   Вызывает MeshComponent->Modify()
3981   Вызывает MeshComponent->UnregisterComponent()
3982   Вызывает MeshComponent->DestroyComponent()
3983   Вызывает FromActor->Modify()
3984   Вызывает FromSplineComponent->MeshComponentLocalOwnersMap.Remove(MeshComponent)
3986 Вызывает InSegment->LocalMeshComponents.Empty()
3988 Объявляет — TMap<ULandscapeSplinesComponent*, TArray<USplineMeshComponent*>> ForeignMeshComponents = InSegment->GetForeignMeshComponents();
3989 Перебор — for (auto Pair : ForeignMeshComponents)
3991   Вызывает Pair.Key->RemoveAllForeignMeshComponents(InSegment)
3992   Перебор — for (auto MeshComponent : Pair.Value)
3994     Вызывает MeshComponent->Modify()
3995     Вызывает MeshComponent->UnregisterComponent()
3996     Вызывает MeshComponent->DestroyComponent()
4001 Вызывает FromSplineComponent->Segments.Remove(InSegment)
4002 Вызывает InSegment->Rename(nullptr, ToSplineComponent)
4003 Вызывает ToSplineComponent->Segments.Add(InSegment)
4006 Вызывает MoveControlPoint(InSegment->Connections[0].ControlPoint, From, To)
4007 Вызывает MoveControlPoint(InSegment->Connections[1].ControlPoint, From, To)
4009 Объявляет — const bool bUpdateCollision = true;
4010 Объявляет — const bool bUpdateMeshLevel = false;
4011 Вызывает InSegment->UpdateSplinePoints(bUpdateCollision, bUpdateMeshLevel)
```

<a id="sym-1454107"></a>

## ULandscapeInfo::MoveSplineToLevel

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 4014 · function

```
void ULandscapeInfo::MoveSplineToLevel(ULandscapeSplineControlPoint * InControlPoint,ULevel * TargetLevel)
```

AST · строки 4014–4029

```
4016 Объявляет — ALandscapeProxy* FromProxy = InControlPoint->GetTypedOuter<ALandscapeProxy>();
4017 Если (FromProxy->GetLevel() == TargetLevel)
4019   Завершает вызов без значения
4022 Объявляет — ALandscapeProxy* ToProxy = GetLandscapeProxyForLevel(TargetLevel);
4023 Если (!ToProxy)
4025   Завершает вызов без значения
4028 Вызывает MoveSplineToProxy(InControlPoint, ToProxy)
```

<a id="sym-1454108"></a>

## ULandscapeInfo::MoveSplineToProxy

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 4031 · function

```
void ULandscapeInfo::MoveSplineToProxy(ULandscapeSplineControlPoint * InControlPoint,ALandscapeProxy * InLandscapeProxy)
```

Передаёт управление MoveSpline с аргументами InControlPoint, InLandscapeProxy. Сам вызов записан как отдельная инструкция.

AST · строки 4031–4034

```
4033 Вызывает MoveSpline(InControlPoint, InLandscapeProxy)
```

<a id="sym-1454109"></a>

## ULandscapeInfo::MoveSpline

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 4036 · function

```
void ULandscapeInfo::MoveSpline(ULandscapeSplineControlPoint * InControlPoint,TScriptInterface<ILandscapeSplineInterface> InNewOwner)
```

AST · строки 4036–4061

```
4038 Объявляет — bool bUpdateBounds = false;
4040 Объявляет — ULandscapeSplinesComponent* FromSplineComponent = InControlPoint->GetOuterChecked();
4041 Объявляет — TScriptInterface<ILandscapeSplineInterface> From(FromSplineComponent->GetOwner());
4042 Если (From == InNewOwner)
4044   Завершает вызов без значения
4047 Вызывает UE_LOGF(LogLandscape, Display, "ULandscapeInfo::MoveSpline - ControlPoint %ls. Deleting actor %ls. Merging spline data to %ls.", *InControlPoint->GetName(), *FromSplineComponent->GetOwner()->GetActorNameOrLabel(), *Cast<AActor>(InNewOwner.GetObject())->GetActorNameOrLabel())
4050 Записывает в bUpdateBounds значение true
4051 Вызывает From.GetObject()->Modify()
4052 Вызывает FromSplineComponent->Modify()
4053 Вызывает FromSplineComponent->MarkRenderStateDirty()
4054 Вызывает MoveControlPoint(InControlPoint, From, InNewOwner)
4055 Вызывает FromSplineComponent->UpdateBounds()
4057 Если (bUpdateBounds)
4059   Вызывает InNewOwner->GetSplinesComponent()->UpdateBounds()
```

<a id="sym-1454110"></a>

## ULandscapeInfo::MoveSplinesToLevel

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 4063 · function

```
void ULandscapeInfo::MoveSplinesToLevel(ULandscapeSplinesComponent * InSplineComponent,ULevel * TargetLevel)
```

AST · строки 4063–4078

```
4065 Объявляет — ALandscapeProxy* FromProxy = InSplineComponent->GetTypedOuter<ALandscapeProxy>();
4066 Если (FromProxy->GetLevel() == TargetLevel)
4068   Завершает вызов без значения
4071 Объявляет — ALandscapeProxy* ToProxy = GetLandscapeProxyForLevel(TargetLevel);
4072 Если (!ToProxy)
4074   Завершает вызов без значения
4077 Вызывает MoveSplines(InSplineComponent, ToProxy)
```

<a id="sym-1454111"></a>

## ULandscapeInfo::MoveSplinesToProxy

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 4081 · function

```
void ULandscapeInfo::MoveSplinesToProxy(ULandscapeSplinesComponent * InSplineComponent,ALandscapeProxy * InLandscapeProxy)
```

AST · строки 4081–4086

```
4083 Вызывает MoveSplines(InSplineComponent, InLandscapeProxy)
4085 Вызывает check(InSplineComponent->ControlPoints.Num() == 0 && InSplineComponent->Segments.Num() == 0)
```

<a id="sym-1454112"></a>

## ULandscapeInfo::MoveSplines

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 4090 · function

```
void ULandscapeInfo::MoveSplines(ULandscapeSplinesComponent * InSplineComponent,TScriptInterface<ILandscapeSplineInterface> InNewOwner)
```

AST · строки 4090–4099

```
4092 Вызывает check(InSplineComponent != InNewOwner->GetSplinesComponent())
4094 Вызывает InSplineComponent->ForEachControlPoint([this, InNewOwner](ULandscapeSplineControlPoint* ControlPoint) { // Even if ControlPoints are part of same connected spline they will be skipped if already moved MoveSpline(ControlPoint, InNewOwner); })
```

<a id="sym-1454113"></a>

## ULandscapeInfo::MoveSplines::__anon40f6fd560602

Source/Runtime/Landscape/Private/LandscapeSplines.cpp, строка 4095 · function

```
ULandscapeInfo::MoveSplines::__anon40f6fd560602(ULandscapeSplineControlPoint* ControlPoint)
```

Лямбда AST · строки 4095–4098

```
4094 Захват лямбды — [this, InNewOwner]
4097 Вызывает MoveSpline(ControlPoint, InNewOwner)
```

<a id="sym-1454114"></a>

## UE::Landscape::DumpLandscapeWeightmapAllocations

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 108 · function

```
void UE::Landscape::DumpLandscapeWeightmapAllocations(const TArray<FString> & Args)
```

AST · строки 108–186

```
110 Объявляет — bool bDumpDetails = false;
112 Перебор — for (const FString& Arg : Args)
114   Если (FParse::Param(*Arg, TEXT("details")))
116     Записывает в bDumpDetails значение true
121 Перебор — for (const FWorldContext& WorldContext : GEngine->GetWorldContexts())
123   Если (UWorld* World = WorldContext.World())
125     Вызывает UE_LOGF(LogLandscape, Log, "In World: %ls", *World->GetFullName())
127     Если (ULandscapeSubsystem* LandscapeSubsystem = World->GetSubsystem<ULandscapeSubsystem>())
129       Вызывает LandscapeSubsystem->ForEachLandscapeInfo([&](ULandscapeInfo* LandscapeInfo) { TMap<FName, int32> TargetLayerToNumComponents; const FString& LandscapeName = LandscapeInfo->GetLandscapeProxy()->GetActorNameOrLabel(); UE_LOGF(LogLandscape, Log, "- Landscape: %ls", *LandscapeName); LandscapeInfo->ForEachLandscapeProxy([&TargetLayerToNumComponents, &bDumpDetails, &LandscapeName](ALandscapeProxy* LandscapeProxy) { for (ULandscapeComponent* Component : LandscapeProxy->LandscapeComponents) { TSet<FName> ComponentLayerNameSet; for (const FWeightmapLayerAllocationInfo& AllocInfo : Component->GetWeightmapLayerAllocations()) { if (AllocInfo.IsAllocated()) { check(AllocInfo.LayerInfo != nullptr); FName LayerName = AllocInfo.LayerInfo->GetLayerName(); TargetLayerToNumComponents.FindOrAdd(LayerName)++; ComponentLayerNameSet.Add(LayerName); } } // Detailed print option if (bDumpDetails) { const FString& ComponentName = Component->GetName(); const FString& ProxyName = LandscapeProxy->GetActorNameOrLabel(); UE_LOGF(LogLandscape, Log, "	Proxy: %ls, Component: %ls [%ls]", *ProxyName, *ComponentName, *Component->GetSectionBase().ToString()); UE_LOGF(LogLandscape, Log, "	- Target Layers: %d", ComponentLayerNameSet.Num()); ComponentLayerNameSet.Sort(FNameLexicalLess()); for (const FName& LayerName : ComponentLayerNameSet) { UE_LOGF(LogLandscape, Log, "	- %ls", *LayerName.ToString()); } } } return true; }); // Print the total layers and their names UE_LOGF(LogLandscape, Log, "Number of unique Target Layers: %d", TargetLayerToNumComponents.Num()); TargetLayerToNumComponents.KeySort(FNameLexicalLess()); for (const TPair<FName, int32>& Pair : TargetLayerToNumComponents) { UE_LOGF(LogLandscape, Log, "- %ls, used in %d landscape components", *Pair.Key.ToString(), Pair.Value); } return true; })
```

<a id="sym-1454115"></a>

## UE::Landscape::DumpLandscapeWeightmapAllocations::__anonfd0026c70102

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 130 · function

```
UE::Landscape::DumpLandscapeWeightmapAllocations::__anonfd0026c70102(ULandscapeInfo* LandscapeInfo)
```

Лямбда AST · строки 130–182

```
129 Захват лямбды — [&]
131 Объявляет — TMap<FName, int32> TargetLayerToNumComponents;
133 Объявляет — const FString& LandscapeName = LandscapeInfo->GetLandscapeProxy()->GetActorNameOrLabel();
134 Вызывает UE_LOGF(LogLandscape, Log, "- Landscape: %ls", *LandscapeName)
136 Вызывает LandscapeInfo->ForEachLandscapeProxy([&TargetLayerToNumComponents, &bDumpDetails, &LandscapeName](ALandscapeProxy* LandscapeProxy) { for (ULandscapeComponent* Component : LandscapeProxy->LandscapeComponents) { TSet<FName> ComponentLayerNameSet; for (const FWeightmapLayerAllocationInfo& AllocInfo : Component->GetWeightmapLayerAllocations()) { if (AllocInfo.IsAllocated()) { check(AllocInfo.LayerInfo != nullptr); FName LayerName = AllocInfo.LayerInfo->GetLayerName(); TargetLayerToNumComponents.FindOrAdd(LayerName)++; ComponentLayerNameSet.Add(LayerName); } } // Detailed print option if (bDumpDetails) { const FString& ComponentName = Component->GetName(); const FString& ProxyName = LandscapeProxy->GetActorNameOrLabel(); UE_LOGF(LogLandscape, Log, "	Proxy: %ls, Component: %ls [%ls]", *ProxyName, *ComponentName, *Component->GetSectionBase().ToString()); UE_LOGF(LogLandscape, Log, "	- Target Layers: %d", ComponentLayerNameSet.Num()); ComponentLayerNameSet.Sort(FNameLexicalLess()); for (const FName& LayerName : ComponentLayerNameSet) { UE_LOGF(LogLandscape, Log, "	- %ls", *LayerName.ToString()); } } } return true; })
172 Вызывает UE_LOGF(LogLandscape, Log, "Number of unique Target Layers: %d", TargetLayerToNumComponents.Num())
174 Вызывает TargetLayerToNumComponents.KeySort(FNameLexicalLess())
176 Перебор — for (const TPair<FName, int32>& Pair : TargetLayerToNumComponents)
178   Вызывает UE_LOGF(LogLandscape, Log, "- %ls, used in %d landscape components", *Pair.Key.ToString(), Pair.Value)
181 Возвращает true
```

<a id="sym-1454116"></a>

## UE::Landscape::DumpLandscapeWeightmapAllocations::__anonfd0026c70102::__anonfd0026c70202

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 137 · function

```
UE::Landscape::DumpLandscapeWeightmapAllocations::__anonfd0026c70102::__anonfd0026c70202(ALandscapeProxy* LandscapeProxy)
```

Лямбда AST · строки 137–169

```
136 Захват лямбды — [&TargetLayerToNumComponents, &bDumpDetails, &LandscapeName]
138 Перебор — for (ULandscapeComponent* Component : LandscapeProxy->LandscapeComponents)
140   Объявляет — TSet<FName> ComponentLayerNameSet;
141   Перебор — for (const FWeightmapLayerAllocationInfo& AllocInfo : Component->GetWeightmapLayerAllocations())
143     Если (AllocInfo.IsAllocated())
145       Вызывает check(AllocInfo.LayerInfo != nullptr)
146       Объявляет — FName LayerName = AllocInfo.LayerInfo->GetLayerName();
147       Операция — TargetLayerToNumComponents.FindOrAdd(LayerName)++
148       Вызывает ComponentLayerNameSet.Add(LayerName)
153   Если (bDumpDetails)
155     Объявляет — const FString& ComponentName = Component->GetName();
156     Объявляет — const FString& ProxyName = LandscapeProxy->GetActorNameOrLabel();
157     Вызывает UE_LOGF(LogLandscape, Log, "	Proxy: %ls, Component: %ls [%ls]", *ProxyName, *ComponentName, *Component->GetSectionBase().ToString())
158     Вызывает UE_LOGF(LogLandscape, Log, "	- Target Layers: %d", ComponentLayerNameSet.Num())
160     Вызывает ComponentLayerNameSet.Sort(FNameLexicalLess())
162     Перебор — for (const FName& LayerName : ComponentLayerNameSet)
164       Вызывает UE_LOGF(LogLandscape, Log, "	- %ls", *LayerName.ToString())
168 Возвращает true
```

<a id="sym-1454117"></a>

## UE::Landscape::HasModifiedLandscapes

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 196 · function

```
bool UE::Landscape::HasModifiedLandscapes()
```

AST · строки 196–210

```
198 Если (GEditor)
200   Если (UWorld* World = GEditor->GetEditorWorldContext().World())
202     Если (ULandscapeSubsystem* LandscapeSubsystem = World->GetSubsystem<ULandscapeSubsystem>())
204       Возвращает LandscapeSubsystem->HasModifiedLandscapes()
209 Возвращает false
```

<a id="sym-1454118"></a>

## UE::Landscape::SaveModifiedLandscapes

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 212 · function

```
void UE::Landscape::SaveModifiedLandscapes(UE::Landscape::EBuildFlags InBuildFlags)
```

AST · строки 212–224

```
214 Если (GEditor)
216   Если (UWorld* World = GEditor->GetEditorWorldContext().World())
218     Если (ULandscapeSubsystem* LandscapeSubsystem = World->GetSubsystem<ULandscapeSubsystem>())
220       Вызывает LandscapeSubsystem->SaveModifiedLandscapes(InBuildFlags)
```

<a id="sym-1454119"></a>

## UE::Landscape::MarkModifiedLandscapesAsDirty

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 226 · function

```
void UE::Landscape::MarkModifiedLandscapesAsDirty(EBuildFlags InBuildFlags)
```

AST · строки 226–238

```
228 Если (GEditor)
230   Если (UWorld* World = GEditor->GetEditorWorldContext().World())
232     Если (ULandscapeSubsystem* LandscapeSubsystem = World->GetSubsystem<ULandscapeSubsystem>())
234       Вызывает LandscapeSubsystem->MarkModifiedLandscapesAsDirty(InBuildFlags)
```

<a id="sym-1454120"></a>

## UE::Landscape::BuildGrassMaps

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 240 · function

```
void UE::Landscape::BuildGrassMaps(EBuildFlags InBuildFlags)
```

AST · строки 240–252

```
242 Если (GEditor)
244   Если (UWorld* World = GEditor->GetEditorWorldContext().World())
246     Если (ULandscapeSubsystem* LandscapeSubsystem = World->GetSubsystem<ULandscapeSubsystem>())
248       Вызывает LandscapeSubsystem->BuildGrassMaps(InBuildFlags)
```

<a id="sym-1454121"></a>

## UE::Landscape::BuildPhysicalMaterial

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 254 · function

```
void UE::Landscape::BuildPhysicalMaterial(EBuildFlags InBuildFlags)
```

AST · строки 254–266

```
256 Если (GEditor)
258   Если (UWorld* World = GEditor->GetEditorWorldContext().World())
260     Если (ULandscapeSubsystem* LandscapeSubsystem = World->GetSubsystem<ULandscapeSubsystem>())
262       Вызывает LandscapeSubsystem->BuildPhysicalMaterial(InBuildFlags)
```

<a id="sym-1454122"></a>

## UE::Landscape::BuildNanite

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 268 · function

```
void UE::Landscape::BuildNanite(EBuildFlags InBuildFlags)
```

AST · строки 268–280

```
270 Если (GEditor)
272   Если (UWorld* World = GEditor->GetEditorWorldContext().World())
274     Если (ULandscapeSubsystem* LandscapeSubsystem = World->GetSubsystem<ULandscapeSubsystem>())
276       Вызывает LandscapeSubsystem->BuildNanite(InBuildFlags)
```

<a id="sym-1454123"></a>

## UE::Landscape::BuildAll

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 282 · function

```
void UE::Landscape::BuildAll(EBuildFlags InBuildFlags)
```

AST · строки 282–294

```
284 Если (GEditor)
286   Если (UWorld* World = GEditor->GetEditorWorldContext().World())
288     Если (ULandscapeSubsystem* LandscapeSubsystem = World->GetSubsystem<ULandscapeSubsystem>())
290       Вызывает LandscapeSubsystem->BuildAll(InBuildFlags)
```

<a id="sym-1454124"></a>

## ULandscapeSubsystem::ULandscapeSubsystem

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 305 · function

```
ULandscapeSubsystem::ULandscapeSubsystem()
```

AST · строки 305–307

```
306 Пустое тело функции.
```

<a id="sym-1454125"></a>

## ULandscapeSubsystem::~ULandscapeSubsystem

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 309 · function

```
ULandscapeSubsystem::~ULandscapeSubsystem()
```

AST · строки 309–311

```
310 Пустое тело функции.
```

<a id="sym-1454126"></a>

## ULandscapeSubsystem::RegisterActor

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 313 · function

```
void ULandscapeSubsystem::RegisterActor(ALandscapeProxy * Proxy)
```

AST · строки 313–351

```
315 Вызывает check(Proxy != nullptr)
316 Вызывает SUBSYSTEM_DEBUG_LOG_REGISTER(TEXT("ULandscapeSubsystem::RegisterActor %p %s (%s) to subsystem %p in world %p (%s)"), Proxy, *Proxy->GetFullName(), *Proxy->GetClass()->GetName(), this, GetWorld(), *GetWorld()->GetName())
319 Объявляет — TObjectPtr<ALandscapeProxy> ProxyPtr(Proxy);
322 Если (Proxy->bIsRegisteredWithSubsystem)
324   Вызывает check(Proxy->RegisteredToSubsystem == this)
325   Вызывает check(Proxies.Contains(ProxyPtr))
326   Завершает вызов без значения
328 Вызывает check(Proxy->RegisteredToSubsystem == nullptr)
329 Вызывает check(!Proxies.Contains(ProxyPtr))
330 Вызывает Proxies.Add(ProxyPtr)
332 Если (ALandscape* LandscapeActor = Cast<ALandscape>(Proxy))
334   Объявляет — TObjectPtr<ALandscape> LandscapeActorPtr(LandscapeActor);
335   Вызывает LandscapeActors.AddUnique(LandscapeActorPtr)
337 Иначе
337   Если (!IsRunningCookCommandlet())
339     Если (ALandscapeStreamingProxy* StreamingProxy = Cast<ALandscapeStreamingProxy>(Proxy))
342       Если (USceneComponent* RootComponent = StreamingProxy->GetRootComponent())
344         Вызывает RootComponent->TransformUpdated.AddUObject(this, &ULandscapeSubsystem::OnProxyMoved)
349 Записывает в Proxy->bIsRegisteredWithSubsystem значение true
350 Записывает в Proxy->RegisteredToSubsystem значение this
```

<a id="sym-1454127"></a>

## ULandscapeSubsystem::UnregisterActor

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 353 · function

```
void ULandscapeSubsystem::UnregisterActor(ALandscapeProxy * Proxy)
```

AST · строки 353–401

```
355 Вызывает check(Proxy != nullptr)
356 Вызывает SUBSYSTEM_DEBUG_LOG_REGISTER(TEXT("ULandscapeSubsystem::UnregisterActor %p %s (%s) to subsystem %p in world %p (%s)"), Proxy, *Proxy->GetFullName(), *Proxy->GetClass()->GetName(), this, GetWorld(), *GetWorld()->GetName())
359 Объявляет — TObjectPtr<ALandscapeProxy> ProxyPtr(Proxy);
362 Если (!Proxy->bIsRegisteredWithSubsystem)
364   Вызывает check(Proxy->RegisteredToSubsystem == nullptr)
365   Вызывает check(!Proxies.Contains(ProxyPtr))
366   Завершает вызов без значения
368 Если (Proxy->RegisteredToSubsystem != this)
370   Вызывает UE_LOGF(LogLandscape, Warning, "Landscape Proxy %ls was registered to world '%ls' but is being unregistered from world '%ls', this may indicate that worlds were changed without re-registering actors, which may cause issues in the landscape system.  We will assume it should be unregistered from the original world.", *Proxy->GetFullName(), *Proxy->RegisteredToSubsystem->GetWorld()->GetName(), *GetWorld()->GetName())
374   Вызывает Proxy->RegisteredToSubsystem->UnregisterActor(Proxy)
375   Завершает вызов без значения
377 Объявляет — int32 RemovedCount = Proxies.Remove(ProxyPtr);
378 Вызывает check(RemovedCount == 1)
380 Если (ALandscape* LandscapeActor = Cast<ALandscape>(Proxy))
382   Объявляет — TObjectPtr<ALandscape> LandscapeActorPtr(LandscapeActor);
383   Вызывает LandscapeActors.Remove(LandscapeActorPtr)
385 Иначе
385   Если (!IsRunningCookCommandlet())
387     Если (ALandscapeStreamingProxy* StreamingProxy = Cast<ALandscapeStreamingProxy>(Proxy))
389       Вызывает StreamingProxiesNeedingReregister.Remove(StreamingProxy)
392       Если (USceneComponent* RootComponent = StreamingProxy->GetRootComponent())
394         Вызывает RootComponent->TransformUpdated.RemoveAll(this)
399 Записывает в Proxy->bIsRegisteredWithSubsystem значение false
400 Записывает в Proxy->RegisteredToSubsystem значение nullptr
```

<a id="sym-1454128"></a>

## ULandscapeSubsystem::AddReferencedObjects

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 403 · function

```
void ULandscapeSubsystem::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 403–412

```
405 Вызывает Super::AddReferencedObjects(InThis, Collector)
406 Объявляет — ULandscapeSubsystem* const TypedThis = Cast<ULandscapeSubsystem>(InThis);
408 Перебор — for (auto Pair : TypedThis->Groups)
410   Вызывает FLandscapeGroup::AddReferencedObjects(Pair.Value, Collector)
```

<a id="sym-1454129"></a>

## ULandscapeSubsystem::Initialize

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 414 · function

```
void ULandscapeSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 414–464

```
416 Вызывает Super::Initialize(Collection)
418 Если (UWorld* World = GetWorld())
420   Если (AWorldSettings* WorldSettings = World->GetWorldSettings())
422     Записывает в OnNaniteWorldSettingsChangedHandle значение WorldSettings->OnNaniteSettingsChanged.AddUObject(this, &ULandscapeSubsystem::OnNaniteWorldSettingsChanged)
426 Вызывает FWorldDelegates::LevelRemovedFromWorld.AddUObject(this, &ULandscapeSubsystem::OnLevelRemovedFromWorld)
428 Объявляет — static IConsoleVariable* NaniteEnabledCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Nanite"));
429 Если (NaniteEnabledCVar && !NaniteEnabledCVar->OnChangedDelegate().IsBoundToObject(this))
431   Вызывает NaniteEnabledCVar->OnChangedDelegate().AddUObject(this, &ULandscapeSubsystem::OnNaniteEnabledChanged)
434 Объявляет — static IConsoleVariable* LandscapeNaniteEnabledCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("landscape.RenderNanite"));
435 Если (LandscapeNaniteEnabledCVar && !LandscapeNaniteEnabledCVar->OnChangedDelegate().IsBoundToObject(this))
437   Вызывает LandscapeNaniteEnabledCVar->OnChangedDelegate().AddUObject(this, &ULandscapeSubsystem::OnNaniteEnabledChanged)
440 Записывает в TextureStreamingManager значение new FLandscapeTextureStreamingManager()
441 Вызывает check(TextureStreamingManager)
443 Записывает в GrassMapsBuilder значение new FLandscapeGrassMapsBuilder(GetWorld(), *TextureStreamingManager)
445 Ветка препроцессора — #if WITH_EDITOR
446   Записывает в PhysicalMaterialBuilder значение new FLandscapePhysicalMaterialBuilder(GetWorld())
448   Если (!IsRunningCommandlet())
450     Записывает в NotificationManager значение new FLandscapeNotificationManager()
455 Записывает в OnScalabilityChangedHandle значение Scalability::OnScalabilitySettingsChanged.AddLambda([](const Scalability::FQualityLevels& QualityLevels) { for (auto* LandscapeComponent : TObjectRange<ULandscapeComponent>(RF_ClassDefaultObject | RF_ArchetypeObject, true, EInternalObjectFlags::Garbage)) { LandscapeComponent->MarkRenderStateDirty(); } })
463 Вызывает FCoreUObjectDelegates::GetPostGarbageCollect().AddUObject(this, &ULandscapeSubsystem::HandlePostGarbageCollect)
```

<a id="sym-1454130"></a>

## ULandscapeSubsystem::Initialize::__anonfd0026c70302

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 456 · function

```
ULandscapeSubsystem::Initialize::__anonfd0026c70302(const Scalability::FQualityLevels& QualityLevels)
```

Лямбда AST · строки 456–461

```
455 Захват лямбды — []
457 Перебор — for (auto* LandscapeComponent : TObjectRange<ULandscapeComponent>(RF_ClassDefaultObject | RF_ArchetypeObject, true, EInternalObjectFlags::Garbage))
459   Вызывает LandscapeComponent->MarkRenderStateDirty()
```

<a id="sym-1454131"></a>

## ULandscapeSubsystem::Deinitialize

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 466 · function

```
void ULandscapeSubsystem::Deinitialize()
```

AST · строки 466–525

```
468 Вызывает FCoreUObjectDelegates::GetPostGarbageCollect().RemoveAll(this)
470 Если (OnNaniteWorldSettingsChangedHandle.IsValid())
472   Объявляет — UWorld* World = GetWorld();
473   Вызывает check(World != nullptr)
475   Объявляет — AWorldSettings* WorldSettings = World->GetWorldSettings();
476   Вызывает check(WorldSettings != nullptr)
478   Вызывает WorldSettings->OnNaniteSettingsChanged.Remove(OnNaniteWorldSettingsChangedHandle)
479   Вызывает OnNaniteWorldSettingsChangedHandle.Reset()
482 Вызывает FWorldDelegates::LevelRemovedFromWorld.RemoveAll(this)
484 Объявляет — static IConsoleVariable* NaniteEnabledCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Nanite"));
485 Если (NaniteEnabledCVar)
487   Вызывает NaniteEnabledCVar->OnChangedDelegate().RemoveAll(this)
490 Объявляет — static IConsoleVariable* LandscapeNaniteEnabledCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("landscape.RenderNanite"));
491 Если (LandscapeNaniteEnabledCVar)
493   Вызывает LandscapeNaniteEnabledCVar->OnChangedDelegate().RemoveAll(this)
496 Вызывает Scalability::OnScalabilitySettingsChanged.Remove(OnScalabilityChangedHandle)
498 Ветка препроцессора — #if WITH_EDITOR
500   Объявляет — const bool bAllNaniteBuildsDone = FinishAllNaniteBuildsInFlightNow(ULandscapeSubsystem::EFinishAllNaniteBuildsInFlightFlags::Default);
502   Вызывает check(bAllNaniteBuildsDone && (NaniteBuildsInFlight == 0))
504   Операция — delete PhysicalMaterialBuilder
505   Операция — delete NotificationManager
508 Операция — delete GrassMapsBuilder
509 Операция — delete TextureStreamingManager
512 Перебор — for (auto Pair : Groups)
514   Объявляет — FLandscapeGroup* Group = Pair.Value;
515   Операция — delete Group
517 Вызывает Groups.Empty()
519 Вызывает StreamingProxiesNeedingReregister.Empty()
521 Вызывает Proxies.Empty()
522 Вызывает LandscapeActors.Empty()
524 Вызывает Super::Deinitialize()
```

<a id="sym-1454132"></a>

## ULandscapeSubsystem::HandlePostGarbageCollect

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 527 · function

```
void ULandscapeSubsystem::HandlePostGarbageCollect()
```

AST · строки 527–531

```
529 Вызывает ALandscapeProxy::RemoveInvalidExclusionBoxes()
530 Вызывает GetTextureStreamingManager()->CleanupPostGarbageCollect()
```

<a id="sym-1454133"></a>

## ULandscapeSubsystem::OnProxyMoved

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 533 · function

```
void ULandscapeSubsystem::OnProxyMoved(USceneComponent * MovedComponent,EUpdateTransformFlags UpdateTransformFlags,ETeleportType Teleport)
```

AST · строки 533–540

```
535 Объявляет — AActor* Owner = MovedComponent->GetOwner();
536 Если (ALandscapeStreamingProxy* StreamingProxy = Cast<ALandscapeStreamingProxy>(Owner))
538   Вызывает StreamingProxiesNeedingReregister.Add(StreamingProxy)
```

<a id="sym-1454134"></a>

## ULandscapeSubsystem::GetStatId

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 542 · function

```
TStatId ULandscapeSubsystem::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами ULandscapeSubsystem, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 542–545

```
544 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(ULandscapeSubsystem, STATGROUP_Tickables)
```

<a id="sym-1454135"></a>

## ULandscapeSubsystem::GetLandscapeGroupForProxy

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 547 · function

```
FLandscapeGroup * ULandscapeSubsystem::GetLandscapeGroupForProxy(TObjectPtr<ALandscapeProxy> Proxy)
```

AST · строки 547–560

```
549 Вызывает check(IsValid(Proxy))
552 Объявляет — uint32 LandscapeGroupKey = (Proxy->LODGroupKey != 0) ? Proxy->LODGroupKey : GetTypeHash(Proxy->GetLandscapeGuid());
554 Объявляет — FLandscapeGroup*& GroupPtr = Groups.FindOrAdd(LandscapeGroupKey);
555 Если (GroupPtr == nullptr)
557   Записывает в GroupPtr значение new FLandscapeGroup(LandscapeGroupKey)
559 Возвращает GroupPtr
```

<a id="sym-1454136"></a>

## ULandscapeSubsystem::GetLandscapeGroupForComponent

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 562 · function

```
FLandscapeGroup * ULandscapeSubsystem::GetLandscapeGroupForComponent(ULandscapeComponent * Component)
```

AST · строки 562–565

```
564 Возвращает GetLandscapeGroupForProxy(Component->GetLandscapeProxy())
```

<a id="sym-1454137"></a>

## ULandscapeSubsystem::RegisterComponent

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 567 · function

```
void ULandscapeSubsystem::RegisterComponent(ULandscapeComponent * Component)
```

AST · строки 567–575

```
569 Если (FLandscapeGroup* Group = GetLandscapeGroupForComponent(Component))
571   Вызывает Group->RegisterComponent(Component)
574 Вызывает GetGrassMapBuilder()->RegisterComponent(Component)
```

<a id="sym-1454138"></a>

## ULandscapeSubsystem::UnregisterComponent

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 577 · function

```
void ULandscapeSubsystem::UnregisterComponent(ULandscapeComponent * Component)
```

AST · строки 577–585

```
579 Вызывает GetGrassMapBuilder()->UnregisterComponent(Component)
581 Если (FLandscapeGroup* Group = Component->RegisteredLandscapeGroup)
583   Вызывает Group->UnregisterComponent(Component)
```

<a id="sym-1454139"></a>

## ULandscapeSubsystem::OnLevelRemovedFromWorld

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 587 · function

```
void ULandscapeSubsystem::OnLevelRemovedFromWorld(ULevel * InLevel,UWorld * InWorld)
```

AST · строки 587–600

```
591 Перебор — for (const ALandscape* Landscape : LandscapeActors)
593   Если (InLevel == Landscape->GetLevel())
595     Объявляет — int32 NumRemovedPairs = ULandscapeInfo::RemoveLandscapeInfo(InWorld, Landscape->GetLandscapeGuid());
597     Вызывает check(NumRemovedPairs != 0)
```

<a id="sym-1454140"></a>

## ULandscapeSubsystem::RemoveGrassInstances

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 602 · function

```
void ULandscapeSubsystem::RemoveGrassInstances(const TSet<ULandscapeComponent * > * ComponentsToRemoveGrassInstances)
```

AST · строки 602–611

```
604 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULandscapeSubsystem::RemoveGrassInstances)
605 Перебор — for (TObjectPtr<ALandscapeProxy> ProxyPtr : Proxies)
607   Объявляет — ALandscapeProxy* Proxy = ProxyPtr.Get();
608   Вызывает check(IsValid(Proxy))
609   Вызывает Proxy->FlushGrassComponents(ComponentsToRemoveGrassInstances, /*bFlushGrassMaps = */false)
```

<a id="sym-1454141"></a>

## ULandscapeSubsystem::RegenerateGrass

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 613 · function

```
void ULandscapeSubsystem::RegenerateGrass(bool bInFlushGrass,bool bInForceSync,TOptional<TArrayView<FVector>> InOptionalCameraLocations)
```

AST · строки 613–672

```
615 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULandscapeSubsystem::RegenerateGrass)
617 Если (Proxies.IsEmpty())
619   Завершает вызов без значения
622 Объявляет — UWorld* World = GetWorld();
624 Если (bInFlushGrass)
626   Вызывает RemoveGrassInstances()
630 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UpdateGrass)
632 Объявляет — TArray<FVector> CameraLocations;
633 Если (InOptionalCameraLocations.IsSet())
635   Записывает в CameraLocations значение *InOptionalCameraLocations
637 Иначе
639   Если (GUseStreamingManagerForCameras == 0)
641     Записывает в CameraLocations значение World->ViewLocationsRenderedLastFrame
643   Иначе
643     Если (int32 Num = IStreamingManager::Get().GetNumViews())
645       Вызывает CameraLocations.Reserve(Num)
646       Цикл — for (int32 Index = 0; Index < Num; Index++)
648         Объявляет — const FStreamingViewInfo& ViewInfo = IStreamingManager::Get().GetViewInformation(Index);
649         Вызывает CameraLocations.Add(ViewInfo.ViewOrigin)
654 Вызывает UE_IFVLOG( { if (CVarGrassVisualLogCameraLocations.GetValueOnGameThread()) { for (const FVector& CameraLocation : CameraLocations) { UE_VLOG_LOCATION(this, LogLandscape, Log, CameraLocation, 10.0f, FColor::Green, TEXT("Grass Camera Location")); } } })
666 Перебор — for (TObjectPtr<ALandscapeProxy> ProxyPtr : Proxies)
668   Объявляет — ALandscapeProxy* Proxy = ProxyPtr.Get();
669   Вызывает Proxy->UpdateGrass(CameraLocations, bInForceSync)
```

<a id="sym-1454142"></a>

## ULandscapeSubsystem::GetTickableTickType

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 674 · function

```
ETickableTickType ULandscapeSubsystem::GetTickableTickType() const
```

AST · строки 674–677

```
676 Возвращает HasAnyFlags(RF_ClassDefaultObject) || !GetWorld() || GetWorld()->IsNetMode(NM_DedicatedServer) ? ETickableTickType::Never : ETickableTickType::Always
```

<a id="sym-1454143"></a>

## ULandscapeSubsystem::DoesSupportWorldType

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 679 · function

```
bool ULandscapeSubsystem::DoesSupportWorldType(const EWorldType::Type WorldType) const
```

AST · строки 679–684

```
683 Возвращает Super::DoesSupportWorldType(WorldType) || WorldType == EWorldType::Inactive
```

<a id="sym-1454144"></a>

## ULandscapeSubsystem::Tick

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 686 · function

```
void ULandscapeSubsystem::Tick(float DeltaTime)
```

AST · строки 686–954

```
688 Вызывает SCOPE_CYCLE_COUNTER(STAT_LandscapeSubsystemTick)
689 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULandscapeSubsystem::Tick)
690 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(Landscape)
691 Вызывает LLM_SCOPE(ELLMTag::Landscape)
693 Вызывает Super::Tick(DeltaTime)
695 Объявляет — UWorld* World = GetWorld();
696 Объявляет — bool bIsGameWorld = World->IsGameWorld();
698 Ветка препроцессора — #if WITH_EDITOR
699   Записывает в AppCurrentDateTime значение FDateTime::Now()
702 Объявляет — uint32 VisualFrameNumber = (World->Scene != nullptr) ? World->Scene->GetFrameNumber() : LastVisualTickFrameNumber;
703 Объявляет — const bool bIsVisualTimeOnlyTick = (VisualFrameNumber == LastVisualTickFrameNumber);
705 Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
706   Объявляет — ILandscapeModule& LandscapeModule = FModuleManager::GetModuleChecked<ILandscapeModule>("Landscape");
709   Если (!bIsVisualTimeOnlyTick)
711     Объявляет — int32 NumViewsWithShowCollision = LandscapeModule.GetLandscapeSceneViewExtension()->GetNumViewsWithShowCollision();
712     Объявляет — const bool bNewShowCollisions = NumViewsWithShowCollision > 0;
713     Объявляет — const bool bShowCollisionChanged = (bNewShowCollisions != bAnyViewShowCollisions);
714     Записывает в bAnyViewShowCollisions значение bNewShowCollisions
716     Если (bShowCollisionChanged)
718       Перебор — for (ULandscapeHeightfieldCollisionComponent* LandscapeHeightfieldCollisionComponent : TObjectRange<ULandscapeHeightfieldCollisionComponent>(RF_ClassDefaultObject | RF_ArchetypeObject, true, EInternalObjectFlags::Garbage))
720         Вызывает LandscapeHeightfieldCollisionComponent->MarkRenderStateDirty()
727 Вызывает TextureStreamingManager->CheckRequestedTextures()
729 Объявляет — static TArray<FVector> OldCameras;
730 Объявляет — TArray<FVector>* Cameras = nullptr;
731 Если (GUseStreamingManagerForCameras == 0)
733   Если (OldCameras.Num() || World->ViewLocationsRenderedLastFrame.Num())
736     Если (World->ViewLocationsRenderedLastFrame.Num())
738       Вызывает check(IsInGameThread())
739       Записывает в OldCameras значение World->ViewLocationsRenderedLastFrame
741     Записывает в Cameras значение &OldCameras
744 Иначе
746   Объявляет — int32 Num = IStreamingManager::Get().GetNumViews();
747   Если (Num)
749     Вызывает OldCameras.Reset(Num)
750     Цикл — for (int32 Index = 0; Index < Num; Index++)
752       Объявляет — auto& ViewInfo = IStreamingManager::Get().GetViewInformation(Index);
753       Вызывает OldCameras.Add(ViewInfo.ViewOrigin)
755     Записывает в Cameras значение &OldCameras
760 Объявляет — bool bAllProxiesReadyForGrassMapGeneration = true;
761 Объявляет — bool bAllProxiesRuntimeGrassMapsDisabled = true;
762 Объявляет — bool bAnyLandscapeActorHasGrassEnabled = false;
764 Ветка препроцессора — #if WITH_EDITOR
765   Объявляет — TSet<ALandscape*> DisallowedGrassTickLandscapes;
768 Перебор — for (TObjectPtr<ALandscape> ActorPtr : LandscapeActors)
770   Объявляет — ALandscape* Landscape = ActorPtr.Get();
772   Обновляет bAnyLandscapeActorHasGrassEnabled операцией |= с Landscape->GetGrassEnabled()
774   Ветка препроцессора — #if WITH_EDITOR
775     Если (ULandscapeInfo* LandscapeInfo = Landscape->GetLandscapeInfo())
777       Объявляет — const bool bLandscapeIsUpToDate = Landscape->IsUpToDate();
778       Объявляет — const bool bLandscapeSupportsEditing = LandscapeInfo->SupportsLandscapeEditing();
779       Объявляет — const bool bLandscapeUpdateAllowed = bLandscapeSupportsEditing && (Landscape->GetWorld()->GetFeatureLevel() >= ERHIFeatureLevel::SM5);
782       Объявляет — bool bLandscapeToolIsModifyingLandscape = !Landscape->bGrassUpdateEnabled;
784       Объявляет — bool bAllowGrassTick = bLandscapeIsUpToDate || !bLandscapeUpdateAllowed;
785       Если (bLandscapeToolIsModifyingLandscape || !bAllowGrassTick)
787         Записывает в bAllProxiesReadyForGrassMapGeneration значение false
788         Вызывает DisallowedGrassTickLandscapes.Add(Landscape)
794 Обновляет bAnyLandscapeActorHasGrassEnabled операцией &= с !!GGrassEnable
796 Объявляет — static TArray<ALandscapeProxy*> ActiveProxies;
798 Вызывает ActiveProxies.Reset(Proxies.Num())
800 Перебор — for (TObjectPtr<ALandscapeProxy> ProxyPtr : Proxies)
802   Объявляет — ALandscapeProxy* Proxy = ProxyPtr.Get();
803   Вызывает ActiveProxies.Add(Proxy)
807   Если (!Proxy->GetDisableRuntimeGrassMapGeneration())
809     Записывает в bAllProxiesRuntimeGrassMapsDisabled значение false
812   Ветка препроцессора — #if WITH_EDITOR
813     Если (!bIsGameWorld)
816       Перебор — for (ULandscapeComponent* Component : Proxy->LandscapeComponents)
818         Вызывает Component->UpdateGrassTypes()
824   Если (!Proxy->IsGrassTypeSummaryValid())
826     Вызывает Proxy->UpdateGrassTypeSummary()
832 Вызывает Algo::Partition(ActiveProxies, [](ALandscapeProxy* Proxy) { return Cast<ALandscape>(Proxy) != nullptr; })
835 Объявляет — bool bGrassMapGenerationDisabled = bAllProxiesRuntimeGrassMapsDisabled;
836 Ветка препроцессора — #if WITH_EDITOR
837   Если (GIsEditor && !bIsGameWorld)
839     Записывает в bGrassMapGenerationDisabled значение false
843 Объявляет — bool bAllowStartGrassMapGeneration = bAllProxiesReadyForGrassMapGeneration && !bGrassMapGenerationDisabled && (!bIsGameWorld || GGrassMapUseRuntimeGeneration);
845 Вызывает GrassMapsBuilder->AmortizedUpdateGrassMaps(Cameras ? *Cameras : TArray<FVector>(), bIsGrassCreationPrioritized, bAllowStartGrassMapGeneration, bAnyLandscapeActorHasGrassEnabled)
849 Объявляет — bool bRunEdgeFixup = UWorld::IsPartitionedWorld(GetWorld());
850 Если (bRunEdgeFixup)
852   Вызывает TickEdgeFixup()
855 Ветка препроцессора — #if WITH_EDITOR
856   Объявляет — int32 NumProxiesUpdated = 0;
857   Объявляет — int32 NumMeshesToUpdate = 0;
858   Обновляет NumNaniteMeshUpdatesAvailable операцией += с CVarMaxAsyncNaniteProxiesPerSecond->GetFloat() * DeltaTime
859   Если (NumNaniteMeshUpdatesAvailable > 1.0f)
861     Записывает в NumMeshesToUpdate значение NumNaniteMeshUpdatesAvailable
862     Обновляет NumNaniteMeshUpdatesAvailable операцией -= с NumMeshesToUpdate
866 Перебор — for (ALandscapeProxy* Proxy : ActiveProxies)
868   Ветка препроцессора — #if WITH_EDITOR
869     Если (GIsEditor && !World->IsPlayInEditor() && GEditor->PlayWorld == nullptr)
871       Если (ALandscape* Landscape = Cast<ALandscape>(Proxy))
873         Вызывает Landscape->TickLayers(DeltaTime)
876       Вызывает Proxy->UpdatePhysicalMaterialTasks()
879     Вызывает Proxy->GetAsyncWorkMonitor().Tick(DeltaTime)
881     Если (IsLiveNaniteRebuildEnabled())
883       Если (NumProxiesUpdated < NumMeshesToUpdate && Proxy->GetAsyncWorkMonitor().CheckIfUpdateTriggeredAndClear(FAsyncWorkMonitor::EAsyncWorkType::BuildNaniteMeshes))
885         Операция — NumProxiesUpdated++
886         Вызывает Proxy->UpdateNaniteRepresentation(/* const ITargetPlatform* = */nullptr)
892   Объявляет — bool bShouldTickGrass = Proxy->ShouldTickGrass();
893   Ветка препроцессора — #if WITH_EDITOR
894     Обновляет bShouldTickGrass операцией &= с !DisallowedGrassTickLandscapes.Contains(Proxy->GetLandscapeActor())
897   Если (bShouldTickGrass && (Cameras != nullptr))
899     Объявляет — int32 InOutNumComponentsCreated = 0;
900     Вызывает Proxy->UpdateGrass(*Cameras, InOutNumComponentsCreated)
904 Вызывает ActiveProxies.Reset()
906 Вызывает ALandscapeProxy::DebugDrawExclusionBoxes(World)
908 Записывает в LastVisualTickFrameNumber значение VisualFrameNumber
910 Ветка препроцессора — #if WITH_EDITOR
911   Если (GIsEditor && !World->IsPlayInEditor())
913     Вызывает LandscapePhysicalMaterial::GarbageCollectTasks()
915     Если (NotificationManager)
917       Вызывает NotificationManager->Tick()
921   Цикл — for (auto It = NaniteMeshBuildStates.CreateIterator(); It; ++It)
923     Объявляет — UE::Landscape::Nanite::FAsyncBuildData& BuildState = It->Get();
924     Если (BuildState.BuildCompleteEvent->IsComplete())
926       Вызывает It.RemoveCurrentSwap()
928     Иначе
928       Если (BuildState.CheckForStallAndWarn())
935   Объявляет — UActionableMessageSubsystem* ActionableMessageSubsystem = World->GetSubsystem<UActionableMessageSubsystem>();
937   Если ((ActionableMessageSubsystem != nullptr) && GIsEditor)
939     Объявляет — FActionableMessage ActionableMessage;
940     Объявляет — const FName LandscapeMessageProvider = "Landscape";
942     Если (!(GEditor->bIsSimulatingInEditor || (GEditor->PlayWorld != nullptr)) && GetActionableMessage(ActionableMessage))
944       Вызывает ActionableMessageSubsystem->SetActionableMessage(LandscapeMessageProvider, ActionableMessage)
946     Иначе
948       Вызывает ActionableMessageSubsystem->ClearActionableMessage(LandscapeMessageProvider)
952   Вызывает TickNaniteFinalizeBuildEvents()
```

<a id="sym-1454145"></a>

## ULandscapeSubsystem::Tick::__anonfd0026c70402

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 832 · function

```
ULandscapeSubsystem::Tick::__anonfd0026c70402(ALandscapeProxy* Proxy)
```

Лямбда AST · строки 832–832

```
832 Захват лямбды — []
832 Возвращает Cast<ALandscape>(Proxy) != nullptr
```

<a id="sym-1454146"></a>

## ULandscapeSubsystem::ForEachLandscapeInfo

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 956 · function

```
void ULandscapeSubsystem::ForEachLandscapeInfo(TFunctionRef<bool (ULandscapeInfo *)> ForEachLandscapeInfoFunc) const
```

AST · строки 956–971

```
958 Если (ULandscapeInfoMap* LandscapeInfoMap = ULandscapeInfoMap::FindLandscapeInfoMap(GetWorld()))
960   Перебор — for (const auto& Pair : LandscapeInfoMap->Map)
962     Если (ULandscapeInfo* LandscapeInfo = Pair.Value)
964       Если (!ForEachLandscapeInfoFunc(LandscapeInfo))
966         Завершает вызов без значения
```

<a id="sym-1454147"></a>

## ULandscapeSubsystem::OnNaniteEnabledChanged

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 973 · function

```
void ULandscapeSubsystem::OnNaniteEnabledChanged(IConsoleVariable *)
```

AST · строки 973–982

```
975 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Landscape_OnNaniteEnabledChanged)
977 Перебор — for (TObjectPtr<ALandscapeProxy>& ProxyPtr : Proxies)
979   Объявляет — ALandscapeProxy* Proxy = ProxyPtr.Get();
980   Вызывает Proxy->UpdateRenderingMethod()
```

<a id="sym-1454148"></a>

## ULandscapeSubsystem::TickEdgeFixup

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 984 · function

```
void ULandscapeSubsystem::TickEdgeFixup()
```

AST · строки 984–1027

```
986 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULandscapeSubsystem::TickEdgeFixup)
989 Если (StreamingProxiesNeedingReregister.Num() > 0)
991   Вызывает check(IsInGameThread())
994   Объявляет — TSet<TObjectPtr<ALandscapeStreamingProxy>> StreamingProxiesNeedingReregisterCopy;
995   Вызывает Swap(StreamingProxiesNeedingReregisterCopy, StreamingProxiesNeedingReregister)
997   Перебор — for (TObjectPtr<ALandscapeProxy> StreamingProxy : StreamingProxiesNeedingReregisterCopy)
999     Вызывает check(IsValid(StreamingProxy))
1000     Перебор — for (ULandscapeComponent* Component : StreamingProxy->LandscapeComponents)
1002       Если (FLandscapeGroup* Group = Component->RegisteredLandscapeGroup)
1004         Вызывает Group->UnregisterComponent(Component)
1010   Перебор — for (TObjectPtr<ALandscapeProxy> StreamingProxy : StreamingProxiesNeedingReregisterCopy)
1012     Объявляет — FLandscapeGroup* NewGroup = GetLandscapeGroupForProxy(StreamingProxy);
1013     Перебор — for (ULandscapeComponent* Component : StreamingProxy->LandscapeComponents)
1015       Вызывает NewGroup->RegisterComponent(Component)
1021 Объявляет — const bool bForcePatchAll = UE::Landscape::ShouldPatchAllLandscapeComponentEdges(/* bResetForNext = */ true);
1022 Перебор — for (auto Pair : Groups)
1024   Объявляет — FLandscapeGroup* Group = Pair.Value;
1025   Вызывает Group->TickEdgeFixup(this, bForcePatchAll)
```

<a id="sym-1454149"></a>

## ULandscapeSubsystem::BuildAll

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 1031 · function

```
void ULandscapeSubsystem::BuildAll(UE::Landscape::EBuildFlags InBuildFlags)
```

AST · строки 1031–1046

```
1033 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULandscapeSubsystem::BuildAll)
1036 Вызывает MarkModifiedLandscapesAsDirty(InBuildFlags)
1038 Вызывает BuildGrassMaps(InBuildFlags)
1039 Вызывает BuildPhysicalMaterial(InBuildFlags)
1040 Вызывает BuildNanite(InBuildFlags)
1042 Если (EnumHasAnyFlags(InBuildFlags, UE::Landscape::EBuildFlags::WriteFinalLog))
1044   Вызывает UE_LOGFMT_LOC(LogLandscape, Log, "BuildAllFinalLog", "Build All operation done.")
```

<a id="sym-1454150"></a>

## ULandscapeSubsystem::BuildGrassMaps

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 1048 · function

```
void ULandscapeSubsystem::BuildGrassMaps(UE::Landscape::EBuildFlags InBuildFlags)
```

Передаёт управление GrassMapsBuilder->Build с аргументами InBuildFlags. Сам вызов записан как отдельная инструкция.

AST · строки 1048–1051

```
1050 Вызывает GrassMapsBuilder->Build(InBuildFlags)
```

<a id="sym-1454151"></a>

## ULandscapeSubsystem::BuildPhysicalMaterial

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 1053 · function

```
void ULandscapeSubsystem::BuildPhysicalMaterial(UE::Landscape::EBuildFlags InBuildFlags)
```

Передаёт управление PhysicalMaterialBuilder->Build с аргументами InBuildFlags. Сам вызов записан как отдельная инструкция.

AST · строки 1053–1056

```
1055 Вызывает PhysicalMaterialBuilder->Build(InBuildFlags)
```

<a id="sym-1454152"></a>

## ULandscapeSubsystem::GetDirtyLandscapeProxyPackages

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 1058 · function

```
TSet<UPackage * > ULandscapeSubsystem::GetDirtyLandscapeProxyPackages() const
```

AST · строки 1058–1076

```
1060 Объявляет — TSet<UPackage*> DirtyPackages;
1061 Вызывает ForEachLandscapeInfo([&](ULandscapeInfo* LandscapeInfo) { LandscapeInfo->ForEachLandscapeProxy([&](const ALandscapeProxy* LandscapeProxy) { UPackage* Package = LandscapeProxy->GetPackage(); if (Package->IsDirty()) { DirtyPackages.Add(Package); } return true; }); return true; })
1075 Возвращает DirtyPackages
```

<a id="sym-1454153"></a>

## ULandscapeSubsystem::GetDirtyLandscapeProxyPackages::__anonfd0026c70502

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 1062 · function

```
ULandscapeSubsystem::GetDirtyLandscapeProxyPackages::__anonfd0026c70502(ULandscapeInfo* LandscapeInfo)
```

Лямбда AST · строки 1062–1073

```
1061 Захват лямбды — [&]
1063 Вызывает LandscapeInfo->ForEachLandscapeProxy([&](const ALandscapeProxy* LandscapeProxy) { UPackage* Package = LandscapeProxy->GetPackage(); if (Package->IsDirty()) { DirtyPackages.Add(Package); } return true; })
1072 Возвращает true
```

<a id="sym-1454154"></a>

## ULandscapeSubsystem::GetDirtyLandscapeProxyPackages::__anonfd0026c70502::__anonfd0026c70602

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 1064 · function

```
ULandscapeSubsystem::GetDirtyLandscapeProxyPackages::__anonfd0026c70502::__anonfd0026c70602(const ALandscapeProxy* LandscapeProxy)
```

Лямбда AST · строки 1064–1071

```
1063 Захват лямбды — [&]
1065 Объявляет — UPackage* Package = LandscapeProxy->GetPackage();
1066 Если (Package->IsDirty())
1068   Вызывает DirtyPackages.Add(Package)
1070 Возвращает true
```

<a id="sym-1454155"></a>

## ULandscapeSubsystem::GetOutdatedProxyDetails

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 1078 · function

```
TArray<TTuple<ALandscapeProxy *,UE::Landscape::EOutdatedDataFlags>> ULandscapeSubsystem::GetOutdatedProxyDetails(UE::Landscape::EOutdatedDataFlags InMatchingOutdatedDataFlags,bool bInMustMatchAllFlags) const
```

AST · строки 1078–1110

```
1080 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULandscapeSubsystem::GetOutdatedProxyDetails)
1082 Объявляет — UWorld* World = GetWorld();
1083 Если (!World || World->IsGameWorld())
1085   Возвращает {}
1088 Операция — using ProxyAndFlagsArray = TArray<TTuple<ALandscapeProxy*, UE::Landscape::EOutdatedDataFlags>>;
1091 Объявляет — TArray<ProxyAndFlagsArray> TaskContexts;
1092 Вызывает ParallelForWithTaskContext(TaskContexts, Proxies.Num(), [this, InMatchingOutdatedDataFlags, bInMustMatchAllFlags](ProxyAndFlagsArray& InTaskContext, int32 InIndex) { FTaskTagScope Scope(ETaskTag::EParallelGameThread); ALandscapeProxy* ValidProxy = Proxies[InIndex].Get(); const UE::Landscape::EOutdatedDataFlags ProxyOutdatedDataFlags = ValidProxy->GetOutdatedDataFlags(); if ((bInMustMatchAllFlags && EnumHasAllFlags(ProxyOutdatedDataFlags, InMatchingOutdatedDataFlags)) || (!bInMustMatchAllFlags && EnumHasAnyFlags(ProxyOutdatedDataFlags, InMatchingOutdatedDataFlags))) { InTaskContext.Add({ ValidProxy, ProxyOutdatedDataFlags }); } })
1106 Объявляет — ProxyAndFlagsArray OutdatedProxies;
1107 Вызывает OutdatedProxies.Reserve(Proxies.Num())
1108 Вызывает Algo::ForEach(TaskContexts, [&OutdatedProxies](ProxyAndFlagsArray& InTaskContext) { OutdatedProxies.Append(InTaskContext); })
1109 Возвращает OutdatedProxies
```

<a id="sym-1454156"></a>

## ULandscapeSubsystem::GetOutdatedProxyDetails::__anonfd0026c70702

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 1093 · function

```
ULandscapeSubsystem::GetOutdatedProxyDetails::__anonfd0026c70702(ProxyAndFlagsArray& InTaskContext, int32 InIndex)
```

Лямбда AST · строки 1093–1103

```
1092 Захват лямбды — [this, InMatchingOutdatedDataFlags, bInMustMatchAllFlags]
1094 Объявляет — FTaskTagScope Scope(ETaskTag::EParallelGameThread);
1095 Объявляет — ALandscapeProxy* ValidProxy = Proxies[InIndex].Get();
1096 Объявляет — const UE::Landscape::EOutdatedDataFlags ProxyOutdatedDataFlags = ValidProxy->GetOutdatedDataFlags();
1098 Если ((bInMustMatchAllFlags && EnumHasAllFlags(ProxyOutdatedDataFlags, InMatchingOutdatedDataFlags)) || (!bInMustMatchAllFlags && EnumHasAnyFlags(ProxyOutdatedDataFlags, InMatchingOutdatedDataFlags)))
1101   Вызывает InTaskContext.Add({ ValidProxy, ProxyOutdatedDataFlags })
```

<a id="sym-1454157"></a>

## ULandscapeSubsystem::GetOutdatedProxyDetails::__anonfd0026c70802

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 1108 · function

```
ULandscapeSubsystem::GetOutdatedProxyDetails::__anonfd0026c70802(ProxyAndFlagsArray& InTaskContext)
```

Лямбда AST · строки 1108–1108

```
1108 Захват лямбды — [&OutdatedProxies]
1108 Вызывает OutdatedProxies.Append(InTaskContext)
```

<a id="sym-1454158"></a>

## ULandscapeSubsystem::BuildNanite

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 1112 · function

```
void ULandscapeSubsystem::BuildNanite(UE::Landscape::EBuildFlags InBuildFlags,TArrayView<ALandscapeProxy * > InProxiesToBuild)
```

AST · строки 1112–1189

```
1114 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULandscapeSubsystem::BuildNanite)
1116 Объявляет — const bool bForceRebuild = EnumHasAnyFlags(InBuildFlags, UE::Landscape::EBuildFlags::ForceRebuild);
1118 Объявляет — UWorld* World = GetWorld();
1119 Если (!World || World->IsGameWorld() || !GIsEditor)
1121   Завершает вызов без значения
1124 Если (InProxiesToBuild.IsEmpty() && Proxies.IsEmpty())
1126   Завершает вызов без значения
1129 Объявляет — TArray<ALandscapeProxy*> FinalProxiesToBuild;
1130 Если (InProxiesToBuild.IsEmpty())
1132   Вызывает Algo::Transform(Proxies, FinalProxiesToBuild, [](const TObjectPtr<ALandscapeProxy>& InProxyPtr) { return InProxyPtr.Get(); })
1134 Иначе
1136   Перебор — for (ALandscapeProxy* ProxyToBuild : InProxiesToBuild)
1138     Вызывает FinalProxiesToBuild.Add(ProxyToBuild)
1140     Если (ALandscape* Landscape = Cast<ALandscape>(ProxyToBuild))
1142       Объявляет — ULandscapeInfo* LandscapeInfo = Landscape->GetLandscapeInfo();
1143       Если (LandscapeInfo != nullptr)
1145         Вызывает Algo::Transform(LandscapeInfo->GetSortedStreamingProxies(), FinalProxiesToBuild, [](const TWeakObjectPtr<ALandscapeStreamingProxy>& InStreamingProxy) { return InStreamingProxy.Get(); })
1152 Вызывает FinalProxiesToBuild.Sort()
1153 Вызывает FinalProxiesToBuild.SetNum(Algo::Unique(FinalProxiesToBuild))
1156 Вызывает FinalProxiesToBuild.SetNum(Algo::RemoveIf(FinalProxiesToBuild, [bForceRebuild](ALandscapeProxy* InProxy) { return (InProxy == nullptr) || (!bForceRebuild && InProxy->IsNaniteMeshUpToDate()); }))
1158 Объявляет — bool bDoFinishAllNaniteBuildsInFlightNow = false;
1159 Перебор — for (ALandscapeProxy* LandscapeProxy : FinalProxiesToBuild)
1162   Если (ULandscapeNaniteComponent* NaniteComponent = LandscapeProxy->GetComponentByClass<ULandscapeNaniteComponent>(); NaniteComponent != nullptr && bForceRebuild)
1164     Вызывает UE_LOGF(LogLandscape, Log, "Reset proxy: '%ls'", *LandscapeProxy->GetActorNameOrLabel())
1165     Вызывает NaniteComponent->SetProxyContentId(FGuid())
1168   Если (LandscapeProxy->IsNaniteMeshUpToDate())
1170     Переходит к следующей итерации — continue;
1173   Объявляет — FGraphEventRef GraphEvent = LandscapeProxy->UpdateNaniteRepresentationAsync(nullptr);
1174   Обновляет bDoFinishAllNaniteBuildsInFlightNow операцией |= с GraphEvent.IsValid()
1177 Если (bDoFinishAllNaniteBuildsInFlightNow)
1179   Объявляет — const bool bAllNaniteBuildsDone = FinishAllNaniteBuildsInFlightNow(ULandscapeSubsystem::EFinishAllNaniteBuildsInFlightFlags::DisplaySlowTaskDialog);
1181   Вызывает check(bAllNaniteBuildsDone)
1183 Вызывает check(NaniteBuildsInFlight == 0)
1185 Если (EnumHasAnyFlags(InBuildFlags, UE::Landscape::EBuildFlags::WriteFinalLog))
1187   Вызывает UE_LOGFMT_LOC(LogLandscape, Log, "BuildNaniteFinalLog", "Build Nanite: {NumProxies} landscape {NumProxies}|plural(one=proxy,other=proxies) built.", ("NumProxies", FinalProxiesToBuild.Num()))
```

<a id="sym-1454159"></a>

## ULandscapeSubsystem::BuildNanite::__anonfd0026c70902

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 1132 · function

```
ULandscapeSubsystem::BuildNanite::__anonfd0026c70902(const TObjectPtr<ALandscapeProxy>& InProxyPtr)
```

Лямбда AST · строки 1132–1132

```
1132 Захват лямбды — []
1132 Возвращает InProxyPtr.Get()
```

<a id="sym-1454160"></a>

## ULandscapeSubsystem::BuildNanite::__anonfd0026c70a02

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 1145 · function

```
ULandscapeSubsystem::BuildNanite::__anonfd0026c70a02(const TWeakObjectPtr<ALandscapeStreamingProxy>& InStreamingProxy)
```

Лямбда AST · строки 1145–1145

```
1145 Захват лямбды — []
1145 Возвращает InStreamingProxy.Get()
```

<a id="sym-1454161"></a>

## ULandscapeSubsystem::BuildNanite::__anonfd0026c70b02

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 1156 · function

```
ULandscapeSubsystem::BuildNanite::__anonfd0026c70b02(ALandscapeProxy* InProxy)
```

Лямбда AST · строки 1156–1156

```
1156 Захват лямбды — [bForceRebuild]
1156 Возвращает (InProxy == nullptr) || (!bForceRebuild && InProxy->IsNaniteMeshUpToDate())
```

<a id="sym-1454162"></a>

## ULandscapeSubsystem::GetDirtyOnlyInMode

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 1191 · function

```
bool ULandscapeSubsystem::GetDirtyOnlyInMode() const
```

AST · строки 1191–1196

```
1193 Объявляет — const ULandscapeSettings* Settings = GetDefault<ULandscapeSettings>();
1194 Возвращает (Settings->LandscapeDirtyingMode == ELandscapeDirtyingMode::InLandscapeModeOnly) || (Settings->LandscapeDirtyingMode == ELandscapeDirtyingMode::InLandscapeModeAndUserTriggeredChanges)
```

<a id="sym-1454163"></a>

## ULandscapeSubsystem::SaveModifiedLandscapes

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 1198 · function

```
void ULandscapeSubsystem::SaveModifiedLandscapes(UE::Landscape::EBuildFlags InBuildFlags)
```

AST · строки 1198–1258

```
1200 Объявляет — TSet<UPackage*> SetDirtyPackages;
1201 Объявляет — TSet<FName> PackagesToSave;
1203 Объявляет — const bool bSkipDirty = false;
1206 Вызывает ForEachLandscapeInfo([&](ULandscapeInfo* LandscapeInfo) { for(UPackage* ModifiedPackage : LandscapeInfo->GetModifiedPackages()) { PackagesToSave.Add(ModifiedPackage->GetFName()); if (!ModifiedPackage->IsDirty()) { SetDirtyPackages.Add(ModifiedPackage); ModifiedPackage->SetDirtyFlag(true); } } return true; })
1220 Объявляет — const bool bPromptUserToSave = true;
1221 Объявляет — const bool bSaveMapPackages = true;
1222 Объявляет — const bool bSaveContentPackages = true;
1223 Объявляет — const bool bFastSave = false;
1224 Объявляет — const bool bNotifyNoPackagesSaved = false;
1225 Объявляет — const bool bCanBeDeclined = true;
1227 Вызывает FEditorFileUtils::SaveDirtyPackages(bPromptUserToSave, bSaveMapPackages, bSaveContentPackages, bFastSave, bNotifyNoPackagesSaved, bCanBeDeclined, nullptr, [PackagesToSave](UPackage* DirtyPackage) { if (PackagesToSave.Contains(DirtyPackage->GetFName())) { return false; } return true; })
1238 Объявляет — int32 NumPackagesNotProcessed = 0;
1239 Вызывает ForEachLandscapeInfo([&](ULandscapeInfo* LandscapeInfo) { for (UPackage* ModifiedPackage : LandscapeInfo->GetModifiedPackages()) { if (SetDirtyPackages.Contains(ModifiedPackage)) { ModifiedPackage->SetDirtyFlag(false); ++NumPackagesNotProcessed; } } return true; })
1252 Если (EnumHasAnyFlags(InBuildFlags, UE::Landscape::EBuildFlags::WriteFinalLog))
1254   Вызывает check(NumPackagesNotProcessed <= PackagesToSave.Num())
1255   Вызывает UE_LOGFMT_LOC(LogLandscape, Log, "SaveModifiedLandscapesFinalLog", "Save Modified Landscapes : {NumPackagesToSave} landscape {NumPackagesToSave}|plural(one=proxy,other=proxies) considered : {NumPackagesSaved} saved ({NumPackagesNotProcessed} skipped).", ("NumPackagesToSave", PackagesToSave.Num()), ("NumPackagesSaved", (PackagesToSave.Num() - NumPackagesNotProcessed)), ("NumPackagesNotProcessed", NumPackagesNotProcessed))
```

<a id="sym-1454164"></a>

## ULandscapeSubsystem::SaveModifiedLandscapes::__anonfd0026c70c02

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 1207 · function

```
ULandscapeSubsystem::SaveModifiedLandscapes::__anonfd0026c70c02(ULandscapeInfo* LandscapeInfo)
```

Лямбда AST · строки 1207–1218

```
1206 Захват лямбды — [&]
1208 Перебор — for(UPackage* ModifiedPackage : LandscapeInfo->GetModifiedPackages())
1210   Вызывает PackagesToSave.Add(ModifiedPackage->GetFName())
1211   Если (!ModifiedPackage->IsDirty())
1213     Вызывает SetDirtyPackages.Add(ModifiedPackage)
1214     Вызывает ModifiedPackage->SetDirtyFlag(true)
1217 Возвращает true
```

<a id="sym-1454165"></a>

## ULandscapeSubsystem::SaveModifiedLandscapes::__anonfd0026c70d02

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 1229 · function

```
ULandscapeSubsystem::SaveModifiedLandscapes::__anonfd0026c70d02(UPackage* DirtyPackage)
```

Лямбда AST · строки 1229–1235

```
1228 Захват лямбды — [PackagesToSave]
1230 Если (PackagesToSave.Contains(DirtyPackage->GetFName()))
1232   Возвращает false
1234 Возвращает true
```

<a id="sym-1454166"></a>

## ULandscapeSubsystem::SaveModifiedLandscapes::__anonfd0026c70e02

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 1240 · function

```
ULandscapeSubsystem::SaveModifiedLandscapes::__anonfd0026c70e02(ULandscapeInfo* LandscapeInfo)
```

Лямбда AST · строки 1240–1250

```
1239 Захват лямбды — [&]
1241 Перебор — for (UPackage* ModifiedPackage : LandscapeInfo->GetModifiedPackages())
1243   Если (SetDirtyPackages.Contains(ModifiedPackage))
1245     Вызывает ModifiedPackage->SetDirtyFlag(false)
1246     Операция — ++NumPackagesNotProcessed
1249 Возвращает true
```

<a id="sym-1454167"></a>

## ULandscapeSubsystem::MarkModifiedLandscapesAsDirty

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 1260 · function

```
void ULandscapeSubsystem::MarkModifiedLandscapesAsDirty(UE::Landscape::EBuildFlags InBuildFlags)
```

AST · строки 1260–1274

```
1262 Объявляет — int32 NumDirtied = 0;
1264 Вызывает ForEachLandscapeInfo([InBuildFlags, &NumDirtied](ULandscapeInfo* LandscapeInfo) { NumDirtied += LandscapeInfo->MarkModifiedPackagesAsDirty(); return true; })
1270 Если (EnumHasAnyFlags(InBuildFlags, UE::Landscape::EBuildFlags::WriteFinalLog))
1272   Вызывает UE_LOGFMT_LOC(LogLandscape, Log, "MarkModifiedLandscapesAsDirtyFinalLog", "Mark Modified Landscapes Dirty : {NumProxies} {NumProxies}|plural(one=proxy,other=proxies) made dirty.", ("NumProxies", NumDirtied))
```

<a id="sym-1454168"></a>

## ULandscapeSubsystem::MarkModifiedLandscapesAsDirty::__anonfd0026c70f02

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 1265 · function

```
ULandscapeSubsystem::MarkModifiedLandscapesAsDirty::__anonfd0026c70f02(ULandscapeInfo* LandscapeInfo)
```

Лямбда AST · строки 1265–1268

```
1264 Захват лямбды — [InBuildFlags, &NumDirtied]
1266 Обновляет NumDirtied операцией += с LandscapeInfo->MarkModifiedPackagesAsDirty()
1267 Возвращает true
```

<a id="sym-1454169"></a>

## ULandscapeSubsystem::HasModifiedLandscapes

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 1276 · function

```
bool ULandscapeSubsystem::HasModifiedLandscapes() const
```

AST · строки 1276–1290

```
1278 Объявляет — bool bHasModifiedLandscapes = false;
1279 Вызывает ForEachLandscapeInfo([&](ULandscapeInfo* LandscapeInfo) { if (LandscapeInfo->GetModifiedPackageCount() > 0) { bHasModifiedLandscapes = true; return false; } return true; })
1289 Возвращает bHasModifiedLandscapes
```

<a id="sym-1454170"></a>

## ULandscapeSubsystem::HasModifiedLandscapes::__anonfd0026c71002

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 1280 · function

```
ULandscapeSubsystem::HasModifiedLandscapes::__anonfd0026c71002(ULandscapeInfo* LandscapeInfo)
```

Лямбда AST · строки 1280–1287

```
1279 Захват лямбды — [&]
1281 Если (LandscapeInfo->GetModifiedPackageCount() > 0)
1283   Записывает в bHasModifiedLandscapes значение true
1284   Возвращает false
1286 Возвращает true
```

<a id="sym-1454171"></a>

## ULandscapeSubsystem::IsGridBased

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 1292 · function

```
bool ULandscapeSubsystem::IsGridBased() const
```

AST · строки 1292–1295

```
1294 Возвращает UWorld::IsPartitionedWorld(GetWorld())
```

<a id="sym-1454172"></a>

## ULandscapeSubsystem::ChangeGridSize

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 1297 · function

```
void ULandscapeSubsystem::ChangeGridSize(ULandscapeInfo * LandscapeInfo,uint32 GridSizeInComponents)
```

AST · строки 1297–1310

```
1299 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULandscapeSubsystem::ChangeGridSize)
1301 Если (!IsGridBased())
1303   Завершает вызов без значения
1306 Объявляет — TSet<AActor*> ActorsToDelete;
1307 Вызывает FLandscapeConfigHelper::ChangeGridSize(LandscapeInfo, GridSizeInComponents, ActorsToDelete)
1309 Вызывает check(!ActorsToDelete.Num())
```

<a id="sym-1454173"></a>

## ULandscapeSubsystem::FindOrAddLandscapeProxy

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 1312 · function

```
ALandscapeProxy * ULandscapeSubsystem::FindOrAddLandscapeProxy(ULandscapeInfo * LandscapeInfo,const FIntPoint & SectionBase)
```

AST · строки 1312–1320

```
1314 Если (!IsGridBased())
1316   Возвращает LandscapeInfo->GetCurrentLevelLandscapeProxy(true)
1319 Возвращает FLandscapeConfigHelper::FindOrAddLandscapeStreamingProxy(LandscapeInfo, SectionBase)
```

<a id="sym-1454174"></a>

## ULandscapeSubsystem::GetActionableMessage

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 1322 · function

```
bool ULandscapeSubsystem::GetActionableMessage(FActionableMessage & OutActionableMessage)
```

AST · строки 1322–1433

```
1324 Объявляет — using namespace UE::Landscape;
1326 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULandscapeSubsystem::GetActionableMessage)
1328 Объявляет — static const FText DefaultTooltip = LOCTEXT("DefaultLandscapeModified.ToolTip", "Assets that affect the Landscape may have changed. Rebuild the Landscape to see the results.");
1329 Объявляет — static const FText DefaultActionMessage = LOCTEXT("DefaultLandscapeModified.Action", "Rebuild");
1331 Объявляет — const TArray<TTuple<ALandscapeProxy*, EOutdatedDataFlags>> OutdatedProxies = GetOutdatedProxyDetails(EOutdatedDataFlags::All, /*bInMustMatchAllFlags = */false);
1332 Объявляет — TArray<int32> NumOutdatedProxyPerFlag;
1333 Вызывает NumOutdatedProxyPerFlag.AddDefaulted(GetOutdatedDataFlagIndex(EOutdatedDataFlags::Last) + 1)
1334 Объявляет — int32 NumTotalOutdatedProxy = 0;
1335 Объявляет — EOutdatedDataFlags OutdatedFlagsUnion = EOutdatedDataFlags::None;
1336 Вызывает Algo::ForEach(OutdatedProxies, [&OutdatedProxies, &NumOutdatedProxyPerFlag, &NumTotalOutdatedProxy, &OutdatedFlagsUnion](const TTuple<ALandscapeProxy*, EOutdatedDataFlags>& ProxyAndFlag) { ALandscape* ParentLandscape = ProxyAndFlag.Key->GetLandscapeActor(); // Don't display any message for this landscape when it's being edited : we consider the landscape to be in "WIP state" while editing. // This avoids flickering of the message while the async stuff (grass, Nanite, ...) gets updated in the background if ((ParentLandscape == nullptr) || !ParentLandscape->HasLandscapeEdMode()) { ++NumTotalOutdatedProxy; OutdatedFlagsUnion |= ProxyAndFlag.Value; uint32 RemainingFlags = static_cast<uint32>(ProxyAndFlag.Value); while (RemainingFlags != 0) { uint32 FlagIndex = FBitSet::GetAndClearNextBit(RemainingFlags); ++NumOutdatedProxyPerFlag[FlagIndex]; } } })
1355 Объявляет — auto LogFinalNumberOfDirtyProxies = [this]() { const int32 NumDirtyProxies = GetDirtyLandscapeProxyPackages().Num(); UE_LOGFMT_LOC(LogLandscape, Log, "BuildFinalNumberOfDirtyProxies", "{NumProxies} landscape {NumProxies}|plural(one=proxy,other=proxies) now need to be saved.", ("NumProxies", NumDirtyProxies)); };
1362 Если (FMath::CountBits64(static_cast<uint64>(OutdatedFlagsUnion)) > 1)
1364   Записывает в OutActionableMessage.Message значение FText::Format(LOCTEXT("SeveralLandscapeDataOutdated.Message", "{0} Landscape {0}|plural(one=actor,other=actors) {0}|plural(one=is,other=are) out of date and {0}|plural(one=needs,other=need) to be rebuilt"), NumTotalOutdatedProxy)
1364   Операция — ;
1365   Записывает в OutActionableMessage.Tooltip значение DefaultTooltip
1366   Записывает в OutActionableMessage.ActionMessage значение DefaultActionMessage
1367   Записывает в OutActionableMessage.ActionCallback значение [LogFinalNumberOfDirtyProxies]() { UE::Landscape::BuildAll(UE::Landscape::EBuildFlags::WriteFinalLog); LogFinalNumberOfDirtyProxies(); }
1373   Возвращает true
1376 Если (int32 OutdatedProxiesCount = NumOutdatedProxyPerFlag[GetOutdatedDataFlagIndex(EOutdatedDataFlags::GrassMaps)])
1378   Записывает в OutActionableMessage.Message значение FText::Format(LOCTEXT("GRASS_MAPS_NEED_TO_BE_REBUILT_FMT", "{0} Landscape {0}|plural(one=actor,other=actors) with grass maps {0}|plural(one=needs,other=need) to be rebuilt"), OutdatedProxiesCount)
1379   Записывает в OutActionableMessage.Tooltip значение DefaultTooltip
1380   Записывает в OutActionableMessage.ActionMessage значение DefaultActionMessage
1381   Записывает в OutActionableMessage.ActionCallback значение [LogFinalNumberOfDirtyProxies]() { UE::Landscape::BuildGrassMaps(UE::Landscape::EBuildFlags::WriteFinalLog); LogFinalNumberOfDirtyProxies(); }
1387   Возвращает true
1390 Если (int32 OutdatedProxiesCount = NumOutdatedProxyPerFlag[GetOutdatedDataFlagIndex(EOutdatedDataFlags::PhysicalMaterials)])
1392   Записывает в OutActionableMessage.Message значение FText::Format(LOCTEXT("LANDSCAPE_PHYSICALMATERIAL_NEED_TO_BE_REBUILT_FMT", "{0} Landscape {0}|plural(one=actor,other=actors) with physical materials {0}|plural(one=needs,other=need) to be rebuilt"), OutdatedProxiesCount)
1393   Записывает в OutActionableMessage.Tooltip значение DefaultTooltip
1394   Записывает в OutActionableMessage.ActionMessage значение DefaultActionMessage
1395   Записывает в OutActionableMessage.ActionCallback значение [LogFinalNumberOfDirtyProxies]() { UE::Landscape::BuildPhysicalMaterial(UE::Landscape::EBuildFlags::WriteFinalLog); LogFinalNumberOfDirtyProxies(); }
1401   Возвращает true
1404 Если (int32 OutdatedProxiesCount = NumOutdatedProxyPerFlag[GetOutdatedDataFlagIndex(EOutdatedDataFlags::NaniteMeshes)])
1406   Записывает в OutActionableMessage.Message значение FText::Format(LOCTEXT("LANDSCAPE_NANITE_MESHES_NEED_TO_BE_REBUILT_FMT", "{0} Landscape {0}|plural(one=actor,other=actors) with Nanite meshes {0}|plural(one=needs,other=need) to be rebuilt"), OutdatedProxiesCount)
1407   Записывает в OutActionableMessage.Tooltip значение DefaultTooltip
1408   Записывает в OutActionableMessage.ActionMessage значение DefaultActionMessage
1409   Записывает в OutActionableMessage.ActionCallback значение [LogFinalNumberOfDirtyProxies]() { UE::Landscape::BuildNanite(UE::Landscape::EBuildFlags::WriteFinalLog); LogFinalNumberOfDirtyProxies(); }
1415   Возвращает true
1418 Если (int32 OutdatedProxiesCount = NumOutdatedProxyPerFlag[GetOutdatedDataFlagIndex(EOutdatedDataFlags::PackageModified)])
1420   Записывает в OutActionableMessage.Message значение FText::Format(LOCTEXT("LandscapeModified.Message", "{0} Landscape {0}|plural(one=actor,other=actors) {0}|plural(one=is,other=are) out of date and {0}|plural(one=needs,other=need) to be rebuilt"), OutdatedProxiesCount)
1421   Записывает в OutActionableMessage.Tooltip значение LOCTEXT("LandscapeModified.Tooltip", "The Landscape actors visible in your level have been modified as a result of changes to other assets.\nThese changes need to be applied to the Landscape assets.")
1422   Записывает в OutActionableMessage.ActionMessage значение LOCTEXT("LandscapeModified.Action", "Update")
1423   Записывает в OutActionableMessage.ActionCallback значение [LogFinalNumberOfDirtyProxies]() { UE::Landscape::MarkModifiedLandscapesAsDirty(UE::Landscape::EBuildFlags::WriteFinalLog); LogFinalNumberOfDirtyProxies(); }
1429   Возвращает true
1432 Возвращает false
```

<a id="sym-1454175"></a>

## ULandscapeSubsystem::GetActionableMessage::__anonfd0026c71102

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 1337 · function

```
ULandscapeSubsystem::GetActionableMessage::__anonfd0026c71102(const TTuple<ALandscapeProxy*, EOutdatedDataFlags>& ProxyAndFlag)
```

Лямбда AST · строки 1337–1353

```
1336 Захват лямбды — [&OutdatedProxies, &NumOutdatedProxyPerFlag, &NumTotalOutdatedProxy, &OutdatedFlagsUnion]
1338 Объявляет — ALandscape* ParentLandscape = ProxyAndFlag.Key->GetLandscapeActor();
1341 Если ((ParentLandscape == nullptr) || !ParentLandscape->HasLandscapeEdMode())
1343   Операция — ++NumTotalOutdatedProxy
1344   Обновляет OutdatedFlagsUnion операцией |= с ProxyAndFlag.Value
1346   Объявляет — uint32 RemainingFlags = static_cast<uint32>(ProxyAndFlag.Value);
1347   Цикл с условием — while (RemainingFlags != 0)
1349     Объявляет — uint32 FlagIndex = FBitSet::GetAndClearNextBit(RemainingFlags);
1350     Операция — ++NumOutdatedProxyPerFlag[FlagIndex]
```

<a id="sym-1454176"></a>

## ULandscapeSubsystem::GetActionableMessage::__anonfd0026c71202

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 1356 · function

```
ULandscapeSubsystem::GetActionableMessage::__anonfd0026c71202()
```

Лямбда AST · строки 1356–1359

```
1355 Захват лямбды — [this]
1357 Объявляет — const int32 NumDirtyProxies = GetDirtyLandscapeProxyPackages().Num();
1358 Вызывает UE_LOGFMT_LOC(LogLandscape, Log, "BuildFinalNumberOfDirtyProxies", "{NumProxies} landscape {NumProxies}|plural(one=proxy,other=proxies) now need to be saved.", ("NumProxies", NumDirtyProxies))
```

<a id="sym-1454177"></a>

## ULandscapeSubsystem::GetActionableMessage::__anonfd0026c71302

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 1368 · function

```
ULandscapeSubsystem::GetActionableMessage::__anonfd0026c71302()
```

Лямбда AST · строки 1368–1371

```
1367 Захват лямбды — [LogFinalNumberOfDirtyProxies]
1369 Вызывает UE::Landscape::BuildAll(UE::Landscape::EBuildFlags::WriteFinalLog)
1370 Вызывает LogFinalNumberOfDirtyProxies()
```

<a id="sym-1454178"></a>

## ULandscapeSubsystem::GetActionableMessage::__anonfd0026c71402

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 1382 · function

```
ULandscapeSubsystem::GetActionableMessage::__anonfd0026c71402()
```

Лямбда AST · строки 1382–1385

```
1381 Захват лямбды — [LogFinalNumberOfDirtyProxies]
1383 Вызывает UE::Landscape::BuildGrassMaps(UE::Landscape::EBuildFlags::WriteFinalLog)
1384 Вызывает LogFinalNumberOfDirtyProxies()
```

<a id="sym-1454179"></a>

## ULandscapeSubsystem::GetActionableMessage::__anonfd0026c71502

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 1396 · function

```
ULandscapeSubsystem::GetActionableMessage::__anonfd0026c71502()
```

Лямбда AST · строки 1396–1399

```
1395 Захват лямбды — [LogFinalNumberOfDirtyProxies]
1397 Вызывает UE::Landscape::BuildPhysicalMaterial(UE::Landscape::EBuildFlags::WriteFinalLog)
1398 Вызывает LogFinalNumberOfDirtyProxies()
```

<a id="sym-1454180"></a>

## ULandscapeSubsystem::GetActionableMessage::__anonfd0026c71602

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 1410 · function

```
ULandscapeSubsystem::GetActionableMessage::__anonfd0026c71602()
```

Лямбда AST · строки 1410–1413

```
1409 Захват лямбды — [LogFinalNumberOfDirtyProxies]
1411 Вызывает UE::Landscape::BuildNanite(UE::Landscape::EBuildFlags::WriteFinalLog)
1412 Вызывает LogFinalNumberOfDirtyProxies()
```

<a id="sym-1454181"></a>

## ULandscapeSubsystem::GetActionableMessage::__anonfd0026c71702

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 1424 · function

```
ULandscapeSubsystem::GetActionableMessage::__anonfd0026c71702()
```

Лямбда AST · строки 1424–1427

```
1423 Захват лямбды — [LogFinalNumberOfDirtyProxies]
1425 Вызывает UE::Landscape::MarkModifiedLandscapesAsDirty(UE::Landscape::EBuildFlags::WriteFinalLog)
1426 Вызывает LogFinalNumberOfDirtyProxies()
```

<a id="sym-1454182"></a>

## ULandscapeSubsystem::GetAppCurrentDateTime

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 1435 · function

```
FDateTime ULandscapeSubsystem::GetAppCurrentDateTime()
```

AST · строки 1435–1438

```
1437 Возвращает AppCurrentDateTime
```

<a id="sym-1454183"></a>

## ULandscapeSubsystem::CreateTrackedNaniteBuildState

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 1440 · function

```
TSharedRef<UE::Landscape::Nanite::FAsyncBuildData> ULandscapeSubsystem::CreateTrackedNaniteBuildState(ALandscapeProxy * LandscapeProxy,int32 InLODToExport,const TArray<ULandscapeComponent * > & InComponentsToExport)
```

AST · строки 1440–1449

```
1443 Вызывает check(Proxies.Contains(LandscapeProxy))
1444 Объявляет — TSharedRef<UE::Landscape::Nanite::FAsyncBuildData> AsyncBuildData = LandscapeProxy->MakeAsyncNaniteBuildData(InLODToExport, InComponentsToExport);
1445 Записывает в AsyncBuildData->BuildCompleteEvent значение FGraphEvent::CreateGraphEvent()
1446 Записывает в AsyncBuildData->TimeStamp_Requested значение FPlatformTime::Seconds()
1447 Вызывает NaniteMeshBuildStates.Add(AsyncBuildData)
1448 Возвращает AsyncBuildData
```

<a id="sym-1454184"></a>

## ULandscapeSubsystem::AddNaniteFinalizeBuildEvent

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 1451 · function

```
void ULandscapeSubsystem::AddNaniteFinalizeBuildEvent(FGraphEventRef InNaniteFinalizeBuildEvent)
```

Передаёт управление NaniteFinalizeBuildEvents.Add с аргументами InNaniteFinalizeBuildEvent. Сам вызов записан как отдельная инструкция.

AST · строки 1451–1454

```
1453 Вызывает NaniteFinalizeBuildEvents.Add(InNaniteFinalizeBuildEvent)
```

<a id="sym-1454185"></a>

## ULandscapeSubsystem::FinishAllNaniteBuildsInFlightNow

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 1456 · function

```
bool ULandscapeSubsystem::FinishAllNaniteBuildsInFlightNow(EFinishAllNaniteBuildsInFlightFlags FinishFlags)
```

AST · строки 1456–1548

```
1458 Вызывает check(IsInGameThread())
1460 Объявляет — const int32 TotalMeshes = NaniteBuildsInFlight.load();
1462 Объявляет — const bool bAllowCancel = EnumHasAnyFlags(FinishFlags, EFinishAllNaniteBuildsInFlightFlags::AllowCancel);
1464 Объявляет — TOptional<FSlowTask> SlowTask;
1465 Если (EnumHasAnyFlags(FinishFlags, EFinishAllNaniteBuildsInFlightFlags::DisplaySlowTaskDialog))
1467   Вызывает SlowTask.Emplace(TotalMeshes, LOCTEXT("Landscape_BuildNanite", "Building Nanite Landscape Meshes"))
1469   Объявляет — const bool bShowCancelButton = bAllowCancel;
1470   Вызывает SlowTask.GetValue().Initialize()
1471   Вызывает SlowTask.GetValue().MakeDialog(bShowCancelButton)
1474 Объявляет — TArray<UObject*> IncompleteMeshes;
1477 Объявляет — bool bCancelled = false;
1478 Объявляет — int32 LastRemainingMeshes = TotalMeshes;
1479 Цикл с условием — while (AreNaniteBuildsInProgress())
1481   Объявляет — int32 Remaining = NaniteBuildsInFlight.load();
1482   Объявляет — int32 MeshesProcessed = LastRemainingMeshes - Remaining;
1483   Записывает в LastRemainingMeshes значение Remaining
1485   Если (SlowTask.IsSet())
1487     Вызывает SlowTask.GetValue().EnterProgressFrame(MeshesProcessed, FText::Format(LOCTEXT("Landscape_BuildNaniteProgress", "Building Nanite Landscape Mesh ({0} of {1})"), FText::AsNumber(TotalMeshes - LastRemainingMeshes), FText::AsNumber(TotalMeshes)))
1492   Вызывает IncompleteMeshes.Reset()
1493   Объявляет — bool bAnyStalled = false;
1494   Объявляет — bool bAnyNotStalled = false;
1495   Перебор — for (TSharedRef<UE::Landscape::Nanite::FAsyncBuildData> AsyncBuildData : NaniteMeshBuildStates)
1497     Если (!AsyncBuildData->bIsComplete)
1499       Если (AsyncBuildData->CheckForStallAndWarn())
1501         Записывает в bAnyStalled значение true
1503       Иначе
1505         Записывает в bAnyNotStalled значение true
1507       Вызывает IncompleteMeshes.Add(AsyncBuildData->NaniteStaticMesh.Get())
1511   Если (IncompleteMeshes.Num() > 0)
1513     Вызывает FAssetCompilingManager::Get().FinishCompilationForObjects(IncompleteMeshes)
1516   Объявляет — const bool bCancelWhenAllStalled = false;
1517   Если (bCancelWhenAllStalled && bAnyStalled && !bAnyNotStalled)
1520     Вызывает UE_LOGF(LogLandscape, Warning, "Cancelling Nanite Build because it is taking too long, nanite meshes may not be up to date")
1521     Записывает в bCancelled значение true
1522     Выходит из ближайшего цикла или switch — break;
1525   Если (bAllowCancel && SlowTask.IsSet() && SlowTask.GetValue().ShouldCancel())
1529     Записывает в bCancelled значение true
1530     Выходит из ближайшего цикла или switch — break;
1535   Вызывает FTaskGraphInterface::Get().ProcessThreadUntilIdle(ENamedThreads::GameThread)
1538   Вызывает TickNaniteFinalizeBuildEvents()
1541 Если (SlowTask.IsSet())
1543   Вызывает SlowTask.GetValue().Destroy()
1544   Вызывает SlowTask.Reset()
1547 Возвращает !bCancelled && !AreNaniteBuildsInProgress()
```

<a id="sym-1454186"></a>

## ULandscapeSubsystem::TickNaniteFinalizeBuildEvents

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 1550 · function

```
void ULandscapeSubsystem::TickNaniteFinalizeBuildEvents()
```

AST · строки 1550–1554

```
1552 Вызывает check(IsInGameThread())
1553 Вызывает NaniteFinalizeBuildEvents.RemoveAllSwap([](const FGraphEventRef& Ref) -> bool { return Ref->IsComplete(); })
```

<a id="sym-1454187"></a>

## ULandscapeSubsystem::TickNaniteFinalizeBuildEvents::__anonfd0026c71802

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 1553 · function

```
bool ULandscapeSubsystem::TickNaniteFinalizeBuildEvents::__anonfd0026c71802(const FGraphEventRef& Ref)
```

Лямбда AST · строки 1553–1553

```
1553 Захват лямбды — []
1553 Возвращает Ref->IsComplete()
```

<a id="sym-1454188"></a>

## ULandscapeSubsystem::IsMultithreadedNaniteBuildEnabled

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 1556 · function

```
bool ULandscapeSubsystem::IsMultithreadedNaniteBuildEnabled()
```

Результат определяет оператор > для левого операнда LandscapeMultithreadNaniteBuild и правого операнда 0.

AST · строки 1556–1559

```
1558 Возвращает LandscapeMultithreadNaniteBuild > 0
```

<a id="sym-1454189"></a>

## ULandscapeSubsystem::IsLiveNaniteRebuildEnabled

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 1561 · function

```
bool ULandscapeSubsystem::IsLiveNaniteRebuildEnabled()
```

Результат определяет оператор > для левого операнда LiveRebuildNaniteOnModification и правого операнда 0.

AST · строки 1561–1564

```
1563 Возвращает LiveRebuildNaniteOnModification > 0
```

<a id="sym-1454190"></a>

## ULandscapeSubsystem::AreNaniteBuildsInProgress

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 1566 · function

```
bool ULandscapeSubsystem::AreNaniteBuildsInProgress() const
```

AST · строки 1566–1570

```
1568 Вызывает check(IsInGameThread())
1569 Возвращает (NaniteBuildsInFlight.load() > 0) || !NaniteFinalizeBuildEvents.IsEmpty()
```

<a id="sym-1454191"></a>

## ULandscapeSubsystem::IncNaniteBuild

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 1572 · function

```
void ULandscapeSubsystem::IncNaniteBuild()
```

AST · строки 1572–1575

```
1574 Операция — NaniteBuildsInFlight++
```

<a id="sym-1454192"></a>

## ULandscapeSubsystem::DecNaniteBuild

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 1577 · function

```
void ULandscapeSubsystem::DecNaniteBuild()
```

AST · строки 1577–1581

```
1579 Операция — NaniteBuildsInFlight--
1580 Операция — NaniteStaticMeshesInFlight--
```

<a id="sym-1454193"></a>

## ULandscapeSubsystem::WaitLaunchNaniteBuild

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 1583 · function

```
void ULandscapeSubsystem::WaitLaunchNaniteBuild()
```

AST с фрагментами · строки 1583–1608

```
1585 Операция — ON_SCOPE_EXIT { ++NaniteStaticMeshesInFlight; }
1590 Если (LandscapeMultithreadNaniteBuild != 0 && LandscapeMaxSimultaneousMultithreadNaniteBuilds == -1)
1592   Завершает вызов без значения
1595 Объявляет — const int32 MaxNaniteBuilds = LandscapeMultithreadNaniteBuild ? LandscapeMaxSimultaneousMultithreadNaniteBuilds : 1;
1597 Если (MaxNaniteBuilds < 0)
1599   Завершает вызов без значения
1602 Цикл с условием — while(NaniteStaticMeshesInFlight >= MaxNaniteBuilds)
1604   Вызывает FPlatformProcess::Sleep(0.05f)
1607 Вызывает check((LandscapeMultithreadNaniteBuild != 0) || (NaniteStaticMeshesInFlight <= 1))
```

<a id="sym-1454194"></a>

## ULandscapeSubsystem::FDelegateAccess::FDelegateAccess

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 1610 · function

```
ULandscapeSubsystem::FDelegateAccess::FDelegateAccess(FOnHeightmapStreamedDelegate & InOnHeightmapStreamed,FOnLandscapeProxyComponentDataChanged & InOnLandscapeProxyComponentDataChanged,FOnLandscapeProxyMaterialChanged & InOnLandscapeProxyMaterialChanged)
```

Границы Ctags · строки 1610–1614

```
1614 Пустое тело функции.
```

<a id="sym-1454195"></a>

## ULandscapeSubsystem::GetDelegateAccess

Source/Runtime/Landscape/Private/LandscapeSubsystem.cpp, строка 1616 · function

```
ULandscapeSubsystem::FDelegateAccess ULandscapeSubsystem::GetDelegateAccess() const
```

Возвращает результат FDelegateAccess с аргументами OnHeightmapStreamedDelegate, OnLandscapeProxyComponentDataChangedDelegate, OnLandscapeProxyMaterialChangedDelegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1616–1619

```
1618 Возвращает FDelegateAccess(OnHeightmapStreamedDelegate, OnLandscapeProxyComponentDataChangedDelegate, OnLandscapeProxyMaterialChangedDelegate)
```

<a id="sym-1454196"></a>

## UE::Landscape::Private::Hash64ToGUID

Source/Runtime/Landscape/Private/LandscapeTextureHash.cpp, строка 25 · function

```
FGuid UE::Landscape::Private::Hash64ToGUID(uint64 Hash)
```

AST · строки 25–30

```
27 Объявляет — uint32 LowBits = Hash & 0xffffffff;
28 Объявляет — uint32 HighBits = Hash >> 32;
29 Возвращает FGuid(HighBits, HighBits + LowBits + 0xbb4824dc, HighBits ^ LowBits, LowBits)
```

<a id="sym-1454197"></a>

## UE::Landscape::Private::GUIDToHash64

Source/Runtime/Landscape/Private/LandscapeTextureHash.cpp, строка 33 · function

```
uint64 UE::Landscape::Private::GUIDToHash64(const FGuid & GUID)
```

AST · строки 33–36

```
35 Возвращает (static_cast<uint64>(GUID.A) << 32) + GUID.D
```

<a id="sym-1454198"></a>

## ULandscapeTextureHash::SetInitialStateOnPostLoad

Source/Runtime/Landscape/Private/LandscapeTextureHash.cpp, строка 39 · function

```
void ULandscapeTextureHash::SetInitialStateOnPostLoad(UTexture2D * LandscapeTexture,ELandscapeTextureUsage TextureUsage,ELandscapeTextureType TextureType)
```

AST · строки 39–55

```
41 Объявляет — ULandscapeTextureHash* TextureHash = LandscapeTexture->GetAssetUserData<ULandscapeTextureHash>();
42 Если (TextureHash == nullptr)
45   Записывает в TextureHash значение NewObject<ULandscapeTextureHash>(LandscapeTexture)
46   Вызывает LandscapeTexture->AddAssetUserData(TextureHash)
48   Объявляет — FGuid LandscapeTextureSourceId = LandscapeTexture->Source.GetId();
49   Записывает в TextureHash->TextureHashGUID значение LandscapeTextureSourceId
50   Записывает в TextureHash->LastSourceID значение LandscapeTextureSourceId
51   Записывает в TextureHash->TextureType значение TextureType
52   Записывает в TextureHash->TextureUsage значение TextureUsage
53   Вызывает TextureHash->RecentlySerializedHashes.Add(LandscapeTextureSourceId, LandscapeTextureSourceId)
```

<a id="sym-1454199"></a>

## ULandscapeTextureHash::CheckHashIsUpToDate

Source/Runtime/Landscape/Private/LandscapeTextureHash.cpp, строка 57 · function

```
void ULandscapeTextureHash::CheckHashIsUpToDate(UTexture2D * LandscapeTexture)
```

AST · строки 57–62

```
59 Объявляет — ULandscapeTextureHash* TextureHash = LandscapeTexture->GetAssetUserData<ULandscapeTextureHash>();
60 Вызывает check(TextureHash != nullptr)
61 Вызывает check(LandscapeTexture->Source.GetId() == TextureHash->LastSourceID)
```

<a id="sym-1454200"></a>

## ULandscapeTextureHash::CalculateTextureHashGUID

Source/Runtime/Landscape/Private/LandscapeTextureHash.cpp, строка 64 · function

```
FGuid ULandscapeTextureHash::CalculateTextureHashGUID(UTexture2D * LandscapeTexture,ELandscapeTextureType TextureType,bool & bOutHashIsValid)
```

AST · строки 64–68

```
66 Объявляет — uint64 Hash64 = CalculateTextureHash64(LandscapeTexture, TextureType, bOutHashIsValid);
67 Возвращает UE::Landscape::Private::Hash64ToGUID(Hash64)
```

<a id="sym-1454201"></a>

## ULandscapeTextureHash::CalculateTextureHash64

Source/Runtime/Landscape/Private/LandscapeTextureHash.cpp, строка 70 · function

```
uint64 ULandscapeTextureHash::CalculateTextureHash64(UTexture2D * LandscapeTexture,ELandscapeTextureType TextureType,bool & bOutHashIsValid)
```

AST · строки 70–90

```
72 Объявляет — const int32 MipIndex = 0;
73 Объявляет — const int64 MipSizeInBytes = LandscapeTexture->Source.CalcMipSize(MipIndex);
74 Объявляет — const int64 MipSizeInPixels = MipSizeInBytes / 4;
75 Объявляет — uint64 Hash;
76 Объявляет — const FColor* MipData = (const FColor*)LandscapeTexture->Source.LockMipReadOnly(MipIndex);
77 Если (MipData)
79   Записывает в bOutHashIsValid значение true
80   Записывает в Hash значение CalculateTextureHash64(MipData, MipSizeInPixels, TextureType)
81   Вызывает LandscapeTexture->Source.UnlockMip(MipIndex)
83 Иначе
85   Вызывает UE_LOGF(LogLandscape, Warning, "Could not calculate the texture hash for landscape texture '%ls' because the texture could not be locked (it may be corrupt or being modified incorrectly)", *LandscapeTexture->GetName())
86   Записывает в Hash значение 0
87   Записывает в bOutHashIsValid значение false
89 Возвращает Hash
```

<a id="sym-1454202"></a>

## ULandscapeTextureHash::CalculateTextureHash64

Source/Runtime/Landscape/Private/LandscapeTextureHash.cpp, строка 92 · function

```
uint64 ULandscapeTextureHash::CalculateTextureHash64(const FColor * Mip0Data,int32 PixelCount,ELandscapeTextureType TextureType)
```

AST · строки 92–130

```
94 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULandscapeTextureHash::CalculateTextureHash)
96 Объявляет — uint64 NewHash = 0;
98 Выбор ветви — switch (TextureType)
100   Ветка ELandscapeTextureType::Unknown
101     Вызывает check(TextureType != ELandscapeTextureType::Unknown)
102     Выходит из ближайшего цикла или switch — break;
103   Ветка ELandscapeTextureType::Heightmap
105     Объявляет — uint32 CRCHashG = 0;
106     Объявляет — uint32 CRCHashR = 1;
108     Цикл — for (int32 i = 0; i < PixelCount; i++)
111       Записывает в CRCHashG значение FCrc::TypeCrc32(Mip0Data->G, CRCHashG)
112       Записывает в CRCHashR значение FCrc::TypeCrc32(Mip0Data->R, CRCHashR)
113       Операция — Mip0Data++
116     Записывает в NewHash значение (((uint64)CRCHashR) << 32) + CRCHashG
118     Выходит из ближайшего цикла или switch — break;
119   Ветка ELandscapeTextureType::Weightmap
121     Записывает в NewHash значение CityHash64(reinterpret_cast<const char*>(Mip0Data), PixelCount * sizeof(FColor))
123     Выходит из ближайшего цикла или switch — break;
124   Ветка default
125     Вызывает checkf(false, TEXT("TextureType is invalid: %d"), EnumToUnderlyingType(TextureType))
126     Выходит из ближайшего цикла или switch — break;
129 Возвращает NewHash
```

<a id="sym-1454203"></a>

## ULandscapeTextureHash::DoesTextureDataChangeExceedThreshold

Source/Runtime/Landscape/Private/LandscapeTextureHash.cpp, строка 132 · function

```
bool ULandscapeTextureHash::DoesTextureDataChangeExceedThreshold(const FColor * Mip0Data,const FColor * OldMip0Data,int32 PixelCount,ELandscapeTextureType TextureType,uint64 OldHash,uint64 NewHash,TOptional<uint8> & OutChangedWeightmapChannelsMasks)
```

AST · строки 132–230

```
135 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULandscapeTextureHash::DoesTextureDataChangeExceedThreshold)
137 Объявляет — bool bExceedsThreshold = false;
139 Выбор ветви — switch (TextureType)
141   Ветка ELandscapeTextureType::Unknown
142     Вызывает check(TextureType != ELandscapeTextureType::Unknown)
143     Выходит из ближайшего цикла или switch — break;
144   Ветка ELandscapeTextureType::Heightmap
146     Объявляет — int32 DirtyHeightmapHeightThreshold = CVarLandscapeDirtyHeightmapHeightThreshold.GetValueOnGameThread();
147     Если (DirtyHeightmapHeightThreshold <= 0)
150       Записывает в bExceedsThreshold значение (OldHash != NewHash)
151       Выходит из ближайшего цикла или switch — break;
154     Цикл — for (int32 i = 0; i < PixelCount; i++)
156       Объявляет — const FColor& OldColor = *OldMip0Data;
157       Объявляет — const FColor& NewColor = *Mip0Data;
159       Если (OldColor != NewColor)
161         Объявляет — uint16 OldHeight = ((static_cast<uint16>(OldColor.R) << 8) | static_cast<uint16>(OldColor.G));
162         Объявляет — uint16 NewHeight = ((static_cast<uint16>(NewColor.R) << 8) | static_cast<uint16>(NewColor.G));
163         Если (uint16 Diff = (NewHeight > OldHeight) ? (NewHeight - OldHeight) : (OldHeight - NewHeight); Diff > DirtyHeightmapHeightThreshold)
165           Записывает в bExceedsThreshold значение true
166           Выходит из ближайшего цикла или switch — break;
170       Операция — Mip0Data++
171       Операция — OldMip0Data++
174     Выходит из ближайшего цикла или switch — break;
175   Ветка ELandscapeTextureType::Weightmap
177     Объявляет — int32 DirtyWeightmapThreshold = CVarLandscapeDirtyWeightmapThreshold.GetValueOnGameThread();
178     Если ((DirtyWeightmapThreshold <= 0) && !OutChangedWeightmapChannelsMasks.IsSet())
181       Записывает в bExceedsThreshold значение (OldHash != NewHash)
182       Выходит из ближайшего цикла или switch — break;
185     Цикл — for (int32 Index = 0; Index < PixelCount; ++Index)
187       Объявляет — const FColor& OldColor = *OldMip0Data;
188       Объявляет — const FColor& NewColor = *Mip0Data;
190       Если (OldColor != NewColor)
192         Объявляет — auto DiffChannel = [DirtyWeightmapThreshold](uint8 InOldValue, uint8 InNewValue) -> bool { uint8 Diff = (InNewValue > InOldValue) ? (InNewValue - InOldValue) : (InOldValue - InNewValue); return (Diff > DirtyWeightmapThreshold); };
198         Объявляет — uint8 DiffMask = ((uint8)(DiffChannel(OldColor.R, NewColor.R) ? 1 : 0) << 0) | ((uint8)(DiffChannel(OldColor.G, NewColor.G) ? 1 : 0) << 1) | ((uint8)(DiffChannel(OldColor.B, NewColor.B) ? 1 : 0) << 2) | ((uint8)(DiffChannel(OldColor.A, NewColor.A) ? 1 : 0) << 3);
204         Если (DiffMask != 0)
206           Записывает в bExceedsThreshold значение true
207           Если (OutChangedWeightmapChannelsMasks.IsSet())
209             Обновляет *OutChangedWeightmapChannelsMasks операцией |= с DiffMask
211           Иначе
214             Выходит из ближайшего цикла или switch — break;
219       Операция — Mip0Data++
220       Операция — OldMip0Data++
223     Выходит из ближайшего цикла или switch — break;
224   Ветка default
225     Вызывает checkf(false, TEXT("TextureType is invalid: %d"), EnumToUnderlyingType(TextureType))
226     Выходит из ближайшего цикла или switch — break;
229 Возвращает bExceedsThreshold
```

<a id="sym-1454204"></a>

## ULandscapeTextureHash::DoesTextureDataChangeExceedThreshold::__anon85390f6d0102

Source/Runtime/Landscape/Private/LandscapeTextureHash.cpp, строка 193 · function

```
bool ULandscapeTextureHash::DoesTextureDataChangeExceedThreshold::__anon85390f6d0102(uint8 InOldValue, uint8 InNewValue)
```

Лямбда AST · строки 193–196

```
192 Захват лямбды — [DirtyWeightmapThreshold]
194 Объявляет — uint8 Diff = (InNewValue > InOldValue) ? (InNewValue - InOldValue) : (InOldValue - InNewValue);
195 Возвращает (Diff > DirtyWeightmapThreshold)
```

<a id="sym-1454205"></a>

## ULandscapeTextureHash::SetHash64

Source/Runtime/Landscape/Private/LandscapeTextureHash.cpp, строка 232 · function

```
void ULandscapeTextureHash::SetHash64(UTexture2D * LandscapeTexture,uint64 NewHash64,ELandscapeTextureUsage TextureUsage,ELandscapeTextureType TextureType)
```

AST · строки 232–266

```
234 Вызывает check(TextureUsage != ELandscapeTextureUsage::Unknown)
235 Вызывает check(TextureType != ELandscapeTextureType::Unknown)
237 Объявляет — ULandscapeTextureHash* TextureHash = LandscapeTexture->GetAssetUserData<ULandscapeTextureHash>();
238 Если (TextureHash == nullptr)
241   Записывает в TextureHash значение NewObject<ULandscapeTextureHash>(LandscapeTexture)
242   Вызывает LandscapeTexture->AddAssetUserData(TextureHash)
244 Иначе
247   Вызывает check(TextureHash->TextureUsage == TextureUsage || TextureHash->TextureUsage == ELandscapeTextureUsage::Unknown)
248   Вызывает check(TextureHash->TextureType == TextureType || TextureHash->TextureType == ELandscapeTextureType::Unknown)
250 Объявляет — FGuid LandscapeTextureSourceId = LandscapeTexture->Source.GetId();
253 Объявляет — FGuid NewHashGUID;
254 Если (FGuid* CachedHash = TextureHash->RecentlySerializedHashes.Find(LandscapeTextureSourceId))
256   Записывает в NewHashGUID значение *CachedHash
258 Иначе
260   Записывает в NewHashGUID значение UE::Landscape::Private::Hash64ToGUID(NewHash64)
262 Записывает в TextureHash->TextureHashGUID значение NewHashGUID
263 Записывает в TextureHash->LastSourceID значение LandscapeTextureSourceId
264 Записывает в TextureHash->TextureType значение TextureType
265 Записывает в TextureHash->TextureUsage значение TextureUsage
```

<a id="sym-1454206"></a>

## ULandscapeTextureHash::UpdateHash

Source/Runtime/Landscape/Private/LandscapeTextureHash.cpp, строка 268 · function

```
void ULandscapeTextureHash::UpdateHash(UTexture2D * LandscapeTexture,ELandscapeTextureUsage TextureUsage,ELandscapeTextureType TextureType,bool bForceUpdate)
```

AST · строки 268–337

```
270 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULandscapeTextureHash::UpdateHash)
272 Объявляет — FGuid LandscapeTextureSourceId = LandscapeTexture->Source.GetId();
274 Объявляет — bool bNewlyCreated = false;
275 Объявляет — ULandscapeTextureHash* TextureHash = LandscapeTexture->GetAssetUserData<ULandscapeTextureHash>();
276 Если (TextureHash == nullptr)
279   Записывает в TextureHash значение NewObject<ULandscapeTextureHash>(LandscapeTexture)
280   Вызывает LandscapeTexture->AddAssetUserData(TextureHash)
281   Записывает в bNewlyCreated значение true
283 Иначе
285   Если (!bForceUpdate && (LandscapeTextureSourceId == TextureHash->LastSourceID))
288     Вызывает check(TextureHash->TextureUsage == TextureUsage || TextureUsage == ELandscapeTextureUsage::Unknown)
289     Вызывает check(TextureHash->TextureType == TextureType || TextureType == ELandscapeTextureType::Unknown)
290     Завершает вызов без значения
294 Если (TextureUsage == ELandscapeTextureUsage::Unknown)
296   Записывает в TextureUsage значение TextureHash->TextureUsage
298 Если (TextureType == ELandscapeTextureType::Unknown)
300   Записывает в TextureType значение TextureHash->TextureType
303 Объявляет — FGuid NewHash;
304 Объявляет — bool bHashIsValid = true;
305 Если ((TextureUsage != ELandscapeTextureUsage::FinalData) || (TextureType == ELandscapeTextureType::Unknown))
309   Записывает в NewHash значение LandscapeTextureSourceId
311 Иначе
314   Если (FGuid* CachedHash = TextureHash->RecentlySerializedHashes.Find(LandscapeTextureSourceId))
316     Записывает в NewHash значение *CachedHash
318   Иначе
321     Записывает в NewHash значение CalculateTextureHashGUID(LandscapeTexture, TextureType, bHashIsValid)
325 Если (bHashIsValid)
327   Записывает в TextureHash->TextureHashGUID значение NewHash
328   Записывает в TextureHash->LastSourceID значение LandscapeTextureSourceId
329   Записывает в TextureHash->TextureType значение TextureType
330   Записывает в TextureHash->TextureUsage значение TextureUsage
332   Если (bNewlyCreated)
334     Вызывает TextureHash->RecentlySerializedHashes.Add(LandscapeTextureSourceId, NewHash)
```

<a id="sym-1454207"></a>

## ULandscapeTextureHash::GetHash

Source/Runtime/Landscape/Private/LandscapeTextureHash.cpp, строка 339 · function

```
FGuid ULandscapeTextureHash::GetHash(UTexture2D * LandscapeTexture)
```

AST · строки 339–359

```
342 Объявляет — ULandscapeTextureHash* TextureHash = LandscapeTexture->GetAssetUserData<ULandscapeTextureHash>();
343 Если ((TextureHash == nullptr) || (TextureHash->TextureUsage != ELandscapeTextureUsage::FinalData) || (TextureHash->TextureType == ELandscapeTextureType::Unknown))
346   Вызывает check(LandscapeTexture->Source.IsValid())
347   Возвращает LandscapeTexture->Source.GetId()
349 Если (LandscapeTexture->Source.GetId() != TextureHash->LastSourceID)
356   Вызывает UpdateHash(LandscapeTexture, TextureHash->TextureUsage, TextureHash->TextureType, /*bForceUpdate=*/ true)
358 Возвращает TextureHash->TextureHashGUID
```

<a id="sym-1454208"></a>

## ULandscapeTextureHash::Serialize

Source/Runtime/Landscape/Private/LandscapeTextureHash.cpp, строка 361 · function

```
void ULandscapeTextureHash::Serialize(FArchive & Ar)
```

AST · строки 361–393

```
363 Объявляет — bool bUpdateRecentlySerializedHashes = Ar.IsPersistent() && !Ar.IsObjectReferenceCollector() && !HasAnyFlags(RF_ArchetypeObject | RF_ClassDefaultObject | RF_DefaultSubObject);
364 Если (bUpdateRecentlySerializedHashes && Ar.IsSaving())
366   Объявляет — UTexture2D* ParentTexture = Cast<UTexture2D>(GetOuter());
367   Если (ParentTexture && (ParentTexture->Source.GetId() != LastSourceID))
371     Вызывает UpdateHash(ParentTexture, TextureUsage, TextureType, /*bForceUpdate=*/ true)
376   Если (!RecentlySerializedHashes.Contains(LastSourceID))
378     Вызывает RecentlySerializedHashes.Add(LastSourceID, TextureHashGUID)
382 Вызывает Super::Serialize(Ar)
384 Если (bUpdateRecentlySerializedHashes && Ar.IsLoading())
388   Если (!RecentlySerializedHashes.Contains(LastSourceID))
390     Вызывает RecentlySerializedHashes.Add(LastSourceID, TextureHashGUID)
```

<a id="sym-1454209"></a>

## UE::Landscape::Private::IsDuplicateCoord

Source/Runtime/Landscape/Private/LandscapeTextureStorageProvider.cpp, строка 30 · function

```
bool UE::Landscape::Private::IsDuplicateCoord(int32 XY,int32 MipBoundaryOffset)
```

AST · строки 30–34

```
32 Вызывает checkSlow(FMath::IsPowerOfTwo(MipBoundaryOffset))
33 Возвращает (XY != 0) && ((XY & (MipBoundaryOffset - 1)) == 0)
```

<a id="sym-1454210"></a>

## FLandscapeTextureMipEdgeOverrideProvider::FLandscapeTextureMipEdgeOverrideProvider

Source/Runtime/Landscape/Private/LandscapeTextureStorageProvider.cpp, строка 37 · function

```
FLandscapeTextureMipEdgeOverrideProvider::FLandscapeTextureMipEdgeOverrideProvider(ULandscapeHeightmapTextureEdgeFixup * InEdgeFixup,UTexture2D * InTexture)
```

AST · строки 37–42

```
38 Инициализирует — : FTextureMipDataProvider(InTexture, ETickState::GetMips, ETickThread::Async)
40 Записывает в this->EdgeFixup значение InEdgeFixup
41 Записывает в TextureName значение InTexture->GetFName()
```

<a id="sym-1454211"></a>

## FLandscapeTextureMipEdgeOverrideProvider::~FLandscapeTextureMipEdgeOverrideProvider

Source/Runtime/Landscape/Private/LandscapeTextureStorageProvider.cpp, строка 44 · function

```
FLandscapeTextureMipEdgeOverrideProvider::~FLandscapeTextureMipEdgeOverrideProvider()
```

AST · строки 44–46

```
45 Пустое тело функции.
```

<a id="sym-1454212"></a>

## FLandscapeTextureMipEdgeOverrideProvider::Init

Source/Runtime/Landscape/Private/LandscapeTextureStorageProvider.cpp, строка 48 · function

```
void FLandscapeTextureMipEdgeOverrideProvider::Init(const FTextureUpdateContext & Context,const FTextureUpdateSyncOptions & SyncOptions)
```

Передаёт управление AdvanceTo с аргументами ETickState::GetMips, ETickThread::Async. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает AdvanceTo(ETickState::GetMips, ETickThread::Async)
```

<a id="sym-1454213"></a>

## FLandscapeTextureMipEdgeOverrideProvider::GetMips

Source/Runtime/Landscape/Private/LandscapeTextureStorageProvider.cpp, строка 53 · function

```
int32 FLandscapeTextureMipEdgeOverrideProvider::GetMips(const FTextureUpdateContext & Context,int32 StartingMipIndex,const FTextureMipInfoArray & MipInfos,const FTextureUpdateSyncOptions & SyncOptions)
```

AST · строки 53–60

```
56 Записывает в DestMipInfos значение MipInfos
58 Вызывает AdvanceTo(ETickState::PollMips, ETickThread::Async)
59 Возвращает StartingMipIndex
```

<a id="sym-1454214"></a>

## FLandscapeTextureMipEdgeOverrideProvider::PollMips

Source/Runtime/Landscape/Private/LandscapeTextureStorageProvider.cpp, строка 62 · function

```
bool FLandscapeTextureMipEdgeOverrideProvider::PollMips(const FTextureUpdateSyncOptions & SyncOptions)
```

AST · строки 62–108

```
64 Объявляет — using namespace UE::Landscape;
71 Объявляет — bool bSuccess= true;
73 Если (!ShouldPatchStreamingMipEdges())
75   Вызывает AdvanceTo(ETickState::Done, ETickThread::None)
76   Возвращает bSuccess
79 Если ((EdgeFixup == nullptr) || !EdgeFixup->IsActive())
84   Вызывает PROVIDER_DEBUG_LOG_DETAIL(TEXT("---- PollMips Coord Mips (%d ... %d) -- NOT READY"), PendingFirstLODIdx, CurrentFirstLODIdx - 1)
85   Вызывает AdvanceTo(ETickState::Done, ETickThread::None)
86   Возвращает bSuccess
89 Объявляет — int32 PatchedEdges = 0;
92 Объявляет — FReadScopeLock ScopeReadLock(EdgeFixup->ActiveGroup->RWLock);
95 Объявляет — FNeighborSnapshots NeighborSnapshots;
96 Вызывает EdgeFixup->GetNeighborSnapshots(NeighborSnapshots)
99 Если (NeighborSnapshots.ExistingNeighbors != ENeighborFlags::None)
101   Обновляет PatchedEdges операцией += с EdgeFixup->PatchTextureEdgesForStreamingMips(PendingFirstLODIdx, CurrentFirstLODIdx, DestMipInfos, NeighborSnapshots)
104 Вызывает PROVIDER_DEBUG_LOG(TEXT("---- PollMips Coord (%d,%d) Mips (%d ... %d) -- PATCHED %d edges"), EdgeFixup->GetGroupCoord().X, EdgeFixup->GetGroupCoord().Y, PendingFirstLODIdx, CurrentFirstLODIdx - 1, PatchedEdges)
106 Вызывает AdvanceTo(ETickState::Done, ETickThread::None)
107 Возвращает bSuccess
```

<a id="sym-1454215"></a>

## FLandscapeTextureMipEdgeOverrideProvider::CleanUp

Source/Runtime/Landscape/Private/LandscapeTextureStorageProvider.cpp, строка 110 · function

```
void FLandscapeTextureMipEdgeOverrideProvider::CleanUp(const FTextureUpdateSyncOptions & SyncOptions)
```

Передаёт управление AdvanceTo с аргументами ETickState::Done, ETickThread::None. Сам вызов записан как отдельная инструкция.

AST · строки 110–113

```
112 Вызывает AdvanceTo(ETickState::Done, ETickThread::None)
```

<a id="sym-1454216"></a>

## FLandscapeTextureMipEdgeOverrideProvider::Cancel

Source/Runtime/Landscape/Private/LandscapeTextureStorageProvider.cpp, строка 115 · function

```
void FLandscapeTextureMipEdgeOverrideProvider::Cancel(const FTextureUpdateSyncOptions & SyncOptions)
```

AST · строки 115–117

```
116 Пустое тело функции.
```

<a id="sym-1454217"></a>

## FLandscapeTextureMipEdgeOverrideProvider::GetCancelThread

Source/Runtime/Landscape/Private/LandscapeTextureStorageProvider.cpp, строка 119 · function

```
FTextureMipDataProvider::ETickThread FLandscapeTextureMipEdgeOverrideProvider::GetCancelThread() const
```

AST · строки 119–122

```
121 Возвращает ETickThread::None
```

<a id="sym-1454218"></a>

## ULandscapeTextureMipEdgeOverrideFactory::ULandscapeTextureMipEdgeOverrideFactory

Source/Runtime/Landscape/Private/LandscapeTextureStorageProvider.cpp, строка 124 · function

```
ULandscapeTextureMipEdgeOverrideFactory::ULandscapeTextureMipEdgeOverrideFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 124–127

```
125 Инициализирует — : Super(ObjectInitializer)
126 Пустое тело функции.
```

<a id="sym-1454219"></a>

## ULandscapeTextureMipEdgeOverrideFactory::AddTo

Source/Runtime/Landscape/Private/LandscapeTextureStorageProvider.cpp, строка 129 · function

```
ULandscapeTextureMipEdgeOverrideFactory * ULandscapeTextureMipEdgeOverrideFactory::AddTo(UTexture2D * TargetTexture)
```

AST · строки 129–147

```
131 Вызывает check(TargetTexture)
134 Объявляет — ULandscapeTextureMipEdgeOverrideFactory* Factory = TargetTexture->GetAssetUserData<ULandscapeTextureMipEdgeOverrideFactory>();
135 Если (Factory == nullptr)
138   Записывает в Factory значение NewObject<ULandscapeTextureMipEdgeOverrideFactory>(TargetTexture)
139   Записывает в Factory->Texture значение TargetTexture
140   Вызывает TargetTexture->AddAssetUserData(Factory)
143 Вызывает check(Factory->Texture == TargetTexture)
144 Вызывает check(Factory->GetOuter() == TargetTexture)
146 Возвращает Factory
```

<a id="sym-1454220"></a>

## ULandscapeTextureMipEdgeOverrideFactory::SetupEdgeFixup

Source/Runtime/Landscape/Private/LandscapeTextureStorageProvider.cpp, строка 149 · function

```
void ULandscapeTextureMipEdgeOverrideFactory::SetupEdgeFixup(ULandscapeHeightmapTextureEdgeFixup * InEdgeFixup)
```

Выполняет присваивание this->EdgeFixup из InEdgeFixup. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 149–152

```
151 Записывает в this->EdgeFixup значение InEdgeFixup
```

<a id="sym-1454221"></a>

## ULandscapeTextureMipEdgeOverrideFactory::Serialize

Source/Runtime/Landscape/Private/LandscapeTextureStorageProvider.cpp, строка 154 · function

```
void ULandscapeTextureMipEdgeOverrideFactory::Serialize(FArchive & Ar)
```

AST · строки 154–158

```
156 Вызывает Super::Serialize(Ar)
157 Операция — Ar << Texture
```

<a id="sym-1454222"></a>

## ULandscapeTextureMipEdgeOverrideFactory::AddReferencedObjects

Source/Runtime/Landscape/Private/LandscapeTextureStorageProvider.cpp, строка 160 · function

```
void ULandscapeTextureMipEdgeOverrideFactory::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 160–166

```
162 Вызывает Super::AddReferencedObjects(InThis, Collector)
163 Объявляет — ULandscapeTextureMipEdgeOverrideFactory* const TypedThis = Cast<ULandscapeTextureMipEdgeOverrideFactory>(InThis);
164 Вызывает Collector.AddReferencedObject(TypedThis->Texture)
165 Вызывает Collector.AddReferencedObject(TypedThis->EdgeFixup)
```

<a id="sym-1454223"></a>

## FLandscapeTextureStorageMipProvider::FLandscapeTextureStorageMipProvider

Source/Runtime/Landscape/Private/LandscapeTextureStorageProvider.cpp, строка 168 · function

```
FLandscapeTextureStorageMipProvider::FLandscapeTextureStorageMipProvider(ULandscapeTextureStorageProviderFactory * InFactory)
```

AST · строки 168–173

```
169 Инициализирует — : FTextureMipDataProvider(InFactory->Texture, ETickState::Init, ETickThread::Async)
171 Записывает в this->Factory значение InFactory
172 Записывает в TextureName значение InFactory->Texture->GetFName()
```

<a id="sym-1454224"></a>

## FLandscapeTextureStorageMipProvider::~FLandscapeTextureStorageMipProvider

Source/Runtime/Landscape/Private/LandscapeTextureStorageProvider.cpp, строка 175 · function

```
FLandscapeTextureStorageMipProvider::~FLandscapeTextureStorageMipProvider()
```

AST · строки 175–177

```
176 Пустое тело функции.
```

<a id="sym-1454225"></a>

## ULandscapeTextureStorageProviderFactory::ULandscapeTextureStorageProviderFactory

Source/Runtime/Landscape/Private/LandscapeTextureStorageProvider.cpp, строка 179 · function

```
ULandscapeTextureStorageProviderFactory::ULandscapeTextureStorageProviderFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 179–182

```
180 Инициализирует — : Super(ObjectInitializer)
181 Пустое тело функции.
```

<a id="sym-1454226"></a>

## FLandscapeTexture2DMipMap::Serialize

Source/Runtime/Landscape/Private/LandscapeTextureStorageProvider.cpp, строка 184 · function

```
void FLandscapeTexture2DMipMap::Serialize(FArchive & Ar,UObject * Owner,uint32 SaveOverrideFlags)
```

AST · строки 184–190

```
186 Операция — Ar << SizeX
187 Операция — Ar << SizeY
188 Операция — Ar << bCompressed
189 Вызывает BulkData.SerializeWithFlags(Ar, Owner, SaveOverrideFlags)
```

<a id="sym-1454227"></a>

## SerializeArray

Source/Runtime/Landscape/Private/LandscapeTextureStorageProvider.cpp, строка 193 · function

```
bool SerializeArray(FArchive & Ar,TArray<T> & Array,F && SerializeElementFn)
```

AST · строки 193–220

```
195 Объявляет — int32 Num = Array.Num();
196 Операция — Ar << Num
197 Если (Ar.IsLoading())
199   Если (Num < 0)
201     Возвращает false
203   Иначе
205     Вызывает Array.SetNum(Num)
206     Цикл — for (int32 Index = 0; Index < Num; ++Index)
208       Вызывает SerializeElementFn(Ar, Index, Array[Index])
212 Иначе
214   Цикл — for (int32 Index = 0; Index < Num; ++Index)
216     Вызывает SerializeElementFn(Ar, Index, Array[Index])
219 Возвращает true
```

<a id="sym-1454228"></a>

## ULandscapeTextureStorageProviderFactory::Serialize

Source/Runtime/Landscape/Private/LandscapeTextureStorageProvider.cpp, строка 222 · function

```
void ULandscapeTextureStorageProviderFactory::Serialize(FArchive & Ar)
```

AST · строки 222–266

```
224 Вызывает Super::Serialize(Ar)
231 Объявляет — int32 OptionalMips = Mips.Num() - NumNonOptionalMips;
232 Вызывает check(OptionalMips >= 0)
234 Объявляет — int32 FirstInlineMip = Mips.Num() - NumNonStreamingMips;
235 Вызывает check(FirstInlineMip >= 0)
237 Операция — Ar << NumNonOptionalMips
238 Операция — Ar << NumNonStreamingMips
239 Операция — Ar << LandscapeGridScale
241 Вызывает SerializeArray(Ar, Mips, [this, OptionalMips, FirstInlineMip](FArchive& Ar, int32 Index, FLandscapeTexture2DMipMap& Mip) { // select bulk data flags for optional/streaming/inline mips uint32 BulkDataFlags; if (Index < OptionalMips) { // optional mip BulkDataFlags = BULKDATA_Force_NOT_InlinePayload | BULKDATA_OptionalPayload; } else if (Index < FirstInlineMip) { // streaming mip bool bDuplicateNonOptionalMips = false; // TODO [chris.tchou] : if we add support for optional mips, we might need to calculate this. BulkDataFlags = BULKDATA_Force_NOT_InlinePayload | (bDuplicateNonOptionalMips ? BULKDATA_DuplicateNonOptionalPayload : 0); } else { // non streaming inline mip (can be single use as we only need to upload to GPU once, are never streamed out) BulkDataFlags = BULKDATA_ForceInlinePayload | BULKDATA_SingleUse; } Mip.Serialize(Ar, this, BulkDataFlags); })
265 Операция — Ar << Texture
```

<a id="sym-1454229"></a>

## ULandscapeTextureStorageProviderFactory::Serialize::__anon6bdaa5690102

Source/Runtime/Landscape/Private/LandscapeTextureStorageProvider.cpp, строка 243 · function

```
ULandscapeTextureStorageProviderFactory::Serialize::__anon6bdaa5690102(FArchive& Ar, int32 Index, FLandscapeTexture2DMipMap& Mip)
```

Лямбда AST · строки 243–263

```
242 Захват лямбды — [this, OptionalMips, FirstInlineMip]
245 Объявляет — uint32 BulkDataFlags;
246 Если (Index < OptionalMips)
249   Записывает в BulkDataFlags значение BULKDATA_Force_NOT_InlinePayload | BULKDATA_OptionalPayload
251 Иначе
251   Если (Index < FirstInlineMip)
254     Объявляет — bool bDuplicateNonOptionalMips = false;
255     Записывает в BulkDataFlags значение BULKDATA_Force_NOT_InlinePayload | (bDuplicateNonOptionalMips ? BULKDATA_DuplicateNonOptionalPayload : 0)
257   Иначе
260     Записывает в BulkDataFlags значение BULKDATA_ForceInlinePayload | BULKDATA_SingleUse
262 Вызывает Mip.Serialize(Ar, this, BulkDataFlags)
```

<a id="sym-1454230"></a>

## ULandscapeTextureStorageProviderFactory::AddReferencedObjects

Source/Runtime/Landscape/Private/LandscapeTextureStorageProvider.cpp, строка 268 · function

```
void ULandscapeTextureStorageProviderFactory::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 268–274

```
270 Вызывает Super::AddReferencedObjects(InThis, Collector)
271 Объявляет — ULandscapeTextureStorageProviderFactory* const TypedThis = Cast<ULandscapeTextureStorageProviderFactory>(InThis);
272 Вызывает Collector.AddReferencedObject(TypedThis->Texture)
273 Вызывает Collector.AddReferencedObject(TypedThis->EdgeFixup)
```

<a id="sym-1454231"></a>

## ULandscapeTextureStorageProviderFactory::GetResourcePostInitState

Source/Runtime/Landscape/Private/LandscapeTextureStorageProvider.cpp, строка 276 · function

```
FStreamableRenderResourceState ULandscapeTextureStorageProviderFactory::GetResourcePostInitState(const UTexture * Owner,bool bAllowStreaming)
```

AST · строки 276–360

```
281 Объявляет — const int32 PlatformNumMipsInTail = 1;
283 Объявляет — const int32 TotalMips = Mips.Num();
284 Объявляет — const int32 ExpectedAssetLODBias = FMath::Clamp<int32>(Owner->GetCachedLODBias() - Owner->NumCinematicMipLevels, 0, TotalMips - 1);
285 Объявляет — const int32 MaxRuntimeMipCount = FMath::Min<int32>(GMaxTextureMipCount, FStreamableRenderResourceState::MAX_LOD_COUNT);
287 Объявляет — const int32 NumMips = FMath::Min<int32>(TotalMips - ExpectedAssetLODBias, MaxRuntimeMipCount);
289 Объявляет — bool bTextureIsStreamable = true;
292 Объявляет — const int32 BiasedNumNonOptionalMips = FMath::Min<int32>(NumMips, NumNonOptionalMips);
293 Объявляет — const int32 NumOfNonStreamingMips = FMath::Min<int32>(NumMips, NumNonStreamingMips);
296 Вызывает check(BiasedNumNonOptionalMips >= NumOfNonStreamingMips)
298 Если (NumOfNonStreamingMips == NumMips)
300   Записывает в bTextureIsStreamable значение false
303 Объявляет — const int32 AssetMipIdxForResourceFirstMip = FMath::Max<int32>(0, TotalMips - NumMips);
305 Объявляет — const bool bMakeStreamable = bAllowStreaming;
306 Объявляет — int32 NumRequestedMips = 0;
307 Если (!bTextureIsStreamable)
312   Записывает в NumRequestedMips значение NumMips
314 Иначе
314   Если (bMakeStreamable && IStreamingManager::Get().IsRenderAssetStreamingEnabled(EStreamableRenderAssetType::Texture))
316     Записывает в NumRequestedMips значение NumOfNonStreamingMips
318   Иначе
326     Объявляет — const int32 ResourceLODBias = FMath::Max<int32>(0, Owner->GetCachedLODBias() - AssetMipIdxForResourceFirstMip);
329     Объявляет — const int32 NumMipsInTail = FMath::Clamp<int32>(PlatformNumMipsInTail, 1, NumMips);
332     Записывает в NumRequestedMips значение FMath::Max<int32>(NumMips - ResourceLODBias, NumMipsInTail)
335     Если (NumRequestedMips > BiasedNumNonOptionalMips && !DoesMipDataExist(AssetMipIdxForResourceFirstMip))
337       Записывает в NumRequestedMips значение BiasedNumNonOptionalMips
341     Записывает в NumRequestedMips значение FMath::Max(NumRequestedMips, NumOfNonStreamingMips)
344 Объявляет — const int32 MinRequestMipCount = 0;
345 Если (NumRequestedMips < MinRequestMipCount && MinRequestMipCount < NumMips)
347   Записывает в NumRequestedMips значение MinRequestMipCount
350 Объявляет — FStreamableRenderResourceState PostInitState;
351 Записывает в PostInitState.bSupportsStreaming значение bMakeStreamable
352 Записывает в PostInitState.NumNonStreamingLODs значение IntCastChecked<uint8>(NumOfNonStreamingMips)
353 Записывает в PostInitState.NumNonOptionalLODs значение IntCastChecked<uint8>(BiasedNumNonOptionalMips)
354 Записывает в PostInitState.MaxNumLODs значение IntCastChecked<uint8>(NumMips)
355 Записывает в PostInitState.AssetLODBias значение IntCastChecked<uint8>(AssetMipIdxForResourceFirstMip)
356 Записывает в PostInitState.NumResidentLODs значение IntCastChecked<uint8>(NumRequestedMips)
357 Записывает в PostInitState.NumRequestedLODs значение IntCastChecked<uint8>(NumRequestedMips)
359 Возвращает PostInitState
```

<a id="sym-1454232"></a>

## ULandscapeTextureStorageProviderFactory::GetInitialMipData

Source/Runtime/Landscape/Private/LandscapeTextureStorageProvider.cpp, строка 362 · function

```
bool ULandscapeTextureStorageProviderFactory::GetInitialMipData(int32 FirstMipToLoad,TArrayView<void * > OutMipData,TArrayView<int64> OutMipSize,FStringView DebugContext)
```

AST с фрагментами · строки 362–457

```
364 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULandscapeTextureStorageProviderFactory::GetInitialMipData)
365 Вызывает check(FirstMipToLoad >= 0)
366 Объявляет — int32 NumberOfMipsToLoad = OutMipData.Num();
367 Вызывает check(NumberOfMipsToLoad > 0)
368 Вызывает check(OutMipData.GetData())
370 Объявляет — const int32 LoadableMips = Mips.Num();
371 Вызывает check(NumberOfMipsToLoad == LoadableMips - FirstMipToLoad)
373 Объявляет — const int32 MipLoadEnd = FirstMipToLoad + NumberOfMipsToLoad;
374 Вызывает check(MipLoadEnd <= LoadableMips)
376 Вызывает check(OutMipSize.Num() == NumberOfMipsToLoad || OutMipSize.Num() == 0)
378 Объявляет — int32 NumMipsCached = 0;
381 Цикл — for (int32 MipIndex = 0; MipIndex < FirstMipToLoad && MipIndex < LoadableMips; ++MipIndex)
383   Объявляет — FLandscapeTexture2DMipMap& Mip = Mips[MipIndex];
384   Если (Mip.BulkData.IsBulkDataLoaded())
387     Вызывает Mip.BulkData.Lock(LOCK_READ_ONLY)
388     Вызывает Mip.BulkData.Unlock()
393 Цикл — for (int32 MipIndex = FirstMipToLoad; MipIndex < MipLoadEnd; ++MipIndex)
395   Объявляет — FLandscapeTexture2DMipMap& Mip = Mips[MipIndex];
396   Объявляет — const int64 DestBytes = Mip.SizeX * Mip.SizeY * 4;
397   Объявляет — const int64 BulkDataSize = Mip.BulkData.GetBulkDataSize();
398   Если (BulkDataSize > 0)
400     Объявляет — void* SourceData = nullptr;
401     Объявляет — const bool bDiscardInternalCopy = true;
402     Вызывает Mip.BulkData.GetCopy(&SourceData, bDiscardInternalCopy)
403     Вызывает check(SourceData)
405     Если (Mip.bCompressed)
408       Объявляет — uint8* DestData = static_cast<uint8*>(FMemory::Malloc(DestBytes));
409       Вызывает DecompressMip((uint8*)SourceData, BulkDataSize, DestData, DestBytes, MipIndex)
410       Записывает в OutMipData[MipIndex - FirstMipToLoad] значение DestData
411       Вызывает FMemory::Free(SourceData)
413     Иначе
416       Вызывает check(BulkDataSize == DestBytes)
417       Записывает в OutMipData[MipIndex - FirstMipToLoad] значение SourceData
420     Если (OutMipSize.Num() > 0)
422       Записывает в OutMipSize[MipIndex - FirstMipToLoad] значение DestBytes
424     Операция — NumMipsCached++
428 Если (NumMipsCached != (LoadableMips - FirstMipToLoad))
430   Вызывает UE_LOGF(LogLandscape, Warning, "ULandscapeTextureStorageProviderFactory::TryLoadMips failed for %.*ls, NumMipsCached: %d, LoadableMips: %d, FirstMipToLoad: %d", DebugContext.Len(), DebugContext.GetData(), NumMipsCached, LoadableMips, FirstMipToLoad)
437   Цикл — for (int32 MipIndex = FirstMipToLoad; MipIndex < LoadableMips; ++MipIndex)
439     Объявляет — FLandscapeTexture2DMipMap& Mip = Mips[MipIndex];
440     Вызывает UE_LOG(LogLandscape, Verbose, TEXT("  Mip %d, BulkDataSize: %" INT64_FMT), MipIndex, Mip.BulkData.GetBulkDataSize())
444     Если (OutMipData[MipIndex - FirstMipToLoad])
446       Вызывает FMemory::Free(OutMipData[MipIndex - FirstMipToLoad])
447       Записывает в OutMipData[MipIndex - FirstMipToLoad] значение nullptr
449     Если (OutMipSize.Num() > 0)
451       Записывает в OutMipSize[MipIndex - FirstMipToLoad] значение 0
454   Возвращает false
456 Возвращает true
```

<a id="sym-1454233"></a>

## ULandscapeTextureStorageProviderFactory::ApplyTo

Source/Runtime/Landscape/Private/LandscapeTextureStorageProvider.cpp, строка 461 · function

```
ULandscapeTextureStorageProviderFactory * ULandscapeTextureStorageProviderFactory::ApplyTo(UTexture2D * InTargetTexture,const FVector & InLandsapeGridScale,int32 InHeightmapCompressionMipThreshold,int32 InNumSubsections,int32 InSubsectionSizeQuads)
```

AST с фрагментами · строки 461–481

```
463 Вызывает check(InTargetTexture)
464 Вызывает check(InTargetTexture->Source.IsValid())
466 Вызывает check(InTargetTexture->Source.GetFormat() == TSF_BGRA8)
469 Объявляет — ULandscapeTextureStorageProviderFactory* Factory= InTargetTexture->GetAssetUserData<ULandscapeTextureStorageProviderFactory>();
470 Если (Factory == nullptr)
473   Записывает в Factory значение NewObject<ULandscapeTextureStorageProviderFactory>(InTargetTexture)
474   Записывает в Factory->Texture значение InTargetTexture
475   Вызывает InTargetTexture->AddAssetUserData(Factory)
478 Вызывает Factory->UpdateCompressedDataFromSource(InTargetTexture, InLandsapeGridScale, InHeightmapCompressionMipThreshold, InNumSubsections, InSubsectionSizeQuads)
480 Возвращает Factory
```

<a id="sym-1454234"></a>

## ULandscapeTextureStorageProviderFactory::UpdateCompressedDataFromSource

Source/Runtime/Landscape/Private/LandscapeTextureStorageProvider.cpp, строка 483 · function

```
void ULandscapeTextureStorageProviderFactory::UpdateCompressedDataFromSource(UTexture2D * InTargetTexture,const FVector & InLandsapeGridScale,int32 InHeightmapCompressionMipThreshold,int32 InNumSubsections,int32 InSubsectionSizeQuads)
```

AST · строки 483–556

```
485 Вызывает check(this->Texture == InTargetTexture)
487 Объявляет — int32 Width = InTargetTexture->Source.GetSizeX();
488 Объявляет — int32 Height = InTargetTexture->Source.GetSizeY();
489 Объявляет — int32 MipCount = InTargetTexture->Source.GetNumMips();
492 Записывает в this->LandscapeGridScale значение InLandsapeGridScale
495 Объявляет — const int32 ComponentWidth = InNumSubsections * (InSubsectionSizeQuads + 1);
496 Вызывает check(ComponentWidth > 0)
497 Объявляет — const int32 NumComponentsX = Width / ComponentWidth;
498 Объявляет — const int32 NumComponentsY = Height / ComponentWidth;
501 Объявляет — const bool bHasDuplicateData = NumComponentsX > 1 || NumComponentsY > 1 || InNumSubsections > 1;
502 Записывает в this->BoundaryOffset значение InSubsectionSizeQuads + 1
503 Записывает в this->BoundaryCountX значение bHasDuplicateData ? (NumComponentsX * InNumSubsections - 1) : 0
504 Записывает в this->BoundaryCountY значение bHasDuplicateData ? (NumComponentsY * InNumSubsections - 1) : 0
510 Объявляет — int32 NumberOfNonStreamingMips = 1;
515 Объявляет — int32 NumMipsInTail = 0;
517 Записывает в NumberOfNonStreamingMips значение FMath::Max(NumberOfNonStreamingMips, NumMipsInTail)
518 Записывает в NumberOfNonStreamingMips значение FMath::Max(NumberOfNonStreamingMips, UTexture2D::GetStaticMinTextureResidentMipCount())
519 Записывает в NumberOfNonStreamingMips значение FMath::Min(NumberOfNonStreamingMips, MipCount)
520 Записывает в this->NumNonStreamingMips значение NumberOfNonStreamingMips
526 Записывает в this->NumNonOptionalMips значение MipCount
529 Вызывает this->Mips.Empty()
530 Объявляет — int32 MipWidth = Width;
531 Объявляет — int32 MipHeight = Height;
532 Цикл — for (int32 MipIndex = 0; MipIndex < MipCount; MipIndex++)
534   Объявляет — FLandscapeTexture2DMipMap* Mip = new(this->Mips) FLandscapeTexture2DMipMap();
535   Записывает в Mip->SizeX значение MipWidth
536   Записывает в Mip->SizeY значение MipHeight
538   Объявляет — TArray64<uint8> MipData;
539   Вызывает InTargetTexture->Source.GetMipData(MipData, MipIndex)
542   Если ((MipWidth < InHeightmapCompressionMipThreshold) || (MipHeight < InHeightmapCompressionMipThreshold))
544     Записывает в Mip->bCompressed значение false
545     Вызывает CopyMipToBulkData(MipIndex, MipWidth, MipHeight, MipData.GetData(), MipData.Num(), Mip->BulkData)
547   Иначе
549     Записывает в Mip->bCompressed значение true
550     Вызывает CompressMipToBulkData(MipIndex, MipWidth, MipHeight, MipData.GetData(), MipData.Num(), Mip->BulkData, BoundaryOffset >> MipIndex, BoundaryCountX, BoundaryCountY)
553   Записывает в MipWidth значение FMath::Max(MipWidth / 2, 1)
554   Записывает в MipHeight значение FMath::Max(MipHeight / 2, 1)
```

<a id="sym-1454235"></a>

## ULandscapeTextureStorageProviderFactory::SetupEdgeFixup

Source/Runtime/Landscape/Private/LandscapeTextureStorageProvider.cpp, строка 560 · function

```
void ULandscapeTextureStorageProviderFactory::SetupEdgeFixup(ULandscapeHeightmapTextureEdgeFixup * InEdgeFixup)
```

Выполняет присваивание this->EdgeFixup из InEdgeFixup. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 560–563

```
562 Записывает в this->EdgeFixup значение InEdgeFixup
```

<a id="sym-1454236"></a>

## FLandscapeTextureStorageMipProvider::CreateAsyncFileCallback

Source/Runtime/Landscape/Private/LandscapeTextureStorageProvider.cpp, строка 566 · function

```
void FLandscapeTextureStorageMipProvider::CreateAsyncFileCallback(const FTextureUpdateSyncOptions & SyncOptions)
```

AST · строки 566–587

```
568 Объявляет — FThreadSafeCounter* Counter = SyncOptions.Counter;
569 Объявляет — FTextureUpdateSyncOptions::FCallback RescheduleCallback = SyncOptions.RescheduleCallback;
570 Вызывает check(Counter && RescheduleCallback)
572 Записывает в AsyncFileCallBack значение [this, Counter, RescheduleCallback](bool bWasCancelled, IBulkDataIORequest* Req) { // At this point task synchronization would hold the number of pending requests. Counter->Decrement(); if (bWasCancelled) { bIORequestCancelled = true; } if (Counter->GetValue() == 0) { RescheduleCallback(); } }
```

<a id="sym-1454237"></a>

## FLandscapeTextureStorageMipProvider::CreateAsyncFileCallback::__anon6bdaa5690202

Source/Runtime/Landscape/Private/LandscapeTextureStorageProvider.cpp, строка 573 · function

```
FLandscapeTextureStorageMipProvider::CreateAsyncFileCallback::__anon6bdaa5690202(bool bWasCancelled, IBulkDataIORequest* Req)
```

Лямбда AST · строки 573–586

```
572 Захват лямбды — [this, Counter, RescheduleCallback]
575 Вызывает Counter->Decrement()
577 Если (bWasCancelled)
579   Записывает в bIORequestCancelled значение true
582 Если (Counter->GetValue() == 0)
584   Вызывает RescheduleCallback()
```

<a id="sym-1454238"></a>

## FLandscapeTextureStorageMipProvider::ClearIORequests

Source/Runtime/Landscape/Private/LandscapeTextureStorageProvider.cpp, строка 589 · function

```
void FLandscapeTextureStorageMipProvider::ClearIORequests()
```

AST · строки 589–601

```
591 Перебор — for (FIORequest& IORequest : IORequests)
594   Если (IORequest.BulkDataIORequest && !IORequest.BulkDataIORequest->PollCompletion())
596     Вызывает IORequest.BulkDataIORequest->Cancel()
597     Вызывает IORequest.BulkDataIORequest->WaitCompletion()
600 Вызывает IORequests.Empty()
```

<a id="sym-1454239"></a>

## FLandscapeTextureStorageMipProvider::Init

Source/Runtime/Landscape/Private/LandscapeTextureStorageProvider.cpp, строка 603 · function

```
void FLandscapeTextureStorageMipProvider::Init(const FTextureUpdateContext & Context,const FTextureUpdateSyncOptions & SyncOptions)
```

AST · строки 603–641

```
605 Вызывает IORequests.AddDefaulted(CurrentFirstLODIdx)
608 Если (ResourceState.NumNonOptionalLODs < ResourceState.MaxNumLODs && PendingFirstLODIdx < ResourceState.LODCountToFirstLODIdx(ResourceState.NumNonOptionalLODs))
612   Цикл — for (int32 MipIdx = 0; MipIdx < PendingFirstLODIdx; ++MipIdx)
614     Объявляет — const FLandscapeTexture2DMipMap* SourceMip = Factory->GetMip(MipIdx);
616     Записывает в IORequests[MipIdx].FilenameHash значение SourceMip->BulkData.GetIoFilenameHash()
621 Цикл — for (int32 MipIdx = PendingFirstLODIdx; MipIdx < CurrentFirstLODIdx; ++MipIdx)
623   Объявляет — const FLandscapeTexture2DMipMap* SourceMip = Factory->GetMip(MipIdx);
624   Если (SourceMip->BulkData.IsStoredCompressedOnDisk())
627     Переходит к следующей итерации — continue;
629   Иначе
629     Если (SourceMip->BulkData.GetBulkDataSize() <= 0)
632       Переходит к следующей итерации — continue;
634     Иначе
636       Записывает в IORequests[MipIdx].FilenameHash значение SourceMip->BulkData.GetIoFilenameHash()
640 Вызывает AdvanceTo(ETickState::GetMips, ETickThread::Async)
```

<a id="sym-1454240"></a>

## FLandscapeTextureStorageMipProvider::GetMips

Source/Runtime/Landscape/Private/LandscapeTextureStorageProvider.cpp, строка 643 · function

```
int32 FLandscapeTextureStorageMipProvider::GetMips(const FTextureUpdateContext & Context,int32 StartingMipIndex,const FTextureMipInfoArray & MipInfos,const FTextureUpdateSyncOptions & SyncOptions)
```

AST с фрагментами · строки 643–722

```
645 Вызывает CreateAsyncFileCallback(SyncOptions)
646 Вызывает check(SyncOptions.Counter != nullptr)
648 Записывает в DestMipInfos значение MipInfos
650 Записывает в FirstRequestedMipIndex значение StartingMipIndex
651 Цикл с условием — while (StartingMipIndex < CurrentFirstLODIdx && MipInfos.IsValidIndex(StartingMipIndex))
653   Объявляет — const FTextureMipInfo& DestMip = MipInfos[StartingMipIndex];
654   Объявляет — const FLandscapeTexture2DMipMap* SourceMip = Factory->GetMip(StartingMipIndex);
655   Если (SourceMip == nullptr || !DestMip.DestData)
657     Выходит из ближайшего цикла или switch — break;
661   Если (IORequests[StartingMipIndex].FilenameHash == INVALID_IO_FILENAME_HASH)
663     Выходит из ближайшего цикла или switch — break;
670   Вызывает SyncOptions.Counter->Increment()
672   Объявляет — int64 StreamDataSize = SourceMip->BulkData.GetBulkDataSize();
674   Если (SourceMip->bCompressed)
677     Объявляет — uint8* StreamData = static_cast<uint8*>(FMemory::Malloc(StreamDataSize));
679     Вызывает TRACE_IOSTORE_METADATA_SCOPE_TAG("Landscape")
680     Вызывает IORequests[StartingMipIndex].BulkDataIORequest.Reset( SourceMip->BulkData.CreateStreamingRequest( 0, StreamDataSize, (EAsyncIOPriorityAndFlags)FMath::Clamp<int32>(AIOP_Low + (bPrioritizedIORequest ? 1 : 0), AIOP_Low, AIOP_High) | AIOP_FLAG_DONTCACHE, &AsyncFileCallBack, StreamData) )
689   Иначе
692     Если ((DestMip.DataSize != 0) && (DestMip.DataSize != StreamDataSize))
695       Вызывает UE_LOG(LogLandscape, Error, TEXT("Unexpected data size for landscape mip %d : expected %" UINT64_FMT " bytes (%d x %d), has %" INT64_FMT " bytes (%d x %d compressed: %d)"), StartingMipIndex, DestMip.DataSize, DestMip.SizeX, DestMip.SizeY, StreamDataSize, SourceMip->SizeX, SourceMip->SizeY, SourceMip->bCompressed )
701       Вызывает check(StreamDataSize == DestMip.DataSize)
703     Вызывает TRACE_IOSTORE_METADATA_SCOPE_TAG("Landscape")
704     Вызывает IORequests[StartingMipIndex].BulkDataIORequest.Reset( SourceMip->BulkData.CreateStreamingRequest( 0, StreamDataSize, (EAsyncIOPriorityAndFlags)FMath::Clamp<int32>(AIOP_Low + (bPrioritizedIORequest ? 1 : 0), AIOP_Low, AIOP_High) | AIOP_FLAG_DONTCACHE, &AsyncFileCallBack, (uint8*) DestMip.DestData) // when not compressed, we can stream directly into the dest mip memory )
715   Записывает в IORequests[StartingMipIndex].DestMipData значение static_cast<uint8*>(DestMip.DestData)
717   Операция — StartingMipIndex++
720 Вызывает AdvanceTo(ETickState::PollMips, ETickThread::Async)
721 Возвращает StartingMipIndex
```

<a id="sym-1454241"></a>

## FLandscapeTextureStorageMipProvider::PollMips

Source/Runtime/Landscape/Private/LandscapeTextureStorageProvider.cpp, строка 724 · function

```
bool FLandscapeTextureStorageMipProvider::PollMips(const FTextureUpdateSyncOptions & SyncOptions)
```

AST · строки 724–795

```
726 Объявляет — using namespace UE::Landscape;
731 Если (bIORequestCancelled && !bIORequestAborted)
733   Объявляет — IRenderAssetStreamingManager& StreamingManager = IStreamingManager::Get().GetRenderAssetStreamingManager();
734   Перебор — for (FIORequest& IORequest : IORequests)
736     Вызывает StreamingManager.MarkMountedStateDirty(IORequest.FilenameHash)
738   Вызывает UE_LOGF(LogLandscape, Warning, "[%ls] FLandscapeTextureStorageMipProvider Texture stream in request failed due to IO error (Mip %d-%d).", *TextureName.ToString(), ResourceState.AssetLODBias + PendingFirstLODIdx, ResourceState.AssetLODBias + CurrentFirstLODIdx - 1)
741 Если (!bIORequestCancelled && !bIORequestAborted)
744   Цикл — for (int MipIndex = FirstRequestedMipIndex; MipIndex < CurrentFirstLODIdx; MipIndex++)
746     Объявляет — const FLandscapeTexture2DMipMap* SourceMip = Factory->GetMip(MipIndex);
748     Если (SourceMip->bCompressed)
750       Объявляет — uint8* SourceData = IORequests[MipIndex].BulkDataIORequest->GetReadResults();
751       Объявляет — int64 DestDataBytes = SourceMip->SizeX * SourceMip->SizeY * 4;
752       Объявляет — uint8* DestData = IORequests[MipIndex].DestMipData;
753       Вызывает Factory->DecompressMip(SourceData, SourceMip->BulkData.GetBulkDataSize(), DestData, DestDataBytes, MipIndex)
754       Вызывает FMemory::Free(SourceData)
756     Иначе
759       Объявляет — uint8* SourceData = IORequests[MipIndex].BulkDataIORequest->GetReadResults();
760       Вызывает check(IORequests[MipIndex].DestMipData == SourceData)
764   Если (ShouldPatchStreamingMipEdges())
767     Объявляет — ULandscapeHeightmapTextureEdgeFixup* EdgeFixup = Factory->EdgeFixup;
768     Если ((EdgeFixup != nullptr) && EdgeFixup->IsActive())
770       Объявляет — int32 PatchedEdges = 0;
773       Объявляет — FReadScopeLock ScopeReadLock(EdgeFixup->ActiveGroup->RWLock);
776       Объявляет — FNeighborSnapshots NeighborSnapshots;
777       Вызывает EdgeFixup->GetNeighborSnapshots(NeighborSnapshots)
780       Если (NeighborSnapshots.ExistingNeighbors != ENeighborFlags::None)
782         Обновляет PatchedEdges операцией += с EdgeFixup->PatchTextureEdgesForStreamingMips(PendingFirstLODIdx, CurrentFirstLODIdx, DestMipInfos, NeighborSnapshots)
785       Вызывает PROVIDER_DEBUG_LOG(TEXT("---- PollMips Coord (%d,%d) Mips (%d ... %d) -- PATCHED COMPRESSED %d edges"), EdgeFixup->GetGroupCoord().X, EdgeFixup->GetGroupCoord().Y, PendingFirstLODIdx, CurrentFirstLODIdx - 1, PatchedEdges)
790 Вызывает ClearIORequests()
792 Вызывает AdvanceTo(ETickState::Done, ETickThread::None)
794 Возвращает !bIORequestCancelled
```

<a id="sym-1454242"></a>

## FLandscapeTextureStorageMipProvider::AbortPollMips

Source/Runtime/Landscape/Private/LandscapeTextureStorageProvider.cpp, строка 797 · function

```
void FLandscapeTextureStorageMipProvider::AbortPollMips()
```

AST · строки 797–809

```
800 Перебор — for (FIORequest& IORequest : IORequests)
802   Если (IORequest.BulkDataIORequest)
805     Вызывает IORequest.BulkDataIORequest->Cancel()
806     Записывает в bIORequestAborted значение true
```

<a id="sym-1454243"></a>

## FLandscapeTextureStorageMipProvider::CleanUp

Source/Runtime/Landscape/Private/LandscapeTextureStorageProvider.cpp, строка 811 · function

```
void FLandscapeTextureStorageMipProvider::CleanUp(const FTextureUpdateSyncOptions & SyncOptions)
```

Передаёт управление AdvanceTo с аргументами ETickState::Done, ETickThread::None. Сам вызов записан как отдельная инструкция.

AST · строки 811–814

```
813 Вызывает AdvanceTo(ETickState::Done, ETickThread::None)
```

<a id="sym-1454244"></a>

## FLandscapeTextureStorageMipProvider::Cancel

Source/Runtime/Landscape/Private/LandscapeTextureStorageProvider.cpp, строка 816 · function

```
void FLandscapeTextureStorageMipProvider::Cancel(const FTextureUpdateSyncOptions & SyncOptions)
```

Передаёт управление ClearIORequests без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 816–819

```
818 Вызывает ClearIORequests()
```

<a id="sym-1454245"></a>

## FLandscapeTextureStorageMipProvider::GetCancelThread

Source/Runtime/Landscape/Private/LandscapeTextureStorageProvider.cpp, строка 821 · function

```
FTextureMipDataProvider::ETickThread FLandscapeTextureStorageMipProvider::GetCancelThread() const
```

AST · строки 821–824

```
823 Возвращает IORequests.Num() ? FTextureMipDataProvider::ETickThread::Async : FTextureMipDataProvider::ETickThread::None
```

<a id="sym-1454246"></a>

## ULandscapeTextureStorageProviderFactory::CopyMipToBulkData

Source/Runtime/Landscape/Private/LandscapeTextureStorageProvider.cpp, строка 826 · function

```
void ULandscapeTextureStorageProviderFactory::CopyMipToBulkData(int32 MipIndex,int32 MipSizeX,int32 MipSizeY,uint8 * SourceData,int32 SourceDataBytes,FByteBulkData & DestBulkData)
```

AST · строки 826–840

```
828 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULandscapeTextureStorageProviderFactory::CopyMipToBulkData)
829 Вызывает DestBulkData.Lock(LOCK_READ_WRITE)
831 Объявляет — int32 TotalPixels = MipSizeX * MipSizeY;
832 Вызывает checkf(SourceDataBytes == TotalPixels * 4, TEXT("SourceDataBytes: %d TotalPixels: %d MipIndex: %d MipSizeX: %d MipSizeY: %d"), SourceDataBytes, TotalPixels, MipIndex, MipSizeX, MipSizeY)
834 Объявляет — int32 DestBytes = SourceDataBytes;
835 Объявляет — uint8* DestData = DestBulkData.Realloc(DestBytes);
837 Вызывает memcpy(DestData, SourceData, DestBytes)
839 Вызывает DestBulkData.Unlock()
```

<a id="sym-1454247"></a>

## ULandscapeTextureStorageProviderFactory::CompressMipToBulkData

Source/Runtime/Landscape/Private/LandscapeTextureStorageProvider.cpp, строка 842 · function

```
void ULandscapeTextureStorageProviderFactory::CompressMipToBulkData(int32 MipIndex,int32 MipSizeX,int32 MipSizeY,uint8 * SourceData,int32 SourceDataBytes,FByteBulkData & DestBulkData,int32 InMipBoundaryOffset,int32 InBoundaryCountX,int32 InBoundaryCountY)
```

AST · строки 842–956

```
844 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULandscapeTextureStorageProviderFactory::CompressMipToBulkData)
846 Вызывает DestBulkData.Lock(LOCK_READ_WRITE)
848 Объявляет — int32 DestPixels = MipSizeX * MipSizeY;
849 Вызывает check(SourceDataBytes == DestPixels * 4)
850 Вызывает check(DestPixels >= 16)
852 Объявляет — const int32 NumSourcePixels = SourceDataBytes / 4;
855 Вызывает check(InBoundaryCountX >= 0 && InBoundaryCountY >= 0)
857 Объявляет — const bool bHasDuplicateData = (InBoundaryCountX > 0 || InBoundaryCountY > 0) && InMipBoundaryOffset > 1;
858 Объявляет — const int32 MipBoundaryCountX = bHasDuplicateData ? InBoundaryCountX : 0;
859 Объявляет — const int32 MipBoundaryCountY = bHasDuplicateData ? InBoundaryCountY : 0;
862 Объявляет — const int32 DestWidth = MipSizeX - MipBoundaryCountX;
863 Объявляет — const int32 DestHeight = MipSizeY - MipBoundaryCountY;
864 Вызывает check(DestWidth >= 0 && DestHeight >= 0)
865 Объявляет — const int32 NumDestPixels = DestWidth * DestHeight;
870 Объявляет — int32 DestBytes = (NumDestPixels + (MipSizeX + MipSizeY) * 2 - 4) * 2;
871 Объявляет — uint8* DestData = DestBulkData.Realloc(DestBytes);
874 Объявляет — uint16 LastHeight = 32768;
875 Объявляет — int32 DuplicateRowsSkipped = 0;
877 Цикл — for (int32 Y = 0; Y < MipSizeY; Y++)
879   Объявляет — int32 SrcLineOffsetInPixels = Y * MipSizeX;
880   Объявляет — int32 DestLineOffsetInPixels = (Y - DuplicateRowsSkipped) * DestWidth;
881   Объявляет — FColor* Src = (FColor*)&SourceData[SrcLineOffsetInPixels * 4] ;
882   Объявляет — uint8* Dst = &DestData[DestLineOffsetInPixels * 2];
885   Если (bHasDuplicateData && UE::Landscape::Private::IsDuplicateCoord(Y, InMipBoundaryOffset))
887     Операция — DuplicateRowsSkipped++
888     Переходит к следующей итерации — continue;
891   Цикл — for (int32 X = 0; X < MipSizeX; X++)
894     Если (bHasDuplicateData && UE::Landscape::Private::IsDuplicateCoord(X, InMipBoundaryOffset))
896       Обновляет Src операцией += с 1
897       Переходит к следующей итерации — continue;
901     Объявляет — uint16 Height = Src->R * 256 + Src->G;
902     Объявляет — uint16 DeltaHeight = Height - LastHeight;
903     Записывает в LastHeight значение Height
906     Записывает в Dst[0] значение DeltaHeight >> 8
907     Записывает в Dst[1] значение DeltaHeight & 0xff
908     Обновляет Dst операцией += с 2
909     Обновляет Src операцией += с 1
914 Объявляет — int32 DestOffset = NumDestPixels * 2;
918 Объявляет — uint8 LastNormalX = 128;
919 Объявляет — uint8 LastNormalY = 128;
921 Объявляет — auto EncodeNormal = [&LastNormalX, &LastNormalY, SourceData, DestData, MipSizeX, &DestOffset](int32 X, int32 Y) { int32 SourceOffset = (Y * MipSizeX + X) * 4; uint8 NormalX = SourceData[SourceOffset + 0]; uint8 NormalY = SourceData[SourceOffset + 3]; DestData[DestOffset + 0] = NormalX - LastNormalX; DestData[DestOffset + 1] = NormalY - LastNormalY; LastNormalX = NormalX; LastNormalY = NormalY; DestOffset += 2; };
933 Цикл — for (int32 X = 0; X < MipSizeX; X++) // [0 ... MipSizeX-1], 0
935   Вызывает EncodeNormal(X, 0)
938 Цикл — for (int32 Y = 1; Y < MipSizeY; Y++) // MipSizeX-1, [1 ... MipSizeY-1]
940   Вызывает EncodeNormal(MipSizeX - 1, Y)
943 Цикл — for (int32 X = MipSizeX-2; X >= 0; X--) // [MipSizeX-2 ... 0], MipSizeY-1
945   Вызывает EncodeNormal(X, MipSizeY - 1)
948 Цикл — for (int32 Y = MipSizeY-2; Y >= 1; Y--) // 0, [MipSizeY-2 ... 1]
950   Вызывает EncodeNormal(0, Y)
953 Вызывает check(DestOffset == DestBytes)
955 Вызывает DestBulkData.Unlock()
```

<a id="sym-1454248"></a>

## ULandscapeTextureStorageProviderFactory::CompressMipToBulkData::__anon6bdaa5690302

Source/Runtime/Landscape/Private/LandscapeTextureStorageProvider.cpp, строка 922 · function

```
ULandscapeTextureStorageProviderFactory::CompressMipToBulkData::__anon6bdaa5690302(int32 X, int32 Y)
```

Лямбда AST · строки 922–931

```
921 Захват лямбды — [&LastNormalX, &LastNormalY, SourceData, DestData, MipSizeX, &DestOffset]
923 Объявляет — int32 SourceOffset = (Y * MipSizeX + X) * 4;
924 Объявляет — uint8 NormalX = SourceData[SourceOffset + 0];
925 Объявляет — uint8 NormalY = SourceData[SourceOffset + 3];
926 Записывает в DestData[DestOffset + 0] значение NormalX - LastNormalX
927 Записывает в DestData[DestOffset + 1] значение NormalY - LastNormalY
928 Записывает в LastNormalX значение NormalX
929 Записывает в LastNormalY значение NormalY
930 Обновляет DestOffset операцией += с 2
```

<a id="sym-1454249"></a>

## ComputeTriangleNormal

Source/Runtime/Landscape/Private/LandscapeTextureStorageProvider.cpp, строка 959 · function

```
FVector ComputeTriangleNormal(const FVector & InPoint0,const FVector & InPoint1,const FVector & InPoint2)
```

AST · строки 959–964

```
961 Объявляет — FVector Normal = (InPoint0 - InPoint1).Cross(InPoint1 - InPoint2);
962 Вызывает Normal.Normalize()
963 Возвращает Normal
```

<a id="sym-1454250"></a>

## ComputeGridNormalFromDeltaHeights

Source/Runtime/Landscape/Private/LandscapeTextureStorageProvider.cpp, строка 969 · function

```
FVector3f ComputeGridNormalFromDeltaHeights(float DHDX,float DHDY,int32 MipScale,const FVector & LandscapeGridScale)
```

AST · строки 969–984

```
973 Объявляет — FVector3f DX(MipScale * LandscapeGridScale.X, 0.0, DHDX * (float)LandscapeGridScale.Z);
974 Объявляет — FVector3f DY(0.0, MipScale * LandscapeGridScale.Y, DHDY * (float)LandscapeGridScale.Z);
976 Объявляет — FVector3f Normal;
978 Обновляет Normal.X операцией = /*DX.Y * DY.Z*/ с - DX.Z * DY.Y
979 Обновляет Normal.Y операцией = /*DX.Z * DY.X*/ с - DX.X * DY.Z
980 Записывает в Normal.Z значение DX.X * DY.Y
982 Вызывает Normal.Normalize()
983 Возвращает Normal
```

<a id="sym-1454251"></a>

## CalculatePremultU16

Source/Runtime/Landscape/Private/LandscapeTextureStorageProvider.cpp, строка 986 · function

```
FVector2f CalculatePremultU16(int32 MipIndex,const FVector & LandscapeGridScale)
```

AST · строки 986–1000

```
989 Объявляет — int32 MipScale = 1 << MipIndex;
995 Объявляет — float ScaleFactor = -LANDSCAPE_ZSCALE / (LandscapeGridScale.X * LandscapeGridScale.Y * MipScale);
996 Объявляет — FVector2f PremultU16;
997 Записывает в PremultU16.X значение LandscapeGridScale.Z * LandscapeGridScale.Y * ScaleFactor
998 Записывает в PremultU16.Y значение LandscapeGridScale.Z * LandscapeGridScale.X * ScaleFactor
999 Возвращает PremultU16
```

<a id="sym-1454252"></a>

## ComputeGridNormalFromDeltaHeightsPremultU16

Source/Runtime/Landscape/Private/LandscapeTextureStorageProvider.cpp, строка 1004 · function

```
FVector3f ComputeGridNormalFromDeltaHeightsPremultU16(int32 DHDX,int32 DHDY,const FVector2f & PremultU16)
```

AST · строки 1004–1032

```
1006 Объявляет — FVector3f Normal;
1009 Записывает в Normal.X значение DHDX * PremultU16.X
1010 Записывает в Normal.Y значение DHDY * PremultU16.Y
1015 Объявляет — const float SquareSum = Normal.X * Normal.X + Normal.Y * Normal.Y + 1.0f;
1016 Если (SquareSum > UE_SMALL_NUMBER)
1019   Объявляет — const float Scale = FMath::InvSqrtEst(SquareSum);
1020   Обновляет Normal.X операцией *= с Scale
1021   Обновляет Normal.Y операцией *= с Scale
1022   Записывает в Normal.Z значение Scale
1024 Иначе
1026   Записывает в Normal.X значение 0.0f
1027   Записывает в Normal.Y значение 0.0f
1028   Записывает в Normal.Z значение 1.0f
1031 Возвращает Normal
```

<a id="sym-1454253"></a>

## SampleWorldPositionAtOffset

Source/Runtime/Landscape/Private/LandscapeTextureStorageProvider.cpp, строка 1034 · function

```
void SampleWorldPositionAtOffset(FVector & OutPoint,const uint8 * MipData,int32 X,int32 Y,int32 MipSizeX,const FVector & InLandscapeGridScale)
```

AST · строки 1034–1044

```
1036 Объявляет — int32 OffsetBytes = (Y * MipSizeX + X) * 4;
1037 Объявляет — uint16 HeightData = MipData[OffsetBytes + 2] * 256 + MipData[OffsetBytes + 1];
1040 Вызывает OutPoint.Set( X * InLandscapeGridScale.X, Y * InLandscapeGridScale.Y, LandscapeDataAccess::GetLocalHeight(HeightData) * InLandscapeGridScale.Z)
```

<a id="sym-1454254"></a>

## DecodeHeightU16

Source/Runtime/Landscape/Private/LandscapeTextureStorageProvider.cpp, строка 1046 · function

```
uint16 DecodeHeightU16(const FColor * Pixel)
```

AST · строки 1046–1050

```
1048 Объявляет — uint16 HeightData = Pixel->R * 256 + Pixel->G;
1049 Возвращает HeightData
```

<a id="sym-1454255"></a>

## FastNormalize

Source/Runtime/Landscape/Private/LandscapeTextureStorageProvider.cpp, строка 1052 · function

```
void FastNormalize(FVector3f & V)
```

AST · строки 1052–1066

```
1054 Объявляет — const float SquareSum = V.X * V.X + V.Y * V.Y + V.Z * V.Z;
1055 Если (SquareSum > UE_SMALL_NUMBER)
1057   Объявляет — const float Scale = FMath::InvSqrtEst(SquareSum);
1058   Обновляет V операцией *= с Scale
1060 Иначе
1062   Записывает в V.X значение 0.0f
1063   Записывает в V.Y значение 0.0f
1064   Записывает в V.Z значение 1.0f
```

<a id="sym-1454256"></a>

## ULandscapeTextureStorageProviderFactory::DecompressMip

Source/Runtime/Landscape/Private/LandscapeTextureStorageProvider.cpp, строка 1096 · function

```
void ULandscapeTextureStorageProviderFactory::DecompressMip(uint8 * SourceData,int64 SourceDataBytes,uint8 * DestData,int64 DestDataBytes,int32 MipIndex)
```

AST · строки 1096–1321

```
1098 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULandscapeTextureStorageProviderFactory::DecompressMip)
1100 Вызывает check(SourceData && DestData)
1102 Объявляет — FLandscapeTexture2DMipMap& Mip = Mips[MipIndex];
1104 Вызывает check(Mip.bCompressed)
1106 Объявляет — const int32 DestWidth = Mip.SizeX;
1107 Объявляет — const int32 DestHeight = Mip.SizeY;
1110 Объявляет — const int32 MipBoundaryOffset = BoundaryOffset >> MipIndex;
1112 Объявляет — const bool bHasDuplicateData = (BoundaryCountX > 0 || BoundaryCountY > 0) && MipBoundaryOffset > 1;
1113 Объявляет — const int32 MipBoundaryCountX = bHasDuplicateData ? BoundaryCountX : 0;
1114 Объявляет — const int32 MipBoundaryCountY = bHasDuplicateData ? BoundaryCountY : 0;
1115 Вызывает check(!bHasDuplicateData || FMath::IsPowerOfTwo(MipBoundaryOffset))
1117 Объявляет — const int32 SrcWidth = DestWidth - MipBoundaryCountX;
1118 Объявляет — const int32 SrcHeight = DestHeight - MipBoundaryCountY;
1119 Вызывает check(SrcHeight >= 0 && SrcWidth >= 0)
1121 Объявляет — int NumSrcPixels = SrcWidth * SrcHeight;
1125 Вызывает check(SourceDataBytes == (NumSrcPixels + (DestWidth + DestHeight) * 2 - 4) * 2)
1126 Вызывает check(DestDataBytes == DestWidth * DestHeight * 4)
1129 Объявляет — FVector2f PremultU16 = CalculatePremultU16(MipIndex, LandscapeGridScale);
1133 Объявляет — uint16 CC = 32768;
1136 Объявляет — TArray<FVector3f, TInlineAllocator<512>> PrevLinePartialNormals;
1137 Вызывает PrevLinePartialNormals.SetNumZeroed(DestWidth)
1139 Объявляет — int32 DuplicateRowsSkipped = 0;
1140 Объявляет — int32 PreviousRowOffset = 1;
1142 Цикл — for (int32 Y = 0; Y < DestHeight; Y++)
1145   Объявляет — int32 SrcLineOffsetInPixels = (Y - DuplicateRowsSkipped) * SrcWidth;
1146   Объявляет — int32 DestLineOffsetInPixels = Y * DestWidth;
1147   Объявляет — uint8* Src = &SourceData[SrcLineOffsetInPixels * 2];
1148   Объявляет — FColor* Dst = (FColor*)&DestData[DestLineOffsetInPixels * 4];
1150   Если (Y == 0)
1153     Цикл — for (int32 X = 0; X < DestWidth; X++)
1156       Если (bHasDuplicateData && UE::Landscape::Private::IsDuplicateCoord(X, MipBoundaryOffset))
1158         Операция — Dst++
1159         Переходит к следующей итерации — continue;
1162       Объявляет — uint16 DeltaHeight = Src[0] * 256 + Src[1];
1163       Обновляет CC операцией += с DeltaHeight
1164       Записывает в *Dst значение FColor(CC >> 8, CC & 0xff, 128, 128)
1165       Обновляет Src операцией += с 2
1166       Операция — Dst++
1169   Иначе
1172     Если (bHasDuplicateData && UE::Landscape::Private::IsDuplicateCoord(Y, MipBoundaryOffset))
1174       Операция — DuplicateRowsSkipped++
1175       Записывает в PreviousRowOffset значение 2
1176       Переходит к следующей итерации — continue;
1181     Объявляет — const int32 TTOffset = DestWidth * PreviousRowOffset;
1184     Объявляет — FVector3f P1(ForceInitToZero), P01(ForceInitToZero);
1185     Объявляет — uint16 TT;
1187     Объявляет — uint16 DeltaHeight = Src[0] * 256 + Src[1];
1188     Обновляет CC операцией += с DeltaHeight
1189     Записывает в *Dst значение FColor(CC >> 8, CC & 0xff, 128, 128)
1192     Записывает в TT значение DecodeHeightU16(Dst - TTOffset)
1194     Обновляет Src операцией += с 2
1195     Операция — Dst++
1198     Объявляет — int32 PrevColumnOffset = -1;
1200     Цикл — for (int32 X = 1; X < DestWidth; X++)
1203       Если (bHasDuplicateData && UE::Landscape::Private::IsDuplicateCoord(X, MipBoundaryOffset))
1205         Операция — Dst++
1206         Записывает в PrevColumnOffset значение -2
1207         Переходит к следующей итерации — continue;
1211       Объявляет — uint16 TL = TT;
1212       Объявляет — uint16 LL = CC;
1215       Объявляет — uint16 DeltaHeight = Src[0] * 256 + Src[1];
1216       Обновляет CC операцией += с DeltaHeight
1219       Записывает в TT значение DecodeHeightU16(Dst - TTOffset)
1222       Записывает в *Dst значение FColor(CC >> 8, CC & 0xff, 128, 128)
1225       Объявляет — FVector3f N0 = ComputeGridNormalFromDeltaHeightsPremultU16(CC - LL, LL - TL, PremultU16);
1226       Объявляет — FVector3f N1 = ComputeGridNormalFromDeltaHeightsPremultU16(TT - TL, CC - TT, PremultU16);
1227       Объявляет — FVector3f N01 = N0 + N1;
1230       Объявляет — FVector3f TL_Normal = PrevLinePartialNormals[X + PrevColumnOffset] + P1 + N01;
1231       Вызывает FastNormalize(TL_Normal)
1234       Записывает в Dst[-TTOffset + PrevColumnOffset].B значение static_cast<uint8>(FMath::Clamp((TL_Normal.X * 127.5f + 127.5f), 0.0f, 255.0f))
1235       Записывает в Dst[-TTOffset + PrevColumnOffset].A значение static_cast<uint8>(FMath::Clamp((TL_Normal.Y * 127.5f + 127.5f), 0.0f, 255.0f))
1238       Объявляет — FVector3f LL_PartialNormal = P01 + N0;
1239       Записывает в PrevLinePartialNormals[X + PrevColumnOffset] значение LL_PartialNormal
1242       Записывает в P1 значение N1
1243       Записывает в P01 значение N01
1245       Обновляет Src операцией += с 2
1246       Операция — Dst++
1247       Записывает в PrevColumnOffset значение -1
1249     Записывает в PreviousRowOffset значение 1
1255 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(EdgeNormalFixup)
1257 Объявляет — uint8* Src = &SourceData[NumSrcPixels * 2];
1258 Объявляет — uint8 LastNormalX = 128;
1259 Объявляет — uint8 LastNormalY = 128;
1261 Объявляет — auto DecodeNormal = [&LastNormalX, &LastNormalY, DestData, DestWidth, &Src](int32 X, int32 Y) { int32 DestOffset = (Y * DestWidth + X) * 4; LastNormalX += Src[0]; LastNormalY += Src[1]; DestData[DestOffset + 0] = LastNormalX; DestData[DestOffset + 3] = LastNormalY; Src += 2; };
1271 Цикл — for (int32 X = 0; X < DestWidth; X++) // [0 ... Width-1], 0
1273   Вызывает DecodeNormal(X, 0)
1276 Цикл — for (int32 Y = 1; Y < DestHeight; Y++) // Width-1, [1 ... Height-1]
1278   Вызывает DecodeNormal(DestWidth - 1, Y)
1281 Цикл — for (int32 X = DestWidth - 2; X >= 0; X--) // [Width-2 ... 0], Height-1
1283   Вызывает DecodeNormal(X, DestHeight - 1)
1286 Цикл — for (int32 Y = DestHeight - 2; Y >= 1; Y--) // 0, [Height-2 ... 1]
1288   Вызывает DecodeNormal(0, Y)
1290 Вызывает check(Src == &SourceData[SourceDataBytes])
1293 Если (bHasDuplicateData)
1296   Цикл — for (int32 Y = MipBoundaryOffset; Y < DestHeight; Y += MipBoundaryOffset)
1298     Вызывает check(UE::Landscape::Private::IsDuplicateCoord(Y, MipBoundaryOffset))
1299     Объявляет — FColor* Dst = (FColor*)&DestData[Y * DestWidth * 4];
1301     Цикл — for (int32 X = 0; X < DestWidth; X++)
1303       Записывает в *Dst значение Dst[-DestWidth]
1304       Операция — Dst++
1309   Цикл — for (int32 X = MipBoundaryOffset; X < DestWidth; X += MipBoundaryOffset)
1311     Вызывает check(UE::Landscape::Private::IsDuplicateCoord(X, MipBoundaryOffset))
1312     Объявляет — FColor* Dst = (FColor*)&DestData[X * 4];
1313     Цикл — for (int32 Y = 0; Y < DestHeight; Y++)
1315       Записывает в *Dst значение Dst[-1]
1316       Обновляет Dst операцией += с DestWidth
```

<a id="sym-1454257"></a>

## ULandscapeTextureStorageProviderFactory::DecompressMip::__anon6bdaa5690402

Source/Runtime/Landscape/Private/LandscapeTextureStorageProvider.cpp, строка 1262 · function

```
ULandscapeTextureStorageProviderFactory::DecompressMip::__anon6bdaa5690402(int32 X, int32 Y)
```

Лямбда AST · строки 1262–1269

```
1261 Захват лямбды — [&LastNormalX, &LastNormalY, DestData, DestWidth, &Src]
1263 Объявляет — int32 DestOffset = (Y * DestWidth + X) * 4;
1264 Обновляет LastNormalX операцией += с Src[0]
1265 Обновляет LastNormalY операцией += с Src[1]
1266 Записывает в DestData[DestOffset + 0] значение LastNormalX
1267 Записывает в DestData[DestOffset + 3] значение LastNormalY
1268 Обновляет Src операцией += с 2
```

<a id="sym-1454258"></a>

## UE::Landscape::EnsureTextureForcedResident

Source/Runtime/Landscape/Private/LandscapeTextureStreamingManager.cpp, строка 11 · function

```
void UE::Landscape::EnsureTextureForcedResident(UTexture * Texture)
```

AST · строки 11–20

```
16 Если (!ensure(Texture->bForceMiplevelsToBeResident))
18   Записывает в Texture->bForceMiplevelsToBeResident значение true
```

<a id="sym-1454259"></a>

## UE::Landscape::IsTextureFullyStreamedIn

Source/Runtime/Landscape/Private/LandscapeTextureStreamingManager.cpp, строка 22 · function

```
bool UE::Landscape::IsTextureFullyStreamedIn(UTexture * InTexture)
```

AST с фрагментами · строки 22–29

```
24 Фрагмент с неоднозначным синтаксисом — return InTexture &&
25 Ветка препроцессора — #if WITH_EDITOR
26   Операция — !InTexture->IsDefaultTexture() && #endif // WITH_EDITOR !InTexture->HasPendingInitOrStreaming() && InTexture->IsFullyStreamedIn()
```

<a id="sym-1454260"></a>

## UE::Landscape::EnforceTextureIsFullyStreamedInNow

Source/Runtime/Landscape/Private/LandscapeTextureStreamingManager.cpp, строка 31 · function

```
bool UE::Landscape::EnforceTextureIsFullyStreamedInNow(UTexture * Texture)
```

AST · строки 31–56

```
33 Ветка препроцессора — #if WITH_EDITOR
35   Вызывает Texture->BlockOnAnyAsyncBuild()
37 Вызывает Texture->WaitForStreaming()
38 Объявляет — bool bIsFullyStreamedIn = IsTextureFullyStreamedIn(Texture);
39 Ветка препроцессора — #if WITH_EDITOR
41   Если (!bIsFullyStreamedIn)
44     Если (UTexture2D* Texture2D = Cast<UTexture2D>(Texture))
46       Вызывает Texture2D->TemporarilyDisableStreaming()
51     Записывает в bIsFullyStreamedIn значение !Texture->IsDefaultTexture() && Texture->IsFullyStreamedIn()
54 Вызывает check(bIsFullyStreamedIn)
55 Возвращает bIsFullyStreamedIn
```

<a id="sym-1454261"></a>

## FLandscapeTextureStreamingManager::RequestTextureFullyStreamedIn

Source/Runtime/Landscape/Private/LandscapeTextureStreamingManager.cpp, строка 61 · function

```
bool FLandscapeTextureStreamingManager::RequestTextureFullyStreamedIn(UTexture * Texture,bool bWaitForStreaming)
```

AST · строки 61–87

```
63 Объявляет — using namespace UE::Landscape;
64 Вызывает check(Texture != nullptr)
65 Объявляет — TWeakObjectPtr<UTexture> TexturePtr = Texture;
66 Объявляет — FTextureState& State = TextureStates.FindOrAdd(TexturePtr);
68 Если (State.RequestCount == 0)
70   Записывает в Texture->bForceMiplevelsToBeResident значение true
72 Иначе
74   Вызывает EnsureTextureForcedResident(Texture)
76 Операция — State.RequestCount++
78 Если (IsTextureFullyStreamedIn(Texture))
80   Возвращает true
82 Иначе
82   Если (bWaitForStreaming)
84     Возвращает EnforceTextureIsFullyStreamedInNow(Texture)
86 Возвращает false
```

<a id="sym-1454262"></a>

## FLandscapeTextureStreamingManager::RequestTextureFullyStreamedInForever

Source/Runtime/Landscape/Private/LandscapeTextureStreamingManager.cpp, строка 89 · function

```
bool FLandscapeTextureStreamingManager::RequestTextureFullyStreamedInForever(UTexture * Texture,bool bWaitForStreaming)
```

AST · строки 89–107

```
91 Объявляет — using namespace UE::Landscape;
92 Вызывает check(Texture != nullptr)
93 Объявляет — TWeakObjectPtr<UTexture> TexturePtr = Texture;
94 Объявляет — FTextureState& State = TextureStates.FindOrAdd(TexturePtr);
95 Записывает в State.bForever значение true
96 Записывает в Texture->bForceMiplevelsToBeResident значение true
98 Если (IsTextureFullyStreamedIn(Texture))
100   Возвращает true
102 Иначе
102   Если (bWaitForStreaming)
104     Возвращает EnforceTextureIsFullyStreamedInNow(Texture)
106 Возвращает false
```

<a id="sym-1454263"></a>

## FLandscapeTextureStreamingManager::UnrequestTextureFullyStreamedIn

Source/Runtime/Landscape/Private/LandscapeTextureStreamingManager.cpp, строка 109 · function

```
void FLandscapeTextureStreamingManager::UnrequestTextureFullyStreamedIn(UTexture * Texture)
```

AST · строки 109–147

```
111 Если (Texture == nullptr)
113   Завершает вызов без значения
116 Объявляет — TWeakObjectPtr<UTexture> TexturePtr = Texture;
117 Объявляет — FTextureState* State = TextureStates.Find(TexturePtr);
118 Если (State)
120   Если (State->RequestCount > 0)
122     Операция — State->RequestCount--
123     Если (!State->WantsTextureStreamedIn())
126       Вызывает TextureStates.Remove(TexturePtr)
127       Если ((AllStreamingManagers.Num() == 1) || !AnyStreamingManagerWantsTextureStreamedIn(TexturePtr))
130         Записывает в Texture->bForceMiplevelsToBeResident значение false
132       Иначе
134         Вызывает UE::Landscape::EnsureTextureForcedResident(Texture)
137     Иначе
139       Вызывает UE::Landscape::EnsureTextureForcedResident(Texture)
142   Иначе
144     Вызывает UE_LOGF(LogLandscape, Warning, "Texture Streaming Manager received more Unrequests than Requests to stream texture %ls", *Texture->GetName())
```

<a id="sym-1454264"></a>

## FLandscapeTextureStreamingManager::WaitForTextureStreaming

Source/Runtime/Landscape/Private/LandscapeTextureStreamingManager.cpp, строка 149 · function

```
bool FLandscapeTextureStreamingManager::WaitForTextureStreaming()
```

AST · строки 149–173

```
151 Объявляет — using namespace UE::Landscape;
152 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(LandscapeTextureStreamingaAnager_WaitForTextureStreaming)
153 Объявляет — bool bAllTexturesFullyStreamed = true;
154 Цикл — for (auto It = TextureStates.CreateIterator(); It; ++It)
156   Объявляет — UTexture* Texture = It.Key().Get();
157   Если (Texture)
159     Вызывает UE::Landscape::EnsureTextureForcedResident(Texture)
160     Если (!IsTextureFullyStreamedIn(Texture))
162       Объявляет — const bool bTextureIsFullyStreamed = EnforceTextureIsFullyStreamedInNow(Texture);
163       Записывает в bAllTexturesFullyStreamed значение bAllTexturesFullyStreamed && bTextureIsFullyStreamed
166   Иначе
169     Вызывает It.RemoveCurrent()
172 Возвращает bAllTexturesFullyStreamed
```

<a id="sym-1454265"></a>

## FLandscapeTextureStreamingManager::CleanupPostGarbageCollect

Source/Runtime/Landscape/Private/LandscapeTextureStreamingManager.cpp, строка 175 · function

```
void FLandscapeTextureStreamingManager::CleanupPostGarbageCollect()
```

AST · строки 175–194

```
177 Цикл — for (auto It = TextureStates.CreateIterator(); It; ++It)
179   Объявляет — UTexture* Texture = It.Key().Get();
180   Если (Texture == nullptr)
182     Вызывает It.RemoveCurrent()
184   Иначе
187     Объявляет — FTextureState& State = It.Value();
188     Если (State.WantsTextureStreamedIn())
190       Записывает в Texture->bForceMiplevelsToBeResident значение true
```

<a id="sym-1454266"></a>

## FLandscapeTextureStreamingManager::CheckRequestedTextures

Source/Runtime/Landscape/Private/LandscapeTextureStreamingManager.cpp, строка 196 · function

```
void FLandscapeTextureStreamingManager::CheckRequestedTextures()
```

AST · строки 196–220

```
198 Ветка препроцессора — #if WITH_EDITOR
199   Если (UndoDetector.bUndoRedoPerformed)
203     Цикл — for (auto It = TextureStates.CreateIterator(); It; ++It)
205       Если (UTexture* Texture = It.Key().Get())
207         Объявляет — FTextureState& State = It.Value();
208         Если (State.WantsTextureStreamedIn())
210           Если (!Texture->bForceMiplevelsToBeResident)
212             Записывает в Texture->bForceMiplevelsToBeResident значение true
217     Записывает в UndoDetector.bUndoRedoPerformed значение false
```

<a id="sym-1454267"></a>

## FLandscapeTextureStreamingManager::IsTextureFullyStreamedIn

Source/Runtime/Landscape/Private/LandscapeTextureStreamingManager.cpp, строка 222 · function

```
bool FLandscapeTextureStreamingManager::IsTextureFullyStreamedIn(UTexture * InTexture)
```

Возвращает результат UE::Landscape::IsTextureFullyStreamedIn с аргументами InTexture. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–225

```
224 Возвращает UE::Landscape::IsTextureFullyStreamedIn(InTexture)
```

<a id="sym-1454268"></a>

## FLandscapeTextureStreamingManager::AnyStreamingManagerWantsTextureStreamedIn

Source/Runtime/Landscape/Private/LandscapeTextureStreamingManager.cpp, строка 227 · function

```
bool FLandscapeTextureStreamingManager::AnyStreamingManagerWantsTextureStreamedIn(TWeakObjectPtr<UTexture> TexturePtr)
```

AST · строки 227–240

```
229 Перебор — for (FLandscapeTextureStreamingManager* Manager : AllStreamingManagers)
231   Если (FTextureState* State = Manager->TextureStates.Find(TexturePtr))
233     Если (State->WantsTextureStreamedIn())
235       Возвращает true
239 Возвращает false
```

<a id="sym-1454269"></a>

## FLandscapeTextureStreamingManager::FLandscapeTextureStreamingManager

Source/Runtime/Landscape/Private/LandscapeTextureStreamingManager.cpp, строка 242 · function

```
FLandscapeTextureStreamingManager::FLandscapeTextureStreamingManager()
```

Передаёт управление AllStreamingManagers.Add с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 242–245

```
244 Вызывает AllStreamingManagers.Add(this)
```

<a id="sym-1454270"></a>

## FLandscapeTextureStreamingManager::~FLandscapeTextureStreamingManager

Source/Runtime/Landscape/Private/LandscapeTextureStreamingManager.cpp, строка 247 · function

```
FLandscapeTextureStreamingManager::~FLandscapeTextureStreamingManager()
```

AST · строки 247–276

```
249 Вызывает AllStreamingManagers.RemoveSwap(this, EAllowShrinking::No)
253 Объявляет — int32 RemainingRequests = 0;
254 Цикл — for (auto It = TextureStates.CreateIterator(); It; ++It)
256   Объявляет — FTextureState& State = It.Value();
257   Если (State.RequestCount > 0)
259     Операция — RemainingRequests++
262   Если (UTexture* Texture = It.Key().Get())
264     Если (!AnyStreamingManagerWantsTextureStreamedIn(It.Key()))
267       Записывает в Texture->bForceMiplevelsToBeResident значение false
272 Если (RemainingRequests > 0)
274   Вызывает UE_LOGF(LogLandscape, Display, "At destruction, the Landscape Texture Streaming Manager still has streaming requests for %d Textures, this may indicate failure to clean them up.", RemainingRequests)
```

<a id="sym-1454271"></a>

## FLandscapeTextureStreamingManagerUndoDetector::PostUndo

Source/Runtime/Landscape/Private/LandscapeTextureStreamingManager.h, строка 17 · function

```
void FLandscapeTextureStreamingManagerUndoDetector::PostUndo(bool bSuccess)
```

Выполняет присваивание bUndoRedoPerformed из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 17–20

```
19 Записывает в bUndoRedoPerformed значение true
```

<a id="sym-1454272"></a>

## FLandscapeTextureStreamingManagerUndoDetector::PostRedo

Source/Runtime/Landscape/Private/LandscapeTextureStreamingManager.h, строка 22 · function

```
void FLandscapeTextureStreamingManagerUndoDetector::PostRedo(bool bSuccess)
```

Выполняет присваивание bUndoRedoPerformed из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 22–25

```
24 Записывает в bUndoRedoPerformed значение true
```

<a id="sym-1454273"></a>

## FLandscapeTextureStreamingManager::RequestTextureFullyStreamedIn

Source/Runtime/Landscape/Private/LandscapeTextureStreamingManager.h, строка 40 · prototype

```
bool FLandscapeTextureStreamingManager::RequestTextureFullyStreamedIn(UTexture * Texture,bool bWaitForStreaming)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454261)

Комментарий исходника

```
Put in a request to have all streamable mips of a texture streamed in.
bWaitForStreaming true will cause it to block until the texture streaming operation completes.
bWaitForStreaming false will asynchronously stream in the textures, and you can check for completion with IsTextureFullyStreamedIn().
The texture will* remain streamed in until you call UnrequestTextureFullyStreamedIn()
Returns true if the texture is currently fully streamed in.
```

<a id="sym-1454274"></a>

## FLandscapeTextureStreamingManager::UnrequestTextureFullyStreamedIn

Source/Runtime/Landscape/Private/LandscapeTextureStreamingManager.h, строка 45 · prototype

```
void FLandscapeTextureStreamingManager::UnrequestTextureFullyStreamedIn(UTexture * Texture)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454263)

Комментарий исходника

```
Remove a request to have all streamable mips of a texture streamed in.
The texture may still remain streamed in if someone else has a request,
or if the texture manager doesn't see any need to evict it to reclaim texture memory.
```

<a id="sym-1454275"></a>

## FLandscapeTextureStreamingManager::RequestTextureFullyStreamedInForever

Source/Runtime/Landscape/Private/LandscapeTextureStreamingManager.h, строка 50 · prototype

```
bool FLandscapeTextureStreamingManager::RequestTextureFullyStreamedInForever(UTexture * Texture,bool bWaitForStreaming)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454262)

Комментарий исходника

```
Request that this texture be fully streamed in for as long as the texture is loaded. No backsies.
bWaitForStreaming will also block until the texture is fully streamed in.
Returns true if the texture is fully streamed.
```

<a id="sym-1454276"></a>

## FLandscapeTextureStreamingManager::WaitForTextureStreaming

Source/Runtime/Landscape/Private/LandscapeTextureStreamingManager.h, строка 58 · prototype

```
bool FLandscapeTextureStreamingManager::WaitForTextureStreaming()
```

[Разбор связанной реализации](symbols-1455.md#sym-1454264)

Комментарий исходника

```
Synchronously waits for all textures to complete their requested streaming. Returns true if successful.
This necessary if you are requesting streaming and waiting for the textures to be streamed within a local loop.
(normally they don't complete streaming until a certain point in the update tick)
```

<a id="sym-1454277"></a>

## FLandscapeTextureStreamingManager::CleanupPostGarbageCollect

Source/Runtime/Landscape/Private/LandscapeTextureStreamingManager.h, строка 61 · prototype

```
void FLandscapeTextureStreamingManager::CleanupPostGarbageCollect()
```

[Разбор связанной реализации](symbols-1455.md#sym-1454265)

Комментарий исходника

```
Call this post garbage collect to clean up any old entries in tracked TextureStates for textures that have been unloaded without first being Unrequested, and make sure the streaming flags weren't cleared
```

<a id="sym-1454278"></a>

## FLandscapeTextureStreamingManager::CheckRequestedTextures

Source/Runtime/Landscape/Private/LandscapeTextureStreamingManager.h, строка 64 · prototype

```
void FLandscapeTextureStreamingManager::CheckRequestedTextures()
```

[Разбор связанной реализации](symbols-1455.md#sym-1454266)

Комментарий исходника

```
Check that all requested textures are still requested.
```

<a id="sym-1454279"></a>

## FLandscapeTextureStreamingManager::IsTextureFullyStreamedIn

Source/Runtime/Landscape/Private/LandscapeTextureStreamingManager.h, строка 66 · prototype

```
bool FLandscapeTextureStreamingManager::IsTextureFullyStreamedIn(UTexture * Texture)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454267)

<a id="sym-1454280"></a>

## FLandscapeTextureStreamingManager::FLandscapeTextureStreamingManager

Source/Runtime/Landscape/Private/LandscapeTextureStreamingManager.h, строка 68 · prototype

```
FLandscapeTextureStreamingManager::FLandscapeTextureStreamingManager()
```

[Разбор связанной реализации](symbols-1455.md#sym-1454269)

<a id="sym-1454281"></a>

## FLandscapeTextureStreamingManager::~FLandscapeTextureStreamingManager

Source/Runtime/Landscape/Private/LandscapeTextureStreamingManager.h, строка 69 · prototype

```
FLandscapeTextureStreamingManager::~FLandscapeTextureStreamingManager()
```

[Разбор связанной реализации](symbols-1455.md#sym-1454270)

<a id="sym-1454282"></a>

## FLandscapeTextureStreamingManager::FTextureState::WantsTextureStreamedIn

Source/Runtime/Landscape/Private/LandscapeTextureStreamingManager.h, строка 77 · function

```
bool FLandscapeTextureStreamingManager::FTextureState::WantsTextureStreamedIn() const
```

AST · строки 77–80

```
79 Возвращает bForever || (RequestCount > 0)
```

<a id="sym-1454283"></a>

## FLandscapeTextureStreamingManager::AnyStreamingManagerWantsTextureStreamedIn

Source/Runtime/Landscape/Private/LandscapeTextureStreamingManager.h, строка 86 · prototype

```
bool FLandscapeTextureStreamingManager::AnyStreamingManagerWantsTextureStreamedIn(TWeakObjectPtr<UTexture> TexturePtr)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454268)

<a id="sym-1454284"></a>

## UE::Landscape::DoesPlatformSupportEditLayers

Source/Runtime/Landscape/Private/LandscapeUtils.cpp, строка 55 · function

```
bool UE::Landscape::DoesPlatformSupportEditLayers(EShaderPlatform InShaderPlatform)
```

AST · строки 55–61

```
58 Возвращает IsFeatureLevelSupported(InShaderPlatform, ERHIFeatureLevel::SM5) && !IsConsolePlatform(InShaderPlatform) && !IsMobilePlatform(InShaderPlatform)
```

<a id="sym-1454285"></a>

## UE::Landscape::ModifyShaderCompilerEnvironmentForDebug

Source/Runtime/Landscape/Private/LandscapeUtils.cpp, строка 63 · function

```
void UE::Landscape::ModifyShaderCompilerEnvironmentForDebug(FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 63–71

```
65 Ветка препроцессора — #if !UE_BUILD_SHIPPING
66   Если (CVarLandscapeDebugShaders.GetValueOnAnyThread())
68     Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_Debug)
```

<a id="sym-1454286"></a>

## UE::Landscape::GetLandscapeToolTargetTypeAsFlags

Source/Runtime/Landscape/Private/LandscapeUtils.cpp, строка 73 · function

```
ELandscapeToolTargetTypeFlags UE::Landscape::GetLandscapeToolTargetTypeAsFlags(ELandscapeToolTargetType InTargetType)
```

AST · строки 73–83

```
75 Если (InTargetType == ELandscapeToolTargetType::Invalid)
77   Возвращает ELandscapeToolTargetTypeFlags::None
80 Объявляет — uint8 TargetTypeValue = static_cast<uint8>(InTargetType);
81 Вызывает check(TargetTypeValue < static_cast<uint8>(ELandscapeToolTargetType::Count))
82 Возвращает static_cast<ELandscapeToolTargetTypeFlags>(1 << TargetTypeValue)
```

<a id="sym-1454287"></a>

## UE::Landscape::GetLandscapeToolTargetTypeSingleFlagAsType

Source/Runtime/Landscape/Private/LandscapeUtils.cpp, строка 85 · function

```
ELandscapeToolTargetType UE::Landscape::GetLandscapeToolTargetTypeSingleFlagAsType(ELandscapeToolTargetTypeFlags InSingleFlag)
```

AST · строки 85–91

```
87 Вызывает check(FMath::CountBits64(static_cast<uint64>(InSingleFlag)) == 1)
88 Объявляет — uint32 Index = FMath::FloorLog2(static_cast<uint8>(InSingleFlag));
89 Вызывает check(Index < static_cast<uint32>(ELandscapeToolTargetType::Count))
90 Возвращает static_cast<ELandscapeToolTargetType>(Index)
```

<a id="sym-1454288"></a>

## UE::Landscape::GetLandscapeToolTargetTypeFlagsAsString

Source/Runtime/Landscape/Private/LandscapeUtils.cpp, строка 93 · function

```
FString UE::Landscape::GetLandscapeToolTargetTypeFlagsAsString(ELandscapeToolTargetTypeFlags InTargetTypeFlags)
```

AST · строки 93–101

```
95 Объявляет — TArray<FString> TargetTypeStrings;
96 Вызывает Algo::Transform(MakeFlagsRange(InTargetTypeFlags), TargetTypeStrings, [](ELandscapeToolTargetTypeFlags InTargetTypeFlag) { return UEnum::GetDisplayValueAsText(GetLandscapeToolTargetTypeSingleFlagAsType(InTargetTypeFlag)).ToString(); })
100 Возвращает *FString::Join(TargetTypeStrings, TEXT(","))
```

<a id="sym-1454289"></a>

## UE::Landscape::GetLandscapeToolTargetTypeFlagsAsString::__anonf0a9e8490102

Source/Runtime/Landscape/Private/LandscapeUtils.cpp, строка 97 · function

```
UE::Landscape::GetLandscapeToolTargetTypeFlagsAsString::__anonf0a9e8490102(ELandscapeToolTargetTypeFlags InTargetTypeFlag)
```

Лямбда AST · строки 97–99

```
96 Захват лямбды — []
98 Возвращает UEnum::GetDisplayValueAsText(GetLandscapeToolTargetTypeSingleFlagAsType(InTargetTypeFlag)).ToString()
```

<a id="sym-1454290"></a>

## UE::Landscape::SupportsRuntimeGrassMapGeneration

Source/Runtime/Landscape/Private/LandscapeUtils.cpp, строка 103 · function

```
bool UE::Landscape::SupportsRuntimeGrassMapGeneration()
```

AST · строки 103–106

```
105 Возвращает GGrassMapUseRuntimeGeneration || GGrassMapAlwaysBuildRuntimeGenerationResources
```

<a id="sym-1454291"></a>

## UE::Landscape::FRDGBuilderRecorder::~FRDGBuilderRecorder

Source/Runtime/Landscape/Private/LandscapeUtils.cpp, строка 111 · function

```
UE::Landscape::FRDGBuilderRecorder::~FRDGBuilderRecorder()
```

AST · строки 111–115

```
113 Вызывает checkf((State == EState::Immediate) && IsEmpty(), TEXT("The command recorder has %d commands pending while being destroyed. These commands will not get executed unless they are appended to a render command : use Flush() (or Clear() to remove all commands if this is intended)."), RDGCommands.Num())
```

<a id="sym-1454292"></a>

## UE::Landscape::FRDGBuilderRecorder::StartRecording

Source/Runtime/Landscape/Private/LandscapeUtils.cpp, строка 117 · function

```
void UE::Landscape::FRDGBuilderRecorder::StartRecording()
```

AST · строки 117–123

```
119 Если (State == EState::Immediate)
121   Записывает в State значение EState::Recording
```

<a id="sym-1454293"></a>

## UE::Landscape::FRDGBuilderRecorder::StopRecording

Source/Runtime/Landscape/Private/LandscapeUtils.cpp, строка 125 · function

```
void UE::Landscape::FRDGBuilderRecorder::StopRecording()
```

AST · строки 125–131

```
127 Если (State == EState::Recording)
129   Записывает в State значение EState::Immediate
```

<a id="sym-1454294"></a>

## UE::Landscape::FRDGBuilderRecorder::StopRecordingAndFlush

Source/Runtime/Landscape/Private/LandscapeUtils.cpp, строка 133 · function

```
void UE::Landscape::FRDGBuilderRecorder::StopRecordingAndFlush(FRDGEventName && EventName)
```

AST · строки 133–140

```
135 Если (State == EState::Recording)
137   Записывает в State значение EState::Immediate
138   Вызывает Flush(MoveTemp(EventName))
```

<a id="sym-1454295"></a>

## UE::Landscape::FRDGBuilderRecorder::Flush

Source/Runtime/Landscape/Private/LandscapeUtils.cpp, строка 142 · function

```
void UE::Landscape::FRDGBuilderRecorder::Flush(FRDGEventName && EventName)
```

AST · строки 142–173

```
144 Если (!IsEmpty())
146   Вызывает checkf(State == EState::Immediate, TEXT("StopRecording needs to be called before flushing the recorded commands"))
148   Вызывает ENQUEUE_RENDER_COMMAND(FRDGBuilderRecorder_Flush)( [RDGCommands = MoveTemp(RDGCommands), RDGExternalTextureAccessFinal = MoveTemp(RDGExternalTextureAccessFinal), EventName = MoveTemp(EventName)](FRHICommandListImmediate& InRHICmdList) mutable { SCOPED_DRAW_EVENTF(InRHICmdList, FRDGBuilderRecorder_Flush, TEXT("%s"), FString(EventName.GetTCHAR())); FRDGBuilder GraphBuilder(InRHICmdList, EventName); for (const FRDGRecorderRDGCommand& Command : RDGCommands) { Command(GraphBuilder); } for (auto ItPair : RDGExternalTextureAccessFinal) { FRDGTextureRef TextureRef = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(ItPair.Key->GetTextureRHI(), TEXT("ExternalTexture"))); check(TextureRef != nullptr); GraphBuilder.SetTextureAccessFinal(TextureRef, ItPair.Value); } GraphBuilder.Execute(); })
169   Вызывает check(IsEmpty())
171   Вызывает Clear()
```

<a id="sym-1454296"></a>

## UE::Landscape::FRDGBuilderRecorder::Flush::__anonf0a9e8490202

Source/Runtime/Landscape/Private/LandscapeUtils.cpp, строка 150 · function

```
UE::Landscape::FRDGBuilderRecorder::Flush::__anonf0a9e8490202(FRHICommandListImmediate& InRHICmdList)
```

Лямбда AST · строки 150–168

```
149 Захват лямбды — [RDGCommands = MoveTemp(RDGCommands), RDGExternalTextureAccessFinal = MoveTemp(RDGExternalTextureAccessFinal), EventName = MoveTemp(EventName)]
151 Вызывает SCOPED_DRAW_EVENTF(InRHICmdList, FRDGBuilderRecorder_Flush, TEXT("%s"), FString(EventName.GetTCHAR()))
153 Объявляет — FRDGBuilder GraphBuilder(InRHICmdList, EventName);
155 Перебор — for (const FRDGRecorderRDGCommand& Command : RDGCommands)
157   Вызывает Command(GraphBuilder)
160 Перебор — for (auto ItPair : RDGExternalTextureAccessFinal)
162   Объявляет — FRDGTextureRef TextureRef = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(ItPair.Key->GetTextureRHI(), TEXT("ExternalTexture")));
163   Вызывает check(TextureRef != nullptr)
164   Вызывает GraphBuilder.SetTextureAccessFinal(TextureRef, ItPair.Value)
167 Вызывает GraphBuilder.Execute()
```

<a id="sym-1454297"></a>

## UE::Landscape::FRDGBuilderRecorder::EnqueueRDGCommand

Source/Runtime/Landscape/Private/LandscapeUtils.cpp, строка 175 · function

```
void UE::Landscape::FRDGBuilderRecorder::EnqueueRDGCommand(FRDGRecorderRDGCommand InRDGCommand,TConstArrayView<FRDGExternalTextureAccessFinal> InRDGExternalTextureAccessFinalList)
```

AST · строки 175–204

```
177 Если (State == EState::Recording)
179   Вызывает RDGCommands.Add(InRDGCommand)
180   Перебор — for (const FRDGExternalTextureAccessFinal& TextureAccess : InRDGExternalTextureAccessFinalList)
183     Записывает в RDGExternalTextureAccessFinal.FindOrAdd(TextureAccess.TextureResource) значение TextureAccess.Access
186 Иначе
188   Вызывает ENQUEUE_RENDER_COMMAND(FRDGBuilderRecorder_RDGCommand)([InRDGCommand, LocalRDGExternalTextureAccessFinal = TArray<FRDGExternalTextureAccessFinal>(InRDGExternalTextureAccessFinalList)](FRHICommandListImmediate& InRHICmdList) { FRDGBuilder GraphBuilder(InRHICmdList, RDG_EVENT_NAME("RDGImmediateRDGCommand")); InRDGCommand(GraphBuilder); for (const FRDGExternalTextureAccessFinal& TextureAccess : LocalRDGExternalTextureAccessFinal) { FRDGTextureRef TextureRef = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(TextureAccess.TextureResource->GetTextureRHI(), TEXT("ExternalTexture"))); check(TextureRef != nullptr); GraphBuilder.SetTextureAccessFinal(TextureRef, TextureAccess.Access); } GraphBuilder.Execute(); })
```

<a id="sym-1454298"></a>

## UE::Landscape::FRDGBuilderRecorder::EnqueueRDGCommand::__anonf0a9e8490302

Source/Runtime/Landscape/Private/LandscapeUtils.cpp, строка 189 · function

```
UE::Landscape::FRDGBuilderRecorder::EnqueueRDGCommand::__anonf0a9e8490302(FRHICommandListImmediate& InRHICmdList)
```

Лямбда AST · строки 189–202

```
188 Захват лямбды — [InRDGCommand, LocalRDGExternalTextureAccessFinal = TArray<FRDGExternalTextureAccessFinal>(InRDGExternalTextureAccessFinalList)]
190 Объявляет — FRDGBuilder GraphBuilder(InRHICmdList, RDG_EVENT_NAME("RDGImmediateRDGCommand"));
192 Вызывает InRDGCommand(GraphBuilder)
194 Перебор — for (const FRDGExternalTextureAccessFinal& TextureAccess : LocalRDGExternalTextureAccessFinal)
196   Объявляет — FRDGTextureRef TextureRef = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(TextureAccess.TextureResource->GetTextureRHI(), TEXT("ExternalTexture")));
197   Вызывает check(TextureRef != nullptr)
198   Вызывает GraphBuilder.SetTextureAccessFinal(TextureRef, TextureAccess.Access)
201 Вызывает GraphBuilder.Execute()
```

<a id="sym-1454299"></a>

## UE::Landscape::FRDGBuilderRecorder::EnqueueRenderCommand

Source/Runtime/Landscape/Private/LandscapeUtils.cpp, строка 206 · function

```
void UE::Landscape::FRDGBuilderRecorder::EnqueueRenderCommand(FRDGRecorderRenderCommand InRenderCommand)
```

AST · строки 206–220

```
208 Если (State == EState::Recording)
210   Объявляет — auto RDGCommand = [InRenderCommand](FRDGBuilder& GraphBuilder) { GraphBuilder.AddPass(RDG_EVENT_NAME("RDGRecordedRenderCommand"), ERDGPassFlags::NeverCull, [InRenderCommand](FRHICommandListImmediate& InRHICmdList) mutable { InRenderCommand(InRHICmdList); }); };
214   Вызывает RDGCommands.Add(RDGCommand)
216 Иначе
218   Вызывает ENQUEUE_RENDER_COMMAND(RDGImmediateRenderCommand)(InRenderCommand)
```

<a id="sym-1454300"></a>

## UE::Landscape::FRDGBuilderRecorder::EnqueueRenderCommand::__anonf0a9e8490402

Source/Runtime/Landscape/Private/LandscapeUtils.cpp, строка 211 · function

```
UE::Landscape::FRDGBuilderRecorder::EnqueueRenderCommand::__anonf0a9e8490402(FRDGBuilder& GraphBuilder)
```

Лямбда AST · строки 211–213

```
210 Захват лямбды — [InRenderCommand]
212 Вызывает GraphBuilder.AddPass(RDG_EVENT_NAME("RDGRecordedRenderCommand"), ERDGPassFlags::NeverCull, [InRenderCommand](FRHICommandListImmediate& InRHICmdList) mutable { InRenderCommand(InRHICmdList); })
```

<a id="sym-1454301"></a>

## UE::Landscape::FRDGBuilderRecorder::EnqueueRenderCommand::__anonf0a9e8490402::__anonf0a9e8490502

Source/Runtime/Landscape/Private/LandscapeUtils.cpp, строка 212 · function

```
UE::Landscape::FRDGBuilderRecorder::EnqueueRenderCommand::__anonf0a9e8490402::__anonf0a9e8490502(FRHICommandListImmediate& InRHICmdList)
```

Лямбда AST · строки 212–212

```
212 Захват лямбды — [InRenderCommand]
212 Вызывает InRenderCommand(InRHICmdList)
```

<a id="sym-1454302"></a>

## UE::Landscape::FRDGBuilderRecorder::IsEmpty

Source/Runtime/Landscape/Private/LandscapeUtils.cpp, строка 222 · function

```
bool UE::Landscape::FRDGBuilderRecorder::IsEmpty() const
```

Возвращает результат RDGCommands.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–225

```
224 Возвращает RDGCommands.IsEmpty()
```

<a id="sym-1454303"></a>

## UE::Landscape::FRDGBuilderRecorder::Clear

Source/Runtime/Landscape/Private/LandscapeUtils.cpp, строка 227 · function

```
void UE::Landscape::FRDGBuilderRecorder::Clear()
```

AST · строки 227–231

```
229 Вызывает RDGCommands.Reset()
230 Вызывает RDGExternalTextureAccessFinal.Reset()
```

<a id="sym-1454304"></a>

## UE::Landscape::GetSharedAssetsPath

Source/Runtime/Landscape/Private/LandscapeUtils.cpp, строка 238 · function

```
FString UE::Landscape::GetSharedAssetsPath(const FString & InPath)
```

AST · строки 238–255

```
240 Объявляет — FString Path = InPath + TEXT("_sharedassets/");
242 Если (Path.StartsWith("/Temp/"))
246   Объявляет — const FString LevelDirectory = FEditorDirectories::Get().GetLastDirectory(ELastDirectory::LEVEL);
247   Объявляет — const FString SharedAssetsSubPath = Path.RightChop(FString("/Temp/").Len());
248   Если (!FPackageName::TryConvertFilenameToLongPackageName(LevelDirectory / SharedAssetsSubPath, Path))
250     Записывает в Path значение FString("/Game/") + SharedAssetsSubPath
254 Возвращает Path
```

<a id="sym-1454305"></a>

## UE::Landscape::GetSharedAssetsPath

Source/Runtime/Landscape/Private/LandscapeUtils.cpp, строка 257 · function

```
FString UE::Landscape::GetSharedAssetsPath(const ULevel * InLevel)
```

AST · строки 257–260

```
259 Возвращает GetSharedAssetsPath(InLevel->GetOutermost()->GetName())
```

<a id="sym-1454306"></a>

## UE::Landscape::GetLayerInfoObjectPackageName

Source/Runtime/Landscape/Private/LandscapeUtils.cpp, строка 262 · function

```
FString UE::Landscape::GetLayerInfoObjectPackageName(const FName & InLayerName,const FString & InPackagePath,FName & OutLayerObjectName)
```

AST · строки 262–283

```
264 Объявляет — FString PackageName;
265 Объявляет — FString PackageFilename;
266 Объявляет — int32 Suffix = 1;
268 Записывает в OutLayerObjectName значение FName(*FString::Printf(TEXT("%s_LayerInfo"), *ObjectTools::SanitizeInvalidChars(*InLayerName.ToString(), INVALID_LONGPACKAGE_CHARACTERS)))
269 Вызывает FPackageName::TryConvertFilenameToLongPackageName(InPackagePath / OutLayerObjectName.ToString(), PackageName)
271 Цикл с условием — while (FPackageName::DoesPackageExist(PackageName, &PackageFilename))
273   Записывает в OutLayerObjectName значение FName(*FString::Printf(TEXT("%s_LayerInfo_%d"), *ObjectTools::SanitizeInvalidChars(*InLayerName.ToString(), INVALID_LONGPACKAGE_CHARACTERS), Suffix))
274   Если (!FPackageName::TryConvertFilenameToLongPackageName(InPackagePath / OutLayerObjectName.ToString(), PackageName))
276     Выходит из ближайшего цикла или switch — break;
279   Операция — Suffix++
282 Возвращает PackageName
```

<a id="sym-1454307"></a>

## UE::Landscape::CreateTargetLayerInfo

Source/Runtime/Landscape/Private/LandscapeUtils.cpp, строка 285 · function

```
ULandscapeLayerInfoObject * UE::Landscape::CreateTargetLayerInfo(const FName & InLayerName,const FString & InFilePath)
```

AST · строки 285–292

```
288 Объявляет — FName FileName;
289 Объявляет — const FString PackageName = GetLayerInfoObjectPackageName(InLayerName, InFilePath, FileName);
291 Возвращает CreateTargetLayerInfo(InLayerName, InFilePath, FileName.ToString())
```

<a id="sym-1454308"></a>

## UE::Landscape::CreateTargetLayerInfo

Source/Runtime/Landscape/Private/LandscapeUtils.cpp, строка 294 · function

```
ULandscapeLayerInfoObject * UE::Landscape::CreateTargetLayerInfo(const FName & InLayerName,const FString & InFilePath,const FString & InFileName)
```

AST · строки 294–335

```
297 Объявляет — const ULandscapeSettings* Settings = GetDefault<ULandscapeSettings>();
298 Объявляет — TSoftObjectPtr<ULandscapeLayerInfoObject> DefaultLayerInfoObject = Settings->GetDefaultLayerInfoObject().LoadSynchronous();
301 Объявляет — const FString PackagePath = InFilePath.EndsWith("/") ? InFilePath + InFileName : InFilePath + "/" + InFileName;
303 Если (!FPackageName::IsValidLongPackageName(PackagePath))
305   Вызывает UE_LOGF(LogLandscape, Error, "Cannot create target layer info asset at '%ls' : not a valid package path", *PackagePath)
306   Возвращает nullptr
309 Объявляет — UPackage* Package = CreatePackage(*PackagePath);
310 Объявляет — ULandscapeLayerInfoObject* LayerInfo = nullptr;
311 Вызывает check(Package != nullptr)
313 Если (DefaultLayerInfoObject.Get() != nullptr)
315   Записывает в LayerInfo значение DuplicateObject<ULandscapeLayerInfoObject>(DefaultLayerInfoObject.Get(), Package, *InFileName)
316   Вызывает LayerInfo->SetFlags(RF_Public | RF_Standalone | RF_Transactional)
318 Иначе
321   Записывает в LayerInfo значение NewObject<ULandscapeLayerInfoObject>(Package, *InFileName, RF_Public | RF_Standalone)
322   Вызывает LayerInfo->SetFlags(RF_Transactional)
325 Вызывает check(LayerInfo != nullptr)
326 Вызывает LayerInfo->SetLayerName(InLayerName, /*bInModify =*/false)
327 Вызывает LayerInfo->SetLayerUsageDebugColor(LayerInfo->GenerateLayerUsageDebugColor(), /*bInModify =*/false, /*InChangeType =*/ EPropertyChangeType::ValueSet)
330 Вызывает FAssetRegistryModule::AssetCreated(LayerInfo)
331 Вызывает Package->MarkPackageDirty()
332 Вызывает LayerInfo->MarkPackageDirty()
334 Возвращает LayerInfo
```

<a id="sym-1454309"></a>

## UE::Landscape::IsVisibilityLayer

Source/Runtime/Landscape/Private/LandscapeUtils.cpp, строка 337 · function

```
bool UE::Landscape::IsVisibilityLayer(const ULandscapeLayerInfoObject * InLayerInfoObject)
```

AST · строки 337–340

```
339 Возвращает (ALandscapeProxy::VisibilityLayer != nullptr) && (ALandscapeProxy::VisibilityLayer == InLayerInfoObject)
```

<a id="sym-1454310"></a>

## UE::Landscape::GetTypeHash

Source/Runtime/Landscape/Private/LandscapeUtils.cpp, строка 342 · function

```
uint32 UE::Landscape::GetTypeHash(const FTextureCopyRequest & InKey)
```

AST · строки 342–347

```
344 Объявляет — uint32 Hash = ::GetTypeHash(InKey.Source);
345 Объявляет — uint32 HashSlice = ::GetTypeHash(InKey.DestinationSlice);
346 Возвращает HashCombine(Hash, ::GetTypeHash(InKey.Destination)) ^ (HashSlice << 4) ^ ((uint32) InKey.TextureUsage << 2) ^ ((uint32) InKey.TextureType)
```

<a id="sym-1454311"></a>

## UE::Landscape::operator ==

Source/Runtime/Landscape/Private/LandscapeUtils.cpp, строка 349 · function

```
bool UE::Landscape::operator ==(const FTextureCopyRequest & InEntryA,const FTextureCopyRequest & InEntryB)
```

AST · строки 349–356

```
351 Возвращает (InEntryA.Source == InEntryB.Source) && (InEntryA.Destination == InEntryB.Destination) && (InEntryA.DestinationSlice == InEntryB.DestinationSlice) && (InEntryA.TextureUsage == InEntryB.TextureUsage) && (InEntryA.TextureType == InEntryB.TextureType)
```

<a id="sym-1454312"></a>

## UE::Landscape::FBatchTextureCopy::AddWeightmapCopy

Source/Runtime/Landscape/Private/LandscapeUtils.cpp, строка 358 · function

```
bool UE::Landscape::FBatchTextureCopy::AddWeightmapCopy(UTexture * InDestination,int8 InDestinationSlice,int8 InDestinationChannel,const ULandscapeComponent * InComponent,ULandscapeLayerInfoObject * InLayerInfo)
```

AST · строки 358–391

```
360 Объявляет — FTextureCopyRequest CopyRequest;
361 Объявляет — const TArray<UTexture2D*>& ComponentWeightmapTextures = InComponent->GetWeightmapTextures();
362 Объявляет — const TArray<FWeightmapLayerAllocationInfo>& ComponentWeightmapLayerAllocations = InComponent->GetWeightmapLayerAllocations();
363 Объявляет — int8 SourceChannel = INDEX_NONE;
365 Записывает в CopyRequest.Destination значение InDestination
366 Записывает в CopyRequest.DestinationSlice значение InDestinationSlice
369 Перебор — for (const FWeightmapLayerAllocationInfo& ComponentWeightmapLayerAllocation : ComponentWeightmapLayerAllocations)
371   Если ((ComponentWeightmapLayerAllocation.LayerInfo == InLayerInfo) && ComponentWeightmapLayerAllocation.IsAllocated() && ComponentWeightmapTextures.IsValidIndex(ComponentWeightmapLayerAllocation.WeightmapTextureIndex))
375     Записывает в CopyRequest.Source значение ComponentWeightmapTextures[ComponentWeightmapLayerAllocation.WeightmapTextureIndex]
376     Записывает в SourceChannel значение ComponentWeightmapLayerAllocation.WeightmapTextureChannel
377     Выходит из ближайшего цикла или switch — break;
382 Если (SourceChannel != INDEX_NONE)
384   Вызывает check((InDestinationChannel < 4) && (SourceChannel < 4))
385   Объявляет — FTextureCopyChannelMapping& ChannelMapping = CopyRequests.FindOrAdd(MoveTemp(CopyRequest));
386   Записывает в ChannelMapping[ChannelOffsets[InDestinationChannel]] значение ChannelOffsets[SourceChannel]
387   Возвращает true
390 Возвращает false
```

<a id="sym-1454313"></a>

## UE::Landscape::FBatchTextureCopy::ProcessTextureCopies

Source/Runtime/Landscape/Private/LandscapeUtils.cpp, строка 407 · function

```
bool UE::Landscape::FBatchTextureCopy::ProcessTextureCopies()
```

AST · строки 407–508

```
409 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FBatchTextureCopy::ProcessTextureCopyRequest)
410 Объявляет — TMap<UTexture2D*, FSourceDataMipNumber> Sources;
411 Объявляет — TMap<UTexture*, FDestinationDataMipNumber> Destinations;
413 Если (CopyRequests.Num() == 0)
415   Возвращает false
419 Перебор — for (const TPair<FTextureCopyRequest, FTextureCopyChannelMapping>& CopyRequest : CopyRequests)
421   Объявляет — FSourceDataMipNumber& SourceData = Sources.Add(CopyRequest.Key.Source);
422   Записывает в SourceData.MipNumber значение CopyRequest.Key.Source->Source.GetNumMips()
424   Объявляет — FDestinationDataMipNumber& DestinationData = Destinations.Add(CopyRequest.Key.Destination);
425   Записывает в DestinationData.MipNumber значение CopyRequest.Key.Destination->Source.GetNumMips()
426   Записывает в DestinationData.TextureUsage значение CopyRequest.Key.TextureUsage
427   Записывает в DestinationData.TextureType значение CopyRequest.Key.TextureType
431 Перебор — for (TPair<UTexture2D*, FSourceDataMipNumber>& Source : Sources)
433   Записывает в Source.Value.MipData значение Source.Key->Source.GetMipData(nullptr)
437 Перебор — for (TPair<UTexture*, FDestinationDataMipNumber>& Destination : Destinations)
439   Объявляет — int32 MipNumber = Destination.Value.MipNumber;
440   Объявляет — TArray<uint8*>& DestinationDataPtr = Destination.Value.DestinationDataPtr;
442   Цикл — for (int32 MipLevel = 0; MipLevel < MipNumber; ++MipLevel)
444     Вызывает DestinationDataPtr.Add(Destination.Key->Source.LockMip(MipLevel))
448 Перебор — for (const TPair<FTextureCopyRequest, FTextureCopyChannelMapping>& CopyRequest : CopyRequests)
450   Объявляет — const FSourceDataMipNumber* SourceDataMipNumber = Sources.Find(CopyRequest.Key.Source);
451   Объявляет — const FDestinationDataMipNumber* DestinationDataMipNumber = Destinations.Find(CopyRequest.Key.Destination);
453   Вызывает check((SourceDataMipNumber != nullptr) && (DestinationDataMipNumber != nullptr))
454   Вызывает check(SourceDataMipNumber->MipNumber == DestinationDataMipNumber->MipNumber)
456   Объявляет — const int32 MipNumber = SourceDataMipNumber->MipNumber;
458   Цикл — for (int32 MipLevel = 0; MipLevel < MipNumber; ++MipLevel)
460     Объявляет — const int64 MipSizeInBytes = CopyRequest.Key.Source->Source.CalcMipSize(MipLevel);
462     Объявляет — const int32 MipSize = CopyRequest.Key.Destination->Source.GetSizeX() >> MipLevel;
463     Вызывает check(MipSize == (CopyRequest.Key.Destination->Source.GetSizeY() >> MipLevel))
465     Объявляет — int32 MipSizeSquare = FMath::Square(MipSize);
466     Объявляет — FSharedBuffer MipSrcData = SourceDataMipNumber->MipData->GetMipData(0, 0, MipLevel);
467     Объявляет — const uint8* SourceTextureData = static_cast<const uint8*>(MipSrcData.GetData());
468     Объявляет — uint8* DestTextureData = DestinationDataMipNumber->DestinationDataPtr[MipLevel] + CopyRequest.Key.DestinationSlice * MipSizeInBytes;
470     Вызывает check((SourceTextureData != nullptr) && (DestTextureData != nullptr))
472     Объявляет — const FTextureCopyChannelMapping& ChannelMapping = CopyRequest.Value;
475     Цикл — for (int32 Index = 0; Index < MipSizeSquare; ++Index)
477       Объявляет — int32 Base = Index * 4;
479       Цикл — for (int32 Channel = 0; Channel < 4; ++Channel)
481         Если (ChannelMapping[Channel] == INDEX_NONE)
483           Переходит к следующей итерации — continue;
486         Записывает в DestTextureData[Base + Channel] значение SourceTextureData[Base + ChannelMapping[Channel]]
495 Перебор — for (TPair<UTexture*, FDestinationDataMipNumber>& Destination : Destinations)
497   Объявляет — int32 MipNumber = Destination.Value.MipNumber;
499   Цикл — for (int32 MipLevel = 0; MipLevel < MipNumber; ++MipLevel)
501     Вызывает Destination.Key->Source.UnlockMip(MipLevel)
504   Вызывает ULandscapeTextureHash::UpdateHash(CastChecked<UTexture2D>(Destination.Key), Destination.Value.TextureUsage, Destination.Value.TextureType)
507 Возвращает true
```

<a id="sym-1454314"></a>

## UE::Landscape::CreateToolLandscapeMaterialInstanceConstant

Source/Runtime/Landscape/Private/LandscapeUtils.cpp, строка 510 · function

```
UMaterialInstance * UE::Landscape::CreateToolLandscapeMaterialInstanceConstant(UMaterialInterface * BaseMaterial)
```

AST · строки 510–522

```
512 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CreateToolLandscapeMaterialInstanceConstant)
514 Объявляет — UObject* Outer = GetTransientPackage();
516 Объявляет — FString MICName(FString::Format(TEXT("LandscapeMaterialInstanceConstant_{0}"), { *BaseMaterial->GetName() }));
517 Объявляет — ULandscapeMaterialInstanceConstant* MaterialInstance = NewObject<ULandscapeMaterialInstanceConstant>(Outer, MakeUniqueObjectName(Outer, ULandscapeMaterialInstanceConstant::StaticClass(), FName(MICName)));
518 Записывает в MaterialInstance->bEditorToolUsage значение true
519 Вызывает MaterialInstance->SetParentEditorOnly(BaseMaterial)
520 Вызывает MaterialInstance->PostEditChange()
521 Возвращает MaterialInstance
```

<a id="sym-1454315"></a>

## UE::Landscape::CreateLandscapeLayerThumbnailMIC

Source/Runtime/Landscape/Private/LandscapeUtils.cpp, строка 524 · function

```
ULandscapeMaterialInstanceConstant * UE::Landscape::CreateLandscapeLayerThumbnailMIC(FMaterialUpdateContext & MaterialUpdateContext,UMaterialInterface * LandscapeMaterial,FName LayerName)
```

AST · строки 524–562

```
526 Если (!GetDefault<ULandscapeSettings>()->ShouldDisplayTargetLayerThumbnails())
528   Возвращает nullptr
531 Если (LandscapeMaterial == nullptr)
533   Записывает в LandscapeMaterial значение UMaterial::GetDefaultMaterial(MD_Surface)
536 Вызывает FlushRenderingCommands()
538 Объявляет — ULandscapeMaterialInstanceConstant* MaterialInstance = NewObject<ULandscapeMaterialInstanceConstant>(GetTransientPackage());
539 Записывает в MaterialInstance->bIsLayerThumbnail значение true
540 Записывает в MaterialInstance->bMobile значение false
541 Вызывает MaterialInstance->SetParentEditorOnly(LandscapeMaterial, false)
543 Объявляет — FStaticParameterSet StaticParameters;
544 Вызывает MaterialInstance->GetStaticParameterValues(StaticParameters)
547 Вызывает StaticParameters.EditorOnly.TerrainLayerWeightParameters.Add(FStaticTerrainLayerWeightParameter(LayerName, /*InWeightmapIndex = */0))
549 Вызывает MaterialInstance->UpdateStaticPermutation(StaticParameters, &MaterialUpdateContext)
551 Объявляет — static UTexture2D* ThumbnailWeightmap = LoadObject<UTexture2D>(nullptr, TEXT("/Engine/EditorLandscapeResources/LandscapeThumbnailWeightmap.LandscapeThumbnailWeightmap"), nullptr, LOAD_None, nullptr);
552 Объявляет — static UTexture2D* ThumbnailHeightmap = LoadObject<UTexture2D>(nullptr, TEXT("/Engine/EditorLandscapeResources/LandscapeThumbnailHeightmap.LandscapeThumbnailHeightmap"), nullptr, LOAD_None, nullptr);
554 Объявляет — FLinearColor Mask(1.0f, 0.0f, 0.0f, 0.0f);
555 Вызывает MaterialInstance->SetVectorParameterValueEditorOnly(FName(*FString::Printf(TEXT("LayerMask_%s"), *LayerName.ToString())), Mask)
556 Вызывает MaterialInstance->SetTextureParameterValueEditorOnly(FName("Weightmap0"), ThumbnailWeightmap)
557 Вызывает MaterialInstance->SetTextureParameterValueEditorOnly(FName("Heightmap"), ThumbnailHeightmap)
559 Вызывает MaterialInstance->PostEditChange()
561 Возвращает MaterialInstance
```

<a id="sym-1454316"></a>

## UE::Landscape::ConvertTargetLayerNamesToString

Source/Runtime/Landscape/Private/LandscapeUtils.cpp, строка 564 · function

```
FString UE::Landscape::ConvertTargetLayerNamesToString(const TArrayView<const FName> & InTargetLayerNames)
```

AST · строки 564–569

```
566 Объявляет — TArray<FString> TargetLayerStrings;
567 Вызывает Algo::Transform(InTargetLayerNames, TargetLayerStrings, [](FName InTargetLayerName) { return InTargetLayerName.ToString(); })
568 Возвращает *FString::Join(TargetLayerStrings, TEXT(","))
```

<a id="sym-1454317"></a>

## UE::Landscape::ConvertTargetLayerNamesToString::__anonf0a9e8490602

Source/Runtime/Landscape/Private/LandscapeUtils.cpp, строка 567 · function

```
UE::Landscape::ConvertTargetLayerNamesToString::__anonf0a9e8490602(FName InTargetLayerName)
```

Лямбда AST · строки 567–567

```
567 Захват лямбды — []
567 Возвращает InTargetLayerName.ToString()
```

<a id="sym-1454318"></a>

## UE::Landscape::DeleteActors

Source/Runtime/Landscape/Private/LandscapeUtils.cpp, строка 571 · function

```
bool UE::Landscape::DeleteActors(const TArray<AActor * > & InActorsToDelete,UWorld * InWorld,bool bInAllowUI)
```

AST · строки 571–589

```
573 Объявляет — bool bSuccess = true;
574 Вызывает check(Algo::AllOf(InActorsToDelete, [InWorld](AActor* Actor) { return (Actor != nullptr) && (Actor->GetWorld() == InWorld); }))
576 Если (bInAllowUI && GUnrealEd && GUnrealEd->GetSelectedActors() && GUnrealEd->GetSelectedActors()->GetElementSelectionSet())
578   Записывает в bSuccess значение GUnrealEd->DeleteActors(InActorsToDelete, InWorld, GUnrealEd->GetSelectedActors()->GetElementSelectionSet())
580 Иначе
582   Вызывает Algo::ForEach(InActorsToDelete, [InWorld, &bSuccess](AActor* Actor) { bSuccess &= InWorld->DestroyActor(Actor); })
588 Возвращает bSuccess
```

<a id="sym-1454319"></a>

## UE::Landscape::DeleteActors::__anonf0a9e8490702

Source/Runtime/Landscape/Private/LandscapeUtils.cpp, строка 574 · function

```
UE::Landscape::DeleteActors::__anonf0a9e8490702(AActor* Actor)
```

Лямбда AST · строки 574–574

```
574 Захват лямбды — [InWorld]
574 Возвращает (Actor != nullptr) && (Actor->GetWorld() == InWorld)
```

<a id="sym-1454320"></a>

## UE::Landscape::DeleteActors::__anonf0a9e8490802

Source/Runtime/Landscape/Private/LandscapeUtils.cpp, строка 583 · function

```
UE::Landscape::DeleteActors::__anonf0a9e8490802(AActor* Actor)
```

Лямбда AST · строки 583–585

```
582 Захват лямбды — [InWorld, &bSuccess]
584 Обновляет bSuccess операцией &= с InWorld->DestroyActor(Actor)
```

<a id="sym-1454321"></a>

## UE::Landscape::RetrieveTargetLayerNamesFromMaterial

Source/Runtime/Landscape/Private/LandscapeUtils.cpp, строка 591 · function

```
TArray<FName> UE::Landscape::RetrieveTargetLayerNamesFromMaterial(UMaterialInterface * InMaterial,bool bIncludeVisibilityLayer)
```

AST · строки 591–609

```
593 Объявляет — TArray<FName> LayerNames;
594 Если (InMaterial)
596   Объявляет — const FMaterialCachedExpressionData& CachedExpressionData = InMaterial->GetCachedExpressionData();
597   Если (CachedExpressionData.EditorOnlyData)
599     Записывает в LayerNames значение CachedExpressionData.EditorOnlyData->LandscapeLayerNames
601     Объявляет — const FName VisibilityLayerName = (ALandscapeProxy::VisibilityLayer != nullptr) ? ALandscapeProxy::VisibilityLayer->GetLayerName() : FName();
602     Вызывает LayerNames.RemoveAll([bIncludeVisibilityLayer, &VisibilityLayerName](const FName& Name) { return Name.IsNone() || (!bIncludeVisibilityLayer && Name == VisibilityLayerName); })
608 Возвращает LayerNames
```

<a id="sym-1454322"></a>

## UE::Landscape::RetrieveTargetLayerNamesFromMaterial::__anonf0a9e8490902

Source/Runtime/Landscape/Private/LandscapeUtils.cpp, строка 603 · function

```
UE::Landscape::RetrieveTargetLayerNamesFromMaterial::__anonf0a9e8490902(const FName& Name)
```

Лямбда AST · строки 603–605

```
602 Захват лямбды — [bIncludeVisibilityLayer, &VisibilityLayerName]
604 Возвращает Name.IsNone() || (!bIncludeVisibilityLayer && Name == VisibilityLayerName)
```

<a id="sym-1454323"></a>

## UE::Landscape::LandscapeProxySortPredicate

Source/Runtime/Landscape/Private/LandscapeUtils.cpp, строка 613 · function

```
bool UE::Landscape::LandscapeProxySortPredicate(const TWeakObjectPtr<ALandscapeProxy> APtr,const TWeakObjectPtr<ALandscapeProxy> BPtr)
```

AST · строки 613–633

```
615 Объявляет — ALandscapeProxy* A = APtr.Get();
616 Объявляет — ALandscapeProxy* B = BPtr.Get();
619 Если (!A || !B)
621   Возвращает !!B
624 Объявляет — FIntPoint SectionBaseA = A->GetSectionBase();
625 Объявляет — FIntPoint SectionBaseB = B->GetSectionBase();
627 Если (SectionBaseA.X != SectionBaseB.X)
629   Возвращает SectionBaseA.X < SectionBaseB.X
632 Возвращает SectionBaseA.Y < SectionBaseB.Y
```

<a id="sym-1454324"></a>

## UE::Landscape::Grass::ConvertToNamedGrassTypesList

Source/Runtime/Landscape/Private/LandscapeUtils.cpp, строка 643 · function

```
TArray<TPair<FName,TObjectPtr<ULandscapeGrassType>>> UE::Landscape::Grass::ConvertToNamedGrassTypesList(const TMap<FName,TObjectPtr<ULandscapeGrassType>> & InNamedGrassTypes)
```

AST · строки 643–649

```
645 Объявляет — TArray<TPair<FName, TObjectPtr<ULandscapeGrassType>>> LocalNamedGrassTypes;
646 Вызывает LocalNamedGrassTypes.Reserve(InNamedGrassTypes.Num())
647 Вызывает Algo::Transform(InNamedGrassTypes, LocalNamedGrassTypes, [](const TPair<FName, TObjectPtr<ULandscapeGrassType>>& ItPair) { return ItPair; })
648 Возвращает LocalNamedGrassTypes
```

<a id="sym-1454325"></a>

## UE::Landscape::Grass::ConvertToNamedGrassTypesList::__anonf0a9e8490a02

Source/Runtime/Landscape/Private/LandscapeUtils.cpp, строка 647 · function

```
UE::Landscape::Grass::ConvertToNamedGrassTypesList::__anonf0a9e8490a02(const TPair<FName, TObjectPtr<ULandscapeGrassType>>& ItPair)
```

Лямбда AST · строки 647–647

```
647 Захват лямбды — []
647 Возвращает ItPair
```

<a id="sym-1454326"></a>

## UE::Landscape::Grass::FilterValidNamedGrassTypes

Source/Runtime/Landscape/Private/LandscapeUtils.cpp, строка 651 · function

```
TMap<FName,TObjectPtr<ULandscapeGrassType>> UE::Landscape::Grass::FilterValidNamedGrassTypes(const TMap<FName,TObjectPtr<ULandscapeGrassType>> & InNamedGrassTypes)
```

AST · строки 651–663

```
653 Объявляет — TMap<FName, TObjectPtr<ULandscapeGrassType>> ValidNamedGrassTypes;
654 Вызывает ValidNamedGrassTypes.Reserve(InNamedGrassTypes.Num())
655 Перебор — for (const TPair<FName, TObjectPtr<ULandscapeGrassType>>& ItPair : InNamedGrassTypes)
657   Если (!ItPair.Key.IsNone() && (ItPair.Value != nullptr))
659     Вызывает ValidNamedGrassTypes.Add(ItPair)
662 Возвращает ValidNamedGrassTypes
```

<a id="sym-1454327"></a>

## UE::Landscape::Private::DoesPlatformSupportEditLayers

Source/Runtime/Landscape/Private/LandscapeUtilsPrivate.cpp, строка 25 · function

```
bool UE::Landscape::Private::DoesPlatformSupportEditLayers(EShaderPlatform InShaderPlatform)
```

AST · строки 25–31

```
28 Возвращает IsFeatureLevelSupported(InShaderPlatform, ERHIFeatureLevel::SM5) && !IsConsolePlatform(InShaderPlatform) && !IsMobilePlatform(InShaderPlatform)
```

<a id="sym-1454328"></a>

## UE::Landscape::Private::ComputeMaxDeltasOffsetForMip

Source/Runtime/Landscape/Private/LandscapeUtilsPrivate.cpp, строка 33 · function

```
int32 UE::Landscape::Private::ComputeMaxDeltasOffsetForMip(int32 InMipIndex,int32 InNumRelevantMips)
```

AST · строки 33–41

```
35 Объявляет — int32 Offset = 0;
36 Цикл — for (int32 X = 0; X < InMipIndex; ++X)
38   Обновляет Offset операцией += с InNumRelevantMips - 1 - X
40 Возвращает Offset
```

<a id="sym-1454329"></a>

## UE::Landscape::Private::ComputeMaxDeltasCountForMip

Source/Runtime/Landscape/Private/LandscapeUtilsPrivate.cpp, строка 43 · function

```
int32 UE::Landscape::Private::ComputeMaxDeltasCountForMip(int32 InMipIndex,int32 InNumRelevantMips)
```

AST · строки 43–46

```
45 Возвращает InNumRelevantMips - 1 - InMipIndex
```

<a id="sym-1454330"></a>

## UE::Landscape::Private::ComputeMipToMipMaxDeltasIndex

Source/Runtime/Landscape/Private/LandscapeUtilsPrivate.cpp, строка 48 · function

```
int32 UE::Landscape::Private::ComputeMipToMipMaxDeltasIndex(int32 InSourceMipIndex,int32 InDestinationMipIndex,int32 InNumRelevantMips)
```

AST · строки 48–53

```
50 Вызывает check((InSourceMipIndex >= 0) && (InSourceMipIndex < InNumRelevantMips))
51 Вызывает check((InDestinationMipIndex > InSourceMipIndex) && (InDestinationMipIndex < InNumRelevantMips))
52 Возвращает ComputeMaxDeltasOffsetForMip(InSourceMipIndex, InNumRelevantMips) + InDestinationMipIndex - InSourceMipIndex - 1
```

<a id="sym-1454331"></a>

## UE::Landscape::Private::ComputeMipToMipMaxDeltasCount

Source/Runtime/Landscape/Private/LandscapeUtilsPrivate.cpp, строка 55 · function

```
int32 UE::Landscape::Private::ComputeMipToMipMaxDeltasCount(int32 InNumRelevantMips)
```

AST · строки 55–63

```
57 Объявляет — int32 Count = 0;
58 Цикл — for (int32 MipIndex = 0; MipIndex < InNumRelevantMips - 1; ++MipIndex)
60   Обновляет Count операцией += с InNumRelevantMips - 1 - MipIndex
62 Возвращает Count
```

<a id="sym-1454332"></a>

## UE::Landscape::Private::IsMobileWeightmapTextureArrayEnabled

Source/Runtime/Landscape/Private/LandscapeUtilsPrivate.cpp, строка 74 · function

```
bool UE::Landscape::Private::IsMobileWeightmapTextureArrayEnabled()
```

Результат определяет оператор != для левого операнда LandscapeMobileWeightTextureArray и правого операнда 0.

AST · строки 74–77

```
76 Возвращает LandscapeMobileWeightTextureArray != 0
```

<a id="sym-1454333"></a>

## UE::Landscape::Private::UseWeightmapTextureArray

Source/Runtime/Landscape/Private/LandscapeUtilsPrivate.cpp, строка 79 · function

```
bool UE::Landscape::Private::UseWeightmapTextureArray(EShaderPlatform InPlatform)
```

AST · строки 79–82

```
81 Возвращает IsMobilePlatform(InPlatform) && (LandscapeMobileWeightTextureArray != 0)
```

<a id="sym-1454334"></a>

## UE::Landscape::Private::CreateLandscapeComponentLayerDataDuplicate

Source/Runtime/Landscape/Private/LandscapeUtilsPrivate.cpp, строка 84 · function

```
void UE::Landscape::Private::CreateLandscapeComponentLayerDataDuplicate(const FLandscapeLayerComponentData & InSourceComponentData,FLandscapeLayerComponentData & OutDestComponentData)
```

AST · строки 84–101

```
87 Записывает в OutDestComponentData.HeightmapData.Texture значение DuplicateObject(InSourceComponentData.HeightmapData.Texture, InSourceComponentData.HeightmapData.Texture->GetOuter())
88 Вызывает OutDestComponentData.HeightmapData.Texture->PostEditChange()
91 Вызывает OutDestComponentData.WeightmapData.Textures.Reset(InSourceComponentData.WeightmapData.Textures.Num())
92 Перебор — for (TObjectPtr<UTexture2D> Texture : InSourceComponentData.WeightmapData.Textures)
94   Объявляет — TObjectPtr<UTexture2D> WeightmapTextureCopy = DuplicateObject(Texture, Texture->GetOuter());
95   Вызывает WeightmapTextureCopy->PostEditChange()
96   Вызывает OutDestComponentData.WeightmapData.Textures.Add(WeightmapTextureCopy)
100 Записывает в OutDestComponentData.WeightmapData.LayerAllocations значение InSourceComponentData.WeightmapData.LayerAllocations
```

<a id="sym-1454335"></a>

## UE::Landscape::Private::FLandscapeComponent2DIndexerKeyFuncs::GetKey

Source/Runtime/Landscape/Private/LandscapeUtilsPrivate.cpp, строка 105 · function

```
FIntPoint UE::Landscape::Private::FLandscapeComponent2DIndexerKeyFuncs::GetKey(ULandscapeComponent * InComponent)
```

Возвращает результат InComponent->GetComponentKey без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает InComponent->GetComponentKey()
```

<a id="sym-1454336"></a>

## UE::Landscape::Private::CreateLandscapeComponent2DIndexer

Source/Runtime/Landscape/Private/LandscapeUtilsPrivate.cpp, строка 110 · function

```
FLandscapeComponent2DIndexer UE::Landscape::Private::CreateLandscapeComponent2DIndexer(const ULandscapeInfo * InInfo)
```

AST · строки 110–115

```
112 Объявляет — TArray<ULandscapeComponent*> AllValidComponents;
113 Вызывает InInfo->XYtoComponentMap.GenerateValueArray(AllValidComponents)
114 Возвращает FLandscapeComponent2DIndexer(AllValidComponents)
```

<a id="sym-1454337"></a>

## UE::Landscape::Private::BlitRGChannelsToSingleTmpl

Source/Runtime/Landscape/Private/LandscapeUtilsPrivate.cpp, строка 118 · function

```
int32 UE::Landscape::Private::BlitRGChannelsToSingleTmpl(DestType * DestBuffer,const FBlitBuffer2DDesc & Dest,uint32 * SrcBuffer,const FBlitBuffer2DDesc & Src,FIntRect ClipRect,ConvertFromColorType ConvertFromColor)
```

AST · строки 118–160

```
120 Вызывает check(Dest.Rect.Height() * Dest.Stride <= Dest.BufferSize)
121 Вызывает check(Src.Rect.Height() * Src.Stride <= Src.BufferSize)
122 Объявляет — FIntRect BlitRect = Dest.Rect;
123 Вызывает BlitRect.Clip(Src.Rect)
124 Вызывает BlitRect.Clip(ClipRect)
125 Если (BlitRect.Area() <= 0)
127   Возвращает 0
130 Объявляет — FIntPoint ReadOffset = BlitRect.Min - Src.Rect.Min;
131 Объявляет — FIntPoint WriteOffset = BlitRect.Min - Dest.Rect.Min;
132 Объявляет — FIntPoint BlitSize = BlitRect.Size();
134 Цикл — for (int32 Y = BlitRect.Min.Y; Y < BlitRect.Max.Y; ++Y)
137   Объявляет — int32 SrcY = Y - Src.Rect.Min.Y;
138   Объявляет — uint32* Read = SrcBuffer + (SrcY * Src.Stride) + ReadOffset.X;
139   Объявляет — uint32* ReadEnd = Read + BlitSize.X;
140   Объявляет — int32 DestY = Y - Dest.Rect.Min.Y;
141   Объявляет — DestType* Write = DestBuffer + (DestY * Dest.Stride) + WriteOffset.X;
142   Объявляет — DestType* WriteEnd = Write + BlitSize.X;
144   Вызывает check(Read >= SrcBuffer)
145   Вызывает check(ReadEnd <= SrcBuffer + Src.BufferSize)
146   Вызывает check(Read <= ReadEnd)
147   Вызывает check(Write >= DestBuffer)
148   Вызывает check(WriteEnd <= DestBuffer + Dest.BufferSize)
149   Вызывает check(Write <= WriteEnd)
151   Цикл — for (; Read < ReadEnd && Write < WriteEnd; ++Read, ++Write)
153     Объявляет — FColor Color(*Read);
154     Объявляет — DestType Value = ConvertFromColor(Color);
155     Записывает в *Write значение Value
157   Вызывает check(Read == ReadEnd && Write == WriteEnd)
159 Возвращает BlitRect.Area()
```

<a id="sym-1454338"></a>

## UE::Landscape::Private::BlitHeightChannelsToUint16

Source/Runtime/Landscape/Private/LandscapeUtilsPrivate.cpp, строка 163 · function

```
int32 UE::Landscape::Private::BlitHeightChannelsToUint16(uint16 * DestBuffer,const FBlitBuffer2DDesc & Dest,uint32 * SrcBuffer,const FBlitBuffer2DDesc & Src,FIntRect ClipRect)
```

AST · строки 163–169

```
166 Объявляет — auto GetHeight = [](const FColor& HeightAndNormal) { return (static_cast<uint16>(HeightAndNormal.R) << 8) | static_cast<uint16>(HeightAndNormal.G); };
168 Возвращает BlitRGChannelsToSingleTmpl(DestBuffer, Dest, SrcBuffer, Src, ClipRect, GetHeight)
```

<a id="sym-1454339"></a>

## UE::Landscape::Private::BlitHeightChannelsToUint16::__anon0df31c640102

Source/Runtime/Landscape/Private/LandscapeUtilsPrivate.cpp, строка 166 · function

```
UE::Landscape::Private::BlitHeightChannelsToUint16::__anon0df31c640102(const FColor& HeightAndNormal)
```

Лямбда AST · строки 166–166

```
166 Захват лямбды — []
166 Возвращает (static_cast<uint16>(HeightAndNormal.R) << 8) | static_cast<uint16>(HeightAndNormal.G)
```

<a id="sym-1454340"></a>

## UE::Landscape::Private::BlitWeightChannelsToUint8

Source/Runtime/Landscape/Private/LandscapeUtilsPrivate.cpp, строка 171 · function

```
int32 UE::Landscape::Private::BlitWeightChannelsToUint8(uint8 * DestBuffer,const FBlitBuffer2DDesc & Dest,uint32 * SrcBuffer,const FBlitBuffer2DDesc & Src,FIntRect ClipRect)
```

AST · строки 171–183

```
174 Объявляет — auto GetWeight = [](const FColor& HeightAndNormal) { uint32 Weight = (static_cast<uint16>(HeightAndNormal.R) << 8) | static_cast<uint16>(HeightAndNormal.G); Weight = Weight * 255 / 65535; check(Weight <= 255); return static_cast<uint8>(Weight); };
182 Возвращает BlitRGChannelsToSingleTmpl(DestBuffer, Dest, SrcBuffer, Src, ClipRect, GetWeight)
```

<a id="sym-1454341"></a>

## UE::Landscape::Private::BlitWeightChannelsToUint8::__anon0df31c640202

Source/Runtime/Landscape/Private/LandscapeUtilsPrivate.cpp, строка 175 · function

```
UE::Landscape::Private::BlitWeightChannelsToUint8::__anon0df31c640202(const FColor& HeightAndNormal)
```

Лямбда AST · строки 175–180

```
174 Захват лямбды — []
176 Объявляет — uint32 Weight = (static_cast<uint16>(HeightAndNormal.R) << 8) | static_cast<uint16>(HeightAndNormal.G);
177 Записывает в Weight значение Weight * 255 / 65535
178 Вызывает check(Weight <= 255)
179 Возвращает static_cast<uint8>(Weight)
```

<a id="sym-1454342"></a>

## UE::Landscape::Private::SubmitGPUCommands

Source/Runtime/Landscape/Private/LandscapeUtilsPrivate.cpp, строка 185 · function

```
void UE::Landscape::Private::SubmitGPUCommands(bool bBlockUntilRTComplete,bool bBlockRTUntilGPUComplete)
```

AST · строки 185–220

```
187 Объявляет — FEvent* ResultsReadyEvent = nullptr;
188 Если (bBlockUntilRTComplete)
190   Записывает в ResultsReadyEvent значение FPlatformProcess::GetSynchEventFromPool(true)
193 Вызывает ENQUEUE_RENDER_COMMAND(FFlushResourcesCommand)( [ResultsReadyEvent, bBlockRTUntilGPUComplete](FRHICommandListImmediate& RHICmdList) { constexpr bool bFlushResources = true; RHICmdList.SubmitAndBlockUntilGPUIdle(bFlushResources); if (ResultsReadyEvent) { if (bBlockRTUntilGPUComplete) { // Block render thread waiting for GPU to complete. Note this can be very expensive on some platforms. RHICmdList.SubmitAndBlockUntilGPUIdle(); } ResultsReadyEvent->Trigger(); } })
211 Если (ResultsReadyEvent)
214   Вызывает ResultsReadyEvent->Wait()
215   Вызывает ResultsReadyEvent->Reset()
216   Вызывает FPlatformProcess::ReturnSynchEventToPool(ResultsReadyEvent)
219 Завершает вызов без значения
```

<a id="sym-1454343"></a>

## UE::Landscape::Private::SubmitGPUCommands::__anon0df31c640302

Source/Runtime/Landscape/Private/LandscapeUtilsPrivate.cpp, строка 195 · function

```
UE::Landscape::Private::SubmitGPUCommands::__anon0df31c640302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 195–209

```
194 Захват лямбды — [ResultsReadyEvent, bBlockRTUntilGPUComplete]
196 Объявляет — constexpr bool bFlushResources = true;
197 Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle(bFlushResources)
199 Если (ResultsReadyEvent)
201   Если (bBlockRTUntilGPUComplete)
204     Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle()
207   Вызывает ResultsReadyEvent->Trigger()
```

<a id="sym-1454344"></a>

## UE::Landscape::Grass::Private::ComputeNamedGrassTypesHash

Source/Runtime/Landscape/Private/LandscapeUtilsPrivate.cpp, строка 230 · function

```
uint32 UE::Landscape::Grass::Private::ComputeNamedGrassTypesHash(const TMap<FName,TObjectPtr<ULandscapeGrassType>> & InNamedGrassTypes)
```

AST · строки 230–251

```
232 Объявляет — uint32 Hash = 0;
235 Объявляет — TMap<FName, TObjectPtr<ULandscapeGrassType>> ValidNamedGrassTypes = FilterValidNamedGrassTypes(InNamedGrassTypes);
237 Объявляет — const TArray<TPair<FName, TObjectPtr<ULandscapeGrassType>>> SortedNamedGrassTypes = ConvertToNamedGrassTypesList(ValidNamedGrassTypes);
239 Вызывает Algo::SortBy(SortedNamedGrassTypes, &TPair<FName, TObjectPtr<ULandscapeGrassType>>::Key, FNameLexicalLess())
242 Перебор — for (const TPair<FName, TObjectPtr<ULandscapeGrassType>>& ItPair : SortedNamedGrassTypes)
244   Вызывает check(!ItPair.Key.IsNone() && (ItPair.Value != nullptr))
246   Записывает в Hash значение FCrc::TypeCrc32(GetTypeHash(ItPair.Key.ToString().ToLower()), Hash)
247   Записывает в Hash значение FCrc::TypeCrc32(ItPair.Value->StateHash, Hash)
250 Возвращает Hash
```

<a id="sym-1454345"></a>

## UE::Landscape::Private::ComputeMaxDeltasOffsetForMip

Source/Runtime/Landscape/Private/LandscapeUtilsPrivate.h, строка 17 · prototype

```
int32 UE::Landscape::Private::ComputeMaxDeltasOffsetForMip(int32 InMipIndex,int32 InNumRelevantMips)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454328)

<a id="sym-1454346"></a>

## UE::Landscape::Private::ComputeMaxDeltasCountForMip

Source/Runtime/Landscape/Private/LandscapeUtilsPrivate.h, строка 18 · prototype

```
int32 UE::Landscape::Private::ComputeMaxDeltasCountForMip(int32 InMipIndex,int32 InNumRelevantMips)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454329)

<a id="sym-1454347"></a>

## UE::Landscape::Private::ComputeMipToMipMaxDeltasIndex

Source/Runtime/Landscape/Private/LandscapeUtilsPrivate.h, строка 19 · prototype

```
int32 UE::Landscape::Private::ComputeMipToMipMaxDeltasIndex(int32 InSourceMipIndex,int32 InDestinationMipIndex,int32 InNumRelevantMips)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454330)

<a id="sym-1454348"></a>

## UE::Landscape::Private::ComputeMipToMipMaxDeltasCount

Source/Runtime/Landscape/Private/LandscapeUtilsPrivate.h, строка 20 · prototype

```
int32 UE::Landscape::Private::ComputeMipToMipMaxDeltasCount(int32 InNumRelevantMips)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454331)

<a id="sym-1454349"></a>

## UE::Landscape::Private::UseWeightmapTextureArray

Source/Runtime/Landscape/Private/LandscapeUtilsPrivate.h, строка 24 · prototype

```
bool UE::Landscape::Private::UseWeightmapTextureArray(EShaderPlatform InPlatform)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454333)

Комментарий исходника

```
Returns true if InPlatform is a mobile platform and the Landscape.MobileWeightTextureArray CVar set
```

<a id="sym-1454350"></a>

## UE::Landscape::Private::IsMobileWeightmapTextureArrayEnabled

Source/Runtime/Landscape/Private/LandscapeUtilsPrivate.h, строка 27 · prototype

```
bool UE::Landscape::Private::IsMobileWeightmapTextureArrayEnabled()
```

[Разбор связанной реализации](symbols-1455.md#sym-1454332)

Комментарий исходника

```
Check if Landscape.MobileWeightTextureArray CVar set and we should attempt to use texture arrays for weight maps on mobile platforms
```

<a id="sym-1454351"></a>

## UE::Landscape::Private::CreateLandscapeComponentLayerDataDuplicate

Source/Runtime/Landscape/Private/LandscapeUtilsPrivate.h, строка 29 · prototype

```
void UE::Landscape::Private::CreateLandscapeComponentLayerDataDuplicate(const FLandscapeLayerComponentData & InSourceComponentData,FLandscapeLayerComponentData & OutDestComponentData)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454334)

<a id="sym-1454352"></a>

## UE::Landscape::Private::T2DIndexer::T2DIndexer

Source/Runtime/Landscape/Private/LandscapeUtilsPrivate.h, строка 41 · function

```
UE::Landscape::Private::T2DIndexer::T2DIndexer(TConstArrayView<ValueType> InValues)
```

AST · строки 41–72

```
43 Объявляет — FIntRect MinMaxKeys(FIntPoint(MAX_int32, MAX_int32), FIntPoint(MIN_int32, MIN_int32));
45 Объявляет — TArray<FIntPoint> AllKeys;
46 Объявляет — const int32 NumValues = InValues.Num();
47 Вызывает AllKeys.AddDefaulted(NumValues)
50 Цикл — for (int32 Index = 0; Index < NumValues; ++Index)
52   Объявляет — const ValueType& Value = InValues[Index];
53   Объявляет — FIntPoint Key = KeyFuncs::GetKey(Value);
54   Записывает в AllKeys[Index] значение Key
55   Вызывает MinMaxKeys.Include(Key)
57 Если (!AllKeys.IsEmpty())
59   Записывает в KeyExclusiveBounds значение FIntRect(MinMaxKeys.Min, MinMaxKeys.Max + 1)
63 Объявляет — int32 NumEntries = KeyExclusiveBounds.Area();
64 Вызывает AllValues.AddDefaulted(NumEntries)
65 Вызывает ValidValueBitIndices.Init(false, NumEntries)
66 Цикл — for (int32 Index = 0; Index < NumValues; ++Index)
68   Объявляет — int32 ValueIndex = GetValueIndexForKey(AllKeys[Index]);
69   Записывает в AllValues[ValueIndex] значение InValues[Index]
70   Записывает в ValidValueBitIndices[ValueIndex] значение true
```

<a id="sym-1454353"></a>

## UE::Landscape::Private::T2DIndexer::~T2DIndexer

Source/Runtime/Landscape/Private/LandscapeUtilsPrivate.h, строка 73 · prototype

```
UE::Landscape::Private::T2DIndexer::~T2DIndexer()
```

Явное объявление · строки 73–73

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1454354"></a>

## UE::Landscape::Private::T2DIndexer::T2DIndexer

Source/Runtime/Landscape/Private/LandscapeUtilsPrivate.h, строка 74 · prototype

```
UE::Landscape::Private::T2DIndexer::T2DIndexer(const T2DIndexer & Other)
```

Явное объявление · строки 74–74

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1454355"></a>

## UE::Landscape::Private::T2DIndexer::T2DIndexer

Source/Runtime/Landscape/Private/LandscapeUtilsPrivate.h, строка 75 · prototype

```
UE::Landscape::Private::T2DIndexer::T2DIndexer(T2DIndexer && Other)
```

Явное объявление · строки 75–75

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1454356"></a>

## UE::Landscape::Private::T2DIndexer::operator =

Source/Runtime/Landscape/Private/LandscapeUtilsPrivate.h, строка 76 · prototype

```
T2DIndexer & UE::Landscape::Private::T2DIndexer::operator =(const T2DIndexer & Other)
```

Явное объявление · строки 76–76

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1454357"></a>

## UE::Landscape::Private::T2DIndexer::operator =

Source/Runtime/Landscape/Private/LandscapeUtilsPrivate.h, строка 77 · prototype

```
T2DIndexer & UE::Landscape::Private::T2DIndexer::operator =(T2DIndexer && Other)
```

Явное объявление · строки 77–77

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1454358"></a>

## UE::Landscape::Private::T2DIndexer::IsValidKey

Source/Runtime/Landscape/Private/LandscapeUtilsPrivate.h, строка 79 · function

```
bool UE::Landscape::Private::T2DIndexer::IsValidKey(const FIntPoint & InKey) const
```

Возвращает результат KeyExclusiveBounds.Contains с аргументами InKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает KeyExclusiveBounds.Contains(InKey)
```

<a id="sym-1454359"></a>

## UE::Landscape::Private::T2DIndexer::IsValidValueIndex

Source/Runtime/Landscape/Private/LandscapeUtilsPrivate.h, строка 84 · function

```
bool UE::Landscape::Private::T2DIndexer::IsValidValueIndex(int32 InIndex) const
```

Возвращает результат AllValues.IsValidIndex с аргументами InIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает AllValues.IsValidIndex(InIndex)
```

<a id="sym-1454360"></a>

## UE::Landscape::Private::T2DIndexer::GetValueForKey

Source/Runtime/Landscape/Private/LandscapeUtilsPrivate.h, строка 89 · function

```
ValueType & UE::Landscape::Private::T2DIndexer::GetValueForKey(const FIntPoint & InKey) const
```

Границы Ctags · строки 89–92

```
91 Возвращает AllValues[GetValueIndexForKey(InKey)]
```

<a id="sym-1454361"></a>

## UE::Landscape::Private::T2DIndexer::GetValueForKeySafe

Source/Runtime/Landscape/Private/LandscapeUtilsPrivate.h, строка 94 · function

```
ValueType & UE::Landscape::Private::T2DIndexer::GetValueForKeySafe(const FIntPoint & InKey) const
```

Границы Ctags · строки 94–97

```
96 Возвращает IsValidKey(InKey) ? AllValues[GetValueIndexForKey(InKey)] : nullptr
```

<a id="sym-1454362"></a>

## UE::Landscape::Private::T2DIndexer::GetValueForKeyChecked

Source/Runtime/Landscape/Private/LandscapeUtilsPrivate.h, строка 99 · function

```
ValueType & UE::Landscape::Private::T2DIndexer::GetValueForKeyChecked(const FIntPoint & InKey) const
```

Границы Ctags · строки 99–103

```
101 Вызывает check(IsValidKey(InKey))
102 Возвращает AllValues[GetValueIndexForKey(InKey)]
```

<a id="sym-1454363"></a>

## UE::Landscape::Private::T2DIndexer::GetValueIndexForKey

Source/Runtime/Landscape/Private/LandscapeUtilsPrivate.h, строка 105 · function

```
int32 UE::Landscape::Private::T2DIndexer::GetValueIndexForKey(const FIntPoint & InKey) const
```

AST · строки 105–109

```
107 Объявляет — FIntPoint RelativeKey = InKey - KeyExclusiveBounds.Min;
108 Возвращает RelativeKey.Y * KeyExclusiveBounds.Width() + RelativeKey.X
```

<a id="sym-1454364"></a>

## UE::Landscape::Private::T2DIndexer::GetValueIndexForKeySafe

Source/Runtime/Landscape/Private/LandscapeUtilsPrivate.h, строка 111 · function

```
int32 UE::Landscape::Private::T2DIndexer::GetValueIndexForKeySafe(const FIntPoint & InKey) const
```

AST · строки 111–114

```
113 Возвращает IsValidKey(InKey) ? GetValueIndexForKey(InKey) : INDEX_NONE
```

<a id="sym-1454365"></a>

## UE::Landscape::Private::T2DIndexer::GetValueIndexForKeyChecked

Source/Runtime/Landscape/Private/LandscapeUtilsPrivate.h, строка 116 · function

```
int32 UE::Landscape::Private::T2DIndexer::GetValueIndexForKeyChecked(const FIntPoint & InKey) const
```

AST · строки 116–120

```
118 Вызывает check(IsValidKey(InKey))
119 Возвращает GetValueIndexForKey(InKey)
```

<a id="sym-1454366"></a>

## UE::Landscape::Private::T2DIndexer::GetValueKeyForIndex

Source/Runtime/Landscape/Private/LandscapeUtilsPrivate.h, строка 122 · function

```
FIntPoint UE::Landscape::Private::T2DIndexer::GetValueKeyForIndex(int32 InIndex) const
```

AST · строки 122–126

```
124 Объявляет — const int32 Stride = KeyExclusiveBounds.Width();
125 Возвращает KeyExclusiveBounds.Min + FIntPoint(InIndex % Stride, InIndex / Stride)
```

<a id="sym-1454367"></a>

## UE::Landscape::Private::T2DIndexer::GetValueKeyForIndexSafe

Source/Runtime/Landscape/Private/LandscapeUtilsPrivate.h, строка 128 · function

```
FIntPoint UE::Landscape::Private::T2DIndexer::GetValueKeyForIndexSafe(int32 InIndex) const
```

AST · строки 128–131

```
130 Возвращает IsValidValueIndex(InIndex) ? GetValueKeyForIndex(InIndex) : FIntPoint::NoneValue
```

<a id="sym-1454368"></a>

## UE::Landscape::Private::T2DIndexer::GetValueKeyForIndexChecked

Source/Runtime/Landscape/Private/LandscapeUtilsPrivate.h, строка 133 · function

```
FIntPoint UE::Landscape::Private::T2DIndexer::GetValueKeyForIndexChecked(int32 InIndex) const
```

AST · строки 133–137

```
135 Вызывает check(IsValidValueIndex(InIndex))
136 Возвращает GetValueKeyForIndex(InIndex)
```

<a id="sym-1454369"></a>

## UE::Landscape::Private::T2DIndexer::GetValueIndex

Source/Runtime/Landscape/Private/LandscapeUtilsPrivate.h, строка 139 · function

```
int32 UE::Landscape::Private::T2DIndexer::GetValueIndex(const ValueType & InValue) const
```

AST · строки 139–142

```
141 Возвращает GetValueIndexForKey(KeyFuncs::GetKey(InValue))
```

<a id="sym-1454370"></a>

## UE::Landscape::Private::T2DIndexer::GetValueIndexSafe

Source/Runtime/Landscape/Private/LandscapeUtilsPrivate.h, строка 144 · function

```
int32 UE::Landscape::Private::T2DIndexer::GetValueIndexSafe(const ValueType & InValue) const
```

AST · строки 144–147

```
146 Возвращает GetValueIndexForKeySafe(KeyFuncs::GetKey(InValue))
```

<a id="sym-1454371"></a>

## UE::Landscape::Private::T2DIndexer::GetValueIndexChecked

Source/Runtime/Landscape/Private/LandscapeUtilsPrivate.h, строка 149 · function

```
int32 UE::Landscape::Private::T2DIndexer::GetValueIndexChecked(const ValueType & InValue) const
```

AST · строки 149–152

```
151 Возвращает GetValueIndexForKeyChecked(KeyFuncs::GetKey(InValue))
```

<a id="sym-1454372"></a>

## UE::Landscape::Private::T2DIndexer::IsValidValue

Source/Runtime/Landscape/Private/LandscapeUtilsPrivate.h, строка 154 · function

```
bool UE::Landscape::Private::T2DIndexer::IsValidValue(const FIntPoint & InKey) const
```

AST · строки 154–157

```
156 Возвращает ValidValueBitIndices[GetValueIndexForKey(InKey)]
```

<a id="sym-1454373"></a>

## UE::Landscape::Private::T2DIndexer::IsValidValueSafe

Source/Runtime/Landscape/Private/LandscapeUtilsPrivate.h, строка 159 · function

```
bool UE::Landscape::Private::T2DIndexer::IsValidValueSafe(const FIntPoint & InKey) const
```

AST · строки 159–162

```
161 Возвращает IsValidKey(InKey) ? ValidValueBitIndices[GetValueIndexForKey(InKey)] : false
```

<a id="sym-1454374"></a>

## UE::Landscape::Private::T2DIndexer::IsValidValueChecked

Source/Runtime/Landscape/Private/LandscapeUtilsPrivate.h, строка 164 · function

```
bool UE::Landscape::Private::T2DIndexer::IsValidValueChecked(const FIntPoint & InKey) const
```

AST · строки 164–168

```
166 Вызывает check(IsValidKey(InKey))
167 Возвращает ValidValueBitIndices[GetValueIndexForKey(InKey)]
```

<a id="sym-1454375"></a>

## UE::Landscape::Private::T2DIndexer::HasValidValueInBounds

Source/Runtime/Landscape/Private/LandscapeUtilsPrivate.h, строка 170 · function

```
bool UE::Landscape::Private::T2DIndexer::HasValidValueInBounds(const FIntRect & InBounds,bool bInInclusiveBounds)
```

AST · строки 170–197

```
172 Объявляет — FIntRect LocalBounds = InBounds;
174 Если (bInInclusiveBounds)
176   Обновляет LocalBounds.Max операцией += с FIntPoint(1, 1)
179 Вызывает LocalBounds.Clip(KeyExclusiveBounds)
180 Если (LocalBounds.Area() <= 0)
182   Возвращает false
185 Цикл — for (int32 Y = LocalBounds.Min.Y; (Y < LocalBounds.Max.Y); ++Y)
187   Цикл — for (int32 X = LocalBounds.Min.X; (X < LocalBounds.Max.X); ++X)
189     Если (IsValidValue(FIntPoint(X, Y)))
191       Возвращает true
196 Возвращает false
```

<a id="sym-1454376"></a>

## UE::Landscape::Private::T2DIndexer::GetValidValueBitIndicesInBounds

Source/Runtime/Landscape/Private/LandscapeUtilsPrivate.h, строка 199 · function

```
TBitArray<> UE::Landscape::Private::T2DIndexer::GetValidValueBitIndicesInBounds(const FIntRect & InBounds,bool bInInclusiveBounds)
```

AST · строки 199–226

```
201 Объявляет — TBitArray<> Result(false, ValidValueBitIndices.Num());
203 Объявляет — FIntRect LocalBounds = InBounds;
205 Если (bInInclusiveBounds)
207   Обновляет LocalBounds.Max операцией += с FIntPoint(1, 1)
210 Вызывает LocalBounds.Clip(KeyExclusiveBounds)
211 Если (LocalBounds.Area() <= 0)
213   Возвращает Result
216 Цикл — for (int32 Y = LocalBounds.Min.Y; (Y < LocalBounds.Max.Y); ++Y)
218   Цикл — for (int32 X = LocalBounds.Min.X; (X < LocalBounds.Max.X); ++X)
220     Объявляет — int32 ValueIndex = GetValueIndexForKey(FIntPoint(X, Y));
221     Записывает в Result[ValueIndex] значение ValidValueBitIndices[ValueIndex]
225 Возвращает Result
```

<a id="sym-1454377"></a>

## UE::Landscape::Private::T2DIndexer::GetValidValuesForBitIndices

Source/Runtime/Landscape/Private/LandscapeUtilsPrivate.h, строка 228 · function

```
TArray<ValueType> UE::Landscape::Private::T2DIndexer::GetValidValuesForBitIndices(const TBitArray<> & InBitIndices)
```

AST · строки 228–241

```
231 Вызывает check(InBitIndices.Num() == ValidValueBitIndices.Num())
232 Объявляет — TBitArray<> LocalBitIndices = TBitArray<>::BitwiseAND(ValidValueBitIndices, InBitIndices, EBitwiseOperatorFlags::MinSize);
234 Объявляет — TArray<ValueType> Result;
235 Вызывает Result.Reserve(InBitIndices.CountSetBits())
236 Цикл — for (TConstSetBitIterator It(LocalBitIndices); It; ++It)
238   Вызывает Result.Add(AllValues[It.GetIndex()])
240 Возвращает Result
```

<a id="sym-1454378"></a>

## UE::Landscape::Private::T2DIndexer::GetValidValuesBoundsForBitIndices

Source/Runtime/Landscape/Private/LandscapeUtilsPrivate.h, строка 243 · function

```
FIntRect UE::Landscape::Private::T2DIndexer::GetValidValuesBoundsForBitIndices(const TBitArray<> & InBitIndices,bool bInInclusiveBounds)
```

AST · строки 243–287

```
246 Вызывает check(InBitIndices.Num() == ValidValueBitIndices.Num())
247 Объявляет — TBitArray<> LocalBitIndices = TBitArray<>::BitwiseAND(ValidValueBitIndices, InBitIndices, EBitwiseOperatorFlags::MinSize);
248 Если (LocalBitIndices.IsEmpty())
250   Возвращает FIntRect()
253 Объявляет — const int32 FirstSetBitIndex = InBitIndices.Find(true);
254 Объявляет — const int32 LastSetBitIndex = InBitIndices.FindLast(true);
255 Если (FirstSetBitIndex == INDEX_NONE)
257   Вызывает check(LastSetBitIndex == INDEX_NONE)
258   Возвращает FIntRect()
261 Объявляет — bool bIsValid = false;
262 Объявляет — const int32 Stride = KeyExclusiveBounds.Width();
263 Объявляет — FIntRect Bounds(FIntPoint(MAX_int32, MAX_int32), FIntPoint(MIN_int32, MIN_int32));
264 Объявляет — const int32 YMax = FMath::DivideAndRoundDown(LastSetBitIndex, Stride) + 1;
265 Цикл — for (int32 Y = FirstSetBitIndex / Stride; Y < YMax; ++Y)
267   Объявляет — const int32 LineFirstSetBitIndex = LocalBitIndices.FindFrom(true, Y * Stride);
268   Если (LineFirstSetBitIndex != INDEX_NONE)
270     Объявляет — const int32 LineLastSetBitIndex = LocalBitIndices.FindLastFrom(true, (Y + 1) * Stride - 1);
271     Вызывает check(LineLastSetBitIndex != INDEX_NONE)
272     Объявляет — FIntPoint LineMinKey = GetValueKeyForIndex(LineFirstSetBitIndex);
273     Объявляет — FIntPoint LineMaxKey = GetValueKeyForIndex(LineLastSetBitIndex);
274     Записывает в Bounds.Min значение Bounds.Min.ComponentMin(LineMinKey)
275     Записывает в Bounds.Max значение Bounds.Max.ComponentMax(LineMaxKey)
276     Записывает в bIsValid значение true
280 Если (!bInInclusiveBounds)
282   Обновляет Bounds.Max операцией += с FIntPoint(1, 1)
285 Вызывает check(bIsValid)
286 Возвращает Bounds
```

<a id="sym-1454379"></a>

## UE::Landscape::Private::T2DIndexer::GetValidValues

Source/Runtime/Landscape/Private/LandscapeUtilsPrivate.h, строка 289 · function

```
TArray<ValueType> UE::Landscape::Private::T2DIndexer::GetValidValues()
```

AST · строки 289–298

```
291 Объявляет — TArray<ValueType> Result;
292 Вызывает Result.Reserve(ValidValueBitIndices.CountSetBits())
293 Цикл — for (TConstSetBitIterator It(ValidValueBitIndices); It; ++It)
295   Вызывает Result.Add(AllValues[It.GetIndex()])
297 Возвращает Result
```

<a id="sym-1454380"></a>

## UE::Landscape::Private::T2DIndexer::GetAllValues

Source/Runtime/Landscape/Private/LandscapeUtilsPrivate.h, строка 300 · function

```
const TArray<ValueType> & UE::Landscape::Private::T2DIndexer::GetAllValues() const
```

Границы Ctags · строки 300–300

```
300 Возвращает AllValues
```

<a id="sym-1454381"></a>

## UE::Landscape::Private::T2DIndexer::GetValidValueBitIndices

Source/Runtime/Landscape/Private/LandscapeUtilsPrivate.h, строка 301 · function

```
const TBitArray<> & UE::Landscape::Private::T2DIndexer::GetValidValueBitIndices() const
```

Границы Ctags · строки 301–301

```
301 Возвращает ValidValueBitIndices
```

<a id="sym-1454382"></a>

## UE::Landscape::Private::FLandscapeComponent2DIndexerKeyFuncs::GetKey

Source/Runtime/Landscape/Private/LandscapeUtilsPrivate.h, строка 311 · prototype

```
FIntPoint UE::Landscape::Private::FLandscapeComponent2DIndexerKeyFuncs::GetKey(ULandscapeComponent * InComponent)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454335)

<a id="sym-1454383"></a>

## UE::Landscape::Private::CreateLandscapeComponent2DIndexer

Source/Runtime/Landscape/Private/LandscapeUtilsPrivate.h, строка 315 · prototype

```
FLandscapeComponent2DIndexer UE::Landscape::Private::CreateLandscapeComponent2DIndexer(const ULandscapeInfo * InInfo)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454336)

<a id="sym-1454384"></a>

## UE::Landscape::Private::BlitHeightChannelsToUint16

Source/Runtime/Landscape/Private/LandscapeUtilsPrivate.h, строка 336 · prototype

```
int32 UE::Landscape::Private::BlitHeightChannelsToUint16(uint16 * DestBuffer,const FBlitBuffer2DDesc & Dest,uint32 * SrcBuffer,const FBlitBuffer2DDesc & Src,FIntRect ClipRect)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454338)

Комментарий исходника

```
Copy height values from the R+G channels of the source buffer into a plain uint16 dest buffer.  The source and destination buffers
represent sub-regions of a shared 2D coordinate system expressed in the Rect parameters.  ClipRect is the desired area of that
shared coordinate space to limit the operation to.  Copies only values in the the intersection of Src.Rect, Dest.Rect, and ClipRect.
All FIntRect params are treated as half-open.  .Min is included.  .Max is excluded.
@param DestBuffer destination buffer
@param Dest description of the destination buffer
@param SrcBuffer source buffer
@param Src description of the source buffer
@param ClipRect The operation will be limited to this region, in the same shared coordinate space of the rects from the buffer descriptions.
@return number of elements copied.
```

<a id="sym-1454385"></a>

## UE::Landscape::Private::BlitWeightChannelsToUint8

Source/Runtime/Landscape/Private/LandscapeUtilsPrivate.h, строка 350 · prototype

```
int32 UE::Landscape::Private::BlitWeightChannelsToUint8(uint8 * DestBuffer,const FBlitBuffer2DDesc & Dest,uint32 * SrcBuffer,const FBlitBuffer2DDesc & Src,FIntRect ClipRect)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454340)

Комментарий исходника

```
Copy 16-bit weight values from the R+G channels of the source buffer, scaled down into a plain uint8 dest buffer.  The source and destination buffers
represent sub-regions of a shared 2D coordinate system expressed in the Rect parameters.  ClipRect is the desired area of that
shared coordinate space to limit the operation to.  Copies only values in the the intersection of Src.Rect, Dest.Rect, and ClipRect.
All FIntRect params are treated as half-open.  .Min is included.  .Max is excluded.
@param DestBuffer destination buffer
@param Dest description of the destination buffer
@param SrcBuffer source buffer
@param Src description of the source buffer
@param ClipRect The operation will be limited to this region, in the same shared coordinate space of the rects from the buffer descriptions.
@return number of elements copied.
```

<a id="sym-1454386"></a>

## UE::Landscape::Private::SubmitGPUCommands

Source/Runtime/Landscape/Private/LandscapeUtilsPrivate.h, строка 352 · prototype

```
void UE::Landscape::Private::SubmitGPUCommands(bool bBlockUntilRTComplete,bool bBlockRTUntilGPUComplete)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454342)

<a id="sym-1454387"></a>

## UE::Landscape::Grass::Private::ComputeNamedGrassTypesHash

Source/Runtime/Landscape/Private/LandscapeUtilsPrivate.h, строка 362 · prototype

```
uint32 UE::Landscape::Grass::Private::ComputeNamedGrassTypesHash(const TMap<FName,TObjectPtr<ULandscapeGrassType>> & InNamedGrassTypes)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454344)

<a id="sym-1454388"></a>

## UE::Landscape::Private::CompileZeroValue

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapeLayerBlend.cpp, строка 32 · function

```
int32 UE::Landscape::Private::CompileZeroValue(FMaterialCompiler * InCompiler,const FGuid & InAttributeID)
```

AST · строки 32–43

```
34 Выбор ветви — switch (FMaterialAttributeDefinitionMap::GetValueType(InAttributeID))
36   Ветка MCT_Float
37   Ветка MCT_Float1
37     Возвращает InCompiler->Constant(0.0f)
38   Ветка MCT_Float2
38     Возвращает InCompiler->Constant2(0.0f, 0.0f)
39   Ветка MCT_Float3
39     Возвращает InCompiler->Constant3(0.0f, 0.0f, 0.0f)
40   Ветка MCT_Float4
40     Возвращает InCompiler->Constant4(0.0f, 0.0f, 0.0f, 0.0f)
41   Ветка default
41     Возвращает INDEX_NONE
```

<a id="sym-1454389"></a>

## UMaterialExpressionLandscapeLayerBlend::UMaterialExpressionLandscapeLayerBlend

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapeLayerBlend.cpp, строка 51 · function

```
UMaterialExpressionLandscapeLayerBlend::UMaterialExpressionLandscapeLayerBlend(const FObjectInitializer & ObjectInitializer)
```

AST · строки 51–68

```
52 Инициализирует — : Super(ObjectInitializer)
55 Операция — struct FConstructorStatics { FText NAME_Landscape; FConstructorStatics() : NAME_Landscape(LOCTEXT("Landscape", "Landscape")) { } }
63 Объявляет — static FConstructorStatics ConstructorStatics;
65 Ветка препроцессора — #if WITH_EDITORONLY_DATA
66   Вызывает MenuCategories.Add(ConstructorStatics.NAME_Landscape)
```

<a id="sym-1454390"></a>

## UMaterialExpressionLandscapeLayerBlend::UMaterialExpressionLandscapeLayerBlend::FConstructorStatics::FConstructorStatics

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapeLayerBlend.cpp, строка 58 · function

```
UMaterialExpressionLandscapeLayerBlend::UMaterialExpressionLandscapeLayerBlend::FConstructorStatics::FConstructorStatics()
```

AST · строки 58–61

```
59 Инициализирует — : NAME_Landscape(LOCTEXT("Landscape", "Landscape"))
60 Пустое тело функции.
```

<a id="sym-1454391"></a>

## UMaterialExpressionLandscapeLayerBlend::Serialize

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapeLayerBlend.cpp, строка 70 · function

```
void UMaterialExpressionLandscapeLayerBlend::Serialize(FStructuredArchive::FRecord Record)
```

AST · строки 70–86

```
72 Вызывает Super::Serialize(Record)
73 Объявляет — FArchive& UnderlyingArchive = Record.GetUnderlyingArchive();
75 Если (UnderlyingArchive.IsLoading() && UnderlyingArchive.UEVer() < VER_UE4_ADD_LB_WEIGHTBLEND)
78   Перебор — for (FLayerBlendInput& LayerInput : Layers)
80     Если (LayerInput.BlendType == LB_AlphaBlend)
82       Записывает в LayerInput.BlendType значение LB_WeightBlend
```

<a id="sym-1454392"></a>

## UMaterialExpressionLandscapeLayerBlend::GetInputsView

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapeLayerBlend.cpp, строка 90 · function

```
TArrayView<FExpressionInput * > UMaterialExpressionLandscapeLayerBlend::GetInputsView()
```

AST · строки 90–103

```
92 Вызывает CachedInputs.Empty()
93 Вызывает CachedInputs.Reserve(Layers.Num() * 2)
94 Цикл — for (int32 LayerIdx = 0; LayerIdx<Layers.Num(); LayerIdx++)
96   Вызывает CachedInputs.Add(&Layers[LayerIdx].LayerInput)
97   Если (Layers[LayerIdx].BlendType == LB_HeightBlend)
99     Вызывает CachedInputs.Add(&Layers[LayerIdx].HeightInput)
102 Возвращает CachedInputs
```

<a id="sym-1454393"></a>

## UMaterialExpressionLandscapeLayerBlend::GetInput

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapeLayerBlend.cpp, строка 106 · function

```
FExpressionInput * UMaterialExpressionLandscapeLayerBlend::GetInput(int32 InputIndex)
```

AST · строки 106–124

```
108 Объявляет — int32 Idx = 0;
109 Цикл — for (int32 LayerIdx = 0; LayerIdx<Layers.Num(); LayerIdx++)
111   Если (InputIndex == Idx++)
113     Возвращает &Layers[LayerIdx].LayerInput
115   Если (Layers[LayerIdx].BlendType == LB_HeightBlend)
117     Если (InputIndex == Idx++)
119       Возвращает &Layers[LayerIdx].HeightInput
123 Возвращает nullptr
```

<a id="sym-1454394"></a>

## UMaterialExpressionLandscapeLayerBlend::GetInputName

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapeLayerBlend.cpp, строка 127 · function

```
FName UMaterialExpressionLandscapeLayerBlend::GetInputName(int32 InputIndex) const
```

AST · строки 127–145

```
129 Объявляет — int32 Idx = 0;
130 Цикл — for (int32 LayerIdx = 0; LayerIdx<Layers.Num(); LayerIdx++)
132   Если (InputIndex == Idx++)
134     Возвращает *FString::Printf(TEXT("Layer %s"), *Layers[LayerIdx].LayerName.ToString())
136   Если (Layers[LayerIdx].BlendType == LB_HeightBlend)
138     Если (InputIndex == Idx++)
140       Возвращает *FString::Printf(TEXT("Height %s"), *Layers[LayerIdx].LayerName.ToString())
144 Возвращает NAME_None
```

<a id="sym-1454395"></a>

## UMaterialExpressionLandscapeLayerBlend::GetInputValueType

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapeLayerBlend.cpp, строка 147 · function

```
EMaterialValueType UMaterialExpressionLandscapeLayerBlend::GetInputValueType(int32 InputIndex)
```

AST · строки 147–166

```
149 Объявляет — int32 Idx = 0;
150 Цикл — for (int32 LayerIdx = 0; LayerIdx<Layers.Num(); LayerIdx++)
152   Если (InputIndex == Idx++)
154     Возвращает static_cast<EMaterialValueType>(MCT_Float | MCT_MaterialAttributes)
156   Если (Layers[LayerIdx].BlendType == LB_HeightBlend)
158     Если (InputIndex == Idx++)
160       Возвращает MCT_Float1
165 Возвращает MCT_Unknown
```

<a id="sym-1454396"></a>

## UMaterialExpressionLandscapeLayerBlend::IsResultMaterialAttributes

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapeLayerBlend.cpp, строка 168 · function

```
bool UMaterialExpressionLandscapeLayerBlend::IsResultMaterialAttributes(int32 OutputIndex)
```

AST · строки 168–178

```
170 Цикл — for (int32 LayerIdx = 0; LayerIdx < Layers.Num(); LayerIdx++)
172   Если (Layers[LayerIdx].LayerInput.Expression && Layers[LayerIdx].LayerInput.Expression->IsResultMaterialAttributes(Layers[LayerIdx].LayerInput.OutputIndex))
174     Возвращает true
177 Возвращает false
```

<a id="sym-1454397"></a>

## UMaterialExpressionLandscapeLayerBlend::Compile

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapeLayerBlend.cpp, строка 180 · function

```
int32 UMaterialExpressionLandscapeLayerBlend::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 180–362

```
182 Объявляет — const bool bUseLegacyBehavior = UE::Landscape::Private::CVarUseLegacyLayerBlendMaterialExpressionBehavior.GetValueOnGameThread();
185 Объявляет — bool bNeedsRenormalize = false;
186 Объявляет — int32 WeightSumCode = Compiler->Constant(0);
188 Объявляет — TArray<int32> WeightCodes;
189 Вызывает WeightCodes.Empty(Layers.Num())
191 Объявляет — const bool bTextureArrayEnabled = UE::Landscape::Private::UseWeightmapTextureArray(Compiler->GetShaderPlatform());
193 Цикл — for (int32 LayerIdx = 0; LayerIdx<Layers.Num(); LayerIdx++)
195   Вызывает WeightCodes.Add(INDEX_NONE)
197   Объявляет — FLayerBlendInput& Layer = Layers[LayerIdx];
200   Если (Layer.BlendType != LB_AlphaBlend)
203     Объявляет — const int32 HeightCode = Layer.HeightInput.Expression ? Layer.HeightInput.Compile(Compiler) : Compiler->Constant(Layer.ConstHeightInput);
205     Объявляет — const int32 DefaultWeightCode = Layer.PreviewWeight > 0.0f ? Compiler->Constant(Layer.PreviewWeight) : INDEX_NONE;
206     Объявляет — const int32 WeightCode = Compiler->StaticTerrainLayerWeight(Layer.LayerName, DefaultWeightCode, bTextureArrayEnabled);
207     Если (WeightCode != INDEX_NONE)
209       Выбор ветви — switch (Layer.BlendType)
211         Ветка LB_WeightBlend
214           Записывает в WeightCodes[LayerIdx] значение WeightCode
215           Записывает в WeightSumCode значение Compiler->Add(WeightSumCode, WeightCode)
217           Выходит из ближайшего цикла или switch — break;
218         Ветка LB_HeightBlend
220           Записывает в bNeedsRenormalize значение true
223           Объявляет — int32 ModifiedWeightCode = Compiler->Clamp( Compiler->Add(Compiler->Lerp(Compiler->Constant(-1.f), Compiler->Constant(1.f), WeightCode), HeightCode), Compiler->Constant(0.0001f), Compiler->Constant(1.f));
228           Записывает в WeightCodes[LayerIdx] значение ModifiedWeightCode
229           Записывает в WeightSumCode значение Compiler->Add(WeightSumCode, ModifiedWeightCode)
231           Выходит из ближайшего цикла или switch — break;
237 Объявляет — int32 InvWeightSumCode = Compiler->Div(Compiler->Constant(1.f), WeightSumCode);
240 Объявляет — int32 OutputCode = INDEX_NONE;
241 Объявляет — int32 DefaultCode = INDEX_NONE;
242 Объявляет — bool bIsShadingModel = false;
243 Объявляет — const EMaterialProperty Property = FMaterialAttributeDefinitionMap::GetProperty(Compiler->GetMaterialAttribute());
244 Если (Property == MP_ShadingModel)
246   Записывает в OutputCode значение Compiler->ShadingModel(EMaterialShadingModel::MSM_DefaultLit)
247   Записывает в bIsShadingModel значение true
249 Иначе
252   Если (IsResultMaterialAttributes(OutputIndex) && Property != MP_MAX)
256     Записывает в OutputCode значение bUseLegacyBehavior ? UE::Landscape::Private::CompileZeroValue(Compiler, Compiler->GetMaterialAttribute()) : INDEX_NONE
257     Если (OutputCode == INDEX_NONE)
259       Записывает в OutputCode значение FMaterialAttributeDefinitionMap::CompileDefaultExpression(Compiler, Compiler->GetMaterialAttribute())
261       Записывает в DefaultCode значение OutputCode
264   Иначе
266     Записывает в OutputCode значение Compiler->Constant(0)
270 Цикл — for (int32 LayerIdx = 0; LayerIdx<Layers.Num(); LayerIdx++)
272   Объявляет — FLayerBlendInput& Layer = Layers[LayerIdx];
274   Если (WeightCodes[LayerIdx] != INDEX_NONE)
277     Объявляет — const int32 LayerCode = Layer.LayerInput.Expression ? Layer.LayerInput.Compile(Compiler) : Compiler->Constant3(static_cast<float>(Layer.ConstLayerInput.X), static_cast<float>(Layer.ConstLayerInput.Y), static_cast<float>(Layer.ConstLayerInput.Z));
283     Объявляет — const int32 ContributionCode = (DefaultCode != INDEX_NONE) ? Compiler->Sub(LayerCode, DefaultCode) : LayerCode;
284     Если (bIsShadingModel && Compiler->GetType(LayerCode) == EMaterialValueType::MCT_ShadingModel)
286       Записывает в OutputCode значение CompileShadingModelBlendFunction(Compiler, OutputCode, LayerCode, WeightCodes[LayerIdx])
288     Иначе
288       Если (bNeedsRenormalize)
291         Записывает в OutputCode значение Compiler->Add(OutputCode, Compiler->Mul(ContributionCode, Compiler->Mul(InvWeightSumCode, WeightCodes[LayerIdx])))
293       Иначе
296         Записывает в OutputCode значение Compiler->Add(OutputCode, Compiler->Mul(ContributionCode, WeightCodes[LayerIdx]))
302 Перебор — for (FLayerBlendInput& Layer : Layers)
304   Если (Layer.BlendType == LB_AlphaBlend)
306     Объявляет — const int32 DefaultWeightCode = Layer.PreviewWeight > 0.0f ? Compiler->Constant(Layer.PreviewWeight) : INDEX_NONE;
307     Объявляет — const int32 WeightCode = Compiler->StaticTerrainLayerWeight(Layer.LayerName, DefaultWeightCode, bTextureArrayEnabled);
308     Если (WeightCode != INDEX_NONE)
310       Объявляет — const int32 LayerCode = Layer.LayerInput.Expression ? Layer.LayerInput.Compile(Compiler) : Compiler->Constant3(static_cast<float>(Layer.ConstLayerInput.X), static_cast<float>(Layer.ConstLayerInput.Y), static_cast<float>(Layer.ConstLayerInput.Z));
317       Если (bIsShadingModel && Compiler->GetType(LayerCode) == EMaterialValueType::MCT_ShadingModel)
319         Записывает в OutputCode значение CompileShadingModelBlendFunction(Compiler, OutputCode, LayerCode, WeightCode)
321       Иначе
323         Записывает в OutputCode значение Compiler->Lerp(OutputCode, LayerCode, WeightCode)
329 Если (OutputCode != INDEX_NONE)
332   Объявляет — bool bFoundExpression = false;
333   Объявляет — bool bIsResultMaterialAttributes = false;
334   Цикл — for (int32 LayerIdx = 0; LayerIdx < Layers.Num(); LayerIdx++)
336     Если (Layers[LayerIdx].HeightInput.Expression)
338       Объявляет — bool bHeightIsMaterialAttributes = Layers[LayerIdx].HeightInput.Expression->IsResultMaterialAttributes(Layers[LayerIdx].HeightInput.OutputIndex);
339       Если (bHeightIsMaterialAttributes)
341         Вызывает Compiler->Errorf(TEXT("Height input (%s) does not accept MaterialAttributes"), *(Layers[LayerIdx].LayerName.ToString()))
344     Если (Layers[LayerIdx].LayerInput.Expression)
346       Объявляет — bool bLayerIsMaterialAttributes = Layers[LayerIdx].LayerInput.Expression->IsResultMaterialAttributes(Layers[LayerIdx].LayerInput.OutputIndex);
347       Если (!bFoundExpression)
349         Записывает в bFoundExpression значение true
350         Записывает в bIsResultMaterialAttributes значение bLayerIsMaterialAttributes
352       Иначе
352         Если (bIsResultMaterialAttributes != bLayerIsMaterialAttributes)
354           Вызывает Compiler->Error(TEXT("Cannot mix MaterialAttributes and non MaterialAttributes nodes"))
355           Выходит из ближайшего цикла или switch — break;
361 Возвращает OutputCode
```

<a id="sym-1454398"></a>

## UMaterialExpressionLandscapeLayerBlend::GetReferencedTexture

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapeLayerBlend.cpp, строка 366 · function

```
UObject * UMaterialExpressionLandscapeLayerBlend::GetReferencedTexture() const
```

AST · строки 366–369

```
368 Возвращает GEngine->WeightMapPlaceholderTexture
```

<a id="sym-1454399"></a>

## UMaterialExpressionLandscapeLayerBlend::GetReferencedTextures

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapeLayerBlend.cpp, строка 371 · function

```
UMaterialExpression::ReferencedTextureArray UMaterialExpressionLandscapeLayerBlend::GetReferencedTextures() const
```

AST · строки 371–374

```
373 Возвращает { GEngine->WeightMapPlaceholderTexture, GEngine->WeightMapArrayPlaceholderTexture }
```

<a id="sym-1454400"></a>

## UMaterialExpressionLandscapeLayerBlend::GetCaption

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapeLayerBlend.cpp, строка 377 · function

```
void UMaterialExpressionLandscapeLayerBlend::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 377–380

```
379 Вызывает OutCaptions.Add(FString("Landscape Layer Blend"))
```

<a id="sym-1454401"></a>

## UMaterialExpressionLandscapeLayerBlend::PostEditChangeProperty

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapeLayerBlend.cpp, строка 382 · function

```
void UMaterialExpressionLandscapeLayerBlend::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 382–406

```
384 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
387 Цикл — for (int32 LayerIdx = 0; LayerIdx<Layers.Num(); LayerIdx++)
389   Если (Layers[LayerIdx].BlendType != LB_HeightBlend)
391     Записывает в Layers[LayerIdx].HeightInput.Expression значение nullptr
395 Если (PropertyChangedEvent.MemberProperty)
397   Объявляет — const FName PropertyName = PropertyChangedEvent.MemberProperty->GetFName();
398   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UMaterialExpressionLandscapeLayerBlend, Layers))
400     Если (UMaterialGraphNode* MatGraphNode = Cast<UMaterialGraphNode>(GraphNode))
402       Вызывает MatGraphNode->RecreateAndLinkNode()
```

<a id="sym-1454402"></a>

## UMaterialExpressionLandscapeLayerBlend::GetLandscapeLayerNames

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapeLayerBlend.cpp, строка 408 · function

```
void UMaterialExpressionLandscapeLayerBlend::GetLandscapeLayerNames(TArray<FName> & OutLayers) const
```

AST · строки 408–414

```
410 Перебор — for (const FLayerBlendInput& Layer : Layers)
412   Вызывает OutLayers.AddUnique(Layer.LayerName)
```

<a id="sym-1454403"></a>

## UMaterialExpressionLandscapeLayerCoords::UMaterialExpressionLandscapeLayerCoords

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapeLayerCoords.cpp, строка 16 · function

```
UMaterialExpressionLandscapeLayerCoords::UMaterialExpressionLandscapeLayerCoords(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–35

```
17 Инициализирует — : Super(ObjectInitializer)
20 Операция — struct FConstructorStatics { FText NAME_Landscape; FConstructorStatics() : NAME_Landscape(LOCTEXT("Landscape", "Landscape")) { } }
28 Объявляет — static FConstructorStatics ConstructorStatics;
30 Ветка препроцессора — #if WITH_EDITORONLY_DATA
31   Вызывает MenuCategories.Add(ConstructorStatics.NAME_Landscape)
33   Записывает в bCollapsed значение false
```

<a id="sym-1454404"></a>

## UMaterialExpressionLandscapeLayerCoords::UMaterialExpressionLandscapeLayerCoords::FConstructorStatics::FConstructorStatics

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapeLayerCoords.cpp, строка 23 · function

```
UMaterialExpressionLandscapeLayerCoords::UMaterialExpressionLandscapeLayerCoords::FConstructorStatics::FConstructorStatics()
```

AST · строки 23–26

```
24 Инициализирует — : NAME_Landscape(LOCTEXT("Landscape", "Landscape"))
25 Пустое тело функции.
```

<a id="sym-1454405"></a>

## UMaterialExpressionLandscapeLayerCoords::Compile

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapeLayerCoords.cpp, строка 38 · function

```
int32 UMaterialExpressionLandscapeLayerCoords::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 38–86

```
40 Выбор ветви — switch (CustomUVType)
42   Ветка LCCT_CustomUV0
43     Возвращает Compiler->TextureCoordinate(0, false, false)
44   Ветка LCCT_CustomUV1
45     Возвращает Compiler->TextureCoordinate(1, false, false)
46   Ветка LCCT_CustomUV2
47     Возвращает Compiler->TextureCoordinate(2, false, false)
48   Ветка LCCT_WeightMapUV
49     Возвращает Compiler->TextureCoordinate(3, false, false)
50   Ветка default
51     Выходит из ближайшего цикла или switch — break;
54 Объявляет — int32 BaseUV;
56 Выбор ветви — switch (MappingType)
58   Ветка TCMT_Auto
59   Ветка TCMT_XY
59     Записывает в BaseUV значение Compiler->TextureCoordinate(0, false, false)
59     Выходит из ближайшего цикла или switch — break;
60   Ветка TCMT_XZ
60     Записывает в BaseUV значение Compiler->TextureCoordinate(1, false, false)
60     Выходит из ближайшего цикла или switch — break;
61   Ветка TCMT_YZ
63     Объявляет — int Y = Compiler->ComponentMask(Compiler->TextureCoordinate(0, false, false), 0, 1, 0, 0);
64     Объявляет — int Z = Compiler->ComponentMask(Compiler->TextureCoordinate(1, false, false), 0, 1, 0, 0);
66     Записывает в BaseUV значение Compiler->AppendVector(Y, Z)
68     Выходит из ближайшего цикла или switch — break;
69   Ветка default
70     Вызывает UE_LOGF(LogLandscape, Fatal, "Invalid mapping type %u", (uint8)MappingType)
71     Возвращает INDEX_NONE
72 Операция — ;
74 Объявляет — float Scale = (MappingScale == 0.0f) ? 1.0f : 1.0f / MappingScale;
75 Объявляет — const float RotX = FMath::Cos(MappingRotation * PI / 180.0f) * Scale;
76 Объявляет — const float RotY = FMath::Sin(MappingRotation * PI / 180.0f) * Scale;
78 Объявляет — int32 TransformedUV = Compiler->Add( Compiler->AppendVector( Compiler->Dot(BaseUV, Compiler->Constant2(+RotX, +RotY)), Compiler->Dot(BaseUV, Compiler->Constant2(-RotY, +RotX))), Compiler->Constant2(MappingPanU, MappingPanV) );
85 Возвращает TransformedUV
```

<a id="sym-1454406"></a>

## UMaterialExpressionLandscapeLayerCoords::GetCaption

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapeLayerCoords.cpp, строка 89 · function

```
void UMaterialExpressionLandscapeLayerCoords::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 89–92

```
91 Вызывает OutCaptions.Add(FString("Landscape Coords"))
```

<a id="sym-1454407"></a>

## UMaterialExpressionLandscapeLayerSample::UMaterialExpressionLandscapeLayerSample

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapeLayerSample.cpp, строка 20 · function

```
UMaterialExpressionLandscapeLayerSample::UMaterialExpressionLandscapeLayerSample(const FObjectInitializer & ObjectInitializer)
```

AST · строки 20–36

```
21 Инициализирует — : Super(ObjectInitializer)
24 Операция — struct FConstructorStatics { FText NAME_Landscape; FConstructorStatics() : NAME_Landscape(LOCTEXT("Landscape", "Landscape")) { } }
32 Объявляет — static FConstructorStatics ConstructorStatics;
33 Ветка препроцессора — #if WITH_EDITORONLY_DATA
34   Вызывает MenuCategories.Add(ConstructorStatics.NAME_Landscape)
```

<a id="sym-1454408"></a>

## UMaterialExpressionLandscapeLayerSample::UMaterialExpressionLandscapeLayerSample::FConstructorStatics::FConstructorStatics

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapeLayerSample.cpp, строка 27 · function

```
UMaterialExpressionLandscapeLayerSample::UMaterialExpressionLandscapeLayerSample::FConstructorStatics::FConstructorStatics()
```

AST · строки 27–30

```
28 Инициализирует — : NAME_Landscape(LOCTEXT("Landscape", "Landscape"))
29 Пустое тело функции.
```

<a id="sym-1454409"></a>

## UMaterialExpressionLandscapeLayerSample::Compile

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapeLayerSample.cpp, строка 39 · function

```
int32 UMaterialExpressionLandscapeLayerSample::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 39–52

```
41 Объявляет — const bool bTextureArrayEnabled = UE::Landscape::Private::UseWeightmapTextureArray(Compiler->GetShaderPlatform());
42 Объявляет — const int32 WeightCode = Compiler->StaticTerrainLayerWeight(ParameterName, Compiler->Constant(PreviewWeight), bTextureArrayEnabled);
43 Если (WeightCode == INDEX_NONE)
46   Возвращает Compiler->Constant(0.f)
48 Иначе
50   Возвращает WeightCode
```

<a id="sym-1454410"></a>

## UMaterialExpressionLandscapeLayerSample::GetReferencedTexture

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapeLayerSample.cpp, строка 56 · function

```
UObject * UMaterialExpressionLandscapeLayerSample::GetReferencedTexture() const
```

AST · строки 56–59

```
58 Возвращает GEngine->WeightMapPlaceholderTexture
```

<a id="sym-1454411"></a>

## UMaterialExpressionLandscapeLayerSample::GetReferencedTextures

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapeLayerSample.cpp, строка 61 · function

```
UMaterialExpression::ReferencedTextureArray UMaterialExpressionLandscapeLayerSample::GetReferencedTextures() const
```

AST · строки 61–64

```
63 Возвращает { GEngine->WeightMapPlaceholderTexture, GEngine->WeightMapArrayPlaceholderTexture }
```

<a id="sym-1454412"></a>

## UMaterialExpressionLandscapeLayerSample::GetEditableName

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapeLayerSample.cpp, строка 67 · function

```
FString UMaterialExpressionLandscapeLayerSample::GetEditableName() const
```

Возвращает результат ParameterName.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает ParameterName.ToString()
```

<a id="sym-1454413"></a>

## UMaterialExpressionLandscapeLayerSample::SetEditableName

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapeLayerSample.cpp, строка 72 · function

```
void UMaterialExpressionLandscapeLayerSample::SetEditableName(const FString & NewName)
```

AST · строки 72–75

```
74 Записывает в ParameterName значение *NewName
```

<a id="sym-1454414"></a>

## UMaterialExpressionLandscapeLayerSample::GetCaption

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapeLayerSample.cpp, строка 77 · function

```
void UMaterialExpressionLandscapeLayerSample::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 77–81

```
79 Вызывает OutCaptions.Add(TEXT("Landscape Layer Sample"))
80 Вызывает OutCaptions.Add(FString::Printf(TEXT("'%s'"), *ParameterName.ToString()))
```

<a id="sym-1454415"></a>

## UMaterialExpressionLandscapeLayerSample::MatchesSearchQuery

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapeLayerSample.cpp, строка 83 · function

```
bool UMaterialExpressionLandscapeLayerSample::MatchesSearchQuery(const TCHAR * SearchQuery)
```

AST · строки 83–96

```
85 Объявляет — TArray<FString> Captions;
86 Вызывает GetCaption(Captions)
87 Перебор — for (const FString& Caption : Captions)
89   Если (Caption.Contains(SearchQuery))
91     Возвращает true
95 Возвращает Super::MatchesSearchQuery(SearchQuery)
```

<a id="sym-1454416"></a>

## UMaterialExpressionLandscapeLayerSample::GetLandscapeLayerNames

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapeLayerSample.cpp, строка 98 · function

```
void UMaterialExpressionLandscapeLayerSample::GetLandscapeLayerNames(TArray<FName> & OutLayers) const
```

Передаёт управление OutLayers.AddUnique с аргументами ParameterName. Сам вызов записан как отдельная инструкция.

AST · строки 98–101

```
100 Вызывает OutLayers.AddUnique(ParameterName)
```

<a id="sym-1454417"></a>

## UMaterialExpressionLandscapeLayerSwitch::UMaterialExpressionLandscapeLayerSwitch

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapeLayerSwitch.cpp, строка 20 · function

```
UMaterialExpressionLandscapeLayerSwitch::UMaterialExpressionLandscapeLayerSwitch(const FObjectInitializer & ObjectInitializer)
```

AST · строки 20–41

```
21 Инициализирует — : Super(ObjectInitializer)
24 Операция — struct FConstructorStatics { FText NAME_Landscape; FConstructorStatics() : NAME_Landscape(LOCTEXT("Landscape", "Landscape")) { } }
32 Объявляет — static FConstructorStatics ConstructorStatics;
34 Ветка препроцессора — #if WITH_EDITORONLY_DATA
35   Вызывает MenuCategories.Add(ConstructorStatics.NAME_Landscape)
37   Записывает в bCollapsed значение false
40 Записывает в PreviewUsed значение true
```

<a id="sym-1454418"></a>

## UMaterialExpressionLandscapeLayerSwitch::UMaterialExpressionLandscapeLayerSwitch::FConstructorStatics::FConstructorStatics

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapeLayerSwitch.cpp, строка 27 · function

```
UMaterialExpressionLandscapeLayerSwitch::UMaterialExpressionLandscapeLayerSwitch::FConstructorStatics::FConstructorStatics()
```

AST · строки 27–30

```
28 Инициализирует — : NAME_Landscape(LOCTEXT("Landscape", "Landscape"))
29 Пустое тело функции.
```

<a id="sym-1454419"></a>

## UMaterialExpressionLandscapeLayerSwitch::IsResultMaterialAttributes

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapeLayerSwitch.cpp, строка 44 · function

```
bool UMaterialExpressionLandscapeLayerSwitch::IsResultMaterialAttributes(int32 OutputIndex)
```

AST · строки 44–49

```
46 Объявляет — bool bLayerUsedIsMaterialAttributes = LayerUsed.Expression != nullptr && LayerUsed.Expression->IsResultMaterialAttributes(LayerUsed.OutputIndex);
47 Объявляет — bool bLayerNotUsedIsMaterialAttributes = LayerNotUsed.Expression != nullptr && LayerNotUsed.Expression->IsResultMaterialAttributes(LayerNotUsed.OutputIndex);
48 Возвращает bLayerUsedIsMaterialAttributes || bLayerNotUsedIsMaterialAttributes
```

<a id="sym-1454420"></a>

## UMaterialExpressionLandscapeLayerSwitch::Compile

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapeLayerSwitch.cpp, строка 51 · function

```
int32 UMaterialExpressionLandscapeLayerSwitch::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 51–78

```
53 Объявляет — const bool bTextureArrayEnabled = UE::Landscape::Private::UseWeightmapTextureArray(Compiler->GetShaderPlatform());
54 Объявляет — const int32 WeightCode = Compiler->StaticTerrainLayerWeight( ParameterName, PreviewUsed ? Compiler->Constant(1.0f) : INDEX_NONE, bTextureArrayEnabled );
60 Объявляет — int32 ReturnCode = INDEX_NONE;
61 Если (WeightCode != INDEX_NONE)
63   Записывает в ReturnCode значение LayerUsed.Compile(Compiler)
65 Иначе
67   Записывает в ReturnCode значение LayerNotUsed.Compile(Compiler)
70 Если (ReturnCode != INDEX_NONE && //If we've already failed for some other reason don't bother with this check. It could have been the reentrant check causing this to loop infinitely! LayerUsed.Expression != nullptr && LayerNotUsed.Expression != nullptr && LayerUsed.Expression->IsResultMaterialAttributes(LayerUsed.OutputIndex) != LayerNotUsed.Expression->IsResultMaterialAttributes(LayerNotUsed.OutputIndex))
74   Вызывает Compiler->Error(TEXT("Cannot mix MaterialAttributes and non MaterialAttributes nodes"))
77 Возвращает ReturnCode
```

<a id="sym-1454421"></a>

## UMaterialExpressionLandscapeLayerSwitch::GetReferencedTexture

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapeLayerSwitch.cpp, строка 82 · function

```
UObject * UMaterialExpressionLandscapeLayerSwitch::GetReferencedTexture() const
```

AST · строки 82–85

```
84 Возвращает GEngine->WeightMapPlaceholderTexture
```

<a id="sym-1454422"></a>

## UMaterialExpressionLandscapeLayerSwitch::GetReferencedTextures

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapeLayerSwitch.cpp, строка 87 · function

```
UMaterialExpression::ReferencedTextureArray UMaterialExpressionLandscapeLayerSwitch::GetReferencedTextures() const
```

AST · строки 87–90

```
89 Возвращает { GEngine->WeightMapPlaceholderTexture, GEngine->WeightMapArrayPlaceholderTexture }
```

<a id="sym-1454423"></a>

## UMaterialExpressionLandscapeLayerSwitch::GetEditableName

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapeLayerSwitch.cpp, строка 93 · function

```
FString UMaterialExpressionLandscapeLayerSwitch::GetEditableName() const
```

Возвращает результат ParameterName.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает ParameterName.ToString()
```

<a id="sym-1454424"></a>

## UMaterialExpressionLandscapeLayerSwitch::SetEditableName

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapeLayerSwitch.cpp, строка 98 · function

```
void UMaterialExpressionLandscapeLayerSwitch::SetEditableName(const FString & NewName)
```

AST · строки 98–101

```
100 Записывает в ParameterName значение *NewName
```

<a id="sym-1454425"></a>

## UMaterialExpressionLandscapeLayerSwitch::GetCaption

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapeLayerSwitch.cpp, строка 103 · function

```
void UMaterialExpressionLandscapeLayerSwitch::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 103–107

```
105 Вызывает OutCaptions.Add(TEXT("Landscape Layer Switch"))
106 Вызывает OutCaptions.Add(FString::Printf(TEXT("'%s'"), *ParameterName.ToString()))
```

<a id="sym-1454426"></a>

## UMaterialExpressionLandscapeLayerSwitch::MatchesSearchQuery

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapeLayerSwitch.cpp, строка 109 · function

```
bool UMaterialExpressionLandscapeLayerSwitch::MatchesSearchQuery(const TCHAR * SearchQuery)
```

AST · строки 109–122

```
111 Объявляет — TArray<FString> Captions;
112 Вызывает GetCaption(Captions)
113 Перебор — for (const FString& Caption : Captions)
115   Если (Caption.Contains(SearchQuery))
117     Возвращает true
121 Возвращает Super::MatchesSearchQuery(SearchQuery)
```

<a id="sym-1454427"></a>

## UMaterialExpressionLandscapeLayerSwitch::Serialize

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapeLayerSwitch.cpp, строка 126 · function

```
void UMaterialExpressionLandscapeLayerSwitch::Serialize(FStructuredArchive::FRecord Record)
```

AST · строки 126–134

```
128 Вызывает Super::Serialize(Record)
130 Если (Record.GetUnderlyingArchive().UEVer() < VER_UE4_FIX_TERRAIN_LAYER_SWITCH_ORDER)
132   Вызывает Swap(LayerUsed, LayerNotUsed)
```

<a id="sym-1454428"></a>

## UMaterialExpressionLandscapeLayerSwitch::PostLoad

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapeLayerSwitch.cpp, строка 137 · function

```
void UMaterialExpressionLandscapeLayerSwitch::PostLoad()
```

AST · строки 137–145

```
139 Вызывает Super::PostLoad()
141 Если (GetLinkerUEVersion() < VER_UE4_FIXUP_TERRAIN_LAYER_NODES)
143   Вызывает UpdateParameterGuid(true, true)
```

<a id="sym-1454429"></a>

## UMaterialExpressionLandscapeLayerSwitch::GetLandscapeLayerNames

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapeLayerSwitch.cpp, строка 148 · function

```
void UMaterialExpressionLandscapeLayerSwitch::GetLandscapeLayerNames(TArray<FName> & OutLayers) const
```

Передаёт управление OutLayers.AddUnique с аргументами ParameterName. Сам вызов записан как отдельная инструкция.

AST · строки 148–151

```
150 Вызывает OutLayers.AddUnique(ParameterName)
```

<a id="sym-1454430"></a>

## UMaterialExpressionLandscapeLayerWeight::UMaterialExpressionLandscapeLayerWeight

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapeLayerWeight.cpp, строка 21 · function

```
UMaterialExpressionLandscapeLayerWeight::UMaterialExpressionLandscapeLayerWeight(const FObjectInitializer & ObjectInitializer)
```

AST · строки 21–41

```
22 Инициализирует — : Super(ObjectInitializer)
25 Операция — struct FConstructorStatics { FText NAME_Landscape; FConstructorStatics() : NAME_Landscape(LOCTEXT("Landscape", "Landscape")) { } }
33 Объявляет — static FConstructorStatics ConstructorStatics;
35 Ветка препроцессора — #if WITH_EDITORONLY_DATA
36   Вызывает MenuCategories.Add(ConstructorStatics.NAME_Landscape)
39 Записывает в PreviewWeight значение 0.0f
40 Записывает в ConstBase значение FVector(0.f, 0.f, 0.f)
```

<a id="sym-1454431"></a>

## UMaterialExpressionLandscapeLayerWeight::UMaterialExpressionLandscapeLayerWeight::FConstructorStatics::FConstructorStatics

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapeLayerWeight.cpp, строка 28 · function

```
UMaterialExpressionLandscapeLayerWeight::UMaterialExpressionLandscapeLayerWeight::FConstructorStatics::FConstructorStatics()
```

AST · строки 28–31

```
29 Инициализирует — : NAME_Landscape(LOCTEXT("Landscape", "Landscape"))
30 Пустое тело функции.
```

<a id="sym-1454432"></a>

## UMaterialExpressionLandscapeLayerWeight::PostLoad

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapeLayerWeight.cpp, строка 43 · function

```
void UMaterialExpressionLandscapeLayerWeight::PostLoad()
```

AST · строки 43–51

```
45 Вызывает Super::PostLoad()
47 Если (GetLinkerUEVersion() < VER_UE4_FIXUP_TERRAIN_LAYER_NODES)
49   Вызывает UpdateParameterGuid(true, true)
```

<a id="sym-1454433"></a>

## UMaterialExpressionLandscapeLayerWeight::IsResultMaterialAttributes

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapeLayerWeight.cpp, строка 54 · function

```
bool UMaterialExpressionLandscapeLayerWeight::IsResultMaterialAttributes(int32 OutputIndex)
```

AST · строки 54–59

```
56 Объявляет — bool bLayerIsMaterialAttributes = Layer.Expression != nullptr && Layer.Expression->IsResultMaterialAttributes(Layer.OutputIndex);
57 Объявляет — bool bBaseIsMaterialAttributes = Base.Expression != nullptr && Base.Expression->IsResultMaterialAttributes(Base.OutputIndex);
58 Возвращает bLayerIsMaterialAttributes || bBaseIsMaterialAttributes
```

<a id="sym-1454434"></a>

## UMaterialExpressionLandscapeLayerWeight::Compile

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapeLayerWeight.cpp, строка 61 · function

```
int32 UMaterialExpressionLandscapeLayerWeight::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 61–108

```
63 Объявляет — const bool bTextureArrayEnabled = UE::Landscape::Private::UseWeightmapTextureArray(Compiler->GetShaderPlatform());
65 Объявляет — int32 BaseCode = INDEX_NONE;
66 Если (Base.Expression)
68   Записывает в BaseCode значение Base.Compile(Compiler)
70 Иначе
70   Если (IsResultMaterialAttributes(OutputIndex))
72     Объявляет — const EMaterialProperty Property = FMaterialAttributeDefinitionMap::GetProperty(Compiler->GetMaterialAttribute());
73     Если (Property != MP_MAX)
75       Записывает в BaseCode значение FMaterialAttributeDefinitionMap::CompileDefaultExpression(Compiler, Compiler->GetMaterialAttribute())
77     Иначе
79       Записывает в BaseCode значение Compiler->Constant(0)
82   Иначе
84     Записывает в BaseCode значение Compiler->Constant3(static_cast<float>(ConstBase.X), static_cast<float>(ConstBase.Y), static_cast<float>(ConstBase.Z))
87 Объявляет — const int32 WeightCode = Compiler->StaticTerrainLayerWeight(ParameterName, Compiler->Constant(PreviewWeight), bTextureArrayEnabled);
89 Объявляет — int32 ReturnCode = INDEX_NONE;
90 Если (WeightCode == INDEX_NONE)
92   Записывает в ReturnCode значение BaseCode
94 Иначе
96   Объявляет — const int32 LayerCode = Layer.Compile(Compiler);
97   Записывает в ReturnCode значение Compiler->Add(BaseCode, Compiler->Mul(LayerCode, WeightCode))
100 Если (ReturnCode != INDEX_NONE && //If we've already failed for some other reason don't bother with this check. It could have been the reentrant check causing this to loop infinitely! Layer.Expression != nullptr && Base.Expression != nullptr && Layer.Expression->IsResultMaterialAttributes(Layer.OutputIndex) != Base.Expression->IsResultMaterialAttributes(Base.OutputIndex))
104   Вызывает Compiler->Error(TEXT("Cannot mix MaterialAttributes and non MaterialAttributes nodes"))
107 Возвращает ReturnCode
```

<a id="sym-1454435"></a>

## UMaterialExpressionLandscapeLayerWeight::GetReferencedTexture

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapeLayerWeight.cpp, строка 111 · function

```
UObject * UMaterialExpressionLandscapeLayerWeight::GetReferencedTexture() const
```

AST · строки 111–114

```
113 Возвращает GEngine->WeightMapPlaceholderTexture
```

<a id="sym-1454436"></a>

## UMaterialExpressionLandscapeLayerWeight::GetReferencedTextures

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapeLayerWeight.cpp, строка 116 · function

```
UMaterialExpression::ReferencedTextureArray UMaterialExpressionLandscapeLayerWeight::GetReferencedTextures() const
```

AST · строки 116–119

```
118 Возвращает { GEngine->WeightMapPlaceholderTexture, GEngine->WeightMapArrayPlaceholderTexture }
```

<a id="sym-1454437"></a>

## UMaterialExpressionLandscapeLayerWeight::GetEditableName

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapeLayerWeight.cpp, строка 122 · function

```
FString UMaterialExpressionLandscapeLayerWeight::GetEditableName() const
```

Возвращает результат ParameterName.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает ParameterName.ToString()
```

<a id="sym-1454438"></a>

## UMaterialExpressionLandscapeLayerWeight::SetEditableName

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapeLayerWeight.cpp, строка 127 · function

```
void UMaterialExpressionLandscapeLayerWeight::SetEditableName(const FString & NewName)
```

AST · строки 127–130

```
129 Записывает в ParameterName значение *NewName
```

<a id="sym-1454439"></a>

## UMaterialExpressionLandscapeLayerWeight::GetCaption

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapeLayerWeight.cpp, строка 132 · function

```
void UMaterialExpressionLandscapeLayerWeight::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 132–136

```
134 Вызывает OutCaptions.Add(TEXT("Landscape Layer Weight"))
135 Вызывает OutCaptions.Add(FString::Printf(TEXT("'%s'"), *ParameterName.ToString()))
```

<a id="sym-1454440"></a>

## UMaterialExpressionLandscapeLayerWeight::MatchesSearchQuery

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapeLayerWeight.cpp, строка 138 · function

```
bool UMaterialExpressionLandscapeLayerWeight::MatchesSearchQuery(const TCHAR * SearchQuery)
```

AST · строки 138–151

```
140 Объявляет — TArray<FString> Captions;
141 Вызывает GetCaption(Captions)
142 Перебор — for (const FString& Caption : Captions)
144   Если (Caption.Contains(SearchQuery))
146     Возвращает true
150 Возвращает Super::MatchesSearchQuery(SearchQuery)
```

<a id="sym-1454441"></a>

## UMaterialExpressionLandscapeLayerWeight::GetLandscapeLayerNames

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapeLayerWeight.cpp, строка 153 · function

```
void UMaterialExpressionLandscapeLayerWeight::GetLandscapeLayerNames(TArray<FName> & OutLayers) const
```

Передаёт управление OutLayers.AddUnique с аргументами ParameterName. Сам вызов записан как отдельная инструкция.

AST · строки 153–156

```
155 Вызывает OutLayers.AddUnique(ParameterName)
```

<a id="sym-1454442"></a>

## UMaterialExpressionLandscapePhysicalMaterialOutput::UMaterialExpressionLandscapePhysicalMaterialOutput

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapePhysicalMaterialOutput.cpp, строка 15 · function

```
UMaterialExpressionLandscapePhysicalMaterialOutput::UMaterialExpressionLandscapePhysicalMaterialOutput(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–35

```
16 Инициализирует — : Super(ObjectInitializer)
19 Операция — struct FConstructorStatics { FText NAME_Landscape; FConstructorStatics() : NAME_Landscape(LOCTEXT("Landscape", "Landscape")) { } }
27 Объявляет — static FConstructorStatics ConstructorStatics;
29 Ветка препроцессора — #if WITH_EDITORONLY_DATA
30   Вызывает MenuCategories.Add(ConstructorStatics.NAME_Landscape)
33   Вызывает Outputs.Reset()
```

<a id="sym-1454443"></a>

## UMaterialExpressionLandscapePhysicalMaterialOutput::UMaterialExpressionLandscapePhysicalMaterialOutput::FConstructorStatics::FConstructorStatics

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapePhysicalMaterialOutput.cpp, строка 22 · function

```
UMaterialExpressionLandscapePhysicalMaterialOutput::UMaterialExpressionLandscapePhysicalMaterialOutput::FConstructorStatics::FConstructorStatics()
```

AST · строки 22–25

```
23 Инициализирует — : NAME_Landscape(LOCTEXT("Landscape", "Landscape"))
24 Пустое тело функции.
```

<a id="sym-1454444"></a>

## UMaterialExpressionLandscapePhysicalMaterialOutput::GetCaption

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapePhysicalMaterialOutput.cpp, строка 39 · function

```
void UMaterialExpressionLandscapePhysicalMaterialOutput::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 39–42

```
41 Вызывает OutCaptions.Add(FString("Landscape Physical Material Output"))
```

<a id="sym-1454445"></a>

## UMaterialExpressionLandscapePhysicalMaterialOutput::GetInputsView

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapePhysicalMaterialOutput.cpp, строка 44 · function

```
TArrayView<FExpressionInput * > UMaterialExpressionLandscapePhysicalMaterialOutput::GetInputsView()
```

AST · строки 44–53

```
46 Вызывает CachedInputs.Empty()
47 Вызывает CachedInputs.Reserve(Inputs.Num())
48 Перебор — for (auto& Input : Inputs)
50   Вызывает CachedInputs.Add(&Input.Input)
52 Возвращает CachedInputs
```

<a id="sym-1454446"></a>

## UMaterialExpressionLandscapePhysicalMaterialOutput::GetInput

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapePhysicalMaterialOutput.cpp, строка 55 · function

```
FExpressionInput * UMaterialExpressionLandscapePhysicalMaterialOutput::GetInput(int32 InputIndex)
```

AST · строки 55–58

```
57 Возвращает Inputs.IsValidIndex(InputIndex) ? &Inputs[InputIndex].Input : nullptr
```

<a id="sym-1454447"></a>

## UMaterialExpressionLandscapePhysicalMaterialOutput::GetInputName

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapePhysicalMaterialOutput.cpp, строка 61 · function

```
FName UMaterialExpressionLandscapePhysicalMaterialOutput::GetInputName(int32 InputIndex) const
```

AST · строки 61–70

```
63 Объявляет — UPhysicalMaterial* PhysicalMaterial = Inputs[InputIndex].PhysicalMaterial;
64 Если (PhysicalMaterial != nullptr)
66   Возвращает PhysicalMaterial->GetFName()
69 Возвращает NAME_None
```

<a id="sym-1454448"></a>

## UMaterialExpressionLandscapePhysicalMaterialOutput::Compile

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapePhysicalMaterialOutput.cpp, строка 72 · function

```
int32 UMaterialExpressionLandscapePhysicalMaterialOutput::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 72–90

```
74 Если (Inputs.IsValidIndex(OutputIndex))
76   Если (Inputs[OutputIndex].PhysicalMaterial == nullptr)
78     Возвращает CompilerError(Compiler, TEXT("Physical material not set."))
81   Если (Inputs[OutputIndex].Input.Expression == nullptr)
83     Возвращает CompilerError(Compiler, TEXT("Input missing."))
86   Возвращает Compiler->CustomOutput(this, OutputIndex, Inputs[OutputIndex].Input.Compile(Compiler))
89 Возвращает INDEX_NONE
```

<a id="sym-1454449"></a>

## UMaterialExpressionLandscapePhysicalMaterialOutput::PostEditChangeProperty

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapePhysicalMaterialOutput.cpp, строка 92 · function

```
void UMaterialExpressionLandscapePhysicalMaterialOutput::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 92–107

```
94 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
96 Если (PropertyChangedEvent.MemberProperty)
98   Объявляет — const FName PropertyName = PropertyChangedEvent.MemberProperty->GetFName();
99   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UMaterialExpressionLandscapePhysicalMaterialOutput, Inputs))
101     Если (GraphNode)
103       Вызывает GraphNode->ReconstructNode()
```

<a id="sym-1454450"></a>

## UMaterialExpressionLandscapeVisibilityMask::UMaterialExpressionLandscapeVisibilityMask

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapeVisibilityMask.cpp, строка 22 · function

```
UMaterialExpressionLandscapeVisibilityMask::UMaterialExpressionLandscapeVisibilityMask(const FObjectInitializer & ObjectInitializer)
```

AST · строки 22–39

```
23 Инициализирует — : Super(ObjectInitializer)
26 Операция — struct FConstructorStatics { FText NAME_Landscape; FConstructorStatics() : NAME_Landscape(LOCTEXT("Landscape", "Landscape")) { } }
34 Объявляет — static FConstructorStatics ConstructorStatics;
36 Ветка препроцессора — #if WITH_EDITORONLY_DATA
37   Вызывает MenuCategories.Add(ConstructorStatics.NAME_Landscape)
```

<a id="sym-1454451"></a>

## UMaterialExpressionLandscapeVisibilityMask::UMaterialExpressionLandscapeVisibilityMask::FConstructorStatics::FConstructorStatics

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapeVisibilityMask.cpp, строка 29 · function

```
UMaterialExpressionLandscapeVisibilityMask::UMaterialExpressionLandscapeVisibilityMask::FConstructorStatics::FConstructorStatics()
```

AST · строки 29–32

```
30 Инициализирует — : NAME_Landscape(LOCTEXT("Landscape", "Landscape"))
31 Пустое тело функции.
```

<a id="sym-1454452"></a>

## UMaterialExpressionLandscapeVisibilityMask::Compile

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapeVisibilityMask.cpp, строка 42 · function

```
int32 UMaterialExpressionLandscapeVisibilityMask::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 42–47

```
44 Объявляет — const bool bTextureArrayEnabled = UE::Landscape::Private::UseWeightmapTextureArray(Compiler->GetShaderPlatform());
45 Объявляет — int32 MaskLayerCode = Compiler->StaticTerrainLayerWeight(ParameterName, Compiler->Constant(0.f), bTextureArrayEnabled);
46 Возвращает MaskLayerCode == INDEX_NONE ? Compiler->Constant(1.f) : Compiler->Sub(Compiler->Constant(1.f), MaskLayerCode)
```

<a id="sym-1454453"></a>

## UMaterialExpressionLandscapeVisibilityMask::GetReferencedTexture

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapeVisibilityMask.cpp, строка 51 · function

```
UObject * UMaterialExpressionLandscapeVisibilityMask::GetReferencedTexture() const
```

AST · строки 51–54

```
53 Возвращает GEngine->WeightMapPlaceholderTexture
```

<a id="sym-1454454"></a>

## UMaterialExpressionLandscapeVisibilityMask::GetReferencedTextures

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapeVisibilityMask.cpp, строка 56 · function

```
UMaterialExpression::ReferencedTextureArray UMaterialExpressionLandscapeVisibilityMask::GetReferencedTextures() const
```

AST · строки 56–59

```
58 Возвращает { GEngine->WeightMapPlaceholderTexture, GEngine->WeightMapArrayPlaceholderTexture }
```

<a id="sym-1454455"></a>

## UMaterialExpressionLandscapeVisibilityMask::GetLandscapeLayerNames

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapeVisibilityMask.cpp, строка 62 · function

```
void UMaterialExpressionLandscapeVisibilityMask::GetLandscapeLayerNames(TArray<FName> & OutLayers) const
```

Передаёт управление OutLayers.AddUnique с аргументами ParameterName. Сам вызов записан как отдельная инструкция.

AST · строки 62–65

```
64 Вызывает OutLayers.AddUnique(ParameterName)
```

<a id="sym-1454456"></a>

## UMaterialExpressionLandscapeVisibilityMask::GetCaption

Source/Runtime/Landscape/Private/Materials/MaterialExpressionLandscapeVisibilityMask.cpp, строка 67 · function

```
void UMaterialExpressionLandscapeVisibilityMask::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 67–70

```
69 Вызывает OutCaptions.Add(FString("Landscape Visibility Mask"))
```

<a id="sym-1454457"></a>

## ILandscapeBrushRenderCallAdapter_GlobalMergeLegacySupport_DEPRECATED::RenderAsBlueprintBrush

Source/Runtime/Landscape/Public/GlobalMergeLegacySupportUtil.h, строка 45 · function

```
UTextureRenderTarget2D * ILandscapeBrushRenderCallAdapter_GlobalMergeLegacySupport_DEPRECATED::RenderAsBlueprintBrush(const FLandscapeBrushParameters & InParameters,const FTransform & LandscapeTransform)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 45–45

```
45 Возвращает nullptr
```

<a id="sym-1454458"></a>

## ILandscapeBrushRenderCallAdapter_GlobalMergeLegacySupport_DEPRECATED::AffectsHeightmapAsBlueprintBrush

Source/Runtime/Landscape/Public/GlobalMergeLegacySupportUtil.h, строка 48 · function

```
bool ILandscapeBrushRenderCallAdapter_GlobalMergeLegacySupport_DEPRECATED::AffectsHeightmapAsBlueprintBrush() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 48–48

```
48 Возвращает false
```

<a id="sym-1454459"></a>

## ILandscapeBrushRenderCallAdapter_GlobalMergeLegacySupport_DEPRECATED::AffectsWeightmapLayerAsBlueprintBrush

Source/Runtime/Landscape/Public/GlobalMergeLegacySupportUtil.h, строка 49 · function

```
bool ILandscapeBrushRenderCallAdapter_GlobalMergeLegacySupport_DEPRECATED::AffectsWeightmapLayerAsBlueprintBrush(const FName & InLayerName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 49–49

```
49 Возвращает false
```

<a id="sym-1454460"></a>

## ILandscapeBrushRenderCallAdapter_GlobalMergeLegacySupport_DEPRECATED::AffectsVisibilityLayerAsBlueprintBrush

Source/Runtime/Landscape/Public/GlobalMergeLegacySupportUtil.h, строка 50 · function

```
bool ILandscapeBrushRenderCallAdapter_GlobalMergeLegacySupport_DEPRECATED::AffectsVisibilityLayerAsBlueprintBrush() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 50–50

```
50 Возвращает false
```

<a id="sym-1454461"></a>

## ILandscapeBrushRenderCallAdapter_GlobalMergeLegacySupport_DEPRECATED::InitializeAsBlueprintBrush

Source/Runtime/Landscape/Public/GlobalMergeLegacySupportUtil.h, строка 55 · function

```
void ILandscapeBrushRenderCallAdapter_GlobalMergeLegacySupport_DEPRECATED::InitializeAsBlueprintBrush(const FTransform & InLandscapeTransform,const FIntPoint & InLandscapeSize,const FIntPoint & InLandscapeRenderTargetSize)
```

AST · строки 55–57

```
57 Пустое тело функции.
```

<a id="sym-1454462"></a>

## ILandscapeBrushRenderCallAdapter_GlobalMergeLegacySupport_DEPRECATED::RenderLayerAsBlueprintBrush

Source/Runtime/Landscape/Public/GlobalMergeLegacySupportUtil.h, строка 60 · prototype

```
UTextureRenderTarget2D * ILandscapeBrushRenderCallAdapter_GlobalMergeLegacySupport_DEPRECATED::RenderLayerAsBlueprintBrush(const FLandscapeBrushParameters & InParameters)
```

Явное объявление · строки 60–60

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1454463"></a>

## FLandscapeBrushParameters::FLandscapeBrushParameters

Source/Runtime/Landscape/Public/LandscapeBlueprintBrushBase.h, строка 20 · prototype

```
FLandscapeBrushParameters::FLandscapeBrushParameters()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1454464"></a>

## FLandscapeBrushParameters::FLandscapeBrushParameters

Source/Runtime/Landscape/Public/LandscapeBlueprintBrushBase.h, строка 21 · prototype

```
FLandscapeBrushParameters::FLandscapeBrushParameters(bool bInIsHeightmapMerge,const FTransform & InRenderAreaWorldTransform,const FIntPoint & InRenderAreaSize,UTextureRenderTarget2D * InCombinedResult,const FName & InWeightmapLayerName=FName ())
```

[Разбор связанной реализации](symbols-1452.md#sym-1451864)

<a id="sym-1454465"></a>

## ALandscapeBlueprintBrushBase::Render

Source/Runtime/Landscape/Public/LandscapeBlueprintBrushBase.h, строка 88 · prototype

```
UTextureRenderTarget2D * ALandscapeBlueprintBrushBase::Render(bool InIsHeightmap,UTextureRenderTarget2D * InCombinedResult,const FName & InWeightmapLayerName)
```

Явное объявление · строки 88–88

```
88 Событие ALandscapeBlueprintBrushBase::Render допускает переопределение в Blueprint. Нативная точка реализации — Render_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1452.md#sym-1451867)

<a id="sym-1454466"></a>

## ALandscapeBlueprintBrushBase::RenderLayer

Source/Runtime/Landscape/Public/LandscapeBlueprintBrushBase.h, строка 91 · prototype

```
UTextureRenderTarget2D * ALandscapeBlueprintBrushBase::RenderLayer(const FLandscapeBrushParameters & InParameters)
```

Явное объявление · строки 91–91

```
91 Событие ALandscapeBlueprintBrushBase::RenderLayer допускает переопределение в Blueprint. Нативная точка реализации — RenderLayer_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1452.md#sym-1451868)

<a id="sym-1454467"></a>

## ALandscapeBlueprintBrushBase::RenderLayer_Native

Source/Runtime/Landscape/Public/LandscapeBlueprintBrushBase.h, строка 92 · prototype

```
UTextureRenderTarget2D * ALandscapeBlueprintBrushBase::RenderLayer_Native(const FLandscapeBrushParameters & InParameters)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451869)

<a id="sym-1454468"></a>

## ALandscapeBlueprintBrushBase::Initialize

Source/Runtime/Landscape/Public/LandscapeBlueprintBrushBase.h, строка 95 · prototype

```
void ALandscapeBlueprintBrushBase::Initialize(const FTransform & InLandscapeTransform,const FIntPoint & InLandscapeSize,const FIntPoint & InLandscapeRenderTargetSize)
```

Явное объявление · строки 95–95

```
95 Событие ALandscapeBlueprintBrushBase::Initialize допускает переопределение в Blueprint. Нативная точка реализации — Initialize_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-1454469"></a>

## ALandscapeBlueprintBrushBase::Initialize_Native

Source/Runtime/Landscape/Public/LandscapeBlueprintBrushBase.h, строка 96 · function

```
void ALandscapeBlueprintBrushBase::Initialize_Native(const FTransform & InLandscapeTransform,const FIntPoint & InLandscapeSize,const FIntPoint & InLandscapeRenderTargetSize)
```

AST · строки 96–96

```
96 Пустое тело функции.
```

<a id="sym-1454470"></a>

## ALandscapeBlueprintBrushBase::RequestLandscapeUpdate

Source/Runtime/Landscape/Public/LandscapeBlueprintBrushBase.h, строка 99 · prototype

```
void ALandscapeBlueprintBrushBase::RequestLandscapeUpdate(bool bInUserTriggered=false)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451871)

<a id="sym-1454471"></a>

## ALandscapeBlueprintBrushBase::GetBlueprintRenderDependencies

Source/Runtime/Landscape/Public/LandscapeBlueprintBrushBase.h, строка 102 · prototype

```
void ALandscapeBlueprintBrushBase::GetBlueprintRenderDependencies(TArray<UObject * > & OutStreamableAssets)
```

Явное объявление · строки 102–102

```
102 Объявляет событие ALandscapeBlueprintBrushBase::GetBlueprintRenderDependencies для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1454472"></a>

## ALandscapeBlueprintBrushBase::SetCanAffectHeightmap

Source/Runtime/Landscape/Public/LandscapeBlueprintBrushBase.h, строка 104 · prototype

```
void ALandscapeBlueprintBrushBase::SetCanAffectHeightmap(bool bInCanAffectHeightmap)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451872)

<a id="sym-1454473"></a>

## ALandscapeBlueprintBrushBase::SetCanAffectWeightmap

Source/Runtime/Landscape/Public/LandscapeBlueprintBrushBase.h, строка 105 · prototype

```
void ALandscapeBlueprintBrushBase::SetCanAffectWeightmap(bool bInCanAffectWeightmap)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451873)

<a id="sym-1454474"></a>

## ALandscapeBlueprintBrushBase::SetCanAffectVisibilityLayer

Source/Runtime/Landscape/Public/LandscapeBlueprintBrushBase.h, строка 106 · prototype

```
void ALandscapeBlueprintBrushBase::SetCanAffectVisibilityLayer(bool bInCanAffectVisibilityLayer)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451874)

<a id="sym-1454475"></a>

## ALandscapeBlueprintBrushBase::SetUsePowerOfTwoRenderTarget

Source/Runtime/Landscape/Public/LandscapeBlueprintBrushBase.h, строка 107 · prototype

```
void ALandscapeBlueprintBrushBase::SetUsePowerOfTwoRenderTarget(bool bInUsePowerOfTwoRenderTarget)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451875)

<a id="sym-1454476"></a>

## ALandscapeBlueprintBrushBase::GetRendererStateInfo

Source/Runtime/Landscape/Public/LandscapeBlueprintBrushBase.h, строка 111 · prototype

```
void ALandscapeBlueprintBrushBase::GetRendererStateInfo(const UE::Landscape::EditLayers::FMergeContext * InMergeContext,UE::Landscape::EditLayers::FEditLayerTargetTypeState & OutSupportedTargetTypeState,UE::Landscape::EditLayers::FEditLayerTargetTypeState & OutEnabledTargetTypeState,TArray<UE::Landscape::EditLayers::FTargetLayerGroup> & OutTargetLayerGroups) const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451876)

Комментарий исходника

```
~ Begin ILandscapeEditLayerRenderer implementation
```

<a id="sym-1454477"></a>

## ALandscapeBlueprintBrushBase::GetRenderFlags

Source/Runtime/Landscape/Public/LandscapeBlueprintBrushBase.h, строка 114 · function

```
UE::Landscape::EditLayers::ERenderFlags ALandscapeBlueprintBrushBase::GetRenderFlags(const UE::Landscape::EditLayers::FMergeContext * InMergeContext) const
```

AST · строки 114–114

```
114 Возвращает UE::Landscape::EditLayers::ERenderFlags::RenderMode_Immediate
```

<a id="sym-1454478"></a>

## ALandscapeBlueprintBrushBase::GetRenderItems

Source/Runtime/Landscape/Public/LandscapeBlueprintBrushBase.h, строка 115 · prototype

```
TArray<UE::Landscape::EditLayers::FEditLayerRenderItem> ALandscapeBlueprintBrushBase::GetRenderItems(const UE::Landscape::EditLayers::FMergeContext * InMergeContext) const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451878)

<a id="sym-1454479"></a>

## ALandscapeBlueprintBrushBase::RenderLayer

Source/Runtime/Landscape/Public/LandscapeBlueprintBrushBase.h, строка 116 · prototype

```
bool ALandscapeBlueprintBrushBase::RenderLayer(UE::Landscape::EditLayers::FRenderParams & RenderParams,UE::Landscape::FRDGBuilderRecorder & RDGBuilderRecorder)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451879)

<a id="sym-1454480"></a>

## ALandscapeBlueprintBrushBase::GetEditLayerRendererDebugName

Source/Runtime/Landscape/Public/LandscapeBlueprintBrushBase.h, строка 117 · prototype

```
FString ALandscapeBlueprintBrushBase::GetEditLayerRendererDebugName() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451881)

<a id="sym-1454481"></a>

## ALandscapeBlueprintBrushBase::GetEditLayerRendererStates

Source/Runtime/Landscape/Public/LandscapeBlueprintBrushBase.h, строка 121 · prototype

```
TArray<UE::Landscape::EditLayers::FEditLayerRendererState> ALandscapeBlueprintBrushBase::GetEditLayerRendererStates(const UE::Landscape::EditLayers::FMergeContext * InMergeContext)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451882)

Комментарий исходника

```
~ Begin UE::Landscape::EditLayers::IEditLayerRendererProvider implementation
```

<a id="sym-1454482"></a>

## ALandscapeBlueprintBrushBase::Execute

Source/Runtime/Landscape/Public/LandscapeBlueprintBrushBase.h, строка 124 · prototype

```
UTextureRenderTarget2D * ALandscapeBlueprintBrushBase::Execute(const FLandscapeBrushParameters & InParameters)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451866)

<a id="sym-1454483"></a>

## ALandscapeBlueprintBrushBase::CheckForErrors

Source/Runtime/Landscape/Public/LandscapeBlueprintBrushBase.h, строка 126 · prototype

```
void ALandscapeBlueprintBrushBase::CheckForErrors()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451897)

<a id="sym-1454484"></a>

## ALandscapeBlueprintBrushBase::GetRenderDependencies

Source/Runtime/Landscape/Public/LandscapeBlueprintBrushBase.h, строка 128 · prototype

```
void ALandscapeBlueprintBrushBase::GetRenderDependencies(TSet<UObject * > & OutDependencies)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451898)

<a id="sym-1454485"></a>

## ALandscapeBlueprintBrushBase::SetOwningLandscape

Source/Runtime/Landscape/Public/LandscapeBlueprintBrushBase.h, строка 130 · prototype

```
void ALandscapeBlueprintBrushBase::SetOwningLandscape(class ALandscape * InOwningLandscape)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451899)

<a id="sym-1454486"></a>

## ALandscapeBlueprintBrushBase::GetOwningLandscape

Source/Runtime/Landscape/Public/LandscapeBlueprintBrushBase.h, строка 131 · prototype

```
class:ALandscape * ALandscapeBlueprintBrushBase::GetOwningLandscape() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451900)

<a id="sym-1454487"></a>

## ALandscapeBlueprintBrushBase::CanAffectHeightmap

Source/Runtime/Landscape/Public/LandscapeBlueprintBrushBase.h, строка 136 · function

```
bool ALandscapeBlueprintBrushBase::CanAffectHeightmap() const
```

AST · строки 136–136

```
136 Возвращает AffectHeightmap
```

<a id="sym-1454488"></a>

## ALandscapeBlueprintBrushBase::CanAffectWeightmap

Source/Runtime/Landscape/Public/LandscapeBlueprintBrushBase.h, строка 137 · function

```
bool ALandscapeBlueprintBrushBase::CanAffectWeightmap() const
```

AST · строки 137–137

```
137 Возвращает AffectWeightmap
```

<a id="sym-1454489"></a>

## ALandscapeBlueprintBrushBase::CanAffectVisibilityLayer

Source/Runtime/Landscape/Public/LandscapeBlueprintBrushBase.h, строка 138 · function

```
bool ALandscapeBlueprintBrushBase::CanAffectVisibilityLayer() const
```

AST · строки 138–138

```
138 Возвращает AffectVisibilityLayer
```

<a id="sym-1454490"></a>

## ALandscapeBlueprintBrushBase::CanAffectWeightmapLayer

Source/Runtime/Landscape/Public/LandscapeBlueprintBrushBase.h, строка 139 · prototype

```
bool ALandscapeBlueprintBrushBase::CanAffectWeightmapLayer(const FName & InLayerName) const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451888)

<a id="sym-1454491"></a>

## ALandscapeBlueprintBrushBase::AffectsHeightmap

Source/Runtime/Landscape/Public/LandscapeBlueprintBrushBase.h, строка 140 · prototype

```
bool ALandscapeBlueprintBrushBase::AffectsHeightmap() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451889)

<a id="sym-1454492"></a>

## ALandscapeBlueprintBrushBase::AffectsWeightmap

Source/Runtime/Landscape/Public/LandscapeBlueprintBrushBase.h, строка 141 · prototype

```
bool ALandscapeBlueprintBrushBase::AffectsWeightmap() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451890)

<a id="sym-1454493"></a>

## ALandscapeBlueprintBrushBase::AffectsWeightmapLayer

Source/Runtime/Landscape/Public/LandscapeBlueprintBrushBase.h, строка 142 · prototype

```
bool ALandscapeBlueprintBrushBase::AffectsWeightmapLayer(const FName & InLayerName) const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451891)

<a id="sym-1454494"></a>

## ALandscapeBlueprintBrushBase::AffectsVisibilityLayer

Source/Runtime/Landscape/Public/LandscapeBlueprintBrushBase.h, строка 143 · prototype

```
bool ALandscapeBlueprintBrushBase::AffectsVisibilityLayer() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451892)

<a id="sym-1454495"></a>

## ALandscapeBlueprintBrushBase::SupportsBlueprintBrushTool

Source/Runtime/Landscape/Public/LandscapeBlueprintBrushBase.h, строка 144 · function

```
bool ALandscapeBlueprintBrushBase::SupportsBlueprintBrushTool() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 144–144

```
144 Возвращает true
```

<a id="sym-1454496"></a>

## ALandscapeBlueprintBrushBase::IsVisible

Source/Runtime/Landscape/Public/LandscapeBlueprintBrushBase.h, строка 146 · function

```
bool ALandscapeBlueprintBrushBase::IsVisible() const
```

AST · строки 146–146

```
146 Возвращает bIsVisible
```

<a id="sym-1454497"></a>

## ALandscapeBlueprintBrushBase::IsLayerUpdatePending

Source/Runtime/Landscape/Public/LandscapeBlueprintBrushBase.h, строка 147 · prototype

```
bool ALandscapeBlueprintBrushBase::IsLayerUpdatePending() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451886)

<a id="sym-1454498"></a>

## ALandscapeBlueprintBrushBase::SetIsVisible

Source/Runtime/Landscape/Public/LandscapeBlueprintBrushBase.h, строка 149 · prototype

```
void ALandscapeBlueprintBrushBase::SetIsVisible(bool bInIsVisible)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451887)

<a id="sym-1454499"></a>

## ALandscapeBlueprintBrushBase::ShouldTickIfViewportsOnly

Source/Runtime/Landscape/Public/LandscapeBlueprintBrushBase.h, строка 151 · prototype

```
bool ALandscapeBlueprintBrushBase::ShouldTickIfViewportsOnly() const
```

[Разбор связанной реализации](symbols-1452.md#sym-1451885)

<a id="sym-1454500"></a>

## ALandscapeBlueprintBrushBase::Tick

Source/Runtime/Landscape/Public/LandscapeBlueprintBrushBase.h, строка 152 · prototype

```
void ALandscapeBlueprintBrushBase::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451884)

<a id="sym-1454501"></a>

## ALandscapeBlueprintBrushBase::PostEditMove

Source/Runtime/Landscape/Public/LandscapeBlueprintBrushBase.h, строка 153 · prototype

```
void ALandscapeBlueprintBrushBase::PostEditMove(bool bFinished)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451893)

<a id="sym-1454502"></a>

## ALandscapeBlueprintBrushBase::PostEditChangeProperty

Source/Runtime/Landscape/Public/LandscapeBlueprintBrushBase.h, строка 154 · prototype

```
void ALandscapeBlueprintBrushBase::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1452.md#sym-1451894)

<a id="sym-1454503"></a>

## ALandscapeBlueprintBrushBase::PostEditUndo

Source/Runtime/Landscape/Public/LandscapeBlueprintBrushBase.h, строка 155 · prototype

```
void ALandscapeBlueprintBrushBase::PostEditUndo()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451895)

<a id="sym-1454504"></a>

## ALandscapeBlueprintBrushBase::Destroyed

Source/Runtime/Landscape/Public/LandscapeBlueprintBrushBase.h, строка 156 · prototype

```
void ALandscapeBlueprintBrushBase::Destroyed()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451896)

<a id="sym-1454505"></a>

## ALandscapeBlueprintBrushBase::PushDeferredLayersContentUpdate

Source/Runtime/Landscape/Public/LandscapeBlueprintBrushBase.h, строка 158 · prototype

```
void ALandscapeBlueprintBrushBase::PushDeferredLayersContentUpdate()
```

[Разбор связанной реализации](symbols-1452.md#sym-1451883)

<a id="sym-1454506"></a>

## ALandscapeBlueprintBrushBase::CanChangeIsSpatiallyLoadedFlag

Source/Runtime/Landscape/Public/LandscapeBlueprintBrushBase.h, строка 160 · function

```
bool ALandscapeBlueprintBrushBase::CanChangeIsSpatiallyLoadedFlag() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 160–160

```
160 Возвращает false
```

<a id="sym-1454507"></a>

## FLandscapeConfig::FLandscapeConfig

Source/Runtime/Landscape/Public/LandscapeConfigHelper.h, строка 30 · function

```
FLandscapeConfig::FLandscapeConfig(int32 InComponentNumSubSections,int32 InSubsectionSizeQuads,int32 InGridSizeInComponents)
```

AST · строки 30–35

```
31 Инициализирует — : ComponentNumSubsections(InComponentNumSubSections) , SubsectionSizeQuads(InSubsectionSizeQuads) , GridSizeInComponents(InGridSizeInComponents)
34 Пустое тело функции.
```

<a id="sym-1454508"></a>

## FLandscapeConfig::FLandscapeConfig

Source/Runtime/Landscape/Public/LandscapeConfigHelper.h, строка 37 · prototype

```
FLandscapeConfig::FLandscapeConfig(ULandscapeInfo * InLandscapeInfo)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452011)

<a id="sym-1454509"></a>

## FLandscapeConfig::GetComponentSizeQuads

Source/Runtime/Landscape/Public/LandscapeConfigHelper.h, строка 39 · function

```
int32 FLandscapeConfig::GetComponentSizeQuads() const
```

AST · строки 39–39

```
39 Возвращает SubsectionSizeQuads * ComponentNumSubsections
```

<a id="sym-1454510"></a>

## FLandscapeConfig::GetComponentSizeVerts

Source/Runtime/Landscape/Public/LandscapeConfigHelper.h, строка 40 · function

```
int32 FLandscapeConfig::GetComponentSizeVerts() const
```

AST · строки 40–40

```
40 Возвращает (SubsectionSizeQuads + 1) * ComponentNumSubsections
```

<a id="sym-1454511"></a>

## FLandscapeConfig::GetGridSizeQuads

Source/Runtime/Landscape/Public/LandscapeConfigHelper.h, строка 41 · function

```
int32 FLandscapeConfig::GetGridSizeQuads() const
```

AST · строки 41–41

```
41 Возвращает GetComponentSizeQuads() * GridSizeInComponents
```

<a id="sym-1454512"></a>

## FLandscapeConfigChange::FLandscapeConfigChange

Source/Runtime/Landscape/Public/LandscapeConfigHelper.h, строка 53 · function

```
FLandscapeConfigChange::FLandscapeConfigChange(int32 InComponentNumSubSections,int32 InSubsectionSizeQuads,int32 InGridSize,ELandscapeResizeMode InResizeMode,bool bInZeroBased)
```

AST · строки 53–58

```
54 Инициализирует — : FLandscapeConfig(InComponentNumSubSections, InSubsectionSizeQuads, InGridSize) , ResizeMode(InResizeMode) , bZeroBased(bInZeroBased)
57 Пустое тело функции.
```

<a id="sym-1454513"></a>

## FLandscapeConfigChange::Validate

Source/Runtime/Landscape/Public/LandscapeConfigHelper.h, строка 60 · prototype

```
bool FLandscapeConfigChange::Validate() const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452012)

<a id="sym-1454514"></a>

## FLandscapeConfigHelper::FindOrAddLandscapeStreamingProxy

Source/Runtime/Landscape/Public/LandscapeConfigHelper.h, строка 69 · prototype

```
ALandscapeProxy * FLandscapeConfigHelper::FindOrAddLandscapeStreamingProxy(ULandscapeInfo * InLandscapeInfo,const FIntPoint & InSectionBase)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452013)

<a id="sym-1454515"></a>

## FLandscapeConfigHelper::ChangeConfiguration

Source/Runtime/Landscape/Public/LandscapeConfigHelper.h, строка 70 · prototype

```
ULandscapeInfo * FLandscapeConfigHelper::ChangeConfiguration(ULandscapeInfo * InLandscapeInfo,const FLandscapeConfigChange & InNewConfig,TSet<AActor * > & OutActorsToDelete,TSet<AActor * > & OutModifiedActors)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452026)

<a id="sym-1454516"></a>

## FLandscapeConfigHelper::ChangeGridSize

Source/Runtime/Landscape/Public/LandscapeConfigHelper.h, строка 71 · prototype

```
bool FLandscapeConfigHelper::ChangeGridSize(ULandscapeInfo * InLandscapeInfo,uint32 InNewGridSizeInComponents,TSet<AActor * > & OutActorsToDelete)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452016)

<a id="sym-1454517"></a>

## FLandscapeConfigHelper::PartitionLandscape

Source/Runtime/Landscape/Public/LandscapeConfigHelper.h, строка 72 · prototype

```
bool FLandscapeConfigHelper::PartitionLandscape(UWorld * InWorld,ULandscapeInfo * InLandscapeInfo,uint32 InGridSizeInComponents)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452019)

<a id="sym-1454518"></a>

## FLandscapeConfigHelper::FindOrAddLandscapeStreamingProxy

Source/Runtime/Landscape/Public/LandscapeConfigHelper.h, строка 75 · prototype

```
ALandscapeProxy * FLandscapeConfigHelper::FindOrAddLandscapeStreamingProxy(UActorPartitionSubsystem * ActorPartitionSubsystem,ULandscapeInfo * LandscapeInfo,const UActorPartitionSubsystem::FCellCoord & CellCoord)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452014)

<a id="sym-1454519"></a>

## FLandscapeConfigHelper::CopyRegionToComponent

Source/Runtime/Landscape/Public/LandscapeConfigHelper.h, строка 76 · prototype

```
void FLandscapeConfigHelper::CopyRegionToComponent(ULandscapeInfo * LandscapeInfo,const FIntRect & Region,bool bResample,ULandscapeComponent * Component)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452022)

<a id="sym-1454520"></a>

## FLandscapeConfigHelper::ExtractLandscapeData

Source/Runtime/Landscape/Public/LandscapeConfigHelper.h, строка 77 · prototype

```
void FLandscapeConfigHelper::ExtractLandscapeData(ULandscapeInfo * LandscapeInfo,const FIntRect & Region,const FGuid & LayerGuid,TArray<uint16> & OutHeightData,TArray<FLandscapeImportLayerInfo> & OutImportMaterialLayerInfos)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452021)

<a id="sym-1454521"></a>

## FLandscapeConfigHelper::MoveSplinesToLandscape

Source/Runtime/Landscape/Public/LandscapeConfigHelper.h, строка 78 · prototype

```
void FLandscapeConfigHelper::MoveSplinesToLandscape(ULandscapeInfo * InLandscapeInfo,ALandscapeProxy * InLandscape,float InScaleFactor)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452023)

<a id="sym-1454522"></a>

## FLandscapeConfigHelper::MoveFoliageToLandscape

Source/Runtime/Landscape/Public/LandscapeConfigHelper.h, строка 79 · prototype

```
void FLandscapeConfigHelper::MoveFoliageToLandscape(ULandscapeInfo * InLandscapeInfo,ULandscapeInfo * InNewLandscapeInfo)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452025)

<a id="sym-1454523"></a>

## FLandscapeConfigHelper::CopyData

Source/Runtime/Landscape/Public/LandscapeConfigHelper.h, строка 83 · function

```
void FLandscapeConfigHelper::CopyData(const TArray<T> & InData,TArray<T> & OutData,const FIntRect & InSrcRegion,const FIntRect & InDestRegion,bool bInResample)
```

AST · строки 83–93

```
85 Если (bInResample)
87   Вызывает ResampleData(InData, OutData, InSrcRegion, InDestRegion)
89 Иначе
91   Вызывает ExpandData(InData, OutData, InSrcRegion, InDestRegion, true)
```

<a id="sym-1454524"></a>

## FLandscapeConfigHelper::ExpandData

Source/Runtime/Landscape/Public/LandscapeConfigHelper.h, строка 96 · function

```
void FLandscapeConfigHelper::ExpandData(const TArray<T> & InData,TArray<T> & OutData,const FIntRect & InSrcRegion,const FIntRect & InDestRegion,bool bOffset)
```

AST · строки 96–140

```
99 Объявляет — const int32 SrcWidth = InSrcRegion.Width() + 1;
100 Объявляет — const int32 SrcHeight = InSrcRegion.Height() + 1;
101 Объявляет — const int32 DstWidth = InDestRegion.Width() + 1;
102 Объявляет — const int32 DstHeight = InDestRegion.Height() + 1;
103 Объявляет — const int32 OffsetX = bOffset ? InDestRegion.Min.X - InSrcRegion.Min.X : 0;
104 Объявляет — const int32 OffsetY = bOffset ? InDestRegion.Min.Y - InSrcRegion.Min.Y : 0;
106 Вызывает OutData.Empty(DstWidth * DstHeight)
107 Вызывает OutData.AddUninitialized(DstWidth * DstHeight)
109 Цикл — for (int32 DstY = 0; DstY < DstHeight; ++DstY)
111   Объявляет — const int32 SrcY = FMath::Clamp<int32>(DstY + OffsetY, 0, SrcHeight - 1);
114   Объявляет — const T PadLeft = InData[SrcY * SrcWidth];
115   Объявляет — int32 EndPadLeft = FMath::Min<int32>(-OffsetX, DstWidth);
116   Цикл — for (int32 DstX = 0; DstX < EndPadLeft; ++DstX)
118     Записывает в OutData[DstY * DstWidth + DstX] значение PadLeft
122   Объявляет — const int32 DstX = FMath::Max(0, -OffsetX);
123   Объявляет — const int32 SrcX = FMath::Clamp<int32>(DstX + OffsetX, 0, SrcWidth - 1);
126   Объявляет — const int32 CopySize = FMath::Min<int32>(SrcWidth - SrcX, DstWidth - DstX) * sizeof(T);
127   Если (CopySize > 0)
129     Вызывает FMemory::Memcpy(&OutData[DstY * DstWidth + DstX], &InData[SrcY * SrcWidth + SrcX], CopySize)
133   Объявляет — const T PadRight = InData[SrcY * SrcWidth + SrcWidth - 1];
134   Объявляет — int32 StartPadRight = FMath::Max<int32>(-OffsetX + SrcWidth, 0);
135   Цикл — for (int32 DstX = StartPadRight; DstX < DstWidth; ++DstX)
137     Записывает в OutData[DstY * DstWidth + DstX] значение PadRight
```

<a id="sym-1454525"></a>

## FLandscapeConfigHelper::CopySubregion

Source/Runtime/Landscape/Public/LandscapeConfigHelper.h, строка 143 · function

```
void FLandscapeConfigHelper::CopySubregion(const TArrayView<T> & InData,TArray<T> & OutData,const FIntRect & InSrcRegion,uint32 InSrcDataPitch)
```

AST · строки 143–166

```
145 Вызывает check(InData.Size() >= InSrcRegion.Area())
147 Объявляет — const int32 SrcWidth = InSrcRegion.Width();
148 Объявляет — const int32 SrcHeight = InSrcRegion.Height();
150 Вызывает OutData.Empty(SrcWidth * SrcHeight)
151 Вызывает OutData.AddUninitialized(SrcWidth * SrcHeight)
153 Цикл — for (int32 Y = 0; Y < SrcHeight; ++Y)
155   Цикл — for (int32 X = 0; X < SrcWidth; ++X)
157     Объявляет — const int32 SrcX = X + InSrcRegion.Min.X;
158     Объявляет — const int32 SrcY = Y + InSrcRegion.Min.Y;
160     Объявляет — const int32 SrcIndex = SrcX + SrcY * InSrcDataPitch;
161     Объявляет — const int32 DstIndex = X + Y * InSrcRegion.Width();
163     Записывает в OutData[DstIndex] значение InData[SrcIndex]
```

<a id="sym-1454526"></a>

## FLandscapeConfigHelper::ResampleData

Source/Runtime/Landscape/Public/LandscapeConfigHelper.h, строка 169 · function

```
void FLandscapeConfigHelper::ResampleData(const TArray<T> & InData,TArray<T> & OutData,const FIntRect & InSrcRegion,const FIntRect & InDestRegion)
```

AST · строки 169–201

```
172 Объявляет — const int32 SrcWidth = InSrcRegion.Width() + 1;
173 Объявляет — const int32 SrcHeight = InSrcRegion.Height() + 1;
174 Объявляет — const int32 DestWidth = InDestRegion.Width() + 1;
175 Объявляет — const int32 DestHeight = InDestRegion.Height() + 1;
177 Вызывает OutData.Empty(DestWidth * DestHeight)
178 Вызывает OutData.AddUninitialized(DestWidth * DestHeight)
180 Объявляет — const float XScale = (float)(SrcWidth - 1) / (DestWidth - 1);
181 Объявляет — const float YScale = (float)(SrcHeight - 1) / (DestHeight - 1);
182 Цикл — for (int32 Y = 0; Y < DestHeight; ++Y)
184   Цикл — for (int32 X = 0; X < DestWidth; ++X)
186     Объявляет — const float OldY = Y * YScale;
187     Объявляет — const float OldX = X * XScale;
188     Объявляет — const int32 X0 = FMath::FloorToInt(OldX);
189     Объявляет — const int32 X1 = FMath::Min(FMath::FloorToInt(OldX) + 1, SrcWidth - 1);
190     Объявляет — const int32 Y0 = FMath::FloorToInt(OldY);
191     Объявляет — const int32 Y1 = FMath::Min(FMath::FloorToInt(OldY) + 1, SrcHeight - 1);
192     Объявляет — const T& Original00 = InData[Y0 * SrcWidth + X0];
193     Объявляет — const T& Original10 = InData[Y0 * SrcWidth + X1];
194     Объявляет — const T& Original01 = InData[Y1 * SrcWidth + X0];
195     Объявляет — const T& Original11 = InData[Y1 * SrcWidth + X1];
196     Объявляет — int32 Index = Y * DestWidth + X;
197     Вызывает check(Index < OutData.Num())
198     Записывает в OutData[Y * DestWidth + X] значение FMath::BiLerp(Original00, Original10, Original01, Original11, FMath::Fractional(OldX), FMath::Fractional(OldY))
```

<a id="sym-1454527"></a>

## LandscapeDataAccess::GetLocalHeight

Source/Runtime/Landscape/Public/LandscapeDataAccess.h, строка 30 · function

```
float LandscapeDataAccess::GetLocalHeight(uint16 Height)
```

AST · строки 30–33

```
32 Возвращает (static_cast<float>(Height) - MidValue) * LANDSCAPE_ZSCALE
```

<a id="sym-1454528"></a>

## LandscapeDataAccess::GetTexHeight

Source/Runtime/Landscape/Public/LandscapeDataAccess.h, строка 35 · function

```
uint16 LandscapeDataAccess::GetTexHeight(float Height)
```

AST · строки 35–38

```
37 Возвращает static_cast<uint16>(FMath::RoundToInt(FMath::Clamp<float>(Height * LANDSCAPE_INV_ZSCALE + MidValue, 0.f, MaxValue)))
```

<a id="sym-1454529"></a>

## LandscapeDataAccess::PackHeight

Source/Runtime/Landscape/Public/LandscapeDataAccess.h, строка 40 · function

```
FColor LandscapeDataAccess::PackHeight(uint16 Height)
```

AST · строки 40–46

```
42 Объявляет — FColor Color(ForceInit);
43 Записывает в Color.R значение Height >> 8
44 Записывает в Color.G значение Height & 255
45 Возвращает MoveTemp(Color)
```

<a id="sym-1454530"></a>

## LandscapeDataAccess::UnpackHeight

Source/Runtime/Landscape/Public/LandscapeDataAccess.h, строка 48 · function

```
float LandscapeDataAccess::UnpackHeight(const FColor & InHeightmapSample)
```

AST · строки 48–52

```
50 Объявляет — uint16 Height = (uint16)(InHeightmapSample.R << 8) | (uint16)InHeightmapSample.G;
51 Возвращает GetLocalHeight(Height)
```

<a id="sym-1454531"></a>

## LandscapeDataAccess::PackNormal

Source/Runtime/Landscape/Public/LandscapeDataAccess.h, строка 54 · function

```
FColor LandscapeDataAccess::PackNormal(const FVector & InNormal)
```

AST · строки 54–62

```
56 Объявляет — const FVector Normal = InNormal.GetSafeNormal();
58 Объявляет — FColor Color(ForceInit);
59 Записывает в Color.B значение static_cast<uint8>(FMath::Clamp(Normal.X * 127.5 + 127.5, 0.0f, 255.0f))
60 Записывает в Color.A значение static_cast<uint8>(FMath::Clamp(Normal.Y * 127.5 + 127.5, 0.0f, 255.0f))
61 Возвращает MoveTemp(Color)
```

<a id="sym-1454532"></a>

## LandscapeDataAccess::UnpackNormal

Source/Runtime/Landscape/Public/LandscapeDataAccess.h, строка 64 · function

```
FVector LandscapeDataAccess::UnpackNormal(const FColor & InHeightmapSample)
```

AST · строки 64–71

```
66 Объявляет — FVector Normal;
67 Записывает в Normal.X значение 2.f * static_cast<float>(InHeightmapSample.B) / 255.f - 1.f
68 Записывает в Normal.Y значение 2.f * static_cast<float>(InHeightmapSample.A) / 255.f - 1.f
69 Записывает в Normal.Z значение FMath::Sqrt(FMath::Max(1.0f - (FMath::Square(Normal.X) + FMath::Square(Normal.Y)), 0.0f))
70 Возвращает Normal
```

<a id="sym-1454533"></a>

## LandscapeDataAccess::GetDefaultPackedHeightColor

Source/Runtime/Landscape/Public/LandscapeDataAccess.h, строка 73 · function

```
FColor LandscapeDataAccess::GetDefaultPackedHeightColor()
```

AST · строки 73–78

```
75 Объявляет — const uint16 DefaultHeight = static_cast<uint16>(MidValue);
76 Объявляет — const uint8 DefaultNormal = static_cast<uint8>(MidNormalValue);
77 Возвращает FColor(DefaultHeight >> 8, DefaultHeight & 255, DefaultNormal, DefaultNormal)
```

<a id="sym-1454534"></a>

## FLandscapeDataInterface::FLockedMipDataInfo::FLockedMipDataInfo

Source/Runtime/Landscape/Public/LandscapeDataAccess.h, строка 95 · function

```
FLandscapeDataInterface::FLockedMipDataInfo::FLockedMipDataInfo()
```

AST · строки 95–97

```
96 Инициализирует — : LockCount(0)
97 Пустое тело функции.
```

<a id="sym-1454535"></a>

## FLandscapeDataInterface::FLandscapeDataInterface

Source/Runtime/Landscape/Public/LandscapeDataAccess.h, строка 106 · function

```
FLandscapeDataInterface::FLandscapeDataInterface()
```

AST · строки 106–107

```
107 Пустое тело функции.
```

<a id="sym-1454536"></a>

## FLandscapeDataInterface::LockMip

Source/Runtime/Landscape/Public/LandscapeDataAccess.h, строка 109 · function

```
void * FLandscapeDataInterface::LockMip(UTexture2D * Texture,int32 MipLevel)
```

AST · строки 109–131

```
111 Вызывает check(Texture->Source.IsValid())
112 Вызывает check(MipLevel < Texture->Source.GetNumMips())
114 Объявляет — TArray<FLockedMipDataInfo>* MipInfo = LockedMipInfoMap.Find(Texture);
115 Если ( MipInfo == nullptr )
117   Записывает в MipInfo значение &LockedMipInfoMap.Add(Texture, TArray<FLockedMipDataInfo>() )
118   Цикл — for (int32 i = 0; i < Texture->Source.GetNumMips(); ++i)
120     Вызывает MipInfo->Add(FLockedMipDataInfo())
124 Если ( (*MipInfo)[MipLevel].MipData.Num() == 0 )
126   Вызывает verify( Texture->Source.GetMipData((*MipInfo)[MipLevel].MipData, MipLevel) )
128 Операция — (*MipInfo)[MipLevel].LockCount++
130 Возвращает (*MipInfo)[MipLevel].MipData.GetData()
```

<a id="sym-1454537"></a>

## FLandscapeDataInterface::UnlockMip

Source/Runtime/Landscape/Public/LandscapeDataAccess.h, строка 133 · function

```
void FLandscapeDataInterface::UnlockMip(UTexture2D * Texture,int32 MipLevel)
```

AST · строки 133–146

```
135 Объявляет — TArray<FLockedMipDataInfo>* MipInfo = LockedMipInfoMap.Find(Texture);
136 Вызывает check(MipInfo)
138 Если ((*MipInfo)[MipLevel].LockCount <= 0)
139   Завершает вызов без значения
140 Операция — (*MipInfo)[MipLevel].LockCount--
141 Если ( (*MipInfo)[MipLevel].LockCount == 0 )
143   Вызывает check( (*MipInfo)[MipLevel].MipData.Num() != 0 )
144   Вызывает (*MipInfo)[MipLevel].MipData.Empty()
```

<a id="sym-1454538"></a>

## FLandscapeComponentDataInterfaceBase::FLandscapeComponentDataInterfaceBase

Source/Runtime/Landscape/Public/LandscapeDataAccess.h, строка 155 · function

```
FLandscapeComponentDataInterfaceBase::FLandscapeComponentDataInterfaceBase()
```

AST · строки 155–155

```
155 Пустое тело функции.
```

<a id="sym-1454539"></a>

## FLandscapeComponentDataInterfaceBase::FLandscapeComponentDataInterfaceBase

Source/Runtime/Landscape/Public/LandscapeDataAccess.h, строка 156 · prototype

```
FLandscapeComponentDataInterfaceBase::FLandscapeComponentDataInterfaceBase(ULandscapeComponent * InComponent,int32 InMipLevel,bool InWorkOnEditingLayer=true)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452088)

<a id="sym-1454540"></a>

## FLandscapeComponentDataInterfaceBase::VertexIndexToXY

Source/Runtime/Landscape/Public/LandscapeDataAccess.h, строка 159 · function

```
void FLandscapeComponentDataInterfaceBase::VertexIndexToXY(int32 VertexIndex,int32 & OutX,int32 & OutY) const
```

AST · строки 159–163

```
161 Записывает в OutX значение VertexIndex % ComponentSizeVerts
162 Записывает в OutY значение VertexIndex / ComponentSizeVerts
```

<a id="sym-1454541"></a>

## FLandscapeComponentDataInterfaceBase::QuadIndexToXY

Source/Runtime/Landscape/Public/LandscapeDataAccess.h, строка 166 · function

```
void FLandscapeComponentDataInterfaceBase::QuadIndexToXY(int32 QuadIndex,int32 & OutX,int32 & OutY) const
```

AST · строки 166–170

```
168 Записывает в OutX значение QuadIndex % (ComponentSizeVerts-1)
169 Записывает в OutY значение QuadIndex / (ComponentSizeVerts-1)
```

<a id="sym-1454542"></a>

## FLandscapeComponentDataInterfaceBase::VertexXYToIndex

Source/Runtime/Landscape/Public/LandscapeDataAccess.h, строка 172 · function

```
int32 FLandscapeComponentDataInterfaceBase::VertexXYToIndex(int32 VertX,int32 VertY) const
```

AST · строки 172–175

```
174 Возвращает VertY * ComponentSizeVerts + VertX
```

<a id="sym-1454543"></a>

## FLandscapeComponentDataInterfaceBase::ComponentXYToSubsectionXY

Source/Runtime/Landscape/Public/LandscapeDataAccess.h, строка 177 · function

```
void FLandscapeComponentDataInterfaceBase::ComponentXYToSubsectionXY(int32 CompX,int32 CompY,int32 & SubNumX,int32 & SubNumY,int32 & SubX,int32 & SubY) const
```

AST · строки 177–199

```
181 Записывает в SubNumX значение (CompX-1) / (SubsectionSizeVerts - 1)
182 Записывает в SubNumY значение (CompY-1) / (SubsectionSizeVerts - 1)
183 Записывает в SubX значение (CompX-1) % (SubsectionSizeVerts - 1) + 1
184 Записывает в SubY значение (CompY-1) % (SubsectionSizeVerts - 1) + 1
188 Если ( SubNumX < 0 )
190   Записывает в SubNumX значение 0
191   Записывает в SubX значение 0
194 Если ( SubNumY < 0 )
196   Записывает в SubNumY значение 0
197   Записывает в SubY значение 0
```

<a id="sym-1454544"></a>

## FLandscapeComponentDataInterfaceBase::VertexXYToTexelXY

Source/Runtime/Landscape/Public/LandscapeDataAccess.h, строка 201 · function

```
void FLandscapeComponentDataInterfaceBase::VertexXYToTexelXY(int32 VertX,int32 VertY,int32 & OutX,int32 & OutY) const
```

AST · строки 201–208

```
203 Объявляет — int32 SubNumX, SubNumY, SubX, SubY;
204 Вызывает ComponentXYToSubsectionXY(VertX, VertY, SubNumX, SubNumY, SubX, SubY)
206 Записывает в OutX значение SubNumX * SubsectionSizeVerts + SubX
207 Записывает в OutY значение SubNumY * SubsectionSizeVerts + SubY
```

<a id="sym-1454545"></a>

## FLandscapeComponentDataInterfaceBase::VertexIndexToTexel

Source/Runtime/Landscape/Public/LandscapeDataAccess.h, строка 210 · function

```
int32 FLandscapeComponentDataInterfaceBase::VertexIndexToTexel(int32 VertexIndex) const
```

AST · строки 210–217

```
212 Объявляет — int32 VertX, VertY;
213 Вызывает VertexIndexToXY(VertexIndex, VertX, VertY)
214 Объявляет — int32 TexelX, TexelY;
215 Вызывает VertexXYToTexelXY(VertX, VertY, TexelX, TexelY)
216 Возвращает TexelXYToIndex(TexelX, TexelY)
```

<a id="sym-1454546"></a>

## FLandscapeComponentDataInterfaceBase::TexelXYToIndex

Source/Runtime/Landscape/Public/LandscapeDataAccess.h, строка 219 · function

```
int32 FLandscapeComponentDataInterfaceBase::TexelXYToIndex(int32 TexelX,int32 TexelY) const
```

AST · строки 219–222

```
221 Возвращает TexelY * ComponentNumSubsections * SubsectionSizeVerts + TexelX
```

<a id="sym-1454547"></a>

## FLandscapeComponentDataInterfaceBase::GetHeight

Source/Runtime/Landscape/Public/LandscapeDataAccess.h, строка 224 · function

```
uint16 FLandscapeComponentDataInterfaceBase::GetHeight(int32 LocalX,int32 LocalY,const TArray<FColor> & HeightAndNormals) const
```

AST · строки 224–228

```
226 Объявляет — const FColor* Texel = GetHeightData(LocalX, LocalY, HeightAndNormals);
227 Возвращает (uint16)(Texel->R << 8) | (uint16)Texel->G
```

<a id="sym-1454548"></a>

## FLandscapeComponentDataInterfaceBase::GetScaleFactor

Source/Runtime/Landscape/Public/LandscapeDataAccess.h, строка 230 · function

```
float FLandscapeComponentDataInterfaceBase::GetScaleFactor() const
```

AST · строки 230–233

```
232 Возвращает (float)ComponentSizeQuads / (float)(ComponentSizeVerts - 1)
```

<a id="sym-1454549"></a>

## FLandscapeComponentDataInterfaceBase::GetLocalVertex

Source/Runtime/Landscape/Public/LandscapeDataAccess.h, строка 235 · function

```
FVector FLandscapeComponentDataInterfaceBase::GetLocalVertex(int32 LocalX,int32 LocalY,const TArray<FColor> & HeightAndNormals) const
```

AST · строки 235–240

```
237 Объявляет — const float ScaleFactor = GetScaleFactor();
239 Возвращает FVector(ScaleFactor * (float)LocalX, ScaleFactor * (float)LocalY, LandscapeDataAccess::GetLocalHeight(GetHeight(LocalX, LocalY, HeightAndNormals)))
```

<a id="sym-1454550"></a>

## FLandscapeComponentDataInterfaceBase::GetLocalHeight

Source/Runtime/Landscape/Public/LandscapeDataAccess.h, строка 242 · function

```
float FLandscapeComponentDataInterfaceBase::GetLocalHeight(int32 LocalX,int32 LocalY,const TArray<FColor> & HeightAndNormals) const
```

AST · строки 242–245

```
244 Возвращает LandscapeDataAccess::GetLocalHeight(GetHeight(LocalX, LocalY, HeightAndNormals))
```

<a id="sym-1454551"></a>

## FLandscapeComponentDataInterfaceBase::GetHeightData

Source/Runtime/Landscape/Public/LandscapeDataAccess.h, строка 247 · function

```
const FColor * FLandscapeComponentDataInterfaceBase::GetHeightData(int32 LocalX,int32 LocalY,const TArray<FColor> & HeightAndNormals) const
```

AST · строки 247–257

```
249 Ветка препроцессора — #if LANDSCAPE_VALIDATE_DATA_ACCESS
250   Вызывает check(LocalX >= 0 && LocalY >= 0 && LocalX < ComponentSizeVerts&& LocalY < HeightmapStride)
253 Объявляет — int32 TexelX, TexelY;
254 Вызывает VertexXYToTexelXY(LocalX, LocalY, TexelX, TexelY)
256 Возвращает &HeightAndNormals[TexelX + HeightmapComponentOffsetX + (TexelY + HeightmapComponentOffsetY) * HeightmapStride]
```

<a id="sym-1454552"></a>

## FLandscapeComponentDataInterfaceBase::GetLocalTangentVectors

Source/Runtime/Landscape/Public/LandscapeDataAccess.h, строка 259 · function

```
void FLandscapeComponentDataInterfaceBase::GetLocalTangentVectors(int32 LocalX,int32 LocalY,FVector & LocalTangentX,FVector & LocalTangentY,FVector & LocalTangentZ,const TArray<FColor> & HeightAndNormals) const
```

AST · строки 259–266

```
262 Объявляет — const FColor* Data = GetHeightData(LocalX, LocalY, HeightAndNormals);
263 Записывает в LocalTangentZ значение LandscapeDataAccess::UnpackNormal(*Data)
264 Записывает в LocalTangentX значение FVector(-LocalTangentZ.Z, 0.f, LocalTangentZ.X)
265 Записывает в LocalTangentY значение FVector(0.f, LocalTangentZ.Z, -LocalTangentZ.Y)
```

<a id="sym-1454553"></a>

## FLandscapeComponentDataInterfaceBase::GetComponentSizeVerts

Source/Runtime/Landscape/Public/LandscapeDataAccess.h, строка 268 · function

```
int32 FLandscapeComponentDataInterfaceBase::GetComponentSizeVerts() const
```

AST · строки 268–268

```
268 Возвращает ComponentSizeVerts
```

<a id="sym-1454554"></a>

## FLandscapeComponentDataInterface::FLandscapeComponentDataInterface

Source/Runtime/Landscape/Public/LandscapeDataAccess.h, строка 293 · prototype

```
FLandscapeComponentDataInterface::FLandscapeComponentDataInterface(ULandscapeComponent * InComponent,int32 InMipLevel=0,bool InWorkOnEditingLayer=true)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452089)

Комментарий исходника

```
tors
```

<a id="sym-1454555"></a>

## FLandscapeComponentDataInterface::~FLandscapeComponentDataInterface

Source/Runtime/Landscape/Public/LandscapeDataAccess.h, строка 294 · prototype

```
FLandscapeComponentDataInterface::~FLandscapeComponentDataInterface()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452090)

<a id="sym-1454556"></a>

## FLandscapeComponentDataInterface::GetRawHeightData

Source/Runtime/Landscape/Public/LandscapeDataAccess.h, строка 296 · function

```
FColor * FLandscapeComponentDataInterface::GetRawHeightData() const
```

AST · строки 296–299

```
298 Возвращает HeightMipData
```

<a id="sym-1454557"></a>

## FLandscapeComponentDataInterface::SetRawHeightData

Source/Runtime/Landscape/Public/LandscapeDataAccess.h, строка 301 · function

```
void FLandscapeComponentDataInterface::SetRawHeightData(FColor * NewHeightData)
```

Выполняет присваивание HeightMipData из NewHeightData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 301–304

```
303 Записывает в HeightMipData значение NewHeightData
```

<a id="sym-1454558"></a>

## FLandscapeComponentDataInterface::GetHeightmapSizeX

Source/Runtime/Landscape/Public/LandscapeDataAccess.h, строка 306 · prototype

```
int32 FLandscapeComponentDataInterface::GetHeightmapSizeX(int32 MipIndex) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452098)

<a id="sym-1454559"></a>

## FLandscapeComponentDataInterface::GetHeightmapSizeY

Source/Runtime/Landscape/Public/LandscapeDataAccess.h, строка 307 · prototype

```
int32 FLandscapeComponentDataInterface::GetHeightmapSizeY(int32 MipIndex) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452099)

<a id="sym-1454560"></a>

## FLandscapeComponentDataInterface::GetHeightmapTextureData

Source/Runtime/Landscape/Public/LandscapeDataAccess.h, строка 310 · prototype

```
void FLandscapeComponentDataInterface::GetHeightmapTextureData(TArray<FColor> & OutData,bool bOkToFail=false)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452091)

Комментарий исходника

```
Return the raw heightmap data exactly same size for Heightmap texture which belong to only this component
```

<a id="sym-1454561"></a>

## FLandscapeComponentDataInterface::GetWeightmapTextureData

Source/Runtime/Landscape/Public/LandscapeDataAccess.h, строка 312 · prototype

```
bool FLandscapeComponentDataInterface::GetWeightmapTextureData(ULandscapeLayerInfoObject * InLayerInfo,TArray<uint8> & OutData,bool bInUseEditingWeightmap=false,bool bInRemoveSubsectionDuplicates=false)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452092)

<a id="sym-1454562"></a>

## FLandscapeComponentDataInterface::GetHeightData

Source/Runtime/Landscape/Public/LandscapeDataAccess.h, строка 314 · function

```
FColor * FLandscapeComponentDataInterface::GetHeightData(int32 LocalX,int32 LocalY) const
```

AST · строки 314–327

```
316 Ветка препроцессора — #if LANDSCAPE_VALIDATE_DATA_ACCESS
317   Вызывает checkSlow(IsInParallelGameThread() || IsInGameThread())
318   Вызывает check(Component)
319   Вызывает check(HeightMipData)
320   Вызывает check(LocalX >=0 && LocalY >=0 && LocalX < ComponentSizeVerts && LocalY < ComponentSizeVerts)
323 Объявляет — int32 TexelX, TexelY;
324 Вызывает VertexXYToTexelXY(LocalX, LocalY, TexelX, TexelY)
326 Возвращает &HeightMipData[TexelX + HeightmapComponentOffsetX + (TexelY + HeightmapComponentOffsetY) * HeightmapStride]
```

<a id="sym-1454563"></a>

## FLandscapeComponentDataInterface::GetXYOffsetData

Source/Runtime/Landscape/Public/LandscapeDataAccess.h, строка 330 · prototype

```
FColor * FLandscapeComponentDataInterface::GetXYOffsetData(int32 LocalX,int32 LocalY) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452093)

<a id="sym-1454564"></a>

## FLandscapeComponentDataInterface::GetHeight

Source/Runtime/Landscape/Public/LandscapeDataAccess.h, строка 332 · function

```
uint16 FLandscapeComponentDataInterface::GetHeight(int32 LocalX,int32 LocalY) const
```

AST · строки 332–336

```
334 Объявляет — FColor* Texel = GetHeightData(LocalX, LocalY);
335 Возвращает (uint16)(Texel->R << 8) | (uint16)Texel->G
```

<a id="sym-1454565"></a>

## FLandscapeComponentDataInterface::GetHeight

Source/Runtime/Landscape/Public/LandscapeDataAccess.h, строка 338 · function

```
uint16 FLandscapeComponentDataInterface::GetHeight(int32 VertexIndex) const
```

AST · строки 338–343

```
340 Объявляет — int32 X, Y;
341 Вызывает VertexIndexToXY( VertexIndex, X, Y )
342 Возвращает GetHeight( X, Y )
```

<a id="sym-1454566"></a>

## FLandscapeComponentDataInterface::GetLocalHeight

Source/Runtime/Landscape/Public/LandscapeDataAccess.h, строка 345 · function

```
float FLandscapeComponentDataInterface::GetLocalHeight(int32 LocalX,int32 LocalY) const
```

AST · строки 345–348

```
347 Возвращает LandscapeDataAccess::GetLocalHeight(GetHeight(LocalX, LocalY))
```

<a id="sym-1454567"></a>

## FLandscapeComponentDataInterface::GetLocalHeight

Source/Runtime/Landscape/Public/LandscapeDataAccess.h, строка 350 · function

```
float FLandscapeComponentDataInterface::GetLocalHeight(int32 VertexIndex) const
```

AST · строки 350–353

```
352 Возвращает LandscapeDataAccess::GetLocalHeight(GetHeight(VertexIndex))
```

<a id="sym-1454568"></a>

## FLandscapeComponentDataInterface::GetLocalVertex

Source/Runtime/Landscape/Public/LandscapeDataAccess.h, строка 355 · prototype

```
FVector FLandscapeComponentDataInterface::GetLocalVertex(int32 LocalX,int32 LocalY) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452094)

<a id="sym-1454569"></a>

## FLandscapeComponentDataInterface::GetLocalTangentVectors

Source/Runtime/Landscape/Public/LandscapeDataAccess.h, строка 357 · function

```
void FLandscapeComponentDataInterface::GetLocalTangentVectors(int32 LocalX,int32 LocalY,FVector & LocalTangentX,FVector & LocalTangentY,FVector & LocalTangentZ) const
```

AST · строки 357–365

```
361 Объявляет — FColor* Data = GetHeightData( LocalX, LocalY );
362 Записывает в LocalTangentZ значение LandscapeDataAccess::UnpackNormal(*Data)
363 Записывает в LocalTangentX значение FVector(-LocalTangentZ.Z, 0.f, LocalTangentZ.X)
364 Записывает в LocalTangentY значение FVector(0.f, LocalTangentZ.Z, -LocalTangentZ.Y)
```

<a id="sym-1454570"></a>

## FLandscapeComponentDataInterface::GetLocalVertex

Source/Runtime/Landscape/Public/LandscapeDataAccess.h, строка 367 · function

```
FVector FLandscapeComponentDataInterface::GetLocalVertex(int32 VertexIndex) const
```

AST · строки 367–372

```
369 Объявляет — int32 X, Y;
370 Вызывает VertexIndexToXY( VertexIndex, X, Y )
371 Возвращает GetLocalVertex( X, Y )
```

<a id="sym-1454571"></a>

## FLandscapeComponentDataInterface::GetLocalTangentVectors

Source/Runtime/Landscape/Public/LandscapeDataAccess.h, строка 374 · function

```
void FLandscapeComponentDataInterface::GetLocalTangentVectors(int32 VertexIndex,FVector & LocalTangentX,FVector & LocalTangentY,FVector & LocalTangentZ) const
```

AST · строки 374–379

```
376 Объявляет — int32 X, Y;
377 Вызывает VertexIndexToXY( VertexIndex, X, Y )
378 Вызывает GetLocalTangentVectors( X, Y, LocalTangentX, LocalTangentY, LocalTangentZ )
```

<a id="sym-1454572"></a>

## FLandscapeComponentDataInterface::GetWorldVertex

Source/Runtime/Landscape/Public/LandscapeDataAccess.h, строка 381 · prototype

```
FVector FLandscapeComponentDataInterface::GetWorldVertex(int32 LocalX,int32 LocalY) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452095)

<a id="sym-1454573"></a>

## FLandscapeComponentDataInterface::GetWorldTangentVectors

Source/Runtime/Landscape/Public/LandscapeDataAccess.h, строка 383 · prototype

```
void FLandscapeComponentDataInterface::GetWorldTangentVectors(int32 LocalX,int32 LocalY,FVector & WorldTangentX,FVector & WorldTangentY,FVector & WorldTangentZ) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452096)

<a id="sym-1454574"></a>

## FLandscapeComponentDataInterface::GetWorldPositionTangents

Source/Runtime/Landscape/Public/LandscapeDataAccess.h, строка 385 · prototype

```
void FLandscapeComponentDataInterface::GetWorldPositionTangents(int32 LocalX,int32 LocalY,FVector & WorldPos,FVector & WorldTangentX,FVector & WorldTangentY,FVector & WorldTangentZ) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452097)

<a id="sym-1454575"></a>

## FLandscapeComponentDataInterface::GetWorldVertex

Source/Runtime/Landscape/Public/LandscapeDataAccess.h, строка 387 · function

```
FVector FLandscapeComponentDataInterface::GetWorldVertex(int32 VertexIndex) const
```

AST · строки 387–392

```
389 Объявляет — int32 X, Y;
390 Вызывает VertexIndexToXY( VertexIndex, X, Y )
391 Возвращает GetWorldVertex( X, Y )
```

<a id="sym-1454576"></a>

## FLandscapeComponentDataInterface::GetWorldTangentVectors

Source/Runtime/Landscape/Public/LandscapeDataAccess.h, строка 394 · function

```
void FLandscapeComponentDataInterface::GetWorldTangentVectors(int32 VertexIndex,FVector & WorldTangentX,FVector & WorldTangentY,FVector & WorldTangentZ) const
```

AST · строки 394–399

```
396 Объявляет — int32 X, Y;
397 Вызывает VertexIndexToXY( VertexIndex, X, Y )
398 Вызывает GetWorldTangentVectors( X, Y, WorldTangentX, WorldTangentY, WorldTangentZ )
```

<a id="sym-1454577"></a>

## FLandscapeComponentDataInterface::GetWorldPositionTangents

Source/Runtime/Landscape/Public/LandscapeDataAccess.h, строка 401 · function

```
void FLandscapeComponentDataInterface::GetWorldPositionTangents(int32 VertexIndex,FVector & WorldPos,FVector & WorldTangentX,FVector & WorldTangentY,FVector & WorldTangentZ) const
```

AST · строки 401–406

```
403 Объявляет — int32 X, Y;
404 Вызывает VertexIndexToXY( VertexIndex, X, Y )
405 Вызывает GetWorldPositionTangents( X, Y, WorldPos, WorldTangentX, WorldTangentY, WorldTangentZ )
```

<a id="sym-1454578"></a>

## FillCornerValues

Source/Runtime/Landscape/Public/LandscapeDataAccess.h, строка 417 · function

```
void FillCornerValues(uint8 & CornerSet,T * CornerValues)
```

AST · строки 417–482

```
419 Объявляет — uint8 OriginalSet = CornerSet;
421 Если (CornerSet)
424   Цикл с условием — while (CornerSet != 15)
426     Если (CornerSet != 15 && (OriginalSet & 1))
428       Если (!(CornerSet & 1 << 1))
430         Записывает в CornerValues[1] значение CornerValues[0]
431         Обновляет CornerSet операцией |= с 1 << 1
433       Если (!(CornerSet & 1 << 2))
435         Записывает в CornerValues[2] значение CornerValues[0]
436         Обновляет CornerSet операцией |= с 1 << 2
439     Если (CornerSet != 15 && (OriginalSet & 1 << 1))
441       Если (!(CornerSet & 1))
443         Записывает в CornerValues[0] значение CornerValues[1]
444         Обновляет CornerSet операцией |= с 1
446       Если (!(CornerSet & 1 << 3))
448         Записывает в CornerValues[3] значение CornerValues[1]
449         Обновляет CornerSet операцией |= с 1 << 3
452     Если (CornerSet != 15 && (OriginalSet & 1 << 2))
454       Если (!(CornerSet & 1))
456         Записывает в CornerValues[0] значение CornerValues[2]
457         Обновляет CornerSet операцией |= с 1
459       Если (!(CornerSet & 1 << 3))
461         Записывает в CornerValues[3] значение CornerValues[2]
462         Обновляет CornerSet операцией |= с 1 << 3
465     Если (CornerSet != 15 && (OriginalSet & 1 << 3))
467       Если (!(CornerSet & 1 << 1))
469         Записывает в CornerValues[1] значение CornerValues[3]
470         Обновляет CornerSet операцией |= с 1 << 1
472       Если (!(CornerSet & 1 << 2))
474         Записывает в CornerValues[2] значение CornerValues[3]
475         Обновляет CornerSet операцией |= с 1 << 2
479     Записывает в OriginalSet значение CornerSet
```

<a id="sym-1454579"></a>

## ILandscapeEdModeInterface::PostUpdateLayerContent

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 40 · prototype

```
void ILandscapeEdModeInterface::PostUpdateLayerContent()
```

Явное объявление · строки 40–40

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1454580"></a>

## ILandscapeEdModeInterface::GetLandscapeToolTargetType

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 41 · prototype

```
ELandscapeToolTargetType ILandscapeEdModeInterface::GetLandscapeToolTargetType() const
```

Явное объявление · строки 41–41

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1454581"></a>

## ILandscapeEdModeInterface::GetLandscapeSelectedLayer

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 42 · prototype

```
const ULandscapeEditLayerBase * ILandscapeEdModeInterface::GetLandscapeSelectedLayer() const
```

Явное объявление · строки 42–42

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1454582"></a>

## ILandscapeEdModeInterface::GetSelectedLandscapeLayerInfo

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 43 · prototype

```
ULandscapeLayerInfoObject * ILandscapeEdModeInterface::GetSelectedLandscapeLayerInfo() const
```

Явное объявление · строки 43–43

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1454583"></a>

## ILandscapeEdModeInterface::OnCanHaveLayersContentChanged

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 45 · prototype

```
void ILandscapeEdModeInterface::OnCanHaveLayersContentChanged()
```

Явное объявление · строки 45–45

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1454584"></a>

## FLandscapeTextureDataInfo::FLandscapeTextureDataInfo

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 57 · prototype

```
FLandscapeTextureDataInfo::FLandscapeTextureDataInfo(UTexture2D * InTexture,bool bShouldDirtyPackage,ELandscapeTextureUsage TextureUsage=ELandscapeTextureUsage::Unknown,ELandscapeTextureType TextureType=ELandscapeTextureType::Unknown)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452539)

<a id="sym-1454585"></a>

## FLandscapeTextureDataInfo::~FLandscapeTextureDataInfo

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 58 · prototype

```
FLandscapeTextureDataInfo::~FLandscapeTextureDataInfo()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452544)

<a id="sym-1454586"></a>

## FLandscapeTextureDataInfo::UpdateTextureData

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 61 · prototype

```
bool FLandscapeTextureDataInfo::UpdateTextureData()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452542)

Комментарий исходника

```
returns true if we need to block on the render thread before unlocking the mip data
```

<a id="sym-1454587"></a>

## FLandscapeTextureDataInfo::NumMips

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 63 · function

```
int32 FLandscapeTextureDataInfo::NumMips()
```

Возвращает результат MipInfo.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–63

```
63 Возвращает MipInfo.Num()
```

<a id="sym-1454588"></a>

## FLandscapeTextureDataInfo::AddMipUpdateRegion

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 65 · prototype

```
void FLandscapeTextureDataInfo::AddMipUpdateRegion(int32 InMipIndex,int32 InX1,int32 InY1,int32 InX2,int32 InY2)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452540)

<a id="sym-1454589"></a>

## FLandscapeTextureDataInfo::GetMipData

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 67 · prototype

```
void * FLandscapeTextureDataInfo::GetMipData(int32 InMipIndex)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452541)

<a id="sym-1454590"></a>

## FLandscapeTextureDataInfo::GetMipSizeX

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 69 · function

```
int32 FLandscapeTextureDataInfo::GetMipSizeX(int32 InMipIndex) const
```

AST · строки 69–72

```
71 Возвращает FMath::Max(Texture->Source.GetSizeX() >> InMipIndex, 1)
```

<a id="sym-1454591"></a>

## FLandscapeTextureDataInfo::GetMipSizeY

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 74 · function

```
int32 FLandscapeTextureDataInfo::GetMipSizeY(int32 InMipIndex) const
```

AST · строки 74–77

```
76 Возвращает FMath::Max(Texture->Source.GetSizeY() >> InMipIndex, 1)
```

<a id="sym-1454592"></a>

## FLandscapeTextureDataInterface::FLandscapeTextureDataInterface

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 88 · prototype

```
FLandscapeTextureDataInterface::FLandscapeTextureDataInterface(bool bInUploadTextureChangesToGPU=true)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452400)

<a id="sym-1454593"></a>

## FLandscapeTextureDataInterface::~FLandscapeTextureDataInterface

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 89 · prototype

```
FLandscapeTextureDataInterface::~FLandscapeTextureDataInterface()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452401)

<a id="sym-1454594"></a>

## FLandscapeTextureDataInterface::SetShouldDirtyPackage

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 91 · function

```
void FLandscapeTextureDataInterface::SetShouldDirtyPackage(bool bValue)
```

Выполняет присваивание bShouldDirtyPackage из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 91–91

```
91 Записывает в bShouldDirtyPackage значение bValue
```

<a id="sym-1454595"></a>

## FLandscapeTextureDataInterface::GetShouldDirtyPackage

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 92 · function

```
bool FLandscapeTextureDataInterface::GetShouldDirtyPackage() const
```

AST · строки 92–92

```
92 Возвращает bShouldDirtyPackage
```

<a id="sym-1454596"></a>

## FLandscapeTextureDataInterface::GetTextureDataInfo

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 95 · prototype

```
FLandscapeTextureDataInfo * FLandscapeTextureDataInterface::GetTextureDataInfo(UTexture2D * Texture)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452492)

Комментарий исходника

```
Texture data access
```

<a id="sym-1454597"></a>

## FLandscapeTextureDataInterface::Flush

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 98 · prototype

```
void FLandscapeTextureDataInterface::Flush()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452402)

Комментарий исходника

```
Flush texture updates
```

<a id="sym-1454598"></a>

## FLandscapeTextureDataInterface::CopyTextureChannel

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 101 · prototype

```
void FLandscapeTextureDataInterface::CopyTextureChannel(UTexture2D * Dest,int32 DestChannel,UTexture2D * Src,int32 SrcChannel)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452493)

Комментарий исходника

```
Texture bulk operations for weightmap reallocation
```

<a id="sym-1454599"></a>

## FLandscapeTextureDataInterface::ZeroTextureChannel

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 102 · prototype

```
void FLandscapeTextureDataInterface::ZeroTextureChannel(UTexture2D * Dest,int32 DestChannel)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452499)

<a id="sym-1454600"></a>

## FLandscapeTextureDataInterface::CopyTextureFromHeightmap

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 103 · prototype

```
void FLandscapeTextureDataInterface::CopyTextureFromHeightmap(UTexture2D * Dest,ULandscapeComponent * Comp,int32 MipIndex)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452495)

<a id="sym-1454601"></a>

## FLandscapeTextureDataInterface::CopyTextureFromHeightmap

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 104 · prototype

```
void FLandscapeTextureDataInterface::CopyTextureFromHeightmap(UTexture2D * Dest,int32 DestChannel,ULandscapeComponent * Comp,int32 SrcChannel)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452494)

<a id="sym-1454602"></a>

## FLandscapeTextureDataInterface::CopyTextureFromWeightmap

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 105 · prototype

```
void FLandscapeTextureDataInterface::CopyTextureFromWeightmap(UTexture2D * Dest,int32 DestChannel,ULandscapeComponent * Comp,ULandscapeLayerInfoObject * LayerInfo)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452496)

<a id="sym-1454603"></a>

## FLandscapeTextureDataInterface::CopyTextureFromWeightmap

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 106 · prototype

```
void FLandscapeTextureDataInterface::CopyTextureFromWeightmap(UTexture2D * Dest,int32 DestChannel,ULandscapeComponent * Comp,ULandscapeLayerInfoObject * LayerInfo,int32 MipIndex)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452497)

<a id="sym-1454604"></a>

## FLandscapeTextureDataInterface::SetTextureValueTempl

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 109 · prototype

```
void FLandscapeTextureDataInterface::SetTextureValueTempl(UTexture2D * Dest,TData Value)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452500)

<a id="sym-1454605"></a>

## FLandscapeTextureDataInterface::ZeroTexture

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 110 · prototype

```
void FLandscapeTextureDataInterface::ZeroTexture(UTexture2D * Dest)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452501)

<a id="sym-1454606"></a>

## FLandscapeTextureDataInterface::SetTextureValue

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 111 · prototype

```
void FLandscapeTextureDataInterface::SetTextureValue(UTexture2D * Dest,FColor Value)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452502)

<a id="sym-1454607"></a>

## FLandscapeTextureDataInterface::EqualTextureValueTempl

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 114 · prototype

```
bool FLandscapeTextureDataInterface::EqualTextureValueTempl(UTexture2D * Src,TData Value)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452503)

<a id="sym-1454608"></a>

## FLandscapeTextureDataInterface::EqualTextureValue

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 115 · prototype

```
bool FLandscapeTextureDataInterface::EqualTextureValue(UTexture2D * Src,FColor Value)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452504)

<a id="sym-1454609"></a>

## FLandscapeTextureDataInterface::CopyTextureFromWeightmap

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 118 · prototype

```
void FLandscapeTextureDataInterface::CopyTextureFromWeightmap(FLandscapeTextureDataInfo * DestDataInfo,int32 DestChannel,ULandscapeComponent * Comp,ULandscapeLayerInfoObject * LayerInfo,int32 MipIndex)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452498)

<a id="sym-1454610"></a>

## FLandscapeEditDataInterface::FLandscapeEditDataInterface

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 128 · prototype

```
FLandscapeEditDataInterface::FLandscapeEditDataInterface(ULandscapeInfo * InLandscape,bool bInUploadTextureChangesToGPU=true)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452396)

Комментарий исходника

```
this constructor will build an interface that works in the current edit layer (uses the ALandscape PrivateEditingLayer state)
```

<a id="sym-1454611"></a>

## FLandscapeEditDataInterface::FLandscapeEditDataInterface

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 131 · prototype

```
FLandscapeEditDataInterface::FLandscapeEditDataInterface(ULandscapeInfo * InLandscape,const FGuid & InEditLayerGUID,bool bInUploadTextureChangesToGPU=true)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452397)

Комментарий исходника

```
this constructor will build an interface that works in the specified edit layer : InEditLayerGUID
```

<a id="sym-1454612"></a>

## FLandscapeEditDataInterface::SetEditLayer

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 134 · prototype

```
void FLandscapeEditDataInterface::SetEditLayer(const FGuid & InEditLayerGUID)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452398)

Комментарий исходника

```
switch the layer this interface works in
```

<a id="sym-1454613"></a>

## FLandscapeEditDataInterface::GetEditLayer

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 137 · prototype

```
FGuid FLandscapeEditDataInterface::GetEditLayer() const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452399)

Комментарий исходника

```
returns the current layer this interface is working in
```

<a id="sym-1454614"></a>

## FLandscapeEditDataInterface::GetComponentsInRegion

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 140 · prototype

```
bool FLandscapeEditDataInterface::GetComponentsInRegion(int32 X1,int32 Y1,int32 X2,int32 Y2,TSet<ULandscapeComponent * > * OutComponents=NULL)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452407)

Комментарий исходника

```
Misc
```

<a id="sym-1454615"></a>

## FLandscapeEditDataInterface::SetHeightData

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 145 · prototype

```
void FLandscapeEditDataInterface::SetHeightData(int32 X1,int32 Y1,int32 X2,int32 Y2,const uint16 * InData,int32 InStride,bool InCalcNormals,const uint16 * InNormalData=nullptr,const uint16 * InHeightAlphaBlendData=nullptr,const uint8 * InHeightRaiseLowerData=nullptr,bool InCreateComponents=false,UTexture2D * InHeightmap=nullptr,UTexture2D * InXYOffsetmapTexture=nullptr,bool InUpdateBounds=true,bool InUpdateCollision=true,bool InGenerateMips=true)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452408)

Комментарий исходника

```

Heightmap access
```

<a id="sym-1454616"></a>

## FLandscapeEditDataInterface::GetHeightMapData

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 149 · prototype

```
uint16 FLandscapeEditDataInterface::GetHeightMapData(const ULandscapeComponent * Component,int32 TexU,int32 TexV,FColor * TextureData=NULL)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452413)

Комментарий исходника

```
Helper accessor
```

<a id="sym-1454617"></a>

## FLandscapeEditDataInterface::GetHeightMapAlphaBlendData

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 151 · prototype

```
uint16 FLandscapeEditDataInterface::GetHeightMapAlphaBlendData(const ULandscapeComponent * Component,int32 TexU,int32 TexV,FColor * TextureData=NULL)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452414)

Комментарий исходника

```
Helper accessor
```

<a id="sym-1454618"></a>

## FLandscapeEditDataInterface::GetHeightMapFlagsData

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 153 · prototype

```
uint8 FLandscapeEditDataInterface::GetHeightMapFlagsData(const ULandscapeComponent * Component,int32 TexU,int32 TexV,FColor * TextureData=NULL)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452415)

Комментарий исходника

```
Helper accessor
```

<a id="sym-1454619"></a>

## FLandscapeEditDataInterface::GetHeightDataTempl

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 156 · prototype

```
void FLandscapeEditDataInterface::GetHeightDataTempl(int32 & X1,int32 & Y1,int32 & X2,int32 & Y2,TStoreData & StoreData)
```

Комментарий исходника

```
Generic
```

<a id="sym-1454620"></a>

## FLandscapeEditDataInterface::GetHeightAlphaBlendDataTempl

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 158 · prototype

```
void FLandscapeEditDataInterface::GetHeightAlphaBlendDataTempl(int32 & X1,int32 & Y1,int32 & X2,int32 & Y2,TStoreData & StoreData)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1394](symbols-1453.md#sym-1452430)

<a id="sym-1454621"></a>

## FLandscapeEditDataInterface::GetHeightFlagsDataTempl

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 160 · prototype

```
void FLandscapeEditDataInterface::GetHeightFlagsDataTempl(int32 & X1,int32 & Y1,int32 & X2,int32 & Y2,TStoreData & StoreData)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1405](symbols-1453.md#sym-1452431)

<a id="sym-1454622"></a>

## FLandscapeEditDataInterface::GetHeightDataTemplFast

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 163 · prototype

```
void FLandscapeEditDataInterface::GetHeightDataTemplFast(const int32 X1,const int32 Y1,const int32 X2,const int32 Y2,TStoreData & StoreData,UTexture2D * InHeightmap=nullptr,TStoreData * NormalData=NULL)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452410)

Комментарий исходника

```
Without data interpolation, able to get normal data
```

<a id="sym-1454623"></a>

## FLandscapeEditDataInterface::GetHeightData

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 165 · prototype

```
void FLandscapeEditDataInterface::GetHeightData(int32 & X1,int32 & Y1,int32 & X2,int32 & Y2,uint16 * Data,int32 Stride)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452429)

Комментарий исходника

```
Implementation for fixed array
```

<a id="sym-1454624"></a>

## FLandscapeEditDataInterface::GetHeightDataFast

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 166 · prototype

```
void FLandscapeEditDataInterface::GetHeightDataFast(const int32 X1,const int32 Y1,const int32 X2,const int32 Y2,uint16 * Data,int32 Stride,uint16 * NormalData=NULL,UTexture2D * InHeightmap=nullptr)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452432)

<a id="sym-1454625"></a>

## FLandscapeEditDataInterface::GetHeightAlphaBlendData

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 167 · prototype

```
void FLandscapeEditDataInterface::GetHeightAlphaBlendData(int32 & X1,int32 & Y1,int32 & X2,int32 & Y2,uint16 * Data,int32 Stride)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452430)

<a id="sym-1454626"></a>

## FLandscapeEditDataInterface::GetHeightFlagsData

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 168 · prototype

```
void FLandscapeEditDataInterface::GetHeightFlagsData(int32 & X1,int32 & Y1,int32 & X2,int32 & Y2,uint8 * Data,int32 Stride)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452431)

<a id="sym-1454627"></a>

## FLandscapeEditDataInterface::GetHeightData

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 170 · prototype

```
void FLandscapeEditDataInterface::GetHeightData(int32 & X1,int32 & Y1,int32 & X2,int32 & Y2,TMap<FIntPoint,uint16> & SparseData)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452433)

Комментарий исходника

```
Implementation for sparse array
```

<a id="sym-1454628"></a>

## FLandscapeEditDataInterface::GetHeightDataFast

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 171 · prototype

```
void FLandscapeEditDataInterface::GetHeightDataFast(const int32 X1,const int32 Y1,const int32 X2,const int32 Y2,TMap<FIntPoint,uint16> & SparseData,TMap<FIntPoint,uint16> * NormalData=NULL,UTexture2D * InHeightmap=nullptr)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452434)

<a id="sym-1454629"></a>

## FLandscapeEditDataInterface::RecalculateNormals

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 174 · prototype

```
void FLandscapeEditDataInterface::RecalculateNormals()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452409)

<a id="sym-1454630"></a>

## FLandscapeEditDataInterface::GetWeightMapData

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 180 · prototype

```
uint8 FLandscapeEditDataInterface::GetWeightMapData(const ULandscapeComponent * Component,ULandscapeLayerInfoObject * LayerInfo,int32 TexU,int32 TexV,uint8 Offset=0,UTexture2D * Texture=NULL,uint8 * TextureData=NULL)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452484)

Комментарий исходника

```

Weightmap access

Helper accessor
```

<a id="sym-1454631"></a>

## FLandscapeEditDataInterface::GetWeightDataTempl

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 182 · prototype

```
void FLandscapeEditDataInterface::GetWeightDataTempl(ULandscapeLayerInfoObject * LayerInfo,int32 & X1,int32 & Y1,int32 & X2,int32 & Y2,TStoreData & StoreData)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452485)

<a id="sym-1454632"></a>

## FLandscapeEditDataInterface::GetWeightDataTemplFast

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 185 · prototype

```
void FLandscapeEditDataInterface::GetWeightDataTemplFast(ULandscapeLayerInfoObject * LayerInfo,const int32 X1,const int32 Y1,const int32 X2,const int32 Y2,TStoreData & StoreData)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452483)

Комментарий исходника

```
Without data interpolation
```

<a id="sym-1454633"></a>

## FLandscapeEditDataInterface::GetWeightData

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 187 · prototype

```
void FLandscapeEditDataInterface::GetWeightData(ULandscapeLayerInfoObject * LayerInfo,int32 & X1,int32 & Y1,int32 & X2,int32 & Y2,uint8 * Data,int32 Stride)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452486)

Комментарий исходника

```
Implementation for fixed array
```

<a id="sym-1454634"></a>

## FLandscapeEditDataInterface::GetWeightDataFast

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 189 · prototype

```
void FLandscapeEditDataInterface::GetWeightDataFast(ULandscapeLayerInfoObject * LayerInfo,const int32 X1,const int32 Y1,const int32 X2,const int32 Y2,uint8 * Data,int32 Stride)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452487)

Комментарий исходника

```
void GetWeightData(FName LayerName, int32& X1, int32& Y1, int32& X2, int32& Y2, TArray<uint8>* Data, int32 Stride);
```

<a id="sym-1454635"></a>

## FLandscapeEditDataInterface::GetWeightDataFast

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 190 · prototype

```
void FLandscapeEditDataInterface::GetWeightDataFast(ULandscapeLayerInfoObject * LayerInfo,const int32 X1,const int32 Y1,const int32 X2,const int32 Y2,TArray<uint8> * Data,int32 Stride)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452490)

<a id="sym-1454636"></a>

## FLandscapeEditDataInterface::GetWeightData

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 192 · prototype

```
void FLandscapeEditDataInterface::GetWeightData(ULandscapeLayerInfoObject * LayerInfo,int32 & X1,int32 & Y1,int32 & X2,int32 & Y2,TMap<FIntPoint,uint8> & SparseData)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452488)

Комментарий исходника

```
Implementation for sparse array
```

<a id="sym-1454637"></a>

## FLandscapeEditDataInterface::GetWeightDataFast

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 194 · prototype

```
void FLandscapeEditDataInterface::GetWeightDataFast(ULandscapeLayerInfoObject * LayerInfo,const int32 X1,const int32 Y1,const int32 X2,const int32 Y2,TMap<FIntPoint,uint8> & SparseData)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452489)

Комментарий исходника

```
void GetWeightData(FName LayerName, int32& X1, int32& Y1, int32& X2, int32& Y2, TMap<uint64, TArray<uint8>>& SparseData);
```

<a id="sym-1454638"></a>

## FLandscapeEditDataInterface::GetWeightDataFast

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 195 · prototype

```
void FLandscapeEditDataInterface::GetWeightDataFast(ULandscapeLayerInfoObject * LayerInfo,const int32 X1,const int32 Y1,const int32 X2,const int32 Y2,TMap<FIntPoint,TArray<uint8>> & SparseData)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452491)

<a id="sym-1454639"></a>

## FLandscapeEditDataInterface::SetAlphaData

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 197 · prototype

```
void FLandscapeEditDataInterface::SetAlphaData(ULandscapeLayerInfoObject * LayerInfo,const int32 X1,const int32 Y1,const int32 X2,const int32 Y2,const uint8 * Data,int32 Stride,ELandscapeLayerPaintingRestriction PaintingRestriction=ELandscapeLayerPaintingRestriction::None)
```

Комментарий исходника

```
Updates weightmap for LayerInfo
```

<a id="sym-1454640"></a>

## FLandscapeEditDataInterface::SetAlphaData

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 199 · prototype

```
void FLandscapeEditDataInterface::SetAlphaData(ULandscapeLayerInfoObject * LayerInfo,const int32 X1,const int32 Y1,const int32 X2,const int32 Y2,const uint8 * Data,int32 Stride,ELandscapeLayerPaintingRestriction PaintingRestriction,bool bWeightAdjust,bool bTotalWeightAdjust)
```

Реализация для этой записи пока не установлена.

<a id="sym-1454641"></a>

## FLandscapeEditDataInterface::SetAlphaData

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 201 · prototype

```
void FLandscapeEditDataInterface::SetAlphaData(const TSet<ULandscapeLayerInfoObject * > & DirtyLayerInfos,const int32 X1,const int32 Y1,const int32 X2,const int32 Y2,const uint8 * Data,int32 Stride,ELandscapeLayerPaintingRestriction PaintingRestriction=ELandscapeLayerPaintingRestriction::None)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452481)

Комментарий исходника

```
Updates weightmaps for all layers. Data points to packed data for all layers in the landscape info
```

<a id="sym-1454642"></a>

## FLandscapeEditDataInterface::DeleteLayer

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 203 · prototype

```
void FLandscapeEditDataInterface::DeleteLayer(ULandscapeLayerInfoObject * LayerInfo)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452439)

Комментарий исходника

```
Delete a layer and re-normalize other layers
```

<a id="sym-1454643"></a>

## FLandscapeEditDataInterface::FillLayer

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 205 · prototype

```
void FLandscapeEditDataInterface::FillLayer(ULandscapeLayerInfoObject * LayerInfo)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452442)

Комментарий исходника

```
Fill a layer and re-normalize other layers
```

<a id="sym-1454644"></a>

## FLandscapeEditDataInterface::FillEmptyLayers

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 207 · prototype

```
void FLandscapeEditDataInterface::FillEmptyLayers(ULandscapeLayerInfoObject * LayerInfo)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452443)

Комментарий исходника

```
Fill all empty layers and re-normalize layers
```

<a id="sym-1454645"></a>

## FLandscapeEditDataInterface::ReplaceLayer

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 210 · prototype

```
void FLandscapeEditDataInterface::ReplaceLayer(ULandscapeLayerInfoObject * FromLayerInfo,ULandscapeLayerInfoObject * ToLayerInfo)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452447)

Комментарий исходника

```
Replace/merge a layer (across all edit layers and the main runtime layer)
```

<a id="sym-1454646"></a>

## FLandscapeEditDataInterface::GetEditToolTextureData

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 213 · prototype

```
void FLandscapeEditDataInterface::GetEditToolTextureData(const int32 X1,const int32 Y1,const int32 X2,const int32 Y2,TStoreData & StoreData,TFunctionRef<UTexture2D * (ULandscapeComponent *)> GetComponentTexture)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452523)

<a id="sym-1454647"></a>

## FLandscapeEditDataInterface::SetEditToolTextureData

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 214 · prototype

```
void FLandscapeEditDataInterface::SetEditToolTextureData(int32 X1,int32 Y1,int32 X2,int32 Y2,const uint8 * Data,int32 Stride,TFunctionRef<UTexture2D * & (ULandscapeComponent *)> GetComponentTexture,TextureGroup InTextureGroup=TEXTUREGROUP_Terrain_Weightmap)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452524)

<a id="sym-1454648"></a>

## FLandscapeEditDataInterface::GetSelectDataTempl

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 218 · prototype

```
void FLandscapeEditDataInterface::GetSelectDataTempl(const int32 X1,const int32 Y1,const int32 X2,const int32 Y2,TStoreData & StoreData)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452505)

Комментарий исходника

```
Without data interpolation, Select Data
```

<a id="sym-1454649"></a>

## FLandscapeEditDataInterface::GetSelectData

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 219 · prototype

```
void FLandscapeEditDataInterface::GetSelectData(const int32 X1,const int32 Y1,const int32 X2,const int32 Y2,uint8 * Data,int32 Stride)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452508)

<a id="sym-1454650"></a>

## FLandscapeEditDataInterface::GetSelectData

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 220 · prototype

```
void FLandscapeEditDataInterface::GetSelectData(const int32 X1,const int32 Y1,const int32 X2,const int32 Y2,TMap<FIntPoint,uint8> & SparseData)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452507)

<a id="sym-1454651"></a>

## FLandscapeEditDataInterface::SetSelectData

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 221 · prototype

```
void FLandscapeEditDataInterface::SetSelectData(const int32 X1,const int32 Y1,const int32 X2,const int32 Y2,const uint8 * Data,int32 Stride)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452509)

<a id="sym-1454652"></a>

## FLandscapeEditDataInterface::GetLayerContributionDataTempl

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 224 · prototype

```
void FLandscapeEditDataInterface::GetLayerContributionDataTempl(const int32 X1,const int32 Y1,const int32 X2,const int32 Y2,TStoreData & StoreData)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452511)

<a id="sym-1454653"></a>

## FLandscapeEditDataInterface::GetLayerContributionData

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 225 · prototype

```
void FLandscapeEditDataInterface::GetLayerContributionData(const int32 X1,const int32 Y1,const int32 X2,const int32 Y2,uint8 * Data,int32 Stride)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452514)

<a id="sym-1454654"></a>

## FLandscapeEditDataInterface::GetLayerContributionData

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 226 · prototype

```
void FLandscapeEditDataInterface::GetLayerContributionData(const int32 X1,const int32 Y1,const int32 X2,const int32 Y2,TMap<FIntPoint,uint8> & SparseData)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452513)

<a id="sym-1454655"></a>

## FLandscapeEditDataInterface::SetLayerContributionData

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 227 · prototype

```
void FLandscapeEditDataInterface::SetLayerContributionData(const int32 X1,const int32 Y1,const int32 X2,const int32 Y2,const uint8 * Data,int32 Stride)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452515)

<a id="sym-1454656"></a>

## FLandscapeEditDataInterface::GetDirtyDataTempl

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 230 · prototype

```
void FLandscapeEditDataInterface::GetDirtyDataTempl(const int32 X1,const int32 Y1,const int32 X2,const int32 Y2,TStoreData & StoreData)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452517)

<a id="sym-1454657"></a>

## FLandscapeEditDataInterface::GetDirtyData

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 231 · prototype

```
void FLandscapeEditDataInterface::GetDirtyData(const int32 X1,const int32 Y1,const int32 X2,const int32 Y2,uint8 * Data,int32 Stride)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452520)

<a id="sym-1454658"></a>

## FLandscapeEditDataInterface::GetDirtyData

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 232 · prototype

```
void FLandscapeEditDataInterface::GetDirtyData(const int32 X1,const int32 Y1,const int32 X2,const int32 Y2,TMap<FIntPoint,uint8> & SparseData)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452519)

<a id="sym-1454659"></a>

## FLandscapeEditDataInterface::SetDirtyData

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 233 · prototype

```
void FLandscapeEditDataInterface::SetDirtyData(const int32 X1,const int32 Y1,const int32 X2,const int32 Y2,const uint8 * Data,int32 Stride)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452521)

<a id="sym-1454660"></a>

## FLandscapeEditDataInterface::SetXYOffsetData

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 236 · prototype

```
void FLandscapeEditDataInterface::SetXYOffsetData(int32 X1,int32 Y1,int32 X2,int32 Y2,const FVector2D * Data,int32 Stride)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452525)

<a id="sym-1454661"></a>

## FLandscapeEditDataInterface::SetXYOffsetData

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 238 · prototype

```
void FLandscapeEditDataInterface::SetXYOffsetData(int32 X1,int32 Y1,int32 X2,int32 Y2,const FVector * Data,int32 Stride)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452526)

<a id="sym-1454662"></a>

## FLandscapeEditDataInterface::GetXYOffsetmapData

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 241 · prototype

```
FVector2D FLandscapeEditDataInterface::GetXYOffsetmapData(const ULandscapeComponent * Component,int32 TexU,int32 TexV,FColor * TextureData=NULL)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452527)

Комментарий исходника

```
Helper accessor
```

<a id="sym-1454663"></a>

## FLandscapeEditDataInterface::GetXYOffsetData

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 244 · prototype

```
void FLandscapeEditDataInterface::GetXYOffsetData(int32 & X1,int32 & Y1,int32 & X2,int32 & Y2,FVector2D * Data,int32 Stride)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452528)

<a id="sym-1454664"></a>

## FLandscapeEditDataInterface::GetXYOffsetData

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 246 · prototype

```
void FLandscapeEditDataInterface::GetXYOffsetData(int32 & X1,int32 & Y1,int32 & X2,int32 & Y2,TMap<FIntPoint,FVector2D> & SparseData)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452529)

<a id="sym-1454665"></a>

## FLandscapeEditDataInterface::GetXYOffsetData

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 248 · prototype

```
void FLandscapeEditDataInterface::GetXYOffsetData(int32 & X1,int32 & Y1,int32 & X2,int32 & Y2,FVector * Data,int32 Stride)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452530)

<a id="sym-1454666"></a>

## FLandscapeEditDataInterface::GetXYOffsetData

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 250 · prototype

```
void FLandscapeEditDataInterface::GetXYOffsetData(int32 & X1,int32 & Y1,int32 & X2,int32 & Y2,TMap<FIntPoint,FVector> & SparseData)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452531)

<a id="sym-1454667"></a>

## FLandscapeEditDataInterface::GetXYOffsetDataFast

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 254 · prototype

```
void FLandscapeEditDataInterface::GetXYOffsetDataFast(const int32 X1,const int32 Y1,const int32 X2,const int32 Y2,FVector2D * Data,int32 Stride)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452535)

Комментарий исходника

```
Without data interpolation, able to get normal data
```

<a id="sym-1454668"></a>

## FLandscapeEditDataInterface::GetXYOffsetDataFast

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 256 · prototype

```
void FLandscapeEditDataInterface::GetXYOffsetDataFast(const int32 X1,const int32 Y1,const int32 X2,const int32 Y2,TMap<FIntPoint,FVector2D> & SparseData)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452536)

<a id="sym-1454669"></a>

## FLandscapeEditDataInterface::GetXYOffsetDataFast

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 258 · prototype

```
void FLandscapeEditDataInterface::GetXYOffsetDataFast(const int32 X1,const int32 Y1,const int32 X2,const int32 Y2,FVector * Data,int32 Stride)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452537)

<a id="sym-1454670"></a>

## FLandscapeEditDataInterface::GetXYOffsetDataFast

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 260 · prototype

```
void FLandscapeEditDataInterface::GetXYOffsetDataFast(const int32 X1,const int32 Y1,const int32 X2,const int32 Y2,TMap<FIntPoint,FVector> & SparseData)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452538)

<a id="sym-1454671"></a>

## FLandscapeEditDataInterface::ShrinkData

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 263 · prototype

```
void FLandscapeEditDataInterface::ShrinkData(TArray<T> & Data,int32 OldMinX,int32 OldMinY,int32 OldMaxX,int32 OldMaxY,int32 NewMinX,int32 NewMinY,int32 NewMaxX,int32 NewMaxY)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454682)

<a id="sym-1454672"></a>

## FLandscapeEditDataInterface::GetTargetLandscape

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 265 · prototype

```
const ALandscape * FLandscapeEditDataInterface::GetTargetLandscape() const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452532)

<a id="sym-1454673"></a>

## FLandscapeEditDataInterface::CanHaveLandscapeLayersContent

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 268 · prototype

```
bool FLandscapeEditDataInterface::CanHaveLandscapeLayersContent() const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452533)

<a id="sym-1454674"></a>

## FLandscapeEditDataInterface::HasLandscapeLayersContent

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 270 · prototype

```
bool FLandscapeEditDataInterface::HasLandscapeLayersContent() const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452534)

<a id="sym-1454675"></a>

## FLandscapeEditDataInterface::FillLayer

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 284 · prototype

```
void FLandscapeEditDataInterface::FillLayer(ULandscapeLayerInfoObject * LayerInfo,bool bEmptyLayersOnly)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452444)

<a id="sym-1454676"></a>

## FLandscapeEditDataInterface::CalcMissingValues

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 288 · prototype

```
void FLandscapeEditDataInterface::CalcMissingValues(const int32 X1,const int32 X2,const int32 Y1,const int32 Y2,const int32 ComponentIndexX1,const int32 ComponentIndexX2,const int32 ComponentIndexY1,const int32 ComponentIndexY2,const int32 ComponentSizeX,const int32 ComponentSizeY,TData * CornerValues,TArray<bool> & NoBorderY1,TArray<bool> & NoBorderY2,TArray<bool> & ComponentDataExist,TStoreData & StoreData)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452411)

Комментарий исходника

```
Only for Missing Data interpolation... only internal usage
```

<a id="sym-1454677"></a>

## FLandscapeEditDataInterface::GetHeightDataInternal

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 295 · prototype

```
void FLandscapeEditDataInterface::GetHeightDataInternal(int32 & ValidX1,int32 & ValidY1,int32 & ValidX2,int32 & ValidY2,TStoreData & StoreData,TGetHeightMapDataFunction GetHeightMapDataFunction)
```

Комментарий исходника

```
Generic Height Data access
```

<a id="sym-1454678"></a>

## FLandscapeEditDataInterface::GetHeightMapColor

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 297 · prototype

```
const FColor & FLandscapeEditDataInterface::GetHeightMapColor(const ULandscapeComponent * Component,int32 TexU,int32 TexV,FColor * TextureData)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452412)

<a id="sym-1454679"></a>

## FLandscapeEditDataInterface::IsLayerAllowed

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 300 · prototype

```
bool FLandscapeEditDataInterface::IsLayerAllowed(const ULandscapeLayerInfoObject * LayerInfo,int32 ComponentIndexX,int32 SubIndexX,int32 SubX,int32 ComponentIndexY,int32 SubIndexY,int32 SubY)
```

Комментарий исходника

```
test if layer is allowed for a given texel
```

<a id="sym-1454680"></a>

## FLandscapeDoNotDirtyScope::FLandscapeDoNotDirtyScope

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 307 · function

```
FLandscapeDoNotDirtyScope::FLandscapeDoNotDirtyScope(FLandscapeEditDataInterface & InEditInterface,bool bInScopeEnabled=true)
```

AST · строки 307–315

```
308 Инициализирует — : EditInterface(InEditInterface), bScopeEnabled(bInScopeEnabled)
310 Если (bScopeEnabled)
312   Записывает в bPreviousValue значение EditInterface.GetShouldDirtyPackage()
313   Вызывает EditInterface.SetShouldDirtyPackage(false)
```

<a id="sym-1454681"></a>

## FLandscapeDoNotDirtyScope::~FLandscapeDoNotDirtyScope

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 317 · function

```
FLandscapeDoNotDirtyScope::~FLandscapeDoNotDirtyScope()
```

AST · строки 317–323

```
319 Если (bScopeEnabled)
321   Вызывает EditInterface.SetShouldDirtyPackage(bPreviousValue)
```

<a id="sym-1454682"></a>

## FLandscapeEditDataInterface::ShrinkData

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 331 · function

```
void FLandscapeEditDataInterface::ShrinkData(TArray<T> & Data,int32 OldMinX,int32 OldMinY,int32 OldMaxX,int32 OldMaxY,int32 NewMinX,int32 NewMinY,int32 NewMaxX,int32 NewMaxY)
```

AST · строки 331–355

```
333 Вызывает check(OldMinX <= OldMaxX && OldMinY <= OldMaxY)
334 Вызывает check(NewMinX >= OldMinX && NewMaxX <= OldMaxX)
335 Вызывает check(NewMinY >= OldMinY && NewMaxY <= OldMaxY)
337 Если (NewMinX != OldMinX || NewMinY != OldMinY || NewMaxX != OldMaxX || NewMaxY != OldMaxY)
341   Если (NewMinX != OldMinX || NewMinY != OldMinY || NewMaxX != OldMaxX)
343     Цикл — for (int32 DestY = 0, SrcY = NewMinY - OldMinY; DestY <= NewMaxY - NewMinY; DestY++, SrcY++)
346       Объявляет — T* DestData = &Data[DestY * (1 + NewMaxX - NewMinX)];
347       Объявляет — const T* SrcData = &Data[SrcY * (1 + OldMaxX - OldMinX) + NewMinX - OldMinX];
348       Вызывает FMemory::Memmove(DestData, SrcData, (1 + NewMaxX - NewMinX) * sizeof(T))
352   Объявляет — const int32 NewSize = (1 + NewMaxY - NewMinY) * (1 + NewMaxX - NewMinX);
353   Вызывает Data.RemoveAt(NewSize, Data.Num() - NewSize)
```

<a id="sym-1454683"></a>

## FHeightmapAccessor::FHeightmapAccessor

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 364 · function

```
FHeightmapAccessor::FHeightmapAccessor(ULandscapeInfo * InLandscapeInfo,ULandscapeLayerInfoObject * InLayerInfo=nullptr)
```

AST · строки 364–370

```
365 Инициализирует — : LandscapeInfo(InLandscapeInfo) , LandscapeEdit(InLandscapeInfo)
369 Вызывает check(InLayerInfo == nullptr)
```

<a id="sym-1454684"></a>

## FHeightmapAccessor::FHeightmapAccessor

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 372 · prototype

```
FHeightmapAccessor::FHeightmapAccessor(FHeightmapAccessor && InOther)
```

Явное объявление · строки 372–372

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1454685"></a>

## FHeightmapAccessor::operator =

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 373 · prototype

```
FHeightmapAccessor & FHeightmapAccessor::operator =(FHeightmapAccessor && InOther)
```

Явное объявление · строки 373–373

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1454686"></a>

## FHeightmapAccessor::FHeightmapAccessor

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 374 · prototype

```
FHeightmapAccessor::FHeightmapAccessor(const FHeightmapAccessor & InOther)
```

Явное объявление · строки 374–374

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1454687"></a>

## FHeightmapAccessor::operator =

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 375 · prototype

```
FHeightmapAccessor & FHeightmapAccessor::operator =(const FHeightmapAccessor & InOther)
```

Явное объявление · строки 375–375

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1454688"></a>

## FHeightmapAccessor::SetEditLayer

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 377 · function

```
void FHeightmapAccessor::SetEditLayer(const FGuid & InEditLayerGUID)
```

Передаёт управление LandscapeEdit.SetEditLayer с аргументами InEditLayerGUID. Сам вызов записан как отдельная инструкция.

AST · строки 377–380

```
379 Вызывает LandscapeEdit.SetEditLayer(InEditLayerGUID)
```

<a id="sym-1454689"></a>

## FHeightmapAccessor::GetEditLayer

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 382 · function

```
FGuid FHeightmapAccessor::GetEditLayer() const
```

Возвращает результат LandscapeEdit.GetEditLayer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 382–385

```
384 Возвращает LandscapeEdit.GetEditLayer()
```

<a id="sym-1454690"></a>

## FHeightmapAccessor::GetData

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 388 · function

```
void FHeightmapAccessor::GetData(int32 & X1,int32 & Y1,int32 & X2,int32 & Y2,TMap<FIntPoint,uint16> & Data)
```

Передаёт управление LandscapeEdit.GetHeightData с аргументами X1, Y1, X2, Y2, Data. Сам вызов записан как отдельная инструкция.

AST · строки 388–391

```
390 Вызывает LandscapeEdit.GetHeightData(X1, Y1, X2, Y2, Data)
```

<a id="sym-1454691"></a>

## FHeightmapAccessor::GetData

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 393 · function

```
void FHeightmapAccessor::GetData(int32 & X1,int32 & Y1,int32 & X2,int32 & Y2,uint16 * Data)
```

Передаёт управление LandscapeEdit.GetHeightData с аргументами X1, Y1, X2, Y2, Data, 0. Сам вызов записан как отдельная инструкция.

AST · строки 393–396

```
395 Вызывает LandscapeEdit.GetHeightData(X1, Y1, X2, Y2, Data, 0)
```

<a id="sym-1454692"></a>

## FHeightmapAccessor::GetDataFast

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 398 · function

```
void FHeightmapAccessor::GetDataFast(int32 X1,int32 Y1,int32 X2,int32 Y2,TMap<FIntPoint,uint16> & Data)
```

Передаёт управление LandscapeEdit.GetHeightDataFast с аргументами X1, Y1, X2, Y2, Data. Сам вызов записан как отдельная инструкция.

AST · строки 398–401

```
400 Вызывает LandscapeEdit.GetHeightDataFast(X1, Y1, X2, Y2, Data)
```

<a id="sym-1454693"></a>

## FHeightmapAccessor::GetDataFast

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 403 · function

```
void FHeightmapAccessor::GetDataFast(int32 X1,int32 Y1,int32 X2,int32 Y2,uint16 * Data)
```

Передаёт управление LandscapeEdit.GetHeightDataFast с аргументами X1, Y1, X2, Y2, Data, 0. Сам вызов записан как отдельная инструкция.

AST · строки 403–406

```
405 Вызывает LandscapeEdit.GetHeightDataFast(X1, Y1, X2, Y2, Data, 0)
```

<a id="sym-1454694"></a>

## FHeightmapAccessor::GetSelectiveLayerData

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 411 · function

```
bool FHeightmapAccessor::GetSelectiveLayerData(ALandscape * Landscape,FIntRect EvalRect,TBitArray<> ActiveEditLayers,TArrayView<uint16> OutData)
```

AST · строки 411–419

```
413 Объявляет — FLandscapeEditLayerRenderHeightParams RenderParams;
414 Записывает в RenderParams.Bounds значение EvalRect
415 Записывает в RenderParams.ActiveEditLayers значение ActiveEditLayers
416 Записывает в RenderParams.CpuResult значение OutData
418 Возвращает Landscape->SelectiveRenderEditLayersHeightmaps(RenderParams)
```

<a id="sym-1454695"></a>

## FHeightmapAccessor::SetData

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 421 · function

```
void FHeightmapAccessor::SetData(int32 X1,int32 Y1,int32 X2,int32 Y2,const uint16 * Data,ELandscapeLayerPaintingRestriction PaintingRestriction=ELandscapeLayerPaintingRestriction::None)
```

AST · строки 421–479

```
423 Объявляет — TSet<ULandscapeComponent*> Components;
424 Если (LandscapeInfo && LandscapeEdit.GetComponentsInRegion(X1, Y1, X2, Y2, &Components))
427   Вызывает ChangedComponents.Append(Components)
429   Перебор — for (ULandscapeComponent* Component : Components)
431     Вызывает Component->RequestHeightmapUpdate()
434   Если (GetDefault<ULandscapeSettings>()->GetFoliageLandscapeSnappingMode() == EFoliageLandscapeSnappingMode::SnapUnderBrushOnly)
436     Объявляет — bool bHasAttachedFoliage = false;
437     Перебор — for (ULandscapeComponent* Component : Components)
439       Если (ULandscapeHeightfieldCollisionComponent* CollisionComponent = Component->GetCollisionComponent(); CollisionComponent && AInstancedFoliageActor::HasFoliageAttached(CollisionComponent))
442         Записывает в bHasAttachedFoliage значение true
443         Выходит из ближайшего цикла или switch — break;
447     Если (bHasAttachedFoliage)
449       Если (ALandscapeProxy* LandscapeProxy = LandscapeInfo->GetLandscapeProxy())
451         Объявляет — TArray<ULandscapeHeightfieldCollisionComponent*> CollisionComponents;
452         Объявляет — TArray<FBox> PreUpdateLocalBoxes;
453         Вызывает CollisionComponents.Reserve(Components.Num())
454         Вызывает PreUpdateLocalBoxes.Reserve(Components.Num())
456         Перебор — for (ULandscapeComponent* Component : Components)
458           Если (ULandscapeHeightfieldCollisionComponent* CollisionComponent = Component->GetCollisionComponent())
460             Вызывает CollisionComponents.Add(CollisionComponent)
461             Вызывает PreUpdateLocalBoxes.Add(FBox( FVector(static_cast<float>(X1), static_cast<float>(Y1), Component->CachedLocalBox.Min.Z), FVector(static_cast<float>(X2), static_cast<float>(Y2), Component->CachedLocalBox.Max.Z)))
467         Объявляет — const FMatrix44d LandscapeToWorld = LandscapeProxy->LandscapeActorToWorld().ToMatrixWithScale();
468         Цикл — for (int32 Index = 0; Index < CollisionComponents.Num(); ++Index)
470           Вызывает CollisionComponents[Index]->MarkAreaForSnapFoliageInstances( PreUpdateLocalBoxes[Index].TransformBy(LandscapeToWorld).ExpandBy(1.0f))
477   Вызывает LandscapeEdit.SetHeightData(X1, Y1, X2, Y2, Data, 0, /*InCalcNormals=*/ false)
```

<a id="sym-1454696"></a>

## FHeightmapAccessor::Flush

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 481 · function

```
void FHeightmapAccessor::Flush()
```

Передаёт управление LandscapeEdit.Flush без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 481–484

```
483 Вызывает LandscapeEdit.Flush()
```

<a id="sym-1454697"></a>

## FHeightmapAccessor::~FHeightmapAccessor

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 486 · function

```
FHeightmapAccessor::~FHeightmapAccessor()
```

Передаёт управление Flush без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 486–490

```
489 Вызывает Flush()
```

<a id="sym-1454698"></a>

## TAlphamapAccessor::TAlphamapAccessor

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 505 · function

```
TAlphamapAccessor::TAlphamapAccessor(ULandscapeInfo * InLandscapeInfo,ULandscapeLayerInfoObject * InLayerInfo)
```

AST · строки 505–511

```
506 Инициализирует — : LandscapeInfo(InLandscapeInfo) , LandscapeEdit(InLandscapeInfo) , LayerInfo(InLayerInfo)
510 Вызывает check(InLayerInfo != nullptr)
```

<a id="sym-1454699"></a>

## TAlphamapAccessor::TAlphamapAccessor

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 513 · prototype

```
TAlphamapAccessor::TAlphamapAccessor(TAlphamapAccessor && InOther)
```

Явное объявление · строки 513–513

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1454700"></a>

## TAlphamapAccessor::operator =

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 514 · prototype

```
TAlphamapAccessor & TAlphamapAccessor::operator =(TAlphamapAccessor && InOther)
```

Явное объявление · строки 514–514

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1454701"></a>

## TAlphamapAccessor::TAlphamapAccessor

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 515 · prototype

```
TAlphamapAccessor::TAlphamapAccessor(const TAlphamapAccessor & InOther)
```

Явное объявление · строки 515–515

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1454702"></a>

## TAlphamapAccessor::operator =

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 516 · prototype

```
TAlphamapAccessor & TAlphamapAccessor::operator =(const TAlphamapAccessor & InOther)
```

Явное объявление · строки 516–516

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1454703"></a>

## TAlphamapAccessor::GetData

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 518 · function

```
void TAlphamapAccessor::GetData(int32 & X1,int32 & Y1,int32 & X2,int32 & Y2,TMap<FIntPoint,uint8> & Data)
```

Передаёт управление LandscapeEdit.GetWeightData с аргументами LayerInfo, X1, Y1, X2, Y2, Data. Сам вызов записан как отдельная инструкция.

AST · строки 518–521

```
520 Вызывает LandscapeEdit.GetWeightData(LayerInfo, X1, Y1, X2, Y2, Data)
```

<a id="sym-1454704"></a>

## TAlphamapAccessor::GetData

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 523 · function

```
void TAlphamapAccessor::GetData(int32 & X1,int32 & Y1,int32 & X2,int32 & Y2,uint8 * Data)
```

Передаёт управление LandscapeEdit.GetWeightData с аргументами LayerInfo, X1, Y1, X2, Y2, Data, 0. Сам вызов записан как отдельная инструкция.

AST · строки 523–526

```
525 Вызывает LandscapeEdit.GetWeightData(LayerInfo, X1, Y1, X2, Y2, Data, 0)
```

<a id="sym-1454705"></a>

## TAlphamapAccessor::GetDataFast

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 528 · function

```
void TAlphamapAccessor::GetDataFast(int32 X1,int32 Y1,int32 X2,int32 Y2,TMap<FIntPoint,uint8> & Data)
```

Передаёт управление LandscapeEdit.GetWeightDataFast с аргументами LayerInfo, X1, Y1, X2, Y2, Data. Сам вызов записан как отдельная инструкция.

AST · строки 528–531

```
530 Вызывает LandscapeEdit.GetWeightDataFast(LayerInfo, X1, Y1, X2, Y2, Data)
```

<a id="sym-1454706"></a>

## TAlphamapAccessor::GetDataFast

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 533 · function

```
void TAlphamapAccessor::GetDataFast(int32 X1,int32 Y1,int32 X2,int32 Y2,uint8 * Data)
```

Передаёт управление LandscapeEdit.GetWeightDataFast с аргументами LayerInfo, X1, Y1, X2, Y2, Data, 0. Сам вызов записан как отдельная инструкция.

AST · строки 533–536

```
535 Вызывает LandscapeEdit.GetWeightDataFast(LayerInfo, X1, Y1, X2, Y2, Data, 0)
```

<a id="sym-1454707"></a>

## TAlphamapAccessor::GetSelectiveLayerData

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 538 · function

```
bool TAlphamapAccessor::GetSelectiveLayerData(ALandscape * Landscape,FIntRect EvalRect,TBitArray<> ActiveEditLayers,TArrayView<uint8> OutData)
```

AST · строки 538–542

```
540 Вызывает unimplemented()
541 Возвращает false
```

<a id="sym-1454708"></a>

## TAlphamapAccessor::SetData

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 544 · function

```
void TAlphamapAccessor::SetData(int32 X1,int32 Y1,int32 X2,int32 Y2,const uint8 * Data,ELandscapeLayerPaintingRestriction PaintingRestriction)
```

AST · строки 544–558

```
546 Объявляет — TSet<ULandscapeComponent*> Components;
547 Если (LandscapeEdit.GetComponentsInRegion(X1, Y1, X2, Y2, &Components))
549   Перебор — for (ULandscapeComponent* LandscapeComponent : Components)
552     Вызывает LandscapeComponent->RequestWeightmapUpdate()
555   Вызывает LandscapeEdit.SetAlphaData(LayerInfo, X1, Y1, X2, Y2, Data, /*Stride = */0, PaintingRestriction)
```

<a id="sym-1454709"></a>

## TAlphamapAccessor::Flush

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 560 · function

```
void TAlphamapAccessor::Flush()
```

Передаёт управление LandscapeEdit.Flush без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 560–563

```
562 Вызывает LandscapeEdit.Flush()
```

<a id="sym-1454710"></a>

## TAlphamapAccessor::SetEditLayer

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 565 · function

```
void TAlphamapAccessor::SetEditLayer(const FGuid & InEditLayerGUID)
```

Передаёт управление LandscapeEdit.SetEditLayer с аргументами InEditLayerGUID. Сам вызов записан как отдельная инструкция.

AST · строки 565–568

```
567 Вызывает LandscapeEdit.SetEditLayer(InEditLayerGUID)
```

<a id="sym-1454711"></a>

## TAlphamapAccessor::GetEditLayer

Source/Runtime/Landscape/Public/LandscapeEdit.h, строка 570 · function

```
FGuid TAlphamapAccessor::GetEditLayer() const
```

Возвращает результат LandscapeEdit.GetEditLayer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 570–573

```
572 Возвращает LandscapeEdit.GetEditLayer()
```

<a id="sym-1454712"></a>

## UE::Landscape::EditLayers::FMergeContext::FMergeContext

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeContext.h, строка 39 · prototype

```
UE::Landscape::EditLayers::FMergeContext::FMergeContext(ALandscape * InLandscape,bool bInIsHeightmapMerge,bool bInSkipProceduralRenderers)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452582)

<a id="sym-1454713"></a>

## UE::Landscape::EditLayers::FMergeContext::~FMergeContext

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeContext.h, строка 40 · prototype

```
UE::Landscape::EditLayers::FMergeContext::~FMergeContext()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1454714"></a>

## UE::Landscape::EditLayers::FMergeContext::FMergeContext

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeContext.h, строка 41 · prototype

```
UE::Landscape::EditLayers::FMergeContext::FMergeContext(const FMergeContext & Other)
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1454715"></a>

## UE::Landscape::EditLayers::FMergeContext::FMergeContext

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeContext.h, строка 42 · prototype

```
UE::Landscape::EditLayers::FMergeContext::FMergeContext(FMergeContext && Other)
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1454716"></a>

## UE::Landscape::EditLayers::FMergeContext::operator =

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeContext.h, строка 43 · prototype

```
FMergeContext & UE::Landscape::EditLayers::FMergeContext::operator =(const FMergeContext & Other)
```

Явное объявление · строки 43–43

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1454717"></a>

## UE::Landscape::EditLayers::FMergeContext::operator =

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeContext.h, строка 44 · prototype

```
FMergeContext & UE::Landscape::EditLayers::FMergeContext::operator =(FMergeContext && Other)
```

Явное объявление · строки 44–44

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1454718"></a>

## UE::Landscape::EditLayers::FMergeContext::GetLandscape

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeContext.h, строка 46 · function

```
ALandscape * UE::Landscape::EditLayers::FMergeContext::GetLandscape() const
```

AST · строки 46–46

```
46 Возвращает Landscape
```

<a id="sym-1454719"></a>

## UE::Landscape::EditLayers::FMergeContext::GetLandscapeInfo

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeContext.h, строка 48 · function

```
ULandscapeInfo * UE::Landscape::EditLayers::FMergeContext::GetLandscapeInfo() const
```

AST · строки 48–48

```
48 Возвращает LandscapeInfo
```

<a id="sym-1454720"></a>

## UE::Landscape::EditLayers::FMergeContext::GetAllTargetLayerNames

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeContext.h, строка 53 · function

```
const TArray<FName> & UE::Landscape::EditLayers::FMergeContext::GetAllTargetLayerNames() const
```

Границы Ctags · строки 53–53

```
53 Возвращает AllTargetLayerNames
```

<a id="sym-1454721"></a>

## UE::Landscape::EditLayers::FMergeContext::GetValidTargetLayerNames

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeContext.h, строка 58 · prototype

```
TArray<FName> UE::Landscape::EditLayers::FMergeContext::GetValidTargetLayerNames() const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452583)

Комментарий исходника

```
@return all target layer names that have a valid layer info object. Will return the height layer in the case of a heightmap merge, even though there's no layer info for those :
```

<a id="sym-1454722"></a>

## UE::Landscape::EditLayers::FMergeContext::GetAllWeightmapLayerInfos

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeContext.h, строка 63 · function

```
const TArray<ULandscapeLayerInfoObject * > & UE::Landscape::EditLayers::FMergeContext::GetAllWeightmapLayerInfos() const
```

Границы Ctags · строки 63–63

```
63 Возвращает AllWeightmapLayerInfos
```

<a id="sym-1454723"></a>

## UE::Landscape::EditLayers::FMergeContext::IsHeightmapMerge

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeContext.h, строка 68 · function

```
bool UE::Landscape::EditLayers::FMergeContext::IsHeightmapMerge() const
```

AST · строки 68–68

```
68 Возвращает bIsHeightmapMerge
```

<a id="sym-1454724"></a>

## UE::Landscape::EditLayers::FMergeContext::ShouldSkipProceduralRenderers

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeContext.h, строка 73 · function

```
bool UE::Landscape::EditLayers::FMergeContext::ShouldSkipProceduralRenderers() const
```

AST · строки 73–73

```
73 Возвращает bSkipProceduralRenderers
```

<a id="sym-1454725"></a>

## UE::Landscape::EditLayers::FMergeContext::IsValidTargetLayerName

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeContext.h, строка 78 · prototype

```
int32 UE::Landscape::EditLayers::FMergeContext::IsValidTargetLayerName(const FName & InName) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452584)

Комментарий исходника

```
@return true if the target layer name is registered to this merge context and has an associated layer info object
```

<a id="sym-1454726"></a>

## UE::Landscape::EditLayers::FMergeContext::IsValidTargetLayerNameChecked

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeContext.h, строка 83 · prototype

```
int32 UE::Landscape::EditLayers::FMergeContext::IsValidTargetLayerNameChecked(const FName & InName) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452585)

Комментарий исходника

```
@return true if the target layer name has an associated layer info object. Asserts if the layer name isn't known to the merge context
```

<a id="sym-1454727"></a>

## UE::Landscape::EditLayers::FMergeContext::IsTargetLayerIndexValid

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeContext.h, строка 89 · prototype

```
int32 UE::Landscape::EditLayers::FMergeContext::IsTargetLayerIndexValid(int32 InIndex) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452586)

Комментарий исходника

```
@return true if the target layer index is valid in the list of declared target layers on the merge context. 
 Important note : it doesn't mean that it's associated with a valid layer info object, use IsValidTargetLayerName for this!
```

<a id="sym-1454728"></a>

## UE::Landscape::EditLayers::FMergeContext::GetTargetLayerIndexForName

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeContext.h, строка 94 · prototype

```
int32 UE::Landscape::EditLayers::FMergeContext::GetTargetLayerIndexForName(const FName & InName) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452587)

Комментарий исходника

```
@return the index of this target layer name in this context, INDEX_NONE if not found
```

<a id="sym-1454729"></a>

## UE::Landscape::EditLayers::FMergeContext::GetTargetLayerIndexForNameChecked

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeContext.h, строка 99 · prototype

```
int32 UE::Landscape::EditLayers::FMergeContext::GetTargetLayerIndexForNameChecked(const FName & InName) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452588)

Комментарий исходника

```
@return the index of this target layer name in this context. Asserts if the layer name isn't known to the merge context
```

<a id="sym-1454730"></a>

## UE::Landscape::EditLayers::FMergeContext::GetTargetLayerNameForIndex

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeContext.h, строка 104 · prototype

```
FName UE::Landscape::EditLayers::FMergeContext::GetTargetLayerNameForIndex(int32 InIndex) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452589)

Комментарий исходника

```
@return the target layer name corresponding to the index in this context, NAME_None if not found
```

<a id="sym-1454731"></a>

## UE::Landscape::EditLayers::FMergeContext::GetTargetLayerNameForIndexChecked

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeContext.h, строка 109 · prototype

```
FName UE::Landscape::EditLayers::FMergeContext::GetTargetLayerNameForIndexChecked(int32 InIndex) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452590)

Комментарий исходника

```
@return the target layer name corresponding to the index in this context, NAME_None if not found. Asserts if the layer index isn't known to the merge context
```

<a id="sym-1454732"></a>

## UE::Landscape::EditLayers::FMergeContext::GetTargetLayerIndexForLayerInfo

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeContext.h, строка 114 · prototype

```
int32 UE::Landscape::EditLayers::FMergeContext::GetTargetLayerIndexForLayerInfo(ULandscapeLayerInfoObject * InLayerInfo) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452591)

Комментарий исходника

```
@return the index of this landscape layer info in this context, INDEX_NONE if not found
```

<a id="sym-1454733"></a>

## UE::Landscape::EditLayers::FMergeContext::GetTargetLayerIndexForLayerInfoChecked

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeContext.h, строка 119 · prototype

```
int32 UE::Landscape::EditLayers::FMergeContext::GetTargetLayerIndexForLayerInfoChecked(ULandscapeLayerInfoObject * InLayerInfo) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452592)

Комментарий исходника

```
@return the index of this landscape layer info in this context. Asserts if the layer info isn't known to the merge context
```

<a id="sym-1454734"></a>

## UE::Landscape::EditLayers::FMergeContext::GetTargetLayerInfoForName

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeContext.h, строка 124 · prototype

```
ULandscapeLayerInfoObject * UE::Landscape::EditLayers::FMergeContext::GetTargetLayerInfoForName(const FName & InName) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452593)

Комментарий исходника

```
@return the landscape layer object corresponding to the target layer name in this context, nullptr if not found
```

<a id="sym-1454735"></a>

## UE::Landscape::EditLayers::FMergeContext::GetTargetLayerInfoForNameChecked

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeContext.h, строка 129 · prototype

```
ULandscapeLayerInfoObject * UE::Landscape::EditLayers::FMergeContext::GetTargetLayerInfoForNameChecked(const FName & InName) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452594)

Комментарий исходника

```
@return the landscape layer object corresponding to the target layer name in this context. Asserts if the layer name isn't known to the merge context
```

<a id="sym-1454736"></a>

## UE::Landscape::EditLayers::FMergeContext::GetTargetLayerInfoForIndex

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeContext.h, строка 134 · prototype

```
ULandscapeLayerInfoObject * UE::Landscape::EditLayers::FMergeContext::GetTargetLayerInfoForIndex(int32 InIndex) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452595)

Комментарий исходника

```
@return the landscape layer object corresponding to the index in this context, nullptr if not found. Asserts if the layer index isn't known to the merge context
```

<a id="sym-1454737"></a>

## UE::Landscape::EditLayers::FMergeContext::ConvertTargetLayerNamesToBitIndices

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeContext.h, строка 139 · prototype

```
TBitArray<> UE::Landscape::EditLayers::FMergeContext::ConvertTargetLayerNamesToBitIndices(TConstArrayView<FName> InTargetLayerNames) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452596)

Комментарий исходника

```
@return a TBitArray<> where, for each layer from InTargetLayerNames that is found in this context, the corresponding bit is set
```

<a id="sym-1454738"></a>

## UE::Landscape::EditLayers::FMergeContext::ConvertTargetLayerNamesToBitIndicesChecked

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeContext.h, строка 144 · prototype

```
TBitArray<> UE::Landscape::EditLayers::FMergeContext::ConvertTargetLayerNamesToBitIndicesChecked(TConstArrayView<FName> InTargetLayerNames) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452597)

Комментарий исходника

```
@return a TBitArray<> where, for each layer from InTargetLayerNames that is found in this context, the corresponding bit is set. Asserts if one of the layer names isn't known to the merge context
```

<a id="sym-1454739"></a>

## UE::Landscape::EditLayers::FMergeContext::ConvertTargetLayerBitIndicesToNames

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeContext.h, строка 149 · prototype

```
TArray<FName> UE::Landscape::EditLayers::FMergeContext::ConvertTargetLayerBitIndicesToNames(const TBitArray<> & InTargetLayerBitIndices) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452598)

Комментарий исходника

```
@return a list of target layer names for each set bit in InTargetLayerBitIndices. Asserts if InTargetLayerBitIndices isn't the same size as AllTargetLayerNames
```

<a id="sym-1454740"></a>

## UE::Landscape::EditLayers::FMergeContext::ConvertTargetLayerBitIndicesToLayerInfos

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeContext.h, строка 154 · prototype

```
TArray<ULandscapeLayerInfoObject * > UE::Landscape::EditLayers::FMergeContext::ConvertTargetLayerBitIndicesToLayerInfos(const TBitArray<> & InTargetLayerBitIndices) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452599)

Комментарий исходника

```
@return a list of landscape layer info objects for each set bit in InTargetLayerBitIndices. Asserts if InTargetLayerBitIndices isn't the same size as AllTargetLayerNames
```

<a id="sym-1454741"></a>

## UE::Landscape::EditLayers::FMergeContext::ForEachTargetLayer

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeContext.h, строка 164 · prototype

```
void UE::Landscape::EditLayers::FMergeContext::ForEachTargetLayer(const TBitArray<> & InTargetLayerBitIndices,TFunctionRef<bool (int32,const FName &,ULandscapeLayerInfoObject *)> Fn) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452600)

Комментарий исходника

```
Runs the given function for each all valid target layer in the bit indices in parameters, with the possibility of early exit
Most easily used with a lambda as follows:
ForEachTargetLayer([](int32 InTargetLayerIndex, FName InTargetLayerName) -> bool
{
    return continueLoop ? true : false;
});
```

<a id="sym-1454742"></a>

## UE::Landscape::EditLayers::FMergeContext::ForEachValidTargetLayer

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeContext.h, строка 167 · prototype

```
void UE::Landscape::EditLayers::FMergeContext::ForEachValidTargetLayer(TFunctionRef<bool (int32,const FName &,ULandscapeLayerInfoObject *)> Fn) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452601)

Комментарий исходника

```
Same as ForEachTargetLayer but skips over invalid target layers
```

<a id="sym-1454743"></a>

## UE::Landscape::EditLayers::FMergeContext::GetVisibilityTargetLayerIndex

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeContext.h, строка 172 · function

```
int32 UE::Landscape::EditLayers::FMergeContext::GetVisibilityTargetLayerIndex() const
```

AST · строки 172–172

```
172 Возвращает VisibilityTargetLayerIndex
```

<a id="sym-1454744"></a>

## UE::Landscape::EditLayers::FMergeContext::GetVisibilityTargetLayerMask

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeContext.h, строка 177 · function

```
const TBitArray<> & UE::Landscape::EditLayers::FMergeContext::GetVisibilityTargetLayerMask() const
```

Границы Ctags · строки 177–177

```
177 Возвращает VisibilityTargetLayerMask
```

<a id="sym-1454745"></a>

## UE::Landscape::EditLayers::FMergeContext::GetNegatedVisibilityTargetLayerMask

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeContext.h, строка 180 · function

```
const TBitArray<> & UE::Landscape::EditLayers::FMergeContext::GetNegatedVisibilityTargetLayerMask() const
```

Границы Ctags · строки 180–180

```
180 Возвращает NegatedVisibilityTargetLayerMask
```

<a id="sym-1454746"></a>

## UE::Landscape::EditLayers::FMergeContext::GetValidTargetLayerBitIndices

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeContext.h, строка 185 · function

```
const TBitArray<> & UE::Landscape::EditLayers::FMergeContext::GetValidTargetLayerBitIndices() const
```

Границы Ctags · строки 185–185

```
185 Возвращает ValidTargetLayerBitIndices
```

<a id="sym-1454747"></a>

## UE::Landscape::EditLayers::FMergeContext::BuildTargetLayerBitIndices

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeContext.h, строка 190 · prototype

```
TBitArray<> UE::Landscape::EditLayers::FMergeContext::BuildTargetLayerBitIndices(bool bInBitValue) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452602)

Комментарий исходника

```
@return a bit mask the size of AllTargetLayerNames, where all bits are set to bBitValue
```

<a id="sym-1454748"></a>

## UE::Landscape::EditLayers::FMergeContext::GetTargetLayerGroupsPerBlendingMethod

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeContext.h, строка 192 · function

```
const FTargetLayerGroupsPerBlendingMethod & UE::Landscape::EditLayers::FMergeContext::GetTargetLayerGroupsPerBlendingMethod() const
```

Границы Ctags · строки 192–192

```
192 Возвращает TargetLayerGroupsPerBlendingMethod
```

<a id="sym-1454749"></a>

## UE::Landscape::EditLayers::FMergeContext::BuildGenericBlendTargetLayerGroups

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeContext.h, строка 198 · prototype

```
TArray<FTargetLayerGroup> UE::Landscape::EditLayers::FMergeContext::BuildGenericBlendTargetLayerGroups(const TBitArray<> & InTargetLayerBitIndices) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452603)

Комментарий исходника

```
Return the target layer groups for the renderers performing the generic blend. This concerns only the blend methods that are applied per renderer
@param InTargetLayerBitIndices bit mask of the target layers that are concerned by this blend
```

<a id="sym-1454750"></a>

## UE::Landscape::EditLayers::FMergeContext::FinalizeTargetLayerGroupsPerBlendingMethod

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeContext.h, строка 201 · prototype

```
void UE::Landscape::EditLayers::FMergeContext::FinalizeTargetLayerGroupsPerBlendingMethod()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452606)

<a id="sym-1454751"></a>

## UE::Landscape::EditLayers::FMergeContext::GatherTargetLayerGroupsForBlendMethod

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeContext.h, строка 202 · prototype

```
TArray<FTargetLayerGroup> UE::Landscape::EditLayers::FMergeContext::GatherTargetLayerGroupsForBlendMethod(ELandscapeTargetLayerBlendMethod InBlendMethod) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452607)

<a id="sym-1454752"></a>

## FLandscapeEditLayerMergeRenderBlackboardItem::~FLandscapeEditLayerMergeRenderBlackboardItem

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeRenderBlackboardItem.h, строка 21 · prototype

```
FLandscapeEditLayerMergeRenderBlackboardItem::~FLandscapeEditLayerMergeRenderBlackboardItem()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1454753"></a>

## UE::Landscape::EditLayers::FMergeRenderParams::FMergeRenderParams

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeRenderContext.h, строка 54 · prototype

```
UE::Landscape::EditLayers::FMergeRenderParams::FMergeRenderParams(TArray<ULandscapeComponent * > InComponentsToMerge,const TArrayView<FEditLayerRendererState> & InEditLayerRendererStates,const TSet<FName> & InWeightmapLayerNames={},bool bInRequestAllLayers=false)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452683)

<a id="sym-1454754"></a>

## UE::Landscape::EditLayers::FMergeRenderStep::FMergeRenderStep

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeRenderContext.h, строка 94 · function

```
UE::Landscape::EditLayers::FMergeRenderStep::FMergeRenderStep(EType InType)
```

AST · строки 94–96

```
95 Инициализирует — : Type(InType)
96 Пустое тело функции.
```

<a id="sym-1454755"></a>

## UE::Landscape::EditLayers::FMergeRenderStep::FMergeRenderStep

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeRenderContext.h, строка 99 · function

```
UE::Landscape::EditLayers::FMergeRenderStep::FMergeRenderStep(EType InType,const TBitArray<> & InTargetLayerGroupBitIndices,const TArrayView<ULandscapeComponent * > & InComponentsToRender)
```

AST · строки 99–103

```
100 Инициализирует — : Type(InType) , TargetLayerGroupBitIndices(InTargetLayerGroupBitIndices) , ComponentsToRender(InComponentsToRender)
103 Пустое тело функции.
```

<a id="sym-1454756"></a>

## UE::Landscape::EditLayers::FMergeRenderStep::FMergeRenderStep

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeRenderContext.h, строка 105 · function

```
UE::Landscape::EditLayers::FMergeRenderStep::FMergeRenderStep(EType InType,ERenderFlags InRenderFlags,const FEditLayerRendererState & InRendererState,const TBitArray<> & InTargetLayerGroupBitIndices,const TArrayView<ULandscapeComponent * > & InComponentsToRender)
```

AST · строки 105–111

```
106 Инициализирует — : Type(InType) , RenderFlags(InRenderFlags) , RendererState(InRendererState) , TargetLayerGroupBitIndices(InTargetLayerGroupBitIndices) , ComponentsToRender(InComponentsToRender)
111 Пустое тело функции.
```

<a id="sym-1454757"></a>

## UE::Landscape::EditLayers::FMergeRenderBatch::operator <

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeRenderContext.h, строка 140 · prototype

```
bool UE::Landscape::EditLayers::FMergeRenderBatch::operator <(const FMergeRenderBatch & InOther) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452630)

<a id="sym-1454758"></a>

## UE::Landscape::EditLayers::FMergeRenderBatch::GetRenderTargetResolution

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeRenderContext.h, строка 174 · prototype

```
FIntPoint UE::Landscape::EditLayers::FMergeRenderBatch::GetRenderTargetResolution(bool bInWithDuplicateBorders) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452637)

<a id="sym-1454759"></a>

## UE::Landscape::EditLayers::FMergeRenderBatch::ComputeSubsectionRects

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeRenderContext.h, строка 185 · prototype

```
int32 UE::Landscape::EditLayers::FMergeRenderBatch::ComputeSubsectionRects(ULandscapeComponent * InComponent,TArray<FIntRect,TInlineAllocator<4>> & OutSubsectionRects,TArray<FIntRect,TInlineAllocator<4>> & OutSubsectionRectsWithDuplicateBorders) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452632)

Комментарий исходника

```
Find the area in the render batch render target corresponding to each of the subsections of this component 
@param InComponent Which component to compute the subsection rects for 
@param OutSubsectionRects List of (up to 4) subsection rects when *not* taking into account duplicate borders (inclusive bounds)
@param OutSubsectionRectsWithDuplicateBorders List of (up to 4) subsection rects when taking into account duplicate borders (inclusive bounds)
@param bInWithDuplicateBorders indicates whether the rect coordinates should include the duplicated column/row at the end of the subsection or not

@return number of subsections
```

<a id="sym-1454760"></a>

## UE::Landscape::EditLayers::FMergeRenderBatch::ComputeSectionRect

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeRenderContext.h, строка 194 · prototype

```
FIntRect UE::Landscape::EditLayers::FMergeRenderBatch::ComputeSectionRect(ULandscapeComponent * InComponent,bool bInWithDuplicateBorders) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452633)

Комментарий исходника

```
Find the area in the render batch render target corresponding to this component 
@param InComponent Which component to compute the section rect for 
@param bInWithDuplicateBorders indicates whether the rect coordinates should include the duplicated columns/rows at the end of each subsection or not

@Return the section rect (inclusive bounds)
```

<a id="sym-1454761"></a>

## UE::Landscape::EditLayers::FMergeRenderBatch::ComputeAllComponentSectionRects

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeRenderContext.h, строка 200 · prototype

```
TArray<FIntRect> UE::Landscape::EditLayers::FMergeRenderBatch::ComputeAllComponentSectionRects(bool bInWithDuplicateBorders) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452634)

Комментарий исходника

```
Returns all subregions of the render batch representing valid data.
@param bInWithDuplicateBorders indicates whether the rect coordinates should include the duplicated columns/rows at the end of each subsection or not
```

<a id="sym-1454762"></a>

## UE::Landscape::EditLayers::FMergeRenderBatch::ComputeAllSubsectionRects

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeRenderContext.h, строка 207 · prototype

```
void UE::Landscape::EditLayers::FMergeRenderBatch::ComputeAllSubsectionRects(TArray<FIntRect> & OutSubsectionRects,TArray<FIntRect> & OutSubsectionRectsWithDuplicateBorders) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452635)

Комментарий исходника

```
Compute the rects corresponding to the sub-sections that need to be read from and written to when expanding the render target (inclusive bounds)
@param OutSubsectionRects List of all subsection rects when *not* taking into account duplicate borders (inclusive bounds)
@param OutSubsectionRectsWithDuplicateBorders List of all subsection rects when taking into account duplicate borders (inclusive bounds)
```

<a id="sym-1454763"></a>

## UE::Landscape::EditLayers::FMergeRenderBatch::ComputeComponentLinearIndex

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeRenderContext.h, строка 210 · prototype

```
uint32 UE::Landscape::EditLayers::FMergeRenderBatch::ComputeComponentLinearIndex(const FIntPoint & InComponentKey) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452636)

Комментарий исходника

```
Compute the component's linear index within that batch starting from the upper-left corner. This ensures a deterministic order within batch
```

<a id="sym-1454764"></a>

## UE::Landscape::EditLayers::FComponentMergeRenderInfo::operator <

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeRenderContext.h, строка 230 · prototype

```
bool UE::Landscape::EditLayers::FComponentMergeRenderInfo::operator <(const FComponentMergeRenderInfo & InOther) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452682)

<a id="sym-1454765"></a>

## UE::Landscape::EditLayers::FRenderParams::FRenderParams

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeRenderContext.h, строка 239 · prototype

```
UE::Landscape::EditLayers::FRenderParams::FRenderParams(FMergeRenderContext * InMergeRenderContext,const TArrayView<FName> & InTargetLayerGroupLayerNames,const TArrayView<ULandscapeLayerInfoObject * > & InTargetLayerGroupLayerInfos,const FEditLayerRendererState & InRendererState,const TArrayView<FComponentMergeRenderInfo> & InSortedComponentMergeRenderInfos,const FTransform & InRenderAreaWorldTransform,const FIntRect & InRenderAreaSectionRect,int32 InNumSuccessfulRenderLayerStepsUntilBlendLayerStep)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452629)

<a id="sym-1454766"></a>

## UE::Landscape::EditLayers::FMergeRenderContext::FMergeRenderContext

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeRenderContext.h, строка 287 · prototype

```
UE::Landscape::EditLayers::FMergeRenderContext::FMergeRenderContext(const FMergeContext & InMergeContext)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452638)

<a id="sym-1454767"></a>

## UE::Landscape::EditLayers::FMergeRenderContext::~FMergeRenderContext

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeRenderContext.h, строка 288 · prototype

```
UE::Landscape::EditLayers::FMergeRenderContext::~FMergeRenderContext()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452639)

<a id="sym-1454768"></a>

## UE::Landscape::EditLayers::FMergeRenderContext::FMergeRenderContext

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeRenderContext.h, строка 289 · prototype

```
UE::Landscape::EditLayers::FMergeRenderContext::FMergeRenderContext(const FMergeRenderContext & Other)
```

Явное объявление · строки 289–289

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1454769"></a>

## UE::Landscape::EditLayers::FMergeRenderContext::FMergeRenderContext

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeRenderContext.h, строка 290 · prototype

```
UE::Landscape::EditLayers::FMergeRenderContext::FMergeRenderContext(FMergeRenderContext && Other)
```

Явное объявление · строки 290–290

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1454770"></a>

## UE::Landscape::EditLayers::FMergeRenderContext::operator =

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeRenderContext.h, строка 291 · prototype

```
FMergeRenderContext & UE::Landscape::EditLayers::FMergeRenderContext::operator =(const FMergeRenderContext & Other)
```

Явное объявление · строки 291–291

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1454771"></a>

## UE::Landscape::EditLayers::FMergeRenderContext::operator =

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeRenderContext.h, строка 292 · prototype

```
FMergeRenderContext & UE::Landscape::EditLayers::FMergeRenderContext::operator =(FMergeRenderContext && Other)
```

Явное объявление · строки 292–292

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1454772"></a>

## UE::Landscape::EditLayers::FMergeRenderContext::IsValid

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeRenderContext.h, строка 294 · prototype

```
bool UE::Landscape::EditLayers::FMergeRenderContext::IsValid() const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452672)

<a id="sym-1454773"></a>

## UE::Landscape::EditLayers::FMergeRenderContext::CycleBlendRenderTargets

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeRenderContext.h, строка 305 · prototype

```
void UE::Landscape::EditLayers::FMergeRenderContext::CycleBlendRenderTargets(UE::Landscape::FRDGBuilderRecorder & RDGBuilderRecorder)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452646)

Комментарий исходника

```
Cycle between the 3 render targets used for blending:
 Write becomes Read -> Read becomes ReadPrevious -> ReadPrevious becomes Write
The new Write RT will be transitioned to state == InDesiredWriteAccess (if != ERHIAccess::None)
 The new Read RT will be transitioned to state ERHIAccess::SRVMask
 The new ReadPrevious RT will stay in state ERHIAccess::SRVMask

@param RDGBuilderRecorder recorder to append operations to a single FRDGBuilder, if the the recorder in "recording" mode. In "immediate" mode, a render command will be enqueued immediately
```

<a id="sym-1454774"></a>

## UE::Landscape::EditLayers::FMergeRenderContext::GetBlendRenderTargetWrite

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeRenderContext.h, строка 307 · prototype

```
ULandscapeScratchRenderTarget * UE::Landscape::EditLayers::FMergeRenderContext::GetBlendRenderTargetWrite() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 515](symbols-1453.md#sym-1452646)

<a id="sym-1454775"></a>

## UE::Landscape::EditLayers::FMergeRenderContext::GetBlendRenderTargetRead

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeRenderContext.h, строка 308 · prototype

```
ULandscapeScratchRenderTarget * UE::Landscape::EditLayers::FMergeRenderContext::GetBlendRenderTargetRead() const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452648)

<a id="sym-1454776"></a>

## UE::Landscape::EditLayers::FMergeRenderContext::GetBlendRenderTargetReadPrevious

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeRenderContext.h, строка 309 · prototype

```
ULandscapeScratchRenderTarget * UE::Landscape::EditLayers::FMergeRenderContext::GetBlendRenderTargetReadPrevious() const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452649)

<a id="sym-1454777"></a>

## UE::Landscape::EditLayers::FMergeRenderContext::GetComponentIdRenderTarget

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeRenderContext.h, строка 310 · prototype

```
ULandscapeScratchRenderTarget * UE::Landscape::EditLayers::FMergeRenderContext::GetComponentIdRenderTarget() const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452650)

<a id="sym-1454778"></a>

## UE::Landscape::EditLayers::FMergeRenderContext::FOnRenderBatchTargetGroupDoneParams::FOnRenderBatchTargetGroupDoneParams

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeRenderContext.h, строка 314 · function

```
UE::Landscape::EditLayers::FMergeRenderContext::FOnRenderBatchTargetGroupDoneParams::FOnRenderBatchTargetGroupDoneParams(FMergeRenderContext * InMergeRenderContext,const TArrayView<FName> & InTargetLayerGroupLayerNames,const TArrayView<ULandscapeLayerInfoObject * > & InTargetLayerGroupLayerInfos,const TArrayView<FComponentMergeRenderInfo> & InSortedComponentMergeRenderInfos)
```

AST · строки 314–322

```
318 Инициализирует — : MergeRenderContext(InMergeRenderContext) , TargetLayerGroupLayerNames(InTargetLayerGroupLayerNames) , TargetLayerGroupLayerInfos(InTargetLayerGroupLayerInfos) , SortedComponentMergeRenderInfos(InSortedComponentMergeRenderInfos)
322 Пустое тело функции.
```

<a id="sym-1454779"></a>

## UE::Landscape::EditLayers::FMergeRenderContext::Render

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeRenderContext.h, строка 336 · prototype

```
void UE::Landscape::EditLayers::FMergeRenderContext::Render(TFunction<void (const FOnRenderBatchTargetGroupDoneParams &,UE::Landscape::FRDGBuilderRecorder &)> OnRenderBatchTargetGroupDone)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452667)

<a id="sym-1454780"></a>

## UE::Landscape::EditLayers::FMergeRenderContext::GetMaxNeededResolution

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeRenderContext.h, строка 341 · function

```
FIntPoint UE::Landscape::EditLayers::FMergeRenderContext::GetMaxNeededResolution() const
```

AST · строки 341–341

```
341 Возвращает MaxNeededResolution
```

<a id="sym-1454781"></a>

## UE::Landscape::EditLayers::FMergeRenderContext::GetRenderBatches

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeRenderContext.h, строка 342 · function

```
const TArray<FMergeRenderBatch> & UE::Landscape::EditLayers::FMergeRenderContext::GetRenderBatches() const
```

Границы Ctags · строки 342–342

```
342 Возвращает RenderBatches
```

<a id="sym-1454782"></a>

## UE::Landscape::EditLayers::FMergeRenderContext::GetCurrentRenderBatch

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeRenderContext.h, строка 343 · prototype

```
const FMergeRenderBatch * UE::Landscape::EditLayers::FMergeRenderContext::GetCurrentRenderBatch() const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452670)

<a id="sym-1454783"></a>

## UE::Landscape::EditLayers::FMergeRenderContext::GetCurrentRenderBatchIdx

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeRenderContext.h, строка 344 · prototype

```
const int32 UE::Landscape::EditLayers::FMergeRenderContext::GetCurrentRenderBatchIdx() const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452671)

<a id="sym-1454784"></a>

## UE::Landscape::EditLayers::FMergeRenderContext::ComputeVisualLogTransform

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeRenderContext.h, строка 346 · prototype

```
FTransform UE::Landscape::EditLayers::FMergeRenderContext::ComputeVisualLogTransform(const FTransform & InTransform) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452651)

<a id="sym-1454785"></a>

## UE::Landscape::EditLayers::FMergeRenderContext::IncrementVisualLogOffset

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeRenderContext.h, строка 347 · prototype

```
void UE::Landscape::EditLayers::FMergeRenderContext::IncrementVisualLogOffset()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452652)

<a id="sym-1454786"></a>

## UE::Landscape::EditLayers::FMergeRenderContext::ResetVisualLogOffset

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeRenderContext.h, строка 348 · prototype

```
void UE::Landscape::EditLayers::FMergeRenderContext::ResetVisualLogOffset()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452653)

<a id="sym-1454787"></a>

## UE::Landscape::EditLayers::FMergeRenderContext::GetVisualLogAlpha

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeRenderContext.h, строка 351 · prototype

```
int32 UE::Landscape::EditLayers::FMergeRenderContext::GetVisualLogAlpha()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452673)

<a id="sym-1454788"></a>

## UE::Landscape::EditLayers::FMergeRenderContext::IsVisualLogEnabled

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeRenderContext.h, строка 352 · prototype

```
bool UE::Landscape::EditLayers::FMergeRenderContext::IsVisualLogEnabled() const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452674)

<a id="sym-1454789"></a>

## UE::Landscape::EditLayers::FMergeRenderContext::RenderComponentIds

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeRenderContext.h, строка 360 · prototype

```
void UE::Landscape::EditLayers::FMergeRenderContext::RenderComponentIds(UE::Landscape::FRDGBuilderRecorder & RDGBuilderRecorder)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452654)

Комментарий исходника

```
Render the component ids in this merge for this batch 

@param RDGBuilderRecorder recorder to append operations to a single FRDGBuilder, if the the recorder in "recording" mode. In "immediate" mode, a render command will be enqueued immediately
```

<a id="sym-1454790"></a>

## UE::Landscape::EditLayers::FMergeRenderContext::RenderExpandedRenderTarget

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeRenderContext.h, строка 367 · prototype

```
void UE::Landscape::EditLayers::FMergeRenderContext::RenderExpandedRenderTarget(UE::Landscape::FRDGBuilderRecorder & RDGBuilderRecorder)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452657)

Комментарий исходника

```
Duplicates the vertex data from the (sub-)sections of the batch, assuming GetBlendRenderTargetRead() is the RT that is read from and GetBlendRenderTargetWrite() the one that is written to 

@param RDGBuilderRecorder recorder to append operations to a single FRDGBuilder, if the the recorder in "recording" mode. In "immediate" mode, a render command will be enqueued immediately
```

<a id="sym-1454791"></a>

## UE::Landscape::EditLayers::FMergeRenderContext::GenericBlendLayer

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeRenderContext.h, строка 376 · prototype

```
void UE::Landscape::EditLayers::FMergeRenderContext::GenericBlendLayer(const FBlendParams & InBlendParams,FRenderParams & RenderParams,UE::Landscape::FRDGBuilderRecorder & RDGBuilderRecorder)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452661)

Комментарий исходника

```
Performs a generic blend assuming GetBlendRenderTargetWrite() is the RT that contains the layer to blend and GetBlendRenderTargetRead() the one that contains the result of the merge up until this layer.
 It will cycle the RTs such as after this call, GetBlendRenderTargetWrite() will contain the merge result

@param InBlendParams defines how heightmaps/weightmaps should be blended. In the case of weightmaps, there must be as may entries in WeightmapBlendParams as there are layers in the target layers group
@param RDGBuilderRecorder recorder to append operations to a single FRDGBuilder, if the the recorder in "recording" mode. In "immediate" mode, a render command will be enqueued immediately
```

<a id="sym-1454792"></a>

## UE::Landscape::EditLayers::FMergeRenderContext::GetFinalTargetLayerBitIndices

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeRenderContext.h, строка 378 · function

```
const TBitArray<> & UE::Landscape::EditLayers::FMergeRenderContext::GetFinalTargetLayerBitIndices() const
```

Границы Ctags · строки 378–381

```
380 Возвращает FinalTargetLayerBitIndices
```

<a id="sym-1454793"></a>

## UE::Landscape::EditLayers::FMergeRenderContext::HasBlackboardItem

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeRenderContext.h, строка 387 · prototype

```
bool UE::Landscape::EditLayers::FMergeRenderContext::HasBlackboardItem() const
```

Комментарий исходника

```
@return true if there is at least one blackboard item of type T in the context's list
```

<a id="sym-1454794"></a>

## UE::Landscape::EditLayers::FMergeRenderContext::AddBlackboardItem

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeRenderContext.h, строка 395 · prototype

```
T & UE::Landscape::EditLayers::FMergeRenderContext::AddBlackboardItem(TArgs &&...InArgs)
```

Комментарий исходника

```
Create a new blackboard item of type T and adds it to the context's list

@return the newly-created blackboard item
```

<a id="sym-1454795"></a>

## UE::Landscape::EditLayers::FMergeRenderContext::TryGetBlackboardItem

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeRenderContext.h, строка 401 · prototype

```
T * UE::Landscape::EditLayers::FMergeRenderContext::TryGetBlackboardItem()
```

Комментарий исходника

```
@return the first blackboard item of type T from the context's list or nullptr if there isn't one
```

<a id="sym-1454796"></a>

## UE::Landscape::EditLayers::FMergeRenderContext::GetBlackboardItem

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeRenderContext.h, строка 407 · prototype

```
T & UE::Landscape::EditLayers::FMergeRenderContext::GetBlackboardItem()
```

Комментарий исходника

```
@return the first blackboard item of type T from the context's list. Asserts if there isn't one
```

<a id="sym-1454797"></a>

## UE::Landscape::EditLayers::FMergeRenderContext::GetOrCreateBlackboardItem

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeRenderContext.h, строка 413 · prototype

```
T & UE::Landscape::EditLayers::FMergeRenderContext::GetOrCreateBlackboardItem(TArgs &&...InArgs)
```

Комментарий исходника

```
@return the first blackboard item of type T from the context's list or create a new one if there isn't one
```

<a id="sym-1454798"></a>

## UE::Landscape::EditLayers::FMergeRenderContext::GetBlackboardItems

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeRenderContext.h, строка 419 · prototype

```
TArray<T * > UE::Landscape::EditLayers::FMergeRenderContext::GetBlackboardItems()
```

Комментарий исходника

```
@return all blackboard items of type T from the context's list
```

<a id="sym-1454799"></a>

## UE::Landscape::EditLayers::FMergeRenderContext::GetAllBlackboardItems

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeRenderContext.h, строка 424 · function

```
const TArray<TInstancedStruct<FLandscapeEditLayerMergeRenderBlackboardItem>> & UE::Landscape::EditLayers::FMergeRenderContext::GetAllBlackboardItems() const
```

Границы Ctags · строки 424–424

```
424 Возвращает BlackboardItems
```

<a id="sym-1454800"></a>

## UE::Landscape::EditLayers::FMergeRenderContext::AllocateResources

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeRenderContext.h, строка 428 · prototype

```
void UE::Landscape::EditLayers::FMergeRenderContext::AllocateResources()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452641)

Комментарий исходника

```
Allocate all needed render targets for this merge
```

<a id="sym-1454801"></a>

## UE::Landscape::EditLayers::FMergeRenderContext::FreeResources

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeRenderContext.h, строка 430 · prototype

```
void UE::Landscape::EditLayers::FMergeRenderContext::FreeResources()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452643)

Комментарий исходника

```
Free all render targets used in this merge
```

<a id="sym-1454802"></a>

## UE::Landscape::EditLayers::FMergeRenderContext::AllocateBatchResources

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeRenderContext.h, строка 432 · prototype

```
void UE::Landscape::EditLayers::FMergeRenderContext::AllocateBatchResources(const FMergeRenderBatch & InRenderBatch)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452644)

Комментарий исходника

```
Allocate all needed render targets for this batch
```

<a id="sym-1454803"></a>

## UE::Landscape::EditLayers::FMergeRenderContext::FreeBatchResources

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeRenderContext.h, строка 434 · prototype

```
void UE::Landscape::EditLayers::FMergeRenderContext::FreeBatchResources(const FMergeRenderBatch & InRenderBatch)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452645)

Комментарий исходника

```
Free all render targets used in this batch
```

<a id="sym-1454804"></a>

## UE::Landscape::EditLayers::UE::Landscape::EditLayers::FMergeRenderContext::HasBlackboardItem

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeRenderContext.inl, строка 15 · function

```
bool UE::Landscape::EditLayers::UE::Landscape::EditLayers::FMergeRenderContext::HasBlackboardItem() const
```

Границы Ctags · строки 15–25

```
17 Перебор — for (const TInstancedStruct<FLandscapeEditLayerMergeRenderBlackboardItem>& Item : BlackboardItems)
19   Если (const T* TypedItem = Item.template GetPtr<T>())
21     Возвращает true
24 Возвращает false
```

<a id="sym-1454805"></a>

## UE::Landscape::EditLayers::UE::Landscape::EditLayers::FMergeRenderContext::AddBlackboardItem

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeRenderContext.inl, строка 28 · function

```
T & UE::Landscape::EditLayers::UE::Landscape::EditLayers::FMergeRenderContext::AddBlackboardItem(TArgs &&...InArgs)
```

Границы Ctags · строки 28–32

```
30 Объявляет — T* Item = BlackboardItems.Add_GetRef(TInstancedStruct<T>::Make(Forward<TArgs>(InArgs)...)).template GetMutablePtr<T>();
31 Возвращает *Item
```

<a id="sym-1454806"></a>

## UE::Landscape::EditLayers::UE::Landscape::EditLayers::FMergeRenderContext::TryGetBlackboardItem

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeRenderContext.inl, строка 35 · function

```
T * UE::Landscape::EditLayers::UE::Landscape::EditLayers::FMergeRenderContext::TryGetBlackboardItem()
```

Границы Ctags · строки 35–45

```
37 Перебор — for (TInstancedStruct<FLandscapeEditLayerMergeRenderBlackboardItem>& Item : BlackboardItems)
39   Если (T* TypedItem = Item.template GetMutablePtr<T>())
41     Возвращает TypedItem
44 Возвращает nullptr
```

<a id="sym-1454807"></a>

## UE::Landscape::EditLayers::UE::Landscape::EditLayers::FMergeRenderContext::GetBlackboardItem

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeRenderContext.inl, строка 48 · function

```
T & UE::Landscape::EditLayers::UE::Landscape::EditLayers::FMergeRenderContext::GetBlackboardItem()
```

Границы Ctags · строки 48–62

```
50 Перебор — for (TInstancedStruct<FLandscapeEditLayerMergeRenderBlackboardItem>& Item : BlackboardItems)
52   Если (T* TypedItem = Item.template GetMutablePtr<T>())
54     Возвращает *TypedItem
57 Вызывает check(false)
60 Объявляет — static FLandscapeEditLayerMergeRenderBlackboardItem DummyItem;
61 Возвращает *reinterpret_cast<T*>(&DummyItem)
```

<a id="sym-1454808"></a>

## UE::Landscape::EditLayers::UE::Landscape::EditLayers::FMergeRenderContext::GetOrCreateBlackboardItem

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeRenderContext.inl, строка 65 · function

```
T & UE::Landscape::EditLayers::UE::Landscape::EditLayers::FMergeRenderContext::GetOrCreateBlackboardItem(TArgs &&...InArgs)
```

Границы Ctags · строки 65–74

```
67 Объявляет — T* Item = TryGetBlackboardItem<T>();
68 Если (Item == nullptr)
70   Записывает в Item значение BlackboardItems.Add_GetRef(TInstancedStruct<T>::Make(Forward<TArgs>(InArgs)...)).template GetMutablePtr<T>()
72 Вызывает check(Item != nullptr)
73 Возвращает *Item
```

<a id="sym-1454809"></a>

## UE::Landscape::EditLayers::UE::Landscape::EditLayers::FMergeRenderContext::GetBlackboardItems

Source/Runtime/Landscape/Public/LandscapeEditLayerMergeRenderContext.inl, строка 77 · function

```
TArray<T * > UE::Landscape::EditLayers::UE::Landscape::EditLayers::FMergeRenderContext::GetBlackboardItems()
```

Границы Ctags · строки 77–88

```
79 Объявляет — TArray<T*> Items;
80 Перебор — for (TInstancedStruct<FLandscapeEditLayerMergeRenderBlackboardItem>& Item : BlackboardItems)
82   Если (T* TypedItem = Item.template GetMutablePtr<T>())
84     Вызывает Items.Add(TypedItem)
87 Возвращает Items
```

<a id="sym-1454810"></a>

## UE::Landscape::EditLayers::FOOBox2D::FOOBox2D

Source/Runtime/Landscape/Public/LandscapeEditLayerRenderer.h, строка 51 · prototype

```
UE::Landscape::EditLayers::FOOBox2D::FOOBox2D()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1454811"></a>

## UE::Landscape::EditLayers::FOOBox2D::FOOBox2D

Source/Runtime/Landscape/Public/LandscapeEditLayerRenderer.h, строка 52 · function

```
UE::Landscape::EditLayers::FOOBox2D::FOOBox2D(const FTransform & InTransform,const FVector2D & InExtents)
```

AST · строки 52–55

```
53 Инициализирует — : Transform(InTransform) , Extents(InExtents)
55 Пустое тело функции.
```

<a id="sym-1454812"></a>

## UE::Landscape::EditLayers::FOOBox2D::BuildAABB

Source/Runtime/Landscape/Public/LandscapeEditLayerRenderer.h, строка 60 · prototype

```
FBox UE::Landscape::EditLayers::FOOBox2D::BuildAABB() const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452675)

<a id="sym-1454813"></a>

## UE::Landscape::EditLayers::FInputWorldArea::CreateInfinite

Source/Runtime/Landscape/Public/LandscapeEditLayerRenderer.h, строка 80 · function

```
FInputWorldArea UE::Landscape::EditLayers::FInputWorldArea::CreateInfinite()
```

Возвращает результат FInputWorldArea с аргументами EType::Infinite. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–80

```
80 Возвращает FInputWorldArea(EType::Infinite)
```

<a id="sym-1454814"></a>

## UE::Landscape::EditLayers::FInputWorldArea::CreateLocalComponent

Source/Runtime/Landscape/Public/LandscapeEditLayerRenderer.h, строка 81 · function

```
FInputWorldArea UE::Landscape::EditLayers::FInputWorldArea::CreateLocalComponent(const FIntRect & InLocalArea=FIntRect ())
```

AST · строки 81–81

```
81 Возвращает FInputWorldArea(EType::LocalComponent, FIntPoint(ForceInit), InLocalArea)
```

<a id="sym-1454815"></a>

## UE::Landscape::EditLayers::FInputWorldArea::CreateSpecificComponent

Source/Runtime/Landscape/Public/LandscapeEditLayerRenderer.h, строка 82 · function

```
FInputWorldArea UE::Landscape::EditLayers::FInputWorldArea::CreateSpecificComponent(const FIntPoint & InComponentKey,const FIntRect & InLocalArea=FIntRect ())
```

Возвращает результат FInputWorldArea с аргументами EType::SpecificComponent, InComponentKey, InLocalArea. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–82

```
82 Возвращает FInputWorldArea(EType::SpecificComponent, InComponentKey, InLocalArea)
```

<a id="sym-1454816"></a>

## UE::Landscape::EditLayers::FInputWorldArea::CreateOOBox

Source/Runtime/Landscape/Public/LandscapeEditLayerRenderer.h, строка 83 · function

```
FInputWorldArea UE::Landscape::EditLayers::FInputWorldArea::CreateOOBox(const FOOBox2D & InOOBox)
```

AST · строки 83–83

```
83 Возвращает FInputWorldArea(EType::OOBox, FIntPoint(ForceInit), FIntRect(), InOOBox)
```

<a id="sym-1454817"></a>

## UE::Landscape::EditLayers::FInputWorldArea::GetType

Source/Runtime/Landscape/Public/LandscapeEditLayerRenderer.h, строка 85 · function

```
EType UE::Landscape::EditLayers::FInputWorldArea::GetType() const
```

AST · строки 85–85

```
85 Возвращает Type
```

<a id="sym-1454818"></a>

## UE::Landscape::EditLayers::FInputWorldArea::GetLocalComponentKeys

Source/Runtime/Landscape/Public/LandscapeEditLayerRenderer.h, строка 87 · prototype

```
FIntRect UE::Landscape::EditLayers::FInputWorldArea::GetLocalComponentKeys(const FIntPoint & InComponentKey) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452676)

Комментарий исходника

```
In the EType::LocalComponent case, returns the component's coordinates and the local area around it (inclusive bounds)
```

<a id="sym-1454819"></a>

## UE::Landscape::EditLayers::FInputWorldArea::GetSpecificComponentKeys

Source/Runtime/Landscape/Public/LandscapeEditLayerRenderer.h, строка 89 · prototype

```
FIntRect UE::Landscape::EditLayers::FInputWorldArea::GetSpecificComponentKeys() const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452677)

Комментарий исходника

```
In the EType::SpecificComponent case, returns the component's coordinates and the local area around it (inclusive bounds)
```

<a id="sym-1454820"></a>

## UE::Landscape::EditLayers::FInputWorldArea::GetOOBox

Source/Runtime/Landscape/Public/LandscapeEditLayerRenderer.h, строка 91 · function

```
const FOOBox2D & UE::Landscape::EditLayers::FInputWorldArea::GetOOBox() const
```

Границы Ctags · строки 91–91

```
91 Вызывает check(Type == EType::OOBox)
91 Возвращает OOBox2D
```

<a id="sym-1454821"></a>

## UE::Landscape::EditLayers::FInputWorldArea::TryGetOOBox

Source/Runtime/Landscape/Public/LandscapeEditLayerRenderer.h, строка 92 · function

```
const FOOBox2D * UE::Landscape::EditLayers::FInputWorldArea::TryGetOOBox() const
```

AST · строки 92–92

```
92 Возвращает (Type == EType::OOBox) ? &OOBox2D : nullptr
```

<a id="sym-1454822"></a>

## UE::Landscape::EditLayers::FInputWorldArea::ComputeWorldAreaAABB

Source/Runtime/Landscape/Public/LandscapeEditLayerRenderer.h, строка 94 · prototype

```
FBox UE::Landscape::EditLayers::FInputWorldArea::ComputeWorldAreaAABB(const FTransform & InLandscapeTransform,const FBox & InLandscapeLocalBounds,const FTransform & InComponentTransform,const FBox & InComponentLocalBounds) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452678)

<a id="sym-1454823"></a>

## UE::Landscape::EditLayers::FInputWorldArea::ComputeWorldAreaOOBB

Source/Runtime/Landscape/Public/LandscapeEditLayerRenderer.h, строка 95 · prototype

```
FOOBox2D UE::Landscape::EditLayers::FInputWorldArea::ComputeWorldAreaOOBB(const FTransform & InLandscapeTransform,const FBox & InLandscapeLocalBounds,const FTransform & InComponentTransform,const FBox & InComponentLocalBounds) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452679)

<a id="sym-1454824"></a>

## UE::Landscape::EditLayers::FInputWorldArea::FInputWorldArea

Source/Runtime/Landscape/Public/LandscapeEditLayerRenderer.h, строка 98 · function

```
UE::Landscape::EditLayers::FInputWorldArea::FInputWorldArea(EType InType,const FIntPoint & InComponentKey=FIntPoint (ForceInit),const FIntRect & InLocalArea=FIntRect (),const FOOBox2D & InOOBox2D=FOOBox2D ())
```

AST · строки 98–103

```
99 Инициализирует — : Type(InType) , SpecificComponentKey(InComponentKey) , LocalArea(InLocalArea) , OOBox2D(InOOBox2D)
103 Пустое тело функции.
```

<a id="sym-1454825"></a>

## UE::Landscape::EditLayers::FOutputWorldArea::CreateLocalComponent

Source/Runtime/Landscape/Public/LandscapeEditLayerRenderer.h, строка 134 · function

```
FOutputWorldArea UE::Landscape::EditLayers::FOutputWorldArea::CreateLocalComponent()
```

Возвращает результат FOutputWorldArea с аргументами EType::LocalComponent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–134

```
134 Возвращает FOutputWorldArea(EType::LocalComponent)
```

<a id="sym-1454826"></a>

## UE::Landscape::EditLayers::FOutputWorldArea::CreateSpecificComponent

Source/Runtime/Landscape/Public/LandscapeEditLayerRenderer.h, строка 135 · function

```
FOutputWorldArea UE::Landscape::EditLayers::FOutputWorldArea::CreateSpecificComponent(const FIntPoint & InComponentKey)
```

Возвращает результат FOutputWorldArea с аргументами EType::SpecificComponent, InComponentKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–135

```
135 Возвращает FOutputWorldArea(EType::SpecificComponent, InComponentKey)
```

<a id="sym-1454827"></a>

## UE::Landscape::EditLayers::FOutputWorldArea::CreateOOBox

Source/Runtime/Landscape/Public/LandscapeEditLayerRenderer.h, строка 136 · function

```
FOutputWorldArea UE::Landscape::EditLayers::FOutputWorldArea::CreateOOBox(const FOOBox2D & InOOBox)
```

AST · строки 136–136

```
136 Возвращает FOutputWorldArea(EType::OOBox, FIntPoint(ForceInit), InOOBox)
```

<a id="sym-1454828"></a>

## UE::Landscape::EditLayers::FOutputWorldArea::GetType

Source/Runtime/Landscape/Public/LandscapeEditLayerRenderer.h, строка 138 · function

```
EType UE::Landscape::EditLayers::FOutputWorldArea::GetType() const
```

AST · строки 138–138

```
138 Возвращает Type
```

<a id="sym-1454829"></a>

## UE::Landscape::EditLayers::FOutputWorldArea::GetSpecificComponentKey

Source/Runtime/Landscape/Public/LandscapeEditLayerRenderer.h, строка 140 · function

```
const FIntPoint & UE::Landscape::EditLayers::FOutputWorldArea::GetSpecificComponentKey() const
```

Границы Ctags · строки 140–140

```
140 Вызывает check(Type == EType::SpecificComponent)
140 Возвращает SpecificComponentKey
```

<a id="sym-1454830"></a>

## UE::Landscape::EditLayers::FOutputWorldArea::GetOOBox

Source/Runtime/Landscape/Public/LandscapeEditLayerRenderer.h, строка 142 · function

```
const FOOBox2D & UE::Landscape::EditLayers::FOutputWorldArea::GetOOBox() const
```

Границы Ctags · строки 142–142

```
142 Вызывает check(Type == EType::OOBox)
142 Возвращает OOBox2D
```

<a id="sym-1454831"></a>

## UE::Landscape::EditLayers::FOutputWorldArea::TryGetOOBox

Source/Runtime/Landscape/Public/LandscapeEditLayerRenderer.h, строка 143 · function

```
const FOOBox2D * UE::Landscape::EditLayers::FOutputWorldArea::TryGetOOBox() const
```

AST · строки 143–143

```
143 Возвращает (Type == EType::OOBox) ? &OOBox2D : nullptr
```

<a id="sym-1454832"></a>

## UE::Landscape::EditLayers::FOutputWorldArea::ComputeWorldAreaAABB

Source/Runtime/Landscape/Public/LandscapeEditLayerRenderer.h, строка 145 · prototype

```
FBox UE::Landscape::EditLayers::FOutputWorldArea::ComputeWorldAreaAABB(const FTransform & InComponentTransform,const FBox & InComponentLocalBounds) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452680)

<a id="sym-1454833"></a>

## UE::Landscape::EditLayers::FOutputWorldArea::ComputeWorldAreaOOBB

Source/Runtime/Landscape/Public/LandscapeEditLayerRenderer.h, строка 146 · prototype

```
FOOBox2D UE::Landscape::EditLayers::FOutputWorldArea::ComputeWorldAreaOOBB(const FTransform & InComponentTransform,const FBox & InComponentLocalBounds) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452681)

<a id="sym-1454834"></a>

## UE::Landscape::EditLayers::FOutputWorldArea::FOutputWorldArea

Source/Runtime/Landscape/Public/LandscapeEditLayerRenderer.h, строка 149 · function

```
UE::Landscape::EditLayers::FOutputWorldArea::FOutputWorldArea(EType InType,const FIntPoint & InComponentKey=FIntPoint (ForceInit),const FOOBox2D & InOOBox=FOOBox2D ())
```

AST · строки 149–153

```
150 Инициализирует — : Type(InType) , SpecificComponentKey(InComponentKey) , OOBox2D(InOOBox)
153 Пустое тело функции.
```

<a id="sym-1454835"></a>

## UE::Landscape::EditLayers::FEditLayerRenderItem::FEditLayerRenderItem

Source/Runtime/Landscape/Public/LandscapeEditLayerRenderer.h, строка 174 · prototype

```
UE::Landscape::EditLayers::FEditLayerRenderItem::FEditLayerRenderItem()
```

Явное объявление · строки 174–174

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1454836"></a>

## UE::Landscape::EditLayers::FEditLayerRenderItem::FEditLayerRenderItem

Source/Runtime/Landscape/Public/LandscapeEditLayerRenderer.h, строка 175 · function

```
UE::Landscape::EditLayers::FEditLayerRenderItem::FEditLayerRenderItem(const FEditLayerTargetTypeState & InTargetTypeState,const FInputWorldArea & InInputWorldArea,const FOutputWorldArea & InOutputWorldArea,bool bInModifyExistingWeightmapsOnly)
```

AST · строки 175–180

```
176 Инициализирует — : TargetTypeState(InTargetTypeState) , InputWorldArea(InInputWorldArea) , OutputWorldArea(InOutputWorldArea) , bModifyExistingWeightmapsOnly(bInModifyExistingWeightmapsOnly)
180 Пустое тело функции.
```

<a id="sym-1454837"></a>

## UE::Landscape::EditLayers::FEditLayerRenderItem::GetTargetTypeState

Source/Runtime/Landscape/Public/LandscapeEditLayerRenderer.h, строка 182 · function

```
const FEditLayerTargetTypeState & UE::Landscape::EditLayers::FEditLayerRenderItem::GetTargetTypeState() const
```

Границы Ctags · строки 182–182

```
182 Возвращает TargetTypeState
```

<a id="sym-1454838"></a>

## UE::Landscape::EditLayers::FEditLayerRenderItem::GetInputWorldArea

Source/Runtime/Landscape/Public/LandscapeEditLayerRenderer.h, строка 184 · function

```
const FInputWorldArea & UE::Landscape::EditLayers::FEditLayerRenderItem::GetInputWorldArea() const
```

Границы Ctags · строки 184–184

```
184 Возвращает InputWorldArea
```

<a id="sym-1454839"></a>

## UE::Landscape::EditLayers::FEditLayerRenderItem::SetInputWorldArea

Source/Runtime/Landscape/Public/LandscapeEditLayerRenderer.h, строка 185 · function

```
void UE::Landscape::EditLayers::FEditLayerRenderItem::SetInputWorldArea(const FInputWorldArea & InInputWorldArea)
```

Выполняет присваивание InputWorldArea из InInputWorldArea. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 185–185

```
185 Записывает в InputWorldArea значение InInputWorldArea
```

<a id="sym-1454840"></a>

## UE::Landscape::EditLayers::FEditLayerRenderItem::GetOutputWorldArea

Source/Runtime/Landscape/Public/LandscapeEditLayerRenderer.h, строка 187 · function

```
const FOutputWorldArea & UE::Landscape::EditLayers::FEditLayerRenderItem::GetOutputWorldArea() const
```

Границы Ctags · строки 187–187

```
187 Возвращает OutputWorldArea
```

<a id="sym-1454841"></a>

## UE::Landscape::EditLayers::FEditLayerRenderItem::SetOutputWorldArea

Source/Runtime/Landscape/Public/LandscapeEditLayerRenderer.h, строка 188 · function

```
void UE::Landscape::EditLayers::FEditLayerRenderItem::SetOutputWorldArea(const FOutputWorldArea & InOutputWorldArea)
```

Выполняет присваивание OutputWorldArea из InOutputWorldArea. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 188–188

```
188 Записывает в OutputWorldArea значение InOutputWorldArea
```

<a id="sym-1454842"></a>

## UE::Landscape::EditLayers::FEditLayerRenderItem::GetModifyExistingWeightmapsOnly

Source/Runtime/Landscape/Public/LandscapeEditLayerRenderer.h, строка 190 · function

```
bool UE::Landscape::EditLayers::FEditLayerRenderItem::GetModifyExistingWeightmapsOnly() const
```

AST · строки 190–190

```
190 Возвращает bModifyExistingWeightmapsOnly
```

<a id="sym-1454843"></a>

## UE::Landscape::EditLayers::IEditLayerRendererProvider::~IEditLayerRendererProvider

Source/Runtime/Landscape/Public/LandscapeEditLayerRenderer.h, строка 226 · prototype

```
UE::Landscape::EditLayers::IEditLayerRendererProvider::~IEditLayerRendererProvider()
```

Явное объявление · строки 226–226

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1454844"></a>

## UE::Landscape::EditLayers::IEditLayerRendererProvider::GetEditLayerRendererStates

Source/Runtime/Landscape/Public/LandscapeEditLayerRenderer.h, строка 233 · prototype

```
TArray<FEditLayerRendererState> UE::Landscape::EditLayers::IEditLayerRendererProvider::GetEditLayerRendererStates(const FMergeContext * InMergeContext)
```

Явное объявление · строки 233–233

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1454845"></a>

## ILandscapeEditLayerRenderer::GetRendererStateInfo

Source/Runtime/Landscape/Public/LandscapeEditLayerRenderer.h, строка 285 · prototype

```
void ILandscapeEditLayerRenderer::GetRendererStateInfo(const UE::Landscape::EditLayers::FMergeContext * InMergeContext,UE::Landscape::EditLayers::FEditLayerTargetTypeState & OutSupportedTargetTypeState,UE::Landscape::EditLayers::FEditLayerTargetTypeState & OutEnabledTargetTypeState,TArray<UE::Landscape::EditLayers::FTargetLayerGroup> & OutTargetLayerGroups) const
```

Явное объявление · строки 285–285

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1454846"></a>

## ILandscapeEditLayerRenderer::GetEditLayerRendererDebugName

Source/Runtime/Landscape/Public/LandscapeEditLayerRenderer.h, строка 293 · prototype

```
FString ILandscapeEditLayerRenderer::GetEditLayerRendererDebugName() const
```

Явное объявление · строки 293–293

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1454847"></a>

## ILandscapeEditLayerRenderer::GetRenderItems

Source/Runtime/Landscape/Public/LandscapeEditLayerRenderer.h, строка 303 · prototype

```
TArray<UE::Landscape::EditLayers::FEditLayerRenderItem> ILandscapeEditLayerRenderer::GetRenderItems(const UE::Landscape::EditLayers::FMergeContext * InMergeContext) const
```

Явное объявление · строки 303–303

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1454848"></a>

## ILandscapeEditLayerRenderer::GetRenderFlags

Source/Runtime/Landscape/Public/LandscapeEditLayerRenderer.h, строка 311 · prototype

```
UE::Landscape::EditLayers::ERenderFlags ILandscapeEditLayerRenderer::GetRenderFlags(const UE::Landscape::EditLayers::FMergeContext * InMergeContext) const
```

Явное объявление · строки 311–311

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1454849"></a>

## ILandscapeEditLayerRenderer::RenderLayer

Source/Runtime/Landscape/Public/LandscapeEditLayerRenderer.h, строка 334 · prototype

```
bool ILandscapeEditLayerRenderer::RenderLayer(UE::Landscape::EditLayers::FRenderParams & RenderParams,UE::Landscape::FRDGBuilderRecorder & RDGBuilderRecorder)
```

Явное объявление · строки 334–334

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1454850"></a>

## ILandscapeEditLayerRenderer::BlendLayer

Source/Runtime/Landscape/Public/LandscapeEditLayerRenderer.h, строка 346 · function

```
void ILandscapeEditLayerRenderer::BlendLayer(UE::Landscape::EditLayers::FRenderParams & RenderParams,UE::Landscape::FRDGBuilderRecorder & RDGBuilderRecorder)
```

AST · строки 346–346

```
346 Пустое тело функции.
```

<a id="sym-1454851"></a>

## ILandscapeEditLayerRenderer::CanGroupRenderLayerWith

Source/Runtime/Landscape/Public/LandscapeEditLayerRenderer.h, строка 356 · function

```
bool ILandscapeEditLayerRenderer::CanGroupRenderLayerWith(TScriptInterface<ILandscapeEditLayerRenderer> InOtherRenderer) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 356–356

```
356 Возвращает false
```

<a id="sym-1454852"></a>

## ILandscapeEditLayerRenderer::BeginRenderLayerGroup

Source/Runtime/Landscape/Public/LandscapeEditLayerRenderer.h, строка 364 · function

```
void ILandscapeEditLayerRenderer::BeginRenderLayerGroup(UE::Landscape::EditLayers::FRenderParams & RenderParams,UE::Landscape::FRDGBuilderRecorder & RDGBuilderRecorder)
```

AST · строки 364–364

```
364 Пустое тело функции.
```

<a id="sym-1454853"></a>

## ILandscapeEditLayerRenderer::EndRenderLayerGroup

Source/Runtime/Landscape/Public/LandscapeEditLayerRenderer.h, строка 372 · function

```
void ILandscapeEditLayerRenderer::EndRenderLayerGroup(UE::Landscape::EditLayers::FRenderParams & RenderParams,UE::Landscape::FRDGBuilderRecorder & RDGBuilderRecorder)
```

AST · строки 372–372

```
372 Пустое тело функции.
```

<a id="sym-1454854"></a>

## UE::Landscape::EditLayers::FEditLayerRendererState::FEditLayerRendererState

Source/Runtime/Landscape/Public/LandscapeEditLayerRendererState.h, строка 36 · prototype

```
UE::Landscape::EditLayers::FEditLayerRendererState::FEditLayerRendererState()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1454855"></a>

## UE::Landscape::EditLayers::FEditLayerRendererState::GetDummyRendererState

Source/Runtime/Landscape/Public/LandscapeEditLayerRendererState.h, строка 39 · prototype

```
const FEditLayerRendererState & UE::Landscape::EditLayers::FEditLayerRendererState::GetDummyRendererState()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452711)

<a id="sym-1454856"></a>

## UE::Landscape::EditLayers::FEditLayerRendererState::FEditLayerRendererState

Source/Runtime/Landscape/Public/LandscapeEditLayerRendererState.h, строка 41 · prototype

```
UE::Landscape::EditLayers::FEditLayerRendererState::FEditLayerRendererState(const FMergeContext * InMergeContext)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452712)

<a id="sym-1454857"></a>

## UE::Landscape::EditLayers::FEditLayerRendererState::FEditLayerRendererState

Source/Runtime/Landscape/Public/LandscapeEditLayerRendererState.h, строка 42 · prototype

```
UE::Landscape::EditLayers::FEditLayerRendererState::FEditLayerRendererState(const FMergeContext * InMergeContext,TScriptInterface<ILandscapeEditLayerRenderer> InRenderer)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452713)

<a id="sym-1454858"></a>

## UE::Landscape::EditLayers::FEditLayerRendererState::GetRenderer

Source/Runtime/Landscape/Public/LandscapeEditLayerRendererState.h, строка 45 · function

```
TScriptInterface<ILandscapeEditLayerRenderer> UE::Landscape::EditLayers::FEditLayerRendererState::GetRenderer() const
```

AST · строки 45–45

```
45 Возвращает Renderer
```

<a id="sym-1454859"></a>

## UE::Landscape::EditLayers::FEditLayerRendererState::GetSupportedTargetTypeState

Source/Runtime/Landscape/Public/LandscapeEditLayerRendererState.h, строка 48 · function

```
const FEditLayerTargetTypeState & UE::Landscape::EditLayers::FEditLayerRendererState::GetSupportedTargetTypeState() const
```

Границы Ctags · строки 48–48

```
48 Возвращает SupportedTargetTypeState
```

<a id="sym-1454860"></a>

## UE::Landscape::EditLayers::FEditLayerRendererState::GetEnabledTargetTypeState

Source/Runtime/Landscape/Public/LandscapeEditLayerRendererState.h, строка 51 · function

```
const FEditLayerTargetTypeState & UE::Landscape::EditLayers::FEditLayerRendererState::GetEnabledTargetTypeState() const
```

Границы Ctags · строки 51–51

```
51 Возвращает EnabledTargetTypeState
```

<a id="sym-1454861"></a>

## UE::Landscape::EditLayers::FEditLayerRendererState::GetActiveTargetTypeState

Source/Runtime/Landscape/Public/LandscapeEditLayerRendererState.h, строка 54 · function

```
FEditLayerTargetTypeState UE::Landscape::EditLayers::FEditLayerRendererState::GetActiveTargetTypeState() const
```

AST · строки 54–54

```
54 Возвращает ActiveTargetTypeState
```

<a id="sym-1454862"></a>

## UE::Landscape::EditLayers::FEditLayerRendererState::EnableTargetType

Source/Runtime/Landscape/Public/LandscapeEditLayerRendererState.h, строка 57 · prototype

```
void UE::Landscape::EditLayers::FEditLayerRendererState::EnableTargetType(ELandscapeToolTargetType InTargetType)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452716)

Комментарий исходника

```
Mutates the EnabledTargetTypeState by adding the target type in parameter to the mask of active target types
```

<a id="sym-1454863"></a>

## UE::Landscape::EditLayers::FEditLayerRendererState::EnableTargetTypeMask

Source/Runtime/Landscape/Public/LandscapeEditLayerRendererState.h, строка 60 · prototype

```
void UE::Landscape::EditLayers::FEditLayerRendererState::EnableTargetTypeMask(ELandscapeToolTargetTypeFlags InTargetTypeMask)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452717)

Комментарий исходника

```
Mutates the EnabledTargetTypeState by adding the target type mask in parameter to the mask of active target types
```

<a id="sym-1454864"></a>

## UE::Landscape::EditLayers::FEditLayerRendererState::DisableTargetType

Source/Runtime/Landscape/Public/LandscapeEditLayerRendererState.h, строка 63 · prototype

```
void UE::Landscape::EditLayers::FEditLayerRendererState::DisableTargetType(ELandscapeToolTargetType InTargetType)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452718)

Комментарий исходника

```
Mutates the EnabledTargetTypeState by removing the target type in parameter from the mask of active target types
```

<a id="sym-1454865"></a>

## UE::Landscape::EditLayers::FEditLayerRendererState::DisableTargetTypeMask

Source/Runtime/Landscape/Public/LandscapeEditLayerRendererState.h, строка 66 · prototype

```
void UE::Landscape::EditLayers::FEditLayerRendererState::DisableTargetTypeMask(ELandscapeToolTargetTypeFlags InTargetTypeMask)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452719)

Комментарий исходника

```
Mutates the EnabledTargetTypeState by removing the target type mask in parameter from the mask of active target types
```

<a id="sym-1454866"></a>

## UE::Landscape::EditLayers::FEditLayerRendererState::EnableWeightmap

Source/Runtime/Landscape/Public/LandscapeEditLayerRendererState.h, строка 71 · prototype

```
void UE::Landscape::EditLayers::FEditLayerRendererState::EnableWeightmap(ELandscapeToolTargetType InTargetType,const FName & InWeightmapLayerName)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452720)

Комментарий исходника

```
Mutates the EnabledTargetTypeState by adding the weightmap in parameter to the list of enabled weightmaps, if it is known to the merge context
```

<a id="sym-1454867"></a>

## UE::Landscape::EditLayers::FEditLayerRendererState::EnableWeightmapChecked

Source/Runtime/Landscape/Public/LandscapeEditLayerRendererState.h, строка 76 · prototype

```
void UE::Landscape::EditLayers::FEditLayerRendererState::EnableWeightmapChecked(ELandscapeToolTargetType InTargetType,const FName & InWeightmapLayerName)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452721)

Комментарий исходника

```
Mutates the EnabledTargetTypeState by adding the weightmap in parameter to the list of enabled weightmaps. Asserts if the layer name isn't known to the merge context
```

<a id="sym-1454868"></a>

## UE::Landscape::EditLayers::FEditLayerRendererState::EnableWeightmap

Source/Runtime/Landscape/Public/LandscapeEditLayerRendererState.h, строка 81 · prototype

```
void UE::Landscape::EditLayers::FEditLayerRendererState::EnableWeightmap(ELandscapeToolTargetType InTargetType,int32 InWeightmapLayerIndex)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452722)

Комментарий исходника

```
Mutates the EnabledTargetTypeState by adding the weightmap in parameter to the list of enabled weightmaps. Asserts if the layer index isn't known to the merge context
```

<a id="sym-1454869"></a>

## UE::Landscape::EditLayers::FEditLayerRendererState::DisableWeightmap

Source/Runtime/Landscape/Public/LandscapeEditLayerRendererState.h, строка 86 · prototype

```
void UE::Landscape::EditLayers::FEditLayerRendererState::DisableWeightmap(const FName & InWeightmapLayerName)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452723)

Комментарий исходника

```
Mutates the EnabledTargetTypeState by removing the weightmap in parameter from the list of enabled weightmaps, if it is known to the merge context
```

<a id="sym-1454870"></a>

## UE::Landscape::EditLayers::FEditLayerRendererState::DisableWeightmapChecked

Source/Runtime/Landscape/Public/LandscapeEditLayerRendererState.h, строка 91 · prototype

```
void UE::Landscape::EditLayers::FEditLayerRendererState::DisableWeightmapChecked(const FName & InWeightmapLayerName)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452724)

Комментарий исходника

```
Mutates the EnabledTargetTypeState by removing the weightmap in parameter from the list of enabled weightmaps. Asserts if the layer index isn't known to the merge context
```

<a id="sym-1454871"></a>

## UE::Landscape::EditLayers::FEditLayerRendererState::DisableWeightmap

Source/Runtime/Landscape/Public/LandscapeEditLayerRendererState.h, строка 96 · prototype

```
void UE::Landscape::EditLayers::FEditLayerRendererState::DisableWeightmap(int32 InWeightmapLayerIndex)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452725)

Комментарий исходника

```
Mutates the EnabledTargetTypeState by removing the weightmap in parameter from the list of enabled weightmaps. Asserts if the layer index isn't known to the merge context
```

<a id="sym-1454872"></a>

## UE::Landscape::EditLayers::FEditLayerRendererState::GetActiveTargetTypeMask

Source/Runtime/Landscape/Public/LandscapeEditLayerRendererState.h, строка 100 · prototype

```
ELandscapeToolTargetTypeFlags UE::Landscape::EditLayers::FEditLayerRendererState::GetActiveTargetTypeMask() const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452726)

<a id="sym-1454873"></a>

## UE::Landscape::EditLayers::FEditLayerRendererState::IsTargetActive

Source/Runtime/Landscape/Public/LandscapeEditLayerRendererState.h, строка 107 · prototype

```
bool UE::Landscape::EditLayers::FEditLayerRendererState::IsTargetActive(ELandscapeToolTargetType InTargetType,const FName & InWeightmapLayerName=NAME_None) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452727)

Комментарий исходника

```
Indicates whether a given target type and weightmap layer name is currently supported and enabled by this renderer. 
@param InTargetType the requested target type (heightmap/weightmap/visibility)
@param InWeightmapLayerName (optional) is the requested weightmap, only relevant for the ELandscapeToolTargetType::Weightmap case
```

<a id="sym-1454874"></a>

## UE::Landscape::EditLayers::FEditLayerRendererState::IsTargetActiveChecked

Source/Runtime/Landscape/Public/LandscapeEditLayerRendererState.h, строка 114 · prototype

```
bool UE::Landscape::EditLayers::FEditLayerRendererState::IsTargetActiveChecked(ELandscapeToolTargetType InTargetType,const FName & InWeightmapLayerName=NAME_None) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452728)

Комментарий исходника

```
Indicates whether a given target type and weightmap layer name is currently supported and enabled by this renderer. Asserts if the layer name isn't known to the merge context (except if NAME_None)
@param InTargetType the requested target type (heightmap/weightmap/visibility)
@param InWeightmapLayerName (optional) is the requested weightmap, only relevant for the ELandscapeToolTargetType::Weightmap case
```

<a id="sym-1454875"></a>

## UE::Landscape::EditLayers::FEditLayerRendererState::IsTargetActive

Source/Runtime/Landscape/Public/LandscapeEditLayerRendererState.h, строка 121 · prototype

```
bool UE::Landscape::EditLayers::FEditLayerRendererState::IsTargetActive(ELandscapeToolTargetType InTargetType,int32 InWeightmapLayerIndex=INDEX_NONE) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452729)

Комментарий исходника

```
Indicates whether a given target type and weightmap layer name is currently supported and enabled by this renderer. Asserts if the layer index isn't known to the merge context (except if INDEX_NONE)
@param InTargetType the requested target type (heightmap/weightmap/visibility)
@param InWeightmapLayerIndex (optional) is the requested weightmap's index in the merge index, only relevant for the ELandscapeToolTargetType::Weightmap case
```

<a id="sym-1454876"></a>

## UE::Landscape::EditLayers::FEditLayerRendererState::GetActiveTargetWeightmaps

Source/Runtime/Landscape/Public/LandscapeEditLayerRendererState.h, строка 126 · prototype

```
TArray<FName> UE::Landscape::EditLayers::FEditLayerRendererState::GetActiveTargetWeightmaps() const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452730)

Комментарий исходника

```
Returns a list of all weightmaps supported and enabled by this renderer (only relevant for ELandscapeToolTargetType::Weightmap (and ELandscapeToolTargetType::Visibility))
```

<a id="sym-1454877"></a>

## UE::Landscape::EditLayers::FEditLayerRendererState::GetActiveTargetWeightmapBitIndices

Source/Runtime/Landscape/Public/LandscapeEditLayerRendererState.h, строка 131 · prototype

```
TBitArray<> UE::Landscape::EditLayers::FEditLayerRendererState::GetActiveTargetWeightmapBitIndices() const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452731)

Комментарий исходника

```
Returns a list of all weightmaps supported and enabled by this renderer (only relevant for ELandscapeToolTargetType::Weightmap (and ELandscapeToolTargetType::Visibility))
```

<a id="sym-1454878"></a>

## UE::Landscape::EditLayers::FEditLayerRendererState::GetTargetLayerGroups

Source/Runtime/Landscape/Public/LandscapeEditLayerRendererState.h, строка 135 · function

```
TArray<FTargetLayerGroup> UE::Landscape::EditLayers::FEditLayerRendererState::GetTargetLayerGroups() const
```

AST · строки 135–135

```
135 Возвращает TargetLayerGroups
```

<a id="sym-1454879"></a>

## UE::Landscape::EditLayers::FEditLayerRendererState::UpdateActiveTargetTypeState

Source/Runtime/Landscape/Public/LandscapeEditLayerRendererState.h, строка 138 · prototype

```
void UE::Landscape::EditLayers::FEditLayerRendererState::UpdateActiveTargetTypeState()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452732)

<a id="sym-1454880"></a>

## UE::Landscape::EditLayers::FTargetLayerGroup::FTargetLayerGroup

Source/Runtime/Landscape/Public/LandscapeEditLayerTargetLayerGroup.h, строка 21 · function

```
UE::Landscape::EditLayers::FTargetLayerGroup::FTargetLayerGroup(const FName & InName,const TBitArray<> & InWeightmapTargetLayerBitIndices)
```

AST · строки 21–24

```
22 Инициализирует — : Name(InName) , WeightmapTargetLayerBitIndices(InWeightmapTargetLayerBitIndices)
24 Пустое тело функции.
```

<a id="sym-1454881"></a>

## UE::Landscape::EditLayers::FTargetLayerGroup::GetName

Source/Runtime/Landscape/Public/LandscapeEditLayerTargetLayerGroup.h, строка 26 · function

```
FName UE::Landscape::EditLayers::FTargetLayerGroup::GetName() const
```

AST · строки 26–29

```
28 Возвращает Name
```

<a id="sym-1454882"></a>

## UE::Landscape::EditLayers::FTargetLayerGroup::GetWeightmapTargetLayerBitIndices

Source/Runtime/Landscape/Public/LandscapeEditLayerTargetLayerGroup.h, строка 31 · function

```
const TBitArray<> & UE::Landscape::EditLayers::FTargetLayerGroup::GetWeightmapTargetLayerBitIndices() const
```

Границы Ctags · строки 31–34

```
33 Возвращает WeightmapTargetLayerBitIndices
```

<a id="sym-1454883"></a>

## UE::Landscape::EditLayers::FEditLayerTargetTypeState::FEditLayerTargetTypeState

Source/Runtime/Landscape/Public/LandscapeEditLayerTargetTypeState.h, строка 41 · prototype

```
UE::Landscape::EditLayers::FEditLayerTargetTypeState::FEditLayerTargetTypeState()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1454884"></a>

## UE::Landscape::EditLayers::FEditLayerTargetTypeState::GetDummyTargetTypeState

Source/Runtime/Landscape/Public/LandscapeEditLayerTargetTypeState.h, строка 44 · prototype

```
const FEditLayerTargetTypeState & UE::Landscape::EditLayers::FEditLayerTargetTypeState::GetDummyTargetTypeState()
```

[Разбор связанной реализации](symbols-1453.md#sym-1452733)

<a id="sym-1454885"></a>

## UE::Landscape::EditLayers::FEditLayerTargetTypeState::FEditLayerTargetTypeState

Source/Runtime/Landscape/Public/LandscapeEditLayerTargetTypeState.h, строка 51 · prototype

```
UE::Landscape::EditLayers::FEditLayerTargetTypeState::FEditLayerTargetTypeState(const FMergeContext * InMergeContext)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452734)

Комментарий исходника

```
Constructs an empty FEditLayerTargetTypeState (all target types turned off, no active weightmaps)

@param InMergeContext context containing all sorts of information related to this merge operation
```

<a id="sym-1454886"></a>

## UE::Landscape::EditLayers::FEditLayerTargetTypeState::FEditLayerTargetTypeState

Source/Runtime/Landscape/Public/LandscapeEditLayerTargetTypeState.h, строка 59 · prototype

```
UE::Landscape::EditLayers::FEditLayerTargetTypeState::FEditLayerTargetTypeState(const FMergeContext * InMergeContext,ELandscapeToolTargetTypeFlags InTargetTypeMask)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452735)

Комментарий исходника

```
Initializes a FEditLayerTargetTypeState with the target types passed in parameter 

@param InMergeContext context containing all sorts of information related to this merge operation
@param InTargetTypeMask target type mask supported by this target type state (no active weightmaps)
```

<a id="sym-1454887"></a>

## UE::Landscape::EditLayers::FEditLayerTargetTypeState::FEditLayerTargetTypeState

Source/Runtime/Landscape/Public/LandscapeEditLayerTargetTypeState.h, строка 69 · prototype

```
UE::Landscape::EditLayers::FEditLayerTargetTypeState::FEditLayerTargetTypeState(const FMergeContext * InMergeContext,ELandscapeToolTargetTypeFlags InTargetTypeMask,const TArrayView<const FName> & InSupportedWeightmaps,bool bInChecked)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452736)

Комментарий исходника

```
Initializes a FEditLayerTargetTypeState with the target types and the weightmaps passed in parameter (by name)

@param InMergeContext context containing all sorts of information related to this merge operation
@param InTargetTypeMask target type mask supported by this target type state
@param InSupportedWeightmaps names of weightmaps supported by this target type state 
@param bInChecked, if true, will validate that every weightmap requested is part of the merge context (if false, only the known weightmaps will be marked as supported)
```

<a id="sym-1454888"></a>

## UE::Landscape::EditLayers::FEditLayerTargetTypeState::FEditLayerTargetTypeState

Source/Runtime/Landscape/Public/LandscapeEditLayerTargetTypeState.h, строка 79 · prototype

```
UE::Landscape::EditLayers::FEditLayerTargetTypeState::FEditLayerTargetTypeState(const FMergeContext * InMergeContext,ELandscapeToolTargetTypeFlags InTargetTypeMask,const TBitArray<> & InSupportedWeightmapLayerIndices)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452737)

Комментарий исходника

```
Initializes a FEditLayerTargetTypeState with the target types and (optionally) the weightmaps passed in parameter (by bit index)

@param InMergeContext context containing all sorts of information related to this merge operation
@param InTargetTypeMask target type mask supported by this target type state
@param InSupportedWeightmaps bit indices of the weightmaps supported by this target type state (corresponds to the FMergeContext's AllTargetLayerNames)
Asserts if one of the layer indices isn't valid for the merge context (except when InSupportedWeightmapLayerIndices is == TBitArray<>)
```

<a id="sym-1454889"></a>

## UE::Landscape::EditLayers::FEditLayerTargetTypeState::IsActive

Source/Runtime/Landscape/Public/LandscapeEditLayerTargetTypeState.h, строка 86 · prototype

```
bool UE::Landscape::EditLayers::FEditLayerTargetTypeState::IsActive(ELandscapeToolTargetType InTargetType,const FName & InWeightmapLayerName=NAME_None) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452738)

Комментарий исходника

```
Indicates whether a given target type is currently active in this state
@param InTargetType the requested target type (heightmap/weightmap/visibility)
@param InWeightmapLayerName (optional) is the requested weightmap, only relevant for the ELandscapeToolTargetType::Weightmap case
```

<a id="sym-1454890"></a>

## UE::Landscape::EditLayers::FEditLayerTargetTypeState::IsActiveChecked

Source/Runtime/Landscape/Public/LandscapeEditLayerTargetTypeState.h, строка 93 · prototype

```
bool UE::Landscape::EditLayers::FEditLayerTargetTypeState::IsActiveChecked(ELandscapeToolTargetType InTargetType,const FName & InWeightmapLayerName=NAME_None) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452739)

Комментарий исходника

```
Indicates whether a given target type is currently active in this state
@param InTargetType the requested target type (heightmap/weightmap/visibility)
@param InWeightmapLayerName (optional) is the requested weightmap, only relevant for the ELandscapeToolTargetType::Weightmap case. Asserts if the layer name isn't valid for the merge context (except for NAME_None)
```

<a id="sym-1454891"></a>

## UE::Landscape::EditLayers::FEditLayerTargetTypeState::IsActive

Source/Runtime/Landscape/Public/LandscapeEditLayerTargetTypeState.h, строка 100 · prototype

```
bool UE::Landscape::EditLayers::FEditLayerTargetTypeState::IsActive(ELandscapeToolTargetType InTargetType,int32 InWeightmapLayerIndex=INDEX_NONE) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452740)

Комментарий исходника

```
Indicates whether a given target type is currently active in this state
@param InTargetType is the requested target type (heightmap/weightmap/visibility)
@param int32 (optional) is the requested weightmap index (in FMergeContex), only relevant for the ELandscapeToolTargetType::Weightmap case. Asserts if the layer index isn't valid for the merge context (except for INDEX_NONE)
```

<a id="sym-1454892"></a>

## UE::Landscape::EditLayers::FEditLayerTargetTypeState::GetActiveWeightmaps

Source/Runtime/Landscape/Public/LandscapeEditLayerTargetTypeState.h, строка 107 · prototype

```
TArray<FName> UE::Landscape::EditLayers::FEditLayerTargetTypeState::GetActiveWeightmaps() const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452741)

Комментарий исходника

```
Returns the currently active weightmaps : 
 - If Weightmap is amongst the target types it will return all the weightmaps
 - Additionally, if Visibility is amongst the target types, it will also return the visibility weightmap
 - If neither Weightmap nor Visibility is amongst the target types, it will return an empty array
```

<a id="sym-1454893"></a>

## UE::Landscape::EditLayers::FEditLayerTargetTypeState::GetActiveWeightmapBitIndices

Source/Runtime/Landscape/Public/LandscapeEditLayerTargetTypeState.h, строка 114 · prototype

```
TBitArray<> UE::Landscape::EditLayers::FEditLayerTargetTypeState::GetActiveWeightmapBitIndices() const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452742)

Комментарий исходника

```
Returns the currently active weightmaps :
 - If Weightmap is amongst the target types it will return all the weightmaps
 - Additionally, if Visibility is amongst the target types, it will also return the visibility weightmap
 - If neither Weightmap nor Visibility is amongst the target types, it will return an empty array
```

<a id="sym-1454894"></a>

## UE::Landscape::EditLayers::FEditLayerTargetTypeState::GetTargetTypeMask

Source/Runtime/Landscape/Public/LandscapeEditLayerTargetTypeState.h, строка 117 · function

```
ELandscapeToolTargetTypeFlags UE::Landscape::EditLayers::FEditLayerTargetTypeState::GetTargetTypeMask() const
```

AST · строки 117–117

```
117 Возвращает TargetTypeMask
```

<a id="sym-1454895"></a>

## UE::Landscape::EditLayers::FEditLayerTargetTypeState::SetTargetTypeMask

Source/Runtime/Landscape/Public/LandscapeEditLayerTargetTypeState.h, строка 120 · prototype

```
void UE::Landscape::EditLayers::FEditLayerTargetTypeState::SetTargetTypeMask(ELandscapeToolTargetTypeFlags InTargetTypeMask)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452743)

Комментарий исходника

```
Sets the target type mask (i.e. same as ELandscapeToolTargetType, but as bit flags)
```

<a id="sym-1454896"></a>

## UE::Landscape::EditLayers::FEditLayerTargetTypeState::AddTargetType

Source/Runtime/Landscape/Public/LandscapeEditLayerTargetTypeState.h, строка 123 · prototype

```
void UE::Landscape::EditLayers::FEditLayerTargetTypeState::AddTargetType(ELandscapeToolTargetType InTargetType)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452744)

Комментарий исходника

```
Adds the target type in parameter to the mask of active target types
```

<a id="sym-1454897"></a>

## UE::Landscape::EditLayers::FEditLayerTargetTypeState::AddTargetTypeMask

Source/Runtime/Landscape/Public/LandscapeEditLayerTargetTypeState.h, строка 126 · prototype

```
void UE::Landscape::EditLayers::FEditLayerTargetTypeState::AddTargetTypeMask(ELandscapeToolTargetTypeFlags InTargetTypeMask)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452745)

Комментарий исходника

```
Appends the target type mask in parameter to the mask of active target types
```

<a id="sym-1454898"></a>

## UE::Landscape::EditLayers::FEditLayerTargetTypeState::RemoveTargetType

Source/Runtime/Landscape/Public/LandscapeEditLayerTargetTypeState.h, строка 129 · prototype

```
void UE::Landscape::EditLayers::FEditLayerTargetTypeState::RemoveTargetType(ELandscapeToolTargetType InTargetType)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452746)

Комментарий исходника

```
Removes a single target type from the mask of active target types
```

<a id="sym-1454899"></a>

## UE::Landscape::EditLayers::FEditLayerTargetTypeState::RemoveTargetTypeMask

Source/Runtime/Landscape/Public/LandscapeEditLayerTargetTypeState.h, строка 132 · prototype

```
void UE::Landscape::EditLayers::FEditLayerTargetTypeState::RemoveTargetTypeMask(ELandscapeToolTargetTypeFlags InTargetTypeMask)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452747)

Комментарий исходника

```
Removes the target type mask in parameter from the mask of active target types
```

<a id="sym-1454900"></a>

## UE::Landscape::EditLayers::FEditLayerTargetTypeState::AddWeightmap

Source/Runtime/Landscape/Public/LandscapeEditLayerTargetTypeState.h, строка 135 · prototype

```
void UE::Landscape::EditLayers::FEditLayerTargetTypeState::AddWeightmap(const FName & InWeightmapLayerName)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452749)

Комментарий исходника

```
Adds a weightmap to the list of active weightmaps (make sure ELandscapeToolTargetType::Weightmap is amongst the supported target types)
```

<a id="sym-1454901"></a>

## UE::Landscape::EditLayers::FEditLayerTargetTypeState::AddWeightmapChecked

Source/Runtime/Landscape/Public/LandscapeEditLayerTargetTypeState.h, строка 138 · prototype

```
void UE::Landscape::EditLayers::FEditLayerTargetTypeState::AddWeightmapChecked(const FName & InWeightmapLayerName)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452750)

Комментарий исходника

```
Adds a weightmap to the list of active weightmaps (make sure ELandscapeToolTargetType::Weightmap is amongst the supported target types). Asserts if the layer name isn't known to the merge context.
```

<a id="sym-1454902"></a>

## UE::Landscape::EditLayers::FEditLayerTargetTypeState::AddWeightmap

Source/Runtime/Landscape/Public/LandscapeEditLayerTargetTypeState.h, строка 141 · prototype

```
void UE::Landscape::EditLayers::FEditLayerTargetTypeState::AddWeightmap(int32 InWeightmapLayerIndex)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452751)

Комментарий исходника

```
Adds a weightmap to the list of active weightmaps (make sure ELandscapeToolTargetType::Weightmap is amongst the supported target types). Asserts if the layer index isn't valid for the merge context
```

<a id="sym-1454903"></a>

## UE::Landscape::EditLayers::FEditLayerTargetTypeState::RemoveWeightmap

Source/Runtime/Landscape/Public/LandscapeEditLayerTargetTypeState.h, строка 144 · prototype

```
void UE::Landscape::EditLayers::FEditLayerTargetTypeState::RemoveWeightmap(const FName & InWeightmapLayerName)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452752)

Комментарий исходника

```
Removes a weightmap from the list of active weightmaps
```

<a id="sym-1454904"></a>

## UE::Landscape::EditLayers::FEditLayerTargetTypeState::RemoveWeightmapChecked

Source/Runtime/Landscape/Public/LandscapeEditLayerTargetTypeState.h, строка 147 · prototype

```
void UE::Landscape::EditLayers::FEditLayerTargetTypeState::RemoveWeightmapChecked(const FName & InWeightmapLayerName)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452753)

Комментарий исходника

```
Removes a weightmap from the list of active weightmaps. Asserts if the layer name isn't known to the merge context.
```

<a id="sym-1454905"></a>

## UE::Landscape::EditLayers::FEditLayerTargetTypeState::RemoveWeightmap

Source/Runtime/Landscape/Public/LandscapeEditLayerTargetTypeState.h, строка 150 · prototype

```
void UE::Landscape::EditLayers::FEditLayerTargetTypeState::RemoveWeightmap(int32 InWeightmapLayerIndex)
```

[Разбор связанной реализации](symbols-1453.md#sym-1452754)

Комментарий исходника

```
Removes a weightmap from the list of active weightmaps. Asserts if the layer index isn't valid for the merge context.
```

<a id="sym-1454906"></a>

## UE::Landscape::EditLayers::FEditLayerTargetTypeState::Intersect

Source/Runtime/Landscape/Public/LandscapeEditLayerTargetTypeState.h, строка 158 · prototype

```
FEditLayerTargetTypeState UE::Landscape::EditLayers::FEditLayerTargetTypeState::Intersect(const FEditLayerTargetTypeState & InOther) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452748)

Комментарий исходника

```
Returns the "intersection" (AND operation) between the target type state and the one in parameter. e.g. if state S0 is:
 - (---------|Visibility|Weightmap) with active weightmaps (A|B|C|-), and state S1 is:
 - (Heightmap|----------|Weightmap) with active weightmaps (-|-|C|D), then state S0.Intersect(S1) is:
 - (---------|----------|Weightmap) with active weightmaps (-|-|C|-)
```

<a id="sym-1454907"></a>

## UE::Landscape::EditLayers::FEditLayerTargetTypeState::operator ==

Source/Runtime/Landscape/Public/LandscapeEditLayerTargetTypeState.h, строка 160 · prototype

```
bool UE::Landscape::EditLayers::FEditLayerTargetTypeState::operator ==(const FEditLayerTargetTypeState & InOther) const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452755)

<a id="sym-1454908"></a>

## UE::Landscape::EditLayers::FEditLayerTargetTypeState::ToString

Source/Runtime/Landscape/Public/LandscapeEditLayerTargetTypeState.h, строка 162 · prototype

```
FString UE::Landscape::EditLayers::FEditLayerTargetTypeState::ToString() const
```

[Разбор связанной реализации](symbols-1453.md#sym-1452756)

<a id="sym-1454909"></a>

## UE::Landscape::EditLayers::ENUM_CLASS_FLAGS

Source/Runtime/Landscape/Public/LandscapeEditLayerTypes.h, строка 36 · prototype

```
UE::Landscape::EditLayers::ENUM_CLASS_FLAGS(EHeightmapAlphaFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1454910"></a>

## UE::Landscape::EditLayers::ENUM_CLASS_FLAGS

Source/Runtime/Landscape/Public/LandscapeEditLayerTypes.h, строка 65 · prototype

```
UE::Landscape::EditLayers::ENUM_CLASS_FLAGS(EWeightmapAlphaFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1454911"></a>

## UE::Landscape::EditLayers::ENUM_CLASS_FLAGS

Source/Runtime/Landscape/Public/LandscapeEditLayerTypes.h, строка 80 · prototype

```
UE::Landscape::EditLayers::ENUM_CLASS_FLAGS(EWeightmapTargetLayerFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1454912"></a>

## UE::Landscape::EditLayers::FHeightmapBlendParams::FHeightmapBlendParams

Source/Runtime/Landscape/Public/LandscapeEditLayerTypes.h, строка 107 · prototype

```
UE::Landscape::EditLayers::FHeightmapBlendParams::FHeightmapBlendParams()
```

Явное объявление · строки 107–107

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1454913"></a>

## UE::Landscape::EditLayers::FHeightmapBlendParams::FHeightmapBlendParams

Source/Runtime/Landscape/Public/LandscapeEditLayerTypes.h, строка 108 · function

```
UE::Landscape::EditLayers::FHeightmapBlendParams::FHeightmapBlendParams(EHeightmapBlendMode InBlendMode)
```

AST · строки 108–110

```
109 Инициализирует — : BlendMode(InBlendMode)
110 Пустое тело функции.
```

<a id="sym-1454914"></a>

## UE::Landscape::EditLayers::FWeightmapBlendParams::FWeightmapBlendParams

Source/Runtime/Landscape/Public/LandscapeEditLayerTypes.h, строка 122 · prototype

```
UE::Landscape::EditLayers::FWeightmapBlendParams::FWeightmapBlendParams()
```

Явное объявление · строки 122–122

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1454915"></a>

## UE::Landscape::EditLayers::FWeightmapBlendParams::FWeightmapBlendParams

Source/Runtime/Landscape/Public/LandscapeEditLayerTypes.h, строка 123 · function

```
UE::Landscape::EditLayers::FWeightmapBlendParams::FWeightmapBlendParams(EWeightmapBlendMode InBlendMode)
```

AST · строки 123–125

```
124 Инициализирует — : BlendMode(InBlendMode)
125 Пустое тело функции.
```

<a id="sym-1454916"></a>

## UE::Landscape::EditLayers::FWeightmapBlendParams::GetDefaultPassthroughBlendParams

Source/Runtime/Landscape/Public/LandscapeEditLayerTypes.h, строка 127 · function

```
const FWeightmapBlendParams & UE::Landscape::EditLayers::FWeightmapBlendParams::GetDefaultPassthroughBlendParams()
```

Границы Ctags · строки 127–131

```
129 Объявляет — static const FWeightmapBlendParams BlendParams(EWeightmapBlendMode::Passthrough);
130 Возвращает BlendParams
```

<a id="sym-1454917"></a>

## UE::Landscape::EditLayers::FWeightmapBlendParams::GetDefaultAdditiveBlendParams

Source/Runtime/Landscape/Public/LandscapeEditLayerTypes.h, строка 133 · function

```
const FWeightmapBlendParams & UE::Landscape::EditLayers::FWeightmapBlendParams::GetDefaultAdditiveBlendParams()
```

Границы Ctags · строки 133–137

```
135 Объявляет — static const FWeightmapBlendParams BlendParams(EWeightmapBlendMode::Additive);
136 Возвращает BlendParams
```

<a id="sym-1454918"></a>

## UE::Landscape::EditLayers::ENUM_CLASS_FLAGS

Source/Runtime/Landscape/Public/LandscapeEditLayerTypes.h, строка 175 · prototype

```
UE::Landscape::EditLayers::ENUM_CLASS_FLAGS(ERenderFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1454919"></a>

## UE::Landscape::FScratchRenderTargetParams::FScratchRenderTargetParams

Source/Runtime/Landscape/Public/LandscapeEditResourcesSubsystem.h, строка 30 · prototype

```
UE::Landscape::FScratchRenderTargetParams::FScratchRenderTargetParams()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1454920"></a>

## UE::Landscape::FScratchRenderTargetParams::FScratchRenderTargetParams

Source/Runtime/Landscape/Public/LandscapeEditResourcesSubsystem.h, строка 31 · function

```
UE::Landscape::FScratchRenderTargetParams::FScratchRenderTargetParams(const FString & InDebugName,bool bInExactDimensions,bool bInUseUAV,bool bInTargetArraySlicesIndependently,const FIntPoint & InResolution,int32 InNumSlices,ETextureRenderTargetFormat InFormat,const FLinearColor & InClearColor,ERHIAccess InInitialState)
```

AST · строки 31–41

```
32 Инициализирует — : DebugName(InDebugName) , bExactDimensions(bInExactDimensions) , bUseUAV(bInUseUAV) , bTargetArraySlicesIndependently(bInTargetArraySlicesIndependently) , Resolution(InResolution) , NumSlices(InNumSlices) , Format(InFormat) , ClearColor(InClearColor) , InitialState(InInitialState)
41 Пустое тело функции.
```

<a id="sym-1454921"></a>

## UE::Landscape::FScratchRenderTargetScope::FScratchRenderTargetScope

Source/Runtime/Landscape/Public/LandscapeEditResourcesSubsystem.h, строка 65 · prototype

```
UE::Landscape::FScratchRenderTargetScope::FScratchRenderTargetScope()
```

Явное объявление · строки 65–65

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1454922"></a>

## UE::Landscape::FScratchRenderTargetScope::FScratchRenderTargetScope

Source/Runtime/Landscape/Public/LandscapeEditResourcesSubsystem.h, строка 66 · prototype

```
UE::Landscape::FScratchRenderTargetScope::FScratchRenderTargetScope(const FScratchRenderTargetParams & InParams)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453176)

<a id="sym-1454923"></a>

## UE::Landscape::FScratchRenderTargetScope::~FScratchRenderTargetScope

Source/Runtime/Landscape/Public/LandscapeEditResourcesSubsystem.h, строка 67 · prototype

```
UE::Landscape::FScratchRenderTargetScope::~FScratchRenderTargetScope()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453177)

<a id="sym-1454924"></a>

## ULandscapeScratchRenderTarget::ULandscapeScratchRenderTarget

Source/Runtime/Landscape/Public/LandscapeEditResourcesSubsystem.h, строка 90 · prototype

```
ULandscapeScratchRenderTarget::ULandscapeScratchRenderTarget()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453184)

<a id="sym-1454925"></a>

## ULandscapeScratchRenderTarget::GetDebugName

Source/Runtime/Landscape/Public/LandscapeEditResourcesSubsystem.h, строка 93 · prototype

```
const FString & ULandscapeScratchRenderTarget::GetDebugName() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453189)

Комментарий исходника

```
@return a debug name while this render target is in use. This helps track things down, since the underlying resource can be recycled
```

<a id="sym-1454926"></a>

## ULandscapeScratchRenderTarget::GetRenderTarget

Source/Runtime/Landscape/Public/LandscapeEditResourcesSubsystem.h, строка 95 · function

```
UTextureRenderTarget * ULandscapeScratchRenderTarget::GetRenderTarget() const
```

AST · строки 95–95

```
95 Возвращает RenderTarget
```

<a id="sym-1454927"></a>

## ULandscapeScratchRenderTarget::GetRenderTarget2D

Source/Runtime/Landscape/Public/LandscapeEditResourcesSubsystem.h, строка 97 · prototype

```
UTextureRenderTarget2D * ULandscapeScratchRenderTarget::GetRenderTarget2D() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453185)

Комментарий исходника

```
@return Getter for the internal UTextureRenderTarget2D (only when CurrentRenderTargetParams.NumSlices == 0, asserts if CurrentRenderTargetParams.NumSlices > 0)
```

<a id="sym-1454928"></a>

## ULandscapeScratchRenderTarget::TryGetRenderTarget2D

Source/Runtime/Landscape/Public/LandscapeEditResourcesSubsystem.h, строка 99 · prototype

```
UTextureRenderTarget2D * ULandscapeScratchRenderTarget::TryGetRenderTarget2D() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453186)

Комментарий исходника

```
@return the internal UTextureRenderTarget2D (only when CurrentRenderTargetParams.NumSlices == 0, returns nullptr if CurrentRenderTargetParams.NumSlices > 0)
```

<a id="sym-1454929"></a>

## ULandscapeScratchRenderTarget::GetRenderTarget2DArray

Source/Runtime/Landscape/Public/LandscapeEditResourcesSubsystem.h, строка 101 · prototype

```
UTextureRenderTarget2DArray * ULandscapeScratchRenderTarget::GetRenderTarget2DArray() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453187)

Комментарий исходника

```
@return the internal UTextureRenderTarget2DArray (only when CurrentRenderTargetParams.NumSlices > 0, asserts if CurrentRenderTargetParams.NumSlices == 0)
```

<a id="sym-1454930"></a>

## ULandscapeScratchRenderTarget::TryGetRenderTarget2DArray

Source/Runtime/Landscape/Public/LandscapeEditResourcesSubsystem.h, строка 103 · prototype

```
UTextureRenderTarget2DArray * ULandscapeScratchRenderTarget::TryGetRenderTarget2DArray() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453188)

Комментарий исходника

```
@return the internal UTextureRenderTarget2DArray (only when CurrentRenderTargetParams.NumSlices > 0, returns nullptr if CurrentRenderTargetParams.NumSlices == 0)
```

<a id="sym-1454931"></a>

## ULandscapeScratchRenderTarget::GetResolution

Source/Runtime/Landscape/Public/LandscapeEditResourcesSubsystem.h, строка 105 · prototype

```
FIntPoint ULandscapeScratchRenderTarget::GetResolution() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453190)

Комментарий исходника

```
@return the internal render target's true resolution (can be different than the effective resolution if CurrentRenderTargetParams.bExactDimensions is false)
```

<a id="sym-1454932"></a>

## ULandscapeScratchRenderTarget::GetEffectiveResolution

Source/Runtime/Landscape/Public/LandscapeEditResourcesSubsystem.h, строка 107 · prototype

```
FIntPoint ULandscapeScratchRenderTarget::GetEffectiveResolution() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453191)

Комментарий исходника

```
@return the internal render target's effective resolution (can be different than the actual resolution if CurrentRenderTargetParams.bExactDimensions is false) while this render target is in use
```

<a id="sym-1454933"></a>

## ULandscapeScratchRenderTarget::GetNumSlices

Source/Runtime/Landscape/Public/LandscapeEditResourcesSubsystem.h, строка 109 · prototype

```
int32 ULandscapeScratchRenderTarget::GetNumSlices() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453192)

Комментарий исходника

```
@return the internal render target's number of slices (can be different than the actual number of slices if CurrentRenderTargetParams.bExactDimensions is false)
```

<a id="sym-1454934"></a>

## ULandscapeScratchRenderTarget::GetEffectiveNumSlices

Source/Runtime/Landscape/Public/LandscapeEditResourcesSubsystem.h, строка 111 · prototype

```
int32 ULandscapeScratchRenderTarget::GetEffectiveNumSlices() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453193)

Комментарий исходника

```
@return the internal render target's effective number of slices (can be different than the actual number of slices if CurrentRenderTargetParams.bExactDimensions is false) while this render target is in use
```

<a id="sym-1454935"></a>

## ULandscapeScratchRenderTarget::IsTexture2D

Source/Runtime/Landscape/Public/LandscapeEditResourcesSubsystem.h, строка 112 · function

```
bool ULandscapeScratchRenderTarget::IsTexture2D() const
```

AST · строки 112–112

```
112 Возвращает (TryGetRenderTarget2D() != nullptr)
```

<a id="sym-1454936"></a>

## ULandscapeScratchRenderTarget::IsTexture2DArray

Source/Runtime/Landscape/Public/LandscapeEditResourcesSubsystem.h, строка 113 · function

```
bool ULandscapeScratchRenderTarget::IsTexture2DArray() const
```

AST · строки 113–113

```
113 Возвращает (TryGetRenderTarget2DArray() != nullptr)
```

<a id="sym-1454937"></a>

## ULandscapeScratchRenderTarget::GetFormat

Source/Runtime/Landscape/Public/LandscapeEditResourcesSubsystem.h, строка 114 · prototype

```
ETextureRenderTargetFormat ULandscapeScratchRenderTarget::GetFormat() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453195)

<a id="sym-1454938"></a>

## ULandscapeScratchRenderTarget::GetClearColor

Source/Runtime/Landscape/Public/LandscapeEditResourcesSubsystem.h, строка 115 · prototype

```
FLinearColor ULandscapeScratchRenderTarget::GetClearColor() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453194)

<a id="sym-1454939"></a>

## ULandscapeScratchRenderTarget::GetCurrentState

Source/Runtime/Landscape/Public/LandscapeEditResourcesSubsystem.h, строка 116 · function

```
ERHIAccess ULandscapeScratchRenderTarget::GetCurrentState() const
```

AST · строки 116–116

```
116 Возвращает CurrentState
```

<a id="sym-1454940"></a>

## ULandscapeScratchRenderTarget::GetCurrentRenderTargetParams

Source/Runtime/Landscape/Public/LandscapeEditResourcesSubsystem.h, строка 117 · function

```
const UE::Landscape::FScratchRenderTargetParams & ULandscapeScratchRenderTarget::GetCurrentRenderTargetParams()
```

Границы Ctags · строки 117–117

```
117 Возвращает CurrentRenderTargetParams
```

<a id="sym-1454941"></a>

## ULandscapeScratchRenderTarget::FTransitionInfo::FTransitionInfo

Source/Runtime/Landscape/Public/LandscapeEditResourcesSubsystem.h, строка 122 · prototype

```
ULandscapeScratchRenderTarget::FTransitionInfo::FTransitionInfo()
```

Явное объявление · строки 122–122

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1454942"></a>

## ULandscapeScratchRenderTarget::FTransitionInfo::FTransitionInfo

Source/Runtime/Landscape/Public/LandscapeEditResourcesSubsystem.h, строка 123 · function

```
ULandscapeScratchRenderTarget::FTransitionInfo::FTransitionInfo(FTextureResource * InResource,ERHIAccess InStateBefore,ERHIAccess InStateAfter)
```

AST · строки 123–127

```
124 Инициализирует — : Resource(InResource) , StateBefore(InStateBefore) , StateAfter(InStateAfter)
127 Пустое тело функции.
```

<a id="sym-1454943"></a>

## ULandscapeScratchRenderTarget::FTransitionInfo::ToRHITransitionInfo

Source/Runtime/Landscape/Public/LandscapeEditResourcesSubsystem.h, строка 129 · prototype

```
FRHITransitionInfo ULandscapeScratchRenderTarget::FTransitionInfo::ToRHITransitionInfo() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453178)

<a id="sym-1454944"></a>

## ULandscapeScratchRenderTarget::FTransitionBatcherScope::FTransitionBatcherScope

Source/Runtime/Landscape/Public/LandscapeEditResourcesSubsystem.h, строка 140 · prototype

```
ULandscapeScratchRenderTarget::FTransitionBatcherScope::FTransitionBatcherScope(UE::Landscape::FRDGBuilderRecorder & RDGBuilderRecorder)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453179)

<a id="sym-1454945"></a>

## ULandscapeScratchRenderTarget::FTransitionBatcherScope::~FTransitionBatcherScope

Source/Runtime/Landscape/Public/LandscapeEditResourcesSubsystem.h, строка 141 · prototype

```
ULandscapeScratchRenderTarget::FTransitionBatcherScope::~FTransitionBatcherScope()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453180)

<a id="sym-1454946"></a>

## ULandscapeScratchRenderTarget::FTransitionBatcherScope::TransitionTo

Source/Runtime/Landscape/Public/LandscapeEditResourcesSubsystem.h, строка 143 · prototype

```
void ULandscapeScratchRenderTarget::FTransitionBatcherScope::TransitionTo(ULandscapeScratchRenderTarget * InScratchRenderTarget,ERHIAccess InStateAfter)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453183)

<a id="sym-1454947"></a>

## ULandscapeScratchRenderTarget::FCopyFromTextureParams::FCopyFromTextureParams

Source/Runtime/Landscape/Public/LandscapeEditResourcesSubsystem.h, строка 163 · function

```
ULandscapeScratchRenderTarget::FCopyFromTextureParams::FCopyFromTextureParams(UTexture * InSourceTexture)
```

AST · строки 163–165

```
164 Инициализирует — : SourceTexture(InSourceTexture)
165 Пустое тело функции.
```

<a id="sym-1454948"></a>

## ULandscapeScratchRenderTarget::FCopyFromScratchRenderTargetParams::FCopyFromScratchRenderTargetParams

Source/Runtime/Landscape/Public/LandscapeEditResourcesSubsystem.h, строка 172 · function

```
ULandscapeScratchRenderTarget::FCopyFromScratchRenderTargetParams::FCopyFromScratchRenderTargetParams(ULandscapeScratchRenderTarget * InSourceScratchRenderTarget)
```

AST · строки 172–177

```
173 Инициализирует — : SourceScratchRenderTarget(InSourceScratchRenderTarget)
176 Записывает в CopySize значение InSourceScratchRenderTarget->GetEffectiveResolution()
```

<a id="sym-1454949"></a>

## ULandscapeScratchRenderTarget::CopyFrom

Source/Runtime/Landscape/Public/LandscapeEditResourcesSubsystem.h, строка 188 · prototype

```
void ULandscapeScratchRenderTarget::CopyFrom(const FCopyFromTextureParams & InCopyParams,UE::Landscape::FRDGBuilderRecorder & RDGBuilderRecorder)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453201)

Комментарий исходника

```
Copies the content of the texture in parameter to the scratch texture (assuming the input texture is in CopySrc state already). Transitions the scratch texture's RHIAccess
 @param InCopyParams parameters for the texture to copy from 
 @param RDGBuilderRecorder when the recorder is in "recording" mode, the copy's render command enqueuing will be delayed to the render thread, after a FRDGBuilder has been created
  but the scratch render target's current state will still be mutated to reflect the state change on the game thread. In "immediate" mode, a render command will be enqueued immediately
```

<a id="sym-1454950"></a>

## ULandscapeScratchRenderTarget::CopyFrom

Source/Runtime/Landscape/Public/LandscapeEditResourcesSubsystem.h, строка 196 · prototype

```
void ULandscapeScratchRenderTarget::CopyFrom(const FCopyFromScratchRenderTargetParams & InCopyParams,UE::Landscape::FRDGBuilderRecorder & RDGBuilderRecorder)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453202)

Комментарий исходника

```
Copies the content of the scratch texture in parameter to the scratch texture. Transitions both scratch textures' RHIAccess
@param InCopyParams parameters for the scratch texture to copy from
@param RDGBuilderRecorder when the recorder is in "recording" mode, the copy's render command enqueuing will be delayed to the render thread, after a FRDGBuilder has been created
 but the scratch render targets' current state will still be mutated to reflect the state changes on the game thread. In "immediate" mode, a render command will be enqueued immediately
```

<a id="sym-1454951"></a>

## ULandscapeScratchRenderTarget::TransitionTo

Source/Runtime/Landscape/Public/LandscapeEditResourcesSubsystem.h, строка 204 · prototype

```
void ULandscapeScratchRenderTarget::TransitionTo(ERHIAccess InStateAfter,UE::Landscape::FRDGBuilderRecorder & RDGBuilderRecorder)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453196)

Комментарий исходника

```
Perform a transition of the scratch texture's RHIAccess 
 @param InStateAfter desired RHIAccess of the scratch render target
 @param RDGBuilderRecorder  when the recorder is in "recording" mode, the transition's render command enqueuing will not be executed (we assume the FRDGBuilder will take care of it)
  but the scratch render target's current state will still be mutated to reflect the state change on the game thread. In "immediate" mode, a render command will be enqueued immediately
```

<a id="sym-1454952"></a>

## ULandscapeScratchRenderTarget::Clear

Source/Runtime/Landscape/Public/LandscapeEditResourcesSubsystem.h, строка 211 · prototype

```
void ULandscapeScratchRenderTarget::Clear(UE::Landscape::FRDGBuilderRecorder & RDGBuilderRecorder)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453197)

Комментарий исходника

```
Perform a clear of the scratch texture 
 @param RDGBuilderRecorder  when the recorder is in "recording" mode, the clear's render command enqueuing will be delayed to the render thread, after a FRDGBuilder has been created
  but the scratch render target's current state will still be mutated to reflect the state change on the game thread. In "immediate" mode, a render command will be enqueued immediately
```

<a id="sym-1454953"></a>

## ULandscapeScratchRenderTarget::IsCompatibleWith

Source/Runtime/Landscape/Public/LandscapeEditResourcesSubsystem.h, строка 214 · prototype

```
bool ULandscapeScratchRenderTarget::IsCompatibleWith(const UE::Landscape::FScratchRenderTargetParams & InParams) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453203)

Комментарий исходника

```
@return true if this scratch texture is compatible (and can therefore be used) with the requested render target params
```

<a id="sym-1454954"></a>

## ULandscapeScratchRenderTarget::IsInUse

Source/Runtime/Landscape/Public/LandscapeEditResourcesSubsystem.h, строка 217 · function

```
bool ULandscapeScratchRenderTarget::IsInUse() const
```

AST · строки 217–217

```
217 Возвращает bIsInUse
```

<a id="sym-1454955"></a>

## ULandscapeScratchRenderTarget::OnRequested

Source/Runtime/Landscape/Public/LandscapeEditResourcesSubsystem.h, строка 220 · prototype

```
void ULandscapeScratchRenderTarget::OnRequested(const UE::Landscape::FScratchRenderTargetParams & InParams)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453204)

<a id="sym-1454956"></a>

## ULandscapeScratchRenderTarget::OnReleased

Source/Runtime/Landscape/Public/LandscapeEditResourcesSubsystem.h, строка 221 · prototype

```
void ULandscapeScratchRenderTarget::OnReleased()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453205)

<a id="sym-1454957"></a>

## ULandscapeEditResourcesSubsystem::ULandscapeEditResourcesSubsystem

Source/Runtime/Landscape/Public/LandscapeEditResourcesSubsystem.h, строка 248 · prototype

```
ULandscapeEditResourcesSubsystem::ULandscapeEditResourcesSubsystem()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453206)

<a id="sym-1454958"></a>

## ULandscapeEditResourcesSubsystem::Initialize

Source/Runtime/Landscape/Public/LandscapeEditResourcesSubsystem.h, строка 251 · prototype

```
void ULandscapeEditResourcesSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453207)

Комментарий исходника

```
UEngineSubsystem implementation
```

<a id="sym-1454959"></a>

## ULandscapeEditResourcesSubsystem::Deinitialize

Source/Runtime/Landscape/Public/LandscapeEditResourcesSubsystem.h, строка 252 · prototype

```
void ULandscapeEditResourcesSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453208)

<a id="sym-1454960"></a>

## ULandscapeEditResourcesSubsystem::RequestScratchRenderTarget

Source/Runtime/Landscape/Public/LandscapeEditResourcesSubsystem.h, строка 258 · prototype

```
ULandscapeScratchRenderTarget * ULandscapeEditResourcesSubsystem::RequestScratchRenderTarget(const UE::Landscape::FScratchRenderTargetParams & InParams)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453209)

Комментарий исходника

```
Returns an existing (recycled) or new ULandscapeScratchRenderTarget
@param InParams the requested attributes of the render target (see FScratchRenderTargetParams comments)
```

<a id="sym-1454961"></a>

## ULandscapeEditResourcesSubsystem::ReleaseScratchRenderTarget

Source/Runtime/Landscape/Public/LandscapeEditResourcesSubsystem.h, строка 264 · prototype

```
void ULandscapeEditResourcesSubsystem::ReleaseScratchRenderTarget(ULandscapeScratchRenderTarget * InScratchRenderTarget)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453212)

Комментарий исходника

```
Releases a previously requested ULandscapeScratchRenderTarget and returns it to the pool
@param InScratchRenderTarget scratch render target to release
```

<a id="sym-1454962"></a>

## ULandscapeEditResourcesSubsystem::GetLayerDebugColorMaterial

Source/Runtime/Landscape/Public/LandscapeEditResourcesSubsystem.h, строка 267 · function

```
UMaterialInterface * ULandscapeEditResourcesSubsystem::GetLayerDebugColorMaterial() const
```

AST · строки 267–267

```
267 Возвращает LayerDebugColorMaterial
```

<a id="sym-1454963"></a>

## ULandscapeEditResourcesSubsystem::GetSelectionColorMaterial

Source/Runtime/Landscape/Public/LandscapeEditResourcesSubsystem.h, строка 268 · function

```
UMaterialInterface * ULandscapeEditResourcesSubsystem::GetSelectionColorMaterial() const
```

AST · строки 268–268

```
268 Возвращает SelectionColorMaterial
```

<a id="sym-1454964"></a>

## ULandscapeEditResourcesSubsystem::GetSelectionRegionMaterial

Source/Runtime/Landscape/Public/LandscapeEditResourcesSubsystem.h, строка 269 · function

```
UMaterialInterface * ULandscapeEditResourcesSubsystem::GetSelectionRegionMaterial() const
```

AST · строки 269–269

```
269 Возвращает SelectionRegionMaterial
```

<a id="sym-1454965"></a>

## ULandscapeEditResourcesSubsystem::GetMaskRegionMaterial

Source/Runtime/Landscape/Public/LandscapeEditResourcesSubsystem.h, строка 270 · function

```
UMaterialInterface * ULandscapeEditResourcesSubsystem::GetMaskRegionMaterial() const
```

AST · строки 270–270

```
270 Возвращает MaskRegionMaterial
```

<a id="sym-1454966"></a>

## ULandscapeEditResourcesSubsystem::GetColorMaskRegionMaterial

Source/Runtime/Landscape/Public/LandscapeEditResourcesSubsystem.h, строка 271 · function

```
UMaterialInterface * ULandscapeEditResourcesSubsystem::GetColorMaskRegionMaterial() const
```

AST · строки 271–271

```
271 Возвращает ColorMaskRegionMaterial
```

<a id="sym-1454967"></a>

## ULandscapeEditResourcesSubsystem::GetLandscapeBlackTexture

Source/Runtime/Landscape/Public/LandscapeEditResourcesSubsystem.h, строка 272 · function

```
UTexture2D * ULandscapeEditResourcesSubsystem::GetLandscapeBlackTexture() const
```

AST · строки 272–272

```
272 Возвращает LandscapeBlackTexture
```

<a id="sym-1454968"></a>

## ULandscapeEditResourcesSubsystem::GetLandscapeLayerUsageMaterial

Source/Runtime/Landscape/Public/LandscapeEditResourcesSubsystem.h, строка 273 · function

```
UMaterialInterface * ULandscapeEditResourcesSubsystem::GetLandscapeLayerUsageMaterial() const
```

AST · строки 273–273

```
273 Возвращает LandscapeLayerUsageMaterial
```

<a id="sym-1454969"></a>

## ULandscapeEditResourcesSubsystem::GetLandscapeDirtyMaterial

Source/Runtime/Landscape/Public/LandscapeEditResourcesSubsystem.h, строка 274 · function

```
UMaterialInterface * ULandscapeEditResourcesSubsystem::GetLandscapeDirtyMaterial() const
```

AST · строки 274–274

```
274 Возвращает LandscapeDirtyMaterial
```

<a id="sym-1454970"></a>

## ENUM_RANGE_BY_COUNT

Source/Runtime/Landscape/Public/LandscapeEditTypes.h, строка 19 · prototype

```
ENUM_RANGE_BY_COUNT(ELandscapeToolTargetType,ELandscapeToolTargetType::Count)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-1454971"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Landscape/Public/LandscapeEditTypes.h, строка 29 · prototype

```
ENUM_CLASS_FLAGS(ELandscapeToolTargetTypeFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1454972"></a>

## UE::Landscape::ENUM_CLASS_FLAGS

Source/Runtime/Landscape/Public/LandscapeEditTypes.h, строка 60 · prototype

```
UE::Landscape::ENUM_CLASS_FLAGS(EOutdatedDataFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1454973"></a>

## UE::Landscape::GetOutdatedDataFlagIndex

Source/Runtime/Landscape/Public/LandscapeEditTypes.h, строка 62 · function

```
uint32 UE::Landscape::GetOutdatedDataFlagIndex(EOutdatedDataFlags InFlag)
```

AST · строки 62–67

```
64 Объявляет — const uint32 InFlagAsUInt32 = static_cast<uint32>(InFlag);
65 Вызывает check((InFlagAsUInt32 > static_cast<uint32>(EOutdatedDataFlags::None)) && (InFlagAsUInt32 < static_cast<uint32>(EOutdatedDataFlags::LastPlusOne)) && (FMath::CountBits(InFlagAsUInt32) == 1u))
66 Возвращает FMath::CountTrailingZeros(InFlagAsUInt32)
```

<a id="sym-1454974"></a>

## ILandscapeEditorServices::~ILandscapeEditorServices

Source/Runtime/Landscape/Public/LandscapeEditorServices.h, строка 10 · prototype

```
ILandscapeEditorServices::~ILandscapeEditorServices()
```

Явное объявление · строки 10–10

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1454975"></a>

## ILandscapeEditorServices::GetOrCreateEditLayer

Source/Runtime/Landscape/Public/LandscapeEditorServices.h, строка 21 · prototype

```
int32 ILandscapeEditorServices::GetOrCreateEditLayer(FName InEditLayerName,ALandscape * InTargetLandscape,const TSubclassOf<ULandscapeEditLayerBase> & InEditLayerClass=TSubclassOf<ULandscapeEditLayerBase> ())
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1454976"></a>

## ILandscapeEditorServices::RefreshDetailPanel

Source/Runtime/Landscape/Public/LandscapeEditorServices.h, строка 24 · prototype

```
void ILandscapeEditorServices::RefreshDetailPanel()
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1454977"></a>

## ILandscapeEditorServices::RegenerateLayerThumbnails

Source/Runtime/Landscape/Public/LandscapeEditorServices.h, строка 27 · prototype

```
void ILandscapeEditorServices::RegenerateLayerThumbnails()
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1454978"></a>

## ULandscapeHLODBuilder::ComputeHLODHash

Source/Runtime/Landscape/Public/LandscapeHLODBuilder.h, строка 17 · prototype

```
bool ULandscapeHLODBuilder::ComputeHLODHash(FHLODHashBuilder & HashBuilder,const UActorComponent * InSourceComponent) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453549)

<a id="sym-1454979"></a>

## ULandscapeHLODBuilder::Build

Source/Runtime/Landscape/Public/LandscapeHLODBuilder.h, строка 22 · prototype

```
TArray<UActorComponent * > ULandscapeHLODBuilder::Build(const FHLODBuildContext & InHLODBuildContext,const TArray<UActorComponent * > & InSourceComponents) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453555)

Комментарий исходника

```
Components created with this method need to be properly outered & assigned to your target actor.
```

<a id="sym-1454980"></a>

## FLandscapeStaticLightingTextureMapping::FLandscapeStaticLightingTextureMapping

Source/Runtime/Landscape/Public/LandscapeLight.h, строка 26 · prototype

```
FLandscapeStaticLightingTextureMapping::FLandscapeStaticLightingTextureMapping(ULandscapeComponent * InPrimitive,FStaticLightingMesh * InMesh,int32 InLightMapWidth,int32 InLightMapHeight,bool bPerformFullQualityRebuild)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453585)

Комментарий исходника

```
Initialization constructor.
```

<a id="sym-1454981"></a>

## FLandscapeStaticLightingTextureMapping::Apply

Source/Runtime/Landscape/Public/LandscapeLight.h, строка 29 · prototype

```
void FLandscapeStaticLightingTextureMapping::Apply(FQuantizedLightmapData * QuantizedData,const TMap<ULightComponent *,FShadowMapData2D * > & ShadowMapData,const FStaticLightingBuildContext * LightingContext)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453589)

Комментарий исходника

```
FStaticLightingTextureMapping interface
```

<a id="sym-1454982"></a>

## FLandscapeStaticLightingTextureMapping::ExportMapping

Source/Runtime/Landscape/Public/LandscapeLight.h, строка 36 · prototype

```
void FLandscapeStaticLightingTextureMapping::ExportMapping(FLightmassExporter * Exporter)
```

Комментарий исходника

```
Export static lighting mapping instance data to an exporter 
@param Exporter - export interface to process static lighting data
```

<a id="sym-1454983"></a>

## FLandscapeStaticLightingTextureMapping::Serialize

Source/Runtime/Landscape/Public/LandscapeLight.h, строка 37 · prototype

```
void FLandscapeStaticLightingTextureMapping::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453588)

<a id="sym-1454984"></a>

## FLandscapeStaticLightingTextureMapping::FLandscapeStaticLightingTextureMapping

Source/Runtime/Landscape/Public/LandscapeLight.h, строка 41 · prototype

```
FLandscapeStaticLightingTextureMapping::FLandscapeStaticLightingTextureMapping(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453587)

<a id="sym-1454985"></a>

## FLandscapeStaticLightingTextureMapping::GetDescription

Source/Runtime/Landscape/Public/LandscapeLight.h, строка 43 · function

```
FString FLandscapeStaticLightingTextureMapping::GetDescription() const
```

Возвращает результат FString с аргументами "LandscapeMapping". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает FString("LandscapeMapping")
```

<a id="sym-1454986"></a>

## FLandscapeStaticLightingGlobalVolumeMapping::FLandscapeStaticLightingGlobalVolumeMapping

Source/Runtime/Landscape/Public/LandscapeLight.h, строка 56 · prototype

```
FLandscapeStaticLightingGlobalVolumeMapping::FLandscapeStaticLightingGlobalVolumeMapping(ULandscapeComponent * InPrimitive,FStaticLightingMesh * InMesh,int32 InLightMapWidth,int32 InLightMapHeight,bool bPerformFullQualityRebuild)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453586)

<a id="sym-1454987"></a>

## FLandscapeStaticLightingGlobalVolumeMapping::Apply

Source/Runtime/Landscape/Public/LandscapeLight.h, строка 58 · function

```
void FLandscapeStaticLightingGlobalVolumeMapping::Apply(struct FQuantizedLightmapData * QuantizedData,const TMap<ULightComponent *,class FShadowMapData2D * > & ShadowMapData,const FStaticLightingBuildContext * LightingContext)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 58–62

```
61 Вызывает check(false)
```

<a id="sym-1454988"></a>

## FLandscapeStaticLightingGlobalVolumeMapping::DebugThisMapping

Source/Runtime/Landscape/Public/LandscapeLight.h, строка 65 · function

```
bool FLandscapeStaticLightingGlobalVolumeMapping::DebugThisMapping() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 65–68

```
67 Возвращает false
```

<a id="sym-1454989"></a>

## FLandscapeStaticLightingGlobalVolumeMapping::ExportMapping

Source/Runtime/Landscape/Public/LandscapeLight.h, строка 74 · prototype

```
void FLandscapeStaticLightingGlobalVolumeMapping::ExportMapping(class FLightmassExporter * Exporter)
```

Комментарий исходника

```
Export static lighting mapping instance data to an exporter 
@param Exporter - export interface to process static lighting data
```

<a id="sym-1454990"></a>

## FLandscapeStaticLightingGlobalVolumeMapping::IsValidMapping

Source/Runtime/Landscape/Public/LandscapeLight.h, строка 78 · function

```
bool FLandscapeStaticLightingGlobalVolumeMapping::IsValidMapping() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 78–78

```
78 Возвращает true
```

<a id="sym-1454991"></a>

## FLandscapeStaticLightingGlobalVolumeMapping::GetDescription

Source/Runtime/Landscape/Public/LandscapeLight.h, строка 80 · function

```
FString FLandscapeStaticLightingGlobalVolumeMapping::GetDescription() const
```

Возвращает результат FString с аргументами "LandscapeVolumeMapping". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает FString("LandscapeVolumeMapping")
```

<a id="sym-1454992"></a>

## FLandscapeStaticLightingMesh::FLandscapeStaticLightingMesh

Source/Runtime/Landscape/Public/LandscapeLight.h, строка 92 · prototype

```
FLandscapeStaticLightingMesh::FLandscapeStaticLightingMesh(ULandscapeComponent * InComponent,const TArray<ULightComponent * > & InRelevantLights,int32 InExpandQuadsX,int32 InExpandQuadsY,float LightMapRatio,int32 InLOD)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453591)

Комментарий исходника

```
tors
```

<a id="sym-1454993"></a>

## FLandscapeStaticLightingMesh::~FLandscapeStaticLightingMesh

Source/Runtime/Landscape/Public/LandscapeLight.h, строка 93 · prototype

```
FLandscapeStaticLightingMesh::~FLandscapeStaticLightingMesh()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453592)

<a id="sym-1454994"></a>

## FLandscapeStaticLightingMesh::GetTriangle

Source/Runtime/Landscape/Public/LandscapeLight.h, строка 96 · prototype

```
void FLandscapeStaticLightingMesh::GetTriangle(int32 TriangleIndex,FStaticLightingVertex & OutV0,FStaticLightingVertex & OutV1,FStaticLightingVertex & OutV2) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453599)

Комментарий исходника

```
FStaticLightingMesh interface
```

<a id="sym-1454995"></a>

## FLandscapeStaticLightingMesh::GetTriangleIndices

Source/Runtime/Landscape/Public/LandscapeLight.h, строка 97 · prototype

```
void FLandscapeStaticLightingMesh::GetTriangleIndices(int32 TriangleIndex,int32 & OutI0,int32 & OutI1,int32 & OutI2) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453600)

<a id="sym-1454996"></a>

## FLandscapeStaticLightingMesh::IntersectLightRay

Source/Runtime/Landscape/Public/LandscapeLight.h, строка 98 · prototype

```
FLightRayIntersection FLandscapeStaticLightingMesh::IntersectLightRay(const FVector & Start,const FVector & End,bool bFindNearestIntersection) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453601)

<a id="sym-1454997"></a>

## FLandscapeStaticLightingMesh::IsInstancedMesh

Source/Runtime/Landscape/Public/LandscapeLight.h, строка 100 · function

```
bool FLandscapeStaticLightingMesh::IsInstancedMesh() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 100–100

```
100 Возвращает false
```

<a id="sym-1454998"></a>

## FLandscapeStaticLightingMesh::ExportMeshInstance

Source/Runtime/Landscape/Public/LandscapeLight.h, строка 107 · prototype

```
void FLandscapeStaticLightingMesh::ExportMeshInstance(FLightmassExporter * Exporter) const
```

Комментарий исходника

```
Export static lighting mesh instance data to an exporter 
@param Exporter - export interface to process static lighting data
```

<a id="sym-1454999"></a>

## FLandscapeStaticLightingMesh::GetHeightmapData

Source/Runtime/Landscape/Public/LandscapeLight.h, строка 111 · prototype

```
void FLandscapeStaticLightingMesh::GetHeightmapData(int32 InLOD,int32 GeometryLOD)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453597)

<a id="sym-1455000"></a>

## FLandscapeStaticLightingMesh::GetStaticLightingVertex

Source/Runtime/Landscape/Public/LandscapeLight.h, строка 114 · prototype

```
void FLandscapeStaticLightingMesh::GetStaticLightingVertex(int32 VertexIndex,FStaticLightingVertex & OutVertex) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453598)

Комментарий исходника

```
Fills in the static lighting vertex data for the Landscape vertex.
```

